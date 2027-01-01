//! La préparation de ce que les joueurs reçoivent, hors du fil des scripts : les seuls fichiers du joueur (jamais un
//! `server_script`, même pris par un joker de `files`), leurs objets rangés par empreinte, le manifeste signé et son
//! trousseau. Un index garde chaque fichier : un fichier inchangé garde son objet, et le cache se refait à l'identique.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use macca_resources::added_clothes::{self, Clothes};
use macca_resources::added_places;
use macca_resources::added_vehicles::{self, Vehicles};
use macca_resources::added_weapons::{self, Weapons};
use macca_resources::manifest::{Manifest, path_on};
use macca_resources::map_changes::{self, MapChanges};
use macca_resources::pictures::{self, Changed};
use macca_resources::scriptings::Catalog;
use macca_resources::stream::{self, HEAD, HEAVIEST, Load};
use zeroize::Zeroizing;

use crate::keys::{ContentKey, Root, Keyring};
use crate::content::{Hash, Input, Kind, Limits, ContentManifest, SentResource, valid_path, valid_name};
use crate::identity::{self, ServerKey, server_key};
use crate::refusal::{from_hex, hex};
use crate::{lightening, object};

/// Les réglages de l'envoi, lus dans la configuration du serveur.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendSettings {
    /// `scripting_minifyClientScripts` : le code client allégé avant l'envoi (`lightening.rs`).
    pub lighten: bool,
    /// Le niveau de zstd.
    pub level: i32,
    /// Les fils qui scellent les objets en même temps.
    pub threads: usize,
    /// `web_contentMirrors` : où les joueurs trouvent aussi les objets.
    pub mirrors: Vec<String>,
    /// `web_contentWarnPercent` : à partir de quand un fichier de `stream/` se signale, en parts des plus lourds du jeu. Zéro : jamais.
    pub warn_percent: u32,
}

impl Default for SendSettings {
    fn default() -> SendSettings {
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        SendSettings { lighten: false, level: 12, threads: (cores / 2).clamp(1, 4), mirrors: Vec::new(), warn_percent: 100 }
    }
}

/// 32 octets chacune : un morceau pèse 128 Kio, la moitié d'une trame.
const KEYS_PER_PIECE: usize = 4096;

/// La convar de l'allègement (dans `config_sv.cfg` : `set scripting_minifyClientScripts 1`).
pub const CONVAR_LIGHTEN: &str = "scripting_minifyClientScripts";

/// Ce qu'a fait une préparation, pour le journal et les mesures.
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub resources: usize,
    pub files: usize,
    /// Les fichiers relus sur le disque (les autres : date et taille inchangées).
    pub read_files: usize,
    pub facts_objects: usize,
    pub resumed_objects: usize,
    /// Ce que pèsent les fichiers sur le disque du serveur.
    pub files_bytes: u64,
    /// Ce qui est envoyé, en clair (après l'allègement).
    pub sent_bytes: u64,
    /// Ce que pèsent les objets (compressés, chiffrés) : ce qu'un joueur neuf télécharge.
    pub objects_bytes: u64,
    pub duration: Duration,
    /// Ce qui n'est pas envoyé, et pourquoi.
    pub notes: Vec<String>,
}

/// Ce qui est prêt à servir aux joueurs : le manifeste signé, les clés, les objets.
pub struct Preparation {
    /// Les octets du manifeste du contenu, signés : à envoyer à chaque joueur qui se présente. Il ne donne rien à lire.
    pub manifest: Arc<[u8]>,
    /// Le même, lisible par le serveur.
    pub content: ContentManifest,
    /// Celles de la ressource qui porte l'écran de chargement : il se montre avant l'acceptation du joueur.
    door: Keyring,
    /// Toutes les autres : scripts, pages, sons, dossiers `stream/`.
    inside: Keyring,
    objects: HashMap<Hash, (PathBuf, u64)>,
    pub report: Report,
}

impl Preparation {
    /// Les clés de l'écran de chargement, encodées : tout ce qu'un joueur a tant qu'il n'est pas accepté. **Sur la connexion chiffrée seulement**, comme les autres.
    pub fn door_keys(&self) -> Zeroizing<Vec<u8>> {
        self.door.encode()
    }

    /// Toutes les clés de ce manifeste, pour un joueur **accepté** : refusé à l'entrée, il n'a du reste que du chiffré.
    pub fn keys(&self) -> Zeroizing<Vec<u8>> {
        self.all().encode()
    }

    /// Les mêmes, en morceaux qui tiennent chacun dans un message ; un au moins, même vide : il dit au joueur qu'il les a toutes.
    pub fn keys_in_pieces(&self) -> Vec<Zeroizing<Vec<u8>>> {
        self.all().pieces(KEYS_PER_PIECE)
    }

    fn all(&self) -> Keyring {
        let mut all = self.door.clone();
        all.join(&self.inside);
        all
    }

    /// Les octets d'un objet, **seulement s'il est à ce manifeste** (aucun fichier du serveur n'en a), relus et
    /// vérifiés contre son empreinte. `None` : pas au manifeste.
    pub fn object(&self, hash: &Hash) -> Option<Result<Vec<u8>, String>> {
        let (path, size) = self.objects.get(hash)?;
        Some(match std::fs::read(path) {
            Ok(o) if o.len() as u64 == *size && Hash::of(&o) == *hash => Ok(o),
            Ok(_) => Err(macca_locales::say("content_cache_damaged", &[&path.display()])),
            Err(e) => Err(format!("{} : {e}", path.display())),
        })
    }

    /// La taille d'un objet, **seulement s'il est à ce manifeste**.
    pub fn object_size(&self, hash: &Hash) -> Option<u64> {
        self.objects.get(hash).map(|(_, size)| *size)
    }

    /// Le même, sans le relire : pour qui l'a déjà vérifié ([`Preparation::open_object`]) et reprend un envoi en son milieu.
    pub fn open_known(&self, hash: &Hash) -> Option<std::io::Result<(std::fs::File, u64)>> {
        let (path, size) = self.objects.get(hash)?;
        Some(std::fs::File::open(path).map(|f| (f, *size)))
    }

