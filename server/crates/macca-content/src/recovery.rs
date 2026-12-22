//! La clé de secours d'un serveur (`docs/contracts/net-protocol.md`) : elle ne sert qu'à nommer la clé du serveur, la première puis la suivante après un
//! vol ou une perte. Elle est écrite une fois pour l'exploitant, qui la sort de la machine ; le serveur n'en garde rien de secret.

use std::path::Path;

use ed25519_dalek::{Signer, SigningKey};
use zeroize::Zeroizing;

use crate::identity::write_private;

/// Un outil qui cherche des secrets publiés par erreur la reconnaît à son début.
const PREFIX: &str = "macca-recovery-";
/// Ni l ni o, ni 0 ni 1 : elle se recopie à la main.
const ALPHABET: &[u8; 32] = b"abcdefghijkmnpqrstuvwxyz23456789";
const KEY_SIGNS: usize = 52;
const CHECK_SIGNS: usize = 4;
const CHECK_CONTEXT: &str = "Macca 2026-12-22 somme de contrôle d'une clé de secours";

/// Pourquoi un texte n'est pas une clé de secours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotAKey {
    Shape,
    /// Une faute de frappe.
    Check,
}

/// La clé privée. Jamais en `Debug` ni au journal.
pub struct RecoveryKey(SigningKey);

impl RecoveryKey {
    pub fn generate() -> Result<RecoveryKey, String> {
        let mut seed = Zeroizing::new([0u8; 32]);
        getrandom::fill(&mut seed[..]).map_err(|e| e.to_string())?;
        Ok(RecoveryKey(SigningKey::from_bytes(&seed)))
    }

    pub fn public(&self) -> [u8; 32] {
        self.0.verifying_key().to_bytes()
    }

    /// Signe un acte ; le contexte est posé par l'appelant.
    pub fn signer(&self, message: &[u8]) -> [u8; 64] {
        self.0.sign(message).to_bytes()
    }

    /// Telle que l'exploitant la garde.
    pub fn text(&self) -> Zeroizing<String> {
        let seed = Zeroizing::new(self.0.to_bytes());
        let mut text = Zeroizing::new(String::with_capacity(PREFIX.len() + KEY_SIGNS + CHECK_SIGNS));
        text.push_str(PREFIX);
        text.push_str(&signs(&seed[..], KEY_SIGNS));
        text.push_str(&check(&seed));
        text
    }

    /// L'écrit dans un fichier neuf, réservé à l'utilisateur, après `words`.
    pub fn write(&self, path: &Path, words: &str) -> Result<(), String> {
        let text = Zeroizing::new(format!("{}\r\n\r\n{}\r\n", words.trim_end().replace('\n', "\r\n"), *self.text()));
        write_private(path, text.as_bytes()).map_err(|e| format!("{} : {e}", path.display()))
    }

    /// Ce que l'exploitant a tapé ou collé : la clé seule, ou le fichier entier. Les espaces et les majuscules ne comptent pas.
    pub fn parse(text: &str) -> Result<RecoveryKey, NotAKey> {
        let text = Zeroizing::new(text.chars().filter(|c| !c.is_whitespace()).flat_map(char::to_lowercase).collect::<String>());
        let body = text.split_once(PREFIX).ok_or(NotAKey::Shape)?.1.as_bytes();
        let body = body.get(..KEY_SIGNS + CHECK_SIGNS).ok_or(NotAKey::Shape)?;
        let mut seed = Zeroizing::new([0u8; 32]);
        let (mut held, mut bits, mut at) = (0u32, 0, 0);
        for b in &body[..KEY_SIGNS] {
            held = held << 5 | ALPHABET.iter().position(|a| a == b).ok_or(NotAKey::Shape)? as u32;
            bits += 5;
            if bits >= 8 && at < seed.len() {
                bits -= 8;
                seed[at] = (held >> bits) as u8;
                at += 1;
            }
        }
        // Les quatre bits du dernier signe qui ne disent rien sont nuls : aucune faute n'est muette.
        if held & 0xf != 0 || check(&seed).as_bytes() != &body[KEY_SIGNS..] {
            return Err(NotAKey::Check);
        }
        Ok(RecoveryKey(SigningKey::from_bytes(&seed)))
    }
}

/// `count` signes de cinq bits.
fn signs(bytes: &[u8], count: usize) -> Zeroizing<String> {
    let bit = |i: usize| bytes.get(i / 8).map_or(0, |b| b >> (7 - i % 8) & 1);
    Zeroizing::new((0..count).map(|k| char::from(ALPHABET[(0..5).fold(0, |v, b| v << 1 | usize::from(bit(5 * k + b)))])).collect())
}

fn check(seed: &[u8; 32]) -> Zeroizing<String> {
    signs(&blake3::derive_key(CHECK_CONTEXT, seed)[..4], CHECK_SIGNS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_copied_by_hand() {
        let key = RecoveryKey::generate().unwrap();
        let text = key.text();
        assert!(text.starts_with(PREFIX) && text.len() == PREFIX.len() + KEY_SIGNS + CHECK_SIGNS);
        let messy = format!("Gardez-la ailleurs.\r\n\r\n {} {}\r\n", text[..30].to_uppercase(), &text[30..]);
        assert_eq!(RecoveryKey::parse(&messy).map(|k| k.public()).ok(), Some(key.public()));
        let d = tempfile::tempdir().unwrap();
        let file = d.path().join("clé.txt");
        key.write(&file, "Gardez cette clé ailleurs.\n").unwrap();
        let written = std::fs::read_to_string(&file).unwrap();
        assert_eq!(RecoveryKey::parse(&written).map(|k| k.public()).ok(), Some(key.public()), "le fichier entier, collé");
        assert!(key.write(&file, "").is_err(), "jamais par-dessus un autre");
        // Une lettre changée se voit, où qu'elle soit.
        for at in PREFIX.len()..text.len() {
            let mut wrong = text.as_bytes().to_vec();
            wrong[at] = if wrong[at] == b'a' { b'b' } else { b'a' };
            let wrong = String::from_utf8(wrong).unwrap();
            assert!(RecoveryKey::parse(&wrong).is_err_and(|e| e == NotAKey::Check), "{at}");
        }
        for text in ["", "macca-recovery-", "bonjour", &text[..60]] {
            assert!(RecoveryKey::parse(text).is_err_and(|e| e == NotAKey::Shape), "{text}");
        }
    }
}
