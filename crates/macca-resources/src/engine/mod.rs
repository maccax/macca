//! Le moteur d'un côté (client ou serveur) : un état Lua par ressource, leurs fils, événements, commandes et exports,
//! dans un ordre fixe. Règle du fichier : aucun emprunt d'une cellule du moteur n'est gardé pendant un appel à Lua,
//! qui peut rappeler le moteur à tout moment ou lancer un finaliseur à n'importe quelle allocation.

mod api;
mod bags;
mod entities;
mod fast;
mod fixes;
mod flow;
mod format;
mod js;
mod lent;
mod markers;
mod names;
mod owned;
mod connecting;
mod plates;
mod portraits;
mod profile;
pub(crate) use profile::profiling;
mod remote;
mod database;
mod doors;
mod requests;
mod streaming;
mod texts;
mod view;
mod voice;
pub(crate) mod luau;
pub(crate) mod cleanup;
mod watch;
mod why;
mod afar;
mod notices;

pub use afar::{Afar, Decision, Visitor, Wish};
pub(crate) use fixes::NATIVES as FIXED_NATIVES;
pub(crate) use texts::NATIVES as TEXT_NATIVES;
pub(crate) use lent::NATIVES as LENT_NATIVES;
pub(crate) use markers::NATIVES as MARKER_NATIVES;
pub(crate) use view::NATIVES as VIEW_NATIVES;
#[cfg(test)]
pub(crate) use remote::NATIVES as SERVER_NATIVES;
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::rc::Rc;
use std::sync::Arc;

use mlua::thread::ThreadStatus;
use mlua::{Function, Lua, MultiValue, Thread, Value};

use crate::rights::{Directive, Rights, Verdict};
use crate::clock::Clock;
use crate::host::{Host, LocalPlayer};
use crate::keys::{Choices, Shortcut};
use crate::manifest::Manifest;
use crate::game_events;
use crate::sync::{EntitySync, PROPOSALS};
use crate::natives::{Entities, TableNatives};
use crate::settings::Settings;
use crate::traffic;
use crate::resmon::{ResmonLine, Measure};
use crate::scriptings::{Catalog, Configuration, Order, split, startup_plan};
use crate::output::Output;
use crate::transport::{Leaving, Target, Message, Origin, SERVER_SOURCE, Transport};
use crate::value::{Functions, Tools, ScriptValue, from_lua, to_lua};
use crate::visits::{self, Decided, Visits};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Client,
    Server,
}

/// L'événement par lequel le serveur écrit une ligne à la console F8 d'un joueur ; aucune ressource ne le reçoit.
pub(crate) const CONSOLE_EVENT: &str = "__macca:console";

/// Les commandes que le moteur connaît de lui-même : un joueur ne les lance qu'avec leur droit (`command.<name>`).
const ENGINE_COMMANDS: [&str; 8] = ["start", "ensure", "stop", "restart", "refresh", "set", "setr", "sets"];

/// Celles de la liste de droits, qui n'existent que côté serveur.
const RIGHTS_COMMANDS: [&str; 7] = ["add_ace", "remove_ace", "add_principal", "remove_principal", "test_ace", "list_aces", "list_principals"];

/// Un joueur dont aucun événement n'est refusé pendant ce temps ne noie plus le serveur.
const US_FLOOD_PAUSE: u64 = 2_000_000;

/// Une liste de droits écrite d'un coup, en lignes, au plus.
const RIGHTS_LINES: usize = 200;

/// Celles des fichiers du serveur.
const FILE_COMMANDS: [&str; 1] = ["exec"];

/// Celles des expulsions et des bannissements (`bans.rs`), côté serveur ; une ressource peut les remplacer par les
/// siennes (une commande de ressource passe avant celles du moteur).
const BAN_COMMANDS: [&str; 4] = ["kick", "ban", "unban", "bans"];
/// Celles qui parlent aux joueurs (`notices.rs`), côté serveur ; de même, une ressource peut avoir les siennes.
const NOTICE_COMMANDS: [&str; 2] = ["announce", "warn"];

/// Ce que des fichiers de réglages ont changé.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Applied {
    rights: usize,
    /// Les droits que ces fichiers ne donnent plus, repris.
    taken: usize,
    convars: usize,
    started: usize,
}

/// D'où vient un événement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    /// Déclenché de ce côté : `source` vaut `''`.
    Locale,
    /// Venu de l'autre côté par le transport : le joueur (côté serveur), 65535 (côté client).
    Network(u32),
    /// Déclenché par le moteur au nom d'un joueur (`playerJoining`, `playerDropped`) : `source` est le joueur, sans
    /// qu'il faille `RegisterNetEvent`.
    Player(u32),
}

/// Le plus gros fichier qui reçoit son code natif après son chargement : environ 3 ms de traduction dans un tick.
const NATIVE_MAX_BYTES: usize = 8 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    Startup,
    Running,
    /// Ses `onResourceStop` tournent ; ses fils n'auront plus de suite.
    Stopping,
    Stopped,
}

/// Ce qu'un fil est, pour dire où une erreur s'est produite.
#[derive(Clone, Debug)]
pub(crate) enum What {
    ScriptThread,
    Timer,
    Handler(Rc<str>),
    Command(Rc<str>),
    Export(Rc<str>),
    Reference,
}

/// Un passage dans une ressource, tel qu'on le dit : ce que c'était et la ligne où il s'est arrêté, ou le fichier qui se chargeait.
pub(crate) enum Passage<'a> {
    Thread(&'a What, Option<String>),
    Loading(&'a str),
}

impl fmt::Display for Passage<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Passage::Thread(what, Some(place)) => write!(f, "{what} that stopped at {place}"),
            Passage::Thread(what, None) => what.fmt(f),
            Passage::Loading(name) => write!(f, "loading {name}"),
        }
    }
}

impl fmt::Display for What {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            What::ScriptThread => f.write_str("a thread"),
            What::Timer => f.write_str("a timer"),
            What::Handler(name) => write!(f, "a handler for '{name}'"),
            What::Command(name) => write!(f, "command '{name}'"),
            What::Export(name) => write!(f, "export '{name}'"),
            What::Reference => f.write_str("a function called by another resource"),
        }
    }
}

/// La ligne où un fil s'est arrêté (`Wait`) ; `None` : il a fini, ou ce n'est pas du Lua.
fn stopped_at(co: &mlua::Thread) -> Option<String> {
    let co = co.state();
    for level in 0..8 {
        // SAFETY : un fil de cet état Lua, qui ne tourne pas ; les textes de `d` vivent autant que ses fonctions, sur sa pile.
        unsafe {
            let mut d: mlua::ffi::lua_Debug = std::mem::zeroed();
            if mlua::ffi::lua_getinfo(co, level, c"sl".as_ptr(), &raw mut d) == 0 {
                return None;
            }
            // `Wait` est à nous (`prelude.lua`) : la ligne du script est au-dessus.
            if d.currentline > 0 && !d.short_src.is_null() && std::ffi::CStr::from_ptr(d.short_src) != c"prelude" {
                return Some(format!("{}:{}", std::ffi::CStr::from_ptr(d.short_src).to_string_lossy(), d.currentline));
            }
        }
    }
    None
}

/// Qui attend le résultat d'un fil : le fil d'une autre ressource, garé sous ce jeton.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sequence {
    resource: u32,
    token: u64,
}

pub(crate) struct ScriptThread {
    /// Numéro de ClearTimeout. Zéro dès que le fil a commencé.
    number: u64,
    co: Thread,
    /// L'heure de reprise, en microsecondes de l'horloge.
    wake: u64,
    /// Pas avant ce tick (un fil créé ou mis en attente pendant un tick ne repasse pas dans le même).
    not_before: u64,
    what: What,
    sequence: Option<Sequence>,
}

/// Comment une reprise de fil s'est finie.
pub(crate) enum Issue {
    /// Le fil attend (une durée, ou un résultat) : il est rangé.
    Suspended,
    /// La ressource s'était arrêtée : le fil n'a pas tourné.
    Stopped { sequence: Option<Sequence> },
    Finished { values: MultiValue, sequence: Option<Sequence> },
    Error { message: String, sequence: Option<Sequence> },
}

/// La réponse à un appel chez une autre ressource.
pub(crate) enum Response {
    Finished(Vec<ScriptValue>),
    /// La fonction appelée attend : l'appelant attend avec elle, garé sous ce jeton.
    Wait(u64),
    Error(String),
}

#[derive(Default)]
struct Handlers {
    /// Déclaré par `RegisterNetEvent` : peut venir de l'autre côté.
    network: bool,
    list: Vec<(u64, Function)>,
}

/// Une ressource en marche d'un côté.
pub(crate) struct Resource {
    pub name: Rc<str>,
    /// Le numéro de cette mise en marche (un redémarrage en donne un autre).
    pub number: u32,
    pub manifest: Arc<Manifest>,
    pub state: Cell<State>,
    /// Ce qui précède ses lignes dans la console : `[name]`, ou `[name/server]`.
    label: String,
    pub lua: Lua,
    /// Son JavaScript, né à son premier fichier `.js`.
    js: OnceCell<Rc<js::Js>>,
    tools: OnceCell<Tools>,
    /// Les fils qui attendent une heure, dans l'ordre où ils se sont mis en attente.
    threads: RefCell<Vec<ScriptThread>>,
    /// Listes réutilisées à chaque tick. Un fil dû reste annulable jusqu'à son tour.
    buffers: RefCell<(Vec<Option<ScriptThread>>, Vec<ScriptThread>)>,
    wake_next: Cell<u64>,
    /// Les fils qui attendent un résultat, par jeton.
    parked: RefCell<HashMap<u64, ScriptThread>>,
    handlers: RefCell<HashMap<Rc<str>, Handlers>>,
    exports: RefCell<HashMap<String, Function>>,
    /// La garde : l'heure après laquelle le script en cours est coupé.
    deadline: Rc<Cell<u64>>,
    /// La garde a coupé le script en cours : son message, et combien de fois elle a demandé la main.
    outage: Rc<RefCell<Option<(String, u32)>>>,
    /// Ce qu'il a vraiment calculé, une fois son échéance passée.
    late: Rc<watch::Late>,
    /// Le temps passé dans ce tick, en microsecondes.
    micros_tick: Cell<u64>,
    /// Son passage le plus long de ce tick, et ce que c'était : pour l'alerte de budget.
    longest: RefCell<Option<(u64, String)>>,
    measure: RefCell<Measure>,
    /// La dernière alerte de budget (son heure) et les dépassements tus depuis.
    budget_alert: Cell<(u64, u32)>,
    /// Ses erreurs des dernières vingt-quatre heures.
    errors: RefCell<crate::resmon::LastDay>,
    /// Les anciens noms déjà signalés à la console.
    old_names_told: RefCell<std::collections::HashSet<String>>,
    /// Le dernier nom global que le script a demandé et qui n'existe pas, et ce que F8 en a déjà dit (`names.rs`).
    missing: RefCell<String>,
    hints: RefCell<HashMap<String, String>>,
    /// Les noms du jeu déjà regardés (`names.rs`).
    names_seen: RefCell<std::collections::HashSet<(names::Name, u32)>>,
    /// Le suivi du nettoyage de sa mémoire (`cleanup.rs`).
    tracked: OnceCell<Rc<cleanup::Tracked>>,
    /// Un de ses fichiers ne s'est pas chargé, ou pas jusqu'au bout.
    broken: Cell<bool>,
}

impl Resource {
    pub(crate) fn tools(&self) -> Option<&Tools> {
        self.tools.get()
    }

    fn running(&self) -> bool {
        self.state.get() != State::Stopped
    }

    fn note_wake(&self, wake: u64) {
        if wake < self.wake_next.get() {
            self.wake_next.set(wake);
        }
    }
}

#[derive(Clone)]
struct Command {
    resource: Rc<Resource>,
    function: Function,
    restricted: bool,
    name: Rc<str>,
}

#[derive(Clone, Debug)]
struct Convar {
    value: String,
    replicated: bool,
}

/// Une fonction d'une ressource que d'autres peuvent appeler.
struct Reference {
    resource: Rc<Resource>,
    function: Function,
    /// Les tables qui la portent dans les autres états Lua.
    carriers: u32,
}

#[derive(Default)]
struct Registry {
    table: HashMap<u64, Reference>,
    /// Rangées depuis le dernier balayage : celles que personne n'a prises sont retirées.
    new: Vec<u64>,
}

/// Une ressource en train de tourner : la pile dit qui a appelé qui, et à qui compter le temps.
struct Frame {
    resource: Rc<Resource>,
    start: u64,
    /// Le temps passé chez les ressources appelées depuis celle-ci.
    children: u64,
    previous_deadline: u64,
    previous_effort: watch::Effort,
    /// Le calcul du fil à l'entrée, si celle qui l'appelle est regardée par la garde.
    computed: Option<u64>,
}

/// Un joueur, vu du serveur.
#[derive(Clone, Debug)]
pub(crate) struct Player {
    incarnation: u64,
    pub name: String,
    pub identifiers: Vec<String>,
    /// La langue de son lanceur ([`crate::player_language`]).
    pub language: String,
    /// Son jeu sait lire un envoi étalé ([`crate::latent`]).
    latent: bool,
    /// Ce qu'il lui reste à envoyer tout de suite : événements, octets ; et l'heure du dernier calcul.
    tokens: f64,
    bytes: f64,
    time: u64,
    /// Le surplus du retour d'une coupure (événements, octets), jusqu'à `end_credit`.
    tokens_credit: f64,
    credit_bytes: f64,
    end_credit: u64,
    /// Ses événements sont refusés depuis, et refusé pour la dernière fois à.
    flood: Option<(u64, u64)>,
}

/// De quoi faire un moteur.
pub(crate) struct Setup {
    pub side: Side,
    pub settings: Settings,
    pub clock: Clock,
    pub output: Output,
    pub catalog: Arc<Catalog>,
    pub natives: Arc<TableNatives>,
    pub host: Option<Arc<dyn Host>>,
    pub transport: Option<Box<dyn Transport>>,
}

