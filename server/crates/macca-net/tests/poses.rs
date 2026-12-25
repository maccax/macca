//! Le transport des poses de bout en bout, sans le jeu : deux faux jeux avec le vrai `macca-net.exe`, et un serveur
//! d'essai qui renvoie à B les lots de A. Latence, octets, et aucune vieille pose appliquée ; les mesures s'écrivent
//! avec `cargo test --offline -p macca-net --test poses -- --nocapture`.

mod shared;

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use shared::{DELAY, FakeGame, TestServer, write};
use macca_link::game::GamePoses;
use macca_link::table::{REMOTE_SLOTS, LOCAL_PED};
use macca_link::frames::Step;
use macca_network::simulator::{Profile, Relay};
use macca_network::{Measures, FastLaneStats};
use macca_sync::{
    Gait, NO_SLOT, Header, KIND_PED, EntityMessage, NetId, Pose, PedPose, cm_per_second,
};

/// Un essai à la fois : ils mesurent des temps.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// Le personnage de A.
const PED_A: NetId = NetId { index: 1, generation: 1 };

/// Une image de simulation du faux jeu A, à 60 Hz.
const FRAME: Duration = Duration::from_micros(16_667);

/// Les poses que l'essai peut dater.
const POSES_MAX: usize = 1 << 16;

fn folder(data: &Path) {
    write(data, "server.cfg", b"ensure essai-poses\n");
    write(
        data,
        "resources/[essais]/essai-poses/fxmanifest.lua",
        b"fx_version 'cerulean'\nclient_script 'cl.lua'\n",
    );
    write(data, "resources/[essais]/essai-poses/cl.lua", b"print('poses')\n");
}

/// Sa position dit aussi `sequence` : une pose déchirée se verrait.
fn pose(sequence: u32) -> Pose {
    let t = sequence as f32 / 60.0;
    Pose::Ped(PedPose {
        header: Header { netid: PED_A, epoch: 1, sequence, tick: sequence, offset_us: 0 },
        flags: 0,
        gait: Gait::Run,
        heading: sequence as u16,
        position: [sequence as f32, 100.0 + t, 30.0],
        velocity: [cm_per_second(4.0), 0, 0],
    })
}

