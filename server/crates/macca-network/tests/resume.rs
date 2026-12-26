//! La reprise après une coupure, sans la couche des scripts : la même session, aucun départ, et chaque message fiable
//! arrive une fois, dans l'ordre. Au-delà du délai de la session : un départ ; l'arrêt du serveur et l'expulsion ne
//! sont pas des coupures. La sonde.

mod shared;

use std::time::{Duration, Instant};

use shared::test_identity;
use macca_network::simulator::{Profile, Relay};
use macca_network::player_identity::PlayerKey;
use macca_network::{ClientEndpoint, ServerEndpoint, Closing, ProbeRefusal, Settings, probe};
use macca_resources::transport::{Target, Message, Origin, Transport};

fn listen(settings: Settings) -> ServerEndpoint {
    ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &test_identity(), settings).unwrap()
}

/// Les réglages d'un essai de coupure : une connexion tenue pour morte après `inactivity`, un signe de vie quatre fois
/// plus souvent, et la session gardée `resume`.
fn settings(inactivity: Duration, resume: Duration) -> Settings {
    Settings { inactivity_delay: inactivity, heartbeat: inactivity / 4, resume_delay: resume, ..Settings::default() }
}

/// Un événement numéroté.
fn event(number: u64) -> Message {
    Message::Event { name: "essai".into(), payload: number.to_le_bytes().to_vec().into() }
}

fn number(m: &Message) -> Option<u64> {
    let Message::Event { payload, .. } = m else { return None };
    Some(u64::from_le_bytes(payload.get(..8)?.try_into().ok()?))
}

