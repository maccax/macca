//! Des vêtements de plus chez le joueur, chacun d'après une pièce de la garde-robe du jeu, dans d'autres teintes de sa palette et sous un nom à lui : une liste dans le dossier `stream/` d'une ressource.
//! Elle ne dit que des noms et des lignes de palette ; le contrat : `docs/scripting/added-clothes.md`. Le serveur et le jeu lisent la même chose, ici.

use std::collections::BTreeMap;
use std::path::Path;

use crate::added_vehicles::{LONGEST, good_name};
use crate::json;
use crate::map_changes::{is_list, keys};
use crate::value::ScriptValue;

const FORMAT: i64 = 1;
/// Un fichier, au plus.
pub const MAX_FILE: usize = 1 << 20;
/// Tout un serveur, au plus : le jeu a 35 000 places, et ses 19 828 pièces en prennent une chacune.
pub const MAX_CLOTHES: usize = 8192;

/// Un vêtement de plus : la pièce dont il part, et une ligne de sa palette pour chacune de ses trois zones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Garment {
    pub like: u32,
    pub tints: [u8; 3],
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
    let all = keys(v, at, &["like", "tints"], strict)?;
    let code = |t: &str| (t.len() == 8 && t.bytes().all(|b| b.is_ascii_hexdigit())).then(|| u32::from_str_radix(t, 16).ok()).flatten().filter(|c| *c != 0);
    let like = all.get("like").and_then(|l| l.as_text()).and_then(code).ok_or_else(|| format!("{at}.like: expected a piece of the game, eight hexadecimal digits"))?;
    let tints = all.get("tints").and_then(|t| three(t)).ok_or_else(|| format!("{at}.tints: expected three numbers from 0 to 255"))?;
    Ok(Garment { like, tints })
}

/// Trois lignes de palette, dans l'ordre.
fn three(v: &ScriptValue) -> Option<[u8; 3]> {
    let ScriptValue::List(list) = v else { return None };
    list.iter().map(|n| u8::try_from(n.as_integer()?).ok()).collect::<Option<Vec<u8>>>()?.try_into().ok()
}

/// Ce fichier est-il une de ces listes ?
pub fn is_ours(path: &str, text: &[u8]) -> bool {
    let has = |word: &[u8]| text.windows(word.len()).any(|w| w == word);
    is_list(path) && has(b"\"format\"") && has(b"\"clothes\"")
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

    const CLOSET: &str = r#"{ "format": 1, "name": "Ma collection", "clothes": { "mon_tee": { "like": "B0AAF489", "tints": [30, 0, 255] }, "veste": { "like": "0000000a", "tints": [1, 2, 3] } } }"#;

    #[test]
    fn a_closet_is_read() {
        let all = read(CLOSET.as_bytes()).unwrap();
        assert_eq!(all, Clothes::from([("mon_tee".into(), Garment { like: 0xb0aa_f489, tints: [30, 0, 255] }), ("veste".into(), Garment { like: 10, tints: [1, 2, 3] })]));
        assert!(is_ours("stream/clothes.json", CLOSET.as_bytes()) && !is_ours("stream/clothes.ztd", CLOSET.as_bytes()) && !is_ours("stream/a.json", br#"{"format":1,"vehicles":{}}"#));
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