enum Arguments<'a> { Values(&'a [ScriptValue]), MessagePack(&'a [u8]) }

/// Une clé de l'état global, avec sa forme envoyée en msgpack : un joueur qui arrive la reçoit sans recodage.
struct Global {
    value: ScriptValue,
    key: Arc<str>,
    payload: Arc<[u8]>,
    /// Dite à tous les joueurs ; sinon, elle reste de ce côté.
    replicated: bool,
    /// Écrite par un joueur, pas par un script du serveur.
    by_player: bool,
}

impl Global {
    fn weight(&self) -> usize {
        self.key.len() + self.payload.len()
    }
}

/// Les clés de l'état global où le serveur range les noms des joueurs.
const NAME_KEYS: &str = "macca:player:";

fn name_key(player: u32) -> String {
    format!("{NAME_KEYS}{player}")
}

pub(crate) struct Engine {
    us_origin: u64,
    ticks: RefCell<Option<crate::time::Server>>,
    estimation: RefCell<Option<crate::time::Client>>,
    /// L'estimation publiée pour les autres fils du jeu.
    pub(crate) server_clock: crate::time::ServerClock,
    latent: RefCell<crate::latent::Latent>,
    probe_next: Cell<u64>,
    pub side: Side,
    pub settings: Settings,
    pub clock: Clock,
    pub output: Output,
    catalog: RefCell<Arc<Catalog>>,
    /// La taille de chaque script à sa dernière lecture, qui règle au redémarrage les blocs du code natif de sa
    /// ressource (`api::script_biggest`). Oubliée au `refresh`.
    read_sizes: RefCell<std::collections::HashMap<std::path::PathBuf, u64>>,
    /// Les fichiers chargés en bytecode qui attendent leur code natif : un par tick ([`Engine::native_turn`]).
    natives_pending: RefCell<std::collections::VecDeque<(std::rc::Weak<Resource>, mlua::Function)>>,
    natives: Arc<TableNatives>,
    host: Option<Arc<dyn Host>>,
    local_player: Option<LocalPlayer>,
    entities: RefCell<Entities>,
    transport: RefCell<Option<Box<dyn Transport>>>,
    /// Les ressources en marche, dans l'ordre de démarrage.
    active_resources: RefCell<Vec<Rc<Resource>>>,
    per_name: RefCell<HashMap<Rc<str>, Rc<Resource>>>,
    /// Les ressources arrêtées dont l'état Lua attend d'être détruit : jamais pendant qu'un de leurs scripts tourne.
    graveyard: RefCell<Vec<Rc<Resource>>>,
    /// Par événement, les ressources qui ont un gestionnaire ou une déclaration réseau.
    subscribers: RefCell<HashMap<Rc<str>, Vec<Rc<Resource>>>>,
    /// Les abonnements ont changé depuis la dernière demande au jeu, et les événements du jeu demandés.
    subscribers_changed: Cell<bool>,
    game_events: RefCell<(Vec<String>, bool)>,
    commands: RefCell<HashMap<String, Command>>,
    /// Les raccourcis (`RegisterKeyMapping`), les choix du joueur, et s'il faut redire la liste au menu.
    shortcuts: RefCell<Vec<Shortcut>>,
    key_choices: RefCell<Choices>,
    keys_changed: Cell<bool>,
    convars: RefCell<BTreeMap<String, Convar>>,
    /// L'état global (`GlobalState`) : écrit par le serveur, recopié chez les clients.
    global_state: RefCell<BTreeMap<String, Global>>,
    bags: bags::Bags,
    arrivals: connecting::Arrivals,
    /// L'arme de la partie de départ est encore à retirer ([`Settings::bare_hands`]).
    pub(crate) bare_hands: Cell<bool>,
    /// Une ressource apporte ses propres effets (`stream/`).
    own_effects: Cell<bool>,
    requests: requests::Requests,
    demands: database::Demands,
    voices: voice::Voices,
    created: entities::Created,
    /// Ce que chaque ressource a créé dans le jeu ([`owned`]).
    made: owned::Made,
    /// La dernière fois que le jeu a pris une demande de chemin.
    path_given: Cell<u64>,
    /// Les objets du monde sur l'écran desquels elle montre un film.
    screens: RefCell<HashMap<u32, Vec<[u64; 2]>>>,
    plates: plates::Plates,
    portraits: portraits::Portraits,
    doors: doors::Doors,
    texts: texts::Left,
    /// `macca-compat.dll`, si elle est là.
    lent: lent::Lent,
    /// Les modèles demandés, et les ressources qui les tiennent.
    models_asked: RefCell<HashMap<u32, Vec<u32>>>,
    /// La dernière touche venait de la manette.
    on_pad: Cell<bool>,
    references: RefCell<Registry>,
    /// Les références lâchées par le ramasse-miettes d'un état Lua, à décompter au ménage.
    to_free: RefCell<Vec<u64>>,
    stack: RefCell<Vec<Frame>>,
    /// Le temps du dernier passage fini, sans celui des ressources qu'il a appelées, en microsecondes.
    own: Cell<u64>,
    /// La garde : le fil qui arme la coupure du script en cours quand son échéance est passée (`None` : sans garde).
    watch: Option<Arc<watch::Watch>>,
    /// Une case par événement en cours de remise : `CancelEvent` coche la dernière.
    cancellations: RefCell<Vec<bool>>,
    cancelled_last: Cell<bool>,
    /// La plus proche des heures de reprise de tous les fils.
    wake_next: Cell<u64>,
    counter: Cell<u64>,
    tick_number: Cell<u64>,
    depth: Cell<u32>,
    /// Un script a tourné depuis le dernier ménage.
    work: Cell<bool>,
    budget: u64,
    /// Le dernier réveil du fil, et ce que la machine l'a fait attendre pendant ceux d'avant, depuis le dernier ménage : une ressource trop longue n'a peut-être fait que cela.
    woke: Cell<crate::clock::Mark>,
    held: Cell<u64>,
    /// Le nettoyage de la mémoire piloté, et son budget par tick.
    pilot: cleanup::Pilot,
    budget_gc: std::time::Duration,
    guard: u64,
    /// Les alertes qui se répètent (refus d'événements…) : l'heure de la dernière écrite et celles tues depuis.
    rare: RefCell<HashMap<String, (u64, u32)>>,
    /// Les joueurs à renvoyer au prochain tour, leurs événements ([`Engine::expel_floods`]).
    floods: RefCell<Vec<u32>>,
    /// Côté client : notre numéro chez le serveur (0 : pas admis).
    server_id: Cell<u32>,
    /// Côté serveur : les joueurs admis.
    players: RefCell<BTreeMap<u32, Player>>,
    /// Leurs numéros dans l'ordre, partagés par les envois à tous ; `None` : à refaire après une arrivée ou un départ.
    numbers: RefCell<Option<Arc<[u32]>>>,
    groups: RefCell<crate::world::Groups>,
    positions_tick: Cell<Option<u64>>,
    /// Côté serveur, la synchronisation des entités, si le programme serveur l'a branchée.
    sync: RefCell<Option<Rc<dyn crate::sync::EntitySync>>>,
    /// Côté serveur : à qui donner le catalogue refait par `refresh` (le client du même processus).
    on_catalog: RefCell<Option<Box<dyn Fn(Arc<Catalog>)>>>,
    /// Les valeurs gardées des ressources de ce côté (`SetResourceKvp`).
    pub(crate) kvp: crate::kvp::Kvp,
    /// Les ressources en train de démarrer, de la plus ancienne à la plus récente.
    startups: RefCell<Vec<String>>,
    /// Le joueur dont la commande est en train de se faire, 0 : aucun. Ce qu'elle donne lui est dit aussi.
    asked_by: Cell<u32>,
    /// Côté serveur, la liste de droits (`rights.rs`), remplie par les cfg et la console.
    pub(crate) rights: RefCell<Rights>,
    /// Les droits que chaque cfg a donnés à sa dernière lecture.
    given: RefCell<crate::rights::Given>,
    /// Côté serveur, les bannissements décidés par un admin ou un script (`bans.rs`), jamais automatiques.
    pub(crate) bans: RefCell<crate::bans::Bans>,
    /// Monte à chaque changement de ce que le relevé nomme (ressource, commande) : le relevé se republie aussitôt.
    generation: Cell<u64>,
    /// La dernière réception a rendu la main avant d'avoir tout lu ([`RECEPTION_MAX_US`]).
    interrupted_reception: Cell<bool>,
    /// Quelqu'un regarde chaque passage : l'enregistreur ([`profile`]), ou `why` ([`why`]).
    profiled: Cell<bool>,
    recording: RefCell<Option<profile::Recording>>,
    /// Quelqu'un compte ce que les ressources envoient aux joueurs ([`flow`]) ; et ce qui est compté.
    flowing: Cell<bool>,
    flow: RefCell<flow::Flow>,
    /// La ressource dont on cherche ce qui pèse, et ce que la dernière recherche a trouvé, à prendre.
    why: RefCell<Option<why::Why>>,
    found: Cell<Option<crate::resmon::Found>>,
    /// Ce qui est arrivé aux joueurs, à prendre ; toujours vide si personne n'en tient l'histoire.
    pub(crate) visits: RefCell<Visits>,
    /// Côté serveur : le numéro de la prochaine annonce ou du prochain avertissement ; les dernières annonces, et les avertissements que leur joueur n'a pas encore lus ([`notices`]).
    notice_number: Cell<u32>,
    announced: RefCell<std::collections::BTreeSet<u32>>,
    unread: RefCell<std::collections::BTreeSet<(u32, u32)>>,
    /// Côté joueur : les avertissements reçus, dont aucune ressource n'a encore dit qu'ils sont lus.
    to_confirm: RefCell<std::collections::BTreeSet<u32>>,
    /// L'administrateur de loin dont la commande tourne en ce moment ([`afar`]).
    visitor: RefCell<Option<Visitor>>,
    /// Le port de la console web ouverte de loin, dit par le surveillant qui la tient ; 0 : fermée.
    console: Cell<u16>,
    /// Le passage qui vient de finir : son début, sa durée avec ce qu'il a appelé, sa profondeur.
    passage: Cell<(u64, u64, u32)>,
}

/// Les démarrages de ressources imbriqués (une ressource qui en démarre une autre pendant son démarrage), au plus.
const NESTED_STARTUPS: usize = 16;

/// Côté serveur, en µs : au-delà, une réception rend la main, pour qu'une vague d'arrivées ne bloque pas le fil des
/// scripts. La suite reprend sans attendre (`server::run`).
const RECEPTION_MAX_US: u64 = 4_000;

/// Au retour d'une coupure, la réserve d'un joueur reçoit ce qu'il aurait pu envoyer pendant celle-ci, au plus pendant
/// ce temps, valable [`US_RESUME_CREDIT`].
const OUTAGE_CREDITED_MAX: std::time::Duration = std::time::Duration::from_secs(60);
const US_RESUME_CREDIT: u64 = 10_000_000;

/// Prend `n` dans la réserve, puis le manque dans le surplus d'une reprise (l'appelant a vérifié qu'il suffit).
fn take(reserve: &mut f64, surplus: &mut f64, n: f64) {
    let taken = n.min(reserve.max(0.0));
    *reserve -= taken;
    *surplus = (*surplus - (n - taken)).max(0.0);
}

/// Une ressource en train de démarrer : retirée de la liste quand son démarrage se finit, de quelque façon que ce soit.
struct InStartup<'a>(&'a RefCell<Vec<String>>);

impl Drop for InStartup<'_> {
    fn drop(&mut self) {
        self.0.borrow_mut().pop();
    }
}

/// Rend à la commande du dehors celui qui l'a tapée, quand celle du dedans finit (`ExecuteCommand` pendant un démarrage).
struct AskedBy<'a>(&'a Cell<u32>, u32);

impl Drop for AskedBy<'_> {
    fn drop(&mut self) {
        self.0.set(self.1);
    }
}

/// Le message d'une erreur de Lua, sans l'habillage de mlua.
pub(crate) fn error_message(e: &mlua::Error) -> String {
    match e {
        mlua::Error::RuntimeError(m) | mlua::Error::MemoryError(m) => m.clone(),
        mlua::Error::SyntaxError { message, .. } => message.clone(),
        mlua::Error::CallbackError { traceback, cause } => {
            let cause = error_message(cause);
            if cause.contains("stack traceback:") { cause } else { format!("{cause}\n{traceback}") }
        }
        mlua::Error::WithContext { context, cause } => format!("{context}: {}", error_message(cause)),
        other => other.to_string(),
    }
}

/// Un texte venu de l'autre côté, pour le journal : ses `max` premiers caractères, ceux de contrôle échappés.
fn readable(text: &str, max: usize) -> String {
    let mut s: String = text.chars().take(max).flat_map(char::escape_debug).collect();
    if text.chars().nth(max).is_some() {
        s.push('…');
    }
    s
}

/// Le message d'une erreur sans la trace de sa pile : ce qu'on donne à une autre ressource, qui aura la sienne.
fn without_traceback(message: &str) -> String {
    message.split("\nstack traceback:").next().unwrap_or(message).to_owned()
}

impl Engine {
    pub(crate) fn new(n: Setup) -> Rc<Engine> {
        let budget = match n.side {
            Side::Client => n.settings.client_budget,
            Side::Server => n.settings.server_budget,
        };
        let local_player = n.host.as_ref().map(|h| {
            let mut j = h.local_player();
            if let Some(name) = &n.settings.player_name {
                j.name = name.clone();
            }
            j
        });
        let guard = n.settings.guard.as_micros() as u64;
        let watch = (guard != 0).then(|| {
            let side = if n.side == Side::Client { "client" } else { "server" };
            watch::Watch::launch(n.clock.clone(), guard, side)
        });
        let lent = lent::Lent::new(n.side, n.host.as_deref());
        static SESSIONS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        if n.side == Side::Server {
            remote::prepare();
        }
        let ticks = (n.side == Side::Server).then(|| crate::time::Server {
            session: SESSIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            grid: crate::time::Grid::new(60, 0, 0).expect("cadence intégrée"),
            sv: 0,
        });
        let kvp = crate::kvp::Kvp::new(n.settings.kvp.as_ref().map(|d| crate::kvp::side_folder(d, n.side == Side::Server)));
        let keys = n.settings.keys.clone().filter(|_| n.side == Side::Client);
        let bare_hands = Cell::new(n.settings.bare_hands && n.side == Side::Client);
        let (bans, note) = crate::bans::Bans::open(if n.side == Side::Server { n.settings.bans.clone() } else { None });
        if let Some(note) = note {
            tracing::warn!("{}", macca_locales::say("bans_note", &[&note]));
        }
        let measured = n.settings.measured;
        Rc::new(Engine {
            kvp,
            us_origin: n.clock.micros(),
            ticks: RefCell::new(ticks),
            estimation: RefCell::new(None),
            server_clock: crate::time::ServerClock::new(n.clock.clone()),
            latent: RefCell::default(),
            probe_next: Cell::new(0),
            side: n.side,
            budget: budget.as_micros() as u64,
            woke: Cell::default(),
            held: Cell::default(),
            pilot: cleanup::Pilot::for_data(n.side == Side::Server),
            budget_gc: if n.side == Side::Client { n.settings.client_gc_budget } else { n.settings.server_gc_budget },
            guard,
            watch,
            settings: n.settings,
            clock: n.clock,
            output: n.output,
            catalog: RefCell::new(n.catalog),
            read_sizes: RefCell::default(),
            natives_pending: RefCell::default(),
            natives: n.natives,
            entities: RefCell::new(Entities::new(n.host.clone())),
            host: n.host,
            local_player,
            transport: RefCell::new(n.transport),
            active_resources: RefCell::new(Vec::new()),
            per_name: RefCell::new(HashMap::new()),
            graveyard: RefCell::new(Vec::new()),
            subscribers: RefCell::new(HashMap::new()),
            subscribers_changed: Cell::new(false),
            game_events: RefCell::default(),
            commands: RefCell::new(HashMap::new()),
            shortcuts: RefCell::new(Vec::new()),
            key_choices: RefCell::new(Choices::open(keys)),
            keys_changed: Cell::new(false),
            convars: RefCell::new(BTreeMap::new()),
            global_state: RefCell::new(BTreeMap::new()),
            bags: bags::Bags::default(),
            arrivals: connecting::Arrivals::default(),
            bare_hands,
            own_effects: Cell::new(false),
            requests: requests::Requests::default(),
            demands: database::Demands::default(),
            voices: voice::Voices::default(),
            created: entities::Created::default(),
            made: RefCell::default(),
            path_given: Cell::default(),
            screens: RefCell::default(),
            plates: plates::Plates::default(),
            portraits: portraits::Portraits::default(),
            doors: doors::Doors::default(),
            texts: texts::Left::default(),
            lent,
            models_asked: RefCell::default(),
            on_pad: Cell::new(false),
            references: RefCell::new(Registry::default()),
            to_free: RefCell::new(Vec::new()),
            stack: RefCell::new(Vec::new()),
            own: Cell::new(0),
            cancellations: RefCell::new(Vec::new()),
            cancelled_last: Cell::new(false),
            wake_next: Cell::new(u64::MAX),
            counter: Cell::new(10),
            tick_number: Cell::new(0),
            depth: Cell::new(0),
            work: Cell::new(false),
            rare: RefCell::new(HashMap::new()),
            floods: RefCell::new(Vec::new()),
            server_id: Cell::new(0),
            players: RefCell::new(BTreeMap::new()),
            numbers: RefCell::new(None),
            groups: RefCell::new(crate::world::Groups::default()),
            positions_tick: Cell::new(None),
            sync: RefCell::new(None),
            on_catalog: RefCell::new(None),
            startups: RefCell::new(Vec::new()),
            asked_by: Cell::new(0),
            rights: RefCell::new(Rights::default()),
            given: RefCell::new(crate::rights::Given::new()),
            bans: RefCell::new(bans),
            generation: Cell::new(0),
            interrupted_reception: Cell::new(false),
            profiled: Cell::new(false),
            recording: RefCell::new(None),
            flowing: Cell::new(measured),
            flow: RefCell::new(flow::Flow::new(measured)),
            why: RefCell::new(None),
            found: Cell::new(None),
            visits: RefCell::default(),
            notice_number: Cell::new(1),
            announced: RefCell::default(),
            unread: RefCell::default(),
            to_confirm: RefCell::default(),
            visitor: RefCell::new(None),
            console: Cell::new(0),
            passage: Cell::new((0, 0, 0)),
        })
    }

    fn us_session(&self) -> u64 { self.clock.micros().saturating_sub(self.us_origin) }

    /// Règle la cadence du serveur sur la valeur de `scripting_serverTickRate` ; rend faux (et le dit) si la valeur
    /// n'est pas une cadence permise.
    pub(crate) fn set_ticks(&self, text: &str) -> bool {
        let hz = text.trim().parse::<u32>().ok().filter(|hz| crate::time::Grid::new(*hz, 0, 0).is_some());
        if let Some(hz) = hz {
            let now = self.us_session();
            if let Some(s) = self.ticks.borrow_mut().as_mut() {
                // La nouvelle grille part du tour en cours : une cadence changée en partie ne rattrape aucun tour.
                if let Some(g) = crate::time::Grid::new(hz, now, s.sv) { s.grid = g; }
            }
            true
        } else {
            self.outcome("scripting_serverTickRate expects an integer from 30 to 120 Hz");
            false
        }
    }

    /// Le fil se réveille pour les scripts : ce que la machine lui fera attendre se compte d'ici.
    pub(crate) fn wakes(&self) {
        self.woke.set(self.clock.mark());
    }

    /// Il se rendort avant son ménage : si un script a travaillé, l'attente de ce réveil-là se garde jusqu'à lui.
    pub(crate) fn rests(&self) {
        if self.work.get() {
            self.held.set(self.held.get() + self.clock.waited(&self.woke.get()));
        }
    }

    pub(crate) fn beat(self: &Rc<Self>) {
        if let Some(s) = self.ticks.borrow_mut().as_mut() {
            s.beat(self.us_session(), |_, _| {});
        }
        self.tell_scripted_entities();
        self.send_entities();
        // Après eux : l'entité existe chez le joueur avant son état.
        self.turn_witnesses();
    }

    /// Les messages d'entité suivent la file des scripts ; ceux d'un joueur parti, non.
    fn send_entities(&self) {
        if let Some(s) = self.sync() {
            let mut messages = s.messages();
            if messages.is_empty() { return; }
            {
                let players = self.players.borrow();
                messages.retain(|(player, _)| players.contains_key(player));
            }
            let errors = match &mut *self.transport.borrow_mut() {
                Some(t) => t.send_entities(messages),
                None => return,
            };
            for (player, error) in errors {
                self.rare_alert(&format!("envoi:Player({player})"), || format!("message not sent: {error}"));
            }
        }
    }

    /// Branchée par le programme serveur.
    pub(crate) fn attach_sync(&self, s: Rc<dyn crate::sync::EntitySync>) {
        self.positions_tick.set(None);
        self.sync.replace(Some(s));
    }

    pub(crate) fn sync(&self) -> Option<Rc<dyn crate::sync::EntitySync>> {
        self.sync.borrow().clone()
    }

    /// L'heure commune, pour un autre fil.
    pub(crate) fn shared_clock(&self) -> crate::server::SharedClock {
        let grid = self.ticks.borrow().as_ref().map(|s| s.grid);
        crate::server::SharedClock {
            clock: self.clock.clone(),
            origin_us: self.us_origin,
            grid: grid.unwrap_or_else(|| crate::time::Grid::new(60, 0, 0).expect("cadence intégrée")),
        }
    }

    pub(crate) fn tick_delay(&self) -> std::time::Duration {
        let time = self.ticks.borrow();
        let s = time.as_ref().expect("fil serveur");
        std::time::Duration::from_micros(s.grid.date(s.sv + 1).saturating_sub(self.us_session()))
    }

    fn network_time(&self) -> Option<(u64,u64)> {
        if let Some(s) = self.ticks.borrow().as_ref() { return Some((self.us_session(),s.sv)); }
        self.estimation.borrow_mut().as_mut()?.read(self.clock.micros()).map(|(us,sv,_)| (us,sv))
    }

    fn network_time_status(&self) -> Option<crate::time::ClockStatus> {
        if self.ticks.borrow().is_some() {
            return Some(crate::time::ClockStatus {
                now_ms: self.us_session() / 1000,
                age_ms: 0,
                rtt_ms: 0,
                uncertainty_ms: 0,
                live: true,
                correction_ms: 0,
            });
        }
        self.estimation.borrow_mut().as_mut()?.status(self.clock.micros())
    }

    fn probe_if_of(&self) {
        let local = self.clock.micros();
        if local < self.probe_next.get() { return; }
        let probe = self.estimation.borrow_mut().as_mut().map(|e| e.probe(local));
        if let Some(s) = probe {
            self.probe_next.set(local.saturating_add(crate::time::PROBE_INTERVAL_US));
            self.send(Target::Server, Message::Probe(s));
        }
    }

    /// L'estimation de l'heure du serveur, pour les autres fils du jeu.
    fn publish_clock(&self) {
        let local = self.clock.micros();
        let mut e = self.estimation.borrow_mut();
        let Some(e) = e.as_mut() else { return };
        let tick = self.transport.borrow().as_ref().and_then(|t| t.world_tick());
        e.publish(local, tick, &self.server_clock);
    }

    fn server(&self) -> bool {
        self.side == Side::Server
    }

    /// Un numéro neuf (fils, jetons, clés de gestionnaires, références).
    pub(crate) fn number(&self) -> u64 {
        let n = self.counter.get() + 1;
        self.counter.set(n);
        n
    }

    pub(crate) fn catalog(&self) -> Arc<Catalog> {
        self.catalog.borrow().clone()
    }

    pub(crate) fn change_catalog(&self, catalog: Arc<Catalog>) {
        *self.catalog.borrow_mut() = catalog;
    }

    pub(crate) fn at_each_catalog(&self, f: impl Fn(Arc<Catalog>) + 'static) {
        *self.on_catalog.borrow_mut() = Some(Box::new(f));
    }

    pub(crate) fn active(&self, name: &str) -> Option<Rc<Resource>> {
        self.per_name.borrow().get(name).cloned()
    }

    /// Les ressources en marche, dans l'ordre de démarrage.
    pub(crate) fn active_resources(&self) -> Vec<Rc<Resource>> {
        self.active_resources.borrow().clone()
    }

    fn per_number(&self, number: u32) -> Option<Rc<Resource>> {
        self.active_resources.borrow().iter().find(|r| r.number == number).cloned()
    }

    /// Ce moteur décide lui-même quelles ressources tournent : le serveur, ou un client sans serveur.
    fn resources_command(&self) -> bool {
        self.server() || self.transport.borrow().is_none()
    }

    // -----------------------------------------------------------------------------------------------------------
    // Écrire.

    pub(crate) fn write(&self, res: &Resource, text: &str) {
        let text = crate::output::without_colors(text);
        for line in text.trim_end_matches(['\r', '\n']).split('\n') {
            self.output.line(&format!("{} {}", res.label, line.trim_end_matches('\r')));
        }
    }

