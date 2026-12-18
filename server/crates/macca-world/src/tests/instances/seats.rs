//! Le conducteur, son passager, un témoin et un joueur dans l'autre mission.

use super::*;

fn car_scene() -> (Scene, NetId) {
    let mut s = Scene::new(Settings::default());
    for player in 1..=4 {
        s.arrival(player, if player == 4 { 9 } else { 0 });
        s.reads.insert(player, READS);
        s.place_at(player, [0.0; 3]);
    }
    s.tick();
    let car = s.ids.allocate().unwrap();
    s.command(Command::Drive { player: 1, vehicle: car, model: 9, seat: -1, pose: Some(vehicle([1.0; 3])) });
    s.tick_n(7);
    s.take();
    (s, car)
}

fn sit(player: u32, vehicle: NetId, seat: i8) -> Command {
    Command::Drive { player, vehicle, seat, model: 0, pose: None }
}

fn leave(player: u32) -> Command {
    sit(player, NetId::NONE, -3)
}

/// L'intention de prendre le volant d'un autre joueur, sans laquelle sa place est ignorée (`READS_RIDE`).
fn board_take(player: u32, vehicle: NetId) -> Command {
    Command::Board { player, vehicle, seat: -1, take: true }
}

fn move_to(s: &mut Scene, players: &[u32], instance: u32) {
    for &player in players {
        s.command(Command::Instance { player, instance });
    }
}

fn npc(s: &mut Scene) -> NetId {
    let ped = s.ids.allocate().unwrap();
    // Un passant au joueur 2, sans les règles de la population (le joueur 1 fournit cette zone).
    s.command(Command::Create { netid: ped, kind: KIND_PED, model: 3, owner: 2, instance: 0, pose: Some(ped_pose(ped, 1, 0, s.tick, [1.0; 3])) });
    s.tick_n(7);
    s.take();
    ped
}

#[test]
fn a_group_keeps_its_car_and_replaces_only_its_ped_copies() {
    for order in [[1, 2, 3], [3, 2, 1]] {
        let (mut s, car) = car_scene();
        let (driver, rider, standing) = (s.peds[&1], s.peds[&2], s.peds[&3]);
        s.command(sit(2, car, 0));
        s.command(Command::Aboard { player: 3, vehicle: car });
        s.command(Command::RetireVehicle { netid: car });
        let body = Body { time_ms: (s.h().us / 1000) as u32, frame: macca_sync::Frame::World, root: [0; 3], turns: [1; BODY_BONES], grip: None };
        let mut batch = Vec::new();
        write_bodies(0, [(driver, &body)].into_iter(), BATCH_MAX, &mut batch);
        s.lane.deliver(1, batch);
        s.tick();
        assert!(s.lane.take_sent(2).iter().any(|b| b[0] == VERSION_BODY));
        s.take();
        let held = macca_sync::Held::from_slice(&[macca_sync::HeldItem { model: 5, ..Default::default() }]);
        s.command(Command::Held { player: 1, held });
        s.command(Command::Act { player: 1, act: macca_sync::acts::phone(Some(9)) });
        move_to(&mut s, &order, 9);
        s.tick_n(7);
        let got = s.take();
        assert_eq!(s.m.record(car).map(|v| (v.owner, v.instance)), Some((1, 9)));
        assert!(!got.iter().any(|(p, m)| *p <= 3 && matches!(m, EntityMessage::Remove { .. } | EntityMessage::Create { kind: KIND_VEHICLE, .. } | EntityMessage::Seat { seat: -3, .. })));
        assert_eq!(got.iter().filter(|(p, m)| *p == 2 && matches!(m, EntityMessage::Create { netid, instance: 9, epoch: 2, .. } if *netid == driver)).count(), 1);
        assert!(!got.iter().any(|(_, m)| matches!(m, EntityMessage::Act { ped, .. } if *ped == driver)));
        let created = got.iter().position(|(p, m)| *p == 2 && matches!(m, EntityMessage::Create { netid, .. } if *netid == driver)).unwrap();
        let replay = (2, EntityMessage::Held { ped: driver, held });
        assert!(!got[..created].contains(&replay));
        assert!(got[created + 1..].contains(&replay));
        assert!(!s.lane.take_sent(2).iter().any(|b| b[0] == VERSION_BODY));
        for observer in [1, 4] {
            assert!(got.contains(&(observer, EntityMessage::Seat { ped: rider, vehicle: car, seat: 0 })));
            assert!(got.contains(&(observer, EntityMessage::Aboard { ped: standing, vehicle: car })));
        }
        assert!(got.contains(&(2, EntityMessage::Player { ped: driver, player: 1 })));
        assert!(got.contains(&(2, EntityMessage::Seat { ped: driver, vehicle: car, seat: -1 })));
        s.command(leave(1));
        s.tick();
        assert!(s.m.record(car).is_some());
        s.command(leave(2));
        s.tick();
        assert_eq!(s.m.retired, [car]);
    }
}

