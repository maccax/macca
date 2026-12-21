//! `Sqlite` : un fichier par ressource, sur un fil à elle. Une ressource ne sort jamais de son fichier : ni `ATTACH`, ni extension, ni réglage.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use macca_resources::database::{Answer, Cell, Step, Work};
use rusqlite::config::DbConfig;
use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use rusqlite::limits::Limit;
use rusqlite::types::ValueRef;
use rusqlite::Connection;

use crate::{ANSWER_MAX, Desk, Job, LIMIT, count, sql};

/// Les réglages qu'une ressource peut lire ou poser sur son fichier.
const PRAGMAS: [&str; 11] = [
    "table_info", "table_xinfo", "table_list", "index_list", "index_info", "foreign_key_list", "foreign_key_check", "user_version", "integrity_check",
    "quick_check", "optimize",
];

pub struct Files {
    folder: PathBuf,
    desk: Arc<Desk>,
    /// Le fil de chaque ressource qui s'en est servie. `None` : fermé.
    threads: Mutex<Option<HashMap<String, Sender<Job>>>>,
}

impl Files {
    pub fn new(folder: PathBuf, desk: Arc<Desk>) -> Files {
        Files { folder, desk, threads: Mutex::new(Some(HashMap::new())) }
    }

    pub fn send(&self, job: Job) -> Result<(), String> {
        let mut threads = self.threads.lock().unwrap_or_else(|e| e.into_inner());
        let threads = threads.as_mut().ok_or("the server is stopping")?;
        let name = job.demand.resource.clone();
        if !threads.contains_key(&name) {
            let (send, receive) = channel();
            let (path, desk) = (self.folder.join(format!("{name}.db")), self.desk.clone());
            std::thread::Builder::new().name("macca-sqlite".into()).spawn(move || work(&path, &receive, &desk)).map_err(|e| e.to_string())?;
            threads.insert(name.clone(), send);
        }
        threads[&name].send(job).map_err(|_| "the thread of this file has stopped".to_owned())
    }

    /// Plus aucune demande ; chaque fil finit les siennes puis ferme son fichier.
    pub fn close(&self) {
        self.threads.lock().unwrap_or_else(|e| e.into_inner()).take();
    }
}

fn work(path: &Path, jobs: &Receiver<Job>, desk: &Desk) {
    let limit = Arc::new(Mutex::new(Instant::now()));
    let mut file: Option<Connection> = None;
    while let Ok(job) = jobs.recv() {
        let started = Instant::now();
        *limit.lock().unwrap_or_else(|e| e.into_inner()) = started + LIMIT;
        let answer = match &file {
            Some(_) => Ok(()),
            None => open(path, limit.clone()).map(|c| file = Some(c)).map_err(|e| format!("{} cannot be opened: {e}", path.display())),
        }
        .and_then(|()| run(file.as_ref().ok_or("closed")?, &job.demand.work));
        // Une transaction ne survit jamais à sa demande.
        if let Some(c) = file.as_ref().filter(|c| !c.is_autocommit()) {
            let _ = c.execute_batch("ROLLBACK");
        }
        desk.finish(job, started, answer);
    }
}

fn open(path: &Path, limit: Arc<Mutex<Instant>>) -> Result<Connection, String> {
    let error = |e: rusqlite::Error| e.to_string();
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    let mut c = Connection::open(path).map_err(error)?;
    c.busy_timeout(Duration::from_secs(5)).map_err(error)?;
    // Une écriture rendue au script est sur le disque : elle survit à une coupure de courant.
    c.pragma_update(None, "journal_mode", "WAL").map_err(error)?;
    c.pragma_update(None, "synchronous", "FULL").map_err(error)?;
    c.pragma_update(None, "foreign_keys", true).map_err(error)?;
    c.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true).map_err(error)?;
    c.set_limit(Limit::SQLITE_LIMIT_ATTACHED, 0).map_err(error)?;
    c.set_prepared_statement_cache_capacity(64);
    c.progress_handler(10_000, Some(move || Instant::now() > *limit.lock().unwrap_or_else(|e| e.into_inner()))).map_err(error)?;
    c.authorizer(Some(|a: AuthContext<'_>| match a.action {
        AuthAction::Attach { .. } | AuthAction::Detach { .. } => Authorization::Deny,
        AuthAction::Pragma { pragma_name, .. } if !PRAGMAS.contains(&pragma_name.to_ascii_lowercase().as_str()) => Authorization::Deny,
        AuthAction::Function { function_name } if function_name.eq_ignore_ascii_case("load_extension") => Authorization::Deny,
        _ => Authorization::Allow,
    }))
    .map_err(error)?;
    Ok(c)
}

