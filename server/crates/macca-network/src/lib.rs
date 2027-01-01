//! Le réseau entre le serveur et les joueurs : le trait `Transport` de la couche sur QUIC (quinn, TLS 1.3, ring).
//! Trois flux par connexion (contrôle, scripts fiables et ordonnés, fichiers en priorité basse) et les datagrammes de
//! la voie rapide. Le fil des scripts n'attend jamais le réseau ; un joueur lent ne bloque que lui.

mod agreement;
mod attempts;
mod broadcast;
mod client;
mod clock;
mod console;
mod content;
mod credit;
mod queues;
mod stream;
mod identity;
mod download;
mod line;
pub mod player_identity;
mod fast_lane;
#[cfg(debug_assertions)]
pub mod convoy;
mod stop;
mod reception;
mod server;
pub mod simulator;
mod sequence;
mod steady;
mod voice;
pub mod voice_host;
pub mod voice_line;
pub mod voice_link;
mod voice_pass;
pub mod voice_relay;

#[cfg(test)]
mod tests;

use std::time::Duration;

/// Le chiffrement du serveur (ring), aussi pour les requêtes HTTP des ressources.
pub use identity::provider as crypto_provider;
pub use agreement::Announcement;
pub use attempts::subscriber;
pub use client::{ClientEndpoint, ProbeRefusal, Probing, Monitor, PlayerLane, PlayerVoices, Seat, discover, probe};
pub use console::{Caller, ConsoleEndpoint, ConsoleLines, ConsoleLink, Keeper, Refusal as ConsoleRefusal, Visitor};
pub use content::ServerContent;
pub use identity::{PublicKey, Identity, Verification};
pub use fast_lane::{KIND_BATCH, FastLaneStats};
pub use reception::Tracked;
pub use download::{Answer, Download, REQUEST_COST};
pub use server::{DOWNLOADS_MAX, DOWNLOADS_PER_ADDRESS, DOWNLOADS_PER_HOST, FilesBudget, FilesPlace, ServerEndpoint, ServerMonitor, ServerVoices, Traffic, VoicesDone};
/// La réponse d'un serveur à un jeu dont la place n'est plus gardée : il entre alors comme les autres.
pub use server::REFUSED_RESUME as SEAT_GONE;
pub use voice::{HEARS, KIND_VOICE};
pub use voice_pass::{Invite, VoiceKey};

pub use macca_resources::frame::Limits;

/// Le protocole le plus récent que parle ce programme. Deux programmes prennent le plus récent qu'ils partagent (`agreement.rs`).
pub const PROTOCOL: u16 = 5;

/// Le protocole annoncé dans TLS (ALPN) : une connexion d'un autre protocole échoue dès la poignée de main.
pub(crate) const ALPN: &[u8] = b"macca/1";

/// Le nom donné au serveur dans TLS : l'épinglage ne regarde que la clé, pas le nom.
pub(crate) const TLS_NAME: &str = "macca";

/// Une place pour un lot plein, son genre et la marge de Quinn au minimum.
pub const SERVER_DATAGRAM_RANGE: std::ops::RangeInclusive<usize> = 1280..=fast_lane::SEND_BUFFER;

