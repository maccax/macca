//! Les images d'une ressource qui passent devant celles du jeu : un mur, un trottoir, une enseigne, sans toucher à un modèle. Une liste dans son dossier `stream/` dit lesquels de ses dictionnaires
//! d'images ; le contrat : `docs/scripting/stream.md`. Le serveur et le jeu lisent la même chose, ici.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Seek};

use crate::json;
use crate::map_changes::{is_list, keys};
use crate::stream::picture_codes;
use crate::value::ScriptValue;

const FORMAT: i64 = 1;
/// Un fichier, au plus.
pub const MAX_FILE: usize = 1 << 16;
/// Les images que tout un serveur peut changer : la table du jeu a 512 places, il en prend la moitié, et la refait ailleurs aux trois quarts, pendant qu'on la lit.
pub const MAX_PICTURES: usize = 120;

/// Les dictionnaires d'une liste, comme le jeu les nomme : `my_street.ztd`.
pub type Dictionaries = BTreeSet<String>;
/// Les images du jeu qu'une ressource change : le code de chacune, et le dictionnaire qui la porte.
pub type Changed = BTreeMap<u64, String>;

/// Lit un fichier chez le joueur. Un réglage qu'il ne connaît pas vient d'un serveur plus récent : il s'ignore, le reste vaut.
pub fn read(text: &[u8]) -> Result<Dictionaries, String> {
    parse(text, false)
}

fn parse(text: &[u8], strict: bool) -> Result<Dictionaries, String> {
    if text.len() > MAX_FILE {
        return Err(format!("more than {} KB", MAX_FILE >> 10));
    }
    let whole = json::decode(text.strip_prefix(b"\xef\xbb\xbf").unwrap_or(text))?;
    let whole = keys(&whole, "", &["format", "name", "pictures"], strict)?;
    if whole.get("format").and_then(|f| f.as_integer()) != Some(FORMAT) {
        return Err(format!("format: expected {FORMAT}"));
    }
    let Some(ScriptValue::List(list)) = whole.get("pictures") else { return Err("pictures: expected a list of files, like [\"my_street.ztd\"]".to_owned()) };
    list.iter()
        .map(|one| one.as_text().map(str::to_ascii_lowercase).filter(|n| n.len() > 4 && n.ends_with(".ztd") && !n.contains(['/', '\\'])).ok_or_else(|| "pictures: expected the name of a .ztd file of this resource, without its folder".to_owned()))
        .collect()
}

/// Ce fichier est-il une de ces listes ?
pub fn is_ours(path: &str, text: &[u8]) -> bool {
    let has = |word: &[u8]| text.windows(word.len()).any(|w| w == word);
    is_list(path) && has(b"\"format\"") && has(b"\"pictures\"")
}

/// Ce que changent toutes les listes d'une ressource, ou rien : celle qui est fausse, et pourquoi. `open` : un fichier de son dossier `stream/`, par le nom que le jeu lui donne.
pub fn folder<'a, F: Read + Seek>(lists: impl IntoIterator<Item = (&'a str, &'a [u8])>, open: impl Fn(&str) -> Option<F>) -> Result<Changed, (&'a str, String)> {
    let mut all = Changed::new();
    for (path, text) in lists {
        for name in parse(text, true).map_err(|why| (path, why))? {
            let mut file = open(&name).ok_or_else(|| (path, format!("pictures: {name} is not in the stream folder of this resource")))?;
            let codes = picture_codes(&mut file).ok_or_else(|| (path, format!("pictures: {name} has no picture the game could find by its name")))?;
            if let Some(other) = codes.into_iter().find_map(|code| all.insert(code, name.clone()).filter(|other| *other != name)) {
                return Err((path, format!("pictures: {other} and {name} have the same picture")));
            }
        }
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = r#"{ "format": 1, "name": "Ma rue", "pictures": ["My_Street.ztd", "my_walls.ztd"] }"#;

    #[allow(dead_code)]
    mod fake_files {
        include!("tests/fake_files.rs");
    }
    use fake_files::named_pictures;

    #[test]
    fn a_list_names_dictionaries() {
        assert_eq!(read(LIST.as_bytes()).unwrap(), Dictionaries::from(["my_street.ztd".to_owned(), "my_walls.ztd".to_owned()]));
        assert!(is_ours("stream/pictures.json", LIST.as_bytes()) && !is_ours("stream/pictures.ztd", LIST.as_bytes()) && !is_ours("stream/a.json", br#"{"format":1,"clothes":{}}"#));
    }

    #[test]
    fn a_folder_says_which_pictures_it_changes() {
        const SIZE: (u16, u16) = (64, 64);
        let seen = |street: &[u64], walls: Option<&[u64]>| {
            let file = |codes: &[u64]| std::io::Cursor::new(named_pictures(&codes.iter().map(|c| (*c, SIZE)).collect::<Vec<_>>()));
            folder([("stream/pictures.json", LIST.as_bytes())], |name| if name == "my_street.ztd" { Some(file(street)) } else { walls.map(&file) }).map_err(|(path, why)| {
                assert_eq!(path, "stream/pictures.json");
                why
            })
        };
        let (street, walls) = ("my_street.ztd".to_owned(), "my_walls.ztd".to_owned());
        assert_eq!(seen(&[1, 2], Some(&[3])), Ok(Changed::from([(1, street.clone()), (2, street), (3, walls)])));
        assert_eq!(seen(&[1], None).unwrap_err(), "pictures: my_walls.ztd is not in the stream folder of this resource");
        assert_eq!(seen(&[1, 2], Some(&[2])).unwrap_err(), "pictures: my_street.ztd and my_walls.ztd have the same picture");
        assert_eq!(seen(&[1, 0], Some(&[3])).unwrap_err(), "pictures: my_street.ztd has no picture the game could find by its name");
    }

    #[test]
    fn a_wrong_list_says_what() {
        for (from, to, says) in [
            ("\"format\": 1", "\"format\": 2", "format"),
            ("\"pictures\"", "\"images\"", "unknown name \"images\""),
            ("[\"My_Street.ztd\", \"my_walls.ztd\"]", "\"my_street.ztd\"", "expected a list"),
            ("My_Street.ztd", "stream/my_street.ztd", "without its folder"),
            ("My_Street.ztd", "my_street.ytd", ".ztd"),
            ("\"My_Street.ztd\"", "3", ".ztd"),
        ] {
            let wrong = LIST.replacen(from, to, 1);
            assert_ne!(wrong, LIST, "{from}");
            let why = parse(wrong.as_bytes(), true).unwrap_err();
            assert!(why.contains(says), "{to} : {why}");
        }
        // Chez le joueur, ce qu'il ne connaît pas s'ignore.
        assert!(read(LIST.replacen("\"name\"", "\"later\"", 1).as_bytes()).is_ok());
    }
}
