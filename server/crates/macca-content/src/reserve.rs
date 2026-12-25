//! Le côté joueur : la réserve, les objets reçus des serveurs, gardés chiffrés sur le disque et rangés par serveur
//! (`%LOCALAPPDATA%\macca\objets\<serveur>\…`). Une connexion vérifie le manifeste, ne demande que ce qui manque,
//! vérifie chaque objet reçu, puis lit en mémoire ([`Reserve::source`]) en revérifiant chaque objet à sa lecture.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime};

use macca_resources::source::{Plain, Files};
use macca_resources::stream::StreamFile;

use crate::keys::{KeyId, Keyring};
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

/// Un objet vérifié : la taille et la date de son fichier alors ; rien pour un reçu, prises à la liste suivante.
type Verified = HashMap<PathBuf, Option<(u64, SystemTime)>>;

/// La réserve du joueur.
#[derive(Clone, Debug)]
pub struct Reserve {
    root: PathBuf,
    limits: Limits,
    /// Les objets que cette réserve a vérifiés ou reçus : un fichier inchangé n'est pas relu.
    verifies: Arc<Mutex<Verified>>,
    /// Les rangements dont la mémoire des parties d'avant ([`MEMORY`]) est lue.
    remembered: Arc<Mutex<HashSet<PathBuf>>>,
}

