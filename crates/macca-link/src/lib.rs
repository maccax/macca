//! La liaison entre le jeu (`macca.exe`) et `macca-net.exe`, seul à parler au réseau : le pare-feu interdit tout envoi
//! au jeu. Une mémoire partagée par partie ([`memory`]) porte l'en-tête, deux anneaux sans verrou ([`ring`]) de trames
//! ([`frames`]) et la table des poses ([`table`]) ; le fil de rendu n'y fait qu'au plus un réveil par image.

pub mod ring;
pub mod return_path;
pub mod table;
pub mod frames;

#[cfg(windows)]
pub mod game;
#[cfg(windows)]
pub mod memory;
#[cfg(windows)]
pub mod net;
#[cfg(windows)]
pub mod seat;

use std::time::Duration;

/// La version du format de la liaison. Le jeu et `macca-net` viennent du même paquet ; une autre version est refusée.
pub const VERSION: u32 = 4;

/// La capacité de l'anneau du jeu à `macca-net` : les messages vers le serveur.
pub const CAPACITY_TO_NET: usize = 1 << 20;
/// La capacité de l'anneau de `macca-net` au jeu : les messages du serveur et les fichiers des ressources.
pub const CAPACITY_TO_GAME: usize = 4 << 20;

/// Le genre d'un refus ou d'une coupure, pour que le jeu dise au joueur, en français, ce qui se passe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Kind {
    Other = 0,
    /// La clé du serveur n'est pas celle attendue.
    ContentKey = 1,
    /// Le serveur ne parle pas la même version.
    Version = 2,
    /// Le serveur ne répond pas (adresse, port, serveur arrêté).
    Unreachable = 3,
    /// Le serveur est plein.
    Full = 4,
    /// Le serveur a renvoyé le joueur.
    Kicked = 5,
    /// Les fichiers envoyés par le serveur sont refusés.
    Content = 6,
    /// Le serveur s'arrête.
    Stop = 7,
    /// La connexion est perdue (plus de réponse).
    Lost = 8,
    /// L'adresse du serveur est illisible.
    Address = 9,
    /// La liaison elle-même : `macca-net` s'est arrêté, ou la mémoire partagée est abîmée.
    Link = 10,
    /// Le serveur n'a pas laissé entrer le joueur (une ressource, à l'entrée) : il n'a jamais été dedans.
    Refused = 11,
}

impl Kind {
    pub fn from(n: u8) -> Kind {
        match n {
            1 => Kind::ContentKey,
            2 => Kind::Version,
            3 => Kind::Unreachable,
            4 => Kind::Full,
            5 => Kind::Kicked,
            6 => Kind::Content,
            7 => Kind::Stop,
            8 => Kind::Lost,
            9 => Kind::Address,
            10 => Kind::Link,
            11 => Kind::Refused,
            _ => Kind::Other,
        }
    }
}

/// Les réglages de la liaison (les mêmes des deux côtés ; les essais les raccourcissent).
#[derive(Clone, Debug)]
pub struct Settings {
    /// Sans signe de vie de l'autre côté pendant ce temps, il est tenu pour mort.
    pub life_delay: Duration,
    /// Le même, avant le tout premier signe de vie (le démarrage de `macca-net`, qu'un antivirus peut retenir).
    pub startup_delay: Duration,
    /// La période du signe de vie et des regards sur l'autre côté.
    pub pulse: Duration,
    /// Les fichiers reçus que le jeu garde en mémoire, au plus (octets).
    pub max_files: u64,
    /// Un fichier reçu, au plus (octets) : la limite de l'envoi du code.
    pub max_file: u64,
    /// Les messages reçus qui attendent le tick du jeu, au plus, en nombre puis en octets : au-delà, la liaison ne lit
    /// plus, et le serveur finit par freiner ce joueur (comme le réseau le fait).
    pub messages_queue: usize,
    pub bytes_queue: usize,
    /// Les tailles des trames de la couche.
    pub limits: macca_resources::frame::Limits,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            life_delay: Duration::from_secs(5),
            startup_delay: Duration::from_secs(30),
            pulse: Duration::from_millis(100),
            max_files: 1 << 30,
            max_file: 64 << 20,
            messages_queue: 8192,
            bytes_queue: 4 << 20,
            limits: macca_resources::frame::Limits::DEFAULT,
        }
    }
}

