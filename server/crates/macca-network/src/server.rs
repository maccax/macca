//! Le bout du serveur : il sert les joueurs à tour de rôle, chacun avec ses files et son budget. La `source` et les
//! identifiants viennent de ce que la connexion prouve, jamais du joueur. La diffusion se fait hors du fil des scripts,
//! et une connexion perdue n'est pas un départ : la session attend son joueur [`Settings::resume_delay`].

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, Weak};
use std::time::{Duration, Instant};

use macca_content::{Hash, Preparation};
use macca_resources::frame::{self, Direction, Limits};
use macca_resources::transport::{ALREADY_HERE, KEYS_EVENT, Target, Message, Origin, REPLACED, Wake, SERVER_SOURCE, Transport};
use macca_sync::{BATCH_MAX, SendError, FastLane};
use quinn::{ReadExactError, RecvStream, SendStream, VarInt};
use tokio::sync::Notify;

use crate::agreement::{self, Announcement};
use crate::attempts::{Attempts, Verdict as Attempt};
use crate::content::{self, ServerContent};
use crate::credit::Credit;
use crate::queues::{Counters, End, Moment, OutgoingQueue, QueueRefusal, Bucket, OutgoingItem};
use crate::stream::{self, StreamReadError, Network};
use crate::identity::{PublicKey, Identity};
use crate::player_identity::{self, Verdict};
use crate::fast_lane::{self, Arrivals, FastLaneCounters};
use crate::sequence::{Token, Sequence};
use crate::stop;
use crate::{Closing, Measures, Settings};

/// Le temps laissé à une expulsion pour partir avant que la connexion se ferme.
const FLUSH_DELAY: Duration = Duration::from_secs(3);
/// Un joueur s'en va : ce qu'il a dit avant se lit encore, au rythme de son budget, pendant ce temps au plus.
const LAST_WORDS: Duration = Duration::from_secs(10);

/// La priorité du flux des fichiers : sous celle du contrôle et des scripts (0), QUIC envoie d'abord les autres.
const FILES_PRIORITY: i32 = -1;

/// Les morceaux d'un objet envoyé : lus un à un sur le disque, payés un à un au budget des fichiers.
const CHUNK: usize = 256 << 10;

/// Les envois qui attendent le fil de diffusion, au plus : au-delà, le fil des scripts attend qu'il y ait de la place.
pub(crate) const PENDING_BROADCASTS: usize = 4096;

/// Un envoi à au plus tant de joueurs se fait sur place quand aucune diffusion n'attend.
const IN_PLACE: usize = 16;

/// La raison donnée au joueur dont la reprise est refusée : la même pour tous les cas (un jeton faux, périmé, d'un
/// autre joueur, une session finie), pour ne rien apprendre à qui essaie. Le jeu la reconnaît quand la place de son lanceur n'est plus gardée ([`crate::SEAT_GONE`]) : ne plus la changer.
pub const REFUSED_RESUME: &str = "the session cannot be resumed";

/// Ce que lit le lanceur qui attendait, quand le jeu a pris sa place.
const TAKEN: &str = "the game took the slot";

/// Ce que lit celui dont le jeu, admis, n'a jamais fini de charger.
const NEVER_READY: &str = "your game took too long to load, and your slot was given back";

/// Ce que lit celui qui attend dans son lanceur sans jamais dire qui il est.
const SILENT: &str = "nobody said who is waiting";

/// Ce que lit celui qui veut attendre dans son lanceur sans prouver qui il est : sa place ne pourrait passer à son jeu.
const NO_IDENTITY: &str = "waiting without the game needs a Macca identity";

/// Pourquoi finit la partie perdue d'un joueur qui revient, telle que `playerDropped` la dit.
const CAME_BACK: &str = "the player came back after losing their connection";

/// Le bout du serveur : à donner à la couche (`Server`, côté serveur) comme son transport.
pub struct ServerEndpoint {
    shared: Arc<Shared>,
    point: quinn::Endpoint,
    runtime: Option<tokio::runtime::Runtime>,
    diffusion: Option<Diffusion>,
}

/// Un envoi remis au fil de diffusion : déjà codé, à poser dans la file de chaque destinataire.
struct Send {
    target: Target,
    message: Message,
    frame: Arc<[u8]>,
    content: Option<u64>,
}

/// Le fil de diffusion et sa file.
struct Diffusion {
    sends: SyncSender<Send>,
    /// Les envois remis et pas encore posés : à zéro, un envoi peut se faire sur place sans doubler personne.
    pending: Arc<AtomicUsize>,
    thread: std::thread::JoinHandle<()>,
}

impl Diffusion {
    fn launch(shared: Arc<Shared>) -> Result<Diffusion, String> {
        let (sends, received_watch) = sync_channel(PENDING_BROADCASTS);
        let pending = Arc::new(AtomicUsize::new(0));
        let count = pending.clone();
        let thread = std::thread::Builder::new()
            .name("macca-diffusion".into())
            .spawn(move || broadcast(&shared, &received_watch, &count))
            .map_err(|e| format!("cannot start the broadcast thread: {e}"))?;
        Ok(Diffusion { sends, pending, thread })
    }
}

/// Où ce message tombe dans l'arrivée d'un joueur : l'accueil, puis tout ce que le serveur sait déjà, puis les ressources qui démarrent chez lui.
fn moment(message: &Message) -> Moment {
    match message {
        Message::Welcome { .. } => Moment::Begin,
        Message::Session { .. } | Message::Probe(_) | Message::Response { .. } | Message::Entity { .. } | Message::Convar { .. } | Message::State { .. } => Moment::Within,
        Message::Event { name, .. } if &**name == macca_resources::latent::EVENT => Moment::Within,
        _ => Moment::After,
    }
}

/// Le fil de diffusion : chaque envoi, dans l'ordre, posé dans la file de chacun de ses destinataires.
fn broadcast(shared: &Shared, sends: &Receiver<Send>, pending: &AtomicUsize) {
    while let Ok(e) = sends.recv() {
        let _ = shared.serve(&e.target, &e.message, &e.frame, e.content);
        pending.fetch_sub(1, Ordering::Release);
    }
}

/// De quoi suivre le serveur une fois son bout donné à la couche : ses joueurs, leurs mesures.
#[derive(Clone)]
pub struct ServerMonitor(Arc<Shared>);

/// Ce que le relais des voix a fait depuis le démarrage, et le temps de processeur qu'il y a passé.
pub type VoicesDone = (macca_voice::relay::Count, Duration);

/// Les connexions d'une adresse qui télécharge avant d'entrer, et leur débit commun.
type Places = HashMap<std::net::IpAddr, (usize, Arc<Mutex<Bucket>>)>;

pub(crate) struct Shared {
    pub(crate) settings: Settings,
    address: SocketAddr,
    key: PublicKey,
    players: Mutex<BTreeMap<u32, Arc<Player>>>,
    /// Les joueurs qui ont quelque chose à remettre au serveur (un message, ou leur départ), à tour de rôle.
    ready: Mutex<VecDeque<u32>>,
    /// Les joueurs qui ont des lots de poses à remettre au relais, à tour de rôle.
    fast_ready: Mutex<VecDeque<u32>>,
    /// Les voix des joueurs, pour leur relais.
    voices: crate::voice::Inbox,
    /// Ce que ce relais a fait, et son temps ; vide : les voix ne passent pas par ce serveur.
    voices_done: Mutex<Option<VoicesDone>>,
    #[cfg(debug_assertions)]
    fast_reads: AtomicU64,
    /// Les retours de coupure à dire à la couche (le joueur, le temps sans nouvelles), avant ses messages
    /// ([`Transport::resume`]) ; leur nombre, lu sans verrou ; et si quelqu'un les demande.
    resumes: Mutex<VecDeque<(u32, Duration)>>,
    pending_resumes: AtomicUsize,
    tracked_resumes: AtomicBool,
    wake: OnceLock<Wake>,
    next: AtomicU32,
    /// Les sessions des joueurs admis, jusqu'à leur départ : une session qui attend son joueur garde sa place.
    admitted: AtomicUsize,
    /// Une ressource fait patienter à l'entrée : un serveur plein laisse encore frapper ([`Transport::door`]).
    door: AtomicBool,
    /// Une ressource regarde qui arrive : un lanceur frappe avant de démarrer le jeu.
    filtered: AtomicBool,
    /// Ceux qu'elle retient à l'entrée : admis, ils ne jouent pas encore.
    held: AtomicUsize,
    stop: AtomicBool,
    /// Les fils du réseau, pour y lancer une tâche depuis le fil des scripts.
    threads: tokio::runtime::Handle,
    /// Le code des ressources, s'il est servi aux joueurs.
    pub(crate) content: Option<Arc<ServerContent>>,
    /// Le budget des fichiers de tous les joueurs ensemble (`None` : sans limite). Chaque
    /// morceau d'un objet le paie après celui de son joueur ; le verrou sert les joueurs à tour de rôle.
    files: Option<Mutex<Bucket>>,
    /// La part de ceux qui téléchargent avant d'entrer, les trois quarts : des inconnus, ils n'affament jamais ceux qui jouent.
    early_files: Option<Mutex<Bucket>>,
    /// Leurs connexions, par adresse, et le débit que celles-ci se partagent ([`FilesBudget::place`]).
    places: Mutex<Places>,
    /// Les poignées de main en cours (au-delà de `validate_above`, une adresse prouve d'abord qu'elle reçoit).
    handshakes: AtomicUsize,
    /// Les tentatives de connexion par adresse IP.
    attempts: Mutex<Attempts>,
    /// Les IP bannies : leur fin (secondes UTC, 0 pour toujours) et le message lu par le joueur.
    banned: Mutex<std::collections::HashMap<std::net::IpAddr, (u64, String)>>,
    /// Le refus des nouveaux joueurs, avec sa raison (une version retirée) ; ceux qui jouent restent.
    closed: Mutex<Option<String>>,
    /// Ce qui a passé par les connexions finies ([`ServerMonitor::traffic`]), et ce qui s'est donné de fichiers avant l'entrée.
    past: Mutex<Traffic>,
    web: AtomicU64,
    files_sent: AtomicU64,
}

/// Ce que le réseau a passé depuis le démarrage, joueurs partis compris : octets UDP, QUIC compris. Ne diminue jamais.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Traffic {
    pub sent: u64,
    pub received: u64,
    pub sent_packets: u64,
    pub lost_packets: u64,
    /// Les octets des fichiers donnés avant l'entrée, par le port du jeu ou par le web.
    pub web: u64,
    /// Ceux donnés par les connexions du jeu, déjà dans `sent`.
    pub files: u64,
}

impl Traffic {
    fn add(&mut self, connection: &quinn::Connection) {
        let s = connection.stats();
        self.sent += s.udp_tx.bytes;
        self.received += s.udp_rx.bytes;
        self.sent_packets += s.path.sent_packets;
        self.lost_packets += s.path.lost_packets;
    }
}

/// Une place de joueur prise pendant la poignée de main : rendue si la poignée de main échoue ou n'aboutit pas à
/// temps.
struct Place<'a> {
    admitted: &'a AtomicUsize,
    kept: bool,
}

impl Drop for Place<'_> {
    fn drop(&mut self) {
        if !self.kept {
            self.admitted.fetch_sub(1, Relaxed);
        }
    }
}

/// La session d'un joueur : elle vit de son admission à son départ, au-dessus des connexions qui la portent.
struct Player {
    id: u32,
    /// La connexion qui porte la session en ce moment ; une reprise la remplace.
    link: Mutex<Link>,
    output: OutgoingQueue,
    input: Mutex<Incoming>,
    /// De la place s'est libérée dans la file entrante (ou le joueur est parti).
    place: Notify,
    /// Un accueil lui a été envoyé : il reçoit ce qui va à tous.
    welcomed: AtomicBool,
    /// Sa place est rendue : il est parti, même si ses derniers messages se lisent encore.
    off: AtomicBool,
    counters: Counters,
    /// Il prend ses ressources au serveur (l'option de son bonjour).
    with_content: bool,
    /// Il attend dans son lanceur, le jeu fermé ; le jeu prendra sa place ([`Shared::hand_over`]).
    away: bool,
    /// Le dernier contenu remis à ce joueur : ses demandes de fichiers se jugent sur lui seul.
    restored: Mutex<Option<Arc<Preparation>>>,
    /// La demande de contenu ([`restore`]) sortie de sa file, tant que la marque n'est pas notée : la connexion tombée entre les deux, la reprise la refait.
    owed: Mutex<Option<(u64, bool)>>,
    /// La suite des messages fiables, dans les deux sens.
    sequence: Sequence,
    /// L'empreinte du jeton de reprise en cours : le jeton lui-même n'est gardé que par le joueur.
    token: Mutex<[u8; 32]>,
    /// L'empreinte du jeton présenté à la dernière reprise, encore reçu tant que la nouvelle connexion n'a rien envoyé :
    /// si la réponse de la reprise (et le nouveau jeton) s'est perdue, le joueur réessaie avec celui qu'il a.
    token_before: Mutex<Option<[u8; 32]>>,
    /// Depuis quand la session attend son joueur (sa connexion perdue) ; `None` : il est là.
    wait: Mutex<Option<Instant>>,
    /// Une reprise à la fois (et l'expiration de l'attente ne la croise pas).
    resume: tokio::sync::Mutex<()>,
    resumes: AtomicU64,
    /// Son identifiant Macca vérifié au message d'arrivée ([`player_identity`]) ; `None` sans preuve juste.
    identity: Mutex<Option<String>>,
    /// Les identifiants donnés à son premier message d'arrivée ; les suivants les reprennent.
    arrival_identifiers: Mutex<Option<Vec<String>>>,
    /// Ses parties perdues, qu'il laisse en revenant : leur départ se lit avant tout ce qu'il dit ([`Player::follows`]).
    left: Mutex<Vec<Arc<Player>>>,
    /// Le crédit commun des scripts et des poses vers ce joueur ; une reprise le garde.
    credit: Credit,
    /// Les lots de poses arrivés de ce joueur, en attente du relais.
    arrivals: Mutex<Arrivals>,
    fast: FastLaneCounters,
    reads_stop: AtomicU8,
    /// Ce qu'il peut dire par seconde, et si son programme joue celles des autres.
    voice_cap: Mutex<crate::credit::RateCap>,
    hears: AtomicBool,
}

