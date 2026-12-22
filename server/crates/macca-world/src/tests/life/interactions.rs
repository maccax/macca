//! Les deux mandats, la vie observée et celle du joueur peuvent changer séparément.

use super::*;
use macca_sync::HitStamp;

fn stamp(s: &Scene, player: u32, target: NetId) -> HitStamp {
    let from = s.m.record(s.peds[&player]).unwrap();
    let to = s.m.record(target).unwrap();
    HitStamp { epoch: from.epoch, time_ms: now(s), target_epoch: to.epoch, target_ms: (to.time_us / 1000) as u32 }
}

fn point(player: u32, target: NetId, stamp: Option<HitStamp>) -> Command {
    Command::Hit { player, from: NetId::NONE, target, damage: 3, weapon: 0, stamp }
}

fn individual(m: &EntityMessage) -> bool {
    matches!(m, EntityMessage::HitAt { .. } | EntityMessage::Hit { .. } | EntityMessage::Strike { .. })
}

#[test]
fn a_return_at_the_same_place_invalidates_the_old_view_and_the_old_action() {
    let mut s = room();
    let (a, b) = (s.peds[&1], s.peds[&2]);
    let old_a = stamp(&s, 1, b);
    let old_b = stamp(&s, 2, a);
    s.command(point(1, b, Some(old_a)));
    s.command(point(2, a, Some(old_b)));
    s.command(Command::Strike { player: 2, target: a, key: 19 });
    assert_eq!(s.messages.iter().filter(|(_, m)| individual(m)).count(), 4);
    update(&mut s, Gait::Dead);
    s.tick();
    assert!(!s.take().iter().any(|(_, m)| individual(m)));
    s.command(point(1, b, None));
    s.command(point(2, a, Some(stamp(&s, 2, a))));
    s.command(Command::Strike { player: 2, target: a, key: 19 });
    assert!(s.take().is_empty());

    update(&mut s, Gait::Still);
    let ambiguous = stamp(&s, 2, a);
    s.tick();
    let version = s.m.record(a).unwrap().version;
    update(&mut s, Gait::Still);
    assert!(s.m.record(a).unwrap().version > version);
    s.tick();
    let confirmed = s.m.record(a).unwrap().version;
    update(&mut s, Gait::Still);
    assert_eq!(s.m.record(a).unwrap().version, confirmed);
    s.take();
    let fresh = stamp(&s, 2, a);
    s.command(point(1, b, Some(old_a)));
    s.command(point(2, a, Some(ambiguous)));
    s.command(point(2, a, Some(HitStamp { target_ms: old_b.target_ms, ..fresh })));
    s.command(point(2, a, None));
    assert!(s.take().is_empty());
    s.command(point(2, a, Some(fresh)));
    assert_eq!(s.take(), [(1, EntityMessage::HitAt { ped: a, from: b, damage: 3, weapon: 0, stamp: fresh })]);
}

#[test]
fn switching_either_player_prunes_pending_exchanges_including_a_third_witness() {
    for player in [1, 2] {
        let mut s = room();
        let b = s.peds[&2];
        s.command(point(1, b, Some(stamp(&s, 1, b))));
        s.command(Command::Strike { player: 1, target: b, key: 17 });
        assert!(s.messages.iter().any(|(id, m)| *id == 3 && matches!(m, EntityMessage::Strike { .. })));
        s.command(Command::Instance { player, instance: 17 });
        s.command(Command::Strike { player: 1, target: b, key: 18 });
        assert!(!s.take().iter().any(|(_, m)| individual(m)));
    }
}

#[test]
fn a_new_exchange_and_a_new_speech_in_the_same_tick_replace_independent_queues() {
    let mut s = room();
    let (a, b, c) = (s.peds[&1], s.peds[&2], s.peds[&3]);
    s.command(point(1, b, None));
    s.command(Command::Strike { player: 2, target: a, key: 1 });
    update(&mut s, Gait::Dead);
    update(&mut s, Gait::Run);
    s.command(Command::Speech { player: 1, voice: 1, line: 2, take: 1 });
    s.command(Command::Strike { player: 2, target: a, key: 2 });
    s.command(point(2, c, None));
    s.tick();
    let messages = s.take();
    assert!(messages.iter().any(|(_, m)| matches!(m, EntityMessage::Speech { line: 2, .. })));
    assert!(messages.iter().any(|(_, m)| matches!(m, EntityMessage::Strike { key: 2, .. })));
    assert!(!messages.iter().any(|(_, m)| matches!(m, EntityMessage::Strike { key: 1, .. })
        || matches!(m, EntityMessage::Hit { ped, .. } if *ped == b)));
    assert!(messages.contains(&(3, EntityMessage::Hit { ped: c, from: b, damage: 3, weapon: 0 })));
}

#[test]
fn dated_events_check_both_epochs_rollover_and_legacy_receivers_before_consuming_credit() {
    let mut s = room();
    let (a, b) = (s.peds[&1], s.peds[&2]);
    s.tick = (1u64 << 32) * u64::from(HZ) / 1000 - 2;
    update(&mut s, Gait::Run);
    let original = stamp(&s, 2, a);
    s.tick += 5;
    assert!(now(&s) < original.time_ms);
    for invalid in [
        HitStamp { epoch: 2, ..original },
        HitStamp { target_epoch: 2, ..original },
        HitStamp { time_ms: now(&s).wrapping_sub(1001), target_ms: now(&s).wrapping_sub(1001), ..original },
        HitStamp { time_ms: now(&s) + 251, ..original },
        HitStamp { target_ms: original.time_ms + 1, ..original },
        HitStamp { time_ms: now(&s), target_ms: original.target_ms + 2, ..original },
    ] {
        for _ in 0..10 {
            s.command(point(2, a, Some(invalid)));
        }
    }
    assert!(s.take().is_empty());
    s.command(point(2, a, Some(original)));
    assert_eq!(s.take(), [(1, EntityMessage::HitAt { ped: a, from: b, damage: 3, weapon: 0, stamp: original })]);
    let mut s = room();
    let (b, c) = (s.peds[&2], s.peds[&3]);
    s.command(point(2, c, Some(stamp(&s, 2, c))));
    assert_eq!(s.take(), [(3, EntityMessage::Hit { ped: c, from: b, damage: 3, weapon: 0 })]);
}
