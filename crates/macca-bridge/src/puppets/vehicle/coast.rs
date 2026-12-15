//! Après la fin de la prédiction, mesurer l'élan réel de la copie pendant un court silence.
//! On ne redonne aucune accélération. La prochaine pose utilisable du conducteur a priorité.
use super::{EXTRAPOLATION_MS, Pose};

const LIMIT_MS: u64 = 500;
// À la première image du freinage on peut retenir la position observée, même
// après une image lente. Un long saut d'horloge ne déplace pas le point d'arrêt.
const STOP_LAG_MS: u64 = 100;
const MIN_SPEED: f32 = 40.0;
const TRACK_M: f32 = 3.5;

#[derive(Default)]
pub(super) struct Coast {
    source_ms: Option<u64>,
    anchor: Option<[f32; 3]>,
    ended: bool,
}

#[derive(Debug, PartialEq)]
pub(super) enum Action {
    Free,
    Brake([f32; 3]),
    Normal,
}

impl Coast {
    pub(super) fn stopping(&self) -> bool {
        self.ended && self.anchor.is_some()
    }

    /// `frozen` est la pose figée à 250 ms. Au-delà, sa tangente sert seulement à
    /// contrôler la position observée. Elle ne donne aucune consigne au véhicule.
    pub(super) fn update(&mut self, last: &Pose, frozen: &Pose, position: [f32; 3], velocity: [f32; 3], driven: bool) -> Action {
        let age = frozen.time_ms.saturating_sub(last.time_ms);
        if age <= EXTRAPOLATION_MS || last.controls.is_none() || last.velocity == [0.0; 3] {
            // Une lecture plus ancienne de la même pose ne vaut pas une reprise.
            if let Some(source) = self.source_ms {
                if source == last.time_ms {
                    self.ended = true;
                } else {
                    *self = Self::default();
                }
            }
            return Action::Normal;
        }
        if !self.ended {
            // Les paquets qui arrivent déjà figés ne renouvellent pas les 500 ms.
            let source = *self.source_ms.get_or_insert(last.time_ms);
            let elapsed = frozen.time_ms.saturating_sub(source);
            if elapsed <= LIMIT_MS + STOP_LAG_MS && let Some(expected) = on_track(last, frozen, position, age) {
                if driven && elapsed <= LIMIT_MS && plausible(last, velocity, expected) {
                    self.anchor = Some(position);
                    return Action::Free;
                }
                // À 300 km/h, le point de l'image précédente peut être 8 m derrière.
                // Mesurer une dernière fois au début du freinage, puis fixer ce point.
                if self.anchor.is_some() {
                    self.anchor = Some(position);
                }
            }
            self.ended = true;
        }
        self.anchor.map_or(Action::Normal, Action::Brake)
    }
}

fn plausible(last: &Pose, v: [f32; 3], expected: [f32; 2]) -> bool {
    let Some(c) = last.controls else { return false };
    let [x, y, z] = last.velocity;
    let speed = x.hypot(y);
    if c.brake > 0.05 || c.handbrake > 0.05 || c.throttle < 0.0
        || !(MIN_SPEED..=100.0).contains(&speed) || z.abs() > 4.0 || !(-4.0..=4.0).contains(&v[2])
    {
        return false;
    }
    let (sin, cos) = last.rotation[2].sin_cos();
    y * cos - x * sin > 0.0 && (v[0] - expected[0]).hypot(v[1] - expected[1]) <= 0.15 * speed
}

