//! Le regard : où pointe le visage d'un joueur, donné à sa marionnette, qui tourne la tête du même côté. Il voyage comme le point
//! visé (`EntityMessage::Aim`), hors visée, quand il change. Le point que le jeu fait regarder n'en dit qu'une partie : la tête
//! suit aussi l'animation en cours. Sur un fil de script.

use super::game::{self, Ref};

/// L'os de la tête ; ceux des yeux, selon les squelettes ; la mâchoire à défaut.
const HEAD: &str = "skel_head";
const EYES: [[&str; 2]; 4] = [["fb_l_eyeball", "fb_r_eyeball"], ["fb_l_eye_000", "fb_r_eye_000"], ["face_l_eye", "face_r_eye"], ["fb_jaw_000", "fb_jaw_000"]];
/// Le point donné est aussi loin que ça devant ses yeux.
const REACH_M: f32 = 30.0;
/// Tête droite, la ligne de l'os de la tête aux yeux monte de ça (radians ; 33° relevés sur le joueur et sur sa marionnette) :
/// sans la rabattre, elle regardait le ciel.
const RISE: f32 = 0.576;

/// Où pointe le visage de `e` : un point loin devant ses yeux.
pub fn read(e: Ref) -> Option<[f32; 3]> {
    let bone = |name: &str| game::bone(e, super::joaat(name)).filter(|b| b.iter().any(|v| *v != 0.0));
    let head = bone(HEAD)?;
    let (l, r) = EYES.iter().find_map(|[l, r]| Some((bone(l)?, bone(r)?)))?;
    let eyes = [0, 1, 2].map(|i| (l[i] + r[i]) / 2.0);
    let way = facing(head, l, r)?;
    Some([0, 1, 2].map(|i| eyes[i] + way[i] * REACH_M))
}

/// L'avant du visage : la ligne de la tête aux yeux, rabattue de RISE autour de la ligne des yeux (de l'horizontale s'ils ne font
/// qu'un). Rien si ce ne sont pas des yeux (à moins d'un centimètre de la tête, ou à plus de 40).
fn facing(head: [f32; 3], left: [f32; 3], right: [f32; 3]) -> Option<[f32; 3]> {
    let cross = |a: [f32; 3], b: [f32; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let size = |v: [f32; 3]| v.iter().map(|x| x * x).sum::<f32>().sqrt();
    let way = [0, 1, 2].map(|i| (left[i] + right[i]) / 2.0 - head[i]);
    let far = size(way);
    if !(0.01..0.4).contains(&far) {
        return None;
    }
    let way = way.map(|v| v / far);
    let eyes = [0, 1, 2].map(|i| right[i] - left[i]);
    let axis = if size(eyes) > 0.005 { eyes } else { cross(way, [0.0, 0.0, 1.0]) };
    let axis = axis.map(|v| v / size(axis).max(1e-6));
    let (side, along) = (cross(axis, way), (0..3).map(|i| axis[i] * way[i]).sum::<f32>());
    let (sin, cos) = (-RISE).sin_cos();
    Some([0, 1, 2].map(|i| way[i] * cos + side[i] * sin + axis[i] * along * (1.0 - cos)))
}

/// L'angle, vu de `from`, entre deux points (radians).
pub fn angle(from: [f32; 3], a: [f32; 3], b: [f32; 3]) -> f32 {
    let to = |p: [f32; 3]| [p[0] - from[0], p[1] - from[1], p[2] - from[2]];
    let (u, v) = (to(a), to(b));
    let dot = |x: [f32; 3], y: [f32; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
    let norms = (dot(u, u) * dot(v, v)).sqrt();
    if norms < 1e-6 { 0.0 } else { (dot(u, v) / norms).clamp(-1.0, 1.0).acos() }
}

/// Un regard qui tourne de moins que ça est le même (6°) ; un nouveau est donné au plus toutes les EVERY_MS, et redonné avant que
/// le jeu ne l'oublie.
pub const STEP: f32 = 0.1;
const EVERY_MS: u64 = 250;
const HOLD_MS: u32 = 8000;
const AGAIN_MS: u64 = 6000;

/// Le regard donné à une marionnette, et quand.
#[derive(Default)]
pub struct Gaze(Option<([f32; 3], u64)>);

impl Gaze {
    /// `None` : elle regarde devant elle.
    pub fn update(&mut self, e: Ref, at: [f32; 3], wanted: Option<[f32; 3]>, now_ms: u64) {
        let due = match (self.0, wanted) {
            (None, None) => false,
            (None, Some(_)) => true,
            (Some((_, since)), None) => now_ms >= since + EVERY_MS,
            (Some((given, since)), Some(w)) => now_ms >= since + if angle(at, given, w) > STEP { EVERY_MS } else { AGAIN_MS },
        };
        if !due {
            return;
        }
        if self.0.is_some() {
            game::clear_look(e);
        }
        if let Some(point) = wanted {
            game::look_at(e, point, HOLD_MS);
        }
        self.0 = wanted.map(|p| (p, now_ms));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_face_is_level_when_the_head_is() {
        // Debout, vers le nord (+y) : les yeux 33° au-dessus de l'os de la tête, le gauche à l'ouest (−x).
        let (y, z) = (0.1 * RISE.cos(), 0.1 * RISE.sin());
        let level = facing([0.0; 3], [-0.03, y, z], [0.03, y, z]).unwrap();
        assert!(level[0].abs() < 1e-3 && (level[1] - 1.0).abs() < 1e-3 && level[2].abs() < 1e-3, "{level:?}");
        // Un seul point (la mâchoire) : pareil.
        let level = facing([0.0; 3], [0.0, y, z], [0.0, y, z]).unwrap();
        assert!((level[1] - 1.0).abs() < 1e-3 && level[2].abs() < 1e-3, "{level:?}");
        // Tournée vers l'est (+x) et baissée de 33°.
        let low = facing([0.0; 3], [0.1, 0.03, 0.0], [0.1, -0.03, 0.0]).unwrap();
        assert!((low[0] - RISE.cos()).abs() < 1e-3 && (low[2] + RISE.sin()).abs() < 1e-3, "{low:?}");
        assert!(facing([0.0; 3], [0.0; 3], [0.0; 3]).is_none());
    }

    #[test]
    fn a_turn_of_the_head_is_an_angle() {
        let from = [0.0, 0.0, 1.6];
        assert!(angle(from, [0.0, 10.0, 1.6], [0.0, 20.0, 1.6]) < 1e-3, "plus loin, au même endroit");
        assert!((angle(from, [0.0, 10.0, 1.6], [10.0, 0.0, 1.6]) - std::f32::consts::FRAC_PI_2).abs() < 1e-3);
        assert_eq!(angle(from, from, [0.0, 1.0, 0.0]), 0.0);
    }
}
