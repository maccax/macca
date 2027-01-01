//! Les personnages et les véhicules que les scripts de ce joueur créent pour tous (`SpawnScripted`), et ceux d'un autre qu'il reprend. Numérotés par le
//! serveur et publiés comme la population, mais hors de ses règles : ni le rôle, ni la distance, ni les plafonds de la foule ne les retirent, seulement
//! un script ou le serveur.

use super::*;
use crate::{clothes, network, push, vehicle_look, vehicle_wear};
use macca_sync::{APPEARANCE_PARTS, MAX_PIECES, Pieces, refusals};

/// Où en est la demande d'un script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sharing {
    /// Le serveur n'a pas encore répondu.
    Pending,
    Shared,
    /// Elle reste dans ce jeu : pas de serveur, ou un serveur d'avant qui ne connaît pas ces demandes.
    Local,
    /// Refusée, avec la raison ([`macca_sync::refusals`]).
    Refused(u8),
}

/// Une des miennes qu'un autre joueur simule maintenant : la vraie suit ses poses tant que je la vois, et part de mon jeu sinon.
pub(super) struct Handed {
    entity: Ref,
    kind: u8,
    resource: u32,
    /// Hors de ma vue depuis.
    unseen_ms: Option<u64>,
}

/// Une voiture garée que j'ai bousculée ([`crate::push`]), à moi le temps qu'elle s'arrête.
#[derive(Default)]
pub(super) struct Pushed {
    still_ms: Option<u64>,
}

/// Arrêtée depuis tant, sa dernière place est arrivée chez les autres (redite STOP_MS après l'arrêt) : elle se gare là.
const REST_MS: u64 = 800;
/// Le serveur me la renvoie dans ce délai si je la vois encore ; sinon elle part de mon jeu.
const HANDED_MS: u64 = 3000;
/// Celles qu'un script ou le jeu a supprimées, cherchées à ce pas.
const TEND_MS: u64 = 100;
/// Leur tenue et leur arme relues plus souvent que celles des passants : un script les change.
pub(super) const SCRIPT_LOOK_MS: u64 = 500;

/// L'allure la plus vive voyage en cinquantièmes.
pub(crate) const PACE_STEPS: f32 = 50.0;

/// La démarche qu'un script a donnée à ce personnage, telle qu'elle voyage.
pub(crate) fn style_of(e: Ref) -> (u32, u8) {
    let (motion, pace) = game::styles::of(e);
    (motion, (pace * PACE_STEPS).round() as u8)
}

/// L'apparence d'une entité de script, telle que dite au serveur : un script la change quand il veut.
#[derive(Default)]
pub(super) struct Worn {
    /// 0 pour « pas encore dite » serait une valeur : absente, elle vaut 255, comme à la naissance chez les autres.
    opacity: Option<u8>,
    moisture: (u8, u8),
    clothes: Vec<(u32, u32)>,
    parts: [Vec<(u32, u32)>; APPEARANCE_PARTS],
    /// Sa démarche : l'empreinte et l'allure la plus vive, en cinquantièmes.
    style: (u32, u8),
    frozen: bool,
}

impl Worn {
    /// Repris d'un autre joueur : ce qu'il porte ici, les autres le savent déjà. Une copie encore à moitié habillée ne le défait pas chez eux.
    fn of(e: Ref) -> Worn {
        let body = crate::body::ped_of(e);
        Worn {
            opacity: game::opacity(e),
            moisture: game::moisture(e).map(network::quiet_moisture).unwrap_or_default(),
            clothes: body.and_then(clothes::worn).unwrap_or_default(),
            parts: body.and_then(|o| clothes::pieces(o, true)).map(parts).unwrap_or_default(),
            style: style_of(e),
            frozen: game::frozen(e),
        }
    }

    pub(super) fn tell_opacity(&mut self, link: &dyn Link, entity: NetId, seen: Option<u8>) {
        if let Some(alpha) = seen.filter(|&a| a != self.opacity.unwrap_or(u8::MAX)) && link.send(&EntityMessage::Opacity { entity, alpha }) {
            self.opacity = Some(alpha);
        }
    }

    pub(super) fn tell(&mut self, link: &dyn Link, e: Ref, netid: NetId) {
        self.tell_opacity(link, netid, game::opacity(e));
        self.tell_moisture(link, netid, game::moisture(e));
        self.tell_style(link, netid, style_of(e));
        let Some(object) = crate::body::ped_of(e) else { return };
        self.tell_pieces(link, netid, clothes::worn(object), clothes::pieces(object, true));
    }

