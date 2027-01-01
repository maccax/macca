//! Les entités que les scripts des joueurs créent pour tous (`SpawnScripted`) : leur créateur les simule, tous ceux qui sont près les voient, quelle
//! que soit leur zone de population. Quand celui qui les simule part ou s'éloigne, elles passent au plus proche qui en a la copie, sans renaître ; sans
//! personne pour les reprendre, leur mode d'abandon décide ([`Orphan`]). Un objet ne se simule pas : posé dans le monde (`objects.rs`), il est tenu par le
//! joueur dont le script le déplace, puis par personne.

use macca_sync::{Attachment, EntityMessage, KIND_OBJECT, KIND_PED, KIND_VEHICLE, NetId, Pose, READS_SCRIPTS, SCRIPT_SLOTS};

use super::objects::Object;
use super::{alive, distance2, live_mirror, Command, TickTime, World};

const CHECKS_PER_S: u64 = 4;
/// Un joueur qui n'a pas pu en reprendre une (sans copie, plus de place) n'est pas redemandé pour elle avant ce délai.
const DECLINED_US: u64 = 3_000_000;
/// Au plus tant de prises de contrôle par joueur et par seconde.
const CONTROLS_PER_SECOND: u32 = 20;
/// Une chaîne d'objets portés l'un par l'autre, au plus.
const CHAIN_MAX: usize = 8;

/// Ce que devient une entité d'un script quand plus personne ne la simule (`SetEntityOrphanMode`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orphan {
    /// 0 : elle reste tant que son créateur est là, ou que quelqu'un la voit.
    #[default]
    Near,
    /// 1 : elle part avec son créateur.
    WithCreator,
    /// 2 : elle reste toujours.
    Kept,
}

impl Orphan {
    pub fn from_number(n: i64) -> Option<Orphan> {
        [Orphan::Near, Orphan::WithCreator, Orphan::Kept].into_iter().find(|&o| o as i64 == n)
    }
}

pub(super) struct Script {
    /// 0 : un script du serveur, toujours là.
    creator: u32,
    /// L'empreinte du nom de la ressource qui l'a créée.
    pub(super) resource: u32,
    orphan: Orphan,
    /// Ceux qui n'ont pas pu la reprendre, et jusqu'à quand ils ne sont pas redemandés (µs).
    declined: Vec<(u32, u64)>,
    /// Supprimée alors qu'un joueur y est assis : elle part à la dernière sortie.
    ending: bool,
}

