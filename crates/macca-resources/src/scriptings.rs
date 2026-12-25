//! Le dossier des ressources (`data` du programme serveur, et celui des essais), rangé ainsi : catégories
//! entre crochets, une ressource par dossier à `fxmanifest.lua`, `server.cfg` (`ensure`, convars, `exec`, droits). Le
//! [`Catalog`] en est une photo partagée par les deux côtés ; le client du multijoueur a la sienne, en mémoire.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::manifest::{Manifest, Found, interpreter_in};
use crate::source::{TreeMemory, Files, ROOT_MEMORY, Source};

/// Toutes les ressources du dossier, triées par nom, et les doublons (le premier dans l'ordre des chemins est gardé).
/// Un dossier `resources` sans manifeste à la racine est un simple contenant, pas une catégorie.
pub fn resources(scriptings: &Path) -> (Vec<Found>, Vec<String>) {
    fn walk(d: &Path, categories: &[String], root: bool, output: &mut Vec<Found>, seen: &mut HashSet<PathBuf>) {
        // Un dossier déjà parcouru, par son chemin réel : une jonction qui boucle s'arrête au premier tour.
        if !seen.insert(d.canonicalize().unwrap_or_else(|_| d.to_path_buf())) {
            return;
        }
        let mut inputs: Vec<PathBuf> =
            std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect();
        inputs.sort();
        for p in inputs {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if !p.is_dir() || name.starts_with('.') {
                continue;
            }
            if name.starts_with('[') && name.ends_with(']') {
                let mut c = categories.to_vec();
                c.push(name);
                walk(&p, &c, false, output, seen);
            } else if crate::manifest::MANIFEST_FILES.iter().any(|f| p.join(f).is_file()) {
                output.push(Found { name, folder: p, categories: categories.to_vec() });
            } else if root && name.eq_ignore_ascii_case("resources") {
                walk(&p, categories, false, output, seen);
            }
        }
    }
    let mut all = Vec::new();
    walk(scriptings, &[], true, &mut all, &mut HashSet::new());
    let (mut kept, mut notes) = (Vec::<Found>::new(), Vec::new());
    for t in all {
        match kept.iter().find(|g| g.name == t.name) {
            Some(g) => notes.push(format!(
                "two resources are named {}: keeping {}, skipping {}",
                t.name,
                g.folder.display(),
                t.folder.display()
            )),
            None => kept.push(t),
        }
    }
    kept.sort_by(|a, b| a.name.cmp(&b.name));
    (kept, notes)
}

/// La photo du dossier des ressources : les manifestes lisibles, et pourquoi les autres ne le sont pas.
#[derive(Clone, Debug, Default)]
pub struct Catalog {
    /// Le dossier des ressources ; pour des ressources reçues en mémoire, [`ROOT_MEMORY`] (rien sur le disque).
    pub scriptings: PathBuf,
    pub manifests: BTreeMap<String, Arc<Manifest>>,
    /// Les ressources dont le manifeste est en erreur, et l'erreur.
    pub errors: BTreeMap<String, String>,
    pub notes: Vec<String>,
    /// D'où se lisent les fichiers de ces ressources (le dossier, ou la mémoire du client).
    pub source: Source,
}

impl Catalog {
    pub fn read(scriptings: &Path) -> Catalog {
        let (found, notes) = resources(scriptings);
        let mut c = Catalog {
            scriptings: scriptings.to_path_buf(),
            notes,
            source: Source::Folder(scriptings.to_path_buf()),
            ..Catalog::default()
        };
        for t in &found {
            match crate::manifest::read(t, &found) {
                Ok(m) => {
                    c.manifests.insert(t.name.clone(), Arc::new(m));
                }
                Err(e) => {
                    c.errors.insert(t.name.clone(), e);
                }
            }
        }
        c
    }

