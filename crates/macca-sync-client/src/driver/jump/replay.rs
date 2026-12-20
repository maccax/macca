//! Masquer les poses intermédiaires des sauts et observer aussi le raccord des vitesses.

use super::super::{EXTRAPOLATION_MS, Pose, interpolate, lerp, pace};
use macca_sync::{cm_per_second, flags::JUMP};

#[derive(Default)]
struct Errors {
    values: [Vec<f32>; 2],
    better: usize,
    worse: usize,
}

impl Errors {
    fn record(&mut self, old: f32, new: f32) {
        self.values[0].push(old);
        self.values[1].push(new);
        self.better += usize::from(new < old);
        self.worse += usize::from(new > old);
    }

    fn report(mut self, label: &str) {
        let n = self.values[0].len();
        eprintln!("{label}, {n} cas, {} améliorés, {} dégradés", self.better, self.worse);
        if n == 0 { return; }
        for (mode, values) in ["avant", "après"].into_iter().zip(&mut self.values) {
            values.sort_by(f32::total_cmp);
            let mean = values.iter().map(|&v| f64::from(v)).sum::<f64>() / n as f64;
            eprintln!("{mode}, moyenne {mean:.3}, p95 {:.3}, max {:.3}", values[n * 95 / 100], values[n - 1]);
        }
    }
}

fn slope(a: &Pose, b: &Pose) -> f32 {
    (b.position[2] - a.position[2]) * 1000.0 / (b.time_ms - a.time_ms) as f32
}

#[test]
#[ignore = "mesure hors jeu sur la trace de MACCA_PUPPET_REPLAY"]
fn missing_poses_on_recorded_jumps() {
    let mut trace = super::super::super::load(&std::env::var("MACCA_PUPPET_REPLAY").unwrap()).unwrap();
    for p in &mut trace {
        p.velocity = p.velocity.map(|v| f32::from(cm_per_second(v)) / 100.0);
    }
    let (mut inside, mut flight, mut landing, mut joins) = (Errors::default(), Errors::default(), Errors::default(), Errors::default());
    for (i, a) in trace.iter().enumerate().filter(|(_, p)| p.flags == JUMP) {
        for (j, b) in trace.iter().enumerate().skip(i + 1) {
            let span = b.time_ms - a.time_ms;
            if b.flags != JUMP || span > EXTRAPOLATION_MS { break; }
            if span == 0 { continue; }
            let path = [*a, *b];
            for p in &trace[i + 1..j] {
                let k = (p.time_ms - a.time_ms) as f32 / span as f32;
                let old = lerp(a.position, b.position, k)[2];
                let new = interpolate(&path, p.time_ms).unwrap().position[2];
                inside.record((old - p.position[2]).abs() * 1000.0, (new - p.position[2]).abs() * 1000.0);
            }
            for c in &trace[j + 1..] {
                let gap = c.time_ms - b.time_ms;
                if gap > EXTRAPOLATION_MS { break; }
                if gap == 0 { continue; }
                let old = b.position[2] + slope(a, b) * (gap as f32 / 1000.0);
                let new = interpolate(&path, c.time_ms).unwrap().position[2];
                let errors = if c.flags == JUMP { &mut flight } else { &mut landing };
                errors.record((old - c.position[2]).abs() * 1000.0, (new - c.position[2]).abs() * 1000.0);
                if c.flags == JUMP && let Some(left) = pace(&path, b.time_ms)
                    && let Some(right) = pace(&[*b, *c], b.time_ms)
                {
                    joins.record((slope(a, b) - slope(b, c)).abs(), (left.velocity[2] - right.velocity[2]).abs());
                }
            }
        }
    }
    inside.report("Hauteur entre deux poses (mm)");
    flight.report("Hauteur prédite, saut en cours (mm)");
    landing.report("Hauteur prédite, saut terminé (mm)");
    joins.report("Écart des vitesses au raccord des deux intervalles (m/s)");
}
