//! Des objets que le jeu pose lui-même, déplacés ou cachés chez le joueur, ses fichiers intacts : un `.json` par lieu, dans le dossier `stream/` d'une ressource comme le reste de ce qui change
//! le jeu. Écrit par un outil, ou à la main. Le serveur et le jeu lisent la même chose, ici.

use std::collections::HashMap;

use crate::json;
use crate::value::ScriptValue;

const FORMAT: i64 = 1;
/// Un fichier, au plus.
pub const MAX_FILE: usize = 4 << 20;
/// Tous ceux d'une ressource, au plus : leur lecture arrête l'image du joueur.
pub const MAX_FILES: usize = 32 * MAX_FILE;
/// Tout un serveur, au plus : une dizaine de Mo chez chaque joueur, qui recompte.
pub const MAX_CHANGES: usize = 1 << 18;
/// Aucune place du monde n'est plus loin du centre.
const EDGE: f64 = 20_000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    /// Il n'est pas créé.
    Hide,
    /// Sa nouvelle place, et comment il est tourné (x, y, z, w) si cela change.
    Place { to: [f32; 3], turn: Option<[f32; 4]> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    /// Son rang dans la carte, ses lots comptés après ses objets.
    pub rank: u16,
    /// Dans un lot, laquelle de ses copies : la version lointaine d'un objet en est une.
    pub copy: Option<u16>,
    /// Le code que la carte lui donne, ou celui de son lot.
    pub object: u64,
    /// Sa place dans le fichier du jeu : autre chose là, et rien ne s'écrit.
    pub was: [f32; 3],
    pub what: What,
}

/// Ce qui change dans une carte du jeu.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapEdit {
    /// Combien d'objets elle pose : une autre version de la carte se reconnaît d'abord à cela.
    pub objects: u16,
    /// Par rang, puis par copie.
    pub changes: Vec<Change>,
}

/// Les cartes changées, par leur identité de 64 bits.
pub type MapChanges = HashMap<u64, MapEdit>;
/// Un objet du monde : sa carte, son rang, sa copie.
pub type Spot = (u64, u16, Option<u16>);

/// Lit un fichier entier : une seule ligne fausse, et rien n'en est gardé. L'erreur dit où. Chez le joueur aussi : une carte dont un réglage manque serait pire que celle du jeu.
pub fn read(text: &[u8]) -> Result<MapChanges, String> {
    if text.len() > MAX_FILE {
        return Err(format!("more than {} MB", MAX_FILE >> 20));
    }
    // La marque que des éditeurs de Windows posent en tête d'un fichier.
    let whole = json::decode(text.strip_prefix(b"\xef\xbb\xbf").unwrap_or(text))?;
    let whole = keys(&whole, "", &["format", "name", "maps"], true)?;
    match whole.get("format").and_then(|f| f.as_integer()) {
        Some(FORMAT) => {}
        _ => return Err(format!("format: expected {FORMAT}")),
    }
    let Some(ScriptValue::Table(maps)) = whole.get("maps") else { return Err("maps: expected an object".to_owned()) };
    let mut all = MapChanges::new();
    for (key, map) in maps {
        let key = key.as_text().unwrap_or_default();
        let at = format!("maps.{key}");
        let identity = code(key).ok_or_else(|| format!("{at}: a map is named by its 16 hexadecimal digits"))?;
        let edit = edit(map, &at)?;
        // Une carte où rien ne change ne se garde pas : seuls les objets se comptent.
        if !edit.changes.is_empty() && all.insert(identity, edit).is_some() {
            return Err(format!("{at}: this map is there twice"));
        }
    }
    Ok(all)
}

/// Le seul `.json` que `stream/` accepte est une de ces listes.
pub fn is_list(path: &str) -> bool {
    path.get(path.len().saturating_sub(5)..).is_some_and(|end| end.eq_ignore_ascii_case(".json"))
}

/// Les sortes de listes que `stream/` accepte, par le mot qui les tient.
const KINDS: [&str; 6] = ["maps", "vehicles", "clothes", "weapons", "places", "pictures"];

/// Ce fichier est-il une liste de cette sorte ? Seul le premier niveau le dit : `vehicles` est aussi un réglage d'une arme.
pub(crate) fn is_kind(path: &str, text: &[u8], kind: &str) -> bool {
    const FORMAT: &[u8] = b"\"format\"";
    is_list(path) && kind_of(text) == Some(kind) && text.windows(FORMAT.len()).any(|w| w == FORMAT)
}