    /// Le catalogue des ressources reçues du serveur, en mémoire (le client du multijoueur) : chaque manifeste est lu
    /// dans la source, ses listes cherchées parmi les fichiers reçus ; rien n'est lu sur le disque.
    pub fn from_memory(files: Arc<dyn Files>) -> Catalog {
        let root = PathBuf::from(ROOT_MEMORY);
        let mut c = Catalog {
            scriptings: root.clone(),
            source: Source::Memory(files.clone()),
            ..Catalog::default()
        };
        let mut names = Vec::new();
        for name in files.resources() {
            // Le nom d'une ressource est celui d'un dossier : ni chemin, ni catégorie, ni nom caché.
            let on = !name.is_empty()
                && !name.starts_with(['.', '['])
                && !name.contains(['/', '\\', ':'])
                && !name.chars().any(char::is_control);
            if !on {
                c.notes.push(format!("resource name '{}' rejected", name.escape_debug()));
            } else if !names.contains(&name) {
                names.push(name);
            }
        }
        names.sort();
        let found: Vec<Found> = names
            .iter()
            .map(|name| Found { name: name.clone(), folder: root.join(name), categories: Vec::new() })
            .collect();
        let tree = TreeMemory::new(&root, &*files, &names);
        for t in &found {
            let received = crate::manifest::MANIFEST_FILES.into_iter().find_map(|f| match files.read(&t.name, f) {
                Ok(None) => None,
                r => Some((f, r)),
            });
            let read = match received {
                Some((f, Ok(Some(code)))) => match std::str::from_utf8(&code) {
                    Ok(text) => interpreter_in(&tree, t, &found, text, false, f),
                    Err(_) => Err(format!("{}: {f} is not UTF-8 text", t.name)),
                },
                Some((f, Err(e))) => Err(format!("{}: cannot read {f} ({e})", t.name)),
                _ => Err(format!("{}: manifest.lua was not received", t.name)),
            };
            match read {
                Ok(m) => {
                    c.manifests.insert(t.name.clone(), Arc::new(m));
                }
                Err(e) => {
                    c.errors.insert(t.name.clone(), e);
                }
            }
        }
        c
    }

    pub fn manifest(&self, name: &str) -> Option<&Arc<Manifest>> {
        self.manifests.get(name)
    }

    /// Pourquoi une ressource ne peut pas démarrer.
    pub fn not_why(&self, name: &str) -> String {
        match self.errors.get(name) {
            Some(e) => format!("manifest error: {e}"),
            None => format!(
                "{name}: resource not found in {} (no directory with a manifest.lua)",
                self.scriptings.display()
            ),
        }
    }

    /// Les ressources d'une catégorie (`[name]`, à tout niveau), par ordre de nom.
    pub fn category(&self, category: &str) -> Vec<String> {
        let in_category = |m: &&Arc<Manifest>| m.categories.iter().any(|c| c == category);
        self.manifests.values().filter(in_category).map(|m| m.name.clone()).collect()
    }
}

/// Découpe une ligne en mots : les blancs séparent, les guillemets doubles gardent les blancs (`\"` pour un
/// guillemet). `comments` : un mot qui commence par `#` ou `//` finit la ligne.
pub fn split(line: &str, comments: bool) -> Vec<String> {
    let mut words = Vec::new();
    let mut c = line.char_indices().peekable();
    loop {
        while c.peek().is_some_and(|(_, x)| x.is_whitespace()) {
            c.next();
        }
        let Some(&(place, first)) = c.peek() else { break };
        if comments && (first == '#' || line[place..].starts_with("//")) {
            break;
        }
        let mut word = String::new();
        if first == '"' {
            c.next();
            while let Some((_, x)) = c.next() {
                match x {
                    '"' => break,
                    '\\' if c.peek().is_some_and(|(_, y)| *y == '"') => {
                        word.push('"');
                        c.next();
                    }
                    x => word.push(x),
                }
            }
        } else {
            while let Some(&(_, x)) = c.peek() {
                if x.is_whitespace() {
                    break;
                }
                word.push(x);
                c.next();
            }
        }
        words.push(word);
    }
    words
}

