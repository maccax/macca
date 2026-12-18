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

/// Les entités de sa population qu'un joueur partage, au plus : 64 passants, 32 véhicules qui roulent et 64 garées. Les
/// cases locales de la liaison (`macca_link::table`) et le plafond du serveur (`macca-world`) en viennent tous deux.
pub const POPULATION_SLOTS: usize = 160;
