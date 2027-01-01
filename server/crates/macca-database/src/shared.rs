//! `Database` : la base de l'exploitant, MariaDB, MySQL ou PostgreSQL. Quelques connexions gardées ouvertes, chacune sur son fil, prennent les demandes
//! dans l'ordre. En panne, la console est prévenue une fois, chaque script reçoit son erreur aussitôt, et la connexion se refait seule. Ce qui est propre à
//! chaque base : [`crate::maria`] et [`crate::postgres`].

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use macca_resources::database::{Answer, Cell, Step, Work};

use crate::sql::Dialect;
use crate::{Desk, Job, maria, postgres, say, sql};

pub const CONNECT: Duration = Duration::from_secs(5);
/// En panne : une nouvelle tentative au plus tous les…
const AGAIN: Duration = Duration::from_secs(2);
/// La machine redémarre : le serveur est souvent prêt avant la base (jusqu'à 26 s, mesuré le 31/12/2026, et plus quand elle se répare après une panne de courant). Tant qu'elle n'a encore jamais répondu, une demande l'attend, jusque-là au plus.
const FIRST_ANSWER: Duration = Duration::from_secs(60);
/// Une connexion qui dort depuis plus longtemps est vérifiée avant de servir.
const ASLEEP: Duration = Duration::from_secs(30);
/// Une transaction bloquée par une autre est défaite par la base : elle se refait, tant de fois au plus.
const DEADLOCKS: usize = 3;

/// Une connexion vers une base, quelle qu'elle soit.
pub trait Driver: Send {
    fn alive(&mut self) -> bool;
    /// Après une procédure, qui peut laisser des réglages ou une transaction derrière elle. Faux : la connexion ne sert plus.
    fn clean(&mut self) -> bool {
        true
    }
    fn rows(&mut self, s: &Step) -> Result<Answer, Failure>;
    /// Les lignes changées, et le numéro donné à la ligne ajoutée.
    fn execute(&mut self, s: &Step) -> Result<(u64, Option<i64>), Failure>;
    /// BEGIN, COMMIT, ROLLBACK. `safe` : perdu en route, rien n'est gardé.
    fn order(&mut self, order: &str, safe: bool) -> Result<(), Failure>;
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Encryption {
    None,
    /// Le certificat est vérifié.
    Verified,
    /// Un certificat fait par l'exploitant : chiffré, pas vérifié.
    Unverified,
}

/// Une adresse lue.
pub struct Read<T> {
    pub opts: T,
    pub host: String,
    pub port: u16,
    pub base: String,
    pub password: Option<String>,
}

// Une seule adresse par programme : sa taille ne compte pas.
#[allow(clippy::large_enum_variant)]
#[derive(Clone)]
enum Kind {
    Maria(mysql::Opts),
    Postgres(postgres::Opts),
}

/// L'adresse de la base, lue dans les secrets : jamais affichée.
#[derive(Clone)]
pub struct Address {
    kind: Kind,
    host: String,
    password: Option<String>,
    /// L'hôte et la base, pour la console ; ni le compte ni le mot de passe.
    pub name: String,
    pub encrypted: bool,
}

impl Address {
    /// `mysql://compte:mot de passe@hôte:3306/base`, `mariadb://…` ou `postgresql://…`. `?ssl=true` chiffre et vérifie le certificat ;
    /// `?ssl=unverified` chiffre seulement. L'erreur est la fin d'une clé de texte : jamais un morceau de l'adresse.
    pub fn parse(url: &str) -> Result<Address, &'static str> {
        fn made<T>(r: Read<T>, encrypted: bool, kind: fn(T) -> Kind) -> Address {
            Address { kind: kind(r.opts), name: format!("{}:{}/{}", r.host, r.port, r.base), host: r.host, password: r.password, encrypted }
        }
        let (scheme, rest) = url.trim().split_once("://").ok_or("address_shape")?;
        let (rest, options) = rest.split_once('?').unwrap_or((rest, ""));
        let mut encryption = Encryption::None;
        for option in options.split('&').filter(|o| !o.is_empty()) {
            encryption = match option {
                "ssl=true" => Encryption::Verified,
                "ssl=unverified" => Encryption::Unverified,
                "ssl=false" => Encryption::None,
                _ => return Err("address_option"),
            };
        }
        let encrypted = encryption != Encryption::None;
        match scheme.to_ascii_lowercase().as_str() {
            "mysql" | "mariadb" => Ok(made(maria::read(rest, encryption)?, encrypted, Kind::Maria)),
            "postgres" | "postgresql" => Ok(made(postgres::read(rest, encryption)?, encrypted, Kind::Postgres)),
            _ => Err("address_shape"),
        }
    }

