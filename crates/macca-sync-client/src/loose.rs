//! Les objets du décor qu'un joueur déplace (une bouteille prise sur une table), et les armes qui tombent : chez les autres,
//! l'original quitte sa place, la copie tenue vient de [`super::held`], puis elle vole et se pose là où son joueur l'a laissée.
//! Celui qui l'a prise suit l'objet de son jeu ; le serveur garde où il est pour ceux qui arrivent. Une arme au sol se ramasse
//! partout ; le premier l'a, le serveur le dit au second. Sur un fil de script.

use std::collections::HashMap;
use std::sync::OnceLock;

use macca_sync::{EntityMessage, NetId, WeaponBuild, loose};

use super::flights::{Flight, Place};
use super::game::{self, Ref};

/// Un objet pris doit arriver en main dans ce temps.
const REACH_MS: u64 = 5000;
/// Lâché : sa place part toutes les SAY_MS ; immobile depuis STILL_MS, il est posé ; au plus LONGEST_MS.
const SAY_MS: u64 = 50;
const STILL_MS: u64 = 400;
const STILL_M: f32 = 0.01;
const LONGEST_MS: u64 = 15_000;
/// L'original quitte sa place quand la copie est en main, ou après ce temps.
const SWAP_MS: u64 = 1500;
/// Le décor remet l'original quand on revient dans sa zone : ses places sont revues à ce rythme, à cette distance de moi ; une demande
/// sans suite est refaite après PIN_MS.
const CHECK_MS: u64 = 1500;
const WAIT_MS: u64 = 100;
const PIN_MS: u64 = 10_000;
const NEAR_M: f32 = 90.0;
const FAR_M: f32 = 130.0;
const ITEMS_MAX: usize = 256;
/// Une arme qui disparaît à cette distance de moi, c'est moi qui l'ai prise.
const TAKE_M: f32 = 3.5;

/// À cette distance de sa place d'origine, l'original est bien celui-là (`MACCA_LOOSE_REACH` pour le miroir, dont la place est décalée).
fn reach() -> f32 {
    static REACH: OnceLock<f32> = OnceLock::new();
    *REACH.get_or_init(|| std::env::var("MACCA_LOOSE_REACH").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0.12))
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}

/// La même chez tous : son modèle et sa place dans la carte, au centimètre.
fn key_of(model: u64, at: [f32; 3]) -> u64 {
    at.iter().fold(model ^ 0x9e37_79b9_7f4a_7c15, |k, v| (k.rotate_left(17) ^ (v * 100.0).round() as i64 as u64).wrapping_mul(0xff51_afd7_ed55_8ccd))
}

/// Un objet que j'ai pris ou que je viens de lâcher.
struct Hand {
    key: u64,
    object: Ref,
    model: u64,
    from: [f32; 3],
    /// Il est passé par ma main.
    held: bool,
    since_ms: u64,
    /// Lâché : la dernière place dite et quand ; immobile depuis.
    said: Option<([f32; 3], u64)>,
    still_ms: u64,
}

struct Item {
    model: u64,
    from: [f32; 3],
    by: NetId,
    state: u8,
    /// Dates communes du dernier mouvement et de la première image du lâcher.
    event_ms: Option<u64>,
    release: Option<Release>,
    since_ms: u64,
    /// L'objet de mon jeu, quand c'est moi qui l'ai déplacé.
    own: Option<Ref>,
    copy: Option<Flight>,
    rest: Option<(u64, Place)>,
    /// L'original, demandé à la carte puis ôté de sa place.
    pin: Option<(u32, u64)>,
    hidden: Option<Ref>,
    check_ms: u64,
    /// Une arme tombée, telle qu'elle est montée ; en avais-je déjà une pareille ? Le jeu l'a retirée d'ici.
    build: Option<WeaponBuild>,
    had: bool,
    expired: bool,
}

#[derive(Default)]
pub struct Loose {
    hands: Vec<Hand>,
    items: HashMap<u64, Item>,
}

/// À qui est un personnage : à moi (moi, ou un passant que je simule pour les autres), la copie de celui d'un autre, ou à personne.
pub enum Whose {
    Mine,
    Copy,
    Nobody,
}

/// Un seul lâcher d'un objet du décor. La clé survit à une reprise, la date change.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Release {
    pub(super) key: u64,
    pub(super) model: u64,
    pub(super) at_ms: u64,
}

