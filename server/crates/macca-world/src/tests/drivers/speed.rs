//! Le personnage qui tient le volant ne marche pas à 300 km/h.
use super::*;
use crate::SpeedCheck;

fn road(check: SpeedCheck) -> (Scene, NetId) {
    let mut s = Scene::new(Settings { speed_check: check, ..Settings::default() });
    for p in 1..=3 {
        s.arrival(p, 0);
        s.reads.insert(p, READS);
        s.place_at(p, [if p == 2 { -8.333 } else { 0.0 }, 0.0, 30.0]);
    }
    let car = s.ids.allocate().unwrap();
    s.command(Command::Drive { player: 1, vehicle: car, model: 7, seat: -1, pose: Some(vehicle([0.0, 0.0, 30.0])) });
    s.command(sit(2, car, 0));
    s.tick_n(7);
    s.take();
    let first = engine(&s, car, 1, 0.0);
    s.m.accept(1, first, s.h()).unwrap();
    (s, car)
}

fn engine(s: &Scene, car: NetId, sequence: u32, x: f32) -> Pose {
    let header = Header { netid: car, epoch: 1, sequence, tick: s.tick as u32, offset_us: 0 };
    Pose::Vehicle(VehiclePose { header, position: [x, 0.0, 30.0], velocity: [8333, 0, 0], ..Default::default() })
}

fn seated(s: &Scene, player: u32, x: f32, velocity: i16) -> Pose {
    let mut p = ped_pose(s.peds[&player], 1, s.tick as u32, s.tick, [x, 0.0, 30.0]);
    if let Pose::Ped(p) = &mut p { p.velocity = [velocity, 0, 0]; }
    p
}

#[test]
fn occupants_at_race_speed_keep_their_view_moving_in_both_server_modes() {
    let mut complete = 0;
    for check in [SpeedCheck::Observe, SpeedCheck::Correct] {
        let (mut s, car) = road(check);
        let mut refused = 0;
        // Le passager observe le même mouvement avec 100 ms de retard. Le conducteur
        // et sa voiture ne sont pas toujours reçus dans le même ordre.
        for n in 1..=90 {
            s.tick_n(2);
            let x = 83.33 * n as f32 / 30.0;
            let motion = engine(&s, car, n + 1, x);
            let pilot = seated(&s, 1, x, 8333);
            let passenger = seated(&s, 2, x - 8.333, 8333);
            let mut samples = [(1, pilot), (1, motion), (2, passenger)];
            if n % 2 == 0 { samples.reverse(); }
            for (player, sample) in samples {
                match s.m.accept(player, sample, s.h()) {
                    Ok(()) => {}
                    Err(PoseError::TooFast) => refused += 1,
                    Err(error) => panic!("pose refusée, {error:?}"),
                }
            }
        }
        s.tick_n(7);
        let gone = s.created_removed(2).1.contains(&car);
        let alerts = s.m.counters.speed_alerts;
        let x = [1, 2].map(|p| s.m.record(s.peds[&p]).unwrap().pose.unwrap().position()[0]);
        println!("Course {check:?}, alertes {alerts}, refus {refused}, positions {x:?}, disparition {gone}");
        complete += usize::from((alerts, refused, gone) == (0, 0, false)
            && x[0] > 249.0 && x[1] > 241.0 && s.visible(2).contains(&car));
    }
    assert_eq!(complete, 2);
}

#[test]
fn a_seat_alone_cannot_explain_a_fast_traveller() {
    let (mut s, car) = road(SpeedCheck::Correct);
    s.m.accept(1, seated(&s, 1, 0.0, 0), s.h()).unwrap();
    s.tick_n(3);
    for p in [seated(&s, 3, 4.0, 8333), seated(&s, 1, 4.0, 15100), seated(&s, 2, -8.3, -8300),
        seated(&s, 1, 120.0, 8333), seated(&s, 1, -4.0, 0)]
    {
        let who = s.peds.iter().find(|(_, id)| **id == p.header().netid).unwrap().0;
        assert_eq!(s.m.accept(*who, p, s.h()), Err(PoseError::TooFast), "{p:?}");
    }
    s.command(sit(2, car, -3));
    assert_eq!(s.m.accept(2, seated(&s, 2, -4.0, 8333), s.h()), Err(PoseError::TooFast));
    s.tick_n(61);
    assert_eq!(s.m.accept(1, seated(&s, 1, 4.0, 8333), s.h()), Err(PoseError::TooFast));
}

