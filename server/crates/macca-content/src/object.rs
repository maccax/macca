//! Un objet (`macca-sealed`), avec les clés d'un serveur : scellé par une clé de contenu, ouvert par celle du trousseau qu'il désigne.

use macca_resources::source::Plain;
use macca_sealed::{Broken, Header, Newer};
use zeroize::Zeroizing;

use crate::keys::{ContentKey, KeyId, Keyring};
use crate::refusal::Refusal;

pub use macca_sealed::OVERHEAD;

impl From<Broken> for Refusal {
    fn from(broken: Broken) -> Refusal {
        match broken {
            Broken::Short(n) => Refusal::Malformed(macca_locales::say("content_object_size", &[&n])),
            Broken::Foreign => Refusal::Malformed(macca_locales::say("content_not_object", &[])),
            Broken::Newer(what) => Refusal::UnknownFormat(macca_locales::text(match what {
                Newer::Format => "macca.server.content_kind_object",
                Newer::Kind => "macca.server.content_kind_protected",
                Newer::Compression => "macca.server.content_kind_compression",
            })),
            Broken::Large(size, max) => Refusal::BigTooMany(macca_locales::say("content_object_over", &[&size, &max])),
            Broken::Decryption => Refusal::Decryption,
            Broken::Decompression => Refusal::Decompression,
        }
    }
}

/// Fait l'objet d'un contenu en clair : compressé s'il y gagne, chiffré par `key`.
pub(crate) fn seal(plain: &[u8], key: &ContentKey, level: i32) -> Result<Vec<u8>, String> {
    macca_sealed::seal(plain, key.bytes(), &key.identifier().0, level)
}

/// Lit et vérifie l'en-tête d'un objet (sans clé).
pub(crate) fn header(object: &[u8]) -> Result<Header, Refusal> {
    Ok(macca_sealed::header(object)?)
}

/// La clé que désigne un objet rangé dans le cache, lue dans son en-tête ; `None` : absent, ou illisible.
pub(crate) fn key_of(path: &std::path::Path) -> Option<KeyId> {
    use std::io::Read;
    let mut start = [0u8; macca_sealed::HEADER];
    std::fs::File::open(path).ok()?.read_exact(&mut start).ok()?;
    macca_sealed::header(&start).ok().map(|h| KeyId(h.key))
}

/// Ouvre un objet en mémoire, avec la clé qu'il désigne ; ce qui est rendu s'efface quand on le lâche.
pub(crate) fn open(object: &[u8], keyring: &Keyring, max_size: u64) -> Result<Plain, Refusal> {
    let head = macca_sealed::header(object)?;
    if head.size > max_size {
        return Err(Broken::Large(head.size, max_size).into());
    }
    let key = keyring.key(&KeyId(head.key)).ok_or(Refusal::MissingKey)?;
    let mut plain = Zeroizing::new(macca_sealed::open(object, key.bytes(), max_size)?);
    Ok(Plain::new(std::mem::take(&mut *plain)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_comes_from_the_keyring() {
        let key = ContentKey::from_bytes([5; 32]);
        let mut keyring = Keyring::default();
        keyring.add(key.clone());
        let object = seal(b"Config = { prix = 1000 }", &key, 9).unwrap();
        assert_eq!(&*open(&object, &keyring, 1 << 20).unwrap(), b"Config = { prix = 1000 }");
        let mut other = Keyring::default();
        other.add(ContentKey::from_bytes([6; 32]));
        for without in [Keyring::default(), other] {
            assert_eq!(open(&object, &without, 1 << 20).unwrap_err(), Refusal::MissingKey);
        }
        assert!(matches!(open(&object, &keyring, 4), Err(Refusal::BigTooMany(_))));
        assert!(matches!(open(&object[..60], &keyring, 1 << 20), Err(Refusal::Malformed(_))));
        let mut protected = object.clone();
        protected[5] = 1;
        assert_eq!(header(&protected).unwrap_err(), Refusal::UnknownFormat("object of a protected package"));
    }
}
