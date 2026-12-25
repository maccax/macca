//! Le carnet des joueurs (`data\players.db`) : qui est venu, quand, combien de temps, et ce que l'équipe a décidé. Le surveillant le tient : il se lit encore serveur arrêté. Un fil à lui y écrit et y cherche, personne n'attend
//! le disque. Rien d'autre d'un joueur n'y entre, surtout pas son adresse ; un an sans revenir, et il s'efface avec son histoire, sauf si un bannissement le tient encore dehors. `console_playerHistory 0` : pas de carnet du tout.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, Row, params};
use serde_json::{Value, json};

use super::room::now;
use crate::journal::Journal;
use crate::texts;

/// Ce qu'une page reçoit d'une recherche : les plus récents ; elle dit combien il y en a en tout.
pub const SHOWN: usize = 200;
/// Ce qu'on raconte d'un seul joueur.
const PAST: usize = 100;
const DAY: u64 = 86_400_000;
const YEAR: u64 = 365 * DAY;
/// Une recherche qui n'a rien rendu : le disque ne répond plus.
const PATIENCE: Duration = Duration::from_secs(5);
/// Ce qui attend un disque qui refuse d'écrire ; au-delà, le plus ancien se perd.
const OWED: usize = 20_000;
/// Le format du fichier. Un plus récent n'est pas à nous : on n'y touche pas.
const VERSION: i64 = 1;

const TABLES: &str = "
    CREATE TABLE IF NOT EXISTS players (who TEXT PRIMARY KEY, name TEXT NOT NULL, first INTEGER NOT NULL, last INTEGER NOT NULL, played INTEGER NOT NULL) WITHOUT ROWID;
    CREATE INDEX IF NOT EXISTS players_last ON players (last);
    CREATE TABLE IF NOT EXISTS past (who TEXT NOT NULL, at INTEGER NOT NULL, what TEXT NOT NULL, by TEXT NOT NULL, reason TEXT NOT NULL, until INTEGER);
    CREATE INDEX IF NOT EXISTS past_who ON past (who, at);";

/// Ce qui s'y écrit. Les heures en millisecondes depuis 1970, les durées en millisecondes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Joined { who: String, name: String, at: u64 },
    /// Il a joué ce temps de plus, jusqu'à cette heure.
    Played { who: String, at: u64, time: u64 },
    Decided { who: String, at: u64, what: String, by: String, reason: String, until: Option<u64> },
}

/// Un joueur, tel que le carnet le connaît.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Known {
    pub who: String,
    pub name: String,
    pub first: u64,
    pub last: u64,
    pub played: u64,
}

impl Known {
    /// Pour la page : `since`, la dernière fois qu'il était là.
    pub fn shown(&self) -> Value {
        json!({ "who": self.who, "name": self.name, "since": self.last, "first": self.first, "played": self.played })
    }
}

type Told = Box<dyn FnOnce(&[Known]) + Send>;
type Look = Box<dyn FnOnce(&Connection) -> rusqlite::Result<()> + Send>;

enum Job {
    Write(Vec<Entry>, Told),
    Look(Look),
}

#[derive(Clone)]
pub struct Book(Sender<Job>);

