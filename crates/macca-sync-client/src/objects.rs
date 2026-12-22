//! Les objets posés pour tous par les scripts, du serveur ou d'un autre joueur (`Create` du genre `KIND_OBJECT`) : chacun naît ici à sa place quand on approche,
//! figé, suit ce qui lui change, et s'en va avec son `Remove`. Attaché à une entité en réseau, il l'est aussi ici. Ceux que tiennent les scripts de ce joueur :
//! [`held`]. Sur un fil de script.

mod held;

use std::collections::HashMap;

use macca_sync::{Attachment, HeldItem, NetId, VehiclePose, angle_to_radians};

use super::game::{self, Ref};
use crate::{models, tasks};

/// Une naissance ratée se refait après ce temps, tant de fois ; celui que le jeu a ôté de lui-même renaît.
const AGAIN_MS: u64 = 5000;
const TRIES: u8 = 3;
const CHECK_MS: u64 = 2000;
/// Déplacé de moins que cela, il glisse jusqu'à sa nouvelle place, le temps que la suivante arrive ; de plus loin, il y est tout de suite.
const SLIDE_M: f32 = 10.0;
const SLIDE_MS: u64 = 120;
/// Une attache neuve ne tient pas toujours : revue à chaque image pendant ce temps, puis à ce pas.
const FRESH_MS: u64 = 1000;
const VERIFY_MS: u64 = 500;
/// Son porteur parti de mon jeu, le serveur a ce temps pour dire ce que l'objet devient.
const LOST_MS: u64 = 1000;

type Spot = ([f32; 3], [f32; 3]);

enum State {
    Loading,
    Creating(u64),
    Here(Ref),
    Failed,
}

struct Object {
    model: u64,
    position: [f32; 3],
    rotation: [f32; 3],
    /// L'entité qui le porte, s'il est attaché.
    on: Option<Attachment>,
    state: State,
    /// Sa place, ou son attache, à remettre.
    moved: bool,
    /// Où il est montré ; et d'où il glisse vers sa place, depuis quand.
    drawn: Spot,
    slide: Option<(Spot, u64)>,
    shown: u8,
    /// Son attache est revue à chaque image jusque-là ; ensuite à cette heure.
    fresh_ms: u64,
    verify_ms: u64,
    /// Son porteur n'est pas dans mon jeu, depuis.
    lost_ms: Option<u64>,
    /// Rien avant cette heure ; naissances ratées.
    wait_ms: u64,
    failures: u8,
    /// Rendu par mes scripts : il part à cette heure, sauf si le serveur me le montre d'ici là.
    leaves_ms: Option<u64>,
}

#[derive(Default)]
pub struct Objects(HashMap<NetId, Object>, held::Held);

impl Objects {
    /// Arrivé, posé là.
    pub fn told(&mut self, id: NetId, model: u64, pose: &VehiclePose) {
        let place = (pose.position, pose.rotation.map(angle_to_radians));
        if self.0.get(&id).is_some_and(|o| o.model == model) || self.1.entity(id).is_some() {
            return self.moved(id, place, None);
        }
        self.gone(id);
        self.0.insert(id, Object::new(model, place));
    }

    /// Déplacé, attaché ou détaché : par celui qui le tient, ou par un script du serveur, même un des miens.
    pub fn moved(&mut self, id: NetId, (position, rotation): Spot, on: Option<Attachment>) {
        if self.1.moved_by_the_server(id, position, rotation) {
            return;
        }
        let Some(o) = self.0.get_mut(&id) else { return };
        if on.is_none() {
            // Détaché, il part de la main qui le portait.
            if o.on.is_some() && let State::Here(e) = o.state {
                o.drawn = game::coords(e).zip(game::rotation(e)).unwrap_or(o.drawn);
                game::detach(e);
            }
            (o.position, o.rotation) = (position, rotation);
        }
        (o.on, o.moved, o.leaves_ms) = (on, true, None);
    }

    pub fn attached(&mut self, id: NetId, on: Attachment) {
        let place = self.0.get(&id).map_or(([0.0; 3], [0.0; 3]), |o| (o.position, o.rotation));
        if !self.1.is_mine(id) {
            self.moved(id, place, Some(on));
        }
    }

    pub fn gone(&mut self, id: NetId) {
        if let Some(o) = self.0.remove(&id) {
            o.leave();
        }
    }

    /// Celui d'un autre, ou de personne, tel qu'il est ici.
    fn copy(&self, id: NetId) -> Option<Ref> {
        match self.0.get(&id)?.state {
            State::Here(e) => Some(e),
            _ => None,
        }
    }