/// Le premier mot du premier niveau qui est une sorte ; la suite ne se lit pas.
fn kind_of(text: &[u8]) -> Option<&'static str> {
    let (mut depth, mut at, mut word) = (0usize, 0usize, None);
    while let Some(b) = text.get(at) {
        match b {
            b'"' => {
                let start = at + 1;
                at = start;
                while !matches!(text.get(at), None | Some(b'"')) {
                    at += if text[at] == b'\\' { 2 } else { 1 };
                }
                word = text.get(start..at);
            }
            b':' if depth == 1 => {
                if let Some(kind) = KINDS.into_iter().find(|k| word == Some(k.as_bytes())) {
                    return Some(kind);
                }
            }
            b'{' | b'[' => depth += 1,
            b'}' | b']' => depth = depth.saturating_sub(1),
            b',' => word = None,
            _ => {}
        }
        at += 1;
    }
    None
}

/// Ce fichier est-il une de ces listes ? Un autre `.json` n'a rien à faire là, et le serveur le dit.
pub fn is_ours(path: &str, text: &[u8]) -> bool {
    is_kind(path, text, "maps")
}

/// Tous les fichiers d'une ressource, ou rien : celui qui est faux, et pourquoi.
pub fn folder<'a>(files: impl IntoIterator<Item = (&'a str, &'a [u8])>) -> Result<MapChanges, (&'a str, String)> {
    let (mut paths, mut lists, mut weight) = (Vec::new(), Vec::new(), 0);
    for (path, text) in files {
        weight += text.len();
        if weight > MAX_FILES {
            return Err((path, format!("the lists of this resource weigh more than {} MB", MAX_FILES >> 20)));
        }
        lists.push(read(text).map_err(|why| (path, why))?);
        paths.push(path);
    }
    let (all, lost) = merge(&lists);
    let Some(&(k, first, (map, rank, _))) = lost.iter().min() else { return Ok(all) };
    let why = if lists[k][&map].objects == lists[first][&map].objects {
        format!("the object at rank {rank} is already in another file of this resource, {}", paths[first])
    } else {
        format!("{} counts another number of objects in this map: one of the two is made for another version of the game", paths[first])
    };
    Err((paths[k], format!("maps.{map:016x}: {why}")))
}

/// Combien d'objets ces changements touchent.
pub fn count(all: &MapChanges) -> usize {
    all.values().map(|m| m.changes.len()).sum()
}

/// Plusieurs listes en une seule, au serveur comme dans le jeu. Un objet suit la première qui le change, et une carte, la version du jeu de la première qui la nomme. Rend aussi ce que les autres
/// perdent : le rang de la liste, celui de la liste qui le garde, et l'objet.
pub fn merge<'a>(lists: impl IntoIterator<Item = &'a MapChanges>) -> (MapChanges, Vec<(usize, usize, Spot)>) {
    let (mut all, mut lost) = (MapChanges::new(), Vec::new());
    let (mut named, mut held) = (HashMap::new(), HashMap::new());
    for (k, list) in lists.into_iter().enumerate() {
        for (map, edit) in list {
            let there = all.entry(*map).or_insert_with(|| MapEdit { objects: edit.objects, changes: Vec::new() });
            let first = *named.entry(*map).or_insert(k);
            for c in &edit.changes {
                let spot = (*map, c.rank, c.copy);
                let keeper = if edit.objects == there.objects { *held.entry(spot).or_insert(k) } else { first };
                if keeper == k { there.changes.push(c.clone()) } else { lost.push((k, keeper, spot)) }
            }
        }
    }
    all.values_mut().for_each(|m| m.changes.sort_unstable_by_key(order));
    (all, lost)
}

fn order(c: &Change) -> (u16, Option<u16>) {
    (c.rank, c.copy)
}

/// Les valeurs d'un objet JSON, par leur nom. `strict` : un nom inconnu est une erreur, une faute de frappe ne doit pas faire croire que tout va bien. Sinon il
/// s'ignore : il vient d'une version plus récente.
pub(crate) fn keys<'a>(v: &'a ScriptValue, at: &str, known: &[&str], strict: bool) -> Result<HashMap<&'a str, &'a ScriptValue>, String> {
    let ScriptValue::Table(pairs) = v else { return Err(format!("{at}{}expected an object", if at.is_empty() { "" } else { ": " })) };
    let mut all = HashMap::new();
    for (k, v) in pairs {
        let k = k.as_text().unwrap_or_default();
        if !known.contains(&k) {
            if !strict {
                continue;
            }
            return Err(format!("{at}{}unknown name \"{k}\"", if at.is_empty() { "" } else { ": " }));
        }
        all.insert(k, v);
    }
    Ok(all)
}

