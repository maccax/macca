//! Interactions fiables reçues avant les poses du battement, comme sur le fil du monde.

use super::*;

fn street(driver: u32) -> (Scene, NetId) {
    let mut s = room();
    let id = s.ids.allocate().unwrap();
    s.command(Command::Drive { player: driver, vehicle: id, seat: -1, model: 8, pose: Some(vehicle([0.0; 3])) });
    s.tick_n(7);
    s.take();
    (s, id)
}

fn sit(player: u32, vehicle: NetId, seat: i8) -> Command {
    Command::Drive { player, vehicle, model: 0, seat, pose: None }
}

fn leave(player: u32) -> Command {
    sit(player, NetId::NONE, -3)
}

/// L'intention de prendre le volant d'un autre joueur, sans laquelle sa place est ignorée (`READS_RIDE`).
fn board_take(player: u32, vehicle: NetId) -> Command {
    Command::Board { player, vehicle, seat: -1, take: true }
}

fn line(player: u32) -> Command {
    Command::Speech { player, voice: 1, line: 11, take: 3 }
}

fn actor(s: &mut Scene, tick: u64, at: [f32; 3], gait: Gait) {
    let id = s.peds[&1];
    let f = s.m.record(id).unwrap();
    let Pose::Ped(mut p) = ped_pose(id, f.epoch, f.sequence.unwrap_or(0) + 1, tick, at) else { unreachable!() };
    p.gait = gait;
    s.m.accept(1, Pose::Ped(p), s.h()).unwrap();
}

fn vehicle_at(s: &mut Scene, car: NetId, x: f32, speed: i16) {
    let v = s.m.record(car).unwrap();
    let header = Header { netid: car, epoch: v.epoch, sequence: v.sequence.unwrap_or(0) + 1, tick: s.tick as u32, offset_us: 0 };
    let p = Pose::Vehicle(VehiclePose { header, position: [x, 0.0, 0.0], velocity: [speed, 0, 0], ..Default::default() });
    s.m.accept(v.owner, p, s.h()).unwrap();
}

#[test]
fn a_dead_or_respawned_claimant_never_inherits_a_vacated_seat() {
    for returned in [false, true] {
        let (mut s, car) = street(2);
        s.command(board_take(1, car));
        s.command(sit(1, car, -1));
        update(&mut s, Gait::Dead);
        s.tick();
        // Une ancienne demande revient pendant la mort.
        s.command(sit(1, car, -1));
        if returned {
            update(&mut s, Gait::Walk);
        }
        s.command(leave(2));
        s.tick();
        assert_eq!(s.m.record(car).unwrap().owner, 0);
        assert!(!s.take().iter().any(|(_, m)| matches!(m, EntityMessage::Driving { .. })));
        update(&mut s, Gait::Walk);
        s.command(sit(1, car, -1));
        s.tick();
        assert_eq!(s.m.record(car).unwrap().owner, 1);
    }
}

#[test]
fn the_claim_deadline_applies_even_when_the_car_changes_mission_and_the_seat_is_free() {
    for (switch, repeat) in [(false, false), (false, true), (true, false), (true, true)] {
        for offset in [-1i64, 0, 1] {
            let (mut s, car) = street(2);
            s.command(board_take(1, car));
            s.command(sit(1, car, -1));
            s.tick += (9 * u64::from(HZ) - 1).saturating_add_signed(offset);
            if switch {
                for player in [2, 1] {
                    s.command(Command::Instance { player, instance: 7 });
                }
            }
            s.command(leave(2));
            if repeat {
                s.command(sit(1, car, -1));
            }
            s.tick();
            let expired = offset >= 0;
            assert_eq!(s.m.record(car).unwrap().owner, u32::from(!expired), "bascule {switch}, doublon {repeat}, écart {offset}");
            let refusal = (1, EntityMessage::Seat { ped: s.peds[&1], vehicle: car, seat: -3 });
            assert_eq!(s.take().iter().filter(|&&m| m == refusal).count(), usize::from(expired));
        }
    }
}

