//! `macca-server`, le programme serveur du mode multijoueur : les ressources côté serveur, leurs réglages et leur
//! journal, dans `data` (`server.cfg`, `secrets.cfg`, `resources\`, `logs\`). `macca-server.exe [+set name value]…
//! [+exec file.cfg]`, depuis `data` ou avec `--data <folder>` ; un surveillant le relance après un plantage.

mod stop;
mod console;
mod creations;
mod dev;
mod directory;
mod firewall;
mod http;
mod throttling;
mod journal;
mod keys;
mod launch;
mod metronome;
mod panel;
mod secrets;
mod watchdog;
mod sync;
mod robot;
mod texts;
mod versions;
mod voice;
mod web;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Le code de sortie d'une erreur de réglage : le surveillant ne relance pas, une relance referait la même erreur.
pub const SETTINGS_OUTPUT: u8 = 2;

/// Ce que dit la ligne de commande.
#[derive(Clone, Debug, Default)]
pub struct Arguments {
    /// `--data <folder>`.
    pub data: Option<PathBuf>,
    /// Les `+set name value` et `+exec file.cfg`, en lignes de cfg, dans l'ordre de la ligne de commande : un
    /// réglage posé après un `+exec` l'emporte sur celui du fichier.
    pub lines: Vec<String>,
    /// Le premier `+exec` : l'entrée, au lieu de `server.cfg`.
    pub input: Option<String>,
    /// `--no-watchdog`.
    pub no_watchdog: bool,
    /// `--child` : lancé par le surveillant (interne).
    pub child: bool,
    /// `--panel <lecture>:<écriture>` : ses deux tubes vers la console web de son surveillant (interne).
    pub panel: Option<String>,
    /// `--console` : un lien vers la console web de ce serveur, ouvert dans le navigateur ; rien ne démarre.
    pub console: bool,
    /// `--key` : la clé du serveur créée si elle manque, sa clé publique écrite
    /// sur la sortie ; rien d'autre ne démarre.
    pub key: bool,
    /// `--replace-key` : une nouvelle clé de serveur, autorisée par la clé de secours, dans le dossier courant ; rien ne démarre.
    pub replace_key: bool,
    /// `--new-recovery`, avec `--replace-key` : une nouvelle clé de secours aussi.
    pub new_recovery: bool,
    /// `--voice` : la machine des voix seule (`voice.rs`), pour les serveurs de jeu qui s'en servent (`voice_server`).
    pub voice: bool,
    /// `--sign <dossier>`, `--check <dossier>` : la signature d'une ressource par son auteur (`creations.rs`) ; rien ne démarre.
    pub sign: Option<PathBuf>,
    pub check: Option<PathBuf>,
    /// `--replace-author-key` : une autre clé d'auteur, autorisée par sa clé de secours ; rien ne démarre.
    pub replace_author_key: bool,
    /// `--licenses` : les travaux d'autres auteurs que porte ce programme, et leur accord ; rien ne démarre.
    pub licenses: bool,
    /// `--version` : le numéro de ce programme ; rien ne démarre.
    pub version: bool,
    /// Les arguments tels quels, à redonner à l'enfant.
    pub raw: Vec<String>,
}

impl Arguments {
    pub fn read(raw: Vec<String>) -> Result<Arguments, String> {
        let mut a = Arguments { raw: raw.clone(), ..Arguments::default() };
        let mut i = 0;
        let next = |i: &mut usize, what: &str| -> Result<String, String> {
            *i += 1;
            raw.get(*i).cloned().ok_or_else(|| texts::tf("missing_argument", &[&what]))
        };
        while i < raw.len() {
            match raw[i].as_str() {
                "--data" => a.data = Some(PathBuf::from(next(&mut i, "--data")?)),
                "--no-watchdog" => a.no_watchdog = true,
                "--child" => a.child = true,
                "--panel" => a.panel = Some(next(&mut i, "--panel")?),
                "--console" => a.console = true,
                "--key" => a.key = true,
                "--replace-key" => a.replace_key = true,
                "--new-recovery" => a.new_recovery = true,
                "--voice" => a.voice = true,
                "--sign" => a.sign = Some(PathBuf::from(next(&mut i, "--sign")?)),
                "--replace-author-key" => a.replace_author_key = true,
                "--check" => a.check = Some(PathBuf::from(next(&mut i, "--check")?)),
                "--licenses" => a.licenses = true,
                "--version" => a.version = true,
                "+exec" => {
                    let file = next(&mut i, "+exec")?;
                    a.lines.push(format!("exec {file}"));
                    a.input.get_or_insert(file);
                }
                command @ ("+set" | "+setr" | "+sets") => {
                    let name = next(&mut i, command)?;
                    let value = next(&mut i, command)?;
                    // Un nom d'un seul mot, une valeur sans caractère de contrôle : un retour à la ligne ferait une
                    // ligne de cfg de plus, lue comme une commande.
                    let wrong_name = name.is_empty() || name.chars().any(|c| c.is_whitespace() || c.is_control() || c == '"');
                    if wrong_name || value.chars().any(char::is_control) {
                        return Err(texts::tf("invalid_argument", &[&command, &name.escape_debug()]));
                    }
                    a.lines.push(format!("{} {name} \"{}\"", &command[1..], value.replace('"', "")));
                }
                other => return Err(texts::tf("unknown_argument", &[&other])),
            }
            i += 1;
        }
        Ok(a)
    }

