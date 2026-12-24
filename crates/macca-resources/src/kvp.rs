//! Le stockage clé-valeur des ressources (`SetResourceKvp`…) : une table par ressource et par côté, dans
//! `<folder>\<resource>.json`, où une valeur garde son genre. Le fichier s'écrit hors du fil des scripts, groupé
//! ([`GROUPING`]), par un fichier à côté vidé sur le disque puis renommé : l'ancien ou le nouveau, toujours entier.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use crate::json::{Options, decode, encode};
use crate::value::ScriptValue;

/// Le temps pendant lequel les changements qui suivent le premier sont groupés en une écriture par ressource.
pub const GROUPING: Duration = Duration::from_millis(20);

#[derive(Clone, Debug, PartialEq)]
pub enum KvpValue {
    Text(String),
    Integer(i64),
    Float(f64),
}

/// La table d'une ressource, partagée entre le fil des scripts (qui la lit et la change) et l'écrivain.
#[derive(Default)]
struct Table {
    keys: BTreeMap<String, KvpValue>,
    /// Le numéro du dernier changement, et celui de la version qui est sur le disque.
    version: u64,
    written: u64,
    /// Un ordre d'écriture de cette table est en route vers l'écrivain.
    in_flight: bool,
    /// La copie est en cours d'écriture, y compris lors d'une nouvelle tentative.
    writing: bool,
    /// La dernière écriture a échoué : pourquoi.
    failure: Option<String>,
    /// Une lecture incomplète ne doit jamais passer pour une partie neuve après redémarrage.
    unreadable: bool,
    preserved: bool,
}

impl Table {
    /// Le fichier est en retard sur la mémoire.
    fn to_write(&self) -> bool {
        self.version != self.written || self.failure.is_some()
    }
}

type Shared = Arc<Mutex<Table>>;

fn lock(t: &Shared) -> MutexGuard<'_, Table> {
    t.lock().unwrap_or_else(|e| e.into_inner())
}

/// Ce que le fil des scripts demande à l'écrivain.
enum Order {
    /// Cette table a changé.
    Write(String, Shared),
    /// Écrire ces tables tout de suite, puis dire si tout est sur le disque.
    Clear(Vec<(String, Shared)>, Sender<Result<(), String>>),
}

struct Writer {
    orders: Sender<Order>,
    thread: std::thread::JoinHandle<()>,
}

/// Le stockage d'un côté (client ou serveur).
pub struct Kvp {
    folder: Option<PathBuf>,
    /// Par ressource, ses clés ; une table se lit de son fichier à son premier usage.
    tables: RefCell<HashMap<String, Shared>>,
    /// Les recherches en cours (`StartFindKvp`) : les clés qui restent à rendre.
    searches: RefCell<HashMap<i64, VecDeque<String>>>,
    next: Cell<i64>,
    /// L'écrivain, lancé au premier changement à écrire.
    writer: RefCell<Option<Writer>>,
}

/// Un nom de ressource sûr pour un nom de fichier (les noms de dossier des ressources le sont déjà).
fn file(folder: &Path, resource: &str) -> PathBuf {
    let name: String = resource.chars().map(|c| if c.is_alphanumeric() || "-_.".contains(c) { c } else { '_' }).collect();
    folder.join(format!("{name}.json"))
}

/// Une simple consultation ne déplace pas le fichier. Une ressource qui choisit de réécrire
/// malgré l'erreur doit conserver l'original, même si le remplacement échoue ensuite.
fn preserve(path: &Path) -> Result<(), String> {
    let mut original = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) if is_absent(&e) => return Ok(()),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
    let mut side = path.as_os_str().to_owned();
    side.push(format!(".illisible-{stamp}"));
    let side = PathBuf::from(side);
    std::fs::File::create_new(&side).and_then(|mut copy| {
        std::io::copy(&mut original, &mut copy)?;
        copy.sync_all()
    }).map_err(|e| format!("{}: {e}", side.display()))?;
    tracing::warn!("{}", macca_locales::say("kvp_kept", &[&path.display(), &side.display()]));
    Ok(())
}

/// Pas de fichier, ou pas de dossier pour lui : Linux distingue les deux.
fn is_absent(e: &std::io::Error) -> bool {
    matches!(e.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory)
}