    fn tell_moisture(&mut self, link: &dyn Link, ped: NetId, seen: Option<(u8, u8)>) {
        if let Some(now) = seen.map(network::quiet_moisture).filter(|&now| network::moisture_moved(self.moisture, now))
            && link.send(&EntityMessage::Moisture { ped, wet: now.0, sweat: now.1 })
        {
            self.moisture = now;
        }
    }

    pub(super) fn tell_frozen(&mut self, link: &dyn Link, entity: NetId, on: bool) {
        if on != self.frozen && link.send(&EntityMessage::Frozen { entity, on }) {
            self.frozen = on;
        }
    }

    fn tell_style(&mut self, link: &dyn Link, ped: NetId, now: (u32, u8)) {
        if now != self.style && link.send(&EntityMessage::Style { ped, motion: now.0, pace: now.1 }) {
            self.style = now;
        }
    }

    /// Ses vêtements, puis le reste (cheveux, barbe, tatouages…) part par part ; une part vidée se dit aussi.
    fn tell_pieces(&mut self, link: &dyn Link, ped: NetId, clothes: Option<Vec<(u32, u32)>>, body: Option<Vec<(u32, u32, u32)>>) {
        if let Some(pieces) = clothes.filter(|p| *p != self.clothes) && link.send(&EntityMessage::Clothes { ped, pieces: Pieces::from_slice(&pieces) }) {
            self.clothes = pieces;
        }
        let Some(body) = body else { return };
        for (part, (told, pieces)) in self.parts.iter_mut().zip(parts(body)).enumerate() {
            if *told != pieces && link.send(&EntityMessage::Appearance { ped, part: part as u8, pieces: Pieces::from_slice(&pieces) }) {
                *told = pieces;
            }
        }
    }
}

fn parts(body: Vec<(u32, u32, u32)>) -> [Vec<(u32, u32)>; APPEARANCE_PARTS] {
    let body: Vec<(u32, u32)> = body.into_iter().map(|(kit, state, _)| (kit, state)).collect();
    std::array::from_fn(|part| body.chunks(MAX_PIECES).nth(part).unwrap_or_default().to_vec())
}

/// Les cases de la liaison qui leur sont réservées.
pub(super) fn script_slots() -> Vec<usize> {
    let first = macca_link::table::SCRIPT_FIRST;
    (first..first + macca_sync::SCRIPT_SLOTS).rev().collect()
}

/// Ni un personnage ni un véhicule, et encore là.
pub fn is_an_object(e: Ref) -> bool {
    game::exists(e) && kind_of(e).is_none()
}

fn kind_of(e: Ref) -> Option<u8> {
    [(KIND_PED, PED_POOL), (KIND_VEHICLE, VEHICLE_POOL)].into_iter()
        .find(|&(_, pool)| pools::alive(pool).into_iter().any(|a| crate::script::reference(a) == e))
        .map(|(kind, _)| kind)
}

impl Population {
    /// Un script veut cette entité pour tous. La réponse : [`Population::sharing`].
    pub fn share(&mut self, link: &dyn Link, e: Ref, resource: u32, now_ms: u64) {
        match kind_of(e).and_then(|kind| Some((kind, game::model(e)?, pose_of(e, kind)?))) {
            Some((kind, model, pose)) => self.ask_shared(link, e, resource, (kind, model, pose), now_ms),
            None => {
                self.answers.insert(e, Sharing::Refused(refusals::INVALID));
            }
        }
    }

    fn ask_shared(&mut self, link: &dyn Link, e: Ref, resource: u32, (kind, model, pose): (u8, u64, Pose), now_ms: u64) {
        self.answers.remove(&e);
        if self.shared.contains_key(&e) || self.handed.values().any(|h| h.entity == e) {
            return;
        }
        let token = self.token();
        if link.send(&EntityMessage::SpawnScripted { token, kind, resource, model, pose }) {
            self.shared.insert(e, Shared { script: Some(resource), ..Shared::new(kind, State::Asked { token, since_ms: now_ms }) });
        } else {
            self.answers.insert(e, Sharing::Local);
        }
    }

    /// Une réponse qui n'est plus attendue s'oublie à sa lecture.
    pub fn sharing(&mut self, e: Ref) -> Sharing {
        match self.shared.get(&e).map(|s| &s.state) {
            Some(State::Asked { .. }) => Sharing::Pending,
            Some(State::Live { .. }) => Sharing::Shared,
            None if self.handed.values().any(|h| h.entity == e) => Sharing::Shared,
            None => self.answers.remove(&e).unwrap_or(Sharing::Local),
        }
    }

