//! Un coureur et un témoin fixe, à moins de 18 m l'un de l'autre.
use super::*;
use macca_sync::{Body, Frame};

const RATE: f32 = 0.875;

fn track(seconds: f32) -> ([f32; 3], [i16; 3], f32) {
    let angle = RATE * seconds.min(16.5);
    let (sin, cos) = angle.sin_cos();
    let speed = if seconds < 16.5 { 7.0 } else { 0.0 };
    ([2.0 + 8.0 * cos, 100.0 + 8.0 * sin, 30.0],
        [cm_per_second(-speed * sin), cm_per_second(speed * cos), 0], angle)
}

fn running(ms: u32, origin: u64) -> Body {
    let (pos, _, yaw) = track((u64::from(ms) * 1000).saturating_sub(origin) as f32 / 1e6);
    let (s, c) = (yaw / 2.0).sin_cos();
    let mut pose = gestures::sitting(ms);
    pose.frame = Frame::World;
    pose.root = pos.map(|v| (v * 1000.0).round() as i32);
    pose.turns[0] = macca_sync::pack_turn([0.0, 0.0, s, c]);
    let (s, c) = (0.4 * (ms as f32 * 0.012).sin()).sin_cos();
    pose.turns[19] = macca_sync::pack_turn([s, 0.0, 0.0, c]);
    pose
}

/// Le serveur de développement indique la place libre avant chaque lot de
/// positions. Les dates sont celles de la lecture de sa console par le banc.
fn queues(server: &Program, start: Instant, dir: Option<&Path>) {
    let Ok(limit) = std::env::var("MACCA_CONVOY_BUFFER") else { return };
    let limit = limit.parse::<usize>().unwrap();
    let mut file = String::from("host_us\tplayer\tfree\tbytes\n");
    let mut samples = std::collections::BTreeMap::<usize, Vec<usize>>::new();
    for (when, line) in server.lines.0.lock().unwrap().iter() {
        let Some(row) = line.strip_prefix("macca-convoy-space ") else { continue };
        let Some(elapsed) = when.checked_duration_since(start) else { continue };
        let us = elapsed.as_micros();
        if us >= u128::from(DURATION_US) { continue; }
        let mut fields = row.split_whitespace().map(|s| s.parse::<usize>().unwrap());
        let (player, free, bytes) = (fields.next().unwrap(), fields.next().unwrap(), fields.next().unwrap());
        assert!(fields.next().is_none() && free <= limit);
        samples.entry(player).or_default().push(limit - free);
        file.push_str(&format!("{us}\t{player}\t{free}\t{bytes}\n"));
    }
    if let Some(dir) = dir { std::fs::write(dir.join("sprint-queue.tsv"), file).unwrap(); }
    assert_eq!(samples.len(), 2, "le relevé demande un serveur de développement");
    for (player, mut sizes) in samples {
        sizes.sort_unstable();
        let n = sizes.len();
        println!("File joueur={player} limite={limit} lots={n} occupation_p95={} occupation_max={}",
            sizes[(n - 1) * 95 / 100], sizes[n - 1]);
    }
}

