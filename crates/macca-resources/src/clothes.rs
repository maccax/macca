//! Le vestiaire du jeu : ses vêtements, ses coiffures, ses barbes, ses couleurs et ses tatouages, rangés par place sur le corps, sous le nom que le jeu
//! leur donne. Une liste par version du jeu (du SDK, sinon `data/sample`), lue une fois, au premier appel.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{OnceLock, RwLock};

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

/// Les noms qu'un script donne à `SetPedClothes` (`tie_front_shrug_black_crochet`) : une ligne par pièce et couleur, `nom<TAB>sexe<TAB>kit<TAB>état`. Un même nom sert pour un homme
/// et pour une femme quand c'est le même article.
#[derive(Default)]
struct Names {
    /// Le sexe : 1 un homme, 0 une femme, `None` les deux.
    pieces: HashMap<&'static str, Vec<(Option<bool>, u32, u32)>>,
    names: HashMap<(u32, u32), &'static str>,
}

fn read_names(text: &'static str) -> Names {
    let hexa = |t: &str| u32::from_str_radix(t, 16).ok();
    let mut all = Names::default();
    for line in text.lines().skip(1) {
        let c: Vec<&'static str> = line.split('\t').collect();
        let [name, sex, kit, state, ..] = c[..] else { continue };
        let (Some(kit), Some(state)) = (hexa(kit), hexa(state)) else { continue };
        let male = match sex {
            "male" => Some(true),
            "female" => Some(false),
            _ => None,
        };
        all.pieces.entry(name).or_default().push((male, kit, state));
        all.names.entry((kit, state)).or_insert(name);
    }
    all
}

fn names() -> &'static Names {
    static READ: OnceLock<Names> = OnceLock::new();
    READ.get_or_init(|| read_names(models::clothes_names()))
}

impl Names {
    fn find(&self, name: &str, male: Option<bool>) -> Option<(u32, u32)> {
        let versions = self.pieces.get(name.trim().to_ascii_lowercase().as_str())?;
        let fits = |wanted: Option<bool>| versions.iter().find(|v| v.0 == wanted);
        let found = male.and_then(|m| fits(Some(m))).or_else(|| fits(None)).or(versions.first())?;
        Some((found.1, found.2))
    }
}

/// La couleur de cheveux de ce nom : `hair_color_bright_pink`. Toutes celles qui ont un nom commencent ainsi.
pub fn hair_color(name: &str) -> Option<u32> {
    let name = name.trim().to_ascii_lowercase();
    names().find(&name, None).filter(|_| name.starts_with("hair_color_")).map(|(kit, _)| kit)
}

/// Les vêtements que des ressources ajoutent au jeu ([`crate::added_clothes`]), par leur empreinte. Comme chez le jeu, ils restent jusqu'à la fin.
static ADDED: RwLock<BTreeMap<u32, &'static str>> = RwLock::new(BTreeMap::new());
/// L'état ordinaire d'une pièce : le seul que l'on nomme d'un vêtement ajouté, les autres sont ceux de son original.
const ORDINARY: u32 = 0x44e2_1c90;

/// Ces vêtements se nomment comme ceux du jeu, dès la première ligne des scripts.
pub fn add(all: &crate::added_clothes::Clothes) {
    let mut added = ADDED.write().unwrap_or_else(|e| e.into_inner());
    for name in all.keys() {
        added.entry(joaat(name.as_bytes())).or_insert_with(|| Box::leak(name.clone().into_boxed_str()));
    }
}

/// La pièce (kit, état) de ce nom, faite pour ce corps ; à défaut celle qui va aux deux, puis celle de l'autre.
pub fn named(name: &str, male: Option<bool>) -> Option<(u32, u32)> {
    let ours = || Some(joaat(name.trim().to_ascii_lowercase().as_bytes())).filter(|kit| ADDED.read().unwrap_or_else(|e| e.into_inner()).contains_key(kit)).map(|kit| (kit, ORDINARY));
    names().find(name, male).or_else(ours)
}

/// Le nom d'une pièce ; `None` : elle n'en a pas chez nous.
pub fn name_of(kit: u32, state: u32) -> Option<&'static str> {
    names().names.get(&(kit, state)).copied().or_else(|| ADDED.read().unwrap_or_else(|e| e.into_inner()).get(&kit).copied())
}

/// Le nom d'une place d'après son code dans le jeu ; le code lui-même, en hexadécimal, si elle n'a pas de nom.
pub fn slot_name(code: u32) -> String {
    static NAMES: OnceLock<HashMap<u32, &'static str>> = OnceLock::new();
    let names = NAMES.get_or_init(|| models::body_slots().lines().skip(1).map(|name| (joaat(name.as_bytes()), name)).chain(list().iter().map(|p| (p.code, p.slot))).collect());
    names.get(&code).map_or_else(|| format!("{code:08x}"), |name| (*name).to_owned())
}