    pub fn refused(&mut self, token: u32, reason: u8) {
        let asked = self.shared.iter().find(|(_, s)| matches!(s.state, State::Asked { token: t, .. } if t == token)).map(|(&e, _)| e);
        if let Some(e) = asked {
            self.shared.remove(&e);
            self.answers.insert(e, Sharing::Refused(reason));
            tracing::info!(target: "macca_bridge", "scripts : le serveur refuse de partager l'entité {:x} (raison {reason})", e[0]);
        }
    }

    /// La ressource d'une entité de script que je simule, ou qui vient de passer à un autre.
    pub fn script_of(&self, e: Ref) -> Option<u32> {
        self.shared.get(&e).and_then(|s| s.script).or_else(|| self.handed.values().find(|h| h.entity == e).map(|h| h.resource))
    }

    /// Le numéro d'une entité que je viens de passer à un autre, avant que le serveur me la renvoie.
    pub fn handed_netid(&self, e: Ref) -> Option<NetId> {
        self.handed.iter().find(|(_, h)| h.entity == e).map(|(&id, _)| id)
    }

    pub fn handed_entity(&self, netid: NetId) -> Option<Ref> {
        self.handed.get(&netid).map(|h| h.entity)
    }

    /// Passée à un autre joueur : je ne la publie plus, et la mienne attend qu'il me soit dit si je la vois encore.
    pub(super) fn hand_off(&mut self, link: &dyn Link, e: Ref, seen: bool) {
        let Some(Shared { kind, script: Some(resource), state: State::Live { netid, slot, .. }, .. }) = self.shared.remove(&e) else { return };
        self.vacate(link, slot);
        self.condemned.remove(&e);
        self.keep_handed(netid, e, kind, resource, seen);
    }

    /// Les personnages de script que je simule, numérotés : leurs coups aux autres joueurs partent d'ici.
    pub fn fighters(&self) -> Vec<super::super::hurt::Fighter> {
        self.shared.iter().filter(|(_, s)| s.script.is_some() && s.kind == KIND_PED).filter_map(|(&entity, s)| match s.state {
            State::Live { netid, epoch, .. } => Some(super::super::hurt::Fighter { entity, netid, epoch }),
            State::Asked { .. } => None,
        }).collect()
    }

    pub fn is_handed(&self, netid: NetId) -> bool {
        self.handed.contains_key(&netid)
    }

    pub fn has_script_slot(&self) -> bool {
        !self.script_slots.is_empty()
    }

    /// Une entité de mon jeu, que je ne simule pas : elle suivra les poses du joueur qui l'a.
    pub fn keep_handed(&mut self, netid: NetId, entity: Ref, kind: u8, resource: u32, seen: bool) {
        self.handed.insert(netid, Handed { entity, kind, resource, unseen_ms: (!seen).then_some(self.now_ms) });
    }

    /// Le serveur me la montre : la vraie, si elle est encore dans mon jeu, au lieu d'une copie neuve.
    pub fn original(&mut self, netid: NetId) -> Option<Ref> {
        let h = self.handed.get_mut(&netid)?;
        if game::presence(h.entity) == Some(false) {
            self.handed.remove(&netid);
            return None;
        }
        h.unseen_ms = None;
        Some(h.entity)
    }

    /// Elle n'est plus dans ma vue.
    pub fn unseen(&mut self, netid: NetId) {
        if let Some(h) = self.handed.get_mut(&netid) {
            h.unseen_ms.get_or_insert(self.now_ms);
        }
    }

    /// Je la reprends avant que le serveur me l'ait remontrée.
    pub fn handed_back(&mut self, netid: NetId) -> Option<(Ref, u8, u32)> {
        self.handed.remove(&netid).map(|h| (h.entity, h.kind, h.resource))
    }

    /// L'entité de script d'un autre, que je simule maintenant ; faux : plus de case.
    pub fn inherit_scripted(&mut self, e: Ref, kind: u8, resource: u32, netid: NetId, epoch: u32) -> bool {
        self.handed.remove(&netid);
        let Some(slot) = self.script_slots.pop() else { return false };
        let (worn, clips) = if kind == KIND_PED { (Worn::of(e), crate::clips::Teller::again()) } else { Default::default() };
        self.shared.insert(e, Shared { script: Some(resource), worn, clips, ..Shared::new(kind, State::Live { netid, epoch, slot }) });
        true
    }

