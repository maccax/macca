//! Objet tenu et geste du téléphone, sur la voie fiable. Deux hôtes sans rendu
//! et un témoin QUIC qui n'annonce que le niveau précédent du protocole.
use super::*;
use macca_network::{ClientEndpoint, PublicKey, Settings};
use macca_resources::{time::ServerClock, transport::{Message, Target, Transport}};
use macca_sync::{Held, HeldItem, READS_CARRY_AT};

fn clock(client: &Client) -> ServerClock {
    let start = Instant::now();
    loop {
        if let Some(c) = client.game.layer.get().unwrap().server_clock()
            && c.now().is_some() && c.hz().is_some()
        {
            return c;
        }
        assert!(start.elapsed() < DELAY, "horloge absente chez {:?}", client.ped);
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn poll_old(link: &mut ClientEndpoint) -> Option<EntityMessage> {
    match link.receive()?.1 {
        Message::Entity { payload } => Some(EntityMessage::from_bytes(&payload).unwrap()),
        Message::Kick { reason } => panic!("témoin déconnecté, {reason}"),
        _ => None,
    }
}

fn read_old(link: &mut ClientEndpoint, start: Instant) -> EntityMessage {
    loop {
        assert!(start.elapsed() < DELAY, "message absent chez le témoin de niveau précédent");
        if let Some(m) = poll_old(link) { return m; }
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn previous_level(address: SocketAddr, key: &str, actor: &Client) -> ClientEndpoint {
    let server: PublicKey = key.parse().unwrap();
    let mut link = ClientEndpoint::connect(address, server.pinned(), Settings::default()).unwrap();
    link.send(Target::Server, Message::Arrival { name: "Temoin".to_owned(), identifiers: Vec::new() }).unwrap();
    let start = Instant::now();
    let (netid, epoch) = loop {
        if let EntityMessage::Welcome { netid, epoch } = read_old(&mut link, start) {
            break (netid, epoch);
        }
    };
    // Même grille de temps, sans lancer un troisième programme réseau qui
    // annoncerait automatiquement le niveau courant à chaque nouvelle pose.
    let c = clock(actor);
    let mut sequence = 0;
    let mut next = Instant::now();
    while !matches!(poll_old(&mut link), Some(EntityMessage::Create { netid, .. }) if netid == actor.ped) {
        assert!(start.elapsed() < DELAY, "acteur hors de portée du témoin précédent");
        if Instant::now() >= next && let Some((tick, offset_us)) = c.now() {
            sequence += 1;
            let pose = Pose::Ped(PedPose {
                header: Header { netid, epoch, sequence, tick: tick as u32, offset_us },
                flags: 0, gait: Gait::Still, heading: 0, position: [14.0, 100.0, 30.0], velocity: [0; 3],
            });
            let mut batch = macca_sync::write_batch(0, &[pose]).unwrap();
            batch[2] = READS_CARRY_AT - 1;
            assert_eq!(macca_sync::read_batch(&batch).unwrap().0.reads, READS_CARRY_AT - 1);
            link.fast_lane().send(&batch).unwrap();
            next = Instant::now() + Duration::from_millis(50);
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    link
}

fn publish(actor: &Client, message: EntityMessage) {
    let start = Instant::now();
    while let Err(e) = actor.game.link.poses().send_entity(&message) {
        assert!(start.elapsed() < DELAY, "envoi impossible, {e}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn change(actor: &Client, seq: &mut u32, epoch: u32, held: Held, mode: Option<u8>) -> [EntityMessage; 2] {
    *seq += 1;
    let start = Instant::now();
    let time_ms = loop {
        if let Some(at) = actor.sample(*seq, 10.0) { break at; }
        assert!(start.elapsed() < DELAY, "pose de l'acteur absente");
        std::thread::sleep(Duration::from_millis(2));
    };
    let messages = |ped| [
        EntityMessage::HeldAt { ped, held, epoch, time_ms },
        EntityMessage::PhoneAt { ped, act: acts::phone(mode), epoch, time_ms },
    ];
    for message in messages(NetId::NONE) {
        publish(actor, message);
    }
    messages(actor.ped)
}

fn undated(m: EntityMessage) -> EntityMessage {
    match m {
        EntityMessage::HeldAt { ped, held, .. } => EntityMessage::Held { ped, held },
        EntityMessage::PhoneAt { ped, act, .. } => EntityMessage::Act { ped, act },
        _ => m,
    }
}

// La tenue délimite la série sur le même flux, y compris lorsque rien ne doit arriver.
fn through(actor: NetId, marker: u32, mut read: impl FnMut(Instant) -> (Instant, EntityMessage)) -> Vec<(Instant, EntityMessage)> {
    let start = Instant::now();
    let mut observed = Vec::new();
    loop {
        let (at, m) = read(start);
        match m {
            EntityMessage::Look { ped, outfit, .. } if ped == actor && outfit == marker => return observed,
            EntityMessage::HeldAt { .. } | EntityMessage::PhoneAt { .. }
            | EntityMessage::Held { .. } | EntityMessage::Act { .. } => observed.push((at, m)),
            _ => {}
        }
    }
}

fn check(actor: &Client, viewer: &Client, old: &mut ClientEndpoint, marker: u32, expected: &[EntityMessage], previous: &[EntityMessage]) {
    publish(actor, EntityMessage::Look { ped: NetId::NONE, outfit: marker, weapon: 0 });
    let got = through(actor.ped, marker, |start| {
        viewer.received.recv_timeout(DELAY.saturating_sub(start.elapsed())).expect("repère du téléphone")
    });
    assert_eq!(got.iter().map(|&(_, m)| m).collect::<Vec<_>>(), expected, "chez le témoin moderne avant {marker}");
    // Heure de l'appel à Host::entity, en retirant le temps passé dans le canal du banc.
    // Positif si l'événement a déjà dépassé sa date d'affichage à réception.
    let c = clock(viewer);
    let mut offsets = Vec::new();
    for (arrival, message) in got {
        if let EntityMessage::HeldAt { time_ms, .. } | EntityMessage::PhoneAt { time_ms, .. } = message {
            let local = c.local_us().saturating_sub(arrival.elapsed().as_micros() as u64);
            if let (Some((tick, offset)), Some(hz)) = (c.at(local), c.hz()) {
                let us = (tick * 1_000_000).div_ceil(u64::from(hz)) + u64::from(offset);
                offsets.push(((us / 1000) as u32).wrapping_sub(time_ms.wrapping_add(100)) as i32);
            }
        }
    }
    if !offsets.is_empty() {
        println!("Série {marker}, arrivée moins affichage à 100 ms, écarts signés en ms {offsets:?}");
    }
    let legacy = through(actor.ped, marker, |start| (Instant::now(), read_old(old, start)));
    assert_eq!(legacy.into_iter().map(|(_, m)| m).collect::<Vec<_>>(), previous, "chez le témoin précédent avant {marker}");
}

#[test]
#[ignore = "serveur local, objet et téléphone datés, deux niveaux de protocole et retour en portée"]
fn held_item_and_phone_keep_their_capture_time_until_reentry() {
    let d = tempfile::tempdir().unwrap();
    let (_server, address, key) = start(d.path());
    let profile = Profile::half(Duration::from_millis(60), Duration::from_millis(100), 0.03, 0.10);
    let relay = Relay::launch(address, profile, profile, 183).unwrap();
    let a = Client::connect(address, &key, &d.path().join("a"));
    let mut b = Client::connect(relay.address(), &key, &d.path().join("b"));
    let mut seq = 0;
    let (from_b, from_a) = meet(&a, &b, &mut seq);
    let mut old = previous_level(address, &key, &a);
    let item = HeldItem { model: 0x1122_3344_5566_7788, bone: 0xb35a_ba83, offset: [-12, 0, 350], turn: 0x89ab_cdef };
    let held = Held::from_slice(&[item]);
    let second = HeldItem { offset: [31, -28, 7], turn: 0x4321_1234, ..item };
    let phone = HeldItem {
        model: macca_sync::PHONE_MODEL, bone: 0xa49b_bd43, offset: [103, 22, 53],
        turn: macca_sync::pack_turn([-0.7098, 0.0337, -0.4913, 0.5036]),
    };
    let shifted = Held::from_slice(&[second, phone]);
    let begin = change(&a, &mut seq, a.epoch, held, Some(1));
    std::thread::sleep(Duration::from_millis(30));
    let next = change(&a, &mut seq, a.epoch, shifted, Some(3));
    let active = [begin[0], begin[1], next[0], next[1]];
    let mut legacy = active.map(undated);
    let neutral = HeldItem { bone: 0x3331_f5d7, offset: [0; 3], turn: macca_sync::pack_turn([0., 0., 0., 1.]), ..phone };
    legacy[2] = EntityMessage::Held { ped: a.ped, held: Held::from_slice(&[second, neutral]) };
    check(&a, &b, &mut old, 91, &active, &legacy);

    // Une date récente ne suffit pas si le mandat ne correspond pas à celui du joueur.
    change(&a, &mut seq, a.epoch + 1, Held::default(), None);
    check(&a, &b, &mut old, 92, &[], &[]);

    separate(&a, &mut b, from_b, from_a);
    b.switch();
    b.wait_for("retour de l'acteur", |m| matches!(m, EntityMessage::Create { netid, .. } if *netid == a.ped));
    // La nouvelle copie prend l'état courant sans rejouer les transitions passées.
    check(&a, &b, &mut old, 93, &next.map(undated), &[]);

    relay.cut(true);
    let stop = change(&a, &mut seq, a.epoch, Held::default(), None);
    std::thread::sleep(Duration::from_millis(85));
    relay.cut(false);
    check(&a, &b, &mut old, 94, &stop, &stop.map(undated));

    // Les premières captures du bon mandat ne doivent plus pouvoir annuler le retrait.
    let EntityMessage::HeldAt { time_ms, epoch, .. } = begin[0] else { unreachable!() };
    publish(&a, EntityMessage::HeldAt { ped: NetId::NONE, held, epoch, time_ms });
    publish(&a, EntityMessage::PhoneAt { ped: NetId::NONE, act: acts::phone(Some(1)), epoch, time_ms });
    check(&a, &b, &mut old, 95, &[], &[]);
    println!("Objet et téléphone, RTT 60 à 100 ms, relais du témoin moderne {:?}", relay.counters());
}
