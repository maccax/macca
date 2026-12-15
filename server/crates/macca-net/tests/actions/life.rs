//! Personnage distant entre deux vies. Les deux hôtes sont sans rendu.
use super::*;

fn observe(b: &Client, id: NetId, wanted: ClipPair, mode: Option<u8>) {
    let (mut phone, mut clips) = (false, false);
    let start = Instant::now();
    while !phone || !clips {
        let (_, message) = b.received.recv_timeout(DELAY.saturating_sub(start.elapsed())).expect("geste absent");
        match message {
            EntityMessage::Act { ped, act } if ped == id => {
                assert_eq!(act, acts::phone(mode));
                phone = true;
            }
            EntityMessage::Clips { ped, clips: pair, .. } if ped == id => {
                assert_eq!(pair, wanted);
                clips = true;
            }
            _ => {}
        }
    }
}

pub(super) fn change(a: &Client, b: &Client, slot: u16, seq: &mut u32, x: f32, gait: Gait) -> u32 {
    let start = Instant::now();
    // Le destinataire numérote lui-même les poses compactes qu'il reçoit.
    let first = b.game.link.poses().read_remote(slot).unwrap().latest().unwrap().header().sequence;
    loop {
        assert!(start.elapsed() < DELAY, "pose absente à {x}, {gait:?}, après {first}, dernière pose de {:?} vue par B {:?}",
            a.ped, b.game.link.poses().read_remote(slot).ok().and_then(|s| s.latest().copied()));
        *seq += 1;
        if let Some(at) = a.sample_with_gait(*seq, x, gait)
            && let Ok(state) = b.game.link.poses().read_remote(slot)
            && state.netid == a.ped
            && let Some(Pose::Ped(p)) = state.latest()
            && p.header.sequence > first && p.gait == gait && (p.position[0] - x).abs() < 0.02
        {
            return at;
        }
        std::thread::sleep(Duration::from_millis(16));
    }
}

#[test]
#[ignore = "serveur local et deux clients, changement de vie sous pertes"]
fn an_observer_sees_both_resets_and_only_the_new_gesture_after_respawn() {
    let d = tempfile::tempdir().unwrap();
    let (_server, address, key) = start(d.path());
    let profile = Profile::half(Duration::from_millis(60), Duration::from_millis(100), 0.03, 0.10);
    let relay = Relay::launch(address, profile, profile, 87).unwrap();
    let a = Client::connect(address, &key, &d.path().join("a"));
    let b = Client::connect(relay.address(), &key, &d.path().join("b"));
    let mut seq = 0;
    let (_, slot) = meet(&a, &b, &mut seq);
    let poses = a.game.link.poses();
    let clips = |time_ms, clips| poses.send_entity(&EntityMessage::Clips { ped: NetId::NONE, time_ms, clips }).unwrap();
    let phone = || poses.send_entity(&EntityMessage::Act { ped: NetId::NONE, act: acts::phone(Some(1)) }).unwrap();
    let old = change(&a, &b, slot, &mut seq, 11.0, Gait::Run);
    clips(old, layers());
    phone();
    observe(&b, a.ped, layers(), Some(1));
    change(&a, &b, slot, &mut seq, 11.0, Gait::Dead);
    observe(&b, a.ped, ClipPair::NONE, None);
    let new = change(&a, &b, slot, &mut seq, 32.0, Gait::Run);
    // Un geste antérieur retardé précède le premier geste de la nouvelle vie.
    let current = ClipPair::single(layers().0[1]);
    clips(old, layers());
    clips(new, current);
    phone();
    observe(&b, a.ped, current, Some(1));
    println!("Réapparition à 21 m, téléphone et deux couches arrêtés, ancien geste écarté. Relais {:?}", relay.counters());
}

// La tenue passe sur le même flux fiable. Elle délimite la série même pour
// un observateur qui ne doit recevoir aucun événement individuel.
fn points_before(client: &Client, sender: NetId, marker: u32) -> Vec<u16> {
    let mut points = Vec::new();
    client.wait_for("fin de série", |m| match *m {
        EntityMessage::Look { ped, outfit, .. } => ped == sender && outfit == marker,
        EntityMessage::Hit { ped, from, damage, .. } | EntityMessage::HitAt { ped, from, damage, .. } => {
            assert_eq!((ped, from), (client.ped, sender));
            points.push(damage);
            false
        }
        _ => false,
    });
    points
}

