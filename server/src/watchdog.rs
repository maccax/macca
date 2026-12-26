//! Le surveillant : le même programme lance le serveur comme enfant (`--child`), qui partage la console. Un arrêt voulu
//! (0) l'arrête aussi ; une erreur de réglage ([`SETTINGS_OUTPUT`]) n'est pas relancée ; un plantage laisse un relevé
//! dans `data\logs\crashes\`, puis une relance 5 s plus tard, sauf au-delà de 5 plantages en 10 minutes.
//! Il porte la console web ([`Panel`]) : elle répond encore quand le serveur est arrêté, et c'est d'elle qu'il se redémarre.

use std::collections::VecDeque;
use std::path::Path;
use std::process::{Child, Command, ExitCode, ExitStatus};
use std::sync::mpsc::{Receiver, RecvTimeoutError, sync_channel};
use std::time::{Duration, Instant};

use chrono::{Local, NaiveDateTime};

use macca_resources::Visitor;

use crate::journal::Journal;
use crate::panel::{Ask, Link, Panel, State};
use crate::secrets::Secrets;
use crate::{Arguments, SETTINGS_OUTPUT, stop, texts};

const GUARDS_SNAPSHOTS: usize = 5;
/// Le nom d'un relevé.
const SNAPSHOT: &str = "crash-%Y-%m-%d_%H-%M-%S.txt";
const MAX_CRASHES: usize = 5;
const WINDOW: Duration = Duration::from_secs(10 * 60);
const WAIT: Duration = Duration::from_secs(5);
/// Le pas du surveillant quand il porte la console web : la fin du serveur se voit au plus tard au suivant.
const STEP: Duration = Duration::from_millis(250);
/// Un serveur bloqué ne répond pas à « arrête-toi » : passé ce temps, il est coupé.
const PATIENCE: Duration = Duration::from_secs(20);
/// Les demandes des pages en attente ; au-delà, elles sont refusées.
const ASKS_MAX: usize = 64;
/// Deux pages le relancent en même temps : la seconde demande arrive juste après le départ, et c'est déjà fait.
const JUST_NOW: Duration = Duration::from_secs(3);

/// Un serveur qui vient de démarrer n'est pas celui qu'un redémarrage prévu visait.
const FRESH: Duration = Duration::from_secs(120);

/// La suite d'un arrêt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum After {
    Restart,
    /// Le serveur reste arrêté, la page garde la main.
    Stay,
}

/// Écrit le relevé d'un plantage (les lignes du journal depuis le lancement qui a planté, 200 au plus) et ne garde que
/// les [`GUARDS_SNAPSHOTS`] derniers. Rend son chemin.
fn record(journal: &Journal, marker: (chrono::NaiveDate, u64), code: &str) -> Option<std::path::PathBuf> {
    let folder = journal.folder().join("crashes");
    std::fs::create_dir_all(&folder).ok()?;
    let path = folder.join(Local::now().format(SNAPSHOT).to_string());
    let mut text = format!("{}\n{}\n\n", Local::now().format("%Y-%m-%d %H:%M:%S"), texts::tf("snapshot_code", &[&code]));
    for l in journal.lines_from(marker, 200) {
        text.push_str(&l);
        text.push('\n');
    }
    std::fs::write(&path, text).ok()?;
    keep_last(&folder, GUARDS_SNAPSHOTS);
    Some(path)
}

/// Ne garde que les `n` relevés les plus récents (leurs noms se trient par date).
fn keep_last(folder: &Path, n: usize) {
    let mut snapshots: Vec<_> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        // Les nôtres, au signe près : une archive de l'exploitant, `crash-du-mois.zip`, n'en est pas un.
        .filter(|p| p.file_name().map(|f| f.to_string_lossy()).is_some_and(|f| NaiveDateTime::parse_from_str(&f, SNAPSHOT).is_ok_and(|at| at.format(SNAPSHOT).to_string() == f)))
        .collect();
    snapshots.sort();
    let too_many = snapshots.len().saturating_sub(n);
    for p in snapshots.into_iter().take(too_many) {
        let _ = std::fs::remove_file(p);
    }
}

/// Lance le serveur. Avec la console web, deux tubes le relient à elle.
fn launch(exe: &Path, arguments: &Arguments, panel: Option<&Panel>) -> std::io::Result<(Child, Option<Link>)> {
    let tubes = panel.and_then(Panel::tubes);
    let mut command = Command::new(exe);
    command.args(&arguments.raw).arg("--child");
    if let Some(tubes) = &tubes {
        command.args(["--panel", &tubes.name()]);
    }
    let child = command.spawn()?;
    stop::child(child.id());
    Ok((child, panel.zip(tubes).map(|(panel, tubes)| panel.join(tubes))))
}

