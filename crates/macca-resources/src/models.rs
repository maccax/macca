//! Le catalogue des modèles du jeu, véhicules, personnages et armes, avec leur nom technique,
//! leur nom affiché en français et leur catégorie (du SDK, sinon `data/sample` : voir `build.rs`). Compilé dans le jeu, lu une
//! fois ; les ressources le reçoivent par `GetModelCatalog` et `GetAllVehicleModels` (le prélude).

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

const VEHICLES: &str = include_str!(env!("MACCA_VEHICLES"));
const PEDS: &str = include_str!(env!("MACCA_PEDS"));
const WEAPONS: &str = include_str!(env!("MACCA_WEAPONS"));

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

/// Les modèles d'un genre, dans l'ordre de leur liste.
pub fn list(kind: Kind) -> &'static [Model] {
    static LISTS: OnceLock<[Vec<Model>; 3]> = OnceLock::new();
    let [v, p, a] = LISTS.get_or_init(|| [read(VEHICLES, true), read(PEDS, true), read(WEAPONS, true)]);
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
        // Les noms affichés des textes du jeu, même pour un modèle dont le nom technique n'est pas encore connu.
        let lucia = p.iter().find(|m| m.name == "player_story000_00").expect("player_story000_00");
        assert_eq!(lucia.label, "Lucia");
        assert!(!cfg!(full_models) || p.iter().any(|m| m.name.is_empty() && m.label == "Mandy"), "Mandy, modèle encore anonyme");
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
