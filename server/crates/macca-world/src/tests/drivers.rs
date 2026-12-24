//! Les relevés de course viennent de la dernière pose acceptée au volant.

use super::*;
use crate::DriverSample;

mod cadence;
mod chronology;
mod speed;

fn motion(car: NetId, epoch: u32, sequence: u32, tick: u64, position: [f32; 3]) -> Pose {
    let header = Header { netid: car, epoch, sequence, tick: tick as u32, offset_us: 1234 };
    Pose::Vehicle(VehiclePose { header, position, ..Default::default() })
}

fn sit(player: u32, vehicle: NetId, seat: i8) -> Command {
    Command::Drive { player, vehicle, seat, model: 0, pose: None }
}

#[test]
fn the_sample_follows_actual_driver_captures_even_when_stationary() {
    let mut s = Scene::new(Settings::default());
    let a = s.arrival(1, 0);
    let b = s.arrival(2, 0);
    let car = s.ids.allocate().unwrap();
    let at = [1.0, 2.0, 3.0];
    s.command(Command::Drive { player: 1, vehicle: car, seat: -1, model: 9, pose: Some(vehicle(at)) });
    s.command(sit(2, car, 0));
    s.tick();
    let created = s.m.publish(s.h());
    assert!(created.entity(car).is_some());
    assert_eq!(created.driver_sample(1, a), None);
    s.m.accept(1, motion(car, 1, 4, s.tick, at), s.h()).unwrap();
    let first = s.m.publish(s.h());
    let expected = DriverSample { vehicle: car, position: at, time_us: s.h().start_us + 1234, epoch: 1, sequence: 4, instance: 0 };
    assert_eq!(first.driver_sample(1, a), Some(expected));
    assert_eq!(first.driver_sample(1, b), None);
    assert_eq!(first.driver_sample(2, b), None);
    s.tick();
    s.m.accept(1, motion(car, 1, 5, s.tick, at), s.h()).unwrap();
    let updated = DriverSample { sequence: 5, time_us: s.h().start_us + 1234, ..expected };
    assert_eq!(s.m.publish(s.h()).driver_sample(1, a), Some(updated));
    assert_eq!(first.driver_sample(1, a), Some(expected));
    assert_eq!(s.m.accept(1, motion(car, 1, 4, s.tick, [9.0; 3]), s.h()), Err(PoseError::Sequence));
    assert_eq!(s.m.publish(s.h()).driver_sample(1, a), Some(updated));

    s.command(sit(1, NetId::NONE, -3));
    s.command(sit(2, car, -1));
    s.tick();
    let transferred = s.m.publish(s.h());
    assert_eq!(transferred.entity(car).unwrap().owner, 2);
    assert_eq!(transferred.driver_sample(1, a), None);
    assert_eq!(transferred.driver_sample(2, b), None);
    s.m.accept(2, motion(car, 3, 1, s.tick, at), s.h()).unwrap();
    assert_eq!(s.m.publish(s.h()).driver_sample(2, b), Some(DriverSample { epoch: 3, sequence: 1, time_us: s.h().start_us + 1234, ..expected }));
    s.command(Command::Instance { player: 2, instance: 9 });
    assert_eq!(s.m.publish(s.h()).driver_sample(2, b), None);
    assert_eq!(s.m.accept(2, motion(car, 3, 2, s.tick, at), s.h()), Err(PoseError::Epoch));
    s.m.accept(2, motion(car, 4, 1, s.tick, at), s.h()).unwrap();
    assert_eq!(s.m.publish(s.h()).driver_sample(2, b), Some(DriverSample { instance: 9, epoch: 4, sequence: 1, time_us: s.h().start_us + 1234, ..expected }));
}

#[test]
fn previous_population_motion_and_recycled_vehicle_numbers_are_excluded() {
    let mut s = Scene::new(Settings::default());
    let a = s.arrival(1, 2);
    // Seul, il fournit la population de sa zone.
    s.place_at(1, [0.0; 3]);
    s.tick();
    let car = s.ids.allocate().unwrap();
    let spawn = |netid| Command::Spawn { player: 1, token: 6, netid, kind: KIND_VEHICLE, model: 7, pose: vehicle([0.0; 3]) };
    s.command(spawn(car));
    s.m.accept(1, motion(car, 1, 10, s.tick, [0.0; 3]), s.h()).unwrap();
    assert_eq!(s.m.publish(s.h()).driver_sample(1, a), None);
    s.command(sit(1, car, -1));
    assert_eq!(s.m.publish(s.h()).driver_sample(1, a), None);
    s.tick();
    s.m.accept(1, motion(car, 1, 11, s.tick, [0.0; 3]), s.h()).unwrap();
    s.command(sit(1, car, -1));
    assert_eq!(s.m.publish(s.h()).driver_sample(1, a).unwrap().sequence, 11);
    s.command(Command::Destroy { netid: car });
    assert!(s.ids.free(car));
    let replaced = s.ids.allocate().unwrap();
    assert_eq!(car.index, replaced.index);
    assert_ne!(car.generation, replaced.generation);
    s.command(spawn(replaced));
    s.m.accept(1, motion(replaced, 1, 1, s.tick, [0.0; 3]), s.h()).unwrap();
    assert_eq!(s.m.publish(s.h()).driver_sample(1, a), None);
}

