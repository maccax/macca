//! La place d'une touche et ce qui est écrit dessus : les commandes du jeu précédent se nomment sur un clavier américain et suivent la
//! place (E reste E, mais Q est la touche A d'un clavier français).

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyNameTextW, MAPVK_VK_TO_CHAR, MAPVK_VK_TO_VSC, MAPVK_VSC_TO_VK, MapVirtualKeyW};

/// Les touches dont l'inscription change d'un clavier à l'autre : leur place (code de balayage), et leur code sur un clavier américain.
const PLACES: [(u32, &[u8]); 4] = [
    (0x02, b"1234567890\xbd\xbb"),
    (0x10, b"QWERTYUIOP\xdb\xdd"),
    (0x1e, b"ASDFGHJKL\xba\xde\xc0\x00\xdc"),
    (0x2c, b"ZXCVBNM\xbc\xbe\xbf"),
];

/// Le code d'un clavier américain à cette place.
fn us_at(scan: u32) -> Option<u16> {
    PLACES.iter().find_map(|&(first, keys)| keys.get(scan.checked_sub(first)? as usize).filter(|&&k| k != 0).map(|&k| u16::from(k)))
}

/// La place de ce code d'un clavier américain.
fn place(us: u16) -> Option<u32> {
    PLACES.iter().find_map(|&(first, keys)| keys.iter().position(|&k| k != 0 && u16::from(k) == us).map(|i| first + i as u32))
}

/// La touche d'un clavier américain à la place de celle-ci ; sans changement pour les autres (flèches, F1…, souris, manette).
pub fn us_key(vk: u16) -> u16 {
    if !(0x30..=0xff).contains(&vk) || (0x60..=0xa5).contains(&vk) {
        return vk;
    }
    // SAFETY : une lecture de la disposition du clavier.
    us_at(unsafe { MapVirtualKeyW(u32::from(vk), MAPVK_VK_TO_VSC) }).unwrap_or(vk)
}

/// Ce qui est écrit, sur le clavier du joueur, à la place de cette touche d'un clavier américain.
pub fn label(us: u16) -> Option<String> {
    let fixed = match us {
        1 => "LMB",
        2 => "RMB",
        4 => "MMB",
        0x0e => "Wheel ▲",
        0x0f => "Wheel ▼",
        0x25 => "◀",
        0x26 => "▲",
        0x27 => "▶",
        0x28 => "▼",
        _ => "",
    };
    if !fixed.is_empty() {
        return Some(fixed.to_owned());
    }
    if (0x30..=0x39).contains(&us) {
        return char::from_u32(u32::from(us)).map(String::from);
    }
    // SAFETY : des lectures de la disposition du clavier, et un nom écrit dans un tampon à nous.
    unsafe {
        if let Some(scan) = place(us) {
            let char = MapVirtualKeyW(MapVirtualKeyW(scan, MAPVK_VSC_TO_VK), MAPVK_VK_TO_CHAR) & 0x7fff_ffff;
            return char::from_u32(char).filter(|c| !c.is_control()).map(|c| c.to_uppercase().collect());
        }
        // Inser, Suppr, les pages, Début, Fin : le même code de balayage que le pavé numérique, marqué « étendu ».
        let extended = matches!(us, 0x21..=0x2e | 0xa3 | 0xa5);
        let scan = MapVirtualKeyW(u32::from(us), MAPVK_VK_TO_VSC);
        let mut name = [0u16; 32];
        let n = GetKeyNameTextW((scan << 16 | u32::from(extended) << 24) as i32, name.as_mut_ptr(), name.len() as i32);
        let name = String::from_utf16_lossy(&name[..n.clamp(0, 32) as usize]);
        let mut letters = name.chars();
        letters.next().map(|first| first.to_uppercase().chain(letters.flat_map(char::to_lowercase)).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_and_its_key_go_both_ways() {
        for c in b"1234567890QWERTYUIOPASDFGHJKLZXCVBNM" {
            assert_eq!(us_at(place(u16::from(*c)).unwrap()), Some(u16::from(*c)));
        }
        assert_eq!((place(u16::from(b'E')), place(u16::from(b'Q')), place(0xbc), place(0x20), us_at(0x2a)), (Some(0x12), Some(0x10), Some(0x33), None, None));
    }

    #[test]
    fn arrows_the_mouse_and_the_pad_do_not_move() {
        for vk in [1, 2, 0x20, 0x26, 0x70, 0x65, 0xa0, 0x106] {
            assert_eq!(us_key(vk), vk);
        }
        assert_eq!((label(0x26).as_deref(), label(u16::from(b'1')).as_deref()), (Some("▲"), Some("1")));
        assert!(label(0x20).is_some_and(|n| n.len() > 2) && label(u16::from(b'E')).is_some_and(|n| n.chars().count() == 1));
    }
}
