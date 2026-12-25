//! Le pare-feu de Windows, vu du serveur et de son installateur. Fermé, personne n'entre et rien ne l'écrit : le serveur n'entend que le silence. Ses règles se lisent sans aucun droit ; en poser une demande l'accord de
//! l'administrateur. La box et l'hébergeur ont leur propre pare-feu, que l'on ne voit pas d'ici ; celui d'un Linux ne se lit pas sans être root : ailleurs que sous Windows, rien n'est jamais dit fermé.

use std::path::{Path, PathBuf};

#[cfg(windows)]
mod system;
#[cfg(not(windows))]
#[path = "elsewhere.rs"]
mod system;

/// Le programme se relance en administrateur pour poser sa règle : `--firewall <programme> <port>`. Il répond par son code de sortie, et n'écrit aucun fichier.
pub const ARGUMENT: &str = "--firewall";
/// Zéro : c'est ouvert. Tout autre code est celui de Windows.
const RULED: i32 = 3;
const NOT_ADMINISTRATOR: i32 = 4;
/// « Paramètre incorrect. »
const WRONG: i32 = 0x8007_0057_u32 as i32;

/// UDP pour le jeu, TCP pour les fichiers et les points d'accès publics (`/info.json`, `/players.json`).
const PROTOCOLS: [(&str, i32); 2] = [("UDP", 17), ("TCP", 6)];
const ANY: i32 = 256;

/// Ce qui est ouvert à un serveur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// Ce programme reçoit les joueurs sur ce port.
    Open,
    /// Une autre version de ce serveur les reçoit, pas celle-ci : Windows tient sa règle au chemin du programme, qui change à chaque version.
    Former,
    /// Rien n'a été ouvert, le pare-feu est éteint, ou il ne se lit pas.
    Unset,
}

/// Pourquoi le port n'est pas ouvert.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Ce programme ne tourne pas en administrateur.
    Administrator,
    /// L'accord de l'administrateur n'a pas été donné.
    Consent,
    /// Nos règles sont posées, et une autre le ferme encore : à tous les programmes, ou celle d'une organisation.
    Ruled,
    /// Son code dans Windows ; [`words`] : ce qu'il en dit.
    Windows(i32),
}

/// Une règle d'entrée active.
struct Entry {
    allows: bool,
    protocol: i32,
    /// `*`, `30121`, `30000-30200,40120`, ou rien : tous.
    ports: String,
    /// Vide : tous les programmes.
    program: String,
    /// Les réseaux où elle vaut : domaine 1, privé 2, public 4.
    networks: i32,
    /// Pour toutes les adresses. Bloquer celle d'un attaquant ne ferme le port à personne d'autre.
    everyone: bool,
}

/// Les règles, et les réseaux où ce PC est branché et que Windows filtre.
struct Firewall {
    entries: Vec<Entry>,
    /// Il y ferme ce qu'aucune règle ne permet.
    filtered: i32,
    /// Il y ferme tout, règles ou pas.
    sealed: i32,
}

/// Un mot (`RPC`, `IPHTTPS`) n'est pas un port à nous.
fn holds(ports: &str, port: u16) -> bool {
    let one = |part: &str| match part.split_once('-') {
        Some((from, to)) => from.trim().parse().is_ok_and(|from: u16| from <= port) && to.trim().parse().is_ok_and(|to: u16| port <= to),
        None => part.trim() == "*" || part.trim().parse() == Ok(port),
    };
    ports.trim().is_empty() || ports.split(',').any(one)
}

fn lower(path: &Path) -> String {
    path.to_string_lossy().to_lowercase()
}

/// Le même programme : un chemin s'écrit aussi en majuscules, ou par ses noms courts (`PROGRA~1`).
fn same(a: &str, b: &Path) -> bool {
    let (a, real) = (Path::new(a), |p: &Path| p.canonicalize().ok());
    lower(a) == lower(b) || (a.file_name().map(|n| n.to_ascii_lowercase()) == b.file_name().map(|n| n.to_ascii_lowercase()) && real(a).is_some_and(|a| real(b) == Some(a)))
}

