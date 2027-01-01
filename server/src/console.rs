//! La console du serveur : chaque ligne tapée est une commande, dans sa fenêtre comme dans sa page web. `quit` (`exit`) l'arrête proprement ; `help`,
//! `resmon` et `resources` répondent ici depuis le relevé ; le reste part au fil du serveur. Les réponses vont aussi au journal.

use std::io::BufRead;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use macca_resources::client::Snapshot;
use macca_resources::server::Input;
use macca_resources::output::Output;
use macca_resources::{Afar, Decision, Visitor, Wish};

use crate::{panel, texts};

/// Les commandes du serveur lui-même, celles que la page web propose avec celles des ressources (`docs/reference/commands`).
pub const COMMANDS: [&str; 32] = [
    "add_ace", "add_principal", "announce", "ban", "bans", "creations", "database", "ensure", "eventmon", "exec", "help", "kick", "list_aces", "list_principals", "profiler", "quit", "refresh", "remove_ace", "remove_principal", "resmon",
    "resources", "restart", "set", "setr", "sets", "start", "status", "stop", "test_ace", "unban", "warn", "why",
];

/// Les lignes de `help`, dans l'ordre.
const HELP: [&str; 20] = [
    "help_1", "help_2", "help_3", "help_4", "help_13", "help_5", "help_10", "help_11", "help_creations", "help_notices", "help_14", "help_rights", "help_12", "help_profiler", "help_eventmon", "help_why", "help_6", "help_7", "help_8",
    "help_9",
];

/// Les lignes de `status` : une par joueur connecté (numéro, adresse, aller-retour), données par le réseau.
pub type Players = Arc<dyn Fn() -> Vec<String> + Send + Sync>;

/// Les lignes de `database` : la base répond-elle, et sinon pourquoi.
pub type Test = Arc<dyn Fn() -> Vec<String> + Send + Sync>;

/// Les réponses de `creations`, d'après ce qui suit la commande.
pub type Asked = Arc<dyn Fn(&str) -> Vec<String> + Send + Sync>;

/// Ce que fait une ligne de commande.
#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Nothing,
    Quit,
    Help,
    Resmon,
    List,
    /// Les joueurs connectés.
    Status,
    /// L'essai de la base de données.
    Database,
    /// Les créations signées ; ce qui suit la commande.
    Creations(String),
    /// Pour le fil du serveur.
    Server(String),
}

pub fn understand(line: &str) -> Action {
    let line = line.trim();
    let Some(first) = line.split_whitespace().next().map(str::to_lowercase) else { return Action::Nothing };
    match first.as_str() {
        "quit" | "exit" => Action::Quit,
        "help" => Action::Help,
        "resmon" => Action::Resmon,
        "resources" | "list" => Action::List,
        "status" | "players" | "joueurs" => Action::Status,
        "database" => Action::Database,
        "creations" => Action::Creations(line[first.len()..].trim().to_owned()),
        _ => Action::Server(line.to_owned()),
    }
}

/// De quoi répondre à une ligne, d'où qu'elle vienne.
pub struct Console {
    pub inputs: Sender<Input>,
    pub snapshot: Arc<Mutex<Snapshot>>,
    pub players: Players,
    pub database: Test,
    pub creations: Asked,
    pub output: Output,
}

impl Console {
    /// Fait ce que dit une ligne. Faux : le serveur s'arrête, plus rien ne sert d'être tapé.
    pub fn run(&self, line: &str) -> bool {
        let output = &self.output;
        match understand(line) {
            Action::Nothing => {}
            Action::Quit => {
                let _ = self.inputs.send(Input::Stop);
                return false;
            }
            Action::Help => {
                output.line(&texts::t("help_title"));
                for key in HELP {
                    output.line(&format!("  {}", texts::t(key)));
                }
            }
            Action::Resmon => {
                for l in macca_resources::resmon::array(&self.lines()) {
                    output.line(&l);
                }
            }
            Action::Status => {
                let lines = (self.players)();
                if lines.is_empty() {
                    output.line(&texts::t("no_players"));
                } else {
                    output.line(&texts::tf("status_title", &[&lines.len()]));
                }
                for l in lines {
                    output.line(&l);
                }
            }
            Action::Database => {
                for l in (self.database)() {
                    output.line(&l);
                }
            }
            Action::Creations(words) => {
                for l in (self.creations)(&words) {
                    output.line(&l);
                }
            }
            Action::List => {
                let lines = self.lines();
                if lines.is_empty() {
                    output.line(&texts::t("no_resources"));
                }
                for l in lines {
                    output.line(&texts::tf("resource_line", &[&l.resource, &l.threads, &l.handlers]));
                }
            }
            Action::Server(text) => return self.inputs.send(Input::Command(text)).is_ok(),
        }
        true
    }

