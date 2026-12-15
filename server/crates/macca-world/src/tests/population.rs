//! Une voiture de population, deux passants, le propriétaire initial, un autre joueur et un témoin.

use super::*;

fn ride(player: u32, vehicle: NetId, seat: i8) -> Command {
    Command::Drive { player, vehicle, seat, model: 0, pose: None }
}

fn walk(player: u32) -> Command {
    ride(player, NetId::NONE, -3)
}

fn street() -> (Scene, NetId, [NetId; 2]) {
    let mut s = Scene::new(Settings::default());
    for player in 1..=3 {
        s.arrival(player, 0);
        s.place_at(player, [0.0; 3]);
    }
    let car = s.ids.allocate().unwrap();
    s.command(Command::Spawn { player: 1, token: 1, netid: car, kind: KIND_VEHICLE, model: 5, pose: vehicle([1.0; 3]) });
    let peds = [2, 3].map(|token| {
        let netid = s.ids.allocate().unwrap();
        s.command(Command::Spawn { player: 1, token, netid, kind: KIND_PED, model: 7, pose: ped_pose(netid, 1, 0, s.tick, [1.0; 3]) });
        netid
    });
    s.tick_n(7);
    s.take();
    (s, car, peds)
}

fn seats(got: &[(u32, EntityMessage)], viewer: u32, car: NetId) -> Vec<(i8, NetId)> {
    let mut seats: Vec<_> = got.iter().filter_map(|(p, m)| match *m {
        EntityMessage::Seat { ped, vehicle, seat } if *p == viewer && vehicle == car => Some((seat, ped)),
        _ => None,
    }).collect();
    seats.sort();
    seats
}

fn drivers(got: &[(u32, EntityMessage)], car: NetId) -> Vec<(u32, u32)> {
    got.iter().filter_map(|(p, m)| match *m {
        EntityMessage::Driving { vehicle, epoch } if vehicle == car => Some((*p, epoch)),
        _ => None,
    }).collect()
}

#[test]
fn a_player_takes_only_the_occupied_seat_and_an_old_npc_report_cannot_retake_it() {
    for seat in [-1, 0] {
        let (mut s, car, [old, other]) = street();
        let rider = s.peds[&2];
        let seated = || Command::NpcSeat { ped: old, vehicle: car, seat };
        s.command(seated());
        s.command(Command::NpcSeat { ped: other, vehicle: car, seat: 1 });
        s.tick();
        assert_eq!(seats(&s.take(), 3, car), [(seat, old), (1, other)]);
        s.command(ride(2, car, seat));
        s.command(seated());
        s.tick();
        let got = s.take();
        let off = (3, EntityMessage::Seat { ped: old, vehicle: NetId::NONE, seat: -3 });
        let on = (3, EntityMessage::Seat { ped: rider, vehicle: car, seat });
        assert_eq!(got.iter().filter(|&&m| m == off).count(), 1);
        assert!(got.iter().position(|m| *m == off).unwrap() < got.iter().position(|m| *m == on).unwrap());
        assert_eq!(seats(&got, 3, car), [(seat, rider)]);
        s.arrival(4, 0);
        s.place_at(4, [0.0; 3]);
        s.tick_n(7);
        assert_eq!(seats(&s.take(), 4, car), [(seat, rider), (1, other)]);
    }
}

#[test]
fn a_queued_npc_seat_cannot_mask_a_change_of_driver_or_the_final_epoch() {
    let (mut s, car, [old, other]) = street();
    s.command(Command::NpcSeat { ped: old, vehicle: car, seat: -1 });
    s.command(Command::NpcSeat { ped: other, vehicle: car, seat: 0 });
    s.command(ride(2, car, -1));
    s.command(ride(2, car, -1));
    s.tick();
    let got = s.take();
    assert_eq!(seats(&got, 3, car), [(-1, s.peds[&2]), (0, other)]);
    assert_eq!(drivers(&got, car), [(2, 2)]);
    s.command(ride(2, car, -1));
    s.command(walk(2));
    s.command(ride(1, car, -1));
    s.tick();
    assert_eq!(drivers(&s.take(), car), [(1, 4)]);
    s.command(ride(1, car, -1));
    for player in [2, 3, 1] {
        s.command(Command::Instance { player, instance: 9 });
    }
    s.tick();
    let got = s.take();
    assert_eq!(drivers(&got, car), [(1, 5)]);
    assert_eq!(seats(&got, 3, car), [(-1, s.peds[&1]), (0, other)]);
}