#[test]
fn a_passenger_left_behind_is_released_before_its_vehicle_disappears() {
    let (mut s, car) = car_scene();
    let passenger = s.peds[&2];
    s.command(sit(2, car, 0));
    s.take();
    move_to(&mut s, &[1], 9);
    s.tick();
    let got = s.take();
    let off = got.iter().position(|m| *m == (2, EntityMessage::Seat { ped: passenger, vehicle: car, seat: -3 })).unwrap();
    let gone = got.iter().position(|m| *m == (2, EntityMessage::Remove { netid: car })).unwrap();
    assert!(off < gone);
    assert!(got.contains(&(3, EntityMessage::Seat { ped: passenger, vehicle: NetId::NONE, seat: -3 })));
    s.command(sit(4, car, 0));
    assert!(s.take().contains(&(1, EntityMessage::Seat { ped: s.peds[&4], vehicle: car, seat: 0 })));
}

#[test]
fn a_parked_vehicle_is_retired_when_the_last_passenger_changes_instance() {
    let (mut s, car) = car_scene();
    s.command(sit(2, car, 0));
    s.command(leave(1));
    s.command(Command::RetireVehicle { netid: car });
    s.tick();
    assert_eq!(s.m.record(car).map(|v| v.owner), Some(0));
    move_to(&mut s, &[2], 9);
    s.tick_n(7);
    assert_eq!(s.m.retired, [car]);
    assert!(s.m.record(car).is_none());
    let got = s.take();
    assert!(!got.contains(&(4, EntityMessage::Seat { ped: s.peds[&2], vehicle: car, seat: 0 })));
}

#[test]
fn a_pending_claim_survives_only_a_group_transfer() {
    for movers in [&[1][..], &[2], &[1, 2], &[2, 1]] {
        let (mut s, car) = car_scene();
        s.command(board_take(2, car));
        s.command(sit(2, car, -1));
        move_to(&mut s, movers, 9);
        s.tick();
        let refusal = (2, EntityMessage::Seat { ped: s.peds[&2], vehicle: car, seat: -3 });
        assert_eq!(s.take().contains(&refusal), movers.len() == 1);
        if movers.len() == 1 {
            move_to(&mut s, movers, 0);
        }
        s.command(leave(1));
        s.tick();
        assert_eq!(s.m.record(car).unwrap().owner, if movers.len() == 2 { 2 } else { 0 });
    }
}

#[test]
fn repeating_a_seat_between_two_moves_does_not_eject_the_passenger_or_cancel_its_claim() {
    for seat in [0, -1] {
        let (mut s, car) = car_scene();
        if seat == -1 {
            s.command(board_take(2, car));
        }
        s.command(sit(2, car, seat));
        s.take();
        move_to(&mut s, &[2], 9);
        s.command(sit(2, car, seat));
        move_to(&mut s, &[1], 9);
        s.tick();
        let refusal = (2, EntityMessage::Seat { ped: s.peds[&2], vehicle: car, seat: -3 });
        assert!(!s.take().contains(&refusal));
        s.command(leave(1));
        s.tick();
        assert_eq!(s.m.record(car).unwrap().owner, if seat == -1 { 2 } else { 0 });
    }
}

