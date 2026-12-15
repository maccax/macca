//! Même instantané pour le contrôle d'une ligne et le rattrapage d'un témoin.

use super::*;
use crate::SpeedCheck;

fn road(speed_check: SpeedCheck) -> (Scene, NetId) {
    let mut s = Scene::new(Settings { speed_check, ..Settings::default() });
    for player in 1..=2 {
        s.arrival(player, 0);
        s.place_at(player, [110.0, 100.0, 30.0]);
    }
    let car = s.ids.allocate().unwrap();
    s.command(Command::Drive { player: 1, vehicle: car, seat: -1, model: 7, pose: Some(vehicle([110.0, 100.0, 30.0])) });
    s.tick_n(7);
    assert!(s.visible(2).contains(&car));
    s.take();
    s.lane.take_sent(2);
    (s, car)
}

fn packet(car: NetId, epoch: u32, sequence: u32, tick: u64, offset_us: u16, x: f32) -> Pose {
    let header = Header { netid: car, epoch, sequence, tick: tick as u32, offset_us };
    Pose::Vehicle(VehiclePose { header, position: [x, 100.0, 30.0], velocity: [12000, 0, 0], ..Default::default() })
}

fn sent(s: &Scene, car: NetId) -> Vec<(u32, f32)> {
    s.lane.take_sent(2).iter().flat_map(|b| read_any_batch(b).unwrap().1)
        .filter_map(|e| match e {
            Entry::Full(Pose::Vehicle(v)) if v.header.netid == car => Some((v.header.sequence, v.position[0])),
            _ => None,
        }).collect()
}

#[test]
fn delayed_capture_keeps_the_published_crossing_relay_and_late_creation_consistent() {
    let (mut s, car) = road(SpeedCheck::Observe);
    let ped = s.peds[&1];
    let start = s.tick;
    let first = packet(car, 1, 1, start, 1234, 110.0);
    s.lane.deliver(1, write_batch(0, &[first]).unwrap());
    s.tick();
    let a = s.m.publish(s.h()).driver_sample(1, ped).unwrap();
    let version = s.m.record(car).unwrap().version;
    assert_eq!(sent(&s, car), [(1, 110.0)]);
    let stale = packet(car, 1, 99, start - 3, 1234, 104.0);
    s.lane.deliver(1, write_batch(0, &[stale]).unwrap());
    s.arrival(3, 0);
    s.place_at(3, [110.0, 100.0, 30.0]);
    s.tick();
    let snapshot = s.m.publish(s.h());
    let b = snapshot.driver_sample(1, ped).unwrap();
    let relayed = sent(&s, car);
    let created = s.take().into_iter().find_map(|(to, m)| match m {
        EntityMessage::Create { netid, pose: Pose::Vehicle(v), .. } if to == 3 && netid == car =>
            Some((v.header.sequence, v.position[0])),
        _ => None,
    }).unwrap();
    println!("recul_us={} relevé={:?} témoin={relayed:?} arrivée={created:?}",
        a.time_us.saturating_sub(b.time_us), (b.sequence, b.position[0]));
    assert_eq!(b, a);
    assert_eq!(snapshot.entity(car).unwrap().position, a.position);
    assert_eq!(snapshot.counters.refused(PoseError::Stale), 1);
    assert_eq!(s.m.record(car).unwrap().version, version);
    assert!(relayed.is_empty());
    assert_eq!(created, (1, 110.0));
    // Une séquence écartée ne doit pas bloquer la pose légitime arrivée juste après.
    s.lane.deliver(1, write_batch(0, &[packet(car, 1, 2, start + 1, 1234, 112.0)]).unwrap());
    s.tick();
    let c = s.m.publish(s.h()).driver_sample(1, ped).unwrap();
    assert_eq!(sent(&s, car), [(2, 112.0)]);
    assert_eq!((c.epoch, c.sequence, c.position[0]), (1, 2, 112.0));
    let dt = c.time_us - a.time_us;
    let crossing_us = (111.0 - a.position[0]) * dt as f32 / (c.position[0] - a.position[0]);
    assert!((crossing_us - 8333.33).abs() <= 1.0);
}

#[test]
fn equal_and_earlier_capture_times_do_not_advance_the_vehicle_sequence() {
    for check in [SpeedCheck::Observe, SpeedCheck::Correct] {
        for start in [1200, u64::from(u32::MAX) + 1] {
            let (mut s, car) = road(check);
            s.tick = start;
            let initial = packet(car, 1, 1, start, 1234, 110.0);
            s.m.accept(1, initial, s.h()).unwrap();
            let before = s.m.publish(s.h()).driver_sample(1, s.peds[&1]).unwrap();
            for (later, tick, offset) in [(0, start - 1, 16000), (1, start, 1233), (1, start, 1234), (2, start, 1234)] {
                s.tick = start + later;
                let delayed = packet(car, 1, 2, tick, offset, 109.9);
                assert_eq!(s.m.accept(1, delayed, s.h()), Err(PoseError::Stale));
                assert_eq!(s.m.publish(s.h()).driver_sample(1, s.peds[&1]), Some(before));
            }
            s.m.accept(1, packet(car, 1, 2, start, 1235, 110.0), s.h()).unwrap();
            let next = s.m.publish(s.h()).driver_sample(1, s.peds[&1]).unwrap();
            assert_eq!(next.time_us, before.time_us + 1);
        }
    }
}

