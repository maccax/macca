//! La clé d'identité du serveur, une paire ed25519 dans `data\keys\server.key` (PKCS #8 en PEM, RFC 8410) : elle signe
//! le manifeste du contenu et fait le certificat de la connexion. Créée au premier lancement, jamais remplacée,
//! réservée à son propriétaire (`private_file.rs`) ; la clé privée ne s'affiche jamais, ni en `Debug` ni au journal.

use std::fmt;
use std::io::Write;
use std::path::Path;

use ed25519_dalek::{Signer, SigningKey};
use zeroize::Zeroizing;

use crate::refusal::hex;

/// Le fichier de la clé, dans `data\keys`.
pub const FILE: &str = "server.key";

/// L'en-tête DER d'une clé privée ed25519 en PKCS #8, première forme (RFC 8410).
const PKCS8_V1: [u8; 16] = [0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20];
/// L'en-tête de la seconde forme, qui porte aussi la clé publique (RFC 5958 : `[1]` implicite).
const PKCS8_V2: [u8; 16] = [0x30, 0x51, 0x02, 0x01, 0x01, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20];
const PKCS_8_V_PUBLIC_2: [u8; 3] = [0x81, 0x21, 0x00];
/// La même, telle que l'écrivent certaines bibliothèques de TLS (`[1]` explicite autour d'une chaîne de bits).
const PKCS_8_V_2_EXPLICIT: [u8; 16] = [0x30, 0x53, 0x02, 0x01, 0x01, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20];
const PKCS_8_V_2_PUBLIC_EXPLICIT: [u8; 5] = [0xa1, 0x23, 0x03, 0x21, 0x00];

const START: &str = "-----BEGIN PRIVATE KEY-----";
const END: &str = "-----END PRIVATE KEY-----";

/// La paire de clés du serveur.
pub struct ServerKey {
    signature: SigningKey,
    created: bool,
}

impl fmt::Debug for ServerKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CleServeur({})", self.hash())
    }
}

/// L'empreinte d'une clé publique de serveur : 32 chiffres hexadécimaux (les 16 premiers octets de son BLAKE3). C'est
/// aussi le nom du rangement de ce serveur dans la réserve du joueur.
pub fn public_hash(public: &[u8; 32]) -> String {
    hex(&blake3::hash(public).as_bytes()[..16])
}

impl ServerKey {
    /// Une clé faite d'une graine connue (les essais).
    pub fn from_seed(seed: &[u8; 32]) -> ServerKey {
        ServerKey { signature: SigningKey::from_bytes(seed), created: false }
    }

    /// Vrai si [`server_key`] vient de la créer (le premier lancement).
    pub fn created(&self) -> bool {
        self.created
    }

    pub fn public(&self) -> [u8; 32] {
        self.signature.verifying_key().to_bytes()
    }

    pub fn hash(&self) -> String {
        public_hash(&self.public())
    }

    /// Signe `message` (ed25519 pur). À chaque usage son contexte, posé en tête du message par l'appelant.
    pub fn signer(&self, message: &[u8]) -> [u8; 64] {
        self.signature.sign(message).to_bytes()
    }

    /// La clé privée en PKCS #8 (DER, 48 octets), pour le certificat de la connexion chiffrée ; effacée quand on la lâche.
    pub fn pkcs8_der(&self) -> Zeroizing<Vec<u8>> {
        let mut der = Zeroizing::new(Vec::with_capacity(48));
        der.extend_from_slice(&PKCS8_V1);
        der.extend_from_slice(&*Zeroizing::new(self.signature.to_bytes()));
        der
    }

    /// La graine : la racine des clés de contenu (`keys.rs`), jamais montrée.
    pub(crate) fn seed(&self) -> Zeroizing<[u8; 32]> {
        Zeroizing::new(self.signature.to_bytes())
    }
}

/// La clé du serveur dans `path` (d'ordinaire `data\keys\server.key`) : lue, ou créée si le fichier n'existe pas
/// (avec son dossier). Un fichier illisible est une erreur : jamais remplacé.
pub fn server_key(path: &Path) -> Result<ServerKey, String> {
    let or = || path.display().to_string();
    match std::fs::read(path) {
        Ok(bytes) => {
            let bytes = Zeroizing::new(bytes);
            Ok(ServerKey { signature: read_pem(&bytes).map_err(|e| format!("{} : {e}", or()))?, created: false })
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => match create(path) {
            Ok(key) => Ok(key),
            // Un autre programme l'a créée au même instant : on lit la sienne.
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                let bytes = Zeroizing::new(std::fs::read(path).map_err(|e| format!("{} : {e}", or()))?);
                Ok(ServerKey { signature: read_pem(&bytes).map_err(|e| format!("{} : {e}", or()))?, created: false })
            }
            Err(e) => Err(macca_locales::say("identity_create", &[&or(), &e])),
        },
        Err(e) => Err(format!("{} : {e}", or())),
    }
}

