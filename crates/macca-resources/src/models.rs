//! Le catalogue des modèles du jeu, véhicules, personnages et armes, avec leur nom technique, leur nom affiché en anglais et
//! en français, leur genre et leur famille. Une liste par version du jeu, sous son nom public (du SDK, sinon `data/sample` : voir
//! `build.rs`) ; celle de la version qui tourne ([`choose`]), lue une fois ; les ressources la reçoivent par `GetModelCatalog` et
//! `GetAllVehicleModels` (le prélude).

use std::collections::{BTreeMap, HashMap};
use std::sync::{OnceLock, RwLock};

/// Un modèle du catalogue. Le nom est vide quand on ne le connaît pas, les libellés quand le jeu n'en donne pas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
    /// L'empreinte joaat du nom du modèle (celle de `GetHashKey`).
    pub hash: u32,
    pub name: &'static str,
    /// Son nom affiché, en anglais puis en français.
    labels: [&'static str; 2],
    /// Son genre, un mot fixe en anglais (`sedan`), et la famille où il se range (`cars`).
    pub category: &'static str,
    pub family: &'static str,
}

impl Model {
    /// Son nom affiché dans cette langue (`fr`, `fr-CA`) ; en anglais dans les autres, et l'autre des deux quand celui-là manque.
    pub fn label(&self, language: &str) -> &'static str {
        spoken(self.labels, language)
    }
}

/// Le mot de cette langue, l'anglais d'abord ; l'autre quand celui-là manque.
fn spoken(labels: [&'static str; 2], language: &str) -> &'static str {
    let french = language.split('-').next() == Some("fr");
    let [first, second] = if french { [labels[1], labels[0]] } else { labels };
    if first.is_empty() { second } else { first }
}

/// Un lieu nommé de la carte, et tous les endroits où il se trouve (une banque a plusieurs agences).
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub name: &'static str,
    labels: [&'static str; 2],
    /// Un mot fixe en anglais : `shops`, `food`, `cars`…
    pub category: &'static str,
    pub spots: Vec<[f32; 3]>,
}

impl Place {
    pub fn label(&self, language: &str) -> &'static str {
        spoken(self.labels, language)
    }
}

/// Les lieux de la carte (`tools/game/places.py`), par ordre de nom.
pub fn places() -> &'static [Place] {
    static READ: OnceLock<Vec<Place>> = OnceLock::new();
    READ.get_or_init(|| {
        let spot = |s: &str| -> Option<[f32; 3]> { s.split(' ').filter_map(|n| n.parse().ok()).collect::<Vec<f32>>().try_into().ok() };
        let line = |l: &'static str| {
            let &[name, english, french, category, spots] = &l.split('\t').collect::<Vec<_>>()[..] else { return None };
            Some(Place { name, labels: [english, french], category, spots: spots.split(';').filter_map(spot).collect() })
        };
        LISTS[CHOSEN.get().copied().unwrap_or(0)].1[6].lines().skip(1).filter_map(line).filter(|p| !p.spots.is_empty()).collect()
    })
}

/// Une place où le jeu gare un véhicule : le point au sol, et le cap en degrés.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parking {
    pub at: [f32; 3],
    pub heading: f32,
    /// Un mot fixe en anglais : `ground`, `water` (un bateau), `air` (un hélicoptère, un avion).
    pub kind: &'static str,
}

/// Le côté d'une case de `parking.tsv`, en mètres.
const PARKING_CELL: f32 = 128.0;

/// Les places de parking à moins de `radius` mètres d'un point, la plus proche d'abord.
pub fn parking([x, y, z]: [f32; 3], radius: f32) -> Vec<Parking> {
    static CELLS: OnceLock<HashMap<(i32, i32), &'static str>> = OnceLock::new();
    let cells = CELLS.get_or_init(|| {
        let line = |l: &'static str| {
            let &[east, north, spots] = &l.split('\t').collect::<Vec<_>>()[..] else { return None };
            Some(((east.parse().ok()?, north.parse().ok()?), spots))
        };
        LISTS[CHOSEN.get().copied().unwrap_or(0)].1[7].lines().skip(1).filter_map(line).collect()
    });
    let rank = |v: f32| (v / PARKING_CELL).floor() as i32;
    let mut near = Vec::new();
    for cell in (rank(x - radius)..=rank(x + radius)).flat_map(|east| (rank(y - radius)..=rank(y + radius)).map(move |north| (east, north))) {
        for spot in cells.get(&cell).into_iter().flat_map(|spots| spots.split(';')) {
            let Ok([east, north, up, heading]) = <[f32; 4]>::try_from(spot.split(' ').filter_map(|n| n.parse().ok()).collect::<Vec<f32>>()) else { continue };
            let at = [cell.0 as f32 * PARKING_CELL + east / 10.0, cell.1 as f32 * PARKING_CELL + north / 10.0, up / 10.0];
            let far = (at[0] - x).powi(2) + (at[1] - y).powi(2) + (at[2] - z).powi(2);
            if far <= radius * radius {
                let kind = if spot.ends_with('w') { "water" } else if spot.ends_with('a') { "air" } else { "ground" };
                near.push((far, Parking { at, heading, kind }));
            }
        }
    }
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.into_iter().map(|(_, spot)| spot).collect()
}

