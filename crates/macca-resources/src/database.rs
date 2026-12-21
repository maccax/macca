//! Les bases de données des ressources du serveur (`Database`, `Sqlite`) : ce qu'un script demande et ce qui lui revient. Le programme serveur fait
//! le travail sur ses propres fils, branché par [`crate::server::Server::attach_database`] ; le fil des scripts n'attend jamais.

/// Où va la demande.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    /// `Database` : la base de l'exploitant (MariaDB, MySQL, PostgreSQL), la même pour toutes les ressources.
    Shared,
    /// `Sqlite` : le fichier de la ressource, à elle seule.
    Own,
}

/// Une valeur envoyée ou lue.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Null,
    Boolean(bool),
    Integer(i64),
    Float(f64),
    /// Des octets, pas forcément de l'UTF-8.
    Text(Vec<u8>),
}

/// Une requête, ses valeurs (une par `?`), et dans une transaction le nombre de lignes qu'elle doit changer pour que le tout soit gardé.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Step {
    pub sql: String,
    pub values: Vec<Cell>,
    pub changes: Option<u64>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Work {
    /// Les lignes lues.
    Query(Step),
    /// Le nombre de lignes changées, et le numéro donné à la ligne ajoutée.
    Execute(Step),
    /// Tout, ou rien.
    Transaction(Vec<Step>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Demand {
    pub base: Base,
    pub resource: String,
    pub work: Work,
    /// Écrite pendant l'arrêt de la ressource, sans que personne attende : elle passe avant toute demande de la même ressource relancée.
    pub parting: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Rows { columns: Vec<String>, rows: Vec<Vec<Cell>> },
    Executed { changed: u64, inserted: Option<i64> },
    /// La transaction est gardée.
    Done,
    /// Rien n'est gardé : cette étape (la première est 1) n'a pas changé le nombre de lignes attendu.
    Undone(usize),
}

pub trait Database {
    /// La réponse viendra par `answers`, sous ce numéro. Une erreur : la demande n'est pas partie.
    fn send(&self, id: u64, demand: Demand) -> Result<(), String>;
    /// Les réponses arrivées depuis le dernier appel.
    fn answers(&self) -> Vec<(u64, Result<Answer, String>)>;
}