fn run(c: &Connection, work: &Work) -> Result<Answer, String> {
    match work {
        Work::Query(s) => rows(c, s),
        Work::Execute(s) => execute(c, s).map(|(changed, inserted)| Answer::Executed { changed, inserted }),
        Work::Transaction(steps) => {
            c.execute_batch("BEGIN IMMEDIATE").map_err(said)?;
            for (n, s) in steps.iter().enumerate() {
                let (changed, _) = execute(c, s).map_err(|e| format!("step {}: {e}", n + 1))?;
                if s.changes.is_some_and(|expected| expected != changed) {
                    c.execute_batch("ROLLBACK").map_err(said)?;
                    return Ok(Answer::Undone(n + 1));
                }
            }
            c.execute_batch("COMMIT").map_err(said)?;
            Ok(Answer::Done)
        }
    }
}

fn said(e: rusqlite::Error) -> String {
    match e.sqlite_error_code() {
        Some(rusqlite::ErrorCode::OperationInterrupted) => format!("stopped after {} s", LIMIT.as_secs()),
        Some(rusqlite::ErrorCode::AuthorizationForStatementDenied) => "this query leaves the file of the resource, or changes its settings: refused".to_owned(),
        _ => e.to_string(),
    }
}

fn prepare<'c>(c: &'c Connection, s: &Step) -> Result<rusqlite::CachedStatement<'c>, String> {
    let mut stmt = c.prepare_cached(&s.sql).map_err(said)?;
    count(stmt.parameter_count(), s.values.len())?;
    for (n, v) in s.values.iter().enumerate() {
        let value = match v {
            Cell::Null => ValueRef::Null,
            Cell::Boolean(b) => ValueRef::Integer(i64::from(*b)),
            Cell::Integer(n) => ValueRef::Integer(*n),
            Cell::Float(n) => ValueRef::Real(*n),
            Cell::Text(t) if std::str::from_utf8(t).is_ok() => ValueRef::Text(t),
            Cell::Text(t) => ValueRef::Blob(t),
        };
        stmt.raw_bind_parameter(n + 1, value).map_err(said)?;
    }
    Ok(stmt)
}

fn rows(c: &Connection, s: &Step) -> Result<Answer, String> {
    let mut stmt = prepare(c, s)?;
    let (columns, booleans): (Vec<String>, Vec<bool>) =
        stmt.columns().map(|c| (c.name().to_owned(), c.decl_type().is_some_and(|t| t.to_ascii_uppercase().starts_with("BOOL")))).unzip();
    let (mut read, mut size) = (stmt.raw_query(), 0);
    let mut rows = Vec::new();
    while let Some(row) = read.next().map_err(said)? {
        let mut cells = Vec::with_capacity(columns.len());
        for (n, boolean) in booleans.iter().enumerate() {
            cells.push(match row.get_ref(n).map_err(said)? {
                ValueRef::Null => Cell::Null,
                ValueRef::Integer(v @ 0..=1) if *boolean => Cell::Boolean(v == 1),
                ValueRef::Integer(v) => Cell::Integer(v),
                ValueRef::Real(v) => Cell::Float(v),
                ValueRef::Text(t) | ValueRef::Blob(t) => {
                    size += t.len();
                    Cell::Text(t.to_vec())
                }
            });
        }
        size += 16 * cells.len();
        if size > ANSWER_MAX {
            return Err(format!("the answer is over {} MB: ask for fewer rows (LIMIT)", ANSWER_MAX >> 20));
        }
        rows.push(cells);
    }
    Ok(Answer::Rows { columns, rows })
}

fn execute(c: &Connection, s: &Step) -> Result<(u64, Option<i64>), String> {
    let mut stmt = prepare(c, s)?;
    let mut read = stmt.raw_query();
    while read.next().map_err(said)?.is_some() {}
    drop(read);
    let wrote = sql::writes_rows(&s.sql) && !stmt.readonly();
    let inserted = wrote && c.changes() > 0 && matches!(sql::first_word(&s.sql).as_str(), "INSERT" | "REPLACE");
    Ok((if wrote { c.changes() } else { 0 }, inserted.then(|| c.last_insert_rowid())))
}
