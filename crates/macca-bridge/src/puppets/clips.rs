//! Les animations jouées par un script (une ressource, une mission : `TASK_PLAY_ANIM`) : lues sur le joueur dans leur tâche,
//! jouées par sa marionnette à la même phase. Elles voyagent par `EntityMessage::Clip`, redites tant qu'elles durent : un message
//! perdu, ou un joueur qui arrive, se rattrape. Sur un fil de script.

use macca_sync::{Clip, clip_flags};

use super::game::{self, Ref};
use super::game::clips::read;

const READ_MS: u64 = 50;
/// Redite : une première fois vite, avec sa vitesse mesurée, puis toutes les AGAIN_MS ; oubliée chez les autres après FORGET_MS.
const MEASURED_MS: u64 = 400;
const AGAIN_MS: u64 = 2000;
const FORGET_MS: u64 = 6500;
/// Une phase qui recule d'autant : le clip est reparti.
const BACK: f32 = 0.05;

/// Le clip de mon personnage, tel qu'il a été dit.
#[derive(Default)]
pub struct Teller {
    now: Option<(Clip, u64)>,
    since_ms: u64,
    told_ms: u64,
    read_ms: u64,
    /// La phase et l'heure d'où sa vitesse se mesure.
    from: (f32, u64),
    measured: bool,
}

impl Teller {
    /// Ce qu'il y a à dire à ce passage ([`Clip::NONE`] : plus rien).
    pub fn tell(&mut self, me: Ref, now_ms: u64) -> Option<Clip> {
        if now_ms < self.read_ms + READ_MS {
            return None;
        }
        self.read_ms = now_ms;
        let read = read(me);
        let Some((mut clip, task)) = read else {
            return self.now.take().map(|_| Clip::NONE);
        };
        let again = self.now.is_none_or(|(old, t)| !old.same(&clip) || t != task || (clip.phase < old.phase - BACK && !wrapped(&old, &clip)));
        if again {
            (self.since_ms, self.told_ms, self.from, self.measured) = (now_ms, now_ms, (clip.phase, now_ms), false);
            self.now = Some((clip, task));
            return Some(clip);
        }
        // Le filtre se lit au départ seulement ; la vitesse, sur un trajet sans retour au début.
        let old = self.now.map_or(clip, |(old, _)| old);
        (clip.filter, clip.speed) = (old.filter, old.speed);
        if clip.phase < old.phase {
            self.from = (clip.phase, now_ms);
        } else if now_ms >= self.from.1 + MEASURED_MS / 2 {
            clip.speed = (clip.phase - self.from.0) * 1000.0 / (now_ms - self.from.1) as f32;
        }
        self.now = Some((clip, task));
        let due = if self.measured { now_ms >= self.told_ms + AGAIN_MS } else { now_ms >= self.since_ms + MEASURED_MS };
        due.then(|| {
            (self.told_ms, self.measured) = (now_ms, true);
            clip
        })
    }
}

/// Une boucle repartie du début, pas un nouveau départ.
fn wrapped(old: &Clip, new: &Clip) -> bool {
    old.flags & clip_flags::LOOP != 0 && old.phase > 0.8 && new.phase < 0.2
}

