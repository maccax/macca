//! Le relais des voix : il reçoit la trame de chacun et la rend à ceux qui ont le droit de l'entendre, toutes les vingt millisecondes. Il ne décode rien, ne garde rien. Le même code tourne dans
//! le serveur de jeu, ou seul sur une autre machine : il ne connaît que des numéros de joueurs, leurs places et leurs canaux, que le serveur de jeu lui dit.

use rustc_hash::FxHashMap;

use crate::choose::{Candidate, Choice, FRAMES, Reaches, near};
use crate::packet::{Batch, Heard, Reach, Routes, Spoken};
use crate::{FRAME_MS, VOICES};

/// Une trame arrive toutes les vingt millisecondes ; de quoi en absorber quelques-unes venues ensemble. Au-delà, le surplus se jette.
const BURST: u64 = 12;
/// Le droit à une trame de plus revient un peu plus vite que la cadence d'une voix : deux horloges ne battent jamais tout à fait ensemble.
const EARN_MS: u64 = FRAME_MS - 1;
/// Au-delà de tant de canaux de radio ouverts à la fois, les plus anciens restent, le reste est refusé.
pub const RADIOS: usize = 8;

struct Frame {
    seq: u16,
    clock: u32,
    start: bool,
    voice: Vec<u8>,
    /// Par où elle passe, avec les droits de l'instant où elle est arrivée : ce qu'il change avant le tour ne vaut que pour les suivantes.
    routes: Routes,
    reach: Reach,
    radio: Option<u32>,
    call: Option<u32>,
}

struct Player {
    at: Option<([f32; 3], u32)>,
    /// Ses radios : le canal, et s'il a le droit d'y parler.
    radios: Vec<(u32, bool)>,
    /// Le canal où il parle quand il tient sa touche.
    talks_on: Option<u32>,
    call: Option<u32>,
    muted: bool,
    /// Les voix qu'il peut recevoir : moins quand sa connexion manque de place.
    most: usize,
    choice: Choice,
    credit: u64,
    credit_ms: u64,
    // Ses trames du moment.
    frames: Vec<Frame>,
}

/// Ce que le relais a fait, pour la page des mesures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count {
    pub received: u64,
    /// Illisibles, trop nombreuses, ou d'un joueur muet ou inconnu.
    pub refused: u64,
    pub batches: u64,
    /// Une voix entendue par dix joueurs en compte dix ; `bytes` : leurs octets.
    pub voices: u64,
    pub bytes: u64,
}

/// Ses tables se lisent des milliers de fois par tour ; leurs clés, des numéros donnés par le serveur, se passent d'une empreinte à toute épreuve, qui prenait plus que le reste.
#[derive(Default)]
pub struct Relay {
    players: FxHashMap<u32, Player>,
    pub reaches: Reaches,
    count: Count,
    // Gardés d'un tour à l'autre pour ne rien réserver.
    cells: FxHashMap<(u32, i32, i32), Vec<u32>>,
    /// Qui écoute chaque radio, et chaque appel ; comptés seulement quand quelqu'un y parle.
    radios: FxHashMap<u32, Vec<u32>>,
    calls: FxHashMap<u32, Vec<u32>>,
    wanted: FxHashMap<u32, Vec<Candidate>>,
    batch: Batch,
}

/// Vide les listes sans rendre leur place, et oublie celles qui n'ont pas servi au tour d'avant.
fn start_over<K: std::hash::Hash + Eq>(lists: &mut FxHashMap<K, Vec<u32>>) {
    lists.retain(|_, all| !all.is_empty());
    lists.values_mut().for_each(Vec::clear);
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f32>().sqrt()
}

impl Relay {
    pub fn count(&self) -> Count {
        self.count
    }

    pub fn enter(&mut self, player: u32) {
        self.players.insert(
            player,
            Player {
                at: None,
                radios: Vec::new(),
                talks_on: None,
                call: None,
                muted: false,
                most: VOICES,
                choice: Choice::default(),
                credit: BURST,
                credit_ms: 0,
                frames: Vec::new(),
            },
        );
    }