/// Le décor et les mains se passent l'unique référence locale.
pub trait Holders {
    fn take(&mut self, by: NetId, release: Release) -> Option<Ref>;
    fn restore(&mut self, by: NetId, release: Release, object: Ref, now_ms: u64) -> bool;
    fn holds(&self, by: NetId, model: u64) -> bool;
    /// L'heure que montre sa marionnette.
    fn shown(&self, by: NetId) -> u64;
}

impl Loose {
    /// Les copies et les trajectoires viennent de la scène quittée. Les originaux du jeu restent à lui.
    pub fn leave_instance(&mut self) {
        self.hands.clear();
        for (_, mut item) in self.items.drain() {
            item.back();
        }
    }

    /// À chaque passage : ce que deviennent les objets que je prends, et les armes qui tombent de moi ou de mes passants (`whose`).
    pub fn tell(&mut self, me: Ref, whose: &dyn Fn(Ref) -> Whose, common_ms: u64, now_ms: u64) -> Vec<EntityMessage> {
        for (object, at) in super::grab::taken() {
            let Some(model) = game::model(object).filter(|_| self.hands.len() < 4) else { continue };
            // Déjà déplacé (une copie posée, ou celui que j'avais laissé) : c'est toujours le même.
            let known = self.items.iter().find(|(_, i)| i.own == Some(object) || i.copy.as_ref().and_then(Flight::entity) == Some(object)).map(|(&k, i)| (k, i.from));
            let (key, from) = known.unwrap_or_else(|| (key_of(model, at), at));
            tracing::info!(target: "macca_bridge", "décor : je prends {model:x} en {at:.2?} (clé {key:x})");
            self.hands.retain(|h| h.object != object);
            self.hands.push(Hand { key, object, model, from, held: false, since_ms: now_ms, said: None, still_ms: now_ms });
        }
        let mut out = Vec::new();
        for (ped, object) in super::drops::dropped() {
            match whose(ped) {
                Whose::Copy => game::delete_object(object),
                Whose::Nobody => {}
                Whose::Mine => {
                    let (Some(build), Some(at)) = (game::weapon::of_object(object), game::coords(object)) else { continue };
                    let key = key_of(common_ms ^ u64::from(build.weapon) << 32, at);
                    tracing::info!(target: "macca_bridge", "décor : l'arme {:#x} tombe en {at:.2?}, {} pièces", build.weapon, build.parts().len());
                    out.push(EntityMessage::Dropped { ped: NetId::NONE, key, build, time_ms: common_ms as u32, at });
                    let model = u64::from(build.weapon);
                    self.items.insert(key, Item { build: Some(build), own: Some(object), state: loose::MOVING, since_ms: now_ms, ..Item::new(model, at) });
                    self.hands.push(Hand { key, object, model, from: at, held: true, since_ms: now_ms, said: None, still_ms: now_ms });
                }
            }
        }
        self.pick_up(me, common_ms, now_ms, &mut out);
        let items = &mut self.items;
        self.hands.retain_mut(|h| {
            // Une arme : sa prise est l'affaire de [`Loose::pick_up`].
            let armed = items.get(&h.key).is_some_and(|i| i.build.is_some());
            if armed && items.get(&h.key).is_none_or(|i| i.own.is_none()) {
                return false;
            }
            let mut say = |state: u8, p: Place| {
                out.push(EntityMessage::Loose { ped: NetId::NONE, key: h.key, model: h.model, from: h.from, state, time_ms: common_ms as u32, at: p.at, turn: p.turn.map(|a| (a * 1000.0).round() as i16) });
                if items.len() < ITEMS_MAX || items.contains_key(&h.key) {
                    let item = items.entry(h.key).or_insert_with(|| Item::new(h.model, h.from));
                    (item.by, item.state, item.since_ms) = (NetId::NONE, state, now_ms);
                    (item.event_ms, item.release) = (None, None);
                    item.own = Some(h.object);
                    item.copy = None;
                    item.rest = (state == loose::REST).then_some((common_ms, p));
                }
            };
            let place = || Some(Place { model: h.model, at: game::coords(h.object)?, turn: game::rotation(h.object)? });
            if !armed && game::attached_to(h.object) == Some(me) {
                if !h.held || h.said.is_some() {
                    (h.held, h.said) = (true, None);
                    if let Some(p) = place() {
                        say(loose::HELD, p);
                        tracing::info!(target: "macca_bridge", "décor : {:x} est en main", h.model);
                    }
                }
                return true;
            }
            if !h.held {
                return now_ms < h.since_ms + REACH_MS && game::exists(h.object);
            }
            let gone = Place { model: h.model, at: h.said.map_or(h.from, |s| s.0), turn: [0.0; 3] };
            let Some(p) = game::exists(h.object).then(place).flatten().filter(|p| p.at != [0.0; 3]) else {
                say(loose::GONE, gone);
                tracing::info!(target: "macca_bridge", "décor : {:x} n'existe plus", h.model);
                return false;
            };
            let Some((was, at_ms)) = h.said else {
                say(loose::MOVING, p);
                (h.said, h.since_ms, h.still_ms) = (Some((p.at, now_ms)), now_ms, now_ms);
                return true;
            };
            if distance(was, p.at) > STILL_M {
                h.still_ms = now_ms;
                if now_ms >= at_ms + SAY_MS {
                    say(loose::MOVING, p);
                    h.said = Some((p.at, now_ms));
                }
            }
            if now_ms >= h.still_ms + STILL_MS || now_ms >= h.since_ms + LONGEST_MS {
                say(loose::REST, p);
                tracing::info!(target: "macca_bridge", "décor : {:x} est posé en {:.2?}", h.model, p.at);
                return false;
            }
            true
        });
        out
    }

