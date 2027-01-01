//! Les essais du protocole, de l'intérieur : un client qui ne respecte pas les règles (versions, trames, sens) est
//! refusé avec un code et une raison claires, sans que le serveur alloue sur la foi de ce qu'il annonce.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use macca_resources::transport::{Leaving, Target, Message, Origin, Transport};
use crate::agreement::{self, Announcement};
use crate::stream;
use crate::identity::{PublicKey, Identity, Checker};
use crate::{ClientEndpoint, ServerEndpoint, Closing, ProbeRefusal, Settings, probe};
use crate::player_identity::{PROOF_PREFIX, PlayerKey};

fn identity() -> Identity {
    Identity::from_bytes(&[42u8; 32]).unwrap()
}

fn server() -> ServerEndpoint {
    ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity(), Settings::default()).unwrap()
}

fn until<T>(what: &str, mut poll: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(value) = poll() {
            return value;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "{what}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn server_datagram_buffer_changes_only_the_server_queue() {
    for bytes in [1279, 8193] {
        let settings = Settings { server_datagram_bytes: bytes, ..Settings::default() };
        assert!(crate::server::transport(&settings, 3).is_err());
        assert!(crate::server::transport(&settings, 0).is_ok());
    }
    for bytes in [1280, 2560, 8192] {
        let settings = Settings { server_datagram_bytes: bytes, ..Settings::default() };
        let s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity(), settings.clone()).unwrap();
        let c = ClientEndpoint::connect(s.address(), s.public_key().pinned(), settings).unwrap();
        let client = c.monitor();
        let room = client.datagram_space();
        let server = s.monitor();
        let free = until("joueur absent", || server.datagram_space(client.player()));
        // La marge interne de Quinn est la même pour les deux files à vide.
        assert_eq!(room - free, 8192 - bytes);
        assert!(free >= crate::fast_lane::DATAGRAM_MAX);
    }
}

