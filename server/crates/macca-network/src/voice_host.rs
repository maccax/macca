//! Le vocal sur une machine à part (`macca-server --voice`). Un serveur de jeu s'y présente avec le secret partagé, puis lui dit qui est là, où, et sur quel canal ; chaque joueur s'y connecte avec le
//! billet que ce serveur a signé pour lui. Une machine sert plusieurs serveurs. Elle ne garde rien et n'ouvre aucune voix : le relais est celui du serveur de jeu ([`crate::voice_relay`]).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use macca_voice::VOICES;

use crate::attempts::{Attempts, Verdict};
use crate::credit::RateCap;
use crate::voice::{Inbox, KIND_VOICE, player_cap};
use crate::voice_pass::{self, ALPN, GAME, GameId, HELLO_MAX, KIND_PLACES, PLAYER, SAID_MAX, Said, VoiceKey, WELCOME};
use crate::voice_relay::{Lane, Place, VoiceRelay};
use crate::{Identity, Settings};

/// Une présentation se fait dans ce temps.
const HELLO_DELAY: Duration = Duration::from_secs(5);
/// Un serveur de jeu dont la liaison est coupée garde ses joueurs ce temps-là : le temps d'une coupure, ou d'un relancement de sa liaison.
const GRACE: Duration = Duration::from_secs(30);
/// Et ils s'entendent encore ce temps-là, à la radio et dans leurs appels ; ensuite, ce que le serveur a pu décider entre-temps compte plus qu'une conversation.
const TALK_GRACE: Duration = Duration::from_secs(10);
/// Une place qui n'a pas été redite depuis ne vaut plus : ce joueur ne s'entend plus de près.
const STALE: Duration = Duration::from_secs(1);
/// Les poignées de main en cours au-delà desquelles une adresse prouve d'abord qu'elle reçoit.
const HANDSHAKES: usize = 32;
/// Les serveurs de jeu à la fois, au plus, et les joueurs de chacun.
const GAMES: usize = 64;
const PLAYERS: usize = 4096;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// La connexion d'un joueur aux voix.
struct Line {
    connection: quinn::Connection,
    cap: Mutex<RateCap>,
}

/// Le numéro du dernier relevé reçu, puis, pour chaque joueur, quand sa place a été dite, et la place ; rien : il n'en a plus.
type Told = (u32, HashMap<u32, (Instant, Place)>);

/// Un serveur de jeu : ceux qu'il dit là, leur connexion quand ils en ont une, leurs places.
struct Game {
    players: Mutex<BTreeMap<u32, Option<Arc<Line>>>>,
    places: Mutex<Told>,
    voices: Inbox,
    /// Combien de liaisons ont commencé, et combien durent encore.
    links: AtomicUsize,
    alive: AtomicUsize,
    /// Celle dont le relais travaille : une plus neuve la remplace quand elle a tout redit, jamais avant. Deux relais ne se partagent pas les voix.
    active: AtomicUsize,
}

impl Game {
    fn new() -> Game {
        Game { players: Mutex::default(), places: Mutex::default(), voices: Inbox::default(), links: AtomicUsize::new(0), alive: AtomicUsize::new(0), active: AtomicUsize::new(0) }
    }
}

struct GameLane {
    game: Arc<Game>,
    mine: usize,
}

impl GameLane {
    fn works(&self) -> bool {
        self.game.active.load(Relaxed) == self.mine
    }
}

impl Lane for GameLane {
    fn players(&self) -> Vec<u32> {
        if self.works() { lock(&self.game.players).keys().copied().collect() } else { Vec::new() }
    }
    fn room(&self, player: u32) -> usize {
        // Ici, rien d'autre que des voix ne passe dans sa connexion.
        if matches!(lock(&self.game.players).get(&player), Some(Some(_))) { VOICES } else { 0 }
    }
    fn receive(&self) -> Option<(u32, Vec<u8>)> {
        self.works().then(|| self.game.voices.take()).flatten()
    }
    fn send(&self, player: u32, batch: &[u8]) -> bool {
        let line = lock(&self.game.players).get(&player).cloned().flatten().filter(|_| self.works());
        line.is_some_and(|l| l.connection.send_datagram([&[KIND_VOICE][..], batch].concat().into()).is_ok())
    }
}

struct Host {
    key: VoiceKey,
    games: Mutex<HashMap<GameId, Arc<Game>>>,
    attempts: Mutex<Attempts>,
    handshakes: AtomicUsize,
}

