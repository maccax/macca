//! Les poses entre la voie rapide et la table de la liaison. Un `Create` reçoit une case distante libre, un `Remove`
//! la garde jusqu'à ce que le jeu la rende (trame RELEASE), et chaque pose d'un lot va dans la case de son NetId.
//! Aucune pose ne crée une entité.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use macca_link::table::{REMOTE_SLOTS, LOCAL_SLOTS, POPULATION_FIRST, POPULATION_SLOTS, PoseTable};
use macca_sync::{VERSION_BODY, read_bodies, write_bodies, BATCH_HEADER_SIZE, BATCH_MAX, NO_SLOT, CompactPed, Entry, EntityMessage, NetId, Pose, write_batch, read_any_batch};

/// Ce que `macca-net` sait d'une case distante.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SlotState {
    Free,
    Occupied {
        netid: NetId,
        /// Celui du `Create`, puis du dernier `Ownership`.
        min_epoch: u32,
        /// (mandat, séquence) de la dernière pose écrite.
        latest: Option<(u32, u32)>,
        /// Son heure de capture (battement, décalage en µs) : une pose compacte n'a pas de séquence.
        capture: Option<(u32, u16)>,
    },
    /// Retirée par le serveur : attend que le jeu la rende.
    ToRelease { netid: NetId },
}

/// Ce que les poses ont fait passer ou écarté.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PoseCounters {
    pub batches_received: u64,
    pub unreadable_batches: u64,
    pub poses_written: u64,
    /// D'un mandat ou d'une séquence pas plus récents que la dernière écrite.
    pub stale_poses: u64,
    /// D'une entité sans case : pas encore créée, déjà retirée, ou d'une autre génération.
    pub poses_without_slot: u64,
    pub unreadable_messages: u64,
    /// Un `Create` sans case libre : le jeu ne verra pas cette entité bouger.
    pub slots_exhausted: u64,
    pub slots_released: u64,
    /// Une trame RELEASE pour une case qui n'attendait pas cette entité.
    pub bad_releases: u64,
    pub batches_sent: u64,
    pub poses_sent: u64,
    /// Refusé par la voie rapide (crédit, reprise) : repart au battement suivant.
    pub sends_refused: u64,
}

/// Ce que la population laisse toujours au budget : ma pose, celle de mon véhicule et celle de mon corps.
const MINE_RESERVE: usize = 400;

/// Tenues par le fil principal, seul écrivain des cases distantes.
pub(crate) struct Poses {
    table: PoseTable,
    slots: Vec<SlotState>,
    by_netid: HashMap<NetId, u16>,
    /// L'index de chaque NetId qui a une case : une pose compacte ne porte que l'index et 8 bits de génération.
    by_index: HashMap<u32, NetId>,
    /// Les cases libres, dans l'ordre où elles le sont devenues : une case rendue n'est redonnée qu'après les autres.
    free_list: VecDeque<u16>,
    /// (NetId, mandat, séquence) de la dernière pose envoyée de chaque case locale.
    sent: [Option<(NetId, u32, u32)>; LOCAL_SLOTS],
    /// Dans la population, la case qui part la première : celle qui attend depuis le dernier battement.
    next_population: usize,
    /// La plus haute version de lot que le serveur lit (ses propres lots le disent).
    server_reads: u8,
    pub counters: PoseCounters,
}

impl Poses {
    pub(crate) fn new(table: PoseTable) -> Poses {
        Poses {
            table,
            slots: vec![SlotState::Free; REMOTE_SLOTS],
            by_netid: HashMap::new(),
            by_index: HashMap::new(),
            free_list: (0..REMOTE_SLOTS as u16).collect(),
            sent: [None; LOCAL_SLOTS],
            next_population: 0,
            server_reads: 0,
            counters: PoseCounters::default(),
        }
    }

    /// Hors de la table : rien (jamais la case locale 0, que le jeu écrit seul).
    fn index(slot: u16) -> Option<usize> {
        PoseTable::remote(slot).ok()
    }

