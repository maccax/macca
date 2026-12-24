//! Le manifeste du contenu : ce que le serveur envoie, ressource par ressource et fichier par fichier, signé par la clé
//! du serveur. Le joueur le vérifie contre la clé qu'il attend avant de lire quoi que ce soit d'autre ; chaque entrée
//! a son empreinte BLAKE3, et un manifeste trop gros est refusé avant toute écriture ([`Limits`]).

use std::collections::{HashMap, HashSet};
use std::fmt;

use ed25519_dalek::{Signature, VerifyingKey};

use crate::keys::KeyId;
use crate::identity::ServerKey;
use crate::object::OVERHEAD;
use macca_resources::stream::{FOLDER, HEAD};
use crate::refusal::{Writer, Reader, Refusal, hex};

/// Le fichier de description d'une ressource, sous l'un de ses deux noms.
fn is_manifest(path: &str) -> bool {
    macca_resources::manifest::MANIFEST_FILES.iter().any(|f| path.eq_ignore_ascii_case(f))
}

/// Sous le dossier `stream/`.
pub(crate) fn is_streamed(path: &str) -> bool {
    path.get(..FOLDER.len()).is_some_and(|start| start.eq_ignore_ascii_case(FOLDER))
}

const MAGIC: [u8; 4] = *b"MCMC";
/// 2 : les adresses de secours (24/12/2026).
const FORMAT: u8 = 2;
const CONTEXT_SIGNATURE: &[u8] = b"Macca envoi 2026-12-09 manifeste du contenu, format 1";
/// La longueur d'un nom de ressource, au plus.
const MAX_NAME: usize = 128;
/// La longueur d'un chemin, au plus.
const MAX_PATH: usize = 512;
/// Les adresses de secours, au plus, et la longueur d'une.
pub const MAX_MIRRORS: usize = 4;
const MAX_MIRROR: usize = 256;

/// Une adresse où se trouvent aussi les objets, rangés comme dans le cache du serveur (`<deux chiffres>/<empreinte>`). En https seulement, sauf dans nos essais ; ni compte ni `?` dedans.
pub fn valid_mirror(url: &str) -> bool {
    let host = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://").filter(|_| cfg!(debug_assertions)));
    host.is_some_and(|h| h.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '['))
        && url.len() <= MAX_MIRROR
        && url.bytes().all(|b| b.is_ascii_graphic())
        && !url.contains(['@', '?', '#', '"', '\\', '<', '>'])
}

/// L'empreinte BLAKE3 d'un objet.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Hash(pub [u8; 32]);

impl Hash {
    pub fn of(bytes: &[u8]) -> Hash {
        Hash(*blake3::hash(bytes).as_bytes())
    }

    pub fn hex(&self) -> String {
        hex(&self.0)
    }
}

impl fmt::Debug for Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Empreinte({}…)", &self.hex()[..16])
    }
}

/// Ce qu'est un fichier envoyé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `manifest.lua`, ou l'ancien `fxmanifest.lua`.
    Manifest,
    /// Un script client ou partagé : une source Luau, compilée chez le joueur.
    Code,
    /// Un fichier de `files { }` ou la page (`ui_page`).
    File,
    /// Un fichier de `stream/` : le jeu le lit, jamais les scripts.
    Stream,
}

impl Kind {
    fn byte(self) -> u8 {
        match self {
            Kind::Manifest => 0,
            Kind::Code => 1,
            Kind::File => 2,
            Kind::Stream => 3,
        }
    }

    fn from(o: u8) -> Result<Kind, Refusal> {
        match o {
            0 => Ok(Kind::Manifest),
            1 => Ok(Kind::Code),
            2 => Ok(Kind::File),
            3 => Ok(Kind::Stream),
            _ => Err(Refusal::UnknownFormat(macca_locales::text("macca.server.content_kind_file"))),
        }
    }
}

