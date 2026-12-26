//! Un geste, un effet ou un scénario que le jeu n'a pas : il n'en dit rien, et l'écran ne montre rien. La console F8 le dit, une fois par nom et par ressource, avec la ligne du script. De même une fonction
//! qui n'existe pas : son nom, et le plus proche.

use mlua::{Lua, Value};

use super::{Engine, Resource};
use crate::host::NativeBlock;
use crate::models::{self, Way};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Name {
    Gesture,
    Effect(Way),
    Scenario,
}

/// Les natives qui prennent un de ces noms, et son rang parmi leurs arguments.
const TAKEN: [(&str, usize, Name); 10] = [
    ("RequestAnimDict", 0, Name::Gesture),
    ("StartParticleFxLoopedAtCoord", 0, Name::Effect(Way::Looped)),
    ("StartParticleFxLoopedOnEntityWithOptions", 0, Name::Effect(Way::Looped)),
    ("StartParticleFxLoopedOnEntityBoneWithOptions", 0, Name::Effect(Way::Looped)),
    ("StartParticleFxNonLoopedAtCoord", 0, Name::Effect(Way::Once)),
    ("StartParticleFxNonLoopedOnEntityWithOptions", 0, Name::Effect(Way::Once)),
    ("StartParticleFxNonLoopedOnEntityBoneWithOptions", 0, Name::Effect(Way::Once)),
    ("CreateScenarioPointHash", 1, Name::Scenario),
    ("TaskStartScenarioAtPosition", 1, Name::Scenario),
    ("TaskStartScenarioInPlaceHash", 1, Name::Scenario),
];

/// Les noms différents qui se regardent par ressource ; au-delà, elle les fabrique.
const MOST: usize = 4096;

/// Cette native prend un nom du jeu : son rang et son genre. Elle passe alors par le chemin long.
pub(super) fn taken(native: &str) -> Option<(usize, Name)> {
    TAKEN.iter().find(|t| t.0 == native).map(|t| (t.1, t.2))
}

/// La ligne du script en cours, au-dessus de notre partie (`prelude.lua`, la colle du JavaScript) : « client.lua:12: », ou rien.
pub(super) fn line(lua: &Lua) -> String {
    let at = |level| {
        lua.inspect_stack(level, |stack| match (stack.source().short_src, stack.current_line()) {
            (Some(file), Some(line)) if file != "prelude" && file != "javascript" => Some(format!("{file}:{line}: ")),
            _ => None,
        })
        .flatten()
    };
    (0..8).find_map(at).unwrap_or_default()
}

impl Engine {
    /// `given` : ce que le script donne à `native`.
    pub(super) fn look_at_name(&self, lua: &Lua, res: &Resource, native: &str, (rank, kind): (usize, Name), given: &[Value]) {
        let Some((name, hash)) = given.get(rank).and_then(|v| Some((v, super::api::model_hash(v)?))).filter(|n| n.1 != 0) else { return };
        {
            let mut seen = res.names_seen.borrow_mut();
            if seen.len() == MOST || !seen.insert((kind, hash)) {
                return;
            }
        }
        let name = match name {
            Value::String(s) => format!("'{}'", s.to_string_lossy()),
            _ => format!("{hash:#010x}"),
        };
        let why = match kind {
            Name::Gesture if !self.has_gestures(hash) => format!("the game has no animation dictionary called {name}"),
            Name::Scenario if !models::scenario(hash) => format!("the game has no scenario called {name}"),
            Name::Effect(way) => match models::effect(hash) {
                // Un fichier d'effets du serveur en apporte que la liste du jeu n'a pas.
                None if !self.own_effects.get() => format!("the game has no effect called {name}"),
                Some(Way::Looped) if way == Way::Once => format!("{name} is a looped effect: start it with {}", native.replace("NonLooped", "Looped")),
                Some(Way::Once) if way == Way::Looped => format!("{name} is not a looped effect: start it with {}", native.replace("Looped", "NonLooped")),
                _ => return,
            },
            _ => return,
        };
        self.output.alert(&format!("{} {}{native}: {why}", res.label, line(lua)));
    }

    /// Le jeu répond pour les siens et pour ceux du dossier `stream/` d'une ressource.
    fn has_gestures(&self, dictionary: u32) -> bool {
        let (Some(host), Some(exists)) = (&self.host, self.natives.find("DoesAnimDictExist")) else { return true };
        let mut block = NativeBlock::default();
        (block.arguments[0], block.argument_slots, block.return_slots) = (dictionary.into(), 1, 1);
        host.call_native(exists.id, &mut block).is_err() || block.returns[0] as u8 != 0
    }
}

