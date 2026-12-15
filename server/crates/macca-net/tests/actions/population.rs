//! Deux programmes réseau sans rendu. Le relais limite la charge UDP avant
//! les premières sondes de taille du chemin, dans les deux sens.
use super::*;
use macca_link::table::{POPULATION_FIRST, TableError};
use macca_sync::VehiclePose;

const COUNT: usize = 23;
const FRAMES: u32 = 50;

fn latest(client: &Client, slot: u16) -> Option<Pose> {
    match client.game.link.poses().read_remote(slot) {
        Ok(s) => s.latest().copied(),
        Err(TableError::BeingWritten) => None,
        Err(e) => panic!("lecture de la case {slot} impossible {e}"),
    }
}

fn sample(k: usize, header: Header) -> Pose {
    let position = [11.0 + 0.15 * header.sequence.min(FRAMES) as f32, 100.0 + 0.5 * k as f32, 30.0];
    let moving = header.sequence <= FRAMES;
    let velocity = if moving { [300, 0, 0] } else { [0; 3] };
    if k < 5 {
        Pose::Vehicle(VehiclePose { header, position, velocity, ..VehiclePose::default() })
    } else {
        let gait = if moving { Gait::Run } else { Gait::Still };
        Pose::Ped(PedPose { header, position, velocity, gait, ..PedPose::default() })
    }
}

#[test]
#[ignore = "deux programmes réseau et un serveur temporaire"]
fn a_crowd_crosses_a_path_with_1200_byte_udp_payloads() {
    let d = tempfile::tempdir().unwrap();
    let (_server, address, key) = start(d.path());
    let delay = Profile::half(Duration::from_millis(40), Duration::from_millis(60), 0.0, 0.0);
    let relay = Relay::launch(address, delay, delay, 187).unwrap();
    relay.set_max_payload(1200);
    let a = Client::connect(relay.address(), &key, &d.path().join("a"));
    let witness = Relay::launch(address, delay, delay, 188).unwrap();
    witness.set_max_payload(1200);
    let b = Client::connect(witness.address(), &key, &d.path().join("b"));
    let mut seq = 0;
    meet(&a, &b, &mut seq);
    for k in 0..COUNT {
        let pose = sample(k, Header::default());
        a.game.link.poses().send_entity(&EntityMessage::Spawn {
            token: k as u32 + 1, model: 0x7100 + k as u64, kind: pose.kind(), pose,
        }).unwrap();
    }
    let mut owned = [None; COUNT];
    for _ in 0..COUNT {
        let message = a.wait_for("population attribuée", |m| matches!(m, EntityMessage::Spawned { .. }));
        let EntityMessage::Spawned { token, netid, epoch } = message else { unreachable!() };
        assert!(owned[token as usize - 1].replace((netid, epoch)).is_none());
    }
    let mut slots = [None; COUNT];
    for _ in 0..COUNT {
        let message = b.wait_for("population visible", |m| matches!(m, EntityMessage::Create { .. }));
        let EntityMessage::Create { netid, epoch, slot, .. } = message else { unreachable!() };
        let k = owned.iter().position(|x| *x == Some((netid, epoch))).unwrap();
        assert!(slots[k].replace(slot).is_none());
    }
    let clock = road::clock(&a);
    let publish = |sequence| {
        let wait = Instant::now();
        let (tick, offset_us) = loop {
            if let Some(time) = clock.now() { break time; }
            assert!(wait.elapsed() < DELAY, "horloge perdue en route");
            std::thread::sleep(Duration::from_millis(1));
        };
        for (k, entry) in owned.iter().enumerate() {
            let (netid, epoch) = entry.unwrap();
            let pose = sample(k, Header { netid, epoch, sequence, tick: tick as u32, offset_us });
            a.game.link.poses().write_local(POPULATION_FIRST + k, &pose).unwrap();
        }
    };
    let start = Instant::now();
    let mut last = [0u32; COUNT];
    let mut seen = [0u32; COUNT];
    let mut sent = 0;
    while start.elapsed() < Duration::from_secs(4) && last.iter().any(|&n| n < FRAMES) {
        if sent < FRAMES && start.elapsed().as_millis() >= u128::from(sent) * 50 {
            sent += 1;
            publish(sent);
        }
        for (k, &slot) in slots.iter().enumerate() {
            let Some(p) = latest(&b, slot.unwrap()) else { continue };
            assert_eq!((p.header().netid, p.header().epoch), owned[k].unwrap());
            let pos = p.position();
            let n = ((pos[0] - 11.0) / 0.15).round() as u32;
            assert!((last[k]..=sent).contains(&n), "case {k} avant={} reçu={n} émis={sent}", last[k]);
            let expected = sample(k, Header { sequence: n, ..Header::default() });
            assert_eq!(p.kind(), expected.kind());
            assert!(pos.iter().zip(expected.position()).all(|(x, y)| (x - y).abs() < 0.01));
            seen[k] += u32::from(n != last[k]);
            last[k] = n;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    println!("Population, charge UDP 1200, grands paquets rejetés={}/{} reçues={seen:?} dernières={last:?}",
        relay.oversized(), witness.oversized());
    assert!(relay.oversized() > 0 && witness.oversized() > 0, "aucune sonde de chemin rejetée");
    assert_eq!(last, [FRAMES; COUNT]);
    assert!(seen.iter().all(|&n| n >= 35));

    // Le serveur reçoit la pose d'arrêt. Le témoin perd uniquement sa première diffusion.
    let stopped = || {
        let mut count = [0usize; 2];
        for (k, &slot) in slots.iter().enumerate() {
            let Some(pose) = latest(&b, slot.unwrap()) else { continue };
            assert_eq!(pose.header().netid, owned[k].unwrap().0);
            match pose {
                Pose::Vehicle(v) if v.velocity == [0; 3] => count[0] += 1,
                Pose::Ped(p) if p.gait == Gait::Still && p.velocity == [0; 3] => count[1] += 1,
                _ => {}
            }
        }
        count
    };
    witness.cut(true);
    publish(FRAMES + 1);
    std::thread::sleep(Duration::from_millis(160));
    assert!(witness.counters().cuts > 0);
    assert_eq!(stopped(), [0, 0]);
    witness.cut(false);
    let back = Instant::now();
    std::thread::sleep(Duration::from_millis(40));
    publish(FRAMES + 2);
    while stopped() != [5, 18] && back.elapsed() < Duration::from_millis(800) {
        std::thread::sleep(Duration::from_millis(2));
    }
    println!("Population arrêt, coupure 160 ms, après {} ms voitures et passants {:?}", back.elapsed().as_millis(), stopped());
    assert_eq!(stopped(), [5, 18]);
}
