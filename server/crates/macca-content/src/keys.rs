//! Les clés de contenu, une par ressource et par version, dérivées de la graine du serveur par BLAKE3 : un fichier
//! garde la clé de la version où son contenu est apparu, et un joueur ne lit rien de ce qui a changé après. Le
//! trousseau d'une session voyage sur la connexion chiffrée et ne s'écrit jamais sur le disque du joueur.

use std::collections::BTreeMap;
use std::fmt;

use zeroize::Zeroizing;

use crate::refusal::{Writer, Reader, Refusal, hex};

const ROOT_CONTEXT: &str = "Macca envoi 2026-12-09 racine des cles de contenu";
const IDENTIFIER_CONTEXT: &str = "Macca envoi 2026-12-09 identifiant d'une cle";
const KEYRING_MAGIC: [u8; 4] = *b"MCTR";
const KEYRING_FORMAT: u8 = 1;
/// Les clés d'un trousseau, au plus.
pub const MAX_KEYRING: usize = 1 << 16;

/// L'identifiant d'une clé : public, il ne dit rien d'elle.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeyId(pub [u8; 16]);

impl fmt::Debug for KeyId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "IdCle({})", hex(&self.0))
    }
}

/// Une clé de contenu (XChaCha20-Poly1305, 32 octets) : effacée quand on la lâche, jamais montrée.
#[derive(Clone)]
pub struct ContentKey(Zeroizing<[u8; 32]>);

impl fmt::Debug for ContentKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Cle({:?})", self.identifier())
    }
}

impl ContentKey {
    pub fn identifier(&self) -> KeyId {
        let d = blake3::derive_key(IDENTIFIER_CONTEXT, &self.0[..]);
        let mut id = [0u8; 16];
        id.copy_from_slice(&d[..16]);
        KeyId(id)
    }

    pub(crate) fn bytes(&self) -> &[u8; 32] {
        &self.0
    }

    #[cfg(test)]
    pub(crate) fn from_bytes(bytes: [u8; 32]) -> ContentKey {
        ContentKey(Zeroizing::new(bytes))
    }
}

/// La racine des clés de contenu d'un serveur, tirée de la graine de sa clé.
pub(crate) struct Root(Zeroizing<[u8; 32]>);

impl Root {
    pub(crate) fn from_seed(seed: &[u8; 32]) -> Root {
        Root(Zeroizing::new(blake3::derive_key(ROOT_CONTEXT, seed)))
    }

    /// La clé de la ressource `resource` à sa version `version`.
    pub(crate) fn key(&self, resource: &str, version: u32) -> ContentKey {
        let mut input = Zeroizing::new(Vec::with_capacity(8 + resource.len()));
        input.extend_from_slice(&version.to_le_bytes());
        input.extend_from_slice(&(resource.len() as u32).to_le_bytes());
        input.extend_from_slice(resource.as_bytes());
        ContentKey(Zeroizing::new(*blake3::keyed_hash(&self.0, &input).as_bytes()))
    }

    /// Celle de son dossier `stream/`, à part : elle ne part qu'avec l'accueil d'un joueur accepté (aucun nom de ressource n'a de barre).
    pub(crate) fn stream_key(&self, resource: &str, version: u32) -> ContentKey {
        self.key(&format!("{resource}/stream"), version)
    }
}

/// Les clés d'une session, par identifiant.
#[derive(Clone, Default)]
pub struct Keyring {
    keys: BTreeMap<KeyId, ContentKey>,
}

impl fmt::Debug for Keyring {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Keyring({} keys)", self.keys.len())
    }
}

impl Keyring {
    pub fn add(&mut self, key: ContentKey) {
        self.keys.insert(key.identifier(), key);
    }

    pub fn key(&self, id: &KeyId) -> Option<&ContentKey> {
        self.keys.get(id)
    }

    pub fn count(&self) -> usize {
        self.keys.len()
    }

    pub fn join(&mut self, other: &Keyring) {
        self.keys.extend(other.keys.iter().map(|(id, key)| (*id, key.clone())));
    }

    /// Prend celles que cite un manifeste ; les autres n'ouvriraient rien, et un serveur pourrait en envoyer sans fin.
    pub(crate) fn join_cited(&mut self, other: &Keyring, cited: &std::collections::HashSet<KeyId>) {
        self.keys.extend(other.keys.iter().filter(|(id, _)| cited.contains(*id)).map(|(id, key)| (*id, key.clone())));
    }

    /// Encodé en morceaux de `most` clés, précédés d'un octet : 1 pour le dernier, 0 pour les autres.
    pub(crate) fn pieces(&self, most: usize) -> Vec<Zeroizing<Vec<u8>>> {
        let keys: Vec<&ContentKey> = self.keys.values().collect();
        let count = keys.len().div_ceil(most).max(1);
        let piece = |i: usize| {
            let part = Keyring { keys: keys.iter().skip(i * most).take(most).map(|k| (k.identifier(), (*k).clone())).collect() };
            let mut bytes = Zeroizing::new(vec![u8::from(i + 1 == count)]);
            bytes.extend_from_slice(&part.encode());
            bytes
        };
        (0..count).map(piece).collect()
    }

