//! Les essais de la liaison, ses deux côtés dans ce processus (la vraie mémoire partagée, les
//! vrais événements) : le côté du jeu tel que le jeu le lance, et un faux `macca-net` tenu par l'essai.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use macca_resources::scriptings::Catalog;
use macca_resources::source::Source;
use macca_resources::stream::StreamFile;
use macca_resources::frame::{self, Limits, Direction};
use macca_resources::transport::{Target, Message, Transport};

use crate::game::{AtEachStep, OnReady, Launch, Link, LinkTransport};
use crate::net::NetLink;
use crate::frames::{self, Step};
use crate::{Kind, Settings};

const DELAY: Duration = Duration::from_secs(10);

fn settings() -> Settings {
    Settings {
        life_delay: Duration::from_millis(600),
        startup_delay: Duration::from_secs(3),
        pulse: Duration::from_millis(20),
        ..Settings::default()
    }
}

/// Le côté du jeu, sans programme à lancer : l'essai tient l'autre côté.
struct Game {
    link: Link,
    ready: Receiver<(Arc<Catalog>, LinkTransport)>,
    steps: Arc<Mutex<Vec<Step>>>,
}

impl Game {
    fn launch(settings: Settings) -> Game {
        Game::launch_with_return(settings, None)
    }

    /// Avec le fichier où le lanceur attend la suite d'une partie coupée (`MACCA_RETOUR`).
    fn launch_with_return(settings: Settings, return_path: Option<PathBuf>) -> Game {
        let (send_ready, ready) = channel();
        let steps = Arc::new(Mutex::new(Vec::new()));
        let for_thread = steps.clone();
        let on_ready: OnReady = Box::new(move |c: Arc<Catalog>, t: LinkTransport| {
            let _ = send_ready.send((c, t));
        });
        let at_each: AtEachStep = Box::new(move |e: &Step| for_thread.lock().unwrap().push(e.clone()));
        let launch = Launch {
            program: None,
            address: "127.0.0.1:30121".into(),
            key: "00".repeat(32),
            game: None,
            seat: None,
            reserve: PathBuf::new(),
            settings,
            return_path,
        };
        let link = Link::launch(launch, on_ready, Some(at_each)).unwrap();
        Game { link, ready, steps }
    }