/// Combien de lettres séparent ces deux noms, jusqu'à `most` ; `None` : davantage.
fn distance(a: &[u8], b: &[u8], most: usize) -> Option<usize> {
    if a.len().abs_diff(b.len()) > most {
        return None;
    }
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut corner = std::mem::replace(&mut row[0], i + 1);
        for (j, y) in b.iter().enumerate() {
            let next = (corner + usize::from(x != y)).min(row[j] + 1).min(row[j + 1] + 1);
            corner = std::mem::replace(&mut row[j + 1], next);
        }
        if row.iter().min().is_some_and(|m| *m > most) {
            return None;
        }
    }
    row.last().copied().filter(|d| *d <= most)
}

/// Le nom le plus proche : celui qui commence pareil d'abord, puis le moins de lettres d'écart.
fn nearest(name: &str, all: impl Iterator<Item = String>) -> Option<String> {
    let low = name.to_ascii_lowercase();
    let most = (low.len() / 4).clamp(1, 4);
    let far = |n: String| {
        let other = n.to_ascii_lowercase();
        let d = distance(low.as_bytes(), other.as_bytes(), most)?;
        Some((!(other.starts_with(&low) || low.starts_with(&other)), d, n))
    };
    all.filter_map(far).min().map(|x| x.2)
}

impl Engine {
    /// Ce que F8 ajoute à l'erreur d'un appel dans le vide, quand la ligne du script appelle un nom global que personne n'a.
    pub(super) fn missing_function(&self, res: &Resource, error: &str) -> String {
        if !error.contains("attempt to call a nil value") {
            return String::new();
        }
        let name = res.missing.borrow().clone();
        let known = || {
            let (place, _) = error.split_once(": attempt to call")?;
            let (file, line) = place.rsplit_once(' ').map_or(place, |p| p.1).rsplit_once(':')?;
            let path = file.strip_prefix(&*res.name)?.strip_prefix('/')?;
            let bytes = self.catalog().source.read(&res.name, &res.manifest.folder, path, 4 << 20).ok()??;
            let text = String::from_utf8_lossy(&bytes);
            let line = text.lines().nth(line.parse::<usize>().ok()?.checked_sub(1)?)?;
            // Le nom entier, suivi d'une parenthèse, et pas le champ d'une table.
            line.match_indices(&name).any(|(i, _)| {
                let before = line[..i].chars().next_back().is_none_or(|c| !(c.is_alphanumeric() || matches!(c, '_' | '.' | ':')));
                before && line[i + name.len()..].trim_start().starts_with(['(', '{', '\'', '"'])
            }).then_some(())
        };
        if name.is_empty() || known().is_none() {
            return String::new();
        }
        if let Some(said) = res.hints.borrow().get(&name) {
            return said.clone();
        }
        let close = || {
            let globals = res.lua.globals();
            let ours = globals.pairs::<String, Value>().flatten().filter(|(_, v)| matches!(v, Value::Function(_))).map(|(n, _)| n);
            nearest(&name, self.natives.names().map(str::to_owned).chain(ours))
        };
        // Elle a sa page : un nom voisin tromperait.
        let said = if self.natives.experimental(&name).is_some() {
            format!(" ('{name}' is a native of the game that Macca has not opened yet: its page says \"status: experimental\")")
        } else if let Some(close) = close() {
            format!(" (there is no function called '{name}': did you mean {close}?)")
        } else {
            format!(" (there is no function called '{name}')")
        };
        res.hints.borrow_mut().insert(name, said.clone());
        said
    }
}

#[cfg(test)]
mod tests {
    use super::nearest;

    #[test]
    fn the_nearest_name_is_the_one_a_creator_meant() {
        let all = ["DrawRectRt", "DrawText3d", "GetEntityCoords", "SetEntityCoords", "GetPlayerPed", "Wait"];
        let near = |n: &str| nearest(n, all.iter().map(|n| (*n).to_owned()));
        assert_eq!(near("DrawRect").as_deref(), Some("DrawRectRt"));
        assert_eq!(near("getentitycoords").as_deref(), Some("GetEntityCoords"));
        assert_eq!(near("GetEntityCoord").as_deref(), Some("GetEntityCoords"));
        assert_eq!(near("GetPlayerPeds").as_deref(), Some("GetPlayerPed"));
        assert_eq!(near("CompletelyDifferent"), None);
        assert_eq!(near("Wit").as_deref(), Some("Wait"));
    }
}
