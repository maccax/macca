//! Charge déterministe sans jeu, sur la même voie et les mêmes phases que macca-bench sync.
//! Le temps des robots et de la vérification des résultats est exclu.

use super::*;

const PLAYERS: u32 = 256;
const TEAM: u32 = 8;
const NPCS: u32 = 8;
const CARS: u32 = 8;
const PER_PLAYER: u32 = 1 + NPCS + CARS;
const WARM: u32 = 32;
const STEPS: u32 = 256;
const CREDIT: usize = 2048;

#[test]
fn moving_one_owner_visits_only_its_live_generations_in_index_order() {
    let mut s = Scene::new(Settings::default());
    let a = s.arrival(1, 0);
    let b = s.arrival(2, 0);
    let car = s.ids.allocate().unwrap();
    let old = s.ids.allocate().unwrap();
    let other = s.ids.allocate().unwrap();
    let spawn = |player, netid: NetId| Command::Create { netid, kind: KIND_VEHICLE, model: 5, owner: player, instance: 0, pose: Some(vehicle([1.0; 3])) };
    s.command(spawn(1, old));
    s.command(spawn(2, other));
    s.command(spawn(1, car));
    s.command(Command::Destroy { netid: old });
    assert!(s.ids.free(old));
    let fresh = s.ids.allocate().unwrap();
    assert_eq!(fresh.index, old.index);
    s.command(spawn(2, fresh));
    s.command(Command::Destroy { netid: old });
    s.command(Command::Drive { player: 2, vehicle: car, seat: -1, model: 0, pose: None });
    s.take();
    let move_to = |s: &mut Scene, player, instance| {
        s.command(Command::Instance { player, instance });
        s.take().into_iter().filter_map(|(_, m)| match m {
            EntityMessage::Ownership { netid, .. } => Some(netid),
            _ => None,
        }).collect::<Vec<_>>()
    };
    assert_eq!(move_to(&mut s, 1, 7), [a]);
    assert_eq!(move_to(&mut s, 2, 8), [b, car, fresh, other]);
    assert_eq!(s.m.record(car).unwrap().instance, 8);
    s.command(Command::Drive { player: 2, vehicle: NetId::NONE, seat: -3, model: 0, pose: None });
    assert_eq!(move_to(&mut s, 2, 9), [b, fresh, other]);
    assert_eq!(s.m.record(car).unwrap().instance, 8);
    s.departure(2);
    assert_eq!(s.m.record(fresh).unwrap().owner, 0);
    assert_eq!(s.m.record(other).unwrap().owner, 0);
}

#[test]
fn limited_body_batch_matches_the_full_priority_sort() {
    let mut s = Scene::new(Settings { body_bytes_per_second: 200_000, ..Settings::default() });
    let mut actors = Vec::new();
    for player in 1..=12 {
        let ped = s.arrival(player, 0);
        s.reads.insert(player, READS);
        s.place_at(player, [0.0; 3]);
        if player != 1 {
            let npc = s.ids.allocate().unwrap();
            s.command(Command::Create { netid: npc, kind: KIND_PED, model: 3, owner: player, instance: 0, pose: Some(ped_pose(npc, 1, 0, s.tick, [1.0; 3])) });
            actors.push((player, ped, npc));
        }
    }
    s.tick_n(7);
    s.lane.take_sent(1);
    let visible = s.m.visible(1);
    assert_eq!(visible.len(), actors.len() * 2);
    let mut last = HashMap::new();
    let mut sent = HashMap::new();
    let limit = (BATCH_MAX - BATCH_HEADER_SIZE) / BODY_SIZE;
    for n in (0..=limit).chain([2, 1, limit, limit, limit, limit]) {
        s.credit = 2 * (BATCH_HEADER_SIZE + n * BODY_SIZE);
        let time_ms = (s.h().us / 1000) as u32;
        let body = Body { time_ms, frame: macca_sync::Frame::World, root: [0; 3], turns: [0; BODY_BONES], grip: None };
        for &(player, ped, npc) in &actors {
            let mut batch = Vec::new();
            write_bodies(0, [(npc, &body), (ped, &body)].into_iter(), BATCH_MAX, &mut batch);
            s.lane.deliver(player, batch);
            last.insert(ped, time_ms);
            last.insert(npc, time_ms);
        }
        s.tick();
        let mut sorted = visible.clone();
        sorted.sort_by_key(|id| (!s.peds.values().any(|p| p == id), sent.get(id).copied().unwrap_or(0)));
        let got: Vec<_> = s.lane.take_sent(1).iter().filter(|b| b[0] == VERSION_BODY)
            .flat_map(|b| read_bodies(b).unwrap().1).map(|(id, pose)| (id, pose.time_ms)).collect();
        let expected: Vec<_> = sorted.iter().take(n).map(|&id| (id, last[&id])).collect();
        assert_eq!(got, expected);
        for (id, _) in got {
            sent.insert(id, s.tick);
        }
    }
    s.tick_n(5);
    let rest: Vec<_> = s.lane.take_sent(1).iter().filter(|b| b[0] == VERSION_BODY)
        .flat_map(|b| read_bodies(b).unwrap().1).map(|(id, _)| id).collect();
    assert_eq!(rest.len(), visible.len() - limit);
    assert_eq!(rest.iter().collect::<std::collections::HashSet<_>>().len(), rest.len());
}