/// Une porte de la carte : sa place, son genre, l'autre battant de la même entrée, et ce dont elle dépend.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Door {
    pub hash: u32,
    /// `None` : pas encore connue.
    pub at: Option<[f32; 3]>,
    /// Un mot fixe en anglais : `inside`, `outside`, `garage`, `sliding`, `barrier`, `unknown`.
    pub kind: &'static str,
    pub pair: Option<u32>,
    /// Sa couche de la carte, comme `RequestIpl` la prend : un nom, ou `0x…`. `None` : elle est toujours là.
    pub layer: Option<&'static str>,
}

/// Les portes de la carte, par ordre d'empreinte.
fn doors() -> &'static [Door] {
    static READ: OnceLock<Vec<Door>> = OnceLock::new();
    READ.get_or_init(|| {
        let line = |l: &'static str| {
            let &[hash, place, kind, pair, layer] = &l.split('\t').collect::<Vec<_>>()[..] else { return None };
            let at = <[f32; 3]>::try_from(place.split(' ').filter_map(|n| n.parse().ok()).collect::<Vec<f32>>()).ok();
            Some(Door { hash: u32::from_str_radix(hash, 16).ok()?, at, kind, pair: u32::from_str_radix(pair, 16).ok(), layer: Some(layer).filter(|l| !l.is_empty()) })
        };
        LISTS[CHOSEN.get().copied().unwrap_or(0)].1[8].lines().skip(1).filter_map(line).collect()
    })
}

pub fn door(hash: u32) -> Option<&'static Door> {
    let all = doors();
    all.binary_search_by_key(&hash, |d| d.hash).ok().map(|i| &all[i])
}

/// Comment un effet se lance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Way {
    /// En boucle, jusqu'à ce qu'on l'arrête.
    Looped,
    /// D'un seul coup.
    Once,
    /// Pas encore su.
    Unknown,
}

/// L'effet de cette empreinte ; `None` : le jeu n'en a pas de ce nom.
pub fn effect(hash: u32) -> Option<Way> {
    static READ: OnceLock<Vec<(u32, Way)>> = OnceLock::new();
    let all = READ.get_or_init(|| {
        let line = |l: &str| {
            let (hash, looped) = l.split_once('\t')?;
            Some((u32::from_str_radix(hash, 16).ok()?, match looped { "yes" => Way::Looped, "no" => Way::Once, _ => Way::Unknown }))
        };
        LISTS[CHOSEN.get().copied().unwrap_or(0)].1[9].lines().skip(1).filter_map(line).collect()
    });
    all.binary_search_by_key(&hash, |e| e.0).ok().map(|i| all[i].1)
}

/// Le jeu a un scénario de cette empreinte.
pub fn scenario(hash: u32) -> bool {
    static READ: OnceLock<Vec<u32>> = OnceLock::new();
    let all = READ.get_or_init(|| LISTS[CHOSEN.get().copied().unwrap_or(0)].1[10].lines().skip(1).filter_map(|l| u32::from_str_radix(l, 16).ok()).collect());
    all.binary_search(&hash).is_ok()
}

/// Une pièce d'arme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponPart {
    pub hash: u32,
    /// Vide : on ne connaît que son empreinte.
    pub name: &'static str,
    /// Un mot fixe en anglais : `barrel`, `magazine`, `sight`… Une arme porte une pièce au plus par emplacement.
    pub slot: &'static str,
    /// L'arme la porte quand on n'en demande pas d'autre.
    pub original: bool,
    labels: [&'static str; 2],
    /// Les noms, séparés par des espaces, dont un doit être monté pour que celle-ci se voie ; vide : rien.
    pub needs: &'static str,
    /// Une allure entière : les empreintes de ses pièces, en hexadécimal.
    holds: &'static str,
}

impl WeaponPart {
    pub fn label(&self, language: &str) -> &'static str {
        spoken(self.labels, language)
    }
}