/// Une autre version de ce serveur : `artifacts\<version>\macca-server.exe`, à côté de celle-ci.
fn beside(other: &str, program: &Path) -> bool {
    let place = |p: &Path| Some((lower(Path::new(p.file_name()?)), lower(p.parent()?.parent()?)));
    !same(other, program) && place(Path::new(other)).is_some_and(|other| place(program) == Some(other))
}

impl Firewall {
    /// Windows ne filtre rien ici : rien à ouvrir, rien à dire.
    fn is_off(&self) -> bool {
        self.filtered | self.sealed == 0
    }

    /// Ce port est-il ouvert à ce programme, sur l'un des réseaux où ce PC est branché ? Un refus l'emporte sur tout ; sans une règle qui le permet, Windows ferme.
    fn opens(&self, program: &Path, protocol: i32, port: u16) -> bool {
        let covers = |e: &Entry, network: i32| {
            (e.protocol == protocol || e.protocol == ANY) && e.networks & network != 0 && holds(&e.ports, port) && (e.program.is_empty() || same(&e.program, program))
        };
        [1, 2, 4].into_iter().filter(|network| self.filtered & !self.sealed & network != 0).any(|network| {
            self.entries.iter().any(|e| e.allows && covers(e, network)) && !self.entries.iter().any(|e| !e.allows && e.everyone && covers(e, network))
        })
    }

    fn closed(&self, program: &Path, port: u16) -> Vec<&'static str> {
        PROTOCOLS.iter().filter(|(_, protocol)| !self.is_off() && !self.opens(program, *protocol, port)).map(|(name, _)| *name).collect()
    }

    fn rule(&self, program: &Path, port: u16) -> Rule {
        let closed = self.closed(program, port);
        let former = || self.entries.iter().any(|e| beside(&e.program, program) && self.opens(Path::new(&e.program), PROTOCOLS[0].1, port));
        if self.is_off() {
            Rule::Unset
        } else if closed.is_empty() {
            Rule::Open
        } else if closed.contains(&PROTOCOLS[0].0) && former() {
            Rule::Former
        } else {
            Rule::Unset
        }
    }
}

pub fn rule(program: &Path, port: u16) -> Rule {
    match dev() {
        Some((_, said)) if said == "open" => Rule::Open,
        Some((_, said)) if said == "unset" => Rule::Unset,
        Some(_) => Rule::Former,
        None => system::read().map_or(Rule::Unset, |f| f.rule(program, port)),
    }
}

/// Ce que Windows ferme à ce programme sur ce port, `UDP` et `TCP` ; `None` : ses règles ne se lisent pas.
pub fn closed(program: &Path, port: u16) -> Option<Vec<&'static str>> {
    match dev() {
        Some((_, said)) if said == "open" => Some(Vec::new()),
        Some(_) => Some(PROTOCOLS.map(|(name, _)| name).to_vec()),
        None => system::read().ok().map(|f| f.closed(program, port)),
    }
}

/// Ce que Windows dit d'un de ses codes.
pub fn words(code: i32) -> String {
    system::words(code)
}

/// Ouvre ce port à ce programme : une règle par protocole qui manque, sur tous les réseaux, puis vérifie. Il faut déjà être administrateur.
pub fn open(program: &Path, port: u16) -> Result<(), Refusal> {
    // Une règle sans programme vaudrait pour tous.
    if !program.is_absolute() {
        return Err(Refusal::Windows(WRONG));
    }
    match dev() {
        Some((_, said)) if said == "refused" => return Err(Refusal::Administrator),
        Some((file, _)) => return std::fs::write(file, "open").map_err(|_| Refusal::Windows(WRONG)),
        None => system::open(program, port)?,
    }
    if closed(program, port).is_none_or(|all| all.is_empty()) { Ok(()) } else { Err(Refusal::Ruled) }
}

