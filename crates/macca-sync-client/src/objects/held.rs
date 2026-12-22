//! Les objets que les scripts de ce joueur tiennent : le vrai est dans son jeu ; sa place, ou ce qui le porte, part au serveur quand cela change. Rendu ou repris,
//! il ne renaît pas.

use std::collections::HashMap;

use macca_sync::{Attachment, EntityMessage, HeldItem, KIND_OBJECT, NetId, Pose, VehiclePose, angle_from_radians, refusals};

use super::super::game::{self, Ref};
use super::super::population::{Link, Sharing};
use super::{LOST_MS, Object, Objects, State};

/// Relus à ce pas ; et au plus tant de changements dits à chaque pas, chacun son tour : le serveur compte les messages d'un joueur.
const READ_MS: u64 = 100;
const TOLD_PER_READ: usize = 4;
/// Un écart plus petit ne se dit pas : le jeu repose un objet à quelques millimètres près.
const MOVED_M: f32 = 0.01;
const TURNED_RAD: f32 = 0.01;
const ASK_MS: u64 = 5000;
/// Rendu, il part de mon jeu si le serveur ne me le montre pas dans ce délai.
const RELEASED_MS: u64 = 3000;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    position: [f32; 3],
    rotation: [f32; 3],
    alpha: u8,
    on: Option<Attachment>,
}

impl Place {
    fn differs(&self, o: &Place) -> bool {
        let turn = |a: f32, b: f32| (a - b + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let moved = || {
            self.position.iter().zip(o.position).any(|(a, b)| (a - b).abs() > MOVED_M)
                || self.rotation.iter().zip(o.rotation).any(|(&a, b)| turn(a, b).abs() > TURNED_RAD)
        };
        self.alpha != o.alpha || self.on != o.on || (self.on.is_none() && moved())
    }

    fn message(&self, netid: NetId) -> EntityMessage {
        match self.on {
            Some(on) => EntityMessage::ObjectOn { netid, alpha: self.alpha, on },
            None => EntityMessage::ObjectAt { netid, alpha: self.alpha, position: self.position, rotation: self.rotation.map(angle_from_radians) },
        }
    }
}

enum Asked {
    Waiting { token: u32, since_ms: u64 },
    Live(NetId),
}

struct Mine {
    asked: Asked,
    resource: u32,
    model: u64,
    told: Place,
    /// Ce qui le portait n'est plus dans mon jeu, depuis.
    lost_ms: Option<u64>,
}

#[derive(Default)]
pub(super) struct Held {
    all: HashMap<Ref, Mine>,
    answers: HashMap<Ref, Sharing>,
    read_ms: u64,
    turn: usize,
}

/// `carriers` : le numéro de ce qui porte mes objets. Attaché à une entité qui n'est qu'ici, un objet est dit là où il est.
fn place_of(e: Ref, carriers: &HashMap<Ref, NetId>) -> Option<Place> {
    let on = game::attached_to(e).and_then(|by| {
        let g = game::held::grip(e, by)?;
        Some(Attachment { to: *carriers.get(&by)?, bone: g.bone, offset: g.offset, turn: g.turn })
    });
    let position = game::coords(e).filter(|p| *p != [0.0; 3])?;
    Some(Place { position, rotation: game::rotation(e)?, alpha: game::opacity(e).unwrap_or(u8::MAX), on })
}

impl Held {
    pub(super) fn entity(&self, id: NetId) -> Option<Ref> {
        self.all.iter().find(|(_, m)| matches!(m.asked, Asked::Live(n) if n == id)).map(|(&e, _)| e)
    }

    pub(super) fn is_mine(&self, id: NetId) -> bool {
        self.entity(id).is_some()
    }

    pub(super) fn netid(&self, e: Ref) -> Option<NetId> {
        match self.all.get(&e)?.asked {
            Asked::Live(id) => Some(id),
            Asked::Waiting { .. } => None,
        }
    }

    /// Un script du serveur l'a déplacé : le vrai suit, sans être redit. Faux : pas un des miens.
    pub(super) fn moved_by_the_server(&mut self, id: NetId, position: [f32; 3], rotation: [f32; 3]) -> bool {
        let Some(e) = self.entity(id) else { return false };
        if let Some(m) = self.all.get_mut(&e) {
            if m.told.on.take().is_some() {
                game::detach(e);
            }
            (m.told.position, m.told.rotation) = (position, rotation);
        }
        // Sans le figer : il est à ses scripts.
        game::place_object(e, position, rotation);
        true
    }
}

impl Objects {
    /// Un script d'ici veut montrer cet objet à tous.
    pub fn share(&mut self, link: &dyn Link, e: Ref, resource: u32, token: u32, now_ms: u64) {
        match game::model(e).zip(place_of(e, &HashMap::new())) {
            Some((model, at)) => self.ask(link, e, (resource, model, at), token, now_ms),
            None => drop(self.1.answers.insert(e, Sharing::Refused(refusals::INVALID))),
        }
    }

