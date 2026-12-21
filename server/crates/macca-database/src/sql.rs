//! Le peu que le tuyau lit d'une requête : son premier mot, pour refuser ce qui casserait une connexion partagée.

/// La base à qui la requête parle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialect {
    Sqlite,
    Maria,
    Postgres,
}

/// Le premier mot, en majuscules, après les blancs, les commentaires et les parenthèses. Vide : rien à faire, ou un commentaire exécuté (`/*!`).
pub fn first_word(sql: &str) -> String {
    let mut rest = sql;
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '(' || c == ';');
        if rest.starts_with("/*") && !rest.starts_with("/*!") && !rest.starts_with("/*M!") {
            rest = rest.find("*/").map_or("", |end| &rest[end + 2..]);
        } else if rest.starts_with("--") || rest.starts_with('#') {
            rest = rest.find('\n').map_or("", |end| &rest[end..]);
        } else {
            break;
        }
    }
    rest.chars().take_while(|c| c.is_ascii_alphabetic()).collect::<String>().to_ascii_uppercase()
}

/// Refuse ce qui laisserait une trace sur une connexion que d'autres ressources reprendront, ou une transaction à moitié ouverte.
pub fn check(sql: &str, base: Dialect, transaction: bool) -> Result<(), String> {
    let word = first_word(sql);
    let shared = base != Dialect::Sqlite;
    match word.as_str() {
        "" => Err("the query is empty".to_owned()),
        "BEGIN" | "START" | "COMMIT" | "ROLLBACK" | "SAVEPOINT" | "RELEASE" | "END" | "XA" => {
            Err(format!("{word} is not for a query: write the steps in transaction({{ … }}), all kept or none"))
        }
        "SET" | "USE" | "LOCK" | "UNLOCK" | "PREPARE" | "DEALLOCATE" | "HANDLER" | "FLUSH" | "RESET" | "DISCARD" | "LISTEN" | "UNLISTEN" | "DECLARE" if shared => {
            Err(format!("{word} would change a connection shared by every resource"))
        }
        "ABORT" | "COPY" if base == Dialect::Postgres => Err(format!("{word} is not for a query")),
        // MariaDB et MySQL gardent aussitôt ces changements, et tout ce qui les précède : le « tout ou rien » serait faux.
        "CREATE" | "ALTER" | "DROP" | "TRUNCATE" | "RENAME" if transaction && base == Dialect::Maria => {
            Err(format!("{word} cannot be undone by the database: do it outside the transaction"))
        }
        _ => Ok(()),
    }
}

/// PostgreSQL numérote ses valeurs : chaque `?` devient `$1`, `$2`… hors des textes, des noms et des commentaires. `??` reste un `?` (ses opérateurs sur le
/// JSON). Une requête déjà écrite avec `$1` passe telle quelle.
pub fn numbered(sql: &str) -> String {
    let (bytes, mut out) = (sql.as_bytes(), String::with_capacity(sql.len() + 8));
    let (mut at, mut copied, mut n) = (0, 0, 0);
    // Où finit ce qui commence ici ; la fin du texte s'il n'est pas fermé.
    let after = |from: usize, end: &str| sql.get(from..).and_then(|s| s.find(end)).map_or(bytes.len(), |k| from + k + end.len());
    while at < bytes.len() {
        at = match bytes[at] {
            b'\'' => {
                // E'…' : un antislash y protège l'apostrophe.
                let escapes = at > 0 && bytes[at - 1].eq_ignore_ascii_case(&b'e') && (at < 2 || !(bytes[at - 2].is_ascii_alphanumeric() || bytes[at - 2] == b'_'));
                let mut end = at + 1;
                while end < bytes.len() && bytes[end] != b'\'' {
                    end += if escapes && bytes[end] == b'\\' { 2 } else { 1 };
                }
                end + 1
            }
            b'"' => after(at + 1, "\""),
            b'-' if bytes.get(at + 1) == Some(&b'-') => after(at, "\n"),
            b'/' if bytes.get(at + 1) == Some(&b'*') => {
                let (mut depth, mut end) = (1, at + 2);
                while end < bytes.len() && depth > 0 {
                    let pair = bytes.get(end..end + 2);
                    depth = if pair == Some(b"/*") { depth + 1 } else if pair == Some(b"*/") { depth - 1 } else { depth };
                    end += if matches!(pair, Some(b"/*" | b"*/")) { 2 } else { 1 };
                }
                end
            }
            // $$…$$ ou $nom$…$nom$ ; $1 n'en est pas un.
            b'$' => {
                let name = bytes[at + 1..].iter().take_while(|b| b.is_ascii_alphanumeric() || **b == b'_').count();
                let end = at + 1 + name;
                if bytes.get(end) == Some(&b'$') && !bytes[at + 1].is_ascii_digit() { after(end + 1, &sql[at..=end]) } else { end }
            }
            b'?' => {
                out.push_str(&sql[copied..at]);
                let doubled = bytes.get(at + 1) == Some(&b'?');
                if doubled {
                    out.push('?');
                } else {
                    n += 1;
                    out.push_str(&format!("${n}"));
                }
                copied = at + 1 + usize::from(doubled);
                copied
            }
            _ => at + 1,
        };
    }
    out.push_str(&sql[copied..]);
    out
}