    /// Le mot de passe seul, à masquer dans le journal.
    pub fn password(&self) -> Option<&str> {
        self.password.as_deref()
    }

    /// Une base d'une autre machine, sans chiffrement.
    pub fn exposed(&self) -> bool {
        let here = self.host.eq_ignore_ascii_case("localhost")
            || self.host.trim_matches(['[', ']']).parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback());
        !self.encrypted && !here
    }

    pub(crate) fn dialect(&self) -> Dialect {
        match self.kind {
            Kind::Maria(_) => Dialect::Maria,
            Kind::Postgres(_) => Dialect::Postgres,
        }
    }

    /// Une connexion neuve, et ce que la base dit d'elle.
    fn open(&self) -> Result<(Box<dyn Driver>, String), Trouble> {
        let opened = match &self.kind {
            Kind::Maria(o) => maria::open(o).map(|(c, v)| (Box::new(c) as Box<dyn Driver>, v)),
            Kind::Postgres(o) => postgres::open(o).map(|(c, v)| (Box::new(c) as Box<dyn Driver>, v)),
        };
        // Chiffrée, ce qui n'est ni une réponse de la base ni une panne du réseau vient du certificat.
        opened.map_err(|t| if self.encrypted && t == Trouble::Lost { Trouble::Encryption } else { t })
    }
}

/// Ce que les fils savent ensemble de la base.
struct Health {
    /// `None` : pas encore essayée.
    up: Option<bool>,
    /// La dernière panne, et quand réessayer.
    problem: String,
    again: Instant,
    /// Le départ du serveur ; et si on l'attend encore : elle n'a jamais répondu, et rien ne dit que son adresse est fausse.
    born: Instant,
    expected: bool,
}

/// Les dernières écritures de chaque ressource arrêtée, pas encore finies : relancée, elle attend qu'elles le soient avant de lire. Sans cela elle
/// relirait l'ancien argent d'un joueur, puis l'écrirait par-dessus le bon.
#[derive(Default)]
struct Partings {
    left: Mutex<std::collections::HashMap<String, usize>>,
    done: Condvar,
}

impl Partings {
    fn asked(&self, resource: &str) {
        *self.left.lock().unwrap_or_else(|e| e.into_inner()).entry(resource.to_owned()).or_default() += 1;
    }

    fn finished(&self, resource: &str) {
        let mut left = self.left.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(n) = left.get_mut(resource) {
            *n -= 1;
            if *n == 0 {
                left.remove(resource);
                self.done.notify_all();
            }
        }
    }

    /// Les demandes sont prises dans l'ordre : celles d'avant sont déjà sur un autre fil, elles finiront.
    fn wait(&self, resource: &str) {
        let left = self.left.lock().unwrap_or_else(|e| e.into_inner());
        drop(self.done.wait_while(left, |l| l.contains_key(resource)).unwrap_or_else(|e| e.into_inner()));
    }
}

pub struct Pool {
    address: Address,
    partings: Arc<Partings>,
    /// `None` : fermé.
    jobs: Mutex<Option<Sender<Job>>>,
}

