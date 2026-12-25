//! Les portraits de studio (`CreatePedPortrait`) : la tête et les épaules d'un personnage, sa tenue, fond transparent, 512 sur 512, faits par le jeu en deux à trois secondes.
//! Son studio a huit places d'images, dont deux pour ses héros. S'il n'en trouve pas une libre en finissant un portrait, il n'en fait plus aucun de la partie (mesuré le
//! 25/12/2026). Quatre places à nous donc, toutes ressources comprises, toujours les mêmes numéros, et un portrait à la fois.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use super::Engine;

/// Nos numéros, un par place : redemandé, un numéro remplace son image.
const KEYS: [u32; 4] = [0x4d43_5031, 0x4d43_5032, 0x4d43_5033, 0x4d43_5034];
/// Entre deux portraits, le studio reprend l'image qu'il vient de remplacer.
const REST_US: u64 = 500_000;
const TOO_LONG_US: u64 = 20_000_000;
/// Rendu avant d'être fini : le studio finit, puis sa place se libère.
const NOBODY: u32 = u32::MAX;

#[derive(Clone, Copy, PartialEq)]
enum State {
    Waiting,
    /// Au studio ; l'image qu'avait ce numéro avant.
    Rendering(u64),
    Ready(u64),
    Failed,
}

struct Portrait {
    /// Sa ressource.
    by: u32,
    place: usize,
    ped: i64,
    mood: u8,
    state: State,
    since: u64,
}

#[derive(Default)]
pub(super) struct Portraits {
    last: Cell<i64>,
    rest_until: Cell<u64>,
    /// Par ordre d'arrivée.
    all: RefCell<BTreeMap<i64, Portrait>>,
}

impl Engine {
    /// Prend une place et attend son tour ; rend le numéro du portrait pour les scripts.
    pub(super) fn ask_portrait(&self, resource: u32, ped: i64, mood: u8) -> Result<i64, String> {
        let mut all = self.portraits.all.borrow_mut();
        let place = (0..KEYS.len()).find(|&p| all.values().all(|one| one.place != p));
        let place = place.ok_or("the game holds four portraits at once, all resources together: give one back with DeletePedPortrait")?;
        let id = self.portraits.last.get() + 1;
        self.portraits.last.set(id);
        all.insert(id, Portrait { by: resource, place, ped, mood, state: State::Waiting, since: self.clock.micros() });
        Ok(id)
    }

    /// `None` : pas encore ; sinon son image, ou rien s'il ne se fera pas.
    pub(super) fn portrait(&self, id: i64) -> Option<Option<u64>> {
        match self.portraits.all.borrow().get(&id).map(|one| one.state) {
            Some(State::Waiting | State::Rendering(_)) => None,
            Some(State::Ready(image)) => Some(Some(image)),
            Some(State::Failed) | None => Some(None),
        }
    }

    pub(super) fn leave_portrait(&self, id: i64) {
        let mut all = self.portraits.all.borrow_mut();
        match all.get_mut(&id) {
            Some(one) if matches!(one.state, State::Rendering(_)) => one.by = NOBODY,
            Some(_) => drop(all.remove(&id)),
            None => {}
        }
    }

    /// La ressource s'arrête : ses places se libèrent.
    pub(super) fn forget_portraits(&self, resource: u32) {
        let hers: Vec<i64> = self.portraits.all.borrow().iter().filter(|(_, one)| one.by == resource).map(|(&id, _)| id).collect();
        hers.into_iter().for_each(|id| self.leave_portrait(id));
    }

    /// À chaque image, s'il y en a : celui que fait le studio, ou le suivant.
    pub(super) fn follow_portraits(&self, now: u64) {
        let mut all = self.portraits.all.borrow_mut();
        let Some(host) = self.host.as_deref().filter(|_| !all.is_empty()) else { return };
        let late = |since: u64| now.saturating_sub(since) > TOO_LONG_US;
        if let Some((id, one, before)) = all.iter_mut().find_map(|(&id, one)| if let State::Rendering(before) = one.state { Some((id, one, before)) } else { None }) {
            one.state = match host.portrait(KEYS[one.place]) {
                image if image != 0 && image != before => State::Ready(image),
                _ if late(one.since) => State::Failed,
                _ => return,
            };
            self.portraits.rest_until.set(now + REST_US);
            if one.by == NOBODY {
                all.remove(&id);
            }
            return;
        }
        if now < self.portraits.rest_until.get() {
            return;
        }
        let Some(one) = all.values_mut().find(|one| one.state == State::Waiting) else { return };
        let Some(ped) = self.entities.borrow_mut().reference(one.ped) else {
            one.state = State::Failed;
            return;
        };
        let key = KEYS[one.place];
        let before = host.portrait(key);
        if host.ask_portrait(key, ped, one.mood) {
            (one.state, one.since) = (State::Rendering(before), now);
        } else if late(one.since) {
            one.state = State::Failed;
        }
    }
}
