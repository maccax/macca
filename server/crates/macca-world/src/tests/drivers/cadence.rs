//! Intervalles de livraison par témoin, avec le crédit non dépensé reporté au battement suivant.

use super::*;

fn deliver(s: &mut Scene, player: u32, poses: &[Pose]) {
    s.lane.deliver(player, write_batch(s.tick as u32, poses).unwrap());
}

fn advance(s: &mut Scene, observers: &[u32], allowance: usize, carry: bool) {
    s.tick += 1;
    let h = s.h();
    while let Some((player, batch)) = s.lane.receive() {
        s.m.receive(player, &batch, h);
    }
    for &player in observers {
        let left = if carry { s.lane.credit(player) } else { 0 };
        s.lane.set_credit(player, (left + allowance).min(2400));
    }
    s.m.tick(h, &s.lane, &mut s.messages);
}

fn received(s: &Scene, player: u32, bytes: &mut usize) -> Vec<u32> {
    let mut ids = Vec::new();
    for b in s.lane.take_sent(player) {
        assert!(b.len() <= BATCH_MAX);
        *bytes += b.len();
        ids.extend(read_any_batch(&b).unwrap().1.into_iter().map(|e| match e {
            Entry::Full(p) => p.header().netid.index,
            Entry::CompactPed(p) => p.index,
        }));
    }
    ids
}

#[test]
fn the_datagram_kind_is_paid_for_each_batch() {
    let first = (BATCH_MAX - BATCH_HEADER_SIZE) / COMPACT_PED_SIZE;
    for spare in [0, 1, 2] {
        let mut s = Scene::new(Settings::default());
        s.lane = MemoryLane::with_datagram_kind();
        s.reads.insert(1, READS);
        for player in 1..=first as u32 + 3 {
            s.arrival(player, 0);
            s.place_at(player, [0.0; 3]);
        }
        s.tick_n(3);
        s.lane.take_sent(1);
        for player in 2..=first as u32 + 3 {
            s.place_at(player, [0.1; 3]);
        }
        let payload = BATCH_HEADER_SIZE * 2 + (first + 2) * COMPACT_PED_SIZE;
        advance(&mut s, &[1], payload + spare, false);
        let mut bytes = 0;
        let ids = received(&s, 1, &mut bytes);
        println!("Deux lots, crédit={} reçues={} refus={}", payload + spare, ids.len(), s.m.counters.sends_refused);
        assert_eq!(ids.len(), first + 1 + usize::from(spare == 2));
        assert_eq!(bytes + 2 + s.lane.credit(1), payload + spare);
        advance(&mut s, &[1], 32, false);
        assert_eq!(received(&s, 1, &mut bytes).len() + ids.len(), first + 2);
        assert_eq!(s.m.counters.sends_refused, 0);
    }
}

#[test]
fn the_datagram_kind_is_paid_for_an_empty_announcement_and_a_car() {
    let mut s = Scene::new(Settings::default());
    s.lane = MemoryLane::with_datagram_kind();
    s.reads.insert(1, READS);
    s.arrival(1, 0);
    s.place_at(1, [0.0; 3]);
    advance(&mut s, &[1], BATCH_HEADER_SIZE, false);
    assert!(s.lane.take_sent(1).is_empty());
    advance(&mut s, &[1], BATCH_HEADER_SIZE + 1, false);
    assert_eq!(s.lane.take_sent(1)[0].len(), BATCH_HEADER_SIZE);
    s.arrival(2, 0);
    s.place_at(2, [0.0; 3]);
    let car = s.ids.allocate().unwrap();
    s.command(Command::Drive { player: 2, vehicle: car, seat: -1, model: 7, pose: Some(vehicle([1.0; 3])) });
    s.tick_n(8);
    s.lane.take_sent(1);
    let sample = motion(car, 1, 1, s.tick, [1.0, 0.0, 1.0]);
    deliver(&mut s, 2, &[sample]);
    advance(&mut s, &[1], 58, false);
    assert!(s.lane.take_sent(1).is_empty());
    advance(&mut s, &[1], 59, false);
    assert_eq!(s.lane.take_sent(1)[0].len(), 58);
    assert_eq!(s.lane.credit(1), 0);
    assert_eq!(s.m.counters.sends_refused, 0);
}