    /// Avant qu'il passe au jeu : un `Create` y prend sa case. Un message illisible passe tel quel, le jeu le refusera.
    pub(crate) fn message(&mut self, payload: &Arc<[u8]>) -> Arc<[u8]> {
        let m = match EntityMessage::from_bytes(payload) {
            Ok(m) => m,
            Err(_) => {
                self.counters.unreadable_messages += 1;
                return payload.clone();
            }
        };
        match m {
            EntityMessage::Create { netid, epoch, kind, model, owner, instance, pose, .. } => {
                let slot = self.create(netid, epoch, &pose);
                EntityMessage::Create { netid, epoch, kind, model, owner, instance, slot, pose }.to_bytes().into()
            }
            EntityMessage::Remove { netid } => {
                if let Some(slot) = self.by_netid.remove(&netid) {
                    self.slots[usize::from(slot)] = SlotState::ToRelease { netid };
                }
                if self.by_index.get(&netid.index) == Some(&netid) {
                    self.by_index.remove(&netid.index);
                }
                payload.clone()
            }
            EntityMessage::Ownership { netid, epoch, .. } => {
                if let Some(&slot) = self.by_netid.get(&netid)
                    && let SlotState::Occupied { min_epoch, .. } = &mut self.slots[usize::from(slot)]
                {
                    *min_epoch = (*min_epoch).max(epoch);
                }
                payload.clone()
            }
            EntityMessage::Welcome { .. }
            | EntityMessage::Seat { .. }
            | EntityMessage::PedModel { .. }
            | EntityMessage::Drive { .. }
            | EntityMessage::Driving { .. }
            | EntityMessage::Look { .. }
            | EntityMessage::Clothes { .. }
            | EntityMessage::Held { .. }
            | EntityMessage::Weapon { .. }
            | EntityMessage::Hands { .. }
            | EntityMessage::Door { .. }
            | EntityMessage::Blast { .. }
            | EntityMessage::Glass { .. }
            | EntityMessage::Player { .. }
            | EntityMessage::Speech { .. }
            | EntityMessage::Aboard { .. }
            | EntityMessage::Flight { .. }
            | EntityMessage::Loose { .. }
            | EntityMessage::Dropped { .. }
            | EntityMessage::Hit { .. }
            | EntityMessage::Act { .. }
            | EntityMessage::Clip { .. }
            | EntityMessage::Body { .. }
            | EntityMessage::Spawn { .. }
            | EntityMessage::Spawned { .. }
            | EntityMessage::Despawn { .. }
            | EntityMessage::Strike { .. }
            | EntityMessage::Board { .. }
            | EntityMessage::VehicleLook { .. }
            | EntityMessage::VehicleWear { .. }
            | EntityMessage::VehicleHit { .. }
            | EntityMessage::Aim { .. } => payload.clone(),
        }
    }

    /// Une entité qui revient après une reprise garde sa case et repart de zéro ; sa première pose y est écrite.
    fn create(&mut self, netid: NetId, epoch: u32, pose: &Pose) -> u16 {
        let slot = match self.by_netid.get(&netid) {
            Some(&slot) => slot,
            None => match self.free_list.pop_front() {
                Some(slot) => {
                    self.by_netid.insert(netid, slot);
                    self.by_index.insert(netid.index, netid);
                    slot
                }
                None => {
                    self.counters.slots_exhausted += 1;
                    return NO_SLOT;
                }
            },
        };
        if let Some(i) = Poses::index(slot) {
            let _ = self.table.occupy(i, netid);
        }
        self.slots[usize::from(slot)] = SlotState::Occupied { netid, min_epoch: epoch, latest: None, capture: None };
        self.apply(slot, pose);
        slot
    }

