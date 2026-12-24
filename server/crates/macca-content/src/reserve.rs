//! Le côté joueur : la réserve, les objets reçus des serveurs, gardés chiffrés sur le disque et rangés par serveur
//! (`%LOCALAPPDATA%\macca\objets\<serveur>\…`). Une connexion vérifie le manifeste, ne demande que ce qui manque,
//! vérifie chaque objet reçu, puis lit en mémoire ([`Reserve::source`]) en revérifiant chaque objet à sa lecture.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use macca_resources::source::{Plain, Files};
use macca_resources::stream::StreamFile;

use crate::keys::Keyring;
use crate::content::{Hash, Kind, Limits, ContentManifest, CheckedManifest};
use crate::identity::public_hash;
use crate::object;
use crate::refusal::Refusal;

/// Ce qui manque à la réserve pour un manifeste.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Missing {
    /// Dans l'ordre du manifeste (les manifestes et les scripts d'une ressource avant la suivante), chacune une fois.
    pub hashes: Vec<Hash>,
    /// Ce qu'elles pèsent : ce qui reste à télécharger.
    pub bytes: u64,
}

/// La réserve du joueur.
#[derive(Clone, Debug)]
pub struct Reserve {
    root: PathBuf,
    limits: Limits,
    /// Les objets que cette réserve a vérifiés ou reçus, avec la taille et la date de leur fichier alors (rien pour un
    /// reçu : prises à la liste suivante) : un fichier inchangé n'est pas relu.
    verifies: Arc<Mutex<HashMap<PathBuf, Option<(u64, SystemTime)>>>>,
}

/// La taille et la date de chaque objet d'un rangement, lues en listant ses dossiers : une demande au système par
/// dossier, pas par objet (sous Windows, la liste d'un dossier donne les deux sans ouvrir les fichiers).
fn signatures(storage: &Path) -> HashMap<PathBuf, (u64, SystemTime)> {
    let mut s = HashMap::new();
    for d in std::fs::read_dir(storage).into_iter().flatten().flatten() {
        for f in std::fs::read_dir(d.path()).into_iter().flatten().flatten() {
            if let Ok(m) = f.metadata()
                && m.is_file()
                && let Ok(date) = m.modified()
            {
                s.insert(f.path(), (m.len(), date));
            }
        }
    }
    s
}

/// Relit un objet de la réserve et le vérifie (sa taille et son empreinte, celles du manifeste) ; s'il est bon, rend la
/// taille et la date de son fichier, lues sur le fichier ouvert pour la lecture (sans autre demande au système).
fn reread(path: &Path, size: u64, hash: &Hash) -> Option<(u64, SystemTime)> {
    use std::io::Read;
    let mut file = std::fs::File::open(path).ok()?;
    let m = file.metadata().ok()?;
    if m.len() != size {
        return None;
    }
    let signature = (m.len(), m.modified().ok()?);
    // Lu à sa taille, puis la fin vérifiée : les demandes au système de `std::fs::read`, pas plus (`read_to_end`
    // redemande la taille et la position du fichier).
    let mut bytes = vec![0; usize::try_from(size).ok()?];
    file.read_exact(&mut bytes).ok()?;
    if file.read(&mut [0; 1]).ok()? != 0 {
        return None;
    }
    (Hash::of(&bytes) == *hash).then_some(signature)
}

impl Reserve {
    /// Le dossier de la réserve du joueur : `%LOCALAPPDATA%\macca\objects`.
    pub fn player_folder() -> Option<PathBuf> {
        let home = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("macca");
        crate::rename_old_folder(&home.join("objets"), &home.join("objects"));
        Some(home.join("objects"))
    }

    /// La réserve rangée dans `root` (les essais en donnent une à eux), avec ces limites.
    pub fn open(root: &Path, limits: Limits) -> Reserve {
        Reserve { root: root.to_path_buf(), limits, verifies: Arc::default() }
    }

    pub fn limits(&self) -> &Limits {
        &self.limits
    }

    /// Le manifeste reçu, vérifié contre la clé attendue de ce serveur et contre les limites de la réserve.
    pub fn verify(&self, manifest: &[u8], server: &[u8; 32]) -> Result<CheckedManifest, Refusal> {
        ContentManifest::verify(manifest, server, &self.limits)
    }

    fn storage(&self, server: &[u8; 32]) -> PathBuf {
        self.root.join(public_hash(server))
    }

    fn path(storage: &Path, hash: &Hash) -> PathBuf {
        let h = hash.hex();
        storage.join(&h[..2]).join(h)
    }