    fn ask(&mut self, link: &dyn Link, e: Ref, (resource, model, at): (u32, u64, Place), token: u32, now_ms: u64) {
        self.1.answers.remove(&e);
        if self.1.all.contains_key(&e) {
            return;
        }
        let pose = VehiclePose { position: at.position, rotation: at.rotation.map(angle_from_radians), ..VehiclePose::default() };
        if link.send(&EntityMessage::SpawnScripted { token, kind: KIND_OBJECT, resource, model, pose: Pose::Vehicle(pose) }) {
            // Il naît chez les autres visible et libre : le reste part à la première lecture.
            let told = Place { alpha: u8::MAX, on: None, ..at };
            self.1.all.insert(e, Mine { asked: Asked::Waiting { token, since_ms: now_ms }, resource, model, told, lost_ms: None });
        } else {
            self.1.answers.insert(e, Sharing::Local);
        }
    }

    /// `None` : ce n'est pas un objet partagé d'ici.
    pub fn sharing(&mut self, e: Ref) -> Option<Sharing> {
        match self.1.all.get(&e).map(|m| &m.asked) {
            Some(Asked::Waiting { .. }) => Some(Sharing::Pending),
            Some(Asked::Live(_)) => Some(Sharing::Shared),
            None => self.1.answers.remove(&e),
        }
    }

    /// Le serveur l'a numéroté ; faux : cette demande n'est pas d'ici.
    pub fn numbered(&mut self, token: u32, id: NetId) -> bool {
        let asked = self.1.all.values_mut().find(|m| matches!(m.asked, Asked::Waiting { token: t, .. } if t == token));
        asked.map(|m| m.asked = Asked::Live(id)).is_some()
    }

    pub fn refused(&mut self, token: u32, reason: u8) -> bool {
        let Some(e) = self.1.all.iter().find(|(_, m)| matches!(m.asked, Asked::Waiting { token: t, .. } if t == token)).map(|(&e, _)| e) else { return false };
        self.1.all.remove(&e);
        self.1.answers.insert(e, Sharing::Refused(reason));
        true
    }

    /// La ressource d'ici qui le tient.
    pub fn script_of(&self, e: Ref) -> Option<u32> {
        self.1.all.get(&e).map(|m| m.resource)
    }

    /// Un script du serveur a changé son opacité ; faux : pas un des miens.
    pub fn shown_by_the_server(&mut self, id: NetId, alpha: u8) -> bool {
        let Some(e) = self.1.entity(id) else { return false };
        if let Some(m) = self.1.all.get_mut(&e).filter(|m| m.told.alpha != alpha) {
            m.told.alpha = alpha;
            game::set_opacity(e, alpha);
        }
        true
    }

    /// Il passe à un autre joueur, ou à personne : le vrai reste ici, et suit ce qu'on en dit. Faux : pas un des miens.
    pub fn release(&mut self, id: NetId, now_ms: u64) -> bool {
        let Some(e) = self.1.entity(id) else { return false };
        let Some(Mine { model, told, .. }) = self.1.all.remove(&e) else { return false };
        self.0.insert(id, Object { on: told.on, state: State::Here(e), shown: told.alpha, leaves_ms: Some(now_ms + RELEASED_MS), ..Object::new(model, (told.position, told.rotation)) });
        true
    }

    /// Le serveur le confie aux scripts d'ici ; `Some(false)` : il n'est pas encore posé dans mon jeu, à un autre ; `None` : ce n'est pas un objet.
    pub fn take(&mut self, id: NetId, resource: u32) -> Option<bool> {
        if self.1.is_mine(id) {
            return Some(true);
        }
        let o = self.0.get(&id)?;
        let State::Here(e) = o.state else { return Some(false) };
        let told = Place { position: o.position, rotation: o.rotation, alpha: o.shown, on: o.on };
        self.1.all.insert(e, Mine { asked: Asked::Live(id), resource, model: o.model, told, lost_ms: None });
        self.0.remove(&id);
        Some(true)
    }

