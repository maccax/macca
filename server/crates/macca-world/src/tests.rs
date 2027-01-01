//! Les essais du monde, conduit à la main battement par battement sur une voie rapide en mémoire, et du fil.

mod drivers;
mod instances;
mod life;
mod load;
mod parking;
mod passengers;
mod population;
mod pushes;
mod scripts;

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use macca_sync::{
    BODY_BONES, BODY_SIZE, Body, VERSION_BODY, read_bodies, write_bodies, Clip, Gait, Header, KIND_PED, KIND_VEHICLE, BATCH_MAX, EntityMessage, NetId, Pose, PedPose,
    VehiclePose, MemoryLane, FastLane, angle_from_radians, heading_from_radians, write_batch, read_batch,
    read_any_batch, Entry, BATCH_HEADER_SIZE, COMPACT_PED_SIZE, PED_SIZE, READS, READS_AREAS, loose,
};

use crate::ids::Allocator;
use crate::{Command, Loose, Object, TickTime, World, Handle, Settings, PoseError, ClockSource};

const HZ: u32 = 60;

fn ped_pose(netid: NetId, epoch: u32, sequence: u32, tick: u64, position: [f32; 3]) -> Pose {
    Pose::Ped(PedPose {
        header: Header { netid, epoch, sequence, tick: tick as u32, offset_us: 0 },
        flags: 0,
        gait: Gait::Walk,
        heading: 0,
        position,
        velocity: [0; 3],
    })
}

fn vehicle(position: [f32; 3]) -> Pose {
    Pose::Vehicle(VehiclePose { position, ..VehiclePose::default() })
}

struct Scene {
    m: World,
    lane: MemoryLane,
    tick: u64,
    /// Le crédit de chaque joueur, remis à chaque battement.
    credit: usize,
    ids: Allocator,
    peds: BTreeMap<u32, NetId>,
    sequences: HashMap<NetId, u32>,
    ownership_changes: HashMap<NetId, u32>,
    messages: Vec<(u32, EntityMessage)>,
    /// Ce que chaque joueur annonce lire dans ses lots ; absent : 0, un programme d'avant (la version 1).
    reads: HashMap<u32, u8>,
}

impl Scene {
    fn new(r: Settings) -> Scene {
        Scene {
            m: World::new(r),
            lane: MemoryLane::default(),
            tick: 1000,
            credit: 100_000,
            ids: Allocator::default(),
            peds: BTreeMap::new(),
            sequences: HashMap::new(),
            ownership_changes: HashMap::new(),
            messages: Vec::new(),
            reads: HashMap::new(),
        }
    }

    fn h(&self) -> TickTime {
        TickTime::at_tick(self.tick, HZ)
    }

    fn command(&mut self, c: Command) {
        let h = self.h();
        self.m.apply(c, h, &mut self.messages);
    }

    fn arrival(&mut self, player: u32, instance: u32) -> NetId {
        let ped = self.ids.allocate().unwrap();
        self.command(Command::Arrival { player, instance, ped, model: 7 });
        self.lane.connect(player, self.credit);
        self.peds.insert(player, ped);
        self.ownership_changes.insert(ped, 1);
        ped
    }

    fn departure(&mut self, player: u32) {
        self.command(Command::Departure { player });
        let ped = self.peds.remove(&player).unwrap();
        self.ids.free(ped);
        self.lane.disconnect(player);
    }

    /// Lue au prochain battement.
    fn place_at(&mut self, player: u32, position: [f32; 3]) {
        let ped = self.peds[&player];
        let s = self.sequences.entry(ped).or_insert(0);
        *s += 1;
        let pose = ped_pose(ped, self.ownership_changes[&ped], *s, self.tick, position);
        let mut batch = write_batch(0, &[pose]).unwrap();
        batch[2] = self.reads.get(&player).copied().unwrap_or(0);
        self.lane.deliver(player, batch);
    }

    fn tick(&mut self) {
        self.tick += 1;
        let h = self.h();
        while let Some((j, batch)) = self.lane.receive() {
            self.m.receive(j, &batch, h);
        }
        for &j in self.peds.keys() {
            self.lane.set_credit(j, self.credit);
        }
        self.m.tick(h, &self.lane, &mut self.messages);
    }

    fn tick_n(&mut self, n: usize) {
        for _ in 0..n {
            self.tick();
        }
    }

    fn take(&mut self) -> Vec<(u32, EntityMessage)> {
        std::mem::take(&mut self.messages)
    }

    /// Depuis la dernière lecture.
    fn created_removed(&mut self, player: u32) -> (Vec<NetId>, Vec<NetId>) {
        let (mut c, mut r) = (Vec::new(), Vec::new());
        for (j, m) in self.take() {
            match m {
                EntityMessage::Create { netid, .. } if j == player => c.push(netid),
                EntityMessage::Remove { netid } if j == player => r.push(netid),
                _ => {}
            }
        }
        (c, r)
    }

    /// Depuis la dernière lecture : (version, octets, positions) de chaque lot, compact ou non.
    fn any_batches_received(&self, player: u32) -> Vec<(u8, usize, Vec<[f32; 3]>)> {
        let position = |e: &Entry| match e {
            Entry::Full(p) => p.position(),
            Entry::CompactPed(c) => c.position,
        };
        let read = |l: Vec<u8>| {
            let (header, entries) = read_any_batch(&l).unwrap();
            (header.version, l.len(), entries.iter().map(position).collect())
        };
        self.lane.take_sent(player).into_iter().map(read).collect()
    }

    /// Depuis la dernière lecture : (octets, poses) de chaque lot.
    fn batches_received(&self, player: u32) -> Vec<(usize, Vec<Pose>)> {
        self.lane.take_sent(player).into_iter().map(|l| (l.len(), read_batch(&l).unwrap().1)).collect()
    }

    fn visible(&self, player: u32) -> Vec<NetId> {
        let mut v = self.m.visible(player);
        v.sort();
        v
    }
}

// -----------------------------------------------------------------------------------------------------------------
// Le registre.

#[test]
fn a_solo_driver_gets_the_capabilities_once_even_with_little_credit() {
    let mut s = Scene::new(Settings::default());
    s.arrival(1, 0);
    s.reads.insert(1, READS);
    s.credit = BATCH_HEADER_SIZE - 1;
    s.place_at(1, [10.0, 0.0, 0.0]);
    s.tick();
    assert!(s.lane.take_sent(1).is_empty());
    s.credit = BATCH_HEADER_SIZE;
    s.tick_n(12);
    let all = s.lane.take_sent(1);
    assert_eq!(all.len(), 1);
    let (header, poses) = read_batch(&all[0]).unwrap();
    assert_eq!(header.reads, READS);
    assert!(poses.is_empty());
    s.command(Command::Resume { player: 1 });
    s.tick_n(12);
    assert_eq!(s.lane.take_sent(1).len(), 1);
}

/// Propriétaire, mandat, génération, genre, instance, séquence et dates.
#[test]
fn registry_rules() {
    let mut s = Scene::new(Settings::default());
    let a = s.arrival(1, 0);
    let b = s.arrival(2, 0);
    let h = s.h();
    let tick = s.tick;
    let p = |id, epoch, seq, tick| ped_pose(id, epoch, seq, tick, [1.0, 2.0, 3.0]);
    assert_eq!(s.m.accept(1, p(a, 1, 1, tick), h), Ok(()));
    assert_eq!(s.m.accept(1, p(a, 1, 1, tick), h), Err(PoseError::Sequence), "un doublon");
    assert_eq!(s.m.accept(1, p(a, 1, 0, tick), h), Err(PoseError::Sequence), "en retard");
    let lines = s.m.log_lines();
    assert_eq!(s.m.accept(2, p(a, 1, 2, tick), h), Err(PoseError::Owner));
    assert_eq!(s.m.log_lines(), lines + 1, "noté au journal");
    assert_eq!(s.m.accept(1, p(a, 2, 2, tick), h), Err(PoseError::Epoch));
    assert_eq!(s.m.accept(1, p(NetId { index: a.index, generation: 2 }, 1, 2, tick), h), Err(PoseError::Generation));
    assert_eq!(s.m.accept(1, p(NetId { index: 99, generation: 1 }, 1, 2, tick), h), Err(PoseError::Unknown));
    assert_eq!(s.m.accept(9, p(a, 1, 2, tick), h), Err(PoseError::UnknownPlayer));
    let mut v = vehicle([0.0; 3]);
    if let Pose::Vehicle(x) = &mut v {
        x.header = Header { netid: a, epoch: 1, sequence: 2, tick: tick as u32, offset_us: 0 };
    }
    assert_eq!(s.m.accept(1, v, h), Err(PoseError::Kind));
    // 166 ms dans le futur passent (tolérance de 250 ms), 500 ms non ; 2 s dans le passé non.
    assert_eq!(s.m.accept(1, p(a, 1, 2, tick + 10), h), Ok(()));
    assert_eq!(s.m.accept(1, p(a, 1, 3, tick + 30), h), Err(PoseError::Future));
    assert_eq!(s.m.accept(1, p(a, 1, 3, tick - 120), h), Err(PoseError::Stale));
    assert_eq!(s.m.accept(1, p(a, 1, 3, tick - 30), h), Ok(()), "une demi-seconde : passe");
    assert_eq!(s.m.record(a).unwrap().sequence, Some(3));
    assert_eq!(s.m.accept(2, p(b, 1, 1, tick), h), Ok(()));

    // L'instance : le joueur 1 change d'instance ; son personnage a un nouveau mandat, qui lui est envoyé.
    s.take();
    s.command(Command::Instance { player: 1, instance: 5 });
    assert_eq!(s.take(), [(1, EntityMessage::Ownership { netid: a, epoch: 2, owner: 1, effective_tick: tick as u32 })]);
    assert_eq!(s.m.accept(1, p(a, 1, 4, tick), h), Err(PoseError::Epoch), "l'ancien mandat");
    assert_eq!(s.m.accept(1, p(a, 2, 1, tick), h), Ok(()), "le nouveau, sa séquence repart");
    // Le personnage du joueur 2 n'est pas dans l'instance du joueur 1… et l'inverse : un joueur qui n'a pas suivi.
    s.command(Command::Create { netid: NetId { index: 50, generation: 1 }, kind: KIND_PED, model: 1, owner: 2, instance: 9, pose: None });
    assert_eq!(s.m.accept(2, p(NetId { index: 50, generation: 1 }, 1, 1, tick), h), Err(PoseError::Instance));

    // La destruction, puis le réemploi de l'index : une vieille pose ne vise jamais l'entité suivante.
    s.departure(2);
    assert_eq!(s.m.accept(2, p(b, 1, 2, tick), h), Err(PoseError::UnknownPlayer));
    let c = s.arrival(3, 0);
    assert_eq!(c.index, b.index, "l'index réemployé");
    assert_eq!(c.generation, b.generation + 1, "avec une génération neuve");
    assert_eq!(s.m.accept(3, p(b, 1, 9, tick), h), Err(PoseError::Generation));
    assert_eq!(s.m.accept(3, p(c, 1, 1, tick), h), Ok(()));
    let k = &s.m.counters;
    assert_eq!(k.poses_accepted, 6);
    assert_eq!(k.refused(PoseError::Sequence), 2);
    assert_eq!(k.refused(PoseError::Epoch), 2);
    assert_eq!(k.refused(PoseError::Generation), 2);
    assert_eq!(k.total_refused(), 14);
}

#[test]
fn capture_time_stays_on_the_session_clock_after_a_tick_wrap() {
    let mut s = Scene::new(Settings::default());
    s.tick = u64::from(u32::MAX) + 2;
    let id = s.arrival(1, 0);
    let h = s.h();
    for (seq, tick) in [(1, s.tick - 3), (2, s.tick - 1), (3, s.tick), (4, s.tick + 1)] {
        let p = ped_pose(id, 1, seq, tick, [1.0; 3]);
        assert_eq!(s.m.accept(1, p, h), Ok(()));
        assert!(s.m.record(id).unwrap().time_us.abs_diff(TickTime::at_tick(tick, HZ).start_us) <= 1);
    }
    for (tick, error) in [(s.tick - 120, PoseError::Stale), (s.tick + 30, PoseError::Future)] {
        assert_eq!(s.m.accept(1, ped_pose(id, 1, 5, tick, [1.0; 3]), h), Err(error));
    }
}

/// Compté et noté, sans rien toucher.
#[test]
fn unreadable_batch() {
    let mut s = Scene::new(Settings::default());
    s.arrival(1, 0);
    let h = s.h();
    s.m.receive(1, &[1, 2, 3], h);
    s.m.receive(1, &[9; 40], h);
    assert_eq!(s.m.counters.unreadable_batches, 2);
    assert_eq!(s.m.log_lines(), 1, "une ligne par période");
}

/// En limitant les lignes du journal.
#[test]
fn anticheat_logs_and_accepts() {
    let mut s = Scene::new(Settings::default());
    let a = s.arrival(1, 0);
    s.place_at(1, [0.0, 0.0, 0.0]);
    s.tick();
    s.place_at(1, [500.0, 0.0, 0.0]);
    s.tick();
    assert_eq!(s.m.record(a).unwrap().pose.unwrap().position(), [500.0, 0.0, 0.0], "acceptée quand même");
    assert_eq!(s.m.counters.teleport_alerts, 1);
    s.place_at(1, [520.0, 0.0, 0.0]);
    s.tick();
    assert_eq!(s.m.counters.speed_alerts, 1, "20 m en un battement : 1 200 m/s");
    let lines = s.m.log_lines();
    for k in 0..10 {
        s.place_at(1, [800.0 + 200.0 * k as f32, 0.0, 0.0]);
        s.tick();
    }
    assert_eq!(s.m.counters.teleport_alerts, 11);
    assert_eq!(s.m.log_lines(), lines, "pas plus d'une ligne par motif toutes les 10 s");
    // À pied, sans excès : rien. La première pose, 200 m plus loin en dix secondes, reste sous le plafond.
    s.tick_n(600);
    let alerts = (s.m.counters.speed_alerts, s.m.counters.teleport_alerts);
    for k in 0..60 {
        s.place_at(1, [2400.0 + 0.025 * k as f32, 0.0, 0.0]);
        s.tick();
    }
    assert_eq!((s.m.counters.speed_alerts, s.m.counters.teleport_alerts), alerts);
    // Une vitesse déclarée au-delà du plafond, sans bouger : notée.
    let ped = s.peds[&1];
    let mut p = ped_pose(ped, 1, 999, s.tick, [2401.5, 0.0, 0.0]);
    if let Pose::Ped(x) = &mut p {
        x.velocity = [30_000, 0, 0];
    }
    let h = s.h();
    assert_eq!(s.m.accept(1, p, h), Ok(()));
    assert_eq!(s.m.counters.speed_alerts, alerts.0 + 1);
}

