//! Deux missions superposées, avec les mêmes clés du décor.

use super::*;
use macca_sync::DOOR_BROKEN;

mod seats;

fn missions() -> Scene {
    let mut s = Scene::new(Settings::default());
    for (player, instance) in [(1, 0), (2, 0), (3, 9), (4, 9)] {
        s.arrival(player, instance);
        s.place_at(player, [0.0; 3]);
    }
    s.tick_n(7);
    s.take();
    s
}

fn door(player: u32, time_ms: u32) -> Command {
    Command::Door { player, door: 7, time_ms, ratio: DOOR_BROKEN }
}

fn item(player: u32, key: u64, state: u8, time_ms: u32) -> Command {
    let at = [player as f32, 0.0, 0.0];
    let object = Loose { model: 10 + u64::from(player), from: at, state, time_ms, at, turn: [0; 3] };
    Command::Loose { player, key, object }
}

fn environment(s: &mut Scene) -> Vec<(u32, EntityMessage)> {
    s.take().into_iter().filter(|(_, m)| matches!(m, EntityMessage::Door { .. } | EntityMessage::Loose { .. })).collect()
}

fn catch_up(s: &mut Scene) -> Vec<(u32, EntityMessage)> {
    s.tick += u64::from(6 * HZ);
    s.tick();
    environment(s)
}

#[test]
fn identical_keys_have_independent_owners_and_models() {
    let mut s = missions();
    for state in [loose::HELD, loose::MOVING, loose::REST] {
        s.command(item(1, 7, state, 1));
        s.command(item(3, 7, state, 1));
        assert!(matches!(environment(&mut s)[..], [
            (2, EntityMessage::Loose { model: 11, state: a, .. }),
            (4, EntityMessage::Loose { model: 13, state: b, .. }),
        ] if a == state && b == state));
    }
}

#[test]
fn late_join_replays_only_its_own_scenery_after_the_author_left() {
    let mut s = missions();
    let (a, b) = (s.peds[&1], s.peds[&3]);
    for player in [1, 3] {
        s.command(door(player, 1));
        s.command(item(player, 7, loose::HELD, 2));
        s.command(item(player, 7, loose::REST, 3));
        s.departure(player);
    }
    s.take();
    for (player, instance) in [(5, 0), (6, 9), (7, 17)] {
        s.arrival(player, instance);
    }
    assert!(matches!(catch_up(&mut s)[..], [
        (5, EntityMessage::Door { ped: first, door: 7, ratio: DOOR_BROKEN, .. }),
        (5, EntityMessage::Loose { model: 11, state: loose::REST, .. }),
        (6, EntityMessage::Door { ped: second, door: 7, ratio: DOOR_BROKEN, .. }),
        (6, EntityMessage::Loose { model: 13, state: loose::REST, .. }),
    ] if first == a && second == b));
    assert!(catch_up(&mut s).is_empty());
}

#[test]
fn switching_instance_clears_previous_copies_before_replaying_the_new_ones() {
    let mut s = missions();
    for player in [1, 3] {
        s.command(door(player, 1));
        s.command(item(player, 7, loose::HELD, 2));
    }
    s.take();
    // Une dernière mise à jour en attente dans ce même battement.
    s.command(door(1, 3));
    s.command(item(1, 7, loose::REST, 3));
    s.command(Command::Instance { player: 2, instance: 9 });
    // La zone de visibilité du joueur 2 n'a pas encore été recalculée.
    s.command(door(1, 4));
    s.command(item(1, 7, loose::MOVING, 4));
    assert!(matches!(environment(&mut s)[..], [(2, EntityMessage::Loose { key: 7, state: loose::BACK, model: 0, ped: NetId::NONE, .. })]));
    let b = s.peds[&3];
    s.tick();
    assert!(matches!(environment(&mut s)[..], [
        (2, EntityMessage::Door { ped, door: 7, ratio: DOOR_BROKEN, .. }),
        (2, EntityMessage::Loose { model: 13, state: loose::HELD, .. }),
    ] if ped == b));
    s.command(Command::Instance { player: 2, instance: 9 });
    assert!(catch_up(&mut s).is_empty());
}

