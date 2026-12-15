//! La hauteur d'un saut dont deux poses confirment la trajectoire.

use super::{EXTRAPOLATION_MS, PACE_MAX, Pose, ground_speed};
use macca_sync::flags::JUMP;

pub(super) struct Sample {
    /// Hauteur à ajouter à la corde entre les poses.
    pub lift: f32,
    pub velocity: [f32; 3],
}

/// Pendant un saut, le capteur garde la vitesse du corps. Raccorder les deux
/// hauteurs et leurs tangentes par une cubique d'Hermite, sans déduire le sol.
pub(super) fn sample(a: &Pose, b: &Pose, time_ms: u64) -> Option<Sample> {
    if a.flags != JUMP || b.flags != JUMP || a.dead || b.dead || a.gait != b.gait {
        return None;
    }
    let ms = b.time_ms.saturating_sub(a.time_ms);
    if !(16..=EXTRAPOLATION_MS).contains(&ms) || time_ms < a.time_ms {
        return None;
    }
    let seconds = ms as f32 / 1000.0;
    let (start, end) = (a.velocity[2], b.velocity[2]);
    let drop = start - end;
    if !(start.abs() <= 6.0 && end.abs() <= 6.0 && drop > 0.0 && drop <= 20.0 * seconds) {
        return None;
    }
    let mut velocity = [0, 1, 2].map(|i| (b.position[i] - a.position[i]) * 1000.0 / ms as f32);
    let slope = velocity[2];
    // La pente doit être entre les deux vitesses, même en tenant compte du
    // demi-pas d'arrondi au centimètre par seconde sur le réseau.
    let (u, w) = (start - slope, slope - end);
    if !(ground_speed(velocity) <= PACE_MAX && u >= 0.005 && w >= 0.005) {
        return None;
    }
    // Limiter la plus grande des deux corrections de tangente. L'accélération
    // varie linéairement entre (2w - 4u)/s et (2u - 4w)/s. Elle reste ainsi
    // négative ou nulle sur tout l'intervalle, sans second sommet artificiel.
    let (u, w) = (u.min(2.0 * w), w.min(2.0 * u));
    if time_ms > b.time_ms {
        // Sans pose suivante, limiter la montée à la tangente de sortie.
        // Conserver la pente de descente connue sans la rendre plus raide.
        velocity[2] = slope.min((slope - w).max(0.0));
        return Some(Sample { lift: 0.0, velocity });
    }
    let k = (time_ms - a.time_ms) as f32 / ms as f32;
    let bend = (1.0 - k) * u + k * w;
    let weight = k * (1.0 - k);
    velocity[2] += (1.0 - 2.0 * k) * bend + weight * (w - u);
    Some(Sample { lift: seconds * weight * bend, velocity })
}

#[cfg(test)]
mod replay;

#[cfg(test)]
mod tests {
    use super::super::{EXTRAPOLATION_MS, Gait, Pose, interpolate, pace};
    use macca_sync::flags::{FALL, JUMP};

    // Saut à 6 m/s au sol, sommet à 1,1 s, accélération verticale de -10 m/s².
    fn jump(ms: u64) -> Pose {
        let t = (ms as f32 - 1100.0) / 1000.0;
        Pose {
            time_ms: ms, position: [0.0, 6.0 * t, 4.05 - 5.0 * t * t], heading: 0.0,
            velocity: [0.0, 6.0, -10.0 * t], gait: Gait::Sprint, flags: JUMP, dead: false,
        }
    }

    #[test]
    fn a_missing_apex_keeps_height_and_vertical_speed() {
        for poses in [[jump(1000), jump(1200)], [jump(1027), jump(1135)]] {
            for ms in poses[0].time_ms..=poses[1].time_ms {
                let p = interpolate(&poses, ms).unwrap();
                let v = pace(&poses, ms).unwrap().velocity;
                let expected = jump(ms);
                assert!((p.position[2] - expected.position[2]).abs() < 0.00001,
                    "à {ms} ms, hauteur {} au lieu de {}", p.position[2], expected.position[2]);
                assert!((v[2] - expected.velocity[2]).abs() < 0.0001, "à {ms} ms, vitesse {}", v[2]);
                assert!((p.position[1] - expected.position[1]).abs() < 0.00001);
                assert!((v[1] - 6.0).abs() < 0.0001);
                assert_eq!((p.flags, p.gait), (JUMP, Gait::Sprint));
            }
        }
    }

