//! Le code des ressources arrive aux joueurs par le réseau, sur ce PC puis à travers un mauvais réseau simulé : la
//! deuxième connexion ne télécharge rien, un `restart` ne renvoie que le fichier changé, un fichier serveur n'est
//! jamais servi, un objet abîmé est refait ou retéléchargé seul. Les temps et débits s'écrivent avec `--nocapture`.

mod shared;

use std::net::SocketAddr;
use std::path::Path;
use std::time::{Duration, Instant};

use shared::wait_until;
use shared::content::{
    ContentClient, SEED, SERVER_SECRETS, ContentServer, client_lua, rate, content_files, content_folder, write, files_of,
};
use macca_content::{ServerKey, Hash, public_hash};
use macca_network::Settings;
use macca_network::simulator::{Profile, Relay};

/// L'objet d'un fichier d'une ressource, dans la dernière préparation du serveur : son empreinte et sa taille.
fn object(s: &ContentServer, resource: &str, path: &str) -> (Hash, u64) {
    let p = s.content.last().expect("une préparation");
    let r = p.content.resources.iter().find(|r| r.name == resource).unwrap();
    let f = r.files.iter().find(|f| f.path == path).unwrap();
    (f.hash, f.object_size)
}

/// L'adresse où se connecte un client : le serveur, ou un relais de mauvais réseau neuf devant lui.
struct Route {
    profile: Option<Profile>,
    relay: Vec<Relay>,
}

impl Route {
    fn to(&mut self, s: &ContentServer) -> SocketAddr {
        match self.profile {
            None => s.address,
            Some(p) => {
                let r = Relay::launch(s.address, p, p, self.relay.len() as u64 + 1).unwrap();
                let a = r.address();
                self.relay.push(r);
                a
            }
        }
    }
}

/// Le scénario, le même sur ce PC et à travers le mauvais réseau.
fn unfold(route: &mut Route, network: Settings, delay: Duration, big: usize) {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve) = (d.path().join("data"), d.path().join("reserve"));
    content_folder(&data, big);
    let s = ContentServer::launch(&data, network.clone());

    // 1. Le premier client : tout se télécharge, puis ses ressources démarrent.
    let mut a = ContentClient::launch("Alice", route.to(&s), s.key, network.clone(), &reserve);
    let ma = a.monitor.measures();
    let prep = s.content.last().unwrap();
    let all = prep.report.objects_bytes;
    assert_eq!((ma.objects as usize, ma.objects_bytes), (prep.report.files, all), "{ma:?}");
    println!(
        "première connexion : {} objets, {} octets, contenu prêt en {:.2} s ({:.1} Kio/s)",
        ma.objects,
        ma.objects_bytes,
        a.connection.as_secs_f64(),
        rate(ma.objects_bytes, a.connection)
    );
    for expected in ["[essai-contenu] client\tversion\t1\tlib", &format!("[essai-contenu] gros\t{big}"), "[essai-contenu] pong\t1"] {
        a.lines.wait(expected, delay);
    }
    a.lines.wait("[essai-contenu] serveur lisible\tfalse", delay);

    // 2. Une deuxième connexion depuis ce PC (la même réserve) : 0 octet, et les ressources démarrent.
    let b = ContentClient::launch("Bob", route.to(&s), s.key, network.clone(), &reserve);
    let mb = b.monitor.measures();
    assert_eq!((mb.objects, mb.objects_bytes), (0, 0), "{mb:?}");
    println!("deuxième connexion : 0 octet, contenu prêt en {:.2} s", b.connection.as_secs_f64());
    b.lines.wait("[essai-contenu] client\tversion\t1\tlib", delay);
    b.lines.wait("[essai-contenu] pong\t1", delay);

    // 3. Un fichier client change chez le serveur, puis `restart` : chaque client ne reçoit que lui, et redémarre la
    //    ressource sur le nouveau code.
    write(&data, "resources/[essais]/essai-contenu/cl.lua", client_lua(2).as_bytes());
    let (ma, mb) = (a.monitor.measures(), b.monitor.measures());
    let t = Instant::now();
    s.command("restart essai-contenu");
    for c in [&a, &b] {
        c.lines.wait("[essai-contenu] client\tversion\t2\tlib", delay);
    }
    let propagation = t.elapsed();
    let (_, size) = object(&s, "essai-contenu", "cl.lua");
    let mut sent = 0;
    for (c, before) in [(&a, &ma), (&b, &mb)] {
        c.lines.wait("[essai-contenu] pong\t2", delay);
        let after = c.monitor.measures();
        // Leur réserve est la même : le second peut y trouver le fichier que le premier vient de recevoir.
        let new = (after.objects - before.objects, after.objects_bytes - before.objects_bytes);
        assert!(new == (1, size) || new == (0, 0), "{after:?}");
        sent += new.0;
        assert!(after.content > before.content);
        // Jamais redémarrée sur l'ancien code.
        assert_eq!(c.lines.count("[essai-contenu] client\tversion\t1"), 1, "{:#?}", c.lines.all());
    }
    assert!(sent >= 1, "le fichier changé est parti au moins une fois");
    s.lines.wait(&format!("ping de\t{}\t2", a.monitor.player()), delay);
    println!("restart d'une ressource modifiée : un objet de {size} octets à chaque client, nouveau code en {:.2} s", propagation.as_secs_f64());

    // 4. Rien du code serveur chez le joueur : ni au manifeste, ni en clair dans sa réserve.
    for r in &prep.content.resources {
        assert!(r.files.iter().all(|f| !f.path.starts_with("sv")), "{}: {:?}", r.name, r.files);
    }
    for (p, content) in files_of(&reserve) {
        for mark in SERVER_SECRETS.iter().chain(&["print(", "fx_version"]) {
            assert!(!content.windows(mark.len()).any(|w| w == mark.as_bytes()), "{mark} en clair dans {}", p.display());
        }
    }

    // 5. Le premier client part et revient : 0 octet.
    a.stop();
    let a2 = ContentClient::launch("Alice", route.to(&s), s.key, network.clone(), &reserve);
    assert_eq!(a2.monitor.measures().objects_bytes, 0);
    a2.lines.wait("[essai-contenu] client\tversion\t2\tlib", delay);
    println!("retour du premier client : 0 octet, contenu prêt en {:.2} s", a2.connection.as_secs_f64());
    // Aucune demande refusée, aucun envoi en échec côté serveur.
    for m in s.monitor.measures() {
        assert_eq!(m.refuses_objects, 0, "{m:?}");
    }
    assert_eq!(s.lines.count("message not sent"), 0, "{:#?}", s.lines.all());
}

