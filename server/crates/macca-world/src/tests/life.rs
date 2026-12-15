//! Mort et retour en jeu, dans deux instances superposées.

use super::*;
use macca_sync::{ClipPair, acts, clip_flags};

mod carry;
mod events;
mod interactions;

fn room() -> Scene {
    let mut s = Scene::new(Settings::default());
    for (player, instance, reads) in [(1, 0, READS), (2, 0, READS), (3, 0, 4), (4, 7, READS)] {
        s.arrival(player, instance);
        s.reads.insert(player, reads);
        s.place_at(player, [0.0; 3]);
    }
    s.tick_n(8);
    s.take();
    s
}

fn now(s: &Scene) -> u32 {
    (s.h().us / 1000) as u32
}

fn update(s: &mut Scene, gait: Gait) {
    let id = s.peds[&1];
    let f = s.m.record(id).unwrap();
    let mut pose = ped_pose(id, f.epoch, f.sequence.unwrap_or(0) + 1, s.tick, [0.0; 3]);
    if let Pose::Ped(p) = &mut pose {
        p.gait = gait;
    }
    s.m.accept(1, pose, s.h()).unwrap();
}

fn clip(time_ms: u32, name: u32) -> Command {
    let anim = Clip { dict: 1, clip: name, phase: 0.2, speed: 1.0, rate: 1.0, filter: 0, flags: clip_flags::LOOP };
    Command::Clips { player: 1, time_ms, clips: ClipPair::single(anim) }
}

fn old_action(m: &EntityMessage, id: NetId) -> bool {
    match m {
        EntityMessage::Act { ped, act } => *ped == id && *act == acts::phone(Some(9)),
        EntityMessage::Clips { ped, clips, .. } => *ped == id && clips.0[0].clip == 11,
        EntityMessage::Clip { ped, clip } => *ped == id && clip.clip == 11,
        _ => false,
    }
}

fn body(s: &mut Scene, id: NetId, time_ms: u32) {
    let b = Body { time_ms, frame: macca_sync::Frame::World, root: [0; 3], turns: [3; BODY_BONES], grip: None };
    let mut batch = Vec::new();
    write_bodies(0, [(id, &b)].into_iter(), BATCH_MAX, &mut batch);
    s.m.receive(1, &batch, s.h());
}

fn sent(s: &Scene, observer: u32) -> Vec<(NetId, u32)> {
    s.lane.take_sent(observer).iter().filter(|b| b[0] == VERSION_BODY)
        .flat_map(|b| read_bodies(b).unwrap().1).map(|(id, b)| (id, b.time_ms)).collect()
}

#[test]
fn death_stops_previous_gestures_once_even_if_a_resume_was_pending() {
    let mut s = room();
    let ped = s.peds[&1];
    s.command(Command::Act { player: 1, act: acts::phone(Some(9)) });
    s.command(clip(now(&s), 11));
    s.tick();
    s.take();
    s.command(Command::Resume { player: 2 });
    update(&mut s, Gait::Dead);
    s.tick();
    update(&mut s, Gait::Dead);
    s.tick();
    let got = s.take();
    assert!(!got.iter().any(|(_, m)| old_action(m, ped)));
    for observer in [2, 3] {
        assert_eq!(got.iter().filter(|&&m| m == (observer, EntityMessage::Act { ped, act: acts::phone(None) })).count(), 1);
        assert_eq!(got.iter().filter(|(p, m)| *p == observer && match m {
            EntityMessage::Clips { clips, .. } => observer == 2 && *clips == ClipPair::NONE,
            EntityMessage::Clip { clip, .. } => observer == 3 && *clip == Clip::NONE,
            _ => false,
        }).count(), 1);
    }
    assert!(!got.iter().any(|(p, m)| *p == 4 && matches!(m, EntityMessage::Act { .. } | EntityMessage::Clips { .. } | EntityMessage::Clip { .. })));
    s.arrival(5, 0);
    s.place_at(5, [1.0; 3]);
    s.command(Command::Act { player: 1, act: acts::phone(Some(9)) });
    s.command(Command::Resume { player: 2 });
    s.tick();
    let got = s.take();
    assert!(got.iter().any(|(p, m)| *p == 5 && matches!(m, EntityMessage::Create { netid, pose: Pose::Ped(p), .. } if *netid == ped && p.gait == Gait::Dead)));
    assert!(!got.iter().any(|(_, m)| old_action(m, ped)));
}

