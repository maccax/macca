//! Le manifeste `manifest.lua` d'une ressource : du Lua en bac à sable où tout mot inconnu est une
//! déclaration (`key 'value'`, `keys { … }`), avec des jokers et `@other/path` dans les listes. En plus :
//! `data_scripts`, reconnus et non exécutés. Les écarts aux règles de Macca sont des remarques, jamais un refus.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use mlua::{StdLib, Value, VmState};

use crate::value::{Functions, from_lua};

/// Un script d'une liste du manifeste.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Script {
    /// Le fichier sur le disque.
    pub path: PathBuf,
    /// Son nom pour Lua et dans les erreurs : `resource/path/relative.lua`.
    pub name: String,
}

/// Une ressource trouvée dans le dossier des ressources.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// Le nom de son dossier.
    pub name: String,
    pub folder: PathBuf,
    /// Ses catégories `[…]`, de la plus haute à la plus proche.
    pub categories: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Manifest {
    pub name: String,
    /// Son fichier de description : `manifest.lua`, ou l'ancien `fxmanifest.lua`.
    pub file: String,
    pub folder: PathBuf,
    pub categories: Vec<String>,
    /// Toutes les déclarations, dans l'ordre du fichier.
    pub metadata: Vec<(String, String)>,
    pub shared_scripts: Vec<Script>,
    pub scripts_client: Vec<Script>,
    pub server_scripts: Vec<Script>,
    pub data_scripts: Vec<Script>,
    /// Les fichiers de `files { }` tels que trouvés : l'envoi au joueur les veut sous leur nom d'origine.
    pub files: Vec<Script>,
    /// Les fichiers que le côté client a le droit de lire (`files { }` et ses scripts) : relatifs au dossier, en
    /// minuscules, séparés par `/`.
    pub client_files: Vec<String>,
    /// Les ressources à démarrer avant celle-ci.
    pub dependencies: Vec<String>,
    /// Ce qui s'écarte des règles de Macca, ou qui n'a pas pu être pris.
    pub notes: Vec<String>,
}

impl Manifest {
    /// La métadonnée de rang `rank` (à partir de 0) sous `key`, comme `GetResourceMetadata`.
    pub fn metadata(&self, key: &str, rank: usize) -> Option<&str> {
        self.metadata.iter().filter(|(c, _)| c == key).nth(rank).map(|(_, v)| v.as_str())
    }

    pub fn metadata_count(&self, key: &str) -> usize {
        self.metadata.iter().filter(|(c, _)| c == key).count()
    }

    pub fn version(&self) -> &str {
        self.metadata("version", 0).unwrap_or("")
    }

    pub fn description(&self) -> &str {
        self.metadata("description", 0).unwrap_or("")
    }

    /// Les sites que ses pages peuvent lire (`ui_hosts`, `ui_media_hosts`), propres et sans doublon, et ce qui n'en est pas un. `None` : rien de déclaré.
    pub fn sites(&self, singular: &str) -> Option<(Vec<String>, Vec<String>)> {
        let written = self.list(singular);
        let (mut good, mut wrong) = (Vec::new(), Vec::new());
        for w in &written {
            match site(w) {
                Some(s) if good.contains(&s) => {}
                Some(s) => good.push(s),
                None => wrong.push(w.clone()),
            }
        }
        (!written.is_empty()).then_some((good, wrong))
    }

    /// Les fichiers que l'auteur laisse à régler (`editable_files`), relatifs au dossier : une création signée ne les compte pas comme modifiés.
    pub fn editable(&self) -> Vec<String> {
        let own = Found { name: self.name.clone(), folder: self.folder.clone(), categories: Vec::new() };
        let patterns: Vec<String> = self.list("editable_file").into_iter().filter(|p| !p.starts_with('@')).collect();
        let files = develop(&Disk, &own, &[], &patterns, &mut Vec::new());
        files.iter().filter_map(|f| f.path.strip_prefix(&self.folder).ok()).map(|p| p.to_string_lossy().replace('\\', "/")).collect()
    }

    /// Les valeurs d'une liste, déclarée au singulier ou au pluriel. Une liste perd son `s` quand elle est rangée :
    /// `dependencies { }` se retrouve sous `dependencie`, lu aussi.
    fn list(&self, singular: &str) -> Vec<String> {
        let in_ie = singular.strip_suffix('y').map(|root| format!("{root}ie"));
        self.metadata
            .iter()
            .filter(|(c, _)| {
                let without_s = c.strip_suffix('s').unwrap_or(c);
                c == singular || without_s == singular || in_ie.as_deref().is_some_and(|ie| c == ie || without_s == ie)
            })
            .map(|(_, v)| v.clone())
            .collect()
    }
}

