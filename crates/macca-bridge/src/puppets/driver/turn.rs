//! Le chemin du coureur dans un virage régulier.

use super::{EXTRAPOLATION_MS, Gait, Pace, Pose, angle_to, ground_speed};

/// Après ce virage sans nouvelle pose, continuer sur la tangente.
const TURN_LIMIT: f32 = 0.45;
const MIN_ALIGNMENT: f32 = 0.95;
/// Après une rafale de pertes, vérifier les deux tangentes et limiter la prédiction
/// du virage à 100 ms. Entre les deux poses reçues, l'arc reste entier.
const REGULAR_MS: u64 = 120;
const GAP_TURN_S: f32 = 0.1;

#[cfg(test)]
mod replay;

pub(super) struct Sample {
    pub position: [f32; 3],
    pub heading: f32,
    pub pace: Pace,
}

/// Même arc pour le cap, la position et la pente demandée au rail. Les vitesses
/// des poses sont les demandes du joueur, elles servent seulement à vérifier l'allure.
pub(super) fn sample(a: &Pose, b: &Pose, time_ms: u64) -> Option<Sample> {
    if a.gait != b.gait || !matches!(a.gait, Gait::Run | Gait::Sprint)
        || a.dead || b.dead || a.flags != 0 || b.flags != 0
    {
        return None;
    }
    let span = b.time_ms.saturating_sub(a.time_ms);
    if !(16..=EXTRAPOLATION_MS).contains(&span) || time_ms < a.time_ms {
        return None;
    }
    let seconds = span as f32 / 1000.0;
    let angle = angle_to(a.heading, b.heading);
    let yaw = angle / seconds;
    if !(0.15..=3.0).contains(&yaw.abs()) {
        return None;
    }
    let chord = [0, 1, 2].map(|i| (b.position[i] - a.position[i]) / seconds);
    let speed = ground_speed(chord);
    let (before, after) = (ground_speed(a.velocity), ground_speed(b.velocity));
    let aligned = |v: [f32; 3], length: f32| {
        chord[0] * v[0] + chord[1] * v[1] >= MIN_ALIGNMENT * speed * length && v[2].abs() <= 1.5
    };
    if ![before, after, speed].iter().all(|v| (3.0..=9.0).contains(v))
        || (before - after).abs() > 0.5 || (after - speed).abs() > 1.5 || chord[2].abs() > 1.5
        || !aligned(a.velocity, before) || !aligned(b.velocity, after)
    {
        return None;
    }
    let half = angle * 0.5;
    let (s, c) = (a.heading + half).sin_cos();
    if !aligned([-s, c, 0.0], 1.0) {
        return None;
    }

    // La corde suit le cap à mi-chemin. Pour obtenir la tangente en b, la
    // tourner du demi-angle et corriger le rapport corde/arc, sin(half)/half.
    let k = half / half.tan();
    let x = k * chord[0] - half * chord[1];
    let y = k * chord[1] + half * chord[0];
    let mut limit = TURN_LIMIT / yaw.abs();
    if span > REGULAR_MS {
        // Les demandes doivent confirmer les deux tangentes. Borner la pente
        // latérale à 15 % du virage observé évite d'inventer une courbe sur
        // un changement de cap à mouvement droit ou sur un départ en pivot.
        let agrees = |v: [f32; 3], x: f32, y: f32| {
            let along = x * v[0] + y * v[1];
            let across = x * v[1] - y * v[0];
            along > 0.0 && across.abs() <= 0.15 * angle.abs() * along
        };
        if !agrees(a.velocity, k * chord[0] + half * chord[1], k * chord[1] - half * chord[0])
            || !agrees(b.velocity, x, y)
        {
            return None;
        }
        limit = limit.min(GAP_TURN_S);
    }
    let t = if time_ms < b.time_ms {
        -((b.time_ms - time_ms) as f32) / 1000.0
    } else {
        (time_ms - b.time_ms).min(EXTRAPOLATION_MS) as f32 / 1000.0
    };
    let arc = t.min(limit);
    let (s, c) = (arc * yaw).sin_cos();
    let (vx, vy) = (c * x - s * y, s * x + c * y);
    let dx = (s * x - (1.0 - c) * y) / yaw + (t - arc) * vx;
    let dy = (s * y + (1.0 - c) * x) / yaw + (t - arc) * vy;
    Some(Sample {
        position: [b.position[0] + dx, b.position[1] + dy, b.position[2] + t * chord[2]],
        heading: b.heading + yaw * arc,
        pace: Pace { velocity: [vx, vy, chord[2]], turn: if t > arc { 0.0 } else { yaw } },
    })
}