    /// Écrit une pose dans sa case, si elle est plus récente que la dernière écrite.
    fn apply(&mut self, slot: u16, pose: &Pose) {
        let e = *pose.header();
        let SlotState::Occupied { netid, min_epoch, latest, capture } = &mut self.slots[usize::from(slot)] else {
            self.counters.poses_without_slot += 1;
            return;
        };
        if e.netid != *netid {
            self.counters.poses_without_slot += 1;
            return;
        }
        let stale = e.epoch < *min_epoch
            || latest.is_some_and(|(m, s)| e.epoch < m || (e.epoch == m && e.sequence <= s));
        if stale {
            self.counters.stale_poses += 1;
            return;
        }
        if Poses::index(slot).is_some_and(|i| self.table.put(i, pose).is_ok()) {
            *latest = Some((e.epoch, e.sequence));
            *capture = Some((e.tick, e.offset_us));
            self.counters.poses_written += 1;
        }
    }

    /// Une pose compacte, remise en pose complète : écrite si elle est capturée après la dernière écrite, avec la
    /// séquence qui suit la dernière (le jeu ne lit que des séquences qui montent).
    fn apply_compact(&mut self, slot: u16, c: &CompactPed, batch_tick: u32) {
        let SlotState::Occupied { netid, min_epoch, latest, capture } = &mut self.slots[usize::from(slot)] else {
            self.counters.poses_without_slot += 1;
            return;
        };
        if !c.is_of(*netid) {
            self.counters.poses_without_slot += 1;
            return;
        }
        let known = latest.map_or(*min_epoch, |(m, _)| m.max(*min_epoch));
        let mut p = c.expand(*netid, known, batch_tick);
        let e = &mut p.header;
        let same_epoch = latest.is_some_and(|(m, _)| m == e.epoch);
        let not_after = capture.is_some_and(|(t, o)| {
            let d = e.tick.wrapping_sub(t) as i32;
            d < 0 || (d == 0 && e.offset_us <= o)
        });
        if e.epoch < *min_epoch || latest.is_some_and(|(m, _)| e.epoch < m) || (same_epoch && not_after) {
            self.counters.stale_poses += 1;
            return;
        }
        e.sequence = match *latest {
            Some((m, s)) if m == e.epoch => s.wrapping_add(1),
            _ => 1,
        };
        let (epoch, sequence, tick, offset_us) = (e.epoch, e.sequence, e.tick, e.offset_us);
        if Poses::index(slot).is_some_and(|i| self.table.put(i, &Pose::Ped(p)).is_ok()) {
            *latest = Some((epoch, sequence));
            *capture = Some((tick, offset_us));
            self.counters.poses_written += 1;
        }
    }

    /// Du jeu : la pose de mon corps prend la voie rapide tout de suite (un battement d'attente de plus se verrait), vers un serveur
    /// qui lit ces lots. Faux : un autre message, à envoyer tel quel.
    pub(crate) fn send_body(&mut self, payload: &[u8], send: impl FnOnce(&[u8]) -> bool) -> bool {
        let Ok(EntityMessage::Body { ped, body }) = EntityMessage::from_bytes(payload) else { return false };
        if self.server_reads >= VERSION_BODY {
            let mut batch = Vec::new();
            write_bodies(0, [(ped, &body)].into_iter(), BATCH_MAX, &mut batch);
            self.counters.batches_sent += u64::from(send(&batch));
        }
        true
    }

    /// Les corps d'un lot, à donner au jeu ; les poses d'un autre vont dans leurs cases.
    pub(crate) fn batch(&mut self, batch: &[u8]) -> Vec<EntityMessage> {
        if batch.first() == Some(&VERSION_BODY) {
            let Ok((header, bodies)) = read_bodies(batch) else {
                self.counters.unreadable_batches += 1;
                return Vec::new();
            };
            self.server_reads = header.reads;
            self.counters.batches_received += 1;
            return bodies.into_iter().filter(|(id, _)| self.by_netid.contains_key(id)).map(|(ped, body)| EntityMessage::Body { ped, body }).collect();
        }
        let Ok((header, entries)) = read_any_batch(batch) else {
            self.counters.unreadable_batches += 1;
            return Vec::new();
        };
        self.server_reads = header.reads;
        self.counters.batches_received += 1;
        for entry in &entries {
            match entry {
                Entry::Full(pose) => match self.by_netid.get(&pose.header().netid) {
                    Some(&slot) => self.apply(slot, pose),
                    None => self.counters.poses_without_slot += 1,
                },
                Entry::CompactPed(c) => match self.by_index.get(&c.index).and_then(|n| self.by_netid.get(n)) {
                    Some(&slot) => self.apply_compact(slot, c, header.tick),
                    None => self.counters.poses_without_slot += 1,
                },
            }
        }
        Vec::new()
    }

