//! Ce que se disent les deux côtés du pont : celui qui décide (`macca-bridge`) et celui qui sait le demander au jeu
//! (`macca-game`). Des types et de petits calculs, la liste de tout ce que l'un demande à l'autre ([`contract`]) et de quoi
//! la faire passer d'une DLL à l'autre ([`wire`], [`client`]). Rien du jeu.

use std::f32::consts::{PI, TAU};

pub mod call;
pub mod client;
pub mod contract;
pub mod cost;
pub mod shapes;
pub mod shared;
pub mod wire;

use macca_sync::{VehiclePose, angle_to_radians, vehicle_flags};

/// Fait `f` en rattrapant une panique : rien ne doit remonter dans le code du jeu. La première panique de chaque
/// `what` est dite au journal.
pub fn guarded<R: Default>(what: &'static str, f: impl FnOnce() -> R) -> R {
    caught(what, f).unwrap_or_default()
}

/// Comme [`guarded`] ; `None` : une panique.
pub fn caught<R>(what: &'static str, f: impl FnOnce() -> R) -> Option<R> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|e| say_panic(what, &*e)).ok()
}

#[cold]
fn say_panic(what: &'static str, e: &(dyn std::any::Any + Send)) {
    static SEEN: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
    let mut seen = SEEN.lock().unwrap_or_else(|p| p.into_inner());
    if !seen.contains(&what) {
        seen.push(what);
        let text = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        tracing::warn!(target: "macca_bridge", "pont : {what} a paniqué (rattrapé, le jeu continue) : {text}");
    }
}

/// Lue par `IsPedStill`, `Walking`, `Running`, `Sprinting`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gait {
    Still,
    Walk,
    Run,
    Sprint,
}

impl Gait {
    /// La plus rapide des deux.
    pub fn faster(self, other: Gait) -> Gait {
        if (other as u8) > (self as u8) { other } else { self }
    }

    /// Intensité de la tâche 4e (1,0 marche 1,5 m/s ; 2,0 course 2,1-2,5 m/s).
    pub fn task_intensity(self) -> f32 {
        match self {
            Gait::Still | Gait::Walk => 1.0,
            Gait::Run => 2.0,
            Gait::Sprint => 3.0,
        }
    }

    /// Par la vitesse au sol : le jeu ne dit pas toujours « course » pour le joueur.
    pub fn from_speed(v: f32) -> Gait {
        if v < 0.3 {
            Gait::Still
        } else if v < 2.6 {
            Gait::Walk
        } else if v < 5.5 {
            Gait::Run
        } else {
            Gait::Sprint
        }
    }
}

/// Heure de scène en ms, position et vitesse monde, cap en radians.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub time_ms: u64,
    pub position: [f32; 3],
    pub heading: f32,
    pub velocity: [f32; 3],
    pub gait: Gait,
    /// Les gestes : bits de `macca_sync::flags` (saut, chute, nage, escalade, corps tombé, accroupi, visée).
    pub flags: u8,
    /// Mort : la pose suit le corps.
    pub dead: bool,
}

/// Le chemin affiché à une heure : sa vitesse (m/s) et sa vitesse de virage (rad/s).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pace {
    pub velocity: [f32; 3],
    pub turn: f32,
}

/// Sous cette vitesse demandée, un joueur a lâché le stick.
pub const STANDING: f32 = 0.3;

/// L'écart au sol, sans la hauteur.
pub fn flat_distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

pub fn ground_speed(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1]).sqrt()
}

/// De `a` à `b` par le plus court, signé.
pub fn angle_to(a: f32, b: f32) -> f32 {
    (b - a + PI).rem_euclid(TAU) - PI
}

/// Les commandes : volant −1 à 1, accélérateur −1 à 1 (négatif : marche arrière), frein et frein à main 0 à 1.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Controls {
    pub steer: f32,
    pub throttle: f32,
    pub brake: f32,
    pub handbrake: f32,
}

/// Une pose de véhicule : heure de scène en ms, position, rotation (radians, ordre 2), vitesse (m/s), les commandes de
/// son conducteur quand elle les porte.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VehiclePath {
    pub time_ms: u64,
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub velocity: [f32; 3],
    pub controls: Option<Controls>,
    /// Les drapeaux de la pose (`signals`).
    pub flags: u16,
}

impl VehiclePath {
    pub fn from_sync(p: &VehiclePose, time_ms: u64) -> VehiclePath {
        VehiclePath {
            time_ms,
            position: p.position,
            rotation: p.rotation.map(angle_to_radians),
            velocity: p.velocity.map(|c| f32::from(c) / 100.0),
            controls: of_pose(p),
            flags: p.flags,
        }
    }
}

/// Dans la pose : volant et accélérateur sur un i8 (−127 à 127), frein sur un u8, frein à main dans les drapeaux.
pub fn put(p: &mut VehiclePose, c: &Controls) {
    let signed = |x: f32| (x.clamp(-1.0, 1.0) * 127.0).round() as i8;
    (p.steering, p.throttle, p.brake) = (signed(c.steer), signed(c.throttle) as u8, (c.brake.clamp(0.0, 1.0) * 255.0).round() as u8);
    let handbrake = if c.handbrake > 0.5 { vehicle_flags::HANDBRAKE } else { 0 };
    p.flags = (p.flags & !vehicle_flags::HANDBRAKE) | vehicle_flags::CONTROLS | handbrake;
}

/// Les commandes d'une pose, si elle les porte.
pub fn of_pose(p: &VehiclePose) -> Option<Controls> {
    (p.flags & vehicle_flags::CONTROLS != 0).then(|| Controls {
        steer: f32::from(p.steering) / 127.0,
        throttle: f32::from(p.throttle as i8) / 127.0,
        brake: f32::from(p.brake) / 255.0,
        handbrake: if p.flags & vehicle_flags::HANDBRAKE != 0 { 1.0 } else { 0.0 },
    })
}

/// Entre deux commandes ; le frein à main de la plus proche.
pub fn lerp(a: &Controls, b: &Controls, k: f32) -> Controls {
    let m = |x: f32, y: f32| x + (y - x) * k;
    Controls { steer: m(a.steer, b.steer), throttle: m(a.throttle, b.throttle), brake: m(a.brake, b.brake), handbrake: if k < 0.5 { a.handbrake } else { b.handbrake } }
}

/// L'empreinte d'un nom de modèle, comme `GetHashKey`.
pub fn joaat(name: &str) -> u32 {
    let mut h = 0u32;
    for &b in name.as_bytes() {
        h = h.wrapping_add(u32::from(b.to_ascii_lowercase()));
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controls_go_through_the_pose() {
        let c = Controls { steer: -0.5, throttle: -1.0, brake: 0.25, handbrake: 1.0 };
        let mut p = VehiclePose::default();
        assert_eq!(of_pose(&p), None);
        put(&mut p, &c);
        let back = of_pose(&p).unwrap();
        assert!((back.steer - c.steer).abs() < 0.02 && back.throttle == c.throttle && (back.brake - c.brake).abs() < 0.02 && back.handbrake == 1.0, "{back:?}");
        put(&mut p, &Controls { steer: 3.0, handbrake: 0.0, ..c });
        assert_eq!(p.steering, 127, "plafonné");
        assert_eq!(of_pose(&p).unwrap().handbrake, 0.0, "relâché");
        let half = lerp(&Controls::default(), &Controls { steer: 1.0, ..Controls::default() }, 0.5);
        assert!((half.steer - 0.5).abs() < 1e-6);
    }
    #[test]
    fn joaat_matches_the_game() {
        assert_eq!(super::joaat("adder"), 0xb779a091);
    }
}
