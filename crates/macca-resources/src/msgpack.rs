//! Msgpack écrit à la main, le format des arguments d'un événement réseau. Le décodeur borne chaque
//! longueur à ce qui reste et la profondeur, sans rien réserver sur la foi d'un en-tête. Les vecteurs sont les
//! extensions 20 à 22, en réels de 64 bits (32 bits lus aussi) ; une référence de fonction ne voyage pas.

use crate::value::{MAX_DEPTH, ScriptValue};

/// Le numéro d'extension d'un vecteur de 2 composantes ; 3 et 4 suivent.
const VECTOR_EXTENSION: u8 = 20;

/// Les places réservées d'avance pour une liste ou une table, au plus : un en-tête peut annoncer autant d'éléments
/// qu'il reste d'octets, et une place pèse 40 octets. Au-delà, la liste grandit avec ce qui est vraiment lu.
const RESERVE_MAX: usize = 256;

/// Sérialise une valeur à la suite de `output`.
pub fn encode(v: &ScriptValue, output: &mut Vec<u8>) -> Result<(), String> {
    match v {
        ScriptValue::Nil => output.push(0xc0),
        ScriptValue::Boolean(false) => output.push(0xc2),
        ScriptValue::Boolean(true) => output.push(0xc3),
        ScriptValue::Integer(i) => integer(*i, output),
        ScriptValue::Float(r) => {
            output.push(0xcb);
            output.extend(r.to_be_bytes());
        }
        ScriptValue::Text(t) => {
            match t.len() {
                n @ 0..=31 => output.push(0xa0 | n as u8),
                n @ 32..=0xff => output.extend([0xd9, n as u8]),
                n @ 0x100..=0xffff => {
                    output.push(0xda);
                    output.extend((n as u16).to_be_bytes());
                }
                n => {
                    output.push(0xdb);
                    output.extend(length_32(n)?.to_be_bytes());
                }
            }
            output.extend(t);
        }
        ScriptValue::List(l) => {
            match l.len() {
                n @ 0..=15 => output.push(0x90 | n as u8),
                n @ 16..=0xffff => {
                    output.push(0xdc);
                    output.extend((n as u16).to_be_bytes());
                }
                n => {
                    output.push(0xdd);
                    output.extend(length_32(n)?.to_be_bytes());
                }
            }
            for e in l {
                encode(e, output)?;
            }
        }
        ScriptValue::Table(pairs) => {
            match pairs.len() {
                n @ 0..=15 => output.push(0x80 | n as u8),
                n @ 16..=0xffff => {
                    output.push(0xde);
                    output.extend((n as u16).to_be_bytes());
                }
                n => {
                    output.push(0xdf);
                    output.extend(length_32(n)?.to_be_bytes());
                }
            }
            for (k, e) in pairs {
                encode(k, output)?;
                encode(e, output)?;
            }
        }
        ScriptValue::Vector2(_) | ScriptValue::Vector3(_) | ScriptValue::Vector4(_) => {
            let c = v.components().unwrap_or(&[]);
            let kind = VECTOR_EXTENSION + c.len() as u8 - 2;
            match c.len() {
                2 => output.extend([0xd8, kind]),
                n => output.extend([0xc7, (n * 8) as u8, kind]),
            }
            for x in c {
                output.extend(x.to_le_bytes());
            }
        }
        ScriptValue::Function(_) => return Err("cannot serialize a function reference".to_owned()),
    }
    Ok(())
}

fn length_32(n: usize) -> Result<u32, String> {
    u32::try_from(n).map_err(|_| "more than 4 GiB at once: too large for msgpack".to_owned())
}

