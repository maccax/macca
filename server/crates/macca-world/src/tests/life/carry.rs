use super::*;
use macca_sync::{Held, HeldItem};

fn item(model: u64) -> Held {
    Held::from_slice(&[HeldItem { model, ..Default::default() }])
}

fn objects(time_ms: u32, held: Held) -> Command {
    Command::HeldAt { player: 1, held, epoch: 1, time_ms }
}

fn phone(time_ms: u32, mode: Option<u8>) -> Command {
    Command::PhoneAt { player: 1, act: acts::phone(mode), epoch: 1, time_ms }
}

#[test]
fn timed_items_and_gesture_keep_separate_dates_and_downgrade_per_viewer() {
    let mut s = room();
    let ped = s.peds[&1];
    let (at, held, act) = (now(&s), item(5), acts::phone(Some(9)));
    s.command(objects(at, held));
    s.command(phone(at - 10, Some(9)));
    let got = s.take();
    assert_eq!(got.len(), 4);
    assert!(got.contains(&(2, EntityMessage::HeldAt { ped, held, time_ms: at, epoch: 1 })));
    assert!(got.contains(&(2, EntityMessage::PhoneAt { ped, act, time_ms: at - 10, epoch: 1 })));
    assert!(got.contains(&(3, EntityMessage::Held { ped, held })));
    assert!(got.contains(&(3, EntityMessage::Act { ped, act })));
    // Pas de renvoi aux témoins pour une liste inchangée, mais sa nouvelle date compte.
    s.command(objects(at + 15, held));
    s.command(objects(at + 14, Held::default()));
    s.command(phone(at - 11, None));
    assert!(s.take().is_empty());
    s.command(objects(at + 15, Held::default()));
    s.command(phone(at + 13, None));
    assert_eq!(s.take().len(), 4);
    s.command(objects(at, held));
    s.command(phone(at, Some(9)));
    assert!(s.take().is_empty());
    s.command(Command::Resume { player: 2 });
    s.tick();
    assert!(!s.take().iter().any(|(_, m)| matches!(m, EntityMessage::Held { .. } | EntityMessage::HeldAt { .. }
        | EntityMessage::PhoneAt { .. } | EntityMessage::Act { .. })));
}

#[test]
fn phone_grip_follows_each_viewer_on_change_and_on_reentry() {
    use macca_sync::{PHONE_HANDS, PHONE_MODEL, READS_PHONE_PALM};
    let mut s = room();
    let ped = s.peds[&1];
    s.arrival(5, 0);
    s.reads.insert(5, READS_PHONE_PALM - 1);
    s.place_at(5, [0.0; 3]);
    s.tick_n(8);
    s.take();
    let hand = HeldItem { model: PHONE_MODEL, bone: PHONE_HANDS[1].1, offset: [103, 22, 53], turn: 123 };
    let held = Held::from_slice(&[hand]);
    let legacy = held.for_reader(0);
    assert_ne!(legacy, held);
    let time_ms = now(&s);
    s.command(objects(time_ms, held));
    let got = s.take();
    assert!(got.contains(&(2, EntityMessage::HeldAt { ped, held, epoch: 1, time_ms })));
    assert!(got.contains(&(5, EntityMessage::HeldAt { ped, held: legacy, epoch: 1, time_ms })));
    assert!(got.contains(&(3, EntityMessage::Held { ped, held: legacy })));
    // La prise change sans changer la main. Seul le lecteur 14 peut voir cette correction.
    let adjusted = Held::from_slice(&[HeldItem { offset: [108, 22, 53], turn: 456, ..hand }]);
    assert_eq!(adjusted.for_reader(0), legacy);
    s.command(objects(time_ms + 2, adjusted));
    assert_eq!(s.take(), [(2, EntityMessage::HeldAt { ped, held: adjusted, epoch: 1, time_ms: time_ms + 2 })]);
    s.command(objects(time_ms + 1, Held::default()));
    assert!(s.take().is_empty(), "la date de la correction reste acquise");
    // Une reprise de connexion conserve les voisins. Sortir réellement de
    // portée en changeant d'instance, puis recréer le personnage chez les trois témoins.
    s.command(Command::Instance { player: 1, instance: 7 });
    s.tick_n(8);
    let gone = s.take();
    s.command(Command::Instance { player: 1, instance: 0 });
    s.tick_n(8);
    let got = s.take();
    for (player, expected) in [(2, adjusted), (3, legacy), (5, legacy)] {
        assert!(gone.contains(&(player, EntityMessage::Remove { netid: ped })));
        let create = got.iter().position(|&(p, m)| p == player && matches!(m, EntityMessage::Create { netid, .. } if netid == ped)).unwrap();
        let items: Vec<_> = got.iter().enumerate().filter(|&(_, &(p, m))| p == player && matches!(m,
            EntityMessage::Held { ped: id, .. } | EntityMessage::HeldAt { ped: id, .. } if id == ped)).collect();
        assert_eq!(items.len(), 1, "{player} {got:?}");
        assert!(items[0].0 > create);
        assert_eq!(*items[0].1, (player, EntityMessage::Held { ped, held: expected }));
    }
}

