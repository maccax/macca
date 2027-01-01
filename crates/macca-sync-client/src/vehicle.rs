//! Le véhicule d'un autre joueur : créé par la tâche du jeu, retiré. Avec un conducteur (la marionnette de son joueur, assise au
//! volant) : mené par le volant et les pédales reçus, tenus à chaque pas de simulation et corrigés vers sa pose ; freiné à
//! l'arrêt par la tâche de conduite du jeu, qui le mène aussi quand la pose n'a pas de commandes. Sans conducteur : poussé par la
//! vitesse reçue, corrigée à l'horizontale seulement. Replacé au-delà de PLACE_M ; posé à chaque image tant que le jeu le fige
//! (sa naissance). Au volant sans consigne, une marionnette freine : poussée, la copie glissait roues bloquées, et la correction
//! en hauteur la faisait sauter sur place.

use std::collections::VecDeque;
use std::sync::OnceLock;
use std::time::Instant;

use super::api::{self, Controls};
use super::births::Stage;
pub use super::api::VehiclePath as Pose;
use super::controls;
use super::driver::DISPLAY_DELAY_MS;
use super::footing::{self, Footing};
use super::game::{self, Ref};
use super::puppet::{BIRTH_AGAIN_MS, BIRTHS_MAX};
use super::push::{self, Glide, Push};
use super::signals::{self, Signals};
use super::vehicle_rail::Family;
use super::{vehicle_look, vehicle_rail, vehicle_wear};
use crate::{models, tasks};
use macca_sync::{NetId, PartChanges, VehicleLook, VehiclePose, VehicleWear};

#[cfg(test)]
mod coast;

/// Au-delà, le véhicule est replacé ; en deçà, sa vitesse corrige l'écart en 1/GAIN s, au plus CORRECTION_MAX m/s.
const PLACE_M: f32 = 8.0;
const GAIN: f32 = 3.0;
const CORRECTION_MAX: f32 = 15.0;
/// Prolongement après la dernière pose, puis gel.
const EXTRAPOLATION_MS: u64 = 250;
/// Des émissions distantes de 80 à 300 ms, jusqu'à cinq pertes consécutives à 20 Hz.
const SPACED_MS: std::ops::RangeInclusive<u64> = 80..=300;
/// Pour une reprise sur arrêt confirmé, devancer sa position au plus d'une émission à 20 Hz.
const STOP_LEAD_MS: u64 = 50;
const REST_M: f32 = 0.12;
/// Durée minimale de reprise après un stationnement.
const MIN_DEPARTURE_MS: u64 = 50;
/// Sous FROZEN_SPEED alors que la pose dit plus de MOVING_SPEED : la copie est figée par le jeu. Arrêtée, elle l'est aussi un
/// instant en démarrant : il faut FROZEN_PASSES passages de suite ; et poser une copie la fige (un hélicoptère le restait tout
/// son vol) : tous les FROZEN_AGAIN, elle est réveillée et menée de nouveau.
const FROZEN_SPEED: f32 = 0.05;
const FROZEN_PASSES: u32 = 8;
const FROZEN_AGAIN: u32 = 60;
/// Sans corps physique et à l'arrêt, reposée seulement au-delà : sa hauteur est celle de ses roues ici.
const BODILESS_M: f32 = 0.3;
const BODILESS_HEIGHT_M: f32 = 1.0;
const MOVING_SPEED: f32 = 1.0;
/// Posé un peu au-dessus de sa pose, il retombe sur ses roues : à la hauteur exacte, ses roues partent dans la route.
const PLACE_LIFT_M: f32 = 0.3;
/// Sa vitesse verticale baisse plus vite que ça, en m/s², d'une pose à une autre d'au moins DROP_OVER_MS : elle est en l'air. Une chute libre en fait 9,8 ; le haut d'une rampe, 3,8 à 5 m/s
/// (prise pour une chute, sa route absente ne la tenait qu'une fois arrêtée, 2,1 m trop bas).
const DROP: f32 = -7.0;
const DROP_OVER_MS: u64 = 150;

/// Pendant un trou, prolonger le virage seulement si le cap et la vitesse tournent ensemble.
/// Un choc, une glissade ou deux poses trop espacées ne donnent pas un arc fiable.
fn bend(poses: &[Pose]) -> Option<f32> {
    const MIN_SPEED: f32 = 4.0;
    const MAX_ACCEL: f32 = 20.0;
    const MAX_TURN: f32 = 1.5;
    let [.., a, b] = poses else { return None };
    let ms = b.time_ms.saturating_sub(a.time_ms);
    if ms == 0 || ms > EXTRAPOLATION_MS || a.rotation[2] == b.rotation[2] {
        return None;
    }
    let dt = ms as f32 / 1000.0;
    let [x, y, _] = a.velocity;
    let [u, v, _] = b.velocity;
    let dot = x * u + y * v;
    // Au pas (< 4 m/s) ou au-delà de 20 m/s², garder la tangente.
    if dot < MIN_SPEED * MIN_SPEED || (u - x).powi(2) + (v - y).powi(2) > (MAX_ACCEL * dt).powi(2) {
        return None;
    }
    let yaw = signed_gap(a.rotation[2], b.rotation[2]);
    if yaw == 0.0 || yaw.abs() > MAX_TURN * dt {
        return None;
    }
    let path = (x * v - y * u).atan2(dot);
    // Au plus un quart d'écart entre les deux angles.
    ((path - yaw).abs() <= 0.25 * yaw.abs()).then_some(yaw / dt)
}

/// Entre deux poses ; la dernière prolongée EXTRAPOLATION_MS sur son arc ou tout droit, puis figée.
pub fn interpolate(poses: &[Pose], time_ms: u64) -> Option<Pose> {
    let first = *poses.first()?;
    if time_ms <= first.time_ms {
        return Some(first);
    }
    for w in poses.windows(2) {
        let (a, b) = (w[0], w[1]);
        if time_ms <= b.time_ms {
            let k = (time_ms - a.time_ms) as f32 / (b.time_ms - a.time_ms).max(1) as f32;
            let lerp = |x: [f32; 3], y: [f32; 3]| [x[0] + (y[0] - x[0]) * k, x[1] + (y[1] - x[1]) * k, x[2] + (y[2] - x[2]) * k];
            let angle = |x: f32, y: f32| {
                let d = (y - x + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                x + d * k
            };
            return Some(Pose {
                time_ms,
                position: lerp(a.position, b.position),
                rotation: [angle(a.rotation[0], b.rotation[0]), angle(a.rotation[1], b.rotation[1]), angle(a.rotation[2], b.rotation[2])],
                velocity: lerp(a.velocity, b.velocity),
                controls: match (a.controls, b.controls) {
                    (Some(x), Some(y)) => Some(api::lerp(&x, &y, k)),
                    (x, y) => if k < 0.5 { x } else { y },
                },
                flags: if k < 0.5 { a.flags } else { b.flags },
            });
        }
    }
    let mut p = *poses.last()?;
    let s = (time_ms - p.time_ms).min(EXTRAPOLATION_MS) as f32 / 1000.0;
    if let Some(turn) = bend(poses) {
        let angle = turn * s;
        let (sin, cos) = angle.sin_cos();
        let [x, y, _] = p.velocity;
        let along = sin / turn;
        // (1 − cos) / turn sans perte de précision dans les courbes légères.
        let side = along * sin / (1.0 + cos);
        p.position[0] += along * x - side * y;
        p.position[1] += side * x + along * y;
        p.rotation[2] += angle;
        p.velocity[0] = cos * x - sin * y;
        p.velocity[1] = sin * x + cos * y;
    } else {
        p.position[0] += p.velocity[0] * s;
        p.position[1] += p.velocity[1] * s;
    }
    p.position[2] += p.velocity[2] * s;
    // Figé : à l'arrêt (sa dernière vitesse, imposée sans fin, le ferait partir seul), sans commandes.
    if time_ms - p.time_ms > EXTRAPOLATION_MS {
        (p.velocity, p.controls) = ([0.0; 3], None);
    }
    p.time_ms = time_ms;
    Some(p)
}

/// Sur le rail au sol, prolonger brièvement une variation de vitesse déjà mesurée.
/// Pas de commande supplémentaire. La direction reste celle de l'arc ou de la tangente.
fn continue_speed(poses: &[Pose], target: &mut Pose) {
    const ACCEL_MS: u64 = 100;
    const MAX_ACCEL: f32 = 12.0;
    let [.., a, b] = poses else { return };
    if target.time_ms <= b.time_ms {
        return;
    }
    let dt = b.time_ms.saturating_sub(a.time_ms);
    let (Some(before), Some(now)) = (a.controls, b.controls) else { return };
    if !(20..=2 * ACCEL_MS).contains(&dt) || before.handbrake > 0.05 || now.handbrake > 0.05
        || before.throttle < 0.0 || now.throttle < 0.0 || (now.throttle - before.throttle).abs() > 0.2
        || (now.brake - before.brake).abs() > 0.2 || a.velocity[2].abs() > 4.0 || b.velocity[2].abs() > 4.0
    {
        return;
    }
    let [x, y, _] = a.velocity;
    let [u, v, _] = b.velocity;
    let interval = dt as f32 / 1000.0;
    let speed2 = u * u + v * v;
    if speed2 < 10.0 * 10.0 || (u - x).powi(2) + (v - y).powi(2) > (20.0 * interval).powi(2) {
        return;
    }
    let speed = speed2.sqrt();
    let previous = (x * x + y * y).sqrt();
    let delta = speed - previous;
    // Écarter le bruit de quantification, les chocs et les poses incompatibles avec le trajet.
    if delta.abs() < 0.02 || !(previous - MAX_ACCEL * interval..=previous + MAX_ACCEL * interval).contains(&speed)
        || (delta > 0.0 && now.brake > 0.05)
        || (0..2).any(|i| (b.position[i] - a.position[i] - 0.5 * interval * (a.velocity[i] + b.velocity[i])).abs() > 0.5)
    {
        return;
    }
    // Accélération constante pendant h, puis vitesse constante jusqu'au gel.
    // Au maximum 1,2 m/s de variation et 24 cm de déplacement supplémentaire en 250 ms.
    let t = (target.time_ms - b.time_ms).min(EXTRAPOLATION_MS) as f32 / 1000.0;
    let h = t.min(ACCEL_MS as f32 / 1000.0);
    let ratio = (delta / interval).clamp(-MAX_ACCEL, MAX_ACCEL) * h / speed;
    let travel = ratio * (1.0 - 0.5 * h / t);
    for i in 0..2 {
        target.position[i] += (target.position[i] - b.position[i]) * travel;
        target.velocity[i] *= 1.0 + ratio;
    }
}

/// Entre deux relevés espacés, intégrer la variation de vitesse plutôt que
/// couper le virage en ligne droite. La correction s'annule aux deux extrémités.
fn between_samples(a: &Pose, b: &Pose, target: &mut Pose) {
    if target.time_ms <= a.time_ms || target.time_ms >= b.time_ms {
        return;
    }
    let gap = b.time_ms - a.time_ms;
    if !SPACED_MS.contains(&gap) {
        return;
    }
    let dt = gap as f32 / 1000.0;
    let delta = [0, 1].map(|i| a.velocity[i] - b.velocity[i]);
    let size = delta[0] * delta[0] + delta[1] * delta[1];
    // Écarter le bruit de quantification, les chocs et les changements de route.
    if !(0.05_f32.powi(2)..=(16.0 * dt).powi(2)).contains(&size) {
        return;
    }
    let tolerance = (dt * size.sqrt() * 0.2).clamp(0.01, 0.1);
    if (0..3).any(|i| (b.position[i] - a.position[i] - (a.velocity[i] + b.velocity[i]) * (0.5 * dt)).abs() > tolerance) {
        return;
    }
    for p in [a, b] {
        let Some(c) = p.controls else { return };
        let [x, y, z] = p.velocity;
        if c.handbrake > 0.05 || c.throttle < 0.0 || z.abs() > 4.0 {
            return;
        }
        let (sin, cos) = p.rotation[2].sin_cos();
        let forward = y * cos - x * sin;
        if forward < 10.0 || (x * cos + y * sin).abs() > 0.05 * forward {
            return;
        }
    }
    let [x, y, _] = a.velocity;
    let [u, v, _] = b.velocity;
    let turn = (x * v - y * u).atan2(x * u + y * v);
    let yaw = signed_gap(a.rotation[2], b.rotation[2]);
    if (turn - yaw).abs() > (0.25 * yaw.abs()).max(0.002) {
        return;
    }
    // À accélération constante, l'écart à la corde vaut (v0 - v1) × dt × k(1 - k)/2.
    // À 16 m/s² et 300 ms, il atteint au plus 18 cm au milieu. Garder la hauteur.
    let k = (target.time_ms - a.time_ms) as f32 / gap as f32;
    let amount = 0.5 * dt * k * (1.0 - k);
    for i in [0, 1] {
        target.position[i] += amount * delta[i];
    }
}

/// Ce que reçoit le véhicule cette image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Order {
    /// Trop loin : à cette pose.
    Place([f32; 3], [f32; 3]),
    /// La vitesse à imposer et la rotation à poser.
    Drive([f32; 3], [f32; 3]),
}

/// La hauteur n'est pas corrigée : chaque copie repose sur ses roues et ses suspensions (la corriger la faisait sauter).
pub fn order(current: [f32; 3], wanted: &Pose) -> Order {
    let gap = [wanted.position[0] - current[0], wanted.position[1] - current[1], wanted.position[2] - current[2]];
    let distance = (gap[0] * gap[0] + gap[1] * gap[1] + gap[2] * gap[2]).sqrt();
    if distance > PLACE_M {
        return Order::Place(wanted.position, wanted.rotation);
    }
    let flat = (gap[0] * gap[0] + gap[1] * gap[1]).sqrt();
    let scale = if flat * GAIN > CORRECTION_MAX { CORRECTION_MAX / (flat * GAIN) } else { 1.0 };
    let v = [wanted.velocity[0] + gap[0] * GAIN * scale, wanted.velocity[1] + gap[1] * GAIN * scale, wanted.velocity[2]];
    Order::Drive(v, wanted.rotation)
}

/// Créée par le serveur et jamais conduite, elle est tombée, ou a glissé dans une pente : sa place est celle où elle s'est posée ici, à moins d'un mètre près. Sinon, sans corps une fois endormie,
/// elle était remise à sa naissance, et retombait, sans fin (0,7 m de glissade et deux sauts en douze secondes, 01/01/2027). Partie plus loin, elle y revient
/// PARK_TRIES fois si elle est tombée : née au bord d'un toit, elle en retombait toutes les trois secondes. Poussée sur le plat, elle y revient toujours : sa place est la même pour tous.
fn landed(wanted: [f32; 3], current: [f32; 3], returns: u8) -> [f32; 3] {
    let (drop, aside) = (wanted[2] - current[2], api::flat_distance(wanted, current));
    let here = (-BODILESS_M..SETTLE_M).contains(&drop) && aside < 1.0;
    let fell = returns >= PARK_TRIES && drop > FELL_M && drop.hypot(aside) < PLACE_M;
    if here || fell { current } else { wanted }
}

/// Ce qu'elle fait vers l'avant, en m/s. Rien quand elle glisse de côté : cette vitesse-là efface l'autre, et la copie d'une voiture poussée de travers ne bougeait pas (1,6 et 3,3 m manqués,
/// 02/01/2027).
fn rolls(velocity: [f32; 3], yaw: f32) -> Option<f32> {
    let (sin, cos) = yaw.sin_cos();
    let (ahead, aside) = (velocity[1] * cos - velocity[0] * sin, velocity[0] * cos + velocity[1] * sin);
    (aside.abs() <= 0.5 * ahead.abs()).then_some(ahead)
}

/// La hauteur de sa route là où elle est : en retard dans une pente, elle est plus bas que sa pose sans manquer de sol. La pente se lit dans sa vitesse.
fn on_its_way(current: [f32; 3], wanted: &Pose) -> [f32; 3] {
    let v = wanted.velocity;
    let speed = v[0].hypot(v[1]);
    let late = if speed < MOVING_SPEED { 0.0 } else { ((wanted.position[0] - current[0]) * v[0] + (wanted.position[1] - current[1]) * v[1]) / speed };
    [current[0], current[1], wanted.position[2] - late * v[2] / speed.max(MOVING_SPEED)]
}

/// Conduit par le jeu : le point de son arc LEAD_S devant sa pose, la vitesse reçue plus le retard le long de la route
/// (CATCH_UP par seconde, plafonnée) ; une nouvelle tâche toutes les TASK_MS au plus. À l'arrêt (sous STOP_SPEED),
/// freiné. Le style de conduite : aucun comportement de circulation (feux, autres véhicules).
const LEAD_S: f32 = 1.0;
const CATCH_UP: f32 = 0.8;
const TASK_MS: u64 = 250;
const STOP_SPEED: f32 = 0.5;
/// Moteur coupé et sous cette vitesse, un aéronef est posé : laissé à la physique.
const AIR_STILL: f32 = 0.3;
const DRIVING_STYLE: u32 = 0;
/// À l'arrêt avant sa pose, il la rejoint à une vitesse de son écart (m/s par m), au plus APPROACH_MAX.
const APPROACH_MAX: f32 = 5.0;
/// À l'arrêt, jamais poussé : contre un obstacle (sa place prise), il sautillait sans fin. À plus de SETTLE_M de sa pose : avec
/// son conducteur, il la rejoint les PARK_RETRY_MS premières ; ensuite, replacé PARK_TRIES fois au plus, PARK_RETRY_MS d'écart.
/// La tâche de conduite s'arrête d'elle-même à 1 m environ du but.
const SETTLE_M: f32 = 2.0;
const _: () = assert!(footing::NEW_UNDER_M < SETTLE_M);
/// Plus bas que ça, une voiture du serveur est tombée de là où elle est née ; moins, un choc l'a poussée.
const FELL_M: f32 = 0.8;
const PARK_TRIES: u8 = 2;
/// Muette depuis tant, une voiture dont la dernière pose est celle du serveur est garée : un conducteur aurait déjà envoyé la sienne.
const PARKED_MS: u64 = 1000;
const PARK_RETRY_MS: u64 = 3000;
/// Le jeu a-t-il encore la copie ? Demandé toutes les EXISTS_EVERY_MS.
const EXISTS_EVERY_MS: u64 = 1000;
/// Vérifier une seconde fois sur une autre image avant de remplacer une voiture du jeu.
const RECHECK_MS: u64 = 250;
/// Son lacet n'est réécrit qu'au-delà de 2° d'écart : à chaque image, la rotation cogne ses ressorts.
const YAW_SLACK: f32 = 0.035;
/// Une voiture figée n'est reposée qu'au-delà de 2 cm ou d'un demi-degré : une plateforme de concession tourne lentement.
const STILL_M: f32 = 0.02;
const STILL_TURN: f32 = 0.009;
/// Une voiture sans corps physique, au loin, inclinée de moins que ça (1,5°) : posée à plat.
const FLAT: f32 = 0.026;