impl Book {
    /// Le fichier s'ouvre à la première demande, sur son fil. Ce qui l'empêche s'écrit au journal, une fois.
    pub fn open(path: PathBuf, journal: Journal) -> Book {
        let (to, jobs) = channel::<Job>();
        let work = move || {
            let (mut file, mut said, mut cleaned) = (None, String::new(), 0);
            // Refusé une fois (le disque plein, le fichier tenu par un autre programme), un lot repart devant le suivant.
            let mut owed: Vec<Entry> = Vec::new();
            let mut say = |why: String| {
                if said != why {
                    journal.note(&why);
                    said = why;
                }
            };
            for job in jobs {
                if file.is_none() {
                    match open(&path) {
                        Ok((c, aside)) => {
                            if let Some(aside) = aside {
                                say(texts::tf("players_unreadable", &[&path.display(), &aside.display()]));
                            }
                            file = Some(c);
                        }
                        Err(e) => say(texts::tf("players_closed", &[&path.display(), &e])),
                    }
                }
                let Some(c) = &mut file else {
                    if let Job::Write(entries, _) = job {
                        owed.extend(entries);
                        owed.drain(..owed.len().saturating_sub(OWED));
                    }
                    continue;
                };
                if now().saturating_sub(cleaned) > DAY && forget(c, now()).is_ok() {
                    cleaned = now();
                }
                let done = match job {
                    Job::Look(look) => look(c),
                    Job::Write(entries, told) => {
                        owed.extend(entries);
                        write(c, &owed).map(|arrivals| {
                            owed.clear();
                            told(&arrivals);
                        })
                    }
                };
                owed.drain(..owed.len().saturating_sub(OWED));
                if let Err(e) = done {
                    say(texts::tf("players_closed", &[&path.display(), &e]));
                }
            }
        };
        let _ = std::thread::Builder::new().name("console-book".into()).spawn(work);
        Book(to)
    }

    /// Écrit tout, ou rien. `told` reçoit ce qu'il sait de ceux qui viennent d'arriver.
    pub fn write(&self, entries: Vec<Entry>, told: impl FnOnce(&[Known]) + Send + 'static) {
        if entries.is_empty() {
            return;
        }
        let _ = self.0.send(Job::Write(entries, Box::new(told)));
    }

    /// `None` : il ne répond pas.
    fn ask<T: Send + 'static>(&self, look: impl FnOnce(&Connection) -> rusqlite::Result<T> + Send + 'static) -> Option<T> {
        let (answer, said) = channel();
        self.0
            .send(Job::Look(Box::new(move |c| {
                let _ = answer.send(look(c)?);
                Ok(())
            })))
            .ok()?;
        said.recv_timeout(PATIENCE).ok()
    }

    /// Ceux qui ne sont plus là, du plus récent au plus ancien, et combien : ceux dont le nom contient ces mots, ou dont l'identifiant commence ainsi.
    pub fn gone(&self, words: String, here: HashSet<String>) -> Option<(usize, Vec<Known>)> {
        self.ask(move |c| gone(c, &words, &here))
    }

    /// Ce qu'il sait de chacun de ceux-là.
    pub fn these(&self, all: Vec<String>) -> Option<Vec<Option<Known>>> {
        self.ask(move |c| all.iter().map(|who| known(c, who)).collect())
    }

    /// Ce qui est arrivé à un joueur, du plus récent au plus ancien.
    pub fn past(&self, who: String) -> Option<Vec<Value>> {
        self.ask(move |c| past(c, &who))
    }

    /// Le programme finit : ce qui restait dû s'écrit, et tout rentre dans le fichier. Rien de ce qu'on sait d'un joueur ne reste à côté, dans `players.db-wal`.
    pub fn settle(&self) {
        let _ = self.0.send(Job::Write(Vec::new(), Box::new(|_| {})));
        self.ask(|c| c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(())));
    }
}

/// `words` : en minuscules.
pub fn matches(name: &str, who: &str, words: &str) -> bool {
    words.is_empty() || name.to_lowercase().contains(words) || who.starts_with(words) || who.split_once(':').is_some_and(|(_, id)| id.starts_with(words))
}

