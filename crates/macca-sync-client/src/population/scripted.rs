//! Les personnages et les véhicules que les scripts de ce joueur créent pour tous (`SpawnScripted`), et ceux d'un autre qu'il reprend. Numérotés par le
//! serveur et publiés comme la population, mais hors de ses règles : ni le rôle, ni la distance, ni les plafonds de la foule ne les retirent, seulement
//! un script ou le serveur.

use super::*;
use crate::{clothes, network};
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
        self.settle_scripts(link, now_ms, game::presence, |e, kind| super::super::take_away(e, kind == KIND_VEHICLE));
    }

    fn settle_scripts(&mut self, link: &dyn Link, now_ms: u64, presence: impl Fn(Ref) -> Option<bool>, mut take_away: impl FnMut(Ref, u8)) {
        let gone = |e: Ref| presence(e) == Some(false);
        let over: Vec<Ref> = self.shared.iter()
            .filter(|(e, s)| s.script.is_some() && (gone(**e) || matches!(s.state, State::Asked { since_ms, .. } if now_ms > since_ms + ASK_MS)))
            .map(|(&e, _)| e)
            .collect();
        for e in over {
            match self.shared.remove(&e).map(|s| s.state) {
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
        p.settle_scripts(&wire, 2000 + ASK_MS, |_| Some(true), |_, _| unreachable!());
        assert_eq!(p.sharing([1, 1]), Sharing::Pending);
        p.settle_scripts(&wire, 2001 + ASK_MS, |_| Some(true), |_, _| unreachable!());
        assert_eq!(p.sharing([1, 1]), Sharing::Local, "un serveur d'avant : elle reste ici");
        // Une réponse tardive : personne ne l'attend plus, le numéro est rendu.
        p.spawned(&wire, token_of(&wire), id(4), 1);
        assert_eq!(wire.sent.borrow().last(), Some(&EntityMessage::Despawn { netid: id(4) }));
    }

    #[test]
    fn an_entity_gone_from_my_game_leaves_for_everyone() {
        let (mut p, wire) = (Population::default(), Wire::default());
        let slot = shared(&mut p, &wire, [1, 1], 4);
        p.settle_scripts(&wire, 5000, |_| None, |_, _| unreachable!());
        assert_eq!(p.netid_of([1, 1]), Some(id(4)), "illisible : gardée");
        p.settle_scripts(&wire, 5100, |_| Some(false), |_, _| unreachable!());
        assert_eq!(wire.sent.borrow().last(), Some(&EntityMessage::Despawn { netid: id(4) }));
        assert!(p.script_slots.contains(&slot) && p.netid_of([1, 1]).is_none());
        // Supprimée avant la réponse du serveur : le numéro qui arrive est rendu.
        p.ask_shared(&wire, [3, 3], RESOURCE, ped(), 6000);
        let token = token_of(&wire);
        p.settle_scripts(&wire, 6100, |_| Some(false), |_, _| unreachable!());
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
        p.settle_scripts(&wire, 90_000, |_| Some(true), |_, _| unreachable!());
        assert!(p.handed_netid([1, 1]).is_some());
        // Hors de ma vue : elle part un peu après, une fois.
        p.now_ms = 100_000;
        p.unseen(id(4));
        p.now_ms = 101_000;
        p.unseen(id(4));
        p.settle_scripts(&wire, 100_000 + HANDED_MS - 1, |_| Some(true), |_, _| unreachable!());
        let mut left = Vec::new();
        p.settle_scripts(&wire, 100_000 + HANDED_MS, |_| Some(true), |e, kind| left.push((e, kind)));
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
