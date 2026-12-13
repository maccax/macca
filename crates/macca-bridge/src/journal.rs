//! Le journal du pont : la sortie d'erreur du processus et, chez un joueur, un fichier local par partie. Le lanceur démarre le
//! jeu sans sortie d'erreur, et les parties ne laissaient aucune trace de la synchronisation. `MACCA_BRIDGE_LOG_DIR` (posé par le
//! lanceur) : le dossier ; KEEP parties gardées, MAX_BYTES par fichier. Rien n'est envoyé.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use tracing_subscriber::fmt::MakeWriter;

const KEEP: usize = 10;
const MAX_BYTES: u64 = 32 << 20;
const PREFIX: &str = "bridge-";

struct Journal(Mutex<Option<(File, u64)>>);

struct Line<'a>(&'a Journal);

impl Write for Line<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let _ = io::stderr().write_all(bytes);
        let mut file = self.0.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((f, written)) = file.as_mut() {
            *written += bytes.len() as u64;
            // Plein ou illisible : la suite ne va plus qu'à la sortie d'erreur.
            if f.write_all(bytes).is_err() || *written > MAX_BYTES {
                *file = None;
            }
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for Journal {
    type Writer = Line<'a>;
    fn make_writer(&'a self) -> Line<'a> {
        Line(self)
    }
}

pub fn start() {
    let file = std::env::var_os("MACCA_BRIDGE_LOG_DIR").filter(|d| !d.is_empty()).and_then(|d| open(Path::new(&d)).ok());
    let _ = tracing_subscriber::fmt().with_writer(Journal(Mutex::new(file.map(|f| (f, 0))))).with_ansi(false).try_init();
}

/// Un fichier neuf dans `dir` (créé), après avoir retiré les plus anciens du pont.
fn open(dir: &Path) -> io::Result<File> {
    fs::create_dir_all(dir)?;
    let mut old: Vec<_> = fs::read_dir(dir)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(PREFIX) && n.ends_with(".log")))
        .collect();
    old.sort();
    for p in &old[..(old.len() + 1).saturating_sub(KEEP)] {
        let _ = fs::remove_file(p);
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    File::create(dir.join(format!("{PREFIX}{}-{}.log", stamp(now), std::process::id())))
}

/// `AAAAMMJJ-HHMMSS` en temps universel, comme les journaux du moteur.
fn stamp(unix: u64) -> String {
    let (days, s) = ((unix / 86_400) as i64, unix % 86_400);
    // Le calendrier civil depuis les jours de l'ère Unix (années comptées depuis mars).
    let z = days + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}{m:02}{d:02}-{:02}{:02}{:02}", s / 3600, s / 60 % 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stamp_is_a_date() {
        assert_eq!(stamp(0), "19700101-000000");
        assert_eq!(stamp(951_782_400), "20000229-000000");
        assert_eq!(stamp(1_797_033_951), "20261212-000551");
    }

    #[test]
    fn only_the_last_ones_are_kept() {
        let dir = std::env::temp_dir().join(format!("macca-bridge-journal-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for i in 0..12 {
            fs::write(dir.join(format!("{PREFIX}20200101-0000{i:02}-1.log")), b"x").unwrap();
        }
        fs::write(dir.join("autre.log"), b"x").unwrap();
        drop(open(&dir).unwrap());
        let count = fs::read_dir(&dir).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with(PREFIX)).count();
        assert_eq!(count, KEEP);
        assert!(dir.join("autre.log").exists() && !dir.join(format!("{PREFIX}20200101-000000-1.log")).exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