#[test]
fn a_zero_seat_velocity_needs_motion_along_a_recent_vehicle_path() {
    let (mut s, car) = road(SpeedCheck::Correct);
    s.m.accept(1, seated(&s, 1, 0.0, 0), s.h()).unwrap();
    s.m.accept(2, seated(&s, 2, -8.333, 0), s.h()).unwrap();
    s.tick_n(3);
    for player in 1..=2 {
        let x = if player == 1 { 4.0 } else { -4.333 };
        s.m.accept(player, seated(&s, player, x, 0), s.h()).unwrap();
    }
    s.tick_n(13);
    // Vitesse plausible, mais décalage de plus de 250 ms depuis la dernière capture de la voiture.
    assert_eq!(s.m.accept(1, seated(&s, 1, 22.2, 8333), s.h()), Err(PoseError::TooFast));
    s.m.accept(1, engine(&s, car, 2, 22.2), s.h()).unwrap();
    let mut beside = seated(&s, 2, 2.0, 8333);
    if let Pose::Ped(p) = &mut beside { p.position[1] = 16.0; }
    assert_eq!(s.m.accept(2, beside, s.h()), Err(PoseError::TooFast));
    s.m.accept(1, seated(&s, 1, 22.2, 8333), s.h()).unwrap();
}

// Reprise d'une place dont la voie montante est muette. Le conducteur
// et la voiture ont continué à envoyer leurs positions au serveur.
#[test]
fn a_passenger_recovers_after_losing_over_a_hundred_metres_of_poses() {
    for check in [SpeedCheck::Observe, SpeedCheck::Correct] {
        let (mut s, car) = road(check);
        let mut refused = 0;
        let mut lost = false;
        for n in 1..=120 {
            s.tick_n(2);
            let x = 83.33 * n as f32 / 30.0;
            s.m.accept(1, engine(&s, car, n + 1, x), s.h()).unwrap();
            s.m.accept(1, seated(&s, 1, x, 8333), s.h()).unwrap();
            if !(11..=60).contains(&n) {
                let sample = seated(&s, 2, x - 8.333, 8333);
                match s.m.accept(2, sample, s.h()) {
                    Ok(()) => {}
                    Err(PoseError::TooFast) => refused += 1,
                    e => panic!("reprise refusée {e:?}"),
                }
            }
            lost |= !s.visible(2).contains(&car);
        }
        let last = s.m.record(s.peds[&2]).unwrap().pose.unwrap().position()[0];
        let jumps = s.m.counters.teleport_alerts;
        println!("Passager {check:?} 50 poses perdues, alertes {jumps}, refus {refused}, disparition {lost}, dernière position {last:.2}");
        assert!(last > 324.0 && !lost && refused == 0);
        assert_eq!(jumps, 0);
    }
}

