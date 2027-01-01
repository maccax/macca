//! Les fichiers du dossier `stream/` des ressources (modèles, textures, gestes) : inscrits dans le jeu par leur nom avant les premiers scripts, ouverts en mémoire
//! quand il vient chercher leurs octets. Sur le disque du joueur ils restent chiffrés.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use macca_game_api::call::Fill;
use macca_resources::added_clothes;
use macca_resources::added_places;
use macca_resources::added_vehicles::{is_ours, read};
use macca_resources::added_weapons;
use macca_game_api::joaat;
use macca_resources::hash::code64;
use macca_resources::interiors;
use macca_resources::pictures;
use macca_resources::map_changes::{MAX_FILE, MAX_FILES, is_list};
use macca_resources::stream::{HEAD, StreamFile, name_of};

use crate::game::{added_vehicles, loose_files, map_changes};
use crate::models;

/// Un fichier de types déclare des objets : ses modèles d'abord, puis lui, gardé en mémoire toute la partie.
const TYPES: &str = "ztyp";
/// Les murs solides d'un intérieur, au nom de son plan.
const WALLS: &str = ".zbn";
/// Les volumes d'un intérieur : où commence et finit chaque salle.
const VOLUMES: &str = ".zmt";
/// Ceux des cartes.
const MAPS: &str = ".zmap";

/// Où est un fichier donné au jeu.
#[derive(Clone)]
enum Kept {
    /// Tel quel, sur le disque : nos essais.
    #[cfg(test)]
    Plain(PathBuf),
    Sealed(PathBuf, [u8; 32]),
    /// Une carte que nous avons faite d'une liste.
    Made(Arc<[u8]>),
}

impl Kept {
    fn open(&self, size: usize) -> Result<Vec<u8>, String> {
        match self {
            #[cfg(test)]
            Kept::Plain(path) => std::fs::read(path).map_err(|e| e.to_string()),
            Kept::Made(bytes) => Ok(bytes.to_vec()),
            Kept::Sealed(path, key) => macca_sealed::open(&std::fs::read(path).map_err(|e| e.to_string())?, key, size as u64).map_err(|e| e.to_string()),
        }
    }
}

#[derive(Default)]
struct Stream {
    /// Par numéro : celui que le jeu nous redonne.
    kept: Vec<Kept>,
    /// Par nom dans le jeu : la ressource, et l'objet d'où il vient.
    names: HashMap<String, (String, PathBuf)>,
    /// Donnés avant que le jeu ait rangé les siens : ils entrent dès qu'il l'a fait, puis les véhicules de ces listes.
    early: Vec<(String, Vec<StreamFile>, Garages)>,
    /// Les dictionnaires dont les images passent devant celles du jeu, d'après les listes des ressources.
    first: HashSet<String>,
    /// Les fichiers de types que le jeu n'a pas encore chargés, et depuis quand.
    types: Vec<u32>,
    since: Option<Instant>,
    /// Les plans d'intérieur qu'ils déclarent, et le fichier de chacun, sans extension.
    plans: HashMap<u64, String>,
    /// Les modèles que cite chacun de ces plans, par le nom du fichier.
    furniture: HashMap<String, Vec<u64>>,
    /// Les cartes, et les listes d'objets à poser.
    maps: Vec<Coming>,
    /// Les listes d'objets déjà reçues, une par ressource et par chemin, et l'objet d'où chacune vient ; puis combien de fois on en a posé.
    lists: HashMap<(String, String), PathBuf>,
    placed: u32,
}

/// Une carte qui attend que le jeu connaisse ses modèles : il laisse de côté celui qu'il ne connaît pas.
struct Coming {
    resource: String,
    path: String,
    what: What,
    /// Ces modèles, par leur nom de 64 bits, et comment les dire.
    models: Vec<(u64, String)>,
    /// Les plans des intérieurs qu'elle pose : sans eux, elle ne part pas. Et si leurs objets sont déjà parmi ses modèles.
    rooms: Vec<u64>,
    furnished: bool,
    since: Instant,
    /// Quand regarder encore, et si la console a déjà dit ce qui manque.
    next: Instant,
    said: bool,
}
impl Coming {
    fn new(resource: &str, path: &str, what: What, models: Vec<(u64, String)>) -> Self {
        let now = Instant::now();
        Self { resource: resource.to_owned(), path: path.to_owned(), what, models, rooms: Vec::new(), furnished: false, since: now, next: now, said: false }
    }
}
enum What {
    Map(StreamFile),
    Places(Vec<u8>),
}

