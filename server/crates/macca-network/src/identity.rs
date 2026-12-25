//! L'identité du serveur dans TLS : sa clé ed25519 permanente (`data\keys\server.key`), jamais créée ici, devient à
//! chaque lancement un certificat auto-signé. Le joueur vérifie la clé présentée ([`Verification`], l'épinglage), et
//! TLS 1.3 prouve que le serveur tient la clé privée, qui ne s'affiche jamais.

use std::fmt;
use std::path::Path;
use std::str::FromStr;
use std::sync::{Arc, Mutex};

use quinn::rustls;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::WebPkiSupportedAlgorithms;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};

/// La clé publique ed25519 du serveur : ce que le joueur épingle. Elle s'écrit en hexadécimal (64 caractères).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct PublicKey(pub [u8; 32]);

impl PublicKey {
    pub fn bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Une vérification qui n'accepte que cette clé (comparée à temps constant).
    pub fn pinned(self) -> Verification {
        Arc::new(move |presented: &PublicKey| {
            let gap = self.0.iter().zip(presented.0.iter()).fold(0u8, |e, (a, b)| e | (a ^ b));
            if gap == 0 {
                Ok(())
            } else {
                Err(format!("the server key changed: expected {self}, the server presented {presented}"))
            }
        })
    }
}

impl fmt::Display for PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for o in self.0 {
            write!(f, "{o:02x}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ClePublique({self})")
    }
}

impl FromStr for PublicKey {
    type Err = String;

    fn from_str(text: &str) -> Result<PublicKey, String> {
        let text = text.trim();
        let digits = text.as_bytes();
        if digits.len() != 64 {
            return Err(format!("a server key is 64 hexadecimal digits, got {}", digits.len()));
        }
        let mut key = [0u8; 32];
        let digit = |c: u8| (c as char).to_digit(16).ok_or("a server key is written in hexadecimal digits");
        for (i, [strong, weak]) in digits.as_chunks::<2>().0.iter().enumerate() {
            key[i] = (digit(*strong)? * 16 + digit(*weak)?) as u8;
        }
        Ok(PublicKey(key))
    }
}

/// Ce que le joueur fait de la clé publique présentée par le serveur : `Ok` pour continuer, `Err` (la raison) pour
/// refuser la connexion. Appelée sur un fil du réseau, pendant la poignée de main.
pub type Verification = Arc<dyn Fn(&PublicKey) -> Result<(), String> + Send + Sync>;

/// Le fournisseur de la cryptographie de TLS : ring (aws-lc demanderait cmake et NASM pour se construire). rustls le
/// marque déprécié depuis 0.23.48 parce qu'il n'a pas l'échange de clés post-quantique ; c'est un choix assumé ici.
#[allow(deprecated)]
pub fn provider() -> rustls::crypto::CryptoProvider {
    rustls::crypto::ring::default_provider()
}

/// Le début de la SubjectPublicKeyInfo d'une clé ed25519 (RFC 8410) ; suivent les 32 octets de la clé.
const SPKI_ED25519: [u8; 12] = [0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00];

/// Le début d'une clé ed25519 en PKCS#8 v1 (RFC 8410) ; suit la graine de 32 octets.
const PKCS8_ED25519: [u8; 16] =
    [0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20];

/// Des octets secrets, effacés quand on les lâche.
struct Secret(Vec<u8>);

impl Drop for Secret {
    fn drop(&mut self) {
        for o in self.0.iter_mut() {
            // SAFETY: `o` est une référence valide et exclusive sur un octet du tampon. L'écriture volatile n'est pas
            // retirée par le compilateur, même si le tampon n'est plus lu ensuite.
            unsafe { std::ptr::write_volatile(o, 0) };
        }
        std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
    }
}

/// L'identité du serveur : sa clé ed25519 et le certificat TLS fait de cette clé.
pub struct Identity {
    pkcs8: Secret,
    certificate: CertificateDer<'static>,
    public: PublicKey,
}

impl fmt::Debug for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Jamais la clé privée.
        f.debug_struct("Identite").field("cle_publique", &self.public).finish_non_exhaustive()
    }
}

impl Identity {
    /// Lit la clé du serveur dans ce fichier (sans jamais la créer). Formats : PKCS#8 (DER ou PEM « PRIVATE KEY »),
    /// ou la graine brute de 32 octets (64 : graine puis clé publique).
    pub fn read(path: &Path) -> Result<Identity, String> {
        let bytes = Secret(
            std::fs::read(path).map_err(|e| format!("cannot read the server key {}: {e}", path.display()))?,
        );
        Identity::from_bytes(&bytes.0).map_err(|e| format!("{e} ({})", path.display()))
    }

