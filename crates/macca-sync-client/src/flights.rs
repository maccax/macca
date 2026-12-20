//! Ce qu'un joueur lance (une grenade, un cocktail, une roquette), en vol : suivi chez lui de son départ à sa fin, refait chez
//! les autres par le même objet, sans choc ni effet. L'explosion vient à part ([`super::blasts`]).

use std::collections::VecDeque;

use macca_sync::WeaponBuild;

use super::game::{self, Ref};
use crate::{models, tasks};

/// Après un tir, le projectile est cherché ce temps ; perdu depuis ce temps, il est fini ; aucun ne vole plus longtemps.
const SEARCH_MS: u64 = 500;
const LOST_MS: u64 = 150;
const LONGEST_MS: u64 = 20_000;
const REACH_M: f32 = 400.0;
const STILL_MS: u64 = 500;
const CARRY_MS: u64 = 120;

/// Où est un projectile : son modèle (0 : fini), sa place, sa rotation (radians, ordre 2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub model: u64,
    pub at: [f32; 3],
    pub turn: [f32; 3],
}

/// Celui que je viens de lancer.
#[derive(Default)]
pub struct Teller {
    weapon: u32,
    shot_ms: Option<u64>,
    seen_ms: Option<u64>,
    /// Sa dernière place dite, et quand : arrêté, il ne se redit que toutes les STILL_MS.
    said: Option<([f32; 3], u64)>,
}

impl Teller {
    pub const fn new() -> Teller {
        Teller { weapon: 0, shot_ms: None, seen_ms: None, said: None }
    }

    /// À chaque passage ; `shooting` : je tire à ce passage. Ce qu'il y a à dire.
    pub fn tell(&mut self, me: Ref, shooting: bool, now_ms: u64) -> Option<Place> {
        if let Some(w) = game::held_weapon(me).filter(|&w| w != 0) {
            self.weapon = w;
        }
        if shooting && self.seen_ms.is_none() {
            self.shot_ms = Some(now_ms);
        }
        let shot = self.shot_ms?;
        let found = game::projectile(me, self.weapon, REACH_M).and_then(|o| Some(Place { model: game::model(o)?, at: game::coords(o)?, turn: game::rotation(o)? }));
        match (found, self.seen_ms) {
            (Some(p), _) if now_ms < shot + LONGEST_MS => {
                self.seen_ms = Some(now_ms);
                let still = self.said.is_some_and(|(at, said)| now_ms < said + STILL_MS && (0..3).all(|i| (at[i] - p.at[i]).abs() < 0.02));
                (!still).then(|| {
                    self.said = Some((p.at, now_ms));
                    p
                })
            }
            (_, Some(seen)) if now_ms >= seen + LOST_MS || now_ms >= shot + LONGEST_MS => {
                (self.shot_ms, self.seen_ms, self.said) = (None, None, None);
                Some(Place { model: 0, at: [0.0; 3], turn: [0.0; 3] })
            }
            (None, None) if now_ms >= shot + SEARCH_MS => {
                self.shot_ms = None;
                None
            }
            _ => None,
        }
    }
}

enum State {
    Loading(Option<u32>),
    Creating(u64),
    Here(Ref),
    Failed,
}

/// Celui d'un autre joueur, refait ici.
pub struct Flight {
    model: u64,
    /// Une arme : montée ainsi, et à ramasser.
    build: Option<WeaponBuild>,
    course: VecDeque<(u64, Place)>,
    state: State,
    /// De combien `SetEntityCoordsNoOffset` pose cet objet plus haut ou plus bas que demandé.
    lift: f32,
    over_ms: Option<u64>,
    /// Il se pose à cette heure, là, et y reste ; puis s'il y est.
    rest: Option<(u64, Place)>,
    settled: bool,
    /// Pris dans la main d'une marionnette : il y reste jusqu'à son départ.
    in_hand: bool,
    /// Son écart à chaque passage, avant d'être remis à sa place : la somme, le nombre, le plus grand.
    gap: (f32, u32, f32),
}