/// La phase attendue `ms` après ce clip ; `None` : il est fini.
fn phase_at(clip: &Clip, ms: u64) -> Option<f32> {
    let phase = clip.phase + clip.speed * ms as f32 / 1000.0;
    match clip.flags & (clip_flags::LOOP | clip_flags::HOLD) {
        f if f & clip_flags::LOOP != 0 => Some(phase.rem_euclid(1.0)),
        clip_flags::HOLD => Some(phase.clamp(0.0, 1.0)),
        _ => (0.0..0.97).contains(&phase).then_some(phase),
    }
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

/// Le clip d'une marionnette.
#[derive(Default)]
pub struct Clips {
    /// Celui de son joueur, et quand il l'a dit ; pas encore comparé au sien.
    wanted: Option<(Clip, u64)>,
    fresh: bool,
    /// Le dictionnaire demandé, et quand ; le clip donné, et quand ; elle le joue.
    dict: Option<(u32, u64)>,
    given: Option<(Clip, u64)>,
    playing: bool,
    check_ms: u64,
}

impl Clips {
    pub fn want(&mut self, clip: Clip, now_ms: u64) {
        self.wanted = (clip != Clip::NONE).then_some((clip, now_ms));
        (self.fresh, self.check_ms) = (true, 0);
    }

    /// Tout son corps suit un clip : aucun ordre de marche, qui le couperait.
    pub fn holds_body(&self) -> bool {
        self.playing && self.given.is_some_and(|(c, _)| c.flags & clip_flags::LAYER == 0)
    }

    pub fn update(&mut self, e: Ref, now_ms: u64) {
        if (self.wanted.is_none() && self.given.is_none() && self.dict.is_none()) || now_ms < self.check_ms + CHECK_MS {
            return;
        }
        self.check_ms = now_ms;
        self.wanted = self.wanted.filter(|(_, at)| now_ms < at + FORGET_MS);
        if let Some((given, _)) = self.given
            && self.wanted.is_none_or(|(w, _)| !w.same(&given))
        {
            game::stop_anim(e, given.dict, given.clip, BLEND_S);
            (self.given, self.playing) = (None, false);
        }
        if let Some((dict, _)) = self.dict
            && self.wanted.is_none_or(|(w, _)| w.dict != dict)
        {
            game::remove_anim_dict(dict);
            self.dict = None;
        }
        let Some((wanted, at)) = self.wanted else { return };
        let &mut (dict, asked_ms) = self.dict.get_or_insert_with(|| {
            game::request_anim_dict(wanted.dict);
            (wanted.dict, now_ms)
        });
        if !game::anim_dict_loaded(dict) {
            if now_ms > asked_ms + LOAD_MS {
                tracing::warn!(target: "macca_bridge", "marionnette : animation {:08x}/{:08x} pas chargée", wanted.dict, wanted.clip);
                self.wanted = None;
            }
            return;
        }
        self.playing = self.given.is_some() && game::playing_anim(e, wanted.dict, wanted.clip);
        let phase = phase_at(&wanted, now_ms - at);
        let looped = wanted.flags & clip_flags::LOOP != 0;
        let late = self.playing
            && std::mem::take(&mut self.fresh)
            && wanted.speed > 0.0
            && game::anim_phase(e, wanted.dict, wanted.clip).zip(phase).is_some_and(|(hers, his)| phase_gap(hers, his, looped) / wanted.speed > LATE_S);
        let retry = !self.playing && self.given.is_none_or(|(_, ms)| now_ms >= ms + RETRY_MS);
        if let Some(phase) = phase
            && (late || retry)
        {
            game::play_anim(e, &Clip { phase, ..wanted });
            tracing::info!(target: "macca_bridge", "marionnette : animation {:08x}/{:08x} à {phase:.2} (couche {}, boucle {looped}, décalée {late})", wanted.dict, wanted.clip, wanted.flags & clip_flags::LAYER != 0);
            (self.given, self.playing) = (Some((wanted, now_ms)), true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLIP: Clip = Clip { dict: 1, clip: 2, phase: 0.5, speed: 0.25, rate: 1.0, filter: 0, flags: 0 };

    #[test]
    fn the_phase_goes_on() {
        assert_eq!(phase_at(&CLIP, 1000), Some(0.75));
        assert_eq!(phase_at(&CLIP, 2000), None, "fini");
        assert_eq!(phase_at(&Clip { flags: clip_flags::LOOP, ..CLIP }, 3000), Some(0.25));
        assert_eq!(phase_at(&Clip { flags: clip_flags::HOLD, ..CLIP }, 9000), Some(1.0));
    }

    #[test]
    fn a_loop_goes_back_to_its_start() {
        let looped = Clip { flags: clip_flags::LOOP, phase: 0.95, ..CLIP };
        assert!(wrapped(&looped, &Clip { phase: 0.02, ..looped }));
        assert!(!wrapped(&Clip { phase: 0.5, ..looped }, &Clip { phase: 0.02, ..looped }), "reparti");
        assert!(!wrapped(&Clip { flags: 0, ..looped }, &Clip { phase: 0.02, ..CLIP }));
        assert!((phase_gap(0.95, 0.05, true) - 0.1).abs() < 1e-6);
        assert!((phase_gap(0.95, 0.05, false) - 0.9).abs() < 1e-6);
    }
}
