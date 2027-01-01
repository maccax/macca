//! Les places des véhicules entre joueurs qui lisent `READS_RIDE` (17/12/2026) : l'intention de prendre la place d'un joueur,
//! la place gardée du passager, le changement de place, le passant délogé chez son propriétaire, ce que le serveur permet.

use super::*;
use macca_sync::{READS_RIDE, rules};

/// Le joueur 1 conduit ; 2 et 3 à côté. Tous lisent `READS_RIDE`.
fn street(carjack: bool) -> (Scene, NetId) {
    let mut s = Scene::new(Settings { carjack, ..Settings::default() });
    for player in 1..=3 {
        s.arrival(player, 0);
        s.reads.insert(player, READS_RIDE);
        s.place_at(player, [player as f32, 0.0, 0.0]);
    }
    s.tick_n(2);
    let car = s.ids.allocate().unwrap();
    s.command(Command::Drive { player: 1, vehicle: car, model: 9, seat: -1, pose: Some(vehicle([1.0, 0.0, 0.0])) });
    s.tick_n(7);
    s.take();
    (s, car)
}

fn sit(player: u32, vehicle: NetId, seat: i8) -> Command {
    Command::Drive { player, vehicle, model: 0, seat, pose: None }
}

fn board(player: u32, vehicle: NetId, seat: i8, take: bool) -> Command {
    Command::Board { player, vehicle, seat, take }
}

fn driving(got: &[(u32, EntityMessage)], player: u32, car: NetId) -> bool {
    got.iter().any(|(p, m)| *p == player && matches!(m, EntityMessage::Driving { vehicle, .. } if *vehicle == car))
}

#[test]
fn a_seat_held_by_a_player_is_boarded_only_with_the_will_to_take_it() {
    for carjack in [true, false] {
        let (mut s, car) = street(carjack);
        let b = s.peds[&2];
        // Sans l'intention (le jeu du passager visait le volant de lui-même) : le conducteur n'en sait rien.
        s.command(board(2, car, -1, false));
        assert!(!s.take().iter().any(|(_, m)| matches!(m, EntityMessage::Board { .. })));
        // Avec elle : relayée seulement là où la place se prend, et toujours sans l'intention (le type d'avant).
        s.command(board(2, car, -1, true));
        assert_eq!(s.take().contains(&(1, EntityMessage::Board { ped: b, vehicle: car, seat: -1, take: false })), carjack);
        // Une place libre : relayée, avec ou sans intention.
        s.command(board(2, car, 0, false));
        assert!(s.take().contains(&(1, EntityMessage::Board { ped: b, vehicle: car, seat: 0, take: false })));
    }
}

/// La partie du 17/12 : assis à côté, le jeu du passager le mettait au volant. Le serveur ne le donne pas sans intention : la
/// place du passager lui est redite, le conducteur garde son volant.
#[test]
fn a_passenger_moved_to_the_wheel_keeps_his_seat_and_the_driver_his_wheel() {
    let (mut s, car) = street(true);
    let b = s.peds[&2];
    s.command(sit(2, car, 0));
    s.take();
    s.command(sit(2, car, -1));
    s.tick_n(10 * HZ as usize);
    let got = s.take();
    assert!(got.contains(&(2, EntityMessage::Seat { ped: b, vehicle: car, seat: 0 })), "{got:?}");
    assert!(!driving(&got, 2, car));
    assert!(!got.iter().any(|(_, m)| matches!(m, EntityMessage::Seat { ped, seat: -1, .. } | EntityMessage::Seat { ped, seat: -3, .. } if *ped == b)));
    assert_eq!(s.m.record(car).map(|f| f.owner), Some(1));
}

#[test]
fn a_seat_change_is_seen_by_all_or_sent_back_to_its_player() {
    let (mut s, car) = street(true);
    let b = s.peds[&2];
    s.command(sit(2, car, 0));
    s.command(sit(3, car, 1));
    s.take();
    // Une place libre : tous la voient.
    s.command(sit(2, car, 2));
    let got = s.take();
    for viewer in [1, 3] {
        assert!(got.contains(&(viewer, EntityMessage::Seat { ped: b, vehicle: car, seat: 2 })), "{got:?}");
    }
    // Celle d'un autre joueur : il revient à la sienne, personne d'autre n'en sait rien.
    s.command(sit(2, car, 1));
    assert_eq!(s.take(), [(2, EntityMessage::Seat { ped: b, vehicle: car, seat: 2 })]);
    // Le volant que son conducteur vient de laisser : il le prend, et simule la voiture.
    s.command(sit(1, NetId::NONE, -3));
    s.take();
    s.command(sit(2, car, -1));
    let got = s.take();
    assert!(driving(&got, 2, car), "{got:?}");
    assert!(got.contains(&(3, EntityMessage::Seat { ped: b, vehicle: car, seat: -1 })));
}

