//! Les animations jouées par un script (une ressource, une mission : `TASK_PLAY_ANIM`) : lues sur le joueur dans leur tâche,
//! jouées par sa marionnette à la même phase. Elles voyagent ensemble par `EntityMessage::Clips`, redites tant qu'elles durent :
//! un message perdu, ou un joueur qui arrive, se rattrape. Sur un fil de script.

use std::collections::VecDeque;
use macca_sync::{Clip, ClipPair, clip_flags};

use super::game::{self, Ref};
use super::game::clips::read_pair;

const READ_MS: u64 = 50;
/// Redite : une première fois vite, avec sa vitesse mesurée, puis toutes les AGAIN_MS ; oubliée chez les autres après FORGET_MS.
const MEASURED_MS: u64 = 400;
const AGAIN_MS: u64 = 2000;
const FORGET_MS: u64 = 6500;
/// Un recul d'autant à contre-sens de la lecture : le clip est reparti.
const BACK: f32 = 0.05;

/// Une seule lecture des deux couches toutes les READ_MS. Sur refus, réessayer
/// avec l'état le plus récent, même si c'est un arrêt.
#[derive(Default)]
pub struct Teller {
    tracks: [Track; 2],
    read_ms: u64,
    retry: bool,
}

impl Teller {
    /// Son personnage vient d'un autre joueur : ce qu'il joue maintenant se dit, même si ce n'est plus rien.
    pub fn again() -> Teller {
        Teller { retry: true, ..Teller::default() }
    }

    pub fn refresh(&mut self) {
        self.retry |= self.tracks.iter().any(|t| t.now.is_some());
    }

    pub fn tell(&mut self, me: Ref, now_ms: u64, send: impl FnOnce(ClipPair) -> bool) {
        if now_ms < self.read_ms + READ_MS {
            return;
        }
        self.read_ms = now_ms;
        let (main, layer) = read_pair(me);
        self.observe([main, layer], now_ms, send);
    }

    fn observe(&mut self, read: [Option<(Clip, u64)>; 2], now_ms: u64, send: impl FnOnce(ClipPair) -> bool) {
        let mut due = self.retry;
        for (track, input) in self.tracks.iter_mut().zip(read) {
            due |= track.observe(input, now_ms);
        }
        if due {
            let clips = ClipPair(self.tracks.each_ref().map(|track| track.now.map_or(Clip::NONE, |(clip, _)| clip)));
            self.retry = !send(clips);
        }
    }
}

#[derive(Default)]
struct Track {
    now: Option<(Clip, u64)>,
    since_ms: u64,
    told_ms: u64,
    /// La phase et l'heure d'où sa vitesse se mesure.
    from: (f32, u64),
    measured: bool,
}

impl Track {
    fn start(&mut self, clip: Clip, task: u64, now_ms: u64) -> bool {
        (self.since_ms, self.told_ms, self.from, self.measured) = (now_ms, now_ms, (clip.phase, now_ms), false);
        self.now = Some((clip, task));
        true
    }

    fn observe(&mut self, read: Option<(Clip, u64)>, now_ms: u64) -> bool {
        // Une phase illisible ne doit pas faire rejeter l'autre couche avec elle.
        let Some((mut clip, task)) = read.filter(|(c, _)| c.is_valid()) else {
            return self.now.take().is_some();
        };
        let Some((old, _)) = self.now.filter(|(old, t)| old.same(&clip) && *t == task) else {
            return self.start(clip, task, now_ms);
        };
        let dir = direction(clip.rate);
        // L'inversion ou la pause se dit dès le changement de cadence, avant
        // de connaître la nouvelle pente. Le filtre est celui de la même tâche.
        if dir != direction(old.rate) {
            return self.start(Clip { filter: old.filter, speed: 0.0, ..clip }, task, now_ms);
        }
        if wrapped(&old, &clip) {
            // Garder les tours complets, même sur une boucle plus courte que la mesure.
            self.from.0 -= dir;
        } else if (clip.phase - old.phase) * dir < -BACK {
            return self.start(clip, task, now_ms);
        }
        (clip.filter, clip.speed) = (old.filter, old.speed);
        if now_ms >= self.from.1 + MEASURED_MS / 2 {
            let advance = (clip.phase - self.from.0) * dir;
            clip.speed = dir * advance.max(0.0) * 1000.0 / (now_ms - self.from.1) as f32;
        }
        self.now = Some((clip, task));
        let due = if self.measured { now_ms >= self.told_ms + AGAIN_MS } else { now_ms >= self.since_ms + MEASURED_MS };
        if due {
            (self.told_ms, self.measured) = (now_ms, true);
            self.from = (clip.phase, now_ms);
        }
        due
    }
}

/// La cadence du jeu est un multiplicateur. Sa valeur absolue ne donne pas la durée.
fn direction(rate: f32) -> f32 {
    if rate == 0.0 { 0.0 } else { rate.signum() }
}

/// En boucle, franchir la limite dans un sens ou l'autre conserve la même tâche.
fn wrapped(old: &Clip, new: &Clip) -> bool {
    old.flags & clip_flags::LOOP != 0 && (new.phase - old.phase) * direction(old.rate) <= -0.5
}

/// L'écart entre deux phases, par le plus court sur une boucle.
fn phase_gap(a: f32, b: f32, looped: bool) -> f32 {
    let d = (a - b).abs();
    if looped { d.min(1.0 - d) } else { d }
}

const CHECK_MS: u64 = 100;
/// Un départ refusé ou coupé se retente au plus souvent que ça ; un dictionnaire pas chargé au bout de LOAD_MS est laissé.
const RETRY_MS: u64 = 400;
const LOAD_MS: u64 = 10_000;
/// Décalée de plus que ça de son joueur, elle reprend à sa phase.
const LATE_S: f32 = 0.35;
const BLEND_S: f32 = 0.125;

/// Seuls les personnages qui jouent un clip ont besoin d'une file et de deux lecteurs.
#[derive(Default)]
pub struct Clips(Option<Box<Playback>>);

