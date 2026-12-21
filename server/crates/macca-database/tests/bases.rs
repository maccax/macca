//! Les mêmes essais sur les deux bases. MariaDB ou MySQL : seulement si `MACCA_TEST_DATABASE` donne une adresse, vers une base d'essai vide.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::time::{Duration, Instant};

use macca_database::{Address, Databases, Settings};
use macca_resources::database::{Answer, Base, Cell, Database, Demand, Step, Work};

type Said = Result<Answer, String>;

struct Bench {
    bases: Databases,
    _folder: tempfile::TempDir,
}

fn url() -> Option<String> {
    std::env::var("MACCA_TEST_DATABASE").ok()
}

fn open(address: Option<&str>) -> Bench {
    let folder = tempfile::tempdir().unwrap();
    let settings = Settings { folder: folder.path().join("sqlite"), address: address.map(|a| Address::parse(a).unwrap()), connections: 4 };
    Bench { bases: Databases::new(settings, Arc::new(|| {})).unwrap(), _folder: folder }
}

/// Les bases à essayer : SQLite toujours, l'autre si elle est là.
fn both() -> Vec<(Bench, Base)> {
    let mut all = vec![(open(None), Base::Own)];
    match url() {
        Some(u) => all.push((open(Some(&u)), Base::Shared)),
        None => eprintln!("MACCA_TEST_DATABASE absent : SQLite seulement"),
    }
    all
}

fn step(sql: &str, values: &[Cell]) -> Step {
    Step { sql: sql.to_owned(), values: values.to_vec(), changes: None }
}

fn text(t: &str) -> Cell {
    Cell::Text(t.as_bytes().to_vec())
}

impl Bench {
    fn all(&self, base: Base, works: Vec<Work>) -> Vec<Said> {
        let n = works.len();
        for (id, work) in works.into_iter().enumerate() {
            self.bases.send(id as u64, Demand { base, resource: "essai".to_owned(), work, parting: false }).unwrap();
        }
        let (mut got, start) = (Vec::new(), Instant::now());
        while got.len() < n {
            got.extend(self.bases.answers());
            assert!(start.elapsed() < Duration::from_secs(30), "{} réponses sur {n}", got.len());
            std::thread::sleep(Duration::from_micros(200));
        }
        got.sort_by_key(|(id, _)| *id);
        got.into_iter().map(|(_, a)| a).collect()
    }

    fn one(&self, base: Base, work: Work) -> Said {
        self.all(base, vec![work]).remove(0)
    }

    fn run(&self, base: Base, sql: &str, values: &[Cell]) -> (u64, Option<i64>) {
        match self.one(base, Work::Execute(step(sql, values))) {
            Ok(Answer::Executed { changed, inserted }) => (changed, inserted),
            other => panic!("{sql} : {other:?}"),
        }
    }

    fn rows(&self, base: Base, sql: &str, values: &[Cell]) -> Vec<Vec<Cell>> {
        match self.one(base, Work::Query(step(sql, values))) {
            Ok(Answer::Rows { rows, .. }) => rows,
            other => panic!("{sql} : {other:?}"),
        }
    }

    fn fails(&self, base: Base, sql: &str, values: &[Cell]) -> String {
        match self.bases.send(0, Demand { base, resource: "essai".to_owned(), work: Work::Query(step(sql, values)), parting: false }) {
            Err(e) => e,
            Ok(()) => loop {
                if let Some((_, a)) = self.bases.answers().pop() {
                    break a.expect_err(sql);
                }
                std::thread::sleep(Duration::from_millis(1));
            },
        }
    }
}