    /// Celle que je viens de reprendre, c'est pour l'avoir bousculée. Son apparence et son état, les autres les savent : seul ce qui change se dit.
    pub fn pushed(&mut self, netid: NetId) {
        let Some(e) = self.entity_of(netid) else { return };
        if let Some(s) = self.shared.get_mut(&e) {
            (s.pushed, s.car_look, s.car_wear) = (Some(Pushed::default()), vehicle_look::read(e), Some(vehicle_wear::read(e)));
        }
    }

    /// La voiture dont je viens de lâcher le volant roule encore : la même entité, sous le même mandat, à la suite des mêmes poses. `mandate` : rien, elle était déjà de ma population.
    pub fn let_roll(&mut self, e: Ref, netid: NetId, resource: u32, mandate: Option<(u32, u32)>) -> bool {
        if let Some((epoch, sequence)) = mandate {
            let Some(slot) = self.script_slots.pop() else { return false };
            self.shared.insert(e, Shared { sequence, ..Shared::new(KIND_VEHICLE, State::Live { netid, epoch, slot }) });
        }
        if let Some(s) = self.shared.get_mut(&e) {
            s.script.get_or_insert(resource);
            self.inherited.remove(&e);
            self.pushed(netid);
            return true;
        }
        false
    }

    /// Un script a supprimé de mon jeu celle que je simulais encore : son numéro.
    pub fn pushed_deleted(&mut self, link: &dyn Link, e: Ref) -> Option<NetId> {
        self.shared.get(&e).filter(|s| s.pushed.is_some())?;
        let State::Live { netid, slot, .. } = self.shared.remove(&e)?.state else { return None };
        self.vacate(link, slot);
        Some(netid)
    }

    /// Celles que j'ai bousculées : arrêtées, et leur dernière place dite, je les rends, et elles se garent là pour tous. Pas celle où je suis assis.
    pub(super) fn tend_pushed(&mut self, link: &dyn Link, inside: Option<Ref>, now_ms: u64) {
        let pose = |e| game::velocity(e).zip(pose_of(e, KIND_VEHICLE)).map(|(v, pose)| (push::speed(v), pose));
        for e in self.rested(inside, now_ms, pose) {
            let Some(State::Live { netid, .. }) = self.shared.get(&e).map(|s| &s.state) else { continue };
            let netid = *netid;
            if link.send(&EntityMessage::Release { netid }) {
                self.hand_off(link, e, false);
                tracing::info!(target: "macca_bridge", "véhicules : {netid:?}, bousculée, s'est arrêtée : garée là pour tous");
            }
        }
    }

    fn rested(&mut self, inside: Option<Ref>, now_ms: u64, see: impl Fn(Ref) -> Option<(f32, Pose)>) -> Vec<Ref> {
        let mut over = Vec::new();
        for (&e, s) in self.shared.iter_mut().filter(|(e, _)| inside != Some(**e)) {
            let Some(p) = s.pushed.as_mut() else { continue };
            let Some((_, pose)) = see(e).filter(|(speed, _)| *speed < push::STILL_MPS) else {
                p.still_ms = None;
                continue;
            };
            if now_ms >= *p.still_ms.get_or_insert(now_ms) + REST_MS && s.last.is_some_and(|last| last.unchanged(&Motion::of(&pose))) {
                over.push(e);
            }
        }
        over
    }

    /// Le serveur l'a supprimée : l'entité à ôter de mon jeu, et son genre.
    pub fn ended(&mut self, link: &dyn Link, netid: NetId) -> Option<(Ref, u8)> {
        if let Some((e, kind, _)) = self.handed_back(netid) {
            return Some((e, kind));
        }
        let e = self.entity_of(netid)?;
        let s = self.shared.remove(&e)?;
        if let State::Live { slot, .. } = s.state {
            self.vacate(link, slot);
        }
        self.condemned.remove(&e);
        Some((e, s.kind))
    }

    /// Une case rendue à son groupe.
    pub(super) fn vacate(&mut self, link: &dyn Link, slot: usize) {
        link.write(slot, None);
        if slot >= macca_link::table::SCRIPT_FIRST { &mut self.script_slots } else { &mut self.free_slots }.push(slot);
    }

    pub fn token(&mut self) -> u32 {
        let token = self.next_token;
        self.next_token = self.next_token.wrapping_add(1).max(1);
        token
    }

    /// Celles qui ont disparu de mon jeu sont rendues au serveur, une demande sans réponse s'oublie, et celles qu'un autre simule partent quand je ne les
    /// vois plus.
    pub(super) fn tend_scripts(&mut self, link: &dyn Link, now_ms: u64) {
        if now_ms < self.scripts_ms + TEND_MS {
            return;
        }
        self.scripts_ms = now_ms;
        self.settle_scripts(link, now_ms, game::presence, |e, kind| super::super::take_away(e, kind == KIND_VEHICLE), game::vanished);
    }