/// Un site du manifeste, dans sa forme propre : `*`, `api.example.com`, `*.example.com` ou `example.com:8443`. Une adresse entière (`https://api.example.com/v1`) vaut pour son site ;
/// `None` : pas un site, sans chiffrement, ou ce PC.
pub fn site(written: &str) -> Option<String> {
    let text = written.trim().to_ascii_lowercase();
    let rest = match text.split_once("://") {
        Some(("https" | "wss", rest)) => rest,
        Some(_) => return None,
        None => &text,
    };
    let own = rest.split(['/', '?', '#']).next()?;
    if own == "*" {
        return Some("*".to_owned());
    }
    let (host, port) = own.rsplit_once(':').map_or((own, None), |(h, p)| (h, Some(p)));
    if port.is_some_and(|p| p.parse::<u16>().map_or(true, |p| p == 0)) {
        return None;
    }
    let name = host.strip_prefix("*.").unwrap_or(host);
    let labels: Vec<&str> = name.split('.').collect();
    let good = |l: &&str| !l.is_empty() && l.len() < 64 && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    // Un nom sans point est celui d'un PC du réseau.
    if labels.len() < 2 || !labels.iter().all(good) || matches!(labels.last(), Some(&("local" | "localhost"))) {
        return None;
    }
    Some(own.strip_suffix(":443").unwrap_or(own).to_owned())
}

/// Ramène un chemin relatif donné par un script à une forme propre (séparé par `/`, sans `.` ni segment vide) ;
/// `None` s'il sort du dossier (`..`), s'il est absolu ou s'il nomme un lecteur.
pub fn path_on(relative: &str) -> Option<String> {
    let own = relative.replace('\\', "/");
    let mut segments = Vec::new();
    for s in own.split('/') {
        match s {
            "" | "." => {}
            ".." => return None,
            s if s.contains(':') => return None,
            s => segments.push(s),
        }
    }
    (!segments.is_empty() && !own.starts_with('/')).then(|| segments.join("/"))
}

/// Le texte d'une valeur déclarée.
fn in_text(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.to_string_lossy()),
        Value::Integer(i) => Some(i.to_string()),
        Value::Number(n) => Some(n.to_string()),
        Value::Boolean(b) => Some(b.to_string()),
        _ => None,
    }
}

/// Les déclarations d'un manifeste, au plus, en octets : gardées en Rust, elles échappent à la limite de mémoire de son
/// état Lua.
const DECLARATIONS_MAX: usize = 4 << 20;

/// Les déclarations lues, et leur poids.
#[derive(Default)]
struct Read {
    list: RefCell<Vec<(String, String)>>,
    weight: std::cell::Cell<usize>,
}

impl Read {
    fn store(&self, key: String, value: String) -> mlua::Result<()> {
        let weight = self.weight.get() + key.len() + value.len() + 32;
        if weight > DECLARATIONS_MAX {
            return Err(mlua::Error::RuntimeError(format!(
                "manifest declarations exceed {} MiB",
                DECLARATIONS_MAX >> 20
            )));
        }
        self.weight.set(weight);
        self.list.borrow_mut().push((key, value));
        Ok(())
    }
}

/// Un manifeste n'a rien à calculer : une seconde de calcul, et c'est une boucle sans fin. Sur un PC plein, le temps passe sans qu'il calcule : il attend jusque-là, en
/// µs, puis il est refait une fois.
const COMPUTED: u64 = 1_000_000;
const PASSED: u64 = 20_000_000;

/// Exécute le code d'un manifeste et rend ses déclarations.
fn declarations(name: &str, file: &str, code: &str) -> Result<Vec<(String, String)>, String> {
    let start = std::time::Instant::now();
    declarations_by(name, file, code, move || (start.elapsed().as_micros() as u64, crate::clock::computed()))
}

/// Pareil, avec cette mesure : le temps passé et le temps de calcul, en µs depuis des départs quelconques.
fn declarations_by(name: &str, file: &str, code: &str, measure: impl Fn() -> (u64, u64) + Clone + 'static) -> Result<Vec<(String, String)>, String> {
    let slow = Rc::new(Cell::new(false));
    let first = declarations_once(name, file, code, measure.clone(), slow.clone());
    if slow.replace(false) { declarations_once(name, file, code, measure, slow) } else { first }
}