/// Les réglages du réseau. Les mêmes servent aux deux bouts ; chacun prend ce qui le concerne.
#[derive(Clone, Debug)]
pub struct Settings {
    /// Le budget de chaque joueur par sens, scripts et poses ensemble, en octets/s ; 0 : sans limite.
    pub bytes_per_second: u32,
    /// Ce que le budget laisse passer d'un coup (l'arrivée et sa base, un gros événement), en octets.
    pub burst: u32,
    /// La file de chaque joueur, par sens : messages en attente au plus.
    pub messages_queue: usize,
    /// La même, en octets.
    pub bytes_queue: usize,
    /// Ce que l'arrivée d'un joueur peut poser d'un coup dans sa file, en octets : les états du serveur, que les réglages bornent. Elle ne compte pas contre la borne d'avant.
    pub arrival_bytes: usize,
    /// Les tailles des trames.
    pub limits: Limits,
    /// Les places pour jouer (serveur).
    pub max_players: usize,
    /// Serveur plein : combien peuvent attendre en plus, tant qu'une ressource les fait patienter à l'entrée (`network_maxWaiting`).
    pub max_waiting: usize,
    /// Sans nouvelles de l'autre côté pendant ce temps, la connexion est perdue (un départ pour le serveur).
    pub inactivity_delay: Duration,
    /// Un signe de vie au moins aussi souvent, pour qu'un joueur silencieux ne soit pas pris pour un joueur perdu.
    pub heartbeat: Duration,
    /// Le temps donné à la connexion et à la poignée de main.
    pub handle_delay: Duration,
    /// Ce que l'autre côté peut envoyer d'avance sur un flux (le contrôle de flux de QUIC), en octets.
    pub window: u32,
    /// De même pour les fichiers d'un serveur, que le joueur reçoit tous par un seul flux.
    pub files_window: u32,
    /// Les fils du réseau (côté serveur ; un seul côté joueur).
    pub threads: usize,
    /// Le contrôle de congestion de QUIC, pour ce qui part de ce bout.
    pub congestion: Congestion,
    /// File d'envoi des datagrammes du serveur par connexion, marge de Quinn comprise.
    pub server_datagram_bytes: usize,
    /// Le budget des fichiers de chaque joueur, à part de celui des scripts, en octets/s ; 0 : sans limite.
    pub files_per_second: u32,
    /// Ce que le budget des fichiers laisse passer d'un coup, en octets.
    pub burst_files: u32,
    /// Le budget des fichiers de tous les joueurs ensemble (serveur), en octets/s ; 0 : sans limite. Il protège la
    /// liaison montante d'un serveur à la maison.
    pub files_total_per_second: u32,
    /// Ce que le budget commun des fichiers laisse passer d'un coup, en octets.
    pub burst_total_files: u32,
    /// Serveur : ses fichiers se donnent aussi avant l'entrée, à un lanceur dont le jeu est fermé (`web_content`).
    pub downloads: bool,
    /// Le joueur : sans progrès de la réception du contenu (un manifeste, un objet) pendant ce temps, elle échoue.
    pub content_delay: Duration,
    /// Le joueur : le serveur prépare encore ses fichiers (le premier démarrage d'un gros serveur), la connexion tient, et sa liste n'est pas venue. On l'attend ce temps.
    pub list_delay: Duration,
    /// Le temps pendant lequel le serveur garde la session d'un joueur coupé (`network_resumeSeconds`) ; 0 : une
    /// coupure est un départ.
    pub resume_delay: Duration,
    /// Serveur : un jeu admis qui ne se présente pas rend sa place après ce temps sans avoir pris un octet de fichier (`network_loadingSeconds`) ; 0 : jamais.
    pub loading_delay: Duration,
    /// Serveur : les tentatives de connexion d'une même adresse IP d'un coup (`network_attemptsBurst`) et ensuite par
    /// minute (`network_attemptsPerMinute`) ; au-delà, elle prouve d'abord qu'elle reçoit, puis elle est ignorée, et notée. `attempts_burst` à 0 :
    /// sans limite.
    pub attempts_burst: u32,
    pub attempts_per_minute: u32,
    /// Serveur : au-delà de tant de poignées de main en cours, une adresse prouve d'abord qu'elle reçoit (le paquet
    /// « Retry » de QUIC, un aller-retour de plus) ; 0 : toujours.
    pub validate_above: usize,
    /// Serveur : la version du jeu sur laquelle il joue (`server_gameVersion`) ; un joueur sur une autre n'entre pas.
    pub game_version: String,
    /// Serveur : les actes de sa clé, signés par sa clé de secours (`macca_listing::name_key`). La sonde les montre, sans les vérifier.
    pub succession: Vec<String>,
    /// Ce que ce bout dit savoir parler ; les essais y mettent d'autres versions que la nôtre.
    pub announces: Announcement,
}