/// Un réglage mis à « oui ».
pub fn is_true(value: &str) -> bool {
    matches!(value.trim().to_lowercase().as_str(), "1" | "true" | "on" | "oui" | "yes")
}

/// Un ordre de `server.cfg` (ou d'un fichier qu'il fait lire).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    Convar { name: String, value: String, replicated: bool },
    Start(String),
    Stop(String),
    /// `add_ace`, `remove_ace`, `add_principal`, `remove_principal` (`rights.rs`).
    Right(crate::rights::Directive),
}

/// Le fichier d'entrée du dossier des ressources : `server.cfg` ; à défaut, `resources.cfg`.
pub const INPUTS: [&str; 2] = ["server.cfg", "resources.cfg"];

/// Les `exec` imbriqués, au plus.
const DEPTH_EXEC: usize = 8;

/// Les fichiers lus pour une configuration, au plus : la pile des fichiers ouverts arrête les boucles, pas les `exec`
/// en éventail.
const EXEC_TOTAL: usize = 256;

/// La taille d'un cfg, au plus : il est lu en mémoire d'un coup.
const CFG_MAX: u64 = 4 << 20;

/// Une lecture en cours : les fichiers ouverts (contre les boucles) et le nombre de fichiers lus.
#[derive(Default)]
struct Read {
    stack: Vec<PathBuf>,
    read: usize,
}

/// Ce que disent `server.cfg` et les fichiers qu'il fait lire.
#[derive(Clone, Debug, Default)]
pub struct Configuration {
    pub orders: Vec<Order>,
    pub notes: Vec<String>,
    /// Les droits, fichier par fichier : un fichier relu (`exec` à la console) reprend ceux qu'il ne donne plus.
    pub given: crate::rights::Given,
}

impl Configuration {
    /// Lit `server.cfg` (à défaut `resources.cfg`) dans le dossier du catalogue, avec ses `exec`. Sans fichier :
    /// rien à démarrer.
    pub fn read(catalog: &Catalog) -> Configuration {
        let mut c = Configuration::default();
        match INPUTS.iter().find(|n| catalog.scriptings.join(n).is_file()) {
            Some(input) => {
                c.read_file(input, catalog, &mut Read::default());
            }
            None => c.notes.push(format!(
                "neither server.cfg nor resources.cfg found in {}: no resources",
                catalog.scriptings.display()
            )),
        }
        c
    }

    /// Un fichier relu pendant que le serveur tourne (`exec` à sa console), avec ses propres `exec`.
    pub fn of(target: &str, catalog: &Catalog) -> Result<Configuration, String> {
        allowed_exec(target)?;
        let mut c = Configuration::default();
        if c.read_file(target, catalog, &mut Read::default()) { Ok(c) } else { Err(c.notes.join("; ")) }
    }

    /// Un texte de configuration seul, comme s'il était `server.cfg` (ses `exec` lisent dans le dossier du catalogue).
    pub fn interpreter(text: &str, catalog: &Catalog) -> Configuration {
        let mut c = Configuration::default();
        c.interpreter_in(text, "server.cfg", catalog, &mut Read::default());
        c
    }

