//! Des véhicules de plus chez le joueur, chacun d'après un véhicule du jeu et sous un nom à lui : une liste dans le dossier `stream/` d'une ressource, écrite par un outil ou à la main. Elle ne dit que
//! des noms ; le contrat : `docs/scripting/added-vehicles.md`. Le serveur et le jeu lisent la même chose, ici.

use std::collections::BTreeMap;
use std::path::Path;

use crate::json;
use crate::map_changes::{is_kind, is_list, keys};
use crate::value::ScriptValue;

const FORMAT: i64 = 1;
/// Un fichier, au plus.
pub const MAX_FILE: usize = 1 << 20;
/// Tout un serveur, au plus. Combien le jeu en tient se compte chez le joueur, au moment de les inscrire.
pub const MAX_VEHICLES: usize = 1024;
/// Le jeu ajoute à ce nom `_base_spec_preset99`, et le garde sur 63 lettres.
pub const LONGEST: usize = 40;

/// Ce que l'on met à une zone de sa carrosserie : une matière du catalogue du jeu, par sa clé, une couleur ; rien : celles d'avant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Zone {
    pub matter: Option<u32>,
    pub colour: Option<[u8; 3]>,
    /// Son fini, par sa clé dans le catalogue du jeu ; sans lui, celui de sa matière.
    pub finish: Option<u32>,
}

/// Les finis courants, par un nom : leurs clés dans le catalogue du jeu (01/01/2027).
pub const FINISHES: [(&str, u32); 4] = [("gloss", 0xb66a_f745), ("metallic", 0x8369_7767), ("satin", 0xf9fe_c5dd), ("matte", 0xfc8a_9690)];

fn finish_of(text: &str) -> Option<u32> {
    FINISHES.iter().find(|(name, _)| *name == text).map(|f| f.1).or_else(|| code(text))
}

/// Ce que l'on change à une conduite. Des parts de l'originale, un pour la même ; la hausse de la caisse en mètres, et la part du moteur qui va aux roues avant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    pub mass: f32,
    pub power: f32,
    pub top_speed: f32,
    pub brakes: f32,
    pub handbrake: f32,
    pub grip: f32,
    pub steering: f32,
    pub raise: f32,
    pub front_drive: Option<f32>,
}

impl Default for Tuning {
    fn default() -> Tuning {
        Tuning { mass: 1.0, power: 1.0, top_speed: 1.0, brakes: 1.0, handbrake: 1.0, grip: 1.0, steering: 1.0, raise: 0.0, front_drive: None }
    }
}

impl Tuning {
    /// Chaque réglage, et ses bornes : au-delà, le véhicule du jeu s'envole ou ne bouge plus.
    pub const LIMITS: [(&str, f32, f32); 9] = [("mass", 0.1, 10.0), ("power", 0.05, 20.0), ("top_speed", 0.1, 5.0), ("brakes", 0.0, 10.0), ("handbrake", 0.0, 10.0), ("grip", 0.1, 5.0), ("steering", 0.1, 2.0), ("raise", -0.3, 0.3), ("front_drive", 0.0, 1.0)];

    /// Met ce réglage à cette valeur ; faux si le nom ou la valeur ne va pas.
    pub fn set(&mut self, name: &str, value: f32) -> bool {
        let fits = Tuning::LIMITS.iter().any(|(n, low, high)| *n == name && (*low..=*high).contains(&value));
        match name {
            _ if !fits => return false,
            "mass" => self.mass = value,
            "power" => self.power = value,
            "top_speed" => self.top_speed = value,
            "brakes" => self.brakes = value,
            "handbrake" => self.handbrake = value,
            "grip" => self.grip = value,
            "steering" => self.steering = value,
            "raise" => self.raise = value,
            _ => self.front_drive = Some(value),
        }
        true
    }
}

/// Un véhicule de plus, et ce qui le distingue de l'original.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Added {
    pub like: String,
    /// Telle qu'on la montre.
    pub paint: Option<[u8; 3]>,
    /// Le fini de cette peinture, par sa clé ; sans lui, celui de l'original.
    pub finish: Option<u32>,
    /// Des modèles du jeu : une jante, un pneu.
    pub rim: Option<String>,
    pub tyre: Option<String>,
    /// Les véhicules du jeu qui lui prêtent leurs sons et leur conduite.
    pub sounds: Option<String>,
    pub handling: Option<String>,
    /// Celui qui lui prête ses places et la façon d'y monter.
    pub seats: Option<String>,
    /// Sa conduite, réglée à partir de celle-là.
    pub tuning: Option<Tuning>,
    pub zones: BTreeMap<u8, Zone>,
    /// Sa carrosserie tient tout, ses roues comprises : aucune pièce de l'original ne s'y monte.
    pub own_body: bool,
    /// Son nom et sa marque, tels que le jeu les montre ; sans eux, ceux de l'original.
    pub title: Option<String>,
    pub make: Option<String>,
    /// De combien ses feux ne sont pas là où l'original a les siens, en mètres : à droite, devant, en haut. Par l'os de chacun.
    pub lights: BTreeMap<String, [f32; 3]>,
}

