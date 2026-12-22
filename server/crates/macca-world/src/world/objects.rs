//! Les objets posés par les scripts : montrés à qui approche (`Create` du genre `KIND_OBJECT`, sans case de poses), redits quand ils changent de place, ôtés
//! quand on s'éloigne ou qu'on change d'instance. Aucune pose ne voyage entre-temps. Attaché à une entité, un objet est là où elle est. Ceux du serveur ne
//! sont à personne ; ceux du script d'un joueur sont tenus par lui, qui a le vrai dans son jeu ([`super::scripts`]).

use std::collections::{HashMap, HashSet};

use macca_sync::{Attachment, EntityMessage, KIND_OBJECT, NO_SLOT, NetId, Pose, READS_SCRIPTS, VehiclePose, angle_from_radians};

use super::{TickTime, World};
use crate::grid::{Cell, Grid};

/// Un joueur en voit au plus tant, les plus proches : le jeu a une réserve d'objets, et le décor s'en sert aussi.
pub(super) const SEEN_MAX: usize = 400;
/// Ce qui entoure un joueur est refait tous les quarts de seconde.
const CHECKS_PER_S: u64 = 4;
const CELL_M: f32 = 64.0;
/// Un objet attaché suit ce qui le porte à ce pas : assez pour savoir qui l'approche.
const FOLLOWED_M: f32 = 1.0;

/// Un objet : son modèle (une empreinte ou un code), son instance, sa place, sa rotation (radians, ordre 2), son opacité.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Object {
    pub model: u64,
    pub instance: u32,
    /// Le joueur dont les scripts le tiennent ; 0 : personne.
    pub owner: u32,
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub alpha: u8,
    /// L'entité qui le porte : sa place est alors la sienne.
    pub on: Option<Attachment>,
}

impl Object {
    /// Tout de lui, à qui ne le connaît pas ; `reads` : ce que son jeu sait lire.
    fn whole(&self, netid: NetId, reads: u8) -> Vec<EntityMessage> {
        let pose = VehiclePose { position: self.position, rotation: self.rotation.map(angle_from_radians), ..VehiclePose::default() };
        let mut all = vec![EntityMessage::Create { netid, epoch: 1, kind: KIND_OBJECT, model: self.model, owner: self.owner, instance: self.instance, slot: NO_SLOT, pose: Pose::Vehicle(pose) }];
        match self.on.filter(|_| reads >= READS_SCRIPTS) {
            Some(on) => all.push(EntityMessage::ObjectOn { netid, alpha: self.alpha, on }),
            None if self.alpha != u8::MAX => all.push(EntityMessage::Opacity { entity: netid, alpha: self.alpha }),
            None => {}
        }
        all
    }

    /// Où il est, sans son modèle.
    pub(super) fn place(&self, netid: NetId) -> EntityMessage {
        match self.on {
            Some(on) => EntityMessage::ObjectOn { netid, alpha: self.alpha, on },
            None => EntityMessage::ObjectAt { netid, alpha: self.alpha, position: self.position, rotation: self.rotation.map(angle_from_radians) },
        }
    }

    /// Sa place a changé ; porté, elle est celle de son porteur, et ne se redit pas.
    fn moved(&self, had: &Object) -> bool {
        self.on != had.on || (self.on.is_none() && (self.position, self.rotation) != (had.position, had.rotation))
    }

    /// Ce qui a changé depuis `had`, à qui le voit.
    fn news(&self, had: &Object, netid: NetId, reads: u8) -> Vec<EntityMessage> {
        if (self.model, self.owner, self.instance) != (had.model, had.owner, had.instance) || (reads < READS_SCRIPTS && self.moved(had)) {
            return self.whole(netid, reads);
        }
        if self.moved(had) {
            return vec![self.place(netid)];
        }
        if self.alpha != had.alpha { vec![EntityMessage::Opacity { entity: netid, alpha: self.alpha }] } else { Vec::new() }
    }
}