    /// Lit un fichier du dossier des ressources ; `read` : les fichiers en cours de lecture (contre les boucles) et
    /// le nombre de fichiers lus. Faux s'il ne se lit pas : la raison est notée.
    fn read_file(&mut self, name: &str, catalog: &Catalog, read: &mut Read) -> bool {
        let path = catalog.scriptings.join(name);
        if let Ok(m) = std::fs::metadata(&path)
            && m.len() > CFG_MAX
        {
            self.notes.push(format!("{name} is too large ({} bytes, maximum {} MiB): skipped", m.len(), CFG_MAX >> 20));
            return false;
        }
        read.read += 1;
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                read.stack.push(path.canonicalize().unwrap_or(path));
                self.interpreter_in(&text, name, catalog, read);
                read.stack.pop();
                true
            }
            Err(e) => {
                self.notes.push(format!("cannot read {name} in {} ({e})", catalog.scriptings.display()));
                false
            }
        }
    }

    fn interpreter_in(&mut self, text: &str, file: &str, catalog: &Catalog, read: &mut Read) {
        let c = self;
        let path = read.stack.last().cloned().unwrap_or_else(|| PathBuf::from(file));
        c.given.entry(path.clone()).or_default();
        // Le Bloc-notes peut enregistrer avec une marque UTF-8 : la première ligne compte aussi.
        for (n, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let words = split(line, true);
            let Some(order) = words.first() else { continue };
            let here = format!("{file} line {}", n + 1);
            match crate::rights::Directive::read(&words) {
                Some(Ok(directive)) => {
                    c.given.entry(path.clone()).or_default().push(directive.clone());
                    c.orders.push(Order::Right(directive));
                    continue;
                }
                Some(Err(e)) => {
                    c.notes.push(format!("{here}: {e}"));
                    continue;
                }
                None => {}
            }
            match order.to_lowercase().as_str() {
                "exec" => {
                    let Some(target) = words.get(1) else {
                        c.notes.push(format!("{here}: 'exec' requires a file"));
                        continue;
                    };
                    if let Err(why) = allowed_exec(target) {
                        c.notes.push(format!("{here}: {why}"));
                        continue;
                    }
                    let path = catalog.scriptings.join(target);
                    let canonical = path.canonicalize().unwrap_or(path);
                    if read.stack.contains(&canonical) {
                        c.notes.push(format!("{here}: skipping recursive 'exec {target}'"));
                    } else if read.stack.len() >= DEPTH_EXEC {
                        c.notes.push(format!("{here}: skipping 'exec' beyond the nesting limit of {DEPTH_EXEC}"));
                    } else if read.read >= EXEC_TOTAL {
                        // Dit une fois ; les suivants sont sautés sans un mot.
                        if read.read == EXEC_TOTAL {
                            read.read += 1;
                            c.notes.push(format!("{here}: skipping 'exec {target}' and the next ones: more than {EXEC_TOTAL} files read"));
                        }
                    } else {
                        c.read_file(target, catalog, read);
                    }
                }
                "ensure" | "start" | "stop" => {
                    let Some(target) = words.get(1) else {
                        c.notes.push(format!("{here}: '{order}' requires a resource name"));
                        continue;
                    };
                    let targets = if target.starts_with('[') {
                        let v = catalog.category(target);
                        if v.is_empty() {
                            c.notes.push(format!("{here}: category {target} is empty or missing"));
                        }
                        v
                    } else {
                        if catalog.manifest(target).is_none() {
                            c.notes.push(format!("{here}: {}", catalog.not_why(target)));
                        }
                        vec![target.clone()]
                    };
                    let stop = order.eq_ignore_ascii_case("stop");
                    let order = |n| if stop { Order::Stop(n) } else { Order::Start(n) };
                    c.orders.extend(targets.into_iter().map(order));
                }
                kind @ ("set" | "setr" | "sets") => match (words.get(1), words.get(2)) {
                    (Some(name), Some(_)) => c.orders.push(Order::Convar {
                        name: name.clone(),
                        value: words[2..].join(" "),
                        replicated: kind == "setr",
                    }),
                    _ => c.notes.push(format!("{here}: '{order}' requires a name and a value")),
                },
                _ => c.notes.push(format!("{here}: unknown command '{order}'")),
            }
        }
    }

    /// Les ressources à démarrer, dans l'ordre des fichiers, sans doublon ; un `stop` retire ce qui le précède.
    pub fn to_start(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for o in &self.orders {
            match o {
                Order::Start(n) if !names.contains(n) => names.push(n.clone()),
                Order::Stop(n) => names.retain(|x| x != n),
                _ => {}
            }
        }
        names
    }

    /// Les changements de la liste de droits, dans l'ordre des fichiers.
    pub fn rights(&self) -> impl Iterator<Item = &crate::rights::Directive> {
        self.orders.iter().filter_map(|o| match o {
            Order::Right(d) => Some(d),
            _ => None,
        })
    }

    /// Les convars (nom, valeur, répliquée), la dernière valeur d'un nom gagne.
    pub fn convars(&self) -> Vec<(String, String, bool)> {
        let mut v: Vec<(String, String, bool)> = Vec::new();
        for o in &self.orders {
            if let Order::Convar { name, value, replicated } = o {
                v.retain(|(n, _, _)| n != name);
                v.push((name.clone(), value.clone(), *replicated));
            }
        }
        v
    }
}