#[test]
fn old_bodies_and_clips_do_not_cross_either_life_boundary_or_clock_wrap() {
    let mut s = room();
    let ped = s.peds[&1];
    s.tick = (1u64 << 32) * u64::from(HZ) / 1000 - 2;
    for gait in [Gait::Dead, Gait::Walk] {
        let prior = now(&s);
        body(&mut s, ped, prior);
        s.tick += 5;
        let change = now(&s);
        update(&mut s, gait);
        s.tick();
        assert!(sent(&s, 2).is_empty(), "le corps en cache");
        body(&mut s, ped, change.wrapping_sub(1));
        s.command(clip(change.wrapping_sub(1), 11));
        s.tick();
        assert!(sent(&s, 2).is_empty(), "un ancien corps en retard");
        assert!(!s.take().iter().any(|(_, m)| old_action(m, ped)));
        body(&mut s, ped, change + 1);
        s.command(clip(change + 1, 12));
        s.tick();
        assert_eq!(sent(&s, 2), [(ped, change + 1)]);
        assert!(sent(&s, 4).is_empty());
        assert!(s.take().iter().any(|(p, m)| *p == 2 && matches!(m, EntityMessage::Clips { clips, .. } if clips.0[0].clip == 12)));
    }
}

#[test]
fn departure_discards_queued_actions_before_reusing_a_player_number() {
    for who in [1, 2] {
        let mut s = room();
        let ped = s.peds[&1];
        s.command(clip(now(&s), 11));
        s.command(Command::Act { player: 1, act: acts::phone(Some(9)) });
        s.departure(who);
        s.arrival(who, 7);
        s.place_at(who, [0.0; 3]);
        s.tick();
        assert!(!s.take().iter().any(|(p, m)| *p == 2 && old_action(m, ped)));
    }
}

#[test]
fn a_newer_body_received_first_and_an_independent_passerby_survive_the_transition() {
    let mut s = room();
    let ped = s.peds[&1];
    let npc = s.ids.allocate().unwrap();
    s.command(Command::Spawn { player: 1, token: 3, netid: npc, kind: KIND_PED, model: 9,
        pose: ped_pose(npc, 1, 0, s.tick, [1.0; 3]) });
    s.tick_n(7);
    let change = now(&s);
    body(&mut s, ped, change + 1);
    s.command(clip(change + 1, 12));
    s.take();
    update(&mut s, Gait::Dead);
    body(&mut s, npc, change - 1);
    s.command(Command::Resume { player: 2 });
    s.tick();
    assert_eq!(sent(&s, 2), [(ped, change + 1), (npc, change - 1)]);
    assert!(s.take().iter().any(|(p, m)| *p == 2 && matches!(m, EntityMessage::Clips { clips, .. } if clips.0[0].clip == 12)));
}

#[test]
fn a_new_animation_in_the_same_tick_replaces_the_stop_without_a_duplicate() {
    let mut s = room();
    s.command(clip(now(&s), 11));
    s.tick();
    s.take();
    update(&mut s, Gait::Dead);
    s.command(clip(now(&s) + 1, 12));
    s.command(Command::Resume { player: 2 });
    s.tick();
    let new: Vec<_> = s.take().into_iter().filter_map(|(player, m)| match m {
        EntityMessage::Clips { clips, .. } if player == 2 => Some(clips.0[0].clip),
        _ => None,
    }).collect();
    assert_eq!(new, [12]);
}

#[test]
fn a_fresh_clip_before_the_pose_does_not_preserve_the_queued_old_gesture() {
    let mut s = room();
    let change = now(&s);
    let fingers = |time_ms| Command::Hands { player: 1, hands: macca_sync::Hands {
        time_ms, angles: [0; macca_sync::HAND_ANGLES], grips: [None; 2],
    }};
    s.command(clip(change - 1, 11));
    s.command(fingers(change - 1));
    s.command(Command::Resume { player: 2 });
    s.command(clip(change + 1, 12));
    s.command(fingers(change + 1));
    update(&mut s, Gait::Dead);
    s.command(fingers(change - 1));
    s.tick();
    let got = s.take();
    let clips: Vec<_> = got.iter().filter_map(|(player, m)| match m {
        EntityMessage::Clips { clips, .. } if *player == 2 => Some(clips.0[0].clip),
        _ => None,
    }).collect();
    assert_eq!(clips, [12]);
    let times: Vec<_> = got.iter().filter_map(|(player, m)| match m {
        EntityMessage::Hands { hands, .. } if *player == 2 => Some(hands.time_ms),
        _ => None,
    }).collect();
    assert_eq!(times, [change + 1]);
}