#[derive(Default)]
struct Playback {
    pending: VecDeque<(u32, ClipPair)>,
    last: Option<(u32, ClipPair)>,
    shown: u32,
    shown_local_ms: u64,
    copied: Option<bool>,
    channels: [Channel; 2],
    dicts: [Option<(u32, u64)>; 2],
    expires_ms: u64,
    check_ms: u64,
}

#[derive(Default)]
struct Channel {
    wanted: Option<(Clip, u64)>,
    /// Temps de scène déjà écoulé à la date locale de wanted.
    elapsed_ms: u64,
    fresh: bool,
    given: Option<(Clip, u64)>,
    playing: bool,
}

impl Clips {
    #[cfg(test)]
    pub(super) fn pending(&self) -> bool {
        self.0.as_ref().is_some_and(|p| !p.pending.is_empty())
    }

    /// Un envoi ancien ne contient qu'une seule couche et remplace tout l'état.
    pub fn want(&mut self, clip: Clip, now_ms: u64) {
        let pair = ClipPair::single(clip);
        if !pair.is_valid() || (pair == ClipPair::NONE && self.0.is_none()) {
            return;
        }
        let p = self.0.get_or_insert_with(Box::default);
        p.pending.clear();
        p.last = None;
        p.apply(pair, now_ms, 0);
    }

    pub fn schedule(&mut self, time_ms: u32, clips: ClipPair) {
        if clips == ClipPair::NONE && self.0.is_none() {
            return;
        }
        let p = self.0.get_or_insert_with(Box::default);
        // Le flux fiable est ordonné. Une nouvelle photographie remplace celle du même instant.
        if p.pending.back().is_some_and(|(at, _)| *at == time_ms) {
            p.pending.pop_back();
        }
        if p.pending.len() == 32 {
            p.pending.pop_front();
        }
        p.pending.push_back((time_ms, clips));
    }

    /// Suivre la même heure que les poses du personnage. Lors d'une arrivée tardive,
    /// ne jouer que le dernier état dû et reprendre à la phase correspondant à l'image.
    pub fn present(&mut self, shown: u64, now_ms: u64) {
        let Some(p) = &mut self.0 else { return };
        // Un retard qui augmente ou une horloge recalée peuvent répéter une date.
        // Ne pas revenir avant la dernière pose déjà montrée de cette vie.
        let shown = shown as u32;
        if p.last.is_none() || shown.wrapping_sub(p.shown) as i32 >= 0 {
            p.shown = shown;
        }
        p.shown_local_ms = now_ms;
        let mut latest = None;
        while let Some(&(time_ms, clips)) = p.pending.front() {
            let age = p.shown.wrapping_sub(time_ms) as i32;
            if age < 0 {
                break;
            }
            p.pending.pop_front();
            latest = Some((time_ms, clips, age as u64));
        }
        if let Some((time_ms, pair, age)) = latest {
            p.last = Some((time_ms, pair));
            p.apply(pair, now_ms, age);
        }
    }

    /// Une photo fiable peut précéder la pose de retour, même au-delà de l'heure du dessin.
    /// Le nouveau personnage rejoue seulement les photos de sa vie, à leur phase courante.
    pub fn after_respawn(&mut self, since: u32) -> Self {
        let Some(p) = self.0.as_mut() else { return Self::default() };
        let mut pending = std::mem::take(&mut p.pending);
        let current = |at: u32| at.wrapping_sub(since) as i32 >= 0;
        pending.retain(|(at, _)| current(*at));
        if let Some(pair) = p.last.filter(|(at, _)| current(*at)) && pending.len() < 32 {
            pending.push_front(pair);
        }
        if pending.is_empty() { return Self::default(); }
        Self(Some(Box::new(Playback { pending, ..Playback::default() })))
    }

    /// Un geste de tout le corps est demandé, qu'il joue déjà ou non.
    pub fn wants_body(&self) -> bool {
        self.0.as_ref().is_some_and(|p| p.channels[0].wanted.is_some())
    }

    /// Seule la tâche qui tient tout le corps empêche de redonner la marche.
    pub fn holds_body(&self) -> bool {
        self.0.as_ref().is_some_and(|p| p.channels[0].playing)
    }

    /// Simplifiée par le jeu, elle ne reçoit plus d'ordre. Conserver les tâches
    /// données pour pouvoir les arrêter si un autre geste est arrivé entre-temps.
    pub fn suspend(&mut self) {
        if let Some(p) = &mut self.0 {
            p.copied = None;
            for ch in &mut p.channels {
                ch.playing = false;
            }
        }
    }

    /// Même vie, nouvelle copie. Les demandes restent valables, les tâches et
    /// chargements de l'ancienne copie s'arrêtent avec elle.
    pub fn recreate(&mut self) {
        self.suspend();
        if let Some(p) = &mut self.0 {
            for ch in &mut p.channels {
                ch.given = None;
            }
            p.release();
        }
    }

    /// Le personnage n'est pas encore là : ce qu'il jouera se charge déjà (0,3 à 0,8 s gagnées à sa naissance).
    pub fn prepare(&mut self, now_ms: u64) {
        if let Some(p) = &mut self.0 {
            p.reconcile(now_ms, game::request_anim_dict, game::remove_anim_dict);
        }
    }

    pub fn update(&mut self, e: Ref, copied: bool, now_ms: u64) {
        let Some(p) = &mut self.0 else { return };
        if !p.check(copied, now_ms) {
            return;
        }
        // Arrêter les deux anciennes tâches avant d'en relancer une. Le jeu arrête
        // par nom, même si ce nom vient de passer de la principale à la surcouche.
        let stop = |c: Clip| game::stop_anim(e, c.dict, c.clip, BLEND_S);
        for ch in &mut p.channels {
            // Un clip fini pendant le chargement n'a plus besoin du dictionnaire.
            // Pour un clip déjà lancé, laisser le jeu finir son fondu.
            if now_ms >= p.expires_ms || (!ch.playing && ch.phase(now_ms).is_none()) {
                ch.wanted = None;
            }
            if let Some(c) = ch.stop_changed() {
                stop(c);
            }
        }
        p.reconcile(now_ms, game::request_anim_dict, game::remove_anim_dict);
        let loaded = p.loaded(now_ms, game::anim_dict_loaded, stop, game::remove_anim_dict);
        for ch in &mut p.channels {
            if ch.wanted.is_some_and(|(c, _)| loaded.contains(&Some(c.dict))) {
                ch.play(e, now_ms);
            }
        }
        if p.pending.is_empty() && p.dicts.iter().all(Option::is_none) {
            self.0 = None;
        }
    }

