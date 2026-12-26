//! Les voix autour du joueur : d'où elles viennent, à quel volume, et leur somme pour les deux oreilles. Tout se calcule par trame, sans jamais réserver de mémoire : le casque n'attend pas.

use crate::{FRAME, RATE};

/// Une voix à cette distance garde son volume ; plus près, elle ne monte plus.
const CLOSE_M: f32 = 1.5;
/// La fin de la portée s'éteint en douceur sur ce dernier tiers.
const FADE: f32 = 0.67;
/// L'oreille du mauvais côté entend encore : la tête ne coupe pas tout.
const FAR_EAR: f32 = 0.35;
/// Au-dessus, la somme se comprime au lieu de grésiller.
const SOFT_FROM: f32 = 0.7;

/// Celui qui parle, vu par ce joueur.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub at: [f32; 3],
    /// Ce qui les sépare, de 0 (l'air libre) à 1 (un mur).
    pub wall: f32,
}

/// Le joueur qui écoute : sa place, et la droite de sa caméra (un de long).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ear {
    pub at: [f32; 3],
    pub right: [f32; 3],
}

/// Le volume dans chaque oreille, et ce qu'un mur retire aux aigus (0 : rien, 1 : tout).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gains {
    pub left: f32,
    pub right: f32,
    pub muffled: f32,
}

impl Gains {
    /// Au goût du joueur : 1 telle quelle, 0 muette.
    pub fn times(self, volume: f32) -> Gains {
        Gains { left: self.left * volume, right: self.right * volume, ..self }
    }

    pub fn silent(self) -> bool {
        self.left <= 0.0 && self.right <= 0.0
    }
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Le volume d'une voix à cette distance, pour cette portée : plein de près, nul au bout. Le serveur s'en sert aussi, pour choisir les plus fortes.
pub fn loudness(distance_m: f32, reach_m: f32) -> f32 {
    if !(distance_m >= 0.0 && distance_m < reach_m) {
        return 0.0;
    }
    let near = CLOSE_M / distance_m.max(CLOSE_M);
    let end = ((distance_m / reach_m - FADE) / (1.0 - FADE)).clamp(0.0, 1.0);
    near.powf(0.8) * (1.0 - end * end * (3.0 - 2.0 * end))
}

/// Une voix du monde : plus bas avec la distance, plus fort du côté où elle est. `wall` : ce qui la sépare du joueur, de 0 (l'air libre) à 1.
pub fn around(ear: &Ear, voice_at: [f32; 3], reach_m: f32, wall: f32) -> Gains {
    let to: [f32; 3] = std::array::from_fn(|i| voice_at[i] - ear.at[i]);
    let distance = dot(to, to).sqrt();
    let wall = wall.clamp(0.0, 1.0);
    let volume = loudness(distance, reach_m) * (1.0 - 0.6 * wall);
    // Tout près, plus de côté : elle ne saute pas d'une oreille à l'autre quand on se croise.
    let side = if distance > 0.05 { dot(to, ear.right) / distance * (distance / CLOSE_M).min(1.0) } else { 0.0 };
    let ear_of = |side: f32| FAR_EAR + (1.0 - FAR_EAR) * (0.5 + 0.5 * side.clamp(-1.0, 1.0)).sqrt();
    Gains { left: volume * ear_of(-side), right: volume * ear_of(side), muffled: wall }
}

/// La radio et le téléphone sont au milieu.
pub fn center(volume: f32) -> Gains {
    Gains { left: volume, right: volume, muffled: 0.0 }
}

/// Un filtre du second ordre, avec ce qu'il retient d'une trame à l'autre.
#[derive(Clone, Copy, Debug, Default)]
struct Filter {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Filter {
    fn new(low: bool, hz: f32) -> Filter {
        let w = std::f32::consts::TAU * hz / RATE as f32;
        let (sin, cos) = w.sin_cos();
        let alpha = sin * std::f32::consts::FRAC_1_SQRT_2;
        let edge = if low { 1.0 - cos } else { 1.0 + cos };
        let middle = if low { edge } else { -edge };
        let a0 = 1.0 + alpha;
        Filter { b: [edge / 2.0 / a0, middle / a0, edge / 2.0 / a0], a: [-2.0 * cos / a0, (1.0 - alpha) / a0], z: [0.0; 2] }
    }

