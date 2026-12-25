//! Les portes qu'un script verrouille ou tient ouvertes. Au serveur, un état que reçoivent tous les joueurs, même ceux qui arrivent après ; chez un joueur, pour lui
//! seul. Le jeu n'a qu'un nombre fixe de places pour les portes : chacun n'en prend que pour celles qui l'entourent, et les rend en s'éloignant.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::rc::Rc;

use super::Engine;
use super::flow::By;
use crate::host::Host;
use crate::models::{self, Door};
use crate::natives;
use crate::value::ScriptValue;

/// Le nom de leur état (`GetStateBagValue('doors', '0001776e')`).
const BAG: &str = "doors";
const EVERY_US: u64 = 250_000;
/// Une porte se règle avant qu'on la voie, et se rend un peu plus loin : au bord, rien ne se répète.
const NEAR_M: f32 = 120.0;
const FAR_M: f32 = 160.0;
/// Le jeu change aussi ses portes (une mission, l'état de la carte) : ce qu'elles sont se relit.
const AGAIN_US: u64 = 1_000_000;
/// Devant le joueur, une porte ouverte se referme avant de se verrouiller : le verrou la fait claquer d'un coup.
const CLOSING_US: u64 = 3_000_000;

/// Ce qu'un script veut d'une porte.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Wish {
    Locked,
    Unlocked,
    /// Ouverte de tant : 1 en grand, −1 en grand de l'autre côté, 0 fermée.
    Open(f32),
}

impl Wish {
    fn read(value: &ScriptValue) -> Option<Wish> {
        match *value {
            ScriptValue::Boolean(locked) => Some(if locked { Wish::Locked } else { Wish::Unlocked }),
            ScriptValue::Integer(ratio) => Some(Wish::Open(ratio as f32)),
            ScriptValue::Float(ratio) => Some(Wish::Open(ratio as f32)),
            _ => None,
        }
    }

    fn value(self) -> ScriptValue {
        match self {
            Wish::Locked => ScriptValue::Boolean(true),
            Wish::Unlocked => ScriptValue::Boolean(false),
            Wish::Open(ratio) => ScriptValue::Float(ratio.into()),
        }
    }
}

/// Une porte qui tient une place du jeu.
struct Held {
    id: u64,
    /// Verrouillée par le jeu avant nous : elle le redevient quand elle lui revient.
    by_game: Option<bool>,
    done: Option<Wish>,
    again_us: u64,
    closing_us: Option<u64>,
}

/// Une porte réglée : sa place, et la ressource de ce côté qui l'a demandé (0 : le serveur).
#[derive(Clone, Copy)]
struct Asked {
    wish: Wish,
    at: [f32; 3],
    by: u32,
}

#[derive(Default)]
pub(super) struct Doors {
    next: Cell<u64>,
    /// Ce qu'en veulent les ressources de ce côté.
    asked: RefCell<HashMap<u32, Asked>>,
    /// Chez un joueur, ce qu'en veut le serveur : tenu à jour à chaque changement, un serveur peut les verrouiller toutes.
    shared: RefCell<HashMap<u32, Asked>>,
    held: RefCell<HashMap<u32, Held>>,
    /// Plus de place : dit une fois.
    full: Cell<bool>,
}

fn key(door: u32) -> String {
    format!("{door:08x}")
}

fn known(door: u32) -> Result<&'static Door, String> {
    models::door(door).ok_or_else(|| format!("{door:#010x} is not a door of the game: GetDoors gives the doors around a place"))
}

fn near(here: Option<[f32; 3]>, at: [f32; 3], limit: f32) -> bool {
    here.is_some_and(|here| (0..3).map(|i| (here[i] - at[i]).powi(2)).sum::<f32>() <= limit * limit)
}

impl Engine {
    /// Règle une porte, et l'autre battant de la même entrée, sauf si elle est demandée seule. `None` : elle revient au jeu.
    pub(super) fn set_door(self: &Rc<Self>, by: By, resource: u32, door: u32, wish: Option<Wish>, alone: bool) -> Result<(), String> {
        let first = known(door)?;
        if first.at.is_none() {
            return Err(format!("{door:#010x}: the place of this door is not known yet, so nobody can tell which players are near it"));
        }
        let other = first.pair.filter(|_| !alone).and_then(models::door);
        for (door, at) in std::iter::once(first).chain(other).filter_map(|d| Some((d.hash, d.at?))) {
            if self.server() {
                self.write_bag(by, BAG, &key(door), wish.map_or(ScriptValue::Nil, Wish::value), true)?;
            }
            let mut asked = self.doors.asked.borrow_mut();
            match wish {
                Some(wish) => asked.insert(door, Asked { wish, at, by: resource }),
                None => asked.remove(&door),
            };
        }
        self.doors.next.set(0);
        Ok(())
    }

    /// Un état change : chez un joueur, ce que le serveur veut d'une porte.
    pub(super) fn note_door(&self, bag: &str, key: &str, value: &ScriptValue) {
        if bag != BAG || self.server() {
            return;
        }
        let Some((door, at)) = u32::from_str_radix(key, 16).ok().and_then(|door| Some((door, models::door(door)?.at?))) else { return };
        let mut shared = self.doors.shared.borrow_mut();
        match Wish::read(value) {
            Some(wish) => shared.insert(door, Asked { wish, at, by: 0 }),
            None => shared.remove(&door),
        };
        self.doors.next.set(0);
    }

