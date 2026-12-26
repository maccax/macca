//! Les noms des touches de `RegisterKeyMapping` (`F6`, `LMENU`, `NUMPAD5`… au clavier, `MOUSE_LEFT`,
//! `LUP_INDEX` à la manette), et leur code : celui de Windows, ou [`PAD`] et le rang du bouton (le moteur les transmet ainsi).

/// Au-dessus des codes du clavier : les boutons de la manette, par rang (contrat `bridge-host`, version 6).
pub const PAD: u16 = 0x100;
/// Aucune touche, aucun bouton : la ligne est là, et le joueur choisit. Deux codes que ni Windows ni une manette n'envoient.
pub const NO_KEY: u16 = 0;
pub const NO_BUTTON: u16 = PAD + 0xFF;

pub fn is_none(code: u16) -> bool {
    matches!(code, NO_KEY | NO_BUTTON)
}

/// Un cran de molette : deux codes que Windows laisse libres.
pub const WHEEL_UP: u16 = 0x0E;
pub const WHEEL_DOWN: u16 = 0x0F;

/// Cet appareil ne se raccourcit pas ici.
#[derive(Debug, PartialEq, Eq)]
pub struct UnknownDevice;

/// L'appareil d'un nom de `RegisterKeyMapping`, tel que le rend [`device`].
pub fn device_named(name: &str) -> Result<u8, UnknownDevice> {
    match name.trim().to_ascii_uppercase().as_str() {
        "MOUSE_BUTTON" | "MOUSE" => Ok(0),
        "KEYBOARD" => Ok(1),
        "PAD_DIGITALBUTTON" | "PAD_DIGITALBUTTONANY" | "PAD_ANALOGBUTTON" | "PAD" => Ok(2),
        "MOUSE_WHEEL" => Ok(3),
        _ => Err(UnknownDevice),
    }
}

/// Le code d'une touche de cet appareil ; `Ok(None)` : elle n'existe pas. Un nom vide : aucune, au joueur de la choisir.
pub fn code_on(device: &str, name: &str) -> Result<Option<u16>, UnknownDevice> {
    let name = name.trim().to_ascii_uppercase();
    let device = device_named(device)?;
    if name.is_empty() {
        return Ok(Some(if device == 2 { NO_BUTTON } else { NO_KEY }));
    }
    match device {
        0 => Ok(Some(match name.as_str() {
            "MOUSE_LEFT" => 1,
            "MOUSE_RIGHT" => 2,
            "MOUSE_MIDDLE" => 4,
            "MOUSE_EXTRABTN1" => 5,
            "MOUSE_EXTRABTN2" => 6,
            _ => return Ok(None),
        })),
        3 => Ok(match name.as_str() {
            "IOM_WHEEL_UP" | "WHEELUP" => Some(WHEEL_UP),
            "IOM_WHEEL_DOWN" | "WHEELDOWN" => Some(WHEEL_DOWN),
            _ => None,
        }),
        2 => Ok(pad(&name).map(|rank| PAD + rank)),
        _ => Ok(code(&name)),
    }
}

/// Le nom d'une touche, tel que `RegisterKeyMapping` le prend ; `None` : elle n'en a pas ici.
pub fn name(key: u16) -> Option<String> {
    const MOUSE: [&str; 5] = ["MOUSE_LEFT", "MOUSE_RIGHT", "MOUSE_MIDDLE", "MOUSE_EXTRABTN1", "MOUSE_EXTRABTN2"];
    const PADS: [&str; 16] = ["MENU", "VIEW", "A", "B", "X", "Y", "DPAD_UP", "DPAD_DOWN", "DPAD_LEFT", "DPAD_RIGHT", "LB", "RB", "LS", "RS", "LT", "RT"];
    const KEYS: [&str; 39] = [
        "BACK", "TAB", "RETURN", "PAUSE", "CAPITAL", "ESCAPE", "SPACE", "PAGEUP", "PAGEDOWN", "END", "HOME", "LEFT", "UP", "RIGHT", "DOWN", "INSERT", "DELETE", "MULTIPLY", "ADD", "SUBTRACT", "DECIMAL",
        "DIVIDE", "LSHIFT", "RSHIFT", "LCONTROL", "RCONTROL", "LMENU", "RMENU", "SEMICOLON", "EQUALS", "COMMA", "MINUS", "PERIOD", "SLASH", "GRAVE", "LBRACKET", "BACKSLASH", "RBRACKET", "APOSTROPHE",
    ];
    let (on, names): (&str, &[&str]) = match (device(key), key) {
        (0, _) => ("mouse_button", &MOUSE),
        (2, _) => ("pad_digitalbutton", &PADS),
        (3, _) => ("mouse_wheel", &["IOM_WHEEL_UP", "IOM_WHEEL_DOWN"]),
        (_, 0x30..=0x39 | 0x41..=0x5A) => return u8::try_from(key).ok().map(|c| char::from(c).to_string()),
        (_, 0x60..=0x69) => return Some(format!("NUMPAD{}", key - 0x60)),
        (_, 0x70..=0x87) => return Some(format!("F{}", key - 0x6F)),
        _ => ("keyboard", &KEYS),
    };
    names.iter().find(|n| code_on(on, n) == Ok(Some(key))).map(|n| (*n).to_owned())
}