/// Une connexion de la session : son numéro (un de plus à chaque reprise), la connexion QUIC, l'adresse du joueur, et
/// ses tâches d'écriture et de lecture, finies avant qu'une reprise en lance d'autres.
struct Link {
    number: u64,
    #[cfg(debug_assertions)]
    spacing: crate::convoy::Spacing,
    #[cfg(debug_assertions)]
    progress: crate::convoy::Progress,
    connection: quinn::Connection,
    address: SocketAddr,
    /// Ce qui lie une preuve d'identité à chaque connexion de la session, la dernière à la fin ([`player_identity::verify_session`]). Plus rien une fois le joueur présenté.
    bindings: Vec<[u8; 32]>,
    tasks: Vec<tokio::task::JoinHandle<()>>,
    /// Son trafic est déjà dans [`Shared::past`] : le joueur est parti.
    counted: bool,
}

/// Les connexions dont une preuve d'identité peut encore venir : une vérification chacune, au pire.
const BINDINGS_MAX: usize = 4;

struct Incoming {
    queue: VecDeque<(Message, usize)>,
    bytes: usize,
    /// Le départ à remettre après la file, une seule fois.
    departure: Option<String>,
    /// Le départ est remis : plus rien de ce joueur.
    finished: bool,
    /// Le joueur est dans la liste des prêts.
    listed: bool,
    /// Plus rien n'entre (le joueur est parti ou renvoyé) : ce qui arrive encore est jeté.
    deaf: bool,
}

impl Shared {
    fn past(&self) -> MutexGuard<'_, Traffic> {
        self.past.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn players(&self) -> MutexGuard<'_, BTreeMap<u32, Arc<Player>>> {
        self.players.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn ready(&self) -> MutexGuard<'_, VecDeque<u32>> {
        self.ready.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn fast_ready(&self) -> MutexGuard<'_, VecDeque<u32>> {
        self.fast_ready.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// La session de ce joueur, s'il en a une.
    fn player(&self, id: u32) -> Option<Arc<Player>> {
        self.players().get(&id).cloned()
    }

    fn resumes(&self) -> MutexGuard<'_, VecDeque<(u32, Duration)>> {
        self.resumes.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn wake(&self) {
        if let Some(wake) = self.wake.get() {
            wake();
        }
    }

    /// Pose une trame dans la file de chaque destinataire (les destinataires pris sous le verrou, servis hors de lui).
    fn serve(&self, target: &Target, message: &Message, frame: &Arc<[u8]>, content: Option<u64>) -> Result<(), String> {
        match target {
            Target::Server => Err("the server cannot send messages to itself".to_owned()),
            Target::Player(id) => {
                let player = self.players().get(id).cloned();
                match player {
                    Some(j) => j.deliver(self, message, crate::broadcast::Frame::Plain(frame.clone()), content),
                    None => Err(format!("player {id} is not connected")),
                }
            }
            Target::All | Target::Group(_) => {
                let targets: Vec<Arc<Player>> = {
                    let players = self.players();
                    match target {
                        Target::Group(ids) => ids.iter().filter_map(|id| players.get(id).cloned()).collect(),
                        _ => players.values().filter(|j| j.welcomed.load(Relaxed)).cloned().collect(),
                    }
                };
                let frame = if targets.len() > 1 && matches!(message, Message::Event { .. }) {
                    crate::broadcast::Frame::event(frame.clone())
                } else {
                    crate::broadcast::Frame::Plain(frame.clone())
                };
                for j in targets {
                    let _ = j.deliver(self, message, frame.clone(), content);
                }
                Ok(())
            }
        }
    }

    /// Un numéro de joueur neuf : jamais réutilisé, jamais 0 ni celui du serveur. `None` quand ils sont épuisés.
    fn number(&self) -> Option<u32> {
        loop {
            let n = self.next.fetch_update(Relaxed, Relaxed, |n| n.checked_add(1)).ok()?;
            if n != 0 && n != SERVER_SOURCE {
                return Some(n);
            }
        }
    }

    /// Celui dont le jeu vient prendre la place, ou pourquoi il ne la prend pas. Le jeton seul ne vaut rien : le jeu prouve, sur sa propre connexion, l'identité que son lanceur a prouvée.
    fn waiter(&self, connection: &quinn::Connection, request: &stream::SeatRequest) -> Result<Arc<Player>, &'static str> {
        let waiter = self.player(request.player).filter(|p| !p.gone()).ok_or("unknown or finished session")?;
        if !waiter.away {
            return Err("nobody waits in a launcher under this number");
        }
        if !waiter.just_token(&request.token) {
            return Err("wrong or expired token");
        }
        let proven = player_identity::binding(connection, player_identity::PLAY)
            .map(|binding| player_identity::verify(std::slice::from_ref(&request.proof), self.key.bytes(), &binding));
        match (proven, waiter.identity().as_deref()) {
            (Some(Verdict::Valid(his)), Some(expected)) if his == expected => {}
            _ => return Err("not the identity of who waits"),
        }
        Ok(waiter)
    }

    /// Le jeu prend la place de `waiter` : le même numéro, une session neuve. Celle du lanceur finit sans être un départ, et leur place n'est comptée qu'une fois. Faux : il est parti entre-temps.
    fn hand_over(&self, waiter: &Player, player: &Arc<Player>) -> bool {
        {
            let mut players = self.players();
            if !players.get(&waiter.id).is_some_and(|p| std::ptr::eq(&**p, waiter)) {
                return false;
            }
            let mut e = waiter.input();
            if e.departure.is_some() || e.finished {
                return false;
            }
            (e.finished, e.deaf, e.bytes) = (true, true, 0);
            e.queue.clear();
            drop(e);
            players.insert(waiter.id, player.clone());
        }
        let connection = {
            // Toujours `past` d'abord, puis la liaison.
            let mut past = self.past();
            let mut link = waiter.link();
            if !std::mem::replace(&mut link.counted, true) {
                past.add(&link.connection);
            }
            // Sa veille et son attente ne comptent plus.
            link.number += 1;
            link.connection.clone()
        };
        waiter.place.notify_one();
        waiter.output.finish(End { closing: Closing::End, reason: TAKEN.to_owned(), clear: false });
        connection.close(VarInt::from_u32(Closing::End.code()), TAKEN.as_bytes());
        tracing::info!("{}", macca_locales::say("player_takes_place", &[&waiter.id]));
        true
    }

    /// Une identité, une place. Celui qui revient ne laisse derrière lui ni une partie dont la connexion est tenue pour perdue (son jeu est tombé, elle ne reprendra pas), ni une attente dans un
    /// autre lanceur : elles finissent tout de suite. Rend celles qu'il laisse, ou pourquoi il ne peut pas attendre dans son lanceur. Il peut encore jouer ailleurs avec la même identité.
    fn one_place(&self, player: &Player) -> Result<Vec<Arc<Player>>, &'static str> {
        let Some(mine) = player.identity().clone() else {
            return if player.away { Err(NO_IDENTITY) } else { Ok(Vec::new()) };
        };
        let others: Vec<Arc<Player>> = self.players().values().filter(|p| p.id != player.id).cloned().collect();
        let mut left = Vec::new();
        for other in others.into_iter().filter(|p| p.identity().as_deref() == Some(mine.as_str())) {
            // Déjà parti, mais les scripts ne le savent pas encore : son départ passe avant ce retour.
            if other.off.load(Relaxed) {
                left.push(other);
                continue;
            }
            // Le dernier lanceur venu reste ; deux au même instant : un seul des deux s'en va.
            if other.wait().is_some() || (other.away && other.id < player.id) {
                let why = if other.away { REPLACED } else { CAME_BACK };
                other.close(self, Closing::Kick, why, why.to_owned());
                left.push(other);
            } else if player.away {
                return Err(if other.away { REPLACED } else { ALREADY_HERE });
            }
        }
        Ok(left)
    }

    /// Combien de sessions au plus : les places, et la salle d'attente si une ressource y fait patienter.
    fn limit(&self) -> usize {
        let waiting = if self.door.load(Relaxed) { self.settings.max_waiting } else { 0 };
        self.settings.max_players.saturating_add(waiting)
    }

    /// Ceux qui jouent ou qui chargent, et ceux qui attendent à l'entrée : une ressource les retient, ou ils sont venus en plus des places.
    fn crowd(&self) -> (usize, usize) {
        let admitted = self.admitted.load(Relaxed);
        let players = admitted.saturating_sub(self.held.load(Relaxed)).min(self.settings.max_players);
        (players, admitted - players)
    }

    /// Le délai de reprise, tel que l'accueil le donne au joueur (en millisecondes).
    fn ms_resume_delay(&self) -> u32 {
        u32::try_from(self.settings.resume_delay.as_millis()).unwrap_or(u32::MAX)
    }
}

impl Player {
    fn input(&self) -> MutexGuard<'_, Incoming> {
        self.input.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn link(&self) -> MutexGuard<'_, Link> {
        self.link.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn wait(&self) -> MutexGuard<'_, Option<Instant>> {
        self.wait.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Une de ses parties perdues n'est pas encore finie d'être lue.
    fn follows(&self, shared: &Shared) -> bool {
        let mut left = self.left.lock().unwrap_or_else(|e| e.into_inner());
        left.retain(|p| shared.player(p.id).is_some_and(|now| Arc::ptr_eq(&now, p)));
        !left.is_empty()
    }

    fn arrivals(&self) -> MutexGuard<'_, Arrivals> {
        self.arrivals.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// La connexion qui porte la session en ce moment.
    fn connection(&self) -> quinn::Connection {
        self.link().connection.clone()
    }

    fn identity(&self) -> MutexGuard<'_, Option<String>> {
        self.identity.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Il a dit qui il est : son lanceur, ou son jeu une fois le monde chargé.
    fn introduced(&self) -> bool {
        self.arrival_identifiers.lock().unwrap_or_else(|e| e.into_inner()).is_some()
    }

    /// Sa place va à un autre, et plus rien de ce qui va à tous ne part vers lui. Une seule fois.
    fn gives_place(&self, shared: &Shared) {
        self.welcomed.store(false, Relaxed);
        if !self.off.swap(true, Relaxed) {
            shared.admitted.fetch_sub(1, Relaxed);
        }
    }

    /// Le départ du joueur est décidé (il sera remis au serveur, ou l'est déjà) : la session est finie.
    fn gone(&self) -> bool {
        let e = self.input();
        e.departure.is_some() || e.finished
    }

    /// Ce jeton est-il celui de la session (ou celui de la dernière reprise, pas encore confirmée) ?
    fn just_token(&self, token: &Token) -> bool {
        let hash = token.hash();
        *self.token.lock().unwrap_or_else(|e| e.into_inner()) == hash
            || *self.token_before.lock().unwrap_or_else(|e| e.into_inner()) == Some(hash)
    }