#[test]
fn a_delayed_event_cannot_modify_the_next_mission() {
    let mut s = missions();
    let start = (s.h().us / 1000) as u32;
    s.command(Command::Instance { player: 1, instance: 9 });
    s.tick_n(10);
    s.take();
    s.command(item(1, 7, loose::HELD, start - 1));
    s.command(door(1, start - 1));
    assert!(catch_up(&mut s).is_empty());
    s.command(item(1, 7, loose::HELD, start + 1));
    assert!(matches!(environment(&mut s)[..], [
        (3, EntityMessage::Loose { state: loose::HELD, .. }),
        (4, EntityMessage::Loose { state: loose::HELD, .. }),
    ]));
}

#[test]
fn changing_mission_ends_a_carry_only_where_it_started() {
    let mut s = missions();
    s.command(item(1, 7, loose::HELD, 1));
    s.command(item(3, 7, loose::HELD, 1));
    s.take();
    s.command(Command::Instance { player: 1, instance: 9 });
    let messages = environment(&mut s);
    assert_eq!(messages.len(), 2);
    assert!(messages.iter().any(|(p, m)| *p == 2 && matches!(m, EntityMessage::Loose { model: 11, state: loose::GONE, .. })));
    assert!(messages.iter().any(|(p, m)| *p == 1 && matches!(m, EntityMessage::Loose { key: 7, state: loose::BACK, .. })));
    assert!(matches!(catch_up(&mut s)[..], [(1, EntityMessage::Loose { model: 13, state: loose::HELD, .. })]));
    s.departure(3);
    assert!(matches!(environment(&mut s)[..], [
        (1, EntityMessage::Loose { model: 13, state: loose::GONE, .. }),
        (4, EntityMessage::Loose { model: 13, state: loose::GONE, .. }),
    ]));
}

#[test]
fn expiry_does_not_reset_the_same_key_in_another_mission() {
    let mut s = missions();
    for player in [1, 3] {
        s.command(item(player, 7, loose::HELD, 1));
        s.command(item(player, 7, loose::REST, 2));
        s.tick += u64::from(310 * HZ);
    }
    s.take();
    assert!(matches!(catch_up(&mut s)[..], [
        (1, EntityMessage::Loose { model: 11, state: loose::BACK, .. }),
        (2, EntityMessage::Loose { model: 11, state: loose::BACK, .. }),
    ]));
    s.arrival(5, 9);
    assert!(matches!(catch_up(&mut s)[..], [(5, EntityMessage::Loose { model: 13, state: loose::REST, .. })]));
}

#[test]
fn a_replacement_arrival_leaves_no_owner_or_queued_event_behind() {
    let mut s = missions();
    s.command(item(1, 7, loose::HELD, 1));
    s.command(item(1, 7, loose::MOVING, 2));
    s.take();
    s.command(door(2, 3));
    s.arrival(1, 9);
    assert!(matches!(environment(&mut s)[..], [(2, EntityMessage::Loose { model: 11, state: loose::GONE, .. })]));
    assert!(catch_up(&mut s).is_empty());
}

#[test]
fn full_caches_cannot_evict_another_missions_scenery() {
    let mut s = missions();
    s.command(door(1, 1));
    s.command(item(1, 7, loose::HELD, 1));
    s.command(item(1, 7, loose::REST, 2));
    s.take();
    // Dépasser les deux plafonds sans dépasser 60 mouvements par seconde.
    for key in 1000..1520 {
        if key % 20 == 0 {
            s.tick += u64::from(HZ);
        }
        s.command(Command::Door { player: 3, door: key, time_ms: 3, ratio: DOOR_BROKEN });
        if key < 1260 {
            s.command(item(3, key, loose::HELD, 1));
            s.command(item(3, key, loose::REST, 2));
        }
    }
    assert!(environment(&mut s).iter().all(|(p, _)| *p == 3 || *p == 4));
    s.arrival(5, 0);
    s.arrival(6, 9);
    let messages = catch_up(&mut s);
    assert!(matches!(&messages[..2], [
        (5, EntityMessage::Door { door: 7, ratio: DOOR_BROKEN, .. }),
        (5, EntityMessage::Loose { key: 7, model: 11, state: loose::REST, .. }),
    ]));
    assert_eq!(messages.iter().filter(|(_, m)| matches!(m, EntityMessage::Door { .. })).count(), 512);
    assert_eq!(messages.iter().filter(|(_, m)| matches!(m, EntityMessage::Loose { .. })).count(), 256);
}