    pub fn leave(&mut self, player: u32) {
        self.players.remove(&player);
    }

    /// Où il est, et dans quelle instance ; rien : on n'entend personne de près, et personne ne l'entend.
    pub fn place(&mut self, player: u32, at: Option<([f32; 3], u32)>) {
        if let Some(p) = self.players.get_mut(&player) {
            p.at = at.filter(|(at, _)| at.iter().all(|x| x.is_finite()));
        }
    }

    /// Faux : trop de radios à la fois.
    pub fn radio(&mut self, player: u32, channel: u32, may_talk: bool) -> bool {
        let Some(p) = self.players.get_mut(&player) else { return false };
        if let Some(r) = p.radios.iter_mut().find(|r| r.0 == channel) {
            r.1 = may_talk;
            return true;
        }
        let room = p.radios.len() < RADIOS;
        if room {
            p.radios.push((channel, may_talk));
        }
        room
    }

    pub fn leave_radio(&mut self, player: u32, channel: u32) {
        if let Some(p) = self.players.get_mut(&player) {
            p.radios.retain(|r| r.0 != channel);
        }
    }

    /// Le canal de sa touche de radio.
    pub fn talks_on(&mut self, player: u32, channel: Option<u32>) {
        if let Some(p) = self.players.get_mut(&player) {
            p.talks_on = channel;
        }
    }

    pub fn call(&mut self, player: u32, call: Option<u32>) {
        if let Some(p) = self.players.get_mut(&player) {
            p.call = call;
        }
    }

    /// Le serveur le fait taire, ou lui rend la parole.
    pub fn mute(&mut self, player: u32, muted: bool) {
        if let Some(p) = self.players.get_mut(&player) {
            p.muted = muted;
            // Ce qui attend le tour ne part plus non plus.
            p.frames.retain(|_| !muted);
        }
    }

    /// Combien de voix sa connexion peut porter.
    pub fn most(&mut self, player: u32, voices: usize) {
        if let Some(p) = self.players.get_mut(&player) {
            p.most = voices.min(VOICES);
        }
    }

    /// Les octets d'un joueur. Rien n'y est cru : ni leur nombre, ni par où il dit pouvoir passer.
    pub fn spoken(&mut self, now_ms: u64, from: u32, bytes: &[u8]) {
        self.count.received += 1;
        let good = self.players.get_mut(&from).is_some_and(|p| {
            // Le reste compte pour la suite : jeté, deux arrivées à 19 puis 21 ms n'en valaient qu'une, et une voix finissait hachée sans rien de perdu en route.
            let earned = now_ms.saturating_sub(p.credit_ms) / EARN_MS;
            p.credit_ms += earned * EARN_MS;
            p.credit = (p.credit + earned).min(BURST);
            let Some(s) = Spoken::read(bytes).filter(|_| !p.muted && p.credit > 0) else { return false };
            p.credit -= 1;
            let radio = p.talks_on.filter(|c| s.routes.has(Routes::RADIO) && p.radios.contains(&(*c, true)));
            let call = p.call.filter(|_| s.routes.has(Routes::CALL));
            let may = |yes: bool, route: Routes| if yes { route } else { Routes(0) };
            let routes = s.routes.and(Routes::NEAR).with(may(radio.is_some(), Routes::RADIO)).with(may(call.is_some(), Routes::CALL));
            if routes.none() || p.frames.len() >= FRAMES {
                return false;
            }
            p.frames.push(Frame { seq: s.seq, clock: s.clock, start: s.start, voice: s.voice.to_vec(), routes, reach: s.reach, radio, call });
            true
        });
        self.count.refused += u64::from(!good);
    }

