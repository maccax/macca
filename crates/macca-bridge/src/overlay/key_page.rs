//! Les touches des serveurs dans le menu Paramètres du jeu : l'onglet et ses lignes ([`crate::game::settings_keys`] les y pose), et la touche attendue quand le joueur
//! en valide une. Son choix part à la couche des ressources, qui le garde pour ce serveur.

use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use macca_locales::{format, text};
use macca_resources::keyboard::{self, PAD, WHEEL_DOWN, WHEEL_UP};
use macca_resources::keys::KeyLine;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyNameTextW, MAPVK_VK_TO_VSC_EX, MapVirtualKeyW};

use crate::game::settings_keys as menu;
use crate::host_api::{BUTTON_DOWN, DEVICE_DOWN, Input, KEY_DOWN, REPEAT, WHEEL};

const ESCAPE: u16 = 0x1B;
const DELETE: u16 = 0x2E;
/// Sans touche après ce temps, la ligne reste comme elle était.
const PATIENCE: Duration = Duration::from_secs(10);

struct Page {
    lines: Vec<KeyLine>,
    /// La ligne qui attend sa touche, et depuis quand.
    waiting: Option<(usize, Instant)>,
}

static PAGE: Mutex<Page> = Mutex::new(Page { lines: Vec::new(), waiting: None });

fn page() -> MutexGuard<'static, Page> {
    PAGE.lock().unwrap_or_else(|e| e.into_inner())
}

/// La couche dit toutes les touches des ressources : la page du menu se refait, et les lignes déjà à l'écran changent.
pub fn update(lines: Vec<KeyLine>) {
    let mut p = page();
    let same = p.lines.len() == lines.len() && p.lines.iter().zip(&lines).all(|(a, b)| (&a.command, a.device, &a.resource) == (&b.command, b.device, &b.resource));
    p.lines = lines;
    if !same {
        p.waiting = None;
    }
    let (mut all, mut owner) = (String::new(), None);
    for i in order(&p.lines) {
        let l = &p.lines[i];
        if owner != Some(&l.resource) {
            all += &std::format!("# {}\n", l.resource);
            owner = Some(&l.resource);
        }
        all += &std::format!("{i} {}\n", shown(&p.lines, i));
    }
    menu::publish(text("macca.keys.title"), &all);
    for i in 0..p.lines.len() {
        menu::rename(i as u64, &shown(&p.lines, i));
    }
}

/// Celles de Macca d'abord (le vocal), puis un groupe par ressource, par ordre alphabétique ; dedans, l'ordre du créateur. Les commandes de Macca ont plusieurs mots : aucune ressource ne peut en
/// déclarer une pareille.
fn order(lines: &[KeyLine]) -> Vec<usize> {
    let mut all: Vec<usize> = (0..lines.len()).collect();
    all.sort_by_key(|&i| (!lines[i].command.starts_with("macca "), lines[i].resource.to_lowercase(), i));
    all
}

/// « Ouvrir le coffre : F6 », avec celle du créateur si le joueur l'a changée, et qui d'autre a la même.
fn shown(lines: &[KeyLine], i: usize) -> String {
    let l = &lines[i];
    let mut out = format("macca.keys.line", &[&l.label, &name(l.code)]);
    if l.code != l.default {
        out += &format("macca.keys.default", &[&name(l.default)]);
    }
    if let Some(other) = lines.iter().enumerate().find(|(k, o)| *k != i && o.code == l.code && o.command != l.command && !keyboard::is_none(o.code)) {
        out += &format("macca.keys.shared", &[&other.1.label]);
    }
    out
}

/// Le nom d'une touche : au clavier, celui de Windows pour le clavier du joueur.
pub fn name(code: u16) -> String {
    if keyboard::is_none(code) {
        return text("macca.keys.none").to_owned();
    }
    if let Some(button) = keyboard::pad_name(code) {
        return match button {
            "UP" | "DOWN" | "LEFT" | "RIGHT" => text(&std::format!("macca.keys.pad_{}", button.to_lowercase())).to_owned(),
            other => other.to_owned(),
        };
    }
    let mouse = match code {
        1 => "mouse_left",
        2 => "mouse_right",
        4 => "mouse_middle",
        5 => "mouse_4",
        6 => "mouse_5",
        WHEEL_UP => "wheel_up",
        WHEEL_DOWN => "wheel_down",
        _ => "",
    };
    if !mouse.is_empty() {
        return text(&std::format!("macca.keys.{mouse}")).to_owned();
    }
    // SAFETY : la première ne lit que ses nombres ; la seconde écrit au plus la taille donnée.
    let (read, buffer) = unsafe {
        let scan = MapVirtualKeyW(u32::from(code), MAPVK_VK_TO_VSC_EX);
        // Les touches doublées (flèches, Suppr, Ctrl droit…) : un préfixe E0, ou un numéro que Windows partage avec le pavé numérique.
        let extended = scan & 0xFF00 == 0xE000 || matches!(code, 0x21..=0x28 | 0x2D | 0x2E | 0x6F | 0xA3 | 0xA5);
        let mut buffer = [0u16; 48];
        let read = GetKeyNameTextW(((scan & 0xFF) << 16 | u32::from(extended) << 24) as i32, buffer.as_mut_ptr(), buffer.len() as i32);
        (read.max(0) as usize, buffer)
    };
    if read == 0 { std::format!("0x{code:02X}") } else { String::from_utf16_lossy(&buffer[..read]) }
}