    pub fn copy_id(&self, e: Ref) -> Option<NetId> {
        self.0.iter().find(|(_, o)| matches!(o.state, State::Here(had) if had == e)).map(|(&id, _)| id)
    }

    pub fn entity(&self, id: NetId) -> Option<Ref> {
        self.copy(id).or_else(|| self.1.entity(id))
    }

    pub fn netid(&self, e: Ref) -> Option<NetId> {
        self.copy_id(e).or_else(|| self.1.netid(e))
    }

    /// Les entités qui portent des objets, à retrouver dans mon jeu pour [`Objects::frame`].
    pub fn carriers(&self) -> Vec<NetId> {
        let mut all: Vec<NetId> = self.0.values().filter_map(|o| o.on.map(|on| on.to)).collect();
        all.sort_unstable();
        all.dedup();
        all
    }

    /// À chaque passage. `alpha` : l'opacité dite pour chacun ; `carriers` : ceux qui les portent, tels qu'ils sont ici.
    pub fn frame(&mut self, now_ms: u64, alpha: impl Fn(NetId) -> u8, carriers: &HashMap<NetId, Ref>) {
        let left: Vec<NetId> = self.0.iter().filter(|(_, o)| o.leaves_ms.is_some_and(|at| now_ms >= at)).map(|(&id, _)| id).collect();
        for id in left {
            tracing::info!(target: "macca_bridge", "objets : {id:?}, rendu et hors de ma vue, part de mon jeu");
            self.gone(id);
        }
        for (&id, o) in &mut self.0 {
            let carrier = o.on.map(|on| carriers.get(&on.to).copied());
            o.frame(id, now_ms, alpha(id), carrier);
        }
    }
}

/// D'un angle à l'autre par le plus court.
fn turned(from: f32, to: f32, t: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    from + ((to - from + PI).rem_euclid(TAU) - PI) * t
}

fn between((from, turn): Spot, (to, end): Spot, t: f32) -> Spot {
    (std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t), std::array::from_fn(|i| turned(turn[i], end[i], t)))
}

impl Object {
    fn new(model: u64, place: Spot) -> Object {
        Object {
            model, position: place.0, rotation: place.1, on: None, state: State::Loading, moved: false, drawn: place, slide: None, shown: u8::MAX,
            fresh_ms: 0, verify_ms: 0, lost_ms: None, wait_ms: 0, failures: 0, leaves_ms: None,
        }
    }

    fn leave(self) {
        match self.state {
            State::Here(e) => game::delete_object(e),
            State::Creating(task) => tasks::abandon(task, game::delete_object),
            State::Loading | State::Failed => {}
        }
    }

    /// `carrier` : attaché, et son porteur s'il est ici.
    fn frame(&mut self, id: NetId, now_ms: u64, alpha: u8, carrier: Option<Option<Ref>>) {
        // Son porteur n'est pas dans mon jeu, ou plus : l'objet en part aussi, et renaîtra avec lui.
        if carrier == Some(None) {
            let since = *self.lost_ms.get_or_insert(now_ms);
            if let State::Here(e) = self.state && now_ms >= since + LOST_MS {
                game::delete_object(e);
                self.state = State::Loading;
            }
            if !matches!(self.state, State::Creating(_)) {
                return;
            }
        } else {
            self.lost_ms = None;
        }
        match self.state {
            State::Loading if now_ms >= self.wait_ms => {
                // Un nom donné par le serveur : son empreinte ; sinon le code d'un modèle.
                let Some(joaat) = u32::try_from(self.model).ok().or_else(|| models::joaat_of(self.model)) else { return self.failed(id, now_ms, "modèle inconnu") };
                match models::status(joaat) {
                    models::Status::Nothing => models::ask(joaat),
                    models::Status::Loaded if super::may_create() => match models::resolve(joaat) {
                        Ok(m) => self.state = State::Creating(tasks::object(m.id, self.position)),
                        Err(e) => self.failed(id, now_ms, &format!("{e:?}")),
                    },
                    models::Status::Failure(e) => {
                        models::ask(joaat);
                        self.failed(id, now_ms, &format!("{e:?}"));
                    }
                    models::Status::Loaded | models::Status::Pending => {}
                }
            }
            State::Creating(task) => match tasks::status(task) {
                Some(tasks::Status::Pending) => {}
                Some(tasks::Status::Done(e)) => {
                    (self.state, self.shown, self.wait_ms, self.slide) = (State::Here(e), u8::MAX, now_ms + CHECK_MS, None);
                    self.settle(e);
                    self.moved = self.on.is_some();
                    self.put(e, now_ms, alpha, carrier.flatten());
                    tracing::info!(target: "macca_bridge", "objets : {id:?} posé (modèle {:#x})", self.model);
                }
                other => self.failed(id, now_ms, &format!("{other:?}")),
            },
            State::Here(e) => {
                if now_ms >= self.wait_ms {
                    self.wait_ms = now_ms + CHECK_MS;
                    if !game::exists(e) {
                        tracing::info!(target: "macca_bridge", "objets : {id:?} plus là dans le jeu, reposé");
                        self.state = State::Loading;
                        return;
                    }
                }
                self.put(e, now_ms, alpha, carrier.flatten());
            }
            State::Loading | State::Failed => {}
        }
    }

