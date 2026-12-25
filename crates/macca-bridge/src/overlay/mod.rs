//! Ce que le pont dessine dans l'image du jeu (sa console F8) et ce qu'il prend du clavier et de la souris. Le moteur
//! prête le service (`BridgeHost` version 2) ; tout le reste est ici.

pub mod canvas;
pub mod console;
pub mod gamepad;
pub mod key_page;
pub mod loadscreen;
pub mod pages;
pub mod tools;
mod pace;
mod picture;

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

use crate::host_api::{self, Input};

/// Ce que tient le joueur et que les ressources ont vu s'enfoncer. Le relâché suit cet appui, et seulement lui, même si la console ou une page s'est ouverte entre-temps, ou si le joueur est passé à une autre
/// fenêtre : sinon « +commande » ne finirait jamais, et un micro resterait ouvert.
struct Held {
    /// Les touches et les boutons, un bit par code.
    given: [AtomicU64; 5],
    /// Le jeu était devant au dernier appui. Un essai joue derrière les autres fenêtres, et garde ce qu'il tient.
    front: AtomicBool,
}

static HELD: Held = Held::new();

impl Held {
    const fn new() -> Held {
        Held { given: [const { AtomicU64::new(0) }; 5], front: AtomicBool::new(false) }
    }

    fn press(&self, code: u32, front: bool) {
        if let Some(word) = self.given.get(code as usize / 64) {
            word.fetch_or(1 << (code % 64), Relaxed);
        }
        self.front.store(front, Relaxed);
    }

    /// Vrai si les ressources en avaient vu l'appui.
    fn release(&self, code: u32) -> bool {
        let bit = 1u64 << (code % 64);
        self.given.get(code as usize / 64).is_some_and(|w| w.fetch_and(!bit, Relaxed) & bit != 0)
    }

    /// Ce qui est à relâcher quand le jeu n'est plus devant ; `front` ne se demande que s'il tient quelque chose.
    fn left_behind(&self, front: impl FnOnce() -> bool) -> Vec<u32> {
        if self.given.iter().all(|w| w.load(Relaxed) == 0) || !self.front.load(Relaxed) || front() {
            return Vec::new();
        }
        let held = |code: &u32| self.given[*code as usize / 64].load(Relaxed) >> (code % 64) & 1 != 0;
        (1..64 * self.given.len() as u32).filter(held).collect()
    }
}

/// Un appui, donné aux ressources ; retenu après, pour qu'un relâché ne passe jamais devant lui.
fn press(code: u32) {
    macca_resources::key(code as u16, true);
    HELD.press(code, pages::in_front());
}

fn release(code: u32) {
    if HELD.release(code) {
        macca_resources::key(code as u16, false);
    }
}

/// À chaque image : une autre fenêtre est passée devant, le vrai relâché ira à elle.
pub fn frame() {
    HELD.left_behind(pages::in_front).into_iter().for_each(release);
}

/// Le moteur passe les entrées et pose les images : la console démarre (son fil, les entrées de la fenêtre du jeu).
pub fn start() {
    if let Err(e) = std::thread::Builder::new().name("macca-bridge-console".into()).spawn(console::thread) {
        tracing::warn!(target: "macca_bridge", "console F8 : fil non lancé : {e}");
        return;
    }
    host_api::set_input_handler(on_input);
    tracing::info!(target: "macca_bridge", "console F8 : prête dans l'image du jeu");
}

/// Ce que le pont prend du clavier et de la souris : tout quand la console est ouverte ; sinon ce que la page qui a
/// le focus demande (`SetNuiFocus`), le clavier restant au jeu si elle le laisse (`SetNuiFocusKeepInput`).
pub fn refresh_input() {
    if console::is_open() {
        let cursor = if console::on_edge() { host_api::CURSOR_RESIZE } else { host_api::CURSOR_ARROW };
        host_api::take_input(true, true, cursor);
        host_api::keep_keys([0; 4]);
        return;
    }
    // Le menu Paramètres attend une touche : rien ne va au jeu.
    if key_page::waiting() {
        host_api::take_input(true, false, host_api::CURSOR_ARROW);
        return;
    }
    let (keyboard, mouse, keep) = pages::current();
    host_api::take_input(keyboard && !keep, mouse, pages::cursor());
    host_api::keep_keys(pages::kept_keys());
}

extern "C" fn on_input(e: *const Input) -> bool {
    if e.is_null() {
        return false;
    }
    // SAFETY: le moteur donne une entrée valide pendant l'appel.
    let e = unsafe { *e };
    std::panic::catch_unwind(|| handle(e)).unwrap_or(false)
}

