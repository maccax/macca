//! Les pages ouvertes sur cette machine : ce qu'elles voient, ce qu'elles demandent. Qui entre par le lien a les droits de la fenêtre du serveur.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::SyncSender;
use std::time::Duration;

use macca_console::{Far, News, Reply};
use macca_resources::Visitor;
use serde_json::Value;

use super::deeds::Deeds;
use super::room::{Room, State, Watcher};
use crate::console::{Action, understand};

/// Ce qu'une page demande au surveillant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    Command(String),
    Restart,
    Stop,
    Start,
    Why(String),
    /// Laisser entrer les joueurs par le pare-feu de Windows.
    OpenPort,
}

impl Ask {
    /// `None` : cela ne veut rien dire.
    pub fn read(what: &Value) -> Option<Ask> {
        let word = |key: &str| what.get(key).and_then(Value::as_str).unwrap_or_default().trim();
        // Une commande est une ligne : un retour à la ligne en ferait deux.
        let line = |key: &str| Some(word(key).to_owned()).filter(|l| !l.is_empty() && !l.chars().any(char::is_control));
        Some(match word("do") {
            "command" => {
                let line = line("line")?;
                // `quit` tapé dans la page : le serveur s'arrête, la page reste pour le démarrer.
                if understand(&line) == Action::Quit { Ask::Stop } else { Ask::Command(line) }
            }
            "restart" => Ask::Restart,
            "stop" => Ask::Stop,
            "start" => Ask::Start,
            // Il ira entre guillemets dans une ligne de commande : il n'en sort pas.
            "why" => Ask::Why(line("resource").filter(|name| !name.contains(['"', '\\']))?),
            "open_port" => Ask::OpenPort,
            _ => return None,
        })
    }

    /// Dans l'état où est le serveur.
    fn makes_sense(&self, state: State) -> bool {
        match self {
            Ask::Start => state == State::Stopped,
            Ask::Restart => state != State::Stopping,
            Ask::Stop => matches!(state, State::Starting | State::Running | State::Stuck),
            Ask::Command(_) | Ask::Why(_) | Ask::OpenPort => state == State::Running,
        }
    }
}

#[derive(Clone)]
pub struct Here {
    pub room: Arc<Room>,
    pub deeds: Arc<Deeds>,
    /// Le surveillant, qui fait ce qu'elles demandent ; sans personne : cette machine.
    pub asks: SyncSender<(Option<Visitor>, Ask)>,
    /// Le dossier des relevés de plantage.
    pub reports: PathBuf,
}

impl Here {
    pub fn act(&self, by: Option<Visitor>, ask: Ask) -> Reply {
        // Une mesure à la fois : la seconde le sait, au lieu d'attendre un résultat qui ne viendra pas.
        let free = match ask {
            Ask::Why(_) => !self.room.measures(),
            // De loin, personne n'est devant l'écran où Windows demande son accord.
            Ask::OpenPort => by.is_none() && self.room.shut_port().is_some(),
            _ => true,
        };
        if free && ask.makes_sense(self.room.state()) && self.asks.try_send((by, ask)).is_ok() { Reply::Done } else { Reply::NotNow }
    }

    /// Un geste qui ne passe pas par le surveillant.
    pub fn note(&self, by: Option<&Visitor>, what: &str, detail: &str) {
        self.room.deed(self.deeds.write(by, what, detail, None));
    }
}

impl Far for Here {
    fn watch(&self) -> Result<Box<dyn News>, Reply> {
        Ok(Box::new(self.room.watch()))
    }

    fn ask(&self, what: &Value) -> Reply {
        Ask::read(what).map_or(Reply::Wrong, |ask| self.act(None, ask))
    }

    /// Par son nom exact dans le dossier : ce que demande la page ne devient jamais un chemin.
    fn report(&self, name: &str) -> Option<Vec<u8>> {
        let found = std::fs::read_dir(&self.reports).ok()?.flatten().find(|e| e.file_name().to_str() == Some(name) && e.file_type().is_ok_and(|t| t.is_file()))?;
        std::fs::read(found.path()).ok()
    }

    fn entered(&self) {
        self.note(None, "entry", "");
    }
}