/// Ce qui se dit à la console de cette machine : la clé de la phrase, et ses mots.
pub type Tell = Arc<dyn Fn(&str, &[&dyn std::fmt::Display]) + Send + Sync>;

/// La machine des voix en marche ; elle s'arrête avec cette valeur.
pub struct VoiceHost {
    runtime: Option<tokio::runtime::Runtime>,
    point: quinn::Endpoint,
    address: SocketAddr,
}

impl VoiceHost {
    /// Sa clé est neuve à chaque démarrage : les serveurs de jeu la reçoivent de la liaison, et la donnent à leurs joueurs.
    pub fn listen(address: SocketAddr, key: VoiceKey, settings: &Settings, tell: Tell) -> Result<VoiceHost, String> {
        let mut seed = [0u8; 32];
        getrandom::fill(&mut seed).map_err(|e| format!("no random numbers: {e}"))?;
        let tls = Identity::from_bytes(&seed)?.config_tls(vec![ALPN.to_vec()])?;
        let quic = quinn::crypto::rustls::QuicServerConfig::try_from(tls).map_err(|e| format!("TLS: {e}"))?;
        let mut config = quinn::ServerConfig::with_crypto(Arc::new(quic));
        config.transport_config(Arc::new(crate::server::transport(settings, 1)?));
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(settings.threads.max(1))
            .thread_name("voix-reseau")
            .enable_all()
            .build()
            .map_err(|e| format!("cannot start the network threads: {e}"))?;
        let socket = std::net::UdpSocket::bind(address).map_err(|e| format!("cannot listen on {address}: {e}"))?;
        let point = {
            let _in = runtime.enter();
            quinn::Endpoint::new(quinn::EndpointConfig::default(), Some(config), socket, Arc::new(quinn::TokioRuntime)).map_err(|e| format!("cannot listen on {address}: {e}"))?
        };
        let address = point.local_addr().map_err(|e| format!("cannot listen on {address}: {e}"))?;
        let host = Arc::new(Host {
            key,
            games: Mutex::default(),
            attempts: Mutex::new(Attempts::new(settings.attempts_burst, settings.attempts_per_minute)),
            handshakes: AtomicUsize::new(0),
        });
        runtime.spawn(accept(point.clone(), host, tell));
        Ok(VoiceHost { runtime: Some(runtime), point, address })
    }

    pub fn address(&self) -> SocketAddr {
        self.address
    }
}

impl Drop for VoiceHost {
    fn drop(&mut self) {
        self.point.close(0u32.into(), b"stopping");
        if let Some(r) = self.runtime.take() {
            r.shutdown_timeout(Duration::from_secs(1));
        }
    }
}

/// Comme l'entrée d'un serveur de jeu : sous une avalanche, une adresse prouve d'abord qu'elle reçoit.
async fn accept(point: quinn::Endpoint, host: Arc<Host>, tell: Tell) {
    while let Some(arrival) = point.accept().await {
        let (ip, proven) = (arrival.remote_address().ip(), arrival.remote_address_validated());
        let verdict = if !proven && host.handshakes.load(Relaxed) >= HANDSHAKES { Verdict::Prove } else { lock(&host.attempts).check(ip, proven, Instant::now()) };
        match verdict {
            Verdict::Allow => {}
            Verdict::Prove => {
                if let Err(e) = arrival.retry() {
                    e.into_incoming().ignore();
                }
                continue;
            }
            Verdict::Ignore(quiet) => {
                if let Some(quiet) = quiet {
                    tell("network_attempts", &[&ip, &quiet]);
                }
                arrival.ignore();
                continue;
            }
        }
        let (host, tell) = (host.clone(), tell.clone());
        tokio::spawn(async move {
            host.handshakes.fetch_add(1, Relaxed);
            let hello = tokio::time::timeout(HELLO_DELAY, hello(arrival)).await;
            host.handshakes.fetch_sub(1, Relaxed);
            let Ok(Some((connection, send, receive, role, body))) = hello else { return };
            match role {
                PLAYER => player(&host, connection, send, &body).await,
                GAME => game(&host, connection, send, receive, &body, &tell).await,
                _ => connection.close(1u32.into(), b"refused"),
            }
        });
    }
}

type Hello = (quinn::Connection, quinn::SendStream, quinn::RecvStream, u8, Vec<u8>);

