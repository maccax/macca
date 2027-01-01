//! Une voiture garée qu'un joueur bouscule : son jeu la simule le temps qu'elle s'arrête (`Push`), puis elle se gare là où elle finit, pour tous. Avant, chacun la remettait à sa place, et le serveur
//! n'en savait rien (01/01/2027). De même celle dont son conducteur saute en marche : elle s'arrêtait net chez les autres.

use macca_sync::{EntityMessage, KIND_VEHICLE, NetId, Pose, READS_PUSHED};

use super::{alive, distance2, live_mirror, too_many, TickTime, World};

/// Plus loin d'elle, ce n'est pas lui qui la touche.
const REACH_M: f32 = 40.0;
/// Il la rend dès qu'elle s'arrête. S'il ne le dit pas : sans une pose, ou sans avoir bougé de tant depuis tout ce temps, elle se gare. Pas à sa vitesse : une voiture qui tremble contre une autre, un bateau
/// sur ses vagues seraient à lui pour toujours (01/01/2027).
const OVER_US: u64 = 3_000_000;
const STIR_M: f32 = 0.25;
const CHECKS_PER_S: u64 = 4;
/// Il a dit qu'il en descendait en marche : il a tant pour le faire.
const LEAVES_US: u64 = 1_000_000;
/// Une rangée de voitures percutée d'un coup.
const PER_SECOND: u32 = 20;
/// Garée plus bas que ça sous sa place, ou pendant qu'elle tombe encore (cm/s), elle est passée à travers la carte : elle y revient.
const DEEP_M: f32 = 50.0;
const FALLS_CM_S: i16 = 500;

pub(super) struct Pushed {
    pub(super) player: u32,
    /// Celui qui l'a conduite en dernier, et qui garde ses droits dessus : lui-même s'il vient d'en sauter, jamais pour l'avoir bousculée.
    pub(super) driver: Option<u32>,
    since_us: u64,
    /// Sa pose quand il l'a prise.
    home: Pose,
    /// Où elle était la dernière fois qu'elle a vraiment bougé, et quand.
    at: [f32; 3],
    moved_us: u64,
}

impl World {
    /// Le jeu de ce joueur vient de la bousculer. Ni figée par un script, ni tenue par quelqu'un ; et il est à côté.
    pub(super) fn push_vehicle(&mut self, player: u32, netid: NetId, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(view) = self.players.get(&player).filter(|v| self.r.push_vehicles && v.reads >= READS_PUSHED) else { return };
        let Some(car) = alive(&self.records, netid).filter(|f| f.kind == KIND_VEHICLE) else { return };
        let Some(home) = car.pose else { return };
        let at = home.position();
        let pushed = |driver: Option<u32>| Pushed { player, driver, since_us: h.us, home, at, moved_us: h.us };
        if car.owner == player && view.seat == Some((netid, -1)) {
            self.pushed.insert(netid, pushed(Some(player)));
            return;
        }
        if car.owner != 0 {
            return;
        }
        let near = live_mirror(&self.mirrors, view.ped).is_some_and(|m| m.with_pose && distance2(m.position, at) <= REACH_M * REACH_M);
        if !near || self.vehicles_frozen.contains(&netid) || self.retiring.contains_key(&netid) || self.occupant(netid, -1, player).is_some() || !self.can_hold(player, netid) {
            return;
        }
        if self.players.get_mut(&player).is_some_and(|v| too_many(&mut v.controls, h.us, PER_SECOND)) {
            return;
        }
        let driver = self.last_drivers.get(&netid).copied();
        self.hand(netid, 0, player, h, out);
        self.pushed.insert(netid, pushed(driver));
    }

    /// Essais : la sienne, au joueur du miroir, le temps que l'autre tient la vraie.
    pub(super) fn take_pushed(&mut self, robot: u32, netid: NetId, h: TickTime) {
        let Some(home) = alive(&self.records, netid).and_then(|f| f.pose) else { return };
        let driver = self.last_drivers.get(&netid).copied();
        self.set_owner(netid, robot, h);
        self.pushed.insert(netid, Pushed { player: robot, driver, since_us: h.us, home, at: home.position(), moved_us: h.us });
    }

    /// Ce joueur la simule pour l'avoir bousculée, ou pour en avoir sauté.
    pub(super) fn pushes(&self, player: u32, netid: NetId) -> bool {
        self.pushed.get(&netid).is_some_and(|p| p.player == player) && alive(&self.records, netid).is_some_and(|f| f.owner == player)
    }