/// Le message suivant du serveur, en l'attendant un peu.
fn wait(s: &mut ServerEndpoint, delay: Duration) -> Option<(Origin, Message)> {
    let start = Instant::now();
    loop {
        if let Some(m) = s.receive() {
            return Some(m);
        }
        if start.elapsed() > delay {
            return None;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Les deux écrivains sont coupés après consommation du signal d'accusé et avant
/// leur échéance. Une fenêtre d'une trame exige un nouvel accusé à chaque échange.
#[test]
fn resumed_writers_rearm_both_ack_timers_after_an_interrupted_delay() {
    use crate::simulator::{Profile, Relay};
    use std::sync::atomic::Ordering::SeqCst;

    let settings = Settings {
        messages_queue: 1,
        inactivity_delay: Duration::from_secs(1),
        heartbeat: Duration::from_millis(200),
        resume_delay: Duration::from_secs(20),
        ..Settings::default()
    };
    let mut s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity(), settings.clone()).unwrap();
    let relay = Relay::launch(s.address(), Profile::PERFECT, Profile::PERFECT, 193).unwrap();
    let mut c = ClientEndpoint::connect(relay.address(), s.public_key().pinned(), settings).unwrap();
    let server = s.monitor();
    let client = c.monitor();
    let id = client.player();
    until("joueur absent", || server.players().contains(&id).then_some(()));
    let server_armed = server.postpone_next_ack(id);
    let client_armed = client.postpone_next_ack();
    c.send(Target::Server, Message::Arrival { name: "essai".into(), identifiers: Vec::new() }).unwrap();
    assert!(matches!(until("arrivée", || s.receive()), (Origin::Player(p), Message::Arrival { .. }) if p == id));
    s.send(Target::Player(id), Message::Welcome { id }).unwrap();
    assert!(matches!(until("accueil", || c.receive()), (Origin::Server, Message::Welcome { id: p }) if p == id));
    until("signaux non consommés", || (server_armed.load(SeqCst) && client_armed.load(SeqCst)).then_some(()));
    assert!(s.player_rtt(id).is_some());
    assert_eq!(s.player_rtt(u32::MAX), None);
    relay.cut(true);
    until("coupure non détectée", || {
        (client.in_resume().is_some() && server.measures().iter().any(|p| p.in_resume.is_some())).then_some(())
    });
    assert_eq!(s.player_rtt(id), None);
    relay.cut(false);
    until("session non reprise", || (client.resumes() > 0).then_some(()));
    until("mesure de la nouvelle connexion", || s.player_rtt(id));
    let event = |n: u8| Message::Event { name: "tour".into(), payload: vec![n].into() };
    for n in 1..=3 {
        c.send(Target::Server, event(n)).unwrap();
        s.send(Target::Player(id), event(n)).unwrap();
        let to_server = until("fenêtre du joueur bloquée", || s.receive());
        assert!(matches!(to_server, (Origin::Player(p), Message::Event { payload, .. }) if p == id && payload[..] == [n]));
        let to_client = until("fenêtre du serveur bloquée", || c.receive());
        assert!(matches!(to_client, (Origin::Server, Message::Event { payload, .. }) if payload[..] == [n]));
    }
    assert_eq!(server.players(), [id]);
}

/// Un client brut : la poignée de main TLS, puis ce que l'essai veut bien écrire.
struct Raw {
    runtime: tokio::runtime::Runtime,
    point: quinn::Endpoint,
}

/// Une adresse IPv4 de ce PC qui n'est pas la boucle locale (celle de la carte réseau), si elle existe.
fn local_non_loopback() -> Option<std::net::IpAddr> {
    let probe = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    probe.connect("192.0.2.1:9").ok()?;
    let ip = probe.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
}

impl Raw {
    /// Un client lié à cette adresse de ce PC.
    fn new_on(ip: std::net::IpAddr) -> Raw {
        let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
        let point = {
            let _in = runtime.enter();
            quinn::Endpoint::client(SocketAddr::new(ip, 0)).unwrap()
        };
        Raw { runtime, point }
    }

    fn new() -> Raw {
        let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
        let point = {
            let _in = runtime.enter();
            quinn::Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap()
        };
        Raw { runtime, point }
    }

    fn connect(&self, address: SocketAddr, key: PublicKey) -> quinn::Connection {
        self.connect_with_protocols(address, key, crate::broadcast::protocols("client"))
    }

    fn connect_with_protocols(&self, address: SocketAddr, key: PublicKey, protocols: Vec<Vec<u8>>) -> quinn::Connection {
        let checker = Arc::new(Checker::new(key.pinned()));
        let mut config = checker.config_tls(crate::broadcast::protocols("client")).unwrap();
        config.alpn_protocols = protocols;
        let quic = quinn::crypto::rustls::QuicClientConfig::try_from(config).unwrap();
        let config = quinn::ClientConfig::new(Arc::new(quic));
        self.runtime.block_on(async { self.point.connect_with(config, address, crate::TLS_NAME).unwrap().await.unwrap() })
    }

    /// La poignée de main de Macca, puis le flux des scripts ouvert.
    fn admitted(&self, address: SocketAddr, key: PublicKey) -> (quinn::Connection, quinn::SendStream, u32) {
        let c = self.connect(address, key);
        self.runtime.block_on(async {
            let (mut send, mut reception) = c.open_bi().await.unwrap();
            send.write_all(&stream::bonjour()).await.unwrap();
            let mut buffer = Vec::new();
            stream::read(&mut reception, &mut buffer, stream::MAX_HANDLE).await.unwrap();
            let player = stream::read_welcome(&buffer).unwrap().player;
            let (mut scripts, _) = c.open_bi().await.unwrap();
            scripts.write_all(&[stream::SCRIPTS_STREAM]).await.unwrap();
            // (Le flux de contrôle reste ouvert : il est lâché avec la connexion.)
            std::mem::forget(send);
            std::mem::forget(reception);
            (c.clone(), scripts, player)
        })
    }

    /// La poignée de main d'un joueur neuf, rien de plus : sa connexion et son accueil (son
    /// numéro et son jeton de reprise).
    fn welcomed(&self, address: SocketAddr, key: PublicKey) -> (quinn::Connection, stream::Welcome) {
        let c = self.connect(address, key);
        self.runtime.block_on(async {
            let (mut send, mut reception) = c.open_bi().await.unwrap();
            send.write_all(&stream::bonjour()).await.unwrap();
            let mut buffer = Vec::new();
            stream::read(&mut reception, &mut buffer, stream::MAX_HANDLE).await.unwrap();
            let welcome = stream::read_welcome(&buffer).unwrap();
            let (mut scripts, _) = c.open_bi().await.unwrap();
            scripts.write_all(&[stream::SCRIPTS_STREAM]).await.unwrap();
            std::mem::forget(send);
            std::mem::forget(reception);
            std::mem::forget(scripts);
            (c.clone(), welcome)
        })
    }

    /// Une demande de reprise pour ce joueur, avec ce jeton, par une nouvelle connexion : la connexion et la réponse,
    /// ou sa fermeture (code et raison). `confirm` : le joueur accuse ensuite, comme le vrai joueur.
    fn resume(
        &self,
        address: SocketAddr,
        key: PublicKey,
        player: u32,
        token: &crate::sequence::Token,
        confirm: bool,
    ) -> Result<(quinn::Connection, stream::AcceptedResume), (Option<Closing>, String)> {
        let c = self.connect(address, key);
        let request = stream::Resume { player, token: token.clone(), received_count: 0, content: 0 };
        self.runtime.block_on(async {
            let (mut send, mut reception) = c.open_bi().await.unwrap();
            send.write_all(&stream::bonjour_with(stream::RESUME_OPTION)).await.unwrap();
            send.write_all(&stream::resume(&request)).await.unwrap();
            let mut scripts = c.open_bi().await.ok().map(|(s, _)| s);
            if let Some(s) = scripts.as_mut() {
                let _ = s.write_all(&[stream::SCRIPTS_STREAM]).await;
            }
            let mut buffer = Vec::new();
            let read = tokio::time::timeout(Duration::from_secs(5), stream::read(&mut reception, &mut buffer, stream::MAX_HANDLE)).await;
            std::mem::forget(send);
            match read {
                Ok(Ok(())) => {
                    if confirm && let Some(s) = scripts.as_mut() {
                        s.write_all(&stream::ack(0)).await.unwrap();
                    }
                    std::mem::forget(scripts);
                    // (La connexion reprise reste ouverte : la lâcher la fermerait, et la session avec.)
                    std::mem::forget(c.clone());
                    Ok((c, stream::read_resume_accepted(&buffer).unwrap()))
                }
                _ => {
                    let error = tokio::time::timeout(Duration::from_secs(5), c.closed()).await.unwrap();
                    Err(stream::reason_of(&error))
                }
            }
        })
    }

    fn write(&self, scripts_stream: &mut quinn::SendStream, bytes: &[u8]) {
        self.runtime.block_on(async { scripts_stream.write_all(bytes).await.unwrap() });
    }

    /// Comment la connexion s'est fermée : son code et sa raison.
    fn closing(&self, c: &quinn::Connection) -> (Option<Closing>, String) {
        let error = self.runtime.block_on(async { tokio::time::timeout(Duration::from_secs(5), c.closed()).await.unwrap() });
        stream::reason_of(&error)
    }
}

/// Deux négociations différentes sur un même serveur, pour une seule diffusion.
#[test]
fn broadcast_mixed_clients_get_the_same_event_then_the_next_small_frame() {
    let mut server = server();
    let raw = Raw::new();
    let connect = |protocols| raw.connect_with_protocols(server.address(), server.public_key(), protocols);
    let old = connect(vec![crate::ALPN.to_vec()]);
    let new = connect(crate::broadcast::protocols("client"));
    assert!(!crate::broadcast::negotiated(&old));
    assert!(crate::broadcast::negotiated(&new));
    raw.runtime.block_on(async {
        tokio::time::timeout(Duration::from_secs(5), async {
            let mut readers = Vec::new();
            let mut ids = Vec::new();
            for c in [&old, &new] {
                let (mut hello, mut welcome) = c.open_bi().await.unwrap();
                hello.write_all(&stream::bonjour()).await.unwrap();
                let mut body = Vec::new();
                stream::read(&mut welcome, &mut body, stream::MAX_HANDLE).await.unwrap();
                ids.push(stream::read_welcome(&body).unwrap().player);
                let (mut send, receive) = c.open_bi().await.unwrap();
                send.write_all(&[stream::SCRIPTS_STREAM]).await.unwrap();
                readers.push((hello, welcome, send, receive));
            }
            let ids: Arc<[u32]> = ids.into();
            // Le bonjour précède l'inscription. Attendre l'admission du second
            // flux avant de prendre les destinataires de cette diffusion.
            let monitor = server.monitor();
            while monitor.players().len() < ids.len() {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
            let mut expected = Vec::new();
            for n in [960, 32] {
                let message = Message::Event { name: "mission".into(), payload: vec![42; n].into() };
                expected.push(stream::frame_message(&message, &crate::Limits::DEFAULT).unwrap());
                server.send(Target::Group(ids.clone()), message).unwrap();
            }
            for (index, (_, _, send, recv)) in readers.iter_mut().enumerate() {
                for (i, frame) in expected.iter().enumerate() {
                    let mut bytes = Vec::new();
                    stream::read(recv, &mut bytes, 4096).await.unwrap();
                    assert_eq!(crate::broadcast::expand(&mut bytes, index == 1, 4096), Ok(index == 1 && i == 0));
                    assert_eq!(&bytes, &frame[stream::HEADER..]);
                    send.write_all(&stream::ack(i as u64 + 1)).await.unwrap();
                }
            }
        }).await.unwrap();
    });
}

/// Le client brut observe les octets sans valider leur remise à la couche. La reprise
/// présente le dernier compte effectivement remis, indépendamment des accusés QUIC.
#[test]
fn broadcast_resume_renegotiates_the_same_event_and_keeps_order() {
    struct Reader {
        _control: (quinn::SendStream, quinn::RecvStream),
        ack: quinn::SendStream,
        events: quinn::RecvStream,
        player: u32,
        token: crate::sequence::Token,
    }

    async fn open(c: &quinn::Connection, prior: Option<(&Reader, u64)>) -> Reader {
        let (mut send, mut recv) = c.open_bi().await.unwrap();
        if let Some((old, received_count)) = prior {
            send.write_all(&stream::bonjour_with(stream::RESUME_OPTION)).await.unwrap();
            let request = stream::Resume { player: old.player, token: old.token.clone(), received_count, content: 0 };
            let mut bytes = stream::resume(&request);
            send.write_all(&bytes).await.unwrap();
            macca_resources::source::erase(&mut bytes);
        } else {
            send.write_all(&stream::bonjour()).await.unwrap();
        }
        let (mut ack, events) = c.open_bi().await.unwrap();
        ack.write_all(&[stream::SCRIPTS_STREAM]).await.unwrap();
        let mut bytes = Vec::new();
        stream::read(&mut recv, &mut bytes, stream::MAX_HANDLE).await.unwrap();
        let (player, token) = if let Some((old, count)) = prior {
            let reply = stream::read_resume_accepted(&bytes).unwrap();
            assert_eq!((reply.player, reply.received_count), (old.player, 0));
            assert_ne!(reply.token, old.token);
            ack.write_all(&stream::ack(count)).await.unwrap();
            (reply.player, reply.token)
        } else {
            let reply = stream::read_welcome(&bytes).unwrap();
            (reply.player, reply.token)
        };
        macca_resources::source::erase(&mut bytes);
        Reader { _control: (send, recv), ack, events, player, token }
    }

    let mut server = server();
    let raw = Raw::new();
    let [witness, first, next, legacy, last] = [true, false, true, false, true].map(|packed| {
        let protocols = if packed { crate::broadcast::protocols("client") } else { vec![crate::ALPN.to_vec()] };
        let c = raw.connect_with_protocols(server.address(), server.public_key(), protocols);
        assert_eq!(crate::broadcast::negotiated(&c), packed);
        c
    });
    raw.runtime.block_on(async {
        tokio::time::timeout(Duration::from_secs(5), async {
            let mut observer = open(&witness, None).await;
            let mut reader = open(&first, None).await;
            let monitor = server.monitor();
            while monitor.players().len() < 2 {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
            let event = |n: u8| Message::Event {
                name: "mission".into(), payload: vec![n; if n == 1 || n == 4 { 960 } else { 32 }].into(),
            };
            let original = |m: &Message| stream::frame_message(m, &crate::Limits::DEFAULT).unwrap();
            let mut expected = vec![original(&event(1))];
            let ids: Arc<[u32]> = vec![reader.player, observer.player].into();
            server.send(Target::Group(ids), event(1)).unwrap();
            let mut packed = Vec::new();
            stream::read(&mut observer.events, &mut packed, 4096).await.unwrap();
            assert!((packed.len() + stream::HEADER) * 4 <= expected[0].len() * 3);
            let mut decoded = packed.clone();
            assert_eq!(crate::broadcast::expand(&mut decoded, true, 4096), Ok(true));
            assert_eq!(decoded, &expected[0][stream::HEADER..]);
            observer.ack.write_all(&stream::ack(1)).await.unwrap();

            let (mut messages, mut bytes) = (0u64, 0u64);
            for (i, (connection, received)) in [(&first, 0), (&next, 0), (&legacy, 0), (&last, 1)].into_iter().enumerate() {
                if i != 0 {
                    reader = open(connection, Some((&reader, received))).await;
                }
                // La trame neuve délimite la fin des renvois. La quatrième, même compressible,
                // reste privée et doit donc rester en clair à la dernière reprise.
                let marker = event(2 + i as u8);
                expected.push(original(&marker));
                server.send(Target::Player(reader.player), marker).unwrap();
                for (n, plain) in expected.iter().enumerate().skip(received as usize) {
                    let mut body = Vec::new();
                    stream::read(&mut reader.events, &mut body, 4096).await.unwrap();
                    messages += 1;
                    bytes += (body.len() + stream::HEADER) as u64;
                    let negotiated = crate::broadcast::negotiated(connection);
                    let compressed = n == 0 && negotiated;
                    if compressed {
                        assert_eq!(body, packed, "même encodage que celui du témoin");
                    }
                    assert_eq!(crate::broadcast::expand(&mut body, negotiated, 4096), Ok(compressed));
                    assert_eq!(body, &plain[stream::HEADER..], "connexion {i}, trame {}", n + 1);
                }
            }
            reader.ack.write_all(&stream::ack(expected.len() as u64)).await.unwrap();
            // Le fil serveur incrémente les compteurs juste après l'écriture sur le flux.
            let stats = loop {
                let m = monitor.measures().into_iter().find(|m| m.player == reader.player).unwrap();
                if m.sent_messages >= messages && m.sent_bytes >= bytes {
                    break m;
                }
                tokio::time::sleep(Duration::from_millis(1)).await;
            };
            assert_eq!((stats.resumes, stats.sent_messages, stats.sent_bytes), (3, messages, bytes));
        }).await.unwrap();
    });
}

fn wrap_frame(frame: &[u8]) -> Vec<u8> {
    let mut v = (frame.len() as u32).to_le_bytes().to_vec();
    v.extend_from_slice(frame);
    v
}

/// Un joueur d'avant la 0.8.2, sans annonce, qui dit ce bonjour à ce serveur : la fermeture, ou son entrée.
fn old_hello(s: &ServerEndpoint, hello: Vec<u8>) -> Result<(), (Option<Closing>, String)> {
    let raw = Raw::new();
    let c = raw.connect_with_protocols(s.address(), s.public_key(), crate::broadcast::protocols("client"));
    assert!(!agreement::negotiated(&c) && crate::broadcast::negotiated(&c));
    raw.runtime.block_on(async {
        let (mut send, mut reception) = c.open_bi().await.unwrap();
        send.write_all(&hello).await.unwrap();
        let mut buffer = Vec::new();
        match stream::read(&mut reception, &mut buffer, stream::MAX_HANDLE).await {
            Ok(()) => stream::read_welcome(&buffer).map(drop).map_err(|e| (None, e)),
            Err(_) => Err(stream::reason_of(&c.closed().await)),
        }
    })
}

/// Un joueur d'avant l'entente entre comme avant tant que le serveur parle son protocole, et lit sinon le refus de toujours, mot pour mot.
#[test]
fn a_player_from_before_the_agreement_enters_or_reads_the_same_refusal() {
    let s = server();
    let says = |server, player, frames| Err((Some(Closing::Version), format!("version mismatch: the server speaks protocol {server} with frames v1, the player protocol {player} with frames v{frames}")));
    assert_eq!(old_hello(&s, stream::bonjour()), Ok(()));
    for old in [1, 2, 3] {
        assert_eq!(old_hello(&s, stream::hello_from(old, 1, 0)), says(5, old, 1));
    }
    assert_eq!(old_hello(&s, stream::hello_from(5, 9, 0)), says(5, 5, 9));
    let settings = Settings { announces: Announcement { oldest: 7, newest: 9, features: 0 }, ..Settings::default() };
    let later = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity(), settings).unwrap();
    assert_eq!(old_hello(&later, stream::bonjour()), says(7, 5, 1));
}

/// Chacun se met à jour de son côté : tant qu'un protocole leur est commun, le joueur entre, sonde et reprend ; sinon, chacun sait lequel est en avance.
#[test]
fn client_and_server_need_not_be_the_same_version() {
    let speaks = |oldest, newest| Announcement { oldest, newest, features: 1 << 63 };
    let bench = |of: Announcement| {
        let settings = Settings { announces: of, ..Settings::default() };
        ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity(), settings).unwrap()
    };
    let enter = |s: &ServerEndpoint, player: Announcement| {
        let settings = Settings { announces: player, ..Settings::default() };
        ClientEndpoint::connect_with(s.address(), s.public_key().pinned(), settings, stream::bonjour()).map(drop)
    };
    // Un serveur plus récent qui parle encore le nôtre, et un plus ancien que nos futurs clients.
    let (later, ours) = (bench(speaks(5, 9)), bench(agreement::OURS));
    assert_eq!(enter(&later, agreement::OURS), Ok(()));
    assert_eq!(enter(&ours, speaks(5, 9)), Ok(()));
    assert!(probe(later.address(), later.public_key().pinned(), Duration::from_secs(5)).is_ok());
    // Plus rien en commun.
    let (ahead, behind) = (bench(speaks(8, 9)), bench(speaks(2, 3)));
    let said = enter(&ahead, agreement::OURS).unwrap_err();
    assert_eq!(said, agreement::refusal(8, 1, crate::PROTOCOL, 1));
    let said = enter(&behind, agreement::OURS).unwrap_err();
    assert_eq!(said, agreement::refusal(3, 1, crate::PROTOCOL, 1));
    assert_eq!(probe(ahead.address(), ahead.public_key().pinned(), Duration::from_secs(5)), Err(ProbeRefusal::Version(agreement::refusal(8, 1, crate::PROTOCOL, 1))));
}

/// Le serveur jette et compte, garde une file bornée, et la connexion reste ouverte.
#[test]
fn datagram_flood_fills_nothing() {
    let s = server();
    let lane = s.fast_lane();
    let raw = Raw::new();
    let (c, _scripts, player) = raw.admitted(s.address(), s.public_key());
    let mut datagram = vec![crate::fast_lane::KIND_BATCH];
    datagram.resize(1 + 1_000, 0);
    until("joueur", || s.monitor().players().contains(&player).then_some(()));
    let stats_of = |s: &ServerEndpoint| s.monitor().measures().into_iter().find(|m| m.player == player).unwrap().fast_lane;
    // Une seconde d'inondation au moins, sans trou : un budget trop large se voit à ce qui continue de passer. Sur un PC plein, elle se perd presque toute avant le serveur : elle dure jusqu'à cent refus, une
    // minute au plus. Sans budget, aucun refus ne vient.
    let start = Instant::now();
    while stats_of(&s).dropped_flood <= 100 || start.elapsed() < Duration::from_secs(1) {
        assert!(start.elapsed() < Duration::from_secs(60), "{:?}", stats_of(&s));
        (0..300).for_each(|_| drop(c.send_datagram(datagram.clone().into())));
        std::thread::sleep(Duration::from_millis(20));
    }
    let consumed = std::iter::from_fn(|| lane.receive()).count();
    let m = stats_of(&s);
    println!("inondation en {:?} : {consumed} rendus au relais ; {m:?}", start.elapsed());
    assert!(consumed <= crate::fast_lane::SERVER_QUEUE, "{consumed}");
    // Sur un PC chargé, l'inondation s'étale : le budget suit le temps passé.
    let budget = f64::from(Settings::default().bytes_per_second) * (0.5 + start.elapsed().as_secs_f64());
    assert!(m.bytes_received as f64 <= budget, "au plus une demi-seconde de budget, puis le débit : {budget} octets, {m:?}");
    // Un datagramme a le droit de se perdre, surtout derrière une inondation : on en renvoie jusqu'à ce qu'un arrive.
    let late = Instant::now() + Duration::from_secs(10);
    while stats_of(&s).dropped_malformed == 0 {
        assert!(Instant::now() < late, "{:?}", stats_of(&s));
        let _ = c.send_datagram(vec![9u8, 1, 2, 3].into());
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(c.close_reason().is_none() && s.monitor().players().contains(&player), "la connexion reste ouverte");
    // L'inondation passée, un lot passe. Plus gros que les siens : il ne se confond pas avec eux, et le budget doit s'être rempli depuis, ce qu'elle en a laissé ne suffit pas. Renvoyé vingt fois par seconde,
    // bien moins que le débit permis, jusqu'à ce qu'un arrive.
    datagram.resize(1 + 1_050, 0);
    let late = Instant::now() + Duration::from_secs(10);
    while !std::iter::from_fn(|| lane.receive()).any(|(j, batch)| j == player && batch.len() == 1_050) {
        assert!(Instant::now() < late, "le lot d'après l'inondation n'arrive pas : {:?}", stats_of(&s));
        let _ = c.send_datagram(datagram.clone().into());
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Tous refusés avec la même raison, comme un numéro inconnu ; le bon jeton reprend la session, et une reprise
/// abandonnée avant tout envoi garde le jeton présenté.
#[test]
fn wrong_other_player_or_stale_token_is_refused() {
    let r = Settings {
        inactivity_delay: Duration::from_secs(1),
        heartbeat: Duration::from_millis(250),
        resume_delay: Duration::from_secs(2),
        ..Settings::default()
    };
    let mut s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity(), r).unwrap();
    let (address, key) = (s.address(), s.public_key());
    let raw = Raw::new();
    let (_a, a) = raw.welcomed(address, key);
    let relay = crate::simulator::Relay::launch(address, crate::simulator::Profile::PERFECT, crate::simulator::Profile::PERFECT, 5).unwrap();
    let (_b, b) = raw.welcomed(relay.address(), key);
    assert_ne!(a.token, b.token);
    assert_eq!(a.ms_delay, 2000, "l'accueil donne le délai de la session");
    let refusal = (Some(Closing::Resume), "the session cannot be resumed".to_owned());
    // Un jeton tiré au hasard, pour le joueur A.
    let wrong = crate::sequence::Token::draw().unwrap();
    assert_eq!(raw.resume(address, key, a.player, &wrong, true).unwrap_err(), refusal);
    // Le jeton de A, présenté pour B.
    assert_eq!(raw.resume(address, key, b.player, &a.token, true).unwrap_err(), refusal);
    // Un numéro qu'aucun joueur n'a.
    assert_eq!(raw.resume(address, key, 999, &a.token, true).unwrap_err(), refusal);
    // Le bon jeton du bon joueur : la session reprend, avec un nouveau jeton ; le joueur envoie quelque chose par la
    // nouvelle connexion : l'ancien jeton ne sert plus.
    let (_c1, accepted) = raw.resume(address, key, a.player, &a.token, true).unwrap();
    assert_eq!(accepted.player, a.player);
    assert_ne!(accepted.token, a.token);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(raw.resume(address, key, a.player, &a.token, true).unwrap_err(), refusal, "un jeton déjà servi");
    // Une reprise dont la réponse se perd : le joueur n'envoie rien par la nouvelle connexion et l'abandonne (le code de
    // la reprise) ; la session l'attend toujours, et le jeton qu'il a présenté sert encore.
    let (c2, _lost) = raw.resume(address, key, a.player, &accepted.token, false).unwrap();
    c2.close(quinn::VarInt::from_u32(Closing::Resume.code()), b"resume attempt abandoned");
    std::thread::sleep(Duration::from_millis(300));
    let (_c3, still) = raw.resume(address, key, a.player, &accepted.token, true).unwrap();
    assert_eq!(still.player, a.player);
    // B perd sa connexion et ne revient pas : au bout du délai, son départ ; son jeton ne sert plus.
    relay.cut(true);
    let start = Instant::now();
    loop {
        if let Some((Origin::Player(j), Message::Departure { reason })) = s.receive() {
            assert_eq!((j, reason.as_str(), Leaving::of(&reason)), (b.player, "connection timed out", Leaving::Lost));
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "pas de départ de B");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(start.elapsed() >= Duration::from_secs(2), "le départ attend la fin du délai ({:?})", start.elapsed());
    assert_eq!(raw.resume(address, key, b.player, &b.token, true).unwrap_err(), refusal, "une session finie");
}

#[test]
fn first_stream_is_not_control_is_refused() {
    let s = server();
    let raw = Raw::new();
    let c = raw.connect(s.address(), s.public_key());
    raw.runtime.block_on(async {
        let (mut send, _reception) = c.open_bi().await.unwrap();
        send.write_all(&[stream::SCRIPTS_STREAM, 0, 0]).await.unwrap();
    });
    let (closing, reason) = raw.closing(&c);
    assert_eq!(closing, Some(Closing::Protocol), "{reason}");
}

#[test]
fn frame_bad_formed_or_in_bad_direction_resends_player() {
    let mut s = server();
    let raw = Raw::new();
    // Une trame refusée par le décodeur : le joueur part, avec la raison.
    for (frame, expected) in [
        (vec![1u8, 8, 0xff], "frame refused"),
        // Un accueil envoyé par un joueur : un genre qui ne va pas dans ce sens.
        (vec![1u8, 6, 1], "frame refused"),
        // Une version inconnue.
        (vec![7u8, 9, 0], "frame refused"),
    ] {
        let (c, mut scripts, player) = raw.admitted(s.address(), s.public_key());
        raw.write(&mut scripts, &wrap_frame(&frame));
        let (closing, reason) = raw.closing(&c);
        assert_eq!(closing, Some(Closing::Protocol), "{reason}");
        assert!(reason.contains(expected), "{reason}");
        match wait(&mut s, Duration::from_secs(5)) {
            Some((Origin::Player(j), Message::Departure { reason })) => {
                assert_eq!(j, player);
                assert!(reason.starts_with("protocol error"), "{reason}");
            }
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn huge_length_is_refused_without_allocate() {
    let mut s = server();
    let raw = Raw::new();
    let (c, mut scripts, _) = raw.admitted(s.address(), s.public_key());
    // 4 Gio annoncés, quelques octets envoyés : refusé sur la longueur, avant tout.
    raw.write(&mut scripts, &[0xff, 0xff, 0xff, 0xff, 1, 2, 3]);
    let (closing, reason) = raw.closing(&c);
    assert_eq!(closing, Some(Closing::Protocol), "{reason}");
    assert!(reason.contains("4294967295"), "{reason}");
    assert!(matches!(wait(&mut s, Duration::from_secs(5)), Some((_, Message::Departure { .. }))));
}

/// Sans clé attendue, la sonde rend celle du serveur ; avec une autre clé attendue, elle refuse toujours.
#[test]
fn discovery_gives_the_server_key() {
    let s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity(), Settings { max_players: 7, ..Settings::default() }).unwrap();
    let delay = Duration::from_secs(5);
    let (key, answer) = crate::discover(s.address(), delay).unwrap();
    assert_eq!((key, answer.slots, answer.players), (s.public_key(), 7, 0));
    assert_eq!(crate::probe(s.address(), key.pinned(), delay).unwrap(), answer, "la clé rendue est celle qu'on épingle ensuite");
    assert!(matches!(crate::probe(s.address(), crate::PublicKey([9; 32]).pinned(), delay), Err(crate::ProbeRefusal::ContentKey(_))));
    let gone = s.address();
    drop(s);
    assert!(matches!(crate::discover(gone, Duration::from_millis(400)), Err(crate::ProbeRefusal::Mute(_))));
}

/// La sonde porte les actes du serveur, dans l'ordre ; ce qui ne tient pas dans une trame ne part pas, et n'empêche rien.
#[test]
fn a_probe_shows_the_deeds() {
    let long = |n: usize| "r".repeat(n);
    let settings = Settings { succession: vec!["un".into(), long(1 << 10), long(5 << 10), "deux".into()], game_version: "pc-1.1".into(), ..Settings::default() };
    let s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity(), settings).unwrap();
    let (_, answer) = crate::discover(s.address(), Duration::from_secs(5)).unwrap();
    assert_eq!((answer.game_version.as_deref(), answer.succession), (Some("pc-1.1"), vec!["un".to_owned(), long(1 << 10), "deux".into()]));
}

/// Le serveur choisit la version du jeu : la sonde la dit, un joueur sur une autre n'entre pas, et sa place se libère.
#[test]
fn a_player_on_another_game_version_does_not_enter() {
    use macca_resources::game_version::{FIRST, REFUSAL, declaration};
    let settings = Settings { game_version: "pc-1.1".into(), max_players: 1, ..Settings::default() };
    let mut s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity(), settings).unwrap();
    let probing = || crate::probe(s.address(), s.public_key().pinned(), Duration::from_secs(5)).unwrap();
    assert_eq!(probing().game_version.as_deref(), Some("pc-1.1"));
    let arrival = |identifiers: Vec<String>| Message::Arrival { name: "J".into(), identifiers };
    // Une autre version, puis un joueur d'avant, qui ne dit rien et joue donc sur la première.
    for said in [vec![declaration(FIRST)], Vec::new()] {
        let mut c = ClientEndpoint::connect(s.address(), s.public_key().pinned(), Settings::default()).unwrap();
        c.send(Target::Server, arrival(said)).unwrap();
        let (closing, reason) = until("connexion gardée", || c.monitor().closing());
        assert_eq!(closing, Some(Closing::Version), "{reason}");
        assert!(reason.starts_with(REFUSAL) && reason.contains("pc-1.1") && reason.contains(FIRST), "{reason}");
        until("place gardée", || (probing().players == 0).then_some(()));
    }
    // Comme pour tout refus, la couche n'en voit que le départ, d'un joueur qu'elle ne connaît pas.
    let seen: Vec<Message> = std::iter::from_fn(|| s.receive()).map(|(_, m)| m).collect();
    assert!(seen.iter().all(|m| matches!(m, Message::Departure { reason } if reason.starts_with(REFUSAL))), "{seen:?}");
    let mut c = ClientEndpoint::connect(s.address(), s.public_key().pinned(), Settings::default()).unwrap();
    c.send(Target::Server, arrival(vec![declaration("pc-1.1")])).unwrap();
    match wait(&mut s, Duration::from_secs(5)) {
        // Ce que le joueur déclare n'arrive jamais aux scripts.
        Some((Origin::Player(_), Message::Arrival { identifiers, .. })) => assert_eq!(identifiers, ["ip:127.0.0.1"]),
        other => panic!("{other:?}"),
    }
}

#[test]
fn identifiers_come_connection_and_numbers_return_not() {
    let mut s = server();
    let mut seen = Vec::new();
    for round in 0..3 {
        let mut c = ClientEndpoint::connect(s.address(), s.public_key().pinned(), Settings::default()).unwrap();
        let wrong = vec!["license:quelqu-un-d-autre".to_owned()];
        c.send(Target::Server, Message::Arrival { name: format!("J{round}"), identifiers: wrong }).unwrap();
        match wait(&mut s, Duration::from_secs(5)) {
            Some((Origin::Player(j), Message::Arrival { name, identifiers })) => {
                assert_eq!(name, format!("J{round}"));
                assert_eq!(identifiers, ["ip:127.0.0.1"]);
                seen.push(j);
            }
            other => panic!("{other:?}"),
        }
        drop(c);
        // Le départ, dit par le joueur qui quitte.
        match wait(&mut s, Duration::from_secs(5)) {
            Some((Origin::Player(_), Message::Departure { reason })) => assert_eq!(reason, "Exiting"),
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(seen, [1, 2, 3]);
}

/// Le joueur qui joint sa preuve reçoit son identifiant Macca après l'IP ; le serveur le garde dans ses mesures.
#[test]
fn a_proof_gives_the_verified_identifier() {
    let mut s = server();
    let key = PlayerKey::from_seed(&[3; 32]);
    let mut c = ClientEndpoint::connect(s.address(), s.public_key().pinned(), Settings::default()).unwrap();
    let proof = c.identity_proof(&key).expect("l'export de clé de TLS");
    let declared = vec!["license:declared".to_owned(), "language:de".to_owned(), proof];
    c.send(Target::Server, Message::Arrival { name: "J".to_owned(), identifiers: declared }).unwrap();
    match wait(&mut s, Duration::from_secs(5)) {
        Some((Origin::Player(j), Message::Arrival { identifiers, .. })) => {
            // Rien de ce qu'il déclare ne passe, sauf sa langue.
            assert_eq!(identifiers, [key.identifier(), "ip:127.0.0.1".to_owned(), "language:de".to_owned()]);
            let m = s.monitor().measures().into_iter().find(|m| m.player == j).unwrap();
            assert_eq!(m.identity, Some(key.identifier()));
        }
        other => panic!("{other:?}"),
    }
}

/// Il charge : ses fichiers ont la ligne. Dans le monde, une ressource qui redémarre n'en prend plus que la part du jeu, même après une coupure. Le joueur, lui, n'envoie jamais de fichiers.
#[test]
fn the_files_have_the_line_until_the_player_is_in() {
    use crate::simulator::{Profile, Relay};
    use crate::steady::loads;
    let d = tempfile::tempdir().unwrap();
    content_folder(d.path());
    let file = d.path().join("resources/sp-a/prix.json");
    std::fs::write(&file, noise(2_000_000)).unwrap();
    let settings = Settings {
        files_per_second: 0,
        files_total_per_second: 0,
        inactivity_delay: Duration::from_secs(1),
        heartbeat: Duration::from_millis(200),
        resume_delay: Duration::from_secs(20),
        ..Settings::default()
    };
    let most = u64::from(settings.window);
    let (mut s, content) = content_server_with(d.path(), settings.clone());
    // Une longue ligne : la fenêtre y est large même sur un PC chargé, qui livre peu. Rien n'y change de place : un relais qui mélange une rafale fait croire à QUIC que la moitié s'est perdue.
    let way = Profile { min_delay: Duration::from_millis(100), max_delay: Duration::from_millis(100), ..Profile::PERFECT };
    let relay = Relay::launch_limited(s.address(), way, way, 7, 40_000_000, 4 << 20).unwrap();
    let (to, key) = (relay.address(), s.public_key().pinned());
    let reserve = macca_content::Reserve::open(&d.path().join("reserve"), macca_content::Limits::default());
    let player = std::thread::spawn(move || ClientEndpoint::connect_with_reserve(to, key, settings, reserve).unwrap());
    // La plus large fenêtre vue vers lui.
    let mut widest = 0;
    until("les premiers fichiers ne viennent pas", || {
        let id = s.monitor().players().first().copied();
        widest = widest.max(id.map_or(0, |id| s.connection_of(id).stats().path.cwnd));
        player.is_finished().then_some(())
    });
    assert!(widest > most, "il charge : {widest} octets en vol au plus");
    let (mut c, _) = player.join().unwrap();
    let id = c.monitor().player();
    assert!(loads(&s.connection_of(id)) && !loads(&c.connection_now()));
    c.send(Target::Server, Message::Arrival { name: "J".to_owned(), identifiers: Vec::new() }).unwrap();
    until("arrivée", || matches!(s.receive(), Some((_, Message::Arrival { .. }))).then_some(()));
    assert!(!loads(&s.connection_of(id)), "il est dans le monde");
    s.send(Target::Player(id), Message::Welcome { id }).unwrap();
    let before = c.monitor().measures().objects_bytes;
    std::fs::write(&file, noise(1_000_000)).unwrap();
    content.started("sp-a");
    s.send(Target::Player(id), Message::Resource { name: "sp-a".into(), start: true }).unwrap();
    let mut widest = 0;
    until("le nouveau fichier ne vient pas", || {
        widest = widest.max(s.connection_of(id).stats().path.cwnd);
        c.receive();
        c.catalog();
        (c.monitor().measures().objects_bytes > before + 1_000_000).then_some(())
    });
    assert!(widest > most / 2 && widest <= most, "il joue : {widest} octets en vol au plus");
    outage(&relay, &s, &c);
    relay.cut(false);
    until("session non reprise", || (c.monitor().resumes() > 0 && s.monitor().measures().iter().all(|p| p.in_resume.is_none())).then_some(()));
    assert!(!loads(&s.connection_of(id)), "une coupure ne rend pas la ligne à ses fichiers");
}

/// Un message d'arrivée répété reprend les identifiants du premier, sans revérifier sa preuve.
#[test]
fn a_repeated_arrival_keeps_the_first_identifiers() {
    let mut s = server();
    let key = PlayerKey::from_seed(&[5; 32]);
    let mut c = ClientEndpoint::connect(s.address(), s.public_key().pinned(), Settings::default()).unwrap();
    let proof = c.identity_proof(&key).unwrap();
    c.send(Target::Server, Message::Arrival { name: "J".to_owned(), identifiers: vec![proof] }).unwrap();
    c.send(Target::Server, Message::Arrival { name: "J".to_owned(), identifiers: Vec::new() }).unwrap();
    for _ in 0..2 {
        match wait(&mut s, Duration::from_secs(5)) {
            Some((Origin::Player(_), Message::Arrival { identifiers, .. })) => {
                assert_eq!(identifiers, [key.identifier(), "ip:127.0.0.1".to_owned()]);
            }
            other => panic!("{other:?}"),
        }
    }
}

/// Une preuve faite pour une autre connexion, fausse ou illisible ne donne que l'IP, et le joueur entre quand même.
#[test]
fn a_wrong_proof_leaves_the_ip_alone() {
    let mut s = server();
    let key = PlayerKey::from_seed(&[4; 32]);
    let first = ClientEndpoint::connect(s.address(), s.public_key().pinned(), Settings::default()).unwrap();
    let elsewhere = first.identity_proof(&key).unwrap();
    let forged = key.proof(s.public_key().bytes(), &[0; 32]);
    for (round, proof) in [elsewhere, forged, format!("{PROOF_PREFIX}abc")].into_iter().enumerate() {
        let mut c = ClientEndpoint::connect(s.address(), s.public_key().pinned(), Settings::default()).unwrap();
        c.send(Target::Server, Message::Arrival { name: format!("J{round}"), identifiers: vec![proof] }).unwrap();
        match wait(&mut s, Duration::from_secs(5)) {
            Some((Origin::Player(j), Message::Arrival { name, identifiers })) => {
                assert_eq!(name, format!("J{round}"));
                assert_eq!(identifiers, ["ip:127.0.0.1"]);
                let m = s.monitor().measures().into_iter().find(|m| m.player == j).unwrap();
                assert_eq!(m.identity, None);
            }
            other => panic!("{other:?}"),
        }
        drop(c);
        match wait(&mut s, Duration::from_secs(5)) {
            Some((Origin::Player(_), Message::Departure { reason })) => assert_eq!(reason, "Exiting"),
            other => panic!("{other:?}"),
        }
    }
    drop(first);
}

#[test]
fn key_private_sort_never() {
    // Ni le journal ni Debug ne la montrent : seule la clé publique s'affiche.
    let i = identity();
    let text = format!("{i:?}");
    assert!(text.contains(&i.public_key().to_string()));
    assert!(!text.contains(&"2a".repeat(8)), "{text}");
    // La fermeture d'un serveur ne laisse pas de connexion ouverte.
    let mut s = server();
    let c = ClientEndpoint::connect(s.address(), s.public_key().pinned(), Settings::default()).unwrap();
    let monitor = c.monitor();
    s.close();
    let start = Instant::now();
    while monitor.closing().is_none() && start.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(monitor.closing().map(|f| f.0), Some(Some(Closing::Stop)));
}

// -----------------------------------------------------------------------------------------------------------------
// le code des ressources, de l'intérieur.

/// Les ressources d'un serveur d'essai du contenu : une ressource avec un script client, un script serveur et un
/// fichier.
fn content_folder(data: &std::path::Path) {
    let write = |path: &str, text: &str| {
        let p = data.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    };
    write(
        "resources/sp-a/fxmanifest.lua",
        "fx_version 'cerulean'\nclient_script 'cl.lua'\nserver_script 'sv.lua'\nfiles { 'prix.json' }\n",
    );
    write("resources/sp-a/cl.lua", "print('client')\n");
    write("resources/sp-a/sv.lua", "local s = 'SECRET-SERVEUR'\n");
    write("resources/sp-a/prix.json", "{\"pain\":2}");
}

/// Un fichier qui ne se compresse pas.
fn noise(bytes: usize) -> Vec<u8> {
    let mut n = 7u32;
    std::iter::repeat_with(|| {
        n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (n >> 24) as u8
    })
    .take(bytes)
    .collect()
}

/// Un serveur qui sert le contenu de `data` (sans couche des scripts : la ressource est dite démarrée à la main).
fn content_server(data: &std::path::Path) -> (ServerEndpoint, Arc<crate::ServerContent>) {
    content_server_with(data, Settings::default())
}

fn content_server_with(data: &std::path::Path, settings: Settings) -> (ServerEndpoint, Arc<crate::ServerContent>) {
    content_server_held(data, settings, false)
}

/// `held` : ses fichiers ne se préparent pas tant que l'essai ne le dit pas.
fn content_server_held(data: &std::path::Path, settings: Settings, held: bool) -> (ServerEndpoint, Arc<crate::ServerContent>) {
    let catalog = Arc::new(macca_resources::scriptings::Catalog::read(data));
    let key = macca_content::ServerKey::from_seed(&[42; 32]);
    let shipping = macca_content::Shipping::new(key, &data.join("cache"), macca_content::SendSettings::default());
    let content = crate::ServerContent::launch(Arc::new(shipping), catalog).unwrap();
    content.hold(held);
    content.started("sp-a");
    content.finished_startup();
    let endpoint = ServerEndpoint::listen_with("127.0.0.1:0".parse().unwrap(), &identity(), settings, Some(content.clone())).unwrap();
    (endpoint, content)
}

/// Un joueur accueilli sur un serveur du contenu, derrière un relais qui se coupe ; l'ordre de `d`, ce qui reste en vie avec lui.
fn welcomed(d: &std::path::Path, settings: Settings) -> (ServerEndpoint, Arc<crate::ServerContent>, crate::simulator::Relay, ClientEndpoint) {
    use crate::simulator::{Profile, Relay};
    let settings = Settings { inactivity_delay: Duration::from_secs(1), heartbeat: Duration::from_millis(200), resume_delay: Duration::from_secs(20), ..settings };
    content_folder(d);
    let (mut s, content) = content_server_with(d, settings.clone());
    let relay = Relay::launch(s.address(), Profile::PERFECT, Profile::PERFECT, 7).unwrap();
    let reserve = macca_content::Reserve::open(&d.join("reserve"), macca_content::Limits::default());
    let (mut c, _) = ClientEndpoint::connect_with_reserve(relay.address(), s.public_key().pinned(), settings, reserve).unwrap();
    let id = c.monitor().player();
    c.send(Target::Server, Message::Arrival { name: "J".to_owned(), identifiers: Vec::new() }).unwrap();
    until("arrivée", || matches!(s.receive(), Some((_, Message::Arrival { .. }))).then_some(()));
    s.send(Target::Player(id), Message::Welcome { id }).unwrap();
    until("accueil", || {
        c.catalog();
        matches!(c.receive(), Some((_, Message::Welcome { .. }))).then_some(())
    });
    (s, content, relay, c)
}

/// La connexion tombe, des deux côtés.
fn outage(relay: &crate::simulator::Relay, s: &ServerEndpoint, c: &ClientEndpoint) {
    relay.cut(true);
    until("coupure non détectée", || (c.monitor().in_resume().is_some() && s.monitor().measures().iter().any(|p| p.in_resume.is_some())).then_some(()));
}

/// Une ressource redémarre, et la connexion d'un joueur tombe avant que ses fichiers soient prêts : la reprise les lui donne, avant le démarrage.
#[test]
fn a_restart_during_an_outage_brings_its_files() {
    use macca_resources::source::Source;
    let d = tempfile::tempdir().unwrap();
    let (mut s, content, relay, mut c) = welcomed(d.path(), Settings::default());
    let id = c.monitor().player();
    content.hold(true);
    std::fs::write(d.path().join("resources/sp-a/cl.lua"), "print('nouveau')\n").unwrap();
    content.started("sp-a");
    s.send(Target::Player(id), Message::Resource { name: "sp-a".into(), start: true }).unwrap();
    outage(&relay, &s, &c);
    content.hold(false);
    relay.cut(false);
    let new = until("le nouveau contenu ne vient pas", || {
        c.catalog().or_else(|| {
            assert!(!matches!(c.receive(), Some((_, Message::Resource { .. }))), "la ressource part sans ses fichiers");
            None
        })
    });
    let Source::Memory(files) = &new.source else { panic!("en mémoire") };
    assert_eq!(&*files.read("sp-a", "cl.lua").unwrap().unwrap(), b"print('nouveau')\n");
    until("la ressource ne part pas", || matches!(c.receive(), Some((_, Message::Resource { .. }))).then_some(()));
    assert_eq!(c.monitor().resumes(), 1);
}

/// Un joueur s'en va avec une longue file derrière lui : les autres passent entre ses messages, à tour de rôle.
#[test]
fn a_long_goodbye_does_not_hold_the_others() {
    let mut s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity(), Settings::default()).unwrap();
    let mut comes = || {
        let mut c = ClientEndpoint::connect(s.address(), s.public_key().pinned(), Settings::default()).unwrap();
        c.send(Target::Server, Message::Arrival { name: "J".to_owned(), identifiers: Vec::new() }).unwrap();
        until("arrivée", || matches!(s.receive(), Some((_, Message::Arrival { .. }))).then_some(()));
        c
    };
    let (mut leaving, mut other) = (comes(), comes());
    let said = |n: u8| Message::Event { name: "tour".into(), payload: vec![n].into() };
    (0..60).for_each(|n| leaving.send(Target::Server, said(n)).unwrap());
    leaving.close("bye");
    // Les deux attendent d'abord dans leur file, sur une machine lente aussi ; puis tout se prend, jusqu'au départ.
    let (seen, its, theirs) = (s.monitor(), leaving.player(), other.player());
    let of = |who: u32| seen.measures().into_iter().find(|m| m.player == who);
    until("ses messages n'attendent pas", || of(its).filter(|m| m.received_messages >= 50).map(drop));
    other.send(Target::Server, said(200)).unwrap();
    until("celui de l'autre n'attend pas", || of(theirs).filter(|m| m.incoming_queue > 0).map(drop));
    let mut order = Vec::new();
    until("son départ ne vient pas", || {
        order.extend(s.receive());
        matches!(order.last(), Some((_, Message::Departure { .. }))).then_some(())
    });
    let at = |who: u32| order.iter().position(|(from, _)| *from == Origin::Player(who));
    let its = order.iter().filter(|(from, _)| *from == Origin::Player(leaving.player())).count();
    assert!(its == 61 && matches!(order.last(), Some((_, Message::Departure { .. }))), "ses soixante messages, puis son départ : {its}");
    assert!(at(other.player()).is_some_and(|n| n <= 2), "l'autre attend derrière lui : {:?}", at(other.player()));
}

/// Un joueur parle beaucoup, puis s'en va. Le serveur le lit au rythme de son budget, et la connexion est déjà fermée quand il finit : rien ne se perd, et son départ vient après.
#[test]
fn the_last_words_of_a_leaver_are_heard() {
    let slow = Settings { bytes_per_second: 8_000, burst: 1_000, ..Settings::default() };
    let mut s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity(), slow).unwrap();
    let mut c = ClientEndpoint::connect(s.address(), s.public_key().pinned(), Settings::default()).unwrap();
    c.send(Target::Server, Message::Arrival { name: "J".to_owned(), identifiers: Vec::new() }).unwrap();
    until("arrivée", || matches!(s.receive(), Some((_, Message::Arrival { .. }))).then_some(()));
    let said = |n: u8| Message::Event { name: "tour".into(), payload: vec![n; 100].into() };
    (0..60).for_each(|n| c.send(Target::Server, said(n)).unwrap());
    let leaving = std::thread::spawn(move || c.close("bye"));
    let mut heard = Vec::new();
    let reason = until("son départ ne vient pas", || match s.receive()?.1 {
        Message::Departure { reason } => Some(reason),
        Message::Event { payload, .. } => {
            heard.push(payload[0]);
            None
        }
        _ => None,
    });
    assert_eq!((heard, reason.as_str()), ((0..60).collect(), "bye"));
    leaving.join().unwrap();
}

/// Un serveur d'une seule place, et le même joueur qui part après avoir beaucoup parlé, puis revient aussitôt. Sa place est libre dès qu'il est parti, et son retour ne se dit aux scripts qu'après
/// ses derniers messages et son départ : un script qui l'enregistre à son départ écraserait sinon ce que son retour vient de charger.
#[test]
fn a_leaver_gives_the_place_back_at_once_and_returns_after_their_departure() {
    let slow = Settings { bytes_per_second: 4_000, burst: 1_000, max_players: 1, ..Settings::default() };
    let mut s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity(), slow).unwrap();
    let (address, server_key, key) = (s.address(), s.public_key(), PlayerKey::from_seed(&[6; 32]));
    let comes = || {
        let mut c = ClientEndpoint::connect(address, server_key.pinned(), Settings::default()).ok()?;
        let identifiers = vec![c.identity_proof(&key).unwrap()];
        c.send(Target::Server, Message::Arrival { name: "J".to_owned(), identifiers }).unwrap();
        Some(c)
    };
    let mut c = comes().unwrap();
    until("arrivée", || matches!(s.receive(), Some((_, Message::Arrival { .. }))).then_some(()));
    let id = c.player();
    (0..200u8).for_each(|n| c.send(Target::Server, Message::Event { name: "tour".into(), payload: vec![n; 100].into() }).unwrap());
    c.close("bye");
    let gone = Instant::now();
    // Cinq secondes de lecture l'attendent : la place n'attend pas, elle.
    let back = until("sa place reste prise", comes);
    assert!(gone.elapsed() < Duration::from_millis(3_500), "la place a attendu {:?}", gone.elapsed());
    let mut order = Vec::new();
    until("son retour ne vient pas", || {
        order.extend(s.receive());
        matches!(order.last(), Some((_, Message::Arrival { .. }))).then_some(())
    });
    let its = order.iter().filter(|(from, m)| *from == Origin::Player(id) && matches!(m, Message::Event { .. })).count();
    assert!(its == 200 && order.len() == 202, "{its} messages sur 200, {} en tout", order.len());
    assert!(matches!(&order[200], (from, Message::Departure { reason }) if *from == Origin::Player(id) && reason == "bye"));
    assert_eq!(order[201].0, Origin::Player(back.player()));
}

/// Les scripts sont bloqués deux secondes et demie, et le jeu d'un joueur est tombé à ce moment-là : ses derniers messages et son départ passent quand même avant son retour.
#[test]
fn a_frozen_server_still_hears_the_departure_first() {
    use crate::simulator::{Profile, Relay};
    let quick = Settings { inactivity_delay: Duration::from_millis(600), heartbeat: Duration::from_millis(200), ..Settings::default() };
    let mut s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity(), quick.clone()).unwrap();
    let relay = Relay::launch(s.address(), Profile::PERFECT, Profile::PERFECT, 3).unwrap();
    let (key, server_key) = (PlayerKey::from_seed(&[1; 32]), s.public_key());
    let comes = |address| {
        let mut c = ClientEndpoint::connect(address, server_key.pinned(), quick.clone()).unwrap();
        let identifiers = vec![c.identity_proof(&key).unwrap()];
        c.send(Target::Server, Message::Arrival { name: "J".to_owned(), identifiers }).unwrap();
        c
    };
    let mut crashed = comes(relay.address());
    until("arrivée", || matches!(s.receive(), Some((_, Message::Arrival { .. }))).then_some(()));
    for n in 0..3u8 {
        crashed.send(Target::Server, Message::Event { name: "tour".into(), payload: vec![n].into() }).unwrap();
    }
    std::thread::sleep(Duration::from_millis(300));
    relay.cut(true);
    until("coupure non détectée", || s.monitor().measures().iter().any(|m| m.in_resume.is_some()).then_some(()));
    let back = comes(s.address());
    // Le serveur ne lit toujours rien.
    std::thread::sleep(Duration::from_millis(2_500));
    let mut order = Vec::new();
    until("le retour", || {
        order.extend(std::iter::from_fn(|| s.receive()).map(|(from, m)| {
            let what = match m {
                Message::Event { payload, .. } => format!("tour {}", payload[0]),
                Message::Departure { .. } => "part".to_owned(),
                Message::Arrival { .. } => "arrive".to_owned(),
                other => format!("{other:?}"),
            };
            (from, what)
        }));
        order.iter().any(|(from, what)| *from == Origin::Player(back.player()) && what == "arrive").then_some(())
    });
    let lost = Origin::Player(crashed.player());
    let said = |from, what: &str| (from, what.to_owned());
    assert_eq!(order, [said(lost, "tour 0"), said(lost, "tour 1"), said(lost, "tour 2"), said(lost, "part"), said(Origin::Player(back.player()), "arrive")]);
}

/// La connexion tombe pendant que les premiers fichiers descendent : ce qui est arrivé reste, le reste suit, et le joueur garde sa session, donc sa place dans une file.
#[test]
fn a_cut_during_the_first_files_is_resumed() {
    first_files_cut(Settings::default().content_delay, Duration::ZERO);
}

/// Le premier démarrage d'un gros serveur : il prépare ses fichiers plus longtemps qu'un joueur n'attend un fichier. Celui-ci patiente, et entre. (Le 27/12/2026, le jeu renonçait après 30 s, en disant ses
/// fichiers refusés.)
#[test]
fn a_server_still_preparing_its_files_is_waited_for() {
    let connect = |list_delay: Duration| {
        let d = tempfile::tempdir().unwrap();
        content_folder(d.path());
        let settings = Settings { content_delay: Duration::from_millis(300), list_delay, ..Settings::default() };
        let (s, content) = content_server_held(d.path(), settings.clone(), true);
        let (to, key) = (s.address(), s.public_key().pinned());
        let reserve = macca_content::Reserve::open(&d.path().join("reserve"), macca_content::Limits::default());
        let player = std::thread::spawn(move || ClientEndpoint::connect_with_reserve_tracked(to, key, settings, reserve, Arc::default()).map(|_| ()));
        std::thread::sleep(Duration::from_millis(1_500));
        assert_eq!(player.is_finished(), list_delay < Duration::from_secs(1));
        content.hold(false);
        player.join().unwrap()
    };
    assert_eq!(connect(Duration::from_secs(60)), Ok(()));
    assert_eq!(connect(Duration::from_millis(500)), Err("the server is still preparing its files".to_owned()));
}

/// Pendant la coupure rien ne descend, et ce n'est pas la faute des fichiers : leur délai repart après la reprise.
#[test]
fn a_long_cut_is_not_taken_for_files_that_stopped() {
    first_files_cut(Duration::from_secs(4), Duration::from_millis(4_500));
}

fn first_files_cut(content_delay: Duration, longer: Duration) {
    use crate::simulator::{Profile, Relay};
    use macca_resources::source::Source;
    use std::sync::atomic::Ordering::Relaxed;
    let d = tempfile::tempdir().unwrap();
    content_folder(d.path());
    let big = noise(3_000_000);
    std::fs::write(d.path().join("resources/sp-a/prix.json"), &big).unwrap();
    let settings = Settings {
        inactivity_delay: Duration::from_secs(1),
        heartbeat: Duration::from_millis(200),
        resume_delay: Duration::from_secs(20),
        files_per_second: 1_500_000,
        burst_files: 100_000,
        content_delay,
        ..Settings::default()
    };
    let (mut s, _content) = content_server_with(d.path(), settings.clone());
    let relay = Relay::launch(s.address(), Profile::PERFECT, Profile::PERFECT, 7).unwrap();
    let tracked = Arc::new(crate::Tracked::default());
    let (to, key, seen) = (relay.address(), s.public_key().pinned(), tracked.clone());
    let reserve = macca_content::Reserve::open(&d.path().join("reserve"), macca_content::Limits::default());
    let player = std::thread::spawn(move || ClientEndpoint::connect_with_reserve_tracked(to, key, settings, reserve, seen));
    until("les fichiers ne descendent pas", || (tracked.received_bytes.load(Relaxed) > 0).then_some(()));
    relay.cut(true);
    until("coupure non détectée", || s.monitor().measures().iter().any(|p| p.in_resume.is_some()).then_some(()));
    assert!(tracked.received_bytes.load(Relaxed) < big.len() as u64, "tout était déjà là");
    std::thread::sleep(longer);
    relay.cut(false);
    let (mut c, _) = player.join().unwrap().unwrap();
    assert_eq!(c.monitor().resumes(), 1);
    let id = c.monitor().player();
    c.send(Target::Server, Message::Arrival { name: "J".to_owned(), identifiers: Vec::new() }).unwrap();
    until("arrivée", || matches!(s.receive(), Some((_, Message::Arrival { .. }))).then_some(()));
    s.send(Target::Player(id), Message::Welcome { id }).unwrap();
    let all = until("le contenu ne s'ouvre pas", || {
        c.receive();
        c.catalog()
    });
    let Source::Memory(files) = &all.source else { panic!("en mémoire") };
    assert!(*files.read("sp-a", "prix.json").unwrap().unwrap() == big[..], "le gros fichier n'est pas le même");
}

/// La file d'un joueur est pleine derrière des fichiers qui descendent encore, et sa connexion tombe : elle reprend quand même.
#[test]
fn a_full_queue_does_not_hold_the_resume() {
    let d = tempfile::tempdir().unwrap();
    let (mut s, content, relay, c) = welcomed(d.path(), Settings { messages_queue: 4, files_per_second: 100_000, burst_files: 1000, ..Settings::default() });
    let id = c.monitor().player();
    std::fs::write(d.path().join("resources/sp-a/prix.json"), noise(5_000_000)).unwrap();
    content.started("sp-a");
    s.send(Target::Player(id), Message::Resource { name: "sp-a".into(), start: true }).unwrap();
    until("la liste ne vient pas", || (c.monitor().measures().manifests == 2).then_some(()));
    // La marque, le démarrage et deux événements remplissent la file du joueur ; le suivant attend à la porte. Quelques-uns de plus, et le serveur renverrait un joueur qui ne suit pas.
    for i in 0..5 {
        s.send(Target::Player(id), Message::Event { name: "tour".into(), payload: vec![i].into() }).unwrap();
        std::thread::sleep(Duration::from_millis(50));
    }
    outage(&relay, &s, &c);
    relay.cut(false);
    until("session non reprise", || (c.monitor().resumes() > 0).then_some(()));
}

/// Le mauvais réseau des essais : 300 à 500 ms d'aller-retour, 5 % de pertes et 2 % de désordre dans chaque sens.
fn network_bad() -> crate::simulator::Profile {
    crate::simulator::Profile::half(Duration::from_millis(300), Duration::from_millis(500), 0.05, 0.02)
}

/// L'adresse où se connecter : le serveur, ou un relais de mauvais réseau devant lui (gardé en vie par `relay`).
fn route(server: SocketAddr, bad: bool, relay: &mut Vec<crate::simulator::Relay>) -> SocketAddr {
    if !bad {
        return server;
    }
    let r = crate::simulator::Relay::launch(server, network_bad(), network_bad(), 11).unwrap();
    let a = r.address();
    relay.push(r);
    a
}

#[test]
fn request_outside_manifest_or_file_server_is_refused() {
    request_outside_manifest(false);
}

#[test]
fn request_outside_manifest_is_refused_through_bad_network() {
    request_outside_manifest(true);
}

fn request_outside_manifest(bad: bool) {
    let d = tempfile::tempdir().unwrap();
    content_folder(d.path());
    let (s, _content) = content_server(d.path());
    let mut relay = Vec::new();
    let raw = Raw::new();
    let c = raw.connect(route(s.address(), bad, &mut relay), s.public_key());
    raw.runtime.block_on(async {
        let (mut send, mut control) = c.open_bi().await.unwrap();
        send.write_all(&stream::bonjour_with(stream::CONTENT_OPTION)).await.unwrap();
        let mut buffer = Vec::new();
        stream::read(&mut control, &mut buffer, stream::MAX_HANDLE).await.unwrap();
        stream::read_welcome(&buffer).unwrap();
        let (mut scripts, _) = c.open_bi().await.unwrap();
        scripts.write_all(&[stream::SCRIPTS_STREAM]).await.unwrap();
        let (mut requests, mut responses) = c.open_bi().await.unwrap();
        requests.write_all(&[stream::FILES_STREAM]).await.unwrap();
        // Le contenu remis : le manifeste signé, vérifié contre la clé du serveur.
        stream::read(&mut control, &mut buffer, stream::MAX_CONTROL).await.unwrap();
        let (manifest, _keyring) = stream::read_content(&buffer).unwrap();
        let reserve = macca_content::Reserve::open(d.path(), macca_content::Limits::default());
        let m = reserve.verify(manifest, s.public_key().bytes()).unwrap();
        let paths: Vec<&str> = m.resources[0].files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["fxmanifest.lua", "cl.lua", "prix.json"]);
        let mut response = async |e: [u8; 32]| {
            requests.write_all(&e).await.unwrap();
            let mut header = [0u8; stream::OBJECT_HEADER];
            responses.read_exact(&mut header).await.unwrap();
            let (status, hash, size) = stream::read_header_object(&header);
            assert_eq!(hash, e);
            let mut object = vec![0u8; size as usize];
            responses.read_exact(&mut object).await.unwrap();
            (status, object)
        };
        // Une empreinte au hasard, puis celle du code du script serveur (ou de son fichier entier) : refusées.
        assert_eq!(response([7; 32]).await, (stream::OBJECT_OUTSIDE_MANIFEST, Vec::new()));
        let server = std::fs::read(d.path().join("resources/sp-a/sv.lua")).unwrap();
        assert_eq!(response(macca_content::Hash::of(&server).0).await, (stream::OBJECT_OUTSIDE_MANIFEST, Vec::new()));
        // Une empreinte du manifeste : servie, et c'est bien l'objet.
        let e = m.resources[0].files[1].hash;
        let (status, object) = response(e.0).await;
        assert_eq!(status, stream::SENT_OBJECT);
        assert_eq!(macca_content::Hash::of(&object), e);
        assert!(!object.windows(14).any(|w| w == b"SECRET-SERVEUR"));
    });
    let m = s.monitor().measures();
    assert_eq!((m[0].objects, m[0].refuses_objects, m[0].manifests), (1, 2, 1), "{m:?}");
}

/// Un joueur qui frappe à la porte a tous les fichiers, et de quoi lire l'écran de chargement seulement ; le reste s'ouvre juste avant son accueil. Un refusé n'en lit jamais rien.
#[test]
fn the_keys_come_with_the_welcome() {
    use macca_resources::source::Source;
    let d = tempfile::tempdir().unwrap();
    content_folder(d.path());
    let write = |path: &str, bytes: &[u8]| {
        let p = d.path().join("resources").join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, bytes).unwrap();
    };
    let mut model = b"RSC8\xb1\x1f\0\0\x0b\x10\0\0\x01\0\0\0".to_vec();
    model.resize(16 + 4096, 7);
    write("sp-a/stream/coffre.zdr", &model);
    write("sp-load/manifest.lua", b"loadscreen 'index.html'\nfiles { 'index.html' }\n");
    write("sp-load/index.html", b"<h1>Bienvenue</h1>");
    let (mut s, content) = content_server(d.path());
    content.started("sp-load");
    let limit = |start: Instant| assert!(start.elapsed() < Duration::from_secs(5), "rien du serveur");
    for refused in [true, false] {
        let reserve = macca_content::Reserve::open(&d.path().join(format!("reserve-{refused}")), macca_content::Limits::default());
        let (mut c, door) = ClientEndpoint::connect_with_reserve(s.address(), s.public_key().pinned(), Settings::default(), reserve).unwrap();
        assert_eq!(door.manifests.keys().collect::<Vec<_>>(), ["sp-load"], "à la porte, l'écran de chargement seulement");
        let Source::Memory(files) = &door.source else { panic!("en mémoire") };
        assert_eq!(&*files.read("sp-load", "index.html").unwrap().unwrap(), b"<h1>Bienvenue</h1>");
        assert!(files.read("sp-a", "cl.lua").is_err() && files.stream("sp-a").is_empty(), "l'objet est là, pas sa clé");
        c.send(Target::Server, Message::Arrival { name: "J".to_owned(), identifiers: Vec::new() }).unwrap();
        let player = loop {
            match wait(&mut s, Duration::from_secs(5)) {
                Some((Origin::Player(j), Message::Arrival { .. })) => break j,
                Some(_) => {}
                None => panic!("personne"),
            }
        };
        let next = |c: &mut ClientEndpoint| {
            let start = Instant::now();
            loop {
                assert!(c.catalog().is_none(), "rien ne s'ouvre avant l'accueil");
                if let Some((_, m)) = c.receive() {
                    return m;
                }
                limit(start);
                std::thread::sleep(Duration::from_millis(2));
            }
        };
        // Ce que les ressources lui disent pendant qu'il attend passe, sans clé.
        let event = Message::Event { name: "à la porte".into(), payload: Arc::from([0x90]) };
        s.send(Target::Player(player), event.clone()).unwrap();
        assert_eq!(next(&mut c), event);
        if refused {
            s.send(Target::Player(player), Message::Kick { reason: "sur invitation".into() }).unwrap();
            assert_eq!(next(&mut c), Message::Kick { reason: "sur invitation".into() });
            assert!(files.read("sp-a", "cl.lua").is_err() && files.stream("sp-a").is_empty());
            continue;
        }
        s.send(Target::Player(player), Message::Welcome { id: player }).unwrap();
        let start = Instant::now();
        let all = loop {
            if let Some(all) = c.catalog() {
                break all;
            }
            assert!(c.receive().is_none(), "l'accueil ne passe pas avant les clés");
            limit(start);
            std::thread::sleep(Duration::from_millis(2));
        };
        assert_eq!(next(&mut c), Message::Welcome { id: player });
        assert_eq!(all.manifests.keys().collect::<Vec<_>>(), ["sp-a", "sp-load"]);
        let Source::Memory(files) = &all.source else { panic!("en mémoire") };
        assert_eq!(&*files.read("sp-a", "cl.lua").unwrap().unwrap(), b"print('client')\n");
        let streamed = files.stream("sp-a");
        assert_eq!(streamed.len(), 1);
        assert_eq!(macca_sealed::open(&std::fs::read(&streamed[0].object).unwrap(), &streamed[0].key, 1 << 20).unwrap(), model);

        // Accepté, il lit aussitôt un contenu remis plus tard : une ressource redémarrée sur son nouveau code.
        write("sp-a/cl.lua", b"print('nouveau')\n");
        content.started("sp-a");
        s.send(Target::Player(player), Message::Resource { name: "sp-a".into(), start: true }).unwrap();
        let start = Instant::now();
        let new = loop {
            if let Some(new) = c.catalog() {
                break new;
            }
            assert!(c.receive().is_none(), "la ressource ne part pas avant ses fichiers");
            limit(start);
            std::thread::sleep(Duration::from_millis(2));
        };
        let Source::Memory(files) = &new.source else { panic!("en mémoire") };
        assert_eq!(&*files.read("sp-a", "cl.lua").unwrap().unwrap(), b"print('nouveau')\n");
    }
}

#[test]
fn server_without_content_refuse_player_request() {
    let s = server();
    let d = tempfile::tempdir().unwrap();
    let reserve = macca_content::Reserve::open(d.path(), macca_content::Limits::default());
    let e = ClientEndpoint::connect_with_reserve(s.address(), s.public_key().pinned(), Settings::default(), reserve)
        .err()
        .unwrap();
    assert!(e.contains("does not send resources"), "{e}");
}

/// Un faux serveur, avec pourtant la bonne clé : le joueur ne garde pas l'objet, et la connexion se ferme.
#[test]
fn altered_object_from_server_is_refused_by_player() {
    altered_object_from_server(false);
}

#[test]
fn altered_object_is_refuse_through_bad_network() {
    altered_object_from_server(true);
}

fn altered_object_from_server(bad: bool) {
    let d = tempfile::tempdir().unwrap();
    let data = d.path().join("data");
    content_folder(&data);
    let catalog = macca_resources::scriptings::Catalog::read(&data);
    let key = macca_content::ServerKey::from_seed(&[42; 32]);
    let shipping = macca_content::Shipping::new(key, &data.join("cache"), macca_content::SendSettings::default());
    let prep = Arc::new(shipping.prepare(&catalog, &["sp-a".to_owned()]).unwrap());
    // Le faux serveur : la bonne identité, la poignée de main de Macca, le vrai manifeste, puis des objets altérés.
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
    let quic = quinn::crypto::rustls::QuicServerConfig::try_from(identity().config_tls(crate::broadcast::protocols("server")).unwrap()).unwrap();
    let mut config = quinn::ServerConfig::with_crypto(Arc::new(quic));
    config.transport_config(Arc::new(crate::server::transport(&Settings::default(), 3).unwrap()));
    let point = {
        let _in = runtime.enter();
        quinn::Endpoint::server(config, "127.0.0.1:0".parse().unwrap()).unwrap()
    };
    let address = point.local_addr().unwrap();
    let p = prep.clone();
    runtime.spawn(async move {
        let c = point.accept().await.unwrap().await.unwrap();
        let (mut send, mut control) = c.accept_bi().await.unwrap();
        stream::read_kind(&mut control).await.unwrap();
        let mut buffer = Vec::new();
        stream::read(&mut control, &mut buffer, stream::MAX_HANDLE).await.unwrap();
        send.write_all(&stream::welcome(1, &crate::sequence::Token::from_bytes(&[1; 32]), 30_000)).await.unwrap();
        let (_scripts, mut read) = c.accept_bi().await.unwrap();
        stream::read_kind(&mut read).await.unwrap();
        let (mut files, mut requests) = c.accept_bi().await.unwrap();
        stream::read_kind(&mut requests).await.unwrap();
        send.write_all(&stream::content_frame(&p.manifest, &p.keys())).await.unwrap();
        let mut e = [0u8; 32];
        while requests.read_exact(&mut e).await.is_ok() {
            let mut object = p.object(&macca_content::Hash(e)).unwrap().unwrap();
            let last = object.len() - 1;
            object[last] ^= 1;
            let _ = files.write_all(&stream::object_header(stream::SENT_OBJECT, &e, object.len() as u64)).await;
            let _ = files.write_all(&object).await;
        }
        let _ = c.closed().await;
        drop(point);
    });
    let reserve = macca_content::Reserve::open(&d.path().join("reserve"), macca_content::Limits::default());
    let mut relay = Vec::new();
    let to = route(address, bad, &mut relay);
    let e = ClientEndpoint::connect_with_reserve(to, identity().public_key().pinned(), Settings::default(), reserve)
        .err()
        .unwrap();
    assert!(e.contains("a file from the server was refused") && e.contains("altered object"), "{e}");
    // Rien n'a été gardé dans la réserve.
    fn files(d: &std::path::Path) -> usize {
        std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| if e.path().is_dir() { files(&e.path()) } else { 1 }).sum()
    }
    assert_eq!(files(&d.path().join("reserve")), 0);
}

