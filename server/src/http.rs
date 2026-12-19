//! Les requêtes HTTP des ressources (`PerformHttpRequest`), sur des fils à part : un site lent ne retarde ni les scripts ni les joueurs.
//! Bornées : WORKERS à la fois, QUEUE en attente, BODY_MAX par réponse. Le journal ne dit que l'hôte : une adresse porte souvent un secret.

use std::net::{IpAddr, Ipv4Addr};
use std::sync::atomic::{AtomicUsize, Ordering::AcqRel};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use macca_resources::http::{Http, Request, Response};
use macca_resources::transport::Wake;
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{DefaultConnector, NextTimeout};

const WORKERS: usize = 8;
const QUEUE: usize = 256;
const BODY_MAX: u64 = 16 << 20;
const REDIRECTS_MAX: u32 = 5;

pub struct Requests {
    ask: Sender<(u64, Request)>,
    answers: Receiver<(u64, Response)>,
    waiting: Arc<AtomicUsize>,
}

impl Requests {
    /// `wake` réveille le fil des scripts à chaque réponse ; `local` : les adresses de ce PC et de son réseau sont permises
    /// (`http_localAddresses`).
    pub fn new(wake: Wake, local: bool) -> std::io::Result<Requests> {
        let (ask, asked) = channel::<(u64, Request)>();
        let (answer, answers) = channel();
        let asked = Arc::new(Mutex::new(asked));
        let waiting = Arc::new(AtomicUsize::new(0));
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .allow_non_standard_methods(true)
            .tls_config(ureq::tls::TlsConfig::builder().unversioned_rustls_crypto_provider(Arc::new(macca_network::crypto_provider())).build())
            .user_agent(concat!("Macca-Server/", env!("CARGO_PKG_VERSION")))
            .build();
        let agent = ureq::Agent::with_parts(config, DefaultConnector::default(), Addresses { local, inside: DefaultResolver::default() });
        for n in 0..WORKERS {
            let (asked, answer, waiting, wake, agent) = (asked.clone(), answer.clone(), waiting.clone(), wake.clone(), agent.clone());
            std::thread::Builder::new().name(format!("macca-http-{n}")).spawn(move || {
                loop {
                    let next = asked.lock().unwrap_or_else(|e| e.into_inner()).recv();
                    let Ok((id, request)) = next else { return };
                    let response = perform(&agent, request);
                    waiting.fetch_sub(1, AcqRel);
                    if answer.send((id, response)).is_err() {
                        return;
                    }
                    wake();
                }
            })?;
        }
        Ok(Requests { ask, answers, waiting })
    }
}

impl Http for Requests {
    fn send(&self, id: u64, request: Request) -> Result<(), String> {
        if !(request.url.starts_with("http://") || request.url.starts_with("https://")) {
            return Err("PerformHttpRequest: the URL must start with http:// or https://".to_owned());
        }
        if self.waiting.fetch_add(1, AcqRel) >= QUEUE + WORKERS {
            self.waiting.fetch_sub(1, AcqRel);
            return Err(format!("PerformHttpRequest: more than {QUEUE} requests are already waiting"));
        }
        self.ask.send((id, request)).map_err(|_| "HTTP requests have stopped".to_owned())
    }

    fn answers(&self) -> Vec<(u64, Response)> {
        self.answers.try_iter().collect()
    }
}

/// Les adresses d'un nom, celles de ce PC et de son réseau écartées si le serveur le veut : après la résolution, donc aussi pour un nom qui y
/// mène et pour chaque redirection.
#[derive(Debug)]
struct Addresses {
    local: bool,
    inside: DefaultResolver,
}

impl Resolver for Addresses {
    fn resolve(&self, uri: &ureq::http::Uri, config: &ureq::config::Config, timeout: NextTimeout) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let found = self.inside.resolve(uri, config, timeout)?;
        if self.local {
            return Ok(found);
        }
        let mut kept = self.empty();
        for &address in found.iter().filter(|a| !is_local(a.ip())) {
            kept.push(address);
        }
        if kept.is_empty() {
            return Err(ureq::Error::Other("local addresses are refused (http_localAddresses 0)".into()));
        }
        Ok(kept)
    }
}