    /// Les octets du trousseau, à envoyer à un joueur admis **sur la connexion chiffrée seulement** ; effacés quand on
    /// les lâche. Ils ne s'écrivent jamais sur un disque.
    pub fn encode(&self) -> Zeroizing<Vec<u8>> {
        let mut e = Writer::default();
        e.all(&KEYRING_MAGIC);
        e.u8(KEYRING_FORMAT);
        e.u32(self.keys.len() as u32);
        for key in self.keys.values() {
            e.all(key.bytes());
        }
        Zeroizing::new(e.bytes)
    }

    /// Le trousseau reçu du serveur. Les identifiants se recalculent : ils ne voyagent pas.
    pub fn decode(bytes: &[u8]) -> Result<Keyring, Refusal> {
        let mut l = Reader::new(bytes);
        if l.array::<4>()? != KEYRING_MAGIC {
            return Err(Refusal::Malformed(macca_locales::say("content_not_keys", &[])));
        }
        if l.u8()? != KEYRING_FORMAT {
            return Err(Refusal::UnknownFormat(macca_locales::text("macca.server.content_kind_keyring")));
        }
        let n = l.u32()? as usize;
        if n > MAX_KEYRING || n.saturating_mul(32) != l.remaining() {
            return Err(Refusal::Malformed(macca_locales::say("content_keys_size", &[&n, &l.remaining()])));
        }
        let mut t = Keyring::default();
        for _ in 0..n {
            t.add(ContentKey(Zeroizing::new(l.array::<32>()?)));
        }
        l.finished()?;
        Ok(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_per_resource_and_per_version() {
        let root = Root::from_seed(&[3; 32]);
        let a1 = root.key("sp-a", 1);
        assert_eq!(a1.bytes(), root.key("sp-a", 1).bytes(), "la même ressource à la même version : la même clé");
        assert_ne!(a1.bytes(), root.key("sp-a", 2).bytes());
        assert_ne!(a1.bytes(), root.key("sp-b", 1).bytes());
        assert_ne!(a1.bytes(), Root::from_seed(&[4; 32]).key("sp-a", 1).bytes(), "un autre serveur");
        // (Le nom et la version ne se confondent pas : « a » version 0x62 n'est pas « ab ».)
        assert_ne!(root.key("a", 0x62).bytes(), root.key("ab", 0).bytes());
        assert!(!format!("{a1:?}").contains(&hex(a1.bytes())));
    }

    #[test]
    fn trip_keyring() {
        let root = Root::from_seed(&[3; 32]);
        let mut t = Keyring::default();
        t.add(root.key("sp-a", 1));
        t.add(root.key("sp-a", 2));
        t.add(root.key("sp-a", 1));
        assert_eq!(t.count(), 2);
        let bytes = t.encode();
        let read = Keyring::decode(&bytes).unwrap();
        let id = root.key("sp-a", 2).identifier();
        assert_eq!(read.key(&id).map(|c| *c.bytes()), Some(*root.key("sp-a", 2).bytes()));
        assert!(Keyring::decode(&bytes[..bytes.len() - 1]).is_err());
        let mut other = bytes.to_vec();
        other[4] = 9;
        assert_eq!(Keyring::decode(&other).unwrap_err(), Refusal::UnknownFormat("keyring"));
        assert_eq!(format!("{read:?}"), "Keyring(2 keys)");
    }

    /// Beaucoup de clés voyagent en morceaux ; le dernier se dit. Sans clé, un morceau quand même.
    #[test]
    fn keys_in_pieces() {
        let root = Root::from_seed(&[3; 32]);
        let mut all = Keyring::default();
        (0..10).for_each(|v| all.add(root.key("sp-a", v)));
        let (pieces, mut read) = (all.pieces(4), Keyring::default());
        assert_eq!(pieces.iter().map(|p| p[0]).collect::<Vec<_>>(), [0, 0, 1]);
        let cited = all.keys.keys().copied().collect();
        pieces.iter().for_each(|p| read.join_cited(&Keyring::decode(&p[1..]).unwrap(), &cited));
        assert_eq!(read.encode(), all.encode());
        // Un serveur en envoie d'autres, sans fin : aucune ne reste.
        for v in 0..100 {
            let mut foreign = Keyring::default();
            foreign.add(root.key("sp-b", v));
            read.join_cited(&foreign, &cited);
        }
        assert_eq!(read.count(), 10);
        let none = Keyring::default().pieces(4);
        assert_eq!((none.len(), none[0][0]), (1, 1));
    }
}