    /// Une question au fil des scripts, qui tient les droits ; sa réponse arrivera là, quand il pourra.
    pub fn ask(&self, by: &Visitor, wish: Wish) -> Receiver<Vec<bool>> {
        let (answer, said) = channel();
        let _ = self.inputs.send(Input::Afar(Afar { by: Some(by.clone()), wish, answer }));
        said
    }

    /// Sa réponse, tout de suite ; vide s'il ne la donne pas.
    fn answered(&self, by: &Visitor, wish: Wish) -> Vec<bool> {
        self.ask(by, wish).recv_timeout(panel::PATIENCE).unwrap_or_default()
    }

    /// Avertir, expulser, bannir, débannir. Sans personne : une page de cette machine, qui a tous les droits.
    pub fn decide(&self, by: Option<&Visitor>, decision: Decision) {
        // Sans attendre : la réponse se lit dans la console, et l'arrêt qui suit peut-être n'a pas à patienter derrière des scripts figés.
        let _ = self.inputs.send(Input::Afar(Afar { by: by.cloned(), wish: Wish::Decide(decision), answer: channel().0 }));
    }

    /// Une ligne d'un administrateur de loin : avec ses droits, jamais ceux de cette fenêtre. Un `quit` n'arrive pas jusqu'ici, le surveillant en fait un arrêt.
    pub fn run_for(&self, by: &Visitor, line: &str) {
        match understand(line) {
            Action::Nothing | Action::Quit => {}
            Action::Server(text) => drop(self.answered(by, Wish::Run(text))),
            _ => {
                let name = line.split_whitespace().next().unwrap_or_default().to_lowercase();
                if self.answered(by, Wish::May(vec![format!("command.{name}")])) == [true] {
                    self.run(line);
                } else {
                    self.output.alert(&format!("access denied for command '{name}' (no permission command.{name})"));
                }
            }
        }
    }

    fn lines(&self) -> Vec<macca_resources::ResmonLine> {
        self.snapshot.lock().map(|r| r.lines.clone()).unwrap_or_default()
    }
}

/// Lance le fil de la fenêtre. Il s'arrête avec l'entrée standard (fermée, ou sans console : le serveur continue).
pub fn launch(console: Arc<Console>) {
    let lance = std::thread::Builder::new().name("macca-console".into()).spawn(move || {
        for line in std::io::stdin().lock().lines() {
            if !line.is_ok_and(|l| console.run(&l)) {
                break;
            }
        }
    });
    if let Err(e) = lance {
        tracing::warn!("{}", texts::tf("console_failed", &[&e]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_line_goes_to_right_place() {
        assert_eq!(understand("   "), Action::Nothing);
        assert_eq!(understand("QUIT"), Action::Quit);
        assert_eq!(understand("help"), Action::Help);
        assert_eq!(understand("list"), Action::List);
        assert_eq!(understand("status"), Action::Status);
        assert_eq!(understand("database"), Action::Database);
        assert_eq!(understand(" restart sp-a "), Action::Server("restart sp-a".to_owned()));
        assert_eq!(understand("macommande 1 2"), Action::Server("macommande 1 2".to_owned()));
    }

    /// Et `help` les dit toutes : « announce », « warn » et les droits y manquaient.
    #[test]
    fn help_tells_every_command_of_the_server() {
        let said: String = HELP.iter().map(|k| texts::t(k) + "\n").collect();
        let words: Vec<&str> = said.split(|c: char| !c.is_alphanumeric() && c != '_').collect();
        let silent: Vec<&str> = COMMANDS.into_iter().filter(|c| !words.contains(c)).collect();
        assert!(silent.is_empty(), "{silent:?}");
    }

    /// Une commande ajoutée au serveur se propose aussi dans la page de la console web, et a la sienne dans `docs/reference/commands`.
    #[test]
    fn the_page_offers_every_command_of_the_server() {
        let mut ours: Vec<String> = Vec::new();
        for page in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../docs/reference/commands")).unwrap().flatten() {
            let text = std::fs::read_to_string(page.path()).unwrap();
            let place = text.lines().find_map(|l| l.strip_prefix("where: ")).unwrap_or_default();
            // `server console, F8 (macca-world)` : celle d'une ressource.
            if place.contains("server console") && !place.contains('(') {
                ours.push(page.path().file_stem().unwrap().to_string_lossy().into_owned());
            }
        }
        ours.sort_unstable();
        assert_eq!(ours, COMMANDS);
    }
}