    /// Il la simule seulement pour l'avoir bousculée : il dit où elle est et ses bosses, rien d'autre.
    pub(super) fn shoves(&self, player: u32, netid: NetId) -> bool {
        self.pushes(player, netid) && self.pushed.get(&netid).is_some_and(|p| p.driver != Some(player))
    }

    /// Elle se gare là où elle est, pour tous, et reste à celui qui l'a conduite en dernier.
    pub(super) fn settle_pushed(&mut self, netid: NetId, h: TickTime) {
        let Some(p) = self.pushed.remove(&netid) else { return };
        // Il vient d'en prendre le volant : il la conduit.
        let driven = self.players.get(&p.player).is_some_and(|v| v.seat == Some((netid, -1)));
        let Some(f) = alive(&self.records, netid).filter(|f| !driven && f.owner == p.player) else { return };
        let falls = matches!(f.pose, Some(Pose::Vehicle(car)) if car.velocity[2] < -FALLS_CM_S);
        let deep = p.driver != Some(p.player) && f.pose.is_some_and(|at| p.home.position()[2] - at.position()[2] > DEEP_M);
        if falls || deep {
            self.put_back(netid, p.home);
        }
        self.set_owner(netid, 0, h);
        match p.driver {
            Some(driver) => self.last_drivers.insert(netid, driver),
            None => self.last_drivers.remove(&netid),
        };
        self.handed.push((netid, 0));
    }

    /// De nouveau à cette pose, dans sa case ; le mandat qui suit le dit à tous.
    fn put_back(&mut self, netid: NetId, pose: Pose) {
        let i = netid.index as usize;
        let Some(f) = self.records.get_mut(i).and_then(|f| f.as_mut()).filter(|f| f.netid == netid) else { return };
        f.pose = Some(pose);
        let cell = self.grid.cell(f.instance, pose.position());
        if let Some(old) = f.cell.replace(cell) {
            self.grid.remove(old, netid.index);
        }
        self.grid.add(cell, netid.index);
        (self.mirrors[i].with_pose, self.mirrors[i].position) = (true, pose.position());
    }

    /// Ce joueur part, ou change d'instance : elles restent où elles sont. Encore là, il l'apprend.
    pub(super) fn settle_all_pushed(&mut self, player: u32, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        for p in self.pushed.values_mut().filter(|p| p.driver == Some(player)) {
            p.driver = None;
        }
        let mut all: Vec<NetId> = self.pushed.iter().filter(|(_, p)| p.player == player).map(|(&id, _)| id).collect();
        all.sort_unstable_by_key(|id| (id.generation, id.index));
        for netid in all {
            self.settle_pushed(netid, h);
            if self.players.contains_key(&player) {
                out.push((player, EntityMessage::Release { netid }));
            }
        }
    }

    /// Quelques fois par seconde : celles que leur joueur ne dit pas arrêtées, et celles dont quelqu'un a pris le volant.
    pub(super) fn tick_pushed(&mut self, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        if self.pushed.is_empty() || h.tick < self.next_pushed {
            return;
        }
        self.next_pushed = h.tick + (u64::from(self.r.hz) / CHECKS_PER_S).max(1);
        let exit2 = self.r.exit_m * self.r.exit_m;
        let mut over = Vec::new();
        let (records, players, mirrors, retiring) = (&self.records, &self.players, &self.mirrors, &self.retiring);
        self.pushed.retain(|&netid, p| {
            let Some(f) = alive(records, netid) else {
                // Supprimée entre-temps : il l'ôte de son jeu.
                out.push((p.player, EntityMessage::Despawn { netid }));
                return false;
            };
            // Bientôt supprimée, à sa dernière sortie.
            if retiring.contains_key(&netid) {
                return true;
            }
            let Some(view) = players.get(&p.player).filter(|_| f.owner == p.player) else { return false };
            if view.seat == Some((netid, -1)) {
                return h.us < p.since_us + LEAVES_US;
            }
            if let Some(at) = f.pose.map(|p| p.position()).filter(|at| distance2([at[0], at[1], 0.0], [p.at[0], p.at[1], 0.0]) > STIR_M * STIR_M) {
                (p.at, p.moved_us) = (at, p.moved_us.max(f.time_us.min(h.us)));
            }
            let near = live_mirror(mirrors, view.ped).zip(f.pose).is_some_and(|(m, at)| distance2(m.position, at.position()) <= exit2);
            if !near || h.us >= p.moved_us + OVER_US {
                over.push((p.player, netid));
            }
            true
        });
        over.sort_unstable_by_key(|(_, id)| (id.generation, id.index));
        for (player, netid) in over {
            self.settle_pushed(netid, h);
            out.push((player, EntityMessage::Release { netid }));
        }
    }
}