/// Le plus court des codages d'un entier.
fn integer(i: i64, output: &mut Vec<u8>) {
    match i {
        0..=0x7f => output.push(i as u8),
        0x80..=0xff => output.extend([0xcc, i as u8]),
        0x100..=0xffff => {
            output.push(0xcd);
            output.extend((i as u16).to_be_bytes());
        }
        0x1_0000..=0xffff_ffff => {
            output.push(0xce);
            output.extend((i as u32).to_be_bytes());
        }
        0x1_0000_0000.. => {
            output.push(0xcf);
            output.extend((i as u64).to_be_bytes());
        }
        -32..=-1 => output.push(i as u8),
        -0x80..=-33 => output.extend([0xd0, i as u8]),
        -0x8000..=-0x81 => {
            output.push(0xd1);
            output.extend((i as i16).to_be_bytes());
        }
        -0x8000_0000..=-0x8001 => {
            output.push(0xd2);
            output.extend((i as i32).to_be_bytes());
        }
        _ => {
            output.push(0xd3);
            output.extend(i.to_be_bytes());
        }
    }
}

/// Les arguments d'un événement : une liste.
pub fn encoder_arguments(arguments: &[ScriptValue]) -> Result<Vec<u8>, String> {
    let mut s = Vec::with_capacity(16 + 8 * arguments.len());
    match arguments.len() {
        n @ 0..=15 => s.push(0x90 | n as u8),
        n @ 16..=0xffff => {
            s.push(0xdc);
            s.extend((n as u16).to_be_bytes());
        }
        n => {
            s.push(0xdd);
            s.extend(length_32(n)?.to_be_bytes());
        }
    }
    for a in arguments {
        encode(a, &mut s)?;
    }
    Ok(s)
}

struct Reader<'a> {
    bytes: &'a [u8],
    place: usize,
}

impl<'a> Reader<'a> {
    fn rest(&self) -> usize {
        self.bytes.len() - self.place
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if n > self.rest() {
            let (place, rest) = (self.place, self.rest());
            return Err(format!("truncated data: expected {n} bytes at byte {place}, {rest} remaining"));
        }
        let t = &self.bytes[self.place..self.place + n];
        self.place += n;
        Ok(t)
    }