#[test]
#[ignore = "serveur local, trois clients, coupure et changement de mission"]
fn individual_points_stay_ordered_and_private_across_a_cut_and_instance_move() {
    let d = tempfile::tempdir().unwrap();
    let (_server, address, key) = start(d.path());
    let profile = Profile::half(Duration::from_millis(60), Duration::from_millis(100), 0.03, 0.10);
    let relay = Relay::launch(address, profile, profile, 172).unwrap();
    let a = Client::connect(address, &key, &d.path().join("a"));
    let mut b = Client::connect(relay.address(), &key, &d.path().join("b"));
    let mut seq = 0;
    let (from_b, from_a) = meet(&a, &b, &mut seq);
    let c = Client::connect(address, &key, &d.path().join("c"));
    meet(&a, &c, &mut seq);
    let poses = a.game.link.poses();
    let target = b.ped;
    let point = |damage| poses.send_entity(&EntityMessage::Hit { ped: target, from: NetId::NONE, damage, weapon: 0 }).unwrap();
    let mark = |outfit| poses.send_entity(&EntityMessage::Look { ped: NetId::NONE, outfit, weapon: 0 }).unwrap();

    relay.cut(true);
    for n in 1..=8 {
        point(n);
    }
    mark(77);
    assert!(points_before(&c, a.ped, 77).is_empty());
    std::thread::sleep(Duration::from_millis(200));
    relay.cut(false);
    assert_eq!(points_before(&b, a.ped, 77), [1, 2, 3, 4, 5, 6, 7, 8]);
    mark(78);
    assert!(points_before(&b, a.ped, 78).is_empty());
    assert!(points_before(&c, a.ped, 78).is_empty());

    separate(&a, &mut b, from_b, from_a);
    point(9);
    mark(79);
    assert!(points_before(&c, a.ped, 79).is_empty());
    // Le serveur a traité toute la série avant la demande de retour de B.
    b.game.command("changer");
    b.wait_for("retour dans la première mission", |m| {
        assert!(!matches!(m, EntityMessage::Hit { .. } | EntityMessage::HitAt { .. }), "événement reçu hors instance");
        matches!(m, EntityMessage::Ownership { netid, epoch, .. } if *netid == b.ped && *epoch > b.epoch)
    });
    println!("PvP, huit événements ordonnés, témoin et autre instance épargnés. Relais {:?}", relay.counters());
}

