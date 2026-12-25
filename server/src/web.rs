//! Les points d'accès publics du serveur : `/info.json`, `/players.json` et `/dynamic.json`, en
//! HTTP sur le même port que le jeu, en TCP. Pour les listes de serveurs, les bots, la surveillance. Rien de privé par
//! défaut : ni IP ni identifiants (`web_showIdentifiers`, `web_showAddresses` pour en montrer plus). Les réponses sont
//! gardées 2 s, les requêtes limitées par adresse, les connexions plafonnées ; des fils à part, le serveur jamais bloqué.
//! Et ce qu'un joueur télécharge avant d'entrer, chiffré : `/content` ([`Content`]).

mod content;
mod metrics;
mod process;
pub use content::Content;
pub use metrics::{KEY, KEY_MIN, Metrics, Numbers};
pub use process::read as read_process;

use std::collections::HashMap;
use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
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
/// Une requête plus longue est refusée (les chemins tiennent en une ligne).
const REQUEST_MAX: usize = 4096;
/// Une requête arrive en entier dans ce temps, même octet par octet.
const IO_TIMEOUT: Duration = Duration::from_secs(2);
/// Une page part en entier dans ce temps, même lue octet par octet : la plus lourde (une liste de mille joueurs) passe encore sur une ligne lente.
const PAGE_TIME: Duration = Duration::from_secs(10);
/// Les connexions en cours au plus, et celles d'une même adresse ; au-delà, refusées tout de suite. Une adresse qui les ouvre toutes sans rien demander ne tient pas les autres dehors.
const CONNECTIONS_MAX: usize = 32;
const PER_ADDRESS: usize = 8;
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
    /// L'adresse de chaque connexion en cours.
    seats: Mutex<Vec<IpAddr>>,
    /// `web_content 0` : rien ne se télécharge par ici.
    content: Option<Content>,
    /// Sans `metrics_key` : cette page n'existe pas.
    metrics: Option<Metrics>,
}

/// Une des [`CONNECTIONS_MAX`] connexions, rendue avec elle.
struct Seat {
    shared: Arc<Shared>,
    /// L'abonné derrière l'adresse.
    ip: IpAddr,
}

impl Seat {
    fn take(shared: &Arc<Shared>, ip: IpAddr) -> Option<Seat> {
        let ip = macca_network::subscriber(ip);
        // Un hébergeur demande pour tous les joueurs, de quelques adresses seulement.
        let most = if shared.content.as_ref().is_some_and(Content::hosted) { 2 * PER_ADDRESS } else { PER_ADDRESS };
        let mut seats = shared.seats.lock().unwrap_or_else(|e| e.into_inner());
        if seats.len() >= CONNECTIONS_MAX || seats.iter().filter(|s| **s == ip).count() >= most {
            return None;
        }
        seats.push(ip);
        Some(Seat { shared: shared.clone(), ip })
    }
}

impl Drop for Seat {
    fn drop(&mut self) {
        let mut seats = self.shared.seats.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(at) = seats.iter().position(|s| *s == self.ip) {
            seats.swap_remove(at);
        }
    }
}

/// Sert les points d'accès sur `listener`, sur des fils à part, jusqu'à la fin du programme.
pub fn serve(listener: TcpListener, settings: WebSettings, source: Source, content: Option<Content>, metrics: Option<Metrics>) -> std::io::Result<()> {
    let shared = Arc::new(Shared {
        settings,
        source,
        pages: Mutex::new(None),
        limiter: Mutex::new(Limiter::default()),
        seats: Mutex::default(),
        content,
        metrics,
    });
    std::thread::Builder::new().name("web".to_owned()).spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let Some(seat) = stream.peer_addr().ok().and_then(|a| Seat::take(&shared, a.ip())) else { continue };
            // Si le fil ne démarre pas, la place se rend avec lui.
            let _ = std::thread::Builder::new().name("web-request".to_owned()).spawn(move || answer(seat, stream));
        }
    })?;
    Ok(())
}

