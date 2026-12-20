//! Les formes que les scripts dessinent dans le monde, en triangles : les marqueurs du jeu précédent (`DrawMarker`), les lignes, les
//! polygones, les boîtes et les sphères. L'hôte les dessine avec la profondeur du jeu ([`crate::host::Host::world_shapes`]).

use std::f32::consts::TAU;

use crate::host::ShapeVertex;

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

/// Un repère : trois axes déjà à l'échelle, et une place.
#[derive(Clone, Copy)]
pub(crate) struct Frame {
    axes: [V3; 3],
    at: V3,
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn unit(a: V3) -> Option<V3> {
    let long = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    (long > 1e-6).then(|| a.map(|x| x / long))
}

impl Frame {
    /// La rotation du jeu précédent, en degrés : autour de y, puis de x, puis de z. Une direction, si elle n'est pas nulle, la remplace : la forme se
    /// dresse vers elle.
    pub fn new(at: V3, direction: V3, rotation: V3, scale: V3) -> Frame {
        let turned = match unit(direction) {
            Some(up) => {
                let side = unit(cross(up, if up[2].abs() > 0.99 { [0.0, 1.0, 0.0] } else { [0.0, 0.0, 1.0] })).unwrap_or([1.0, 0.0, 0.0]);
                [side, cross(up, side), up]
            }
            None => {
                let [(sx, cx), (sy, cy), (sz, cz)] = rotation.map(|d| d.to_radians().sin_cos());
                [
                    [cz * cy - sz * sx * sy, sz * cy + cz * sx * sy, -cx * sy],
                    [-sz * cx, cz * cx, sx],
                    [cz * sy + sz * sx * cy, sz * sy - cz * sx * cy, cx * cy],
                ]
            }
        };
        Frame { axes: std::array::from_fn(|i| turned[i].map(|x| x * scale[i])), at }
    }