fn declarations_once(name: &str, file: &str, code: &str, measure: impl Fn() -> (u64, u64) + 'static, slow: Rc<Cell<bool>>) -> Result<Vec<(String, String)>, String> {
    let err = |e: mlua::Error| format!("{name}/{file}: {e}");
    let libraries = StdLib::STRING | StdLib::TABLE | StdLib::MATH | StdLib::UTF8;
    // (Les blocs du code natif à la taille du manifeste : le plus petit.)
    let lua = crate::engine::luau::state_new(libraries, Some(code.len() as u64)).map_err(err)?;
    lua.set_memory_limit(64 << 20).map_err(err)?;
    let start = measure();
    lua.set_interrupt(move |_| {
        let now = measure();
        let (passed, computed) = (now.0.saturating_sub(start.0), now.1.saturating_sub(start.1));
        if computed >= COMPUTED {
            return Err(mlua::Error::RuntimeError(format!("manifest interrupted: {} ms of computing without an end (an infinite loop?)", computed / 1000)));
        }
        if passed >= PASSED {
            slow.set(true);
            return Err(mlua::Error::RuntimeError(format!("manifest interrupted: this PC is too busy, it gave it {} ms of computing in {} s", computed / 1000, passed / 1_000_000)));
        }
        Ok(VmState::Continue)
    });
    let g = lua.globals();
    for dangerous in ["dofile", "loadfile", "load", "print", "collectgarbage"] {
        g.raw_set(dangerous, Value::Nil).map_err(err)?;
    }
    let read = Rc::new(Read::default());
    let index = {
        let read = read.clone();
        lua.create_function(move |lua, (_, key): (Value, Value)| {
            let Value::String(key) = key else { return Ok(Value::Nil) };
            let key = key.to_string_lossy();
            let read = read.clone();
            let declare = lua.create_function(move |lua, value: Value| {
                let mut stored = key.clone();
                match &value {
                    Value::Table(t) => {
                        if let Some(singular) = key.strip_suffix('s') {
                            stored = singular.to_owned();
                        }
                        for v in t.sequence_values::<Value>() {
                            if let Some(text) = in_text(&v?) {
                                read.store(stored.clone(), text)?;
                            }
                        }
                    }
                    other => {
                        if let Some(text) = in_text(other) {
                            read.store(key.clone(), text)?;
                        }
                    }
                }
                // `key 'value' { … }` : la table qui suit, en JSON, sous `<key>_extra`.
                let read = read.clone();
                lua.create_function(move |_, extra: Value| {
                    let v = from_lua(&extra, None, &Functions::Refuse).map_err(mlua::Error::RuntimeError)?;
                    let json = crate::json::encode(&v, crate::json::Options::default())
                        .map_err(mlua::Error::RuntimeError)?;
                    read.store(format!("{stored}_extra"), json)
                })
            })?;
            Ok(Value::Function(declare))
        })
        .map_err(err)?
    };
    let mt = lua.create_table().map_err(err)?;
    mt.raw_set("__index", index).map_err(err)?;
    g.set_metatable(Some(mt)).map_err(err)?;
    // Du texte seulement : un premier octet sous la tabulation ferait prendre le texte pour du code Luau compilé, que
    // Luau ne vérifie pas, et le client exécute le manifeste reçu du serveur.
    let chunk = lua.load(code).set_name(format!("@{name}/{file}")).set_mode(mlua::chunk::ChunkMode::Text);
    chunk.exec().map_err(err)?;
    let declarations = read.list.borrow().clone();
    Ok(declarations)
}

/// Si `name` correspond au motif d'un segment (`*` : n'importe quelle suite, `?` : un caractère), sans la casse. En
/// temps linéaire : on ne revient qu'à la dernière étoile vue.
fn correspond(motif: &str, name: &str) -> bool {
    let p: Vec<char> = motif.chars().collect();
    let n: Vec<char> = name.chars().collect();
    let (mut i, mut j) = (0, 0);
    // La dernière étoile vue, et la place du nom où elle a commencé à prendre.
    let mut star: Option<(usize, usize)> = None;
    while j < n.len() {
        if i < p.len() && p[i] != '*' && (p[i] == '?' || p[i].to_lowercase().eq(n[j].to_lowercase())) {
            i += 1;
            j += 1;
        } else if i < p.len() && p[i] == '*' {
            star = Some((i, j));
            i += 1;
        } else if let Some((e, from)) = star {
            // L'étoile prend un caractère de plus, et on reprend juste après elle.
            star = Some((e, from + 1));
            i = e + 1;
            j = from + 1;
        } else {
            return false;
        }
    }
    p[i..].iter().all(|c| *c == '*')
}

