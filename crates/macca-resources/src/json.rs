//! `json.encode` et `json.decode` des ressources, sur [`ScriptValue`] : table vide `[]`, clés 1..n en
//! liste, les autres en objet ; un vecteur en `{"x","y","z"}`, `null` lu `nil`. Un réel garde son `.0` ; `NaN` et
//! l'infini s'écrivent `null`. Les textes de Lua sont des octets, pas forcément de l'UTF-8.

use std::fmt::Write;

use crate::value::{MAX_DEPTH, ScriptValue};

#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// Une valeur par ligne, en retrait de quatre espaces.
    pub indented: bool,
    /// Les clés d'un objet dans l'ordre alphabétique (sinon : l'ordre de la table).
    pub sorted_keys: bool,
}

pub fn encode(v: &ScriptValue, options: Options) -> Result<String, String> {
    let mut s = String::new();
    write(v, options, 0, &mut s)?;
    Ok(s)
}

fn removal(options: Options, level: usize, s: &mut String) {
    if options.indented {
        s.push('\n');
        for _ in 0..level {
            s.push_str("    ");
        }
    }
}

fn write(v: &ScriptValue, options: Options, level: usize, s: &mut String) -> Result<(), String> {
    match v {
        ScriptValue::Nil => s.push_str("null"),
        ScriptValue::Boolean(b) => s.push_str(if *b { "true" } else { "false" }),
        ScriptValue::Integer(i) => {
            let _ = write!(s, "{i}");
        }
        ScriptValue::Float(r) => float(*r, s),
        ScriptValue::Text(t) => text(t, s),
        ScriptValue::List(l) => {
            s.push('[');
            for (i, e) in l.iter().enumerate() {
                if i != 0 {
                    s.push(',');
                }
                removal(options, level + 1, s);
                write(e, options, level + 1, s)?;
            }
            if !l.is_empty() {
                removal(options, level, s);
            }
            s.push(']');
        }
        ScriptValue::Table(pairs) => {
            let mut keys: Vec<(Vec<u8>, &ScriptValue)> = Vec::with_capacity(pairs.len());
            for (k, e) in pairs {
                let key = match k {
                    ScriptValue::Text(t) => t.clone(),
                    ScriptValue::Integer(i) => i.to_string().into_bytes(),
                    ScriptValue::Float(r) => {
                        let mut t = String::new();
                        float(*r, &mut t);
                        t.into_bytes()
                    }
                    ScriptValue::Boolean(b) => b.to_string().into_bytes(),
                    other => return Err(format!("invalid JSON object key: {other:?}")),
                };
                keys.push((key, e));
            }
            if options.sorted_keys {
                keys.sort_by(|a, b| a.0.cmp(&b.0));
            }
            s.push('{');
            for (i, (key, e)) in keys.iter().enumerate() {
                if i != 0 {
                    s.push(',');
                }
                removal(options, level + 1, s);
                text(key, s);
                s.push_str(if options.indented { ": " } else { ":" });
                write(e, options, level + 1, s)?;
            }
            if !keys.is_empty() {
                removal(options, level, s);
            }
            s.push('}');
        }
        ScriptValue::Vector2(_) | ScriptValue::Vector3(_) | ScriptValue::Vector4(_) => {
            let c = v.components().unwrap_or(&[]);
            let fields = ["x", "y", "z", "w"].iter().zip(c).map(|(n, x)| ((*n).into(), ScriptValue::Float(*x))).collect();
            write(&ScriptValue::Table(fields), options, level, s)?;
        }
        ScriptValue::Function(_) => return Err("cannot encode a function as JSON".to_owned()),
    }
    Ok(())
}

fn float(r: f64, s: &mut String) {
    if !r.is_finite() {
        s.push_str("null");
    } else if r.fract() == 0.0 && r.abs() < 1.0e15 {
        let _ = write!(s, "{r:.1}");
    } else if r.abs() >= 1.0e17 || r.abs() < 1.0e-5 {
        let _ = write!(s, "{r:e}");
    } else {
        let _ = write!(s, "{r}");
    }
}

