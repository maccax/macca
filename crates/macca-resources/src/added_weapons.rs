//! Des armes de plus chez le joueur, chacune d'après une arme du jeu et sous un nom à elle : plus forte, plus longue, un autre nom à l'écran. L'originale ne change pas. Une liste dans le dossier
//! `stream/` d'une ressource ; le contrat : `docs/scripting/added-weapons.md`. Le serveur et le jeu lisent la même chose, ici.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

use crate::added_vehicles::{LONGEST, LONGEST_TITLE, good_name};
use crate::hash::joaat;
use crate::json;
use crate::map_changes::{is_kind, is_list, keys};
use crate::models::{Kind, is_games};
use crate::value::ScriptValue;

const FORMAT: i64 = 1;
/// Un fichier, au plus.
pub const MAX_FILE: usize = 1 << 20;
/// Tout un serveur, au plus. Le jeu en a 168.
pub const MAX_WEAPONS: usize = 256;
/// Les pièces qu'une arme porte à sa naissance, au plus.
const MAX_PARTS: usize = 32;

/// Ce que l'on change à une arme : des parts de l'originale, un pour la même.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    /// Ce qu'une balle enlève ; puis, en plus, à la tête et aux véhicules.
    pub damage: f32,
    pub headshots: f32,
    pub vehicles: f32,
    /// Jusqu'où va un tir.
    pub range: f32,
    /// De combien les balles s'écartent, et de combien l'écran tremble.
    pub spread: f32,
    pub shake: f32,
}

impl Default for Tuning {
    fn default() -> Tuning {
        Tuning { damage: 1.0, headshots: 1.0, vehicles: 1.0, range: 1.0, spread: 1.0, shake: 1.0 }
    }
}

impl Tuning {
    /// Chaque réglage, et ses bornes.
    pub const LIMITS: [(&str, f32, f32); 6] = [("damage", 0.0, 20.0), ("headshots", 0.0, 20.0), ("vehicles", 0.0, 50.0), ("range", 0.05, 10.0), ("spread", 0.0, 10.0), ("shake", 0.0, 10.0)];

    /// Met ce réglage à cette valeur ; faux si le nom ou la valeur ne va pas.
    pub fn set(&mut self, name: &str, value: f32) -> bool {
        let fits = Tuning::LIMITS.iter().any(|(n, low, high)| *n == name && (*low..=*high).contains(&value));
        match name {
            _ if !fits => return false,
            "damage" => self.damage = value,
            "headshots" => self.headshots = value,
            "vehicles" => self.vehicles = value,
            "range" => self.range = value,
            "spread" => self.spread = value,
            _ => self.shake = value,
        }
        true
    }
}

/// Une arme de plus, et ce qui la distingue de l'originale.
#[derive(Clone, Debug, PartialEq)]
pub struct Added {
    /// La définition d'une arme du jeu, par son code.
    pub like: u32,
    pub tuning: Tuning,
    /// Son nom, tel que le jeu le montre ; sans lui, celui de l'originale.
    pub title: Option<String>,
    /// Son corps, au modèle de son créateur : le nom d'un `.zdr` de la même ressource, sans l'extension. Les autres pièces restent celles de l'originale.
    pub model: Option<String>,
    /// Les pièces et les peintures qu'elle porte à chaque naissance, par leur code, et telles qu'écrites. Aux autres emplacements, celles de l'originale.
    pub parts: Vec<(u32, String)>,
}

/// Les armes d'une liste, par leur nom.
pub type Weapons = BTreeMap<String, Added>;

/// Lit un fichier chez le joueur. Un réglage qu'il ne connaît pas vient d'un serveur plus récent : il s'ignore, le reste vaut.
pub fn read(text: &[u8]) -> Result<Weapons, String> {
    parse(text, false)
}

