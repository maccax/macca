//! Les blocs d'octets que lisent des natives, donnés par une table (`{ dict = …, clip = … }`) : leurs champs sont dans `natives/blocks.tsv`. Un bloc
//! fabriqué par `string.pack` marche toujours.

use std::sync::Arc;

use mlua::{Table, Value};

use crate::natives::{Call, count, integer, model_id, table_vector};

const TABLE: &str = include_str!("../../../natives/blocks.tsv");

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Hash,
    /// Une réplique : son nom donne une autre empreinte, [`crate::hash::unmixed`].
    Line,
    Natural,
    Integer,
    Long,
    Float,
    Byte,
    /// Vrai pose ce bit du mot de 32 bits.
    Flag(u32),
    Entity,
    /// Son identité de 64 bits, d'après son nom ou son empreinte.
    Model,
    Vector,
    /// En degrés chez le script, en radians dans le jeu.
    Angle,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    /// Vide : une valeur fixe, que le script ne connaît pas.
    name: &'static str,
    at: usize,
    kind: Kind,
    /// Ce qu'il vaut sans le script, tel que le jeu le lit.
    default: Vec<u8>,
    required: bool,
    /// Écrit en plus quand le script le donne : où, et quoi.
    also: Option<(usize, u32)>,
}

impl Kind {
    fn read(text: &str) -> Option<Kind> {
        Some(match text {
            "hash" => Kind::Hash,
            "line" => Kind::Line,
            "uint" => Kind::Natural,
            "int" => Kind::Integer,
            "uint64" => Kind::Long,
            "float" => Kind::Float,
            "byte" => Kind::Byte,
            "entity" => Kind::Entity,
            "model" => Kind::Model,
            "vector" => Kind::Vector,
            "angle" => Kind::Angle,
            flag => Kind::Flag(flag.strip_prefix("flag")?.parse().ok().filter(|&n| n < 32)?),
        })
    }

    fn size(self) -> usize {
        match self {
            Kind::Byte => 1,
            Kind::Long | Kind::Model => 8,
            Kind::Vector => 12,
            Kind::Entity => 16,
            _ => 4,
        }
    }

    /// Une valeur écrite dans la fiche, telle que le jeu la lit (un angle y est déjà dans son unité).
    fn default(self, text: &str) -> Option<Vec<u8>> {
        let number = |t: &str| t.strip_prefix("0x").map_or_else(|| t.parse::<i64>().ok(), |h| i64::from_str_radix(h, 16).ok());
        match self {
            Kind::Float | Kind::Angle => Some(text.parse::<f32>().ok()?.to_le_bytes().to_vec()),
            Kind::Flag(_) | Kind::Entity | Kind::Model | Kind::Vector => None,
            _ => Some(number(text)?.to_le_bytes()[..self.size()].to_vec()),
        }
    }

    /// La valeur du script, telle que le jeu la lit ; l'erreur : ce qui était attendu.
    fn bytes(self, v: &Value, a: &Call) -> Result<Vec<u8>, &'static str> {
        let real = |what| count(v).filter(|x| x.is_finite() && x.abs() <= f64::from(f32::MAX)).ok_or(what);
        Ok(match self {
            Kind::Hash | Kind::Line => match v {
                Value::String(s) if self == Kind::Line => crate::hash::unmixed(&s.as_bytes()).to_le_bytes().to_vec(),
                Value::String(s) => crate::hash::joaat(&s.as_bytes()).to_le_bytes().to_vec(),
                _ => (integer(v).ok_or("a name or a hash")? as u32).to_le_bytes().to_vec(),
            },
            Kind::Natural | Kind::Integer => (integer(v).ok_or("an integer")? as u32).to_le_bytes().to_vec(),
            Kind::Long => integer(v).ok_or("an integer")?.to_le_bytes().to_vec(),
            Kind::Byte => vec![integer(v).and_then(|n| u8::try_from(n).ok()).ok_or("an integer from 0 to 255")?],
            Kind::Float => (real("a number")? as f32).to_le_bytes().to_vec(),
            Kind::Angle => (real("an angle in degrees")?.to_radians() as f32).to_le_bytes().to_vec(),
            Kind::Flag(bit) => match v {
                Value::Boolean(on) => (u32::from(*on) << bit).to_le_bytes().to_vec(),
                _ => return Err("true or false"),
            },
            Kind::Entity => {
                let reference = integer(v).and_then(|n| a.entities.borrow_mut().reference(n)).ok_or("an entity")?;
                reference.iter().flat_map(|half| half.to_le_bytes()).collect()
            }
            Kind::Model => model_id(v, a.host).ok_or("a model name or its hash")?.to_le_bytes().to_vec(),
            Kind::Vector => {
                let c = match v {
                    Value::Vector(v) => [v.x(), v.y(), v.z()],
                    Value::Table(t) => table_vector(t, a.tools).ok_or("a vector3")?.map(|x| x as f32),
                    _ => return Err("a vector3"),
                };
                c.iter().flat_map(|x| x.to_le_bytes()).collect()
            }
        })
    }
}