/// Les pièces qui vont sur cette arme (`tools/game/weapon_parts.py`), par emplacement, celle d'origine d'abord ; pour une arme ajoutée, celles de l'originale. Vide : aucune connue.
pub fn weapon_parts(weapon: u32) -> &'static [WeaponPart] {
    static READ: OnceLock<HashMap<u32, Vec<WeaponPart>>> = OnceLock::new();
    let all = READ.get_or_init(|| {
        let (mut all, mut of): (HashMap<u32, Vec<WeaponPart>>, u32) = (HashMap::new(), 0);
        for l in LISTS[CHOSEN.get().copied().unwrap_or(0)].1[11].lines().skip(1) {
            if let Some(weapon) = l.strip_prefix('=').and_then(|h| u32::from_str_radix(h, 16).ok()) {
                of = weapon;
            } else if let &[part, slot, original, english, french, ref more @ ..] = &l.split('\t').collect::<Vec<_>>()[..] {
                let ((hash, name), more) = (named(part), |i: usize| more.get(i).copied().unwrap_or_default());
                all.entry(of).or_default().push(WeaponPart { hash, name, slot, original: original == "yes", labels: [english, french], needs: more(0), holds: more(1) });
            }
        }
        all
    });
    all.get(&original(weapon)).map_or(&[], Vec::as_slice)
}

/// Une pièce, par son nom ou par sa seule empreinte (`0x…`).
fn named(part: &'static str) -> (u32, &'static str) {
    match part.strip_prefix("0x").and_then(|h| u32::from_str_radix(h, 16).ok()) {
        Some(hash) => (hash, ""),
        None => (crate::hash::joaat(part.as_bytes()), part),
    }
}

/// Une finition d'arme : une couleur, un métal, un bois ou un camouflage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponFinish {
    /// `color`, `metal`, `wood` ou `camouflage`.
    pub kind: &'static str,
    /// `#1f1f1f`, de quoi la dessiner ; vide si le jeu n'en dit rien.
    pub color: &'static str,
    labels: [&'static str; 2],
    /// La pièce à donner, par zone qu'elle peint : `zone=pièce`, séparées par des espaces.
    pieces: &'static str,
}

impl WeaponFinish {
    pub fn label(&self, language: &str) -> &'static str {
        spoken(self.labels, language)
    }

    /// Sa pièce pour cette zone.
    fn piece(&self, zone: &str) -> Option<(u32, &'static str)> {
        self.pieces.split(' ').filter_map(|p| p.split_once('=')).find(|(z, _)| *z == zone).map(|(_, piece)| named(piece))
    }
}

/// Les noms d'une zone, en anglais et en français.
type Zone = (&'static str, [&'static str; 2]);