/// La même. Sans les droits, par la fenêtre où Windows demande l'accord de l'administrateur : ce programme s'y relance ([`as_administrator`]). Attend la réponse.
pub fn ask(program: &Path, port: u16) -> Result<(), Refusal> {
    match open(program, port) {
        Err(Refusal::Administrator) if dev().is_some() => Err(Refusal::Consent),
        Err(Refusal::Administrator) => match system::run_as_administrator(&format!("{ARGUMENT} \"{}\" {port}", program.display()))? {
            0 => Ok(()),
            RULED => Err(Refusal::Ruled),
            NOT_ADMINISTRATOR => Err(Refusal::Administrator),
            code => Err(Refusal::Windows(code)),
        },
        done => done,
    }
}

/// Relancé par [`ask`] : les arguments après [`ARGUMENT`]. Rend le code de sortie.
pub fn as_administrator(arguments: &[String]) -> i32 {
    let done = match arguments {
        [program, port] => port.parse().map_err(|_| Refusal::Windows(WRONG)).and_then(|port| open(Path::new(program), port)),
        _ => Err(Refusal::Windows(WRONG)),
    };
    match done {
        Ok(()) => 0,
        Err(Refusal::Ruled) => RULED,
        Err(Refusal::Administrator | Refusal::Consent) => NOT_ADMINISTRATOR,
        Err(Refusal::Windows(code)) => code,
    }
}

/// Un essai : les règles de ce PC ne comptent pas.
pub fn rehearsed() -> bool {
    dev().is_some()
}