    /// La même, depuis ses octets.
    pub fn from_bytes(bytes: &[u8]) -> Result<Identity, String> {
        let pkcs8 = in_pkcs_8(bytes)?;
        let pair = ring::signature::Ed25519KeyPair::from_pkcs8_maybe_unchecked(&pkcs8.0)
            .map_err(|_| "the server key is not a valid ed25519 key".to_owned())?;
        let mut public = [0u8; 32];
        public.copy_from_slice(ring::signature::KeyPair::public_key(&pair).as_ref());
        let pair_rcgen = rcgen::KeyPair::try_from(pkcs8.0.as_slice())
            .map_err(|_| "the server key is not a valid ed25519 key".to_owned())?;
        let parameters = rcgen::CertificateParams::new(vec![crate::TLS_NAME.to_owned()])
            .map_err(|e| format!("cannot prepare the server certificate: {e}"))?;
        let certificate =
            parameters.self_signed(&pair_rcgen).map_err(|e| format!("cannot sign the server certificate: {e}"))?;
        let identity = Identity { pkcs8, certificate: certificate.der().clone(), public: PublicKey(public) };
        // Le certificat porte bien cette clé (ce que le joueur lira).
        if certificate_key(&identity.certificate)? != identity.public {
            return Err("the server certificate does not carry the server key".to_owned());
        }
        Ok(identity)
    }

    /// La clé publique du serveur : ce que les joueurs épinglent. Elle peut s'afficher.
    pub fn public_key(&self) -> PublicKey {
        self.public
    }

    /// La configuration TLS du serveur, pour QUIC et ces protocoles.
    pub(crate) fn config_tls(&self, protocols: Vec<Vec<u8>>) -> Result<rustls::ServerConfig, String> {
        let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(self.pkcs8.0.clone()));
        let mut tls = rustls::ServerConfig::builder_with_provider(Arc::new(provider()))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(|e| format!("TLS: {e}"))?
            .with_no_client_auth()
            .with_single_cert(vec![self.certificate.clone()], key)
            .map_err(|e| format!("TLS: the server certificate is refused ({e})"))?;
        tls.alpn_protocols = protocols;
        Ok(tls)
    }
}

/// La clé en PKCS#8, quel que soit le format reçu. Aucun message ne cite ses octets.
fn in_pkcs_8(bytes: &[u8]) -> Result<Secret, String> {
    if bytes.starts_with(b"-----BEGIN") || bytes.windows(10).take(64).any(|f| f == b"-----BEGIN") {
        return match PrivateKeyDer::from_pem_slice(bytes) {
            Ok(PrivateKeyDer::Pkcs8(key)) => normalize(key.secret_pkcs8_der()),
            Ok(_) => Err("the server key must be an ed25519 key in PKCS#8 ('PRIVATE KEY')".to_owned()),
            Err(_) => Err("the server key is not readable PEM".to_owned()),
        };
    }
    match bytes.len() {
        32 => Ok(pkcs_8_seed(bytes)),
        64 => {
            // La graine, puis la clé publique : elles doivent aller ensemble.
            ring::signature::Ed25519KeyPair::from_seed_and_public_key(&bytes[..32], &bytes[32..])
                .map_err(|_| "the server key (64 bytes) does not hold a matching seed and public key".to_owned())?;
            Ok(pkcs_8_seed(&bytes[..32]))
        }
        _ if bytes.first() == Some(&0x30) => normalize(bytes),
        n => Err(format!("the server key has an unknown format ({n} bytes): expected PKCS#8 or a 32-byte ed25519 seed")),
    }
}

/// Les formes PKCS#8 ed25519 que lit aussi `macca-content`, ramenées à la v1 (48 octets) : la v1 et les deux v2 (83
/// et 85 octets), dont la clé publique doit aller avec la graine. Une autre forme passe telle quelle.
fn normalize(der: &[u8]) -> Result<Secret, String> {
    const ALGORITHM: [u8; 11] = [0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20];
    let public = match der.len() {
        48 if der[..16] == PKCS8_ED25519 => None,
        83 if der[..5] == [0x30, 0x51, 0x02, 0x01, 0x01] && der[5..16] == ALGORITHM && der[48..51] == [0x81, 0x21, 0x00] => {
            Some(&der[51..])
        }
        85 if der[..5] == [0x30, 0x53, 0x02, 0x01, 0x01]
            && der[5..16] == ALGORITHM
            && der[48..53] == [0xa1, 0x23, 0x03, 0x21, 0x00] =>
        {
            Some(&der[53..])
        }
        _ => return Ok(Secret(der.to_vec())),
    };
    let seed = &der[16..48];
    if let Some(public) = public {
        ring::signature::Ed25519KeyPair::from_seed_and_public_key(seed, public)
            .map_err(|_| "the server key does not hold a matching seed and public key".to_owned())?;
    }
    Ok(pkcs_8_seed(seed))
}