/// Comment une copie est menée. Sur une vraie route (70 s, trois tours), les commandes tenues la replacent 1 à 3 fois, à
/// 1,4 à 1,9 m d'écart moyen ; la tâche de conduite seule, 6 à 11 fois, à 2,0 à 2,8 m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    /// La tâche de conduite du jeu vers un point devant sa pose (`MACCA_VEHICLE_CONTROLS=off`).
    Task,
    /// Les commandes reçues, tenues à chaque pas de simulation et corrigées vers sa pose (`MACCA_VEHICLE_CONTROLS=wheels`).
    Wheels,
    /// De même, et sur son rail (`vehicle_rail.rs`).
    Rail,
}

/// Ce que mes balles y cassent, relu au plus toutes les HIT_EVERY_MS.
const HIT_EVERY_MS: u64 = 200;
/// Ses places libres, revues toutes les KEEP_MS quand je suis à moins de RESERVE_M (la touche ne vise pas plus loin).
const KEEP_MS: u64 = 500;
const RESERVE_M: f32 = 25.0;
/// La copie du conducteur, seule conductrice : redite toutes les EXCLUSIVE_MS (le jeu l'oublie de temps en temps), et attendue
/// à son volant toutes les EXCLUSIVE_CHECK_MS.
const EXCLUSIVE_MS: u64 = 2000;
const EXCLUSIVE_CHECK_MS: u64 = 250;

/// Le relevé (hauteur, roues) : toutes les CHECK_MS.
const CHECK_MS: u64 = 250;

/// Ces relevés ne servent qu'aux essais (0,1 ms par image en ville).
fn checking() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| ["MACCA_PUPPET_TRACE", "MACCA_VEHICLE_CHECK", "MACCA_VEHICLE_MIRROR"].iter().any(|v| std::env::var_os(v).is_some()) && !super::cost::detailed())
}

fn setting() -> Mode {
    static SETTING: OnceLock<Mode> = OnceLock::new();
    *SETTING.get_or_init(|| match std::env::var("MACCA_VEHICLE_CONTROLS").as_deref().map(str::trim) {
        Ok("off") => Mode::Task,
        Ok("wheels") => Mode::Wheels,
        _ => Mode::Rail,
    })
}

/// Aux commandes reçues, la correction qui ramène la copie sur sa pose : l'angle de braquage qu'il faudrait (l'écart de
/// cap, plus celui de côté vu à CROSS_GAIN par mètre à sa vitesse), rapporté au braquage des roues STEER_ANGLE ; puis
/// l'écart de vitesse et le retard, en accélérateur ou en frein.
const STEER_ANGLE: f32 = 0.6;
const CROSS_GAIN: f32 = 0.8;
const STEER_FIX_MAX: f32 = 0.5;
const LAG_GAIN: f32 = 0.8;
const PEDAL_GAIN: f32 = 0.15;
const PEDAL_FIX_MAX: f32 = 0.7;

/// `yaw`, `velocity` : ceux de la copie. Le volant est positif vers la gauche.
fn corrected(c: &Controls, current: [f32; 3], yaw: f32, velocity: [f32; 3], wanted: &Pose) -> Controls {
    let (sin, cos) = wanted.rotation[2].sin_cos();
    let (ahead, left) = ([-sin, cos], [-cos, -sin]);
    let gap = [wanted.position[0] - current[0], wanted.position[1] - current[1]];
    let dot = |a: [f32; 2], b: [f32; 2]| a[0] * b[0] + a[1] * b[1];
    let (lag, side) = (dot(gap, ahead), dot(gap, left));
    let pace = dot([wanted.velocity[0], wanted.velocity[1]], ahead);
    let own = dot([velocity[0], velocity[1]], [-yaw.sin(), yaw.cos()]);
    let turn = signed_gap(yaw, wanted.rotation[2]);
    // En marche arrière, le même braquage tourne dans l'autre sens.
    let way = if pace < -STOP_SPEED { -1.0 } else { 1.0 };
    let angle = turn * way + (side * CROSS_GAIN / pace.abs().max(4.0)).atan();
    let steer = (c.steer + (angle / STEER_ANGLE).clamp(-STEER_FIX_MAX, STEER_FIX_MAX)).clamp(-1.0, 1.0);
    let push = ((pace + lag * LAG_GAIN - own) * PEDAL_GAIN).clamp(-PEDAL_FIX_MAX, PEDAL_FIX_MAX);
    // Le long de la marche : la poussée qui manque ; ce qui dépasse l'accélérateur reçu devient du frein.
    let drive = c.throttle.abs() - c.brake + push * way;
    let (gas, brake) = (drive.clamp(0.0, 1.0), (-drive).clamp(0.0, 1.0));
    Controls { steer, throttle: gas * way, brake, handbrake: c.handbrake }
}

/// À l'arrêt sur sa pose, rien ne la mène plus que ses commandes ; elle repart dès qu'il accélère, ou si elle s'est écartée. `was` : elle
/// l'était déjà.
fn rests(c: &Controls, speed: f32, gap: f32, yaw: f32, was: bool) -> bool {
    let (near, straight) = if was { (0.4, 0.1) } else { (REST_M, YAW_SLACK) };
    let pulls = c.throttle.abs() > 0.05 && c.brake < 0.1 && c.handbrake < 0.1;
    speed < 0.1 && gap < near && yaw < straight && !pulls
}

/// Son volant, ses pédales (les pneus qui patinent sur place), et le frein à main pour qu'elle ne glisse pas.
fn at_rest(c: &Controls) -> Controls {
    Controls { handbrake: 1.0, ..*c }
}

fn braked_stop(p: &Pose) -> bool {
    p.velocity == [0.0; 3]
        && p.controls.is_some_and(|c| c.throttle.abs() <= 0.05 && (c.brake >= 0.1 || c.handbrake >= 0.1))
}

/// Le relevé depuis le dernier journal : sa hauteur au-dessus du sol (somme, plus basse, plus haute) et ses quatre roues
/// au sol.
#[derive(Default)]
struct Checks {
    samples: u32,
    on_wheels: u32,
    /// Son plus grand coup de volant : le voulu, le sien.
    steer: (f32, f32),
    height: (f32, f32, f32),
}

pub(super) fn angle_gap(a: f32, b: f32) -> f32 {
    signed_gap(a, b).abs()
}

