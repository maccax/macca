//! La file d'une voix : le réseau rend les trames en désordre, en retard ou jamais ; le casque en veut une toutes les vingt millisecondes. Elle garde un peu d'avance, juste ce qu'il faut au réseau
//! du moment, et dit à chaque période quoi jouer. Une trame perdue se refait depuis la suivante quand elle est déjà là (Opus y met une copie en petit), sinon l'oreille la comble.

use std::collections::BTreeMap;

use crate::packet::{Heard, Reach, Routes};
use crate::{FRAME, FRAME_MS, RATE};

/// L'avance gardée, en millisecondes : au départ, au moins, au plus. Elle ne monte que si la ligne le demande. À quatre-vingts au plus, une ligne qui tremble de soixante millisecondes trouait un mot sur deux ;
/// à cent soixante, un sur quatre, pour vingt-cinq millisecondes de plus (examples/voyage.rs, 26/12/2026).
const START_MS: u64 = 40;
const LEAST_MS: u64 = 20;
const MOST_MS: u64 = 160;
/// Au-delà de trois trames de trou, du silence vaut mieux qu'un son inventé.
const HOLES_MAX: u32 = 3;
/// Le retard des arrivées se juge sur les cinq dernières secondes.
const MEMORY_MS: u64 = 5_000;
/// L'avance redescend de deux millisecondes par seconde ; elle remonte d'un coup.
const DOWN_EVERY_MS: u64 = 500;
/// Au-delà de l'avance voulue et de cette marge, le son a pris du retard : on saute une trame, une fois par cinquième de seconde au plus.
const LATE_MS: i64 = 40;
const SKIP_EVERY_MS: u64 = 200;
/// Prise deux secondes avant la dernière reçue, une trame ne sert plus à rien. Autant de suite, et ce ne sont pas de vieux paquets : son micro a été rouvert, et l'heure de son PC a reculé.
const OLD: i64 = 2 * RATE as i64;
const STRAYS: u32 = 3;
/// Ce qui attend, au plus : trois cents millisecondes. Un casque débranché ne lit plus rien, et ne doit pas rejouer le passé à son retour.
const KEPT_MAX: usize = 15;

/// Par où une trame est venue, et jusqu'où elle porte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct By {
    pub routes: Routes,
    pub reach: Reach,
}

/// Ce que le casque joue pendant cette période.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Play {
    /// Cette trame. `start` : un mot commence, rien de celui d'avant ne compte plus.
    Voice { start: bool, by: By, voice: Vec<u8> },
    /// Celle d'avant s'est perdue : la refaire depuis celle-ci, qui se jouera à son tour.
    Repair(Vec<u8>),
    /// Perdue ou en retard, et rien pour la refaire : le décodeur prolonge la voix.
    Hole,
    /// Personne ne parle.
    Silence,
}

struct Waiting {
    /// Elle dit elle-même qu'un mot commence.
    start: bool,
    /// Son heure au micro, déroulée, en échantillons.
    spent: i64,
    by: By,
    voice: Vec<u8>,
}

/// Les compteurs d'une voix, pour les essais et la page des mesures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count {
    pub played: u64,
    pub repaired: u64,
    pub holes: u64,
    /// Arrivées après leur tour, ou deux fois.
    pub late: u64,
    /// Sautées pour rattraper un retard.
    pub skipped: u64,
    /// Périodes prolongées pour prendre plus d'avance.
    pub stretched: u64,
}

#[derive(Default)]
pub struct Jitter {
    waiting: BTreeMap<u64, Waiting>,
    /// La dernière trame reçue, son numéro déroulé (celui du paquet repart de zéro toutes les vingt minutes).
    last: Option<u64>,
    last_clock: u32,
    /// La prochaine à jouer ; rien tant qu'on fait de l'avance.
    next: Option<u64>,
    /// Par où l'on est passé : rien de plus vieux ne se rejoue.
    floor: u64,
    /// La dernière trame jouée : son numéro, et son heure au micro.
    played: Option<(u64, i64)>,
    holes: u32,
    /// Les trous joués en attendant une trame dont on ne sait pas encore si elle est perdue.
    owed: u32,
    strays: u32,
    /// (arrivée, arrivée moins l'heure du micro) : sa largeur est l'irrégularité du réseau.
    delays: std::collections::VecDeque<(u64, i64)>,
    /// L'écart des trames les plus rapides : ce qui sépare l'horloge du micro de la nôtre.
    base_ms: i64,
    skipped_ms: u64,
    clock: Option<(u32, i64)>,
    ahead_ms: u64,
    lowered_ms: u64,
    count: Count,
}

