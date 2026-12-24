//! Un objet : un fichier du serveur, compressé (zstd) puis chiffré (XChaCha20-Poly1305), tel qu'il voyage et se garde ; son empreinte BLAKE3 est celle du manifeste
//! signé. L'en-tête est authentifié avec le contenu, et le nonce se dérive des deux : même contenu sous la même clé, même objet ; deux contenus n'ont jamais le même
//! nonce. Le serveur scelle ; chez le joueur, macca-net ouvre ce que lisent les scripts, et le pont ce que lit le jeu (`stream/`).

use chacha20poly1305::aead::{AeadInPlace, KeyInit};
use chacha20poly1305::{Tag, XChaCha20Poly1305, XNonce};
use zeroize::Zeroizing;

pub type Key = [u8; 32];
/// L'identifiant public d'une clé.
pub type KeyId = [u8; 16];

const MAGIC: [u8; 4] = *b"MCOB";
const FORMAT: u8 = 1;
/// Le genre d'un objet préparé par le serveur.
const KIND_SERVER: u8 = 0;
const NO_COMPRESSION: u8 = 0;
const ZSTD: u8 = 1;
/// La taille de l'en-tête, et celle de l'étiquette à la fin.
pub const HEADER: usize = 56;
const LABEL: usize = 16;
/// Ce qu'un objet pèse en plus de son contenu.
pub const OVERHEAD: u64 = (HEADER + LABEL) as u64;
const NONCE_CONTEXT: &str = "Macca envoi 2026-12-09 nonce d'un objet";

/// Pourquoi un objet ne s'ouvre pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Broken {
    /// Plus court que son en-tête : ce qu'il pèse.
    Short(usize),
    /// Pas un objet.
    Foreign,
    /// Fait par un Macca plus récent : le format, le genre ou la compression.
    Newer(Newer),
    /// Plus grand que permis : sa taille, la limite.
    Large(u64, u64),
    /// Altéré, ou la mauvaise clé.
    Decryption,
    Decompression,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Newer {
    Format,
    Kind,
    Compression,
}

impl std::fmt::Display for Broken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Broken::Short(n) => write!(f, "only {n} bytes"),
            Broken::Foreign => f.write_str("not a Macca file"),
            Broken::Newer(_) => f.write_str("made by a newer Macca"),
            Broken::Large(size, max) => write!(f, "{size} bytes, maximum {max}"),
            Broken::Decryption => f.write_str("damaged, or the wrong key"),
            Broken::Decompression => f.write_str("damaged"),
        }
    }
}

/// L'en-tête d'un objet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub key: KeyId,
    pub compression: u8,
    /// La taille en clair.
    pub size: u64,
}

/// Le nonce d'un objet : par une sous-clé de sa clé, de son en-tête (hors nonce) et de son contenu à chiffrer.
fn nonce(key: &Key, start: &[u8], size: u64, body: &[u8]) -> [u8; 24] {
    let under_key = Zeroizing::new(blake3::derive_key(NONCE_CONTEXT, key));
    let mut h = blake3::Hasher::new_keyed(&under_key);
    h.update(start);
    h.update(&size.to_le_bytes());
    h.update(body);
    let mut n = [0u8; 24];
    n.copy_from_slice(&h.finalize().as_bytes()[..24]);
    n
}

/// Scelle ce contenu : compressé s'il y gagne, chiffré par `key`, qu'on retrouvera par `id`.
pub fn seal(plain: &[u8], key: &Key, id: &KeyId, level: i32) -> Result<Vec<u8>, String> {
    let compressed = Zeroizing::new(zstd::bulk::compress(plain, level).map_err(|e| format!("zstd : {e}"))?);
    // La compression n'est gardée que si elle fait gagner au moins un trente-deuxième (les images, les polices et les
    // sons déjà compressés passent tels quels).
    let (compression, body): (u8, &[u8]) = if compressed.len() + plain.len() / 32 < plain.len() { (ZSTD, &compressed) } else { (NO_COMPRESSION, plain) };
    seal_as(compression, plain.len() as u64, body, key, id)
}

fn seal_as(compression: u8, size: u64, body: &[u8], key: &Key, id: &KeyId) -> Result<Vec<u8>, String> {
    let mut object = Vec::with_capacity(HEADER + body.len() + LABEL);
    object.extend_from_slice(&MAGIC);
    object.extend_from_slice(&[FORMAT, KIND_SERVER, compression, 0]);
    object.extend_from_slice(id);
    let n = nonce(key, &object, size, body);
    object.extend_from_slice(&n);
    object.extend_from_slice(&size.to_le_bytes());
    // (La place est réservée d'avance : le contenu en clair n'est jamais recopié ailleurs avant d'être chiffré ici.)
    object.extend_from_slice(body);
    let (header, content) = object.split_at_mut(HEADER);
    let label = XChaCha20Poly1305::new(key.into()).encrypt_in_place_detached(XNonce::from_slice(&n), header, content).map_err(|_| "chiffrement impossible".to_owned())?;
    object.extend_from_slice(&label);
    Ok(object)
}