    /// Les armes au sol près de moi : celle qui disparaît, ou passe dans ma main, je viens de la prendre. Plus loin, le jeu l'a retirée.
    fn pick_up(&mut self, me: Ref, common_ms: u64, now_ms: u64, out: &mut Vec<EntityMessage>) {
        if self.items.values().all(|i| i.build.is_none()) {
            return;
        }
        let Some(here) = game::coords(me) else { return };
        for (&key, item) in &mut self.items {
            let Some(build) = item.build.filter(|_| matches!(item.state, loose::MOVING | loose::REST) && !item.expired) else { continue };
            let Some(o) = item.own.or_else(|| item.copy.as_ref().and_then(Flight::entity)) else { continue };
            let at = item.rest.map_or(item.from, |(_, p)| p.at);
            let near = distance(here, at) < TAKE_M;
            if !near && now_ms < item.check_ms {
                continue;
            }
            item.check_ms = now_ms + CHECK_MS;
            let mine = game::attached_to(o) == Some(me);
            if game::exists(o) && !mine {
                if near {
                    item.had = game::has_weapon(me, build.weapon);
                }
                continue;
            }
            if let Some(copy) = &mut item.copy {
                copy.forget();
            }
            (item.copy, item.own, item.expired) = (None, None, true);
            if near {
                item.state = loose::GONE;
                tracing::info!(target: "macca_bridge", "décor : je ramasse l'arme {:#x} (clé {key:x}), j'en avais déjà une : {}", build.weapon, item.had);
                out.push(EntityMessage::Loose { ped: NetId::NONE, key, model: item.model, from: item.from, state: loose::TAKEN, time_ms: common_ms as u32, at, turn: [0; 3] });
            }
        }
    }

    /// Une arme tombe chez un autre joueur.
    pub fn dropped(&mut self, ped: NetId, key: u64, build: WeaponBuild, at_ms: u64, at: [f32; 3], now_ms: u64) {
        if self.items.len() >= ITEMS_MAX || self.items.contains_key(&key) {
            return;
        }
        tracing::info!(target: "macca_bridge", "décor : {ped:?} : son arme {:#x} tombe en {at:.2?}", build.weapon);
        let mut item = Item { build: Some(build), by: ped, state: loose::MOVING, since_ms: now_ms, ..Item::new(u64::from(build.weapon), at) };
        let mut copy = item.new_copy();
        copy.arrived(at_ms, Place { model: item.model, at, turn: [0.0; 3] });
        item.copy = Some(copy);
        self.items.insert(key, item);
    }

    /// Un autre l'a eue avant moi : elle quitte ma main, sauf si j'en avais déjà une pareille.
    fn lost(&mut self, me: Ref, key: u64) {
        let Some(item) = self.items.remove(&key) else { return };
        let Some(build) = item.build.filter(|_| !item.had) else { return };
        if game::held_weapon(me) == Some(build.weapon)
            && let Some(guid) = game::weapon_guid(me)
        {
            game::remove_weapon(me, &guid);
            tracing::info!(target: "macca_bridge", "décor : l'arme {:#x} avait déjà été prise : rendue", build.weapon);
        }
    }

