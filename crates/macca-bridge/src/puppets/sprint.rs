//! La mesure de la course : `MACCA_PUPPET_SPRINT=1` sur la première marionnette de la foule
//! d'essai. Au départ, la vitesse du profil du modèle par ratio (marionnette et joueur : un modèle sans animation rapide
//! plafonne) ; puis toutes les 5 s, et en bilan toutes les 30 s pendant 150 s : la course mesurée image par image (les
//! téléportations à part), sa meilleure seconde, le ratio voulu après les bornes du jeu, le ratio courant, et les gestes voulus
//! par la pose face à ceux que la marionnette fait (ses prédicats ; l'accroupi par sa posture). Au journal ; rien sans ce
//! réglage. En paires (`MACCA_PUPPET_GAIT=pair`) : plusieurs marionnettes (chaque image dans `MACCA_PUPPET_TRACE=<fichier>`), un
//! bilan par tour de la trace, à l'allure donnée (`gait`) ou à celle des tâches.

use std::io::Write;
use std::sync::Mutex;
use std::time::Instant;

use super::driver::Pose;
use super::game::{self, Ref};
use super::puppet::Puppet;
use macca_sync::flags::{AIM, CLIMB, CROUCH, JUMP};

const SUMMARY_S: u64 = 30;
const SUMMARIES: u64 = 5;
/// Plus d'un mètre en une image, et plus vite que JUMP_SPEED : un saut, pas de la course (un à-coup du jeu de
/// 200 ms fait aussi plus d'un mètre).
const JUMP_M: f32 = 1.0;
const JUMP_SPEED: f32 = 20.0;

#[derive(Default, Clone, Copy)]
struct Tally {
    distance: f32,
    time: f32,
    jumps: u32,
    /// Les remises en place du pilote.
    places: u32,
    /// La meilleure seconde de course, et la pire (rapportée à la vitesse voulue) quand la pose court à plus de 4 m/s.
    peak: f32,
    worst: Option<f32>,
    desired: f32,
    current: f32,
    reads: u32,
    /// L'écart à la pose voulue, au sol : somme, nombre, plus grand.
    gap: f32,
    gaps: u32,
    gap_max: f32,
    /// L'écart entre la vitesse voulue et la sienne, par seconde de course : somme, nombre.
    speed_gap: f32,
    speed_gaps: u32,
    /// La variation du ratio courant, en valeur absolue : les à-coups.
    shake: f32,
    /// Les tâches données ; les demandes d'allure du jeu, et celles remplacées par les nôtres ; les images.
    tasks: u32,
    asked: u32,
    replaced: u32,
    frames: u32,
    /// Par geste (saut, escalade, accroupi, visée) : les images où la pose le veut, et celles où la marionnette le fait.
    wanted: [u32; 4],
    shown: [u32; 4],
}

impl Tally {
    fn gestures(&self) -> String {
        if self.wanted.iter().chain(&self.shown).all(|&c| c == 0) {
            return String::new();
        }
        let names = ["saut", "escalade", "accroupi", "visée"];
        let parts: Vec<String> = (0..4).map(|i| format!("{} {}/{}", names[i], self.wanted[i], self.shown[i])).collect();
        format!(" ; gestes voulus/faits (images) : {}", parts.join(", "))
    }

    fn add(&mut self, s: &Tally) {
        self.distance += s.distance;
        self.time += s.time;
        self.jumps += s.jumps;
        self.places += s.places;
        self.peak = self.peak.max(s.peak);
        self.worst = match (self.worst, s.worst) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        self.desired += s.desired;
        self.current += s.current;
        self.reads += s.reads;
        self.gap += s.gap;
        self.gaps += s.gaps;
        self.gap_max = self.gap_max.max(s.gap_max);
        self.speed_gap += s.speed_gap;
        self.speed_gaps += s.speed_gaps;
        self.shake += s.shake;
        self.tasks += s.tasks;
        self.asked += s.asked;
        self.replaced += s.replaced;
        self.frames += s.frames;
        for i in 0..4 {
            self.wanted[i] += s.wanted[i];
            self.shown[i] += s.shown[i];
        }
    }

