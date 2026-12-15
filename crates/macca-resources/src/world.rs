//! Registre du serveur. Les coordonnées monde sont en mètres.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Player(pub u32, pub u64); // numéro public, incarnation de connexion
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct NetId {
    pub index: u32,
    pub generation: u32,
}
pub type Instance = u32;
#[derive(Clone, Copy, Debug)]
pub struct Entity {
    pub instance: Instance,
    pub owner: Option<Player>, // None = serveur
    pub epoch: u64,
    pub effect: u64,
    last: Option<u64>,
}
#[derive(Default)]
pub struct Registry {
    slots: Vec<(u32, Option<Entity>)>,
    free: Vec<u32>,
}
impl Registry {
    pub fn create(&mut self, instance: Instance, owner: Option<Player>, sv: u64) -> Option<NetId> {
        let index = match self.free.pop() {
            Some(i) => i,
            None => {
                let i = u32::try_from(self.slots.len()).ok()?;
                self.slots.push((1, None));
                i
            }
        };
        let (generation, place) = &mut self.slots[index as usize];
        *place = Some(Entity {
            instance,
            owner,
            epoch: 1,
            effect: sv,
            last: None,
        });
        Some(NetId {
            index,
            generation: *generation,
        })
    }
    fn find(&mut self, id: NetId) -> Option<&mut Entity> {
        let (g, e) = self.slots.get_mut(id.index as usize)?;
        if *g == id.generation { e.as_mut() } else { None }
    }
    pub fn destroy(&mut self, id: NetId) -> bool {
        if self.find(id).is_none() {
            return false;
        }
        let slot = &mut self.slots[id.index as usize];
        slot.1 = None;
        if let Some(g) = slot.0.checked_add(1) {
            slot.0 = g;
            self.free.push(id.index);
        }
        true
    }
    /// Appelé au battement d'effet, avant de consommer les publications de ce battement.
    pub fn transfer(&mut self, id: NetId, a: Option<Player>, instance: Instance, sv: u64) -> Option<u64> {
        let e = self.find(id)?;
        if sv < e.effect {
            return None;
        }
        e.epoch = e.epoch.checked_add(1)?;
        e.instance = instance;
        e.owner = a;
        e.effect = sv;
        e.last = None;
        Some(e.epoch)
    }
    // (Chaque argument est un contrôle distinct de la pose reçue : identité, mandat, instance, séquence…)
    #[allow(clippy::too_many_arguments)]
    pub fn accept(
        &mut self,
        id: NetId,
        pair: Player,
        peer_instance: Instance,
        epoch: u64,
        capture_sv: u64,
        sv: u64,
        sequence: u64,
    ) -> bool {
        let Some(e) = self.find(id) else { return false };
        if (e.owner, e.instance, e.epoch) != (Some(pair), peer_instance, epoch)
            || !(e.effect..=sv).contains(&capture_sv)
            || e.last.is_some_and(|n| n >= sequence)
        {
            return false;
        }
        e.last = Some(sequence);
        true
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Position {
    pub instance: Instance,
    pub xyz: [f64; 3],
}
type Cell = (Instance, i32, i32);
impl Position {
    fn valid(self) -> bool {
        self.xyz.iter().all(|x| x.is_finite() && x.abs() <= 1.0e9)
    }
    fn cell(self) -> Cell {
        (
            self.instance,
            (self.xyz[0] / 64.).floor() as i32,
            (self.xyz[1] / 64.).floor() as i32,
        )
    }
}
#[derive(Default)]
pub struct Groups {
    instances: BTreeMap<Player, Instance>,
    positions: BTreeMap<Player, Position>,
    cells: BTreeMap<Cell, BTreeSet<Player>>,
    channels: BTreeMap<(Instance, String), BTreeSet<Player>>,
    /// Les canaux de chaque joueur : un départ ne parcourt que les siens.
    subscriptions: BTreeMap<Player, BTreeSet<(Instance, String)>>,
}
impl Groups {
    pub(crate) fn instance(&self, j: Player) -> Option<Instance> {
        self.instances.get(&j).copied()
    }

    pub fn enter(&mut self, j: Player, instance: Instance) {
        if self.instances.get(&j) == Some(&instance) {
            return;
        }
        if self.instances.contains_key(&j) {
            self.leave(j);
        }
        self.instances.insert(j, instance);
    }
    pub fn placer(&mut self, j: Player, p: Position) -> bool {
        if !p.valid() {
            return false;
        }
        self.enter(j, p.instance);
        if let Some(old) = self.positions.get(&j) {
            if old.cell() == p.cell() {
                self.positions.insert(j, p);
                return true;
            }
            self.remove_cell(j, old.cell());
        }
        self.positions.insert(j, p);
        self.cells.entry(p.cell()).or_default().insert(j);
        true
    }
    fn remove_cell(&mut self, j: Player, key: Cell) {
        if let Some(s) = self.cells.get_mut(&key) {
            s.remove(&j);
            if s.is_empty() {
                self.cells.remove(&key);
            }
        }
    }
    pub fn leave(&mut self, j: Player) {
        self.instances.remove(&j);
        self.forget_position(j);
        for key in self.subscriptions.remove(&j).unwrap_or_default() {
            if let Some(s) = self.channels.get_mut(&key) {
                s.remove(&j);
                if s.is_empty() {
                    self.channels.remove(&key);
                }
            }
        }
    }
    pub(crate) fn forget_position(&mut self, j: Player) {
        if let Some(p) = self.positions.remove(&j) {
            self.remove_cell(j, p.cell());
        }
    }
    pub fn subscribe(&mut self, j: Player, name: &str) -> bool {
        let Some(&instance) = self.instances.get(&j) else {
            return false;
        };
        if name.is_empty() || name.len() > 64 {
            return false;
        }
        let key: (Instance, String) = (instance, name.into());
        let new = self.channels.entry(key.clone()).or_default().insert(j);
        if new {
            self.subscriptions.entry(j).or_default().insert(key);
        }
        new
    }
    pub fn unsubscribe(&mut self, j: Player, name: &str) -> bool {
        let Some(&instance) = self.instances.get(&j) else {
            return false;
        };
        let key = (instance, name.to_owned());
        let Some(members) = self.channels.get_mut(&key) else {
            return false;
        };
        let change = members.remove(&j);
        if members.is_empty() {
            self.channels.remove(&key);
        }
        if change && let Some(subscribed) = self.subscriptions.get_mut(&j) {
            subscribed.remove(&key);
            if subscribed.is_empty() {
                self.subscriptions.remove(&j);
            }
        }
        change
    }
    pub fn channel(&self, instance: Instance, name: &str) -> Vec<Player> {
        self.channels
            .get(&(instance, name.into()))
            .into_iter()
            .flatten()
            .copied()
            .collect()
    }
    pub fn near(&self, p: Position, rayon: f64) -> Result<Vec<Player>, &'static str> {
        if !p.valid() || !(0.0..=2048.0).contains(&rayon) {
            return Err("point or radius out of range");
        }
        let interval = |x: f64| ((x - rayon) / 64.).floor() as i32..=((x + rayon) / 64.).floor() as i32;
        let mut targets = Vec::new();
        for x in interval(p.xyz[0]) {
            for y in interval(p.xyz[1]) {
                if let Some(cell) = self.cells.get(&(p.instance, x, y)) {
                    for j in cell {
                        let xyz = self.positions[j].xyz;
                        let distance: f64 = xyz.into_iter().zip(p.xyz).map(|(a, b)| (a - b).powi(2)).sum();
                        if distance <= rayon * rayon {
                            targets.push(*j);
                        }
                    }
                }
            }
        }
        Ok(targets)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Seulement les siens ; un canal vidé disparaît.
    #[test]
    fn departure_quits_its_channels() {
        let mut g = Groups::default();
        let (a, b) = (Player(1, 1), Player(2, 2));
        for j in [a, b] {
            g.enter(j, 0);
        }
        assert!(g.subscribe(a, "radio") && g.subscribe(a, "police") && g.subscribe(b, "radio"));
        assert!(!g.subscribe(a, "radio"));
        assert!(g.unsubscribe(a, "police") && !g.unsubscribe(a, "police"));
        assert!(g.subscribe(a, "police"));
        g.leave(a);
        assert_eq!(g.channel(0, "radio"), [b]);
        assert!(g.channel(0, "police").is_empty() && !g.channels.contains_key(&(0, "police".to_owned())));
        assert!(!g.subscriptions.contains_key(&a));
        // Un changement d'instance quitte aussi les canaux de l'ancienne.
        g.enter(b, 7);
        assert!(g.channel(0, "radio").is_empty() && g.channels.is_empty() && g.subscriptions.is_empty());
    }

    /// Un départ quand le serveur a 20 000 canaux (un par joueur, comme un canal privé).
    #[test]
    #[ignore = "mesure"]
    fn departure_measure() {
        let mut g = Groups::default();
        let n = 20_000u32;
        for i in 0..n {
            let j = Player(i, u64::from(i));
            g.enter(j, 0);
            g.subscribe(j, &format!("prive:{i}"));
            g.subscribe(j, "radio");
        }
        let start = std::time::Instant::now();
        for i in 0..1000u32 {
            g.leave(Player(i, u64::from(i)));
        }
        let us = start.elapsed().as_secs_f64() * 1e6 / 1000.0;
        println!("un départ, {n} canaux : {us:.2} µs");
    }
}