/// Des listes de véhicules, ouvertes : leur chemin et leur texte.
type Garages = Vec<(String, Vec<u8>)>;

static STREAM: Mutex<Option<Stream>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Stream) -> R) -> R {
    let mut stream: MutexGuard<Option<Stream>> = STREAM.lock().unwrap_or_else(|e| e.into_inner());
    f(stream.get_or_insert_with(Stream::default))
}

/// Le jeu demande ce fichier : ses octets, dans la place qu'il a préparée. Sur un fil à nous.
extern "C" fn fill(number: u64, to: *mut u8, size: usize) -> bool {
    let opened = std::panic::catch_unwind(|| {
        let kept = with(|s| s.kept.get(number as usize).cloned()).ok_or("unknown file")?;
        kept.open(size).and_then(|bytes| if bytes.len() == size { Ok(bytes) } else { Err(format!("{} bytes instead of {size}", bytes.len())) })
    });
    match opened.unwrap_or_else(|_| Err("panic".into())) {
        Ok(mut bytes) if !to.is_null() => {
            // SAFETY : la place a `size` octets, autant que le fichier.
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), to, size) };
            macca_resources::source::erase(&mut bytes);
            true
        }
        Ok(_) => false,
        Err(why) => {
            tracing::error!(target: "macca_bridge", "stream : le fichier {number} ne s'ouvre pas ({why})");
            false
        }
    }
}

/// Donne un fichier au jeu ; rend son numéro chez lui.
fn give(name: &str, head: [u8; HEAD], size: u64, kept: Kept) -> Result<u32, String> {
    let number = with(|s| {
        s.kept.push(kept);
        s.kept.len() - 1
    });
    let entered = loose_files::serve(&format!("{number}/{name}"), head, size, number as u64, Fill(fill))?;
    if name.ends_with(TYPES) || name.ends_with(VOLUMES) {
        if name.ends_with(VOLUMES) { loose_files::keep_volume(entered)? } else { loose_files::keep(entered)? }
        with(|s| {
            s.types.push(entered);
            s.since = Some(Instant::now());
        });
    }
    if with(|s| s.first.contains(name)) {
        loose_files::publish_pictures(name, entered)?;
    }
    Ok(entered)
}

/// Une ressource démarre : ses fichiers vont au jeu, ses listes à ce qui change ses cartes ou lui ajoute des véhicules et des vêtements. Rend ce qui n'est pas entré, et pourquoi.
pub fn enter(resource: &str, files: &[StreamFile]) -> Vec<String> {
    let (lists, files): (Vec<StreamFile>, Vec<StreamFile>) = files.iter().cloned().partition(|f| is_list(&f.path));
    let (mut problems, garages) = change_maps(resource, &lists);
    if files.is_empty() && garages.is_empty() {
        return problems;
    }
    if loose_files::ready() {
        problems.extend(give_all(resource, &files));
        problems.extend(add_vehicles(resource, &garages));
    } else {
        with(|s| s.early.push((resource.to_owned(), files, garages)));
    }
    problems
}

/// Après ses fichiers : la carrosserie d'un véhicule peut en être un.
fn add_vehicles(resource: &str, garages: &Garages) -> Vec<String> {
    garages.iter().map(|(path, text)| (path, added_vehicles::give(resource, text))).filter(|g| !g.1.is_empty()).map(|(path, why)| format!("{path}: {why}")).collect()
}

/// Elle s'arrête : les cartes qui arrivent ensuite sont de nouveau celles du jeu. Ses fichiers, eux, restent : le jeu les garde toute la partie.
pub fn leave(resource: &str) {
    map_changes::withdraw(resource);
}

