//! Le pilote d'une marionnette : interpole les poses reçues et décide placer, aller ou arrêter. Sans le jeu.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

pub use super::api::{Gait, Pace, Pose, STANDING, angle_to, flat_distance, ground_speed};

mod jump;
mod turn;

pub const DISPLAY_DELAY_MS: u64 = 100;
/// Prolongement après la dernière pose, puis gel.
pub const EXTRAPOLATION_MS: u64 = 250;
/// Au moins ça, ou TELEPORT_SECONDS de sa vitesse.
pub const TELEPORT_DISTANCE: f32 = 4.0;
/// La marge avant de replacer, en secondes de sa vitesse : 1,5 (avec 1,0, replacée dans les virages serrés au sprint ; avec 1,5
/// et la visée en arc, aucune remise en place, 3,4 m d'écart moyen). `MACCA_PUPPET_TELEPORT=<secondes>` pour en essayer une
/// autre.
pub static TELEPORT_SECONDS: AtomicU32 = AtomicU32::new(0x3fc0_0000);
/// La hauteur est laissée à la physique du jeu (pentes, escaliers) : une remise en place seulement au-delà de ça, ou de l'écart
/// au sol s'il est plus grand (pente jusqu'à 45°). Une hauteur imposée fait tomber et retomber.
pub const HEIGHT_TOLERANCE: f32 = 3.0;
/// Une remise en place pour la hauteur qui revient (rien sous la pose ici : un objet absent chez nous) attend de plus en plus, de
/// LIFT_WAIT_MS à LIFT_WAIT_MAX_MS ; entre-temps, elle suit au sol d'ici.
pub const LIFT_WAIT_MS: u64 = 2000;
pub const LIFT_WAIT_MAX_MS: u64 = 30_000;
/// La tâche vise la pose prolongée de LEAD_S, en arc à sa vitesse de virage : tout droit, le point tombait dehors dans un virage
/// serré, la marionnette faisait le grand tour et se faisait replacer.
pub const LEAD_S: f32 = 1.0;
/// Le lissage de la vitesse de virage.
const TURN_SMOOTH_MS: f32 = 200.0;
/// La marche tenue (`gait`) : le but est à GOAL_M devant elle, vers la pose prolongée de STEER_S (au moins STEER_M) ; la
/// tâche n'est redonnée que si le jeu l'a finie ou remplacée, LOST_MS au plus tôt.
const STEER_S: f32 = 0.5;
const STEER_M: f32 = 1.5;
const GOAL_M: f32 = 20.0;
const LOST_MS: u64 = 600;
/// Sous cette vitesse demandée, son joueur a lâché le stick : elle s'arrête tout de suite, avec la même animation que lui, si sa
/// pose est à moins de STOP_GAP. L'écart qui reste se corrige en glissant ([`Command::Slide`]), pas en marchant : elle dépassait
/// le point de 1,8 m, faisait demi-tour et revenait.
const STOP_GAP: f32 = 2.5;
/// Le freinage et le pivot sur place : sa tâche de marche reste, l'allure à zéro et le cap voulu soumis à chaque image, comme
/// le joueur ; le jeu joue son animation. Un ordre d'arrêt la laissait filer à 5 m/s une demi-seconde. Au bout, l'arrêt.
const BRAKE_MS: u64 = 1200;
/// Depuis moins que ça, elle part : ni élan ni rattrapage, qui casseraient son départ.
const START_MS: u64 = 800;
const SLIDE_AFTER_MS: u64 = 700;
const SLIDE_FROM_M: f32 = 0.1;
const SLIDE_STEP_M: f32 = 0.02;
/// Chaque relance la ralentit : au moins 1,5 m ou une demi-seconde de sa vitesse, ou 1,5 s.
pub const RETASK_DISTANCE: f32 = 1.5;
pub const RETASK_MS: u64 = 1500;
/// Allure au-dessus au-delà de CATCH_UP_DISTANCE, retour sous CAUGHT_UP_DISTANCE (sans hésiter entre les deux).
pub const CATCH_UP_DISTANCE: f32 = 1.5;
pub const CAUGHT_UP_DISTANCE: f32 = 0.5;
pub const ARRIVAL_DISTANCE: f32 = 0.5;
/// Vitesse de l'animation (SetPedMoveRateOverride) : +RATE_PER_M par mètre de retard, entre RATE_MIN et RATE_MAX. RATE_MAX est la
/// borne du jeu : au-dessus de 1,15, il ignore la demande.
pub const RATE_PER_M: f32 = 0.15;
pub const RATE_MIN: f32 = 0.8;
pub const RATE_MAX: f32 = 1.15;
const _: () = assert!(RATE_MAX <= 1.15, "au-dessus, le jeu ignore la vitesse demandée");

/// Poses triées par heure.
pub fn interpolate(poses: &[Pose], time_ms: u64) -> Option<Pose> {
    let first = *poses.first()?;
    if time_ms <= first.time_ms {
        return Some(first);
    }
    for pair in poses.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if time_ms <= b.time_ms {
            // La réapparition peut changer de lieu, un script aussi. Ne pas tirer le corps vers le départ.
            if a.dead && !b.dead || leaps(&a, &b) {
                return Some(if time_ms == b.time_ms { b } else { Pose { time_ms, ..a } });
            }
            let span = (b.time_ms - a.time_ms).max(1) as f32;
            let k = (time_ms - a.time_ms) as f32 / span;
            let mut p = Pose {
                time_ms,
                position: lerp(a.position, b.position, k),
                heading: lerp_angle(a.heading, b.heading, k),
                velocity: lerp(a.velocity, b.velocity, k),
                gait: if k < 0.5 { a.gait } else { b.gait },
                dead: if time_ms == b.time_ms { b.dead } else { a.dead },
                flags: if k < 0.5 { a.flags } else { b.flags },
            };
            if let Some(bend) = turn::sample(&a, &b, time_ms) {
                p.position[..2].copy_from_slice(&bend.position[..2]);
            } else if let Some(flight) = jump::sample(&a, &b, time_ms) {
                p.position[2] += flight.lift;
            }
            return Some(p);
        }
    }
    let last = *poses.last()?;
    let beyond = time_ms - last.time_ms;
    let mut p = last;
    p.time_ms = time_ms;
    if let [.., a, b] = poses && let Some(bend) = turn::sample(a, b, time_ms) {
        p.position = bend.position;
        p.heading = bend.heading;
        return Some(p);
    }
    let v = if let [.., a, b] = poses && let Some(flight) = jump::sample(a, b, time_ms) {
        flight.velocity
    } else {
        pace(poses, last.time_ms).map_or(last.velocity, |p| p.velocity)
    };
    let (elapsed_s, _) = coast(&last, beyond, v);
    for i in 0..3 {
        p.position[i] += v[i] * elapsed_s;
    }
    Some(p)
}

/// Un script l'a posé ailleurs d'un coup : aucun corps ne va de l'un à l'autre à cette vitesse. Prolongé, un mort remonté de six
/// mètres passait une image sept mètres au-dessus de la rue.
fn leaps(a: &Pose, b: &Pose) -> bool {
    use macca_sync::flags::{CLIMB, FALL, JUMP, RAGDOLL, SWIM};
    let seconds = b.time_ms.saturating_sub(a.time_ms).max(16) as f32 / 1000.0;
    let [x, y, z] = [0, 1, 2].map(|i| (b.position[i] - a.position[i]).abs() / seconds);
    let falls = (a.flags | b.flags) & (JUMP | FALL | SWIM | CLIMB | RAGDOLL) != 0;
    x.hypot(y).max(z) > LEAP || !falls && z > PACE_MAX
}