/// Les zones, celles de chaque arme, et les finitions, dans l'ordre où les montrer (`tools/game/weapon_parts.py`).
fn finishes() -> &'static (Vec<Zone>, HashMap<u32, &'static str>, Vec<WeaponFinish>) {
    static READ: OnceLock<(Vec<Zone>, HashMap<u32, &'static str>, Vec<WeaponFinish>)> = OnceLock::new();
    READ.get_or_init(|| {
        let mut all = (Vec::new(), HashMap::new(), Vec::new());
        for l in LISTS[CHOSEN.get().copied().unwrap_or(0)].1[12].lines().skip(1) {
            match l.split('\t').collect::<Vec<_>>()[..] {
                [zone, english, french] => all.0.push((zone.trim_start_matches('@'), [english, french])),
                [weapon, zones] => {
                    all.1.extend(u32::from_str_radix(weapon.trim_start_matches('='), 16).ok().map(|w| (w, zones)));
                }
                [_, kind, color, english, french, pieces] => all.2.push(WeaponFinish { kind, color, labels: [english, french], pieces }),
                _ => {}
            }
        }
        all
    })
}

/// Les zones de cette arme qui se peignent, avec leur nom à afficher. Vide : aucune.
pub fn finish_zones(weapon: u32, language: &str) -> Vec<(&'static str, &'static str)> {
    let (zones, weapons, _) = finishes();
    let of = weapons.get(&original(weapon)).copied().unwrap_or_default().split(' ');
    of.filter_map(|z| zones.iter().find(|(name, _)| *name == z)).map(|&(name, labels)| (name, spoken(labels, language))).collect()
}

/// Les finitions d'une zone de cette arme, chacune avec la pièce à donner (son empreinte ; son nom, vide s'il est inconnu).
pub fn weapon_finishes(weapon: u32, zone: &str) -> Vec<(&'static WeaponFinish, u32, &'static str)> {
    let (_, weapons, all) = finishes();
    if !weapons.get(&original(weapon)).is_some_and(|zones| zones.split(' ').any(|z| z == zone)) {
        return Vec::new();
    }
    all.iter().filter_map(|f| f.piece(zone).map(|(hash, name)| (f, hash, name))).collect()
}

/// La place d'une pièce sur cette arme : son emplacement, ou la zone qu'elle peint et sa sorte ; une arme en porte une par place, un métal et une couleur sur la même zone. Rien : elle n'y va
/// pas, ou nous ne la connaissons pas.
fn spot(weapon: u32, part: u32) -> Option<(&'static str, &'static str)> {
    if let Some(p) = weapon_parts(weapon).iter().find(|p| p.hash == part) {
        return Some((p.slot, ""));
    }
    let (_, weapons, all) = finishes();
    let zones = weapons.get(&original(weapon))?;
    let painted = |f: &WeaponFinish| f.pieces.split(' ').filter_map(|p| p.split_once('=')).find(|(z, piece)| named(piece).0 == part && zones.split(' ').any(|own| own == *z)).map(|(z, _)| (z, f.kind));
    all.iter().find_map(painted)
}

/// Cette pièce va-t-elle sur cette arme ?
pub fn fits(weapon: u32, part: u32) -> bool {
    spot(weapon, part).is_some()
}

/// Ce qu'un montage dit aux autres joueurs, au plus : `macca_sync::MAX_PARTS`, comparé par macca-game à la construction.
pub const MOST_PIECES: usize = 40;

/// Les pièces à monter : celles qu'on demande, celles que son créateur donne à une arme ajoutée, puis celles d'origine des emplacements qu'elles ne prennent pas. Le jeu, lui, ne met que la liste : une pièce donnée seule laissait
/// une arme invisible (25/12/2026). Une liste qui a la carcasse, ou une allure d'une seule pièce, est entière : les 181 montages du jeu sont faits ainsi, et onze
/// laissent exprès un emplacement vide.
pub fn mounted(weapon: u32, mut asked: Vec<u32>) -> Vec<u32> {
    let parts = weapon_parts(weapon);
    let slots = |asked: &[u32]| -> Vec<&str> { parts.iter().filter(|p| asked.contains(&p.hash)).map(|p| p.slot).collect() };
    if slots(&asked).iter().any(|slot| matches!(*slot, "frame" | "whole")) {
        return asked;
    }
    // Ce que le script demande passe devant ce que son créateur lui donne.
    let spots: Vec<_> = asked.iter().filter_map(|p| spot(weapon, *p)).collect();
    asked.extend(born_with(weapon).into_iter().filter(|p| !spot(weapon, *p).is_some_and(|s| spots.contains(&s))));
    let taken = slots(&asked);
    // Son créateur donne une carcasse : les autres emplacements restent à l'originale. Une allure entière, elle, a déjà tout.
    if taken.contains(&"whole") {
        return asked;
    }
    asked.extend(parts.iter().filter(|p| p.original && !taken.contains(&p.slot)).map(|p| p.hash));
    // Les autres joueurs n'en reçoivent que tant : les peintures passent après les pièces, sans quoi le canon manquait.
    if asked.len() > MOST_PIECES {
        asked.sort_by_key(|piece| !parts.iter().any(|p| p.hash == *piece));
    }
    asked
}

/// Le même montage, chaque allure entière remplacée par ses pièces : le jeu ne charge leurs modèles que pour une arme donnée à un personnage. Posée, elle restait invisible
/// (25/12/2026).
pub fn unfolded(weapon: u32, pieces: Vec<u32>) -> Vec<u32> {
    let held = |piece: u32| weapon_parts(weapon).iter().find(|p| p.hash == piece && !p.holds.is_empty()).map(|p| p.holds);
    let all = |piece: u32| held(piece).map_or_else(|| vec![piece], |holds| holds.split(' ').filter_map(|h| u32::from_str_radix(h, 16).ok()).collect());
    pieces.into_iter().flat_map(all).collect()
}

/// Celles de ce montage qui ne se verront pas : la pièce qu'elles demandent n'y est pas.
pub fn alone(weapon: u32, pieces: &[u32]) -> Vec<&'static WeaponPart> {
    let held = |name: &str| pieces.contains(&crate::hash::joaat(name.as_bytes()));
    weapon_parts(weapon).iter().filter(|p| !p.needs.is_empty() && pieces.contains(&p.hash) && !p.needs.split(' ').any(held)).collect()
}

