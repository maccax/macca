//! Les requêtes HTTP des ressources du serveur (`PerformHttpRequest`), faites par le programme serveur sur ses propres fils, branché par
//! [`crate::server::Server::attach_http`]. Le fil des scripts n'attend jamais.

use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub url: String,
    pub method: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    /// Suivre les redirections.
    pub follow: bool,
    pub timeout: Duration,
}

/// `status` 0 : aucune réponse, `error` dit pourquoi.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub error: Option<String>,
}

pub trait Http {
    /// La réponse viendra par `answers`, sous ce numéro.
    fn send(&self, id: u64, request: Request) -> Result<(), String>;
    /// Les réponses arrivées depuis le dernier appel.
    fn answers(&self) -> Vec<(u64, Response)>;
}