/// Ses listes de cartes valent toutes ensemble, ou aucune : à moitié, une rue refaite serait pire que l'ancienne. Rend aussi celles de véhicules, ouvertes.
fn change_maps(resource: &str, lists: &[StreamFile]) -> (Vec<String>, Garages) {
    let mut garages = Garages::new();
    if lists.is_empty() {
        return (Vec::new(), garages);
    }
    let light = lists.iter().map(|f| f.size).sum::<u64>() <= MAX_FILES as u64;
    // Toutes se lisent, même après une fausse : une liste de véhicules ne pâtit pas d'une carte.
    let given = if light { lists.iter().map(|f| change_map(resource, f, &mut garages)).fold(Ok(()), Result::and) } else { Err(format!("its lists of objects of the game weigh more than {} MB", MAX_FILES >> 20)) };
    let why = match given {
        Ok(()) => map_changes::settle(resource),
        Err(why) => {
            map_changes::withdraw(resource);
            why
        }
    };
    (if why.is_empty() { Vec::new() } else { vec![why] }, garages)
}

/// Trop grosse pour une liste, elle ne s'ouvre pas : un fichier de `stream/` peut en faire soixante fois la taille.
fn change_map(resource: &str, f: &StreamFile, garages: &mut Garages) -> Result<(), String> {
    let why = if f.size > MAX_FILE as u64 {
        format!("more than {} MB", MAX_FILE >> 20)
    } else {
        match Kept::Sealed(f.object.clone(), f.key).open(f.size as usize) {
            Ok(text) if is_ours(&f.path, &text) => {
                // Ses scripts les connaissent dès leur première ligne ; le jeu, dès qu'il a lu les siens.
                if let Ok(all) = read(&text) {
                    macca_resources::models::add_vehicles(&all);
                }
                garages.push((f.path.clone(), text));
                String::new()
            }
            Ok(text) if added_clothes::is_ours(&f.path, &text) => {
                if let Ok(all) = added_clothes::read(&text) {
                    macca_resources::clothes::add(&all);
                }
                crate::game::added_clothes::give(resource, &text)
            }
            Ok(text) if added_weapons::is_ours(&f.path, &text) => {
                if let Ok(all) = added_weapons::read(&text) {
                    macca_resources::models::add_weapons(&all);
                }
                crate::game::added_weapons::give(resource, &text)
            }
            Ok(text) if added_places::is_ours(&f.path, &text) => place_later(resource, f, text),
            Ok(text) if pictures::is_ours(&f.path, &text) => match pictures::read(&text) {
                Ok(all) => {
                    with(|s| s.first.extend(all));
                    String::new()
                }
                Err(why) => why,
            },
            Ok(text) => map_changes::give(resource, &f.path, &text),
            Err(why) => why,
        }
    };
    if why.is_empty() { Ok(()) } else { Err(format!("{}: {why}", f.path)) }
}

/// Une liste d'objets à poser attend que le jeu connaisse leurs modèles. Comme un fichier, elle ne change plus une fois donnée.
fn place_later(resource: &str, f: &StreamFile, text: Vec<u8>) -> String {
    let models: BTreeMap<u64, String> = match added_places::read(&text) {
        Ok(all) => all.into_iter().map(|p| (code64(p.model.as_bytes()), p.model)).collect(),
        Err(why) => return why,
    };
    let key = (resource.to_owned(), f.path.clone());
    match with(|s| s.lists.get(&key).cloned()) {
        None => with(|s| {
            s.lists.insert(key, f.object.clone());
            s.maps.push(Coming::new(resource, &f.path, What::Places(text), models.into_iter().collect()));
        }),
        Some(object) if object == f.object => {}
        Some(_) => say(resource, &format!("{}: changed since you joined, join again to see it", f.path)),
    }
    String::new()
}

/// Ce qu'une ressource n'a pas eu, dans la console du joueur et dans le journal.
fn say(resource: &str, problem: &str) {
    tracing::warn!(target: "macca_bridge", "stream : {resource} : {problem}");
    macca_resources::console::add(&format!("[{resource}] {problem}"));
}

