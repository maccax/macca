//! Le bout d'un joueur, relié à un serveur dont il vérifie la clé : `send` et `receive` n'attendent jamais. Le contenu
//! arrive par la connexion et se garde chiffré ; une marque du flux des scripts retient les messages jusqu'à ce que son
//! contenu soit prêt. Une connexion qui tombe d'elle-même se reprend avec le jeton de l'accueil, sans rien perdre.

use std::collections::VecDeque;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use macca_content::{Reserve, SourceMemory};
use macca_resources::scriptings::Catalog;
use macca_resources::frame::{self, Direction};
use macca_resources::source::Files;
use macca_resources::transport::{KEYS_EVENT, Target, Message, Origin, Wake, Transport};
use macca_sync::SendError;
use quinn::{ConnectionError, RecvStream, SendStream, VarInt};
use tokio::sync::{Notify, watch};

use crate::agreement::{self, Announcement};
use crate::credit::Credit;
use crate::queues::{Counters, End, OutgoingQueue, QueueRefusal, OutgoingItem};
use crate::stream::{self, StreamReadError, Network};
use crate::identity::{PublicKey, Checker, Verification};
use crate::player_identity::{self, PlayerKey};
use crate::fast_lane::{self, Arrivals, FastLaneCounters, FastLaneStats};
use crate::reception::{self, ClientContent, ReceivedContent, Tracked};
use crate::sequence::{Token, Sequence};
use crate::{Closing, Measures, Settings};

/// Le temps laissé à ce qui attend pour partir, quand le joueur quitte.
const DELAY_CLOSING: Duration = Duration::from_secs(2);

/// Une tentative de reprise (la connexion et l'échange de la reprise) dure au plus tant.
const MAX_TEST: Duration = Duration::from_secs(4);

/// Entre deux tentatives de reprise.
const PAUSE_BETWEEN_TESTS: Duration = Duration::from_millis(500);

/// Le bout d'un joueur : à donner à la couche (`Client`, côté client) comme son transport.
pub struct ClientEndpoint {
    shared: Arc<ClientShared>,
    runtime: Option<tokio::runtime::Runtime>,
    /// Le numéro du contenu que la couche a pris (0 : le joueur a ses propres ressources). Tenu par le fil de la
    /// couche.
    applied: u64,
    /// Le contenu pris avant l'acceptation du joueur, dont l'essentiel ne se lit pas encore.
    locked: Option<Arc<SourceMemory>>,
}

/// La place qu'un joueur tient à l'entrée d'un serveur : son numéro et son jeton, à passer du programme qui attend à celui du jeu. Elle ne sert qu'une fois, et à la même identité.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seat {
    player: u32,
    token: Token,
}

impl Seat {
    pub const BYTES: usize = 4 + 32;

    /// Elle porte le jeton : à effacer une fois passée.
    pub fn to_bytes(&self) -> zeroize::Zeroizing<[u8; Self::BYTES]> {
        let mut bytes = zeroize::Zeroizing::new([0; Self::BYTES]);
        bytes[..4].copy_from_slice(&self.player.to_le_bytes());
        bytes[4..].copy_from_slice(self.token.bytes());
        bytes
    }

    pub fn from_bytes(bytes: &[u8; Self::BYTES]) -> Seat {
        Seat { player: u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]), token: Token::from_bytes(&bytes[4..]) }
    }
}

/// Ce que le joueur dit en premier : son bonjour, et la place qu'il vient prendre s'il en a une, avec la clé qui prouve qu'elle est à lui.
struct Opening {
    hello: Vec<u8>,
    seat: Option<(Seat, Arc<PlayerKey>)>,
}

/// De quoi suivre la liaison une fois le bout donné à la couche : son état, ses mesures.
#[derive(Clone)]
pub struct Monitor(Arc<ClientShared>);

pub(crate) struct ClientShared {
    player: u32,
    server: SocketAddr,
    local: SocketAddr,
    /// De quoi se reconnecter au même serveur, avec la même vérification de sa
    /// clé : le point QUIC (la même prise), sa configuration, et le vérificateur (sa raison, si la clé change).
    point: quinn::Endpoint,
    config: quinn::ClientConfig,
    checker: Arc<Checker>,
    /// La connexion qui porte la session en ce moment ; une reprise la remplace.
    link: Mutex<ClientLink>,
    limits: frame::Limits,
    /// Ce que ce bout annonce : redit à chaque reprise.
    announces: Announcement,
    messages_queue: usize,
    bytes_queue: usize,
    output: OutgoingQueue,
    input: Mutex<ClientIncoming>,
    place: Notify,
    pub(crate) counters: Counters,
    /// Comment la session s'est finie (`None` tant qu'elle vit, reprises comprises).
    closing: Mutex<Option<(Option<Closing>, String)>>,
    /// Le contenu reçu du serveur, si le joueur y prend ses ressources.
    content: Option<Arc<ClientContent>>,
    /// Le dernier contenu reçu sur le flux de contrôle (chaque connexion y écrit ; la tâche du contenu de la connexion
    /// en cours le traite).
    received_watch: Option<watch::Sender<Option<Arc<ReceivedContent>>>>,
    /// La clé que la première connexion a prouvée : les manifestes du contenu se vérifient contre elle.
    server_key: PublicKey,
    /// La raison d'une fermeture décidée ici (un contenu refusé) : celle que la couche lira.
    locale_reason: Mutex<Option<String>>,
    /// Appelé quand quelque chose arrive pour la couche (`Transport::at_wake`) :
    /// `macca-net` dort jusque-là.
    wake: OnceLock<Wake>,
    /// La suite des messages fiables, dans les deux sens.
    sequence: Sequence,
    /// Le jeton de reprise en cours (changé à chaque reprise), et le temps que le serveur garde la session.
    token: Mutex<Token>,
    resume_delay: Mutex<Duration>,
    /// La connexion est rendue à qui l'a demandée : une connexion perdue se reprend désormais.
    established: AtomicBool,
    /// Le joueur quitte : plus de reprise.
    finished: AtomicBool,
    /// Depuis quand la connexion est perdue et se reprend ; `None` : elle est là.
    wait: Mutex<Option<Instant>>,
    resumes: AtomicU64,
    /// Le dernier compte des paquets reçus, et quand il a bougé ([`Monitor::silence`]).
    silence: Mutex<(u64, Instant)>,
    /// Le crédit commun des scripts et des poses vers le serveur.
    credit: Credit,
    /// Les lots de poses arrivés du serveur, en attente de `macca-net`.
    arrivals: Mutex<Arrivals>,
    fast: FastLaneCounters,
    /// Les lots de voix arrivés du serveur.
    voices: crate::voice::Inbox,
}

/// Une connexion de la session : son numéro (un de plus à chaque reprise), la connexion QUIC, et les tâches qui
/// écrivent et lisent son flux des scripts (la reprise attend qu'elles aient fini avant de compter ce qui est reçu).
struct ClientLink {
    number: u64,
    connection: quinn::Connection,
    tasks: Vec<tokio::task::JoinHandle<()>>,
}

/// Ce qui arrive du serveur pour la couche.
enum Arrive {
    Message(Message),
    /// La marque du contenu : ce qui suit demande le contenu de ce numéro, ou un plus récent.
    Content(u64),
}

struct ClientIncoming {
    queue: VecDeque<(Arrive, usize)>,
    bytes: usize,
    pending: crate::stop::Pending,
    /// Le serveur a renvoyé le joueur (ou la connexion est tombée) : la couche le sait déjà.
    kicked: bool,
}

impl ClientShared {
    fn room(&self, e: &ClientIncoming, weight: usize) -> bool {
        e.queue.is_empty() || (e.queue.len() < self.messages_queue && e.bytes + weight <= self.bytes_queue)
    }

