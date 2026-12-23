//! Le point d'entrée de `macca-bridge.dll`, appelé par un moteur qui charge le pont (`MACCA_BRIDGE`) avant
//! que le jeu ne tourne. Le moteur prête son image, son accroche par image et l'arrivée dans le monde ; en version 2,
//! deux images posées sur la sienne et le clavier et la souris de sa fenêtre ; en version 3, les densités de la population ;
//! en version 4, la forme de pointeur « aucun » (CURSOR_NONE) ; en version 5, une image MNUI plus petite, qu'il étire ; en version 6,
//! les boutons de la manette et de la souris ; en version 9, ses sticks et ses gâchettes.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicPtr, Ordering};

/// Ce que le moteur prête au pont ; la même forme chez lui (`docs/contracts/bridge-host.md`). Les champs de la
/// version 2 ne se lisent que si `version` le dit.
#[repr(C)]
pub struct BridgeHost {
    pub version: u32,
    pub image_base: usize,
    pub image_size: usize,
    /// Fait la fonction donnée à chaque image, sur le fil principal du jeu ; nul : le pont pose sa propre accroche.
    pub on_frame: Option<extern "C" fn(extern "C" fn())>,
    /// La première image du monde est passée ; nul : le pont le voit à la place du joueur.
    pub world_ready: Option<extern "C" fn() -> bool>,
    /// À la fin du jeu : la première fonction dès qu'elle commence, la seconde avant la suspension.
    pub on_end: extern "C" fn(extern "C" fn(), extern "C" fn()),
    /// Ferme le jeu comme par sa fenêtre.
    pub quit_game: extern "C" fn(),
    // Version 2.
    /// Pose (ou retire, pointeur nul) une image MNUI de `len` octets : 0 sous les panneaux du moteur, 1 par-dessus tout.
    pub image: extern "C" fn(u32, *const u8, usize),
    pub on_input: extern "C" fn(extern "C" fn(*const Input) -> bool),
    /// Ce que le pont prend : le clavier, la souris, et la forme du pointeur.
    pub take_input: extern "C" fn(bool, bool, u8),
    /// Les touches que le jeu ne reçoit plus (256 bits).
    pub keep_keys: extern "C" fn(*const u64),
    /// La taille de l'image présentée : la largeur dans les 32 bits hauts.
    pub picture_size: extern "C" fn() -> u64,
    pub game_window: extern "C" fn() -> isize,
    /// Le jeu est à son écran d'accueil.
    pub home_screen: extern "C" fn() -> bool,
    // Version 3.
    /// Les densités du serveur : passants et scénarios, circulation, garées (de 0 à 1,5) ; elles passent devant F1.
    pub population: extern "C" fn(f32, f32, f32),
    /// Version 7 : les formes des scripts dans le monde, trois sommets par triangle, jusqu'au prochain appel.
    pub world_shapes: extern "C" fn(*const WorldVertex, usize),
    /// Version 9 : écrit six nombres, les sticks de la manette (gauche puis droit, x puis y, de -1 à 1, le haut positif) et ses gâchettes (de 0 à 1).
    pub pad_axes: extern "C" fn(*mut [f32; 6]),
}

/// Un sommet d'une forme : sa place dans le monde, sa couleur (rouge, vert, bleu, opacité).
pub type WorldVertex = macca_resources::host::ShapeVertex;

/// Une entrée de la fenêtre du jeu ; la même forme chez le moteur.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub kind: u32,
    /// La touche (code Windows avec son côté), le caractère, ou le bouton (0 gauche, 1 milieu, 2 droit).
    pub code: u32,
    pub native: i64,
    /// En points de l'image.
    pub x: i32,
    pub y: i32,
    /// La molette, 120 par cran.
    pub dx: i32,
    pub dy: i32,
    pub flags: u32,
}

pub const KEY_DOWN: u32 = 1;
pub const KEY_UP: u32 = 2;
pub const CHAR: u32 = 3;
pub const MOUSE_MOVE: u32 = 4;
pub const BUTTON_DOWN: u32 = 5;
pub const BUTTON_UP: u32 = 6;
pub const WHEEL: u32 = 7;
/// Un bouton de la manette ou de la souris, appuyé ou relâché (moteur de version 6) ; `code` : celui de `macca_resources::keyboard`.
pub const DEVICE_DOWN: u32 = 8;
pub const DEVICE_UP: u32 = 9;
pub const SHIFT: u32 = 1;
pub const CTRL: u32 = 2;
pub const ALT: u32 = 4;
pub const SYSTEM: u32 = 8;
pub const REPEAT: u32 = 16;
pub const CURSOR_ARROW: u8 = 0;
pub const CURSOR_HAND: u8 = 1;
pub const CURSOR_TEXT: u8 = 2;
pub const CURSOR_RESIZE: u8 = 3;
/// Aucun pointeur, avec un moteur de version 4 (un moteur d'avant le ramènerait au redimensionnement).
pub const CURSOR_NONE: u8 = 4;
/// Les deux images : sous les panneaux du moteur (les pages), par-dessus tout (la console).
pub const UNDER: u32 = 0;
pub const OVER: u32 = 1;

/// Les versions du moteur que le pont connaît.
const VERSIONS: std::ops::RangeInclusive<u32> = 1..=9;

static HOST: AtomicPtr<BridgeHost> = AtomicPtr::new(std::ptr::null_mut());
static WORLD_READY: OnceLock<Option<extern "C" fn() -> bool>> = OnceLock::new();

fn host() -> Option<&'static BridgeHost> {
    // SAFETY: le moteur garde son BridgeHost tant que le processus vit (la promesse de `macca_bridge_start`).
    unsafe { HOST.load(Ordering::Acquire).as_ref() }
}