/// Un fichier d'une ressource.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    /// Relatif au dossier de la ressource, séparé par `/`.
    pub path: String,
    pub kind: Kind,
    /// L'empreinte de son objet.
    pub hash: Hash,
    /// Ce que l'objet pèse : ce qui se télécharge et se garde.
    pub object_size: u64,
    /// Sa taille en clair.
    pub size: u64,
    /// La clé de son objet.
    pub key: KeyId,
    /// D'un fichier de `stream/`, ses premiers octets en clair : le jeu l'inscrit sans qu'on l'ouvre. Vide pour les autres.
    pub head: [u8; HEAD],
}

/// Une ressource envoyée.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SentResource {
    pub name: String,
    /// Croissante à chaque changement de ses fichiers.
    pub version: u32,
    pub files: Vec<Input>,
}

/// Les tailles et les nombres au-delà desquels un manifeste est refusé, pour protéger le disque et la mémoire du joueur.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Un fichier, en clair comme en objet.
    pub file: u64,
    /// Une ressource : la somme de ses fichiers.
    pub resource: u64,
    /// Un serveur : la somme de toutes ses ressources.
    pub server: u64,
    pub resources: usize,
    /// Les fichiers d'une ressource.
    pub files: usize,
    /// À part, les fichiers de `stream/` : un seul, puis tous ceux du serveur. Des cartes et des voitures pèsent bien plus que des scripts.
    pub stream_file: u64,
    pub stream: u64,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits { file: 64 << 20, resource: 256 << 20, server: 4 << 30, resources: 4096, files: 16384, stream_file: 256 << 20, stream: 32 << 30 }
    }
}

/// Le manifeste du contenu, en clair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentManifest {
    /// La clé publique du serveur qui l'a signé.
    pub server: [u8; 32],
    pub number: u64,
    /// Où les objets se trouvent aussi, dans l'ordre où les demander.
    pub mirrors: Vec<String>,
    pub resources: Vec<SentResource>,
}

/// Le nom d'une ressource : celui d'un dossier, sans chemin, sans catégorie, sans caractère de contrôle.
pub(crate) fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_NAME
        && !name.starts_with(['.', '['])
        && !name.contains(['/', '\\', ':'])
        && !name.chars().any(char::is_control)
}

/// Un chemin relatif propre : séparé par `/`, sans segment vide, `.` ni `..`, sans `\`, `:` ni caractère de contrôle.
pub(crate) fn valid_path(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= MAX_PATH
        && !path.contains(['\\', ':'])
        && !path.chars().any(char::is_control)
        && path.split('/').all(|s| !s.is_empty() && s != "." && s != "..")
}

impl ContentManifest {
    /// Les octets du manifeste, signés par la clé du serveur.
    pub fn signer(&self, key: &ServerKey) -> Result<Vec<u8>, String> {
        let mut e = Writer::default();
        e.all(&MAGIC);
        e.all(&[FORMAT, 0, 0, 0]);
        e.all(&self.server);
        e.u64(self.number);
        e.u8(self.mirrors.len() as u8);
        for m in &self.mirrors {
            e.text(m)?;
        }
        e.u32(u32::try_from(self.resources.len()).map_err(|_| macca_locales::say("content_many_resources", &[]))?);
        for r in &self.resources {
            e.text(&r.name)?;
            e.u32(r.version);
            e.all(&[0, 0, 0, 0]);
            e.u32(u32::try_from(r.files.len()).map_err(|_| macca_locales::say("content_many_files", &[]))?);
            for f in &r.files {
                e.text(&f.path)?;
                e.u8(f.kind.byte());
                e.all(&f.hash.0);
                e.u64(f.object_size);
                e.u64(f.size);
                e.all(&f.key.0);
                if f.kind == Kind::Stream {
                    e.all(&f.head);
                }
            }
        }
        let mut message = CONTEXT_SIGNATURE.to_vec();
        message.extend_from_slice(&e.bytes);
        let signature = key.signer(&message);
        e.all(&signature);
        Ok(e.bytes)
    }

