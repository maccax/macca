//! Les points d'accès publics du serveur : `/info.json`, `/players.json` et `/dynamic.json`, en
//! HTTP sur le même port que le jeu, en TCP. Pour les listes de serveurs, les bots, la surveillance. Rien de privé par
//! défaut : ni IP ni identifiants (`web_showIdentifiers`, `web_showAddresses` pour en montrer plus). Les réponses sont
//! gardées 2 s, les requêtes limitées par adresse, les connexions plafonnées ; des fils à part, le serveur jamais bloqué.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Ce que les points d'accès publient.
#[derive(Clone, Debug, Default)]
pub struct Public {
    pub name: String,
    pub version: String,
    pub protocol: u32,
    pub game_version: String,
    pub max_players: usize,
    /// Ceux qui attendent une place à l'entrée.
    pub waiting: usize,
    pub resources: Vec<String>,
    pub players: Vec<PublicPlayer>,
}

#[derive(Clone, Debug, Default)]
pub struct PublicPlayer {
    pub id: u32,
    pub name: String,
    pub ping_ms: u32,
    /// `ip:…`, `macca:…` : publiés seulement si le serveur le veut.
    pub identifiers: Vec<String>,
    pub address: Option<SocketAddr>,
}

/// Ce que le serveur choisit de montrer en plus (rien par défaut).
#[derive(Clone, Copy, Debug, Default)]
pub struct WebSettings {
    /// `web_showIdentifiers` : les identifiants de chaque joueur, sans son IP.
    pub show_identifiers: bool,
    /// `web_showAddresses` : son adresse IP et son port.
    pub show_addresses: bool,
}

/// Les réponses sont refaites au plus toutes les CACHE.
const CACHE: Duration = Duration::from_secs(2);
/// Une requête plus longue est refusée (les trois chemins tiennent en une ligne).
const REQUEST_MAX: usize = 4096;
const IO_TIMEOUT: Duration = Duration::from_secs(2);
/// Les connexions en cours au plus ; au-delà, refusées tout de suite.
const CONNECTIONS_MAX: usize = 32;
/// Par adresse : RATE requêtes par seconde, BURST d'un coup (un bot lit toutes les 10 à 60 s).
const RATE: f64 = 5.0;
const BURST: f64 = 20.0;
/// Les adresses suivies au plus ; au-delà, les plus anciennes sont oubliées.
const TRACKED_MAX: usize = 16_384;

type Source = Arc<dyn Fn() -> Public + Send + Sync>;

struct Pages {
    made: Instant,
    info: Arc<str>,
    players: Arc<str>,
    dynamic: Arc<str>,
}

struct Shared {
    settings: WebSettings,
    source: Source,
    pages: Mutex<Option<Pages>>,
    limiter: Mutex<Limiter>,
    active: AtomicUsize,
}

/// Sert les points d'accès sur `listener`, sur des fils à part, jusqu'à la fin du programme.
pub fn serve(listener: TcpListener, settings: WebSettings, source: Source) -> std::io::Result<()> {
    let shared = Arc::new(Shared {
        settings,
        source,
        pages: Mutex::new(None),
        limiter: Mutex::new(Limiter::default()),
        active: AtomicUsize::new(0),
    });
    std::thread::Builder::new().name("web".to_owned()).spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            if shared.active.fetch_add(1, Ordering::AcqRel) >= CONNECTIONS_MAX {
                shared.active.fetch_sub(1, Ordering::AcqRel);
                continue;
            }
            let worker = shared.clone();
            let spawned = std::thread::Builder::new().name("web-request".to_owned()).spawn(move || {
                answer(&worker, stream);
                worker.active.fetch_sub(1, Ordering::AcqRel);
            });
            if spawned.is_err() {
                shared.active.fetch_sub(1, Ordering::AcqRel);
            }
        }
    })?;
    Ok(())
}

