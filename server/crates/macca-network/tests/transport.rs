//! Le transport seul, sans la couche des scripts : les refus à la connexion, un joueur qui ne lit plus, une coupure,
//! l'ordre et l'unicité des messages à travers un mauvais réseau. Les mesures (débit, latence, mémoire) sont
//! ignorées par défaut : `cargo test -p macca-network --test transport -- --ignored --nocapture`.

mod shared;

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use shared::test_identity;
use macca_network::simulator::{Profile, Relay};
use macca_network::{ClientEndpoint, ServerEndpoint, PublicKey, Settings, Verification};
use macca_resources::transport::{Target, Message, Origin, Transport};

fn listen(settings: Settings) -> ServerEndpoint {
    ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &test_identity(), settings).unwrap()
}

fn connect(to: std::net::SocketAddr, key: PublicKey, settings: &Settings) -> ClientEndpoint {
    ClientEndpoint::connect(to, key.pinned(), settings.clone()).unwrap()
}

/// Un événement d'essai : son numéro, l'heure de son envoi (depuis `origin`), et du remplissage.
fn event(number: u64, origin: Instant, size: usize) -> Message {
    let mut payload = Vec::with_capacity(16 + size);
    payload.extend_from_slice(&number.to_le_bytes());
    payload.extend_from_slice(&(origin.elapsed().as_nanos() as u64).to_le_bytes());
    payload.resize(16 + size, 0x5a);
    Message::Event { name: "essai".into(), payload: payload.into() }
}

/// Le numéro d'un événement d'essai et son âge.
fn read_event(m: &Message, origin: Instant) -> Option<(u64, Duration)> {
    let Message::Event { payload, .. } = m else { return None };
    let number = u64::from_le_bytes(payload.get(..8)?.try_into().ok()?);
    let sent = u64::from_le_bytes(payload.get(8..16)?.try_into().ok()?);
    Some((number, Duration::from_nanos((origin.elapsed().as_nanos() as u64).saturating_sub(sent))))
}

/// Le message suivant d'un client qui répond à `f`, en l'attendant.
fn wait_message(c: &mut ClientEndpoint, delay: Duration, f: impl Fn(&Message) -> bool) -> Message {
    let start = Instant::now();
    loop {
        if let Some((_, m)) = c.receive()
            && f(&m)
        {
            return m;
        }
        assert!(start.elapsed() < delay, "message attendu en {delay:?}");
        std::thread::yield_now();
    }
}

/// L'arrivée de ces clients, puis leur accueil : ils reçoivent alors ce qui va à tous. Rend leurs numéros.
fn admit(s: &mut ServerEndpoint, clients: &mut [&mut ClientEndpoint]) -> Vec<u32> {
    for (i, c) in clients.iter_mut().enumerate() {
        c.send(Target::Server, Message::Arrival { name: format!("c{i}"), identifiers: Vec::new() }).unwrap();
    }
    let mut ids = Vec::new();
    let start = Instant::now();
    while ids.len() < clients.len() {
        assert!(start.elapsed() < Duration::from_secs(20), "arrivées : {ids:?}");
        match s.receive() {
            Some((Origin::Player(j), Message::Arrival { .. })) => {
                s.send(Target::Player(j), Message::Welcome { id: j }).unwrap();
                ids.push(j);
            }
            Some(_) => {}
            None => std::thread::sleep(Duration::from_millis(1)),
        }
    }
    for c in clients.iter_mut() {
        wait_message(c, Duration::from_secs(20), |m| matches!(m, Message::Welcome { .. }));
    }
    // (Les arrivées peuvent se croiser : chaque client sait son numéro par son témoin.)
    clients.iter().map(|c| c.player()).collect()
}