/// Les portes à moins de `radius` mètres d'un point, la plus proche d'abord.
pub fn doors_near(here: [f32; 3], radius: f32) -> Vec<&'static Door> {
    let far = |at: [f32; 3]| (0..3).map(|i| (at[i] - here[i]).powi(2)).sum::<f32>();
    let mut near: Vec<_> = doors().iter().filter_map(|d| Some((far(d.at?), d))).filter(|(d, _)| *d <= radius * radius).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.into_iter().map(|(_, d)| d).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Vehicles,
    Peds,
    Weapons,
}

impl Kind {
    /// Le nom public du genre (`GetModelCatalog('vehicles')`).
    pub fn from(name: &str) -> Option<Kind> {
        match name.to_ascii_lowercase().as_str() {
            "vehicles" | "vehicle" => Some(Kind::Vehicles),
            "peds" | "ped" => Some(Kind::Peds),
            "weapons" | "weapon" => Some(Kind::Weapons),
            _ => None,
        }
    }
}

// Par version du jeu, sous son nom public : véhicules, personnages, armes (fait par `build.rs`).
include!(concat!(env!("OUT_DIR"), "/lists.rs"));

static CHOSEN: OnceLock<usize> = OnceLock::new();

/// Prend les listes de cette version du jeu. Une fois, avant toute ressource. `None` : elles y sont ; sinon, la version dont
/// les listes servent à leur place, la dernière arrivée : une version inconnue est d'habitude plus récente.
pub fn choose(version: &str) -> Option<&'static str> {
    let found = LISTS.iter().position(|l| l.0 == version);
    let used = *CHOSEN.get_or_init(|| found.unwrap_or(LISTS.len() - 1));
    (LISTS[used].0 != version).then_some(LISTS[used].0)
}

/// Les lignes d'une liste : empreinte, nom, nom affiché en anglais, en français, genre, famille. La première (les titres) et une ligne
/// illisible sont laissées.
fn read(text: &'static str) -> Vec<Model> {
    let line = |line: &'static str| {
        let c: Vec<&'static str> = line.split('\t').map(str::trim).collect();
        let &[hash, name, english, french, category, family] = &c[..] else { return None };
        Some(Model { hash: u32::from_str_radix(hash, 16).ok()?, name, labels: [english, french], category, family })
    };
    text.lines().skip(1).filter_map(line).collect()
}

/// L'empreinte du modèle qui porte ce code de 64 bits ([`crate::hash::code64`] de son nom) ; `None` : le catalogue ne le connaît pas.
pub fn hash_of(code: u64) -> Option<u32> {
    static CODES: OnceLock<HashMap<u64, u32>> = OnceLock::new();
    let codes = CODES.get_or_init(|| {
        let named = [Kind::Vehicles, Kind::Peds].into_iter().flat_map(list).filter(|m| !m.name.is_empty());
        named.map(|m| (crate::hash::code64(m.name.to_ascii_lowercase().as_bytes()), m.hash)).collect()
    });
    codes.get(&code).copied().or_else(|| ADDED.read().unwrap_or_else(|e| e.into_inner()).values().find(|m| crate::hash::code64(m.name.as_bytes()) == code).map(|m| m.hash))
}

/// Les véhicules que des ressources ajoutent au jeu ([`crate::added_vehicles`]), par leur empreinte.
static ADDED: RwLock<BTreeMap<u32, &'static Model>> = RwLock::new(BTreeMap::new());

/// Ceux-ci existent aussi, rangés comme leur original, et jusqu'à la fin du programme : le jeu garde les siens toute la partie.
pub fn add_vehicles(all: &crate::added_vehicles::Vehicles) {
    let mut added = ADDED.write().unwrap_or_else(|e| e.into_inner());
    for (name, v) in all {
        let (hash, like) = (crate::hash::joaat(name.as_bytes()), crate::hash::joaat(v.like.as_bytes()));
        let (category, family) = list(Kind::Vehicles).iter().find(|m| m.hash == like).map_or(("", ""), |m| (m.category, m.family));
        // Un nom ne se garde qu'une fois, même si sa ressource redémarre cent fois.
        if added.get(&hash).is_none_or(|m| m.category != category) {
            added.insert(hash, Box::leak(Box::new(Model { hash, name: Box::leak(name.clone().into_boxed_str()), labels: ["", ""], category, family })));
        }
    }
}

/// Les armes que des ressources ajoutent ([`crate::added_weapons`]), par leur empreinte ; avec chacune, celle de l'arme du jeu dont elle vient.
static ADDED_WEAPONS: RwLock<BTreeMap<u32, AddedWeapon>> = RwLock::new(BTreeMap::new());

struct AddedWeapon {
    like: u32,
    model: &'static Model,
    /// Les pièces qu'elle porte à sa naissance.
    parts: Vec<u32>,
}

