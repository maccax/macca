//! La console web d'un serveur, côté navigateur : la page (`apps/server-console`), son petit serveur sur 127.0.0.1, et la façon d'y entrer. Elle ne connaît pas ce qu'il y a derrière
//! ([`Far`]) : le surveillant du serveur (`docs/contracts/console.md`).

mod door;
mod site;

use std::sync::Arc;
use std::time::Duration;

pub use door::{Door, FILE, left_by_the_door};
pub use site::{Site, listen, serve};

use serde_json::Value;

/// L'autre bout : le serveur que montre la page.
pub trait Far: Send + Sync {
    /// Une page de plus regarde. Elle part de rien : sa première nouvelle dit tout.
    fn watch(&self) -> Box<dyn News>;
    /// Ce que demande une page, tel quel.
    fn ask(&self, what: &Value) -> Reply;
    /// Un relevé de plantage, par son nom exact.
    fn report(&self, name: &str) -> Option<Vec<u8>>;
    /// Quelqu'un vient d'entrer.
    fn entered(&self) {}
}

/// Le fil des nouvelles d'une page, une ligne JSON chacune.
pub trait News: Send {
    /// Ce qui est arrivé depuis la dernière fois, en attendant au plus `patience` ; vide s'il ne s'est rien passé, `None` quand l'autre bout a fermé.
    fn next(&mut self, patience: Duration) -> Option<Vec<Arc<str>>>;
}

/// Ce que devient une demande.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    Done,
    /// Elle n'a pas de sens en ce moment : arrêter un serveur arrêté.
    NotNow,
    /// Elle ne veut rien dire.
    Wrong,
}