// -----------------------------------------------------------------------------------------------------------------
// Les zones.

/// Entrée sous 150 m, sortie au-delà de 180 m ; jamais soi-même.
#[test]
fn zones_enter_exit_and_instances() {
    let mut s = Scene::new(Settings::default());
    let a = s.arrival(1, 0);
    let b = s.arrival(2, 0);
    let c = s.arrival(3, 7);
    s.place_at(1, [0.0, 0.0, 0.0]);
    s.place_at(2, [160.0, 0.0, 0.0]);
    s.place_at(3, [10.0, 0.0, 0.0]);
    s.tick();
    assert_eq!(s.created_removed(1), (vec![], vec![]), "160 m : pas encore ; l'autre instance : jamais");
    s.place_at(2, [140.0, 0.0, 0.0]);
    s.tick_n(7);
    let messages = s.take();
    assert!(messages.contains(&(2, expected_create(&s.m, a))), "chacun voit l'autre");
    assert!(messages.iter().any(|(j, m)| *j == 1 && matches!(m, EntityMessage::Create { netid, .. } if *netid == b)));
    assert_eq!(s.visible(1), [b]);
    assert!(!s.visible(3).contains(&a) && s.visible(3).is_empty());
    s.place_at(2, [170.0, 0.0, 0.0]);
    s.tick_n(7);
    assert_eq!(s.created_removed(1), (vec![], vec![]), "170 m : dans la marge, gardée");
    s.place_at(2, [190.0, 0.0, 0.0]);
    s.tick_n(7);
    assert_eq!(s.created_removed(1), (vec![], vec![b]), "190 m : retirée");
    s.place_at(2, [160.0, 0.0, 0.0]);
    s.tick_n(7);
    assert_eq!(s.created_removed(1), (vec![], vec![]), "160 m en revenant : pas encore");
    // Le joueur 3 passe dans l'instance 0 : il voit le joueur 1, et l'inverse (sous son nouveau mandat).
    s.command(Command::Instance { player: 3, instance: 0 });
    s.tick_n(7);
    assert!(s.visible(1).contains(&c) && s.visible(3).contains(&a));
    let epoch = s.take().into_iter().find_map(|(j, m)| match m {
        EntityMessage::Create { netid, epoch, pose, .. } if j == 1 && netid == c => Some((epoch, pose.header().epoch, pose.header().sequence)),
        _ => None,
    });
    assert_eq!(epoch, Some((2, 2, 0)));
    // Puis il repart dans l'instance 7 : retiré chez le joueur 1 au battement suivant.
    s.command(Command::Instance { player: 3, instance: 7 });
    s.tick();
    assert_eq!(s.created_removed(1), (vec![], vec![c]));
    assert!(!s.visible(1).contains(&a), "jamais soi-même");
}

#[test]
fn ped_model_recreates_for_viewers() {
    let mut s = Scene::new(Settings::default());
    let a = s.arrival(1, 0);
    s.arrival(2, 0);
    s.arrival(3, 0);
    s.place_at(1, [0.0, 0.0, 0.0]);
    s.place_at(2, [10.0, 0.0, 0.0]);
    s.place_at(3, [140.0, 0.0, 0.0]);
    s.tick_n(7);
    assert!(s.visible(2).contains(&a));
    // Le 3 s'éloigne à 165 m : il garde l'entité (zone de sortie à 180), mais ne la reverrait pas arriver (entrée à 150).
    s.place_at(3, [165.0, 0.0, 0.0]);
    s.tick_n(7);
    assert!(s.visible(3).contains(&a));
    s.take();
    s.command(Command::PedModel { player: 1, model: 0xc39f_87f8 });
    let gone: Vec<u32> = s.take().into_iter().filter(|(_, m)| matches!(m, EntityMessage::Remove { netid } if *netid == a)).map(|(p, _)| p).collect();
    assert_eq!(gone, [2, 3], "retiré chez tous ceux qui l'avaient");
    s.tick_n(7);
    assert!(!s.visible(3).contains(&a), "à 165 m : pas recréé, mais retiré, pas figé");
    let models: Vec<u64> = s
        .take()
        .into_iter()
        .filter_map(|(j, m)| match m {
            EntityMessage::Create { netid, model, .. } if j == 2 && netid == a => Some(model),
            _ => None,
        })
        .collect();
    assert_eq!(models, [0xc39f_87f8], "un seul Create, avec le nouveau modèle");
    assert!(s.visible(2).contains(&a));
    // Le même modèle : rien ne repart.
    s.command(Command::PedModel { player: 1, model: 0xc39f_87f8 });
    s.tick_n(7);
    assert!(!s.take().iter().any(|(_, m)| matches!(m, EntityMessage::Create { .. })));
}

fn expected_create(m: &World, id: NetId) -> EntityMessage {
    let f = m.record(id).unwrap();
    EntityMessage::Create {
        netid: id,
        epoch: f.epoch,
        kind: f.kind,
        model: f.model,
        owner: f.owner,
        instance: f.instance,
        slot: macca_sync::NO_SLOT,
        pose: f.pose.unwrap(),
    }
}

/// Un visible garde sa place contre un nouveau venu à peine plus proche ; les véhicules à part.
#[test]
fn caps_nearest_first() {
    let r = Settings { max_peds: 3, max_vehicles: 1, ..Settings::default() };
    let mut s = Scene::new(r);
    s.arrival(1, 0);
    s.place_at(1, [0.0, 0.0, 0.0]);
    let mut ped = HashMap::new();
    for (j, x) in [(2, 10.0), (3, 20.0), (4, 30.0), (5, 40.0), (6, 50.0)] {
        ped.insert(j, s.arrival(j, 0));
        s.place_at(j, [x, 0.0, 0.0]);
    }
    s.tick_n(7);
    let expected = |s: &Scene, js: &[u32]| {
        let mut v: Vec<NetId> = js.iter().map(|j| s.peds[j]).collect();
        v.sort();
        v
    };
    assert_eq!(s.visible(1), expected(&s, &[2, 3, 4]));
    // À 5 m : plus proche que 30 m × 150/180 = 25 m ; il prend la place du joueur 4.
    s.arrival(7, 0);
    s.place_at(7, [0.0, 5.0, 0.0]);
    s.tick_n(7);
    assert_eq!(s.visible(1), expected(&s, &[2, 3, 7]));
    assert_eq!(s.created_removed(1).1, [ped[&4]]);
    // À 15 m : plus proche que 20 × 150/180 = 16,7 m ; il prend la place du joueur 3.
    s.arrival(8, 0);
    s.place_at(8, [0.0, -15.0, 0.0]);
    s.tick_n(7);
    assert_eq!(s.visible(1), expected(&s, &[2, 7, 8]));
    // À 19 m : pas plus proche que 15 × 150/180 = 12,5 m ; rien ne change.
    s.arrival(9, 0);
    s.place_at(9, [19.0, 0.0, 0.0]);
    s.tick_n(7);
    assert_eq!(s.visible(1), expected(&s, &[2, 7, 8]));
    s.take();
    // Les véhicules, créés par le serveur avec leur pose : le plus proche seul.
    let (v1, v2) = (NetId { index: 100, generation: 1 }, NetId { index: 101, generation: 1 });
    for (netid, x) in [(v2, 20.0), (v1, 12.0)] {
        s.command(Command::Create { netid, kind: KIND_VEHICLE, model: 9, owner: 0, instance: 0, pose: Some(vehicle([x, 3.0, 0.0])) });
    }
    s.tick_n(7);
    assert!(s.visible(1).contains(&v1) && !s.visible(1).contains(&v2));
    assert_eq!(s.visible(1).len(), 4, "3 personnages et 1 véhicule");
}

/// Essais : le joueur du miroir conduit une copie de ma voiture, à côté.
#[test]
fn the_mirror_drives_a_copy_of_my_car() {
    let mut s = Scene::new(Settings { mirror: &[(9, [6.0, 0.0, 0.0])], ..Settings::default() });
    s.arrival(1, 0);
    let robot = s.arrival(9, 0);
    s.place_at(1, [0.0; 3]);
    let car = s.ids.allocate().unwrap();
    s.command(Command::Drive { player: 1, vehicle: car, model: 9, seat: -1, pose: Some(vehicle([1.0, 0.0, 0.0])) });
    s.tick_n(7);
    let seat = |s: &mut Scene| s.take().into_iter().filter_map(|(p, m)| if let (1, EntityMessage::Seat { ped, vehicle, seat }) = (p, m) && ped == robot { Some((vehicle, seat)) } else { None }).next_back();
    let (copy, place) = seat(&mut s).expect("sa place");
    assert!(place == -1 && copy != car);
    s.command(Command::Drive { player: 1, vehicle: NetId::NONE, model: 0, seat: -3, pose: None });
    assert_eq!(seat(&mut s).map(|(_, p)| p), Some(-3));
    s.command(Command::Drive { player: 1, vehicle: car, model: 0, seat: -1, pose: None });
    assert_eq!(seat(&mut s), Some((copy, -1)), "la même copie");
    s.command(Command::Drive { player: 1, vehicle: NetId::NONE, model: 0, seat: -3, pose: None });
    s.command(Command::Destroy { netid: car });
    assert!(s.m.record(copy).is_none(), "elle part avec la mienne");
}

/// La place d'un autre joueur : à lui de dire s'il en est sorti. Sinon les deux croyaient conduire la même voiture.
#[test]
fn a_seat_taken_from_a_player_waits_for_him() {
    let scene = |carjack: bool| {
        let mut s = Scene::new(Settings { carjack, ..Settings::default() });
        s.arrival(1, 0);
        let b = s.arrival(2, 0);
        s.place_at(1, [0.0; 3]);
        s.place_at(2, [3.0, 0.0, 0.0]);
        s.tick_n(2);
        let car = s.ids.allocate().unwrap();
        s.command(Command::Drive { player: 1, vehicle: car, model: 9, seat: -1, pose: Some(vehicle([1.0, 0.0, 0.0])) });
        s.tick_n(7);
        s.take();
        (s, b, car)
    };
    let refused = |b: NetId, car: NetId| (2, EntityMessage::Seat { ped: b, vehicle: car, seat: -3 });
    let take = |car: NetId| Command::Drive { player: 2, vehicle: car, model: 0, seat: -1, pose: None };
    // Sorti chez lui, une seconde après : l'autre reçoit la voiture.
    let (mut s, b, car) = scene(true);
    s.command(Command::Board { player: 2, vehicle: car, seat: -1, take: false });
    assert!(s.take().contains(&(1, EntityMessage::Board { ped: b, vehicle: car, seat: -1, take: false })), "l'occupant voit l'autre venir");
    s.command(take(car));
    s.tick_n(HZ as usize);
    let got = s.take();
    assert!(!got.iter().any(|(j, m)| *j == 2 && matches!(m, EntityMessage::Driving { .. })) && !got.contains(&refused(b, car)), "il attend : {got:?}");
    s.command(Command::Drive { player: 1, vehicle: NetId::NONE, model: 0, seat: -3, pose: None });
    s.tick_n(2);
    let got = s.take();
    assert!(got.iter().any(|(j, m)| *j == 2 && matches!(m, EntityMessage::Driving { vehicle, .. } if *vehicle == car)), "{got:?}");
    assert!(got.contains(&(1, EntityMessage::Seat { ped: b, vehicle: car, seat: -1 })), "{got:?}");
    // Il résiste : l'autre redescend, la voiture reste à lui.
    let (mut s, b, car) = scene(true);
    s.command(take(car));
    s.tick_n(10 * HZ as usize);
    assert!(s.take().contains(&refused(b, car)));
    assert_eq!(s.m.record(car).map(|f| f.owner), Some(1));
    // De trop loin, ou là où cela ne se fait pas : refusé tout de suite, et l'occupant n'en sait rien.
    let (mut s, b, car) = scene(true);
    s.place_at(2, [40.0, 0.0, 0.0]);
    s.tick_n(2);
    s.take();
    s.command(take(car));
    assert_eq!(s.take(), [refused(b, car)]);
    let (mut s, b, car) = scene(false);
    s.command(Command::Board { player: 2, vehicle: car, seat: -1, take: false });
    s.command(take(car));
    assert_eq!(s.take(), [refused(b, car)]);

    // Le départ et le retrait croisés avec une demande en attente : le second obtient le volant.
    let (mut s, _, car) = scene(true);
    s.arrival(3, 0);
    s.place_at(3, [2.0, 0.0, 0.0]);
    s.tick_n(7);
    assert!(s.visible(3).contains(&car));
    s.take();
    s.command(take(car));
    s.command(Command::RetireVehicle { netid: car });
    s.departure(1);
    s.tick_n(12);
    assert_eq!(s.m.record(car).unwrap().owner, 2);
    let got = s.take();
    assert!(got.contains(&(2, EntityMessage::Driving { vehicle: car, epoch: 3 })));
    assert!(!got.contains(&(3, EntityMessage::Remove { netid: car })));
    assert!(s.visible(3).contains(&car));
    s.departure(2);
    s.tick_n(12);
    assert!(s.m.record(car).is_none());
    assert_eq!(s.m.retired, [car]);
    assert_eq!(s.take().iter().filter(|m| **m == (3, EntityMessage::Remove { netid: car })).count(), 1);
}

#[test]
fn a_stale_or_foreign_seat_cannot_displace_the_driver() {
    let mut s = Scene::new(Settings::default());
    let ped = s.arrival(1, 0);
    s.arrival(2, 1);
    let mine = s.ids.allocate().unwrap();
    let other = s.ids.allocate().unwrap();
    for (player, car) in [(1, mine), (2, other)] {
        s.command(Command::Drive { player, vehicle: car, model: 9, seat: -1, pose: Some(vehicle([0.0; 3])) });
    }
    s.command(Command::Drive { player: 2, vehicle: NetId::NONE, model: 0, seat: -3, pose: None });
    s.take();
    let request = Command::Drive { player: 1, vehicle: other, model: 0, seat: -1, pose: None };
    for destroyed in [false, true] {
        if destroyed {
            s.command(Command::Destroy { netid: other });
        }
        s.command(request.clone());
        assert_eq!(s.take(), [(1, EntityMessage::Seat { ped, vehicle: other, seat: -3 })]);
        assert_eq!(s.m.record(mine).unwrap().owner, 1);
    }
}

