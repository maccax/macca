//! La fin d'un trajet reste connue si le dernier lot se perd.

use super::*;
use macca_sync::{READS_SCENE, vehicle_flags};

fn drive() -> (Scene, NetId) {
    let mut s = Scene::new(Settings::default());
    for (player, reads, instance) in [(1, READS, 0), (2, READS, 0), (3, READS_SCENE - 1, 0), (4, 0, 0), (5, READS, 1)] {
        s.arrival(player, instance);
        s.reads.insert(player, reads);
        s.place_at(player, [1.0; 3]);
    }
    let car = s.ids.allocate().unwrap();
    s.command(Command::Drive { player: 1, vehicle: car, model: 9, seat: -1, pose: Some(vehicle([1.0; 3])) });
    s.tick_n(7);
    let pose = VehiclePose {
        header: Header { netid: car, epoch: 1, sequence: 6, tick: s.tick as u32, offset_us: 117 },
        position: [1.4, 1.0, 1.0], rotation: [10, -99, 223],
        flags: vehicle_flags::LIGHTS | vehicle_flags::CONTROLS,
        velocity: [8333, 0, 0], angular_velocity: [3, -17, 23], steering: 1, throttle: 61, brake: 5,
    };
    s.m.accept(1, Pose::Vehicle(pose), s.h()).unwrap();
    s.tick_n(7);
    for player in 2..=4 {
        assert!(s.visible(player).contains(&car));
        s.lane.take_sent(player);
    }
    assert!(!s.visible(5).contains(&car));
    s.take();
    (s, car)
}

fn leave(s: &mut Scene) {
    s.command(Command::Drive { player: 1, vehicle: NetId::NONE, model: 0, seat: -3, pose: None });
}

#[test]
fn only_an_existing_capable_witness_gets_one_confirmation_even_without_fast_credit() {
    for credit in [0, 100_000] {
        let (mut s, car) = drive();
        s.credit = credit;
        let tick = s.tick as u32;
        leave(&mut s);
        s.arrival(6, 0);
        s.reads.insert(6, READS);
        s.place_at(6, [1.0; 3]);
        s.tick_n(120);
        let messages = s.take();
        let confirmations: Vec<_> = messages.iter().copied().filter(|(_, m)| matches!(m, EntityMessage::Parked { .. })).collect();
        let flags = vehicle_flags::LIGHTS;
        let position = [1.4, 1.0, 1.0];
        let rotation = [10, -99, 223];
        assert_eq!(confirmations, [(2, EntityMessage::Parked { vehicle: car, epoch: 2, tick, flags, position, rotation })]);
        let parked = Pose::Vehicle(VehiclePose {
            header: Header { netid: car, epoch: 2, tick, ..Default::default() },
            flags, position, rotation, ..Default::default()
        });
        assert!(messages.iter().any(|(p, m)| *p == 6 && matches!(m, EntityMessage::Create { pose, .. } if *pose == parked)));
        for player in 2..=4 {
            let sent = s.lane.take_sent(player);
            assert_eq!(sent.iter().any(|b| read_any_batch(b).unwrap().1.contains(&Entry::Full(parked))), credit != 0);
        }
    }
}

#[test]
fn a_driver_change_in_one_tick_does_not_send_a_temporary_stop() {
    let (mut s, car) = drive();
    leave(&mut s);
    s.command(Command::Drive { player: 3, vehicle: car, model: 0, seat: -1, pose: None });
    s.tick_n(12);
    assert_eq!(s.m.publish(s.h()).entity(car).unwrap().owner, 3);
    assert!(!s.take().iter().any(|(_, m)| matches!(m, EntityMessage::Parked { .. })));
}