fn braking(last: &Pose) -> bool {
    use macca_sync::flags::{CLIMB, FALL, JUMP, RAGDOLL, SWIM};
    last.gait == Gait::Still && !last.dead && last.flags & (JUMP | FALL | SWIM | CLIMB | RAGDOLL) == 0
        && ground_speed(last.velocity) < 0.1 && last.velocity[2].abs() < 0.1
}

/// Durée à prolonger (s) et pente de cette durée, pour donner la même trajectoire au rail.
/// À pied, le stick relâché précède l'arrêt réel. Sans nouvelle pose, on amortit l'élan puis
/// on rejoint le dernier point reçu sans le saut qu'une coupure à 70 ms provoquait.
fn coast(last: &Pose, beyond: u64, velocity: [f32; 3]) -> (f32, f32) {
    const HOLD_MS: u64 = 60;
    const RETURN_MS: u64 = 80;
    const FREE_M: f32 = 0.04;
    const BRAKE_M: f32 = 0.02;
    if !braking(last) {
        return (beyond.min(EXTRAPOLATION_MS) as f32 / 1000.0, if beyond > EXTRAPOLATION_MS { 0.0 } else { 1.0 });
    }
    if beyond >= HOLD_MS + RETURN_MS {
        return (0.0, 0.0);
    }
    // Les 4 premiers cm à la vitesse mesurée. Sur les 2 cm de course qui suivent,
    // la vitesse décroît linéairement jusqu'à zéro : encore 1 cm au plus.
    let t = beyond as f32 / 1000.0;
    let speed = ground_speed(velocity);
    let (elapsed, rate) = if t * speed <= FREE_M {
        (t, 1.0)
    } else {
        let k = ((t * speed - FREE_M) / BRAKE_M).min(1.0);
        ((FREE_M + BRAKE_M * k * (1.0 - 0.5 * k)) / speed, 1.0 - k)
    };
    // Retour progressif au point reçu, pente nulle aux deux bouts du fondu.
    let u = beyond.saturating_sub(HOLD_MS) as f32 / RETURN_MS as f32;
    let fade = 1.0 - u * u * (3.0 - 2.0 * u);
    let slope = -6.0 * u * (1.0 - u) * 1000.0 / RETURN_MS as f32;
    (elapsed * fade, rate * fade + elapsed * slope)
}

/// La pente du chemin affiché, extrapolation comprise. La vitesse d'une pose, elle, est celle que son joueur demande.
/// `None` : rien de sûr (une seule pose, un bond).
pub fn pace(poses: &[Pose], time_ms: u64) -> Option<Pace> {
    pace_within(poses, time_ms, PACE_MAX)
}

/// La même, `max` la plus grande vitesse au sol qui n'est pas un bond (plus grande en parachute).
pub fn pace_within(poses: &[Pose], time_ms: u64, max: f32) -> Option<Pace> {
    let i = poses.windows(2).position(|w| time_ms <= w[1].time_ms).unwrap_or(poses.len().checked_sub(2)?);
    let (a, b) = (&poses[i], &poses[i + 1]);
    if a.dead && !b.dead || leaps(a, b) {
        return None;
    }
    let ms = b.time_ms.saturating_sub(a.time_ms);
    let beyond = time_ms.saturating_sub(b.time_ms);
    if ms == 0 || beyond > EXTRAPOLATION_MS {
        return Some(Pace { velocity: [0.0; 3], turn: 0.0 });
    }
    if let Some(bend) = turn::sample(a, b, time_ms) {
        return Some(bend.pace);
    }
    let v = if let Some(flight) = jump::sample(a, b, time_ms) {
        flight.velocity
    } else {
        [0, 1, 2].map(|i| (b.position[i] - a.position[i]) * 1000.0 / ms as f32)
    };
    let rate = if beyond == 0 { 1.0 } else { coast(b, beyond, v).1 };
    (ground_speed(v) <= max).then(|| {
        // Hors de l'arc, la cible du coureur garde son dernier cap. Une rotation
        // prolongée après un pivot la faisait dépasser ce cap à chaque pas du rail.
        let held = beyond > 0 && a.flags == 0 && b.flags == 0 && !a.dead && !b.dead
            && (matches!(a.gait, Gait::Run | Gait::Sprint) || matches!(b.gait, Gait::Run | Gait::Sprint));
        let turn = if held { 0.0 } else { angle_to(a.heading, b.heading) * 1000.0 / ms as f32 * rate.max(0.0) };
        Pace { velocity: v.map(|s| s * rate), turn }
    })
}

/// À pied, plus vite entre deux poses, au sol ou en hauteur, c'est un bond.
pub const PACE_MAX: f32 = 15.0;
/// Même en chute libre ou renversé par une voiture, un corps ne va pas plus vite.
const LEAP: f32 = 80.0;

fn lerp(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}

/// Par le plus court autour du cercle.
fn lerp_angle(a: f32, b: f32, k: f32) -> f32 {
    let turn = std::f32::consts::TAU;
    let mut d = (b - a) % turn;
    if d > std::f32::consts::PI {
        d -= turn;
    } else if d < -std::f32::consts::PI {
        d += turn;
    }
    a + d * k
}

/// Le point atteint après `lead_s` à la vitesse `v` en tournant à `turn` rad/s (sens trigonométrique). Au-delà d'un
/// quart de tour, la visée se raccourcit : le point reste sur la courbe.
pub(super) fn lead_point(p: [f32; 3], v: [f32; 3], turn: f32, lead_s: f32) -> [f32; 3] {
    let lead = if (turn * lead_s).abs() > FRAC_PI_2 { FRAC_PI_2 / turn.abs() } else { lead_s };
    let a = turn * lead;
    let (s, c) = if a.abs() < 1e-3 { (lead, 0.0) } else { (lead * a.sin() / a, lead * (1.0 - a.cos()) / a) };
    [p[0] + s * v[0] - c * v[1], p[1] + c * v[0] + s * v[1], p[2]]
}

/// L'écart au-delà duquel elle est replacée, à cette vitesse.
pub fn teleport_distance(speed: f32) -> f32 {
    TELEPORT_DISTANCE.max(speed * f32::from_bits(TELEPORT_SECONDS.load(Relaxed)))
}

/// Retard le long de sa course (négatif : en avance), vers la vitesse d'animation à donner.
pub fn move_rate(current: [f32; 3], wanted: &Pose) -> f32 {
    let speed = ground_speed(wanted.velocity);
    if speed < 0.3 {
        return 1.0;
    }
    let lag = ((wanted.position[0] - current[0]) * wanted.velocity[0] + (wanted.position[1] - current[1]) * wanted.velocity[1]) / speed;
    (1.0 + lag * RATE_PER_M).clamp(RATE_MIN, RATE_MAX)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    /// Position, cap.
    Place([f32; 3], f32),
    /// Point, intensité de la tâche.
    GoTo([f32; 3], f32),
    /// Cap.
    Stop(f32),
    /// À l'arrêt déjà, un cap qui a changé.
    Turn(f32),
    /// À l'arrêt : un petit pas vers sa pose (monde, x et y), sans animation.
    Slide([f32; 2]),
    None,
}