    /// La connexion `number` a reçu quelque chose du joueur : s'il la porte encore, il a reçu son nouveau jeton, et
    /// celui d'avant ne sert plus.
    fn confirm(&self, number: u64) {
        if self.link().number == number {
            *self.token_before.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
    }

    /// Pose un message reçu dans la file entrante ; attend de la place. Faux si le joueur n'est plus écouté.
    async fn enter(&self, shared: &Shared, message: Message, weight: usize) -> bool {
        let r = &shared.settings;
        loop {
            let wait = self.place.notified();
            {
                let mut e = self.input();
                if e.deaf || e.finished {
                    return false;
                }
                if e.queue.is_empty() || (e.queue.len() < r.messages_queue && e.bytes + weight <= r.bytes_queue) {
                    e.queue.push_back((message, weight));
                    e.bytes += weight;
                    let announce = !e.listed;
                    e.listed = true;
                    drop(e);
                    if announce {
                        shared.ready().push_back(self.id);
                    }
                    shared.wake();
                    return true;
                }
            }
            wait.await;
        }
    }

    /// Le joueur part : son départ sera remis après ses derniers messages, une seule fois. Sa session finit : sa place
    /// est rendue.
    fn leave(&self, shared: &Shared, reason: String) {
        let mut e = self.input();
        if e.departure.is_some() || e.finished {
            return;
        }
        e.departure = Some(reason);
        e.deaf = true;
        let announce = !e.listed;
        e.listed = true;
        drop(e);
        self.arrivals().clear();
        {
            // Toujours `past` d'abord, puis la liaison.
            let mut past = shared.past();
            let mut link = self.link();
            if !std::mem::replace(&mut link.counted, true) {
                past.add(&link.connection);
            }
        }
        self.gives_place(shared);
        self.place.notify_one();
        if announce {
            shared.ready().push_back(self.id);
        }
        shared.wake();
    }

    /// Ferme la connexion tout de suite : le départ (pour le serveur) puis la fermeture (pour le joueur).
    fn close(&self, shared: &Shared, closing: Closing, reason: &str, departure: String) {
        self.leave(shared, departure);
        self.output.finish(End { closing, reason: reason.to_owned(), clear: false });
        self.connection().close(VarInt::from_u32(closing.code()), stream::short_reason(reason));
    }

    fn restored(&self) -> MutexGuard<'_, Option<Arc<Preparation>>> {
        self.restored.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn owed(&self) -> MutexGuard<'_, Option<(u64, bool)>> {
        self.owed.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Les trames des clés du contenu que ce joueur a reçu en dernier. Aucune sans contenu.
    fn keys(&self, limits: &Limits) -> Result<Vec<crate::broadcast::Frame>, String> {
        let Some(p) = self.restored().clone() else { return Ok(Vec::new()) };
        // Qui a reçu de quoi lire quoi, et quand : la seule trace d'une fuite.
        tracing::info!("{}", macca_locales::say("player_keys", &[&self.id, &p.content.resources.len(), &p.content.number]));
        let frame = |keys: &zeroize::Zeroizing<Vec<u8>>| {
            let message = Message::Event { name: KEYS_EVENT.into(), payload: keys.as_slice().into() };
            stream::frame_message(&message, limits).map(crate::broadcast::Frame::Plain).map_err(|e| e.to_string())
        };
        p.keys_in_pieces().iter().map(frame).collect()
    }

    /// Une trame à envoyer à ce joueur ; `content` : la demande du contenu qui doit lui être remise avant (le démarrage
    /// d'une ressource).
    fn deliver(
        &self,
        shared: &Shared,
        message: &Message,
        frame: crate::broadcast::Frame,
        content: Option<u64>,
    ) -> Result<(), String> {
        // Les clés : avec l'accueil, jamais avant. Un contenu remis plus tard porte les siennes ([`write_content`]).
        let accepted = self.with_content && matches!(message, Message::Welcome { .. });
        let moment = moment(message);
        let pose = match content.filter(|_| self.with_content) {
            Some(generation) => self.output.push_content(generation),
            None if accepted => self.output.push_keys(),
            None => Ok(()),
        };
        let pose = pose.and_then(|()| self.output.push_frame(frame, moment));
        match pose {
            Ok(()) => {
                match message {
                    Message::Welcome { .. } => self.welcomed.store(true, Relaxed),
                    Message::Kick { reason } => self.kick(shared, reason),
                    _ => {}
                }
                Ok(())
            }
            // Le joueur part : son départ est en route vers le serveur, qui le lira juste après ; ce message ne lui
            // servirait plus (une réponse à une sonde partie avant, par exemple).
            Err(QueueRefusal::Closed) => Ok(()),
            Err(QueueRefusal::Full) => {
                tracing::warn!("{}", macca_locales::say("player_behind", &[&self.id, &(self.output.bytes() >> 10)]));
                let reason = "outgoing queue full: the player is not keeping up";
                self.close(shared, Closing::Slow, reason, format!("disconnected: {reason}"));
                Err(format!("player {}: {reason}, disconnected", self.id))
            }
        }
    }

    /// L'expulsion vient d'entrer dans sa file : elle part, puis la connexion se ferme. Ce que le joueur envoie encore
    /// n'est plus écouté.
    fn kick(&self, shared: &Shared, reason: &str) {
        {
            let mut e = self.input();
            e.queue.clear();
            e.bytes = 0;
        }
        self.leave(shared, format!("kicked: {reason}"));
        self.output.finish(End { closing: Closing::Kick, reason: reason.to_owned(), clear: true });
        // Si le joueur ne lit plus (ou n'est plus là : sa session attendait une reprise), l'expulsion ne part pas : la
        // connexion se ferme quand même.
        let connection = self.connection();
        let reason = reason.to_owned();
        shared.threads.spawn(async move {
            tokio::time::sleep(FLUSH_DELAY + Duration::from_secs(1)).await;
            connection.close(VarInt::from_u32(Closing::Kick.code()), stream::short_reason(&reason));
        });
    }

    /// Les identifiants du joueur, pris de la connexion et de ce que le serveur vérifie, jamais de ce qu'il déclare :
    /// l'identifiant Macca si sa preuve est juste ([`player_identity`]), puis l'IP. Sans preuve juste, il entre quand
    /// même, avec son IP seule. Le Macca d'abord : bien des scripts prennent le premier, et deux joueurs d'une même
    /// maison ont la même IP.
    fn verified_identifiers(&self, shared: &Shared, declared: &[String]) -> Vec<String> {
        let (address, bindings) = {
            let link = self.link();
            (link.address, link.bindings.clone())
        };
        let mut identifiers = Vec::with_capacity(2);
        let id = self.id;
        match player_identity::verify_session(declared, shared.key.bytes(), &bindings) {
            // Celle qui a pris la place d'un lanceur, prouvée sur cette même connexion, ne change plus.
            Some(Verdict::Valid(macca)) => {
                self.identity().get_or_insert(macca);
            }
            Some(Verdict::Absent) => tracing::info!("{}", macca_locales::say("player_no_identity", &[&id])),
            Some(Verdict::Invalid(why)) => {
                tracing::info!("{}", macca_locales::say("player_identity_refused", &[&id, &why]));
            }
            None => tracing::warn!("{}", macca_locales::say("player_key_export", &[&id])),
        }
        identifiers.extend(self.identity().clone());
        identifiers.push(format!("ip:{}", address.ip().to_canonical()));
        // Sa langue passe à la couche, qui la range à part.
        identifiers.extend(macca_resources::player_language::declared(declared));
        identifiers.extend(macca_resources::latent::declared(declared));
        identifiers
    }

    fn measures(&self) -> Measures {
        let (connection, address) = {
            let l = self.link();
            (l.connection.clone(), l.address)
        };
        let mut m = Measures {
            player: self.id,
            address: Some(address),
            outgoing_queue: self.output.bytes(),
            incoming_queue: self.input().bytes,
            resumes: self.resumes.load(Relaxed),
            in_resume: self.wait().map(|from| from.elapsed()),
            fast_lane: self.fast.stats(),
            identity: self.identity().clone(),
            ..Measures::default()
        };
        self.counters.measures(&connection, &mut m);
        m
    }

    /// Une connexion remplacée par une reprise, ou un joueur parti, ne remet plus rien.
    fn deliver_fast(&self, shared: &Shared, number: u64, datagram: &[u8]) {
        if self.link().number != number || self.gone() {
            return;
        }
        {
            let mut a = self.arrivals();
            if !a.deliver(datagram, &self.fast) {
                return;
            }
            if self.reads_stop.load(Relaxed) < macca_sync::READS_SCENE {
                let reads = stop::advertised(datagram);
                if reads > 0 { self.reads_stop.fetch_max(reads, Relaxed); }
            }
            if a.listed {
                return;
            }
            a.listed = true;
        }
        shared.fast_ready().push_back(self.id);
    }
}

impl ServerEndpoint {
    /// Écoute sur cette adresse (127.0.0.1 pour les essais) avec l'identité du serveur. Le port 0 en prend un libre :
    /// [`ServerEndpoint::address`] dit lequel. Sans le code des ressources : un joueur qui le demande est refusé.
    pub fn listen(address: SocketAddr, identity: &Identity, settings: Settings) -> Result<ServerEndpoint, String> {
        ServerEndpoint::listen_with(address, identity, settings, None)
    }

    /// La même, en servant le code des ressources aux joueurs qui le prennent au serveur. Le contenu doit être signé
    /// par la clé de cette identité : celle que les joueurs épinglent.
    pub fn listen_with(
        address: SocketAddr,
        identity: &Identity,
        settings: Settings,
        content: Option<Arc<ServerContent>>,
    ) -> Result<ServerEndpoint, String> {
        if let Some(c) = &content
            && c.public_key() != *identity.public_key().bytes()
        {
            return Err("the resources are signed by another key than the server key".to_owned());
        }
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(settings.threads.max(1))
            .thread_name("macca-network")
            .enable_all()
            .build()
            .map_err(|e| format!("cannot start the network threads: {e}"))?;
        let quic = quinn::crypto::rustls::QuicServerConfig::try_from(identity.config_tls(crate::agreement::protocols("server"))?)
            .map_err(|e| format!("TLS: {e}"))?;
        let mut config = quinn::ServerConfig::with_crypto(Arc::new(quic));
        // Le contrôle, les scripts et, pour un joueur qui prend ses ressources au serveur, les fichiers.
        config.transport_config(Arc::new(transport(&settings, PLAYER_STREAMS)?));
        let socket = std::net::UdpSocket::bind(address).map_err(|e| format!("cannot listen on {address}: {e}"))?;
        let point = {
            let _in = runtime.enter();
            quinn::Endpoint::new(quinn::EndpointConfig::default(), Some(config), socket, Arc::new(quinn::TokioRuntime))
                .map_err(|e| format!("cannot listen on {address}: {e}"))?
        };
        let address = point.local_addr().map_err(|e| format!("cannot listen on {address}: {e}"))?;
        let (rate, burst) = (settings.files_total_per_second, settings.burst_total_files);
        let files = |rate: u32| (settings.files_total_per_second != 0).then(|| Mutex::new(Bucket::new(rate, burst)));
        let (files, early_files) = (files(rate), files((rate / 4 * 3).max(1)));
        let settings_attempts = (settings.attempts_burst, settings.attempts_per_minute);
        let shared = Arc::new(Shared {
            settings,
            address,
            key: identity.public_key(),
            players: Mutex::new(BTreeMap::new()),
            ready: Mutex::new(VecDeque::new()),
            fast_ready: Mutex::new(VecDeque::new()),
            voices: Default::default(),
            voices_done: Mutex::default(),
            #[cfg(debug_assertions)]
            fast_reads: AtomicU64::new(0),
            resumes: Mutex::new(VecDeque::new()),
            pending_resumes: AtomicUsize::new(0),
            tracked_resumes: AtomicBool::new(false),
            wake: OnceLock::new(),
            next: AtomicU32::new(1),
            admitted: AtomicUsize::new(0),
            door: AtomicBool::new(false),
            // Tant que les ressources n'ont rien dit, le lanceur frappe : le jeu ne s'ouvre pas devant un serveur qui démarre.
            filtered: AtomicBool::new(true),
            held: AtomicUsize::new(0),
            stop: AtomicBool::new(false),
            threads: runtime.handle().clone(),
            content,
            files,
            early_files,
            places: Mutex::default(),
            handshakes: AtomicUsize::new(0),
            attempts: Mutex::new(Attempts::new(settings_attempts.0, settings_attempts.1)),
            banned: Mutex::new(std::collections::HashMap::new()),
            closed: Mutex::new(None),
            past: Mutex::new(Traffic::default()),
            web: AtomicU64::new(0),
            files_sent: AtomicU64::new(0),
        });
        runtime.spawn(accept(point.clone(), shared.clone()));
        let diffusion = Diffusion::launch(shared.clone())?;
        tracing::info!("{}", macca_locales::say("network_open", &[&address, &shared.key]));
        Ok(ServerEndpoint { shared, point, runtime: Some(runtime), diffusion: Some(diffusion) })
    }

    /// L'adresse où le serveur écoute.
    pub fn address(&self) -> SocketAddr {
        self.shared.address
    }

    /// La clé publique du serveur, que les joueurs épinglent.
    pub fn public_key(&self) -> PublicKey {
        self.shared.key
    }

    #[cfg(test)]
    pub(crate) fn connection_of(&self, id: u32) -> quinn::Connection {
        self.shared.player(id).unwrap().connection()
    }

    pub fn monitor(&self) -> ServerMonitor {
        ServerMonitor(self.shared.clone())
    }

    /// Le débit des fichiers, pour qui les sert aussi hors d'une connexion du jeu (le port web) : un seul budget pour les deux chemins.
    pub fn files_budget(&self) -> FilesBudget {
        FilesBudget(self.shared.clone())
    }

    /// De n'importe quel fil, sans attente ; valable une fois le bout donné à la couche.
    pub fn fast_lane(&self) -> Arc<dyn FastLane> {
        Arc::new(ServerLane(self.shared.clone()))
    }

    /// Les voix, de n'importe quel fil, sans attente.
    pub fn voices(&self) -> ServerVoices {
        ServerVoices(self.shared.clone())
    }

    /// Ferme toutes les connexions (« le serveur s'arrête ») et attend un peu qu'elles partent.
    pub fn close(&mut self) {
        // Les diffusions en attente partent d'abord (le fil de diffusion finit sa file, puis s'arrête).
        if let Some(d) = self.diffusion.take() {
            drop(d.sends);
            let _ = d.thread.join();
        }
        let Some(runtime) = self.runtime.take() else { return };
        self.shared.stop.store(true, Relaxed);
        let reason = macca_resources::transport::SHUTTING_DOWN;
        let players: Vec<Arc<Player>> = self.shared.players().values().cloned().collect();
        for j in players {
            j.close(&self.shared, Closing::Stop, reason, reason.to_owned());
        }
        self.point.close(VarInt::from_u32(Closing::Stop.code()), reason.as_bytes());
        if tokio::runtime::Handle::try_current().is_err() {
            let point = self.point.clone();
            runtime.block_on(async move {
                let _ = tokio::time::timeout(Duration::from_secs(1), point.wait_idle()).await;
            });
        }
        runtime.shutdown_timeout(Duration::from_millis(200));
        if let Some(c) = &self.shared.content {
            c.stop();
        }
        tracing::info!("{}", macca_locales::say("network_closed", &[]));
    }
}

impl Drop for ServerEndpoint {
    fn drop(&mut self) {
        self.close();
    }
}

impl ServerMonitor {
    #[cfg(test)]
    pub(crate) fn datagram_space(&self, id: u32) -> Option<usize> {
        Some(self.0.player(id)?.connection().datagram_send_buffer_space())
    }

    #[cfg(test)]
    pub(crate) fn postpone_next_ack(&self, id: u32) -> Arc<AtomicBool> {
        self.0.player(id).unwrap().sequence.postpone_next_ack()
    }

    pub fn address(&self) -> SocketAddr {
        self.0.address
    }

    /// Ceux qui attendent à l'entrée.
    pub fn waiting(&self) -> usize {
        self.0.crowd().1
    }

    /// Refuse les nouveaux joueurs avec ce message (`None` : ils reviennent). Ceux qui jouent et leurs reprises restent ; la sonde répond.
    pub fn refuse_new_players(&self, message: Option<String>) {
        *self.0.closed.lock().unwrap_or_else(|e| e.into_inner()) = message;
    }

    /// Les joueurs dont la session est ouverte (connectés, ou attendus après une coupure), ou dont le départ n'est pas
    /// encore remis.
    pub fn players(&self) -> Vec<u32> {
        self.0.players().keys().copied().collect()
    }

    pub fn measures(&self) -> Vec<Measures> {
        let players: Vec<Arc<Player>> = self.0.players().values().cloned().collect();
        players.iter().map(|j| j.measures()).collect()
    }

