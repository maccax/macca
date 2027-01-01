//! Des objets que le jeu pose lui-même dans son monde, à la demande d'une ressource : « ce modèle, à cet endroit », dans une liste de son dossier `stream/`. Un bâtiment, une rampe, cent palmiers :
//! ils viennent et s'en vont avec la distance, comme ceux de la carte. Le contrat : `docs/scripting/stream.md`. Le serveur et le jeu lisent la même chose, ici.

use std::path::Path;

use crate::json;
use crate::map_changes::{is_kind, keys, position, turn};
use crate::value::ScriptValue;

const FORMAT: i64 = 1;
/// Un fichier, au plus.
pub const MAX_FILE: usize = 4 << 20;
/// Tout un serveur, au plus.
pub const MAX_PLACES: usize = 1 << 16;
/// D'où un objet se voit, au plus (m).
const FARTHEST: f64 = 3_000.0;

/// Un objet posé.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// Le nom de son modèle, en minuscules : un objet déclaré par un `.ztyp` de la ressource, ou un objet du jeu.
    pub model: String,
    pub at: [f32; 3],
    /// Comment il est tourné (x, y, z, w).
    pub turn: [f32; 4],
    /// D'où il se voit, en mètres ; sans rien, comme le dit son modèle.
    pub far: Option<f32>,
}

/// Lit un fichier chez le joueur. Un réglage qu'il ne connaît pas vient d'un serveur plus récent : il s'ignore, le reste vaut.
pub fn read(text: &[u8]) -> Result<Vec<Place>, String> {
    parse(text, false)
}

/// Lit un fichier entier : une seule ligne fausse, et rien n'en est gardé. L'erreur dit où.
fn parse(text: &[u8], strict: bool) -> Result<Vec<Place>, String> {
    if text.len() > MAX_FILE {
        return Err(format!("more than {} MB", MAX_FILE >> 20));
    }
    // La marque que des éditeurs de Windows posent en tête d'un fichier.
    let whole = json::decode(text.strip_prefix(b"\xef\xbb\xbf").unwrap_or(text))?;
    let whole = keys(&whole, "", &["format", "name", "places"], strict)?;
    if whole.get("format").and_then(|f| f.as_integer()) != Some(FORMAT) {
        return Err(format!("format: expected {FORMAT}"));
    }
    let Some(ScriptValue::List(list)) = whole.get("places") else { return Err("places: expected a list".to_owned()) };
    if list.len() > MAX_PLACES {
        return Err(format!("places: more than {MAX_PLACES}"));
    }
    list.iter().enumerate().map(|(k, v)| one(v, &format!("places[{k}]"), strict)).collect()
}

fn one(v: &ScriptValue, at: &str, strict: bool) -> Result<Place, String> {
    let all = keys(v, at, &["model", "at", "turn", "heading", "far"], strict)?;
    let named = |n: &str| (1..=64).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'));
    let model = all.get("model").and_then(|m| m.as_text()).filter(|m| named(m)).ok_or_else(|| format!("{at}.model: expected the name of an object"))?;
    let place = position(all.get("at")).ok_or_else(|| format!("{at}.at: expected [x, y, z], in metres"))?;
    let turned = match (all.get("turn"), all.get("heading")) {
        (None, None) => [0.0, 0.0, 0.0, 1.0],
        (Some(_), None) => turn(all.get("turn")).ok_or_else(|| format!("{at}.turn: expected a rotation [x, y, z, w] of length 1"))?,
        // Un cap, en degrés : le tour le plus courant, à plat.
        (None, Some(h)) => {
            let half = h.as_float().filter(|h| h.abs() <= 360.0).ok_or_else(|| format!("{at}.heading: expected degrees, from 0 to 360"))?.to_radians() / 2.0;
            [0.0, 0.0, half.sin() as f32, half.cos() as f32]
        }
        _ => return Err(format!("{at}: turn or heading, not both")),
    };
    let far = match all.get("far") {
        None => None,
        Some(n) => Some(n.as_float().filter(|n| (1.0..=FARTHEST).contains(n)).ok_or_else(|| format!("{at}.far: expected a distance from 1 to {FARTHEST} metres"))? as f32),
    };
    Ok(Place { model: model.to_ascii_lowercase(), at: place, turn: turned, far })
}

