//! Le petit serveur de la page, en http, sur 127.0.0.1 seulement. La page elle-même se donne à qui la demande : elle ne dit rien du serveur. Tout le reste veut un jeton ([`Door`]), dans un en-tête et jamais dans un cookie :
//! un cookie de 127.0.0.1 part vers tous les programmes de la machine, quel que soit leur port.

use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr, Shutdown, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::{Door, Far, Reply};

/// La page, construite par `apps/server-console` (`npm run build`).
const FILES: [(&str, &str, &[u8]); 11] = [
    ("/", "text/html; charset=utf-8", include_bytes!("../page/index.html")),
    ("/index.js", "text/javascript; charset=utf-8", include_bytes!("../page/index.js")),
    ("/index.css", "text/css; charset=utf-8", include_bytes!("../page/index.css")),
    ("/logo.png", "image/png", include_bytes!("../page/logo.png")),
    ("/Barlow-Bold.woff2", "font/woff2", include_bytes!("../page/Barlow-Bold.woff2")),
    ("/Barlow-SemiBold.woff2", "font/woff2", include_bytes!("../page/Barlow-SemiBold.woff2")),
    ("/BarlowCondensed-Bold.woff2", "font/woff2", include_bytes!("../page/BarlowCondensed-Bold.woff2")),
    ("/BarlowCondensed-ExtraBold.woff2", "font/woff2", include_bytes!("../page/BarlowCondensed-ExtraBold.woff2")),
    ("/Poppins-Medium.woff2", "font/woff2", include_bytes!("../page/Poppins-Medium.woff2")),
    ("/Poppins-Regular.woff2", "font/woff2", include_bytes!("../page/Poppins-Regular.woff2")),
    ("/Poppins-SemiBold.woff2", "font/woff2", include_bytes!("../page/Poppins-SemiBold.woff2")),
];

/// Rien d'ailleurs, aucun script écrit dans la page, et personne ne la met dans un cadre.
const GUARD: &str = "Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; font-src 'self'; img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'\r\n\
     X-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nCross-Origin-Resource-Policy: same-origin\r\nConnection: close\r\n";
const HEAD_MAX: usize = 8 << 10;
const BODY_MAX: usize = 4 << 10;
const IO_TIMEOUT: Duration = Duration::from_secs(3);
/// Ce qui s'écrit d'un coup, en [`IO_TIMEOUT`] au plus. D'une seule pièce, Windows prend le premier envoi aussitôt, et c'est la nouvelle suivante qui attend que la page ait tout lu : au bout d'un tunnel lent, elle se coupait et recommençait sans fin.
const PIECE: usize = 64 << 10;
const CONNECTIONS_MAX: usize = 48;
/// Une nouvelle au moins toutes les dix secondes, même vide : la page sait ainsi que le fil vit encore.
const BREATH: Duration = Duration::from_secs(10);

pub struct Site {
    pub door: Arc<Door>,
    /// Les noms sous lesquels un navigateur demande cette page, sans le port. Sous un autre, elle est refusée.
    pub names: Vec<String>,
    pub far: Box<dyn Far>,
}

/// Cette machine, et elle seule. Port 0 : au choix du système, pour les essais.
pub fn listen(port: u16) -> std::io::Result<TcpListener> {
    TcpListener::bind((Ipv4Addr::LOCALHOST, port))
}

/// Un port au choix du système, pour une page ouverte sous un nom en `.localhost` : le même en IPv4 et, si la machine en a, en IPv6. Un navigateur commence parfois par l'IPv6, et un autre programme de la machine y
/// donnerait sa page pour la nôtre.
pub fn listen_by_name() -> std::io::Result<Vec<TcpListener>> {
    for _ in 0..16 {
        let four = listen(0)?;
        match TcpListener::bind((Ipv6Addr::LOCALHOST, four.local_addr()?.port())) {
            Ok(six) => return Ok(vec![four, six]),
            Err(e) if e.kind() == ErrorKind::AddrInUse => {}
            Err(_) => return Ok(vec![four]),
        }
    }
    Err(ErrorKind::AddrInUse.into())
}

