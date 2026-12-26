//! L'identité vérifiée d'un joueur : le serveur ne croit que ce qu'il vérifie. Une preuve absente ou fausse ne refuse
//! personne, le joueur garde son seul identifiant d'IP. La clé gardée ici ([`store`]) est celle du développement.

use std::fmt;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use zeroize::Zeroizing;

/// Le début de toute preuve, de cette sorte ou d'une autre à venir. Seul `macca-net` en écrit : ce que déclare le jeu n'en est jamais une.
pub const PROOF_FAMILY: &str = "proof:";
/// Le début d'une preuve parmi les identifiants du message d'arrivée ; le serveur la lit puis la retire.
pub const PROOF_PREFIX: &str = "proof:ed25519:";
/// Le début de l'identifiant vérifié.
pub const IDENTIFIER_PREFIX: &str = "macca:";
/// L'étiquette de l'export de clé de TLS : 32 octets propres à une connexion, connus du joueur et du serveur seuls. Une par usage : une preuve faite pour jouer n'ouvre pas la console, ni l'inverse.
pub(crate) const PLAY: &[u8] = b"EXPORTER-Macca-player-identity";
pub(crate) const CONSOLE: &[u8] = b"EXPORTER-Macca-console-identity";
/// Ce qui précède ce que signe le joueur : une signature faite pour autre chose ne passe jamais pour une preuve.
const STATEMENT_CONTEXT: &[u8; 32] = b"Macca player identity proof v1\0\0";
/// Le contexte de l'identifiant (BLAKE3) : ne jamais le changer, tous les identifiants en dépendent.
const IDENTIFIER_CONTEXT: &str = "Macca player identifier 2026-12-11 v1";

/// La clé d'un joueur. Sa graine ne s'affiche jamais, ni en `Debug` ni au journal.
pub struct PlayerKey(SigningKey);

impl fmt::Debug for PlayerKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PlayerKey({})", self.identifier())
    }
}

impl PlayerKey {
    /// Une clé neuve, tirée du hasard du système.
    pub fn generate() -> Result<PlayerKey, String> {
        let mut seed = Zeroizing::new([0u8; 32]);
        getrandom::fill(&mut seed[..]).map_err(|e| format!("no system randomness: {e}"))?;
        Ok(PlayerKey::from_seed(&seed))
    }

    pub fn from_seed(seed: &[u8; 32]) -> PlayerKey {
        PlayerKey(SigningKey::from_bytes(seed))
    }

    /// La graine, pour la garder sur le disque protégée ([`store`]).
    pub fn seed(&self) -> Zeroizing<[u8; 32]> {
        Zeroizing::new(self.0.to_bytes())
    }

    pub fn public(&self) -> [u8; 32] {
        self.0.verifying_key().to_bytes()
    }

    pub fn identifier(&self) -> String {
        identifier(&self.public())
    }

    /// La preuve pour ce serveur et cette connexion, à ajouter aux identifiants du message d'arrivée.
    pub fn proof(&self, server_key: &[u8; 32], binding: &[u8; 32]) -> String {
        let signature = self.0.sign(&statement(server_key, binding));
        format!("{PROOF_PREFIX}{}:{}", hex(&self.public()), hex(&signature.to_bytes()))
    }
}

/// L'identifiant tiré d'une clé publique : 128 bits de BLAKE3, en hexadécimal. Le même sur tous les serveurs.
pub fn identifier(public: &[u8; 32]) -> String {
    let derived = blake3::derive_key(IDENTIFIER_CONTEXT, public);
    format!("{IDENTIFIER_PREFIX}{}", hex(&derived[..16]))
}

/// L'export de clé de la connexion sous cette étiquette, des deux côtés ; `None` si TLS le refuse.
pub(crate) fn binding(connection: &quinn::Connection, label: &[u8]) -> Option<[u8; 32]> {
    let mut out = [0u8; 32];
    connection.export_keying_material(&mut out, label, &[]).ok()?;
    Some(out)
}

/// Ce que signe le joueur : le contexte, la clé du serveur qu'il a vérifiée, l'export de clé de la connexion.
fn statement(server_key: &[u8; 32], binding: &[u8; 32]) -> [u8; 96] {
    let mut s = [0u8; 96];
    s[..32].copy_from_slice(STATEMENT_CONTEXT);
    s[32..64].copy_from_slice(server_key);
    s[64..].copy_from_slice(binding);
    s
}