/// Si une pièce à cette place est un vêtement ou un bijou, et non une partie du corps : une couleur, un tatouage, une coiffure, une corpulence.
pub fn is_worn(code: u32) -> bool {
    const BODY: [&str; 21] = [
        "armpitHair", "beard", "bodyHair", "bodyShape", "brows", "chestHair", "chin", "chops", "eyes", "fingernails", "hair", "heads", "lashes", "legHair", "makeup", "mustache", "skinTone", "stubble", "tattoo",
        "teeth", "toenails",
    ];
    static WORN: OnceLock<HashSet<u32>> = OnceLock::new();
    let worn = |slot: &str| matches!(slot, "hairAccs" | "teethAccs") || !BODY.iter().any(|part| slot.starts_with(part));
    WORN.get_or_init(|| list().iter().filter(|p| worn(p.slot)).map(|p| p.code).collect()).contains(&code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_boot_is_worn_and_a_haircut_is_not() {
        let is = |slot: &str| is_worn(joaat(slot.as_bytes()));
        for slot in ["boots", "necklaces", "hairAccs", "teethAccs", "piercingInvLip", "hats", "watches"] {
            assert!(is(slot), "{slot}");
        }
        // Une place inconnue reste où le jeu la met.
        for slot in ["hair", "hairColor", "beard", "tattooArmSleeveLt", "bodyShapeWeight", "eyes", "teeth", "makeupLipstick", "skinTone", "blood_head", "bodyUppers"] {
            assert!(!is(slot), "{slot}");
        }
        assert!(is_worn(0x36f7_8b53), "les sacs, dont la place n'a pas l'empreinte de son nom");
    }

    #[test]
    fn a_name_gives_the_piece_made_for_this_body() {
        let all = read_names("name\tsex\tkit\tstate\nbody_armor_brown\tfemale\t4f08b5c2\t44e21c90\nbody_armor_brown\tmale\t11\t2\ncap_red\t\t33\t4\nskirt_blue\tfemale\t55\t6\nillisible\n");
        assert_eq!((all.find("body_armor_brown", Some(true)), all.find("Body_Armor_Brown", Some(false))), (Some((0x11, 2)), Some((0x4f08_b5c2, 0x44e2_1c90))));
        assert_eq!((all.find("cap_red", Some(true)), all.find("cap_red", None)), (Some((0x33, 4)), Some((0x33, 4))));
        assert_eq!(all.find("skirt_blue", Some(true)), Some((0x55, 6)), "un seul corps : le script l'a voulu");
        assert_eq!((all.find("illisible", None), all.names.get(&(0x11, 2)), all.names.len()), (None, Some(&"body_armor_brown"), 4));
    }

    #[test]
    fn an_added_garment_is_named_like_the_others() {
        let all = crate::added_clothes::read(br#"{"format":1,"clothes":{"macca_essai_tee":{"like":"b0aaf489","tints":[1,2,3]}}}"#).unwrap();
        assert_eq!(named("macca_essai_tee", None), None);
        add(&all);
        let kit = joaat(b"macca_essai_tee");
        assert_eq!((named("Macca_Essai_Tee", Some(true)), name_of(kit, 0x44e2_1c90), name_of(kit, 5)), (Some((kit, 0x44e2_1c90)), Some("macca_essai_tee"), Some("macca_essai_tee")));
    }

    /// Chaque nom est écrit comme un script l'écrit, et ne vise qu'une pièce par corps.
    #[test]
    fn the_names_of_the_wardrobe_are_plain_and_unique() {
        let all = names();
        assert!(all.pieces.len() > if cfg!(full_models) { 3000 } else { 5 }, "{}", all.pieces.len());
        for (name, versions) in &all.pieces {
            assert!(name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') && !name.starts_with('_') && !name.ends_with('_') && !name.contains("__"), "{name}");
            let bodies: std::collections::HashSet<_> = versions.iter().map(|v| v.0).collect();
            assert_eq!(bodies.len(), versions.len(), "{name} vise deux pièces pour un même corps");
        }
    }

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
        let bob = all.iter().find(|p| p.model.starts_with("player_story000_00_hairbob_fr1_001")).expect("le carré de player_story000_00");
        assert_eq!((bob.slot, bob.gender(), bob.state, bob.kits.contains(&0xf2d7_5698)), ("hair", "female", 0x44e2_1c90, true));
        assert_eq!((slot_name(joaat(b"hair")), slot_name(0x36f7_8b53), slot_name(0x12)), ("hair".into(), "bags".into(), "00000012".into()));
        // Le sang, les bleus et la boue ont leur place à part, que le vestiaire ne liste pas.
        assert_eq!((slot_name(joaat(b"blood_head")), slot_name(0x3817_131d)), ("blood_head".into(), "bodyUppers".into()));
        let blonde = |slot: &str| all.iter().filter(|p| p.slot == slot && p.color == "blonde").map(|p| p.kits.len()).sum::<usize>();
        assert!(blonde("hair") > 5 && blonde("hairColor") > 50 && blonde("shoes") == 0, "{} {}", blonde("hair"), blonde("hairColor"));
        // Ce que le jeu cache sous les vêtements, et les enfants, n'y entrent jamais.
        for word in ["genital", "nipple", "nude", "pubic", "pasties", "bondage", "_mk", "_fk", "gore"] {
            assert!(!all.iter().any(|p| p.model.contains(word)), "{word}");
        }
    }
}