/// Lit et vérifie l'en-tête d'un objet, ou de son début : son format, son genre, sa compression, sa longueur.
pub fn header(start: &[u8]) -> Result<Header, Broken> {
    let head: &[u8; HEADER] = start.first_chunk().ok_or(Broken::Short(start.len()))?;
    if head[..4] != MAGIC {
        return Err(Broken::Foreign);
    }
    if head[4] != FORMAT {
        return Err(Broken::Newer(Newer::Format));
    }
    if head[5] != KIND_SERVER {
        return Err(Broken::Newer(Newer::Kind));
    }
    if !matches!(head[6], NO_COMPRESSION | ZSTD) || head[7] != 0 {
        return Err(Broken::Newer(Newer::Compression));
    }
    let mut key = [0; 16];
    key.copy_from_slice(&head[8..24]);
    let mut size = [0; 8];
    size.copy_from_slice(&head[48..]);
    Ok(Header { key, compression: head[6], size: u64::from_le_bytes(size) })
}

/// Ouvre un objet, au plus `max` octets en clair. Rien ne passe par le disque ; à l'appelant d'effacer ce qu'il reçoit.
pub fn open(object: &[u8], key: &Key, max: u64) -> Result<Vec<u8>, Broken> {
    if (object.len() as u64) < OVERHEAD {
        return Err(Broken::Short(object.len()));
    }
    let head = header(object)?;
    if head.size > max {
        return Err(Broken::Large(head.size, max));
    }
    let size = usize::try_from(head.size).map_err(|_| Broken::Decompression)?;
    let (start, rest) = object.split_at(HEADER);
    let (sealed, label) = rest.split_at(rest.len() - LABEL);
    let mut buffer = Zeroizing::new(sealed.to_vec());
    XChaCha20Poly1305::new(key.into())
        .decrypt_in_place_detached(XNonce::from_slice(&start[24..48]), start, &mut buffer, Tag::from_slice(label))
        .map_err(|_| Broken::Decryption)?;
    if head.compression == NO_COMPRESSION {
        return if buffer.len() == size { Ok(std::mem::take(&mut *buffer)) } else { Err(Broken::Decompression) };
    }
    // Dans un tampon de la taille annoncée, jamais agrandi : une bombe de compression s'arrête à la taille signée.
    let mut plain = Vec::with_capacity(size);
    let done = zstd::bulk::Decompressor::new().and_then(|mut d| d.decompress_to_buffer(&buffer[..], &mut plain));
    if matches!(done, Ok(n) if n == size) && plain.len() == size {
        return Ok(plain);
    }
    drop(Zeroizing::new(plain));
    Err(Broken::Decompression)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: Key = [5; 32];
    const ID: KeyId = [9; 16];

    #[test]
    fn what_is_sealed_opens_again() {
        let text = "print('bonjour')\n".repeat(200);
        let object = seal(text.as_bytes(), &KEY, &ID, 9).unwrap();
        assert!(object.len() < text.len() / 4, "le texte se compresse : {} octets", object.len());
        assert_eq!(open(&object, &KEY, 1 << 20).unwrap(), text.as_bytes());
        // Le même contenu sous la même clé : le même objet. Rien du texte n'y paraît.
        assert_eq!(seal(text.as_bytes(), &KEY, &ID, 9).unwrap(), object);
        assert!(!object.windows(7).any(|w| w == b"bonjour"));
        assert_eq!(header(&object[..HEADER]).unwrap(), Header { key: ID, compression: ZSTD, size: text.len() as u64 });
        // Un contenu qui ne se compresse pas passe tel quel, chiffré ; un fichier vide aussi.
        let mut noise = vec![0u8; 4096];
        blake3::Hasher::new().update(b"du bruit").finalize_xof().fill(&mut noise);
        let sealed = seal(&noise, &KEY, &ID, 9).unwrap();
        assert_eq!((sealed[6], sealed.len() as u64), (NO_COMPRESSION, noise.len() as u64 + OVERHEAD));
        assert_eq!(open(&sealed, &KEY, 1 << 20).unwrap(), noise);
        assert_eq!(open(&seal(b"", &KEY, &ID, 9).unwrap(), &KEY, 0).unwrap(), b"");
    }

    #[test]
    fn a_changed_object_or_another_key_is_refused() {
        let object = seal(b"Config = { prix = 1000 }", &KEY, &ID, 9).unwrap();
        for i in 0..object.len() {
            let mut wrong = object.clone();
            wrong[i] ^= 0x40;
            assert!(open(&wrong, &KEY, 1 << 20).is_err(), "octet {i} changé, accepté");
        }
        assert_eq!(open(&object, &[6; 32], 1 << 20), Err(Broken::Decryption));
        assert_eq!(open(&object, &KEY, 4), Err(Broken::Large(24, 4)));
        assert_eq!((open(&object[..60], &KEY, 1 << 20), header(b"MCOB")), (Err(Broken::Short(60)), Err(Broken::Short(4))));
        assert_eq!(header(&[0; HEADER]), Err(Broken::Foreign));
        let mut newer = object;
        newer[5] = 1;
        assert_eq!(header(&newer), Err(Broken::Newer(Newer::Kind)));
    }

    /// La taille annoncée ment (scellé avec la bonne clé, comme le ferait un serveur malveillant) : la décompression s'arrête à cette taille.
    #[test]
    fn a_lying_size_stops_there() {
        let big = zstd::bulk::compress(&vec![b'a'; 1 << 20], 3).unwrap();
        let liar = seal_as(ZSTD, 1000, &big, &KEY, &ID).unwrap();
        assert_eq!(open(&liar, &KEY, 1 << 30), Err(Broken::Decompression));
    }
}