    /// L'objet d'une empreinte de ce manifeste, ouvert dans le cache, vérifié par morceaux et ramené à son début, pour
    /// l'envoyer sans le tenir en mémoire. `None` : pas au manifeste. Le cache n'écrit jamais un objet en place : ce
    /// qui se lit ensuite est ce qui a été vérifié.
    pub fn open_object(&self, hash: &Hash) -> Option<Result<(std::fs::File, u64), String>> {
        let (path, size) = self.objects.get(hash)?;
        let open = || -> Result<std::fs::File, String> {
            use std::io::{Read, Seek};
            let error = |e: std::io::Error| format!("{} : {e}", path.display());
            let mut f = std::fs::File::open(path).map_err(error)?;
            let (mut h, mut read, mut buffer) = (blake3::Hasher::new(), 0u64, vec![0u8; 1 << 20]);
            loop {
                let n = f.read(&mut buffer).map_err(error)?;
                if n == 0 {
                    break;
                }
                read += n as u64;
                if read > *size {
                    break;
                }
                h.update(&buffer[..n]);
            }
            if read != *size || Hash(*h.finalize().as_bytes()) != *hash {
                return Err(macca_locales::say("content_cache_damaged", &[&path.display()]));
            }
            f.rewind().map_err(error)?;
            Ok(f)
        };
        Some(open().map(|f| (f, *size)))
    }
}

/// Un fichier de l'index.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Indexed {
    date: u64,
    size: u64,
    /// L'empreinte de ce qui est envoyé (après l'allègement).
    content: [u8; 32],
    object: Hash,
    object_size: u64,
    key_version: u32,
    sent_size: u64,
    /// Les premiers octets d'un fichier de `stream/`.
    head: Option<[u8; HEAD]>,
    /// Ce qu'un fichier de `stream/` pèse chez un joueur ; absent d'un index d'avant la 0.8.4.
    load: Option<Load>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ResourceIndex {
    version: u32,
    /// Les réglages et la clé qui ont fait ses objets ; les réglages seuls, dans un index d'avant la 0.5.1.
    made: String,
    files: BTreeMap<String, Indexed>,
}

/// L'index du cache : ce qui a été préparé, ressource par ressource.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Index {
    /// Les réglages de la dernière préparation.
    settings: String,
    resources: BTreeMap<String, ResourceIndex>,
}

const INDEX_HEADER: &str = "macca-content index 1";

impl Index {
    /// Lit l'index ; une ligne illisible est laissée (son fichier sera refait).
    fn read(path: &Path) -> Index {
        let Ok(text) = std::fs::read_to_string(path) else { return Index::default() };
        let mut lines = text.lines();
        let Some(settings) = lines.next().and_then(|l| l.strip_prefix(INDEX_HEADER)).map(str::trim) else {
            return Index::default();
        };
        let mut index = Index { settings: settings.to_owned(), resources: BTreeMap::new() };
        for line in lines {
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["R", name, version] => {
                    if let Ok(v) = version.parse() {
                        index.resources.entry((*name).to_owned()).or_default().version = v;
                    }
                }
                ["S", name, made] => index.resources.entry((*name).to_owned()).or_default().made = (*made).to_owned(),
                ["F", name, path, date, size, content, object, object_size, key_version, sent_size] => {
                    let read = (|| {
                        Some(Indexed {
                            date: date.parse().ok()?,
                            size: size.parse().ok()?,
                            content: from_hex(content)?,
                            object: Hash(from_hex(object)?),
                            object_size: object_size.parse().ok()?,
                            key_version: key_version.parse().ok()?,
                            sent_size: sent_size.parse().ok()?,
                            head: None,
                            load: None,
                        })
                    })();
                    if let Some(f) = read {
                        index.resources.entry((*name).to_owned()).or_default().files.insert((*path).to_owned(), f);
                    }
                }
                // Après la ligne de son fichier.
                ["H", name, path, head] => {
                    if let Some(f) = index.resources.get_mut(*name).and_then(|r| r.files.get_mut(*path)) {
                        f.head = from_hex(head);
                    }
                }
                // Sans le dernier nombre, une ligne d'avant la 0.8.4 : le fichier se regarde de nouveau.
                ["L", name, path, near, second, third, far, side, image, hidden] => {
                    let read = || Some(Load { hidden: hidden.parse().ok()?, triangles: [near.parse().ok()?, second.parse().ok()?, third.parse().ok()?, far.parse().ok()?], side: side.parse().ok()?, image: image.parse().ok()? });
                    if let Some(f) = index.resources.get_mut(*name).and_then(|r| r.files.get_mut(*path)) {
                        f.load = read();
                    }
                }
                _ => {}
            }
        }
        for r in index.resources.values_mut().filter(|r| r.made.is_empty()) {
            r.made.clone_from(&index.settings);
        }
        index
    }

    /// Écrit l'index, à côté puis renommé.
    fn write(&self, path: &Path) -> Result<(), String> {
        let mut text = format!("{INDEX_HEADER} {}\n", self.settings);
        for (name, r) in &self.resources {
            // `S`, `H` et `L` à part : un serveur plus ancien passe ces lignes.
            text.push_str(&format!("R\t{name}\t{}\nS\t{name}\t{}\n", r.version, r.made));
            for (c, f) in &r.files {
                text.push_str(&format!(
                    "F\t{name}\t{c}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                    f.date,
                    f.size,
                    hex(&f.content),
                    f.object.hex(),
                    f.object_size,
                    f.key_version,
                    f.sent_size
                ));
                if let Some(head) = &f.head {
                    text.push_str(&format!("H\t{name}\t{c}\t{}\n", hex(head)));
                }
                if let Some(Load { triangles: [a, b, d, e], side, image, hidden }) = f.load {
                    text.push_str(&format!("L\t{name}\t{c}\t{a}\t{b}\t{d}\t{e}\t{side}\t{image}\t{hidden}\n"));
                }
            }
        }
        let temporary = path.with_extension("txt.neuf");
        std::fs::write(&temporary, text).map_err(|e| format!("{} : {e}", temporary.display()))?;
        std::fs::rename(&temporary, path).map_err(|e| format!("{} : {e}", path.display()))
    }
}

/// Un fichier à envoyer.
#[derive(Clone, Debug)]
struct ToSend {
    path: String,
    complete: PathBuf,
    kind: Kind,
}

/// La liste des fichiers d'une ressource, sans doublon (sans la casse).
struct List {
    name: String,
    files: Vec<ToSend>,
    seen: HashSet<String>,
}

impl List {
    fn take(&mut self, path: String, complete: PathBuf, kind: Kind, notes: &mut Vec<String>) {
        if !valid_path(&path) {
            notes.push(macca_locales::say("content_path_refused", &[&self.name, &path]));
        } else if self.seen.insert(path.to_lowercase()) {
            self.files.push(ToSend { path, complete, kind });
        }
    }
}