/// L'arrivée du client, puis son accueil. Rend son numéro.
fn admit(s: &mut ServerEndpoint, c: &mut ClientEndpoint) -> u32 {
    c.send(Target::Server, Message::Arrival { name: "essai".into(), identifiers: Vec::new() }).unwrap();
    let start = Instant::now();
    let id = loop {
        match s.receive() {
            Some((Origin::Player(j), Message::Arrival { .. })) => {
                s.send(Target::Player(j), Message::Welcome { id: j }).unwrap();
                break j;
            }
            Some(_) => {}
            None => std::thread::sleep(Duration::from_millis(1)),
        }
        assert!(start.elapsed() < Duration::from_secs(10), "pas d'arrivée");
    };
    loop {
        if let Some((_, Message::Welcome { .. })) = c.receive() {
            return id;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "pas d'accueil");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Les numéros reçus d'un côté, jusqu'à `total`, chacun une fois et dans l'ordre ; rien d'autre ne doit arriver.
fn receive_all(mut take: impl FnMut() -> Option<Message>, total: u64, delay: Duration, what: &str) {
    let start = Instant::now();
    let mut expected = 0;
    while expected < total {
        match take() {
            Some(m) => {
                let n = number(&m).unwrap_or_else(|| panic!("{what} : un message inattendu : {m:?}"));
                assert_eq!(n, expected, "{what} : un message manque, ou arrive deux fois ou dans le désordre");
                expected += 1;
            }
            None => std::thread::sleep(Duration::from_millis(2)),
        }
        assert!(start.elapsed() < delay, "{what} : {expected} sur {total} reçus en {delay:?}");
    }
}

/// Une coupure de `duration`, avec `total` messages envoyés dans chaque sens pendant qu'elle dure : la reprise, la même
/// session, aucun départ, tout arrive une fois et dans l'ordre. Rend le temps entre la fin de la coupure et la reprise.
fn cut_and_resume(r: Settings, duration: Duration, total: u64) -> Duration {
    cut_and_resume_on(r, Profile::PERFECT, duration, total)
}

/// La même, à travers ce réseau (le même profil dans les deux sens).
fn cut_and_resume_on(r: Settings, profile: Profile, duration: Duration, total: u64) -> Duration {
    let mut s = listen(r.clone());
    let server_monitor = s.monitor();
    let relay = Relay::launch(s.address(), profile, profile, 11).unwrap();
    let mut c = ClientEndpoint::connect(relay.address(), s.public_key().pinned(), r.clone()).unwrap();
    let monitor = c.monitor();
    let id = admit(&mut s, &mut c);
    // Une première moitié passe avant la coupure.
    for n in 0..total / 2 {
        s.send(Target::Player(id), event(n)).unwrap();
        c.send(Target::Server, event(n)).unwrap();
    }
    std::thread::sleep(Duration::from_millis(100));
    relay.cut(true);
    let cut = Instant::now();
    // L'autre moitié part pendant la coupure : elle part dans une connexion qui meurt, ou attend dans les files.
    for n in total / 2..total {
        s.send(Target::Player(id), event(n)).unwrap();
        c.send(Target::Server, event(n)).unwrap();
        std::thread::sleep(Duration::from_millis(2));
    }
    // Ce que le serveur reçoit du joueur, de bout en bout : rien d'autre que ses numéros (surtout pas son départ).
    let mut from_player = Vec::new();
    let mut view_in_resume = false;
    while cut.elapsed() < duration {
        view_in_resume |= monitor.in_resume().is_some();
        if let Some((origin, m)) = s.receive() {
            assert!(!matches!(m, Message::Departure { .. }), "un départ pendant la coupure : {m:?}");
            assert_eq!(origin, Origin::Player(id));
            from_player.push(number(&m).unwrap());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    relay.cut(false);
    let end = Instant::now();
    // Les deux sens : tout, une fois, dans l'ordre.
    let start = Instant::now();
    while from_player.len() < total as usize {
        assert!(s.monitor().players().contains(&id), "la session est toujours là");
        match s.receive() {
            Some((Origin::Player(j), m)) => {
                assert_eq!(j, id, "la même session");
                assert!(!matches!(m, Message::Departure { .. }), "aucun départ : {m:?}");
                from_player.push(number(&m).unwrap());
            }
            Some(other) => panic!("{other:?}"),
            None => std::thread::sleep(Duration::from_millis(2)),
        }
        assert!(start.elapsed() < Duration::from_secs(60), "du joueur : {} sur {total}", from_player.len());
    }
    assert_eq!(from_player, (0..total).collect::<Vec<_>>(), "du joueur : chacun une fois, dans l'ordre");
    receive_all(|| c.receive().map(|(_, m)| m), total, Duration::from_secs(60), "du serveur");
    let resumed = monitor.in_resume().is_none() && monitor.closing().is_none();
    assert!(resumed, "la session est reprise : {:?}", monitor.closing());
    let after = end.elapsed();
    assert_eq!(c.player(), id, "le même numéro");
    std::thread::sleep(Duration::from_millis(300));
    assert!(s.receive().is_none(), "aucun départ après la reprise");
    let measures = server_monitor.measures();
    assert_eq!(measures.len(), 1);
    println!(
        "coupure de {:.1} s : {} reprise(s) chez le joueur, {} chez le serveur ; en reprise vue : {view_in_resume} ; \
         {total} messages dans chaque sens ; reçus {:.2} s après la fin de la coupure ; paquets jetés par le relais : {}",
        duration.as_secs_f64(),
        monitor.resumes(),
        measures[0].resumes,
        after.as_secs_f64(),
        relay.counters().cuts
    );
    after
}

/// Une mission de groupe continue chez un témoin direct pendant que le second
/// joueur perd sa connexion. Vérifier aussi les octets et la frontière de reprise.
#[test]
fn a_group_mission_survives_a_single_passenger_reconnecting() {
    let config = settings(Duration::from_secs(1), Duration::from_secs(20));
    let mut server = listen(config.clone());
    let relay = Relay::launch(server.address(), Profile::PERFECT, Profile::PERFECT, 691).unwrap();
    let mut direct = ClientEndpoint::connect(server.address(), server.public_key().pinned(), config.clone()).unwrap();
    let mut passenger = ClientEndpoint::connect(relay.address(), server.public_key().pinned(), config).unwrap();
    let a = admit(&mut server, &mut direct);
    let b = admit(&mut server, &mut passenger);
    let group = Target::Group(vec![a, b].into());
    let step = |n: u8| Message::Event { name: "mission".into(), payload: vec![n; 960].into() };
    let monitor = passenger.monitor();
    let expect = |client: &mut ClientEndpoint, n: u8| {
        let start = Instant::now();
        loop {
            if let Some((origin, message)) = client.receive() {
                assert_eq!(origin, Origin::Server);
                assert!(matches!(message, Message::Event { name, payload }
                    if name.as_ref() == "mission" && payload.as_ref() == [n; 960]), "étape attendue {n}");
                break;
            }
            assert!(start.elapsed() < Duration::from_secs(10), "étape absente {n}");
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    server.send(group.clone(), step(0)).unwrap();
    expect(&mut direct, 0);
    expect(&mut passenger, 0);
    relay.cut(true);
    for n in 1..=8 {
        server.send(group.clone(), step(n)).unwrap();
        expect(&mut direct, n);
    }
    let start = Instant::now();
    while monitor.in_resume().is_none() || !server.monitor().measures().iter().any(|m| m.player == b && m.in_resume.is_some()) {
        assert!(start.elapsed() < Duration::from_secs(8), "session encore active");
        std::thread::sleep(Duration::from_millis(5));
    }
    server.send(group.clone(), step(9)).unwrap();
    expect(&mut direct, 9);
    relay.cut(false);
    for n in 1..=9 { expect(&mut passenger, n); }
    assert!(monitor.resumes() > 0);
    assert_eq!(monitor.player(), b);
    server.send(group, step(10)).unwrap();
    expect(&mut passenger, 10);
    expect(&mut direct, 10);
}

/// Plus longue que le délai d'inactivité (1 s) : la connexion meurt, la session se reprend par une nouvelle.
#[test]
fn outage_2_resumes_session_losing_nothing() {
    let r = settings(Duration::from_secs(1), Duration::from_secs(30));
    cut_and_resume(r, Duration::from_secs(2), 200);
}

/// La même, de 10 s, avec le délai d'inactivité de 3 s.
#[test]
fn outage_10_resumes_session_losing_nothing() {
    let r = settings(Duration::from_secs(3), Duration::from_secs(30));
    let after = cut_and_resume(r, Duration::from_secs(10), 400);
    // Un sixième de seconde sur un PC libre ; de la marge pour un PC plein, bien en dessous des trente secondes où la session se perdrait.
    assert!(after < Duration::from_secs(15), "reprise {after:?} après la fin de la coupure");
}

/// Les réglages par défaut (6 s sans nouvelles, un signe de vie par seconde, 30 s de session) : une coupure de 2 s est
/// passée par QUIC lui-même, une de 10 s par la reprise.
#[test]
fn settings_default_resume_outage_2_and_10() {
    cut_and_resume(Settings::default(), Duration::from_secs(2), 100);
    cut_and_resume(Settings::default(), Duration::from_secs(10), 100);
}

/// Une coupure de 10 s à travers le mauvais réseau des essais : la reprise passe, sans rien perdre ni doubler.
#[test]
fn outage_through_bad_network_resumes_session() {
    let bad = Profile::half(Duration::from_millis(300), Duration::from_millis(500), 0.05, 0.02);
    let r = settings(Duration::from_secs(3), Duration::from_secs(30));
    cut_and_resume_on(r, bad, Duration::from_secs(10), 100);
}

/// La couche apprend la reprise avant ce que le joueur a envoyé pendant la coupure, avec le temps passé sans nouvelles
/// de lui, celui de la connexion tenue pour morte compris.
#[test]
fn resume_is_announced_before_messages_outage() {
    let r = settings(Duration::from_secs(1), Duration::from_secs(30));
    let mut s = listen(r.clone());
    assert_eq!(s.resume(), None, "rien encore ; désormais, les reprises sont annoncées");
    let relay = Relay::launch(s.address(), Profile::PERFECT, Profile::PERFECT, 14).unwrap();
    let mut c = ClientEndpoint::connect(relay.address(), s.public_key().pinned(), r.clone()).unwrap();
    let monitor = c.monitor();
    let id = admit(&mut s, &mut c);
    relay.cut(true);
    let cut = Instant::now();
    for n in 0..20 {
        c.send(Target::Server, event(n)).unwrap();
    }
    std::thread::sleep(Duration::from_secs(3));
    relay.cut(false);
    // L'annonce part avant la réponse de la reprise : quand le joueur a repris, elle attend déjà.
    while monitor.resumes() == 0 {
        assert!(cut.elapsed() < Duration::from_secs(20), "pas de reprise : {:?}", monitor.closing());
        std::thread::sleep(Duration::from_millis(10));
    }
    std::thread::sleep(Duration::from_millis(300));
    assert!(s.receive().is_none(), "aucun message avant l'annonce de la reprise");
    let (player, without_new) = s.resume().expect("la reprise annoncée");
    assert_eq!(player, id);
    assert!(
        without_new >= Duration::from_secs(1) && without_new <= cut.elapsed() + Duration::from_secs(1),
        "{without_new:?}"
    );
    assert_eq!(s.resume(), None);
    receive_all(|| s.receive().map(|(_, m)| m), 20, Duration::from_secs(10), "du joueur");
    println!("reprise annoncée à la couche : {:.2} s sans nouvelles du joueur", without_new.as_secs_f64());
}

/// Le serveur voit le départ à la fin du délai, avec la raison de la coupure ; le joueur l'apprend comme une connexion
/// perdue.
#[test]
fn outage_more_long_delay_is_departure() {
    let r = settings(Duration::from_secs(1), Duration::from_secs(2));
    let mut s = listen(r.clone());
    let relay = Relay::launch(s.address(), Profile::PERFECT, Profile::PERFECT, 13).unwrap();
    let mut c = ClientEndpoint::connect(relay.address(), s.public_key().pinned(), r.clone()).unwrap();
    let monitor = c.monitor();
    let id = admit(&mut s, &mut c);
    relay.cut(true);
    let cut = Instant::now();
    let reason = loop {
        if let Some((Origin::Player(j), Message::Departure { reason })) = s.receive() {
            assert_eq!(j, id);
            break reason;
        }
        assert!(cut.elapsed() < Duration::from_secs(15), "pas de départ");
        std::thread::sleep(Duration::from_millis(5));
    };
    let seen = cut.elapsed();
    assert_eq!(reason, "connection timed out");
    // 1 s pour voir la connexion morte, puis 2 s de session.
    assert!(seen >= Duration::from_millis(2500) && seen < Duration::from_secs(8), "départ vu en {seen:?}");
    let start = Instant::now();
    let kick = loop {
        if let Some((_, m @ Message::Kick { .. })) = c.receive() {
            break m;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "le joueur n'apprend rien");
        std::thread::sleep(Duration::from_millis(5));
    };
    let Message::Kick { reason } = kick else { unreachable!() };
    assert!(reason.starts_with("connection lost:") && reason.contains("did not come back"), "{reason}");
    assert!(matches!(monitor.closing(), Some((None, _))), "{:?}", monitor.closing());
    // La coupure finie, la session reste finie : le serveur ne connaît plus ce joueur.
    relay.cut(false);
    std::thread::sleep(Duration::from_millis(500));
    assert!(s.monitor().players().is_empty());
    println!("départ vu par le serveur {:.2} s après la coupure ; le joueur : {reason}", seen.as_secs_f64());
}

/// Le joueur l'apprend tout de suite (« the server is shutting down »), sans tenter de reprise.
#[test]
fn stop_server_is_not_outage() {
    let r = Settings::default();
    let mut s = listen(r.clone());
    let mut c = ClientEndpoint::connect(s.address(), s.public_key().pinned(), r).unwrap();
    let monitor = c.monitor();
    admit(&mut s, &mut c);
    let start = Instant::now();
    drop(s);
    let kick = loop {
        if let Some((_, m @ Message::Kick { .. })) = c.receive() {
            break m;
        }
        assert!(start.elapsed() < Duration::from_secs(5), "le joueur n'apprend rien");
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(kick, Message::Kick { reason: "the server is shutting down".to_owned() });
    assert_eq!(monitor.closing().map(|f| f.0), Some(Some(Closing::Stop)));
    assert_eq!(monitor.resumes(), 0);
    assert!(start.elapsed() < Duration::from_secs(2), "{:?}", start.elapsed());
}

/// Sa raison arrive, sans reprise.
#[test]
fn kick_is_not_outage() {
    let r = Settings::default();
    let mut s = listen(r.clone());
    let mut c = ClientEndpoint::connect(s.address(), s.public_key().pinned(), r).unwrap();
    let monitor = c.monitor();
    let id = admit(&mut s, &mut c);
    s.send(Target::Player(id), Message::Kick { reason: "tricheur".to_owned() }).unwrap();
    let start = Instant::now();
    loop {
        if let Some((_, Message::Kick { reason })) = c.receive() {
            assert_eq!(reason, "tricheur");
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(5), "pas d'expulsion");
        std::thread::sleep(Duration::from_millis(5));
    }
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(monitor.resumes(), 0);
    assert!(monitor.in_resume().is_none());
}

/// Ses joueurs et ses places ; une autre clé ; pas de serveur. Une sonde ne prend ni place ni numéro.
#[test]
fn probe_says_if_server_answers_with_right_key() {
    let r = Settings { max_players: 8, ..Settings::default() };
    let mut s = listen(r.clone());
    let mut c = ClientEndpoint::connect(s.address(), s.public_key().pinned(), r.clone()).unwrap();
    admit(&mut s, &mut c);
    let delay = Duration::from_secs(3);
    let response = probe(s.address(), s.public_key().pinned(), delay).unwrap();
    assert_eq!((response.players, response.slots), (1, 8));
    let mut other = s.public_key();
    other.0[0] ^= 1;
    let refusal = probe(s.address(), other.pinned(), delay).unwrap_err();
    assert!(matches!(&refusal, ProbeRefusal::ContentKey(r) if r.contains("server key")), "{refusal:?}");
    // Aucune place prise, aucun numéro donné : le joueur suivant a le numéro 2.
    let mut d = ClientEndpoint::connect(s.address(), s.public_key().pinned(), r).unwrap();
    assert_eq!(d.player(), 2);
    assert!(s.receive().is_none());
    d.close("Exiting");
    let free = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let start = Instant::now();
    let refusal = probe(free, s.public_key().pinned(), Duration::from_secs(2)).unwrap_err();
    assert!(matches!(refusal, ProbeRefusal::Mute(_)), "{refusal:?}");
    assert!(start.elapsed() < Duration::from_secs(4));
}

/// Les deux bouts ont vu la connexion tomber : après le délai, et bien après sur un PC plein.
fn cut_seen(s: &ServerEndpoint, c: &ClientEndpoint) {
    let start = Instant::now();
    while c.monitor().in_resume().is_none() || !s.monitor().measures().iter().any(|m| m.in_resume.is_some()) {
        assert!(start.elapsed() < Duration::from_secs(20), "coupure non détectée");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Coupé au moment où il se présente : sa preuve, faite pour la connexion perdue, compte encore sur la suivante, et sur celle d'après. Il garde son identifiant Macca.
#[test]
fn an_identity_survives_a_cut_right_at_the_arrival() {
    for cuts in 1..=2 {
        let quick = settings(Duration::from_millis(600), Duration::from_secs(30));
        let mut s = listen(quick.clone());
        let relay = Relay::launch(s.address(), Profile::PERFECT, Profile::PERFECT, 5).unwrap();
        let key = PlayerKey::from_seed(&[7; 32]);
        let mut c = ClientEndpoint::connect(relay.address(), s.public_key().pinned(), quick).unwrap();
        // Accueilli pour de bon : coupé une milliseconde plus tôt, il n'aurait rien à reprendre.
        let start = Instant::now();
        while !s.monitor().measures().iter().any(|m| m.player == c.player()) {
            assert!(start.elapsed() < Duration::from_secs(20), "pas accueilli");
            std::thread::sleep(Duration::from_millis(1));
        }
        relay.cut(true);
        let identifiers = vec![c.identity_proof(&key).unwrap()];
        if cuts == 2 {
            // Une connexion de plus entre la preuve et l'arrivée.
            cut_seen(&s, &c);
            relay.cut(false);
            let start = Instant::now();
            while c.monitor().in_resume().is_some() {
                assert!(start.elapsed() < Duration::from_secs(10), "pas de reprise");
                std::thread::sleep(Duration::from_millis(2));
            }
            relay.cut(true);
        }
        c.send(Target::Server, Message::Arrival { name: "coupé".into(), identifiers }).unwrap();
        cut_seen(&s, &c);
        assert!(s.receive().is_none(), "rien n'est passé avant la coupure");
        relay.cut(false);
        let start = Instant::now();
        let given = loop {
            match s.receive() {
                Some((_, Message::Arrival { identifiers, .. })) => break identifiers,
                Some(other) => panic!("{other:?}"),
                None => std::thread::sleep(Duration::from_millis(2)),
            }
            assert!(start.elapsed() < Duration::from_secs(10), "pas d'arrivée");
        };
        assert_eq!(given.first(), Some(&key.identifier()), "{cuts} coupure(s) : {given:?}");
    }
}

/// Un jeu plante, et son joueur revient avant la fin du délai de reprise : ce qu'il avait encore envoyé, son départ, puis son retour, jamais dans un autre ordre. Un autre joueur coupé au même
/// moment garde sa partie, et celui qui joue avec la même identité aussi.
#[test]
fn a_lost_game_ends_before_its_player_comes_back() {
    let quick = settings(Duration::from_millis(600), Duration::from_secs(30));
    let mut s = listen(quick.clone());
    let relay = Relay::launch(s.address(), Profile::PERFECT, Profile::PERFECT, 3).unwrap();
    let key = |n: u8| PlayerKey::from_seed(&[n; 32]);
    let key_of_server = s.public_key();
    let comes = |address, who: u8| {
        let mut c = ClientEndpoint::connect(address, key_of_server.pinned(), quick.clone()).unwrap();
        let identifiers = vec![c.identity_proof(&key(who)).unwrap()];
        c.send(Target::Server, Message::Arrival { name: format!("joueur {who}"), identifiers }).unwrap();
        c
    };
    let direct = s.address();
    let (mut crashed, unlucky, elsewhere) = (comes(relay.address(), 1), comes(relay.address(), 2), comes(direct, 1));
    let mut heard = Vec::new();
    type Until<'a> = &'a dyn Fn(&[(u32, String)]) -> bool;
    let mut listen_for = |s: &mut ServerEndpoint, what: &str, done: Until| {
        let start = Instant::now();
        while !done(&heard) {
            match s.receive() {
                Some((Origin::Player(id), m)) => heard.push((id, match m {
                    Message::Arrival { .. } => "arrive".to_owned(),
                    Message::Departure { reason } => format!("part : {reason}"),
                    m => format!("événement {}", number(&m).unwrap()),
                })),
                Some(other) => panic!("{other:?}"),
                None => std::thread::sleep(Duration::from_millis(1)),
            }
            assert!(start.elapsed() < Duration::from_secs(20), "{what} : {heard:?}");
        }
        std::mem::take(&mut heard)
    };
    listen_for(&mut s, "les trois arrivées", &|h| h.len() == 3);
    // Ce que le serveur n'a pas encore lu quand le jeu tombe.
    for n in 0..20 {
        crashed.send(Target::Server, event(n)).unwrap();
    }
    std::thread::sleep(Duration::from_millis(200));
    relay.cut(true);
    let lost = |s: &ServerEndpoint| s.monitor().measures().iter().filter(|m| m.in_resume.is_some()).map(|m| m.player).collect::<Vec<_>>();
    // Une demi-seconde de silence suffit, sauf sur un PC plein.
    let start = Instant::now();
    while lost(&s) != [crashed.player(), unlucky.player()] {
        assert!(start.elapsed() < Duration::from_secs(20), "{:?}", lost(&s));
        std::thread::sleep(Duration::from_millis(20));
    }

    let back = comes(direct, 1);
    // Le temps qu'un retour trop pressé passerait devant.
    std::thread::sleep(Duration::from_millis(300));
    let order = listen_for(&mut s, "le départ, puis le retour", &|h| h.iter().any(|(id, what)| *id == back.player() && what == "arrive"));
    let mut expected: Vec<(u32, String)> = (0..20).map(|n| (crashed.player(), format!("événement {n}"))).collect();
    expected.push((crashed.player(), "part : the player came back after losing their connection".to_owned()));
    expected.push((back.player(), "arrive".to_owned()));
    assert_eq!(order, expected);
    assert_eq!(lost(&s), [unlucky.player()], "l'autre joueur coupé peut encore reprendre");
    let mut here = s.monitor().players();
    here.sort_unstable();
    assert_eq!(here, [unlucky.player(), elsewhere.player(), back.player()]);
}