    fn line(&self) -> String {
        let speed = if self.time > 0.0 { self.distance / self.time } else { 0.0 };
        let n = self.reads.max(1) as f32;
        format!(
            "course {speed:.2} m/s (meilleure seconde {:.2}{}), {} remises en place, {} sauts, écart {:.1} m (au plus {:.1}), ratio voulu {:.2}, courant {:.2}",
            self.peak,
            self.worst.map_or_else(String::new, |w| format!(", pire seconde en course {:.0} %", w * 100.0)),
            self.places,
            self.jumps,
            self.gap / self.gaps.max(1) as f32,
            self.gap_max,
            self.desired / n,
            self.current / n
        ) + &format!(
            ", écart de vitesse {:.2} m/s, à-coups {:.2} par s, {} tâches, {} images, {} demandes d'allure dont {} remplacées",
            self.speed_gap / self.speed_gaps.max(1) as f32,
            self.shake / self.time.max(1e-3),
            self.tasks,
            self.frames,
            self.asked,
            self.replaced
        ) + &self.gestures()
    }
}

#[derive(Default)]
pub struct SprintTest {
    started: Option<Instant>,
    period: u64,
    last: Option<([f32; 3], Instant)>,
    /// La seconde de course en cours : début, distance, temps, et la vitesse voulue cumulée avec son nombre.
    second: Option<(Instant, f32, f32, f32, u32)>,
    summary: Tally,
    window: Tally,
    window_since: Option<Instant>,
    /// Les compteurs de la marionnette (remises en place, tâches) au passage précédent ; le ratio courant.
    given: Option<(u32, u32)>,
    ratio: Option<f32>,
    /// En paires : le tour et son mode.
    lap: Option<(u64, u8)>,
    done: bool,
}

/// Une ligne par marionnette et par image : le tour et son mode, l'heure de la pose, la place et la vitesse voulues, la
/// place, le cap, l'allure et le cap tenus, l'allure courante, les remises en place et les tâches données, l'heure.
fn trace(line: &str) {
    static FILE: Mutex<Option<Option<std::fs::File>>> = Mutex::new(None);
    let mut file = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let file = file.get_or_insert_with(|| std::env::var_os("MACCA_PUPPET_TRACE").and_then(|p| std::fs::File::create(p).ok()));
    if let Some(f) = file {
        let _ = writeln!(f, "{line}");
    }
}