/// Les fichiers qu'une ressource donne à ses joueurs, sans les scripts d'autres ressources ; les remarques disent ce
/// qui est laissé et pourquoi.
fn to_send(m: &Manifest, notes: &mut Vec<String>) -> Vec<ToSend> {
    let prefix = format!("{}/", m.name);
    let own = |s: &macca_resources::manifest::Script| s.name.strip_prefix(&prefix).map(str::to_owned);
    // Les scripts de données aussi restent au serveur : un joker de `files` les envoyait (22/12/2026).
    let server: HashSet<String> = m.server_scripts.iter().chain(&m.data_scripts).filter_map(own).map(|c| c.to_lowercase()).collect();
    let mut list = List { name: m.name.clone(), files: Vec::new(), seen: HashSet::new() };
    list.take(m.file.clone(), m.folder.join(&m.file), Kind::Manifest, notes);
    // Avant `files { }` : un joker qui les prendrait en ferait des fichiers de scripts.
    let refused = refused(m, notes);
    for (path, complete) in stream::files_of(&m.folder) {
        // Vu quand même : un joker de `files { }` ne l'enverra pas non plus.
        if refused.contains(&path) { _ = list.seen.insert(path.to_lowercase()) } else { list.take(path, complete, Kind::Stream, notes) }
    }
    for s in m.shared_scripts.iter().chain(&m.scripts_client) {
        if let Some(c) = own(s) {
            list.take(c, s.path.clone(), Kind::Code, notes);
        }
    }
    for s in &m.files {
        let Some(c) = own(s) else { continue };
        if server.contains(&c.to_lowercase()) && !list.seen.contains(&c.to_lowercase()) {
            notes.push(macca_locales::say("content_server_script", &[&m.name, &c]));
            continue;
        }
        list.take(c, s.path.clone(), Kind::File, notes);
    }
    // La page : son entrée, même si `files` ne la nomme pas (comme la couche l'ouvre).
    if let Some(page) = m.metadata("ui_page", 0).map(str::trim).filter(|p| !p.contains("://"))
        && let Some(c) = path_on(page)
        && !list.seen.contains(&c.to_lowercase())
        && !server.contains(&c.to_lowercase())
        && m.folder.join(&c).is_file()
    {
        list.take(c.clone(), m.folder.join(&c), Kind::File, notes);
    }
    list.files
}

/// Une liste du dossier `stream/` : son chemin et son texte.
type Listed = Vec<(String, Vec<u8>)>;

/// Les listes d'une sorte. Un fichier qui ne se lit pas se dira en le préparant.
fn listed(m: &Manifest, ours: fn(&str, &[u8]) -> bool) -> Listed {
    let all = stream::files_of(&m.folder).into_iter().filter(|f| map_changes::is_list(&f.0));
    all.filter_map(|(path, complete)| Some((path, std::fs::read(complete).ok()?))).filter(|(path, text)| ours(path, text)).collect()
}

/// Ce que des listes disent toutes ensemble ; ou celle qui est fausse, et pourquoi.
fn changes(files: &Listed) -> Result<MapChanges, (String, String)> {
    map_changes::folder(files.iter().map(|(path, text)| (path.as_str(), text.as_slice()))).map_err(|(path, why)| (path.to_owned(), why))
}
fn vehicles(files: &Listed) -> Result<Vehicles, (String, String)> {
    added_vehicles::folder(files.iter().map(|(path, text)| (path.as_str(), text.as_slice()))).map_err(|(path, why)| (path.to_owned(), why))
}
fn clothes(m: &Manifest, files: &Listed) -> Result<Clothes, (String, String)> {
    let all = added_clothes::folder(files.iter().map(|(path, text)| (path.as_str(), text.as_slice()))).map_err(|(path, why)| (path.to_owned(), why))?;
    match added_clothes::lost_picture(&all, in_stream(m)) {
        Some(why) => Err((files.first().map(|f| f.0.clone()).unwrap_or_default(), why)),
        None => Ok(all),
    }
}

/// Un fichier du dossier `stream/` de cette ressource, par le nom que le jeu lui donne.
fn in_stream(m: &Manifest) -> impl Fn(&str) -> Option<std::fs::File> {
    let there: HashMap<String, PathBuf> = stream::files_of(&m.folder).into_iter().map(|(path, complete)| (stream::name_of(&path), complete)).collect();
    move |name| std::fs::File::open(there.get(name)?).ok()
}

fn weapons(m: &Manifest, files: &Listed) -> Result<Weapons, (String, String)> {
    let all = added_weapons::folder(files.iter().map(|(path, text)| (path.as_str(), text.as_slice()))).map_err(|(path, why)| (path.to_owned(), why))?;
    match added_weapons::lost_model(&all, in_stream(m)) {
        Some(why) => Err((files.first().map(|f| f.0.clone()).unwrap_or_default(), why)),
        None => Ok(all),
    }
}

fn placed(files: &Listed) -> Result<usize, (String, String)> {
    added_places::folder(files.iter().map(|(path, text)| (path.as_str(), text.as_slice()))).map_err(|(path, why)| (path.to_owned(), why))
}

fn changed(m: &Manifest, files: &Listed) -> Result<Changed, (String, String)> {
    if files.is_empty() {
        return Ok(Changed::new());
    }
    pictures::folder(files.iter().map(|(path, text)| (path.as_str(), text.as_slice())), in_stream(m)).map_err(|(path, why)| (path.to_owned(), why))
}

/// Ce qu'une ressource ajoute au jeu ou y change, sous des noms qu'il garde toute la partie ; avec chacun, ce que la console en dit. Le même nom chez une autre, ou trop en tout, et rien de cette ressource ne
/// part : tous les joueurs voient la même chose.
fn claim<'a, N: Eq + std::hash::Hash>(taken: &mut HashMap<N, &'a str>, name: &'a str, own: Vec<(N, String)>, most: usize, [disputed, limit]: [&str; 2], notes: &mut Vec<String>) -> bool {
    if let Some((one, first)) = own.iter().find_map(|(v, said)| Some((said, taken.get(v)?))) {
        notes.push(macca_locales::say(disputed, &[&name, one, first]));
    } else if taken.len() + own.len() > most {
        notes.push(macca_locales::say(limit, &[&name, &(taken.len() + own.len()), &most]));
    } else {
        taken.extend(own.into_iter().map(|(v, _)| (v, name)));
        return true;
    }
    false
}