/// Ce que la recherche des fichiers d'une liste voit, le disque ([`Disk`]) ou les fichiers
/// reçus en mémoire par le client (`source::TreeMemory`).
pub(crate) trait Tree {
    /// Les entrées du dossier `d`, triées.
    fn inputs(&self, d: &Path) -> Vec<PathBuf>;
    fn is_file(&self, p: &Path) -> bool;
    fn is_folder(&self, p: &Path) -> bool;
    /// Le chemin réel d'un dossier, pour ne parcourir chacun qu'une fois : liens et jonctions résolus sur le disque ;
    /// en mémoire, sans liens, le chemin lui-même.
    fn float(&self, d: &Path) -> PathBuf {
        d.to_path_buf()
    }
}

/// Les fichiers sur le disque.
pub(crate) struct Disk;

impl Tree for Disk {
    fn inputs(&self, d: &Path) -> Vec<PathBuf> {
        let mut v: Vec<PathBuf> = std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect();
        v.sort();
        v
    }

    fn is_file(&self, p: &Path) -> bool {
        p.is_file()
    }

    fn is_folder(&self, p: &Path) -> bool {
        p.is_dir()
    }

    fn float(&self, d: &Path) -> PathBuf {
        d.canonicalize().unwrap_or_else(|_| d.to_path_buf())
    }
}

/// Un nom qui commence par un point (`.git`, `.env`, un brouillon) : `files { '**/*' }` enverrait à tous les joueurs ce que l'auteur a caché.
fn hidden(p: &Path) -> bool {
    p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'))
}

/// Les fichiers de `d` qui suivent les segments du motif, dans l'ordre des noms. `seen` : les dossiers déjà parcourus
/// pour chaque reste du motif, par leur chemin réel ; des `**` répétés ou une jonction qui boucle ne refont rien.
/// Un joker ne prend jamais un nom caché ; un motif qui l'écrit (`.env`, `.*`), si.
fn find(
    tree: &dyn Tree,
    d: &Path,
    segments: &[&str],
    output: &mut Vec<PathBuf>,
    seen: &mut HashSet<(PathBuf, usize)>,
) {
    let Some((first, rest)) = segments.split_first() else { return };
    if !seen.insert((tree.float(d), segments.len())) {
        return;
    }
    if *first == "**" {
        find(tree, d, rest, output, seen);
        for under in tree.inputs(d).into_iter().filter(|p| !hidden(p) && tree.is_folder(p)) {
            find(tree, &under, segments, output, seen);
        }
        return;
    }
    let take = |p: PathBuf, output: &mut Vec<PathBuf>, seen: &mut HashSet<(PathBuf, usize)>| {
        if rest.is_empty() {
            if tree.is_file(&p) {
                output.push(p);
            }
        } else if tree.is_folder(&p) {
            find(tree, &p, rest, output, seen);
        }
    };
    if !first.contains(['*', '?']) {
        take(d.join(first), output, seen);
        return;
    }
    for p in tree.inputs(d).into_iter().filter(|p| first.starts_with('.') || !hidden(p)) {
        if p.file_name().is_some_and(|n| correspond(first, &n.to_string_lossy())) {
            take(p, output, seen);
        }
    }
}

/// Développe une liste du manifeste en fichiers existants : dans l'ordre de la liste, chaque motif trié, sans doublon.
fn develop(
    tree: &dyn Tree,
    found: &Found,
    all: &[Found],
    patterns: &[String],
    notes: &mut Vec<String>,
) -> Vec<Script> {
    let mut scripts: Vec<Script> = Vec::new();
    for motif in patterns {
        let own = motif.replace('\\', "/");
        let (owner, path) = match own.strip_prefix('@').and_then(|r| r.split_once('/')) {
            Some((other, rest)) => match all.iter().find(|r| r.name == other) {
                Some(r) => (r, rest),
                None => {
                    notes.push(format!("'{motif}': resource {other} not found"));
                    continue;
                }
            },
            None => (found, own.as_str()),
        };
        let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty() && *s != ".").collect();
        if own.starts_with('/') || segments.iter().any(|s| *s == ".." || s.contains(':')) {
            notes.push(format!("'{motif}': paths must stay within the resource directory"));
            continue;
        }
        let mut files = Vec::new();
        find(tree, &owner.folder, &segments, &mut files, &mut HashSet::new());
        if files.is_empty() && !path.contains(['*', '?']) {
            notes.push(format!("'{motif}': file not found"));
        }
        for path in files {
            let relative = path.strip_prefix(&owner.folder).unwrap_or(&path);
            let relative = relative.to_string_lossy().replace('\\', "/");
            let name = format!("{}/{relative}", owner.name);
            if !scripts.iter().any(|s| s.path == path) {
                scripts.push(Script { path, name });
            }
        }
    }
    scripts
}

