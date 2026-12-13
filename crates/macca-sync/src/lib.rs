//! La synchronisation native : le format figé des poses (voie rapide, seule la dernière compte) et des messages
//! d'entité (voie fiable, dans l'ordre des scripts), commun au serveur, à `macca-net` et au jeu. Aucune pose ne crée
//! d'entité.

mod body;
mod compact;
mod format;
mod lane;

pub use body::*;
pub use compact::*;
pub use format::*;
pub use lane::{SendError, MemoryLane, FastLane};
