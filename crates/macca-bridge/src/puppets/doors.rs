//! Les portes : l'ouverture que mesure le jeu, à chaque pas de physique, pour chaque porte qui bouge près de moi. La clé d'une
//! porte (64 bits, tirée de son placement dans la carte) est la même chez tous.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Mutex, OnceLock};

use macca_sync::{DOOR_BROKEN, NetId};

use super::game::{self, Ref};
use super::game::doors::{MOST, now_us, object, recent};
use crate::script;

/// Une porte se pousse d'aussi près.
const REACH_M: f32 = 3.0;
/// Une course se dit par pas de 3 %, toutes les 70 ms au plus, et une dernière fois à l'arrêt.
const STEP: i8 = 3;
const EVERY_MS: u64 = 70;
const REST_MS: u64 = 300;
/// Ce que met le moteur d'une porte à suivre (mesuré : 220 ms, et un passage du pont) ; au-delà de ce qu'on sait, elle garde son élan.
const LEAD_MS: u64 = 280;
const CARRY_MS: f32 = 200.0;
/// Le temps que met une porte reprise à s'ouvrir de l'autre côté.
const TURN_MS: u64 = 1500;
/// Arrêtée depuis ce temps, une porte revenue à sa place n'est plus suivie.
const OVER_MS: u64 = 1500;

/// Un autre joueur, tel que le montre ma machine : sa marionnette, sa place, l'heure qu'elle montre.
#[derive(Clone, Copy)]
pub struct Other {
    pub id: NetId,
    pub puppet: Ref,
    pub at: [f32; 3],
    pub shown_ms: u64,
}

/// Une porte près de moi : ce que j'en ai dit, et depuis quand elle ne bouge plus.
struct Mine {
    said: i8,
    said_ms: u64,
    last: i8,
    moved_ms: u64,
}

/// Une porte que mène un autre joueur.
struct Theirs {
    by: NetId,
    course: Course,
    /// L'ouverture demandée avant que je m'en mêle, rendue à la fin ; celle que j'ai demandée.
    home: f32,
    given: Option<f32>,
    /// Depuis quand elle s'ouvre du mauvais côté, et de combien elle l'était alors.
    wrong: Option<(u64, f32)>,
}

/// De quel côté s'ouvre une porte : un point du monde, gardé (celui qui l'a poussée le premier), et si elle s'ouvre du côté positif en venant
/// vers lui. D'abord, elle s'éloigne de qui la pousse.
struct Side {
    from: [f32; 3],
    towards: bool,
    /// Rien ne se juge avant : reprise, une porte met un moment à repartir.
    judge_ms: u64,
}

impl Side {
    fn open(&self, key: u64, ratio: f32) {
        game::door_target(key, ratio.abs(), self.from, self.towards == (ratio > 0.0));
    }
}

#[derive(Default)]
struct Course(VecDeque<(u64, f32)>);

impl Course {
    fn push(&mut self, at: u64, ratio: f32) {
        if self.0.back().is_none_or(|(last, _)| at > *last) {
            self.0.push_back((at, ratio));
            if self.0.len() > 32 {
                self.0.pop_front();
            }
        }
    }

    /// L'ouverture à `at` : entre deux mesures, ou dans l'élan des deux dernières.
    fn at(&self, at: u64) -> Option<f32> {
        let after = self.0.iter().position(|(t, _)| *t >= at);
        match after {
            Some(0) => Some(self.0[0].1),
            Some(n) => {
                let (a, b) = (self.0[n - 1], self.0[n]);
                Some(a.1 + (b.1 - a.1) * (at - a.0) as f32 / (b.0 - a.0) as f32)
            }
            None => {
                let b = *self.0.back()?;
                let Some(&a) = self.0.iter().rev().nth(1).filter(|a| b.0 - a.0 <= 3 * EVERY_MS) else { return Some(b.1) };
                let late = ((at - b.0) as f32).min(CARRY_MS);
                // Plus rien depuis un moment : elle s'est arrêtée là.
                if at > b.0 + LEAD_MS + 2 * EVERY_MS {
                    return Some(b.1);
                }
                Some((b.1 + (b.1 - a.1) / (b.0 - a.0) as f32 * late).clamp(-1.0, 1.0))
            }
        }
    }
}