    fn put(&self, p: V3) -> V3 {
        std::array::from_fn(|i| self.at[i] + (0..3).map(|k| p[k] * self.axes[k][i]).sum::<f32>())
    }
}

/// Les triangles d'une image.
#[derive(Default)]
pub(crate) struct Shapes {
    pub vertices: Vec<ShapeVertex>,
}

fn faded(color: Color, part: f32) -> Color {
    [color[0], color[1], color[2], (f32::from(color[3]) * part) as u8]
}

impl Shapes {
    /// Un triangle ; faux : plus de place, ou un sommet hors du monde.
    pub fn triangle(&mut self, corners: [V3; 3], colors: [Color; 3]) -> bool {
        // Faux aussi pour un nombre qui n'en est pas un.
        let inside = corners.iter().flatten().fold(true, |good, x| good & (x.abs() < 100_000.0));
        if self.vertices.len() + 3 > VERTICES_MAX || !inside {
            return false;
        }
        self.vertices.extend([0, 1, 2].map(|i| ShapeVertex { at: corners[i], color: colors[i] }));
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

    /// Une boule de rayon 1 dans son repère.
    fn ball(&mut self, f: &Frame, color: Color) {
        const ACROSS: usize = 24;
        const UP: usize = 12;
        let row = |j: usize| -> [V3; ACROSS + 1] {
            let [sv, cv] = circle()[j * (TURN / UP / 2)];
            std::array::from_fn(|i| {
                let [s, c] = circle()[i * (TURN / ACROSS) % TURN];
                f.put([c * sv, s * sv, cv])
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

    /// Ce qui tourne autour de l'axe debout : de (rayon, hauteur) à (rayon, hauteur), sur une part du tour.
    fn around(&mut self, f: &Frame, from: (f32, f32), to: (f32, f32), colors: [Color; 2], part: (f32, f32)) {
        let across = f.axes[0].iter().map(|x| x * x).sum::<f32>().sqrt();
        // Un pas du tour : 1/24, 1/32, 1/48 ou 1/96, selon la taille ; les points viennent d'une table.
        let step = if across < 2.0 { 4 } else if across < 6.0 { 3 } else if across < 18.0 { 2 } else { 1 };
        let (first, last) = ((part.0 * TURN as f32).round() as usize, (part.1 * TURN as f32).round() as usize);
        let edge = |i: usize| {
            let [s, c] = circle()[i.min(last) % TURN];
            [from, to].map(|(r, z)| f.put([c * r, s * r, z]))
        };
        let mut before = edge(first);
        for i in (first + step..last + step).step_by(step) {
            let after = edge(i);
            self.quad([before[0], after[0], after[1], before[1]], [colors[0], colors[0], colors[1], colors[1]]);
            before = after;
        }
    }

    /// Une plaque debout (x en travers, z en haut), des deux côtés de y = 0 : quatre coins dans l'ordre du tour.
    fn slab(&mut self, f: &Frame, around: [[f32; 2]; 4], deep: f32, color: Color) {
        let corner = |[x, z]: [f32; 2], y: f32| f.put([x, y, z]);
        for y in [-deep, deep] {
            self.quad(around.map(|p| corner(p, y)), [color; 4]);
        }
        let dark = [color[0] / 2, color[1] / 2, color[2] / 2, color[3]];
        for i in 0..4 {
            let (p, q) = (around[i], around[(i + 1) % 4]);
            self.quad([corner(p, -deep), corner(q, -deep), corner(q, deep), corner(p, deep)], [dark; 4]);
        }
    }

    /// Un trait épais.
    fn stroke(&mut self, f: &Frame, a: [f32; 2], b: [f32; 2], half: f32, deep: f32, color: Color) {
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let long = (dx * dx + dz * dz).sqrt().max(1e-6);
        let (nx, nz) = (-dz / long * half, dx / long * half);
        self.slab(f, [[a[0] - nx, a[1] - nz], [a[0] + nx, a[1] + nz], [b[0] + nx, b[1] + nz], [b[0] - nx, b[1] - nz]], deep, color);
    }

    /// Une flèche vers le haut : deux traits qui se rejoignent à `top`, de cette épaisseur en hauteur.
    fn chevron(&mut self, f: &Frame, top: f32, thick: f32, color: Color) {
        for side in [-0.5, 0.5] {
            self.slab(f, [[0.0, top], [side, top - 0.45], [side, top - 0.45 - thick], [0.0, top - thick]], 0.08, color);
        }
    }

    /// Un marqueur du jeu précédent. Les dessins sans équivalent (avion, voiture, crâne…) deviennent le cône renversé.
    pub fn marker(&mut self, kind: i64, f: &Frame, color: Color) {
        const WHOLE: (f32, f32) = (0.0, 1.0);
        match kind {
            // Le cylindre : un mur qui s'efface vers le haut, et son sol.
            1 => {
                self.around(f, (0.5, 0.0), (0.5, 1.0), [color, faded(color, 0.2)], WHOLE);
                self.around(f, (0.0, 0.01), (0.5, 0.01), [faded(color, 0.35); 2], WHOLE);
            }
            2 | 3 => self.chevron(f, 0.4, if kind == 2 { 0.35 } else { 0.2 }, color),
            20..=22 => {
                for i in 0..kind - 19 {
                    self.chevron(f, 0.35 + i as f32 * 0.3, 0.2, color);
                }
            }
            6 => {
                // Debout, face à l'axe y.
                let up = Frame { axes: [f.axes[0], f.axes[2], f.axes[1]], at: f.at };
                self.around(&up, (0.42, 0.0), (0.5, 0.0), [color; 2], WHOLE);
            }
            10..=19 => self.digit((kind - 10) as usize, f, color),
            23 => self.around(f, (0.0, 0.0), (0.5, 0.0), [color; 2], WHOLE),
            25 => self.around(f, (0.46, 0.0), (0.5, 0.0), [color; 2], WHOLE),
            26 => {
                self.around(f, (0.46, 0.0), (0.5, 0.0), [color; 2], WHOLE);
                self.triangle([f.put([-0.15, 0.52, 0.0]), f.put([0.15, 0.52, 0.0]), f.put([0.0, 0.78, 0.0])], [color; 3]);
            }
            27 => {
                for i in 0..4 {
                    self.around(f, (0.43, 0.0), (0.5, 0.0), [color; 2], (i as f32 * 0.25 + 0.02, i as f32 * 0.25 + 0.23));
                }
            }
            28 => self.ball(f, color),
            _ => {
                self.around(f, (0.5, 0.5), (0.0, -0.5), [color; 2], WHOLE);
                self.around(f, (0.0, 0.5), (0.5, 0.5), [color; 2], WHOLE);
            }
        }
    }

    /// Un chiffre en sept traits, qui se lit depuis le côté des y négatifs.
    fn digit(&mut self, n: usize, f: &Frame, color: Color) {
        const LIT: [u8; 10] = [0b111_0111, 0b010_0100, 0b101_1101, 0b110_1101, 0b010_1110, 0b110_1011, 0b111_1011, 0b010_0101, 0b111_1111, 0b110_1111];
        // Du bit 0 au bit 6 : le haut, à gauche en haut, à droite en haut, le milieu, à gauche en bas, à droite en bas, le bas.
        const PLACES: [([f32; 2], [f32; 2]); 7] = [
            ([-0.22, 0.42], [0.22, 0.42]),
            ([-0.22, 0.0], [-0.22, 0.42]),
            ([0.22, 0.0], [0.22, 0.42]),
            ([-0.22, 0.0], [0.22, 0.0]),
            ([-0.22, -0.42], [-0.22, 0.0]),
            ([0.22, -0.42], [0.22, 0.0]),
            ([-0.22, -0.42], [0.22, -0.42]),
        ];
        for (i, (a, b)) in PLACES.iter().enumerate() {
            if LIT[n] >> i & 1 == 1 {
                self.stroke(f, *a, *b, 0.06, 0.06, color);
            }
        }
    }

    /// Une boule du monde, de ce rayon.
    pub fn sphere(&mut self, at: V3, radius: f32, color: Color) {
        self.ball(&Frame::new(at, [0.0; 3], [0.0; 3], [radius; 3]), color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Color = [255, 0, 0, 200];

    fn bounds(s: &Shapes) -> (V3, V3) {
        let of = |f: fn(f32, f32) -> f32, start: f32| std::array::from_fn(|i| s.vertices.iter().fold(start, |b, v| f(b, v.at[i])));
        (of(f32::min, f32::MAX), of(f32::max, f32::MIN))
    }

    fn near(a: V3, b: V3) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.03)
    }

    #[test]
    fn a_cylinder_stands_on_its_place_and_fades_upwards() {
        let mut s = Shapes::default();
        s.marker(1, &Frame::new([100.0, 200.0, 30.0], [0.0; 3], [0.0; 3], [2.0, 2.0, 1.5]), RED);
        let (low, high) = bounds(&s);
        assert!(near(low, [99.0, 199.0, 30.0]) && near(high, [101.0, 201.0, 31.5]), "{low:?} {high:?}");
        let top = s.vertices.iter().find(|v| v.at[2] > 31.4).unwrap();
        assert_eq!((top.color, s.vertices.len() % 3), ([255, 0, 0, 40], 0));
    }

    #[test]
    fn a_rotation_turns_and_a_direction_wins() {
        // 180° autour de y : la pointe d'une flèche passe en bas.
        let tip = |f: &Frame| f.put([0.0, 0.0, 0.25])[2];
        assert!(tip(&Frame::new([0.0; 3], [0.0; 3], [0.0, 180.0, 0.0], [1.0; 3])) < -0.24);
        // 90° autour de z : l'axe x va vers y.
        assert!(near(Frame::new([0.0; 3], [0.0; 3], [0.0, 0.0, 90.0], [2.0, 1.0, 1.0]).put([1.0, 0.0, 0.0]), [0.0, 2.0, 0.0]));
        assert!(near(Frame::new([1.0, 0.0, 0.0], [0.0, 3.0, 0.0], [45.0; 3], [1.0; 3]).put([0.0, 0.0, 1.0]), [1.0, 1.0, 0.0]));
    }

    #[test]
    fn every_marker_draws_something_whole_and_finite() {
        for kind in -1..44 {
            let mut s = Shapes::default();
            s.marker(kind, &Frame::new([1.0, 2.0, 3.0], [0.0; 3], [10.0, 20.0, 30.0], [1.5; 3]), RED);
            assert!(!s.vertices.is_empty() && s.vertices.len() % 3 == 0 && s.vertices.iter().flat_map(|v| v.at).all(f32::is_finite), "{kind}");
        }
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