#[test]
fn a_higher_sequence_cannot_reverse_a_life_change_with_an_older_capture() {
    for tick in [1200, u64::from(u32::MAX) + 2] {
        let mut s = room();
        s.tick = tick;
        let ped = s.peds[&1];
        let h = s.h();
        let pose = |sequence, age, gait| {
            let mut p = ped_pose(ped, 1, sequence, tick - age, [0.0; 3]);
            if let Pose::Ped(ped) = &mut p {
                ped.gait = gait;
            }
            p
        };
        s.m.accept(1, pose(2, 3, Gait::Walk), h).unwrap();
        s.m.accept(1, pose(3, 5, Gait::Walk), h).unwrap();
        assert_eq!(s.m.accept(1, pose(4, 4, Gait::Dead), h), Err(PoseError::Stale));
        s.m.accept(1, pose(5, 2, Gait::Dead), h).unwrap();
        assert_eq!(s.m.accept(1, pose(6, 3, Gait::Walk), h), Err(PoseError::Stale));
        assert_eq!(s.m.accept(1, pose(7, 3, Gait::Dead), h), Err(PoseError::Stale));
        let after_death = s.m.publish(h).player_sample(1, ped).unwrap();
        assert_eq!((after_death.sequence, after_death.alive), (5, false));
        s.m.accept(1, pose(8, 1, Gait::Walk), h).unwrap();
        assert_eq!(s.m.accept(1, pose(9, 2, Gait::Dead), h), Err(PoseError::Stale));
        let alive = s.m.publish(h).player_sample(1, ped).unwrap();
        assert_eq!((alive.sequence, alive.alive), (8, true));
        assert!(alive.time_us > after_death.time_us);
        let timed = |sequence, offset_us, gait| {
            let Pose::Ped(mut p) = pose(sequence, 0, gait) else { unreachable!() };
            p.header.offset_us = offset_us;
            Pose::Ped(p)
        };
        s.m.accept(1, timed(10, 1234, Gait::Dead), h).unwrap();
        assert_eq!(s.m.accept(1, timed(11, 1233, Gait::Walk), h), Err(PoseError::Stale));
        s.m.accept(1, timed(12, 1235, Gait::Walk), h).unwrap();
        let fresh = s.m.publish(h).player_sample(1, ped).unwrap();
        assert_eq!((fresh.alive, fresh.time_us), (true, h.start_us + 1235));
    }
}

#[test]
fn a_players_sample_stays_independent_of_the_vehicle_and_waits_for_its_own_mandate() {
    let (us, time) = clock();
    let p = Handle::launch(Settings::default(), Arc::new(MemoryLane::default()), time.clone()).unwrap();
    assert_eq!(p.player_sample(1), None);
    p.arrival(1, 2).unwrap();
    let ped = p.ped(1).unwrap();
    let at = [2.0, 1.0, 0.0];
    let tell = |epoch, sequence, gait| {
        let mut pose = ped_pose(ped, epoch, sequence, time().tick, at);
        if let Pose::Ped(ped) = &mut pose {
            ped.gait = gait;
        }
        p.pose(1, pose);
    };
    assert!(wait_for(&us, || p.snapshot().players == 1));
    assert_eq!(p.player_sample(1), None);
    tell(1, 1, Gait::Walk);
    assert!(wait_for(&us, || p.player_sample(1).is_some()));
    let first = p.player_sample(1).unwrap();
    assert_eq!((first.instance, first.position, first.alive, first.epoch, first.sequence), (2, at, true, 1, 1));
    p.drive(1, NetId::NONE, 9, -1, vehicle([8.0; 3]));
    let mut car = NetId::NONE;
    assert!(wait_for(&us, || {
        for m in p.messages() {
            if let (1, EntityMessage::Driving { vehicle, .. }) = m {
                car = vehicle;
            }
        }
        !car.is_none() && p.player_sample(1) == Some(first)
    }));
    let header = Header { netid: car, epoch: 1, sequence: 1, tick: time().tick as u32, offset_us: 0 };
    p.pose(1, Pose::Vehicle(VehiclePose { header, position: [8.0; 3], ..Default::default() }));
    assert!(wait_for(&us, || p.driver_sample(1).is_some()));
    assert_eq!(p.player_sample(1), Some(first));
    p.set_instance(1, 9);
    p.set_instance(1, 2);
    assert_eq!(p.player_sample(1), None);
    assert!(wait_for(&us, || p.snapshot().counters.ownership_changes >= 4));
    assert!(p.snapshot().entity(ped).is_some());
    assert_eq!(p.player_sample(1), None);
    tell(3, 1, Gait::Dead);
    assert!(wait_for(&us, || p.player_sample(1).is_some_and(|s| s.epoch == 3 && !s.alive && s.time_us > first.time_us)));
    tell(3, 2, Gait::Walk);
    assert!(wait_for(&us, || p.player_sample(1).is_some_and(|s| s.alive && s.sequence == 2)));
    p.departure(1);
    p.arrival(1, 2).unwrap();
    assert_ne!(p.ped(1), Some(ped));
    assert_eq!(p.player_sample(1), None);
}