/// Les portes d'une partie : celles que je pousse, celles que poussent les autres.
#[derive(Default)]
pub struct Doors {
    places: HashMap<u64, [f32; 3]>,
    mine: HashMap<u64, Mine>,
    theirs: HashMap<u64, Theirs>,
    sides: HashMap<u64, Side>,
    /// Les portes arrachées ici ou chez un autre ; arrachées aussi ici dès qu'elles sont là.
    broken: HashSet<u64>,
    /// Le jeu peut encore montrer la porte arrachée dans l'ancienne instance. Ne pas
    /// l'annoncer à la nouvelle avant d'avoir revu une porte intacte à cet endroit.
    previous: HashSet<u64>,
    cut_us: Option<u64>,
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}

impl Doors {
    pub fn leave_instance(&mut self) {
        for (&key, t) in &self.theirs {
            if t.given.is_some() && let Some(side) = self.sides.get(&key) {
                side.open(key, t.home);
            }
        }
        self.previous.extend(self.broken.drain());
        self.mine.clear();
        self.theirs.clear();
        self.sides.clear();
        self.places.clear();
        // Le prochain relevé peut encore contenir les 300 dernières ms de physique.
        self.cut_us = Some(0);
    }

    fn current(&mut self, key: u64, at_us: u64, broken: bool) -> bool {
        if self.cut_us.is_some_and(|cut| at_us <= cut) {
            if broken {
                self.previous.insert(key);
            }
            return false;
        }
        if broken {
            return !self.previous.contains(&key);
        }
        self.previous.remove(&key);
        true
    }

    /// Les portes à dire maintenant : (clé, ouverture en centièmes). Chacune est à celui qui en est le plus près.
    pub fn tell(&mut self, me: [f32; 3], others: &[Other], now_ms: u64) -> Vec<(u64, i8)> {
        let mut out = Vec::new();
        if self.cut_us == Some(0) {
            self.cut_us = Some(now_us());
        }
        for s in recent(300) {
            if !self.current(s.key, s.at_us, s.broken()) {
                continue;
            }
            let place = match self.places.get(&s.key) {
                Some(p) => *p,
                None => {
                    let Some(p) = object(s.key).and_then(game::coords) else { continue };
                    if self.places.len() > 1024 {
                        self.places.clear();
                    }
                    self.places.insert(s.key, p);
                    p
                }
            };
            let (near, other) = (distance(place, me), others.iter().map(|o| distance(place, o.at)).fold(f32::MAX, f32::min));
            let known = self.mine.contains_key(&s.key);
            if if known { other < REACH_M && other < near } else { near > REACH_M || other < near } {
                self.mine.remove(&s.key);
                continue;
            }
            if let Some(t) = self.theirs.remove(&s.key).filter(|t| t.given.is_some())
                && let Some(side) = self.sides.get(&s.key)
            {
                side.open(s.key, t.home);
            }
            if s.broken() {
                if self.broken.insert(s.key) {
                    out.push((s.key, DOOR_BROKEN));
                }
                continue;
            }
            let ratio = (s.ratio * 100.0).round().clamp(-100.0, 100.0) as i8;
            let m = self.mine.entry(s.key).or_insert(Mine { said: ratio, said_ms: 0, last: ratio, moved_ms: 0 });
            if m.last != ratio {
                (m.last, m.moved_ms) = (ratio, now_ms);
            }
            let moving = ratio.abs_diff(m.said) >= STEP as u8 && now_ms >= m.said_ms + EVERY_MS;
            let stopped = ratio != m.said && now_ms >= m.moved_ms + REST_MS;
            if moving || stopped {
                (m.said, m.said_ms) = (ratio, now_ms);
                out.push((s.key, ratio));
            } else if near > REACH_M && now_ms >= m.moved_ms + OVER_MS {
                self.mine.remove(&s.key);
            }
        }
        out
    }

