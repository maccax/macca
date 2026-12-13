//! La garde, armée de l'extérieur : un fil de surveillance par côté regarde l'échéance du script en cours et, passée,
//! arme la coupure de Luau (`set_interrupt_oneshot`), gratuite désarmée ; il réarme tant qu'elle reste passée. Entrer
//! dans le Lua d'une ressource et en sortir ne coûte que deux écritures atomiques ([`Watch::place`]).

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use mlua::InterruptHandle;

use crate::clock::Clock;

/// Aucun script ne tourne.
pub(crate) const NOBODY: u64 = u64::MAX;

/// Le pas de la surveillance : un dixième de la garde, entre 2 et 100 ms.
pub(crate) fn step(micros_guard: u64) -> Duration {
    Duration::from_micros((micros_guard / 10).clamp(2_000, 100_000))
}

pub(crate) struct Watch {
    /// L'échéance du script en cours, en microsecondes de l'horloge de la couche ; [`NOBODY`] : aucun.
    deadline: AtomicU64,
    /// Le numéro de sa ressource.
    number: AtomicU32,
    /// La coupure de chaque ressource vivante de ce côté.
    handles: Mutex<HashMap<u32, InterruptHandle>>,
}

impl Watch {
    /// Lance le fil de surveillance d'un côté ; il s'arrête au plus un pas après que la surveillance est lâchée.
    pub(crate) fn launch(clock: Clock, micros_guard: u64, side: &str) -> Arc<Watch> {
        let s = Arc::new(Watch {
            deadline: AtomicU64::new(NOBODY),
            number: AtomicU32::new(0),
            handles: Mutex::new(HashMap::new()),
        });
        let weak: Weak<Watch> = Arc::downgrade(&s);
        let step = step(micros_guard);
        let _ = std::thread::Builder::new().name(format!("macca-garde-{side}")).spawn(move || {
            loop {
                std::thread::sleep(step);
                let Some(s) = weak.upgrade() else { break };
                let e = s.deadline.load(Relaxed);
                // (Avec une horloge de la garde, les essais : elle n'avance qu'aux demandes, d'un pas chacune ; le
                // script en cours est interrogé à chaque regard, et la coupure regarde l'heure.)
                if e != NOBODY && (clock.guard_follows() || clock.micros() > e) {
                    let n = s.number.load(Relaxed);
                    if let Some(p) = s.handles.lock().unwrap_or_else(|e| e.into_inner()).get(&n) {
                        // Une coupure armée pour la mauvaise ressource (lue entre deux écritures) ne fait rien : son
                        // rappel regarde l'échéance de sa propre ressource.
                        p.arm();
                    }
                }
            }
        });
        s
    }

    pub(crate) fn register(&self, number: u32, handle: InterruptHandle) {
        self.handles.lock().unwrap_or_else(|e| e.into_inner()).insert(number, handle);
    }

    pub(crate) fn forget(&self, number: u32) {
        self.handles.lock().unwrap_or_else(|e| e.into_inner()).remove(&number);
    }

    /// Le script de la ressource `number` tourne jusqu'à `deadline` ([`NOBODY`] : plus aucun script ne tourne).
    #[inline]
    pub(crate) fn place(&self, number: u32, deadline: u64) {
        self.number.store(number, Relaxed);
        self.deadline.store(deadline, Relaxed);
    }
}