/// Sert la page, sur des fils à part.
pub fn serve(site: Site, listeners: impl IntoIterator<Item = TcpListener>) -> std::io::Result<()> {
    let (site, active) = (Arc::new(site), Arc::new(AtomicUsize::new(0)));
    for listener in listeners {
        let (port, site, active) = (listener.local_addr()?.port(), site.clone(), active.clone());
        std::thread::Builder::new().name("console-web".into()).spawn(move || {
            for stream in listener.incoming() {
                // Le système n'a plus de quoi en ouvrir une : sans attendre, cette boucle prendrait un cœur entier.
                let Ok(stream) = stream else {
                    std::thread::sleep(Duration::from_millis(100));
                    continue;
                };
                if active.fetch_add(1, Ordering::AcqRel) >= CONNECTIONS_MAX {
                    active.fetch_sub(1, Ordering::AcqRel);
                    continue;
                }
                let (site, seat) = (site.clone(), Seat(active.clone()));
                let _ = std::thread::Builder::new().name("console-page".into()).spawn(move || {
                    let _seat = seat;
                    site.answer(stream, port);
                });
            }
        })?;
    }
    Ok(())
}

struct Seat(Arc<AtomicUsize>);

impl Drop for Seat {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

#[derive(Debug, Default)]
struct Request {
    post: bool,
    path: String,
    host: String,
    origin: Option<String>,
    token: String,
    body: Vec<u8>,
}

struct Answer {
    status: &'static str,
    kind: &'static str,
    body: Vec<u8>,
}

/// Tout, au pas de celui qui lit.
fn write(stream: &mut TcpStream, bytes: &[u8]) -> std::io::Result<()> {
    bytes.chunks(PIECE).try_for_each(|piece| stream.write_all(piece))
}

impl From<Reply> for Answer {
    fn from(reply: Reply) -> Answer {
        match reply {
            Reply::Done => Answer::json(&json!({ "ok": true })),
            Reply::NotNow => Answer::refusal("409 Conflict"),
            Reply::Wrong => Answer::refusal("400 Bad Request"),
            Reply::Refused => Answer::refusal("403 Forbidden"),
        }
    }
}

impl Answer {
    fn refusal(status: &'static str) -> Answer {
        Answer { status, kind: "text/plain; charset=utf-8", body: status.as_bytes().to_vec() }
    }

    fn json(value: &Value) -> Answer {
        Answer { status: "200 OK", kind: "application/json", body: value.to_string().into_bytes() }
    }

    fn send(&self, stream: &mut TcpStream) -> std::io::Result<()> {
        let head = format!("HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n{GUARD}\r\n", self.status, self.kind, self.body.len());
        stream.write_all(head.as_bytes())?;
        write(stream, &self.body)
    }
}

/// Une requête entière, corps compris, en [`IO_TIMEOUT`] au plus. Ce qui ne se lit pas est refusé, jamais deviné.
fn read(stream: &mut TcpStream) -> Result<Request, &'static str> {
    const WRONG: &str = "400 Bad Request";
    let end = Instant::now() + IO_TIMEOUT;
    let mut more = |bytes: &mut Vec<u8>| -> Result<(), &'static str> {
        let left = end.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()).ok_or("408 Request Timeout")?;
        stream.set_read_timeout(Some(left)).map_err(|_| WRONG)?;
        let mut chunk = [0u8; 2048];
        let n = stream.read(&mut chunk).ok().filter(|n| *n > 0).ok_or(WRONG)?;
        bytes.extend_from_slice(&chunk[..n]);
        Ok(())
    };
    let mut bytes: Vec<u8> = Vec::new();
    let head = loop {
        if let Some(at) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
            break at;
        }
        if bytes.len() > HEAD_MAX {
            return Err("431 Request Header Fields Too Large");
        }
        more(&mut bytes)?;
    };
    let text = std::str::from_utf8(&bytes[..head]).map_err(|_| WRONG)?.to_owned();
    let mut lines = text.split("\r\n");
    let first: Vec<&str> = lines.next().unwrap_or_default().split(' ').collect();
    let [method, path, "HTTP/1.1"] = first[..] else { return Err(WRONG) };
    let mut r = Request { post: method == "POST", path: path.to_owned(), ..Request::default() };
    if !r.post && method != "GET" {
        return Err("405 Method Not Allowed");
    }
    let mut length = None;
    for line in lines {
        let (name, value) = line.split_once(':').filter(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_graphic())).ok_or(WRONG)?;
        let value = value.trim();
        match name.to_ascii_lowercase().as_str() {
            "host" if r.host.is_empty() => r.host = value.to_ascii_lowercase(),
            // Deux noms : l'un des deux ment.
            "host" => return Err(WRONG),
            "origin" => r.origin = Some(value.to_ascii_lowercase()),
            "authorization" => r.token = value.strip_prefix("Bearer ").unwrap_or_default().to_owned(),
            "content-length" if length.is_none() => length = Some(value.parse::<usize>().map_err(|_| WRONG)?),
            // Une longueur dite deux fois, un corps en morceaux ou compressé : deux façons de lire la même requête.
            "content-length" | "transfer-encoding" | "content-encoding" => return Err(WRONG),
            _ => {}
        }
    }
    let length = length.unwrap_or(0);
    if length > BODY_MAX {
        return Err("413 Content Too Large");
    }
    let mut body = bytes.split_off(head + 4);
    while body.len() < length {
        more(&mut body)?;
    }
    body.truncate(length);
    r.body = body;
    Ok(r)
}

