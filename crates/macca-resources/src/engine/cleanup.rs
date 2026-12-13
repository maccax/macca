//! Le nettoyage de la mémoire des états Luau, piloté par la couche en plus de celui de Luau : à la fin de chaque tick,
//! des pas dans un budget de temps (`client_gc_budget`, `server_gc_budget`), à tour de rôle entre les ressources qui en
//! ont besoin. Chaque pas est compté à sa ressource ; un script ne peut que compter (`collectgarbage`).

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use mlua::state::{GcIncParams, GcMode};
use mlua::{Lua, WeakLua};

/// Le suivi du nettoyage d'une ressource (une génération : un redémarrage en refait un).
pub(crate) struct Tracked {
    /// Le numéro de la ressource (pour le journal et les essais).
    #[allow(dead_code)]
    pub number: u32,
    vm: WeakLua,
    cap: usize,
    cycle_end: Cell<usize>,
    service_last: Cell<u64>,
    queued: Cell<bool>,
    active: Cell<bool>,
    complete_last: Cell<Option<Instant>>,
    /// Le temps passé à nettoyer cette ressource, en microsecondes, depuis sa naissance.
    pub micros: Cell<u64>,
}

impl Tracked {
    /// Après le prélude ; `cap` : celui de l'état (0 : sans plafond).
    pub fn open(lua: &Lua, number: u32, cap: usize) -> Rc<Tracked> {
        lua.gc_set_mode(GcMode::Incremental(GcIncParams::default().goal(200).step_multiplier(200).step_size(1)));
        Rc::new(Tracked {
            number,
            vm: lua.weak(),
            cap,
            cycle_end: Cell::new(lua.used_memory()),
            service_last: Cell::new(0),
            queued: Cell::new(false),
            active: Cell::new(true),
            complete_last: Cell::new(None),
            micros: Cell::new(0),
        })
    }

    /// La ressource est arrêtée : plus de nettoyage piloté (son état part au cimetière).
    pub fn close(&self) {
        self.active.set(false);
    }

    fn pressure(&self, bytes: usize, percent: usize) -> bool {
        self.cap != 0 && bytes as u128 * 100 >= self.cap as u128 * percent as u128
    }
}

#[derive(Default)]
pub(crate) struct Pilot {
    queue: RefCell<VecDeque<Weak<Tracked>>>,
    /// Ce qu'une ressource doit avoir pris depuis la fin de son dernier cycle pour être servie au bout de 64 ticks
    /// (0 : toujours).
    slow_growth: usize,
}

/// Côté serveur : des ressources qui n'allouent rien ne prennent pas le budget à chaque tick.
const SERVER_SLOW_GROWTH: usize = 4 * 1024;

#[derive(Default, Debug)]
pub(crate) struct Summary {
    pub visits: usize,
    pub step: usize,
    pub duration: Duration,
}

impl Pilot {
    /// Le pilote d'un côté.
    pub fn for_data(server: bool) -> Pilot {
        Pilot { slow_growth: if server { SERVER_SLOW_GROWTH } else { 0 }, ..Pilot::default() }
    }

    fn register(&self, tracked: &Rc<Tracked>) {
        if tracked.active.get() && !tracked.queued.replace(true) {
            self.queue.borrow_mut().push_back(Rc::downgrade(tracked));
        }
    }

    /// Après le travail d'une ressource dans un tick (et après son démarrage).
    pub fn observer(&self, tracked: &Rc<Tracked>, tick: u64, bytes: usize) {
        if tracked.queued.get() || !tracked.active.get() {
            return;
        }
        let growth = bytes.saturating_sub(tracked.cycle_end.get());
        if growth >= 16 * 1024
            || tracked.pressure(bytes, 75)
            || (tick.saturating_sub(tracked.service_last.get()) >= 64 && growth >= self.slow_growth)
        {
            self.register(tracked);
        }
    }

    pub fn pending(&self) -> bool {
        !self.queue.borrow().is_empty()
    }

