//! La voie rapide du réseau sans la couche des scripts : des lots dans les deux sens, les refus, le crédit commun avec
//! les scripts, et une reprise qui ne rejoue rien. L'inondation : `src/tests.rs`.

mod shared;

use std::sync::Arc;
use std::time::{Duration, Instant};

use shared::test_identity;
use macca_network::simulator::{Profile, Relay};
use macca_network::{ClientEndpoint, ServerEndpoint, Settings, PlayerLane};
use macca_resources::transport::{Target, Message, Origin, Transport};
use macca_sync::{
    Gait, Header, BATCH_MAX, NetId, Pose, PedPose, SendError, PED_SIZE, FastLane, write_batch, read_batch,
};

fn listen(settings: Settings) -> ServerEndpoint {
    ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &test_identity(), settings).unwrap()
}

fn connect(s: &ServerEndpoint, settings: Settings) -> ClientEndpoint {
    ClientEndpoint::connect(s.address(), s.public_key().pinned(), settings).unwrap()
}

fn pose(sequence: u32) -> Pose {
    Pose::Ped(PedPose {
        header: Header { netid: NetId { index: 1, generation: 1 }, epoch: 1, sequence, tick: sequence, offset_us: 0 },
        flags: 0,
        gait: Gait::Walk,
        heading: 0,
        position: [sequence as f32, 0.0, 0.0],
        velocity: [0; 3],
    })
}

/// Un lot de `n` poses numérotées à partir de `first`.
fn batch(first: u32, n: usize) -> Vec<u8> {
    let poses: Vec<Pose> = (0..n as u32).map(|i| pose(first + i)).collect();
    write_batch(0, &poses).unwrap()
}

/// Le premier numéro d'un lot.
fn first(batch: &[u8]) -> u32 {
    read_batch(batch).unwrap().1[0].header().sequence
}

