//! La place que prend un texte de script à l'écran, comme `macca-nui` le dessine : mêmes polices, même taille (5,55 % de la hauteur de l'écran
//! pour une taille de 1). Les longueurs sont en part de cette hauteur.

use super::widths::{BODY, CONDENSED, LOGO};

pub(crate) const EM: f32 = 0.0555;
/// Une ligne, en part du corps.
const LINE: f32 = 1.1;

fn advance(font: i64, letter: char) -> f32 {
    let table = match font {
        // Consolas : toutes les lettres pareilles.
        2 | 3 => return 0.55,
        4 | 6 => &CONDENSED,
        7 => &LOGO,
        _ => &BODY,
    };
    let width = (letter as usize).checked_sub(0x20).and_then(|i| table.get(i)).map_or(0.55, |&w| f32::from(w) / 1000.0);
    // Segoe Script, plus large.
    if font == 1 { width * 1.25 } else { width }
}

/// Les lignes voulues par l'auteur, sans leurs codes (~r~, ~h~…).
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('~') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('~') {
            Some(end) if end > 0 && after[..end].bytes().all(|b| b.is_ascii_alphabetic() || b == b'_') => {
                if &after[..end] == "n" {
                    out.push('\n');
                }
                rest = &after[end + 1..];
            }
            _ => {
                out.push('~');
                rest = after;
            }
        }
    }
    out + rest
}

fn long(font: i64, text: &str) -> f32 {
    text.chars().map(|c| advance(font, c)).sum()
}

/// La largeur de la plus longue ligne.
pub(crate) fn width(text: &str, font: i64, size: f32) -> f32 {
    plain(text).lines().map(|l| long(font, l)).fold(0.0, f32::max) * EM * size
}

/// Le nombre de lignes dans cette largeur : coupées entre les mots, ou dans un mot trop long.
pub(crate) fn lines(text: &str, font: i64, size: f32, room: f32) -> u32 {
    let room = (room / (EM * size).max(1e-6)).max(0.5);
    let space = advance(font, ' ');
    let of = |line: &str| {
        let (mut count, mut at) = (1, 0.0);
        for word in line.split(' ') {
            let word = long(font, word);
            if at > 0.0 && at + space + word > room {
                count += 1;
                at = 0.0;
            }
            at += if at > 0.0 { space + word } else { word };
            while at > room {
                count += 1;
                at -= room;
            }
        }
        count
    };
    plain(text).split('\n').map(of).sum::<u32>().max(1)
}

/// La hauteur de tant de lignes.
pub(crate) fn height(lines: u32, size: f32) -> f32 {
    lines as f32 * LINE * EM * size
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_as_wide_as_its_letters() {
        assert_eq!(plain("~r~Rouge~s~ et ~h~gras~h~~n~50 ~ 60"), "Rouge et gras\n50 ~ 60");
        assert!((width("iiii", 0, 1.0) - 4.0 * f32::from(BODY['i' as usize - 32]) / 1000.0 * EM).abs() < 1e-6);
        assert_eq!(width("~b~MM", 0, 0.5), width("MM", 0, 0.5));
        assert!(width("MM", 0, 0.5) > width("ii", 0, 0.5) && width("MM~n~M", 0, 0.5) == width("MM", 0, 0.5) && width("", 0, 1.0) == 0.0);
    }

    #[test]
    fn lines_break_between_words_and_inside_a_word_too_long() {
        let word = width("mot", 0, 0.5);
        assert_eq!(lines("mot mot mot", 0, 0.5, word * 10.0), 1);
        assert_eq!(lines("mot mot mot", 0, 0.5, word * 1.5), 3);
        assert_eq!(lines("mot~n~mot", 0, 0.5, word * 10.0), 2);
        assert_eq!(lines("motmotmotmot", 0, 0.5, word * 2.0), 2);
        assert_eq!(lines("", 0, 0.5, 1.0), 1);
        assert!(lines("mot", 0, 0.5, 0.0) < 10);
    }
}
