//! Le catalogue des modèles du jeu, véhicules, personnages et armes, avec leur nom technique,
//! leur nom affiché en français et leur catégorie. Une liste par version du jeu, sous son nom public (du SDK, sinon `data/sample` : voir
//! `build.rs`) ; celle de la version qui tourne ([`choose`]), lue une fois ; les ressources la reçoivent par `GetModelCatalog` et
//! `GetAllVehicleModels` (le prélude).

use std::collections::HashMap;
use std::sync::OnceLock;

/// Un modèle du catalogue. Le nom ou le libellé est vide quand on ne le connaît pas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
    /// L'empreinte joaat du nom du modèle (celle de `GetHashKey`).
    pub hash: u32,
    pub name: &'static str,
    pub label: &'static str,
    pub category: &'static str,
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

/// Les lignes d'une liste : `hash<TAB>name[<TAB>libellé]<TAB>catégorie`. La première ligne (les titres) et une
/// ligne illisible sont laissées.
fn read(text: &'static str, with_label: bool) -> Vec<Model> {
    text
        .lines()
        .skip(1)
        .filter_map(|line| {
            let c: Vec<&'static str> = line.split('\t').collect();
            let hash = u32::from_str_radix(c.first()?.trim(), 16).ok()?;
            let name = c.get(1).copied().unwrap_or("").trim();
            let (label, category) = if with_label {
                (c.get(2).copied().unwrap_or("").trim(), c.get(3).copied().unwrap_or("").trim())
            } else {
                ("", c.get(2).copied().unwrap_or("").trim())
            };
            Some(Model { hash, name, label, category })
        })
        .collect()
}

/// L'empreinte du modèle qui porte ce code de 64 bits ([`crate::hash::code64`] de son nom) ; `None` : le catalogue ne le connaît pas.
pub fn hash_of(code: u64) -> Option<u32> {
    static CODES: OnceLock<HashMap<u64, u32>> = OnceLock::new();
    let codes = CODES.get_or_init(|| {
        let named = [Kind::Vehicles, Kind::Peds].into_iter().flat_map(list).filter(|m| !m.name.is_empty());
        named.map(|m| (crate::hash::code64(m.name.to_ascii_lowercase().as_bytes()), m.hash)).collect()
    });
    codes.get(&code).copied()
}

/// La liste du vestiaire de cette version ([`crate::clothes`]), telle qu'écrite.
pub(crate) fn clothes() -> &'static str {
    LISTS[CHOSEN.get().copied().unwrap_or(0)].1[3]
}

/// Les modèles d'un genre, dans l'ordre de leur liste.
pub fn list(kind: Kind) -> &'static [Model] {
    static READ: OnceLock<[Vec<Model>; 3]> = OnceLock::new();
    let [v, p, a] = READ.get_or_init(|| {
        let [v, p, a, _] = LISTS[CHOSEN.get().copied().unwrap_or(0)].1;
        [v, p, a].map(|text| read(text, true))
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
        assert!(LISTS.iter().all(|l| crate::game_version::valid(l.0) && l.1.iter().all(|t| t.lines().count() > if cfg!(full_models) { 100 } else { 0 })));
        assert!(LISTS.iter().enumerate().all(|(i, l)| LISTS[..i].iter().all(|k| k.0 != l.0)));
        assert_eq!((choose(FIRST), choose("9.9")), (None, Some(FIRST)), "une seule fois : la première demande tient");
    }

    #[test]
    fn read_lists() {
        let v = list(Kind::Vehicles);
        assert!(v.len() >= if cfg!(full_models) { 300 } else { 3 }, "{} véhicules", v.len());
        let streamer = v.iter().find(|m| m.name == "216cstreamer").expect("216cstreamer");
        assert_eq!((streamer.hash, streamer.label, streamer.category), (0x8316_534f, "Streamer 216-C", "avion"));
        assert!(v.iter().all(|m| !m.category.is_empty()));
        let p = list(Kind::Peds);
        assert!(p.len() >= if cfg!(full_models) { 2700 } else { 1 }, "{} personnages", p.len());
        assert!(p.iter().all(|m| !m.category.is_empty()));
        // Le nom affiché vient des textes du jeu, le nom technique d'un relevé : l'un peut manquer sans l'autre.
        let played = p.iter().find(|m| m.name == "player_story000_00").expect("player_story000_00");
        assert!(!played.label.is_empty() && played.label != played.name, "son nom affiché : {:?}", played.label);
        assert!(!cfg!(full_models) || p.iter().any(|m| m.label == "Mandy"), "Mandy, connue par son nom affiché");
        // Les armes : l'empreinte de leur définition `weaponspec_…`, avec leur nom français et leur catégorie.
        let a = list(Kind::Weapons);
        assert!(a.len() >= if cfg!(full_models) { 100 } else { 2 }, "{} armes", a.len());
        assert!(a.iter().all(|m| m.name.starts_with("weaponspec_") && !m.label.is_empty() && !m.category.is_empty()));
        let beats = a.iter().find(|m| m.name == "weaponspec_melee_bat_default").expect("la batte");
        assert_eq!((beats.label, beats.category), ("Batte de baseball", "Armes blanches"));
        assert_eq!(Kind::from("Vehicles"), Some(Kind::Vehicles));
        assert_eq!(Kind::from("voitures"), None);
    }
}