    /// Retire une marque passée de la file, et rend sa place.
    fn pass_mark(&self, e: &mut ClientIncoming) {
        e.bytes -= e.queue.pop_front().map_or(0, |(_, weight)| weight);
        self.place.notify_one();
    }

    fn advance_stop(&self, packet: &[u8]) -> bool {
        if !self.arrivals().allow_stop(packet.len(), &self.fast) {
            return false;
        }
        let weight = crate::stop::FRAME + stream::HEADER;
        let mut e = self.input();
        if e.kicked || !self.room(&e, weight) {
            return false;
        }
        let slots = self.messages_queue.saturating_sub(e.queue.len());
        let bytes = self.bytes_queue.saturating_sub(e.bytes);
        let room = |n, size| n == 1 || (n <= slots && size <= bytes);
        let Some(preview) = e.pending.accept(packet, &self.limits, self.sequence.received_count(), room) else { return false };
        if let Some(response) = preview.clock {
            e.queue.push_back((Arrive::Message(response), preview.clock_weight));
            e.bytes += preview.clock_weight;
            self.fast.clocks_advanced.fetch_add(1, Relaxed);
        }
        self.fast.stops_advanced.fetch_add(preview.stops.len() as u64, Relaxed);
        for stop in preview.stops {
            e.queue.push_back((Arrive::Message(stop), weight));
            e.bytes += weight;
        }
        true
    }

    fn input(&self) -> MutexGuard<'_, ClientIncoming> {
        self.input.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn link(&self) -> MutexGuard<'_, ClientLink> {
        self.link.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn wait(&self) -> MutexGuard<'_, Option<Instant>> {
        self.wait.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn arrivals(&self) -> MutexGuard<'_, Arrivals> {
        self.arrivals.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// La connexion qui porte la session en ce moment.
    pub(crate) fn connection(&self) -> quinn::Connection {
        self.link().connection.clone()
    }

    /// Quelque chose est arrivé pour la couche (un message, un contenu prêt, la fin) : qui l'attend est réveillé.
    pub(crate) fn wake(&self) {
        if let Some(r) = self.wake.get() {
            r();
        }
    }

    /// Ferme cette connexion d'ici, sans reprise, avec ce code et cette raison (la première dite reste) : un contenu
    /// refusé, un serveur hors du protocole. Une connexion déjà fermée garde sa raison.
    pub(crate) fn close_here(&self, connection: &quinn::Connection, closing: Closing, reason: &str) {
        if connection.close_reason().is_some() {
            return;
        }
        self.locale_reason.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(|| reason.to_owned());
        connection.close(VarInt::from_u32(closing.code()), stream::short_reason(reason));
    }

    /// Le numéro du dernier contenu prêt (0 : aucun).
    fn ready_content(&self) -> u64 {
        self.content.as_ref().and_then(|c| c.ready.borrow().as_ref().map(|p| p.number)).unwrap_or(0)
    }

    /// La session est finie : la couche l'apprend (une expulsion, si le serveur ne l'a pas dite), et plus rien ne part.
    fn finish(&self, closing: Option<Closing>, reason: String) {
        tracing::info!("réseau : connexion au serveur fermée ({reason})");
        *self.wait() = None;
        *self.closing.lock().unwrap_or_else(|e| e.into_inner()) = Some((closing, reason.clone()));
        self.output.finish(End { closing: Closing::End, reason: reason.clone(), clear: false });
        let mut e = self.input();
        if !e.kicked && closing != Some(Closing::End) {
            e.kicked = true;
            let reason = match closing {
                Some(Closing::Kick | Closing::Stop) => reason,
                _ => format!("connection lost: {reason}"),
            };
            let weight = reason.len();
            e.queue.push_back((Arrive::Message(Message::Kick { reason }), weight));
            e.bytes += weight;
        }
        drop(e);
        self.place.notify_one();
        self.wake();
    }
}

impl ClientEndpoint {
    /// Se connecte à un serveur : la poignée de main TLS (sa clé passe par `verification`), puis celle de Macca, en
    /// `settings.handle_delay` au plus. Rend la raison d'un refus. Le joueur a ses propres ressources.
    pub fn connect(address: SocketAddr, verification: Verification, settings: Settings) -> Result<ClientEndpoint, String> {
        let endpoint = ClientEndpoint::connect_with(address, verification, settings, stream::bonjour())?;
        endpoint.shared.established.store(true, SeqCst);
        Ok(endpoint)
    }

    /// Se connecte et prend ses ressources au serveur, gardées chiffrées dans `reserve` ; rend la main une fois le
    /// premier contenu prêt, avec le catalogue de la couche. Échoue sans progrès pendant `settings.content_delay`.
    pub fn connect_with_reserve(
        address: SocketAddr,
        verification: Verification,
        settings: Settings,
        reserve: Reserve,
    ) -> Result<(ClientEndpoint, Arc<Catalog>), String> {
        ClientEndpoint::connect_with_reserve_tracked(address, verification, settings, reserve, Arc::default())
    }

    /// La même, avec `tracked`, où lire d'un autre fil où en est le téléchargement
    /// (l'écran de chargement du jeu).
    pub fn connect_with_reserve_tracked(
        address: SocketAddr,
        verification: Verification,
        settings: Settings,
        reserve: Reserve,
        tracked: Arc<Tracked>,
    ) -> Result<(ClientEndpoint, Arc<Catalog>), String> {
        let opening = Opening { hello: stream::bonjour_with(stream::CONTENT_OPTION), seat: None };
        ClientEndpoint::with_content(address, verification, settings, opening, (reserve, tracked))
    }

    /// La même, à la place que le lanceur tenait pour ce joueur. [`crate::SEAT_GONE`] : elle n'est plus gardée.
    pub fn take_seat(
        address: SocketAddr,
        verification: Verification,
        settings: Settings,
        reserve: Reserve,
        tracked: Arc<Tracked>,
        seat: (Seat, Arc<PlayerKey>),
    ) -> Result<(ClientEndpoint, Arc<Catalog>), String> {
        let opening = Opening { hello: stream::bonjour_with(stream::CONTENT_OPTION | stream::SEAT_OPTION), seat: Some(seat) };
        ClientEndpoint::with_content(address, verification, settings, opening, (reserve, tracked))
    }

    /// Attend à l'entrée, le jeu fermé : ni fichiers, ni monde, seulement ce que le serveur dit à qui patiente. Son tour venu, le jeu prend sa place ([`ClientEndpoint::seat`]).
    pub fn wait_without_game(address: SocketAddr, verification: Verification, settings: Settings) -> Result<ClientEndpoint, String> {
        let endpoint = ClientEndpoint::connect_with(address, verification, settings, stream::bonjour_with(stream::WAIT_OPTION))?;
        endpoint.shared.established.store(true, SeqCst);
        Ok(endpoint)
    }

    /// Sa place chez le serveur en ce moment : le jeton change à chaque reprise.
    pub fn seat(&self) -> Seat {
        Seat { player: self.shared.player, token: self.shared.token.lock().unwrap_or_else(|e| e.into_inner()).clone() }
    }

    fn with_content(
        address: SocketAddr,
        verification: Verification,
        settings: Settings,
        opening: Opening,
        content: (Reserve, Arc<Tracked>),
    ) -> Result<(ClientEndpoint, Arc<Catalog>), String> {
        let mut endpoint = ClientEndpoint::open(address, verification, settings, opening, Some(content))?;
        // Coupé pendant que ses fichiers descendent, il reprend comme en partie : ce qui est arrivé reste, et la place qu'il tenait dans une file aussi.
        endpoint.shared.established.store(true, SeqCst);
        match endpoint.content_first() {
            Ok(catalog) => Ok((endpoint, catalog)),
            Err(reason) => {
                endpoint.close(&reason);
                Err(reason)
            }
        }
    }