fn answer(shared: &Shared, mut stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
    let Some(request) = read_request(&mut stream) else { return };
    let ip = stream.peer_addr().map(|a| a.ip()).ok();
    let allowed =
        ip.is_none_or(|ip| shared.limiter.lock().unwrap_or_else(|e| e.into_inner()).allow(ip, Instant::now()));
    let response = if allowed { respond(shared, &request) } else { Response::too_many() };
    let _ = stream.write_all(&response.bytes(request.head));
}

/// La première ligne d'une requête : sa méthode et son chemin, sans la requête après `?`.
#[derive(Debug, PartialEq, Eq)]
struct Request {
    path: String,
    /// HEAD : la même réponse, sans le corps.
    head: bool,
    /// Ni GET ni HEAD.
    other_method: bool,
}

/// Jusqu'à la fin des en-têtes, REQUEST_MAX octets au plus ; `None` si rien de lisible n'arrive à temps.
fn read_request(stream: &mut impl Read) -> Option<Request> {
    let mut buffer = Vec::with_capacity(512);
    let mut chunk = [0u8; 512];
    while !buffer.windows(4).any(|w| w == b"\r\n\r\n") && !buffer.windows(2).any(|w| w == b"\n\n") {
        let n = stream.read(&mut chunk).ok().filter(|&n| n > 0)?;
        buffer.extend_from_slice(&chunk[..n]);
        if buffer.len() > REQUEST_MAX {
            return None;
        }
    }
    parse_request(&buffer)
}

fn parse_request(bytes: &[u8]) -> Option<Request> {
    let line = bytes.split(|&b| b == b'\n').next()?;
    let line = std::str::from_utf8(line).ok()?.trim_end_matches('\r');
    let mut parts = line.split(' ');
    let (method, target, version) = (parts.next()?, parts.next()?, parts.next()?);
    if !version.starts_with("HTTP/1.") || parts.next().is_some() {
        return None;
    }
    let path = target.split(['?', '#']).next().unwrap_or("").to_owned();
    Some(Request { path, head: method == "HEAD", other_method: method != "GET" && method != "HEAD" })
}

struct Response {
    status: &'static str,
    body: Arc<str>,
    extra: &'static str,
}

impl Response {
    fn json(body: Arc<str>) -> Response {
        Response { status: "200 OK", body, extra: "" }
    }

    fn too_many() -> Response {
        Response {
            status: "429 Too Many Requests",
            body: r#"{"error":"too many requests"}"#.into(),
            extra: "Retry-After: 1\r\n",
        }
    }

    fn bytes(&self, head: bool) -> Vec<u8> {
        let mut out = format!(
            "HTTP/1.1 {}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: public, max-age=2\r\nAccess-Control-Allow-Origin: *\r\nX-Content-Type-Options: nosniff\r\n{}Connection: close\r\n\r\n",
            self.status,
            self.body.len(),
            self.extra
        )
        .into_bytes();
        if !head {
            out.extend_from_slice(self.body.as_bytes());
        }
        out
    }
}