    /// Ce qu'un autre joueur dit d'une porte, mesuré à `at_ms` (heure commune).
    pub fn arrived(&mut self, by: NetId, key: u64, at_ms: u64, ratio: i8) {
        if ratio == DOOR_BROKEN {
            self.previous.remove(&key);
            self.broken.insert(key);
            self.theirs.remove(&key);
            return;
        }
        if self.mine.contains_key(&key) || (self.theirs.len() >= MOST && !self.theirs.contains_key(&key)) {
            return;
        }
        let t = self.theirs.entry(key).or_insert_with(|| {
            let home = recent(1000).iter().find(|s| s.key == key).map_or(0.0, |s| if s.wanted.abs() < 0.02 { 0.0 } else { s.wanted });
            Theirs { by, course: Course::default(), home, given: None, wrong: None }
        });
        if t.by != by {
            (t.by, t.course) = (by, Course::default());
        }
        t.course.push(at_ms, f32::from(ratio.clamp(-100, 100)) / 100.0);
    }

    /// À chaque passage : leurs portes à l'heure de leur joueur ; sa marionnette les traverse au lieu de les pousser à sa façon.
    pub fn follow(&mut self, others: &[Other]) {
        if !self.broken.is_empty() {
            for s in recent(300).iter().filter(|s| !s.broken() && self.broken.contains(&s.key)) {
                tracing::info!(target: "macca_bridge", "marionnettes : la porte {:016x} est arrachée ici aussi", s.key);
                game::tear_door(s.key);
            }
        }
        let sides = &mut self.sides;
        self.theirs.retain(|&key, t| {
            let Some(by) = others.iter().find(|o| o.id == t.by) else {
                if let (Some(_), Some(side)) = (t.given, sides.get(&key)) {
                    side.open(key, t.home);
                }
                return false;
            };
            let Some(door) = object(key) else { return false };
            if let Some(place) = game::coords(door)
                && let Some(near) = others.iter().filter(|o| distance(o.at, place) < REACH_M).min_by(|a, b| distance(a.at, place).total_cmp(&distance(b.at, place)))
            {
                game::pass_through(door, near.puppet);
            }
            let Some(&(last, end)) = t.course.0.back() else { return true };
            let wanted = t.course.at(by.shown_ms + LEAD_MS).unwrap_or(end);
            let wanted = if (wanted - t.home).abs() < 0.02 { t.home } else { wanted };
            let side = sides.entry(key).or_insert(Side { from: by.at, towards: wanted < 0.0, judge_ms: 0 });
            let seen = recent(200).into_iter().find(|s| s.key == key);
            // Le côté que donne ce point ne se sait qu'en l'essayant, une fois par porte : partie à l'envers, elle est reprise aussitôt.
            let wrong = seen.zip(t.given).filter(|(s, g)| by.shown_ms >= side.judge_ms && g.abs() > 0.1 && s.ratio * g < 0.0 && s.ratio.abs() > 0.04).map(|(s, _)| s.ratio.abs());
            t.wrong = wrong.map(|r| t.wrong.unwrap_or((by.shown_ms, r)));
            let turned = t.wrong.zip(wrong).is_some_and(|((since, had), r)| by.shown_ms > since + 60 && r > had + 0.02);
            if turned {
                (side.towards, side.judge_ms, t.wrong) = (!side.towards, by.shown_ms + TURN_MS, None);
                tracing::info!(target: "macca_bridge", "marionnettes : la porte {key:016x} s'ouvre de l'autre côté");
            }
            // Ouverte en grand, une porte se referme d'elle-même 2,5 s après : sa consigne relue, et redonnée.
            let lost = t.given.is_some_and(|g| seen.is_some_and(|s| (s.wanted.abs() - g.abs()).abs() > 0.02));
            if lost || turned || t.given.is_none_or(|g| (g - wanted).abs() >= 0.01 || (wanted == t.home && g != t.home)) {
                t.given = Some(wanted);
                side.open(key, wanted);
            }
            !(by.shown_ms > last + OVER_MS && wanted == t.home)
        });
    }
}

