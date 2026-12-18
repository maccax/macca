//! Une voiture de population, deux passants, le propriétaire initial (qui fournit la zone), un autre joueur et un témoin ; puis les zones
//! de la population : un fournisseur par zone, ses entités vues seulement de sa zone, les passations quand les zones changent.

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
    // Placés : le joueur 1 fournit la zone, les deux autres la reçoivent de lui.
    s.tick();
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
    s.command(Command::Spawn { player: 1, token: 9, netid: c, kind: KIND_PED, model: 7, pose: ped_pose(c, 1, 0, s.tick, [1.0; 3]) });
    s.command(sit(c, 0));
    s.command(sit(b, 0));
    s.tick_n(7);
    assert_eq!(seats(&s.take(), 3, car), [(0, c)]);
    s.command(Command::Destroy { netid: c });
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

/// Un héritier qui rend une entité la retire pour tous : plus aucun mandat ne part, ni vers lui ni vers l'ancien propriétaire (le
/// ping-pong du 17/12/2026).
#[test]
fn an_heir_that_gives_an_entity_back_retires_it_for_everyone() {
    let mut s = Scene::new(Settings::default());
    for player in 1..=3 {
        s.reads.insert(player, READS_AREAS);
        s.arrival(player, 0);
        s.place_at(player, [player as f32 * 10.0, 0.0, 0.0]);
    }
    s.tick();
    let person = s.ids.allocate().unwrap();
    let car = s.ids.allocate().unwrap();
    s.command(Command::Spawn { player: 1, token: 1, netid: person, kind: KIND_PED, model: 7, pose: ped_pose(person, 1, 0, s.tick, [12.0, 0.0, 0.0]) });
    s.command(Command::Spawn { player: 1, token: 2, netid: car, kind: KIND_VEHICLE, model: 5, pose: vehicle([14.0, 0.0, 0.0]) });
    s.tick_n(8);
    s.take();
    s.command(Command::Departure { player: 1 });
    s.tick();
    let owners = |got: &[(u32, EntityMessage)]| got.iter().filter(|(_, m)| matches!(m, EntityMessage::Ownership { .. })).count();
    assert_eq!(owners(&s.take()), 2, "un mandat par entité, au nouveau fournisseur");
    for netid in [person, car] {
        s.command(Command::Despawn { player: 2, netid });
    }
    s.tick_n(8);
    let got = s.take();
    assert_eq!(owners(&got), 0, "rendues, jamais redonnées");
    assert!(s.m.record(person).is_none() && s.m.record(car).is_none());
    assert!(s.m.retired.contains(&person) && s.m.retired.contains(&car));
    assert!(got.contains(&(3, EntityMessage::Remove { netid: person })));
    // Un `Despawn` pour l'entité d'un autre ne fait rien.
    let other = s.ids.allocate().unwrap();
    s.command(Command::Spawn { player: 2, token: 3, netid: other, kind: KIND_PED, model: 7, pose: ped_pose(other, 1, 0, s.tick, [30.0, 0.0, 0.0]) });
    s.command(Command::Despawn { player: 3, netid: other });
    assert!(s.m.record(other).is_some());
}