fn answer(seat: Seat, mut stream: TcpStream) {
    let Some(request) = read_request(&mut stream, IO_TIMEOUT) else { return };
    let (shared, ip) = (seat.shared.clone(), seat.ip);
    let host = shared.content.as_ref().is_some_and(|c| c.hosted() && content::ours(&request.path));
    let allowed = host || shared.limiter.lock().unwrap_or_else(|e| e.into_inner()).allow(ip, Instant::now());
    if allowed
        && let Some(content) = shared.content.as_ref().filter(|_| content::ours(&request.path))
    {
        // Un téléchargement dure : il a ses propres places, et ne prend pas celles des autres pages.
        drop(seat);
        return content.serve(&mut stream, ip, request);
    }
    let response = if allowed { respond(&shared, &request) } else { Response::too_many() };
    let _ = write_within(&mut stream, &response.bytes(request.head), PAGE_TIME);
}

/// Écrit tout, en `time` au plus : le délai du système, lui, repart à chaque octet pris.
fn write_within(stream: &mut TcpStream, mut bytes: &[u8], time: Duration) -> std::io::Result<()> {
    let end = Instant::now() + time;
    while !bytes.is_empty() {
        let left = end.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()).ok_or(ErrorKind::TimedOut)?;
        stream.set_write_timeout(Some(left))?;
        match stream.write(bytes) {
            Ok(0) => return Err(ErrorKind::WriteZero.into()),
            Ok(n) => bytes = &bytes[n..],
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

/// Une requête : sa méthode et son chemin, sans ce qui suit `?`, et les en-têtes qui nous servent.
#[derive(Debug, Default, PartialEq, Eq)]
struct Request {
    path: String,
    /// HEAD : la même réponse, sans le corps.
    head: bool,
    /// Ni GET ni HEAD.
    other_method: bool,
    /// `Range: bytes=<début>-[<fin>]`. Une autre forme ne compte pas : la réponse est entière.
    range: Option<(u64, Option<u64>)>,
    /// `If-None-Match` : l'étiquette de ce que le client a déjà.
    have: Option<String>,
    /// `Authorization`, telle quelle.
    key: Option<String>,
    /// Le client n'enverra pas d'autre demande sur cette connexion.
    close: bool,
}

/// Jusqu'à la fin des en-têtes, REQUEST_MAX octets au plus, en `delay` au plus ; `None` si rien de lisible n'arrive à temps.
fn read_request(stream: &mut TcpStream, delay: Duration) -> Option<Request> {
    let end = Instant::now() + delay;
    let mut buffer = Vec::with_capacity(512);
    let mut chunk = [0u8; 512];
    let head = loop {
        if let Some(at) = end_of_head(&buffer) {
            break at;
        }
        // Ce qui reste du délai, pas un délai neuf à chaque octet : un client au goutte à goutte tiendrait sa place des heures.
        let left = end.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())?;
        stream.set_read_timeout(Some(left)).ok()?;
        let n = stream.read(&mut chunk).ok().filter(|&n| n > 0)?;
        buffer.extend_from_slice(&chunk[..n]);
        if buffer.len() > REQUEST_MAX {
            return None;
        }
    };
    let mut request = parse_request(&buffer[..head])?;
    // Une demande de plus, collée à celle-ci : perdue. La connexion finit après la réponse, et le client la refait.
    request.close |= buffer.len() > head;
    Some(request)
}

/// Où finissent les en-têtes : après la première ligne vide.
fn end_of_head(bytes: &[u8]) -> Option<usize> {
    let mut start = 0;
    while let Some(n) = bytes[start..].iter().position(|&b| b == b'\n') {
        let line = &bytes[start..start + n];
        start += n + 1;
        if matches!(line, b"" | b"\r") {
            return Some(start);
        }
    }
    None
}

/// Une ligne qui ne se lit pas fait refuser la demande entière : elle cachait peut-être un corps.
fn parse_request(bytes: &[u8]) -> Option<Request> {
    let mut lines = bytes.split(|&b| b == b'\n').map(|l| std::str::from_utf8(l).map(|l| l.strip_suffix('\r').unwrap_or(l)));
    let mut parts = lines.next()?.ok()?.split(' ');
    let (method, target, version) = (parts.next()?, parts.next()?, parts.next()?);
    if !version.starts_with("HTTP/1.") || parts.next().is_some() {
        return None;
    }
    let path = target.split(['?', '#']).next().unwrap_or("").to_owned();
    let mut r = Request { path, head: method == "HEAD", other_method: method != "GET" && method != "HEAD", close: version == "HTTP/1.0", ..Request::default() };
    let mut body = false;
    for line in lines {
        let line = line.ok()?;
        if line.is_empty() {
            break;
        }
        let (name, value) = line.split_once(':').filter(|(name, _)| !name.is_empty() && name.bytes().all(|b| b.is_ascii_graphic()))?;
        let value = value.trim();
        match name.to_ascii_lowercase().as_str() {
            "range" => {
                r.range = value.strip_prefix("bytes=").and_then(|v| v.split_once('-')).and_then(|(from, to)| {
                    let (from, to): (u64, Option<u64>) = (from.parse().ok()?, if to.is_empty() { None } else { Some(to.parse().ok()?) });
                    to.is_none_or(|t| t >= from).then_some((from, to))
                });
            }
            "if-none-match" => r.have = Some(value.to_owned()),
            "authorization" => r.key = Some(value.to_owned()),
            "connection" => r.close = value.split(',').any(|v| v.trim().eq_ignore_ascii_case("close")),
            "content-length" => body |= value != "0",
            "transfer-encoding" => body = true,
            _ => {}
        }
    }
    // Un corps ne se lit pas. Pris pour la demande suivante, il ferait donner à un joueur, par l'hébergeur devant, la réponse d'un autre.
    r.close |= body;
    Some(r)
}

struct Response {
    status: &'static str,
    body: Arc<str>,
    extra: &'static str,
    /// Le genre du corps, et qui peut le garder ou le lire.
    kind: &'static str,
}

const PUBLIC: &str = "Content-Type: application/json; charset=utf-8\r\nCache-Control: public, max-age=2\r\nAccess-Control-Allow-Origin: *\r\n";
const MEASURES: &str = "Content-Type: text/plain; version=0.0.4; charset=utf-8\r\nCache-Control: no-store\r\n";

impl Response {
    fn json(body: Arc<str>) -> Response {
        Response { status: "200 OK", body, extra: "", kind: PUBLIC }
    }

    fn not_found() -> Response {
        Response { status: "404 Not Found", body: r#"{"error":"not found"}"#.into(), extra: "", kind: PUBLIC }
    }

    fn other_method() -> Response {
        Response { status: "405 Method Not Allowed", body: r#"{"error":"method not allowed"}"#.into(), extra: "Allow: GET, HEAD\r\n", kind: PUBLIC }
    }

    fn busy() -> Response {
        Response { status: "503 Service Unavailable", body: r#"{"error":"busy"}"#.into(), extra: "Retry-After: 5\r\n", kind: PUBLIC }
    }

    /// Ses fichiers se préparent : ce ne sera pas long. Un lanceur l'attend, au lieu d'ouvrir le jeu sans eux.
    fn starting() -> Response {
        Response { status: "503 Service Unavailable", body: r#"{"error":"starting"}"#.into(), extra: "Retry-After: 2\r\n", kind: PUBLIC }
    }

    fn too_many() -> Response {
        Response {
            status: "429 Too Many Requests",
            body: r#"{"error":"too many requests"}"#.into(),
            extra: "Retry-After: 1\r\n",
            kind: PUBLIC,
        }
    }

    fn metrics(m: &Metrics, given: Option<&str>) -> Response {
        match m.opens(given) {
            true => Response { status: "200 OK", body: m.page().into(), extra: "", kind: MEASURES },
            false => Response { status: "401 Unauthorized", body: "the metrics_key of this server is expected (Authorization: Bearer ...)\n".into(), extra: "WWW-Authenticate: Bearer\r\n", kind: MEASURES },
        }
    }

    fn bytes(&self, head: bool) -> Vec<u8> {
        let mut out = format!(
            "HTTP/1.1 {}\r\nContent-Length: {}\r\n{}X-Content-Type-Options: nosniff\r\n{}Connection: close\r\n\r\n",
            self.status,
            self.body.len(),
            self.kind,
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
        return Response::other_method();
    }
    let page = |pick: fn(&Pages) -> &Arc<str>| {
        let mut pages = shared.pages.lock().unwrap_or_else(|e| e.into_inner());
        if pages.as_ref().is_none_or(|p| p.made.elapsed() >= CACHE) {
            *pages = Some(make_pages(&(shared.source)(), shared.settings));
        }
        pages.as_ref().map(|p| pick(p).clone()).unwrap_or_else(|| "{}".into())
    };
    if let Some(m) = shared.metrics.as_ref().filter(|_| request.path == metrics::PATH) {
        return Response::metrics(m, request.key.as_deref());
    }
    match request.path.as_str() {
        "/info.json" => Response::json(page(|p| &p.info)),
        "/players.json" => Response::json(page(|p| &p.players)),
        "/dynamic.json" => Response::json(page(|p| &p.dynamic)),
        _ => Response::not_found(),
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
            Some(Request { path: "/players.json".to_owned(), ..Request::default() })
        );
        let q = r("GET /content/ab HTTP/1.1\r\nHost: a\r\nrange: bytes=12-\r\nIf-None-Match: \"7\"\r\nConnection: close\r\n\r\n").unwrap();
        assert_eq!((q.range, q.have.as_deref(), q.close), (Some((12, None)), Some("\"7\""), true));
        assert_eq!(r("GET /a HTTP/1.1\r\nRange: bytes=3-9\r\n\r\n").unwrap().range, Some((3, Some(9))));
        for other in ["bytes=-5", "bytes=a-", "bytes=1-2,4-5", "bytes=9-3", "lignes=1-2"] {
            assert_eq!(r(&format!("GET /a HTTP/1.1\r\nRange: {other}\r\n\r\n")).unwrap().range, None, "{other}");
        }
        assert_eq!(r("HEAD /info.json HTTP/1.0\r\n\r\n").map(|q| q.head), Some(true));
        for (header, last) in [("Content-Length: 20", true), ("Transfer-Encoding: chunked", true), ("Content-Length: 0", false), ("Host: a", false)] {
            assert_eq!(r(&format!("GET /content HTTP/1.1\r\n{header}\r\nConnection: keep-alive\r\n\r\n")).unwrap().close, last, "{header}");
        }
        assert_eq!(r("POST /info.json HTTP/1.1\r\n\r\n").map(|q| q.other_method), Some(true));
        for unread in ["Content-Length : 20", " Content-Length: 20", "Content-Length", ": 20", "a\rContent-Length: 20"] {
            assert_eq!(r(&format!("GET /content HTTP/1.1\r\n{unread}\r\n\r\n")), None, "{unread:?}");
        }
        for (text, head) in [("GET / HTTP/1.1\r\n\r\nGET", Some(18)), ("a\n\nb\r\n\r\n", Some(3)), ("a\n\r\nb", Some(4)), ("a\r\nb: c\r\n", None), ("", None)] {
            assert_eq!(end_of_head(text.as_bytes()), head, "{text:?}");
        }
        assert_eq!(r("GET /info.json\r\n\r\n"), None);
        assert_eq!(r("GET /info.json SPDY/3\r\n\r\n"), None);
        assert_eq!(r("\u{0}\u{1}"), None);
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

    /// Une adresse qui ouvre des connexions sans rien demander ne prend que sa part ; elles finissent, et sa place revient.
    #[test]
    fn one_address_never_holds_the_door() {
        let shared = Arc::new(Shared { settings: WebSettings::default(), source: Arc::new(public), pages: Mutex::default(), limiter: Mutex::default(), seats: Mutex::default(), content: None, metrics: None });
        let address = |n: usize| -> IpAddr { format!("198.51.100.{n}").parse().unwrap() };
        let mut held: Vec<Seat> = (0..50).filter_map(|_| Seat::take(&shared, address(1))).collect();
        assert_eq!(held.len(), PER_ADDRESS);
        assert!(Seat::take(&shared, address(2)).is_some(), "une autre adresse entre");
        held.pop();
        held.extend(Seat::take(&shared, address(1)));
        assert_eq!(held.len(), PER_ADDRESS, "une finie, une de plus");
        held.extend((2..20).flat_map(|n| [n; 4]).filter_map(|n| Seat::take(&shared, address(n))));
        assert_eq!(held.len(), CONNECTIONS_MAX);
        drop(held);
        assert!(shared.seats.lock().unwrap().is_empty());
        // Une IPv6 compte par son bloc.
        let box_of = |n: usize| -> IpAddr { format!("2001:db8::{n}").parse().unwrap() };
        let held: Vec<Seat> = (1..50).filter_map(|n| Seat::take(&shared, box_of(n))).collect();
        assert_eq!(held.len(), PER_ADDRESS);
    }

    /// Lue octet par octet, une page finit quand même en son temps.
    #[test]
    fn a_page_read_drop_by_drop_ends_in_time() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut reader = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (mut stream, _) = listener.accept().unwrap();
        // Un octet toutes les dix millisecondes : le délai du système repartirait à chacun.
        // Il s'arrête avec l'essai : le système lui garderait des heures de lecture.
        let over = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let seen = over.clone();
        let drops = std::thread::spawn(move || {
            let mut byte = [0];
            while !seen.load(std::sync::atomic::Ordering::Relaxed) && reader.read_exact(&mut byte).is_ok() {
                std::thread::sleep(Duration::from_millis(10));
            }
        });
        // Le système prend d'avance ce qui tient dans sa mémoire, 64 Mo d'un coup sous Windows : elle se remplit d'abord.
        let some = vec![b'x'; 1 << 20];
        stream.set_nonblocking(true).unwrap();
        while stream.write(&some).is_ok_and(|n| n > 0) {}
        stream.set_nonblocking(false).unwrap();
        let start = Instant::now();
        assert!(write_within(&mut stream, &some, Duration::from_millis(300)).is_err());
        // Windows compte ses délais à la milliseconde, parfois un rien trop court : 299,84 ms vues pour 300.
        assert!((Duration::from_millis(250)..Duration::from_secs(3)).contains(&start.elapsed()), "{:?}", start.elapsed());
        over.store(true, std::sync::atomic::Ordering::Relaxed);
        drop(stream);
        drops.join().unwrap();
    }

    /// Le serveur en vrai, sur une adresse de ce PC : les trois chemins, une page inconnue, une méthode refusée.
    #[test]
    fn answers_over_tcp() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let built = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let source: Source = {
            let built = built.clone();
            Arc::new(move || {
                built.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                public()
            })
        };
        let measures = Metrics::new("une clé assez longue", || Numbers { players: 4, ..Numbers::default() });
        serve(listener, WebSettings::default(), source, None, Some(measures)).unwrap();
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
        assert_eq!(built.load(std::sync::atomic::Ordering::SeqCst), 1, "trois lectures, une seule construction (2 s de cache)");
        assert!(get("GET /secrets.cfg HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 404"));
        // Les mesures : à qui a la clé, et à aucune page d'un autre site.
        let measures = get("GET /metrics HTTP/1.1\r\nAuthorization: Bearer une clé assez longue\r\n\r\n");
        assert!(measures.starts_with("HTTP/1.1 200") && measures.contains("text/plain; version=0.0.4") && measures.contains("\nmacca_players 4\n"), "{measures}");
        assert!(!measures.contains("Allow-Origin") && measures.contains("no-store"), "{measures}");
        for refused in ["GET /metrics HTTP/1.1\r\n\r\n", "GET /metrics HTTP/1.1\r\nAuthorization: Bearer autre\r\n\r\n"] {
            let said = get(refused);
            assert!(said.starts_with("HTTP/1.1 401") && !said.contains("macca_players"), "{said}");
        }
        assert!(get("DELETE /info.json HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 405"));
        // Sans contenu à donner (`web_content 0`), son adresse n'existe pas. Une demande trop longue n'a pas de réponse.
        assert_eq!(get("GET /content HTTP/1.1\r\n\r\n"), get("GET /secrets.cfg HTTP/1.1\r\n\r\n"));
        let mut long = TcpStream::connect(address).unwrap();
        long.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let _ = long.write_all(format!("GET /{} HTTP/1.1\r\n\r\n", "a".repeat(REQUEST_MAX)).as_bytes());
        assert!(matches!(long.read(&mut [0; 1]), Ok(0) | Err(_)));
        let head = get("HEAD /info.json HTTP/1.1\r\n\r\n");
        assert!(head.starts_with("HTTP/1.1 200") && head.ends_with("\r\n\r\n"), "{head}");
    }
}