    /// Libérée seulement si elle attendait cette entité ; elle resert après les autres cases libres.
    pub(crate) fn released(&mut self, slot: u16, netid: NetId) {
        let expected = self.slots.get(usize::from(slot)) == Some(&SlotState::ToRelease { netid });
        if !expected {
            self.counters.bad_releases += 1;
            return;
        }
        if let Some(i) = Poses::index(slot) {
            let _ = self.table.free(i);
        }
        self.slots[usize::from(slot)] = SlotState::Free;
        self.free_list.push_back(slot);
        self.counters.slots_released += 1;
    }

    /// La pose de la case locale `k`, si elle a changé depuis le dernier envoi.
    fn changed(&self, k: usize) -> Option<(Pose, (NetId, u32, u32))> {
        let slot = self.table.read(PoseTable::local(k).ok()?).ok()?;
        let pose = *slot.latest().filter(|_| slot.occupied)?;
        let e = pose.header();
        let c = (e.netid, e.epoch, e.sequence);
        (Some(c) != self.sent[k]).then_some((pose, c))
    }

    /// Les cases locales changées depuis le dernier envoi. Les miennes d'abord, dans leur propre lot ; puis la population partagée, en
    /// autant de lots qu'il faut, tant qu'il reste MINE_RESERVE au budget (`credit`) pour mon personnage et son corps : les cases qui
    /// n'ont pas pu partir passent les premières au battement d'après. `send` rend faux si un lot est refusé : il repart de même.
    pub(crate) fn tick(&mut self, credit: impl Fn() -> usize, mut send: impl FnMut(&[u8]) -> bool) {
        let mut poses: Vec<Pose> = Vec::new();
        let mut keys: Vec<(usize, (NetId, u32, u32))> = Vec::new();
        for k in 0..POPULATION_FIRST {
            if let Some((pose, c)) = self.changed(k) {
                poses.push(pose);
                keys.push((k, c));
            }
        }
        if !self.flush(&mut poses, &mut keys, &mut send) {
            return;
        }
        let first = self.next_population;
        let mut waiting = (0..POPULATION_SLOTS).map(|i| POPULATION_FIRST + (first + i) % POPULATION_SLOTS).peekable();
        while waiting.peek().is_some() {
            let max = credit().saturating_sub(MINE_RESERVE).min(BATCH_MAX);
            let mut size = BATCH_HEADER_SIZE;
            while let Some(&k) = waiting.peek() {
                if let Some((pose, c)) = self.changed(k) {
                    if size + pose.size() > max {
                        self.next_population = k - POPULATION_FIRST;
                        break;
                    }
                    size += pose.size();
                    poses.push(pose);
                    keys.push((k, c));
                }
                waiting.next();
            }
            if poses.is_empty() || !self.flush(&mut poses, &mut keys, &mut send) {
                return;
            }
        }
    }

    /// Un lot envoyé ; ses cases notées envoyées. Faux s'il est refusé.
    fn flush(&mut self, poses: &mut Vec<Pose>, keys: &mut Vec<(usize, (NetId, u32, u32))>, send: &mut impl FnMut(&[u8]) -> bool) -> bool {
        if poses.is_empty() {
            return true;
        }
        let Ok(batch) = write_batch(0, poses) else {
            poses.clear();
            keys.clear();
            return true;
        };
        if !send(&batch) {
            self.counters.sends_refused += 1;
            return false;
        }
        for (k, c) in keys.drain(..) {
            self.sent[k] = Some(c);
        }
        self.counters.batches_sent += 1;
        self.counters.poses_sent += poses.len() as u64;
        poses.clear();
        true
    }