/// La version du contrat que parle le moteur (0 sans moteur).
pub fn version() -> u32 {
    host().map_or(0, |h| h.version)
}

/// Le moteur en version 2 ou plus.
fn host_v2() -> Option<&'static BridgeHost> {
    host().filter(|h| h.version >= 2)
}

/// La plus haute version du moteur que lit ce pont : un moteur récent la demande avant de démarrer un pont (un pont d'avant
/// refuserait une version qu'il ne connaît pas).
#[unsafe(no_mangle)]
pub extern "C" fn macca_bridge_host_versions() -> u32 {
    *VERSIONS.end()
}

/// Les densités de la population, posées par les accroches du moteur ; faux sans moteur de version 3.
pub fn population(peds: f32, traffic: f32, parked: f32) -> bool {
    let Some(h) = host().filter(|h| h.version >= 3) else { return false };
    (h.population)(peds, traffic, parked);
    true
}

/// Les formes des scripts à dessiner dans le monde ; faux sans moteur de version 7.
pub fn world_shapes(vertices: &[WorldVertex]) -> bool {
    let Some(h) = host().filter(|h| h.version >= 7) else { return false };
    (h.world_shapes)(vertices.as_ptr(), vertices.len());
    true
}

/// Les sticks et les gâchettes de la manette, quelle qu'elle soit ; `None` sans moteur de version 9.
pub fn pad_axes() -> Option<[f32; 6]> {
    let h = host().filter(|h| h.version >= 9)?;
    let mut axes = [0.0; 6];
    (h.pad_axes)(&mut axes);
    Some(axes)
}

/// Le monde est-il là, selon le moteur, sinon selon la place du joueur (sur un fil de script) ? Faux sans moteur.
pub fn world_ready() -> bool {
    let placed = || crate::game::player_ped().and_then(crate::game::coords).is_some_and(|p| p != [0.0; 3]);
    WORLD_READY.get().is_some_and(|asked| asked.map_or_else(placed, |f| f()))
}

/// Ferme le jeu comme par sa fenêtre ; sans moteur, rien.
pub fn quit_game() {
    if let Some(h) = host() {
        (h.quit_game)();
    }
}

/// Le moteur sait-il poser nos images et nous passer les entrées ?
pub fn draws() -> bool {
    host_v2().is_some()
}

pub fn image(slot: u32, memory: Option<(*const u8, usize)>) {
    if let Some(h) = host_v2() {
        let (address, len) = memory.unwrap_or((std::ptr::null(), 0));
        (h.image)(slot, address, len);
    }
}

pub fn set_input_handler(f: extern "C" fn(*const Input) -> bool) {
    if let Some(h) = host_v2() {
        (h.on_input)(f);
    }
}

pub fn take_input(keyboard: bool, mouse: bool, cursor: u8) {
    if let Some(h) = host_v2() {
        (h.take_input)(keyboard, mouse, cursor);
    }
}

pub fn keep_keys(mask: [u64; 4]) {
    if let Some(h) = host_v2() {
        (h.keep_keys)(mask.as_ptr());
    }
}

/// La taille de l'image présentée ; (0, 0) avant la première, ou sans moteur de version 2.
pub fn picture_size() -> (u32, u32) {
    host_v2().map_or((0, 0), |h| {
        let s = (h.picture_size)();
        ((s >> 32) as u32, s as u32)
    })
}

pub fn game_window() -> isize {
    host_v2().map_or(0, |h| (h.game_window)())
}

/// Le jeu est-il à son écran d'accueil ? Avec un moteur de version 1 : le monde.
pub fn home_screen() -> bool {
    match host_v2() {
        Some(h) => (h.home_screen)(),
        None => world_ready(),
    }
}

extern "C" fn end_requested() {
    let _ = std::panic::catch_unwind(crate::multiplayer::end_requested);
    crate::journal::flush();
}

extern "C" fn before_suspend() {
    let _ = std::panic::catch_unwind(crate::multiplayer::before_suspend);
    crate::journal::flush();
}

/// Démarre le pont dans le jeu. Faux si le moteur parle une autre version ou si rien n'a pu être posé.
///
/// # Safety
/// `host` pointe sur un [`BridgeHost`] valide, de la version qu'il dit, tant que le processus vit ; l'image du jeu
/// est chargée et aucun de ses fils ne tourne encore.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn macca_bridge_start(host: *const BridgeHost) -> bool {
    std::panic::catch_unwind(|| {
        // Le journal du pont va au même endroit que celui du moteur (la sortie d'erreur du processus), et dans un
        // fichier chez les joueurs.
        crate::journal::start();
        // SAFETY: la promesse de l'appelant.
        let Some(h) = (unsafe { host.as_ref() }) else { return false };
        if !VERSIONS.contains(&h.version) {
            tracing::warn!(target: "macca_bridge", version = h.version, "pont : version du moteur inconnue, rien n'est posé");
            return false;
        }
        HOST.store(host.cast_mut(), Ordering::Release);
        let _ = WORLD_READY.set(h.world_ready);
        (h.on_end)(end_requested, before_suspend);
        // SAFETY: la promesse de l'appelant.
        if let Err(why) = unsafe { crate::setup(h.image_base, h.image_size, h.on_frame) } {
            crate::multiplayer::refuse(&why);
            crate::journal::flush();
            return false;
        }
        crate::multiplayer::start();
        if draws() {
            crate::overlay::start();
        } else {
            tracing::info!(target: "macca_bridge", version = h.version, "pont : moteur sans images ni entrées, pas de console F8 dans l'image");
        }
        true
    })
    .unwrap_or(false)
}