#[cfg(test)]
mod tests {
    use super::super::{EXTRAPOLATION_MS, Gait, Pose, angle_to, flat_distance, interpolate, pace};
    use std::f32::consts::TAU;

    // Un sprint à 6 m/s qui passe le nord à 1 s. Le signe choisit le sens du virage.
    fn run(ms: u64, turn: f32) -> Pose {
        let a = (ms as f32 - 1000.0) * turn / 1000.0;
        let (s, c) = a.sin_cos();
        Pose {
            time_ms: ms, position: [6.0 * c / turn, 6.0 * s / turn, 0.0],
            heading: a.rem_euclid(TAU), velocity: [-6.0 * s, 6.0 * c, 0.0],
            gait: Gait::Sprint, flags: 0, dead: false,
        }
    }

    #[test]
    fn a_runner_crosses_north_and_keeps_turning_between_and_after_samples() {
        for turn in [2.0, -2.0] {
            let path = [run(970, turn), run(1030, turn)];
            for ms in [970, 1000, 1030, 1031, 1080, 1180] {
                let reference = run(ms, turn);
                let p = interpolate(&path, ms).unwrap();
                assert!(flat_distance(p.position, reference.position) < 0.0001, "virage {turn} à {ms} ms");
                assert!(angle_to(p.heading, reference.heading).abs() < 1e-5);
                let v = pace(&path, ms).unwrap();
                assert!(flat_distance(v.velocity, reference.velocity) < 0.0001);
                if ms >= 1030 {
                    assert_eq!(p.velocity, path[1].velocity, "la demande du joueur reste inchangée");
                }
            }
        }
    }

    #[test]
    fn burst_loss_keeps_the_arc_across_a_long_gap_then_limits_the_prediction() {
        for yaw in [2.0, -2.0] {
            let path = [run(900, yaw), run(1100, yaw)];
            for ms in [900, 975, 1000, 1099, 1100, 1175, 1200] {
                let p = interpolate(&path, ms).unwrap();
                let expected = run(ms, yaw);
                assert!(flat_distance(p.position, expected.position) < 0.0001, "écart à {ms} ms");
                assert!(angle_to(p.heading, expected.heading).abs() < 1e-5);
                assert!(flat_distance(pace(&path, ms).unwrap().velocity, expected.velocity) < 0.0001);
            }
            let tangent = run(1200, yaw);
            let expected = [0, 1, 2].map(|i| tangent.position[i] + 0.15 * tangent.velocity[i]);
            for ms in [1350, 1450] {
                let p = interpolate(&path, ms).unwrap();
                assert!(flat_distance(p.position, expected) < 0.0001);
                assert!(angle_to(p.heading, tangent.heading).abs() < 1e-5);
                assert_eq!(pace(&path, ms).unwrap().turn, 0.0);
            }
            assert_eq!(pace(&path, 1450).unwrap().velocity, [0.0; 3]);
        }
    }

    #[test]
    fn burst_loss_after_a_pivot_or_stop_keeps_the_rail_on_the_held_heading() {
        let a = run(900, 2.0);
        let b = run(1100, 2.0);
        let pivot = Pose { heading: a.heading + TAU / 2.0, velocity: a.velocity.map(|s| -s), ..b };
        let stop = Pose { gait: Gait::Still, velocity: [0.0; 3], ..pivot };
        for target in [pivot, stop] {
            let pair = [a, target];
            assert!((pace(&pair, 1050).unwrap().turn.abs() - TAU / 0.4).abs() < 1e-4);
            for ms in [1101, 1110, 1150, 1200, 1350, 1400] {
                let p = interpolate(&pair, ms).unwrap();
                let q = interpolate(&pair, ms + 1).unwrap();
                assert_eq!(p.heading, target.heading);
                assert_eq!(pace(&pair, ms).unwrap().turn, angle_to(p.heading, q.heading) * 1000.0);
            }
        }
        let jumping = Pose { flags: macca_sync::flags::JUMP, ..pivot };
        assert_eq!(pace(&[a, jumping], 1101), pace(&[a, jumping], 1100));
        let walking = [a, pivot].map(|p| Pose { gait: Gait::Walk, ..p });
        assert_eq!(pace(&walking, 1101), pace(&walking, 1100));
    }