/// L'entrée du serveur (point 7) : sous une avalanche de poignées de main, l'adresse prouve d'abord qu'elle reçoit
/// (le paquet « Retry » de QUIC) ; un vrai joueur entre quand même, d'un aller-retour de plus.
#[test]
fn an_address_proves_it_receives_under_load() {
    let r = Settings { validate_above: 0, ..Settings::default() };
    let s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity(), r).unwrap();
    let raw = Raw::new();
    let (_c, _scripts, player) = raw.admitted(s.address(), s.public_key());
    assert!(player >= 1);
}

/// Trop de tentatives d'une même adresse : ignorées (rien n'est renvoyé) ; les autres adresses n'en pâtissent pas.
#[test]
fn too_many_attempts_from_one_address_are_ignored() {
    let r = Settings { attempts_burst: 2, attempts_per_minute: 0, ..Settings::default() };
    let s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity(), r).unwrap();
    // Ce PC n'est jamais limité : une autre adresse de la boucle locale ne l'est pas non plus ; l'essai passe par une
    // adresse qui n'est pas de la boucle, s'il y en a une.
    let Some(other) = local_non_loopback() else { return };
    let s_other = ServerEndpoint::listen(SocketAddr::new(other, 0), &identity(), Settings { attempts_burst: 2, attempts_per_minute: 0, ..Settings::default() }).unwrap();
    drop(s);
    let s = s_other;
    let raw = Raw::new_on(other);
    // Jusqu'à la bienvenue : le client se croit connecté un instant avant que le serveur ait compté sa tentative, et la troisième passerait (30/12/2026, PC chargé).
    let _first = raw.admitted(s.address(), s.public_key());
    let _second = raw.admitted(s.address(), s.public_key());
    let checker = Arc::new(Checker::new(s.public_key().pinned()));
    let quic = quinn::crypto::rustls::QuicClientConfig::try_from(checker.config_tls(crate::broadcast::protocols("client")).unwrap()).unwrap();
    let config = quinn::ClientConfig::new(Arc::new(quic));
    let third = raw.runtime.block_on(async {
        let connecting = raw.point.connect_with(config, s.address(), crate::TLS_NAME).unwrap();
        tokio::time::timeout(Duration::from_secs(2), connecting).await
    });
    assert!(third.is_err(), "la troisième tentative reste sans réponse");
}