#[test]
fn a_passenger_can_return_as_the_car_finishes_braking() {
    for stopped in [false, true] {
        let (mut s, car) = road(SpeedCheck::Correct);
        // 6 s à 300 km/h puis 4 ou 5 s de freinage régulier. La moyenne
        // du trajet dépasse toujours le plafond à pied lorsque la voiture s'arrête.
        let end = if stopped { 330 } else { 300 };
        let mut x = 0.0;
        for n in 1..=end {
            s.tick_n(2);
            let t = n as f32 / 30.0;
            let brake = (t - 6.0).max(0.0);
            x = 83.33 * (t - brake * brake / 10.0);
            let mut pose = engine(&s, car, n + 1, x);
            if let Pose::Vehicle(v) = &mut pose {
                v.velocity[0] = (8333.0 * (1.0 - brake / 5.0)).round() as i16;
            }
            s.m.accept(1, pose, s.h()).unwrap();
            if n == 1 {
                s.m.accept(2, seated(&s, 2, x - 1.0, 8333), s.h()).unwrap();
            }
        }
        let speed = if stopped { 0 } else { 1667 };
        // Même trajet, mais position hors du siège ou vitesse incompatible avec le freinage.
        for p in [seated(&s, 2, x + 8.0, speed), seated(&s, 2, x - 1.0, 8333)] {
            assert_eq!(s.m.accept(2, p, s.h()), Err(PoseError::TooFast));
        }
        let resumed = s.m.accept(2, seated(&s, 2, x - 1.0, speed), s.h());
        println!("Reprise au freinage x={x:.2} vitesse={speed} cm/s résultat={resumed:?}");
        assert_eq!(resumed, Ok(()));
    }
}

#[test]
fn a_long_ride_keeps_the_route_visible_without_inventing_a_passenger_pose() {
    let (mut s, car) = road(SpeedCheck::Correct);
    // Un témoin reste au départ, un autre attend en aval et ne voit
    // initialement ni la voiture ni le passager.
    s.arrival(4, 0);
    s.place_at(4, [300.0, 0.0, 30.0]);
    let mut anchor = None;
    for n in 1..=100 {
        s.tick_n(2);
        let x = 83.33 * n as f32 / 30.0;
        s.m.accept(1, engine(&s, car, n + 1, x), s.h()).unwrap();
        s.m.accept(1, seated(&s, 1, x, 8333), s.h()).unwrap();
        if n == 1 {
            let p = seated(&s, 2, x - 8.333, 8333);
            s.m.accept(2, p, s.h()).unwrap();
            anchor = Some(p);
        }
        assert_eq!(s.m.record(s.peds[&2]).unwrap().pose, anchor);
        assert!(s.visible(2).contains(&car));
    }
    let passenger = s.peds[&2];
    let seen = [1, 3, 4].map(|player| s.visible(player).contains(&passenger));
    assert_eq!(seen, [true, false, true], "témoins conducteur, départ et arrivée");
    let snapshot = s.m.publish(s.h());
    assert_eq!(snapshot.player_sample(2, passenger).unwrap().position, anchor.unwrap().position());
    let x = 83.33 * 100.0 / 30.0 - 8.333;
    s.m.accept(2, seated(&s, 2, x, 8333), s.h()).unwrap();
    assert!(!s.created_removed(2).1.contains(&car));
}

#[test]
fn stable_passengers_share_the_next_car_batch_without_slowing_the_driver() {
    let (mut s, car) = road(SpeedCheck::Correct);
    s.command(sit(3, car, 1));
    let passenger = s.peds[&2];
    let actor = |s: &mut Scene, player, x| {
        let mut pose = seated(s, player, x, 8333);
        if let Pose::Ped(p) = &mut pose { p.gait = Gait::Still; }
        s.m.accept(player, pose, s.h()).unwrap();
    };
    let at = |n: u32| n as f32 * 83.33 / 60.0;
    for p in [1, 3] { s.lane.take_sent(p); }
    let (mut count, mut bytes, mut cars, mut drivers, mut riders) = (0, 0, 0, 0, 0);
    for n in 0..=120 {
        if n % 2 == 0 {
            if n != 0 { s.m.accept(1, engine(&s, car, n + 1, at(n)), s.h()).unwrap(); }
            actor(&mut s, 1, at(n));
            actor(&mut s, 3, at(n) - 2.0);
        } else {
            actor(&mut s, 2, at(n) - 1.0);
        }
        s.tick();
        for batch in s.lane.take_sent(3) {
            count += 1;
            bytes += batch.len() + 1;
            for e in read_any_batch(&batch).unwrap().1 {
                let i = match e {
                    Entry::Full(p) => p.header().netid.index,
                    Entry::CompactPed(p) => p.index,
                };
                if i == car.index {
                    assert_eq!(n % 2, 0);
                    cars += 1;
                } else if i == passenger.index {
                    let age = n - (riders * 2 + 1);
                    assert!(age <= 1);
                    riders += 1;
                } else {
                    assert_eq!(i, s.peds[&1].index);
                    assert_eq!(n % 2, 0);
                    drivers += 1;
                }
            }
        }
        let pilot = s.lane.take_sent(1);
        if n % 2 != 0 { assert!(!pilot.is_empty(), "le conducteur reçoit sans attendre"); }
    }
    println!("Décalage d'un battement, lots={count} octets={bytes} voiture={cars} pilote={drivers} passager={riders}");
    assert_eq!((cars, drivers, riders), (61, 61, 60));
    assert!(count <= 63);
}