    fn wait_step(&self, what: &str, f: impl Fn(&Step) -> bool) -> Step {
        let start = Instant::now();
        loop {
            if let Some(e) = self.steps.lock().unwrap().iter().find(|e| f(e)) {
                return e.clone();
            }
            assert!(start.elapsed() < DELAY, "{what} attendu ; vu : {:#?}", self.steps.lock().unwrap());
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}

/// Un faux `macca-net` : son côté de la liaison, et un fil qui bat son signe de vie tant que `alive`.
struct FakeNet {
    l: NetLink,
    alive: Arc<AtomicBool>,
}

impl FakeNet {
    fn open(game: &Game) -> FakeNet {
        let l = NetLink::open(game.link.name(), settings()).unwrap();
        let alive = Arc::new(AtomicBool::new(true));
        let (mut watcher, v) = (l.watcher(), alive.clone());
        std::thread::spawn(move || {
            while v.load(Relaxed) && watcher.beat() {
                std::thread::sleep(watcher.pulse());
            }
        });
        FakeNet { l, alive }
    }

    fn file(&mut self, r: &str, c: &str, content: &[u8]) {
        let mut place = 0;
        loop {
            let end = (place + frames::CHUNK).min(content.len());
            let header = frames::file(r, c, content.len() as u64, place as u64);
            self.l.write(frames::FILE, &[&header, &content[place..end]]).unwrap();
            place = end;
            if place >= content.len() {
                break;
            }
        }
    }

    fn catalog(&mut self, number: u64, list: &[(&str, &str)]) {
        let list: Vec<(String, String)> = list.iter().map(|(r, c)| ((*r).to_owned(), (*c).to_owned())).collect();
        self.l.write(frames::CATALOG, &[&frames::catalog(number, true, &list)]).unwrap();
    }

    fn message(&mut self, m: &Message) {
        let t = frame::to_bytes(m, &Limits::DEFAULT).unwrap();
        self.l.write(frames::MESSAGE, &[&t]).unwrap();
    }

    /// Le message suivant du jeu, en dormant sur l'événement comme `macca-net`.
    fn read_message(&mut self) -> Message {
        let start = Instant::now();
        let mut t = Vec::new();
        loop {
            match self.l.read(&mut t).unwrap() {
                Some(frames::MESSAGE) => return frame::decode(&t, &Limits::DEFAULT, Direction::ToServer).unwrap(),
                Some(other) => panic!("trame {other} inattendue"),
                None => {
                    assert!(start.elapsed() < DELAY, "pas de message du jeu");
                    self.l.wait(Duration::from_millis(50));
                }
            }
        }
    }

    /// La ressource d'essai : un manifeste, un script, un gros fichier (plusieurs morceaux) et un fichier vide.
    fn content(&mut self, version: u32) -> Vec<u8> {
        let manifest = b"fx_version 'cerulean'\nclient_script 'cl.lua'\nfiles { 'donnees/*' }\n";
        self.file("essai", "fxmanifest.lua", manifest);
        self.file("essai", "cl.lua", format!("print('version', {version})").as_bytes());
        let big: Vec<u8> = (0..200_000u32).map(|i| (i.wrapping_mul(7) >> 3) as u8).collect();
        self.file("essai", "donnees/gros.bin", &big);
        self.file("essai", "vide.txt", b"");
        big
    }
}

fn event(name: &str, byte: u8) -> Message {
    Message::Event { name: name.into(), payload: Arc::from(&[0x91, byte][..]) }
}

fn read(source: &Source, r: &str, c: &str) -> Option<Vec<u8>> {
    let Source::Memory(f) = source else { panic!("pas une source en mémoire") };
    f.read(r, c).unwrap().map(|c| c.to_vec())
}

#[derive(Debug)]
enum Seen {
    Catalog(Arc<Catalog>),
    Message(Message),
}

/// Ce que la couche verrait, tick après tick, jusqu'à en avoir `n`.
fn see(t: &mut LinkTransport, n: usize) -> Vec<Seen> {
    let mut seen = Vec::new();
    let start = Instant::now();
    while seen.len() < n {
        assert!(start.elapsed() < DELAY, "vu : {seen:#?}");
        // Comme `receive_messages` du moteur : le catalogue, puis le message.
        let (c, m) = (t.catalog(), t.receive());
        seen.extend(c.map(Seen::Catalog));
        match m {
            Some((_, m)) => seen.push(Seen::Message(m)),
            None => std::thread::sleep(Duration::from_millis(1)),
        }
    }
    seen
}

#[test]
fn game_receives_files_catalog_and_messages_in_order() {
    let game = Game::launch(settings());
    let mut net = FakeNet::open(&game);
    net.l.tell(&Step::Connection { address: "127.0.0.1:30121".into() }).unwrap();
    let big = net.content(1);
    let list = [("essai", "fxmanifest.lua"), ("essai", "cl.lua"), ("essai", "donnees/gros.bin"), ("essai", "vide.txt")];
    let chest = StreamFile { path: "stream/coffre.zdr".into(), head: *b"RSC8 et la suite", size: 4272, object: r"C:\réserve\ab\abcd".into(), key: [3; 32] };
    net.catalog(1, &list);
    net.l.tell(&Step::Ready { resources: 1, files: 4, bytes: 200_100 }).unwrap();
    let (catalog, mut t) = game.ready.recv_timeout(DELAY).unwrap();
    assert_eq!(t.world_tick(), None);
    net.l.confirm_world_tick(u32::MAX);
    assert_eq!(t.world_tick(), Some(u32::MAX));
    net.l.confirm_world_tick(0);
    net.l.confirm_world_tick(0);
    net.l.confirm_world_tick(u32::MAX - 1);
    assert_eq!(t.world_tick(), Some(0));
    assert!(catalog.manifests.contains_key("essai"), "{:?}", catalog.errors);
    assert_eq!(read(&catalog.source, "essai", "CL.lua").unwrap(), b"print('version', 1)");
    assert_eq!(read(&catalog.source, "essai", "donnees/gros.bin").unwrap(), big);
    assert_eq!(read(&catalog.source, "essai", "vide.txt").unwrap(), b"");
    assert_eq!(read(&catalog.source, "essai", "absent.lua"), None);
    assert_eq!(catalog.source.stream("essai"), [], "rien avant l'accueil du serveur");
    for _ in 0..2 {
        net.l.write(frames::STREAM, &[&frames::stream("essai", &chest)]).unwrap();
    }
    net.message(&event("accueil", 0));
    assert_eq!(see(&mut t, 1).len(), 1);
    assert_eq!((catalog.source.stream("essai"), catalog.source.stream("autre")), (vec![chest], vec![]), "redit, il ne compte qu'une fois");
    game.wait_step("prêt", |e| matches!(e, Step::Ready { .. }));

    // Du jeu au serveur : écrit sans attendre, et macca-net réveillé à la fin de l'image s'il dort.
    t.send(Target::Server, event("ping", 1)).unwrap();
    game.link.image_end();
    assert_eq!(net.read_message(), event("ping", 1));
    // Ce que la couche ne peut pas envoyer est refusé ici.
    assert!(t.send(Target::All, event("x", 0)).is_err());
    assert!(t.send(Target::Server, Message::Welcome { id: 1 }).is_err());

    // Du serveur au jeu, puis un `restart` : l'arrêt, les nouveaux fichiers et leur catalogue, le démarrage.
    net.message(&event("pong", 2));
    net.message(&Message::Resource { name: "essai".into(), start: false });
    net.file("essai", "cl.lua", b"print('version', 2)");
    net.catalog(2, &[("essai", "fxmanifest.lua"), ("essai", "cl.lua"), ("essai", "donnees/gros.bin")]);
    net.message(&Message::Resource { name: "essai".into(), start: true });
    let seen = see(&mut t, 4);
    assert!(matches!(&seen[0], Seen::Message(m) if *m == event("pong", 2)), "{seen:#?}");
    assert!(matches!(&seen[1], Seen::Message(Message::Resource { start: false, .. })), "{seen:#?}");
    let Seen::Catalog(new) = &seen[2] else { panic!("le catalogue avant le démarrage : {seen:#?}") };
    assert!(matches!(&seen[3], Seen::Message(Message::Resource { start: true, .. })), "{seen:#?}");
    assert_eq!(read(&new.source, "essai", "cl.lua").unwrap(), b"print('version', 2)");
    // Le fichier qui n'est plus cité est lâché ; l'ancien catalogue garde les siens.
    assert_eq!(read(&new.source, "essai", "vide.txt"), None);
    assert_eq!(new.source.stream("essai"), [], "chaque catalogue attend les siens");
    assert_eq!(read(&catalog.source, "essai", "cl.lua").unwrap(), b"print('version', 1)");

    // Macca-net s'en va (le serveur a renvoyé le joueur) : l'expulsion passe, puis la coupure est dite.
    net.message(&Message::Kick { reason: "kicked by the test".into() });
    net.l.tell(&Step::Cut { kind: Kind::Kicked, reason: "kicked by the test".into() }).unwrap();
    net.l.finish("kicked by the test");
    let seen = see(&mut t, 1);
    assert!(matches!(&seen[0], Seen::Message(Message::Kick { reason }) if reason == "kicked by the test"), "{seen:#?}");
    game.wait_step("la coupure", |e| matches!(e, Step::Cut { kind: Kind::Kicked, .. }));
    assert!(t.send(Target::Server, event("x", 0)).is_err());
    // Une seule expulsion.
    std::thread::sleep(Duration::from_millis(100));
    assert!(t.receive().is_none());
}

/// La table des poses dans la vraie mémoire partagée, les deux sens et la trame RELEASE.
#[test]
fn pose_table_between_game_and_macca_net() {
    use macca_sync::{Gait, Header, NetId, Pose, PedPose};

    use crate::table::{LOCAL_PED, LOCAL_VEHICLE, TableError, PoseTable};

    let pose = |netid: NetId, sequence: u32| {
        Pose::Ped(PedPose {
            header: Header { netid, epoch: 1, sequence, tick: sequence, offset_us: 0 },
            flags: 0,
            gait: Gait::Walk,
            heading: 0,
            position: [sequence as f32, 0.0, 0.0],
            velocity: [0; 3],
        })
    };
    let game = Game::launch(settings());
    let mut net = FakeNet::open(&game);
    let poses = game.link.poses();
    let table = net.l.table();
    // Le jeu écrit, macca-net lit.
    let me = NetId { index: 1, generation: 1 };
    for s in 1..=3 {
        poses.write_local(LOCAL_PED, &pose(me, s)).unwrap();
    }
    let got = table.read(PoseTable::local(LOCAL_PED).unwrap()).unwrap();
    assert_eq!((got.netid, got.latest()), (me, Some(&pose(me, 3))));
    assert!(!table.read(PoseTable::local(LOCAL_VEHICLE).unwrap()).unwrap().occupied);
    assert_eq!(poses.write_local(crate::table::LOCAL_SLOTS, &pose(me, 1)), Err(TableError::OutOfRange), "pas une case locale");
    // Une case de la population partagée : écrite comme les autres.
    let npc = NetId { index: 7, generation: 1 };
    poses.write_local(crate::table::POPULATION_FIRST, &pose(npc, 1)).unwrap();
    assert_eq!(table.read(PoseTable::local(crate::table::POPULATION_FIRST).unwrap()).unwrap().netid, npc);
    // Macca-net écrit une case distante, le jeu la lit.
    let other = NetId { index: 40, generation: 2 };
    let index = PoseTable::remote(17).unwrap();
    table.occupy(index, other).unwrap();
    table.put(index, &pose(other, 9)).unwrap();
    let got = poses.read_remote(17).unwrap();
    assert_eq!((got.netid, got.latest()), (other, Some(&pose(other, 9))));
    // La trame RELEASE part à la fin de l'image.
    poses.release_slot(17, other).unwrap();
    assert_eq!(poses.release_slot(600, other), Err(TableError::OutOfRange));
    game.link.image_end();
    let start = Instant::now();
    let mut t = Vec::new();
    loop {
        match net.l.read(&mut t).unwrap() {
            Some(frames::RELEASE) => break,
            Some(other) => panic!("trame {other} inattendue"),
            None => {
                assert!(start.elapsed() < DELAY, "la case rendue n'arrive pas");
                net.l.wait(Duration::from_millis(20));
            }
        }
    }
    assert_eq!(frames::read_release(&t), Ok((17, other)));
    // Le modèle de mon personnage part au serveur dans une trame MESSAGE de la couche.
    poses.send_ped_model(0xc39f_87f8).unwrap();
    assert_eq!(net.l.read(&mut t).unwrap(), Some(frames::MESSAGE));
    let m = frame::decode(&t, &settings().limits, Direction::ToServer).unwrap();
    let expected = macca_sync::EntityMessage::PedModel { model: 0xc39f_87f8 }.to_bytes();
    assert!(matches!(m, Message::Entity { payload } if *payload == *expected));
    // Deux fils sur la même case locale : l'un est refusé sans attendre, et chaque pose lue est entière.
    let end = Arc::new(AtomicBool::new(false));
    let (refused, written) = (Arc::new(std::sync::atomic::AtomicU64::new(0)), Arc::new(std::sync::atomic::AtomicU64::new(0)));
    let threads: Vec<_> = (0..2)
        .map(|_| {
            let (poses, end, refused, written) = (poses.clone(), end.clone(), refused.clone(), written.clone());
            std::thread::spawn(move || {
                let mut s = 10u32;
                while !end.load(Relaxed) {
                    match poses.write_local(LOCAL_PED, &pose(me, s)) {
                        Ok(()) => written.fetch_add(1, Relaxed),
                        Err(TableError::Occupied) => refused.fetch_add(1, Relaxed),
                        Err(e) => panic!("{e}"),
                    };
                    s += 1;
                }
            })
        })
        .collect();
    // Jusqu'à mille poses écrites et deux cents vues changer, 300 ms au moins : sur un PC plein, les deux fils n'avaient pas commencé au bout de ce temps, et rien n'était vérifié (1/1/2027). Une minute au plus : une
    // case qui ne se rendrait plus n'y arriverait jamais.
    let (start, mut last, mut changes) = (Instant::now(), 0, 0);
    while start.elapsed() < Duration::from_millis(300) || written.load(Relaxed) <= 1000 || changes < 200 {
        assert!(start.elapsed() < Duration::from_secs(60), "{} écrites, {} refusées, {changes} vues changer", written.load(Relaxed), refused.load(Relaxed));
        if let Ok(slot) = table.read(PoseTable::local(LOCAL_PED).unwrap()) {
            // Toutes, pas seulement la dernière : une écriture en cours abîme la plus ancienne.
            let whole = slot.poses.iter().flatten().filter(|p| **p == pose(me, p.header().sequence)).count();
            assert_eq!(whole, slot.poses.len().min(slot.count as usize), "une pose déchirée : {slot:?}");
            let sequence = slot.latest().unwrap().header().sequence;
            changes += u32::from(sequence != last);
            last = sequence;
        }
    }
    end.store(true, Relaxed);
    for f in threads {
        f.join().unwrap();
    }
    println!("deux fils : {} poses écrites, {} refusées (la case déjà en écriture)", written.load(Relaxed), refused.load(Relaxed));
    drop(net);
}

#[test]
fn macca_net_mute_is_seen_and_layer_learns() {
    let game = Game::launch(settings());
    let mut net = FakeNet::open(&game);
    net.content(1);
    net.catalog(1, &[("essai", "fxmanifest.lua"), ("essai", "cl.lua"), ("essai", "donnees/gros.bin")]);
    let (_, mut t) = game.ready.recv_timeout(DELAY).unwrap();
    // Il ne bat plus.
    net.alive.store(false, Relaxed);
    let start = Instant::now();
    let e = game.wait_step("la coupure", |e| matches!(e, Step::Cut { .. }));
    assert!(matches!(e, Step::Cut { kind: Kind::Link, .. }), "{e:?}");
    // Vu après le délai du signe de vie (600 ms), pas des secondes plus tard.
    assert!(start.elapsed() < Duration::from_secs(3), "{:?}", start.elapsed());
    let seen = see(&mut t, 1);
    assert!(matches!(&seen[0], Seen::Message(Message::Kick { reason }) if reason.contains("macca-net")), "{seen:#?}");
    assert!(t.send(Target::Server, event("x", 0)).is_err());
}

/// Un macca-net parti sans l'au revoir du jeu, lui, laisse au lanceur la demande de reconnexion.
#[test]
fn player_quits_leaves_nothing_at_launcher() {
    let d = std::env::temp_dir().join(format!("macca-link-quitter-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let session = |name: &str, at_goodbye: bool| {
        let path = d.join(name).join("retour-du-jeu.json");
        let game = Game::launch_with_return(settings(), Some(path.clone()));
        let mut net = FakeNet::open(&game);
        net.content(1);
        net.catalog(1, &[("essai", "fxmanifest.lua"), ("essai", "cl.lua"), ("essai", "donnees/gros.bin")]);
        let (_, t) = game.ready.recv_timeout(DELAY).unwrap();
        if at_goodbye {
            drop(t);
        }
        // Macca-net s'en va (il ne bat plus) ; le délai de son signe de vie est de 600 ms.
        net.alive.store(false, Relaxed);
        let cut = || game.steps.lock().unwrap().iter().any(|e| matches!(e, Step::Cut { .. }));
        std::thread::sleep(Duration::from_millis(1500));
        // Sur un PC chargé, la coupure vient plus tard ; un joueur qui quitte, lui, n'en a jamais.
        let start = Instant::now();
        while !at_goodbye && !cut() && start.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(50));
        }
        (path, cut())
    };
    let (path, cut) = session("quit", true);
    assert!(!cut, "le joueur quitte : pas de coupure");
    assert!(!path.exists(), "le joueur quitte : rien de laissé au lanceur");
    let (path, cut) = session("cut", false);
    assert!(cut, "macca-net parti sans au revoir : une coupure");
    let text = std::fs::read_to_string(&path).expect("la demande de reconnexion laissée au lanceur");
    assert!(text.contains("\"next\": \"reconnect\""), "{text}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn unknown_frame_macca_net_cut_link() {
    let game = Game::launch(settings());
    let mut net = FakeNet::open(&game);
    net.l.write(99, &[b"n'importe quoi"]).unwrap();
    let e = game.wait_step("le refus", |e| matches!(e, Step::Refusal { .. }));
    assert!(matches!(e, Step::Refusal { kind: Kind::Link, ref reason } if reason.contains("99")), "{e:?}");
    // Un morceau qui ne suit pas le précédent, de même.
    let game = Game::launch(settings());
    let mut net = FakeNet::open(&game);
    let mut header = frames::file("essai", "cl.lua", 10, 4);
    header.extend_from_slice(b"abc");
    net.l.write(frames::FILE, &[&header]).unwrap();
    game.wait_step("le refus", |e| matches!(e, Step::Refusal { kind: Kind::Link, .. }));
    // Un catalogue qui cite un fichier jamais reçu, de même.
    let game = Game::launch(settings());
    let mut net = FakeNet::open(&game);
    net.catalog(1, &[("essai", "fxmanifest.lua")]);
    game.wait_step("le refus", |e| matches!(e, Step::Refusal { kind: Kind::Link, .. }));
    assert!(game.ready.try_recv().is_err());
}

#[test]
fn game_in_goes_is_seen_per_macca_net() {
    let game = Game::launch(settings());
    let mut net = FakeNet::open(&game);
    let mut watcher = net.l.watcher();
    assert!(watcher.beat());
    assert!(net.l.alive_game());
    drop(game);
    // La trame `END`, et le drapeau de l'en-tête.
    let mut t = Vec::new();
    let start = Instant::now();
    loop {
        match net.l.read(&mut t).unwrap() {
            Some(frames::END) => break,
            Some(other) => panic!("trame {other}"),
            None => assert!(start.elapsed() < DELAY),
        }
    }
    assert_eq!(frames::read_end(&t).unwrap(), "Exiting");
    assert!(!watcher.beat());
    assert!(!net.l.alive_game());
}

/// Le coût côté jeu d'un tour de liaison, à vide puis avec du trafic :
/// `cargo test --release -p macca-link measure -- --ignored --nocapture`.
#[test]
#[ignore]
fn link_round_measure() {
    let game = Game::launch(Settings { life_delay: Duration::from_secs(30), ..Settings::default() });
    let mut net = FakeNet::open(&game);
    net.content(1);
    net.catalog(1, &[("essai", "fxmanifest.lua"), ("essai", "cl.lua"), ("essai", "donnees/gros.bin")]);
    let (_, mut t) = game.ready.recv_timeout(DELAY).unwrap();
    // Le faux macca-net renvoie chaque message reçu, en dormant sur son événement comme le vrai.
    let stop = Arc::new(AtomicBool::new(false));
    let a = stop.clone();
    let mut l = net.l;
    let echo = std::thread::spawn(move || {
        let mut buffer = Vec::new();
        while !a.load(Relaxed) {
            match l.read(&mut buffer).unwrap() {
                Some(frames::MESSAGE) => l.write(frames::MESSAGE, &[&buffer]).unwrap(),
                Some(_) => {}
                None => l.wait(Duration::from_millis(20)),
            }
        }
    });

    let round = |t: &mut LinkTransport, sends: usize| -> usize {
        let mut received_watch = 0;
        let _ = t.catalog();
        while let Some((_, m)) = t.receive() {
            received_watch += 1;
            std::hint::black_box(m);
        }
        for i in 0..sends {
            let _ = t.send(Target::Server, event("essai:position", i as u8));
        }
        game.link.image_end();
        received_watch
    };
    // À vide.
    for _ in 0..10_000 {
        round(&mut t, 0);
    }
    const N: u32 = 1_000_000;
    let start = Instant::now();
    for _ in 0..N {
        round(&mut t, 0);
    }
    let idle = start.elapsed() / N;
    let mut durations = Vec::with_capacity(100_000);
    for _ in 0..100_000 {
        let d = Instant::now();
        round(&mut t, 0);
        durations.push(d.elapsed());
    }
    durations.sort();
    println!(
        "tour à vide : moyenne {:?} (sur {N}) ; un par un : médiane {:?}, 99e centile {:?}, max {:?}",
        idle,
        durations[durations.len() / 2],
        durations[durations.len() * 99 / 100],
        durations[durations.len() - 1]
    );
    // Quatre événements par tour, renvoyés par le faux macca-net : à 60 images par seconde, puis au plus vite.
    for (name, step, rounds) in [("60 images/s", Duration::from_micros(16_667), 600), ("sans pause", Duration::ZERO, 200_000)] {
        let wakes_before = game.link.wakes();
        let mut durations = Vec::with_capacity(rounds);
        let (mut received_watch, mut next) = (0usize, Instant::now());
        for _ in 0..rounds {
            let d = Instant::now();
            received_watch += round(&mut t, 4);
            durations.push(d.elapsed());
            next += step;
            while Instant::now() < next {
                std::hint::spin_loop();
            }
        }
        durations.sort();
        let sum: Duration = durations.iter().sum();
        println!(
            "tour avec trafic ({name}, {rounds} tours, 4 envoyés par tour, {received_watch} reçus, {} réveils de macca-net) : \
             moyenne {:?}, médiane {:?}, 99e centile {:?}, max {:?}",
            game.link.wakes() - wakes_before,
            sum / rounds as u32,
            durations[durations.len() / 2],
            durations[durations.len() * 99 / 100],
            durations[durations.len() - 1]
        );
    }
    stop.store(true, Relaxed);
    let _ = echo.join();
}
