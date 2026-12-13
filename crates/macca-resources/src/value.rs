//! La valeur copiée d'un état Lua à un autre ([`ScriptValue`]) : rien ne se partage entre ressources ni entre côtés.
//! Une table aux clés exactement 1..n (ou vide) est une liste ; une fonction devient une référence
//! appelable depuis une autre ressource du même côté, jamais à travers le réseau.

use mlua::{Function, Lua, Table, Value};

/// Au-delà, une table est prise pour un cycle (une table qui se contient) : la copie s'arrête par une erreur.
pub const MAX_DEPTH: u32 = 100;

/// Les valeurs d'une copie, au plus : une table qui se partage elle-même (`t = {t, t}`, quarante fois) en compterait
/// 2^40, copiée en Rust hors de la limite de mémoire de l'état et hors de portée de la garde.
pub const MAX_COPY: usize = 1 << 20;

#[derive(Clone, Debug, PartialEq)]
pub enum ScriptValue {
    Nil,
    Boolean(bool),
    Integer(i64),
    Float(f64),
    /// Un texte de Lua : des octets, pas forcément de l'UTF-8.
    Text(Vec<u8>),
    List(Vec<ScriptValue>),
    Table(Vec<(ScriptValue, ScriptValue)>),
    Vector2([f64; 2]),
    Vector3([f64; 3]),
    Vector4([f64; 4]),
    /// Une référence de fonction, par son numéro dans le registre du moteur (même côté seulement).
    Function(u64),
}

impl ScriptValue {
    pub fn text(t: impl AsRef<[u8]>) -> ScriptValue {
        ScriptValue::Text(t.as_ref().to_vec())
    }

    /// Le texte, s'il est de l'UTF-8.
    pub fn as_text(&self) -> Option<&str> {
        match self {
            ScriptValue::Text(t) => std::str::from_utf8(t).ok(),
            _ => None,
        }
    }

    pub fn as_integer(&self) -> Option<i64> {
        match self {
            ScriptValue::Integer(i) => Some(*i),
            ScriptValue::Float(r) if r.fract() == 0.0 && r.abs() < 9.0e15 => Some(*r as i64),
            _ => None,
        }
    }

    pub fn as_float(&self) -> Option<f64> {
        match self {
            ScriptValue::Integer(i) => Some(*i as f64),
            ScriptValue::Float(r) => Some(*r),
            _ => None,
        }
    }

    /// La valeur d'une clé de texte dans une table.
    pub fn field(&self, key: &str) -> Option<&ScriptValue> {
        match self {
            ScriptValue::Table(pairs) => {
                pairs.iter().find(|(k, _)| matches!(k, ScriptValue::Text(t) if t == key.as_bytes())).map(|(_, v)| v)
            }
            _ => None,
        }
    }

    /// Les composantes d'un vecteur.
    pub fn components(&self) -> Option<&[f64]> {
        match self {
            ScriptValue::Vector2(c) => Some(c),
            ScriptValue::Vector3(c) => Some(c),
            ScriptValue::Vector4(c) => Some(c),
            _ => None,
        }
    }

    /// Un vecteur de 2, 3 ou 4 composantes.
    pub fn vector(c: &[f64]) -> Option<ScriptValue> {
        Some(match *c {
            [x, y] => ScriptValue::Vector2([x, y]),
            [x, y, z] => ScriptValue::Vector3([x, y, z]),
            [x, y, z, w] => ScriptValue::Vector4([x, y, z, w]),
            _ => return None,
        })
    }
}

impl From<&str> for ScriptValue {
    fn from(t: &str) -> ScriptValue {
        ScriptValue::Text(t.as_bytes().to_vec())
    }
}

impl From<String> for ScriptValue {
    fn from(t: String) -> ScriptValue {
        ScriptValue::Text(t.into_bytes())
    }
}

impl From<i64> for ScriptValue {
    fn from(i: i64) -> ScriptValue {
        ScriptValue::Integer(i)
    }
}