/// Le conducteur d'un véhicule que le serveur ne connaît pas : créé à son nom, simulé par lui, vu par les autres avec
/// sa place ; garé au serveur quand il en descend, repris sous un nouveau mandat, retiré quand il part.
#[test]
fn a_driver_gets_his_vehicle_and_others_see_his_seat() {
    let mut s = Scene::new(Settings::default());
    let a = s.arrival(1, 0);
    s.arrival(2, 0);
    s.place_at(1, [0.0; 3]);
    s.place_at(2, [5.0, 0.0, 0.0]);
    s.tick_n(2);
    s.take();
    let car = s.ids.allocate().unwrap();
    s.command(Command::Drive { player: 1, vehicle: car, model: 9, seat: -1, pose: Some(vehicle([1.0, 0.0, 0.0])) });
    let got = s.take();
    assert!(got.contains(&(1, EntityMessage::Driving { vehicle: car, epoch: 1 })), "{got:?}");
    assert!(got.contains(&(2, EntityMessage::Seat { ped: a, vehicle: car, seat: -1 })), "{got:?}");
    assert!(!got.iter().any(|(j, m)| *j == 1 && matches!(m, EntityMessage::Seat { .. })), "pas sa propre place : {got:?}");
    s.tick_n(7);
    assert!(s.visible(2).contains(&car), "le joueur 2 voit le véhicule");
    assert!(!s.visible(1).contains(&car), "le joueur 1 le simule : pas de copie chez lui");
    s.take();
    // Il en descend : garé au serveur.
    s.command(Command::Drive { player: 1, vehicle: NetId::NONE, model: 0, seat: -3, pose: None });
    let got = s.take();
    assert!(got.contains(&(2, EntityMessage::Seat { ped: a, vehicle: NetId::NONE, seat: -3 })), "{got:?}");
    assert_eq!(s.m.record(car).map(|f| (f.owner, f.epoch)), Some((0, 2)));
    // Il y remonte : il le reprend.
    s.command(Command::Drive { player: 1, vehicle: car, model: 0, seat: -1, pose: None });
    assert!(s.take().contains(&(1, EntityMessage::Driving { vehicle: car, epoch: 3 })));
    // Le départ seul gare le véhicule. Le retrait demandé par le créateur est testé avec la poignée ci-dessous.
    s.departure(1);
    assert_eq!(s.m.record(car).map(|f| f.owner), Some(0));
    s.command(Command::Destroy { netid: car });
    assert!(s.m.record(car).is_none());
}

/// Qui connaît une voiture surveillée : son conducteur et ceux qui la voient, dits une fois ; une perte, seulement si elle dure.
#[test]
fn the_witnesses_of_a_watched_vehicle_follow_who_sees_and_who_drives() {
    let mut s = Scene::new(Settings::default());
    for player in 1..=3 {
        s.arrival(player, 0);
    }
    s.place_at(1, [0.0; 3]);
    s.place_at(2, [5.0, 0.0, 0.0]);
    s.place_at(3, [1000.0, 0.0, 0.0]);
    s.tick_n(2);
    let car = s.ids.allocate().unwrap();
    s.command(Command::Drive { player: 1, vehicle: car, model: 9, seat: -1, pose: Some(vehicle([1.0, 0.0, 0.0])) });
    s.tick_n(7);
    s.take();
    // Comme le fil : les messages du battement, puis ses nouvelles.
    let mut known = BTreeMap::new();
    let mut lost = 0;
    let mut turn = |s: &mut Scene, n: usize, known: &mut BTreeMap<u32, bool>| {
        for _ in 0..n {
            s.tick();
            let (out, tick) = (s.take(), s.tick);
            s.m.note_witnesses(&out, tick);
            for (player, id, knows) in s.m.witnesses.drain(..) {
                assert_eq!(id, car);
                lost += u32::from(known.insert(player, knows) == Some(true) && !knows);
            }
        }
        std::mem::take(&mut lost)
    };
    turn(&mut s, 2, &mut known);
    assert!(known.is_empty() && s.m.witnesses.is_empty(), "rien tant que personne ne la surveille");
    s.command(Command::Watch { netid: car, on: true });
    turn(&mut s, 1, &mut known);
    assert_eq!(known, BTreeMap::from([(1, true), (2, true)]), "le conducteur et son voisin");
    // Il en descend : il la revoit avant que la perte soit crue.
    s.command(Command::Drive { player: 1, vehicle: NetId::NONE, model: 0, seat: -3, pose: None });
    assert_eq!((turn(&mut s, 130, &mut known), known[&1]), (0, true), "jamais perdue de vue");
    // Le voisin s'en va, le troisième arrive.
    s.place_at(2, [400.0, 0.0, 0.0]);
    s.place_at(3, [20.0, 0.0, 0.0]);
    assert_eq!(turn(&mut s, 80, &mut known), 1);
    assert_eq!(known, BTreeMap::from([(1, true), (2, false), (3, true)]));
    s.command(Command::Watch { netid: car, on: false });
    s.place_at(3, [900.0, 0.0, 0.0]);
    turn(&mut s, 80, &mut known);
    assert!(known[&3], "plus rien ne se dit");
}

/// Celui qui arrive après le départ du conducteur a besoin d'une pose valide dès le Create.
#[test]
fn a_parked_vehicle_starts_in_its_current_epoch() {
    use macca_sync::vehicle_flags::{CONTROLS, LIGHTS};
    let mut s = Scene::new(Settings::default());
    for player in [1, 2] {
        s.arrival(player, 0);
        s.place_at(player, [0.0; 3]);
    }
    let car = s.ids.allocate().unwrap();
    s.command(Command::Drive { player: 1, vehicle: car, model: 9, seat: -1, pose: Some(vehicle([0.0; 3])) });
    s.tick_n(7);
    let parked = [1.0, 2.0, 0.0];
    let vehicle_pose = |epoch, sequence, tick| Pose::Vehicle(VehiclePose {
        header: Header { netid: car, epoch, sequence, tick, offset_us: 0 },
        position: parked,
        flags: CONTROLS | LIGHTS,
        velocity: [500, 0, 0],
        angular_velocity: [0, 0, 25],
        throttle: 70,
        steering: -15,
        ..Default::default()
    });
    let h = s.h();
    assert_eq!(s.m.accept(1, vehicle_pose(1, 45, s.tick as u32), h), Ok(()));
    s.tick();
    s.take();
    s.batches_received(2);
    s.command(Command::Drive { player: 1, vehicle: NetId::NONE, model: 0, seat: -3, pose: None });
    s.arrival(3, 0);
    s.place_at(3, [0.0; 3]);
    s.tick_n(7);
    let create = s.take().into_iter().find_map(|(player, msg)| match msg {
        EntityMessage::Create { netid, owner, epoch, pose, .. } if player == 3 && netid == car => Some((owner, epoch, pose)),
        _ => None,
    });
    let (owner, epoch, pose) = create.expect("le spectateur arrive à côté de la voiture garée");
    assert_eq!((owner, epoch), (0, 2));
    assert_eq!((pose.header().epoch, pose.header().sequence, pose.position()), (epoch, 0, parked));
    let Pose::Vehicle(v) = pose else { unreachable!() };
    assert_eq!((v.velocity, v.angular_velocity, v.flags), ([0; 3], [0; 3], LIGHTS));
    assert_eq!((v.throttle, v.steering, v.brake), (0, 0, 0));
    assert!(s.batches_received(2).into_iter().flat_map(|(_, poses)| poses).any(|p| p == pose), "même mandat pour le spectateur déjà là");
    let h = s.h();
    assert_eq!(s.m.accept(1, vehicle_pose(1, 46, s.tick as u32), h), Err(PoseError::Owner));
    s.command(Command::Drive { player: 3, vehicle: car, model: 0, seat: -1, pose: None });
    assert_eq!(s.m.accept(3, vehicle_pose(3, 1, s.tick as u32), h), Ok(()), "la séquence repart à un");
}

/// Ce qui dure d'un personnage (tenue, vêtements, objets, armes par os, place, véhicule sous ses pieds) : à ceux qui le voient à chaque
/// changement, à celui qui commence à le voir avec son `Create`, et rien d'autre ; ce qui est revenu au repos ne se redit pas.
#[test]
fn what_lasts_goes_to_those_who_see() {
    let mut s = Scene::new(Settings::default());
    for player in [2, 3] {
        s.reads.insert(player, READS);
    }
    let a = s.arrival(1, 0);
    for p in [2, 3] {
        s.arrival(p, 0);
    }
    s.place_at(1, [0.0; 3]);
    s.place_at(2, [10.0, 0.0, 0.0]);
    s.place_at(3, [1000.0, 0.0, 0.0]);
    s.tick_n(2);
    s.take();
    let pieces = macca_sync::Pieces::from_slice(&[(1, 2), (3, 4)]);
    let held = macca_sync::Held::from_slice(&[macca_sync::HeldItem { model: 5, ..Default::default() }]);
    let build = macca_sync::WeaponBuild::new(7, &[1, 2, 3]);
    let told = [
        (Command::Look { player: 1, outfit: 7, weapon: 9 }, EntityMessage::Look { ped: a, outfit: 7, weapon: 9 }),
        (Command::Clothes { player: 1, pieces }, EntityMessage::Clothes { ped: a, pieces }),
        (Command::Appearance { player: 1, part: 0, pieces }, EntityMessage::Appearance { ped: a, part: 0, pieces }),
        (Command::Appearance { player: 1, part: 1, pieces }, EntityMessage::Appearance { ped: a, part: 1, pieces }),
        (Command::Opacity { player: 1, entity: NetId::NONE, alpha: 0 }, EntityMessage::Opacity { entity: a, alpha: 0 }),
        (Command::Moisture { player: 1, wet: 200, sweat: 40 }, EntityMessage::Moisture { ped: a, wet: 200, sweat: 40 }),
        (Command::Frozen { player: 1, entity: NetId::NONE, on: true }, EntityMessage::Frozen { entity: a, on: true }),
        (Command::Held { player: 1, held }, EntityMessage::Held { ped: a, held }),
        (Command::Weapon { player: 1, bone: 0, build }, EntityMessage::Weapon { ped: a, bone: 0, build }),
        (Command::Weapon { player: 1, bone: 6, build: build.lit(true) }, EntityMessage::Weapon { ped: a, bone: 6, build: build.lit(true) }),
    ];
    for (c, m) in &told {
        s.command(c.clone());
        assert_eq!(s.take(), [(2, *m)], "au joueur 2 seul");
        s.command(c.clone());
        assert!(s.take().is_empty(), "la même : rien");
    }
    s.tick_n(6 * HZ as usize);
    assert!(s.take().is_empty(), "rien n'est redit");
    s.command(Command::Weapon { player: 1, bone: 6, build: macca_sync::WeaponBuild::default() });
    assert_eq!(s.take().len(), 1);
    // Le joueur 3 arrive : tout d'un coup, après le `Create`, sans l'arme qui n'est plus rangée.
    s.place_at(3, [20.0, 0.0, 0.0]);
    s.tick_n(HZ as usize);
    let about: Vec<EntityMessage> = s.take().into_iter().filter(|(p, _)| *p == 3).map(|(_, m)| m).collect();
    let i = about.iter().position(|m| matches!(m, EntityMessage::Create { netid, .. } if *netid == a)).expect("créé");
    assert_eq!(about[i + 1], EntityMessage::Player { ped: a, player: 1 });
    assert_eq!(about[i + 2..][..9], told[..9].iter().map(|(_, m)| *m).collect::<Vec<_>>()[..]);

    let mut s = Scene::new(Settings { weapon_parts: false, held_objects: false, appearance: false, opacity: false, moisture: false, ..Settings::default() });
    s.arrival(1, 0);
    s.arrival(2, 0);
    s.place_at(1, [0.0; 3]);
    s.place_at(2, [10.0, 0.0, 0.0]);
    s.tick_n(2);
    s.take();
    s.command(Command::Weapon { player: 1, bone: 0, build });
    s.command(Command::Held { player: 1, held });
    s.command(Command::Opacity { player: 1, entity: NetId::NONE, alpha: 0 });
    s.command(Command::Moisture { player: 1, wet: 255, sweat: 0 });
    assert!(s.take().is_empty(), "le serveur ne les veut pas");
}

/// La population d'un joueur : créée à son nom (il reçoit `Spawned`), vue des autres, la place et la tenue de ses
/// personnages redites aux autres ; retirée avec ses messages.
#[test]
fn a_shared_population_is_seen_by_the_others() {
    let mut s = Scene::new(Settings::default());
    s.arrival(1, 0);
    s.arrival(2, 0);
    s.place_at(1, [0.0; 3]);
    s.place_at(2, [10.0, 0.0, 0.0]);
    s.tick_n(2);
    s.take();
    let (npc, car) = (s.ids.allocate().unwrap(), s.ids.allocate().unwrap());
    s.command(Command::Spawn { player: 1, token: 5, netid: npc, kind: KIND_PED, model: 3, pose: ped_pose(npc, 1, 0, s.tick, [3.0, 0.0, 0.0]) });
    s.command(Command::Spawn { player: 1, token: 6, netid: car, kind: KIND_VEHICLE, model: 9, pose: vehicle([4.0, 0.0, 0.0]) });
    let got = s.take();
    assert!(got.contains(&(1, EntityMessage::Spawned { token: 5, netid: npc, epoch: 1 })), "{got:?}");
    assert!(got.contains(&(1, EntityMessage::Spawned { token: 6, netid: car, epoch: 1 })), "{got:?}");
    s.tick_n(2);
    let (created, _) = s.created_removed(2);
    assert!(created.contains(&npc) && created.contains(&car), "le joueur 2 les voit : {created:?}");
    assert!(!s.visible(1).contains(&npc), "le joueur 1 les simule : pas de copie chez lui");
    s.take();
    s.command(Command::NpcSeat { ped: npc, vehicle: car, seat: -1 });
    s.command(Command::NpcLook { ped: npc, outfit: 0x31, weapon: 0 });
    let got = s.take();
    assert_eq!(got, [(2, EntityMessage::Seat { ped: npc, vehicle: car, seat: -1 }), (2, EntityMessage::Look { ped: npc, outfit: 0x31, weapon: 0 })]);
    s.command(Command::NpcSeat { ped: npc, vehicle: car, seat: -1 });
    assert!(s.take().is_empty(), "la même place : rien");
    s.command(Command::Destroy { netid: npc });
    s.tick_n(5 * HZ as usize);
    let got = s.take();
    assert!(!got.iter().any(|(_, m)| matches!(m, EntityMessage::Seat { ped, .. } | EntityMessage::Look { ped, .. } if *ped == npc)), "{got:?}");
}

