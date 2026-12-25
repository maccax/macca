//! La console web du serveur. Le surveillant la porte : elle vit encore
//! quand le serveur est arrêté ou planté. La page n'écoute que cette machine (`console_port`, 0 l'éteint) ; avec `console_remote 1`, un administrateur entre aussi de loin, par le bouton du lanceur. Ce que se disent la
//! page, le surveillant et le serveur : `docs/contracts/console.md`.

mod afar;
mod child;
mod deeds;
mod here;
mod questions;
mod room;
mod tail;
mod tubes;

pub use child::{Shown, attach};
pub use here::Ask;
pub use questions::PATIENCE;
pub use room::State;

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use macca_console::{Door, FILE, Site};
use macca_firewall::Refusal;
use macca_network::{ConsoleEndpoint, Identity};
use macca_resources::Visitor;
use serde_json::{Value, json};

use crate::journal::Journal;
use crate::secrets::Secrets;
use crate::{Arguments, launch, texts};
use afar::Afar;
use deeds::Deeds;
use here::Here;
use questions::Questions;
use room::{DAY_STEP, Line, Room, now};
use tail::Tail;
use tubes::Tubes;

const PORT_CONVAR: &str = "console_port";
const DEFAULT_PORT: u16 = 40120;
const REMOTE_CONVAR: &str = "console_remote";
/// Dans `secrets.cfg`, facultatif : qui le donne porte le principal `console.password`.
const PASSWORD: &str = "console_password";
const PASSWORD_MIN: usize = 8;
/// Ce que dure la recherche de ce qui pèse dans une ressource.
const WHY_SECONDS: u64 = 10;
const SECOND: Duration = Duration::from_secs(1);
/// La porte de loin n'a pas pu s'ouvrir : son port est peut-être encore pris par un programme qui finit.
const AGAIN: Duration = Duration::from_secs(30);
/// Ce qui attend qu'un serveur figé relise son tube ; au-delà, ce qu'on lui dit se perd.
const WAITING: usize = 64;

/// Le tube vers le serveur en marche. Un fil à part y écrit : le surveillant n'attend jamais un serveur qui ne lit plus.
pub struct Link {
    to: SyncSender<Value>,
    /// Ce qu'on lui a dit : quelqu'un regarde ses chiffres.
    watched: bool,
    /// Le port de la porte de loin qu'il connaît.
    door: u16,
    room: Arc<Room>,
    questions: Arc<Questions>,
}

impl Drop for Link {
    fn drop(&mut self) {
        self.room.ends();
        self.questions.server(None);
    }
}

impl Link {
    /// Faux : sa file est pleine, ou il est parti.
    fn send(&self, message: Value) -> bool {
        self.to.try_send(message).is_ok()
    }
}

/// Ce que le surveillant fait à son rythme.
struct Beat {
    journal: Tail,
    /// La dernière seconde comptée, et le dernier point de la courbe.
    second: Instant,
    point: Instant,
    /// De quoi ouvrir la porte de loin dès que la clé du serveur existe : c'est lui qui la fait, à son premier démarrage.
    soon: Option<Soon>,
    afar: Option<ConsoleEndpoint>,
}

struct Soon {
    keeper: Arc<Afar>,
    address: SocketAddr,
    key: PathBuf,
    /// Pas avant.
    at: Instant,
    /// Ce qui l'a empêchée, dit une fois.
    said: String,
}

pub struct Panel {
    room: Arc<Room>,
    deeds: Arc<Deeds>,
    questions: Arc<Questions>,
    journal: Journal,
    /// La courbe des joueurs, gardée d'un lancement à l'autre.
    day: PathBuf,
    beat: Mutex<Beat>,
}

/// Le port choisi par l'exploitant : `set console_port 40120`, dans un cfg ou sur la ligne de commande.
fn port(convars: &[(String, String, bool)]) -> Result<u16, String> {
    launch::count(convars, PORT_CONVAR).map(|port| port.unwrap_or(DEFAULT_PORT))
}

