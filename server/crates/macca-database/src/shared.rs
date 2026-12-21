//! `Database` : la base de l'exploitant, MariaDB ou MySQL. Quelques connexions gardées ouvertes, chacune sur son fil, prennent les demandes dans
//! l'ordre. En panne, la console est prévenue une fois, chaque script reçoit son erreur aussitôt, et la connexion se refait seule.

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use macca_resources::database::{Answer, Cell, Step, Work};
use mysql::consts::{CapabilityFlags, ColumnType};
use mysql::prelude::Queryable;
use mysql::{Conn, Error, Opts, OptsBuilder, Params, SslOpts, Value};

use crate::{ANSWER_MAX, Desk, Job, LIMIT, count, say, sql};

const CONNECT: Duration = Duration::from_secs(5);
/// En panne : une nouvelle tentative au plus tous les…
const AGAIN: Duration = Duration::from_secs(2);
/// Une connexion qui dort depuis plus longtemps est vérifiée avant de servir.
const ASLEEP: Duration = Duration::from_secs(30);
/// Une transaction bloquée par une autre est défaite par la base : elle se refait, tant de fois au plus.
const DEADLOCKS: usize = 3;

/// L'adresse de la base, lue dans les secrets : jamais affichée.
#[derive(Clone)]
pub struct Address {
    opts: Opts,
    /// L'hôte et la base, pour la console ; ni le compte ni le mot de passe.
    pub name: String,
    pub encrypted: bool,
}

impl Address {
    /// `mysql://compte:mot de passe@hôte:3306/base`, ou `mariadb://…`. `?ssl=true` chiffre et vérifie le certificat ; `?ssl=unverified` chiffre
    /// seulement (un certificat fait par l'exploitant). L'erreur est la fin d'une clé de texte : jamais un morceau de l'adresse.
    pub fn parse(url: &str) -> Result<Address, &'static str> {
        let (scheme, rest) = url.trim().split_once("://").ok_or("address_shape")?;
        match scheme.to_ascii_lowercase().as_str() {
            "mysql" | "mariadb" => {}
            "postgres" | "postgresql" => return Err("address_postgres"),
            _ => return Err("address_shape"),
        }
        let (rest, options) = rest.split_once('?').unwrap_or((rest, ""));
        let mut ssl = None;
        for option in options.split('&').filter(|o| !o.is_empty()) {
            ssl = match option {
                "ssl=true" => Some(SslOpts::default()),
                "ssl=unverified" => Some(SslOpts::default().with_danger_accept_invalid_certs(true).with_danger_skip_domain_validation(true)),
                "ssl=false" => None,
                _ => return Err("address_option"),
            };
        }
        let opts = Opts::from_url(&format!("mysql://{rest}")).map_err(|_| "address_shape")?;
        let base = opts.get_db_name().filter(|n| !n.is_empty()).ok_or("address_name")?;
        let name = format!("{}:{}/{base}", opts.get_ip_or_hostname(), opts.get_tcp_port());
        let encrypted = ssl.is_some();
        let opts = OptsBuilder::from_opts(opts)
            .prefer_socket(false)
            .tcp_connect_timeout(Some(CONNECT))
            .read_timeout(Some(LIMIT))
            .write_timeout(Some(LIMIT))
            .ssl_opts(ssl)
            // Les lignes trouvées, même si leur valeur était déjà la bonne : comme SQLite.
            .additional_capabilities(CapabilityFlags::CLIENT_FOUND_ROWS);
        Ok(Address { opts: opts.into(), name, encrypted })
    }

    /// Le mot de passe seul, à masquer dans le journal.
    pub fn password(&self) -> Option<&str> {
        self.opts.get_pass()
    }

    /// Une base d'une autre machine, sans chiffrement.
    pub fn exposed(&self) -> bool {
        let host = self.opts.get_ip_or_hostname();
        let here = host.eq_ignore_ascii_case("localhost") || host.trim_matches(['[', ']']).parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback());
        !self.encrypted && !here
    }
}

