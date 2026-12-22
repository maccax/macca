//! L'annonce à l'annuaire (`docs/contracts/directory.md`). Si `server_directory` donne une adresse, le serveur s'y annonce, signé par sa clé, et la
//! console dit ce que l'annuaire répond : son code, ou pourquoi personne ne peut le joindre. Un annuaire muet ne change rien au serveur.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use macca_content::ServerKey;
use macca_listing::{Announcement, FORMAT, PORT_RANGE, Purpose, Refusal, Reply, State, seal};

use crate::launch::convar;
use crate::texts;

/// Après une arrivée ou un départ : de quoi en compter plusieurs d'un coup.
const SETTLE: Duration = Duration::from_secs(15);
/// L'annuaire ne répond pas : les essais suivants, de plus en plus tard, en secondes.
const RETRY: [u64; 4] = [30, 60, 180, 600];
const TIMEOUT: Duration = Duration::from_secs(10);
/// À l'arrêt, l'adieu n'attend pas davantage : Windows ferme une console après cinq secondes. Plus long dans un essai, sur un PC chargé.
const LEAVING: Duration = Duration::from_secs(if cfg!(test) { 20 } else { 2 });

/// Ce qui change pendant que le serveur tourne : les joueurs, les ressources.
pub type Moment = Arc<dyn Fn() -> (u32, u32) + Send + Sync>;

/// Ce que ce serveur dit de lui, et à qui.
pub struct Directory {
    url: String,
    said: Announcement,
}