impl Panel {
    /// `None` : éteinte, ou son port est pris (un second serveur sur la machine). Le jeu n'en dépend pas.
    pub fn open(data: &Path, arguments: &Arguments, journal: &Journal, asks: SyncSender<(Option<Visitor>, Ask)>) -> Option<Panel> {
        let convars = launch::read_convars(data, arguments);
        // Une valeur illisible se dit, et la console s'ouvre quand même.
        let port = port(&convars).unwrap_or_else(|e| {
            journal.note(&e);
            DEFAULT_PORT
        });
        if port == 0 {
            return None;
        }
        let day = journal.folder().join("console-day.json");
        let deeds = Arc::new(Deeds::new(journal));
        let room = Arc::new(Room::new(&launch::server_name(data, &convars), env!("CARGO_PKG_VERSION"), deeds.last(), read_day(&day)));
        let here = Here { room: room.clone(), deeds: deeds.clone(), asks, reports: journal.folder().join("crashes") };
        let questions = Arc::new(Questions::default());
        let soon = launch::is_on(&convars, REMOTE_CONVAR).then(|| {
            let password = Secrets::on_disk(data).value(PASSWORD).map(str::to_owned);
            if password.as_ref().is_some_and(|p| p.chars().count() < PASSWORD_MIN) {
                journal.note(&texts::tf("console_password_short", &[&PASSWORD, &PASSWORD_MIN]));
            }
            let keeper = Arc::new(Afar::new(here.clone(), questions.clone(), data.to_path_buf(), arguments.clone(), password));
            Soon { keeper, address: SocketAddr::new(launch::bind_address(&convars), port), key: launch::key_file(data), at: Instant::now(), said: String::new() }
        });
        // Ce qui manque se dit en entier : le port, ou la clé.
        let serve = || -> Result<(), String> {
            let listener = macca_console::listen(port).map_err(|e| texts::tf("console_closed", &[&port, &e]))?;
            // Le port d'abord : lancé deux fois, le second ne prend pas la clé du premier.
            let door = Arc::new(Door::new(data, port).map_err(|e| texts::tf("console_unavailable", &[&e]))?);
            let site = Site { door, names: vec!["127.0.0.1".into(), "localhost".into()], far: Box::new(here) };
            macca_console::serve(site, listener).map_err(|e| texts::tf("console_unavailable", &[&e]))
        };
        if let Err(why) = serve() {
            journal.note(&why);
            return None;
        }
        journal.note(&texts::tf("console_open", &[&port]));
        let beat = Beat { journal: Tail::new(journal.folder()), second: Instant::now(), point: Instant::now(), soon, afar: None };
        Some(Panel { room, deeds, questions, journal: journal.clone(), day, beat: Mutex::new(beat) })
    }

    /// De quoi parler au serveur qui part. Sans eux il joue quand même, mais la page ne saura rien de lui.
    pub fn tubes(&self) -> Option<Tubes> {
        Tubes::new().map_err(|e| self.journal.note(&texts::tf("console_unavailable", &[&e]))).ok()
    }

    /// Un serveur vient de partir : ce qu'il dit arrive aux pages.
    pub fn join(&self, tubes: Tubes) -> Link {
        let (from, mut write) = tubes.ours();
        let (to, asked) = sync_channel(WAITING);
        let (room, voice, questions) = (self.room.clone(), self.room.starts(), self.questions.clone());
        questions.server(Some(to.clone()));
        let hears = move || {
            tubes::each(from, |message| {
                if !questions.hear(&message) {
                    room.hear(voice, &message);
                }
            });
        };
        let _ = std::thread::Builder::new().name("console-hears".into()).spawn(hears);
        let _ = std::thread::Builder::new().name("console-tells".into()).spawn(move || asked.iter().all(|message| tubes::send(&mut write, &message).is_ok()));
        Link { to, watched: false, door: 0, room: self.room.clone(), questions: self.questions.clone() }
    }

    pub fn become_state(&self, state: State) {
        self.room.become_state(state);
    }

    pub fn watched(&self) -> bool {
        self.room.watched()
    }

    pub fn starting(&self) -> bool {
        self.room.state() == State::Starting
    }

    /// Une demande d'une page : au journal des gestes, puis au serveur en marche, s'il y en a un.
    pub fn pass(&self, by: Option<&Visitor>, ask: &Ask, link: Option<&Link>) {
        let signed = |mut message: Value| {
            if let Some(by) = by {
                message["by"] = questions::written(by);
            }
            message
        };
        let (what, detail) = match ask {
            Ask::Restart => ("restart", ""),
            Ask::Stop => ("stop", ""),
            Ask::Start => ("start", ""),
            Ask::Command(line) => ("command", line.as_str()),
            Ask::OpenPort => return self.open_port(),
            Ask::Why(resource) => {
                if let Some(link) = link.filter(|_| self.room.measure(resource, WHY_SECONDS)) {
                    link.send(signed(json!({ "do": "why", "resource": resource, "seconds": WHY_SECONDS })));
                }
                return;
            }
        };
        self.room.deed(self.deeds.write(by, what, detail, None));
        let Some(link) = link else { return };
        match ask {
            Ask::Command(line) => {
                // Ce qui s'est écrit avant elle passe avant elle.
                self.follow_journal(&mut self.beating());
                self.room.lines(vec![Line { at: now(), level: "typed", from: by.map(deeds::called).unwrap_or_default(), text: self.journal.hide(line).into_owned() }]);
                link.send(signed(json!({ "do": "command", "line": line })));
            }
            Ask::Restart | Ask::Stop => {
                self.room.become_state(State::Stopping);
                link.send(json!({ "do": "stop" }));
            }
            _ => {}
        }
    }

