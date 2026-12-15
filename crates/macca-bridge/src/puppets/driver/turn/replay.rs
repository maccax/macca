//! Relecture déterministe des pertes, retards et arrivées hors ordre du coureur.

use super::super::{DISPLAY_DELAY_MS, EXTRAPOLATION_MS, Gait, Pose, flat_distance, interpolate, lerp};
use macca_sync::{cm_per_second, heading_from_radians, heading_to_radians};

const DELAYS: [u64; 24] = [45, 80, 160, 105, 60, 75, 135, 95, 50, 120, 70, 150, 55, 80, 110, 65, 135, 95, 55, 145, 80, 165, 65, 100];

/// La même fenêtre de poses reçues pour les deux calculs. Le pilote précédent
/// suivait la corde uniquement dans les intervalles nouvellement admissibles.
fn project(poses: &[Pose], ms: u64) -> Option<[[f32; 3]; 2]> {
    let i = poses.windows(2).position(|w| w[1].time_ms >= ms).unwrap_or(poses.len().checked_sub(2)?);
    let (a, b) = (&poses[i], &poses[i + 1]);
    let now = interpolate(&[*a, *b], ms)?.position;
    let span = b.time_ms - a.time_ms;
    let old = if span <= super::REGULAR_MS || super::sample(a, b, ms).is_none() {
        now
    } else if ms <= b.time_ms {
        lerp(a.position, b.position, (ms - a.time_ms) as f32 / span as f32)
    } else {
        let elapsed = (ms - b.time_ms).min(EXTRAPOLATION_MS) as f32 / 1000.0;
        [0, 1, 2].map(|k| b.position[k] + (b.position[k] - a.position[k]) * 1000.0 / span as f32 * elapsed)
    };
    Some([old, now])
}

#[derive(Default)]
struct Errors {
    mm: [Vec<f32>; 2],
    better: usize,
    worse: usize,
}

impl Errors {
    fn record(&mut self, estimate: [[f32; 3]; 2], reference: [[f32; 3]; 2]) {
        let [old, new] = [0, 1].map(|i| flat_distance(estimate[i], reference[i]) * 1000.0);
        self.mm[0].push(old);
        self.mm[1].push(new);
        self.better += usize::from(new < old);
        self.worse += usize::from(new > old);
    }

    fn report(mut self, name: &str) {
        let n = self.mm[0].len();
        eprintln!("{name}, {n} observations, {} améliorées, {} dégradées", self.better, self.worse);
        if n == 0 { return; }
        for (mode, values) in ["avant", "après"].into_iter().zip(&mut self.mm) {
            values.sort_by(f32::total_cmp);
            let mean = values.iter().map(|&v| f64::from(v)).sum::<f64>() / n as f64;
            eprintln!("{mode} (mm) moyenne {mean:.3}, p95 {:.3}, max {:.3}", values[n * 95 / 100], values[n - 1]);
        }
    }
}

#[test]
#[ignore = "mesure hors jeu sur la trace de MACCA_PUPPET_REPLAY"]
fn burst_loss_on_recorded_run() {
    let trace = super::super::super::load(&std::env::var("MACCA_PUPPET_REPLAY").unwrap()).unwrap();
    for lost in [0, 3] {
        let mut errors = Errors::default();
        let mut corrections = Errors::default();
        for offset in 0..DELAYS.len() {
            let mut arrivals = Vec::new();
            for (i, p) in trace.iter().enumerate() {
                let k = (i + offset) % DELAYS.len();
                if !(8..8 + lost).contains(&k) {
                    arrivals.push((p.time_ms + DELAYS[k], i));
                }
            }
            arrivals.sort_unstable();
            let mut arrivals = arrivals.into_iter().peekable();
            let mut visible: Vec<Pose> = Vec::new();
            for target in &trace {
                let shown = target.time_ms;
                let before = project(&visible, shown);
                let mut received = false;
                while let Some((_, i)) = arrivals.next_if(|&(at, _)| at <= shown + DISPLAY_DELAY_MS) {
                    let p = trace[i];
                    if visible.last().is_none_or(|last| last.time_ms < p.time_ms) {
                        visible.push(Pose {
                            heading: heading_to_radians(heading_from_radians(p.heading)),
                            velocity: p.velocity.map(|v| f32::from(cm_per_second(v)) / 100.0),
                            ..p
                        });
                        received = true;
                    }
                }
                while visible.len() > 2 && visible[1].time_ms < shown {
                    visible.remove(0);
                }
                if matches!(target.gait, Gait::Run | Gait::Sprint) && let Some(after) = project(&visible, shown) {
                    errors.record(after, [target.position; 2]);
                    if received && let Some(before) = before {
                        // Même heure de scène avant et après l'arrivée du lot.
                        corrections.record(after, before);
                    }
                }
            }
        }
        eprintln!("Gigue et {lost} pertes par série de {} poses", DELAYS.len());
        errors.report("écart à la trace");
        corrections.report("correction à réception");
    }
}