impl SprintTest {
    /// Une fois par image, sur le fil de script ; `wanted` : la pose voulue de la marionnette ; `lap` : en paires, son
    /// numéro, le tour et son mode (0 : les trois allures ; 1 : la marche tenue ; 2 : avec son élan).
    pub fn tick(&mut self, puppet: &Puppet, wanted: Pose, lap: Option<(usize, u64, u8)>) {
        let Some(e) = puppet.entity() else { return };
        let wanted = Some(wanted);
        if self.done {
            return;
        }
        let started = *self.started.get_or_insert_with(|| {
            profiles(e);
            Instant::now()
        });
        if let Some((i, lap, smooth)) = lap {
            let before = self.lap.replace((lap, smooth));
            if let Some((l, m)) = before.filter(|&b| b != (lap, smooth)) {
                let mode = ["trois allures", "marche tenue", "marche tenue et élan"][usize::from(m).min(2)];
                tracing::info!(target: "macca_bridge", "paire : marionnette {i}, tour {l}, {mode} : {}", self.summary.line());
                self.summary = Tally::default();
                self.second = None;
            }
        }
        let period = if lap.is_some() { 0 } else { started.elapsed().as_secs() / SUMMARY_S };
        if period != self.period {
            tracing::info!(target: "macca_bridge", "sprint : sur {SUMMARY_S} s ({}/{SUMMARIES}), {}", self.period + 1, self.summary.line());
            (self.summary, self.period) = (Tally::default(), period);
        }
        if period >= SUMMARIES {
            self.done = true;
            return;
        }
        let Some(here) = game::coords(e) else { return };
        let now = Instant::now();
        if let (Some((i, lap, smooth)), Some(w)) = (lap, wanted) {
            let (ratio, steer) = puppet.walk().unwrap_or((-1.0, 0.0));
            let (places, tasks) = puppet.given();
            trace(&format!(
                "{i}\t{lap}\t{}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.4}\t{ratio:.3}\t{steer:.4}\t{:.3}\t{places}\t{tasks}\t{}",
                smooth,
                w.time_ms,
                w.position[0],
                w.position[1],
                w.velocity[0],
                w.velocity[1],
                here[0],
                here[1],
                game::heading(e).unwrap_or(0.0),
                game::current_move_ratio(e).unwrap_or(-1.0),
                started.elapsed().as_millis()
            ));
        }
        let mut step = Tally::default();
        if let Some((before, at)) = self.last {
            let d = ((here[0] - before[0]).powi(2) + (here[1] - before[1]).powi(2)).sqrt();
            let dt = now.duration_since(at).as_secs_f32();
            if d > JUMP_M && d > JUMP_SPEED * dt {
                step.jumps = 1;
                self.second = None;
            } else {
                (step.distance, step.time) = (d, dt);
                let wanted_speed = wanted.map_or(0.0, |w| (w.velocity[0].powi(2) + w.velocity[1].powi(2)).sqrt());
                let s = self.second.get_or_insert((now, 0.0, 0.0, 0.0, 0));
                (s.1, s.2, s.3, s.4) = (s.1 + step.distance, s.2 + step.time, s.3 + wanted_speed, s.4 + 1);
                if now.duration_since(s.0).as_secs_f32() >= 1.0 {
                    step.peak = s.1 / s.2.max(1e-3);
                    let wanted_avg = s.3 / s.4.max(1) as f32;
                    (step.speed_gap, step.speed_gaps) = ((step.peak - wanted_avg).abs(), 1);
                    if wanted_avg > 4.0 {
                        step.worst = Some(step.peak / wanted_avg);
                    }
                    self.second = None;
                }
            }
        }
        self.last = Some((here, now));
        step.frames = 1;
        let given = puppet.given();
        let before = self.given.replace(given).unwrap_or(given);
        (step.places, step.tasks) = (given.0.saturating_sub(before.0), given.1.saturating_sub(before.1));
        (step.asked, step.replaced) = puppet.gait_counts().unwrap_or((0, 0));
        if let Some(w) = wanted {
            let gap = ((here[0] - w.position[0]).powi(2) + (here[1] - w.position[1]).powi(2)).sqrt();
            (step.gap, step.gaps, step.gap_max) = (gap, 1, gap);
            let crouched = super::body::ped_of(e).and_then(super::body::posture_of).is_some_and(|(_, s)| s == 1);
            let shown = game::gesture_flags(e) | if crouched { CROUCH } else { 0 };
            for (i, bit) in [JUMP, CLIMB, CROUCH, AIM].into_iter().enumerate() {
                step.wanted[i] = u32::from(w.flags & bit != 0);
                step.shown[i] = u32::from(shown & bit != 0);
            }
        }
        if let (Some(w), Some(c)) = (game::desired_move_ratio(e), game::current_move_ratio(e)) {
            (step.desired, step.current, step.reads) = (w, c, 1);
            step.shake = self.ratio.replace(c).map_or(0.0, |r| (c - r).abs());
        }
        self.summary.add(&step);
        self.window.add(&step);
        let since = *self.window_since.get_or_insert(now);
        if lap.is_none() && now.duration_since(since).as_secs() >= 5 {
            tracing::info!(target: "macca_bridge", "sprint : 5 s, {}", self.window.line());
            (self.window, self.window_since) = (Tally::default(), Some(now));
        }
    }
}

/// La vitesse que le profil du modèle donne aux ratios 1, 2, 3.
fn profiles(puppet: Ref) {
    for (who, e) in [("de la marionnette", Some(puppet)), ("du joueur", game::player_ped())] {
        let Some(e) = e else { continue };
        let v = [1.0, 2.0, 3.0].map(|r| game::profile_speed(e, r).map_or_else(|| "?".to_string(), |s| format!("{s:.2}")));
        tracing::info!(target: "macca_bridge", "sprint : profil {who} : marche {}, course {}, sprint {} m/s", v[0], v[1], v[2]);
    }
}