    /// Le personnage disparaît avant la fin du clip.
    pub fn clear(&mut self) {
        if let Some(mut p) = self.0.take() {
            p.release();
        }
    }
}

impl Playback {
    fn release(&mut self) {
        for (dict, _) in std::mem::take(&mut self.dicts).into_iter().flatten() {
            game::remove_anim_dict(dict);
        }
    }

    fn check(&mut self, copied: bool, now_ms: u64) -> bool {
        let changed = self.copied != Some(copied);
        if !changed && now_ms < self.check_ms {
            return false;
        }
        // Repartir de la photo d'origine à chaque contrôle. Le retard de scène
        // peut varier pendant le chargement, même à portée constante. Hors d'un
        // passage de présentation, compter le temps local depuis la dernière date.
        let current = self.last.map(|(at, pair)| {
            let local = now_ms.saturating_sub(self.shown_local_ms);
            let age = u64::from(self.shown.wrapping_sub(at)).saturating_add(local);
            self.shown = self.shown.wrapping_add(local as u32);
            self.shown_local_ms = now_ms;
            self.expires_ms = self.expires_ms.min(now_ms.saturating_add(FORGET_MS.saturating_sub(age)));
            (pair, age)
        });
        for (i, ch) in self.channels.iter_mut().enumerate() {
            if let Some((pair, age)) = current && ch.wanted.is_some() {
                let c = pair.0[i];
                // La date limite garde aussi l'âge local depuis la photo, même
                // après recyclage de la copie et oubli de son ancienne tâche.
                // Cette borne ne doit pas écourter une première mise en route.
                let elapsed = FORGET_MS.saturating_sub(self.expires_ms.saturating_sub(now_ms));
                let ended = self.copied.is_none() && !ch.fresh && c.phase_at(elapsed).is_none();
                // En lecture continue, laisser au jeu le fondu du clip en cours.
                if ended || ((changed || !ch.playing) && c.phase_at(age).is_none()) {
                    ch.wanted = None;
                } else {
                    ch.wanted = Some((c, now_ms));
                    ch.elapsed_ms = age;
                }
            }
            // Un ajustement d'horloge seul ne relit ni ne relance une tâche en cours.
            ch.fresh |= changed;
        }
        self.copied = Some(copied);
        self.check_ms = now_ms + CHECK_MS;
        true
    }

    fn apply(&mut self, clips: ClipPair, now_ms: u64, age: u64) {
        // Les deux couches viennent de la même image. Le temps de trajet compte déjà.
        self.expires_ms = now_ms.saturating_add(FORGET_MS.saturating_sub(age));
        let clips = if age < FORGET_MS { clips.advanced(age) } else { ClipPair::NONE };
        for (ch, c) in self.channels.iter_mut().zip(clips.0) {
            ch.wanted = (c != Clip::NONE).then_some((c, now_ms));
            ch.elapsed_ms = 0;
            ch.fresh = true;
        }
        self.check_ms = 0;
    }

    /// Un dictionnaire commun est chargé une seule fois et rendu à la dernière sortie.
    fn reconcile(&mut self, now: u64, mut request: impl FnMut(u32), mut release: impl FnMut(u32)) {
        let ids = self.channels.each_ref().map(|c| c.wanted.map(|(w, _)| w.dict));
        for slot in &mut self.dicts {
            if let Some((dict, _)) = *slot && !ids.contains(&Some(dict)) {
                release(dict);
                *slot = None;
            }
        }
        for dict in ids.into_iter().flatten() {
            if !self.dicts.iter().flatten().any(|(d, _)| *d == dict)
                && let Some(empty) = self.dicts.iter_mut().find(|d| d.is_none())
            {
                request(dict);
                *empty = Some((dict, now));
            }
        }
    }

    /// Une vérification par dictionnaire. Seule une attente continue compte pour l'abandon.
    fn loaded(&mut self, now: u64, mut ready: impl FnMut(u32) -> bool, mut stop: impl FnMut(Clip), mut release: impl FnMut(u32)) -> [Option<u32>; 2] {
        self.dicts.each_mut().map(|slot| {
            let (dict, since) = (*slot)?;
            if ready(dict) {
                *slot = Some((dict, now));
                return Some(dict);
            }
            if now.saturating_sub(since) >= LOAD_MS {
                tracing::warn!(target: "macca_bridge", "marionnette : dictionnaire d'animation {dict:08x} pas chargé");
                for ch in &mut self.channels {
                    if ch.wanted.is_some_and(|(c, _)| c.dict == dict) {
                        ch.wanted = None;
                        if let Some(c) = ch.stop_changed() {
                            stop(c);
                        }
                    }
                }
                release(dict);
                *slot = None;
            }
            None
        })
    }
}

impl Channel {
    fn phase(&self, now_ms: u64) -> Option<f32> {
        let (clip, at) = self.wanted?;
        clip.phase_at(self.elapsed_ms.saturating_add(now_ms.saturating_sub(at)))
    }

    fn stop_changed(&mut self) -> Option<Clip> {
        let (given, _) = self.given?;
        if self.wanted.is_some_and(|(w, _)| w.same(&given) && w.filter == given.filter) {
            return None;
        }
        (self.given, self.playing) = (None, false);
        Some(given)
    }