/// Ce PC, son réseau, ou une adresse qui n'est celle de personne.
fn is_local(ip: IpAddr) -> bool {
    let v4 = |ip: Ipv4Addr| {
        let [a, b, ..] = ip.octets();
        ip.is_loopback() || ip.is_private() || ip.is_link_local() || ip.is_unspecified() || ip.is_broadcast() || ip.is_multicast() || (a == 100 && b & 0xc0 == 64)
    };
    match ip.to_canonical() {
        IpAddr::V4(ip) => v4(ip),
        IpAddr::V6(ip) => ip.is_loopback() || ip.is_unspecified() || ip.is_multicast() || ip.is_unique_local() || ip.is_unicast_link_local(),
    }
}

fn perform(agent: &ureq::Agent, request: Request) -> Response {
    let url = request.url.clone();
    exchange(agent, request).unwrap_or_else(|error| {
        tracing::info!("http : {} : {error}", host(&url));
        Response { error: Some(error), ..Response::default() }
    })
}

fn exchange(agent: &ureq::Agent, request: Request) -> Result<Response, String> {
    let mut builder = ureq::http::Request::builder().method(request.method.as_str()).uri(&request.url);
    for (name, value) in &request.headers {
        builder = builder.header(name, value);
    }
    let redirects = if request.follow { REDIRECTS_MAX } else { 0 };
    // Sans corps, aucun en-tête de longueur : certains sites refusent un GET qui en porte un.
    let sent = if request.body.is_empty() {
        let r = builder.body(()).map_err(|e| e.to_string())?;
        let r = agent.configure_request(r).timeout_global(Some(request.timeout)).max_redirects(redirects).max_redirects_will_error(false).build();
        agent.run(r)
    } else {
        let r = builder.body(request.body).map_err(|e| e.to_string())?;
        let r = agent.configure_request(r).timeout_global(Some(request.timeout)).max_redirects(redirects).max_redirects_will_error(false);
        agent.run(r.build())
    };
    let mut response = sent.map_err(|e| e.to_string())?;
    let headers =
        response.headers().iter().map(|(n, v)| (n.as_str().to_owned(), String::from_utf8_lossy(v.as_bytes()).into_owned())).collect();
    let body = response.body_mut().with_config().limit(BODY_MAX).read_to_vec().map_err(|e| e.to_string())?;
    Ok(Response { status: response.status().as_u16(), headers, body, error: None })
}