/// Un véhicule du jeu a une vingtaine de feux ; le plus long a vingt mètres.
const MAX_LIGHTS: usize = 128;
const MAX_MOVE: f64 = 30.0;

/// Un texte que le jeu montre : court, sur une ligne.
pub const LONGEST_TITLE: usize = 60;

/// Les véhicules d'une liste, par leur nom.
pub type Vehicles = BTreeMap<String, Added>;

/// Un nom que le jeu, les scripts et les commandes acceptent.
pub fn good_name(name: &str) -> bool {
    (2..=LONGEST).contains(&name.len()) && name.starts_with(|c: char| c.is_ascii_lowercase()) && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Lit un fichier chez le joueur. Un réglage qu'il ne connaît pas vient d'un serveur plus récent : il s'ignore, le reste vaut.
pub fn read(text: &[u8]) -> Result<Vehicles, String> {
    parse(text, false)
}

/// Lit un fichier entier : une seule ligne fausse, et rien n'en est gardé. L'erreur dit où.
fn parse(text: &[u8], strict: bool) -> Result<Vehicles, String> {
    if text.len() > MAX_FILE {
        return Err(format!("more than {} MB", MAX_FILE >> 20));
    }
    // La marque que des éditeurs de Windows posent en tête d'un fichier.
    let whole = json::decode(text.strip_prefix(b"\xef\xbb\xbf").unwrap_or(text))?;
    let whole = keys(&whole, "", &["format", "name", "vehicles"], strict)?;
    if whole.get("format").and_then(|f| f.as_integer()) != Some(FORMAT) {
        return Err(format!("format: expected {FORMAT}"));
    }
    let Some(ScriptValue::Table(list)) = whole.get("vehicles") else { return Err("vehicles: expected an object".to_owned()) };
    if list.len() > MAX_VEHICLES {
        return Err(format!("vehicles: more than {MAX_VEHICLES}"));
    }
    let mut all = Vehicles::new();
    for (name, v) in list {
        let name = name.as_text().filter(|n| good_name(n)).ok_or_else(|| format!("vehicles: a vehicle is named with small letters without accents, digits and _, a letter first, {LONGEST} at most"))?;
        let added = one(v, &format!("vehicles.{name}"), strict)?;
        if added.like == name {
            return Err(format!("vehicles.{name}: a vehicle of the game is never replaced, give yours a name of its own"));
        }
        all.insert(name.to_owned(), added);
    }
    Ok(all)
}

fn one(v: &ScriptValue, at: &str, strict: bool) -> Result<Added, String> {
    let all = keys(v, at, &["like", "paint", "finish", "rim", "tyre", "sounds", "handling", "seats", "tuning", "zones", "own_body", "title", "make", "lights"], strict)?;
    let game = |key: &str| match all.get(key) {
        None => Ok(None),
        // Ses noms ont parfois une capitale dans ses fichiers ; il les cherche en minuscules.
        Some(n) => n.as_text().map(str::to_ascii_lowercase).filter(|n| (1..=LONGEST).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')).map(Some).ok_or_else(|| format!("{at}.{key}: expected a name of the game")),
    };
    let paint = match all.get("paint") {
        None => None,
        Some(c) => Some(c.as_text().and_then(colour).ok_or_else(|| format!("{at}.paint: expected a colour like \"#ff2878\""))?),
    };
    let shine = |all: &std::collections::HashMap<&str, &ScriptValue>, at: &str| match all.get("finish") {
        None => Ok(None),
        Some(f) => f.as_text().and_then(finish_of).map(Some).ok_or_else(|| format!("{at}.finish: expected gloss, metallic, satin, matte or eight hexadecimal digits")),
    };
    let finish = shine(&all, at)?;
    if finish.is_some() && paint.is_none() {
        return Err(format!("{at}.finish: it goes with a paint"));
    }
    let mut tuning = None;
    if let Some(v) = all.get("tuning") {
        let at = format!("{at}.tuning");
        let names = Tuning::LIMITS.map(|l| l.0);
        let own = tuning.insert(Tuning::default());
        for (name, value) in keys(v, &at, &names, strict)? {
            let (_, low, high) = Tuning::LIMITS[names.iter().position(|n| *n == name).unwrap_or(0)];
            if !value.as_float().is_some_and(|n| own.set(name, n as f32)) {
                return Err(format!("{at}.{name}: expected a number from {low} to {high}"));
            }
        }
    }
    let shown = |key: &str| match all.get(key) {
        None => Ok(None),
        Some(t) => t.as_text().filter(|t| (1..=LONGEST_TITLE).contains(&t.chars().count()) && !t.chars().any(char::is_control) && !t.contains('~')).map(|t| Some(t.to_owned())).ok_or_else(|| format!("{at}.{key}: expected a text of {LONGEST_TITLE} characters at most, on one line, without ~")),
    };
    let own_body = match all.get("own_body") {
        None => false,
        Some(ScriptValue::Boolean(b)) => *b,
        Some(_) => return Err(format!("{at}.own_body: expected true or false")),
    };
    let mut zones = BTreeMap::new();
    if let Some(all) = all.get("zones") {
        let ScriptValue::Table(all) = all else { return Err(format!("{at}.zones: expected an object")) };
        for (zone, v) in all {
            let number = zone.as_text().and_then(|z| z.parse::<u8>().ok()).ok_or_else(|| format!("{at}.zones: a zone is a number from 0 to 255"))?;
            let at = format!("{at}.zones.{number}");
            let v = keys(v, &at, &["matter", "colour", "finish"], strict)?;
            let matter = v.get("matter").map(|m| m.as_text().and_then(code).ok_or_else(|| format!("{at}.matter: expected eight hexadecimal digits"))).transpose()?;
            let shade = v.get("colour").map(|c| c.as_text().and_then(colour).ok_or_else(|| format!("{at}.colour: expected a colour like \"#ff2878\""))).transpose()?;
            let finish = shine(&v, &at)?;
            if matter.is_none() && shade.is_none() && finish.is_none() {
                return Err(format!("{at}: expected a matter, a colour or a finish"));
            }
            if zones.insert(number, Zone { matter, colour: shade, finish }).is_some() {
                return Err(format!("{at}: this zone is there twice"));
            }
        }
    }
    let mut lights = BTreeMap::new();
    if let Some(all) = all.get("lights") {
        let at = format!("{at}.lights");
        let ScriptValue::Table(all) = all else { return Err(format!("{at}: expected an object")) };
        if all.len() > MAX_LIGHTS {
            return Err(format!("{at}: more than {MAX_LIGHTS}"));
        }
        for (bone, v) in all {
            let bone = bone.as_text().filter(|n| good_name(n)).ok_or_else(|| format!("{at}: a light is named by its bone, like taillight_l"))?;
            let by = match v {
                ScriptValue::List(l) if l.len() == 3 => l.iter().map(|n| n.as_float().filter(|n| n.abs() <= MAX_MOVE).map(|n| n as f32)).collect::<Option<Vec<_>>>().and_then(|l| <[f32; 3]>::try_from(l).ok()),
                _ => None,
            };
            lights.insert(bone.to_owned(), by.ok_or_else(|| format!("{at}.{bone}: expected three numbers, in metres, {MAX_MOVE} at most"))?);
        }
    }
    let (like, seats) = (game("like")?.ok_or_else(|| format!("{at}.like: which vehicle of the game does it come from?"))?, game("seats")?);
    // Un vélo n'a ni les places ni les gestes d'un camion. Un véhicule que cette version de la liste ne connaît pas se juge chez le joueur.
    if let Some(seats) = &seats
        && let (Some(ours), Some(theirs)) = (sort(&like), sort(seats))
        && ours != theirs
    {
        return Err(format!("{at}.seats: {seats} and {like} are not the same sort of vehicle"));
    }
    Ok(Added { lights, title: shown("title")?, make: shown("make")?, own_body, zones, tuning, like, seats, paint, finish, rim: game("rim")?, tyre: game("tyre")?, sounds: game("sounds")?, handling: game("handling")? })
}

/// Les véhicules du jeu que celui-ci nomme et que cette version du jeu n'a pas : des fautes de frappe, le plus souvent.
pub fn unknown(added: &Added) -> Vec<&str> {
    let named = [Some(&added.like), added.sounds.as_ref(), added.handling.as_ref(), added.seats.as_ref()];
    let mut out: Vec<&str> = named.into_iter().flatten().map(String::as_str).filter(|n| !crate::models::is_games(crate::models::Kind::Vehicles, crate::hash::joaat(n.as_bytes()))).collect();
    out.dedup();
    out
}

/// Ce qui se conduit et se monte pareil : la route, les deux-roues, l'eau, les avions, les hélicoptères, le rail.
fn sort(name: &str) -> Option<&'static str> {
    let m = crate::models::find(crate::models::Kind::Vehicles, crate::hash::joaat(name.as_bytes()))?;
    Some(match m.family {
        "cars" | "work" | "services" => "road",
        "aircraft" => m.category,
        other => other,
    })
}

fn code(text: &str) -> Option<u32> {
    if text.len() == 8 && text.bytes().all(|b| b.is_ascii_hexdigit()) { u32::from_str_radix(text, 16).ok() } else { None }
}

fn colour(text: &str) -> Option<[u8; 3]> {
    let hex = text.strip_prefix('#').filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()))?;
    let n = u32::from_str_radix(hex, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

/// Ce fichier est-il une de ces listes ?
pub fn is_ours(path: &str, text: &[u8]) -> bool {
    is_kind(path, text, "vehicles")
}

/// Tous les fichiers d'une ressource, ou rien : celui qui est faux, et pourquoi.
pub fn folder<'a>(files: impl IntoIterator<Item = (&'a str, &'a [u8])>) -> Result<Vehicles, (&'a str, String)> {
    let mut all = Vehicles::new();
    for (path, text) in files {
        for (name, added) in parse(text, true).map_err(|why| (path, why))? {
            if all.contains_key(&name) {
                return Err((path, format!("vehicles.{name}: already in another file of this resource")));
            }
            all.insert(name, added);
        }
    }
    Ok(all)
}