/// Celles-ci existent aussi, rangées comme leur originale, et jusqu'à la fin du programme. Sans nom à elles, elles portent le sien.
pub fn add_weapons(all: &crate::added_weapons::Weapons) {
    let mut added = ADDED_WEAPONS.write().unwrap_or_else(|e| e.into_inner());
    for (name, w) in all {
        let hash = crate::hash::joaat(name.as_bytes());
        let from = list(Kind::Weapons).iter().find(|m| m.hash == w.like);
        let own = |m: &Model| w.title.as_deref().map_or_else(|| from.map_or(["", ""], |f| f.labels), |t| [t, t]) == m.labels;
        // Un nom ne se garde qu'une fois, même si sa ressource redémarre cent fois.
        let parts = w.parts.iter().map(|p| p.0).collect();
        if let Some(there) = added.get_mut(&hash).filter(|a| a.like == w.like && own(a.model)) {
            there.parts = parts;
        } else {
            let labels = w.title.clone().map_or_else(|| from.map_or(["", ""], |f| f.labels), |t| [&*Box::leak(t.into_boxed_str()); 2]);
            let (category, family) = from.map_or(("", ""), |m| (m.category, m.family));
            let model = Box::leak(Box::new(Model { hash, name: Box::leak(name.clone().into_boxed_str()), labels, category, family }));
            added.insert(hash, AddedWeapon { like: w.like, model, parts });
        }
    }
}

/// L'arme du jeu dont celle-ci vient ; elle-même, si elle est du jeu.
pub fn original(weapon: u32) -> u32 {
    ADDED_WEAPONS.read().unwrap_or_else(|e| e.into_inner()).get(&weapon).map_or(weapon, |w| w.like)
}

/// Les pièces que son créateur donne à cette arme ajoutée. Vide : aucune, ou une arme du jeu.
pub fn born_with(weapon: u32) -> Vec<u32> {
    ADDED_WEAPONS.read().unwrap_or_else(|e| e.into_inner()).get(&weapon).map_or_else(Vec::new, |w| w.parts.clone())
}

/// Ce modèle, s'il est de ce genre : l'un de ceux du jeu, ou un véhicule ou une arme qu'une ressource ajoute.
pub fn find(kind: Kind, hash: u32) -> Option<&'static Model> {
    let added = || match kind {
        Kind::Vehicles => ADDED.read().unwrap_or_else(|e| e.into_inner()).get(&hash).copied(),
        Kind::Weapons => ADDED_WEAPONS.read().unwrap_or_else(|e| e.into_inner()).get(&hash).map(|w| w.model),
        Kind::Peds => None,
    };
    list(kind).iter().find(|m| m.hash == hash).or_else(added)
}

/// Un modèle du jeu lui-même, pas celui d'une ressource.
pub fn is_games(kind: Kind, hash: u32) -> bool {
    list(kind).iter().any(|m| m.hash == hash)
}

/// Tous ceux de ce genre : ceux du jeu dans l'ordre de leur liste, puis les véhicules ou les armes que des ressources ajoutent.
pub fn all(kind: Kind) -> Vec<&'static Model> {
    let added: Vec<_> = match kind {
        Kind::Vehicles => ADDED.read().unwrap_or_else(|e| e.into_inner()).values().copied().collect(),
        Kind::Weapons => ADDED_WEAPONS.read().unwrap_or_else(|e| e.into_inner()).values().map(|w| w.model).collect(),
        Kind::Peds => Vec::new(),
    };
    list(kind).iter().chain(added).collect()
}

/// La liste du vestiaire de cette version ([`crate::clothes`]), telle qu'écrite.
pub(crate) fn clothes() -> &'static str {
    LISTS[CHOSEN.get().copied().unwrap_or(0)].1[3]
}

/// Les noms de ses pièces, de même.
pub(crate) fn clothes_names() -> &'static str {
    LISTS[CHOSEN.get().copied().unwrap_or(0)].1[4]
}

/// Les places du corps que le vestiaire ne montre pas : sang, bleus, cicatrices, boue, peinture. Un nom par ligne, son code est son empreinte.
pub(crate) fn body_slots() -> &'static str {
    LISTS[CHOSEN.get().copied().unwrap_or(0)].1[13]
}

/// Une tenue : son nom, ou son empreinte seule quand on ne connaît pas le nom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outfit {
    Name(String),
    Hash(u32),
}