fn pkcs_8_seed(seed: &[u8]) -> Secret {
    let mut pkcs8 = Vec::with_capacity(48);
    pkcs8.extend_from_slice(&PKCS8_ED25519);
    pkcs8.extend_from_slice(seed);
    Secret(pkcs8)
}

/// La clé ed25519 que porte un certificat ; une autre sorte de clé est refusée.
pub(crate) fn certificate_key(certificate: &CertificateDer<'_>) -> Result<PublicKey, String> {
    let read = webpki::EndEntityCert::try_from(certificate)
        .map_err(|e| format!("the server certificate is unreadable ({e:?})"))?;
    let spki = read.subject_public_key_info();
    let spki = spki.as_ref();
    if spki.len() != SPKI_ED25519.len() + 32 || spki[..SPKI_ED25519.len()] != SPKI_ED25519 {
        return Err("the server certificate does not carry an ed25519 key".to_owned());
    }
    let mut key = [0u8; 32];
    key.copy_from_slice(&spki[SPKI_ED25519.len()..]);
    Ok(PublicKey(key))
}

/// La vérification du serveur par le joueur, branchée dans TLS : la clé du certificat passe par la [`Verification`]
/// donnée, puis la signature de la poignée de main est vérifiée avec cette clé.
pub(crate) struct Checker {
    verification: Verification,
    /// Pourquoi la clé a été refusée : ce que la connexion dira, plutôt que l'alerte TLS.
    pub(crate) refusal: Arc<Mutex<Option<String>>>,
    /// La clé présentée et acceptée, celle contre laquelle le joueur vérifie les manifestes
    /// du contenu (la poignée de main TLS prouve ensuite que le serveur tient sa clé privée).
    pub(crate) presented: Arc<Mutex<Option<PublicKey>>>,
    algorithms: WebPkiSupportedAlgorithms,
}

impl fmt::Debug for Checker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Verificateur")
    }
}

impl Checker {
    pub(crate) fn new(verification: Verification) -> Checker {
        Checker {
            verification,
            refusal: Arc::new(Mutex::new(None)),
            presented: Arc::new(Mutex::new(None)),
            algorithms: provider().signature_verification_algorithms,
        }
    }

    fn refuse(&self, reason: String) -> rustls::Error {
        *self.refusal.lock().unwrap_or_else(|e| e.into_inner()) = Some(reason.clone());
        rustls::Error::General(reason)
    }

    /// La configuration TLS du joueur, pour QUIC et ces protocoles.
    pub(crate) fn config_tls(self: Arc<Self>, protocols: Vec<Vec<u8>>) -> Result<rustls::ClientConfig, String> {
        let mut tls = rustls::ClientConfig::builder_with_provider(Arc::new(provider()))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(|e| format!("TLS: {e}"))?
            .dangerous()
            .with_custom_certificate_verifier(self)
            .with_no_client_auth();
        tls.alpn_protocols = protocols;
        Ok(tls)
    }
}