/// Les témoins sont choisis indépendamment pour le personnage et la voiture. Le premier
/// reçoit la sortie, le second l'arrêt si la voiture reste visible après les changements.
fn finish_together(players: u32, limit: usize, runs: usize) {
    let mut s = Scene::new(Settings { max_peds: limit, max_vehicles: limit, ..Settings::default() });
    let mut cars = Vec::new();
    s.credit = 534;
    for player in 1..=players {
        let at = [((player - 1) % 16) as f32 * 4.0, ((player - 1) / 16) as f32 * 6.0, 1.0];
        s.arrival(player, 0);
        s.reads.insert(player, READS);
        s.place_at(player, at);
        let car = s.ids.allocate().unwrap();
        cars.push(car);
        s.command(Command::Drive { player, vehicle: car, seat: -1, model: 9, pose: Some(vehicle(at)) });
    }
    let mut times = Vec::new();
    let mut commands = 0;
    let mut zones = 0;
    let mut relay = 0;
    let mut counts = [0; 3];
    for run in 0..=runs {
        if run != 0 {
            for (i, &vehicle) in cars.iter().enumerate() {
                s.command(Command::Drive { player: i as u32 + 1, vehicle, seat: -1, model: 0, pose: None });
            }
        }
        s.tick_n(7);
        s.messages.clear();
        let mut expected = std::collections::HashSet::new();
        for player in 1..=players {
            s.lane.take_sent(player);
            let seen = s.visible(player);
            assert_eq!(seen.len(), 2 * limit.min(players as usize - 1));
            expected.extend(seen.into_iter().map(|id| (player, id)));
        }
        s.tick += 1;
        let h = s.h();
        let start = Instant::now();
        for player in 1..=players {
            s.command(Command::Drive { player, vehicle: NetId::NONE, seat: -3, model: 0, pose: None });
        }
        let after = Instant::now();
        s.m.tick_zones(h, &mut s.messages);
        let middle = Instant::now();
        s.m.tick_relay(h, &s.lane, &mut s.messages);
        let end = Instant::now();
        std::hint::black_box(s.m.publish(h));
        let total = start.elapsed();
        let mut actual = [0; 3];
        for (player, message) in &s.messages {
            let player = *player;
            match *message {
                EntityMessage::Seat { ped, vehicle, seat: -3 } if vehicle.is_none() => {
                    assert!(expected.remove(&(player, ped)), "sortie inconnue ou en double");
                    actual[0] += 1;
                }
                EntityMessage::Parked { vehicle, epoch, tick, .. } => {
                    assert!(expected.remove(&(player, vehicle)), "arrêt inconnu ou en double");
                    assert_eq!((epoch, tick), (2 * run as u32 + 2, s.tick as u32));
                    actual[1] += 1;
                }
                EntityMessage::Remove { netid } => {
                    assert!(expected.remove(&(player, netid)));
                }
                EntityMessage::Create { kind: KIND_VEHICLE, owner: 0, .. } => {}
                EntityMessage::Owner { owner: 0, .. } => {}
                _ => panic!("message inattendu {message:?}"),
            }
            actual[2] += message.to_bytes().len();
        }
        assert!(expected.is_empty(), "un témoin attend une sortie ou une position finale");
        if run > 0 {
            times.push(total.as_micros());
            commands += (after - start).as_micros();
            zones += (middle - after).as_micros();
            relay += (end - middle).as_micros();
            for (count, n) in counts.iter_mut().zip(actual) { *count += n; }
        }
    }
    times.sort_unstable();
    let n = runs as u128;
    let [seats, stops, bytes] = counts.map(|v| v / runs);
    println!("Parking joueurs={players} plafond={limit} n={runs} us p50={} p95={} max={} commandes={} zones={} relais={} sorties={seats} arrêts={stops} octets={bytes} taille={}",
        times[(runs - 1) / 2], times[(runs * 95).div_ceil(100) - 1], times[runs - 1],
        commands / n, zones / n, relay / n, size_of::<(u32, EntityMessage)>());
}

#[test]
fn all_drivers_leave_in_one_tick_with_independent_visibility_limits() {
    finish_together(16, 5, 4);
    finish_together(24, 16, 4);
    finish_together(24, 24, 4);
}

#[test]
fn the_visible_index_follows_model_changes_and_reused_ids_across_the_threshold() {
    let mut s = Scene::new(Settings { max_peds: 32, ..Settings::default() });
    for player in 1..=34 {
        s.arrival(player, 0);
        s.place_at(player, [player as f32, 0.0, 0.0]);
    }
    s.tick_n(7);
    let check = |s: &mut Scene, actor, outfit| {
        let ped = s.peds[&actor];
        let viewers: Vec<_> = s.peds.keys().copied().filter(|&p| s.visible(p).contains(&ped)).collect();
        s.take();
        s.command(Command::Look { player: actor, outfit, weapon: 0 });
        let got: Vec<_> = s.take().into_iter().map(|(p, m)| {
            assert_eq!(m, EntityMessage::Look { ped, outfit, weapon: 0 });
            p
        }).collect();
        assert_eq!(got, viewers);
    };
    assert_eq!(s.visible(1).len(), 32);
    check(&mut s, 2, 1);
    s.command(Command::PedModel { player: 2, model: 55 });
    assert_eq!(s.visible(1).len(), 31);
    check(&mut s, 2, 2);
    s.tick_n(7);
    check(&mut s, 2, 3);
    let old = s.peds[&2];
    s.departure(2);
    let replacement = s.arrival(2, 0);
    assert_eq!(old.index, replacement.index);
    assert_ne!(old.generation, replacement.generation);
    // Les anciennes vues contiennent encore l'autre génération.
    check(&mut s, 2, 4);
    s.place_at(2, [2.0, 0.0, 0.0]);
    s.tick_n(7);
    check(&mut s, 2, 5);
    s.place_at(2, [500.0, 0.0, 0.0]);
    s.tick_n(7);
    assert_eq!(s.visible(1).len(), 32);
    assert!(!s.visible(1).contains(&replacement));
    check(&mut s, 2, 6);
    check(&mut s, 34, 7);
}

#[test]
#[ignore = "mesure en release des sorties simultanées à 256, sans autre banc"]
fn simultaneous_parking_load() {
    for limit in [64, 256] {
        finish_together(256, limit, 24);
    }
}