    fn fixed<const N: usize>(&mut self) -> Result<[u8; N], String> {
        let mut t = [0u8; N];
        t.copy_from_slice(self.take(N)?);
        Ok(t)
    }

    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.fixed::<1>()?[0])
    }

    fn u16(&mut self) -> Result<usize, String> {
        Ok(usize::from(u16::from_be_bytes(self.fixed()?)))
    }

    fn u32(&mut self) -> Result<usize, String> {
        Ok(u32::from_be_bytes(self.fixed()?) as usize)
    }

    fn text(&mut self, n: usize) -> Result<ScriptValue, String> {
        Ok(ScriptValue::Text(self.take(n)?.to_vec()))
    }

    /// `n` éléments d'au moins `each_bytes` octets : refusés s'il n'en reste pas autant.
    fn announce(&self, n: usize, each_bytes: usize) -> Result<(), String> {
        if n.saturating_mul(each_bytes) > self.rest() {
            return Err(format!("{n} elements declared at byte {}, {} bytes remaining", self.place, self.rest()));
        }
        Ok(())
    }

    fn list(&mut self, n: usize, depth: u32) -> Result<ScriptValue, String> {
        self.announce(n, 1)?;
        let mut l = Vec::with_capacity(n.min(RESERVE_MAX));
        for _ in 0..n {
            l.push(self.value(depth + 1)?);
        }
        Ok(ScriptValue::List(l))
    }

    fn table(&mut self, n: usize, depth: u32) -> Result<ScriptValue, String> {
        self.announce(n, 2)?;
        let mut pairs = Vec::with_capacity(n.min(RESERVE_MAX));
        for _ in 0..n {
            let k = self.value(depth + 1)?;
            pairs.push((k, self.value(depth + 1)?));
        }
        Ok(ScriptValue::Table(pairs))
    }

    fn extension(&mut self, n: usize) -> Result<ScriptValue, String> {
        let kind = self.u8()?;
        let payload = self.take(n)?;
        let components = match kind {
            20..=22 => usize::from(kind - VECTOR_EXTENSION) + 2,
            _ => return Ok(ScriptValue::Nil),
        };
        let mut c = [0.0f64; 4];
        if n == components * 8 {
            for (x, o) in c.iter_mut().zip(payload.chunks_exact(8)) {
                *x = f64::from_le_bytes(o.try_into().unwrap_or_default());
            }
        } else if n == components * 4 {
            for (x, o) in c.iter_mut().zip(payload.chunks_exact(4)) {
                *x = f64::from(f32::from_le_bytes(o.try_into().unwrap_or_default()));
            }
        } else {
            return Err(format!("vector with {components} components in {n} bytes"));
        }
        Ok(ScriptValue::vector(&c[..components]).unwrap_or(ScriptValue::Nil))
    }

    fn value(&mut self, depth: u32) -> Result<ScriptValue, String> {
        if depth > MAX_DEPTH {
            return Err(format!("more than {MAX_DEPTH} nested levels"));
        }
        let o = self.u8()?;
        Ok(match o {
            0x00..=0x7f => ScriptValue::Integer(i64::from(o)),
            0x80..=0x8f => self.table(usize::from(o & 0x0f), depth)?,
            0x90..=0x9f => self.list(usize::from(o & 0x0f), depth)?,
            0xa0..=0xbf => self.text(usize::from(o & 0x1f))?,
            0xc0 => ScriptValue::Nil,
            0xc1 => return Err(format!("reserved msgpack byte 0xc1 at byte {}", self.place - 1)),
            0xc2 => ScriptValue::Boolean(false),
            0xc3 => ScriptValue::Boolean(true),
            0xc4 | 0xd9 => {
                let n = usize::from(self.u8()?);
                self.text(n)?
            }
            0xc5 | 0xda => {
                let n = self.u16()?;
                self.text(n)?
            }
            0xc6 | 0xdb => {
                let n = self.u32()?;
                self.text(n)?
            }
            0xc7 => {
                let n = usize::from(self.u8()?);
                self.extension(n)?
            }
            0xc8 => {
                let n = self.u16()?;
                self.extension(n)?
            }
            0xc9 => {
                let n = self.u32()?;
                self.extension(n)?
            }
            0xca => ScriptValue::Float(f64::from(f32::from_be_bytes(self.fixed()?))),
            0xcb => ScriptValue::Float(f64::from_be_bytes(self.fixed()?)),
            0xcc => ScriptValue::Integer(i64::from(self.u8()?)),
            0xcd => ScriptValue::Integer(i64::from(u16::from_be_bytes(self.fixed()?))),
            0xce => ScriptValue::Integer(i64::from(u32::from_be_bytes(self.fixed()?))),
            0xcf => {
                // Lua n'a pas d'entier sans signe de 64 bits : au-delà de la moitié, un réel.
                let v = u64::from_be_bytes(self.fixed()?);
                i64::try_from(v).map_or(ScriptValue::Float(v as f64), ScriptValue::Integer)
            }
            0xd0 => ScriptValue::Integer(i64::from(self.u8()? as i8)),
            0xd1 => ScriptValue::Integer(i64::from(i16::from_be_bytes(self.fixed()?))),
            0xd2 => ScriptValue::Integer(i64::from(i32::from_be_bytes(self.fixed()?))),
            0xd3 => ScriptValue::Integer(i64::from_be_bytes(self.fixed()?)),
            0xd4 => self.extension(1)?,
            0xd5 => self.extension(2)?,
            0xd6 => self.extension(4)?,
            0xd7 => self.extension(8)?,
            0xd8 => self.extension(16)?,
            0xdc => {
                let n = self.u16()?;
                self.list(n, depth)?
            }
            0xdd => {
                let n = self.u32()?;
                self.list(n, depth)?
            }
            0xde => {
                let n = self.u16()?;
                self.table(n, depth)?
            }
            0xdf => {
                let n = self.u32()?;
                self.table(n, depth)?
            }
            0xe0..=0xff => ScriptValue::Integer(i64::from(o as i8)),
        })
    }
}