#[cfg(windows)]
pub use shared_link::SharedLink;

/// La mémoire partagée de la liaison : son en-tête et ses deux anneaux.
#[cfg(windows)]
mod shared_link {
    use std::sync::atomic::Ordering::{Acquire, Release, SeqCst};
    use std::sync::atomic::{AtomicU32, AtomicU64};

    use crate::ring::Ring;
    use crate::memory::Region;
    use crate::table::{self, PoseTable};
    use crate::{CAPACITY_TO_GAME, CAPACITY_TO_NET, VERSION};

    const MAGIC: [u8; 8] = *b"MACCALIA";
    const HEADER: usize = 4096;
    const VERSION_O: usize = 8;
    const NET_CAPACITY_O: usize = 12;
    const GAME_CAPACITY_O: usize = 16;
    const GAME_PID_O: usize = 20;
    const NET_PID_O: usize = 24;
    const GAME_LIFE_O: usize = 32;
    const NET_LIFE_O: usize = 40;
    const GAME_END_O: usize = 48;
    const NET_END_O: usize = 52;
    // Champ réservé de l'en-tête v3. Zéro si la voie rapide ne le renseigne pas.
    const WORLD_TICK_O: usize = 56;

    pub struct SharedLink {
        region: Region,
        to_net: Ring,
        to_game: Ring,
        table: PoseTable,
    }

    /// Après les deux anneaux, alignée sur 64 comme eux.
    const O_TABLE: usize = HEADER + Ring::size(CAPACITY_TO_NET) + Ring::size(CAPACITY_TO_GAME);

    impl SharedLink {
        pub fn size() -> usize {
            O_TABLE + table::SIZE
        }

        fn rings(region: &Region) -> (Ring, Ring, PoseTable) {
            // SAFETY: la région fait `size()` octets (vérifié par `Region`), alignée sur une page et mise à zéro ; les
            // anneaux puis la table s'y suivent, alignés sur 64 octets (les capacités sont des puissances de deux).
            unsafe {
                let a = Ring::on(region.base().add(HEADER), CAPACITY_TO_NET);
                let b = Ring::on(region.base().add(HEADER + Ring::size(CAPACITY_TO_NET)), CAPACITY_TO_GAME);
                let t = PoseTable::at(region.base().add(O_TABLE));
                (a, b, t)
            }
        }

        /// Crée la mémoire de la liaison `name` (le jeu) : l'en-tête écrit, les anneaux vides, la table à zéro.
        pub fn create(name: &str, game_pid: u32) -> Result<SharedLink, String> {
            let region = Region::create(name, SharedLink::size())?;
            let (to_net, to_game, table) = SharedLink::rings(&region);
            let c = SharedLink { region, to_net, to_game, table };
            // SAFETY: l'en-tête est à nous seuls tant que l'autre côté n'a pas reçu le nom.
            unsafe { std::ptr::copy_nonoverlapping(MAGIC.as_ptr(), c.region.base(), MAGIC.len()) };
            c.word(VERSION_O).store(VERSION, SeqCst);
            c.word(NET_CAPACITY_O).store(CAPACITY_TO_NET as u32, SeqCst);
            c.word(GAME_CAPACITY_O).store(CAPACITY_TO_GAME as u32, SeqCst);
            c.word(GAME_PID_O).store(game_pid, SeqCst);
            c.to_net.clear();
            c.to_game.clear();
            Ok(c)
        }