    /// `vanished` : mon jeu l'a rangée lui-même. Celle où je suis monté en dernier, il la remet à mon retour, en plus de celle du serveur : sans ce mot, il y en avait deux, l'une dans l'autre (série du 02/01/2027).
    fn settle_scripts(&mut self, link: &dyn Link, now_ms: u64, presence: impl Fn(Ref) -> Option<bool>, mut take_away: impl FnMut(Ref, u8), mut vanished: impl FnMut(Ref)) {
        let gone = |e: Ref| presence(e) == Some(false);
        let over: Vec<Ref> = self.shared.iter()
            .filter(|(e, s)| s.script.is_some() && (gone(**e) || matches!(s.state, State::Asked { since_ms, .. } if now_ms > since_ms + ASK_MS)))
            .map(|(&e, _)| e)
            .collect();
        for e in over {
            if gone(e) {
                vanished(e);
            }
            let gone_pushed = self.shared.get(&e).is_some_and(|s| s.pushed.is_some());
            match self.shared.remove(&e).map(|s| s.state) {
                // Bousculée, puis rangée par mon jeu : elle est à tous, elle se gare là où je l'ai dite en dernier.
                Some(State::Live { netid, slot, .. }) if gone_pushed => {
                    link.send(&EntityMessage::Release { netid });
                    self.vacate(link, slot);
                }
                Some(State::Live { netid, slot, .. }) => {
                    self.give_back(link, netid);
                    self.vacate(link, slot);
                    self.condemned.remove(&e);
                    tracing::info!(target: "macca_bridge", "scripts : {netid:?} n'est plus dans mon jeu, retirée pour tous");
                }
                Some(State::Asked { .. }) if !gone(e) => {
                    self.answers.insert(e, Sharing::Local);
                    tracing::warn!(target: "macca_bridge", "scripts : le serveur ne répond pas pour l'entité {:x}, elle reste à ce joueur", e[0]);
                }
                _ => {}
            }
        }
        self.handed.retain(|netid, h| {
            if gone(h.entity) {
                vanished(h.entity);
                return false;
            }
            let left = h.unseen_ms.is_some_and(|at| now_ms >= at + HANDED_MS);
            if left {
                tracing::info!(target: "macca_bridge", "scripts : {netid:?}, à un autre joueur et hors de ma vue, part de mon jeu");
                take_away(h.entity, h.kind);
            }
            !left
        });
        self.answers.retain(|&e, _| !gone(e));
    }

    /// Une nouvelle session : le serveur les a passées à d'autres, ou retirées. Les miennes partent de mon jeu.
    pub(super) fn drop_scripts(&mut self, link: &dyn Link, mut take_away: impl FnMut(Ref, u8)) {
        let all: Vec<Ref> = self.shared.iter().filter(|(_, s)| s.script.is_some()).map(|(&e, _)| e).collect();
        for e in all {
            let Some(s) = self.shared.remove(&e) else { continue };
            if let State::Live { slot, .. } = s.state {
                self.vacate(link, slot);
                take_away(e, s.kind);
            }
        }
        for (_, h) in self.handed.drain() {
            take_away(h.entity, h.kind);
        }
        self.answers.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Wire, live};
    use super::*;

    const RESOURCE: u32 = 0xcafe;

    fn id(index: u32) -> NetId {
        NetId { index, generation: 1 }
    }

    fn ped() -> (u8, u64, Pose) {
        (KIND_PED, 5, Pose::Ped(PedPose::default()))
    }

    fn token_of(wire: &Wire) -> u32 {
        match *wire.sent.borrow().last().unwrap() {
            EntityMessage::SpawnScripted { token, kind: KIND_PED, resource: RESOURCE, model: 5, .. } => token,
            ref m => panic!("{m:?}"),
        }
    }

    /// Demandée puis numérotée, dans une case à elles.
    fn shared(p: &mut Population, wire: &Wire, e: Ref, index: u32) -> usize {
        p.ask_shared(wire, e, RESOURCE, ped(), 1000);
        assert_eq!(p.sharing(e), Sharing::Pending);
        let token = token_of(wire);
        p.spawned(wire, token, id(index), 1);
        assert_eq!(p.sharing(e), Sharing::Shared);
        match p.shared[&e].state {
            State::Live { slot, .. } => slot,
            State::Asked { .. } => panic!("pas numérotée"),
        }
    }

