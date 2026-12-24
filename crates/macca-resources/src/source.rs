//! D'où la couche lit les fichiers des ressources : la mémoire ([`Source::Memory`], le client, qui ne voit que des
//! [`Files`] déchiffrés à la demande) ou un dossier ([`Source::Folder`], le serveur et les essais). Un [`Plain`] lu
//! s'efface dès qu'on le lâche, et seules des sources se compilent ([`code_compile`]) : Luau ne vérifie pas le reste.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::manifest::{Tree, Script};
use crate::stream::StreamFile;

/// La racine des chemins des ressources reçues en mémoire (ce que rend `GetResourcePath` sur le client).
pub const ROOT_MEMORY: &str = "<server>";

/// Les fichiers des ressources d'un côté, tenus en mémoire : ce que le client du multijoueur a reçu du serveur.
pub trait Files: Send + Sync {
    /// Les ressources, par leur nom.
    fn resources(&self) -> Vec<String>;

    /// Les fichiers d'une ressource : leurs chemins relatifs, séparés par `/`, tels que le serveur les a envoyés.
    fn paths(&self, resource: &str) -> Vec<String>;

    /// Le contenu d'un fichier d'une ressource, en clair, en mémoire ; `Ok(None)` s'il n'est pas là. La casse ne
    /// compte pas, comme dans un dossier de Windows.
    fn read(&self, resource: &str, path: &str) -> Result<Option<Plain>, String>;

    /// La taille d'un fichier en clair, si elle se connaît sans le lire ; `None` sinon (la
    /// couche prend alors des blocs de code natif de la taille par défaut).
    fn size(&self, _resource: &str, _path: &str) -> Option<u64> {
        None
    }

    /// Les fichiers de son dossier `stream/`, pour le jeu seul : absents de [`Files::paths`], illisibles pour ses scripts.
    fn stream(&self, _resource: &str) -> Vec<StreamFile> {
        Vec::new()
    }

    /// Un morceau des clés, venues avec l'accueil du serveur ([`crate::transport::KEYS_EVENT`]) ; vrai avec le dernier. Avant, seule la ressource de l'écran de
    /// chargement se lit : les autres sont absentes d'ici.
    fn unlock(&self, _piece: &[u8]) -> Result<bool, String> {
        Ok(true)
    }
}

/// Met des zéros sur `bytes`, et sur la réserve du vecteur au-delà de sa longueur, d'une façon que le compilateur ne
/// retire pas (une écriture dans une mémoire qu'on lâche ensuite serait sinon jugée inutile).
pub fn erase(bytes: &mut Vec<u8>) {
    for o in bytes.iter_mut() {
        // SAFETY: `o` est une référence exclusive vers un octet du vecteur, valide et alignée.
        unsafe { std::ptr::write_volatile(o, 0) };
    }
    for o in bytes.spare_capacity_mut() {
        // SAFETY: une case de la réserve du vecteur, à nous, écrite sans être lue.
        unsafe { std::ptr::write_volatile(o.as_mut_ptr(), 0) };
    }
    std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
}

/// Un contenu en clair : effacé de la mémoire quand on le lâche. Il ne s'écrit jamais (ni `Debug`, ni journal).
pub struct Plain(Vec<u8>);

impl Plain {
    pub fn new(bytes: Vec<u8>) -> Plain {
        Plain(bytes)
    }
}

impl std::ops::Deref for Plain {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.0
    }
}

impl Drop for Plain {
    fn drop(&mut self) {
        erase(&mut self.0);
    }
}

impl fmt::Debug for Plain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Plain({} bytes)", self.0.len())
    }
}

/// Vrai si ces octets sont du code Luau déjà compilé : le test même du chargeur de Luau (celui de mlua). Un tel
/// fichier n'est jamais donné à Luau : seules des sources se compilent.
pub fn code_compile(bytes: &[u8]) -> bool {
    // SAFETY: la fonction ne lit que les deux premiers octets, et seulement s'ils existent (longueur donnée).
    unsafe { mlua::ffi::luaL_isbytecode(bytes.as_ptr().cast(), bytes.len()) }
}

/// D'où viennent les fichiers des ressources d'un côté.
#[derive(Clone)]
pub enum Source {
    /// Un dossier du disque : le serveur (`data\resources`) et les essais.
    Folder(PathBuf),
    /// Les fichiers reçus du serveur, en mémoire : le client du multijoueur.
    Memory(Arc<dyn Files>),
}

