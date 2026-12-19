//! Les événements du jeu pour les ressources : leur forme vient de `macca-events.dll` ; `events/extra.tsv` y ajoute les champs qu'un
//! développeur a compris, lus dans les octets que la DLL connaît, jamais au-delà.

use std::collections::HashMap;
use std::sync::OnceLock;

use macca_game_api::shapes::{self, Kind, Shape, Value};
use macca_resources::{GameEvent, GameField};

use crate::event_shapes;
use crate::game::events;

const EXTRA: &str = include_str!("../../../events/extra.tsv");

fn extra() -> &'static HashMap<u32, Shape> {
    static SHAPES: OnceLock<HashMap<u32, Shape>> = OnceLock::new();
    SHAPES.get_or_init(|| shapes::added(EXTRA))
}

/// Ceux de ces noms désormais, ou tous ; aucun : plus rien ne se lit.
pub fn listen(names: &[String], every: bool) {
    events::listen(&event_shapes::kinds(&names.join("\n"), every));
}

/// Ceux arrivés depuis la dernière lecture.
pub fn take() -> Vec<GameEvent> {
    events::take().into_iter().filter_map(|e| event(e.kind, &e.data[..e.size as usize])).collect()
}

fn event(kind: u32, data: &[u8]) -> Option<GameEvent> {
    let name = event_shapes::name(kind);
    if name.is_empty() {
        return None;
    }
    let added = extra().get(&kind).map(|s| s.read(data)).unwrap_or_default();
    Some(GameEvent { name, fields: joined(event_shapes::read(kind, data), added).into_iter().filter_map(field).collect() })
}

/// Un champ ajouté remplace celui du même nom.
fn joined(mut known: Vec<Value>, added: Vec<Value>) -> Vec<Value> {
    known.retain(|k| added.iter().all(|a| a.0 != k.0));
    known.extend(added);
    known
}

fn field((name, kind, [a, b, c, d]): Value) -> Option<(String, GameField)> {
    let real = |w: u32| f64::from(f32::from_bits(w));
    let value = match Kind::of(kind)? {
        Kind::Entity => GameField::Entity([u64::from(a) | u64::from(b) << 32, u64::from(c) | u64::from(d) << 32]),
        Kind::Uint => GameField::Integer(a.into()),
        Kind::Int | Kind::Hash => GameField::Integer(a.cast_signed().into()),
        Kind::Float => GameField::Float(real(a)),
        Kind::Bool => GameField::Boolean(a != 0),
        Kind::Vector => GameField::Vector([real(a), real(b), real(c)]),
    };
    Some((name, value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_added_fields_are_well_written() {
        shapes::check_added(EXTRA);
    }

    #[test]
    fn an_added_field_wins_over_the_known_one() {
        let value = |name: &str, n| (name.to_owned(), Kind::Uint as u32, [n, 0, 0, 0]);
        let fields = joined(vec![value("a", 1), value("b", 2)], vec![value("b", 3), value("c", 4)]);
        assert_eq!(fields, [value("a", 1), value("b", 3), value("c", 4)]);
    }

    #[test]
    fn a_field_is_given_as_lua_takes_it() {
        let read = |kind: Kind, words| field(("x".into(), kind as u32, words)).unwrap().1;
        assert_eq!(read(Kind::Entity, [7, 1, 9, 0]), GameField::Entity([7 | 1 << 32, 9]));
        assert_eq!((read(Kind::Uint, [u32::MAX, 0, 0, 0]), read(Kind::Int, [u32::MAX, 0, 0, 0])), (GameField::Integer(0xffff_ffff), GameField::Integer(-1)));
        assert_eq!((read(Kind::Hash, [u32::MAX, 0, 0, 0]), read(Kind::Bool, [1, 0, 0, 0])), (GameField::Integer(-1), GameField::Boolean(true)));
        assert_eq!(read(Kind::Vector, [1.0f32, 2.0, 3.0, 0.0].map(f32::to_bits)), GameField::Vector([1.0, 2.0, 3.0]));
        assert!(field(("x".into(), 99, [0; 4])).is_none(), "un genre d'une DLL plus récente");
    }
}
