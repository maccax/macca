//! Le code court d'un serveur : quelques signes à dire ou à taper. Tiré au sort par l'annuaire, jamais calculé depuis la clé : un calcul si court se
//! copierait.
use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

/// Ni voyelle, donc aucun mot, ni signe qui se confond avec un autre.
const SIGNS: &[u8; 28] = b"23456789bcdfghjkmnpqrstvwxyz";
/// Les longueurs que ce programme comprend : de la place pour plus tard.
const LENGTHS: RangeInclusive<usize> = 6..=10;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Code(String);

impl Code {
    /// Un serveur de la liste : court, 481 millions de codes.
    pub const SHORT: usize = 6;
    /// Un serveur qui n'y est pas : 296 000 milliards de codes, personne ne les essaie tous.
    pub const LONG: usize = 10;

    /// Ce que le joueur a tapé, majuscules et minuscules égales ; `None` : ce n'est pas un code.
    pub fn parse(text: &str) -> Option<Code> {
        let text = text.trim().to_ascii_lowercase();
        (LENGTHS.contains(&text.len()) && text.bytes().all(|b| SIGNS.contains(&b))).then_some(Code(text))
    }

    /// Un code au hasard de `length` signes ; `random` donne des octets. Ceux qui favoriseraient un signe sont passés.
    pub fn draw(length: usize, mut random: impl FnMut() -> u8) -> Code {
        let fair = u8::MAX - u8::MAX % SIGNS.len() as u8;
        let mut sign = || loop {
            let b = random();
            if b < fair {
                return char::from(SIGNS[usize::from(b) % SIGNS.len()]);
            }
        };
        Code((0..length).map(|_| sign()).collect())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Code {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Un code dans un document : un signe que ce programme ne connaît pas encore donne « pas de code », jamais un document illisible.
pub(crate) fn lenient<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Code>, D::Error> {
    Ok(Option::<String>::deserialize(d)?.and_then(|t| Code::parse(&t)))
}

impl TryFrom<String> for Code {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Code, &'static str> {
        Code::parse(&text).ok_or("not a server code")
    }
}

impl From<Code> for String {
    fn from(code: Code) -> String {
        code.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_not_a_word_nor_an_address() {
        assert_eq!(Code::parse(" K7M2XQ ").unwrap().as_str(), "k7m2xq");
        assert!(Code::parse("k7m2xqbbcc").is_some());
        for text in ["", "k7m2x", "k7m2xqbbccd", "sunset", "k7m2x1", "k7m2xl", "k7.2xq", "k7m2x:"] {
            assert_eq!(Code::parse(text), None, "{text}");
        }
    }

    /// Chaque signe sort autant que les autres, et un code tiré se relit.
    #[test]
    fn a_draw_is_fair() {
        let (mut n, mut seen) = (0u32, [0u32; 256]);
        for _ in 0..42 {
            let code = Code::draw(Code::SHORT, || {
                n += 1;
                (n - 1) as u8
            });
            assert_eq!(Code::parse(code.as_str()), Some(code.clone()));
            code.as_str().bytes().for_each(|b| seen[usize::from(b)] += 1);
        }
        // 252 octets utiles, neuf fois chaque signe ; les quatre derniers sont passés.
        assert!(SIGNS.iter().all(|s| seen[usize::from(*s)] == 9), "{:?}", SIGNS.map(|s| seen[usize::from(s)]));
        assert_eq!(n, 252);
        Code::draw(Code::SHORT, || {
            n += 1;
            (n - 1) as u8
        });
        assert_eq!(n, 252 + 4 + 6);
    }

    #[test]
    fn it_travels_as_text() {
        let code: Code = serde_json::from_str("\"k7m2xq\"").unwrap();
        assert_eq!(serde_json::to_string(&code).unwrap(), "\"k7m2xq\"");
        assert!(serde_json::from_str::<Code>("\"sunset\"").is_err());
    }
}