    #[test]
    fn a_script_shares_an_entity_whatever_my_role_and_the_crowd_leaves_it_alone() {
        let (mut p, wire) = (Population::default(), Wire::default());
        let slot = shared(&mut p, &wire, [1, 1], 4);
        assert_eq!(slot, macca_link::table::SCRIPT_FIRST, "une case à part de la foule");
        assert_eq!((p.netid_of([1, 1]), p.script_of([1, 1])), (Some(id(4)), Some(RESOURCE)));
        // Tout ce qui vide la foule la laisse : un rôle qui change, plus aucun joueur près de moi.
        p.role = Role::Provider;
        let (_, crowd) = live(&mut p, [2, 2], KIND_PED, 9);
        for to in [Role::Receiver, Role::Provider, Role::Local] {
            p.become_role(&wire, to);
        }
        p.clear(&wire);
        assert_eq!(p.netid_of([1, 1]), Some(id(4)));
        assert_eq!(p.netid_of([2, 2]), None);
        assert!(p.free_slots.contains(&crowd) && !p.free_slots.contains(&slot) && !p.script_slots.contains(&slot));
    }

    fn car(x: f32) -> Pose {
        Pose::Vehicle(macca_sync::VehiclePose { position: [x, 0.0, 0.0], ..Default::default() })
    }

    /// Bousculée, elle roule ; je ne la rends qu'arrêtée, sa dernière place dite, et sans moi dedans.
    #[test]
    fn a_pushed_car_is_given_back_once_at_rest_and_told() {
        let (mut p, wire, e) = (Population::default(), Wire::default(), [3, 3]);
        assert!(p.inherit_scripted(e, KIND_VEHICLE, 0, id(6), 5));
        p.pushed(id(6));
        let told = |p: &mut Population, x: f32| p.shared.get_mut(&e).unwrap().last = Some(Motion::of(&car(x)));
        let seen = |x: f32, speed: f32| move |_| Some((speed, car(x)));
        told(&mut p, 1.0);
        assert!(p.rested(None, 1000, seen(1.0, 3.0)).is_empty() && p.rested(None, 1100, seen(1.2, 0.0)).is_empty());
        assert!(p.rested(None, 1100 + REST_MS, seen(1.2, 0.0)).is_empty(), "les autres la croient encore à 1 m");
        told(&mut p, 1.2);
        assert!(p.rested(Some(e), 3000, seen(1.2, 0.0)).is_empty());
        assert_eq!(p.rested(None, 3000, seen(1.2, 0.0)), [e]);
        assert!(p.rested(None, 3100, seen(1.2, 1.0)).is_empty() && p.rested(None, 3200, seen(1.2, 0.0)).is_empty(), "poussée de nouveau : tout recommence");
        // Rangée par mon jeu : elle reste à tous, garée là. Supprimée par un script : à lui d'en décider, elle part.
        let mut vanished = Vec::new();
        p.settle_scripts(&wire, 3300, |_| Some(false), |_, _| unreachable!(), |e| vanished.push(e));
        assert_eq!((&*wire.sent.borrow(), vanished), (&vec![EntityMessage::Release { netid: id(6) }], vec![e]), "et mon jeu ne la remettra pas en plus");
        assert!(p.inherit_scripted(e, KIND_VEHICLE, 0, id(7), 5));
        assert_eq!(p.pushed_deleted(&wire, e), None, "celle d'un script suit son chemin");
        p.pushed(id(7));
        assert_eq!((p.pushed_deleted(&wire, e), p.netid_of(e), p.script_slots.len()), (Some(id(7)), None, macca_sync::SCRIPT_SLOTS));
    }

    /// Je saute de ma voiture : ses poses continuent, sous le même mandat. Prise à la circulation, elle y était déjà.
    #[test]
    fn the_car_i_jump_out_of_rolls_on_with_the_same_mandate() {
        let (mut p, e) = (Population::default(), [3, 3]);
        assert!(p.let_roll(e, id(6), 0, Some((5, 840))));
        let s = &p.shared[&e];
        assert!(matches!(s.state, State::Live { netid, epoch: 5, .. } if netid == id(6)) && s.sequence == 840 && s.pushed.is_some());
        let (crowd, slot) = live(&mut p, [4, 4], KIND_VEHICLE, 9);
        p.inherited.insert([4, 4], KIND_VEHICLE);
        assert!(p.let_roll([4, 4], crowd, 0, None) && p.inherited.is_empty());
        assert_eq!(p.script_of([4, 4]), Some(0), "hors des règles de la foule");
        p.release(&Wire::default(), crowd);
        assert!(p.free_slots.contains(&slot) && p.is_handed(crowd));
        assert!(!p.let_roll([5, 5], id(8), 0, None), "inconnue d'ici");
    }