        /// Ouvre la mémoire de la liaison `name` (`macca-net`), après avoir vérifié son en-tête.
        pub fn open(name: &str) -> Result<SharedLink, String> {
            let region = Region::open(name, SharedLink::size())?;
            let mut magic = [0u8; 8];
            // SAFETY: les 8 premiers octets de la région.
            unsafe { std::ptr::copy_nonoverlapping(region.base(), magic.as_mut_ptr(), 8) };
            let (to_net, to_game, table) = SharedLink::rings(&region);
            let c = SharedLink { region, to_net, to_game, table };
            if magic != MAGIC {
                return Err("the shared memory is not a Macca link".to_owned());
            }
            let version = c.word(VERSION_O).load(SeqCst);
            if version != VERSION {
                return Err(format!("link version {version}, this program reads version {VERSION}"));
            }
            if c.word(NET_CAPACITY_O).load(SeqCst) != CAPACITY_TO_NET as u32
                || c.word(GAME_CAPACITY_O).load(SeqCst) != CAPACITY_TO_GAME as u32
            {
                return Err("the link rings do not have the expected sizes".to_owned());
            }
            Ok(c)
        }

        fn word(&self, offset: usize) -> &AtomicU32 {
            // SAFETY: un mot aligné de l'en-tête, dans la région, qui vit autant que `self`.
            unsafe { AtomicU32::from_ptr(self.region.base().add(offset).cast()) }
        }

        fn counter(&self, offset: usize) -> &AtomicU64 {
            // SAFETY: la même raison, un compteur aligné sur 8.
            unsafe { AtomicU64::from_ptr(self.region.base().add(offset).cast()) }
        }

        pub(crate) fn world_tick(&self) -> Option<u32> {
            let value = self.counter(WORLD_TICK_O).load(Acquire);
            u32::try_from(value.checked_sub(1)?).ok()
        }

        pub(crate) fn confirm_world_tick(&self, tick: u32) {
            // Un seul écrivain. Un lot retardé ne doit pas cacher le plus récent.
            if self.world_tick().is_none_or(|prior| (tick.wrapping_sub(prior) as i32) > 0) {
                self.counter(WORLD_TICK_O).store(u64::from(tick) + 1, Release);
            }
        }

        /// L'anneau du jeu à `macca-net`.
        pub fn to_net(&self) -> Ring {
            self.to_net
        }

        /// L'anneau de `macca-net` au jeu.
        pub fn to_game(&self) -> Ring {
            self.to_game
        }

        pub fn table(&self) -> PoseTable {
            self.table
        }

        pub fn game_pid(&self) -> u32 {
            self.word(GAME_PID_O).load(Acquire)
        }

        pub fn pid_net(&self) -> u32 {
            self.word(NET_PID_O).load(Acquire)
        }

        pub fn place_pid_net(&self, pid: u32) {
            self.word(NET_PID_O).store(pid, Release);
        }

        /// Un battement du signe de vie du jeu.
        pub fn tick_game(&self) {
            self.counter(GAME_LIFE_O).fetch_add(1, Release);
        }

        pub fn tick_net(&self) {
            self.counter(NET_LIFE_O).fetch_add(1, Release);
        }

        pub fn game_life(&self) -> u64 {
            self.counter(GAME_LIFE_O).load(Acquire)
        }

        pub fn net_life(&self) -> u64 {
            self.counter(NET_LIFE_O).load(Acquire)
        }

        /// Le jeu s'en va (dit aussi par une trame `END`, quand elle a la place).
        pub fn finish_game(&self) {
            self.word(GAME_END_O).store(1, SeqCst);
        }

        pub fn finish_net(&self) {
            self.word(NET_END_O).store(1, SeqCst);
        }

        pub fn finished_game(&self) -> bool {
            self.word(GAME_END_O).load(SeqCst) != 0
        }

        pub fn finished_net(&self) -> bool {
            self.word(NET_END_O).load(SeqCst) != 0
        }
    }
}

#[cfg(all(test, windows))]
mod tests;