#[test]
fn moving_away_cancels_a_claim_even_if_the_driver_gets_out_on_the_same_tick() {
    for rider_left in [false, true] {
        let (mut s, car) = street(2);
        s.command(board_take(1, car));
        s.command(sit(1, car, -1));
        if rider_left {
            let tick = s.tick;
            actor(&mut s, tick, [35.0, 0.0, 0.0], Gait::Run);
        } else {
            vehicle_at(&mut s, car, 9.0, 0);
        }
        s.command(leave(2));
        s.tick();
        assert_eq!(s.m.record(car).unwrap().owner, 0);
    }
}

#[test]
fn returning_far_away_releases_the_previous_vehicle_for_witnesses_and_new_arrivals() {
    for seat in [-1, 0, 1] {
        let (mut s, car) = street(if seat == -1 { 1 } else { 2 });
        let ped = s.peds[&1];
        let standing = seat == 1;
        if standing {
            s.command(Command::Aboard { player: 1, vehicle: car });
        } else if seat != -1 {
            s.command(sit(1, car, seat));
        }
        update(&mut s, Gait::Dead);
        s.tick();
        s.take();
        let tick = s.tick;
        actor(&mut s, tick, [90.0, 0.0, 0.0], Gait::Walk);
        s.tick();
        let got = s.take();
        let off = if standing { EntityMessage::Aboard { ped, vehicle: NetId::NONE } }
            else { EntityMessage::Seat { ped, vehicle: NetId::NONE, seat: -3 } };
        assert_eq!(got.iter().filter(|&&m| m == (3, off)).count(), 1);
        assert_eq!(s.m.record(car).unwrap().owner, if seat == -1 { 0 } else { 2 });
        s.arrival(5, 0);
        s.place_at(5, [45.0, 0.0, 0.0]);
        s.tick_n(7);
        assert!(s.visible(5).contains(&ped));
        assert!(!s.take().iter().any(|(to, m)| *to == 5 && matches!(m, EntityMessage::Seat { ped: id, .. }
            | EntityMessage::Aboard { ped: id, .. } if *id == ped)));
    }
}

#[test]
fn a_fresh_car_pose_resolves_an_uncertain_return_once_for_each_kind_of_rider() {
    for seat in [-1, 0, 1] {
        let (mut s, car) = street(if seat == -1 { 1 } else { 2 });
        let ped = s.peds[&1];
        let standing = seat == 1;
        if standing {
            s.command(Command::Aboard { player: 1, vehicle: car });
        } else if seat != -1 {
            s.command(sit(1, car, seat));
        }
        vehicle_at(&mut s, car, 0.0, 0);
        update(&mut s, Gait::Dead);
        s.tick_n(HZ as usize / 2);
        s.take();
        // À 150 m/s, les 60 m restent plausibles avec un décalage de 500 ms.
        let tick = s.tick;
        actor(&mut s, tick, [60.0, 0.0, 0.0], Gait::Walk);
        s.tick();
        let off = if standing { EntityMessage::Aboard { ped, vehicle: NetId::NONE } }
            else { EntityMessage::Seat { ped, vehicle: NetId::NONE, seat: -3 } };
        assert!(!s.take().contains(&(3, off)));
        vehicle_at(&mut s, car, 0.0, 0);
        s.tick_n(8);
        assert_eq!(s.take().iter().filter(|&&m| m == (3, off)).count(), 1, "place {seat}");
        assert_eq!(s.m.record(car).unwrap().owner, if seat == -1 { 0 } else { 2 });
        s.arrival(5, 0);
        s.place_at(5, [30.0, 0.0, 0.0]);
        s.tick_n(7);
        assert!(s.visible(5).contains(&ped));
        assert!(!s.take().iter().any(|(to, m)| *to == 5 && matches!(m, EntityMessage::Seat { ped: id, .. }
            | EntityMessage::Aboard { ped: id, .. } if *id == ped)));
    }
}