/// Les tenues de ce modèle de personnage, dans l'ordre du jeu ; aucune quand la liste (`tools/game/outfits.py`) ne le connaît pas.
pub fn outfits(model: u32) -> Vec<Outfit> {
    static READ: OnceLock<HashMap<u32, &'static str>> = OnceLock::new();
    let line = |l: &'static str| l.split_once('\t').and_then(|(hash, names)| Some((u32::from_str_radix(hash, 16).ok()?, names)));
    let all = READ.get_or_init(|| LISTS[CHOSEN.get().copied().unwrap_or(0)].1[5].lines().skip(1).filter_map(line).collect());
    all.get(&model).into_iter().flat_map(|names| names.split(' ')).flat_map(outfits_of).collect()
}

/// `outfit_01~40` : quarante noms. Huit chiffres hexadécimaux : une empreinte.
fn outfits_of(written: &str) -> Vec<Outfit> {
    if let Some((first, last)) = written.split_once('~')
        && let Some((name, first)) = first.split_at_checked(first.len().saturating_sub(2))
        && let (Ok(first), Ok(last)) = (first.parse::<u8>(), last.parse::<u8>())
    {
        return (first..=last).map(|n| Outfit::Name(format!("{name}{n:02}"))).collect();
    }
    match u32::from_str_radix(written, 16) {
        Ok(hash) if written.len() == 8 => vec![Outfit::Hash(hash)],
        _ => vec![Outfit::Name(written.to_owned())],
    }
}

