//! Un objet : un fichier envoyé au joueur, compressé (zstd) puis chiffré (XChaCha20-Poly1305), tel qu'il voyage et se
//! garde ; son empreinte BLAKE3 est celle du manifeste signé. L'en-tête est authentifié avec le contenu, et le nonce
//! se dérive des deux : même contenu sous la même clé, même objet ; deux contenus n'ont jamais le même nonce.

use chacha20poly1305::aead::{AeadInPlace, KeyInit};
use chacha20poly1305::{Key, Tag, XChaCha20Poly1305, XNonce};
use macca_resources::source::Plain;
use zeroize::Zeroizing;

use crate::keys::{ContentKey, KeyId, Keyring};
use crate::refusal::Refusal;

const MAGIC: [u8; 4] = *b"MCOB";
const FORMAT: u8 = 1;
/// Le genre d'un objet préparé par le serveur.
const KIND_SERVER: u8 = 0;
const NO_COMPRESSION: u8 = 0;
const ZSTD: u8 = 1;
/// La taille de l'en-tête.
pub const HEADER: usize = 56;
/// Ce qu'un objet pèse en plus de son contenu : l'en-tête et l'étiquette.
pub const OVERHEAD: u64 = HEADER as u64 + 16;
const NONCE_CONTEXT: &str = "Macca envoi 2026-12-09 nonce d'un objet";

/// L'en-tête d'un objet, lu et vérifié.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Header {
    pub key: KeyId,
    pub compression: u8,
    pub size: u64,
}

/// Le nonce d'un objet : par une sous-clé de sa clé, de son en-tête (hors nonce) et de son contenu à chiffrer.
fn nonce(key: &ContentKey, start: &[u8], size: u64, body: &[u8]) -> [u8; 24] {
    let under_key = Zeroizing::new(blake3::derive_key(NONCE_CONTEXT, key.bytes()));
    let mut h = blake3::Hasher::new_keyed(&under_key);
    h.update(start);
    h.update(&size.to_le_bytes());
    h.update(body);
    let mut n = [0u8; 24];
    n.copy_from_slice(&h.finalize().as_bytes()[..24]);
    n
}

/// Fait l'objet d'un contenu en clair : compressé s'il y gagne, chiffré par `key`.
pub(crate) fn seal(plain: &[u8], key: &ContentKey, level: i32) -> Result<Vec<u8>, String> {
    let compressed = Zeroizing::new(zstd::bulk::compress(plain, level).map_err(|e| format!("zstd : {e}"))?);
    // La compression n'est gardée que si elle fait gagner au moins un trente-deuxième (les images, les polices et les
    // sons déjà compressés passent tels quels).
    let (compression, body): (u8, &[u8]) =
        if compressed.len() + plain.len() / 32 < plain.len() { (ZSTD, &compressed) } else { (NO_COMPRESSION, plain) };
    let size = plain.len() as u64;
    let mut object = Vec::with_capacity(HEADER + body.len() + 16);
    object.extend_from_slice(&MAGIC);
    object.extend_from_slice(&[FORMAT, KIND_SERVER, compression, 0]);
    object.extend_from_slice(&key.identifier().0);
    let n = nonce(key, &object, size, body);
    object.extend_from_slice(&n);
    object.extend_from_slice(&size.to_le_bytes());
    // (La place est réservée d'avance : le contenu en clair n'est jamais recopié ailleurs avant d'être chiffré ici.)
    object.extend_from_slice(body);
    let (header, content) = object.split_at_mut(HEADER);
    let cipher = XChaCha20Poly1305::new(Key::from_slice(key.bytes()));
    let label = cipher
        .encrypt_in_place_detached(XNonce::from_slice(&n), header, content)
        .map_err(|_| "chiffrement impossible".to_owned())?;
    object.extend_from_slice(&label);
    Ok(object)
}

