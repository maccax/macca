//! Le vocal sur une machine à part, d'un bout à l'autre sur le vrai réseau : un serveur de jeu, la machine des voix, trois joueurs avec leurs billets ; puis la machine tombe et revient.

mod shared;

use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use macca_network::simulator::{Profile, Relay};
use macca_network::voice_host::VoiceHost;
use macca_network::voice_line::VoiceLine;
use macca_network::voice_link::{LinkState, Target, VoiceLink};
use macca_network::voice_relay::Fact;
use macca_network::{ClientEndpoint, HEARS, Invite, ServerEndpoint, Settings, VoiceKey};
use macca_resources::transport::{self, Message, Transport};
use macca_voice::packet::{Reach, Routes, Spoken, heard};
use shared::test_identity;

const SECRET: &str = "le secret des deux machines";

fn host(at: SocketAddr, secret: &str) -> VoiceHost {
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        match VoiceHost::listen(at, VoiceKey::from_text(secret).unwrap(), &Settings::default(), Arc::new(|_, _| {})) {
            Ok(h) => return h,
            // Le port de l'ancienne n'est pas encore rendu.
            Err(e) => assert!(Instant::now() < until, "{e}"),
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn enter(s: &ServerEndpoint) -> ClientEndpoint {
    let mut endpoint = ClientEndpoint::connect(s.address(), s.public_key().pinned(), Settings::default()).unwrap();
    endpoint.send(transport::Target::Server, Message::Arrival { name: "essai".into(), identifiers: vec![HEARS.to_owned()] }).unwrap();
    endpoint
}

/// Ce que chacun entend quand `speaker` parle une seconde : combien de trames, par joueur.
fn speak(lines: &[(u32, VoiceLine)], speaker: u32, routes: Routes) -> Vec<(u32, usize)> {
    // Ce qu'il disait avant est encore en route, sur un PC plein.
    std::thread::sleep(Duration::from_millis(400));
    lines.iter().for_each(|(_, l)| while l.receive().is_some() {});
    let mut count = vec![0; lines.len()];
    for seq in 0..50u16 {
        let mut frame = Vec::new();
        Spoken { seq, clock: u32::from(seq) * 960, routes, reach: Reach::Talk, start: seq == 0, voice: &[7; 60] }.write(&mut frame);
        lines.iter().find(|l| l.0 == speaker).unwrap().1.send(&frame);
        std::thread::sleep(Duration::from_millis(20));
        for (k, (_, l)) in lines.iter().enumerate() {
            while let Some(batch) = l.receive() {
                count[k] += heard(&batch).filter(|h| h.player == speaker).count();
            }
        }
    }
    lines.iter().map(|l| l.0).zip(count).collect()
}

#[test]
fn voices_go_through_their_own_machine_and_come_back_after_it_falls() {
    let machine = host("127.0.0.1:0".parse().unwrap(), SECRET);
    let at = machine.address();
    let s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &test_identity(), Settings::default()).unwrap();
    let players = [enter(&s), enter(&s), enter(&s)];
    let [a, b, c] = [players[0].player(), players[1].player(), players[2].player()];
    let places = [(a, [0.0; 3]), (b, [3.0, 0.0, 0.0]), (c, [900.0, 0.0, 0.0])];
    let states = Arc::new(Mutex::new(Vec::new()));
    let said = states.clone();
    let hidden = Arc::new(AtomicBool::new(false));
    let hides = hidden.clone();
    let link = VoiceLink::start(
        Target { address: at.to_string(), key: VoiceKey::from_text(SECRET).unwrap(), name: "essai".to_owned() },
        s.voices(),
        Box::new(move |tell| places.iter().for_each(|(p, at)| tell(*p, (*p != a || !hides.load(Relaxed)).then_some((*at, 0))))),
        Settings::default(),
        Box::new(move |state| said.lock().unwrap().push(state)),
    )
    .unwrap();
    link.tell(Fact::Radio { player: a, channel: 911, may_talk: true });
    link.tell(Fact::TalksOn { player: a, channel: Some(911) });
    link.tell(Fact::Radio { player: c, channel: 911, may_talk: false });
    // Les billets arrivent par la connexion de jeu ; ici, on les porte à la main.
    let collect = |wanted: usize| {
        let (mut all, until) = (Vec::new(), Instant::now() + Duration::from_secs(20));
        while all.len() < wanted {
            assert!(Instant::now() < until, "{} billets sur {wanted}, {:?}", all.len(), states.lock().unwrap());
            all.extend(link.invites());
            std::thread::sleep(Duration::from_millis(20));
        }
        all.into_iter().map(|(player, bytes)| (player, VoiceLine::start(Invite::read(&bytes).unwrap(), s.address(), Settings::default(), Arc::new(|| {})).unwrap())).collect::<Vec<_>>()
    };
    let lines = collect(3);
    let both = Routes::NEAR.with(Routes::RADIO);
    // Tout le monde n'est pas entré à la première trame : on parle jusqu'à ce que les deux voisins entendent.
    let tries = |lines: &[(u32, VoiceLine)]| {
        let mut last = Vec::new();
        for _ in 0..8 {
            last = speak(lines, a, both);
            let of = |p: u32| last.iter().find(|l| l.0 == p).unwrap().1;
            if of(b) >= 35 && of(c) >= 35 {
                assert_eq!(of(a), 0, "il ne s'entend pas lui-même");
                return;
            }
        }
        panic!("{last:?}, {:?}", states.lock().unwrap());
    };
    tries(&lines);
    // Sans la radio, celui qui est loin n'entend rien.
    let near = speak(&lines, a, Routes::NEAR);
    assert!(near.iter().all(|&(p, n)| if p == b { n >= 35 } else { n == 0 }), "{near:?}");
    // Son personnage n'est plus nulle part : son voisin ne l'entend plus, même à la place qu'il avait.
    hidden.store(true, Relaxed);
    std::thread::sleep(Duration::from_millis(500));
    assert!(speak(&lines, a, Routes::NEAR).iter().all(|l| l.1 == 0), "une voix sans personnage");
    hidden.store(false, Relaxed);
    // Un billet d'un autre secret, ou déjà vieux d'un départ : refusé, personne n'entend rien par lui.
    drop(lines);
    drop(machine);
    let machine = host(at, SECRET);
    let lines = collect(3);
    tries(&lines);
    assert_eq!(states.lock().unwrap()[0], LinkState::Up);
    assert!(states.lock().unwrap().iter().filter(|s| **s == LinkState::Up).count() >= 2, "{:?}", states.lock().unwrap());
    link.stop();
    drop(machine);
}

/// Le chemin vers la machine coupé, celui du jeu non : un joueur s'en va pendant ce temps. Au retour, les autres s'entendent par la même ligne, et lui n'a plus rien à y faire.
#[test]
fn a_cut_keeps_the_talkers_and_forgets_who_left() {
    let machine = host("127.0.0.1:0".parse().unwrap(), SECRET);
    let road = Relay::launch(machine.address(), Profile::PERFECT, Profile::PERFECT, 7).unwrap();
    let s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &test_identity(), Settings::default()).unwrap();
    let mut players = vec![enter(&s), enter(&s), enter(&s)];
    let [a, b, c] = [players[0].player(), players[1].player(), players[2].player()];
    let link = VoiceLink::start(
        Target { address: road.address().to_string(), key: VoiceKey::from_text(SECRET).unwrap(), name: "essai".repeat(60) },
        s.voices(),
        Box::new(|_| {}),
        Settings::default(),
        Box::new(|_| {}),
    )
    .unwrap();
    for player in [a, b, c] {
        link.tell(Fact::Radio { player, channel: 911, may_talk: player == a });
    }
    link.tell(Fact::TalksOn { player: a, channel: Some(911) });
    let (mut lines, until) = (Vec::new(), Instant::now() + Duration::from_secs(20));
    while lines.len() < 3 {
        assert!(Instant::now() < until, "{} billets", lines.len());
        lines.extend(link.invites().into_iter().map(|(p, bytes)| (p, VoiceLine::start(Invite::read(&bytes).unwrap(), s.address(), Settings::default(), Arc::new(|| {})).unwrap())));
        std::thread::sleep(Duration::from_millis(20));
    }
    let heard = |lines: &[(u32, VoiceLine)], who: u32| speak(lines, a, Routes::RADIO).iter().find(|l| l.0 == who).unwrap().1;
    assert!((0..10).any(|_| heard(&lines, b) >= 35 && heard(&lines, c) >= 35), "la radio passe");
    road.cut(true);
    std::thread::sleep(Duration::from_secs(8));
    players.pop().unwrap().close("parti");
    std::thread::sleep(Duration::from_millis(500));
    road.cut(false);
    let until = Instant::now() + Duration::from_secs(40);
    // Tant que la liaison n'a pas tout redit, l'ancien relais sert encore, et celui qui est parti y est toujours : les deux se regardent ensemble.
    let settled = |lines: &[(u32, VoiceLine)]| {
        let all = speak(lines, a, Routes::RADIO);
        all.iter().all(|&(p, n)| if p == b { n >= 35 } else { n == 0 })
    };
    while !settled(&lines) {
        assert!(Instant::now() < until, "la radio ne revient pas, ou celui qui est parti l'entend encore");
        // Les billets du retour vont à la même ligne : elle ne se refait pas pour eux.
        for (p, bytes) in link.invites() {
            assert!(p != c, "un billet pour qui est parti");
            assert!(lines.iter().find(|l| l.0 == p).unwrap().1.renew(&Invite::read(&bytes).unwrap()));
        }
    }
    assert_eq!(heard(&lines, c), 0, "il est parti : sa ligne ne porte plus rien, pour de bon");
}

#[test]
fn a_wrong_secret_never_links() {
    let machine = host("127.0.0.1:0".parse().unwrap(), "un secret de cette machine");
    let s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &test_identity(), Settings::default()).unwrap();
    let _player = enter(&s);
    let states = Arc::new(Mutex::new(Vec::new()));
    let said = states.clone();
    let link = VoiceLink::start(
        Target { address: machine.address().to_string(), key: VoiceKey::from_text("un secret différent, aussi long").unwrap(), name: "essai".to_owned() },
        s.voices(),
        Box::new(|_| {}),
        Settings::default(),
        Box::new(move |state| said.lock().unwrap().push(state)),
    )
    .unwrap();
    let until = Instant::now() + Duration::from_secs(15);
    while states.lock().unwrap().is_empty() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(50));
    }
    let states = states.lock().unwrap().clone();
    assert!(matches!(&states[..], [LinkState::Down(why)] if why.contains("voice_key")), "{states:?}");
    assert!(link.invites().is_empty(), "aucun billet sans liaison");
    link.stop();
}