/// Ouvre le carnet. Illisible, il est mis de côté, jamais effacé, et un neuf commence.
fn open(path: &Path) -> Result<(Connection, Option<PathBuf>), String> {
    let ready = || -> rusqlite::Result<Connection> {
        let c = Connection::open(path)?;
        c.busy_timeout(Duration::from_secs(1))?;
        // Avant tout réglage : le fichier d'une version plus récente reste exactement comme elle l'a laissé.
        if version(&c)? > VERSION {
            return Ok(c);
        }
        c.pragma_update(None, "journal_mode", "WAL")?;
        // Une coupure de courant peut perdre les dernières secondes, jamais le fichier.
        c.pragma_update(None, "synchronous", "NORMAL")?;
        let sound: String = c.query_row("PRAGMA quick_check(1)", [], |row| row.get(0))?;
        if sound != "ok" {
            return Err(rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CORRUPT), Some(sound)));
        }
        Ok(c)
    };
    let (c, aside) = match ready() {
        Ok(c) => (c, None),
        Err(e) if matches!(e.sqlite_error_code(), Some(rusqlite::ErrorCode::NotADatabase | rusqlite::ErrorCode::DatabaseCorrupt)) => {
            let aside = path.with_extension(format!("db.unreadable-{}", now() / 1_000));
            std::fs::rename(path, &aside).map_err(|r| format!("{e} ; {r}"))?;
            (ready().map_err(|e| e.to_string())?, Some(aside))
        }
        Err(e) => return Err(e.to_string()),
    };
    if version(&c).map_err(|e| e.to_string())? > VERSION {
        return Err(texts::t("players_newer"));
    }
    c.execute_batch(TABLES).and_then(|()| c.pragma_update(None, "user_version", VERSION)).map_err(|e| e.to_string())?;
    Ok((c, aside))
}

fn version(c: &Connection) -> rusqlite::Result<i64> {
    c.query_row("PRAGMA user_version", [], |row| row.get(0))
}

/// SQLite ne connaît que des entiers signés.
fn signed(n: u64) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

fn read(row: &Row<'_>) -> rusqlite::Result<Known> {
    let time = |i: usize| row.get::<_, i64>(i).map(|n| n.max(0) as u64);
    Ok(Known { who: row.get(0)?, name: row.get(1)?, first: time(2)?, last: time(3)?, played: time(4)? })
}

fn known(c: &Connection, who: &str) -> rusqlite::Result<Option<Known>> {
    c.prepare_cached("SELECT who, name, first, last, played FROM players WHERE who = ?1")?.query_row([who], read).optional()
}

fn write(c: &mut Connection, entries: &[Entry]) -> rusqlite::Result<Vec<Known>> {
    let all = c.transaction()?;
    let mut arrivals = Vec::new();
    for e in entries {
        match e {
            Entry::Joined { who, name, at } => {
                all.prepare_cached("INSERT INTO players VALUES (?1, ?2, ?3, ?3, 0) ON CONFLICT (who) DO UPDATE SET name = ?2, last = ?3")?.execute(params![who, name, signed(*at)])?;
                arrivals.extend(known(&all, who)?);
            }
            Entry::Played { who, at, time } => {
                all.prepare_cached("UPDATE players SET last = ?2, played = played + ?3 WHERE who = ?1")?.execute(params![who, signed(*at), signed(*time)])?;
            }
            Entry::Decided { who, at, what, by, reason, until } => {
                all.prepare_cached("INSERT INTO past VALUES (?1, ?2, ?3, ?4, ?5, ?6)")?.execute(params![who, signed(*at), what, by, reason, until.map(signed)])?;
            }
        }
    }
    all.commit()?;
    Ok(arrivals)
}

fn gone(c: &Connection, words: &str, here: &HashSet<String>) -> rusqlite::Result<(usize, Vec<Known>)> {
    let mut all = c.prepare_cached("SELECT who, name, first, last, played FROM players ORDER BY last DESC")?;
    let mut rows = all.query([])?;
    let (mut count, mut list) = (0, Vec::new());
    while let Some(row) = rows.next()? {
        let (who, name) = (row.get_ref(0)?.as_str()?, row.get_ref(1)?.as_str()?);
        if here.contains(who) || !matches(name, who, words) {
            continue;
        }
        count += 1;
        if list.len() < SHOWN {
            list.push(read(row)?);
        }
    }
    Ok((count, list))
}