/// Donne au jeu les fichiers d'une ressource, sauf ses cartes : elles viennent quand il connaît leurs objets ([`turn`]).
fn give_all(resource: &str, files: &[StreamFile]) -> Vec<String> {
    let (maps, files): (Vec<StreamFile>, Vec<StreamFile>) = files.iter().cloned().partition(|f| name_of(&f.path).ends_with(MAPS));
    for f in maps {
        // Fermée, elle ne dit pas ses modèles : le jeu la prendra telle qu'elle est.
        let (models, rooms) = Kept::Sealed(f.object.clone(), f.key).open(f.size as usize).map(|bytes| (loose_files::posed(&bytes), interiors::posed(&bytes))).unwrap_or_default();
        let models = models.into_iter().map(|m| (m, format!("{m:016x}"))).collect();
        let path = f.path.clone();
        with(|s| s.maps.push(Coming { rooms, ..Coming::new(resource, &path, What::Map(f), models) }));
    }
    give_some(resource, &files)
}

/// Ceux qu'il a déjà ne changent pas : il garde un fichier toute la partie.
fn give_some(resource: &str, files: &[StreamFile]) -> Vec<String> {
    let mut files: Vec<(String, &StreamFile)> = files.iter().map(|f| (name_of(&f.path), f)).collect();
    files.sort_by_cached_key(|(name, _)| (name.ends_with(TYPES), name.clone()));
    let (start, mut entered, mut problems, mut walls) = (Instant::now(), 0, Vec::new(), Vec::new());
    for (name, f) in files {
        let known = with(|s| s.names.get(&name).cloned());
        match known {
            Some((_, object)) if object == f.object => continue,
            Some((owner, _)) if owner == resource => {
                problems.push(format!("{}: changed since you joined, join again to see it", f.path));
                continue;
            }
            Some((owner, _)) => {
                problems.push(format!("{}: {owner} already gave a file of this name", f.path));
                continue;
            }
            None => {}
        }
        let open = || Kept::Sealed(f.object.clone(), f.key).open(f.size as usize);
        let types = if name.ends_with(TYPES) { open().unwrap_or_default() } else { Vec::new() };
        match interiors::plans(&types).map_err(str::to_owned).and_then(|plans| give(&name, f.head, f.size, Kept::Sealed(f.object.clone(), f.key)).map(|_| plans)) {
            Ok(plans) => {
                entered += 1;
                if name.ends_with(WALLS) {
                    walls.extend(open().ok().and_then(|bytes| interiors::limits(&bytes)).map(|limits| (name.clone(), limits)));
                }
                if !plans.is_empty() {
                    let stem = name.rsplit_once('.').map_or(name.as_str(), |n| n.0).to_owned();
                    with(|s| s.furniture.insert(stem.clone(), interiors::furniture(&types)));
                    with(|s| s.plans.extend(plans.into_iter().map(|p| (p, stem.clone()))));
                }
                with(|s| s.names.insert(name, (resource.to_owned(), f.object.clone())));
            }
            Err(why) => problems.push(format!("{}: {why}", f.path)),
        }
    }
    // Après ses plans : des murs au nom d'un plan sont à sa pièce, les autres au monde.
    for (name, limits) in walls {
        let inside = with(|s| s.plans.contains_key(&code64(name.trim_end_matches(WALLS).as_bytes())));
        loose_files::walls(&name, limits, inside);
    }
    if entered > 0 {
        tracing::info!(target: "macca_bridge", "stream : {resource}, {entered} fichier(s) donnés au jeu en {:.0} ms", start.elapsed().as_secs_f64() * 1000.0);
    }
    problems
}

