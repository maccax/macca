//! Les poses entre la voie rapide et la table de la liaison. Un `Create` reçoit une case distante libre, un `Remove`
//! la garde jusqu'à ce que le jeu la rende (trame RELEASE), et chaque pose d'un lot va dans la case de son NetId.
//! Aucune pose ne crée une entité.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use macca_link::table::{REMOTE_SLOTS, LOCAL_SLOTS, POPULATION_FIRST, PoseTable};
use macca_sync::{KIND_OBJECT, VERSION_BODY, read_bodies, write_bodies, BATCH_HEADER_SIZE, BATCH_MAX, NO_SLOT, CompactPed, Entry, EntityMessage, NetId, Pose, write_batch, read_any_batch};

/// Ce que `macca-net` sait d'une case distante.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SlotState {
    Free,
    Occupied {
        netid: NetId,
        kind: u8,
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
    /// Dernière prise rabattue avant le premier lot. Seule la déclaration
    /// d'origine fait foi pour son heure et son mandat.
    first_grip: Option<Arc<[u8]>>,
    pending_tick: Option<u32>,
    /// Un seul départ sans numéro sur la voie fiable avant négociation ou avec un ancien serveur.
    legacy_drive: Option<u32>,
    legacy_done: Option<u32>,
    // Une confirmation de place sur une voiture connue ne répond pas à une création.
    explicit_driver: Option<NetId>,
    /// Seul le changement de mandat de mon personnage marque une transition d'instance.
    local_ped: Option<(NetId, u32)>,
    body_since: Option<u32>,
    pub counters: PoseCounters,
    #[cfg(debug_assertions)]
    pub(crate) trace_player: u32,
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
            first_grip: None,
            pending_tick: None,
            legacy_drive: None,
            legacy_done: None,
            explicit_driver: None,
            local_ped: None,
            body_since: None,
            counters: PoseCounters::default(),
            #[cfg(debug_assertions)]
            trace_player: 0,
        }
    }

    /// Hors de la table : rien (jamais la case locale 0, que le jeu écrit seul).
    fn index(slot: u16) -> Option<usize> {
        PoseTable::remote(slot).ok()
    }

    /// Avant qu'il passe au jeu : un `Create` y prend sa case. Un message illisible passe tel quel, le jeu le refusera.
    /// La confirmation d'un stationnement s'arrête dans la table des poses.
    pub(crate) fn message(&mut self, payload: &Arc<[u8]>) -> Option<Arc<[u8]>> {
        let m = match EntityMessage::from_bytes(payload) {
            Ok(m) => m,
            Err(_) => {
                self.counters.unreadable_messages += 1;
                return Some(payload.clone());
            }
        };
        Some(match m {
            EntityMessage::Parked { vehicle, epoch, tick, flags, position, rotation } => {
                if let Some(&slot) = self.by_netid.get(&vehicle) {
                    let header = macca_sync::Header { netid: vehicle, epoch, tick, ..Default::default() };
                    let pose = macca_sync::VehiclePose { header, flags, position, rotation, ..Default::default() };
                    self.apply(slot, &Pose::Vehicle(pose));
                } else {
                    self.counters.poses_without_slot += 1;
                }
                return None;
            }
            // Un objet n'envoie pas de poses : aucune case, sinon ils prendraient celles des joueurs.
            EntityMessage::Create { kind: KIND_OBJECT, .. } => payload.clone(),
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
            EntityMessage::Ownership { netid, epoch, owner, effective_tick } => {
                if let Some((id, old)) = self.local_ped
                    && netid == id && owner != 0 && epoch != 0 && (epoch.wrapping_sub(old) as i32) > 0
                {
                    self.local_ped = Some((netid, epoch));
                    self.first_grip = None;
                    self.body_since = Some(effective_tick);
                }
                if let Some(&slot) = self.by_netid.get(&netid)
                    && let SlotState::Occupied { min_epoch, .. } = &mut self.slots[usize::from(slot)]
                {
                    *min_epoch = (*min_epoch).max(epoch);
                }
                payload.clone()
            }
            EntityMessage::Welcome { netid, epoch } => {
                self.first_grip = None;
                if self.local_ped.is_some_and(|(id, _)| id != netid) {
                    self.body_since = None;
                    self.legacy_drive = None;
                    self.legacy_done = None;
                    self.explicit_driver = None;
                }
                self.local_ped = Some((netid, epoch));
                payload.clone()
            }
            EntityMessage::Driving { vehicle, .. } if self.explicit_driver == Some(vehicle) => {
                self.explicit_driver = None;
                payload.clone()
            }
            EntityMessage::Driving { vehicle, epoch } if !self.by_netid.contains_key(&vehicle)
                && let Some(token) = self.legacy_drive.take() =>
            {
                self.legacy_done = Some(token);
                EntityMessage::DrivingNew { vehicle, epoch, token }.to_bytes().into()
            }
            EntityMessage::Seat { .. }
            | EntityMessage::PedModel { .. }
            | EntityMessage::SpawnScripted { .. }
            | EntityMessage::SpawnRefused { .. }
            | EntityMessage::Control { .. }
            | EntityMessage::Push { .. }
            | EntityMessage::Scripted { .. }
            | EntityMessage::Owner { .. }
            | EntityMessage::ObjectAt { .. }
            | EntityMessage::ObjectOn { .. }
            | EntityMessage::Style { .. }
            | EntityMessage::Frozen { .. }
            | EntityMessage::Drive { .. }
            | EntityMessage::DriveNew { .. }
            | EntityMessage::DrivingNew { .. }
            | EntityMessage::Driving { .. }
            | EntityMessage::Look { .. }
            | EntityMessage::Clothes { .. }
            | EntityMessage::Appearance { .. }
            | EntityMessage::Opacity { .. }
            | EntityMessage::Moisture { .. }
            | EntityMessage::Held { .. }
            | EntityMessage::HeldAt { .. }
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
            | EntityMessage::HitAt { .. }
            | EntityMessage::Act { .. }
            | EntityMessage::PhoneAt { .. }
            | EntityMessage::Clip { .. }
            | EntityMessage::Clips { .. }
            | EntityMessage::Body { .. }
            | EntityMessage::Spawn { .. }
            | EntityMessage::Spawned { .. }
            | EntityMessage::Despawn { .. }
            | EntityMessage::Source { .. }
            | EntityMessage::Release { .. }
            | EntityMessage::Strike { .. }
            | EntityMessage::Board { .. }
            | EntityMessage::Evict { .. }
            | EntityMessage::Rules { .. }
            | EntityMessage::VehicleLook { .. }
            | EntityMessage::VehicleWear { .. }
            | EntityMessage::VehicleParts { .. }
            | EntityMessage::VehicleHit { .. }
            | EntityMessage::Aim { .. } => payload.clone(),
        })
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
        self.slots[usize::from(slot)] = SlotState::Occupied { netid, kind: pose.kind(), min_epoch: epoch, latest: None, capture: None };
        self.apply(slot, pose);
        slot
    }

    /// Écrit une pose dans sa case, si elle est plus récente que la dernière écrite.
    fn apply(&mut self, slot: u16, pose: &Pose) {
        let e = *pose.header();
        let SlotState::Occupied { netid, kind, min_epoch, latest, capture } = &mut self.slots[usize::from(slot)] else {
            self.counters.poses_without_slot += 1;
            return;
        };
        if e.netid != *netid || pose.kind() != *kind {
            self.counters.poses_without_slot += 1;
            return;
        }
        let stale = e.epoch == 0 || e.epoch < *min_epoch
            || latest.is_some_and(|(m, s)| e.epoch < m || (e.epoch == m && e.sequence <= s));
        if stale {
            self.counters.stale_poses += 1;
            return;
        }
        if Poses::index(slot).is_some_and(|i| self.table.put(i, pose).is_ok()) {
            #[cfg(debug_assertions)]
            macca_network::convoy::published(self.trace_player, pose);
            *latest = Some((e.epoch, e.sequence));
            *capture = Some((e.tick, e.offset_us));
            self.counters.poses_written += 1;
        }
    }

    /// Une pose compacte, remise en pose complète : écrite si elle est capturée après la dernière écrite, avec la
    /// séquence qui suit la dernière (le jeu ne lit que des séquences qui montent).
    fn apply_compact(&mut self, slot: u16, c: &CompactPed, batch_tick: u32) {
        let SlotState::Occupied { netid, kind: macca_sync::KIND_PED, min_epoch, latest, capture } = &mut self.slots[usize::from(slot)] else {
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
        if e.epoch == 0 || e.epoch < known || (same_epoch && not_after) {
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

    /// Ne retenir une demande qu'après acceptation dans la file fiable.
    pub(crate) fn forward(&mut self, payload: Arc<[u8]>, fast: impl FnOnce(&[u8]) -> bool, queue: impl FnOnce(Arc<[u8]>) -> bool) {
        let previous = (self.legacy_drive, self.explicit_driver);
        if let Some(message) = self.outgoing(payload, fast) && !queue(message) {
            (self.legacy_drive, self.explicit_driver) = previous;
        }
    }

    /// Du jeu vers le serveur. Le corps emprunte la voie rapide, le reste la voie fiable.
    /// Avant la première annonce de capacités, un seul clip suffit à un ancien serveur.
    fn outgoing(&mut self, payload: Arc<[u8]>, send: impl FnOnce(&[u8]) -> bool) -> Option<Arc<[u8]>> {
        match EntityMessage::from_bytes(&payload) {
            Ok(EntityMessage::Body { ped, body }) => {
                if self.server_reads >= VERSION_BODY {
                    let mut batch = Vec::new();
                    write_bodies(0, [(ped, &body)].into_iter(), BATCH_MAX, &mut batch);
                    self.counters.batches_sent += u64::from(send(&batch));
                }
                None
            }
            // Un serveur d'avant les prendrait pour l'apparence et le geste du joueur lui-même.
            Ok(EntityMessage::Clothes { ped, .. } | EntityMessage::Appearance { ped, .. } | EntityMessage::Clips { ped, .. })
                if !ped.is_none() && self.server_reads < macca_sync::READS_STYLE => None,
            Ok(EntityMessage::VehicleParts { .. }) if self.server_reads < macca_sync::READS_PARTS => None,
            Ok(EntityMessage::Push { .. }) if self.server_reads < macca_sync::READS_PUSHED => None,
            Ok(EntityMessage::Clips { ped, clips, .. }) if self.server_reads < macca_sync::READS_SCENE => {
                Some(EntityMessage::Clip { ped, clip: clips.first() }.to_bytes().into())
            }
            Ok(EntityMessage::Held { .. }) => {
                self.first_grip = None;
                Some(payload)
            }
            Ok(EntityMessage::HeldAt { ped, held, epoch, time_ms }) => {
                let translated = held.for_reader(self.server_reads);
                self.first_grip = (self.counters.batches_received == 0 && translated != held).then(|| payload.clone());
                if self.server_reads >= macca_sync::READS_SCENE && translated == held { return Some(payload); }
                let held = translated;
                let message = if self.server_reads < macca_sync::READS_SCENE {
                    EntityMessage::Held { ped, held }
                } else {
                    EntityMessage::HeldAt { ped, held, epoch, time_ms }
                };
                Some(message.to_bytes().into())
            }
            Ok(EntityMessage::PhoneAt { ped, act, .. }) if self.server_reads < macca_sync::READS_SCENE => {
                Some(EntityMessage::Act { ped, act }.to_bytes().into())
            }
            Ok(EntityMessage::HitAt { ped, from, damage, weapon, .. }) if self.server_reads < macca_sync::READS_SCENE => {
                Some(EntityMessage::Hit { ped, from, damage, weapon }.to_bytes().into())
            }
            // Un serveur d'avant ne lit pas le type 48 : toute montée vers la place d'un joueur y était une prise.
            Ok(EntityMessage::Board { ped, vehicle, seat, take: true }) if self.server_reads < macca_sync::READS_RIDE => {
                Some(EntityMessage::Board { ped, vehicle, seat, take: false }.to_bytes().into())
            }
            Ok(EntityMessage::Drive { vehicle, seat: -1, .. }) if !vehicle.is_none() => {
                self.explicit_driver = Some(vehicle);
                Some(payload)
            }
            Ok(EntityMessage::DriveNew { token, model, pose }) => {
                // Ne pas rejouer comme une nouvelle création une relance déjà partie au format ancien.
                if self.legacy_drive == Some(token) || self.legacy_done == Some(token) {
                    return None;
                }
                if self.server_reads >= macca_sync::READS_SCENE {
                    return Some(payload);
                }
                // Même après un long délai, le prochain Driving sans numéro reste celui de la première demande.
                if self.legacy_drive.is_some() { return None; }
                self.legacy_drive = Some(token);
                Some(EntityMessage::Drive { vehicle: NetId::NONE, model, seat: -1, pose: Pose::Vehicle(pose) }.to_bytes().into())
            }
            _ => Some(payload),
        }
    }

    /// Une main stable ne sera pas répétée par le pont. À la première
    /// annonce compatible, rendre la précision perdue avant négociation.
    pub(crate) fn refine_grip(&mut self, queue: impl FnOnce(Arc<[u8]>) -> bool) {
        if self.counters.batches_received == 0 { return; }
        if let Some(payload) = self.first_grip.take() && self.server_reads >= macca_sync::READS_SCENE
            && !queue(payload.clone()) {
            self.first_grip = Some(payload);
        }
    }

    /// Le battement serveur le plus récent depuis la dernière relève.
    pub(crate) fn take_world_tick(&mut self) -> Option<u32> {
        self.pending_tick.take()
    }

    fn received_batch(&mut self, reads: u8, tick: u32) {
        self.server_reads = reads;
        self.counters.batches_received += 1;
        if self.pending_tick.is_none_or(|prior| (tick.wrapping_sub(prior) as i32) > 0) {
            self.pending_tick = Some(tick);
        }
    }

    /// Les corps d'un lot, à donner au jeu. Les poses d'un autre vont dans leurs cases.
    pub(crate) fn batch(&mut self, batch: &[u8]) -> Vec<EntityMessage> {
        if batch.first() == Some(&VERSION_BODY) {
            let Ok((header, bodies)) = read_bodies(batch) else {
                self.counters.unreadable_batches += 1;
                return Vec::new();
            };
            self.received_batch(header.reads, header.tick);
            // Un datagramme peut être doublé par le changement d'instance sur la voie
            // fiable. Même NetId et même case après un transfert en groupe.
            if self.body_since.is_some_and(|start| (header.tick.wrapping_sub(start) as i32) < 0) {
                return Vec::new();
            }
            return bodies.into_iter().filter(|(id, _)| self.by_netid.contains_key(id)).map(|(ped, body)| EntityMessage::Body { ped, body }).collect();
        }
        let Ok((header, entries)) = read_any_batch(batch) else {
            self.counters.unreadable_batches += 1;
            return Vec::new();
        };
        self.received_batch(header.reads, header.tick);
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
        let pose = self.table.read_latest(PoseTable::local(k).ok()?).ok()??;
        let e = pose.header();
        let c = (e.netid, e.epoch, e.sequence);
        (Some(c) != self.sent[k]).then_some((pose, c))
    }

    /// Les cases locales changées depuis le dernier envoi. Les miennes d'abord, dans leur propre lot ; puis la population partagée et les entités de scripts, en
    /// autant de lots qu'il faut, tant qu'il reste MINE_RESERVE au budget pour mon personnage et son corps : les cases qui
    /// n'ont pas pu partir passent les premières au battement d'après. `send` rend faux si un lot est refusé : il repart de même.
    pub(crate) fn tick(&mut self, limits: impl Fn() -> (usize, usize), mut send: impl FnMut(&[u8]) -> bool) {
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
        const SHARED: usize = LOCAL_SLOTS - POPULATION_FIRST;
        let mut waiting = (0..SHARED).map(|i| POPULATION_FIRST + (first + i) % SHARED).peekable();
        while waiting.peek().is_some() {
            let mut limit = None;
            let mut size = BATCH_HEADER_SIZE;
            while let Some(&k) = waiting.peek() {
                if let Some((pose, c)) = self.changed(k) {
                    // La découverte du MTU peut encore être en cours. Le crédit
                    // paie le genre du datagramme en plus de la taille du lot.
                    let max = *limit.get_or_insert_with(|| {
                        let (credit, path) = limits();
                        credit.saturating_sub(MINE_RESERVE + 1).min(path).min(BATCH_MAX)
                    });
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
            let Some(&(start, _)) = keys.first() else { return };
            if !self.flush(&mut poses, &mut keys, &mut send) {
                self.next_population = start - POPULATION_FIRST;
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

    /// Garder la dernière pose encore valide, même celle d'un Create reçu à la reprise.
    /// Le serveur peut ne redire que celle-là, que les compteurs écartent comme doublon.
    pub(crate) fn resume(&mut self) {
        self.first_grip = None;
        for (slot, state) in self.slots.iter().enumerate() {
            let Some(i) = Poses::index(slot as u16) else { continue };
            match state {
                SlotState::Occupied { min_epoch, latest: Some((epoch, _)), .. } if epoch >= min_epoch => {
                    let _ = self.table.keep_latest(i);
                }
                SlotState::Occupied { .. } | SlotState::ToRelease { .. } => {
                    let _ = self.table.forget(i);
                }
                SlotState::Free => {}
            }
        }
        // Ma dernière pose locale repart au prochain battement.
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

    /// Des objets par centaines, vus puis partis : un joueur qui arrive ensuite a toujours sa case.
    #[test]
    fn objects_take_no_slot() {
        let heap = HeapTable::new();
        let mut p = Poses::new(heap.table());
        for index in 1..=2 * REMOTE_SLOTS as u32 {
            let netid = NetId { index, generation: 1 };
            let pose = Pose::Vehicle(macca_sync::VehiclePose::default());
            let m = EntityMessage::Create { netid, epoch: 1, kind: KIND_OBJECT, model: 7, owner: 0, instance: 0, slot: NO_SLOT, pose };
            assert_eq!(slot_of(&p.message(&m.to_bytes().into()).unwrap()), NO_SLOT);
            p.message(&EntityMessage::Remove { netid }.to_bytes().into());
        }
        assert_ne!(slot_of(&p.message(&create(NetId { index: 5000, generation: 1 }, 1)).unwrap()), NO_SLOT);
        assert_eq!(p.counters.slots_exhausted, 0);
    }

    /// Une case retirée attend que le jeu la rende, puis ne resert qu'après les autres.
    #[test]
    fn slot_lifecycle() {
        let heap = HeapTable::new();
        let t = heap.table();
        let mut p = Poses::new(t);
        let a = NetId { index: 10, generation: 1 };
        let relayed = p.message(&create(a, 1)).unwrap();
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
        assert_eq!(&*p.message(&remove).unwrap(), &*remove, "le Retirer passe tel quel");
        p.batch(&write_batch(5, &[ped(a, 1, 7)]).unwrap());
        assert_eq!(sequences(&t, slot), [6, 5, 4, 3]);
        assert_eq!(p.to_release(), 1);
        let b = NetId { index: 11, generation: 1 };
        assert_eq!(slot_of(&p.message(&create(b, 1)).unwrap()), 1);
        // Un RELEASE faux (autre entité, autre case) ne libère rien ; le bon la libère.
        p.released(slot, b);
        p.released(5, a);
        assert_eq!(p.counters.bad_releases, 2);
        p.released(slot, a);
        assert!(!t.read(PoseTable::remote(slot).unwrap()).unwrap().occupied);
        assert_eq!(p.to_release(), 0);
        // La case rendue ne resert qu'après les 510 autres.
        let c = NetId { index: 12, generation: 1 };
        assert_eq!(slot_of(&p.message(&create(c, 1)).unwrap()), 2);
    }

    /// Mon corps ne part que vers un serveur qui lit ces lots ; celui d'un joueur connu va au jeu.
    #[test]
    fn bodies_go_both_ways() {
        let heap = HeapTable::new();
        let mut p = Poses::new(heap.table());
        let a = NetId { index: 10, generation: 1 };
        p.message(&create(a, 1)).unwrap();
        let body = macca_sync::Body { time_ms: 5, frame: macca_sync::Frame::Ped, root: [0, 0, -900], turns: [7; macca_sync::BODY_BONES], grip: None };
        let mine = EntityMessage::Body { ped: NetId { index: 1, generation: 1 }, body };
        assert!(p.outgoing(mine.to_bytes().into(), |_| panic!("un serveur d'avant, ou inconnu")).is_none());
        assert!(p.outgoing(EntityMessage::Remove { netid: a }.to_bytes().into(), |_| true).is_some(), "un autre message part tel quel");
        // Le serveur annonce la capacité de lire les corps.
        let mut batch = Vec::new();
        write_bodies(9, [(a, &body), (NetId { index: 99, generation: 1 }, &body)].into_iter(), BATCH_MAX, &mut batch);
        assert_eq!(p.batch(&batch), [EntityMessage::Body { ped: a, body }], "l'inconnu est laissé");
        assert_eq!(p.take_world_tick(), Some(9));
        p.batch(&batch[..batch.len() - 1]);
        assert_eq!(p.take_world_tick(), None);
        p.batch(&write_batch(15, &[ped(a, 1, 600)]).unwrap());
        p.batch(&batch);
        assert_eq!(p.take_world_tick(), Some(15));
        assert_eq!(p.take_world_tick(), None);
        let mut sent = Vec::new();
        assert!(p.outgoing(mine.to_bytes().into(), |b| { sent = b.to_vec(); true }).is_none());
        assert_eq!(read_bodies(&sent).unwrap().1, [(NetId { index: 1, generation: 1 }, body)]);
    }

    #[test]
    fn delayed_bodies_from_a_previous_instance_do_not_reach_a_reused_slot() {
        let heap = HeapTable::new();
        let mut p = Poses::new(heap.table());
        let me = NetId { index: 2, generation: 3 };
        let other = NetId { index: 10, generation: 1 };
        let welcome = |epoch| EntityMessage::Welcome { netid: me, epoch }.to_bytes().into();
        let change = |netid, epoch, effective_tick| EntityMessage::Ownership { netid, epoch, owner: 1, effective_tick }.to_bytes().into();
        let body = macca_sync::Body { time_ms: 5, frame: macca_sync::Frame::World, root: [0; 3], turns: [7; macca_sync::BODY_BONES], grip: None };
        let batch = |tick| {
            let mut b = Vec::new();
            write_bodies(tick, [(other, &body)].into_iter(), BATCH_MAX, &mut b);
            b
        };
        p.message(&welcome(1)).unwrap();
        let slot = slot_of(&p.message(&create(other, 1)).unwrap());
        p.message(&change(other, 2, 15)).unwrap();
        assert_eq!(p.batch(&batch(14)).len(), 1, "le conducteur change ailleurs");
        p.message(&change(me, 2, u32::MAX)).unwrap();
        assert_eq!(slot_of(&p.message(&create(other, 2)).unwrap()), slot);
        p.message(&welcome(2)).unwrap();
        p.message(&change(me, 2, 0)).unwrap();
        p.resume();
        assert!(p.batch(&batch(u32::MAX - 1)).is_empty());
        assert_eq!(p.batch(&batch(u32::MAX)).len(), 1);
        assert_eq!(p.batch(&batch(0)).len(), 1);
        p.message(&change(me, 3, 5)).unwrap();
        assert!(p.batch(&batch(4)).is_empty());
        assert_eq!(p.batch(&batch(5)).len(), 1);
    }

    #[test]
    fn parked_and_fast_samples_converge_once_and_never_overwrite_a_new_driver() {
        let id = NetId { index: 11, generation: 3 };
        let parked = VehiclePose {
            header: Header { netid: id, epoch: 2, tick: 890, ..Default::default() },
            position: [15.0, -8.0, 3.0], rotation: [-420, 937, 17],
            flags: macca_sync::vehicle_flags::FULL_BEAM, ..Default::default()
        };
        let ack = |vehicle| Arc::<[u8]>::from(EntityMessage::Parked {
            vehicle, epoch: 2, tick: 890, flags: parked.flags, position: parked.position, rotation: parked.rotation,
        }.to_bytes());
        for fast_first in [false, true] {
            let heap = HeapTable::new();
            let t = heap.table();
            let mut p = Poses::new(t);
            let initial = EntityMessage::Create {
                netid: id, epoch: 1, kind: macca_sync::KIND_VEHICLE, model: 7, owner: 1,
                instance: 0, slot: NO_SLOT, pose: vehicle(id, 45),
            };
            let slot = slot_of(&p.message(&initial.to_bytes().into()).unwrap());
            let read = || t.read(PoseTable::remote(slot).unwrap()).unwrap();
            let fast = write_batch(891, &[Pose::Vehicle(parked)]).unwrap();
            if fast_first {
                p.batch(&fast);
            }
            assert!(p.message(&ack(id)).is_none());
            assert_eq!(read().latest(), Some(&Pose::Vehicle(parked)));
            if !fast_first {
                p.batch(&fast);
            }
            assert_eq!(p.counters.poses_written, 2);
            let driven = Pose::Vehicle(VehiclePose {
                header: Header { epoch: 3, sequence: 1, tick: 892, ..parked.header },
                velocity: [8333, 0, 0], ..parked
            });
            p.batch(&write_batch(892, &[driven]).unwrap());
            assert!(p.message(&ack(id)).is_none());
            assert_eq!(read().latest(), Some(&driven));
            p.message(&EntityMessage::Remove { netid: id }.to_bytes().into()).unwrap();
            let ped_id = NetId { generation: 4, ..id };
            let ped_slot = slot_of(&p.message(&create(ped_id, 1)).unwrap());
            assert!(p.message(&ack(id)).is_none());
            assert!(p.message(&ack(ped_id)).is_none());
            assert_eq!(p.counters.poses_written, 4);
            assert_eq!(sequences(&t, ped_slot), [1]);
        }
    }

    #[test]
    fn a_parked_vehicle_created_during_resume_keeps_its_only_pose() {
        let heap = HeapTable::new();
        let t = heap.table();
        let mut p = Poses::new(t);
        let id = NetId { index: 11, generation: 3 };
        let parked = Pose::Vehicle(VehiclePose {
            header: Header { netid: id, epoch: 2, sequence: 0, tick: 890, offset_us: 0 },
            position: [15.0, -8.0, 3.0],
            ..Default::default()
        });
        let message = EntityMessage::Create {
            netid: id, epoch: 2, kind: macca_sync::KIND_VEHICLE, model: 7, owner: 0, instance: 0, slot: NO_SLOT, pose: parked,
        };
        let slot = slot_of(&p.message(&message.to_bytes().into()).unwrap());
        let read = || t.read(PoseTable::remote(slot).unwrap()).unwrap();
        assert_eq!(read().latest(), Some(&parked));
        // Le Create fiable peut être lu avant le compteur de reprises. Le lot qui suit est identique.
        p.resume();
        p.batch(&write_batch(1000, &[parked, vehicle(id, 56)]).unwrap());
        assert_eq!(read().latest(), Some(&parked));
        assert_eq!(read().count, 1);
        assert_eq!(p.counters.stale_poses, 2);
        p.resume();
        assert_eq!(read().latest(), Some(&parked), "même si le lot de reprise se perd");
    }

    #[test]
    fn resume_does_not_restore_a_removed_entity_or_a_closed_epoch() {
        let heap = HeapTable::new();
        let t = heap.table();
        let mut p = Poses::new(t);
        let a = NetId { index: 3, generation: 1 };
        let b = NetId { generation: 2, ..a };
        let old = slot_of(&p.message(&create(a, 1)).unwrap());
        p.message(&EntityMessage::Remove { netid: a }.to_bytes().into()).unwrap();
        let slot = slot_of(&p.message(&create(b, 1)).unwrap());
        p.message(&EntityMessage::Ownership { netid: b, epoch: 2, owner: 4, effective_tick: 1002 }.to_bytes().into()).unwrap();
        p.resume();
        p.batch(&write_batch(1004, &[ped(a, 1, 3), ped(b, 1, 3)]).unwrap());
        assert!(sequences(&t, old).is_empty());
        assert!(sequences(&t, slot).is_empty());
        assert_eq!(p.to_release(), 1, "le jeu doit toujours rendre l'ancienne case");
        p.released(old, a);
        p.batch(&compact(1006, &[ped(b, 2, 5)]));
        assert_eq!(sequences(&t, slot), [1]);
    }

    /// Un nouveau mandat repart de sa propre séquence.
    #[test]
    fn no_stale_pose_is_applied() {
        let heap = HeapTable::new();
        let t = heap.table();
        let mut p = Poses::new(t);
        let a = NetId { index: 3, generation: 2 };
        let slot = slot_of(&p.message(&create(a, 1)).unwrap());
        p.batch(&write_batch(0, &[ped(a, 1, 10)]).unwrap());
        p.batch(&write_batch(0, &[ped(a, 1, 9), ped(a, 1, 10)]).unwrap());
        assert_eq!(p.counters.stale_poses, 2, "une séquence plus vieille, ou la même");
        p.batch(&write_batch(0, &[ped(NetId { index: 3, generation: 1 }, 1, 50)]).unwrap());
        assert_eq!(p.counters.poses_without_slot, 1, "une autre génération");
        // Un nouveau mandat (le volant change de main) : sa séquence repart de 1 ; l'ancien n'écrit plus.
        let epoch: Arc<[u8]> =
            EntityMessage::Ownership { netid: a, epoch: 2, owner: 4, effective_tick: 0 }.to_bytes().into();
        p.message(&epoch).unwrap();
        p.batch(&write_batch(0, &[ped(a, 1, 11)]).unwrap());
        p.batch(&write_batch(0, &[ped(a, 2, 1)]).unwrap());
        assert_eq!(sequences(&t, slot)[0], 1);
        assert_eq!(p.counters.stale_poses, 3);
        // Une reprise : la seule dernière pose reste, sans y ajouter son doublon ni les précédentes.
        p.resume();
        let got = t.read(PoseTable::remote(slot).unwrap()).unwrap();
        assert!(got.occupied && got.netid == a && got.count == 1);
        assert_eq!(got.latest(), Some(&ped(a, 2, 1)));
        p.batch(&write_batch(0, &[ped(a, 2, 1)]).unwrap());
        assert_eq!(p.counters.stale_poses, 4);
        p.batch(&write_batch(0, &[ped(a, 2, 2)]).unwrap());
        assert_eq!(sequences(&t, slot), [2, 1]);
        // La base initiale renvoyée : la même case, repartie de zéro avec la pose du `Create`.
        assert_eq!(slot_of(&p.message(&create(a, 2)).unwrap()), slot);
        assert_eq!(sequences(&t, slot), [1]);
        // Un lot illisible, un message illisible : comptés, sans panique.
        p.batch(&[1, 2, 3]);
        let unreadable: Arc<[u8]> = vec![9u8; 4].into();
        assert_eq!(&*p.message(&unreadable).unwrap(), &*unreadable);
        assert_eq!((p.counters.unreadable_batches, p.counters.unreadable_messages), (1, 1));
    }

    #[test]
    fn palm_grip_is_translated_for_an_older_server_without_losing_the_date() {
        use macca_sync::{Held, HeldItem, PHONE_HANDS, PHONE_MODEL, READS_SCENE};
        let heap = HeapTable::new();
        let mut p = Poses::new(heap.table());
        let ped = NetId::NONE;
        let grip = Held::from_slice(&[HeldItem { model: PHONE_MODEL, bone: PHONE_HANDS[1].1, offset: [101, 22, 53], turn: 89 }]);
        let dated = |held| EntityMessage::HeldAt { ped, held, epoch: 7, time_ms: 4200 };
        for level in [0, 3, READS_SCENE - 1, READS_SCENE] {
            let mut header = write_batch(71, &[]).unwrap();
            header[2] = level;
            p.batch(&header);
            let held = grip.for_reader(level);
            let sent = p.outgoing(dated(grip).to_bytes().into(), |_| panic!("voie fiable")).unwrap();
            let expected = if level < READS_SCENE { EntityMessage::Held { ped, held } } else { dated(held) };
            assert_eq!(sent.as_ref(), expected.to_bytes());
        }
    }

    #[test]
    fn carried_objects_and_phone_use_the_announced_server_format_in_order() {
        use macca_sync::{Held, HeldItem, READS_SCENE, acts};
        let heap = HeapTable::new();
        let mut p = Poses::new(heap.table());
        let ped = NetId::NONE;
        let epoch = 7;
        let held = Held::from_slice(&[HeldItem { model: 123, offset: [-3, 8, 9], ..HeldItem::default() }]);
        let phone = |act, time_ms| (EntityMessage::PhoneAt { ped, act, epoch, time_ms }, EntityMessage::Act { ped, act });
        let hands = |held, time_ms| (EntityMessage::HeldAt { ped, held, epoch, time_ms }, EntityMessage::Held { ped, held });
        let pairs = [
            hands(held, u32::MAX - 1),
            phone(acts::phone(Some(0)), u32::MAX),
            hands(Held::default(), 0),
            phone(acts::phone(None), 1),
        ];
        // Le premier passage précède tout lot du serveur.
        for reads in [None, Some(0), Some(READS_SCENE - 1), Some(READS_SCENE), Some(u8::MAX)] {
            if let Some(level) = reads {
                let mut header = write_batch(71, &[]).unwrap();
                header[2] = level;
                p.batch(&header);
            }
            let mut queued = Vec::new();
            for (dated, _) in pairs {
                p.forward(dated.to_bytes().into(), |_| panic!("voie fiable"), |payload| {
                    queued.push(payload);
                    true
                });
            }
            assert_eq!(queued.len(), pairs.len());
            for (bytes, (dated, legacy)) in queued.iter().zip(pairs) {
                let expected = if reads.unwrap_or(0) >= READS_SCENE { dated } else { legacy };
                assert_eq!(&**bytes, expected.to_bytes().as_slice());
                assert_eq!(p.message(bytes).as_ref(), Some(bytes));
                // Un ancien pont n'a fourni ni mandat ni date. Ne rien inventer.
                let old: Arc<[u8]> = legacy.to_bytes().into();
                assert_eq!(p.outgoing(old.clone(), |_| panic!("voie fiable")), Some(old));
            }
        }
    }

    #[test]
    fn only_an_announced_server_receives_the_two_interaction_times() {
        use macca_sync::{HitStamp, READS_SCENE};
        let heap = HeapTable::new();
        let mut p = Poses::new(heap.table());
        let ped = NetId { index: 12, generation: 4 };
        let from = NetId::NONE;
        let stamp = HitStamp { epoch: 3, time_ms: 99, target_epoch: 2, target_ms: 17 };
        let dated = EntityMessage::HitAt { ped, from, damage: 3, weapon: 0, stamp };
        for reads in [0, READS_SCENE - 1, READS_SCENE] {
            let mut header = write_batch(71, &[]).unwrap();
            header[2] = reads;
            p.batch(&header);
            let sent = p.outgoing(dated.to_bytes().into(), |_| panic!("voie fiable")).unwrap();
            let expected = if reads >= READS_SCENE { dated } else { EntityMessage::Hit { ped, from, damage: 3, weapon: 0 } };
            assert_eq!(EntityMessage::from_bytes(&sent), Ok(expected));
        }
    }

    /// L'intention de prendre une place (type 48) ne part qu'à un serveur qui la lit ; un serveur d'avant reçoit le type 19, et
    /// les messages des places venus du serveur passent au jeu tels quels.
    #[test]
    fn only_a_ride_reader_receives_the_will_to_take_a_seat() {
        use macca_sync::READS_RIDE;
        let heap = HeapTable::new();
        let mut p = Poses::new(heap.table());
        let vehicle = NetId { index: 7, generation: 2 };
        let take = EntityMessage::Board { ped: NetId::NONE, vehicle, seat: -1, take: true };
        for reads in [0, READS_RIDE - 1, READS_RIDE] {
            let mut header = write_batch(71, &[]).unwrap();
            header[2] = reads;
            p.batch(&header);
            let sent = p.outgoing(take.to_bytes().into(), |_| panic!("voie fiable")).unwrap();
            let expected = if reads >= READS_RIDE { take } else { EntityMessage::Board { ped: NetId::NONE, vehicle, seat: -1, take: false } };
            assert_eq!(EntityMessage::from_bytes(&sent), Ok(expected));
        }
        for m in [EntityMessage::Evict { ped: vehicle, vehicle, seat: 0, by: vehicle }, EntityMessage::Rules { flags: macca_sync::rules::CARJACK }] {
            let payload: std::sync::Arc<[u8]> = m.to_bytes().into();
            assert_eq!(p.message(&payload).as_deref(), Some(&payload[..]));
        }
    }

    #[test]
    fn what_a_script_puts_on_its_character_only_goes_to_a_server_that_tells_it_from_the_player() {
        use macca_sync::{ClipPair, Pieces, READS_STYLE};
        let heap = HeapTable::new();
        let mut p = Poses::new(heap.table());
        let ped = NetId { index: 7, generation: 2 };
        for reads in [0, READS_STYLE - 1, READS_STYLE] {
            let mut header = write_batch(71, &[]).unwrap();
            header[2] = reads;
            p.batch(&header);
            for (whose, passes) in [(ped, reads >= READS_STYLE), (NetId::NONE, true)] {
                for m in [EntityMessage::Clothes { ped: whose, pieces: Pieces::from_slice(&[(1, 2)]) }, EntityMessage::Appearance { ped: whose, part: 0, pieces: Pieces::from_slice(&[]) }] {
                    assert_eq!(p.outgoing(m.to_bytes().into(), |_| panic!("voie fiable")).is_some(), passes, "{reads} {m:?}");
                }
                let clips = EntityMessage::Clips { ped: whose, time_ms: 88, clips: ClipPair::NONE };
                assert_eq!(p.outgoing(clips.to_bytes().into(), |_| panic!("voie fiable")).is_some(), passes, "{reads}");
            }
        }
    }

    #[test]
    fn the_server_must_announce_layered_clips_before_the_first_pair() {
        use macca_sync::{Clip, ClipPair, clip_flags};
        let heap = HeapTable::new();
        let mut p = Poses::new(heap.table());
        let a = Clip { dict: 1, clip: 42, rate: 1.0, ..Clip::NONE };
        let b = Clip { clip: 43, flags: clip_flags::LAYER, ..a };
        for reads in [0, 4, macca_sync::READS_SCENE] {
            let mut header = write_batch(71, &[]).unwrap();
            header[2] = reads;
            p.batch(&header);
            for clips in [ClipPair([a, b]), ClipPair::single(b), ClipPair::NONE] {
                let pair = EntityMessage::Clips { ped: NetId::NONE, time_ms: 88, clips };
                let sent = p.outgoing(pair.to_bytes().into(), |_| panic!("voie fiable")).unwrap();
                let expected = if reads >= macca_sync::READS_SCENE { pair } else { EntityMessage::Clip { ped: NetId::NONE, clip: clips.first() } };
                assert_eq!(EntityMessage::from_bytes(&sent), Ok(expected));
            }
        }
    }

    #[test]
    fn a_drive_started_before_negotiation_cannot_be_created_again_afterwards() {
        let heap = HeapTable::new();
        let mut p = Poses::new(heap.table());
        let pose = VehiclePose::default();
        let ask = |token| EntityMessage::DriveNew { token, model: 55, pose };
        p.forward(ask(7).to_bytes().into(), |_| unreachable!(), |_| false);
        assert_eq!(p.legacy_drive, None);
        let known = NetId { index: 4, generation: 1 };
        let take = EntityMessage::Drive { vehicle: known, model: 0, seat: -1, pose: Pose::Vehicle(pose) };
        p.forward(take.to_bytes().into(), |_| unreachable!(), |_| true);
        let first = p.outgoing(ask(7).to_bytes().into(), |_| unreachable!()).unwrap();
        assert_eq!(EntityMessage::from_bytes(&first), Ok(EntityMessage::Drive {
            vehicle: NetId::NONE, model: 55, seat: -1, pose: Pose::Vehicle(pose),
        }));
        assert!(p.outgoing(ask(8).to_bytes().into(), |_| unreachable!()).is_none());
        let old = EntityMessage::Driving { vehicle: known, epoch: 2 };
        assert_eq!(EntityMessage::from_bytes(&p.message(&old.to_bytes().into()).unwrap()), Ok(old));
        p.batch(&write_batch(71, &[]).unwrap());
        assert!(p.outgoing(ask(7).to_bytes().into(), |_| unreachable!()).is_none());
        let next = p.outgoing(ask(8).to_bytes().into(), |_| unreachable!()).unwrap();
        assert_eq!(EntityMessage::from_bytes(&next), Ok(ask(8)));
        let vehicle = NetId { index: 18, generation: 2 };
        let answer = EntityMessage::Driving { vehicle, epoch: 1 };
        let tagged = p.message(&answer.to_bytes().into()).unwrap();
        assert_eq!(EntityMessage::from_bytes(&tagged), Ok(EntityMessage::DrivingNew { vehicle, epoch: 1, token: 7 }));
        assert_eq!(EntityMessage::from_bytes(&p.message(&answer.to_bytes().into()).unwrap()), Ok(answer));
        assert!(p.outgoing(ask(7).to_bytes().into(), |_| unreachable!()).is_none());
    }

    fn compact(tick: u32, poses: &[Pose]) -> Vec<u8> {
        use macca_sync::{VERSION_COMPACT, batch_header};
        let mut b = batch_header(VERSION_COMPACT, poses.len() as u8, tick).to_vec();
        for pose in poses {
            let Pose::Ped(x) = pose else { unreachable!() };
            CompactPed::from_pose(x).write(&mut b);
        }
        b
    }

    #[test]
    fn an_invalid_epoch_never_seeds_a_slot() {
        let heap = HeapTable::new();
        let t = heap.table();
        let mut p = Poses::new(t);
        let id = NetId { index: 4, generation: 1 };
        let slot = slot_of(&p.message(&create(id, 0)).unwrap());
        p.batch(&compact(1010, &[ped(id, 0, 9)]));
        assert!(sequences(&t, slot).is_empty());
        assert_eq!(p.counters.stale_poses, 2);
        p.batch(&compact(1011, &[ped(id, 1, 10)]));
        assert_eq!(sequences(&t, slot), [1]);
    }

    #[test]
    fn a_late_compact_batch_cannot_revive_an_old_epoch() {
        for epoch in [2, 256, 257] {
            let heap = HeapTable::new();
            let t = heap.table();
            let mut p = Poses::new(t);
            let id = NetId { index: 4, generation: 1 };
            let slot = slot_of(&p.message(&create(id, epoch - 1)).unwrap());
            let read = || t.read(PoseTable::remote(slot).unwrap()).unwrap();
            let late = compact(1010, &[ped(id, epoch - 1, 9)]);
            let change = EntityMessage::Ownership { netid: id, epoch, owner: 4, effective_tick: 1010 };
            p.message(&change.to_bytes().into()).unwrap();
            p.batch(&late);
            assert_eq!(read().count, 1, "l'ancien mandat est clos dès Ownership");
            p.batch(&compact(1012, &[ped(id, epoch, 11)]));
            p.batch(&late);
            let got = read();
            assert_eq!(got.count, 2);
            assert_eq!(got.latest().unwrap().header().epoch, epoch);
            assert_eq!(got.latest().unwrap().header().tick, 1011);
            p.resume();
            p.batch(&late);
            assert_eq!(read().count, 1);
            assert_eq!(read().latest(), got.latest());
            let next = ped(id, epoch, 13);
            p.batch(&write_batch(1014, &[next]).unwrap());
            assert_eq!(read().latest(), Some(&next), "la pose complète du bon mandat passe encore");
            assert_eq!(p.counters.stale_poses, 3);
        }
    }

    /// Un lot compact (serveur 0.0.4) : remis en poses complètes, dans l'ordre des heures de capture, la séquence
    /// à la suite de la dernière.
    #[test]
    fn compact_poses_are_expanded_in_capture_order() {
        let heap = HeapTable::new();
        let t = heap.table();
        let mut p = Poses::new(t);
        let a = NetId { index: 70_000, generation: 300 };
        let slot = slot_of(&p.message(&create(a, 1)).unwrap());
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
            assert_ne!(slot_of(&p.message(&create(NetId { index: i + 1, generation: 1 }, 1)).unwrap()), NO_SLOT);
        }
        assert_eq!(slot_of(&p.message(&create(NetId { index: 9999, generation: 1 }, 1)).unwrap()), NO_SLOT);
        assert_eq!(p.counters.slots_exhausted, 1);
    }

    #[test]
    fn population_uses_the_current_path_limit() {
        let heap = HeapTable::new();
        let t = heap.table();
        let mut p = Poses::new(t);
        for i in 0..23u32 {
            let id = NetId { index: i + 1, generation: 1 };
            let pose = if i < 5 { vehicle(id, 1) } else { ped(id, 1, 1) };
            t.put(PoseTable::local(POPULATION_FIRST + i as usize).unwrap(), &pose).unwrap();
        }
        let mut sizes = Vec::new();
        let mut delivered = Vec::new();
        for _ in 0..3 {
            p.tick(|| (usize::MAX, 1160), |batch| {
                sizes.push(batch.len());
                if batch.len() > 1160 { return false; }
                delivered.extend(read_batch(batch).unwrap().1.iter().map(|p| p.header().netid.index));
                true
            });
        }
        println!("Population, limite 1160, essais {sizes:?}, poses {} refus {}", delivered.len(), p.counters.sends_refused);
        assert_eq!(delivered, (1..=23).collect::<Vec<_>>());
        assert_eq!(sizes, [1144, 56]);
        assert_eq!(p.counters.sends_refused, 0);
    }

    #[test]
    fn population_retries_the_first_refused_slot_after_a_path_change() {
        let heap = HeapTable::new();
        let t = heap.table();
        let mut p = Poses::new(t);
        let put = |i: u32, seq| {
            let pose = ped(NetId { index: i, generation: 1 }, 1, seq);
            t.put(PoseTable::local(POPULATION_FIRST + i as usize).unwrap(), &pose).unwrap();
        };
        for i in 1..=50 { put(i, 1); }
        let mut sent = Vec::new();
        p.tick(|| (usize::MAX, BATCH_MAX), |l| {
            if !sent.is_empty() { return false; }
            sent.extend(read_batch(l).unwrap().1);
            true
        });
        assert_eq!(sent.len(), 24);
        put(25, 2);
        let left = std::cell::Cell::new(MINE_RESERVE + 56);
        let tick = |p: &mut Poses, sent: &mut Vec<Pose>| {
            p.tick(|| (left.get(), 1160), |l| {
                assert!(l.len() <= 1160);
                left.set(left.get() - l.len() - 1);
                sent.extend(read_batch(l).unwrap().1);
                true
            });
        };
        tick(&mut p, &mut sent);
        assert_eq!(sent.len(), 24, "il manque l'octet du genre");
        left.set(MINE_RESERVE + 57);
        tick(&mut p, &mut sent);
        assert_eq!(left.get(), MINE_RESERVE);
        assert_eq!(sent[24], ped(NetId { index: 25, generation: 1 }, 1, 2));
        left.set(10_000);
        tick(&mut p, &mut sent);
        assert_eq!(sent.iter().map(|p| p.header().netid.index).collect::<Vec<_>>(), (1..=50).collect::<Vec<_>>());
        assert_eq!(p.counters.sends_refused, 1);
    }

    /// Plusieurs lots de population sur un même battement.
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
        p.tick(|| (usize::MAX, BATCH_MAX), |l| {
            batches.push(read_batch(l).unwrap().1.len());
            true
        });
        assert_eq!(batches.iter().sum::<usize>(), 40);
        assert!(batches.len() >= 2 && batches.iter().all(|&n| n <= 24), "{batches:?}");
        p.tick(|| panic!("aucune population à envoyer"), |_| panic!("rien n'a changé"));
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
            p.tick(|| (left.get(), BATCH_MAX), |l| {
                left.set(left.get().saturating_sub(l.len() + 1));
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
    fn tick_uses_the_newest_local_pose_after_a_refusal_and_resume() {
        let heap = HeapTable::new();
        let t = heap.table();
        let mut p = Poses::new(t);
        let local = PoseTable::local(LOCAL_VEHICLE).unwrap();
        let crowd = PoseTable::local(LOCAL_SLOTS - 1).unwrap();
        let car = NetId { index: 2, generation: 1 };
        let actor = NetId { index: 9, generation: 2 };
        let capture = |sequence| {
            t.put(local, &vehicle(car, sequence)).unwrap();
            t.put(crowd, &ped(actor, 3, sequence)).unwrap();
        };
        let tick = |p: &mut Poses| {
            let mut sent = Vec::new();
            p.tick(|| (usize::MAX, BATCH_MAX), |bytes| {
                sent.extend(read_batch(bytes).unwrap().1);
                true
            });
            sent
        };
        capture(1);
        p.tick(|| (usize::MAX, BATCH_MAX), |_| false);
        for n in 2..=11 {
            capture(n);
        }
        assert_eq!(tick(&mut p), [vehicle(car, 11), ped(actor, 3, 11)]);
        assert!(tick(&mut p).is_empty());
        t.free(local).unwrap();
        p.resume();
        assert_eq!(tick(&mut p), [ped(actor, 3, 11)]);
        let next = NetId { generation: 3, ..actor };
        t.put(crowd, &ped(next, 3, 11)).unwrap();
        assert_eq!(tick(&mut p), [ped(next, 3, 11)]);
    }

    #[test]
    fn tick_sends_only_changes() {
        let heap = HeapTable::new();
        let t = heap.table();
        let mut p = Poses::new(t);
        let mut sends: Vec<Vec<u8>> = Vec::new();
        p.tick(|| (usize::MAX, BATCH_MAX), |l| {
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
            p.tick(|| (usize::MAX, BATCH_MAX), |l| {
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
        p.tick(|| (usize::MAX, BATCH_MAX), |_| false);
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