fn respond(shared: &Shared, request: &Request) -> Response {
    if request.other_method {
        return Response {
            status: "405 Method Not Allowed",
            body: r#"{"error":"method not allowed"}"#.into(),
            extra: "Allow: GET, HEAD\r\n",
        };
    }
    let page = |pick: fn(&Pages) -> &Arc<str>| {
        let mut pages = shared.pages.lock().unwrap_or_else(|e| e.into_inner());
        if pages.as_ref().is_none_or(|p| p.made.elapsed() >= CACHE) {
            *pages = Some(make_pages(&(shared.source)(), shared.settings));
        }
        pages.as_ref().map(|p| pick(p).clone()).unwrap_or_else(|| "{}".into())
    };
    match request.path.as_str() {
        "/info.json" => Response::json(page(|p| &p.info)),
        "/players.json" => Response::json(page(|p| &p.players)),
        "/dynamic.json" => Response::json(page(|p| &p.dynamic)),
        _ => Response { status: "404 Not Found", body: r#"{"error":"not found"}"#.into(), extra: "" },
    }
}

fn make_pages(p: &Public, settings: WebSettings) -> Pages {
    use serde_json::{Value, json};
    let info = json!({
        "server": format!("macca-server {}", p.version),
        "version": p.version,
        "protocol": p.protocol,
        "gameVersion": p.game_version,
        "name": p.name,
        "maxPlayers": p.max_players,
        "resources": p.resources,
        "vars": { "sv_hostname": p.name, "sv_maxClients": p.max_players.to_string(), "server_gameVersion": p.game_version },
    });
    let players: Vec<Value> = p
        .players
        .iter()
        .map(|j| {
            let mut v = json!({ "id": j.id, "name": j.name, "ping": j.ping_ms });
            if settings.show_identifiers {
                // Une IP est une adresse : seulement avec `web_showAddresses`.
                let ids: Vec<&String> =
                    j.identifiers.iter().filter(|i| settings.show_addresses || !i.starts_with("ip:")).collect();
                v["identifiers"] = json!(ids);
            }
            if settings.show_addresses
                && let Some(a) = j.address
            {
                v["endpoint"] = json!(a.to_string());
            }
            v
        })
        .collect();
    let dynamic = json!({
        "clients": p.players.len(),
        "waiting": p.waiting,
        "sv_maxclients": p.max_players.to_string(),
        "hostname": p.name,
    });
    Pages {
        made: Instant::now(),
        info: info.to_string().into(),
        players: Value::Array(players).to_string().into(),
        dynamic: dynamic.to_string().into(),
    }
}

/// Un seau de jetons par adresse.
#[derive(Default)]
struct Limiter {
    seen: HashMap<IpAddr, (f64, Instant)>,
}

impl Limiter {
    /// Une IPv6 compte par son bloc : une box y change d'adresse à volonté.
    fn allow(&mut self, ip: IpAddr, now: Instant) -> bool {
        let ip = macca_network::subscriber(ip);
        if self.seen.len() >= TRACKED_MAX && !self.seen.contains_key(&ip) {
            // Celles qu'un seau plein ne distingue plus d'une nouvelle sont oubliées.
            let full = Duration::from_secs_f64(BURST / RATE);
            self.seen.retain(|_, (_, at)| now.duration_since(*at) < full);
            if self.seen.len() >= TRACKED_MAX {
                self.seen.clear();
            }
        }
        let (tokens, at) = self.seen.entry(ip).or_insert((BURST, now));
        *tokens = (*tokens + now.duration_since(*at).as_secs_f64() * RATE).min(BURST);
        *at = now;
        if *tokens < 1.0 {
            return false;
        }
        *tokens -= 1.0;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn public() -> Public {
        Public {
            name: "Serveur \"essai\"".to_owned(),
            version: "0.0.4".to_owned(),
            protocol: 3,
            game_version: "dev".into(),
            max_players: 64,
            waiting: 6,
            resources: vec!["base".to_owned(), "chat".to_owned()],
            players: vec![PublicPlayer {
                id: 1,
                name: "Alice <b>".to_owned(),
                ping_ms: 23,
                identifiers: vec!["ip:203.0.113.5".to_owned(), "macca:0123456789abcdef0123456789abcdef".to_owned()],
                address: Some("203.0.113.5:51000".parse().unwrap()),
            }],
        }
    }

    fn value(text: &str) -> serde_json::Value {
        serde_json::from_str(text).unwrap()
    }

    #[test]
    fn nothing_private_by_default() {
        let pages = make_pages(&public(), WebSettings::default());
        let players = value(&pages.players);
        assert_eq!(players, serde_json::json!([{ "id": 1, "name": "Alice <b>", "ping": 23 }]));
        assert!(!pages.players.contains("203.0.113.5") && !pages.players.contains("macca:"));
        let info = value(&pages.info);
        assert_eq!((info["name"].as_str(), info["maxPlayers"].as_u64()), (Some("Serveur \"essai\""), Some(64)));
        assert_eq!(info["resources"], serde_json::json!(["base", "chat"]));
        assert_eq!((&value(&pages.dynamic)["clients"], &value(&pages.dynamic)["waiting"]), (&1.into(), &6.into()));
    }

    #[test]
    fn the_server_may_show_more() {
        let ids = make_pages(&public(), WebSettings { show_identifiers: true, show_addresses: false });
        let players = value(&ids.players);
        assert_eq!(players[0]["identifiers"], serde_json::json!(["macca:0123456789abcdef0123456789abcdef"]));
        assert!(players[0].get("endpoint").is_none() && !ids.players.contains("203.0.113.5"));
        let all = make_pages(&public(), WebSettings { show_identifiers: true, show_addresses: true });
        let players = value(&all.players);
        assert_eq!(players[0]["identifiers"][0], "ip:203.0.113.5");
        assert_eq!(players[0]["endpoint"], "203.0.113.5:51000");
    }

    #[test]
    fn requests_are_read_strictly() {
        let r = |text: &str| parse_request(text.as_bytes());
        assert_eq!(
            r("GET /players.json?x=1 HTTP/1.1\r\nHost: a\r\n\r\n"),
            Some(Request { path: "/players.json".to_owned(), head: false, other_method: false })
        );
        assert_eq!(r("HEAD /info.json HTTP/1.0\r\n\r\n").map(|q| q.head), Some(true));
        assert_eq!(r("POST /info.json HTTP/1.1\r\n\r\n").map(|q| q.other_method), Some(true));
        assert_eq!(r("GET /info.json\r\n\r\n"), None);
        assert_eq!(r("GET /info.json SPDY/3\r\n\r\n"), None);
        assert_eq!(r("\u{0}\u{1}"), None);
        let mut long = std::io::Cursor::new(vec![b'a'; REQUEST_MAX + 10]);
        assert_eq!(read_request(&mut long), None);
    }

    #[test]
    fn each_address_has_its_own_budget() {
        let mut l = Limiter::default();
        let (a, b): (IpAddr, IpAddr) = ("198.51.100.1".parse().unwrap(), "198.51.100.2".parse().unwrap());
        let t0 = Instant::now();
        assert_eq!((0..25).filter(|_| l.allow(a, t0)).count(), BURST as usize);
        assert!(l.allow(b, t0), "une autre adresse n'en pâtit pas");
        assert!(!l.allow(a, t0));
        assert!(l.allow(a, t0 + Duration::from_millis(250)), "5 par seconde : un jeton après 200 ms");
    }

    /// Le serveur en vrai, sur une adresse de ce PC : les trois chemins, une page inconnue, une méthode refusée.
    #[test]
    fn answers_over_tcp() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let built = Arc::new(AtomicUsize::new(0));
        let source: Source = {
            let built = built.clone();
            Arc::new(move || {
                built.fetch_add(1, Ordering::SeqCst);
                public()
            })
        };
        serve(listener, WebSettings::default(), source).unwrap();
        let get = |request: &str| {
            let mut s = TcpStream::connect(address).unwrap();
            s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            s.write_all(request.as_bytes()).unwrap();
            let mut out = String::new();
            s.read_to_string(&mut out).unwrap();
            out
        };
        let players = get("GET /players.json HTTP/1.1\r\nHost: x\r\n\r\n");
        assert!(players.starts_with("HTTP/1.1 200 OK\r\n"), "{players}");
        assert!(players.ends_with(r#"[{"id":1,"name":"Alice <b>","ping":23}]"#), "{players}");
        assert!(get("GET /info.json HTTP/1.1\r\n\r\n").contains(r#""maxPlayers":64"#));
        assert!(get("GET /info.json HTTP/1.1\r\n\r\n").contains(r#""gameVersion":"dev""#));
        assert!(get("GET /dynamic.json HTTP/1.1\r\n\r\n").contains(r#""clients":1"#));
        assert_eq!(built.load(Ordering::SeqCst), 1, "trois lectures, une seule construction (2 s de cache)");
        assert!(get("GET /secrets.cfg HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 404"));
        assert!(get("DELETE /info.json HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 405"));
        let head = get("HEAD /info.json HTTP/1.1\r\n\r\n");
        assert!(head.starts_with("HTTP/1.1 200") && head.ends_with("\r\n\r\n"), "{head}");
    }
}