/// `MACCA_DOOR_BENCH=<x;y;z;x;y;z>` : je vais TURNS fois d'un point à l'autre, puis je m'écarte ; chaque porte qui bouge est notée. Avec
/// le miroir à 60 s de retard, sa marionnette refait le trajet seule.
pub fn bench(setting: &str) {
    let n: Vec<f32> = setting.split(';').filter_map(|v| v.trim().parse().ok()).collect();
    if n.len() == 6 {
        *BENCH.lock().unwrap_or_else(|e| e.into_inner()) = Some(Bench { ends: [[n[0], n[1], n[2]], [n[3], n[4], n[5]]], step_ms: 0, turns: 0, placed: false, said: Vec::new() });
        script::every_turn(tick);
    }
}
const TURNS: usize = 6;

/// Banc (`MACCA_DOOR_DRIVE=1`) : ce que je dis des portes, redit `delay_ms` plus tard comme par sa marionnette.
pub fn replay(me: Ref, her: Option<Ref>, delay_ms: u64, now_ms: u64) {
    static WORLD: Mutex<Option<(Doors, Doors, VecDeque<(u64, u64, i8)>)>> = Mutex::new(None);
    static ON: OnceLock<bool> = OnceLock::new();
    let Some(at) = game::coords(me).filter(|_| *ON.get_or_init(|| std::env::var_os("MACCA_DOOR_DRIVE").is_some())) else { return };
    let mut guard = WORLD.lock().unwrap_or_else(|e| e.into_inner());
    let (mine, hers, told) = guard.get_or_insert_with(Default::default);
    told.extend(mine.tell(at, &[], now_ms).into_iter().map(|(key, ratio)| (now_ms, key, ratio)));
    let Some(puppet) = her else { return };
    let other = Other { id: NetId { index: 1, generation: 1 }, puppet, at: game::coords(puppet).unwrap_or_default(), shown_ms: now_ms.saturating_sub(delay_ms) };
    // Par le réseau, ce qui est dit arrive 70 ms avant d'être montré.
    while let Some(&(t, key, ratio)) = told.front().filter(|(t, ..)| *t <= other.shown_ms + 70) {
        hers.arrived(other.id, key, t, ratio);
        told.pop_front();
    }
    hers.follow(&[other]);
}

/// `MACCA_DOOR_OUT=<fichier>` : à chaque passage, l'ouverture des portes à moins de 4 m de moi ou de la marionnette, et où nous sommes.
pub fn note(me: Ref, her: Option<Ref>) {
    use std::io::Write;
    static OUT: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
    let out = OUT.get_or_init(|| std::env::var("MACCA_DOOR_OUT").ok().and_then(|p| std::fs::File::create(p.trim()).ok()).map(Mutex::new));
    let (Some(out), Some(a)) = (out, game::coords(me)) else { return };
    let b = her.and_then(game::coords).unwrap_or_default();
    let mut f = out.lock().unwrap_or_else(|e| e.into_inner());
    for s in recent(200) {
        let Some(p) = object(s.key).and_then(game::coords) else { continue };
        if super::driver::flat_distance(p, a).min(super::driver::flat_distance(p, b)) < 4.0 {
            let _ = writeln!(f, "{}\t{:016x}\t{:.4}\t{:.4}\t{:x}\t{:.3}\t{:.3}\t{:.3}\t{:.3}", now_us() / 1000, s.key, s.ratio, s.wanted, s.flags, a[0], a[1], b[0], b[1]);
        }
    }
}

struct Bench {
    ends: [[f32; 3]; 2],
    step_ms: u64,
    turns: usize,
    placed: bool,
    said: Vec<(u64, f32)>,
}
static BENCH: Mutex<Option<Bench>> = Mutex::new(None);