    /// Windows demande l'accord de l'administrateur à qui est devant la machine ; la réponse s'écrit au journal, et la page suit.
    fn open_port(&self) {
        let Ok(program) = std::env::current_exe() else { return };
        let Some(port) = self.room.ask_port() else { return };
        let (room, deeds, journal) = (self.room.clone(), self.deeds.clone(), self.journal.clone());
        let ask = move || {
            // La page l'explique dans sa langue.
            let (code, why) = match macca_firewall::ask(&program, port) {
                Ok(()) => {
                    room.port_answered(port, "");
                    room.deed(deeds.write(None, "port", &port.to_string(), None));
                    return journal.note(&texts::tf("firewall_opened", &[&port]));
                }
                Err(Refusal::Consent | Refusal::Administrator) => ("consent", texts::t("firewall_no_consent")),
                Err(Refusal::Ruled) => ("ruled", texts::t("firewall_ruled")),
                Err(Refusal::Windows(code)) => ("other", macca_firewall::words(code)),
            };
            journal.note(&texts::tf("firewall_refused", &[&port, &why]));
            room.port_answered(port, code);
        };
        if let Err(e) = std::thread::Builder::new().name("console-port".into()).spawn(ask) {
            self.journal.note(&texts::tf("firewall_refused", &[&port, &e]));
            self.room.port_answered(port, "other");
        }
    }

    /// Ce qui est arrivé au serveur : `docs/contracts/console.md`.
    pub fn happened(&self, what: &str, detail: &str, report: Option<&Path>) {
        let report = report.and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned());
        self.room.deed(self.deeds.write(None, what, detail, report.as_deref()));
    }

    fn beating(&self) -> MutexGuard<'_, Beat> {
        self.beat.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn follow_journal(&self, beat: &mut Beat) {
        self.room.lines(beat.journal.read());
    }

    /// La porte de loin s'ouvre une fois la clé du serveur faite. Le surveillant la lit, ne la crée jamais.
    fn open_from_afar(&self, beat: &mut Beat) {
        // Vide, le serveur est en train de l'écrire.
        let ready = |s: &&mut Soon| Instant::now() >= s.at && s.key.metadata().is_ok_and(|m| m.len() > 0);
        let Some(soon) = beat.soon.as_mut().filter(ready) else { return };
        let open = Identity::read(&soon.key).and_then(|key| ConsoleEndpoint::listen(soon.address, &key, env!("CARGO_PKG_VERSION"), soon.keeper.clone()));
        match open {
            Ok(point) => {
                self.journal.note(&texts::tf("console_remote_open", &[&point.address()]));
                (beat.afar, beat.soon) = (Some(point), None);
            }
            Err(e) => {
                soon.at = Instant::now() + AGAIN;
                if soon.said != e {
                    self.journal.note(&texts::tf("console_remote_closed", &[&soon.address, &e]));
                    soon.said = e;
                }
            }
        }
    }

    /// Appelé sans cesse par le surveillant : le journal chaque fois, le reste une fois par seconde.
    pub fn beat(&self, link: Option<&mut Link>) {
        let mut beat = self.beating();
        self.follow_journal(&mut beat);
        if beat.second.elapsed() < SECOND {
            return;
        }
        beat.second = Instant::now();
        self.open_from_afar(&mut beat);
        if self.room.listen_for_life() {
            self.happened("stuck", "", None);
        }
        if beat.point.elapsed() >= DAY_STEP {
            beat.point = Instant::now();
            let _ = std::fs::write(&self.day, json!({ "at": now(), "points": self.room.point() }).to_string());
        }
        let Some(link) = link else { return };
        // Le serveur ne compte ses chiffres que si quelqu'un regarde.
        let watched = self.room.watched();
        if link.watched != watched && link.send(json!({ "do": "watch", "on": watched })) {
            link.watched = watched;
            if !watched {
                self.room.forget_numbers();
            }
        }
        // Il ne dit la porte de loin à ses joueurs qu'une fois ouverte pour de bon.
        let door = beat.afar.as_ref().map_or(0, |p| p.address().port());
        if link.door != door && link.send(json!({ "do": "door", "port": door })) {
            link.door = door;
        }
    }
}

/// La courbe d'avant, avec un trou pour le temps où personne ne la tenait.
fn read_day(path: &Path) -> Vec<Option<u64>> {
    let read = || -> Option<Vec<Option<u64>>> {
        let all: Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
        let gone = now().saturating_sub(all.get("at")?.as_u64()?) / DAY_STEP.as_millis() as u64;
        let mut points: Vec<Option<u64>> = all.get("points")?.as_array()?.iter().map(Value::as_u64).collect();
        points.extend(std::iter::repeat_n(None, gone.min(1_000) as usize));
        Some(points)
    };
    read().unwrap_or_default()
}