/// Un geste (coup de mêlée, point visé, montée, recharge) : à ceux qui voient son joueur, pas aux autres.
#[test]
fn a_strike_is_told_to_those_who_see_it() {
    let mut s = Scene::new(Settings::default());
    let a = s.arrival(1, 0);
    let b = s.arrival(2, 0);
    s.arrival(3, 0);
    s.place_at(1, [0.0, 0.0, 0.0]);
    s.place_at(2, [5.0, 0.0, 0.0]);
    s.place_at(3, [5000.0, 0.0, 0.0]);
    s.tick_n(HZ as usize);
    s.take();
    s.command(Command::Strike { player: 1, target: b, key: 0xf674_f890 });
    assert_eq!(s.take(), [(2, EntityMessage::Strike { ped: a, target: b, key: 0xf674_f890 })]);
    s.command(Command::Aim { player: 1, point: [1.0, 2.0, 3.0] });
    assert_eq!(s.take(), [(2, EntityMessage::Aim { ped: a, point: [1.0, 2.0, 3.0] })]);
    let clip = Clip { dict: 1, clip: 2, phase: 0.5, speed: 0.2, rate: 1.0, filter: 0, flags: 0 };
    s.command(Command::Clip { player: 1, clip });
    assert_eq!(s.take(), [(2, EntityMessage::Clip { ped: a, clip })]);
}

/// Une explosion et ce qui est lancé : à ceux qui voient ce joueur ; trop loin de lui, trop souvent, ou sans dégâts entre joueurs : rien.
#[test]
fn a_blast_is_told_within_bounds() {
    let scene = |settings| {
        let mut s = Scene::new(settings);
        let a = s.arrival(1, 0);
        s.arrival(2, 0);
        s.place_at(1, [0.0, 0.0, 0.0]);
        s.place_at(2, [5.0, 0.0, 0.0]);
        s.tick_n(HZ as usize);
        s.take();
        (s, a)
    };
    let blast = |x: f32, power| Command::Blast { player: 1, kind: 0, power, at: [x, 0.0, 0.0] };
    let (mut s, a) = scene(Settings::default());
    s.command(blast(30.0, 60_000));
    assert_eq!(s.take(), [(2, EntityMessage::Blast { ped: a, kind: 0, power: 2000, at: [30.0, 0.0, 0.0] })]);
    s.command(blast(600.0, 100));
    assert_eq!(s.take(), []);
    (0..30).for_each(|_| s.command(blast(30.0, 100)));
    assert!(s.take().len() <= 10);
    let flight = Command::Flight { player: 1, model: 9, time_ms: 1, at: [1.0; 3], turn: [0; 3] };
    s.command(flight.clone());
    assert_eq!(s.take(), [(2, EntityMessage::Flight { ped: a, model: 9, time_ms: 1, at: [1.0; 3], turn: [0; 3] })]);
    let pane = |x: f32| Command::Glass { player: 1, at: [x, 0.0, 1.0], push: [0.0, 4.0, 0.0], profile: 1 };
    s.command(pane(1.0));
    assert_eq!(s.take(), [(2, EntityMessage::Glass { ped: a, at: [1.0, 0.0, 1.0], push: [0.0, 4.0, 0.0], profile: 1 })]);
    s.command(pane(40.0));
    assert_eq!(s.take(), [], "il n'y est pas");
    // Une bouteille : prise près de lui, posée, reprise par l'autre ; celui qui ne la tient plus ne la pose plus.
    let bottle = |player, state, at: f32| Command::Loose { player, key: 7, object: Loose { model: 9, from: [1.0, 0.0, 1.0], state, time_ms: 1, at: [at, 0.0, 1.0], turn: [0; 3] } };
    let told = |m: Vec<(u32, EntityMessage)>| m.into_iter().map(|(p, m)| if let EntityMessage::Loose { state, .. } = m { (p, state) } else { (p, 99) }).collect::<Vec<_>>();
    s.command(bottle(1, loose::REST, 1.0));
    assert_eq!(told(s.take()), [], "jamais prise");
    s.command(bottle(1, loose::HELD, 1.0));
    s.command(bottle(1, loose::REST, 4.0));
    assert_eq!(told(s.take()), [(2, loose::HELD), (2, loose::REST)]);
    s.command(bottle(2, loose::REST, 5.0));
    assert_eq!(told(s.take()), [], "ce n'est pas lui qui la tient");
    s.command(bottle(2, loose::HELD, 4.0));
    assert_eq!(told(s.take()), [(1, loose::HELD)]);
    // Une arme tombée : le premier la prend, le second l'apprend.
    {
        let (mut s, _) = scene(Settings::default());
        s.command(Command::Dropped { player: 1, key: 8, build: macca_sync::WeaponBuild::new(5, &[1]), time_ms: 1, at: [1.0, 0.0, 1.0] });
        assert!(matches!(s.take()[..], [(2, EntityMessage::Dropped { key: 8, .. })]));
        let take = |player| Command::Loose { player, key: 8, object: Loose { model: 5, from: [1.0, 0.0, 1.0], state: loose::TAKEN, time_ms: 1, at: [1.0, 0.0, 1.0], turn: [0; 3] } };
        s.command(take(2));
        assert_eq!(told(s.take()), [(1, loose::GONE)]);
        s.command(take(1));
        assert_eq!(told(s.take()), [(1, loose::LOST)]);
    }
    {
        let (mut s, _) = scene(Settings::default());
        s.command(bottle(1, loose::HELD, 1.0));
        s.command(Command::Departure { player: 1 });
        assert_eq!(told(s.take()).iter().filter(|m| m.1 == loose::GONE).count(), 1, "partie avec lui");
    }
    let line = Command::Speech { player: 1, voice: 5, line: 6, take: 2 };
    s.command(line.clone());
    assert_eq!(s.take(), [(2, EntityMessage::Speech { ped: a, voice: 5, line: 6, take: 2 })]);
    (0..30).for_each(|_| s.command(line.clone()));
    assert!(s.take().len() < 4);
    let (mut s, _) = scene(Settings { player_damage: false, ..Settings::default() });
    s.command(blast(30.0, 100));
    assert_eq!(s.take(), []);
    let (mut s, _) = scene(Settings { blasts: false, ..Settings::default() });
    s.command(blast(30.0, 100));
    s.command(flight);
    assert_eq!(s.take(), []);
}

/// Debout sur un véhicule connu : dit aux autres au changement, redit de temps en temps ; un véhicule inconnu, écarté.
#[test]
fn a_player_standing_on_a_vehicle_is_told() {
    let mut s = Scene::new(Settings::default());
    let a = s.arrival(1, 0);
    s.arrival(2, 0);
    s.place_at(1, [0.0, 0.0, 0.0]);
    s.place_at(2, [5.0, 0.0, 0.0]);
    s.tick_n(6 * HZ as usize);
    s.take();
    s.command(Command::Aboard { player: 1, vehicle: NetId { index: 900, generation: 1 } });
    assert_eq!(s.take(), []);
    s.command(Command::Aboard { player: 1, vehicle: a });
    assert_eq!(s.take(), [], "un personnage n'est pas un véhicule");
    s.command(Command::Aboard { player: 1, vehicle: NetId::NONE });
    assert_eq!(s.take(), []);
}

/// Une porte poussée : à ceux qui voient ce joueur ; arrachée, aussi à celui qui arrive après, une fois.
#[test]
fn a_broken_door_is_told_to_those_who_come_later() {
    let mut s = Scene::new(Settings::default());
    let a = s.arrival(1, 0);
    s.arrival(2, 0);
    s.place_at(1, [0.0, 0.0, 0.0]);
    s.place_at(2, [5.0, 0.0, 0.0]);
    s.tick_n(6 * HZ as usize);
    s.take();
    let door = |ratio| Command::Door { player: 1, door: 7, time_ms: 3, ratio };
    s.command(door(40));
    assert_eq!(s.take(), [(2, EntityMessage::Door { ped: a, door: 7, time_ms: 3, ratio: 40 })]);
    s.command(door(macca_sync::DOOR_BROKEN));
    assert_eq!(s.take().len(), 1);
    s.arrival(3, 0);
    s.place_at(3, [5000.0, 0.0, 0.0]);
    s.tick_n(12 * HZ as usize);
    let told: Vec<_> = s.take().into_iter().filter(|(_, m)| matches!(m, EntityMessage::Door { .. })).collect();
    assert_eq!(told, [(3, EntityMessage::Door { ped: a, door: 7, time_ms: 0, ratio: macca_sync::DOOR_BROKEN })]);
    let mut s = Scene::new(Settings { doors: false, ..Settings::default() });
    s.arrival(1, 0);
    s.arrival(2, 0);
    s.place_at(1, [0.0, 0.0, 0.0]);
    s.place_at(2, [5.0, 0.0, 0.0]);
    s.tick_n(HZ as usize);
    s.take();
    s.command(door(40));
    assert_eq!(s.take(), []);
}

/// La pose du corps : aux joueurs proches qui la lisent, une fois chacune, dans leur budget.
#[test]
fn a_body_goes_to_near_players_who_read_it() {
    let mut s = Scene::new(Settings { body_bytes_per_second: 3000, ..Settings::default() });
    let a = s.arrival(1, 0);
    for (player, x) in [(2, 10.0), (3, 60.0), (4, 5.0)] {
        s.arrival(player, 0);
        s.reads.insert(player, if player == 4 { 2 } else { READS });
        s.place_at(player, [x, 0.0, 0.0]);
    }
    s.place_at(1, [0.0, 0.0, 0.0]);
    s.tick_n(HZ as usize);
    let bodies = |s: &Scene, player: u32| -> Vec<(NetId, Body)> {
        s.lane.take_sent(player).iter().filter(|b| b[0] == VERSION_BODY).flat_map(|b| read_bodies(b).unwrap().1).collect()
    };
    let body = |time_ms| Body { time_ms, frame: macca_sync::Frame::Ped, root: [0; 3], turns: [time_ms; BODY_BONES], grip: None };
    let tell = |s: &mut Scene, netid, time_ms| {
        let mut batch = Vec::new();
        write_bodies(0, [(netid, &body(time_ms))].into_iter(), BATCH_MAX, &mut batch);
        s.lane.deliver(1, batch);
    };
    let first = (s.h().us / 1000) as u32;
    tell(&mut s, a, first);
    s.tick_n(3);
    assert_eq!(bodies(&s, 2), [(a, body(first))], "une fois");
    assert!(bodies(&s, 3).is_empty(), "trop loin");
    assert!(bodies(&s, 4).is_empty(), "un programme d'avant");
    // Au plus 3 000 octets par seconde (plus un quart de seconde d'avance), quoi qu'il envoie.
    for _ in 0..u32::from(u8::MAX) {
        let time = (s.h().us / 1000) as u32;
        tell(&mut s, a, time);
        s.tick();
    }
    let sent = bodies(&s, 2);
    let most = (255.0 / 60.0 + 0.25) * 3000.0 / (BATCH_HEADER_SIZE + BODY_SIZE) as f32;
    assert!(sent.len() > 60 && sent.len() as f32 <= most + 1.0, "{} pour {most}", sent.len());
    // Le corps d'un autre ne passe pas sous le nom d'un joueur.
    let other = s.peds[&2];
    let time = (s.h().us / 1000) as u32;
    tell(&mut s, other, time);
    s.tick_n(30);
    assert!(bodies(&s, 3).is_empty() && !bodies(&s, 2).iter().any(|(_, b)| b.time_ms == time));
}

#[test]
fn only_a_congested_witness_skips_intermediate_bodies_while_positions_keep_coming() {
    struct Link<'a>(&'a MemoryLane, bool);
    impl FastLane for Link<'_> {
        fn congested(&self, player: u32) -> bool { self.1 && player == 2 }
        fn credit(&self, player: u32) -> usize { self.0.credit(player) }
        fn receive(&self) -> Option<(u32, Vec<u8>)> { self.0.receive() }
        fn send(&self, player: u32, batch: &[u8]) -> Result<(), macca_sync::SendError> {
            self.0.send(player, batch)
        }
    }
    let mut s = Scene::new(Settings::default());
    for player in 1..=3 {
        s.arrival(player, 0);
        s.reads.insert(player, READS);
        s.place_at(player, [player as f32, 0.0, 0.0]);
    }
    s.tick_n(60);
    for player in 2..=3 { s.lane.take_sent(player); }
    let actor = s.peds[&1];
    for frame in 0..=9 {
        s.place_at(1, [1.0 + frame as f32 * 0.05, 0.0, 0.0]);
        let body = Body { time_ms: (s.h().us / 1000) as u32, frame: macca_sync::Frame::World,
            root: [0; 3], turns: [frame; BODY_BONES], grip: None };
        let mut batch = Vec::new();
        write_bodies(0, [(actor, &body)].into_iter(), BATCH_MAX, &mut batch);
        s.lane.deliver(1, batch);
        s.tick += 1;
        let h = s.h();
        while let Some((id, data)) = s.lane.receive() { s.m.receive(id, &data, h); }
        for id in 1..=3 { s.lane.set_credit(id, s.credit); }
        s.m.tick(h, &Link(&s.lane, frame < 9), &mut s.messages);
        for player in 2..=3 {
            let batches = s.lane.take_sent(player);
            let bodies: Vec<_> = batches.iter().filter(|b| b[0] == VERSION_BODY)
                .flat_map(|b| read_bodies(b).unwrap().1).collect();
            assert_eq!(batches.len() - bodies.len(), 1, "position du tour {frame} pour {player}");
            // Première pose, puis au plus 15 Hz. Reprise immédiate à la sortie de congestion.
            if player == 3 || matches!(frame, 0 | 4 | 8 | 9) {
                assert_eq!(bodies, [(actor, body)]);
            } else {
                assert!(bodies.is_empty(), "corps intermédiaire du tour {frame} pour {player}");
            }
        }
    }
}

#[test]
fn the_body_and_its_kind_use_at_most_half_the_remaining_credit() {
    let mut s = Scene::new(Settings::default());
    s.lane = MemoryLane::with_datagram_kind();
    let actor = s.arrival(1, 0);
    s.arrival(2, 0);
    s.reads.insert(2, READS);
    s.place_at(1, [0.0; 3]);
    s.place_at(2, [1.0; 3]);
    s.tick_n(30);
    s.lane.take_sent(2);
    let body = Body { time_ms: (s.h().us / 1000) as u32, frame: macca_sync::Frame::Ped,
        root: [0; 3], turns: [0; BODY_BONES], grip: None };
    let mut batch = Vec::new();
    assert_eq!(write_bodies(0, [(actor, &body)].into_iter(), BATCH_MAX, &mut batch), 1);
    let cost = batch.len() + 1;
    s.lane.deliver(1, batch);
    s.credit = cost * 2 - 1;
    s.tick();
    assert!(s.lane.take_sent(2).is_empty());
    s.credit += 1;
    s.tick();
    let sent = s.lane.take_sent(2);
    assert_eq!(sent.len(), 1);
    assert_eq!(read_bodies(&sent[0]).unwrap().1, [(actor, body)]);
    assert_eq!(s.lane.credit(2), cost);
}