impl Default for Source {
    fn default() -> Source {
        Source::Folder(PathBuf::new())
    }
}

impl fmt::Debug for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Source::Folder(d) => write!(f, "Dossier({})", d.display()),
            Source::Memory(_) => f.write_str("Memoire"),
        }
    }
}

impl PartialEq for Source {
    fn eq(&self, other: &Source) -> bool {
        match (self, other) {
            (Source::Folder(a), Source::Folder(b)) => a == b,
            (Source::Memory(a), Source::Memory(b)) => std::ptr::addr_eq(Arc::as_ptr(a), Arc::as_ptr(b)),
            _ => false,
        }
    }
}

impl Eq for Source {}

/// Vrai si `file` (qui peut ne pas exister encore) est bien sous `folder`, liens suivis.
pub(crate) fn under_folder(folder: &Path, file: &Path) -> bool {
    let Ok(root) = folder.canonicalize() else { return false };
    let mut existant = file.to_path_buf();
    while !existant.exists() {
        if !existant.pop() {
            return false;
        }
    }
    existant.canonicalize().is_ok_and(|e| e.starts_with(&root))
}

/// Ce fichier, quelles que soient ses majuscules : Windows ne les distingue pas, Linux si, et une ressource écrite sous l'un doit marcher sous l'autre.
fn named(folder: &Path, relative: &str) -> Option<PathBuf> {
    let exact = folder.join(relative);
    if cfg!(windows) || exact.is_file() {
        return Some(exact);
    }
    relative.split('/').try_fold(folder.to_path_buf(), |at, part| {
        let low = part.to_lowercase();
        std::fs::read_dir(at).ok()?.flatten().find(|e| e.file_name().to_string_lossy().to_lowercase() == low).map(|e| e.path())
    })
}

impl Source {
    /// Ce qu'une ressource reçue donne au jeu ([`Files::stream`]).
    pub fn stream(&self, resource: &str) -> Vec<StreamFile> {
        match self {
            Source::Folder(_) => Vec::new(),
            Source::Memory(files) => files.stream(resource),
        }
    }

    pub fn in_memory(&self) -> bool {
        matches!(self, Source::Memory(_))
    }

    /// Le fichier `relative` (déjà ramené à une forme sûre) de la ressource `resource`, rangée dans `folder` ; au plus
    /// `max` octets. `Ok(None)` : il n'existe pas, ou il sort du dossier de la ressource.
    pub fn read(&self, resource: &str, folder: &Path, relative: &str, max: u64) -> Result<Option<Plain>, String> {
        let read = match self {
            Source::Folder(_) => {
                let Some(complete) = named(folder, relative) else { return Ok(None) };
                if !complete.is_file() || !under_folder(folder, &complete) {
                    return Ok(None);
                }
                if std::fs::metadata(&complete).is_ok_and(|d| d.len() > max) {
                    return Err(format!("'{relative}' exceeds {} MiB", max >> 20));
                }
                std::fs::read(&complete).ok().map(Plain::new)
            }
            Source::Memory(files) => files.read(resource, relative)?,
        };
        match read {
            Some(c) if c.len() as u64 > max => Err(format!("'{relative}' exceeds {} MiB", max >> 20)),
            read => Ok(read),
        }
    }

    /// La taille d'un script d'une liste du manifeste, sans le lire (`None` : inconnue).
    pub(crate) fn script_size(&self, script: &Script) -> Option<u64> {
        match self {
            Source::Folder(_) => std::fs::metadata(&script.path).ok().map(|m| m.len()),
            Source::Memory(files) => {
                let (resource, relative) = script.name.split_once('/')?;
                files.size(resource, relative)
            }
        }
    }

    /// Le code d'un script d'une liste du manifeste (`resource/path` pour son nom).
    pub(crate) fn read_script(&self, script: &Script) -> Result<Plain, String> {
        match self {
            Source::Folder(_) => std::fs::read(&script.path).map(Plain::new).map_err(|e| e.to_string()),
            Source::Memory(files) => {
                let (resource, relative) =
                    script.name.split_once('/').ok_or_else(|| format!("'{}': not a resource file", script.name))?;
                files.read(resource, relative)?.ok_or_else(|| "not received from the server".to_owned())
            }
        }
    }
}