    /// La même, avec ce bonjour (les essais y mettent d'autres versions).
    pub(crate) fn connect_with(
        address: SocketAddr,
        verification: Verification,
        settings: Settings,
        bonjour: Vec<u8>,
    ) -> Result<ClientEndpoint, String> {
        ClientEndpoint::open(address, verification, settings, Opening { hello: bonjour, seat: None }, None)
    }

    fn open(
        address: SocketAddr,
        verification: Verification,
        settings: Settings,
        opening: Opening,
        reserve: Option<(Reserve, Arc<Tracked>)>,
    ) -> Result<ClientEndpoint, String> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .thread_name("macca-network")
            .enable_all()
            .build()
            .map_err(|e| format!("cannot start the network thread: {e}"))?;
        let checker = Arc::new(Checker::new(verification));
        let refusal = checker.refusal.clone();
        let presented = checker.presented.clone();
        let quic = quinn::crypto::rustls::QuicClientConfig::try_from(checker.clone().config_tls(crate::agreement::protocols("client"))?)
            .map_err(|e| format!("TLS: {e}"))?;
        let mut config = quinn::ClientConfig::new(Arc::new(quic));
        config.transport_config(Arc::new(crate::server::transport(&settings, 0)?));
        let (point, local) = point_client(&runtime, address)?;
        // (Le délai se crée dans le runtime : son minuteur en a besoin.)
        let delay = settings.handle_delay;
        let with_content = reserve.is_some();
        let handle = runtime.block_on(async {
            tokio::time::timeout(delay, connect(&point, config.clone(), address, opening, &settings.announces, &presented, with_content)).await
        });
        let (connection, welcome, control, scripts, files) = match handle {
            Ok(Ok(done)) => done,
            Ok(Err(e)) => {
                let refusal = refusal.lock().unwrap_or_else(|e| e.into_inner()).take();
                return Err(refusal.map_or(e, |r| format!("server key refused: {r}")));
            }
            Err(_) => return Err(format!("the server at {address} did not answer in time")),
        };
        // La clé que TLS a prouvée (le serveur tient sa clé privée) et que la vérification a acceptée : les manifestes
        // du contenu se vérifient contre elle.
        let server_key = (*presented.lock().unwrap_or_else(|e| e.into_inner()))
            .ok_or_else(|| "the server presented no key".to_owned())?;
        let content = reserve.map(|(r, tracked)| Arc::new(ClientContent::new(r, settings.content_delay, tracked)));
        let received_watch = content.as_ref().map(|_| watch::channel(None).0);
        let player = welcome.player;
        let shared = Arc::new(ClientShared {
            player,
            server: address,
            local,
            point,
            config,
            checker,
            link: Mutex::new(ClientLink { number: 1, connection: connection.clone(), tasks: Vec::new() }),
            limits: settings.limits,
            announces: settings.announces,
            messages_queue: settings.messages_queue,
            bytes_queue: settings.bytes_queue,
            output: OutgoingQueue::new(settings.messages_queue, settings.bytes_queue),
            input: Mutex::new(ClientIncoming { queue: VecDeque::new(), bytes: 0, pending: Default::default(), kicked: false }),
            place: Notify::new(),
            counters: Counters::default(),
            closing: Mutex::new(None),
            content,
            received_watch,
            server_key,
            locale_reason: Mutex::new(None),
            wake: OnceLock::new(),
            sequence: Sequence::new(settings.messages_queue, settings.bytes_queue),
            token: Mutex::new(welcome.token),
            resume_delay: Mutex::new(Duration::from_millis(u64::from(welcome.ms_delay))),
            established: AtomicBool::new(false),
            finished: AtomicBool::new(false),
            wait: Mutex::new(None),
            resumes: AtomicU64::new(0),
            silence: Mutex::new((0, Instant::now())),
            credit: Credit::new(settings.bytes_per_second, settings.burst),
            arrivals: Mutex::new(Arrivals::new(settings.bytes_per_second, fast_lane::PLAYER_QUEUE)),
            fast: FastLaneCounters::default(),
            voices: Default::default(),
        });
        {
            let _in = runtime.enter();
            start_link(&shared, connection, control, scripts, files, Vec::new());
        }
        tracing::info!("réseau : connecté à {address}, joueur {player}");
        Ok(ClientEndpoint { shared, runtime: Some(runtime), applied: 0, locked: None })
    }

    /// Attend le premier contenu prêt (la connexion qui prend ses ressources au serveur) : son catalogue.
    fn content_first(&mut self) -> Result<Arc<Catalog>, String> {
        let p = self.shared.clone();
        let Some(content) = p.content.clone() else { return Err("no resources requested from the server".to_owned()) };
        let Some(runtime) = &self.runtime else { return Err("the connection is closed".to_owned()) };
        let ready = runtime.block_on(async {
            let mut ready = content.ready.subscribe();
            loop {
                if let Some(ready) = ready.borrow_and_update().clone() {
                    return Ok(ready);
                }
                // Une connexion perdue se reprend ; seule la fin de la session arrête tout.
                if let Some((_, reason)) = p.closing.lock().unwrap_or_else(|e| e.into_inner()).clone() {
                    return Err(reason);
                }
                tokio::select! {
                    change = ready.changed() => {
                        if change.is_err() {
                            return Err("the resources could not be received".to_owned());
                        }
                    }
                    () = tokio::time::sleep(Duration::from_millis(100)) => {
                        // Coupé, rien ne descend : la reprise a son propre délai, celui des fichiers repart après elle.
                        if p.wait().is_some() {
                            content.advance();
                        } else if content.still() > content.delay {
                            return Err(format!(
                                "the resources from the server did not progress for {} s",
                                content.delay.as_secs()
                            ));
                        }
                    }
                }
            }
        })?;
        self.applied = ready.number;
        self.locked = Some(ready.source);
        Ok(ready.catalog)
    }

    /// Un morceau des clés, venu avec l'accueil ; avec le dernier, le catalogue de tout ce que le serveur envoie.
    fn unlock(&mut self, piece: &[u8]) -> Option<Arc<Catalog>> {
        let source = self.locked.clone()?;
        match source.unlock(piece) {
            Ok(true) => {
                self.locked = None;
                Some(Arc::new(Catalog::from_memory(source)))
            }
            Ok(false) => None,
            Err(e) => {
                self.shared.close_here(&self.shared.connection(), Closing::Protocol, &format!("the session keys were refused: {e}"));
                None
            }
        }
    }

    /// Le numéro de ce joueur chez le serveur.
    pub fn player(&self) -> u32 {
        self.shared.player
    }

    /// La preuve d'identité du joueur pour ce serveur et la connexion en cours, à joindre aux identifiants du message
    /// d'arrivée ([`player_identity`]). `None` si TLS refuse l'export de clé.
    pub fn identity_proof(&self, key: &PlayerKey) -> Option<String> {
        let binding = player_identity::binding(&self.shared.connection(), player_identity::PLAY)?;
        Some(key.proof(self.shared.server_key.bytes(), &binding))
    }

    #[cfg(test)]
    pub(crate) fn connection_now(&self) -> quinn::Connection {
        self.shared.connection()
    }

    pub fn monitor(&self) -> Monitor {
        Monitor(self.shared.clone())
    }

    /// Pour `macca-net`, de n'importe quel fil ; rien n'y attend.
    pub fn fast_lane(&self) -> PlayerLane {
        PlayerLane(self.shared.clone())
    }

    pub fn voices(&self) -> PlayerVoices {
        PlayerVoices(self.shared.clone())
    }

    /// Quitte le serveur : ce qui attend part d'abord (2 s au plus), puis la connexion se ferme avec cette raison.
    /// Pendant une reprise, rien ne part : le serveur verra le départ à la fin de son délai.
    pub fn close(&mut self, reason: &str) {
        let Some(runtime) = self.runtime.take() else { return };
        let p = self.shared.clone();
        p.finished.store(true, SeqCst);
        // Le départ part en message fiable, derrière ce qui attend : QUIC le renvoie s'il se perd, alors que la
        // fermeture de la connexion n'est qu'un paquet (perdu, le serveur ne verrait qu'une expiration).
        if let Ok(frame) = stream::frame_message(&Message::Departure { reason: reason.to_owned() }, &p.limits) {
            let _ = p.output.push(frame);
        }
        p.output.finish(End { closing: Closing::End, reason: reason.to_owned(), clear: true });
        let in_resume = p.wait().is_some();
        if tokio::runtime::Handle::try_current().is_err() {
            let reason = reason.to_owned();
            runtime.block_on(async move {
                if !in_resume {
                    let connection = p.connection();
                    let _ = tokio::time::timeout(DELAY_CLOSING, connection.closed()).await;
                }
                p.connection().close(VarInt::from_u32(Closing::End.code()), stream::short_reason(&reason));
                let _ = tokio::time::timeout(Duration::from_millis(500), p.point.wait_idle()).await;
            });
        } else {
            p.connection().close(VarInt::from_u32(Closing::End.code()), stream::short_reason(reason));
        }
        runtime.shutdown_timeout(Duration::from_millis(100));
    }
}