    /// Les cases gardent leur entité et oublient leurs poses ; ma dernière pose locale repart au prochain battement.
    pub(crate) fn resume(&mut self) {
        for (slot, state) in self.slots.iter().enumerate() {
            if matches!(state, SlotState::Occupied { .. })
                && let Some(i) = Poses::index(slot as u16)
            {
                let _ = self.table.forget(i);
            }
        }
        self.sent = [None; LOCAL_SLOTS];
    }

    #[cfg(test)]
    fn to_release(&self) -> usize {
        self.slots.iter().filter(|e| matches!(e, SlotState::ToRelease { .. })).count()
    }
}

#[cfg(test)]
mod tests {
    use macca_link::table::{LOCAL_PED, LOCAL_VEHICLE, HeapTable};
    use macca_sync::{Gait, Header, KIND_PED, PedPose, VehiclePose, read_batch};

    use super::*;

    fn ped(netid: NetId, epoch: u32, sequence: u32) -> Pose {
        Pose::Ped(PedPose {
            header: Header { netid, epoch, sequence, tick: 1000 + sequence, offset_us: 0 },
            flags: 0,
            gait: Gait::Run,
            heading: 0,
            position: [sequence as f32, 0.0, 0.0],
            velocity: [0; 3],
        })
    }

    fn vehicle(netid: NetId, sequence: u32) -> Pose {
        Pose::Vehicle(VehiclePose {
            header: Header { netid, epoch: 1, sequence, tick: sequence, offset_us: 0 },
            flags: 0,
            position: [0.0; 3],
            rotation: [0; 3],
            velocity: [0; 3],
            angular_velocity: [0; 3],
            steering: 0,
            throttle: 0,
            brake: 0,
        })
    }

    fn create(netid: NetId, epoch: u32) -> Arc<[u8]> {
        EntityMessage::Create {
            netid,
            epoch,
            kind: KIND_PED,
            model: 7,
            owner: 2,
            instance: 0,
            slot: NO_SLOT,
            pose: ped(netid, epoch, 1),
        }
        .to_bytes()
        .into()
    }

    /// La case d'un `Create` relayé au jeu.
    fn slot_of(payload: &[u8]) -> u16 {
        match EntityMessage::from_bytes(payload).unwrap() {
            EntityMessage::Create { slot, .. } => slot,
            other => panic!("{other:?}"),
        }
    }

    fn sequences(t: &PoseTable, slot: u16) -> Vec<u32> {
        t.read(PoseTable::remote(slot).unwrap()).unwrap().poses.iter().flatten().map(|p| p.header().sequence).collect()
    }

    /// Une case retirée attend que le jeu la rende, puis ne resert qu'après les autres.
    #[test]
    fn slot_lifecycle() {
        let heap = HeapTable::new();
        let t = heap.table();
        let mut p = Poses::new(t);
        let a = NetId { index: 10, generation: 1 };
        let relayed = p.message(&create(a, 1));
        let slot = slot_of(&relayed);
        assert_eq!(slot, 0);
        let got = t.read(PoseTable::remote(slot).unwrap()).unwrap();
        assert_eq!((got.netid, got.count), (a, 1), "la première pose du Créer est dans la case");
        for s in 2..=6 {
            p.batch(&write_batch(5, &[ped(a, 1, s)]).unwrap());
        }
        assert_eq!(sequences(&t, slot), [6, 5, 4, 3]);
        // `Remove` : la case attend d'être rendue, ses poses ne bougent plus, un autre `Create` prend une autre case.
        let remove: Arc<[u8]> = EntityMessage::Remove { netid: a }.to_bytes().into();
        assert_eq!(&*p.message(&remove), &*remove, "le Retirer passe tel quel");
        p.batch(&write_batch(5, &[ped(a, 1, 7)]).unwrap());
        assert_eq!(sequences(&t, slot), [6, 5, 4, 3]);
        assert_eq!(p.to_release(), 1);
        let b = NetId { index: 11, generation: 1 };
        assert_eq!(slot_of(&p.message(&create(b, 1))), 1);
        // Un RELEASE faux (autre entité, autre case) ne libère rien ; le bon la libère.
        p.released(slot, b);
        p.released(5, a);
        assert_eq!(p.counters.bad_releases, 2);
        p.released(slot, a);
        assert!(!t.read(PoseTable::remote(slot).unwrap()).unwrap().occupied);
        assert_eq!(p.to_release(), 0);
        // La case rendue ne resert qu'après les 510 autres.
        let c = NetId { index: 12, generation: 1 };
        assert_eq!(slot_of(&p.message(&create(c, 1))), 2);
    }

