//! Le journal du pont : la sortie d'erreur du processus et, chez un joueur, un fichier local par partie. Le lanceur démarre le
//! jeu sans sortie d'erreur, et les parties ne laissaient aucune trace de la synchronisation. `MACCA_BRIDGE_LOG_DIR` (posé par le
//! lanceur) : le dossier ; KEEP parties gardées, MAX_BYTES par fichier. Rien n'est envoyé. Un fil à part écrit : une ligne
//! coûtait 0,3 ms au fil du jeu, 5 ms quand dix passants arrivaient ensemble. `MACCA_LOG_NOW=1` écrit sur place, pour chercher
//! une fermeture du jeu jusqu'à sa dernière ligne.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tracing_subscriber::fmt::MakeWriter;

const KEEP: usize = 10;
const MAX_BYTES: u64 = 32 << 20;
const PREFIX: &str = "bridge-";

/// Au-delà (un disque bloqué, un script qui écrit tout d'un coup), les lignes sont perdues plutôt que gardées en mémoire, et le journal dit combien.
const WAITING_MAX: usize = 1 << 14;
const FLUSH_MS: u64 = 500;

struct Output {
    file: Option<(File, u64)>,
}

impl Output {
    fn write(&mut self, bytes: &[u8]) {
        let _ = io::stderr().write_all(bytes);
        if let Some((f, written)) = self.file.as_mut() {
            *written += bytes.len() as u64;
            // Plein ou illisible : la suite ne va plus qu'à la sortie d'erreur.
            if f.write_all(bytes).is_err() || *written > MAX_BYTES {
                self.file = None;
            }
        }
    }
}

enum Order {
    Line(Vec<u8>),
    Flush(SyncSender<()>),
}

enum Journal {
    Here(Mutex<Output>),
    /// La file, et les lignes perdues depuis la dernière gardée.
    Aside(SyncSender<Order>, AtomicU64),
}

static QUEUE: OnceLock<SyncSender<Order>> = OnceLock::new();

impl Journal {
    fn new(output: Output) -> Journal {
        if std::env::var_os("MACCA_LOG_NOW").is_some() {
            return Journal::Here(Mutex::new(output));
        }
        let (send, receive) = sync_channel(WAITING_MAX);
        let output = Arc::new(Mutex::new(output));
        let theirs = output.clone();
        match std::thread::Builder::new().name("macca-journal".into()).spawn(move || write_all(&receive, &theirs)) {
            Ok(_) => {
                let _ = QUEUE.set(send.clone());
                Journal::Aside(send, AtomicU64::new(0))
            }
            Err(_) => match Arc::try_unwrap(output) {
                Ok(output) => Journal::Here(output),
                Err(_) => Journal::Here(Mutex::new(Output { file: None })),
            },
        }
    }
}

fn write_all(receive: &Receiver<Order>, output: &Mutex<Output>) {
    let mut output = output.lock().unwrap_or_else(|e| e.into_inner());
    while let Ok(order) = receive.recv() {
        match order {
            Order::Line(bytes) => output.write(&bytes),
            Order::Flush(done) => drop(done.send(())),
        }
    }
}

/// Attend que tout ce qui est dit soit écrit : la partie finit.
pub fn flush() {
    flush_within(Duration::from_millis(FLUSH_MS));
}

fn flush_within(max: Duration) {
    let Some(queue) = QUEUE.get() else { return };
    let (done, wait) = sync_channel(1);
    if queue.try_send(Order::Flush(done)).is_ok() {
        let _ = wait.recv_timeout(max);
    }
}

struct Line<'a>(&'a Journal);

impl Write for Line<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        match self.0 {
            Journal::Here(output) => output.lock().unwrap_or_else(|e| e.into_inner()).write(bytes),
            Journal::Aside(queue, lost) => {
                let gap = lost.swap(0, Relaxed);
                let said = gap == 0 || queue.try_send(Order::Line(format!("  WARN journal : {gap} lignes perdues ici, trop d'un coup\n").into_bytes())).is_ok();
                if !said || queue.try_send(Order::Line(bytes.to_vec())).is_err() {
                    lost.fetch_add(if said { 1 } else { gap + 1 }, Relaxed);
                }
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
    let _ = tracing_subscriber::fmt().with_writer(Journal::new(Output { file: file.map(|f| (f, 0)) })).with_ansi(false).try_init();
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
    fn every_line_is_written_in_order() {
        let path = std::env::temp_dir().join(format!("macca-bridge-lines-{}.log", std::process::id()));
        let journal = Journal::new(Output { file: Some((File::create(&path).unwrap(), 0)) });
        for i in 0..200 {
            journal.make_writer().write_all(format!("{i}\n").as_bytes()).unwrap();
        }
        // Un PC chargé par d'autres essais écrit plus lentement que la fermeture du jeu ne l'attend.
        flush_within(Duration::from_secs(20));
        let text = fs::read_to_string(&path).unwrap();
        assert_eq!(text.lines().map(|l| l.parse::<u32>().unwrap()).collect::<Vec<_>>(), (0..200).collect::<Vec<_>>());
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn the_journal_says_how_many_lines_it_lost() {
        let (send, receive) = sync_channel(3);
        let journal = Journal::Aside(send, AtomicU64::new(0));
        let say = |text: &str| journal.make_writer().write_all(text.as_bytes()).unwrap();
        let next = || match receive.try_recv() {
            Ok(Order::Line(bytes)) => String::from_utf8(bytes).unwrap(),
            _ => String::new(),
        };
        for i in 0..5 {
            say(&format!("{i}\n"));
        }
        assert_eq!([next(), next(), next(), next()], ["0\n", "1\n", "2\n", ""]);
        say("5\n");
        assert!(next().contains(": 2 lignes perdues ici"));
        assert_eq!([next(), next()], ["5\n", ""]);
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
