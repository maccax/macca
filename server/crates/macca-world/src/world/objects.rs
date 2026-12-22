//! Les objets posés par les scripts du serveur : immobiles, à personne, montrés à qui approche (`Create` du genre `KIND_OBJECT`, sans case de poses),
//! redits quand un script les déplace, ôtés quand on s'éloigne ou qu'on change d'instance. Aucune pose ne voyage entre-temps.

use std::collections::{HashMap, HashSet};

use macca_sync::{EntityMessage, KIND_OBJECT, NO_SLOT, NetId, Pose, VehiclePose};

use super::{TickTime, World};
use crate::grid::{Cell, Grid};

/// Un joueur en voit au plus tant, les plus proches : le jeu a une réserve d'objets, et le décor s'en sert aussi.
pub(super) const SEEN_MAX: usize = 400;
/// Ce qui entoure un joueur est refait tous les quarts de seconde.
const CHECKS_PER_S: u64 = 4;
const CELL_M: f32 = 64.0;

/// Un objet : son modèle (une empreinte ou un code), son instance, sa place, sa rotation (radians, ordre 2), son opacité.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Object {
    pub model: u64,
    pub instance: u32,
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub alpha: u8,
}

impl Object {
    fn message(&self, netid: NetId) -> EntityMessage {
        let pose = VehiclePose { position: self.position, rotation: self.rotation.map(macca_sync::angle_from_radians), ..VehiclePose::default() };
        EntityMessage::Create { netid, epoch: 1, kind: KIND_OBJECT, model: self.model, owner: 0, instance: self.instance, slot: NO_SLOT, pose: Pose::Vehicle(pose) }
    }
}

pub(super) struct Objects {
    all: HashMap<NetId, (Object, Cell)>,
    /// Par le numéro de leur case du monde (`NetId::index`).
    grid: Grid,
    ids: HashMap<u32, NetId>,
    seen: HashMap<u32, HashSet<NetId>>,
    /// À refaire pour tous au prochain battement : un objet vient d'être posé, ou un joueur a changé d'instance.
    due: bool,
}

impl Default for Objects {
    fn default() -> Objects {
        Objects { all: HashMap::new(), grid: Grid::new(CELL_M), ids: HashMap::new(), seen: HashMap::new(), due: false }
    }
}

impl Objects {
    pub(super) fn sees(&self, player: u32, netid: NetId) -> bool {
        self.seen.get(&player).is_some_and(|s| s.contains(&netid))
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
        o.due = true;
        let Some((had, _)) = had else { return };
        for player in o.witnesses(netid) {
            if (Object { alpha: 0, ..had }) != (Object { alpha: 0, ..object }) {
                out.push((player, object.message(netid)));
            }
            if had.alpha != object.alpha {
                out.push((player, EntityMessage::Opacity { entity: netid, alpha: object.alpha }));
            }
        }
    }

    pub(super) fn remove_object(&mut self, netid: NetId, out: &mut Vec<(u32, EntityMessage)>) {
        let o = &mut self.objects;
        let Some((_, cell)) = o.all.remove(&netid) else { return };
        o.grid.remove(cell, netid.index);
        o.ids.remove(&netid.index);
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
                let object = o.all[&netid].0;
                out.push((player, object.message(netid)));
                if object.alpha != u8::MAX {
                    out.push((player, EntityMessage::Opacity { entity: netid, alpha: object.alpha }));
                }
            }
            *seen = keep;
        }
    }
}
