//! Des paquets au casque : chaque voix a sa file, son décodeur et sa place ; toutes les vingt millisecondes, leur somme pour les deux oreilles.

use opus_pure::OpusDecoder;

use crate::jitter::{By, Count, Jitter, Play};
pub use crate::mix::Place;
use crate::mix::{Device, Ear, Gains, Voice, around, center, finish, level};
use crate::packet::{Routes, heard};
use crate::{FRAME, RATE};

/// Les voix suivies à la fois, silences compris : le serveur n'en envoie que six.
const FOLLOWED: usize = 24;
/// Une voix qui n'a plus rien dit depuis ce temps s'oublie, son décodeur avec elle.
const FORGET_MS: u64 = 5_000;
/// Ce que garde chaque trame inventée d'un trou, à sa fin : elle s'éteint au lieu de bourdonner, et la dernière finit à zéro, sans claquer.
const HOLE: [f32; 3] = [0.9, 0.5, 0.0];
/// Ce qui sort d'un silence monte en cinq millisecondes, pour la même raison.
const RISE: usize = FRAME / 4;

/// Une mesure de voix plus vieille ne dit plus rien : le casque est débranché, plus rien ne joue.
const FRESH_MS: u64 = 200;
/// Le casque revient après plus longtemps : ce qui attendait est du passé.
const AWAY_MS: u64 = 500;

/// Le choix de ce joueur pour une voix : 1 telle quelle, 0 bloquée.
pub type Volume = f32;

struct Speaker {
    player: u32,
    jitter: Jitter,
    decoder: OpusDecoder,
    sound: [f32; FRAME],
    /// Par où est venue la trame qui joue : les suivantes, encore dans la file, ont peut-être un autre chemin.
    by: By,
    near: Voice,
    radio: (Device, Voice),
    call: (Device, Voice),
    holes: usize,
    /// Rien ne jouait à la période d'avant.
    quiet: bool,
    level: f32,
    /// Il parle près d'ici, et rien ne dit où.
    lost: bool,
    /// La dernière trame gardée.
    heard_ms: u64,
}

impl Speaker {
    fn new(player: u32, now_ms: u64) -> Option<Speaker> {
        Some(Speaker {
            player,
            jitter: Jitter::new(),
            decoder: OpusDecoder::new(RATE as i32, 1).ok()?,
            sound: [0.0; FRAME],
            by: By::default(),
            near: Voice::default(),
            radio: (Device::radio(), Voice::default()),
            call: (Device::phone(), Voice::default()),
            holes: 0,
            quiet: true,
            level: 0.0,
            lost: false,
            heard_ms: now_ms,
        })
    }
}

pub struct Listener {
    speakers: Vec<Speaker>,
    /// Combien de mètres pour chuchoter, parler, crier : les réglages du serveur.
    pub reaches: crate::choose::Reaches,
    sum: Box<[[f32; 2]; FRAME]>,
    /// La dernière période jouée.
    turned_ms: u64,
}

impl Default for Listener {
    fn default() -> Listener {
        Listener { speakers: Vec::new(), reaches: Default::default(), sum: Box::new([[0.0; 2]; FRAME]), turned_ms: 0 }
    }
}

impl Listener {
    /// Un lot du serveur.
    pub fn receive(&mut self, now_ms: u64, batch: &[u8]) {
        self.speakers.retain(|s| !s.jitter.idle() || now_ms.saturating_sub(s.heard_ms) < FORGET_MS);
        for h in heard(batch) {
            let Some(s) = self.speaker(h.player, now_ms) else { continue };
            if s.jitter.push(now_ms, &h) {
                s.heard_ms = now_ms;
            }
        }
    }

    /// Celui-là, suivi depuis longtemps ou depuis maintenant. Toutes les places prises : celui qui s'est tu le premier rend la sienne ; aucun ne s'est tu : rien.
    fn speaker(&mut self, player: u32, now_ms: u64) -> Option<&mut Speaker> {
        let known = self.speakers.iter().position(|s| s.player == player);
        let at = match known {
            Some(at) => at,
            None => {
                if self.speakers.len() >= FOLLOWED {
                    let quiet = self.speakers.iter().enumerate().filter(|(_, s)| s.jitter.idle()).min_by_key(|(_, s)| s.heard_ms).map(|(i, _)| i)?;
                    self.speakers.swap_remove(quiet);
                }
                self.speakers.push(Speaker::new(player, now_ms)?);
                self.speakers.len() - 1
            }
        };
        self.speakers.get_mut(at)
    }