/// Les listes (`stream/*.json`) qui ne partent pas : une seule fausse, et aucune de sa sorte ne part. À moitié, une rue refaite serait pire que l'ancienne.
fn refused(m: &Manifest, notes: &mut Vec<String>) -> HashSet<String> {
    let (maps, garage, closet) = (listed(m, map_changes::is_ours), listed(m, added_vehicles::is_ours), listed(m, added_clothes::is_ours));
    let (walls, objects, armoury) = (listed(m, pictures::is_ours), listed(m, added_places::is_ours), listed(m, added_weapons::is_ours));
    let mut out = HashSet::new();
    let all = [
        ("content_map_refused", changes(&maps).err(), maps),
        ("content_vehicles_refused", vehicles(&garage).err(), garage),
        ("content_clothes_refused", clothes(m, &closet).err(), closet),
        ("content_weapons_refused", weapons(m, &armoury).err(), armoury),
        ("content_pictures_refused", changed(m, &walls).err(), walls),
        ("content_places_refused", placed(&objects).err(), objects),
    ];
    for (said, wrong, files) in all {
        if let Some((path, why)) = wrong {
            notes.push(macca_locales::say(said, &[&m.name, &path, &why]));
            out.extend(files.into_iter().map(|f| f.0));
        }
    }
    // Un nom que le jeu n'a pas : ce véhicule-là manquera chez les joueurs, les autres non. Une version du jeu plus récente que nos listes l'a peut-être : la liste part.
    for (vehicle, added) in vehicles(&listed(m, added_vehicles::is_ours)).unwrap_or_default() {
        for name in added_vehicles::unknown(&added) {
            notes.push(macca_locales::say("content_vehicles_unknown", &[&m.name, &vehicle, &name]));
        }
    }
    for (weapon, added) in &weapons(m, &listed(m, added_weapons::is_ours)).unwrap_or_default() {
        if added_weapons::unknown(added) {
            notes.push(macca_locales::say("content_weapons_unknown", &[&m.name, weapon]));
            continue;
        }
        for part in added_weapons::strange_parts(added) {
            notes.push(macca_locales::say("content_weapons_part", &[&m.name, weapon, &part]));
        }
    }
    out
}

/// Les listes de toutes les ressources, dans l'ordre où le jeu les range : par nom. Un même objet dans deux d'entre elles suit la première, et la console le dit. Ce qu'un joueur n'accepterait pas ne part
/// pas : la ressource et le chemin de ces listes reviennent.
fn together(catalog: &Catalog, names: &[String], notes: &mut Vec<String>) -> HashSet<(String, String)> {
    let (mut garage, mut closet, mut armoury, mut walls) = (HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
    let named = |own: Vec<String>| own.into_iter().map(|v| (v.clone(), v)).collect();
    let (mut total, mut objects, mut left, mut kept) = (0, 0, HashSet::new(), Vec::new());
    let mut names: Vec<&String> = names.iter().collect();
    names.sort_unstable();
    names.dedup();
    for name in names {
        let Some(m) = catalog.manifest(name) else { continue };
        let mut leave = |files: Listed| left.extend(files.into_iter().map(|f| (name.clone(), f.0)));
        let files = listed(m, added_vehicles::is_ours);
        if let Ok(own) = vehicles(&files)
            && !claim(&mut garage, name, named(own.into_keys().collect()), added_vehicles::MAX_VEHICLES, ["content_vehicles_disputed", "content_vehicles_limit"], notes)
        {
            leave(files);
        }
        let files = listed(m, added_clothes::is_ours);
        if let Ok(own) = clothes(m, &files)
            && !claim(&mut closet, name, named(own.into_keys().collect()), added_clothes::MAX_CLOTHES, ["content_clothes_disputed", "content_clothes_limit"], notes)
        {
            leave(files);
        }
        let files = listed(m, added_weapons::is_ours);
        if let Ok(own) = weapons(m, &files)
            && !claim(&mut armoury, name, named(own.into_keys().collect()), added_weapons::MAX_WEAPONS, ["content_weapons_disputed", "content_weapons_limit"], notes)
        {
            leave(files);
        }
        let files = listed(m, pictures::is_ours);
        if let Ok(own) = changed(m, &files)
            && !claim(&mut walls, name, own.into_iter().collect(), pictures::MAX_PICTURES, ["content_pictures_disputed", "content_pictures_limit"], notes)
        {
            leave(files);
        }
        let files = listed(m, added_places::is_ours);
        if let Ok(more) = placed(&files) {
            if objects + more > added_places::MAX_PLACES {
                notes.push(macca_locales::say("content_places_limit", &[name, &(objects + more), &added_places::MAX_PLACES]));
                leave(files);
            } else {
                objects += more;
            }
        }
        let files = listed(m, map_changes::is_ours);
        let Ok(changes) = changes(&files) else { continue };
        let more = map_changes::count(&changes);
        if total + more > map_changes::MAX_CHANGES {
            notes.push(macca_locales::say("content_map_limit", &[name, &(total + more), &map_changes::MAX_CHANGES]));
            leave(files);
            continue;
        }
        total += more;
        kept.push((name, changes));
    }
    let mut lost: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for (k, first, _) in map_changes::merge(kept.iter().map(|k| &k.1)).1 {
        *lost.entry((k, first)).or_default() += 1;
    }
    for ((k, first), n) in lost {
        notes.push(macca_locales::say("content_map_disputed", &[kept[k].0, &n, kept[first].0]));
    }
    left
}

fn nanoseconds(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64)
}

/// La date d'un fichier, en nanosecondes.
fn date(meta: &std::fs::Metadata) -> u64 {
    meta.modified().map_or(0, nanoseconds)
}

/// Deux écritures plus proches peuvent porter la même date : Windows les compte par pas d'une quinzaine de millisecondes, Linux de quatre à dix. En essai, large : un PC plein ne fausse rien.
const SAME_DATE: Duration = if cfg!(test) { Duration::from_secs(20) } else { Duration::from_millis(50) };

/// Le côté serveur de l'envoi : sa clé, son cache, ses réglages. Une préparation à la fois.
pub struct Shipping {
    key: ServerKey,
    root: Root,
    cache: PathBuf,
    settings: SendSettings,
    limits: Limits,
    /// Le numéro du dernier manifeste ; tenu pendant toute une préparation (une à la fois).
    last: Mutex<u64>,
    /// Les octets lus, puis ceux qui sont prêts, depuis le début de la préparation en cours.
    made: [AtomicU64; 2],
}