#[test]
fn a_vehicle_fits_the_exact_credit_of_each_generation() {
    let mut s = Scene::new(Settings::default());
    for (player, reads) in [(1, READS), (2, macca_sync::READS_SCENE - 1), (3, 0), (4, READS)] {
        s.reads.insert(player, reads);
        s.arrival(player, 0);
        s.place_at(player, [0.0; 3]);
    }
    let car = s.ids.allocate().unwrap();
    s.command(Command::Drive { player: 4, vehicle: car, seat: -1, model: 7, pose: Some(vehicle([1.0; 3])) });
    s.tick_n(3);
    for p in 1..=3 { s.lane.take_sent(p); }
    let mut sample = motion(car, 1, 1, s.tick, [1.0, -0.0, 1.0]);
    if let Pose::Vehicle(v) = &mut sample {
        v.flags = 0x18c;
        v.velocity = [6100, -4123, 27];
        v.angular_velocity = [-125, 300, 4567];
        v.brake = 76;
    }
    deliver(&mut s, 4, &[sample]);
    advance(&mut s, &[1, 2, 3], 57, false);
    for p in 1..=3 { assert!(s.lane.take_sent(p).is_empty()); }
    advance(&mut s, &[1, 2, 3], 58, false);
    for p in 2..=3 { assert!(s.lane.take_sent(p).is_empty()); }
    advance(&mut s, &[1, 2, 3], 72, false);
    for (player, size, tag) in [(1, 58, 6), (2, 72, KIND_VEHICLE), (3, 72, KIND_VEHICLE)] {
        let batches = s.lane.take_sent(player);
        assert_eq!(batches.len(), 1);
        let batch = &batches[0];
        assert_eq!((batch.len(), batch[BATCH_HEADER_SIZE]), (size, tag));
        assert_eq!(read_any_batch(batch).unwrap().1, [Entry::Full(sample)]);
    }
    // La dernière place de mandat court est 255. Le même index repasse
    // ensuite au format complet sans changer la capacité de ses lecteurs.
    for _ in 0..128 {
        s.command(sit(4, car, -3));
        s.command(sit(4, car, -1));
    }
    let epoch = s.m.record(car).unwrap().epoch;
    assert_eq!(epoch, 257);
    let next = motion(car, epoch, 1, s.tick, [1.05, 0.0, 1.0]);
    deliver(&mut s, 4, &[next]);
    advance(&mut s, &[1], 58, false);
    assert!(s.lane.take_sent(1).is_empty());
    advance(&mut s, &[1], 72, false);
    let batches = s.lane.take_sent(1);
    assert_eq!(batches[0].len(), 72);
    assert_eq!(read_any_batch(&batches[0]).unwrap().1, [Entry::Full(next)]);
}

#[test]
fn tiny_credit_is_not_drained_by_pedestrians_while_a_vehicle_waits() {
    for (reads, allowance, carry) in [(READS, 31, true), (0, 56, true), (READS, 31, false)] {
        let mut s = Scene::new(Settings::default());
        s.reads.insert(1, reads);
        let observer = s.arrival(1, 0);
        let ped = s.arrival(2, 0);
        let car = s.ids.allocate().unwrap();
        s.place_at(1, [0.0; 3]);
        s.place_at(2, [1.0; 3]);
        s.command(Command::Drive { player: 2, vehicle: car, seat: -1, model: 7, pose: Some(vehicle([1.0; 3])) });
        s.tick();
        s.lane.take_sent(1);
        s.lane.set_credit(1, 0);
        let (mut bytes, mut peds, mut cars) = (0, 0, 0);
        for n in 1..=120 {
            let at = [1.0 + n as f32 * 0.1, 0.0, 0.0];
            s.place_at(2, at);
            let pose = motion(car, 1, n, s.tick, at);
            deliver(&mut s, 2, &[pose]);
            advance(&mut s, &[1], allowance, carry);
            for i in received(&s, 1, &mut bytes) {
                assert_ne!(i, observer.index);
                if i == ped.index {
                    peds += 1;
                } else {
                    assert_eq!(i, car.index);
                    cars += 1;
                }
            }
            assert!(bytes <= n as usize * allowance);
        }
        println!("crédit={allowance} report={carry} piétons={peds} voitures={cars} octets={bytes}");
        assert!(peds >= 30);
        if carry {
            assert!(cars >= 30);
        } else {
            assert_eq!(cars, 0, "la voie ne propose jamais de quoi les transporter");
            assert!(peds >= 119, "un seul essai si le crédit est plafonné sans report");
        }
        assert_eq!(s.m.counters.sends_refused, 0);
    }
}

