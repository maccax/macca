//! La garde, armée de l'extérieur : un fil de surveillance par côté regarde l'échéance du script en cours et, dès qu'il tourne depuis plus d'un pas,
//! arme la coupure de Luau (`set_interrupt_oneshot`), gratuite désarmée ; il réarme tant qu'il tourne. Le script demande alors à [`Late`] s'il est coupé. Entrer
//! dans le Lua d'une ressource et en sortir ne coûte que deux écritures atomiques ([`Watch::place`]).

use std::cell::Cell;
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

/// Pourquoi un script est coupé ; en µs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cut {
    /// Il calcule sans rendre la main : ce qu'il a calculé.
    Loop(u64),
    /// Le PC est plein : le temps passé, et ce qu'il a pu calculer.
    Slow(u64, u64),
}

impl Cut {
    /// Ce qui se dit à l'auteur : une boucle à lui, ou un PC plein. `wait` : ce qui rend la main dans son langage.
    pub(crate) fn told(self, guard: u64, wait: &str) -> String {
        match self {
            Cut::Loop(done) => format!("script interrupted: did not yield within {} ms, {} of them spent computing (a loop without {wait}?)", guard / 1000, done / 1000),
            Cut::Slow(passed, done) => {
                format!("script interrupted: this PC is too busy, it gave it {} ms of computing in {} ms. The script may be right", done / 1000, passed / 1000)
            }
        }
    }
}

/// Ce qu'un script en cours a vraiment calculé. Passée son échéance, il n'est coupé que s'il a calculé pendant deux cinquièmes de la garde : sur un PC plein,
/// l'heure avance sans lui, et un script sain finit. Au bout de six gardes, il est coupé quand même : le jeu l'attend.
#[derive(Default)]
pub(crate) struct Late(Cell<Effort>);

/// Le compte d'une entrée dans une ressource ; l'engine le met de côté quand elle est rappelée, et le lui rend.
#[derive(Clone, Copy, Default)]
pub(crate) struct Effort {
    /// Le calcul de son fil au premier regard.
    from: Option<u64>,
    /// Ce que ce calcul doit atteindre avant une autre coupure.
    again: u64,
    /// L'heure de la première coupure.
    first: Option<u64>,
}

impl Late {
    /// Une entrée commence : un compte neuf ; rend celui de l'entrée d'avant.
    pub(crate) fn begin(&self) -> Effort {
        self.0.take()
    }

    /// Une entrée finit : l'entrée d'avant reprend son compte.
    pub(crate) fn resume(&self, before: Effort) {
        self.0.set(before);
    }

    /// Il tourne depuis assez longtemps pour être regardé : le temps d'une autre ressource qu'il appelle se retire alors de son compte.
    pub(crate) fn watched(&self) -> bool {
        self.0.get().from.is_some()
    }

    /// Une autre ressource qu'il appelait a pris ce temps, et ce calcul.
    pub(crate) fn skip(&self, passed: u64, computed: u64) {
        let e = self.0.get();
        self.0.set(Effort { from: e.from.map(|n| n + computed), again: e.again + computed, first: e.first.map(|n| n + passed) });
    }

    /// Faut-il le couper maintenant ? À demander sur son fil ; le temps de calcul ne se lit qu'au premier regard, et une fois l'échéance passée.
    pub(crate) fn verdict(&self, clock: &Clock, deadline: u64, guard: u64) -> Option<Cut> {
        let (now, e) = (clock.micros(), self.0.get());
        if now <= deadline && e.from.is_some() {
            return None;
        }
        let computed = clock.computed();
        let Some(from) = e.from else {
            self.0.set(Effort { from: Some(computed), ..e });
            return None;
        };
        let done = computed.saturating_sub(from);
        // Coupé, il a un pas de calcul pour finir ce qu'il fait ; accroché une garde de plus, il est coupé à chaque point : une boucle qui rattrape la coupure part.
        if computed < e.again && !self.clings(clock, guard) {
            return None;
        }
        let cut = if done >= guard / 5 * 2 {
            Cut::Loop(done)
        } else if now > deadline.saturating_add(guard * 5) {
            Cut::Slow(now.saturating_sub(deadline.saturating_sub(guard)), done)
        } else {
            return None;
        };
        self.0.set(Effort { from: Some(from), again: computed + step(guard).as_micros() as u64, first: e.first.or(Some(now)) });
        Some(cut)
    }