    /// Vérifie un manifeste reçu : d'abord sa signature par `server` (la clé attendue de ce serveur), puis sa forme,
    /// chaque entrée et les limites. Rien d'autre ne se lit avant.
    pub fn verify(bytes: &[u8], server: &[u8; 32], limits: &Limits) -> Result<CheckedManifest, Refusal> {
        if bytes.len() < 4 + 4 + 32 + 8 + 4 + 64 {
            return Err(Refusal::Malformed(macca_locales::say("content_manifest_size", &[&bytes.len()])));
        }
        let (body, signature) = bytes.split_at(bytes.len() - 64);
        let key = VerifyingKey::from_bytes(server).map_err(|_| Refusal::SignatureFake)?;
        let mut signature_bytes = [0u8; 64];
        signature_bytes.copy_from_slice(signature);
        let mut message = CONTEXT_SIGNATURE.to_vec();
        message.extend_from_slice(body);
        key.verify_strict(&message, &Signature::from_bytes(&signature_bytes)).map_err(|_| Refusal::SignatureFake)?;

        let mut l = Reader::new(body);
        if l.array::<4>()? != MAGIC {
            return Err(Refusal::Malformed(macca_locales::say("content_not_manifest", &[])));
        }
        let header = l.array::<4>()?;
        if header[0] != FORMAT || header[1..] != [0, 0, 0] {
            return Err(Refusal::UnknownFormat(macca_locales::text("macca.server.content_kind_manifest")));
        }
        if &l.array::<32>()? != server {
            return Err(Refusal::ServerOther);
        }
        let number = l.u64()?;
        let mut mirrors = Vec::new();
        for _ in 0..l.u8()? {
            mirrors.push(l.text(MAX_MIRROR)?.to_owned());
        }
        if mirrors.len() > MAX_MIRRORS || !mirrors.iter().all(|m| valid_mirror(m)) {
            return Err(Refusal::Malformed(macca_locales::say("content_mirror", &[])));
        }
        let n = l.u32()? as usize;
        if n > limits.resources {
            return Err(Refusal::BigTooMany(macca_locales::say("content_resources_over", &[&n, &limits.resources])));
        }
        let (mut resources, mut names, mut total, mut streamed) = (Vec::with_capacity(n), HashSet::new(), 0u64, 0u64);
        for _ in 0..n {
            let name = l.text(MAX_NAME)?.to_owned();
            if !valid_name(&name) {
                return Err(Refusal::RefusePath(macca_locales::say("content_resource_name", &[&name.escape_debug()])));
            }
            if !names.insert(name.to_lowercase()) {
                return Err(Refusal::Malformed(macca_locales::say("content_resource_twice", &[&name])));
            }
            let version = l.u32()?;
            let origin = l.array::<4>()?;
            if origin[0] != 0 {
                return Err(Refusal::UnknownFormat(macca_locales::text("macca.server.content_kind_package")));
            }
            if origin[1..] != [0, 0, 0] {
                return Err(Refusal::UnknownFormat(macca_locales::text("macca.server.content_kind_resource")));
            }
            let m = l.u32()? as usize;
            if m > limits.files {
                return Err(Refusal::BigTooMany(macca_locales::say("content_files_over", &[&name, &m, &limits.files])));
            }
            let (mut files, mut paths, mut sum) = (Vec::with_capacity(m), HashSet::new(), 0u64);
            for _ in 0..m {
                let path = l.text(MAX_PATH)?.to_owned();
                if !valid_path(&path) {
                    return Err(Refusal::RefusePath(format!("{name}/{}", path.escape_debug())));
                }
                if !paths.insert(path.to_lowercase()) {
                    return Err(Refusal::Malformed(format!("{name}/{path} en double")));
                }
                let kind = Kind::from(l.u8()?)?;
                let hash = Hash(l.array::<32>()?);
                let (object_size, size) = (l.u64()?, l.u64()?);
                let key = KeyId(l.array::<16>()?);
                let head = if kind == Kind::Stream { l.array::<HEAD>()? } else { [0; HEAD] };
                if hash.0 == [0; 32] {
                    return Err(Refusal::WithoutHash { resource: name.clone(), path });
                }
                if (kind == Kind::Manifest) != is_manifest(&path) || kind == Kind::Stream && !is_streamed(&path) {
                    return Err(Refusal::Malformed(format!("{name}/{path} : genre {kind:?}")));
                }
                let most = if kind == Kind::Stream { limits.stream_file } else { limits.file };
                if size > most || object_size > most.saturating_add(OVERHEAD) {
                    return Err(Refusal::BigTooMany(macca_locales::say("content_file_over", &[&name, &path, &size, &most])));
                }
                if object_size < OVERHEAD {
                    return Err(Refusal::Malformed(macca_locales::say("content_file_object", &[&name, &path, &object_size])));
                }
                let part = if kind == Kind::Stream { &mut streamed } else { &mut sum };
                *part = part.saturating_add(size.max(object_size));
                files.push(Input { path, kind, hash, object_size, size, key, head });
            }
            if !files.iter().any(|f| f.kind == Kind::Manifest) {
                return Err(Refusal::Malformed(format!("{name} : manifest.lua absent")));
            }
            if sum > limits.resource {
                return Err(Refusal::BigTooMany(macca_locales::say("content_resource_over", &[&name, &sum, &limits.resource])));
            }
            total = total.saturating_add(sum);
            for (sum, most) in [(total, limits.server), (streamed, limits.stream)] {
                if sum > most {
                    return Err(Refusal::BigTooMany(macca_locales::say("content_server_over", &[&most])));
                }
            }
            resources.push(SentResource { name, version, files });
        }
        l.finished()?;
        let content = ContentManifest { server: *server, number, mirrors, resources };
        let mut per_hash = HashMap::new();
        for (i, r) in content.resources.iter().enumerate() {
            for (j, f) in r.files.iter().enumerate() {
                per_hash.entry(f.hash).or_insert((i, j));
            }
        }
        Ok(CheckedManifest { content, per_hash })
    }
}