/// La population d'un fournisseur qui part passe au nouveau fournisseur le plus proche qui la voit (il en avait la copie) ; personne :
/// elle part avec lui.
#[test]
fn the_nearest_witness_inherits_the_street_of_a_departing_player() {
    for heirs in [true, false] {
        let mut s = Scene::new(Settings::default());
        for player in 1..=3 {
            s.reads.insert(player, READS_AREAS);
            s.arrival(player, 0);
        }
        s.place_at(1, [0.0; 3]);
        s.place_at(2, if heirs { [20.0, 0.0, 0.0] } else { [900.0, 0.0, 0.0] });
        s.place_at(3, if heirs { [60.0, 0.0, 0.0] } else { [950.0, 0.0, 0.0] });
        s.tick();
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
            assert_eq!(owned, [(2, person), (2, car)], "le plus proche des deux témoins, devenu fournisseur");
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

/// Les sources dites à un joueur : (personnage, celui de son fournisseur).
fn sources(got: &[(u32, EntityMessage)], viewer: u32) -> Vec<(NetId, NetId)> {
    got.iter().filter_map(|(p, m)| match *m {
        EntityMessage::Source { ped, provider } if *p == viewer => Some((ped, provider)),
        _ => None,
    }).collect()
}

/// Un passant demandé par ce joueur : son numéro s'il est accepté.
fn spawn_ped(s: &mut Scene, player: u32, x: f32) -> Option<NetId> {
    let netid = s.ids.allocate().unwrap();
    s.command(Command::Spawn { player, token: netid.index, netid, kind: KIND_PED, model: 7, pose: ped_pose(netid, 1, 0, s.tick, [x, 0.0, 0.0]) });
    let accepted = s.take().iter().any(|(p, m)| *p == player && matches!(m, EntityMessage::Spawned { netid: n, .. } if *n == netid));
    if !accepted {
        assert!(s.m.retired.contains(&netid), "refusé : son numéro est rendu");
    }
    accepted.then_some(netid)
}

/// Un fournisseur par zone : seul lui fait vivre la population, et seuls ceux qui la reçoivent de lui la voient.
#[test]
fn only_the_provider_runs_the_population_of_its_area() {
    let mut s = Scene::new(Settings::default());
    for (player, x) in [(1, 0.0), (2, 50.0), (3, 120.0)] {
        s.reads.insert(player, READS_AREAS);
        s.arrival(player, 0);
        s.place_at(player, [x, 0.0, 0.0]);
    }
    s.tick();
    let (a, b, c) = (s.peds[&1], s.peds[&2], s.peds[&3]);
    let told = s.take();
    // Le 1 fournit ; le 2 est à 50 m de lui ; le 3, à 120 m, fournit la sienne. Chacun connaît la source de tous.
    for viewer in 1..=3 {
        let mut got = sources(&told, viewer);
        got.sort();
        got.dedup();
        assert_eq!(got, [(a, a), (b, a), (c, c)], "joueur {viewer}");
    }
    assert!(spawn_ped(&mut s, 2, 50.0).is_none(), "le 2 reçoit la population du 1 : il n'en fait pas vivre");
    let mine = spawn_ped(&mut s, 1, 30.0).unwrap();
    let theirs = spawn_ped(&mut s, 3, 110.0).unwrap();
    s.tick_n(7);
    assert!(s.visible(2).contains(&mine) && !s.visible(2).contains(&theirs), "le 2 ne voit que celle du 1");
    assert!(!s.visible(3).contains(&mine), "un fournisseur ne voit pas la population d'un autre");
    assert!(!s.visible(1).contains(&theirs) && !s.visible(1).contains(&mine));
    // Les joueurs se voient tous, eux.
    assert!(s.visible(2).contains(&c) && s.visible(3).contains(&b));
}

/// `population_mode local` : chacun la sienne, aucun `Spawn` accepté, aucune source dite.
#[test]
fn a_local_population_is_never_shared() {
    let mut s = Scene::new(Settings { population: crate::PopulationMode::Local, ..Settings::default() });
    for player in 1..=2 {
        s.reads.insert(player, READS_AREAS);
        s.arrival(player, 0);
        s.place_at(player, [0.0; 3]);
    }
    s.tick_n(7);
    assert!(sources(&s.take(), 1).is_empty());
    assert!(spawn_ped(&mut s, 1, 1.0).is_none());
    assert!(spawn_ped(&mut s, 2, 1.0).is_none());
}

/// Un client d'avant (sans `READS_AREAS`) entre dans les zones sans le savoir : il fournit s'il est le premier, et ne reçoit ni `Source`
/// ni `Release`.
#[test]
fn an_older_client_is_placed_but_told_nothing() {
    let mut s = Scene::new(Settings::default());
    s.arrival(1, 0);
    s.reads.insert(2, READS_AREAS);
    s.arrival(2, 0);
    for player in 1..=2 {
        s.place_at(player, [0.0; 3]);
    }
    s.tick();
    let got = s.take();
    assert!(sources(&got, 1).is_empty());
    assert_eq!(sources(&got, 2), [(s.peds[&1], s.peds[&1]), (s.peds[&2], s.peds[&1])]);
    assert!(spawn_ped(&mut s, 1, 1.0).is_some(), "le premier fournit");
}

/// Un suiveur qui part au-delà de 160 m fournit sa zone : ce qu'il voyait près de lui de son ancien fournisseur devient à lui, sans
/// disparaître (il en a la copie) ; l'ancien fournisseur cesse de le publier ; le reste lui reste.
#[test]
fn a_follower_leaving_the_area_takes_the_street_it_sees() {
    let mut s = Scene::new(Settings { areas: crate::AreaSettings { dwell_us: 0, ..Default::default() }, ..Settings::default() });
    for (player, x) in [(1, 0.0), (2, 90.0), (3, 30.0)] {
        s.reads.insert(player, READS_AREAS);
        s.arrival(player, 0);
        s.place_at(player, [x, 0.0, 0.0]);
    }
    s.tick();
    let near_one = spawn_ped(&mut s, 1, 10.0).unwrap();
    let near_two = spawn_ped(&mut s, 1, 170.0).unwrap();
    let near_three = spawn_ped(&mut s, 1, 40.0).unwrap();
    s.tick_n(7);
    s.take();
    assert!(s.visible(2).contains(&near_two));
    // Le 2 s'éloigne à 180 m du 1 : il fournit.
    s.place_at(2, [180.0, 0.0, 0.0]);
    s.tick_n(7);
    let got = s.take();
    let (one, two) = (s.peds[&1], s.peds[&2]);
    assert!(sources(&got, 3).contains(&(two, two)));
    assert!(got.iter().any(|(p, m)| *p == 2 && matches!(m, EntityMessage::Ownership { netid, owner: 2, .. } if *netid == near_two)));
    assert!(got.contains(&(1, EntityMessage::Release { netid: near_two })));
    assert_eq!(s.m.record(near_two).map(|f| f.owner), Some(2));
    assert!(s.m.handed.contains(&(near_two, 2)));
    // Celles du 1 et du 3 restent au 1 ; le 3 le suit encore.
    for kept in [near_one, near_three] {
        assert_eq!(s.m.record(kept).map(|f| f.owner), Some(1));
    }
    assert!(sources(&got, 3).iter().all(|&(ped, _)| ped != s.peds[&3]), "le 3 n'a pas changé de source");
    assert!(!got.iter().any(|(_, m)| matches!(m, EntityMessage::Source { ped, .. } if *ped == one)));
}

/// Deux fournisseurs qui se rejoignent n'en font plus qu'un, celui qui était là : la population de celui qui est venu part (personne d'autre
/// ne la voyait), et il reçoit celle de l'autre.
#[test]
fn two_providers_meeting_keep_the_street_of_the_one_that_was_there() {
    let mut s = Scene::new(Settings { areas: crate::AreaSettings { dwell_us: 0, ..Default::default() }, ..Settings::default() });
    for (player, x) in [(1, 0.0), (2, 600.0)] {
        s.reads.insert(player, READS_AREAS);
        s.arrival(player, 0);
        s.place_at(player, [x, 0.0, 0.0]);
    }
    s.tick();
    let here = spawn_ped(&mut s, 1, 5.0).unwrap();
    let came = spawn_ped(&mut s, 2, 590.0).unwrap();
    s.tick_n(7);
    s.take();
    // Le 2 arrive en courant près du 1.
    s.place_at(2, [40.0, 0.0, 0.0]);
    s.tick_n(7);
    let got = s.take();
    assert!(sources(&got, 2).contains(&(s.peds[&2], s.peds[&1])));
    assert!(s.m.record(came).is_none() && s.m.retired.contains(&came), "personne d'autre ne la voyait : elle part");
    assert!(!got.iter().any(|(_, m)| matches!(m, EntityMessage::Ownership { netid, .. } if *netid == came)));
    assert!(s.visible(2).contains(&here), "il voit celle du 1 : {:?}, {:?}", s.visible(2), s.m.record(here));
    assert!(spawn_ped(&mut s, 2, 40.0).is_none());
}

/// Après une reprise, le joueur reçoit de nouveau les sources de tous.
#[test]
fn a_resumed_player_is_told_every_source_again() {
    let mut s = Scene::new(Settings::default());
    for player in 1..=2 {
        s.reads.insert(player, READS_AREAS);
        s.arrival(player, 0);
        s.place_at(player, [0.0; 3]);
    }
    s.tick_n(7);
    s.take();
    s.command(Command::Resume { player: 2 });
    s.tick_n(7);
    let mut got = sources(&s.take(), 2);
    got.sort();
    assert_eq!(got, [(s.peds[&1], s.peds[&1]), (s.peds[&2], s.peds[&1])]);
}

/// Le joueur d'essai du serveur (ses poses ne passent pas par la voie rapide) ne fait vivre aucune population : il n'entre pas dans
/// les zones, et un vrai joueur près de lui fournit la sienne.
#[test]
fn the_server_test_player_never_provides() {
    let mut s = Scene::new(Settings::default());
    let robot = s.arrival(1, 0);
    s.command(Command::Pose { player: 1, pose: ped_pose(robot, 1, 1, s.tick, [0.0; 3]) });
    s.reads.insert(2, READS_AREAS);
    s.arrival(2, 0);
    s.place_at(2, [5.0, 0.0, 0.0]);
    s.tick_n(7);
    let got = s.take();
    assert_eq!(sources(&got, 2), [(s.peds[&2], s.peds[&2])], "le vrai joueur fournit, seul dans sa zone");
    assert!(spawn_ped(&mut s, 1, 1.0).is_none());
    assert!(spawn_ped(&mut s, 2, 4.0).is_some());
}