fn text(t: &[u8], s: &mut String) {
    s.push('"');
    for c in String::from_utf8_lossy(t).chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            '\u{8}' => s.push_str("\\b"),
            '\u{c}' => s.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                let _ = write!(s, "\\u{:04x}", c as u32);
            }
            c => s.push(c),
        }
    }
    s.push('"');
}

struct Reader<'a> {
    bytes: &'a [u8],
    place: usize,
}

impl Reader<'_> {
    fn error(&self, what: &str) -> String {
        format!("JSON: {what} at byte {}", self.place)
    }

    fn blanks(&mut self) {
        while matches!(self.bytes.get(self.place), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.place += 1;
        }
    }

    fn word(&mut self, word: &str, v: ScriptValue) -> Result<ScriptValue, String> {
        if self.bytes[self.place..].starts_with(word.as_bytes()) {
            self.place += word.len();
            Ok(v)
        } else {
            Err(self.error("unexpected value"))
        }
    }

    fn value(&mut self, depth: u32) -> Result<ScriptValue, String> {
        if depth > MAX_DEPTH {
            return Err(self.error("too many nested levels"));
        }
        self.blanks();
        match self.bytes.get(self.place).copied() {
            None => Err(self.error("unexpected end of input")),
            Some(b'n') => self.word("null", ScriptValue::Nil),
            Some(b't') => self.word("true", ScriptValue::Boolean(true)),
            Some(b'f') => self.word("false", ScriptValue::Boolean(false)),
            Some(b'"') => Ok(ScriptValue::Text(self.text()?)),
            Some(b'[') => {
                self.place += 1;
                let mut l = Vec::new();
                self.blanks();
                if self.bytes.get(self.place) == Some(&b']') {
                    self.place += 1;
                    return Ok(ScriptValue::List(l));
                }
                loop {
                    l.push(self.value(depth + 1)?);
                    self.blanks();
                    match self.bytes.get(self.place) {
                        Some(b',') => self.place += 1,
                        Some(b']') => {
                            self.place += 1;
                            return Ok(ScriptValue::List(l));
                        }
                        _ => return Err(self.error("expected ',' or ']'")),
                    }
                }
            }
            Some(b'{') => {
                self.place += 1;
                let mut pairs = Vec::new();
                self.blanks();
                if self.bytes.get(self.place) == Some(&b'}') {
                    self.place += 1;
                    return Ok(ScriptValue::Table(pairs));
                }
                loop {
                    self.blanks();
                    if self.bytes.get(self.place) != Some(&b'"') {
                        return Err(self.error("expected a quoted key"));
                    }
                    let key = self.text()?;
                    self.blanks();
                    if self.bytes.get(self.place) != Some(&b':') {
                        return Err(self.error("expected ':'"));
                    }
                    self.place += 1;
                    let v = self.value(depth + 1)?;
                    pairs.push((ScriptValue::Text(key), v));
                    self.blanks();
                    match self.bytes.get(self.place) {
                        Some(b',') => self.place += 1,
                        Some(b'}') => {
                            self.place += 1;
                            without_duplicates(&mut pairs);
                            return Ok(ScriptValue::Table(pairs));
                        }
                        _ => return Err(self.error("expected ',' or '}'")),
                    }
                }
            }
            Some(b'-' | b'0'..=b'9') => self.count(),
            Some(_) => Err(self.error("unexpected value")),
        }
    }

    fn count(&mut self) -> Result<ScriptValue, String> {
        let start = self.place;
        let mut integer = true;
        if self.bytes.get(self.place) == Some(&b'-') {
            self.place += 1;
        }
        while let Some(o) = self.bytes.get(self.place) {
            match o {
                b'0'..=b'9' => {}
                b'.' | b'e' | b'E' | b'+' | b'-' => integer = false,
                _ => break,
            }
            self.place += 1;
        }
        let t = std::str::from_utf8(&self.bytes[start..self.place]).unwrap_or("");
        if integer && let Ok(i) = t.parse::<i64>() {
            return Ok(ScriptValue::Integer(i));
        }
        match t.parse::<f64>() {
            Ok(r) if t.bytes().any(|o| o.is_ascii_digit()) => Ok(ScriptValue::Float(r)),
            _ => {
                self.place = start;
                Err(self.error("invalid number"))
            }
        }
    }

    fn hex_4(&mut self) -> Result<u32, String> {
        let t = self.bytes.get(self.place..self.place + 4).and_then(|t| std::str::from_utf8(t).ok());
        match t.and_then(|t| u32::from_str_radix(t, 16).ok()) {
            Some(v) => {
                self.place += 4;
                Ok(v)
            }
            None => Err(self.error("expected \\u followed by four hexadecimal digits")),
        }
    }

    fn text(&mut self) -> Result<Vec<u8>, String> {
        self.place += 1;
        let mut t = Vec::new();
        loop {
            let Some(&o) = self.bytes.get(self.place) else {
                return Err(self.error("unterminated string"));
            };
            self.place += 1;
            match o {
                b'"' => return Ok(t),
                b'\\' => {
                    let Some(&e) = self.bytes.get(self.place) else {
                        return Err(self.error("unterminated string"));
                    };
                    self.place += 1;
                    match e {
                        b'"' | b'\\' | b'/' => t.push(e),
                        b'n' => t.push(b'\n'),
                        b'r' => t.push(b'\r'),
                        b't' => t.push(b'\t'),
                        b'b' => t.push(8),
                        b'f' => t.push(12),
                        b'u' => {
                            let mut code = self.hex_4()?;
                            // Une paire de substitution : deux \u pour un caractère au-delà de U+FFFF.
                            if (0xd800..0xdc00).contains(&code) && self.bytes[self.place..].starts_with(b"\\u") {
                                let saved_place = self.place;
                                self.place += 2;
                                let low = self.hex_4()?;
                                if (0xdc00..0xe000).contains(&low) {
                                    code = 0x1_0000 + ((code - 0xd800) << 10) + (low - 0xdc00);
                                } else {
                                    self.place = saved_place;
                                }
                            }
                            let c = char::from_u32(code).unwrap_or('\u{fffd}');
                            t.extend(c.encode_utf8(&mut [0; 4]).as_bytes());
                        }
                        _ => {
                            self.place -= 1;
                            return Err(self.error("unknown escape sequence"));
                        }
                    }
                }
                o if o < 0x20 => {
                    self.place -= 1;
                    return Err(self.error("control character in string"));
                }
                o => t.push(o),
            }
        }
    }
}