    /// Mon corps ne part que vers un serveur qui lit ces lots ; celui d'un joueur connu va au jeu.
    #[test]
    fn bodies_go_both_ways() {
        let heap = HeapTable::new();
        let mut p = Poses::new(heap.table());
        let a = NetId { index: 10, generation: 1 };
        p.message(&create(a, 1));
        let body = macca_sync::Body { time_ms: 5, frame: macca_sync::Frame::Ped, root: [0, 0, -900], turns: [7; macca_sync::BODY_BONES], grip: None };
        let mine = EntityMessage::Body { ped: NetId { index: 1, generation: 1 }, body };
        assert!(p.send_body(&mine.to_bytes(), |_| panic!("un serveur d'avant, ou inconnu")));
        assert!(!p.send_body(&EntityMessage::Remove { netid: a }.to_bytes(), |_| true), "un autre message part tel quel");
        // Un lot du serveur dit qu'il lit la version 3.
        let mut batch = Vec::new();
        write_bodies(9, [(a, &body), (NetId { index: 99, generation: 1 }, &body)].into_iter(), BATCH_MAX, &mut batch);
        assert_eq!(p.batch(&batch), [EntityMessage::Body { ped: a, body }], "l'inconnu est laissé");
        let mut sent = Vec::new();
        assert!(p.send_body(&mine.to_bytes(), |b| { sent = b.to_vec(); true }));
        assert_eq!(read_bodies(&sent).unwrap().1, [(NetId { index: 1, generation: 1 }, body)]);
    }

    /// Un nouveau mandat repart de sa propre séquence.
    #[test]
    fn no_stale_pose_is_applied() {
        let heap = HeapTable::new();
        let t = heap.table();
        let mut p = Poses::new(t);
        let a = NetId { index: 3, generation: 2 };
        let slot = slot_of(&p.message(&create(a, 1)));
        p.batch(&write_batch(0, &[ped(a, 1, 10)]).unwrap());
        p.batch(&write_batch(0, &[ped(a, 1, 9), ped(a, 1, 10)]).unwrap());
        assert_eq!(p.counters.stale_poses, 2, "une séquence plus vieille, ou la même");
        p.batch(&write_batch(0, &[ped(NetId { index: 3, generation: 1 }, 1, 50)]).unwrap());
        assert_eq!(p.counters.poses_without_slot, 1, "une autre génération");
        // Un nouveau mandat (le volant change de main) : sa séquence repart de 1 ; l'ancien n'écrit plus.
        let epoch: Arc<[u8]> =
            EntityMessage::Ownership { netid: a, epoch: 2, owner: 4, effective_tick: 0 }.to_bytes().into();
        p.message(&epoch);
        p.batch(&write_batch(0, &[ped(a, 1, 11)]).unwrap());
        p.batch(&write_batch(0, &[ped(a, 2, 1)]).unwrap());
        assert_eq!(sequences(&t, slot)[0], 1);
        assert_eq!(p.counters.stale_poses, 3);
        // Une reprise : les poses sont oubliées, l'entité reste ; une pose plus vieille que la dernière reste écartée.
        p.resume();
        let got = t.read(PoseTable::remote(slot).unwrap()).unwrap();
        assert!(got.occupied && got.netid == a && got.latest().is_none());
        p.batch(&write_batch(0, &[ped(a, 2, 1)]).unwrap());
        assert_eq!(p.counters.stale_poses, 4);
        p.batch(&write_batch(0, &[ped(a, 2, 2)]).unwrap());
        assert_eq!(sequences(&t, slot), [2]);
        // La base initiale renvoyée : la même case, repartie de zéro avec la pose du `Create`.
        assert_eq!(slot_of(&p.message(&create(a, 2))), slot);
        assert_eq!(sequences(&t, slot), [1]);
        // Un lot illisible, un message illisible : comptés, sans panique.
        p.batch(&[1, 2, 3]);
        let unreadable: Arc<[u8]> = vec![9u8; 4].into();
        assert_eq!(&*p.message(&unreadable), &*unreadable);
        assert_eq!((p.counters.unreadable_batches, p.counters.unreadable_messages), (1, 1));
    }