impl Jitter {
    pub fn new() -> Jitter {
        Jitter { ahead_ms: START_MS, ..Default::default() }
    }

    pub fn count(&self) -> Count {
        self.count
    }

    pub fn ahead_ms(&self) -> u64 {
        self.ahead_ms
    }

    /// Plus rien à jouer, et rien qui attende : la voix peut s'oublier.
    pub fn idle(&self) -> bool {
        self.next.is_none() && self.waiting.is_empty()
    }

    /// Une trame arrive. Faux : elle ne servira pas, trop tard ou déjà là.
    pub fn push(&mut self, now_ms: u64, h: &Heard) -> bool {
        let mut at = self.unrolled(h.seq);
        let since = i64::from(h.clock.wrapping_sub(self.last_clock) as i32);
        if self.last.is_some_and(|last| since < -OLD || !same_microphone(at as i64 - last as i64, since)) {
            self.strays = if since > 0 { STRAYS } else { self.strays + 1 };
            if self.strays < STRAYS {
                self.count.late += 1;
                return false;
            }
            *self = Jitter { count: self.count, ahead_ms: self.ahead_ms, ..Jitter::new() };
            at = self.unrolled(h.seq);
        }
        self.strays = 0;
        if self.waiting.contains_key(&at) {
            self.count.late += 1;
            return false;
        }
        // Les plus en retard comptent aussi : ce sont elles qui disent combien d'avance il faut.
        let spent = self.measure(now_ms, h.clock);
        if at < self.floor {
            self.count.late += 1;
            return false;
        }
        if self.last.is_none_or(|l| at > l) {
            (self.last, self.last_clock) = (Some(at), h.clock);
        }
        self.waiting.insert(at, Waiting { start: h.start, spent, by: By { routes: h.routes, reach: h.reach }, voice: h.voice.to_vec() });
        while self.waiting.len() > KEPT_MAX
            && let Some((old, _)) = self.waiting.pop_first()
        {
            (self.floor, self.next, self.holes, self.owed) = (old + 1, None, 0, 0);
        }
        true
    }

    /// Un mot commence là : elle le dit, ou l'horloge a plus avancé que les numéros depuis la dernière jouée (celle qui le disait s'est perdue).
    fn starts(&self, at: u64, w: &Waiting) -> bool {
        w.start || self.played.is_some_and(|(n, spent)| w.spent - spent >= (at.saturating_sub(n) as i64 + 1) * FRAME as i64)
    }

    fn play(&mut self, at: u64, w: Waiting) -> Play {
        let start = self.starts(at, &w);
        self.played = Some((at, w.spent));
        self.count.played += 1;
        Play::Voice { start, by: w.by, voice: w.voice }
    }

    /// Le numéro déroulé le plus proche de la dernière trame reçue.
    fn unrolled(&self, seq: u16) -> u64 {
        // Loin du départ, pour qu'une trame en désordre dès le début ne passe pas sous zéro.
        let last = self.last.unwrap_or(1 << 32 | u64::from(seq));
        let step = seq.wrapping_sub(last as u16) as i16;
        last.saturating_add_signed(i64::from(step))
    }

    /// L'avance suit l'irrégularité des cinq dernières secondes. Rend l'heure de cette trame au micro, déroulée.
    fn measure(&mut self, now_ms: u64, clock: u32) -> i64 {
        let (last, mut spent) = self.clock.unwrap_or((clock, 0));
        spent += i64::from(clock.wrapping_sub(last) as i32);
        self.clock = Some((clock, spent));
        self.delays.push_back((now_ms, now_ms as i64 - spent * 1000 / i64::from(RATE)));
        while self.delays.front().is_some_and(|d| now_ms.saturating_sub(d.0) > MEMORY_MS) {
            self.delays.pop_front();
        }
        let mut all: Vec<i64> = self.delays.iter().map(|d| d.1).collect();
        all.sort_unstable();
        let at = |share: usize| all[(all.len() - 1) * share / 100];
        self.base_ms = at(5);
        let wanted = (LEAST_MS + (at(95) - at(5)).max(0) as u64).clamp(LEAST_MS, MOST_MS);
        // Peu de trames : l'avance du départ tient.
        if all.len() >= 10 {
            if wanted > self.ahead_ms {
                self.ahead_ms = wanted;
            } else if wanted < self.ahead_ms && now_ms.saturating_sub(self.lowered_ms) >= DOWN_EVERY_MS {
                (self.ahead_ms, self.lowered_ms) = (self.ahead_ms - 1, now_ms);
            }
        }
        spent
    }