#[test]
fn first_real_vehicle_capture_respects_the_network_window_independently_of_the_seed() {
    let (mut s, car) = road(SpeedCheck::Observe);
    let h = s.h();
    let pose = |epoch, seq, tick| packet(car, epoch, seq, tick, 0, 110.0);
    assert_eq!(s.m.accept(1, pose(1, 1, s.tick - 61), h), Err(PoseError::Stale));
    s.m.accept(1, pose(1, 1, s.tick - 60), h).unwrap();
    s.m.accept(1, pose(1, 2, s.tick - 30), h).unwrap();
    assert_eq!(s.m.record(car).unwrap().time_us, h.start_us - 500_000);
    s.m.accept(1, pose(1, 3, s.tick + 15), h).unwrap();
    assert_eq!(s.m.accept(1, pose(1, 4, s.tick + 16), h), Err(PoseError::Future));
    s.command(sit(1, NetId::NONE, -3));
    s.command(sit(2, car, -1));
    assert_eq!(s.m.publish(h).driver_sample(2, s.peds[&2]), None);
    s.m.accept(2, pose(3, 1, s.tick - 30), h).unwrap();
    assert_eq!(s.m.publish(h).driver_sample(2, s.peds[&2]).unwrap().epoch, 3);
    s.command(Command::Instance { player: 2, instance: 7 });
    assert_eq!(s.m.accept(2, pose(3, 2, s.tick), h), Err(PoseError::Epoch));
    s.m.accept(2, pose(4, 1, s.tick - 31), h).unwrap();
    assert_eq!(s.m.publish(h).driver_sample(2, s.peds[&2]).unwrap().instance, 7);
}

#[test]
fn a_clock_plateau_does_not_consume_a_sequence_or_hide_the_first_real_motion_on_resume() {
    let (mut s, car) = road(SpeedCheck::Observe);
    let ped = s.peds[&1];
    // Le compteur repasse par zéro pendant les 1,25 s de coupure.
    let start = u64::from(u32::MAX) - 15;
    s.tick = start;
    let pose = packet(car, 1, 4, start, 1000, 110.0);
    s.m.accept(1, pose, s.h()).unwrap();
    let a = s.m.publish(s.h()).driver_sample(1, ped).unwrap();
    s.tick();
    assert_eq!(sent(&s, car), [(4, 110.0)]);
    for n in 1..=75 {
        let frozen = packet(car, 1, 1000 + n, start, 1000, 110.0 + (n as f32) / 100.0);
        s.lane.deliver(1, write_batch(0, &[frozen]).unwrap());
        s.tick();
        assert_eq!(s.m.publish(s.h()).driver_sample(1, ped), Some(a));
    }
    assert!(sent(&s, car).is_empty());
    assert_eq!(s.m.counters.refused(PoseError::Stale), 75);
    assert_eq!(s.m.counters.refused(PoseError::Sequence), 0);
    assert_eq!(s.m.counters.speed_alerts, 0);
    s.command(Command::Resume { player: 1 });
    s.command(Command::Resume { player: 2 });
    let next = packet(car, 1, 5, s.tick, 1000, 112.0);
    s.lane.deliver(1, write_batch(0, &[next]).unwrap());
    s.tick();
    let b = s.m.publish(s.h()).driver_sample(1, ped).unwrap();
    assert_eq!((b.sequence, b.position[0]), (5, 112.0));
    assert!(b.time_us > a.time_us);
    assert_eq!(sent(&s, car), [(5, 112.0)]);
    assert_eq!(s.m.accept(1, packet(car, 1, 4, s.tick, 0, 113.0), s.h()), Err(PoseError::Sequence));
}

#[test]
fn capture_microseconds_are_independent_of_delivery_tick() {
    for hz in [30, 60, 120] {
        let mut s = Scene::new(Settings { hz, ..Settings::default() });
        let ped = s.arrival(1, 0);
        let car = s.ids.allocate().unwrap();
        s.command(Command::Drive { player: 1, vehicle: car, seat: -1, model: 7, pose: Some(vehicle([110.0, 100.0, 30.0])) });
        for n in 0..12 {
            let at = u64::from(u32::MAX) - 17 + 4 * u64::from(n);
            let delay = i64::from(n % 4) - 1;
            let h = TickTime::at_tick(at.saturating_add_signed(delay), hz);
            s.m.accept(1, packet(car, 1, 1 + n, at, 1000, 110.0), h).unwrap();
            let actual = s.m.publish(h).driver_sample(1, ped).unwrap();
            assert_eq!(actual.time_us, TickTime::at_tick(at, hz).start_us + 1000, "{hz} Hz, étape {n}");
        }
    }
}

#[test]
fn a_rebased_grid_cannot_date_two_copies_of_the_same_vehicle_capture_differently() {
    let (mut s, car) = road(SpeedCheck::Observe);
    // Grille commencée au battement 37. Seul le début du battement de réception est transmis au monde.
    let time = |n| {
        let mut h = TickTime::at_tick(n, HZ);
        h.tick += 37;
        h.us += 517_000;
        h.start_us += 517_000;
        h
    };
    let start = time(1200);
    let pose = |seq, offset| packet(car, 1, seq, start.tick, offset, 110.0);
    s.m.accept(1, pose(1, 100), start).unwrap();
    let before = s.m.record(car).unwrap().time_us;
    assert_eq!(s.m.accept(1, pose(99, 100), time(1202)), Err(PoseError::Stale));
    s.m.accept(1, pose(2, 101), time(1202)).unwrap();
    assert_eq!(s.m.record(car).unwrap().time_us, before + 1);
}