/// Le mauvais réseau des essais : 300 à 500 ms d'aller-retour, 5 % de pertes et 2 % de paquets doublés, dans chaque
/// sens.
fn network_bad() -> Route {
    let profile = Profile::half(Duration::from_millis(300), Duration::from_millis(500), 0.05, 0.02);
    Route { profile: Some(profile), relay: Vec::new() }
}

fn on_this_pc() -> Route {
    Route { profile: None, relay: Vec::new() }
}

#[test]
fn code_arrives_over_network_on_this_pc() {
    unfold(&mut on_this_pc(), Settings::default(), Duration::from_secs(20), 192 << 10);
}

#[test]
fn code_arrives_over_bad_network() {
    let network = Settings { inactivity_delay: Duration::from_secs(10), ..Settings::default() };
    let mut route = network_bad();
    let start = Instant::now();
    unfold(&mut route, network, Duration::from_secs(90), 96 << 10);
    let (lost, unordered) = route.relay.iter().fold((0, 0), |(p, d), r| (p + r.counters().lost, d + r.counters().unordered));
    println!("scénario complet à travers le relais : {:.1} s ; {lost} paquets perdus, {unordered} désordonnés", start.elapsed().as_secs_f64());
    assert!(lost > 0, "le relais a bien abîmé la liaison");
}

/// Le serveur le refait depuis son fichier, le joueur le redemande, et ses ressources démarrent.
#[test]
fn damaged_object_cache_server_is_never_served() {
    cache_damaged_object(&mut on_this_pc(), Duration::from_secs(20));
}

#[test]
fn damaged_object_cache_is_never_served_through_bad_network() {
    cache_damaged_object(&mut network_bad(), Duration::from_secs(60));
}

