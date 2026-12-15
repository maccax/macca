//! La même course pour les deux hôtes. D'abord avec des captures sur une grille idéale,
//! puis avec chacune des horloges estimées et un trou de transmission au passage.
use super::*;
use macca_link::table::LOCAL_VEHICLE;
use macca_sync::VehiclePose;

#[path = "race/grid.rs"]
mod grid;

fn course(root: &Path) -> Program {
    let data = root.join("data");
    write(&data, "server.cfg", b"set network_bindAddress 127.0.0.1\nset network_port 0\nset web_enabled 0\nensure macca-test-course\n");
    let resource = data.join("resources/macca-test-course");
    macro_rules! copy {
        ($name:literal) => {
            write(&resource, $name, include_bytes!(concat!("../../../../dev-resources/[tests]/macca-test-course/", $name)))
        };
    }
    copy!("manifest.lua");
    copy!("ligne.lua");
    copy!("server.lua");
    copy!("client.lua");
    Program::launch(&data, &[])
}

fn take_wheel(client: &Client, y: f32) -> VehiclePose {
    let mut car = VehiclePose { position: [10.0, y, 30.0], ..VehiclePose::default() };
    client.game.link.poses().send_entity(&EntityMessage::Drive {
        vehicle: NetId::NONE, model: 0x1122_3344, seat: -1, pose: Pose::Vehicle(car),
    }).unwrap();
    let driving = client.wait_for("volant", |m| matches!(m, EntityMessage::Driving { .. }));
    let EntityMessage::Driving { vehicle, epoch } = driving else { unreachable!() };
    assert!(!vehicle.is_none() && epoch != 0);
    car.header.netid = vehicle;
    car.header.epoch = epoch;
    car
}

fn send(client: &Client, car: &mut VehiclePose, stamp: (u64, u16), x: f32) {
    send_at_speed(client, car, stamp, x, 8333);
}

fn send_at_speed(client: &Client, car: &mut VehiclePose, (tick, offset): (u64, u16), x: f32, cm_s: i16) {
    car.header.tick = tick as u32;
    car.header.offset_us = offset;
    car.header.sequence += 1;
    car.position[0] = x;
    car.velocity[0] = cm_s;
    client.game.link.poses().write_local(LOCAL_VEHICLE, &Pose::Vehicle(*car)).unwrap();
}