/// Ce que le navigateur dit demander est-il à nous ? Il n'écrit pas le port 80.
fn is_ours(names: &[String], host: &str, port: u16) -> bool {
    host.strip_suffix(&format!(":{port}")).or((port == 80).then_some(host)).is_some_and(|name| names.iter().any(|n| n == name))
}

impl Site {
    fn answer(&self, mut stream: TcpStream, port: u16) {
        let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
        let _ = stream.set_nodelay(true);
        let request = match read(&mut stream) {
            Ok(r) => r,
            Err(status) => return drop(Answer::refusal(status).send(&mut stream)),
        };
        // Un site qui ferait pointer son nom sur 127.0.0.1 se présente sous ce nom ; un autre site, sous son origine.
        if !is_ours(&self.names, &request.host, port) || request.origin.as_ref().is_some_and(|o| o.strip_prefix("http://") != Some(request.host.as_str())) {
            return drop(Answer::refusal("403 Forbidden").send(&mut stream));
        }
        if !request.post && request.path == "/api/stream" && self.door.known(&request.token, Instant::now()) {
            return self.stream(&mut stream, &request.token);
        }
        let _ = self.respond(&request).send(&mut stream);
        // Le reste de ce que le navigateur envoyait ne doit pas couper la réponse.
        let _ = stream.shutdown(Shutdown::Write);
    }

    fn respond(&self, r: &Request) -> Answer {
        if !r.post && let Some((_, kind, body)) = FILES.iter().find(|(path, _, _)| *path == r.path) {
            return Answer { status: "200 OK", kind, body: body.to_vec() };
        }
        let body: Value = serde_json::from_slice(&r.body).unwrap_or(Value::Null);
        let word = |key: &str| body.get(key).and_then(Value::as_str).unwrap_or_default();
        let now = Instant::now();
        match (r.post, r.path.as_str()) {
            (true, "/api/link") => return self.door.link(word("machine"), now).map_or_else(|| Answer::refusal("401 Unauthorized"), |link| Answer::json(&json!({ "link": link }))),
            (true, "/api/enter") => {
                let Some(token) = self.door.enter(word("key"), now) else { return Answer::refusal("401 Unauthorized") };
                self.far.entered();
                return Answer::json(&json!({ "token": token }));
            }
            _ => {}
        }
        if !self.door.known(&r.token, now) {
            return Answer::refusal("401 Unauthorized");
        }
        match (r.post, r.path.as_str()) {
            (true, "/api/ask") => self.far.ask(&body).into(),
            (true, "/api/find") => self.far.find(&body).map_or_else(|| Answer::refusal("404 Not Found"), |found| Answer::json(&found)),
            (false, path) => match path.strip_prefix("/api/report/").and_then(|name| self.far.report(name)) {
                Some(body) => Answer { status: "200 OK", kind: "text/plain; charset=utf-8", body },
                None => Answer::refusal("404 Not Found"),
            },
            _ => Answer::refusal("404 Not Found"),
        }
    }