/// Dans le rangement d'un serveur, ce qu'on sait déjà de ses objets : un par ligne, son empreinte, sa taille et la date de son fichier quand il a été vérifié. Un joueur qui revient
/// ne relit pas des Go pour apprendre qu'il a tout. Un fichier abîmé sans changer de date se voit à sa lecture : chaque objet y est vérifié de nouveau.
const MEMORY: &str = "checked.txt";
/// Ce qui suit le nom d'un objet qui descend encore.
const PARTIAL: &str = ".part";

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
        Reserve { root: root.to_path_buf(), limits, verifies: Arc::default(), remembered: Arc::default() }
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

    /// Relit une fois la mémoire de ce rangement.
    fn recall(&self, storage: &Path) {
        if !self.remembered.lock().unwrap_or_else(|e| e.into_inner()).insert(storage.to_path_buf()) {
            return;
        }
        let text = std::fs::read_to_string(storage.join(MEMORY)).unwrap_or_default();
        let mut verifies = self.verifies.lock().unwrap_or_else(|e| e.into_inner());
        for line in text.lines() {
            let mut fields = line.split('\t');
            let known = (|| {
                let hash = fields.next().filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))?;
                let (size, date) = (fields.next()?.parse().ok()?, Duration::from_nanos(fields.next()?.parse().ok()?));
                Some((storage.join(&hash[..2]).join(hash), (size, SystemTime::UNIX_EPOCH.checked_add(date)?)))
            })();
            if let Some((path, signature)) = known {
                verifies.entry(path).or_insert(Some(signature));
            }
        }
    }

    /// Écrit ce qu'on sait des objets de ce manifeste, pour la partie suivante. Sans dommage s'il ne s'écrit pas : ils seront relus.
    pub fn remember(&self, m: &CheckedManifest) {
        let storage = self.storage(&m.server);
        let on_disk = signatures(&storage);
        let mut text = String::new();
        {
            let verifies = self.verifies.lock().unwrap_or_else(|e| e.into_inner());
            for hash in m.hashes().collect::<BTreeSet<_>>() {
                let path = Self::path(&storage, hash);
                let (Some(known), Some(now)) = (verifies.get(&path), on_disk.get(&path)) else { continue };
                if known.is_none_or(|k| k == *now)
                    && let Ok(date) = now.1.duration_since(SystemTime::UNIX_EPOCH)
                {
                    text.push_str(&format!("{}\t{}\t{}\n", hash.hex(), now.0, date.as_nanos()));
                }
            }
        }
        let new = storage.join(format!("{MEMORY}.{}.part", std::process::id()));
        if std::fs::write(&new, text).and_then(|()| std::fs::rename(&new, storage.join(MEMORY))).is_err() {
            let _ = std::fs::remove_file(&new);
        }
    }

    /// Les objets du manifeste que la réserve n'a pas, ou plus (absents, ou abîmés : l'empreinte d'un fichier inconnu, ou changé, est revérifiée).
    pub fn missing(&self, m: &CheckedManifest) -> Missing {
        let storage = self.storage(&m.server);
        self.recall(&storage);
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

    /// Où s'écrit un objet qui descend par morceaux, à côté de sa place : une coupure laisse ce qui est arrivé, et la suite se demande de là. Entier, il se rend par
    /// [`Reserve::accept`]. Un reste que plus rien ne cite part au ménage.
    pub fn partial(&self, m: &CheckedManifest, expected: &Hash) -> Result<PathBuf, Refusal> {
        let mut path = Self::path(&self.storage(&m.server), expected).into_os_string();
        path.push(PARTIAL);
        let path = PathBuf::from(path);
        let folder = path.parent().unwrap_or(&path);
        std::fs::create_dir_all(folder).map_err(|e| Refusal::Disk(format!("{} : {e}", folder.display())))?;
        Ok(path)
    }

    /// L'objet que [`Reserve::partial`] a reçu en entier : vérifié comme ceux de [`Reserve::receive`], sans le tenir en mémoire, puis gardé. Refusé, il s'efface : la suite
    /// repart de zéro.
    pub fn accept(&self, m: &CheckedManifest, expected: &Hash) -> Result<(), Refusal> {
        let (_, input) = m.input(expected).ok_or(Refusal::OutsideManifest)?;
        let (from, path) = (self.partial(m, expected)?, Self::path(&self.storage(&m.server), expected));
        let disk = |e: std::io::Error| Refusal::Disk(format!("{} : {e}", from.display()));
        let checked = (|| {
            let mut file = std::fs::File::open(&from).map_err(disk)?;
            let size = file.metadata().map_err(disk)?.len();
            if size != input.object_size {
                return Err(Refusal::InconsistentObject(macca_locales::say("content_other_size", &[&size, &input.object_size])));
            }
            let mut start = vec![0; usize::try_from(size).unwrap_or(usize::MAX).min(macca_sealed::HEADER)];
            std::io::Read::read_exact(&mut file, &mut start).map_err(disk)?;
            let mut hash = blake3::Hasher::new();
            hash.update(&start);
            hash.update_reader(&mut file).map_err(disk)?;
            if hash.finalize().as_bytes() != &expected.0 {
                return Err(Refusal::FakeHash);
            }
            let header = object::header(&start)?;
            if header.key != input.key.0 || header.size != input.size {
                return Err(Refusal::InconsistentObject(macca_locales::say("content_key_or_size", &[&input.path])));
            }
            Ok(())
        })();
        if let Err(refusal) = checked {
            let _ = std::fs::remove_file(&from);
            return Err(refusal);
        }
        // Un antivirus relit un gros fichier dès qu'il est écrit : Windows refuse de le renommer pendant ce temps.
        let mut tries = 0;
        while let Err(e) = std::fs::rename(&from, &path) {
            tries += 1;
            if tries > 20 {
                return Err(disk(e));
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        self.verifies.lock().unwrap_or_else(|e| e.into_inner()).insert(path, None);
        Ok(())
    }

    /// Retire du rangement de ce serveur ce que son manifeste ne cite plus : une fois tout reçu, ou avant de télécharger ; jamais pendant qu'une
    /// source plus ancienne sert. Un objet cité qui descend encore garde son début. Rend le nombre de fichiers retirés.
    pub fn cleanup(&self, m: &CheckedManifest) -> usize {
        let cites: HashSet<String> = m.hashes().map(Hash::hex).collect();
        let mut removed = 0;
        for d in std::fs::read_dir(self.storage(&m.server)).into_iter().flatten().flatten() {
            let coming = |name: &str| name.strip_suffix(PARTIAL).is_some_and(|whole| cites.contains(whole) && !d.path().join(whole).exists());
            for f in std::fs::read_dir(d.path()).into_iter().flatten().flatten() {
                let name = f.file_name().to_string_lossy().into_owned();
                if !cites.contains(&name) && !coming(&name) && f.path().is_file() && std::fs::remove_file(f.path()).is_ok() {
                    removed += 1;
                }
            }
        }
        removed
    }

    /// Un seul programme télécharge à la fois dans le rangement de ce serveur : un second attend ici, puis trouve tout là. Rendu quand ce fichier se ferme, même si le programme tombe.
    pub fn alone(&self, m: &CheckedManifest) -> Result<std::fs::File, Refusal> {
        let storage = self.storage(&m.server);
        let path = storage.join("fetch.lock");
        let disk = |e: std::io::Error| Refusal::Disk(format!("{} : {e}", path.display()));
        std::fs::create_dir_all(&storage).map_err(disk)?;
        let file = std::fs::File::create(&path).map_err(disk)?;
        file.lock().map_err(disk)?;
        Ok(file)
    }

    /// La source en mémoire de ce manifeste, avec les clés déjà reçues. Avant l'acceptation du joueur, ce sont celles de l'écran de chargement ; les autres viennent
    /// avec son accueil ([`Files::unlock`]).
    pub fn source(&self, m: CheckedManifest, keyring: Keyring) -> SourceMemory {
        let mut index = HashMap::new();
        for (i, r) in m.resources.iter().enumerate() {
            for (j, f) in r.files.iter().enumerate().filter(|(_, f)| f.kind != Kind::Stream) {
                index.insert((r.name.clone(), f.path.to_lowercase()), (i, j));
            }
        }
        let cited = m.resources.iter().flat_map(|r| &r.files).map(|f| f.key).collect();
        SourceMemory { storage: self.storage(&m.server), manifest: m, keyring: Mutex::new(keyring), cited, index, limits: self.limits.clone() }
    }
}

/// Les fichiers d'un serveur, lus dans la réserve et déchiffrés en mémoire seulement : ce que la couche des ressources
/// du joueur lit (`macca_resources::source::Files`).
pub struct SourceMemory {
    storage: PathBuf,
    manifest: CheckedManifest,
    keyring: Mutex<Keyring>,
    /// Les clés que cite le manifeste.
    cited: HashSet<KeyId>,
    /// (ressource, chemin en minuscules) → (rang de la ressource, rang du fichier).
    index: HashMap<(String, String), (usize, usize)>,
    limits: Limits,
}

impl SourceMemory {
    pub fn manifest(&self) -> &CheckedManifest {
        &self.manifest
    }

    fn keyring(&self) -> MutexGuard<'_, Keyring> {
        self.keyring.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Chaque fichier a sa clé.
    pub fn is_open(&self) -> bool {
        let keyring = self.keyring();
        self.manifest.resources.iter().flat_map(|r| &r.files).all(|f| keyring.key(&f.key).is_some())
    }
}

impl Files for SourceMemory {
    /// Celles qui se lisent : une ressource sans ses clés n'existe pas encore pour la couche.
    fn resources(&self) -> Vec<String> {
        let keyring = self.keyring();
        let open = |r: &&crate::content::SentResource| r.files.iter().any(|f| f.kind == Kind::Manifest && keyring.key(&f.key).is_some());
        self.manifest.resources.iter().filter(open).map(|r| r.name.clone()).collect()
    }

    fn paths(&self, resource: &str) -> Vec<String> {
        let keyring = self.keyring();
        let r = self.manifest.resources.iter().find(|r| r.name == resource);
        r.map(|r| r.files.iter().filter(|f| f.kind != Kind::Stream && keyring.key(&f.key).is_some()).map(|f| f.path.clone()).collect()).unwrap_or_default()
    }

    fn read(&self, resource: &str, path: &str) -> Result<Option<Plain>, String> {
        let Some(&(i, j)) = self.index.get(&(resource.to_owned(), path.to_lowercase())) else { return Ok(None) };
        let input = &self.manifest.resources[i].files[j];
        let file = Reserve::path(&self.storage, &input.hash);
        let object = std::fs::read(&file).map_err(|e| macca_locales::say("content_missing", &[&input.path, &e]))?;
        if object.len() as u64 != input.object_size || Hash::of(&object) != input.hash {
            return Err(format!("{} : {}", input.path, Refusal::FakeHash));
        }
        let plain = object::open(&object, &self.keyring(), self.limits.file).map_err(|e| format!("{} : {e}", input.path))?;
        if plain.len() as u64 != input.size {
            return Err(format!("{} : {}", input.path, Refusal::Decompression));
        }
        Ok(Some(plain))
    }

    /// Où chacun est rangé, et de quoi l'ouvrir : le pont le fera quand le jeu le demandera. Aucun tant que le serveur n'a pas accueilli le joueur.
    fn stream(&self, resource: &str) -> Vec<StreamFile> {
        let keys = self.keyring();
        let files = self.manifest.resources.iter().filter(|r| r.name == resource).flat_map(|r| &r.files).filter(|f| f.kind == Kind::Stream);
        files
            .filter_map(|f| {
                let key = *keys.key(&f.key)?.bytes();
                Some(StreamFile { path: f.path.clone(), head: f.head, size: f.size, object: Reserve::path(&self.storage, &f.hash), key })
            })
            .collect()
    }

    /// Un morceau des clés de ce manifeste (`Preparation::keys_in_pieces`) ; vrai avec le dernier. Il en manque encore après lui : refusé.
    fn unlock(&self, piece: &[u8]) -> Result<bool, String> {
        let [last @ (0 | 1), keys @ ..] = piece else { return Err(Refusal::Malformed(macca_locales::say("content_not_keys", &[])).to_string()) };
        let more = Keyring::decode(keys).map_err(|e| e.to_string())?;
        self.keyring().join_cited(&more, &self.cited);
        match *last == 1 {
            true if !self.is_open() => Err(Refusal::MissingKey.to_string()),
            last => Ok(last),
        }
    }

    /// La taille en clair d'un fichier, celle du manifeste (sans rien lire).
    fn size(&self, resource: &str, path: &str) -> Option<u64> {
        let &(i, j) = self.index.get(&(resource.to_owned(), path.to_lowercase()))?;
        Some(self.manifest.resources[i].files[j].size)
    }
}