/// Le fichier de description d'une ressource, puis l'ancien nom, toujours accepté.
pub const MANIFEST_FILES: [&str; 2] = ["manifest.lua", "fxmanifest.lua"];

/// Lit le manifeste d'une ressource trouvée ; `all` : les ressources du dossier (pour `@other/…`).
pub fn read(found: &Found, all: &[Found]) -> Result<Manifest, String> {
    let present: Vec<&str> = MANIFEST_FILES.into_iter().filter(|f| found.folder.join(f).is_file()).collect();
    let file = present.first().copied().unwrap_or(MANIFEST_FILES[0]);
    let code = std::fs::read_to_string(found.folder.join(file))
        .map_err(|e| format!("{}: cannot read {file} ({e})", found.name))?;
    let mut m = interpreter_in(&Disk, found, all, &code, true, file)?;
    if present.len() > 1 {
        m.notes.push(format!("{} and {} both present: {file} is used", MANIFEST_FILES[0], MANIFEST_FILES[1]));
    }
    Ok(m)
}

/// Le manifeste dont le code est `code`, lu comme un `manifest.lua`.
pub fn interpreter(found: &Found, all: &[Found], code: &str) -> Result<Manifest, String> {
    interpreter_in(&Disk, found, all, code, true, MANIFEST_FILES[0])
}

