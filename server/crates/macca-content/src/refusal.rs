//! Pourquoi un manifeste, un objet ou un trousseau est refusé, et les petits outils de lecture et d'écriture des
//! octets de nos formats (entiers en petit-boutiste, textes précédés de leur longueur, chaque lecture bornée).

use std::fmt;

/// Pourquoi des octets reçus sont refusés. Le message est en français, pour le journal et pour le joueur.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// La signature du manifeste ne correspond pas à la clé du serveur attendue.
    SignatureFake,
    /// Le manifeste se dit d'un autre serveur que celui attendu.
    ServerOther,
    /// Un format plus récent que ce programme : il faut mettre Macca à jour.
    UnknownFormat(&'static str),
    /// Des octets mal formés (tronqués, en trop, un texte qui n'est pas de l'UTF-8…).
    Malformed(String),
    /// Une limite dépassée : laquelle.
    BigTooMany(String),
    /// Une entrée du manifeste sans empreinte : jamais acceptée.
    WithoutHash { resource: String, path: String },
    /// Un chemin ou un nom refusé.
    RefusePath(String),
    /// Un objet qui n'est pas au manifeste.
    OutsideManifest,
    /// Un objet dont l'empreinte n'est pas celle du manifeste : altéré en route ou sur le disque.
    FakeHash,
    /// Un objet qui ne correspond pas à son entrée (sa clé, sa taille, son genre).
    InconsistentObject(String),
    /// La clé de cet objet n'est pas au trousseau de la session.
    MissingKey,
    /// Le déchiffrement a échoué : objet altéré, ou mauvaise clé.
    Decryption,
    /// La décompression a échoué, ou ne rend pas la taille annoncée.
    Decompression,
    /// Une erreur du disque de la réserve.
    Disk(String),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::SignatureFake => f.write_str(&macca_locales::say("refusal_signature", &[])),
            Refusal::ServerOther => f.write_str(&macca_locales::say("refusal_other_server", &[])),
            Refusal::UnknownFormat(what) => f.write_str(&macca_locales::say("refusal_newer", &[&what])),
            Refusal::Malformed(what) => f.write_str(&macca_locales::say("refusal_malformed", &[&what])),
            Refusal::BigTooMany(what) => f.write_str(&macca_locales::say("refusal_too_big", &[&what])),
            Refusal::WithoutHash { resource, path } => {
                f.write_str(&macca_locales::say("refusal_no_hash", &[&resource, &path]))
            }
            Refusal::RefusePath(what) => f.write_str(&macca_locales::say("refusal_path", &[&what])),
            Refusal::OutsideManifest => f.write_str(&macca_locales::say("refusal_outside", &[])),
            Refusal::FakeHash => f.write_str(&macca_locales::say("refusal_hash", &[])),
            Refusal::InconsistentObject(what) => f.write_str(&macca_locales::say("refusal_mismatch", &[&what])),
            Refusal::MissingKey => f.write_str(&macca_locales::say("refusal_no_key", &[])),
            Refusal::Decryption => f.write_str(&macca_locales::say("refusal_decryption", &[])),
            Refusal::Decompression => f.write_str(&macca_locales::say("refusal_decompression", &[])),
            Refusal::Disk(what) => f.write_str(&macca_locales::say("refusal_store", &[&what])),
        }
    }
}

impl std::error::Error for Refusal {}

/// Écrit nos formats.
#[derive(Default)]
pub(crate) struct Writer {
    pub bytes: Vec<u8>,
}

impl Writer {
    pub fn u8(&mut self, v: u8) {
        self.bytes.push(v);
    }

    pub fn u16(&mut self, v: u16) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    pub fn u32(&mut self, v: u32) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    pub fn u64(&mut self, v: u64) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    pub fn all(&mut self, v: &[u8]) {
        self.bytes.extend_from_slice(v);
    }

    /// Un texte : sa longueur sur deux octets, puis ses octets (UTF-8). Au-delà de 65 535 octets : une erreur.
    pub fn text(&mut self, t: &str) -> Result<(), String> {
        let n = u16::try_from(t.len()).map_err(|_| macca_locales::say("content_text_long", &[&t.len()]))?;
        self.u16(n);
        self.all(t.as_bytes());
        Ok(())
    }
}