/// À chaque tour : ceux qui attendaient le jeu, puis ce que leurs fichiers de types déclarent.
pub fn turn() {
    let (early, types, maps) = with(|s| (!s.early.is_empty(), !s.types.is_empty(), !s.maps.is_empty()));
    // Un véhicule ou un vêtement ajouté entre bien après sa ressource : ce que le jeu n'a pas pris se dit alors, à son créateur aussi.
    for (resource, why) in added_vehicles::refusals().lines().filter_map(|l| l.split_once('\t')) {
        macca_resources::console::add(&format!("[{resource}] {why}"));
    }
    for (name, why) in loose_files::turn().lines().filter_map(|l| l.split_once('\t')) {
        if why.is_empty() {
            tracing::info!(target: "macca_bridge", "stream : {name} a pris la place de celui du jeu");
        } else {
            let owner = with(|s| s.names.get(name).map(|(resource, _)| format!("[{resource}] "))).unwrap_or_default();
            macca_resources::console::add(&format!("{owner}{name}: {why}"));
        }
    }
    if early && loose_files::ready() {
        for (resource, files, garages) in with(|s| std::mem::take(&mut s.early)) {
            for problem in give_all(&resource, &files).into_iter().chain(add_vehicles(&resource, &garages)) {
                say(&resource, &problem);
            }
        }
    }
    if types {
        let waiting: Vec<u32> = with(|s| s.types.clone()).into_iter().filter(|n| !loose_files::loaded(*n)).collect();
        if waiting.is_empty() {
            // Leurs modèles viennent d'entrer dans le registre du jeu : le nôtre est relu, sans attendre qu'un script en manque un.
            models::refresh();
            let since = with(|s| s.since.take()).map_or(0.0, |t| t.elapsed().as_secs_f64());
            tracing::info!(target: "macca_bridge", "stream : les objets déclarés sont connus du jeu, {since:.1} s après");
        }
        with(|s| s.types = waiting);
    }
    if maps && !early && loose_files::ready() {
        maps_turn(with(|s| s.types.is_empty()));
    }
}

/// Une carte attend que le jeu connaisse tous ses modèles ; au-delà, elle part telle quelle. D'une liste, ce qu'il connaît se pose dès que les objets des ressources sont déclarés, et le reste quand il vient :
/// un seul nom faux ne retient pas les autres. La console dit lesquels manquent.
fn maps_turn(declared: bool) {
    const PATIENCE: Duration = Duration::from_secs(45);
    const AGAIN: Duration = Duration::from_millis(500);
    let now = Instant::now();
    let (all, mut later): (Vec<Coming>, Vec<Coming>) = with(|s| std::mem::take(&mut s.maps)).into_iter().partition(|m| m.next <= now);
    for mut m in all {
        if !m.furnished {
            // Les plans viennent d'un autre fichier, lu entre-temps.
            let more: BTreeSet<u64> = with(|s| m.rooms.iter().filter_map(|room| s.furniture.get(s.plans.get(room)?)).flatten().copied().collect());
            m.furnished = !more.is_empty();
            m.models.extend(more.into_iter().map(|model| (model, format!("{model:016x}"))));
        }
        let missing = loose_files::unknown(&m.models.iter().map(|(code, _)| *code).collect::<Vec<_>>());
        let late = m.since.elapsed() >= PATIENCE;
        let (absent, known): (Vec<_>, Vec<_>) = std::mem::take(&mut m.models).into_iter().partition(|(code, _)| missing.contains(code));
        if late && !absent.is_empty() && !std::mem::replace(&mut m.said, true) {
            let names: Vec<&str> = absent.iter().map(|(_, name)| name.as_str()).take(10).collect();
            let after = if matches!(m.what, What::Map(_)) { "they will not be there" } else { "they wait for a resource that brings them" };
            say(&m.resource, &format!("{}: the game does not know {} of its models, {after}: {}", m.path, absent.len(), names.join(", ")));
        }
        let problems = match &m.what {
            What::Map(f) if absent.is_empty() && (m.rooms.is_empty() || declared) || late => {
                let problems = match rooms_ready(f, &m.rooms, &missing, declared) {
                    Ok(()) => give_some(&m.resource, std::slice::from_ref(f)),
                    Err(why) => vec![format!("{}: {why}", m.path)],
                };
                m.models.clear();
                problems
            }
            What::Places(list) if !known.is_empty() && (absent.is_empty() || declared) => {
                m.models = absent;
                place(&m.resource, &m.path, list, &known.iter().map(|(code, _)| *code).collect::<Vec<_>>())
            }
            _ => {
                m.models = absent.into_iter().chain(known).collect();
                Vec::new()
            }
        };
        for problem in problems {
            say(&m.resource, &problem);
        }
        if !m.models.is_empty() {
            m.next = now + AGAIN;
            later.push(m);
        }
    }
    with(|s| s.maps.extend(later));
}