#[test]
fn a_player_precedes_a_closer_passerby_with_only_one_body_of_credit() {
    let mut s = Scene::new(Settings { body_bytes_per_second: 4 * (BATCH_HEADER_SIZE + BODY_SIZE), ..Settings::default() });
    let player = s.arrival(1, 0);
    s.arrival(2, 0);
    s.reads.insert(2, READS);
    s.place_at(1, [8.0, 0.0, 0.0]);
    s.place_at(2, [0.0; 3]);
    s.tick();
    let npc = s.ids.allocate().unwrap();
    s.command(Command::Spawn { player: 1, token: 5, netid: npc, kind: KIND_PED, model: 3,
        pose: ped_pose(npc, 1, 0, s.tick, [1.0, 0.0, 0.0]) });
    s.tick_n(60);
    let sent = |s: &Scene| -> Vec<NetId> {
        s.lane.take_sent(2).iter().filter(|b| b[0] == VERSION_BODY)
            .flat_map(|b| read_bodies(b).unwrap().1).map(|(id, _)| id).collect()
    };
    let send = |s: &mut Scene, ids: &[NetId]| {
        let body = Body { time_ms: (s.h().us / 1000) as u32, frame: macca_sync::Frame::World,
            root: [0; 3], turns: [0; BODY_BONES], grip: None };
        let mut batch = Vec::new();
        assert_eq!(write_bodies(0, ids.iter().map(|&id| (id, &body)), BATCH_MAX, &mut batch), ids.len());
        s.lane.deliver(1, batch);
        s.tick();
    };
    // Le joueur vient de passer. Le passant attend depuis plus longtemps.
    send(&mut s, &[player]);
    assert_eq!(sent(&s), [player]);
    s.tick_n(20);
    send(&mut s, &[npc, player]);
    assert_eq!(sent(&s), [player]);
    s.tick_n(20);
    assert_eq!(sent(&s), [npc]);
}

/// Le corps d'un joueur et sa pose, à cette distance du témoin ; vrai si le témoin reçoit ce corps.
fn body_at(s: &mut Scene, actor: NetId, x: f32) -> bool {
    s.place_at(1, [x, 0.0, 0.0]);
    let body = Body { time_ms: (s.h().us / 1000) as u32, frame: macca_sync::Frame::Ped, root: [0; 3], turns: [0; BODY_BONES], grip: None };
    let mut batch = Vec::new();
    write_bodies(0, [(actor, &body)].into_iter(), BATCH_MAX, &mut batch);
    s.lane.deliver(1, batch);
    s.tick();
    s.lane.take_sent(2).iter().filter(|b| b[0] == VERSION_BODY).any(|b| read_bodies(b).unwrap().1.iter().any(|(id, _)| *id == actor))
}

/// Entré à `sync_bodyMeters`, le corps n'en sort qu'au-delà de 1,15 fois : près de la limite, il ne s'allume et ne s'éteint plus à chaque pas.
#[test]
fn a_body_enters_at_its_range_and_leaves_only_beyond_the_margin() {
    let mut s = Scene::new(Settings::default());
    let a = s.arrival(1, 0);
    s.arrival(2, 0);
    s.reads.insert(2, READS);
    s.place_at(2, [0.0; 3]);
    s.place_at(1, [32.0, 0.0, 0.0]);
    s.tick_n(HZ as usize);
    s.lane.take_sent(2);
    assert!(!body_at(&mut s, a, 32.0), "pas encore entré");
    assert!(body_at(&mut s, a, 29.5), "entré sous 30 m");
    for x in [31.0, 33.0, 34.0, 32.0, 30.5] {
        assert!(body_at(&mut s, a, x), "gardé à {x} m");
    }
    assert!(!body_at(&mut s, a, 35.0), "sorti au-delà de 34,5 m");
    assert!(!body_at(&mut s, a, 32.0), "pas revenu avant 30 m");
    assert!(body_at(&mut s, a, 30.0), "revenu à 30 m");
    // Une portée nulle : jamais.
    let mut s = Scene::new(Settings { body_m: 0.0, ..Settings::default() });
    let a = s.arrival(1, 0);
    s.arrival(2, 0);
    s.reads.insert(2, READS);
    s.place_at(2, [0.0; 3]);
    s.tick_n(HZ as usize);
    assert!(!body_at(&mut s, a, 1.0));
}

/// Une foule proche qui remplit la voie ne prive plus le corps d'un joueur : il passe avant les poses des passants, qui gardent le reste.
#[test]
fn a_players_body_goes_before_the_crowd_when_the_lane_is_short() {
    const CROWD: u32 = 60;
    let mut s = Scene::new(Settings::default());
    let a = s.arrival(1, 0);
    s.arrival(2, 0);
    s.reads.insert(1, READS);
    s.reads.insert(2, READS);
    s.place_at(1, [5.0, 0.0, 0.0]);
    s.place_at(2, [0.0; 3]);
    s.tick();
    let mut crowd = Vec::new();
    for i in 0..CROWD {
        let npc = s.ids.allocate().unwrap();
        let at = [i as f32 * 0.5, 3.0, 0.0];
        s.command(Command::Spawn { player: 1, token: i, netid: npc, kind: KIND_PED, model: 3, pose: ped_pose(npc, 1, 0, s.tick, at) });
        crowd.push((npc, at));
    }
    s.tick_n(HZ as usize);
    s.lane.take_sent(2);
    // Une voie de 1 000 octets par battement : la foule seule en voudrait davantage.
    s.credit = 1000;
    let (mut bodies, before) = (0, s.m.counters.poses_sent);
    for step in 1..=HZ {
        let poses: Vec<Pose> = crowd.iter().map(|&(npc, [x, y, z])| {
            let epoch = s.m.record(npc).unwrap().epoch;
            ped_pose(npc, epoch, step, s.tick, [x + step as f32 * 0.02, y, z])
        }).collect();
        for chunk in poses.chunks(20) {
            let mut batch = write_batch(0, chunk).unwrap();
            batch[2] = READS;
            s.lane.deliver(1, batch);
        }
        let x = 5.0 + step as f32 * 0.02;
        if body_at(&mut s, a, x) {
            bodies += 1;
        }
    }
    let poses = s.m.counters.poses_sent - before;
    assert!(bodies >= HZ / 2, "{bodies} corps du joueur en une seconde");
    assert!(poses >= u64::from(HZ) * 20, "{poses} poses en une seconde : la foule passe encore");
}

#[test]
fn bodies_and_clips_cross_wrap_without_replaying_old_captures() {
    use macca_sync::{ClipPair, clip_flags};
    let mut s = Scene::new(Settings::default());
    s.tick = (1u64 << 32) * u64::from(HZ) / 1000 - 20;
    let ped = s.arrival(1, 0);
    s.arrival(2, 0);
    s.reads.insert(2, READS);
    s.place_at(1, [0.0; 3]);
    s.place_at(2, [2.0; 3]);
    s.tick_n(16);
    s.take();
    let clip = Clip { dict: 3, clip: 4, speed: 1.0, rate: 1.0, flags: clip_flags::LOOP, ..Clip::NONE };
    let clips = ClipPair::single(clip);
    let emit = |s: &mut Scene, time_ms| {
        let mut batch = Vec::new();
        let body = Body { time_ms, frame: macca_sync::Frame::World, root: [0; 3], turns: [0; BODY_BONES], grip: None };
        write_bodies(0, [(ped, &body)].into_iter(), BATCH_MAX, &mut batch);
        s.lane.deliver(1, batch);
        s.command(Command::Clips { player: 1, time_ms, clips });
        s.tick();
        let sent = s.lane.take_sent(2).iter().filter(|b| b[0] == VERSION_BODY)
            .flat_map(|b| read_bodies(b).unwrap().1).collect::<Vec<_>>();
        let messages = s.take();
        (sent.len(), messages.iter().filter(|(_, m)| matches!(m, EntityMessage::Clips { .. })).count())
    };
    let before = (s.h().us / 1000) as u32;
    assert_eq!(emit(&mut s, before), (1, 1));
    s.tick_n(8);
    let after = (s.h().us / 1000) as u32;
    assert!(after < before);
    assert_eq!(emit(&mut s, after), (1, 1));
    assert_eq!(emit(&mut s, after.wrapping_sub(7000)), (0, 0));
    assert_eq!(emit(&mut s, after + 500), (0, 0));
    s.tick_n(80);
    s.arrival(3, 0);
    s.reads.insert(3, READS);
    s.place_at(3, [1.0; 3]);
    s.tick_n(10);
    assert!(s.visible(3).contains(&ped));
    assert!(!s.lane.take_sent(3).iter().any(|b| b[0] == VERSION_BODY));
    assert!(s.take().contains(&(3, EntityMessage::Clips { ped, time_ms: after, clips })));
}

/// Un coup : transmis au seul joueur de la cible, avec le personnage du tireur ; ni à soi-même, ni hors de portée,
/// ni au-delà du plafond par seconde, ni avec `sync_playerDamage 0`.
#[test]
fn a_hit_goes_to_the_target_player_only() {
    let mut s = Scene::new(Settings::default());
    let a = s.arrival(1, 0);
    let b = s.arrival(2, 0);
    s.arrival(3, 0);
    s.place_at(1, [0.0, 0.0, 0.0]);
    s.place_at(2, [20.0, 0.0, 0.0]);
    s.place_at(3, [5.0, 0.0, 0.0]);
    s.tick();
    s.take();
    s.command(Command::Hit { player: 1, from: NetId::NONE, target: b, damage: 40, weapon: 7, stamp: None });
    assert_eq!(s.take(), [(2, EntityMessage::Hit { ped: b, from: a, damage: 40, weapon: 7 })]);
    s.command(Command::Hit { player: 1, from: NetId::NONE, target: a, damage: 40, weapon: 7, stamp: None });
    assert!(s.take().is_empty(), "pas à soi-même");
    s.command(Command::Hit { player: 1, from: NetId::NONE, target: b, damage: 60_000, weapon: 7, stamp: None });
    assert!(matches!(s.take()[..], [(2, EntityMessage::Hit { damage: 1000, .. })]), "plafonné");
    for _ in 0..40 {
        s.command(Command::Hit { player: 1, from: NetId::NONE, target: b, damage: 1, weapon: 7, stamp: None });
    }
    assert!(s.take().len() < 40, "au plus 30 par seconde");
    s.place_at(2, [900.0, 0.0, 0.0]);
    s.tick_n(HZ as usize);
    s.take();
    s.command(Command::Hit { player: 1, from: NetId::NONE, target: b, damage: 40, weapon: 7, stamp: None });
    assert!(s.take().is_empty(), "hors de portée");
    let mut off = Scene::new(Settings { player_damage: false, ..Settings::default() });
    off.arrival(1, 0);
    let b = off.arrival(2, 0);
    off.place_at(1, [0.0; 3]);
    off.place_at(2, [1.0, 0.0, 0.0]);
    off.tick();
    off.take();
    off.command(Command::Hit { player: 1, from: NetId::NONE, target: b, damage: 40, weapon: 7, stamp: None });
    assert!(off.take().is_empty(), "sync_playerDamage 0");
}

/// Un coup à un passant de la population d'un autre : transmis à son propriétaire, même avec `sync_playerDamage 0` ; pas
/// au tireur s'il est le sien, ni à un véhicule.
#[test]
fn a_hit_on_a_passerby_goes_to_its_owner() {
    let mut s = Scene::new(Settings { player_damage: false, ..Settings::default() });
    s.arrival(1, 0);
    let b = s.arrival(2, 0);
    s.place_at(1, [0.0; 3]);
    s.place_at(2, [10.0, 0.0, 0.0]);
    s.tick_n(2);
    s.take();
    let (npc, car) = (s.ids.allocate().unwrap(), s.ids.allocate().unwrap());
    s.command(Command::Spawn { player: 1, token: 5, netid: npc, kind: KIND_PED, model: 3, pose: ped_pose(npc, 1, 0, s.tick, [3.0, 0.0, 0.0]) });
    s.command(Command::Spawn { player: 1, token: 6, netid: car, kind: KIND_VEHICLE, model: 9, pose: vehicle([4.0, 0.0, 0.0]) });
    s.tick_n(2);
    s.take();
    s.command(Command::Hit { player: 2, from: NetId::NONE, target: npc, damage: 30, weapon: 7, stamp: None });
    assert_eq!(s.take(), [(1, EntityMessage::Hit { ped: npc, from: b, damage: 30, weapon: 7 })]);
    s.command(Command::Hit { player: 1, from: NetId::NONE, target: npc, damage: 30, weapon: 7, stamp: None });
    assert!(s.take().is_empty(), "le sien : rien");
    s.command(Command::Hit { player: 2, from: NetId::NONE, target: car, damage: 30, weapon: 7, stamp: None });
    assert!(s.take().is_empty(), "un véhicule : rien");
}

