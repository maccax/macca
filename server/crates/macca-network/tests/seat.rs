//! Attendre à l'entrée d'un serveur, le jeu fermé, puis passer sa place au jeu : le même numéro, une seule place comptée, aucun départ. Le jeton seul ne vaut rien, une identité n'a
//! qu'une place, et une coupure pendant l'attente se reprend.

mod shared;

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::{Duration, Instant};

use macca_content::{Limits, Reserve, SendSettings, ServerKey, Shipping};
use macca_network::player_identity::PlayerKey;
use macca_network::simulator::{Profile, Relay};
use macca_network::{ClientEndpoint, Closing, Identity, SEAT_GONE, Seat, ServerContent, ServerEndpoint, Settings, probe};
use macca_resources::scriptings::Catalog;
use macca_resources::transport::{ALREADY_HERE, Message, Origin, REPLACED, Target, Transport};

const SEED: [u8; 32] = [42; 32];
const LONG: Duration = Duration::from_secs(20);

/// Un serveur qui donne une petite ressource, et le dossier de ses joueurs.
struct Bench {
    server: ServerEndpoint,
    folder: tempfile::TempDir,
    /// Les départs appris en attendant une arrivée : ils passent toujours avant elle.
    departures: VecDeque<(u32, String)>,
}

impl Bench {
    fn new(settings: Settings) -> Bench {
        let folder = tempfile::tempdir().unwrap();
        let resource = folder.path().join("resources/[essais]/essai");
        std::fs::create_dir_all(&resource).unwrap();
        std::fs::write(folder.path().join("server.cfg"), "ensure essai\n").unwrap();
        std::fs::write(resource.join("manifest.lua"), "name 'essai'\nclient_script 'cl.lua'\n").unwrap();
        std::fs::write(resource.join("cl.lua"), "print('essai')\n").unwrap();
        let shipping = Shipping::new(ServerKey::from_seed(&SEED), &folder.path().join("cache"), SendSettings::default());
        let content = ServerContent::launch(Arc::new(shipping), Arc::new(Catalog::read(folder.path()))).unwrap();
        let identity = Identity::from_bytes(&SEED).unwrap();
        let mut server = ServerEndpoint::listen_with("127.0.0.1:0".parse().unwrap(), &identity, settings, Some(content.clone())).unwrap();
        server.send(Target::All, Message::Resource { name: "essai".into(), start: true }).unwrap();
        content.finished_startup();
        server.door(true, true, 0);
        Bench { server, folder, departures: VecDeque::new() }
    }

    /// Un lanceur frappe ; `Err` : la raison d'un refus.
    fn knock(&mut self, key: &PlayerKey) -> Result<(ClientEndpoint, u32), String> {
        let mut c = ClientEndpoint::wait_without_game(self.server.address(), self.server.public_key().pinned(), Settings::default())?;
        self.present(&mut c, Some(key)).map(|id| (c, id))
    }

    /// Le joueur se présente ; rend son numéro quand le serveur l'a lu.
    fn present(&mut self, c: &mut ClientEndpoint, key: Option<&PlayerKey>) -> Result<u32, String> {
        let identifiers = key.and_then(|k| c.identity_proof(k)).into_iter().collect();
        c.send(Target::Server, Message::Arrival { name: "essai".into(), identifiers }).unwrap();
        let start = Instant::now();
        loop {
            match self.server.receive() {
                Some((Origin::Player(id), Message::Arrival { .. })) if id == c.player() => return Ok(id),
                Some((Origin::Player(id), Message::Departure { reason })) => self.departures.push_back((id, reason)),
                Some(_) => {}
                None => std::thread::sleep(Duration::from_millis(1)),
            }
            if let Some((_, reason)) = c.monitor().closing() {
                return Err(reason);
            }
            assert!(start.elapsed() < LONG, "pas d'arrivée");
        }
    }

    /// Le jeu prend cette place.
    fn play(&self, seat: Seat, key: PlayerKey) -> Result<ClientEndpoint, String> {
        let reserve = Reserve::open(&self.folder.path().join("reserve"), Limits::default());
        ClientEndpoint::take_seat(self.server.address(), self.server.public_key().pinned(), Settings::default(), reserve, Arc::default(), (seat, Arc::new(key))).map(|(c, _)| c)
    }

    /// Les places prises, et ceux qui attendent.
    fn taken(&self) -> (u32, u32) {
        let p = probe(self.server.address(), self.server.public_key().pinned(), Duration::from_secs(5)).unwrap();
        (p.players, p.waiting.unwrap().0)
    }