fn on_track(last: &Pose, frozen: &Pose, p: [f32; 3], age: u64) -> Option<[f32; 2]> {
    let [x, y, z] = last.velocity;
    let (sin, cos) = (frozen.rotation[2] - last.rotation[2]).sin_cos();
    let (dx, dy) = (x * cos - y * sin, x * sin + y * cos);
    let dt = (age - EXTRAPOLATION_MS) as f32 / 1000.0;
    let [a, b, h] = frozen.position;
    ((p[0] - a - dx * dt).hypot(p[1] - b - dy * dt) <= TRACK_M
        && (p[2] - h - z * dt).abs() <= 1.0).then_some([dx, dy])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::puppets::api::Controls;

    fn drive() -> Pose {
        Pose { time_ms: 1000, position: [0.0; 3], velocity: [80.0, 0.0, 0.0], rotation: [0.0, 0.0, -std::f32::consts::FRAC_PI_2],
            controls: Some(Controls { throttle: 1.0, ..Default::default() }), flags: 0 }
    }

    fn frozen(t: u64) -> Pose {
        super::super::interpolate(&[drive()], t).unwrap()
    }

    #[test]
    fn brake_at_the_observed_stop_or_expiry_instead_of_driving_back_one_frame() {
        use super::super::{Order, SETTLE_M, interpolate, order};
        let last = Pose { velocity: [300.0 / 3.6, 0.0, 0.0], ..drive() };
        let at = |age| [last.velocity[0] * age as f32 / 1000.0, 0.0, 0.0];
        let point = |age| interpolate(&[last], last.time_ms + age).unwrap();
        for (age, step, speed) in [(500, 100, last.velocity), (500, 50, last.velocity), (350, 50, [0.0; 3])] {
            let mut c = Coast::default();
            assert_eq!(c.update(&last, &point(age), at(age), last.velocity, true), Action::Free);
            let now = at(age + step);
            let frozen = point(age + step);
            let Action::Brake(position) = c.update(&last, &frozen, now, speed, true) else { panic!("freinage attendu") };
            let gap = (position[0] - now[0]).abs();
            let command = order(now, &Pose { position, ..frozen });
            eprintln!("sortie à {age} + {step} ms, écart {gap:.3} m, {command:?}");
            assert!(gap < SETTLE_M && matches!(command, Order::Drive(..)));
            for t in [700, 1000, 5000, 60000] {
                assert_eq!(c.update(&last, &point(t), at(t), last.velocity, true), Action::Brake(position));
            }
        }
    }

    #[test]
    fn reverse_motion_with_released_pedals_and_nonfinite_speeds_are_ineligible() {
        let last = Pose { controls: Some(Controls::default()), rotation: [0.0, 0.0, std::f32::consts::FRAC_PI_2], ..drive() };
        let at = [24.0, 0.0, 0.0];
        let p = super::super::interpolate(&[last], 1300).unwrap();
        assert_eq!(Coast::default().update(&last, &p, at, last.velocity, true), Action::Normal);
        assert_eq!(Coast::default().update(&drive(), &frozen(1300), at, [80.0, 0.0, f32::NAN], true), Action::Normal);
    }

    #[test]
    fn a_clock_rewind_or_a_long_pause_does_not_renew_the_coast() {
        let last = drive();
        let anchor = [24.0, 0.0, 0.0];
        for rewind in [false, true] {
            let mut c = Coast::default();
            assert_eq!(c.update(&last, &frozen(1300), anchor, last.velocity, true), Action::Free);
            if rewind {
                assert_eq!(c.update(&last, &frozen(1200), anchor, last.velocity, true), Action::Normal);
                assert_eq!(c.update(&last, &frozen(1300), anchor, last.velocity, true), Action::Brake(anchor));
            }
            // Même une mesure exactement sur la tangente ne déplace plus le point après une pause.
            assert_eq!(c.update(&last, &frozen(7000), [480.0, 0.0, 0.0], last.velocity, true), Action::Brake(anchor));
        }
    }

    #[test]
    fn a_collision_or_lost_driver_ends_the_coast_until_a_fresh_packet() {
        let last = drive();
        for (speed, driver) in [([0.0; 3], true), ([0.0, 80.0, 0.0], true), (last.velocity, false)] {
            let mut c = Coast::default();
            let anchor = [24.0, 0.0, 0.0];
            assert_eq!(c.update(&last, &frozen(1300), anchor, last.velocity, true), Action::Free);
            assert_eq!(c.update(&last, &frozen(1320), anchor, speed, driver), Action::Brake(anchor));
            assert!(c.stopping());
            assert_eq!(c.update(&last, &frozen(1340), [27.2, 0.0, 0.0], last.velocity, true), Action::Brake(anchor));
            assert_eq!(c.update(&last, &frozen(1100), anchor, last.velocity, true), Action::Normal);
            assert_eq!(c.update(&last, &frozen(1300), anchor, last.velocity, true), Action::Brake(anchor));
            let fresh = Pose { time_ms: 1500, ..last };
            assert_eq!(c.update(&fresh, &fresh, anchor, last.velocity, true), Action::Normal);
            assert!(!c.stopping());
            let p = super::super::interpolate(&[fresh], 1800).unwrap();
            assert_eq!(c.update(&fresh, &p, anchor, last.velocity, true), Action::Free);
        }
    }

    #[test]
    fn never_extend_a_brake_a_jump_a_stationary_car_or_an_unconfirmed_movement() {
        let last = drive();
        let at = [24.0, 0.0, 0.0];
        for controls in [None, Some(Controls { brake: 1.0, ..Default::default() }), Some(Controls { handbrake: 1.0, ..Default::default() })] {
            assert_eq!(Coast::default().update(&Pose { controls, ..last }, &frozen(1300), at, last.velocity, true), Action::Normal);
        }
        for (position, velocity) in [(at, [0.0; 3]), (at, [80.0, 0.0, 8.0]), ([24.0, 10.0, 0.0], last.velocity)] {
            assert_eq!(Coast::default().update(&last, &frozen(1300), position, velocity, true), Action::Normal);
        }
        let mut c = Coast::default();
        let end = [40.0, 0.0, 0.0];
        assert_eq!(c.update(&last, &frozen(1500), end, last.velocity, true), Action::Free);
        assert_eq!(c.update(&last, &frozen(1501), end, last.velocity, true), Action::Brake(end));
        assert_eq!(c.update(&last, &frozen(7000), end, last.velocity, true), Action::Brake(end));
    }
}
