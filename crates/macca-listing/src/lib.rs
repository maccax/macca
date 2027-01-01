//! Ce que partagent le serveur, l'annuaire et le lanceur : l'adresse d'un serveur, son code court, son annonce
//! signée, la liste signée. Des formats, leurs limites et leurs signatures : ni réseau, ni décision.
mod address;
mod announcement;
mod code;
mod creation;
mod envelope;
mod list;
mod succession;

pub use address::{Address, DEFAULT_PORT, Host, ParseError, best_service, is_public, parse_name, service_name};
pub use announcement::{Announcement, GAME_TYPES, Refusal, Reply, State, line};
pub use code::Code;
pub use creation::{SHEET_FILE, SHEET_FILES, SHEET_MAX, Sheet, SheetFile};
pub use envelope::{Broken, Purpose, key_bytes, key_text, open, open_any, seal};
pub use list::{Found, List, Listed};
pub use succession::{DEED_MAX, SUCCESSION_MAX, Signer, Trust, name_key, signers};

/// La version de tous ces formats. Un champ inconnu est ignoré : elle ne monte que si un ancien lecteur se tromperait.
pub const FORMAT: u32 = 1;
