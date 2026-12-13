//! L'horloge de la couche Lua, en µs depuis son départ, pour `Wait`, les minuteries, les mesures et les limites de
//! débit. En partie, le temps réel (un `Wait(1000)` dure une seconde même en pause) ; manuelle en essai.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct Clock(Kind);

#[derive(Clone, Debug)]
enum Kind {
    Real(Instant),
    Manual(Arc<AtomicU64>),
    /// Une horloge manuelle que la garde fait aussi avancer ([`Clock::from_guard`]).
    Guard(Arc<AtomicU64>),
}

impl Clock {
    pub fn real() -> Clock {
        Clock(Kind::Real(Instant::now()))
    }

    /// Une horloge qui n'avance que par [`Clock::advance`] ; ses copies avancent ensemble.
    pub fn manual() -> Clock {
        Clock(Kind::Manual(Arc::new(AtomicU64::new(0))))
    }

    /// Une horloge d'essai pour la garde : manuelle, et avancée d'un pas à chaque demande de la garde au script en
    /// cours (`engine::watch`), pour qu'un essai donne le même résultat sur un PC chargé.
    pub fn from_guard() -> Clock {
        Clock(Kind::Guard(Arc::new(AtomicU64::new(0))))
    }

    /// C'est une horloge de la garde (essais).
    pub(crate) fn guard_follows(&self) -> bool {
        matches!(self.0, Kind::Guard(_))
    }

    pub fn micros(&self) -> u64 {
        match &self.0 {
            Kind::Real(departure) => departure.elapsed().as_micros() as u64,
            Kind::Manual(t) | Kind::Guard(t) => t.load(Relaxed),
        }
    }

    /// Avance une horloge manuelle (sans effet sur l'horloge réelle).
    pub fn advance(&self, by: Duration) {
        if let Kind::Manual(t) | Kind::Guard(t) = &self.0 {
            t.fetch_add(by.as_micros() as u64, Relaxed);
        }
    }
}