/// Ce que demandent les pages, et qui : sans personne, cette machine.
type Asks = Receiver<(Option<Visitor>, Ask)>;

/// La prochaine demande d'une page, si elle vient bientôt.
fn next(asks: &Asks) -> Option<(Option<Visitor>, Ask)> {
    match asks.recv_timeout(STEP) {
        Ok(ask) => Some(ask),
        Err(RecvTimeoutError::Timeout) => None,
        // Pas de console web : personne ne demandera rien.
        Err(RecvTimeoutError::Disconnected) => {
            std::thread::sleep(STEP);
            None
        }
    }
}

/// La fin d'un serveur : comment, ce que les pages veulent ensuite, et si c'est nous qui l'avons coupé parce qu'il ne répondait plus.
struct End {
    status: std::io::Result<ExitStatus>,
    after: Option<After>,
    frozen: bool,
}

/// Suit le serveur jusqu'à sa fin, en faisant ce que demandent les pages.
fn follow(child: &mut Child, asks: &Asks, panel: Option<&Panel>, mut link: Option<Link>) -> End {
    let Some(panel) = panel else { return End { status: child.wait(), after: None, frozen: false } };
    let (mut after, mut late, mut frozen, start) = (None, None, false, Instant::now());
    loop {
        match child.try_wait() {
            Ok(None) => {}
            Ok(Some(status)) => return End { status: Ok(status), after, frozen },
            Err(e) => return End { status: Err(e), after, frozen },
        }
        // L'heure prévue ne défait pas ce que quelqu'un vient de décider.
        let done = |ask: &Ask| matches!(ask, Ask::Restart | Ask::Start) && start.elapsed() < JUST_NOW && panel.starting() || *ask == Ask::Planned && (after.is_some() || start.elapsed() < FRESH);
        if let Some((by, ask)) = next(asks).filter(|(_, ask)| !done(ask)) {
            match ask {
                Ask::Restart | Ask::Planned => after = Some(After::Restart),
                Ask::Stop => after = Some(After::Stay),
                _ => {}
            }
            if after.is_some() {
                late.get_or_insert_with(|| Instant::now() + PATIENCE);
            }
            panel.pass(by.as_ref(), &ask, link.as_ref());
        }
        if panel.beat(link.as_mut()) && after.is_none() {
            // Refusé, il se redemande à la seconde suivante.
            frozen = child.kill().is_ok();
        }
        if late.is_some_and(|end| Instant::now() > end) {
            let _ = child.kill();
        }
    }
}

/// Avant une relance, l'attente. Une page peut l'abréger, ou garder le serveur arrêté.
fn pause(asks: &Asks, panel: Option<&Panel>) -> After {
    let end = Instant::now() + WAIT;
    while !stop::request() && Instant::now() < end {
        let ask = next(asks);
        let Some(panel) = panel else { continue };
        let _ = panel.beat(None);
        if let Some((by, ask @ (Ask::Restart | Ask::Stop))) = ask {
            panel.pass(by.as_ref(), &ask, None);
            return if ask == Ask::Stop { After::Stay } else { After::Restart };
        }
    }
    After::Restart
}

/// Le serveur est arrêté et la page reste : vrai quand elle demande de le démarrer, faux quand le programme doit finir.
fn asked_to_start(asks: &Asks, panel: &Panel) -> bool {
    panel.become_state(State::Stopped);
    loop {
        match next(asks) {
            Some((by, ask @ (Ask::Start | Ask::Restart))) => {
                panel.pass(by.as_ref(), &ask, None);
                return true;
            }
            _ if stop::request() => return false,
            _ => {
                let _ = panel.beat(None);
            }
        }
    }
}