/// Ce fichier est-il une de ces listes ?
pub fn is_ours(path: &str, text: &[u8]) -> bool {
    is_kind(path, text, "places")
}

/// Tous les fichiers d'une ressource, ou rien : celui qui est faux, et pourquoi. Rend combien d'objets ils posent.
pub fn folder<'a>(files: impl IntoIterator<Item = (&'a str, &'a [u8])>) -> Result<usize, (&'a str, String)> {
    files.into_iter().try_fold(0, |n, (path, text)| Ok(n + parse(text, true).map_err(|why| (path, why))?.len()))
}

/// Celles d'une ressource sur le disque, comme le serveur les lit (essais).
pub fn of_folder(resource: &Path) -> Vec<(String, Vec<u8>)> {
    crate::stream::files_of(resource).into_iter().filter_map(|(path, file)| Some((path, std::fs::read(file).ok()?))).filter(|(path, text)| is_ours(path, text)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = r#"{ "format": 1, "name": "Ma plage", "places": [
        { "model": "My_Terrace", "at": [-2030.0, -5690.5, 1.25], "heading": 90 },
        { "model": "my_crate", "at": [1, 2, 3], "turn": [0, 0, 0.6, 0.8], "far": 120 },
        { "model": "my_crate", "at": [1, 2, 4] }
    ] }"#;

    #[test]
    fn a_list_says_what_goes_where() {
        let all = read(LIST.as_bytes()).unwrap();
        assert_eq!((all.len(), all[0].model.as_str(), all[0].at, all[0].far), (3, "my_terrace", [-2030.0, -5690.5, 1.25], None));
        let [x, y, z, w] = all[0].turn;
        assert!(x == 0.0 && y == 0.0 && (z - 0.5f32.sqrt()).abs() < 1e-6 && (w - 0.5f32.sqrt()).abs() < 1e-6);
        assert_eq!((all[1].turn, all[1].far, all[2].turn), ([0.0, 0.0, 0.6, 0.8], Some(120.0), [0.0, 0.0, 0.0, 1.0]));
        assert!(is_ours("stream/places.json", LIST.as_bytes()) && !is_ours("stream/places.zmap", LIST.as_bytes()));
        assert_eq!(folder([("stream/a.json", LIST.as_bytes()), ("stream/b.json", LIST.as_bytes())]), Ok(6));
    }

    #[test]
    fn a_wrong_list_says_where() {
        for (from, to, says) in [
            ("\"format\": 1", "\"format\": 2", "format"),
            ("\"model\": \"My_Terrace\"", "\"model\": \"été\"", "places[0].model"),
            ("[-2030.0, -5690.5, 1.25]", "[-2030.0, -5690.5]", "places[0].at"),
            ("-2030.0", "-203000.0", "places[0].at"),
            ("\"heading\": 90", "\"heading\": 900", "places[0].heading"),
            ("\"heading\": 90", "\"heading\": 90, \"turn\": [0, 0, 0, 1]", "not both"),
            ("0.6, 0.8", "0.6, 0.9", "places[1].turn"),
            ("\"far\": 120", "\"far\": 0", "places[1].far"),
            ("\"far\": 120", "\"fra\": 120", "places[1]"),
        ] {
            let wrong = LIST.replacen(from, to, 1);
            assert_ne!(wrong, LIST, "{from}");
            let (path, why) = folder([("stream/a.json", wrong.as_bytes())]).unwrap_err();
            assert!(path == "stream/a.json" && why.contains(says), "{to} : {why}");
        }
        // Chez le joueur, ce qu'il ne connaît pas s'ignore.
        assert_eq!(read(LIST.replacen("\"far\"", "\"later\"", 1).as_bytes()).unwrap()[1].far, None);
    }
}
