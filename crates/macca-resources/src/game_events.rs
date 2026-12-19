//! Les événements du jeu remis aux ressources : `gameEventTriggered(name, data)`, ou un gestionnaire au nom de l'événement
//! (`EVENT_PED_ENTERED_TRANSPORT(data)`). La liste et les champs compris : `events/delivered.tsv`.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::hash::joaat;
use crate::value::ScriptValue;

/// L'événement qui les remet tous.
pub(crate) const ALL: &str = "gameEventTriggered";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Entity,
    Uint,
    Int,
    /// Une empreinte, signée comme celles de Lua.
    Hash,
    Float,
    Bool,
    Vector,
}

#[derive(Debug)]
struct Field {
    name: &'static str,
    kind: Kind,
    at: usize,
}

#[derive(Debug)]
pub(crate) struct GameEvent {
    pub name: &'static str,
    /// Les octets de ses données à lire ; 0 : aucun champ compris.
    pub size: u32,
    fields: Vec<Field>,
}

static EVENTS: OnceLock<HashMap<u32, GameEvent>> = OnceLock::new();

fn events() -> &'static HashMap<u32, GameEvent> {
    EVENTS.get_or_init(|| read(include_str!("../../../events/delivered.tsv")))
}

fn read(tsv: &'static str) -> HashMap<u32, GameEvent> {
    tsv.lines()
        .skip(1)
        .filter_map(|line| {
            let mut c = line.split('\t');
            let (name, size, fields) = (c.next()?, c.next()?.parse().ok()?, c.next()?);
            let fields = fields.split(", ").filter_map(field).collect();
            Some((joaat(name.as_bytes()), GameEvent { name, size, fields }))
        })
        .collect()
}

fn field(text: &'static str) -> Option<Field> {
    let (name, rest) = text.split_once(':')?;
    let (kind, at) = rest.split_once('@')?;
    let kind = match kind {
        "entity" => Kind::Entity,
        "uint" => Kind::Uint,
        "int" => Kind::Int,
        "hash" => Kind::Hash,
        "float" => Kind::Float,
        "bool" => Kind::Bool,
        "vector" => Kind::Vector,
        _ => return None,
    };
    Some(Field { name, kind, at: at.parse().ok()? })
}

/// L'événement de cette empreinte, s'il se remet.
pub(crate) fn known(kind: u32) -> Option<&'static GameEvent> {
    events().get(&kind)
}

/// Les genres à demander au jeu (empreinte, octets) pour ces abonnements.
pub(crate) fn wanted<'a>(mut subscriptions: impl Iterator<Item = &'a str>) -> Vec<[u32; 2]> {
    let mut all = false;
    let mut kinds: Vec<[u32; 2]> = subscriptions
        .by_ref()
        .filter_map(|name| {
            all |= name == ALL;
            let kind = name.starts_with("EVENT_").then(|| joaat(name.as_bytes()))?;
            known(kind).filter(|e| e.name == name).map(|e| [kind, e.size])
        })
        .collect();
    if all {
        kinds = events().iter().map(|(kind, e)| [*kind, e.size]).collect();
    }
    kinds.sort_unstable();
    kinds
}

impl GameEvent {
    /// Ses données en table ; `entity` donne à une référence du jeu son numéro chez les ressources.
    pub fn data(&self, bytes: &[u8], mut entity: impl FnMut([u64; 2]) -> i64) -> ScriptValue {
        let word = |at: usize| bytes.get(at..at + 4).and_then(|b| b.try_into().ok()).map(u32::from_le_bytes);
        let real = |at: usize| word(at).map(|w| f64::from(f32::from_bits(w)));
        let fields = self.fields.iter().filter_map(|f| {
            let value = match f.kind {
                Kind::Entity => {
                    let half = |at: usize| bytes.get(at..at + 8).and_then(|b| b.try_into().ok()).map(u64::from_le_bytes);
                    ScriptValue::Integer(entity([half(f.at)?, half(f.at + 8)?]))
                }
                Kind::Uint => ScriptValue::Integer(i64::from(word(f.at)?)),
                Kind::Int | Kind::Hash => ScriptValue::Integer(i64::from(word(f.at)?.cast_signed())),
                Kind::Float => ScriptValue::Float(real(f.at)?),
                Kind::Bool => ScriptValue::Boolean(*bytes.get(f.at)? != 0),
                Kind::Vector => ScriptValue::Vector3([real(f.at)?, real(f.at + 4)?, real(f.at + 8)?]),
            };
            Some((ScriptValue::text(f.name), value))
        });
        ScriptValue::Table(fields.collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_field_is_read_and_fits_its_event() {
        let tsv = include_str!("../../../events/delivered.tsv");
        assert_eq!(events().len(), tsv.lines().count() - 1, "une ligne illisible, ou deux noms de même empreinte");
        for line in tsv.lines().skip(1) {
            let written = line.split('\t').nth(2).unwrap().split(", ").filter(|f| !f.is_empty()).count();
            let e = known(joaat(line.split('\t').next().unwrap().as_bytes())).unwrap();
            assert_eq!(e.fields.len(), written, "{line}");
            for f in &e.fields {
                let long = match f.kind {
                    Kind::Entity => 16,
                    Kind::Vector => 12,
                    Kind::Bool => 1,
                    _ => 4,
                };
                assert!(f.at + long <= e.size as usize, "{} : {}", e.name, f.name);
            }
        }
    }

    #[test]
    fn only_what_is_listened_to_is_asked_for() {
        let entered = joaat(b"EVENT_PED_ENTERED_TRANSPORT");
        assert_eq!(entered, 0x9CC3_EB89, "le code public du jeu");
        assert!(wanted(["onResourceStart", "EVENT_OF_A_RESOURCE"].into_iter()).is_empty());
        assert_eq!(wanted(["onResourceStart", "EVENT_PED_ENTERED_TRANSPORT"].into_iter()), vec![[entered, 36]]);
        assert_eq!(wanted([ALL, "EVENT_PED_ENTERED_TRANSPORT"].into_iter()).len(), events().len());
    }
}