    /// Un lot compact (serveur 0.0.4) : remis en poses complètes, dans l'ordre des heures de capture, la séquence
    /// à la suite de la dernière.
    #[test]
    fn compact_poses_are_expanded_in_capture_order() {
        use macca_sync::{VERSION_COMPACT, batch_header};
        let compact = |tick: u32, poses: &[Pose]| {
            let mut b = batch_header(VERSION_COMPACT, poses.len() as u8, tick).to_vec();
            for pose in poses {
                let Pose::Ped(x) = pose else { unreachable!() };
                CompactPed::from_pose(x).write(&mut b);
            }
            b
        };
        let heap = HeapTable::new();
        let t = heap.table();
        let mut p = Poses::new(t);
        let a = NetId { index: 70_000, generation: 300 };
        let slot = slot_of(&p.message(&create(a, 1)));
        assert_eq!(sequences(&t, slot), [1]);
        // Capturée au battement 1 012 (la pose de test prend 1 000 + sa séquence), le lot part au battement 1 015.
        p.batch(&compact(1015, &[ped(a, 1, 12)]));
        let got = t.read(PoseTable::remote(slot).unwrap()).unwrap();
        let latest = got.latest().unwrap();
        assert_eq!((latest.header().netid, latest.header().epoch, latest.header().sequence), (a, 1, 2));
        assert_eq!((latest.header().tick, latest.position()), (1012, [12.0, 0.0, 0.0]));
        // Plus vieille ou du même instant : écartée ; plus récente : écrite, séquence 3.
        p.batch(&compact(1016, &[ped(a, 1, 11), ped(a, 1, 12)]));
        assert_eq!(p.counters.stale_poses, 2);
        p.batch(&compact(1016, &[ped(a, 1, 14)]));
        assert_eq!(t.read(PoseTable::remote(slot).unwrap()).unwrap().latest().unwrap().header().sequence, 3);
        // Une autre génération sur le même index : sans case.
        p.batch(&compact(1016, &[ped(NetId { index: 70_000, generation: 301 }, 1, 20)]));
        assert_eq!(p.counters.poses_without_slot, 1);
        // Un lot de version 1 se lit toujours.
        p.batch(&write_batch(0, &[ped(a, 1, 30)]).unwrap());
        assert_eq!(t.read(PoseTable::remote(slot).unwrap()).unwrap().latest().unwrap().header().sequence, 30);
    }

    /// Le `Create` passe sans case ([`NO_SLOT`]), et compté.
    #[test]
    fn no_free_slot() {
        let heap = HeapTable::new();
        let mut p = Poses::new(heap.table());
        for i in 0..REMOTE_SLOTS as u32 {
            assert_ne!(slot_of(&p.message(&create(NetId { index: i + 1, generation: 1 }, 1))), NO_SLOT);
        }
        assert_eq!(slot_of(&p.message(&create(NetId { index: 9999, generation: 1 }, 1))), NO_SLOT);
        assert_eq!(p.counters.slots_exhausted, 1);
    }

    /// Refusé, le lot repart au battement suivant.
    #[test]
    fn a_shared_population_goes_in_several_batches() {
        let heap = HeapTable::new();
        let t = heap.table();
        let mut p = Poses::new(t);
        for i in 0..40u32 {
            let slot = macca_link::table::POPULATION_FIRST + i as usize;
            t.put(PoseTable::local(slot).unwrap(), &ped(NetId { index: 10 + i, generation: 1 }, 1, 1)).unwrap();
        }
        let mut batches = Vec::new();
        p.tick(|| usize::MAX, |l| {
            batches.push(read_batch(l).unwrap().1.len());
            true
        });
        assert_eq!(batches.iter().sum::<usize>(), 40);
        assert!(batches.len() >= 2 && batches.iter().all(|&n| n <= 24), "{batches:?}");
        p.tick(|| usize::MAX, |_| panic!("rien n'a changé"));
    }