/// Lit nos formats : chaque lecture vérifie qu'il reste assez d'octets.
pub(crate) struct Reader<'a> {
    rest: &'a [u8],
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Reader<'a> {
        Reader { rest: bytes }
    }

    pub fn take(&mut self, n: usize) -> Result<&'a [u8], Refusal> {
        if self.rest.len() < n {
            return Err(Refusal::Malformed(macca_locales::say("content_cut", &[])));
        }
        let (taken, rest) = self.rest.split_at(n);
        self.rest = rest;
        Ok(taken)
    }

    pub fn array<const N: usize>(&mut self) -> Result<[u8; N], Refusal> {
        let mut t = [0u8; N];
        t.copy_from_slice(self.take(N)?);
        Ok(t)
    }

    pub fn u8(&mut self) -> Result<u8, Refusal> {
        Ok(self.take(1)?[0])
    }

    pub fn u16(&mut self) -> Result<u16, Refusal> {
        Ok(u16::from_le_bytes(self.array()?))
    }

    pub fn u32(&mut self) -> Result<u32, Refusal> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    pub fn u64(&mut self) -> Result<u64, Refusal> {
        Ok(u64::from_le_bytes(self.array()?))
    }

    /// Un texte d'au plus `max` octets, en UTF-8.
    pub fn text(&mut self, max: usize) -> Result<&'a str, Refusal> {
        let n = usize::from(self.u16()?);
        if n > max {
            return Err(Refusal::BigTooMany(macca_locales::say("content_text_over", &[&n, &max])));
        }
        std::str::from_utf8(self.take(n)?).map_err(|_| Refusal::Malformed(macca_locales::say("content_not_utf8", &[])))
    }

    pub fn remaining(&self) -> usize {
        self.rest.len()
    }

    /// Plus rien ne doit rester.
    pub fn finished(&self) -> Result<(), Refusal> {
        if self.rest.is_empty() {
            Ok(())
        } else {
            Err(Refusal::Malformed(macca_locales::say("content_extra", &[&self.rest.len()])))
        }
    }
}

/// Une empreinte en hexadécimal.
pub(crate) fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for o in bytes {
        s.push(char::from(DIGITS[usize::from(o >> 4)]));
        s.push(char::from(DIGITS[usize::from(o & 15)]));
    }
    s
}

/// L'inverse de [`hex`] : `None` si ce n'est pas exactement `N` octets en hexadécimal.
pub(crate) fn from_hex<const N: usize>(text: &str) -> Option<[u8; N]> {
    let t = text.as_bytes();
    if t.len() != N * 2 {
        return None;
    }
    let digit = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    };
    let mut output = [0u8; N];
    for (i, o) in output.iter_mut().enumerate() {
        *o = digit(t[2 * i])? << 4 | digit(t[2 * i + 1])?;
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_this_we_written() {
        let mut e = Writer::default();
        e.u8(7);
        e.u16(513);
        e.u32(70_000);
        e.u64(u64::MAX - 1);
        e.text("éclair").unwrap();
        let mut l = Reader::new(&e.bytes);
        assert_eq!((l.u8().unwrap(), l.u16().unwrap(), l.u32().unwrap()), (7, 513, 70_000));
        assert_eq!(l.u64().unwrap(), u64::MAX - 1);
        assert_eq!(l.text(64).unwrap(), "éclair");
        assert!(l.finished().is_ok());
        assert!(l.u8().is_err());
        // Un texte trop long pour sa borne, des octets en trop, un texte qui n'est pas de l'UTF-8.
        let mut l = Reader::new(&e.bytes[15..]);
        assert!(matches!(l.text(3), Err(Refusal::BigTooMany(_))));
        assert!(Reader::new(&[1]).finished().is_err());
        assert!(matches!(Reader::new(&[1, 0, 0xff]).text(9), Err(Refusal::Malformed(_))));
        assert_eq!(hex(&[0, 0xab, 0x10]), "00ab10");
        assert_eq!(from_hex::<3>("00AB10"), Some([0, 0xab, 0x10]));
        assert_eq!(from_hex::<3>("00ab1"), None);
        assert_eq!(from_hex::<2>("zz00"), None);
    }
}