#[test]
fn a_temporary_outage_keeps_the_other_passenger_and_departure_retires_only_when_empty() {
    let (mut s, car, [old, other]) = street();
    s.command(Command::NpcSeat { ped: old, vehicle: car, seat: -1 });
    s.command(Command::NpcSeat { ped: other, vehicle: car, seat: 1 });
    s.command(ride(2, car, -1));
    s.command(ride(3, car, 0));
    s.tick();
    s.take();
    s.lane.disconnect(1);
    s.tick_n(HZ as usize);
    s.lane.connect(1, s.credit);
    s.command(Command::Resume { player: 1 });
    s.command(Command::NpcSeat { ped: old, vehicle: car, seat: -1 });
    s.arrival(4, 0);
    s.place_at(4, [0.0; 3]);
    s.tick_n(7);
    assert_eq!(seats(&s.take(), 4, car), [(-1, s.peds[&2]), (0, s.peds[&3]), (1, other)]);
    let stale = Header { netid: car, epoch: 1, sequence: 42, tick: s.tick as u32, offset_us: 0 };
    let motion = Pose::Vehicle(VehiclePose { header: stale, ..Default::default() });
    assert_eq!(s.m.accept(1, motion, s.h()), Err(PoseError::Owner));
    // Même ordre que Handle::departure pour la population de son propriétaire initial.
    s.command(Command::RetireVehicle { netid: car });
    for netid in [old, other] {
        s.command(Command::Destroy { netid });
    }
    s.departure(1);
    s.tick();
    assert_eq!(s.m.record(car).map(|v| (v.owner, v.epoch)), Some((2, 2)));
    assert!(s.m.record(old).is_none() && s.m.record(other).is_none());
    s.departure(2);
    s.tick();
    assert_eq!(s.m.record(car).map(|v| (v.owner, v.epoch)), Some((0, 3)));
    s.command(ride(3, car, -1));
    s.tick();
    assert_eq!(s.m.record(car).map(|v| (v.owner, v.epoch)), Some((3, 4)));
    assert!(!s.take().contains(&(4, EntityMessage::Remove { netid: car })));
    s.command(walk(3));
    s.tick();
    assert_eq!(s.m.retired, [car]);
    assert_eq!(s.take().iter().filter(|&&m| m == (4, EntityMessage::Remove { netid: car })).count(), 1);
}

#[test]
fn the_seat_index_follows_changes_destruction_and_reuse_of_a_passenger_number() {
    let (mut s, car, [a, b]) = street();
    let sit = |ped, seat| Command::NpcSeat { ped, vehicle: car, seat };
    s.command(sit(a, 0));
    s.command(sit(b, 0));
    s.tick();
    assert_eq!(seats(&s.take(), 3, car), [(0, a)]);
    s.command(sit(a, 1));
    s.command(sit(b, 0));
    s.tick();
    assert_eq!(seats(&s.take(), 3, car), [(0, b), (1, a)]);
    s.command(Command::Destroy { netid: b });
    assert!(s.ids.free(b));
    let c = s.ids.allocate().unwrap();
    assert_eq!(b.index, c.index);
    assert_ne!(b.generation, c.generation);
    s.command(Command::Spawn { player: 2, token: 9, netid: c, kind: KIND_PED, model: 7, pose: ped_pose(c, 1, 0, s.tick, [1.0; 3]) });
    s.command(sit(c, 0));
    s.command(sit(b, 0));
    s.tick_n(7);
    assert_eq!(seats(&s.take(), 3, car), [(0, c)]);
    s.command(Command::Instance { player: 2, instance: 9 });
    s.tick();
    s.take();
    s.command(sit(a, 0));
    s.tick();
    assert_eq!(seats(&s.take(), 3, car), [(0, a)]);
    s.command(Command::RetireVehicle { netid: car });
    s.tick();
    assert_eq!(s.m.retired, [car], "un passant seul ne prolonge pas la vie de la voiture");
    assert!(s.take().contains(&(3, EntityMessage::Seat { ped: a, vehicle: NetId::NONE, seat: -3 })));
}

#[test]
fn a_group_switch_gets_one_seat_per_ped_and_one_final_driving_epoch() {
    for order in [[1, 2, 3], [3, 2, 1]] {
        let (mut s, car, [old, other]) = street();
        s.command(Command::NpcSeat { ped: old, vehicle: car, seat: -1 });
        s.tick();
        s.take();
        s.command(Command::NpcSeat { ped: other, vehicle: car, seat: 1 });
        s.command(ride(2, car, -1));
        for player in order {
            s.command(Command::Instance { player, instance: 9 });
        }
        s.tick();
        let got = s.take();
        assert_eq!(drivers(&got, car), [(2, 3)]);
        assert_eq!(seats(&got, 3, car), [(-1, s.peds[&2]), (1, other)]);
        assert!(!got.contains(&(3, EntityMessage::Remove { netid: car })));
        s.command(Command::Instance { player: 1, instance: 0 });
        s.tick_n(7);
        let got = s.take();
        assert!(got.contains(&(3, EntityMessage::Remove { netid: other })));
        assert!(!got.contains(&(3, EntityMessage::Remove { netid: car })));
        assert_eq!(s.m.record(car).map(|r| (r.owner, r.instance)), Some((2, 9)));
        assert_eq!(s.m.record(other).map(|r| (r.owner, r.instance)), Some((1, 0)));
        s.command(Command::Instance { player: 1, instance: 9 });
        s.tick_n(7);
        assert!(seats(&s.take(), 3, car).is_empty(), "pas de réapparition du passager de l'ancienne mission");
    }
}