    /// Les objets du manifeste que la réserve n'a pas, ou plus (absents, ou abîmés : leur empreinte est revérifiée).
    pub fn missing(&self, m: &CheckedManifest) -> Missing {
        let storage = self.storage(&m.server);
        let mut missing = Missing::default();
        let mut seen = HashSet::new();
        let mut verifies = self.verifies.lock().unwrap_or_else(|e| e.into_inner());
        // La liste des dossiers, seulement si cette réserve a déjà vérifié ou reçu des objets : une neuve relit tout.
        let on_disk = (!verifies.is_empty()).then(|| signatures(&storage));
        for r in &m.resources {
            for f in &r.files {
                if !seen.insert(f.hash) {
                    continue;
                }
                let path = Self::path(&storage, &f.hash);
                let list = on_disk.as_ref().map(|s| s.get(&path).copied());
                let present = match (list, verifies.get(&path).copied()) {
                    // Vérifié ou reçu par cette réserve, et son fichier n'a pas changé : présent sans relecture. Un
                    // objet abîmé sans que son fichier change est trouvé à sa lecture.
                    (Some(Some(l)), Some(c)) if c.is_none_or(|c| c == l) && l.0 == f.object_size => {
                        verifies.insert(path, Some(l));
                        true
                    }
                    // Pas dans la liste : absent.
                    (Some(None), _) => {
                        verifies.remove(&path);
                        false
                    }
                    _ => match reread(&path, f.object_size, &f.hash) {
                        Some(signature) => {
                            verifies.insert(path, Some(signature));
                            true
                        }
                        None => {
                            verifies.remove(&path);
                            false
                        }
                    },
                };
                if !present {
                    missing.hashes.push(f.hash);
                    missing.bytes += f.object_size;
                }
            }
        }
        missing
    }

    /// Un objet reçu pour l'empreinte `expected` : refusé s'il n'est pas au manifeste, si son empreinte, sa taille ou
    /// son en-tête ne sont pas ceux du manifeste ; sinon gardé tel quel (chiffré).
    pub fn receive(&self, m: &CheckedManifest, expected: &Hash, object: &[u8]) -> Result<(), Refusal> {
        let (_, input) = m.input(expected).ok_or(Refusal::OutsideManifest)?;
        if object.len() as u64 != input.object_size {
            return Err(Refusal::InconsistentObject(macca_locales::say("content_other_size", &[&object.len(), &input.object_size])));
        }
        if Hash::of(object) != *expected {
            return Err(Refusal::FakeHash);
        }
        let header = object::header(object)?;
        if header.key != input.key.0 || header.size != input.size {
            return Err(Refusal::InconsistentObject(macca_locales::say("content_key_or_size", &[&input.path])));
        }
        let path = Self::path(&self.storage(&m.server), expected);
        let disk = |e: std::io::Error| Refusal::Disk(format!("{} : {e}", path.display()));
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d).map_err(disk)?;
        }
        // Écrit à côté, sous un nom à lui (deux réceptions du même objet ne s'écrivent pas l'une dans l'autre), puis
        // renommé : un objet à moitié écrit ne prend jamais la place d'un bon.
        static RECEPTIONS: AtomicU64 = AtomicU64::new(0);
        let mut temporary = path.clone().into_os_string();
        temporary.push(format!(".{}-{}.part", std::process::id(), RECEPTIONS.fetch_add(1, Ordering::Relaxed)));
        let temporary = PathBuf::from(temporary);
        std::fs::write(&temporary, object).map_err(disk)?;
        std::fs::rename(&temporary, &path).map_err(|e| {
            let _ = std::fs::remove_file(&temporary);
            disk(e)
        })?;
        // Vérifié avant d'être écrit : le manifeste suivant ne le relira pas (il prend sa taille et sa date à la liste
        // de son dossier), puis tant que son fichier ne change pas.
        self.verifies.lock().unwrap_or_else(|e| e.into_inner()).insert(path, None);
        Ok(())
    }

    /// Retire du rangement de ce serveur ce que son manifeste ne cite plus, une fois tout reçu, jamais pendant qu'une
    /// source plus ancienne sert. Rend le nombre de fichiers retirés.
    pub fn cleanup(&self, m: &CheckedManifest) -> usize {
        let cites: HashSet<String> = m.hashes().map(Hash::hex).collect();
        let mut removed = 0;
        for d in std::fs::read_dir(self.storage(&m.server)).into_iter().flatten().flatten() {
            for f in std::fs::read_dir(d.path()).into_iter().flatten().flatten() {
                let name = f.file_name().to_string_lossy().into_owned();
                if !cites.contains(&name) && f.path().is_file() && std::fs::remove_file(f.path()).is_ok() {
                    removed += 1;
                }
            }
        }
        removed
    }

    /// La source en mémoire de ce manifeste, avec le trousseau de la session : chaque clé dont un objet a besoin doit y
    /// être, sauf celles de `stream/`, qui viennent avec l'accueil ([`Files::unlock`]).
    pub fn source(&self, m: CheckedManifest, keyring: Keyring) -> Result<SourceMemory, Refusal> {
        let mut index = HashMap::new();
        for (i, r) in m.resources.iter().enumerate() {
            for (j, f) in r.files.iter().enumerate() {
                if f.kind == Kind::Stream {
                    continue;
                }
                if keyring.key(&f.key).is_none() {
                    return Err(Refusal::MissingKey);
                }
                index.insert((r.name.clone(), f.path.to_lowercase()), (i, j));
            }
        }
        Ok(SourceMemory { storage: self.storage(&m.server), manifest: m, keyring, stream_keys: Mutex::default(), index, limits: self.limits.clone() })
    }
}

