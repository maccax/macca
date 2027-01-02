//! Des vêtements de plus chez le joueur, chacun d'après une pièce de la garde-robe du jeu, sous un nom à lui : d'autres teintes de sa palette, l'image ou la forme de son créateur, ou, pour une coiffure, une autre
//! couleur de cheveux du jeu. Une liste dans le dossier `stream/` d'une ressource, qui ne dit que des noms et des lignes de palette ; le contrat : `docs/scripting/added-clothes.md`. Le serveur et le jeu lisent la même chose, ici.

use std::collections::BTreeMap;
use std::io::{Read, Seek};
use std::path::Path;

use crate::added_vehicles::{LONGEST, good_name};
use crate::json;
use crate::map_changes::{is_kind, is_list, keys};
use crate::stream::{inspect, picture_codes};
use crate::value::ScriptValue;

const FORMAT: i64 = 1;
/// Un fichier, au plus.
pub const MAX_FILE: usize = 1 << 20;
/// Tout un serveur, au plus. La table du jeu, elle, s'agrandit au besoin : 58 458 pièces ensemble, vues le 02/01/2027.
pub const MAX_CLOTHES: usize = 8192;

/// Un vêtement de plus : la pièce dont il part, et ce qu'il change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Garment {
    pub like: u32,
    pub look: Look,
    /// La forme de son créateur, à la place de celle du jeu : le nom commun de ses trois fichiers ([`shape_files`]).
    pub shape: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Look {
    /// Celle de la pièce dont il part, sur une forme à lui.
    Same,
    /// Une ligne de sa palette pour chacune de ses trois zones.
    Tints([u8; 3]),
    /// Une coiffure, d'une couleur de cheveux du jeu : sa pièce, à la place `hairColor`.
    Hair(u32),
    /// L'image de son créateur, à la place de celle du jeu : le dictionnaire (`.ztd`) de sa ressource qui la porte, sans son dossier ni son extension.
    Picture(String),
}

/// Les trois dessins d'une forme, sans leur extension (`.zdd`), nommés comme ceux d'un véhicule. Dans l'ordre de la fiche du jeu : à mi-distance, de loin, puis le plus fin.
pub fn shape_files(stem: &str) -> [String; 3] {
    [format!("{stem}_mid"), stem.to_owned(), format!("{stem}_hi")]
}

/// Les vêtements d'une liste, par leur nom.
pub type Clothes = BTreeMap<String, Garment>;

/// Lit un fichier chez le joueur. Un réglage qu'il ne connaît pas vient d'un serveur plus récent : il s'ignore, le reste vaut.
pub fn read(text: &[u8]) -> Result<Clothes, String> {
    parse(text, false)
}

/// Lit un fichier entier : une seule ligne fausse, et rien n'en est gardé. L'erreur dit où.
fn parse(text: &[u8], strict: bool) -> Result<Clothes, String> {
    if text.len() > MAX_FILE {
        return Err(format!("more than {} MB", MAX_FILE >> 20));
    }
    // La marque que des éditeurs de Windows posent en tête d'un fichier.
    let whole = json::decode(text.strip_prefix(b"\xef\xbb\xbf").unwrap_or(text))?;
    let whole = keys(&whole, "", &["format", "name", "clothes"], strict)?;
    if whole.get("format").and_then(|f| f.as_integer()) != Some(FORMAT) {
        return Err(format!("format: expected {FORMAT}"));
    }
    let Some(ScriptValue::Table(list)) = whole.get("clothes") else { return Err("clothes: expected an object".to_owned()) };
    if list.len() > MAX_CLOTHES {
        return Err(format!("clothes: more than {MAX_CLOTHES}"));
    }
    let mut all = Clothes::new();
    for (name, v) in list {
        let name = name.as_text().filter(|n| good_name(n)).ok_or_else(|| format!("clothes: a garment is named with small letters without accents, digits and _, a letter first, {LONGEST} at most"))?;
        all.insert(name.to_owned(), one(v, &format!("clothes.{name}"), strict)?);
    }
    Ok(all)
}

