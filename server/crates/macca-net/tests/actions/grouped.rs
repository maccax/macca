//! Quatre joueurs indépendants. Le cinquième est le seul à traverser le relais.
use super::*;

fn capture(actors: &[Client], sequence: &mut u32) -> Vec<u32> {
    *sequence += 1;
    let start = Instant::now();
    actors.iter().enumerate().map(|(i, actor)| loop {
        if let Some(at) = actor.sample(*sequence, 10.0 + i as f32) { break at; }
        assert!(start.elapsed() < DELAY, "horloge du joueur {i}");
        std::thread::sleep(Duration::from_millis(2));
    }).collect()
}

fn broadcast(actors: &[Client], times: Vec<u32>, clips: ClipPair, witness: &Client, cut: Option<&Relay>) -> Vec<u128> {
    let mut expected = Vec::new();
    if let Some(relay) = cut { relay.cut(true); }
    let sent = Instant::now();
    for (actor, time_ms) in actors.iter().zip(times) {
        actor.game.link.poses().send_entity(&EntityMessage::Clips { ped: NetId::NONE, time_ms, clips }).unwrap();
        expected.push(EntityMessage::Clips { ped: actor.ped, time_ms, clips });
    }
    if let Some(relay) = cut {
        std::thread::sleep(Duration::from_millis(85));
        relay.cut(false);
    }
    let mut delays = vec![];
    while !expected.is_empty() {
        let (seen, message) = witness.received.recv_timeout(DELAY.saturating_sub(sent.elapsed())).expect("geste absent");
        if !matches!(message, EntityMessage::Clips { .. } | EntityMessage::Clip { .. }) { continue; }
        // L'ordre d'arrivée des quatre sources au serveur est libre. L'état de chacune doit arriver une seule fois.
        let i = expected.iter().position(|m| *m == message).unwrap_or_else(|| panic!("geste inattendu ou doublon {message:?}"));
        expected.swap_remove(i);
        delays.push(seen.duration_since(sent).as_millis());
    }
    delays
}

#[test]
#[ignore = "cinq processus macca-net et trois coupures de 85 ms à 400 ms aller-retour"]
fn four_independent_players_stop_at_the_same_witness() {
    let d = tempfile::tempdir().unwrap();
    let (_server, address, key) = start(d.path());
    let profile = Profile { min_delay: Duration::from_millis(200), max_delay: Duration::from_millis(200), ..Profile::PERFECT };
    let relay = Relay::launch(address, profile, profile, 237).unwrap();
    let witness = Client::connect(relay.address(), &key, &d.path().join("temoin"));
    let mut seq = 0;
    let mut actors = vec![];
    for i in 0..4 {
        let actor = Client::connect(address, &key, &d.path().join(format!("acteur-{i}")));
        meet(&actor, &witness, &mut seq);
        actors.push(actor);
    }
    for clip in 1..=4 {
        let gesture = Clip { dict: 71, clip, phase: 0.1, rate: 1.0, speed: 0.25, flags: clip_flags::LOOP, filter: 0 };
        broadcast(&actors, capture(&actors, &mut seq), ClipPair::single(gesture), &witness, None);
        if clip == 4 { break; }
        let before = relay.counters().cuts;
        let delays = broadcast(&actors, capture(&actors, &mut seq), ClipPair::NONE, &witness, Some(&relay));
        assert!(relay.counters().cuts > before);
        println!("Quatre acteurs, série {clip}, arrêts vus par le témoin en ms {delays:?}, cumul {:?}", relay.counters());
    }
}