/// L'appareil d'un code : la souris, le clavier, la manette, la molette.
pub fn device(code: u16) -> u8 {
    match code {
        1 | 2 | 4..=6 => 0,
        WHEEL_UP | WHEEL_DOWN => 3,
        PAD.. => 2,
        _ => 1,
    }
}

/// Le rang d'un bouton : sa place, ou son nom (`A`, `LB`, `START`).
fn pad(name: &str) -> Option<u16> {
    Some(match name.strip_suffix("_INDEX").unwrap_or(name) {
        "START" | "MENU" => 0,
        "SELECT" | "VIEW" => 1,
        "RDOWN" | "A" => 2,
        "RRIGHT" | "B" => 3,
        "RLEFT" | "X" => 4,
        "RUP" | "Y" => 5,
        "LUP" | "DPAD_UP" => 6,
        "LDOWN" | "DPAD_DOWN" => 7,
        "LLEFT" | "DPAD_LEFT" => 8,
        "LRIGHT" | "DPAD_RIGHT" => 9,
        "L1" | "LB" => 10,
        "R1" | "RB" => 11,
        "L3" | "LS" => 12,
        "R3" | "RS" => 13,
        "L2" | "LT" => 16,
        "R2" | "RT" => 17,
        _ => return None,
    })
}

/// Le nom d'un bouton de la manette, en lettres : le menu du jeu n'a pas les flèches dans sa police.
pub fn pad_name(code: u16) -> Option<&'static str> {
    Some(match pad_label(code)? {
        "▲" => "UP",
        "▼" => "DOWN",
        "◀" => "LEFT",
        "▶" => "RIGHT",
        other => other,
    })
}

/// Ce qui est écrit sur un bouton de la manette ; `None` : ce n'en est pas un.
pub fn pad_label(code: u16) -> Option<&'static str> {
    Some(match code.checked_sub(PAD)? {
        0 => "Menu",
        1 => "View",
        2 => "A",
        3 => "B",
        4 => "X",
        5 => "Y",
        6 => "▲",
        7 => "▼",
        8 => "◀",
        9 => "▶",
        10 => "LB",
        11 => "RB",
        12 => "LS",
        13 => "RS",
        16 => "LT",
        17 => "RT",
        _ => return None,
    })
}