// Après le Create, inclure le temps d'attente du dernier battement de la mesure.
fn stats(ids: &[NetId], times: &HashMap<u32, Vec<usize>>, end: usize) -> (usize, usize, usize) {
    let mut gaps = Vec::new();
    let mut least = usize::MAX;
    for id in ids {
        let samples = &times[&id.index];
        least = least.min(samples.len());
        let mut prior = 0;
        for &t in samples {
            assert!(t > prior);
            gaps.push(t - prior);
            prior = t;
        }
        if end > prior {
            gaps.push(end - prior);
        }
    }
    gaps.sort_unstable();
    (least, gaps[(95 * gaps.len()).div_ceil(100) - 1], *gaps.last().unwrap())
}

#[test]
fn three_drivers_cross_a_busy_street_with_two_observers() {
    const STEPS: usize = 120;
    let mut s = Scene::new(Settings::default());
    let observers = [1, 2];
    for player in observers {
        s.reads.insert(player, READS);
        s.arrival(player, 0);
        s.place_at(player, [if player == 1 { -6.0 } else { 6.0 }, 0.0, 0.0]);
    }
    let road = |driver: u32, n: usize| [-40.0 + n as f32 * (40.0 / 60.0), (driver as f32 - 4.0) * 4.0, 0.0];
    let crowd = |i: usize, n: usize| [(i % 12) as f32 * 3.0 - 17.0, 8.0 + (i / 12) as f32 * 3.0 + n as f32 * 0.02, 0.0];
    let (mut drivers, mut cars, mut peds, mut traffic) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for driver in 3..=5 {
        drivers.push(s.arrival(driver, 0));
        s.place_at(driver, road(driver, 0));
        let car = s.ids.allocate().unwrap();
        s.command(Command::Drive { player: driver, vehicle: car, seat: -1, model: 7, pose: Some(vehicle(road(driver, 0))) });
        cars.push(car);
    }
    for i in 0..96 {
        let player = 3 + (i % 3) as u32;
        let id = s.ids.allocate().unwrap();
        let pose = if i < 48 {
            peds.push(id);
            ped_pose(id, 1, 0, s.tick, crowd(i, 0))
        } else {
            traffic.push(id);
            vehicle(crowd(i, 0))
        };
        // Des entités à chacun, sans les règles de la population (un fournisseur par zone).
        s.command(Command::Create { netid: id, kind: pose.kind(), model: 9, owner: player, instance: 0, pose: Some(pose) });
    }
    s.tick();
    for player in observers {
        assert_eq!(s.visible(player).len(), 103);
        s.lane.take_sent(player);
        s.lane.set_credit(player, 0);
    }
    s.take();
    let mut times = [HashMap::<u32, Vec<usize>>::new(), HashMap::new()];
    let mut bytes = [0; 2];
    for n in 1..=STEPS {
        for (i, &car) in cars.iter().enumerate() {
            let player = i as u32 + 3;
            let at = road(player, n);
            let mut poses = Vec::new();
            if n % 2 == 0 {
                s.place_at(player, at);
                poses.push(motion(car, 1, n as u32, s.tick, at));
            }
            for k in (i..48).step_by(3) {
                if (n + k / 3) % 3 == 0 {
                    poses.push(ped_pose(peds[k], 1, n as u32, s.tick, crowd(k, n)));
                }
                if (n + k / 3) % 6 == 0 {
                    poses.push(motion(traffic[k], 1, n as u32, s.tick, crowd(k + 48, n)));
                }
            }
            deliver(&mut s, player, &poses);
        }
        // La moitié garantie des 64 000 octets/s, à 60 Hz.
        advance(&mut s, &observers, n * 32000 / 60 - (n - 1) * 32000 / 60, true);
        for (j, player) in observers.into_iter().enumerate() {
            for id in received(&s, player, &mut bytes[j]) {
                times[j].entry(id).or_default().push(n);
            }
            assert!(bytes[j] <= n * 32000 / 60);
        }
    }
    assert_eq!(s.m.counters.sends_refused, 0);
    assert_eq!(s.m.counters.total_refused(), 0);
    assert_eq!(s.m.counters.speed_alerts, 0);
    assert_eq!(s.m.counters.unreadable_batches, 0);
    let mut result = Vec::new();
    for (j, times) in times.iter().enumerate() {
        let row = [&cars, &drivers, &peds, &traffic].map(|ids| stats(ids, times, STEPS));
        println!("témoin={} octets={} (minimum reçu, p95, max) voiture joueur, conducteur, passant, circulation = {row:?}", j + 1, bytes[j]);
        result.push(row);
    }
    for [car, driver, ped, npc] in result {
        assert!(car.2 <= 3 && driver.2 <= 3);
        assert!(ped.0 >= 14 && npc.0 >= 14 && ped.2 <= 9 && npc.2 <= 9);
    }
}