#[test]
fn the_same_values_come_back_from_both() {
    for (b, base) in both() {
        b.run(base, "DROP TABLE IF EXISTS valeurs", &[]);
        let key = if base == Base::Own { "INTEGER PRIMARY KEY AUTOINCREMENT" } else { "BIGINT PRIMARY KEY AUTO_INCREMENT" };
        b.run(base, &format!("CREATE TABLE valeurs (id {key}, nom VARCHAR(40), argent BIGINT, x DOUBLE, vip BOOLEAN, brut BLOB)"), &[]);
        let sent = [text("Zoé 🚗 'x'; DROP TABLE valeurs"), Cell::Integer(-5_000_000_000), Cell::Float(1.25), Cell::Boolean(false), Cell::Text(vec![0, 255, 7])];
        assert_eq!(b.run(base, "INSERT INTO valeurs (nom, argent, x, vip, brut) VALUES (?, ?, ?, ?, ?)", &sent), (1, Some(1)));
        assert_eq!(b.run(base, "INSERT INTO valeurs (nom, vip) VALUES (?, ?)", &[Cell::Null, Cell::Boolean(true)]), (1, Some(2)));
        let rows = b.rows(base, "SELECT nom, argent, x, vip, brut FROM valeurs ORDER BY id", &[]);
        assert_eq!(rows, [sent.to_vec(), vec![Cell::Null, Cell::Null, Cell::Null, Cell::Boolean(true), Cell::Null]], "{base:?}");
        assert_eq!(b.rows(base, "SELECT SUM(argent) FROM valeurs", &[]), [[Cell::Integer(-5_000_000_000)]], "{base:?}");
        // La même valeur écrite une seconde fois : la ligne est trouvée, elle compte.
        assert_eq!(b.run(base, "UPDATE valeurs SET vip = ? WHERE id = 2", &[Cell::Boolean(true)]), (1, None), "{base:?}");
        assert_eq!(b.run(base, "UPDATE valeurs SET vip = 0 WHERE id = 99", &[]), (0, None));
        assert!(b.fails(base, "SELECT * FROM valeurs WHERE id = ?", &[]).contains("1 '?' and 0 value(s)"));
        assert!(b.fails(base, "SELECT * FROM absente", &[]).contains("absente"));
        assert!(b.fails(base, "SELECT 1; SELECT 2", &[]).len() > 5, "une seule requête à la fois");
        b.run(base, "DROP TABLE valeurs", &[]);
    }
}

/// Cent achats à la fois, de l'argent pour quarante : quarante voitures, pas une de plus, et plus un dollar.
#[test]
fn money_and_car_go_together_or_not_at_all() {
    for (b, base) in both() {
        for t in ["joueurs", "voitures"] {
            b.run(base, &format!("DROP TABLE IF EXISTS {t}"), &[]);
        }
        let engine = if base == Base::Own { "" } else { " ENGINE=InnoDB" };
        b.run(base, &format!("CREATE TABLE joueurs (id INT PRIMARY KEY, argent INT NOT NULL){engine}"), &[]);
        b.run(base, &format!("CREATE TABLE voitures (joueur INT NOT NULL, modele VARCHAR(20) NOT NULL){engine}"), &[]);
        b.run(base, "INSERT INTO joueurs VALUES (1, 200000)", &[]);
        let price = Cell::Integer(5000);
        let buy = || {
            let pay = Step { changes: Some(1), ..step("UPDATE joueurs SET argent = argent - ? WHERE id = 1 AND argent >= ?", &[price.clone(), price.clone()]) };
            Work::Transaction(vec![pay, step("INSERT INTO voitures VALUES (1, ?)", &[text("akane")])])
        };
        let said = b.all(base, (0..100).map(|_| buy()).collect());
        let count = |a: Answer| said.iter().filter(|s| **s == Ok(a.clone())).count();
        assert_eq!((count(Answer::Done), count(Answer::Undone(1))), (40, 60), "{base:?}");
        assert_eq!(b.rows(base, "SELECT argent, (SELECT COUNT(*) FROM voitures) FROM joueurs", &[]), [[Cell::Integer(0), Cell::Integer(40)]]);
        // Une étape qui échoue : la première est défaite.
        let broken = Work::Transaction(vec![step("UPDATE joueurs SET argent = 1", &[]), step("INSERT INTO voitures VALUES (1, NULL)", &[])]);
        assert!(b.one(base, broken).unwrap_err().starts_with("step 2: "));
        assert_eq!(b.rows(base, "SELECT argent FROM joueurs", &[]), [[Cell::Integer(0)]]);
        for t in ["joueurs", "voitures"] {
            b.run(base, &format!("DROP TABLE {t}"), &[]);
        }
    }
}