fn cache_damaged_object(route: &mut Route, delay: Duration) {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve) = (d.path().join("data"), d.path().join("reserve"));
    content_folder(&data, 64 << 10);
    let network = Settings { inactivity_delay: Duration::from_secs(10), ..Settings::default() };
    let s = ContentServer::launch(&data, network.clone());
    wait_until("la première préparation", Duration::from_secs(20), || s.content.last().is_some_and(|p| p.report.resources == 2));
    let (hash, _) = object(&s, "essai-contenu", "donnees/gros.bin");
    let h = hash.hex();
    let path = data.join("cache/send/objects").join(&h[..2]).join(&h);
    let mut damaged = std::fs::read(&path).unwrap();
    let middle = damaged.len() / 2;
    damaged[middle] ^= 0x55;
    std::fs::write(&path, &damaged).unwrap();
    let c = ContentClient::launch("Alice", route.to(&s), s.key, network, &reserve);
    c.lines.wait("[essai-contenu] gros\t65536", delay);
    let m = s.measures(c.monitor.player());
    assert!(m.refuses_objects >= 1, "{m:?}");
    assert!(c.monitor.measures().refuses_objects >= 1);
    // Le cache est refait : l'objet est de nouveau celui du manifeste.
    assert_eq!(Hash::of(&std::fs::read(&path).unwrap()), hash);
}

#[test]
fn damaged_object_in_reserve_is_redownloaded_alone() {
    damaged_object_in_reserve(&mut on_this_pc(), Duration::from_secs(20));
}

#[test]
fn damaged_object_in_reserve_is_redownloaded_through_bad_network() {
    damaged_object_in_reserve(&mut network_bad(), Duration::from_secs(60));
}

fn damaged_object_in_reserve(route: &mut Route, delay: Duration) {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve) = (d.path().join("data"), d.path().join("reserve"));
    content_folder(&data, 16 << 10);
    let network = Settings { inactivity_delay: Duration::from_secs(10), ..Settings::default() };
    let s = ContentServer::launch(&data, network.clone());
    let mut a = ContentClient::launch("Alice", route.to(&s), s.key, network.clone(), &reserve);
    a.lines.wait("[essai-contenu] client\tversion\t1\tlib", delay);
    a.stop();
    let (hash, size) = object(&s, "essai-contenu", "cl.lua");
    let h = hash.hex();
    let storage = reserve.join(public_hash(&ServerKey::from_seed(&SEED).public()));
    let path = storage.join(&h[..2]).join(&h);
    let mut damaged = std::fs::read(&path).unwrap();
    let last = damaged.len() - 1;
    damaged[last] ^= 1;
    std::fs::write(&path, &damaged).unwrap();
    let b = ContentClient::launch("Alice", route.to(&s), s.key, network, &reserve);
    let m = b.monitor.measures();
    assert_eq!((m.objects, m.objects_bytes), (1, size), "{m:?}");
    b.lines.wait("[essai-contenu] client\tversion\t1\tlib", delay);
    assert!(Path::new(&path).is_file());
}

// -----------------------------------------------------------------------------------------------------------------
// Les mesures, ignorées par défaut :
// `cargo test --release -p macca-network --test content measure -- --ignored --nocapture --test-threads=1`

/// Deux joueurs qui téléchargent en même temps se le partagent (sans budget par joueur).
#[test]
fn shared_budget_files_holds_for_all() {
    let d = tempfile::tempdir().unwrap();
    let data = d.path().join("data");
    content_folder(&data, 1 << 20);
    let network = Settings {
        files_per_second: 0,
        files_total_per_second: 1 << 20,
        burst_total_files: 256 << 10,
        ..Settings::default()
    };
    let s = ContentServer::launch(&data, network.clone());
    wait_until("la préparation", Duration::from_secs(120), || {
        s.content.last().is_some_and(|p| p.report.resources == 2)
    });
    let start = Instant::now();
    let threads: Vec<_> = ["Alice", "Bob"]
        .into_iter()
        .map(|name| {
            let (network, reserve, address, key) = (network.clone(), d.path().join(format!("reserve-{name}")), s.address, s.key);
            std::thread::spawn(move || ContentClient::launch(name, address, key, network, &reserve).monitor.measures().objects_bytes)
        })
        .collect();
    let bytes: u64 = threads.into_iter().map(|f| f.join().unwrap()).sum();
    let duration = start.elapsed();
    println!("deux téléchargements au budget commun de 1 Mio/s : {bytes} octets en {:.2} s", duration.as_secs_f64());
    // Deux fois 1 Mio de données qui ne se compressent pas, moins la rafale (256 Kio), à 1 Mio/s pour tous.
    assert!(bytes >= 2 << 20, "{bytes}");
    assert!(duration >= Duration::from_millis(1500), "{duration:?} pour {bytes} octets : le budget commun ne tient pas");
}