/// Ce qu'un fichier devient à la préparation.
enum Sort {
    /// Inchangé, son objet est là.
    Resumed(Indexed),
    /// À sceller sous cette version de clé : le contenu à envoyer, son empreinte, ce qu'il pèse sur le disque.
    Seal { sent: Zeroizing<Vec<u8>>, content: [u8; 32], date: u64, size: u64, key_version: Option<u32>, head: Option<[u8; HEAD]>, load: Option<Load> },
}

impl Shipping {
    /// Le serveur de `data` : sa clé `keys\server.key` (créée si elle manque, `identity.rs`) et son cache
    /// `cache\send`.
    pub fn open(data: &Path, settings: SendSettings) -> Result<Shipping, String> {
        let key = server_key(&data.join("keys").join(identity::FILE))?;
        crate::rename_old_folder(&data.join("cache").join("envoi"), &data.join("cache").join("send"));
        Ok(Shipping::new(key, &data.join("cache").join("send"), settings))
    }

    /// Avec une clé déjà lue, et ce dossier de cache.
    pub fn new(key: ServerKey, cache: &Path, settings: SendSettings) -> Shipping {
        let root = Root::from_seed(&key.seed());
        crate::rename_old_folder(&cache.join("objets"), &cache.join("objects"));
        Shipping { key, root, cache: cache.to_path_buf(), settings, limits: Limits::default(), last: Mutex::new(0), made: Default::default() }
    }

    /// Où en est la préparation en cours : les octets lus, puis ceux qui sont compressés et chiffrés. Sur tout fil.
    pub fn progress(&self) -> [u64; 2] {
        [0, 1].map(|k| self.made[k].load(Ordering::Relaxed))
    }

    /// Avec ces limites, pour un essai.
    #[cfg(test)]
    pub(crate) fn limited(self, limits: Limits) -> Shipping {
        Shipping { limits, ..self }
    }

    pub fn key(&self) -> &ServerKey {
        &self.key
    }

    fn object_path(&self, hash: &Hash) -> PathBuf {
        let h = hash.hex();
        self.cache.join("objects").join(&h[..2]).join(h)
    }

    fn present_object(&self, f: &Indexed) -> bool {
        std::fs::metadata(self.object_path(&f.object)).is_ok_and(|m| m.len() == f.object_size)
    }

    /// Les objets de cette ressource sont-ils faits pour la clé de ce serveur ? Un index d'avant la 0.5.1 ne le dit pas : un objet lisible par version de
    /// clé suffit à le savoir.
    fn ours(&self, name: &str, r: &ResourceIndex) -> bool {
        let mut seen = BTreeSet::new();
        r.files.values().all(|f| {
            if seen.contains(&(f.key_version, f.head.is_some())) {
                return true;
            }
            let Some(key) = object::key_of(&self.object_path(&f.object)) else { return true };
            seen.insert((f.key_version, f.head.is_some()));
            key == self.key_of(name, f.head.is_some(), f.key_version).identifier()
        })
    }

    fn key_of(&self, name: &str, streamed: bool, version: u32) -> ContentKey {
        if streamed { self.root.stream_key(name, version) } else { self.root.key(name, version) }
    }

    fn signature_settings(&self) -> String {
        format!("alleger={} niveau={} objet=1", u8::from(self.settings.lighten), self.settings.level)
    }

