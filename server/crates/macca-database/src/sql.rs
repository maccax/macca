//! Le peu que le tuyau lit d'une requête : son premier mot, pour refuser ce qui casserait une connexion partagée.

use macca_resources::database::Base;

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
pub fn check(sql: &str, base: Base, transaction: bool) -> Result<(), String> {
    let word = first_word(sql);
    match word.as_str() {
        "" => Err("the query is empty".to_owned()),
        "BEGIN" | "START" | "COMMIT" | "ROLLBACK" | "SAVEPOINT" | "RELEASE" | "END" | "XA" => {
            Err(format!("{word} is not for a query: write the steps in transaction({{ … }}), all kept or none"))
        }
        "SET" | "USE" | "LOCK" | "UNLOCK" | "PREPARE" | "DEALLOCATE" | "HANDLER" | "FLUSH" | "RESET" if base == Base::Shared => {
            Err(format!("{word} would change a connection shared by every resource"))
        }
        // MariaDB et MySQL gardent aussitôt ces changements, et tout ce qui les précède : le « tout ou rien » serait faux.
        "CREATE" | "ALTER" | "DROP" | "TRUNCATE" | "RENAME" if transaction && base == Base::Shared => {
            Err(format!("{word} cannot be undone by the database: do it outside the transaction"))
        }
        _ => Ok(()),
    }
}

/// Une lecture : la refaire ne change rien.
pub fn reads(sql: &str) -> bool {
    matches!(first_word(sql).as_str(), "SELECT" | "SHOW" | "DESCRIBE" | "DESC" | "EXPLAIN" | "VALUES")
}

pub fn writes_rows(sql: &str) -> bool {
    matches!(first_word(sql).as_str(), "INSERT" | "REPLACE" | "UPDATE" | "DELETE" | "WITH")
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
            assert!(check(sql, Base::Shared, false).unwrap_err().contains("transaction("), "{sql}");
            assert!(check(sql, Base::Own, false).is_err(), "{sql}");
        }
        assert!(check("SET autocommit = 0", Base::Shared, false).is_err());
        assert!(check("/*!50000 SET autocommit = 0 */", Base::Shared, false).is_err(), "MySQL exécute ce commentaire");
        assert!(check("DROP TABLE t", Base::Shared, true).unwrap_err().contains("outside"));
        assert!(check("DROP TABLE t", Base::Own, true).is_ok(), "SQLite sait défaire une table");
        for sql in ["SELECT 1", "(SELECT 1) UNION (SELECT 2)", "update t set a = 1", "/* x */ INSERT INTO t VALUES (1)", "CREATE TABLE t (a INT)"] {
            assert!(check(sql, Base::Shared, false).is_ok(), "{sql}");
        }
    }

    #[test]
    fn a_long_query_is_cut_for_the_console() {
        assert_eq!(short("SELECT *\n   FROM t"), "SELECT * FROM t");
        assert_eq!(short(&"é".repeat(300)).chars().count(), 161);
    }
}
