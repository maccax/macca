//! Seules les positions du passager s'interrompent. Le corps traverse les
//! datagrammes et les deux anneaux, les doigts passent par la suite fiable.
use super::*;
use macca_sync::{Body, Frame, Hands, BODY_BONES, HAND_ANGLES};

fn bodies(client: &Client, source: NetId) -> Receiver<Body> {
    let (sender, received) = channel();
    client.game.link.receive_bodies(Box::new(move |bytes| {
        if let Ok(EntityMessage::Body { ped, body }) = EntityMessage::from_bytes(bytes)
            && ped == source
        {
            let _ = sender.send(body);
        }
    }));
    received
}

fn fingers(client: &Client, source: NetId) -> Vec<Hands> {
    client.received.try_iter().filter_map(|(_, message)| match message {
        EntityMessage::Hands { ped, hands } if ped == source => Some(hands),
        _ => None,
    }).collect()
}

pub(super) fn sitting(time_ms: u32) -> Body {
    let mut turns = [macca_sync::pack_turn([0.0, 0.0, 0.0, 1.0]); BODY_BONES];
    let (s, c) = (time_ms as f32 * 0.001).sin_cos();
    turns[5] = macca_sync::pack_turn([s, 0.0, 0.0, c]);
    Body { frame: Frame::Ped, time_ms, root: [0; 3], turns, grip: None }
}

#[test]
#[ignore = "un véhicule, un témoin, trois programmes réseau sans rendu"]
fn seated_gestures_follow_the_car_during_a_position_gap() {
    let d = tempfile::tempdir().unwrap();
    let (_server, address, key) = start_with_config(d.path(), "set sync_speedCheck correct\n");
    let a = Client::connect(address, &key, &d.path().join("a"));
    let profile = Profile::half(Duration::from_millis(40), Duration::from_millis(60), 0.0, 0.0);
    let relay = Relay::launch(address, profile, profile, 209).unwrap();
    let b = Client::connect(relay.address(), &key, &d.path().join("b"));
    let mut seq = 0;
    let (slot, _) = meet(&a, &b, &mut seq);
    let c = Client::connect(address, &key, &d.path().join("c"));
    meet(&a, &c, &mut seq);
    let (id, epoch, _) = vehicle(&a, &b);
    c.wait_for("passager au départ", |m| *m == EntityMessage::Seat { ped: b.ped, vehicle: id, seat: 0 });
    let (driver, witness) = (bodies(&a, b.ped), bodies(&c, b.ped));
    let (ca, cb) = (clock(&a), clock(&b));
    // Contrôle positif des deux circuits chez le témoin immobile avant le départ.
    let start = Instant::now();
    let mut initial = None;
    let mut ready = false;
    loop {
        if let Some(bt) = cb.now() {
            let time_ms = (scene_us(bt) / 1000) as u32;
            if initial.is_none() {
                let hands = Hands { time_ms, angles: [1; HAND_ANGLES], grips: [None; 2] };
                b.game.link.poses().send_entity(&EntityMessage::Hands { ped: b.ped, hands }).unwrap();
                initial = Some(hands);
            }
            let body = sitting(time_ms);
            b.game.link.poses().send_entity(&EntityMessage::Body { ped: b.ped, body }).unwrap();
        }
        std::thread::sleep(Duration::from_millis(40));
        ready |= initial.is_some_and(|h| fingers(&c, b.ped).contains(&h));
        if ready && witness.try_recv().is_ok() { break; }
        assert!(start.elapsed() < DELAY, "le témoin ne voit pas les gestes au départ");
    }
    let mut sent = Vec::new();
    let mut dates = Vec::new();
    let mut origin = None;
    let mut last = 0.0;
    let mut next = 0;
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(1400) {
        let us = start.elapsed().as_micros() as u64;
        if us >= next && let (Some(at), Some(bt)) = (ca.now(), cb.now()) {
            let t = scene_us(at);
            let elapsed = t.saturating_sub(*origin.get_or_insert(t));
            let y = 100.0 + elapsed as f32 * SPEED as f32 / 1e6;
            let header = Header { netid: id, epoch, sequence: seq + 1, tick: at.0 as u32, offset_us: at.1 };
            let v = VehiclePose { header, position: [10.0, y, 30.0], velocity: [0, 8333, 0], ..Default::default() };
            seq += 1;
            a.game.link.poses().write_local(LOCAL_VEHICLE, &Pose::Vehicle(v)).unwrap();
            seated(&a, &v, at, seq, false);
            if us < 200_000 { seated(&b, &v, bt, seq, true); }
            if us < 800_000 {
                driver.try_iter().for_each(drop);
                witness.try_iter().for_each(drop);
                fingers(&a, b.ped);
                fingers(&c, b.ped);
            }
            if (850_000..1_250_000).contains(&us) {
                let time_ms = (scene_us(bt) / 1000) as u32;
                let body = sitting(time_ms);
                let hands = Hands { time_ms, angles: [sent.len() as i8; HAND_ANGLES], grips: [None; 2] };
                b.game.link.poses().send_entity(&EntityMessage::Body { ped: b.ped, body }).unwrap();
                b.game.link.poses().send_entity(&EntityMessage::Hands { ped: b.ped, hands }).unwrap();
                sent.push(hands);
                dates.push(time_ms);
            }
            last = y;
            next = ((us * 30 / 1_000_000 + 1) * 1_000_000).div_ceil(30);
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    let mut seen = Vec::new();
    let start = Instant::now();
    loop {
        seen.extend(fingers(&a, b.ped));
        if seen.len() >= sent.len() || start.elapsed() >= Duration::from_secs(1) { break; }
        std::thread::sleep(Duration::from_millis(5));
    }
    let at_start = fingers(&c, b.ped);
    let poses = driver.try_iter().collect::<Vec<_>>();
    let away = witness.try_iter().count();
    let state = a.game.link.poses().read_remote(slot).unwrap();
    assert_eq!(state.netid, b.ped);
    let distance = last - state.latest().unwrap().position()[1];
    println!("Passager à {distance:.2} m de sa dernière pose, gestes={} pilote={}/{} départ={away}/{}",
        sent.len(), poses.len(), seen.len(), at_start.len());
    assert!(distance > 80.0 && sent.len() >= 8);
    assert!(poses.len() >= sent.len() / 2);
    assert!(poses.iter().all(|p| *p == sitting(p.time_ms) && dates.contains(&p.time_ms)));
    assert!(poses.windows(2).all(|p| p[1].time_ms > p[0].time_ms));
    assert_eq!(seen, sent);
    assert_eq!(away, 0);
    assert!(at_start.is_empty());
}