impl Flight {
    pub fn new(model: u64) -> Flight {
        Flight { model, build: None, course: VecDeque::new(), state: State::Loading(None), lift: 0.0, over_ms: None, rest: None, settled: false, in_hand: false, gap: (0.0, 0, 0.0) }
    }

    /// Une arme tombée, telle qu'elle est montée.
    pub fn weapon(build: WeaponBuild) -> Flight {
        Flight { build: Some(build), ..Flight::new(u64::from(build.weapon)) }
    }

    /// Ramassée : l'objet n'est plus à nous.
    pub fn forget(&mut self) {
        self.state = State::Failed;
    }

    pub fn entity(&self) -> Option<Ref> {
        match self.state {
            State::Here(o) => Some(o),
            _ => None,
        }
    }

    /// Rien n'est encore demandé au jeu : l'objet que tenait sa marionnette ferait l'affaire.
    pub fn wants_object(&self) -> bool {
        matches!(self.state, State::Loading(_)) && self.rest.is_none() && self.build.is_none()
    }

    pub fn hand_over(&mut self, o: Ref) {
        (self.state, self.in_hand) = (State::Here(o), true);
    }

    pub fn settle(&mut self, at_ms: u64, p: Place) {
        (self.rest, self.settled) = (Some((at_ms, p)), false);
    }

    pub fn arrived(&mut self, at_ms: u64, p: Place) {
        if p.model == 0 {
            self.over_ms = Some(at_ms);
        } else if self.course.back().is_none_or(|(t, _)| at_ms > *t) {
            self.course.push_back((at_ms, p));
            if self.course.len() > 64 {
                self.course.pop_front();
            }
        }
    }

    fn at(&self, shown_ms: u64) -> Option<Place> {
        match self.course.iter().position(|(t, _)| *t > shown_ms) {
            Some(0) => None,
            Some(n) => {
                let ((t0, a), (t1, b)) = (self.course[n - 1], self.course[n]);
                let k = (shown_ms - t0) as f32 / (t1 - t0) as f32;
                Some(Place { model: a.model, at: [0, 1, 2].map(|i| a.at[i] + (b.at[i] - a.at[i]) * k), turn: a.turn })
            }
            None => {
                let (t1, b) = *self.course.back()?;
                // Au-delà de ce qu'on sait : dans son élan, un court moment.
                let Some((t0, a)) = self.course.iter().rev().nth(1).filter(|(t, _)| t1 - t <= CARRY_MS) else { return Some(b) };
                let k = (shown_ms - t1).min(CARRY_MS) as f32 / (t1 - t0) as f32;
                Some(if shown_ms > t1 + 2 * CARRY_MS { b } else { Place { at: [0, 1, 2].map(|i| b.at[i] + (b.at[i] - a.at[i]) * k), ..b } })
            }
        }
    }

    /// À chaque passage, à l'heure que montre sa marionnette ; faux : fini.
    pub fn update(&mut self, shown_ms: u64) -> bool {
        let last = self.course.back().map_or(0, |(t, _)| *t);
        if self.over_ms.is_some_and(|t| shown_ms >= t) || (self.rest.is_none() && shown_ms > last + 2000) {
            self.remove();
            return false;
        }
        match self.state {
            State::Loading(_) if let Some(build) = self.build => {
                if super::may_create()
                    && let Some(p) = self.at(shown_ms)
                {
                    self.state = State::Creating(tasks::weapon_pickup(build, p.at));
                }
            }
            State::Loading(known) => match known.or_else(|| models::joaat_of(self.model)) {
                Some(joaat) => {
                    self.state = State::Loading(Some(joaat));
                    match models::status(joaat) {
                        models::Status::Nothing => models::ask(joaat),
                        models::Status::Loaded if super::may_create() => {
                            if let (Ok(m), Some(p)) = (models::resolve(joaat), self.at(shown_ms)) {
                                self.state = State::Creating(tasks::object(m.id, p.at));
                            }
                        }
                        models::Status::Failure(_) => self.state = State::Failed,
                        _ => {}
                    }
                }
                None => self.state = State::Failed,
            },
            State::Creating(task) => match tasks::status(task) {
                Some(tasks::Status::Pending) => {}
                Some(tasks::Status::Done(o)) => {
                    if self.rest.is_none_or(|(t, _)| shown_ms < t) {
                        game::no_collision(o);
                    }
                    self.state = State::Here(o);
                    self.carry(o, shown_ms);
                }
                _ => self.state = State::Failed,
            },
            State::Here(o) => self.carry(o, shown_ms),
            State::Failed => {}
        }
        true
    }

