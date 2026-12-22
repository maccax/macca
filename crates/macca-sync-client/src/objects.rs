//! Les objets posés par les scripts du serveur (`Create` du genre `KIND_OBJECT`) : chacun naît ici à sa place quand on approche, figé, suit ce que le serveur lui
//! change, et s'en va avec son `Remove`. Sur un fil de script.

use std::collections::HashMap;

use macca_sync::{NetId, VehiclePose, angle_to_radians};

use super::game::{self, Ref};
use crate::{models, tasks};

/// Une naissance ratée se refait après ce temps, tant de fois ; celui que le jeu a ôté de lui-même renaît.
const AGAIN_MS: u64 = 5000;
const TRIES: u8 = 3;
const CHECK_MS: u64 = 2000;

enum State {
    Loading,
    Creating(u64),
    Here(Ref),
    Failed,
}

struct Object {
    model: u64,
    position: [f32; 3],
    rotation: [f32; 3],
    state: State,
    /// Sa place, ou son opacité, à remettre.
    moved: bool,
    shown: u8,
    /// Rien avant cette heure ; naissances ratées.
    wait_ms: u64,
    failures: u8,
}

#[derive(Default)]
pub struct Objects(HashMap<NetId, Object>);

impl Objects {
    /// Posé, ou déplacé.
    pub fn told(&mut self, id: NetId, model: u64, pose: &VehiclePose) {
        let (position, rotation) = (pose.position, pose.rotation.map(angle_to_radians));
        if let Some(o) = self.0.get_mut(&id).filter(|o| o.model == model) {
            (o.position, o.rotation, o.moved) = (position, rotation, true);
            return;
        }
        self.gone(id);
        self.0.insert(id, Object { model, position, rotation, state: State::Loading, moved: false, shown: u8::MAX, wait_ms: 0, failures: 0 });
    }

    pub fn gone(&mut self, id: NetId) {
        if let Some(o) = self.0.remove(&id) {
            match o.state {
                State::Here(e) => game::delete_object(e),
                State::Creating(task) => tasks::abandon(task, game::delete_object),
                State::Loading | State::Failed => {}
            }
        }
    }

    pub fn entity(&self, id: NetId) -> Option<Ref> {
        match self.0.get(&id)?.state {
            State::Here(e) => Some(e),
            _ => None,
        }
    }

    pub fn netid(&self, e: Ref) -> Option<NetId> {
        self.0.iter().find(|(_, o)| matches!(o.state, State::Here(had) if had == e)).map(|(&id, _)| id)
    }

    /// À chaque passage. `alpha` : l'opacité dite pour chacun.
    pub fn frame(&mut self, now_ms: u64, alpha: impl Fn(NetId) -> u8) {
        for (&id, o) in &mut self.0 {
            o.frame(id, now_ms, alpha(id));
        }
    }
}

impl Object {
    fn frame(&mut self, id: NetId, now_ms: u64, alpha: u8) {
        match self.state {
            State::Loading if now_ms >= self.wait_ms => {
                // Un nom donné par le serveur : son empreinte ; sinon le code d'un modèle.
                let Some(joaat) = u32::try_from(self.model).ok().or_else(|| models::joaat_of(self.model)) else { return self.failed(id, now_ms, "modèle inconnu") };
                match models::status(joaat) {
                    models::Status::Nothing => models::ask(joaat),
                    models::Status::Loaded if super::may_create() => match models::resolve(joaat) {
                        Ok(m) => self.state = State::Creating(tasks::object(m.id, self.position)),
                        Err(e) => self.failed(id, now_ms, &format!("{e:?}")),
                    },
                    models::Status::Failure(e) => {
                        models::ask(joaat);
                        self.failed(id, now_ms, &format!("{e:?}"));
                    }
                    models::Status::Loaded | models::Status::Pending => {}
                }
            }
            State::Creating(task) => match tasks::status(task) {
                Some(tasks::Status::Pending) => {}
                Some(tasks::Status::Done(e)) => {
                    (self.state, self.moved, self.shown, self.wait_ms) = (State::Here(e), true, u8::MAX, now_ms + CHECK_MS);
                    self.put(e, alpha);
                    tracing::info!(target: "macca_bridge", "objets : {id:?} posé (modèle {:#x})", self.model);
                }
                other => self.failed(id, now_ms, &format!("{other:?}")),
            },
            State::Here(e) => {
                if now_ms >= self.wait_ms {
                    self.wait_ms = now_ms + CHECK_MS;
                    if !game::exists(e) {
                        tracing::info!(target: "macca_bridge", "objets : {id:?} plus là dans le jeu, reposé");
                        self.state = State::Loading;
                        return;
                    }
                }
                self.put(e, alpha);
            }
            State::Loading | State::Failed => {}
        }
    }

    fn put(&mut self, e: Ref, alpha: u8) {
        if std::mem::take(&mut self.moved) {
            game::rest_object(e, self.position, self.rotation);
        }
        if self.shown != alpha {
            game::set_opacity(e, alpha);
            self.shown = alpha;
        }
    }

    fn failed(&mut self, id: NetId, now_ms: u64, why: &str) {
        self.failures += 1;
        (self.state, self.wait_ms) = (if self.failures >= TRIES { State::Failed } else { State::Loading }, now_ms + AGAIN_MS);
        if self.failures == TRIES {
            tracing::warn!(target: "macca_bridge", "objets : {id:?} pas posé (modèle {:#x}, {why})", self.model);
        }
    }
}