fn one(v: &ScriptValue, at: &str, strict: bool) -> Result<Garment, String> {
    let all = keys(v, at, &["like", "shape", "tints", "color", "picture"], strict)?;
    let code = |t: &str| (t.len() == 8 && t.bytes().all(|b| b.is_ascii_hexdigit())).then(|| u32::from_str_radix(t, 16).ok()).flatten().filter(|c| *c != 0);
    let like = all.get("like").and_then(|l| l.as_text()).and_then(code).ok_or_else(|| format!("{at}.like: expected a piece of the game, eight hexadecimal digits"))?;
    let shape = all.get("shape").map(|s| s.as_text().map(str::to_ascii_lowercase).filter(|s| good_name(s)).ok_or_else(|| format!("{at}.shape: expected the name its three .zdd files share, without _hi nor _mid"))).transpose()?;
    let look = match (all.get("tints"), all.get("color"), all.get("picture")) {
        (None, None, None) if shape.is_some() => Look::Same,
        (Some(tints), None, None) => Look::Tints(three(tints).ok_or_else(|| format!("{at}.tints: expected three numbers from 0 to 255"))?),
        (None, None, Some(file)) => {
            let stem = file.as_text().map(str::to_ascii_lowercase).and_then(|f| f.strip_suffix(".ztd").map(str::to_owned)).filter(|s| !s.is_empty() && !s.contains(['/', '\\']));
            Look::Picture(stem.ok_or_else(|| format!("{at}.picture: expected the name of a .ztd file of this resource, without its folder"))?)
        }
        (None, Some(color), None) => {
            let color = color.as_text().and_then(|t| code(t).or_else(|| crate::clothes::hair_color(t)));
            Look::Hair(color.ok_or_else(|| format!("{at}.color: expected a hair color of the game, by its name or its eight hexadecimal digits"))?)
        }
        _ => return Err(format!("{at}: expected tints, a picture, or color for a hairstyle")),
    };
    Ok(Garment { like, look, shape })
}

/// Le premier vêtement dont la forme ou l'image n'est pas dans sa ressource, n'en est pas une ou arrêterait le jeu, et ce qu'on en dit. `open` : un fichier de son dossier `stream/`, par le nom que le jeu lui donne.
pub fn lost_file<F: Read + Seek>(all: &Clothes, open: impl Fn(&str) -> Option<F>) -> Option<String> {
    all.iter().find_map(|(name, g)| {
        for file in g.shape.iter().flat_map(|s| shape_files(s)).map(|f| format!("{f}.zdd")) {
            let Some(mut there) = open(&file) else { return Some(format!("clothes.{name}.shape: {file} is not in the stream folder of this resource")) };
            // Celui-là ne part pas : sa pièce n'arriverait jamais.
            let mut bytes = Vec::new();
            if there.read_to_end(&mut bytes).is_err() || inspect(&file, &bytes).is_err() {
                return Some(format!("clothes.{name}.shape: {file} would crash the game"));
            }
        }
        let Look::Picture(stem) = &g.look else { return None };
        let file = format!("{stem}.ztd");
        let Some(mut there) = open(&file) else { return Some(format!("clothes.{name}.picture: {file} is not in the stream folder of this resource")) };
        picture_codes(&mut there).is_none_or(|codes| codes.is_empty()).then(|| format!("clothes.{name}.picture: {file} has no picture"))
    })
}

/// Trois lignes de palette, dans l'ordre.
fn three(v: &ScriptValue) -> Option<[u8; 3]> {
    let ScriptValue::List(list) = v else { return None };
    list.iter().map(|n| u8::try_from(n.as_integer()?).ok()).collect::<Option<Vec<u8>>>()?.try_into().ok()
}

/// Ce fichier est-il une de ces listes ?
pub fn is_ours(path: &str, text: &[u8]) -> bool {
    is_kind(path, text, "clothes")
}

/// Tous les fichiers d'une ressource, ou rien : celui qui est faux, et pourquoi.
pub fn folder<'a>(files: impl IntoIterator<Item = (&'a str, &'a [u8])>) -> Result<Clothes, (&'a str, String)> {
    let mut all = Clothes::new();
    for (path, text) in files {
        for (name, one) in parse(text, true).map_err(|why| (path, why))? {
            if all.contains_key(&name) {
                return Err((path, format!("clothes.{name}: already in another file of this resource")));
            }
            all.insert(name, one);
        }
    }
    Ok(all)
}