/// Qui se présente : son rôle, puis ce qu'il montre, sa longueur devant.
async fn hello(arrival: quinn::Incoming) -> Option<Hello> {
    let connection = arrival.await.ok()?;
    let (send, mut receive) = connection.accept_bi().await.ok()?;
    let mut head = [0u8; 3];
    receive.read_exact(&mut head).await.ok()?;
    let size = usize::from(u16::from_le_bytes([head[1], head[2]]));
    if size > HELLO_MAX {
        return None;
    }
    let mut body = vec![0; size];
    receive.read_exact(&mut body).await.ok()?;
    Some((connection, send, receive, head[0], body))
}

async fn player(host: &Host, connection: quinn::Connection, mut send: quinn::SendStream, ticket: &[u8]) {
    // Le même refus pour tous : un billet faux, un serveur inconnu, un joueur parti.
    let refuse = |c: &quinn::Connection| c.close(1u32.into(), b"refused");
    let Some((id, player)) = host.key.admit(ticket) else { return refuse(&connection) };
    let Some(game) = lock(&host.games).get(&id).cloned() else { return refuse(&connection) };
    let line = Arc::new(Line { connection: connection.clone(), cap: Mutex::new(player_cap()) });
    let old = {
        let mut players = lock(&game.players);
        let Some(place) = players.get_mut(&player) else {
            drop(players);
            return refuse(&connection);
        };
        place.replace(line.clone())
    };
    // Il revient : son ancienne connexion ne sert plus.
    if let Some(old) = old {
        old.connection.close(2u32.into(), b"replaced");
    }
    if send.write_all(&[WELCOME]).await.is_ok() {
        while let Ok(datagram) = connection.read_datagram().await {
            if let Some((&KIND_VOICE, voice)) = datagram.split_first()
                && lock(&line.cap).take(datagram.len())
            {
                game.voices.put(player, voice);
            }
        }
    }
    let mut players = lock(&game.players);
    if let Some(place) = players.get_mut(&player)
        && place.as_ref().is_some_and(|l| Arc::ptr_eq(l, &line))
    {
        *place = None;
    }
}