/// L'apparence d'un véhicule : gardée, dite à celui qui le voit avec son `Create`, puis à chaque changement ; seulement par
/// celui qui le simule.
#[test]
fn a_vehicle_look_comes_with_its_create() {
    // Sans attente entre deux changements de zone : le joueur 2, venu de loin, rejoint tout de suite la zone du joueur 1.
    let mut s = Scene::new(Settings { areas: crate::AreaSettings { dwell_us: 0, ..Default::default() }, ..Settings::default() });
    for player in [2, 3] {
        s.reads.insert(player, READS);
    }
    s.arrival(1, 0);
    s.arrival(2, 0);
    s.place_at(1, [0.0, 0.0, 0.0]);
    s.place_at(2, [5000.0, 0.0, 0.0]);
    s.tick_n(2);
    s.take();
    let car = s.ids.allocate().unwrap();
    s.command(Command::Spawn { player: 1, token: 6, netid: car, kind: KIND_VEHICLE, model: 9, pose: vehicle([4.0, 0.0, 0.0]) });
    let look = macca_sync::VehicleLook { seed: 0x1234, dirt: 20, parts: 7, recipe: macca_sync::VehicleLook::EMPTY_RECIPE };
    s.command(Command::VehicleLook { player: 2, vehicle: car, look });
    s.command(Command::VehicleLook { player: 1, vehicle: car, look });
    s.take();
    assert!(!s.take().iter().any(|(_, m)| matches!(m, EntityMessage::VehicleLook { .. })), "personne ne le voit");
    s.place_at(2, [5.0, 0.0, 0.0]);
    s.tick_n(HZ as usize);
    let seen = s.take();
    let created = seen.iter().position(|(p, m)| *p == 2 && matches!(m, EntityMessage::Create { netid, .. } if *netid == car)).unwrap();
    assert_eq!(seen[created + 1], (2, EntityMessage::VehicleLook { vehicle: car, look }));
    let dirty = macca_sync::VehicleLook { dirt: 200, ..look };
    s.command(Command::VehicleLook { player: 1, vehicle: car, look: dirty });
    assert_eq!(s.take(), [(2, EntityMessage::VehicleLook { vehicle: car, look: dirty })]);
    s.command(Command::VehicleLook { player: 1, vehicle: car, look: dirty });
    assert!(s.take().is_empty(), "la même : rien");
    // Son état, par le même chemin.
    let wear = macca_sync::VehicleWear { tyres: 1, ..Default::default() };
    s.command(Command::VehicleWear { player: 2, vehicle: car, wear });
    assert!(s.take().is_empty(), "pas le sien");
    s.command(Command::VehicleWear { player: 1, vehicle: car, wear });
    assert_eq!(s.take(), [(2, EntityMessage::VehicleWear { vehicle: car, wear })]);
    // Cachée par un script : par celui qui la simule seulement, et redite à qui arrive.
    let hidden = |player, alpha| Command::Opacity { player, entity: car, alpha };
    s.command(hidden(2, 0));
    s.command(hidden(1, 255));
    assert!(s.take().is_empty(), "pas la sienne ; déjà comme ça");
    s.command(hidden(1, 0));
    assert_eq!(s.take(), [(2, EntityMessage::Opacity { entity: car, alpha: 0 })]);
    // Figée par un script : de même ; un programme de la 0.6.0 ne le lit pas.
    let frozen = |player, on| Command::Frozen { player, entity: car, on };
    s.command(frozen(2, true));
    s.command(frozen(1, false));
    assert!(s.take().is_empty(), "pas la sienne ; déjà libre");
    s.command(frozen(1, true));
    s.command(frozen(1, true));
    assert_eq!(s.take(), [(2, EntityMessage::Frozen { entity: car, on: true })], "dite une fois");
    // Passée à l'atelier : ses pièces changées, par le même chemin.
    let parts = macca_sync::PartChanges::new(&[0x11, 0x22], &[0x33]);
    let tuned = |player, parts| Command::VehicleParts { player, vehicle: car, parts };
    s.command(tuned(2, parts));
    s.command(tuned(1, macca_sync::PartChanges::NONE));
    assert!(s.take().is_empty(), "pas la sienne ; encore d'origine");
    s.command(tuned(1, parts));
    s.command(tuned(1, parts));
    assert_eq!(s.take(), [(2, EntityMessage::VehicleParts { vehicle: car, parts })], "dites une fois");
    s.reads.insert(4, macca_sync::READS_FROZEN - 1);
    s.arrival(3, 0);
    s.arrival(4, 0);
    s.place_at(3, [6.0, 0.0, 0.0]);
    s.place_at(4, [6.0, 2.0, 0.0]);
    s.tick_n(HZ as usize);
    let got = s.take();
    assert!(got.contains(&(3, EntityMessage::Opacity { entity: car, alpha: 0 })) && got.contains(&(4, EntityMessage::Opacity { entity: car, alpha: 0 })));
    assert!(got.contains(&(3, EntityMessage::Frozen { entity: car, on: true })) && !got.iter().any(|(p, m)| *p == 4 && matches!(m, EntityMessage::Frozen { .. })));
    assert!(got.contains(&(3, EntityMessage::VehicleParts { vehicle: car, parts })) && !got.iter().any(|(p, m)| *p == 4 && matches!(m, EntityMessage::VehicleParts { .. })), "à qui arrive, s'il les lit");
    s.command(Command::Departure { player: 4 });
    s.take();
    s.command(tuned(1, macca_sync::PartChanges::NONE));
    let mut plain = s.take();
    plain.sort_by_key(|(p, _)| *p);
    assert_eq!(plain, [2, 3].map(|p| (p, EntityMessage::VehicleParts { vehicle: car, parts: macca_sync::PartChanges::NONE })), "remise d'origine");
    s.command(frozen(1, false));
    let mut free = s.take();
    free.sort_by_key(|(p, _)| *p);
    assert_eq!(free, [2, 3].map(|p| (p, EntityMessage::Frozen { entity: car, on: false })));
    s.command(hidden(1, 255));
    assert_eq!(s.take().iter().filter(|(_, m)| matches!(m, EntityMessage::Opacity { alpha: 255, .. })).count(), 2);
    s.command(Command::Departure { player: 3 });
    s.take();
    // Quitté, garé : son dernier conducteur le dit encore, les autres non.
    s.command(Command::Drive { player: 1, vehicle: car, model: 0, seat: -1, pose: None });
    s.command(Command::Drive { player: 1, vehicle: NetId::NONE, model: 0, seat: -3, pose: None });
    s.take();
    let closed = macca_sync::VehicleWear::default();
    s.command(Command::VehicleWear { player: 2, vehicle: car, wear: closed });
    assert!(s.take().is_empty(), "jamais conduit");
    s.command(Command::VehicleWear { player: 1, vehicle: car, wear: closed });
    assert_eq!(s.take(), [(2, EntityMessage::VehicleWear { vehicle: car, wear: closed })]);
}

/// Les portières qu'un joueur ouvre pour monter dans la voiture d'un autre (banc du 18/12 : fermées chez celui-ci) : à celui qui la
/// simule seulement, et de près ; l'état gardé reste le sien.
#[test]
fn a_door_opened_by_another_goes_to_who_simulates() {
    let mut s = Scene::new(Settings::default());
    s.arrival(1, 0);
    s.arrival(2, 0);
    s.place_at(1, [0.0, 0.0, 0.0]);
    s.place_at(2, [3.0, 0.0, 0.0]);
    s.tick_n(2);
    s.take();
    let car = s.ids.allocate().unwrap();
    s.command(Command::Spawn { player: 1, token: 6, netid: car, kind: KIND_VEHICLE, model: 9, pose: vehicle([4.0, 0.0, 0.0]) });
    s.tick_n(HZ as usize);
    s.take();
    let open = macca_sync::VehicleWear { doors: [150, 0, 0, 0, 0, 0], ..Default::default() };
    s.command(Command::VehicleWear { player: 2, vehicle: car, wear: open });
    assert_eq!(s.take(), [(1, EntityMessage::VehicleWear { vehicle: car, wear: open })], "à celui qui la simule, seulement");
    // Son état reste celui que dit son simulateur : redit tel quel, il part encore à l'autre.
    let closed = macca_sync::VehicleWear::default();
    s.command(Command::VehicleWear { player: 1, vehicle: car, wear: closed });
    assert_eq!(s.take(), [(2, EntityMessage::VehicleWear { vehicle: car, wear: closed })]);
    s.place_at(2, [40.0, 0.0, 0.0]);
    s.tick_n(2);
    s.take();
    s.command(Command::VehicleWear { player: 2, vehicle: car, wear: open });
    assert!(s.take().is_empty(), "loin d'elle : rien");
}

/// Un pneu crevé par un autre : à celui qui simule la voiture de le crever ; garée, le serveur le redit à tous.
#[test]
fn a_tyre_shot_by_another_goes_to_who_drives() {
    let scene = |player_damage: bool| {
        let mut s = Scene::new(Settings { player_damage, ..Settings::default() });
        s.arrival(1, 0);
        s.arrival(2, 0);
        s.place_at(1, [0.0; 3]);
        s.place_at(2, [10.0, 0.0, 0.0]);
        s.tick_n(2);
        let car = s.ids.allocate().unwrap();
        s.command(Command::Drive { player: 1, vehicle: car, model: 9, seat: -1, pose: Some(vehicle([1.0, 0.0, 0.0])) });
        s.tick_n(7);
        s.take();
        (s, car)
    };
    let shot = |car: NetId| Command::VehicleHit { player: 2, vehicle: car, tyres: 0b10, windows: 0 };
    let (mut s, car) = scene(true);
    s.command(shot(car));
    assert_eq!(s.take(), [(1, EntityMessage::VehicleHit { vehicle: car, tyres: 0b10, windows: 0 })]);
    s.command(Command::VehicleHit { player: 1, vehicle: car, tyres: 1, windows: 0 });
    assert!(s.take().is_empty(), "la sienne : il la crève chez lui");
    // Garée : il la voit comme les autres, dès le relevé de ce qui l'entoure.
    s.command(Command::Drive { player: 1, vehicle: NetId::NONE, model: 0, seat: -3, pose: None });
    s.tick_n(HZ as usize);
    s.take();
    s.command(shot(car));
    let wear = macca_sync::VehicleWear { tyres: 0b10, ..Default::default() };
    let told = s.take();
    assert!(told.contains(&(1, EntityMessage::VehicleWear { vehicle: car, wear })) && told.contains(&(2, EntityMessage::VehicleWear { vehicle: car, wear })), "{told:?}");
    s.command(shot(car));
    assert!(s.take().is_empty(), "déjà crevé");
    // Trop loin ; puis un serveur sans dégâts entre joueurs.
    s.place_at(2, [900.0, 0.0, 0.0]);
    s.tick_n(2);
    s.take();
    s.command(Command::VehicleHit { player: 2, vehicle: car, tyres: 0b100, windows: 0 });
    assert!(s.take().is_empty());
    let (mut s, car) = scene(false);
    s.command(shot(car));
    assert!(s.take().is_empty());
}

#[test]
fn a_late_viewer_receives_the_active_layers_and_phone_after_create() {
    use macca_sync::{ClipPair, acts, clip_flags};
    let mut s = Scene::new(Settings::default());
    let ped = s.arrival(1, 0);
    s.place_at(1, [0.0; 3]);
    s.tick();
    let main = Clip { dict: 1, clip: 2, phase: 0.1, speed: 0.5, rate: 1.0, filter: 0, flags: clip_flags::LOOP };
    let layer = Clip { clip: 3, phase: 0.8, flags: clip_flags::LAYER, ..main };
    let clips = ClipPair([main, layer]);
    let time_ms = (s.h().us / 1000) as u32;
    let phone = acts::phone(Some(9));
    s.command(Command::Clips { player: 1, time_ms, clips });
    s.command(Command::Act { player: 1, act: phone });
    s.command(Command::Act { player: 1, act: acts::RELOAD });
    s.tick_n(10);
    for (player, reads) in [(2, READS), (3, 4)] {
        s.arrival(player, 0);
        s.reads.insert(player, reads);
        s.place_at(player, [5.0, 0.0, 0.0]);
    }
    s.tick();
    let messages = s.take();
    for player in [2, 3] {
        let got: Vec<_> = messages.iter().filter(|(p, _)| *p == player).map(|(_, m)| *m).collect();
        let created = got.iter().position(|m| matches!(m, EntityMessage::Create { netid, .. } if *netid == ped)).unwrap();
        assert!(got[created + 1..].contains(&EntityMessage::Act { ped, act: phone }));
        assert!(!got.contains(&EntityMessage::Act { ped, act: acts::RELOAD }));
        if player == 2 {
            assert!(got[created + 1..].contains(&EntityMessage::Clips { ped, time_ms, clips }));
        } else {
            assert!(!got.iter().any(|m| matches!(m, EntityMessage::Clips { .. })));
            assert!(got.iter().any(|m| matches!(m, EntityMessage::Clip { clip, .. } if clip.clip == 2 && (0.18..0.21).contains(&clip.phase))));
        }
    }
    s.tick_n(36);
    s.take();
    s.command(Command::Resume { player: 2 });
    let got = s.take();
    assert!(got.contains(&(2, EntityMessage::Act { ped, act: phone })));
    assert!(got.contains(&(2, EntityMessage::Clips { ped, time_ms, clips: ClipPair::single(main) })), "la couche courte est terminée");
    s.command(Command::Clips { player: 1, time_ms, clips: ClipPair::NONE });
    s.command(Command::Act { player: 1, act: acts::phone(None) });
    s.take();
    s.command(Command::Resume { player: 2 });
    assert!(!s.take().iter().any(|(_, m)| matches!(m, EntityMessage::Act { .. } | EntityMessage::Clips { .. } | EntityMessage::Clip { .. })));
}

#[test]
fn timed_out_gestures_are_not_replayed_or_left_active() {
    use macca_sync::{acts, clip_flags};
    let mut s = Scene::new(Settings::default());
    let ped = s.arrival(1, 0);
    s.arrival(2, 0);
    s.place_at(1, [0.0; 3]);
    s.place_at(2, [1.0; 3]);
    s.tick_n(10);
    let clip = Clip { dict: 7, clip: 11, phase: 0.5, speed: 0.2, rate: 1.0, filter: 0, flags: clip_flags::LOOP };
    s.command(Command::Clip { player: 1, clip });
    s.command(Command::Act { player: 1, act: acts::phone(Some(0)) });
    s.take();
    s.tick_n(10 * HZ as usize);
    let stops = s.take();
    for message in [EntityMessage::Act { ped, act: acts::phone(None) }, EntityMessage::Clip { ped, clip: Clip::NONE }] {
        assert_eq!(stops.iter().filter(|&&m| m == (2, message)).count(), 1);
    }
    s.command(Command::Resume { player: 2 });
    assert_eq!(s.take().len(), 1, "seul l'accueil reste");
}

#[test]
fn instance_change_discards_the_old_body_and_cuts_the_old_audience_immediately() {
    let mut s = Scene::new(Settings::default());
    let ped = s.arrival(1, 0);
    s.arrival(2, 0);
    s.arrival(3, 1);
    for player in [1, 2, 3] {
        s.reads.insert(player, READS);
        s.place_at(player, [player as f32, 0.0, 0.0]);
    }
    s.tick_n(60);
    let mut batch = Vec::new();
    let time_ms = (s.h().us / 1000) as u32;
    let body = Body { time_ms, frame: macca_sync::Frame::World, root: [0; 3], turns: [0; BODY_BONES], grip: None };
    write_bodies(0, [(ped, &body)].into_iter(), BATCH_MAX, &mut batch);
    s.lane.deliver(1, batch.clone());
    s.tick();
    assert!(s.lane.take_sent(2).iter().any(|b| b[0] == VERSION_BODY));
    s.take();
    s.command(Command::Instance { player: 1, instance: 1 });
    s.command(Command::Act { player: 1, act: macca_sync::acts::phone(Some(9)) });
    assert!(!s.take().iter().any(|(p, m)| *p == 2 && matches!(m, EntityMessage::Act { .. })));
    s.lane.deliver(1, batch);
    s.tick_n(60);
    assert!(s.visible(3).contains(&ped));
    assert!(!s.lane.take_sent(3).iter().any(|b| b[0] == VERSION_BODY));
}

