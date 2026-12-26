//! Qui entend qui : le serveur le décide, avec les places qu'il connaît, sans jamais écouter les voix. Chacun reçoit les plus fortes autour de lui, et celles de sa radio ou de son appel.

use std::cmp::Ordering;

use crate::VOICES;
use crate::mix::loudness;
use crate::packet::{Reach, Routes};

/// Une voix gardée au moins ce temps : sans quoi deux voix de même force se couperaient l'une l'autre sans arrêt.
const HOLD_MS: u64 = 250;
/// Une autre doit être plus forte de trois décibels pour prendre sa place.
const LOUDER: f32 = 1.41;
/// Au plus tant de places passent d'abord à la radio et aux appels ; les autres se gagnent au plus fort.
const DEVICES: usize = 2;
/// On entre dans la portée un peu avant son bout, on en sort à son bout : au bord, elle ne hachure pas.
const ENTER: f32 = 0.95;
/// Celui qu'on entendait garde cette marge un instant : une de ses trames s'est peut-être perdue.
const REMEMBER_MS: u64 = 500;
/// Les trames d'un joueur gardées d'un tour à l'autre : le réseau en rend parfois plusieurs d'un coup, et un serveur chargé peut tourner cent millisecondes en retard.
pub const FRAMES: usize = 6;

/// Jusqu'où porte chaque façon de parler, en mètres : un réglage du serveur.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reaches {
    pub whisper_m: f32,
    pub talk_m: f32,
    pub shout_m: f32,
}

impl Default for Reaches {
    fn default() -> Reaches {
        Reaches { whisper_m: 3.0, talk_m: 12.0, shout_m: 30.0 }
    }
}

impl Reaches {
    /// La plus longue des trois : un serveur les règle comme il veut.
    pub fn farthest(&self) -> f32 {
        self.shout_m.max(self.talk_m).max(self.whisper_m)
    }

    pub fn of(&self, reach: Reach) -> f32 {
        match reach {
            Reach::Whisper => self.whisper_m,
            Reach::Talk => self.talk_m,
            Reach::Shout => self.shout_m,
        }
    }
}

/// À cette distance, l'entend-il ? `already` : il l'entendait à l'instant.
pub fn within(distance_m: f32, reach_m: f32, already: bool) -> bool {
    distance_m < reach_m * if already { 1.0 } else { ENTER }
}

/// Quelqu'un qui parle, et que ce joueur a le droit d'entendre.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Candidate {
    pub speaker: u32,
    /// Par où il a le droit de l'entendre ; jamais vide.
    pub routes: Routes,
    /// Le même droit, trame par trame : deux qui se suivent n'ont pas toujours le même chemin.
    pub frames: [Routes; FRAMES],
    /// Son volume près de lui ([`near`]) ; 0 s'il ne vient que par la radio ou un appel.
    pub loudness: f32,
    rank: Rank,
}

/// Ce qui la range parmi les autres, compté une fois par tour : trier relirait sinon les voix gardées des centaines de fois.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Rank {
    /// Un appel, puis la radio, puis les gens autour.
    device: u8,
    held: bool,
    strength: f32,
    since: u64,
}

impl Candidate {
    pub fn new(speaker: u32) -> Candidate {
        Candidate { speaker, ..Default::default() }
    }

    /// La trame `k` lui vient par ce chemin.
    pub fn may(&mut self, k: usize, route: Routes, loudness: f32) {
        self.routes = self.routes.with(route);
        if let Some(f) = self.frames.get_mut(k) {
            *f = f.with(route);
        }
        self.loudness = self.loudness.max(loudness);
    }
}

/// Les `n` premières en tête, dans l'ordre ; les autres derrière, comme elles viennent.
fn foremost<T>(all: &mut [T], n: usize, order: impl Fn(&T, &T) -> Ordering) {
    if (1..all.len()).contains(&n) {
        all.select_nth_unstable_by(n - 1, &order);
    }
    let n = n.min(all.len());
    all[..n].sort_unstable_by(order);
}

/// Le volume d'une voix du monde, si elle porte jusqu'à lui.
pub fn near(distance_m: f32, reach_m: f32, already: bool) -> Option<f32> {
    within(distance_m, reach_m, already).then(|| loudness(distance_m, reach_m))
}

#[derive(Clone, Copy, Debug)]
struct Kept {
    speaker: u32,
    since: u64,
    last: u64,
}

/// Les voix qu'un joueur entend en ce moment.
#[derive(Clone, Debug, Default)]
pub struct Choice {
    kept: Vec<Kept>,
}

impl Choice {
    /// L'entendait-il à l'instant ?
    pub fn hears(&self, speaker: u32, now_ms: u64) -> bool {
        self.kept.iter().any(|k| k.speaker == speaker && now_ms.saturating_sub(k.last) <= REMEMBER_MS)
    }