/// Les modèles du jeu d'un genre, dans l'ordre de leur liste.
pub fn list(kind: Kind) -> &'static [Model] {
    static READ: OnceLock<[Vec<Model>; 3]> = OnceLock::new();
    let [v, p, a] = READ.get_or_init(|| {
        let [v, p, a, ..] = LISTS[CHOSEN.get().copied().unwrap_or(0)].1;
        [v, p, a].map(read)
    });
    match kind {
        Kind::Vehicles => v,
        Kind::Peds => p,
        Kind::Weapons => a,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hash::joaat;

    #[test]
    fn each_name_known_gives_back_its_hash() {
        for kind in [Kind::Vehicles, Kind::Peds, Kind::Weapons] {
            for m in list(kind).iter().filter(|m| !m.name.is_empty()) {
                assert_eq!(joaat(m.name.as_bytes()), m.hash, "{kind:?} {} : empreinte fausse", m.name);
            }
        }
    }

    /// Une seule version choisie par programme : les essais restent sur la première.
    #[test]
    fn the_first_version_has_its_lists_and_the_choice_is_made_once() {
        use crate::game_version::FIRST;
        assert_eq!(LISTS[0].0, FIRST, "un joueur et un serveur qui ne disent rien jouent sur elle");
        assert!(LISTS.iter().all(|l| crate::game_version::valid(l.0) && l.1.iter().all(|t| t.lines().count() > if cfg!(full_models) { 90 } else { 0 })), "une liste vide ou coupée (la plus courte a 96 lignes : les places du corps)");
        assert!(LISTS.iter().enumerate().all(|(i, l)| LISTS[..i].iter().all(|k| k.0 != l.0)));
        assert_eq!((choose(FIRST), choose("9.9")), (None, Some(FIRST)), "une seule fois : la première demande tient");
    }

    #[test]
    fn every_place_is_somewhere() {
        let all = places();
        assert!(all.len() >= if cfg!(full_models) { 870 } else { 8 } && all.iter().all(|p| !p.label("en").is_empty() && !p.category.is_empty()), "{} lieux", all.len());
        assert!(all.iter().flat_map(|p| &p.spots).all(|s| s.iter().all(|x| x.abs() < 20_000.0)));
        let bank = all.iter().find(|p| p.name == "location_fleecabank").expect("la banque");
        assert_eq!((bank.label("fr"), bank.category, bank.spots.len(), bank.spots[0]), ("Fleeca Bank", "public", 8, [-941.9, -1102.5, 2.6]));
        let camp = all.iter().find(|p| p.name == "location_illegalcampsite").expect("le camp");
        assert_eq!((camp.label("fr"), camp.label("de")), ("Site de camping illégal", "Illegal Campsite"));
    }

    #[test]
    fn the_parking_spots_around_a_point_come_closest_first() {
        // Toute la carte : aucune place perdue, aucune hors du monde.
        let all = parking([0.0; 3], 30_000.0);
        assert!(all.len() >= if cfg!(full_models) { 35_000 } else { 100 } && all.iter().all(|p| p.at[0].abs() < 12_000.0 && p.at[1].abs() < 12_000.0 && (0.0..360.0).contains(&p.heading)), "{} places", all.len());
        let here = all[all.len() / 2];
        let near = parking(here.at, 150.0);
        let far = |p: &Parking| p.at.iter().zip(here.at).map(|(a, b)| (a - b).powi(2)).sum::<f32>().sqrt();
        assert!(near.iter().any(|p| far(p) < 0.01) && far(&near[0]) < 0.01, "la place elle-même d'abord");
        assert!(near.windows(2).all(|w| far(&w[0]) <= far(&w[1]) + 0.01) && near.iter().all(|p| far(p) <= 150.01));
        assert_eq!(near.len(), all.iter().filter(|p| far(p) <= 150.0).count(), "aucune oubliée au bord d'une case");
        assert_eq!(parking([0.0, 0.0, 9_000.0], 100.0), []);
        let of = |kind: &str| all.iter().filter(|p| p.kind == kind).count();
        let [ground, water, air] = if cfg!(full_models) { [30_000, 4_000, 150] } else { [100, 10, 1] };
        assert!(of("ground") > ground && of("water") > water && of("air") > air, "{} {} {}", of("ground"), of("water"), of("air"));
    }

    #[test]
    fn every_outfit_has_its_name_or_its_hash() {
        let guard = outfits(joaat(b"s_m_x_mc_policehelicopter_00"));
        assert_eq!(guard, (0..10).map(|n| Outfit::Name(format!("outfit_{n:02}"))).collect::<Vec<_>>());
        let four = outfits(joaat(b"ie_bvgng_m_00"));
        assert_eq!(four, [Outfit::Name("gangkolt1".to_owned()), Outfit::Name("gangkolt2".to_owned()), Outfit::Hash(0x7080_7905), Outfit::Hash(0x25bc_e37f)]);
        assert_eq!(outfits(5), [], "un modèle inconnu");
        let peds = list(Kind::Peds);
        let dressed = peds.iter().filter(|p| !outfits(p.hash).is_empty()).count();
        assert!(dressed >= if cfg!(full_models) { 2700 } else { 10 } && dressed * 100 >= peds.len() * 95, "{dressed} sur {}", peds.len());
    }

    #[test]
    fn read_lists() {
        let v = list(Kind::Vehicles);
        assert!(v.len() >= if cfg!(full_models) { 327 } else { 3 }, "{} véhicules", v.len());
        let streamer = v.iter().find(|m| m.name == "216cstreamer").expect("216cstreamer");
        assert_eq!((streamer.hash, streamer.label("fr"), streamer.category, streamer.family), (0x8316_534f, "Streamer 216-C", "plane", "aircraft"));
        let p = list(Kind::Peds);
        assert!(p.len() >= if cfg!(full_models) { 2714 } else { 10 }, "{} personnages", p.len());
        assert!(p.iter().filter(|m| !m.name.is_empty()).count() >= if cfg!(full_models) { 2480 } else { 10 }, "les noms techniques retrouvés");
        // Le nom affiché vient des textes du jeu, le nom technique de notre base : ils se répondent.
        let played = p.iter().find(|m| m.name == "player_story000_00").expect("player_story000_00");
        assert!(!played.label("en").is_empty() && played.label("en") != played.name, "son nom affiché : {:?}", played.label("en"));
        assert!(p.iter().any(|m| m.name == "cs_mandy" && m.label("en") == "Mandy"));
        assert!(p.iter().filter(|m| !m.label("fr").is_empty()).count() >= if cfg!(full_models) { 390 } else { 3 });
        // Les armes : l'empreinte de leur définition `weaponspec_…`, avec leur nom affiché.
        let a = list(Kind::Weapons);
        assert!(a.len() >= if cfg!(full_models) { 109 } else { 2 }, "{} armes", a.len());
        assert!(a.iter().all(|m| m.name.starts_with("weaponspec_") && !m.label("en").is_empty()));
        let bat = a.iter().find(|m| m.name == "weaponspec_melee_bat_default").expect("la batte");
        assert_eq!([bat.label("en"), bat.label("fr"), bat.label("fr-CA"), bat.label("de")], ["Baseball Bat", "Batte de baseball", "Batte de baseball", "Baseball Bat"]);
        assert_eq!(Kind::from("Vehicles"), Some(Kind::Vehicles));
        assert_eq!(Kind::from("voitures"), None);
    }

    /// Un genre et une famille sont des mots fixes, en anglais, que chaque ressource traduit : jamais un texte à afficher.
    #[test]
    fn each_model_has_its_category_and_its_family() {
        for kind in [Kind::Vehicles, Kind::Peds, Kind::Weapons] {
            for m in list(kind) {
                let fixed = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_lowercase() || b == b'_');
                assert!(fixed(m.category) && fixed(m.family), "{kind:?} {:08x} : {:?}, {:?}", m.hash, m.category, m.family);
            }
        }
    }
}