    /// Le serveur l'a supprimé : l'objet à ôter de mon jeu.
    pub fn ended(&mut self, id: NetId) -> Option<Ref> {
        let e = self.1.entity(id)?;
        self.1.all.remove(&e);
        Some(e)
    }

    /// Une nouvelle session : le serveur ne les connaît plus.
    pub fn drop_mine(&mut self) -> Vec<Ref> {
        self.1.answers.clear();
        self.1.all.drain().filter(|(_, m)| matches!(m.asked, Asked::Live(_))).map(|(e, _)| e).collect()
    }

    /// Ceux que `carrier` porte, tels que les autres joueurs les tiendraient sans partage : ils ont leur propre voie.
    pub fn grips_on(&self, carrier: Ref) -> Vec<HeldItem> {
        let on = self.1.all.iter().filter(|&(&e, _)| game::attached_to(e) == Some(carrier));
        on.filter_map(|(&e, m)| Some(HeldItem { model: m.model, ..game::held::grip(e, carrier)? })).collect()
    }

    /// C'est l'heure de relire mes objets : ce qui les porte, dont [`Objects::tend`] veut le numéro. `None` : pas encore, ou aucun.
    pub fn due(&mut self, now_ms: u64) -> Option<Vec<Ref>> {
        if self.1.all.is_empty() || now_ms < self.1.read_ms + READ_MS {
            return None;
        }
        self.1.read_ms = now_ms;
        let mut all: Vec<Ref> = self.1.all.keys().filter_map(|&e| game::attached_to(e)).collect();
        all.sort_unstable();
        all.dedup();
        Some(all)
    }

    /// Ce qui les portait la dernière fois que je l'ai dit.
    pub fn told_carriers(&self) -> Vec<NetId> {
        self.1.all.values().filter_map(|m| Some(m.told.on?.to)).collect()
    }

    /// Ceux qu'un script a supprimés, déplacés, cachés, attachés ou lâchés depuis la dernière lecture. `gone` : les porteurs dits qui ne sont plus dans mon jeu.
    pub fn tend(&mut self, link: &dyn Link, now_ms: u64, carriers: &HashMap<Ref, NetId>, gone: &[NetId]) {
        self.tell_changes(link, now_ms, game::presence, |e| place_of(e, carriers), gone);
    }

