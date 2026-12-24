//! Le tuyau entre les scripts du serveur et une base : il porte une requête et sa réponse, rien de plus : ni tables,
//! ni logique.
//!
//! - [`shared`] : `Database`, la base de l'exploitant (MariaDB, MySQL ou PostgreSQL), sur quelques connexions gardées ouvertes ;
//! - [`own`] : `Sqlite`, un fichier par ressource, sans rien à installer.
//!
//! Chaque demande se fait sur un fil à part et sa réponse réveille le fil des scripts. À l'arrêt, ce qui est déjà demandé se finit d'abord.

mod maria;
mod own;
mod postgres;
mod shared;
mod sql;

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::AcqRel, Ordering::Acquire, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use macca_resources::database::{Answer, Base, Database, Demand, Step, Work};
use macca_resources::transport::Wake;

pub use shared::{Address, Trouble};

/// Les demandes en attente, au plus : au-delà, le script est prévenu au lieu de remplir la mémoire.
const WAITING_MAX: usize = 20_000;
/// Une réponse plus grosse n'est pas pour un script.
const ANSWER_MAX: usize = 64 << 20;
/// Une requête plus longue s'écrit à la console, avec sa ressource.
pub const SLOW: Duration = Duration::from_millis(200);
/// Une requête SQLite plus longue est arrêtée ; une base qui ne répond pas dans ce temps est tenue pour perdue.
const LIMIT: Duration = Duration::from_secs(60);

pub struct Settings {
    /// Le dossier des fichiers SQLite.
    pub folder: PathBuf,
    pub address: Option<Address>,
    /// Les connexions gardées ouvertes vers la base de l'exploitant.
    pub connections: usize,
}

struct Job {
    id: u64,
    demand: Demand,
    asked: Instant,
}

/// Un texte pour la console, `macca.server.database_<key>`.
fn say(key: &str, values: &[&dyn std::fmt::Display]) -> String {
    macca_locales::format(&format!("macca.server.database_{key}"), values)
}

/// Ce que chaque fil partage : où rendre une réponse, et combien de demandes attendent.
struct Desk {
    answer: Mutex<Sender<(u64, Result<Answer, String>)>>,
    waiting: AtomicUsize,
    done: AtomicU64,
    took_us: AtomicU64,
    slow: AtomicU64,
    wake: Wake,
}

/// Ce que les bases ont fait depuis le démarrage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Activity {
    pub done: u64,
    /// Le temps des requêtes, sans l'attente de leur tour.
    pub took: Duration,
    /// Celles de [`SLOW`] et plus.
    pub slow: u64,
    pub waiting: usize,
}

impl Desk {
    fn finish(&self, job: Job, started: Instant, answer: Result<Answer, String>) {
        let (took, queued) = (started.elapsed(), started - job.asked);
        self.done.fetch_add(1, Relaxed);
        self.took_us.fetch_add(took.as_micros() as u64, Relaxed);
        if took >= SLOW {
            self.slow.fetch_add(1, Relaxed);
            let what = steps(&job.demand.work).first().map(|s| sql::short(&s.sql)).unwrap_or_default();
            let key = if matches!(job.demand.work, Work::Transaction(_)) { "slow_transaction" } else { "slow" };
            tracing::warn!("{}", say(key, &[&job.demand.resource, &took.as_millis(), &queued.as_millis(), &what]));
        }
        if job.demand.parting {
            if let Err(e) = answer {
                tracing::error!("{}", say("parting_failed", &[&job.demand.resource, &e]));
            }
        } else {
            let _ = self.answer.lock().unwrap_or_else(|e| e.into_inner()).send((job.id, answer));
        }
        self.waiting.fetch_sub(1, AcqRel);
        (self.wake)();
    }
}

pub struct Databases {
    desk: Arc<Desk>,
    answers: Mutex<Receiver<(u64, Result<Answer, String>)>>,
    own: own::Files,
    shared: Option<shared::Pool>,
}

