//! Les réglages de la couche Lua, bâtis par [`Settings::for_data`] puis champ par champ, jamais lus dans des variables
//! du PC : le joueur ne doit pas pouvoir faire tourner de code de son côté. Débits par défaut : ceux de FXServer.

use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Settings {
    /// Celle de Macca de ce côté (`GetMaccaVersion`).
    pub version: &'static str,
    pub scriptings: PathBuf,
    /// Un dossier de tables de natives en plus de celles du programme.
    pub natives: Option<PathBuf>,
    /// Aucune ressource n'est démarrée.
    pub start_none: bool,
    /// Les ressources laissées éteintes malgré `server.cfg`.
    pub off: Vec<String>,
    pub server: bool,
    pub server_cadence: Duration,
    pub client_budget: Duration,
    pub server_budget: Duration,
    /// Le temps de nettoyage de la mémoire piloté par la couche, par tick (0 : seulement celui de Luau).
    pub client_gc_budget: Duration,
    pub server_gc_budget: Duration,
    /// Zéro : sans garde.
    pub guard: Duration,
    /// En octets ; zéro : sans limite.
    pub memory_max: usize,
    pub max_event: usize,
    /// Un envoi étalé (`latent.rs`) : ce qu'un même bout peut avoir en route vers nous, en octets, et ce que tous prennent ensemble vers un même bout, en octets par seconde.
    pub max_latent: usize,
    pub latent_per_second: f64,
    pub events_per_second: f64,
    pub events_burst: f64,
    pub bytes_per_second: f64,
    pub bytes_burst: f64,
    /// Côté serveur, en octets : ce que pèsent ensemble les valeurs que des joueurs écrivent sur un même état, et tous les états du serveur, que chaque joueur reçoit en arrivant.
    pub player_state_max: usize,
    pub state_max: usize,
    /// Un joueur dont les événements dépassent ces débits sans répit part après ce temps ; zéro : jamais, ils sont seulement refusés.
    pub flood_kick: Duration,
    pub natives_vm: bool,
    /// Les natives en exploration (signature probable) s'appellent par `Citizen.InvokeNative` ; sinon, refusées. Dans
    /// le jeu, seulement en développement, avec un serveur sur ce PC.
    pub natives_exploration: bool,
    pub player_name: Option<String>,
    /// La version du jeu chargé, dite au serveur ([`crate::game_version`]) ; `None` : rien n'est dit.
    pub game_version: Option<String>,
    /// La langue du joueur, dite au serveur ([`crate::player_language`]) ; `None` : rien n'est dit.
    pub language: Option<String>,
    /// Les appels imbriqués d'une ressource à l'autre (événement dans un événement, export dans un export) : au-delà,
    /// une erreur plutôt qu'un débordement de pile.
    pub max_depth: u32,
    /// Où les ressources gardent leurs valeurs (`SetResourceKvp`), un sous-dossier par côté ;
    /// `None` : en mémoire seulement (les essais).
    pub kvp: Option<PathBuf>,
    /// Où l'enregistreur (`profiler`) écrit ses pages ; `None` : il ne tourne pas.
    pub profiles: Option<PathBuf>,
    /// Côté serveur, les mesures sont ouvertes (`metrics_key`) : ce que chaque ressource envoie se compte tout le temps.
    pub measured: bool,
    /// Côté client, le fichier des touches que le joueur a choisies pour ce serveur (`keys.rs`) ; `None` : pas gardées (les essais).
    pub keys: Option<PathBuf>,
    /// Côté client, le joueur arrive les mains vides : l'arme de sa partie de départ s'en va avant la première ressource. Faux pour les essais.
    pub bare_hands: bool,
    /// Côté serveur, les places pour jouer (`network_maxPlayers`) : ceux qui attendent à l'entrée n'en prennent pas.
    pub max_players: usize,
    /// Côté serveur, le temps donné au jeu de celui qui attendait dans son lanceur, une fois son tour venu (`network_arrivalSeconds`).
    pub arrival: Duration,
    /// Côté serveur, le fichier des bannissements (`bans.rs`) ; `None` : en mémoire seulement (les essais).
    pub bans: Option<PathBuf>,
    /// Côté serveur, quelqu'un tient l'histoire des joueurs ([`crate::visits`]) ; sinon rien ne s'en garde.
    pub visits: bool,
    /// Chaque joueur a tous les droits, comme la console : vrai par défaut, pour les essais sans réseau. Le programme
    /// serveur le met à faux, et la liste de droits (`rights.rs`) décide.
    pub all_rights: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            version: "0.0.0",
            scriptings: PathBuf::new(),
            natives: None,
            start_none: false,
            off: Vec::new(),
            server: true,
            server_cadence: Duration::from_millis(20),
            client_budget: Duration::from_millis(2),
            server_budget: Duration::from_millis(10),
            client_gc_budget: Duration::from_micros(250),
            server_gc_budget: Duration::from_micros(500),
            guard: Duration::from_millis(5000),
            memory_max: 512 << 20,
            max_event: 128 << 10,
            max_latent: 8 << 20,
            // La moitié du budget d'un joueur (`network_playerBytesPerSecond`) : le reste du jeu garde l'autre.
            latent_per_second: 32_000.0,
            events_per_second: 50.0,
            events_burst: 200.0,
            bytes_per_second: (128 << 10) as f64,
            bytes_burst: (384 << 10) as f64,
            player_state_max: 128 << 10,
            state_max: 32 << 20,
            flood_kick: Duration::ZERO,
            natives_vm: false,
            natives_exploration: false,
            player_name: None,
            game_version: None,
            language: None,
            max_depth: 24,
            kvp: None,
            profiles: None,
            measured: false,
            keys: None,
            bare_hands: false,
            max_players: usize::MAX,
            arrival: Duration::from_secs(180),
            bans: None,
            visits: false,
            all_rights: true,
        }
    }
}

impl Settings {
    /// Les réglages par défaut pour ce dossier de ressources.
    pub fn for_data(scriptings: &Path) -> Settings {
        Settings {
            scriptings: scriptings.to_path_buf(),
            natives: Some(scriptings.join("natives")),
            ..Settings::default()
        }
    }

    /// Si une ressource reste éteinte par les réglages (`start_none`, `off`).
    pub fn off(&self, name: &str) -> bool {
        self.start_none || self.off.iter().any(|e| e == name)
    }
}