/// Une clé répétée dans un objet : la dernière gagne, à la place de sa dernière apparition, comme une table. En temps
/// linéaire, car la garde ne peut pas couper cet appel.
fn without_duplicates(pairs: &mut Vec<(ScriptValue, ScriptValue)>) {
    fn key(p: &(ScriptValue, ScriptValue)) -> Option<&[u8]> {
        match &p.0 {
            ScriptValue::Text(t) => Some(t.as_slice()),
            _ => None,
        }
    }
    // Le cas courant, sans doublon : rien à retirer, et rien à réserver pour un petit objet.
    let duplicate = if pairs.len() <= 8 {
        pairs.iter().enumerate().any(|(i, p)| pairs[..i].iter().any(|q| key(q) == key(p)))
    } else {
        let mut views = std::collections::HashSet::with_capacity(pairs.len());
        !pairs.iter().all(|p| views.insert(key(p)))
    };
    if !duplicate {
        return;
    }
    let mut views = std::collections::HashSet::with_capacity(pairs.len());
    let mut keep: Vec<bool> = pairs.iter().rev().map(|p| views.insert(key(p))).collect();
    drop(views);
    keep.reverse();
    let mut i = 0;
    pairs.retain(|_| {
        i += 1;
        keep[i - 1]
    });
}