    /// Une garde entière est passée depuis sa première coupure : il s'accroche.
    pub(crate) fn clings(&self, clock: &Clock, guard: u64) -> bool {
        self.0.get().first.is_some_and(|first| clock.micros() > first.saturating_add(guard))
    }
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
                let since = e.saturating_sub(micros_guard).saturating_add(step.as_micros() as u64);
                if e != NOBODY && (clock.guard_follows() || clock.micros() > since) {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Un script qui ne rend jamais la main, regardé d'un pas en un pas : l'heure de sa première coupure, et ce qu'elle dit.
    fn first_cut(clock: &Clock, guard: u64) -> (u64, Cut) {
        let late = Late::default();
        loop {
            clock.advance(step(guard));
            assert!(clock.micros() < guard * 100, "jamais coupé");
            if let Some(cut) = late.verdict(clock, guard, guard) {
                assert_eq!(late.verdict(clock, guard, guard), None, "il a un pas pour finir ce qu'il fait");
                return (clock.micros(), cut);
            }
        }
    }

    #[test]
    fn a_loop_is_cut_on_time_and_a_busy_pc_gives_longer() {
        let guard = 5_000_000;
        let (at, cut) = first_cut(&Clock::from_guard(), guard);
        assert!(at <= guard + 200_000 && matches!(cut, Cut::Loop(done) if done > guard / 10 * 9), "{at} {cut:?}");
        assert!(cut.told(guard, "Wait").starts_with("script interrupted: did not yield within 5000 ms, 5000 of them spent computing (a loop without Wait?)"), "{}", cut.told(guard, "Wait"));
        let (at, cut) = first_cut(&Clock::from_busy_pc(), guard);
        assert!(at > guard * 6 && at < guard * 7 && matches!(cut, Cut::Slow(passed, done) if passed > guard * 6 && done < guard / 5 * 2), "{at} {cut:?}");
        assert!(cut.told(guard, "Wait").contains("too busy"));
    }

    /// Coupé, il a un pas pour finir ; accroché une garde de plus, il est coupé à chaque point, sans que son calcul ait à avancer : un `pcall` ou une coroutine
    /// qui rattrape la coupure en boucle ne tient plus.
    #[test]
    fn who_clings_is_cut_at_every_point() {
        let (clock, late, guard) = (Clock::from_guard(), Late::default(), 1_000_000);
        let pass = |by: u64| clock.advance(Duration::from_micros(by));
        assert_eq!(late.verdict(&clock, guard, guard), None, "son compte commence");
        pass(guard + 1);
        assert!(late.verdict(&clock, guard, guard).is_some());
        assert_eq!(late.verdict(&clock, guard, guard), None, "il a un pas pour finir ce qu'il fait");
        pass(guard + 1);
        for point in 0..5 {
            assert!(late.verdict(&clock, guard, guard).is_some(), "point {point} : il s'échappe");
        }
    }

    /// Chaque entrée compte pour elle-même ; accroché une garde de plus, il se dit ; ce que prend une autre ressource ne lui est pas compté.
    #[test]
    fn each_entry_counts_for_itself() {
        let (clock, late, guard) = (Clock::from_guard(), Late::default(), 1_000_000);
        let pass = |by: u64| clock.advance(Duration::from_micros(by));
        pass(guard + 1);
        assert_eq!(late.verdict(&clock, guard, guard), None, "vu trop tard pour la première fois : rien de compté");
        // Il appelle une autre ressource, qui prend trois gardes : son échéance recule d'autant, et son compte ne bouge pas.
        let (called, computed) = (clock.micros(), clock.computed());
        pass(guard * 3);
        late.skip(clock.micros() - called, clock.computed() - computed);
        let deadline = guard * 4;
        assert_eq!(late.verdict(&clock, deadline, guard), None, "ce n'est pas lui qui a calculé");
        pass(guard / 2);
        assert!(matches!(late.verdict(&clock, deadline, guard), Some(Cut::Loop(done)) if done == guard / 2) && !late.clings(&clock, guard));
        pass(guard + 1);
        assert!(late.clings(&clock, guard));
        // Rappelé par l'autre pendant qu'il attend : un compte neuf, puis le sien revient.
        let before = late.begin();
        assert!(!late.watched() && !late.clings(&clock, guard) && late.verdict(&clock, clock.micros() + guard, guard).is_none());
        late.resume(before);
        assert!(late.watched() && late.clings(&clock, guard));
    }
}