/// Lit un fichier entier : une seule ligne fausse, et rien n'en est gardé. L'erreur dit où.
fn parse(text: &[u8], strict: bool) -> Result<Weapons, String> {
    if text.len() > MAX_FILE {
        return Err(format!("more than {} MB", MAX_FILE >> 20));
    }
    // La marque que des éditeurs de Windows posent en tête d'un fichier.
    let whole = json::decode(text.strip_prefix(b"\xef\xbb\xbf").unwrap_or(text))?;
    let whole = keys(&whole, "", &["format", "name", "weapons"], strict)?;
    if whole.get("format").and_then(|f| f.as_integer()) != Some(FORMAT) {
        return Err(format!("format: expected {FORMAT}"));
    }
    let Some(ScriptValue::Table(list)) = whole.get("weapons") else { return Err("weapons: expected an object".to_owned()) };
    if list.len() > MAX_WEAPONS {
        return Err(format!("weapons: more than {MAX_WEAPONS}"));
    }
    let mut all = Weapons::new();
    for (name, v) in list {
        let name = name.as_text().filter(|n| good_name(n)).ok_or_else(|| format!("weapons: a weapon is named with small letters without accents, digits and _, a letter first, {LONGEST} at most"))?;
        if is_games(Kind::Weapons, joaat(name.as_bytes())) {
            return Err(format!("weapons.{name}: a weapon of the game is never replaced, give yours a name of its own"));
        }
        all.insert(name.to_owned(), one(v, &format!("weapons.{name}"), strict)?);
    }
    Ok(all)
}

fn one(v: &ScriptValue, at: &str, strict: bool) -> Result<Added, String> {
    let all = keys(v, at, &["like", "tuning", "title", "model", "parts"], strict)?;
    // Le nom de sa définition (`weaponspec_…`), ou son code de huit chiffres : `GetModelCatalog('weapons')` donne les deux.
    let code = |v: &ScriptValue| {
        let t = v.as_text().map(str::to_ascii_lowercase).filter(|t| !t.is_empty() && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))?;
        let digits = (t.len() == 8).then(|| u32::from_str_radix(&t, 16).ok()).flatten();
        Some((digits.unwrap_or_else(|| joaat(t.as_bytes())), t))
    };
    let (like, _) = all.get("like").and_then(|v| code(v)).ok_or_else(|| format!("{at}.like: which weapon of the game does it come from?"))?;
    let mut tuning = Tuning::default();
    if let Some(v) = all.get("tuning") {
        let at = format!("{at}.tuning");
        let names = Tuning::LIMITS.map(|l| l.0);
        for (name, value) in keys(v, &at, &names, strict)? {
            let (_, low, high) = Tuning::LIMITS[names.iter().position(|n| *n == name).unwrap_or(0)];
            if !value.as_float().is_some_and(|n| tuning.set(name, n as f32)) {
                return Err(format!("{at}.{name}: expected a number from {low} to {high}"));
            }
        }
    }
    let title = match all.get("title") {
        None => None,
        Some(t) => Some(t.as_text().filter(|t| (1..=LONGEST_TITLE).contains(&t.chars().count()) && !t.chars().any(char::is_control) && !t.contains('~')).map(str::to_owned)
            .ok_or_else(|| format!("{at}.title: expected a text of {LONGEST_TITLE} characters at most, on one line, without ~"))?),
    };
    let model = match all.get("model") {
        None => None,
        Some(file) => {
            let stem = file.as_text().map(str::to_ascii_lowercase).and_then(|f| f.strip_suffix(".zdr").map(str::to_owned)).filter(|s| !s.is_empty() && !s.contains(['/', '\\']));
            Some(stem.ok_or_else(|| format!("{at}.model: expected the name of a .zdr file of this resource, without its folder"))?)
        }
    };
    let parts = match all.get("parts") {
        None => Some(Vec::new()),
        Some(ScriptValue::List(l)) if l.len() <= MAX_PARTS => l.iter().map(code).collect::<Option<Vec<_>>>(),
        Some(_) => None,
    }
    .ok_or_else(|| format!("{at}.parts: expected a list of {MAX_PARTS} names at most, from GetWeaponComponents and GetWeaponFinishes"))?;
    Ok(Added { like, tuning, title, model, parts })
}

/// La première arme dont le modèle n'est pas dans sa ressource, ou n'a pas d'os, et ce qu'on en dit : sans eux, le jeu retire la pièce de l'arme sans rien dire. `open` : un fichier de son dossier `stream/`, par le nom que
/// le jeu lui donne.
pub fn lost_model<F: Read>(all: &Weapons, open: impl Fn(&str) -> Option<F>) -> Option<String> {
    all.iter().find_map(|(name, a)| {
        let file = format!("{}.zdr", a.model.as_ref()?);
        let mut bytes = Vec::new();
        match open(&file).map(|mut f| f.read_to_end(&mut bytes)) {
            Some(Ok(_)) if crate::stream::bones(&bytes) > 0 => None,
            Some(Ok(_)) => Some(format!("weapons.{name}.model: {file} has no bones, the game would not show it: give it the bones of the weapon it comes from")),
            _ => Some(format!("weapons.{name}.model: {file} is not in the stream folder of this resource")),
        }
    })
}