    fn turn(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z = [self.b[1] * x - self.a[0] * y + self.z[1], self.b[2] * x - self.a[1] * y];
        y
    }
}

/// Le son d'un appareil : rien que le médium, et la saturation d'un petit haut-parleur pour la radio.
#[derive(Clone, Debug)]
pub struct Device {
    high: Filter,
    low: Filter,
    drive: f32,
}

impl Device {
    pub fn radio() -> Device {
        Device { high: Filter::new(false, 400.0), low: Filter::new(true, 2_800.0), drive: 3.0 }
    }

    pub fn phone() -> Device {
        Device { high: Filter::new(false, 300.0), low: Filter::new(true, 3_400.0), drive: 1.2 }
    }

    pub fn turn(&mut self, sound: &mut [f32]) {
        for x in sound {
            let y = self.low.turn(self.high.turn(*x)) * self.drive;
            *x = y / (1.0 + y.abs());
        }
    }
}

/// Une voix en train de jouer : ce qu'elle garde d'une trame à l'autre.
#[derive(Clone, Debug)]
pub struct Voice {
    gains: Gains,
    wall: Filter,
    behind: f32,
}

impl Default for Voice {
    fn default() -> Voice {
        Voice { gains: Gains::default(), wall: Filter::new(true, 700.0), behind: 0.0 }
    }
}

impl Voice {
    /// Un mot commence : ni son volume ni son mur ne viennent de celui d'avant.
    pub fn begin(&mut self, to: Gains) {
        *self = Voice { gains: to, behind: to.muffled, ..Voice::default() };
    }

    /// Rien à ajouter, ni maintenant ni pour finir de s'éteindre.
    pub fn silent(&self, to: Gains) -> bool {
        self.gains.silent() && to.silent()
    }