/// Les véhicules qu'ajoute la ressource de ce dossier. Une liste fausse, et aucun : la console le dit en préparant l'envoi aux joueurs.
pub fn of(resource: &Path) -> Vehicles {
    let lists = crate::stream::files_of(resource).into_iter().filter(|(path, _)| is_list(path));
    let ours: Vec<(String, Vec<u8>)> = lists.filter_map(|(path, file)| Some((path, std::fs::read(file).ok()?))).filter(|(path, text)| is_ours(path, text)).collect();
    folder(ours.iter().map(|(path, text)| (path.as_str(), text.as_slice()))).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const GARAGE: &str = r##"{ "format": 1, "name": "Mes bolides", "vehicles": {
        "comet_rose": { "like": "cometretro", "paint": "#ff2878", "finish": "satin", "rim": "rim_street_025", "sounds": "Banshee", "handling": "banshee",
            "tuning": { "power": 1.5, "raise": -0.02, "front_drive": 1 },
            "zones": { "46": { "matter": "4F24EF88", "colour": "#d9c29a" }, "7": { "colour": "#000000" }, "9": { "finish": "FC8A9690" } } },
        "benne": { "like": "dump", "seats": "Brigade", "own_body": true, "title": "Benne à Léo", "make": "Léo", "lights": { "taillight_l": [-0.187, 0.35, 0] } } } }"##;

    #[test]
    fn a_garage_is_read() {
        let all = read(GARAGE.as_bytes()).unwrap();
        assert_eq!(all.keys().collect::<Vec<_>>(), ["benne", "comet_rose"]);
        assert_eq!(all["benne"], Added { like: "dump".into(), seats: Some("brigade".into()), own_body: true, title: Some("Benne à Léo".into()), make: Some("Léo".into()), lights: BTreeMap::from([("taillight_l".into(), [-0.187, 0.35, 0.0])]), ..Added::default() });
        let rose = &all["comet_rose"];
        assert_eq!((rose.paint, rose.sounds.as_deref(), rose.tyre.as_deref()), (Some([255, 40, 120]), Some("banshee"), None));
        assert_eq!(rose.tuning, Some(Tuning { power: 1.5, raise: -0.02, front_drive: Some(1.0), ..Tuning::default() }));
        assert_eq!(rose.finish, Some(0xf9fe_c5dd));
        let seven = Zone { colour: Some([0; 3]), ..Zone::default() };
        let nine = Zone { finish: Some(0xfc8a_9690), ..Zone::default() };
        assert_eq!(rose.zones, BTreeMap::from([(7, seven), (9, nine), (46, Zone { matter: Some(0x4f24_ef88), colour: Some([217, 194, 154]), finish: None })]));
        assert!(is_ours("stream/vehicles.json", GARAGE.as_bytes()) && !is_ours("stream/vehicles.zft", GARAGE.as_bytes()) && !is_ours("stream/a.json", br#"{"format":1,"maps":{}}"#));
    }

    #[test]
    fn one_wrong_line_refuses_the_whole_file_and_says_where() {
        for (from, to, says) in [
            ("\"format\": 1", "\"format\": 2", "format"),
            ("\"vehicles\"", "\"cars\"", "unknown name \"cars\""),
            ("\"benne\"", "\"Benne\"", "small letters"),
            ("\"benne\"", "\"2benne\"", "small letters"),
            ("\"benne\"", "\"dump\"", "never replaced"),
            ("\"like\": \"dump\"", "\"paint\": \"#000000\"", "vehicles.benne.like"),
            ("\"like\": \"dump\"", "\"like\": \"../dump\"", "vehicles.benne.like"),
            ("\"like\": \"dump\"", "\"like\": 4", "vehicles.benne.like"),
            ("#ff2878", "ff2878", "vehicles.comet_rose.paint"),
            ("#ff2878", "#+f2878", "vehicles.comet_rose.paint"),
            ("\"Brigade\"", "\"fcr\"", "vehicles.benne.seats: fcr and dump are not the same sort of vehicle"),
            ("\"Brigade\"", "8", "vehicles.benne.seats"),
            ("\"rim\"", "\"rims\"", "unknown name \"rims\""),
            ("1.5", "50", "vehicles.comet_rose.tuning.power: expected a number from 0.05 to 20"),
            ("1.5", "\"fort\"", "vehicles.comet_rose.tuning.power"),
            ("\"power\"", "\"force\"", "unknown name \"force\""),
            ("\"46\"", "\"256\"", "0 to 255"),
            ("\"46\"", "\"07\"", "there twice"),
            ("[-0.187, 0.35, 0]", "[-0.187, 0.35]", "vehicles.benne.lights.taillight_l: expected three numbers"),
            ("[-0.187, 0.35, 0]", "[-0.187, 0.35, 99]", "vehicles.benne.lights.taillight_l"),
            ("4F24EF88", "leather", "vehicles.comet_rose.zones.46.matter"),
            ("\"colour\": \"#000000\"", "", "a matter, a colour or a finish"),
            ("\"satin\"", "\"shiny\"", "vehicles.comet_rose.finish: expected gloss"),
            ("\"paint\": \"#ff2878\", ", "", "vehicles.comet_rose.finish: it goes with a paint"),
            ("FC8A9690", "mat", "vehicles.comet_rose.zones.9.finish"),
            ("#d9c29a", "beige", "vehicles.comet_rose.zones.46.colour"),
        ] {
            let wrong = GARAGE.replacen(from, to, 1);
            assert_ne!(wrong, GARAGE, "{from}");
            let why = parse(wrong.as_bytes(), true).unwrap_err();
            assert!(why.contains(says), "{to} : {why}");
        }
        assert!(read(&vec![b' '; MAX_FILE + 1]).is_err());
        let many: String = (0..=MAX_VEHICLES).map(|k| format!("\"v{k}\":{{\"like\":\"dump\"}},")).collect();
        assert!(read(format!("{{\"format\":1,\"vehicles\":{{{}}}}}", many.trim_end_matches(',')).as_bytes()).unwrap_err().contains("more than"));
    }

    /// Un serveur plus récent que le joueur : ses réglages neufs s'ignorent, partout où il peut y en avoir. Le créateur, lui, apprend sa faute.
    #[test]
    fn a_player_ignores_what_a_newer_server_says() {
        let newer = GARAGE.replace("\"name\"", "\"author\": 4, \"name\"").replace("\"power\"", "\"drift\": 2, \"power\"").replace("\"matter\"", "\"shine\": 1, \"matter\"").replace("\"like\"", "\"doors\": [1], \"like\"");
        assert_eq!(read(newer.as_bytes()), read(GARAGE.as_bytes()));
        assert!(parse(newer.as_bytes(), true).is_err() && folder([("stream/a.json", newer.as_bytes())]).is_err());
    }

    #[test]
    fn a_name_the_game_does_not_have_is_known_before_the_game() {
        let all = read(GARAGE.replace("\"handling\": \"banshee\"", "\"handling\": \"banshe\"").as_bytes()).unwrap();
        assert_eq!((unknown(&all["comet_rose"]), unknown(&all["benne"])), (vec!["banshe"], vec![]));
    }

    #[test]
    fn a_name_belongs_to_one_file() {
        let other = GARAGE.replace("comet_rose", "comet_bleue").replace("benne", "camion");
        assert_eq!(folder([("stream/a.json", GARAGE.as_bytes()), ("stream/b.json", other.as_bytes())]).unwrap().len(), 4);
        assert_eq!(folder([("stream/a.json", GARAGE.as_bytes()), ("stream/b.json", GARAGE.as_bytes())]).unwrap_err().0, "stream/b.json");
    }
}