impl From<f64> for ScriptValue {
    fn from(r: f64) -> ScriptValue {
        ScriptValue::Float(r)
    }
}

impl From<bool> for ScriptValue {
    fn from(b: bool) -> ScriptValue {
        ScriptValue::Boolean(b)
    }
}

/// Ce que la copie connaît de l'état Lua d'une ressource : les tables de genre (métatables) de ses vecteurs et de
/// ses références de fonction, posées par le prélude.
pub(crate) struct Tools {
    /// `vector2`, `vector3` (la table de genre du vecteur natif de Luau), `vector4`.
    pub vectors: [Table; 3],
    pub reference: Table,
    /// Référence de fonction → son [`Keeper`] (table à clés faibles).
    pub keepers: Table,
    /// Ce que fait un gardien en partant : noter la référence à décompter.
    pub free: std::rc::Rc<dyn Fn(u64)>,
    /// `source` pendant un événement local (`''`), fait une fois pour l'état.
    pub source_locale: mlua::LuaString,
}

/// Luau n'appelle pas `__gc` sur une table : chaque référence de fonction a un gardien, rangé à côté d'elle dans une
/// table à clés faibles, dont le départ décompte la référence.
struct Keeper {
    number: u64,
    free: std::rc::Rc<dyn Fn(u64)>,
}

impl mlua::UserData for Keeper {}

impl Drop for Keeper {
    fn drop(&mut self) {
        (self.free)(self.number);
    }
}