    /// Ce que fait un autre joueur d'un objet (`at_ms` : l'heure commune).
    #[allow(clippy::too_many_arguments)]
    pub fn arrived(&mut self, ped: NetId, key: u64, from: [f32; 3], state: u8, at_ms: u64, p: Place, now_ms: u64) {
        if state == loose::BACK {
            if let Some(mut item) = self.items.remove(&key) {
                item.back();
            }
            return;
        }
        if state == loose::LOST {
            return game::player_ped().into_iter().for_each(|me| self.lost(me, key));
        }
        if self.items.len() >= ITEMS_MAX && !self.items.contains_key(&key) {
            return;
        }
        let item = self.items.entry(key).or_insert_with(|| Item::new(p.model, from));
        if item.build.is_none() {
            if ped == item.by && matches!(state, loose::HELD | loose::MOVING)
                && item.event_ms.is_some_and(|last| at_ms <= last)
            {
                return;
            }
            if item.by != ped || p.model != item.model || !matches!(state, loose::HELD | loose::MOVING) {
                item.release = None;
            }
            if state == loose::MOVING && item.state != loose::MOVING && p.model == item.model {
                item.release = Some(Release { key, model: item.model, at_ms });
            }
            item.event_ms = Some(at_ms);
        }
        if let Some(own) = item.own.take() {
            // Pris là où je l'avais laissé : le mien disparaît, sa copie le remplace.
            self.hands.retain(|h| h.object != own);
            if game::exists(own) {
                if item.build.is_some() { game::delete_object(own) } else { game::show_object(own, false) }
            }
        }
        (item.by, item.since_ms, item.check_ms) = (ped, now_ms, 0);
        match state {
            loose::HELD => item.rest = None,
            loose::MOVING => {
                // Repris puis relâché : une nouvelle course.
                if item.state != loose::MOVING && let Some(mut old) = item.copy.take() {
                    old.remove();
                }
                let new = item.new_copy();
                item.copy.get_or_insert(new).arrived(at_ms, p);
                item.rest = None;
            }
            loose::REST => {
                item.rest = Some((at_ms, p));
                if let Some(copy) = &mut item.copy {
                    copy.arrived(at_ms, p);
                    copy.settle(at_ms, p);
                }
            }
            _ => {
                item.rest = None;
                if let Some(copy) = &mut item.copy {
                    copy.arrived(at_ms, Place { model: 0, ..p });
                }
            }
        }
        if state != loose::MOVING {
            tracing::info!(target: "macca_bridge", "décor : {ped:?} : {:x} {} (clé {key:x})", item.model, ["en main", "lâché", "posé", "disparu"].get(usize::from(state)).unwrap_or(&"?"));
        }
        item.state = state;
    }

    /// À chaque passage, `me` : où je suis.
    pub fn follow(&mut self, me: [f32; 3], holders: &mut dyn Holders, now_ms: u64) {
        if self.items.is_empty() {
            return;
        }
        for item in self.items.values_mut() {
            let swapped = item.state != loose::HELD || now_ms >= item.since_ms + SWAP_MS || holders.holds(item.by, item.model);
            if item.state == loose::HELD && swapped && let Some(mut copy) = item.copy.take() {
                copy.remove();
            }
            // Posé : sa copie n'existe que près de moi.
            if let Some((at_ms, p)) = item.rest.filter(|_| item.own.is_none() && !item.expired) {
                let away = distance(me, p.at);
                if item.copy.is_none() && away < NEAR_M {
                    let mut copy = item.new_copy();
                    copy.arrived(at_ms, p);
                    copy.settle(at_ms, p);
                    item.copy = Some(copy);
                } else if away > FAR_M && let Some(mut copy) = item.copy.take() {
                    copy.remove();
                }
            }
            item.exchange(holders, now_ms);
            if let Some(copy) = &mut item.copy && !copy.update(holders.shown(item.by)) {
                item.copy = None;
            }
            if item.build.is_none() && now_ms >= item.check_ms && swapped {
                item.check_ms = now_ms + CHECK_MS;
                if item.own.is_some_and(|o| !game::exists(o)) {
                    item.own = None;
                }
                item.clear_place(me, now_ms);
            }
        }
    }
}