    #[test]
    fn burst_loss_rejects_a_pivot_a_stop_and_conflicting_tangents() {
        let a = run(900, 2.0);
        let b = run(1100, 2.0);
        let pivot = Pose { heading: a.heading + TAU / 2.0, velocity: a.velocity.map(|s| -s), ..b };
        let stop = Pose { gait: Gait::Still, velocity: [0.0; 3], ..b };
        let straight = Pose { velocity: [0.0, 6.0, 0.0], ..b };
        for other in [pivot, stop, straight, run(1151, 2.0)] {
            assert!(super::sample(&a, &other, 1200).is_none());
        }
        assert!(super::sample(&Pose { velocity: straight.velocity, ..a }, &b, 1200).is_none());
        for ms in 1101..=1350 {
            assert!(flat_distance(interpolate(&[a, stop], ms).unwrap().position, stop.position) <= 0.0501);
        }
        assert_eq!(interpolate(&[a, stop], 1240).unwrap().position, stop.position);
    }

    #[test]
    fn the_rail_receives_the_slope_of_the_displayed_path_until_the_freeze() {
        let path = [run(940, 2.5), run(1000, 2.5)];
        let at = |ms| interpolate(&path, ms).unwrap();
        for ms in [950, 999, 1000, 1001, 1150, 1200, 1249] {
            let (a, b) = (at(ms - 1), at(ms + 1));
            let rail = pace(&path, ms).unwrap();
            let measured = [0, 1, 2].map(|i| (b.position[i] - a.position[i]) * 500.0);
            assert!(flat_distance(measured, rail.velocity) < 0.001, "vitesse à {ms} ms");
            assert!((angle_to(a.heading, b.heading) * 500.0 - rail.turn).abs() < 0.001, "cap à {ms} ms");
        }
        assert!((at(1200).heading - 0.45).abs() < 1e-6);
        assert_eq!(pace(&path, 1200).unwrap().turn, 0.0);
        assert_eq!(at(1000 + EXTRAPOLATION_MS).position, at(1800).position);
        assert_eq!(pace(&path, 1800).unwrap().velocity, [0.0; 3]);
    }

    #[test]
    fn a_task_transition_or_an_inconsistent_demand_keeps_the_original_driver() {
        let a = run(950, 2.0);
        let b = run(1000, 2.0);
        let accepts = |p: Pose| super::sample(&a, &p, 1090).is_some();
        assert!(accepts(b));
        for bit in 0..8 {
            assert!(!accepts(Pose { flags: 1 << bit, ..b }));
        }
        for changed in [
            Pose { dead: true, ..b },
            Pose { gait: Gait::Run, ..b },
            Pose { gait: Gait::Still, velocity: [0.0; 3], ..b },
            Pose { velocity: [0.0; 3], ..b },
            Pose { velocity: [0.0, -6.0, 0.0], ..b },
            Pose { velocity: [6.0, 0.0, 0.0], ..b },
            Pose { velocity: [0.0, 6.0, 3.0], ..b },
            Pose { position: [3.0, 0.0, 1.0], ..b },
            Pose { heading: 2.0, ..b },
            Pose { time_ms: a.time_ms, ..b },
            Pose { time_ms: a.time_ms + 150, ..b },
        ] {
            assert!(!accepts(changed), "{changed:?}");
        }
    }