fn past(c: &Connection, who: &str) -> rusqlite::Result<Vec<Value>> {
    let mut all = c.prepare_cached("SELECT at, what, by, reason, until FROM past WHERE who = ?1 ORDER BY at DESC, rowid DESC LIMIT ?2")?;
    all.query_map(params![who, PAST as i64], |row| {
        let mut one = json!({ "at": row.get::<_, i64>(0)?, "what": row.get::<_, String>(1)?, "by": row.get::<_, String>(2)?, "reason": row.get::<_, String>(3)? });
        if let Some(until) = row.get::<_, Option<i64>>(4)? {
            one["until"] = until.into();
        }
        Ok(one)
    })?
    .collect()
}

/// Ceux qu'un bannissement tient encore dehors (?2 : maintenant) : un de ceux qui courent n'a pas été levé après coup. Chaque levée s'écrit à part.
const HELD: &str = "SELECT b.who FROM past b WHERE b.what = 'banned' AND (b.until IS NULL OR b.until > ?2)
    AND (SELECT COUNT(*) FROM past u WHERE u.who = b.who AND u.what = 'unbanned' AND u.rowid > b.rowid)
      < (SELECT COUNT(*) FROM past o WHERE o.who = b.who AND o.what = 'banned' AND (o.until IS NULL OR o.until > ?2) AND o.rowid >= b.rowid)";