/// P50, p99 et le maximum.
fn quantiles(mut v: Vec<Duration>) -> (Duration, Duration, Duration) {
    if v.is_empty() {
        return Default::default();
    }
    v.sort_unstable();
    let rank = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    (rank(0.5), rank(0.99), *v.last().unwrap())
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

#[test]
fn key_different_is_refused() {
    let s = listen(Settings::default());
    let mut other = s.public_key();
    other.0[0] ^= 1;
    let e = ClientEndpoint::connect(s.address(), other.pinned(), Settings::default()).err().unwrap();
    assert!(e.contains("server key refused") && e.contains("the server key changed"), "{e}");
}

#[test]
fn verification_receives_public_key_server() {
    let s = listen(Settings::default());
    let view = Arc::new(Mutex::new(None));
    let v = view.clone();
    let verification: Verification = Arc::new(move |key: &PublicKey| {
        *v.lock().unwrap() = Some(*key);
        Err("not signed by us".to_owned())
    });
    let e = ClientEndpoint::connect(s.address(), verification, Settings::default()).err().unwrap();
    assert!(e.contains("not signed by us"), "{e}");
    assert_eq!(*view.lock().unwrap(), Some(s.public_key()));
}

#[test]
fn says_server_full() {
    let s = listen(Settings { max_players: 1, ..Settings::default() });
    let _first = connect(s.address(), s.public_key(), &Settings::default());
    let e = ClientEndpoint::connect(s.address(), s.public_key().pinned(), Settings::default()).err().unwrap();
    assert!(e.contains("the server is full (1 players)"), "{e}");
}

/// Un serveur plein. Sans file, il refuse aussitôt ; quand une ressource fait patienter, `max_waiting` de plus peuvent frapper, pas un de trop.
#[test]
fn a_full_server_lets_its_queue_knock() {
    let mut s = listen(Settings { max_players: 1, max_waiting: 2, ..Settings::default() });
    let (address, key) = (s.address(), s.public_key());
    let come = || ClientEndpoint::connect(address, key.pinned(), Settings::default());
    let counts = || {
        let p = macca_network::probe(address, key.pinned(), Duration::from_secs(5)).unwrap();
        (p.players, p.slots, p.waiting)
    };
    assert_eq!(counts(), (0, 1, Some((0, 0))));
    let _inside = come().unwrap();
    assert_eq!(counts(), (1, 1, Some((0, 0))), "plein, sans file");
    s.door(true, true, 0);
    assert_eq!(counts(), (1, 1, Some((0, 2))));
    let (_first, second) = (come().unwrap(), come().unwrap());
    assert_eq!(counts(), (1, 1, Some((2, 0))));
    let e = come().err().unwrap();
    assert!(e.contains("the server is full (1 players)"), "{e}");
    // L'un d'eux renonce ; puis la file s'arrête.
    drop(second);
    let start = Instant::now();
    while counts() != (1, 1, Some((1, 1))) {
        assert!(start.elapsed() < Duration::from_secs(5), "{:?}", counts());
        std::thread::sleep(Duration::from_millis(20));
    }
    s.door(false, false, 0);
    assert_eq!(counts(), (1, 1, Some((1, 0))));
}

/// Le serveur diffuse à deux joueurs ; l'un ne lit plus : il est renvoyé, et l'autre reçoit tout, dans l'ordre, sans
/// retard ajouté.
#[test]
fn player_reads_more_delayed_not_others() {
    // Un PC plein retarde aussi l'autre joueur : son retard se juge sur le meilleur de cinq passages, et un joueur lent qui le retiendrait les gâche tous. Le reste doit être vrai à chacun.
    let mut best = Duration::MAX;
    for _ in 0..5 {
        best = best.min(age_beside_a_slow_player());
        if best < Duration::from_millis(100) {
            return;
        }
    }
    panic!("p99 {best:?}, au mieux");
}

/// Un joueur lent est renvoyé pendant que l'autre lit tout ; rend l'âge des messages de l'autre, à 99 %.
fn age_beside_a_slow_player() -> Duration {
    const LONG: Duration = Duration::from_secs(60);
    // Sans budget, avec des files et des fenêtres petites : la file du joueur lent déborde vite.
    let settings = Settings { bytes_per_second: 0, window: 32 << 10, bytes_queue: 256 << 10, ..Settings::default() };
    let mut s = listen(settings.clone());
    let mut slow = connect(s.address(), s.public_key(), &settings);
    let mut b = connect(s.address(), s.public_key(), &settings);
    let ids = admit(&mut s, &mut [&mut slow, &mut b]);
    const TOTAL: u64 = 3000;
    // Ce que l'essai peut avoir d'avance sur celui qui lit, la moitié de sa file : après un trou, il ne rattrape pas son retard d'un coup, ce qui la ferait déborder sans que le joueur lent y soit pour rien.
    const AHEAD: u64 = 128;
    let (origin, read) = (Instant::now(), Arc::new(AtomicU64::new(0)));
    let told = read.clone();
    let reader = std::thread::spawn(move || {
        let mut ages = Vec::new();
        let mut expected = 0;
        while expected < TOTAL {
            match b.receive() {
                Some((_, m)) => {
                    if let Some((n, age)) = read_event(&m, origin) {
                        assert_eq!(n, expected, "un message manque, ou arrive deux fois ou dans le désordre");
                        expected += 1;
                        told.store(expected, Relaxed);
                        ages.push(age);
                    }
                }
                None => std::thread::yield_now(),
            }
            assert!(origin.elapsed() < LONG, "{expected} reçus");
        }
        (ages, b)
    });
    // 1 000 messages de 1 Kio par seconde, pendant 3 s ; le joueur lent ne lit jamais.
    let mut slow_departure = None;
    let mut sent = 0;
    while sent < TOTAL {
        let due = (origin.elapsed().as_secs_f64() * 1000.0) as u64;
        while sent < due.min(TOTAL).min(read.load(Relaxed) + AHEAD) {
            s.send(Target::All, event(sent, origin, 1000)).unwrap();
            sent += 1;
        }
        assert!(origin.elapsed() < LONG, "{sent} envoyés, {} lus", read.load(Relaxed));
        while let Some((Origin::Player(j), m)) = s.receive() {
            if let Message::Departure { reason } = m {
                assert_eq!(j, ids[0]);
                slow_departure.get_or_insert((origin.elapsed(), reason));
            }
        }
        std::thread::yield_now();
    }
    let (ages, b) = reader.join().unwrap();
    let (when, reason) = slow_departure.expect("le joueur lent est renvoyé");
    assert!(reason.contains("outgoing queue full"), "{reason}");
    let start = Instant::now();
    while slow.monitor().closing().is_none() {
        assert!(start.elapsed() < Duration::from_secs(10), "le joueur lent n'apprend pas son renvoi");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(b.monitor().closing().is_none(), "l'autre joueur reste connecté");
    let (p50, p99, max) = quantiles(ages);
    println!(
        "joueur lent renvoyé après {:.0} ms ; l'autre : {TOTAL} messages de 1 Kio, âge p50 {:.2} ms, p99 {:.2} ms, max {:.2} ms",
        ms(when),
        ms(p50),
        ms(p99),
        ms(max)
    );
    p99
}

/// Ce client frappe à la porte : son numéro, avant l'accueil.
fn knock(s: &mut ServerEndpoint, c: &mut ClientEndpoint) -> u32 {
    c.send(Target::Server, Message::Arrival { name: "c".to_owned(), identifiers: Vec::new() }).unwrap();
    let start = Instant::now();
    loop {
        if let Some((Origin::Player(j), Message::Arrival { .. })) = s.receive() {
            return j;
        }
        assert!(start.elapsed() < Duration::from_secs(20), "arrivée attendue");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// L'accueil comme le fait la couche : tout l'état d'un coup, puis la première ressource.
fn welcome_with(s: &mut ServerEndpoint, id: u32, values: usize, size: usize) {
    s.send(Target::Player(id), Message::Welcome { id }).unwrap();
    let payload: Arc<[u8]> = vec![0xc0; size].into();
    for i in 0..values {
        s.send(Target::Player(id), Message::State { key: format!("cle{i}").into(), payload: payload.clone() }).unwrap();
    }
    s.send(Target::Player(id), Message::Resource { name: "sp-a".to_owned(), start: true }).unwrap();
}

/// Le client lit jusqu'à sa première ressource : les valeurs reçues, dans l'ordre.
fn values_before_entering(c: &mut ClientEndpoint) -> usize {
    let (start, mut seen) = (Instant::now(), 0);
    loop {
        match c.receive() {
            Some((_, Message::State { key, .. })) => {
                assert_eq!(&*key, format!("cle{seen}"), "dans l'ordre");
                seen += 1;
            }
            Some((_, Message::Resource { .. })) => return seen,
            Some(_) => {}
            None => std::thread::sleep(Duration::from_millis(1)),
        }
        assert!(start.elapsed() < Duration::from_secs(120), "{seen} valeurs reçues");
    }
}

/// Un joueur reçoit tout l'état du serveur d'un coup à son arrivée : vingt mille valeurs ne font pas de lui un joueur trop lent.
#[test]
fn a_player_enters_a_server_with_a_large_state() {
    let settings = Settings { bytes_per_second: 0, ..Settings::default() };
    let mut s = listen(settings.clone());
    let mut c = connect(s.address(), s.public_key(), &settings);
    let id = knock(&mut s, &mut c);
    // Rien n'est lu pendant l'envoi : les deux files et la fenêtre de la connexion n'en tiendraient pas la moitié.
    welcome_with(&mut s, id, 20_000, 200);
    assert_eq!(values_before_entering(&mut c), 20_000);
    assert!(c.monitor().closing().is_none());
}

/// L'arrivée part au débit des fichiers, celui que le serveur a choisi ; entré, le joueur revient au sien.
#[test]
fn an_arrival_goes_at_the_speed_of_the_files() {
    let settings = Settings { bytes_per_second: 256_000, burst: 64 << 10, files_per_second: 2_000_000, burst_files: 64 << 10, ..Settings::default() };
    let mut s = listen(settings.clone());
    let mut c = connect(s.address(), s.public_key(), &settings);
    let id = knock(&mut s, &mut c);
    let start = Instant::now();
    welcome_with(&mut s, id, 2_000, 1_000);
    assert_eq!(values_before_entering(&mut c), 2_000);
    // Deux mégaoctets à deux par seconde ; à son débit de joueur, il en aurait attendu près de huit.
    let entered = start.elapsed();
    assert!(entered > Duration::from_millis(900) && entered < Duration::from_secs(6), "{entered:?}");
    let start = Instant::now();
    for n in 0..500 {
        s.send(Target::Player(id), event(n, start, 1_000)).unwrap();
    }
    wait_message(&mut c, Duration::from_secs(60), |m| read_event(m, start).is_some_and(|(n, _)| n == 499));
    let played = start.elapsed();
    assert!(played > Duration::from_millis(1_500), "un demi-mégaoctet à 256 Ko par seconde : {played:?}");
}

/// Deux mégaoctets partent vers celui qui arrive ; celui qui joue reçoit tout, dans l'ordre, au même rythme.
#[test]
fn a_player_who_plays_feels_nothing_of_an_arrival() {
    // Un PC plein peut retarder n'importe qui : trois essais pour le rythme, jamais pour l'ordre ni le compte.
    let seen: Vec<(Duration, Duration)> = (0..3).map(|_| rhythm_during_an_arrival(2_000, 1_000)).collect();
    assert!(seen.iter().any(|(before, during)| *during < *before + Duration::from_millis(60)), "avant, pendant : {seen:?}");
}

/// Soixante messages par seconde vers un joueur, trois secondes ; après la première, un autre arrive avec cet état. L'âge au 99e centile, avant et pendant l'arrivée.
fn rhythm_during_an_arrival(values: usize, size: usize) -> (Duration, Duration) {
    const TOTAL: u64 = 180;
    let settings = Settings::default();
    let mut s = listen(settings.clone());
    let mut playing = connect(s.address(), s.public_key(), &settings);
    let ids = admit(&mut s, &mut [&mut playing]);
    let mut arriving = connect(s.address(), s.public_key(), &settings);
    let id = knock(&mut s, &mut arriving);
    let origin = Instant::now();
    let reader = std::thread::spawn(move || {
        let mut ages = Vec::new();
        while (ages.len() as u64) < TOTAL {
            match playing.receive() {
                Some((_, m)) => {
                    if let Some((n, age)) = read_event(&m, origin) {
                        assert_eq!(n, ages.len() as u64, "un message manque, ou n'est pas à sa place");
                        ages.push(age);
                    }
                }
                None => std::thread::sleep(Duration::from_micros(200)),
            }
            assert!(origin.elapsed() < Duration::from_secs(60), "{} reçus", ages.len());
        }
        ages
    });
    let newcomer = std::thread::spawn(move || (values_before_entering(&mut arriving), arriving.monitor().closing().is_none()));
    for n in 0..TOTAL {
        if n == 60 {
            welcome_with(&mut s, id, values, size);
        }
        s.send(Target::Player(ids[0]), event(n, origin, 200)).unwrap();
        while s.receive().is_some() {}
        std::thread::sleep((origin + Duration::from_micros(16_667 * (n + 1))).saturating_duration_since(Instant::now()));
    }
    assert_eq!(newcomer.join().unwrap(), (values, true));
    let ages = reader.join().unwrap();
    (quantiles(ages[..60].to_vec()).1, quantiles(ages[60..].to_vec()).1)
}

/// Mesure (`--ignored --nocapture`, en release) : ce qu'une arrivée supporte, à travers une ligne de 110 ms aller-retour. Une valeur pèse ce que pèse celle d'un joueur : une clé
/// courte, un mot ou un nombre.
#[test]
#[ignore = "mesure"]
fn what_an_arrival_holds() {
    let settings = Settings::default();
    let mut s = listen(settings.clone());
    let line = Profile { min_delay: Duration::from_millis(55), max_delay: Duration::from_millis(55), ..Profile::PERFECT };
    for (players, values) in [(64, 20), (500, 20), (1_000, 20), (1_000, 50), (2_000, 50), (2_000, 100)] {
        let relay = Relay::launch(s.address(), line, line, 7).unwrap();
        let mut c = connect(relay.address(), s.public_key(), &settings);
        let id = knock(&mut s, &mut c);
        let start = Instant::now();
        welcome_with(&mut s, id, players * values, 24);
        let posed = start.elapsed();
        let seen = values_before_entering(&mut c);
        println!("{players} joueurs, {values} valeurs chacun : {seen} valeurs, posées en {:.1} ms par le serveur, reçues en {:.2} s", ms(posed), start.elapsed().as_secs_f64());
        assert!(c.monitor().closing().is_none());
    }
}

/// Une liaison coupée net (le câble) : le serveur le voit comme un départ, le joueur comme une connexion perdue. Sans
/// reprise.
#[test]
fn outage_is_view_as_departure() {
    let settings = Settings {
        inactivity_delay: Duration::from_secs(3),
        heartbeat: Duration::from_secs(1),
        resume_delay: Duration::ZERO,
        ..Settings::default()
    };
    let mut s = listen(settings.clone());
    let relay = Relay::launch(s.address(), Profile::PERFECT, Profile::PERFECT, 7).unwrap();
    let mut c = connect(relay.address(), s.public_key(), &settings);
    let monitor = c.monitor();
    let ids = admit(&mut s, &mut [&mut c]);
    relay.cut(true);
    let start = Instant::now();
    let reason = loop {
        if let Some((Origin::Player(j), Message::Departure { reason })) = s.receive() {
            assert_eq!(j, ids[0]);
            break reason;
        }
        assert!(start.elapsed() < Duration::from_secs(15), "pas de départ");
        std::thread::sleep(Duration::from_millis(5));
    };
    let seen = start.elapsed();
    assert_eq!(reason, "connection timed out");
    let kick = wait_message(&mut c, Duration::from_secs(10), |m| matches!(m, Message::Kick { .. }));
    assert_eq!(kick, Message::Kick { reason: "connection lost: connection timed out".to_owned() });
    assert_eq!(monitor.closing(), Some((None, "connection timed out".to_owned())));
    assert!(c.send(Target::Server, Message::Command { text: "x".to_owned() }).is_err());
    println!("coupure vue par le serveur en {:.2} s (délai d'inactivité : 3 s)", seen.as_secs_f64());
    assert!(seen >= Duration::from_secs(2) && seen < Duration::from_secs(8), "{seen:?}");
}

/// Une coupure plus courte que le délai d'inactivité : la connexion reprend d'elle-même, sans départ, et ce qui a été
/// envoyé pendant la coupure arrive, dans l'ordre (QUIC le renvoie).
#[test]
fn outage_short_resumes_without_departure() {
    let settings = Settings { inactivity_delay: Duration::from_secs(6), ..Settings::default() };
    let mut s = listen(settings.clone());
    let relay = Relay::launch(s.address(), Profile::PERFECT, Profile::PERFECT, 9).unwrap();
    let mut c = connect(relay.address(), s.public_key(), &settings);
    let ids = admit(&mut s, &mut [&mut c]);
    let origin = Instant::now();
    relay.cut(true);
    for n in 0..20 {
        s.send(Target::Player(ids[0]), event(n, origin, 100)).unwrap();
    }
    std::thread::sleep(Duration::from_secs(2));
    relay.cut(false);
    for expected in 0..20 {
        let m = wait_message(&mut c, Duration::from_secs(10), |m| matches!(m, Message::Event { .. }));
        assert_eq!(read_event(&m, origin).unwrap().0, expected);
    }
    std::thread::sleep(Duration::from_millis(200));
    assert!(s.receive().is_none(), "aucun départ");
    assert!(c.monitor().closing().is_none());
    println!("coupure de 2 s : reprise, {} paquets jetés par le relais", relay.counters().cuts);
}

/// Ce qu'un échange dans les deux sens à travers le simulateur a donné.
struct Exchange {
    total: u64,
    bytes: f64,
    from_player: Duration,
    from_server: Duration,
    ages: Vec<Duration>,
    measures: macca_network::Measures,
    relay: macca_network::simulator::RelayCounters,
}

/// `TOTAL` messages dans chaque sens à la fois, à travers le mauvais réseau du plan : chacun doit arriver une fois,
/// dans l'ordre. Des tailles de 0 à 300 octets, et un message de 64 Kio au milieu.
fn exchange_through_simulator(settings: Settings, seed: u64, total: u64) -> Exchange {
    let profile = Profile::half(Duration::from_millis(300), Duration::from_millis(500), 0.05, 0.02);
    let mut s = listen(settings.clone());
    let relay = Relay::launch(s.address(), profile, profile, seed).unwrap();
    let mut c = connect(relay.address(), s.public_key(), &settings);
    let ids = admit(&mut s, &mut [&mut c]);
    let size = move |n: u64| if n == total / 2 { 64 << 10 } else { ((n * 7919) % 301) as usize };
    let origin = Instant::now();
    let client = std::thread::spawn(move || {
        for n in 0..total {
            c.send(Target::Server, event(n, origin, size(n))).unwrap();
        }
        let mut ages = Vec::new();
        let mut expected = 0;
        while expected < total {
            match c.receive() {
                Some((_, m)) => {
                    let (n, age) = read_event(&m, origin).unwrap();
                    assert_eq!(n, expected, "du serveur : un message manque, ou arrive deux fois ou dans le désordre");
                    expected += 1;
                    ages.push(age);
                }
                None => std::thread::sleep(Duration::from_millis(1)),
            }
            assert!(origin.elapsed() < Duration::from_secs(180), "{expected} reçus du serveur");
        }
        (ages, origin.elapsed(), c)
    });
    for n in 0..total {
        s.send(Target::Player(ids[0]), event(n, origin, size(n))).unwrap();
    }
    let mut expected = 0;
    while expected < total {
        match s.receive() {
            Some((Origin::Player(_), m)) => {
                let (n, _) = read_event(&m, origin).unwrap();
                assert_eq!(n, expected, "du joueur : un message manque, ou arrive deux fois ou dans le désordre");
                expected += 1;
            }
            Some(other) => panic!("{other:?}"),
            None => std::thread::sleep(Duration::from_millis(1)),
        }
        assert!(origin.elapsed() < Duration::from_secs(180), "{expected} reçus du joueur");
    }
    let from_player = origin.elapsed();
    let (ages, from_server, c) = client.join().unwrap();
    Exchange {
        total,
        bytes: (0..total).map(|n| size(n) as f64 + 40.0).sum::<f64>(),
        from_player,
        from_server,
        ages,
        measures: c.monitor().measures(),
        relay: relay.counters(),
    }
}

impl Exchange {
    fn tell(&self, what: &str) {
        let (p50, p99, max) = quantiles(self.ages.clone());
        println!(
            "{what} : {} messages (≈ {:.0} Kio) par sens ; du joueur au serveur en {:.1} s ({:.1} Kio/s), du serveur au \
             joueur en {:.1} s ({:.1} Kio/s) ; âge à l'arrivée p50 {:.0} ms, p99 {:.0} ms, max {:.0} ms ; aller-retour \
             QUIC {:.0} ms ; paquets perdus {} sur {} envoyés par le joueur ; relais {:?}",
            self.total,
            self.bytes / 1024.0,
            self.from_player.as_secs_f64(),
            self.bytes / 1024.0 / self.from_player.as_secs_f64(),
            self.from_server.as_secs_f64(),
            self.bytes / 1024.0 / self.from_server.as_secs_f64(),
            ms(p50),
            ms(p99),
            ms(max),
            ms(self.measures.rtt),
            self.measures.lost_packets,
            self.measures.sent_packets,
            self.relay
        );
    }
}

/// À travers le mauvais réseau du plan, dans les deux sens à la fois : chaque message arrive une fois, dans l'ordre.
#[test]
fn through_simulator_each_message_arrive_once_in_order() {
    let e = exchange_through_simulator(Settings::default(), 3, 1000);
    e.tell("à travers le simulateur, budget par défaut");
    assert!(e.relay.lost > 0, "le relais a bien perdu des paquets");
}

// ---------------------------------------------------------------------------------------------------------------------
// Les mesures (ignorées par défaut).

#[cfg(windows)]
fn memory_process() -> (usize, usize) {
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    // SAFETY: une structure de nombres, remplie par Windows ; sa taille est dite dans `cb`.
    unsafe {
        let mut c: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
        c.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        if K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) == 0 {
            return (0, 0);
        }
        (c.WorkingSetSize, c.PagefileUsage)
    }
}

#[cfg(not(windows))]
fn memory_process() -> (usize, usize) {
    (0, 0)
}

/// Un serveur qui renvoie chaque événement à son joueur, sur son fil, jusqu'à `end`.
fn echo(mut s: ServerEndpoint, end: Arc<AtomicBool>) -> std::thread::JoinHandle<ServerEndpoint> {
    std::thread::spawn(move || {
        while !end.load(Relaxed) {
            match s.receive() {
                Some((Origin::Player(j), Message::Arrival { .. })) => {
                    let _ = s.send(Target::Player(j), Message::Welcome { id: j });
                }
                Some((Origin::Player(j), m @ Message::Event { .. })) => {
                    let _ = s.send(Target::Player(j), m);
                }
                Some(_) => {}
                None => std::thread::yield_now(),
            }
        }
        s
    })
}

/// Des allers-retours un par un : le temps applicatif, comparé à celui de QUIC.
fn round_trips(c: &mut ClientEndpoint, n: u64, size: usize, origin: Instant) -> Vec<Duration> {
    let mut time = Vec::new();
    for i in 0..n {
        c.send(Target::Server, event(i, origin, size)).unwrap();
        let m = wait_message(c, Duration::from_secs(30), |m| matches!(m, Message::Event { .. }));
        let (number, age) = read_event(&m, origin).unwrap();
        assert_eq!(number, i);
        time.push(age);
    }
    time
}

#[test]
#[ignore]
fn on_this_pc_measures() {
    let without_budget = Settings { bytes_per_second: 0, ..Settings::default() };
    let s = listen(without_budget.clone());
    let (address, key, server_monitor) = (s.address(), s.public_key(), s.monitor());
    let end = Arc::new(AtomicBool::new(false));
    let thread = echo(s, end.clone());
    let mut c = connect(address, key, &without_budget);
    c.send(Target::Server, Message::Arrival { name: "mesure".into(), identifiers: Vec::new() }).unwrap();
    wait_message(&mut c, Duration::from_secs(10), |m| matches!(m, Message::Welcome { .. }));
    let origin = Instant::now();

    // 1. L'aller-retour applicatif (le fil des scripts du joueur au fil du serveur, et retour).
    round_trips(&mut c, 200, 32, origin);
    let (p50, p99, max) = quantiles(round_trips(&mut c, 2000, 32, origin));
    let rtt = c.monitor().measures().rtt;
    println!(
        "aller-retour applicatif sur ce PC (2 000, un par un) : p50 {:.3} ms, p99 {:.3} ms, max {:.3} ms ; QUIC l'estime \
         à {:.3} ms",
        ms(p50),
        ms(p99),
        ms(max),
        ms(rtt)
    );

    // 2. Le débit sans budget, du joueur au serveur et retour (l'écho), en messages de 1 Kio.
    let n = 20_000u64;
    let start = Instant::now();
    let mut received_watch = 0u64;
    let mut sent = 0u64;
    while received_watch < n {
        while sent < n && sent - received_watch < 2000 {
            if c.send(Target::Server, event(sent, origin, 1024)).is_err() {
                break;
            }
            sent += 1;
        }
        while let Some((_, m)) = c.receive() {
            if matches!(m, Message::Event { .. }) {
                received_watch += 1;
            }
        }
        std::thread::yield_now();
    }
    let duration = start.elapsed().as_secs_f64();
    println!(
        "débit sans budget (écho, messages de 1 Kio) : {:.0} messages/s, {:.1} Mio/s dans chaque sens",
        n as f64 / duration,
        n as f64 * 1064.0 / duration / (1 << 20) as f64
    );
    end.store(true, Relaxed);
    let s = thread.join().unwrap();
    drop(c);
    drop(s);
    drop(server_monitor);

    // 3. Le budget par défaut (64 000 octets/s) : le débit tenu, une fois la rafale passée.
    let settings = Settings::default();
    let mut s = listen(settings.clone());
    let mut c = connect(s.address(), s.public_key(), &settings);
    let ids = admit(&mut s, &mut [&mut c]);
    let origin = Instant::now();
    for i in 0..1000 {
        s.send(Target::Player(ids[0]), event(i, origin, 1000)).unwrap();
    }
    let mut arrivals = Vec::new();
    while arrivals.len() < 1000 {
        match c.receive() {
            Some((_, Message::Event { .. })) => arrivals.push(origin.elapsed()),
            _ => std::thread::sleep(Duration::from_millis(1)),
        }
    }
    // La rafale (128 Kio) part d'un coup ; le reste au débit du budget.
    let burst = (128 << 10) / 1040;
    let held = (1000 - burst - 1) as f64 * 1040.0 / (arrivals[999] - arrivals[burst]).as_secs_f64();
    println!(
        "budget de {} octets/s : 1 000 messages de 1 Kio en {:.1} s ; la rafale en {:.0} ms, puis {:.0} octets/s",
        settings.bytes_per_second,
        arrivals[999].as_secs_f64(),
        ms(arrivals[burst]),
        held
    );
    drop(c);
    drop(s);

    // 4. La mémoire : 50 joueurs connectés (les deux bouts dans ce processus).
    let (together_before, private_before) = memory_process();
    let mut s = listen(Settings::default());
    let mut clients: Vec<ClientEndpoint> =
        (0..50).map(|_| connect(s.address(), s.public_key(), &Settings::default())).collect();
    let mut refs: Vec<&mut ClientEndpoint> = clients.iter_mut().collect();
    admit(&mut s, &mut refs);
    std::thread::sleep(Duration::from_secs(1));
    let (together, private) = memory_process();
    println!(
        "mémoire pour 50 joueurs (serveur et joueurs dans ce processus, un fil de réseau par joueur) : +{:.1} Mio en \
         mémoire privée, +{:.1} Mio en mémoire vive, soit {:.0} Kio par joueur (privée)",
        (private - private_before) as f64 / (1 << 20) as f64,
        (together.saturating_sub(together_before)) as f64 / (1 << 20) as f64,
        (private - private_before) as f64 / 50.0 / 1024.0
    );
    let total: u64 = s.monitor().measures().iter().map(|m| m.sent_udp + m.received_udp).sum();
    println!("octets UDP échangés pendant l'arrivée de 50 joueurs : {total}");
}

#[test]
#[ignore]
fn simulator_through_measures() {
    let profile = Profile::half(Duration::from_millis(300), Duration::from_millis(500), 0.05, 0.02);
    let settings = Settings::default();
    let s = listen(settings.clone());
    let (address, key) = (s.address(), s.public_key());
    let end = Arc::new(AtomicBool::new(false));
    let thread = echo(s, end.clone());
    let relay = Relay::launch(address, profile, profile, 11).unwrap();
    let start = Instant::now();
    let mut c = connect(relay.address(), key, &settings);
    let connection = start.elapsed();
    c.send(Target::Server, Message::Arrival { name: "mesure".into(), identifiers: Vec::new() }).unwrap();
    wait_message(&mut c, Duration::from_secs(20), |m| matches!(m, Message::Welcome { .. }));
    let admitted = start.elapsed();
    let origin = Instant::now();
    let (p50, p99, max) = quantiles(round_trips(&mut c, 50, 32, origin));
    let m = c.monitor().measures();
    println!(
        "à travers le simulateur (300 à 500 ms, 5 % de pertes, 2 % de désordre) : connexion en {:.2} s, admis en {:.2} s ; \
         aller-retour applicatif (50, un par un) p50 {:.0} ms, p99 {:.0} ms, max {:.0} ms ; QUIC l'estime à {:.0} ms ; \
         paquets perdus {} sur {}",
        connection.as_secs_f64(),
        admitted.as_secs_f64(),
        ms(p50),
        ms(p99),
        ms(max),
        ms(m.rtt),
        m.lost_packets,
        m.sent_packets
    );
    // Un gros message (128 Kio, la taille permise d'un événement) : le temps de son aller-retour.
    let t = Instant::now();
    c.send(Target::Server, event(7, origin, 128 << 10)).unwrap();
    wait_message(&mut c, Duration::from_secs(60), |m| matches!(m, Message::Event { .. }));
    println!("un événement de 128 Kio, aller et retour (dans la rafale du budget) : {:.2} s", t.elapsed().as_secs_f64());
    end.store(true, Relaxed);
    drop(c);
    let _ = thread.join();
    println!("relais : {:?}", relay.counters());
}

#[test]
#[ignore]
fn measures_cubic_and_bbr_under_losses() {
    // Sans budget : ce que le chemin laisse passer, selon le contrôle de congestion (les deux bouts réglés pareil).
    for congestion in [macca_network::Congestion::Cubic, macca_network::Congestion::Bbr] {
        let settings = Settings { bytes_per_second: 0, congestion, ..Settings::default() };
        let e = exchange_through_simulator(settings, 21, 2000);
        e.tell(&format!("sans budget, {congestion:?}"));
    }
    // Avec le budget par défaut (32 000 octets/s, rafale de 128 Kio) : lequel limite, le budget ou la congestion.
    for congestion in [macca_network::Congestion::Cubic, macca_network::Congestion::Bbr] {
        let settings = Settings { congestion, ..Settings::default() };
        let e = exchange_through_simulator(settings, 22, 2000);
        e.tell(&format!("budget par défaut, {congestion:?}"));
    }
}

/// Un envoi à beaucoup de joueurs passe par le fil de diffusion ; l'ordre de chaque joueur est
/// gardé entre ce qui va à tous et ce qui va à lui seul, envoyé juste après.
#[test]
fn order_is_guard_between_broadcasts_and_sends_at_single() {
    let settings = Settings { bytes_per_second: 0, ..Settings::default() };
    let mut s = listen(settings.clone());
    let mut clients: Vec<ClientEndpoint> = (0..20).map(|_| connect(s.address(), s.public_key(), &settings)).collect();
    let mut refs: Vec<&mut ClientEndpoint> = clients.iter_mut().collect();
    let ids: Arc<[u32]> = admit(&mut s, &mut refs).into();
    let origin = Instant::now();
    let mut number = 0u64;
    for _ in 0..200 {
        s.send(Target::Group(ids.clone()), event(number, origin, 16)).unwrap();
        s.send(Target::Player(ids[0]), event(number + 1, origin, 16)).unwrap();
        number += 2;
    }
    // Le premier joueur reçoit tout, dans l'ordre ; les autres, les envois à tous, dans l'ordre.
    for (i, c) in clients.iter_mut().enumerate() {
        let expected: Vec<u64> = if i == 0 { (0..number).collect() } else { (0..number).step_by(2).collect() };
        let mut received_watch = Vec::new();
        let start = Instant::now();
        while received_watch.len() < expected.len() {
            assert!(start.elapsed() < Duration::from_secs(20), "joueur {i} : {} reçus sur {}", received_watch.len(), expected.len());
            match c.receive() {
                Some((_, m)) => received_watch.extend(read_event(&m, origin).map(|(n, _)| n)),
                None => std::thread::sleep(Duration::from_millis(1)),
            }
        }
        assert_eq!(received_watch, expected, "joueur {i}");
    }
}

/// Ce qu'un envoi à un groupe coûte au fil qui l'appelle (celui des scripts du serveur), à
/// 50, 200 et 500 joueurs, et ce qu'il faut pour que tous l'aient reçu. Les joueurs vident leur file sur quatre fils.
#[test]
#[ignore]
fn diffusion_measure() {
    use std::sync::atomic::AtomicU64;
    for n in [50usize, 200, 500] {
        let settings = Settings { bytes_per_second: 0, max_players: 1000, ..Settings::default() };
        let mut s = listen(settings.clone());
        let mut clients: Vec<ClientEndpoint> =
            (0..n).map(|_| connect(s.address(), s.public_key(), &settings)).collect();
        let mut refs: Vec<&mut ClientEndpoint> = clients.iter_mut().collect();
        let ids: Arc<[u32]> = admit(&mut s, &mut refs).into();
        let end = Arc::new(AtomicBool::new(false));
        let received_watch = Arc::new(AtomicU64::new(0));
        let mut batches: Vec<Vec<ClientEndpoint>> = (0..4).map(|_| Vec::new()).collect();
        for (i, c) in clients.into_iter().enumerate() {
            batches[i % 4].push(c);
        }
        let readers: Vec<_> = batches
            .into_iter()
            .map(|mut batch| {
                let (end, received_watch) = (end.clone(), received_watch.clone());
                std::thread::spawn(move || {
                    while !end.load(Relaxed) {
                        let mut nothing = true;
                        for c in &mut batch {
                            while let Some((_, m)) = c.receive() {
                                if matches!(m, Message::Event { .. }) {
                                    received_watch.fetch_add(1, Relaxed);
                                }
                                nothing = false;
                            }
                        }
                        if nothing {
                            std::thread::sleep(Duration::from_micros(200));
                        }
                    }
                    batch
                })
            })
            .collect();
        let origin = Instant::now();
        let sends = 2000u64;
        let mut time = Vec::with_capacity(sends as usize);
        let start = Instant::now();
        for k in 0..sends {
            let m = event(k, origin, 128);
            let t = Instant::now();
            s.send(Target::Group(ids.clone()), m).unwrap();
            time.push(t.elapsed());
            // Dix envois toutes les 2 ms au plus : 5 000 par seconde, ce que les joueurs lisent sans déborder.
            if k % 10 == 9 {
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        let expected = sends * n as u64;
        let delay = Instant::now() + Duration::from_secs(60);
        while received_watch.load(Relaxed) < expected && Instant::now() < delay {
            std::thread::sleep(Duration::from_millis(1));
        }
        let all = start.elapsed();
        end.store(true, Relaxed);
        let batches: Vec<Vec<ClientEndpoint>> = readers.into_iter().map(|f| f.join().unwrap()).collect();
        let mean = time.iter().sum::<Duration>() / sends as u32;
        let (p50, p99, max) = quantiles(time);
        println!(
            "diffusion à {n} joueurs : sur le fil qui envoie, p50 {:.1} µs, p99 {:.1} µs, max {:.1} µs, moyenne {:.1} µs \
             ({:.0} ns par joueur) ; reçus {} sur {} en {:.2} s",
            p50.as_secs_f64() * 1e6,
            p99.as_secs_f64() * 1e6,
            max.as_secs_f64() * 1e6,
            mean.as_secs_f64() * 1e6,
            mean.as_secs_f64() * 1e9 / n as f64,
            received_watch.load(Relaxed),
            expected,
            all.as_secs_f64()
        );
        drop(batches);
        drop(s);
    }
}
