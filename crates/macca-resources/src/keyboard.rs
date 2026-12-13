//! Les noms des touches du clavier de `RegisterKeyMapping` (`F6`,
//! `E`, `LMENU`, `NUMPAD5`…), et leur code de touche Windows (le jeu transmet les touches par ce code).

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
    use super::code;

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