    /// Prépare l'envoi des ressources `names` du catalogue (celles qui tournent), dans cet ordre. Lit le disque et
    /// calcule : à faire hors du fil des scripts.
    pub fn prepare(&self, catalog: &Catalog, names: &[String]) -> Result<Preparation, String> {
        let start = Instant::now();
        let mut last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        self.made.iter().for_each(|n| n.store(0, Ordering::Relaxed));
        std::fs::create_dir_all(self.cache.join("objects")).map_err(|e| format!("{} : {e}", self.cache.display()))?;
        let index_path = self.cache.join("index.txt");
        let old = Index::read(&index_path);
        let settings = self.signature_settings();
        // Une clé remplacée (`keys\server.key` retiré : volée, ou un serveur copié) laisse au cache les objets de l'ancienne, qu'aucun joueur ne pourrait
        // lire. Au démarrage, les ressources arrivent en plusieurs préparations : chacune porte ce qui l'a faite.
        let made = format!("{settings} cle={}", hex(&self.root.key("", 0).identifier().0));
        let mut report = Report::default();
        let mut index = Index { settings, resources: old.resources.clone() };

        // Les fichiers de chaque ressource, et ce que chacune donne à ses joueurs (pour les `@other/path`).
        let mut lists: Vec<(String, Vec<ToSend>)> = Vec::new();
        let mut given: HashMap<String, HashSet<String>> = HashMap::new();
        for name in names {
            let Some(m) = catalog.manifest(name) else {
                report.notes.push(macca_locales::say("content_unknown", &[&name]));
                continue;
            };
            if !valid_name(name) || lists.iter().any(|(n, _)| n.eq_ignore_ascii_case(name)) {
                report.notes.push(macca_locales::say("content_name_refused", &[&name]));
                continue;
            }
            let list = to_send(m, &mut report.notes);
            given.insert(name.clone(), list.iter().map(|f| f.path.to_lowercase()).collect());
            lists.push((name.clone(), list));
        }
        let left = together(catalog, names, &mut report.notes);
        // Deux fichiers du même nom pour le jeu : il ne garde que le premier.
        let mut known: HashMap<String, String> = HashMap::new();
        for (name, list) in &mut lists {
            list.retain(|f| {
                if f.kind != Kind::Stream {
                    return true;
                }
                if map_changes::is_list(&f.path) {
                    return !left.contains(&(name.clone(), f.path.clone()));
                }
                match known.entry(stream::name_of(&f.path)) {
                    std::collections::hash_map::Entry::Occupied(first) => {
                        report.notes.push(macca_locales::say("content_stream_twice", &[&name, &f.path, first.get()]));
                        false
                    }
                    std::collections::hash_map::Entry::Vacant(place) => {
                        place.insert(format!("{name}/{}", f.path));
                        true
                    }
                }
            });
        }
        // Un script pris dans une autre ressource (`@other/path`) est joint aux fichiers de `other` que reçoivent les
        // joueurs, sauf un script serveur, qui ne sort jamais ; `other` doit tourner.
        let everywhere_server: HashSet<String> = catalog
            .manifests
            .values()
            .flat_map(|m| m.server_scripts.iter().chain(&m.data_scripts))
            .map(|s| s.path.to_string_lossy().replace('\\', "/").to_lowercase())
            .collect();
        let mut joints: Vec<(String, ToSend)> = Vec::new();
        for (name, _) in &lists {
            let Some(m) = catalog.manifest(name) else { continue };
            for s in m.shared_scripts.iter().chain(&m.scripts_client) {
                let Some((other, path)) = s.name.split_once('/') else { continue };
                if other == name.as_str() || given.get(other).is_some_and(|d| d.contains(&path.to_lowercase())) {
                    continue;
                }
                let server = everywhere_server.contains(&s.path.to_string_lossy().replace('\\', "/").to_lowercase());
                match given.get_mut(other) {
                    None => report.notes.push(macca_locales::say("content_other_stopped", &[&name, &other, &path])),
                    Some(_) if server => report.notes.push(macca_locales::say("content_other_server_script", &[&name, &other, &path])),
                    Some(_) if !valid_path(path) => {
                        let note = macca_locales::say("content_other_path_refused", &[&name, &other, &path]);
                        report.notes.push(note);
                    }
                    Some(d) => {
                        d.insert(path.to_lowercase());
                        report.notes.push(macca_locales::say("content_other_added", &[&name, &other, &path]));
                        let (path, complete) = (path.to_owned(), s.path.clone());
                        joints.push((other.to_owned(), ToSend { path, complete, kind: Kind::Code }));
                    }
                }
            }
        }
        for (other, joint) in joints {
            if let Some((_, list)) = lists.iter_mut().find(|(n, _)| *n == other) {
                list.push(joint);
            }
        }

        // Ressource par ressource (seuls ses contenus sont en mémoire à la fois) : ce que devient chaque fichier, sa
        // version (la suivante si un fichier change), le scellement de ses nouveaux objets, ses entrées.
        let mut resources = Vec::new();
        let (mut door, mut inside) = (Keyring::default(), Keyring::default());
        let mut objects = HashMap::new();
        for (name, list) in lists {
            let shows_loading = catalog.manifest(&name).is_some_and(|m| m.metadata("loadscreen", 0).is_some());
            if shows_loading && list.iter().any(|f| f.kind == Kind::Code) {
                report.notes.push(macca_locales::say("content_door_scripts", &[&name]));
            }
            let previous = old.resources.get(&name);
            // L'écran de chargement s'ouvre avant l'accueil : ses clés n'ouvrent rien de ce que la ressource était avant de l'être.
            let made = if shows_loading { format!("{made} door") } else { made.clone() };
            let settings_same = previous.is_some_and(|r| r.made == made || !shows_loading && r.made == index.settings && self.ours(&name, r));
            let mut change = previous.is_none() || !settings_same;
            let mut files = Vec::new();
            for f in list {
                let meta = match std::fs::metadata(&f.complete) {
                    Ok(m) if m.len() > if f.kind == Kind::Stream { self.limits.stream_file } else { self.limits.file } => {
                        report.notes.push(macca_locales::say("content_too_big", &[&name, &f.path, &m.len()]));
                        continue;
                    }
                    Ok(m) => m,
                    Err(e) => {
                        report.notes.push(macca_locales::say("content_unreadable", &[&name, &f.path, &e]));
                        continue;
                    }
                };
                let (d, size) = (date(&meta), meta.len());
                // Un fichier de `stream/` que `files { }` donnait aux scripts change de clé : il est refait.
                let before = previous.and_then(|p| p.files.get(&f.path)).filter(|p| settings_same && p.head.is_some() == (f.kind == Kind::Stream));
                if let Some(p) = before
                    && p.date == d
                    && p.size == size
                    && self.present_object(p)
                {
                    // Un index d'avant ne le savait pas : quelques lectures suffisent, sans relire le fichier entier.
                    let load = p.load.or_else(|| p.head.and_then(|_| std::fs::File::open(&f.complete).ok()).map(|mut file| stream::load(&f.path, &mut file)));
                    files.push((f, Sort::Resumed(Indexed { load, ..p.clone() })));
                    continue;
                }
                // Écrit à l'instant, il peut l'être encore sans changer ni de date ni de taille : sa date ne se retient pas, il se relira la prochaine fois.
                let d = if u128::from(nanoseconds(SystemTime::now()).abs_diff(d)) < SAME_DATE.as_nanos() { 0 } else { d };
                let raw = Zeroizing::new(std::fs::read(&f.complete).map_err(|e| format!("{} : {e}", f.complete.display()))?);
                report.read_files += 1;
                self.made[0].fetch_add(size, Ordering::Relaxed);
                // Les listes viennent d'être relues, toutes ensemble.
                if f.kind == Kind::Stream
                    && !map_changes::is_ours(&f.path, &raw)
                    && !added_vehicles::is_ours(&f.path, &raw)
                    && !added_clothes::is_ours(&f.path, &raw)
                    && !added_weapons::is_ours(&f.path, &raw)
                    && !pictures::is_ours(&f.path, &raw)
                    && !added_places::is_ours(&f.path, &raw)
                    && let Err(problem) = stream::check(&f.path, &raw[..raw.len().min(HEAD)], size).and_then(|()| stream::inspect(&f.path, &raw))
                {
                    report.notes.push(macca_locales::say(problem.text(), &[&name, &f.path]));
                    continue;
                }
                let head = if f.kind == Kind::Stream { raw.first_chunk::<HEAD>().copied() } else { None };
                let load = head.map(|_| stream::load(&f.path, &mut std::io::Cursor::new(raw.as_slice())));
                // L'allègement suit les règles de Lua : seulement les `.lua` (en JavaScript, `i--` n'est pas un
                // commentaire).
                let lua = f.path.rsplit('.').next().is_some_and(|x| x.eq_ignore_ascii_case("lua"));
                let sent = if f.kind == Kind::Code && lua && self.settings.lighten {
                    Zeroizing::new(lightening::lighten(&raw))
                } else {
                    raw
                };
                let content = *blake3::hash(&sent).as_bytes();
                let sort = match before {
                    Some(p) if p.content == content && self.present_object(p) => {
                        Sort::Resumed(Indexed { date: d, size, head, load, ..p.clone() })
                    }
                    // Le même contenu, son objet perdu : refait sous la même clé (le même objet).
                    Some(p) if p.content == content => {
                        Sort::Seal { sent, content, date: d, size, key_version: Some(p.key_version), head, load }
                    }
                    _ => {
                        change = true;
                        Sort::Seal { sent, content, date: d, size, key_version: None, head, load }
                    }
                };
                files.push((f, sort));
            }
            // Un fichier retiré change aussi la ressource, ou laissé pour la première fois ; laissé depuis toujours, il ne lui donne pas une nouvelle version à chaque démarrage.
            if let Some(p) = previous {
                let guards: BTreeSet<&str> = files.iter().map(|(f, _)| f.path.as_str()).collect();
                if p.files.keys().any(|c| !guards.contains(c.as_str())) {
                    change = true;
                }
            }
            let version = match previous {
                Some(p) if change => p.version.saturating_add(1),
                Some(p) => p.version,
                None => 1,
            };
            let mut facts = self.seal_all(&name, version, &files);

            let mut inputs = Vec::new();
            let mut indexes = BTreeMap::new();
            let mut views_versions = BTreeSet::new();
            let mut heavy: Vec<(u64, String)> = Vec::new();
            let mut hidden: Vec<String> = Vec::new();
            for (j, (f, sort)) in files.into_iter().enumerate() {
                let indexed = match sort {
                    Sort::Resumed(p) => {
                        report.resumed_objects += 1;
                        p
                    }
                    Sort::Seal { sent, content, date, size, key_version, head, load } => {
                        let (hash, object_size) = facts.remove(&j).unwrap_or_else(|| Err("objet perdu".to_owned()))?;
                        report.facts_objects += 1;
                        Indexed {
                            date,
                            size,
                            content,
                            object: hash,
                            object_size,
                            key_version: key_version.unwrap_or(version),
                            sent_size: sent.len() as u64,
                            head,
                            load,
                        }
                    }
                };
                let streamed = f.kind == Kind::Stream;
                let key = self.key_of(&name, streamed, indexed.key_version);
                if views_versions.insert((indexed.key_version, streamed)) {
                    if shows_loading && !streamed { door.add(key.clone()) } else { inside.add(key.clone()) }
                }
                if streamed && let Some((times, said)) = too_heavy(indexed.size, &indexed.load.unwrap_or_default(), self.settings.warn_percent) {
                    heavy.push((times, macca_locales::say("content_stream_heavy", &[&name, &f.path, &said])));
                }
                if streamed && indexed.load.is_some_and(|l| l.hidden > 0) {
                    hidden.push(stream::name_of(&f.path));
                }
                report.files += 1;
                report.files_bytes += indexed.size;
                report.sent_bytes += indexed.sent_size;
                if objects.insert(indexed.object, (self.object_path(&indexed.object), indexed.object_size)).is_none() {
                    report.objects_bytes += indexed.object_size;
                }
                inputs.push(Input {
                    path: f.path.clone(),
                    kind: f.kind,
                    hash: indexed.object,
                    object_size: indexed.object_size,
                    size: indexed.sent_size,
                    key: key.identifier(),
                    head: indexed.head.unwrap_or_default(),
                });
                indexes.insert(f.path, indexed);
            }
            // Les plus lourds d'abord ; le reste se compte.
            heavy.sort_by_key(|h| std::cmp::Reverse(h.0));
            let others = heavy.len().saturating_sub(HEAVY_LINES);
            report.notes.extend(heavy.into_iter().take(HEAVY_LINES).map(|h| h.1));
            if others > 0 {
                report.notes.push(macca_locales::say("content_stream_heavy_others", &[&name, &others]));
            }
            if !hidden.is_empty() {
                let more = if hidden.len() > HEAVY_LINES { ", …" } else { "" };
                report.notes.push(macca_locales::say("content_stream_hidden", &[&name, &hidden.len(), &format!("{}{more}", hidden[..hidden.len().min(HEAVY_LINES)].join(", "))]));
            }
            index.resources.insert(name.clone(), ResourceIndex { version, made, files: indexes });
            // Ce que la réserve d'un joueur refuserait (ses limites par défaut) se dit ici, au serveur.
            let sum: u64 = inputs.iter().filter(|e| e.kind != Kind::Stream).map(|e| e.size.max(e.object_size)).sum();
            if sum > self.limits.resource {
                report.notes.push(macca_locales::say("content_resource_limit", &[&name, &sum, &self.limits.resource]));
            }
            if inputs.len() > self.limits.files {
                report.notes.push(macca_locales::say("content_files_limit", &[&name, &inputs.len(), &self.limits.files]));
            }
            resources.push(SentResource { name, version, files: inputs });
        }
        report.resources = resources.len();
        if resources.len() > self.limits.resources {
            report.notes.push(macca_locales::say("content_resources_limit", &[&resources.len(), &self.limits.resources]));
        }
        let part = |streamed: bool| resources.iter().flat_map(|r| &r.files).filter(|f| (f.kind == Kind::Stream) == streamed).map(|f| f.size.max(f.object_size)).sum::<u64>();
        for (sum, most) in [(part(false), self.limits.server), (part(true), self.limits.stream)] {
            if sum > most {
                report.notes.push(macca_locales::say("content_server_limit", &[&most]));
            }
        }
        index.write(&index_path)?;

        // Le numéro : croissant, même d'un lancement à l'autre (l'heure, en millisecondes).
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        *last = (*last + 1).max(now);
        let content = ContentManifest { server: self.key.public(), number: *last, mirrors: self.settings.mirrors.clone(), resources };
        let manifest: Arc<[u8]> = content.signer(&self.key)?.into();
        report.duration = start.elapsed();
        Ok(Preparation { manifest, content, door, inside, objects, report })
    }