#[test]
fn only_a_quiet_passenger_may_wait_once_and_only_with_enough_credit() {
    for event in ["aucun", "crédit", "allure", "état", "vitesse", "sortie", "autre place", "reprise"] {
        let (mut s, car) = road(SpeedCheck::Observe);
        s.command(sit(3, car, 1));
        for n in 0..=3 {
            let x = 83.33 * n as f32 / 60.0;
            if n == 2 { s.m.accept(1, engine(&s, car, n + 1, x), s.h()).unwrap(); }
            let player = if n % 2 == 0 { 3 } else { 2 };
            let mut actor = seated(&s, player, x - 1.0, 8333);
            let Pose::Ped(ref mut p) = actor else { unreachable!() };
            p.gait = Gait::Still;
            if n == 3 {
                s.lane.take_sent(3);
                match event {
                    "crédit" => s.credit = 60,
                    "allure" => p.gait = Gait::Run,
                    "état" => p.flags = macca_sync::flags::CROUCH,
                    "vitesse" => p.velocity[0] -= 800,
                    "sortie" => s.command(sit(2, NetId::NONE, -3)),
                    "autre place" => s.command(sit(2, car, 2)),
                    "reprise" => s.command(Command::Resume { player: 3 }),
                    _ => {}
                }
            }
            s.m.accept(player, actor, s.h()).unwrap();
            s.tick();
        }
        let now = s.lane.take_sent(3);
        assert_eq!(now.is_empty(), event == "aucun", "{event}");
        s.tick();
        let later = s.lane.take_sent(3);
        assert_eq!(later.is_empty(), event != "aucun", "{event}");
    }
}

#[test]
fn a_passengers_body_and_fingers_reach_the_car_instead_of_the_starting_point() {
    let (mut s, car) = road(SpeedCheck::Correct);
    let passenger = s.peds[&2];
    // Le passager continue d'envoyer des gestes. Ses positions ne passent plus.
    for n in 1..=16 {
        s.tick_n(2);
        let x = 83.33 * n as f32 / 30.0;
        s.m.accept(1, engine(&s, car, n + 1, x), s.h()).unwrap();
        s.m.accept(1, seated(&s, 1, x, 8333), s.h()).unwrap();
        if n == 1 { s.m.accept(2, seated(&s, 2, x - 1.0, 8333), s.h()).unwrap(); }
    }
    let last = s.m.record(passenger).unwrap().pose.unwrap();
    let gestures = |s: &mut Scene, frame| {
        s.take();
        for p in [1, 3] { s.lane.take_sent(p); }
        let time_ms = (s.h().us / 1000) as u32;
        let hands = macca_sync::Hands { time_ms, angles: [0; macca_sync::HAND_ANGLES], grips: [None; 2] };
        s.command(Command::Hands { player: 2, hands });
        let body = Body { frame, time_ms, root: [0; 3], turns: [0; BODY_BONES], grip: None };
        let mut batch = Vec::new();
        assert_eq!(write_bodies(0, [(passenger, &body)].into_iter(), BATCH_MAX, &mut batch), 1);
        s.lane.deliver(2, batch);
        s.tick_n(2);
        let messages = s.take();
        [1, 3].map(|p| {
            let fingers = messages.iter().filter(|(j, m)| *j == p
                && *m == EntityMessage::Hands { ped: passenger, hands }).count();
            let bodies = s.lane.take_sent(p).into_iter().filter(|b| b[0] == VERSION_BODY)
                .flat_map(|b| read_bodies(&b).unwrap().1).filter(|&pair| pair == (passenger, body)).count();
            (bodies, fingers)
        })
    };
    assert_eq!(gestures(&mut s, macca_sync::Frame::Ped), [(1, 1), (0, 0)]);
    assert_eq!(s.m.publish(s.h()).player_sample(2, passenger).unwrap().position, last.position());
    // Une racine dans le monde ne doit jamais voyager avec la voiture.
    assert_eq!(gestures(&mut s, macca_sync::Frame::World), [(0, 1), (0, 0)]);
    s.command(sit(2, NetId::NONE, -3));
    assert_eq!(gestures(&mut s, macca_sync::Frame::Ped), [(0, 0), (1, 1)]);
}