fn quantiles(mut v: Vec<Duration>) -> (f64, f64, f64) {
    v.sort_unstable();
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    let rank = |q: f64| ms(v[((v.len() - 1) as f64 * q).round() as usize]);
    (rank(0.5), rank(0.99), ms(*v.last().unwrap()))
}

/// Un fichier de 32 Mio qui ne se compresse pas, au budget des fichiers par défaut, puis sans budget.
#[test]
#[ignore]
fn on_this_pc_rates_measure() {
    let d = tempfile::tempdir().unwrap();
    let data = d.path().join("data");
    content_folder(&data, 32 << 20);
    for (name, network) in [
        ("budget par défaut (8 Mio/s)", Settings::default()),
        ("sans budget", Settings { files_per_second: 0, ..Settings::default() }),
    ] {
        let s = ContentServer::launch(&data, network.clone());
        wait_until("la préparation", Duration::from_secs(120), || s.content.last().is_some_and(|p| p.report.resources == 2));
        let p = s.content.last().unwrap();
        println!("{name} : préparation {:.0} ms ({} objets, {} octets)", p.report.duration.as_secs_f64() * 1000.0, p.report.files, p.report.objects_bytes);
        let reserve = d.path().join(format!("reserve-{}", name.len()));
        let a = ContentClient::launch("Alice", s.address, s.key, network.clone(), &reserve);
        let m = a.monitor.measures();
        println!(
            "  première connexion : {} octets en {:.2} s, {:.1} Mio/s",
            m.objects_bytes,
            a.connection.as_secs_f64(),
            rate(m.objects_bytes, a.connection) / 1024.0
        );
        let b = ContentClient::launch("Bob", s.address, s.key, network, &reserve);
        println!("  deuxième connexion (même réserve) : {} octets, prêt en {:.3} s", b.monitor.measures().objects_bytes, b.connection.as_secs_f64());
    }
}

/// Les allers-retours d'un joueur pendant qu'un autre télécharge 32 Mio, sans budget des fichiers puis au budget par
/// défaut. Le serveur fait l'écho des événements, sans la couche des scripts.
#[test]
#[ignore]
fn measure_big_download_frozen_nobody() {
    freeze(0);
    freeze(Settings::default().files_per_second);
}