    /// Ce que les scripts en veulent : ceux de ce joueur d'abord, puis le serveur.
    fn door_wish(&self, door: u32) -> Option<Wish> {
        let own = self.doors.asked.borrow().get(&door).copied();
        own.or_else(|| self.doors.shared.borrow().get(&door).copied()).map(|a| a.wish)
    }

    /// Verrouillée par un script ; à défaut, chez un joueur, ce que le jeu dit d'une porte près de lui.
    pub(super) fn door_locked(&self, door: u32) -> Result<bool, String> {
        let at = known(door)?.at;
        if let Some(wish) = self.door_wish(door) {
            return Ok(wish == Wish::Locked);
        }
        let Some(host) = self.host.as_deref().filter(|h| !self.server() && at.is_some_and(|at| near(h.player_coords(), at, NEAR_M))) else { return Ok(false) };
        let Some(id) = ask(host, door) else { return Ok(false) };
        let locked = host.door_state(id).is_some_and(|(locked, _)| locked);
        leave(host, door, id);
        Ok(locked)
    }

    /// La ressource s'arrête : ses portes reviennent au jeu.
    pub(super) fn forget_doors(self: &Rc<Self>, resource: u32) {
        let hers: Vec<u32> = self.doors.asked.borrow().iter().filter(|(_, a)| a.by == resource).map(|(&door, _)| door).collect();
        for door in hers {
            let _ = self.set_door(By::Macca, resource, door, None, true);
        }
    }

    /// Le client s'arrête : le jeu les reprend toutes.
    pub(super) fn leave_doors(&self) {
        if let Some(host) = self.host.as_deref() {
            self.doors.held.borrow_mut().drain().for_each(|(door, held)| held.give_back(host, door));
        }
    }

    /// Quatre fois par seconde, chez un joueur : celles qui l'entourent prennent leur réglage, les autres rendent leur place.
    pub(super) fn follow_doors(&self, now: u64) {
        let Some(host) = self.host.as_deref().filter(|_| !self.server() && now >= self.doors.next.get()) else { return };
        self.doors.next.set(now + EVERY_US);
        let (asked, shared, mut held) = (self.doors.asked.borrow(), self.doors.shared.borrow(), self.doors.held.borrow_mut());
        if asked.is_empty() && shared.is_empty() && held.is_empty() {
            return;
        }
        let here = host.player_coords();
        let wanted = |door: u32| asked.get(&door).or_else(|| shared.get(&door));
        let gone: Vec<u32> = held.keys().copied().filter(|&door| !wanted(door).is_some_and(|a| near(here, a.at, FAR_M))).collect();
        for door in gone {
            if let Some(old) = held.remove(&door) {
                old.give_back(host, door);
            }
        }
        // Celles du serveur qu'un script d'ici règle aussi passent par lui.
        let all = asked.iter().chain(shared.iter().filter(|(door, _)| !asked.contains_key(door)));
        for (&door, &Asked { wish, at, .. }) in all {
            let held = match held.entry(door) {
                Entry::Occupied(held) => held.into_mut(),
                Entry::Vacant(place) if near(here, at, NEAR_M) => {
                    let Some(id) = ask(host, door) else {
                        if !self.doors.full.replace(true) {
                            self.output.alert(&format!("doors: no place left in the game for {door:#010x}: too many doors are locked or held open around this player"));
                        }
                        continue;
                    };
                    place.insert(Held { id, by_game: None, done: None, again_us: 0, closing_us: None })
                }
                Entry::Vacant(_) => continue,
            };
            held.settle(host, wish, now);
        }
    }
}

/// Lui prend une place du jeu, s'il en reste une.
fn ask(host: &dyn Host, door: u32) -> Option<u64> {
    natives::take_door(host, door).then(|| host.ask_door(door)).flatten()
}

fn leave(host: &dyn Host, door: u32, id: u64) {
    host.leave_door(id);
    natives::return_door(door, id);
}

impl Held {
    /// Met la porte comme le script la veut. Son objet n'est pas toujours là : elle attend, et se règle de nouveau à son retour.
    fn settle(&mut self, host: &dyn Host, wish: Wish, now: u64) {
        let Some((locked, closed)) = host.door_state(self.id) else {
            self.done = None;
            return;
        };
        self.by_game.get_or_insert(locked);
        let (changed, unseen) = (self.done != Some(wish), self.done.is_none());
        if !changed && now < self.again_us {
            return;
        }
        self.again_us = now + AGAIN_US;
        match wish {
            Wish::Locked if changed || !locked => {
                if !closed && !unseen {
                    let since = *self.closing_us.get_or_insert_with(|| {
                        host.open_door(self.id, 0.0, false);
                        now
                    });
                    if now < since + CLOSING_US {
                        self.again_us = now;
                        return;
                    }
                }
                self.closing_us = None;
                host.lock_door(self.id, true);
            }
            Wish::Unlocked if changed || locked => host.lock_door(self.id, false),
            // Une porte verrouillée ne s'ouvre pas : libre d'abord.
            Wish::Open(ratio) if changed || locked => {
                host.lock_door(self.id, false);
                host.open_door(self.id, ratio, unseen);
            }
            _ => {}
        }
        self.done = Some(wish);
    }

    /// Comme le jeu l'avait, puis sa place.
    fn give_back(self, host: &dyn Host, door: u32) {
        if let Some(wish) = self.done {
            if matches!(wish, Wish::Open(ratio) if ratio != 0.0) {
                host.open_door(self.id, 0.0, false);
            }
            host.lock_door(self.id, self.by_game == Some(true));
        }
        leave(host, door, self.id);
    }
}