/// À l'arrêt, un nouveau cap dès TURN_STEP (10°) d'écart, TURN_EVERY_MS au plus vite ; sous ce seuil, le dernier cap est
/// redonné une fois la pose posée (TURN_SETTLE_MS, TURN_SETTLE).
const TURN_STEP: f32 = 0.175;
const TURN_EVERY_MS: u64 = 300;
const TURN_SETTLE: f32 = 0.05;
const TURN_SETTLE_MS: u64 = 600;

pub fn angle_gap(a: f32, b: f32) -> f32 {
    angle_to(a, b).abs()
}

#[derive(Debug, Default)]
pub struct Driver {
    /// Sa marche est tenue (`gait`) : le but de sa tâche se déplace, elle n'est presque jamais redonnée.
    pub smooth: bool,
    /// Le but de sa marche tenue, à donner à la tâche en cours ; cette tâche n'est plus là.
    goal: Option<[f32; 3]>,
    lost: bool,
    /// Point, allure et heure de la dernière tâche.
    task: Option<([f32; 3], Gait, u64)>,
    stopped: bool,
    stopped_ms: u64,
    /// Le début du freinage ou du pivot en cours ; celui de son dernier départ.
    brake: Option<u64>,
    started_ms: u64,
    /// Le dernier cap donné à l'arrêt, et quand.
    turned: Option<(f32, u64)>,
    catching_up: bool,
    /// La dernière remise en place pour la hauteur, et l'attente avant la suivante.
    lift: Option<(u64, u64)>,
    /// La direction de la vitesse et l'heure de la pose où elle a été vue ; la vitesse de virage lissée (rad/s).
    seen: Option<(f32, u64)>,
    turn: f32,
}

/// Un point loin devant elle, au cap `heading`.
fn ahead(from: [f32; 3], heading: f32) -> [f32; 3] {
    [from[0] - heading.sin() * GOAL_M, from[1] + heading.cos() * GOAL_M, from[2]]
}

impl Driver {
    /// Le rail s'immobilise à la fin de la prédiction. Éteindre la course
    /// de la copie arrivée, sans déduire un arrêt de son joueur.
    pub(super) fn foot_target(&self, current: [f32; 3], wanted: &Pose, latest_ms: u64) -> Pose {
        const FADE_MS: u64 = 150;
        let age = wanted.time_ms.saturating_sub(latest_ms);
        if age <= EXTRAPOLATION_MS || wanted.dead || wanted.flags != 0
            || !matches!(wanted.gait, Gait::Run | Gait::Sprint) || wanted.velocity[2].abs() > 1.5
        {
            return *wanted;
        }
        // Garder une marge de reprise quand elle freine déjà. Une petite
        // oscillation de distance ne doit pas relancer la marche à chaque image.
        let reach = if self.stopped || self.braking() { ARRIVAL_DISTANCE } else { 0.75 * ARRIVAL_DISTANCE };
        let gap = flat_distance(current, wanted.position);
        if gap >= reach {
            return *wanted;
        }
        let ease = |k: f32| k * k * (3.0 - 2.0 * k);
        let elapsed = (age - EXTRAPOLATION_MS).min(FADE_MS);
        let near = ((reach - gap) / (0.25 * ARRIVAL_DISTANCE)).min(1.0);
        let scale = 1.0 - ease(elapsed as f32 / FADE_MS as f32) * ease(near);
        let [x, y, z] = wanted.velocity;
        let velocity = [x * scale, y * scale, z];
        let gait = if elapsed == FADE_MS && ground_speed(velocity) < STANDING { Gait::Still } else { wanted.gait };
        Pose { velocity, gait, ..*wanted }
    }

    /// Comme si elle venait d'arriver : la prochaine décision redonne un arrêt ou une marche.
    pub fn wake(&mut self) {
        (self.task, self.stopped) = (None, false);
    }

    /// La tâche de marche a été remplacée (un saut, une escalade, la visée) : la prochaine décision en redonne une.
    pub fn forget_task(&mut self) {
        self.task = None;
    }

    /// Le but à donner à la tâche en cours ; `None` : à l'arrêt, ou la marche n'est pas tenue.
    pub fn goal(&self) -> Option<[f32; 3]> {
        self.goal.filter(|_| self.smooth && !self.stopped)
    }

    /// Elle freine ou pivote sur place : l'allure zéro, vers le cap de sa pose.
    pub fn braking(&self) -> bool {
        self.smooth && self.brake.is_some()
    }

    /// Elle vient de partir.
    pub fn starting(&self, now_ms: u64) -> bool {
        now_ms < self.started_ms + START_MS
    }

    /// La marche tenue : le but devant elle, vers la pose prolongée. La vitesse d'une pose est celle que son joueur demande
    /// (`recorder::player_pose`) : sa direction est déjà celle où il tourne, rien à deviner.
    fn stroll(&mut self, current: [f32; 3], wanted: &Pose, speed: f32, now_ms: u64) -> Command {
        let lead = if speed < STANDING { 0.0 } else { STEER_S.max(STEER_M / speed) };
        let near = lead_point(wanted.position, wanted.velocity, 0.0, lead);
        let d = [near[0] - current[0], near[1] - current[1]];
        let length = d[0].hypot(d[1]).max(0.01);
        let goal = [current[0] + d[0] / length * GOAL_M, current[1] + d[1] / length * GOAL_M, wanted.position[2]];
        self.goal = Some(goal);
        let gait = if wanted.gait == Gait::Still { Gait::Walk } else { wanted.gait };
        match self.task {
            Some((_, _, since)) if !self.lost || now_ms.saturating_sub(since) < LOST_MS => Command::None,
            _ => {
                (self.task, self.lost) = (Some((goal, gait, now_ms)), false);
                Command::GoTo(goal, gait.task_intensity())
            }
        }
    }

    /// La tâche de marche tenue est-elle toujours là ? Non : le jeu l'a finie ou remplacée.
    pub fn has_task(&mut self, there: bool) {
        self.lost = !there;
    }

    /// La vitesse de virage de la pose, lissée sur TURN_SMOOTH_MS ; remise à zéro sous 1 m/s ou si l'heure recule.
    fn watch_turn(&mut self, wanted: &Pose, speed: f32) {
        if speed < 1.0 {
            (self.seen, self.turn) = (None, 0.0);
            return;
        }
        let angle = wanted.velocity[1].atan2(wanted.velocity[0]);
        if let Some((before, at)) = self.seen {
            if wanted.time_ms == at {
                return;
            }
            if wanted.time_ms > at {
                let d = (angle - before + PI).rem_euclid(TAU) - PI;
                let dt = (wanted.time_ms - at) as f32;
                self.turn += (d / (dt / 1000.0) - self.turn) * (dt / TURN_SMOOTH_MS).min(1.0);
            }
        }
        self.seen = Some((angle, wanted.time_ms));
    }

    /// Trop loin de sa pose, ou pas à sa hauteur : elle ne la rejoindra pas seule, il faut l'y remettre.
    pub fn out_of_reach(&mut self, current: [f32; 3], wanted: &Pose, now_ms: u64) -> bool {
        let gap = flat_distance(current, wanted.position);
        let height = (current[2] - wanted.position[2]).abs();
        let lift = height > HEIGHT_TOLERANCE.max(gap) && self.lift.is_none_or(|(at, wait)| now_ms >= at + wait);
        if lift {
            // Revenue juste après l'attente : rien ne la porte ici, l'attente double.
            let wait = match self.lift {
                Some((at, wait)) if now_ms < at + 2 * wait => (2 * wait).min(LIFT_WAIT_MAX_MS),
                _ => LIFT_WAIT_MS,
            };
            self.lift = Some((now_ms, wait));
        }
        gap > teleport_distance(ground_speed(wanted.velocity)) || lift
    }