/// Un manifeste dont la signature, la forme et les limites sont vérifiées : seul [`ContentManifest::verify`] en
/// fait un.
#[derive(Clone, Debug)]
pub struct CheckedManifest {
    content: ContentManifest,
    per_hash: HashMap<Hash, (usize, usize)>,
}

impl std::ops::Deref for CheckedManifest {
    type Target = ContentManifest;

    fn deref(&self) -> &ContentManifest {
        &self.content
    }
}

impl CheckedManifest {
    /// La ressource et l'entrée qui portent cette empreinte (la première, si deux fichiers ont le même objet).
    pub fn input(&self, hash: &Hash) -> Option<(&SentResource, &Input)> {
        let &(i, j) = self.per_hash.get(hash)?;
        let r = &self.content.resources[i];
        Some((r, &r.files[j]))
    }

    /// Les objets du manifeste, chacun une fois.
    pub fn hashes(&self) -> impl Iterator<Item = &Hash> {
        self.per_hash.keys()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn input(path: &str, kind: Kind, byte: u8) -> Input {
        Input { path: path.to_owned(), kind, hash: Hash([byte; 32]), object_size: 100, size: 50, key: KeyId([1; 16]), head: if kind == Kind::Stream { [byte; HEAD] } else { [0; HEAD] } }
    }

    fn example(key: &ServerKey) -> ContentManifest {
        ContentManifest {
            server: key.public(),
            number: 7,
            mirrors: vec!["https://fichiers.exemple.fr/macca".to_owned()],
            resources: vec![SentResource {
                name: "sp-a".to_owned(),
                version: 2,
                files: vec![input("fxmanifest.lua", Kind::Manifest, 1), input("client/cl_main.lua", Kind::Code, 2)],
            }],
        }
    }

    #[test]
    fn checked_then_sign() {
        let key = ServerKey::from_seed(&[9; 32]);
        let m = example(&key);
        let bytes = m.signer(&key).unwrap();
        let v = ContentManifest::verify(&bytes, &key.public(), &Limits::default()).unwrap();
        assert_eq!(*v, m);
        let (r, e) = v.input(&Hash([2; 32])).unwrap();
        assert_eq!((r.name.as_str(), e.path.as_str()), ("sp-a", "client/cl_main.lua"));
        assert_eq!(v.hashes().count(), 2);
    }

    /// Une adresse où envoyer les joueurs : la forme d'abord, chez celui qui signe comme chez celui qui lit.
    #[test]
    fn a_mirror_is_a_plain_https_address() {
        for good in ["https://fichiers.exemple.fr", "https://a.b/c/d-e_f~1", "https://[2001:db8::1]:8443/x"] {
            assert!(valid_mirror(good), "{good}");
        }
        for bad in ["", "ftp://a.b", "https://", "https:///x", "https://moi:secret@a.b", "https://a.b/?q=1", "https://a.b/#x", "https://a.b/un deux", "https://é.fr", "file:///C:/x"] {
            assert!(!valid_mirror(bad), "{bad}");
        }
        let key = ServerKey::from_seed(&[9; 32]);
        for mirrors in [vec!["ftp://a.b".to_owned()], vec!["https://a.b".to_owned(); MAX_MIRRORS + 1]] {
            let m = ContentManifest { mirrors, ..example(&key) };
            assert!(matches!(ContentManifest::verify(&m.signer(&key).unwrap(), &key.public(), &Limits::default()), Err(Refusal::Malformed(_))));
        }
    }

    /// Un fichier du jeu voyage avec son début, à sa place seulement ; ce qu'il pèse ne prend rien aux scripts.
    #[test]
    fn a_streamed_file_carries_its_head() {
        let key = ServerKey::from_seed(&[9; 32]);
        let read = |change: &dyn Fn(&mut Input), limits: &Limits| {
            let mut m = example(&key);
            let mut one = input("stream/coffre.zdr", Kind::Stream, 7);
            change(&mut one);
            m.resources[0].files.push(one);
            m.resources[0].files.push(input("client/apres.lua", Kind::Code, 3));
            ContentManifest::verify(&m.signer(&key).unwrap(), &key.public(), limits).map(|v| (*v == m, v.resources[0].files[2].head))
        };
        let l = Limits::default();
        assert_eq!(read(&|_| {}, &l), Ok((true, [7; HEAD])));
        assert!(matches!(read(&|i| i.path = "html/coffre.zdr".to_owned(), &l), Err(Refusal::Malformed(_))));
        assert_eq!(read(&|i| i.size = 200 << 20, &l), Ok((true, [7; HEAD])), "plus gros qu'un fichier ordinaire");
        assert!(matches!(read(&|i| i.size = 300 << 20, &l), Err(Refusal::BigTooMany(_))));
        assert_eq!(read(&|_| {}, &Limits { server: 300, ..l.clone() }), Ok((true, [7; HEAD])));
        assert!(matches!(read(&|_| {}, &Limits { stream: 99, ..l.clone() }), Err(Refusal::BigTooMany(_))));
    }

    #[test]
    fn signature_fake_is_refused() {
        let key = ServerKey::from_seed(&[9; 32]);
        let bytes = example(&key).signer(&key).unwrap();
        let limits = Limits::default();
        // Chaque octet changé, signature comprise : refusé, et rien n'est lu avant la signature.
        for i in 0..bytes.len() {
            let mut wrong = bytes.clone();
            wrong[i] ^= 1;
            assert_eq!(ContentManifest::verify(&wrong, &key.public(), &limits).unwrap_err(), Refusal::SignatureFake, "octet {i}");
        }
        // Signé par un autre serveur que celui attendu.
        let other = ServerKey::from_seed(&[8; 32]);
        let signed_by_other = example(&other).signer(&other).unwrap();
        assert_eq!(ContentManifest::verify(&signed_by_other, &key.public(), &limits).unwrap_err(), Refusal::SignatureFake);
        // Bien signé, mais qui se dit d'un autre serveur.
        let mut liar = example(&key);
        liar.server = other.public();
        let bytes = liar.signer(&key).unwrap();
        assert_eq!(ContentManifest::verify(&bytes, &key.public(), &limits).unwrap_err(), Refusal::ServerOther);
    }

    #[test]
    fn input_without_hash_is_refused_same_signed() {
        let key = ServerKey::from_seed(&[9; 32]);
        let mut m = example(&key);
        m.resources[0].files[1].hash = Hash([0; 32]);
        let bytes = m.signer(&key).unwrap();
        let refusal = ContentManifest::verify(&bytes, &key.public(), &Limits::default()).unwrap_err();
        assert_eq!(refusal, Refusal::WithoutHash { resource: "sp-a".into(), path: "client/cl_main.lua".into() });
    }

    #[test]
    fn paths_names_and_limits() {
        let key = ServerKey::from_seed(&[9; 32]);
        let test = |change: &dyn Fn(&mut ContentManifest), limits: &Limits| {
            let mut m = example(&key);
            change(&mut m);
            ContentManifest::verify(&m.signer(&key).unwrap(), &key.public(), limits)
        };
        let l = Limits::default();
        for path in ["../x.lua", "a/../../x.lua", "/x.lua", "C:/x.lua", "a\\b.lua", "a//b.lua", "./a.lua", "a/\n.lua"] {
            let r = test(&|m: &mut ContentManifest| m.resources[0].files[1].path = path.to_owned(), &l);
            assert!(matches!(r, Err(Refusal::RefusePath(_))), "{path} : {r:?}");
        }
        for name in ["", "[core]", ".cache", "a/b", "a:b"] {
            let r = test(&|m: &mut ContentManifest| m.resources[0].name = name.to_owned(), &l);
            assert!(matches!(r, Err(Refusal::RefusePath(_))), "{name} : {r:?}");
        }
        let double = |m: &mut ContentManifest| m.resources[0].files[1].path = "FXManifest.lua".to_owned();
        assert!(matches!(test(&double, &l), Err(Refusal::Malformed(_))));
        let without_manifest = |m: &mut ContentManifest| {
            m.resources[0].files.remove(0);
        };
        assert!(matches!(test(&without_manifest, &l), Err(Refusal::Malformed(_))));
        let new_name = |m: &mut ContentManifest| m.resources[0].files[0].path = "manifest.lua".to_owned();
        assert!(test(&new_name, &l).is_ok());
        let manifest_as_code = |m: &mut ContentManifest| m.resources[0].files[1].path = "manifest.lua".to_owned();
        assert!(matches!(test(&manifest_as_code, &l), Err(Refusal::Malformed(_))));
        let small = Limits { file: 40, ..Limits::default() };
        assert!(matches!(test(&|_: &mut ContentManifest| {}, &small), Err(Refusal::BigTooMany(_))));
        let resource_petite = Limits { resource: 150, ..Limits::default() };
        assert!(matches!(test(&|_: &mut ContentManifest| {}, &resource_petite), Err(Refusal::BigTooMany(_))));
        let server_small = Limits { server: 150, ..Limits::default() };
        assert!(matches!(test(&|_: &mut ContentManifest| {}, &server_small), Err(Refusal::BigTooMany(_))));
        assert!(test(&|_: &mut ContentManifest| {}, &l).is_ok());
    }
}