    #[test]
    fn what_a_script_puts_on_its_character_is_told_once() {
        let (mut worn, wire) = (Worn::default(), Wire::default());
        let ped = id(4);
        let told = |wire: &Wire| std::mem::take(&mut *wire.sent.borrow_mut());
        worn.tell_opacity(&wire, ped, Some(255));
        worn.tell_opacity(&wire, ped, None);
        worn.tell_moisture(&wire, ped, Some((0, 3)));
        worn.tell_style(&wire, ped, (0, 0));
        worn.tell_frozen(&wire, ped, false);
        worn.tell_pieces(&wire, ped, Some(vec![]), Some(vec![]));
        assert!(told(&wire).is_empty(), "né comme son modèle : rien à dire");
        for _ in 0..2 {
            worn.tell_opacity(&wire, ped, Some(0));
            worn.tell_moisture(&wire, ped, Some((120, 0)));
            worn.tell_style(&wire, ped, (0xda2e, 150));
            worn.tell_frozen(&wire, ped, true);
            worn.tell_pieces(&wire, ped, Some(vec![(7, 1)]), Some((0..30).map(|k| (k, 2, 9)).collect()));
        }
        let hair: Vec<(u32, u32)> = (0..30).map(|k| (k, 2)).collect();
        assert_eq!(told(&wire), [
            EntityMessage::Opacity { entity: ped, alpha: 0 },
            EntityMessage::Moisture { ped, wet: 120, sweat: 0 },
            EntityMessage::Style { ped, motion: 0xda2e, pace: 150 },
            EntityMessage::Frozen { entity: ped, on: true },
            EntityMessage::Clothes { ped, pieces: Pieces::from_slice(&[(7, 1)]) },
            EntityMessage::Appearance { ped, part: 0, pieces: Pieces::from_slice(&hair[..MAX_PIECES]) },
            EntityMessage::Appearance { ped, part: 1, pieces: Pieces::from_slice(&hair[MAX_PIECES..]) },
        ]);
        // Remis à rien : dit aussi, sinon les autres garderaient l'ancien.
        worn.tell_opacity(&wire, ped, Some(255));
        worn.tell_pieces(&wire, ped, Some(vec![]), Some(vec![]));
        assert_eq!(told(&wire).len(), 4);
    }

    #[test]
    fn a_refusal_and_a_silent_server_are_told_apart() {
        let (mut p, wire) = (Population::default(), Wire::default());
        p.ask_shared(&wire, [1, 1], RESOURCE, ped(), 1000);
        p.refused(token_of(&wire), refusals::FULL);
        assert_eq!(p.sharing([1, 1]), Sharing::Refused(refusals::FULL));
        assert_eq!(p.sharing([1, 1]), Sharing::Local, "dit une fois");
        p.ask_shared(&wire, [1, 1], RESOURCE, ped(), 2000);
        p.settle_scripts(&wire, 2000 + ASK_MS, |_| Some(true), |_, _| unreachable!(), |_| unreachable!());
        assert_eq!(p.sharing([1, 1]), Sharing::Pending);
        p.settle_scripts(&wire, 2001 + ASK_MS, |_| Some(true), |_, _| unreachable!(), |_| unreachable!());
        assert_eq!(p.sharing([1, 1]), Sharing::Local, "un serveur d'avant : elle reste ici");
        // Une réponse tardive : personne ne l'attend plus, le numéro est rendu.
        p.spawned(&wire, token_of(&wire), id(4), 1);
        assert_eq!(wire.sent.borrow().last(), Some(&EntityMessage::Despawn { netid: id(4) }));
    }

    #[test]
    fn an_entity_gone_from_my_game_leaves_for_everyone() {
        let (mut p, wire) = (Population::default(), Wire::default());
        let slot = shared(&mut p, &wire, [1, 1], 4);
        p.settle_scripts(&wire, 5000, |_| None, |_, _| unreachable!(), |_| unreachable!());
        assert_eq!(p.netid_of([1, 1]), Some(id(4)), "illisible : gardée");
        p.settle_scripts(&wire, 5100, |_| Some(false), |_, _| unreachable!(), |_| {});
        assert_eq!(wire.sent.borrow().last(), Some(&EntityMessage::Despawn { netid: id(4) }));
        assert!(p.script_slots.contains(&slot) && p.netid_of([1, 1]).is_none());
        // Supprimée avant la réponse du serveur : le numéro qui arrive est rendu.
        p.ask_shared(&wire, [3, 3], RESOURCE, ped(), 6000);
        let token = token_of(&wire);
        p.settle_scripts(&wire, 6100, |_| Some(false), |_, _| unreachable!(), |_| {});
        p.spawned(&wire, token, id(5), 1);
        assert_eq!(wire.sent.borrow().last(), Some(&EntityMessage::Despawn { netid: id(5) }));
    }

