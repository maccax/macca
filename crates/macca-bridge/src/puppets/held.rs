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
    /// Son modèle pas encore inscrit, ou pas chargé à temps : redemandé à cette heure, encore tant de fois.
    wait_ms: u64,
    tries: u8,
    fresh_ms: u64,
}

/// Redemandé toutes les AGAIN_MS, TRIES fois : le jeu inscrit des modèles en cours de partie.
const AGAIN_MS: u64 = 500;
const TRIES: u8 = 20;
/// L'attache de chaque objet est vérifiée à ce rythme, et à chaque image pendant FRESH_MS après sa création : la première ne
/// tient pas toujours, et une bière tombait de la main d'un joueur.
const VERIFY_MS: u64 = 500;
const FRESH_MS: u64 = 1000;

/// Les objets d'une marionnette.
#[derive(Default)]
pub struct Props {
    /// Ce qu'a dit son joueur, et ce qui en est gardé.
    told: Held,
    wanted: Held,
    /// Rien n'a changé depuis que tout est en place : rien à refaire.
    settled: Option<bool>,
    verify_ms: u64,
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

    /// À chaque passage, `e` complète : les objets neufs chargés, créés et attachés ; les autres retirés. `its_phone` : le téléphone de son
    /// joueur est sorti sans que son corps soit copié, il vient alors du jeu, avec son geste ([`super::phone::Phone`]) ; une bouteille se tient
    /// par les mêmes os.
    pub fn update(&mut self, e: Ref, its_phone: bool, now_ms: u64) {
        let due = now_ms >= self.verify_ms + VERIFY_MS;
        if due || self.items.iter().any(|p| now_ms < p.fresh_ms) {
            if due {
                self.verify_ms = now_ms;
            }
            self.verify(e);
        }
        if self.settled == Some(its_phone) {
            return;
        }
        let build = |bone: u32| self.builds.iter().find(|(had, _)| *had == bone).map(|(_, b)| *b);
        let wanted: Vec<(HeldItem, Option<WeaponBuild>)> =
            self.wanted.as_slice().iter().filter(|i| !its_phone || !PHONE_BONES.contains(&i.bone)).map(|i| (*i, build(i.bone))).collect();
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
                self.items.push(Prop { item: w, build, plain: false, state: State::Loading(None), wait_ms: 0, tries: TRIES, fresh_ms: 0 });
            }
        }
        for prop in &mut self.items {
            step(e, prop, now_ms);
        }
        self.settled = self.items.iter().all(|p| matches!(p.state, State::Here(_) | State::Failed)).then_some(its_phone);
    }

    /// Ce qu'elle tient y est-il encore ? Sinon rattaché, ou refait.
    fn verify(&mut self, e: Ref) {
        for prop in &mut self.items {
            let State::Here(o) = prop.state else { continue };
            if !game::exists(o) {
                (prop.state, self.settled) = (State::Loading(None), None);
                tracing::info!(target: "macca_bridge", "marionnette : {:x}, qu'elle tenait, n'existe plus : refait", prop.item.model);
            } else if game::attached_to(o) != Some(e) {
                attach(o, e, &prop.item);
                tracing::info!(target: "macca_bridge", "marionnette : {:x} n'était plus dans sa main : rattaché", prop.item.model);
            }
        }
    }

    pub fn holds(&self, model: u64) -> bool {
        self.items.iter().any(|p| p.item.model == model && matches!(p.state, State::Here(_)))
    }

    /// Il lâche l'objet de ce modèle : il change de main, sans disparaître.
    pub fn give(&mut self, model: u64) -> Option<Ref> {
        let i = self.items.iter().position(|p| p.item.model == model && matches!(p.state, State::Here(_)))?;
        let Prop { item, state, .. } = self.items.remove(i);
        self.wanted = Held::from_slice(&self.wanted.as_slice().iter().filter(|w| **w != item).copied().collect::<Vec<_>>());
        match state {
            State::Here(o) => Some(o),
            _ => None,
        }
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

fn step(e: Ref, prop: &mut Prop, now_ms: u64) {
    let Prop { item, build, plain, state, wait_ms, tries, fresh_ms } = prop;
    if now_ms < *wait_ms {
        return;
    }
    let mut again = |state: &mut State| {
        *state = if *tries == 0 { State::Failed } else { State::Loading(None) };
        (*tries, *wait_ms) = (tries.saturating_sub(1), now_ms + AGAIN_MS);
        *tries == 0
    };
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
                if again(state) {
                    tracing::info!(target: "macca_bridge", "marionnette : objet tenu {:#x} inconnu ici", item.model);
                }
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
                    models::ask(joaat);
                    if again(state) {
                        tracing::info!(target: "macca_bridge", "marionnette : objet tenu {joaat:#x} pas chargé ({why:?})");
                    }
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
                (*state, *fresh_ms) = (State::Here(o), now_ms + FRESH_MS);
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