    pub fn traffic(&self) -> Traffic {
        self.0.traffic()
    }

    /// `None` : pas de vocal, ou sur une autre machine.
    pub fn voices(&self) -> Option<VoicesDone> {
        *self.0.voices_done.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Shared {
    fn traffic(&self) -> Traffic {
        // Tant que ce verrou est tenu, aucune connexion ne passe des présentes aux finies : rien ne se compte deux fois, ni ne manque.
        let past = self.past();
        let mut all = Traffic { web: self.web.load(Relaxed), files: self.files_sent.load(Relaxed), ..*past };
        let players: Vec<Arc<Player>> = self.players().values().cloned().collect();
        for p in players {
            let link = p.link();
            if !link.counted {
                all.add(&link.connection);
            }
        }
        all
    }

    /// Le message d'un ban encore actif de cette IP.
    fn banned_message(&self, ip: std::net::IpAddr) -> Option<String> {
        let banned = self.banned.lock().unwrap_or_else(|e| e.into_inner());
        let (expires, message) = banned.get(&ip)?;
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        (*expires == 0 || now < *expires).then(|| message.clone())
    }
}

/// Ceux qui téléchargent avant d'entrer, en même temps, et ceux d'une même adresse. Au-delà, la réponse le dit : le joueur prend ses fichiers par la connexion du jeu.
pub const DOWNLOADS_MAX: usize = 32;
pub const DOWNLOADS_PER_ADDRESS: usize = 4;
/// Un hébergeur se sert de quelques adresses, pour tous les joueurs. Rien ne dit qu'une adresse est la sienne : aucune ne prend plus de la moitié des places.
pub const DOWNLOADS_PER_HOST: usize = 16;

/// Le débit des fichiers donnés avant l'entrée, par le port du jeu ou par le web ([`ServerEndpoint::files_budget`]).
#[derive(Clone)]
pub struct FilesBudget(pub(crate) Arc<Shared>);

impl FilesBudget {
    /// Une place pour cette adresse, à son débit (`network_playerFileBytesPerSecond`), et tous ensemble à celui du serveur (`network_fileBytesPerSecond`) ; `None` : il n'y en a plus.
    /// `host` : un hébergeur se sert ici, au seul débit du serveur.
    pub fn place(&self, ip: std::net::IpAddr, host: bool) -> Option<FilesPlace> {
        let r = &self.0.settings;
        let mut places = self.0.places.lock().unwrap_or_else(|e| e.into_inner());
        let most = if host { DOWNLOADS_PER_HOST } else { DOWNLOADS_PER_ADDRESS };
        if places.values().map(|(n, _)| n).sum::<usize>() >= DOWNLOADS_MAX || places.get(&ip).is_some_and(|(n, _)| *n >= most) {
            return None;
        }
        let bucket = || Arc::new(Mutex::new(Bucket::new(if host { 0 } else { r.files_per_second }, r.burst_files)));
        let (n, own) = places.entry(ip).or_insert_with(|| (0, bucket()));
        *n += 1;
        Some(FilesPlace { ip, own: own.clone(), shared: self.0.clone() })
    }
}

/// Une place, rendue quand on la lâche.
pub struct FilesPlace {
    ip: std::net::IpAddr,
    own: Arc<Mutex<Bucket>>,
    shared: Arc<Shared>,
}

impl FilesPlace {
    /// Combien attendre avant d'envoyer `n` octets de fichiers.
    #[must_use]
    pub fn pay(&self, n: usize) -> Duration {
        self.shared.web.fetch_add(n as u64, Relaxed);
        self.charge(n)
    }

    /// Autant, sans les compter comme des fichiers : ce que coûte une demande.
    #[must_use]
    pub fn charge(&self, n: usize) -> Duration {
        let all = [self.shared.files.as_ref(), self.shared.early_files.as_ref(), Some(&*self.own)];
        all.into_iter().flatten().map(|b| b.lock().unwrap_or_else(|e| e.into_inner()).take(n)).max().unwrap_or_default()
    }
}

impl Drop for FilesPlace {
    fn drop(&mut self) {
        let mut places = self.shared.places.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((n, _)) = places.get_mut(&self.ip) {
            *n -= 1;
            if *n == 0 {
                places.remove(&self.ip);
            }
        }
    }
}

impl Transport for ServerEndpoint {
    fn player_rtt(&self, player: u32) -> Option<Duration> {
        let player = self.shared.player(player)?;
        if player.gone() || player.wait().is_some() {
            return None;
        }
        let connection = player.connection();
        connection.close_reason().is_none().then(|| connection.rtt())
    }

    fn waiting(&self, player: u32) -> usize {
        self.shared.player(player).map_or(0, |p| p.output.bytes())
    }

    fn sent_bytes(&self) -> Option<u64> {
        let t = self.shared.traffic();
        Some(t.sent + t.web)
    }

    fn banned_addresses(&mut self, list: Vec<(std::net::IpAddr, u64, String)>) {
        let mut banned = self.shared.banned.lock().unwrap_or_else(|e| e.into_inner());
        banned.clear();
        banned.extend(list.into_iter().map(|(ip, expires, message)| (ip, (expires, message))));
    }

    fn door(&mut self, open: bool, filtered: bool, held: usize) {
        self.shared.held.store(held, Relaxed);
        self.shared.door.store(open, Relaxed);
        self.shared.filtered.store(filtered, Relaxed);
    }

    fn away(&self, player: u32) -> bool {
        self.shared.player(player).is_some_and(|p| p.away)
    }

    fn send_entities(&mut self, messages: Vec<(u32, Arc<[u8]>)>) -> Vec<(u32, String)> {
        let mut errors = Vec::new();
        let mut frames = Vec::new();
        // Tous les Arc d'entrée restent vivants dans messages pendant l'appel. Deux clés
        // identiques désignent donc les mêmes octets immuables. Aucune adresse n'est déréférencée.
        let mut shared: HashMap<*const [u8], Arc<[u8]>> = HashMap::new();
        let limits = self.shared.settings.limits;
        let mut encode = |payload: &Arc<[u8]>| {
            let repeat = messages.len() >= 32 && Arc::strong_count(payload) > 1;
            let key = Arc::as_ptr(payload);
            if repeat && let Some(frame) = shared.get(&key) {
                return Ok(frame.clone());
            }
            let message = Message::Entity { payload: payload.clone() };
            let frame = stream::frame_message(&message, &limits)?;
            if repeat && shared.len() < 512 {
                shared.insert(key, frame.clone());
            }
            Ok::<_, frame::Refusal>(frame)
        };
        for run in messages.chunk_by(|a, b| a.0 == b.0) {
            let id = run[0].0;
            // Borne le travail avant le premier départ. Une diffusion déjà en file garde sa priorité.
            for batch in run.chunks(128) {
                if (batch.len() > 1 || (messages.len() >= 32 && Arc::strong_count(&batch[0].1) > 1))
                    && self.diffusion.as_ref().is_none_or(|d| d.pending.load(Ordering::Acquire) == 0)
                    && let Some(peer) = self.shared.player(id)
                {
                    frames.clear();
                    for (_, payload) in batch {
                        let Ok(frame) = encode(payload) else { break };
                        frames.push(frame);
                    }
                    if frames.len() == batch.len() && peer.output.try_frames(&mut frames) {
                        continue;
                    }
                }
                // Une erreur de taille ou une file proche du plafond suit les mêmes règles qu'un message seul.
                for (_, payload) in batch {
                    if let Err(e) = self.send(Target::Player(id), Message::Entity { payload: payload.clone() }) {
                        errors.push((id, e));
                    }
                }
            }
        }
        errors
    }

    fn send(&mut self, target: Target, message: Message) -> Result<(), String> {
        let shared = &self.shared;
        if !frame::allowed(&message, Direction::ToClient) {
            return Err(format!("this message cannot be sent to a player: {message:?}"));
        }
        let frame = stream::frame_message(&message, &shared.settings.limits).map_err(|e| format!("message too large: {e}"))?;
        // Le code des ressources : ce qui démarre et s'arrête chez le serveur change ce que les joueurs reçoivent, et
        // une ressource ne démarre chez un joueur qu'avec son contenu à jour (une marque avant le démarrage).
        let content = match (&shared.content, &message, &target) {
            (Some(c), Message::Resource { name, start: true }, Target::All) => Some(c.started(name)),
            (Some(c), Message::Resource { start: true, .. }, _) => Some(c.generation()),
            (Some(c), Message::Resource { name, start: false }, Target::All) => {
                c.stopped(name);
                None
            }
            _ => None,
        };
        let recipients = match &target {
            Target::Server => return Err("the server cannot send messages to itself".to_owned()),
            Target::Player(_) => 1,
            Target::Group(ids) => ids.len(),
            Target::All => usize::MAX,
        };
        let Some(diffusion) = &self.diffusion else { return shared.serve(&target, &message, &frame, content) };
        // Rien n'attend le fil de diffusion et peu de destinataires : sur place (personne n'est doublé).
        if recipients <= IN_PLACE && diffusion.pending.load(Ordering::Acquire) == 0 {
            return shared.serve(&target, &message, &frame, content);
        }
        if let Target::Player(id) = &target
            && !shared.players().contains_key(id)
        {
            return Err(format!("player {id} is not connected"));
        }
        diffusion.pending.fetch_add(1, Ordering::AcqRel);
        if let Err(std::sync::mpsc::SendError(e)) = diffusion.sends.send(Send { target, message, frame, content }) {
            // (Le fil de diffusion n'est plus là : l'envoi se fait ici.)
            diffusion.pending.fetch_sub(1, Ordering::AcqRel);
            return shared.serve(&e.target, &e.message, &e.frame, e.content);
        }
        Ok(())
    }

    fn receive(&mut self) -> Option<(Origin, Message)> {
        let shared = &self.shared;
        let mut held = 0;
        loop {
            let id = shared.ready().pop_front()?;
            let Some(player) = shared.players().get(&id).cloned() else { continue };
            // Le départ d'abord, l'arrivée ensuite : un script qui enregistre un joueur à son départ écraserait sinon ce que son retour vient de charger. Les autres passent, à tour de rôle.
            if player.follows(shared) {
                shared.ready().push_back(id);
                held += 1;
                if held > shared.ready().len() {
                    return None;
                }
                continue;
            }
            let mut e = player.input();
            // Un retour de coupure pas encore pris passe avant tout message (vu sous le verrou de la file : ce qui y
            // est arrivé par une connexion reprise suit l'annonce de sa reprise).
            if shared.pending_resumes.load(Ordering::Acquire) != 0 {
                drop(e);
                shared.ready().push_front(id);
                return None;
            }
            if let Some((message, weight)) = e.queue.pop_front() {
                e.bytes -= weight;
                let leaves = e.departure.is_some();
                let still = !e.queue.is_empty() || leaves;
                e.listed = still;
                drop(e);
                player.place.notify_one();
                if still {
                    shared.ready().push_back(id);
                }
                return Some((Origin::Player(id), message));
            }
            if let Some(reason) = e.departure.take() {
                e.finished = true;
                e.listed = false;
                drop(e);
                shared.players().remove(&id);
                return Some((Origin::Player(id), Message::Departure { reason }));
            }
            e.listed = false;
        }
    }

    fn at_wake(&mut self, wake: Wake) {
        let _ = self.shared.wake.set(wake);
        // Ce qui est arrivé avant : un réveil tout de suite.
        if !self.shared.ready().is_empty() {
            self.shared.wake();
        }
    }

    fn resume(&mut self) -> Option<(u32, Duration)> {
        let shared = &self.shared;
        if !shared.tracked_resumes.load(Relaxed) {
            shared.tracked_resumes.store(true, Ordering::Release);
        }
        if shared.pending_resumes.load(Ordering::Acquire) == 0 {
            return None;
        }
        let resume = shared.resumes().pop_front()?;
        shared.pending_resumes.fetch_sub(1, Ordering::AcqRel);
        Some(resume)
    }
}

/// Les voix des joueurs, vues par leur relais (`macca_voice::relay`).
#[derive(Clone)]
pub struct ServerVoices(Arc<Shared>);

impl ServerVoices {
    /// La trame suivante, avec son joueur.
    pub fn receive(&self) -> Option<(u32, Vec<u8>)> {
        self.0.voices.take()
    }

    /// Celui qui peut entendre en ce moment : là, joignable, et avec un programme qui joue les voix.
    fn listener(&self, player: u32) -> Option<Arc<Player>> {
        self.0.player(player).filter(|j| j.hears.load(Relaxed) && !j.gone() && j.wait().is_none())
    }

    /// Ceux dont le jeu sait jouer les voix, un joueur qui revient d'une coupure compris : il garde ses radios et son appel. Jamais celui qui attend dans son lanceur : le billet de la machine des
    /// voix serait pour lui, et son jeu, qui prend son numéro, n'en aurait pas.
    pub fn players(&self) -> Vec<u32> {
        self.0.players().values().filter(|j| j.hears.load(Relaxed) && !j.gone()).map(|j| j.id).collect()
    }

    /// Combien de voix sa connexion peut porter en plus des poses.
    pub fn room(&self, player: u32) -> usize {
        self.listener(player).map_or(0, |j| crate::voice::room(&j.credit))
    }

    pub fn send(&self, player: u32, batch: &[u8]) -> bool {
        self.listener(player).is_some_and(|j| crate::voice::send(&j.connection(), &j.credit, batch))
    }

    /// Celles tombées parce que leur relais ne suivait pas.
    pub fn dropped(&self) -> u64 {
        self.0.voices.dropped()
    }

    pub(crate) fn done(&self, count: macca_voice::relay::Count, busy: Duration) {
        *self.0.voices_done.lock().unwrap_or_else(|e| e.into_inner()) = Some((count, busy));
    }
}

/// La voie rapide du serveur, vue par le relais des poses.
struct ServerLane(Arc<Shared>);

impl FastLane for ServerLane {
    fn batch_overhead(&self) -> usize {
        std::mem::size_of_val(&fast_lane::KIND_BATCH)
    }

    /// [`SendError::Credit`] pendant une reprise ; [`SendError::Unknown`] pour un joueur parti ou sur le départ.
    fn send(&self, player: u32, batch: &[u8]) -> Result<(), SendError> {
        let j = self.0.player(player).filter(|j| !j.gone()).ok_or(SendError::Unknown)?;
        if batch.len() > BATCH_MAX {
            return Err(SendError::TooLarge);
        }
        if j.wait().is_some() {
            j.fast.refused_credit.fetch_add(1, Relaxed);
            return Err(SendError::Credit);
        }
        let connection = j.connection();
        #[cfg(debug_assertions)]
        crate::convoy::queue(player, &connection, batch);
        let sent = fast_lane::send(&connection, &j.credit, &j.fast, batch);
        #[cfg(debug_assertions)]
        if sent.is_err() {
            crate::convoy::batch("refused", player, &connection, batch);
        } else if *crate::convoy::SPACING {
            let round = self.0.fast_reads.load(Relaxed);
            let mut link = j.link();
            if link.connection.stable_id() == connection.stable_id() && link.spacing.sent(round, Instant::now()) {
                let number = link.number;
                drop(link);
                println!("macca-convoy-spacing {player} {number} {round} sent");
            }
        }
        sent
    }

    /// Un lot par joueur à tour de rôle : un joueur qui en envoie beaucoup ne fait pas attendre les autres.
    fn receive(&self) -> Option<(u32, Vec<u8>)> {
        // Le worker lit au moins une fois avant chaque relais, y compris à vide. La dernière
        // lecture identifie toute la phase d'envoi, même si le budget d'entrée a écourté la boucle.
        #[cfg(debug_assertions)]
        if *crate::convoy::SPACING {
            self.0.fast_reads.fetch_add(1, Relaxed);
        }
        loop {
            let id = self.0.fast_ready().pop_front()?;
            let Some(j) = self.0.player(id) else { continue };
            let mut a = j.arrivals();
            let Some(batch) = a.take() else {
                a.listed = false;
                continue;
            };
            let more = !a.empty();
            a.listed = more;
            drop(a);
            if more {
                self.0.fast_ready().push_back(id);
            }
            return Some((id, batch));
        }
    }

    fn credit(&self, player: u32) -> usize {
        match self.0.player(player) {
            Some(j) if !j.gone() && j.wait().is_none() => {
                #[cfg(debug_assertions)]
                if let Some(capacity) = *crate::convoy::STREAM_BUFFER {
                    let head = j.sequence.first_pending();
                    let mut link = j.link();
                    let rtt = link.connection.rtt();
                    if link.progress.stalled(head, Instant::now(), rtt) {
                        let used = capacity.saturating_sub(link.connection.datagram_send_buffer_space());
                        let room = link.connection.max_datagram_size().unwrap_or_default().saturating_sub(400 + used);
                        drop(link);
                        let credit = j.credit.fast_available();
                        if room < credit {
                            println!("macca-stream-room {player} {used} {room}");
                        }
                        return credit.min(room);
                    }
                }
                #[cfg(debug_assertions)]
                if let Some(limit) = *crate::convoy::RESERVE {
                    if *crate::convoy::SPACING {
                        let round = self.0.fast_reads.load(Relaxed);
                        let mut link = j.link();
                        let free = link.connection.datagram_send_buffer_space();
                        let (allowed, event) = link.spacing.check(round, Instant::now(), free, limit);
                        let number = link.number;
                        drop(link);
                        if let Some(event) = event {
                            println!("macca-convoy-spacing {player} {number} {round} {event} {free}");
                        }
                        if !allowed {
                            return 0;
                        }
                    } else if j.connection().datagram_send_buffer_space() < limit {
                        return 0;
                    }
                }
                j.credit.fast_available()
            }
            _ => 0,
        }
    }

    #[cfg(debug_assertions)]
    fn congested(&self, player: u32) -> bool {
        let Some(capacity) = *crate::convoy::BODY_RATE_BUFFER else { return false };
        let Some(j) = self.0.player(player) else { return false };
        let connection = j.connection();
        let free = connection.datagram_send_buffer_space();
        let slow = fast_lane::congested(capacity, free, || connection.min_rtt());
        if slow {
            println!("macca-body-pressure {player} {free}");
        }
        slow
    }

    fn batch_max(&self, player: u32) -> usize {
        match self.0.player(player) {
            Some(j) if !j.gone() => fast_lane::batch_max(&j.connection()),
            _ => 0,
        }
    }
}

/// Les flux qu'un joueur ouvre vers son serveur : le contrôle, les scripts, les fichiers.
const PLAYER_STREAMS: u32 = 3;

/// La configuration de QUIC d'un bout ; `allowed_stream` : les flux que l'autre côté peut ouvrir.
pub(crate) fn transport(r: &Settings, allowed_stream: u32) -> Result<quinn::TransportConfig, String> {
    let mut t = quinn::TransportConfig::default();
    t.max_concurrent_bidi_streams(VarInt::from_u32(allowed_stream));
    t.max_concurrent_uni_streams(VarInt::from_u32(0));
    let (at_player, to_player) = (allowed_stream == 0, allowed_stream == PLAYER_STREAMS);
    // Chez le joueur, tous les fichiers du serveur arrivent par un seul flux : 256 Kio en vol, à cent millisecondes, c'était deux mébioctets et demi par seconde au plus.
    let window = if at_player { r.window.max(r.files_window) } else { r.window };
    t.stream_receive_window(VarInt::from_u32(window));
    t.receive_window(VarInt::from_u32(window.saturating_mul(2)));
    t.send_window(u64::from(r.window.saturating_mul(2).max(if to_player { r.files_window } else { 0 })));
    let inactivity = quinn::IdleTimeout::try_from(r.inactivity_delay).map_err(|e| format!("idle timeout: {e}"))?;
    t.max_idle_timeout(Some(inactivity));
    t.keep_alive_interval(Some(r.heartbeat));
    // Les datagrammes portent la voie rapide ; sous congestion, QUIC jette les plus vieux.
    t.datagram_receive_buffer_size(Some(64 << 10));
    let capacity = if allowed_stream == 0 {
        fast_lane::SEND_BUFFER
    } else if crate::SERVER_DATAGRAM_RANGE.contains(&r.server_datagram_bytes) {
        r.server_datagram_bytes
    } else {
        return Err(format!("invalid server datagram buffer size: {}", r.server_datagram_bytes));
    };
    t.datagram_send_buffer_size(capacity);
    #[cfg(debug_assertions)]
    if allowed_stream != 0 {
        crate::convoy::configure(&mut t);
    }
    match r.congestion {
        crate::Congestion::Cubic => {
            let inner = Arc::new(quinn::congestion::CubicConfig::default());
            t.congestion_controller_factory(Arc::new(crate::steady::SteadyConfig { inner, playing: to_player.then(|| u64::from(r.window)) }))
        }
        crate::Congestion::Bbr => t.congestion_controller_factory(Arc::new(quinn::congestion::BbrConfig::default())),
    };
    Ok(t)
}

/// L'entrée du serveur, avant tout travail : beaucoup de poignées de main à la fois
/// (une avalanche de fausses connexions) ou trop de tentatives sous une même IP, l'adresse prouve d'abord qu'elle reçoit ; si elle le prouve et
/// insiste, elle est ignorée et notée. Une adresse falsifiée ne ferme donc la porte à personne. Larges par défaut : un joueur honnête ne le voit jamais.
async fn accept(point: quinn::Endpoint, shared: Arc<Shared>) {
    while let Some(arrival) = point.accept().await {
        if shared.stop.load(Relaxed) {
            arrival.refuse();
            continue;
        }
        let (address, proven) = (arrival.remote_address(), arrival.remote_address_validated());
        let verdict = if !proven && shared.handshakes.load(Relaxed) >= shared.settings.validate_above {
            Attempt::Prove
        } else {
            shared.attempts.lock().unwrap_or_else(|e| e.into_inner()).check(address.ip(), proven, Instant::now())
        };
        match verdict {
            Attempt::Allow => {}
            Attempt::Prove => {
                if let Err(e) = arrival.retry() {
                    e.into_incoming().ignore();
                }
                continue;
            }
            Attempt::Ignore(quiet) => {
                if let Some(quiet) = quiet {
                    tracing::warn!("{}", macca_locales::say("network_attempts", &[&address.ip(), &quiet]));
                }
                arrival.ignore();
                continue;
            }
        }
        shared.handshakes.fetch_add(1, Relaxed);
        tokio::spawn(connection(arrival, shared.clone()));
    }
}

type Stream = (SendStream, RecvStream);

/// Ce que la poignée de main a admis.
enum Admission {
    /// Un joueur neuf : sa session est faite (sa première connexion), ses flux ouverts.
    New { player: Arc<Player>, connection: quinn::Connection, control: Stream, scripts: Stream, files: Option<Stream> },
    /// Un joueur qui reprend sa session : la demande est lue et le jeton reconnu ; la session ne change qu'ensuite
    /// ([`resume`]), hors du délai de la poignée de main.
    Resume {
        player: Arc<Player>,
        connection: quinn::Connection,
        control: Stream,
        scripts: Stream,
        files: Option<Stream>,
        request: stream::Resume,
    },
    /// Une sonde : elle a eu sa réponse.
    Probe,
    /// Un lanceur qui télécharge avant d'entrer.
    Download { connection: quinn::Connection, control: Stream },
}

/// Une connexion, de la poignée de main à la session qu'elle porte.
async fn connection(arrival: quinn::Incoming, shared: Arc<Shared>) {
    let address = arrival.remote_address();
    let handshake = tokio::time::timeout(shared.settings.handle_delay, main_handle(arrival, &shared)).await;
    shared.handshakes.fetch_sub(1, Relaxed);
    let admission = match handshake {
        Ok(Ok(admitted)) => admitted,
        Ok(Err(e)) => {
            tracing::info!("{}", macca_locales::say("network_refused", &[&address, &e]));
            return;
        }
        Err(_) => {
            // (La connexion en cours est lâchée avec la poignée de main : QUIC la ferme.)
            tracing::info!("{}", macca_locales::say("network_slow", &[&address]));
            return;
        }
    };
    match admission {
        Admission::Probe => tracing::debug!("réseau : sonde de {address}, répondue"),
        Admission::Download { connection, control } => {
            if let Err(e) = crate::download::serve(&shared, &connection, control).await {
                tracing::debug!("réseau : {address} ne télécharge pas : {e}");
            }
        }
        Admission::New { player, connection, control, scripts, files } => {
            let id = player.id;
            if files.is_some() {
                tracing::info!("{}", macca_locales::say("player_loading", &[&id, &address]));
            } else if player.away {
                tracing::info!("{}", macca_locales::say("player_knocks", &[&id, &address]));
            } else {
                tracing::info!("{}", macca_locales::say("player_connected", &[&id, &address]));
            }
            start_link(&player, &shared, connection, control, scripts, files, Start::First);
            let most = if player.away { shared.settings.handle_delay } else { shared.settings.loading_delay };
            if !most.is_zero() {
                tokio::spawn(expect_a_name(Arc::downgrade(&player), shared, most));
            }
        }
        Admission::Resume { player, connection, control, scripts, files, request } => {
            resume(player, shared, connection, control, scripts, files, request).await;
        }
    }
}

/// Un joueur admis dit qui il est : son lanceur aussitôt, son jeu une fois le monde chargé. Sans un mot ni un morceau de fichier pris pendant `most`, il rend sa place.
async fn expect_a_name(player: Weak<Player>, shared: Arc<Shared>, most: Duration) {
    const STEPS: u32 = 10;
    let silent = || player.upgrade().filter(|p| !p.gone() && !p.introduced());
    let (mut taken, mut idle) = (0, 0);
    while idle < STEPS {
        tokio::time::sleep(most / STEPS).await;
        let Some(p) = silent() else { return };
        let now = p.counters.chunks.load(Relaxed);
        idle = if std::mem::replace(&mut taken, now) == now { idle + 1 } else { 0 };
    }
    let Some(p) = silent() else { return };
    let reason = if p.away { SILENT } else { NEVER_READY };
    tracing::info!("{}", macca_locales::say("player_never_ready", &[&p.id, &most.as_secs(), &reason]));
    p.close(&shared, Closing::Kick, reason, reason.to_owned());
}

/// Ce que l'écrivain d'une connexion fait d'abord.
enum Start {
    /// La première connexion de la session : le premier contenu, complet, avant tout message.
    First,
    /// Une reprise : le contenu remis de nouveau si le joueur ne l'a pas prêt, puis les trames qu'il n'a pas reçues.
    Resume { resend: Vec<crate::broadcast::Frame>, ready: u64 },
}

/// Lance les tâches d'une connexion de la session : son écrivain et son lecteur (gardés dans le lien), le service des
/// fichiers, et la veille qui voit la connexion tomber.
fn start_link(
    player: &Arc<Player>,
    shared: &Arc<Shared>,
    connection: quinn::Connection,
    control: Stream,
    scripts: Stream,
    files: Option<Stream>,
    start: Start,
) {
    let number = player.link().number;
    let (send_control, reception_control) = control;
    if let Some(files) = files {
        tokio::spawn(serve_files(player.clone(), shared.clone(), files));
    }
    let writer =
        tokio::spawn(write(player.clone(), shared.clone(), connection.clone(), send_control, scripts.0, start));
    let (reading, read_out) = tokio::sync::oneshot::channel::<()>();
    let reader = tokio::spawn({
        let (player, shared) = (player.clone(), shared.clone());
        async move {
            read(player, shared, number, scripts.1).await;
            drop(reading);
        }
    });
    // Celui qui attend dans son lanceur n'a ni voix ni pose à donner.
    let datagrams = (!player.away).then(|| tokio::spawn(read_datagrams(player.clone(), shared.clone(), number, connection.clone())));
    {
        let mut link = player.link();
        if link.number == number {
            link.tasks.extend([writer, reader].into_iter().chain(datagrams));
        }
    }
    tokio::spawn(watch(player.clone(), shared.clone(), number, connection, reception_control, read_out));
}

/// La veille d'une connexion : tombée d'elle-même, la session attend son joueur ; fermée exprès (départ, expulsion,
/// faute), la session finit. Une connexion remplacée par une reprise ne compte plus.
async fn watch(
    player: Arc<Player>,
    shared: Arc<Shared>,
    number: u64,
    connection: quinn::Connection,
    control: RecvStream,
    read_out: tokio::sync::oneshot::Receiver<()>,
) {
    // Le flux de contrôle reste ouvert pour la suite : il vit avec la connexion.
    let error = connection.closed().await;
    drop(control);
    let (closing, reason) = stream::reason_of(&error);
    let delay = shared.settings.resume_delay;
    let resumable = !delay.is_zero() && stream::resumable(&error) && !player.gone() && !shared.stop.load(Relaxed);
    {
        // Une reprise au même instant : la session rétablie ne doit pas repasser pour perdue.
        let link = player.link();
        if link.number != number {
            return;
        }
        if resumable {
            *player.wait() = Some(Instant::now());
        }
    }
    if resumable {
        tracing::info!("{}", macca_locales::say("player_cut", &[&player.id, &reason, &format_args!("{:.0}", delay.as_secs_f64())]));
        tokio::spawn(expire(player, shared, number, reason));
        return;
    }
    // Il s'en va de lui-même : tout ce qu'il a dit est arrivé avant la fermeture, son départ compris. Le lecteur le rend, puis finit ; sans l'attendre, ses derniers messages se perdaient.
    if closing == Some(Closing::End) && !player.gone() && !shared.stop.load(Relaxed) {
        player.gives_place(&shared);
        player.output.finish(End { closing: Closing::End, reason: reason.clone(), clear: false });
        let _ = tokio::time::timeout(LAST_WORDS, read_out).await;
    }
    finish(&player, &shared, reason);
}

/// La session finit : le départ (une seule fois), la file sortante fermée.
fn finish(player: &Player, shared: &Shared, reason: String) {
    player.leave(shared, reason.clone());
    player.output.finish(End { closing: Closing::End, reason: reason.clone(), clear: false });
    player.place.notify_one();
    tracing::info!("{}", macca_locales::say("player_gone", &[&player.id, &reason]));
}

/// La fin de l'attente d'une session : si son joueur n'est pas revenu (sa connexion `number` est toujours la dernière),
/// son départ part, avec la raison de la coupure.
async fn expire(player: Arc<Player>, shared: Arc<Shared>, number: u64, reason: String) {
    tokio::time::sleep(shared.settings.resume_delay).await;
    let _resume_lock = player.resume.lock().await;
    if player.link().number != number || player.gone() {
        return;
    }
    tracing::info!("{}", macca_locales::say("player_not_back", &[&player.id, &format_args!("{:.0}", shared.settings.resume_delay.as_secs_f64())]));
    finish(&player, &shared, reason);
}

/// La reprise d'une session par une nouvelle connexion : la connexion d'avant est fermée et ses tâches finissent ; la
/// nouvelle prend sa place, le jeton change, et chaque côté renvoie ce que l'autre n'a pas reçu.
async fn resume(
    player: Arc<Player>,
    shared: Arc<Shared>,
    connection: quinn::Connection,
    control: Stream,
    scripts: Stream,
    files: Option<Stream>,
    request: stream::Resume,
) {
    let id = player.id;
    let _resume_lock = player.resume.lock().await;
    // (De nouveau sous le verrou : une autre reprise a pu passer entre-temps et changer le jeton.)
    if player.gone() || !player.just_token(&request.token) || !player.sequence.can_resume(request.received_count) {
        tracing::info!("{}", macca_locales::say("resume_too_late", &[&id]));
        connection.close(VarInt::from_u32(Closing::Resume.code()), REFUSED_RESUME.as_bytes());
        return;
    }
    let token = match Token::draw() {
        Ok(j) => j,
        Err(e) => {
            tracing::warn!("{}", macca_locales::say("resume_failed", &[&id, &e]));
            connection.close(VarInt::from_u32(Closing::Resume.code()), REFUSED_RESUME.as_bytes());
            return;
        }
    };
    // La nouvelle connexion prend la place de l'autre ; l'autre se ferme, et ses tâches finissent (ce qui est arrivé
    // par elle est alors compté pour de bon).
    let presented = player.introduced();
    if presented {
        crate::steady::entered(&connection);
    }
    let old = {
        let mut past = shared.past();
        let mut link = player.link();
        if !link.counted {
            past.add(&link.connection);
        }
        let mut bindings = std::mem::take(&mut link.bindings);
        if presented {
            bindings.clear();
        } else {
            bindings.extend(player_identity::binding(&connection, player_identity::PLAY));
            bindings.drain(..bindings.len().saturating_sub(BINDINGS_MAX));
        }
        let new = Link {
            counted: link.counted,
            number: link.number + 1,
            #[cfg(debug_assertions)]
            spacing: crate::convoy::Spacing::default(),
            #[cfg(debug_assertions)]
            progress: crate::convoy::Progress::default(),
            connection: connection.clone(),
            address: connection.remote_address(),
            bindings,
            tasks: Vec::new(),
        };
        std::mem::replace(&mut *link, new)
    };
    old.connection.close(VarInt::from_u32(Closing::Resume.code()), b"replaced by a resumed connection");
    for task in old.tasks {
        let _ = task.await;
    }
    // Les poses d'avant la coupure ne servent plus.
    player.arrivals().clear();
    // Le nouveau jeton ; celui présenté reste reçu jusqu'à ce que le joueur envoie quelque chose par la nouvelle
    // connexion (la réponse peut se perdre en route).
    *player.token.lock().unwrap_or_else(|e| e.into_inner()) = token.hash();
    *player.token_before.lock().unwrap_or_else(|e| e.into_inner()) = Some(request.token.hash());
    let expected = player.wait().take().map(|from| from.elapsed());
    player.resumes.fetch_add(1, Relaxed);
    // La couche l'apprend avant tout message de la nouvelle connexion (ses tâches ne sont pas encore lancées) : le
    // temps sans nouvelles du joueur, celui de la connexion tenue pour morte compris.
    if shared.tracked_resumes.load(Ordering::Acquire) {
        shared.resumes().push_back((id, expected.unwrap_or_default() + shared.settings.inactivity_delay));
        shared.pending_resumes.fetch_add(1, Ordering::AcqRel);
        shared.wake();
    }
    let resend = player.sequence.to_resend(request.received_count).unwrap_or_default();
    let response = stream::AcceptedResume {
        player: id,
        received_count: player.sequence.initial_ack(),
        token,
        ms_delay: shared.ms_resume_delay(),
    };
    let (mut send_control, reception_control) = control;
    let mut wrap_frame = stream::accepted_resume(&response);
    // (Si la réponse ne part pas, la connexion est déjà tombée : sa veille remet la session en attente.)
    let _ = send_control.write_all(&wrap_frame).await;
    macca_resources::source::erase(&mut wrap_frame);
    tracing::info!("{}", macca_locales::say("resumed", &[&id, &connection.remote_address(), &expected.map_or_else(|| macca_locales::say("resumed_no_cut", &[]), |d| macca_locales::say("resumed_after", &[&format_args!("{:.1}", d.as_secs_f64())])), &resend.len()]));
    let start = Start::Resume { resend, ready: request.content };
    start_link(&player, &shared, connection, (send_control, reception_control), scripts, files, start);
}

/// La poignée de main : un joueur neuf admis (sa session faite), une reprise reconnue, ou une sonde répondue.
async fn main_handle(arrival: quinn::Incoming, shared: &Arc<Shared>) -> Result<Admission, String> {
    let r = &shared.settings;
    let (from, proven) = (arrival.remote_address().ip(), arrival.remote_address_validated());
    let connection = arrival.accept().map_err(|e| e.to_string())?.await.map_err(|e| stream::reason_of(&e).1)?;
    if !proven {
        shared.attempts.lock().unwrap_or_else(|e| e.into_inner()).finished(from, Instant::now());
    }
    let refuse = |closing: Closing, reason: String| {
        connection.close(VarInt::from_u32(closing.code()), stream::short_reason(&reason));
        reason
    };
    let (mut send, mut reception) = connection.accept_bi().await.map_err(|e| stream::reason_of(&e).1)?;
    let kind = stream::read_kind(&mut reception).await.map_err(|e| format!("{e:?}"))?;
    if kind != stream::CONTROL_STREAM {
        return Err(refuse(Closing::Protocol, format!("protocol error: unexpected first stream ({kind})")));
    }
    let mut buffer = Vec::new();
    stream::read(&mut reception, &mut buffer, stream::MAX_HANDLE).await.map_err(|e| format!("{e:?}"))?;
    let (protocol, version, options) = stream::read_bonjour(&buffer).map_err(|e| refuse(Closing::Protocol, e))?;
    if agreement::negotiated(&connection) {
        // Le nôtre part tout de suite : un joueur que l'on refuse sait ainsi pourquoi.
        send.write_all(&r.announces.frame()).await.map_err(|e| e.to_string())?;
        let theirs = Announcement::receive(&mut reception).await.map_err(|e| refuse(Closing::Protocol, format!("protocol error: {e:?}")))?;
        agreement::agree(&r.announces, &theirs).map_err(|e| refuse(Closing::Version, e))?;
    } else if version != frame::VERSION {
        return Err(refuse(Closing::Version, agreement::refusal(r.announces.newest, frame::VERSION, protocol, version)));
    } else {
        // Un joueur d'avant la 0.8.2 : un seul protocole, celui de son bonjour.
        agreement::agree(&r.announces, &Announcement::before(protocol)).map_err(|e| refuse(Closing::Version, e))?;
    }
    if options & !stream::OPTIONS != 0 {
        return Err(refuse(Closing::Protocol, format!("protocol error: unknown handshake options ({options})")));
    }
    // Une IP bannie (par un admin, `ban`) : renvoyée dès la poignée de main, avant toute place, tout numéro et tout
    // envoi des ressources, avec la raison du ban. La sonde du lanceur répond toujours (la liste des serveurs).
    if options & stream::PROBE_OPTION == 0
        && let Some(message) = shared.banned_message(connection.remote_address().ip())
    {
        tracing::info!("{}", macca_locales::say("network_banned", &[&connection.remote_address().ip()]));
        return Err(refuse(Closing::Kick, message));
    }
    // Une sonde reçoit sa réponse et s'en va, sans place ni numéro.
    if options & stream::PROBE_OPTION != 0 {
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let ((players, waiting), slots) = (shared.crowd(), r.max_players);
        let room = shared.limit().saturating_sub((players + waiting).max(slots));
        send.write_all(&stream::probe_response(count(players), count(slots))).await.map_err(|e| e.to_string())?;
        // Un lanceur d'avant s'en va après la première trame : l'écriture de la suite peut échouer sans dommage.
        let _ = send.write_all(&stream::probe_game(&r.game_version)).await;
        let _ = send.write_all(&stream::probe_waiting(count(waiting), count(room))).await;
        if shared.filtered.load(Relaxed) {
            let _ = send.write_all(&stream::probe_filtered()).await;
        }
        let _ = send.write_all(&stream::probe_succession(&r.succession)).await;
        let _ = send.finish();
        let _ = tokio::time::timeout(Duration::from_secs(1), send.stopped()).await;
        connection.close(VarInt::from_u32(Closing::End.code()), b"probe answered");
        return Ok(Admission::Probe);
    }
    if options == stream::DOWNLOAD_OPTION {
        return Ok(Admission::Download { connection, control: (send, reception) });
    }
    let with_content = options & stream::CONTENT_OPTION != 0;
    let away = options & stream::WAIT_OPTION != 0;
    // Attendre se demande seul ; prendre la place d'un lanceur, avec les fichiers.
    let seated = options & stream::SEAT_OPTION != 0;
    if (away && options != stream::WAIT_OPTION) || (seated && options != stream::SEAT_OPTION | stream::CONTENT_OPTION) || options & stream::DOWNLOAD_OPTION != 0 {
        return Err(refuse(Closing::Protocol, format!("protocol error: unexpected handshake options ({options})")));
    }
    if with_content && shared.content.is_none() {
        return Err(refuse(
            Closing::Protocol,
            "this server does not send resources: connect with your own resources".to_owned(),
        ));
    }
    // Une reprise. Sa demande suit le bonjour ; les flux des scripts et des fichiers sont
    // ouverts aussitôt par le joueur. La session ne change qu'une fois tout cela lu ([`resume`]).
    if options & stream::RESUME_OPTION != 0 {
        stream::read(&mut reception, &mut buffer, stream::MAX_HANDLE).await.map_err(|e| format!("{e:?}"))?;
        let request = stream::read_resume(&buffer).map_err(|e| refuse(Closing::Protocol, e))?;
        macca_resources::source::erase(&mut buffer);
        let player = shared.players().get(&request.player).cloned();
        // Une session finie ou inconnue, un jeton qui n'est pas le sien, ou une reprise qui ne prend pas ses ressources
        // comme sa session : refusé, sans dire lequel (le journal du serveur le dit).
        let why = match &player {
            None => Some("unknown or finished session"),
            Some(j) if j.gone() => Some("finished session"),
            Some(j) if !j.just_token(&request.token) => Some("wrong or expired token"),
            Some(j) if j.with_content != with_content => Some("not the same kind of connection"),
            Some(j) if !j.sequence.can_resume(request.received_count) => Some("received count out of range"),
            Some(_) => None,
        };
        if let Some(why) = why {
            tracing::info!("{}", macca_locales::say("resume_refused", &[&request.player, &connection.remote_address(), &why]));
            return Err(refuse(Closing::Resume, REFUSED_RESUME.to_owned()));
        }
        let Some(player) = player else { return Err(refuse(Closing::Resume, REFUSED_RESUME.to_owned())) };
        let (scripts, files) = accept_stream(&connection, with_content, &refuse).await?;
        return Ok(Admission::Resume { player, connection, control: (send, reception), scripts, files, request });
    }
    let closed = shared.closed.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if let Some(message) = closed {
        tracing::info!("{}", macca_locales::say("network_retired", &[&connection.remote_address(), &message]));
        return Err(refuse(Closing::Kick, message));
    }
    // Le jeu de celui qui attendait dans son lanceur : il prend sa place, déjà comptée.
    let waiter = if seated {
        stream::read(&mut reception, &mut buffer, stream::MAX_SEAT).await.map_err(|e| format!("{e:?}"))?;
        let request = stream::read_seat(&buffer).map_err(|e| refuse(Closing::Protocol, e))?;
        macca_resources::source::erase(&mut buffer);
        match shared.waiter(&connection, &request) {
            Ok(waiter) => Some(waiter),
            Err(why) => {
                tracing::info!("{}", macca_locales::say("resume_refused", &[&request.player, &connection.remote_address(), &why]));
                return Err(refuse(Closing::Resume, REFUSED_RESUME.to_owned()));
            }
        }
    } else {
        None
    };
    let mut place = None;
    if waiter.is_none() {
        place = Some(Place { admitted: &shared.admitted, kept: false });
        if shared.admitted.fetch_add(1, Relaxed) >= shared.limit() {
            return Err(refuse(Closing::Full, macca_resources::transport::full(r.max_players)));
        }
    }
    let admitted = async {
        let id = match &waiter {
            Some(waiter) => waiter.id,
            None => shared.number().ok_or_else(|| refuse(Closing::Full, "no player number left".to_owned()))?,
        };
        let token = Token::draw().map_err(|e| refuse(Closing::Stop, e))?;
        let mut wrap_frame = stream::welcome(id, &token, shared.ms_resume_delay());
        let written = send.write_all(&wrap_frame).await;
        macca_resources::source::erase(&mut wrap_frame);
        written.map_err(|e| e.to_string())?;
        let (scripts, files) = accept_stream(&connection, with_content, &refuse).await?;
        let reliable_bytes = r.bytes_queue;
        #[cfg(debug_assertions)]
        let reliable_bytes = crate::convoy::reliable_limit(reliable_bytes);
        let player = Arc::new(Player {
            id,
            link: Mutex::new(Link {
                number: 1,
                #[cfg(debug_assertions)]
                spacing: crate::convoy::Spacing::default(),
                #[cfg(debug_assertions)]
                progress: crate::convoy::Progress::default(),
                connection: connection.clone(),
                address: connection.remote_address(),
                bindings: player_identity::binding(&connection, player_identity::PLAY).into_iter().collect(),
                counted: false,
                tasks: Vec::new(),
            }),
            output: OutgoingQueue::new(r.messages_queue, r.bytes_queue).arriving_with(r.arrival_bytes),
            input: Mutex::new(Incoming {
                queue: VecDeque::new(),
                bytes: 0,
                departure: None,
                finished: false,
                listed: false,
                deaf: false,
            }),
            place: Notify::new(),
            welcomed: AtomicBool::new(false),
            counters: Counters::default(),
            with_content,
            away,
            restored: Mutex::new(None),
            owed: Mutex::new(None),
            sequence: Sequence::new(r.messages_queue, reliable_bytes),
            token: Mutex::new(token.hash()),
            token_before: Mutex::new(None),
            wait: Mutex::new(None),
            resume: tokio::sync::Mutex::new(()),
            resumes: AtomicU64::new(0),
            // Prouvée en prenant la place : elle compte dès le chargement.
            identity: Mutex::new(waiter.as_ref().and_then(|w| w.identity().clone())),
            arrival_identifiers: Mutex::new(None),
            left: Mutex::default(),
            off: AtomicBool::new(false),
            credit: Credit::new(r.bytes_per_second, r.burst),
            arrivals: Mutex::new(Arrivals::new(r.bytes_per_second, fast_lane::SERVER_QUEUE)),
            fast: FastLaneCounters::default(),
            reads_stop: AtomicU8::new(0),
            voice_cap: Mutex::new(crate::voice::player_cap()),
            hears: AtomicBool::new(false),
        });
        match &waiter {
            Some(waiter) => {
                // Le lanceur revient peut-être d'une coupure au même instant : sa reprise passe avant, ou plus du tout.
                let _resume_lock = waiter.resume.lock().await;
                if !shared.hand_over(waiter, &player) {
                    return Err(refuse(Closing::Resume, REFUSED_RESUME.to_owned()));
                }
            }
            None => drop(shared.players().insert(id, player.clone())),
        }
        Ok(Admission::New { player, connection: connection.clone(), control: (send, reception), scripts, files })
    }
    .await;
    if let Some(place) = &mut place {
        place.kept = admitted.is_ok();
    }
    admitted
}

/// Les flux qui suivent le contrôle : celui des scripts, et celui des fichiers pour un joueur qui prend ses ressources
/// au serveur.
async fn accept_stream(
    connection: &quinn::Connection,
    with_content: bool,
    refuse: &impl Fn(Closing, String) -> String,
) -> Result<(Stream, Option<Stream>), String> {
    let (scripts_send, mut reception_scripts) = connection.accept_bi().await.map_err(|e| stream::reason_of(&e).1)?;
    let kind = stream::read_kind(&mut reception_scripts).await.map_err(|e| format!("{e:?}"))?;
    if kind != stream::SCRIPTS_STREAM {
        return Err(refuse(Closing::Protocol, format!("protocol error: unexpected second stream ({kind})")));
    }
    let files = if with_content {
        let (files_send, mut files_reception) = connection.accept_bi().await.map_err(|e| stream::reason_of(&e).1)?;
        let kind = stream::read_kind(&mut files_reception).await.map_err(|e| format!("{e:?}"))?;
        if kind != stream::FILES_STREAM {
            return Err(refuse(Closing::Protocol, format!("protocol error: unexpected third stream ({kind})")));
        }
        Some((files_send, files_reception))
    } else {
        None
    };
    Ok(((scripts_send, reception_scripts), files))
}

/// L'écrivain d'une connexion : la file sortante au rythme du budget, et, pour un joueur qui prend ses ressources au
/// serveur, d'abord le contenu puis de nouveau à chaque marque. Chaque trame est gardée jusqu'à son accusé (mémoire
/// pleine : il attend) ; la connexion tombée, il s'arrête sans toucher à la file.
async fn write(
    player: Arc<Player>,
    shared: Arc<Shared>,
    connection: quinn::Connection,
    control: SendStream,
    scripts: SendStream,
    start: Start,
) {
    let mut outputs = Outputs { control, scripts };
    let credit = &player.credit;
    let compressed_events = crate::broadcast::negotiated(&connection);
    let content = shared.content.clone().filter(|_| player.with_content);
    match start {
        Start::First => {
            if let Some(c) = &content {
                // Le premier contenu : complet (après la fin du démarrage du serveur), et à jour.
                let generation = c.generation();
                if !restore_and_mark(&player, &connection, c, (generation, true), &mut outputs).await {
                    return;
                }
            }
        }
        Start::Resume { resend, ready } => {
            if content.is_some() && restore_still(&player, ready, &mut outputs.control).await.is_err() {
                return;
            }
            for frame in resend {
                // La reprise peut avoir négocié un autre format que la connexion précédente.
                let wire = frame.wire(compressed_events);
                if stream::write(&mut outputs.scripts, wire, credit).await.is_err() {
                    return;
                }
                player.counters.sent(wire.len());
            }
            let owed = *player.owed();
            if let (Some(c), Some(request)) = (&content, owed)
                && !restore_and_mark(&player, &connection, c, request, &mut outputs).await
            {
                return;
            }
        }
    }
    let closed = connection.closed();
    tokio::pin!(closed);
    let timer = tokio::time::sleep(Duration::ZERO);
    tokio::pin!(timer);
    let mut planned_ack = false;
    let mut arrival = Bucket::new(shared.settings.files_per_second, shared.settings.burst_files);
    // Un seul rappel en attente par destinataire. Les autres arrêts restent fiables.
    let echo = tokio::time::sleep(Duration::ZERO);
    tokio::pin!(echo);
    let mut pending = None;
    let end = loop {
        let place = player.sequence.has_room();
        tokio::select! {
            biased;
            // La connexion est perdue ou fermée : sa veille s'en occupe.
            _ = &mut closed => return,
            () = &mut timer, if planned_ack => {
                planned_ack = false;
                if let Some(n) = player.sequence.ack_to_send()
                    && stream::write(&mut outputs.scripts, &stream::ack(n), credit).await.is_err()
                {
                    return;
                }
            }
            () = player.sequence.ack_signal.notified(), if !planned_ack => {
                planned_ack = true;
                timer.as_mut().reset(tokio::time::Instant::now() + player.sequence.ack_delay());
            }
            () = &mut echo, if pending.is_some() => {
                if let Some(packet) = pending.take()
                    && let Some(reminder) = stop::reminder(&packet, &player.sequence, player.reads_stop.load(Relaxed), &shared.settings.limits, credit)
                {
                    fast_lane::send_stop(&connection, &player.fast, reminder);
                }
            }
            outgoing = player.output.next_or_arrival(), if place => match outgoing {
                Ok((OutgoingItem::Keys, _)) => {
                    let frames = match player.keys(&shared.settings.limits) {
                        Ok(frames) => frames,
                        Err(e) => {
                            tracing::error!("{}", macca_locales::say("keys_not_sent", &[&player.id, &e]));
                            connection.close(VarInt::from_u32(Closing::Stop.code()), b"the server could not send the keys of its resources");
                            return;
                        }
                    };
                    // Toutes notées avant la première écriture : une coupure au milieu les rend toutes à la reprise.
                    for frame in &frames {
                        player.sequence.note_frame(frame.clone());
                    }
                    for frame in &frames {
                        let wire = frame.wire(compressed_events);
                        // Elles ouvrent son arrivée, qui part au débit des fichiers.
                        if write_arrival(&mut outputs.scripts, wire, &mut arrival, shared.files.as_ref()).await.is_err() {
                            return;
                        }
                        player.counters.sent(wire.len());
                    }
                }
                Ok((OutgoingItem::Frame(frame), arriving)) => {
                    let number = player.sequence.note_frame(frame.clone());
                    let wire = frame.wire(compressed_events);
                    #[cfg(debug_assertions)]
                    crate::convoy::reliable(player.id, &player.sequence, &player.output, frame.len() - wire.len());
                    #[cfg(debug_assertions)]
                    crate::convoy::stream("write", player.id, &connection, number, wire.len());
                    let written = if arriving {
                        write_arrival(&mut outputs.scripts, wire, &mut arrival, shared.files.as_ref()).await
                    } else {
                        stream::write(&mut outputs.scripts, wire, credit).await
                    };
                    if written.is_err() {
                        return;
                    }
                    #[cfg(debug_assertions)]
                    crate::convoy::stream("admitted", player.id, &connection, number, wire.len());
                    player.counters.sent(wire.len());
                    if pending.is_none() && player.reads_stop.load(Relaxed) >= macca_sync::READS_SCENE
                        && let Some(packet) = stop::packet(number, frame.original(), &shared.settings.limits)
                        && connection.rtt() >= stop::MIN_RTT
                    {
                        pending = Some(packet);
                        echo.as_mut().reset(tokio::time::Instant::now() + stop::WAIT);
                    }
                }
                Ok((OutgoingItem::Content(generation), _)) => {
                    if let Some(c) = &content
                        && !restore_and_mark(&player, &connection, c, (generation, false), &mut outputs).await
                    {
                        return;
                    }
                }
                Err(end) => break end,
            },
            () = player.sequence.freed.notified(), if !place => {}
        }
    };
    if end.clear {
        let _ = outputs.scripts.finish();
        let _ = tokio::time::timeout(FLUSH_DELAY, outputs.scripts.stopped()).await;
    }
    connection.close(VarInt::from_u32(end.closing.code()), stream::short_reason(&end.reason));
}

/// Une trame de son arrivée, au débit des fichiers, le sien puis celui de tous : tant qu'il n'est pas entré, rien d'autre n'a besoin de sa ligne. Son crédit de joueur reste entier
/// pour la suite.
async fn write_arrival(stream: &mut SendStream, frame: &[u8], bucket: &mut Bucket, shared: Option<&Mutex<Bucket>>) -> Result<(), quinn::WriteError> {
    for chunk in frame.chunks(CHUNK) {
        bucket.pay(chunk.len()).await;
        pay_all(shared, chunk.len()).await;
        stream.write_all(chunk).await?;
    }
    Ok(())
}

/// Attend sa part du débit des fichiers de tous les joueurs. Le port web y puise aussi, hors du réseau : le verrou ne se tient jamais pendant l'attente.
async fn pay_all(shared: Option<&Mutex<Bucket>>, n: usize) {
    let wait = shared.map_or(Duration::ZERO, |s| s.lock().unwrap_or_else(|e| e.into_inner()).take(n));
    if !wait.is_zero() {
        tokio::time::sleep(wait).await;
    }
}

/// Ce qu'écrit l'écrivain d'un joueur : le flux de contrôle (le contenu) et celui des scripts (au crédit du joueur).
struct Outputs {
    control: SendStream,
    scripts: SendStream,
}

/// Remet au joueur le contenu de la demande (ou un plus récent) s'il a changé pour lui, puis la marque dans le flux
/// des scripts, gardée jusqu'à son accusé. Faux si la connexion est perdue ou fermée.
async fn restore_and_mark(
    player: &Player,
    connection: &quinn::Connection,
    content: &ServerContent,
    request: (u64, bool),
    s: &mut Outputs,
) -> bool {
    *player.owed() = Some(request);
    let given = restore(player, connection, content, request).await;
    // La marque est notée avant que rien ne s'écrive : coupé à partir d'ici, la reprise la rend, et le contenu avec elle ([`restore_still`]).
    let given = given.map(|p| {
        let mark = p.map(|p| (stream::mark(p.content.number), p));
        if let Some((mark, _)) = &mark {
            player.sequence.note(mark.clone());
        }
        *player.owed() = None;
        mark
    });
    let written = match given {
        Ok(None) => return true,
        Ok(Some((mark, p))) => match write_content(player, &p, &mut s.control).await {
            Ok(()) => return stream::write(&mut s.scripts, &mark, &player.credit).await.is_ok(),
            Err(reason) => reason,
        },
        Err(reason) => reason,
    };
    if connection.close_reason().is_none() {
        tracing::warn!("{}", macca_locales::say("content_not_given", &[&player.id, &written]));
        connection.close(VarInt::from_u32(Closing::Stop.code()), stream::short_reason(&written));
    }
    false
}

/// Le contenu de la demande `generation` ou un plus récent, s'il a changé pour ce joueur depuis le dernier remis ; `None` sinon. Il est le sien dès maintenant, avant
/// d'être écrit : il n'en demande rien avant de l'avoir lu.
async fn restore(
    player: &Player,
    connection: &quinn::Connection,
    content: &ServerContent,
    (generation, complete): (u64, bool),
) -> Result<Option<Arc<Preparation>>, String> {
    let mut subscriber = content.subscribe();
    let preparation = tokio::select! {
        p = content::wait(&mut subscriber, generation, complete) => p,
        _ = connection.closed() => return Err("connection closed".to_owned()),
    };
    let Some(preparation) = preparation else {
        return Err("the server could not prepare the resources (see its log)".to_owned());
    };
    let mut restored = player.restored();
    if let Some(before) = &*restored
        && (before.content.number >= preparation.content.number
            || before.content.resources == preparation.content.resources)
    {
        return Ok(None);
    }
    *restored = Some(preparation.clone());
    Ok(Some(preparation))
}

/// Le dernier contenu remis, de nouveau sur la nouvelle connexion si le joueur ne l'a pas prêt (`ready`) : sa
/// réception reprend, pour les seuls objets qui manquent.
async fn restore_still(player: &Player, ready: u64, control: &mut SendStream) -> Result<(), String> {
    let restored = player.restored().clone();
    match restored {
        Some(p) if p.content.number > ready => write_content(player, &p, control).await,
        _ => Ok(()),
    }
}

/// Le manifeste signé d'une préparation, sur le flux de contrôle, et ce que ce joueur a le droit de lire : tout s'il est accepté, sinon l'écran de chargement.
async fn write_content(player: &Player, preparation: &Preparation, control: &mut SendStream) -> Result<(), String> {
    let keys = if player.welcomed.load(Relaxed) { preparation.keys() } else { preparation.door_keys() };
    let mut wrap_frame = stream::content_frame(&preparation.manifest, &keys);
    let written = control.write_all(&wrap_frame).await;
    // (La trame porte les clés de la session.)
    macca_resources::source::erase(&mut wrap_frame);
    written.map_err(|e| e.to_string())?;
    player.counters.manifest(preparation.content.number);
    Ok(())
}

/// La demande suivante. Une seconde sans rien : le PC retrouve son horloge.
pub(crate) async fn next_request(requests: &mut RecvStream, request: &mut [u8], clock: &mut Option<crate::clock::Fine>) -> Result<(), ReadExactError> {
    let next = requests.read_exact(request);
    tokio::pin!(next);
    if let Ok(asked) = tokio::time::timeout(Duration::from_secs(1), &mut next).await {
        return asked;
    }
    *clock = None;
    next.await
}

/// Le flux des fichiers d'un joueur : chaque demande (une empreinte) reçoit sa réponse, dans l'ordre. Seules les
/// empreintes du dernier manifeste remis à ce joueur sont servies : aucun fichier du serveur n'y est jamais.
async fn serve_files(player: Arc<Player>, shared: Arc<Shared>, (mut send, mut reception): Stream) {
    let _ = send.set_priority(FILES_PRIORITY);
    let r = &shared.settings;
    let mut bucket = Bucket::new(r.files_per_second, r.burst_files);
    let (mut request, mut clock) = ([0u8; stream::REQUEST], None);
    loop {
        match next_request(&mut reception, &mut request, &mut clock).await {
            Ok(()) => {}
            // Le joueur a fini ses demandes, ou la connexion est perdue : celui qui la veille s'en occupe.
            Err(ReadExactError::FinishedEarly(0) | ReadExactError::ReadError(_)) => return,
            Err(ReadExactError::FinishedEarly(n)) => {
                let reason = format!("protocol error: file request cut after {n} bytes");
                player.close(&shared, Closing::Protocol, &reason, reason.clone());
                return;
            }
        }
        clock.get_or_insert_with(crate::clock::Fine::hold);
        let hash = Hash(request);
        let restored = player.restored().clone();
        let open = match restored {
            Some(p) if p.object_size(&hash).is_some() => {
                let read = tokio::task::spawn_blocking(move || p.open_object(&hash)).await;
                Some(read.ok().flatten().unwrap_or_else(|| Err("lecture interrompue".to_owned())))
            }
            _ => None,
        };
        let written = match open {
            Some(Ok((file, size))) => {
                let pay = |n| {
                    player.counters.chunks.fetch_add(1, Relaxed);
                    let all = shared.files.as_ref().map_or(Duration::ZERO, |all| all.lock().unwrap_or_else(|e| e.into_inner()).take(n));
                    bucket.take(n).max(all)
                };
                let sent = send_object(&mut send, pay, &request, file, size).await;
                if sent.is_ok() {
                    player.counters.object(size);
                    shared.files_sent.fetch_add(size, Relaxed);
                }
                sent
            }
            None => {
                player.counters.refuses_objects.fetch_add(1, Relaxed);
                tracing::debug!("réseau : le joueur {} demande un fichier hors de son manifeste : refusé", player.id);
                let header = stream::object_header(stream::OBJECT_OUTSIDE_MANIFEST, &request, 0);
                send.write_all(&header).await.map_err(|e| Outage::Network(e.to_string()))
            }
            Some(Err(e)) => {
                // L'objet est abîmé dans le cache : il est refait ; le joueur le redemandera.
                player.counters.refuses_objects.fetch_add(1, Relaxed);
                let id = player.id;
                tracing::warn!("{}", macca_locales::say("file_made_again", &[&id, &e]));
                if let Some(c) = shared.content.clone() {
                    let _ = tokio::task::spawn_blocking(move || c.repair(&hash)).await;
                }
                let header = stream::object_header(stream::UNAVAILABLE_OBJECT, &request, 0);
                send.write_all(&header).await.map_err(|e| Outage::Network(e.to_string()))
            }
        };
        match written {
            Ok(()) => {}
            Err(Outage::Network(e)) => {
                tracing::debug!("réseau : le flux des fichiers du joueur {} s'arrête ({e})", player.id);
                return;
            }
            Err(Outage::Disk(e)) => {
                // L'objet est parti à moitié : le flux ne se relit plus, la connexion se ferme.
                let id = player.id;
                tracing::warn!("{}", macca_locales::say("file_cut", &[&id, &e]));
                let reason = "the server could not read a resource file: try again";
                player.close(&shared, Closing::Stop, reason, format!("disconnected: {reason}"));
                return;
            }
        }
    }
}

/// Pourquoi un envoi d'objet s'arrête.
pub(crate) enum Outage {
    /// La connexion (perdue, fermée) : celui qui la veille s'en occupe.
    Network(String),
    /// Le disque du serveur, au milieu de l'objet.
    Disk(String),
}

/// Envoie un objet ouvert et vérifié : son en-tête, puis ses `size` octets, par morceaux lus sur le disque hors des fils du réseau. `pay` : combien attendre avant chacun.
pub(crate) async fn send_object(send: &mut SendStream, mut pay: impl FnMut(usize) -> Duration, hash: &[u8; 32], file: std::fs::File, size: u64) -> Result<(), Outage> {
    let network = |e: quinn::WriteError| Outage::Network(e.to_string());
    send.write_all(&stream::object_header(stream::SENT_OBJECT, hash, size)).await.map_err(network)?;
    let (mut file, mut rest) = (Some(file), size);
    while rest > 0 {
        let n = (CHUNK as u64).min(rest) as usize;
        let Some(mut f) = file.take() else { break };
        let read = tokio::task::spawn_blocking(move || {
            use std::io::Read;
            let mut chunk = vec![0u8; n];
            let done = f.read_exact(&mut chunk);
            (f, chunk, done)
        })
        .await
        .map_err(|e| Outage::Disk(e.to_string()))?;
        let (f, chunk, done) = read;
        done.map_err(|e| Outage::Disk(format!("the cache file ended early ({e})")))?;
        file = Some(f);
        let wait = pay(n);
        if !wait.is_zero() {
            tokio::time::sleep(wait).await;
        }
        send.write_all(&chunk).await.map_err(network)?;
        rest -= n as u64;
    }
    Ok(())
}

/// Le lecteur d'une connexion : les trames du flux des scripts, lues au rythme du budget du joueur, décodées sur un fil
/// du réseau et posées dans sa file entrante ; chaque trame remise est comptée pour l'accusé.
async fn read(player: Arc<Player>, shared: Arc<Shared>, number: u64, mut scripts_stream: RecvStream) {
    let limits = shared.settings.limits;
    let mut bucket = Bucket::new(shared.settings.bytes_per_second, shared.settings.burst);
    let mut buffer = Vec::new();
    let mut confirmed = false;
    loop {
        match stream::read(&mut scripts_stream, &mut buffer, limits.max_frame).await {
            Ok(()) => {}
            // Le joueur a fini son flux : sa connexion se ferme ensuite.
            Err(StreamReadError::End | StreamReadError::Cut(..)) => return,
            Err(StreamReadError::Protocol(e)) => {
                tracing::warn!("{}", macca_locales::say("player_protocol", &[&player.id, &e]));
                player.close(&shared, Closing::Protocol, &format!("protocol error: {e}"), format!("protocol error: {e}"));
                return;
            }
        }
        let weight = buffer.len() + stream::HEADER;
        player.counters.received(weight);
        if !confirmed {
            confirmed = true;
            player.confirm(number);
        }
        bucket.pay(weight).await;
        // Une trame du réseau : seul un accusé peut venir du joueur.
        if buffer.first() == Some(&stream::NETWORK) {
            let ack = match stream::read_network(&buffer) {
                Ok(Network::Ack(n)) => player.sequence.ack(n),
                Ok(Network::Mark(_)) => Err("protocol error: a content mark sent by a player".to_owned()),
                Err(e) => Err(format!("protocol error: {e}")),
            };
            if let Err(reason) = ack {
                tracing::warn!("{}", macca_locales::say("player_network_frame", &[&player.id, &reason]));
                player.close(&shared, Closing::Protocol, &reason, reason.clone());
                return;
            }
            continue;
        }
        let message = match frame::decode(&buffer, &limits, Direction::ToServer) {
            Ok(m) => m,
            Err(refusal) => {
                tracing::warn!("{}", macca_locales::say("player_frame", &[&player.id, &refusal]));
                let reason = format!("protocol error: frame refused ({refusal})");
                player.close(&shared, Closing::Protocol, &reason, reason.clone());
                return;
            }
        };
        let message = match message {
            // Les identifiants que le serveur vérifie, une seule fois : un message d'arrivée répété (renvoyé après une
            // reprise, ou envoyé en boucle) reprend les mêmes, sans refaire la signature.
            Message::Arrival { name, identifiers: declared } => {
                // Le lanceur démarre déjà la version du serveur : ce refus rattrape un jeu démarré autrement.
                if let Some(reason) = macca_resources::game_version::refusal(&shared.settings.game_version, &declared) {
                    tracing::info!("{}", macca_locales::say("player_sent_away", &[&player.id, &reason]));
                    player.close(&shared, Closing::Version, &reason, reason.clone());
                    return;
                }
                let (identifiers, again) = {
                    let mut first = player.arrival_identifiers.lock().unwrap_or_else(|e| e.into_inner());
                    let again = first.is_some();
                    // Une seule fois, elle aussi : se redire sans le vocal, puis avec, effacerait le silence qu'un script lui impose.
                    if !again {
                        player.hears.store(declared.iter().any(|i| i == crate::voice::HEARS), Relaxed);
                    }
                    (first.get_or_insert_with(|| player.verified_identifiers(&shared, &declared)).clone(), again)
                };
                // Il est dans le monde : ce qui reste de ses fichiers passe après le jeu.
                crate::steady::entered(&player.connection());
                // Ses autres places se regardent une fois, à la première présentation.
                let left = match if again { Ok(Vec::new()) } else { shared.one_place(&player) } {
                    Ok(left) => left,
                    Err(reason) => {
                        tracing::info!("{}", macca_locales::say("player_sent_away", &[&player.id, &reason]));
                        player.close(&shared, Closing::Kick, reason, reason.to_owned());
                        return;
                    }
                };
                player.left.lock().unwrap_or_else(|e| e.into_inner()).extend(left);
                Message::Arrival { name, identifiers }
            }
            // Le joueur dit qu'il part : son départ, puis la fin de la connexion.
            Message::Departure { reason } => {
                player.sequence.mark_received();
                player.leave(&shared, reason.clone());
                player.output.finish(End { closing: Closing::End, reason, clear: false });
                player.connection().close(VarInt::from_u32(Closing::End.code()), b"");
                return;
            }
            other => other,
        };
        if !player.enter(&shared, message, weight).await {
            return;
        }
        player.sequence.mark_received();
    }
}

/// Chaque datagramme vérifié attend le relais ; il finit avec la connexion.
async fn read_datagrams(player: Arc<Player>, shared: Arc<Shared>, number: u64, connection: quinn::Connection) {
    while let Ok(datagram) = connection.read_datagram().await {
        if let Some((&crate::voice::KIND_VOICE, voice)) = datagram.split_first() {
            if player.link().number == number && !player.gone() && player.voice_cap.lock().unwrap_or_else(|e| e.into_inner()).take(datagram.len()) {
                shared.voices.put(player.id, voice);
            }
            continue;
        }
        player.deliver_fast(&shared, number, &datagram);
    }
}
