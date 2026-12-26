//! Le journal du serveur : chaque ligne va à la fenêtre et au fichier du jour (`data\logs\`, gardé 14 jours), jamais
//! ailleurs. Les valeurs de `secrets.cfg` y sont masquées, avant la fenêtre comme avant le fichier (`secrets.rs`).
//!
//! La fenêtre s'écrit depuis un fil à part. Celle de Windows 10 et de Windows Server retient toute écriture tant qu'un texte y est sélectionné, et un simple clic suffit : le serveur s'y figeait, puis le
//! surveillant le coupait.

use std::borrow::Cow;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::time::Duration;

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

/// Un script qui écrit sans arrêt ne remplit pas le disque : le fichier du jour recommence à cette taille, sa part d'avant gardée (`….1.log`), et le tout ne dépasse pas l'autre.
const DAY_MAX: u64 = 256 << 20;
const ALL_MAX: u64 = 2 << 30;

/// Les lignes qui attendent la fenêtre : au-delà, elle en saute, et le fichier les a toutes.
const WINDOW_WAITING: usize = 4_096;
/// Ce qu'on laisse à la fenêtre pour tout dire, à la fin du programme.
const LAST_WORDS: Duration = Duration::from_millis(500);

enum Order {
    Say(String),
    Done(SyncSender<()>),
}

static WINDOW: OnceLock<SyncSender<Order>> = OnceLock::new();
static SKIPPED: AtomicU64 = AtomicU64::new(0);

/// Dit une ligne à la fenêtre, sans jamais l'attendre.
fn say(text: String) {
    let window = WINDOW.get_or_init(|| {
        let (send, receive) = sync_channel(WINDOW_WAITING);
        let _ = std::thread::Builder::new().name("window".into()).spawn(move || speak(&receive, &mut std::io::stdout()));
        send
    });
    if window.try_send(Order::Say(text)).is_err() {
        SKIPPED.fetch_add(1, Relaxed);
    }
}

/// Une ligne pour la fenêtre seule : ce qui ne peut pas s'écrire sur le disque.
pub fn tell(text: &str) {
    say(format!("{text}\n"));
}

fn speak(orders: &Receiver<Order>, to: &mut dyn Write) {
    for order in orders {
        match order {
            Order::Say(text) => {
                let _ = to.write_all(text.as_bytes());
                let missed = SKIPPED.swap(0, Relaxed);
                if missed > 0 {
                    let _ = writeln!(to, "… {}", texts::tf("window_skipped", &[&missed]));
                }
                let _ = to.flush();
            }
            Order::Done(told) => drop(told.send(())),
        }
    }
}

/// Le programme finit : la fenêtre dit ce qui attendait, si elle le veut bien.
pub fn flush() {
    let (told, done) = sync_channel(1);
    if WINDOW.get().is_some_and(|window| window.try_send(Order::Done(told)).is_ok()) {
        let _ = done.recv_timeout(LAST_WORDS);
    }
}

struct File {
    date: Option<NaiveDate>,
    f: Option<std::fs::File>,
    size: u64,
    /// La taille où il recommencera.
    limit: u64,
}

/// Où va le journal. Se partage entre les fils : chaque ligne est écrite d'un seul coup.
#[derive(Clone)]
pub struct Journal {
    folder: PathBuf,
    /// La taille où le fichier du jour recommence. Un seul programme le fait, le serveur : à deux, avec le surveillant, le second écraserait la part que le premier vient de garder.
    most: u64,
    file: Arc<Mutex<File>>,
    masks: Arc<RwLock<Vec<String>>>,
}

/// Le nom du fichier d'un jour.
pub fn day_name(date: NaiveDate) -> String {
    format!("server-{}.log", date.format("%Y-%m-%d"))
}

