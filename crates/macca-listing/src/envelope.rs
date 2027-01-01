//! L'enveloppe de tout ce qui est signé ici, celle du manifeste des mises à jour : le texte exact, la clé qui signe, la signature.
use ed25519_dalek::{Signature, VerifyingKey};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::FORMAT;

/// À quoi sert un document signé. La signature couvre aussi l'usage : faite pour l'un, elle ne vaut jamais pour l'autre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// L'annonce d'un serveur, signée par sa clé.
    Announcement,
    /// La liste des serveurs, signée par l'annuaire.
    List,
    /// Le serveur d'un code court, signé par l'annuaire.
    Code,
    /// La clé d'un serveur, nommée par sa clé de secours.
    Deed,
    /// La fiche d'une création, signée par la clé de son auteur.
    Creation,
}

impl Purpose {
    fn message(self, content: &str) -> Vec<u8> {
        let context = match self {
            Purpose::Announcement => "Macca server announcement v1\n",
            Purpose::List => "Macca server list v1\n",
            Purpose::Code => "Macca server code v1\n",
            Purpose::Deed => "Macca server key deed v1\n",
            Purpose::Creation => "Macca creation v1\n",
        };
        [context.as_bytes(), content.as_bytes()].concat()
    }
}

/// Pourquoi une enveloppe ne s'ouvre pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Broken {
    /// Ce n'en est pas une, ou son contenu est illisible.
    Unreadable,
    /// Un format plus récent que ce programme.
    Newer,
    /// La signature est fausse, ou d'une autre clé.
    Signature,
}

#[derive(Serialize, Deserialize)]
struct Envelope {
    format: u32,
    key: String,
    content: String,
    signature: String,
}

/// Signe `content` ; `signer` tient la clé privée de `key`.
pub fn seal<T: Serialize>(purpose: Purpose, key: &[u8; 32], content: &T, signer: impl FnOnce(&[u8]) -> [u8; 64]) -> String {
    let content = serde_json::to_string(content).unwrap_or_default();
    let signature = to_hex(&signer(&purpose.message(&content)));
    serde_json::to_string(&Envelope { format: FORMAT, key: key_text(key), content, signature }).unwrap_or_default()
}

/// Ouvre ce que l'une de ces clés a signé : celle de maintenant, ou la suivante, gardée à l'écart pour prendre sa place sans mettre à jour les
/// programmes.
pub fn open<T: DeserializeOwned>(purpose: Purpose, envelope: &[u8], keys: &[[u8; 32]]) -> Result<T, Broken> {
    let (signer, content) = open_any(purpose, envelope)?;
    if keys.contains(&signer) { Ok(content) } else { Err(Broken::Signature) }
}

/// Ouvre ce que n'importe quelle clé a signé, et dit laquelle : à l'appelant d'en faire quelque chose.
pub fn open_any<T: DeserializeOwned>(purpose: Purpose, envelope: &[u8]) -> Result<([u8; 32], T), Broken> {
    let e: Envelope = serde_json::from_slice(envelope).map_err(|_| Broken::Unreadable)?;
    if e.format != FORMAT {
        return Err(Broken::Newer);
    }
    let key = from_hex::<32>(&e.key).ok_or(Broken::Unreadable)?;
    let signature = from_hex::<64>(&e.signature).ok_or(Broken::Unreadable)?;
    VerifyingKey::from_bytes(&key)
        .and_then(|k| k.verify_strict(&purpose.message(&e.content), &Signature::from_bytes(&signature)))
        .map_err(|_| Broken::Signature)?;
    Ok((key, serde_json::from_str(&e.content).map_err(|_| Broken::Unreadable)?))
}

/// La clé dont se réclame une enveloppe, sans rien vérifier.
pub(crate) fn claimed(envelope: &str) -> Option<[u8; 32]> {
    from_hex(&serde_json::from_str::<Envelope>(envelope).ok()?.key)
}

/// Une clé publique telle qu'elle s'écrit : 64 chiffres hexadécimaux.
pub fn key_text(key: &[u8; 32]) -> String {
    to_hex(key)
}

/// Une clé publique écrite en 64 chiffres hexadécimaux.
pub fn key_bytes(text: &str) -> Option<[u8; 32]> {
    from_hex(text)
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn from_hex<const N: usize>(text: &str) -> Option<[u8; N]> {
    if text.len() != 2 * N || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0u8; N];
    for (k, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&text[2 * k..2 * k + 2], 16).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use ed25519_dalek::{Signer, SigningKey};

    use super::*;

    fn sealed(purpose: Purpose, seed: u8, content: &str) -> (String, [u8; 32]) {
        let k = SigningKey::from_bytes(&[seed; 32]);
        let public = k.verifying_key().to_bytes();
        (seal(purpose, &public, &content, |m| k.sign(m).to_bytes()), public)
    }

    #[test]
    fn only_its_key_and_its_purpose_open_it() {
        let (envelope, key) = sealed(Purpose::List, 1, "bonjour");
        assert_eq!(open::<String>(Purpose::List, envelope.as_bytes(), &[[9; 32], key]), Ok("bonjour".to_owned()));
        assert_eq!(open_any::<String>(Purpose::List, envelope.as_bytes()), Ok((key, "bonjour".to_owned())));
        assert_eq!(open::<String>(Purpose::Code, envelope.as_bytes(), &[key]), Err(Broken::Signature), "un autre usage");
        let (_, other) = sealed(Purpose::List, 2, "");
        assert_eq!(open::<String>(Purpose::List, envelope.as_bytes(), &[other]), Err(Broken::Signature), "une autre clé");
        let changed = envelope.replace("bonjour", "bonsoir");
        assert_eq!(open::<String>(Purpose::List, changed.as_bytes(), &[key]), Err(Broken::Signature), "un autre texte");
    }

    #[test]
    fn broken_envelopes_are_refused() {
        let (envelope, key) = sealed(Purpose::List, 1, "bonjour");
        for text in ["", "{}", "[]", &envelope[..envelope.len() - 3], &envelope.replace("\"key\":\"", "\"key\":\"zz")] {
            assert_eq!(open::<String>(Purpose::List, text.as_bytes(), &[key]), Err(Broken::Unreadable), "{text}");
        }
        let newer = envelope.replace("\"format\":1", "\"format\":2");
        assert_eq!(open::<String>(Purpose::List, newer.as_bytes(), &[key]), Err(Broken::Newer));
    }
}
