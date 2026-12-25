//! Le journal du serveur : chaque ligne va à la console et au fichier du jour (`data\logs\`, gardé 14 jours), jamais
//! ailleurs. Les valeurs de `secrets.cfg` y sont masquées, avant la console comme avant le fichier (`secrets.rs`).

use std::borrow::Cow;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};

use chrono::{Local, NaiveDate};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::fmt::format::Writer;
use tracing_subscriber::fmt::time::FormatTime;

use crate::texts;

/// Les fichiers du journal plus vieux que ces jours-là sont retirés, au premier lancement de chaque jour.
pub const KEEP_DAYS: i64 = 14;

/// Ce qui remplace un secret dans le journal.
const MASK: &str = "***";

/// Ce qu'un relevé de plantage relit au plus de la fin du journal : un journal inondé n'abat pas le surveillant.
pub const MAX_END: u64 = 1 << 20;

struct File {
    date: Option<NaiveDate>,
    f: Option<std::fs::File>,
}

/// Où va le journal. Se partage entre les fils : chaque ligne est écrite d'un seul coup.
#[derive(Clone)]
pub struct Journal {
    folder: PathBuf,
    file: Arc<Mutex<File>>,
    masks: Arc<RwLock<Vec<String>>>,
}

/// Le nom du fichier d'un jour.
pub fn day_name(date: NaiveDate) -> String {
    format!("server-{}.log", date.format("%Y-%m-%d"))
}

/// Une ligne sans les secrets.
fn hide<'a>(text: &'a str, masks: &[String]) -> Cow<'a, str> {
    if !masks.iter().any(|m| text.contains(m.as_str())) {
        return Cow::Borrowed(text);
    }
    let mut s = text.to_owned();
    for m in masks {
        s = s.replace(m.as_str(), MASK);
    }
    Cow::Owned(s)
}

/// Retire les fichiers du journal plus vieux que [`KEEP_DAYS`] (les seuls fichiers `server-AAAA-MM-JJ.log`).
fn purge(folder: &Path, today: NaiveDate) {
    let Ok(inputs) = std::fs::read_dir(folder) else { return };
    for e in inputs.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Some(date) = name.strip_prefix("server-").and_then(|n| n.strip_suffix(".log")) else { continue };
        let Ok(date) = NaiveDate::parse_from_str(date, "%Y-%m-%d") else { continue };
        if (today - date).num_days() > KEEP_DAYS {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

impl Journal {
    pub fn new(folder: &Path, masks: Vec<String>) -> Result<Journal, String> {
        std::fs::create_dir_all(folder).map_err(|e| format!("{} : {e}", folder.display()))?;
        Ok(Journal {
            folder: folder.to_path_buf(),
            file: Arc::new(Mutex::new(File { date: None, f: None })),
            masks: Arc::new(RwLock::new(masks)),
        })
    }

    /// Ce qui se masque à partir de maintenant.
    pub fn mask(&self, masks: Vec<String>) {
        *self.masks.write().unwrap_or_else(|e| e.into_inner()) = masks;
    }

    /// Un texte sans les secrets.
    pub fn hide<'a>(&self, text: &'a str) -> Cow<'a, str> {
        hide(text, &self.masks.read().unwrap_or_else(|e| e.into_inner()))
    }

    /// Écrit une ligne déjà mise en forme (elle finit par un retour à la ligne) : console, puis fichier du jour.
    fn write(&self, bytes: &[u8]) {
        let raw = String::from_utf8_lossy(bytes);
        let text = self.hide(&raw);
        {
            let mut console = std::io::stdout().lock();
            let _ = console.write_all(text.as_bytes());
            let _ = console.flush();
        }
        let mut file = self.file.lock().unwrap_or_else(|e| e.into_inner());
        let today = Local::now().date_naive();
        if file.date != Some(today) || file.f.is_none() {
            file.f = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(self.folder.join(day_name(today)))
                .ok();
            file.date = Some(today);
            purge(&self.folder, today);
        }
        if let Some(f) = &mut file.f {
            let _ = f.write_all(text.as_bytes());
        }
    }

    /// Une ligne écrite directement, sans passer par `tracing` (le surveillant, qui n'en installe pas).
    pub fn note(&self, text: &str) {
        self.write(format!("{} {text}\n", Local::now().format("%Y-%m-%d %H:%M:%S")).as_bytes());
    }

    /// Où en est le fichier du jour : sa taille, et sa date (le surveillant la note avant de lancer le serveur).
    pub fn marker(&self) -> (NaiveDate, u64) {
        let date = Local::now().date_naive();
        let size = std::fs::metadata(self.folder.join(day_name(date))).map(|m| m.len()).unwrap_or(0);
        (date, size)
    }

    /// Les `n` dernières lignes écrites depuis `marker`, pour le relevé d'un plantage ; si le jour a changé, le fichier
    /// du jour entier. Seule la fin du fichier est lue ([`MAX_END`]).
    pub fn lines_from(&self, marker: (NaiveDate, u64), n: usize) -> Vec<String> {
        use std::io::{Read, Seek, SeekFrom};
        let date = Local::now().date_naive();
        let Ok(mut f) = std::fs::File::open(self.folder.join(day_name(date))) else { return Vec::new() };
        let size = f.metadata().map_or(0, |m| m.len());
        let from = if marker.0 == date { marker.1.min(size) } else { 0 };
        let start = from.max(size.saturating_sub(MAX_END));
        let mut bytes = Vec::new();
        if f.seek(SeekFrom::Start(start)).is_err() || f.take(MAX_END).read_to_end(&mut bytes).is_err() {
            return Vec::new();
        }
        let text = String::from_utf8_lossy(&bytes);
        let mut lines: Vec<&str> = text.lines().collect();
        // Lu à partir du milieu d'une ligne : elle est retirée.
        if start > from && !lines.is_empty() {
            lines.remove(0);
        }
        lines[lines.len().saturating_sub(n)..].iter().map(|l| (*l).to_owned()).collect()
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }
}

