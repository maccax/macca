//! La console du serveur : chaque ligne tapée est une commande. `quit` (`exit`) l'arrête proprement ; `help`, `resmon`
//! et `resources` répondent ici depuis le relevé ; le reste part au fil du serveur. Les réponses vont aussi au journal.

use std::io::BufRead;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use macca_resources::client::Snapshot;
use macca_resources::server::Input;
use macca_resources::output::Output;

use crate::texts;

/// Les lignes de `help`, dans l'ordre.
const HELP: [&str; 16] =
    ["help_1", "help_2", "help_3", "help_4", "help_13", "help_5", "help_10", "help_11", "help_14", "help_12", "help_profiler", "help_eventmon", "help_6", "help_7", "help_8", "help_9"];

/// Les lignes de `status` : une par joueur connecté (numéro, adresse, aller-retour), données par le réseau.
pub type Players = Arc<dyn Fn() -> Vec<String> + Send + Sync>;

/// Les lignes de `database` : la base répond-elle, et sinon pourquoi.
pub type Test = Arc<dyn Fn() -> Vec<String> + Send + Sync>;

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
        _ => Action::Server(line.to_owned()),
    }
}

/// Lance le fil de la console. Il s'arrête avec l'entrée standard (fermée, ou sans console : le serveur continue).
pub fn launch(inputs: Sender<Input>, snapshot: Arc<Mutex<Snapshot>>, players: Players, database: Test, output: Output) {
    let lance = std::thread::Builder::new().name("macca-console".into()).spawn(move || {
        let input = std::io::stdin();
        for line in input.lock().lines() {
            let Ok(line) = line else { break };
            match understand(&line) {
                Action::Nothing => {}
                Action::Quit => {
                    let _ = inputs.send(Input::Stop);
                    break;
                }
                Action::Help => {
                    output.line(&texts::t("help_title"));
                    for key in HELP {
                        output.line(&format!("  {}", texts::t(key)));
                    }
                }
                Action::Resmon => {
                    let lines = snapshot.lock().map(|r| r.lines.clone()).unwrap_or_default();
                    for l in macca_resources::resmon::array(&lines) {
                        output.line(&l);
                    }
                }
                Action::Status => {
                    let lines = players();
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
                    for l in database() {
                        output.line(&l);
                    }
                }
                Action::List => {
                    let lines = snapshot.lock().map(|r| r.lines.clone()).unwrap_or_default();
                    if lines.is_empty() {
                        output.line(&texts::t("no_resources"));
                    }
                    for l in lines {
                        output.line(&texts::tf("resource_line", &[&l.resource, &l.threads, &l.handlers]));
                    }
                }
                Action::Server(text) => {
                    if inputs.send(Input::Command(text)).is_err() {
                        break;
                    }
                }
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
}