// Même arrondi que SceneTime::ms dans le pont. Pour la cible, prendre l'en-tête
// effectivement lu dans sa case distante, jamais l'heure d'émission de change().
fn scene_ms(client: &Client, observed: Option<Header>) -> u32 {
    let start = Instant::now();
    loop {
        if let Some(clock) = client.game.layer.get().unwrap().server_clock()
            && let Some(hz) = clock.hz()
            && let Some((tick, offset)) = observed.map(|p| (u64::from(p.tick), p.offset_us)).or_else(|| clock.now())
        {
            let us = (tick * 1_000_000).div_ceil(u64::from(hz)) + u64::from(offset);
            return (us / 1000) as u32;
        }
        assert!(start.elapsed() < DELAY, "horloge absente chez {:?}", client.ped);
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn observed_ms(viewer: &Client, actor: &Client, slot: u16, x: f32, gait: Gait) -> u32 {
    let state = viewer.game.link.poses().read_remote(slot).unwrap();
    let Some(Pose::Ped(p)) = state.latest() else { panic!("personnage absent de la case {slot}") };
    assert_eq!((state.netid, p.header.netid, p.header.epoch), (actor.ped, actor.ped, actor.epoch));
    assert_eq!(p.gait, gait);
    assert!((p.position[0] - x).abs() < 0.02);
    scene_ms(viewer, Some(p.header))
}

fn dated_before(client: &Client, sender: NetId, marker: u32) -> Vec<EntityMessage> {
    let mut events = Vec::new();
    client.wait_for("repère des interactions datées", |m| match *m {
        EntityMessage::Look { ped, outfit, .. } => ped == sender && outfit == marker,
        EntityMessage::HitAt { .. } | EntityMessage::Hit { .. } => {
            events.push(*m);
            false
        }
        _ => false,
    });
    events
}

fn observed_stamp(a: &Client, b: &Client, slot: u16, x: f32, gait: Gait) -> macca_sync::HitStamp {
    let start = Instant::now();
    loop {
        let target_ms = observed_ms(a, b, slot, x, gait);
        let time_ms = scene_ms(a, None);
        if time_ms.wrapping_sub(target_ms) < 1000 {
            return macca_sync::HitStamp { epoch: a.epoch, time_ms, target_epoch: b.epoch, target_ms };
        }
        assert!(start.elapsed() < DELAY, "vue de B hors fenêtre {target_ms} / {time_ms}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
#[ignore = "serveur local niveau 10, trois clients, coupure pendant la réapparition au même endroit"]
fn dated_interactions_cannot_cross_a_respawn_at_the_same_position() {
    use macca_sync::HitStamp;

    let d = tempfile::tempdir().unwrap();
    let (_server, address, key) = start(d.path());
    // Couper uniquement A. C peut encore constater la mort puis le retour de B
    // sur la voie rapide avant que le serveur reçoive l'ancienne intention de A.
    let profile = Profile::half(Duration::from_millis(60), Duration::from_millis(100), 0.0, 0.0);
    let relay = Relay::launch(address, profile, profile, 173).unwrap();
    let a = Client::connect(relay.address(), &key, &d.path().join("a"));
    let b = Client::connect(address, &key, &d.path().join("b"));
    let mut seq = 0;
    let (in_a, _) = meet(&a, &b, &mut seq);
    let c = Client::connect(address, &key, &d.path().join("c"));
    let (_, in_c) = meet(&b, &c, &mut seq);
    let poses = a.game.link.poses();
    let mark = |outfit| poses.send_entity(&EntityMessage::Look { ped: NetId::NONE, outfit, weapon: 0 }).unwrap();
    let event = |from, damage, stamp| EntityMessage::HitAt { ped: b.ped, from, damage, weapon: 0, stamp };
    let send = |n, stamp| poses.send_entity(&event(NetId::NONE, n, stamp)).unwrap();
    let stamp = |x, gait| observed_stamp(&a, &b, in_a, x, gait);
    let series = |marker, expected: &[EntityMessage]| {
        assert_eq!(dated_before(&b, a.ped, marker), expected, "chez B avant {marker}");
        assert!(dated_before(&c, a.ped, marker).is_empty(), "interaction privée chez C avant {marker}");
    };

    change(&b, &a, in_a, &mut seq, 13.0, Gait::Run);
    let first = stamp(13.0, Gait::Run);
    send(11, first);
    mark(81);
    series(81, &[event(a.ped, 11, first)]);

    let x = 14.0;
    change(&b, &a, in_a, &mut seq, x, Gait::Run);
    let old = stamp(x, Gait::Run);
    let blocked = relay.counters().cuts;
    let start = Instant::now();
    relay.cut(true);
    send(12, old);
    mark(82);
    while relay.counters().cuts == blocked || (scene_ms(&b, None).wrapping_sub(old.time_ms) as i32) <= 0 {
        assert!(start.elapsed() < Duration::from_millis(500), "coupure sans effet");
        std::thread::sleep(Duration::from_millis(2));
    }
    change(&b, &c, in_c, &mut seq, x, Gait::Dead);
    let dead = observed_ms(&c, &b, in_c, x, Gait::Dead);
    change(&b, &c, in_c, &mut seq, x, Gait::Run);
    let back = observed_ms(&c, &b, in_c, x, Gait::Run);
    relay.cut(false);
    let cut = start.elapsed();
    assert!(cut < Duration::from_secs(1));
    assert!(dead.wrapping_sub(old.time_ms) as i32 > 0 && back.wrapping_sub(dead) as i32 > 0);
    series(82, &[]);

    // Une autre allure fait publier une nouvelle capture de B sans le déplacer.
    // Isoler la vue périmée avec une date d'action qui, elle, est récente.
    change(&b, &a, in_a, &mut seq, x, Gait::Walk);
    let current = stamp(x, Gait::Walk);
    assert!(current.target_ms.wrapping_sub(back) as i32 > 0);
    send(13, HitStamp { target_ms: old.target_ms, ..current });
    send(14, current);
    mark(83);
    series(83, &[event(a.ped, 14, current)]);
    let age = scene_ms(&b, None).wrapping_sub(old.target_ms);
    assert!(age < 1000, "l'âge seul pourrait expliquer le rejet de l'ancienne vue, {age} ms");
    mark(84);
    series(84, &[]);
    println!("Même mandat, x={x}, ancienne vue={old:?}, mort={dead}, retour={back}, nouvelle vue={current:?}, âge={age} ms, coupure={cut:?}, relais {:?}", relay.counters());
}

#[test]
#[ignore = "serveur local niveau 10, la cible revient pendant sa propre coupure"]
fn a_return_hidden_from_the_server_still_fences_a_reliable_delivery() {
    let d = tempfile::tempdir().unwrap();
    let (_server, address, key) = start(d.path());
    let profile = Profile::half(Duration::from_millis(60), Duration::from_millis(100), 0.03, 0.10);
    let relay = Relay::launch(address, profile, profile, 1731).unwrap();
    let a = Client::connect(address, &key, &d.path().join("a"));
    let b = Client::connect(relay.address(), &key, &d.path().join("b"));
    let mut seq = 0;
    let (in_a, _) = meet(&a, &b, &mut seq);
    let c = Client::connect(address, &key, &d.path().join("c"));
    meet(&a, &c, &mut seq);
    let poses = a.game.link.poses();
    let send = |damage, stamp, marker| {
        poses.send_entity(&EntityMessage::HitAt { ped: b.ped, from: NetId::NONE, damage, weapon: 0, stamp }).unwrap();
        poses.send_entity(&EntityMessage::Look { ped: NetId::NONE, outfit: marker, weapon: 0 }).unwrap();
        assert!(dated_before(&c, a.ped, marker).is_empty());
    };
    let read = |damage, stamp, marker| {
        let messages = dated_before(&b, a.ped, marker);
        assert_eq!(messages, [EntityMessage::HitAt { ped: b.ped, from: a.ped, damage, weapon: 0, stamp }]);
        let EntityMessage::HitAt { stamp, .. } = messages[0] else { unreachable!() };
        stamp
    };
    change(&b, &a, in_a, &mut seq, 13.0, Gait::Run);
    let first = observed_stamp(&a, &b, in_a, 13.0, Gait::Run);
    let blocked = relay.counters().cuts;
    relay.cut(true);
    let start = Instant::now();
    send(21, first, 91);
    // La lecture d'horloge est non bloquante, y compris pendant une publication.
    // Comme le pont, attendre une date disponible avant d'écrire une nouvelle pose.
    let sample = |number, gait| loop {
        if let Some(at) = b.sample_with_gait(number, 13.0, gait) {
            break at;
        }
        assert!(start.elapsed() < DELAY, "horloge de B indisponible pendant la coupure");
        std::thread::sleep(Duration::from_millis(2));
    };
    // C a reçu le repère. Le serveur a donc traité l'événement avant la mort.
    let dead = sample(seq + 1, Gait::Dead);
    while relay.counters().cuts == blocked || (scene_ms(&b, None).wrapping_sub(dead) as i32) < 120 {
        assert!(start.elapsed() < DELAY, "la coupure n'a pas retenu les poses");
        std::thread::sleep(Duration::from_millis(2));
    }
    let back = sample(seq + 2, Gait::Run);
    seq += 2;
    assert!(back.wrapping_sub(dead) as i32 > 0 && dead.wrapping_sub(first.target_ms) as i32 > 0);
    let cut = start.elapsed();
    relay.cut(false);
    let old = read(21, first, 91);
    assert!(!old.targets(b.epoch, Some(back)), "l'ancienne vie a survécu au retour");

    change(&b, &a, in_a, &mut seq, 13.0, Gait::Walk);
    let fresh = observed_stamp(&a, &b, in_a, 13.0, Gait::Walk);
    send(22, fresh, 92);
    assert!(read(22, fresh, 92).targets(b.epoch, Some(back)));
    println!("Retour local, vue={}, mort={dead}, retour={back}, nouvelle vue={}, coupure={cut:?}, relais {:?}",
        old.target_ms, fresh.target_ms, relay.counters());
}