/// Tire une graine, écrit le fichier (jamais par-dessus un autre) et rend la clé.
fn create(path: &Path) -> std::io::Result<ServerKey> {
    let mut seed = Zeroizing::new([0u8; 32]);
    getrandom::fill(&mut seed[..]).map_err(|e| std::io::Error::other(e.to_string()))?;
    let key = ServerKey { signature: SigningKey::from_bytes(&seed), created: true };
    if let Some(folder) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(folder)?;
    }
    let text = Zeroizing::new(format!("{START}\n{}\n{END}\n", base64(&key.pkcs8_der())));
    write_private(path, text.as_bytes())?;
    Ok(key)
}

/// Écrit un fichier neuf réservé à l'utilisateur du processus, jamais par-dessus un autre.
pub(crate) fn write_private(path: &Path, content: &[u8]) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    // Sous Windows, le fichier tout juste créé, encore vide, est réservé à l'utilisateur du
    // processus avant que la clé y soit écrite (`private_file.rs`).
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.access_mode(crate::private_file::ACCESS_AT_CREATION);
    }
    let mut file = options.open(path)?;
    #[cfg(windows)]
    if let Err(e) = crate::private_file::reserve(&file) {
        drop(file);
        // (Le fichier vient d'être créé par nous, vide : on le retire.)
        let _ = std::fs::remove_file(path);
        return Err(std::io::Error::other(macca_locales::say("identity_private", &[&e])));
    }
    let written = file.write_all(content).and_then(|()| file.sync_all());
    if let Err(e) = written {
        drop(file);
        // (Le fichier vient d'être créé par nous, à moitié écrit : on le retire.)
        let _ = std::fs::remove_file(path);
        return Err(e);
    }
    Ok(())
}

/// Lit une clé privée ed25519 en PKCS #8 PEM. Le message d'erreur ne montre jamais le contenu.
fn read_pem(bytes: &[u8]) -> Result<SigningKey, String> {
    let wrong = |what: String| macca_locales::say("identity_expected", &[&what]);
    let text = std::str::from_utf8(bytes).map_err(|_| wrong(macca_locales::say("identity_not_text", &[])))?;
    let start = text.find(START).ok_or_else(|| wrong(macca_locales::say("identity_no_header", &[])))?;
    let body = &text[start + START.len()..];
    let end = body.find(END).ok_or_else(|| wrong(macca_locales::say("identity_no_end", &[])))?;
    let b64: Zeroizing<String> = Zeroizing::new(body[..end].chars().filter(|c| !c.is_whitespace()).collect());
    let der = Zeroizing::new(from_base_64(&b64).ok_or_else(|| wrong(macca_locales::say("identity_base64", &[])))?);
    let seed: Zeroizing<[u8; 32]> = Zeroizing::new(der.get(16..48).and_then(|g| g.try_into().ok()).unwrap_or([0; 32]));
    let public = match der.len() {
        48 if der[..16] == PKCS8_V1 => None,
        83 if der[..16] == PKCS8_V2 && der[48..51] == PKCS_8_V_PUBLIC_2 => Some(&der[51..83]),
        85 if der[..16] == PKCS_8_V_2_EXPLICIT && der[48..53] == PKCS_8_V_2_PUBLIC_EXPLICIT => Some(&der[53..85]),
        _ => return Err(wrong(macca_locales::say("identity_unknown", &[]))),
    };
    let key = SigningKey::from_bytes(&seed);
    if public.is_some_and(|p| key.verifying_key().to_bytes()[..] != *p) {
        return Err(macca_locales::say("identity_pair", &[]));
    }
    Ok(key)
}

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// La base 64 ordinaire (RFC 4648), avec le remplissage `=`.
fn base64(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, &o)| n | u32::from(o) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                s.push(char::from(ALPHABET[(n >> (18 - 6 * i) & 63) as usize]));
            } else {
                s.push('=');
            }
        }
    }
    s
}