fn freeze(files_per_second: u32) {
    use macca_content::{Shipping, SendSettings};
    use macca_network::{ClientEndpoint, ServerEndpoint, ServerContent, Identity};
    use macca_resources::scriptings::Catalog;
    use macca_resources::transport::{Target, Message, Origin, Transport};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

    let d = tempfile::tempdir().unwrap();
    let data = d.path().join("data");
    content_folder(&data, 32 << 20);
    let network = Settings { files_per_second, bytes_per_second: 0, ..Settings::default() };
    println!("budget des fichiers : {} octets/s (0 : sans limite)", files_per_second);
    let catalog = Arc::new(Catalog::read(&data));
    let shipping = Shipping::new(ServerKey::from_seed(&SEED), &data.join("cache/send"), SendSettings::default());
    let content = ServerContent::launch(Arc::new(shipping), catalog).unwrap();
    let identity = Identity::from_bytes(&SEED).unwrap();
    let mut s = ServerEndpoint::listen_with("127.0.0.1:0".parse().unwrap(), &identity, network.clone(), Some(content.clone())).unwrap();
    let (address, key) = (s.address(), s.public_key());
    // Les deux ressources démarrent (comme la couche le dirait), puis la fin du démarrage.
    for name in ["essai-lib", "essai-contenu"] {
        s.send(Target::All, Message::Resource { name: name.to_owned(), start: true }).unwrap();
    }
    content.finished_startup();
    wait_until("la préparation", Duration::from_secs(120), || content.last().is_some_and(|p| p.report.resources == 2));
    let end = Arc::new(AtomicBool::new(false));
    let f = end.clone();
    let echo = std::thread::spawn(move || {
        while !f.load(Relaxed) {
            match s.receive() {
                Some((Origin::Player(j), Message::Arrival { .. })) => {
                    let _ = s.send(Target::Player(j), Message::Welcome { id: j });
                }
                Some((Origin::Player(j), m @ Message::Event { .. })) => {
                    let _ = s.send(Target::Player(j), m);
                }
                Some(_) => {}
                None => std::thread::sleep(Duration::from_micros(200)),
            }
        }
    });
    let mut a = ClientEndpoint::connect(address, key.pinned(), network.clone()).unwrap();
    a.send(Target::Server, Message::Arrival { name: "Alice".into(), identifiers: Vec::new() }).unwrap();
    let mut round_trips = |n: usize| -> Vec<Duration> {
        let mut v = Vec::new();
        for i in 0..n {
            let t = Instant::now();
            a.send(Target::Server, Message::Event { name: "essai".into(), payload: (i as u64).to_le_bytes().to_vec().into() }).unwrap();
            loop {
                match a.receive() {
                    Some((_, Message::Event { .. })) => break,
                    _ => std::thread::sleep(Duration::from_micros(100)),
                }
            }
            v.push(t.elapsed());
            std::thread::sleep(Duration::from_millis(5));
        }
        v
    };
    let before = quantiles(round_trips(200));
    println!("allers-retours de Alice seul : p50 {:.2} ms, p99 {:.2} ms, max {:.2} ms", before.0, before.1, before.2);
    let reserve = d.path().join("reserve");
    let (r, start) = (network.clone(), Instant::now());
    let download = std::thread::spawn(move || {
        let reserve = macca_content::Reserve::open(&reserve, macca_content::Limits::default());
        let (b, _) = ClientEndpoint::connect_with_reserve(address, key.pinned(), r, reserve).unwrap();
        (b.monitor().measures().objects_bytes, start.elapsed())
    });
    let mut during = Vec::new();
    loop {
        during.extend(round_trips(20));
        if download.is_finished() {
            break;
        }
    }
    let (bytes, duration) = download.join().unwrap();
    let q = quantiles(during.clone());
    println!(
        "pendant que Bob télécharge {bytes} octets en {:.2} s ({:.1} Mio/s) : {} allers-retours de Alice, p50 {:.2} ms, p99 {:.2} ms, max {:.2} ms",
        duration.as_secs_f64(),
        rate(bytes, duration) / 1024.0,
        during.len(),
        q.0,
        q.1,
        q.2
    );
    end.store(true, Relaxed);
    echo.join().unwrap();
}

#[cfg(windows)]
fn fine_clock() {
    #[link(name = "winmm")]
    unsafe extern "system" {
        fn timeBeginPeriod(ms: u32) -> u32;
    }
    // SAFETY: sans pointeur ; elle vaut jusqu'à la fin de la mesure.
    unsafe { timeBeginPeriod(1) };
}

#[cfg(not(windows))]
fn fine_clock() {}