impl Drop for ClientEndpoint {
    fn drop(&mut self) {
        self.close(macca_resources::transport::EXITING);
    }
}

impl Monitor {
    #[cfg(test)]
    pub(crate) fn datagram_space(&self) -> usize {
        self.0.connection().datagram_send_buffer_space()
    }

    #[cfg(test)]
    pub(crate) fn postpone_next_ack(&self) -> Arc<AtomicBool> {
        self.0.sequence.postpone_next_ack()
    }

    pub fn player(&self) -> u32 {
        self.0.player
    }

    /// L'adresse du serveur.
    pub fn server(&self) -> SocketAddr {
        self.0.server
    }

    /// L'adresse de la prise de ce joueur (celle que le serveur voit, sans relais).
    pub fn locale_address(&self) -> SocketAddr {
        self.0.local
    }

    /// Comment la session s'est finie : `None` tant qu'elle vit (pendant une reprise aussi).
    pub fn closing(&self) -> Option<(Option<Closing>, String)> {
        self.0.closing.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Le numéro du dernier contenu prêt (tous ses fichiers reçus et vérifiés) ; 0 : aucun.
    pub fn content(&self) -> u64 {
        self.0.counters.content.load(Relaxed)
    }

    /// Depuis combien de temps la connexion est perdue et se reprend ; `None` :
    /// elle est là (ou la session est finie).
    pub fn in_resume(&self) -> Option<Duration> {
        self.0.wait().map(|from| from.elapsed())
    }

    /// Depuis combien de temps rien n'est arrivé du serveur (pas un paquet) : un signe de vie passe chaque seconde
    /// quand tout va bien. Mesuré à chaque appel : à appeler souvent (`macca-net` le fait à chaque tour).
    pub fn silence(&self) -> Duration {
        let n = self.0.connection().stats().udp_rx.datagrams;
        let mut s = self.0.silence.lock().unwrap_or_else(|e| e.into_inner());
        if n != s.0 {
            *s = (n, Instant::now());
        }
        s.1.elapsed()
    }

    /// Les reprises faites depuis la connexion.
    pub fn resumes(&self) -> u64 {
        self.0.resumes.load(Relaxed)
    }

    pub fn measures(&self) -> Measures {
        let p = &self.0;
        let mut m = Measures {
            player: p.player,
            address: Some(p.server),
            outgoing_queue: p.output.bytes(),
            incoming_queue: p.input().bytes,
            resumes: p.resumes.load(Relaxed),
            in_resume: self.in_resume(),
            fast_lane: p.fast.stats(),
            ..Measures::default()
        };
        p.counters.measures(&p.connection(), &mut m);
        m
    }
}

/// Les lots de poses vers le serveur et ceux du serveur ; rien n'y attend.
#[derive(Clone)]
pub struct PlayerLane(Arc<ClientShared>);

impl PlayerLane {
    /// Tout ou rien ; [`SendError::Credit`] pendant une reprise, [`SendError::Unknown`] la session finie.
    pub fn send(&self, batch: &[u8]) -> Result<(), SendError> {
        let p = &self.0;
        if p.closing.lock().unwrap_or_else(|e| e.into_inner()).is_some() {
            return Err(SendError::Unknown);
        }
        if p.wait().is_some() {
            p.fast.refused_credit.fetch_add(1, Relaxed);
            return Err(SendError::Credit);
        }
        fast_lane::send(&p.connection(), &p.credit, &p.fast, batch)
    }

    /// Le genre retiré ; à lire par `macca_sync::read_batch`.
    pub fn receive(&self) -> Option<Vec<u8>> {
        self.0.arrivals().take()
    }

    /// Octets que la voie rapide peut encore envoyer ; 0 pendant une reprise.
    pub fn credit(&self) -> usize {
        if self.0.wait().is_some() { 0 } else { self.0.credit.fast_available() }
    }

    /// Le plus grand lot qui tient dans un datagramme ; le chemin peut le baisser sous `BATCH_MAX`.
    pub fn batch_max(&self) -> usize {
        fast_lane::batch_max(&self.0.connection())
    }

    pub fn stats(&self) -> FastLaneStats {
        self.0.fast.stats()
    }
}

/// Les voix d'un joueur : la sienne vers le serveur, celles des autres.
#[derive(Clone)]
pub struct PlayerVoices(Arc<ClientShared>);

impl PlayerVoices {
    /// Le lot suivant (`macca_voice::packet::heard`).
    pub fn receive(&self) -> Option<Vec<u8>> {
        self.0.voices.take().map(|v| v.1)
    }

    /// Une trame de son micro. Faux : rien n'est parti, elle est perdue.
    pub fn send(&self, frame: &[u8]) -> bool {
        let p = &self.0;
        p.closing.lock().unwrap_or_else(|e| e.into_inner()).is_none() && p.wait().is_none() && crate::voice::send(&p.connection(), &p.credit, frame)
    }
}

/// Les clés que le serveur donne avec l'accueil.
fn is_keys(m: &Message) -> bool {
    matches!(m, Message::Event { name, .. } if &**name == KEYS_EVENT)
}

impl Transport for ClientEndpoint {
    fn send(&mut self, target: Target, message: Message) -> Result<(), String> {
        if target != Target::Server {
            return Err(format!("a client can only send to the server, got {target:?}"));
        }
        if !frame::allowed(&message, Direction::ToServer) {
            return Err(format!("this message cannot be sent to the server: {message:?}"));
        }
        let frame = stream::frame_message(&message, &self.shared.limits).map_err(|e| format!("message too large: {e}"))?;
        match self.shared.output.push(frame) {
            Ok(()) => Ok(()),
            Err(QueueRefusal::Full) => Err("the outgoing queue to the server is full: message dropped".to_owned()),
            Err(QueueRefusal::Closed) => Err("the connection to the server is closed".to_owned()),
        }
    }

    fn receive(&mut self) -> Option<(Origin, Message)> {
        let mut e = self.shared.input();
        loop {
            match e.queue.front() {
                None => return None,
                Some((Arrive::Content(n), _)) if *n <= self.applied => self.shared.pass_mark(&mut e),
                // Le contenu de la marque n'est pas pris : rien de ce qui suit ne passe. Sauf si la connexion est
                // perdue : seule l'expulsion passe alors, et rien de ce qui était derrière la marque.
                Some((Arrive::Content(_), _)) => {
                    if !e.kicked {
                        return None;
                    }
                    while let Some((arrive, _)) = e.queue.pop_front() {
                        if let Arrive::Message(m @ Message::Kick { .. }) = arrive {
                            e.queue.clear();
                            e.bytes = 0;
                            drop(e);
                            self.shared.place.notify_one();
                            return Some((Origin::Server, m));
                        }
                    }
                    return None;
                }
                // [`Transport::catalog`] les prend, avant tout ce qui les suit.
                Some((Arrive::Message(m), _)) if is_keys(m) => return None,
                Some((Arrive::Message(_), _)) => {
                    let Some((Arrive::Message(message), weight)) = e.queue.pop_front() else { return None };
                    e.bytes -= weight;
                    drop(e);
                    self.shared.place.notify_one();
                    return Some((Origin::Server, message));
                }
            }
        }
    }