#[test]
fn undated_grip_changes_preserve_hands_other_items_and_empty_transitions() {
    use macca_sync::{PHONE_HANDS, PHONE_MODEL};
    let mut s = room();
    let ped = s.peds[&1];
    let phone = HeldItem { model: PHONE_MODEL, bone: PHONE_HANDS[0].1, offset: [90, 0, 0], turn: 1 };
    let object = HeldItem { model: 123, ..phone };
    let mut send = |items: &[HeldItem], older: bool| {
        let held = Held::from_slice(items);
        s.command(Command::Held { player: 1, held });
        let got = s.take();
        assert!(got.contains(&(2, EntityMessage::Held { ped, held })));
        assert_eq!(got.contains(&(3, EntityMessage::Held { ped, held: held.for_reader(0) })), older);
        assert_eq!(got.len(), if older { 2 } else { 1 });
    };
    send(&[phone, object], true);
    let moved = HeldItem { turn: 2, ..phone };
    send(&[moved, object], false);
    let other_hand = HeldItem { bone: PHONE_HANDS[1].1, ..moved };
    send(&[other_hand, object], true);
    let shifted = HeldItem { offset: [92, 0, 0], ..object };
    send(&[HeldItem { turn: 3, ..other_hand }, shifted], true);
    send(&[shifted, other_hand], true);
    send(&[other_hand], true);
    send(&[], true);
    send(&[other_hand], true);
}

#[test]
fn timing_survives_wrap_and_delayed_empty_hands_without_reviving_an_expired_phone() {
    let mut s = room();
    s.tick = (1u64 << 32) * u64::from(HZ) / 1000 + 4;
    let at = now(&s);
    let before = at.wrapping_sub(100);
    s.command(objects(before, item(9)));
    s.command(phone(before, Some(1)));
    assert_eq!(s.take().len(), 4);
    s.command(phone(at, None));
    assert_eq!(s.take().len(), 2);
    s.command(phone(before, Some(1)));
    s.command(objects(at + 500, Held::default()));
    s.command(Command::HeldAt { player: 1, epoch: 2, time_ms: at, held: Held::default() });
    s.command(Command::PhoneAt { player: 1, epoch: 1, time_ms: at, act: acts::RELOAD });
    assert!(s.take().is_empty());
    s.tick += u64::from(HZ) * 10;
    s.command(phone(at + 1, Some(1)));
    assert!(s.take().is_empty());
    s.command(objects(at, Held::default()));
    assert_eq!(s.take().len(), 2);
}

#[test]
fn a_phone_in_flight_cannot_cross_a_life_change_or_a_switch_of_instance() {
    let mut s = room();
    let ped = s.peds[&1];
    let old = now(&s) - 1;
    s.command(phone(old, Some(9)));
    update(&mut s, Gait::Dead);
    s.tick();
    let got = s.take();
    assert!(!got.iter().any(|(_, m)| matches!(m, EntityMessage::PhoneAt { .. }) || old_action(m, ped)));
    assert!(got.contains(&(2, EntityMessage::Act { ped, act: acts::phone(None) })));
    update(&mut s, Gait::Walk);
    s.tick();
    s.take();
    s.command(phone(old, Some(9)));
    s.command(objects(old, item(8)));
    assert!(s.take().is_empty());
    s.command(phone(now(&s), Some(0)));
    s.command(objects(now(&s), item(7)));
    s.command(Command::Instance { player: 1, instance: 7 });
    let got = s.take();
    assert!(!got.iter().any(|(_, m)| matches!(m, EntityMessage::PhoneAt { .. } | EntityMessage::HeldAt { .. }
        | EntityMessage::Act { .. } | EntityMessage::Held { .. })));
    s.tick_n(8);
    s.take();
    s.command(phone(now(&s), Some(9)));
    s.command(Command::HeldAt { player: 1, epoch: 2, time_ms: old, held: Held::default() });
    assert!(s.take().is_empty());
    s.command(Command::PhoneAt { player: 1, epoch: 2, time_ms: now(&s), act: acts::phone(Some(1)) });
    assert!(s.take().iter().any(|(p, m)| *p == 4 && matches!(m, EntityMessage::PhoneAt { epoch: 2, .. })));
}