    fn carry(&mut self, o: Ref, shown_ms: u64) {
        if let Some((t, p)) = self.rest.filter(|(t, _)| shown_ms >= *t) {
            if !self.settled {
                if std::mem::take(&mut self.in_hand) {
                    game::detach(o);
                }
                game::rest_object(o, p.at, p.turn);
                // Le jeu pose un objet un peu à côté : corrigé d'autant, une fois.
                if let Some(at) = game::coords(o) {
                    let by = [0, 1, 2].map(|i| p.at[i] - at[i]);
                    if by.iter().any(|v| v.abs() > 0.003) && by.iter().all(|v| v.abs() < 1.0) {
                        game::rest_object(o, [0, 1, 2].map(|i| p.at[i] + by[i]), p.turn);
                    }
                }
                self.settled = true;
                tracing::info!(target: "macca_bridge", "décor : {:x} posé ici aussi, à {:.3} m de sa place, {} ms après", self.model, game::coords(o).map_or(-1.0, |at| (0..3).map(|i| (at[i] - p.at[i]).powi(2)).sum::<f32>().sqrt()), shown_ms - t);
            }
            return;
        }
        let (Some(now), Some(next)) = (self.at(shown_ms), self.at(shown_ms + 40)) else { return };
        if std::mem::take(&mut self.in_hand) {
            game::detach(o);
            game::no_collision(o);
        }
        if let Some(was) = game::coords(o) {
            let gap = (0..3).map(|i| (was[i] - now.at[i]).powi(2)).sum::<f32>().sqrt();
            self.gap = (self.gap.0 + gap, self.gap.1 + 1, self.gap.2.max(gap));
        }
        game::place_object(o, [now.at[0], now.at[1], now.at[2] - self.lift], now.turn);
        if let Some(at) = game::coords(o) {
            let gap = at[2] - now.at[2];
            if gap.abs() < 1.0 {
                self.lift += gap;
            }
        }
        // D'ici au passage suivant, la physique le mène.
        game::set_velocity(o, [0, 1, 2].map(|i| (next.at[i] - now.at[i]) / 0.04));
    }

    /// Sa dernière place connue est là.
    pub fn near(&self, at: [f32; 3]) -> bool {
        self.course.back().is_some_and(|(_, p)| (0..3).all(|i| (p.at[i] - at[i]).abs() < 4.0))
    }

    pub fn remove(&mut self) {
        match std::mem::replace(&mut self.state, State::Failed) {
            State::Here(o) => {
                tracing::info!(target: "macca_bridge", "marionnettes : son projectile {:x}, {} passages, à {:.2} m de sa course en moyenne, {:.2} au plus", self.model, self.gap.1, self.gap.0 / self.gap.1.max(1) as f32, self.gap.2);
                game::delete_object(o);
            }
            State::Creating(task) => tasks::abandon(task, game::delete_object),
            State::Loading(_) | State::Failed => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flight_is_shown_between_its_places_then_ends() {
        let p = |x: f32| Place { model: 7, at: [x, 0.0, 0.0], turn: [0.0; 3] };
        let mut f = Flight::new(7);
        f.state = State::Failed;
        f.arrived(1000, p(0.0));
        f.arrived(1100, p(2.0));
        assert_eq!(f.at(900), None);
        assert_eq!(f.at(1050).unwrap().at[0], 1.0);
        assert_eq!(f.at(1150).unwrap().at[0], 3.0);
        assert_eq!(f.at(1400).unwrap().at[0], 2.0);
        assert!(f.update(1100));
        f.arrived(1150, Place { model: 0, ..p(0.0) });
        assert!(f.update(1140));
        assert!(!f.update(1150));
    }
}