impl Directory {
    /// Depuis les convars ; `None` : aucun annuaire réglé. `fixed` : le nom, le port, les places et la version du jeu, que le serveur connaît déjà.
    pub fn read(convars: &[(String, String, bool)], fixed: Announcement) -> Result<Option<Directory>, String> {
        let text = |name: &str| convar(convars, name).unwrap_or_default().to_owned();
        let url = text("server_directory");
        if url.is_empty() {
            return Ok(None);
        }
        let wrong = |name: &str| texts::tf("invalid_convar", &[&name, &text(name)]);
        let said = Announcement {
            format: FORMAT,
            directory: host(&url).ok_or_else(|| wrong("server_directory"))?,
            open: true,
            address: Some(text("server_publicAddress")).filter(|a| !a.is_empty()),
            listed: matches!(text("server_listed").to_lowercase().as_str(), "1" | "true" | "on" | "yes"),
            description: text("server_description"),
            locale: text("server_locale"),
            game_type: text("server_gameType"),
            tags: text("server_tags").split(',').map(str::to_owned).collect(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            ..fixed
        };
        if said.public_address().is_some_and(|a| a.is_err()) {
            return Err(wrong("server_publicAddress"));
        }
        let given = (said.locale.clone(), said.game_type.clone());
        let said = said.tidy();
        // Une faute de frappe se dit : effacée en silence, elle laisserait l'exploitant chercher.
        for (name, before, after) in [("server_locale", given.0, &said.locale), ("server_gameType", given.1, &said.game_type)] {
            if !before.is_empty() && after.is_empty() {
                return Err(wrong(name));
            }
        }
        Ok(Some(Directory { url: url.trim_end_matches('/').to_owned(), said }))
    }

    /// Un annuaire de ce PC, pour un essai.
    pub fn is_here(&self) -> bool {
        self.url.starts_with("http://")
    }

    /// S'annonce, dans un fil à part, jusqu'à [`Announcer::leave`].
    pub fn announce(self, key: ServerKey, moment: Moment) -> Announcer {
        let ((leave, leaving), (end, gone)) = (channel(), channel());
        let _ = std::thread::Builder::new().name("macca-directory".into()).spawn(move || {
            self.run(&key, &moment, &leaving);
            let _ = end.send(());
        });
        Announcer { leave, gone }
    }

    fn run(mut self, key: &ServerKey, moment: &Moment, leaving: &Receiver<()>) {
        let mut instance = [0u8; 8];
        let _ = getrandom::fill(&mut instance);
        self.said.instance = instance.iter().map(|b| format!("{b:02x}")).collect();
        let (agent, mut failures, mut told) = (agent(TIMEOUT), 0, None);
        loop {
            let (players, resources) = moment();
            (self.said.players, self.said.resources) = (players, resources);
            let wait = match self.send(&agent, key) {
                Ok(reply) => {
                    failures = 0;
                    // La même réponse ne se redit pas toutes les trois minutes.
                    let kind = (reply.state, reply.refusal, reply.code.clone(), reply.address.clone());
                    if told.as_ref() != Some(&kind) {
                        self.tell(&reply);
                        told = Some(kind);
                    }
                    Duration::from_secs(u64::from(reply.again.clamp(5, 3600)))
                }
                Err(e) => {
                    if failures == 0 {
                        tracing::warn!("{}", texts::tf("directory_silent", &[&self.said.directory, &e]));
                    }
                    told = None;
                    failures += 1;
                    Duration::from_secs(RETRY[(failures - 1).min(RETRY.len() - 1)])
                }
            };
            if rest(leaving, wait, || moment().0 != players) {
                break;
            }
        }
        self.said.open = false;
        let _ = self.send(&self::agent(LEAVING), key);
    }

    fn send(&mut self, agent: &ureq::Agent, key: &ServerKey) -> Result<Reply, String> {
        // Toujours après la précédente, même deux fois dans la même seconde.
        self.said.time = unix().max(self.said.time + 1);
        let envelope = seal(Purpose::Announcement, &key.public(), &self.said, |m| key.signer(m));
        let mut answer = agent.post(format!("{}/announce", self.url)).content_type("application/json").send(envelope).map_err(|e| e.to_string())?;
        let raw = answer.body_mut().with_config().limit(64 << 10).read_to_vec().map_err(|e| e.to_string())?;
        serde_json::from_slice(&raw).map_err(|e| e.to_string())
    }

    /// Ce que l'annuaire a répondu, pour l'exploitant : ce qui se passe, et quoi faire.
    fn tell(&self, r: &Reply) {
        let (who, address) = (&self.said.directory, r.address.clone().unwrap_or_default());
        let code = r.code.as_ref().map(ToString::to_string).unwrap_or_default();
        match r.state {
            State::Checking => tracing::info!("{}", texts::tf("directory_checking", &[who, &address])),
            State::Listed => tracing::info!("{}", texts::tf("directory_listed", &[who, &code])),
            State::Unlisted => tracing::info!("{}", texts::tf("directory_unlisted", &[who, &code])),
            State::Unreachable => tracing::warn!("{}", texts::tf("directory_unreachable", &[who, &address])),
            State::Closed => {}
            State::Refused | State::Unknown => tracing::warn!("{}", self.refusal(r)),
        }
    }

    fn refusal(&self, r: &Reply) -> String {
        let who = &self.said.directory;
        match r.refusal.unwrap_or_default() {
            Refusal::Clock => texts::tf("directory_clock", &[who, &r.time.abs_diff(unix())]),
            Refusal::Address => {
                let shown = self.said.address.clone().unwrap_or_else(|| self.said.port.to_string());
                texts::tf("directory_address", &[who, &shown, PORT_RANGE.start(), PORT_RANGE.end()])
            }
            Refusal::Twin => texts::tf("directory_twin", &[who]),
            Refusal::Often => texts::tf("directory_often", &[who]),
            Refusal::Moderated => texts::tf("directory_moderated", &[who, &r.note.as_deref().unwrap_or("?")]),
            Refusal::Replaced => texts::tf("directory_replaced", &[who]),
            Refusal::Announcement | Refusal::Directory | Refusal::Unknown => texts::tf("directory_refused", &[who]),
        }
    }
}

/// L'annonce en cours.
pub struct Announcer {
    leave: Sender<()>,
    gone: Receiver<()>,
}

impl Announcer {
    /// Le serveur s'arrête : il sort de la liste aussitôt. Rend de quoi attendre la fin de l'adieu.
    pub fn leave(self) -> impl FnOnce() {
        let _ = self.leave.send(());
        move || {
            let _ = self.gone.recv_timeout(LEAVING);
        }
    }
}

/// Attend la prochaine annonce ; `changed` l'avance. Vrai s'il faut partir.
fn rest(leaving: &Receiver<()>, wait: Duration, changed: impl Fn() -> bool) -> bool {
    let (start, mut since) = (Instant::now(), None::<Instant>);
    loop {
        let left = wait.saturating_sub(start.elapsed());
        match leaving.recv_timeout(left.min(Duration::from_secs(1))) {
            Err(RecvTimeoutError::Timeout) => {}
            _ => return true,
        }
        since = if changed() { since.or(Some(Instant::now())) } else { None };
        if start.elapsed() >= wait || since.is_some_and(|s| s.elapsed() >= SETTLE) {
            return false;
        }
    }
}

/// La machine d'une adresse `https://…`, avec son port s'il est dit ; en `http://`, seulement ce PC (un essai).
fn host(url: &str) -> Option<String> {
    let (rest, clear) = url.strip_prefix("https://").map(|r| (r, false)).or_else(|| url.strip_prefix("http://").map(|r| (r, true)))?;
    let host = rest.strip_suffix('/').unwrap_or(rest).to_lowercase();
    let good = !host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'));
    let here = ["127.0.0.1", "localhost", "[::1]"].iter().any(|h| host.strip_prefix(h).is_some_and(|p| p.is_empty() || p.starts_with(':')));
    (good && (!clear || here)).then_some(host)
}

fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .max_redirects(0)
        .tls_config(ureq::tls::TlsConfig::builder().unversioned_rustls_crypto_provider(Arc::new(macca_network::crypto_provider())).build())
        .user_agent(concat!("Macca-Server/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

fn unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

    use macca_listing::open_any;

    use super::*;

    fn convars(list: &[(&str, &str)]) -> Vec<(String, String, bool)> {
        list.iter().map(|(n, v)| ((*n).to_owned(), (*v).to_owned(), false)).collect()
    }

    fn read(list: &[(&str, &str)]) -> Result<Option<Directory>, String> {
        Directory::read(&convars(list), Announcement { name: "Sunset".into(), port: 30130, slots: 64, ..Announcement::default() })
    }

    #[test]
    fn settings_are_read_and_mistakes_are_told() {
        assert!(read(&[]).unwrap().is_none() && read(&[("server_directory", " ")]).unwrap().is_none());
        let url = ("server_directory", "https://Annuaire.exemple.fr/");
        let d = read(&[url, ("server_listed", "1"), ("server_locale", "fr_fr"), ("server_gameType", "race"), ("server_tags", "Voix, débutants,,voix")]).unwrap().unwrap();
        assert_eq!((d.url.as_str(), d.said.directory.as_str()), ("https://Annuaire.exemple.fr", "annuaire.exemple.fr"));
        assert_eq!((d.said.listed, d.said.locale.as_str(), d.said.tags.join("+")), (true, "fr-FR", "voix+débutants".to_owned()));
        assert!(read(&[url]).unwrap().is_some_and(|d| !d.said.listed), "rien n'est listé sans le demander");
        for wrong in [("server_directory", "http://exemple.fr"), ("server_directory", "exemple.fr"), ("server_directory", "https://a.fr/x"), ("server_locale", "français"), ("server_gameType", "tetris"), ("server_publicAddress", "exemple.fr:22")] {
            assert!(read(&[url, wrong]).is_err_and(|e| e.contains(wrong.0)), "{wrong:?}");
        }
        assert_eq!(host("http://127.0.0.1:30180").as_deref(), Some("127.0.0.1:30180"));
        assert_eq!(host("http://127.0.0.1.exemple.fr"), None);
    }

    /// Un annuaire d'essai : il lit chaque annonce, vérifie sa signature, et répond.
    #[test]
    fn it_announces_then_says_goodbye() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (told, heard) = channel();
        std::thread::spawn(move || {
            for mut s in listener.incoming().flatten() {
                let (mut text, mut chunk) = (Vec::new(), [0u8; 4096]);
                let body = loop {
                    let n = s.read(&mut chunk).unwrap();
                    text.extend_from_slice(&chunk[..n]);
                    let t = String::from_utf8_lossy(&text).to_lowercase();
                    if let Some((head, body)) = t.split_once("\r\n\r\n")
                        && let Some(length) = head.split("content-length: ").nth(1).and_then(|l| l.lines().next()?.trim().parse::<usize>().ok())
                        && body.len() >= length
                    {
                        break text[text.len() - length..].to_vec();
                    }
                };
                told.send(open_any::<Announcement>(Purpose::Announcement, &body).unwrap()).unwrap();
                let reply = r#"{"state":"listed","code":"k7m2xq","again":5}"#;
                write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}", reply.len()).unwrap();
            }
        });
        let players = Arc::new(AtomicU32::new(3));
        let now = players.clone();
        let d = read(&[("server_directory", &format!("http://{address}"))]).unwrap().unwrap();
        let key = ServerKey::from_seed(&[7; 32]);
        let public = key.public();
        let announcer = d.announce(key, Arc::new(move || (now.load(Relaxed), 12)));
        let wait = Duration::from_secs(20);
        let (signer, first) = heard.recv_timeout(wait).unwrap();
        assert_eq!((signer, first.players, first.resources, first.slots, first.open, first.directory), (public, 3, 12, 64, true, address.to_string()));
        players.store(4, Relaxed);
        let (_, second) = heard.recv_timeout(wait).unwrap();
        assert!(second.players == 4 && second.time > first.time && second.instance == first.instance && first.instance.len() == 16);
        announcer.leave()();
        let (_, last) = heard.recv_timeout(wait).unwrap();
        assert!(!last.open && last.time > second.time);
    }
}