/// Les fichiers reçus en mémoire, vus comme des dossiers : pour les jokers du manifeste (`*`, `**`), avec la casse
/// de Windows (sans en tenir compte).
pub(crate) struct TreeMemory {
    root: PathBuf,
    /// Par ressource (en minuscules) : ses fichiers (chemins en minuscules), et ses dossiers.
    resources: BTreeMap<String, (BTreeSet<String>, BTreeSet<String>)>,
    /// Par dossier d'une ressource (`resource/folder`, en minuscules, `resource/` pour sa racine) : ses entrées, une
    /// par nom sans la casse, sous leur nom d'origine (le premier vu).
    inputs: BTreeMap<String, BTreeMap<String, String>>,
}

impl TreeMemory {
    pub(crate) fn new(root: &Path, files: &dyn Files, names: &[String]) -> TreeMemory {
        let mut a = TreeMemory { root: root.to_path_buf(), resources: BTreeMap::new(), inputs: BTreeMap::new() };
        for name in names {
            let (mut their_files, mut folders) = (BTreeSet::new(), BTreeSet::new());
            for path in files.paths(name) {
                let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
                let mut parent = String::new();
                for (rank, segment) in segments.iter().enumerate() {
                    a.inputs
                        .entry(format!("{}/{parent}", name.to_lowercase()))
                        .or_default()
                        .entry(segment.to_lowercase())
                        .or_insert_with(|| (*segment).to_owned());
                    if !parent.is_empty() {
                        parent.push('/');
                    }
                    parent.push_str(&segment.to_lowercase());
                    if rank + 1 < segments.len() {
                        folders.insert(parent.clone());
                    }
                }
                their_files.insert(parent);
            }
            a.resources.insert(name.to_lowercase(), (their_files, folders));
        }
        a
    }

    /// La ressource (en minuscules) et le chemin relatif (en minuscules) d'un chemin rangé sous la racine.
    fn locate(&self, p: &Path) -> Option<(String, String)> {
        let rest = p.strip_prefix(&self.root).ok()?;
        let mut sessions = rest.components().map(|c| c.as_os_str().to_string_lossy().to_lowercase());
        let resource = sessions.next()?;
        let relative: Vec<String> = sessions.collect();
        Some((resource, relative.join("/")))
    }
}

impl Tree for TreeMemory {
    fn inputs(&self, d: &Path) -> Vec<PathBuf> {
        let Some((resource, relative)) = self.locate(d) else { return Vec::new() };
        let key = format!("{resource}/{relative}");
        let Some(names) = self.inputs.get(&key) else { return Vec::new() };
        // Triées par nom, comme les entrées d'un dossier du disque.
        let mut v: Vec<PathBuf> = names.values().map(|n| d.join(n)).collect();
        v.sort();
        v
    }

    fn is_file(&self, p: &Path) -> bool {
        self.locate(p).is_some_and(|(r, c)| self.resources.get(&r).is_some_and(|(f, _)| f.contains(&c)))
    }

    fn is_folder(&self, p: &Path) -> bool {
        self.locate(p).is_some_and(|(r, c)| self.resources.get(&r).is_some_and(|(_, d)| c.is_empty() || d.contains(&c)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_released_is_erased() {
        let mut v = b"secret".to_vec();
        v.reserve(10);
        erase(&mut v);
        assert_eq!(v, [0; 6]);
        // Ce que Clair efface : son vecteur, longueur et réserve (vu ici à travers `erase`, la même fonction).
        let c = Plain::new(b"code".to_vec());
        assert_eq!(&*c, b"code");
        assert_eq!(format!("{c:?}"), "Plain(4 bytes)");
    }

    #[test]
    fn code_compile_recognizes() {
        let compile = mlua::chunk::Compiler::new().compile("print('bonjour')").unwrap();
        assert!(code_compile(&compile));
        assert!(!code_compile(b"print('bonjour')"));
        assert!(!code_compile(b""));
        // L'en-tête du code compilé de Lua 5.x n'est pas du Luau : compilé comme une source, c'est une erreur de syntaxe.
        assert!(!code_compile(b"\x1bLua"));
    }
}
