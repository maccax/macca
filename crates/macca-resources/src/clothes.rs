//! Le vestiaire du jeu : ses vêtements, ses coiffures, ses barbes, ses couleurs et ses tatouages, rangés par place sur le corps, sous le nom que le jeu
//! leur donne. Une liste par version du jeu (`games/<version>/lists/clothes.tsv`), lue une fois, au premier appel.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::{hash::joaat, models};

/// Un modèle et ses pièces : la première est le modèle, les autres ses couleurs. Sans nom de modèle, chaque pièce se suffit (une couleur, un tatouage).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    pub slot: &'static str,
    /// Le code de la place dans le jeu.
    code: u32,
    pub model: &'static str,
    /// La famille de sa couleur (`blonde`, `dyed`…), pour une coiffure teinte ou une couleur de cheveux ; vide sinon.
    pub color: &'static str,
    /// L'état à donner avec le kit.
    pub state: u32,
    pub kits: Vec<u32>,
}

impl Piece {
    /// Pour qui le modèle est fait, d'après son nom ; vide : pour tous, ou inconnu.
    pub fn gender(&self) -> &'static str {
        if self.model.contains("_mr1") {
            "male"
        } else if self.model.contains("_fr1") {
            "female"
        } else {
            ""
        }
    }
}

/// Une ligne : `place<TAB>modèle<TAB>couleur<TAB>état<TAB>kit kit…`, les numéros en hexadécimal. Le code d'une place est l'empreinte de son nom ; sinon elle s'écrit
/// `nom=code`. La première (les titres) et une ligne illisible sont laissées.
fn read(text: &'static str) -> Vec<Piece> {
    let hexa = |t: &str| u32::from_str_radix(t, 16).ok();
    text.lines()
        .skip(1)
        .filter_map(|line| {
            let mut c = line.split('\t');
            let (place, model, color, state) = (c.next()?, c.next()?, c.next()?, hexa(c.next()?)?);
            let (slot, code) = match place.split_once('=') {
                Some((name, code)) => (name, hexa(code)?),
                None => (place, joaat(place.as_bytes())),
            };
            let kits: Vec<u32> = c.next()?.split(' ').filter_map(hexa).collect();
            (!kits.is_empty()).then_some(Piece { slot, code, model, color, state, kits })
        })
        .collect()
}

pub fn list() -> &'static [Piece] {
    static READ: OnceLock<Vec<Piece>> = OnceLock::new();
    READ.get_or_init(|| read(models::clothes()))
}

/// Les places, dans l'ordre de la liste.
pub fn slots() -> Vec<&'static str> {
    let mut slots: Vec<&str> = list().iter().map(|p| p.slot).collect();
    slots.dedup();
    slots
}

/// Le nom d'une place d'après son code dans le jeu ; le code lui-même, en hexadécimal, si elle n'a pas de nom.
pub fn slot_name(code: u32) -> String {
    static NAMES: OnceLock<HashMap<u32, &'static str>> = OnceLock::new();
    let names = NAMES.get_or_init(|| list().iter().map(|p| (p.code, p.slot)).collect());
    names.get(&code).map_or_else(|| format!("{code:08x}"), |name| (*name).to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wardrobe_is_named_and_decent() {
        if !cfg!(full_models) {
            return;
        }
        let all = list();
        assert!(all.len() > 1500 && all.iter().map(|p| p.kits.len()).sum::<usize>() > 14_000, "{}", all.len());
        let slots = slots();
        for s in ["hair", "hairColor", "beard", "shoes", "tShirts", "hats", "makeupLipstick", "tattooBackFull"] {
            assert!(slots.contains(&s), "{s}");
        }
        assert_eq!(slots.iter().collect::<std::collections::HashSet<_>>().len(), slots.len(), "une place en deux morceaux");
        let bob = all.iter().find(|p| p.model.starts_with("player_story000_00_hairbob_fr1_001")).expect("le carré d'un personnage principal");
        assert_eq!((bob.slot, bob.gender(), bob.state, bob.kits.contains(&0xf2d7_5698)), ("hair", "female", 0x44e2_1c90, true));
        assert_eq!((slot_name(joaat(b"hair")), slot_name(0x36f7_8b53), slot_name(0x12)), ("hair".into(), "bags".into(), "00000012".into()));
        let blonde = |slot: &str| all.iter().filter(|p| p.slot == slot && p.color == "blonde").map(|p| p.kits.len()).sum::<usize>();
        assert!(blonde("hair") > 5 && blonde("hairColor") > 50 && blonde("shoes") == 0, "{} {}", blonde("hair"), blonde("hairColor"));
        // Ce que le jeu cache sous les vêtements, et les enfants, n'y entrent jamais.
        for word in ["genital", "nipple", "nude", "pubic", "pasties", "bondage", "_mk", "_fk", "gore"] {
            assert!(!all.iter().any(|p| p.model.contains(word)), "{word}");
        }
    }
}