/// L'arme du jeu que celle-ci nomme, si cette version du jeu ne l'a pas : une faute de frappe, le plus souvent.
pub fn unknown(added: &Added) -> bool {
    !is_games(Kind::Weapons, added.like)
}

/// Celles de ses pièces qui ne vont pas sur l'arme dont elle vient, telles qu'écrites.
pub fn strange_parts(added: &Added) -> Vec<&str> {
    added.parts.iter().filter(|(part, _)| !crate::models::fits(added.like, *part)).map(|(_, name)| name.as_str()).collect()
}

/// Ce fichier est-il une de ces listes ?
pub fn is_ours(path: &str, text: &[u8]) -> bool {
    is_kind(path, text, "weapons")
}

/// Tous les fichiers d'une ressource, ou rien : celui qui est faux, et pourquoi.
pub fn folder<'a>(files: impl IntoIterator<Item = (&'a str, &'a [u8])>) -> Result<Weapons, (&'a str, String)> {
    let mut all = Weapons::new();
    for (path, text) in files {
        for (name, one) in parse(text, true).map_err(|why| (path, why))? {
            if all.contains_key(&name) {
                return Err((path, format!("weapons.{name}: already in another file of this resource")));
            }
            all.insert(name, one);
        }
    }
    Ok(all)
}