pub fn decode(bytes: &[u8]) -> Result<ScriptValue, String> {
    let mut l = Reader { bytes, place: 0 };
    let v = l.value(0)?;
    l.blanks();
    if l.place != bytes.len() {
        return Err(l.error("extra text after the value"));
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(v: ScriptValue) -> String {
        encode(&v, Options::default()).unwrap()
    }

    #[test]
    fn written_as_expected() {
        assert_eq!(written(ScriptValue::List(vec![])), "[]");
        assert_eq!(written(ScriptValue::List(vec![1.into(), ScriptValue::Nil, "a".into()])), r#"[1,null,"a"]"#);
        assert_eq!(written(ScriptValue::Table(vec![("a".into(), 1.into()), (7.into(), true.into())])), r#"{"a":1,"7":true}"#);
        assert_eq!(written(ScriptValue::Vector3([1.0, 2.5, -3.0])), r#"{"x":1.0,"y":2.5,"z":-3.0}"#);
        let floats = ScriptValue::List(vec![1.0.into(), 0.1.into(), 1.0e300.into(), f64::NAN.into()]);
        assert_eq!(written(floats), "[1.0,0.1,1e300,null]");
        assert_eq!(written("é\"\\\n\u{1}".into()), "\"é\\\"\\\\\\n\\u0001\"");
        // Des octets qui ne sont pas de l'UTF-8 : remplacés, jamais d'erreur.
        assert_eq!(written(ScriptValue::Text(vec![b'a', 0xff])), "\"a\u{fffd}\"");
        assert!(encode(&ScriptValue::Function(1), Options::default()).is_err());
        let v = ScriptValue::Table(vec![("b".into(), ScriptValue::List(vec![1.into()])), ("a".into(), ScriptValue::Table(vec![]))]);
        let expected = "{\n    \"a\": {},\n    \"b\": [\n        1\n    ]\n}";
        assert_eq!(encode(&v, Options { indented: true, sorted_keys: true }).unwrap(), expected);
    }

    #[test]
    fn reads() {
        // Les échappements du JSON : une lettre accentuée, un retour à la ligne, une paire de demi-codets.
        let text = concat!(
            r#" { "a" : [1, 2.5, -3e2, true, null], "#,
            r#""b": {"c": "d\u00e9\n\ud83d\ude00"}, "a": 7 } "#
        );
        let v = decode(text.as_bytes()).unwrap();
        assert_eq!(v.field("a"), Some(&ScriptValue::Integer(7)));
        assert_eq!(v.field("b").and_then(|b| b.field("c")).and_then(ScriptValue::as_text), Some("dé\n😀"));
        assert_eq!(
            decode(b"[1, 2.5, -3e2, true, null, 9223372036854775808]"),
            Ok(ScriptValue::List(vec![
                1.into(),
                2.5.into(),
                (-300.0).into(),
                true.into(),
                ScriptValue::Nil,
                (i64::MAX as f64).into()
            ]))
        );
        assert_eq!(decode(b"null"), Ok(ScriptValue::Nil));
        assert_eq!(decode(b"\"\""), Ok("".into()));
        for wrong in ["", "{", "[1,]", "{\"a\"}", "{a:1}", "tru", "1 2", "\"a", "\"\\x\"", "-", "[1 2]", "\"\t\""] {
            assert!(decode(wrong.as_bytes()).is_err(), "{wrong:?} accepté");
        }
        assert!(decode("[".repeat(100_000).as_bytes()).unwrap_err().contains("levels"));
    }

    #[test]
    fn round_trip() {
        let v = ScriptValue::Table(vec![
            ("nom".into(), "Alice".into()),
            ("pos".into(), ScriptValue::List(vec![1.5.into(), (-2).into(), 3.0.into()])),
            ("vide".into(), ScriptValue::List(vec![])),
        ]);
        assert_eq!(decode(written(v.clone()).as_bytes()), Ok(v));
    }
}