    /// `wake` est appelé, de n'importe quel fil, quand un message ou un contenu
    /// prêt arrive pour la couche, et quand la connexion tombe (`macca-net` dort jusque-là). Le premier posé reste.
    fn at_wake(&mut self, wake: Wake) {
        let _ = self.shared.wake.set(wake);
    }

    /// Ce qui est en tête de la file et change ce que la couche peut lire : une marque, dont le contenu est prêt ; les clés venues avec l'accueil. La couche prend le
    /// catalogue rendu avant le message suivant.
    fn catalog(&mut self) -> Option<Arc<Catalog>> {
        let content = self.shared.content.clone()?;
        let mut new = None;
        loop {
            let mut e = self.shared.input();
            match e.queue.front() {
                Some((Arrive::Content(n), _)) => {
                    let n = *n;
                    if n > self.applied {
                        let Some(ready) = content.ready.borrow().clone().filter(|r| r.number >= n) else { return new };
                        self.applied = ready.number;
                        new = Some(ready.catalog);
                    }
                    self.shared.pass_mark(&mut e);
                }
                Some((Arrive::Message(m), _)) if is_keys(m) => {
                    let Some((Arrive::Message(Message::Event { payload, .. }), weight)) = e.queue.pop_front() else { return new };
                    e.bytes -= weight;
                    drop(e);
                    self.shared.place.notify_one();
                    // Lire et relire tous les manifestes des ressources prend du temps : la file reste ouverte au réseau.
                    new = self.unlock(&payload).or(new);
                }
                _ => return new,
            }
        }
    }
}

type Stream = (SendStream, RecvStream);

/// Le point QUIC du joueur : sur ce PC, la prise reste sur la boucle locale ; vers un autre, sur toutes les adresses
/// (en sortie seulement). Rend aussi l'adresse de la prise.
fn point_client(runtime: &tokio::runtime::Runtime, address: SocketAddr) -> Result<(quinn::Endpoint, SocketAddr), String> {
    let ip = match (address.ip().is_loopback(), address.ip()) {
        (true, IpAddr::V4(_)) => IpAddr::V4(Ipv4Addr::LOCALHOST),
        (true, IpAddr::V6(_)) => IpAddr::V6(Ipv6Addr::LOCALHOST),
        (false, IpAddr::V4(_)) => IpAddr::V4(Ipv4Addr::UNSPECIFIED),
        (false, IpAddr::V6(_)) => IpAddr::V6(Ipv6Addr::UNSPECIFIED),
    };
    let socket = std::net::UdpSocket::bind(SocketAddr::new(ip, 0)).map_err(|e| format!("network: {e}"))?;
    let point = {
        let _in = runtime.enter();
        quinn::Endpoint::new(quinn::EndpointConfig::default(), None, socket, Arc::new(quinn::TokioRuntime))
            .map_err(|e| format!("network: {e}"))?
    };
    let local = point.local_addr().map_err(|e| format!("network: {e}"))?;
    Ok((point, local))
}

async fn connect(
    point: &quinn::Endpoint,
    config: quinn::ClientConfig,
    address: SocketAddr,
    opening: Opening,
    ours: &Announcement,
    presented: &Mutex<Option<PublicKey>>,
    with_content: bool,
) -> Result<(quinn::Connection, stream::Welcome, Stream, Stream, Option<Stream>), String> {
    let connection = point
        .connect_with(config, address, crate::TLS_NAME)
        .map_err(|e| format!("cannot connect to {address}: {e}"))?
        .await
        .map_err(|e| stream::reason_of(&e).1)?;
    let reason = |e: StreamReadError| match e {
        StreamReadError::Cut(reason) => reason,
        StreamReadError::End => "the server ended the handshake".to_owned(),
        StreamReadError::Protocol(e) => format!("handshake: {e}"),
    };
    let (mut send, mut reception) = connection.open_bi().await.map_err(|e| stream::reason_of(&e).1)?;
    let announced = agreement::negotiated(&connection);
    send.write_all(&agreement::opening(announced, opening.hello, ours)).await.map_err(|e| e.to_string())?;
    if let Some((Seat { player, token }, key)) = opening.seat {
        let server = (*presented.lock().unwrap_or_else(|e| e.into_inner())).ok_or("the server presented no key")?;
        let binding = player_identity::binding(&connection, player_identity::PLAY).ok_or("this connection cannot carry a proof of identity")?;
        let mut wrap_frame = stream::seat(&stream::SeatRequest { player, token, proof: key.proof(server.bytes(), &binding) });
        let written = send.write_all(&wrap_frame).await;
        macca_resources::source::erase(&mut wrap_frame);
        written.map_err(|e| e.to_string())?;
    }
    if announced {
        agreement::agree(&Announcement::receive(&mut reception).await.map_err(reason)?, ours)?;
    }
    let mut buffer = Vec::new();
    stream::read(&mut reception, &mut buffer, stream::MAX_HANDLE).await.map_err(reason)?;
    let welcome = stream::read_welcome(&buffer);
    macca_resources::source::erase(&mut buffer);
    let welcome = welcome?;
    let (mut scripts_send, reception_scripts) = connection.open_bi().await.map_err(|e| stream::reason_of(&e).1)?;
    scripts_send.write_all(&[stream::SCRIPTS_STREAM]).await.map_err(|e| e.to_string())?;
    let files = if with_content {
        let (mut requests, responses) = connection.open_bi().await.map_err(|e| stream::reason_of(&e).1)?;
        requests.write_all(&[stream::FILES_STREAM]).await.map_err(|e| e.to_string())?;
        Some((requests, responses))
    } else {
        None
    };
    Ok((connection, welcome, (send, reception), (scripts_send, reception_scripts), files))
}

/// Lance les tâches d'une connexion de la session : son écrivain (qui renvoie d'abord `resend`) et son lecteur
/// (gardés dans le lien), la réception du contenu, et la veille qui voit la connexion tomber. Dans le runtime du bout.
fn start_link(
    p: &Arc<ClientShared>,
    connection: quinn::Connection,
    control: Stream,
    scripts: Stream,
    files: Option<Stream>,
    resend: Vec<crate::broadcast::Frame>,
) {
    let number = p.link().number;
    let writer = tokio::spawn(write(p.clone(), connection.clone(), scripts.0, resend));
    let reader = tokio::spawn(read(p.clone(), connection.clone(), scripts.1));
    let datagrams = tokio::spawn(read_datagrams(p.clone(), number, connection.clone()));
    {
        let mut link = p.link();
        if link.number == number {
            link.tasks.extend([writer, reader, datagrams]);
        }
    }
    let (send_control, reception_control) = control;
    match (&p.content, &p.received_watch, files) {
        (Some(c), Some(received_watch), Some(files)) => {
            tokio::spawn(reception::read_control(p.clone(), c.clone(), connection.clone(), reception_control, received_watch.clone()));
            let tracked = received_watch.subscribe();
            tokio::spawn(reception::hold(p.clone(), c.clone(), p.server_key, tracked, files, connection.clone()));
            tokio::spawn(watch(p.clone(), number, connection, (send_control, None)));
        }
        _ => {
            tokio::spawn(watch(p.clone(), number, connection, (send_control, Some(reception_control))));
        }
    }
}

/// L'écrivain d'une connexion : d'abord ce que le serveur n'a pas reçu, puis la file sortante au rythme du budget ;
/// chaque trame est gardée jusqu'à son accusé. La connexion tombée, il s'arrête sans toucher à la file.
async fn write(p: Arc<ClientShared>, connection: quinn::Connection, mut scripts_stream: SendStream, resend: Vec<crate::broadcast::Frame>) {
    let credit = &p.credit;
    // D'abord un accusé de ce qui est reçu : le serveur sait ainsi, après une reprise, que le joueur a son nouveau jeton.
    if stream::write(&mut scripts_stream, &stream::ack(p.sequence.initial_ack()), credit).await.is_err() {
        return;
    }
    for frame in resend {
        if stream::write(&mut scripts_stream, frame.original(), credit).await.is_err() {
            return;
        }
        p.counters.sent(frame.len());
    }
    let closed = connection.closed();
    tokio::pin!(closed);
    let timer = tokio::time::sleep(Duration::ZERO);
    tokio::pin!(timer);
    let mut planned_ack = false;
    let end = loop {
        let place = p.sequence.has_room();
        tokio::select! {
            biased;
            _ = &mut closed => return,
            () = &mut timer, if planned_ack => {
                planned_ack = false;
                if let Some(n) = p.sequence.ack_to_send()
                    && stream::write(&mut scripts_stream, &stream::ack(n), credit).await.is_err()
                {
                    return;
                }
            }
            () = p.sequence.ack_signal.notified(), if !planned_ack => {
                planned_ack = true;
                timer.as_mut().reset(tokio::time::Instant::now() + p.sequence.ack_delay());
            }
            outgoing = p.output.next(), if place => match outgoing {
                Ok(OutgoingItem::Frame(frame)) => {
                    let frame = frame.original();
                    p.sequence.note(frame.clone());
                    if stream::write(&mut scripts_stream, frame, credit).await.is_err() {
                        return;
                    }
                    p.counters.sent(frame.len());
                }
                // (Le joueur ne pose jamais de marque.)
                Ok(OutgoingItem::Content(_) | OutgoingItem::Keys) => {}
                Err(end) => break end,
            },
            () = p.sequence.freed.notified(), if !place => {}
        }
    };
    if end.clear {
        let _ = scripts_stream.finish();
        let _ = tokio::time::timeout(DELAY_CLOSING, scripts_stream.stopped()).await;
    }
    connection.close(VarInt::from_u32(end.closing.code()), stream::short_reason(&end.reason));
}

/// Le lecteur : les trames du serveur, décodées et posées dans la file entrante, qui attend d'avoir de la place (un
/// joueur qui ne lit plus freine le serveur). Un accusé du serveur libère la mémoire de l'écrivain.
async fn read(p: Arc<ClientShared>, connection: quinn::Connection, mut scripts_stream: RecvStream) {
    let mut buffer = Vec::new();
    let compressed_events = crate::broadcast::negotiated(&connection);
    loop {
        match stream::read(&mut scripts_stream, &mut buffer, p.limits.max_frame).await {
            Ok(()) => {}
            Err(StreamReadError::End | StreamReadError::Cut(..)) => return,
            Err(StreamReadError::Protocol(e)) => {
                tracing::warn!("réseau : le serveur ne respecte pas le protocole ({e}) : connexion fermée");
                p.close_here(&connection, Closing::Protocol, &format!("protocol error: {e}"));
                return;
            }
        }
        p.counters.received(buffer.len() + stream::HEADER);
        #[cfg(debug_assertions)]
        let wire_len = buffer.len() + stream::HEADER;
        let packed = match crate::broadcast::expand(&mut buffer, compressed_events, p.limits.max_frame) {
            Ok(value) => value,
            Err(e) => {
                p.close_here(&connection, Closing::Protocol, e);
                return;
            }
        };
        let weight = buffer.len() + stream::HEADER;
        // Une trame du réseau (son premier octet à 0, jamais une version de trame) : l'accusé du serveur, ou la marque
        // du contenu, qui prend sa place dans la file comme un message, bornée de même.
        let arrive = if buffer.first() == Some(&stream::NETWORK) {
            match stream::read_network(&buffer) {
                Ok(Network::Ack(n)) => {
                    if let Err(e) = p.sequence.ack(n) {
                        tracing::warn!("réseau : accusé du serveur refusé ({e}) : connexion fermée");
                        p.close_here(&connection, Closing::Protocol, &e);
                        return;
                    }
                    continue;
                }
                Ok(Network::Mark(number)) => Arrive::Content(number),
                Err(e) => {
                    tracing::warn!("réseau : trame du réseau refusée ({e}) : connexion fermée");
                    p.close_here(&connection, Closing::Protocol, &format!("protocol error: {e}"));
                    return;
                }
            }
        } else {
            match frame::decode(&buffer, &p.limits, Direction::ToClient) {
                Ok(m) if packed && !matches!(m, Message::Event { .. }) => {
                    p.close_here(&connection, Closing::Protocol, "expected an event in a compressed broadcast");
                    return;
                }
                Ok(m) => Arrive::Message(m),
                Err(refusal) => {
                    tracing::warn!("réseau : trame refusée du serveur ({refusal}) : connexion fermée");
                    p.close_here(&connection, Closing::Protocol, &format!("protocol error: frame refused ({refusal})"));
                    return;
                }
            }
        };
        let kick = matches!(arrive, Arrive::Message(Message::Kick { .. }));
        #[cfg(debug_assertions)]
        if matches!(&arrive, Arrive::Message(Message::Event { name, .. }) if &**name == "convoy:step") {
            crate::convoy::stream("decoded", p.player, &connection, p.sequence.received_count() + 1, wire_len);
        }
        let skip = matches!(arrive, Arrive::Content(_)) && p.content.is_none();
        let mut message = Some(arrive);
        loop {
            let wait = p.place.notified();
            {
                let mut e = p.input();
                if e.kicked {
                    return;
                }
                // Test du numéro dans advance_stop et confirmation ici sous le même verrou.
                // La trame fiable peut aussi arriver par reprise de la session.
                let advanced = match e.pending.confirm(&buffer) {
                    Ok(value) => value,
                    Err(()) => {
                        drop(e);
                        p.close_here(&connection, Closing::Protocol, "protocol error: inconsistent animation stop");
                        return;
                    }
                };
                if advanced || skip {
                    p.sequence.mark_received();
                    break;
                }
                if p.room(&e, weight) {
                    e.queue.extend(message.take().map(|m| (m, weight)));
                    e.bytes += weight;
                    e.kicked = kick;
                    p.sequence.mark_received();
                    break;
                }
            }
            let lost = async {
                if !stream::resumable(&connection.closed().await) {
                    std::future::pending::<()>().await;
                }
            };
            tokio::select! {
                () = wait => {}
                // Perdue, et la file est pleine : cette trame n'est pas comptée reçue, la reprise la rendra. L'attendre ici la bloquerait : elle attend la fin de cette tâche, et la
                // file, derrière une marque, n'avance qu'avec le contenu que la reprise apporte.
                () = lost => return,
            }
        }
        p.wake();
        if kick {
            return;
        }
    }
}

/// Chaque datagramme vérifié attend `macca-net` dans une file bornée, et le réveille.
async fn read_datagrams(p: Arc<ClientShared>, number: u64, connection: quinn::Connection) {
    while let Ok(datagram) = connection.read_datagram().await {
        if p.link().number != number {
            return;
        }
        #[cfg(debug_assertions)]
        if let Some((&fast_lane::KIND_BATCH, bytes)) = datagram.split_first() {
            crate::convoy::batch("receive", p.player, &connection, bytes);
        }
        if let Some((&crate::voice::KIND_VOICE, voices)) = datagram.split_first() {
            p.voices.put(0, voices);
            p.wake();
            continue;
        }
        let kept = if matches!(datagram.first(), Some(&crate::stop::KIND | &crate::stop::GROUP)) {
            p.advance_stop(&datagram)
        } else {
            p.arrivals().deliver(&datagram, &p.fast)
        };
        if kept {
            p.wake();
        }
    }
}

/// Veille une connexion : tombée d'elle-même une fois la session établie, la reprise commence ; fermée, la session
/// finit. Elle tient le flux de contrôle ; une connexion remplacée par une reprise ne compte plus.
async fn watch(p: Arc<ClientShared>, number: u64, connection: quinn::Connection, control: (SendStream, Option<RecvStream>)) {
    let error = connection.closed().await;
    drop(control);
    if p.link().number != number {
        return;
    }
    let (closing, reason) = stream::reason_of(&error);
    // Une fermeture décidée ici (un contenu refusé) : sa raison, plutôt que « connection closed ».
    let locale = p.locale_reason.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if let Some(r) = locale {
        p.finish(Some(Closing::Protocol), r);
        return;
    }
    let delay = *p.resume_delay.lock().unwrap_or_else(|e| e.into_inner());
    if p.established.load(SeqCst) && !p.finished.load(SeqCst) && !delay.is_zero() && stream::resumable(&error) {
        *p.wait() = Some(Instant::now());
        tracing::info!("réseau : connexion au serveur perdue ({reason}) : reprise de la session, {:.0} s au plus", delay.as_secs_f64());
        p.wake();
        tokio::spawn(resume(p, reason));
        return;
    }
    p.finish(closing, reason);
}

/// Pourquoi une tentative de reprise n'a pas abouti.
enum Failure {
    /// Le serveur l'a refusée (sa session finie, un serveur qui a redémarré), ou sa clé n'est plus celle attendue :
    /// la session est finie.
    Refusal(Option<Closing>, String),
    /// Pas de réponse, ou une connexion tombée : on réessaie tant que le délai court.
    Test(String),
}

/// La reprise : les tâches de la connexion perdue finissent (son reçu est alors compté), puis une tentative par
/// demi-seconde, jusqu'à une réponse ou la fin du délai que le serveur garde la session.
async fn resume(p: Arc<ClientShared>, loss: String) {
    let tasks = std::mem::take(&mut p.link().tasks);
    for t in tasks {
        let _ = t.await;
    }
    // Les poses d'avant la coupure ne servent plus.
    p.arrivals().clear();
    let start = (*p.wait()).unwrap_or_else(Instant::now);
    let delay = *p.resume_delay.lock().unwrap_or_else(|e| e.into_inner());
    let mut tests = 0u32;
    loop {
        if p.finished.load(SeqCst) {
            return;
        }
        let rest = delay.saturating_sub(start.elapsed());
        if rest.is_zero() {
            let reason = format!("{loss}; the server did not come back within {:.0} s", delay.as_secs_f64());
            p.finish(None, reason);
            return;
        }
        tests += 1;
        match tokio::time::timeout(rest.min(MAX_TEST), attempt(&p)).await {
            Ok(Ok(())) => {
                tracing::info!(
                    "réseau : session reprise après {:.1} s ({tests} tentative(s))",
                    start.elapsed().as_secs_f64()
                );
                return;
            }
            Ok(Err(Failure::Refusal(closing, reason))) => {
                tracing::info!("réseau : la reprise est refusée ({reason})");
                p.finish(closing, reason);
                return;
            }
            Ok(Err(Failure::Test(e))) => tracing::debug!("réseau : tentative de reprise {tests} : {e}"),
            Err(_) => tracing::debug!("réseau : tentative de reprise {tests} : pas de réponse"),
        }
        tokio::time::sleep(PAUSE_BETWEEN_TESTS.min(delay.saturating_sub(start.elapsed()))).await;
    }
}

/// Une tentative de reprise qui n'aboutit pas se ferme avec le code de la reprise : lâchée telle quelle, QUIC la
/// fermerait avec le code 0, et le serveur finirait la session.
struct Tentative {
    connection: quinn::Connection,
    completed: bool,
}

impl Drop for Tentative {
    fn drop(&mut self) {
        if !self.completed {
            self.connection.close(VarInt::from_u32(Closing::Resume.code()), b"resume attempt abandoned");
        }
    }
}

/// Une tentative de reprise : une nouvelle connexion (la même clé épinglée), le bonjour de la reprise et sa demande,
/// les flux ouverts aussitôt, puis la réponse du serveur. Acceptée, la nouvelle connexion prend la place de l'autre.
async fn attempt(p: &Arc<ClientShared>) -> Result<(), Failure> {
    let test = |e: &dyn std::fmt::Display| Failure::Test(e.to_string());
    *p.checker.refusal.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let tentative = p.point.connect_with(p.config.clone(), p.server, crate::TLS_NAME).map_err(|e| test(&e))?;
    let connection = match tentative.await {
        Ok(c) => c,
        Err(e) => {
            // La clé du serveur n'est plus celle épinglée : ce n'est plus le même serveur.
            let refusal = p.checker.refusal.lock().unwrap_or_else(|e| e.into_inner()).take();
            return Err(match refusal {
                Some(r) => Failure::Refusal(Some(Closing::Resume), format!("server key refused: {r}")),
                None => test(&stream::reason_of(&e).1),
            });
        }
    };
    let mut guard = Tentative { connection: connection.clone(), completed: false };
    let with_content = p.content.is_some();
    let options = stream::RESUME_OPTION | if with_content { stream::CONTENT_OPTION } else { 0 };
    let request = stream::Resume {
        player: p.player,
        token: p.token.lock().unwrap_or_else(|e| e.into_inner()).clone(),
        received_count: p.sequence.received_count(),
        content: p.ready_content(),
    };
    let announced = agreement::negotiated(&connection);
    let open = async {
        let (mut send, reception) = connection.open_bi().await?;
        send.write_all(&agreement::opening(announced, stream::bonjour_with(options), &p.announces)).await?;
        let mut wrap_frame = stream::resume(&request);
        let written = send.write_all(&wrap_frame).await;
        macca_resources::source::erase(&mut wrap_frame);
        written?;
        let (mut send_scripts, scripts_reception) = connection.open_bi().await?;
        send_scripts.write_all(&[stream::SCRIPTS_STREAM]).await?;
        let files = if with_content {
            let (mut requests, responses) = connection.open_bi().await?;
            requests.write_all(&[stream::FILES_STREAM]).await?;
            Some((requests, responses))
        } else {
            None
        };
        Ok::<_, Box<dyn std::error::Error + Send + Sync>>(((send, reception), (send_scripts, scripts_reception), files))
    };
    let (control, scripts, files) = open.await.map_err(|e| test_or_refusal(&connection, &e.to_string()))?;
    let (send_control, mut reception_control) = control;
    if announced {
        let theirs = Announcement::receive(&mut reception_control).await.map_err(|e| test_or_refusal(&connection, &format!("{e:?}")))?;
        agreement::agree(&theirs, &p.announces).map_err(|e| Failure::Refusal(Some(Closing::Version), e))?;
    }
    let mut buffer = Vec::new();
    if let Err(e) = stream::read(&mut reception_control, &mut buffer, stream::MAX_HANDLE).await {
        return Err(test_or_refusal(&connection, &format!("{e:?}")));
    }
    let accepted = stream::read_resume_accepted(&buffer);
    macca_resources::source::erase(&mut buffer);
    let accepted = accepted.map_err(|e| Failure::Refusal(Some(Closing::Protocol), e))?;
    if accepted.player != p.player {
        return Err(Failure::Refusal(Some(Closing::Protocol), "the server resumed another player".to_owned()));
    }
    let resend = p.sequence.to_resend(accepted.received_count).map_err(|e| Failure::Refusal(Some(Closing::Protocol), e))?;
    *p.token.lock().unwrap_or_else(|e| e.into_inner()) = accepted.token;
    *p.resume_delay.lock().unwrap_or_else(|e| e.into_inner()) = Duration::from_millis(u64::from(accepted.ms_delay));
    {
        let mut link = p.link();
        link.number += 1;
        link.connection = connection.clone();
    }
    *p.wait() = None;
    p.resumes.fetch_add(1, SeqCst);
    guard.completed = true;
    start_link(p, connection, (send_control, reception_control), scripts, files, resend);
    p.wake();
    Ok(())
}

/// Une tentative qui n'a pas abouti : un refus dit par le serveur (la reprise refusée, d'autres versions, un serveur
/// qui s'arrête) finit la session ; le reste se réessaie.
fn test_or_refusal(connection: &quinn::Connection, e: &str) -> Failure {
    match connection.close_reason() {
        Some(ConnectionError::ApplicationClosed(f)) => {
            let closing = Closing::from(f.error_code.into_inner());
            let reason = String::from_utf8_lossy(&f.reason).into_owned();
            match closing {
                Some(Closing::Resume | Closing::Version | Closing::Stop | Closing::Protocol) => {
                    Failure::Refusal(closing, reason)
                }
                _ => Failure::Test(reason),
            }
        }
        _ => Failure::Test(e.to_owned()),
    }
}

/// Ce qu'une sonde a appris d'un serveur qui répond.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Probing {
    /// Les places prises.
    pub players: u32,
    /// Les places du serveur.
    pub slots: u32,
    /// La version du jeu sur laquelle il joue ; `None` : un serveur d'avant Macca 0.3.16, qui ne la dit pas.
    pub game_version: Option<String>,
    /// Les actes de sa clé, à vérifier ; vide : un serveur d'avant.
    pub succession: Vec<String>,
    /// Ceux qui attendent une place, et combien peuvent encore les rejoindre ; `None` : un serveur d'avant Macca 0.5.8.
    pub waiting: Option<(u32, u32)>,
    /// Une ressource regarde qui arrive : le lanceur peut frapper avant de démarrer le jeu ([`ClientEndpoint::wait_without_game`]).
    pub filtered: bool,
}