    /// Range les voix retenues en tête de `candidates`, et rend combien : `most` au plus, moins quand sa connexion manque de place.
    pub fn turn(&mut self, now_ms: u64, candidates: &mut [Candidate], most: usize) -> usize {
        self.kept.retain(|k| now_ms.saturating_sub(k.last) <= REMEMBER_MS);
        for c in candidates.iter_mut() {
            let since = self.kept.iter().find(|k| k.speaker == c.speaker).map(|k| k.since);
            c.rank = Rank {
                device: u8::from(c.routes.has(Routes::RADIO)) + 2 * u8::from(c.routes.has(Routes::CALL)),
                held: since.is_some_and(|s| now_ms.saturating_sub(s) < HOLD_MS),
                strength: c.loudness * if since.is_some() { LOUDER } else { 1.0 },
                since: since.unwrap_or(u64::MAX),
            };
        }
        // Celles qui viennent de commencer, puis les plus fortes.
        let order = |a: &Candidate, b: &Candidate| {
            let (x, y) = (a.rank, b.rank);
            (y.held, y.strength).partial_cmp(&(x.held, x.strength)).unwrap_or(Ordering::Equal).then(x.since.cmp(&y.since)).then(a.speaker.cmp(&b.speaker))
        };
        foremost(candidates, DEVICES, |a, b| b.rank.device.cmp(&a.rank.device).then_with(|| order(a, b)));
        let first = candidates.iter().take(DEVICES).filter(|c| c.rank.device > 0).count();
        let taken = candidates.len().min(most).min(VOICES);
        // Le reste au plus fort ; une radio de trop n'y vient qu'après les voix du monde.
        let late = |c: &Candidate| c.rank.device > 0 && c.loudness == 0.0;
        foremost(&mut candidates[first..], taken.saturating_sub(first), |a, b| late(a).cmp(&late(b)).then_with(|| order(a, b)));
        for c in &candidates[..taken] {
            match self.kept.iter_mut().find(|k| k.speaker == c.speaker) {
                Some(k) => k.last = now_ms,
                None => self.kept.push(Kept { speaker: c.speaker, since: now_ms, last: now_ms }),
            }
        }
        // Celui qui parle encore et n'est plus retenu a perdu sa place ; celui qui n'a rien dit à ce tour la garde un instant.
        self.kept.retain(|k| k.last == now_ms || !candidates.iter().any(|c| c.speaker == k.speaker));
        taken
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice(speaker: u32, loudness: f32) -> Candidate {
        Candidate { speaker, routes: Routes::NEAR, loudness, ..Default::default() }
    }

    fn chosen(c: &mut Choice, now_ms: u64, mut all: Vec<Candidate>, most: usize) -> Vec<u32> {
        let taken = c.turn(now_ms, &mut all, most);
        let mut some: Vec<u32> = all[..taken].iter().map(|c| c.speaker).collect();
        some.sort_unstable();
        some
    }

    #[test]
    fn a_crowd_leaves_the_six_loudest() {
        let all: Vec<Candidate> = (0..40).map(|i| voice(i, (i * 17 % 40) as f32 / 40.0)).collect();
        let mut best = all.clone();
        best.sort_by(|a, b| b.loudness.total_cmp(&a.loudness));
        let mut best: Vec<u32> = best[..6].iter().map(|c| c.speaker).collect();
        best.sort_unstable();
        assert_eq!(chosen(&mut Choice::default(), 0, all.clone(), 6), best);
        assert_eq!(chosen(&mut Choice::default(), 0, all.clone(), 3).len(), 3, "moins de place, moins de voix");
        assert_eq!(chosen(&mut Choice::default(), 0, all, 60).len(), VOICES, "jamais plus de six");
    }

    #[test]
    fn a_voice_is_not_cut_for_one_as_loud() {
        let mut c = Choice::default();
        assert_eq!(chosen(&mut c, 0, vec![voice(1, 0.5), voice(2, 0.4)], 1), [1]);
        assert_eq!(chosen(&mut c, 100, vec![voice(1, 0.5), voice(2, 0.9)], 1), [1], "elle vient de commencer");
        assert_eq!(chosen(&mut c, 400, vec![voice(1, 0.5), voice(2, 0.6)], 1), [1], "à peine plus forte");
        assert_eq!(chosen(&mut c, 500, vec![voice(1, 0.5), voice(2, 0.9)], 1), [2]);
        assert!(c.hears(2, 500) && !c.hears(1, 500));
        assert_eq!(chosen(&mut c, 520, vec![voice(1, 0.5)], 1), [1], "partie, sa place est libre aussitôt");
    }

    #[test]
    fn a_call_and_a_radio_go_first_but_do_not_take_everything() {
        let device = |speaker, routes| Candidate { speaker, routes, ..Default::default() };
        let mut all: Vec<Candidate> = (10..20).map(|i| voice(i, 1.0)).collect();
        all.extend([device(1, Routes::RADIO), device(2, Routes::CALL), device(3, Routes::RADIO), device(4, Routes::RADIO)]);
        let got = chosen(&mut Choice::default(), 0, all, 6);
        assert!(got.contains(&2) && got.contains(&1), "{got:?}");
        assert_eq!(got.iter().filter(|s| **s < 10).count(), 2, "les gens autour gardent quatre places : {got:?}");
        assert_eq!(chosen(&mut Choice::default(), 0, vec![device(1, Routes::RADIO), device(3, Routes::RADIO), device(4, Routes::RADIO), voice(10, 0.1)], 6), [1, 3, 4, 10], "s'il y a de la place, tout passe");
    }

    #[test]
    fn a_voice_at_the_edge_does_not_stutter() {
        assert!(near(11.0, 12.0, false).is_some() && near(11.6, 12.0, false).is_none());
        assert!(near(11.6, 12.0, true).is_some() && near(12.0, 12.0, true).is_none());
        // Une de ses trames se perd pendant qu'un autre parle : il reste entendu un instant, sans prendre de place ; puis il est oublié.
        let mut c = Choice::default();
        chosen(&mut c, 0, vec![voice(1, 0.1)], 6);
        assert_eq!(chosen(&mut c, 20, vec![voice(2, 0.5)], 1), [2]);
        assert!(c.hears(1, 20) && c.hears(1, 500) && !c.hears(1, 501));
        let r = Reaches::default();
        assert_eq!((r.of(Reach::Whisper), r.of(Reach::Talk), r.of(Reach::Shout)), (3.0, 12.0, 30.0));
        assert!(near(f32::NAN, 12.0, true).is_none());
    }
}