impl Item {
    fn exchange(&mut self, holders: &mut dyn Holders, now_ms: u64) {
        let (Some(copy), Some(release)) = (&mut self.copy, self.release) else { return };
        if self.state == loose::MOVING && copy.wants_object()
            && let Some(o) = holders.take(self.by, release) {
            copy.hand_over(o);
        } else if self.state == loose::HELD && let Some(at) = self.event_ms {
            let shown = holders.shown(self.by);
            if shown < at { return; }
            // Une reprise entre deux lectures des mains peut n'être dite que
            // par le décor. Ni une autre copie ni une ancienne prise ne suffit.
            self.release = None;
            if at > release.at_ms && at - release.at_ms <= SWAP_MS && shown - at <= SWAP_MS
                && now_ms.saturating_sub(self.since_ms) < SWAP_MS
                && let Some(o) = copy.entity()
                && holders.restore(self.by, release, o, now_ms)
            {
                copy.forget();
                self.copy = None;
            }
        }
    }

    fn new(model: u64, from: [f32; 3]) -> Item {
        Item { model, from, by: NetId::NONE, state: loose::HELD, event_ms: None, release: None, since_ms: 0, own: None, copy: None, rest: None, pin: None, hidden: None, check_ms: 0, build: None, had: false, expired: false }
    }

    fn new_copy(&self) -> Flight {
        self.build.map_or_else(|| Flight::new(self.model), Flight::weapon)
    }

    /// Son original, revenu ou encore là, quitte sa place d'origine.
    fn clear_place(&mut self, me: [f32; 3], now_ms: u64) {
        let away = distance(me, self.from);
        match self.pin {
            Some((pin, _)) if away > FAR_M => {
                game::unpin(pin);
                (self.pin, self.hidden) = (None, None);
            }
            None if away < NEAR_M => {
                self.pin = game::pin(self.model, self.from).map(|p| (p, now_ms));
                self.check_ms = now_ms + WAIT_MS;
            }
            Some((pin, since_ms)) => match game::pinned(pin) {
                Some(o) if self.hidden != Some(o) && self.own != Some(o) => {
                    let off = game::coords(o).map_or(f32::MAX, |at| distance(at, self.from));
                    if off <= reach() {
                        game::show_object(o, false);
                        tracing::info!(target: "macca_bridge", "décor : {:x} quitte sa place ({off:.2} m d'elle)", self.model);
                    }
                    self.hidden = Some(o);
                }
                Some(_) => {}
                None if now_ms >= since_ms + PIN_MS => {
                    game::unpin(pin);
                    (self.pin, self.hidden) = (None, None);
                }
                None => self.check_ms = now_ms + WAIT_MS,
            },
            None => {}
        }
    }

