//! MariaDB et MySQL, sur une connexion.

use macca_resources::database::{Answer, Cell, Step};
use mysql::consts::{CapabilityFlags, ColumnType};
use mysql::prelude::Queryable;
use mysql::{Conn, Error, Opts, OptsBuilder, Params, SslOpts, Value};

use crate::shared::{CONNECT, Driver, Encryption, Failure, Read, Trouble, decimal, plain};
use crate::{ANSWER_MAX, LIMIT, count, sql};

/// `rest` : l'adresse sans son genre ni ses options.
pub fn read(rest: &str, encryption: Encryption) -> Result<Read<Opts>, &'static str> {
    let opts = Opts::from_url(&format!("mysql://{rest}")).map_err(|_| "address_shape")?;
    let base = opts.get_db_name().filter(|n| !n.is_empty()).ok_or("address_name")?.to_owned();
    let (host, port, password) = (opts.get_ip_or_hostname().into_owned(), opts.get_tcp_port(), opts.get_pass().map(str::to_owned));
    let opts = OptsBuilder::from_opts(opts)
        .prefer_socket(false)
        .tcp_connect_timeout(Some(CONNECT))
        .read_timeout(Some(LIMIT))
        .write_timeout(Some(LIMIT))
        .ssl_opts(match encryption {
            Encryption::None => None,
            Encryption::Verified => Some(SslOpts::default()),
            Encryption::Unverified => Some(SslOpts::default().with_danger_accept_invalid_certs(true).with_danger_skip_domain_validation(true)),
        })
        // Les lignes trouvées, même si leur valeur était déjà la bonne : comme SQLite et PostgreSQL.
        .additional_capabilities(CapabilityFlags::CLIENT_FOUND_ROWS);
    Ok(Read { opts: opts.into(), host, port, base, password })
}

pub fn open(opts: &Opts) -> Result<(Conn, String), Trouble> {
    let mut conn = Conn::new(opts.clone()).map_err(|e| Trouble::from(&e))?;
    let version = conn.query_first::<String, _>("SELECT VERSION()").map_err(|e| Trouble::from(&e))?.unwrap_or_default();
    Ok((conn, version))
}

impl Driver for Conn {
    fn alive(&mut self) -> bool {
        self.ping().is_ok()
    }

    fn clean(&mut self) -> bool {
        self.reset().is_ok()
    }

    fn rows(&mut self, s: &Step) -> Result<Answer, Failure> {
        rows(self, s)
    }

    fn execute(&mut self, s: &Step) -> Result<(u64, Option<i64>), Failure> {
        execute(self, s)
    }

    fn order(&mut self, order: &str, safe: bool) -> Result<(), Failure> {
        self.query_drop(order).map_err(|e| failure(e, safe))
    }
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
            Error::IoError(e) => Trouble::NotYet(e.to_string()),
            _ => Trouble::Lost,
        }
    }
}

/// `safe` : la refaire ne change rien, ou rien n'est encore gardé.
fn failure(e: Error, safe: bool) -> Failure {
    match e {
        Error::MySqlError(e) if e.code == 1213 => Failure::Again(format!("{} ({})", e.message, e.code)),
        // La base s'arrête, ou coupe cette connexion.
        Error::MySqlError(e) if matches!(e.code, 1053 | 1317 | 1927) && !e.message.is_empty() => {
            let lost = Trouble::Other(format!("{} ({})", e.message, e.code));
            if safe { Failure::Before(lost) } else { Failure::Unknown(lost) }
        }
        Error::MySqlError(e) => Failure::Said(format!("{} ({})", e.message, e.code)),
        e if safe => Failure::Before(Trouble::from(&e)),
        e => Failure::Unknown(Trouble::from(&e)),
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

/// Un BOOLEAN de MariaDB est un TINYINT(1) : 0 et 1 deviennent false et true (0 est vrai en Lua).
fn cell(v: Value, (kind, length): (ColumnType, u32)) -> Cell {
    match v {
        Value::NULL => Cell::Null,
        Value::Int(n @ 0..=1) if kind == ColumnType::MYSQL_TYPE_TINY && length == 1 => Cell::Boolean(n == 1),
        Value::Int(n) => Cell::Integer(n),
        Value::UInt(n) => i64::try_from(n).map_or_else(|_| Cell::Text(n.to_string().into_bytes()), Cell::Integer),
        Value::Float(n) => Cell::Float(plain(n)),
        Value::Double(n) => Cell::Float(n),
        Value::Bytes(b) if kind == ColumnType::MYSQL_TYPE_BIT && b.len() <= 7 => {
            let n = b.iter().fold(0, |n, b| (n << 8) | i64::from(*b));
            if length == 1 { Cell::Boolean(n == 1) } else { Cell::Integer(n) }
        }
        Value::Bytes(b) if matches!(kind, ColumnType::MYSQL_TYPE_NEWDECIMAL | ColumnType::MYSQL_TYPE_DECIMAL) => decimal(b),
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

#[cfg(test)]
mod tests {
    use super::*;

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
