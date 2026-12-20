//! Les formes que les scripts dessinent dans le monde, en triangles : les lignes, les polygones, les boîtes et les boules. Le moteur les dessine
//! avec la profondeur du jeu. Pas de marqueur : le jeu a les siens.

use std::f32::consts::TAU;

use crate::abi::Vertex;

type V3 = [f32; 3];
type Color = [u8; 4];

/// Au plus tant de sommets par image, toutes ressources comprises ; le reste ne se voit pas.
pub(crate) const VERTICES_MAX: usize = 3 << 14;

/// Les points d'un tour : sinus et cosinus.
const TURN: usize = 96;
fn circle() -> &'static [[f32; 2]; TURN] {
    static POINTS: std::sync::OnceLock<[[f32; 2]; TURN]> = std::sync::OnceLock::new();
    POINTS.get_or_init(|| std::array::from_fn(|i| <[f32; 2]>::from((i as f32 / TURN as f32 * TAU).sin_cos())))
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn unit(a: V3) -> Option<V3> {
    let long = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    (long > 1e-6).then(|| a.map(|x| x / long))
}

/// Les triangles d'une image.
#[derive(Default)]
pub(crate) struct Shapes {
    pub vertices: Vec<Vertex>,
    /// Ceux de l'image d'avant, encore prêtés à la couche.
    lent: Vec<Vertex>,
}

impl Shapes {
    /// La fin d'une image : ses sommets, gardés jusqu'à la suivante.
    pub fn turn(&mut self) -> &[Vertex] {
        std::mem::swap(&mut self.vertices, &mut self.lent);
        self.vertices.clear();
        &self.lent
    }

    /// Un triangle ; faux : plus de place, ou un sommet hors du monde.
    pub fn triangle(&mut self, corners: [V3; 3], colors: [Color; 3]) -> bool {
        // Faux aussi pour un nombre qui n'en est pas un.
        let inside = corners.iter().flatten().fold(true, |good, x| good & (x.abs() < 100_000.0));
        if self.vertices.len() + 3 > VERTICES_MAX || !inside {
            return false;
        }
        self.vertices.extend([0, 1, 2].map(|i| Vertex { at: corners[i], color: colors[i] }));
        true
    }

    /// Quatre coins dans l'ordre du tour.
    fn quad(&mut self, c: [V3; 4], k: [Color; 4]) {
        self.triangle([c[0], c[1], c[2]], [k[0], k[1], k[2]]);
        self.triangle([c[0], c[2], c[3]], [k[0], k[2], k[3]]);
    }

    /// Une ligne de 2 cm : deux rubans en croix, vus de partout.
    pub fn line(&mut self, a: V3, b: V3, color: Color) {
        const HALF: f32 = 0.01;
        let Some(along) = unit(std::array::from_fn(|i| b[i] - a[i])) else { return };
        let side = unit(cross(along, if along[2].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] })).unwrap_or([1.0, 0.0, 0.0]);
        for wide in [side, cross(along, side)] {
            let off = |p: V3, k: f32| std::array::from_fn(|i| p[i] + wide[i] * k);
            self.quad([off(a, -HALF), off(a, HALF), off(b, HALF), off(b, -HALF)], [color; 4]);
        }
    }

    /// Une boîte droite, entre deux coins opposés.
    pub fn cuboid(&mut self, a: V3, b: V3, color: Color) {
        let c = |i: usize| [if i & 1 == 0 { a[0] } else { b[0] }, if i & 2 == 0 { a[1] } else { b[1] }, if i & 4 == 0 { a[2] } else { b[2] }];
        for face in [[0, 1, 3, 2], [4, 5, 7, 6], [0, 1, 5, 4], [2, 3, 7, 6], [0, 2, 6, 4], [1, 3, 7, 5]] {
            self.quad(face.map(c), [color; 4]);
        }
    }

    /// Une boule de ce rayon.
    pub fn sphere(&mut self, at: V3, radius: f32, color: Color) {
        const ACROSS: usize = 24;
        const UP: usize = 12;
        let row = |j: usize| -> [V3; ACROSS + 1] {
            let [sv, cv] = circle()[j * (TURN / UP / 2)];
            std::array::from_fn(|i| {
                let [s, c] = circle()[i * (TURN / ACROSS) % TURN];
                [at[0] + c * sv * radius, at[1] + s * sv * radius, at[2] + cv * radius]
            })
        };
        let mut before = row(0);
        for j in 1..=UP {
            let after = row(j);
            for i in 0..ACROSS {
                self.quad([before[i], before[i + 1], after[i + 1], after[i]], [color; 4]);
            }
            before = after;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Color = [255, 0, 0, 200];

    #[test]
    fn a_ball_is_round_and_whole() {
        let mut s = Shapes::default();
        s.sphere([1.0, 2.0, 3.0], 2.0, RED);
        assert_eq!(s.vertices.len(), 24 * 12 * 6);
        let far = |v: &Vertex| ((v.at[0] - 1.0).powi(2) + (v.at[1] - 2.0).powi(2) + (v.at[2] - 3.0).powi(2)).sqrt();
        assert!(s.vertices.iter().all(|v| (far(v) - 2.0).abs() < 1e-3));
    }

    #[test]
    fn a_frame_never_holds_more_than_its_share() {
        let mut s = Shapes::default();
        while s.triangle([[0.0; 3]; 3], [RED; 3]) {}
        assert_eq!(s.vertices.len(), VERTICES_MAX);
        let mut s = Shapes::default();
        assert!(!s.triangle([[f32::NAN, 0.0, 0.0]; 3], [RED; 3]) && s.vertices.is_empty());
        s.line([0.0; 3], [0.0; 3], RED);
        assert!(s.vertices.is_empty());
        s.line([0.0; 3], [5.0, 0.0, 0.0], RED);
        s.cuboid([0.0; 3], [1.0; 3], RED);
        assert_eq!(s.vertices.len(), 12 + 36);
    }
}
