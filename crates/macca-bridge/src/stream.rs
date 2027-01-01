//! Les fichiers du dossier `stream/` des ressources (modèles, textures, gestes) : inscrits dans le jeu par leur nom avant les premiers scripts, ouverts en mémoire
//! quand il vient chercher leurs octets. Sur le disque du joueur ils restent chiffrés.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;

use macca_game_api::call::Fill;
use macca_resources::added_clothes;
use macca_resources::added_vehicles::{is_ours, read};
use macca_resources::pictures;
use macca_resources::map_changes::{MAX_FILE, MAX_FILES, is_list};
use macca_resources::stream::{HEAD, StreamFile, name_of};

use crate::game::{added_vehicles, loose_files, map_changes};
use crate::models;

/// Un fichier de types déclare des objets : ses modèles d'abord, puis lui, gardé en mémoire toute la partie.
const TYPES: &str = "ztyp";

/// Où est un fichier donné au jeu.
#[derive(Clone)]
enum Kept {
    /// Tel quel, sur le disque : nos essais.
    #[cfg(test)]
    Plain(PathBuf),
    Sealed(PathBuf, [u8; 32]),
}

impl Kept {
    fn open(&self, size: usize) -> Result<Vec<u8>, String> {
        match self {
            #[cfg(test)]
            Kept::Plain(path) => std::fs::read(path).map_err(|e| e.to_string()),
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
    if name.ends_with(TYPES) {
        loose_files::keep(entered)?;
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

/// Donne au jeu les fichiers d'une ressource. Ceux qu'il a déjà ne changent pas : il garde un fichier toute la partie.
fn give_all(resource: &str, files: &[StreamFile]) -> Vec<String> {
    let mut files: Vec<(String, &StreamFile)> = files.iter().map(|f| (name_of(&f.path), f)).collect();
    files.sort_by_cached_key(|(name, _)| (name.ends_with(TYPES), name.clone()));
    let (start, mut entered, mut problems) = (Instant::now(), 0, Vec::new());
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
        match give(&name, f.head, f.size, Kept::Sealed(f.object.clone(), f.key)) {
            Ok(_) => {
                entered += 1;
                with(|s| s.names.insert(name, (resource.to_owned(), f.object.clone())));
            }
            Err(why) => problems.push(format!("{}: {why}", f.path)),
        }
    }
    if entered > 0 {
        tracing::info!(target: "macca_bridge", "stream : {resource}, {entered} fichier(s) donnés au jeu en {:.0} ms", start.elapsed().as_secs_f64() * 1000.0);
    }
    problems
}

/// À chaque tour : ceux qui attendaient le jeu, puis ce que leurs fichiers de types déclarent.
pub fn turn() {
    let (early, types) = with(|s| (!s.early.is_empty(), !s.types.is_empty()));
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
                tracing::warn!(target: "macca_bridge", "stream : {resource} : {problem}");
                macca_resources::console::add(&format!("[{resource}] {problem}"));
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
