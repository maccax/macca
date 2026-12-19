//! Les événements du jeu remis aux ressources : `gameEventTriggered(name, data)`, ou un gestionnaire au nom de l'événement
//! (`EVENT_PED_ENTERED_TRANSPORT(data)`). Le jeu les donne déjà lus ([`crate::host::Host::game_events`]).

use crate::host::GameField;
use crate::value::ScriptValue;

/// L'événement qui les remet tous.
pub(crate) const ALL: &str = "gameEventTriggered";

/// Ce que ces abonnements demandent au jeu : des noms d'événements, et s'il les faut tous.
pub(crate) fn wanted<'a>(subscriptions: impl Iterator<Item = &'a str>) -> (Vec<String>, bool) {
    let (mut names, mut every) = (Vec::new(), false);
    for name in subscriptions {
        every |= name == ALL;
        if name.starts_with("EVENT_") {
            names.push(name.to_owned());
        }
    }
    names.sort_unstable();
    (names, every)
}

/// Les données en table ; `entity` donne à une référence du jeu son numéro chez les ressources.
pub(crate) fn data(fields: &[(String, GameField)], mut entity: impl FnMut([u64; 2]) -> i64) -> ScriptValue {
    let fields = fields.iter().map(|(name, value)| {
        let value = match *value {
            GameField::Entity(reference) => ScriptValue::Integer(entity(reference)),
            GameField::Integer(n) => ScriptValue::Integer(n),
            GameField::Float(n) => ScriptValue::Float(n),
            GameField::Boolean(b) => ScriptValue::Boolean(b),
            GameField::Vector(v) => ScriptValue::Vector3(v),
        };
        (ScriptValue::text(name), value)
    });
    ScriptValue::Table(fields.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_listened_to_is_asked_for() {
        assert_eq!(wanted(["onResourceStart", "playerJoining"].into_iter()), (vec![], false));
        assert_eq!(wanted(["EVENT_TWO", "onResourceStart", "EVENT_ONE"].into_iter()), (vec!["EVENT_ONE".into(), "EVENT_TWO".into()], false));
        assert!(wanted([ALL].into_iter()).1);
    }
}