pub(super) struct Objects {
    all: HashMap<NetId, (Object, Cell)>,
    /// Par le numéro de leur case du monde (`NetId::index`).
    grid: Grid,
    ids: HashMap<u32, NetId>,
    /// Ceux qu'une entité porte.
    carried: Vec<NetId>,
    seen: HashMap<u32, HashSet<NetId>>,
    /// À refaire pour tous au prochain battement : un objet vient d'être posé, ou un joueur a changé d'instance.
    due: bool,
}

impl Default for Objects {
    fn default() -> Objects {
        Objects { all: HashMap::new(), grid: Grid::new(CELL_M), ids: HashMap::new(), carried: Vec::new(), seen: HashMap::new(), due: false }
    }
}

impl Objects {
    pub(super) fn sees(&self, player: u32, netid: NetId) -> bool {
        self.seen.get(&player).is_some_and(|s| s.contains(&netid))
    }

    pub(super) fn get(&self, netid: NetId) -> Option<&Object> {
        self.all.get(&netid).map(|o| &o.0)
    }

    pub(super) fn seen_by_anyone(&self, netid: NetId) -> bool {
        self.witnesses(netid).next().is_some()
    }

    pub(super) fn left(&mut self, player: u32) {
        self.seen.remove(&player);
    }

    pub(super) fn look_again(&mut self) {
        self.due = true;
    }

    fn witnesses(&self, netid: NetId) -> impl Iterator<Item = u32> + '_ {
        self.seen.iter().filter(move |(_, s)| s.contains(&netid)).map(|(&player, _)| player)
    }
}

impl World {
    /// Posé, ou changé : ceux qui le voient l'apprennent tout de suite, les autres au prochain tour.
    pub(super) fn place_object(&mut self, netid: NetId, object: Object, out: &mut Vec<(u32, EntityMessage)>) {
        let o = &mut self.objects;
        let cell = o.grid.cell(object.instance, object.position);
        let had = o.all.insert(netid, (object, cell));
        if let Some((_, old)) = had {
            o.grid.remove(old, netid.index);
        }
        o.grid.add(cell, netid.index);
        o.ids.insert(netid.index, netid);
        if object.on.is_none() {
            o.carried.retain(|&c| c != netid);
        } else if !o.carried.contains(&netid) {
            o.carried.push(netid);
        }
        let Some((had, _)) = had else {
            o.due = true;
            return;
        };
        // Porté, ceux qu'il approche l'apprennent au tour ordinaire.
        o.due |= object.moved(&had);
        // Celui qui le tient en a le vrai : il ne l'apprend que si un autre l'a changé (`World::change_object`).
        for player in o.witnesses(netid).filter(|&p| p != object.owner) {
            let reads = self.players.get(&player).map_or(0, |v| v.reads);
            out.extend(object.news(&had, netid, reads).into_iter().map(|m| (player, m)));
        }
    }

    /// Changé par un script du serveur : celui qui le tient change le sien aussi.
    pub(super) fn change_object(&mut self, netid: NetId, object: Object, out: &mut Vec<(u32, EntityMessage)>) {
        let had = self.objects.get(netid).copied();
        let object = Object { owner: had.map_or(object.owner, |o| o.owner), ..object };
        if let Some(had) = had.filter(|o| o.owner != 0) {
            out.extend(object.news(&had, netid, READS_SCRIPTS).into_iter().map(|m| (had.owner, m)));
        }
        self.place_object(netid, object, out);
    }

    /// Où est l'entité qui porte un objet, si elle est là, dans la même instance.
    pub(super) fn carrier_at(&self, to: NetId, instance: u32) -> Option<[f32; 3]> {
        if let Some(o) = self.objects.get(to) {
            return (o.instance == instance).then_some(o.position);
        }
        let f = super::alive(&self.records, to).filter(|f| f.instance == instance)?;
        super::live_mirror(&self.mirrors, to).filter(|m| m.with_pose).map(|m| m.position).or_else(|| f.pose.as_ref().map(Pose::position))
    }