#[test]
fn a_link_received_after_return_is_checked_when_the_car_catches_up() {
    for standing in [true, false] {
        for together in [true, false] {
            let (mut s, car) = street(2);
            let ped = s.peds[&1];
            vehicle_at(&mut s, car, 0.0, 12000);
            update(&mut s, Gait::Dead);
            s.tick_n(HZ as usize / 2);
            let tick = s.tick;
            actor(&mut s, tick, [60.0, 0.0, 0.0], Gait::Walk);
            s.tick();
            s.command(if standing { Command::Aboard { player: 1, vehicle: car } } else { sit(1, car, 0) });
            s.tick();
            let on = if standing { EntityMessage::Aboard { ped, vehicle: car } }
                else { EntityMessage::Seat { ped, vehicle: car, seat: 0 } };
            assert!(s.take().contains(&(3, on)));
            vehicle_at(&mut s, car, if together { 61.0 } else { 1.0 }, 0);
            s.tick();
            // Une fois le retour sur place confirmé, une autre transition relève du jeu.
            vehicle_at(&mut s, car, 1.0, 0);
            s.tick();
            let off = if standing { EntityMessage::Aboard { ped, vehicle: NetId::NONE } }
                else { EntityMessage::Seat { ped, vehicle: NetId::NONE, seat: -3 } };
            assert_eq!(s.take().contains(&(3, off)), !together);
        }
    }
}

#[test]
fn uncertainty_expires_without_evicting_the_rider_or_replaying_their_gestures() {
    let (mut s, car) = street(2);
    let ped = s.peds[&1];
    s.command(sit(1, car, 0));
    vehicle_at(&mut s, car, 0.0, 12000);
    update(&mut s, Gait::Dead);
    s.tick_n(HZ as usize / 2);
    let tick = s.tick;
    actor(&mut s, tick, [60.0, 0.0, 0.0], Gait::Walk);
    s.tick();
    s.take();
    s.command(clip(now(&s), 11));
    s.tick_n(HZ as usize + 2);
    let tick = s.tick;
    actor(&mut s, tick, [60.0, 0.0, 0.0], Gait::Walk);
    vehicle_at(&mut s, car, 0.0, 0);
    s.tick();
    let out = s.take();
    assert_eq!(out.iter().filter(|(to, m)| *to == 3 && old_action(m, ped)).count(), 1);
    assert!(!out.iter().any(|(_, m)| matches!(m, EntityMessage::Seat { ped: p, .. } if *p == ped)));
    s.arrival(5, 0);
    s.place_at(5, [30.0, 0.0, 0.0]);
    s.tick_n(7);
    assert!(s.take().contains(&(5, EntityMessage::Seat { ped, vehicle: car, seat: 0 })));
}

#[test]
fn a_late_passenger_stays_in_a_fast_car_on_return_in_both_packet_orders() {
    for (passenger_first, parking) in [(true, true), (true, false), (false, true), (false, false)] {
        let (mut s, car) = street(2);
        s.command(sit(1, car, 0));
        update(&mut s, Gait::Dead);
        s.tick();
        s.take();
        let captured = s.tick;
        s.tick += 30;
        if passenger_first {
            actor(&mut s, captured, [0.0; 3], Gait::Walk);
        }
        vehicle_at(&mut s, car, 60.0, 12000);
        if parking {
            s.command(leave(2));
        }
        if !passenger_first {
            actor(&mut s, captured, [0.0; 3], Gait::Walk);
        }
        s.tick();
        assert!(!s.take().iter().any(|(_, m)| matches!(m, EntityMessage::Seat { ped, seat: -3, .. } if *ped == s.peds[&1])));
        s.arrival(5, 0);
        s.place_at(5, [30.0, 0.0, 0.0]);
        s.tick_n(7);
        assert!(s.take().contains(&(5, EntityMessage::Seat { ped: s.peds[&1], vehicle: car, seat: 0 })));
    }
}

#[test]
fn a_delayed_vehicle_link_cannot_reseat_a_player_who_has_already_returned_elsewhere() {
    for standing in [true, false] {
        let (mut s, car) = street(2);
        let ped = s.peds[&1];
        let old = if standing { Command::Aboard { player: 1, vehicle: car } } else { sit(1, car, 0) };
        s.command(old.clone());
        update(&mut s, Gait::Dead);
        s.tick();
        let tick = s.tick;
        actor(&mut s, tick, [90.0, 0.0, 0.0], Gait::Walk);
        s.tick();
        s.take();
        s.command(Command::Board { player: 1, vehicle: car, seat: 0, take: false });
        s.command(old.clone());
        s.tick();
        assert!(!s.take().iter().any(|(_, m)| matches!(m,
            EntityMessage::Board { ped: p, .. } | EntityMessage::Seat { ped: p, .. } | EntityMessage::Aboard { ped: p, .. } if *p == ped)));
        // Une vraie reprise près du véhicule reste possible, même pendant la fenêtre des retards.
        let tick = s.tick;
        actor(&mut s, tick, [1.0; 3], Gait::Walk);
        s.command(old);
        s.tick();
        let got = s.take();
        assert!(got.contains(&(3, if standing { EntityMessage::Aboard { ped, vehicle: car } }
            else { EntityMessage::Seat { ped, vehicle: car, seat: 0 } })));
    }
}

