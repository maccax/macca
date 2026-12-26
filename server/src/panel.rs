//! La console web du serveur. Le surveillant la porte : elle vit encore
//! quand le serveur est arrêté ou planté. La page n'écoute que cette machine (`console_port`, 0 l'éteint) ; avec `console_remote 1`, un administrateur entre aussi de loin, par le bouton du lanceur. Ce que se disent la
//! page, le surveillant et le serveur : `docs/contracts/console.md`.

mod afar;
mod book;
mod child;
mod deeds;
mod here;
mod questions;
mod room;
mod schedule;
mod tail;
mod tubes;

pub use child::{Shown, Voice, attach};
pub use here::Ask;
pub use questions::PATIENCE;
pub use room::State;

use std::cell::Cell;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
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
use book::Book;
use deeds::Deeds;
use here::Here;
use questions::Questions;
use room::{DAY_STEP, Line, Room, now};
use schedule::{Due, Schedule};
use tail::Tail;
use tubes::Tubes;

const PORT_CONVAR: &str = "console_port";
const DEFAULT_PORT: u16 = 40120;
const REMOTE_CONVAR: &str = "console_remote";
/// Dans `secrets.cfg`, facultatif : qui le donne porte le principal `console.password`.
const PASSWORD: &str = "console_password";
const PASSWORD_MIN: usize = 8;
/// À 0, rien ne se garde de ceux qui sont venus.
const HISTORY: &str = "console_playerHistory";
/// À 0, un serveur figé reste figé jusqu'à ce que quelqu'un le redémarre.
const FROZEN: &str = "server_restartFrozen";
/// Le surveillant repasse plusieurs fois par seconde : un trou plus long, la machine dormait.
const SLEPT: Duration = Duration::from_secs(30);
/// Ce que dure la recherche de ce qui pèse dans une ressource.
const WHY_SECONDS: u64 = 10;
const SECOND: Duration = Duration::from_secs(1);
/// La porte de loin n'a pas pu s'ouvrir : son port est peut-être encore pris par un programme qui finit.
const AGAIN: Duration = Duration::from_secs(30);
/// Ce qui attend qu'un serveur figé relise son tube ; au-delà, ce qu'on lui dit se perd.
const WAITING: usize = 64;
/// Ce qu'on laisse à la lecture de ce qu'un serveur a dit avant de finir : un programme qu'il aurait lancé peut tenir son tube ouvert.
const LAST_WORDS: Duration = Duration::from_secs(2);

/// Le tube vers le serveur en marche. Un fil à part y écrit : le surveillant n'attend jamais un serveur qui ne lit plus.
pub struct Link {
    to: SyncSender<Value>,
    /// Ce qu'on lui a dit : quelqu'un regarde ses chiffres.
    watched: bool,
    /// Le port de la porte de loin qu'il connaît.
    door: u16,
    /// Il doit s'arrêter et ne l'a pas encore lu, sa file était pleine : perdu, l'ordre laisserait le temps passer, et il serait coupé sans avoir rien rangé.
    stop: Cell<bool>,
    room: Arc<Room>,
    book: Option<Book>,
    questions: Arc<Questions>,
    /// Se ferme quand tout ce que le serveur a dit est lu.
    heard: Receiver<()>,
}

impl Drop for Link {
    fn drop(&mut self) {
        // Il est parti, et son tube s'est fermé avec lui : ses derniers mots y sont encore, une expulsion juste avant l'arrêt par exemple.
        let _ = self.heard.recv_timeout(LAST_WORDS);
        let stayed = self.room.ends();
        if let Some(book) = &self.book {
            book.write(stayed, |_| {});
        }
        self.questions.server(None);
    }
}

impl Link {
    /// Faux : sa file est pleine, ou il est parti.
    fn send(&self, message: Value) -> bool {
        self.to.try_send(message).is_ok()
    }

    fn stop(&self) {
        self.stop.set(!self.send(json!({ "do": "stop" })));
    }
}

/// Ce que le surveillant fait à son rythme.
struct Beat {
    journal: Tail,
    /// La dernière seconde comptée, et le dernier point de la courbe.
    second: Instant,
    point: Instant,
    /// Il tournait et ne répond plus : à couper, tant que c'est vrai.
    frozen: bool,
    /// De quoi ouvrir la porte de loin dès que la clé du serveur existe : c'est lui qui la fait, à son premier démarrage.
    soon: Option<Soon>,
    afar: Option<ConsoleEndpoint>,
    /// L'adresse et la clé avec lesquelles elle s'est ouverte.
    opened: Option<(SocketAddr, Vec<u8>)>,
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
    /// Ce que montrent ses pages, ici ou de loin ; et le port où elle s'est ouverte.
    here: Here,
    port: u16,
    room: Arc<Room>,
    deeds: Arc<Deeds>,
    questions: Arc<Questions>,
    journal: Journal,
    book: Option<Book>,
    schedule: Arc<Mutex<Schedule>>,
    /// Où le surveillant attend ce qu'on lui demande : l'heure d'un redémarrage y passe comme le geste d'une page.
    asks: SyncSender<(Option<Visitor>, Ask)>,
    restart_frozen: bool,
    /// La courbe des joueurs, gardée d'un lancement à l'autre.
    day: PathBuf,
    beat: Mutex<Beat>,
}