/// Le manifeste dont le code est `code`, ses listes cherchées dans `tree`. `server` : aussi les listes du côté
/// serveur, que le client qui a reçu ses fichiers en mémoire n'a jamais.
pub(crate) fn interpreter_in(
    tree: &dyn Tree,
    found: &Found,
    all: &[Found],
    code: &str,
    server: bool,
    file: &str,
) -> Result<Manifest, String> {
    let code = code.trim_start_matches('\u{feff}');
    let mut m = Manifest {
        name: found.name.clone(),
        file: file.to_owned(),
        folder: found.folder.clone(),
        categories: found.categories.clone(),
        metadata: declarations(&found.name, file, code)?,
        ..Manifest::default()
    };
    let mut notes = Vec::new();
    let first = |m: &Manifest, key: &str| m.metadata(key, 0).unwrap_or("").to_owned();
    // `fx_version` n'est demandé qu'à l'ancien fichier.
    if file == MANIFEST_FILES[1] && first(&m, "fx_version") != "cerulean" {
        notes.push("expected fx_version 'cerulean'".to_owned());
    }
    if !first(&m, "name").is_empty() && first(&m, "name") != m.name {
        notes.push(format!("name '{}' does not match the directory name '{}'", first(&m, "name"), m.name));
    }
    if !m.list("export").is_empty() || !m.list("server_export").is_empty() {
        notes
            .push("Macca convention: declare exports in code with exports('name', f). The manifest must not contain exports { }".to_owned());
    }
    // Les dépendances qui commencent par « / » sont des contraintes d'une autre plateforme.
    m.dependencies = m.list("dependency").into_iter().filter(|d| !d.starts_with('/')).collect();
    if !m.dependencies.is_empty() {
        notes.push("Macca convention: omit dependencies { } from the manifest. Declared dependencies are still honored".to_owned());
    }
    m.shared_scripts = develop(tree, found, all, &m.list("shared_script"), &mut notes);
    m.scripts_client = develop(tree, found, all, &m.list("client_script"), &mut notes);
    if server {
        m.server_scripts = develop(tree, found, all, &m.list("server_script"), &mut notes);
        m.data_scripts = develop(tree, found, all, &m.list("data_script"), &mut notes);
    }
    let files = develop(tree, found, all, &m.list("file"), &mut notes);
    for list in ["ui_host", "ui_media_host"] {
        for w in m.sites(list).map(|(_, wrong)| wrong).unwrap_or_default() {
            notes.push(format!("{list}s '{w}': expected a site of the internet over https, such as 'api.example.com' or '*.example.com'"));
        }
    }
    let prefix = format!("{}/", m.name);
    m.client_files = files
        .iter()
        .chain(&m.shared_scripts)
        .chain(&m.scripts_client)
        .filter_map(|s| s.name.strip_prefix(&prefix))
        .map(str::to_lowercase)
        .chain(std::iter::once(file.to_owned()))
        .collect();
    m.files = files;
    m.notes = notes;
    Ok(m)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn write(root: &Path, path: &str, text: &str) {
        let p = root.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    /// Une boucle sans fin se reconnaît à ce qu'elle calcule. Sur un PC plein, un manifeste sain passe, et ce qui a trop duré est refait une fois.
    #[test]
    fn a_busy_pc_does_not_refuse_a_manifest() {
        const LOOPS: &str = "for i = 1, 100 do local x = i end name 'sp-a'";
        // Ce qui passe et ce qui se calcule entre deux regards, en ms ; `rests` : au-delà de tant de regards, le PC respire.
        let read = |code: &str, passed: u64, computed: u64, rests: u64| {
            let looks = Rc::new(Cell::new((0u64, 0u64, 0u64)));
            let l = looks.clone();
            let measure = move || {
                let (n, p, c) = l.get();
                let (p, c) = if n < rests { (p + passed * 1000, c + computed * 1000) } else { (p + 10, c + 10) };
                l.set((n + 1, p, c));
                (p, c)
            };
            (declarations_by("sp-a", "manifest.lua", code, measure), looks.get().0)
        };
        let named = Ok(vec![("name".to_owned(), "sp-a".to_owned())]);
        assert_eq!(read(LOOPS, 150, 1, u64::MAX).0, named, "quinze secondes passées, un dixième de seconde de calcul");
        let (endless, looks) = read("while true do end", 10, 10, u64::MAX);
        assert!(endless.as_ref().is_err_and(|e| e.contains("1000 ms of computing without an end")) && looks < 110, "{endless:?}, {looks} regards : une boucle ne se refait pas");
        let (slow, looks) = read(LOOPS, 1000, 1, u64::MAX);
        assert!(slow.as_ref().is_err_and(|e| e.contains("this PC is too busy")) && looks > 40, "{slow:?}, {looks} regards : essayé deux fois");
        assert_eq!(read(LOOPS, 1000, 1, 25).0, named, "la seconde fois passe");
    }

    fn found(root: &Path, name: &str) -> Found {
        Found { name: name.to_owned(), folder: root.join(name), categories: vec![] }
    }

    fn names(scripts: &[Script]) -> Vec<&str> {
        scripts.iter().map(|s| s.name.as_str()).collect()
    }

    #[test]
    fn declarations_are_read() {
        let d = tempfile::tempdir().unwrap();
        let t = found(d.path(), "sp-a");
        let m = interpreter(
            &t,
            &[],
            "fx_version 'cerulean'\nlua54 'yes'\nname 'sp-a'\nauthor 'Macca'\nversion '1.2.0'\n\
             description 'Essai'\nmon_reglage 'un' { niveau = 3 }\nmon_reglage 'deux'\nnombres { 1, 2.5, true }\n\
             this_is_a_map 'yes'\nlocal x = 2 + 3\nentier(x)\n",
        )
        .unwrap();
        assert!(m.notes.is_empty(), "{:?}", m.notes);
        // Un ancien manifeste garde son `lua54 'yes'` : une simple métadonnée, sans effet (tout est en Luau).
        assert_eq!(m.metadata("lua54", 0), Some("yes"));
        assert_eq!((m.version(), m.description()), ("1.2.0", "Essai"));
        assert_eq!(m.metadata_count("mon_reglage"), 2);
        assert_eq!(m.metadata("mon_reglage", 1), Some("deux"));
        assert_eq!(m.metadata("mon_reglage", 2), None);
        assert_eq!(m.metadata("mon_reglage_extra", 0), Some(r#"{"niveau":3}"#));
        // Une liste se range au singulier, élément par élément.
        assert_eq!(m.metadata_count("nombre"), 3);
        assert_eq!(m.metadata("nombre", 1), Some("2.5"));
        assert_eq!(m.metadata("entier", 0), Some("5"));
        assert_eq!(m.metadata("absent", 0), None);
    }

    /// Un manifeste ne dit pas pour quel jeu il est ; celui qui vient d'ailleurs et le dit se lit pareil, sans remarque.
    #[test]
    fn the_game_is_not_asked() {
        let d = tempfile::tempdir().unwrap();
        let t = found(d.path(), "sp-a");
        for code in ["name 'sp-a'\n", "game 'another'\nname 'sp-a'\n", "games { 'one', 'two' }\nname 'sp-a'\n"] {
            let m = interpreter_in(&Disk, &t, &[], code, true, MANIFEST_FILES[0]).unwrap();
            assert!(m.notes.is_empty(), "{code} : {:?}", m.notes);
        }
    }

    #[test]
    fn wildcards_and_others_resources() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        for f in [
            "sp-a/bootstrap/sh_main.lua",
            "sp-a/bootstrap/cl_main.lua",
            "sp-a/bootstrap/sv_main.lua",
            "sp-a/modules/foule/cl_foule.lua",
            "sp-a/modules/foule/sv_foule.lua",
            "sp-a/modules/foule/dt_foule.lua",
            "sp-a/modules/textes/cl_textes.lua",
            "sp-a/modules/textes/profond/cl_z.lua",
            "sp-a/utiles/cl_a1.lua",
            "sp-a/utiles/cl_b22.lua",
            "sp-a/html/index.html",
            "sp-a/html/app.js",
            "sp-b/partage.lua",
        ] {
            write(r, f, "");
        }
        let (a, b) = (found(r, "sp-a"), found(r, "sp-b"));
        let m = interpreter(
            &a,
            &[a.clone(), b],
            "fx_version 'cerulean'\n\
             shared_scripts { '@sp-b/partage.lua', 'bootstrap/sh_main.lua' }\n\
             client_scripts { 'bootstrap/cl_main.lua', 'modules/**/cl_*.lua', 'utiles/cl_??.lua',\n\
             'bootstrap/cl_main.lua' }\n\
             server_script 'bootstrap/sv_main.lua'\nserver_script 'modules/*/sv_*.lua'\n\
             data_scripts { 'modules/**/dt_*.lua' }\nfiles { 'html/*' }\n\
             client_script '../sp-b/partage.lua'\nclient_script 'absent.lua'\nclient_script '@inconnue/x.lua'\n",
        )
        .unwrap();
        assert_eq!(names(&m.shared_scripts), ["sp-b/partage.lua", "sp-a/bootstrap/sh_main.lua"]);
        assert_eq!(
            names(&m.scripts_client),
            [
                "sp-a/bootstrap/cl_main.lua",
                "sp-a/modules/foule/cl_foule.lua",
                "sp-a/modules/textes/cl_textes.lua",
                "sp-a/modules/textes/profond/cl_z.lua",
                "sp-a/utiles/cl_a1.lua",
            ]
        );
        assert_eq!(names(&m.server_scripts), ["sp-a/bootstrap/sv_main.lua", "sp-a/modules/foule/sv_foule.lua"]);
        assert_eq!(names(&m.data_scripts), ["sp-a/modules/foule/dt_foule.lua"]);
        assert!(m.client_files.contains(&"html/app.js".to_owned()));
        assert!(m.client_files.contains(&"bootstrap/cl_main.lua".to_owned()));
        assert!(!m.client_files.iter().any(|f| f.contains("sv_")));
        // Sortir du dossier, un fichier absent, une ressource inconnue : trois remarques, la ressource reste.
        assert_eq!(m.notes.len(), 3, "{:?}", m.notes);
    }

    #[test]
    fn sites_of_a_page() {
        for (written, own) in [
            ("api.example.com", "api.example.com"), (" API.Example.com ", "api.example.com"), ("https://api.example.com/v1?a=1", "api.example.com"), ("wss://live.example.com:8443/", "live.example.com:8443"),
            ("*.example.com", "*.example.com"), ("example.com:443", "example.com"), ("*", "*"),
        ] {
            assert_eq!(site(written).as_deref(), Some(own), "{written}");
        }
        for wrong in ["", "localhost", "http://api.example.com", "nas", "nas.local", "a.localhost", "exa mple.com", "*.*.com", "api.*.com", "example.com:0", "example.com:https", "a..com", "example.com'; x"] {
            assert_eq!(site(wrong), None, "{wrong}");
        }
        let d = tempfile::tempdir().unwrap();
        let t = found(d.path(), "sp-a");
        let read = |code: &str| interpreter(&t, &[], code).unwrap();
        let m = read("ui_hosts { 'api.example.com', 'https://api.example.com/v2', 'nas' }\nui_host 'b.example.com'\nui_media_hosts { 'img.example.com' }");
        assert_eq!(m.sites("ui_host").unwrap(), (vec!["api.example.com".to_owned(), "b.example.com".to_owned()], vec!["nas".to_owned()]));
        assert_eq!(m.sites("ui_media_host").unwrap().0, ["img.example.com"]);
        assert!(m.notes.len() == 1 && m.notes[0].starts_with("ui_hosts 'nas'"), "{:?}", m.notes);
        assert_eq!(read("").sites("ui_media_host"), None);
    }

    #[test]
    fn conventions_in_notes_and_sandbox() {
        let d = tempfile::tempdir().unwrap();
        let t = found(d.path(), "sp-b");
        let m = interpreter(
            &t,
            &[],
            "fx_version 'bodacious'\nname 'autre'\ndependencies { 'sp-a', '/server' }\ndependency 'core_x'\n\
             exports { 'f' }\n",
        )
        .unwrap();
        assert_eq!(m.dependencies, ["sp-a", "core_x"]);
        // Name, exports et dependencies ; fx_version n'est demandé qu'à fxmanifest.lua.
        assert_eq!(m.notes.len(), 3, "{:?}", m.notes);
        let old = interpreter_in(&Disk, &t, &[], "fx_version 'bodacious'\n", true, MANIFEST_FILES[1]).unwrap();
        assert_eq!((old.file.as_str(), old.notes.len()), ("fxmanifest.lua", 1), "{:?}", old.notes);
        // Ni système ni fichiers ni boucle sans fin dans un manifeste.
        for code in ["os.execute('x')", "io.open('x')", "while true do end", "x = ("] {
            assert!(interpreter(&t, &[], code).is_err(), "{code} accepté");
        }
        // `dofile` et `load` n'existent pas : ce ne sont que des déclarations comme les autres mots.
        let m = interpreter(&t, &[], "dofile('C:/x.lua')
load('return 1')").unwrap();
        assert_eq!(m.metadata("dofile", 0), Some("C:/x.lua"));
    }

    #[test]
    fn files_patterns() {
        for (motif, name, expected) in [
            ("*.lua", "a.lua", true),
            ("*.lua", "a.luac", false),
            ("cl_??.lua", "cl_a1.lua", true),
            ("cl_??.lua", "cl_b22.lua", false),
            ("CL_*.LUA", "cl_x.lua", true),
            ("*", "", true),
            ("", "", true),
            ("?", "", false),
            ("", "a", false),
            ("a*b*c", "aXbYc", true),
            ("a*b*c", "aXbYcZ", false),
            ("a*b*c", "abc", true),
            ("*ab", "aab", true),
            ("*a*b", "xaxxb", true),
            ("*a*b", "xaxx", false),
            ("**", "x", true),
            ("*é*", "MÉLANGE", true),
        ] {
            assert_eq!(correspond(motif, name), expected, "{motif} contre {name}");
        }
        // Seize étoiles contre soixante lettres sans b : en temps linéaire.
        let motif = format!("{}*b.lua", "*a".repeat(16));
        let start = std::time::Instant::now();
        assert!(!correspond(&motif, &format!("{}.lua", "a".repeat(60))));
        assert!(start.elapsed() < std::time::Duration::from_millis(100));
    }

    #[test]
    fn a_wildcard_leaves_what_its_author_hid() {
        let d = tempfile::tempdir().unwrap();
        for path in [".env", ".git/config", "web/.brouillon.html", "web/.vite/liste.json", "web/index.html", "web/js/app.js"] {
            let p = d.path().join("sp-c").join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "x").unwrap();
        }
        let files = |code: &str| {
            let m = interpreter(&found(d.path(), "sp-c"), &[], code).unwrap();
            m.files.iter().map(|s| s.name.trim_start_matches("sp-c/").to_owned()).collect::<Vec<_>>()
        };
        assert_eq!(files("files { '**/*' }"), ["web/index.html", "web/js/app.js"]);
        assert_eq!(files("files { '*', 'web/*', '**/liste.json' }"), ["web/index.html"]);
        // Écrit tel quel, il part.
        assert_eq!(files("files { '.env', 'web/.vite/*', 'web/.b*' }"), [".env", "web/.vite/liste.json", "web/.brouillon.html"]);
    }

    #[test]
    fn manifest_compile_is_refuse() {
        let d = tempfile::tempdir().unwrap();
        let t = found(d.path(), "sp-c");
        // Ce que le chargeur de Luau prend pour du code compilé (une version en tête) : refusé, jamais chargé tel quel.
        let e = interpreter(&t, &[], "\u{4}\u{2}fx_version 'cerulean'").unwrap_err();
        assert!(e.contains("attempt to load a binary chunk"), "{e}");
        let compile = mlua::chunk::Compiler::new().compile("fx_version 'cerulean'").unwrap();
        if let Ok(text) = std::str::from_utf8(&compile) {
            assert!(interpreter(&t, &[], text).unwrap_err().contains("binary chunk"));
        }
        assert!(interpreter(&t, &[], "fx_version 'cerulean'").is_ok());
    }

    #[test]
    fn safe_paths() {
        assert_eq!(path_on("Data\\Fichier.JSON"), Some("Data/Fichier.JSON".to_owned()));
        assert_eq!(path_on("./a//b.txt"), Some("a/b.txt".to_owned()));
        for wrong in ["../x", "a/../../x", "/etc/x", "C:/x", "C:x", "", ".", "a/..", "\\\\serveur\\x"] {
            assert_eq!(path_on(wrong), None, "{wrong}");
        }
    }
}