    fn play(&mut self, e: Ref, now_ms: u64) {
        let Some((wanted, _)) = self.wanted else { return };
        self.playing = self.given.is_some() && game::playing_anim(e, wanted.dict, wanted.clip);
        let refused = self.given.is_some() && !self.playing;
        if let Some((clip, late)) = self.request(now_ms, || game::anim_phase(e, wanted.dict, wanted.clip)) {
            if refused {
                tracing::info!(target: "macca_bridge", "marionnette : geste pas pris (dans un véhicule {}, à terre {}), redonné", game::vehicle_of(e).is_some(), game::fallen(e));
            }
            game::play_anim(e, &clip);
            tracing::info!(target: "macca_bridge", "marionnette : animation {:08x}/{:08x} à {:.2} (couche {}, boucle {}, décalée {late})", clip.dict, clip.clip, clip.phase, clip.flags & clip_flags::LAYER != 0, clip.flags & clip_flags::LOOP != 0);
        }
    }

    fn request(&mut self, now_ms: u64, read_phase: impl FnOnce() -> Option<f32>) -> Option<(Clip, bool)> {
        let (wanted, _) = self.wanted?;
        // Le moteur vient de finir pendant que le retard augmentait. Ne pas
        // rejouer les dernières images en l'absence de nouvelle demande.
        if !self.playing && !self.fresh && self.given.is_some_and(|(c, at)| c.phase_at(now_ms.saturating_sub(at)).is_none()) {
            self.wanted = None;
            return None;
        }
        let phase = self.phase(now_ms)?;
        let fresh = std::mem::take(&mut self.fresh);
        // La phase peut encore coïncider à l'inversion. Une seule relance
        // transmet le nouveau sens au jeu, sans ordre d'arrêt entre les deux.
        let changed = self.given.is_some_and(|(old, _)| direction(old.rate) != direction(wanted.rate));
        let looped = wanted.flags & clip_flags::LOOP != 0;
        let late = self.playing && fresh && !changed
            && wanted.speed != 0.0
            && read_phase().is_some_and(|hers| phase_gap(hers, phase, looped) / wanted.speed.abs() > LATE_S);
        let retry = !self.playing && self.given.is_none_or(|(_, ms)| now_ms >= ms + RETRY_MS);
        if changed || late || retry {
            let start = Clip { phase, ..wanted };
            (self.given, self.playing) = (Some((start, now_ms)), true);
            return Some((start, late));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLIP: Clip = Clip { dict: 1, clip: 2, phase: 0.5, speed: 0.25, rate: 1.0, filter: 0, flags: 0 };
    const LAYER: Clip = Clip { clip: 3, flags: clip_flags::LAYER | clip_flags::LOOP, ..CLIP };

    #[test]
    fn reverse_motion_is_measured_without_restarting_on_every_sample() {
        for speed in [-0.25, -1.25] {
            let mut teller = Teller::default();
            let mut sent = Vec::new();
            for ms in (0..=600).step_by(50) {
                let c = Clip { phase: 1.0 + speed * ms as f32 / 1000.0, rate: -1.0, speed: 0.0, ..CLIP };
                teller.observe([Some((c, 3)), None], ms, |pair| { sent.push((ms, pair.0[0].speed)); true });
            }
            assert_eq!(sent.len(), 2);
            assert_eq!(sent[0], (0, 0.0));
            assert_eq!(sent[1].0, MEASURED_MS);
            assert!((sent[1].1 - speed).abs() < 1e-5);
        }
    }

    #[test]
    fn a_character_taken_over_says_what_it_plays_now_even_if_it_is_nothing() {
        let (mut teller, mut sent) = (Teller::again(), Vec::new());
        for ms in [100, 150, 200] {
            teller.observe([None, None], ms, |pair| { sent.push(pair); true });
        }
        assert_eq!(sent, [ClipPair::NONE], "une fois");
    }

    #[test]
    fn short_loops_in_opposite_directions_keep_the_send_schedule_and_signed_speeds() {
        let mut teller = Teller::default();
        let mut sent = Vec::new();
        for ms in (0..=4500).step_by(50) {
            let phase = (ms as f32 * 0.005).rem_euclid(1.0);
            let a = Clip { phase, flags: clip_flags::LOOP, speed: 0.0, ..CLIP };
            let b = Clip { phase: (0.125 - phase).rem_euclid(1.0), rate: -0.5, speed: 0.0, ..LAYER };
            teller.observe([Some((a, 1)), Some((b, 2))], ms, |pair| {
                sent.push((ms, pair.0.map(|c| c.speed)));
                true
            });
        }
        assert_eq!(sent, [(0, [0.0; 2]), (400, [5.0, -5.0]), (2400, [5.0, -5.0]), (4400, [5.0, -5.0])]);
    }

    #[test]
    fn a_change_of_direction_is_told_immediately_then_measured_again_on_the_same_task() {
        let mut teller = Teller::default();
        let mut sent = Vec::new();
        for (ms, rate, phase) in [
            (0, 1.0, 0.25), (400, 1.0, 0.5), (450, -1.0, 0.5), (650, -1.0, 0.375),
            (850, -1.0, 0.25), (900, 1.0, 0.25),
        ] {
            let c = Clip { rate, phase, speed: 0.0, ..CLIP };
            teller.observe([Some((c, 1)), None], ms, |pair| {
                sent.push((ms, pair.0[0].rate, pair.0[0].speed));
                true
            });
        }
        assert_eq!(sent, [(0, 1.0, 0.0), (400, 1.0, 0.625), (450, -1.0, 0.0), (850, -1.0, -0.625), (900, 1.0, 0.0)]);
    }

    #[test]
    fn a_respawn_preserves_new_dated_layers_even_if_the_pose_arrives_late() {
        let mut old = Clips::default();
        old.schedule(u32::MAX - 100, ClipPair::single(CLIP));
        old.schedule(40, ClipPair([CLIP, LAYER]));
        old.schedule(80, ClipPair::NONE);
        let mut early = old.after_respawn(20);
        assert_eq!(early.0.as_ref().unwrap().pending.len(), 2);
        early.present(45, 100);
        let mut late = early.after_respawn(40);
        late.present(70, 200);
        let p = late.0.as_ref().unwrap();
        assert_eq!(p.last, Some((40, ClipPair([CLIP, LAYER]))));
        assert_eq!(p.channels[0].wanted, Some((ClipPair([CLIP, LAYER]).advanced(30).0[0], 200)));
        late.present(80, 210);
        assert!(late.0.as_ref().unwrap().channels.iter().all(|c| c.wanted.is_none()));
        assert!(late.after_respawn(81).0.is_none());
    }

    #[test]
    fn the_receiver_changes_direction_once_even_when_phases_still_match() {
        let mut p = Playback::default();
        p.apply(ClipPair::single(CLIP), 100, 0);
        assert_eq!(p.channels[0].request(100, || None), Some((CLIP, false)));
        let reverse = Clip { rate: -1.0, speed: 0.0, ..CLIP };
        p.apply(ClipPair::single(reverse), 150, 0);
        assert_eq!(p.channels[0].stop_changed(), None);
        assert_eq!(p.channels[0].request(150, || Some(0.5)), Some((reverse, false)));
        p.apply(ClipPair::single(reverse), 200, 0);
        assert_eq!(p.channels[0].request(200, || Some(0.5)), None);
        let measured = Clip { phase: 0.4, speed: -0.25, ..reverse };
        p.apply(ClipPair::single(measured), 550, 0);
        assert_eq!(p.channels[0].request(550, || Some(0.38)), None);
        p.apply(ClipPair::single(measured), 600, 0);
        assert_eq!(p.channels[0].request(600, || Some(0.75)), Some((measured, true)));
    }

    #[test]
    fn a_pause_and_resume_do_not_reuse_the_previous_speed_or_restart_the_other_layer() {
        let mut teller = Teller::default();
        let mut p = Playback::default();
        let mut starts = Vec::new();
        for (ms, rate, phase) in [
            (0, -1.0, 1.0), (400, -1.0, 0.75), (500, 0.0, 0.6875),
            (900, 0.0, 0.6875), (1000, -1.0, 0.6875), (1400, -1.0, 0.4375),
        ] {
            let c = Clip { rate, phase, speed: 0.0, ..CLIP };
            teller.observe([Some((c, 1)), Some((LAYER, 2))], ms, |pair| {
                if ms == 500 || ms == 1000 {
                    assert_eq!(pair.0[0].speed, 0.0);
                }
                p.apply(pair, ms, 0);
                true
            });
            for (i, ch) in p.channels.iter_mut().enumerate() {
                assert!(ch.stop_changed().is_none());
                if let Some((clip, _)) = ch.request(ms, || Some(if i == 0 { phase } else { LAYER.phase })) {
                    starts.push((ms, i, clip.rate));
                }
            }
        }
        assert_eq!(starts, [(0, 0, -1.0), (0, 1, 1.0), (500, 0, 0.0), (1000, 0, -1.0)]);
    }

    #[test]
    fn one_change_carries_the_latest_phase_of_both_tracks_and_retries_a_stop() {
        let mut teller = Teller::default();
        let mut sent = Vec::new();
        let mut read = |main, layer, at, ok| {
            teller.observe([main, layer], at, |clips| {
                sent.push(clips);
                ok
            });
        };
        read(Some((CLIP, 7)), None, 100, true);
        let later = Clip { phase: 0.52, ..CLIP };
        read(Some((later, 7)), Some((LAYER, 8)), 180, true);
        read(None, Some((LAYER, 8)), 240, true);
        read(None, None, 400, false);
        read(None, None, 450, true);
        read(None, None, 500, true);
        assert_eq!(sent, [ClipPair::single(CLIP), ClipPair([later, LAYER]), ClipPair::single(LAYER), ClipPair::NONE, ClipPair::NONE]);
    }

    #[test]
    fn a_returning_player_receives_the_current_gesture_before_its_periodic_refresh() {
        let mut teller = Teller::default();
        let same = [None, Some((LAYER, 5))];
        teller.observe(same, 100, |_| true);
        teller.observe(same, 160, |_| panic!("pas de changement"));
        teller.refresh();
        let mut sent = None;
        teller.observe(same, 210, |c| { sent = Some(c); true });
        assert_eq!(sent, Some(ClipPair::single(LAYER)));
    }

    #[test]
    fn a_bad_phase_does_not_hide_the_other_channel_or_its_stop() {
        let mut teller = Teller::default();
        let invalid = Some((Clip { phase: f32::NAN, ..CLIP }, 1));
        let mut sent = Vec::new();
        for (at, layer) in [(100, Some((LAYER, 2))), (200, None)] {
            teller.observe([invalid, layer], at, |c| { sent.push(c); true });
        }
        assert_eq!(sent, [ClipPair::single(LAYER), ClipPair::NONE]);
    }

    #[test]
    fn scene_clock_skips_the_completed_task_when_a_shared_dictionary_arrives() {
        let start = u64::from(u32::MAX) - 500;
        for sign in [1.0, -1.0] {
            let mut clips = Clips::default();
            let main = Clip { rate: sign, speed: sign * 0.25, ..CLIP };
            let layer = Clip { rate: sign, speed: sign * 0.25, ..LAYER };
            clips.schedule(start as u32, ClipPair([main, layer]));
            clips.present(start, 100);
            let p = clips.0.as_mut().unwrap();
            assert!(p.check(false, 100));
            p.reconcile(100, |_| {}, |_| unreachable!());
            // Retard de 208 à 100 ms en 1 800 ms. La scène franchit le seuil à 1 880 ms.
            clips.present(start + 1908, 1900);
            let p = clips.0.as_mut().unwrap();
            assert!(p.check(false, 1900));
            assert_eq!(p.loaded(1900, |_| true, |_| unreachable!(), |_| unreachable!()), [Some(1), None]);
            assert!(p.channels[0].request(1900, || unreachable!()).is_none());
            let sent = p.channels[1].request(1900, || unreachable!()).unwrap().0;
            assert_eq!(Some(sent.phase), layer.phase_at(1908));
        }
    }

    #[test]
    fn scene_clock_keeps_a_live_task_when_the_delay_increases() {
        let mut clips = Clips::default();
        clips.schedule(1000, ClipPair([CLIP, LAYER]));
        clips.present(1000, 100);
        assert!(clips.0.as_mut().unwrap().check(true, 100));
        // Le retard augmente de 300 ms. La première tâche est toujours en cours.
        clips.present(2600, 2000);
        let p = clips.0.as_mut().unwrap();
        assert!(p.check(true, 2000));
        for ch in &mut p.channels {
            assert_eq!(ch.phase(2000), CLIP.phase_at(1600));
            assert_eq!(ch.request(2000, || unreachable!()).unwrap().0.phase, 0.9);
        }
    }

    #[test]
    fn scene_clock_does_not_rewind_or_restart_when_the_scene_stalls() {
        let mut clips = Clips::default();
        clips.schedule(1000, ClipPair::single(LAYER));
        clips.present(1000, 100);
        let p = clips.0.as_mut().unwrap();
        assert!(p.check(false, 100));
        assert!(p.channels[1].request(100, || unreachable!()).is_some());
        for (shown, now, copied, age) in [(1500, 600, false, 500), (1500, 800, false, 500),
            (1400, 1000, true, 500), (1600, 1200, true, 600)]
        {
            clips.present(shown, now);
            let p = clips.0.as_mut().unwrap();
            assert!(p.check(copied, now));
            assert_eq!(p.channels[1].phase(now), LAYER.phase_at(age));
            assert!(p.channels[1].request(now, || {
                assert_eq!(now, 1000, "pas de relecture sans changement de portée");
                LAYER.phase_at(age)
            }).is_none());
        }
    }

    #[test]
    fn scene_clock_does_not_restart_a_locally_finished_task_after_suspension() {
        let mut clips = Clips::default();
        clips.schedule(1000, ClipPair([CLIP, LAYER]));
        clips.present(1000, 100);
        let p = clips.0.as_mut().unwrap();
        assert!(p.check(false, 100));
        for ch in &mut p.channels {
            assert!(ch.request(100, || unreachable!()).is_some());
        }
        clips.suspend();
        clips.present(2700, 2100);
        let p = clips.0.as_mut().unwrap();
        assert!(p.check(false, 2100));
        assert!(p.channels[0].request(2100, || unreachable!()).is_none());
        assert_eq!(p.channels[1].request(2100, || unreachable!()).unwrap().0.phase, 0.925);
    }

    #[test]
    fn scene_clock_a_completed_native_clip_survives_neither_a_retry_nor_recycling() {
        for recycle in [false, true] {
            let mut clips = Clips::default();
            clips.schedule(1000, ClipPair::single(CLIP));
            clips.present(1600, 100);
            let p = clips.0.as_mut().unwrap();
            assert!(p.check(false, 100));
            assert_eq!(p.channels[0].request(100, || unreachable!()).unwrap().0.phase, 0.65);
            // Contrôle intermédiaire pendant la montée du retard.
            clips.present(2600, 1200);
            let p = clips.0.as_mut().unwrap();
            assert!(p.check(false, 1200));
            assert!(p.channels[0].request(1200, || unreachable!()).is_none());
            if recycle { clips.recreate(); }
            clips.present(2750, 1400);
            let p = clips.0.as_mut().unwrap();
            assert!(p.check(false, 1400));
            // 1 750 ms affichées, 1 900 ms localement. Le jeu a fini.
            p.channels[0].playing = false;
            assert!(p.channels[0].request(1400, || unreachable!()).is_none());
            // Un nouveau départ du même geste reste légitime.
            clips.schedule(3000, ClipPair::single(CLIP));
            clips.present(3000, 1700);
            let p = clips.0.as_mut().unwrap();
            assert!(p.check(false, 1700));
            assert_eq!(p.channels[0].request(1700, || unreachable!()), Some((CLIP, false)));
        }
    }

    #[test]
    fn scene_clock_two_minute_loop_restarts_only_on_a_new_copy() {
        let start = u64::from(u32::MAX) - 60_000;
        for sign in [1.0, -1.0] {
            let layer = Clip { speed: sign * 1.25, rate: sign, ..LAYER };
            let mut clips = Clips::default();
            let mut starts = Vec::new();
            for age in (0..=120_000_u64).step_by(100) {
                let drift = (age % 8000).min(8000 - age % 8000) / 20;
                let now = 100 + age + drift;
                let expected = layer.phase_at(age).unwrap();
                if age % AGAIN_MS == 0 {
                    clips.schedule((start + age) as u32, ClipPair::single(Clip { phase: expected, ..layer }));
                }
                if age == 60_300 { clips.recreate(); }
                clips.present(start + age, now);
                let p = clips.0.as_mut().unwrap();
                if !p.check(false, now) { continue; }
                assert!(now < p.expires_ms);
                let ch = &mut p.channels[1];
                assert!(phase_gap(ch.phase(now).unwrap(), expected, true) < 0.0001);
                if let Some((_, late)) = ch.request(now, || Some(expected)) {
                    assert!(!late);
                    starts.push(age);
                }
            }
            assert_eq!(starts, [0, 60_300]);
        }
    }

    #[test]
    fn a_late_loop_keeps_only_the_remaining_time_to_live() {
        let mut clips = Clips::default();
        clips.schedule(100, ClipPair::single(LAYER));
        clips.present(100 + FORGET_MS - 200, 50);
        // Hors jeu, les dictionnaires restent en attente.
        clips.update([0; 2], false, 50);
        assert!(clips.0.is_some());
        clips.update([0; 2], false, 250);
        assert!(clips.0.is_none());
    }

    #[test]
    fn a_finished_action_releases_its_loading_dictionary_without_interrupting_the_loop() {
        let mut clips = Clips::default();
        let layer = Clip { dict: 5, ..LAYER };
        clips.schedule(1000, ClipPair([CLIP, layer]));
        clips.present(1400, 2000);
        clips.update([0; 2], false, 2000);
        assert_eq!(clips.0.as_ref().unwrap().dicts, [Some((1, 2000)), Some((5, 2000))]);
        clips.update([0; 2], false, 3600);
        let p = clips.0.as_ref().unwrap();
        assert_eq!(p.dicts, [None, Some((5, 2000))]);
        assert!(p.channels[0].wanted.is_none());
        assert_eq!(p.channels[1].phase(3600), Some(0.0));
    }

    #[test]
    fn body_range_suspension_keeps_the_loop_and_stops_the_finished_main_task() {
        let mut clips = Clips::default();
        clips.schedule(1000, ClipPair([CLIP, LAYER]));
        clips.present(1000, 100);
        let p = clips.0.as_mut().unwrap();
        assert!(p.check(false, 100));
        for ch in &mut p.channels {
            assert!(ch.request(100, || unreachable!()).is_some());
        }
        assert!(clips.holds_body());
        clips.suspend();
        assert!(!clips.holds_body());
        clips.present(3500, 2600);
        let p = clips.0.as_mut().unwrap();
        assert!(p.check(false, 2600), "reprise sans changement du corps affiché");
        assert_eq!(p.channels[0].stop_changed(), Some(CLIP));
        assert!(p.channels[0].request(2600, || unreachable!()).is_none());
        assert!(p.channels[1].stop_changed().is_none());
        assert_eq!(p.channels[1].request(2600, || unreachable!()).unwrap().0.phase, 0.125);
        assert!(!clips.holds_body());
    }

    #[test]
    fn body_range_recreation_preserves_live_layers_and_the_next_stop() {
        let mut clips = Clips::default();
        clips.schedule(1000, ClipPair([CLIP, LAYER]));
        clips.schedule(1400, ClipPair::NONE);
        clips.present(1000, 100);
        let p = clips.0.as_mut().unwrap();
        assert!(p.check(true, 100));
        for ch in &mut p.channels {
            assert!(ch.request(100, || unreachable!()).is_some());
        }
        clips.recreate();
        clips.present(1250, 350);
        let p = clips.0.as_mut().unwrap();
        assert!(p.check(true, 350));
        for ch in &mut p.channels {
            assert!(ch.given.is_none());
            assert_eq!(ch.request(350, || unreachable!()).unwrap().0.phase, 0.5625);
        }
        clips.present(1400, 500);
        let p = clips.0.as_mut().unwrap();
        for ch in &mut p.channels {
            assert!(ch.stop_changed().is_some());
            assert!(ch.request(500, || unreachable!()).is_none());
        }
    }

    #[test]
    fn body_range_neither_clock_can_resurrect_a_stale_loop() {
        for (scene, local) in [(FORGET_MS, FORGET_MS - 100), (FORGET_MS - 100, FORGET_MS)] {
            let mut clips = Clips::default();
            clips.schedule(1000, ClipPair::single(LAYER));
            clips.present(1000, 100);
            clips.update([0; 2], true, 100);
            clips.suspend();
            clips.present(1000 + scene, 100 + local);
            clips.update([0; 2], false, 100 + local);
            assert!(clips.0.is_none());
        }
    }

    #[test]
    fn body_range_detects_a_frozen_layer_before_the_next_message() {
        let mut clips = Clips::default();
        clips.schedule(1000, ClipPair::single(LAYER));
        clips.present(1000, 100);
        let p = clips.0.as_mut().unwrap();
        assert!(p.check(false, 100));
        assert!(p.channels[1].request(100, || unreachable!()).is_some());
        clips.present(1500, 600);
        let p = clips.0.as_mut().unwrap();
        assert!(p.check(true, 600));
        let request = p.channels[1].request(600, || Some(0.5));
        assert_eq!(request, Some((Clip { phase: 0.625, ..LAYER }, true)));
        assert!(p.check(true, 700));
        assert!(p.channels[1].request(700, || unreachable!()).is_none());
    }

    #[test]
    fn body_range_rechecks_both_phases_without_restarting_a_matching_task() {
        let mut clips = Clips::default();
        let end = u32::MAX as u64 + 1;
        clips.schedule((end - 500) as u32, ClipPair([CLIP, LAYER]));
        clips.present(end - 500, 2000);
        let p = clips.0.as_mut().unwrap();
        assert!(p.check(true, 2000));
        for ch in &mut p.channels {
            assert_eq!(ch.request(2000, || unreachable!()).unwrap().0.phase, 0.5);
        }
        // À la sortie du corps, la scène a avancé de 1 s et l'horloge locale de 960 ms.
        clips.present(end + 500, 2960);
        let p = clips.0.as_mut().unwrap();
        assert!(p.check(false, 2960));
        assert_eq!(p.channels[0].phase(2960), Some(0.75));
        assert!(p.channels[0].request(2960, || Some(0.75)).is_none());
        let (layer, late) = p.channels[1].request(2960, || Some(0.625)).unwrap();
        assert!(late);
        assert_eq!(layer.phase, 0.75);
        assert!(!p.check(false, 2970));
        clips.present(end + 520, 2980);
        let p = clips.0.as_mut().unwrap();
        assert!(p.check(true, 2980));
        for ch in &mut p.channels {
            assert!(ch.request(2980, || Some(0.755)).is_none());
            assert!(ch.request(3000, || unreachable!()).is_none());
        }
    }

    #[test]
    fn one_shared_load_preserves_both_phases_and_stopping_the_overlay_keeps_the_main_clip() {
        let mut clips = Clips::default();
        let main = Clip { flags: clip_flags::HOLD, ..CLIP };
        clips.schedule(1000, ClipPair([main, LAYER]));
        clips.present(1500, 2000);
        let p = clips.0.as_mut().unwrap();
        let mut reads = 0;
        p.reconcile(2000, |_| {}, |_| unreachable!());
        let ready = p.loaded(4500, |_| { reads += 1; true }, |_| unreachable!(), |_| unreachable!());
        assert_eq!(reads, 1);
        assert_eq!(ready, [Some(1), None]);
        assert_eq!(p.channels[0].phase(4500), Some(1.0));
        assert_eq!(p.channels[1].phase(4500), Some(0.25));
        for ch in &mut p.channels {
            ch.given = ch.wanted;
            ch.playing = true;
        }
        p.apply(ClipPair::single(main), 4600, 0);
        assert_eq!(p.channels[0].stop_changed(), None);
        assert_eq!(p.channels[1].stop_changed(), Some(Clip { phase: 0.625, ..LAYER }));
        p.reconcile(4600, |_| unreachable!(), |_| unreachable!());
        assert!(clips.holds_body());
    }

    #[test]
    fn a_stalled_dictionary_is_released_once_and_can_be_requested_again() {
        let mut p = Playback::default();
        let overlay = Clip { dict: 2, ..LAYER };
        let pair = ClipPair([CLIP, overlay]);
        let mut released = Vec::new();
        let mut requested = Vec::new();
        for now in [0, 2000, 4000, 6000, 8000, LOAD_MS] {
            p.apply(pair, now, 0);
            p.reconcile(now, |d| requested.push(d), |_| unreachable!());
            let ready = p.loaded(now, |dict| dict == 2, |_| unreachable!(), |d| released.push(d));
            assert_eq!(ready, [None, Some(2)]);
        }
        assert_eq!(released, [1]);
        assert!(p.channels[0].wanted.is_none());
        assert!(p.channels[1].wanted.is_some());
        p.apply(pair, LOAD_MS + 50, 0);
        p.reconcile(LOAD_MS + 50, |d| requested.push(d), |_| unreachable!());
        assert_eq!(requested, [1, 2, 1]);
        // Un dictionnaire déjà chargé peut manquer un instant, même après dix secondes.
        p.loaded(LOAD_MS + 50, |_| false, |_| unreachable!(), |_| unreachable!());
        assert!(p.channels[1].wanted.is_some());
    }

    #[test]
    fn moving_a_clip_between_layers_stops_the_old_instance_first() {
        let mut p = Playback::default();
        p.apply(ClipPair([CLIP, LAYER]), 100, 0);
        for ch in &mut p.channels {
            ch.given = ch.wanted;
            ch.playing = true;
        }
        let pair = ClipPair([Clip { flags: clip_flags::LOOP, ..LAYER }, Clip { flags: clip_flags::LAYER, ..CLIP }]);
        p.apply(pair, 200, 0);
        assert_eq!(p.channels.each_mut().map(Channel::stop_changed), [Some(CLIP), Some(LAYER)]);
        assert!(p.channels.iter().all(|ch| !ch.playing && ch.given.is_none()));
        assert_eq!(p.channels.each_ref().map(|ch| ch.wanted.unwrap().0), pair.0);
    }

    #[test]
    fn an_overlay_does_not_stop_locomotion_or_unload_the_shared_dictionary() {
        let mut clips = Clips::default();
        clips.schedule(850, ClipPair([CLIP, LAYER]));
        clips.present(849, 1000);
        assert!(clips.0.as_ref().unwrap().channels.iter().all(|c| c.wanted.is_none()));
        clips.present(850, 1001);
        let mut requested = Vec::new();
        let mut released = Vec::new();
        let p = clips.0.as_mut().unwrap();
        p.reconcile(1001, |d| requested.push(d), |d| released.push(d));
        for c in &mut p.channels {
            c.playing = true;
            c.given = c.wanted;
        }
        assert!(clips.holds_body());
        clips.schedule(900, ClipPair::single(LAYER));
        clips.present(900, 1051);
        let p = clips.0.as_mut().unwrap();
        assert_eq!(p.channels[0].stop_changed(), Some(CLIP));
        assert_eq!(p.channels[1].stop_changed(), None);
        p.reconcile(1051, |d| requested.push(d), |d| released.push(d));
        assert!(p.channels[1].playing);
        assert!(!clips.holds_body());
        assert_eq!(requested, [1]);
        assert!(released.is_empty());
        clips.schedule(1100, ClipPair::NONE);
        clips.present(1100, 1251);
        let p = clips.0.as_mut().unwrap();
        assert_eq!(p.channels[1].stop_changed(), Some(LAYER));
        p.reconcile(1251, |d| requested.push(d), |d| released.push(d));
        assert_eq!(released, [1]);
    }

    #[test]
    fn scene_time_crosses_the_u32_boundary_and_skips_completed_actions() {
        let mut clips = Clips::default();
        let end = u64::from(u32::MAX) + 1;
        clips.schedule((end - 350) as u32, ClipPair::single(CLIP));
        clips.schedule((end - 100) as u32, ClipPair::single(LAYER));
        clips.present(end + 100, 3000);
        let p = clips.0.as_ref().unwrap();
        assert!(p.channels[0].wanted.is_none());
        assert_eq!(p.channels[1].wanted.unwrap().0.phase, 0.55);
        clips.schedule(120, ClipPair::single(CLIP));
        clips.schedule(280, ClipPair::NONE);
        clips.present(end + 290, 3190);
        assert!(clips.0.as_ref().unwrap().channels.iter().all(|c| c.wanted.is_none()));
        clips.schedule(500, ClipPair::single(LAYER));
        clips.present(end + 500 + FORGET_MS, 10_000);
        assert!(clips.0.as_ref().unwrap().channels.iter().all(|c| c.wanted.is_none()));
    }

    #[test]
    fn the_phase_goes_on() {
        assert_eq!(CLIP.phase_at(1000), Some(0.75));
        assert_eq!(CLIP.phase_at(2000), None, "fini");
        assert_eq!(Clip { flags: clip_flags::LOOP, ..CLIP }.phase_at(3000), Some(0.25));
        assert_eq!(Clip { flags: clip_flags::HOLD, ..CLIP }.phase_at(9000), Some(1.0));
    }

    #[test]
    fn a_loop_goes_back_to_its_start() {
        let looped = Clip { flags: clip_flags::LOOP, phase: 0.95, ..CLIP };
        assert!(wrapped(&looped, &Clip { phase: 0.02, ..looped }));
        let reverse = Clip { rate: -1.0, phase: 0.25, ..looped };
        assert!(wrapped(&reverse, &Clip { phase: 0.75, ..reverse }));
        assert!(!wrapped(&reverse, &Clip { phase: 0.05, ..reverse }));
        assert!(!wrapped(&Clip { phase: 0.5, ..looped }, &Clip { phase: 0.02, ..looped }), "reparti");
        assert!(!wrapped(&Clip { flags: 0, ..looped }, &Clip { phase: 0.02, ..CLIP }));
        assert!((phase_gap(0.95, 0.05, true) - 0.1).abs() < 1e-6);
        assert!((phase_gap(0.95, 0.05, false) - 0.9).abs() < 1e-6);
    }
}