/// Deux jeux peuplent les mêmes places : une seule entité par place, celle du premier ; une voiture qui roule ou une place voisine restent.
#[test]
fn one_entity_per_place_in_the_street() {
    let mut s = Scene::new(Settings::default());
    for player in 1..=2 {
        s.reads.insert(player, READS);
        s.arrival(player, 0);
        s.place_at(player, [0.0; 3]);
    }
    let ask = |s: &mut Scene, player, token, pose: Pose| {
        let netid = s.ids.allocate().unwrap();
        s.command(Command::Spawn { player, token, netid, kind: pose.kind(), model: 5, pose });
        s.tick();
        let got: Vec<_> = s.take().into_iter().filter(|(p, _)| *p == player).filter_map(|(_, m)| match m {
            EntityMessage::Spawned { token: t, netid, .. } if t == token => Some(Ok(netid)),
            EntityMessage::Taken { token: t, by } if t == token => Some(Err(by)),
            _ => None,
        }).collect();
        assert_eq!(got.len(), 1);
        got[0]
    };
    let sits = |x: f32| match ped_pose(NetId::NONE, 1, 0, 1, [x, 0.0, 0.0]) {
        Pose::Ped(p) => Pose::Ped(PedPose { gait: macca_sync::Gait::Still, velocity: [0; 3], ..p }),
        p => p,
    };
    let parked = |x: f32, speed: i16| match vehicle([x, 0.0, 0.0]) {
        Pose::Vehicle(v) => Pose::Vehicle(macca_sync::VehiclePose { velocity: [speed, 0, 0], flags: 0, ..v }),
        p => p,
    };
    let person = ask(&mut s, 1, 1, sits(10.0)).unwrap();
    let car = ask(&mut s, 1, 2, parked(20.0, 0)).unwrap();
    assert_eq!(ask(&mut s, 2, 1, sits(10.1)), Err(person));
    assert_eq!(ask(&mut s, 2, 2, parked(20.8, 0)), Err(car));
    assert!(ask(&mut s, 2, 3, sits(11.3)).is_ok(), "la serviette d'à côté");
    assert!(ask(&mut s, 2, 4, parked(20.0, 900)).is_ok(), "elle passe devant la voiture garée");
    assert!(ask(&mut s, 1, 5, sits(10.0)).is_ok(), "les siennes, il les connaît");
    // Un programme d'avant ne sait pas s'effacer : il garde la sienne.
    s.reads.insert(2, macca_sync::READS_SCENE - 1);
    s.place_at(2, [0.5, 0.0, 0.0]);
    s.tick();
    s.take();
    assert!(ask(&mut s, 2, 6, sits(10.1)).is_ok());
}

/// La population d'un joueur qui part passe au plus proche qui la voit ; seul, elle part avec lui.
#[test]
fn the_nearest_witness_inherits_the_street_of_a_departing_player() {
    for heirs in [true, false] {
        let mut s = Scene::new(Settings::default());
        for player in 1..=3 {
            s.reads.insert(player, READS);
            s.arrival(player, 0);
        }
        s.place_at(1, [0.0; 3]);
        s.place_at(2, if heirs { [20.0, 0.0, 0.0] } else { [900.0, 0.0, 0.0] });
        s.place_at(3, if heirs { [60.0, 0.0, 0.0] } else { [950.0, 0.0, 0.0] });
        let person = s.ids.allocate().unwrap();
        let car = s.ids.allocate().unwrap();
        s.command(Command::Spawn { player: 1, token: 1, netid: person, kind: KIND_PED, model: 7, pose: ped_pose(person, 1, 0, s.tick, [10.0, 0.0, 0.0]) });
        s.command(Command::Spawn { player: 1, token: 2, netid: car, kind: KIND_VEHICLE, model: 5, pose: vehicle([12.0, 0.0, 0.0]) });
        s.tick_n(8);
        s.take();
        s.command(Command::Departure { player: 1 });
        s.tick();
        let got = s.take();
        let owned: Vec<_> = got.iter().filter_map(|(p, m)| match *m {
            EntityMessage::Ownership { netid, owner, .. } if owner == *p => Some((*p, netid)),
            _ => None,
        }).collect();
        if heirs {
            assert_eq!(owned, [(2, person), (2, car)], "le plus proche des deux témoins");
            assert_eq!(s.m.record(person).map(|f| f.owner), Some(2));
            assert_eq!(s.m.handed, [(person, 2), (car, 2)]);
            assert!(s.m.retired.is_empty());
        } else {
            assert!(owned.is_empty());
            assert!(s.m.record(person).is_none(), "personne ne la voit : elle part");
            assert!(s.m.retired.contains(&person));
        }
    }
}