/// Le temps que met un joueur lointain, ou en Wi-Fi, à recevoir les fichiers d'un serveur, selon le contrôle de congestion. LIGNES : celles à jouer, par leur rang.
#[test]
#[ignore = "une mesure, sur un PC calme"]
fn what_a_far_player_waits() {
    let ms = Duration::from_millis;
    // Le nom, l'aller-retour, les pertes, le débit de la ligne et sa file en octets, combien de fichiers et leur taille en Kio.
    let lines = [
        ("fibre, proche", ms(20), 0.0, 12_000_000, 600_000, (1, 24 << 10)),
        ("fibre, 1 perdu sur 1000", ms(40), 0.001, 12_000_000, 600_000, (1, 24 << 10)),
        ("Wi-Fi, 1 perdu sur 200", ms(40), 0.005, 12_000_000, 600_000, (1, 24 << 10)),
        ("loin, 1 perdu sur 1000", ms(110), 0.001, 12_000_000, 1_300_000, (1, 24 << 10)),
        ("loin, 1 perdu sur 100", ms(140), 0.01, 12_000_000, 1_600_000, (1, 4 << 10)),
        ("ADSL, sans perte", ms(40), 0.0, 1_200_000, 120_000, (1, 8 << 10)),
        ("fibre, petits fichiers", ms(40), 0.0, 12_000_000, 600_000, (2000, 6)),
        ("loin, petits fichiers", ms(110), 0.0, 12_000_000, 1_300_000, (2000, 6)),
    ];
    // AVEC : « cubic;bbr », les façons à jouer. HORLOGE=fine : celle d'un serveur Linux, tout du long ; sinon celle de Windows, que le relais de l'essai subit aussi.
    if std::env::var("HORLOGE").is_ok_and(|h| h == "fine") {
        fine_clock();
    }
    let wanted = std::env::var("LIGNES").unwrap_or_else(|_| "0 1 2 3 4 5 6 7".to_owned());
    let d = tempfile::tempdir().unwrap();
    for (count, size) in [(1, 4 << 10), (1, 8 << 10), (1, 24 << 10), (2000, 6)] {
        content_files(&d.path().join(format!("data-{count}-{size}")), count, size << 10);
    }
    for n in wanted.split_whitespace().filter_map(|n| n.parse::<usize>().ok()) {
        let (name, trip, losses, rate_of_line, queue, (count, size)) = lines[n];
        // Le 26/12/2026, avec Cubic seul et 256 Kio en vol : 2,8, 1,0, 0,36, 0,91, 0,11 et 0,97 Mio par seconde.
        for (control, congestion) in [("cubic", macca_network::Congestion::Cubic), ("bbr", macca_network::Congestion::Bbr)] {
            if std::env::var("AVEC").is_ok_and(|with| !with.split(';').any(|w| w == control)) {
                continue;
            }
            let network = Settings { files_per_second: 0, files_total_per_second: 0, congestion, ..Settings::default() };
            let s = ContentServer::launch(&d.path().join(format!("data-{count}-{size}")), network.clone());
            wait_until("la préparation", Duration::from_secs(120), || s.content.last().is_some_and(|p| p.report.resources == 2));
            let way = Profile { min_delay: trip / 2, max_delay: trip / 2, losses, ..Profile::PERFECT };
            let relay = Relay::launch_limited(s.address, Profile { losses: 0.0, ..way }, way, 7, rate_of_line, queue).unwrap();
            let a = ContentClient::launch("Alice", relay.address(), s.key, network, &d.path().join(format!("reserve-{n}-{control}")));
            let m = a.monitor.measures();
            assert!(m.objects_bytes > ((count * size) << 10) as u64, "les fichiers ne sont pas venus : {m:?}");
            let (took, mib) = (a.connection.as_secs_f64(), rate(m.objects_bytes, a.connection) / 1024.0);
            println!("{name:26} {control:5} : {count} de {size} Kio en {took:6.1} s, {mib:5.2} Mio/s ; aller-retour {:3.0} ms à la fin", m.rtt.as_secs_f64() * 1000.0);
        }
    }
}

/// Le temps de la première connexion et le débit, avec Cubic puis BBR au départ du serveur.
#[test]
#[ignore]
fn measure_through_bad_network() {
    let d = tempfile::tempdir().unwrap();
    let data = d.path().join("data");
    content_folder(&data, 512 << 10);
    let profile = Profile::half(Duration::from_millis(300), Duration::from_millis(500), 0.05, 0.02);
    for (name, congestion) in [("Cubic", macca_network::Congestion::Cubic), ("BBR", macca_network::Congestion::Bbr)] {
        let network = Settings { congestion, inactivity_delay: Duration::from_secs(10), ..Settings::default() };
        let s = ContentServer::launch(&data, network.clone());
        wait_until("la préparation", Duration::from_secs(60), || s.content.last().is_some_and(|p| p.report.resources == 2));
        let relay = Relay::launch(s.address, profile, profile, 7).unwrap();
        let reserve = d.path().join(format!("reserve-{name}"));
        let a = ContentClient::launch("Alice", relay.address(), s.key, network.clone(), &reserve);
        let m = a.monitor.measures();
        println!(
            "{name} : première connexion {} octets en {:.1} s ({:.1} Kio/s, aller-retour {:.0} ms, {} paquets perdus sur {})",
            m.objects_bytes,
            a.connection.as_secs_f64(),
            rate(m.objects_bytes, a.connection),
            m.rtt.as_secs_f64() * 1000.0,
            m.lost_packets,
            m.sent_packets
        );
        let relay_2 = Relay::launch(s.address, profile, profile, 8).unwrap();
        let b = ContentClient::launch("Bob", relay_2.address(), s.key, network, &reserve);
        println!("{name} : deuxième connexion {} octets, prêt en {:.1} s", b.monitor.measures().objects_bytes, b.connection.as_secs_f64());
    }
}
