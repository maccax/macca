//! `GetWorldCoordFromScreenCoord` : le rayon qui part de l'œil par un point de l'écran, l'inverse de `GetScreenCoordFromWorldCoord`. Il se calcule depuis
//! la caméra que le jeu dessine ; un lancer de rayon dit ensuite ce qu'il touche.

use super::fast::{Args, Direct, Returned, Stack};

const ASPECT: u32 = 10294;
const TO_SCREEN: u32 = 13449;
const PLACE: u32 = 10370;
const ANGLE: u32 = 10371;
const ROTATION: u32 = 10372;
pub(crate) static NATIVES: [(u32, &str); 5] = [
    (ASPECT, "GetAspectRatio"),
    (TO_SCREEN, "GetScreenCoordFromWorldCoord"),
    (PLACE, "GetFinalRenderedCamCoord"),
    (ANGLE, "GetFinalRenderedCamFov"),
    (ROTATION, "GetFinalRenderedCamRot"),
];

/// Les trois côtés d'une caméra tournée ainsi (radians, ordre 2) : devant, la droite, le haut.
fn sides([x, y, z]: [f32; 3]) -> [[f32; 3]; 3] {
    let ((sx, cx), (sy, cy), (sz, cz)) = (x.sin_cos(), y.sin_cos(), z.sin_cos());
    [[-sz * cx, cz * cx, sx], [cz * cy - sz * sx * sy, sz * cy + cz * sx * sy, -cx * sy], [cz * sy + sz * sx * cy, sz * sy - cz * sx * cy, cx * cy]]
}

/// La direction, de longueur 1, du point (`x`, `y`) de l'écran (0 à 1, depuis le coin en haut à gauche) ; `angle` : la hauteur vue, en degrés.
fn through(x: f32, y: f32, rotation: [f32; 3], angle: f32, aspect: f32) -> [f32; 3] {
    let [ahead, right, up] = sides(rotation);
    let half = (angle.to_radians() / 2.0).tan();
    let (across, above) = ((x * 2.0 - 1.0) * half * aspect, (1.0 - y * 2.0) * half);
    let d: [f32; 3] = std::array::from_fn(|i| ahead[i] + right[i] * across + up[i] * above);
    let long = d.iter().map(|a| a * a).sum::<f32>().sqrt();
    d.map(|a| a / long)
}

/// Un point à cette distance devant l'œil (m), écarté vers la droite de cette part de la demi-hauteur vue : toujours à l'écran, même plus haut que large.
const PROBE: (f32, f32) = (50.0, 0.4);

/// La largeur de l'image sur sa hauteur, d'après l'endroit de l'écran (0 à 1) où le jeu montre ce point.
fn aspect_seen(x: f32) -> Option<f32> {
    let aspect = PROBE.1 / (2.0 * (x - 0.5));
    (0.2..=10.0).contains(&aspect).then_some(aspect)
}

/// `GetAspectRatio` rend la forme de l'affichage, que le jeu garde en 16:9 sur un écran très large : l'image, elle, est plus large (le nouveau moteur, 30/12/2026 : 0,51 m d'écart à huit mètres). Le jeu dit la vraie.
fn aspect(s: &Stack, eye: [f32; 3], rotation: [f32; 3], angle: f32) -> Result<f32, String> {
    let ([ahead, right, _], (far, aside)) = (sides(rotation), PROBE);
    let aside = far * aside * (angle.to_radians() / 2.0).tan();
    let point = std::array::from_fn(|i| eye[i] + ahead[i] * far + right[i] * aside);
    // Alignées, avec de la place en plus, comme les variables du chemin court.
    let (mut x, mut y) = ([0u128; 5], [0u128; 5]);
    let shown = s.call(TO_SCREEN, Args::new().vector(point).wide(x.as_mut_ptr() as u64).wide(y.as_mut_ptr() as u64), 1)?[0] & 0xff != 0;
    match aspect_seen(f32::from_bits(x[0] as u32)).filter(|_| shown) {
        Some(aspect) => Ok(aspect),
        None => Ok(f32::from_bits(s.call(ASPECT, Args::new(), 1)?[0] as u32)),
    }
}

fn vector(r: [u64; 2]) -> [f32; 3] {
    [r[0] as u32, (r[0] >> 32) as u32, r[1] as u32].map(f32::from_bits)
}

fn from_screen(s: &Stack) -> Returned {
    let [x, y] = s.flat::<2>(1)?.map(|v| v.unwrap_or(0.5));
    let eye = vector(s.call(PLACE, Args::new(), 2)?);
    let rotation = vector(s.call(ROTATION, Args::new().integer(2), 2)?);
    let angle = f32::from_bits(s.call(ANGLE, Args::new(), 1)?[0] as u32);
    let aspect = aspect(s, eye, rotation, angle)?;
    s.give_vectors(&[eye, through(x, y, rotation, angle, aspect)])
}

pub(super) const FUNCTIONS: &[(&str, Direct)] = &[("GetWorldCoordFromScreenCoord", from_screen)];

#[cfg(test)]
mod tests {
    use super::{PROBE, aspect_seen, through};

    /// Le point que nous montrons au jeu revient à la largeur de son image ; hors de l'écran, on ne devine rien.
    #[test]
    fn the_shape_of_the_picture_comes_from_where_a_point_is_shown() {
        for aspect in [0.5625f32, 1.6, 16.0 / 9.0, 3440.0 / 1440.0, 5120.0 / 1440.0] {
            let x = 0.5 + PROBE.1 / aspect / 2.0;
            assert!((aspect_seen(x).unwrap() - aspect).abs() < 1e-3 && x < 1.0, "{aspect}");
        }
        assert_eq!((aspect_seen(0.5), aspect_seen(0.2), aspect_seen(f32::NAN)), (None, None, None));
    }

    #[test]
    fn the_middle_is_straight_ahead_and_the_edge_is_half_the_angle() {
        let close = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5);
        let turn = std::f32::consts::FRAC_PI_2;
        assert!(close(through(0.5, 0.5, [0.0; 3], 60.0, 1.6), [0.0, 1.0, 0.0]));
        // Un quart de tour à gauche regarde vers -X ; le haut de l'écran est à 30 degrés au-dessus pour 60 degrés de hauteur.
        assert!(close(through(0.5, 0.5, [0.0, 0.0, turn], 60.0, 1.6), [-1.0, 0.0, 0.0]));
        assert!(close(through(0.5, 0.0, [0.0; 3], 60.0, 1.6), [0.0, 30f32.to_radians().cos(), 0.5]));
        // Vers le bas, la droite de l'écran reste à droite.
        let d = through(1.0, 0.5, [-0.5, 0.0, 0.0], 60.0, 1.0);
        assert!(d[0] > 0.49 && d[2] < 0.0, "{d:?}");
    }
}