impl Pool {
    pub fn new(address: Address, connections: usize, desk: Arc<Desk>) -> std::io::Result<Pool> {
        let (send, receive) = channel();
        let receive = Arc::new(Mutex::new(receive));
        let health = Arc::new(Mutex::new(Health { up: None, problem: String::new(), again: Instant::now(), born: Instant::now(), expected: true }));
        let partings = Arc::new(Partings::default());
        for n in 0..connections {
            let mut link = Link { address: address.clone(), health: health.clone(), conn: None, used: Instant::now() };
            let (jobs, desk, partings) = (receive.clone(), desk.clone(), partings.clone());
            std::thread::Builder::new().name(format!("macca-base-{n}")).spawn(move || {
                // Le premier fil dit au démarrage si la base répond.
                if n == 0 {
                    let _ = link.open();
                }
                work(&mut link, &jobs, &desk, &partings);
            })?;
        }
        Ok(Pool { address, partings, jobs: Mutex::new(Some(send)) })
    }

    pub fn send(&self, job: Job) -> Result<(), String> {
        let jobs = self.jobs.lock().unwrap_or_else(|e| e.into_inner());
        if job.demand.parting && jobs.is_some() {
            self.partings.asked(&job.demand.resource);
        }
        jobs.as_ref().and_then(|j| j.send(job).ok()).ok_or_else(|| "the server is stopping".to_owned())
    }

    pub fn name(&self) -> &str {
        &self.address.name
    }

    pub fn close(&self) {
        self.jobs.lock().unwrap_or_else(|e| e.into_inner()).take();
    }

    pub fn dialect(&self) -> Dialect {
        self.address.dialect()
    }

    /// Sur un fil à part : une connexion ne se fait pas depuis un fil du réseau.
    pub fn test(&self) -> Result<(String, Duration), Trouble> {
        let opened = std::thread::scope(|s| {
            s.spawn(|| {
                let started = Instant::now();
                self.address.open().map(|(_, version)| (version, started.elapsed()))
            })
            .join()
        });
        opened.unwrap_or(Err(Trouble::Lost))
    }
}