impl ServerCertVerifier for Checker {
    fn verify_server_cert(
        &self,
        certificate: &CertificateDer<'_>,
        _intermediate: &[CertificateDer<'_>],
        _name: &ServerName<'_>,
        _ocsp: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let key = certificate_key(certificate).map_err(|e| self.refuse(e))?;
        (self.verification)(&key).map_err(|e| self.refuse(e))?;
        *self.presented.lock().unwrap_or_else(|e| e.into_inner()) = Some(key);
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _certificate: &CertificateDer<'_>,
        _signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        // (TLS 1.3 seulement : QUIC ne connaît pas TLS 1.2.)
        Err(rustls::Error::General("TLS 1.2 is not used".to_owned()))
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(message, certificate, signature, &self.algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        // La clé du serveur est ed25519 : rien d'autre n'est accepté.
        vec![SignatureScheme::ED25519]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une clé d'essai : une graine fixe, jamais une vraie clé de serveur.
    const SEED: [u8; 32] = [7; 32];

    #[test]
    fn key_in_each_format_gives_same_identity() {
        let raw = Identity::from_bytes(&SEED).unwrap();
        let pkcs8 = pkcs_8_seed(&SEED);
        let from_pkcs_8 = Identity::from_bytes(&pkcs8.0).unwrap();
        assert_eq!(raw.public_key(), from_pkcs_8.public_key());
        // Graine et clé publique (64 octets) ; une clé publique qui ne va pas avec la graine est refusée.
        let mut long = SEED.to_vec();
        long.extend_from_slice(raw.public_key().bytes());
        assert_eq!(Identity::from_bytes(&long).unwrap().public_key(), raw.public_key());
        long[40] ^= 1;
        assert!(Identity::from_bytes(&long).is_err());
        // PKCS#8 v2, celle de ring, en DER et en PEM.
        let v2 = ring::signature::Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new()).unwrap();
        let identity = Identity::from_bytes(v2.as_ref()).unwrap();
        let text = format!("-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n", base64(v2.as_ref()));
        assert_eq!(Identity::from_bytes(text.as_bytes()).unwrap().public_key(), identity.public_key());
        // Deux lancements font deux certificats, mais la même clé : c'est elle que le joueur épingle.
        let still = Identity::from_bytes(&SEED).unwrap();
        assert_eq!(still.public_key(), raw.public_key());
        assert_eq!(certificate_key(&still.certificate).unwrap(), raw.public_key());
    }

    /// Une clé publique qui ne va pas avec la graine est refusée.
    #[test]
    fn shapes_v_1_and_v_2_give_same_key() {
        let expected = Identity::from_bytes(&SEED).unwrap().public_key();
        let mut implicit = vec![0x30, 0x51, 0x02, 0x01, 0x01];
        implicit.extend_from_slice(&PKCS8_ED25519[5..]);
        implicit.extend_from_slice(&SEED);
        implicit.extend_from_slice(&[0x81, 0x21, 0x00]);
        implicit.extend_from_slice(expected.bytes());
        let mut explicit = vec![0x30, 0x53, 0x02, 0x01, 0x01];
        explicit.extend_from_slice(&PKCS8_ED25519[5..]);
        explicit.extend_from_slice(&SEED);
        explicit.extend_from_slice(&[0xa1, 0x23, 0x03, 0x21, 0x00]);
        explicit.extend_from_slice(expected.bytes());
        assert_eq!((implicit.len(), explicit.len()), (83, 85));
        for der in [&implicit, &explicit] {
            assert_eq!(Identity::from_bytes(der).unwrap().public_key(), expected);
            let pem = format!("-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n", base64(der));
            assert_eq!(Identity::from_bytes(pem.as_bytes()).unwrap().public_key(), expected);
            let mut fake = der.clone();
            let n = fake.len();
            fake[n - 1] ^= 1;
            assert!(Identity::from_bytes(&fake).unwrap_err().contains("matching seed"));
        }
    }

    #[test]
    fn unreadable_key_is_refused_without_be_cited() {
        let broken_pem = &b"-----BEGIN PRIVATE KEY-----\nxx\n"[..];
        for bad in [&b"court"[..], &[0x30, 1, 2, 3][..], &[0xab; 33][..], broken_pem] {
            let e = Identity::from_bytes(bad).unwrap_err();
            assert!(!e.contains("ab ab") && !e.contains("171"), "{e}");
        }
        // Une clé d'une autre sorte (ECDSA P-256) n'est pas une clé de serveur.
        let rng = ring::rand::SystemRandom::new();
        let p256 = ring::signature::EcdsaKeyPair::generate_pkcs8(&ring::signature::ECDSA_P256_SHA256_ASN1_SIGNING, &rng)
            .unwrap();
        assert!(Identity::from_bytes(p256.as_ref()).is_err());
        // Debug ne montre que la clé publique.
        let identity = Identity::from_bytes(&SEED).unwrap();
        let text = format!("{identity:?}");
        assert!(text.contains(&identity.public_key().to_string()) && !text.contains("pkcs8"), "{text}");
    }

    #[test]
    fn pinning_compare_key() {
        let identity = Identity::from_bytes(&SEED).unwrap();
        let key = identity.public_key();
        assert_eq!(key.to_string().parse::<PublicKey>(), Ok(key));
        assert_eq!(key.to_string().to_uppercase().parse::<PublicKey>(), Ok(key));
        assert!("12".parse::<PublicKey>().is_err() && "zz".repeat(32).parse::<PublicKey>().is_err());
        let verification = key.pinned();
        assert!(verification(&key).is_ok());
        let mut other = key;
        other.0[31] ^= 0x80;
        assert!(verification(&other).unwrap_err().contains("the server key changed"));
    }

    fn base64(bytes: &[u8]) -> String {
        const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut s = String::new();
        for block in bytes.chunks(3) {
            let n = (u32::from(block[0]) << 16)
                | (u32::from(*block.get(1).unwrap_or(&0)) << 8)
                | u32::from(*block.get(2).unwrap_or(&0));
            for i in 0..4 {
                if i <= block.len() {
                    s.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
                } else {
                    s.push('=');
                }
            }
        }
        s
    }
}