    fn error(&self, res: &Resource, what: &dyn fmt::Display, message: &str) {
        res.errors.borrow_mut().add(self.clock.micros());
        let message = crate::output::without_colors(message);
        let (first, rest) = message.split_once('\n').map_or((&*message, ""), |(a, b)| (a, b));
        let hint = self.missing_function(res, first);
        let line = if rest.is_empty() { "" } else { "\n" };
        self.output.alert(&format!("{} error in {what}: {first}{hint}{line}{rest}", res.label));
    }

    /// Le nom d'aujourd'hui d'un ancien nom que `res` emploie ; dit une fois à la console.
    pub(crate) fn renamed(&self, res: &Resource, old: &str) -> Option<String> {
        let (new, since) = self.natives.renamed(old)?;
        if res.old_names_told.borrow_mut().insert(old.to_owned()) {
            self.output.alert(&format!(
                "{} {old} is now called {new} (since {since}): the old name still works, but it will be removed. Rename it in this resource",
                res.label
            ));
        }
        Some(new.to_owned())
    }

    /// Une alerte qui peut se répéter très vite : écrite au plus une fois toutes les cinq secondes par `key`, avec le
    /// nombre de celles qui ont été tues.
    pub(crate) fn rare_alert(&self, key: &str, text: impl FnOnce() -> String) {
        let t = self.clock.micros();
        let mut rare = self.rare.borrow_mut();
        if rare.len() > 512 {
            rare.clear();
        }
        match rare.get_mut(key) {
            Some((last, killed)) if t.saturating_sub(*last) < 5_000_000 => *killed += 1,
            Some((last, killed)) => {
                let n = std::mem::take(killed);
                *last = t;
                drop(rare);
                self.output.alert(&format!("{} ({n} more occurrences since the last warning)", text()));
            }
            None => {
                rare.insert(key.to_owned(), (t, 0));
                drop(rare);
                self.output.alert(&text());
            }
        }
    }

    // -----------------------------------------------------------------------------------------------------------
    // Entrer dans le Lua d'une ressource et en sortir : le temps, la garde, qui appelle qui.

    fn enter(&self, res: &Rc<Resource>) {
        let t = self.clock.micros();
        let deadline = if self.guard == 0 { u64::MAX } else { t + self.guard };
        let previous_deadline = res.deadline.replace(deadline);
        let mut stack = self.stack.borrow_mut();
        let computed = stack.last().is_some_and(|parent| parent.resource.late.watched()).then(|| self.clock.computed());
        stack.push(Frame { resource: res.clone(), start: t, children: 0, previous_deadline, previous_effort: res.late.begin(), computed });
        drop(stack);
        if let Some(s) = &self.watch {
            s.place(res.number, deadline);
        }
        self.work.set(true);
    }

    /// Rend l'heure de la sortie.
    fn exit(&self) -> u64 {
        let t = self.clock.micros();
        let mut stack = self.stack.borrow_mut();
        if let Some(c) = stack.pop() {
            let total = t.saturating_sub(c.start);
            c.resource.deadline.set(c.previous_deadline);
            c.resource.late.resume(c.previous_effort);
            self.own.set(total.saturating_sub(c.children));
            self.passage.set((c.start, total, stack.len() as u32));
            c.resource.micros_tick.set(c.resource.micros_tick.get() + self.own.get());
            if let Some(parent) = stack.last_mut() {
                parent.children += total;
                // Le temps passé chez une autre ressource ne compte pas pour la garde de celle qui l'a appelée.
                let deadline = &parent.resource.deadline;
                deadline.set(deadline.get().saturating_add(total));
                if let Some(before) = c.computed {
                    parent.resource.late.skip(total, self.clock.computed().saturating_sub(before));
                }
                if let Some(s) = &self.watch {
                    s.place(parent.resource.number, deadline.get());
                }
            } else if let Some(s) = &self.watch {
                s.place(0, watch::NOBODY);
            }
        }
        t
    }