/// Une lecture : la refaire ne change rien.
pub fn reads(sql: &str) -> bool {
    matches!(first_word(sql).as_str(), "SELECT" | "SHOW" | "DESCRIBE" | "DESC" | "EXPLAIN" | "VALUES")
}

pub fn writes_rows(sql: &str) -> bool {
    matches!(first_word(sql).as_str(), "INSERT" | "REPLACE" | "UPDATE" | "DELETE" | "MERGE" | "WITH")
}

/// Une requête sur une ligne, pour la console ; sans ses valeurs.
pub fn short(sql: &str) -> String {
    let line = sql.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= 160 { line } else { line.chars().take(160).chain(['…']).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hidden_transaction_is_still_refused() {
        for sql in ["BEGIN", " start transaction", "/* x */ COMMIT", "-- x\nROLLBACK", "# x\n(;SAVEPOINT a", "end"] {
            assert!(check(sql, Dialect::Maria, false).unwrap_err().contains("transaction("), "{sql}");
            assert!(check(sql, Dialect::Sqlite, false).is_err(), "{sql}");
        }
        assert!(check("SET autocommit = 0", Dialect::Maria, false).is_err());
        assert!(check("/*!50000 SET autocommit = 0 */", Dialect::Maria, false).is_err(), "MySQL exécute ce commentaire");
        assert!(check("DROP TABLE t", Dialect::Maria, true).unwrap_err().contains("outside"));
        assert!(check("DROP TABLE t", Dialect::Sqlite, true).is_ok(), "SQLite sait défaire une table");
        assert!(check("DROP TABLE t", Dialect::Postgres, true).is_ok(), "PostgreSQL aussi");
        assert!(check("DISCARD ALL", Dialect::Postgres, false).is_err() && check("COPY t FROM STDIN", Dialect::Postgres, false).is_err());
        for sql in ["SELECT 1", "(SELECT 1) UNION (SELECT 2)", "update t set a = 1", "/* x */ INSERT INTO t VALUES (1)", "CREATE TABLE t (a INT)"] {
            assert!(check(sql, Dialect::Maria, false).is_ok(), "{sql}");
        }
    }

    #[test]
    fn each_question_mark_gets_its_number() {
        for (sql, seen) in [
            ("SELECT * FROM t WHERE a = ? AND b IN (?,?)", "SELECT * FROM t WHERE a = $1 AND b IN ($2,$3)"),
            ("SELECT 'a?b', 'l''été?', \"c?\", ? -- et ?\n, ?", "SELECT 'a?b', 'l''été?', \"c?\", $1 -- et ?\n, $2"),
            (r"SELECT E'\'?', 'x\', ?", r"SELECT E'\'?', 'x\', $1"),
            ("SELECT /* ? /* ? */ ? */ ?", "SELECT /* ? /* ? */ ? */ $1"),
            ("SELECT $$?$$, $corps$ ? $$ ? $corps$, ?", "SELECT $$?$$, $corps$ ? $$ ? $corps$, $1"),
            ("SELECT data ?? 'cle' FROM t WHERE id = ?", "SELECT data ? 'cle' FROM t WHERE id = $1"),
            ("SELECT $1::int + $2", "SELECT $1::int + $2"),
            ("SELECT '?", "SELECT '?"),
            ("SELECT $", "SELECT $"),
            ("é?", "é$1"),
        ] {
            assert_eq!(numbered(sql), seen);
        }
    }

    #[test]
    fn a_long_query_is_cut_for_the_console() {
        assert_eq!(short("SELECT *\n   FROM t"), "SELECT * FROM t");
        assert_eq!(short(&"é".repeat(300)).chars().count(), 161);
    }
}