/// Attend ses ressources, et rend son numéro de joueur.
fn connect(s: &TestServer, game: &FakeGame, already: &[u32]) -> u32 {
    game.wait_step("prêt", |e| matches!(e, Step::Ready { .. }));
    let start = Instant::now();
    loop {
        if let Some(j) = s.monitor.players().into_iter().find(|j| !already.contains(j)) {
            return j;
        }
        assert!(start.elapsed() < DELAY, "le joueur n'est pas au serveur");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Renvoie chaque lot de A vers B, tel quel, et note quand chaque pose arrive au serveur.
struct Resend {
    end: Arc<AtomicBool>,
    refused: Arc<AtomicU64>,
    at_server: Arc<Mutex<Vec<u64>>>,
    /// Quand chaque pose est repartie vers B, en µs depuis `t0`.
    resent: Arc<Vec<AtomicU64>>,
    worker: Option<JoinHandle<()>>,
}

impl Resend {
    fn launch(s: &TestServer, a: u32, b: u32, dates: Arc<Vec<AtomicU64>>, t0: Instant) -> Resend {
        let (lane, end, refused) = (s.lane.clone(), Arc::new(AtomicBool::new(false)), Arc::new(AtomicU64::new(0)));
        let at_server = Arc::new(Mutex::new(Vec::new()));
        let resent: Arc<Vec<AtomicU64>> = Arc::new((0..POSES_MAX).map(|_| AtomicU64::new(0)).collect());
        let (f, r, at_srv, re) = (end.clone(), refused.clone(), at_server.clone(), resent.clone());
        let worker = std::thread::spawn(move || {
            while !f.load(Relaxed) {
                while let Some((j, batch)) = lane.receive() {
                    if j != a {
                        continue;
                    }
                    let now = t0.elapsed().as_micros() as u64;
                    if lane.send(b, &batch).is_err() {
                        r.fetch_add(1, Relaxed);
                    }
                    if let Ok((_, poses)) = macca_sync::read_batch(&batch)
                        && let Some(p) = poses.first()
                    {
                        let s = p.header().sequence as usize;
                        re[s].store(now, Relaxed);
                        at_srv.lock().unwrap().push(now.saturating_sub(dates[s].load(Relaxed)));
                    }
                }
                // Une attente active : un sommeil de Windows fausserait la mesure.
                std::thread::yield_now();
            }
        });
        Resend { end, refused, at_server, resent, worker: Some(worker) }
    }
}

impl Drop for Resend {
    fn drop(&mut self) {
        self.end.store(true, Relaxed);
        if let Some(f) = self.worker.take() {
            let _ = f.join();
        }
    }
}

/// Le faux jeu A : une pose par image, datée en µs depuis `t0`.
struct Writer {
    end: Arc<AtomicBool>,
    dates: Arc<Vec<AtomicU64>>,
    written: Arc<AtomicU64>,
    worker: Option<JoinHandle<()>>,
}

impl Writer {
    fn launch(poses: GamePoses, dates: Arc<Vec<AtomicU64>>, t0: Instant) -> Writer {
        let end = Arc::new(AtomicBool::new(false));
        let written = Arc::new(AtomicU64::new(0));
        let (f, d, e) = (end.clone(), dates.clone(), written.clone());
        let worker = std::thread::spawn(move || {
            let mut upcoming = Instant::now();
            let mut sequence = 1u32;
            while !f.load(Relaxed) && (sequence as usize) < POSES_MAX {
                d[sequence as usize].store(t0.elapsed().as_micros() as u64, Relaxed);
                poses.write_local(LOCAL_PED, &pose(sequence)).unwrap();
                e.store(u64::from(sequence), Relaxed);
                sequence += 1;
                upcoming += FRAME;
                // Une attente active, comme le tour d'un jeu.
                while Instant::now() < upcoming && !f.load(Relaxed) {
                    std::thread::yield_now();
                }
            }
        });
        Writer { end, dates, written, worker: Some(worker) }
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        self.end.store(true, Relaxed);
        if let Some(f) = self.worker.take() {
            let _ = f.join();
        }
    }
}

/// Ce que le faux jeu B a vu.
#[derive(Default)]
struct Seen {
    /// La latence de chaque pose vue (écrite par A, visible chez B), en µs.
    latencies: Vec<u64>,
    /// La même, depuis son renvoi par le serveur.
    from_server: Vec<u64>,
    /// Les poses arrivées : la case garde les dernières, et cette boucle en trouve plusieurs d'un coup quand le PC la retarde.
    arrived: usize,
    /// La dernière séquence vue.
    latest: u32,
    /// Une séquence plus vieille que la dernière vue, ou un historique dans le désordre : une vieille pose appliquée.
    regressions: u64,
    out_of_order: u64,
    /// Une pose qui n'est pas celle écrite par A (déchirée, ou d'une autre entité).
    fakes: u64,
    /// Les séries de lectures sans aucune pose dans la case (après la reprise), comptées une fois chacune.
    empties: u64,
    empty_before: bool,
}

/// La case distante que `macca-net` a donnée au personnage de A chez B.
fn slot_of_a(poses: &GamePoses) -> u16 {
    let start = Instant::now();
    loop {
        for slot in 0..REMOTE_SLOTS as u16 {
            if poses.read_remote(slot).is_ok_and(|c| c.occupied && c.netid == PED_A) {
                return slot;
            }
        }
        assert!(start.elapsed() < DELAY, "aucune case pour le personnage de A chez B");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// B lit la case de A sans arrêt pendant `duration` : une attente active, sans sommeil de Windows.
fn read_during(poses: &GamePoses, slot: u16, dates: (&[AtomicU64], &[AtomicU64]), t0: Instant, duration: Duration, seen: &mut Seen) {
    let (dates, resent) = dates;
    let start = Instant::now();
    while start.elapsed() < duration {
        if let Ok(c) = poses.read_remote(slot) {
            seen.empty_before = match c.latest() {
                None => {
                    seen.empties += u64::from(!seen.empty_before);
                    true
                }
                Some(p) => {
                    let s = p.header().sequence;
                    if *p != pose(s) {
                        seen.fakes += 1;
                    }
                    if s < seen.latest {
                        seen.regressions += 1;
                    } else if s > seen.latest {
                        seen.arrived += c.poses.iter().flatten().filter(|p| p.header().sequence > seen.latest).count();
                        let written_one = dates[s as usize].load(Relaxed);
                        let now = t0.elapsed().as_micros() as u64;
                        seen.latencies.push(now.saturating_sub(written_one));
                        seen.from_server.push(now.saturating_sub(resent[s as usize].load(Relaxed)));
                        seen.latest = s;
                    }
                    let next_part: Vec<u32> = c.poses.iter().flatten().map(|p| p.header().sequence).collect();
                    if next_part.windows(2).any(|w| w[0] <= w[1]) {
                        seen.out_of_order += 1;
                    }
                    false
                }
            };
        }
        std::thread::yield_now();
    }
}

fn percentile(sorted: &[u64], p: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    let i = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[i] as f64 / 1000.0
}

fn measures(s: &TestServer, player: u32) -> Measures {
    s.monitor.measures().into_iter().find(|m| m.player == player).unwrap_or_default()
}

/// Ce qu'une mesure a vu, écrit sur la sortie.
fn write_measure(title: &str, written: u64, seen: &Seen, duration: f64, a: (&Measures, &Measures), b: (&Measures, &Measures)) {
    let mut l = seen.latencies.clone();
    l.sort_unstable();
    let per_second = |n: u64| n as f64 / duration;
    let (a0, a1) = a;
    let (b0, b1) = b;
    // Une connexion neuve, après une coupure, repart avec des compteurs à zéro.
    let fast_lane = |m0: &FastLaneStats, m1: &FastLaneStats| {
        (m1.bytes_received.saturating_sub(m0.bytes_received), m1.bytes_sent.saturating_sub(m0.bytes_sent))
    };
    let (of_a, _) = fast_lane(&a0.fast_lane, &a1.fast_lane);
    let (_, to_b) = fast_lane(&b0.fast_lane, &b1.fast_lane);
    println!(
        "{title} : {written} poses écrites par A en {duration:.1} s, {} arrivées chez B ({:.0} %) ; latence p50 {:.1} ms, p99 {:.1} ms, \
         max {:.1} ms ; reculs {}, désordres {}, fausses {}, lectures sans pose {}",
        seen.arrived,
        100.0 * seen.arrived as f64 / written.max(1) as f64,
        percentile(&l, 0.5),
        percentile(&l, 0.99),
        percentile(&l, 1.0),
        seen.regressions,
        seen.out_of_order,
        seen.fakes,
        seen.empties,
    );
    println!(
        "{title} : A → serveur {:.0} o/s de poses ({:.0} o/s UDP en tout, QUIC compris) ; serveur → B {:.0} o/s de poses \
         ({:.0} o/s UDP en tout) ; voie rapide du serveur : de A {:?}, vers B {:?}",
        per_second(of_a),
        per_second(a1.received_udp.saturating_sub(a0.received_udp)),
        per_second(to_b),
        per_second(b1.sent_udp.saturating_sub(b0.sent_udp)),
        a1.fast_lane,
        b1.fast_lane,
    );
}

/// `cut` : une coupure de cette durée au milieu, par le relais.
fn test_run(title: &str, relay: Option<(Profile, Profile)>, duration: Duration, cut: Option<Duration>) -> Seen {
    let _serial = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let d = tempfile::tempdir().unwrap();
    let data = d.path().join("data");
    folder(&data);
    let s = TestServer::launch(&data, "");
    let relay = relay.map(|(go, back)| Relay::launch(s.address, go, back, 11).unwrap());
    let address = relay.as_ref().map_or(s.address, Relay::address).to_string();
    let key = s.key.to_string();
    let start = Instant::now();
    let game_a = FakeGame::launch(&address, &key, &d.path().join("reserve-a"));
    let ia = connect(&s, &game_a, &[]);
    let game_b = FakeGame::launch(&address, &key, &d.path().join("reserve-b"));
    let ib = connect(&s, &game_b, &[ia]);
    println!("{title} : A (joueur {ia}) et B (joueur {ib}) prêts en {:.1} s", start.elapsed().as_secs_f64());

    // A apprend son personnage, B reçoit son `Create`, puis le renvoi des lots.
    s.send_entity(ia, EntityMessage::Welcome { netid: PED_A, epoch: 1 });
    s.send_entity(
        ib,
        EntityMessage::Create {
            netid: PED_A,
            epoch: 1,
            kind: KIND_PED,
            model: 0x0b4a_2c1d,
            owner: ia,
            instance: 0,
            slot: NO_SLOT,
            pose: pose(0),
        },
    );
    let (poses_a, poses_b) = (game_a.link.poses(), game_b.link.poses());
    let slot = slot_of_a(&poses_b);
    let t0 = Instant::now();
    let dates: Arc<Vec<AtomicU64>> = Arc::new((0..POSES_MAX).map(|_| AtomicU64::new(0)).collect());
    let resend = Resend::launch(&s, ia, ib, dates.clone(), t0);
    let writer = Writer::launch(poses_a, dates, t0);
    // Une seconde pour que tout tourne, puis la mesure.
    let mut seen = Seen::default();
    read_during(&poses_b, slot, (&writer.dates, &resend.resent), t0, Duration::from_secs(1), &mut seen);
    seen.latencies.clear();
    seen.from_server.clear();
    seen.arrived = 0;
    resend.at_server.lock().unwrap().clear();
    let (a0, b0) = (measures(&s, ia), measures(&s, ib));
    let (e0, start) = (writer.written.load(Relaxed), Instant::now());
    match (cut, &relay) {
        (Some(cut_off), Some(r)) => {
            let midpoint = duration / 2;
            read_during(&poses_b, slot, (&writer.dates, &resend.resent), t0, midpoint, &mut seen);
            r.cut(true);
            // Ce qui était déjà en route arrive encore un instant.
            let margin = Duration::from_millis(300);
            read_during(&poses_b, slot, (&writer.dates, &resend.resent), t0, margin, &mut seen);
            let before = seen.latest;
            read_during(&poses_b, slot, (&writer.dates, &resend.resent), t0, cut_off - margin, &mut seen);
            assert_eq!(seen.latest, before, "une pose est passée pendant la coupure");
            r.cut(false);
            let back = Instant::now();
            while seen.latest == before {
                assert!(back.elapsed() < Duration::from_secs(20), "les poses ne reviennent pas après la coupure");
                read_during(&poses_b, slot, (&writer.dates, &resend.resent), t0, Duration::from_millis(10), &mut seen);
            }
            println!(
                "{title} : la coupure de {:.0} s finie, les poses reviennent en {:.2} s ; reprises : A {}, B {}",
                cut_off.as_secs_f64(),
                back.elapsed().as_secs_f64(),
                measures(&s, ia).resumes,
                measures(&s, ib).resumes
            );
            read_during(&poses_b, slot, (&writer.dates, &resend.resent), t0, midpoint, &mut seen);
        }
        _ => read_during(&poses_b, slot, (&writer.dates, &resend.resent), t0, duration, &mut seen),
    }
    let written = writer.written.load(Relaxed) - e0;
    let window = start.elapsed().as_secs_f64();
    let (a1, b1) = (measures(&s, ia), measures(&s, ib));
    drop(writer);
    let refused = resend.refused.load(Relaxed);
    let mut at_server = std::mem::take(&mut *resend.at_server.lock().unwrap());
    drop(resend);
    at_server.sort_unstable();
    write_measure(title, written, &seen, window, (&a0, &a1), (&b0, &b1));
    let mut since = seen.from_server.clone();
    since.sort_unstable();
    println!(
        "{title} : de A au serveur (le battement de macca-net compris) p50 {:.1} ms, p99 {:.1} ms ; du serveur à B \
         p50 {:.1} ms, p99 {:.1} ms ; lots de A que le serveur n'a pas pu renvoyer à B (crédit, reprise) : {refused}",
        percentile(&at_server, 0.5),
        percentile(&at_server, 0.99),
        percentile(&since, 0.5),
        percentile(&since, 0.99)
    );
    seen
}

/// Assez de poses arrivent chez B, et la moitié dans les temps. Un PC plein d'autres travaux les retarde aussi : un passage lent se rejoue, trois au plus, et une vraie lenteur les rate tous.
/// Une vieille pose, elle, ne se pardonne dans aucun.
fn in_time(title: &str, relay: Option<(Profile, Profile)>, duration: Duration, wanted: std::ops::Range<f64>) {
    let mut said = Vec::new();
    for _ in 0..3 {
        let mut seen = test_run(title, relay, duration, None);
        assert_eq!((seen.regressions, seen.out_of_order, seen.fakes), (0, 0, 0));
        seen.latencies.sort_unstable();
        let half = percentile(&seen.latencies, 0.5);
        if seen.arrived > 300 && wanted.contains(&half) {
            return;
        }
        said.push(format!("{} poses arrivées, p50 {half:.1} ms", seen.arrived));
    }
    panic!("{title} : {}", said.join(" ; "));
}

/// Sans relais : une latence basse et aucune vieille pose.
#[test]
fn poses_from_a_reach_b() {
    in_time("sans relais", None, Duration::from_secs(10), 0.0..40.0);
}

/// 300 à 500 ms d'aller-retour par joueur, 5 % de pertes, un peu de désordre ; aucune vieille pose.
#[test]
fn poses_over_bad_network() {
    let profile = Profile::half(Duration::from_millis(300), Duration::from_millis(500), 0.05, 0.02);
    in_time("mauvais réseau", Some((profile, profile)), Duration::from_secs(15), 250.0..700.0);
}

/// Une coupure de 8 s, plus que les 6 s qui font tenir une connexion pour morte : les deux joueurs reprennent.
#[test]
fn cut_replays_no_pose() {
    let seen = test_run("coupure", Some((Profile::PERFECT, Profile::PERFECT)), Duration::from_secs(6), Some(Duration::from_secs(8)));
    assert_eq!((seen.regressions, seen.out_of_order, seen.fakes), (0, 0, 0));
    assert!(seen.arrived > 100, "{} poses arrivées", seen.arrived);
}