/// Lit et vérifie l'en-tête d'un objet (sans clé) : son format, son genre, sa compression, sa longueur.
pub(crate) fn header(object: &[u8]) -> Result<Header, Refusal> {
    if (object.len() as u64) < OVERHEAD {
        return Err(Refusal::Malformed(macca_locales::say("content_object_size", &[&object.len()])));
    }
    if object[..4] != MAGIC {
        return Err(Refusal::Malformed(macca_locales::say("content_not_object", &[])));
    }
    if object[4] != FORMAT {
        return Err(Refusal::UnknownFormat(macca_locales::text("macca.server.content_kind_object")));
    }
    if object[5] != KIND_SERVER {
        return Err(Refusal::UnknownFormat(macca_locales::text("macca.server.content_kind_protected")));
    }
    if !matches!(object[6], NO_COMPRESSION | ZSTD) || object[7] != 0 {
        return Err(Refusal::UnknownFormat(macca_locales::text("macca.server.content_kind_compression")));
    }
    let mut key = [0u8; 16];
    key.copy_from_slice(&object[8..24]);
    let mut size = [0u8; 8];
    size.copy_from_slice(&object[48..56]);
    Ok(Header { key: KeyId(key), compression: object[6], size: u64::from_le_bytes(size) })
}

/// La clé que désigne un objet rangé dans le cache, lue dans son en-tête ; `None` : absent, ou illisible.
pub(crate) fn key_of(path: &std::path::Path) -> Option<KeyId> {
    use std::io::Read;
    let mut start = [0u8; HEADER];
    std::fs::File::open(path).ok()?.read_exact(&mut start).ok()?;
    if start[..4] != MAGIC || start[4] != FORMAT {
        return None;
    }
    let mut key = [0u8; 16];
    key.copy_from_slice(&start[8..24]);
    Some(KeyId(key))
}