/// Ce que le serveur conclut des identifiants qu'un joueur déclare.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Aucune preuve (un ancien client) : le joueur n'a que son IP.
    Absent,
    /// Une preuve juste : l'identifiant vérifié.
    Valid(String),
    /// Une preuve fausse ou illisible, et pourquoi (pour le journal) : le joueur n'a que son IP.
    Invalid(&'static str),
}

/// Lit la preuve parmi les identifiants déclarés ; tout le reste est ignoré (seul le vérifié compte).
pub fn verify(declared: &[String], server_key: &[u8; 32], binding: &[u8; 32]) -> Verdict {
    let mut proofs = declared.iter().filter_map(|i| i.strip_prefix(PROOF_PREFIX));
    let Some(proof) = proofs.next() else { return Verdict::Absent };
    if proofs.next().is_some() {
        return Verdict::Invalid("several proofs");
    }
    let Some((public, signature)) = proof.split_once(':') else { return Verdict::Invalid("unreadable proof") };
    let (Some(public), Some(signature)) = (unhex::<32>(public), unhex::<64>(signature)) else {
        return Verdict::Invalid("unreadable proof");
    };
    let Ok(key) = VerifyingKey::from_bytes(&public) else { return Verdict::Invalid("invalid key") };
    match key.verify_strict(&statement(server_key, binding), &Signature::from_bytes(&signature)) {
        Ok(()) => Verdict::Valid(identifier(&public)),
        Err(_) => Verdict::Invalid("wrong signature"),
    }
}

/// Pareil, pour une session qui a changé de connexion : coupé au moment où il se présentait, un joueur renvoie la preuve faite pour la connexion perdue. `bindings` : celles de la session, la dernière en
/// date à la fin. `None` : TLS a refusé tout export.
pub fn verify_session(declared: &[String], server_key: &[u8; 32], bindings: &[[u8; 32]]) -> Option<Verdict> {
    let mut verdicts = bindings.iter().rev().map(|b| verify(declared, server_key, b));
    let last = verdicts.next()?;
    let older = if matches!(last, Verdict::Invalid(_)) { verdicts.find(|v| matches!(v, Verdict::Valid(_))) } else { None };
    Some(older.unwrap_or(last))
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(DIGITS[usize::from(b >> 4)] as char);
        s.push(DIGITS[usize::from(b & 15)] as char);
    }
    s
}

/// L'hexadécimal en minuscules d'exactement `N` octets, sinon rien.
fn unhex<const N: usize>(text: &str) -> Option<[u8; N]> {
    let digit = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    };
    let text = text.as_bytes();
    if text.len() != N * 2 {
        return None;
    }
    let mut out = [0u8; N];
    for (o, [high, low]) in out.iter_mut().zip(text.as_chunks::<2>().0) {
        *o = (digit(*high)? << 4) | digit(*low)?;
    }
    Some(out)
}


/// La clé d'un développeur, en clair dans son dossier d'essai : elle ne sert qu'à essayer les droits et les bannissements.
/// Macca garde celle des joueurs autrement.
pub mod store {
    use std::path::Path;

    use super::{PlayerKey, hex, unhex};

    pub const FILE: &str = "dev-player.key";