    /// À la fin d'un tick : des pas de nettoyage dans `available`. Hors de toute exécution de script (pile vide).
    pub fn image(&self, tick: u64, available: Duration) -> Summary {
        let mut summary = Summary::default();
        if available.is_zero() || !self.pending() {
            return summary;
        }
        let start = Instant::now();
        while summary.visits < 64 && start.elapsed() < available {
            let Some(weak) = self.queue.borrow_mut().pop_front() else { break };
            summary.visits += 1;
            let Some(tracked) = weak.upgrade() else { continue };
            tracked.queued.set(false);
            if !tracked.active.get() {
                continue;
            }
            let Some(vm) = tracked.vm.try_upgrade() else { continue };
            let weight = if tracked.pressure(vm.used_memory(), 75) { 2 } else { 1 };
            let mut keep_going = true;
            for rank in 0..weight {
                if start.elapsed() >= available {
                    if rank == 0 {
                        // Pas commencé : la ressource reste en tête pour le tick suivant.
                        tracked.queued.set(true);
                        self.queue.borrow_mut().push_front(Rc::downgrade(&tracked));
                        keep_going = false;
                    }
                    break;
                }
                let t = Instant::now();
                let result = vm.gc_step();
                tracked.micros.set(tracked.micros.get() + t.elapsed().as_micros() as u64);
                summary.step += 1;
                tracked.service_last.set(tick);
                match result {
                    Ok(false) => {}
                    Ok(true) => {
                        // Un cycle fini : sous forte pression, un nettoyage complet, au plus toutes les 5 s.
                        let bytes = vm.used_memory();
                        tracked.cycle_end.set(bytes);
                        if tracked.pressure(bytes, 90)
                            && tracked.complete_last.get().is_none_or(|d| d.elapsed() >= Duration::from_secs(5))
                        {
                            tracked.complete_last.set(Some(Instant::now()));
                            let t = Instant::now();
                            let _ = vm.gc_collect();
                            tracked.micros.set(tracked.micros.get() + t.elapsed().as_micros() as u64);
                            tracked.cycle_end.set(vm.used_memory());
                        }
                        keep_going = false;
                        break;
                    }
                    Err(_) => {
                        tracked.close();
                        keep_going = false;
                        break;
                    }
                }
            }
            if keep_going {
                self.register(&tracked);
            }
        }
        summary.duration = start.elapsed();
        summary
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_advance_and_forgets_resources_stopped() {
        let p = Pilot::default();
        let vms: Vec<Lua> = (0..9).map(|_| Lua::new()).collect();
        let tracked: Vec<Rc<Tracked>> = vms
            .iter()
            .enumerate()
            .map(|(i, vm)| {
                let s = Tracked::open(vm, i as u32, 0);
                p.observer(&s, 64, vm.used_memory());
                s
            })
            .collect();
        tracked[1].close();
        // Sans budget : rien.
        assert_eq!(p.image(64, Duration::ZERO).step, 0);
        let mut rounds = 0;
        while p.pending() && rounds < 10_000 {
            p.image(65 + rounds, Duration::from_micros(250));
            rounds += 1;
        }
        assert!(!p.pending());
        // La ressource arrêtée n'a jamais été servie ; les autres, oui.
        assert_eq!(tracked[1].micros.get(), 0);
        assert!(tracked.iter().enumerate().filter(|(i, _)| *i != 1).all(|(_, s)| s.service_last.get() > 0));
    }

    /// Une ressource qui a pris 4 Kio depuis la fin de son dernier cycle, elle, est servie.
    #[test]
    fn side_server_resource_takes_nothing_is_not_served() {
        let vm = Lua::new();
        let (client, server) = (Pilot::for_data(false), Pilot::for_data(true));
        let s = Tracked::open(&vm, 1, 0);
        let bytes = s.cycle_end.get();
        server.observer(&s, 64, bytes + 1024);
        assert!(!server.pending());
        client.observer(&s, 64, bytes);
        assert!(client.pending());
        let t = Tracked::open(&vm, 2, 0);
        server.observer(&t, 64, t.cycle_end.get() + 4096);
        assert!(server.pending());
    }
}