/// Des tentatives qui ne prouvent rien n'usent la part de personne : après elles, un vrai joueur de la même adresse entre quand même.
#[test]
fn a_forged_address_closes_nobodys_door() {
    let Some(here) = local_non_loopback() else { return };
    let s = ServerEndpoint::listen(SocketAddr::new(here, 0), &identity(), Settings { attempts_burst: 2, attempts_per_minute: 0, ..Settings::default() }).unwrap();
    let raw = Raw::new_on(here);
    // Une autre clé attendue : le client s'arrête avant la fin de la poignée de main, comme un paquet dont personne n'attend la réponse.
    for _ in 0..2 {
        let checker = Arc::new(Checker::new(PublicKey([9; 32]).pinned()));
        let quic = quinn::crypto::rustls::QuicClientConfig::try_from(checker.config_tls(crate::broadcast::protocols("client")).unwrap()).unwrap();
        let config = quinn::ClientConfig::new(Arc::new(quic));
        let refused = raw.runtime.block_on(async { raw.point.connect_with(config, s.address(), crate::TLS_NAME).unwrap().await });
        assert!(refused.is_err());
    }
    let (_c, _scripts, player) = raw.admitted(s.address(), s.public_key());
    assert!(player >= 1);
}

/// Une IP bannie (point 7c) : renvoyée dès la poignée de main avec la raison du ban, avant toute place ; la sonde du
/// lanceur répond toujours ; un ban échu ne refuse plus.
#[test]
fn a_banned_address_is_sent_away_at_the_handshake_with_the_reason() {
    use macca_resources::transport::Transport;
    let mut s = server();
    let here: std::net::IpAddr = "127.0.0.1".parse().unwrap();
    s.banned_addresses(vec![(here, 0, "You are banned from this server permanently: essai".to_owned())]);
    let e = ClientEndpoint::connect_with(s.address(), s.public_key().pinned(), Settings::default(), stream::bonjour())
        .err()
        .unwrap();
    assert!(e.contains("banned") && e.contains("essai"), "{e}");
    let probing = crate::probe(s.address(), s.public_key().pinned(), Duration::from_secs(5)).unwrap();
    assert_eq!(probing.players, 0, "la sonde répond, et le banni n'a pas pris de place");
    // Échu en 1970 : il entre.
    s.banned_addresses(vec![(here, 1, "old".to_owned())]);
    assert!(
        ClientEndpoint::connect_with(s.address(), s.public_key().pinned(), Settings::default(), stream::bonjour()).is_ok()
    );
}