    /// Le fil des nouvelles, une ligne JSON par nouvelle, tant que la page est là et l'autre bout aussi.
    fn stream(&self, stream: &mut TcpStream, token: &str) {
        let mut news = match self.far.watch() {
            Ok(news) => news,
            Err(why) => return drop(Answer::from(why).send(stream)),
        };
        let head = format!("HTTP/1.1 200 OK\r\nContent-Type: application/x-ndjson\r\nCache-Control: no-store\r\n{GUARD}\r\n");
        let mut open = stream.write_all(head.as_bytes()).is_ok();
        // Une page ouverte garde son jeton en vie.
        while open && self.door.known(token, Instant::now()) {
            let Some(said) = news.next(BREATH) else { return };
            let mut text = said.join("\n");
            text.push('\n');
            open = write(stream, text.as_bytes()).is_ok();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Mutex;
    use std::sync::mpsc::{Receiver, Sender, channel};

    use crate::News;

    use super::*;

    /// Un autre bout d'essai : ce qu'on lui a demandé, et un fil qui dit ce qu'on y met, puis se ferme.
    struct Fake {
        asked: Arc<Mutex<Vec<String>>>,
        said: Mutex<Option<Receiver<&'static str>>>,
    }

    struct Said(Receiver<&'static str>);

    impl News for Said {
        fn next(&mut self, _: Duration) -> Option<Vec<Arc<str>>> {
            self.0.recv().ok().map(|one| vec![one.into()])
        }
    }

    impl Far for Fake {
        /// Une page à la fois ; la seconde n'a pas le droit.
        fn watch(&self) -> Result<Box<dyn News>, Reply> {
            self.said.lock().unwrap().take().map(|said| Box::new(Said(said)) as Box<dyn News>).ok_or(Reply::Refused)
        }

        fn ask(&self, what: &Value) -> Reply {
            self.asked.lock().unwrap().push(what.to_string());
            match what["do"].as_str() {
                Some("start") => Reply::NotNow,
                Some("why") => Reply::Refused,
                Some(_) => Reply::Done,
                None => Reply::Wrong,
            }
        }

        fn find(&self, what: &Value) -> Option<Value> {
            (what["do"] == "gone").then(|| json!({ "count": 1, "list": [what["words"]] }))
        }

        fn report(&self, name: &str) -> Option<Vec<u8>> {
            (name == "crash-1.txt").then(|| b"pourquoi".to_vec())
        }

        fn entered(&self) {
            self.asked.lock().unwrap().push("entrée".into());
        }
    }

    struct Test {
        port: u16,
        machine: String,
        asked: Arc<Mutex<Vec<String>>>,
        say: Sender<&'static str>,
        _folder: tempfile::TempDir,
    }

    impl Test {
        fn new() -> Test {
            let folder = tempfile::tempdir().unwrap();
            let ((say, said), asked) = (channel(), Arc::new(Mutex::new(Vec::new())));
            let listener = listen(0).unwrap();
            let port = listener.local_addr().unwrap().port();
            let door = Arc::new(Door::new(folder.path(), port).unwrap());
            let machine = crate::left_by_the_door(folder.path()).unwrap().1;
            let far = Box::new(Fake { asked: asked.clone(), said: Mutex::new(Some(said)) });
            serve(Site { door, names: vec!["127.0.0.1".into(), "localhost".into()], far }, [listener]).unwrap();
            Test { port, machine, asked, say, _folder: folder }
        }

        fn raw(&self, request: &str) -> String {
            let mut s = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
            s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            s.write_all(request.as_bytes()).unwrap();
            let mut out = Vec::new();
            let _ = s.read_to_end(&mut out);
            String::from_utf8_lossy(&out).into_owned()
        }

        fn call(&self, method: &str, path: &str, token: &str, body: &str) -> String {
            self.raw(&format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer {token}\r\nContent-Length: {}\r\n\r\n{body}", self.port, body.len()))
        }

        fn enter(&self) -> String {
            let word = |answer: &str, key: &str| serde_json::from_str::<Value>(answer.split("\r\n\r\n").nth(1).unwrap()).unwrap()[key].as_str().unwrap().to_owned();
            let link = word(&self.call("POST", "/api/link", "", &json!({ "machine": self.machine }).to_string()), "link");
            word(&self.call("POST", "/api/enter", "", &json!({ "key": link }).to_string()), "token")
        }

        fn asked(&self) -> Vec<String> {
            std::mem::take(&mut self.asked.lock().unwrap())
        }
    }

    /// La page que porte le programme est celle des sources (`npm run build` dans `apps/server-console`).
    #[test]
    fn the_page_is_the_one_of_the_sources() {
        fn files(folder: &std::path::Path, out: &mut Vec<PathBuf>) {
            for e in std::fs::read_dir(folder).unwrap().flatten() {
                if e.path().is_dir() { files(&e.path(), out) } else { out.push(e.path()) }
            }
        }
        let app = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../apps/server-console");
        let mut all = Vec::new();
        files(&app.join("src"), &mut all);
        let name = |p: &PathBuf| p.strip_prefix(&app).unwrap().to_string_lossy().replace('\\', "/");
        let mut named: Vec<(String, PathBuf)> = all.iter().map(|p| (name(p), p.clone())).collect();
        named.extend(["index.html", "package.json", "vite.config.ts"].map(|n| (n.to_owned(), app.join(n))));
        named.sort();
        let bytes = named.iter().flat_map(|(_, p)| std::fs::read(p).unwrap()).filter(|b| *b != b'\r');
        let hash = bytes.fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
        assert_eq!(include_str!("../page/source.txt").trim(), format!("{hash:016x}"), "construire la page : npm run build dans apps/server-console");
    }

    #[test]
    fn nothing_without_a_token_except_the_page() {
        let t = Test::new();
        let page = t.call("GET", "/", "", "");
        assert!(page.starts_with("HTTP/1.1 200") && page.contains("Content-Security-Policy: default-src 'none'") && page.contains("<div id=\"app\">"), "{page}");
        assert!(FILES.iter().all(|(path, _, _)| t.call("GET", path, "", "").starts_with("HTTP/1.1 200")));
        for (method, path) in [("GET", "/api/stream"), ("POST", "/api/ask"), ("POST", "/api/find"), ("GET", "/api/report/crash-1.txt"), ("GET", "/autre")] {
            assert!(t.call(method, path, "faux", r#"{"do":"stop"}"#).starts_with("HTTP/1.1 401"), "{path}");
        }
        assert!(t.call("POST", "/api/link", "", r#"{"machine":"faux"}"#).starts_with("HTTP/1.1 401"));
        assert!(t.asked().is_empty());
    }

    #[test]
    fn another_site_is_refused_even_with_the_token() {
        let t = Test::new();
        let token = t.enter();
        assert_eq!(t.asked(), ["entrée"]);
        let ask = |host: &str, more: &str| {
            let body = r#"{"do":"stop"}"#;
            t.raw(&format!("POST /api/ask HTTP/1.1\r\nHost: {host}\r\nAuthorization: Bearer {token}\r\n{more}Content-Length: {}\r\n\r\n{body}", body.len()))
        };
        let here = format!("127.0.0.1:{}", t.port);
        for host in [format!("mechant.example:{}", t.port), "127.0.0.1".into(), "127.0.0.1:1".into(), format!("x127.0.0.1:{}", t.port)] {
            assert!(ask(&host, "").starts_with("HTTP/1.1 403"), "{host}");
        }
        assert!(ask(&here, "Origin: http://mechant.example\r\n").starts_with("HTTP/1.1 403"));
        assert!(ask(&here, "Host: autre\r\n").starts_with("HTTP/1.1 400"));
        assert!(ask(&here, "Content-Encoding: gzip\r\n").starts_with("HTTP/1.1 400") && ask(&here, "Transfer-Encoding: chunked\r\n").starts_with("HTTP/1.1 400"));
        assert!(t.asked().is_empty());
        assert!(ask(&here, &format!("Origin: http://{here}\r\n")).starts_with("HTTP/1.1 200"));
        assert_eq!(t.asked(), [r#"{"do":"stop"}"#]);
    }

    #[test]
    fn the_usual_port_is_not_written() {
        let names = ["127.0.0.1".to_owned()];
        assert!(is_ours(&names, "127.0.0.1", 80) && is_ours(&names, "127.0.0.1:80", 80) && is_ours(&names, "127.0.0.1:40120", 40120));
        assert!(!is_ours(&names, "127.0.0.1", 40120) && !is_ours(&names, "autre", 80) && !is_ours(&names, "127.0.0.1:81", 80));
    }

    /// Le même port en IPv4 et en IPv6 : aucun autre programme de la machine ne peut en prendre une moitié.
    #[test]
    fn a_page_opened_by_name_holds_both_addresses() {
        let all = listen_by_name().unwrap();
        let port = all[0].local_addr().unwrap().port();
        assert!(all.iter().all(|l| l.local_addr().unwrap().port() == port));
        assert!(all.len() == 1 || TcpListener::bind((Ipv6Addr::LOCALHOST, port)).is_err());
    }

    #[test]
    fn a_page_asks_and_hears() {
        let t = Test::new();
        let token = t.enter();
        let ask = |body: &str| t.call("POST", "/api/ask", &token, body);
        assert!(ask(r#"{"do":"restart"}"#).starts_with("HTTP/1.1 200") && ask(r#"{"do":"start"}"#).starts_with("HTTP/1.1 409") && ask(r#"{"do":"why"}"#).starts_with("HTTP/1.1 403"));
        assert!(ask(r#"{"faire":"tout"}"#).starts_with("HTTP/1.1 400") && ask("pas du json").starts_with("HTTP/1.1 400"));
        assert!(ask(&"x".repeat(BODY_MAX + 1)).starts_with("HTTP/1.1 413"));
        assert!(t.call("GET", "/api/report/crash-1.txt", &token, "").ends_with("pourquoi") && t.call("GET", "/api/report/crash-2.txt", &token, "").starts_with("HTTP/1.1 404"));
        assert!(t.call("POST", "/api/find", &token, r#"{"do":"gone","words":"zoé"}"#).ends_with(r#"{"count":1,"list":["zoé"]}"#) && t.call("POST", "/api/find", &token, r#"{"do":"stop"}"#).starts_with("HTTP/1.1 404"));

        let mut s = TcpStream::connect(("127.0.0.1", t.port)).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        s.write_all(format!("GET /api/stream HTTP/1.1\r\nHost: localhost:{}\r\nAuthorization: Bearer {token}\r\n\r\n", t.port).as_bytes()).unwrap();
        let mut first = [0u8; 15];
        s.read_exact(&mut first).unwrap();
        assert!(t.call("GET", "/api/stream", &token, "").starts_with("HTTP/1.1 403"), "plus le droit de regarder : la page le sait");
        t.say.send(r#"{"all":{}}"#).unwrap();
        t.say.send(r#"{"lines":[]}"#).unwrap();
        // L'autre bout se ferme : la page aussi, au lieu d'attendre pour rien.
        drop(t.say);
        let mut seen = String::new();
        s.read_to_string(&mut seen).unwrap();
        assert!(first.starts_with(b"HTTP/1.1 200") && seen.ends_with("\r\n\r\n{\"all\":{}}\n{\"lines\":[]}\n"), "{seen}");
    }

    /// Au bout d'un tunnel, une page met plus de [`IO_TIMEOUT`] à prendre le premier envoi : elle le reçoit entier, et les nouvelles qui suivent.
    #[test]
    fn a_slow_page_still_gets_everything() {
        let t = Test::new();
        let token = t.enter();
        let mut s = TcpStream::connect(("127.0.0.1", t.port)).unwrap();
        s.write_all(format!("GET /api/stream HTTP/1.1\r\nHost: localhost:{}\r\nAuthorization: Bearer {token}\r\n\r\n", t.port).as_bytes()).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        let all: &'static str = Box::leak("x".repeat(16 << 20).into_boxed_str());
        [all, "une", "deux"].into_iter().for_each(|news| t.say.send(news).unwrap());
        drop(t.say);
        let (mut seen, mut piece, start) = (Vec::new(), vec![0u8; 1 << 20], Instant::now());
        while let Ok(n @ 1..) = s.read(&mut piece) {
            seen.extend_from_slice(&piece[..n]);
            std::thread::sleep(Duration::from_secs_f64(5.0 * n as f64 / all.len() as f64));
        }
        assert!(seen.len() > all.len() && seen.ends_with(b"x\nune\ndeux\n") && start.elapsed() > IO_TIMEOUT, "{} octets en {:?}", seen.len(), start.elapsed());
    }
}