    /// Toutes les vingt millisecondes : `send` reçoit un lot par joueur qui a quelque chose à entendre.
    pub fn turn(&mut self, now_ms: u64, mut send: impl FnMut(u32, &[u8])) {
        if self.players.values().all(|p| p.frames.is_empty()) {
            return;
        }
        self.gather(now_ms);
        for (&listener, candidates) in &mut self.wanted {
            if candidates.is_empty() {
                continue;
            }
            let Some(p) = self.players.get_mut(&listener) else { continue };
            let taken = p.choice.turn(now_ms, candidates, p.most);
            self.batch.bytes.clear();
            for c in &candidates[..taken] {
                let Some(s) = self.players.get(&c.speaker) else { continue };
                for (f, routes) in s.frames.iter().zip(c.frames).filter(|(_, routes)| !routes.none()) {
                    let h = Heard { player: c.speaker, seq: f.seq, clock: f.clock, routes, reach: f.reach, start: f.start, voice: &f.voice };
                    if !self.batch.push(&h) {
                        send(listener, &self.batch.bytes);
                        self.count.batches += 1;
                        self.count.bytes += self.batch.bytes.len() as u64;
                        self.batch.bytes.clear();
                        self.batch.push(&h);
                    }
                    self.count.voices += 1;
                }
            }
            if !self.batch.bytes.is_empty() {
                send(listener, &self.batch.bytes);
                self.count.batches += 1;
                self.count.bytes += self.batch.bytes.len() as u64;
            }
        }
        self.players.values_mut().for_each(|p| p.frames.clear());
    }