/// Une ligne du journal en cours d'écriture : `tracing` l'écrit par morceaux, elle part entière à la fin.
pub struct Line {
    journal: Journal,
    buffer: Vec<u8>,
}

impl Write for Line {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.buffer.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Drop for Line {
    fn drop(&mut self) {
        if !self.buffer.is_empty() {
            self.journal.write(&self.buffer);
        }
    }
}

impl<'a> MakeWriter<'a> for Journal {
    type Writer = Line;

    fn make_writer(&'a self) -> Line {
        Line { journal: self.clone(), buffer: Vec::with_capacity(256) }
    }
}

/// L'heure locale en tête de chaque ligne.
struct Time;

impl FormatTime for Time {
    fn format_time(&self, w: &mut Writer<'_>) -> std::fmt::Result {
        write!(w, "{}", Local::now().format("%Y-%m-%d %H:%M:%S"))
    }
}

/// Installe le journal du programme (une fois) : `tracing` vers la console et le fichier du jour ; une panique y est
/// écrite aussi. Le niveau se règle par `MACCA_SERVER_LOG` (par défaut : `info`).
pub fn installer(folder: &Path, masks: Vec<String>) -> Result<Journal, String> {
    let journal = Journal::new(folder, masks)?;
    let filter = EnvFilter::try_from_env("MACCA_SERVER_LOG").unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_writer(journal.clone())
        .with_ansi(false)
        .with_target(false)
        .with_timer(Time)
        .with_env_filter(filter)
        .try_init()
        .map_err(|e| e.to_string())?;
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!("{}", texts::tf("panic", &[&info]));
        before(info);
    }));
    Ok(journal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_exit_never() {
        let masks = vec!["un mot de passe".to_owned(), "macca".to_owned()];
        assert_eq!(hide("connexion : un mot de passe, utilisateur macca", &masks), "connexion : ***, utilisateur ***");
        assert!(matches!(hide("rien à cacher", &masks), Cow::Borrowed(_)));
    }

    #[test]
    fn one_file_per_day_kept_fourteen_days() {
        let d = std::env::temp_dir().join(format!("macca-server-journal-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let today = Local::now().date_naive();
        let old = d.join(day_name(today - chrono::Days::new(15)));
        let recent = d.join(day_name(today - chrono::Days::new(3)));
        let other = d.join("notes.txt");
        for f in [&old, &recent, &other] {
            std::fs::write(f, "x\n").unwrap();
        }
        let j = Journal::new(&d, vec!["secret1".to_owned()]).unwrap();
        j.note("avant le lancement");
        let marker = j.marker();
        j.note("bonjour secret1");
        assert!(!old.exists() && recent.exists() && other.exists());
        let lines = j.lines_from(marker, 5);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].ends_with("bonjour ***"));
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// Un journal de 3 Mo, plus que ce qu'il relit : jamais un morceau de ligne.
    #[test]
    fn snapshot_reads_end_journal() {
        let d = std::env::temp_dir().join(format!("macca-server-fin-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let j = Journal::new(&d, Vec::new()).unwrap();
        let marker = j.marker();
        let today = Local::now().date_naive();
        let mut text = String::new();
        for i in 0..30_000 {
            text.push_str(&format!("ligne {i:06} {}\n", "x".repeat(90)));
        }
        std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(d.join(day_name(today)))
            .and_then(|mut f| f.write_all(text.as_bytes()))
            .unwrap();
        let lines = j.lines_from(marker, 200);
        assert_eq!(lines.len(), 200);
        assert!(lines[0].starts_with("ligne 029800 "), "{}", lines[0]);
        assert!(lines[199].starts_with("ligne 029999 "), "{}", lines[199]);
        // Toute la fin, plus que ce que le relevé relit : pas de morceau de ligne en tête.
        let all = j.lines_from(marker, usize::MAX);
        assert!(all.len() < 30_000 && all[0].starts_with("ligne ") && all[0].len() == 103, "{}", all[0]);
        std::fs::remove_dir_all(&d).unwrap();
    }
}