/// Lit une valeur, et une seule : des octets en trop sont une erreur.
pub fn decode(bytes: &[u8]) -> Result<ScriptValue, String> {
    let mut l = Reader { bytes, place: 0 };
    let v = l.value(0)?;
    if l.rest() != 0 {
        return Err(format!("{} extra bytes after the value", l.rest()));
    }
    Ok(v)
}

/// Lit toutes les valeurs mises bout à bout.
pub fn decode_sequence(bytes: &[u8]) -> Result<Vec<ScriptValue>, String> {
    let mut l = Reader { bytes, place: 0 };
    let mut v = Vec::new();
    while l.rest() != 0 {
        v.push(l.value(0)?);
    }
    Ok(v)
}

/// Les arguments d'un événement : une liste (`nil` : aucun argument).
pub fn decode_arguments(bytes: &[u8]) -> Result<Vec<ScriptValue>, String> {
    match decode(bytes)? {
        ScriptValue::List(l) => Ok(l),
        ScriptValue::Nil => Ok(Vec::new()),
        other => Err(format!("event arguments must be a list, got {other:?}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(v: &ScriptValue) -> Vec<u8> {
        let mut s = Vec::new();
        encode(v, &mut s).unwrap();
        s
    }

    fn round_trip(v: ScriptValue) {
        assert_eq!(decode(&bytes(&v)), Ok(v));
    }

    #[test]
    fn known_encodings() {
        // Les exemples de la spécification de msgpack.
        assert_eq!(bytes(&ScriptValue::Nil), [0xc0]);
        assert_eq!(bytes(&true.into()), [0xc3]);
        assert_eq!(bytes(&1.into()), [0x01]);
        assert_eq!(bytes(&(-1).into()), [0xff]);
        assert_eq!(bytes(&200.into()), [0xcc, 200]);
        assert_eq!(bytes(&(-200).into()), [0xd1, 0xff, 0x38]);
        assert_eq!(bytes(&65536.into()), [0xce, 0, 1, 0, 0]);
        assert_eq!(bytes(&"a".into()), [0xa1, b'a']);
        assert_eq!(bytes(&1.5.into()), [0xcb, 0x3f, 0xf8, 0, 0, 0, 0, 0, 0]);
        // {"compact": true, "schema": 0}
        let t = ScriptValue::Table(vec![("compact".into(), true.into()), ("schema".into(), 0.into())]);
        let expected = [
            0x82, 0xa7, b'c', b'o', b'm', b'p', b'a', b'c', b't', 0xc3, 0xa6, b's', b'c', b'h', b'e', b'm', b'a', 0x00,
        ];
        assert_eq!(bytes(&t), expected);
        assert_eq!(decode(&expected), Ok(t));
    }

    #[test]
    fn round_trips_at_limits() {
        for i in [
            0i64,
            127,
            128,
            255,
            256,
            65535,
            65536,
            0xffff_ffff,
            0x1_0000_0000,
            i64::MAX,
            -1,
            -32,
            -33,
            -128,
            -129,
            -32768,
            -32769,
            -0x8000_0000,
            -0x8000_0001,
            i64::MIN,
        ] {
            round_trip(i.into());
        }
        for r in [0.0, -0.0, 1.5, f64::MAX, f64::MIN_POSITIVE, f64::INFINITY] {
            round_trip(r.into());
        }
        assert!(matches!(decode(&bytes(&f64::NAN.into())), Ok(ScriptValue::Float(r)) if r.is_nan()));
        for n in [0usize, 31, 32, 255, 256, 65535, 65536] {
            round_trip(ScriptValue::Text(vec![b'x'; n]));
        }
        for n in [0usize, 15, 16, 65535, 65536] {
            round_trip(ScriptValue::List(vec![ScriptValue::Nil; n]));
        }
        for n in [0i64, 15, 16, 65536] {
            round_trip(ScriptValue::Table((0..n).map(|i| (i.into(), (i * 2).into())).collect()));
        }
        round_trip(ScriptValue::Text(vec![0, 0xff, 0xc1]));
        round_trip(ScriptValue::Vector2([1.5, -2.0]));
        round_trip(ScriptValue::Vector3([0.1, 2.0, -3.25]));
        round_trip(ScriptValue::Vector4([1.0, 2.0, 3.0, 4.0]));
        round_trip(ScriptValue::List(vec![
            ScriptValue::Table(vec![("pos".into(), ScriptValue::Vector3([1.0, 2.0, 3.0])), (7.into(), ScriptValue::List(vec![]))]),
            ScriptValue::Nil,
            "fin".into(),
        ]));
    }

    #[test]
    fn reads_others_encodings() {
        // Réel de 32 bits, binaire, entier sans signe au-delà de la moitié, vecteur en réels de 32 bits.
        assert_eq!(decode(&[0xca, 0x3f, 0xc0, 0, 0]), Ok(1.5.into()));
        assert_eq!(decode(&[0xc4, 2, 1, 2]), Ok(ScriptValue::Text(vec![1, 2])));
        assert_eq!(decode(&[0xcf, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]), Ok(ScriptValue::Float(u64::MAX as f64)));
        let mut v = vec![0xc7, 12, 21];
        for x in [1.0f32, 2.0, 3.5] {
            v.extend(x.to_le_bytes());
        }
        assert_eq!(decode(&v), Ok(ScriptValue::Vector3([1.0, 2.0, 3.5])));
        // Une extension inconnue (une référence de fonction, par exemple) : nil.
        assert_eq!(decode(&[0xd4, 10, 0]), Ok(ScriptValue::Nil));
        assert_eq!(decode_sequence(&[0x01, 0xa1, b'a', 0xc0]), Ok(vec![1.into(), "a".into(), ScriptValue::Nil]));
    }

    #[test]
    fn fake_data_refuse() {
        assert!(decode(&[]).is_err());
        assert!(decode(&[0xc1]).is_err());
        assert!(decode(&[0x01, 0x02]).unwrap_err().contains("extra"));
        // Coupé au milieu d'un texte, d'un entier, d'une liste.
        assert!(decode(&[0xa5, b'a']).is_err());
        assert!(decode(&[0xcd, 0x01]).is_err());
        assert!(decode(&[0x92, 0x01]).is_err());
        // Quatre milliards d'éléments annoncés pour cinq octets : refusé avant toute réservation.
        assert!(decode(&[0xdd, 0xff, 0xff, 0xff, 0xff]).unwrap_err().contains("declared"));
        assert!(decode(&[0xdf, 0xff, 0xff, 0xff, 0xff]).is_err());
        assert!(decode(&[0xdb, 0xff, 0xff, 0xff, 0xff, b'a']).is_err());
        // Un vecteur de la mauvaise taille.
        assert!(decode(&[0xd6, 21, 0, 0, 0, 0]).is_err());
        // Des listes imbriquées sans fin.
        let deep = vec![0x91u8; 100_000];
        assert!(decode(&deep).unwrap_err().contains("levels"));
        assert!(encode(&ScriptValue::Function(1), &mut Vec::new()).is_err());
        assert!(decode_arguments(&[0x01]).is_err());
        assert_eq!(decode_arguments(&[0xc0]), Ok(vec![]));
        let arguments = vec![1.into(), ScriptValue::Nil];
        assert_eq!(decode_arguments(&encoder_arguments(&arguments).unwrap()), Ok(arguments));
    }
}