#[test]
fn a_passengers_vehicle_loses_its_priority_immediately_on_exit() {
    let mut s = Scene::new(Settings::default());
    for (player, x) in [(1, 0.0), (2, 1.0), (3, 10.0)] {
        s.arrival(player, 0);
        s.place_at(player, [x, 0.0, 0.0]);
    }
    let near = s.ids.allocate().unwrap();
    let far = s.ids.allocate().unwrap();
    for (id, x) in [(near, 1.0), (far, 10.0)] {
        s.command(Command::Create { netid: id, kind: KIND_VEHICLE, model: 6, owner: 2, instance: 0, pose: Some(vehicle([x, 0.0, 0.0])) });
    }
    s.tick();
    s.lane.take_sent(1);
    s.command(sit(3, far, 0));
    for (n, expected) in [(1, far), (2, near)] {
        for (id, x) in [(near, 1.0), (far, 10.0)] {
            let pose = motion(id, 1, n, s.tick, [x, n as f32 * 0.01, 0.0]);
            deliver(&mut s, 2, &[pose]);
        }
        advance(&mut s, &[1], BATCH_HEADER_SIZE + macca_sync::VEHICLE_SIZE, false);
        assert_eq!(received(&s, 1, &mut 0), [expected.index]);
        s.command(sit(3, NetId::NONE, -3));
    }
}

#[test]
fn a_fast_drive_past_two_observers_keeps_distance_steps_and_zone_hysteresis() {
    let mut s = Scene::new(Settings::default());
    let at = |n: usize| [-210.0 + n as f32 * 0.75, 0.0, 0.0]; // 45 m/s
    let car = s.ids.allocate().unwrap();
    let observers = [(1, -12.0), (2, 12.0)];
    for (player, x) in observers {
        s.arrival(player, 0);
        s.place_at(player, [x, 0.0, 0.0]);
    }
    s.arrival(3, 0);
    s.place_at(3, at(0));
    s.command(Command::Drive { player: 3, vehicle: car, seat: -1, model: 7, pose: Some(vehicle(at(0))) });
    s.tick();
    s.take();
    let mut entered = [false; 2];
    let mut left = [false; 2];
    let mut prior = [0; 2];
    for n in 1..=560 {
        s.place_at(3, at(n));
        let pose = motion(car, 1, n as u32, s.tick, at(n));
        deliver(&mut s, 3, &[pose]);
        s.tick();
        let events = s.take();
        for (j, (player, x)) in observers.into_iter().enumerate() {
            let distance = (at(n)[0] - x).abs();
            for (_, message) in events.iter().filter(|(to, _)| *to == player) {
                match message {
                    EntityMessage::Create { netid, .. } if *netid == car => {
                        assert!(!entered[j] && (146.25..=150.0).contains(&distance));
                        entered[j] = true;
                        prior[j] = n;
                    }
                    EntityMessage::Remove { netid } if *netid == car => {
                        assert!(entered[j] && !left[j] && distance > 180.0 && distance <= 184.5);
                        left[j] = true;
                    }
                    _ => {}
                }
            }
            let step = if distance <= 50.0 { 1 } else if distance <= 100.0 { 2 } else { 6 };
            let due = entered[j] && !left[j] && n - prior[j] >= step;
            let samples: Vec<_> = s.batches_received(player).into_iter().flat_map(|(_, poses)| poses)
                .filter(|p| p.header().netid == car).map(|p| p.header().sequence).collect();
            assert_eq!(samples.as_slice(), due.then_some(n as u32).as_slice(), "témoin {player} à {distance} m");
            if due {
                prior[j] = n;
            }
        }
    }
    assert_eq!(left, [true, true]);
    assert_eq!(s.m.counters.total_refused(), 0);
}