    /// `current` : la marionnette dans le jeu ; `wanted` : la pose à montrer ; `now_ms` : l'heure locale.
    pub fn decide(&mut self, current: [f32; 3], wanted: &Pose, now_ms: u64) -> Command {
        let gap = flat_distance(current, wanted.position);
        let speed = ground_speed(wanted.velocity);
        self.watch_turn(wanted, speed);
        if self.out_of_reach(current, wanted, now_ms) {
            // Tenue, sa tâche survit à la remise en place : la redonner la ferait repartir de l'arrêt.
            self.task = self.task.filter(|_| self.smooth);
            self.stopped = false;
            self.catching_up = false;
            return Command::Place(wanted.position, wanted.heading);
        }
        if self.smooth && speed >= STANDING && (self.brake.take().is_some() || self.stopped) {
            self.started_ms = now_ms;
        }
        let arrived = if self.smooth { speed < STANDING && gap < STOP_GAP } else { wanted.gait == Gait::Still && gap < ARRIVAL_DISTANCE };
        if arrived {
            if self.smooth && self.task.is_some() && now_ms < *self.brake.get_or_insert(now_ms) + BRAKE_MS {
                self.goal = Some(ahead(current, wanted.heading));
                return Command::None;
            }
            self.brake = None;
            self.task = None;
            self.goal = None;
            if self.stopped {
                // Tourner sur place se voit aussi.
                let (given, at) = *self.turned.get_or_insert((wanted.heading, now_ms));
                let left = angle_gap(given, wanted.heading);
                let step = left > TURN_STEP && now_ms >= at + TURN_EVERY_MS;
                if step || (left > TURN_SETTLE && now_ms >= at + TURN_SETTLE_MS) {
                    self.turned = Some((wanted.heading, now_ms));
                    if self.smooth {
                        // Le pivot du joueur : une marche à l'allure zéro vers son cap.
                        let goal = ahead(current, wanted.heading);
                        (self.stopped, self.lost, self.brake, self.goal) = (false, false, Some(now_ms), Some(goal));
                        self.task = Some((goal, Gait::Walk, now_ms));
                        return Command::GoTo(goal, Gait::Walk.task_intensity());
                    }
                    return Command::Turn(wanted.heading);
                }
                if self.smooth && gap > SLIDE_FROM_M && now_ms >= self.stopped_ms + SLIDE_AFTER_MS {
                    let k = (SLIDE_STEP_M / gap).min(1.0);
                    return Command::Slide([0, 1].map(|i| current[i] + (wanted.position[i] - current[i]) * k));
                }
                return Command::None;
            }
            self.stopped = true;
            self.stopped_ms = now_ms;
            self.turned = Some((wanted.heading, now_ms));
            return Command::Stop(wanted.heading);
        }
        self.stopped = false;
        if self.smooth {
            return self.stroll(current, wanted, speed, now_ms);
        }
        let target = lead_point(wanted.position, wanted.velocity, self.turn, LEAD_S);
        let mut gait = if wanted.gait == Gait::Still { Gait::Walk } else { wanted.gait };
        if gap > CATCH_UP_DISTANCE {
            self.catching_up = true;
        } else if gap < CAUGHT_UP_DISTANCE {
            self.catching_up = false;
        }
        if self.catching_up {
            gait = gait.faster(match gait {
                Gait::Still | Gait::Walk => Gait::Run,
                Gait::Run | Gait::Sprint => Gait::Sprint,
            });
        }
        // Une nouvelle tâche à chaque changement d'allure marque un petit à-coup entre course et sprint ; régler le ratio de la
        // tâche en cours (`SET_PED_DESIRED_MOVE_BLEND_RATIO`) l'évitait, mais cassait l'accroupi : à revoir.
        let retask = match self.task {
            None => true,
            Some((point, g, since)) => {
                flat_distance(point, target) > RETASK_DISTANCE.max(speed * 0.5)
                    || g != gait
                    || now_ms.saturating_sub(since) >= RETASK_MS
            }
        };
        if !retask {
            return Command::None;
        }
        self.task = Some((target, gait, now_ms));
        Command::GoTo(target, gait.task_intensity())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(time_ms: u64, x: f32, vx: f32, gait: Gait) -> Pose {
        Pose { time_ms, position: [x, 0.0, 0.0], heading: 0.0, velocity: [vx, 0.0, 0.0], gait, flags: 0, dead: false }
    }

    fn close(a: [f32; 3], b: [f32; 3]) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-3)
    }

    #[test]
    fn death_waits_for_the_dated_pose_as_the_player_moves() {
        let moving = pose(100, 0.0, 5.0, Gait::Run);
        let fallen = Pose { dead: true, ..pose(200, 0.5, 0.0, Gait::Still) };
        let before = interpolate(&[moving, fallen], 180).unwrap();
        assert!(!before.dead);
        assert!(close(before.position, [0.4, 0.0, 0.0]));
        assert!(interpolate(&[moving, fallen], 200).unwrap().dead);
    }

    #[test]
    fn respawn_changes_scene_at_its_own_time_even_when_nearby() {
        let fallen = Pose { dead: true, ..pose(100, 0.0, 0.0, Gait::Still) };
        for x in [0.8, 200.0] {
            let back = pose(200, x, 2.0, Gait::Walk);
            let poses = [fallen, back];
            for ms in [101, 150, 199] {
                let before = interpolate(&poses, ms).unwrap();
                assert!(before.dead);
                assert_eq!(before.position, fallen.position);
                assert_eq!(before.time_ms, ms);
            }
            let now = interpolate(&poses, 200).unwrap();
            assert!(!now.dead);
            assert_eq!(now.position, back.position);
            assert!(pace(&poses, 200).is_none());
            assert!(close(interpolate(&poses, 250).unwrap().position, [x + 0.1, 0.0, 0.0]));
        }
    }

    #[test]
    fn turning_on_the_spot_gives_the_new_heading() {
        let mut d = Driver::default();
        let still = |heading: f32| Pose { heading, ..pose(0, 0.0, 0.0, Gait::Still) };
        assert_eq!(d.decide([0.0; 3], &still(0.0), 0), Command::Stop(0.0));
        assert_eq!(d.decide([0.0; 3], &still(0.1), 100), Command::None, "un petit écart attend");
        assert_eq!(d.decide([0.0; 3], &still(0.5), 200), Command::None, "pas plus d'un cap par TURN_EVERY_MS");
        assert_eq!(d.decide([0.0; 3], &still(0.5), 350), Command::Turn(0.5));
        assert_eq!(d.decide([0.0; 3], &still(0.5), 800), Command::None, "le même cap : rien");
        // Posé à un petit écart du dernier cap donné : redonné une fois, à TURN_SETTLE_MS.
        assert_eq!(d.decide([0.0; 3], &still(0.6), 900), Command::None);
        assert_eq!(d.decide([0.0; 3], &still(0.6), 960), Command::Turn(0.6));
        // Par le plus court autour du cercle.
        assert!(angle_gap(0.1, -0.1) < 0.21 && angle_gap(3.1, -3.1) < 0.1);
    }

    #[test]
    fn the_lead_point_follows_the_turn() {
        // Tout droit : la vitesse × le temps.
        assert!(close(lead_point([1.0, 2.0, 3.0], [6.0, 0.0, 0.0], 0.0, 1.0), [7.0, 2.0, 3.0]));
        // Un quart de tour vers la gauche sur un cercle de rayon 4 (6 m/s, 1,5 rad/s) : le point reste sur le cercle.
        let r = 4.0;
        let p = lead_point([0.0, 0.0, 0.0], [6.0, 0.0, 0.0], 6.0 / r, FRAC_PI_2 * r / 6.0);
        assert!(close(p, [r, r, 0.0]));
        // Un demi-tour demandé : la visée s'arrête au quart, toujours sur le cercle.
        assert!(close(lead_point([0.0; 3], [6.0, 0.0, 0.0], 6.0 / r, 2.0 * FRAC_PI_2 * r / 6.0), [r, r, 0.0]));
        // Vers la droite, le symétrique.
        assert!(close(lead_point([0.0; 3], [6.0, 0.0, 0.0], -6.0 / r, FRAC_PI_2 * r / 6.0), [r, -r, 0.0]));
    }

    #[test]
    fn the_turn_is_read_from_the_poses() {
        let mut d = Driver::default();
        // Une pose qui tourne à 1 rad/s, vue toutes les 50 ms : la vitesse de virage approche 1.
        for k in 0..40u64 {
            let a = k as f32 * 0.05;
            let p = Pose { velocity: [6.0 * a.cos(), 6.0 * a.sin(), 0.0], ..pose(k * 50, 0.0, 0.0, Gait::Sprint) };
            d.watch_turn(&p, 6.0);
        }
        assert!((d.turn - 1.0).abs() < 0.01, "{}", d.turn);
        // À l'arrêt, oubliée.
        d.watch_turn(&pose(2000, 0.0, 0.0, Gait::Still), 0.0);
        assert_eq!(d.turn, 0.0);
    }

    #[test]
    fn a_stopped_player_stays_where_he_stopped() {
        let at = |time_ms, x, gait| Pose { time_ms, position: [x, 0.0, 0.0], heading: 0.0, velocity: [0.0; 3], gait, flags: 0, dead: false };
        let poses = [at(1000, 0.0, Gait::Still), at(1050, 0.02, Gait::Still)];
        assert!(interpolate(&poses, 1100).unwrap().position[0] > 0.03, "il finit peut-être de glisser");
        assert_eq!(interpolate(&poses, 1200).unwrap().position[0], 0.02);
        assert_eq!(pace(&poses, 1200), Some(Pace { velocity: [0.0; 3], turn: 0.0 }));
        assert_eq!(pace(&poses, 9000), Some(Pace { velocity: [0.0; 3], turn: 0.0 }), "le rail la tient encore");
        assert_eq!(pace(&poses[..1], 1200), None);
    }

    #[test]
    fn sprint_silence_424_brakes_the_copy_without_inventing_the_missing_stop() {
        // Deux dernières positions reçues du sprint 424. La dernière arrive
        // à 22 841 ms. Même avec 500 ms de retard, le rail est déjà immobile.
        let poses = [
            Pose { time_ms: 21_711, position: [0.31, 107.82, 30.0], velocity: [-6.8, -1.5, 0.0], heading: 1.7841156, gait: Gait::Sprint, flags: 0, dead: false },
            Pose { time_ms: 21_744, position: [0.08, 107.77, 30.0], velocity: [-6.8, -1.7, 0.0], heading: 1.8129736, gait: Gait::Sprint, flags: 0, dead: false },
        ];
        let last = poses[1];
        let end = interpolate(&poses, last.time_ms + EXTRAPOLATION_MS).unwrap();
        let mut d = Driver { smooth: true, ..Driver::default() };
        assert!(matches!(d.decide(end.position, &end, 1000), Command::GoTo(..)));
        for ms in [22_341, 23_044] {
            let target = interpolate(&poses, ms).unwrap();
            assert_eq!(pace(&poses, ms).unwrap().velocity, [0.0; 3]);
            assert_eq!((target.position, target.heading), (end.position, end.heading));
            let foot = d.foot_target(end.position, &target, last.time_ms);
            assert_eq!(foot, Pose { velocity: [0.0; 3], gait: Gait::Still, ..target });
            assert_eq!((target.gait, target.velocity), (Gait::Sprint, last.velocity));
            assert_eq!(d.decide(end.position, &foot, ms), Command::None);
            assert!(d.braking());
        }
        let resumed = Pose { time_ms: 23_060, ..end };
        let foot = d.foot_target(end.position, &resumed, resumed.time_ms);
        assert_eq!(foot, resumed);
        assert_eq!(d.decide(end.position, &foot, 23_060), Command::None);
        assert!(!d.braking());
        assert!(d.starting(23_060));
    }

    #[test]
    fn sprint_silence_slows_only_after_the_prediction_limit() {
        let d = Driver::default();
        for gait in [Gait::Run, Gait::Sprint] {
            let last = pose(1000, 0.0, 7.0, gait);
            let mut speed = 7.0;
            for elapsed in 0..=400 {
                let target = interpolate(&[last], last.time_ms + elapsed).unwrap();
                let foot = d.foot_target(target.position, &target, last.time_ms);
                assert_eq!((foot.position, foot.time_ms, foot.heading), (target.position, target.time_ms, target.heading));
                if elapsed <= EXTRAPOLATION_MS {
                    assert_eq!(foot, target);
                }
                let next = ground_speed(foot.velocity);
                assert!((0.0..=speed).contains(&next) && speed - next < 0.08, "{elapsed} ms, {speed} -> {next}");
                speed = next;
            }
            assert_eq!(speed, 0.0);
        }
    }

    #[test]
    fn sprint_silence_does_not_toggle_at_the_edge_of_catchup() {
        let run = pose(3000, 0.0, 7.0, Gait::Sprint);
        let stop = pose(3000, 0.0, 0.0, Gait::Still);
        for smooth in [true, false] {
            for start in [run, stop] {
                // Même cible figée. La distance mesurée varie d'un centimètre
                // entre deux images, tout autour des deux seuils.
                for mm in 200..=520 {
                    let mut d = Driver { smooth, ..Driver::default() };
                    d.decide(start.position, &start, 1000);
                    let mut idle = d.braking() || d.stopped;
                    let mut changes = 0;
                    for i in 1..=24 {
                        let gap = (mm as f32 + if i % 2 == 0 { 5.0 } else { -5.0 }) / 1000.0;
                        let current = [gap, 0.0, 0.0];
                        let target = d.foot_target(current, &run, 1000);
                        d.decide(current, &target, 1000 + i * 16);
                        let next = d.braking() || d.stopped;
                        changes += usize::from(next != idle);
                        idle = next;
                    }
                    assert!(changes <= 1, "{mm} mm, marche tenue {smooth}, départ {:?}, {changes} changements", start.gait);
                }
            }
        }
    }

    #[test]
    fn sprint_silence_preserves_catchup_actions_and_other_gaits() {
        let d = Driver::default();
        let run = pose(3000, 0.0, 7.0, Gait::Sprint);
        for gap in [ARRIVAL_DISTANCE, 2.5, 6.0] {
            assert_eq!(d.foot_target([gap, 0.0, 0.0], &run, 1000), run);
        }
        for p in [
            Pose { dead: true, ..run },
            Pose { gait: Gait::Still, ..run },
            Pose { gait: Gait::Walk, ..run },
            Pose { velocity: [7.0, 0.0, 4.0], ..run },
        ] {
            assert_eq!(d.foot_target(p.position, &p, 1000), p);
        }
        for bit in 0..8 {
            let action = Pose { flags: 1 << bit, ..run };
            assert_eq!(d.foot_target(action.position, &action, 1000), action);
        }
        assert_eq!(d.foot_target(run.position, &run, 3050), run);
    }

    #[test]
    fn a_sprint_stop_after_a_lost_pose_has_no_snap() {
        let poses = [pose(1000, 0.0, 8.0, Gait::Sprint), pose(1050, 0.4, 0.0, Gait::Still)];
        let x = |dt| interpolate(&poses, 1050 + dt).unwrap().position[0];
        let step = (0..250).map(|dt| (x(dt + 1) - x(dt)).abs()).fold(0.0, f32::max);
        assert!(step <= 0.0081, "plus vite que le sprint en une milliseconde : {step} m");
        assert!(x(10) > 0.44, "il a lâché le stick, le corps court encore");
        assert!((0..250).all(|dt| (0.4..=0.45001).contains(&x(dt))), "glissement de 5 cm au plus");
        assert!((0..250).all(|dt| x(dt) - x(dt + 1) < 0.001), "retour à moins de 1 m/s");
        assert_eq!(x(250), 0.4);
        for dt in [10, 50, 70, 71, 100, 149, 200] {
            let measured = (x(dt + 1) - x(dt - 1)) * 500.0;
            let predicted = pace(&poses, 1050 + dt).unwrap().velocity[0];
            assert!((measured - predicted).abs() < 0.02, "à {dt} ms : {measured} et {predicted}");
        }
    }

    #[test]
    fn a_braking_ped_keeps_the_measured_slide_then_slows_down() {
        let poses = [pose(1000, 0.0, 1.0, Gait::Walk), pose(1050, 0.05, 0.0, Gait::Still)];
        for (dt, distance, speed) in [(30, 0.03, 1.0), (50, 0.0475, 0.5), (60, 0.05, 0.0), (100, 0.025, -0.9375), (140, 0.0, 0.0)] {
            assert!((interpolate(&poses, 1050 + dt).unwrap().position[0] - 0.05 - distance).abs() < 0.0001);
            assert!((pace(&poses, 1050 + dt).unwrap().velocity[0] - speed).abs() < 0.0001);
        }
    }

    /// Masquer une pose après une demande d'arrêt et la comparer à la prévision, au même instant.
    #[test]
    #[ignore = "mesure hors jeu sur la trace de MACCA_PUPPET_REPLAY"]
    fn stops_on_recorded_run() {
        let trace = super::super::load(&std::env::var("MACCA_PUPPET_REPLAY").unwrap()).unwrap();
        let mut errors = [Vec::new(), Vec::new()];
        for w in trace.windows(3) {
            let (last, next) = (w[1], w[2]);
            let dt = next.time_ms.saturating_sub(last.time_ms);
            if !braking(&last) || !(1..=140).contains(&dt) || w[0].time_ms >= last.time_ms {
                continue;
            }
            let Some(p) = pace(&w[..2], last.time_ms) else { continue };
            if ground_speed(p.velocity) == 0.0 {
                continue;
            }
            let old_s = if dt <= 70 { dt as f32 / 1000.0 } else { 0.0 };
            let old = [0, 1, 2].map(|i| last.position[i] + p.velocity[i] * old_s);
            let now = interpolate(&w[..2], next.time_ms).unwrap().position;
            errors[0].push(flat_distance(old, next.position) * 1000.0);
            errors[1].push(flat_distance(now, next.position) * 1000.0);
        }
        assert!(!errors[0].is_empty(), "aucun arrêt mesurable avec une pose suivante à 140 ms ou moins");
        for (mode, samples) in ["coupure à 70 ms", "freinage"].into_iter().zip(&mut errors) {
            samples.sort_by(f32::total_cmp);
            let n = samples.len();
            let mean = samples.iter().sum::<f32>() / n as f32;
            eprintln!("{mode}, {n} prévisions (mm) : moyenne {mean:.2}, p95 {:.2}, max {:.2}", samples[n * 95 / 100], samples[n - 1]);
        }
    }

    #[test]
    fn a_released_stick_does_not_brake_known_motion() {
        let poses = [pose(1000, 0.0, 8.0, Gait::Sprint), pose(1050, 0.4, 0.0, Gait::Still), pose(1100, 0.8, 0.0, Gait::Still)];
        for ms in 1051..=1100 {
            assert!((interpolate(&poses, ms).unwrap().position[0] - (ms - 1000) as f32 * 0.008).abs() < 0.0001);
            assert_eq!(pace(&poses, ms).unwrap().velocity[0], 8.0);
        }
    }

    #[test]
    fn a_still_gait_does_not_cancel_a_fall_or_a_jump() {
        use macca_sync::flags::{FALL, JUMP};
        for (flag, vz) in [(JUMP, 4.0), (FALL, -4.0)] {
            let mut last = pose(1050, 0.0, 0.0, Gait::Still);
            last.flags = flag;
            last.velocity[2] = vz;
            last.position[2] = vz * 0.05;
            let poses = [pose(1000, 0.0, 0.0, Gait::Still), last];
            assert!(close(interpolate(&poses, 1150).unwrap().position, [0.0, 0.0, vz * 0.15]));
            assert!(close(pace(&poses, 1150).unwrap().velocity, last.velocity));
        }
    }

    #[test]
    fn interpolation_follows_poses_then_extrapolates_and_freezes() {
        let poses = [pose(1000, 0.0, 1.5, Gait::Walk), pose(1040, 0.06, 1.5, Gait::Walk)];
        assert_eq!(interpolate(&[], 1000), None);
        assert_eq!(interpolate(&poses, 900).unwrap().position[0], 0.0);
        assert!((interpolate(&poses, 1020).unwrap().position[0] - 0.03).abs() < 1e-5);
        // prolongée à 1,5 m/s pendant 250 ms au plus, puis figée
        assert!((interpolate(&poses, 1140).unwrap().position[0] - 0.21).abs() < 1e-4);
        assert!((interpolate(&poses, 1290).unwrap().position[0] - 0.435).abs() < 1e-4);
        assert!((interpolate(&poses, 5000).unwrap().position[0] - 0.435).abs() < 1e-4);
    }

    #[test]
    fn a_body_moved_at_once_is_never_carried_beyond() {
        use macca_sync::flags::FALL;
        // Un mort sort de terre : six mètres d'un coup, 55 ms entre deux poses.
        let under = Pose { position: [10.0, 0.0, 144.9], ..pose(1000, 0.0, 0.0, Gait::Still) };
        let street = Pose { position: [10.0, 0.0, 150.9], time_ms: 1055, ..under };
        for (ms, z) in [(1000, 144.9), (1027, 144.9), (1054, 144.9), (1055, 150.9), (1110, 150.9), (2000, 150.9)] {
            assert_eq!(interpolate(&[under, street], ms).unwrap().position[2], z, "à {ms} ms");
        }
        assert!(pace(&[under, street], 1055).is_none());
        // Posé cent mètres plus loin : jamais montré en chemin.
        let away = Pose { position: [110.0, 0.0, 144.9], ..street };
        assert_eq!(interpolate(&[under, away], 1027).unwrap().position[0], 10.0);
        assert_eq!(interpolate(&[under, away], 1200).unwrap().position[0], 110.0);
        // Une chute de 40 m/s n'est pas un bond : elle se prolonge.
        let high = Pose { flags: FALL, velocity: [0.0, 0.0, -40.0], ..under };
        let lower = Pose { position: [10.0, 0.0, 142.7], time_ms: 1055, ..high };
        assert!((interpolate(&[high, lower], 1110).unwrap().position[2] - 140.5).abs() < 0.01);
        // Ni un ascenseur rapide.
        let lifted = Pose { position: [10.0, 0.0, 145.45], time_ms: 1055, ..under };
        assert!((interpolate(&[under, lifted], 1110).unwrap().position[2] - 146.0).abs() < 0.01);
    }

    #[test]
    fn heading_takes_the_short_way_round() {
        let turn = std::f32::consts::TAU;
        let a = Pose { heading: 0.1, ..pose(0, 0.0, 0.0, Gait::Still) };
        let b = Pose { heading: turn - 0.1, time_ms: 100, ..a };
        let middle = interpolate(&[a, b], 50).unwrap().heading;
        assert!(middle.abs() < 1e-4 || (middle - turn).abs() < 1e-4, "{middle}");
    }

    #[test]
    fn a_large_gap_places_the_puppet() {
        let mut d = Driver::default();
        let wanted = pose(0, 10.0, 0.0, Gait::Walk);
        assert_eq!(d.decide([0.0; 3], &wanted, 0), Command::Place([10.0, 0.0, 0.0], 0.0));
        // à 3 m : plus de téléportation, une course pour rattraper
        let mut d = Driver::default();
        assert_eq!(d.decide([0.0; 3], &pose(0, 3.0, 0.0, Gait::Walk), 0), Command::GoTo([3.0, 0.0, 0.0], 2.0));
        // au sprint à 7 m/s, 5 m de retard : pas de téléportation
        let mut d = Driver::default();
        assert!(matches!(d.decide([0.0; 3], &pose(0, 5.0, 7.0, Gait::Sprint), 0), Command::GoTo(..)));
    }

    #[test]
    fn a_copy_left_behind_by_a_gesture_is_out_of_reach() {
        // Née 4,4 m en arrière d'un ennemi qui chargeait : elle est remise à sa place, à l'arrêt comme en courant ; à 3 m, son rail la ramène.
        let mut d = Driver::default();
        assert!(d.out_of_reach([0.0; 3], &pose(0, 4.4, 0.0, Gait::Still), 0));
        assert!(!d.out_of_reach([4.4, 0.0, 0.0], &pose(10, 4.4, 0.0, Gait::Still), 10), "une fois, pas à chaque image");
        assert!(!d.out_of_reach([0.0; 3], &pose(0, 3.0, 0.0, Gait::Still), 0));
        assert!(d.out_of_reach([0.0; 3], &pose(0, 12.0, 6.0, Gait::Run), 0));
    }

    #[test]
    fn height_is_left_to_the_game_within_its_tolerance() {
        let at = |x: f32, z: f32| Pose { position: [x, 0.0, z], ..pose(0, x, 1.5, Gait::Walk) };
        // 1 m plus bas sur une pente, ou 3 m sous un escalier : pas de remise en place
        assert!(matches!(Driver::default().decide([0.0, 0.0, 0.0], &at(1.0, 1.0), 0), Command::GoTo(..)));
        assert!(matches!(Driver::default().decide([0.0, 0.0, 0.0], &at(0.2, 2.9), 0), Command::GoTo(..)));
        // à 3,5 m de haut et 3,6 m au sol (moins de 45°) : toujours la marche, la physique suit
        assert!(matches!(Driver::default().decide([0.0, 0.0, 0.0], &at(3.6, 3.5), 0), Command::GoTo(..)));
        // tombée 8 m sous sa place : remise en place, à sa hauteur à lui
        assert_eq!(Driver::default().decide([0.0, 0.0, -8.0], &at(0.3, 0.0), 0), Command::Place([0.3, 0.0, 0.0], 0.0));
        // l'arrivée se juge au sol : immobile 1 m plus haut, à 0,2 m au sol, elle s'arrête
        let still = Pose { position: [0.2, 0.0, 1.0], ..pose(0, 0.2, 0.0, Gait::Still) };
        assert_eq!(Driver::default().decide([0.0; 3], &still, 0), Command::Stop(0.0));
    }

    #[test]
    fn a_lift_that_keeps_coming_back_waits_longer_each_time() {
        // 3,3 m sous sa pose, rien pour la porter : remise en place, puis elle retombe
        let wanted = |t: u64| Pose { position: [0.0, 0.0, 3.3], ..pose(t, 0.0, 0.0, Gait::Still) };
        let mut d = Driver::default();
        let low = [0.0, 0.0, 0.0];
        assert!(matches!(d.decide(low, &wanted(0), 0), Command::Place(..)));
        // pendant 2 s : au sol d'ici
        assert!(!matches!(d.decide(low, &wanted(500), 500), Command::Place(..)));
        assert!(!matches!(d.decide(low, &wanted(1900), 1900), Command::Place(..)));
        assert!(matches!(d.decide(low, &wanted(2000), 2000), Command::Place(..)));
        // revenue aussitôt : 4 s, puis 8 s
        assert!(!matches!(d.decide(low, &wanted(5900), 5900), Command::Place(..)));
        assert!(matches!(d.decide(low, &wanted(6000), 6000), Command::Place(..)));
        assert!(!matches!(d.decide(low, &wanted(13_900), 13_900), Command::Place(..)));
        assert!(matches!(d.decide(low, &wanted(14_000), 14_000), Command::Place(..)));
        // au plus 30 s
        let mut t = 14_000;
        for _ in 0..6 {
            let (_, wait) = d.lift.unwrap();
            t += wait;
            assert!(matches!(d.decide(low, &wanted(t), t), Command::Place(..)));
        }
        assert_eq!(d.lift.unwrap().1, LIFT_WAIT_MAX_MS);
        // longtemps sans besoin : l'attente repart de 2 s
        t += 10 * LIFT_WAIT_MAX_MS;
        assert!(matches!(d.decide(low, &wanted(t), t), Command::Place(..)));
        assert_eq!(d.lift.unwrap().1, LIFT_WAIT_MS);
        // un écart au sol de plus de 4 m remet toujours en place
        assert!(matches!(d.decide([9.0, 0.0, 3.3], &wanted(t + 10), t + 10), Command::Place(..)));
    }

    #[test]
    fn catching_up_does_not_hesitate() {
        let mut d = Driver::default();
        assert_eq!(d.decide([0.0; 3], &pose(0, 1.2, 0.0, Gait::Walk), 0), Command::GoTo([1.2, 0.0, 0.0], 1.0));
        assert_eq!(d.decide([0.0; 3], &pose(40, 1.6, 0.0, Gait::Walk), 40), Command::GoTo([1.6, 0.0, 0.0], 2.0));
        // revenue à 1,2 m : toujours en course
        assert_eq!(d.decide([0.4, 0.0, 0.0], &pose(80, 1.6, 0.0, Gait::Walk), 80), Command::None);
        // sous 0,5 m : de nouveau la marche
        assert_eq!(d.decide([1.2, 0.0, 0.0], &pose(120, 1.6, 0.0, Gait::Walk), 120), Command::GoTo([1.6, 0.0, 0.0], 1.0));
    }

    #[test]
    fn retasks_are_spaced_at_sprint() {
        let mut d = Driver::default();
        assert!(matches!(d.decide([0.0; 3], &pose(0, 0.3, 7.0, Gait::Sprint), 0), Command::GoTo(..)));
        // 0,28 s plus tard, le point a avancé de 2 m : moins d'une demi-seconde de sa vitesse
        assert_eq!(d.decide([1.9, 0.0, 0.0], &pose(280, 2.3, 7.0, Gait::Sprint), 280), Command::None);
        assert!(matches!(d.decide([3.6, 0.0, 0.0], &pose(520, 4.0, 7.0, Gait::Sprint), 520), Command::GoTo(..)));
    }

    #[test]
    fn move_rate_follows_the_lag() {
        assert_eq!(move_rate([0.0; 3], &pose(0, 2.0, 0.0, Gait::Still)), 1.0);
        assert!((move_rate([0.0; 3], &pose(0, 0.5, 5.0, Gait::Run)) - 1.075).abs() < 1e-5);
        assert_eq!(move_rate([0.0; 3], &pose(0, 9.0, 5.0, Gait::Run)), RATE_MAX);
        // en avance : plus lente
        assert!((move_rate([1.0, 0.0, 0.0], &pose(0, 0.0, 5.0, Gait::Run)) - 0.85).abs() < 1e-5);
    }

    #[test]
    fn the_task_is_not_reissued_every_frame() {
        let mut d = Driver::default();
        let wanted = pose(0, 1.0, 1.5, Gait::Walk);
        assert_eq!(d.decide([0.5, 0.0, 0.0], &wanted, 0), Command::GoTo([2.5, 0.0, 0.0], 1.0));
        // le point bouge peu : rien
        let wanted = pose(40, 1.06, 1.5, Gait::Walk);
        assert_eq!(d.decide([0.6, 0.0, 0.0], &wanted, 40), Command::None);
        // l'allure change : relancée, en course
        let wanted = pose(80, 1.1, 1.5, Gait::Run);
        assert_eq!(d.decide([0.7, 0.0, 0.0], &wanted, 80), Command::GoTo([2.6, 0.0, 0.0], 2.0));
        // le point a avancé de plus de 1,5 m : relancée
        let wanted = pose(600, 2.7, 1.5, Gait::Run);
        assert!(matches!(d.decide([2.0, 0.0, 0.0], &wanted, 600), Command::GoTo(..)));
        // au plus tard 1,5 s après
        let wanted = pose(2200, 2.75, 0.0, Gait::Run);
        assert!(matches!(d.decide([2.2, 0.0, 0.0], &wanted, 2200), Command::GoTo(..)));
    }

    #[test]
    fn a_given_gait_needs_no_new_task() {
        let mut d = Driver { smooth: true, ..Driver::default() };
        // Vers +x : le but à 20 m devant elle.
        let Command::GoTo(goal, 1.0) = d.decide([0.5, 0.0, 0.0], &pose(0, 1.0, 1.5, Gait::Walk), 0) else { panic!("une tâche") };
        assert!(close(goal, [20.5, 0.0, 0.0]), "{goal:?}");
        // Ni l'allure, ni un virage franc ne redonnent la tâche ; son but suit la direction demandée.
        assert_eq!(d.decide([0.7, 0.0, 0.0], &pose(80, 1.1, 1.5, Gait::Run), 80), Command::None);
        assert_eq!(d.decide([5.0, 0.0, 0.0], &pose(900, 5.4, 6.0, Gait::Sprint), 900), Command::None);
        let north = Pose { velocity: [0.0, 6.0, 0.0], ..pose(1800, 8.0, 0.0, Gait::Sprint) };
        assert_eq!(d.decide([8.0, 0.0, 0.0], &north, 1800), Command::None);
        let goal = d.goal().unwrap();
        assert!(goal[1] > 15.0 && goal[0] <= 8.0, "{goal:?}");
        // Perdue : redonnée, pas plus d'une fois par LOST_MS.
        d.has_task(false);
        assert!(matches!(d.decide([8.0, 0.0, 0.0], &north, 1900), Command::GoTo(..)));
        d.has_task(false);
        assert_eq!(d.decide([8.0, 0.0, 0.0], &north, 2000), Command::None);
        assert!(matches!(d.decide([8.0, 0.0, 0.0], &north, 2600), Command::GoTo(..)));
        // Le stick lâché : elle freine, sa tâche gardée ; puis l'arrêt, et plus de but.
        let still = |t: u64| pose(t, 8.1, 0.0, Gait::Still);
        assert_eq!(d.decide([8.0, 0.0, 0.0], &still(3000), 3000), Command::None);
        assert!(d.braking() && d.goal().is_some());
        assert!(matches!(d.decide([8.0, 0.0, 0.0], &still(4200), 4200), Command::Stop(_)));
        assert!(!d.braking() && d.goal().is_none());
    }

    #[test]
    fn a_held_gait_turns_on_the_spot_and_slides_the_rest() {
        let mut d = Driver { smooth: true, ..Driver::default() };
        let still = |t: u64, heading: f32| Pose { heading, ..pose(t, 0.0, 0.0, Gait::Still) };
        assert_eq!(d.decide([0.3, 0.0, 0.0], &still(0, 0.0), 0), Command::Stop(0.0));
        // Le pivot : une marche à l'allure zéro, vers l'ouest.
        let Command::GoTo(goal, _) = d.decide([0.3, 0.0, 0.0], &still(400, FRAC_PI_2), 400) else { panic!("un pivot") };
        assert!(goal[0] < -15.0 && goal[1].abs() < 0.1, "{goal:?}");
        assert!(d.braking());
        assert!(matches!(d.decide([0.3, 0.0, 0.0], &still(1700, FRAC_PI_2), 1700), Command::Stop(_)));
        // L'écart qui reste : un petit pas glissé.
        let Command::Slide(to) = d.decide([0.3, 0.0, 0.0], &still(2500, FRAC_PI_2), 2500) else { panic!("glisser") };
        assert!((to[0] - 0.28).abs() < 1e-4, "{to:?}");
        // Il repart : le départ commence.
        d.decide([0.0, 0.0, 0.0], &pose(2600, 0.0, 2.0, Gait::Walk), 2600);
        assert!(d.starting(2700) && !d.starting(3500));
    }

    #[test]
    fn arriving_still_stops_once_then_nothing() {
        let mut d = Driver::default();
        let wanted = Pose { heading: 1.0, ..pose(0, 0.2, 0.0, Gait::Still) };
        assert_eq!(d.decide([0.0; 3], &wanted, 0), Command::Stop(1.0));
        assert_eq!(d.decide([0.0; 3], &wanted, 40), Command::None);
        // immobile mais à 0,8 m : la rejoindre à la marche ; à 2 m : en courant
        let wanted = pose(80, 0.8, 0.0, Gait::Still);
        assert_eq!(d.decide([0.0; 3], &wanted, 80), Command::GoTo([0.8, 0.0, 0.0], 1.0));
        let mut d = Driver::default();
        assert_eq!(d.decide([0.0; 3], &pose(0, 2.0, 0.0, Gait::Still), 0), Command::GoTo([2.0, 0.0, 0.0], 2.0));
    }

    #[test]
    fn gait_from_speed_and_its_intensity() {
        assert_eq!(Gait::from_speed(0.1), Gait::Still);
        assert_eq!(Gait::from_speed(1.5), Gait::Walk);
        assert_eq!(Gait::from_speed(4.0), Gait::Run);
        assert_eq!(Gait::from_speed(7.0), Gait::Sprint);
        assert_eq!(Gait::Walk.faster(Gait::Run), Gait::Run);
        assert_eq!(Gait::Sprint.faster(Gait::Walk), Gait::Sprint);
        assert_eq!(Gait::Run.task_intensity(), 2.0);
    }
}