impl World {
    /// Créée au nom de `player`, vue de tous ceux qui sont près. Parti entre-temps : le numéro est rendu.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn spawn_scripted(&mut self, player: u32, token: u32, netid: NetId, kind: u8, resource: u32, model: u64, pose: Pose, orphan: Orphan, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(instance) = self.players.get(&player).map(|v| v.instance) else {
            self.retired.push(netid);
            return;
        };
        if let (KIND_OBJECT, Pose::Vehicle(p)) = (kind, &pose) {
            let rotation = p.rotation.map(macca_sync::angle_to_radians);
            self.place_object(netid, Object { model, instance, owner: player, position: p.position, rotation, alpha: u8::MAX, on: None }, out);
        } else {
            self.create(netid, kind, model, player, instance, Some(pose), h);
        }
        self.scripts.insert(netid, Script { creator: player, resource, orphan, declined: Vec::new(), ending: false });
        out.push((player, EntityMessage::Spawned { token, netid, epoch: 1 }));
    }

    /// Un personnage d'un script du serveur, à personne : le plus proche de ceux qui le voient le simulera (`tick_scripts`).
    pub(super) fn server_ped(&mut self, netid: NetId, resource: u32, model: u64, instance: u32, pose: Pose, h: TickTime) {
        self.create(netid, KIND_PED, model, 0, instance, Some(pose), h);
        self.scripts.insert(netid, Script { creator: 0, resource, orphan: Orphan::Kept, declined: Vec::new(), ending: false });
    }

    fn is_here(&self, creator: u32) -> bool {
        creator == 0 || self.players.contains_key(&creator)
    }

    /// Elle doit partir avec un créateur déjà parti : tout de suite.
    pub(super) fn set_orphan(&mut self, netid: NetId, orphan: Orphan, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(s) = self.scripts.get_mut(&netid) else { return };
        s.orphan = orphan;
        let creator = s.creator;
        if orphan == Orphan::WithCreator && !self.is_here(creator) {
            self.end_script(netid, 0, h, out);
        }
    }

    /// Le joueur dont les scripts tiennent cet objet (0 : personne) ; `None` : ce n'est pas un objet du script d'un joueur.
    fn holder(&self, netid: NetId) -> Option<u32> {
        self.scripts.get(&netid)?;
        self.objects.get(netid).map(|o| o.owner)
    }

    /// Celui qui le tient l'a déplacé, tourné ou caché dans son jeu.
    pub(super) fn move_object(&mut self, player: u32, netid: NetId, (position, rotation, alpha): ([f32; 3], [f32; 3], u8), out: &mut Vec<(u32, EntityMessage)>) {
        if self.holder(netid) == Some(player) && let Some(&had) = self.objects.get(netid) {
            self.place_object(netid, Object { position, rotation, alpha, on: None, ..had }, out);
        }
    }

    /// Celui qui le tient l'a attaché à une entité que le serveur connaît.
    pub(super) fn attach_object(&mut self, player: u32, netid: NetId, on: Attachment, alpha: u8, out: &mut Vec<(u32, EntityMessage)>) {
        if self.holder(netid) == Some(player) && let Some(&had) = self.objects.get(netid)
            && let Some(position) = self.carrier_at(on.to, had.instance).filter(|_| !self.carries(netid, on.to))
        {
            self.place_object(netid, Object { position, alpha, on: Some(on), ..had }, out);
        }
    }

    /// Cet objet porte celui-là, directement ou par d'autres : ils ne se portent pas l'un l'autre.
    fn carries(&self, netid: NetId, mut other: NetId) -> bool {
        for _ in 0..CHAIN_MAX {
            if other == netid {
                return true;
            }
            let Some(on) = self.objects.get(other).and_then(|o| o.on) else { return false };
            other = on.to;
        }
        true
    }

    /// Un objet passe d'un joueur à un autre, ou à personne : il ne bouge pas.
    pub(super) fn give_object(&mut self, netid: NetId, to: u32, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(&had) = self.objects.get(netid).filter(|o| o.owner != to) else { return };
        if to != 0 {
            out.push((to, EntityMessage::Ownership { netid, epoch: 1, owner: to, effective_tick: h.tick as u32 }));
        }
        if self.players.contains_key(&had.owner) {
            out.push((had.owner, EntityMessage::Release { netid }));
        }
        self.place_object(netid, Object { owner: to, ..had }, out);
        self.handed.push((netid, to));
    }

    /// Il vient de changer d'instance : ce que les scripts ont créé pour tous, et qu'il tenait ou simulait, reste dans l'ancienne, à qui peut le reprendre. La
    /// voiture qu'il conduit le suit.
    pub(super) fn leave_scripts_behind(&mut self, player: u32, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let driven = self.players.get(&player).and_then(|v| v.seat).filter(|s| s.1 == -1).map(|s| s.0);
        for netid in self.script_ids() {
            if self.holder(netid) == Some(player) {
                self.give_object(netid, 0, h, out);
            } else if driven != Some(netid) && self.owns_script(player, netid) {
                self.pass_on(netid, h, out);
                // Sans personne pour la reprendre, l'ancien ne l'apprend pas par la passation.
                if alive(&self.records, netid).is_some_and(|f| f.owner == 0) {
                    out.push((player, EntityMessage::Release { netid }));
                }
            }
        }
    }

    /// Ce joueur ne peut pas la simuler (`Release` reçu de lui) : à un autre, lui seulement après [`DECLINED_US`].
    pub(super) fn decline_script(&mut self, player: u32, netid: NetId, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        if !self.owns_script(player, netid) {
            return;
        }
        if self.holder(netid).is_some() {
            self.give_object(netid, 0, h, out);
            // Il ne peut pas dire où l'objet est tombé non plus.
            if let Some(&o) = self.objects.get(netid) && o.on.is_some_and(|on| self.carrier_at(on.to, o.instance).is_none()) {
                self.place_object(netid, Object { on: None, ..o }, out);
            }
            return;
        }
        if let Some(s) = self.scripts.get_mut(&netid) {
            s.declined.retain(|d| h.us < d.1);
            s.declined.push((player, h.us + DECLINED_US));
        }
        self.pass_on(netid, h, out);
    }

    /// Un script de ce joueur demande à la simuler : il la voit, et personne d'autre n'en tient le volant.
    pub(super) fn control_script(&mut self, player: u32, netid: NetId, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        if let Some(holder) = self.holder(netid) {
            let sees = self.objects.sees(player, netid);
            if let Some(view) = self.players.get_mut(&player)
                && holder != player && sees && view.reads >= READS_SCRIPTS
                && !super::too_many(&mut view.controls, h.us, CONTROLS_PER_SECOND)
            {
                self.give_object(netid, player, h, out);
            }
            return;
        }
        let Some(owner) = self.scripts.get(&netid).and_then(|_| alive(&self.records, netid)).map(|f| f.owner).filter(|&o| o != player) else { return };
        if self.occupant(netid, -1, player).is_some() || !self.can_hold(player, netid) {
            return;
        }
        let Some(view) = self.players.get_mut(&player) else { return };
        if super::too_many(&mut view.controls, h.us, CONTROLS_PER_SECOND) {
            return;
        }
        self.hand(netid, owner, player, h, out);
    }

    /// Un joueur part (déjà retiré de `players`) : ce qu'il simulait passe à d'autres, sauf le véhicule qu'il conduisait (`driven`), garé là ; ce qui
    /// devait partir avec lui part, de qui que ce soit.
    pub(super) fn leave_scripts(&mut self, player: u32, driven: Option<NetId>, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        for netid in self.script_ids() {
            let Some(s) = self.scripts.get(&netid) else { continue };
            if s.creator == player && s.orphan == Orphan::WithCreator {
                self.end_script(netid, player, h, out);
            } else if self.holder(netid) == Some(player) {
                let on = self.objects.get(netid).and_then(|o| Some((o.on?.to, o.instance)));
                let with_them = on.is_some_and(|(to, instance)| self.carrier_at(to, instance).is_none()) && s.orphan != Orphan::Kept;
                self.give_object(netid, 0, h, out);
                // Ce qu'il portait sur lui part avec lui.
                if with_them || !self.wanted(netid) {
                    self.end_script(netid, player, h, out);
                }
            } else if driven != Some(netid) && self.owns_script(player, netid) {
                self.pass_on(netid, h, out);
            }
        }
    }

    /// Quelques fois par seconde : celles dont le joueur qui les simule s'est éloigné, et celles que plus personne ne simule.
    pub(super) fn tick_scripts(&mut self, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        if self.scripts.is_empty() || h.tick < self.next_scripts {
            return;
        }
        self.next_scripts = h.tick + (u64::from(self.r.hz) / CHECKS_PER_S).max(1);
        let exit2 = self.r.exit_m * self.r.exit_m;
        for netid in self.script_ids() {
            if self.scripts.get(&netid).is_none_or(|s| s.ending) {
                continue;
            }
            if let Some(holder) = self.holder(netid) {
                let at = self.objects.get(netid).map(|o| o.position);
                let near = self.players.get(&holder).and_then(|v| live_mirror(&self.mirrors, v.ped)).zip(at).is_some_and(|(p, at)| distance2(p.position, at) <= exit2);
                if holder == 0 && !self.wanted(netid) {
                    self.end_script(netid, 0, h, out);
                } else if holder != 0 && !near {
                    self.give_object(netid, 0, h, out);
                }
                continue;
            }
            let Some(f) = alive(&self.records, netid) else { continue };
            let (owner, kind, at) = (f.owner, f.kind, f.pose.as_ref().map(Pose::position));
            if owner == 0 {
                // Un véhicule garé tient tout seul ; un personnage a besoin de quelqu'un.
                if kind == KIND_PED && let Some(q) = self.script_heir(netid, 0, h) {
                    self.hand(netid, 0, q, h, out);
                } else if !self.wanted(netid) {
                    self.end_script(netid, 0, h, out);
                }
                continue;
            }
            let near = self.players.get(&owner).and_then(|v| live_mirror(&self.mirrors, v.ped)).zip(at).is_some_and(|(p, at)| distance2(p.position, at) <= exit2);
            if !near && let Some(q) = self.script_heir(netid, owner, h) {
                self.hand(netid, owner, q, h, out);
            }
        }
    }

    /// Celui qui la simulait ne le peut plus : au plus proche qui en a la copie ; sinon à personne, ou retirée.
    fn pass_on(&mut self, netid: NetId, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let owner = alive(&self.records, netid).map_or(0, |f| f.owner);
        if let Some(q) = self.script_heir(netid, owner, h) {
            self.hand(netid, owner, q, h, out);
        } else if self.wanted(netid) {
            self.set_owner(netid, 0, h);
            self.handed.push((netid, 0));
        } else {
            self.end_script(netid, owner, h, out);
        }
    }

    /// Le plus proche qui la voit, sait la reprendre et a de la place.
    fn script_heir(&self, netid: NetId, except: u32, h: TickTime) -> Option<u32> {
        let at = alive(&self.records, netid)?.pose.as_ref().map(Pose::position)?;
        let declined = &self.scripts.get(&netid)?.declined;
        self.players.iter()
            .filter(|&(&q, _)| q != except && !declined.iter().any(|d| d.0 == q && h.us < d.1) && self.can_hold(q, netid))
            .filter_map(|(&q, v)| Some((q, distance2(live_mirror(&self.mirrors, v.ped)?.position, at))))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(q, _)| q)
    }

    /// Ce joueur la voit dans son instance, sait la reprendre et n'en simule pas déjà autant que la liaison en porte.
    pub(super) fn can_hold(&self, player: u32, netid: NetId) -> bool {
        let instance = alive(&self.records, netid).map(|f| f.instance);
        self.players.get(&player).is_some_and(|v| Some(v.instance) == instance && v.reads >= READS_SCRIPTS && v.sees(netid))
            && self.by_owner.get(&player).into_iter().flatten()
                .filter(|&&i| self.records[i as usize].as_ref().is_some_and(|f| self.scripts.contains_key(&f.netid) || self.pushed.contains_key(&f.netid)))
                .count() < SCRIPT_SLOTS
    }

    /// Sans personne pour la simuler, elle reste.
    fn wanted(&self, netid: NetId) -> bool {
        let Some(s) = self.scripts.get(&netid) else { return false };
        match s.orphan {
            Orphan::Kept => true,
            Orphan::WithCreator => self.is_here(s.creator),
            Orphan::Near => self.is_here(s.creator) || self.objects.seen_by_anyone(netid) || self.players.values().any(|v| v.sees(netid)),
        }
    }

    /// Retirée pour tous ; un véhicule occupé attend sa dernière sortie. Celui qui la simule l'ôte de son jeu, sauf si c'est lui qui le demande (`by`).
    pub(super) fn end_script(&mut self, netid: NetId, by: u32, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        if let Some(holder) = self.holder(netid) {
            if holder != 0 && holder != by && self.players.contains_key(&holder) {
                out.push((holder, EntityMessage::Despawn { netid }));
            }
            self.scripts.remove(&netid);
            return self.remove_object(netid, out);
        }
        let Some((owner, kind)) = alive(&self.records, netid).map(|f| (f.owner, f.kind)) else { return };
        if self.scripts.get_mut(&netid).is_none_or(|s| std::mem::replace(&mut s.ending, true)) {
            return;
        }
        let told = owner != 0 && owner != by;
        if kind == KIND_VEHICLE && self.players.values().any(|v| v.seat.is_some_and(|s| s.0 == netid)) {
            // Comme une entité passée à un autre : il en garde la copie jusqu'à la fin. Son conducteur, lui, la garde jusqu'à sa sortie.
            if told && self.players.get(&owner).and_then(|v| v.seat) != Some((netid, -1)) {
                out.push((owner, EntityMessage::Release { netid }));
            }
            self.apply(Command::RetireVehicle { netid }, h, out);
            return;
        }
        if told {
            out.push((owner, EntityMessage::Despawn { netid }));
        }
        // Qui l'a passée à un autre en garde la vraie tant qu'il la voit : lui aussi l'ôte tout de suite.
        out.extend(self.players.iter().filter(|&(&p, v)| p != owner && v.reads >= READS_SCRIPTS && v.sees(netid)).map(|(&p, _)| (p, EntityMessage::Despawn { netid })));
        self.destroy(netid);
        self.retired.push(netid);
    }

    pub(super) fn owns_script(&self, player: u32, netid: NetId) -> bool {
        self.holder(netid) == Some(player) || (self.scripts.contains_key(&netid) && alive(&self.records, netid).is_some_and(|f| f.owner == player))
    }

    /// Un script de ce joueur l'a créée, et plus personne ne la conduit.
    pub(super) fn left_to_its_creator(&self, player: u32, netid: NetId) -> bool {
        self.scripts.get(&netid).is_some_and(|s| s.creator == player) && alive(&self.records, netid).is_some_and(|f| f.owner == 0 || self.pushes(f.owner, netid))
    }

    /// Dans l'ordre de leur naissance : une passation ne dépend pas du hasard d'une table.
    fn script_ids(&self) -> Vec<NetId> {
        let mut all: Vec<NetId> = self.scripts.keys().copied().collect();
        all.sort_unstable_by_key(|id| (id.generation, id.index));
        all
    }
}