/// Ce que chaque lot attend sur une ligne lointaine qui perd des paquets : une voix et des poses, comme en jeu. Sans le plancher (`MACCA_NO_FLOOR=1`), une rue avec six voix voyait un lot sur trois retenu
/// (26/12/2026). SECONDES, PERTES en pour cent, GRAINE, et les tailles : VOIX_HAUT, VOIX_BAS, POSES_HAUT, POSES_BAS.
#[test]
#[ignore = "une mesure, sur un PC calme"]
fn a_lossy_line_packet_by_packet() {
    use crate::simulator::{Profile, Relay};
    let ms = Duration::from_millis;
    let number = |name: &str, usual: u32| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(usual);
    let losses = f64::from(number("PERTES", 1)) / 100.0;
    let far = Profile { min_delay: ms(70), max_delay: ms(70), jitter: ms(10), losses, ..Profile::PERFECT };
    let s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity(), Settings::default()).unwrap();
    let relay = Relay::launch(s.address(), far, far, u64::from(number("GRAINE", 5))).unwrap();
    let c = ClientEndpoint::connect(relay.address(), s.public_key().pinned(), Settings::default()).unwrap();
    let id = until("joueur", || s.monitor().players().first().copied());
    let (down, up) = (s.fast_lane(), c.fast_lane());
    // Toutes les vingt millisecondes une voix, toutes les trente-trois un lot de poses : montant, descendant.
    let voice = [number("VOIX_HAUT", 75) as usize, number("VOIX_BAS", 75) as usize];
    let poses = [number("POSES_HAUT", 120) as usize, number("POSES_BAS", 300) as usize];
    let seconds = number("SECONDES", 30);
    let start = Instant::now();
    let (mut gone, mut late) = ([0u32; 2], [Vec::<u32>::new(), Vec::new()]);
    let mut windows = [Vec::<u64>::new(), Vec::new()];
    for t in 0..seconds * 1000 + 600 {
        while start.elapsed() < ms(1) * t { std::thread::sleep(ms(1)); }
        let now = start.elapsed().as_millis() as u32;
        let read = |l: &[u8]| (u32::from_le_bytes(l[..4].try_into().unwrap()), now);
        while let Some((_, l)) = down.receive() { let (a, b) = read(&l); if a > 10_000 { late[0].push(b - a); } }
        while let Some(l) = up.receive() { let (a, b) = read(&l); if a > 10_000 { late[1].push(b - a); } }
        if t >= seconds * 1000 { continue }
        let mut send = |sizes: [usize; 2]| for (way, size) in sizes.into_iter().enumerate() {
            let mut l = vec![7u8; size.max(16)];
            l[..4].copy_from_slice(&now.to_le_bytes());
            let ok = if way == 0 { up.send(&l).is_ok() } else { down.send(id, &l).is_ok() };
            if now > 10_000 { gone[way] += u32::from(ok); }
        };
        if t % 20 == 0 { send(voice); }
        if t % 33 == 0 { send(poses); }
        if t % 100 == 0 { windows[0].push(c.connection_now().stats().path.cwnd); windows[1].push(s.connection_of(id).stats().path.cwnd); }
    }
    for (way, name) in ["montant", "descendant"].into_iter().enumerate() {
        let d = &mut late[way];
        d.sort_unstable();
        let at = |part: usize| d[(d.len() - 1) * part / 1000];
        let slow = d.iter().filter(|x| **x > 105).count() as f64 / d.len() as f64 * 100.0;
        println!("{name:10} partis {:5} arrivés {:5.1} % ; en {} ms, 95 % en {}, 99 % en {}, 99,9 % en {}, au plus {} ; retenus {slow:4.1} % ; fenêtre de {} à {}", gone[way], d.len() as f64 / f64::from(gone[way]) * 100.0, at(500), at(950), at(990), at(999), d[d.len() - 1],
            windows[way].iter().skip(100).min().unwrap(), windows[way].iter().skip(100).max().unwrap());
    }
}