/// Attend un lot du joueur `id` au serveur.
fn received_by_server(v: &Arc<dyn FastLane>, id: u32) -> Vec<u8> {
    let start = Instant::now();
    loop {
        if let Some((j, l)) = v.receive() {
            assert_eq!(j, id);
            return l;
        }
        assert!(start.elapsed() < Duration::from_secs(5), "aucun lot au serveur");
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn received_by_player(v: &PlayerLane) -> Vec<u8> {
    let start = Instant::now();
    loop {
        if let Some(l) = v.receive() {
            return l;
        }
        assert!(start.elapsed() < Duration::from_secs(5), "aucun lot au joueur");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Le numéro d'un joueur connecté, vu du serveur.
fn conn_id(s: &ServerEndpoint) -> u32 {
    let start = Instant::now();
    loop {
        if let Some(&j) = s.monitor().players().first() {
            return j;
        }
        assert!(start.elapsed() < Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Intacts ; refus trop grand ou joueur inconnu ; le serveur rend les lots à tour de rôle entre les joueurs.
#[test]
fn batches_both_ways() {
    let s = listen(Settings::default());
    let lane = s.fast_lane();
    let a = connect(&s, Settings::default());
    let ia = conn_id(&s);
    let b = connect(&s, Settings::default());
    let ib = a.player() + 1;
    assert_eq!((ia, b.player()), (a.player(), ib));
    let (lane_a, lane_b) = (a.fast_lane(), b.fast_lane());

    // Du joueur au serveur, puis du serveur au joueur, intacts.
    let l = batch(10, 3);
    lane_a.send(&l).unwrap();
    assert_eq!(received_by_server(&lane, ia), l);
    let l = batch(20, 5);
    lane.send(ib, &l).unwrap();
    assert_eq!(received_by_player(&lane_b), l);
    assert!(lane_a.receive().is_none(), "rien pour l'autre joueur");

    // À tour de rôle : trois lots de A, puis un de B ; le serveur rend A, B, A, A.
    for i in 0..3 {
        lane_a.send(&batch(100 + i, 1)).unwrap();
    }
    std::thread::sleep(Duration::from_millis(100));
    lane_b.send(&batch(200, 1)).unwrap();
    std::thread::sleep(Duration::from_millis(200));
    let order: Vec<(u32, u32)> = std::iter::from_fn(|| lane.receive()).map(|(j, l)| (j, first(&l))).collect();
    assert_eq!(order, [(ia, 100), (ib, 200), (ia, 101), (ia, 102)]);

    // `BATCH_MAX` au plus ; le chemin peut dire moins avant la mesure du MTU.
    let max = lane.batch_max(ia);
    assert_eq!(lane.batch_overhead(), 1);
    println!("lot le plus grand vers le joueur : {max} octets (LOT_MAX {BATCH_MAX}) ; du joueur : {}", lane_a.batch_max());
    assert!((1_100..=BATCH_MAX).contains(&max), "{max}");
    assert_eq!(lane.send(ia, &vec![0; BATCH_MAX + 1]), Err(SendError::TooLarge));
    if max < BATCH_MAX {
        assert_eq!(lane.send(ia, &vec![0; max + 1]), Err(SendError::TooLarge));
    }
    let full = (max - 8) / PED_SIZE;
    lane.send(ia, &batch(300, full)).unwrap();
    assert_eq!(read_batch(&received_by_player(&lane_a)).unwrap().1.len(), full);

    // Un joueur inconnu ; un joueur parti.
    assert_eq!(lane.send(999, &batch(1, 1)), Err(SendError::Unknown));
    assert_eq!((lane.credit(999), lane.batch_max(999)), (0, 0));
    drop(b);
    let start = Instant::now();
    while lane.send(ib, &batch(1, 1)) != Err(SendError::Unknown) {
        assert!(start.elapsed() < Duration::from_secs(5), "le joueur parti est encore là");
        std::thread::sleep(Duration::from_millis(5));
    }
    let m = s.monitor().measures().into_iter().find(|m| m.player == ia).unwrap();
    println!("mesures du joueur {ia} : {:?}", m.fast_lane);
    assert_eq!((m.fast_lane.batches_received, m.fast_lane.batches_sent, m.fast_lane.dropped_malformed), (4, 1, 0));
    assert_eq!(m.fast_lane.bytes_sent, (batch(300, full).len() + lane.batch_overhead()) as u64);
}

/// Des lots de 600 octets toutes les 5 ms pendant `duration` ; rend les octets partis.
fn poses_during(lane: &Arc<dyn FastLane>, player: u32, duration: Duration) -> usize {
    let l = batch(1, 12);
    let start = Instant::now();
    let mut departed = 0;
    while start.elapsed() < duration {
        if lane.send(player, &l).is_ok() {
            departed += 1 + l.len();
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    departed
}

/// Scripts au repos : les poses ont tout ; un gros message en route : les poses ont leur moitié, les scripts le reste.
#[test]
fn credit_shared_by_scripts_and_poses() {
    let r = Settings { bytes_per_second: 32_000, burst: 16 << 10, ..Settings::default() };
    let mut s = listen(r.clone());
    let lane = s.fast_lane();
    let mut c = connect(&s, r);
    let id = conn_id(&s);

    // Les scripts au repos : le budget entier (32 000 octets/s, plus la petite rafale des poses).
    let alone = poses_during(&lane, id, Duration::from_secs(1));
    println!("poses seules : {alone} octets en 1 s");
    assert!((24_000..42_000).contains(&alone), "{alone}");

    // 120 000 octets de scripts d'un coup : le seau commun en dette. Les poses gardent leur moitié (16 000 octets/s).
    let start = Instant::now();
    for i in 0..4u8 {
        let payload: Arc<[u8]> = vec![i; 30_000].into();
        s.send(Target::Player(id), Message::Event { name: "gros".into(), payload }).unwrap();
    }
    std::thread::sleep(Duration::from_millis(200));
    let with_scripts = poses_during(&lane, id, Duration::from_secs(1));
    println!("poses pendant les scripts : {with_scripts} octets en 1 s");
    assert!((11_000..24_000).contains(&with_scripts), "{with_scripts}");

    // Les scripts arrivent tous, au reste du budget : (120 000 − 16 384 de rafale), 16 000 octets/s pendant la seconde
    // des poses, 32 000 ensuite : environ 3,7 s.
    let mut received = 0;
    while received < 4 {
        match c.receive() {
            Some((Origin::Server, Message::Event { .. })) => received += 1,
            Some(_) => {}
            None => std::thread::sleep(Duration::from_millis(2)),
        }
        assert!(start.elapsed() < Duration::from_secs(10), "les scripts affamés : {received} messages sur 4");
    }
    let duration = start.elapsed().as_secs_f64();
    println!("120 000 octets de scripts reçus en {duration:.1} s (les poses prenant leur moitié pendant 1 s)");
    assert!(duration < 7.0 && duration > 2.5, "{duration}");
}

/// Les lots d'avant la coupure sont oubliés, ceux de la coupure refusés ; après la reprise, les nouveaux passent.
#[test]
fn resume_replays_no_pose() {
    let r = Settings {
        inactivity_delay: Duration::from_millis(800),
        heartbeat: Duration::from_millis(200),
        resume_delay: Duration::from_secs(20),
        ..Settings::default()
    };
    let s = listen(r.clone());
    let lane = s.fast_lane();
    let relay = Relay::launch(s.address(), Profile::PERFECT, Profile::PERFECT, 7).unwrap();
    let c = ClientEndpoint::connect(relay.address(), s.public_key().pinned(), r).unwrap();
    let id = conn_id(&s);
    let vc = c.fast_lane();
    let probe = c.monitor();

    // Trois lots du joueur et trois du serveur, que personne ne lit avant la coupure.
    for i in 0..3 {
        vc.send(&batch(10 + i, 1)).unwrap();
        lane.send(id, &batch(20 + i, 1)).unwrap();
    }
    std::thread::sleep(Duration::from_millis(200));
    relay.cut(true);
    let start = Instant::now();
    while probe.in_resume().is_none() {
        assert!(start.elapsed() < Duration::from_secs(5), "la coupure n'est pas vue");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(vc.send(&batch(30, 1)), Err(SendError::Credit), "pendant la reprise, rien ne part");
    assert_eq!(vc.credit(), 0);
    std::thread::sleep(Duration::from_millis(300));
    relay.cut(false);
    while probe.resumes() == 0 || probe.in_resume().is_some() {
        assert!(start.elapsed() < Duration::from_secs(15), "pas de reprise");
        std::thread::sleep(Duration::from_millis(10));
    }
    // Attendre que le serveur ait fini sa reprise (il vide la file du joueur à ce moment-là).
    while s.monitor().measures().iter().all(|m| m.resumes == 0) {
        assert!(start.elapsed() < Duration::from_secs(15), "le serveur n'a pas repris");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(lane.receive().is_none(), "une pose d'avant la coupure rejouée au serveur");
    assert!(vc.receive().is_none(), "une pose d'avant la coupure rejouée au joueur");
    // Les nouvelles passent, dans les deux sens.
    let start = Instant::now();
    while vc.send(&batch(40, 1)).is_err() {
        assert!(start.elapsed() < Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(first(&received_by_server(&lane, id)), 40);
    lane.send(id, &batch(50, 1)).unwrap();
    assert_eq!(first(&received_by_player(&vc)), 50);
    println!("mesures du joueur après la reprise : {:?}", vc.stats());
}