impl Field {
    /// native, argument, champ, octet, genre, défaut, pose aussi, anglais, français.
    fn read(line: &'static str) -> Option<Field> {
        let c: Vec<&'static str> = line.split('\t').collect();
        let &[_, _, name, at, kind, default, also, _, _] = &c[..] else { return None };
        let (kind, required) = (Kind::read(kind)?, default == "!");
        Some(Field {
            name: if name == "-" { "" } else { name },
            at: at.parse().ok()?,
            kind,
            default: if required || default.is_empty() { Vec::new() } else { kind.default(default)? },
            required,
            also: if also.is_empty() { None } else { also.split_once('=').and_then(|(at, n)| Some((at.parse().ok()?, n.parse().ok()?))) },
        })
    }

    /// Ceux de cet argument de cette native, dans l'ordre de la fiche.
    pub fn of(native: &str, argument: &str) -> Arc<[Field]> {
        lines().filter(|l| l.split('\t').take(2).eq([native, argument])).filter_map(Field::read).collect()
    }
}

fn lines() -> impl Iterator<Item = &'static str> {
    TABLE.lines().filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("native\t"))
}

/// Les noms des champs, pour dire ce qui était possible.
pub fn names(fields: &[Field]) -> String {
    fields.iter().map(|f| f.name).filter(|n| !n.is_empty()).collect::<Vec<_>>().join(", ")
}

/// Un bloc que le script peut ne pas donner.
pub fn all_optional(fields: &[Field]) -> bool {
    !fields.is_empty() && fields.iter().all(|f| !f.required)
}

/// Le bloc que décrit cette table ; sans elle, chaque champ à sa valeur d'origine. L'erreur dit le champ en cause.
pub(crate) fn pack(fields: &[Field], t: Option<&Table>, size: usize, a: &Call) -> Result<Vec<u8>, String> {
    let mut out = vec![0; size];
    let mut write = |at: usize, bytes: &[u8]| {
        for (to, from) in out.iter_mut().skip(at).zip(bytes) {
            // Deux drapeaux partagent un mot.
            *to |= from;
        }
    };
    for f in fields {
        let v: Value = match t {
            Some(t) if !f.name.is_empty() => t.raw_get(f.name).map_err(|e| e.to_string())?,
            _ => Value::Nil,
        };
        if v.is_nil() {
            if f.required {
                return Err(format!("'{}' is missing", f.name));
            }
            write(f.at, &f.default);
            continue;
        }
        let bytes = f.kind.bytes(&v, a).map_err(|what| format!("'{}': expected {what}, got {}", f.name, v.type_name()))?;
        write(f.at, &bytes);
        if let Some((at, n)) = f.also {
            write(at, &n.to_le_bytes());
        }
    }
    // Une faute de frappe ne passe pas sous silence.
    for pair in t.into_iter().flat_map(|t| t.pairs::<Value, Value>().collect::<Vec<_>>()) {
        let (key, _) = pair.map_err(|e| e.to_string())?;
        let known = matches!(&key, Value::String(s) if fields.iter().any(|f| !f.name.is_empty() && s.as_bytes() == f.name.as_bytes()));
        if !known {
            let key = key.to_string().unwrap_or_default();
            return Err(format!("no field '{key}' ({})", names(fields)));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::natives::{Kind as Argument, TableNatives};

    /// Chaque ligne se lit, tient dans le bloc de sa native, ne marche sur aucune autre et a son sens dans les deux langues.
    #[test]
    fn every_field_fits_its_native() {
        let table = TableNatives::builtin();
        let mut taken: Vec<(String, usize, usize, bool)> = Vec::new();
        for l in lines() {
            let c: Vec<&str> = l.split('\t').collect();
            let f = Field::read(l).unwrap_or_else(|| panic!("ligne illisible : {l}"));
            let n = table.find(c[0]).unwrap_or_else(|| panic!("{} n'est pas ouverte", c[0]));
            let arg = n.arguments.iter().find(|a| a.name == c[1]).unwrap_or_else(|| panic!("{} n'a pas d'argument {}", c[0], c[1]));
            let (Argument::Block(size) | Argument::Address(size)) = arg.kind else { panic!("{} {} n'est pas un bloc", c[0], c[1]) };
            assert!(f.at + f.kind.size() <= usize::from(size) && f.also.is_none_or(|(at, _)| at + 4 <= usize::from(size)), "{l}");
            assert_eq!(f.name.is_empty(), c[7].is_empty() && c[8].is_empty(), "son sens, dans les deux langues : {l}");
            let (block, flag) = (format!("{} {}", c[0], c[1]), matches!(f.kind, Kind::Flag(_)));
            let clash = taken.iter().any(|(b, from, to, shares)| *b == block && f.at < *to && *from < f.at + f.kind.size() && !(flag && *shares));
            assert!(!clash, "deux champs au même endroit : {l}");
            taken.push((block, f.at, f.at + f.kind.size(), flag));
        }
        assert!(taken.len() > 40);
    }
}