/// Un an sans revenir : le joueur s'efface avec toute son histoire, sauf si un bannissement le tient encore dehors. Ce qu'on a décidé de quelqu'un qui n'est jamais venu s'efface au même âge.
fn forget(c: &Connection, now: u64) -> rusqlite::Result<()> {
    let all = c.unchecked_transaction()?;
    for sql in [
        format!("DELETE FROM past WHERE who IN (SELECT who FROM players WHERE last < ?1) AND who NOT IN ({HELD})"),
        format!("DELETE FROM players WHERE last < ?1 AND who NOT IN ({HELD})"),
        format!("DELETE FROM past WHERE at < ?1 AND who NOT IN (SELECT who FROM players) AND who NOT IN ({HELD})"),
    ] {
        all.execute(&sql, [signed(now.saturating_sub(YEAR)), signed(now)])?;
    }
    all.commit()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: u64 = 60_000;
    /// Un jour quelconque de 2026.
    const T: u64 = 1_798_000_000_000;

    fn joined(who: &str, name: &str, at: u64) -> Entry {
        Entry::Joined { who: who.into(), name: name.into(), at }
    }
    fn played(who: &str, at: u64, time: u64) -> Entry {
        Entry::Played { who: who.into(), at, time }
    }
    fn decided(who: &str, at: u64, what: &str, reason: &str, until: Option<u64>) -> Entry {
        Entry::Decided { who: who.into(), at, what: what.into(), by: "Zoé".into(), reason: reason.into(), until }
    }
    fn names(all: &[Known]) -> Vec<&str> {
        all.iter().map(|k| k.name.as_str()).collect()
    }

    fn book() -> (Connection, tempfile::TempDir) {
        let folder = tempfile::tempdir().unwrap();
        (open(&folder.path().join("players.db")).unwrap().0, folder)
    }

    #[test]
    fn a_player_keeps_a_first_visit_a_last_one_and_all_their_time() {
        let (mut c, _folder) = book();
        let first = write(&mut c, &[joined("macca:aa", "Karim", T)]).unwrap();
        assert_eq!(first, [Known { who: "macca:aa".into(), name: "Karim".into(), first: T, last: T, played: 0 }], "sa première visite");
        write(&mut c, &[played("macca:aa", T + 10 * MINUTE, 10 * MINUTE), played("macca:aa", T + 25 * MINUTE, 15 * MINUTE), played("macca:inconnu", T, MINUTE)]).unwrap();
        // Il revient sous un autre nom : c'est lui, et l'on sait déjà combien il a joué.
        let again = write(&mut c, &[joined("macca:aa", "Karim B.", T + 90 * MINUTE)]).unwrap();
        assert_eq!(again, [Known { who: "macca:aa".into(), name: "Karim B.".into(), first: T, last: T + 90 * MINUTE, played: 25 * MINUTE }]);
        assert_eq!(gone(&c, "", &HashSet::new()).unwrap().0, 1, "du temps joué par un inconnu n'en crée pas un");
    }

    #[test]
    fn those_who_left_are_found_by_name_or_by_the_start_of_their_identifier() {
        let (mut c, _folder) = book();
        write(&mut c, &[joined("macca:7fa1", "Zoé", T), joined("macca:7fb2", "Élodie", T + 1), joined("macca:c07f", "zorro", T + 2), joined("macca:dd", "100 %_\"'", T + 3)]).unwrap();
        let find = |words: &str| gone(&c, words, &HashSet::new()).map(|(n, all)| (n, names(&all).join(","))).unwrap();
        assert_eq!(find(""), (4, "100 %_\"',zorro,Élodie,Zoé".into()), "les plus récents d'abord");
        assert_eq!((find("zo"), find("élo"), find("7f"), find("macca:7fb"), find("%_"), find("rien")), ((2, "zorro,Zoé".into()), (1, "Élodie".into()), (2, "Élodie,Zoé".into()), (1, "Élodie".into()), (1, "100 %_\"'".into()), (0, String::new())));
        let here = HashSet::from(["macca:c07f".to_owned()]);
        assert_eq!(gone(&c, "", &here).unwrap().0, 3, "celui qui est là n'est pas parti");
        let many: Vec<Entry> = (0..SHOWN as u64 + 50).map(|i| joined(&format!("macca:e{i:03}"), "Foule", T + 10 + i)).collect();
        write(&mut c, &many).unwrap();
        let (count, list) = gone(&c, "foule", &HashSet::new()).unwrap();
        assert_eq!((count, list.len(), list[0].who.as_str()), (SHOWN + 50, SHOWN, "macca:e249"), "on montre les plus récents, et on dit combien il y en a");
    }

    #[test]
    fn what_the_team_decided_is_told_newest_first() {
        let (mut c, _folder) = book();
        write(&mut c, &[decided("macca:aa", T, "kicked", "micro \"ouvert\"", None), decided("macca:aa", T, "banned", "triche", Some(T + 7 * DAY)), decided("macca:bb", T, "kicked", "", None)]).unwrap();
        assert_eq!(past(&c, "macca:aa").unwrap(), [json!({ "at": T, "what": "banned", "by": "Zoé", "reason": "triche", "until": T + 7 * DAY }), json!({ "at": T, "what": "kicked", "by": "Zoé", "reason": "micro \"ouvert\"" })]);
        assert!(past(&c, "macca:cc").unwrap().is_empty());
        assert_eq!(gone(&c, "", &HashSet::new()).unwrap().0, 0, "banni sans être jamais venu : pas une visite de plus");
    }

    #[test]
    fn a_year_without_a_visit_and_nothing_is_kept_of_them() {
        let (mut c, _folder) = book();
        let later = T + YEAR + DAY;
        for who in ["vieux", "inactif", "averti", "banni", "purge", "leve", "encore", "neuf"] {
            write(&mut c, &[joined(&format!("macca:{who}"), who, if who == "neuf" { T + 2 * DAY } else { T })]).unwrap();
        }
        write(&mut c, &[
            // Expulsé par un script parce qu'il ne bougeait plus, et averti une fois : rien de cela ne les garde.
            decided("macca:inactif", T, "kicked", "inactif", None),
            decided("macca:averti", T, "warned", "zone verte", None),
            decided("macca:neuf", T, "kicked", "", None),
            decided("macca:banni", T, "banned", "triche", None),
            decided("macca:purge", T, "banned", "insultes", Some(T + 7 * DAY)),
            // Laissé revenir récemment, il n'est jamais revenu.
            decided("macca:leve", T, "banned", "triche", None),
            decided("macca:leve", later - DAY, "unbanned", "", None),
            // Une semaine levée avant l'heure, puis deux bannissements sans fin, dont un seul est levé.
            decided("macca:encore", T, "banned", "", Some(T + 7 * DAY)),
            decided("macca:encore", T, "unbanned", "", None),
            decided("macca:encore", T, "banned", "", None),
            decided("macca:encore", T, "banned", "", None),
            decided("macca:encore", T, "unbanned", "", None),
            // Jamais venus : bannis d'avance.
            decided("macca:jamais-a", T, "banned", "", Some(T + DAY)),
            decided("macca:jamais-b", T, "banned", "", None),
        ])
        .unwrap();
        forget(&c, later).unwrap();
        let mut left: Vec<String> = gone(&c, "", &HashSet::new()).unwrap().1.into_iter().map(|k| k.name).collect();
        left.sort();
        assert_eq!(left, ["banni", "encore", "neuf"], "seul un bannissement qui court garde quelqu'un plus d'un an");
        let history = |who: &str| past(&c, who).unwrap().len();
        assert_eq!(["inactif", "averti", "purge", "leve", "jamais-a"].map(|w| history(&format!("macca:{w}"))), [0; 5], "leur histoire part avec eux");
        assert_eq!(["banni", "encore", "neuf", "jamais-b"].map(|w| history(&format!("macca:{w}"))), [1, 5, 1, 1]);
    }

    #[test]
    fn an_unreadable_book_is_set_aside_and_a_newer_one_is_left_alone() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("players.db");
        std::fs::write(&path, "ceci n'est pas un carnet, mais il est assez long pour y ressembler ".repeat(40)).unwrap();
        let (mut c, aside) = open(&path).unwrap();
        assert!(std::fs::read_to_string(aside.unwrap()).unwrap().starts_with("ceci n'est pas"));
        write(&mut c, &[joined("macca:aa", "Karim", T)]).unwrap();
        c.pragma_update(None, "user_version", VERSION + 1).unwrap();
        drop(c);
        assert!(open(&path).is_err());
        assert_eq!(Connection::open(&path).unwrap().query_row("SELECT name FROM players", [], |r| r.get::<_, String>(0)).unwrap(), "Karim", "il attend la version qui sait le lire");
    }

    /// Le vrai fil : ce qui s'écrit s'y trouve aussitôt après, et rien n'est perdu à la fermeture.
    #[test]
    fn the_thread_writes_in_order_and_tells_about_those_who_arrive() {
        let folder = tempfile::tempdir().unwrap();
        let (path, journal) = (folder.path().join("players.db"), Journal::new(&folder.path().join("logs"), Vec::new()).unwrap());
        let book = Book::open(path.clone(), journal);
        let (told, heard) = channel();
        let tell = |told: &Sender<Vec<Known>>| {
            let told = told.clone();
            move |all: &[Known]| told.send(all.to_vec()).unwrap()
        };
        let at = now();
        book.write(vec![joined("macca:aa", "Karim", at)], tell(&told));
        book.write(vec![played("macca:aa", at + MINUTE, MINUTE), decided("macca:aa", at, "kicked", "", None)], |_| {});
        book.write(vec![joined("macca:aa", "Karim", at + 2 * MINUTE)], tell(&told));
        assert_eq!((heard.recv().unwrap()[0].played, heard.recv().unwrap()[0].played), (0, MINUTE));
        assert_eq!((book.past("macca:aa".into()).unwrap().len(), book.these(vec!["macca:bb".into(), "macca:aa".into()]).unwrap().iter().map(Option::is_some).collect::<Vec<_>>()), (1, vec![false, true]));
        assert_eq!(book.gone("KAR".to_lowercase(), HashSet::new()).unwrap().0, 1);
        book.write((0..1_000).map(|i| joined(&format!("macca:{i}"), "Foule", at)).collect(), |_| {});
        book.settle();
        assert_eq!(open(&path).unwrap().0.query_row("SELECT count(*) FROM players", [], |r| r.get::<_, i64>(0)).unwrap(), 1_001);
    }

    /// Un autre programme tient le fichier : rien ne se perd, tout s'écrit dans l'ordre dès qu'il le rend.
    #[test]
    fn what_could_not_be_written_is_written_later() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("players.db");
        let book = Book::open(path.clone(), Journal::new(&folder.path().join("logs"), Vec::new()).unwrap());
        book.write(vec![joined("macca:aa", "Karim", T)], |_| {});
        book.settle();
        let other = Connection::open(&path).unwrap();
        other.execute_batch("BEGIN IMMEDIATE").unwrap();
        book.write(vec![joined("macca:bb", "Lina", T)], |_| {});
        book.write(vec![played("macca:bb", T + MINUTE, MINUTE), decided("macca:bb", T, "kicked", "", None)], |_| {});
        book.settle();
        assert_eq!(book.gone(String::new(), HashSet::new()).unwrap().0, 1, "pas encore");
        other.execute_batch("COMMIT").unwrap();
        book.write(vec![joined("macca:cc", "Tom", T)], |_| {});
        let lina = book.these(vec!["macca:bb".into()]).unwrap().pop().unwrap().unwrap();
        assert_eq!((lina.played, book.past("macca:bb".into()).unwrap().len(), book.gone(String::new(), HashSet::new()).unwrap().0), (MINUTE, 1, 3));
    }

    /// Qui copie ou supprime `players.db`, programme arrêté, a tout copié, ou tout supprimé.
    #[test]
    fn at_the_end_everything_is_in_the_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("players.db");
        let book = Book::open(path.clone(), Journal::new(&folder.path().join("logs"), Vec::new()).unwrap());
        book.write(vec![joined("macca:aa", "Karim", T)], |_| {});
        assert!(book.these(vec!["macca:aa".into()]).unwrap()[0].is_some());
        let beside = || std::fs::read(path.with_extension("db-wal")).unwrap_or_default();
        let names = |all: &[u8]| all.windows(5).any(|w| w == b"Karim");
        assert!(names(&beside()), "tant qu'il tourne, c'est à côté");
        book.settle();
        assert!(beside().is_empty() && names(&std::fs::read(&path).unwrap()));
    }

    /// La mesure : `cargo test --release -p macca-server --bin macca-server a_big_book -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn a_big_book_is_cheap() {
        let (mut c, _folder) = book();
        let all: Vec<Entry> = (0..100_000u64).map(|i| joined(&format!("macca:{:064x}", i.wrapping_mul(0x9e37_79b9_7f4a_7c15)), &format!("Joueur {i}"), T + i)).collect();
        write(&mut c, &all).unwrap();
        let time = |what: &str, mut act: Box<dyn FnMut(&mut Connection) + '_>, c: &mut Connection| {
            let start = std::time::Instant::now();
            (0..10).for_each(|_| act(c));
            println!("{what} : {:.2} ms", start.elapsed().as_secs_f64() * 100.0);
        };
        let every: Vec<Entry> = all.iter().take(800).map(|e| if let Entry::Joined { who, .. } = e { played(who, T, MINUTE) } else { unreachable!() }).collect();
        time("une arrivée", Box::new(|c| drop(write(c, &all[..1]).unwrap())), &mut c);
        time("800 joueurs, toutes les dix minutes", Box::new(|c| drop(write(c, &every).unwrap())), &mut c);
        time("chercher un nom parmi 100 000", Box::new(|c| drop(gone(c, "joueur 9999", &HashSet::new()).unwrap())), &mut c);
    }
}