/// `macca-server --console` : demande un lien au surveillant de ce serveur, l'écrit, et l'ouvre quand il y a un écran.
pub fn enter(arguments: &Arguments) -> std::process::ExitCode {
    let link = arguments.data_folder().and_then(|data| {
        let (port, machine) = macca_console::left_by_the_door(&data).map_err(|e| match e.kind() {
            // Un autre compte de la machine : dire qu'il ne tourne pas serait faux.
            std::io::ErrorKind::PermissionDenied => texts::tf("console_other_account", &[&data.join(FILE).display()]),
            _ => texts::t("console_not_running"),
        })?;
        ask_link(port, &machine).ok_or_else(|| texts::t("console_not_running")).map(|link| format!("http://127.0.0.1:{port}/#key-{link}"))
    });
    match link {
        Ok(link) => {
            println!("{}\n{link}", texts::t("console_link"));
            // Les essais ne montrent rien à l'écran.
            if !cfg!(debug_assertions) || std::env::var_os("MACCA_DEV_NO_BROWSER").is_none() {
                open_browser(&link);
            }
            std::process::ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            if own_window() {
                eprintln!("{}", texts::t("press_enter"));
                let _ = std::io::stdin().read_line(&mut String::new());
            }
            std::process::ExitCode::FAILURE
        }
    }
}

/// Ouverte par le raccourci du Bureau, cette fenêtre se fermerait avant qu'on ait pu lire.
fn own_window() -> bool {
    #[cfg(windows)]
    {
        let mut one = [0u32; 1];
        // SAFETY: un tableau à nous, d'une place, et sa taille ; le compte rendu dit combien de programmes partagent la console.
        unsafe { windows_sys::Win32::System::Console::GetConsoleProcessList(one.as_mut_ptr(), 1) == 1 }
    }
    #[cfg(unix)]
    false
}

fn ask_link(port: u16, machine: &str) -> Option<String> {
    use std::io::{Read, Write};
    let body = json!({ "machine": machine }).to_string();
    let mut stream = std::net::TcpStream::connect_timeout(&(std::net::Ipv4Addr::LOCALHOST, port).into(), SECOND).ok()?;
    stream.set_read_timeout(Some(3 * SECOND)).ok()?;
    write!(stream, "POST /api/link HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: {}\r\n\r\n{body}", body.len()).ok()?;
    let mut answer = String::new();
    stream.take(4096).read_to_string(&mut answer).ok()?;
    let (head, body) = answer.split_once("\r\n\r\n")?;
    let body: Value = serde_json::from_str(body).ok().filter(|_| head.starts_with("HTTP/1.1 200"))?;
    Some(body.get("link")?.as_str()?.to_owned())
}

#[cfg(windows)]
fn open_browser(link: &str) {
    // Le navigateur choisi dans Windows, sans passer par un interprète de commandes.
    let _ = std::process::Command::new("rundll32.exe").args(["url.dll,FileProtocolHandler", link]).spawn();
}

#[cfg(unix)]
fn open_browser(link: &str) {
    // Une machine louée n'a pas d'écran : le lien écrit suffit.
    if std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some() {
        let _ = std::process::Command::new("xdg-open").arg(link).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_players_curve_keeps_a_hole_for_the_time_away() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("day.json");
        assert!(read_day(&path).is_empty());
        let hour_ago = now() - 3_600_000;
        std::fs::write(&path, json!({ "at": hour_ago, "points": [3, null, 8] }).to_string()).unwrap();
        assert_eq!(read_day(&path), [Some(3), None, Some(8), None, None, None, None, None, None]);
        std::fs::write(&path, "abimé").unwrap();
        assert!(read_day(&path).is_empty());
    }

    /// Lancé deux fois par mégarde : la clé du premier vaut toujours.
    #[test]
    fn a_second_server_never_takes_the_key_of_the_first() {
        let folder = tempfile::tempdir().unwrap();
        let busy = macca_console::listen(0).unwrap();
        let port = busy.local_addr().unwrap().port();
        std::fs::write(folder.path().join("server.cfg"), format!("set console_port {port}\n")).unwrap();
        std::fs::write(folder.path().join(FILE), "la clé du premier").unwrap();
        let journal = Journal::new(&folder.path().join("logs"), Vec::new()).unwrap();
        assert!(Panel::open(folder.path(), &Arguments::default(), &journal, sync_channel(1).0).is_none());
        assert_eq!(std::fs::read_to_string(folder.path().join(FILE)).unwrap(), "la clé du premier");
    }
}