    /// Scelle les nouveaux objets d'une ressource, sur quelques fils, et les range dans le cache. Rend, par rang de
    /// fichier, l'empreinte et la taille de chaque objet fait.
    fn seal_all(&self, name: &str, version: u32, files: &[(ToSend, Sort)]) -> HashMap<usize, Result<(Hash, u64), String>> {
        // Deux fichiers au même contenu sous la même clé font le même objet : scellé une fois.
        let (mut to_seal, mut duplicates, mut seen) = (Vec::new(), Vec::new(), HashMap::new());
        for (j, (f, sort)) in files.iter().enumerate() {
            if let Sort::Seal { content, key_version, .. } = sort {
                match seen.entry((key_version.unwrap_or(version), f.kind == Kind::Stream, *content)) {
                    std::collections::hash_map::Entry::Occupied(first) => duplicates.push((j, *first.get())),
                    std::collections::hash_map::Entry::Vacant(place) => {
                        place.insert(j);
                        to_seal.push(j);
                    }
                }
            }
        }
        let mut facts = self.seal_those(name, version, files, &to_seal);
        for (j, first) in duplicates {
            let done = facts.get(&first).cloned().unwrap_or_else(|| Err("objet perdu".to_owned()));
            facts.insert(j, done);
        }
        facts
    }

