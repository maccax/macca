//! L'empreinte joaat (Jenkins, un octet à la fois) des noms, celle de `GetHashKey` : sans casse, `\` vaut `/`, rendue
//! en entier signé de 32 bits. [`grave_accents`] remplace les `` `name` `` du code par leur
//! nombre avant de compiler, sans toucher aux textes, aux commentaires ni aux numéros de ligne.

use std::borrow::Cow;

pub fn joaat(name: &[u8]) -> u32 {
    let mut h = 0u32;
    for &o in name {
        let o = match o {
            b'\\' => b'/',
            o => o.to_ascii_lowercase(),
        };
        h = h.wrapping_add(u32::from(o));
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

/// L'empreinte en entier signé, comme Lua la reçoit.
pub fn signed_joaat(name: &[u8]) -> i64 {
    i64::from(joaat(name) as i32)
}

/// La longueur d'un crochet long ouvrant (`[[`, `[=[`…) au début de `t`, et son nombre de `=`.
fn long_bracket(t: &[u8]) -> Option<usize> {
    if t.first() != Some(&b'[') {
        return None;
    }
    let equal = t[1..].iter().take_while(|&&o| o == b'=').count();
    (t.get(1 + equal) == Some(&b'[')).then_some(equal)
}

/// La place juste après le crochet long fermant de `equal` signes `=`, cherché depuis `i`.
fn long_bracket_end(code: &[u8], mut i: usize, equal: usize) -> usize {
    while i < code.len() {
        if code[i] == b']' {
            let n = code[i + 1..].iter().take_while(|&&o| o == b'=').count();
            if n == equal && code.get(i + 1 + n) == Some(&b']') {
                return i + n + 2;
            }
        }
        i += 1;
    }
    code.len()
}

/// Remplace chaque `` `name` `` du code par son empreinte signée (entre parenthèses si elle est négative).
pub fn grave_accents(code: &[u8]) -> Cow<'_, [u8]> {
    if !code.contains(&b'`') {
        return Cow::Borrowed(code);
    }
    let mut output = Vec::with_capacity(code.len() + 16);
    let mut i = 0;
    while i < code.len() {
        let o = code[i];
        // Ce qui se recopie tel quel : jusqu'à `end`.
        let end = match o {
            b'"' | b'\'' => {
                let mut j = i + 1;
                while j < code.len() && code[j] != o && code[j] != b'\n' {
                    j += if code[j] == b'\\' { 2 } else { 1 };
                }
                (j + 1).min(code.len())
            }
            b'-' if code.get(i + 1) == Some(&b'-') => match long_bracket(&code[i + 2..]) {
                Some(equal) => long_bracket_end(code, i + 4 + equal, equal),
                None => code[i..].iter().position(|&o| o == b'\n').map_or(code.len(), |n| i + n),
            },
            b'[' => match long_bracket(&code[i..]) {
                Some(equal) => long_bracket_end(code, i + 2 + equal, equal),
                None => i + 1,
            },
            b'`' => {
                let name = code[i + 1..].iter().position(|&o| o == b'`' || o == b'\n');
                match name {
                    Some(n) if code[i + 1 + n] == b'`' => {
                        let h = signed_joaat(&code[i + 1..i + 1 + n]);
                        let text = if h < 0 { format!("({h})") } else { h.to_string() };
                        output.extend(text.as_bytes());
                        i += n + 2;
                        continue;
                    }
                    // Pas de second accent sur la ligne : laissé, Lua dira l'erreur à sa place.
                    _ => i + 1,
                }
            }
            _ => i + 1,
        };
        output.extend(&code[i..end]);
        i = end;
    }
    Cow::Owned(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_hashes() {
        assert_eq!(joaat(b""), 0);
        // Deux modèles que tout moddeur connaît.
        assert_eq!(joaat(b"mp_m_freemode_01"), 1_885_233_650);
        assert_eq!(signed_joaat(b"adder"), -1_216_765_807);
        assert_eq!(joaat(b"ADDER"), joaat(b"adder"));
        assert_eq!(joaat(b"a\\b"), joaat(b"a/b"));
    }

    #[test]
    fn accents_grave_replaced_outside_texts() {
        let code = "local a = `adder` -- un `commentaire`\n\
                    local t = { [`mp_m_freemode_01`] = 'pas `ici`', \"ni `là`\" }\n\
                    local l = [[ni `ici`]] --[==[ ni `là` ]==] local b = `ADDER`\n";
        let expected = "local a = (-1216765807) -- un `commentaire`\n\
                       local t = { [1885233650] = 'pas `ici`', \"ni `là`\" }\n\
                       local l = [[ni `ici`]] --[==[ ni `là` ]==] local b = (-1216765807)\n";
        assert_eq!(String::from_utf8_lossy(&grave_accents(code.as_bytes())), expected);
        // Sans accent grave : le code n'est pas recopié.
        assert!(matches!(grave_accents(b"local a = 1"), Cow::Borrowed(_)));
        // Un accent seul sur sa ligne, un texte jamais fermé, un échappement en fin de fichier : rien ne déborde.
        assert_eq!(&*grave_accents(b"a = `x\nb = 1"), b"a = `x\nb = 1");
        assert_eq!(&*grave_accents(b"a = 'x` \\"), b"a = 'x` \\");
        let expected = format!("a = ({}) --[[ jamais ferme", signed_joaat(b"x"));
        assert!(signed_joaat(b"x") < 0);
        assert_eq!(&*grave_accents(b"a = `x` --[[ jamais ferme"), expected.as_bytes());
    }
}
