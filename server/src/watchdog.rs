//! Le surveillant : le même programme lance le serveur comme enfant (`--child`), qui partage la console. Un arrêt voulu
//! (0) l'arrête aussi ; une erreur de réglage ([`SETTINGS_OUTPUT`]) n'est pas relancée ; un plantage laisse un relevé
//! dans `data\logs\crashes\`, puis une relance 5 s plus tard, sauf au-delà de 5 plantages en 10 minutes.

use std::collections::VecDeque;
use std::path::Path;
use std::process::{Command, ExitCode};
use std::time::{Duration, Instant};

use chrono::Local;

use crate::journal::Journal;
use crate::{Arguments, SETTINGS_OUTPUT, stop, texts};

const GUARDS_SNAPSHOTS: usize = 5;
const MAX_CRASHES: usize = 5;
const WINDOW: Duration = Duration::from_secs(10 * 60);
const WAIT: Duration = Duration::from_secs(5);

/// Écrit le relevé d'un plantage (les lignes du journal depuis le lancement qui a planté, 200 au plus) et ne garde que
/// les [`GUARDS_SNAPSHOTS`] derniers. Rend son chemin.
fn record(journal: &Journal, marker: (chrono::NaiveDate, u64), code: &str) -> Option<std::path::PathBuf> {
    let folder = journal.folder().join("crashes");
    std::fs::create_dir_all(&folder).ok()?;
    let path = folder.join(format!("crash-{}.txt", Local::now().format("%Y-%m-%d_%H-%M-%S")));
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
        .filter(|p| p.file_name().is_some_and(|f| f.to_string_lossy().starts_with("crash-")))
        .collect();
    snapshots.sort();
    let too_many = snapshots.len().saturating_sub(n);
    for p in snapshots.into_iter().take(too_many) {
        let _ = std::fs::remove_file(p);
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
    // Le surveillant écrit seulement ses propres lignes, sans secrets à masquer : il ne lit pas secrets.cfg.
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
    let mut crashes: VecDeque<Instant> = VecDeque::new();
    loop {
        let marker = journal.marker();
        let status = Command::new(&exe).args(&arguments.raw).arg("--child").spawn().and_then(|mut child| {
            stop::child(child.id());
            let status = child.wait();
            stop::child(0);
            status
        });
        let status = match status {
            Ok(s) => s,
            Err(e) => {
                journal.note(&texts::tf("watchdog_error", &[&e]));
                return ExitCode::FAILURE;
            }
        };
        if status.success() || stop::request() {
            return ExitCode::SUCCESS;
        }
        if status.code() == Some(i32::from(SETTINGS_OUTPUT)) {
            return ExitCode::from(SETTINGS_OUTPUT);
        }
        // Un code de sortie Windows se lit en hexadécimal (0xC0000005 : accès mémoire interdit).
        let code = status.code().map_or_else(|| "?".to_owned(), |c| format!("{c} (0x{:08X})", c as u32));
        let snapshot = record(&journal, marker, &code).map(|p| p.display().to_string()).unwrap_or_default();
        let now = Instant::now();
        crashes.push_back(now);
        while crashes.front().is_some_and(|t| now.duration_since(*t) > WINDOW) {
            crashes.pop_front();
        }
        if crashes.len() > MAX_CRASHES {
            journal.note(&texts::tf("watchdog_gave_up", &[&crashes.len(), &journal.folder().join("crashes").display()]));
            return ExitCode::FAILURE;
        }
        journal.note(&texts::tf("watchdog_restart", &[&code, &snapshot]));
        std::thread::sleep(WAIT);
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