fn handle(e: Input) -> bool {
    use crate::host_api::{BUTTON_DOWN, BUTTON_UP, CHAR, CTRL, DEVICE_DOWN, DEVICE_UP, KEY_DOWN, KEY_UP, MOUSE_MOVE, REPEAT, WHEEL};
    let repeat = e.flags & REPEAT != 0;
    if e.kind == KEY_UP || e.kind == DEVICE_UP {
        release(e.code);
    }
    if !console::is_open() && key_page::input(&e) {
        refresh_input();
        return true;
    }
    // La manette et la souris, pour les raccourcis des ressources seulement : le jeu les a aussi. Console ouverte ou page qui a le focus,
    // un appui ne part pas.
    if e.kind == DEVICE_DOWN || e.kind == DEVICE_UP {
        if let Some(rank) = e.code.checked_sub(macca_resources::keyboard::PAD.into()) {
            gamepad::button(rank, e.kind == DEVICE_DOWN);
        }
        // La saisie d'un texte : les boutons de la manette choisissent ses touches.
        if !console::is_open() && pages::pad(e.code, e.kind == DEVICE_DOWN) {
            return true;
        }
        if e.kind == DEVICE_DOWN && !(console::is_open() || pages::focused()) {
            press(e.code);
        }
        return false;
    }
    loadscreen::input(e.kind);
    if e.kind == KEY_DOWN && e.code == u32::from(console::VK_F8) {
        if !repeat {
            console::toggle();
        }
        return true;
    }
    if console::is_open() {
        let (_, height) = host_api::picture_size();
        return match e.kind {
            KEY_DOWN => console::key(e.code as u16, e.flags & CTRL != 0),
            CHAR => console::character(e.code),
            WHEEL => console::wheel(e.dy),
            BUTTON_DOWN if e.code == 0 => console::mouse(console::Mouse::Down, e.x, e.y, height),
            MOUSE_MOVE => console::mouse(console::Mouse::Move, e.x, e.y, height),
            BUTTON_UP if e.code == 0 => console::mouse(console::Mouse::Up, e.x, e.y, height),
            _ => true,
        };
    }
    // F9 : un repère de l'écoute des gestes (essai), pris au jeu seulement quand elle tourne.
    if e.kind == KEY_DOWN && e.code == u32::from(crate::game::watch::VK_F9) && crate::game::watch::active() {
        if !repeat {
            crate::game::watch::mark();
        }
        return true;
    }
    if pages::input(&e) {
        return true;
    }
    // Les raccourcis des ressources (RegisterKeyMapping) : le premier appui, et plus haut le relâché ; le jeu a aussi la touche.
    if pages::key_kept(e.code as u16) {
        return false;
    }
    match e.kind {
        KEY_DOWN if !repeat => press(e.code),
        // Un cran : un appui et son relâché. Le jeu a aussi la molette.
        WHEEL if e.dy != 0 => {
            let code = if e.dy > 0 { macca_resources::keyboard::WHEEL_UP } else { macca_resources::keyboard::WHEEL_DOWN };
            macca_resources::key(code, true);
            macca_resources::key(code, false);
        }
        _ => {}
    }
    false
}

#[cfg(test)]
mod tests {
    use super::Held;

    const N: u32 = 0x4E;
    const PAD_RT: u32 = macca_resources::keyboard::PAD as u32 + 17;

    #[test]
    fn a_release_follows_its_press_and_only_once() {
        let h = Held::new();
        assert!(!h.release(N), "tapée dans une page : les ressources n'ont pas vu l'appui");
        h.press(N, true);
        h.press(PAD_RT, true);
        assert_eq!([h.release(N + 64), h.release(N), h.release(N), h.release(PAD_RT)], [false, true, false, true]);
        h.press(99_999, true);
        assert_eq!([h.release(99_999), h.release(0)], [false, false], "pas une touche");
    }

    /// Alt+Tab pendant qu'il parle : le micro se ferme, même si le relâché est parti à une autre fenêtre.
    #[test]
    fn what_he_holds_is_released_when_another_window_comes_in_front() {
        let h = Held::new();
        assert!(h.left_behind(|| unreachable!("rien de tenu : Windows n'est même pas interrogé")).is_empty());
        h.press(N, true);
        h.press(PAD_RT, true);
        assert!(h.left_behind(|| true).is_empty(), "le jeu est devant");
        assert_eq!(h.left_behind(|| false), [N, PAD_RT]);
        for code in h.left_behind(|| false) {
            assert!(h.release(code));
        }
        assert!(h.left_behind(|| unreachable!()).is_empty());
        // Un essai tape dans un jeu qui n'est jamais devant.
        h.press(N, false);
        assert!(h.left_behind(|| unreachable!()).is_empty());
    }
}