/// Une carte qui pose des intérieurs part avec leurs plans, chargés et connus du jeu, ou pas du tout : il s'arrêterait net.
fn rooms_ready(f: &StreamFile, rooms: &[u64], missing: &[u64], declared: bool) -> Result<(), String> {
    if rooms.is_empty() {
        return Ok(());
    }
    let mut files = Vec::new();
    for room in rooms {
        let file = with(|s| s.plans.get(room).cloned()).ok_or_else(|| format!("it poses an interior ({room:016x}) that no .ztyp of the resources describes: it stays out"))?;
        if !declared || missing.contains(room) {
            return Err(format!("the game did not take the interiors of {file}.ztyp: it stays out"));
        }
        files.push(file);
    }
    files.sort_unstable();
    files.dedup();
    loose_files::needs_types(&name_of(&f.path), &files.iter().map(|file| joaat(file)).collect::<Vec<_>>())
}

/// Les objets d'une liste qui ont ces modèles : une carte par quartier, faite ici et donnée comme un fichier de la ressource.
fn place(resource: &str, path: &str, list: &[u8], models: &[u64]) -> Vec<String> {
    let rank = with(|s| {
        s.placed += 1;
        s.placed
    });
    let made = match loose_files::place(&format!("{resource}_{rank}"), list, models) {
        Ok(made) => made,
        Err(why) => return vec![format!("{path}: {why}")],
    };
    let (mut entered, mut problems) = (0, Vec::new());
    for (name, bytes) in made {
        let Some(head) = bytes.first_chunk::<HEAD>().copied() else { continue };
        match give(&name, head, bytes.len() as u64, Kept::Made(bytes.into())) {
            Ok(_) => entered += 1,
            Err(why) => problems.push(format!("{path}: {why}")),
        }
    }
    tracing::info!(target: "macca_bridge", "stream : {resource}, {path} : {entered} carte(s) faites et données au jeu");
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le jeu demande un numéro : le fichier s'ouvre dans sa place, entier ou pas du tout.
    #[test]
    fn a_file_opens_when_the_game_asks() {
        let folder = std::env::temp_dir().join(format!("macca-stream-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let (plain, key) = (vec![7u8; 5000], [3; 32]);
        let object = folder.join("coffre");
        std::fs::write(&object, macca_sealed::seal(&plain, &key, &[1; 16], 3).unwrap()).unwrap();
        let numbers: Vec<u64> = [Kept::Sealed(object.clone(), key), Kept::Sealed(object.clone(), [4; 32]), Kept::Plain(object.clone()), Kept::Sealed(folder.join("absent"), key)]
            .map(|k| with(|s| { s.kept.push(k); s.kept.len() as u64 - 1 }))
            .into();
        let mut place = vec![0u8; plain.len()];
        assert!(fill(numbers[0], place.as_mut_ptr(), place.len()) && place == plain);
        for number in &numbers[1..] {
            assert!(!fill(*number, place.as_mut_ptr(), place.len()));
        }
        assert!(!fill(numbers[0], place.as_mut_ptr(), 4000) && !fill(9999, place.as_mut_ptr(), place.len()));
        std::fs::remove_file(&object).unwrap();
        std::fs::remove_dir(&folder).unwrap();
    }

    /// Les listes d'une ressource valent ensemble : la première fausse les arrête toutes, et une trop grosse ne s'ouvre même pas.
    #[test]
    fn one_wrong_list_stops_them_all() {
        let list = |path: &str, size: u64| StreamFile { path: path.to_owned(), head: [0; HEAD], size, object: PathBuf::from("absent"), key: [3; 32] };
        assert_eq!(enter("essai", &[list("stream/a.json", 5 << 20), list("stream/b.json", 10)]), ["stream/a.json: more than 4 MB"]);
        let many: Vec<StreamFile> = (0..40).map(|k| list(&format!("stream/{k}.json"), 4 << 20)).collect();
        assert!(matches!(&enter("essai", &many)[..], [why] if why.contains("weigh more than 128 MB")));
        assert!(enter("essai", &[]).is_empty());
    }
}