pub fn watch(arguments: &Arguments) -> ExitCode {
    let data = match arguments.data_folder() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(SETTINGS_OUTPUT);
        }
    };
    // Ses propres lignes ne portent aucun secret ; ce qui se tape dans la console web, peut-être.
    let journal = match Journal::new(&data.join("logs"), Vec::new()) {
        Ok(j) => j,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(SETTINGS_OUTPUT);
        }
    };
    // Ctrl+C et la fermeture arrivent aussi à l'enfant, qui s'arrête proprement : ici, on note seulement. Sous Linux, un conteneur
    // ou un `kill` ne préviennent que le surveillant : `stop` le redit à l'enfant.
    stop::installer(None);
    let exe = match std::env::current_exe() {
        Ok(e) => e,
        Err(e) => {
            journal.note(&texts::tf("watchdog_error", &[&e]));
            return ExitCode::FAILURE;
        }
    };
    let (ask, asks) = sync_channel(ASKS_MAX);
    // La machine des voix n'a pas de console web : elle ne répondrait à aucune de ses demandes, et passerait pour figée.
    let panel = if arguments.voice { None } else { Panel::open(&data, arguments, &journal, ask) };
    let panel = panel.as_ref();
    let mut crashes: VecDeque<Instant> = VecDeque::new();
    loop {
        // Relus à chaque départ, comme le serveur.
        journal.mask(Secrets::on_disk(&data).to_hide());
        let marker = journal.marker();
        if let Some(p) = panel {
            p.renew(&data, arguments);
            p.become_state(State::Starting);
        }
        let (mut child, link) = match launch(&exe, arguments, panel) {
            Ok(both) => both,
            Err(e) => {
                journal.note(&texts::tf("watchdog_error", &[&e]));
                return ExitCode::FAILURE;
            }
        };
        let End { status, after: asked, frozen } = follow(&mut child, &asks, panel, link);
        stop::child(0);
        let status = match status {
            Ok(s) => s,
            Err(e) => {
                journal.note(&texts::tf("watchdog_error", &[&e]));
                return ExitCode::FAILURE;
            }
        };
        if stop::request() {
            return ExitCode::SUCCESS;
        }
        // Quelqu'un regarde : il garde la main pour corriger, puis démarrer. Sans personne, le programme finit et le dit, comme sans console.
        let hold = |what: &str, code: ExitCode| match panel.filter(|p| p.watched()) {
            Some(p) => {
                p.happened(what, "", None);
                Ok(After::Stay)
            }
            None => Err(code),
        };
        let after = match asked {
            // Arrêté depuis une page, quel que soit son code : c'est elle qui décide de la suite.
            Some(after) => Ok(after),
            None if status.success() => return ExitCode::SUCCESS,
            // Une erreur de réglage : relancé, il referait la même.
            None if status.code() == Some(i32::from(SETTINGS_OUTPUT)) => hold("settings", ExitCode::from(SETTINGS_OUTPUT)),
            None => {
                // Un code de sortie Windows se lit en hexadécimal (0xC0000005 : accès mémoire interdit).
                let code = status.code().map_or_else(|| "?".to_owned(), |c| format!("{c} (0x{:08X})", c as u32));
                // D'abord l'état : pendant que le relevé s'écrit, une page ne lui demande plus rien.
                if let Some(p) = panel {
                    p.become_state(State::Starting);
                }
                let report = record(&journal, marker, &code);
                if let Some(p) = panel {
                    p.happened(if frozen { "frozen" } else { "crash" }, "", report.as_deref());
                }
                let now = Instant::now();
                crashes.push_back(now);
                while crashes.front().is_some_and(|t| now.duration_since(*t) > WINDOW) {
                    crashes.pop_front();
                }
                if crashes.len() > MAX_CRASHES {
                    journal.note(&texts::tf("watchdog_gave_up", &[&crashes.len(), &journal.folder().join("crashes").display()]));
                    crashes.clear();
                    hold("gave_up", ExitCode::FAILURE)
                } else {
                    let report = report.map(|p| p.display().to_string()).unwrap_or_default();
                    journal.note(&if frozen { texts::tf("watchdog_frozen", &[&report]) } else { texts::tf("watchdog_restart", &[&code, &report]) });
                    Ok(pause(&asks, panel))
                }
            }
        };
        match (after, panel) {
            (Err(code), _) => return code,
            (Ok(After::Stay), Some(panel)) => {
                journal.note(&texts::t("watchdog_stays"));
                if !asked_to_start(&asks, panel) {
                    return ExitCode::SUCCESS;
                }
            }
            _ => {}
        }
        if stop::request() {
            return ExitCode::SUCCESS;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_five_last_snapshots_remain() {
        let d = std::env::temp_dir().join(format!("macca-server-plantages-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        for i in 0..8 {
            std::fs::write(d.join(format!("crash-2026-12-09_03-00-0{i}.txt")), "x").unwrap();
        }
        std::fs::write(d.join("autre.txt"), "x").unwrap();
        keep_last(&d, 5);
        let mut rest: Vec<String> =
            std::fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        rest.sort();
        assert_eq!(rest.len(), 6);
        assert_eq!(rest[0], "autre.txt");
        assert_eq!(rest[1], "crash-2026-12-09_03-00-03.txt");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