#[test]
#[ignore = "deux clients locaux, sprint et gestes pendant deux coupures"]
fn sprint_and_body_through_two_outages() {
    let path = std::env::var_os("MACCA_SPRINT_TRACES").map(std::path::PathBuf::from);
    if let Some(dir) = &path { std::fs::create_dir(dir).expect("dossier de sprint neuf"); }
    let seed = std::env::var("MACCA_SPRINT_SEED").map_or(1127, |s| s.parse().expect("graine décimale"));
    let d = tempfile::tempdir().unwrap();
    let extra = format!("{}set sync_speedCheck correct\n", queue_setting());
    let (server, address, key) = start_with_config(d.path(), &extra);
    let (min, max) = match std::env::var("MACCA_SPRINT_RTT").as_deref() {
        Ok("300-500") => (300, 500),
        Ok("60-100" | "") | Err(_) => (60, 100),
        Ok(other) => panic!("MACCA_SPRINT_RTT inconnu {other}"),
    };
    let profile = Profile::half(Duration::from_millis(min), Duration::from_millis(max), 0.03, 0.10);
    let relay = Relay::launch_limited(address, profile, profile, seed, 18_666, 2_133).unwrap();
    let a = Client::connect(address, &key, &d.path().join("a"));
    let b = Client::connect(relay.address(), &key, &d.path().join("b"));
    let mut seq = 0;
    let (_, slot) = meet(&a, &b, &mut seq);
    let mut seen = Feed::open(&b, 'P', slot, a.ped, a.epoch);
    let (ca, cb) = (clock(&a), clock(&b));
    let mut skeletons = bodies::Run::open(std::iter::once((&b, &cb)), a.ped);
    let mut rows = Vec::with_capacity(1150);
    let mut sent = Vec::with_capacity(560);
    let mut cut = 0;
    let mut blocked = 0;
    let mut gaps = [0; 2];
    let mut next = 0;
    let initial = relay.offered_bytes();
    let prior_drops = relay.limits().1;
    let origin = scene_us(ca.now().unwrap());
    let start = Instant::now();
    loop {
        let us = start.elapsed().as_micros() as u64;
        if us >= DURATION_US { break; }
        let active = CUTS.iter().position(|&(lo, hi)| (lo..hi).contains(&us)).map_or(0, |i| i + 1);
        if active != cut {
            relay.cut(active != 0);
            if active == 0 {
                assert!(relay.counters().cuts > blocked);
                gaps[cut - 1] = us - gaps[cut - 1];
            } else {
                gaps[active - 1] = us;
                blocked = relay.counters().cuts;
            }
            cut = active;
        }
        if us >= next && let Some(at) = ca.now() {
            let now = scene_us(at);
            let (position, velocity, angle) = track(now.saturating_sub(origin) as f32 / 1e6);
            seq += 1;
            let header = Header { netid: a.ped, epoch: a.epoch, sequence: seq, tick: at.0 as u32, offset_us: at.1 };
            let gait = if velocity == [0; 3] { Gait::Still } else { Gait::Sprint };
            let pose = Pose::Ped(PedPose { header, position, velocity, heading: heading_from_radians(angle), gait, flags: 0 });
            a.game.link.poses().write_local(LOCAL_PED, &pose).unwrap();
            b.sample_with_gait(seq, 12.0, Gait::Still);
            sent.push(pose);
            rows.push(Row { kind: 'A', arrival_us: now, host_us: us, pose, cut });
            next = ((us * 30 / 1_000_000 + 1) * 1_000_000).div_ceil(30);
        }
        skeletons.publish(&a, &ca, us, |ms| running(ms, origin));
        seen.read(&b, &cb, cut, origin, us, &mut rows);
        std::thread::sleep(Duration::from_millis(1));
    }
    let offered = relay.offered_bytes();
    let limits = relay.limits();
    let mut file = String::from("kind\tarrival_us\tcapture_us\tseq\tx\ty\tvx\tvy\tyaw\tcut\thost_us\n");
    let mut last = 0;
    let mut last_source = None;
    let mut received = 0;
    for row in rows {
        let Pose::Ped(p) = row.pose else { unreachable!() };
        let n = p.header.sequence;
        if row.kind == 'P' {
            assert!(n > last);
            last = n;
            // Le lecteur des positions compactes numérote les arrivées. Les
            // rattacher à la date de capture et vérifier aussi la quantification.
            let at = capture(&row.pose);
            let (index, from) = sent.iter().enumerate().min_by_key(|(_, q)| capture(q).abs_diff(at)).unwrap();
            assert!(last_source.is_none_or(|i| index > i));
            last_source = Some(index);
            let Pose::Ped(from) = from else { unreachable!() };
            let h = from.header;
            let mut compact = macca_sync::CompactPed::from_pose(from).expand(h.netid, h.epoch, h.tick);
            compact.header.sequence = n;
            assert!(p == compact || p == *from, "pose reçue {p:?}, attendue {compact:?} ou {from:?}");
            received += 1;
        }
        file.push_str(&format!("{}\t{}\t{}\t{n}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            row.kind, row.arrival_us, capture(&row.pose), p.position[0], p.position[1],
            p.velocity[0], p.velocity[1], heading_to_radians(p.heading), row.cut, row.host_us));
    }
    if let Some(dir) = &path { std::fs::write(dir.join("sprint.tsv"), file).unwrap(); }
    println!("Sprint graine={seed} RTT={min}-{max} poses={received}/{} écrasées={} coupures_us={gaps:?} aller={} retour={} relais={:?} pertes_file={} attente_max_us={}",
        sent.len(), seen.overwritten, offered[0] - initial[0], offered[1] - initial[1], relay.counters(), limits.1 - prior_drops, limits.2);
    queues(&server, start, path.as_deref());
    bodies::pressure(&server, start);
    skeletons.report(start, path.as_deref());
    for (duration, (lo, hi)) in gaps.into_iter().zip(CUTS) { assert!(duration.abs_diff(hi - lo) < 80_000); }
    assert!(sent.len() > 420 && received > sent.len() / 2);
    // Le serveur espace les rappels du personnage immobile.
    let final_pose = sent[last_source.unwrap()];
    let Pose::Ped(rest) = final_pose else { unreachable!() };
    assert_eq!(rest.gait, Gait::Still);
    assert_eq!(rest.position, sent.last().unwrap().position());
}