    /// Une période du casque. `place` : où est celui qui parle, rien s'il n'est pas là ; `volume` : ce que ce joueur a choisi pour lui.
    pub fn turn(&mut self, now_ms: u64, ear: &Ear, place: impl Fn(u32) -> Option<Place>, volume: impl Fn(u32) -> Volume, out: &mut [[f32; 2]; FRAME]) {
        self.sum.fill([0.0; 2]);
        if now_ms.saturating_sub(self.turned_ms) > AWAY_MS {
            self.speakers.clear();
        }
        self.turned_ms = now_ms;
        for s in &mut self.speakers {
            let mut begins = s.quiet;
            let decoded = match s.jitter.pull(now_ms) {
                Play::Voice { start, by, voice } => {
                    (s.holes, s.by) = (0, by);
                    if start {
                        // Son encodeur est reparti de zéro à ce mot : le décodeur et les filtres aussi, sinon sa première syllabe a la couleur du mot d'avant.
                        begins = true;
                        let _ = s.decoder.reset_state();
                        (s.radio.0, s.call.0) = (Device::radio(), Device::phone());
                    }
                    s.decoder.decode(&voice, FRAME, &mut s.sound)
                }
                Play::Repair(next) => {
                    s.holes = 0;
                    // Une copie abîmée : la voix se prolonge, au lieu d'un trou net.
                    s.decoder.decode_fec(&next, FRAME, &mut s.sound).or_else(|_| s.decoder.decode(&[], FRAME, &mut s.sound))
                }
                Play::Hole => {
                    let made = s.decoder.decode(&[], FRAME, &mut s.sound);
                    let (from, to) = (if s.holes == 0 { 1.0 } else { HOLE[(s.holes - 1).min(2)] }, HOLE[s.holes.min(2)]);
                    s.sound.iter_mut().enumerate().for_each(|(i, x)| *x *= from + (to - from) * (i + 1) as f32 / FRAME as f32);
                    s.holes += 1;
                    made
                }
                Play::Silence => {
                    (s.level, s.lost, s.holes, s.quiet) = (0.0, false, 0, true);
                    continue;
                }
            };
            if decoded.is_err() {
                s.sound.fill(0.0);
            }
            s.quiet = false;
            let wanted = volume(s.player).clamp(0.0, 2.0);
            let through = |route: Routes, gains: Gains| if s.by.routes.has(route) { gains } else { Gains::default() };
            let here = place(s.player);
            s.lost = s.by.routes.has(Routes::NEAR) && here.is_none() && wanted > 0.0;
            let near = here.map(|p| around(ear, p.at, self.reaches.of(s.by.reach), p.wall)).unwrap_or_default();
            let (near, radio, call) = (through(Routes::NEAR, near.times(wanted)), through(Routes::RADIO, center(wanted)), through(Routes::CALL, center(wanted)));
            // Bloqué, ou trop loin : il ne parle ni à l'écran, ni avec ses lèvres.
            s.level = if [near, radio, call].iter().all(|g| g.silent()) { 0.0 } else { level(&s.sound) };
            if begins {
                s.sound[..RISE].iter_mut().enumerate().for_each(|(i, x)| *x *= i as f32 / RISE as f32);
                s.near.begin(near);
                s.radio.1.begin(radio);
                s.call.1.begin(call);
            }
            s.near.add(&s.sound, near, &mut self.sum);
            // Un chemin qui se ferme s'éteint pendant une trame, comme un volume qui baisse.
            for (to, (device, voice)) in [(radio, &mut s.radio), (call, &mut s.call)] {
                if !voice.silent(to) {
                    let mut sound = s.sound;
                    device.turn(&mut sound);
                    voice.add(&sound, to, &mut self.sum);
                }
            }
        }
        finish(&mut self.sum);
        out.copy_from_slice(&*self.sum);
    }

    /// Ceux qui parlent en ce moment, à quel niveau et par où : les lèvres de leur personnage, et le témoin à l'écran. À zéro : il attend une place.
    pub fn speaking(&self, now_ms: u64) -> impl Iterator<Item = (u32, f32, Routes)> {
        let fresh = now_ms.saturating_sub(self.turned_ms) < FRESH_MS;
        self.speakers.iter().filter(move |s| fresh && (s.level > 0.0 || s.lost)).map(|s| (s.player, s.level, s.by.routes))
    }