#[test]
fn stale_animation_updates_cannot_replace_a_new_clip_or_undo_a_stop() {
    for after_wrap in [false, true] {
        let mut s = room();
        if after_wrap {
            s.tick = (1u64 << 32) * u64::from(HZ) / 1000 + 1;
        }
        let time = now(&s);
        let stop = |time_ms| Command::Clips { player: 1, time_ms, clips: ClipPair::NONE };
        s.command(clip(time, 12));
        s.take();
        s.command(clip(time.wrapping_sub(30), 11));
        s.command(stop(time.wrapping_sub(25)));
        assert!(s.take().is_empty(), "aucune capture antérieure au clip actif");
        s.command(Command::Resume { player: 2 });
        assert!(s.take().iter().any(|(p, m)| *p == 2 && matches!(m, EntityMessage::Clips { clips, .. } if clips.0[0].clip == 12)));
        s.command(stop(time));
        assert!(s.take().iter().any(|(p, m)| *p == 2 && matches!(m, EntityMessage::Clips { clips, .. } if *clips == ClipPair::NONE)));
        s.tick_n(20);
        s.command(clip(time.wrapping_sub(30), 11));
        s.command(Command::Resume { player: 2 });
        s.tick_n(7 * HZ as usize);
        assert!(!s.take().iter().any(|(_, m)| matches!(m, EntityMessage::Clip { .. } | EntityMessage::Clips { .. })));
    }
}

#[test]
fn the_driver_can_return_in_place_but_only_a_fresh_vehicle_pose_counts() {
    let (mut s, car) = street(1);
    let ped = s.peds[&1];
    vehicle_at(&mut s, car, 0.0, 0);
    assert!(s.m.publish(s.h()).driver_sample(1, ped).is_some());
    update(&mut s, Gait::Dead);
    s.tick();
    assert_eq!(s.m.publish(s.h()).driver_sample(1, ped), None);
    vehicle_at(&mut s, car, 0.0, 0);
    s.tick();
    update(&mut s, Gait::Walk);
    s.tick();
    assert_eq!(s.m.publish(s.h()).driver_sample(1, ped), None);
    assert_eq!(s.m.record(car).unwrap().owner, 1);
    vehicle_at(&mut s, car, 1.0, 100);
    assert_eq!(s.m.publish(s.h()).driver_sample(1, ped).unwrap().sequence, 3);
}

#[test]
fn pending_boarding_and_voice_do_not_cross_a_death_and_new_actions_still_work() {
    let (mut s, car) = street(2);
    let action = |s: &mut Scene| {
        s.command(Command::Board { player: 1, vehicle: car, seat: 0, take: false });
        s.command(line(1));
    };
    let count = |s: &mut Scene| s.take().iter().filter(|(p, m)| *p == 3
        && matches!(m, EntityMessage::Board { .. } | EntityMessage::Speech { .. })).count();
    action(&mut s);
    update(&mut s, Gait::Dead);
    s.tick();
    assert_eq!(count(&mut s), 0);
    action(&mut s);
    s.tick();
    assert_eq!(count(&mut s), 0);
    s.tick_n(HZ as usize);
    update(&mut s, Gait::Walk);
    action(&mut s);
    s.tick();
    assert_eq!(count(&mut s), 2);
}

#[test]
fn queued_speech_never_reaches_the_next_mission_or_the_next_session() {
    for moving in [1, 2] {
        for replacing in [true, false] {
            let mut s = room();
            s.command(line(1));
            if replacing {
                s.departure(moving);
                s.arrival(moving, 7);
            } else {
                s.command(Command::Instance { player: moving, instance: 7 });
            }
            s.tick();
            assert!(!s.take().iter().any(|(p, m)| *p == 2 && matches!(m, EntityMessage::Speech { .. })));
        }
    }
}