fn from_base_64(text: &str) -> Option<Vec<u8>> {
    let t = text.as_bytes();
    if !t.len().is_multiple_of(4) {
        return None;
    }
    let value = |c: u8| ALPHABET.iter().position(|&a| a == c).map(|p| p as u32);
    let mut output = Vec::with_capacity(t.len() / 4 * 3);
    for (rank, group) in t.chunks(4).enumerate() {
        let last = rank + 1 == t.len() / 4;
        let filling = group.iter().rev().take_while(|&&c| c == b'=').count();
        if filling > 2 || (filling > 0 && !last) {
            return None;
        }
        let mut n = 0u32;
        for (i, &c) in group.iter().enumerate() {
            let v = if i >= 4 - filling { 0 } else { value(c)? };
            n |= v << (18 - 6 * i);
        }
        for i in 0..3 - filling {
            output.push((n >> (16 - 8 * i)) as u8);
        }
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::refusal::from_hex;

    #[test]
    fn base_64() {
        for (plain, code) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE=")] {
            assert_eq!(base64(plain.as_bytes()), code);
            assert_eq!(from_base_64(code).as_deref(), Some(plain.as_bytes()));
        }
        for wrong in ["Zm9", "Z===", "Zg==Zm8=", "Zm9*"] {
            assert_eq!(from_base_64(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn standard_format() {
        // Le premier vecteur d'essai d'ed25519 (RFC 8032, § 7.1) : la graine et sa clé publique.
        let seed = from_hex::<32>("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60").unwrap();
        let key = ServerKey::from_seed(&seed);
        assert_eq!(hex(&key.public()), "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a");
        let pem = format!("{START}\n{}\n{END}\n", base64(&key.pkcs8_der()));
        assert!(pem.starts_with("-----BEGIN PRIVATE KEY-----\nMC4CAQAwBQYDK2VwBCIEI"), "{pem}");
        assert_eq!(read_pem(pem.as_bytes()).unwrap().verifying_key().to_bytes(), key.public());
        // La clé d'exemple de la RFC 8410 (§ 10.3), écrite par d'autres outils, avec des fins de ligne de Windows.
        let rfc = "-----BEGIN PRIVATE KEY-----\r\nMC4CAQAwBQYDK2VwBCIEINTuctv5E1hK1bbY8fdp+K06/nwoy/HU++CXqI9EdVhC\r\n-----END PRIVATE KEY-----\r\n";
        let read_back = read_pem(rfc.as_bytes()).unwrap();
        assert_eq!(hex(&read_back.to_bytes()), "d4ee72dbf913584ad5b6d8f1f769f8ad3afe7c28cbf1d4fbe097a88f44755842");
        // La seconde forme, avec la clé publique : vérifiée.
        let mut v2 = PKCS8_V2.to_vec();
        v2.extend_from_slice(&seed);
        v2.extend_from_slice(&PKCS_8_V_PUBLIC_2);
        v2.extend_from_slice(&key.public());
        let pem2 = format!("{START}\n{}\n{END}\n", base64(&v2));
        assert_eq!(read_pem(pem2.as_bytes()).unwrap().to_bytes(), seed);
        v2[82] ^= 1;
        assert!(read_pem(format!("{START}\n{}\n{END}\n", base64(&v2)).as_bytes()).is_err());
        let mut v2e = PKCS_8_V_2_EXPLICIT.to_vec();
        v2e.extend_from_slice(&seed);
        v2e.extend_from_slice(&PKCS_8_V_2_PUBLIC_EXPLICIT);
        v2e.extend_from_slice(&key.public());
        assert_eq!(read_pem(format!("{START}\n{}\n{END}\n", base64(&v2e)).as_bytes()).unwrap().to_bytes(), seed);
    }

    #[test]
    fn created_once_then_reread_never_shown() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("keys").join(FILE);
        let key = server_key(&path).unwrap();
        assert!(key.created());
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with(START) && text.trim_end().ends_with(END), "{text}");
        let reread = server_key(&path).unwrap();
        assert!(!reread.created());
        assert_eq!(reread.public(), key.public());
        // Sous Windows : réservée à l'utilisateur du processus, rien d'hérité du dossier.
        #[cfg(windows)]
        assert_eq!(crate::private_file::tests::file_list(&path), (true, vec![true]));
        // Ni la graine, ni le fichier, ni sa base 64 dans ce qui s'écrit.
        let shows = format!("{reread:?}");
        let b64 = text.lines().nth(1).unwrap();
        assert!(!shows.contains(b64) && !shows.contains(&hex(&reread.seed()[..])));
        assert_eq!(shows, format!("CleServeur({})", key.hash()));
        // Un fichier abîmé : une erreur qui ne montre rien de lui, et il n'est pas remplacé.
        std::fs::write(&path, format!("{START}\nMC4CAQAwBQYDK2VwBCIEI{}\n{END}\n", &b64[21..60])).unwrap();
        let e = server_key(&path).unwrap_err();
        assert!(e.contains("PKCS #8") && !e.contains(&b64[21..60]), "{e}");
        assert!(std::fs::read_to_string(&path).unwrap().contains(&b64[21..60]));
    }
}