/// Ce que les fils savent ensemble de la base.
struct Health {
    /// `None` : pas encore essayée.
    up: Option<bool>,
    /// La dernière panne, et quand réessayer.
    problem: String,
    again: Instant,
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
        let health = Arc::new(Mutex::new(Health { up: None, problem: String::new(), again: Instant::now() }));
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

    pub fn test(&self) -> Result<(String, Duration), Trouble> {
        let mut conn = Conn::new(self.address.opts.clone()).map_err(|e| Trouble::opening(&e, &self.address))?;
        let started = Instant::now();
        let version = version(&mut conn).map_err(|e| Trouble::from(&e))?;
        Ok((version, started.elapsed()))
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
enum Failure {
    /// La base a répondu non : la connexion reste bonne.
    Said(String),
    /// La connexion est perdue, et rien n'a pu être gardé : à refaire sans risque.
    Before(Error),
    /// La connexion est perdue au moment d'écrire : impossible de savoir.
    Unknown(Error),
    /// Défaite par la base, bloquée par une autre transaction.
    Deadlock(String),
}

struct Link {
    address: Address,
    health: Arc<Mutex<Health>>,
    conn: Option<Conn>,
    used: Instant,
}

impl Link {
    /// La connexion, ouverte ou refaite ; l'erreur aussitôt si la base vient de ne pas répondre.
    fn open(&mut self) -> Result<&mut Conn, String> {
        if self.used.elapsed() > ASLEEP && self.conn.as_mut().is_some_and(|c| c.ping().is_err()) {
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
            let opened = Conn::new(self.address.opts.clone()).and_then(|mut c| version(&mut c).map(|v| (c, v)));
            let mut h = self.health.lock().unwrap_or_else(|e| e.into_inner());
            match opened {
                Ok((conn, version)) => {
                    if h.up != Some(true) {
                        tracing::info!("{}", say("up", &[&self.address.name, &version, &started.elapsed().as_millis()]));
                    }
                    h.up = Some(true);
                    self.conn = Some(conn);
                }
                Err(e) => {
                    let trouble = Trouble::opening(&e, &self.address);
                    h.problem = format!("the database does not answer: {trouble}");
                    h.again = Instant::now() + AGAIN;
                    if h.up != Some(false) {
                        tracing::error!("{}", say("down", &[&self.address.name, &trouble.text()]));
                    }
                    h.up = Some(false);
                    return Err(h.problem.clone());
                }
            }
        }
        self.conn.as_mut().ok_or_else(|| "the database does not answer".to_owned())
    }

    fn run(&mut self, work: &Work) -> Result<Answer, String> {
        let (mut again, mut deadlocks) = (true, 0);
        loop {
            let conn = self.open()?;
            let result = match work {
                Work::Query(s) => rows(conn, s),
                Work::Execute(s) => execute(conn, s).map(|(changed, inserted)| Answer::Executed { changed, inserted }),
                Work::Transaction(steps) => transaction(conn, steps),
            };
            // Une procédure peut laisser des réglages ou une transaction derrière elle.
            if matches!(work, Work::Query(s) | Work::Execute(s) if sql::first_word(&s.sql) == "CALL") && conn.reset().is_err() {
                self.conn = None;
            }
            match result {
                Ok(answer) => return Ok(answer),
                Err(Failure::Said(e)) => return Err(e),
                Err(Failure::Deadlock(e)) => {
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
                        return Err(format!("the connection to the database was lost, nothing was kept: {}", Trouble::from(&e)));
                    }
                }
                Err(Failure::Unknown(e)) => {
                    self.conn = None;
                    return Err(format!("the connection to the database was lost while writing: it may be kept or not, read it again ({})", Trouble::from(&e)));
                }
            }
        }
    }
}

fn version(conn: &mut Conn) -> Result<String, Error> {
    Ok(conn.query_first::<String, _>("SELECT VERSION()")?.unwrap_or_default())
}

/// La panne, sans l'adresse : en anglais pour un script, dans la langue du serveur pour la console.
#[derive(Debug, PartialEq)]
pub enum Trouble {
    User,
    Name,
    Closed,
    Silent(u64),
    Encryption,
    Other(String),
}

impl From<&Error> for Trouble {
    fn from(e: &Error) -> Trouble {
        match e {
            Error::MySqlError(e) if e.code == 1045 => Trouble::User,
            Error::MySqlError(e) if matches!(e.code, 1044 | 1049) => Trouble::Name,
            Error::MySqlError(e) => Trouble::Other(format!("{} ({})", e.message, e.code)),
            Error::TlsError(_) => Trouble::Encryption,
            Error::DriverError(mysql::DriverError::CouldNotConnect(_)) => Trouble::Closed,
            Error::DriverError(mysql::DriverError::ConnectTimeout) => Trouble::Silent(CONNECT.as_secs()),
            Error::IoError(e) if matches!(e.kind(), std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock) => Trouble::Silent(LIMIT.as_secs()),
            Error::IoError(e) => Trouble::Other(e.to_string()),
            _ => Trouble::Other("the connection failed".to_owned()),
        }
    }
}

impl Trouble {
    /// Une connexion qui ne s'ouvre pas. Chiffrée, ce qui n'est ni une réponse de la base ni une panne du réseau vient du certificat.
    fn opening(e: &Error, address: &Address) -> Trouble {
        match Trouble::from(e) {
            Trouble::Other(_) if address.encrypted && !matches!(e, Error::MySqlError(_)) => Trouble::Encryption,
            t => t,
        }
    }