/// Les armes qu'ajoute la ressource de ce dossier. Une liste fausse, et aucune : la console le dit en préparant l'envoi aux joueurs.
pub fn of(resource: &Path) -> Weapons {
    let lists = crate::stream::files_of(resource).into_iter().filter(|(path, _)| is_list(path));
    let ours: Vec<(String, Vec<u8>)> = lists.filter_map(|(path, file)| Some((path, std::fs::read(file).ok()?))).filter(|(path, text)| is_ours(path, text)).collect();
    folder(ours.iter().map(|(path, text)| (path.as_str(), text.as_slice()))).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ARMOURY: &str = r##"{ "format": 1, "name": "Mon armurerie", "weapons": {
        "rose_pistol": { "like": "weaponspec_klose_50", "tuning": { "damage": 2, "spread": 0.5 }, "title": "Le Rose", "model": "Rose_Body.zdr", "parts": ["WeaponDeco_Pink", "1A2B3C4D"] },
        "long_arm": { "like": "5875B5DC", "tuning": { "range": 1.5 } } } }"##;

    #[test]
    fn an_armoury_is_read() {
        let all = read(ARMOURY.as_bytes()).unwrap();
        assert_eq!(all.keys().collect::<Vec<_>>(), ["long_arm", "rose_pistol"]);
        assert_eq!(all["long_arm"], Added { like: 0x5875_b5dc, tuning: Tuning { range: 1.5, ..Tuning::default() }, title: None, model: None, parts: Vec::new() });
        assert_eq!(all["rose_pistol"], Added { like: joaat(b"weaponspec_klose_50"), tuning: Tuning { damage: 2.0, spread: 0.5, ..Tuning::default() }, title: Some("Le Rose".into()), model: Some("rose_body".into()), parts: vec![(joaat(b"weapondeco_pink"), "weapondeco_pink".into()), (0x1a2b_3c4d, "1a2b3c4d".into())] });
        assert!(is_ours("stream/weapons.json", ARMOURY.as_bytes()) && !is_ours("stream/weapons.zft", ARMOURY.as_bytes()) && !is_ours("stream/a.json", br#"{"format":1,"vehicles":{}}"#));
        // Chaque réglage a sa place.
        for (k, (name, _, high)) in Tuning::LIMITS.into_iter().enumerate() {
            let mut t = Tuning::default();
            assert!(t.set(name, high) && !t.set(name, high + 1.0) && !t.set("magazine", 1.0));
            let seen = [t.damage, t.headshots, t.vehicles, t.range, t.spread, t.shake];
            assert_eq!(seen.iter().position(|v| *v == high), Some(k), "{name}");
        }
    }

    #[test]
    fn one_wrong_line_refuses_the_whole_file_and_says_where() {
        let game = crate::models::list(Kind::Weapons)[0].name;
        for (from, to, says) in [
            ("\"format\": 1", "\"format\": 2", "format"),
            ("\"weapons\"", "\"guns\"", "unknown name \"guns\""),
            ("\"long_arm\"", "\"Long arm\"", "small letters"),
            ("\"long_arm\"", &format!("\"{game}\""), "never replaced"),
            ("\"like\": \"5875B5DC\", ", "", "weapons.long_arm.like"),
            ("5875B5DC", "../pistol", "weapons.long_arm.like"),
            ("1.5", "50", "weapons.long_arm.tuning.range: expected a number from 0.05 to 10"),
            ("1.5", "\"far\"", "weapons.long_arm.tuning.range"),
            ("\"range\"", "\"reach\"", "unknown name \"reach\""),
            ("Le Rose", "~r~Rose", "weapons.rose_pistol.title"),
            ("Rose_Body.zdr", "Rose_Body.ydr", "weapons.rose_pistol.model"),
            ("Rose_Body.zdr", "../Rose_Body.zdr", "weapons.rose_pistol.model"),
            ("WeaponDeco_Pink", "~r~", "weapons.rose_pistol.parts: expected a list of 32 names"),
            ("[\"WeaponDeco_Pink\", \"1A2B3C4D\"]", "\"weapondeco_pink\"", "weapons.rose_pistol.parts"),
            ("\"WeaponDeco_Pink\"", &["\"a\""; 32].join(","), "weapons.rose_pistol.parts"),
        ] {
            let wrong = ARMOURY.replacen(from, to, 1);
            assert_ne!(wrong, ARMOURY, "{from}");
            let why = parse(wrong.as_bytes(), true).unwrap_err();
            assert!(why.contains(says), "{to} : {why}");
        }
        assert!(read(&vec![b' '; MAX_FILE + 1]).is_err());
        let many: String = (0..=MAX_WEAPONS).map(|k| format!("\"w{k}\":{{\"like\":\"5875b5dc\"}},")).collect();
        assert!(read(format!("{{\"format\":1,\"weapons\":{{{}}}}}", many.trim_end_matches(',')).as_bytes()).unwrap_err().contains("more than"));
    }

    /// Un serveur plus récent que le joueur : ses réglages neufs s'ignorent. Le créateur, lui, apprend sa faute.
    #[test]
    fn a_player_ignores_what_a_newer_server_says() {
        let newer = ARMOURY.replace("\"name\"", "\"author\": 4, \"name\"").replace("\"range\"", "\"magazine\": 30, \"range\"").replace("\"title\"", "\"kit\": 1, \"title\"");
        assert_eq!(read(newer.as_bytes()), read(ARMOURY.as_bytes()));
        assert!(parse(newer.as_bytes(), true).is_err());
    }

    /// Un modèle absent, ou sans os, se dit au serveur : chez le joueur, la pièce manquerait sans un mot.
    #[test]
    fn a_body_is_there_and_has_bones() {
        let all = read(ARMOURY.as_bytes()).unwrap();
        let said = |file: Option<Vec<u8>>| lost_model(&all, |name| file.clone().filter(|_| name == "rose_body.zdr").map(std::io::Cursor::new));
        assert!(said(None).unwrap().contains("rose_body.zdr is not in the stream folder"));
        assert!(said(Some(vec![0; 64])).unwrap().contains("has no bones"));
        // Un squelette de deux os : son adresse en +18, leur nombre en +6C.
        let mut body = vec![0u8; 16 + 0x200];
        body[16 + 0x18..16 + 0x20].copy_from_slice(&0x5000_0100u64.to_le_bytes());
        body[16 + 0x16c..16 + 0x16e].copy_from_slice(&2u16.to_le_bytes());
        assert_eq!(said(Some(body)), None);
    }

    #[test]
    fn a_name_belongs_to_one_file_and_an_unknown_weapon_is_told() {
        assert_eq!(folder([("stream/a.json", ARMOURY.as_bytes()), ("stream/b.json", ARMOURY.as_bytes())]).unwrap_err().0, "stream/b.json");
        let all = read(ARMOURY.as_bytes()).unwrap();
        assert_eq!((unknown(&all["long_arm"]), unknown(&Added { like: 7, ..all["long_arm"].clone() })), (false, true));
    }
}
