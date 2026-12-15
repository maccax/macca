//! Mesure du signal sur chaque hôte. Les clients n'attendent jamais le
//! résultat de l'autre pour présenter leur propre départ.
use super::*;

fn park(c: &Client, car: &mut VehiclePose, clock: &macca_resources::time::ServerClock) {
    let Some((tick, offset)) = clock.now() else { return };
    car.header.tick = tick as u32;
    car.header.offset_us = offset;
    car.header.sequence += 1;
    car.velocity = [0; 3];
    c.game.link.poses().write_local(LOCAL_VEHICLE, &Pose::Vehicle(*car)).unwrap();
}

fn signal(c: &Client) -> Option<(Instant, String)> {
    c.game.lines.first("course-depart-")
}

#[test]
#[ignore = "l'annulation du faux départ reste en attente chez B, ses poses et son horloge continuent"]
fn a_delayed_cancellation_must_not_give_one_driver_a_green_light() {
    use macca_link::game::LinkTransport;
    use macca_resources::scriptings::Catalog;
    use macca_resources::transport::{Message, Origin, Target, Transport};
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

    struct Delay {
        inner: LinkTransport,
        closed: Arc<AtomicBool>,
        held: Option<(Origin, Message)>,
    }

    impl Transport for Delay {
        fn world_tick(&self) -> Option<u32> { self.inner.world_tick() }
        fn catalog(&mut self) -> Option<Arc<Catalog>> { self.inner.catalog() }
        fn send(&mut self, target: Target, message: Message) -> Result<(), String> {
            self.inner.send(target, message)
        }
        fn receive(&mut self) -> Option<(Origin, Message)> {
            if !self.closed.load(Relaxed) && self.held.is_some() {
                return self.held.take();
            }
            let item = self.inner.receive()?;
            if matches!(&item.1, Message::Event { name, .. } if &**name == "course:etat") && self.closed.load(Relaxed) {
                assert!(self.held.replace(item).is_none(), "annulation répétée");
                return None;
            }
            Some(item)
        }
    }

    let d = tempfile::tempdir().unwrap();
    let server = course(d.path());
    let a = Client::connect(server.address, &server.key, &d.path().join("a"));
    let hold = Arc::new(AtomicBool::new(false));
    let closed = hold.clone();
    let b = Client::connect_with(server.address, &server.key, &d.path().join("b"),
        move |inner| Box::new(Delay { inner, closed, held: None }));
    meet(&a, &b, &mut 0);
    let clients = [&a, &b];
    let mut cars = [take_wheel(&a, 98.0), take_wheel(&b, 102.0)];
    let clocks = clients.map(clock_of);
    a.game.command("essaiCourse");
    a.game.lines.wait("course-pret-1");
    b.game.command("essaiCourse");
    let start = Instant::now();
    let mut moved = false;
    loop {
        assert!(start.elapsed() < DELAY);
        if let Some((announcement, _)) = a.game.lines.first("course-programme-") {
            let elapsed = announcement.elapsed();
            // Le serveur annonce à T - 2500 ms. A quitte la grille environ 450 ms avant T.
            if !moved && elapsed >= Duration::from_millis(2050) {
                for c in clients { assert_eq!(c.game.lines.count("course-armee-"), 1); }
                hold.store(true, Relaxed);
                cars[0].position[0] += 2.0;
                moved = true;
            }
            if elapsed >= Duration::from_millis(2750) { break; }
        }
        for i in 0..2 { park(clients[i], &mut cars[i], &clocks[i]); }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(a.game.lines.count("course-faux-depart"), 1);
    assert_eq!(b.game.lines.count("course-faux-depart"), 0);
    hold.store(false, Relaxed);
    b.game.lines.wait("course-faux-depart");
    for c in clients {
        assert_eq!(signal(c), None, "un seul feu vert pendant le retard de l'annulation");
        assert_eq!(c.game.lines.count("course-resultat-"), 0);
    }
    assert_eq!(b.game.lines.count("course-refus-retard-"), 1);
}

pub(super) fn grid(a: &Client, b: &Client, positions: [f32; 2], reverse: bool) -> (VehiclePose, VehiclePose) {
    observe(a, b, positions, reverse, None)
}

fn observe(a: &Client, b: &Client, positions: [f32; 2], reverse: bool, relay: Option<&Relay>) -> (VehiclePose, VehiclePose) {
    let mut car_b = take_wheel(b, 102.0);
    let mut car_a = take_wheel(a, 98.0);
    car_a.position[0] = positions[0];
    car_b.position[0] = positions[1];
    let clients = [a, b];
    let mut cars = [car_a, car_b];
    let clocks = clients.map(clock_of);
    let first = usize::from(reverse);
    clients[first].game.command("essaiCourse");
    clients[first].game.lines.wait("course-pret-1");
    let start = Instant::now();
    let mut planned = [None, None];
    let mut signals = [None, None];
    let mut target = None;
    let mut cut = None;
    let mut restored = false;
    let mut next = Duration::ZERO;
    clients[1 - first].game.command("essaiCourse");
    while signals.contains(&None) {
        let now = start.elapsed();
        for i in 0..2 {
            if signals[i].is_none() && let Some((stamp, line)) = signal(clients[i]) {
                signals[i] = Some(stamp.duration_since(start));
                let (announcement, _) = clients[i].game.lines.first("course-programme-").unwrap();
                assert!(announcement < stamp);
                planned[i] = Some(announcement.duration_since(start));
                let (_, values) = line.split_once("course-depart-").unwrap();
                let mut values = values.split('-').map(|n| n.parse::<u64>().unwrap());
                let id = values.next().unwrap();
                let at = values.next().unwrap();
                let actual = values.next().unwrap();
                assert_eq!((id, at), *target.get_or_insert((id, at)));
                assert!((at..=at + 100).contains(&actual));
                let (_, status) = clients[i].game.lines.first("course-horloge-").unwrap();
                println!("Grille horloge pilote={i} {status}");
                println!("Grille pilote={i} signal_us={} {line}", signals[i].unwrap().as_micros());
            }
        }
        if let Some(connection) = relay {
            if let Some(since) = cut {
                if !restored && now >= since + Duration::from_millis(500) {
                    connection.cut(false);
                    restored = true;
                }
            } else if clients.iter().all(|c| c.game.lines.count("course-armee-") == 1) {
                connection.cut(true);
                cut = Some(now);
            }
        }
        if now >= next {
            for i in 0..2 { park(clients[i], &mut cars[i], &clocks[i]); }
            next = now + Duration::from_millis(40);
        }
        assert!(now < Duration::from_secs(9), "départ absent {:?}", clients.map(|c| c.game.lines.all()));
        std::thread::sleep(Duration::from_millis(1));
    }
    let spread = signals[0].unwrap().abs_diff(signals[1].unwrap());
    let received = planned[0].unwrap().abs_diff(planned[1].unwrap());
    println!("Grille premier={first} écart_us={} annonce_us={}", spread.as_micros(), received.as_micros());
    if let Some(connection) = relay {
        assert!(restored && connection.counters().cuts > 0);
        println!("Grille coupure 500 ms {:?}", connection.counters());
    }
    assert!(spread < Duration::from_millis(60), "décalage de départ {spread:?}");
    for c in clients {
        assert_eq!(c.game.lines.count("course-depart"), 1);
        assert_eq!(c.game.lines.count("course-armee-"), 1);
        assert_eq!(c.game.lines.count("course-refus-"), 0);
    }
    (cars[0], cars[1])
}

#[test]
#[ignore = "coupure réseau après l'accord des deux pilotes"]
fn the_armed_grid_survives_a_half_second_outage() {
    let d = tempfile::tempdir().unwrap();
    let server = course(d.path());
    let profile = Profile::half(Duration::from_millis(140), Duration::from_millis(180), 0.02, 0.10);
    let relay = Relay::launch(server.address, profile, profile, 799).unwrap();
    let a = Client::connect(server.address, &server.key, &d.path().join("a"));
    let b = Client::connect(relay.address(), &server.key, &d.path().join("b"));
    meet(&a, &b, &mut 0);
    let (mut first, mut second) = observe(&a, &b, [110.0; 2], true, Some(&relay));
    let tick = clock_of(&a).now().unwrap().0 + 3;
    for i in 0..=10 {
        for (c, car) in [(&a, &mut first), (&b, &mut second)] {
            send(c, car, (tick + i, 0), 110.0 + i as f32 * 0.25);
        }
        std::thread::sleep(Duration::from_millis(17));
    }
    for client in [&a, &b] {
        let verdict = client.game.lines.wait_any(&["course-a-revoir-", "course-resultat-", "course-annulee", "course-grille-a-revoir", "course-incomplete"]);
        assert!(verdict.contains("course-a-revoir-delta-us-0-"), "{verdict}");
        println!("Grille après la coupure {verdict}");
    }
}

#[test]
#[ignore = "refus d'un départ dont le deuxième pilote ne peut pas confirmer l'heure"]
fn a_late_schedule_does_not_fire_after_cancel() {
    let d = tempfile::tempdir().unwrap();
    let server = course(d.path());
    let relay = Relay::launch(server.address, Profile::PERFECT, Profile::PERFECT, 972).unwrap();
    let a = Client::connect(server.address, &server.key, &d.path().join("a"));
    let b = Client::connect(relay.address(), &server.key, &d.path().join("b"));
    meet(&a, &b, &mut 0);
    let mut cars = [take_wheel(&a, 98.0), take_wheel(&b, 102.0)];
    let clients = [&a, &b];
    let clocks = clients.map(clock_of);
    b.game.command("essaiCourse");
    b.game.lines.wait("course-pret-1");
    for _ in 0..10 {
        for i in 0..2 { park(clients[i], &mut cars[i], &clocks[i]); }
        std::thread::sleep(Duration::from_millis(40));
    }
    relay.cut(true);
    a.game.command("essaiCourse");
    a.game.lines.wait("course-programme-");
    a.game.lines.wait("course-annulee-signal");
    std::thread::sleep(Duration::from_millis(800));
    relay.cut(false);
    b.game.lines.wait("course-annulee-signal");
    assert!(relay.counters().cuts > 0);
    for c in clients {
        assert_eq!(c.game.lines.count("course-programme-"), 1);
        assert_eq!(c.game.lines.count("course-armee-"), 0);
        assert_eq!(signal(c), None);
        assert_eq!(c.game.lines.count("course-resultat-"), 0);
    }
    println!("Grille sans accord, aucun signal après la coupure {:?}", relay.counters());
}

#[test]
#[ignore = "un pilote démarre pendant le compte à rebours"]
fn a_false_start_cancels_the_grid_on_both_hosts() {
    let d = tempfile::tempdir().unwrap();
    let server = course(d.path());
    let a = Client::connect(server.address, &server.key, &d.path().join("a"));
    let b = Client::connect(server.address, &server.key, &d.path().join("b"));
    meet(&a, &b, &mut 0);
    let mut cars = [take_wheel(&a, 98.0), take_wheel(&b, 102.0)];
    let clients = [&a, &b];
    let clocks = clients.map(clock_of);
    a.game.command("essaiCourse");
    a.game.lines.wait("course-pret-1");
    b.game.command("essaiCourse");
    for _ in 0..10 {
        for i in 0..2 { park(clients[i], &mut cars[i], &clocks[i]); }
        std::thread::sleep(Duration::from_millis(40));
    }
    for c in clients { c.game.lines.wait("course-armee-"); }
    cars[1].position[0] += 2.0;
    for _ in 0..5 {
        park(&b, &mut cars[1], &clocks[1]);
        std::thread::sleep(Duration::from_millis(40));
    }
    for c in clients { c.game.lines.wait("course-faux-depart"); }
    std::thread::sleep(Duration::from_millis(2500));
    for c in clients {
        assert_eq!(signal(c), None);
        assert_eq!(c.game.lines.count("course-faux-depart"), 1);
    }
}

#[test]
#[ignore = "un pilote n'envoie plus de pose après son accord"]
fn a_stale_grid_cancels_an_armed_start() {
    let d = tempfile::tempdir().unwrap();
    let server = course(d.path());
    let a = Client::connect(server.address, &server.key, &d.path().join("a"));
    let b = Client::connect(server.address, &server.key, &d.path().join("b"));
    meet(&a, &b, &mut 0);
    let mut cars = [take_wheel(&a, 98.0), take_wheel(&b, 102.0)];
    let clients = [&a, &b];
    let clocks = clients.map(clock_of);
    a.game.command("essaiCourse");
    a.game.lines.wait("course-pret-1");
    b.game.command("essaiCourse");
    for _ in 0..10 {
        for i in 0..2 { park(clients[i], &mut cars[i], &clocks[i]); }
        std::thread::sleep(Duration::from_millis(40));
    }
    for c in clients { c.game.lines.wait("course-armee-"); }
    // B conserve sa connexion, mais ne dépose plus de capture de conduite.
    for _ in 0..65 {
        park(&a, &mut cars[0], &clocks[0]);
        std::thread::sleep(Duration::from_millis(40));
    }
    for c in clients {
        c.game.lines.wait("course-annulee-grille");
        assert_eq!(signal(c), None);
        assert_eq!(c.game.lines.count("course-resultat-"), 0);
    }
}

#[test]
#[ignore = "le même pilote rend le volant et le reprend après le départ"]
fn taking_the_wheel_again_does_not_transfer_race_eligibility() {
    let d = tempfile::tempdir().unwrap();
    let server = course(d.path());
    let a = Client::connect(server.address, &server.key, &d.path().join("a"));
    let b = Client::connect(server.address, &server.key, &d.path().join("b"));
    meet(&a, &b, &mut 0);
    let (mut car, _) = grid(&a, &b, [110.0; 2], false);
    let seat = |vehicle, seat| {
        a.game.link.poses().send_entity(&EntityMessage::Drive {
            vehicle, seat, pose: Pose::Vehicle(car), model: 0,
        }).unwrap();
    };
    seat(NetId::NONE, -3);
    b.wait_for("sortie du premier pilote", |m| matches!(m,
        EntityMessage::Seat { ped, vehicle, .. } if *ped == a.ped && vehicle.is_none()));
    seat(car.header.netid, -1);
    let m = a.wait_for("retour du pilote", |m| matches!(m,
        EntityMessage::Driving { vehicle, .. } if *vehicle == car.header.netid));
    let EntityMessage::Driving { epoch, .. } = m else { unreachable!() };
    assert!(epoch > car.header.epoch);
    car.header.epoch = epoch;
    let clock = clock_of(&a);
    for x in [110.0, 112.0, 114.0] {
        send(&a, &mut car, clock.now().unwrap(), x);
        std::thread::sleep(Duration::from_millis(50));
    }
    for c in [&a, &b] {
        c.game.lines.wait("course-annulee-volant");
        assert_eq!(c.game.lines.count("course-resultat-"), 0);
    }
}

#[test]
#[ignore = "deux pilotes dont un à 400 ms aller-retour"]
fn the_start_signal_is_independent_of_the_arrival_time() {
    for reverse in [false, true] {
        let d = tempfile::tempdir().unwrap();
        let server = course(d.path());
        let delay = Duration::from_millis(200);
        let profile = Profile { min_delay: delay, max_delay: delay, ..Profile::PERFECT };
        let relay = Relay::launch(server.address, profile, profile, 173).unwrap();
        let a = Client::connect(server.address, &server.key, &d.path().join("a"));
        let b = Client::connect(relay.address(), &server.key, &d.path().join("b"));
        meet(&a, &b, &mut 0);
        grid(&a, &b, [10.0, 10.0], reverse);
        let measurement = server.lines.wait("course-rtt-ms-");
        let (_, values) = measurement.split_once("course-rtt-ms-").unwrap();
        let (trip, margin) = values.split_once("-marge-ms-").unwrap();
        let trip = trip.parse::<u64>().unwrap();
        assert!((350..=550).contains(&trip), "{measurement}");
        assert_eq!(margin.trim().parse::<u64>().unwrap(), (120 + 2 * trip).clamp(350, 1200));
        println!("Grille {measurement}");
    }
}