    pub fn count(&self, player: u32) -> Option<Count> {
        self.speakers.iter().find(|s| s.player == player).map(|s| s.jitter.count())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packet::{Batch, Heard, Reach, Spoken};
    use crate::speak::Mouth;

    const EAR: Ear = Ear { at: [0.0; 3], right: [1.0, 0.0, 0.0] };

    /// Une voix fabriquée : une note de gorge et ses harmoniques, qui monte, descend et fait des syllabes.
    fn speech(period: u64) -> [f32; FRAME] {
        std::array::from_fn(|i| {
            let t = (period * FRAME as u64 + i as u64) as f32 / RATE as f32;
            let note = 120.0 * t + 6.0 * (std::f32::consts::TAU * 0.7 * t).sin();
            let syllable = (std::f32::consts::TAU * 4.0 * t).sin().max(-0.6) * 0.5 + 0.5;
            let voice: f32 = (1..12).map(|h| (std::f32::consts::TAU * note * h as f32).sin() / h as f32).sum();
            voice * 0.18 * syllable
        })
    }

    /// Ce que le micro a pris et ce que le casque a joué, avec ce réseau entre les deux.
    fn call(periods: u64, delay: impl Fn(u64) -> Option<u64>, routes: Routes) -> (Vec<f32>, Vec<[f32; 2]>, Listener) {
        let (mut mouth, mut ears) = (Mouth::new(0).unwrap(), Listener::default());
        let (mut said, mut played, mut road) = (Vec::new(), Vec::new(), Vec::new());
        for period in 0..periods {
            let now = period * 20;
            let sound = speech(period);
            said.extend(sound);
            // La trame n'est pleine qu'à la fin de sa période.
            if let (Some(bytes), Some(late)) = (mouth.frame(&sound, true, routes, Reach::Talk), delay(period)) {
                road.push((now + 20 + late, bytes));
            }
            road.sort_by_key(|r| r.0);
            while road.first().is_some_and(|r| r.0 <= now) {
                let (at, bytes) = road.remove(0);
                let s = Spoken::read(&bytes).unwrap();
                let mut batch = Batch::default();
                assert!(batch.push(&Heard { player: 7, seq: s.seq, clock: s.clock, routes: s.routes, reach: s.reach, start: s.start, voice: s.voice }));
                ears.receive(at, &batch.bytes);
            }
            let mut out = [[0.0; 2]; FRAME];
            ears.turn(now, &EAR, |s| (s == 7).then_some(Place { at: [0.0, 1.0, 0.0], wall: 0.0 }), |_| 1.0, &mut out);
            played.extend(out);
        }
        (said, played, ears)
    }

    /// Le retard entre les deux, en échantillons, et leur ressemblance (1 : le même son).
    fn compare(said: &[f32], played: &[[f32; 2]]) -> (usize, f32) {
        let heard: Vec<f32> = played.iter().map(|p| p[0]).collect();
        let (from, long) = (RATE as usize, RATE as usize / 2);
        let alike = |late: usize| {
            let (a, b) = (&said[from..from + long], &heard[from + late..from + late + long]);
            let of = |x: &[f32], y: &[f32]| x.iter().zip(y).map(|(p, q)| p * q).sum::<f32>();
            of(a, b) / (of(a, a) * of(b, b)).sqrt().max(1e-9)
        };
        let rough = (0..12_000).step_by(24).max_by(|&a, &b| alike(a).total_cmp(&alike(b))).unwrap();
        let best = (rough.saturating_sub(24)..rough + 24).max_by(|&a, &b| alike(a).total_cmp(&alike(b))).unwrap();
        (best, alike(best))
    }

    #[test]
    fn a_voice_arrives_clear_and_in_time() {
        let (said, played, ears) = call(150, |_| Some(25), Routes::NEAR);
        let (late, alike) = compare(&said, &played);
        let ms = late as f32 * 1000.0 / RATE as f32;
        println!("retard {ms:.1} ms, ressemblance {alike:.3}");
        // Opus garde la voix, pas la forme exacte de l'onde.
        assert!(alike > 0.8, "{alike}");
        // Vingt pour remplir la trame, vingt-cinq de réseau, quarante d'avance, six et demie d'Opus, et l'attente de la période.
        assert!((80.0..=120.0).contains(&ms), "{ms} ms");
        assert_eq!(ears.count(7).unwrap().holes, 0);
        assert!(ears.speaking(150 * 20).any(|(s, level, by)| s == 7 && level > 0.05 && by.has(Routes::NEAR)));
        assert_eq!(ears.speaking(150 * 20 + 500).count(), 0, "le casque débranché, plus personne ne parle à l'écran");
    }

    #[test]
    fn a_bad_network_is_still_understood() {
        // Une trame sur douze se perd, et le retard varie de trente millisecondes.
        let (said, played, ears) = call(150, |n| (n % 12 != 5).then_some(25 + n * 13 % 30), Routes::NEAR);
        let (_, alike) = compare(&said, &played);
        let count = ears.count(7).unwrap();
        println!("ressemblance {alike:.3}, {count:?}");
        assert!(alike > 0.7, "{alike}, {count:?}");
        assert!(count.repaired >= 8 && count.holes <= 6, "{count:?}");
    }

    #[test]
    fn blocked_means_silent_and_a_radio_needs_no_place() {
        let (mut mouth, mut ears) = (Mouth::new(0).unwrap(), Listener::default());
        let mut sums = [0.0f32; 3];
        for (k, (routes, near, volume)) in [(Routes::NEAR, true, 0.0), (Routes::NEAR, false, 1.0), (Routes::RADIO, false, 1.0)].into_iter().enumerate() {
            for period in 0..40u64 {
                let now = k as u64 * 10_000 + period * 20;
                let bytes = mouth.frame(&speech(period), true, routes, Reach::Talk).unwrap();
                let s = Spoken::read(&bytes).unwrap();
                let mut batch = Batch::default();
                batch.push(&Heard { player: 7 + k as u32, seq: s.seq, clock: s.clock, routes: s.routes, reach: s.reach, start: period == 0, voice: s.voice });
                ears.receive(now, &batch.bytes);
                let mut out = [[0.0; 2]; FRAME];
                ears.turn(now, &EAR, |_| near.then_some(Place { at: [1.0, 0.0, 0.0], wall: 0.0 }), |_| volume, &mut out);
                sums[k] += out.iter().map(|p| p[0].abs() + p[1].abs()).sum::<f32>();
            }
        }
        assert!(sums[0] == 0.0 && sums[1] == 0.0 && sums[2] > 100.0, "bloquée, trop loin, à la radio : {sums:?}");
    }

    /// Une période, avec cette voix seule autour du joueur, à un mètre et à ce volume.
    fn one(ears: &mut Listener, now: u64, volume: f32) -> [[f32; 2]; FRAME] {
        let mut out = [[0.0; 2]; FRAME];
        ears.turn(now, &EAR, |_| Some(Place { at: [0.0, 1.0, 0.0], wall: 0.0 }), |_| volume, &mut out);
        out
    }

    fn give(ears: &mut Listener, now: u64, player: u32, bytes: &[u8]) {
        let s = Spoken::read(bytes).unwrap();
        let mut batch = Batch::default();
        batch.push(&Heard { player, seq: s.seq, clock: s.clock, routes: s.routes, reach: s.reach, start: s.start, voice: s.voice });
        ears.receive(now, &batch.bytes);
    }

    /// Coupée net au milieu d'une voyelle, la voix s'éteint jusqu'à zéro ; et bloquée pendant une pause, le mot suivant n'est pas entendu du tout.
    #[test]
    fn nothing_clicks_and_nothing_leaks() {
        // Coupée à seize endroits d'une syllabe : la dernière milliseconde tombe parfois entre deux battements de la gorge, et n'aurait rien dit.
        for stop in 40..56u64 {
            let (mut mouth, mut ears) = (Mouth::new(0).unwrap(), Listener::default());
            let mut played: Vec<[f32; 2]> = Vec::new();
            for period in 0..90u64 {
                if period < stop {
                    give(&mut ears, period * 20, 7, &mouth.frame(&speech(period), true, Routes::NEAR, Reach::Talk).unwrap());
                }
                played.extend(one(&mut ears, period * 20, 1.0));
            }
            let last = played.iter().rposition(|p| p[0] != 0.0).unwrap();
            let loudest = |ago: usize| played[last + 1 - ago..=last].iter().map(|p| p[0].abs()).fold(0.0, f32::max);
            let (step, frame) = (loudest(48), loudest(FRAME));
            assert!(step < frame * 0.15, "coupée à {stop}, la marche vers le silence : {step} au bout d'une trame à {frame}");
        }
        // Un mot entendu, puis il est bloqué : du mot suivant, rien.
        let (mut mouth, mut ears) = (Mouth::new(0).unwrap(), Listener::default());
        for period in 0..80u64 {
            if period < 40 {
                give(&mut ears, period * 20, 7, &mouth.frame(&speech(period), true, Routes::NEAR, Reach::Talk).unwrap());
            }
            one(&mut ears, period * 20, 1.0);
        }
        assert!(!mouth.frame(&speech(80), false, Routes::NEAR, Reach::Talk).is_none_or(|b| b.is_empty()));
        let mut leaked = 0.0f32;
        for period in 100..140u64 {
            give(&mut ears, period * 20, 7, &mouth.frame(&speech(period), true, Routes::NEAR, Reach::Talk).unwrap());
            leaked += one(&mut ears, period * 20, 0.0).iter().map(|p| p[0].abs()).sum::<f32>();
        }
        assert_eq!(leaked, 0.0);
    }

    /// Une phrase finie pendant que le casque était débranché ne se rejoue pas à son retour.
    #[test]
    fn what_was_said_while_nobody_listened_is_gone() {
        let (mut mouth, mut ears) = (Mouth::new(0).unwrap(), Listener::default());
        for period in 0..30u64 {
            give(&mut ears, period * 20, 7, &mouth.frame(&speech(period), true, Routes::NEAR, Reach::Talk).unwrap());
            if period < 20 {
                one(&mut ears, period * 20, 1.0);
            }
        }
        let back: f32 = (0..50u64).flat_map(|k| one(&mut ears, 10_000 + k * 20, 1.0)).map(|p| p[0].abs()).sum();
        assert_eq!(back, 0.0);
    }

    /// Il parle tout près, mais une foule muette a pris les places : il se dit quand même, à zéro, et le jeu le place d'abord. Bloqué, il ne demande rien.
    #[test]
    fn a_voice_without_a_place_asks_for_one() {
        for (volume, wanted) in [(1.0, vec![(7, 0.0, Routes::NEAR)]), (0.0, vec![])] {
            let (mut mouth, mut ears) = (Mouth::new(0).unwrap(), Listener::default());
            let mut out = [[0.0; 2]; FRAME];
            for period in 0..20u64 {
                give(&mut ears, period * 20, 7, &mouth.frame(&speech(period), true, Routes::NEAR, Reach::Talk).unwrap());
                ears.turn(period * 20, &EAR, |_| None, |_| volume, &mut out);
            }
            assert_eq!(ears.speaking(19 * 20).collect::<Vec<_>>(), wanted);
        }
    }

    /// Vingt-quatre bavards qui se sont tus ne gardent pas leur place à un vingt-cinquième.
    #[test]
    fn a_new_voice_takes_the_place_of_a_silent_one() {
        let (mut mouth, mut ears) = (Mouth::new(0).unwrap(), Listener::default());
        let word: Vec<Vec<u8>> = (0..10).map(|p| mouth.frame(&speech(p), true, Routes::NEAR, Reach::Talk).unwrap()).collect();
        for player in 0..30u32 {
            let start = u64::from(player / 6) * 500;
            for (k, bytes) in word.iter().enumerate() {
                give(&mut ears, start + k as u64 * 20, player, bytes);
                one(&mut ears, start + k as u64 * 20, 1.0);
            }
            for k in 10..20 {
                one(&mut ears, start + k * 20, 1.0);
            }
        }
        assert_eq!(ears.speakers.len(), FOLLOWED);
        assert!(ears.count(29).is_some_and(|c| c.played == 10), "{:?}", ears.count(29));
    }

    #[test]
    fn a_flood_of_speakers_is_bounded() {
        let mut ears = Listener::default();
        for player in 0..500u32 {
            let mut batch = Batch::default();
            batch.push(&Heard { player, seq: 0, clock: 0, routes: Routes::NEAR, reach: Reach::Talk, start: true, voice: &[1, 2, 3, 4] });
            ears.receive(0, &batch.bytes);
        }
        assert_eq!(ears.speakers.len(), FOLLOWED);
        let mut out = [[0.0; 2]; FRAME];
        (0..20).for_each(|p| ears.turn(p * 20, &EAR, |_| None, |_| 1.0, &mut out));
        ears.receive(6_000, &[]);
        assert!(ears.speakers.is_empty(), "tues depuis cinq secondes");
    }
}