/// Ouvre un objet en mémoire : déchiffré par la clé qu'il désigne (au trousseau), décompressé, au plus `max_size`
/// octets. Rien ne passe par le disque ; ce qui est rendu s'efface quand on le lâche.
pub(crate) fn open(object: &[u8], keyring: &Keyring, max_size: u64) -> Result<Plain, Refusal> {
    let e = header(object)?;
    if e.size > max_size {
        return Err(Refusal::BigTooMany(macca_locales::say("content_object_over", &[&e.size, &max_size])));
    }
    let key = keyring.key(&e.key).ok_or(Refusal::MissingKey)?;
    let (header_bytes, rest) = object.split_at(HEADER);
    let (digit, label) = rest.split_at(rest.len() - 16);
    let mut n = [0u8; 24];
    n.copy_from_slice(&header_bytes[24..48]);
    let mut buffer = Zeroizing::new(digit.to_vec());
    XChaCha20Poly1305::new(Key::from_slice(key.bytes()))
        .decrypt_in_place_detached(XNonce::from_slice(&n), header_bytes, &mut buffer, Tag::from_slice(label))
        .map_err(|_| Refusal::Decryption)?;
    let size = usize::try_from(e.size).map_err(|_| Refusal::Decompression)?;
    if e.compression == NO_COMPRESSION {
        if buffer.len() != size {
            return Err(Refusal::Decompression);
        }
        return Ok(Plain::new(std::mem::take(&mut *buffer)));
    }
    // Dans un tampon de la taille annoncée, jamais agrandi : une bombe de compression s'arrête à la taille signée.
    let mut decompressor = zstd::bulk::Decompressor::new().map_err(|_| Refusal::Decompression)?;
    let mut vector = Vec::with_capacity(size);
    let done = decompressor.decompress_to_buffer(&buffer[..], &mut vector);
    // (Effacé quand on le lâche, même à moitié écrit : la réserve du vecteur aussi.)
    let output = Plain::new(vector);
    match done {
        Ok(n) if n == size && output.len() == size => Ok(output),
        _ => Err(Refusal::Decompression),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keyring_of(key: &ContentKey) -> Keyring {
        let mut t = Keyring::default();
        t.add(key.clone());
        t
    }

    #[test]
    fn open_then_sealed() {
        let key = ContentKey::from_bytes([5; 32]);
        let t = keyring_of(&key);
        let text = "print('bonjour')\n".repeat(200);
        let object = seal(text.as_bytes(), &key, 9).unwrap();
        assert!(object.len() < text.len() / 4, "le texte se compresse : {} octets", object.len());
        assert_eq!(&*open(&object, &t, 1 << 20).unwrap(), text.as_bytes());
        // Le même contenu sous la même clé : le même objet. Rien du texte n'y paraît.
        assert_eq!(seal(text.as_bytes(), &key, 9).unwrap(), object);
        assert!(!object.windows(7).any(|w| w == b"bonjour"));
        // Un contenu qui ne se compresse pas passe tel quel (chiffré).
        let mut noise = vec![0u8; 4096];
        blake3::Hasher::new().update(b"du bruit").finalize_xof().fill(&mut noise);
        let noise_object = seal(&noise, &key, 9).unwrap();
        assert_eq!(noise_object[6], NO_COMPRESSION);
        assert_eq!(noise_object.len() as u64, noise.len() as u64 + OVERHEAD);
        assert_eq!(&*open(&noise_object, &t, 1 << 20).unwrap(), &noise[..]);
        // Un fichier vide aussi.
        assert_eq!(open(&seal(b"", &key, 9).unwrap(), &t, 0).unwrap().len(), 0);
    }

    #[test]
    fn altered_object_or_without_its_key_is_refuse() {
        let key = ContentKey::from_bytes([5; 32]);
        let t = keyring_of(&key);
        let object = seal(b"Config = { prix = 1000 }", &key, 9).unwrap();
        // Chaque octet changé, en-tête comme contenu : refusé.
        for i in 0..object.len() {
            let mut wrong = object.clone();
            wrong[i] ^= 0x40;
            assert!(open(&wrong, &t, 1 << 20).is_err(), "octet {i} changé, accepté");
        }
        assert_eq!(open(&object, &Keyring::default(), 1 << 20).unwrap_err(), Refusal::MissingKey);
        let mut other = Keyring::default();
        other.add(ContentKey::from_bytes([6; 32]));
        assert_eq!(open(&object, &other, 1 << 20).unwrap_err(), Refusal::MissingKey);
        assert!(matches!(open(&object, &t, 4), Err(Refusal::BigTooMany(_))));
        assert!(matches!(open(&object[..60], &t, 1 << 20), Err(Refusal::Malformed(_))));
        let mut packet = object.clone();
        packet[5] = 1;
        assert_eq!(header(&packet).unwrap_err(), Refusal::UnknownFormat("object of a protected package"));
    }

    #[test]
    fn size_announced_bounded_decompression() {
        // Un objet dont la taille en clair annoncée ment (fabriqué avec la bonne clé, comme le ferait un serveur
        // malveillant) : la décompression s'arrête à la taille annoncée, et l'objet est refusé.
        let key = ContentKey::from_bytes([5; 32]);
        let t = keyring_of(&key);
        let big = vec![b'a'; 1 << 20];
        let object = seal(&big, &key, 3).unwrap();
        let mut liar = object[..48].to_vec();
        liar.extend_from_slice(&1000u64.to_le_bytes());
        let compressed = zstd::bulk::compress(&big, 3).unwrap();
        let n = nonce(&key, &liar[..24], 1000, &compressed);
        liar[24..48].copy_from_slice(&n);
        liar.extend_from_slice(&compressed);
        let (header, content) = liar.split_at_mut(HEADER);
        let label =
            XChaCha20Poly1305::new(Key::from_slice(key.bytes())).encrypt_in_place_detached(XNonce::from_slice(&n), header, content).unwrap();
        liar.extend_from_slice(&label);
        assert_eq!(open(&liar, &t, 1 << 30).unwrap_err(), Refusal::Decompression);
    }
}