/// En développement seulement : `MACCA_DEV_RULE`, un fichier à la place des règles de ce PC, que les essais ne touchent jamais. Il dit `open`, `unset`, `former`, ou `refused` : comme `former`, et l'accord n'est pas donné.
fn dev() -> Option<(PathBuf, String)> {
    let file = PathBuf::from(std::env::var_os("MACCA_DEV_RULE").filter(|_| cfg!(debug_assertions))?);
    let said = std::fs::read_to_string(&file).unwrap_or_default().trim().to_owned();
    Some((file, said))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: &str = r"D:\Mon serveur\artifacts\0.7.1\macca-server.exe";
    const BEFORE: &str = r"d:\mon serveur\artifacts\0.7.0\Macca-Server.exe";
    const PRIVATE: i32 = 2;
    const PUBLIC: i32 = 4;

    fn allow(protocol: i32, ports: &str, program: &str, networks: i32) -> Entry {
        Entry { allows: true, protocol, ports: ports.into(), program: program.into(), networks, everyone: true }
    }
    fn both(program: &str) -> Vec<Entry> {
        vec![allow(17, "30121", program, i32::MAX), allow(6, "30121", program, i32::MAX)]
    }
    fn on(filtered: i32, entries: Vec<Entry>) -> Firewall {
        Firewall { entries, filtered, sealed: 0 }
    }

    #[test]
    fn a_port_is_open_when_a_rule_says_so_and_none_refuses() {
        let closed = |entries| on(PRIVATE, entries).closed(Path::new(HERE), 30121);
        assert_eq!(closed(vec![]), ["UDP", "TCP"], "sans règle, Windows ferme");
        assert_eq!(closed(both(BEFORE)), ["UDP", "TCP"], "ouvert pour la version d'avant seulement");
        assert!(closed(both(&HERE.to_uppercase())).is_empty() && closed(vec![allow(ANY, "", "", 6)]).is_empty());
        assert_eq!(closed(vec![allow(17, "30000-30200, 40120", "", PRIVATE)]), ["TCP"], "le jeu, sans les fichiers");
        assert_eq!(closed(vec![allow(17, "30122", HERE, 7), allow(6, "*", HERE, PUBLIC)]), ["UDP", "TCP"], "un autre port, un autre réseau");
    }

    #[test]
    fn a_refusal_wins_where_it_applies() {
        let with = |refusal: Entry| on(PRIVATE | PUBLIC, both(HERE).into_iter().chain([Entry { allows: false, ..refusal }]).collect()).closed(Path::new(HERE), 30121);
        assert_eq!(with(allow(17, "*", HERE, 7)), ["UDP"], "« Annuler » dans la fenêtre de Windows");
        assert!(with(allow(17, "*", HERE, PUBLIC)).is_empty(), "refusé sur le réseau public, ouvert sur le privé");
        assert!(with(Entry { everyone: false, ..allow(ANY, "", "", 7) }).is_empty(), "l'adresse d'un attaquant, bloquée partout");
        assert!(with(allow(17, "30122", HERE, 7)).is_empty() && with(allow(17, "*", BEFORE, 7)).is_empty());
        let sealed = Firewall { sealed: PRIVATE, ..on(PRIVATE, both(HERE)) };
        assert_eq!(sealed.closed(Path::new(HERE), 30121), ["UDP", "TCP"], "Windows y ferme tout");
    }

    #[cfg(windows)]
    #[test]
    fn an_update_finds_the_rule_of_the_version_before() {
        let ask = |entries, networks| on(networks, entries).rule(Path::new(HERE), 30121);
        assert_eq!([ask(both(HERE), PRIVATE), ask(both(BEFORE), PRIVATE), ask(vec![], PRIVATE), ask(both(HERE), 0)], [Rule::Open, Rule::Former, Rule::Unset, Rule::Unset]);
        assert_eq!(ask(both(r"D:\Autre serveur\artifacts\0.7.0\macca-server.exe"), PRIVATE), Rule::Unset, "un autre serveur");
        assert_eq!(ask(vec![allow(17, "30199", BEFORE, 7), allow(6, "30121", BEFORE, 7)], PRIVATE), Rule::Unset, "un autre port pour le jeu");
        assert_eq!(ask(vec![allow(17, "30121", HERE, 7), allow(17, "30121", BEFORE, 7), allow(6, "30121", BEFORE, 7)], PRIVATE), Rule::Unset, "le jeu entre déjà");
        let refused = Entry { allows: false, ..allow(17, "*", BEFORE, 7) };
        assert_eq!(ask(both(BEFORE).into_iter().chain([refused]).collect(), PRIVATE), Rule::Unset, "la version d'avant n'entendait personne non plus");
    }

    /// Aucune règle ne se pose sans un programme et un port qui se lisent.
    #[test]
    fn a_wrong_order_opens_nothing() {
        for wrong in [&[] as &[&str], &["", "30121"], &["macca-server.exe", "30121"], &[HERE, "70000"], &[HERE, "30121", "x"]] {
            assert_eq!(as_administrator(&wrong.iter().map(|a| a.to_string()).collect::<Vec<_>>()), WRONG, "{wrong:?}");
        }
    }

    #[test]
    fn ports_are_read_as_windows_writes_them() {
        assert!(["", "*", "30121", " 30121 ", "1,30121", "30121-30121", "30000-40000"].iter().all(|p| holds(p, 30121)));
        assert!(!["30120", "RPC", "30122-30130", "1-30120", "-", "30121-", "x-y"].iter().any(|p| holds(p, 30121)));
    }

    /// Un nom court et un nom long sont le même programme.
    #[test]
    fn one_program_has_several_spellings() {
        let here = std::env::current_exe().unwrap();
        let dotted = here.parent().unwrap().join(".").join("..").join(here.parent().unwrap().file_name().unwrap()).join(here.file_name().unwrap());
        assert!(same(&dotted.to_string_lossy(), &here) && same(&here.to_string_lossy().to_uppercase(), &here) && !same(HERE, &here));
    }

    /// Les vraies règles de ce PC, en lecture seule : aucun droit à demander.
    #[cfg(windows)]
    #[test]
    fn the_rules_of_windows_are_read_without_rights() {
        let firewall = system::read().unwrap();
        println!("{} règles, filtré {}, tout fermé {}", firewall.entries.len(), firewall.filtered, firewall.sealed);
    }
}