#[test]
fn a_resource_never_leaves_its_file() {
    let b = open(None);
    let out = b._folder.path().join("sortie.db");
    let out = out.to_string_lossy().replace('\\', "/");
    for sql in [
        format!("ATTACH DATABASE '{out}' AS x"),
        format!("VACUUM INTO '{out}'"),
        "PRAGMA journal_mode = OFF".to_owned(),
        "PRAGMA writable_schema = 1".to_owned(),
        "SELECT load_extension('x')".to_owned(),
        "BEGIN".to_owned(),
    ] {
        assert!(!b.fails(Base::Own, &sql, &[]).is_empty(), "{sql}");
    }
    assert!(!std::path::Path::new(&out).exists());
    b.run(Base::Own, "CREATE TABLE secret (a INT)", &[]);
    assert_eq!(b.rows(Base::Own, "PRAGMA table_info(secret)", &[]).len(), 1);
    b.bases.send(9, Demand { base: Base::Own, resource: "autre".to_owned(), work: Work::Query(step("SELECT * FROM secret", &[])), parting: false }).unwrap();
    while b.bases.waiting() > 0 {
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(b.bases.answers()[0].1.as_ref().unwrap_err().contains("secret"), "le fichier d'une autre ressource");
    assert!(b.fails(Base::Shared, "SELECT 1", &[]).contains("no database is set"));
}

/// Le serveur s'arrête : ce qui est déjà demandé s'écrit d'abord, et se relit au démarrage suivant.
#[test]
fn what_is_asked_is_kept_when_the_server_stops() {
    let folder = tempfile::tempdir().unwrap();
    let settings = || Settings { folder: folder.path().to_path_buf(), address: None, connections: 1 };
    let demand = |work| Demand { base: Base::Own, resource: "essai".to_owned(), work, parting: false };
    let first = Databases::new(settings(), Arc::new(|| {})).unwrap();
    first.send(0, demand(Work::Execute(step("CREATE TABLE t (a INT)", &[])))).unwrap();
    for n in 1..=200 {
        first.send(n, demand(Work::Execute(step("INSERT INTO t VALUES (?)", &[Cell::Integer(n as i64)])))).unwrap();
    }
    assert_eq!(first.close(Duration::from_secs(20)), 0);
    assert!(first.send(999, demand(Work::Query(step("SELECT 1", &[])))).unwrap_err().contains("stopping"));
    let second = Bench { bases: Databases::new(settings(), Arc::new(|| {})).unwrap(), _folder: folder };
    assert_eq!(second.rows(Base::Own, "SELECT COUNT(*) FROM t", &[]), [[Cell::Integer(200)]]);
}

/// Un câble entre nous et la base, que l'essai coupe et remet.
fn relay(to: String, on: Arc<AtomicBool>) -> u16 {
    let door = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = door.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for came in door.incoming() {
            let (Ok(came), true) = (came, on.load(SeqCst)) else { continue };
            let Ok(base) = TcpStream::connect(&to) else { continue };
            for (mut from, mut into) in [(came.try_clone().unwrap(), base.try_clone().unwrap()), (base, came)] {
                let on = on.clone();
                std::thread::spawn(move || {
                    let _ = from.set_read_timeout(Some(Duration::from_millis(20)));
                    let mut bytes = [0; 16384];
                    while on.load(SeqCst) {
                        match from.read(&mut bytes) {
                            Ok(0) => break,
                            Ok(n) => {
                                if into.write_all(&bytes[..n]).is_err() {
                                    break;
                                }
                            }
                            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
                            Err(_) => break,
                        }
                    }
                    let _ = from.shutdown(std::net::Shutdown::Both);
                    let _ = into.shutdown(std::net::Shutdown::Both);
                });
            }
        }
    });
    port
}