/// Les vêtements qu'ajoute la ressource de ce dossier. Une liste fausse, et aucun : la console le dit en préparant l'envoi aux joueurs.
pub fn of(resource: &Path) -> Clothes {
    let lists = crate::stream::files_of(resource).into_iter().filter(|(path, _)| is_list(path));
    let ours: Vec<(String, Vec<u8>)> = lists.filter_map(|(path, file)| Some((path, std::fs::read(file).ok()?))).filter(|(path, text)| is_ours(path, text)).collect();
    folder(ours.iter().map(|(path, text)| (path.as_str(), text.as_slice()))).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(dead_code)]
    mod fake_files {
        include!("tests/fake_files.rs");
    }
    use fake_files::{models, named_pictures};

    const CLOSET: &str = r#"{ "format": 1, "name": "Ma collection", "clothes": { "mon_tee": { "like": "B0AAF489", "tints": [30, 0, 255] }, "veste": { "like": "0000000a", "tints": [1, 2, 3] } } }"#;

    #[test]
    fn a_closet_is_read() {
        let all = read(CLOSET.as_bytes()).unwrap();
        assert_eq!(all, Clothes::from([("mon_tee".into(), Garment { like: 0xb0aa_f489, look: Look::Tints([30, 0, 255]), shape: None }), ("veste".into(), Garment { like: 10, look: Look::Tints([1, 2, 3]), shape: None })]));
        assert!(is_ours("stream/clothes.json", CLOSET.as_bytes()) && !is_ours("stream/clothes.ztd", CLOSET.as_bytes()) && !is_ours("stream/a.json", br#"{"format":1,"vehicles":{}}"#));
    }

    #[test]
    fn a_hairstyle_takes_a_hair_color_by_its_name_or_its_code() {
        let of = |color: &str| parse(CLOSET.replacen("\"tints\": [1, 2, 3]", &format!("\"color\": {color}"), 1).as_bytes(), true).map(|all| all["veste"].clone());
        let pink = Garment { like: 10, look: Look::Hair(0x88f3_b695), shape: None };
        assert_eq!((of("\"hair_color_bright_pink\""), of("\"88f3b695\"")), (Ok(pink.clone()), Ok(pink)));
        for wrong in ["\"bright_pink\"", "\"Tie_Front_Shrug_Black_Crochet\"", "12", "\"00000000\""] {
            assert!(of(wrong).unwrap_err().contains("clothes.veste.color"), "{wrong}");
        }
        assert!(of("\"88f3b695\", \"tints\": [1, 2, 3]").unwrap_err().contains("clothes.veste: expected tints, a picture, or color"));
    }

    #[test]
    fn a_garment_takes_the_picture_of_its_creator() {
        let of = |picture: &str| parse(CLOSET.replacen("\"tints\": [1, 2, 3]", &format!("\"picture\": {picture}"), 1).as_bytes(), true);
        let all = of("\"My_Jacket.ztd\"").unwrap();
        assert_eq!(all["veste"], Garment { like: 10, look: Look::Picture("my_jacket".into()), shape: None });
        for wrong in ["\"my_jacket.png\"", "\"stream/my_jacket.ztd\"", "\".ztd\"", "3"] {
            assert!(of(wrong).unwrap_err().contains("clothes.veste.picture"), "{wrong}");
        }
        assert!(of("\"my_jacket.ztd\", \"tints\": [1, 2, 3]").unwrap_err().contains("expected tints, a picture, or color"));
        // Son fichier doit être là, et porter une image.
        let good = named_pictures(&[(7, (64, 64))]);
        let open = |bytes: Option<&[u8]>| lost_file(&all, |name| bytes.filter(|_| name == "my_jacket.ztd").map(|b| std::io::Cursor::new(b.to_vec())));
        assert_eq!(open(Some(&good)), None);
        assert!(open(None).unwrap().contains("is not in the stream folder") && open(Some(b"rien")).unwrap().contains("has no picture"));
    }

    /// La fiche du jeu nomme ses trois dessins ainsi : le nom, « +lo », « +hi » (vérifié sur une vraie veste). Les nôtres suivent le même ordre : intervertis, on voyait de près le modèle de loin, et le t-shirt le
    /// traversait (02/01/2027).
    #[test]
    fn the_three_files_of_a_shape_follow_the_game() {
        let of_game = ["", "+lo", "+hi"].map(|end| crate::hash::code64(format!("jacketblouson_mr1_000_loose_o_hl_long_full{end}").as_bytes()));
        assert_eq!(of_game, [0xee9b_a34c_3ce7_0871, 0xe26f_18e3_4899_80fb, 0xcb6a_1038_9955_d4cc]);
        assert_eq!(shape_files("veste"), ["veste_mid", "veste", "veste_hi"]);
    }

    /// Une forme à soi va avec des teintes, une image, ou rien ; ses trois dessins sont là.
    #[test]
    fn a_garment_takes_the_shape_of_its_creator() {
        let of = |line: &str| parse(CLOSET.replacen("\"tints\": [1, 2, 3]", line, 1).as_bytes(), true);
        for (line, look) in [
            ("\"shape\": \"My_Jacket\"", Look::Same),
            ("\"shape\": \"my_jacket\", \"tints\": [1, 2, 3]", Look::Tints([1, 2, 3])),
            ("\"shape\": \"my_jacket\", \"picture\": \"my_jacket.ztd\"", Look::Picture("my_jacket".into())),
        ] {
            assert_eq!(of(line).unwrap()["veste"], Garment { like: 10, look, shape: Some("my_jacket".into()) });
        }
        for wrong in ["\"my_jacket.zdd\"", "\"stream/my_jacket\"", "\"\"", "3"] {
            assert!(of(&format!("\"shape\": {wrong}")).unwrap_err().contains("clothes.veste.shape"), "{wrong}");
        }
        let all = of("\"shape\": \"my_jacket\"").unwrap();
        let open = |there: &[(&str, &[u8])]| lost_file(&all, |name| there.iter().find(|f| f.0 == name).map(|f| std::io::Cursor::new(f.1.to_vec())));
        let good = models();
        assert_eq!(open(&[("my_jacket.zdd", &good), ("my_jacket_mid.zdd", &good), ("my_jacket_hi.zdd", &good)]), None);
        assert!(open(&[("my_jacket.zdd", &good), ("my_jacket_mid.zdd", &good)]).unwrap().contains("my_jacket_hi.zdd is not in the stream folder"));
        assert!(open(&[("my_jacket.zdd", &good), ("my_jacket_mid.zdd", &good[..900]), ("my_jacket_hi.zdd", &good)]).unwrap().contains("my_jacket_mid.zdd would crash the game"));
    }

    #[test]
    fn one_wrong_line_refuses_the_whole_file_and_says_where() {
        for (from, to, says) in [
            ("\"format\": 1", "\"format\": 2", "format"),
            ("\"clothes\"", "\"dress\"", "unknown name \"dress\""),
            ("\"veste\"", "\"Veste\"", "small letters"),
            ("\"0000000a\"", "\"00000000\"", "clothes.veste.like"),
            ("\"0000000a\"", "\"tshirt\"", "clothes.veste.like"),
            ("\"0000000a\"", "10", "clothes.veste.like"),
            ("[1, 2, 3]", "[1, 2]", "clothes.veste.tints"),
            ("[1, 2, 3]", "[1, 2, 256]", "clothes.veste.tints"),
            ("[1, 2, 3]", "[1, 2, 3, 4]", "clothes.veste.tints"),
            ("[1, 2, 3]", "\"red\"", "clothes.veste.tints"),
            ("\"tints\": [1, 2, 3]", "\"tint\": [1, 2, 3]", "unknown name \"tint\""),
            (", \"tints\": [1, 2, 3]", "", "clothes.veste: expected tints, a picture, or color"),
        ] {
            let wrong = CLOSET.replacen(from, to, 1);
            assert_ne!(wrong, CLOSET, "{from}");
            let why = parse(wrong.as_bytes(), true).unwrap_err();
            assert!(why.contains(says), "{to} : {why}");
        }
        assert!(read(&vec![b' '; MAX_FILE + 1]).is_err());
    }

    #[test]
    fn a_name_belongs_to_one_file() {
        let other = CLOSET.replace("mon_tee", "ton_tee").replace("veste", "pull");
        assert_eq!(folder([("stream/a.json", CLOSET.as_bytes()), ("stream/b.json", other.as_bytes())]).unwrap().len(), 4);
        assert_eq!(folder([("stream/a.json", CLOSET.as_bytes()), ("stream/b.json", CLOSET.as_bytes())]).unwrap_err().0, "stream/b.json");
    }
}