    /// La clé du dossier, créée si elle manque ; un fichier illisible est une erreur, jamais remplacé.
    pub fn load_or_create(folder: &Path) -> Result<PlayerKey, String> {
        let path = folder.join(FILE);
        match std::fs::read_to_string(&path) {
            Ok(text) => unhex(text.trim())
                .map(|seed| PlayerKey::from_seed(&seed))
                .ok_or_else(|| format!("{}: not a development key, delete it to get a new one", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let key = PlayerKey::generate()?;
                std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
                std::fs::write(&path, hex(&key.seed()[..])).map_err(|e| format!("{}: {e}", path.display()))?;
                Ok(key)
            }
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SERVER: [u8; 32] = [7; 32];
    const LINK: [u8; 32] = [9; 32];

    #[test]
    fn a_proof_gives_the_identifier_of_its_key() {
        let key = PlayerKey::from_seed(&[1; 32]);
        let declared = vec!["license:whatever".to_owned(), key.proof(&SERVER, &LINK)];
        assert_eq!(verify(&declared, &SERVER, &LINK), Verdict::Valid(key.identifier()));
        assert!(key.identifier().starts_with(IDENTIFIER_PREFIX));
        assert_eq!(key.identifier().len(), IDENTIFIER_PREFIX.len() + 32);
    }

    #[test]
    fn the_identifier_never_changes() {
        // Il sert aux droits et aux bans : une dérivation changée les perdrait tous.
        let key = PlayerKey::from_seed(&[1; 32]);
        assert_eq!(key.identifier(), identifier(&key.public()));
        assert_eq!(
            identifier(&[0; 32]),
            format!("macca:{}", hex(&blake3::derive_key(IDENTIFIER_CONTEXT, &[0; 32])[..16]))
        );
    }

    #[test]
    fn no_proof_is_absent_not_refused() {
        assert_eq!(verify(&["ip:1.2.3.4".to_owned()], &SERVER, &LINK), Verdict::Absent);
        assert_eq!(verify(&[], &SERVER, &LINK), Verdict::Absent);
    }

    #[test]
    fn another_server_or_connection_is_refused() {
        let key = PlayerKey::from_seed(&[1; 32]);
        let proof = vec![key.proof(&SERVER, &LINK)];
        assert_eq!(verify(&proof, &[8; 32], &LINK), Verdict::Invalid("wrong signature"));
        assert_eq!(verify(&proof, &SERVER, &[10; 32]), Verdict::Invalid("wrong signature"));
    }

    #[test]
    fn a_proof_made_before_a_cut_still_counts() {
        let key = PlayerKey::from_seed(&[1; 32]);
        let proof = vec![key.proof(&SERVER, &LINK)];
        assert_eq!(verify_session(&proof, &SERVER, &[LINK, [10; 32], [11; 32]]), Some(Verdict::Valid(key.identifier())));
        assert_eq!(verify_session(&proof, &SERVER, &[[10; 32], [11; 32]]), Some(Verdict::Invalid("wrong signature")));
        assert_eq!((verify_session(&[], &SERVER, &[LINK, [10; 32]]), verify_session(&proof, &SERVER, &[])), (Some(Verdict::Absent), None));
    }

    #[test]
    fn a_forged_or_broken_proof_is_invalid() {
        let key = PlayerKey::from_seed(&[1; 32]);
        let other = PlayerKey::from_seed(&[2; 32]);
        // La clé d'un autre avec ma signature.
        let mine = key.proof(&SERVER, &LINK);
        let signature = mine.rsplit_once(':').map(|(_, s)| s).unwrap_or_default();
        let stolen = format!("{PROOF_PREFIX}{}:{signature}", hex(&other.public()));
        assert_eq!(verify(&[stolen], &SERVER, &LINK), Verdict::Invalid("wrong signature"));
        assert_eq!(verify(&[format!("{PROOF_PREFIX}zz")], &SERVER, &LINK), Verdict::Invalid("unreadable proof"));
        let upper = mine.to_uppercase().replace("PROOF:ED25519:", PROOF_PREFIX);
        assert_eq!(verify(&[upper], &SERVER, &LINK), Verdict::Invalid("unreadable proof"));
        assert_eq!(verify(&[mine.clone(), mine], &SERVER, &LINK), Verdict::Invalid("several proofs"));
    }

    #[test]
    fn the_seed_never_shows() {
        let key = PlayerKey::from_seed(&[0xab; 32]);
        assert!(!format!("{key:?}").contains("abab"));
    }

    /// La mesure : `cargo test --release -p macca-network --lib measure_one_verification -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn measure_one_verification() {
        let key = PlayerKey::from_seed(&[1; 32]);
        let declared = vec![key.proof(&SERVER, &LINK)];
        let start = std::time::Instant::now();
        for _ in 0..1_000 {
            assert!(matches!(verify(&declared, &SERVER, &LINK), Verdict::Valid(_)));
        }
        println!("une vérification de preuve : {:.1} µs", start.elapsed().as_secs_f64() * 1e3);
    }

    #[test]
    fn the_development_key_is_kept() {
        let folder = tempfile::tempdir().unwrap();
        let first = store::load_or_create(folder.path()).unwrap();
        assert_eq!(store::load_or_create(folder.path()).unwrap().identifier(), first.identifier());
        std::fs::write(folder.path().join(store::FILE), "broken").unwrap();
        assert!(store::load_or_create(folder.path()).is_err());
    }
}