    /// Le dossier des données : `--data`, sinon le dossier courant s'il porte l'entrée, sinon `..\data` à côté du
    /// programme (`server\macca-server.exe`).
    pub fn data_folder(&self) -> Result<PathBuf, String> {
        let input = self.input.as_deref().unwrap_or("server.cfg");
        let carries = |d: &Path| d.join(input).is_file();
        let candidate = match &self.data {
            Some(d) => Some(d.clone()),
            None => {
                let current = std::env::current_dir().ok().filter(|d| carries(d));
                let neighbor = std::env::current_exe()
                    .ok()
                    .and_then(|e| e.parent().and_then(Path::parent).map(|p| p.join("data")))
                    .filter(|d| carries(d));
                current.or(neighbor)
            }
        };
        match candidate {
            Some(d) if carries(&d) => Ok(d.canonicalize().map(simplify).unwrap_or(d)),
            Some(d) => Err(texts::tf("cfg_not_found", &[&input, &d.display()])),
            None => Err(texts::tf("folder_not_found", &[&input])),
        }
    }
}

/// `canonicalize` rend sous Windows un chemin `\\?\C:\…` : on garde la forme ordinaire quand elle existe.
fn simplify(p: PathBuf) -> PathBuf {
    let text = p.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC") => PathBuf::from(rest),
        _ => p,
    }
}

fn main() -> ExitCode {
    let code = run();
    journal::flush();
    code
}

fn run() -> ExitCode {
    // Relancé en administrateur par la console web, le temps de poser la règle qui ouvre le port.
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if raw.first().is_some_and(|a| a == macca_firewall::ARGUMENT) {
        std::process::exit(macca_firewall::as_administrator(&raw[1..]));
    }
    // Jamais rangé par Windows parmi les processus qu'il ralentit, le surveillant comme le serveur.
    throttling::refuse();
    // La langue du système (ou `MACCA_MENU_LANGUAGE`), comme le lanceur.
    macca_locales::initialize(None);
    let arguments = match Arguments::read(raw) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            eprintln!("{}", texts::t("usage"));
            return ExitCode::from(SETTINGS_OUTPUT);
        }
    };
    if arguments.version {
        println!("macca-server {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if arguments.licenses {
        print!("{}", include_str!("../THIRD_PARTY.txt"));
        return ExitCode::SUCCESS;
    }
    if let Some(folder) = &arguments.sign {
        return creations::sign_command(folder);
    }
    if let Some(folder) = &arguments.check {
        return creations::check_command(folder);
    }
    if arguments.replace_author_key {
        return creations::replace_command();
    }
    if arguments.key {
        return launch::write_key(&arguments);
    }
    if arguments.replace_key {
        return keys::replace_key(arguments.new_recovery);
    }
    if arguments.console {
        return panel::enter(&arguments);
    }
    if (arguments.child || arguments.no_watchdog) && arguments.voice {
        voice::host(&arguments)
    } else if arguments.child || arguments.no_watchdog {
        launch::launch(&arguments)
    } else {
        watchdog::watch(&arguments)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(a: &[&str]) -> Result<Arguments, String> {
        Arguments::read(a.iter().map(|s| (*s).to_owned()).collect())
    }

    #[test]
    fn line_command_in_order() {
        let a = read(&["+exec", "autre.cfg", "+set", "server_devMode", "1", "--no-watchdog"]).unwrap();
        assert_eq!(a.lines, ["exec autre.cfg", "set server_devMode \"1\""]);
        assert_eq!(a.input.as_deref(), Some("autre.cfg"));
        assert!(a.no_watchdog && !a.child && !a.key);
        let a = read(&["--key", "--data", "C:\\serveur\\server-data"]).unwrap();
        assert!(a.key && a.data.is_some());
        assert!(read(&["+exec"]).is_err());
        assert!(read(&["--inconnu"]).is_err());
        assert!(read(&["--licenses"]).unwrap().licenses && read(&["--version"]).unwrap().version && read(&["--console"]).unwrap().console && read(&["--voice"]).unwrap().voice);
        assert_eq!(read(&["--child", "--panel", "12:16"]).unwrap().panel.as_deref(), Some("12:16"));
    }

    /// Un retour à la ligne dans une valeur, un blanc ou un guillemet dans un nom sont refusés.
    #[test]
    fn argument_slides_not_command() {
        for (name, value) in [
            ("x", "1\nexec autre.cfg"),
            ("x", "1\rensure sp-a"),
            ("x", "a\tb"),
            ("x y", "1"),
            ("x\"", "1"),
            ("", "1"),
            ("x\n", "1"),
        ] {
            assert!(read(&["+set", name, value]).is_err(), "{name:?} {value:?}");
        }
        let a = read(&["+setr", "population_vehicleDensity", "0.5 \"avec\" blancs"]).unwrap();
        assert_eq!(a.lines, ["setr population_vehicleDensity \"0.5 avec blancs\""]);
    }

    #[test]
    fn data_folder() {
        let d = std::env::temp_dir().join(format!("macca-server-essai-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let a = Arguments { data: Some(d.clone()), ..Arguments::default() };
        // Sans server.cfg : une erreur qui dit où il manque.
        assert!(a.data_folder().unwrap_err().contains("server.cfg"));
        std::fs::write(d.join("server.cfg"), "").unwrap();
        assert!(a.data_folder().is_ok());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