/// L'ordre de démarrage de `wanted` : chacune après ses dépendances (ajoutées si elles manquent). Une ressource
/// introuvable, ou dont une dépendance manque ou boucle, n'est pas démarrée : la raison est rendue.
pub fn startup_plan(catalog: &Catalog, wanted: &[String]) -> (Vec<String>, Vec<String>) {
    #[derive(Clone, Copy, PartialEq)]
    enum State {
        InProgress,
        Socket,
        Refused,
    }
    fn visit(
        name: &str,
        catalog: &Catalog,
        states: &mut BTreeMap<String, State>,
        plan: &mut Vec<String>,
        notes: &mut Vec<String>,
        path: &mut Vec<String>,
    ) -> bool {
        match states.get(name) {
            Some(State::Socket) => return true,
            Some(State::Refused) => return false,
            Some(State::InProgress) => {
                path.push(name.to_owned());
                notes.push(format!("dependency cycle: {}", path.join(" → ")));
                path.pop();
                return false;
            }
            None => {}
        }
        let Some(m) = catalog.manifest(name) else {
            notes.push(catalog.not_why(name));
            states.insert(name.to_owned(), State::Refused);
            return false;
        };
        states.insert(name.to_owned(), State::InProgress);
        path.push(name.to_owned());
        let mut ok = true;
        for d in &m.dependencies {
            if !visit(d, catalog, states, plan, notes, path) {
                notes.push(format!("{name} did not start: its dependency {d} could not start"));
                ok = false;
                break;
            }
        }
        path.pop();
        states.insert(name.to_owned(), if ok { State::Socket } else { State::Refused });
        if ok {
            plan.push(name.to_owned());
        }
        ok
    }
    let (mut states, mut plan, mut notes) = (BTreeMap::new(), Vec::new(), Vec::new());
    for name in wanted {
        visit(name, catalog, &mut states, &mut plan, &mut notes, &mut Vec::new());
    }
    (plan, notes)
}

