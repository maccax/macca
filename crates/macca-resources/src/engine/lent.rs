//! Les fonctions de `macca-compat.dll` pour les scripts du client, et ce que la couche lui prête en retour (`docs/contracts/compat.md`). Sans elle,
//! rien ne change : ces fonctions n'existent pas.

use std::collections::HashMap;
use std::ffi::c_void;

use super::{Engine, Side};
use crate::compat::{Compat, Drawn, Game, Text, VERSION, Vertex};
use crate::host::{Host, NativeBlock, ShapeVertex, TextAsked};

const ASPECT: u32 = 10294;
const ON_SCREEN: u32 = 13449;
pub(crate) static NATIVES: [(u32, &str); 2] = [(ASPECT, "GetAspectRatio"), (ON_SCREEN, "GetScreenCoordFromWorldCoord")];

// Le même sommet des deux côtés : ils passent sans copie.
const _: () = assert!(size_of::<Vertex>() == size_of::<ShapeVertex>() && align_of::<Vertex>() == align_of::<ShapeVertex>());

/// La DLL et les numéros de ses fonctions ; vide sans elle, ou au serveur.
pub(super) struct Lent {
    pub dll: Option<&'static Compat>,
    /// Son état à elle, tant que ce moteur vit.
    pub state: *mut c_void,
    numbers: HashMap<&'static str, u32>,
}

impl Lent {
    pub fn new(side: Side, host: Option<&dyn Host>) -> Lent {
        let dll = host.filter(|_| side == Side::Client).and_then(Host::compat).filter(|c| c.version == VERSION);
        Lent { dll, state: dll.map_or(std::ptr::null_mut(), |c| (c.open)()), numbers: dll.into_iter().flat_map(Compat::names).zip(0..).collect() }
    }

    pub fn number(&self, name: &str) -> Option<(&'static str, u32)> {
        self.numbers.get_key_value(name).map(|(&name, &n)| (name, n))
    }
}

impl Drop for Lent {
    fn drop(&mut self) {
        if let Some(dll) = self.dll {
            (dll.close)(self.state);
        }
    }
}

impl Engine {
    /// Ce que la DLL peut demander pendant un appel ; l'adresse de ce moteur y reste valable le temps de cet appel.
    pub(super) fn game(&self) -> Game {
        Game {
            host: std::ptr::from_ref(self).cast(),
            now_ms: self.clock.micros() / 1000,
            on_screen,
            aspect,
            label,
            region,
            clip_seconds,
            dirt,
            camera,
            ask,
            close,
        }
    }

    /// La fin du tick : ce que les scripts ont dessiné part à l'hôte, quand cela a changé.
    pub(super) fn show_drawn(&self) {
        let (Some(dll), Some(host)) = (self.lent.dll, self.host.as_deref()) else { return };
        let mut drawn =
            Drawn { texts: Text::EMPTY, texts_changed: false, vertices: std::ptr::null(), vertex_count: 0, shapes_changed: false };
        (dll.tick)(self.lent.state, &raw mut drawn);
        // SAFETY : la DLL prête ces deux listes jusqu'au prochain tick ; un sommet a la même forme des deux côtés.
        unsafe {
            if drawn.texts_changed && let Ok(list) = std::str::from_utf8(drawn.texts.bytes()) {
                host.screen_texts(list);
            }
            if drawn.shapes_changed {
                let vertices = if drawn.vertex_count == 0 { &[] } else { std::slice::from_raw_parts(drawn.vertices.cast::<ShapeVertex>(), drawn.vertex_count) };
                host.world_shapes(vertices);
            }
        }
    }

    pub(super) fn forget_lent(&self, resource: u32) {
        if let Some(dll) = self.lent.dll {
            (dll.stopped)(self.lent.state, resource, &self.game());
        }
    }

    /// Ce que le joueur a écrit, ou `None` s'il abandonne ; 0 : la saisie ouverte.
    pub(crate) fn typed(&self, id: u32, text: Option<&str>) {
        if let Some(dll) = self.lent.dll {
            (dll.typed)(self.lent.state, id, Text::new(text.unwrap_or_default()), text.is_some());
        }
    }
}