    /// Scelle les fichiers `to_seal` (des rangs de `files`), sur quelques fils.
    fn seal_those(
        &self,
        name: &str,
        version: u32,
        files: &[(ToSend, Sort)],
        to_seal: &[usize],
    ) -> HashMap<usize, Result<(Hash, u64), String>> {
        let seal = |j: usize| -> Result<(Hash, u64), String> {
            let Sort::Seal { sent, key_version, .. } = &files[j].1 else { return Err(macca_locales::say("content_nothing_to_seal", &[])) };
            let key = self.key_of(name, files[j].0.kind == Kind::Stream, key_version.unwrap_or(version));
            let o = object::seal(sent, &key, self.settings.level)?;
            let hash = Hash::of(&o);
            let path = self.object_path(&hash);
            if !std::fs::metadata(&path).is_ok_and(|m| m.len() == o.len() as u64) {
                write_object(&path, &o)?;
            }
            self.made[1].fetch_add(sent.len() as u64, Ordering::Relaxed);
            Ok((hash, o.len() as u64))
        };
        let threads = self.settings.threads.max(1).min(to_seal.len());
        if threads <= 1 {
            return to_seal.iter().map(|&j| (j, seal(j))).collect();
        }
        let facts = Mutex::new(HashMap::new());
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(|| {
                    while let Some(&j) = to_seal.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                        let done = seal(j);
                        facts.lock().unwrap_or_else(|e| e.into_inner()).insert(j, done);
                    }
                });
            }
        });
        facts.into_inner().unwrap_or_else(|e| e.into_inner())
    }

    /// Prépare sur un fil à part (jamais sur celui des scripts) ; le résultat arrive par le canal rendu.
    pub fn prepare_in_background(self: &Arc<Self>, catalog: Arc<Catalog>, names: Vec<String>) -> Receiver<Result<Arc<Preparation>, String>> {
        let (send, received) = channel();
        let me = self.clone();
        // (Si le fil ne démarre pas, le canal se ferme avec lui : celui qui attend reçoit une erreur, jamais rien.)
        let _ = std::thread::Builder::new().name("macca-content".into()).spawn(move || {
            let _ = send.send(me.prepare(&catalog, &names).map(Arc::new));
        });
        received
    }

    /// Retire du cache l'objet de cette empreinte, trouvé abîmé à l'envoi ; la préparation suivante le refait à
    /// l'identique. Attend une préparation en cours. Rend vrai s'il a été retiré.
    pub fn forget_object(&self, hash: &Hash) -> bool {
        let _held = self.last.lock().unwrap_or_else(|e| e.into_inner());
        std::fs::remove_file(self.object_path(hash)).is_ok()
    }

    /// Retire du cache les objets que cette préparation ne cite plus (ceux d'anciennes versions). Rend leur nombre.
    pub fn cleanup(&self, keep: &Preparation) -> usize {
        let _held = self.last.lock().unwrap_or_else(|e| e.into_inner());
        let mut removed = 0;
        let Ok(folders) = std::fs::read_dir(self.cache.join("objects")) else { return 0 };
        for d in folders.flatten() {
            for f in std::fs::read_dir(d.path()).into_iter().flatten().flatten() {
                let name = f.file_name().to_string_lossy().into_owned();
                let cite = from_hex::<32>(&name).is_some_and(|h| keep.objects.contains_key(&Hash(h)));
                if !cite && std::fs::remove_file(f.path()).is_ok() {
                    removed += 1;
                }
            }
        }
        removed
    }
}

/// Les fichiers trop lourds qu'une ressource nomme un par un au démarrage.
const HEAVY_LINES: usize = 10;

/// Ce qui, dans un fichier de `stream/`, dépasse les plus lourds du jeu de tant pour cent : chaque nombre à côté du leur. Avec, en pour cent, ce qui dépasse le plus.
fn too_heavy(size: u64, load: &Load, percent: u32) -> Option<(u64, String)> {
    let mut out: Vec<(u64, String)> = Vec::new();
    let mut weigh = |own: u64, most: u64, said: &dyn Fn() -> String| {
        if percent > 0 && own.saturating_mul(100) > most.saturating_mul(u64::from(percent)) {
            out.push((own.saturating_mul(100) / most, said()));
        }
    };
    weigh(size, stream::HEAVY, &|| macca_locales::say("content_heavy_size", &[&(size >> 20), &(stream::HEAVY >> 20)]));
    for (level, (own, most)) in load.triangles.iter().zip(HEAVIEST.triangles).enumerate() {
        weigh(u64::from(*own), u64::from(most), &|| macca_locales::say("content_heavy_triangles", &[own, &(level + 1), &most]));
    }
    weigh(u64::from(load.side), u64::from(HEAVIEST.side), &|| macca_locales::say("content_heavy_side", &[&load.side, &HEAVIEST.side]));
    // Au mégaoctet : la même image pèse quelques octets de plus ou de moins selon l'outil qui la range.
    weigh(load.image, HEAVIEST.image.next_multiple_of(1 << 20), &|| macca_locales::say("content_heavy_image", &[&(load.image >> 20), &(HEAVIEST.image >> 20)]));
    let times = out.iter().map(|o| o.0).max()?;
    Some((times, out.into_iter().map(|o| o.1).collect::<Vec<_>>().join(" ; ")))
}

/// Écrit un objet dans le cache, à côté sous un nom à lui (deux écritures du même objet ne s'écrivent pas l'une dans
/// l'autre), puis renommé.
fn write_object(path: &Path, object: &[u8]) -> Result<(), String> {
    static WRITES: AtomicU64 = AtomicU64::new(0);
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{} : {e}", d.display()))?;
    }
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(format!(".{}-{}.neuf", std::process::id(), WRITES.fetch_add(1, Ordering::Relaxed)));
    let temporary = PathBuf::from(temporary);
    std::fs::write(&temporary, object).map_err(|e| format!("{} : {e}", temporary.display()))?;
    std::fs::rename(&temporary, path).or_else(|e| {
        let _ = std::fs::remove_file(&temporary);
        // Écrit entre-temps par un autre (le même objet) : il est là, c'est bon.
        if std::fs::metadata(path).is_ok_and(|m| m.len() == object.len() as u64) {
            Ok(())
        } else {
            Err(format!("{} : {e}", path.display()))
        }
    })
}
