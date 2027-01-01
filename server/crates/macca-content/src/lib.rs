//! L'envoi du code des ressources aux joueurs, signé et chiffré. Le serveur ([`Shipping`]) prépare les seuls fichiers
//! du joueur, chiffrés par ressource et par version, et un manifeste signé ; le joueur ([`Reserve`]) vérifie, ne
//! demande que ce qui lui manque et le garde chiffré, lu en mémoire ([`SourceMemory`]). Pas de transport ici.

pub mod lightening;
pub mod keys;
pub mod content;
pub mod creation;
#[cfg(windows)]
mod private_file;
pub mod identity;
pub mod object;
pub mod preparation;
pub mod recovery;
mod refusal;
pub mod reserve;

pub use keys::{KeyId, Keyring};
pub use content::{MAX_MIRRORS, valid_mirror, Hash, Input, Kind, Limits, ContentManifest, CheckedManifest, SentResource};
pub use creation::Creations;
pub use identity::{ServerKey, server_key, public_hash};
pub use recovery::{NotAKey, RecoveryKey};
pub use preparation::{CONVAR_LIGHTEN, Shipping, Preparation, Report, SendSettings};
pub use refusal::Refusal;
pub use reserve::{Missing, Reserve, SourceMemory};

/// Renomme une fois un dossier rangé sous son ancien nom (français, jusqu'au 10/12/2026) ; jamais par-dessus un dossier
/// qui existe déjà.
pub fn rename_old_folder(old: &std::path::Path, new: &std::path::Path) {
    if !new.exists()
        && old.is_dir()
        && let Err(e) = std::fs::rename(old, new)
    {
        eprintln!("{}", macca_locales::say("content_not_renamed", &[&old.display(), &new.display(), &e]));
    }
}

#[cfg(test)]
mod tests;