/// L'hôte du moteur que la DLL redonne.
///
/// # Safety
/// `at` vient de [`Engine::game`], pendant l'appel où il a été prêté.
unsafe fn host<'a>(at: *const c_void) -> Option<(&'a Engine, &'a dyn Host)> {
    // SAFETY : la promesse de l'appelant.
    let engine = unsafe { &*at.cast::<Engine>() };
    Some((engine, engine.host.as_deref()?))
}

// Chaque fonction d'ici est appelée par la DLL pendant un appel, du fil des scripts.

extern "C" fn on_screen(at: *const c_void, place: *const [f32; 3], out: *mut [f32; 2]) -> bool {
    // SAFETY : les deux places de la DLL ; la native écrit par les adresses de `seen`, plus larges que ce qu'elle écrit.
    unsafe {
        let Some((_, host)) = host(at) else { return false };
        let mut seen = [[0u128; 2]; 2];
        let [x, y, z] = (*place).map(|v| u64::from(v.to_bits()));
        let mut block = NativeBlock::default();
        let [to_x, to_y] = &mut seen;
        block.arguments[..4].copy_from_slice(&[x | y << 32, z, to_x.as_mut_ptr() as u64, to_y.as_mut_ptr() as u64]);
        (block.argument_slots, block.return_slots) = (4, 1);
        let shown = host.call_native(ON_SCREEN, &mut block).is_ok() && block.returns[0] as u8 != 0;
        if shown {
            *out = [0, 1].map(|i| f32::from_bits(std::ptr::read_volatile(&raw const seen[i][0]) as u32));
        }
        shown
    }
}

extern "C" fn aspect(at: *const c_void) -> f32 {
    let mut block = NativeBlock { return_slots: 1, ..NativeBlock::default() };
    // SAFETY : voir `host`.
    let asked = unsafe { host(at) }.is_some_and(|(_, host)| host.call_native(ASPECT, &mut block).is_ok());
    let x = f32::from_bits(block.returns[0] as u32);
    if asked && x > 0.1 { x } else { 16.0 / 9.0 }
}

extern "C" fn label(at: *const c_void, key: u32, out: *mut u8, room: usize) -> usize {
    // SAFETY : la place de la DLL, longue de `room`.
    unsafe {
        let Some(text) = host(at).and_then(|(_, host)| host.label(key)) else { return 0 };
        let long = (0..=room.min(text.len())).rev().find(|&i| text.is_char_boundary(i)).unwrap_or(0);
        out.copy_from_nonoverlapping(text.as_ptr(), long);
        long
    }
}

extern "C" fn region(at: *const c_void, place: *const [f32; 3], level: i32) -> u32 {
    // SAFETY : la place de la DLL.
    unsafe { host(at).and_then(|(_, host)| host.region(*place, level)).unwrap_or(0) }
}

extern "C" fn clip_seconds(at: *const c_void, dict: u32, clip: u32) -> f32 {
    // SAFETY : voir `host`.
    unsafe { host(at) }.and_then(|(_, host)| host.anim_duration(dict, clip)).unwrap_or(-1.0)
}

extern "C" fn dirt(at: *const c_void, vehicle: i64) -> f32 {
    // SAFETY : voir `host`.
    let Some((engine, host)) = (unsafe { host(at) }) else { return -1.0 };
    let vehicle = engine.entities.borrow_mut().reference(vehicle);
    vehicle.and_then(|v| host.vehicle_dirt(v)).unwrap_or(-1.0)
}

extern "C" fn camera(at: *const c_void) -> i32 {
    // SAFETY : voir `host`.
    unsafe { host(at) }.and_then(|(_, host)| host.rendering_cam()).unwrap_or(0)
}

extern "C" fn ask(at: *const c_void, id: u32, title: Text, text: Text, max: u32) -> bool {
    // SAFETY : les textes de cet appel.
    let Some((engine, host)) = (unsafe { host(at) }) else { return false };
    let [title, text] = [title, text].map(|t| String::from_utf8_lossy(unsafe { t.bytes() }).into_owned());
    host.ask_text(Some(&TextAsked { id, title, text, max, on_pad: engine.on_pad.get() }))
}

extern "C" fn close(at: *const c_void) {
    // SAFETY : voir `host`.
    if let Some((_, host)) = unsafe { host(at) } {
        host.ask_text(None);
    }
}