/// Que faire d'une fonction rencontrée pendant la copie depuis Lua.
pub(crate) enum Functions<'a> {
    /// Une erreur (json, msgpack à la main).
    Refuse,
    /// `nil` à la place, et on les compte (événement réseau).
    Count(&'a std::cell::Cell<u32>),
    /// Une référence de fonction, rangée au registre (événement local, export).
    Store(&'a dyn Fn(&Function) -> u64),
}

/// Copie une valeur de Lua. `tools` absent : ni vecteurs ni références (manifestes).
pub(crate) fn from_lua(v: &Value, tools: Option<&Tools>, functions: &Functions) -> Result<ScriptValue, String> {
    copy_tree(v, tools, functions, 0, &std::cell::Cell::new(0))
}

fn copy_tree(
    v: &Value,
    tools: Option<&Tools>,
    functions: &Functions,
    depth: u32,
    copied: &std::cell::Cell<usize>,
) -> Result<ScriptValue, String> {
    copied.set(copied.get() + 1);
    if copied.get() > MAX_COPY {
        return Err(format!("value too large to copy (more than {MAX_COPY} values: does a table share itself?)"));
    }
    Ok(match v {
        Value::Nil => ScriptValue::Nil,
        Value::Boolean(b) => ScriptValue::Boolean(*b),
        Value::Integer(i) => ScriptValue::Integer(*i),
        Value::Number(n) => ScriptValue::Float(*n),
        Value::String(s) => ScriptValue::Text(s.as_bytes().to_vec()),
        // Le vecteur natif de Luau : `vector3`.
        Value::Vector(v) => ScriptValue::Vector3([f64::from(v.x()), f64::from(v.y()), f64::from(v.z())]),
        Value::Table(t) => {
            if let Some(o) = tools
                && let Some(mt) = t.metatable()
            {
                if let Some(n) = o.vectors.iter().position(|m| *m == mt) {
                    let mut c = [0.0f64; 4];
                    for (i, c) in c.iter_mut().enumerate().take(n + 2) {
                        *c = t.raw_get::<Option<f64>>(i + 1).ok().flatten().unwrap_or(0.0);
                    }
                    return Ok(ScriptValue::vector(&c[..n + 2]).unwrap_or(ScriptValue::Nil));
                }
                if mt == o.reference {
                    return match t.raw_get::<Option<i64>>("__macca_functionReference") {
                        Ok(Some(id)) => Ok(ScriptValue::Function(id as u64)),
                        _ => Err("invalid function reference".to_owned()),
                    };
                }
            }
            if depth >= MAX_DEPTH {
                return Err(format!(
                    "table too deep (more than {MAX_DEPTH} levels: does the table contain itself?)"
                ));
            }
            let mut pairs = Vec::with_capacity(t.raw_len());
            for pair in t.pairs::<Value, Value>() {
                let (k, v) = pair.map_err(|e| e.to_string())?;
                let key = copy_tree(&k, tools, functions, depth + 1, copied)?;
                pairs.push((key, copy_tree(&v, tools, functions, depth + 1, copied)?));
            }
            // (Une fonction comptée laisse `Nil` : à l'arrivée l'entrée manque, comme après `t[k] = nil`.)
            let n = pairs.len() as i64;
            let list = pairs.iter().all(|(k, _)| matches!(k, ScriptValue::Integer(i) if (1..=n).contains(i)));
            if list {
                pairs.sort_by_key(|(k, _)| k.as_integer().unwrap_or(0));
                ScriptValue::List(pairs.into_iter().map(|(_, v)| v).collect())
            } else {
                ScriptValue::Table(pairs)
            }
        }
        Value::Function(f) => match functions {
            Functions::Refuse => return Err("cannot copy a function here".to_owned()),
            Functions::Count(n) => {
                n.set(n.get() + 1);
                ScriptValue::Nil
            }
            Functions::Store(store) => ScriptValue::Function(store(f)),
        },
        other => return Err(format!("cannot copy a value of type {}", other.type_name())),
    })
}

/// Pose une valeur dans un état Lua. `on_reference` est appelé pour chaque référence de fonction posée (le registre
/// compte ses porteurs). `tools` absent : les vecteurs deviennent des tables `{x=, y=, …}` et les références `nil`.
pub(crate) fn to_lua(
    lua: &Lua,
    v: &ScriptValue,
    tools: Option<&Tools>,
    on_reference: &dyn Fn(u64),
) -> mlua::Result<Value> {
    Ok(match v {
        ScriptValue::Nil => Value::Nil,
        ScriptValue::Boolean(b) => Value::Boolean(*b),
        ScriptValue::Integer(i) => Value::Integer(*i),
        ScriptValue::Float(n) => Value::Number(*n),
        ScriptValue::Text(t) => Value::String(lua.create_string(t)?),
        ScriptValue::List(l) => {
            let t = lua.create_table_with_capacity(l.len(), 0)?;
            for (i, e) in l.iter().enumerate() {
                if !matches!(e, ScriptValue::Nil) {
                    t.raw_seti(i + 1, to_lua(lua, e, tools, on_reference)?)?;
                }
            }
            Value::Table(t)
        }
        ScriptValue::Table(pairs) => {
            let t = lua.create_table_with_capacity(0, pairs.len())?;
            for (k, e) in pairs {
                // Ni `nil` ni NaN ne sont des clés pour Lua.
                if matches!(k, ScriptValue::Nil) || matches!(k, ScriptValue::Float(r) if r.is_nan()) {
                    continue;
                }
                t.raw_set(to_lua(lua, k, tools, on_reference)?, to_lua(lua, e, tools, on_reference)?)?;
            }
            Value::Table(t)
        }
        ScriptValue::Vector3([x, y, z]) if tools.is_some() => {
            Value::Vector(mlua::Vector::new(*x as f32, *y as f32, *z as f32))
        }
        ScriptValue::Vector2(_) | ScriptValue::Vector3(_) | ScriptValue::Vector4(_) => {
            let c = v.components().unwrap_or(&[]);
            match tools {
                Some(o) => {
                    let t = lua.create_table_with_capacity(c.len(), 0)?;
                    for (i, x) in c.iter().enumerate() {
                        t.raw_seti(i + 1, *x)?;
                    }
                    t.set_metatable(Some(o.vectors[c.len() - 2].clone()))?;
                    Value::Table(t)
                }
                None => {
                    let t = lua.create_table_with_capacity(0, c.len())?;
                    for (name, x) in ["x", "y", "z", "w"].iter().zip(c) {
                        t.raw_set(*name, *x)?;
                    }
                    Value::Table(t)
                }
            }
        }
        ScriptValue::Function(id) => match tools {
            Some(o) => {
                let t = lua.create_table_with_capacity(0, 1)?;
                t.raw_set("__macca_functionReference", *id as i64)?;
                t.set_metatable(Some(o.reference.clone()))?;
                on_reference(*id);
                let keeper = lua.create_userdata(Keeper { number: *id, free: o.free.clone() })?;
                o.keepers.raw_set(t.clone(), keeper)?;
                Value::Table(t)
            }
            None => Value::Nil,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn go(lua: &Lua, code: &str) -> Result<ScriptValue, String> {
        let v: Value = lua.load(code).eval().unwrap();
        from_lua(&v, None, &Functions::Refuse)
    }

    #[test]
    fn lists_tables_and_holes() {
        let lua = Lua::new();
        assert_eq!(go(&lua, "return {}"), Ok(ScriptValue::List(vec![])));
        assert_eq!(
            go(&lua, "return {10, 'a', true}"),
            Ok(ScriptValue::List(vec![ScriptValue::Integer(10), "a".into(), true.into()]))
        );
        // Un trou : plus une liste, les clés restent.
        let v = go(&lua, "return {[1] = 'a', [3] = 'c'}").unwrap();
        assert!(matches!(&v, ScriptValue::Table(p) if p.len() == 2), "{v:?}");
        let v = go(&lua, "return {a = 1, [2.5] = 2}").unwrap();
        assert_eq!(v.field("a"), Some(&ScriptValue::Integer(1)));
        // Luau : un seul genre de nombre ; un nombre qui tombe juste passe en entier (1.0 est 1).
        assert_eq!(go(&lua, "return {1, 1.0, 1.5}"), Ok(ScriptValue::List(vec![1.into(), 1.into(), 1.5.into()])));
    }

    #[test]
    fn refuse_cycles_and_kinds_without_copy() {
        let lua = Lua::new();
        assert!(go(&lua, "local t = {} t.moi = t return t").unwrap_err().contains("too deep"));
        assert!(go(&lua, "return coroutine.create(function() end)").unwrap_err().contains("thread"));
        assert!(go(&lua, "return { f = print }").unwrap_err().contains("function"));
        // Une fonction comptée devient nil.
        let v: Value = lua.load("return { 1, print, 3, f = print }").eval().unwrap();
        let n = std::cell::Cell::new(0);
        let copy = from_lua(&v, None, &Functions::Count(&n)).unwrap();
        assert_eq!(n.get(), 2);
        assert!(matches!(&copy, ScriptValue::Table(p) if p.len() == 4), "{copy:?}");
    }

    #[test]
    fn round_trip_in_other_state() {
        let (a, b) = (Lua::new(), Lua::new());
        let v = go(&a, "return { nom = 'é\\0x', liste = {1, 2, {3}}, [7] = false, r = 0.5 }").unwrap();
        let pose = to_lua(&b, &v, None, &|_| {}).unwrap();
        b.globals().set("v", pose).unwrap();
        let ok: bool = b
            .load("return v.nom == 'é\\0x' and #v.liste == 3 and v.liste[3][1] == 3 and v[7] == false and v.r == 0.5")
            .eval()
            .unwrap();
        assert!(ok);
        // Sans outils, un vecteur devient une table à champs.
        let pose = to_lua(&b, &ScriptValue::Vector3([1.0, 2.0, 3.5]), None, &|_| {}).unwrap();
        b.globals().set("p", pose).unwrap();
        assert!(b.load("return p.x == 1 and p.y == 2 and p.z == 3.5").eval::<bool>().unwrap());
    }
}
