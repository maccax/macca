//! La population par zones ([`crate::areas`]) : un fournisseur par zone, ses entités vues seulement de ceux qui reçoivent leur
//! population de lui, et leur passation sans disparition quand les zones changent, par échange d'identité (l'héritier reprend
//! la copie qu'il en avait).

use macca_sync::{EntityMessage, NetId, Pose, READS_AREAS};

use super::{alive, distance2, live_mirror, TickTime, World};
use crate::settings::PopulationMode;

impl World {
    /// Ce joueur fait vivre la population de sa zone.
    pub(super) fn provides(&self, player: u32) -> bool {
        self.r.population == PopulationMode::Shared && self.areas.provides(player)
    }

    /// Les entités de la population de ce joueur (hors véhicules qu'un joueur conduit).
    pub(super) fn population_of(&self, player: u32) -> Vec<NetId> {
        self.by_owner.get(&player).into_iter().flatten()
            .filter_map(|&i| self.records[i as usize].as_ref())
            .filter(|f| f.owner == player && f.population)
            .map(|f| f.netid)
            .collect()
    }

    /// Au pas des zones, et aussitôt après une arrivée, un départ ou un changement d'instance : les places, les sources, les passations.
    pub(super) fn tick_areas(&mut self, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        if self.r.population != PopulationMode::Shared || (!self.areas_due && h.tick < self.next_areas) {
            return;
        }
        self.areas_due = false;
        self.next_areas = h.tick + self.r.zone_step;
        let placed: Vec<(u32, u32, [f32; 3])> = self.players.iter()
            .filter(|(_, v)| v.lane)
            .filter_map(|(&p, v)| {
                let m = live_mirror(&self.mirrors, v.ped)?;
                (m.with_pose && m.instance == v.instance).then_some((p, v.instance, m.position))
            })
            .collect();
        let changes = self.areas.place(&placed, h.us);
        self.change_areas(&changes, h, out);
        self.tell_due_sources(out);
    }

    /// Un joueur part : ceux qui le suivaient se replacent, puis sa population passe au fournisseur le plus proche qui la voit.
    pub(super) fn leave_areas(&mut self, player: u32, population: Vec<NetId>, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let changes = self.areas.remove(player);
        self.change_areas(&changes, h, out);
        for netid in population {
            self.orphan(netid, player, h, out);
        }
    }

    fn change_areas(&mut self, changes: &[(u32, Option<u32>)], h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        if changes.is_empty() {
            return;
        }
        let mut before = Vec::with_capacity(changes.len());
        for &(p, now) in changes {
            if let Some(v) = self.players.get_mut(&p) {
                before.push((p, std::mem::replace(&mut v.source, now.unwrap_or(0)), now.unwrap_or(0)));
                // Sa zone d'intérêt tout de suite : la population qu'il voit change avec sa source.
                v.zone_due = true;
            }
        }
        // Ceux qui ne fournissent plus (rejoints par un autre) : leurs entités passent au fournisseur le plus proche qui les voit.
        for &(p, was, now) in &before {
            if was == p && now != p {
                for netid in self.population_of(p) {
                    self.orphan(netid, p, h, out);
                }
            }
        }
        // Ceux qui fournissent désormais (trop loin de leur fournisseur) : ce qu'ils voyaient de lui près d'eux devient à eux.
        for &(p, was, now) in &before {
            if now == p && was != 0 && was != p && self.provides(was) {
                self.split(p, was, h, out);
            }
        }
        for &(p, _, now) in &before {
            self.tell_source(p, now, out);
        }
        tracing::debug!("synchro : zones de la population {changes:?}");
    }

