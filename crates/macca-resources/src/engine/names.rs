//! Un geste, un effet ou un scénario que le jeu n'a pas : il n'en dit rien, et l'écran ne montre rien. La console F8 le dit, une fois par nom et par ressource, avec la ligne du script.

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