fn work(link: &mut Link, jobs: &Mutex<Receiver<Job>>, desk: &Desk, partings: &Partings) {
    loop {
        let next = jobs.lock().unwrap_or_else(|e| e.into_inner()).recv_timeout(Duration::from_secs(5));
        match next {
            Ok(job) => {
                if !job.demand.parting {
                    partings.wait(&job.demand.resource);
                }
                // Avant le chronomètre : ce temps-là n'est pas celui de la requête.
                link.wait_for_the_first_answer();
                let started = Instant::now();
                let answer = link.run(&job.demand.work);
                if job.demand.parting {
                    partings.finished(&job.demand.resource);
                }
                desk.finish(job, started, answer);
            }
            // Rien à faire : si la base est en panne, on regarde si elle est revenue.
            Err(RecvTimeoutError::Timeout) => {
                if link.health.lock().unwrap_or_else(|e| e.into_inner()).up == Some(false) {
                    let _ = link.open();
                }
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// Où une demande a échoué.
pub enum Failure {
    /// La base a répondu non : la connexion reste bonne.
    Said(String),
    /// La connexion est perdue, et rien n'a pu être gardé : à refaire sans risque.
    Before(Trouble),
    /// La connexion est perdue au moment d'écrire : impossible de savoir.
    Unknown(Trouble),
    /// Défaite par la base (bloquée par une autre transaction, table changée entre-temps) : la refaire a un sens.
    Again(String),
}

struct Link {
    address: Address,
    health: Arc<Mutex<Health>>,
    conn: Option<Box<dyn Driver>>,
    used: Instant,
}

impl Link {
    /// La connexion, ouverte ou refaite ; l'erreur aussitôt si la base vient de ne pas répondre.
    fn open(&mut self) -> Result<&mut dyn Driver, String> {
        if self.used.elapsed() > ASLEEP && self.conn.as_mut().is_some_and(|c| !c.alive()) {
            self.conn = None;
        }
        self.used = Instant::now();
        if self.conn.is_none() {
            {
                let mut h = self.health.lock().unwrap_or_else(|e| e.into_inner());
                if h.up == Some(false) && Instant::now() < h.again {
                    return Err(h.problem.clone());
                }
                // Un seul fil essaie à la fois ; les autres rendent la panne connue.
                h.again = Instant::now() + CONNECT + AGAIN;
            }
            let started = Instant::now();
            let opened = self.address.open();
            let mut h = self.health.lock().unwrap_or_else(|e| e.into_inner());
            match opened {
                Ok((conn, version)) => {
                    if h.up != Some(true) {
                        tracing::info!("{}", say("up", &[&self.address.name, &version, &started.elapsed().as_millis()]));
                    }
                    h.up = Some(true);
                    h.expected = false;
                    self.conn = Some(conn);
                }
                Err(trouble) => {
                    h.problem = format!("the database does not answer: {trouble}");
                    h.expected &= matches!(trouble, Trouble::Closed | Trouble::Silent(_) | Trouble::Lost | Trouble::NotYet(_));
                    h.again = Instant::now() + AGAIN;
                    if h.up != Some(false) {
                        if h.expected && h.born.elapsed() < FIRST_ANSWER {
                            tracing::warn!("{}", say("late", &[&self.address.name, &trouble.text(), &FIRST_ANSWER.as_secs()]));
                        } else {
                            tracing::error!("{}", say("down", &[&self.address.name, &trouble.text()]));
                        }
                    }
                    h.up = Some(false);
                    return Err(h.problem.clone());
                }
            }
        }
        match self.conn.as_mut() {
            Some(c) => Ok(c.as_mut()),
            None => Err("the database does not answer".to_owned()),
        }
    }

    /// Attend la première réponse d'une base qui démarre après le serveur ; ensuite, une panne se dit aussitôt.
    fn wait_for_the_first_answer(&mut self) {
        while self.open().is_err() {
            {
                let mut h = self.health.lock().unwrap_or_else(|e| e.into_inner());
                if !h.expected {
                    return;
                }
                if h.born.elapsed() >= FIRST_ANSWER {
                    h.expected = false;
                    tracing::error!("{}", say("given_up", &[&self.address.name, &FIRST_ANSWER.as_secs()]));
                    return;
                }
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    fn run(&mut self, work: &Work) -> Result<Answer, String> {
        let (mut again, mut deadlocks) = (true, 0);
        loop {
            let conn = self.open()?;
            let result = match work {
                Work::Query(s) => conn.rows(s),
                Work::Execute(s) => conn.execute(s).map(|(changed, inserted)| Answer::Executed { changed, inserted }),
                Work::Transaction(steps) => transaction(conn, steps),
            };
            if matches!(work, Work::Query(s) | Work::Execute(s) if sql::first_word(&s.sql) == "CALL") && !conn.clean() {
                self.conn = None;
            }
            match result {
                Ok(answer) => return Ok(answer),
                Err(Failure::Said(e)) => return Err(e),
                Err(Failure::Again(e)) => {
                    deadlocks += 1;
                    if deadlocks > DEADLOCKS {
                        return Err(e);
                    }
                    std::thread::sleep(Duration::from_millis(5 << deadlocks));
                }
                // La base a redémarré, ou coupé une connexion qui dormait : une seconde chance, sur une connexion neuve.
                Err(Failure::Before(e)) => {
                    self.conn = None;
                    if !std::mem::take(&mut again) {
                        return Err(format!("the connection to the database was lost, nothing was kept: {}", e));
                    }
                }
                Err(Failure::Unknown(e)) => {
                    self.conn = None;
                    return Err(format!("the connection to the database was lost while writing: it may be kept or not, read it again ({})", e));
                }
            }
        }
    }
}

/// La panne, sans l'adresse : en anglais pour un script, dans la langue du serveur pour la console.
#[derive(Debug, PartialEq)]
pub enum Trouble {
    User,
    Name,
    Closed,
    Silent(u64),
    Encryption,
    /// Coupée, ou une réponse qui n'en est pas une.
    Lost,
    /// Elle démarre encore, ou rien ne mène à elle pour l'instant (un nom pas encore connu, un réseau pas encore là) ; ses propres mots.
    NotYet(String),
    Other(String),
}

impl Trouble {
    pub fn text(&self) -> String {
        match self {
            Trouble::User => say("trouble_user", &[]),
            Trouble::Name => say("trouble_name", &[]),
            Trouble::Closed => say("trouble_closed", &[]),
            Trouble::Silent(seconds) => say("trouble_silent", &[seconds]),
            Trouble::Encryption => say("trouble_encryption", &[]),
            Trouble::Lost => say("trouble_lost", &[]),
            Trouble::NotYet(e) | Trouble::Other(e) => e.clone(),
        }
    }
}

impl std::fmt::Display for Trouble {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Trouble::User => f.write_str("this user or this password is refused"),
            Trouble::Name => f.write_str("the database does not exist, or this user may not open it"),
            Trouble::Closed => f.write_str("nothing listens at its address"),
            Trouble::Silent(seconds) => write!(f, "no answer in {seconds} s"),
            Trouble::Encryption => f.write_str("the encrypted connection was refused"),
            Trouble::Lost => f.write_str("the connection was cut"),
            Trouble::NotYet(e) | Trouble::Other(e) => f.write_str(e),
        }
    }
}

fn transaction(conn: &mut dyn Driver, steps: &[Step]) -> Result<Answer, Failure> {
    conn.order("BEGIN", true)?;
    for (n, s) in steps.iter().enumerate() {
        let undone = match conn.execute(s) {
            Ok((changed, _)) if s.changes.is_none_or(|expected| expected == changed) => continue,
            Ok(_) => Ok(Answer::Undone(n + 1)),
            // Perdue avant COMMIT : la base défait tout.
            Err(Failure::Unknown(e) | Failure::Before(e)) => return Err(Failure::Before(e)),
            Err(Failure::Again(e)) => Err(Failure::Again(format!("step {}: {e}", n + 1))),
            Err(Failure::Said(e)) => Err(Failure::Said(format!("step {}: {e}", n + 1))),
        };
        conn.order("ROLLBACK", true)?;
        return undone;
    }
    conn.order("COMMIT", false)?;
    Ok(Answer::Done)
}

/// Un nombre à virgule exacte devient un nombre de Lua s'il y tient ; sinon il reste en texte.
pub fn decimal(text: Vec<u8>) -> Cell {
    let read = String::from_utf8_lossy(&text);
    let digits = read.bytes().filter(u8::is_ascii_digit).count();
    match read.parse::<f64>() {
        Ok(n) if digits <= 15 && n.fract() == 0.0 => Cell::Integer(n as i64),
        Ok(n) if digits <= 15 && n.is_finite() => Cell::Float(n),
        _ => Cell::Text(text),
    }
}

/// 0.1 rangé en simple précision se lit 0.1, pas 0.10000000149.
pub fn plain(n: f32) -> f64 {
    n.to_string().parse().unwrap_or(f64::from(n))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Personne n'écoute à son adresse : une demande attend au départ du serveur, plus ensuite, ni quand la base a déjà répondu une fois.
    #[test]
    fn a_base_that_starts_late_is_waited_for_once() {
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let asked = |since: u64, expected: bool| {
            let born = Instant::now().checked_sub(Duration::from_secs(since)).unwrap();
            let health = Health { up: None, problem: String::new(), again: Instant::now(), born, expected };
            let mut link = Link { address: Address::parse(&format!("mysql://macca:x@127.0.0.1:{port}/jeu")).unwrap(), health: Arc::new(Mutex::new(health)), conn: None, used: Instant::now() };
            let started = Instant::now();
            link.wait_for_the_first_answer();
            assert!(link.open().is_err());
            started.elapsed()
        };
        let left = asked(FIRST_ANSWER.as_secs() - 7, true);
        assert!(left >= Duration::from_secs(6), "{left:?}");
        assert!(asked(FIRST_ANSWER.as_secs() + 1, true) < left && asked(0, false) < left);
    }

    /// Après une coupure de courant, PostgreSQL écoute déjà pendant qu'il relit son journal, et le dit (57P03) : on l'attend. Un mot de passe refusé, non.
    #[test]
    fn a_base_that_says_it_is_starting_is_waited_for() {
        use std::io::{Read, Write};
        let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = door.local_addr().unwrap().port();
        let came = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let count = came.clone();
        std::thread::spawn(move || {
            for stream in door.incoming() {
                let mut stream = stream.unwrap();
                let _ = stream.read(&mut [0; 1024]);
                let (code, text) = if count.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 { ("57P03", "the database system is starting up") } else { ("28P01", "password authentication failed") };
                let fields = format!("SFATAL\0VFATAL\0C{code}\0M{text}\0\0");
                let mut said = vec![b'E'];
                said.extend(u32::try_from(fields.len() + 4).unwrap().to_be_bytes());
                said.extend(fields.as_bytes());
                let _ = stream.write_all(&said);
            }
        });
        let health = Health { up: None, problem: String::new(), again: Instant::now(), born: Instant::now(), expected: true };
        let mut link = Link { address: Address::parse(&format!("postgres://macca:x@127.0.0.1:{port}/jeu")).unwrap(), health: Arc::new(Mutex::new(health)), conn: None, used: Instant::now() };
        let first = link.open().err();
        assert!(first.as_ref().is_some_and(|e| e.contains("starting up (57P03)")) && link.health.lock().unwrap().expected, "{first:?}");
        link.wait_for_the_first_answer();
        let h = link.health.lock().unwrap();
        assert!(!h.expected && h.problem.contains("password") && came.load(std::sync::atomic::Ordering::SeqCst) == 2, "{}", h.problem);
    }

    #[test]
    fn an_address_is_read_and_never_shown() {
        let a = Address::parse("mariadb://macca:s%40cret@db.local:3307/jeu?ssl=unverified").unwrap();
        assert_eq!((a.name.as_str(), a.password(), a.encrypted, a.exposed()), ("db.local:3307/jeu", Some("s@cret"), true, false));
        assert!(Address::parse("mysql://macca:x@10.0.0.2/jeu").unwrap().exposed());
        assert!(!Address::parse("mysql://macca:x@127.0.0.1/jeu").unwrap().exposed() && !Address::parse("mysql://macca:x@localhost/jeu").unwrap().exposed());
        let a = Address::parse("postgresql://macca:s%40cret@db.local/jeu?ssl=true").unwrap();
        assert_eq!((a.name.as_str(), a.password(), a.encrypted, a.exposed()), ("db.local:5432/jeu", Some("s@cret"), true, false));
        for (bad, why) in [
            ("macca:x@host/jeu", "address_shape"),
            ("mysql://macca:x#y@host/jeu", "address_shape"),
            ("mysql://macca:x@host", "address_name"),
            ("postgres://macca:x@host", "address_name"),
            ("postgres://host:port/jeu", "address_shape"),
            ("oracle://macca:x@host/jeu", "address_shape"),
            ("postgresql://macca:x@host/jeu?sslmode=require", "address_option"),
            ("mysql://macca:x@host/jeu?y=1", "address_option"),
        ] {
            assert_eq!(Address::parse(bad).err(), Some(why), "{bad}");
            assert!(macca_locales::lookup(&format!("macca.server.database_{why}")).is_some(), "{why}");
        }
    }
}