/// Le code de touche Windows (« virtual-key ») d'un nom de touche, sans égard à la casse. Les touches de
/// modification ont un côté (`LSHIFT`, `RCONTROL`, `LMENU` pour Alt) : le jeu transmet ce côté.
pub fn code(name: &str) -> Option<u16> {
    let n = name.trim().to_ascii_uppercase();
    let b = n.as_bytes();
    if b.len() == 1 && (b[0].is_ascii_uppercase() || b[0].is_ascii_digit()) {
        return Some(u16::from(b[0]));
    }
    if let Some(rank) = n.strip_prefix('F').and_then(|r| r.parse::<u16>().ok()).filter(|r| (1..=24).contains(r)) {
        return Some(0x6F + rank);
    }
    if let Some(digit) = n.strip_prefix("NUMPAD").and_then(|r| r.parse::<u16>().ok()).filter(|r| *r <= 9) {
        return Some(0x60 + digit);
    }
    Some(match n.as_str() {
        "BACK" | "BACKSPACE" => 0x08,
        "TAB" => 0x09,
        "RETURN" | "ENTER" => 0x0D,
        "PAUSE" => 0x13,
        "CAPITAL" | "CAPSLOCK" => 0x14,
        "ESCAPE" => 0x1B,
        "SPACE" => 0x20,
        "PAGEUP" | "PRIOR" => 0x21,
        "PAGEDOWN" | "NEXT" => 0x22,
        "END" => 0x23,
        "HOME" => 0x24,
        "LEFT" => 0x25,
        "UP" => 0x26,
        "RIGHT" => 0x27,
        "DOWN" => 0x28,
        "INSERT" => 0x2D,
        "DELETE" => 0x2E,
        "MULTIPLY" => 0x6A,
        "ADD" => 0x6B,
        "SUBTRACT" => 0x6D,
        "DECIMAL" => 0x6E,
        "DIVIDE" => 0x6F,
        "LSHIFT" => 0xA0,
        "RSHIFT" => 0xA1,
        "LCONTROL" => 0xA2,
        "RCONTROL" => 0xA3,
        "LMENU" => 0xA4,
        "RMENU" => 0xA5,
        "SEMICOLON" => 0xBA,
        "EQUALS" | "PLUS" => 0xBB,
        "COMMA" => 0xBC,
        "MINUS" => 0xBD,
        "PERIOD" => 0xBE,
        "SLASH" => 0xBF,
        "GRAVE" => 0xC0,
        "LBRACKET" => 0xDB,
        "BACKSLASH" => 0xDC,
        "RBRACKET" => 0xDD,
        "APOSTROPHE" => 0xDE,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{NO_BUTTON, NO_KEY, PAD, WHEEL_UP, code, code_on, device, device_named, is_none, name};

    /// Une touche vide reste une ligne de son appareil ; rien ne la presse, et elle n'a pas de nom.
    #[test]
    fn an_empty_key_is_left_to_the_player() {
        assert_eq!([code_on("keyboard", " "), code_on("mouse_button", ""), code_on("pad_digitalbutton", "")], [Ok(Some(NO_KEY)), Ok(Some(NO_KEY)), Ok(Some(NO_BUTTON))]);
        assert_eq!((device(NO_KEY), device(NO_BUTTON), name(NO_KEY), name(NO_BUTTON)), (1, 2, None, None));
        assert!(code_on("volant", "").is_err() && is_none(NO_KEY) && is_none(NO_BUTTON) && !is_none(0x45) && !is_none(PAD));
    }

    /// Ce que rend `GetKeyMappingKey` se redonne à `RegisterKeyMapping`.
    #[test]
    fn a_key_gives_back_its_own_name() {
        let devices = ["mouse_button", "keyboard", "pad_digitalbutton", "mouse_wheel"];
        let named: Vec<(u16, String)> = (0..PAD + 32).filter_map(|key| Some((key, name(key)?))).collect();
        for (key, name) in &named {
            assert_eq!(code_on(devices[usize::from(device(*key))], name), Ok(Some(*key)), "{name}");
        }
        assert_eq!(named.len(), 5 + 2 + 16 + 10 + 26 + 10 + 24 + 39);
        assert_eq!((name(0x0D), name(PAD + 10), name(0x5B)), (Some("RETURN".into()), Some("LB".into()), None), "la touche Windows n'a pas de nom ici");
        assert!(devices.iter().enumerate().all(|(n, d)| device_named(d) == Ok(n as u8)) && device_named("volant").is_err());
    }

    #[test]
    fn the_pad_and_the_mouse_have_their_names() {
        assert_eq!(code_on("keyboard", "f6"), Ok(Some(0x75)));
        assert_eq!(code_on("PAD_DIGITALBUTTON", "LUP_INDEX"), Ok(Some(PAD + 6)));
        assert_eq!(code_on("pad", "dpad_up"), Ok(Some(PAD + 6)));
        assert_eq!(code_on("PAD_ANALOGBUTTON", "R2_INDEX"), Ok(Some(PAD + 17)));
        assert_eq!(code_on("MOUSE_BUTTON", "MOUSE_EXTRABTN1"), Ok(Some(5)));
        assert_eq!((code_on("pad", "F6"), code_on("mouse_wheel", "IOM_WHEEL_UP")), (Ok(None), Ok(Some(WHEEL_UP))));
    }

    #[test]
    fn key_names() {
        assert_eq!(code("F6"), Some(0x75));
        assert_eq!(code("f1"), Some(0x70));
        assert_eq!(code("F24"), Some(0x87));
        assert_eq!(code("F25"), None);
        assert_eq!(code("E"), Some(0x45));
        assert_eq!(code("7"), Some(0x37));
        assert_eq!(code("NUMPAD5"), Some(0x65));
        assert_eq!(code("LMENU"), Some(0xA4));
        assert_eq!(code("RCONTROL"), Some(0xA3));
        assert_eq!(code("Grave"), Some(0xC0));
        assert_eq!(code("MOUSE_LEFT"), None);
    }
}
