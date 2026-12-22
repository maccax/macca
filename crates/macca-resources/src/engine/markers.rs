//! `DrawMarker` : les repères du jeu dans le monde, une image à la fois, avec la forme, la taille et la couleur du script. Le jeu garde ce dessin
//! sans native ; l'hôte l'appelle.

use super::fast::{Args, Direct, Returned, Stack};
use crate::host::Marker;

const CAMERA: u32 = 10376;
pub(crate) static NATIVES: [(u32, &str); 1] = [(CAMERA, "GetGameplayCamCoord")];

/// La forme, puis à la suite (trois nombres ou un vecteur partout) : la place, la direction, la rotation (en degrés), la taille, la couleur et l'opacité ; puis
/// s'il monte et descend, s'il regarde la caméra, un argument sans effet, s'il tourne.
fn draw(s: &Stack) -> Returned {
    let a = s.flat::<20>(2)?;
    let three = |first: usize, or: f32| std::array::from_fn(|i| a[first + i].unwrap_or(or));
    let on = |i: usize| a[i].is_some_and(|x| x != 0.0);
    let (mut at, mut rotation): ([f32; 3], [f32; 3]) = (three(0, 0.0), three(6, 0.0).map(f32::to_radians));
    let now = s.engine.clock.micros() as f64 / 1000.0;
    if on(16) {
        at[2] += ((now / 400.0).sin() * 0.12) as f32;
    }
    if on(17) {
        let r = s.call(CAMERA, Args::new(), 2)?;
        let eye = [f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32)];
        rotation[2] = (eye[1] - at[1]).atan2(eye[0] - at[0]) + std::f32::consts::FRAC_PI_2;
    }
    if on(19) {
        rotation[2] += (now * 0.0016 % std::f64::consts::TAU) as f32;
    }
    let color = std::array::from_fn(|i| a[12 + i].unwrap_or(255.0).clamp(0.0, 255.0) as u8);
    let marker = Marker { shape: s.hash(1), at, direction: three(3, 0.0), rotation, scale: three(9, 1.0), color };
    s.give_bool(s.host().is_some_and(|h| h.draw_marker(&marker)))
}

pub(super) const FUNCTIONS: &[(&str, Direct)] = &[("DrawMarker", draw)];