    pub fn text(&self) -> String {
        match self {
            Trouble::User => say("trouble_user", &[]),
            Trouble::Name => say("trouble_name", &[]),
            Trouble::Closed => say("trouble_closed", &[]),
            Trouble::Silent(seconds) => say("trouble_silent", &[seconds]),
            Trouble::Encryption => say("trouble_encryption", &[]),
            Trouble::Other(e) => e.clone(),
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
            Trouble::Other(e) => f.write_str(e),
        }
    }
}

/// `safe` : la refaire ne change rien, ou rien n'est encore gardé.
fn failure(e: Error, safe: bool) -> Failure {
    match e {
        Error::MySqlError(e) if e.code == 1213 => Failure::Deadlock(format!("{} ({})", e.message, e.code)),
        Error::MySqlError(e) => Failure::Said(format!("{} ({})", e.message, e.code)),
        e if safe => Failure::Before(e),
        e => Failure::Unknown(e),
    }
}

/// La requête préparée (gardée par la connexion pour la suivante) et ses valeurs.
fn prepare(conn: &mut Conn, s: &Step) -> Result<(mysql::Statement, Params), Failure> {
    let stmt = conn.prep(&s.sql).map_err(|e| failure(e, true))?;
    count(usize::from(stmt.num_params()), s.values.len()).map_err(Failure::Said)?;
    if s.values.is_empty() {
        return Ok((stmt, Params::Empty));
    }
    let values = s.values.iter().map(|v| match v {
        Cell::Null => Value::NULL,
        Cell::Boolean(b) => Value::Int(i64::from(*b)),
        Cell::Integer(n) => Value::Int(*n),
        Cell::Float(n) => Value::Double(*n),
        Cell::Text(t) => Value::Bytes(t.clone()),
    });
    Ok((stmt, Params::Positional(values.collect())))
}

fn rows(conn: &mut Conn, s: &Step) -> Result<Answer, Failure> {
    let safe = sql::reads(&s.sql);
    let (stmt, params) = prepare(conn, s)?;
    let mut result = conn.exec_iter(&stmt, params).map_err(|e| failure(e, safe))?;
    let Some(set) = result.iter() else { return Ok(Answer::Rows { columns: Vec::new(), rows: Vec::new() }) };
    let kinds: Vec<(ColumnType, u32)> = set.columns().as_ref().iter().map(|c| (c.column_type(), c.column_length())).collect();
    let columns = set.columns().as_ref().iter().map(|c| c.name_str().into_owned()).collect();
    let (mut rows, mut size) = (Vec::new(), 0);
    for row in set {
        let row = row.map_err(|e| failure(e, safe))?;
        let cells: Vec<Cell> = row.unwrap_raw().into_iter().zip(&kinds).map(|(v, kind)| cell(v.unwrap_or(Value::NULL), *kind)).collect();
        size += cells.iter().map(|c| 16 + if let Cell::Text(t) = c { t.len() } else { 0 }).sum::<usize>();
        if size > ANSWER_MAX {
            return Err(Failure::Said(format!("the answer is over {} MB: ask for fewer rows (LIMIT)", ANSWER_MAX >> 20)));
        }
        rows.push(cells);
    }
    Ok(Answer::Rows { columns, rows })
}

/// Un BOOLEAN de MariaDB est un TINYINT(1) : 0 et 1 deviennent false et true (0 est vrai en Lua). Un DECIMAL devient un nombre s'il y tient.
fn cell(v: Value, (kind, length): (ColumnType, u32)) -> Cell {
    match v {
        Value::NULL => Cell::Null,
        Value::Int(n @ 0..=1) if kind == ColumnType::MYSQL_TYPE_TINY && length == 1 => Cell::Boolean(n == 1),
        Value::Int(n) => Cell::Integer(n),
        Value::UInt(n) => i64::try_from(n).map_or_else(|_| Cell::Text(n.to_string().into_bytes()), Cell::Integer),
        Value::Float(n) => Cell::Float(n.to_string().parse().unwrap_or(f64::from(n))),
        Value::Double(n) => Cell::Float(n),
        Value::Bytes(b) if kind == ColumnType::MYSQL_TYPE_BIT && b.len() <= 7 => {
            let n = b.iter().fold(0, |n, b| (n << 8) | i64::from(*b));
            if length == 1 { Cell::Boolean(n == 1) } else { Cell::Integer(n) }
        }
        Value::Bytes(b) if matches!(kind, ColumnType::MYSQL_TYPE_NEWDECIMAL | ColumnType::MYSQL_TYPE_DECIMAL) => {
            let text = String::from_utf8_lossy(&b);
            let digits = text.bytes().filter(u8::is_ascii_digit).count();
            match text.parse::<f64>() {
                Ok(n) if digits <= 15 && n.fract() == 0.0 => Cell::Integer(n as i64),
                Ok(n) if digits <= 15 => Cell::Float(n),
                _ => Cell::Text(b),
            }
        }
        Value::Bytes(b) => Cell::Text(b),
        Value::Date(y, m, d, 0, 0, 0, 0) if kind == ColumnType::MYSQL_TYPE_DATE => Cell::Text(format!("{y:04}-{m:02}-{d:02}").into_bytes()),
        Value::Date(y, m, d, h, i, s, 0) => Cell::Text(format!("{y:04}-{m:02}-{d:02} {h:02}:{i:02}:{s:02}").into_bytes()),
        Value::Date(y, m, d, h, i, s, u) => Cell::Text(format!("{y:04}-{m:02}-{d:02} {h:02}:{i:02}:{s:02}.{u:06}").into_bytes()),
        Value::Time(negative, d, h, i, s, _) => {
            Cell::Text(format!("{}{:02}:{i:02}:{s:02}", if negative { "-" } else { "" }, d * 24 + u32::from(h)).into_bytes())
        }
    }
}

fn execute(conn: &mut Conn, s: &Step) -> Result<(u64, Option<i64>), Failure> {
    let safe = sql::reads(&s.sql);
    let (stmt, params) = prepare(conn, s)?;
    let result = conn.exec_iter(&stmt, params).map_err(|e| failure(e, safe))?;
    let (changed, inserted) = (result.affected_rows(), result.last_insert_id());
    drop(result);
    Ok((changed, inserted.filter(|n| *n != 0).and_then(|n| i64::try_from(n).ok())))
}

fn transaction(conn: &mut Conn, steps: &[Step]) -> Result<Answer, Failure> {
    conn.query_drop("START TRANSACTION").map_err(|e| failure(e, true))?;
    for (n, s) in steps.iter().enumerate() {
        match execute(conn, s) {
            Ok((changed, _)) if s.changes.is_none_or(|expected| expected == changed) => {}
            Ok(_) => {
                conn.query_drop("ROLLBACK").map_err(|e| failure(e, true))?;
                return Ok(Answer::Undone(n + 1));
            }
            // Perdue avant COMMIT : la base défait tout.
            Err(Failure::Unknown(e) | Failure::Before(e)) => return Err(Failure::Before(e)),
            Err(Failure::Deadlock(e)) => {
                conn.query_drop("ROLLBACK").map_err(|e| failure(e, true))?;
                return Err(Failure::Deadlock(format!("step {}: {e}", n + 1)));
            }
            Err(Failure::Said(e)) => {
                conn.query_drop("ROLLBACK").map_err(|e| failure(e, true))?;
                return Err(Failure::Said(format!("step {}: {e}", n + 1)));
            }
        }
    }
    conn.query_drop("COMMIT").map_err(|e| failure(e, false))?;
    Ok(Answer::Done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_read_and_never_shown() {
        let a = Address::parse("mariadb://macca:s%40cret@db.local:3307/jeu?ssl=unverified").unwrap();
        assert_eq!((a.name.as_str(), a.password(), a.encrypted, a.exposed()), ("db.local:3307/jeu", Some("s@cret"), true, false));
        assert!(Address::parse("mysql://macca:x@10.0.0.2/jeu").unwrap().exposed());
        assert!(!Address::parse("mysql://macca:x@127.0.0.1/jeu").unwrap().exposed() && !Address::parse("mysql://macca:x@localhost/jeu").unwrap().exposed());
        for (bad, why) in [
            ("macca:x@host/jeu", "address_shape"),
            ("mysql://macca:x#y@host/jeu", "address_shape"),
            ("mysql://macca:x@host", "address_name"),
            ("postgres://macca:x@host/jeu", "address_postgres"),
            ("mysql://macca:x@host/jeu?y=1", "address_option"),
        ] {
            assert_eq!(Address::parse(bad).err(), Some(why), "{bad}");
            assert!(macca_locales::lookup(&format!("macca.server.database_{why}")).is_some(), "{why}");
        }
    }

    #[test]
    fn a_value_of_the_database_becomes_a_value_of_lua() {
        use ColumnType::*;
        let text = |t: &str| Cell::Text(t.as_bytes().to_vec());
        for (v, kind, seen) in [
            (Value::Int(0), (MYSQL_TYPE_TINY, 1), Cell::Boolean(false)),
            (Value::Int(3), (MYSQL_TYPE_TINY, 1), Cell::Integer(3)),
            (Value::Int(1), (MYSQL_TYPE_TINY, 4), Cell::Integer(1)),
            (Value::Float(0.1), (MYSQL_TYPE_FLOAT, 12), Cell::Float(0.1)),
            (Value::Bytes(b"1500".to_vec()), (MYSQL_TYPE_NEWDECIMAL, 32), Cell::Integer(1500)),
            (Value::Bytes(b"12.50".to_vec()), (MYSQL_TYPE_NEWDECIMAL, 12), Cell::Float(12.5)),
            (Value::Bytes(b"12345678901234567.89".to_vec()), (MYSQL_TYPE_NEWDECIMAL, 32), text("12345678901234567.89")),
            (Value::Bytes(vec![1]), (MYSQL_TYPE_BIT, 1), Cell::Boolean(true)),
            (Value::UInt(u64::MAX), (MYSQL_TYPE_LONGLONG, 20), text("18446744073709551615")),
            (Value::Date(2026, 12, 21, 0, 0, 0, 0), (MYSQL_TYPE_DATETIME, 19), text("2026-12-21 00:00:00")),
            (Value::Date(2026, 12, 21, 0, 0, 0, 0), (MYSQL_TYPE_DATE, 10), text("2026-12-21")),
            (Value::Time(true, 1, 2, 3, 4, 0), (MYSQL_TYPE_TIME, 10), text("-26:03:04")),
        ] {
            assert_eq!(cell(v, kind), seen);
        }
    }
}