/// Le plancher tient dans les deux sens, à travers de vraies pertes : ni le temps ni la charge du PC n'y changent rien.
#[test]
fn losses_never_close_the_line() {
    use crate::simulator::{Profile, Relay};
    let ms = Duration::from_millis;
    let far = Profile { min_delay: ms(40), max_delay: ms(40), losses: 0.05, ..Profile::PERFECT };
    let s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity(), Settings::default()).unwrap();
    let relay = Relay::launch(s.address(), far, far, 5).unwrap();
    let c = ClientEndpoint::connect(relay.address(), s.public_key().pinned(), Settings::default()).unwrap();
    let id = until("joueur", || s.monitor().players().first().copied());
    let (down, up) = (s.fast_lane(), c.fast_lane());
    let lost = |q: &quinn::Connection| q.stats().path.lost_packets;
    until("aucune perte", || {
        let _ = (up.send(&[7; 300]), down.send(id, &[7; 300]));
        while down.receive().is_some() || up.receive().is_some() {}
        std::thread::sleep(ms(5));
        (lost(&c.connection_now()) > 5 && lost(&s.connection_of(id)) > 5).then_some(())
    });
    // Soixante-quatre kilo-octets par seconde, à quatre-vingts millisecondes d'aller-retour et cinquante de marge, plus deux paquets. Sans le plancher, la première perte passe déjà dessous.
    for (name, q) in [("le joueur", c.connection_now()), ("le serveur", s.connection_of(id))] {
        assert!(q.stats().path.cwnd > 10_000, "{name} : {}", q.stats().path.cwnd);
    }
}