/// Un serveur de jeu : il prouve qu'il a le secret, la machine aussi, puis il parle.
async fn game(host: &Arc<Host>, connection: quinn::Connection, mut send: quinn::SendStream, mut receive: quinn::RecvStream, body: &[u8], tell: &Tell) {
    let known = || {
        let binding = voice_pass::binding(&connection)?;
        let (id, rest) = body.split_first_chunk::<16>()?;
        let (proof, name) = rest.split_first_chunk::<32>()?;
        // blake3 compare toujours dans le même temps.
        (host.key.proof(GAME, &binding) == blake3::Hash::from_bytes(*proof)).then(|| (*id, String::from_utf8_lossy(name).chars().filter(|c| !c.is_control()).take(64).collect::<String>(), binding))
    };
    let from = connection.remote_address().ip();
    let Some((id, name, binding)) = known() else {
        tell("voice_host_refused", &[&from]);
        return connection.close(1u32.into(), b"refused");
    };
    let game = {
        let mut games = lock(&host.games);
        if !games.contains_key(&id) && games.len() >= GAMES {
            drop(games);
            return connection.close(3u32.into(), b"full");
        }
        games.entry(id).or_insert_with(|| Arc::new(Game::new())).clone()
    };
    let mine = game.links.fetch_add(1, Relaxed) + 1;
    game.alive.fetch_add(1, Relaxed);
    let mut relay = None;
    if send.write_all(&[&[WELCOME][..], host.key.proof(WELCOME, &binding).as_bytes()].concat()).await.is_ok() {
        tell("voice_host_game", &[&name, &from]);
        tokio::select! { () = listen(&game, mine, &connection) => {}, () = obey(&game, mine, &mut receive, &mut relay) => {} }
        tell("voice_host_lost", &[&name, &from]);
    }
    connection.close(0u32.into(), b"");
    game.alive.fetch_sub(1, Relaxed);
    // Une coupure : les joueurs restent, et s'entendent encore un moment. Une liaison plus neuve a son propre relais, et veille sur eux.
    let end = Instant::now();
    while end.elapsed() < GRACE && game.alive.load(Relaxed) == 0 {
        if end.elapsed() > TALK_GRACE {
            stop(relay.take()).await;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    // Celle qui arrive n'a pas encore tout redit : ce relais-ci tient jusque-là.
    while relay.is_some() && game.active.load(Relaxed) == mine && game.alive.load(Relaxed) > 0 && end.elapsed() < TALK_GRACE {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    stop(relay).await;
    let mut games = lock(&host.games);
    if game.alive.load(Relaxed) == 0 && games.get(&id).is_some_and(|g| Arc::ptr_eq(g, &game)) {
        games.remove(&id);
        drop(games);
        lock(&game.players).values().flatten().for_each(|l| l.connection.close(0u32.into(), b"over"));
    }
}

async fn stop(relay: Option<VoiceRelay>) {
    if let Some(relay) = relay {
        // Son fil finit son tour : la boucle du réseau ne l'attend pas.
        let _ = tokio::task::spawn_blocking(move || drop(relay)).await;
    }
}

/// Les places des joueurs, dix fois par seconde.
async fn listen(game: &Game, mine: usize, connection: &quinn::Connection) {
    let mut first = true;
    while let Ok(datagram) = connection.read_datagram().await
        && game.active.load(Relaxed) <= mine
    {
        let Some((number, all)) = datagram.split_first().filter(|(kind, _)| **kind == KIND_PLACES).and_then(|(_, bytes)| voice_pass::places(bytes)) else { continue };
        let (now, players, mut places) = (Instant::now(), lock(&game.players), lock(&game.places));
        // Un relevé en retard sur le dernier ne ramène personne là où il n'est plus ; ceux d'une liaison neuve recommencent.
        if !std::mem::take(&mut first) && (number.wrapping_sub(places.0) as i32) < 0 {
            continue;
        }
        places.0 = number;
        for (player, at) in all.filter(|(player, _)| players.contains_key(player)) {
            places.1.insert(player, (now, at));
        }
    }
}

/// Ce que le serveur de jeu dit : qui est là, et ce qu'il décide. Le relais de cette liaison commence quand tout est redit.
async fn obey(game: &Arc<Game>, mine: usize, receive: &mut quinn::RecvStream, relay: &mut Option<VoiceRelay>) {
    let (mut line, mut here, mut held) = ([0u8; SAID_MAX + 1], BTreeSet::new(), Vec::new());
    loop {
        // Chaque ligne a sa longueur devant.
        if receive.read_exact(&mut line[..1]).await.is_err() {
            return;
        }
        let size = usize::from(line[0]);
        if size == 0 || size > SAID_MAX || receive.read_exact(&mut line[..size]).await.is_err() {
            return;
        }
        // Une liaison plus neuve a tout redit : ce que celle-ci avait encore en route ne vaut plus rien.
        if game.active.load(Relaxed) > mine {
            return;
        }
        match Said::read(&line[..size]) {
            Some(Said::Here(player)) => {
                here.insert(player);
                let mut players = lock(&game.players);
                if players.len() < PLAYERS {
                    players.entry(player).or_insert(None);
                }
            }
            Some(Said::Gone(player)) => {
                here.remove(&player);
                lock(&game.places).1.remove(&player);
                if let Some(Some(line)) = lock(&game.players).remove(&player) {
                    line.connection.close(0u32.into(), b"left");
                }
            }
            Some(Said::Ready) if relay.is_none() => {
                // Ceux qu'il n'a pas redits sont partis pendant la coupure.
                lock(&game.players).retain(|player, line| {
                    let stays = here.contains(player);
                    if let Some(line) = line.as_ref().filter(|_| !stays) {
                        line.connection.close(0u32.into(), b"left");
                    }
                    stays
                });
                // Ce qui attendait sans relais est déjà vieux.
                while game.voices.take().is_some() {}
                game.active.store(mine, Relaxed);
                let from = game.clone();
                let places = Box::new(move |place: &mut dyn FnMut(u32, Place)| {
                    let now = Instant::now();
                    lock(&from.places).1.retain(|&player, (said, at)| {
                        let fresh = now.duration_since(*said) < STALE;
                        place(player, at.filter(|_| fresh));
                        fresh
                    });
                });
                let Ok(new) = VoiceRelay::start(GameLane { game: game.clone(), mine }, places, std::mem::take(&mut held)) else { return };
                *relay = Some(new);
            }
            Some(Said::Ready) => {}
            Some(Said::Fact(fact)) => match relay {
                Some(relay) => relay.tell(fact),
                None => held.push(fact),
            },
            None => return,
        }
    }
}