    #[test]
    fn irregular_intervals_join_at_the_measured_apex_without_a_speed_step() {
        let path = [jump(967), jump(1100), jump(1191)];
        let left = pace(&path[..2], 1100).unwrap().velocity[2];
        let right = pace(&path[1..], 1100).unwrap().velocity[2];
        assert!(left.abs() < 0.00001 && right.abs() < 0.00001);
        for ms in 1099..=1101 {
            let speed = pace(&path, ms).unwrap().velocity[2];
            assert!((speed - jump(ms).velocity[2]).abs() < 0.00001);
        }
    }

    #[test]
    fn an_overdue_jump_stops_rising_at_the_apex_and_never_accelerates_the_descent() {
        for (from, to, speed) in [(950, 1050, 0.5), (1000, 1100, 0.0), (950, 1150, 0.0), (1100, 1200, -0.5)] {
            let poses = [jump(from), jump(to)];
            for dt in [1, 50, 249, 250, 251, 1000] {
                let height = poses[1].position[2] + speed * dt.min(EXTRAPOLATION_MS) as f32 / 1000.0;
                let after = interpolate(&poses, to + dt).unwrap();
                let expected = if dt <= EXTRAPOLATION_MS { speed } else { 0.0 };
                assert!((after.position[2] - height).abs() < 0.00001, "de {from} à {to} ms, retard {dt} ms");
                assert!((pace(&poses, to + dt).unwrap().velocity[2] - expected).abs() < 0.0001);
                assert_eq!(after.velocity, poses[1].velocity);
            }
        }
    }

    #[test]
    fn uneven_tangents_make_one_apex_and_the_rail_follows_the_curve() {
        for (start, end) in [(1.0, -0.1), (0.1, -1.0)] {
            let mut poses = [jump(1000), jump(1200)];
            poses[0].velocity[2] = start;
            poses[1].velocity[2] = end;
            let height = |ms| interpolate(&poses, ms).unwrap().position[2];
            let speed = |ms| pace(&poses, ms).unwrap().velocity[2];
            assert!(height(1100) > height(1000));
            assert!((speed(1000) - start.min(-2.0 * end)).abs() < 0.0001);
            assert!((speed(1200) - end.max(-2.0 * start)).abs() < 0.0001);
            for ms in 1001..1200 {
                assert!(speed(ms) <= speed(ms - 1) + 0.00001);
                let measured = (height(ms + 1) - height(ms - 1)) * 500.0;
                assert!((measured - speed(ms)).abs() < 0.0005);
            }
        }
    }

    #[test]
    fn a_landing_a_task_change_or_an_inconsistent_jump_keep_the_chord() {
        let (a, b) = (jump(1000), jump(1200));
        for last in [
            Pose { flags: 0, ..b }, Pose { flags: FALL, ..b }, Pose { flags: JUMP | FALL, ..b },
            Pose { dead: true, ..b }, Pose { gait: Gait::Still, ..b },
            Pose { velocity: [0.0, 6.0, -6.0], ..b }, Pose { velocity: [0.0, 6.0, 0.8], ..b },
            Pose { velocity: [0.0, 6.0, -0.004], ..b }, Pose { time_ms: 1251, ..b },
            Pose { position: [0.0, 8.0, b.position[2]], ..b },
        ] {
            let poses = [a, last];
            assert_eq!(interpolate(&poses, 1100).unwrap().position[2], b.position[2]);
            assert!(pace(&poses, 1100).is_none_or(|p| p.velocity[2] == 0.0));
        }
    }
}