#[derive(Default)]
struct Times {
    total: Vec<u64>,
    phases: [u64; 5],
    reliable: usize,
    bytes: u64,
    poses: u64,
    bodies: u64,
}

impl Times {
    fn append(&mut self, other: Self) {
        self.total.extend(other.total);
        for (sum, time) in self.phases.iter_mut().zip(other.phases) {
            *sum += time;
        }
        self.reliable += other.reliable;
        self.bytes += other.bytes;
        self.poses += other.poses;
        self.bodies += other.bodies;
    }

    fn report(&mut self, label: &str) {
        if self.total.is_empty() {
            return;
        }
        self.total.sort_unstable();
        let n = self.total.len();
        let percentile = |p| self.total[(n * p as usize).div_ceil(100) - 1] / 1000;
        let [commands, receive, zones, relay, publish] = self.phases.map(|ns| ns / n as u64 / 1000);
        println!("{label} n={n} us p50={} p95={} max={} commandes={commands} reception={receive} zones={zones} relais={relay} publication={publish} fiables={} octets_rapides={} poses={} corps={}",
            percentile(50), percentile(95), percentile(100), self.reliable, self.bytes, self.poses, self.bodies);
    }
}

fn position(player: u32, actor: u32, step: u32) -> [f32; 3] {
    let phase = (step + player * 3 + actor) % 240;
    let x = phase.abs_diff(120) as f32 * 0.04;
    [((player - 1) % TEAM) as f32 * 2.1 + x, actor as f32 * 1.2, 0.0]
}