/// Les fichiers d'un serveur, lus dans la réserve et déchiffrés en mémoire seulement : ce que la couche des ressources
/// du joueur lit (`macca_resources::source::Files`).
pub struct SourceMemory {
    storage: PathBuf,
    manifest: CheckedManifest,
    keyring: Keyring,
    /// Vide jusqu'à l'accueil.
    stream_keys: Mutex<Keyring>,
    /// (ressource, chemin en minuscules) → (rang de la ressource, rang du fichier).
    index: HashMap<(String, String), (usize, usize)>,
    limits: Limits,
}

impl SourceMemory {
    pub fn manifest(&self) -> &CheckedManifest {
        &self.manifest
    }
}

impl Files for SourceMemory {
    fn resources(&self) -> Vec<String> {
        self.manifest.resources.iter().map(|r| r.name.clone()).collect()
    }

    fn paths(&self, resource: &str) -> Vec<String> {
        let r = self.manifest.resources.iter().find(|r| r.name == resource);
        r.map(|r| r.files.iter().filter(|f| f.kind != Kind::Stream).map(|f| f.path.clone()).collect()).unwrap_or_default()
    }

    fn read(&self, resource: &str, path: &str) -> Result<Option<Plain>, String> {
        let Some(&(i, j)) = self.index.get(&(resource.to_owned(), path.to_lowercase())) else { return Ok(None) };
        let input = &self.manifest.resources[i].files[j];
        let file = Reserve::path(&self.storage, &input.hash);
        let object = std::fs::read(&file).map_err(|e| macca_locales::say("content_missing", &[&input.path, &e]))?;
        if object.len() as u64 != input.object_size || Hash::of(&object) != input.hash {
            return Err(format!("{} : {}", input.path, Refusal::FakeHash));
        }
        let plain = object::open(&object, &self.keyring, self.limits.file).map_err(|e| format!("{} : {e}", input.path))?;
        if plain.len() as u64 != input.size {
            return Err(format!("{} : {}", input.path, Refusal::Decompression));
        }
        Ok(Some(plain))
    }

    /// Où chacun est rangé, et de quoi l'ouvrir : le pont le fera quand le jeu le demandera. Aucun tant que le serveur n'a pas accueilli le joueur.
    fn stream(&self, resource: &str) -> Vec<StreamFile> {
        let keys = self.stream_keys.lock().unwrap_or_else(|e| e.into_inner());
        let files = self.manifest.resources.iter().filter(|r| r.name == resource).flat_map(|r| &r.files).filter(|f| f.kind == Kind::Stream);
        files
            .filter_map(|f| {
                let key = *keys.key(&f.key)?.bytes();
                Some(StreamFile { path: f.path.clone(), head: f.head, size: f.size, object: Reserve::path(&self.storage, &f.hash), key })
            })
            .collect()
    }

    fn unlock(&self, keys: &[u8]) -> Result<(), String> {
        *self.stream_keys.lock().unwrap_or_else(|e| e.into_inner()) = Keyring::decode(keys).map_err(|e| e.to_string())?;
        Ok(())
    }

    /// La taille en clair d'un fichier, celle du manifeste (sans rien lire).
    fn size(&self, resource: &str, path: &str) -> Option<u64> {
        let &(i, j) = self.index.get(&(resource.to_owned(), path.to_lowercase()))?;
        Some(self.manifest.resources[i].files[j].size)
    }
}