    #[test]
    fn a_held_task_crosses_a_turn_and_stops_then_resumes_only_once() {
        use super::super::{Command, Driver};
        let mut d = Driver { smooth: true, ..Driver::default() };
        let path = [run(950, 2.0), run(1000, 2.0)];
        let mut starts = 0;
        for ms in (950..=1150).step_by(10) {
            let p = interpolate(&path, ms).unwrap();
            match d.decide(p.position, &p, ms) {
                Command::GoTo(..) => starts += 1,
                Command::None => {}
                other => panic!("commande inattendue {other:?}"),
            }
            d.has_task(true);
        }
        assert_eq!(starts, 1);
        let still = Pose { velocity: [0.0; 3], gait: Gait::Still, ..run(1150, 2.0) };
        assert_eq!(d.decide(still.position, &still, 1200), Command::None);
        assert!(d.braking());
        assert!(matches!(d.decide(still.position, &still, 2400), Command::Stop(_)));
        assert_eq!(d.decide(still.position, &still, 2500), Command::None);
        let next = Pose { velocity: [0.0, -6.0, 0.0], gait: Gait::Sprint, ..still };
        assert!(matches!(d.decide(next.position, &next, 2700), Command::GoTo(..)));
        assert_eq!(d.decide(next.position, &next, 2750), Command::None);
        assert!(d.starting(2750) && !d.braking());
    }

    #[test]
    #[ignore = "mesure hors jeu sur la trace de MACCA_PUPPET_REPLAY"]
    fn runner_turns_on_recorded_run() {
        use macca_sync::{cm_per_second, heading_from_radians, heading_to_radians};
        use super::super::{lerp, lerp_angle};
        let trace = super::super::super::load(&std::env::var("MACCA_PUPPET_REPLAY").unwrap()).unwrap();
        let quantized = |p: Pose| Pose {
            heading: heading_to_radians(heading_from_radians(p.heading)),
            velocity: p.velocity.map(|v| f32::from(cm_per_second(v)) / 100.0),
            ..p
        };
        // Masquer une pose entre deux voisines, puis prévoir la suivante et
        // celle d'après. Le choix de la courbe n'utilise jamais la pose cachée.
        for horizon in 0..=2 {
            let mut errors: [Vec<f32>; 4] = std::array::from_fn(|_| Vec::new());
            let mut worse = 0;
            for w in trace.windows(if horizon == 2 { 4 } else { 3 }) {
                let a = quantized(w[0]);
                let (b, target) = if horizon == 0 { (quantized(w[2]), w[1]) } else { (quantized(w[1]), w[1 + horizon]) };
                let ms = target.time_ms;
                let ahead = ms.saturating_sub(b.time_ms);
                // Garder le périmètre du témoin des intervalles courts.
                if ahead > EXTRAPOLATION_MS || b.time_ms.saturating_sub(a.time_ms) > super::REGULAR_MS
                    || super::sample(&a, &b, ms).is_none()
                {
                    continue;
                }
                let span = (b.time_ms - a.time_ms) as f32;
                let (old, heading) = if horizon == 0 {
                    let k = (ms - a.time_ms) as f32 / span;
                    (lerp(a.position, b.position, k), lerp_angle(a.heading, b.heading, k))
                } else {
                    let v = [0, 1, 2].map(|i| (b.position[i] - a.position[i]) * 1000.0 / span);
                    ([0, 1, 2].map(|i| b.position[i] + v[i] * (ahead as f32 / 1000.0)), b.heading)
                };
                let new = interpolate(&[a, b], ms).unwrap();
                let before = flat_distance(old, target.position);
                let after = flat_distance(new.position, target.position);
                worse += usize::from(after > before);
                errors[0].push(before * 1000.0);
                errors[1].push(after * 1000.0);
                errors[2].push(angle_to(heading, target.heading).abs().to_degrees());
                errors[3].push(angle_to(new.heading, target.heading).abs().to_degrees());
            }
            let n = errors[0].len();
            eprintln!("horizon {horizon}, {n} arcs, {worse} écarts au sol accrus");
            if n > 0 {
                for (name, samples) in ["avant (mm)", "après (mm)", "avant (°)", "après (°)"].into_iter().zip(&mut errors) {
                    samples.sort_by(f32::total_cmp);
                    let mean = samples.iter().sum::<f32>() / n as f32;
                    eprintln!("{name} moyenne {mean:.3}, p95 {:.3}, max {:.3}", samples[n * 95 / 100], samples[n - 1]);
                }
            }
        }
    }
}