    /// Une période du casque : quoi jouer maintenant.
    pub fn pull(&mut self, now_ms: u64) -> Play {
        let Some(mut next) = self.next else { return self.begin(now_ms) };
        let Some((&first, w)) = self.waiting.first_key_value() else {
            // Rien de plus neuf : en retard ou perdue, personne ne le sait encore. L'oreille comble, et la trame garde son tour.
            self.holes += 1;
            if self.holes > HOLES_MAX {
                // Il ne parle plus, ou le réseau est coupé : la prochaine trame refera son avance.
                (self.floor, self.next, self.holes, self.owed) = (next, None, 0, 0);
                return Play::Silence;
            }
            self.owed += 1;
            self.count.holes += 1;
            return Play::Hole;
        };
        // Une plus neuve est là : celles d'avant sont perdues, et les trous déjà joués en tenaient lieu.
        next += (first - next).min(u64::from(std::mem::take(&mut self.owed)));
        let (starts, behind) = (self.starts(first, w), self.behind_ms(w.spent - (first - next) as i64 * FRAME as i64, now_ms));
        let wanted = self.ahead_ms as i64;
        if first == next {
            // Un mot commence, peut-être tout de suite après le précédent : il se fait son avance, comme le premier, et sa toute première trame a encore le temps d'arriver.
            if starts {
                (self.floor, self.next, self.holes) = (self.played.map_or(next, |p| p.0 + 1), None, 0);
                return self.begin(now_ms);
            }
            // Trop de retard, et de quoi jouer après : une trame de moins ne s'entend presque pas, un retard qui dure, si.
            if behind > wanted + LATE_MS && self.waiting.contains_key(&(next + 1)) && now_ms.saturating_sub(self.skipped_ms) >= SKIP_EVERY_MS {
                self.waiting.remove(&next);
                next += 1;
                self.count.skipped += 1;
                self.skipped_ms = now_ms;
            }
        } else if behind + (FRAME_MS / 2) as i64 <= wanted && self.holes < HOLES_MAX {
            // Pas encore là, et l'avance est trop courte pour ce réseau : on l'attend une période de plus au lieu de la perdre.
            (self.floor, self.next) = (next, Some(next));
            self.holes += 1;
            self.count.stretched += 1;
            return Play::Hole;
        }
        (self.floor, self.next) = (next + 1, Some(next + 1));
        if let Some(w) = self.waiting.remove(&next) {
            self.holes = 0;
            return self.play(next, w);
        }
        if let Some(w) = self.waiting.get(&(next + 1)).filter(|w| !self.starts(next + 1, w)) {
            self.holes = 0;
            self.count.repaired += 1;
            return Play::Repair(w.voice.clone());
        }
        self.holes += 1;
        if self.holes > HOLES_MAX {
            (self.floor, self.next, self.holes) = (next, None, 0);
            return self.begin(now_ms);
        }
        self.count.holes += 1;
        Play::Hole
    }

    /// Depuis combien de temps la trame prise à cette heure du micro aurait pu arriver, au plus vite : l'avance qu'elle a prise.
    fn behind_ms(&self, spent: i64, now_ms: u64) -> i64 {
        now_ms as i64 - self.base_ms - spent * 1000 / i64::from(RATE)
    }

    /// Rien ne joue : assez d'avance pour commencer ? Autant partir de la plus fraîche qui l'ait, plutôt que de traîner un retard.
    fn begin(&mut self, now_ms: u64) -> Play {
        let ahead = self.ahead_ms as i64;
        loop {
            let mut behind = self.waiting.values().map(|w| self.behind_ms(w.spent, now_ms));
            let Some(first) = behind.next().filter(|b| *b >= ahead) else { return Play::Silence };
            if first <= ahead + LATE_MS || behind.next().is_none_or(|second| second < ahead) {
                break;
            }
            drop(behind);
            self.waiting.pop_first();
            self.count.skipped += 1;
        }
        let Some((first, w)) = self.waiting.pop_first() else { return Play::Silence };
        (self.floor, self.next, self.holes, self.owed) = (first + 1, Some(first + 1), 0, 0);
        self.play(first, w)
    }
}