    fn tell_changes(&mut self, link: &dyn Link, now_ms: u64, presence: impl Fn(Ref) -> Option<bool>, read: impl Fn(Ref) -> Option<Place>, lost: &[NetId]) {
        let held = &mut self.1;
        let answers = &mut held.answers;
        held.all.retain(|&e, m| {
            let gone = presence(e) == Some(false);
            match m.asked {
                Asked::Live(netid) if gone => {
                    link.send(&EntityMessage::Despawn { netid });
                    false
                }
                Asked::Waiting { since_ms, .. } if !gone && now_ms > since_ms + ASK_MS => {
                    answers.insert(e, Sharing::Local);
                    false
                }
                // Sa réponse, si elle vient, rendra le numéro.
                Asked::Waiting { .. } => !gone,
                Asked::Live(_) => true,
            }
        });
        answers.retain(|&e, _| presence(e) != Some(false));
        let mut order: Vec<Ref> = held.all.keys().copied().collect();
        order.sort_unstable();
        let n = order.len();
        if n == 0 {
            return;
        }
        let first = held.turn % n;
        order.rotate_left(first);
        let mut told = 0;
        for (i, e) in order.into_iter().enumerate() {
            let Some(m) = held.all.get_mut(&e) else { continue };
            let (&Asked::Live(netid), Some(now)) = (&m.asked, read(e)) else { continue };
            if !now.differs(&m.told) {
                m.lost_ms = None;
                continue;
            }
            // Son porteur est parti de mon jeu : je m'en éloigne, et le serveur va me reprendre l'objet, qui y est resté. Sinon il est tombé, et je dis où.
            if now.on.is_none() && m.told.on.is_some_and(|on| lost.contains(&on.to)) && now_ms < *m.lost_ms.get_or_insert(now_ms) + LOST_MS {
                continue;
            }
            if told == TOLD_PER_READ {
                held.turn = first + i;
                break;
            }
            if link.send(&now.message(netid)) {
                (m.told, m.lost_ms) = (now, None);
                told += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Wire(RefCell<Vec<EntityMessage>>);

    impl Link for Wire {
        fn send(&self, m: &EntityMessage) -> bool {
            self.0.borrow_mut().push(*m);
            true
        }
        fn write(&self, _: usize, _: Option<&Pose>) {
            unreachable!()
        }
    }

    const RESOURCE: u32 = 0xcafe;

    fn at(x: f32) -> Place {
        Place { position: [x, 2.0, 3.0], rotation: [0.0; 3], alpha: 255, on: None }
    }

    fn id(index: u32) -> NetId {
        NetId { index, generation: 1 }
    }

    fn on(to: u32) -> Attachment {
        Attachment { to: id(to), bone: 5, offset: [1, 2, 3], turn: 6 }
    }

    /// Posé à `x`, sous le numéro `n`.
    fn shared(o: &mut Objects, wire: &Wire, e: Ref, n: u32, x: f32) {
        o.ask(wire, e, (RESOURCE, 7, at(x)), 100 + n, 1000);
        assert_eq!(o.sharing(e), Some(Sharing::Pending));
        assert!(o.numbered(100 + n, id(n)) && !o.numbered(100 + n, id(n)));
        assert_eq!(o.sharing(e), Some(Sharing::Shared));
        wire.0.borrow_mut().clear();
    }

    fn told(wire: &Wire) -> Vec<(u32, f32, u8)> {
        wire.0.borrow_mut().drain(..).map(|m| match m {
            EntityMessage::ObjectAt { netid, position, alpha, .. } => (netid.index, position[0], alpha),
            other => panic!("{other:?}"),
        }).collect()
    }

    #[test]
    fn an_object_tells_its_place_only_when_it_changes() {
        let (mut o, wire) = (Objects::default(), Wire::default());
        shared(&mut o, &wire, [1, 1], 4, 10.0);
        assert_eq!((o.netid([1, 1]), o.entity(id(4)), o.script_of([1, 1])), (Some(id(4)), Some([1, 1]), Some(RESOURCE)));
        let step = |o: &mut Objects, p: Place| o.tell_changes(&wire, 2000, |_| Some(true), |_| Some(p), &[]);
        step(&mut o, at(10.004));
        assert!(told(&wire).is_empty(), "quelques millimètres");
        step(&mut o, at(11.0));
        step(&mut o, at(11.0));
        step(&mut o, Place { alpha: 0, ..at(11.0) });
        assert_eq!(told(&wire), [(4, 11.0, 255), (4, 11.0, 0)], "chacun une fois");
        // Pris en main : une fois, tant qu'il ne change pas de main ; il bouge avec elle sans que cela se redise.
        step(&mut o, Place { on: Some(on(9)), ..at(12.0) });
        step(&mut o, Place { on: Some(on(9)), ..at(40.0) });
        step(&mut o, Place { on: Some(on(8)), ..at(41.0) });
        let attached = |to: u32| EntityMessage::ObjectOn { netid: id(4), alpha: 255, on: on(to) };
        assert_eq!(wire.0.borrow_mut().drain(..).collect::<Vec<_>>(), [attached(9), attached(8)]);
        step(&mut o, at(42.0));
        assert_eq!(told(&wire), [(4, 42.0, 255)], "reposé");
    }

    #[test]
    fn an_object_whose_carrier_leaves_my_game_waits_before_it_is_put_down() {
        let (mut o, wire) = (Objects::default(), Wire::default());
        shared(&mut o, &wire, [1, 1], 4, 10.0);
        o.tell_changes(&wire, 2000, |_| Some(true), |_| Some(Place { on: Some(on(9)), ..at(12.0) }), &[]);
        assert_eq!(o.told_carriers(), [id(9)]);
        wire.0.borrow_mut().clear();
        // La voiture est partie de mon jeu parce que je m'en éloigne : le serveur me reprend l'objet avant que je le dise posé.
        o.tell_changes(&wire, 3000, |_| Some(true), |_| Some(at(12.0)), &[id(9)]);
        o.tell_changes(&wire, 2999 + LOST_MS, |_| Some(true), |_| Some(at(12.0)), &[id(9)]);
        assert!(told(&wire).is_empty());
        // Elle a été supprimée : je le tiens toujours, et je dis où il est tombé.
        o.tell_changes(&wire, 3000 + LOST_MS, |_| Some(true), |_| Some(at(12.0)), &[id(9)]);
        assert_eq!(told(&wire), [(4, 12.0, 255)]);
        assert!(o.told_carriers().is_empty());
    }

    #[test]
    fn many_moving_objects_take_turns() {
        let (mut o, wire) = (Objects::default(), Wire::default());
        for n in 0..10 {
            shared(&mut o, &wire, [u64::from(n) + 1, 1], n, 0.0);
        }
        let mut seen = std::collections::HashSet::new();
        for pass in 1..=3 {
            o.tell_changes(&wire, 2000, |_| Some(true), |_| Some(at(pass as f32)), &[]);
            let all = told(&wire);
            assert_eq!(all.len(), TOLD_PER_READ);
            seen.extend(all.iter().map(|t| t.0));
        }
        assert_eq!(seen.len(), 10, "aucun n'est oublié");
    }

    #[test]
    fn an_object_deleted_here_or_refused_or_unanswered_is_forgotten() {
        let (mut o, wire) = (Objects::default(), Wire::default());
        shared(&mut o, &wire, [1, 1], 4, 0.0);
        o.tell_changes(&wire, 2000, |_| Some(false), |_| None, &[]);
        assert_eq!(*wire.0.borrow(), [EntityMessage::Despawn { netid: id(4) }]);
        assert_eq!(o.sharing([1, 1]), None);
        o.ask(&wire, [2, 2], (RESOURCE, 7, at(0.0)), 9, 3000);
        assert!(o.refused(9, refusals::FULL) && !o.refused(9, refusals::FULL));
        assert_eq!((o.sharing([2, 2]), o.sharing([2, 2])), (Some(Sharing::Refused(refusals::FULL)), None));
        o.ask(&wire, [3, 3], (RESOURCE, 7, at(0.0)), 10, 3000);
        o.tell_changes(&wire, 3001 + ASK_MS, |_| Some(true), |_| Some(at(0.0)), &[]);
        assert_eq!(o.sharing([3, 3]), Some(Sharing::Local), "un serveur d'avant");
        assert!(!o.numbered(10, id(5)), "trop tard : l'appelant rend le numéro");
    }

    #[test]
    fn it_passes_to_another_player_and_back_without_being_born_again() {
        let (mut o, wire) = (Objects::default(), Wire::default());
        shared(&mut o, &wire, [1, 1], 4, 5.0);
        o.tell_changes(&wire, 2000, |_| Some(true), |_| Some(Place { on: Some(on(9)), ..at(5.0) }), &[]);
        assert!(o.release(id(4), 5000) && !o.release(id(4), 5000));
        assert_eq!((o.copy_id([1, 1]), o.entity(id(4)), o.script_of([1, 1])), (Some(id(4)), Some([1, 1]), None));
        assert_eq!((o.0[&id(4)].leaves_ms, o.0[&id(4)].on), (Some(5000 + RELEASED_MS), Some(on(9))), "loin de moi, personne ne me dirait qu'il est parti");
        // Déplacé par l'autre : la copie suit.
        o.told(id(4), 7, &VehiclePose { position: [8.0, 2.0, 3.0], ..VehiclePose::default() });
        assert_eq!((o.0[&id(4)].position, o.0[&id(4)].leaves_ms, o.0[&id(4)].on), ([8.0, 2.0, 3.0], None, None));
        assert_eq!((o.take(id(4), RESOURCE), o.take(id(4), RESOURCE), o.take(id(9), RESOURCE)), (Some(true), Some(true), None));
        o.told(id(6), 7, &VehiclePose::default());
        assert_eq!(o.take(id(6), RESOURCE), Some(false), "pas encore posé ici");
        o.gone(id(6));
        assert_eq!((o.entity(id(4)), o.script_of([1, 1]), o.copy_id([1, 1])), (Some([1, 1]), Some(RESOURCE), None));
        // Le serveur le déplace : le vrai suit, et cela ne repart pas au serveur.
        wire.0.borrow_mut().clear();
        o.told(id(4), 7, &VehiclePose { position: [9.0, 2.0, 3.0], ..VehiclePose::default() });
        assert!(o.shown_by_the_server(id(4), 90) && !o.shown_by_the_server(id(9), 90));
        o.tell_changes(&wire, 2000, |_| Some(true), |_| Some(Place { alpha: 90, ..at(9.0) }), &[]);
        assert!(told(&wire).is_empty() && o.0.is_empty());
        assert_eq!(o.ended(id(4)), Some([1, 1]));
        shared(&mut o, &wire, [2, 2], 5, 0.0);
        assert_eq!(o.drop_mine(), [[2, 2]]);
        assert_eq!(o.script_of([2, 2]), None);
    }
}