fn run(dense: bool, moving: u32, drivers: bool, reads: u8) -> Times {
    let mut s = Scene::new(Settings::default());
    let mut owners = Vec::new();
    let bucket = |player: u32| if dense { 0 } else { (player - 1) / TEAM };
    for player in 1..=PLAYERS {
        let mut actors = vec![s.arrival(player, bucket(player))];
        s.reads.insert(player, reads);
        s.place_at(player, position(player, 0, 0));
        for actor in 1..PER_PLAYER {
            let netid = s.ids.allocate().unwrap();
            let at = position(player, actor, 0);
            let pose = if actor <= NPCS { ped_pose(netid, 1, 0, s.tick, at) } else { vehicle(at) };
            // Des entités à chacun, sans les règles de la population (un fournisseur par zone).
            s.command(Command::Create { netid, kind: pose.kind(), model: 7, owner: player, instance: bucket(player), pose: Some(pose) });
            actors.push(netid);
        }
        s.command(Command::NpcSeat { ped: actors[1], vehicle: actors[1 + NPCS as usize], seat: -1 });
        if drivers {
            s.command(Command::Drive { player, vehicle: actors[2 + NPCS as usize], seat: -1, model: 0, pose: None });
        }
        owners.push(actors);
    }
    s.tick();
    s.messages.clear();
    let mut normal = Times::default();
    let mut switching = Times::default();
    let mut poses = Vec::new();
    let mut samples = 0;
    let mut characters = 0;
    for step in 1..=WARM + STEPS {
        s.tick += 1;
        let h = s.h();
        let moved = if step % 8 == 0 { moving } else { 0 };
        let offset = (step / 8 % 2) * (PLAYERS / TEAM);
        for player in 1..=PLAYERS {
            s.lane.set_credit(player, CREDIT);
            s.lane.take_sent(player);
            if player <= moved {
                continue;
            }
            let actors = &owners[player as usize - 1];
            poses.clear();
            for actor in 0..PER_PLAYER {
                let hz = if actor == 0 { 30 } else if actor <= NPCS { 20 } else { 10 };
                if !(step + player + actor).is_multiple_of(HZ / hz) {
                    continue;
                }
                let netid = actors[actor as usize];
                let epoch = s.m.record(netid).unwrap().epoch;
                let at = position(player, actor, step);
                let sequence = step + 1;
                if actor <= NPCS {
                    poses.push(ped_pose(netid, epoch, sequence, h.tick, at));
                } else {
                    let header = Header { netid, epoch, sequence, tick: h.tick as u32, offset_us: 0 };
                    poses.push(Pose::Vehicle(VehiclePose { header, position: at, ..Default::default() }));
                }
            }
            let mut batch = write_batch(0, &poses).unwrap();
            batch[2] = reads;
            s.lane.deliver(player, batch);
            if (step + player).is_multiple_of(3) {
                let body = Body { time_ms: (h.us / 1000) as u32, frame: macca_sync::Frame::Ped, root: [0; 3], turns: [step; BODY_BONES], grip: None };
                let mut batch = Vec::new();
                write_bodies(0, [(actors[0], &body)].into_iter(), BATCH_MAX, &mut batch);
                batch[2] = reads;
                s.lane.deliver(player, batch);
            }
        }

        let before = s.m.counters.bytes_sent;
        let sent = (s.m.counters.poses_sent, s.m.counters.bodies_sent);
        let a = Instant::now();
        for player in 1..=moved {
            s.command(Command::Instance { player, instance: bucket(player) + offset });
        }
        let b = Instant::now();
        while let Some((player, batch)) = s.lane.receive() {
            s.m.receive(player, &batch, h);
        }
        let c = Instant::now();
        s.m.tick_zones(h, &mut s.messages);
        let d = Instant::now();
        s.m.tick_relay(h, &s.lane, &mut s.messages);
        let e = Instant::now();
        let snapshot = std::hint::black_box(s.m.publish(h));
        let f = Instant::now();
        if step > WARM {
            let sample = if moved > 0 { &mut switching } else { &mut normal };
            sample.total.push((f - a).as_nanos() as u64);
            for (ns, dt) in sample.phases.iter_mut().zip([b - a, c - b, d - c, e - d, f - e]) {
                *ns += dt.as_nanos() as u64;
            }
            sample.reliable += s.messages.len();
            sample.bytes += s.m.counters.bytes_sent - before;
            sample.poses += s.m.counters.poses_sent - sent.0;
            sample.bodies += s.m.counters.bodies_sent - sent.1;
        }
        if moved > 0 {
            let count = s.messages.iter().filter(|(_, m)| matches!(m, EntityMessage::Ownership { .. })).count();
            assert_eq!(count, (moved * PER_PLAYER) as usize);
            for (to, m) in &s.messages {
                if let EntityMessage::Create { netid, instance, .. } = m {
                    assert_eq!(*instance, snapshot.entity(s.peds[to]).unwrap().instance);
                    assert_eq!(*instance, snapshot.entity(*netid).unwrap().instance);
                }
            }
        }
        if step > WARM {
            for player in 1..=PLAYERS {
                let ped = owners[player as usize - 1][0];
                let record = s.m.record(ped).unwrap();
                let character = snapshot.player_sample(player, ped);
                assert_eq!(character.map(|p| p.sequence), record.sequence);
                if player <= moved {
                    assert!(character.is_none());
                }
                if let Some(p) = character {
                    assert!(p.alive);
                    assert_eq!((p.epoch, p.instance, p.time_us), (record.epoch, record.instance, record.time_us));
                    assert_eq!(p.position, snapshot.entity(ped).unwrap().position);
                    characters += 1;
                }
                if !drivers {
                    continue;
                }
                let reading = snapshot.driver_sample(player, ped);
                if player <= moved {
                    assert!(reading.is_none());
                }
                if let Some(sample) = reading {
                    assert_eq!(sample.vehicle, owners[player as usize - 1][2 + NPCS as usize]);
                    assert_eq!(sample.instance, snapshot.entity(s.peds[&player]).unwrap().instance);
                    samples += 1;
                }
            }
        }
        s.messages.clear();
    }
    assert_eq!(s.m.counters.total_refused(), 0);
    assert_eq!(s.m.counters.sends_refused, 0);
    assert!(s.m.counters.bodies_sent > 0);
    assert_eq!(s.m.entity_count(), (PLAYERS * PER_PLAYER) as usize);
    assert!(!drivers || samples > (STEPS * PLAYERS) / 2);
    assert!(characters > (STEPS * PLAYERS) / 2);
    println!("dense={dense} joueurs={PLAYERS} passants={} voitures={} transferts={moving} conducteurs={drivers} releves={samples} personnages={characters}", PLAYERS * NPCS, PLAYERS * CARS);
    normal.report("ordinaire");
    switching.report("transfert");
    // Une pose envoyée dès le battement de transfert n'attend plus le
    // suivant. Comparer la même durée complète, transferts compris.
    normal.append(switching);
    normal
}

#[test]
#[ignore = "mesure de charge en release, sans autre banc en cours"]
fn population_and_mission_load() {
    run(false, TEAM, false, READS);
    run(false, PLAYERS, false, READS);
    run(true, 0, false, READS);
    run(false, TEAM, true, READS);
}

#[test]
#[ignore = "mesure comparative en release, sans autre banc en cours"]
fn compare_compact_vehicle_load() {
    let modern = macca_sync::READS_SCENE;
    for dense in [false, true] {
        let mut totals = [Times::default(), Times::default()];
        // Une paire dans chaque sens pour ne pas confondre l'ordre et le format.
        for n in 0..8 {
            for which in [n % 2, 1 - n % 2] {
                let reads = if which == 0 { modern - 1 } else { modern };
                totals[which].append(run(dense, if dense { 0 } else { TEAM }, !dense, reads));
            }
        }
        for (reads, t) in [modern - 1, modern].into_iter().zip(&mut totals) {
            t.report(&format!("Comparaison dense={dense} niveau={reads}"));
        }
        let [old, new] = totals;
        assert_eq!(old.reliable, new.reliable);
        assert!(new.bytes < old.bytes);
        assert!(new.poses >= old.poses);
        assert!(new.bodies >= old.bodies);
    }
}