#[test]
fn departure_and_resume() {
    let mut s = Scene::new(Settings::default());
    let a = s.arrival(1, 0);
    let b = s.arrival(2, 0);
    s.place_at(1, [0.0, 0.0, 0.0]);
    s.place_at(2, [5.0, 0.0, 0.0]);
    s.tick_n(2);
    assert_eq!(s.visible(1), [b]);
    s.take();
    s.tick_n(HZ as usize);
    s.batches_received(1);
    // La reprise : l'accueil tout de suite ; sa liste, la voie fiable la lui a gardée : aucun nouveau `Create`, seule la
    // dernière pose de ses voisins repart (`macca-net` les a oubliées).
    s.command(Command::Resume { player: 1 });
    let got = s.take();
    assert_eq!(got, [(1, EntityMessage::Welcome { netid: a, epoch: 1 })]);
    s.tick();
    assert_eq!(s.created_removed(1), (vec![], vec![]));
    assert_eq!(s.visible(1), [b]);
    let poses: Vec<NetId> = s.batches_received(1).into_iter().flat_map(|(_, p)| p).map(|p| p.header().netid).collect();
    assert_eq!(poses, [b], "la pose de son voisin, immobile, repart");
    s.departure(2);
    s.tick();
    assert_eq!(s.created_removed(1), (vec![], vec![b]));
    assert!(s.visible(1).is_empty());
    assert_eq!(s.m.entity_count(), 1);
}

// -----------------------------------------------------------------------------------------------------------------
// Le relais.

/// 60, 30 puis 10 Hz ; jamais une pose plus vieille que la dernière envoyée ; rien quand rien ne bouge.
#[test]
fn relay_by_distance() {
    let mut s = Scene::new(Settings::default());
    s.arrival(1, 0);
    s.place_at(1, [0.0, 0.0, 0.0]);
    let positions = [(2, 20.0), (3, 80.0), (4, 130.0)];
    for (j, x) in positions {
        s.arrival(j, 0);
        s.place_at(j, [x, 0.0, 0.0]);
    }
    s.tick_n(2);
    s.batches_received(1);
    let mut got: HashMap<NetId, Vec<u32>> = HashMap::new();
    // Un pas de 5 cm à chaque battement : un personnage immobile ne serait relayé qu'une fois par seconde.
    for k in 0..120 {
        for (j, x) in positions {
            s.place_at(j, [x + ((k + 1) % 2) as f32 * 0.05, 0.0, 0.0]);
        }
        s.tick();
        for (_, poses) in s.batches_received(1) {
            for p in poses {
                got.entry(p.header().netid).or_default().push(p.header().sequence);
            }
        }
    }
    let n = |j: u32| got.get(&s.peds[&j]).map_or(0, Vec::len);
    assert_eq!(n(2), 120, "à 20 m : chaque battement");
    assert!((59..=61).contains(&n(3)), "à 80 m : un sur deux ({})", n(3));
    assert!((19..=21).contains(&n(4)), "à 130 m : un sur six ({})", n(4));
    for (id, sequences) in &got {
        assert!(sequences.windows(2).all(|w| w[0] < w[1]), "{id:?} : jamais une pose plus vieille");
    }
    // Plus rien ne bouge : rien ne part (après la dernière pose en attente des plus lointains).
    s.tick_n(6);
    s.batches_received(1);
    s.tick_n(12);
    assert!(s.batches_received(1).is_empty());
}

/// Les entités servies tour à tour dans le crédit ; un lot ne dépasse jamais 1 200 octets.
#[test]
fn relay_within_budget() {
    let mut s = Scene::new(Settings::default());
    s.credit = 200;
    s.arrival(1, 0);
    s.place_at(1, [0.0, 0.0, 0.0]);
    for j in 2..12 {
        s.arrival(j, 0);
        s.place_at(j, [j as f32, 0.0, 0.0]);
    }
    s.tick_n(2);
    s.batches_received(1);
    let mut per_entity: HashMap<NetId, usize> = HashMap::new();
    for k in 0..60 {
        for j in 2..12 {
            s.place_at(j, [j as f32 + ((k + 1) % 2) as f32 * 0.05, 0.0, 0.0]);
        }
        s.tick();
        let batches = s.batches_received(1);
        let bytes: usize = batches.iter().map(|(t, _)| t).sum();
        assert!(bytes <= 200, "{bytes} octets pour un crédit de 200");
        for (_, poses) in batches {
            for p in poses {
                *per_entity.entry(p.header().netid).or_default() += 1;
            }
        }
    }
    // 4 poses par battement (8 + 4 × 48 = 200 octets), partagées entre les dix.
    let total: usize = per_entity.values().sum();
    assert!((235..=240).contains(&total), "{total}");
    assert_eq!(per_entity.len(), 10);
    assert!(per_entity.values().all(|&n| n >= 20), "chacun son tour : {per_entity:?}");
    // Avec un grand crédit, 30 personnages proches : plusieurs lots, aucun au-delà de 1 200 octets.
    let mut s = Scene::new(Settings::default());
    s.arrival(1, 0);
    s.place_at(1, [0.0, 0.0, 0.0]);
    for j in 2..32 {
        s.arrival(j, 0);
        s.place_at(j, [j as f32, 0.0, 0.0]);
    }
    s.tick_n(2);
    s.batches_received(1);
    for j in 2..32 {
        s.place_at(j, [j as f32, 1.0, 0.0]);
    }
    s.tick();
    let batches = s.batches_received(1);
    assert_eq!(batches.len(), 2);
    assert!(batches.iter().all(|(t, _)| *t <= BATCH_MAX));
    assert_eq!(batches.iter().map(|(_, p)| p.len()).sum::<usize>(), 30);
    // Sans crédit : rien ne part, et rien n'est perdu (la pose part au battement suivant).
    s.credit = 0;
    for j in 2..32 {
        s.place_at(j, [j as f32, 2.0, 0.0]);
    }
    s.tick();
    assert!(s.batches_received(1).is_empty());
    s.credit = 100_000;
    s.tick();
    assert_eq!(s.batches_received(1).iter().map(|(_, p)| p.len()).sum::<usize>(), 30);
}

/// L'impossible écarté sans sanction, la dernière pose gardée ; la zone grise notée et acceptée par défaut.
#[test]
fn impossible_poses_are_set_aside() {
    let mut s = Scene::new(Settings::default());
    let a = s.arrival(1, 0);
    s.place_at(1, [10.0, 0.0, 0.0]);
    s.tick();
    for far in [[60_000.0, 0.0, 0.0], [0.0, -60_000.0, 0.0], [10.0, 0.0, -2_500.0], [10.0, 0.0, 25_000.0]] {
        s.place_at(1, far);
        s.tick();
        assert_eq!(s.m.record(a).unwrap().pose.unwrap().position(), [10.0, 0.0, 0.0], "{far:?}");
    }
    assert_eq!(s.m.counters.refused(PoseError::OutOfWorld), 4);
    // Une vitesse déclarée qu'aucun véhicule n'atteint : écartée ; un sprint : accepté.
    let ped = s.peds[&1];
    let h = s.h();
    let mut p = ped_pose(ped, 1, 500, s.tick, [10.0, 0.0, 0.0]);
    if let Pose::Ped(x) = &mut p {
        x.velocity = [32_000, 0, 0];
    }
    assert_eq!(s.m.accept(1, p, h), Err(PoseError::ImpossibleSpeed));
    if let Pose::Ped(x) = &mut p {
        x.velocity = [700, 0, 0];
        x.header.sequence = 501;
    }
    assert_eq!(s.m.accept(1, p, h), Ok(()));
    s.sequences.insert(ped, 501);
    // Le bout du monde permis : 40 km du centre, 1 500 m de haut.
    s.place_at(1, [40_000.0, -40_000.0, 1_500.0]);
    s.tick();
    assert_eq!(s.m.record(a).unwrap().pose.unwrap().position(), [40_000.0, -40_000.0, 1_500.0]);
    assert_eq!(s.m.counters.teleport_alerts, 1, "un saut de 56 km : noté, accepté (une téléportation de script)");
}

/// `sync_speedCheck correct` : la zone grise écartée aussi, la dernière pose gardée.
#[test]
fn the_server_may_correct_the_grey_zone() {
    let mut s = Scene::new(Settings { speed_check: crate::SpeedCheck::Correct, ..Settings::default() });
    let a = s.arrival(1, 0);
    s.place_at(1, [0.0, 0.0, 0.0]);
    s.tick();
    s.place_at(1, [20.0, 0.0, 0.0]);
    s.tick();
    s.place_at(1, [500.0, 0.0, 0.0]);
    s.tick();
    assert_eq!(s.m.record(a).unwrap().pose.unwrap().position(), [0.0, 0.0, 0.0]);
    assert_eq!(s.m.counters.refused(PoseError::TooFast), 2, "trop rapide, puis un saut");
    // Une marche normale passe toujours.
    s.place_at(1, [0.05, 0.0, 0.0]);
    s.tick();
    assert_eq!(s.m.record(a).unwrap().pose.unwrap().position(), [0.05, 0.0, 0.0]);
}

/// La pose compacte (23 octets) pour qui l'annonce, la pose complète (48) pour un programme d'avant.
#[test]
fn compact_poses_for_players_who_read_them() {
    let mut s = Scene::new(Settings::default());
    s.reads.insert(1, READS);
    for j in 1..=3 {
        s.arrival(j, 0);
        s.place_at(j, [j as f32, 0.0, 0.0]);
    }
    s.tick_n(2);
    s.any_batches_received(1);
    s.any_batches_received(2);
    s.place_at(3, [3.25, 1.5, 0.0]);
    s.tick();
    let new = s.any_batches_received(1);
    let old = s.any_batches_received(2);
    assert_eq!(new, vec![(2, BATCH_HEADER_SIZE + COMPACT_PED_SIZE, vec![[3.25, 1.5, 0.0]])]);
    assert_eq!(old, vec![(1, BATCH_HEADER_SIZE + PED_SIZE, vec![[3.25, 1.5, 0.0]])]);
    // Le joueur 1 cesse de l'annoncer (un programme d'avant sur la même place) : la pose complète.
    s.reads.insert(1, 0);
    s.place_at(1, [1.0, 0.5, 0.0]);
    s.place_at(3, [3.5, 1.5, 0.0]);
    s.tick();
    assert_eq!(s.any_batches_received(1), vec![(1, BATCH_HEADER_SIZE + PED_SIZE, vec![[3.5, 1.5, 0.0]])]);
}

#[test]
fn a_fresh_capture_confirms_a_stop_once_then_resumes_the_idle_rate() {
    for gait in [Gait::Still, Gait::Dead] {
        let mut s = Scene::new(Settings::default());
        s.arrival(1, 0);
        let actor = s.arrival(2, 0);
        s.place_at(1, [0.0; 3]);
        s.place_at(2, [1.0; 3]);
        s.tick_n(3);
        s.batches_received(1);
        let mut ticks = Vec::new();
        for n in 0..=70 {
            let mut p = ped_pose(actor, 1, n + 2, s.tick, [1.0; 3]);
            if let Pose::Ped(v) = &mut p { v.gait = gait; }
            s.lane.deliver(2, write_batch(0, &[p]).unwrap());
            s.tick();
            for (_, poses) in s.batches_received(1) {
                assert_eq!(poses, [p], "seule la nouvelle pose peut partir");
                ticks.push(n);
            }
        }
        assert_eq!(ticks, [0, 6, 66], "{gait:?}");
    }
}

#[test]
fn a_stop_does_not_replay_itself_during_a_cut_or_after_a_restart() {
    let mut s = Scene::new(Settings::default());
    s.arrival(1, 0);
    let actor = s.arrival(2, 0);
    s.place_at(1, [0.0; 3]);
    s.place_at(2, [1.0; 3]);
    s.tick_n(3);
    s.batches_received(1);
    for (n, gait) in [Gait::Still, Gait::Run].into_iter().enumerate() {
        let mut p = ped_pose(actor, 1, n as u32 + 2, s.tick, [1.0; 3]);
        if let Pose::Ped(v) = &mut p { v.gait = gait; }
        s.lane.deliver(2, write_batch(0, &[p]).unwrap());
        s.tick_n(15);
        let sent = s.batches_received(1);
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].1, [p]);
    }
}

/// Un joueur immobile n'est relayé qu'une fois par seconde ; dès qu'il bouge, à chaque battement.
#[test]
fn a_still_player_is_relayed_once_a_second() {
    let mut s = Scene::new(Settings::default());
    s.arrival(1, 0);
    s.place_at(1, [0.0, 0.0, 0.0]);
    s.arrival(2, 0);
    s.place_at(2, [5.0, 0.0, 0.0]);
    s.tick_n(2);
    s.batches_received(1);
    let mut received = 0;
    // 150 battements à 60 par seconde (2,5 s), la même pose à chaque fois.
    for _ in 0..150 {
        s.place_at(2, [5.0, 0.0, 0.0]);
        s.tick();
        received += s.batches_received(1).iter().map(|(_, p)| p.len()).sum::<usize>();
    }
    assert_eq!(received, 2, "une par seconde");
    assert!(s.m.counters.poses_accepted >= 150, "toutes acceptées (contrôles et scripts les voient)");
    // Il bouge d'un centimètre : relayé aussitôt, puis à chaque battement tant qu'il bouge.
    let mut received = 0;
    for k in 0..30 {
        s.place_at(2, [5.0 + 0.01 * (k + 1) as f32, 0.0, 0.0]);
        s.tick();
        received += s.batches_received(1).iter().map(|(_, p)| p.len()).sum::<usize>();
    }
    assert_eq!(received, 30);
}

/// La position et le cap en degrés de la dernière pose acceptée.
#[test]
fn snapshot_publication() {
    let mut s = Scene::new(Settings::default());
    let a = s.arrival(1, 0);
    let mut p = ped_pose(a, 1, 1, s.tick, [1.0, 2.0, 3.0]);
    if let Pose::Ped(x) = &mut p {
        x.heading = heading_from_radians(std::f32::consts::FRAC_PI_2);
    }
    let h = s.h();
    s.m.accept(1, p, h).unwrap();
    let v = NetId { index: 40, generation: 1 };
    let mut pv = vehicle([5.0, 6.0, 7.0]);
    if let Pose::Vehicle(x) = &mut pv {
        x.rotation = [0, 0, angle_from_radians(-std::f32::consts::FRAC_PI_2)];
    }
    s.command(Command::Create { netid: v, kind: KIND_VEHICLE, model: 3, owner: 0, instance: 0, pose: Some(pv) });
    let snapshot = s.m.publish(s.h());
    let ra = snapshot.entity(a).unwrap();
    assert_eq!((ra.position, ra.owner), ([1.0, 2.0, 3.0], 1));
    assert!((ra.heading_degrees - 90.0).abs() < 0.01, "{}", ra.heading_degrees);
    let rv = snapshot.entity(v).unwrap();
    assert!((rv.heading_degrees - 270.0).abs() < 0.01, "{}", rv.heading_degrees);
    assert!(snapshot.entity(NetId { index: 40, generation: 2 }).is_none(), "une autre génération");
    assert_eq!(snapshot.players, 1);
}