    #[test]
    fn a_handed_over_entity_follows_its_new_master_then_leaves_with_my_view() {
        let (mut p, wire) = (Population::default(), Wire::default());
        let slot = shared(&mut p, &wire, [1, 1], 4);
        let before = wire.sent.borrow().len();
        p.now_ms = 10_000;
        assert!(p.release(&wire, id(4)));
        assert!(p.script_slots.contains(&slot));
        assert_eq!(wire.sent.borrow().len(), before, "rien à rendre : elle est à un autre");
        assert_eq!((p.netid_of([1, 1]), p.handed_netid([1, 1]), p.script_of([1, 1])), (None, Some(id(4)), Some(RESOURCE)));
        assert!(!p.given.contains(&[1, 1]));
        // Le serveur me la remontre : elle reste, aussi longtemps que je la vois.
        p.handed.get_mut(&id(4)).unwrap().unseen_ms = None;
        p.settle_scripts(&wire, 90_000, |_| Some(true), |_, _| unreachable!(), |_| unreachable!());
        assert!(p.handed_netid([1, 1]).is_some());
        // Hors de ma vue : elle part un peu après, une fois.
        p.now_ms = 100_000;
        p.unseen(id(4));
        p.now_ms = 101_000;
        p.unseen(id(4));
        p.settle_scripts(&wire, 100_000 + HANDED_MS - 1, |_| Some(true), |_, _| unreachable!(), |_| unreachable!());
        let mut left = Vec::new();
        p.settle_scripts(&wire, 100_000 + HANDED_MS, |_| Some(true), |e, kind| left.push((e, kind)), |_| unreachable!());
        assert_eq!(left, [([1, 1], KIND_PED)]);
        assert!(p.handed.is_empty());
    }

    #[test]
    fn it_comes_back_to_me_without_being_born_again() {
        let (mut p, wire) = (Population::default(), Wire::default());
        shared(&mut p, &wire, [1, 1], 4);
        p.release(&wire, id(4));
        let (e, kind, resource) = p.handed_back(id(4)).unwrap();
        assert!(p.inherit_scripted(e, kind, resource, id(4), 7));
        assert_eq!((p.netid_of([1, 1]), p.script_of([1, 1])), (Some(id(4)), Some(RESOURCE)));
        assert!(matches!(p.shared[&[1, 1]].state, State::Live { epoch: 7, .. }));
        // Plus de case : à un autre de la prendre.
        p.script_slots.clear();
        assert!(!p.inherit_scripted([8, 8], KIND_PED, RESOURCE, id(6), 1));
        assert_eq!(p.netid_of([8, 8]), None);
    }

    #[test]
    fn the_server_ends_it_and_a_new_session_takes_all_of_them_away() {
        let (mut p, wire) = (Population::default(), Wire::default());
        let slot = shared(&mut p, &wire, [1, 1], 4);
        let before = wire.sent.borrow().len();
        assert_eq!(p.ended(&wire, id(4)), Some(([1, 1], KIND_PED)));
        assert!(p.script_slots.contains(&slot));
        assert_eq!(p.ended(&wire, id(4)), None);
        shared(&mut p, &wire, [2, 2], 5);
        shared(&mut p, &wire, [3, 3], 6);
        p.release(&wire, id(6));
        assert_eq!(p.ended(&wire, id(6)), Some(([3, 3], KIND_PED)), "même passée à un autre");
        shared(&mut p, &wire, [4, 4], 7);
        p.release(&wire, id(7));
        let told = wire.sent.borrow().iter().filter(|m| matches!(m, EntityMessage::Despawn { .. })).count();
        assert_eq!((told, wire.sent.borrow().len() - before), (0, 3), "trois demandes, rien de rendu");
        let mut left = Vec::new();
        p.drop_scripts(&wire, |e, _| left.push(e));
        left.sort_unstable();
        assert_eq!(left, [[2, 2], [4, 4]]);
        assert_eq!(p.script_slots.len(), macca_sync::SCRIPT_SLOTS);
        assert!(p.shared.is_empty() && p.handed.is_empty());
    }
}