    /// Le passage qui vient de finir, s'il compte dans le budget et s'il est le plus long de ce tick, ou si quelqu'un regarde ; `passage` ne se dit qu'alors.
    fn note_long<'a>(&self, res: &Resource, passage: impl FnOnce() -> Passage<'a>) {
        let own = self.own.get();
        let long = self.budget != 0 && own > self.budget / 4 && res.longest.borrow().as_ref().is_none_or(|l| own > l.0);
        if !long && !self.profiled.get() {
            return;
        }
        let passage = passage();
        if self.profiled.get() {
            self.profile(res, &passage);
            self.why_worked(res, &passage);
        }
        if long {
            res.longest.replace(Some((own, passage.to_string())));
        }
    }

    /// La ressource qui a appelé celle qui tourne (`GetInvokingResource`).
    pub(crate) fn calling(&self) -> Option<Rc<str>> {
        let stack = self.stack.borrow();
        let n = stack.len();
        if n < 2 || stack[n - 2].resource.number == stack[n - 1].resource.number {
            return None;
        }
        Some(stack[n - 2].resource.name.clone())
    }

    // -----------------------------------------------------------------------------------------------------------
    // Les fils.

    /// Crée un fil qui partira à `wake`, au tick suivant au plus tôt. Rend son numéro (celui de `ClearTimeout`).
    pub(crate) fn create_thread(
        &self,
        res: &Rc<Resource>,
        f: Function,
        what: What,
        in_micros: u64,
    ) -> mlua::Result<u64> {
        let co = res.lua.create_thread(f)?;
        let number = self.number();
        let wake = self.clock.micros() + in_micros;
        let thread = ScriptThread { number, co, wake, not_before: self.tick_number.get() + 1, what, sequence: None };
        res.threads.borrow_mut().push(thread);
        res.note_wake(wake);
        if wake < self.wake_next.get() {
            self.wake_next.set(wake);
        }
        Ok(number)
    }

    /// Retire un fil qui attend son heure (`ClearTimeout`). Faux s'il est déjà parti ou fini.
    pub(crate) fn cancel_thread(&self, res: &Resource, number: u64) -> bool {
        if number == 0 {
            return false;
        }
        let waiting = {
            let mut threads = res.threads.borrow_mut();
            threads.iter().position(|f| f.number == number).map(|i| threads.remove(i))
        };
        // Laisser un trou dans le lot en cours pour ne décaler aucun autre
        // départ. Comme pour la file ordinaire, lâcher le fil hors emprunt.
        let removed = waiting.or_else(|| {
            let mut buffers = res.buffers.borrow_mut();
            buffers.0.iter_mut().find(|slot| slot.as_ref().is_some_and(|f| f.number == number))?.take()
        });
        removed.is_some()
    }

    /// Lance tout de suite `f` dans un fil neuf de `res`.
    pub(crate) fn launch(
        self: &Rc<Self>,
        res: &Rc<Resource>,
        f: Function,
        what: What,
        arguments: MultiValue,
    ) -> Issue {
        match res.lua.create_thread(f) {
            Ok(co) => {
                let thread = ScriptThread { number: self.number(), co, wake: 0, not_before: 0, what, sequence: None };
                self.resume(res, thread, arguments)
            }
            Err(e) => Issue::Error { message: error_message(&e), sequence: None },
        }
    }

    /// Reprend un fil. S'il attend ensuite, il est rangé ; sinon ce qu'il a rendu, ou son erreur, revient à
    /// l'appelant, qui en fait ce qu'il doit ([`Engine::conclude`]).
    pub(crate) fn resume(self: &Rc<Self>, res: &Rc<Resource>, thread: ScriptThread, arguments: MultiValue) -> Issue {
        if !res.running() {
            return Issue::Stopped { sequence: thread.sequence };
        }
        self.enter(res);
        let result = thread.co.resume::<MultiValue>(arguments);
        let t = self.exit();
        self.note_long(res, || Passage::Thread(&thread.what, stopped_at(&thread.co)));
        if let Some((message, _)) = res.outage.borrow_mut().take() {
            // La garde a retiré la main au script : le fil est jeté, il ne reprendra pas.
            return Issue::Error { message, sequence: thread.sequence };
        }
        match result {
            Ok(values) if thread.co.status() == ThreadStatus::Resumable => {
                if res.running() {
                    self.store(res, thread, values, t);
                }
                Issue::Suspended
            }
            Ok(values) => Issue::Finished { values, sequence: thread.sequence },
            Err(e) => Issue::Error { message: error_message(&e), sequence: thread.sequence },
        }
    }

    /// Range un fil qui vient de rendre la main : `Wait(ms)` l'endort, la marque d'attente le gare sous un jeton.
    fn store(&self, res: &Rc<Resource>, mut thread: ScriptThread, returned: MultiValue, now: u64) {
        // Un Wait suspend la suite d'un fil déjà lancé, même dans ce tick.
        thread.number = 0;
        let mut returned = returned.into_iter();
        let micros = match returned.next() {
            Some(v @ Value::LightUserData(_)) if v == api::wait_mark() => {
                if let Some(Value::Integer(token)) = returned.next() {
                    res.parked.borrow_mut().insert(token as u64, thread);
                }
                return;
            }
            Some(Value::Integer(ms)) => (ms.max(0) as u64).saturating_mul(1000),
            Some(Value::Number(ms)) if ms > 0.0 => (ms * 1000.0) as u64,
            _ => 0,
        };
        thread.wake = now.saturating_add(micros);
        thread.not_before = self.tick_number.get() + 1;
        res.note_wake(thread.wake);
        if thread.wake < self.wake_next.get() {
            self.wake_next.set(thread.wake);
        }
        res.threads.borrow_mut().push(thread);
    }

    /// Ce qu'on fait de l'issue d'un fil que personne n'attend sur place : son résultat va à qui l'attend ailleurs,
    /// son erreur aussi, ou sinon au journal.
    pub(crate) fn conclude(self: &Rc<Self>, res: &Rc<Resource>, what: &What, issue: Issue) {
        match issue {
            // (Un fil d'une ressource arrêtée entre-temps ne tourne pas : ce n'est pas une erreur à écrire.)
            Issue::Suspended | Issue::Finished { sequence: None, .. } | Issue::Stopped { sequence: None } => {}
            Issue::Stopped { sequence: Some(s) } => {
                self.deliver(res, what, s, Err(format!("resource {} has stopped", res.name)));
            }
            Issue::Finished { values, sequence: Some(s) } => self.deliver(res, what, s, Ok(values)),
            Issue::Error { message, sequence: Some(s) } => {
                let message = match what {
                    What::Export(name) => {
                        format!("error in export '{name}' from {}: {}", res.name, without_traceback(&message))
                    }
                    _ => without_traceback(&message),
                };
                self.deliver(res, what, s, Err(message));
            }
            Issue::Error { message, sequence: None } => self.error(res, what, &message),
        }
    }

    /// Remet le résultat d'un fil de `from` au fil garé qui l'attend dans une autre ressource, et le reprend.
    fn deliver(self: &Rc<Self>, from: &Rc<Resource>, what: &What, sequence: Sequence, result: Result<MultiValue, String>) {
        let parked = self.per_number(sequence.resource).and_then(|to| {
            let thread = to.parked.borrow_mut().remove(&sequence.token);
            thread.map(|f| (to, f))
        });
        let Some((to, thread)) = parked else {
            // Plus personne n'attend (l'appelant n'était pas dans un fil, ou sa ressource s'est arrêtée).
            if let Err(message) = result {
                self.error(from, what, &message);
            }
            return;
        };
        let copy = result.and_then(|values| {
            let v: Result<Vec<ScriptValue>, String> = values.iter().map(|v| self.copy_tree(from, v)).collect();
            v.and_then(|v| self.place_all(&to, &v).map_err(|e| error_message(&e)))
        });
        let arguments = match copy {
            Ok(mut v) => {
                v.insert(0, Value::Boolean(true));
                v
            }
            Err(message) => match to.lua.create_string(&message) {
                Ok(m) => vec![Value::Boolean(false), Value::String(m)],
                Err(_) => vec![Value::Boolean(false)],
            },
        };
        let thread_what = thread.what.clone();
        let issue = self.resume(&to, thread, MultiValue::from_vec(arguments));
        self.conclude(&to, &thread_what, issue);
        self.sweep_references();
    }

    /// Reprend le fil garé sous `token` (une promesse tenue). Faux si personne n'attend sous ce jeton.
    pub(crate) fn resume_parked(self: &Rc<Self>, res: &Rc<Resource>, token: u64) -> bool {
        let thread = res.parked.borrow_mut().remove(&token);
        match thread {
            Some(thread) => {
                let what = thread.what.clone();
                let issue = self.resume(res, thread, MultiValue::new());
                self.conclude(res, &what, issue);
                true
            }
            None => false,
        }
    }

    /// Fait avancer les fils dus de toutes les ressources.
    fn advance_threads(self: &Rc<Self>, now: u64) {
        let tick = self.tick_number.get();
        let mut rank = 0;
        loop {
            let res = match self.active_resources.borrow().get(rank) {
                Some(r) => r.clone(),
                None => break,
            };
            rank += 1;
            if res.wake_next.get() > now {
                continue;
            }
            // Les fils dus sortent de la liste, les autres y restent, dans l'ordre.
            let (mut due, mut remaining) = res.buffers.take();
            {
                let mut threads = res.threads.borrow_mut();
                let mut next = u64::MAX;
                for thread in threads.drain(..) {
                    if thread.wake <= now && thread.not_before <= tick {
                        due.push(Some(thread));
                    } else {
                        next = next.min(thread.wake);
                        remaining.push(thread);
                    }
                }
                std::mem::swap(&mut *threads, &mut remaining);
                res.wake_next.set(next);
            }
            let count = due.len();
            *res.buffers.borrow_mut() = (due, remaining);
            for i in 0..count {
                // Rendre l'emprunt avant Lua, qui peut annuler une autre échéance.
                let Some(thread) = res.buffers.borrow_mut().0[i].take() else { continue };
                let what = thread.what.clone();
                let issue = self.resume(&res, thread, MultiValue::new());
                self.conclude(&res, &what, issue);
            }
            res.buffers.borrow_mut().0.clear();
        }
        let next = self.active_resources.borrow().iter().map(|r| r.wake_next.get()).min().unwrap_or(u64::MAX);
        self.wake_next.set(next);
    }

    // -----------------------------------------------------------------------------------------------------------
    // Les valeurs d'un état Lua à l'autre.

    /// Copie une valeur de l'état de `res` ; une fonction devient une référence rangée au registre.
    pub(crate) fn copy_tree(&self, res: &Rc<Resource>, v: &Value) -> Result<ScriptValue, String> {
        let store = |f: &Function| {
            let number = self.number();
            let mut registry = self.references.borrow_mut();
            registry.table.insert(number, Reference { resource: res.clone(), function: f.clone(), carriers: 0 });
            registry.new.push(number);
            number
        };
        from_lua(v, res.tools(), &Functions::Store(&store))
    }

    pub(crate) fn copy_all<'a>(
        &self,
        res: &Rc<Resource>,
        values: impl Iterator<Item = &'a Value>,
    ) -> Result<Vec<ScriptValue>, String> {
        values.map(|v| self.copy_tree(res, v)).collect()
    }

    /// Pose une valeur dans l'état de `res`.
    pub(crate) fn place(&self, res: &Resource, v: &ScriptValue) -> mlua::Result<Value> {
        to_lua(&res.lua, v, res.tools(), &|number| {
            if let Some(r) = self.references.borrow_mut().table.get_mut(&number) {
                r.carriers += 1;
            }
        })
    }

    pub(crate) fn place_all(&self, res: &Resource, values: &[ScriptValue]) -> mlua::Result<Vec<Value>> {
        values.iter().map(|v| self.place(res, v)).collect()
    }

    /// Retire les références rangées que personne n'a prises (un événement sans gestionnaire, par exemple).
    pub(crate) fn sweep_references(&self) {
        let removed: Vec<Reference> = {
            let mut registry = self.references.borrow_mut();
            if registry.new.is_empty() {
                return;
            }
            let mut removed = Vec::new();
            for n in std::mem::take(&mut registry.new) {
                if registry.table.get(&n).is_some_and(|r| r.carriers == 0)
                    && let Some(r) = registry.table.remove(&n)
                {
                    removed.push(r);
                }
            }
            removed
        };
        drop(removed);
    }

    /// Le ramasse-miettes d'un état Lua a lâché une table qui portait la référence `number`.
    pub(crate) fn free_reference(&self, number: u64) {
        self.to_free.borrow_mut().push(number);
        self.work.set(true);
    }

    /// Le même, depuis le gardien d'une référence, pendant un passage du ramasse-miettes (qui peut tomber à
    /// n'importe quelle allocation) : jamais de panique ; si la liste est prise à cet instant, la référence reste.
    pub(crate) fn free_reference_at_collection(&self, number: u64) {
        if let Ok(mut a) = self.to_free.try_borrow_mut() {
            a.push(number);
            self.work.set(true);
        }
    }

    // -----------------------------------------------------------------------------------------------------------
    // Les événements.

    pub(crate) fn add_handler(&self, res: &Rc<Resource>, name: &str, f: Function) -> u64 {
        let key = self.number();
        let name = self.subscribe(res, name);
        res.handlers.borrow_mut().entry(name).or_default().list.push((key, f));
        key
    }

    pub(crate) fn remove_handler(&self, res: &Resource, name: &str, key: u64) {
        let retire = {
            let mut g = res.handlers.borrow_mut();
            g.get_mut(name).and_then(|e| e.list.iter().position(|(c, _)| *c == key).map(|i| e.list.remove(i)))
        };
        drop(retire);
    }

    pub(crate) fn declare_network(&self, res: &Rc<Resource>, name: &str) {
        let name = self.subscribe(res, name);
        res.handlers.borrow_mut().entry(name).or_default().network = true;
    }

    /// Inscrit `res` parmi les ressources que l'événement `name` concerne ; rend le nom partagé.
    fn subscribe(&self, res: &Rc<Resource>, name: &str) -> Rc<str> {
        let mut subscribers = self.subscribers.borrow_mut();
        let key: Rc<str> = match subscribers.get_key_value(name) {
            Some((key, _)) => key.clone(),
            None => {
                let key: Rc<str> = Rc::from(name);
                subscribers.insert(key.clone(), Vec::new());
                key
            }
        };
        if let Some(list) = subscribers.get_mut(name)
            && !list.iter().any(|r| r.number == res.number)
        {
            list.push(res.clone());
            self.subscribers_changed.set(true);
        }
        key
    }

    /// Un rappel de la page web de `resource`, remis à ses seuls gestionnaires de `__macca_nui:<name>` : le corps JSON décodé (vide : table vide ; illisible : le texte) et la fonction de réponse,
    /// une fois. Sans gestionnaire : 404.
    pub(crate) fn page_callback(self: &Rc<Self>, id: u64, resource: &str, name: &str, body: &[u8]) {
        let Some(host) = self.host.clone() else { return };
        let Some(res) = self.active(resource).filter(|r| r.running()) else {
            host.page_response(id, 404, "{}");
            return;
        };
        let found = {
            let g = res.handlers.borrow();
            [format!("__macca_nui:{name}")].iter().find_map(|event| {
                g.get_key_value(event.as_str())
                    .map(|(key, e)| (key.clone(), e.list.iter().map(|(_, f)| f.clone()).collect::<Vec<Function>>()))
                    .filter(|(_, f)| !f.is_empty())
            })
        };
        let Some((key, functions)) = found else {
            host.page_response(id, 404, "{}");
            return;
        };
        let value = if body.trim_ascii().is_empty() {
            ScriptValue::Table(Vec::new())
        } else {
            crate::json::decode(body).unwrap_or_else(|_| ScriptValue::Text(body.to_vec()))
        };
        let already = Rc::new(Cell::new(false));
        let (engine, r, h) = (Rc::downgrade(self), Rc::downgrade(&res), host.clone());
        let answered = already.clone();
        let response = res.lua.create_function(move |_, v: Value| {
            if already.replace(true) {
                return Ok(());
            }
            let text = match &v {
                Value::String(s) => s.to_string_lossy(),
                _ => match (engine.upgrade(), r.upgrade()) {
                    (Some(m), Some(r)) => m
                        .copy_tree(&r, &v)
                        .ok()
                        .and_then(|val| crate::json::encode(&val, crate::json::Options { indented: false, sorted_keys: false }).ok())
                        .unwrap_or_else(|| "null".to_owned()),
                    _ => "null".to_owned(),
                },
            };
            h.page_response(id, 200, &text);
            Ok(())
        });
        let arguments = response.and_then(|f| Ok(vec![self.place(&res, &value)?, Value::Function(f)]));
        let arguments = match arguments {
            Ok(a) => a,
            Err(e) => {
                self.error(&res, &What::Handler(key), &error_message(&e));
                host.page_response(id, 500, "{}");
                return;
            }
        };
        for f in functions {
            let what = What::Handler(key.clone());
            let issue = self.launch(&res, f, what.clone(), MultiValue::from_vec(arguments.clone()));
            self.conclude(&res, &what, issue);
        }
        if !answered.get() {
            host.page_heard(id);
        }
    }

    /// La page web d'une ressource (`ui_page`), ouverte par le client au démarrage ; pas une page `https://…`.
    fn page_of(&self, manifest: &crate::manifest::Manifest) -> Option<crate::host::ResourcePage> {
        crate::host::ResourcePage::declared(manifest, "ui_page", &self.catalog().source).unwrap_or_else(|e| {
            self.output.alert(&e);
            None
        })
    }

    /// Remet un événement à toutes les ressources qui l'écoutent, tout de suite. Rend vrai si un gestionnaire l'a
    /// annulé (`CancelEvent`).
    pub(crate) fn trigger(self: &Rc<Self>, name: &str, arguments: &[ScriptValue], source: Source) -> bool {
        self.distribute(name, Arguments::Values(arguments), source, None)
    }

    /// Pareil, aux seules ressources de `to`.
    fn trigger_to(self: &Rc<Self>, to: Option<&[Rc<str>]>, name: &str, arguments: &[ScriptValue], source: Source) -> bool {
        self.distribute(name, Arguments::Values(arguments), source, to)
    }

    /// Les événements du jeu : demande ceux qu'une ressource écoute, et leur remet ceux arrivés.
    pub(crate) fn deliver_game_events(self: &Rc<Self>) {
        let Some(host) = self.host.clone() else { return };
        if self.subscribers_changed.replace(false) {
            let wanted = game_events::wanted(self.subscribers.borrow().keys().map(|name| &**name));
            if *self.game_events.borrow() != wanted {
                host.listen_game_events(&wanted.0, wanted.1);
                *self.game_events.borrow_mut() = wanted;
            }
        }
        if *self.game_events.borrow() == (Vec::new(), false) {
            return;
        }
        for event in host.game_events() {
            let data = game_events::data(&event.fields, |reference| self.entities.borrow_mut().number(reference));
            self.trigger(&event.name, std::slice::from_ref(&data), Source::Locale);
            self.trigger(game_events::ALL, &[event.name.as_str().into(), data], Source::Locale);
        }
    }

    fn distribute(self: &Rc<Self>, name: &str, arguments: Arguments<'_>, source: Source, to: Option<&[Rc<str>]>) -> bool {
        let decoding = std::cell::OnceCell::new();
        let subscribers: Vec<Rc<Resource>> = match self.subscribers.borrow().get(name) {
            Some(list) => list.clone(),
            None => Vec::new(),
        };
        if subscribers.is_empty() {
            if let Source::Network(from) = source {
                self.refuse_event(name, from, "no resource registered it with RegisterNetEvent");
            }
            self.cancelled_last.set(false);
            return false;
        }
        if self.depth.get() >= self.settings.max_depth {
            self.rare_alert(&format!("profondeur:{name}"), || {
                format!(
                    "event '{name}' dropped: more than {} nested calls between resources (possible \
                     event loop?)",
                    self.settings.max_depth
                )
            });
            return false;
        }
        self.depth.set(self.depth.get() + 1);
        self.cancellations.borrow_mut().push(false);
        // Pour un événement venu de l'autre côté : au moins une ressource l'avait déclaré, ou le refus est déjà écrit.
        let mut handled = false;
        for res in &subscribers {
            if !res.running() || to.is_some_and(|to| !to.contains(&res.name)) {
                continue;
            }
            let (key, functions, network) = {
                let g = res.handlers.borrow();
                match g.get_key_value(name) {
                    Some((key, e)) => {
                        let functions: Vec<Function> = e.list.iter().map(|(_, f)| f.clone()).collect();
                        (key.clone(), functions, e.network)
                    }
                    None => continue,
                }
            };
            if matches!(source, Source::Network(_)) && !network {
                if !functions.is_empty() {
                    handled = true;
                    self.rare_alert(&format!("reseau:{}:{name}", res.name), || {
                        format!(
                            "{} network event '{name}' rejected: not registered with RegisterNetEvent",
                            res.label
                        )
                    });
                }
                continue;
            }
            handled = true;
            if functions.is_empty() {
                continue;
            }
            let values = match arguments {
                Arguments::Values(v) => v,
                Arguments::MessagePack(bytes) => match decoding.get_or_init(|| crate::msgpack::decode_arguments(bytes)) {
                    Ok(v) => v,
                    Err(e) => {
                        if let Source::Network(from) = source {
                            self.refuse_event(name, from, &format!("cannot decode arguments ({e})"));
                        }
                        break;
                    }
                },
            };
            let poses = match self.place_all(res, values) {
                Ok(p) => p,
                Err(e) => {
                    self.error(res, &What::Handler(key), &error_message(&e));
                    continue;
                }
            };
            // `source` vaut pour la partie des gestionnaires qui tourne tout de suite.
            let global = res.lua.globals();
            let previous: Value = global.raw_get("source").unwrap_or(Value::Nil);
            let value = match (source, res.tools()) {
                (Source::Locale, Some(o)) => Value::String(o.source_locale.clone()),
                (Source::Locale, None) => res.lua.create_string("").map(Value::String).unwrap_or(Value::Nil),
                (Source::Network(n) | Source::Player(n), _) => Value::Integer(i64::from(n)),
            };
            let _ = global.raw_set("source", value);
            // Les valeurs posées vont à chaque gestionnaire ; le dernier les prend sans copie.
            let mut poses = Some(poses);
            let last = functions.len().saturating_sub(1);
            for (rank, f) in functions.into_iter().enumerate() {
                let what = What::Handler(key.clone());
                let arguments = if rank == last { poses.take() } else { poses.clone() };
                let issue = self.launch(res, f, what.clone(), MultiValue::from_vec(arguments.unwrap_or_default()));
                self.conclude(res, &what, issue);
            }
            let _ = global.raw_set("source", previous);
        }
        if let Source::Network(from) = source
            && !handled
        {
            self.refuse_event(name, from, "no resource registered it with RegisterNetEvent");
        }
        self.depth.set(self.depth.get() - 1);
        let cancelled = self.cancellations.borrow_mut().pop().unwrap_or(false);
        self.cancelled_last.set(cancelled);
        cancelled
    }

    fn refuse_event(&self, name: &str, from: u32, reason: &str) {
        let who = if self.server() { format!("from player {from}") } else { "from the server".to_owned() };
        // Compté par joueur et par genre de raison, jamais par nom, qui vient de l'autre côté. Nom et raison sont
        // coupés et leurs caractères de contrôle échappés : pas de fausse ligne au journal.
        let kind: String = reason.chars().filter(|c| !c.is_ascii_digit()).take(40).collect();
        self.rare_alert(&format!("refus:{from}:{kind}"), || {
            format!("event '{}' {who} rejected: {}", readable(name, 96), readable(reason, 240))
        });
    }

    pub(crate) fn cancel_event(&self) {
        if let Some(last) = self.cancellations.borrow_mut().last_mut() {
            *last = true;
        }
    }

    pub(crate) fn cancelled_event(&self) -> bool {
        self.cancelled_last.get()
    }

    // -----------------------------------------------------------------------------------------------------------
    // Les appels chez une autre ressource.

    /// Appelle `f`, une fonction de `target`, dans un fil neuf, pour le compte de `caller`.
    pub(crate) fn call(
        self: &Rc<Self>,
        caller: &Rc<Resource>,
        target: &Rc<Resource>,
        f: &Function,
        arguments: &[ScriptValue],
        what: What,
    ) -> Response {
        if !target.running() {
            return Response::Error(format!("resource {} has stopped", target.name));
        }
        if self.depth.get() >= self.settings.max_depth {
            return Response::Error(format!(
                "more than {} nested calls between resources (are two resources calling each other in a loop?)",
                self.settings.max_depth
            ));
        }
        let poses = match self.place_all(target, arguments) {
            Ok(p) => p,
            Err(e) => return Response::Error(error_message(&e)),
        };
        let co = match target.lua.create_thread(f.clone()) {
            Ok(co) => co,
            Err(e) => return Response::Error(error_message(&e)),
        };
        let token = self.number();
        let sequence = Some(Sequence { resource: caller.number, token });
        let thread = ScriptThread { number: self.number(), co, wake: 0, not_before: 0, what, sequence };
        self.depth.set(self.depth.get() + 1);
        let issue = self.resume(target, thread, MultiValue::from_vec(poses));
        self.depth.set(self.depth.get() - 1);
        match issue {
            Issue::Suspended => Response::Wait(token),
            Issue::Finished { values, .. } => match self.copy_all(target, values.iter()) {
                Ok(v) => Response::Finished(v),
                Err(e) => Response::Error(e),
            },
            Issue::Error { message, .. } => Response::Error(without_traceback(&message)),
            Issue::Stopped { .. } => Response::Error(format!("resource {} has stopped", target.name)),
        }
    }

    pub(crate) fn declare_export(&self, res: &Resource, name: &str, f: Function) {
        let old = res.exports.borrow_mut().insert(name.to_owned(), f);
        drop(old);
    }

    /// Appelle l'export `name` de la ressource `resource` pour le compte de `caller`.
    pub(crate) fn call_export(
        self: &Rc<Self>,
        caller: &Rc<Resource>,
        resource: &str,
        name: &str,
        arguments: &[ScriptValue],
    ) -> Response {
        let Some(target) = self.active(resource) else {
            return Response::Error(format!("exports.{resource}:{name}: resource {resource} is not running"));
        };
        let declare = target.exports.borrow().get(name).cloned();
        // L'ancienne façon : `exports { 'name' }` dans le manifeste, et une fonction globale de ce nom.
        let f = declare.or_else(|| {
            let key = if self.server() { "server_export" } else { "export" };
            let in_manifest = target.manifest.metadata.iter().any(|(c, v)| c == key && v == name);
            if in_manifest { target.lua.globals().raw_get::<Option<Function>>(name).ok().flatten() } else { None }
        });
        let Some(f) = f else {
            let message = format!("exports.{resource}:{name}: resource {resource} has no export named '{name}'");
            return Response::Error(message);
        };
        match self.call(caller, &target, &f, arguments, What::Export(Rc::from(name))) {
            Response::Error(m) => Response::Error(format!("error in export '{name}' from {resource}: {m}")),
            other => other,
        }
    }

    /// Appelle la fonction que porte la référence `number`, pour le compte de `caller`.
    pub(crate) fn call_reference(
        self: &Rc<Self>,
        caller: &Rc<Resource>,
        number: u64,
        arguments: &[ScriptValue],
    ) -> Response {
        let found = self.references.borrow().table.get(&number).map(|r| (r.resource.clone(), r.function.clone()));
        match found {
            Some((target, f)) => self.call(caller, &target, &f, arguments, What::Reference),
            None => Response::Error(
                "this function no longer exists: the resource that provided it has stopped".to_owned(),
            ),
        }
    }

    // -----------------------------------------------------------------------------------------------------------
    // Les commandes.

    pub(crate) fn register_command(
        &self,
        res: &Rc<Resource>,
        name: &str,
        f: Function,
        restricted: bool,
    ) -> Result<(), String> {
        let words = split(name, false);
        if words.len() != 1 {
            return Err(format!("RegisterCommand: '{name}' is not a valid command name (expected a single word)"));
        }
        let key = words[0].to_lowercase();
        let command = Command { resource: res.clone(), function: f, restricted, name: Rc::from(key.as_str()) };
        let old = self.commands.borrow_mut().insert(key, command);
        drop(old);
        self.change();
        Ok(())
    }

    /// `RegisterKeyMapping` : la touche `default`, ou celle que le joueur a choisie à la place, lance `command` ; en `+`, à l'appui, et sa jumelle en `-` au
    /// relâchement. Une commande n'a qu'une touche par appareil, la dernière déclarée.
    pub(crate) fn add_shortcut(&self, res: &Resource, command: &str, label: &str, default: u16) {
        let command = command.trim().to_lowercase();
        let device = crate::keyboard::device(default);
        let code = self.key_choices.borrow().get(&command, device).unwrap_or(default);
        let mut r = self.shortcuts.borrow_mut();
        r.retain(|s| s.command != command || s.device() != device);
        let label = crate::keys::clean(label, &command);
        r.push(Shortcut { resource: res.number, owner: res.name.to_string(), command, label, default, code });
        self.keys_changed.set(true);
    }

    /// La touche qui lance cette commande en ce moment, sur cet appareil : celle du joueur, sinon celle du créateur. `None` : rien n'y est déclaré.
    pub(crate) fn key_of(&self, command: &str, device: u8) -> Option<u16> {
        let command = command.trim().to_lowercase();
        self.shortcuts.borrow().iter().find(|s| s.command == command && s.device() == device && s.resource != crate::keys::PLATFORM).map(|s| s.code).filter(|c| !crate::keyboard::is_none(*c))
    }

    /// Le joueur choisit une autre touche ; `None` : celle du créateur revient. Gardé pour ce serveur.
    pub(crate) fn rebind(&self, command: &str, device: u8, code: Option<u16>) {
        if let Err(e) = self.key_choices.borrow_mut().set(command, device, code) {
            tracing::warn!("{}", macca_locales::say("scripts_key_unsaved", &[&e]));
        }
        for s in self.shortcuts.borrow_mut().iter_mut().filter(|s| s.command == command && s.device() == device) {
            s.code = code.unwrap_or(s.default);
        }
        self.keys_changed.set(true);
    }

    /// Ce serveur a le vocal (`voice_enabled`) : ses touches entrent dans la liste du joueur, au nom de Macca, en tête. Elles parlent à l'hôte, jamais à un script.
    fn offer_voice_keys(&self) {
        let on = self.convar("voice_enabled").is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "on"));
        let mut all = self.shortcuts.borrow_mut();
        if on == all.first().is_some_and(|s| s.resource == crate::keys::PLATFORM) {
            return;
        }
        all.retain(|s| s.resource != crate::keys::PLATFORM);
        if on {
            let choices = self.key_choices.borrow();
            let line = |&(_, command, label, default): &(crate::host::VoiceKey, &str, &str, u16)| Shortcut {
                resource: crate::keys::PLATFORM,
                owner: "Macca".to_owned(),
                command: command.to_owned(),
                label: macca_locales::text(label).to_owned(),
                default,
                code: choices.get(command, crate::keyboard::device(default)).unwrap_or(default),
            };
            all.splice(0..0, crate::keys::VOICE.iter().map(line));
        }
        self.keys_changed.set(true);
    }

    /// La liste des touches pour le menu, si elle a changé, dans l'ordre où les ressources les ont déclarées.
    pub(crate) fn tell_keys(&self) {
        self.offer_voice_keys();
        if !self.keys_changed.replace(false) {
            return;
        }
        if let Some(host) = &self.host {
            let line = |s: &Shortcut| crate::keys::KeyLine {
                resource: s.owner.clone(),
                command: s.command.clone(),
                label: s.label.clone(),
                device: s.device(),
                default: s.default,
                code: s.code,
            };
            host.keys(self.shortcuts.borrow().iter().map(line).collect());
        }
    }

    /// Une touche (clavier, souris, manette) enfoncée ou relâchée dans la fenêtre du jeu (quand aucun de nos menus ni une page web ne
    /// la prend) : les commandes qui lui sont liées partent.
    pub(crate) fn key(self: &Rc<Self>, vk: u16, pressed: bool) {
        if crate::keyboard::is_none(vk) {
            return;
        }
        self.on_pad.set(vk >= crate::keyboard::PAD);
        for s in self.shortcuts.borrow().iter().filter(|s| s.code == vk && s.resource == crate::keys::PLATFORM) {
            if let (Some(host), Some(voice)) = (&self.host, crate::keys::VOICE.iter().find(|v| v.1 == s.command)) {
                host.voice_key(voice.0, pressed);
            }
        }
        let commands: Vec<String> = self
            .shortcuts
            .borrow()
            .iter()
            .filter(|s| s.code == vk && s.resource != crate::keys::PLATFORM)
            .filter_map(|s| match (s.command.strip_prefix('+'), pressed) {
                (Some(name), true) => Some(format!("+{name}")),
                (Some(name), false) => Some(format!("-{name}")),
                (None, true) => Some(s.command.clone()),
                (None, false) => None,
            })
            .collect();
        for c in commands {
            self.command_line(&c);
        }
    }

    /// Les noms des commandes des ressources, par ordre alphabétique.
    pub(crate) fn commands_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.commands.borrow().keys().cloned().collect();
        names.sort();
        names
    }

    /// Exécute une ligne de commande pour `source` (0 : la console). Faux si ce moteur ne connaît pas la commande.
    /// Un joueur passe par la liste de droits : une commande du moteur ou restreinte demande `command.<name>`, une
    /// ouverte passe sauf refus. La console et chaque joueur en solo (`Settings::all_rights`) ont tous les droits.
    pub(crate) fn command(self: &Rc<Self>, text: &str, source: u32) -> bool {
        let words = split(text, false);
        let Some(first) = words.first() else { return true };
        let name = first.to_lowercase();
        let found = self.commands.borrow().get(&name).cloned();
        if let Some(c) = found {
            if !self.allowed_command(source, &c.name, c.restricted) {
                self.refuse_command(source, &c.name, &format!("no permission command.{}", c.name));
                return true;
            }
            let lua = &c.resource.lua;
            let arguments = lua.create_sequence_from(words[1..].iter().map(String::as_str)).and_then(|t| {
                let raw = Value::String(lua.create_string(text)?);
                // Pour un script, il n'y a que des joueurs et la console : de loin, c'est la console, et son droit vient d'être vérifié.
                let source = if source == afar::AFAR { 0 } else { source };
                Ok(MultiValue::from_vec(vec![Value::Integer(i64::from(source)), Value::Table(t), raw]))
            });
            let what = What::Command(c.name.clone());
            match arguments {
                Ok(a) => {
                    let issue = self.launch(&c.resource, c.function.clone(), what.clone(), a);
                    self.conclude(&c.resource, &what, issue);
                }
                Err(e) => self.error(&c.resource, &what, &error_message(&e)),
            }
            self.sweep_references();
            return true;
        }
        if !self.resources_command() {
            return false;
        }
        let from_engine = ENGINE_COMMANDS.contains(&name.as_str())
            || (self.server() && [&RIGHTS_COMMANDS[..], &BAN_COMMANDS, &NOTICE_COMMANDS, &FILE_COMMANDS].iter().any(|c| c.contains(&name.as_str())));
        if !from_engine {
            return false;
        }
        if !self.allowed_command(source, &name, true) {
            self.refuse_command(source, &name, &format!("no permission command.{name}"));
            return true;
        }
        let target = words.get(1).map(String::as_str);
        let _asked_by = AskedBy(&self.asked_by, self.asked_by.replace(if self.all_rights(source) { 0 } else { source }));
        match (name.as_str(), target) {
            ("start" | "ensure" | "stop" | "restart", Some(n)) => self.resource_command(&name, n),
            ("start" | "ensure" | "stop" | "restart", None) => {
                self.outcome(&format!("{name}: expected a resource name"));
            }
            ("refresh", _) => self.refresh(),
            ("set" | "setr" | "sets", _) => match (target, words.get(2)) {
                (Some(convar), Some(_)) => self.place_convar(convar, &words[2..].join(" "), name == "setr"),
                _ => self.outcome(&format!("{name}: expected a name and a value")),
            },
            ("add_ace" | "remove_ace" | "add_principal" | "remove_principal", _) => self.change_rights(&words, source),
            ("test_ace" | "list_aces" | "list_principals", _) => self.read_rights(&name, &words[1..], source),
            ("kick" | "ban" | "unban" | "bans", _) => self.ban_command(&name, &words, source),
            // Tel qu'il est tapé : les guillemets et les espaces d'une phrase restent.
            ("announce", _) => {
                self.announce(text.trim_start().split_once(char::is_whitespace).map_or("", |(_, said)| said), source);
            }
            ("warn", Some(player)) => match player.parse() {
                Ok(player) => {
                    self.warn_for(player, &words[2..].join(" "), source);
                }
                Err(_) => self.answer(source, "warn: expected a connected player number, then what to tell them"),
            },
            ("warn", None) => self.answer(source, "warn: expected a connected player number, then what to tell them"),
            ("exec", Some(file)) => self.read_again(file, source),
            ("exec", None) => self.answer(source, "exec: expected a .cfg file"),
            _ => return false,
        }
        true
    }

    // -----------------------------------------------------------------------------------------------------------
    // les droits des joueurs (la liste : `rights.rs`).

    /// Si `source` a tous les droits : la console du serveur (0), tout le côté client (le PC du joueur), et chaque
    /// joueur en solo.
    fn all_rights(&self, source: u32) -> bool {
        source == 0 || !self.server() || self.settings.all_rights
    }

    /// Les principaux d'un joueur admis, ou de l'administrateur de loin ; `None` : il n'est pas là.
    fn principals(&self, player: u32) -> Option<Vec<String>> {
        if player == afar::AFAR {
            return self.visitor.borrow().as_ref().map(|v| v.principals.clone());
        }
        self.players.borrow().get(&player).map(|j| Rights::player_principals(player, &j.identifiers))
    }

    /// Ce que la liste dit d'une commande pour ces principaux : `command.<name>` permis ; une commande ouverte, rien
    /// ne la refuse.
    fn judge_command(&self, principals: &[String], name: &str, restricted: bool) -> bool {
        match self.rights.borrow().judge(principals, &format!("command.{name}")) {
            Verdict::Allowed => true,
            Verdict::Refuse => false,
            Verdict::Nothing => !restricted,
        }
    }

    /// Si `source` peut lancer la commande `name`.
    fn allowed_command(&self, source: u32, name: &str, restricted: bool) -> bool {
        self.all_rights(source) || self.principals(source).is_some_and(|p| self.judge_command(&p, name, restricted))
    }

    /// `IsPlayerAceAllowed` : si le joueur a `object`. Un joueur absent : non ; en solo : oui. `command.<name>` d'une
    /// commande d'une ressource dit si le joueur peut la lancer (une commande ouverte : oui, sauf refus).
    pub(crate) fn allowed_player(&self, player: u32, object: Option<&str>) -> bool {
        // Celui qui attend à l'entrée a déjà ses droits : une liste d'invités, une priorité dans une file.
        let waiting = || self.connecting(player).map(|j| Rights::player_principals(player, &j.identifiers));
        let Some(principals) = self.principals(player).or_else(waiting) else { return false };
        if self.settings.all_rights {
            return true;
        }
        let Some(object) = object else { return false };
        let command = object
            .to_lowercase()
            .strip_prefix("command.")
            .and_then(|name| self.commands.borrow().get(name).map(|c| (c.name.clone(), c.restricted)));
        match command {
            Some((name, restricted)) => self.judge_command(&principals, &name, restricted),
            None => self.rights.borrow().allowed(&principals, object),
        }
    }

    /// Dit à ce joueur les outils de F8 que ses droits lui ouvrent, même quand ils sont ouverts à tous : le réglage peut changer en route. Et le nom du serveur, pour son lanceur.
    fn tell_tools(&self, player: u32) {
        let name = self.convar("server_name").unwrap_or_default();
        let payload = Arc::from(crate::reserved::told(|command| self.allowed_command(player, command, true), self.console_for(player), &name));
        self.send(Target::Player(player), Message::Event { name: crate::reserved::EVENT.into(), payload });
    }

    /// Le port de la console web, si elle s'ouvre de loin et que ce joueur a le droit d'y entrer.
    pub(crate) fn console_for(&self, player: u32) -> Option<u16> {
        let port = Some(self.console.get()).filter(|p| *p != 0)?;
        self.principals(player).is_some_and(|p| self.rights.borrow().allowed(&p, crate::reserved::CONSOLE)).then_some(port)
    }

    /// Sa porte s'ouvre à ce port, ou se ferme.
    pub(crate) fn open_console(&self, port: u16) {
        if self.console.replace(port) != port {
            self.tell_all_tools();
        }
    }

    /// Les droits ont changé.
    fn tell_all_tools(&self) {
        let players: Vec<u32> = self.players.borrow().keys().copied().collect();
        players.into_iter().for_each(|p| self.tell_tools(p));
    }

    /// Écrit une ligne à la console F8 d'un joueur : un événement que son client écrit lui-même.
    fn tell_at_player(&self, player: u32, text: &str) {
        // Sa page montre le journal du serveur.
        if player == afar::AFAR {
            return self.output.alert(text);
        }
        if let Ok(payload) = crate::msgpack::encoder_arguments(&[ScriptValue::text(text)]) {
            let message = Message::Event { name: CONSOLE_EVENT.into(), payload: payload.into() };
            self.send(Target::Player(player), message);
        }
    }

    /// La réponse à une commande : à la console du serveur (en solo, c'est aussi celle du joueur) ; à la console F8
    /// d'un joueur du multijoueur.
    fn answer(&self, source: u32, text: &str) {
        if self.all_rights(source) {
            self.output.alert(text);
        } else {
            self.tell_at_player(source, text);
        }
    }

    /// `start`, `ensure`, `stop` et `restart` d'une ressource, ou d'une catégorie `[…]` : chacune des siennes, comme dans un `.cfg`.
    fn resource_command(self: &Rc<Self>, name: &str, target: &str) {
        let category = target.starts_with('[');
        let targets = if category { self.catalog().category(target) } else { vec![target.to_owned()] };
        if targets.is_empty() {
            return self.outcome(&format!("category {target} is empty or missing"));
        }
        let from = self.number() as u32;
        for n in targets.iter().filter(|n| !category || name == "stop" || !self.settings.off(n)) {
            match (name, self.active(n).map(|r| r.number)) {
                // Dans une catégorie : déjà faite, avec une autre dont elle dépend, ou avant la commande.
                ("stop", None) | ("start", Some(_)) if category => {}
                ("ensure" | "restart", Some(number)) if number > from => {}
                ("stop", _) => self.stop(n),
                // `ensure` redémarre une ressource qui tourne déjà.
                ("restart", _) | ("ensure", Some(_)) => self.restart(n),
                _ => {
                    if let Err(e) = self.start(n) {
                        self.outcome(&e);
                    }
                }
            }
        }
    }

    /// Ce que donne une commande : au journal du serveur, et au joueur qui l'a tapée.
    fn outcome(&self, text: &str) {
        self.output.alert(text);
        self.tell_asker(text);
    }

    /// Une ligne à la console F8 du joueur dont la commande est en train de se faire ; rien si c'est la console ou un script.
    fn tell_asker(&self, text: &str) {
        let player = self.asked_by.get();
        // De loin, sa page montre déjà le journal.
        if player == 0 || player == afar::AFAR {
            return;
        }
        // Le chemin du dossier ne regarde que la machine du serveur.
        let folder = self.catalog.borrow().scriptings.display().to_string();
        if folder.is_empty() { self.tell_at_player(player, text) } else { self.tell_at_player(player, &text.replace(&folder, "the server's resources")) }
    }

    /// Qui parle, au journal et dans la liste des bannis.
    fn author(&self, source: u32) -> String {
        match source {
            0 => "console".to_owned(),
            afar::AFAR => self.visitor.borrow().as_ref().map_or_else(String::new, |v| format!("{} ({})", afar::called(v), v.principals.join(", "))),
            player => format!("{} (player {player})", self.player_name(player)),
        }
    }

    fn player_name(&self, player: u32) -> String {
        self.players.borrow().get(&player).map(|j| j.name.clone()).unwrap_or_default()
    }

    /// Une commande refusée à un joueur : dite à sa console F8, et au journal du serveur une fois de temps en temps par
    /// joueur et par commande (le nom est celui d'une commande connue, pas un texte du joueur).
    fn refuse_command(&self, player: u32, name: &str, why: &str) {
        self.tell_at_player(player, &format!("access denied for command '{name}' ({why})"));
        if player == afar::AFAR {
            return;
        }
        self.rare_alert(&format!("droit:{player}:{name}"), || {
            format!("command '{name}' from player {player} ({}) denied: {why}", self.player_name(player))
        });
    }

    /// `kick`, `ban`, `unban`, `bans`, déjà permises à `source`. Un ban vise
    /// l'identifiant Macca du joueur s'il en a un, sinon son IP (et le dit : une IP peut être partagée). Chaque décision
    /// va au journal du serveur.
    /// Les IP bannies, au transport du serveur : refusées dès la poignée de main.
    pub(crate) fn push_banned_addresses(&self) {
        if !self.server() {
            return;
        }
        let list = self.bans.borrow().addresses(crate::bans::now());
        if let Some(t) = self.transport.borrow_mut().as_mut() {
            t.banned_addresses(list);
        }
    }

    /// Expulse pour `source`. Faux : il n'est pas là.
    pub(super) fn kick_for(self: &Rc<Self>, player: u32, reason: &str, source: u32) -> bool {
        let author = self.author(source);
        let reason = if reason.is_empty() { "kicked by an admin" } else { reason };
        let gone = self.send_away(player, reason, None, &author);
        if gone {
            tracing::info!("{}", macca_locales::say("admin_kick", &[&author, &player, &reason]));
            self.answer(source, &format!("player {player} kicked: {reason}"));
        } else {
            self.answer(source, &format!("kick: player {player} is not connected"));
        }
        gone
    }

    /// Bannit ces identifiants pour `source` ; `duration` en secondes, `None` sans fin. Ceux qu'ils désignent partent aussitôt, avec la raison ; ceux qui attendent à l'entrée aussi.
    pub(super) fn ban_for(self: &Rc<Self>, identifiers: Vec<String>, name: &str, reason: &str, duration: Option<u64>, source: u32) {
        let author = self.author(source);
        let (ban, written) = self.bans.borrow_mut().add(identifiers, name, reason, &author, crate::bans::now(), duration);
        if let Err(e) = written {
            self.answer(source, &format!("ban #{} kept in memory only, the list was not written: {e}", ban.number));
        }
        tracing::info!("{}", macca_locales::say("admin_ban", &[&author, &ban.line()]));
        self.answer(source, &format!("banned: {}", ban.line()));
        self.push_banned_addresses();
        self.decided(Decided::Banned, &ban.identifiers, name, &author, reason, (ban.expires > 0).then_some(ban.expires * 1_000));
        let hit = |j: &Player| ban.identifiers.iter().any(|i| j.identifiers.contains(i));
        let mut targeted: Vec<u32> = self.players.borrow().iter().filter(|(_, j)| hit(j)).map(|(n, _)| *n).collect();
        targeted.extend(self.arrivals.those(hit));
        for player in targeted {
            self.kick(player, &ban.message(), None);
        }
    }

    /// Lève les bannissements que `target` désigne : `#3`, `3`, ou un identifiant. Faux : aucun.
    pub(super) fn unban_for(self: &Rc<Self>, target: &str, source: u32) -> bool {
        let author = self.author(source);
        let (lifted, written) = self.bans.borrow_mut().remove(target);
        if lifted.is_empty() {
            self.answer(source, &format!("unban: no ban matches '{target}'"));
        }
        for ban in &lifted {
            tracing::info!("{}", macca_locales::say("admin_unban", &[&author, &ban.number, &ban.identifiers.join(", ")]));
            self.answer(source, &format!("ban #{} lifted ({})", ban.number, ban.identifiers.join(", ")));
            self.decided(Decided::Unbanned, &ban.identifiers, &ban.name, &author, "", None);
        }
        if let Err(e) = written {
            self.answer(source, &format!("unban: the list was not written: {e}"));
        }
        if !lifted.is_empty() {
            self.push_banned_addresses();
        }
        !lifted.is_empty()
    }

    /// Pour l'histoire des joueurs. Sans identifiant Macca, il n'en a pas : son adresse n'y entre jamais.
    fn decided(&self, what: Decided, identifiers: &[String], name: &str, by: &str, reason: &str, until: Option<u64>) {
        for who in identifiers.iter().filter(|i| i.starts_with("macca:")) {
            self.visited(visits::What::Decided { what, who: who.clone(), name: name.to_owned(), by: by.to_owned(), reason: reason.to_owned(), until });
        }
    }

    fn visited(&self, what: visits::What) {
        if self.settings.visits {
            self.visits.borrow_mut().push(what);
        }
    }

    fn ban_command(self: &Rc<Self>, name: &str, words: &[String], source: u32) {
        // La raison est bornée : elle doit tenir dans le message d'expulsion et dans la liste.
        let rest = |from: usize| -> String {
            words.get(from..).map(|w| w.join(" ")).unwrap_or_default().chars().take(200).collect()
        };
        let now = crate::bans::now();
        match name {
            "kick" => {
                let Some(player) = words.get(1).and_then(|w| w.parse::<u32>().ok()) else {
                    self.answer(source, "kick: expected a connected player number, then an optional reason");
                    return;
                };
                self.kick_for(player, &rest(2), source);
            }
            "ban" => {
                let usage = "ban: expected a player number or an identifier (macca:…, ip:…), a duration (30m, 12h, 7d, \
                             2w, perm), then an optional reason";
                let (Some(target), Some(duration)) = (words.get(1), words.get(2)) else {
                    self.answer(source, usage);
                    return;
                };
                let Some(duration) = crate::bans::duration(duration) else {
                    self.answer(source, &format!("ban: unreadable duration '{duration}' (30m, 12h, 7d, 2w, perm)"));
                    return;
                };
                let (identifiers, player_name) = if let Ok(player) = target.parse::<u32>() {
                    let Some(record) = self.player(player) else {
                        let text = format!("ban: player {player} is not connected; give an identifier instead");
                        self.answer(source, &text);
                        return;
                    };
                    let with = |prefix: &str| -> Vec<String> {
                        record.identifiers.iter().filter(|i| i.starts_with(prefix)).cloned().collect()
                    };
                    let (macca, ip) = (with("macca:"), with("ip:"));
                    if macca.is_empty() && !ip.is_empty() {
                        self.answer(
                            source,
                            "ban: this player has no Macca identifier, banned by IP: anyone sharing this IP (family, \
                             box) is banned too",
                        );
                    }
                    (if macca.is_empty() { ip } else { macca }, record.name)
                } else if target.contains(':') {
                    (vec![target.clone()], String::new())
                } else {
                    self.answer(source, usage);
                    return;
                };
                if identifiers.is_empty() {
                    self.answer(source, "ban: no identifier to ban for this player");
                    return;
                }
                self.ban_for(identifiers, &player_name, &rest(3), duration, source);
            }
            "unban" => {
                let Some(target) = words.get(1) else {
                    self.answer(source, "unban: expected a ban number (#3) or an identifier");
                    return;
                };
                self.unban_for(target, source);
            }
            _ => {
                let lines: Vec<String> = self.bans.borrow().active(now).iter().map(|b| b.line()).collect();
                if lines.is_empty() {
                    self.answer(source, "no active ban");
                }
                for line in lines {
                    self.answer(source, &line);
                }
            }
        }
    }

    /// `add_ace`, `remove_ace`, `add_principal`, `remove_principal`, déjà permises à `source`. Un joueur ne change pas
    /// un principal qu'il porte ; ses changements vont au journal du serveur.
    fn change_rights(&self, words: &[String], source: u32) {
        let directive = match Directive::read(words) {
            Some(Ok(d)) => d,
            Some(Err(e)) => {
                self.answer(source, &e);
                return;
            }
            None => return,
        };
        let player = !self.all_rights(source);
        if player {
            let principals = self.principals(source).unwrap_or_default();
            if self.rights.borrow().carries(&principals, directive.principal()) {
                self.refuse_command(source, directive.command(), "a player cannot change their own permissions");
                return;
            }
        }
        let done = self.rights.borrow_mut().apply(&directive);
        if done.is_ok() {
            self.tell_all_tools();
        }
        match done {
            Err(e) => self.answer(source, &e),
            Ok(()) if player => {
                self.output.line(&format!("{}: {directive}", self.author(source)));
            }
            Ok(()) => {}
        }
    }

    /// `test_ace <joueur ou principal> <objet>`, `list_aces [mot]`, `list_principals [mot]` : ce que la liste dit, et par quelles lignes.
    fn read_rights(&self, name: &str, words: &[String], source: u32) {
        let lines = match (name, words) {
            ("test_ace", [who, object]) => {
                let player = who.parse::<u32>().ok();
                let principals = player.map_or_else(|| Some(vec![who.clone()]), |p| self.principals(p));
                let Some(principals) = principals else { return self.answer(source, &format!("test_ace: no player {who}")) };
                let rights = self.rights.borrow();
                // Une ressource : tout, sauf ce qui lui est retiré, ou rien, sauf ce qui lui est donné.
                let resource = who.strip_prefix("resource.").map(|name| rights.resource_may(name, object));
                let verdict = match rights.judge(&principals, object) {
                    _ if resource == Some(true) => "allowed",
                    _ if resource == Some(false) => "denied",
                    Verdict::Allowed => "allowed",
                    Verdict::Refuse => "denied",
                    Verdict::Nothing => "not given: a restricted command stays closed, an open one stays open",
                };
                let mut lines = vec![format!("{} {}: {verdict}", readable(who, 96), readable(object, 96))];
                lines.extend(rights.reasons(&principals, object).iter().map(|l| format!("  {l}")));
                lines
            }
            ("test_ace", _) => return self.answer(source, "test_ace: expected <player number or principal> <object>"),
            _ => self.rights.borrow().lines(name == "list_aces", words.first().map_or("", String::as_str)),
        };
        if lines.is_empty() {
            return self.answer(source, &format!("{name}: nothing"));
        }
        for line in lines.iter().take(RIGHTS_LINES) {
            self.answer(source, line);
        }
        if lines.len() > RIGHTS_LINES {
            self.answer(source, &format!("{name}: {} more, add a word to narrow the list", lines.len() - RIGHTS_LINES));
        }
    }

    /// `exec <fichier.cfg>` : il est relu pendant que le serveur tourne.
    fn read_again(self: &Rc<Self>, file: &str, source: u32) {
        let line = match Configuration::of(file, &self.catalog()) {
            Ok(configuration) => {
                let done = self.apply(&configuration);
                macca_locales::say("scripts_exec", &[&file, &done.rights, &done.taken, &done.convars, &done.started])
            }
            Err(e) => return self.answer(source, &e),
        };
        tracing::info!("{line}");
        if !self.all_rights(source) && source != afar::AFAR {
            self.tell_at_player(source, &line);
        }
    }

    /// Une commande qu'un joueur a envoyée et que personne ne connaît. En solo : comme à la console. En multijoueur :
    /// dite au joueur, et au journal du serveur une fois de temps en temps par joueur (le nom vient de lui).
    fn player_unknown_command(&self, player: u32, text: &str) {
        if self.all_rights(player) {
            self.unknown_command(text);
            return;
        }
        let first = readable(text.split_whitespace().next().unwrap_or(""), 96);
        self.tell_at_player(player, &format!("unknown command: {first}"));
        self.rare_alert(&format!("inconnue:{player}"), || format!("unknown command from player {player}: {first}"));
    }

    /// Un script du serveur demande `object` : ce que l'exploitant a décidé pour sa ressource (`Rights::resource_may`). Côté joueur, rien à demander.
    pub(crate) fn may(&self, res: &Resource, object: &str) -> Result<(), String> {
        if !self.server() || self.rights.borrow().resource_may(&res.name, object) {
            return Ok(());
        }
        Err(format!("this server does not give '{object}' to {0} (in permissions.cfg: add_ace resource.{0} {object} allow)", res.name))
    }

    /// `ExecuteCommand` : une ressource a toujours ses propres commandes ; une autre demande `command.<nom>`, comme à un joueur.
    pub(crate) fn command_from(self: &Rc<Self>, res: &Resource, text: &str) -> Result<(), String> {
        if let Some(name) = split(text, false).first().map(|w| w.to_lowercase())
            && self.commands.borrow().get(&name).is_none_or(|c| c.resource.name != res.name)
        {
            self.may(res, &format!("command.{name}"))?;
        }
        self.command_line(text);
        Ok(())
    }

    /// Une ligne tapée ou donnée par `ExecuteCommand` : ici si on la connaît, sinon chez le serveur.
    pub(crate) fn command_line(self: &Rc<Self>, text: &str) {
        if self.tool_command(text) || self.command(text, 0) {
            return;
        }
        if !self.server() && self.server_id.get() != 0 {
            self.send(Target::Server, Message::Command { text: text.to_owned() });
            return;
        }
        self.unknown_command(text);
    }

    /// `profiler`, `eventmon` et `why` ; faux si la ligne dit autre chose.
    fn tool_command(&self, text: &str) -> bool {
        self.profiler_command(text) || self.eventmon_command(text) || self.why_command(text)
    }

    fn unknown_command(&self, text: &str) {
        let first = text.split_whitespace().next().unwrap_or("");
        self.output.alert(&format!("unknown command: {first} (type 'help' for the command list)"));
    }

    /// Relit le dossier des ressources.
    fn refresh(&self) {
        // Des ressources reçues en mémoire n'ont pas de dossier à relire ; le serveur envoie
        // lui-même un nouveau catalogue quand elles changent.
        if self.catalog.borrow().source.in_memory() {
            self.output.alert("refresh: the resources come from the server, there is no directory to rescan");
            return;
        }
        let scriptings = self.catalog.borrow().scriptings.clone();
        let new = Arc::new(Catalog::read(&scriptings));
        for r in &new.notes {
            self.output.alert(r);
        }
        for (name, e) in &new.errors {
            self.output.alert(&format!("{name}: {e}"));
        }
        let how_many = new.manifests.len();
        let refused = if new.errors.is_empty() { String::new() } else { format!(", {} refused: see the server log", new.errors.len()) };
        self.tell_asker(&format!("refresh: {how_many} resource(s){refused}"));
        self.output.line(&format!("refresh: {how_many} resource(s) in {}", scriptings.display()));
        *self.catalog.borrow_mut() = new.clone();
        self.read_sizes.borrow_mut().clear();
        if let Some(f) = &*self.on_catalog.borrow() {
            f(new);
        }
    }

    // -----------------------------------------------------------------------------------------------------------
    // Les convars.

    pub(crate) fn convar(&self, name: &str) -> Option<String> {
        self.convars.borrow().get(name).map(|c| c.value.clone())
    }

    /// Pose une convar ; répliquée, elle part chez les clients.
    pub(crate) fn place_convar(&self, name: &str, value: &str, replicated: bool) {
        // Une valeur refusée ne s'écrit pas : la convar lue dit toujours la cadence effective.
        if name == "scripting_serverTickRate" && !self.set_ticks(value) {
            return;
        }
        let replicated = {
            let mut convars = self.convars.borrow_mut();
            let replicated = replicated || convars.get(name).is_some_and(|c| c.replicated);
            convars.insert(name.to_owned(), Convar { value: value.to_owned(), replicated });
            replicated
        };
        if replicated && self.server() {
            match self.convar_excess(name, value, true) {
                Some(why) => self.outcome(&why),
                None => self.send(Target::All, Message::Convar { name: name.to_owned(), value: value.to_owned() }),
            }
        }
    }

    /// Pourquoi une convar que les joueurs reçoivent est trop longue pour eux ; `None` : elle part.
    pub(crate) fn convar_excess(&self, name: &str, value: &str, replicated: bool) -> Option<String> {
        let most = crate::frame::Limits::DEFAULT.max_text;
        let sent = self.server() && (replicated || self.convars.borrow().get(name).is_some_and(|c| c.replicated));
        (sent && value.len().max(name.len()) > most).then(|| format!("convar '{name}': {} bytes, the players do not receive it (maximum {most})", value.len()))
    }

    // -----------------------------------------------------------------------------------------------------------
    // L'état global.

    /// Le nom d'un autre joueur, côté client.
    pub(crate) fn shared_name(&self, player: u32) -> Option<ScriptValue> {
        self.read_state(&name_key(player))
    }

    /// La valeur d'une clé de l'état global (`GlobalState.key`).
    pub(crate) fn read_state(&self, key: &str) -> Option<ScriptValue> {
        self.global_state.borrow().get(key).map(|g| g.value.clone())
    }

    /// Pose une clé de l'état global pour la plateforme elle-même, côté serveur : elle part chez tous les clients. `nil` la retire.
    pub(crate) fn write_state(self: &Rc<Self>, key: &str, value: ScriptValue) -> Result<(), String> {
        self.write_bag(flow::By::Macca, bags::GLOBAL, key, value, true)
    }

    // -----------------------------------------------------------------------------------------------------------
    // Démarrer, arrêter.

    /// Applique des fichiers de réglages, au départ du serveur ou relus à sa console : la liste de droits, les convars, puis les ressources dans l'ordre, chacune
    /// après ses dépendances. Ce qui tourne déjà n'est pas redémarré ; celles que les réglages éteignent (`Settings::off`) sont laissées.
    pub(crate) fn apply(self: &Rc<Self>, configuration: &Configuration) -> Applied {
        for note in &configuration.notes {
            self.output.alert(note);
        }
        // Les droits avant les ressources : un script qui les lit à son démarrage les trouve.
        let taken = self.rights.borrow_mut().take_back(&mut self.given.borrow_mut(), &configuration.given);
        let mut done = Applied { taken, ..Applied::default() };
        for directive in configuration.rights() {
            let applied = self.rights.borrow_mut().apply(directive);
            match applied {
                Ok(()) => done.rights += 1,
                Err(e) => self.rare_alert("droits:plein", || e),
            }
        }
        self.tell_all_tools();
        for (name, value, replicated) in configuration.convars() {
            // La cadence suit sa convar dans `place_convar`.
            self.place_convar(&name, &value, replicated);
            done.convars += 1;
        }
        let wanted: Vec<String> = configuration.to_start().into_iter().filter(|n| !self.settings.off(n)).collect();
        for order in &configuration.orders {
            if let Order::Stop(name) = order
                && !wanted.contains(name)
                && self.active(name).is_some()
            {
                self.stop(name);
            }
        }
        let (plan, notes) = startup_plan(&self.catalog(), &wanted);
        for note in &notes {
            self.output.alert(note);
        }
        for name in plan.into_iter().filter(|n| self.active(n).is_none()) {
            if self.settings.off(&name) {
                tracing::info!("{}", macca_locales::say("scripts_off", &[&name]));
                continue;
            }
            match self.start_one(&name) {
                Ok(()) => done.started += 1,
                Err(e) => self.output.alert(&e),
            }
        }
        done
    }

    /// Démarre une ressource et, avant elle, ses dépendances qui ne tournent pas.
    pub(crate) fn start(self: &Rc<Self>, name: &str) -> Result<(), String> {
        if self.active(name).is_some() {
            return Err(format!("{name} is already running"));
        }
        let catalog = self.catalog();
        let (plan, notes) = startup_plan(&catalog, &[name.to_owned()]);
        if !plan.iter().any(|n| n == name) {
            return Err(notes.join("; "));
        }
        for n in plan {
            if self.active(&n).is_none() {
                self.start_one(&n)?;
            }
        }
        Ok(())
    }

    /// Démarre une ressource, sans regarder ses dépendances.
    pub(crate) fn start_one(self: &Rc<Self>, name: &str) -> Result<(), String> {
        if self.active(name).is_some() {
            return Ok(());
        }
        // Une ressource déjà en train de démarrer est refusée et les démarrages imbriqués sont bornés : un `restart` de
        // soi-même au démarrage bouclerait jusqu'au débordement de la pile.
        {
            let in_progress = self.startups.borrow();
            if in_progress.iter().any(|n| n == name) {
                return Err(format!("{name} is already starting (restarted during its own startup?)"));
            }
            if in_progress.len() >= NESTED_STARTUPS {
                return Err(format!("{name}: more than {NESTED_STARTUPS} nested resource starts"));
            }
        }
        self.startups.borrow_mut().push(name.to_owned());
        let _in_startup = InStartup(&self.startups);
        let catalog = self.catalog();
        let manifest = catalog.manifest(name).cloned().ok_or_else(|| catalog.not_why(name))?;
        if self.trigger("onResourceStarting", &[name.into()], Source::Locale) {
            return Err(format!("{name}: startup canceled by a resource (onResourceStarting)"));
        }
        for r in &manifest.notes {
            tracing::info!("{}", macca_locales::say("scripts_note", &[&name, &manifest.file, &r]));
        }
        let res = api::open(self, &manifest).map_err(|e| format!("{name}: could not create Lua state: {e}"))?;
        self.active_resources.borrow_mut().push(res.clone());
        self.per_name.borrow_mut().insert(res.name.clone(), res.clone());
        self.change();
        // Le joueur arrive les mains vides : l'arme de la partie de départ s'en va, une fois, avant les scripts de la première ressource. Le serveur lui donne ce qu'il veut.
        if self.bare_hands.replace(false) {
            self.enter(&res);
            let emptied = res.lua.load("RemoveAllPedWeapons(PlayerPedId())").set_name("=start").exec();
            self.exit();
            if let Err(e) = emptied {
                self.output.alert(&format!("{} error: {}", res.label, error_message(&e)));
            }
        }
        // Les véhicules, les vêtements et les armes qu'elle ajoute existent au serveur dès ses premiers scripts.
        if self.server() {
            crate::models::add_vehicles(&crate::added_vehicles::of(&manifest.folder));
            crate::clothes::add(&crate::added_clothes::of(&manifest.folder));
            crate::models::add_weapons(&crate::added_weapons::of(&manifest.folder));
        }
        // Ses fichiers pour le jeu d'abord : ses scripts les demandent par leur nom.
        if !self.server() && let Some(host) = &self.host {
            let files = catalog.source.stream(name);
            if !files.is_empty() {
                self.own_effects.set(self.own_effects.get() || files.iter().any(|f| f.path.to_ascii_lowercase().ends_with(".ypt")));
                for problem in host.stream(name, &files) {
                    self.output.alert(&format!("{} {problem}", res.label));
                }
            }
        }
        // La page web avant les scripts : leurs premiers SendNUIMessage l'attendent. Sans page, ses images se montrent quand même dans celles des autres.
        if !self.server()
            && let Some(host) = &self.host
        {
            match self.page_of(&manifest) {
                Some(page) => host.page_open(&page),
                None if manifest.files.is_empty() => {}
                None => host.page_lend(&crate::host::ResourcePage::lent(&manifest, &catalog.source)),
            }
        }
        let scripts = match self.side {
            Side::Client => &manifest.scripts_client,
            Side::Server => &manifest.server_scripts,
        };
        for script in manifest.shared_scripts.iter().chain(scripts) {
            if !res.running() {
                break;
            }
            self.load(&res, &catalog.source, script);
        }
        if !res.running() {
            return Err(format!("{name} stopped during startup"));
        }
        res.state.set(State::Running);
        self.arrivals.forget_door();
        self.sweep_references();
        tracing::info!("{}", macca_locales::say("scripts_started", &[&res.label, &manifest.version()]));
        // L'erreur elle-même reste au serveur : elle peut porter ce qu'un admin n'a pas à lire.
        self.tell_asker(&format!("{name} started{}", if res.broken.get() { ", with errors in its files: see the server log" } else { "" }));
        let side = if self.server() { "onServerResourceStart" } else { "onClientResourceStart" };
        self.trigger("onResourceStart", &[name.into()], Source::Locale);
        self.trigger(side, &[name.into()], Source::Locale);
        if self.server() {
            self.send(Target::All, Message::Resource { name: name.to_owned(), start: true });
        }
        Ok(())
    }

    /// Exécute un fichier de la ressource ; une erreur s'écrit avec le fichier et la ligne, et les suivants se chargent
    /// quand même. Seule une source se compile, et son texte est effacé sitôt compilé.
    fn load(self: &Rc<Self>, res: &Rc<Resource>, source: &crate::source::Source, script: &crate::manifest::Script) {
        let name = script.name.as_str();
        let read = match source.read_script(script) {
            Ok(c) => c,
            Err(e) => return self.broken(res, name, &format!("this file cannot be read: {e}")),
        };
        if !source.in_memory() {
            self.read_sizes.borrow_mut().insert(script.path.clone(), read.len() as u64);
        }
        if crate::source::code_compile(&read) {
            return self.broken(res, name, "compiled code is refused (attempt to load a binary chunk): only sources are compiled");
        }
        // La marque d'ordre des octets de l'UTF-8, que des éditeurs posent en tête de fichier.
        let code = read.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&read);
        if js::to_build(name) {
            return self.broken(res, name, "build it into one .js file first (docs/scripting/javascript.md)");
        }
        if js::is_javascript(name) {
            self.load_javascript(res, name, code);
            return;
        }
        let mut code = crate::hash::grave_accents(code);
        self.enter(res);
        // Le bytecode seulement ici : traduire tout le fichier en code machine coûtait environ 0,35 µs par octet (14 µs par
        // ligne), d'un coup, dans le tick du démarrage. Le code natif suit, un fichier
        // par tick, pour les fichiers qui tiennent dans NATIVE_MAX_BYTES ; les plus gros restent interprétés.
        res.lua.enable_jit(false);
        let function =
            res.lua.load(&*code).set_name(format!("@{name}")).set_mode(mlua::chunk::ChunkMode::Text).into_function();
        res.lua.enable_jit(true);
        if let Ok(f) = &function
            && code.len() <= NATIVE_MAX_BYTES
        {
            self.natives_pending.borrow_mut().push_back((Rc::downgrade(res), f.clone()));
        }
        if let std::borrow::Cow::Owned(copy) = &mut code {
            crate::source::erase(copy);
        }
        drop(code);
        drop(read);
        let result = function.and_then(|f| f.call::<()>(()));
        self.exit();
        self.note_long(res, || Passage::Loading(name));
        let outage = res.outage.borrow_mut().take();
        match (result, outage) {
            (Err(e), _) => {
                self.broken(res, name, &error_message(&e));
            }
            // Le fichier est allé au bout, mais une coroutine qu'il avait lancée a été coupée par la garde.
            (Ok(()), Some((message, _))) => self.broken(res, name, &message),
            (Ok(()), None) => {}
        }
    }

    /// Un de ses fichiers ne s'est pas chargé : une erreur comme une autre, et elle le reste.
    fn broken(&self, res: &Resource, file: &str, message: &str) {
        res.broken.set(true);
        self.error(res, &file, message);
    }

    /// Un fichier JavaScript : l'état JavaScript de la ressource naît au premier.
    fn load_javascript(self: &Rc<Self>, res: &Rc<Resource>, name: &str, code: &[u8]) {
        self.enter(res);
        let js = match res.js.get() {
            Some(js) => Ok(js.clone()),
            None => js::Js::new(self, res).inspect(|js| {
                let _ = res.js.set(js.clone());
            }),
        };
        let done = js.and_then(|js| js.load(name, code));
        self.exit();
        self.note_long(res, || Passage::Loading(name));
        let outage = res.outage.borrow_mut().take();
        if let Some(why) = outage.map(|o| o.0).or(done.err()) {
            self.broken(res, name, &why);
        }
    }

    /// Arrête une ressource, et d'abord celles qui dépendent d'elle.
    pub(crate) fn stop(self: &Rc<Self>, name: &str) {
        if self.active(name).is_none() {
            self.outcome(&format!("{name} is not running"));
            return;
        }
        for dependent in self.dependent(name).into_iter().rev() {
            self.output.line(&format!("{dependent} is stopping because it depends on {name}"));
            self.stop_one(&dependent);
        }
        self.stop_one(name);
    }

    /// Les ressources en marche qui dépendent de `name`, de près ou de loin, dans l'ordre de démarrage.
    fn dependent(&self, name: &str) -> Vec<String> {
        let active_resources = self.active_resources();
        let mut sockets: Vec<String> = vec![name.to_owned()];
        let mut change = true;
        while change {
            change = false;
            for r in &active_resources {
                if !sockets.iter().any(|p| **p == *r.name) && r.manifest.dependencies.iter().any(|d| sockets.contains(d)) {
                    sockets.push(r.name.to_string());
                    change = true;
                }
            }
        }
        active_resources.iter().map(|r| r.name.to_string()).filter(|n| n != name && sockets.contains(n)).collect()
    }

    /// Arrête une ressource, sans regarder qui dépend d'elle.
    pub(crate) fn stop_one(self: &Rc<Self>, name: &str) {
        let Some(res) = self.active(name) else { return };
        let side = if self.server() { "onServerResourceStop" } else { "onClientResourceStop" };
        res.state.set(State::Stopping);
        self.trigger("onResourceStop", &[name.into()], Source::Locale);
        self.trigger(side, &[name.into()], Source::Locale);
        res.state.set(State::Stopped);
        if self.server() {
            self.release_voices(res.number);
            self.delete_created(res.number);
        } else {
            self.delete_shared(res.number);
        }
        self.remove_made(res.number);
        self.forget_doors(res.number);
        self.forget_portraits(res.number);
        self.clear_texts(res.number);
        self.forget_lent(res.number);
        self.release_models(res.number);
        self.natives_pending.borrow_mut().retain(|(r, _)| r.upgrade().is_some_and(|r| r.number != res.number));
        if !self.server()
            && (res.manifest.metadata("ui_page", 0).is_some() || !res.manifest.files.is_empty())
            && let Some(host) = &self.host
        {
            host.page_close(name);
        }
        if !self.server()
            && let Some(host) = &self.host
        {
            host.stream_close(name);
            host.hud_release(name);
            host.gps_release(name);
            host.music_release(name);
            host.game_script_release(name);
            host.game_text_release(name);
        }
        if let Some(s) = res.tracked.get() {
            s.close();
        }
        if let Some(s) = &self.watch {
            s.forget(res.number);
        }
        self.active_resources.borrow_mut().retain(|r| r.number != res.number);
        self.per_name.borrow_mut().remove(name);
        self.change();
        {
            let mut subscribers = self.subscribers.borrow_mut();
            for list in subscribers.values_mut() {
                list.retain(|r| r.number != res.number);
            }
            subscribers.retain(|_, list| !list.is_empty());
            self.subscribers_changed.set(true);
        }
        let commands: Vec<Command> = {
            let mut c = self.commands.borrow_mut();
            let names: Vec<String> =
                c.iter().filter(|(_, v)| v.resource.number == res.number).map(|(k, _)| k.clone()).collect();
            names.iter().filter_map(|n| c.remove(n)).collect()
        };
        drop(commands);
        let before = self.shortcuts.borrow().len();
        self.shortcuts.borrow_mut().retain(|s| s.resource != res.number);
        self.keys_changed.set(self.keys_changed.get() || self.shortcuts.borrow().len() != before);
        let references: Vec<Reference> = {
            let mut registry = self.references.borrow_mut();
            let numbers: Vec<u64> =
                registry.table.iter().filter(|(_, r)| r.resource.number == res.number).map(|(n, _)| *n).collect();
            numbers.iter().filter_map(|n| registry.table.remove(n)).collect()
        };
        drop(references);
        // Ceux qui attendaient un résultat de cette ressource reçoivent une erreur plutôt que d'attendre toujours.
        let mut threads: Vec<ScriptThread> = res.threads.borrow_mut().drain(..).collect();
        threads.extend(res.parked.borrow_mut().drain().map(|(_, f)| f));
        for thread in threads {
            if let Some(sequence) = thread.sequence {
                self.deliver(&res, &thread.what, sequence, Err(format!("resource {name} has stopped")));
            }
        }
        tracing::info!("{}", macca_locales::say("scripts_stopped", &[&res.label]));
        self.tell_asker(&format!("{name} stopped"));
        self.graveyard.borrow_mut().push(res);
        self.work.set(true);
        if self.server() {
            self.send(Target::All, Message::Resource { name: name.to_owned(), start: false });
        }
    }

    /// Redémarre une ressource ; celles qui dépendent d'elle sont arrêtées avec elle et redémarrées après.
    pub(crate) fn restart(self: &Rc<Self>, name: &str) {
        let dependent = self.dependent(name);
        if self.active(name).is_some() {
            self.stop(name);
        }
        for n in std::iter::once(name.to_owned()).chain(dependent) {
            if self.active(&n).is_none()
                && let Err(e) = self.start(&n)
            {
                self.outcome(&e);
            }
        }
    }

    /// Arrête toutes les ressources, la dernière démarrée d'abord.
    pub(crate) fn all_stop(self: &Rc<Self>) {
        for res in self.active_resources().into_iter().rev() {
            self.stop_one(&res.name);
        }
        self.leave_doors();
        self.cleanup(self.clock.micros());
        // Les valeurs gardées (`SetResourceKvp`) s'écrivent en fond : tout est sur le disque
        // avant la fin.
        if let Err(e) = self.kvp.clear_all() {
            self.output.alert(&format!("resource values (KVP) not saved: {e}"));
        }
    }

    // -----------------------------------------------------------------------------------------------------------
    // Le transport.

    pub(crate) fn connected(&self) -> bool {
        self.transport.borrow().is_some()
    }

    pub(crate) fn send(&self, target: Target, message: Message) {
        let result = match &mut *self.transport.borrow_mut() {
            Some(t) => t.send(target.clone(), message),
            None => return,
        };
        if let Err(e) = result {
            self.rare_alert(&format!("envoi:{target:?}"), || format!("message not sent: {e}"));
        }
    }

    /// Envoie un événement réseau, s'il tient dans la taille permise. `rate` : étalé, à tant d'octets par seconde (zéro : autant que la liaison le permet).
    pub(crate) fn send_event(&self, res: &Resource, target: Target, name: &str, arguments: &[ScriptValue], rate: Option<f64>) {
        if !self.connected() {
            self.rare_alert(&format!("seul:{name}"), || {
                format!("{} event '{name}' dropped: no remote endpoint is connected", res.label)
            });
            return;
        }
        let payload = match crate::msgpack::encoder_arguments(arguments) {
            Ok(c) => c,
            Err(e) => {
                self.output.alert(&format!("{} event '{name}' not sent: {e}", res.label));
                return;
            }
        };
        let weight = name.len() + payload.len();
        let target = if target == Target::All && self.server() {
            Target::Group(self.players_numbers())
        } else { target };
        let mut max = self.settings.max_event;
        if let Some(rate) = rate.filter(|_| weight > crate::latent::WHOLE) {
            let readers = self.latent_readers(&target);
            if !readers.is_empty() {
                max = self.settings.max_latent;
                if weight <= max {
                    traffic::note(traffic::Way::Sent, name, weight);
                    self.flows(flow::By::Resource(&res.name), name, weight, &target);
                    return self.send_slowly(target, readers, name, payload, rate);
                }
            }
        }
        if weight > max {
            self.rare_alert(&format!("gros:{name}"), || {
                format!("{} event '{name}' not sent: {weight} bytes, maximum {max}", res.label)
            });
            return;
        }
        traffic::note(traffic::Way::Sent, name, weight);
        self.flows(flow::By::Resource(&res.name), name, weight, &target);
        self.send(target, Message::Event { name: name.into(), payload: payload.into() });
    }

    /// Ceux de `target` qui savent lire un envoi étalé ; le serveur est le 0.
    fn latent_readers(&self, target: &Target) -> Vec<u32> {
        let players = self.players.borrow();
        let reads = |id: &u32| players.get(id).is_some_and(|p| p.latent);
        match target {
            Target::Server => if self.latent.borrow().server_reads { vec![0] } else { Vec::new() },
            Target::Player(id) => Some(*id).filter(reads).into_iter().collect(),
            Target::Group(ids) => ids.iter().copied().filter(reads).collect(),
            Target::All => Vec::new(),
        }
    }

    /// En file, morceau par morceau ([`Engine::latent_turn`]). Un jeu qui ne sait pas les lire le reçoit d'un coup, s'il tient dans un événement.
    fn send_slowly(&self, target: Target, readers: Vec<u32>, name: &str, payload: Vec<u8>, rate: f64) {
        if let Target::Group(ids) = &target {
            let others: Vec<u32> = ids.iter().copied().filter(|id| !readers.contains(id)).collect();
            if !others.is_empty() && name.len() + payload.len() <= self.settings.max_event {
                self.send(Target::Group(others.into()), Message::Event { name: name.into(), payload: payload.as_slice().into() });
            } else if !others.is_empty() {
                self.rare_alert(&format!("gros:{name}"), || format!("event '{name}' not sent to {} players: their Macca is too old for one this big", others.len()));
            }
        }
        let (body, now) = (crate::latent::body(name, &payload), self.clock.micros());
        let mut latent = self.latent.borrow_mut();
        for to in readers {
            latent.push(to, body.clone(), rate, now);
        }
    }

    /// Les morceaux dus partent. Ne coûte rien sans envoi étalé.
    fn latent_turn(&self, now: u64) {
        if self.latent.borrow().idle() {
            return;
        }
        let due = {
            let transport = self.transport.borrow();
            let waiting = |player: u32| transport.as_ref().map_or(0, |t| t.waiting(player));
            self.latent.borrow_mut().due(now, self.settings.latent_per_second, waiting)
        };
        for (to, payload) in due {
            let target = if to == 0 { Target::Server } else { Target::Player(to) };
            self.send(target, Message::Event { name: crate::latent::EVENT.into(), payload });
        }
    }

    /// Un morceau ; l'événement se déclenche avec le dernier. Vide, du serveur : il sait les lire.
    fn latent_piece(self: &Rc<Self>, payload: &[u8], from: u32) {
        if payload.is_empty() && !self.server() {
            self.latent.borrow_mut().server_reads = true;
            return;
        }
        // Un joueur peut en avoir moins en route que le serveur : sa mémoire est celle de tous.
        let max = if self.server() { self.settings.max_latent / 4 } else { self.settings.max_latent };
        let received = self.latent.borrow_mut().receive(from, payload, max, self.clock.micros());
        match received {
            Ok(None) => {}
            Ok(Some(body)) => match crate::latent::open(&body) {
                Some((name, arguments)) => {
                    traffic::note(traffic::Way::Received, name, body.len());
                    self.distribute(name, Arguments::MessagePack(arguments), Source::Network(from), None);
                }
                None => self.refuse_event(crate::latent::EVENT, from, "unreadable"),
            },
            Err(reason) => self.refuse_event(crate::latent::EVENT, from, &reason),
        }
    }

    /// Traite les messages arrivés. Rend leur nombre. Côté serveur, rend la main au-delà de [`RECEPTION_MAX_US`]
    /// ([`Engine::interrupted_reception`] le dit).
    pub(crate) fn receive_messages(self: &Rc<Self>) -> usize {
        let mut n = 0;
        let start = self.clock.micros();
        self.interrupted_reception.set(false);
        loop {
            if self.server() && n % 8 == 7 && self.clock.micros().saturating_sub(start) >= RECEPTION_MAX_US {
                self.interrupted_reception.set(true);
                break;
            }
            // Le catalogue donné avant un message passe avant lui : la ressource qui suit démarre sur les nouveaux
            // fichiers. De même, le retour d'un joueur passe avant ce qu'il a envoyé pendant la coupure.
            let (catalog, resume, received) = match &mut *self.transport.borrow_mut() {
                Some(t) => {
                    let catalog = t.catalog();
                    match t.resume() {
                        Some(resume) => (catalog, Some(resume), None),
                        None => (catalog, None, t.receive()),
                    }
                }
                None => (None, None, None),
            };
            if let Some(catalog) = catalog {
                self.change_catalog(catalog);
            }
            if let Some((player, outage)) = resume {
                self.player_resume(player, outage);
                continue;
            }
            let Some((origin, message)) = received else { break };
            n += 1;
            match origin {
                Origin::Server if !self.server() => self.server_message(message),
                Origin::Player(player) if self.server() => self.player_message(player, message),
                other => self.rare_alert("origine", || {
                    format!("ignoring message from {other:?}: unexpected on this side")
                }),
            }
        }
        self.deliver_answers();
        self.deliver_database();
        self.deliver_voice_invites();
        n
    }

    /// La dernière réception a rendu la main avant d'avoir tout lu : la suite est à reprendre sans attendre.
    pub(crate) fn interrupted_reception(&self) -> bool {
        self.interrupted_reception.get()
    }

    /// Un événement arrivé par le transport : décodé, puis remis aux ressources qui l'ont déclaré.
    fn received_event(self: &Rc<Self>, name: &str, payload: &[u8], from: u32) {
        if name.len() + payload.len() > self.settings.max_event {
            let weight = name.len() + payload.len();
            self.refuse_event(name, from, &format!("{weight} bytes, maximum {}", self.settings.max_event));
            return;
        }
        self.distribute(name, Arguments::MessagePack(payload), Source::Network(from), None);
    }

    fn server_message(self: &Rc<Self>, message: Message) {
        match message {
            Message::Welcome { id } => {
                self.server_id.set(id);
                tracing::info!("{}", macca_locales::say("scripts_admitted", &[&id]));
                if let Some(host) = &self.host {
                    host.server_waits(None);
                }
            }
            Message::Session { number } if self.server_id.get() != 0 => {
                self.estimation.replace(Some(crate::time::Client::new(number)));
                self.server_clock.clear();
                self.probe_next.set(0);
                self.probe_if_of();
            }
            Message::Response { probe, t1, mark } => {
                if let Some(e) = self.estimation.borrow_mut().as_mut() {
                    e.receive(probe,t1,mark,self.clock.micros());
                }
            }
            Message::Kick { reason } => {
                self.estimation.replace(None);
                self.server_clock.clear();
                self.to_confirm.borrow_mut().clear();
                self.output.alert(&format!("kicked by the server: {reason}"));
                self.server_id.set(0);
                for res in self.active_resources().into_iter().rev() {
                    self.stop_one(&res.name);
                }
            }
            Message::Event { name, payload } if &*name == CONSOLE_EVENT => self.write_server(&payload),
            Message::Event { name, payload } if &*name == crate::reserved::EVENT => crate::reserved::hear(&payload),
            Message::Event { name, payload } if &*name == crate::notice::EVENT => self.hear_notice(&payload),
            Message::Event { name, payload } if &*name == crate::transport::WAITING_EVENT => self.told_to_wait(&payload),
            // Dit à son lanceur, lu par le jeu qui vient de prendre sa place : l'accueil suit.
            Message::Event { name, .. } if &*name == crate::transport::TURN_EVENT => {}
            Message::Event { name, payload } if &*name == entities::DELETE_EVENT => self.told_to_delete(&payload),
            Message::Event { name, payload } if &*name == remote::EVENT => self.asked_native(&payload),
            Message::Event { name, payload } if &*name == crate::latent::EVENT => self.latent_piece(&payload, SERVER_SOURCE),
            Message::Event { name, payload } => {
                traffic::note(traffic::Way::Received, &name, name.len() + payload.len());
                self.received_event(&name, &payload, SERVER_SOURCE);
            }
            Message::Convar { name, value } => {
                self.convars.borrow_mut().insert(name, Convar { value, replicated: true });
            }
            Message::State { key, payload } => self.received_state(&key, &payload),
            Message::Resource { name, start: true } => {
                if let Err(e) = self.start_one(&name) {
                    self.output.alert(&e);
                }
            }
            Message::Resource { name, start: false } => self.stop_one(&name),
            // Les messages d'entité vont au jeu, jamais aux scripts.
            Message::Entity { payload } => {
                if let Some(host) = &self.host {
                    host.entity(&payload);
                }
            }
            other => self.rare_alert("message", || format!("unexpected message from the server: {other:?}")),
        }
    }

    /// Une ligne que le serveur écrit à notre console F8 ([`CONSOLE_EVENT`] : un refus,
    /// une commande inconnue). Le texte vient d'un autre programme : borné, sans caractère de contrôle.
    fn write_server(&self, payload: &[u8]) {
        if payload.len() > self.settings.max_event {
            return;
        }
        let arguments = crate::msgpack::decode_arguments(payload).unwrap_or_default();
        if let Some(text) = arguments.first().and_then(ScriptValue::as_text) {
            let text: String = text.chars().filter(|c| !c.is_control()).take(512).collect();
            self.output.alert(&format!("server: {text}"));
        }
    }

    /// Le serveur nous fait patienter, et dit pourquoi (`deferrals.update`).
    fn told_to_wait(&self, payload: &[u8]) {
        if payload.len() > self.settings.max_event || self.server_id.get() != 0 {
            return;
        }
        let arguments = crate::msgpack::decode_arguments(payload).unwrap_or_default();
        if let (Some(text), Some(host)) = (arguments.first().and_then(ScriptValue::as_text), &self.host) {
            host.server_waits(Some(text));
        }
    }

    /// Se présente au serveur (une fois le transport posé).
    pub(crate) fn introduce(&self) {
        let name = self.local_player.as_ref().map_or_else(|| "Player".to_owned(), |j| j.name.clone());
        let mut identifiers = vec!["license:solo".to_owned()];
        identifiers.extend(self.settings.game_version.as_deref().map(crate::game_version::declaration));
        identifiers.extend(self.settings.language.as_deref().map(crate::player_language::declaration));
        identifiers.push(crate::latent::READS.to_owned());
        self.send(Target::Server, Message::Arrival { name, identifiers });
    }

    fn player_message(self: &Rc<Self>, player: u32, message: Message) {
        match message {
            Message::Probe(probe) if self.players.borrow().contains_key(&player) => {
                let t1 = self.us_session();
                let response = self.ticks.borrow().as_ref()
                    .filter(|s| probe.session == s.session)
                    .map(|s| Message::Response { probe, t1, mark: s.mark(self.us_session()) });
                if let Some(m) = response { self.send(Target::Player(player),m); }
            }
            Message::Arrival { name, identifiers } => self.arrival(player, name, identifiers),
            Message::Departure { reason } => self.departure(player, &reason, "", Leaving::of(&reason)),
            Message::Event { name, payload } => {
                let admitted = self.admit(player, name.len() + payload.len());
                match admitted {
                    Ok(()) if &*name == bags::WRITE_EVENT => self.player_state(player, &payload),
                    Ok(()) if &*name == crate::latent::EVENT => self.latent_piece(&payload, player),
                    Ok(()) if &*name == crate::notice::EVENT => self.notice_fate(player, &payload),
                    Ok(()) => self.received_event(&name, &payload, player),
                    Err(reason) => self.refuse_event(&name, player, reason),
                }
            }
            // Le modèle de son personnage, compté au débit du joueur comme un événement.
            Message::Entity { payload } => match self.admit(player, payload.len()) {
                Ok(()) => {
                    let Some(s) = self.sync() else { return };
                    if let Some(id) = s.creating(player, &payload) {
                        self.entity_creating(id, &*s);
                    } else if !self.refused_by_script(player, &payload, &*s) {
                        s.player_message(player, &payload);
                    }
                }
                Err(reason) => self.rare_alert(&format!("entity:{player}"), || {
                    format!("entity message from player {player} rejected: {reason}")
                }),
            },
            Message::Command { text } => {
                if !self.players.borrow().contains_key(&player) {
                    self.rare_alert(&format!("inconnu:{player}"), || {
                        format!("command from player {player} rejected: player has not joined")
                    });
                // Au même compte que ses événements : une commande coûte autant à ceux qui l'écoutent.
                } else if let Err(reason) = self.admit(player, text.len()) {
                    self.rare_alert(&format!("commande:{player}"), || format!("command from player {player} rejected: {reason}"));
                } else if !self.command(&text, player) {
                    self.player_unknown_command(player, &text);
                }
            }
            other => self.rare_alert("message", || format!("unexpected message from player {player}: {other:?}")),
        }
    }

    /// Un coup, une explosion : le serveur la montre d'abord aux ressources qui l'écoutent, et l'une d'elles peut la refuser. Sans écoute,
    /// rien n'est décodé.
    fn refused_by_script(self: &Rc<Self>, player: u32, payload: &[u8], sync: &dyn EntitySync) -> bool {
        let watched = {
            let subscribers = self.subscribers.borrow();
            PROPOSALS.iter().any(|name| subscribers.contains_key(*name))
        };
        let Some((name, data)) = watched.then(|| sync.proposal(payload)).flatten() else { return false };
        self.trigger(name, &[i64::from(player).into(), data], Source::Player(player))
    }

    /// Compte un événement de `weight` octets au débit du joueur.
    fn admit(&self, player: u32, weight: usize) -> Result<(), &'static str> {
        let t = self.clock.micros();
        let mut players = self.players.borrow_mut();
        let Some(j) = players.get_mut(&player) else { return Err("this player has not joined") };
        let r = &self.settings;
        let seconds = t.saturating_sub(j.time) as f64 / 1_000_000.0;
        j.time = t;
        j.tokens = (j.tokens + seconds * r.events_per_second).min(r.events_burst);
        j.bytes = (j.bytes + seconds * r.bytes_per_second).min(r.bytes_burst);
        if t >= j.end_credit {
            j.tokens_credit = 0.0;
            j.credit_bytes = 0.0;
        }
        let refusal = if j.tokens + j.tokens_credit < 1.0 {
            Some("too many events at once (rate limit exceeded)")
        } else {
            (j.bytes + j.credit_bytes < weight as f64).then_some("too many bytes at once (rate limit exceeded)")
        };
        if let Some(why) = refusal {
            let since = j.flood.filter(|f| t.saturating_sub(f.1) <= US_FLOOD_PAUSE).map_or(t, |f| f.0);
            j.flood = Some((since, t));
            if !r.flood_kick.is_zero() && u128::from(t - since) >= r.flood_kick.as_micros() {
                self.floods.borrow_mut().push(player);
            }
            return Err(why);
        }
        take(&mut j.tokens, &mut j.tokens_credit, 1.0);
        take(&mut j.bytes, &mut j.credit_bytes, weight as f64);
        Ok(())
    }

    /// Ceux dont les événements dépassent le débit sans répit depuis le temps réglé (`scripting_floodKickSeconds`).
    fn expel_floods(self: &Rc<Self>) {
        for player in std::mem::take(&mut *self.floods.borrow_mut()) {
            // Noté plusieurs fois dans le même tour : il ne part qu'une fois.
            if self.send_away(player, "too many events sent to this server, without a break", None, "server") {
                self.output.alert(&format!("player {player} kicked: their events went over the limit for {} s (scripting_floodKickSeconds)", self.settings.flood_kick.as_secs()));
            }
        }
    }

    /// Le joueur revient d'une coupure de `outage` : sa réserve reçoit ce qu'il aurait pu envoyer pendant ce temps
    /// ([`OUTAGE_CREDITED_MAX`] au plus), pour [`US_RESUME_CREDIT`]. Le débit moyen permis ne change pas.
    fn player_resume(&self, player: u32, outage: std::time::Duration) {
        let r = &self.settings;
        let seconds = outage.min(OUTAGE_CREDITED_MAX).as_secs_f64();
        let mut players = self.players.borrow_mut();
        let Some(j) = players.get_mut(&player) else { return };
        j.tokens_credit = seconds * r.events_per_second;
        j.credit_bytes = seconds * r.bytes_per_second;
        j.end_credit = self.clock.micros().saturating_add(US_RESUME_CREDIT);
        tracing::debug!("lua : le joueur {player} revient d'une coupure de {seconds:.1} s");
        drop(players);
        // Les entités de sa zone lui sont renvoyées.
        if let Some(s) = self.sync() {
            s.resume(player);
        }
    }

    fn arrival(self: &Rc<Self>, player: u32, name: String, mut identifiers: Vec<String>) {
        let name: String = name.chars().filter(|c| !c.is_control()).take(64).collect();
        let r = &self.settings;
        if self.players.borrow().contains_key(&player) || self.sent_off(player) { return; }
        let language = crate::player_language::take(&mut identifiers);
        let latent = crate::latent::take(&mut identifiers);
        identifiers.truncate(16);
        let (here, waits) = (!self.away(player), self.connecting(player).is_some());
        // Son lanceur le redit après une coupure.
        if waits && !here { return; }
        // Un joueur banni n'entre pas : il lit la raison, sans que rien ne se déclenche chez les ressources. Son jeu a pu venir d'une autre adresse que son lanceur.
        if self.server() {
            let refused = self.bans.borrow().find(&identifiers, crate::bans::now()).map(|b| (b.number, b.message()));
            if let Some((number, message)) = refused {
                tracing::info!("{}", macca_locales::say("scripts_banned", &[&player, &name, &number]));
                self.send_off(player, message);
                return;
            }
        }
        if waits { return self.came(player, identifiers, language, latent); }
        let incarnation = self.number();
        let record = Player {
            incarnation,
            name: if name.is_empty() { format!("Player {player}") } else { name },
            identifiers,
            language,
            latent,
            tokens: r.events_burst,
            bytes: r.bytes_burst,
            time: self.clock.micros(),
            tokens_credit: 0.0,
            credit_bytes: 0.0,
            end_credit: 0,
            flood: None,
        };
        self.knock(player, record, here);
    }

    /// Il entre : son numéro, son personnage, l'état du moment, les ressources ; puis `playerJoining`.
    fn welcome(self: &Rc<Self>, player: u32, record: Player) {
        let incarnation = record.incarnation;
        // Son identifiant Macca vérifié dans la ligne d'arrivée.
        let macca = record.identifiers.iter().find(|i| i.starts_with("macca:")).map_or(macca_locales::text("macca.server.scripts_no_identity"), |i| i.as_str());
        tracing::info!("{}", macca_locales::say("scripts_arrives", &[&player, &record.name, &macca]));
        let (name, latent) = (record.name.clone(), record.latent);
        let who = record.identifiers.iter().find(|i| i.starts_with("macca:")).cloned();
        self.visited(visits::What::Joined { player, name: name.clone(), who });
        self.players.borrow_mut().insert(player, record);
        self.numbers.replace(None);
        self.groups.borrow_mut().enter(crate::world::Player(player,incarnation),0);
        self.send(Target::Player(player), Message::Welcome { id: player });
        if latent {
            self.send(Target::Player(player), Message::Event { name: crate::latent::EVENT.into(), payload: Arc::from([]) });
        }
        if let Some(s) = self.ticks.borrow().as_ref() {
            self.send(Target::Player(player), Message::Session { number: s.session });
        }
        // Son personnage naît avant tout script, `GetPlayerPed` le rend dès `playerJoining`.
        if let Some(s) = self.sync()
            && let Some(payload) = s.arrival(player, 0)
        {
            self.send(Target::Player(player), Message::Entity { payload });
        }
        let replicated: Vec<(String, String)> = {
            let convars = self.convars.borrow();
            convars.iter().filter(|(_, c)| c.replicated).map(|(n, c)| (n.clone(), c.value.clone())).collect()
        };
        for (name, value) in replicated.into_iter().filter(|(n, v)| self.convar_excess(n, v, true).is_none()) {
            self.send(Target::Player(player), Message::Convar { name, value });
        }
        // (La forme envoyée de chaque clé est gardée : rien n'est recodé à chaque arrivée.)
        let state: Vec<(Arc<str>, Arc<[u8]>)> =
            self.global_state.borrow().values().filter(|g| g.replicated && !self.comes_with_its_entity(&g.key)).map(|g| (g.key.clone(), g.payload.clone())).collect();
        if self.flowing.get() {
            let weight = state.iter().map(|(key, payload)| key.len() + payload.len()).sum();
            self.flows(flow::By::Arrivals, "GlobalState, Player.state", weight, &Target::Player(player));
        }
        for (key, payload) in state {
            self.send(Target::Player(player), Message::State { key, payload });
        }
        // Son nom chez tous les joueurs (`GetPlayerName` côté client), les leurs lui arrivent avec l'état global.
        let _ = self.write_state(&name_key(player), ScriptValue::text(&name));
        for res in self.active_resources() {
            if res.state.get() == State::Running {
                self.send(Target::Player(player), Message::Resource { name: res.name.to_string(), start: true });
            }
        }
        // Après tout le reste : un événement ferme son arrivée, qui part au débit des fichiers.
        self.tell_tools(player);
        self.trigger("playerJoining", &[player.to_string().into()], Source::Player(player));
    }

    /// `by` : la ressource qui l'a renvoyé, vide sinon.
    fn departure(self: &Rc<Self>, player: u32, reason: &str, by: &str, why: Leaving) {
        if self.gave_up(player, reason) {
            return;
        }
        if !self.players.borrow().contains_key(&player) {
            return;
        }
        self.say_left(player, reason, by, why);
        self.visited(visits::What::Left { player });
        self.unread.borrow_mut().retain(|(p, _)| *p != player);
        self.numbers.replace(None);
        if let Some(j) = self.players.borrow_mut().remove(&player) {
            self.groups.borrow_mut().leave(crate::world::Player(player,j.incarnation));
        }
        let _ = self.write_state(&name_key(player), ScriptValue::Nil);
        self.drop_bag(&format!("player:{player}"));
        self.forget_witness(player);
        self.forget_voice(player);
        self.latent.borrow_mut().forget(player);
        // Son personnage part après `playerDropped`, qui peut encore le lire.
        if let Some(s) = self.sync() {
            s.departure(player);
        }
        tracing::info!("{}", macca_locales::say("scripts_left", &[&player, &reason]));
    }

    fn say_left(self: &Rc<Self>, player: u32, reason: &str, by: &str, why: Leaving) {
        self.trigger("playerDropped", &[reason.into(), by.into(), (why as i64).into()], Source::Player(player));
    }

    /// Le serveur s'arrête : chaque joueur est dit parti, tant que les ressources peuvent encore garder ce qui est à lui.
    pub(crate) fn say_all_left(self: &Rc<Self>) {
        let players: Vec<u32> = self.players.borrow().keys().copied().collect();
        for player in players {
            self.say_left(player, crate::transport::SHUTTING_DOWN, "", Leaving::Stop);
        }
    }

    /// Renvoie un joueur ; `by` : la ressource qui le fait (`DropPlayer`), `None` : le serveur.
    pub(crate) fn kick(self: &Rc<Self>, player: u32, reason: &str, by: Option<&str>) -> bool {
        self.send_away(player, reason, by, by.unwrap_or_default())
    }

    /// `signed` : au nom de qui, dans l'histoire des joueurs ; vide, elle n'en dit rien.
    fn send_away(self: &Rc<Self>, player: u32, reason: &str, by: Option<&str>, signed: &str) -> bool {
        if self.turn_away(player, reason) {
            return true;
        }
        // Lu avant : parti, il n'a plus ni nom ni identifiant.
        let Some(j) = self.players.borrow().get(&player).cloned() else { return false };
        self.send(Target::Player(player), Message::Kick { reason: reason.to_owned() });
        self.departure(player, reason, by.unwrap_or_default(), if by.is_some() { Leaving::Resource } else { Leaving::Server });
        if !signed.is_empty() {
            self.decided(Decided::Kicked, &j.identifiers, &j.name, signed, reason, None);
        }
        true
    }

    pub(crate) fn player(&self, number: u32) -> Option<Player> {
        // Celui qui attend à l'entrée a déjà un nom et des identifiants.
        self.players.borrow().get(&number).cloned().or_else(|| self.connecting(number))
    }

    fn connection(&self, id: u32) -> Option<crate::world::Player> {
        self.players.borrow().get(&id).map(|j| crate::world::Player(id,j.incarnation))
    }

    pub(crate) fn checked_position(&self, id: u32, p: crate::world::Position) -> bool {
        let Some(j) = self.connection(id) else { return false };
        let mut groups = self.groups.borrow_mut();
        if self.sync.borrow().is_some() && groups.instance(j) != Some(p.instance) {
            return false;
        }
        groups.placer(j, p)
    }

    fn set_instance(&self, j: crate::world::Player, instance: u32) {
        if self.groups.borrow().instance(j) == Some(instance) {
            return;
        }
        self.groups.borrow_mut().enter(j, instance);
        if let Some(s) = self.sync() {
            s.set_instance(j.0, instance);
        }
    }

    /// À la demande seulement. Un relevé de l'ancienne instance peut encore être le dernier
    /// publié quand le script a déjà basculé le joueur. Il ne doit pas le ramener dans l'ancienne.
    fn refresh_positions(&self) {
        let Some(s) = self.sync() else { return };
        let mut groups = self.groups.borrow_mut();
        let tick = s.positions(self.positions_tick.get(), &mut |id, position| {
            let Some(j) = self.connection(id) else { return };
            match position {
                Some(p) if groups.instance(j) == Some(p.instance) => { groups.placer(j, p); }
                _ => groups.forget_position(j),
            }
        });
        self.positions_tick.set(tick);
    }

    /// Les numéros des joueurs admis, dans l'ordre (une liste partagée : la copier ne coûte rien).
    pub(crate) fn players_numbers(&self) -> Arc<[u32]> {
        if let Some(n) = &*self.numbers.borrow() {
            return n.clone();
        }
        let n: Arc<[u32]> = self.players.borrow().keys().copied().collect();
        self.numbers.replace(Some(n.clone()));
        n
    }

    // -----------------------------------------------------------------------------------------------------------
    // Le tick.

    /// Un tour : les messages arrivés, puis les fils dus, puis le ménage. Ne coûte presque rien quand rien n'est dû.
    /// Rend l'heure du tick.
    pub(crate) fn tick(self: &Rc<Self>) -> u64 {
        self.tick_number.set(self.tick_number.get() + 1);
        if self.profiled.get() {
            self.profiler_tick();
            self.why_tick();
        }
        if self.flowing.get() {
            self.eventmon_tick();
        }
        self.receive_messages();
        self.expel_floods();
        if !self.server() && self.server_id.get() != 0 {
            self.probe_if_of();
            self.publish_clock();
        }
        let now = self.clock.micros();
        if now >= self.wake_next.get() {
            self.advance_threads(now);
        }
        self.show_drawn();
        self.latent_turn(now);
        if self.work.replace(false) {
            self.cleanup(now);
        }
        self.sweep_bags(now);
        self.follow_plates(now);
        self.follow_doors(now);
        self.follow_portraits(now);
        self.check_arrivals(now);
        if !self.server() {
            self.entities.borrow_mut().forget(now / 1000);
        }
        // Le nettoyage de la mémoire piloté, dans son budget, hors de tout script.
        if self.pilot.pending() && self.stack.borrow().is_empty() {
            self.pilot.image(self.tick_number.get(), self.budget_gc);
        }
        self.native_turn();
        now
    }

    /// Le code natif d'un fichier chargé en bytecode, un par tick, hors de tout script ; celui d'une ressource arrêtée
    /// est oublié. Ses fonctions déjà créées passent au code natif (il est porté par leurs prototypes).
    fn native_turn(&self) {
        if !self.stack.borrow().is_empty() {
            return;
        }
        let Some((res, f)) = self.natives_pending.borrow_mut().pop_front() else { return };
        let Some(res) = res.upgrade().filter(|r| !matches!(r.state.get(), State::Stopped)) else { return };
        // SAFETY : la fonction est sur la pile le temps de l'appel ; luau_codegen_compile ne lève pas d'erreur Lua.
        let compiled = unsafe {
            res.lua.exec_raw::<()>(&f, |state| {
                mlua::ffi::luau_codegen_compile(state, -1);
                mlua::ffi::lua_pop(state, 1);
            })
        };
        if let Err(e) = compiled {
            tracing::debug!("lua : {} code natif non fait : {e}", res.label);
        }
    }

    /// Combien de fichiers attendent encore leur code natif.
    #[cfg(test)]
    pub(crate) fn natives_pending(&self) -> usize {
        self.natives_pending.borrow().len()
    }

    /// Dans combien de microsecondes le prochain fil est dû (`None` : aucun fil n'attend une heure).
    pub(crate) fn deadline_next(&self) -> Option<u64> {
        let p = self.wake_next.get();
        (p != u64::MAX).then(|| p.saturating_sub(self.clock.micros()))
    }

    /// Après du travail : le temps de chaque ressource est noté, les budgets vérifiés, les références lâchées
    /// décomptées, les états Lua des ressources arrêtées détruits.
    fn cleanup(&self, now: u64) {
        let tick = self.tick_number.get();
        let (held, mut waited) = (self.held.take(), None);
        for res in self.active_resources.borrow().iter() {
            let micros = res.micros_tick.replace(0);
            if micros == 0 {
                continue;
            }
            // Au plus ce qu'elle a pris : l'attente du tour ne se partage pas entre ressources, elle se dit une fois de trop plutôt que jamais.
            let mut waited = || micros.min(*waited.get_or_insert_with(|| held + self.clock.waited(&self.woke.get())));
            if self.profiled.get() {
                self.why_waited(res, &mut waited);
            }
            let longest = res.longest.take();
            res.measure.borrow_mut().note(tick, micros);
            if let Some(s) = res.tracked.get() {
                self.pilot.observer(s, tick, res.lua.used_memory());
            }
            if self.budget != 0 && micros > self.budget {
                let (last, silenced) = res.budget_alert.get();
                if last != 0 && now.saturating_sub(last) < 5_000_000 {
                    res.budget_alert.set((last, silenced + 1));
                } else {
                    res.budget_alert.set((now.max(1), 0));
                    let also = match silenced {
                        0 => String::new(),
                        n => format!(" ({n} more overruns since the last warning)"),
                    };
                    let most = longest.map(|(own, what)| format!(", {:.2} of them in {what}", own as f64 / 1000.0)).unwrap_or_default();
                    // Au moins un tiers : en dessous, le script reste la raison.
                    let held = Some(waited()).filter(|w| w * 3 >= micros).map(|w| format!(". The computer is busy: {:.2} ms were spent waiting for it, not working", w as f64 / 1000.0)).unwrap_or_default();
                    self.output.alert(&format!(
                        "{} took {:.2} ms in one tick (budget: {:.2} ms){most}{held}{also}",
                        res.label,
                        micros as f64 / 1000.0,
                        self.budget as f64 / 1000.0
                    ));
                }
            }
        }
        let released = std::mem::take(&mut *self.to_free.borrow_mut());
        if !released.is_empty() {
            let removed: Vec<Reference> = {
                let mut registry = self.references.borrow_mut();
                released
                    .into_iter()
                    .filter_map(|n| {
                        let r = registry.table.get_mut(&n)?;
                        r.carriers = r.carriers.saturating_sub(1);
                        if r.carriers == 0 { registry.table.remove(&n) } else { None }
                    })
                    .collect()
            };
            drop(removed);
        }
        self.sweep_references();
        if self.stack.borrow().is_empty() {
            let dead = std::mem::take(&mut *self.graveyard.borrow_mut());
            drop(dead);
        }
    }

    /// Ce que le relevé nomme a changé (une ressource, une commande).
    fn change(&self) {
        self.generation.set(self.generation.get() + 1);
    }

    /// Le numéro des changements de ce que le relevé nomme.
    pub(crate) fn generation(&self) -> u64 {
        self.generation.get()
    }

    /// L'état de chaque ressource en marche, pour `resmon`, `resources` et le menu admin.
    /// Les joueurs, pour les points d'accès publics du serveur (`/players.json`).
    pub(crate) fn players_snapshot(&self) -> Vec<crate::client::PublicPlayer> {
        let players = self.players.borrow();
        players
            .iter()
            .map(|(&id, p)| crate::client::PublicPlayer { id, name: p.name.clone(), identifiers: p.identifiers.clone() })
            .collect()
    }

    pub(crate) fn snapshot(&self) -> Vec<ResmonLine> {
        let (tick, flow) = (self.tick_number.get(), self.flow.borrow());
        self.active_resources
            .borrow()
            .iter()
            .map(|res| {
                let measure = res.measure.borrow();
                let (us_mean, max_us) = measure.read(tick);
                ResmonLine {
                    resource: res.name.to_string(),
                    server: self.server(),
                    us_mean,
                    max_us,
                    total_us: measure.total_micros,
                    memory: (res.lua.used_memory() + res.js.get().map_or(0, |js| js.memory())) as u64,
                    sent: flow.total(&res.name),
                    errors: res.errors.borrow_mut().read(self.clock.micros()),
                    us_cleanup: res.tracked.get().map_or(0, |s| s.micros.get()),
                    threads: (res.threads.borrow().len() + res.parked.borrow().len()) as u32,
                    handlers: res.handlers.borrow().values().map(|g| g.list.len() as u32).sum(),
                }
            })
            .collect()
    }

    /// Le nombre de références de fonction vivantes (essais).
    #[cfg(test)]
    pub(crate) fn references_count(&self) -> usize {
        self.references.borrow().table.len()
    }
}