/// Sa part d'avant, quand il a recommencé.
fn part_name(date: NaiveDate) -> String {
    format!("server-{}.1.log", date.format("%Y-%m-%d"))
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

/// Le jour d'un fichier du journal. Un nom à un signe près n'en est pas un : une copie que l'exploitant a gardée.
fn day_of(name: &str) -> Option<NaiveDate> {
    let date = NaiveDate::parse_from_str(name.get(7..17)?, "%Y-%m-%d").ok()?;
    (name == day_name(date) || name == part_name(date)).then_some(date)
}

/// Retire les fichiers du journal plus vieux que [`KEEP_DAYS`], et les plus vieux jours au-delà de `most` en tout.
fn purge(folder: &Path, today: NaiveDate, most: u64) {
    let Ok(inputs) = std::fs::read_dir(folder) else { return };
    let mut all: Vec<_> = inputs.flatten().filter_map(|e| Some((day_of(&e.file_name().to_string_lossy())?, e.path(), e.metadata().map_or(0, |m| m.len())))).collect();
    all.sort_by_key(|(date, ..)| std::cmp::Reverse(*date));
    let mut total = 0;
    for (date, path, size) in all {
        total += size;
        if (today - date).num_days() > KEEP_DAYS || (date != today && total > most) {
            let _ = std::fs::remove_file(path);
        }
    }
}

fn size(file: &Option<std::fs::File>) -> u64 {
    file.as_ref().and_then(|f| f.metadata().ok()).map_or(0, |m| m.len())
}

impl Journal {
    pub fn new(folder: &Path, masks: Vec<String>) -> Result<Journal, String> {
        std::fs::create_dir_all(folder).map_err(|e| format!("{} : {e}", folder.display()))?;
        Ok(Journal {
            folder: folder.to_path_buf(),
            most: u64::MAX,
            file: Arc::new(Mutex::new(File { date: None, f: None, size: 0, limit: u64::MAX })),
            masks: Arc::new(RwLock::new(masks)),
        })
    }

    /// Ces valeurs se masquent aussi : un secret changé pendant que le serveur tourne, dont l'ancienne valeur attend peut-être encore d'être écrite.
    pub fn mask_also(&self, more: Vec<String>) {
        let mut masks = self.masks.write().unwrap_or_else(|e| e.into_inner());
        masks.extend(more);
        // Les plus longues d'abord : une valeur qui en contient une autre est masquée entière.
        masks.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
        masks.dedup();
    }

    /// Ce qui se masque à partir de maintenant.
    pub fn mask(&self, masks: Vec<String>) {
        *self.masks.write().unwrap_or_else(|e| e.into_inner()) = masks;
    }

    /// Un texte sans les secrets.
    pub fn hide<'a>(&self, text: &'a str) -> Cow<'a, str> {
        hide(text, &self.masks.read().unwrap_or_else(|e| e.into_inner()))
    }

    /// Écrit une ligne déjà mise en forme (elle finit par un retour à la ligne) : fichier du jour, et fenêtre.
    fn write(&self, bytes: &[u8]) {
        let raw = String::from_utf8_lossy(bytes);
        let text = self.hide(&raw);
        {
            let mut file = self.file.lock().unwrap_or_else(|e| e.into_inner());
            let today = Local::now().date_naive();
            if file.date != Some(today) || file.f.is_none() {
                file.f = self.open(today);
                file.size = size(&file.f);
                file.limit = self.most;
                if file.date.replace(today) != Some(today) {
                    purge(&self.folder, today, ALL_MAX);
                }
            }
            if file.size >= file.limit {
                file.f = None;
                let kept = std::fs::rename(self.folder.join(day_name(today)), self.folder.join(part_name(today)));
                file.f = self.open(today);
                file.size = size(&file.f);
                // Refusé, sa part d'avant est tenue par un autre programme : il continue, et recommencera une taille plus loin.
                file.limit = if kept.is_ok() { self.most } else { file.size.saturating_add(self.most) };
                purge(&self.folder, today, ALL_MAX);
            }
            if file.f.as_mut().is_some_and(|f| f.write_all(text.as_bytes()).is_ok()) {
                file.size += text.len() as u64;
            }
        }
        say(text.into_owned());
    }

    fn open(&self, day: NaiveDate) -> Option<std::fs::File> {
        std::fs::OpenOptions::new().create(true).append(true).open(self.folder.join(day_name(day))).ok()
    }

    /// Une ligne écrite directement, sans passer par `tracing` (le surveillant, qui n'en installe pas).
    pub fn note(&self, text: &str) {
        // Le serveur a pu recommencer le fichier du jour : celui que nous tenions a changé de nom.
        self.file.lock().unwrap_or_else(|e| e.into_inner()).f = None;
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
        // Un repère est toujours entre deux lignes. Plus court que lui, ou coupé là au milieu d'une ligne, le fichier a recommencé depuis.
        let mut before = [0u8];
        let there = marker.0 == date && marker.1 <= size && marker.1 > 0;
        let whole = there && f.seek(SeekFrom::Start(marker.1 - 1)).and_then(|_| f.read_exact(&mut before)).is_ok() && before == *b"\n";
        let from = if whole { marker.1 } else { 0 };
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
    let journal = Journal { most: DAY_MAX, ..Journal::new(folder, masks)? };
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
        // Ce que l'exploitant garde là, même bien nommé, n'est pas à nous.
        let other = ["notes.txt", "server-2025-01-01.1.1.log", "server-2025-01-01 (copie).log", "server-2025-01-01.log.zip"].map(|n| d.join(n));
        for f in [&old, &recent].into_iter().chain(&other) {
            std::fs::write(f, "x\n").unwrap();
        }
        let j = Journal::new(&d, vec!["secret1".to_owned()]).unwrap();
        j.note("avant le lancement");
        let marker = j.marker();
        j.note("bonjour secret1");
        assert!(!old.exists() && recent.exists() && other.iter().all(|f| f.exists()));
        let lines = j.lines_from(marker, 5);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].ends_with("bonjour ***"));
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// Une fenêtre qui ne rend jamais la main (un texte y est sélectionné) : ce qui se dit n'attend pas, et le fichier a tout.
    #[test]
    fn a_held_window_holds_nobody() {
        struct Held(Receiver<()>);
        impl Write for Held {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                let _ = self.0.recv();
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let ((send, receive), (free, held)) = (sync_channel(2), sync_channel::<()>(0));
        let speaks = std::thread::spawn(move || speak(&receive, &mut Held(held)));
        let start = std::time::Instant::now();
        let kept = (0..100).filter(|n| send.try_send(Order::Say(format!("{n}\n"))).is_ok()).count();
        assert!(kept <= 3 && start.elapsed() < Duration::from_secs(1), "{kept}");
        drop((free, send));
        speaks.join().unwrap();
    }

    /// Un script bavard : le fichier du jour recommence, sa part d'avant gardée ; au-delà du tout, les plus vieux jours partent.
    #[test]
    fn a_noisy_day_does_not_fill_the_disk() {
        let d = std::env::temp_dir().join(format!("macca-server-bavard-{}", std::process::id()));
        let j = Journal { most: 1_000, ..Journal::new(&d, Vec::new()).unwrap() };
        let (today, watchdog) = (Local::now().date_naive(), Journal::new(&d, Vec::new()).unwrap());
        watchdog.note("il démarre");
        let marker = j.marker();
        (0..100).for_each(|n| j.write(format!("ligne {n:03} {}\n", "x".repeat(40)).as_bytes()));
        let names = |d: &Path| { let mut n: Vec<_> = std::fs::read_dir(d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect(); n.sort(); n };
        assert_eq!(names(&d), [part_name(today), day_name(today)]);
        assert!(std::fs::metadata(d.join(part_name(today))).unwrap().len() < 1_100);
        assert!(j.lines_from(marker, 5).last().unwrap().starts_with("ligne 099"));
        watchdog.note("il finit");
        assert!(std::fs::read_to_string(d.join(day_name(today))).unwrap().ends_with("il finit\n"), "dans le neuf");
        let day = |n: u64| today - chrono::Days::new(n);
        [1, 2, 3].iter().for_each(|n| std::fs::write(d.join(day_name(day(*n))), "y".repeat(2_000)).unwrap());
        // Le jour même pèse de mille à deux mille cents octets.
        purge(&d, today, 4_500);
        assert_eq!(names(&d), [day_name(day(1)), part_name(today), day_name(today)]);
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// Le surveillant écrit dans le même fichier et ne le recommence jamais. Et quand la part d'avant ne se remplace pas, le fichier continue, sans rien perdre, jusqu'à la taille suivante.
    #[test]
    fn only_the_server_restarts_its_file() {
        let d = std::env::temp_dir().join(format!("macca-server-part-{}", std::process::id()));
        let j = Journal { most: 1_000, ..Journal::new(&d, Vec::new()).unwrap() };
        let (today, watchdog) = (Local::now().date_naive(), Journal::new(&d, Vec::new()).unwrap());
        let (whole, part) = (d.join(day_name(today)), d.join(part_name(today)));
        watchdog.note(&"n".repeat(1_100));
        watchdog.note("encore");
        assert!(!part.exists());
        // Un dossier de ce nom : le renommage est refusé.
        std::fs::create_dir_all(part.join("tenu")).unwrap();
        (0..30).for_each(|n| j.write(format!("ligne {n:03} {}\n", "x".repeat(40)).as_bytes()));
        let text = std::fs::read_to_string(&whole).unwrap();
        assert!(text.contains("encore") && (0..30).all(|n| text.contains(&format!("ligne {n:03} "))));
        // Libéré : à la taille suivante, il recommence.
        std::fs::remove_dir_all(&part).unwrap();
        (30..60).for_each(|n| j.write(format!("ligne {n:03} {}\n", "x".repeat(40)).as_bytes()));
        assert!(part.is_file() && std::fs::metadata(&whole).unwrap().len() < 1_100);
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
