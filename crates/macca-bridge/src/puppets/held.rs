//! Ce qu'un joueur tient ou porte : les objets attachés à son personnage (un gobelet, un sac, un haltère), refaits dans la main
//! de sa marionnette. Son corps copié fait déjà le geste ; sans l'objet, il le faisait à vide. Une arme rangée (à l'étui, au dos)
//! naît avec ses pièces ; celle qu'il tient et son téléphone ont leur propre voie. Sur un fil de script.

use macca_sync::{Held, HeldItem, MAX_HELD, WeaponBuild, unpack_turn};

use super::game::{self, Ref};
pub use super::game::held::read;
use super::game::held::REACH_M;
use super::skeleton::Quat;
use crate::{models, tasks};

/// Le téléphone se tient par les os `ph_r_hand` et `ph_l_hand`.
const PHONE_BONES: [u32; 2] = [0x81d2_d8be, 0x3331_f5d7];

/// Les angles d'une rotation du jeu (radians, ordre 2 : tangage, roulis, lacet).
fn angles([x, y, z, w]: Quat) -> [f32; 3] {
    let s = (2.0 * (y * z + x * w)).clamp(-1.0, 1.0);
    if s.abs() > 0.99999 {
        return [s.asin(), 0.0, (2.0 * (x * y + z * w)).atan2(1.0 - 2.0 * (y * y + z * z))];
    }
    [s.asin(), (2.0 * (y * w - x * z)).atan2(1.0 - 2.0 * (x * x + y * y)), (2.0 * (z * w - x * y)).atan2(1.0 - 2.0 * (x * x + z * z))]
}

enum State {
    /// Son empreinte, cherchée une fois : le registre des modèles est long à parcourir.
    Loading(Option<u32>),
    Creating(u64),
    Here(Ref),
    Failed,
}

/// Un objet, et son montage si c'est une arme.
struct Prop {
    item: HeldItem,
    build: Option<WeaponBuild>,
    /// Le jeu l'a refusée avec ses pièces : au moins sa silhouette.
    plain: bool,
    state: State,
}

/// Les objets d'une marionnette.
#[derive(Default)]
pub struct Props {
    /// Ce qu'a dit son joueur, et ce qui en est gardé.
    told: Held,
    wanted: Held,
    /// Rien n'a changé depuis que tout est en place : rien à refaire.
    settled: Option<bool>,
    /// Les armes rangées de son joueur, par os.
    builds: Vec<(u32, WeaponBuild)>,
    items: Vec<Prop>,
}

impl Props {
    pub fn want(&mut self, held: Held) {
        if held == self.told {
            return;
        }
        (self.told, self.settled) = (held, None);
        let near = |i: &&HeldItem| i.offset.iter().all(|v| f32::from(v.unsigned_abs()) <= REACH_M * 1000.0);
        self.wanted = Held::from_slice(&held.as_slice().iter().filter(near).copied().collect::<Vec<_>>());
    }

    /// L'objet de cet os est une arme, montée ainsi (vide : ce n'en est pas une).
    pub fn want_build(&mut self, bone: u32, build: WeaponBuild) {
        if self.builds.contains(&(bone, build)) {
            return;
        }
        let before = self.builds.len();
        self.builds.retain(|(had, _)| *had != bone);
        if build.weapon == 0 && self.builds.len() == before {
            return;
        }
        self.settled = None;
        if build.weapon != 0 && self.builds.len() < 2 * MAX_HELD {
            self.builds.push((bone, build));
        }
    }

    /// Son téléphone est parmi ces objets.
    pub fn phone(&self) -> bool {
        self.wanted.as_slice().iter().any(|i| PHONE_BONES.contains(&i.bone))
    }

