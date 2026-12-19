//! La forme d'un événement du jeu : ses octets, et ses champs compris, une ligne par événement :
//! `nom<TAB>octets<TAB>champ:genre@place, champ:genre@place`. Genres : entity, uint, int, hash, float, bool, vector.

use std::collections::HashMap;

/// Un champ lu : son nom, son genre ([`Kind`]) et ses mots (une entité en prend quatre, une position trois, les autres un).
pub type Value = (String, u32, [u32; 4]);

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Entity,
    Uint,
    Int,
    /// Une empreinte, signée comme celles de Lua.
    Hash,
    Float,
    Bool,
    Vector,
}

impl Kind {
    const ALL: [(&str, Kind); 7] = [
        ("entity", Kind::Entity),
        ("uint", Kind::Uint),
        ("int", Kind::Int),
        ("hash", Kind::Hash),
        ("float", Kind::Float),
        ("bool", Kind::Bool),
        ("vector", Kind::Vector),
    ];

    pub fn of(number: u32) -> Option<Kind> {
        Kind::ALL.iter().map(|k| k.1).find(|k| *k as u32 == number)
    }

    fn bytes(self) -> usize {
        match self {
            Kind::Entity => 16,
            Kind::Vector => 12,
            Kind::Bool => 1,
            _ => 4,
        }
    }
}

#[derive(Debug)]
struct Field {
    name: &'static str,
    kind: Kind,
    at: usize,
}

#[derive(Debug)]
pub struct Shape {
    pub name: &'static str,
    /// Les octets de ses données à lire ; 0 : aucun.
    pub size: u32,
    fields: Vec<Field>,
}

impl Shape {
    /// Les champs que ces données contiennent en entier.
    pub fn read(&self, data: &[u8]) -> Vec<Value> {
        let value = |f: &Field| {
            let mut words = [0; 4];
            for (word, bytes) in words.iter_mut().zip(data.get(f.at..f.at.checked_add(f.kind.bytes())?)?.chunks(4)) {
                *word = bytes.iter().rev().fold(0, |w, &b| w << 8 | u32::from(b));
            }
            Some((f.name.to_owned(), f.kind as u32, words))
        };
        self.fields.iter().filter_map(value).collect()
    }
}

/// Les formes d'une table, par l'empreinte du nom. Les lignes `#`, l'en-tête et les lignes mal écrites sont passées.
pub fn table(text: &'static str) -> HashMap<u32, Shape> {
    text.lines().filter_map(line).map(|s| (crate::joaat(s.name), s)).collect()
}

fn line(text: &'static str) -> Option<Shape> {
    let mut c = text.split('\t');
    let (name, size, fields) = (c.next()?, c.next()?.parse().ok()?, c.next()?);
    Some(Shape { name, size, fields: fields.split(", ").filter_map(field).collect() })
}

/// Des champs en plus, `nom<TAB>champs`, sans les octets : ils se lisent dans ce que l'événement donne, jamais au-delà.
pub fn added(text: &'static str) -> HashMap<u32, Shape> {
    let line = |l: &'static str| {
        let (name, fields) = l.split_once('\t').filter(|(name, _)| name.starts_with("EVENT_"))?;
        Some((crate::joaat(name), Shape { name, size: 0, fields: fields.split(", ").filter_map(field).collect() }))
    };
    text.lines().filter_map(line).collect()
}

/// Pour les essais : chaque ligne de [`added`] se lit en entier, sans deux fois le même événement.
pub fn check_added(text: &'static str) {
    let lines: Vec<&str> = text.lines().filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("name\t")).collect();
    let shapes = added(text);
    assert_eq!(shapes.len(), lines.len(), "une ligne illisible, ou deux fois le même événement");
    for l in lines {
        let (name, fields) = l.split_once('\t').unwrap();
        assert_eq!(shapes[&crate::joaat(name)].fields.len(), fields.split(", ").count(), "un champ mal écrit : {l}");
    }
}

fn field(text: &'static str) -> Option<Field> {
    let (name, rest) = text.split_once(':')?;
    let (kind, at) = rest.split_once('@')?;
    Some(Field { name, kind: Kind::ALL.iter().find(|k| k.0 == kind)?.1, at: at.parse().ok()? })
}

/// Pour les essais : toutes les lignes se lisent, sans deux fois le même événement, et chaque champ tient dans ses octets.
pub fn check(text: &'static str) {
    let lines: Vec<&str> = text.lines().filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("name\t")).collect();
    assert_eq!(table(text).len(), lines.len(), "une ligne illisible, ou deux fois le même événement");
    for l in lines {
        let shape = line(l).unwrap();
        let written = l.split('\t').nth(2).unwrap().split(", ").filter(|f| !f.is_empty()).count();
        assert_eq!(shape.fields.len(), written, "un champ mal écrit : {l}");
        for f in &shape.fields {
            assert!(f.at + f.kind.bytes() <= shape.size as usize, "{} : {} dépasse", shape.name, f.name);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "name\tsize\tfields\n# une note\nEVENT_ONE\t40\twho:entity@0, how:float@16, hit:bool@20, at:vector@24\nEVENT_TWO\t0\t\n";

    #[test]
    fn the_fields_are_read_at_their_place() {
        check(TABLE);
        let shapes = table(TABLE);
        let one = &shapes[&crate::joaat("EVENT_ONE")];
        let mut data = [0u8; 40];
        (data[0], data[8], data[20]) = (7, 9, 1);
        data[16..20].copy_from_slice(&1.5f32.to_le_bytes());
        data[28..32].copy_from_slice(&2.0f32.to_le_bytes());
        let read = one.read(&data);
        assert_eq!(read[0], ("who".into(), Kind::Entity as u32, [7, 0, 9, 0]));
        assert_eq!((read[1].2[0], read[2].2[0], read[3].2), (1.5f32.to_bits(), 1, [0, 2.0f32.to_bits(), 0, 0]));
        assert_eq!(one.read(&data[..20]).len(), 2, "coupées : ce qui tient encore");
        assert!(one.read(&[]).is_empty() && shapes[&crate::joaat("EVENT_TWO")].read(&data).is_empty());
        assert_eq!((Kind::of(6), Kind::of(7)), (Some(Kind::Vector), None));
    }

    #[test]
    fn an_added_field_never_reads_beyond_the_event() {
        const ADDED: &str = "# note\nname\tfields\nEVENT_ONE\tin:uint@4, out:uint@6, far:entity@4000000000\n";
        check_added(ADDED);
        let shapes = added(ADDED);
        let one = &shapes[&crate::joaat("EVENT_ONE")];
        assert_eq!(one.read(&[1, 0, 0, 0, 2, 0, 0, 0]), [("in".into(), Kind::Uint as u32, [2, 0, 0, 0])]);
        assert!(one.read(&[]).is_empty());
    }

    #[test]
    #[should_panic(expected = "dépasse")]
    fn a_field_beyond_its_event_is_refused() {
        check("EVENT_ONE\t4\twho:entity@0\n");
    }
}