fn clock_of(client: &Client) -> macca_resources::time::ServerClock {
    let start = Instant::now();
    loop {
        // La couche ne prête pas l'horloge durant le battement d'un client.
        if let Some(clock) = client.game.layer.get().and_then(|l| l.server_clock()) { return clock; }
        assert!(start.elapsed() < DELAY, "couche absente");
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
#[ignore = "une capture antérieure au dernier relevé arrive juste avant le passage de la ligne"]
fn a_late_high_sequence_does_not_erase_the_finish() {
    let d = tempfile::tempdir().unwrap();
    let server = course(d.path());
    let a = Client::connect(server.address, &server.key, &d.path().join("a"));
    let b = Client::connect(server.address, &server.key, &d.path().join("b"));
    let mut seq = 0;
    meet(&a, &b, &mut seq);
    let (mut car_a, mut car_b) = grid::grid(&a, &b, [110.0; 2], false);
    let car_id = car_a.header.netid;
    let created = b.wait_for("voiture de A", |m| matches!(m, EntityMessage::Create { netid, .. } if *netid == car_id));
    let EntityMessage::Create { slot, .. } = created else { unreachable!() };
    let seen = || {
        let state = b.game.link.poses().read_remote(slot).ok()?;
        let Pose::Vehicle(p) = state.latest()? else { return None };
        assert_eq!(p.header.netid, car_id);
        Some((p.header.sequence, p.position[0]))
    };
    let wait = |sequence, x| {
        let start = Instant::now();
        while seen() != Some((sequence, x)) {
            assert!(start.elapsed() < Duration::from_secs(2), "attendu {sequence} à {x}, reçu {:?}", seen());
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    let tick = clock_of(&a).now().unwrap().0 + 2;
    send(&a, &mut car_a, (tick, 0), 110.0);
    send(&b, &mut car_b, (tick + 6, 0), 110.0);
    let first = car_a.header.sequence;
    wait(first, 110.0);
    let mut late = car_a;
    late.header.sequence += 97;
    send(&a, &mut late, (tick - 3, 0), 104.0);
    for _ in 0..25 {
        std::thread::sleep(Duration::from_millis(5));
        assert_eq!(seen(), Some((first, 110.0)), "retour en arrière chez B");
    }
    send(&a, &mut car_a, (tick + 1, 0), 112.0);
    wait(first + 1, 112.0);
    send(&b, &mut car_b, (tick + 7, 0), 112.0);
    for c in [&a, &b] {
        let result = c.game.lines.wait_any(&["course-resultat-", "course-a-revoir-", "course-incomplete", "course-annulee"]);
        assert_eq!(decision(&result), Decision::Ranked(-100));
        println!("Capture retardée de 50 ms, voiture de A vue à 110 puis 112 m, {result}");
    }
}

#[test]
#[ignore = "deux conducteurs, coupure de 400 ms au franchissement et rebond sur la ligne"]
fn a_gap_across_the_finish_then_a_rebound_requires_review_on_both_hosts() {
    let d = tempfile::tempdir().unwrap();
    let server = course(d.path());
    let a = Client::connect(server.address, &server.key, &d.path().join("a"));
    let b = Client::connect(server.address, &server.key, &d.path().join("b"));
    meet(&a, &b, &mut 0);
    let (mut car_a, mut car_b) = grid::grid(&a, &b, [110.0, 109.25], false);
    let clock = clock_of(&a);
    assert_eq!(clock.hz(), Some(60));
    let tick = clock.now().unwrap().0 + 2;
    let start = Instant::now();
    for i in 0..=20 {
        std::thread::sleep(Duration::from_millis(i * 50).saturating_sub(start.elapsed()));
        let stamp = (tick + i * 3, 0);
        // A franchit la ligne à 400 ms pendant les sept émissions manquantes.
        // Il recule à 600 ms puis la franchit de nouveau à 900 ms. B passe à 700 ms.
        send_at_speed(&b, &mut car_b, stamp, 109.25 + i as f32 * 0.125, 250);
        let (x, speed) = match i {
            0..=4 => (110.0 + i as f32 * 0.125, 250),
            5..=11 => continue,
            12..=15 => (111.5 - (i - 12) as f32 * 0.1875, -375),
            _ => (110.75 + (i - 16) as f32 * 0.125, 250),
        };
        send_at_speed(&a, &mut car_a, stamp, x, speed);
    }
    let mut first = None;
    for c in [&a, &b] {
        let verdict = c.game.lines.wait_any(&["course-a-revoir-", "course-resultat-", "course-annulee", "course-grille-a-revoir", "course-incomplete"]);
        let gap = verdict.split_once("course-a-revoir-intervalle-us-")
            .and_then(|(_, n)| n.trim().parse::<u64>().ok()).unwrap_or_else(|| panic!("{verdict}"));
        assert!(gap >= 400_000 && gap == *first.get_or_insert(gap), "{verdict}");
        assert_eq!(c.game.lines.count("course-a-revoir-"), 1);
        assert_eq!(c.game.lines.count("course-resultat-"), 0);
        println!("Lecture après rebond par {:?} = {verdict}", c.ped);
    }
    // L'instance est déjà libre. B, deuxième inscrit, peut ouvrir la course suivante.
    assert_eq!(b.game.lines.count("course-pret-1"), 0);
    b.game.command("essaiCourse");
    b.game.lines.wait("course-pret-1");
}

#[test]
#[ignore = "serveur et deux conducteurs simulés à 300 km/h, 400 ms d'aller-retour sur B"]
fn the_first_car_crosses_before_its_packet_arrives() {
    assert_eq!(finish(false, 173, 100), Decision::Ranked(100));
}

#[test]
#[ignore = "horloges estimées, désordre, deux positions manquantes au franchissement"]
fn two_clocks_and_missing_samples_still_agree_on_the_winner() {
    let mut gaps = Vec::new();
    for seed in [173, 29, 101, 233, 119, 367, 83, 157] {
        let Decision::Ranked(gap) = finish(true, seed, 100) else { panic!("avance de 100 ms non classée") };
        assert!(gap > 0);
        gaps.push(gap);
    }
    println!("Course, huit écarts mesurés (ms) pour 100 ms d'avance : {gaps:?}");
}

#[test]
#[ignore = "deux voitures à 300 km/h, 5 ms d'écart dans les deux sens"]
fn tight_finishes_with_independent_clocks() {
    let mut errors = Vec::new();
    let mut wrong = 0;
    let mut reviews = 0;
    for (index, seed) in [173, 29, 101, 233, 119, 367, 83, 157].into_iter().enumerate() {
        let lead = if index % 2 == 0 { 5 } else { -5 };
        let gap = match finish(true, seed, lead) {
            Decision::Review(delta) => {
                reviews += 1;
                delta
            }
            Decision::Ranked(ms) => {
                assert_eq!(ms.signum(), lead.signum(), "mauvais gagnant, graine {seed}");
                ms * 1000
            }
        };
        errors.push(gap - lead * 1000);
        wrong += usize::from(gap.signum() == -lead.signum());
    }
    println!("Arrivées serrées, erreurs signées en µs {errors:?}, inversions brutes {wrong}, à revoir {reviews}");
    assert!(reviews > 0);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Decision {
    Ranked(i32), // ms signées
    Review(i32), // µs signées
}

fn decision(line: &str) -> Decision {
    let text = line.strip_suffix("-recu-1").expect("A doit être reçu le premier");
    if let Some((_, n)) = text.split_once("course-a-revoir-delta-us-") {
        let delta = n.parse::<i32>().unwrap();
        assert!(delta.unsigned_abs() <= 20_000);
        return Decision::Review(delta);
    }
    let (winner, gap) = text.split_once("course-resultat-")
        .and_then(|(_, s)| s.split_once("-ecart-ms-")).unwrap_or_else(|| panic!("{text}"));
    let gap: i32 = gap.parse().unwrap();
    assert!(gap >= 20);
    match winner {
        "1" => Decision::Ranked(-gap),
        "2" => Decision::Ranked(gap),
        _ => panic!("{text}"),
    }
}

#[test]
#[ignore = "aller-retour de 560 ms, supérieur à l'intervalle entre deux sondes"]
fn a_long_round_trip_still_dates_the_poses_of_both_players() {
    let d = tempfile::tempdir().unwrap();
    let server = course(d.path());
    let delay = Duration::from_millis(280);
    let profile = Profile { min_delay: delay, max_delay: delay, ..Profile::PERFECT };
    let relay = Relay::launch(server.address, profile, profile, 37).unwrap();
    let a = Client::connect(server.address, &server.key, &d.path().join("a"));
    let b = Client::connect(relay.address(), &server.key, &d.path().join("b"));
    let clock = clock_of(&b);
    let start = Instant::now();
    while clock.now().is_none() {
        assert!(start.elapsed() < Duration::from_secs(4), "aucune heure à 560 ms, {:?}", relay.counters());
        std::thread::sleep(Duration::from_millis(10));
    }
    let mut seq = 0;
    meet(&a, &b, &mut seq);
    let first = clock.now().unwrap().0;
    std::thread::sleep(Duration::from_millis(2500));
    let ticks = clock.now().unwrap().0 - first;
    assert!((145..=170).contains(&ticks), "horloge arrêtée ou discontinue, {ticks} battements");
    println!("Horloge à 560 ms, poses reçues dans les deux sens, {ticks} battements en 2,5 s, {:?}", relay.counters());
}

/// L'avance de B est positive. Lire aussi une inversion ou une égalité sans les masquer dans la mesure.
fn finish(estimated: bool, seed: u64, lead_ms: i32) -> Decision {
    let d = tempfile::tempdir().unwrap();
    let server = course(d.path());
    let profile = if estimated {
        Profile::half(Duration::from_millis(360), Duration::from_millis(440), 0.0, 0.10)
    } else {
        Profile { min_delay: Duration::from_millis(200), max_delay: Duration::from_millis(200), ..Profile::PERFECT }
    };
    let relay = Relay::launch(server.address, profile, profile, seed).unwrap();
    let a = Client::connect(server.address, &server.key, &d.path().join("a"));
    let b = Client::connect(relay.address(), &server.key, &d.path().join("b"));
    let mut seq = 0;
    meet(&a, &b, &mut seq);
    let x = |k: u64, lead: i32| 10.0 + (k as f32 + lead as f32 / 50.0) * (300.0 / 3.6) / 20.0;
    let (mut car_a, mut car_b) = grid::grid(&a, &b, [x(0, 0), x(0, lead_ms)], false);
    let start = Instant::now();
    let (tick, hz) = loop {
        if let Some(clock) = a.game.layer.get().and_then(|l| l.server_clock())
            && let (Some((tick, _)), Some(hz)) = (clock.now(), clock.hz())
        {
            break (tick, u64::from(hz));
        }
        assert!(start.elapsed() < DELAY);
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(hz, 60);
    let clocks = [clock_of(&a), clock_of(&b)];
    let base = clocks.each_ref().map(|c| c.local_us());
    let at = |i: usize, k: u64| {
        if !estimated { return (tick + k * 3, 0) }
        let start = Instant::now();
        loop {
            if let Some(instant) = clocks[i].at(base[i] + k * 50_000) {
                return instant;
            }
            assert!(start.elapsed() < DELAY);
            std::thread::yield_now();
        }
    };
    // Une position toutes les 50 ms. La ligne x = 111 n'est sur aucun relevé.
    let start = Instant::now();
    for k in 0..=32 {
        std::thread::sleep(Duration::from_millis(k * 50).saturating_sub(start.elapsed()));
        send(&a, &mut car_a, at(0, k), x(k, 0));
        let skipped = if lead_ms == 100 { 22..=23 } else { 23..=24 };
        if !estimated || !skipped.contains(&k) {
            send(&b, &mut car_b, at(1, k), x(k, lead_ms));
        }
    }
    let mut first = None;
    for c in [&a, &b] {
        let result = c.game.lines.wait_any(&["course-resultat-", "course-a-revoir-", "course-incomplete", "course-annulee"]);
        assert!(result.ends_with("-recu-1"), "{result} / {:?}", server.lines.all());
        let elapsed = decision(&result);
        assert_eq!(elapsed, *first.get_or_insert(elapsed));
        assert_eq!(c.game.lines.count("course-resultat-") + c.game.lines.count("course-a-revoir-"), 1);
        println!("Classement lu par {:?}, horloges estimées {estimated}, avance de B {lead_ms} ms : {result}", c.ped);
    }
    println!("Course, relais de B, graine {seed} {:?}", relay.counters());
    first.unwrap()
}