    /// À chaque passage, `e` complète : les objets neufs chargés, créés et attachés ; les autres retirés. `copied` : elle montre le
    /// corps de son joueur ; sinon son téléphone vient du jeu, avec son geste ([`super::phone::Phone`]).
    pub fn update(&mut self, e: Ref, copied: bool) {
        if self.settled == Some(copied) {
            return;
        }
        let build = |bone: u32| self.builds.iter().find(|(had, _)| *had == bone).map(|(_, b)| *b);
        let wanted: Vec<(HeldItem, Option<WeaponBuild>)> =
            self.wanted.as_slice().iter().filter(|i| copied || !PHONE_BONES.contains(&i.bone)).map(|i| (*i, build(i.bone))).collect();
        let mut i = 0;
        while i < self.items.len() {
            // Le même objet ailleurs sur lui (changé de main, sorti du dos) : rattaché, pas recréé.
            let same = |p: &Prop, (w, b): &(HeldItem, Option<WeaponBuild>)| p.item.model == w.model && p.build == *b;
            let taken = |w: &HeldItem| self.items.iter().take(i).any(|p| p.item == *w);
            match wanted.iter().find(|w| same(&self.items[i], w) && !taken(&w.0)) {
                Some((now, _)) => {
                    let prop = &mut self.items[i];
                    if *now != prop.item {
                        prop.item = *now;
                        if let State::Here(o) = prop.state {
                            attach(o, e, now);
                        }
                    }
                    i += 1;
                }
                None => drop_one(self.items.remove(i).state),
            }
        }
        for (w, build) in wanted {
            if !self.items.iter().any(|p| p.item == w) {
                self.items.push(Prop { item: w, build, plain: false, state: State::Loading(None) });
            }
        }
        for prop in &mut self.items {
            step(e, prop);
        }
        self.settled = self.items.iter().all(|p| matches!(p.state, State::Here(_) | State::Failed)).then_some(copied);
    }

    pub fn clear(&mut self) {
        self.settled = None;
        self.items.drain(..).for_each(|p| drop_one(p.state));
    }
}

fn drop_one(state: State) {
    match state {
        State::Here(o) => game::delete_object(o),
        State::Creating(task) => tasks::abandon(task, game::delete_object),
        State::Loading(_) | State::Failed => {}
    }
}

fn step(e: Ref, prop: &mut Prop) {
    let Prop { item, build, plain, state } = prop;
    match *state {
        State::Loading(_) if let Some(b) = build.filter(|_| !*plain) => {
            if super::may_create()
                && let Some(at) = game::coords(e)
            {
                *state = State::Creating(tasks::weapon_object(b, at));
            }
        }
        State::Loading(known) => {
            let Some(joaat) = known.or_else(|| models::joaat_of(item.model)) else {
                tracing::info!(target: "macca_bridge", "marionnette : objet tenu {:#x} inconnu ici", item.model);
                *state = State::Failed;
                return;
            };
            *state = State::Loading(Some(joaat));
            match models::status(joaat) {
                models::Status::Nothing => models::ask(joaat),
                models::Status::Loaded if super::may_create() => {
                    if let (Ok(m), Some(at)) = (models::resolve(joaat), game::coords(e)) {
                        *state = State::Creating(tasks::object(m.id, at));
                    }
                }
                models::Status::Failure(why) => {
                    tracing::info!(target: "macca_bridge", "marionnette : objet tenu {joaat:#x} pas chargé ({why:?})");
                    *state = State::Failed;
                }
                _ => {}
            }
        }
        State::Creating(task) => match tasks::status(task) {
            Some(tasks::Status::Pending) => {}
            Some(tasks::Status::Done(o)) => {
                attach(o, e, item);
                tracing::info!(target: "macca_bridge", "marionnette : elle tient {:#x} (modèle {:#x}, os {:#x} de rang {:?})",
                    models::joaat_of(item.model).unwrap_or(0), item.model, item.bone, game::bone_index(e, item.bone));
                *state = State::Here(o);
            }
            other => {
                tracing::info!(target: "macca_bridge", "marionnette : objet tenu pas créé ({other:?})");
                *state = if build.is_some() && !*plain { State::Loading(None) } else { State::Failed };
                *plain = true;
            }
        },
        State::Here(_) | State::Failed => {}
    }
}

fn attach(o: Ref, e: Ref, item: &HeldItem) {
    let bone = game::bone_index(e, item.bone).map_or(-1, |b| b as i32);
    game::attach(o, e, bone, item.offset.map(|v| f32::from(v) / 1000.0), angles(unpack_turn(item.turn)));
}

#[cfg(test)]
mod tests {
    use super::super::skeleton::multiply;
    use super::*;

    /// Les angles rendus, remis dans l'ordre du jeu (lacet, tangage, roulis), redonnent la rotation.
    #[test]
    fn angles_give_back_the_turn() {
        let about = |axis: usize, a: f32| {
            let mut q = [0.0f32; 4];
            (q[axis], q[3]) = (a / 2.0).sin_cos();
            q
        };
        for (p, r, y) in [(0.3, -0.7, 1.9), (-1.2, 0.4, -2.8), (0.0, 0.0, 0.0), (1.5, 2.0, 0.1)] {
            let q = multiply(multiply(about(2, y), about(0, p)), about(1, r));
            let [a, b, c] = angles(q);
            let back = multiply(multiply(about(2, c), about(0, a)), about(1, b));
            let dot: f32 = (0..4).map(|i| q[i] * back[i]).sum();
            assert!(dot.abs() > 0.9999, "{q:?} {back:?}");
        }
    }
}