    /// Le serveur l'oublie : l'original revient.
    fn back(&mut self) {
        if let Some(mut copy) = self.copy.take() {
            copy.remove();
        }
        if let Some(o) = self.hidden.take().filter(|&o| game::exists(o)) {
            game::show_object(o, true);
        }
        if let Some((pin, _)) = self.pin.take() {
            game::unpin(pin);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{held::phone_and_other_prop, puppet::Puppet};

    const PLAYER: NetId = NetId { index: 8, generation: 2 };
    const BOTTLE: Place = Place { model: 7, at: [1.0; 3], turn: [0.0; 3] };

    struct Hands {
        puppet: Puppet,
        shown: u64,
    }

    impl Hands {
        fn new() -> Self {
            let mut puppet = Puppet::new(1);
            *puppet.test_props() = phone_and_other_prop(true);
            Self { puppet, shown: 100 }
        }
    }

    impl Holders for Hands {
        fn take(&mut self, by: NetId, release: Release) -> Option<Ref> {
            assert_eq!(by, PLAYER);
            self.puppet.give(release)
        }
        fn restore(&mut self, by: NetId, release: Release, object: Ref, now_ms: u64) -> bool {
            assert_eq!(by, PLAYER);
            self.puppet.restore_held(release, object, now_ms)
        }
        fn holds(&self, by: NetId, model: u64) -> bool {
            by == PLAYER && self.puppet.holds(model)
        }
        fn shown(&self, _: NetId) -> u64 { self.shown }
    }

    #[test]
    fn quick_retake_returns_one_bottle_without_an_intermediate_held_snapshot() {
        let mut scene = Loose::default();
        let mut hands = Hands::new();
        scene.arrived(PLAYER, 42, BOTTLE.at, loose::HELD, 100, BOTTLE, 100);
        scene.arrived(PLAYER, 42, BOTTLE.at, loose::MOVING, 130, BOTTLE, 130);
        hands.shown = 130;
        let item = scene.items.get_mut(&42).unwrap();
        item.exchange(&mut hands, 130);
        assert_eq!(item.copy.as_ref().and_then(Flight::entity), Some([3, 4]));
        assert!(!hands.holds(PLAYER, 7));
        // Les deux lectures des attaches à 100 et 200 ms sont identiques.
        // Seul le décor connaît cette reprise effective à 165 ms.
        scene.arrived(PLAYER, 42, BOTTLE.at, loose::HELD, 165, BOTTLE, 165);
        let item = scene.items.get_mut(&42).unwrap();
        hands.shown = 164;
        item.exchange(&mut hands, 200);
        assert!(!hands.holds(PLAYER, 7));
        hands.shown = 165;
        item.exchange(&mut hands, 201);
        assert!(hands.holds(PLAYER, 7), "la bouteille revient à la main");
        assert!(item.copy.is_none());
        hands.shown += SWAP_MS;
        item.exchange(&mut hands, 201 + SWAP_MS);
        let next = Release { key: 42, model: 7, at_ms: 2000 };
        assert_eq!(hands.puppet.give(next), Some([3, 4]));
        assert_eq!(hands.puppet.give(next), None);
    }

    #[test]
    fn quick_retake_rejects_an_old_or_different_owner_even_if_the_slot_is_reused() {
        let mut scene = Loose::default();
        let mut hands = Hands::new();
        scene.arrived(PLAYER, 42, BOTTLE.at, loose::HELD, 100, BOTTLE, 100);
        scene.arrived(PLAYER, 42, BOTTLE.at, loose::MOVING, 130, BOTTLE, 130);
        scene.items.get_mut(&42).unwrap().exchange(&mut hands, 130);
        hands.shown = 300;
        for at in [100, 120, 130] {
            scene.arrived(PLAYER, 42, BOTTLE.at, loose::HELD, at, BOTTLE, 170);
            let item = scene.items.get_mut(&42).unwrap();
            assert_eq!(item.state, loose::MOVING);
            item.exchange(&mut hands, 170);
            assert!(!hands.holds(PLAYER, 7));
        }
        let other = NetId { generation: 3, ..PLAYER };
        for (by, at) in [(other, 180), (PLAYER, 200)] {
            scene.arrived(by, 42, BOTTLE.at, loose::HELD, at, BOTTLE, at);
            let item = scene.items.get_mut(&42).unwrap();
            item.exchange(&mut hands, at);
            assert!(!hands.holds(PLAYER, 7));
            assert_eq!(item.copy.as_ref().and_then(Flight::entity), Some([3, 4]));
        }
    }

    #[test]
    fn quick_retake_obeys_both_clocks_and_the_swap_timeout() {
        for (gap, age, wait, expected) in [
            (SWAP_MS, 0, 0, true), (SWAP_MS + 1, 0, 0, false),
            (35, SWAP_MS + 1, 0, false), (35, 0, SWAP_MS, false),
        ] {
            let mut scene = Loose::default();
            let mut hands = Hands::new();
            scene.arrived(PLAYER, 42, BOTTLE.at, loose::MOVING, 130, BOTTLE, 130);
            scene.items.get_mut(&42).unwrap().exchange(&mut hands, 130);
            scene.arrived(PLAYER, 42, BOTTLE.at, loose::HELD, 130 + gap, BOTTLE, 200);
            hands.shown = 130 + gap + age;
            let item = scene.items.get_mut(&42).unwrap();
            item.exchange(&mut hands, 200 + wait);
            assert_eq!(hands.holds(PLAYER, 7), expected);
            assert_eq!(item.copy.is_none(), expected);
            assert!(item.release.is_none());
        }
    }

    #[test]
    fn an_old_hand_cannot_republish_a_scenery_item_after_a_switch() {
        let mut scene = Loose::default();
        scene.items.insert(42, Item::new(7, [0.0; 3]));
        scene.hands.push(Hand { key: 42, object: [1, 2], model: 7, from: [0.0; 3],
            held: true, since_ms: 5, said: None, still_ms: 5 });
        scene.leave_instance();
        scene.leave_instance();
        assert!(scene.hands.is_empty() && scene.items.is_empty());
    }

    #[test]
    fn a_place_gives_the_same_key_everywhere() {
        let at = [-6385.922, 4537.921, 8.712];
        assert_eq!(key_of(5, at), key_of(5, at.map(|v| v + 0.0005)));
        assert!(key_of(5, at) != key_of(6, at) && key_of(5, at) != key_of(5, [at[0] + 0.05, at[1], at[2]]));
    }
}