impl News for Watcher {
    fn next(&mut self, patience: Duration) -> Option<Vec<Arc<str>>> {
        Some(self.news(patience))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{Receiver, sync_channel};

    use serde_json::json;

    use crate::journal::Journal;

    use super::*;

    fn here() -> (Here, Receiver<(Option<Visitor>, Ask)>, tempfile::TempDir) {
        let folder = tempfile::tempdir().unwrap();
        let (asks, asked) = sync_channel(4);
        let room = Arc::new(Room::new("Essai", "0.7.0", Vec::new(), Vec::new()));
        (Here { room, deeds: Arc::new(Deeds::new(&Journal::new(folder.path(), Vec::new()).unwrap())), asks, reports: folder.path().join("crashes") }, asked, folder)
    }

    #[test]
    fn a_button_only_does_what_makes_sense() {
        use State::{Running, Starting, Stopped, Stopping, Stuck};
        let when = |ask: Ask| [Starting, Running, Stopping, Stopped, Stuck].map(|s| ask.makes_sense(s));
        assert_eq!(when(Ask::Start), [false, false, false, true, false]);
        assert_eq!(when(Ask::Restart), [true, true, false, true, true]);
        assert_eq!(when(Ask::Stop), [true, true, false, false, true]);
        assert_eq!(when(Ask::Command("x".into())), [false, true, false, false, false]);
    }

    #[test]
    fn a_request_is_one_line_or_nothing() {
        let (here, asked, _folder) = here();
        here.room.become_state(State::Running);
        let command = |line: &str| here.ask(&json!({ "do": "command", "line": line }));
        for wrong in ["", "  ", "a\nquit", "a\rb", "a\u{0}b"] {
            assert_eq!(command(wrong), Reply::Wrong, "{wrong:?}");
        }
        assert!([json!(null), json!({ "do": "tout" }), json!({ "do": "why" }), json!({ "do": "why", "resource": "garage\" 60" }), json!({ "do": 3 }), json!([])].iter().all(|w| here.ask(w) == Reply::Wrong));
        assert_eq!((command(" restart garage "), here.ask(&json!({ "do": "why", "resource": "garage" })), here.ask(&json!({ "do": "start" }))), (Reply::Done, Reply::Done, Reply::NotNow));
        assert_eq!(command("QUIT"), Reply::Done);
        assert_eq!(asked.try_iter().collect::<Vec<_>>(), [Ask::Command("restart garage".into()), Ask::Why("garage".into()), Ask::Stop].map(|a| (None, a)), "« quit » garde la page");
    }

    #[test]
    fn a_request_that_nobody_will_do_is_refused_at_once() {
        let (here, asked, _folder) = here();
        here.room.become_state(State::Running);
        let why = || here.ask(&json!({ "do": "why", "resource": "garage" }));
        assert_eq!(why(), Reply::Done);
        assert!(here.room.measure("garage", 10));
        assert_eq!(why(), Reply::NotNow, "une mesure à la fois");
        let commands: Vec<Reply> = (0..5).map(|_| here.ask(&json!({ "do": "command", "line": "help" }))).collect();
        assert_eq!((commands.iter().filter(|r| **r == Reply::Done).count(), commands[4], asked.try_iter().count()), (3, Reply::NotNow, 4), "la file est pleine : elle ne grandit pas");
    }

    #[test]
    fn a_port_opens_only_when_it_is_shut() {
        let (here, asked, _folder) = here();
        here.room.become_state(State::Running);
        let open = || here.ask(&json!({ "do": "open_port" }));
        assert_eq!(open(), Reply::NotNow);
        here.room.hear(0, &json!({ "hello": { "port": 30121, "shut": ["TCP"] } }));
        assert_eq!((open(), asked.try_recv()), (Reply::Done, Ok((None, Ask::OpenPort))));
        let zoe = Visitor { name: "Zoé".into(), principals: vec!["identifier.macca:0a".into()] };
        assert_eq!(here.act(Some(zoe), Ask::OpenPort), Reply::NotNow, "de loin");
    }

    #[test]
    fn a_report_by_its_name_never_by_a_path() {
        let (here, _asked, folder) = here();
        std::fs::create_dir_all(here.reports.join("dossier")).unwrap();
        std::fs::write(here.reports.join("crash-1.txt"), "pourquoi").unwrap();
        std::fs::write(folder.path().join("console.key"), "secret").unwrap();
        assert_eq!(here.report("crash-1.txt").as_deref(), Some(b"pourquoi".as_slice()));
        for name in ["../console.key", "..\\console.key", "..%2Fconsole.key", "", ".", "dossier", "crash-2.txt", "C:/Windows/win.ini"] {
            assert!(here.report(name).is_none(), "{name}");
        }
    }
}