#[test]
fn a_passenger_cannot_validate_a_jump_after_a_broken_trip() {
    for interruption in ["voiture", "place", "mandat", "sans origine", "hors trajet", "sens", "conducteur"] {
        let (mut s, car) = road(SpeedCheck::Correct);
        for n in 1..=60 {
            s.tick_n(2);
            let x = 83.33 * n as f32 / 30.0;
            if n == 10 {
                match interruption {
                    "place" => {
                        s.command(sit(2, car, -3));
                        s.command(sit(2, car, 0));
                    }
                    "mandat" => {
                        s.command(sit(1, car, -3));
                        s.command(sit(1, car, -1));
                        // L'arrêt a été daté à l'instant du changement.
                        s.tick_n(2);
                    }
                    _ => {}
                }
            }
            if interruption != "voiture" || !(10..=20).contains(&n) {
                let mut p = engine(&s, car, n + 1, x);
                if let Pose::Vehicle(v) = &mut p { v.header.epoch = s.m.record(car).unwrap().epoch; }
                s.m.accept(1, p, s.h()).unwrap();
            }
            if n == 1 && interruption != "sans origine" {
                s.m.accept(2, seated(&s, 2, x - 8.333, 8333), s.h()).unwrap();
            }
        }
        let x = 166.66 - 8.333;
        let (player, position, speed) = match interruption {
            "hors trajet" => (2, x + 28.0, 8333),
            "sens" => (2, x, -8333),
            "conducteur" => (1, 166.66, 8333),
            _ => (2, x, 8333),
        };
        assert_eq!(s.m.accept(player, seated(&s, player, position, speed), s.h()), Err(PoseError::TooFast), "{interruption}");
    }
}

#[test]
fn different_readers_share_one_fast_pose_even_when_only_its_speed_changes() {
    let mut s = Scene::new(Settings::default());
    for (player, reads) in [(1, READS), (2, READS), (3, macca_sync::READS_SCENE - 1)] {
        s.arrival(player, 0);
        s.reads.insert(player, reads);
        s.place_at(player, [0.0, 0.0, 30.0]);
    }
    s.tick_n(7);
    for (input, scaled) in [(8333, 8320), (8440, 8480), (500, 500)] {
        s.lane.take_sent(2);
        s.lane.take_sent(3);
        let pose = seated(&s, 1, 0.0, input);
        s.m.accept(1, pose, s.h()).unwrap();
        s.tick_n(2);
        for (player, expected) in [(2, scaled), (3, input.min(1270))] {
            let sent = s.lane.take_sent(player);
            let batch = sent.iter().find(|b| b[0] == macca_sync::VERSION_COMPACT).unwrap();
            assert_eq!(batch.len(), 31);
            let (_, entries) = read_any_batch(batch).unwrap();
            let [Entry::CompactPed(p)] = entries.as_slice() else { panic!("lot inattendu") };
            assert_eq!(p.index, s.peds[&1].index);
            assert_eq!(p.velocity, [expected, 0, 0]);
            if player == 3 {
                assert_eq!(batch[8] >> 5, 0);
            }
        }
    }
}