/// Le contrôle de congestion de QUIC : il règle le débit sur ce que le chemin laisse passer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Congestion {
    /// Ce que le serveur envoie suit la ligne de chacun (`line.rs`) ; dans l'autre sens, celui de quinn, qui ralentit à chaque perte, jamais sous ce qu'il faut au jeu (`steady.rs`).
    #[default]
    Cubic,
    /// BBR (expérimental chez quinn) : il mesure le chemin au lieu de réagir aux pertes.
    Bbr,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            bytes_per_second: 64_000,
            burst: 128 << 10,
            messages_queue: 8192,
            bytes_queue: 2 << 20,
            arrival_bytes: 48 << 20,
            limits: Limits::DEFAULT,
            max_players: 64,
            max_waiting: 64,
            // 6 s sans nouvelles et un signe de vie par seconde : une connexion morte se voit vite et la reprise la
            // remplace, sans attendre les renvois espacés de QUIC.
            inactivity_delay: Duration::from_secs(6),
            heartbeat: Duration::from_secs(1),
            handle_delay: Duration::from_secs(10),
            window: 256 << 10,
            files_window: 2 << 20,
            threads: 2,
            congestion: Congestion::Cubic,
            server_datagram_bytes: fast_lane::SEND_BUFFER,
            files_per_second: 8 << 20,
            burst_files: 1 << 20,
            files_total_per_second: 16 << 20,
            burst_total_files: 2 << 20,
            downloads: true,
            content_delay: Duration::from_secs(30),
            list_delay: Duration::from_secs(10 * 60),
            resume_delay: Duration::from_secs(30),
            loading_delay: Duration::from_secs(30 * 60),
            attempts_burst: 30,
            attempts_per_minute: 60,
            validate_above: 32,
            game_version: macca_resources::game_version::FIRST.to_owned(),
            succession: Vec::new(),
            announces: agreement::OURS,
        }
    }
}

/// Pourquoi une connexion se ferme : le code dit à l'autre côté, avec une raison en texte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closing {
    /// Un départ ordinaire (le joueur quitte).
    End,
    /// Le serveur renvoie le joueur (`DropPlayer`).
    Kick,
    /// Les deux ne partagent aucun protocole, ou ne jouent pas sur la même version du jeu.
    Version,
    /// Le serveur est plein.
    Full,
    /// L'autre côté a envoyé ce que le protocole ne permet pas (une trame refusée, un flux inattendu).
    Protocol,
    /// Le joueur ne suit pas : sa file a débordé.
    Slow,
    /// Le serveur s'arrête.
    Stop,
    /// Du serveur : la session ne se reprend pas (jeton faux, périmé ou d'un autre joueur), ou la connexion est
    /// remplacée par une reprise ; du joueur : une tentative abandonnée.
    Resume,
}

impl Closing {
    pub fn code(self) -> u32 {
        match self {
            Closing::End => 0,
            Closing::Kick => 1,
            Closing::Version => 2,
            Closing::Full => 3,
            Closing::Protocol => 4,
            Closing::Slow => 5,
            Closing::Stop => 6,
            Closing::Resume => 7,
        }
    }

    pub fn from(code: u64) -> Option<Closing> {
        Some(match code {
            0 => Closing::End,
            1 => Closing::Kick,
            2 => Closing::Version,
            3 => Closing::Full,
            4 => Closing::Protocol,
            5 => Closing::Slow,
            6 => Closing::Stop,
            7 => Closing::Resume,
            _ => return None,
        })
    }
}

/// Les mesures d'une liaison (un joueur vu du serveur, ou le serveur vu d'un joueur).
#[derive(Clone, Debug, Default)]
pub struct Measures {
    /// Le numéro du joueur (sa `source`).
    pub player: u32,
    pub address: Option<std::net::SocketAddr>,
    /// L'aller-retour estimé par QUIC.
    pub rtt: Duration,
    pub sent_messages: u64,
    pub received_messages: u64,
    /// Les octets des trames, longueurs comprises (le travail utile).
    pub sent_bytes: u64,
    pub received_bytes: u64,
    /// Ce qui attend dans les files, en octets.
    pub outgoing_queue: usize,
    pub incoming_queue: usize,
    /// Les octets UDP, QUIC compris (chiffrement, accusés, renvois).
    pub sent_udp: u64,
    pub received_udp: u64,
    pub sent_packets: u64,
    pub lost_packets: u64,
    /// Les objets du code des ressources passés par le flux des fichiers, et leurs octets.
    pub objects: u64,
    pub objects_bytes: u64,
    /// Les demandes de fichiers refusées (hors du manifeste remis, ou objet illisible chez le serveur).
    pub refuses_objects: u64,
    /// Les manifestes passés (remis par le serveur, reçus par le joueur).
    pub manifests: u64,
    /// Le numéro du dernier contenu : remis au joueur (serveur), prêt chez lui (joueur).
    pub content: u64,
    /// Les reprises faites, et depuis quand la connexion est perdue ; `None` : elle est là.
    pub resumes: u64,
    pub in_resume: Option<Duration>,
    /// La voie rapide.
    pub fast_lane: FastLaneStats,
    /// L'identifiant Macca vérifié du joueur (`macca:…`), vu du serveur ; `None` sans preuve juste.
    pub identity: Option<String>,
}