#[test]
fn a_take_waits_for_the_driver_and_its_intention_expires() {
    let (mut s, car) = street(true);
    s.command(board(2, car, -1, true));
    s.command(sit(2, car, -1));
    s.take();
    s.tick_n(HZ as usize);
    assert!(!driving(&s.take(), 2, car), "il attend que le conducteur sorte");
    s.command(sit(1, NetId::NONE, -3));
    s.tick_n(2);
    assert!(driving(&s.take(), 2, car));
    // Trop tard : l'intention ne vaut plus, la place est refusée.
    let (mut s, car) = street(true);
    let b = s.peds[&2];
    s.command(board(2, car, -1, true));
    s.tick_n(16 * HZ as usize);
    s.take();
    s.command(sit(2, car, -1));
    assert_eq!(s.take(), [(2, EntityMessage::Seat { ped: b, vehicle: car, seat: -3 })]);
    // Là où les places ne se prennent pas : refusée même avec l'intention.
    let (mut s, car) = street(false);
    let b = s.peds[&2];
    s.command(board(2, car, -1, true));
    s.command(sit(2, car, -1));
    assert_eq!(s.take(), [(2, EntityMessage::Seat { ped: b, vehicle: car, seat: -3 })]);
}

/// Le passant que j'ai sorti de sa voiture restait dedans chez son propriétaire (partie du 17/12) : il est prévenu. Son
/// propriétaire est le fournisseur de la zone (le joueur 1, premier arrivé) : lui seul fait naître la population.
#[test]
fn a_dislodged_npc_is_evicted_at_its_owner_only() {
    let (mut s, _) = street(true);
    let c = s.peds[&3];
    let car = s.ids.allocate().unwrap();
    s.command(Command::Spawn { player: 1, token: 1, netid: car, kind: KIND_VEHICLE, model: 5, pose: vehicle([6.0, 4.0, 0.0]) });
    let npc = s.ids.allocate().unwrap();
    s.command(Command::Spawn { player: 1, token: 2, netid: npc, kind: KIND_PED, model: 7, pose: ped_pose(npc, 1, 0, s.tick, [6.0, 4.0, 0.0]) });
    s.tick_n(7);
    s.command(Command::NpcSeat { ped: npc, vehicle: car, seat: -1 });
    s.take();
    s.command(sit(3, car, -1));
    let got = s.take();
    assert!(got.contains(&(1, EntityMessage::Evict { ped: npc, vehicle: car, seat: -1, by: c })), "{got:?}");
    assert!(got.contains(&(2, EntityMessage::Seat { ped: npc, vehicle: NetId::NONE, seat: -3 })));
    assert!(!got.iter().any(|(p, m)| *p != 1 && matches!(m, EntityMessage::Evict { .. })));
    assert!(driving(&got, 3, car));
    // Un propriétaire d'avant ne le lit pas : rien ne lui part (le passant est bien né, sinon l'essai ne dirait rien).
    let (mut s, _) = street(true);
    s.reads.insert(1, READS_RIDE - 1);
    // Son niveau part avec sa pose suivante.
    s.place_at(1, [1.0, 0.0, 0.0]);
    s.tick();
    let car = s.ids.allocate().unwrap();
    s.command(Command::Spawn { player: 1, token: 1, netid: car, kind: KIND_VEHICLE, model: 5, pose: vehicle([6.0, 4.0, 0.0]) });
    let npc = s.ids.allocate().unwrap();
    s.command(Command::Spawn { player: 1, token: 2, netid: npc, kind: KIND_PED, model: 7, pose: ped_pose(npc, 1, 0, s.tick, [6.0, 4.0, 0.0]) });
    s.tick_n(7);
    assert!(s.m.record(npc).is_some(), "le passant du fournisseur est né");
    s.command(Command::NpcSeat { ped: npc, vehicle: car, seat: -1 });
    s.take();
    s.command(sit(3, car, -1));
    assert!(!s.take().iter().any(|(_, m)| matches!(m, EntityMessage::Evict { .. })));
}

#[test]
fn the_rules_are_told_once_to_each_reader_and_again_on_resume() {
    for carjack in [true, false] {
        let mut s = Scene::new(Settings { carjack, push_vehicles: false, ..Settings::default() });
        s.arrival(1, 0);
        s.arrival(2, 0);
        s.reads.insert(1, READS_RIDE);
        s.place_at(1, [0.0; 3]);
        s.place_at(2, [1.0, 0.0, 0.0]);
        s.tick_n(3);
        let flags = if carjack { rules::CARJACK } else { 0 };
        let rules = |got: &[(u32, EntityMessage)], player: u32| got.iter().filter(|m| **m == (player, EntityMessage::Rules { flags })).count();
        let got = s.take();
        assert_eq!((rules(&got, 1), rules(&got, 2)), (1, 0), "une fois, et jamais à un lecteur d'avant");
        s.command(Command::Resume { player: 1 });
        s.tick();
        assert_eq!(rules(&s.take(), 1), 1);
    }
}