impl Databases {
    pub fn new(settings: Settings, wake: Wake) -> std::io::Result<Databases> {
        let (answer, answers) = channel();
        let (done, took_us, slow) = Default::default();
        let desk = Arc::new(Desk { answer: Mutex::new(answer), waiting: AtomicUsize::new(0), done, took_us, slow, wake });
        let shared = settings.address.map(|a| shared::Pool::new(a, settings.connections.clamp(1, 64), desk.clone())).transpose()?;
        Ok(Databases { own: own::Files::new(settings.folder, desk.clone()), shared, answers: Mutex::new(answers), desk })
    }

    /// Une vraie connexion, neuve : ce que répond la base de l'exploitant et en combien de temps, ou pourquoi elle ne répond pas. `None` : aucune
    /// n'est réglée.
    pub fn test(&self) -> Option<Result<(String, Duration), Trouble>> {
        self.shared.as_ref().map(shared::Pool::test)
    }

    /// L'hôte et la base de l'exploitant, sans compte ni mot de passe.
    pub fn name(&self) -> &str {
        self.shared.as_ref().map_or("", shared::Pool::name)
    }

    pub fn waiting(&self) -> usize {
        self.desk.waiting.load(Acquire)
    }

    pub fn activity(&self) -> Activity {
        let d = &self.desk;
        Activity { done: d.done.load(Relaxed), took: Duration::from_micros(d.took_us.load(Relaxed)), slow: d.slow.load(Relaxed), waiting: self.waiting() }
    }

    /// Finit ce qui est demandé, `patience` au plus, puis ferme. Rend le nombre de demandes abandonnées.
    pub fn close(&self, patience: Duration) -> usize {
        self.own.close();
        if let Some(s) = &self.shared {
            s.close();
        }
        let end = Instant::now() + patience;
        while self.waiting() > 0 && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(5));
        }
        self.waiting()
    }
}

impl Database for Databases {
    fn send(&self, id: u64, demand: Demand) -> Result<(), String> {
        let dialect = match (demand.base, &self.shared) {
            (Base::Own, _) => sql::Dialect::Sqlite,
            (Base::Shared, Some(pool)) => pool.dialect(),
            (Base::Shared, None) => sql::Dialect::Maria,
        };
        for step in steps(&demand.work) {
            sql::check(&step.sql, dialect, matches!(demand.work, Work::Transaction(_)))?;
        }
        if self.desk.waiting.fetch_add(1, AcqRel) >= WAITING_MAX {
            self.desk.waiting.fetch_sub(1, AcqRel);
            return Err(format!("{WAITING_MAX} queries are already waiting: the database does not follow"));
        }
        let job = Job { id, demand, asked: Instant::now() };
        let sent = match (job.demand.base, &self.shared) {
            (Base::Own, _) => self.own.send(job),
            (Base::Shared, Some(pool)) => pool.send(job),
            (Base::Shared, None) => Err("no database is set on this server: write `set database_url \"mysql://user:password@host/name\"` (or postgresql://…) in secrets.cfg, or use Sqlite".to_owned()),
        };
        sent.inspect_err(|_| {
            self.desk.waiting.fetch_sub(1, AcqRel);
        })
    }

    fn answers(&self) -> Vec<(u64, Result<Answer, String>)> {
        self.answers.lock().unwrap_or_else(|e| e.into_inner()).try_iter().collect()
    }
}

fn steps(work: &Work) -> &[Step] {
    match work {
        Work::Query(s) | Work::Execute(s) => std::slice::from_ref(s),
        Work::Transaction(steps) => steps,
    }
}

/// Le nombre de valeurs doit être celui des `?` : une de moins vaudrait NULL en silence.
fn count(expected: usize, given: usize) -> Result<(), String> {
    if expected == given { Ok(()) } else { Err(format!("the query has {expected} '?' and {given} value(s) were given (a nil at the end is lost: write Database.null)")) }
}