    /// À sa place, tout de suite.
    fn settle(&mut self, e: Ref) {
        (self.slide, self.drawn) = (None, (self.position, self.rotation));
        game::rest_object(e, self.position, self.rotation);
    }

    fn put(&mut self, e: Ref, now_ms: u64, alpha: u8, carrier: Option<Ref>) {
        let moved = std::mem::take(&mut self.moved);
        if let Some((on, carrier)) = self.on.zip(carrier) {
            self.slide = None;
            if moved {
                self.fresh_ms = now_ms + FRESH_MS;
            }
            let due = now_ms < self.fresh_ms || now_ms >= self.verify_ms;
            if moved || (due && game::attached_to(e) != Some(carrier)) {
                super::held::attach(e, carrier, &HeldItem { model: self.model, bone: on.bone, offset: on.offset, turn: on.turn });
            }
            if due {
                self.verify_ms = now_ms + VERIFY_MS;
            }
        } else if moved {
            let far = self.drawn.0.iter().zip(self.position).map(|(a, b)| (a - b).powi(2)).sum::<f32>() > SLIDE_M * SLIDE_M;
            if far { self.settle(e) } else { self.slide = Some((self.drawn, now_ms)) }
        }
        if let Some((from, since)) = self.slide {
            let t = now_ms.saturating_sub(since) as f32 / SLIDE_MS as f32;
            if t >= 1.0 {
                self.settle(e);
            } else {
                self.drawn = between(from, (self.position, self.rotation), t);
                game::place_object(e, self.drawn.0, self.drawn.1);
            }
        }
        if self.shown != alpha {
            game::set_opacity(e, alpha);
            self.shown = alpha;
        }
    }

    fn failed(&mut self, id: NetId, now_ms: u64, why: &str) {
        self.failures += 1;
        (self.state, self.wait_ms) = (if self.failures >= TRIES { State::Failed } else { State::Loading }, now_ms + AGAIN_MS);
        if self.failures == TRIES {
            tracing::warn!(target: "macca_bridge", "objets : {id:?} pas posé (modèle {:#x}, {why})", self.model);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn an_object_turns_the_short_way_and_ends_at_its_place() {
        let (from, to) = (([0.0; 3], [0.0, 0.0, PI - 0.1]), ([1.0, 2.0, 3.0], [0.0, 0.0, 0.1 - PI]));
        let (at, turn) = between(from, to, 0.5);
        assert_eq!(at, [0.5, 1.0, 1.5]);
        assert!((turn[2] - PI).abs() < 1e-4, "{turn:?} : par le demi-tour, pas par le zéro");
        let (at, turn) = between(from, to, 1.0);
        assert_eq!(at, to.0);
        assert!((turn[2] - (PI + 0.1)).abs() < 1e-4);
    }

    #[test]
    fn a_carried_object_waits_for_its_carrier_and_tells_who_it_is() {
        let id = |index| NetId { index, generation: 1 };
        let mut o = Objects::default();
        o.told(id(4), 7, &VehiclePose { position: [1.0, 2.0, 3.0], ..VehiclePose::default() });
        assert!(o.carriers().is_empty());
        let on = Attachment { to: id(9), bone: 5, offset: [1, 2, 3], turn: 6 };
        o.attached(id(4), on);
        o.attached(id(8), on);
        assert_eq!((o.carriers(), o.0[&id(4)].on, o.0.len()), (vec![id(9)], Some(on), 1), "un objet inconnu ne s'invente pas");
        // Son porteur pas encore là : rien n'est demandé au jeu.
        o.frame(1000, |_| 255, &HashMap::new());
        assert!(matches!(o.0[&id(4)].state, State::Loading));
        // Posé : il n'attend plus personne.
        o.moved(id(4), ([5.0, 2.0, 3.0], [0.0; 3]), None);
        assert_eq!((o.carriers(), o.0[&id(4)].position, o.0[&id(4)].on), (vec![], [5.0, 2.0, 3.0], None));
    }
}