#[test]
fn a_database_that_falls_says_so_and_comes_back_alone() {
    let Some(url) = url() else { return eprintln!("MACCA_TEST_DATABASE absent") };
    let (before, rest) = url.rsplit_once('@').unwrap();
    let (host, name) = rest.split_once('/').unwrap();
    let on = Arc::new(AtomicBool::new(true));
    let b = open(Some(&format!("{before}@127.0.0.1:{}/{name}", relay(host.to_owned(), on.clone()))));
    assert_eq!(b.rows(Base::Shared, "SELECT 1 + 1", &[]), [[Cell::Integer(2)]]);
    on.store(false, SeqCst);
    std::thread::sleep(Duration::from_millis(100));
    let start = Instant::now();
    for _ in 0..50 {
        assert!(b.fails(Base::Shared, "SELECT 1", &[]).contains("database"), "la panne se dit au script");
    }
    assert!(start.elapsed() < Duration::from_secs(12), "cinquante demandes en panne n'attendent pas : {:?}", start.elapsed());
    assert!(b.bases.test().unwrap().is_err());
    on.store(true, SeqCst);
    let start = Instant::now();
    while b.one(Base::Shared, Work::Query(step("SELECT 1", &[]))).is_err() {
        assert!(start.elapsed() < Duration::from_secs(10), "elle est revenue, pas nous");
        std::thread::sleep(Duration::from_millis(100));
    }
    // Une connexion coupée par la base elle-même : la lecture suivante passe sans que le script le voie.
    let mine = b.all(Base::Shared, vec![Work::Query(step("SELECT CONNECTION_ID(), SLEEP(0.05)", &[])); 4]);
    let killer = open(Some(&url));
    for said in mine {
        let Ok(Answer::Rows { rows, .. }) = said else { panic!("{said:?}") };
        let Cell::Integer(id) = rows[0][0] else { panic!("{rows:?}") };
        let _ = killer.one(Base::Shared, Work::Execute(step(&format!("KILL {id}"), &[])));
    }
    for _ in 0..12 {
        assert_eq!(b.rows(Base::Shared, "SELECT 1 + 1", &[]), [[Cell::Integer(2)]]);
    }
}

#[test]
fn a_wrong_password_is_said_without_showing_it() {
    let Some(url) = url() else { return eprintln!("MACCA_TEST_DATABASE absent") };
    let rest = url.rsplit_once('@').unwrap().1;
    let b = open(Some(&format!("mysql://macca:perdu123@{rest}")));
    let e = b.bases.test().unwrap().unwrap_err().to_string();
    assert!(e.contains("password is refused") && !e.contains("perdu123"), "{e}");
    // La MariaDB d'essai chiffre avec un certificat fait par elle-même.
    let with = |end: &str| open(Some(&format!("{url}{end}"))).bases.test().unwrap();
    assert!(with("?ssl=unverified").is_ok());
    assert_eq!(with("?ssl=true").unwrap_err(), macca_database::Trouble::Encryption);
}

/// Une ressource relancée aussitôt ne relit jamais ce que ses dernières écritures n'ont pas encore changé, même sur une autre connexion.
#[test]
fn a_restarted_resource_reads_after_its_last_writes() {
    for (b, base) in both() {
        b.run(base, "DROP TABLE IF EXISTS relance", &[]);
        b.run(base, "CREATE TABLE relance (id INT PRIMARY KEY, argent INT)", &[]);
        b.run(base, "INSERT INTO relance VALUES (1, 0)", &[]);
        for n in 1..=20 {
            let write = Work::Transaction(vec![
                step("UPDATE relance SET argent = -1 WHERE id = 1", &[]),
                step(if base == Base::Own { "SELECT 1" } else { "SELECT SLEEP(0.02)" }, &[]),
                step("UPDATE relance SET argent = ? WHERE id = 1", &[Cell::Integer(n)]),
            ]);
            b.bases.send(0, Demand { base, resource: "essai".to_owned(), work: write, parting: true }).unwrap();
            assert_eq!(b.rows(base, "SELECT argent FROM relance", &[]), [[Cell::Integer(n)]], "{base:?}");
        }
        b.run(base, "DROP TABLE relance", &[]);
    }
}