    /// Les objets portés vont où va leur porteur. Lui disparu, celui qui tient l'objet dit où il est tombé ; s'il n'est à personne, le plus proche de ceux qui le
    /// voient le reçoit et le dit ; sans témoin, il reste là.
    fn follow_carriers(&mut self, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        for netid in self.objects.carried.clone() {
            let Some(&object) = self.objects.get(netid) else { continue };
            let Some(on) = object.on else { continue };
            match self.carrier_at(on.to, object.instance) {
                Some(at) if super::distance2(at, object.position) > FOLLOWED_M * FOLLOWED_M => self.place_object(netid, Object { position: at, ..object }, out),
                Some(_) => {}
                None if object.owner != 0 => {}
                None => match self.nearest_witness(netid, object.position) {
                    Some(player) => self.give_object(netid, player, h, out),
                    None => self.place_object(netid, Object { on: None, ..object }, out),
                },
            }
        }
    }

    fn nearest_witness(&self, netid: NetId, at: [f32; 3]) -> Option<u32> {
        let near = self.objects.witnesses(netid).filter_map(|q| {
            let v = self.players.get(&q).filter(|v| v.reads >= READS_SCRIPTS)?;
            Some((q, super::distance2(super::live_mirror(&self.mirrors, v.ped)?.position, at)))
        });
        near.min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0))).map(|(q, _)| q)
    }

    pub(super) fn remove_object(&mut self, netid: NetId, out: &mut Vec<(u32, EntityMessage)>) {
        let o = &mut self.objects;
        let Some((_, cell)) = o.all.remove(&netid) else { return };
        o.grid.remove(cell, netid.index);
        o.ids.remove(&netid.index);
        o.carried.retain(|&c| c != netid);
        for (&player, seen) in &mut o.seen {
            if seen.remove(&netid) {
                out.push((player, EntityMessage::Remove { netid }));
            }
        }
        self.retired.push(netid);
    }

    /// Ce que chaque joueur voit autour de lui : ce qui entre, ce qui sort.
    pub(super) fn tick_objects(&mut self, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let step = (u64::from(self.r.hz) / CHECKS_PER_S).max(1);
        if h.tick.is_multiple_of(step) {
            self.follow_carriers(h, out);
        }
        let all_due = std::mem::take(&mut self.objects.due);
        if self.objects.all.is_empty() && self.objects.seen.is_empty() {
            return;
        }
        let (enter, exit) = (self.r.enter_m, self.r.exit_m);
        for (&player, view) in &self.players {
            if !all_due && !(h.tick + u64::from(player)).is_multiple_of(step) {
                continue;
            }
            let Some(at) = super::live_mirror(&self.mirrors, view.ped).filter(|m| m.with_pose).map(|m| m.position) else { continue };
            let o = &mut self.objects;
            let seen = o.seen.entry(player).or_default();
            let mut near: Vec<(f32, NetId)> = Vec::new();
            o.grid.around(view.instance, at, exit, |i| {
                let Some((netid, (object, _))) = o.ids.get(&i).and_then(|id| Some((*id, o.all.get(id)?))) else { return };
                if object.owner == player {
                    return;
                }
                let d2 = super::distance2(at, object.position);
                let limit = if seen.contains(&netid) { exit } else { enter };
                if d2 <= limit * limit {
                    near.push((d2, netid));
                }
            });
            if near.len() > SEEN_MAX {
                near.select_nth_unstable_by(SEEN_MAX, |a, b| a.0.total_cmp(&b.0));
                near.truncate(SEEN_MAX);
            }
            let keep: HashSet<NetId> = near.iter().map(|n| n.1).collect();
            for &netid in seen.iter().filter(|id| !keep.contains(id)) {
                out.push((player, EntityMessage::Remove { netid }));
            }
            for &netid in keep.iter().filter(|id| !seen.contains(id)) {
                out.extend(o.all[&netid].0.whole(netid, view.reads).into_iter().map(|m| (player, m)));
                if let Some(s) = self.scripts.get(&netid).filter(|_| view.reads >= READS_SCRIPTS) {
                    out.push((player, EntityMessage::Scripted { netid, resource: s.resource }));
                }
            }
            *seen = keep;
        }
    }
}