fn read_file(path: &Path) -> Table {
    let invalid = |why: &str| {
        tracing::warn!("{}", macca_locales::say("kvp_unreadable", &[&path.display(), &why]));
        Table { unreadable: true, ..Table::default() }
    };
    let bytes = match std::fs::read(path) {
        Ok(o) => o,
        Err(e) if is_absent(&e) => return Table::default(),
        Err(e) => return invalid(&e.to_string()),
    };
    let pairs = match decode(&bytes) {
        Ok(ScriptValue::Table(pairs)) => pairs,
        // Un fichier vide de clés s'écrit `[]` : une liste vide.
        Ok(ScriptValue::List(l)) if l.is_empty() => return Table::default(),
        Ok(_) => return invalid("not a JSON object"),
        Err(e) => return invalid(&e),
    };
    let count = pairs.len();
    let keys: BTreeMap<_, _> = pairs
        .into_iter()
        .filter_map(|(key, v)| {
            let key = key.as_text()?.to_owned();
            let ScriptValue::List(l) = v else { return None };
            if l.len() != 2 { return None; }
            let value = match (l.first().and_then(ScriptValue::as_text), l.get(1)) {
                (Some("s"), Some(v)) => KvpValue::Text(v.as_text()?.to_owned()),
                (Some("i"), Some(v)) => KvpValue::Integer(v.as_integer()?),
                (Some("f"), Some(v)) => KvpValue::Float(v.as_float()?),
                _ => return None,
            };
            Some((key, value))
        })
        .collect();
    if keys.len() != count {
        return Table { keys, ..invalid("invalid or duplicate key") };
    }
    Table { keys, ..Table::default() }
}

/// Le texte du fichier d'une table.
fn text_of(keys: &BTreeMap<String, KvpValue>) -> Result<String, String> {
    let pairs = keys
        .iter()
        .map(|(key, v)| {
            let (kind, value) = match v {
                KvpValue::Text(s) => ("s", ScriptValue::text(s)),
                KvpValue::Integer(i) => ("i", ScriptValue::Integer(*i)),
                KvpValue::Float(r) => ("f", ScriptValue::Float(*r)),
            };
            (ScriptValue::text(key), ScriptValue::List(vec![ScriptValue::text(kind), value]))
        })
        .collect::<Vec<_>>();
    encode(&ScriptValue::Table(pairs), Options { indented: true, sorted_keys: true })
}

