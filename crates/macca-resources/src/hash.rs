//! L'empreinte joaat (Jenkins, un octet à la fois) des noms, celle de `GetHashKey` : sans casse, `\` vaut `/`, rendue
//! en entier signé de 32 bits. [`grave_accents`] remplace les `` `name` `` du code par leur
//! nombre avant de compiler, sans toucher aux textes, aux commentaires ni aux numéros de ligne.

use std::borrow::Cow;

pub fn joaat(name: &[u8]) -> u32 {
    let mut h = unmixed(name);
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

/// La même sans le mélange final : le code d'une réplique (« buddy_ch1_warning_reply » : 0xD9530DD7).
pub fn unmixed(name: &[u8]) -> u32 {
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
    h
}

/// Le code de 64 bits que le jeu donne à un nom (les couches du monde, les modèles) : MurmurHash3 x64 de 128 bits, graine 0, sa moitié
/// basse ; les octets tels quels, la casse compte.
pub fn code64(name: &[u8]) -> u64 {
    const C1: u64 = 0x87c3_7b91_1142_53d5;
    const C2: u64 = 0x4cf5_ad43_2745_937f;
    let first = |k: u64| k.wrapping_mul(C1).rotate_left(31).wrapping_mul(C2);
    let second = |k: u64| k.wrapping_mul(C2).rotate_left(33).wrapping_mul(C1);
    let word = |b: &[u8]| b.iter().rev().fold(0u64, |w, &o| w << 8 | u64::from(o));
    let (mut h1, mut h2) = (0u64, 0u64);
    let blocks = name.chunks_exact(16);
    let tail = blocks.remainder();
    for b in blocks {
        h1 = (h1 ^ first(word(&b[..8]))).rotate_left(27).wrapping_add(h2).wrapping_mul(5).wrapping_add(0x52dc_e729);
        h2 = (h2 ^ second(word(&b[8..]))).rotate_left(31).wrapping_add(h1).wrapping_mul(5).wrapping_add(0x3849_5ab5);
    }
    if tail.len() > 8 {
        h2 ^= second(word(&tail[8..]));
    }
    if !tail.is_empty() {
        h1 ^= first(word(&tail[..tail.len().min(8)]));
    }
    let mix = |mut k: u64| {
        k = (k ^ (k >> 33)).wrapping_mul(0xff51_afd7_ed55_8ccd);
        k = (k ^ (k >> 33)).wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        k ^ (k >> 33)
    };
    (h1, h2) = (h1 ^ name.len() as u64, h2 ^ name.len() as u64);
    h1 = h1.wrapping_add(h2);
    h2 = h2.wrapping_add(h1);
    mix(h1).wrapping_add(mix(h2))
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
    fn a_line_of_the_game_has_its_own_code() {
        assert_eq!((unmixed(b"buddy_ch1_warning_reply"), unmixed(b"BUDDY_CH1_WARNING_REPLY")), (0xD953_0DD7, 0xD953_0DD7));
        assert_ne!(joaat(b"buddy_ch1_warning_reply"), 0xD953_0DD7);
    }

    /// Des noms du jeu et leur numéro, relevés dans ses données (couches de circuits, une texture) ; courts, de 16 octets, longs.
    #[test]
    fn names_give_their_64_bit_code() {
        for (name, code) in [
            ("hello", 0xCBD8_A7B3_41BD_9B02u64),
            ("The quick brown fox jumps over the lazy dog", 0xE34B_BC7B_BC07_1B6C),
            ("lo_rtrk_track_basic_loop", 0xE527_E53C_6FD1_A159),
            ("macca_layer_16_b", 0xCBA1_83BD_70B9_3ADF),
            ("macca_layer_a", 0x38AA_A455_3FA1_861B),
        ] {
            assert_eq!(code64(name.as_bytes()), code, "{name}");
        }
        assert_eq!(code64(b""), 0);
    }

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