// -----------------------------------------------------------------------------------------------------------------
// Le fil et la poignée.

/// Les fonctions des scripts répondent, rien ne part.
#[test]
fn asleep_handle() {
    let p = Handle::asleep();
    assert!(!p.awake());
    assert_eq!(p.arrival(1, 0), None, "aucun accueil");
    let ped = p.ped(1).unwrap();
    assert!(p.exists(ped));
    let e = p.state(ped).unwrap();
    assert_eq!((e.kind, e.owner, e.pose), (KIND_PED, 1, None));
    assert!(p.messages().is_empty());
    p.departure(1);
    assert!(!p.exists(ped) && p.state(ped).is_none() && p.ped(1).is_none());
}

/// Une horloge d'essai à la main, à 60 Hz.
fn clock() -> (Arc<AtomicU64>, ClockSource) {
    let us = Arc::new(AtomicU64::new(1_000_000));
    let u = us.clone();
    let source: ClockSource = Arc::new(move || {
        let us = u.load(Ordering::Acquire);
        let tick = us * u64::from(HZ) / 1_000_000;
        TickTime { tick, start_us: (tick * 1_000_000).div_ceil(u64::from(HZ)), us }
    });
    (us, source)
}

/// Avance l'horloge d'un battement par tour jusqu'à la condition, une seconde au plus.
fn wait_for(us: &AtomicU64, mut condition: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(10);
    while Instant::now() < end {
        if condition() {
            return true;
        }
        us.fetch_add(16_667, Ordering::AcqRel);
        std::thread::sleep(Duration::from_millis(2));
    }
    false
}

/// Commandes, poses, zones, messages et état publié ; le fil s'arrête avec la poignée.
#[test]
fn worker_and_handle() {
    let lane = Arc::new(MemoryLane::default());
    let (us, time) = clock();
    let p = Handle::launch(Settings::default(), lane.clone() as Arc<dyn FastLane>, time.clone()).unwrap();
    assert!(p.awake());
    let EntityMessage::Welcome { netid: a, epoch: 1 } = p.arrival(1, 0).unwrap() else { panic!("un accueil") };
    let Some(EntityMessage::Welcome { netid: b, .. }) = p.arrival(2, 0) else { panic!("un accueil") };
    assert_eq!(p.arrival(1, 0), None, "une seule fois");
    assert_eq!(p.ped(1), Some(a));
    for j in [1, 2] {
        lane.connect(j, 10_000);
    }
    // Les poses arrivent : le fil les accepte, puis chacun voit l'autre.
    let put = |j: u32, id: NetId, seq: u32, x: f32| {
        let tick = time().tick;
        lane.deliver(j, write_batch(0, &[ped_pose(id, 1, seq, tick, [x, 0.0, 0.0])]).unwrap());
    };
    put(1, a, 1, 0.0);
    put(2, b, 1, 10.0);
    let mut received = Vec::new();
    assert!(wait_for(&us, || {
        received.extend(p.messages());
        received.iter().filter(|(_, m)| matches!(m, EntityMessage::Create { .. })).count() == 2
    }));
    assert!(received.iter().any(|(j, m)| *j == 1 && matches!(m, EntityMessage::Create { netid, .. } if *netid == b)));
    assert!(wait_for(&us, || p.state(b).and_then(|e| e.pose).is_some_and(|(pos, _)| pos == [10.0, 0.0, 0.0])));
    // La pose suivante du joueur 2 est relayée au joueur 1.
    put(2, b, 2, 11.0);
    assert!(wait_for(&us, || {
        lane.take_sent(1).iter().any(|l| {
            read_any_batch(l).unwrap().1.iter().any(|e| matches!(e, Entry::CompactPed(c) if c.position == [11.0, 0.0, 0.0]))
        })
    }));
    // Le relais part avant que l'état du battement soit publié : sur un PC chargé, on le lisait trop tôt. Deux battements au moins : la
    // première pose, puis le relais de la seconde.
    assert!(wait_for(&us, || p.snapshot().counters.poses_accepted >= 3 && p.snapshot().ticks >= 2));
    // Le départ : retiré chez l'autre.
    p.departure(2);
    assert!(!p.exists(b));
    assert!(wait_for(&us, || p.messages().contains(&(1, EntityMessage::Remove { netid: b }))));
    drop(p);
}

/// Le fil des scripts peut demander le retrait avant que le monde ait publié le changement de conducteur.
#[test]
fn a_borrowed_vehicle_survives_its_creator_until_the_last_exit() {
    let lane = Arc::new(MemoryLane::default());
    let (us, time) = clock();
    let p = Handle::launch(Settings::default(), lane.clone(), time.clone()).unwrap();
    for player in [1, 2] {
        lane.connect(player, 10_000);
        p.arrival(player, 0).unwrap();
        p.pose(player, ped_pose(p.ped(player).unwrap(), 1, 1, time().tick, [0.0; 3]));
    }
    p.drive(1, NetId::NONE, 9, -1, vehicle([1.0, 0.0, 0.0]));
    let mut car = NetId::NONE;
    assert!(wait_for(&us, || {
        for message in p.messages() {
            if let (1, EntityMessage::Driving { vehicle, epoch: 1 }) = message {
                car = vehicle;
            }
        }
        !car.is_none()
    }));
    p.drive(1, NetId::NONE, 0, -3, vehicle([0.0; 3]));
    p.drive(2, car, 0, -1, vehicle([0.0; 3]));
    p.departure(1);
    assert!(wait_for(&us, || p.snapshot().players == 1));
    assert!(p.exists(car), "le conducteur est encore à bord");
    assert_eq!(p.state(car).unwrap().owner, 2);
    assert!(p.messages().contains(&(2, EntityMessage::Driving { vehicle: car, epoch: 3 })));
    // Une pose du conducteur doit encore être acceptée sous le même mandat.
    let header = Header { netid: car, epoch: 3, sequence: 1, tick: time().tick as u32, offset_us: 0 };
    let at = [1.5, 0.0, 0.0];
    lane.deliver(2, write_batch(0, &[Pose::Vehicle(VehiclePose { header, position: at, ..Default::default() })]).unwrap());
    assert!(wait_for(&us, || p.state(car).and_then(|s| s.pose).is_some_and(|(pos, _)| pos == at)));
    p.drive(2, NetId::NONE, 0, -3, vehicle([0.0; 3]));
    assert!(wait_for(&us, || !p.exists(car) && p.snapshot().entity(car).is_none()));
    assert!(p.state(car).is_none());
}

/// Un véhicule d'un script du serveur : à personne, vu de qui approche, à qui le conduit, gardé quand il part, retiré sur demande.
#[test]
fn a_server_vehicle_belongs_to_no_one_until_driven() {
    let lane = Arc::new(MemoryLane::default());
    let (us, time) = clock();
    let p = Handle::launch(Settings::default(), lane.clone(), time.clone()).unwrap();
    let car = p.create_vehicle(9, 0, [5.0, 0.0, 0.0], 90.0).unwrap();
    let s = p.state(car).unwrap();
    assert_eq!((s.kind, s.model, s.owner, s.pose), (KIND_VEHICLE, 9, 0, Some(([5.0, 0.0, 0.0], 90.0))), "lisible tout de suite");
    for player in [1, 2] {
        lane.connect(player, 10_000);
        p.arrival(player, 0).unwrap();
        p.pose(player, ped_pose(p.ped(player).unwrap(), 1, 1, time().tick, [0.0; 3]));
    }
    let mut seen = Vec::new();
    assert!(wait_for(&us, || {
        seen.extend(p.messages().into_iter().filter_map(|(player, m)| match m {
            EntityMessage::Create { netid, owner: 0, kind: KIND_VEHICLE, .. } if netid == car => Some(player),
            _ => None,
        }));
        seen.contains(&1) && seen.contains(&2)
    }));
    p.drive(1, car, 0, -1, vehicle([0.0; 3]));
    assert!(wait_for(&us, || p.state(car).unwrap().owner == 1));
    p.departure(1);
    assert!(wait_for(&us, || p.snapshot().players == 1 && p.state(car).is_some_and(|s| s.owner == 0)), "il reste là où il est");
    // Celui qui la conduit peut la supprimer de son jeu, pour tous ; un autre, non.
    p.despawn(2, car);
    let mut rounds = 0;
    assert!(wait_for(&us, || { rounds += 1; rounds > 20 }) && p.exists(car));
    assert!(p.delete(car) && !p.delete(NetId { index: 400, generation: 1 }));
    assert!(wait_for(&us, || !p.exists(car) && p.messages().contains(&(2, EntityMessage::Remove { netid: car }))));
    let second = p.create_vehicle(9, 0, [5.0, 0.0, 0.0], 0.0).unwrap();
    p.drive(2, second, 0, -1, vehicle([0.0; 3]));
    assert!(wait_for(&us, || p.state(second).unwrap().owner == 2));
    p.despawn(2, second);
    p.drive(2, NetId::NONE, 0, -3, vehicle([0.0; 3]));
    assert!(wait_for(&us, || !p.exists(second)));
}

#[test]
fn a_passenger_keeps_a_despawned_population_vehicle_until_exit() {
    let (us, time) = clock();
    let lane = Arc::new(MemoryLane::default());
    let p = Handle::launch(Settings::default(), lane.clone(), time.clone()).unwrap();
    for player in [1, 2] {
        lane.connect(player, 10_000);
        p.arrival(player, 0).unwrap();
        // Placés par leur première pose : le joueur 1 fournit la population de la zone.
        lane.deliver(player, write_batch(0, &[ped_pose(p.ped(player).unwrap(), 1, 1, time().tick, [0.0; 3])]).unwrap());
    }
    assert!(wait_for(&us, || p.snapshot().counters.poses_accepted >= 2));
    let spawn = |token| {
        let mut car = None;
        p.spawn(1, token, KIND_VEHICLE, 9, vehicle([1.0, 0.0, 0.0]));
        assert!(wait_for(&us, || {
            car = p.messages().into_iter().find_map(|(_, m)| match m {
                EntityMessage::Spawned { token: t, netid, .. } if t == token => Some(netid),
                _ => None,
            });
            car.is_some()
        }));
        car.unwrap()
    };
    let car = spawn(10);
    p.drive(2, car, 0, 0, vehicle([0.0; 3]));
    p.despawn(1, car);
    let other = spawn(11);
    assert_ne!(other.index, car.index);
    assert!(p.exists(car));
    assert!(wait_for(&us, || p.state(car).is_some_and(|s| s.owner == 0)));
    p.departure(2);
    assert!(wait_for(&us, || !p.exists(car)));
    let replacement = [spawn(12), spawn(13)].into_iter().find(|id| id.index == car.index).unwrap();
    assert_ne!(replacement.generation, car.generation);
    p.despawn(1, car);
    p.departure(1);
    assert!(wait_for(&us, || !p.exists(replacement) && !p.exists(other)));
}

/// Un objet des scripts : créé chez qui approche, redit à son déplacement à ceux qui le voient, ôté quand on s'éloigne, qu'on change d'instance ou qu'il part.
#[test]
fn an_object_is_seen_by_who_comes_near() {
    use macca_sync::{KIND_OBJECT, Pose};
    let mut s = Scene::new(Settings::default());
    s.arrival(1, 0);
    s.arrival(2, 0);
    s.place_at(1, [0.0; 3]);
    s.place_at(2, [1000.0, 0.0, 0.0]);
    s.tick_n(2);
    s.take();
    let id = s.ids.allocate().unwrap();
    let object = Object { model: 7, instance: 0, owner: 0, position: [10.0, 0.0, 1.0], rotation: [0.0; 3], alpha: 255, on: None };
    s.command(Command::PlaceObject { netid: id, object });
    s.tick_n(HZ as usize);
    let created = |all: &[(u32, EntityMessage)]| -> Vec<(u32, [f32; 3])> {
        all.iter().filter_map(|(p, m)| match m {
            EntityMessage::Create { netid, kind: KIND_OBJECT, model: 7, owner: 0, pose: Pose::Vehicle(v), .. } if *netid == id => Some((*p, v.position)),
            _ => None,
        }).collect()
    };
    let removed = |all: &[(u32, EntityMessage)]| -> Vec<u32> { all.iter().filter(|(_, m)| *m == EntityMessage::Remove { netid: id }).map(|(p, _)| *p).collect() };
    assert_eq!(created(&s.take()), [(1, [10.0, 0.0, 1.0])], "au joueur proche seul, une fois");
    // Déplacé : tout de suite, à celui qui le voit ; le même : rien.
    let moved = Object { position: [12.0, 0.0, 1.0], ..object };
    s.command(Command::PlaceObject { netid: id, object: moved });
    assert_eq!(created(&s.take()), [(1, [12.0, 0.0, 1.0])]);
    s.command(Command::PlaceObject { netid: id, object: Object { alpha: 0, ..moved } });
    assert_eq!(s.take(), [(1, EntityMessage::Opacity { entity: id, alpha: 0 })], "caché : pas recréé");
    // Le second approche : il l'a, caché ; le premier change d'instance : il ne l'a plus.
    s.place_at(2, [20.0, 0.0, 0.0]);
    s.command(Command::Instance { player: 1, instance: 5 });
    s.tick_n(HZ as usize);
    let all = s.take();
    assert_eq!((created(&all), removed(&all)), (vec![(2, [12.0, 0.0, 1.0])], vec![1]));
    assert!(all.contains(&(2, EntityMessage::Opacity { entity: id, alpha: 0 })));
    s.place_at(2, [1000.0, 0.0, 0.0]);
    s.tick_n(HZ as usize);
    assert_eq!(removed(&s.take()), [2]);
    s.place_at(2, [20.0, 0.0, 0.0]);
    s.tick_n(HZ as usize);
    s.take();
    s.command(Command::RemoveObject { netid: id });
    assert_eq!(removed(&s.take()), [2]);
    s.tick_n(HZ as usize);
    assert!(created(&s.take()).is_empty());
}