/// Pourquoi une sonde n'a pas eu de réponse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProbeRefusal {
    /// Le serveur répond, mais avec une autre clé que celle attendue : ce n'est pas le même serveur.
    ContentKey(String),
    /// Le serveur répond, mais ne parle pas la même version.
    Version(String),
    /// Pas de réponse (arrêté, injoignable), ou une réponse illisible.
    Mute(String),
}

/// La sonde : le serveur répond-il, avec cette clé ? Une connexion, le bonjour de la sonde et la réponse, sans place
/// ni numéro chez le serveur, en `delay` au plus. Pour le lanceur, par `macca-net.exe --probe`.
pub fn probe(address: SocketAddr, verification: Verification, delay: Duration) -> Result<Probing, ProbeRefusal> {
    probe_as(address, &Arc::new(Checker::new(verification)), delay)
}

/// La même sonde sans clé attendue : rend celle que le serveur présente, une fois la poignée de main finie, donc prouvée. Elle ne dit pas que ce
/// serveur est celui que le joueur voulait. **Pour la sonde seulement** : entrer sur un serveur demande toujours sa clé.
pub fn discover(address: SocketAddr, delay: Duration) -> Result<(PublicKey, Probing), ProbeRefusal> {
    let checker = Arc::new(Checker::new(Arc::new(|_: &PublicKey| Ok(()))));
    let answer = probe_as(address, &checker, delay)?;
    let key = *checker.presented.lock().unwrap_or_else(|e| e.into_inner());
    key.map(|key| (key, answer)).ok_or_else(|| ProbeRefusal::Mute("the server presented no key".to_owned()))
}