/// Une fois par image : la ligne que le joueur vient de valider attend sa touche.
pub fn frame() {
    let picked = menu::chosen();
    let mut p = page();
    if let Some((i, since)) = p.waiting {
        if since.elapsed() > PATIENCE {
            finish(&mut p, i);
        }
        return;
    }
    if let Some(i) = picked.map(|i| i as usize).filter(|&i| i < p.lines.len()) {
        let key = if p.lines[i].code >= PAD { "macca.keys.press_button" } else { "macca.keys.press_key" };
        menu::rename(i as u64, &format(key, &[&p.lines[i].label]));
        p.waiting = Some((i, Instant::now()));
    }
}

pub fn waiting() -> bool {
    page().waiting.is_some()
}

fn finish(p: &mut Page, i: usize) {
    p.waiting = None;
    menu::rename(i as u64, &shown(&p.lines, i));
}

/// Pendant l'attente, tout ce que fait le joueur est pour nous. Vrai : le jeu ne l'a pas.
pub fn input(e: &Input) -> bool {
    let mut p = page();
    let Some((i, _)) = p.waiting else { return false };
    let pad_line = p.lines[i].default >= PAD;
    let code = match e.kind {
        KEY_DOWN if e.flags & REPEAT == 0 => e.code as u16,
        DEVICE_DOWN => e.code as u16,
        BUTTON_DOWN => return true,
        WHEEL if e.dy != 0 => if e.dy > 0 { WHEEL_UP } else { WHEEL_DOWN },
        _ => return true,
    };
    match code {
        ESCAPE => finish(&mut p, i),
        DELETE => {
            let l = &p.lines[i];
            macca_resources::rebind(&l.command, l.device, None);
            finish(&mut p, i);
        }
        // Un bouton de manette pour une ligne de manette, le reste pour les autres.
        _ if (code >= PAD) == pad_line => {
            let l = &p.lines[i];
            macca_resources::rebind(&l.command, l.device, Some(code).filter(|c| *c != l.default));
            finish(&mut p, i);
        }
        _ => {}
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(command: &str, default: u16, code: u16) -> KeyLine {
        KeyLine { resource: "garage".into(), command: command.into(), label: command.to_uppercase(), device: keyboard::device(default), default, code }
    }

    #[test]
    fn a_line_says_its_key_the_old_one_and_who_shares_it() {
        macca_locales::initialize(None);
        let all = [line("coffre", 0x75, 0x76), line("capot", 0x76, 0x76), line("klaxon", PAD + 2, PAD + 2)];
        let first = shown(&all, 0);
        assert!(first.contains("COFFRE") && first.contains("F7") && first.contains("F6") && first.contains("CAPOT"), "{first}");
        assert_eq!(shown(&all, 2), format("macca.keys.line", &[&"KLAXON", &"A"]));
        assert!(!name(0x25).is_empty() && name(0x25) != name(0x64), "la flèche n'est pas le 4 du pavé");
        // Deux lignes vides ne partagent rien.
        let empty = [line("parler", keyboard::NO_BUTTON, keyboard::NO_BUTTON), line("radio", keyboard::NO_BUTTON, keyboard::NO_BUTTON)];
        assert_eq!(shown(&empty, 0), format("macca.keys.line", &[&"PARLER", &text("macca.keys.none")]));
    }

    #[test]
    fn the_keys_of_macca_come_first() {
        let of = |resource: &str, command: &str| KeyLine { resource: resource.into(), ..line(command, 0x75, 0x75) };
        let all = [of("police", "b"), of("Macca", "macca voice talk"), of("garage", "c"), of("Garage", "a"), of("Macca", "macca voice radio")];
        assert_eq!(order(&all), [1, 4, 2, 3, 0]);
    }
}