    /// Le prochain départ que le serveur apprend.
    fn departure(&mut self) -> (u32, String) {
        if let Some(known) = self.departures.pop_front() {
            return known;
        }
        let start = Instant::now();
        loop {
            match self.server.receive() {
                Some((Origin::Player(id), Message::Departure { reason })) => return (id, reason),
                Some(_) => {}
                None => std::thread::sleep(Duration::from_millis(2)),
            }
            assert!(start.elapsed() < LONG, "pas de départ");
        }
    }
}

fn key(n: u8) -> PlayerKey {
    PlayerKey::from_seed(&[n; 32])
}

/// Attend que cette connexion finisse, et dit comment.
fn end(c: &ClientEndpoint) -> (Option<Closing>, String) {
    let start = Instant::now();
    loop {
        if let Some(end) = c.monitor().closing() {
            return end;
        }
        assert!(start.elapsed() < LONG, "la connexion ne finit pas");
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn the_game_takes_the_slot_of_its_launcher() {
    let mut b = Bench::new(Settings { max_players: 1, ..Settings::default() });
    let (mut launcher, id) = b.knock(&key(1)).unwrap();
    assert!(b.server.away(id) && b.taken() == (1, 0));
    // Ce que le serveur dit à celui qui attend lui arrive ; ses fichiers et ses clés, non.
    b.server.send(Target::Player(id), Message::Event { name: "macca:waiting".into(), payload: vec![0x91, 0x01].into() }).unwrap();
    let start = Instant::now();
    while !matches!(launcher.receive(), Some((_, Message::Event { .. }))) {
        assert!(start.elapsed() < LONG);
    }
    assert_eq!(launcher.monitor().content(), 0);

    let mut game = b.play(launcher.seat(), key(1)).unwrap();
    assert_eq!((game.player(), b.taken()), (id, (1, 0)), "le même numéro, une seule place");
    assert!(!b.server.away(id) && game.monitor().content() > 0, "le jeu a ses fichiers");
    assert_eq!(end(&launcher).0, Some(Closing::End), "le lanceur sait que c'est fait");
    assert_eq!(b.present(&mut game, Some(&key(1))), Ok(id));
    b.server.send(Target::Player(id), Message::Welcome { id }).unwrap();
    let start = Instant::now();
    while !matches!(game.receive(), Some((_, Message::Welcome { .. }))) {
        let _ = game.catalog();
        assert!(start.elapsed() < LONG, "pas d'accueil");
        std::thread::sleep(Duration::from_millis(1));
    }
    // Le lanceur se ferme, le jeton d'avant se représente : rien ne bouge, personne n'est parti.
    let old = launcher.seat();
    drop(launcher);
    assert_eq!(b.play(old, key(1)).err().as_deref(), Some(SEAT_GONE));
    std::thread::sleep(Duration::from_millis(300));
    assert!(b.server.receive().is_none() && b.taken() == (1, 0));
    drop(game);
    assert_eq!(b.departure().0, id);
    assert_eq!(b.taken(), (0, 0));
}

/// Un jeton volé ne sert à personne d'autre, et celui qui attend garde sa place.
#[test]
fn a_stolen_slot_is_worth_nothing() {
    let mut b = Bench::new(Settings::default());
    let (launcher, id) = b.knock(&key(1)).unwrap();
    let mut wrong = launcher.seat().to_bytes();
    wrong[10] ^= 1;
    let mut other = launcher.seat().to_bytes();
    other[0] ^= 0x40;
    let forged = |bytes: &[u8; Seat::BYTES]| Seat::from_bytes(bytes);
    for (what, seat, who) in [
        ("une autre identité", launcher.seat(), key(2)),
        ("un jeton faux", forged(&wrong), key(1)),
        ("un autre numéro", forged(&other), key(1)),
    ] {
        assert_eq!(b.play(seat, who).err().as_deref(), Some(SEAT_GONE), "{what}");
    }
    assert!(launcher.monitor().closing().is_none() && b.server.away(id) && b.taken() == (1, 0));
    // La place d'un joueur en jeu ne se prend pas : la sienne ne se passe qu'une fois.
    let mut playing = ClientEndpoint::connect(b.server.address(), b.server.public_key().pinned(), Settings::default()).unwrap();
    b.present(&mut playing, Some(&key(3))).unwrap();
    assert_eq!(b.play(playing.seat(), key(3)).err().as_deref(), Some(SEAT_GONE));
    assert!(playing.monitor().closing().is_none());
    // Et celui qui attend la donne bien au sien.
    assert_eq!(b.play(launcher.seat(), key(1)).unwrap().player(), id);
}

/// Une identité, une place : le dernier lanceur remplace l'autre, une partie dont la connexion est tombée ne garde rien, et celui qui joue n'attend pas en plus.
#[test]
fn one_slot_for_each_identity() {
    let mut b = Bench::new(Settings::default());
    let (first, before) = b.knock(&key(1)).unwrap();
    let (second, after) = b.knock(&key(1)).unwrap();
    assert_eq!(end(&first), (Some(Closing::Kick), REPLACED.to_owned()));
    assert_eq!(b.departure(), (before, REPLACED.to_owned()));
    assert!(second.monitor().closing().is_none() && b.taken() == (1, 0));
    // Un autre joueur ne dérange personne ; quelqu'un sans identité ne peut pas attendre.
    let _other = b.knock(&key(2)).unwrap();
    let mut nobody = ClientEndpoint::wait_without_game(b.server.address(), b.server.public_key().pinned(), Settings::default()).unwrap();
    assert!(b.present(&mut nobody, None).unwrap_err().contains("identity"));
    // Son jeu charge, puis joue : attendre en plus est refusé, et la partie continue.
    let mut game = b.play(second.seat(), key(1)).unwrap();
    assert_eq!(b.knock(&key(1)).err().as_deref(), Some(ALREADY_HERE), "pas encore présenté, il a déjà sa place");
    b.present(&mut game, Some(&key(1))).unwrap();
    assert_eq!(b.knock(&key(1)).err().as_deref(), Some(ALREADY_HERE));
    assert!(game.monitor().closing().is_none() && game.player() == after);
}

/// Le jeu plante : dès que le serveur tient sa connexion pour perdue, la place est à qui revient avec la même identité.
#[test]
fn a_crashed_game_gives_way_to_its_player() {
    let quick = Settings { inactivity_delay: Duration::from_millis(600), heartbeat: Duration::from_millis(150), ..Settings::default() };
    let mut b = Bench::new(quick.clone());
    let relay = Relay::launch(b.server.address(), Profile::PERFECT, Profile::PERFECT, 5).unwrap();
    let mut game = ClientEndpoint::connect(relay.address(), b.server.public_key().pinned(), quick).unwrap();
    let ghost = b.present(&mut game, Some(&key(1))).unwrap();
    assert_eq!(b.knock(&key(1)).err().as_deref(), Some(ALREADY_HERE));
    relay.cut(true);
    let start = Instant::now();
    while !b.server.monitor().measures().iter().any(|m| m.in_resume.is_some()) {
        assert!(start.elapsed() < LONG, "coupure non détectée");
        std::thread::sleep(Duration::from_millis(5));
    }
    let (launcher, id) = b.knock(&key(1)).unwrap();
    assert!(id != ghost && launcher.monitor().closing().is_none());
    // Sans attendre la fin du délai de reprise : `departure` ne patiente pas si longtemps. Le lanceur refusé plus haut part aussi, et son départ se lit parfois d'abord.
    while b.departure().0 != ghost {}
    assert_eq!(b.taken(), (1, 0));
}

/// Une coupure pendant l'attente : la même session reprend, avec un autre jeton, et c'est celui-là qui vaut.
#[test]
fn a_cut_while_waiting_keeps_the_slot() {
    let quick = Settings { inactivity_delay: Duration::from_millis(600), heartbeat: Duration::from_millis(150), ..Settings::default() };
    let mut b = Bench::new(quick.clone());
    let relay = Relay::launch(b.server.address(), Profile::PERFECT, Profile::PERFECT, 7).unwrap();
    let mut launcher = ClientEndpoint::wait_without_game(relay.address(), b.server.public_key().pinned(), quick).unwrap();
    let id = b.present(&mut launcher, Some(&key(1))).unwrap();
    let before = launcher.seat();
    relay.cut(true);
    std::thread::sleep(Duration::from_millis(1500));
    relay.cut(false);
    let start = Instant::now();
    while launcher.monitor().resumes() == 0 {
        assert!(start.elapsed() < LONG, "pas de reprise");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(b.server.receive().is_none() && b.server.away(id), "aucun départ");
    assert!(launcher.seat() != before);
    assert_eq!(b.play(launcher.seat(), key(1)).unwrap().player(), id);
}

/// Il frappe sans jamais dire qui il est : sa place dans la salle d'attente ne se garde pas.
#[test]
fn a_silent_launcher_is_sent_away() {
    let b = Bench::new(Settings { handle_delay: Duration::from_secs(3), ..Settings::default() });
    let launcher = ClientEndpoint::wait_without_game(b.server.address(), b.server.public_key().pinned(), Settings::default()).unwrap();
    assert_eq!(b.taken(), (1, 0));
    assert_eq!(end(&launcher).0, Some(Closing::Kick));
    assert_eq!(b.taken(), (0, 0));
}

/// Un jeu admis qui ne finit jamais de charger rend sa place ; celui qui s'est présenté garde la sienne.
#[test]
fn a_game_that_never_shows_up_gives_its_slot_back() {
    let mut b = Bench::new(Settings { loading_delay: Duration::from_secs(3), ..Settings::default() });
    let connect = |b: &Bench| ClientEndpoint::connect(b.server.address(), b.server.public_key().pinned(), Settings::default()).unwrap();
    let (frozen, mut plays) = (connect(&b), connect(&b));
    b.present(&mut plays, Some(&key(1))).unwrap();
    assert_eq!(b.taken(), (2, 0));
    let (closing, reason) = end(&frozen);
    assert!(closing == Some(Closing::Kick) && reason.contains("too long to load"), "{reason}");
    assert!(b.taken() == (1, 0) && plays.monitor().closing().is_none());
}

/// Ceux qu'une ressource retient attendent, même devant un serveur vide.
#[test]
fn the_probe_tells_waiting_from_playing() {
    let mut b = Bench::new(Settings { max_players: 2, ..Settings::default() });
    let (_first, _) = b.knock(&key(1)).unwrap();
    let (_second, _) = b.knock(&key(2)).unwrap();
    b.server.door(true, true, 2);
    assert_eq!((b.taken(), b.server.monitor().waiting()), ((0, 2), 2));
    b.server.door(true, true, 1);
    assert_eq!(b.taken(), (1, 1));
}

/// Un serveur d'avant refuse une option qu'il ne connaît pas : la sonde dit qui laisse attendre sans jeu.
#[test]
fn the_probe_says_who_can_wait() {
    let mut b = Bench::new(Settings::default());
    let ask = |b: &Bench| probe(b.server.address(), b.server.public_key().pinned(), Duration::from_secs(5)).unwrap().filtered;
    assert!(ask(&b));
    b.server.door(false, true, 0);
    assert!(ask(&b), "la porte d'un serveur plein est close, mais quelqu'un regarde qui arrive");
    b.server.door(false, false, 0);
    assert!(!ask(&b));
}

/// Tant de lanceurs à l'entrée d'un vrai serveur, pour mesurer celui-ci du dehors : `MACCA_WAIT_AT=<adresse> <clé> <combien> <secondes>`. Ce qu'ils ont reçu et envoyé se dit à la fin.
#[test]
#[ignore]
fn measure_many_who_wait() {
    let given = std::env::var("MACCA_WAIT_AT").unwrap();
    let [address, key, many, seconds] = given.split(' ').collect::<Vec<_>>()[..] else { panic!("{given}") };
    let (address, key) = (address.parse().unwrap(), key.parse::<macca_network::PublicKey>().unwrap());
    let waiting: Vec<ClientEndpoint> = (0..many.parse::<u32>().unwrap())
        .map(|n| {
            let mut seed = [7; 32];
            seed[..4].copy_from_slice(&n.to_le_bytes());
            let mut c = ClientEndpoint::wait_without_game(address, key.pinned(), Settings::default()).unwrap();
            let identifiers = vec![c.identity_proof(&PlayerKey::from_seed(&seed)).unwrap()];
            c.send(Target::Server, Message::Arrival { name: format!("Attente {n}"), identifiers }).unwrap();
            c
        })
        .collect();
    println!("ils attendent");
    let sums = || waiting.iter().map(|c| c.monitor().measures()).fold((0, 0), |(a, b), m| (a + m.received_udp, b + m.sent_udp));
    std::thread::sleep(Duration::from_secs(5));
    let (before, start) = (sums(), Instant::now());
    std::thread::sleep(Duration::from_secs(seconds.parse().unwrap()));
    let (after, took) = (sums(), start.elapsed().as_secs_f64());
    let still = waiting.iter().filter(|c| c.monitor().closing().is_none()).count();
    println!("{still} attendent encore ; {:.0} octets/s vers eux, {:.0} d'eux", (after.0 - before.0) as f64 / took, (after.1 - before.1) as f64 / took);
}