/// `frames` numéros et `since` échantillons après la dernière trame reçue (négatifs : avant elle), est-ce encore le même micro ? Son horloge avance au moins autant que ses numéros : seuls les silences
/// les séparent. Rouvert ou relancé, un micro repart du numéro zéro, et son horloge suit l'heure du PC.
fn same_microphone(frames: i64, since: i64) -> bool {
    let steps = frames * FRAME as i64;
    if frames > 0 { since >= steps } else { since <= steps }
}

/// L'heure d'une trame sur l'horloge du micro, pour les essais.
pub fn clock_of(frame: u64) -> u32 {
    (frame * FRAME as u64) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un micro qui parle sans arrêt : la trame `n` porte son numéro.
    fn frame(n: u64) -> [u8; 8] {
        n.to_le_bytes()
    }

    fn number(p: &Play) -> Option<u64> {
        match p {
            Play::Voice { voice, .. } => Some(u64::from_le_bytes(voice[..].try_into().unwrap())),
            _ => None,
        }
    }

    fn push(j: &mut Jitter, now_ms: u64, seq: u16, clock: u32, start: bool, voice: &[u8]) -> bool {
        j.push(now_ms, &Heard { player: 1, seq, clock, routes: Routes::NEAR, reach: Reach::Talk, start, voice })
    }

    /// `delay(n)` : le retard de la trame n sur le réseau, ou rien si elle se perd. Rend ce que le casque a joué, période après période.
    fn run(frames: u64, first: u16, delay: impl Fn(u64) -> Option<u64>) -> (Vec<Play>, Jitter) {
        let mut arrivals: Vec<(u64, u64)> = (0..frames).filter_map(|n| Some((n * FRAME_MS + delay(n)?, n))).collect();
        arrivals.sort_unstable();
        let (mut j, mut played, mut k) = (Jitter::new(), Vec::new(), 0);
        for period in 0..frames + 30 {
            let now = period * FRAME_MS + 7;
            while k < arrivals.len() && arrivals[k].0 <= now {
                let (at, n) = arrivals[k];
                push(&mut j, at, first.wrapping_add(n as u16), clock_of(n), n == 0, &frame(n));
                k += 1;
            }
            played.push(j.pull(now));
        }
        (played, j)
    }

    #[test]
    fn a_steady_voice_plays_whole_and_in_order() {
        // Le numéro repart de zéro en route.
        let (played, j) = run(200, 65_500, |_| Some(25));
        let numbers: Vec<u64> = played.iter().filter_map(number).collect();
        assert_eq!(numbers, (0..200).collect::<Vec<_>>());
        assert_eq!(j.count(), Count { played: 200, holes: 3, ..Default::default() }, "trois trames prolongées après la dernière, puis le silence");
        assert!(j.idle());
        let wait = played.iter().position(|p| number(p).is_some()).unwrap() as u64 * FRAME_MS;
        assert!((60..=80).contains(&wait), "vingt-cinq de réseau, quarante d'avance : {wait}");
    }

    #[test]
    fn a_lost_frame_is_made_again_from_the_next_one() {
        let (played, j) = run(100, 0, |n| (n != 50).then_some(25));
        assert_eq!(j.count().played, 99);
        assert_eq!(j.count().repaired, 1);
        let at = played.iter().position(|p| matches!(p, Play::Repair(_))).unwrap();
        assert_eq!((number(&played[at - 1]), &played[at], number(&played[at + 1])), (Some(49), &Play::Repair(frame(51).to_vec()), Some(51)));
    }

    #[test]
    fn a_cut_becomes_silence_and_the_voice_comes_back() {
        let (played, j) = run(100, 0, |n| (!(40..60).contains(&n)).then_some(25));
        let numbers: Vec<u64> = played.iter().filter_map(number).collect();
        assert_eq!(numbers, (0..40).chain(60..100).collect::<Vec<_>>());
        assert!(j.count().holes <= 2 * u64::from(HOLES_MAX), "{:?}", j.count());
        assert!(played.iter().filter(|p| **p == Play::Silence).count() > 15);
    }

    #[test]
    fn frames_in_disorder_play_in_order_and_twice_is_once() {
        // Une trame sur sept arrive trente millisecondes après les autres.
        let (played, j) = run(300, 0, |n| Some(if n % 7 == 3 { 55 } else { 25 }));
        let numbers: Vec<u64> = played.iter().filter_map(number).collect();
        assert!(numbers.windows(2).all(|w| w[0] < w[1]), "jamais en arrière");
        assert!(numbers.len() >= 290, "{} jouées, {:?}", numbers.len(), j.count());
        let mut j = Jitter::new();
        for _ in 0..3 {
            push(&mut j, 0, 5, 0, true, &frame(5));
        }
        assert_eq!((j.count().late, j.waiting.len()), (2, 1));
    }

    #[test]
    fn a_rough_network_gets_more_room_and_a_calm_one_gets_it_back() {
        let rough = |n: u64| Some(25 + n * 37 % 60);
        let (_, j) = run(400, 0, rough);
        assert!((60..=MOST_MS).contains(&j.ahead_ms()), "{} ms", j.ahead_ms());
        let lost = j.count().holes + j.count().repaired + j.count().late;
        assert!(lost < 25 && j.count().stretched < 15, "{:?}", j.count());
        let (_, j) = run(3000, 0, |n| if n < 400 { rough(n) } else { Some(25) });
        assert!(j.ahead_ms() <= 30, "{} ms après cinquante secondes calmes", j.ahead_ms());
    }

    #[test]
    fn a_pause_is_not_a_loss() {
        // Il parle, se tait une seconde, reprend : le numéro continue, l'horloge a avancé.
        let mut j = Jitter::new();
        let mut played = Vec::new();
        for period in 0..200u64 {
            let now = period * FRAME_MS;
            if period < 50 {
                push(&mut j, now, period as u16, clock_of(period), period == 0, &frame(period));
            } else if (100..150).contains(&period) {
                push(&mut j, now, period as u16 - 50, clock_of(period), period == 100, &frame(period - 50));
            }
            played.push(j.pull(now));
        }
        let numbers: Vec<u64> = played.iter().filter_map(number).collect();
        assert_eq!(numbers, (0..100).collect::<Vec<_>>());
        assert!(j.count().repaired == 0 && j.count().late == 0 && j.count().holes <= 2 * u64::from(HOLES_MAX), "{:?}", j.count());
        assert!(j.ahead_ms() <= START_MS, "la pause ne compte pas comme un retard : {} ms", j.ahead_ms());
        // La trame qui annonce la reprise s'est perdue : l'horloge le dit quand même, seule cette trame manque.
        let mut j = Jitter::new();
        let mut played = Vec::new();
        for period in 0..120u64 {
            let now = period * FRAME_MS;
            if period < 20 || (61..100).contains(&period) {
                let seq = if period < 20 { period } else { period - 40 };
                push(&mut j, now, seq as u16, clock_of(period), period == 0, &frame(seq));
            }
            played.push(j.pull(now));
        }
        assert_eq!(played.iter().filter_map(number).collect::<Vec<_>>(), (0..20).chain(21..60).collect::<Vec<_>>());
    }

    /// Le réseau prend quatre-vingts millisecondes de retard d'un coup : tout ce qui arrive se joue, l'oreille comble l'attente.
    #[test]
    fn a_jump_in_the_delay_loses_nothing() {
        let (played, j) = run(100, 0, |n| Some(if n < 5 { 0 } else { 80 }));
        assert_eq!(played.iter().filter_map(number).collect::<Vec<_>>(), (0..100).collect::<Vec<_>>());
        assert_eq!((j.count().late, j.count().skipped), (0, 0), "{:?}", j.count());
    }

    /// Trois trames perdues de suite ne rallongent pas la conversation : les trous joués en attendant tiennent leur place.
    #[test]
    fn a_loss_does_not_add_delay() {
        let (played, j) = run(200, 0, |n| (!(50..53).contains(&n) && !(100..103).contains(&n)).then_some(25));
        let at = |n: u64| played.iter().position(|p| number(p) == Some(n)).unwrap() as i64 - n as i64;
        assert_eq!((at(10), at(60), at(150)), (at(10), at(10), at(10)), "{:?}", j.count());
    }

    /// Son micro rouvert, ou son programme du son relancé : ses numéros repartent de zéro, d'où qu'ils viennent. On l'entend aussitôt, même si la première trame s'est perdue ; si l'heure de son PC a reculé
    /// entre-temps, à la troisième.
    #[test]
    fn a_new_microphone_is_heard_at_once() {
        for first in [0u64, 50, 51, 15_000, 40_000, 65_500] {
            for (lost, back) in [(false, 0u64), (true, 0), (false, 600)] {
                let (mut j, mut heard) = (Jitter::new(), Vec::new());
                for period in 0..100u64 {
                    let now = period * FRAME_MS;
                    if period < 50 {
                        push(&mut j, now, (first + period) as u16, clock_of(1_000 + period), period == 0, &frame(period));
                    } else if period >= 53 && !(lost && period == 53) {
                        push(&mut j, now, (period - 53) as u16, clock_of(1_000 + period - back), period == 53, &frame(period));
                    }
                    heard.extend(number(&j.pull(now)));
                }
                let (before, after): (Vec<u64>, Vec<u64>) = heard.iter().partition(|n| **n < 50);
                assert!(before.len() >= 48 && after[0] <= 56 && after.windows(2).all(|w| w[1] == w[0] + 1) && after.len() >= 40, "depuis {first}, première perdue : {lost}, recul {back} ; {heard:?}");
            }
        }
    }

    /// La première trame arrive deux secondes et demie après les autres : elle ne se rejoue pas, et la voix en cours n'en sait rien.
    #[test]
    fn a_very_old_frame_changes_nothing() {
        let (played, j) = run(200, 0, |n| Some(if n == 0 { 2_401 } else { 25 }));
        assert_eq!(played.iter().filter_map(number).collect::<Vec<_>>(), (1..200).collect::<Vec<_>>());
        assert_eq!((j.count().late, j.count().repaired, j.count().skipped), (1, 0, 0));
    }

    /// Les deux premières trames d'un mot arrivent à l'envers, ou la première se perd : il ne commence qu'une fois.
    #[test]
    fn a_word_starts_only_once() {
        for lost in [false, true] {
            let (mut j, mut starts) = (Jitter::new(), Vec::new());
            for period in 0..60u64 {
                let now = period * FRAME_MS;
                // Dix trames, trois périodes de silence, puis le mot suivant : sa première trame a une période de retard.
                let taken: &[u64] = match period {
                    0..10 => &[period],
                    14 => &[14],
                    15 => if lost { &[15] } else { &[13, 15] },
                    16..40 => &[period],
                    _ => &[],
                };
                for &t in taken {
                    let seq = if t < 10 { t } else { t - 3 };
                    push(&mut j, now, seq as u16, clock_of(t), t == 0 || t == 13, &frame(seq));
                }
                if let p @ Play::Voice { start: true, .. } = j.pull(now) {
                    starts.extend(number(&p));
                }
            }
            assert_eq!(starts, if lost { [0, 11] } else { [0, 10] }, "première perdue : {lost}");
        }
    }

    /// Chaque trame garde son chemin, même quand la suivante, déjà là, en a un autre.
    #[test]
    fn a_frame_keeps_its_own_route() {
        let mut j = Jitter::new();
        for (n, routes) in [(0, Routes::NEAR), (1, Routes::RADIO), (2, Routes::NEAR), (2, Routes::RADIO)] {
            j.push(0, &Heard { player: 1, seq: n, clock: clock_of(u64::from(n)), routes, reach: Reach::Talk, start: n == 0, voice: &frame(u64::from(n)) });
        }
        let routes: Vec<_> = (2..5).filter_map(|p| if let Play::Voice { by, .. } = j.pull(p * FRAME_MS) { Some(by.routes) } else { None }).collect();
        assert_eq!(routes, [Routes::NEAR, Routes::RADIO, Routes::NEAR], "la trame venue deux fois ne change rien non plus");
    }

    /// Le casque débranché dix secondes : la file garde le plus frais, et la voix revient au présent.
    #[test]
    fn nobody_listens_for_a_while_and_the_past_is_not_played() {
        let mut j = Jitter::new();
        let mut first = None;
        for period in 0..600u64 {
            let now = period * FRAME_MS;
            push(&mut j, now, period as u16, clock_of(period), period == 0, &frame(period));
            assert!(j.waiting.len() <= KEPT_MAX);
            if !(20..520).contains(&period) {
                let heard = number(&j.pull(now));
                if period >= 520 && first.is_none() {
                    first = heard.map(|n| period - n);
                }
            }
        }
        assert!(first.is_some_and(|late| late <= 5), "{first:?} trames de retard au retour");
    }
}