/// De `a` à `b` par le plus court, en radians.
fn signed_gap(a: f32, b: f32) -> f32 {
    (b - a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

/// La vitesse de virage (rad/s) tirée de deux poses, lissée sur TURN_SMOOTH_S ; nulle après un trou de TURN_GAP_S.
const TURN_SMOOTH_S: f32 = 0.2;
const TURN_GAP_S: f32 = 0.5;

fn turn_rate(before: f32, a: &Pose, b: &Pose) -> f32 {
    let dt = b.time_ms.saturating_sub(a.time_ms) as f32 / 1000.0;
    if dt <= 0.0 || dt > TURN_GAP_S {
        return 0.0;
    }
    before + (signed_gap(a.rotation[2], b.rotation[2]) / dt - before) * (dt / TURN_SMOOTH_S).min(1.0)
}

/// Une nouvelle instance peut amener la voiture ailleurs avant son prochain Create.
/// Au changement de mandat seulement, garder le trajet si la plus grande des deux
/// vitesses couvre la distance, avec la marge habituelle de replacement.
fn separate_routes(a: &Pose, b: &Pose) -> bool {
    let squared = |v: [f32; 3]| v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    let dt = b.time_ms.saturating_sub(a.time_ms) as f32 / 1000.0;
    let reach = PLACE_M + dt * squared(a.velocity).max(squared(b.velocity)).sqrt();
    squared([0, 1, 2].map(|i| b.position[i] - a.position[i])) > reach * reach
}

/// Quand le retard augmente vite, la cible avance moins vite que la voiture d'origine.
/// Seul le rail au sol en tient compte. Conserver la vitesse verticale et les commandes.
fn rail_target(mut wanted: Pose, rate: f32) -> Pose {
    wanted.velocity[0] *= rate;
    wanted.velocity[1] *= rate;
    wanted
}

#[derive(Debug)]
enum State {
    /// Son modèle pas encore connu ici (le registre du jeu lu trop tôt) : son identité, et les essais restants.
    Unknown(u64, u8),
    Loading,
    Creating(u64),
    Ready(Ref),
    Missing { local: Ref, fresh: bool, since: u64 },
    Failed,
}

/// La marionnette posée en conductrice exclusive de la copie, et la prochaine vérification.
#[derive(Default)]
struct Exclusive {
    driver: Option<Ref>,
    due_ms: u64,
}

#[derive(Debug, PartialEq, Eq)]
enum ExclusiveAct {
    Nothing,
    /// La poser (ou la redire) si elle est assise au volant.
    Check,
    Clear,
}

impl Exclusive {
    /// `wanted` : la marionnette du joueur que le serveur met au volant, sauf si ce volant est à moi.
    fn next(&self, wanted: Option<Ref>, now_ms: u64) -> ExclusiveAct {
        if self.driver.is_some() && wanted != self.driver {
            ExclusiveAct::Clear
        } else if wanted.is_some() && now_ms >= self.due_ms {
            ExclusiveAct::Check
        } else {
            ExclusiveAct::Nothing
        }
    }
}

/// La prise disparaît au retrait de la valeur. Les essais peuvent en suivre
/// la durée de vie sans fabriquer une référence vers la physique du jeu.
enum WheelHold {
    Game(controls::Hold),
    #[cfg(test)]
    Witness,
}

/// Gel effectivement observé au repos. La première capture de freinage en
/// fixe la fin, même si une remise des gaz interdit ensuite d'avancer le frein.
struct FrozenRest {
    position: [f32; 3],
    rotation: [f32; 3],
    flags: u16,
    until_ms: u64,
}

pub struct RemoteVehicle {
    pub netid: NetId,
    /// L'empreinte joaat du modèle.
    model: u32,
    state: State,
    /// Heure de scène en ms.
    poses: VecDeque<Pose>,
    /// Son retard : celui du corps de son conducteur.
    delay: super::delay::Delay,
    /// Sans conducteur connu, le retard mesuré sur la dernière pose en mouvement.
    fallback_ms: u16,
    /// Heure de réception de la première pose trop tardive d'une série en mouvement.
    late_since_ms: u64,
    /// Heure du premier arrêt freiné confirmé après le gel. Zéro si aucun (un gel dépasse 250 ms).
    stop_after_gap_ms: u64,
    frozen_rest: Option<FrozenRest>,
    /// Deux poses espacées du même conducteur peuvent infléchir la cible du rail.
    spaced: bool,
    /// (mandat, séquence) de la dernière pose prise. Le mandat local est entièrement consommé.
    last: Option<(u32, u32)>,
    /// Première capture du conducteur courant. Le trajet précédent peut encore être à l'écran.
    driver_from_ms: u64,
    /// Le relevé au journal toutes les 5 s, quand il roule : l'écart moyen et le plus grand, les remises en place, sa
    /// propre vitesse la plus haute.
    stats: (u64, f32, f32, u32, u32),
    own_speed: f32,
    /// Modèle annoncé pour une voiture du jeu. Le pont ne supprime jamais celle-ci.
    adopted: Option<u64>,
    /// `MACCA_VEHICLE_PROBE=1` : les images depuis la création, pendant le sondage des façons de le faire bouger.
    probe: Option<u32>,
    /// Sa vitesse de virage (rad/s), par ses poses.
    turn: f32,
    /// Les passages de suite où le jeu la tient figée alors qu'elle doit bouger.
    frozen: u32,
    /// Un avion, un hélicoptère ou un dirigeable ; lu une fois.
    family: Option<Family>,
    /// La dernière tâche de conduite donnée ; le frein déjà donné à l'arrêt.
    task_ms: u64,
    braking: bool,
    unknown_retry_ms: u64,
    mode: Mode,
    check_ms: u64,
    checks: Checks,
    /// À l'arrêt : depuis quand, les remises à sa pose faites, la dernière.
    stopped_since: Option<u64>,
    /// À l'arrêt sur sa pose ([`rests`]).
    parked: bool,
    /// Les pneus et les vitres que mes balles ont cassés, déjà dits ; quand c'était relu.
    hit: ((u8, u8), u64),
    /// L'état pour lequel elle a été refaite, neuve.
    remade: Option<VehicleWear>,
    /// Son état à sa naissance : des vitres que son modèle n'a pas s'y lisent cassées.
    born: Option<VehicleWear>,
    /// La place où l'on y monte, son volant gardé ([`RemoteVehicle::keep_seat`] ; `ride::FULL` : pleine), et quand c'était vérifié.
    kept: (Option<i8>, u64),
    /// La marionnette de son conducteur, seule conductrice ([`RemoteVehicle::keep_exclusive`]).
    exclusive: Exclusive,
    park_tries: u8,
    /// Créée par le serveur : depuis quand elle est là, si elle est lâchée, et combien de fois elle est revenue à sa naissance.
    ready_ms: u64,
    let_go: bool,
    returns: u8,
    /// Garée, quelqu'un la bouscule-t-il ?
    push: Push,
    /// Garée, poussée par un autre : elle part, rejoint sa route ([`Glide`]), et y est posée à chaque image jusqu'à l'arrêt.
    departs: bool,
    shoved: bool,
    glide: Option<Glide>,
    park_ms: u64,
    /// La dernière fois que le jeu l'a dite là.
    exists_ms: u64,
    /// Les commandes tenues ; les remises en place depuis sa création.
    hold: Option<WheelHold>,
    placed: u32,
    signals: Signals,
    /// Les créations refaites, et pas avant quand.
    births: u8,
    birth_ms: u64,
    /// Son tour de naître, que donne le réseau (`births`) : sans lui, elle ne demande pas non plus son modèle. Prête : elle n'attend plus que lui.
    elected: bool,
    ready: bool,
    /// Quand elle est arrivée, quand son modèle a été là, quand elle a été demandée au jeu : dits au journal à sa naissance.
    waits: [Option<Instant>; 3],
    waits_told: u8,
    /// Les demandes de son modèle restées sans réponse.
    model_tries: u8,
    /// Son apparence chez celui qui la simule ; celle déjà remise à la copie, et quand ; depuis quand elle est attendue ; déjà
    /// recréée pour sa couleur.
    look: Option<VehicleLook>,
    dressed: Option<VehicleLook>,
    dressed_ms: u64,
    waiting_since: Option<u64>,
    reborn: bool,
    /// Figée à sa naissance, depuis quand : elle attend le sol.
    asleep_since: Option<u64>,
    /// Ses pièces changées par un script chez celui qui la simule ; à quelle copie elles ont été données ; elle ne les a pas encore toutes.
    parts: Option<PartChanges>,
    tuned: Option<(Ref, PartChanges)>,
    tuning: bool,
    /// Son état chez celui qui la simule ; celui de la copie, né avec elle puis remis.
    wear: Option<VehicleWear>,
    worn: Option<VehicleWear>,
    wear_ms: u64,
    /// Les relectures des portières qui restent à faire ([`RemoteVehicle::look_at_doors`]).
    door_looks: u8,
    /// Son opacité chez son conducteur, et celle déjà remise.
    opacity: u8,
    shown: u8,
    /// Figée par un script chez celui qui la simule (`EntityMessage::Frozen`), si elle l'est ici, et si, libérée, elle est enfin où il l'a lâchée.
    pinned: bool,
    still: bool,
    arrived: bool,
    /// Le script la tient encore : figée, ou libérée mais pas encore où il l'a lâchée. Sinon, seul un sol qui manque ici la tient.
    scripted: bool,
    footing: Footing,
    /// J'y monte : ses portières sont celles de mon jeu (son simulateur redit, en retard, celles que j'ouvre).
    doors_mine: bool,
}

/// Une copie attend son apparence au plus LOOK_WAIT_MS avant de naître : sa couleur ne change plus ensuite. Un changement est
/// remis au plus toutes les DRESS_MS.
const LOOK_WAIT_MS: u64 = 1500;
const DRESS_MS: u64 = 500;
const WEAR_MS: u64 = 200;
/// Une portière posée se relit, et se redemande si elle n'a pas bougé : le jeu très chargé oublie parfois l'ordre.
const DOOR_LOOKS: u8 = 5;
const DOOR_LOOK_MS: u64 = 700;
const ASLEEP_MAX_MS: u64 = 10_000;

/// Un modèle que le jeu inscrit en cours de partie est trouvé à la relecture du registre : redemandé pendant 20 s.
const UNKNOWN_TRIES: u8 = 40;
const UNKNOWN_RETRY_MS: u64 = 500;

const STATS_MS: u64 = 5000;
const WAIT_TOLD_S: u64 = 5;

impl RemoteVehicle {
    pub fn new(netid: NetId, model: u32, first: Option<Pose>) -> RemoteVehicle {
        RemoteVehicle {
            netid,
            model,
            state: State::Loading,
            poses: first.into_iter().collect(),
            delay: Default::default(),
            fallback_ms: 0,
            late_since_ms: 0,
            stop_after_gap_ms: 0,
            frozen_rest: None,
            spaced: false,
            last: None,
            driver_from_ms: 0,
            stats: (0, 0.0, 0.0, 0, 0),
            own_speed: 0.0,
            adopted: None,
            probe: None,
            unknown_retry_ms: 0,
            turn: 0.0,
            frozen: 0,
            family: None,
            task_ms: 0,
            braking: false,
            mode: setting(),
            check_ms: 0,
            checks: Checks::default(),
            stopped_since: None,
            parked: false,
            hit: ((0, 0), 0),
            remade: None,
            born: None,
            kept: (None, 0),
            exclusive: Exclusive::default(),
            park_tries: 0,
            ready_ms: 0,
            let_go: false,
            returns: 0,
            push: Push::default(),
            departs: false,
            shoved: false,
            glide: None,
            park_ms: 0,
            exists_ms: 0,
            hold: None,
            placed: 0,
            signals: Signals::default(),
            births: 0,
            birth_ms: 0,
            elected: true,
            ready: false,
            waits: [None; 3],
            waits_told: 0,
            model_tries: 0,
            look: None,
            dressed: None,
            dressed_ms: 0,
            waiting_since: None,
            reborn: false,
            asleep_since: None,
            parts: None,
            tuned: None,
            tuning: false,
            wear: None,
            worn: None,
            wear_ms: 0,
            door_looks: 0,
            opacity: u8::MAX,
            shown: u8::MAX,
            pinned: false,
            still: false,
            scripted: false,
            footing: Footing::default(),
            arrived: true,
            doors_mine: false,
        }
    }

    /// Ce qu'elle attend pour naître.
    pub fn stage(&self) -> Option<Stage> {
        if !matches!(self.state, State::Loading) {
            return None;
        }
        match models::status(self.model) {
            models::Status::Nothing => Some(Stage::ToAsk(self.model)),
            // Redemandé, il tarde : il ne prend plus la place de ceux qui arrivent vite.
            models::Status::Pending => (self.model_tries == 0).then_some(Stage::Loading(self.model)),
            _ => self.ready.then_some(Stage::Ready),
        }
    }

    pub fn set_turn(&mut self, elected: bool) {
        self.elected = elected;
    }

    pub fn place(&self) -> Option<[f32; 3]> {
        self.poses.back().map(|p| p.position)
    }

    /// Son apparence (`EntityMessage::VehicleLook`).
    pub fn set_look(&mut self, look: &VehicleLook) {
        self.look = Some(*look);
    }

    /// Aucune ne viendra : ne pas l'attendre.
    pub fn has_no_look(&mut self) {
        self.waiting_since = Some(0);
    }

    /// Passée à l'atelier (`EntityMessage::VehicleParts`).
    pub fn set_parts(&mut self, parts: &PartChanges) {
        self.parts = Some(*parts);
    }

    /// Une pièce à la fois, jusqu'à avoir celles de l'original ; une copie recréée repart de sa naissance.
    fn tune(&mut self, v: Ref) {
        let Some(parts) = self.parts else { return };
        if self.tuned != Some((v, parts)) {
            vehicle_look::set_parts(v, &parts);
            (self.tuned, self.tuning) = (Some((v, parts)), true);
        }
        if self.tuning {
            self.tuning = vehicle_look::fit_parts(v);
        }
    }

    /// Cachée ou transparente chez son conducteur (`EntityMessage::Opacity`).
    pub fn set_opacity(&mut self, alpha: u8) {
        self.opacity = alpha;
    }

    /// Figée par un script chez celui qui la simule, ou rendue à la physique (`EntityMessage::Frozen`). `arrived` : la place montrée est celle où il l'a lâchée.
    pub fn set_frozen(&mut self, frozen: bool, arrived: bool) {
        (self.pinned, self.arrived) = (frozen, arrived);
    }

    /// L'heure de sa dernière pose reçue, sur l'horloge de scène.
    pub fn latest_ms(&self) -> Option<u64> {
        self.poses.back().map(|p| p.time_ms)
    }

    /// En l'air chez son conducteur : elle tombe, sa vitesse verticale le dit.
    fn drops(&self) -> bool {
        let Some(b) = self.poses.back() else { return false };
        let before = self.poses.iter().rev().find(|a| b.time_ms >= a.time_ms + DROP_OVER_MS);
        before.is_some_and(|a| (b.velocity[2] - a.velocity[2]) * 1000.0 / ((b.time_ms - a.time_ms) as f32) < DROP)
    }

    /// Créée par le serveur, et jamais conduite : la seule pose qu'elle ait est celle de sa naissance.
    fn brand_new(&self) -> bool {
        self.last == Some((1, 0))
    }

    /// Garée par le serveur, et bousculée ici : elle bouge librement jusqu'à ce que quelqu'un la prenne ([`Push`]).
    fn is_bumped(&mut self, v: Ref, at: [f32; 3], velocity: Option<[f32; 3]>, wanted: &Pose, driven: bool, shown_ms: u64) -> bool {
        let family = self.family(v);
        let parked = self.last.is_some_and(|(_, sequence)| sequence == 0) && wanted.velocity == [0.0; 3] && !driven && self.asleep_since.is_none()
            && !(family == Family::Air && wanted.flags & macca_sync::vehicle_flags::ENGINE != 0);
        if !parked || !push::allowed() {
            self.push = Push::default();
            return false;
        }
        let moved_m = if family == Family::Water { push::AFLOAT_M } else { push::MOVED_M };
        let seen = push::Parked { at, speed: velocity.map_or(0.0, push::speed), wanted: wanted.position, moved_m, new: self.brand_new() };
        self.push.is_bumped(&seen, || game::rotation(v).map_or(wanted.rotation[2], |r| r[2]), shown_ms)
    }

    /// Poussée par un autre : sa route, à rejoindre depuis là où elle est. Conduite, elle part de sa place.
    fn glides(&mut self, v: Ref, wanted: &mut Pose, current: [f32; 3], driven: bool, shown_ms: u64) {
        let departs = std::mem::take(&mut self.departs);
        if driven {
            (self.shoved, self.glide) = (false, None);
            return;
        }
        if departs {
            let yaw = game::rotation(v).map_or(wanted.rotation[2], |r| r[2]);
            self.glide = Glide::new((current, yaw), (wanted.position, wanted.rotation[2]), shown_ms);
            self.shoved = self.family(v) == Family::Ground;
        }
        let Some((away, turned, speed)) = self.glide.and_then(|g| g.left(shown_ms)) else {
            self.glide = None;
            // Garée de nouveau, et arrivée.
            self.shoved &= wanted.velocity != [0.0; 3] || self.last.is_some_and(|(_, sequence)| sequence != 0);
            return;
        };
        for i in [0, 1] {
            wanted.position[i] += away[i];
            wanted.velocity[i] += speed[i];
        }
        wanted.rotation[2] += turned;
    }

    /// Bousculée, et pas encore demandée au serveur : où elle est.
    pub fn bumped_at(&self) -> Option<[f32; 3]> {
        self.entity().filter(|_| self.push.waits()).and_then(game::coords)
    }

    pub fn asks_push(&mut self, touching: bool, nearest: impl FnOnce() -> bool, shown_ms: u64) -> bool {
        self.push.asks(touching, nearest, shown_ms)
    }

    /// Son support a eu le temps d'arriver : si un sol est assez près sous elle, elle y descend.
    fn let_go_in_time(&mut self, v: Ref, wanted: &Pose, shown_ms: u64) {
        if self.let_go || shown_ms < self.ready_ms + footing::SUPPORT_MS {
            return;
        }
        if super::puppet::ground_under(v, wanted.position, game::depth(v).unwrap_or(footing::WHEELS_M), footing::NEW_UNDER_M) {
            self.let_go = true;
            game::let_fall(v);
        } else {
            self.ready_ms = shown_ms;
        }
    }

    /// Figée ici aussi, à la place exacte de l'original : personne ne la pousse, et une plateforme qui la tourne la fait tourner. De même celle dont la route manque ici
    /// ([`Footing`]), à sa pose. Faux : elle roule.
    fn stands_still(&mut self, v: Ref, current: [f32; 3], wanted: &Pose, driven: bool, shown_ms: u64) -> bool {
        // Libérée trop tôt, elle tomberait de l'ancienne place.
        self.scripted = self.pinned || self.scripted && !self.arrived;
        // Tenue, elle suit ses poses jusqu'à un sol, une chute comprise. Figée par un script, elle n'en cherche plus : soulevée juste avant d'être dite figée, elle restait tenue après coup.
        let was = self.footing.held();
        // Neuve, elle attend son support à sa place ; lâchée, il se cherche ailleurs (`game::falls`).
        let new = self.brand_new() && !self.let_go;
        let stands = !self.scripted && self.family == Some(Family::Ground) && (was || !self.drops()) && (new || !self.brand_new());
        let under = if new { footing::SAG_M } else { footing::SOUND_UNDER_M };
        let footless = self.footing.holds(current, on_its_way(current, wanted), stands, new, shown_ms, || super::puppet::ground_under(v, wanted.position, game::depth(v).unwrap_or(footing::WHEELS_M), under));
        let still = self.scripted || footless;
        if footless != was && !self.scripted {
            tracing::info!(target: "macca_bridge", "véhicules : {:?} {}", self.netid, if footless { "n'a pas de sol ici, tenu à sa pose" } else { "a retrouvé un sol, rendu à ses roues" });
        }
        if still != self.still {
            // Sans personne au volant, rendue sans être réveillée : en l'air, l'original y reste aussi tant que rien ne le touche.
            if !still && driven {
                game::wake_physics(v);
            } else {
                game::freeze(v, still);
            }
            self.still = still;
        }
        if !self.still {
            return false;
        }
        (self.hold, self.frozen_rest, self.frozen) = (None, None, 0);
        (self.task_ms, self.braking) = (0, false);
        let turned = game::rotation(v).is_none_or(|r| r.iter().zip(wanted.rotation).any(|(&a, b)| angle_gap(a, b) > STILL_TURN));
        if turned || current.iter().zip(wanted.position).any(|(a, b)| (a - b).abs() > STILL_M) {
            game::place(v, wanted.position, wanted.rotation[2]);
            game::set_rotation(v, wanted.rotation);
        }
        true
    }

    /// Son état (`EntityMessage::VehicleWear`).
    pub fn set_wear(&mut self, wear: &VehicleWear) {
        if self.wear != Some(*wear) {
            (self.wear, self.hit.0) = (Some(*wear), (0, 0));
        }
    }

    /// J'y monte, ou je viens d'y monter : ses portières restent celles du jeu ici. À chaque passage.
    pub fn hold_doors(&mut self, mine: bool) {
        self.doors_mine = mine;
    }

    /// Ce que mes balles viennent d'y casser (pneus, vitres), que celui qui la simule ne sait pas. Pendant que je tire.
    pub fn hit_by(&mut self, me: Ref, now_ms: u64) -> Option<(u8, u8)> {
        let v = self.entity().filter(|_| now_ms >= self.hit.1 + HIT_EVERY_MS)?;
        self.hit.1 = now_ms;
        let given = self.worn.or(self.born).filter(|_| game::damaged_by(v, me))?;
        game::clear_last_damage(v);
        let now = vehicle_wear::read(v);
        let (said, new) = (self.hit.0, (now.tyres & !given.tyres, now.windows & !given.windows));
        let new = (new.0 & !said.0, new.1 & !said.1);
        self.hit.0 = (said.0 | new.0, said.1 | new.1);
        (new != (0, 0)).then_some(new)
    }

    /// L'état reçu, remis à la copie ; réparée, elle est recréée, neuve, une fois pour un même état. La mienne, reprise par un autre
    /// (`adopted`), reste là : ce qui ne se répare pas sur place y reste.
    fn wear_out(&mut self, v: Ref, now_ms: u64) {
        self.look_at_doors(v, now_ms);
        let Some(wear) = self.wear.map(|w| vehicle_wear::for_model(&w, self.born.as_ref())).filter(|w| self.worn != Some(*w) && now_ms >= self.wear_ms + WEAR_MS) else { return };
        self.wear_ms = now_ms;
        let given = *self.worn.get_or_insert_with(|| vehicle_wear::read(v));
        let wear = if self.doors_mine { VehicleWear { doors: given.doors, ..wear } } else { wear };
        if self.adopted.is_none() && self.remade != self.wear && !vehicle_wear::apply(v, &given, &wear) {
            tracing::info!(target: "macca_bridge", "véhicules : {:?} réparée, recréée", self.netid);
            self.remade = self.wear;
            self.remove();
            self.state = State::Loading;
            return;
        }
        if self.adopted.is_some() || self.remade == self.wear {
            vehicle_wear::put(v, &given, &wear);
        }
        if given.doors != wear.doors {
            self.door_looks = DOOR_LOOKS;
        }
        self.worn = Some(wear);
    }

    fn look_at_doors(&mut self, v: Ref, now_ms: u64) {
        let Some(worn) = self.worn.filter(|_| self.door_looks > 0 && !self.doors_mine && now_ms >= self.wear_ms + DOOR_LOOK_MS) else { return };
        self.door_looks -= 1;
        self.wear_ms = now_ms;
        let again = vehicle_wear::doors_again(v, &worn);
        if again > 0 {
            tracing::info!(target: "macca_bridge", "véhicules : {:?} : {again} portière(s) n'ont pas bougé, redemandée(s)", self.netid);
        }
    }

    /// L'apparence reçue, remise à la copie ; née sans elle (d'une autre couleur), elle est recréée une fois.
    fn dress(&mut self, v: Ref, now_ms: u64) {
        let Some(look) = self.look.filter(|l| self.adopted.is_none() && self.dressed != Some(*l) && now_ms >= self.dressed_ms + DRESS_MS) else { return };
        self.dressed_ms = now_ms;
        let Some(had) = vehicle_look::apply(v, &look) else { return };
        self.dressed = Some(look);
        if vehicle_look::differs(&had, &look) && !self.reborn {
            tracing::info!(target: "macca_bridge", "véhicules : {:?} née avant de connaître son apparence, recréée", self.netid);
            self.reborn = true;
            self.remove();
            self.state = State::Loading;
        } else if look.parts != 0 && had.parts != look.parts {
            tracing::info!(target: "macca_bridge", "véhicules : {:?} : pas les mêmes pièces que l'original", self.netid);
        }
    }

    /// Comment la mener (les essais comparent).
    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    pub fn placed(&self) -> u32 {
        self.placed
    }

    /// Les passes de simulation vues et les commandes remplacées depuis le dernier appel (mode `Wheels`).
    pub fn hold_counts(&self) -> Option<(u32, [u32; 4])> {
        let Some(WheelHold::Game(input)) = &self.hold else { return None };
        Some(input.counts())
    }

    /// La pose affichée à cette heure (les essais la comparent).
    pub fn shown(&mut self, shown_ms: u64) -> Option<Pose> {
        self.target(shown_ms, true)
    }

    fn target(&mut self, shown_ms: u64, driven: bool) -> Option<Pose> {
        let samples = self.poses.make_contiguous();
        let mut wanted = interpolate(samples, shown_ms)?;
        if driven && self.mode == Mode::Rail && self.family == Some(Family::Ground) {
            continue_speed(samples, &mut wanted);
        }
        Some(wanted)
    }

    /// Après la décision de replacement. Un choc sur la copie, un dérapage marqué
    /// ou une voiture encore immobile doivent garder la correction ordinaire.
    fn ground_target(&self, mut wanted: Pose, current: [f32; 3], own: [f32; 3]) -> Pose {
        if self.spaced && self.poses.len() == 2 && self.mode == Mode::Rail && self.family == Some(Family::Ground)
            && api::flat_distance(own, wanted.velocity) <= 0.1 * api::ground_speed(wanted.velocity)
            && api::flat_distance(current, wanted.position) <= PLACE_M - 0.2
        {
            between_samples(&self.poses[0], &self.poses[1], &mut wanted);
        }
        wanted
    }

    /// Une copie déjà immobile au point d'arrêt reçu ne doit pas repartir sur la vitesse
    /// interpolée. En cas de replacement inévitable, ne pas l'envoyer plus loin que ce point.
    fn confirm_stop(&mut self, wanted: &mut Pose, current: [f32; 3], velocity: Option<[f32; 3]>, driven: bool) {
        if !driven || self.mode != Mode::Rail || self.family != Some(Family::Ground) {
            self.frozen_rest = None;
            return;
        }
        let squared = |a: [f32; 3], b: [f32; 3]| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>();
        let still = || velocity.is_some_and(|v| v.iter().all(|x| x.abs() < FROZEN_SPEED));
        let stop_ms = self.frozen_rest.as_ref().map_or(self.stop_after_gap_ms, |rest| rest.until_ms);
        if stop_ms == 0 {
            self.frozen_rest = (wanted.controls.is_none()
                && self.poses.back().is_some_and(|p| p.controls.is_some() && wanted.time_ms.saturating_sub(p.time_ms) > EXTRAPOLATION_MS)
                && still() && squared(current, wanted.position) < REST_M.powi(2)).then_some(FrozenRest {
                    position: wanted.position, rotation: wanted.rotation, flags: wanted.flags, until_ms: 0,
                });
            return;
        }
        let frozen = self.frozen_rest.take();
        if wanted.time_ms >= stop_ms {
            self.stop_after_gap_ms = 0;
            return;
        }
        let (Some(a), Some(b)) = (self.poses.front(), self.poses.get(1)) else { return };
        // Après élagage, l'intervalle affiché finit au premier arrêt, même si d'autres
        // poses le confirment déjà. Ne pas avancer l'arrêt de plus d'une émission.
        if b.time_ms != stop_ms || wanted.time_ms.saturating_sub(a.time_ms) <= EXTRAPOLATION_MS {
            return;
        }
        let gap = squared(current, b.position);
        if self.stop_after_gap_ms == 0 || b.time_ms - wanted.time_ms > STOP_LEAD_MS {
            // Ne pas reculer une copie déjà au repos vers la corde interpolée.
            // Avec un départ en file, aucune pédale avant la date de l'arrêt.
            if let Some(rest) = frozen && still() && gap < REST_M.powi(2)
                && squared(current, rest.position) < REST_M.powi(2) && squared(rest.position, b.position) < REST_M.powi(2)
            {
                (wanted.position, wanted.rotation, wanted.flags) = (rest.position, rest.rotation, rest.flags);
                (wanted.velocity, wanted.controls) = ([0.0; 3], None);
                self.frozen_rest = Some(rest);
            }
            return;
        }
        let confirmed = match order(current, wanted) {
            Order::Drive(..) => gap < REST_M.powi(2) && still(),
            Order::Place(..) => gap < squared(current, wanted.position) && matches!(order(current, b), Order::Place(..))
                && matches!(order(wanted.position, b), Order::Drive(..)),
        };
        if confirmed {
            // Garder le cap et les signaux à l'heure affichée. Remplacer le début déjà
            // consommé de l'intervalle pour ne pas relancer la copie à l'image suivante,
            // même quand ses roues retombent après un replacement.
            (wanted.position, wanted.velocity, wanted.controls) = (b.position, b.velocity, b.controls);
            self.poses[0] = *wanted;
            self.stop_after_gap_ms = 0;
        }
    }

    /// Une pose locale (les essais), sans paquet.
    pub fn feed(&mut self, new: Pose) {
        if let Some(b) = self.poses.back() {
            if new.time_ms <= b.time_ms {
                return;
            }
            self.turn = turn_rate(self.turn, b, &new);
            self.spaced = SPACED_MS.contains(&(new.time_ms - b.time_ms));
        }
        self.stop_after_gap_ms = 0;
        self.frozen_rest = None;
        self.poses.push_back(new);
    }

    /// Son modèle pas encore trouvé dans le registre du jeu : il sera recherché de nouveau (UNKNOWN_TRIES fois, toutes
    /// les UNKNOWN_RETRY_MS).
    pub fn unknown(netid: NetId, model: u64) -> RemoteVehicle {
        RemoteVehicle { state: State::Unknown(model, UNKNOWN_TRIES), ..RemoteVehicle::new(netid, 0, None) }
    }

    /// Un véhicule qui est déjà là, le vrai (je l'ai créé en le conduisant, puis quitté) : il suit les poses de celui qui
    /// le conduit maintenant, sans copie.
    pub fn adopt(netid: NetId, model: u64, local: Ref) -> RemoteVehicle {
        RemoteVehicle { state: State::Ready(local), adopted: Some(model), push: Push::mine(), ..RemoteVehicle::new(netid, 0, None) }
    }

    /// Un Create de reprise peut arriver après que la population a cédé cette voiture.
    pub(super) fn original(&self) -> Option<Ref> {
        self.adopted?;
        match self.state {
            State::Ready(local) | State::Missing { local, .. } => Some(local),
            _ => None,
        }
    }

    /// La réservation appartient à cette référence du jeu. La rendre même si l'objet
    /// n'est plus résolu, avant que la copie suivante ne prenne sa place.
    fn missing(&mut self, local: Ref, keep_wheel: impl FnOnce(Ref, Option<i8>)) {
        game::vanished(local);
        if self.kept.0.is_some() {
            keep_wheel(local, None);
        }
        self.kept = (None, 0);
        self.exclusive = Exclusive::default();
        self.hold = None;
        self.frozen_rest = None;
        self.state = if self.adopted.is_some() { State::Missing { local, fresh: false, since: self.exists_ms } } else { State::Loading };
    }

    /// Appelée avant la lecture des poses et uniquement hors du mandat local. Une absence
    /// doit être confirmée, et une nouvelle pose doit encore désigner cette voiture.
    pub(super) fn check_original(&mut self, now: u64, presence: impl FnOnce(Ref) -> Option<bool>, known: impl FnOnce() -> Option<Ref>) -> Option<Ref> {
        let model = self.adopted?;
        let local = self.original()?;
        let interval = if matches!(self.state, State::Missing { .. }) { RECHECK_MS } else { EXISTS_EVERY_MS };
        if self.exists_ms != 0 && now.saturating_sub(self.exists_ms) < interval {
            return None;
        }
        self.exists_ms = now.max(1);
        match presence(local) {
            None => return None,
            Some(true) => {
                self.state = State::Ready(local);
                return None;
            }
            Some(false) => {}
        }
        let State::Missing { fresh, since, .. } = self.state else {
            self.missing(local, super::boarding::keep_wheel);
            return Some(local);
        };
        // Garée par le serveur, elle n'enverra plus de pose : la dernière vaut. Supprimée, un `Remove` me l'aurait ôtée.
        let parked = self.last.is_some_and(|(_, sequence)| sequence == 0) && now >= since + PARKED_MS;
        if !(fresh || parked) || self.poses.is_empty() || model == 0 || known().is_some() {
            return None;
        }
        let mut copy = match u32::try_from(model) {
            Ok(hash) => Self::new(self.netid, hash, None),
            Err(_) => Self::unknown(self.netid, model),
        };
        // Seules les données du réseau suivent la nouvelle copie, aucune commande de l'ancien objet.
        copy.poses = std::mem::take(&mut self.poses);
        (copy.last, copy.look, copy.wear, copy.mode) = (self.last, self.look, self.wear, self.mode);
        *self = copy;
        tracing::info!(target: "macca_bridge", "véhicules : {:?}, voiture locale disparue, reprise sur pose distante", self.netid);
        None
    }

    pub fn entity(&self) -> Option<Ref> {
        match self.state {
            State::Ready(e) => Some(e),
            _ => None,
        }
    }

    /// Le conducteur local a reçu son mandat pendant la recherche du modèle ou la création.
    /// Une tâche déjà terminée peut avoir produit précisément le véhicule dans lequel il est monté.
    /// Une copie faite ici (pas un véhicule qui était déjà dans mon jeu).
    pub(super) fn is_copy_of(&self, local: Ref) -> bool {
        self.adopted.is_none() && self.entity() == Some(local)
    }

    pub(super) fn keep_local(&mut self, local: Ref, epoch: u32) {
        if let State::Creating(task) = self.state && let Some(tasks::Status::Done(other)) = tasks::status(task) {
            // status a consommé la tâche. remove abandonne uniquement une création encore en cours.
            self.state = State::Failed;
            if other != local { game::delete_vehicle(other); }
        }
        if let State::Unknown(id, _) = self.state {
            self.adopted = Some(id);
        }
        if self.entity() != Some(local) {
            self.remove();
            self.state = State::Ready(local);
            self.exists_ms = 0;
        }
        self.keep(epoch);
    }

    /// Je l'ai conduit : c'est maintenant un véhicule de mon jeu, gardé comme un adopté (en le quittant, le serveur me
    /// le renvoie : il ne doit pas disparaître puis revenir).
    pub fn keep(&mut self, epoch: u32) {
        // Même une confirmation locale répétée a priorité sur la prise distante.
        self.hold = None;
        if self.adopted.is_none() {
            self.adopted = Some(u64::from(self.model));
            // Une copie est vérifiée à l'heure de scène, l'original à l'heure locale du client.
            self.exists_ms = 0;
        }
        // La case distante peut encore contenir des poses jamais lues de l'ancien conducteur.
        // À la sortie du joueur local, attendre le mandat suivant, y compris la pose garée.
        let local = (epoch, u32::MAX);
        if self.last.is_some_and(|last| last >= local) {
            return;
        }
        self.last = Some(local);
        self.reset_drive();
    }

    /// Le jeu a confirmé ma place au volant dans State::drive. Un passager conserve
    /// la redirection des entrées vers une place libre, même à la réception de Driving.
    pub(super) fn driven_here(&mut self, driving: Option<(NetId, u32)>) -> bool {
        let Some((_, epoch)) = driving.filter(|(id, _)| *id == self.netid) else { return false };
        // La copie peut avoir été créée après la confirmation du mandat.
        self.keep(epoch);
        if let Some(v) = self.entity() {
            if self.kept.0.is_some() {
                super::boarding::keep_wheel(v, None);
            }
            // Je le conduis : jamais d'autre conducteur exclusif que moi, le jeu me ferait descendre.
            self.clear_exclusive(v);
        }
        self.kept = (None, 0);
        true
    }

    fn reset_drive(&mut self) {
        self.hold();
        // Libérer la prise qui réécrit les commandes à chaque pas de physique.
        self.hold = None;
        self.delay = Default::default();
        self.turn = 0.0;
        self.frozen = 0;
        (self.task_ms, self.braking) = (0, false);
        (self.stopped_since, self.parked, self.park_tries, self.park_ms) = (None, false, 0, 0);
    }

    /// Vider le trajet, également entre les tours du banc en miroir.
    pub fn hold(&mut self) {
        self.poses.clear();
        self.driver_from_ms = 0;
        self.fallback_ms = 0;
        self.late_since_ms = 0;
        self.stop_after_gap_ms = 0;
        self.frozen_rest = None;
        self.spaced = false;
    }

    /// Une séquence peut avancer malgré une capture trop ancienne. Seule une pose
    /// effectivement retenue justifie de remplacer la voiture disparue.
    fn received_pose(&mut self) {
        // Seule la première capture après le gel peut justifier son maintien.
        if let Some(rest) = &mut self.frozen_rest && rest.until_ms == 0 {
            if self.stop_after_gap_ms == 0 {
                self.frozen_rest = None;
            } else {
                rest.until_ms = self.stop_after_gap_ms;
            }
        }
        if let State::Missing { fresh, .. } = &mut self.state {
            *fresh = true;
        }
    }

    /// Le serveur redate le point d'arrêt. Sur le palier, ni vitesse ni pédales.
    /// Conserver le virage encore à afficher jusqu'à la milliseconde précédente.
    fn finish_route(&mut self, stop: &Pose, replaced: Option<Pose>) {
        let mut index = self.poses.len();
        let mut end = replaced.filter(|p| p.position == stop.position);
        for prior in self.poses.iter_mut().rev().take_while(|p| p.position == stop.position) {
            end = Some(*prior);
            index -= 1;
            prior.velocity = [0.0; 3];
            prior.controls = None;
        }
        if index > 0 && let Some(mut last) = end && last.velocity != [0.0; 3] {
            let before = self.poses[index - 1];
            // Le battement de stationnement peut précéder la dernière capture.
            last.time_ms = last.time_ms.min(stop.time_ms);
            if last.time_ms.saturating_sub(before.time_ms) > 1
                && let Some(edge) = interpolate(&[before, last], last.time_ms - 1)
            {
                self.poses.insert(index, edge);
            }
        }
    }

    /// Une pose de sa case, si elle est neuve.
    pub fn take(&mut self, p: &VehiclePose, time_ms: u64, received_ms: u64) {
        let key = (p.header.epoch, p.header.sequence);
        // Les quatre poses de la case peuvent encore contenir l'ancien conducteur.
        if self.last.is_some_and(|last| key <= last) {
            return;
        }
        let changed = self.last.is_some_and(|(epoch, _)| epoch != key.0);
        let from_server = self.last.is_some_and(|(_, sequence)| sequence == 0);
        let same_driver = self.last.is_some() && !changed && !from_server;
        // Une pose capturée avant le point de départ ne consomme pas la reprise.
        if from_server && !changed && self.poses.back().is_some_and(|b| time_ms < b.time_ms) {
            return;
        }
        let new = Pose::from_sync(p, time_ms);
        // Le nouveau conducteur peut devancer le stationnement fiable et sa copie
        // rapide. Si le mandat intermédiaire manque, exiger le frein au même point
        // après le gel. Conserver le dernier instant de conduite, encore à afficher.
        if changed && key.1 != 0 && !from_server
            && self.last.is_some_and(|(epoch, _)| key.0.saturating_sub(epoch) > 1)
            && self.family == Some(Family::Ground) && self.mode == Mode::Rail && braked_stop(&new)
            && let Some(&last) = self.poses.back()
            && last.position == new.position && last.controls.is_some() && api::ground_speed(last.velocity) > MOVING_SPEED
            && time_ms.saturating_sub(last.time_ms) > EXTRAPOLATION_MS
        {
            // Entre deux points identiques, aucun élan à interpoler. Séparer la
            // dernière mesure du palier dès la milliseconde suivante.
            self.poses.push_back(Pose { time_ms: last.time_ms + 1, velocity: [0.0; 3], controls: None, ..last });
        }
        self.last = Some(key);
        // Le serveur peut ouvrir le mandat avec une copie de la dernière pose
        // (séquence zéro). Vérifier aussi le premier trajet à partir de cette copie.
        if (changed || from_server) && self.poses.back().is_some_and(|b| separate_routes(b, &new)) {
            self.reset_drive();
        }
        // Déjà là, et garée. Une qui arrive avec ses premières poses n'est pas poussée.
        self.departs |= from_server && key.1 != 0 && matches!(self.state, State::Ready(_));
        if !same_driver {
            self.driver_from_ms = time_ms;
            // Le dernier arrêt appartient au pilote précédent, même si les
            // deux mandats se rejoignent au même point et gardent le trajet.
            (self.stopped_since, self.park_tries, self.park_ms) = (None, 0, 0);
        }
        if changed {
            self.push = Push::default();
            // La prochaine commande doit venir de la pose affichée, même si le
            // nouveau mandat commence par un replacement ou un stationnement.
            self.hold = None;
            (self.task_ms, self.braking, self.parked) = (0, false, false);
            self.stop_after_gap_ms = 0;
            self.frozen_rest = None;
            self.spaced = false;
            // La pose garée du serveur est datée au début du battement, éventuellement
            // juste avant le dernier échantillon du conducteur. Elle doit le remplacer.
            let mut replaced = None;
            while self.poses.back().is_some_and(|b| b.time_ms >= time_ms) {
                replaced = self.poses.pop_back();
            }
            if key.1 == 0 && new.controls.is_none() && new.velocity == [0.0; 3] {
                self.finish_route(&new, replaced);
            }
            self.turn = 0.0;
            self.fallback_ms = 0;
            self.late_since_ms = 0;
        }
        if !changed && let Some(b) = self.poses.back_mut() {
            if time_ms <= b.time_ms {
                // Deux captures peuvent tomber dans la même milliseconde. La pose
                // du conducteur remplace alors celle de séquence zéro.
                if from_server && time_ms == b.time_ms {
                    *b = new;
                    self.received_pose();
                }
                return;
            }
            self.turn = turn_rate(self.turn, b, &new);
            let gap = time_ms - b.time_ms;
            self.spaced = same_driver && SPACED_MS.contains(&gap);
            // Plusieurs captures peuvent arriver ensemble dans la case. Garder la date
            // du premier arrêt seulement si le même conducteur le confirme au même point.
            if gap > EXTRAPOLATION_MS || self.stop_after_gap_ms != 0 {
                let braked = same_driver && braked_stop(&new);
                if braked && gap > EXTRAPOLATION_MS && b.controls.is_some() && api::ground_speed(b.velocity) > MOVING_SPEED {
                    if self.frozen_rest.as_ref().is_some_and(|r| r.until_ms != 0) {
                        self.frozen_rest = None;
                    }
                    self.stop_after_gap_ms = time_ms;
                } else if !braked || gap > EXTRAPOLATION_MS || b.position != new.position {
                    self.stop_after_gap_ms = 0;
                }
            }
            // Ne compter ni le stationnement ni une interruption comme un trajet réseau.
            // Réserver au plus 50 ms pour la pose suivante, même si un paquet a manqué.
            self.fallback_ms = if gap <= EXTRAPOLATION_MS && new.velocity.iter().any(|v| v.abs() > MOVING_SPEED) {
                (received_ms.saturating_sub(time_ms).min(1000) + gap.min(50)) as u16
            } else {
                0
            };
            if u64::from(self.fallback_ms) <= DISPLAY_DELAY_MS + EXTRAPOLATION_MS
                || !same_driver || new.controls.is_none()
            {
                self.late_since_ms = 0;
            } else if self.late_since_ms == 0 {
                self.late_since_ms = received_ms;
            }
        }
        if from_server && let Some(&rest) = self.poses.back()
            && rest.controls.is_none() && rest.velocity == [0.0; 3]
            && time_ms.saturating_sub(rest.time_ms) > EXTRAPOLATION_MS && new.velocity != [0.0; 3]
        {
            // La voiture ne roule pas pendant toute l'attente du nouveau conducteur.
            // Réserver le temps de parcourir l'écart en accélérant depuis le repos.
            let norm = |v: [f32; 3]| v.iter().map(|x| x * x).sum::<f32>().sqrt();
            let distance = norm([0, 1, 2].map(|i| new.position[i] - rest.position[i]));
            let run_ms = (2000.0 * distance / norm(new.velocity)).ceil() as u64;
            let edge = time_ms.saturating_sub(run_ms.max(MIN_DEPARTURE_MS));
            if edge > rest.time_ms {
                self.poses.push_back(Pose { time_ms: edge, ..rest });
            }
        }
        self.poses.push_back(new);
        self.received_pose();
    }

    /// Une suite de captures peut arriver régulièrement, mais derrière le corps du
    /// conducteur. Attendre une capture *postérieure* à la première réception tardive
    /// pour ne pas réagir à une rafale, à un arrêt du jeu ou à un seul paquet en retard.
    /// Garder exactement la fenêtre de prévision habituelle et les deux horloges ensemble.
    pub(super) fn moving_delay_ms(&self, scene_ms: u64) -> u64 {
        if self.late_since_ms == 0 || self.family != Some(Family::Ground) || self.mode != Mode::Rail {
            return 0;
        }
        let Some(last) = self.poses.back() else { return 0 };
        let budget = u64::from(self.fallback_ms);
        if last.time_ms <= self.late_since_ms || scene_ms.saturating_sub(last.time_ms) > budget
            || budget > super::delay::DELAY_MAX_MS + EXTRAPOLATION_MS
        {
            return 0;
        }
        budget.saturating_sub(EXTRAPOLATION_MS)
    }

    /// Le retard du conducteur prime. Un silence ne prolonge pas indéfiniment la dernière mesure.
    pub fn display_time(&mut self, scene_ms: u64, local_ms: u64, driver_ms: Option<u64>) -> (u64, f32) {
        let by = driver_ms.or_else(|| {
            let delay = u64::from(self.fallback_ms);
            (delay > DISPLAY_DELAY_MS && scene_ms.saturating_sub(self.poses.back()?.time_ms) <= delay + EXTRAPOLATION_MS).then_some(delay)
        });
        let (delay, rate) = self.delay.towards(by, local_ms);
        (scene_ms.saturating_sub(delay), rate)
    }

    /// Les bancs locaux avancent à vitesse normale.
    pub fn update(&mut self, shown_ms: u64, driver: Option<Ref>) {
        self.update_at_rate(shown_ms, driver, 1.0);
    }

    /// Les sorties avant le pilotage ne passent pas par drive_with. La prise
    /// continue de réécrire les pédales tant qu'elle existe, même après un gel.
    /// Une embarcation, elle, reçoit sa barre sans attendre son conducteur.
    fn release_stale_controls(&mut self, wanted: &Pose, seated: impl FnOnce() -> Option<Ref>) {
        if self.hold.is_some() && (wanted.controls.is_none()
            || self.family != Some(Family::Water) && (self.mode == Mode::Task || seated().is_none()))
        {
            self.hold = None;
        }
    }

    /// Après un placement intégral, l'écart mesuré avant le déplacement n'a
    /// plus de sens. Reprendre les commandes affichées sans corriger cet écart.
    fn placement_controls(&mut self, wanted: &Pose, seated: impl FnOnce() -> Option<Ref>, complete: bool) -> Option<Controls> {
        if !complete || self.family != Some(Family::Ground) {
            self.release_stale_controls(wanted, seated);
            return None;
        }
        let Some(c) = wanted.controls.filter(|_| self.mode != Mode::Task && seated().is_some()) else {
            self.hold = None;
            return None;
        };
        self.parked = rests(&c, api::ground_speed(wanted.velocity), 0.0, 0.0, self.parked);
        Some(if self.parked { at_rest(&c) } else { c })
    }

    /// Une pose d'ouverture de mandat (séquence zéro) peut encore porter les
    /// commandes de l'ancien pilote. Garder sa trajectoire sans prêter ses pédales.
    fn displayed_driver(&self, driver: Option<Ref>, shown_ms: u64) -> Option<Ref> {
        driver.filter(|_| shown_ms >= self.driver_from_ms && !matches!(self.last, Some((_, 0))))
    }

    /// L'ancien trajet peut rester visible jusqu'à la première pose du nouveau pilote.
    fn stopped_ms(&mut self, speed: f32, shown_ms: u64) -> u64 {
        if shown_ms < self.driver_from_ms {
            return 0;
        }
        if speed >= STOP_SPEED {
            (self.stopped_since, self.park_tries) = (None, 0);
            return 0;
        }
        shown_ms.saturating_sub(*self.stopped_since.get_or_insert(shown_ms))
    }

    /// Pas encore née au bout de WAIT_TOLD_S, puis toutes les WAIT_TOLD_S : ce qu'elle attend.
    fn tell_wait(&mut self, shown_ms: u64) {
        let Some(since) = self.waits[0].map(|t| t.elapsed().as_secs()) else { return };
        if matches!(self.state, State::Ready(_)) || since < WAIT_TOLD_S * (u64::from(self.waits_told) + 1) {
            return;
        }
        self.waits_told = self.waits_told.saturating_add(1);
        tracing::info!(target: "macca_bridge", "véhicules : {:?} pas encore là après {since} s : {:?}, modèle {:?} ({} essais), tour {}, prête {}, apparence {}, {} poses, la première dans {} ms, créations {}",
            self.netid, self.state, models::status(self.model), self.model_tries, self.elected, self.ready, self.look.is_some(), self.poses.len(),
            self.poses.front().map_or(0, |p| p.time_ms as i64 - shown_ms as i64), self.births);
    }

    /// Une image : la création avance (espacée avec celles des personnages), puis le véhicule suit sa pose affichée ;
    /// `driver` : la marionnette assise à son volant.
    pub fn update_at_rate(&mut self, shown_ms: u64, driver: Option<Ref>, rate: f32) {
        let driver = self.displayed_driver(driver, shown_ms);
        self.tell_wait(shown_ms);
        self.ready = false;
        if matches!(self.state, State::Loading) {
            self.waits[0].get_or_insert_with(Instant::now);
            if self.waits[1].is_none() && models::status(self.model) == models::Status::Loaded {
                self.waits[1] = Some(Instant::now());
            }
        }
        while self.poses.len() > 2 && self.poses[1].time_ms < shown_ms {
            self.poses.pop_front();
        }
        let Some(mut wanted) = self.target(shown_ms, driver.is_some()) else {
            self.hold = None;
            return;
        };
        match self.state {
            State::Unknown(id, tries) => {
                if shown_ms < self.unknown_retry_ms {
                    return;
                }
                self.unknown_retry_ms = shown_ms + UNKNOWN_RETRY_MS;
                match crate::models::joaat_of(id) {
                    Some(joaat) => {
                        tracing::info!(target: "macca_bridge", "véhicules : {:?}, modèle {id:#x} trouvé ({joaat:#x})", self.netid);
                        (self.model, self.state) = (joaat, State::Loading);
                    }
                    // Celui d'une ressource, que mon jeu prendra dès qu'il aura lu les siens.
                    None if game::added_vehicles::is_coming(id) => {}
                    None if tries <= 1 => self.fail(&format!("modèle {id:#x} inconnu ici")),
                    None => self.state = State::Unknown(id, tries - 1),
                }
            }
            State::Loading => match models::status(self.model) {
                models::Status::Nothing if !self.elected => {}
                models::Status::Nothing => models::ask(self.model),
                models::Status::Loaded if self.look.is_none() && shown_ms < *self.waiting_since.get_or_insert(shown_ms) + LOOK_WAIT_MS => {}
                models::Status::Loaded if shown_ms < self.birth_ms => {}
                models::Status::Loaded if !self.elected || !super::may_create() => self.ready = true,
                models::Status::Loaded => match models::resolve(self.model) {
                    Ok(m) => {
                        let heading = wanted.rotation[2];
                        self.waits[2] = Some(Instant::now());
                        self.state = State::Creating(tasks::vehicle_like(m.id, wanted.position, heading, self.look));
                    }
                    Err(e) => self.fail(&format!("{e:?}")),
                },
                // Un disque lent : redemandé, au lieu de laisser son joueur invisible.
                models::Status::Failure(models::ModelError::Delay) if self.model_tries < super::MODEL_TRIES => {
                    self.model_tries += 1;
                    models::ask(self.model);
                }
                models::Status::Failure(e) => self.fail(&format!("{e:?}")),
                models::Status::Pending => {}
            },
            State::Creating(task) => match tasks::status(task) {
                Some(tasks::Status::Done(v)) => {
                    game::engine_on(v);
                    self.asleep_since = Some(shown_ms);
                    (self.shown, self.still, self.scripted, self.footing) = (u8::MAX, false, false, Footing::default());
                    if std::env::var_os("MACCA_VEHICLE_PROBE").is_some() {
                        self.probe = Some(0);
                    }
                    self.waits_told = 0;
                    let [from, loaded, asked] = std::mem::take(&mut self.waits).map(|t| t.map_or(0, |t| t.elapsed().as_millis()));
                    tracing::info!(target: "macca_bridge", "véhicules : {:?} créé : modèle {} ms, son tour {} ms, création {asked} ms", self.netid,
                        from.saturating_sub(loaded), loaded.saturating_sub(asked));
                    self.births = 0;
                    (self.dressed, self.dressed_ms) = (None, shown_ms);
                    (self.worn, self.wear_ms) = (None, shown_ms);
                    self.born = Some(vehicle_wear::read(v));
                    (self.ready_ms, self.let_go, self.returns) = (shown_ms, false, 0);
                    self.state = State::Ready(v);
                }
                Some(tasks::Status::Failure(e)) => self.try_again(e, shown_ms),
                Some(tasks::Status::Pending) => {}
                None => self.try_again("tâche de création perdue", shown_ms),
            },
            State::Ready(v) => {
                // Un conducteur simplifié par le jeu ne reçoit aucun ordre.
                let seated = || driver.filter(|&d| super::body::ped_of(d).is_some_and(super::body::takes_orders)
                    && game::vehicle_of(d) == Some(v));
                if self.adopted.is_none() && shown_ms >= self.exists_ms + EXISTS_EVERY_MS {
                    self.exists_ms = shown_ms;
                    match game::presence(v) {
                        None => {
                            self.release_stale_controls(&wanted, seated);
                            return;
                        }
                        Some(false) => {
                            tracing::info!(target: "macca_bridge", "véhicules : {:?} plus là dans le jeu, recréé", self.netid);
                            self.missing(v, super::boarding::keep_wheel);
                            return;
                        }
                        Some(true) => {}
                    }
                }
                self.dress(v, shown_ms);
                if self.entity() == Some(v) {
                    self.tune(v);
                    self.wear_out(v, shown_ms);
                }
                if self.shown != self.opacity {
                    game::set_opacity(v, self.opacity);
                    self.shown = self.opacity;
                }
                if self.entity() != Some(v) {
                    return;
                }
                let Some(current) = game::coords(v) else {
                    self.release_stale_controls(&wanted, seated);
                    return;
                };
                // Réveillée seulement quand le sol est là : près d'un bâtiment, elle tombait à travers.
                if let Some(since) = self.asleep_since
                    && (game::ground_ready(v) || shown_ms >= since + ASLEEP_MAX_MS)
                {
                    game::wake_physics(v);
                    self.asleep_since = None;
                }
                let velocity = game::velocity(v);
                if !self.pinned {
                    self.confirm_stop(&mut wanted, current, velocity, driver.is_some());
                }
                // Une pose sans commandes ne dit rien de ses signaux.
                if let Some(c) = wanted.controls {
                    let speed = wanted.velocity[0].hypot(wanted.velocity[1]);
                    self.signals.apply(v, signals::with_engine(wanted.flags, speed, c.throttle), shown_ms);
                }
                // Avant de la tenir à sa pose, faute de sol ici : elle y sauterait.
                self.glides(v, &mut wanted, current, driver.is_some(), shown_ms);
                // Avant de la tenir : tenue, elle ne serait jamais lâchée.
                if self.brand_new() {
                    self.let_go_in_time(v, &wanted, shown_ms);
                }
                if self.asleep_since.is_none() && self.stands_still(v, current, &wanted, driver.is_some(), shown_ms) {
                    return;
                }
                if self.brand_new() && self.let_go {
                    wanted.position = landed(wanted.position, current, self.returns);
                }
                if self.is_bumped(v, current, velocity, &wanted, driver.is_some(), shown_ms) {
                    self.hold = None;
                    return;
                }
                if let Some(frame) = self.probe {
                    self.release_stale_controls(&wanted, seated);
                    self.probe = probe(v, frame, current);
                    return;
                }
                let gap = ((current[0] - wanted.position[0]).powi(2) + (current[1] - wanted.position[1]).powi(2)).sqrt();
                let speed = (wanted.velocity[0].powi(2) + wanted.velocity[1].powi(2)).sqrt();
                let own = velocity.map_or(0.0, |v| (v[0] * v[0] + v[1] * v[1]).sqrt());
                self.own_speed = self.own_speed.max(own);
                let own_speed = self.own_speed;
                let (since, sum, max, frames, places) = &mut self.stats;
                (*sum, *max, *frames) = (*sum + gap, max.max(gap), *frames + 1);
                if matches!(order(current, &wanted), Order::Place(..)) {
                    *places += 1;
                }
                if shown_ms >= *since + STATS_MS {
                    let (sum, max, frames, places) = (*sum, *max, *frames, *places);
                    self.stats = (shown_ms, 0.0, 0.0, 0, 0);
                    self.own_speed = 0.0;
                    self.log(speed, own_speed, sum, max, frames, places);
                }
                if checking() && shown_ms >= self.check_ms + CHECK_MS {
                    self.check_ms = shown_ms;
                    self.sample(v, wanted.controls.map(|c| c.steer));
                }
                // Loin, le jeu lui retire son corps physique : elle est posée à chaque passage à sa pose voulue, un mouvement suivi
                // plutôt que des sauts. De même si son corps ne bouge pas alors qu'elle doit rouler (ses premières secondes ; la
                // poser la fige aussi : réveillée tous les FROZEN_AGAIN). La vitesse en dernier : la physique réveillée la reprend.
                let wanted_speed = wanted.velocity.iter().map(|v| v * v).sum::<f32>().sqrt();
                let still = velocity.is_none_or(|v| v.iter().all(|x| x.abs() < FROZEN_SPEED));
                self.frozen = if still && wanted_speed > MOVING_SPEED { self.frozen + 1 } else { 0 };
                let bodiless = still && vehicle_rail::bodiless(v);
                let physical_driver = || seated().filter(|_| still || !vehicle_rail::bodiless(v));
                // Une reprise du mouvement met aussi fin à l'arrêt sur les images de placement.
                let stopped_ms = self.stopped_ms(speed, shown_ms);
                if self.frozen > 0 && self.frozen.is_multiple_of(FROZEN_AGAIN) && !bodiless {
                    game::wake_physics(v);
                }
                // Poussée, éveillée ou non, elle est posée aussi : menée par sa vitesse, elle roulait 40 cm trop loin et revenait d'un coup (02/01/2027).
                let adrift = gap > BODILESS_M || (current[2] - wanted.position[2]).abs() > BODILESS_HEIGHT_M || wanted_speed > AIR_STILL;
                if ((bodiless || self.shoved) && adrift) || self.frozen % FROZEN_AGAIN >= FROZEN_PASSES {
                    self.returns = self.returns.saturating_add(u8::from(bodiless && adrift));
                    self.release_stale_controls(&wanted, seated);
                    game::place(v, wanted.position, wanted.rotation[2]);
                    // À plat, son cap suffit : l'incliner coûte la moitié de la pose.
                    if wanted.rotation[0].abs().max(wanted.rotation[1].abs()) > FLAT {
                        game::set_rotation(v, wanted.rotation);
                    }
                    game::set_velocity(v, wanted.velocity);
                    return;
                }
                let order = order(current, &wanted);
                if let Order::Place(p, r) = order {
                    let complete = p == wanted.position && !bodiless;
                    self.placed += 1;
                    game::place(v, [p[0], p[1], p[2] + PLACE_LIFT_M], r[2]);
                    game::set_rotation(v, r);
                    game::set_velocity(v, wanted.velocity);
                    (self.task_ms, self.braking) = (0, false);
                    if let Some(c) = self.placement_controls(&wanted, physical_driver, complete) {
                        self.hold_controls(v, &c, shown_ms);
                    }
                    return;
                }
                // Un aéronef en marche : rien que l'air ne le tient, il est mené en trois dimensions.
                let moving = wanted.velocity.iter().map(|v| v * v).sum::<f32>().sqrt() > AIR_STILL;
                let family = self.family(v);
                if family == Family::Water || (family == Family::Air && (moving || wanted.flags & macca_sync::vehicle_flags::ENGINE != 0)) {
                    if let Some(rotation) = game::rotation(v) {
                        let spin = match self.poses.iter().position(|p| p.time_ms > shown_ms) {
                            Some(n) if n > 0 => vehicle_rail::spin(&self.poses[n - 1], &self.poses[n]),
                            _ => [0.0; 3],
                        };
                        if family == Family::Air {
                            vehicle_rail::fly(v, current, rotation, &wanted, spin);
                        } else {
                            vehicle_rail::sail(v, current, rotation, &wanted, spin);
                        }
                    }
                    // Ses gaz et sa barre : son moteur, son sillage.
                    match wanted.controls.filter(|_| family == Family::Water) {
                        Some(c) => self.hold_controls(v, &c, shown_ms),
                        None => self.hold = None,
                    }
                    return;
                }
                if stopped_ms >= PARK_RETRY_MS && gap >= SETTLE_M && self.park_tries < PARK_TRIES && shown_ms >= self.park_ms + PARK_RETRY_MS {
                    let p = wanted.position;
                    game::place(v, [p[0], p[1], p[2] + PLACE_LIFT_M], wanted.rotation[2]);
                    game::set_rotation(v, wanted.rotation);
                    game::set_velocity(v, [0.0; 3]);
                    (self.park_tries, self.park_ms, self.task_ms, self.braking) = (self.park_tries + 1, shown_ms, 0, false);
                    if let Some(c) = self.placement_controls(&wanted, physical_driver, !bodiless) {
                        self.hold_controls(v, &c, shown_ms);
                    }
                    tracing::info!(target: "macca_bridge", "véhicules : {:?} à l'arrêt à {gap:.1} m de sa pose : replacé ({}/{PARK_TRIES})", self.netid, self.park_tries);
                    return;
                }
                if let Some(d) = seated() {
                    match wanted.controls {
                        Some(c) if self.mode != Mode::Task => {
                            let yaw = game::rotation(v).map_or(0.0, |r| angle_gap(r[2], wanted.rotation[2]));
                            self.parked = rests(&c, speed, gap, yaw, self.parked);
                            if self.parked {
                                (self.task_ms, self.braking) = (0, false);
                                self.hold_controls(v, &at_rest(&c), shown_ms);
                            } else {
                                self.hold_wheels(v, current, &wanted, &c, shown_ms, rate);
                            }
                        }
                        _ => {
                            self.hold = None;
                            self.drive_with(d, v, current, &wanted, speed, gap, stopped_ms, shown_ms);
                        }
                    }
                    return;
                }
                self.hold = None;
                if speed < STOP_SPEED {
                    return;
                }
                if let Order::Drive(velocity, r) = order {
                    // Le lacet reçu quand il s'écarte, le tangage et le roulis de la copie : ses roues restent sur le sol.
                    if let Some(now) = game::rotation(v)
                        && angle_gap(now[2], r[2]) > YAW_SLACK
                    {
                        game::set_rotation(v, [now[0], now[1], r[2]]);
                    }
                    game::set_handbrake(v, false);
                    game::set_velocity(v, velocity);
                    if let Some(ahead) = rolls(velocity, r[2]) {
                        game::set_forward_speed(v, ahead);
                    }
                }
            }
            State::Missing { .. } | State::Failed => {}
        }
    }

    /// La marionnette du joueur que le serveur met au volant (`wanted` ; aucune quand ce volant est à moi) en est la seule
    /// conductrice tant qu'elle y est assise : le jeu d'un passager ne lance plus de lui-même la prise du volant. Effacée dès
    /// qu'elle n'y est plus.
    pub(super) fn keep_exclusive(&mut self, wanted: Option<Ref>, now_ms: u64) {
        let Some(v) = self.entity() else { return };
        match self.exclusive.next(wanted, now_ms) {
            ExclusiveAct::Nothing => {}
            ExclusiveAct::Clear => self.clear_exclusive(v),
            ExclusiveAct::Check => {
                let Some(d) = wanted else { return };
                if game::vehicle_of(d) == Some(v) && game::seat(d) == Some(-1) {
                    game::ride::set_exclusive_driver(v, d);
                    if self.exclusive.driver != Some(d) {
                        tracing::info!(target: "macca_bridge", "véhicules : {:?} : la copie de son conducteur en est la seule conductrice", self.netid);
                    }
                    self.exclusive = Exclusive { driver: Some(d), due_ms: now_ms + EXCLUSIVE_MS };
                } else {
                    self.exclusive.due_ms = now_ms + EXCLUSIVE_CHECK_MS;
                }
            }
        }
    }

    fn clear_exclusive(&mut self, v: Ref) {
        if self.exclusive.driver.take().is_some() {
            game::ride::clear_exclusive_drivers(v);
            tracing::info!(target: "macca_bridge", "véhicules : {:?} : plus de conducteur exclusif", self.netid);
        }
        self.exclusive.due_ms = 0;
    }

    /// Un joueur la conduit (selon le serveur, même avant sa marionnette ici) : la touche d'entrée y fait monter passager, sans le
    /// toucher, à une place libre ici, chez le serveur (`held`) et dans son modèle. Pleine, le crochet vise le volant sans sortir
    /// personne, et la montée est arrêtée avec un avis (`ride.rs`) : plus jamais d'éviction. `me` : où je suis.
    pub fn keep_seat(&mut self, driven: bool, me: [f32; 3], now_ms: u64, held: impl Fn(i8) -> bool) {
        let Some(v) = self.entity().filter(|_| now_ms >= self.kept.1 + KEEP_MS || !driven && self.kept.0.is_some()) else { return };
        let near = || game::coords(v).is_some_and(|at| super::driver::flat_distance(at, me) < RESERVE_M);
        let seat = (driven && near()).then(|| free_seat(v, me, &held).unwrap_or(super::ride::FULL));
        if seat == Some(super::ride::FULL) && self.kept.0 != seat {
            tracing::info!(target: "macca_bridge", "véhicules : {:?} est plein : on n'y monte pas", self.netid);
        }
        // Redite : son objet change quand elle est recréée.
        if seat.is_some() || self.kept.0.is_some() {
            super::boarding::keep_wheel(v, seat);
        }
        self.kept = (seat, now_ms);
    }

    /// Pleine : la montée y est arrêtée.
    pub(super) fn full(&self) -> bool {
        self.kept.0 == Some(super::ride::FULL)
    }

    fn family(&mut self, v: Ref) -> Family {
        if self.family.is_none() {
            self.family = vehicle_rail::family(v);
        }
        self.family.unwrap_or(Family::Ground)
    }

    /// Une création ratée se refait : le script du jeu qui la portait a pu s'arrêter. Sinon son joueur restait invisible.
    fn try_again(&mut self, why: &str, now_ms: u64) {
        if self.births >= BIRTHS_MAX {
            return self.fail(why);
        }
        tracing::info!(target: "macca_bridge", "véhicules : {:?} pas créé ({why}), repris", self.netid);
        (self.births, self.birth_ms, self.state) = (self.births + 1, now_ms + BIRTH_AGAIN_MS, State::Loading);
    }

    fn fail(&mut self, why: &str) {
        tracing::warn!(target: "macca_bridge", "véhicules : {:?} pas créé ({why})", self.netid);
        self.state = State::Failed;
    }

    /// Avant d'écrire : les commandes de la réserve (encore celles écrites à l'image d'avant ? sinon, ce que le jeu y
    /// a mis), sa hauteur au-dessus du sol et ses roues.
    fn sample(&mut self, v: Ref, steer: Option<f32>) {
        let c = &mut self.checks;
        if let (Some(wanted), Some(own)) = (steer, controls::read(v)) {
            c.steer = if wanted.abs() >= c.steer.0.abs() { (wanted, own.steer) } else { c.steer };
        }
        if let (Some(h), Some(on)) = (game::height_above_ground(v), game::on_all_wheels(v)) {
            let (sum, low, high) = c.height;
            c.height = if c.samples == 0 { (h, h, h) } else { (sum + h, low.min(h), high.max(h)) };
            c.samples += 1;
            c.on_wheels += u32::from(on);
        }
    }

    /// Le relevé toutes les STATS_MS : quand il roule, a été replacé ou ne tient pas sur ses roues ; ses commandes quand
    /// la pose les porte.
    fn log(&mut self, speed: f32, own_speed: f32, sum: f32, max: f32, frames: u32, places: u32) {
        let c = std::mem::take(&mut self.checks);
        let (h_sum, low, high) = c.height;
        let shaky = c.samples > 0 && (high - low > 0.1 || c.on_wheels < c.samples);
        if (speed > 0.5 || places > 0 || shaky || c.steer.0.abs() > 0.2) && frames > 0 {
            tracing::info!(
                target: "macca_bridge",
                "véhicules : {:?} : écart moyen {:.1} m, au plus {:.1} m, {} remises en place, vitesse voulue {:.1} m/s, la sienne au plus {:.1} m/s ; sur ses roues {}/{}, au-dessus du sol {:.2} m (de {:.2} à {:.2}), volant {:.2} pour {:.2}",
                self.netid,
                sum / frames as f32,
                max,
                places,
                speed,
                own_speed,
                c.on_wheels,
                c.samples,
                h_sum / c.samples.max(1) as f32,
                low,
                high,
                c.steer.1,
                c.steer.0
            );
        }
    }

    /// Ses commandes tenues à chaque passe, corrigées vers sa pose ; la tâche de conduite sera redonnée à l'arrêt.
    fn hold_wheels(&mut self, v: Ref, current: [f32; 3], wanted: &Pose, c: &Controls, now_ms: u64, rate: f32) {
        (self.task_ms, self.braking) = (0, false);
        let (Some(rotation), Some(velocity)) = (game::rotation(v), game::velocity(v)) else { return };
        if self.mode == Mode::Rail {
            let target = self.ground_target(*wanted, current, velocity);
            vehicle_rail::lead(v, current, rotation, velocity, &rail_target(target, rate), self.turn * rate);
        }
        self.hold_controls(v, &corrected(c, current, rotation[2], velocity, wanted), now_ms);
    }

    fn hold_controls(&mut self, v: Ref, c: &Controls, now_ms: u64) {
        if self.hold.is_none() {
            self.hold = controls::Hold::take(v).map(WheelHold::Game);
        }
        if let Some(WheelHold::Game(h)) = self.hold.as_mut() && !h.set(v, c, now_ms) {
            self.hold = None;
        }
    }

    /// Conduit par sa marionnette : la tâche de conduite du jeu vers un point devant sa pose ; à l'arrêt, freiné sur sa
    /// pose, ou au pas jusqu'à elle s'il s'est arrêté avant.
    #[allow(clippy::too_many_arguments)]
    fn drive_with(&mut self, d: Ref, v: Ref, current: [f32; 3], wanted: &Pose, speed: f32, gap: f32, stopped_ms: u64, now_ms: u64) {
        let stop = gap < SETTLE_M || stopped_ms >= PARK_RETRY_MS;
        if speed < STOP_SPEED && stop {
            if !self.braking {
                game::vehicle_action(d, v, 27, 3000);
                self.braking = true;
            }
            return;
        }
        self.braking = false;
        if now_ms < self.task_ms + TASK_MS {
            return;
        }
        self.task_ms = now_ms;
        if speed < STOP_SPEED {
            game::drive_to(d, v, wanted.position, gap.clamp(1.0, APPROACH_MAX), DRIVING_STYLE);
            return;
        }
        let ahead = [wanted.velocity[0] / speed, wanted.velocity[1] / speed];
        let behind = (wanted.position[0] - current[0]) * ahead[0] + (wanted.position[1] - current[1]) * ahead[1];
        let cruise = (speed + behind * CATCH_UP).clamp(0.0, speed * 1.6 + 3.0);
        // Le point de son arc dans LEAD_S : droit devant, la copie coupait les virages.
        let target = super::driver::lead_point(wanted.position, wanted.velocity, self.turn, LEAD_S);
        game::drive_to(d, v, target, cruise, DRIVING_STYLE);
    }

    /// Partie de chez son joueur : ôtée du jeu à son tour.
    pub fn leave(&mut self) {
        let ready = match self.state {
            State::Ready(v) if self.adopted.is_none() => Some(v),
            _ => None,
        };
        if let Some(v) = ready {
            super::boarding::keep_wheel(v, None);
            self.kept = (None, 0);
            self.exclusive = Exclusive::default();
            super::take_away(v, true);
            self.state = State::Failed;
        }
        self.remove();
    }

    /// Ce n'est plus une copie : rendue au jeu telle quelle (son joueur est parti, elle passe à ce joueur).
    pub(super) fn hand_over(&mut self) -> Option<Ref> {
        let State::Ready(v) = self.state else { return None };
        if self.kept.0.is_some() {
            super::boarding::keep_wheel(v, None);
            self.kept = (None, 0);
        }
        // Rendue au jeu : son volant est de nouveau à qui le prend.
        self.clear_exclusive(v);
        // Figée chez l'autre joueur : elle l'est en changeant de mains, même si cette copie n'avait pas encore suivi.
        if self.pinned != self.still {
            game::freeze(v, self.pinned);
        }
        self.state = State::Failed;
        self.remove();
        Some(v)
    }

    /// Le véhicule adopté qu'une ressource a supprimé : plus suivi, jamais recréé depuis ses poses ; le Remove du serveur le
    /// retire ensuite.
    pub(super) fn forget_original(&mut self) {
        self.adopted = None;
        self.kept = (None, 0);
        self.exclusive = Exclusive::default();
        self.hold = None;
        self.state = State::Failed;
    }

    /// Un script d'ici l'a supprimée : sa disparition ne se regarde qu'une seconde après, le temps que le serveur dise si elle part pour tous. Sinon elle renaît.
    pub(super) fn deleted_here(&mut self, e: Ref, scene_ms: u64, local_ms: u64) -> bool {
        if self.entity().or(self.original()) != Some(e) {
            return false;
        }
        self.exists_ms = if self.adopted.is_some() { local_ms } else { scene_ms };
        true
    }

    /// Une copie est supprimée ; un véhicule adopté reste dans le jeu, libre.
    pub fn remove(&mut self) {
        if let (Some(v), (Some(_), _)) = (self.entity(), self.kept) {
            super::boarding::keep_wheel(v, None);
            self.kept = (None, 0);
        }
        // Un véhicule adopté reste dans le jeu, libre de tout conducteur exclusif.
        if let Some(v) = self.entity().filter(|_| self.adopted.is_some()) {
            self.clear_exclusive(v);
        }
        self.exclusive = Exclusive::default();
        match self.state {
            State::Ready(v) if self.adopted.is_none() => game::delete_vehicle(v),
            State::Creating(task) => tasks::abandon(task, game::delete_vehicle),
            _ => {}
        }
        self.hold = None;
        self.state = State::Failed;
    }
}

/// La place libre où monter, dans l'ordre de `ride::seat_order` : libre ici, chez le serveur (`held`) et dans le modèle.
fn free_seat(v: Ref, me: [f32; 3], held: &impl Fn(i8) -> bool) -> Option<i8> {
    let order = game::coords(v).zip(game::heading(v)).map_or([0, 1, 2], |(at, heading)| super::ride::seat_order(at, heading, me));
    super::ride::choose_seat(&order, game::passengers_max(v), game::ride::model_seats(v), |s| game::seat_free(v, s), held)
}

/// Le sondage, image par image : 40 images par façon (vitesse vers le haut, poussée vers le haut, vitesse vers
/// l'avant, dynamique puis vitesse), la position et la vitesse au journal au début et à la fin de chacune. `None` : fini.
fn probe(v: Ref, frame: u32, at: [f32; 3]) -> Option<u32> {
    const STEP: u32 = 40;
    let (step, k) = (frame / STEP, frame % STEP);
    if step >= 4 {
        return None;
    }
    let names = ["vitesse +z 6", "poussée +z", "vitesse avant 10", "dynamique + vitesse x 6"];
    if k == 0 || k == STEP - 1 {
        tracing::info!(target: "macca_bridge", "véhicules : sondage « {} » image {k} : en {at:.2?}, vitesse lue {:.2?}", names[step as usize], game::velocity(v));
    }
    match step {
        0 => game::set_velocity(v, [0.0, 0.0, 6.0]),
        1 => game::push(v, [0.0, 0.0, 60.0]),
        2 => game::set_forward_speed(v, 10.0),
        _ => {
            if k == 0 {
                game::set_dynamic(v, true);
            }
            game::set_velocity(v, [6.0, 0.0, 0.0]);
        }
    }
    Some(frame + 1)
}

#[cfg(test)]
mod control_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(time_ms: u64, x: f32, vx: f32, yaw: f32) -> Pose {
        Pose { time_ms, position: [x, 0.0, 0.0], rotation: [0.0, 0.0, yaw], velocity: [vx, 0.0, 0.0], controls: None, flags: 0 }
    }

    /// Sur une rampe absente ici : ni son retard ni le haut de la pente ne passent pour une chute.
    #[test]
    fn a_slope_is_neither_a_fall_nor_a_missing_road() {
        let climbs = |z: f32, vz: f32| Pose { position: [10.0, 0.0, z], velocity: [20.0, 0.0, vz], ..pose(0, 10.0, 20.0, 0.0) };
        // Six mètres derrière dans une pente de 30 % : 1,8 m plus bas, et sur sa route.
        assert!((on_its_way([4.0, 0.0, 0.2], &climbs(2.0, 6.0))[2] - 0.2).abs() < 1e-4);
        assert_eq!(on_its_way([4.0, 0.0, 0.0], &pose(0, 10.0, 0.0, 0.0)), [4.0, 0.0, 0.0], "arrêtée : à la hauteur de sa pose");
        let falls = |vz: [f32; 4]| {
            let mut car = RemoteVehicle::new(NetId::NONE, 17, None);
            car.poses = vz.iter().enumerate().map(|(i, &vz)| Pose { time_ms: 50 * i as u64, ..climbs(0.0, vz) }).collect();
            car.drops()
        };
        assert!(!falls([1.9, 1.7, 1.5, 1.3]), "le haut d'une rampe prise à 5 m/s");
        assert!(!falls([0.0, 0.3, 0.3, 0.0]), "une bosse");
        assert!(falls([0.0, -0.5, -1.0, -1.5]), "un vrai saut");
        assert!(!falls([0.0; 4]));
    }

    fn racing(ms: u64) -> VehiclePose {
        VehiclePose {
            header: macca_sync::Header { sequence: ms as u32 + 1, ..Default::default() },
            position: [83.33 * ms as f32 / 1000.0, 0.0, 0.0],
            rotation: [0, 0, macca_sync::angle_from_radians(-std::f32::consts::FRAC_PI_2)],
            velocity: [8333, 0, 0],
            flags: macca_sync::vehicle_flags::CONTROLS,
            ..Default::default()
        }
    }

    /// La copie du conducteur, seule conductrice : posée quand un joueur tient le volant, redite toutes les EXCLUSIVE_MS, effacée
    /// tout de suite quand il n'est plus là, qu'un autre le remplace ou que ce volant est à moi.
    #[test]
    fn the_driver_copy_is_the_only_driver_while_its_player_holds_the_wheel() {
        let (a, b) = ([1, 1], [2, 2]);
        let mut x = Exclusive::default();
        assert_eq!(x.next(None, 0), ExclusiveAct::Nothing, "personne au volant");
        assert_eq!(x.next(Some(a), 0), ExclusiveAct::Check);
        // Pas encore assise : revue plus tard, sans rien effacer.
        x.due_ms = EXCLUSIVE_CHECK_MS;
        assert_eq!(x.next(Some(a), EXCLUSIVE_CHECK_MS - 1), ExclusiveAct::Nothing);
        assert_eq!(x.next(Some(a), EXCLUSIVE_CHECK_MS), ExclusiveAct::Check);
        // Posée : redite à son échéance.
        x = Exclusive { driver: Some(a), due_ms: 1000 + EXCLUSIVE_MS };
        assert_eq!(x.next(Some(a), 1500), ExclusiveAct::Nothing);
        assert_eq!(x.next(Some(a), 1000 + EXCLUSIVE_MS), ExclusiveAct::Check);
        // Descendu, remplacé, ou le volant est à moi (aucune voulue) : effacée aussitôt, sans attendre l'échéance.
        assert_eq!(x.next(None, 1500), ExclusiveAct::Clear);
        assert_eq!(x.next(Some(b), 1500), ExclusiveAct::Clear);
    }

    #[test]
    fn adopted_vehicle_needs_two_absences_and_a_fresh_remote_sample() {
        let id = NetId { index: 4, generation: 7 };
        let local = [20, 9];
        for model in [0, 0x6789, 0x1_0000_6789] {
            let mut car = RemoteVehicle::adopt(id, model, local);
            let mut packet = racing(1000);
            packet.header.netid = id;
            packet.header.epoch = 2;
            car.take(&packet, 1000, 1100);
            assert_eq!(car.check_original(1100, |_| None, || unreachable!()), None);
            assert_eq!(car.entity(), Some(local));
            assert_eq!(car.check_original(2100, |_| Some(false), || unreachable!()), Some(local));
            assert_eq!(car.entity(), None);
            assert_eq!(car.check_original(2349, |_| unreachable!(), || unreachable!()), None);
            car.take(&packet, 1000, 2110);
            car.check_original(2350, |_| Some(false), || unreachable!());
            assert!(matches!(car.state, State::Missing { .. }));
            packet.header.sequence += 1;
            packet.position[0] += 4.0;
            car.take(&packet, 1050, 2370);
            car.check_original(2600, |_| Some(false), || Some([1, 4]));
            assert!(matches!(car.state, State::Missing { .. }), "une autre référence existe");
            car.check_original(2850, |_| Some(false), || None);
            if model == 0 {
                assert!(matches!(car.state, State::Missing { .. }));
                continue;
            }
            assert!(car.adopted.is_none());
            assert_eq!(car.poses.back().unwrap().position, packet.position);
            assert_eq!(car.last, Some((2, packet.header.sequence)));
            if model <= u64::from(u32::MAX) {
                assert!(matches!(car.state, State::Loading));
                assert_eq!(u64::from(car.model), model);
            } else {
                assert!(matches!(car.state, State::Unknown(m, UNKNOWN_TRIES) if m == model));
            }
            car.check_original(4000, |_| unreachable!(), || unreachable!());
            car.keep_local(local, 3);
            assert_eq!(car.original(), Some(local));
            assert!(car.poses.is_empty());
            assert_eq!(car.adopted, Some(model));
        }
    }

    /// Celle que je viens de garer, et que le jeu a rangée lui-même : sa dernière pose est celle du serveur, aucune autre ne
    /// viendra. Elle manquait jusqu'à ma sortie de la zone.
    #[test]
    fn a_parked_vehicle_the_game_put_away_comes_back_by_itself() {
        let (id, local) = (NetId { index: 4, generation: 7 }, [20, 9]);
        let mut packet = racing(1000);
        (packet.header.netid, packet.header.epoch, packet.header.sequence) = (id, 3, 0);
        (packet.velocity, packet.flags) = ([0; 3], 0);
        let mut car = RemoteVehicle::adopt(id, 0x6789, local);
        car.take(&packet, 1000, 1100);
        assert_eq!(car.check_original(2100, |_| Some(false), || unreachable!()), Some(local));
        car.check_original(2400, |_| Some(false), || None);
        assert!(matches!(car.state, State::Missing { .. }), "un conducteur arrive peut-être");
        car.check_original(3100, |_| Some(false), || Some([1, 4]));
        assert!(matches!(car.state, State::Missing { .. }), "encore connue ailleurs");
        car.check_original(3400, |_| Some(false), || None);
        assert!(car.adopted.is_none() && matches!(car.state, State::Loading));
        assert_eq!(car.poses.back().unwrap().position, packet.position);
    }

    #[test]
    fn an_ignored_capture_cannot_replace_a_missing_original() {
        let local = [11, 7];
        for stamp in [999, 1000] {
            let mut car = RemoteVehicle::adopt(NetId::NONE, 17, local);
            let mut packet = racing(1000);
            packet.header.epoch = 2;
            car.take(&packet, 1000, 1100);
            assert_eq!(car.check_original(1200, |_| Some(false), || None), Some(local));
            packet.header.sequence += 1;
            car.take(&packet, stamp, 1300);
            car.check_original(1450, |_| Some(false), || None);
            assert_eq!(car.original(), Some(local), "capture refusée à {stamp} ms");
            assert_eq!(car.entity(), None);
            let mut fresh = racing(1050);
            fresh.header.epoch = 2;
            car.take(&fresh, 1050, 1500);
            packet.header.sequence += 100;
            car.take(&packet, stamp, 1550);
            car.check_original(1700, |_| Some(false), || None);
            assert!(matches!(car.state, State::Loading));
            assert_eq!(car.poses.back().unwrap().time_ms, 1050);
        }
    }

    #[test]
    fn the_first_driving_capture_can_replace_a_missing_seed_in_the_same_millisecond() {
        let local = [11, 7];
        let mut car = RemoteVehicle::adopt(NetId::NONE, 17, local);
        let mut first = racing(1000);
        first.header.epoch = 2;
        let seed = VehiclePose { header: macca_sync::Header { sequence: 0, ..first.header }, velocity: [0; 3], flags: 0, ..first };
        car.take(&seed, 1000, 1100);
        car.check_original(1200, |_| Some(false), || None);
        car.take(&first, 999, 1220);
        car.check_original(1450, |_| Some(false), || None);
        assert_eq!(car.original(), Some(local));
        car.take(&first, 1000, 1490);
        car.check_original(1700, |_| Some(false), || None);
        assert!(matches!(car.state, State::Loading));
        assert_eq!(car.shown(1000), Some(Pose::from_sync(&first, 1000)));
    }

    #[test]
    fn a_missing_vehicle_releases_its_own_reservation_before_replacement() {
        let local = [11, 7];
        for adopted in [false, true] {
            for seat in [Some(0), Some(2), None] {
                let mut car = RemoteVehicle::new(NetId::NONE, 17, None);
                car.state = State::Ready(local);
                car.adopted = adopted.then_some(17);
                car.kept = (seat, 1050);
                let mut release = None;
                car.missing(local, |v, seat| release = Some((v, seat)));
                assert_eq!(release, seat.map(|_| (local, None)));
                assert_eq!(car.kept, (None, 0));
                assert_eq!(car.entity(), None);
                assert_eq!(car.original(), adopted.then_some(local));
                assert_eq!(matches!(car.state, State::Loading), !adopted);
            }
        }
    }

    #[test]
    fn adopted_vehicle_switches_from_the_server_clock_to_the_local_clock() {
        let local = [1, 2];
        let mut car = RemoteVehicle::new(NetId::NONE, 47, None);
        car.state = State::Ready(local);
        car.exists_ms = 86_400_000;
        car.keep_local(local, 1);
        assert_eq!(car.check_original(2000, |_| Some(false), || None), Some(local));
        // Une place locale confirmée pendant le contrôle interrompt le remplacement.
        car.keep_local(local, 3);
        assert_eq!(car.entity(), Some(local));
        assert_eq!(car.last, Some((3, u32::MAX)));
    }

    #[test]
    fn adopted_vehicle_can_return_or_leave_while_the_original_is_being_checked() {
        let local = [9, 2];
        let mut car = RemoteVehicle::adopt(NetId::NONE, 17, local);
        car.check_original(100, |_| Some(false), || None);
        car.take(&racing(50), 50, 120);
        car.check_original(350, |_| None, || None);
        assert_eq!(car.entity(), None);
        car.check_original(600, |_| Some(true), || unreachable!());
        assert_eq!(car.entity(), Some(local));
        assert_eq!(car.original(), Some(local));
        car.check_original(1600, |_| Some(false), || None);
        car.remove();
        car.check_original(1900, |_| unreachable!(), || unreachable!());
        assert!(matches!(car.state, State::Failed));
    }

    #[test]
    fn only_consistent_spaced_motion_can_bend_the_rail_target() {
        let a = racing(0);
        let b = VehiclePose { position: [16.506, 0.0, 0.0], velocity: [8173, 0, 0], brake: 200, ..racing(200) };
        let received = |first: &VehiclePose, last: &VehiclePose| {
            let mut car = RemoteVehicle::new(NetId::NONE, 0, None);
            car.mode = Mode::Rail;
            car.family = Some(Family::Ground);
            car.take(first, 0, 70);
            car.take(last, 200, 270);
            car
        };
        let mut car = received(&a, &b);
        let old = car.shown(100).unwrap();
        let new = car.ground_target(old, old.position, old.velocity);
        assert!((new.position[0] - old.position[0] - 0.04).abs() < 0.00001);
        assert_eq!(new, Pose { position: new.position, ..old });
        for t in [0, 200, 210, 451] {
            let p = car.shown(t).unwrap();
            assert_eq!(car.ground_target(p, p.position, p.velocity), p);
        }
        assert_eq!(car.ground_target(old, old.position, [0.0; 3]), old);
        assert_eq!(car.ground_target(old, old.position, [81.0, 25.0, 0.0]), old);
        assert_eq!(car.ground_target(old, [old.position[0] + 8.01, 0.0, 0.0], old.velocity), old);
        car.mode = Mode::Wheels;
        assert_eq!(car.ground_target(old, old.position, old.velocity), old);
        car.mode = Mode::Rail;
        car.family = Some(Family::Water);
        assert_eq!(car.ground_target(old, old.position, old.velocity), old);
        for last in [
            VehiclePose { velocity: [0; 3], ..b },
            VehiclePose { velocity: [8100, 0, 0], position: [50.0, 0.0, 0.0], ..b },
            // Changement de direction sans lacet, malgré une distance cohérente.
            VehiclePose { velocity: [8173, 100, 0], position: [16.506, 0.1, 0.0], ..b },
            VehiclePose { flags: b.flags | macca_sync::vehicle_flags::HANDBRAKE, ..b },
            VehiclePose { throttle: 255, ..b },
            VehiclePose { flags: 0, ..b },
            VehiclePose { header: macca_sync::Header { epoch: 1, ..b.header }, ..b },
        ] {
            let mut car = received(&a, &last);
            let p = car.shown(100).unwrap();
            assert_eq!(car.ground_target(p, p.position, p.velocity), p);
        }
        let seed = VehiclePose { header: Default::default(), ..a };
        let car = received(&seed, &b);
        assert_eq!(car.ground_target(old, old.position, old.velocity), old);
    }

    #[test]
    fn after_a_gap_only_confirm_an_observed_stop_by_the_same_driver() {
        let first = racing(0);
        let stopped = VehiclePose { velocity: [0; 3], brake: 255, position: racing(250).position, ..racing(400) };
        let copy = |a: &VehiclePose, b: &VehiclePose| {
            let mut car = RemoteVehicle::new(NetId::NONE, 0, None);
            car.family = Some(Family::Ground);
            car.mode = Mode::Rail;
            car.take(a, 0, 70);
            car.take(b, 400, 470);
            car
        };
        let point = stopped.position;
        let still = Some([0.0; 3]);
        let probe = |car: &mut RemoteVehicle, when, position, speed, driven| {
            let old = car.shown(when).unwrap();
            let mut target = old;
            car.confirm_stop(&mut target, position, speed, driven);
            old != target
        };
        let mut car = copy(&first, &stopped);
        assert!(car.shown(370).unwrap().velocity[0] > 6.0);
        assert!(!probe(&mut car, 349, point, still, true));
        assert!(!probe(&mut car, 370, point, still, false));
        assert!(!probe(&mut car, 370, point, None, true));
        assert!(!probe(&mut car, 370, point, Some([0.1, 0.0, 0.0]), true));
        assert!(!probe(&mut car, 370, [point[0], 0.0, 0.2], still, true));
        assert!(!probe(&mut car, 370, [point[0] - 10.0, 0.0, 0.0], still, true));
        assert!(!probe(&mut car, 370, [point[0] + 7.0, 0.0, 0.0], still, true));
        car.mode = Mode::Task;
        assert!(!probe(&mut car, 370, point, still, true));
        car.mode = Mode::Rail;
        car.family = Some(Family::Air);
        assert!(!probe(&mut car, 370, point, still, true));
        car.family = Some(Family::Ground);
        car.take(&racing(300), 300, 471);
        assert!(probe(&mut car, 370, point, still, true));
        assert_eq!(car.shown(380).unwrap().velocity, [0.0; 3]);
        let mut next = racing(450);
        next.position = point;
        next.velocity = [50, 0, 0];
        car.take(&next, 450, 480);
        assert_eq!(car.shown(390).unwrap().velocity, [0.0; 3]);
        assert_eq!(car.shown(450).unwrap().velocity[0], 0.5);
        for b in [
            VehiclePose { brake: 0, ..stopped },
            VehiclePose { flags: 0, ..stopped },
            VehiclePose { throttle: 50, ..stopped },
            VehiclePose { velocity: [1, 0, 0], ..stopped },
            VehiclePose { header: macca_sync::Header { epoch: 1, ..stopped.header }, ..stopped },
        ] {
            assert!(!probe(&mut copy(&first, &b), 370, point, still, true));
        }
        let seed = VehiclePose { header: Default::default(), ..first };
        assert!(!probe(&mut copy(&seed, &stopped), 370, point, still, true));
        let mut car = copy(&first, &stopped);
        car.keep(1);
        assert_eq!(car.stop_after_gap_ms, 0);
        assert!(car.shown(380).is_none());
    }

    #[test]
    fn only_the_same_stop_confirms_braking_in_a_group_of_poses() {
        let send = |time| {
            let mut p = racing(time);
            p.header.epoch = 2;
            p
        };
        let stopped = VehiclePose { velocity: [0; 3], brake: 255, position: racing(250).position, ..send(400) };
        let next = VehiclePose { header: send(450).header, ..stopped };
        for (p, expected) in [
            (next, true),
            (VehiclePose { velocity: [1, 0, 0], ..next }, false),
            (VehiclePose { position: racing(251).position, ..next }, false),
            (VehiclePose { brake: 0, ..next }, false),
            (VehiclePose { flags: 0, ..next }, false),
            (VehiclePose { throttle: 127, ..next }, false),
            (VehiclePose { throttle: 129, ..next }, false),
            (VehiclePose { header: macca_sync::Header { epoch: 3, ..next.header }, ..next }, false),
        ] {
            let mut car = RemoteVehicle::new(NetId::NONE, 0, None);
            car.family = Some(Family::Ground);
            car.mode = Mode::Rail;
            car.take(&send(0), 0, 70);
            car.take(&stopped, 400, 490);
            car.take(&p, 450, 490);
            let old = car.shown(370).unwrap();
            let mut target = old;
            car.confirm_stop(&mut target, stopped.position, Some([0.0; 3]), true);
            assert_eq!(target != old, expected);
            assert_eq!(car.shown(450).unwrap().velocity, Pose::from_sync(&p, 450).velocity);
        }
    }

    #[test]
    fn taking_the_wheel_retires_unread_packets_and_the_passenger_reservation() {
        for seen in [true, false] {
            let id = NetId { index: 7, generation: 2 };
            let mut car = RemoteVehicle::new(id, 0, None);
            let mut old = racing(1000);
            old.header.netid = id;
            old.header.epoch = 7;
            if seen {
                car.take(&old, 1000, 1100);
            }
            car.kept = (Some(0), 1100);
            car.turn = 0.3;
            car.braking = true;
            car.stopped_since = Some(1000);
            if seen {
                car.keep(8);
            }
            assert!(!car.driven_here(None));
            assert!(!car.driven_here(Some((NetId { generation: 1, ..id }, 8))));
            assert_eq!(car.kept.0, Some(0), "la place d'un passager reste réservée");
            assert!(car.driven_here(Some((id, 8))));
            assert!(car.driven_here(Some((id, 8))));
            // Au retour comme passager, la case contient une séquence encore jamais lue.
            old.header.sequence += 1;
            old.position[0] += 4.17;
            car.take(&old, 1050, 3100);
            let stale = car.shown(3000);
            eprintln!("après changement de volant, ordre résiduel {:?}", stale.map(|p| order([250.0, 0.0, 0.0], &p)));
            assert!(stale.is_none());
            assert_eq!((car.kept.0, car.turn, car.braking, car.stopped_since), (None, 0.0, false, None));
            // Ni une répétition du mandat local ni ses propres poses ne relancent le rail.
            old.header.epoch = 8;
            car.take(&old, 3050, 3150);
            assert!(car.shown(3050).is_none());
            let mut next = racing(3100);
            next.header.netid = id;
            next.header.epoch = 9;
            car.take(&next, 3100, 3200);
            assert_eq!(car.shown(3100).unwrap().position, next.position);
        }
    }

    #[test]
    fn after_local_driving_the_new_driver_has_a_fresh_display_clock() {
        let mut car = RemoteVehicle::new(NetId::NONE, 0, None);
        let mut fresh = RemoteVehicle::new(NetId::NONE, 0, None);
        for now in (0..5000).step_by(50) {
            car.display_time(now, now, Some(430));
        }
        assert!(car.driven_here(Some((car.netid, 8))));
        let mut worst = 0.0_f32;
        for now in (10070..10800).step_by(10) {
            let stamp = (now - 70) / 50 * 50;
            let mut packet = racing(stamp);
            packet.header.epoch = 9;
            let read = |v: &mut RemoteVehicle| {
                v.take(&packet, stamp, now);
                let (shown, _) = v.display_time(now, now, Some(100));
                v.shown(shown).unwrap().position[0]
            };
            worst = worst.max((read(&mut car) - read(&mut fresh)).abs());
        }
        eprintln!("à 300 km/h, écart maximal à une copie neuve après la reprise {worst:.3} m");
        assert!(worst < 0.01);
    }

    #[test]
    fn a_new_mandate_does_not_draw_a_route_between_unrelated_positions() {
        for server_seed in [false, true] {
            for shift in [0.0, 200.0] {
                let mut car = RemoteVehicle::new(NetId::NONE, 0, None);
                let mut old = racing(1000);
                old.header.epoch = 7;
                car.take(&old, 1000, 1100);
                if server_seed {
                    let mut seed = old;
                    (seed.header.epoch, seed.header.sequence) = (8, 0);
                    car.take(&seed, 1000, 1120);
                }
                let mut next = racing(1200);
                (next.header.epoch, next.header.sequence) = (8, 1);
                next.position[0] += shift;
                car.take(&next, 1200, 1250);
                car.take(&old, 1000, 1250);
                let mut previous = old.position;
                let mut places = 0;
                for t in (1010..=1200).step_by(10) {
                    let p = car.shown(t).unwrap();
                    places += usize::from(matches!(order(previous, &p), Order::Place(..)));
                    if shift == 0.0 {
                        assert!((p.position[0] - racing(t).position[0]).abs() < 0.001);
                    }
                    previous = p.position;
                }
                eprintln!("pose initiale serveur {server_seed}, décalage {shift} m, replacements {places}");
                assert_eq!(places, usize::from(shift > 0.0));
                assert_eq!(previous, next.position);
            }
        }
    }

    #[test]
    fn a_first_driving_sample_supersedes_the_server_seed_in_the_same_millisecond() {
        for shift in [0.0, 200.0] {
            let mut car = RemoteVehicle::new(NetId::NONE, 0, None);
            let mut seed = racing(1000);
            (seed.header.epoch, seed.header.sequence) = (8, 0);
            (seed.velocity, seed.flags) = ([0; 3], 0);
            car.take(&seed, 1000, 1100);
            let mut next = racing(1000);
            (next.header.epoch, next.header.sequence) = (8, 1);
            next.position[0] += shift;
            car.take(&next, 999, 1102);
            assert_eq!(car.shown(1000), Some(Pose::from_sync(&seed, 1000)));
            next.header.sequence += 1;
            car.take(&next, 1000, 1105);
            car.take(&seed, 1000, 1110);
            assert_eq!(car.shown(1000), Some(Pose::from_sync(&next, 1000)));
            assert_eq!(car.poses.len(), 1);
        }
    }

    #[test]
    fn parked_at_the_start_of_a_tick_replaces_the_last_driving_sample() {
        for stop in [995, 1000, 1005] {
            let mut car = RemoteVehicle::new(NetId::NONE, 0, None);
            let mut fast = racing(1000);
            fast.header.epoch = 7;
            let mut parked = fast;
            (parked.header.epoch, parked.header.sequence) = (8, 0);
            (parked.velocity, parked.flags) = ([0; 3], 0);
            car.take(&fast, 1000, 1100);
            car.take(&parked, stop, 1120);
            // Une nouvelle lecture de la même case puis l'arrivée tardive d'une pose de l'ancien mandat.
            car.take(&fast, 1000, 1140);
            fast.header.sequence += 1;
            car.take(&fast, 1010, 1140);
            let p = car.shown(1200).unwrap();
            assert_eq!(p.position, parked.position);
            assert_eq!(p.velocity, [0.0; 3]);
            assert!(p.controls.is_none());
            assert_eq!(car.last, Some((8, 0)));
            car.hold();
            car.take(&fast, 1010, 1160);
            assert!(car.shown(1200).is_none());
        }
    }

    /// Née à 2,3 m, posée à 0,8 m, ou glissée un peu plus bas dans la pente : elle y reste. Poussée plus loin, soulevée, ou passée sous la route, elle revient à sa pose.
    #[test]
    fn a_server_vehicle_stays_where_it_landed() {
        let born = [10.0, 20.0, 2.3];
        for current in [[10.5, 20.0, 0.8], [10.0, 20.0, 1.9], [10.7, 20.0, 2.2], born] {
            assert_eq!(landed(born, current, 0), current);
        }
        for current in [[10.0, 20.0, 2.7], [10.0, 20.0, 0.2], [12.0, 20.0, 0.8]] {
            assert_eq!(landed(born, current, PARK_TRIES - 1), born, "{current:?}");
        }
        // Tombée d'un toit, deux fois : elle reste en bas. Passée sous la carte, elle revient toujours.
        let (fallen, lost) = ([13.0, 20.0, -1.0], [10.0, 20.0, -40.0]);
        assert_eq!([landed(born, fallen, PARK_TRIES - 1), landed(born, fallen, PARK_TRIES), landed(born, lost, PARK_TRIES)], [born, fallen, born]);
        // Percutée vingt fois sur un parking : toujours la même place.
        assert_eq!(landed(born, [13.0, 20.0, 2.2], 20), born);
    }

    /// Seule celle qui est déjà là, garée, peut être poussée : pas celle qui arrive avec ses premières poses, ni celle qui roule.
    #[test]
    fn only_a_parked_car_already_here_departs() {
        let mut parked = racing(1000);
        (parked.header.epoch, parked.header.sequence, parked.velocity) = (1, 0, [0; 3]);
        let mut next = racing(1500);
        (next.header.epoch, next.header.sequence) = (2, 1);
        for (here, departs) in [(false, false), (true, true)] {
            let mut car = RemoteVehicle::new(NetId::NONE, 0, None);
            car.take(&parked, 1000, 1100);
            if here {
                car.state = State::Ready([1, 1]);
            }
            assert!(!car.departs);
            car.take(&next, 1500, 1600);
            assert_eq!(car.departs, departs);
            car.departs = false;
            next.header.sequence = 2;
            car.take(&next, 1550, 1650);
            assert!(!car.departs, "elle roule déjà");
            next.header.sequence = 1;
        }
    }

    #[test]
    fn a_car_pushed_aside_keeps_its_speed() {
        let yaw = 0.6f32;
        let (ahead, aside) = ([-yaw.sin(), yaw.cos()], [yaw.cos(), yaw.sin()]);
        let go = |a: f32, b: f32| rolls([ahead[0] * a + aside[0] * b, ahead[1] * a + aside[1] * b, 0.0], yaw);
        for (a, b) in [(8.0, 0.0), (-3.0, 0.0), (20.0, 4.0), (0.0, 0.0)] {
            assert!((go(a, b).unwrap() - a).abs() < 1e-4, "elle roule, à {a} m/s");
        }
        for (a, b) in [(0.0, 5.0), (0.0, -5.0), (3.0, 4.0)] {
            assert_eq!(go(a, b), None, "de côté à {b} m/s");
        }
    }

    #[test]
    fn a_parked_epoch_does_not_drive_between_two_identical_positions() {
        let mut car = RemoteVehicle::new(NetId::NONE, 0, None);
        for ms in [900, 950, 1000] {
            let mut packet = racing(ms);
            packet.header.epoch = 7;
            car.take(&packet, ms, ms + 110);
        }
        let mut parked = racing(1000);
        (parked.header.epoch, parked.header.sequence) = (8, 0);
        (parked.velocity, parked.flags) = ([0; 3], 0);
        car.take(&parked, 1200, 1320);
        assert_eq!(car.shown(950).unwrap().position, racing(950).position, "la fin du trajet reste visible");
        for shown in [1000, 1050, 1100, 1200, 1600] {
            let p = car.shown(shown).unwrap();
            assert_eq!(p.position, parked.position);
            assert_eq!(p.velocity, [0.0; 3], "à {shown} ms");
            assert!(p.controls.is_none());
        }
        let mut next = racing(1050);
        (next.header.epoch, next.header.sequence) = (9, 1);
        car.take(&next, 2050, 2160);
        car.take(&parked, 1200, 2160);
        let still = car.shown(1900).unwrap();
        assert_eq!(still.position, parked.position);
        assert_eq!(still.velocity, [0.0; 3]);
        assert_eq!(car.shown(2050).unwrap().velocity, Pose::from_sync(&next, 2050).velocity);
    }

    #[test]
    fn departure_from_a_parked_epoch_leaves_time_to_cover_the_gap() {
        let mut car = RemoteVehicle::new(NetId::NONE, 0, None);
        let mut packet = VehiclePose::default();
        packet.header.epoch = 1;
        car.take(&packet, 1000, 1100);
        packet.header.epoch = 2;
        packet.header.sequence = 1;
        packet.position[0] = 10.0;
        packet.velocity[0] = 2000;
        car.take(&packet, 5000, 5100);
        assert_eq!(car.shown(4000).unwrap().position[0], 0.0);
        assert_eq!(car.shown(4500).unwrap().position[0], 5.0);
        assert_eq!(car.shown(5000).unwrap().position[0], 10.0);
    }

    #[test]
    fn a_late_driver_does_not_stop_a_racing_car() {
        let mut car = RemoteVehicle::new(NetId::NONE, 0, None);
        let mut frozen = 0;
        let mut worst = 0.0_f32;
        let mut before = 0;
        // Une pose toutes les 50 ms, 330 ms de trajet. Une sur dix arrive après la suivante.
        for ms in (0..6000).step_by(10) {
            let now = ms + 330;
            if ms % 50 == 0 && ms % 500 != 250 {
                car.take(&racing(ms), ms, now);
                if ms >= 50 {
                    car.take(&racing(ms - 50), ms - 50, now);
                }
            }
            let (shown, _) = car.display_time(now, ms, (ms >= 4000).then_some(355));
            assert!(shown > before);
            before = shown;
            if (2000..4000).contains(&ms) {
                let p = car.shown(shown).unwrap();
                frozen += u32::from(p.velocity[0] == 0.0 || p.controls.is_none());
                worst = worst.max((p.position[0] - racing(shown).position[0]).abs());
            }
        }
        assert_eq!(car.delay.now(), 355, "le retard du conducteur reprend la main");
        assert_eq!(frozen, 0, "sur 200 images, écart maximal {worst:.3} m");
        assert!(worst < 0.001, "{worst}");
    }

    #[test]
    fn a_parked_or_silent_car_does_not_build_up_delay() {
        let mut car = RemoteVehicle::new(NetId::NONE, 0, None);
        for ms in (0..=2000).step_by(50) {
            let parked = VehiclePose { velocity: [0; 3], position: [0.0; 3], ..racing(ms) };
            car.take(&parked, ms, ms + 330);
            assert_eq!(car.display_time(ms + 330, ms, None).0, ms + 330 - DISPLAY_DELAY_MS);
        }
        for ms in (4000..=6000).step_by(50) {
            car.take(&racing(ms), ms, ms + 330);
            car.display_time(ms + 330, ms, None);
        }
        assert_eq!(car.delay.now(), 380);
        for ms in (6050..=12000).step_by(50) {
            car.take(&racing(6000), 6000, ms + 330);
            car.display_time(ms + 330, ms, None);
        }
        assert_eq!(car.delay.now(), DISPLAY_DELAY_MS);
        car.take(&racing(12000), 12000, 12025);
        assert_eq!(car.display_time(12025, 12000, None).0, 12025 - DISPLAY_DELAY_MS);
    }

    #[test]
    fn the_ground_rail_preserves_reverse_vertical_motion_and_brakes() {
        let mut p = pose(500, 0.0, -16.0, 0.3);
        p.velocity = [-16.0, 4.0, -2.0];
        p.controls = Some(Controls { brake: 1.0, ..Controls::default() });
        assert_eq!(rail_target(p, 1.0), p);
        assert_eq!(rail_target(p, 0.75), Pose { velocity: [-12.0, 3.0, -2.0], ..p });
    }

    #[test]
    fn a_stopped_car_keeps_its_wheel_turned_and_leaves_at_once() {
        let c = Controls { steer: 0.8, ..Controls::default() };
        assert!(rests(&c, 0.0, 0.05, 0.0, false) && !rests(&c, 0.0, 0.3, 0.0, false) && rests(&c, 0.0, 0.3, 0.0, true));
        assert_eq!((at_rest(&c).steer, at_rest(&c).handbrake), (0.8, 1.0));
        let gas = Controls { throttle: 0.6, ..c };
        assert!(!rests(&gas, 0.0, 0.05, 0.0, true));
        assert!(rests(&Controls { brake: 1.0, ..gas }, 0.0, 0.05, 0.0, true), "il patine sur place");
    }

    #[test]
    fn interpolation_and_the_short_way_round() {
        let poses = [pose(0, 0.0, 10.0, 3.0), pose(100, 1.0, 10.0, -3.0)];
        let p = interpolate(&poses, 50).unwrap();
        assert!((p.position[0] - 0.5).abs() < 1e-5);
        // De 3 à −3 rad par le plus court : en passant par π.
        assert!(p.rotation[2].abs() > 3.0, "{}", p.rotation[2]);
        // Prolongée 250 ms au plus, à 10 m/s ; figée ensuite, à l'arrêt.
        assert!((interpolate(&poses, 1000).unwrap().position[0] - 3.5).abs() < 1e-4);
        assert_eq!(interpolate(&poses, 1000).unwrap().velocity, [0.0; 3]);
        assert_eq!(interpolate(&poses, 200).unwrap().velocity[0], 10.0);
    }

    /// Cercle de référence, avec passage de ±π entre les deux premières poses. Cap nul vers le nord.
    fn circle(ms: u64, speed: f64, turn: f64) -> VehiclePose {
        let start = (std::f64::consts::PI - 0.003).copysign(turn);
        let yaw = start + turn * ms as f64 / 1000.0;
        let radius = speed / turn;
        VehiclePose {
            header: macca_sync::Header { sequence: ms as u32 + 1, ..Default::default() },
            position: [(radius * (yaw.cos() - start.cos())) as f32, (radius * (yaw.sin() - start.sin())) as f32, 0.0],
            rotation: [0, 0, macca_sync::angle_from_radians(yaw as f32)],
            velocity: [(-speed * yaw.sin()) as f32, (speed * yaw.cos()) as f32, 0.0].map(macca_sync::cm_per_second),
            ..Default::default()
        }
    }

    #[test]
    fn a_missing_packet_keeps_the_bend_at_speed() {
        let distance = |a: [f32; 3], b: [f32; 3]| (a[0] - b[0]).hypot(a[1] - b[1]);
        for (speed, rate) in [(300.0 / 3.6, 0.15), (40.0, 0.35)] {
            for turn in [rate, -rate] {
                let at = |ms| circle(ms, speed, turn);
                let mut car = RemoteVehicle::new(NetId::NONE, 0, None);
                car.take(&at(0), 0, 0);
                car.take(&at(40), 40, 40);
                for ms in [80, 170, 290] {
                    let p = car.shown(ms).unwrap();
                    let actual = Pose::from_sync(&at(ms), ms);
                    let gap = distance(p.position, actual.position);
                    let heading = angle_gap(p.rotation[2], actual.rotation[2]);
                    let velocity = distance(p.velocity, actual.velocity);
                    eprintln!("{speed:.1} m/s, {turn} rad/s, +{} ms : {gap:.4} m, {:.3}°, {velocity:.3} m/s", ms - 40, heading.to_degrees());
                    assert!(gap < 0.01 && heading < 0.001 && velocity < 0.08);
                }
                let end = car.shown(290).unwrap();
                let frozen = car.shown(500).unwrap();
                assert_eq!(frozen.position, end.position);
                assert_eq!(frozen.rotation, end.rotation);
                assert_eq!(frozen.velocity, [0.0; 3]);
                car.take(&at(290), 290, 290);
                assert!(distance(car.shown(290).unwrap().position, at(290).position) < 1e-5);
            }
        }
    }

    #[test]
    fn a_bend_needs_recent_consistent_motion() {
        for (speed, turn, dt) in [(3.0, 0.3, 50), (10.0, 1.8, 50), (40.0, 0.7, 50), (40.0, 0.3, 300)] {
            let poses = [0, dt].map(|ms| Pose::from_sync(&circle(ms, speed, turn), ms));
            assert!(bend(&poses).is_none(), "{speed} m/s, {turn} rad/s, {dt} ms");
        }
    }

    #[test]
    fn a_straight_run_or_a_skid_keeps_its_tangent() {
        let a = pose(0, 0.0, 80.0, 0.0);
        let b = Pose { velocity: [80.0, 0.0, -2.0], ..pose(50, 4.0, 80.0, 0.0) };
        for poses in [&[b][..], &[a, b], &[pose(0, 0.0, 80.0, 0.05), b]] {
            let p = interpolate(poses, 300).unwrap();
            assert_eq!(p.position, [24.0, 0.0, -0.5]);
            assert_eq!(p.velocity, b.velocity);
            assert_eq!(p.rotation, b.rotation);
        }
    }

    #[test]
    fn the_ground_rail_caps_a_speed_change_even_if_the_driver_changes_their_mind() {
        let mut car = RemoteVehicle::new(NetId::NONE, 0, None);
        car.family = Some(Family::Ground);
        car.mode = Mode::Rail;
        let controls = Some(Controls { throttle: 0.5, ..Default::default() });
        let a = Pose { velocity: [40.0, 0.0, 1.0], controls, ..pose(0, 0.0, 0.0, -std::f32::consts::FRAC_PI_2) };
        let b = Pose { time_ms: 100, position: [4.06, 0.0, 0.1], velocity: [41.2, 0.0, 1.0], ..a };
        car.feed(a);
        car.feed(b);
        for ms in [0, 50, 100] {
            assert_eq!(car.target(ms, true), car.target(ms, false));
        }
        for ms in [120, 180, 200, 250, 350] {
            let p = car.shown(ms).unwrap();
            let before = car.target(ms, false).unwrap();
            let dt = ((ms - 100) as f32 / 1000.0).min(0.1);
            assert!((p.velocity[0] - b.velocity[0] - 12.0 * dt).abs() < 0.001);
            assert!((p.position[0] - before.position[0]).abs() <= 0.241);
            assert_eq!((p.velocity[2], p.position[2], p.controls), (1.0, before.position[2], controls));
        }
        let frozen = car.shown(351).unwrap();
        assert_eq!(frozen.position, car.shown(350).unwrap().position);
        assert_eq!((frozen.velocity, frozen.controls), ([0.0; 3], None));
        let next = Pose { time_ms: 360, controls: Some(Controls { brake: 1.0, ..Default::default() }), ..b };
        car.feed(next);
        assert_eq!(car.shown(360).unwrap(), next);
    }

    #[test]
    fn speed_prediction_requires_a_driver_and_consistent_ground_motion() {
        let mut car = RemoteVehicle::new(NetId::NONE, 0, None);
        let a = Pose { controls: Some(Controls::default()), ..pose(0, 0.0, 20.0, -std::f32::consts::FRAC_PI_2) };
        let b = Pose { time_ms: 100, position: [2.04, 0.0, 0.0], velocity: [20.8, 0.0, 0.0], ..a };
        car.feed(a);
        car.feed(b);
        let original = car.target(200, false);
        for family in [None, Some(Family::Ground), Some(Family::Water), Some(Family::Air)] {
            for mode in [Mode::Task, Mode::Wheels, Mode::Rail] {
                (car.family, car.mode) = (family, mode);
                assert_eq!(car.target(200, false), original);
                assert_eq!(car.shown(200) != original, family == Some(Family::Ground) && mode == Mode::Rail);
            }
        }
        for next in [
            Pose { time_ms: 10, ..b },
            Pose { time_ms: 300, ..b },
            Pose { controls: None, ..b },
            Pose { position: [80.0, 0.0, 0.0], ..b },
            Pose { velocity: [22.0, 0.0, 0.0], ..b },
            Pose { velocity: [20.8, 0.0, 8.0], ..b },
            Pose { velocity: [20.0, 3.0, 0.0], ..b },
            Pose { controls: Some(Controls { throttle: -0.2, ..Default::default() }), ..b },
            Pose { controls: Some(Controls { brake: 1.0, ..Default::default() }), ..b },
            Pose { controls: Some(Controls { handbrake: 1.0, ..Default::default() }), ..b },
        ] {
            let pair = [a, next];
            let old = interpolate(&pair, next.time_ms + 100).unwrap();
            let mut new = old;
            continue_speed(&pair, &mut new);
            assert_eq!(old, new);
        }
    }

    /// Compare les prévisions aux échantillons suivants d'un trajet enregistré par MACCA_POSE_RECORD.
    #[test]
    #[ignore = "mesure hors jeu sur la trace de MACCA_VEHICLE_MIRROR"]
    fn bends_on_recorded_run() {
        let trace = super::super::load(&std::env::var("MACCA_VEHICLE_MIRROR").unwrap()).unwrap();
        let path: Vec<_> = trace.iter().map(|p| Pose::from_sync(&VehiclePose {
            position: p.position,
            rotation: [0, 0, macca_sync::angle_from_radians(p.heading)],
            velocity: p.velocity.map(macca_sync::cm_per_second),
            ..Default::default()
        }, p.time_ms)).collect();
        let mut errors = [Vec::new(), Vec::new()];
        let mut turns = 0;
        for (i, w) in path.windows(2).enumerate() {
            if w[1].velocity[0].hypot(w[1].velocity[1]) < 10.0 {
                continue;
            }
            for next in &path[i + 2..] {
                if next.time_ms > w[1].time_ms + EXTRAPOLATION_MS {
                    break;
                }
                if next.time_ms <= w[1].time_ms {
                    continue;
                }
                turns += usize::from(bend(w).is_some());
                for (set, input) in errors.iter_mut().zip([&w[1..], w]) {
                    let p = interpolate(input, next.time_ms).unwrap();
                    let d = (p.position[0] - next.position[0]).hypot(p.position[1] - next.position[1]);
                    let yaw = angle_gap(p.rotation[2], next.rotation[2]).to_degrees();
                    let speed = (p.velocity[0] - next.velocity[0]).hypot(p.velocity[1] - next.velocity[1]);
                    set.push([d, yaw, speed]);
                }
            }
        }
        assert!(!errors[0].is_empty(), "la trace ne contient aucun passage à 10 m/s ou plus avec un échantillon suivant à moins de 250 ms");
        eprintln!("{turns} arcs sur {} prévisions", errors[0].len());
        for (mode, set) in ["tangente", "arc"].into_iter().zip(&mut errors) {
            let n = set.len();
            for (i, unit) in ["m", "°", "m/s"].into_iter().enumerate() {
                set.sort_by(|a, b| a[i].total_cmp(&b[i]));
                let mean = set.iter().map(|s| s[i]).sum::<f32>() / n as f32;
                eprintln!("{mode} ({unit}) : moyenne {mean:.4}, p95 {:.4}, max {:.4}", set[n * 95 / 100][i], set[n - 1][i]);
            }
        }
    }

    #[test]
    fn the_correction_brings_the_copy_back() {
        let yaw0 = |x: f32, y: f32, v: f32| Pose { position: [x, y, 0.0], velocity: [0.0, v, 0.0], ..pose(0, 0.0, 0.0, 0.0) };
        let c = Controls { throttle: 0.5, ..Controls::default() };
        // Sur sa pose, à sa vitesse : les commandes reçues telles quelles.
        assert_eq!(corrected(&c, [0.0; 3], 0.0, [0.0, 10.0, 0.0], &yaw0(0.0, 0.0, 10.0)), c);
        // Sa pose à gauche (cap au nord : vers −x), ou plus tournée vers la gauche : le volant à gauche.
        assert!(corrected(&c, [0.0; 3], 0.0, [0.0, 10.0, 0.0], &yaw0(-1.0, 0.0, 10.0)).steer > 0.05);
        let turned = Pose { rotation: [0.0, 0.0, 0.2], ..yaw0(0.0, 0.0, 10.0) };
        assert!(corrected(&c, [0.0; 3], 0.0, [0.0, 10.0, 0.0], &turned).steer > 0.2);
        // En retard : plus d'accélérateur ; trop rapide : moins, puis le frein.
        assert!(corrected(&c, [0.0; 3], 0.0, [0.0, 10.0, 0.0], &yaw0(0.0, 2.0, 10.0)).throttle > 0.6);
        let fast = corrected(&c, [0.0; 3], 0.0, [0.0, 16.0, 0.0], &yaw0(0.0, 0.0, 10.0));
        assert!(fast.throttle == 0.0 && fast.brake > 0.1, "{fast:?}");
        // En marche arrière : l'accélérateur reste négatif, et le cap se corrige dans l'autre sens.
        let back = Controls { throttle: -0.5, ..Controls::default() };
        let r = corrected(&back, [0.0; 3], 0.0, [0.0, -5.0, 0.0], &yaw0(0.0, -1.0, -5.0));
        assert!(r.throttle < -0.5 && r.brake == 0.0, "{r:?}");
        let turned = Pose { rotation: [0.0, 0.0, 0.2], ..yaw0(0.0, 0.0, -5.0) };
        assert!(corrected(&back, [0.0; 3], 0.0, [0.0, -5.0, 0.0], &turned).steer < -0.2);
    }

    #[test]
    fn controls_are_mixed_then_dropped_when_frozen() {
        let (mut a, mut b) = (pose(0, 0.0, 10.0, 0.0), pose(100, 1.0, 10.0, 0.0));
        a.controls = Some(Controls { throttle: 1.0, ..Controls::default() });
        b.controls = Some(Controls { steer: 1.0, throttle: 1.0, ..Controls::default() });
        assert!((interpolate(&[a, b], 50).unwrap().controls.unwrap().steer - 0.5).abs() < 1e-5);
        assert_eq!(interpolate(&[a, b], 200).unwrap().controls, b.controls, "prolongée");
        assert_eq!(interpolate(&[a, b], 1000).unwrap().controls, None, "figée");
        assert!(angle_gap(3.1, -3.1) < 0.1, "par le plus court");
    }

    #[test]
    fn the_turn_rate_comes_from_two_poses() {
        let (a, b) = (pose(0, 0.0, 10.0, 3.1), pose(200, 2.0, 10.0, -3.0));
        // 0,18 rad en 0,2 s, par le plus court : 0,9 rad/s, sans lissage sur 200 ms.
        let turn = turn_rate(0.0, &a, &b);
        assert!((turn - (std::f32::consts::TAU - 6.1) / 0.2).abs() < 1e-4, "{turn}");
        assert_eq!(turn_rate(1.0, &a, &pose(900, 2.0, 10.0, -3.0)), 0.0, "après un trou");
        // Le point visé suit l'arc : en tournant à gauche à 10 m/s, il passe à gauche du point droit devant.
        let p = super::super::driver::lead_point([0.0; 3], [0.0, 10.0, 0.0], 0.5, LEAD_S);
        assert!(p[0] < -1.0 && p[1] < 10.0, "{p:?}");
    }

    #[test]
    fn a_vehicle_drives_toward_its_pose_and_is_placed_when_far() {
        let wanted = pose(0, 0.0, 10.0, 0.0);
        // Sur place : la vitesse reçue.
        assert_eq!(order([0.0; 3], &wanted), Order::Drive([10.0, 0.0, 0.0], [0.0, 0.0, 0.0]));
        // 1 m de retard : 3 m/s de plus.
        assert_eq!(order([-1.0, 0.0, 0.0], &wanted), Order::Drive([13.0, 0.0, 0.0], [0.0, 0.0, 0.0]));
        // 7 m de retard : la correction plafonnée à 15 m/s.
        let Order::Drive(v, _) = order([-7.0, 0.0, 0.0], &wanted) else { panic!() };
        assert!((v[0] - 25.0).abs() < 1e-4);
        // Au-delà de 8 m : replacé.
        assert!(matches!(order([-9.0, 0.0, 0.0], &wanted), Order::Place(..)));
    }
}