    /// Une entité dont le fournisseur ne l'est plus : au fournisseur le plus proche qui la voit (il en a la copie), sinon elle part.
    fn orphan(&mut self, netid: NetId, from: u32, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(f) = alive(&self.records, netid).filter(|f| f.owner == from && f.population) else { return };
        let (instance, at) = (f.instance, f.pose.as_ref().map(Pose::position));
        let heir = at.and_then(|at| {
            self.players.iter()
                .filter(|&(&q, v)| q != from && v.instance == instance && self.provides(q) && v.sees(netid))
                .filter_map(|(&q, v)| Some((q, distance2(live_mirror(&self.mirrors, v.ped)?.position, at))))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(q, _)| q)
        });
        match heir {
            Some(q) => self.hand(netid, from, q, h, out),
            None => self.despawn(netid, from, h, out),
        }
    }

    /// `to` vient de quitter la zone de `from` pour fournir la sienne : les entités de `from` qu'il voit et qui sont plus près de lui
    /// que de `from` et de ceux qui le suivent encore lui passent.
    fn split(&mut self, to: u32, from: u32, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let at = |w: &World, p: u32| w.players.get(&p).and_then(|v| live_mirror(&w.mirrors, v.ped)).map(|m| m.position);
        let Some(here) = at(self, to) else { return };
        let keepers: Vec<[f32; 3]> = std::iter::once(from).chain(self.areas.followers(from)).filter_map(|p| at(self, p)).collect();
        let Some(view) = self.players.get(&to) else { return };
        let taken: Vec<NetId> = self.population_of(from).into_iter()
            .filter(|&id| view.sees(id))
            .filter(|&id| live_mirror(&self.mirrors, id).is_some_and(|m| {
                let mine = distance2(m.position, here);
                keepers.iter().all(|&k| mine < distance2(m.position, k))
            }))
            .collect();
        for netid in taken {
            self.hand(netid, from, to, h, out);
        }
    }

    /// Changement de main sans disparition : `to` reçoit son mandat et reprend sa copie ; `from` cesse de la publier.
    pub(super) fn hand(&mut self, netid: NetId, from: u32, to: u32, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(epoch) = self.set_owner(netid, to, h) else { return };
        if alive(&self.records, netid).is_some_and(|f| f.population) {
            self.mirrors[netid.index as usize].area = to;
        }
        out.push((to, EntityMessage::Ownership { netid, epoch, owner: to, effective_tick: h.tick as u32 }));
        if self.players.get(&from).is_some_and(|v| v.reads >= READS_AREAS) {
            out.push((from, EntityMessage::Release { netid }));
        }
        self.handed.push((netid, to));
    }

    /// La source de ce joueur, dite à tous ceux de son instance qui la lisent (ceux qui attendent la liste complète l'auront avec).
    fn tell_source(&self, player: u32, source: u32, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(v) = self.players.get(&player) else { return };
        let provider = self.players.get(&source).map_or(NetId::NONE, |s| s.ped);
        let m = EntityMessage::Source { ped: v.ped, provider };
        out.extend(self.players.iter()
            .filter(|(_, w)| w.instance == v.instance && w.reads >= READS_AREAS && !w.sources_due)
            .map(|(&q, _)| (q, m)));
    }

    /// Les sources de tous ceux de son instance, à qui arrive, revient ou change d'instance.
    fn tell_due_sources(&mut self, out: &mut Vec<(u32, EntityMessage)>) {
        let due: Vec<(u32, u32)> = self.players.iter()
            .filter(|(_, v)| v.sources_due && v.reads >= READS_AREAS)
            .map(|(&p, v)| (p, v.instance))
            .collect();
        for (p, instance) in due {
            for (q, source) in self.areas.sources() {
                let (Some(w), Some(s)) = (self.players.get(&q), self.players.get(&source)) else { continue };
                if w.instance == instance {
                    out.push((p, EntityMessage::Source { ped: w.ped, provider: s.ped }));
                }
            }
            if let Some(v) = self.players.get_mut(&p) {
                v.sources_due = false;
            }
        }
    }

    /// Un joueur prend le volant d'un véhicule de la population : il n'est plus de la population, tous le voient.
    pub(super) fn unshare(&mut self, netid: NetId) {
        if let Some(f) = self.records.get_mut(netid.index as usize).and_then(Option::as_mut).filter(|f| f.netid == netid) {
            f.population = false;
            self.mirrors[netid.index as usize].area = 0;
        }
    }
}