fn tick() {
    let mut guard = BENCH.lock().unwrap_or_else(|e| e.into_inner());
    let (Some(b), Some(me)) = (guard.as_mut(), game::player_ped()) else { return };
    let now = now_us() / 1000;
    if now < 25_000 {
        return;
    }
    if game::vehicle_of(me).is_some() {
        if now >= b.step_ms + 4000 {
            b.step_ms = now;
            game::leave_vehicle(me);
        }
        return;
    }
    let Some(at) = game::coords(me) else { return };
    if !b.placed {
        if now >= b.step_ms + 4000 {
            b.step_ms = now;
            if super::driver::flat_distance(at, b.ends[0]) > 2.0 {
                game::place(me, b.ends[0], 0.0);
            } else {
                b.placed = true;
                game::unnoticed(me);
                b.step_ms = now + 8000;
                tracing::info!(target: "macca_bridge", "portes : en place en {at:.2?}");
            }
        }
        return;
    }
    if now >= b.step_ms && b.turns == TURNS {
        b.turns += 1;
        // À l'écart, du même côté, sans gêner.
        let [a, c] = b.ends;
        let away = [a[0] + (a[0] - c[0]) * 1.2 + (a[1] - c[1]) * 0.8, a[1] + (a[1] - c[1]) * 1.2 - (a[0] - c[0]) * 0.8, a[2]];
        tracing::info!(target: "macca_bridge", "portes : je m'écarte en {away:.2?}");
        game::place(me, away, std::f32::consts::PI);
    } else if now >= b.step_ms && b.turns < TURNS {
        b.turns += 1;
        b.step_ms = now + 7000;
        let goal = b.ends[b.turns % 2];
        let heading = (-(goal[0] - at[0])).atan2(goal[1] - at[1]);
        tracing::info!(target: "macca_bridge", "portes : je vais en {goal:.2?} depuis {at:.2?}");
        game::go_to(me, goal, heading, 1.0);
    }
    if std::env::var_os("MACCA_DOOR_OUT").is_some() {
        return;
    }
    for s in recent(200) {
        let last = b.said.iter_mut().find(|(k, _)| *k == s.key);
        if last.as_ref().is_some_and(|(_, r)| (r - s.ratio).abs() < 0.03) {
            continue;
        }
        let object = object(s.key);
        let place = object.and_then(game::coords);
        tracing::info!(target: "macca_bridge", "porte {:016x} : {:.3} (brute {:.3}, demandée {:.3}), drapeaux {:x}, pilote {}, modèle {:x?}, en {place:.2?}, à {:.1} m de moi",
            s.key, s.ratio, s.raw, s.wanted, s.flags, s.driver, object.and_then(game::model).and_then(crate::models::joaat_of), place.map_or(-1.0, |p| super::driver::flat_distance(p, at)));
        match last {
            Some((_, r)) => *r = s.ratio,
            None => b.said.push((s.key, s.ratio)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_door_from_the_previous_instance_is_neither_replayed_nor_announced_again() {
        let mut doors = Doors::default();
        doors.arrived(NetId::NONE, 7, 12, DOOR_BROKEN);
        doors.leave_instance();
        doors.cut_us = Some(1_000);
        assert!(doors.broken.is_empty());
        assert!(!doors.current(7, 999, false));
        assert!(!doors.current(7, 1001, true));
        // Même le dernier relevé d'une autre porte, pas encore traité au départ.
        assert!(!doors.current(8, 1000, true));
        assert!(!doors.current(8, 1002, true));
        assert!(doors.current(7, 1003, false));
        assert!(doors.current(7, 1004, true));
        doors.arrived(NetId::NONE, 8, 14, DOOR_BROKEN);
        assert!(doors.broken.contains(&8));
        assert!(!doors.previous.contains(&8));
    }

    #[test]
    fn a_course_goes_on_then_stops() {
        let mut c = Course::default();
        for (t, r) in [(1000, 0.0), (1070, 0.1), (1140, 0.2)] {
            c.push(t, r);
        }
        assert_eq!(c.at(900), Some(0.0));
        assert!((c.at(1035).unwrap() - 0.05).abs() < 1e-3);
        assert!((c.at(1210).unwrap() - 0.3).abs() < 1e-3);
        assert!(c.at(1400).unwrap() < 0.5);
        assert_eq!(c.at(2000), Some(0.2));
        c.push(1100, 0.9);
        assert_eq!(c.0.len(), 3);
    }
}