#[test]
fn a_borrowed_car_follows_its_driver_after_the_creator_leaves() {
    let (us, time) = clock();
    let p = Handle::launch(Settings::default(), Arc::new(MemoryLane::default()), time.clone()).unwrap();
    p.arrival(1, 0).unwrap();
    p.arrival(2, 0).unwrap();
    p.drive(1, NetId::NONE, 9, -1, vehicle([0.0; 3]));
    let mut car = NetId::NONE;
    assert!(wait_for(&us, || {
        for m in p.messages() {
            if let (1, EntityMessage::Driving { vehicle, epoch: 1 }) = m {
                car = vehicle;
            }
        }
        !car.is_none()
    }));
    p.drive(1, NetId::NONE, 0, -3, vehicle([0.0; 3]));
    p.drive(2, car, 0, -1, vehicle([0.0; 3]));
    p.departure(1);
    p.set_instance(2, 8);
    p.pose(2, motion(car, 4, 3, time().tick, [0.1; 3]));
    assert!(wait_for(&us, || p.driver_sample(2).is_some()));
    let sample = p.driver_sample(2).unwrap();
    assert_eq!((sample.vehicle, sample.epoch, sample.sequence, sample.instance), (car, 4, 3, 8));
    assert_eq!(p.driver_sample(1), None);
    p.drive(2, NetId::NONE, 0, -3, vehicle([0.0; 3]));
    assert_eq!(p.driver_sample(2), None);
    assert!(wait_for(&us, || !p.exists(car)));
}

#[test]
fn the_handle_fences_pending_commands_and_reused_players() {
    assert_eq!(Handle::asleep().driver_sample(1), None);
    let lane = Arc::new(MemoryLane::default());
    let (us, time) = clock();
    let p = Handle::launch(Settings::default(), lane.clone(), time.clone()).unwrap();
    lane.connect(1, 10_000);
    p.arrival(1, 0).unwrap();
    let first = p.ped(1).unwrap();
    p.drive(1, NetId::NONE, 9, -1, vehicle([0.0; 3]));
    let mut car = NetId::NONE;
    assert!(wait_for(&us, || {
        for m in p.messages() {
            if let (1, EntityMessage::Driving { vehicle, epoch: 1 }) = m {
                car = vehicle;
            }
        }
        !car.is_none() && p.snapshot().entity(car).is_some()
    }));
    assert_eq!(p.driver_sample(1), None);
    let drive = |epoch| {
        let at = [epoch as f32 * 0.01, 0.0, 0.0];
        // Redite à l'heure tant qu'elle n'est pas admise : sur un PC plein, la première arrive trop vieille.
        assert!(wait_for(&us, || {
            lane.deliver(1, write_batch(0, &[motion(car, epoch, 1, time().tick, at)]).unwrap());
            p.driver_sample(1).is_some_and(|s| s.vehicle == car && s.epoch == epoch && s.position == at)
        }));
    };
    drive(1);
    p.set_instance(1, 0);
    assert!(p.driver_sample(1).is_some());
    p.set_instance(1, 9);
    assert_eq!(p.driver_sample(1), None);
    p.set_instance(1, 0);
    assert_eq!(p.driver_sample(1), None);
    assert!(wait_for(&us, || p.snapshot().counters.ownership_changes >= 4));
    assert_eq!(p.driver_sample(1), None);
    drive(3);
    p.drive(1, NetId::NONE, 0, -3, vehicle([0.0; 3]));
    assert_eq!(p.driver_sample(1), None);
    p.drive(1, car, 0, -1, vehicle([0.0; 3]));
    assert_eq!(p.driver_sample(1), None);
    assert!(wait_for(&us, || p.snapshot().counters.ownership_changes >= 6));
    drive(5);
    p.departure(1);
    assert_eq!(p.driver_sample(1), None);
    p.arrival(1, 0).unwrap();
    assert_ne!(first, p.ped(1).unwrap());
    assert_eq!(p.driver_sample(1), None);
}