/// Seize chiffres hexadécimaux, jamais zéro.
fn code(text: &str) -> Option<u64> {
    let plain = text.len() == 16 && text.bytes().all(|b| b.is_ascii_hexdigit());
    u64::from_str_radix(text, 16).ok().filter(|c| plain && *c != 0)
}

fn numbers<const N: usize>(v: Option<&&ScriptValue>) -> Option<[f64; N]> {
    let Some(ScriptValue::List(l)) = v else { return None };
    let all: Vec<f64> = l.iter().filter_map(|n| n.as_float()).filter(|n| n.is_finite()).collect();
    if l.len() == N { all.try_into().ok() } else { None }
}
pub(crate) fn position(v: Option<&&ScriptValue>) -> Option<[f32; 3]> {
    numbers::<3>(v).filter(|p| p.iter().all(|n| n.abs() <= EDGE)).map(|p| p.map(|n| n as f32))
}

fn edit(v: &ScriptValue, at: &str) -> Result<MapEdit, String> {
    let map = keys(v, at, &["objects", "changes"], true)?;
    let small = |v: Option<&&ScriptValue>| v.and_then(|n| n.as_integer()).and_then(|n| u16::try_from(n).ok());
    let objects = small(map.get("objects")).ok_or_else(|| format!("{at}.objects: expected how many objects this map holds"))?;
    let Some(ScriptValue::List(list)) = map.get("changes") else { return Err(format!("{at}.changes: expected a list")) };
    let mut changes = Vec::with_capacity(list.len());
    for (i, c) in list.iter().enumerate() {
        let at = format!("{at}.changes[{i}]");
        let c = keys(c, &at, &["object", "rank", "copy", "was", "to", "turn", "hide"], true)?;
        let object = c.get("object").and_then(|o| o.as_text()).and_then(code).ok_or_else(|| format!("{at}.object: expected 16 hexadecimal digits"))?;
        let rank = small(c.get("rank")).ok_or_else(|| format!("{at}.rank: expected the object's rank in its map"))?;
        let copy = match c.get("copy") {
            None => None,
            some => Some(small(some).ok_or_else(|| format!("{at}.copy: expected a rank"))?),
        };
        // Un objet a un rang ; une copie d'un lot, dont le rang vient après tous les objets, en a deux.
        if (rank < objects) != copy.is_none() {
            return Err(format!("{at}.rank: this map holds {objects} objects, a rank past them is a batch and needs \"copy\""));
        }
        let was = position(c.get("was")).ok_or_else(|| format!("{at}.was: expected [x, y, z]"))?;
        let turn = match c.get("turn") {
            None => None,
            some => Some(turn(some).ok_or_else(|| format!("{at}.turn: expected a rotation [x, y, z, w] of length 1"))?),
        };
        let what = match (c.get("hide"), c.get("to")) {
            (Some(ScriptValue::Boolean(true)), None) if turn.is_none() => What::Hide,
            (None, Some(to)) => What::Place { to: position(Some(to)).ok_or_else(|| format!("{at}.to: expected [x, y, z]"))?, turn },
            (None, None) if turn.is_some() => What::Place { to: was, turn },
            _ => return Err(format!("{at}: expected either \"to\", \"turn\" or \"hide\": true")),
        };
        changes.push(Change { rank, copy, object, was, what });
    }
    changes.sort_by_key(order);
    if let Some(two) = changes.windows(2).find(|w| order(&w[0]) == order(&w[1])) {
        return Err(format!("{at}.changes: the object at rank {} is there twice", two[0].rank));
    }
    Ok(MapEdit { objects, changes })
}