/// Le programme finit : ce que ses joueurs ont joué est écrit.
impl Drop for Panel {
    fn drop(&mut self) {
        if let Some(book) = &self.book {
            book.settle();
        }
    }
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
        let book = (!launch::is_off(&convars, HISTORY)).then(|| Book::open(data.join("players.db"), journal.clone()));
        let can = if book.is_some() { vec!["online", "history", "warn", "announce", "schedule"] } else { vec!["online", "warn", "announce", "schedule"] };
        let room = Arc::new(Room::new(&launch::server_name(data, &convars), env!("CARGO_PKG_VERSION"), deeds.last(), read_day(&day), can));
        let schedule = Schedule::open(data.join("console.json"));
        room.schedule(schedule.shown());
        let schedule = Arc::new(Mutex::new(schedule));
        let here = Here { room: room.clone(), deeds: deeds.clone(), asks: asks.clone(), schedule: schedule.clone(), reports: journal.folder().join("crashes"), bans: launch::bans_file(data), book: book.clone() };
        let questions = Arc::new(Questions::default());
        // Ce qui manque se dit en entier : le port, ou la clé.
        let serve = || -> Result<(), String> {
            let listener = macca_console::listen(port).map_err(|e| texts::tf("console_closed", &[&port, &e]))?;
            // Le port d'abord : lancé deux fois, le second ne prend pas la clé du premier.
            let door = Arc::new(Door::new(data, port).map_err(|e| texts::tf("console_unavailable", &[&e]))?);
            let site = Site { door, names: vec!["127.0.0.1".into(), "localhost".into()], far: Box::new(here.clone()) };
            macca_console::serve(site, [listener]).map_err(|e| texts::tf("console_unavailable", &[&e]))
        };
        if let Err(why) = serve() {
            journal.note(&why);
            return None;
        }
        journal.note(&texts::tf("console_open", &[&port]));
        let beat = Beat { journal: Tail::new(journal.folder()), second: Instant::now(), point: Instant::now(), frozen: false, soon: None, afar: None, opened: None };
        let restart_frozen = !launch::is_off(&convars, FROZEN);
        Some(Panel { here, port, room, deeds, questions, journal: journal.clone(), book, schedule, asks, restart_frozen, day, beat: Mutex::new(beat) })
    }

    /// Avant chaque départ du serveur : la porte de loin, telle que ses réglages la disent maintenant. Éteinte, d'une autre adresse, ou la clé du serveur remplacée : elle se ferme, et se rouvre s'il le faut.
    pub fn renew(&self, data: &Path, arguments: &Arguments) {
        let convars = launch::read_convars(data, arguments);
        let mut beat = self.beating();
        if !launch::is_on(&convars, REMOTE_CONVAR) {
            (beat.afar, beat.soon, beat.opened) = (None, None, None);
            return;
        }
        // Le port des joueurs ne se partage pas : ouverte la première, la porte empêcherait le serveur de démarrer.
        if launch::count::<u16>(&convars, "network_port").ok().flatten().unwrap_or(launch::DEFAULT_PORT) == self.port {
            self.journal.note(&texts::tf("console_port_taken", &[&self.port]));
            (beat.afar, beat.soon, beat.opened) = (None, None, None);
            return;
        }
        if Secrets::on_disk(data).value(PASSWORD).is_some_and(|p| p.chars().count() < PASSWORD_MIN) {
            self.journal.note(&texts::tf("console_password_short", &[&PASSWORD, &PASSWORD_MIN]));
        }
        let (address, key) = (SocketAddr::new(launch::bind_address(&convars), self.port), launch::key_file(data));
        if beat.afar.is_some() && beat.opened.as_ref().is_some_and(|(a, k)| *a == address && std::fs::read(&key).is_ok_and(|now| now == *k)) {
            return;
        }
        let keeper = Arc::new(Afar::new(self.here.clone(), self.questions.clone(), data.to_path_buf(), arguments.clone()));
        (beat.afar, beat.opened) = (None, None);
        beat.soon = Some(Soon { keeper, address, key, at: Instant::now(), said: String::new() });
    }

    /// De quoi parler au serveur qui part. Sans eux il joue quand même, mais la page ne saura rien de lui.
    pub fn tubes(&self) -> Option<Tubes> {
        Tubes::new().map_err(|e| self.journal.note(&texts::tf("console_unavailable", &[&e]))).ok()
    }

    /// Un serveur vient de partir : ce qu'il dit arrive aux pages.
    pub fn join(&self, tubes: Tubes) -> Link {
        let (from, mut write) = tubes.ours();
        let (to, asked) = sync_channel(WAITING);
        let (room, voice, questions, book) = (self.room.clone(), self.room.starts(), self.questions.clone(), self.book.clone());
        questions.server(Some(to.clone()));
        let (reading, heard) = sync_channel(0);
        let hears = move || {
            let _reading: SyncSender<()> = reading;
            tubes::each(from, |message| {
                if questions.hear(&message) {
                    return;
                }
                if message.get("happened").is_none() {
                    return room.hear(voice, &message);
                }
                let entries = room.happened(voice, &message);
                if let Some(book) = &book {
                    let room = room.clone();
                    book.write(entries, move |known| room.known(known));
                }
            });
        };
        let _ = std::thread::Builder::new().name("console-hears".into()).spawn(hears);
        let _ = std::thread::Builder::new().name("console-tells".into()).spawn(move || asked.iter().all(|message| tubes::send(&mut write, &message).is_ok()));
        Link { to, watched: false, door: 0, stop: Cell::new(false), room: self.room.clone(), book: self.book.clone(), questions: self.questions.clone(), heard }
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
            Ask::Restart => ("restart", String::new()),
            Ask::Stop => ("stop", String::new()),
            Ask::Start => ("start", String::new()),
            Ask::Command(line) => ("command", line.clone()),
            Ask::Decide(d) => (here::verb(d.what), here::detail(d)),
            Ask::Planned => ("planned", String::new()),
            // Réglées par `Here` : elles ne passent pas par ici.
            Ask::Hours(_) | Ask::Skip(_) => return,
            Ask::OpenPort => return self.open_port(),
            Ask::Why(resource) => {
                if let Some(link) = link.filter(|_| self.room.measure(resource, WHY_SECONDS)) {
                    link.send(signed(json!({ "do": "why", "resource": resource, "seconds": WHY_SECONDS })));
                }
                return;
            }
        };
        // Un secret changé depuis le départ du serveur, puis tapé par mégarde dans une commande ou une raison, ne s'écrit pas non plus.
        if let (false, Some(data)) = (detail.is_empty(), self.journal.folder().parent()) {
            self.journal.mask_also(Secrets::on_disk(data).to_hide());
        }
        self.room.deed(self.deeds.write(by, what, &detail, None));
        let Some(link) = link else { return };
        match ask {
            Ask::Command(line) => {
                // Ce qui s'est écrit avant elle passe avant elle.
                self.follow_journal(&mut self.beating());
                self.room.lines(vec![Line { at: now(), level: "typed", from: by.map(deeds::called).unwrap_or_default(), text: self.journal.hide(line).into_owned() }]);
                link.send(signed(json!({ "do": "command", "line": line })));
            }
            Ask::Decide(d) => {
                link.send(signed(here::decision(d)));
            }
            Ask::Restart | Ask::Stop | Ask::Planned => {
                self.room.become_state(State::Stopping);
                link.stop();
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
                let opened = std::fs::read(&soon.key).ok().map(|key| (soon.address, key));
                (beat.afar, beat.soon, beat.opened) = (Some(point), None, opened);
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

    /// L'heure d'un redémarrage prévu : les joueurs présents sont prévenus, puis il a lieu, si le serveur tourne. Arrêté par quelqu'un, il le reste.
    fn follow_schedule(&self, link: Option<&Link>) {
        let mut schedule = self.schedule.lock().unwrap_or_else(|e| e.into_inner());
        let (due, moved) = schedule.beat(now() as i64);
        if moved {
            self.room.schedule(schedule.shown());
        }
        match due {
            // Figé, il le dirait en se réveillant, à la mauvaise heure.
            Some(Due::Warn(minutes)) if self.room.players() > 0 && self.room.state() == State::Running => {
                if let Some(link) = link {
                    link.send(json!({ "do": "restarting", "minutes": minutes }));
                }
            }
            Some(Due::Restart) if self.room.state() == State::Running => drop(self.asks.try_send((None, Ask::Planned))),
            _ => {}
        }
    }

    /// Appelé sans cesse par le surveillant : le journal chaque fois, le reste une fois par seconde. Vrai : le serveur est figé, et l'exploitant veut qu'il soit relancé.
    #[must_use]
    pub fn beat(&self, link: Option<&mut Link>) -> bool {
        if let Some(link) = link.as_ref().filter(|l| l.stop.get()) {
            link.stop();
        }
        let mut beat = self.beating();
        self.follow_journal(&mut beat);
        let gap = beat.second.elapsed();
        if gap < SECOND {
            return false;
        }
        beat.second = Instant::now();
        if gap > SLEPT {
            self.room.slept();
        }
        self.open_from_afar(&mut beat);
        let stuck = self.room.listen_for_life();
        if stuck.is_some() {
            self.happened("stuck", "", None);
        }
        self.follow_schedule(link.as_deref());
        // Pas pendant qu'il démarre : une base lente ou des centaines de ressources n'en font pas un serveur figé.
        beat.frozen = self.restart_frozen && (stuck == Some(State::Running) || beat.frozen && self.room.state() == State::Stuck);
        if beat.point.elapsed() >= DAY_STEP {
            beat.point = Instant::now();
            let _ = std::fs::write(&self.day, json!({ "at": now(), "points": self.room.point() }).to_string());
            if let Some(book) = &self.book {
                book.write(self.room.stayed(), |_| {});
            }
        }
        let Some(link) = link else { return false };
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
        // Relu au dernier moment : il a pu revenir pendant tout cela.
        beat.frozen && self.room.state() == State::Stuck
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