#[test]
fn a_car_retired_during_a_move_has_no_pending_authority_or_standing_passenger() {
    let (mut s, car) = car_scene();
    s.command(Command::Aboard { player: 2, vehicle: car });
    s.take();
    move_to(&mut s, &[1, 2], 9);
    s.command(Command::RetireVehicle { netid: car });
    s.command(leave(1));
    s.tick_n(7);
    assert_eq!(s.m.retired, [car]);
    assert!(!s.take().iter().any(|(_, m)| matches!(m,
        EntityMessage::Ownership { netid, .. } | EntityMessage::Aboard { vehicle: netid, .. } if *netid == car)));
}

#[test]
fn foreign_or_missing_vehicle_links_never_reach_a_witness() {
    let (mut s, car) = car_scene();
    let ped = npc(&mut s);
    move_to(&mut s, &[1], 9);
    s.tick_n(7);
    s.take();
    for vehicle in [car, s.peds[&3], NetId { index: 900, generation: 22 }] {
        s.command(Command::Board { player: 2, vehicle, seat: 0, take: false });
        s.command(Command::Aboard { player: 2, vehicle });
        s.command(Command::NpcSeat { ped, vehicle, seat: 1 });
    }
    assert!(s.take().is_empty());
}

#[test]
fn a_destroyed_or_departed_vehicle_clears_npc_and_standing_references() {
    for destroyed in [true, false] {
        let (mut s, car) = car_scene();
        let ped = npc(&mut s);
        s.command(Command::NpcSeat { ped, vehicle: car, seat: 1 });
        s.command(Command::Aboard { player: 2, vehicle: car });
        s.take();
        if destroyed {
            s.command(Command::Destroy { netid: car });
        } else {
            move_to(&mut s, &[1], 9);
        }
        s.tick();
        let got = s.take();
        assert!(got.contains(&(3, EntityMessage::Seat { ped, vehicle: NetId::NONE, seat: -3 })));
        assert!(got.contains(&(3, EntityMessage::Aboard { ped: s.peds[&2], vehicle: NetId::NONE })));
        move_to(&mut s, &[4], 0);
        s.tick_n(7);
        assert!(!s.take().iter().any(|(p, m)| *p == 4 && matches!(m, EntityMessage::Seat { vehicle, .. } | EntityMessage::Aboard { vehicle, .. } if *vehicle == car)));
    }
}

#[test]
fn a_departing_witness_does_not_receive_queued_vehicle_announcements() {
    let (mut s, car) = car_scene();
    s.command(Command::Board { player: 2, vehicle: car, seat: 0, take: false });
    s.command(Command::Aboard { player: 2, vehicle: car });
    s.command(sit(2, car, 0));
    s.command(Command::VehicleWear { player: 1, vehicle: car, wear: Default::default() });
    move_to(&mut s, &[3], 9);
    s.tick();
    assert!(!s.take().iter().any(|(p, m)| *p == 3 && matches!(m,
        EntityMessage::Seat { .. } | EntityMessage::Aboard { .. } | EntityMessage::Board { .. } | EntityMessage::VehicleWear { .. })));
}

#[test]
fn a_former_driver_loses_its_grace_period_on_departure() {
    let (mut s, car) = car_scene();
    s.command(leave(1));
    s.tick_n(7);
    s.take();
    for instance in [9, 0] {
        move_to(&mut s, &[1], instance);
        s.tick_n(7);
        s.take();
        let look = macca_sync::VehicleLook { seed: instance as u16, dirt: 17, parts: 0, recipe: macca_sync::VehicleLook::EMPTY_RECIPE };
        s.command(Command::VehicleLook { player: 1, vehicle: car, look });
        assert!(s.take().is_empty());
    }
}
