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

use crate::host_api::{self, Input};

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
    if !console::is_open() && key_page::input(&e) {
        refresh_input();
        return true;
    }
    // La manette et la souris, pour les raccourcis des ressources seulement : le jeu les a aussi. Console ouverte ou page qui a le focus,
    // un appui ne part pas ; un relâché, toujours : « -commande » suit « +commande ».
    if e.kind == DEVICE_DOWN || e.kind == DEVICE_UP {
        if let Some(rank) = e.code.checked_sub(macca_resources::keyboard::PAD.into()) {
            gamepad::button(rank, e.kind == DEVICE_DOWN);
        }
        // La saisie d'un texte : les boutons de la manette choisissent ses touches.
        if !console::is_open() && pages::pad(e.code, e.kind == DEVICE_DOWN) {
            return true;
        }
        if e.kind == DEVICE_UP || !(console::is_open() || pages::focused()) {
            macca_resources::key(e.code as u16, e.kind == DEVICE_DOWN);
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
    // Les raccourcis des ressources (RegisterKeyMapping) : le premier appui et le relâché ; le jeu a aussi la touche.
    if pages::key_kept(e.code as u16) {
        return false;
    }
    match e.kind {
        KEY_DOWN if !repeat => macca_resources::key(e.code as u16, true),
        KEY_UP => macca_resources::key(e.code as u16, false),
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