    /// Ajoute sa trame à la somme. Le volume glisse de l'ancien au nouveau pendant la trame : un saut s'entendrait.
    pub fn add(&mut self, sound: &[f32; FRAME], to: Gains, sum: &mut [[f32; 2]; FRAME]) {
        if self.silent(to) {
            return;
        }
        let from = self.gains;
        for (i, (x, out)) in sound.iter().zip(sum.iter_mut()).enumerate() {
            let t = (i + 1) as f32 / FRAME as f32;
            let slide = |a: f32, b: f32| a + (b - a) * t;
            let dull = self.wall.turn(*x);
            let x = x + (dull - x) * slide(self.behind, to.muffled);
            out[0] += x * slide(from.left, to.left);
            out[1] += x * slide(from.right, to.right);
        }
        (self.gains, self.behind) = (to, to.muffled);
    }
}

/// Six voix ensemble ne grésillent pas : au-dessus du seuil, la somme se tasse sans jamais dépasser un.
pub fn finish(sum: &mut [[f32; 2]; FRAME]) {
    let soft = |x: f32| {
        let over = x.abs() - SOFT_FROM;
        if over <= 0.0 {
            return x;
        }
        let room = 1.0 - SOFT_FROM;
        (SOFT_FROM + room * (over / room).tanh()).copysign(x)
    };
    for pair in sum {
        *pair = pair.map(soft);
    }
}

/// Le niveau d'une trame, de 0 à 1 : les lèvres du personnage, et le témoin de celui qui parle.
pub fn level(sound: &[f32]) -> f32 {
    let power = sound.iter().map(|x| x * x).sum::<f32>() / sound.len().max(1) as f32;
    (power.sqrt() * 4.0).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EAR: Ear = Ear { at: [100.0, 200.0, 10.0], right: [1.0, 0.0, 0.0] };

    fn tone(hz: f32) -> [f32; FRAME] {
        std::array::from_fn(|i| (std::f32::consts::TAU * hz * i as f32 / RATE as f32).sin() * 0.5)
    }

    fn strength(sound: &[f32]) -> f32 {
        (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt()
    }

    #[test]
    fn a_voice_fades_with_the_distance_and_stops_at_its_reach() {
        let heard: Vec<f32> = [0.0, 1.0, 3.0, 6.0, 9.0, 11.0, 11.99].iter().map(|&d| loudness(d, 12.0)).collect();
        assert_eq!((heard[0], heard[1]), (1.0, 1.0));
        assert!(heard.windows(2).all(|w| w[0] >= w[1]), "{heard:?}");
        assert!(heard[3] > 0.25 && heard[6] < 0.01, "{heard:?}");
        assert_eq!((loudness(12.0, 12.0), loudness(-1.0, 12.0), loudness(f32::NAN, 12.0)), (0.0, 0.0, 0.0));
        assert!(loudness(20.0, 30.0) > 0.0 && loudness(4.0, 3.0) == 0.0, "crier porte plus loin que chuchoter");
    }

    #[test]
    fn a_voice_comes_from_its_side() {
        let right = around(&EAR, [104.0, 200.0, 10.0], 12.0, 0.0);
        let left = around(&EAR, [96.0, 200.0, 10.0], 12.0, 0.0);
        let front = around(&EAR, [100.0, 204.0, 10.0], 12.0, 0.0);
        assert!(right.right > 1.8 * right.left && right.left > 0.1, "{right:?}");
        assert_eq!((right.left, right.right), (left.right, left.left));
        assert!((front.left - front.right).abs() < 1e-6);
        let here = around(&EAR, EAR.at, 12.0, 0.0);
        assert!(here.left == here.right && here.left > 0.8, "{here:?}");
        let crossed = around(&EAR, [100.1, 200.0, 10.0], 12.0, 0.0);
        assert!((crossed.right - crossed.left).abs() < 0.1, "on se croise : {crossed:?}");
    }

    #[test]
    fn a_wall_lowers_a_voice_and_takes_its_high_notes() {
        let play = |hz: f32, wall: f32| {
            let (mut voice, mut sum) = (Voice::default(), [[0.0; 2]; FRAME]);
            for _ in 0..4 {
                sum = [[0.0; 2]; FRAME];
                voice.add(&tone(hz), around(&EAR, [100.0, 202.0, 10.0], 12.0, wall), &mut sum);
            }
            strength(&sum.map(|p| p[0]))
        };
        assert!(play(300.0, 1.0) < 0.6 * play(300.0, 0.0));
        assert!(play(4_000.0, 1.0) < 0.1 * play(4_000.0, 0.0), "les aigus restent derrière le mur");
    }

    #[test]
    fn the_volume_never_jumps() {
        let (mut voice, mut sum) = (Voice::default(), [[0.0; 2]; FRAME]);
        voice.add(&[0.5; FRAME], center(1.0), &mut sum);
        assert!(sum[0][0] < 0.01 && sum[FRAME - 1][0] > 0.49);
        assert!(sum.windows(2).all(|w| (w[1][0] - w[0][0]).abs() < 0.01), "pas de marche");
    }

    #[test]
    fn six_loud_voices_do_not_crackle() {
        let mut sum = [[0.0; 2]; FRAME];
        for hz in [180.0, 210.0, 240.0, 300.0, 350.0, 410.0] {
            Voice { gains: center(1.0), ..Default::default() }.add(&tone(hz), center(1.0), &mut sum);
        }
        assert!(sum.iter().any(|p| p[0].abs() > 1.2), "la somme dépasse bien");
        finish(&mut sum);
        assert!(sum.iter().flatten().all(|x| x.abs() <= 1.0));
        let mut quiet = [[0.3; 2]; FRAME];
        finish(&mut quiet);
        assert_eq!(quiet, [[0.3; 2]; FRAME], "une voix seule n'est pas touchée");
    }

    #[test]
    fn a_radio_keeps_the_middle_only() {
        let through = |hz: f32| {
            let mut radio = Device::radio();
            let mut sound = tone(hz);
            for _ in 0..4 {
                sound = tone(hz);
                radio.turn(&mut sound);
            }
            strength(&sound)
        };
        let middle = through(1_000.0);
        assert!(through(80.0) < 0.2 * middle && through(9_000.0) < 0.4 * middle, "{} {} {middle}", through(80.0), through(9_000.0));
        assert!(level(&tone(200.0)) > 0.9 && level(&[0.0; 960]) == 0.0);
    }
}
