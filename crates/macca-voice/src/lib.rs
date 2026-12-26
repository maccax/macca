//! Le vocal de proximité, la part qui se calcule : `packet` (ce qui voyage), `jitter` (remettre en ordre ce qui arrive), `choose` et `relay` (qui entend qui, décidé par le serveur) et `mix` (placer les voix
//! autour du joueur et les mélanger). Avec « sound » : `speak` (du micro au paquet) et `listen` (du paquet au casque). Une voix part en trames de vingt millisecondes, à 48 000 échantillons par
//! seconde.

pub mod choose;
pub mod jitter;
#[cfg(feature = "sound")]
pub mod listen;
pub mod mix;
pub mod packet;
pub mod relay;
#[cfg(feature = "sound")]
pub mod speak;
pub mod wire;

pub const RATE: u32 = 48_000;
pub const FRAME_MS: u64 = 20;
/// Les échantillons d'une trame.
pub const FRAME: usize = 960;
/// Les voix qu'un joueur entend en même temps, au plus.
pub const VOICES: usize = 6;