pub(crate) fn turn(v: Option<&&ScriptValue>) -> Option<[f32; 4]> {
    let t = numbers::<4>(v)?;
    let length = t.iter().map(|n| n * n).sum::<f64>().sqrt();
    ((length - 1.0).abs() < 1e-3).then(|| t.map(|n| (n / length) as f32))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Vu en jeu le 30/12/2026 : une arme qui règle ses dégâts contre les véhicules (`vehicles`) passait pour une liste de véhicules, et rien n'en partait.
    #[test]
    fn a_list_is_known_by_its_first_level_only() {
        for (text, kind) in [
            (r#"{"format":1,"weapons":{"a":{"tuning":{"vehicles":2}}}}"#, Some("weapons")),
            (r#"{"name":"maps","weapons":{},"format":1}"#, Some("weapons")),
            (r#"{"name":"a \"maps\": {","clothes":{}}"#, Some("clothes")),
            (r#"{"format":1,"more":{"maps":1}}"#, None),
            (r#"[{"maps":1}]"#, None),
            (r#"{"maps"#, None),
            (r#"{"format":1,"places" : []}"#, Some("places")),
        ] {
            assert_eq!(kind_of(text.as_bytes()), kind, "{text}");
        }
        assert!(is_kind("stream/a.JSON", br#"{"format":1,"maps":{}}"#, "maps") && !is_kind("stream/a.json", br#"{"maps":{}}"#, "maps") && !is_kind("stream/a.ztd", br#"{"format":1,"maps":{}}"#, "maps"));
    }

    const STREET: &str = r#"{ "format": 1, "name": "Rue des fresques", "maps": { "307d07c2ca97f28d": { "objects": 4, "changes": [
        { "object": "1c0bcae9267f80c2", "rank": 3, "was": [-2747.28, 233.3593, 29.9036], "hide": true },
        { "object": "1fd2814b8a48e5f5", "rank": 2, "was": [-2633.044, 216.7465, 29.6596], "to": [-2631, 216.7465, 29.6596], "turn": [0, 0, 0.70710678, 0.70710678] },
        { "object": "00000000000000ff", "rank": 6, "copy": 5, "was": [1, 2, 3], "hide": true } ] } } }"#;

    #[test]
    fn a_street_is_read_in_the_order_of_its_map() {
        let all = read(STREET.as_bytes()).unwrap();
        let map = &all[&0x307d_07c2_ca97_f28d];
        assert_eq!((all.len(), map.objects, map.changes.iter().map(order).collect::<Vec<_>>()), (1, 4, vec![(2, None), (3, None), (6, Some(5))]));
        let half = std::f32::consts::FRAC_1_SQRT_2;
        assert_eq!(map.changes[0].what, What::Place { to: [-2631.0, 216.7465, 29.6596], turn: Some([0.0, 0.0, half, half]) });
        assert_eq!((map.changes[0].object, map.changes[1].what), (0x1fd2_814b_8a48_e5f5, What::Hide));
        assert_eq!(read(br#"{"format":1,"maps":{}}"#), Ok(MapChanges::new()));
        // Des cartes sans changement ne se gardent pas : on en mettrait des millions sans que le compte bouge.
        assert_eq!(read(br#"{"format":1,"maps":{"0000000000000011":{"objects":4,"changes":[]}}}"#), Ok(MapChanges::new()));
    }

    #[test]
    fn one_wrong_line_refuses_the_whole_file_and_says_where() {
        for (from, to, says) in [
            ("\"format\": 1", "\"format\": 2", "format"),
            ("\"maps\"", "\"map\"", "unknown name \"map\""),
            ("307d07c2ca97f28d", "307d07c2ca97f28", "16 hexadecimal digits"),
            ("307d07c2ca97f28d", "+07d07c2ca97f28d", "16 hexadecimal digits"),
            ("\"objects\": 4", "\"objects\": -4", "maps.307d07c2ca97f28d.objects"),
            ("1fd2814b8a48e5f5", "0000000000000000", "changes[1].object"),
            ("\"rank\": 2", "\"rank\": 3", "at rank 3 is there twice"),
            ("\"rank\": 2", "\"rank\": 4", "changes[1].rank"),
            ("\"rank\": 6, \"copy\": 5", "\"rank\": 6", "needs \"copy\""),
            ("\"rank\": 6", "\"rank\": 1", "changes[2].rank"),
            ("216.7465, 29.6596], \"to\"", "216.7465], \"to\"", "changes[1].was"),
            ("[-2631, ", "[-26310, ", "changes[1].to"),
            ("[-2631, ", "[null, ", "changes[1].to"),
            ("0.70710678]", "0.9]", "changes[1].turn"),
            ("\"hide\": true }", "\"hide\": false }", "changes[0]: expected either"),
            ("\"hide\": true }", "\"hiden\": true }", "unknown name \"hiden\""),
            ("\"hide\": true }", "\"hide\": true, \"to\": [1, 2, 3] }", "changes[0]: expected either"),
            ("] } } }", "] } }", "JSON"),
            // La même carte, écrite en majuscules : la première n'aurait plus d'effet, sans un mot.
            ("] } } }", r#"] }, "307D07C2CA97F28D": { "objects": 4, "changes": [{ "object": "00000000000000ff", "rank": 0, "was": [1, 2, 3], "hide": true }] } } }"#, "is there twice"),
        ] {
            let wrong = STREET.replacen(from, to, 1);
            assert_ne!(wrong, STREET, "{from}");
            let why = read(wrong.as_bytes()).unwrap_err();
            assert!(why.contains(says), "{to} : {why}");
        }
        assert!(read(&vec![b' '; MAX_FILE + 1]).is_err());
        assert_eq!(read(format!("\u{feff}{STREET}").as_bytes()), read(STREET.as_bytes()));
    }

    #[test]
    fn a_resource_is_taken_whole_or_not_at_all() {
        let other = STREET.replace("307d07c2ca97f28d", "0000000000000011");
        let all = folder([("stream/a.json", STREET.as_bytes()), ("stream/b.json", other.as_bytes())]).unwrap();
        assert_eq!((all.len(), count(&all)), (2, 6));
        let (path, why) = folder([("stream/a.json", STREET.as_bytes()), ("stream/b.json", STREET.as_bytes())]).unwrap_err();
        assert!(path == "stream/b.json" && why.contains("rank 2 is already in another file") && why.ends_with("stream/a.json"), "{path} {why}");
        // Aucun objet en commun, mais une carte d'une autre version : c'est ce qui se dit.
        let version = STREET.replace("\"objects\": 4", "\"objects\": 5").replace("\"rank\": 2", "\"rank\": 0").replace("\"rank\": 3", "\"rank\": 1").replace("\"rank\": 6", "\"rank\": 9");
        let (path, why) = folder([("stream/a.json", STREET.as_bytes()), ("stream/b.json", version.as_bytes())]).unwrap_err();
        assert!(path == "stream/b.json" && why.contains("another version of the game"), "{path} {why}");
        let heavy = vec![b' '; MAX_FILES];
        let (path, why) = folder([("stream/a.json", STREET.as_bytes()), ("stream/lourd.json", &heavy[..])]).unwrap_err();
        assert!(path == "stream/lourd.json" && why.contains("weigh more than 128 MB"), "{path} {why}");
        let wrong = STREET.replace("\"rank\": 3", "\"rank\": 30");
        let (path, why) = folder([("stream/a.json", STREET.as_bytes()), ("stream/c.json", wrong.as_bytes())]).unwrap_err();
        assert!(path == "stream/c.json" && why.contains("changes[0].rank"), "{path} {why}");
        assert!(is_ours("stream/rue.JSON", STREET.as_bytes()) && !is_ours("stream/rue.zdr", STREET.as_bytes()) && !is_ours("stream/a.json", br#"{"format": "png"}"#) && !is_list("json"));
    }

    #[test]
    fn the_first_resource_keeps_the_object_that_both_change() {
        let first = read(STREET.as_bytes()).unwrap();
        let more = read(STREET.replace("\"rank\": 2", "\"rank\": 1").replace("307d07c2ca97f28d", "307D07C2CA97F28D").as_bytes()).unwrap();
        let map = 0x307d_07c2_ca97_f28d;
        let (all, mut lost) = merge([&first, &more]);
        lost.sort_unstable();
        assert_eq!(lost, [(1, 0, (map, 3, None)), (1, 0, (map, 6, Some(5)))]);
        assert_eq!(all[&map].changes.iter().map(order).collect::<Vec<_>>(), [(1, None), (2, None), (3, None), (6, Some(5))]);
        assert_eq!(all[&map].changes[1..], first[&map].changes[..]);
        // Une liste faite pour une autre version de la carte : rien n'entre, et l'on sait contre laquelle.
        let other = read(STREET.replace("\"objects\": 4", "\"objects\": 5").replace("\"rank\": 2", "\"rank\": 0").as_bytes()).unwrap();
        let (same, lost) = merge([&first, &more, &other]);
        assert_eq!((same, lost.iter().filter(|l| (l.0, l.1) == (2, 0)).count()), (all, 3));
    }
}