    /// Pour chaque joueur, ceux qui parlent et qu'il a le droit d'entendre, trame par trame.
    fn gather(&mut self, now_ms: u64) {
        self.wanted.values_mut().for_each(Vec::clear);
        self.wanted.retain(|p, _| self.players.contains_key(p));
        start_over(&mut self.cells);
        start_over(&mut self.radios);
        start_over(&mut self.calls);
        let side = self.reaches.farthest().max(1.0);
        let cell = |at: [f32; 3]| ((at[0] / side).floor() as i32, (at[1] / side).floor() as i32);
        for (&id, p) in &self.players {
            if let Some((at, instance)) = p.at {
                let (x, y) = cell(at);
                self.cells.entry((instance, x, y)).or_default().push(id);
            }
        }
        let spoken = |on: fn(&Frame) -> bool| self.players.values().any(|p| p.frames.iter().any(on));
        if spoken(|f| f.radio.is_some()) {
            for (&id, p) in &self.players {
                p.radios.iter().for_each(|r| self.radios.entry(r.0).or_default().push(id));
            }
        }
        if spoken(|f| f.call.is_some()) {
            for (&id, p) in &self.players {
                p.call.iter().for_each(|c| self.calls.entry(*c).or_default().push(id));
            }
        }
        let wanted = &mut self.wanted;
        // Ceux qui parlent passent l'un après l'autre : le sien, s'il en a déjà un, est le dernier de la liste. La même voix par deux chemins ne part qu'une fois.
        let mut may = |listener: u32, speaker: u32, k: usize, route: Routes, loudness: f32| {
            let all = wanted.entry(listener).or_default();
            if all.last().is_none_or(|c| c.speaker != speaker) {
                all.push(Candidate::new(speaker));
            }
            if let Some(c) = all.last_mut() {
                c.may(k, route, loudness);
            }
        };
        for (&speaker, s) in &self.players {
            for (k, f) in s.frames.iter().enumerate() {
                if let Some((at, instance)) = s.at.filter(|_| f.routes.has(Routes::NEAR)) {
                    let ((x, y), reach) = (cell(at), self.reaches.of(f.reach));
                    for near_cell in (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (instance, x.saturating_add(dx), y.saturating_add(dy)))) {
                        for &listener in self.cells.get(&near_cell).into_iter().flatten().filter(|l| **l != speaker) {
                            let Some((l, (ear, _))) = self.players.get(&listener).and_then(|l| Some((l, l.at?))) else { continue };
                            if let Some(loudness) = near(distance(at, ear), reach, l.choice.hears(speaker, now_ms)) {
                                may(listener, speaker, k, Routes::NEAR, loudness);
                            }
                        }
                    }
                }
                for (lists, on, route) in [(&self.radios, f.radio, Routes::RADIO), (&self.calls, f.call, Routes::CALL)] {
                    let listeners = on.and_then(|on| lists.get(&on)).into_iter().flatten();
                    listeners.filter(|l| **l != speaker).for_each(|&l| may(l, speaker, k, route, 0.0));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packet::heard;

    fn frame(seq: u16, routes: Routes, reach: Reach) -> Vec<u8> {
        let mut bytes = Vec::new();
        Spoken { seq, clock: u32::from(seq) * 960, routes, reach, start: seq == 0, voice: &[seq as u8; 60] }.write(&mut bytes);
        bytes
    }

    fn at(x: f32) -> Option<([f32; 3], u32)> {
        Some(([x, 0.0, 0.0], 0))
    }

    /// Qui entend qui pendant ce tour : (celui qui écoute, celui qui parle, par où).
    fn turn(r: &mut Relay, now_ms: u64) -> Vec<(u32, u32, u8)> {
        let mut all = Vec::new();
        r.turn(now_ms, |to, bytes| all.extend(heard(bytes).map(|h| (to, h.player, h.routes.0))));
        all.sort_unstable();
        all
    }

    #[test]
    fn only_those_within_reach_hear() {
        let mut r = Relay::default();
        for (id, x) in [(1, 0.0), (2, 2.0), (3, 10.0), (4, 25.0), (5, 100.0)] {
            r.enter(id);
            r.place(id, at(x));
        }
        r.enter(6);
        r.place(6, Some(([1.0, 0.0, 0.0], 7)));
        for (k, (reach, who)) in [(Reach::Whisper, vec![2]), (Reach::Talk, vec![2, 3]), (Reach::Shout, vec![2, 3, 4])].into_iter().enumerate() {
            let now = k as u64 * 1000;
            r.spoken(now, 1, &frame(0, Routes::NEAR, reach));
            assert_eq!(turn(&mut r, now), who.iter().map(|w| (*w, 1, 1)).collect::<Vec<_>>(), "{reach:?} : ni lui-même, ni l'autre instance");
        }
        r.place(2, None);
        r.spoken(5000, 1, &frame(0, Routes::NEAR, Reach::Whisper));
        assert!(turn(&mut r, 5000).is_empty(), "sans place, on n'entend personne de près");
        assert!(turn(&mut r, 5020).is_empty(), "une trame ne part qu'une fois");
    }

    #[test]
    fn a_radio_and_a_call_cross_the_map_only_with_the_right() {
        let mut r = Relay::default();
        for id in 1..=4 {
            r.enter(id);
            r.place(id, at(id as f32 * 1000.0));
        }
        let all = Routes::NEAR.with(Routes::RADIO).with(Routes::CALL);
        r.spoken(0, 1, &frame(0, all, Reach::Talk));
        assert!(turn(&mut r, 0).is_empty(), "il se dit à la radio, le serveur ne l'y a pas mis");
        assert!(r.radio(1, 911, true) && r.radio(2, 911, false) && r.radio(3, 912, true));
        r.talks_on(1, Some(911));
        r.spoken(100, 1, &frame(1, all, Reach::Talk));
        assert_eq!(turn(&mut r, 100), [(2, 1, 2)]);
        r.talks_on(2, Some(911));
        r.spoken(200, 2, &frame(0, Routes::RADIO, Reach::Talk));
        assert!(turn(&mut r, 200).is_empty(), "il écoute ce canal, sans pouvoir y parler");
        r.call(1, Some(5));
        r.call(4, Some(5));
        r.place(4, at(1001.0));
        r.spoken(300, 1, &frame(2, all, Reach::Talk));
        assert_eq!(turn(&mut r, 300), [(2, 1, 2), (4, 1, 5)], "de près et au téléphone : une seule copie, les deux chemins");
        r.leave_radio(2, 911);
        r.leave(4);
        r.spoken(400, 1, &frame(3, all, Reach::Talk));
        assert!(turn(&mut r, 400).is_empty());
    }

    #[test]
    fn a_muted_player_a_stranger_and_a_flood_go_nowhere() {
        let mut r = Relay::default();
        for id in 1..=2 {
            r.enter(id);
            r.place(id, at(0.0));
        }
        r.mute(1, true);
        r.spoken(0, 1, &frame(0, Routes::NEAR, Reach::Talk));
        r.spoken(0, 99, &frame(0, Routes::NEAR, Reach::Talk));
        r.spoken(0, 2, &[1, 2, 3]);
        assert!(turn(&mut r, 0).is_empty());
        assert_eq!(r.count().refused, 3);
        r.mute(1, false);
        // Mille trames en une seconde : à peine plus que la cadence d'une voix passe.
        let mut through = 0;
        for ms in 1000..2000u64 {
            r.spoken(ms, 1, &frame(ms as u16, Routes::NEAR, Reach::Talk));
            if ms % 20 == 0 {
                through += turn(&mut r, ms).len();
            }
        }
        assert!((45..=65).contains(&through), "{through}");
        r.place(2, Some(([f32::NAN, 0.0, 0.0], 0)));
        r.spoken(5000, 1, &frame(0, Routes::NEAR, Reach::Talk));
        assert!(turn(&mut r, 5000).is_empty());
    }

    /// Deux trames du même tour, l'une pour la radio, l'autre pour les voisins : chacune ne va qu'aux siens.
    #[test]
    fn two_frames_of_one_turn_keep_their_own_listeners() {
        let mut r = Relay::default();
        for (id, x) in [(1, 0.0), (2, 2.0), (3, 5000.0), (4, 10.0)] {
            r.enter(id);
            r.place(id, at(x));
        }
        assert!(r.radio(1, 7, true) && r.radio(3, 7, false));
        r.talks_on(1, Some(7));
        let heard_by = |r: &mut Relay, now_ms: u64| {
            let mut all = Vec::new();
            r.turn(now_ms, |to, bytes| all.extend(heard(bytes).map(|h| (h.seq, to, h.routes.0))));
            all.sort_unstable();
            all
        };
        r.spoken(0, 1, &frame(40, Routes::RADIO, Reach::Talk));
        r.spoken(0, 1, &frame(41, Routes::NEAR, Reach::Talk));
        r.spoken(0, 1, &frame(42, Routes::NEAR, Reach::Whisper));
        assert_eq!(heard_by(&mut r, 0), [(40, 3, 2), (41, 2, 1), (41, 4, 1), (42, 2, 1)], "un mot de radio ne va pas aux voisins, un chuchotement ne porte pas plus loin que lui");
        // Ce qu'il dit pendant un appel ne passe pas à l'appel d'après, et le silence imposé vaut tout de suite.
        r.call(1, Some(5));
        r.call(3, Some(6));
        r.spoken(100, 1, &frame(43, Routes::CALL, Reach::Talk));
        r.call(1, Some(6));
        assert!(heard_by(&mut r, 100).is_empty());
        r.spoken(200, 1, &frame(44, Routes::NEAR, Reach::Talk));
        r.mute(1, true);
        assert!(heard_by(&mut r, 200).is_empty());
    }

    /// Une voix ordinaire dont les arrivées tremblent, d'une milliseconde ou de dix-sept, passe entière vingt-cinq minutes de suite ; un micro un peu trop rapide aussi.
    #[test]
    fn a_voice_that_trembles_is_never_cut() {
        for (period_us, late_ms) in [(20_000u64, 1), (19_990, 1), (20_000, 17)] {
            let mut r = Relay::default();
            r.enter(1);
            for n in 0..75_000u64 {
                let now = n * period_us / 1000 + n % 3 % 2 * late_ms;
                r.spoken(now, 1, &frame(n as u16, Routes::NEAR, Reach::Talk));
                r.turn(now, |_, _| {});
            }
            assert_eq!(r.count().refused, 0, "une trame toutes les {period_us} microsecondes, une sur trois en retard de {late_ms} ms");
        }
    }

    /// Trois cents scènes tirées au hasard : le relais rend ce que dit la règle, écrite ici sans aucun de ses raccourcis.
    #[test]
    fn it_says_what_the_rule_says() {
        struct One {
            at: [f32; 3],
            instance: u32,
            radios: Vec<(u32, bool)>,
            on: Option<u32>,
            call: Option<u32>,
        }
        let mut seed = 7u64;
        let mut dice = |n: u64| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) % n
        };
        let (reaches, mut heard_in_all) = (Reaches::default(), 0);
        for scene in 0..300 {
            let mut all: Vec<One> = Vec::new();
            for _ in 0..30 {
                let mut radios = Vec::new();
                for channel in 0..4 {
                    if dice(3) == 0 {
                        radios.push((channel, dice(2) == 0));
                    }
                }
                all.push(One {
                    at: [dice(120) as f32 - 60.0, dice(120) as f32 - 60.0, dice(8) as f32],
                    instance: u32::from(dice(5) == 0),
                    radios,
                    on: Some(dice(5) as u32),
                    call: (dice(3) == 0).then(|| dice(3) as u32),
                });
            }
            let mut r = Relay::default();
            for (id, p) in (0u32..).zip(&all) {
                r.enter(id);
                r.place(id, Some((p.at, p.instance)));
                p.radios.iter().for_each(|(c, may)| assert!(r.radio(id, *c, *may)));
                r.talks_on(id, p.on);
                r.call(id, p.call);
            }
            // Six parlent, pas plus : rien ne se choisit, tout ce qui est permis s'entend.
            let mut expected = Vec::new();
            for speaker in (0..30u32).step_by(5) {
                let (s, reach) = (&all[speaker as usize], [Reach::Whisper, Reach::Talk, Reach::Shout][dice(3) as usize]);
                r.spoken(0, speaker, &frame(0, Routes::NEAR.with(Routes::RADIO).with(Routes::CALL), reach));
                for (listener, l) in (0u32..).zip(&all).filter(|(l, _)| *l != speaker) {
                    let near = s.instance == l.instance && distance(s.at, l.at) < reaches.of(reach) * 0.95;
                    let radio = s.on.is_some_and(|c| s.radios.contains(&(c, true)) && l.radios.iter().any(|r| r.0 == c));
                    let call = s.call.is_some() && s.call == l.call;
                    let by = (u8::from(near) * Routes::NEAR.0) | (u8::from(radio) * Routes::RADIO.0) | (u8::from(call) * Routes::CALL.0);
                    if by != 0 {
                        expected.push((listener, speaker, by));
                    }
                }
            }
            expected.sort_unstable();
            heard_in_all += expected.len();
            assert_eq!(turn(&mut r, 0), expected, "scène {scene}");
        }
        assert!(heard_in_all > 5_000, "les scènes ne disent presque rien : {heard_in_all}");
    }

    /// Deux cents joueurs au même endroit, vingt qui parlent : chacun en entend six au plus, et le tour reste court.
    #[test]
    fn a_crowd_stays_cheap() {
        let mut r = Relay::default();
        for id in 0..200u32 {
            r.enter(id);
            r.place(id, Some(([(id % 15) as f32, (id / 15) as f32, 0.0], 0)));
        }
        let (mut spent, mut most) = (std::time::Duration::ZERO, 0);
        for period in 0..100u64 {
            let now = period * FRAME_MS;
            (0..20).for_each(|id| r.spoken(now, id * 10, &frame(period as u16, Routes::NEAR, Reach::Shout)));
            let t = std::time::Instant::now();
            r.turn(now, |_, bytes| most = most.max(heard(bytes).count()));
            spent += t.elapsed();
        }
        let ms = spent.as_secs_f64() * 1000.0 / 100.0;
        println!("un tour : {ms:.3} ms, soit {:.1} % d'un cœur ; {:?}", ms * 100.0 / FRAME_MS as f64, r.count());
        assert_eq!(most, VOICES);
        assert_eq!((r.count().batches, r.count().voices), (200 * 100, 200 * 100 * VOICES as u64));
        // Sans optimisation, sur un PC chargé, le temps ne dit rien.
        assert!(cfg!(debug_assertions) || ms < 4.0, "{ms} ms");
    }
}