/// L'hôte d'une adresse, sans son chemin ni ce qui la précède (un mot de passe s'y écrit parfois).
fn host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    authority.rsplit('@').next().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::atomic::AtomicU32;
    use std::time::{Duration, Instant};

    use super::*;

    /// Un site d'un seul échange : rend ce qu'il a reçu.
    fn site(reply: &'static [u8]) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let heard = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            s.set_read_timeout(Some(Duration::from_millis(300))).unwrap();
            let (mut all, mut piece) = (Vec::new(), [0u8; 4096]);
            while let Ok(n) = s.read(&mut piece) {
                all.extend_from_slice(&piece[..n]);
                let text = String::from_utf8_lossy(&all).to_ascii_lowercase();
                let whole = if text.contains("content-length") { text.ends_with('}') } else { text.ends_with("\r\n\r\n") };
                if n == 0 || whole {
                    break;
                }
            }
            s.write_all(reply).unwrap();
            String::from_utf8_lossy(&all).into_owned()
        });
        (address, heard)
    }

    fn request(url: String) -> Request {
        Request { url, method: "GET".into(), headers: Vec::new(), body: Vec::new(), follow: true, timeout: Duration::from_secs(5) }
    }

    fn answer(r: &Requests) -> (u64, Response) {
        let start = Instant::now();
        loop {
            if let Some(a) = r.answers().pop() {
                return a;
            }
            assert!(start.elapsed() < Duration::from_secs(10), "aucune réponse");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn a_post_reaches_the_site_and_an_error_status_is_an_answer() {
        let woken = Arc::new(AtomicU32::new(0));
        let count = woken.clone();
        let r = Requests::new(Arc::new(move || { count.fetch_add(1, AcqRel); }), true).unwrap();
        let (url, heard) = site(b"HTTP/1.1 404 Not Found\r\nX-Kind: a\r\nX-Kind: b\r\nContent-Length: 4\r\nConnection: close\r\n\r\nnone");
        let post = Request { method: "POST".into(), body: br#"{"a":1}"#.to_vec(), headers: vec![("X-Key".into(), "k".into())], ..request(format!("{url}/hook?x=1")) };
        r.send(7, post).unwrap();
        let (id, a) = answer(&r);
        assert_eq!((id, a.status, a.body.as_slice(), a.error.as_deref()), (7, 404, b"none".as_slice(), None));
        assert_eq!(a.headers.iter().filter(|h| h.0 == "x-kind").map(|h| h.1.as_str()).collect::<Vec<_>>(), ["a", "b"]);
        let heard = heard.join().unwrap().to_ascii_lowercase();
        assert!(heard.starts_with("post /hook?x=1 http/1.1") && heard.contains("x-key: k") && heard.ends_with(r#"{"a":1}"#), "{heard}");
        assert!(heard.contains("user-agent: macca-server/"));
        std::thread::sleep(Duration::from_millis(20));
        assert_eq!(woken.load(std::sync::atomic::Ordering::Acquire), 1);
    }

    #[test]
    fn no_answer_is_said_and_redirects_can_be_kept() {
        let r = Requests::new(Arc::new(|| {}), true).unwrap();
        let closed = { TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap() };
        r.send(1, request(format!("http://{closed}/"))).unwrap();
        let (_, a) = answer(&r);
        assert!(a.status == 0 && a.error.is_some(), "{a:?}");
        let (url, heard) = site(b"HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:1/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        r.send(2, Request { follow: false, ..request(url) }).unwrap();
        assert_eq!(answer(&r).1.status, 302);
        heard.join().unwrap();
        assert!(r.send(3, request("file:///C:/secret".into())).is_err());
    }

    #[test]
    #[ignore = "un vrai site en https : demande Internet"]
    fn a_real_site_answers_over_https() {
        let r = Requests::new(Arc::new(|| {}), true).unwrap();
        r.send(1, request("https://example.org/".into())).unwrap();
        let (_, a) = answer(&r);
        assert!(a.status == 200 && String::from_utf8_lossy(&a.body).contains("Example Domain"), "{a:?}");
        // Un certificat qui ne vaut rien est refusé.
        r.send(2, request("https://self-signed.badssl.com/".into())).unwrap();
        let (_, a) = answer(&r);
        assert!(a.status == 0 && a.error.is_some(), "{a:?}");
    }

    #[test]
    fn local_addresses_can_be_refused_whatever_their_name() {
        let r = Requests::new(Arc::new(|| {}), false).unwrap();
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        for (id, url) in [(1, format!("http://127.0.0.1:{port}/")), (2, format!("http://localhost:{port}/")), (3, format!("http://[::1]:{port}/"))] {
            r.send(id, request(url)).unwrap();
            let (_, a) = answer(&r);
            assert!(a.status == 0 && a.error.as_deref().is_some_and(|e| e.contains("http_localAddresses")), "{a:?}");
        }
        for (ip, local) in [("10.1.2.3", true), ("192.168.1.9", true), ("172.20.0.1", true), ("169.254.169.254", true), ("100.64.0.1", true), ("0.0.0.0", true),
            ("::ffff:127.0.0.1", true), ("fd00::1", true), ("fe80::1", true), ("1.1.1.1", false), ("172.32.0.1", false), ("100.128.0.1", false), ("2606:4700::1111", false)]
        {
            assert_eq!(is_local(ip.parse().unwrap()), local, "{ip}");
        }
    }

    #[test]
    fn the_log_never_shows_the_path_or_the_password() {
        assert_eq!(host("https://user:secret@example.org:8443/api/key?x"), "example.org:8443");
        assert_eq!(host("http://example.org?token=1"), "example.org");
    }
}