/// De quoi se connecter une fois sans jouer : la sonde, et le téléchargement avant d'entrer.
pub(crate) fn dialer(runtime: &tokio::runtime::Runtime, address: SocketAddr, checker: &Arc<Checker>, settings: &Settings) -> Result<(quinn::Endpoint, quinn::ClientConfig), String> {
    let tls = checker.clone().config_tls(crate::agreement::protocols("client"))?;
    let quic = quinn::crypto::rustls::QuicClientConfig::try_from(tls).map_err(|e| format!("TLS: {e}"))?;
    let mut config = quinn::ClientConfig::new(Arc::new(quic));
    config.transport_config(Arc::new(crate::server::transport(settings, 0)?));
    Ok((point_client(runtime, address)?.0, config))
}

/// Un refus de version se reconnaît à ses premiers mots, que le serveur met d'ordinaire lui-même.
fn mismatch(reason: String) -> String {
    if reason.starts_with("version mismatch") { reason } else { format!("version mismatch: {reason}") }
}

fn probe_as(address: SocketAddr, checker: &Arc<Checker>, delay: Duration) -> Result<Probing, ProbeRefusal> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| ProbeRefusal::Mute(format!("cannot start the network thread: {e}")))?;
    let refusal = checker.refusal.clone();
    let settings = Settings { handle_delay: delay, ..Settings::default() };
    let (point, config) = dialer(&runtime, address, checker, &settings).map_err(ProbeRefusal::Mute)?;
    let response = runtime.block_on(async {
        let exchange = async {
            let connection = point
                .connect_with(config, address, crate::TLS_NAME)
                .map_err(|e| format!("cannot connect to {address}: {e}"))?
                .await
                .map_err(|e| stream::reason_of(&e))
                .map_err(|(closing, reason)| match closing {
                    Some(Closing::Version) => mismatch(reason),
                    _ => reason,
                })?;
            let (mut send, mut reception) = connection.open_bi().await.map_err(|e| stream::reason_of(&e).1)?;
            let announced = agreement::negotiated(&connection);
            let hello = agreement::opening(announced, stream::bonjour_with(stream::PROBE_OPTION), &settings.announces);
            send.write_all(&hello).await.map_err(|e| e.to_string())?;
            if announced && let Ok(theirs) = Announcement::receive(&mut reception).await {
                agreement::agree(&theirs, &settings.announces)?;
            }
            let mut buffer = Vec::new();
            let read = stream::read(&mut reception, &mut buffer, stream::MAX_HANDLE).await;
            let closing = connection.close_reason().map(|e| stream::reason_of(&e));
            if let Err(e) = read {
                return Err(match closing {
                    Some((Some(Closing::Version), reason)) => mismatch(reason),
                    Some((_, reason)) => reason,
                    None => format!("{e:?}"),
                });
            }
            let (players, slots) = stream::read_response_probe(&buffer)?;
            // Le reste vient dans d'autres trames, jusqu'à la fin du flux ; un genre inconnu ne dit rien.
            let mut answer = Probing { players, slots, ..Probing::default() };
            for _ in 0..stream::PROBE_FRAMES {
                if stream::read(&mut reception, &mut buffer, stream::MAX_PROBE).await.is_err() {
                    break;
                }
                answer.game_version = answer.game_version.or_else(|| stream::read_probe_game(&buffer));
                answer.succession.extend(stream::read_probe_deed(&buffer));
                answer.waiting = answer.waiting.or_else(|| stream::read_probe_waiting(&buffer));
                answer.filtered |= stream::read_probe_filtered(&buffer);
            }
            connection.close(VarInt::from_u32(Closing::End.code()), b"probe");
            Ok(answer)
        };
        let r = tokio::time::timeout(delay, exchange).await;
        let _ = tokio::time::timeout(Duration::from_millis(200), point.wait_idle()).await;
        r
    });
    match response {
        Ok(Ok(s)) => Ok(s),
        Ok(Err(e)) => {
            if let Some(r) = refusal.lock().unwrap_or_else(|e| e.into_inner()).take() {
                Err(ProbeRefusal::ContentKey(format!("server key refused: {r}")))
            } else if e.starts_with("version mismatch") {
                Err(ProbeRefusal::Version(e))
            } else {
                Err(ProbeRefusal::Mute(e))
            }
        }
        Err(_) => Err(ProbeRefusal::Mute(format!("the server at {address} did not answer in time"))),
    }
}