/// Un `exec` ne lit qu'un fichier `.cfg` du dossier des ressources : ni chemin absolu, ni lecteur, ni `.` ou `..`, ni les secrets du serveur, qu'un script
/// lirait alors par `GetConvar`.
fn allowed_exec(target: &str) -> Result<(), String> {
    use std::path::Component;
    let p = Path::new(target);
    if p.is_absolute() || target.contains(':') || target.starts_with(['/', '\\']) {
        return Err(format!("'exec {target}': the file must be in the resource directory"));
    }
    if p.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Err(format!("'exec {target}': '.' and '..' are not allowed"));
    }
    if !target.to_ascii_lowercase().ends_with(".cfg") {
        return Err(format!("'exec {target}': expected a .cfg file"));
    }
    if p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("secrets.cfg")) {
        return Err(format!("'exec {target}': the server reads its secrets by itself, scripts must never see them"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::tests::write;

    const BASE: &str = "fx_version 'cerulean'\n";

    #[test]
    fn folder_resources_server_is_simple_containing() {
        let d = tempfile::tempdir().unwrap();
        write(d.path(), "server.cfg", "ensure sp-a\nensure [jobs]\n");
        write(d.path(), "resources/[core]/sp-a/fxmanifest.lua", BASE);
        write(d.path(), "resources/[jobs]/sp-b/fxmanifest.lua", BASE);
        write(d.path(), "resources/sp-c/fxmanifest.lua", BASE);
        // Une catégorie posée à la racine reste lue (les essais).
        write(d.path(), "[admin]/sp-d/fxmanifest.lua", BASE);
        // Plus bas qu'à la racine, un dossier « resources » sans manifeste n'est qu'un dossier ignoré.
        write(d.path(), "resources/[core]/resources/sp-e/fxmanifest.lua", BASE);
        let c = Catalog::read(d.path());
        assert_eq!(c.manifests.keys().map(String::as_str).collect::<Vec<_>>(), ["sp-a", "sp-b", "sp-c", "sp-d"]);
        // `resources` n'ajoute pas de catégorie : [jobs] reste la seule catégorie de sp-b.
        assert_eq!(c.category("[jobs]"), ["sp-b"]);
        assert_eq!(c.manifest("sp-c").unwrap().categories, Vec::<String>::new());
        let configuration = Configuration::read(&c);
        assert_eq!(configuration.to_start(), ["sp-a", "sp-b"]);
    }

    /// Enregistrés avec une marque UTF-8 (le Bloc-notes) : la première ligne se lit comme les autres.
    #[test]
    fn a_byte_order_mark_hides_nothing() {
        let d = tempfile::tempdir().unwrap();
        write(d.path(), "server.cfg", "\u{feff}ensure sp-a\r\nensure sp-b\r\n");
        write(d.path(), "resources/sp-a/manifest.lua", "\u{feff}");
        write(d.path(), "resources/sp-b/manifest.lua", "");
        let c = Configuration::read(&Catalog::read(d.path()));
        assert_eq!(c.to_start(), ["sp-a", "sp-b"]);
        assert!(c.notes.is_empty(), "{:?}", c.notes);
    }

    #[test]
    fn manifest_lua_comes_first() {
        let d = tempfile::tempdir().unwrap();
        write(d.path(), "resources/sp-f/manifest.lua", "");
        write(d.path(), "resources/sp-g/manifest.lua", "client_script 'cl.lua'\n");
        write(d.path(), "resources/sp-g/fxmanifest.lua", BASE);
        write(d.path(), "resources/sp-g/cl.lua", "");
        let c = Catalog::read(d.path());
        let f = c.manifest("sp-f").unwrap();
        assert_eq!((f.file.as_str(), f.notes.len()), ("manifest.lua", 0), "{:?}", f.notes);
        let g = c.manifest("sp-g").unwrap();
        assert_eq!((g.file.as_str(), g.scripts_client.len()), ("manifest.lua", 1));
        assert!(g.notes.iter().any(|n| n.contains("both present")), "{:?}", g.notes);
        assert!(g.client_files.iter().any(|f| f == "manifest.lua"));
    }

    #[test]
    fn splits_words() {
        assert_eq!(split("  ensure   sp-a  # commentaire", true), ["ensure", "sp-a"]);
        assert_eq!(split("setr nom \"deux mots\" // fin", true), ["setr", "nom", "deux mots"]);
        assert_eq!(split("say \"il dit \\\"oui\\\"\" #3", false), ["say", "il dit \"oui\"", "#3"]);
        assert_eq!(split("set url http://x # c", true), ["set", "url", "http://x"]);
        assert!(split("   ", true).is_empty());
        assert!(split("// rien", true).is_empty());
        assert_eq!(split("a \"jamais fermé", true), ["a", "jamais fermé"]);
    }

    #[test]
    fn folder_by_category() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        write(r, "[scripts]/sp-a/fxmanifest.lua", BASE);
        write(r, "[scripts]/[sous]/sp-b/fxmanifest.lua", &format!("{BASE}dependency 'sp-a'\n"));
        write(r, "[core]/core_x/fxmanifest.lua", &format!("{BASE}dependencies {{ 'sp-b' }}\n"));
        write(r, "[core]/sp-a/fxmanifest.lua", BASE);
        write(r, "[core]/cassee/fxmanifest.lua", "ceci n'est pas du Lua");
        write(r, "[core]/pas-une-ressource/lisez-moi.txt", "");
        write(r, ".git/x/fxmanifest.lua", BASE);
        write(
            r,
            "resources.cfg",
            "# essai\nsetr sp:langue fr\nset secret \"a b\"\nsets tags \"x\"\nset secret \"c d\"\n\
             ensure [scripts]\nensure core_x\nstart sp-a\nstop sp-b\nensure inconnue\nensure [vide]\nensure cassee\n\
             jouer fort\nset seul\nensure\n",
        );
        let c = Catalog::read(r);
        assert_eq!(c.manifests.keys().collect::<Vec<_>>(), ["core_x", "sp-a", "sp-b"]);
        assert!(c.errors.contains_key("cassee"));
        // Sp-a existe deux fois : [core] passe avant [scripts] dans l'ordre des chemins.
        assert_eq!(c.notes.len(), 1, "{:?}", c.notes);
        assert_eq!(c.manifest("sp-a").unwrap().categories, ["[core]"]);
        assert_eq!(c.category("[scripts]"), ["sp-b"]);
        assert_eq!(c.category("[sous]"), ["sp-b"]);
        let cfg = Configuration::read(&c);
        assert_eq!(cfg.to_start(), ["core_x", "sp-a", "inconnue", "cassee"]);
        assert_eq!(
            cfg.convars(),
            [
                ("sp:langue".to_owned(), "fr".to_owned(), true),
                ("tags".to_owned(), "x".to_owned(), false),
                ("secret".to_owned(), "c d".to_owned(), false)
            ]
        );
        // Inconnue, [vide], cassee, « jouer », « set seul », « ensure » seul.
        assert_eq!(cfg.notes.len(), 6, "{:?}", cfg.notes);
        // Le plan : sp-b (arrêtée par le fichier) revient comme dépendance de core_x, après sp-a.
        let (plan, notes) = startup_plan(&c, &cfg.to_start());
        assert_eq!(plan, ["sp-a", "sp-b", "core_x"]);
        assert_eq!(notes.len(), 2, "{notes:?}");
        // Sans resources.cfg : rien, et c'est dit.
        let empty = tempfile::tempdir().unwrap();
        let cfg = Configuration::read(&Catalog::read(empty.path()));
        assert!(cfg.to_start().is_empty() && cfg.notes.len() == 1);
    }

    #[test]
    fn dependencies_in_loop_missing_or() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        write(r, "a/fxmanifest.lua", &format!("{BASE}dependency 'b'\n"));
        write(r, "b/fxmanifest.lua", &format!("{BASE}dependency 'c'\n"));
        write(r, "c/fxmanifest.lua", &format!("{BASE}dependency 'a'\n"));
        write(r, "d/fxmanifest.lua", &format!("{BASE}dependency 'absente'\n"));
        write(r, "e/fxmanifest.lua", &format!("{BASE}dependencies {{ 'f', 'g' }}\n"));
        write(r, "f/fxmanifest.lua", &format!("{BASE}dependency 'g'\n"));
        write(r, "g/fxmanifest.lua", BASE);
        let c = Catalog::read(r);
        let wanted: Vec<String> = ["a", "d", "e", "g", "e"].iter().map(|s| (*s).to_owned()).collect();
        let (plan, notes) = startup_plan(&c, &wanted);
        assert_eq!(plan, ["g", "f", "e"]);
        assert!(notes.iter().any(|r| r.contains("a → b → c → a")), "{notes:?}");
        assert!(notes.iter().any(|r| r.contains("absente")), "{notes:?}");
    }

    #[test]
    fn server_cfg_and_its_exec() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        write(r, "[scripts]/sp-a/fxmanifest.lua", BASE);
        write(r, "[scripts]/sp-b/fxmanifest.lua", BASE);
        // Server.cfg passe avant l'ancien resources.cfg, qui n'est pas lu.
        write(r, "resources.cfg", "ensure sp-b\n");
        write(
            r,
            "server.cfg",
            "exec config_sv.cfg\nexec config_cl.cfg\nensure sp-a\nexec ../dehors.cfg\nexec C:/x.cfg\nexec notes.txt\n\
             exec absent.cfg\nexec boucle.cfg\nexec\n",
        );
        write(r, "config_sv.cfg", "set scripting_serverTickRate 60\n");
        write(r, "config_cl.cfg", "setr population_pedDensity 0.1\nsetr population_vehicleDensity 0.1\n");
        write(r, "boucle.cfg", "exec boucle.cfg\nset x 1\n");
        let cfg = Configuration::read(&Catalog::read(r));
        assert_eq!(cfg.to_start(), ["sp-a"]);
        assert_eq!(
            cfg.convars(),
            [
                ("scripting_serverTickRate".to_owned(), "60".to_owned(), false),
                ("population_pedDensity".to_owned(), "0.1".to_owned(), true),
                ("population_vehicleDensity".to_owned(), "0.1".to_owned(), true),
                ("x".to_owned(), "1".to_owned(), false),
            ]
        );
        // ../dehors.cfg, C:/x.cfg, notes.txt, absent.cfg (illisible), la boucle, « exec » seul.
        assert_eq!(cfg.notes.len(), 6, "{:?}", cfg.notes);
        assert!(cfg.notes.iter().any(|r| r.starts_with("boucle.cfg line 1")), "{:?}", cfg.notes);
        assert!(cfg.notes.iter().any(|r| r.starts_with("server.cfg line 4")), "{:?}", cfg.notes);
    }

    #[test]
    fn rights_in_permissions_cfg() {
        use crate::rights::Directive;
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        write(r, "server.cfg", "exec permissions.cfg\nadd_ace group.admin command.quit deny # pas quit\n");
        write(
            r,
            "permissions.cfg",
            "# Les droits\nadd_principal identifier.ip:127.0.0.1 group.admin\nadd_ace group.admin command allow\n\
             remove_ace builtin.everyone command.say allow\nadd_ace group.admin command\nadd_principal a a\n",
        );
        let cfg = Configuration::read(&Catalog::read(r));
        let read: Vec<String> = cfg.rights().map(Directive::to_string).collect();
        assert_eq!(
            read,
            [
                "add_principal identifier.ip:127.0.0.1 group.admin",
                "add_ace group.admin command allow",
                "remove_ace builtin.everyone command.say allow",
                "add_ace group.admin command.quit deny",
            ]
        );
        // Une ligne fausse est dite avec son fichier et sa ligne, et sautée.
        assert_eq!(cfg.notes.len(), 2, "{:?}", cfg.notes);
        assert!(cfg.notes[0].starts_with("permissions.cfg line 5: add_ace: expected"), "{:?}", cfg.notes);
        assert!(cfg.notes[1].starts_with("permissions.cfg line 6: add_principal: a principal cannot"), "{:?}", cfg.notes);
        // Ni convar, ni ressource.
        assert!(cfg.convars().is_empty() && cfg.to_start().is_empty());
    }

    /// Un fichier relu seul, avec les siens ; les secrets du serveur ne se lisent jamais ainsi.
    #[test]
    fn one_file_read_alone() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        write(r, "permissions.cfg", "add_ace group.admin command allow\nexec cfg/staff.cfg\nset un 1\n");
        write(r, "cfg/staff.cfg", "add_ace group.mod command.kick allow\nexec ../secrets.cfg\nexec secrets.cfg\n");
        write(r, "secrets.cfg", "set database_url \"mysql://moi:secret@localhost\"\n");
        let catalog = Catalog::read(r);
        let c = Configuration::of("permissions.cfg", &catalog).unwrap();
        assert_eq!(c.convars(), [("un".to_owned(), "1".to_owned(), false)]);
        let given: Vec<usize> = c.given.values().map(Vec::len).collect();
        assert_eq!((c.rights().count(), given), (2, vec![1, 1]));
        assert_eq!(c.notes.len(), 2, "{:?}", c.notes);
        for wrong in ["absent.cfg", "secrets.cfg", "SECRETS.cfg", "cfg/../permissions.cfg", "permissions.txt", "C:/permissions.cfg"] {
            assert!(Configuration::of(wrong, &catalog).is_err(), "{wrong}");
        }
    }
}
