//! L'essai d'un geste : `MACCA_PUPPET_GESTURE=<dictionnaire>/<clip>` fait jouer ce clip à la
//! première marionnette de la foule d'essai, immobile : d'abord en entier trois fois de suite (pour le voir), puis au départ
//! 0,25, 0,5, 0,75 puis 0,5 à demi-cadence ; la phase relue après 50, 250, 500 et 1 000 ms, puis l'arrêt, relu 300 ms après ;
//! tout au journal. Rien sans ce réglage.

use std::collections::VecDeque;
use std::time::Instant;

use super::game::{self, Ref};

/// Les départs essayés : (phase, cadence).
const STARTS: [(f32, f32); 4] = [(0.25, 1.0), (0.5, 1.0), (0.75, 1.0), (0.5, 0.5)];
const MARKS_MS: [u128; 4] = [50, 250, 500, 1000];
const SETTLE_MS: u128 = 5000;
const LOAD_MAX_MS: u128 = 15_000;
const AFTER_STOP_MS: u128 = 300;
const PAUSE_MS: u128 = 1000;
/// Joué en entier tant de fois, un départ toutes les SHOW_MS.
const SHOW_ROUNDS: u32 = 3;
const SHOW_MS: u128 = 5200;

enum Step {
    /// La marionnette posée depuis tant.
    Settle(Instant),
    Loading(Instant),
    /// En entier : les tours faits, et le départ du dernier.
    Show(u32, Option<Instant>),
    Play,
    Watch { since: Instant, phase: f32, rate: f32, next: usize, first: Option<f32> },
    Stopped(Instant),
    Pause(Instant),
    Done,
}

pub struct GestureTest {
    dict: u32,
    clip: u32,
    names: String,
    step: Step,
    starts: VecDeque<(f32, f32)>,
}

impl GestureTest {
    /// `dictionnaire/clip`, en noms.
    pub fn read(value: &str) -> Option<GestureTest> {
        let (dict, clip) = value.trim().split_once('/')?;
        Some(GestureTest {
            dict: super::joaat(dict),
            clip: super::joaat(clip),
            names: format!("{dict}/{clip}"),
            step: Step::Settle(Instant::now()),
            starts: STARTS.into_iter().collect(),
        })
    }

    fn clip(&self, phase: f32, rate: f32) -> macca_sync::Clip {
        macca_sync::Clip { dict: self.dict, clip: self.clip, phase, rate, ..macca_sync::Clip::NONE }
    }

    /// Une fois par image, sur le fil de script, avec la marionnette si elle existe.
    pub fn tick(&mut self, puppet: Option<Ref>) {
        let Some(e) = puppet else {
            self.step = Step::Settle(Instant::now());
            return;
        };
        let (dict, clip) = (self.dict, self.clip);
        match self.step {
            Step::Settle(t) if t.elapsed().as_millis() < SETTLE_MS => {}
            Step::Settle(_) => {
                let exists = game::anim_dict_exists(dict);
                tracing::info!(target: "macca_bridge", "geste : {} ({dict:08x}/{clip:08x}) : dictionnaire connu {exists:?}", self.names);
                if exists != Some(true) {
                    self.step = Step::Done;
                    return;
                }
                game::request_anim_dict(dict);
                self.step = Step::Loading(Instant::now());
            }
            Step::Loading(t) => {
                if game::anim_dict_loaded(dict) {
                    let before = (game::playing_anim(e, dict, clip), game::anim_phase(e, dict, clip));
                    tracing::info!(target: "macca_bridge", "geste : chargé en {} ms ; avant : joue {}, phase {:?}", t.elapsed().as_millis(), before.0, before.1);
                    self.step = Step::Show(0, None);
                } else if t.elapsed().as_millis() > LOAD_MAX_MS {
                    tracing::warn!(target: "macca_bridge", "geste : dictionnaire pas chargé en {LOAD_MAX_MS} ms");
                    game::remove_anim_dict(dict);
                    self.step = Step::Done;
                }
            }
            Step::Show(n, Some(t)) if t.elapsed().as_millis() < SHOW_MS => {
                if t.elapsed().as_millis() > 2000 && n == 1 {
                    let read = (game::playing_anim(e, dict, clip), game::anim_phase(e, dict, clip));
                    tracing::trace!(target: "macca_bridge", "geste : en entier, à 2 s : {read:?}");
                }
            }
            Step::Show(n, _) if n >= SHOW_ROUNDS => self.step = Step::Play,
            Step::Show(n, _) => {
                game::play_anim(e, &self.clip(0.0, 1.0));
                tracing::info!(target: "macca_bridge", "geste : joué en entier ({}/{SHOW_ROUNDS})", n + 1);
                self.step = Step::Show(n + 1, Some(Instant::now()));
            }
            Step::Play => {
                let Some((phase, rate)) = self.starts.pop_front() else {
                    game::remove_anim_dict(dict);
                    tracing::info!(target: "macca_bridge", "geste : essai fini, dictionnaire rendu");
                    self.step = Step::Done;
                    return;
                };
                let t = Instant::now();
                game::play_anim(e, &self.clip(phase, rate));
                tracing::info!(target: "macca_bridge", "geste : départ demandé à {phase:.2}, cadence {rate:.2} ({} µs)", t.elapsed().as_micros());
                self.step = Step::Watch { since: Instant::now(), phase, rate, next: 0, first: None };
            }
            Step::Watch { since, phase, rate, next, first } => {
                let ms = since.elapsed().as_millis();
                if ms < MARKS_MS[next] {
                    return;
                }
                let (playing, read) = (game::playing_anim(e, dict, clip), game::anim_phase(e, dict, clip).unwrap_or(-1.0));
                let first = first.or(Some(read));
                tracing::info!(target: "macca_bridge", "geste : départ {phase:.2} cadence {rate:.2} : à {ms} ms, joue {playing}, phase {read:.3}");
                if next + 1 < MARKS_MS.len() {
                    self.step = Step::Watch { since, phase, rate, next: next + 1, first };
                    return;
                }
                // La pente entre la première et la dernière lecture, en fraction par seconde.
                let span = (MARKS_MS[MARKS_MS.len() - 1] - MARKS_MS[0]) as f32 / 1000.0;
                let slope = (read - first.unwrap_or(read)) / span;
                tracing::info!(target: "macca_bridge", "geste : départ {phase:.2} cadence {rate:.2} : pente {slope:.3} par seconde");
                game::stop_anim(e, dict, clip, 0.125);
                self.step = Step::Stopped(Instant::now());
            }
            Step::Stopped(t) if t.elapsed().as_millis() < AFTER_STOP_MS => {}
            Step::Stopped(_) => {
                let after = (game::playing_anim(e, dict, clip), game::anim_phase(e, dict, clip));
                tracing::info!(target: "macca_bridge", "geste : {AFTER_STOP_MS} ms après l'arrêt : joue {}, phase {:?}", after.0, after.1);
                self.step = Step::Pause(Instant::now());
            }
            Step::Pause(t) if t.elapsed().as_millis() < PAUSE_MS => {}
            Step::Pause(_) => self.step = Step::Play,
            Step::Done => {}
        }
    }
}