/// Écrit le fichier d'une ressource : un fichier à côté, vidé sur le disque, puis renommé.
fn write_file(folder: &Path, resource: &str, text: &str) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let path = file(folder, resource);
    let new = path.with_extension("json.neuf");
    let written = std::fs::File::create(&new).and_then(|mut f| {
        f.write_all(text.as_bytes())?;
        // Sur le disque avant le renommage : après une coupure, le fichier est l'ancien ou le nouveau, entier.
        f.sync_all()
    });
    written.map_err(|e| format!("{}: {e}", new.display()))?;
    std::fs::rename(&new, &path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Écrit une table si son fichier est en retard. Ce que le fil des scripts change pendant l'écriture est noté et
/// repart à l'ordre suivant.
fn write_table(folder: &Path, resource: &str, table: &Shared) -> Result<(), String> {
    // (Une copie sous le verrou, le texte hors de lui : le fil des scripts n'attend que la copie.)
    let (keys, version) = {
        let mut t = lock(table);
        t.in_flight = false;
        if !t.to_write() {
            return Ok(());
        }
        t.writing = true;
        (t.keys.clone(), t.version)
    };
    let r = text_of(&keys).and_then(|text| write_file(folder, resource, &text));
    let mut t = lock(table);
    t.writing = false;
    match &r {
        Ok(()) => {
            t.written = t.written.max(version);
            t.unreadable = false;
            t.failure = None;
        }
        Err(e) => {
            if t.failure.as_ref() != Some(e) {
                tracing::warn!("{}", macca_locales::say("kvp_unwritten", &[&resource, &e]));
            }
            t.failure = Some(e.clone());
        }
    }
    r
}

fn run(folder: &Path, order: Order) {
    match order {
        Order::Write(resource, table) => {
            let _ = write_table(folder, &resource, &table);
        }
        Order::Clear(tables, response) => {
            let mut r = Ok(());
            for (resource, table) in &tables {
                if let Err(e) = write_table(folder, resource, table) {
                    r = Err(e);
                }
            }
            let _ = response.send(r);
        }
    }
}

/// Le fil de l'écrivain : jusqu'à ce que le stockage disparaisse.
fn write_in_background(folder: PathBuf, orders: Receiver<Order>) {
    while let Ok(first) = orders.recv() {
        let mut batch = vec![first];
        // Les changements qui suivent de près partent avec le premier ; une demande de vider n'attend pas.
        if matches!(batch[0], Order::Write(..)) {
            let end = Instant::now() + GROUPING;
            while let Some(rest) = end.checked_duration_since(Instant::now()) {
                match orders.recv_timeout(rest) {
                    Ok(order) => {
                        let clear = matches!(order, Order::Clear(..));
                        batch.push(order);
                        if clear {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        }
        batch.extend(orders.try_iter());
        // (Une table nommée deux fois dans le lot n'est écrite qu'une fois : la seconde la trouve à jour.)
        for order in batch {
            run(&folder, order);
        }
    }
}

impl Kvp {
    pub fn new(folder: Option<PathBuf>) -> Kvp {
        Kvp {
            folder,
            tables: RefCell::default(),
            searches: RefCell::default(),
            next: Cell::new(1),
            writer: RefCell::new(None),
        }
    }

    /// La table d'une ressource, lue de son fichier à son premier usage.
    fn table(&self, resource: &str) -> Shared {
        if let Some(t) = self.tables.borrow().get(resource) {
            return t.clone();
        }
        let table = match &self.folder {
            Some(d) => read_file(&file(d, resource)),
            None => Table::default(),
        };
        let t = Arc::new(Mutex::new(table));
        self.tables.borrow_mut().insert(resource.to_owned(), t.clone());
        t
    }

    fn with_table<R>(&self, resource: &str, f: impl FnOnce(&mut BTreeMap<String, KvpValue>) -> R) -> R {
        f(&mut lock(&self.table(resource)).keys)
    }

    /// Donne un ordre à l'écrivain (lancé au premier ordre). S'il ne peut pas l'être, l'ordre est fait ici.
    fn order(&self, order: Order) {
        let Some(folder) = &self.folder else { return };
        let mut writer = self.writer.borrow_mut();
        if writer.is_none() {
            let (orders, received_watch) = channel();
            let d = folder.clone();
            match std::thread::Builder::new().name("macca-kvp".into()).spawn(move || write_in_background(d, received_watch)) {
                Ok(thread) => *writer = Some(Writer { orders, thread }),
                Err(e) => tracing::warn!("{}", macca_locales::say("kvp_no_thread", &[&e])),
            }
        }
        let order = match writer.as_ref() {
            Some(e) => match e.orders.send(order) {
                Ok(()) => return,
                Err(std::sync::mpsc::SendError(order)) => order,
            },
            None => order,
        };
        run(folder, order);
    }

    /// Note un changement de la table (ou une écriture à réessayer) : un ordre d'écriture part, s'il n'y en a pas déjà
    /// un en route.
    fn note(&self, resource: &str, table: &Shared, change: bool) {
        if self.folder.is_none() {
            return;
        }
        let send = {
            let mut t = lock(table);
            if change {
                t.version += 1;
            }
            t.to_write() && !std::mem::replace(&mut t.in_flight, true)
        };
        if send {
            self.order(Order::Write(resource.to_owned(), table.clone()));
        }
    }

    /// Écrit ces tables tout de suite, si elles sont en retard, et attend la fin.
    fn wait(&self, tables: Vec<(String, Shared)>) -> Result<(), String> {
        if self.folder.is_none() {
            return Ok(());
        }
        let in_delay: Vec<(String, Shared)> = tables.into_iter().filter(|(_, t)| lock(t).to_write()).collect();
        if in_delay.is_empty() {
            return Ok(());
        }
        let (response, wait) = channel();
        self.order(Order::Clear(in_delay, response));
        wait.recv().unwrap_or_else(|_| Err("kvp: the writer thread has stopped".to_owned()))
    }

    /// Consultation sans attendre l'écrivain. La première lecture de la ressource charge sa table.
    pub(crate) fn status(&self, resource: &str) -> &'static str {
        if self.folder.is_none() { return "memory"; }
        let table = self.table(resource);
        let t = lock(&table);
        if t.unreadable { "unreadable" }
        else if t.failure.is_some() && !t.in_flight && !t.writing { "failed" }
        else if t.version != t.written { "pending" }
        else { "saved" }
    }

    /// `FlushResourceKvp` : attend que le fichier de la ressource soit à jour sur le disque (réessaie une écriture
    /// restée en échec) ; rend l'échec.
    pub fn clear(&self, resource: &str) -> Result<(), String> {
        let table = self.tables.borrow().get(resource).cloned();
        match table {
            Some(t) => self.wait(vec![(resource.to_owned(), t)]),
            None => Ok(()),
        }
    }

    /// Écrit tout ce qui attend, et attend la fin (l'arrêt du moteur).
    pub fn clear_all(&self) -> Result<(), String> {
        let tables: Vec<(String, Shared)> = self.tables.borrow().iter().map(|(n, t)| (n.clone(), t.clone())).collect();
        self.wait(tables)
    }

    fn before_change(&self, resource: &str, t: &mut Table) -> Result<(), String> {
        if t.unreadable && !t.preserved && let Some(folder) = &self.folder {
            preserve(&file(folder, resource))?;
            t.preserved = true;
        }
        Ok(())
    }

    pub fn place(&self, resource: &str, key: &str, value: KvpValue) -> Result<(), String> {
        let table = self.table(resource);
        let change = {
            let mut t = lock(&table);
            if t.keys.get(key) == Some(&value) {
                false
            } else {
                self.before_change(resource, &mut t)?;
                t.keys.insert(key.to_owned(), value);
                true
            }
        };
        self.note(resource, &table, change);
        Ok(())
    }

    pub fn read(&self, resource: &str, key: &str) -> Option<KvpValue> {
        self.with_table(resource, |t| t.get(key).cloned())
    }

    pub fn erase(&self, resource: &str, key: &str) -> Result<(), String> {
        let table = self.table(resource);
        let mut t = lock(&table);
        if t.keys.contains_key(key) {
            self.before_change(resource, &mut t)?;
        }
        let change = t.keys.remove(key).is_some();
        drop(t);
        self.note(resource, &table, change);
        Ok(())
    }

    /// `StartFindKvp` : une poignée sur les clés qui commencent par `prefix`, dans l'ordre.
    pub fn find(&self, resource: &str, prefix: &str) -> i64 {
        let keys = self.with_table(resource, |t| {
            t.keys().filter(|k| k.starts_with(prefix)).cloned().collect::<VecDeque<_>>()
        });
        let handle = self.next.get();
        self.next.set(handle + 1);
        self.searches.borrow_mut().insert(handle, keys);
        handle
    }

    /// `FindKvp` : la clé suivante, `None` à la fin.
    pub fn next(&self, handle: i64) -> Option<String> {
        self.searches.borrow_mut().get_mut(&handle).and_then(VecDeque::pop_front)
    }

    /// `EndFindKvp`.
    pub fn finish(&self, handle: i64) {
        self.searches.borrow_mut().remove(&handle);
    }
}

impl Drop for Kvp {
    /// La fin du moteur : tout ce qui attend est écrit avant que le stockage disparaisse.
    fn drop(&mut self) {
        let _ = self.clear_all();
        if let Some(e) = self.writer.get_mut().take() {
            drop(e.orders);
            let _ = e.thread.join();
        }
    }
}

/// Le dossier des valeurs gardées d'un côté (`client` ou `server`) ; l'ancien dossier du serveur (`serveur`, jusqu'au
/// 10/12/2026) est renommé une fois.
pub(crate) fn side_folder(root: &Path, server: bool) -> PathBuf {
    if !server {
        return root.join("client");
    }
    let folder = root.join("server");
    let old = root.join("serveur");
    if !folder.exists() && old.is_dir() {
        match std::fs::rename(&old, &folder) {
            Ok(()) => tracing::info!("{}", macca_locales::say("kvp_renamed", &[&old.display(), &folder.display()])),
            Err(e) => tracing::warn!("{}", macca_locales::say("kvp_not_renamed", &[&old.display(), &e])),
        }
    }
    folder
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Kvp {
        /// La dernière écriture de la ressource a échoué.
        fn in_failure(&self, resource: &str) -> bool {
            self.tables.borrow().get(resource).is_some_and(|t| lock(t).failure.is_some())
        }
    }

    #[test]
    fn inspecting_a_damaged_mission_twice_never_makes_it_look_new() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("mission.json");
        for damaged in [b"{".as_slice(), br#"{"credit":["i",1],"progression":["s"]}"#, br#"{"credit":["i",1,0]}"#] {
            std::fs::write(&path, damaged).unwrap();
            for _ in 0..2 {
                let kvp = Kvp::new(Some(d.path().to_path_buf()));
                assert_eq!(kvp.status("mission"), "unreadable");
                assert_eq!(kvp.status("independante"), "saved");
                assert_eq!(std::fs::read(&path).unwrap(), damaged);
            }
        }
        // Un script qui choisit explicitement d'écrire conserve le fichier précédent.
        let before = std::fs::read(&path).unwrap();
        let kvp = Kvp::new(Some(d.path().to_path_buf()));
        kvp.place("mission", "credit", KvpValue::Integer(2)).unwrap();
        kvp.clear("mission").unwrap();
        let backup = std::fs::read_dir(d.path()).unwrap().flatten()
            .find(|p| p.file_name().to_string_lossy().starts_with("mission.json.illisible-")).unwrap();
        assert_eq!(std::fs::read(backup.path()).unwrap(), before);
        assert_eq!(kvp.status("mission"), "saved");
        assert_eq!(Kvp::new(Some(d.path().to_path_buf())).read("mission", "credit"), Some(KvpValue::Integer(2)));
    }

    #[test]
    fn a_failed_save_and_a_memory_only_table_are_never_reported_as_saved() {
        assert_eq!(Kvp::new(None).status("essai"), "memory");
        let d = tempfile::tempdir().unwrap();
        let kvp = Kvp::new(Some(d.path().to_path_buf()));
        let blocked = d.path().join("essai.json.neuf");
        std::fs::create_dir(&blocked).unwrap();
        kvp.place("essai", "point", KvpValue::Integer(1)).unwrap();
        assert!(matches!(kvp.status("essai"), "pending" | "failed"));
        assert!(kvp.clear("essai").is_err());
        assert_eq!(kvp.status("essai"), "failed");
        std::fs::remove_dir(blocked).unwrap();
        kvp.place("essai", "point", KvpValue::Integer(1)).unwrap();
        assert!(matches!(kvp.status("essai"), "pending" | "saved"));
        kvp.clear("essai").unwrap();
        assert_eq!(kvp.status("essai"), "saved");
        assert_eq!(Kvp::new(Some(d.path().to_path_buf())).read("essai", "point"), Some(KvpValue::Integer(1)));
    }

    #[test]
    fn values_keep_their_kind_and_survive_at_session() {
        let d = tempfile::tempdir().unwrap();
        let kvp = Kvp::new(Some(d.path().to_path_buf()));
        kvp.place("sp-a", "favori:adder", KvpValue::Text("Adder".into())).unwrap();
        kvp.place("sp-a", "favori:bati", KvpValue::Integer(2)).unwrap();
        kvp.place("sp-a", "volume", KvpValue::Float(0.5)).unwrap();
        kvp.place("sp-b", "favori:adder", KvpValue::Text("autre".into())).unwrap();
        assert_eq!(kvp.read("sp-a", "favori:bati"), Some(KvpValue::Integer(2)));
        kvp.erase("sp-a", "volume").unwrap();
        // La fin de la partie : tout est écrit avant que le stockage disparaisse.
        drop(kvp);

        // Une autre partie : relu du fichier, chaque ressource avec ses clés.
        let reread = Kvp::new(Some(d.path().to_path_buf()));
        assert_eq!(reread.read("sp-a", "favori:adder"), Some(KvpValue::Text("Adder".into())));
        assert_eq!(reread.read("sp-a", "favori:bati"), Some(KvpValue::Integer(2)));
        assert_eq!(reread.read("sp-a", "volume"), None);
        assert_eq!(reread.read("sp-b", "favori:adder"), Some(KvpValue::Text("autre".into())));

        // La recherche par préfixe, dans l'ordre des clés.
        let p = reread.find("sp-a", "favori:");
        assert_eq!(reread.next(p).as_deref(), Some("favori:adder"));
        assert_eq!(reread.next(p).as_deref(), Some("favori:bati"));
        assert_eq!(reread.next(p), None);
        reread.finish(p);
        assert_eq!(reread.next(p), None);
    }

    /// Une valeur posée se relit tout de suite ; le fichier suit, au plus tard après le regroupement (ou `clear`).
    #[test]
    fn writes_are_done_in_background_and_grouped() {
        let d = tempfile::tempdir().unwrap();
        let kvp = Kvp::new(Some(d.path().to_path_buf()));
        for i in 0..500 {
            kvp.place("sp-a", &format!("cle:{i:03}"), KvpValue::Integer(i)).unwrap();
        }
        assert_eq!(kvp.read("sp-a", "cle:499"), Some(KvpValue::Integer(499)));
        // Le fichier arrive seul, sans `clear`.
        let path = d.path().join("sp-a.json");
        let start = Instant::now();
        while Kvp::new(Some(d.path().to_path_buf())).read("sp-a", "cle:499").is_none() {
            assert!(start.elapsed() < Duration::from_secs(10), "le fichier ne s'écrit pas");
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(path.is_file() && !path.with_extension("json.neuf").exists());
        // Un changement, puis `FlushResourceKvp` : sur le disque au retour.
        kvp.place("sp-a", "cle:000", KvpValue::Text("changée".into())).unwrap();
        kvp.clear("sp-a").unwrap();
        let reread = Kvp::new(Some(d.path().to_path_buf()));
        assert_eq!(reread.read("sp-a", "cle:000"), Some(KvpValue::Text("changée".into())));
        assert_eq!(reread.read("sp-a", "cle:250"), Some(KvpValue::Integer(250)));
    }

    /// L'ancien dossier du serveur passe une fois sous son nouveau nom ; un nouveau déjà là n'est jamais remplacé.
    #[test]
    fn old_server_folder_is_renamed_once() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("serveur")).unwrap();
        std::fs::write(d.path().join("serveur").join("sp-a.json"), b"{}").unwrap();
        assert_eq!(side_folder(d.path(), true), d.path().join("server"));
        assert!(d.path().join("server").join("sp-a.json").is_file() && !d.path().join("serveur").exists());
        std::fs::create_dir_all(d.path().join("serveur")).unwrap();
        side_folder(d.path(), true);
        assert!(d.path().join("serveur").is_dir(), "le nouveau dossier existe : l'ancien reste");
        assert_eq!(side_folder(d.path(), false), d.path().join("client"));
    }

    /// La même valeur réécrite, ou `FlushResourceKvp`, réessaie ; `FlushResourceKvp` rend l'échec.
    #[test]
    fn write_in_failure_retries() {
        let d = tempfile::tempdir().unwrap();
        let folder = d.path().join("kvp");
        // Un fichier à la place du dossier : l'écriture ne peut pas se faire.
        std::fs::write(&folder, b"pas un dossier").unwrap();
        let kvp = Kvp::new(Some(folder.clone()));
        kvp.place("sp-a", "a", KvpValue::Integer(1)).unwrap();
        assert!(kvp.clear("sp-a").is_err());
        assert_eq!(kvp.read("sp-a", "a"), Some(KvpValue::Integer(1)));
        assert!(kvp.in_failure("sp-a"));
        // Toujours impossible : la même valeur réessaie (et échoue encore).
        kvp.place("sp-a", "a", KvpValue::Integer(1)).unwrap();
        assert!(kvp.clear("sp-a").is_err());
        // Le dossier redevient possible : FlushResourceKvp écrit, la ressource n'est plus en échec.
        std::fs::remove_file(&folder).unwrap();
        kvp.clear("sp-a").unwrap();
        assert!(!kvp.in_failure("sp-a"));
        let reread = Kvp::new(Some(folder));
        assert_eq!(reread.read("sp-a", "a"), Some(KvpValue::Integer(1)));
        // Rien en retard : vider ne fait rien.
        kvp.clear("sp-b").unwrap();
    }

    #[test]
    fn without_folder_all_rest_in_memory() {
        let kvp = Kvp::new(None);
        kvp.place("sp-a", "a", KvpValue::Integer(1)).unwrap();
        assert_eq!(kvp.read("sp-a", "a"), Some(KvpValue::Integer(1)));
        assert_eq!(kvp.read("sp-b", "a"), None);
        assert!(kvp.writer.borrow().is_none());
    }
}