    /// Un budget presque vide : ma pose part, la population attend, puis reprend où elle s'était arrêtée.
    #[test]
    fn my_pose_goes_before_the_population() {
        let heap = HeapTable::new();
        let t = heap.table();
        let mut p = Poses::new(t);
        let put = |sequence: u32| {
            t.put(PoseTable::local(LOCAL_PED).unwrap(), &ped(NetId { index: 1, generation: 1 }, 1, sequence)).unwrap();
            for i in 0..40u32 {
                let slot = POPULATION_FIRST + i as usize;
                t.put(PoseTable::local(slot).unwrap(), &ped(NetId { index: 10 + i, generation: 1 }, 1, sequence)).unwrap();
            }
        };
        let tick = |p: &mut Poses, budget: usize| {
            let left = std::cell::Cell::new(budget);
            let mut sent = Vec::new();
            p.tick(|| left.get(), |l| {
                left.set(left.get().saturating_sub(l.len()));
                sent.extend(read_batch(l).unwrap().1.iter().map(|p| p.header().netid.index));
                true
            });
            sent
        };
        put(1);
        assert_eq!(tick(&mut p, 300), [1], "la mienne seule");
        let some = tick(&mut p, 1000);
        assert_eq!(some, (10..10 + some.len() as u32).collect::<Vec<_>>());
        assert!((5..15).contains(&some.len()), "{some:?}");
        put(2);
        let next = tick(&mut p, 1000);
        assert_eq!(next[..2], [1, 10 + some.len() as u32], "la mienne, puis celle qui attendait");
    }

    #[test]
    fn tick_sends_only_changes() {
        let heap = HeapTable::new();
        let t = heap.table();
        let mut p = Poses::new(t);
        let mut sends: Vec<Vec<u8>> = Vec::new();
        p.tick(|| usize::MAX, |l| {
            sends.push(l.to_vec());
            true
        });
        assert!(sends.is_empty(), "rien dans les cases locales");
        let me = NetId { index: 1, generation: 1 };
        let car = NetId { index: 2, generation: 1 };
        t.put(PoseTable::local(LOCAL_PED).unwrap(), &ped(me, 1, 1)).unwrap();
        t.put(PoseTable::local(LOCAL_VEHICLE).unwrap(), &vehicle(car, 1)).unwrap();
        let send = |p: &mut Poses| {
            let mut batch = None;
            p.tick(|| usize::MAX, |l| {
                batch = Some(read_batch(l).unwrap().1);
                true
            });
            batch
        };
        assert_eq!(send(&mut p).map(|l| l.len()), Some(2));
        assert_eq!(send(&mut p), None, "rien n'a changé");
        t.put(PoseTable::local(LOCAL_PED).unwrap(), &ped(me, 1, 2)).unwrap();
        assert_eq!(send(&mut p), Some(vec![ped(me, 1, 2)]));
        // Refusé (le crédit) : la pose repart au battement suivant.
        t.put(PoseTable::local(LOCAL_PED).unwrap(), &ped(me, 1, 3)).unwrap();
        p.tick(|| usize::MAX, |_| false);
        assert_eq!(p.counters.sends_refused, 1);
        assert_eq!(send(&mut p), Some(vec![ped(me, 1, 3)]));
        // Je ne conduis plus : la case du véhicule est libérée, rien ne part pour elle.
        t.free(PoseTable::local(LOCAL_VEHICLE).unwrap()).unwrap();
        assert_eq!(send(&mut p), None);
        // Après une reprise, la dernière pose locale repart.
        p.resume();
        assert_eq!(send(&mut p), Some(vec![ped(me, 1, 3)]));
        assert_eq!((p.counters.batches_sent, p.counters.poses_sent), (4, 5));
    }
}
