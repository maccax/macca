//! Ce qu'un joueur tient ou porte : les objets attachés à son personnage (un gobelet, un sac, un haltère), refaits dans la main
//! de sa marionnette. Son corps copié fait déjà le geste ; sans l'objet, il le faisait à vide. Une arme rangée (à l'étui, au dos)
//! naît avec ses pièces ; celle qu'il tient et son téléphone ont leur propre voie. Sur un fil de script.

use macca_sync::{Held, HeldItem, MAX_HELD, WeaponBuild, unpack_turn};

use super::game::{self, Ref};
pub use super::game::held::read;
use super::game::held::REACH_M;
use super::loose::Release;
use super::skeleton::Quat;
use crate::{models, tasks};

pub(super) use macca_sync::PHONE_MODEL;
const PHONE_BONES: [u32; 4] = {
    let [(right, palm_r), (left, palm_l)] = macca_sync::PHONE_HANDS;
    [right, left, palm_r, palm_l]
};
/// Même identité et même empreinte sur les 17 sorties des miroirs phone-01 à phone-03.
/// Le registre de chargement est partagé et garde ses demandes. Borner la
/// préparation à ce seul modèle, sans se fier à l'os partagé avec d'autres objets.
const PHONE_JOAAT: u32 = 0x2fd6_7485;

pub(super) fn phone_item(item: &HeldItem) -> bool {
    item.model == PHONE_MODEL && PHONE_BONES.contains(&item.bone) && in_reach(item)
}

/// La lecture du point animé oscille autour du millimètre. Garder comme
/// référence la dernière prise envoyée pour que les petits écarts s'accumulent.
pub(super) fn same_grip(a: &HeldItem, b: &HeldItem) -> bool {
    if a == b { return true; }
    if a.bone != b.bone || !phone_item(a) || !phone_item(b)
        || !macca_sync::PHONE_HANDS.iter().any(|&(_, hand)| a.bone == hand)
    {
        return false;
    }
    let mm2: i32 = a.offset.iter().zip(b.offset).map(|(&x, y)| (i32::from(x) - i32::from(y)).pow(2)).sum();
    let dot: f32 = unpack_turn(a.turn).iter().zip(unpack_turn(b.turn)).map(|(x, y)| x * y).sum();
    mm2 <= 4 && dot.abs() >= 0.5_f32.to_radians().cos()
}

pub(super) fn pack(all: &[(HeldItem, WeaponBuild)]) -> Held {
    let mut items = [HeldItem::default(); MAX_HELD];
    for (dest, (item, _)) in items.iter_mut().zip(all) {
        *dest = *item;
    }
    Held::from_slice(&items[..all.len().min(MAX_HELD)])
}

fn in_reach(item: &HeldItem) -> bool {
    item.offset.iter().all(|v| f32::from(v.unsigned_abs()) <= REACH_M * 1000.0)
}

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
    /// La dernière vérification a retrouvé cet objet sur le bon personnage.
    attached: bool,
    /// Après un changement de main, vérifier dès l'image suivante, au plus
    /// jusqu'au contrôle périodique ou à la première confirmation.
    hand_changed: bool,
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

impl Prop {
    fn needs_check(&self, now_ms: u64) -> bool {
        now_ms < self.fresh_ms || self.hand_changed
    }

    /// L'objet déjà créé qu'il faut rattacher au nouveau point.
    fn move_to(&mut self, now: HeldItem) -> Option<Ref> {
        if now == self.item { return None; }
        if now.bone != self.item.bone {
            self.attached = false;
            self.hand_changed = phone_item(&now) && matches!(self.state, State::Here(_));
        }
        self.item = now;
        if let State::Here(o) = self.state { Some(o) } else { None }
    }
}

/// Les objets d'une marionnette.
#[derive(Default)]
pub struct Props {
    /// Ce qu'a dit son joueur, et ce qui en est gardé.
    told: Held,
    told_ms: Option<u32>,
    wanted: Held,
    /// Rien n'a changé depuis que tout est en place : rien à refaire.
    settled: Option<bool>,
    verify_ms: u64,
    /// Les armes rangées de son joueur, par os.
    builds: Vec<(u32, WeaponBuild)>,
    items: Vec<Prop>,
    /// Le décor possède ces références. Garder seulement l'identité et le
    /// point d'attache pendant une cession sans nouvelle photo des mains.
    lent: Vec<(Release, Ref, HeldItem)>,
}

impl Props {
    /// Avant la date de présentation, seule la demande de modèle est permise.
    /// Le suivi commun fait avancer le chargement sur la voie moteur. En cas
    /// d'annulation, ne pas abandonner un modèle dont d'autres ont besoin.
    pub(super) fn prepare(&self, held: &Held) {
        if let Some(joaat) = self.phone_to_load(held, models::status, models::joaat_of) {
            models::ask(joaat);
        }
    }

    fn phone_to_load(
        &self, held: &Held, status: impl FnOnce(u32) -> models::Status, lookup: impl FnOnce(u64) -> Option<u32>,
    ) -> Option<u32> {
        if !held.as_slice().iter().any(phone_item)
            || self.items.iter().any(|p| p.item.model == PHONE_MODEL && matches!(p.state, State::Creating(_) | State::Here(_)))
            || status(PHONE_JOAAT) != models::Status::Nothing
        {
            return None;
        }
        // En cas d'échec, laisser au chemin normal ses délais et son budget d'essais.
        lookup(PHONE_MODEL).filter(|&j| j == PHONE_JOAAT)
    }

    pub fn want(&mut self, held: Held) {
        if held != self.told {
            self.announce(held, None);
        }
    }

    pub(super) fn announce(&mut self, held: Held, at_ms: Option<u32>) {
        self.told = held;
        self.told_ms = at_ms;
        // Une photo antérieure au lâcher peut encore arriver à l'affichage
        // alors que le décor a déjà réservé l'objet. Ne pas en créer un second.
        self.lent.retain_mut(|(release, _, item)| {
            if at_ms.is_none_or(|at| at.wrapping_sub(release.at_ms as u32) as i32 > 0) {
                return false;
            }
            let mut found = held.as_slice().iter().filter(|i| i.model == release.model && in_reach(i));
            // Une autre photo toujours antérieure au lâcher peut suivre.
            // L'absence dans la dernière photo interdit à elle seule la reprise.
            let Some(&new) = found.next() else { return true };
            if found.next().is_some() { return false; }
            *item = new;
            true
        });
        let wanted = if self.lent.is_empty() && held.as_slice().iter().all(in_reach) {
            held
        } else {
            Held::from_slice(&held.as_slice().iter().copied().filter(in_reach)
                .filter(|i| !self.lent.iter().any(|(_, _, had)| i == had)).collect::<Vec<_>>())
        };
        if self.wanted != wanted {
            self.wanted = wanted;
            self.settled = None;
        }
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

    /// Son téléphone peut prendre le relais du geste du jeu. Une annonce de
    /// l'objet ou un ordre d'attache ne prouve pas que la copie est en main.
    pub fn phone(&self) -> bool {
        self.items.iter().any(|p| p.attached && matches!(p.state, State::Here(_))
            && phone_item(&p.item) && self.wanted.as_slice().contains(&p.item))
    }

    /// À chaque passage, `e` complète : les objets neufs chargés, créés et attachés ; les autres retirés. `its_phone` : le téléphone de son
    /// joueur est sorti sans que son corps soit copié, il vient alors du jeu, avec son geste ([`super::phone::Phone`]) ; une bouteille se tient
    /// par les mêmes os.
    pub fn update(&mut self, e: Ref, its_phone: bool, now_ms: u64) {
        self.verify(e, now_ms, game::exists, game::attached_to, attach);
        if self.settled == Some(its_phone) {
            return;
        }
        let build = |bone: u32| self.builds.iter().find(|(had, _)| *had == bone).map(|(_, b)| *b);
        let wanted: Vec<(HeldItem, Option<WeaponBuild>)> =
            self.wanted.as_slice().iter().filter(|i| !its_phone || !phone_item(i)).map(|i| (*i, build(i.bone))).collect();
        let mut i = 0;
        while i < self.items.len() {
            // Le même objet ailleurs sur lui (changé de main, sorti du dos) : rattaché, pas recréé.
            let same = |p: &Prop, (w, b): &(HeldItem, Option<WeaponBuild>)| p.item.model == w.model && p.build == *b;
            let taken = |w: &HeldItem| self.items.iter().take(i).any(|p| p.item == *w);
            match wanted.iter().find(|w| same(&self.items[i], w) && !taken(&w.0)) {
                Some((now, _)) => {
                    if let Some(o) = self.items[i].move_to(*now) {
                        attach(o, e, now);
                    }
                    i += 1;
                }
                None => drop_one(self.items.remove(i).state),
            }
        }
        for (w, build) in wanted {
            if !self.items.iter().any(|p| p.item == w) {
                self.items.push(Prop { item: w, build, plain: false, state: State::Loading(None), attached: false, hand_changed: false, wait_ms: 0, tries: TRIES, fresh_ms: 0 });
            }
        }
        for prop in &mut self.items {
            step(e, prop, now_ms);
        }
        self.settled = self.items.iter().all(|p| matches!(p.state, State::Here(_) | State::Failed)).then_some(its_phone);
    }

    /// Ce qu'elle tient y est-il encore ? Sinon rattaché, ou refait.
    fn verify(&mut self, e: Ref, now_ms: u64, exists: impl Fn(Ref) -> bool, parent: impl Fn(Ref) -> Option<Ref>, reattach: impl Fn(Ref, Ref, &HeldItem)) {
        let due = now_ms >= self.verify_ms + VERIFY_MS;
        if due { self.verify_ms = now_ms; }
        for prop in &mut self.items {
            let State::Here(o) = prop.state else { continue };
            if !due && !prop.needs_check(now_ms) {
                continue;
            }
            prop.attached = false;
            if !exists(o) {
                (prop.state, self.settled) = (State::Loading(None), None);
                prop.hand_changed = false;
                tracing::info!(target: "macca_bridge", "marionnette : {:x}, qu'elle tenait, n'existe plus : refait", prop.item.model);
            } else if parent(o) != Some(e) {
                if due { prop.hand_changed = false; }
                reattach(o, e, &prop.item);
                tracing::info!(target: "macca_bridge", "marionnette : {:x} n'était plus dans sa main : rattaché", prop.item.model);
            } else {
                prop.attached = true;
                prop.hand_changed = false;
            }
        }
    }

    pub fn holds(&self, model: u64) -> bool {
        self.items.iter().any(|p| p.item.model == model && matches!(p.state, State::Here(_)))
    }

    /// Il lâche l'objet de ce modèle : il change de main, sans disparaître.
    pub fn give(&mut self, release: Release) -> Option<Ref> {
        if self.told_ms.is_some_and(|t| t.wrapping_sub(release.at_ms as u32) as i32 > 0) {
            return None;
        }
        // Aucune clé du décor dans HeldItem. Deux exemplaires du même modèle
        // ne permettent pas de décider lequel vient de quitter la main.
        let mut candidates = self.items.iter().enumerate().filter(|(_, p)| p.item.model == release.model);
        let (i, prop) = candidates.next()?;
        let State::Here(o) = prop.state else { return None };
        if candidates.next().is_some() { return None; }
        let Prop { item, build, .. } = self.items.remove(i);
        self.wanted = Held::from_slice(&self.wanted.as_slice().iter().filter(|w| **w != item).copied().collect::<Vec<_>>());
        self.lent.retain(|(r, _, _)| r.key != release.key && r.model != release.model);
        if build.is_none() && self.lent.len() < MAX_HELD {
            self.lent.push((release, o, item));
        }
        Some(o)
    }

    pub(super) fn restore(&mut self, release: Release, object: Ref, now_ms: u64) -> bool {
        let Some(i) = self.lent.iter().position(|(r, o, _)| *r == release && *o == object) else { return false };
        let (_, _, item) = self.lent.swap_remove(i);
        if !self.told.as_slice().contains(&item) || self.wanted.as_slice().len() >= MAX_HELD || self.items.len() >= MAX_HELD
            || self.wanted.as_slice().iter().any(|p| p.model == item.model)
            || self.items.iter().any(|p| p.item.model == item.model)
        {
            return false;
        }
        let mut wanted = self.wanted.as_slice().to_vec();
        wanted.push(item);
        self.wanted = Held::from_slice(&wanted);
        self.settled = None;
        // Une référence rendue peut avoir quitté la main entre-temps. Le
        // prochain contrôle vérifie l'existence et le parent avant l'attache.
        self.items.push(Prop {
            item, build: None, plain: false, state: State::Here(object), attached: false,
            hand_changed: false, wait_ms: 0, tries: TRIES, fresh_ms: now_ms + FRESH_MS,
        });
        true
    }

    pub fn clear(&mut self) {
        self.settled = None;
        self.told_ms = None;
        self.lent.clear();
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
    let Prop { item, build, plain, state, wait_ms, tries, fresh_ms, .. } = prop;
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

pub(super) fn attach(o: Ref, e: Ref, item: &HeldItem) {
    let bone = game::bone_index(e, item.bone).map_or(-1, |b| b as i32);
    game::attach(o, e, bone, item.offset.map(|v| f32::from(v) / 1000.0), angles(unpack_turn(item.turn)));
}

#[cfg(test)]
pub(super) fn phone_and_other_prop(confirmed: bool) -> Props {
    let phone = HeldItem { model: PHONE_MODEL, bone: PHONE_BONES[0], ..HeldItem::default() };
    let other = HeldItem { model: 7, bone: PHONE_BONES[1], ..HeldItem::default() };
    let mut props = Props::default();
    props.want(Held::from_slice(&[phone, other]));
    for (item, attached, object) in [(phone, confirmed, [1, 2]), (other, true, [3, 4])] {
        props.items.push(Prop {
            item, build: None, plain: false, state: State::Here(object), attached, hand_changed: false,
            wait_ms: 0, tries: TRIES, fresh_ms: 0,
        });
    }
    props
}

#[cfg(test)]
mod tests {
    use super::super::skeleton::multiply;
    use super::*;

    fn phone_item(bone: u32) -> HeldItem {
        HeldItem { model: PHONE_MODEL, bone, ..HeldItem::default() }
    }

    #[test]
    fn palm_jitter_keeps_the_last_sent_grip_but_a_change_of_hand_or_turn_is_sent() {
        let hand = PHONE_BONES[2];
        let a = HeldItem { turn: macca_sync::pack_turn([0., 0., 0., 1.]), ..phone_item(hand) };
        let b = HeldItem { offset: [1, 1, 1], ..a };
        assert!(same_grip(&a, &b));
        assert!(!same_grip(&a, &HeldItem { offset: [2, 1, 0], ..a }));
        assert!(!same_grip(&a, &HeldItem { bone: PHONE_BONES[3], ..a }));
        assert!(!same_grip(&a, &HeldItem { turn: 0, ..a }));
        assert!(!same_grip(&HeldItem { model: 8, ..a }, &HeldItem { model: 8, ..b }));
    }

    #[test]
    fn held_preload_requests_one_model_and_preserves_the_displayed_objects() {
        let mut props = Props::default();
        let present = Held::from_slice(&[HeldItem { model: 7, bone: PHONE_BONES[0], ..HeldItem::default() }]);
        props.want(present);
        props.settled = Some(false);
        for bone in PHONE_BONES {
            let item = phone_item(bone);
            let future = Held::from_slice(&[present.as_slice()[0], item, item]);
            let status = |hash| {
                assert_eq!(hash, PHONE_JOAAT);
                models::Status::Nothing
            };
            let lookup = |id| {
                assert_eq!(id, PHONE_MODEL);
                Some(PHONE_JOAAT)
            };
            assert_eq!(props.phone_to_load(&future, status, lookup), Some(PHONE_JOAAT));
            assert_eq!((props.told, props.wanted, props.settled), (present, present, Some(false)));
            assert!(props.items.is_empty());
            assert!(!props.phone());
        }
    }

    #[test]
    fn held_preload_rejects_another_model_bone_or_unreachable_object_before_any_query() {
        let props = Props::default();
        let phone = phone_item(PHONE_BONES[0]);
        for held in [
            Held::default(),
            Held::from_slice(&[HeldItem { model: 7, ..phone }]),
            Held::from_slice(&[phone_item(0)]),
            Held::from_slice(&[HeldItem { offset: [0, i16::MIN, 0], ..phone }]),
        ] {
            assert_eq!(props.phone_to_load(&held, |_| unreachable!(), |_| unreachable!()), None);
        }
        let held = Held::from_slice(&[phone]);
        for missing in [None, Some(PHONE_JOAAT ^ 1)] {
            assert_eq!(props.phone_to_load(&held, |_| models::Status::Nothing, |_| missing), None);
        }
    }

    #[test]
    fn held_preload_never_restarts_a_shared_load_or_bypasses_the_normal_retry() {
        let props = Props::default();
        let held = Held::from_slice(&[phone_item(PHONE_BONES[0])]);
        for state in [models::Status::Pending, models::Status::Loaded, models::Status::Failure(models::ModelError::Delay)] {
            assert_eq!(props.phone_to_load(&held, |_| state, |_| unreachable!()), None);
        }
    }

    #[test]
    fn held_preload_does_not_repeat_a_creation_or_a_hand_change() {
        let mut props = Props::default();
        let item = phone_item(PHONE_BONES[0]);
        let other = Held::from_slice(&[phone_item(PHONE_BONES[1])]);
        props.items.push(Prop {
            item, build: None, plain: false, state: State::Creating(8), attached: false, hand_changed: false, wait_ms: 0, tries: TRIES, fresh_ms: 0,
        });
        assert_eq!(props.phone_to_load(&other, |_| unreachable!(), |_| unreachable!()), None);
        props.items[0].state = State::Here([5, 6]);
        assert_eq!(props.phone_to_load(&other, |_| unreachable!(), |_| unreachable!()), None);
        assert_eq!(props.items[0].item, item);
    }

    #[test]
    fn quick_retake_older_pose_cannot_duplicate_a_reserved_bottle_across_wrap() {
        use super::super::{network::Carry, puppet::Puppet};
        let mut p = Puppet::new(1);
        let mut c = Carry::default();
        let mut props = phone_and_other_prop(true);
        props.items.remove(0);
        let bottle = props.items[0].item;
        let bag = HeldItem { model: 55, bone: 44, ..Default::default() };
        *p.test_props() = props;
        let start = u64::from(u32::MAX) - 50;
        c.items(1, start as u32, Held::from_slice(&[bottle]));
        c.present(&mut p, Some(1), start as u32, None);
        let release = Release { key: 42, model: 7, at_ms: start + 70 };
        let object = p.give(release).unwrap();
        let moved = HeldItem { offset: [0, 5, 0], ..bottle };
        // Le sac arrive entre la réservation et le lâcher effectivement affiché.
        c.items(1, (start + 45) as u32, Held::from_slice(&[bag]));
        c.present(&mut p, Some(1), (start + 45) as u32, None);
        assert_eq!(p.test_props().wanted.as_slice(), [bag]);
        c.items(1, (start + 60) as u32, Held::from_slice(&[moved, bag]));
        for dt in [60, 65, 70] {
            c.present(&mut p, Some(1), (start + dt) as u32, None);
            assert_eq!(p.test_props().wanted.as_slice(), [bag]);
        }
        assert!(!p.restore_held(Release { key: 43, ..release }, object, 1000));
        assert!(!p.restore_held(Release { at_ms: start + 69, ..release }, object, 1000));
        assert!(!p.restore_held(release, [8, 9], 1000));
        assert!(p.restore_held(release, object, 1000));
        assert!(!p.restore_held(release, object, 1000));
        assert_eq!(p.test_props().wanted.as_slice(), [bag, moved]);
        let e = [12, 13];
        let fixed = std::cell::Cell::new(false);
        p.test_props().verify(e, 1033, |_| true, |_| None, |o, parent, item| {
            assert_eq!((o, parent, *item), (object, e, moved));
            fixed.set(true);
        });
        assert!(fixed.get());
        assert!(!p.test_props().items[0].attached);
        p.test_props().verify(e, 1066, |_| true, |_| Some(e), |_, _, _| unreachable!());
        assert!(p.test_props().items[0].attached);
    }

    #[test]
    fn quick_retake_new_photo_or_cleanup_cancels_the_handover() {
        let release = Release { key: 1, model: 7, at_ms: 210 };
        for action in 0..4 {
            let mut props = phone_and_other_prop(true);
            props.items.remove(0);
            let held = Held::from_slice(&[props.items[0].item]);
            props.announce(held, Some(200));
            let object = props.give(release).unwrap();
            match action {
                0 => props.announce(Held::default(), Some(215)),
                1 => props.announce(held, Some(215)),
                2 => props.announce(held, None),
                _ => props.clear(),
            }
            assert!(!props.restore(release, object, 300));
            assert!(props.items.is_empty() && props.lent.is_empty());
        }
        let mut props = phone_and_other_prop(true);
        props.announce(props.told, Some(230));
        assert_eq!(props.give(release), None, "lâcher déjà dépassé");
        assert!(props.holds(7));
        props.items[0].item.model = 7;
        assert_eq!(props.give(Release { at_ms: 240, ..release }), None, "modèle ambigu");
        assert_eq!(props.items.len(), 2);
    }

    #[test]
    fn hand_relay_reacquires_a_given_object_after_skipping_the_empty_frame() {
        use super::super::{network::Carry, puppet::Puppet};
        for returned in [None, Some(115)] {
            let mut p = Puppet::new(1);
            let mut c = Carry::default();
            let mut props = phone_and_other_prop(true);
            props.items.remove(0);
            let held = Held::from_slice(&[props.items[0].item]);
            props.want(held);
            *p.test_props() = props;
            c.items(1, 100, held);
            c.present(&mut p, Some(1), 100, None);
            p.test_props().settled = Some(false);
            assert_eq!(p.give(Release { key: 42, model: 7, at_ms: 110 }), Some([3, 4]));
            c.items(1, 110, Held::default());
            c.items(1, 120, held);
            c.present(&mut p, Some(1), 109, None);
            assert_eq!(p.test_props().wanted, Held::default(), "le décor a encore l'objet");
            c.present(&mut p, Some(1), 120, returned);
            assert_eq!(p.test_props().wanted, held, "nouvelle prise identique après un lâcher");
            assert_eq!(p.test_props().settled, None);
            assert!(!p.holds(7), "l'ancienne référence est restée au décor");
        }
    }

    #[test]
    fn hand_relay_outside_body_range_keeps_the_other_object() {
        let mut props = phone_and_other_prop(true);
        // Isoler la sélection hors jeu. Aucune référence vivante à supprimer.
        for prop in &mut props.items { prop.state = State::Failed; }
        props.update([1, 0], true, 100);
        assert_eq!(props.items.iter().map(|p| p.item.model).collect::<Vec<_>>(), [7]);
        props.update([1, 0], true, 110);
        assert_eq!(props.items.len(), 1);
    }

    #[test]
    fn hand_relay_switching_hands_checks_the_parent_on_the_next_frame() {
        let mut props = phone_and_other_prop(true);
        props.items.truncate(1);
        let other = phone_item(PHONE_BONES[1]);
        props.want(Held::from_slice(&[other]));
        props.verify_ms = 2000;
        assert_eq!(props.items[0].move_to(other), Some([1, 2]));
        assert!(!props.phone());
        assert!(props.items[0].needs_check(2033), "attache à vérifier avant le prochain contrôle de 2 500 ms");
        let e = [9, 10];
        props.verify(e, 2033, |_| true, |_| Some(e), |_, _, _| unreachable!());
        assert!(props.phone());
        assert!(!props.items[0].needs_check(2066));
    }

    #[test]
    fn hand_relay_unconfirmed_move_is_bounded_and_checks_only_the_moved_phone() {
        let mut props = phone_and_other_prop(true);
        props.verify_ms = 2000;
        let other = phone_item(PHONE_BONES[1]);
        let held = Held::from_slice(&[other, props.items[1].item]);
        props.want(held);
        assert_eq!(props.items[0].move_to(other), Some([1, 2]));
        let e = [9, 10];
        let check = |o, parent, item: &HeldItem| assert_eq!((o, parent, *item), ([1, 2], e, other));
        for now in [2033, 2066, 2499] {
            props.verify(e, now, |o| { assert_eq!(o, [1, 2]); true }, |_| None, check);
            assert!(!props.phone());
            assert!(props.items[0].needs_check(now));
        }
        props.verify(e, 2500, |_| true, |o| (o == [3, 4]).then_some(e), check);
        assert!(!props.items[0].needs_check(2533));
        props.verify(e, 2533, |_| unreachable!(), |_| unreachable!(), check);
        props.verify(e, 3000, |_| true, |_| Some(e), |_, _, _| unreachable!());
        assert!(props.phone());
    }

    #[test]
    fn body_range_a_phone_needs_a_confirmed_attachment_to_this_character() {
        let e = [1, 2];
        let o = [3, 4];
        for bone in PHONE_BONES {
            let mut props = Props::default();
            let item = phone_item(bone);
            props.want(Held::from_slice(&[item]));
            assert!(!props.phone(), "objet annoncé");
            props.items.push(Prop { item, build: None, plain: false, state: State::Loading(None), attached: false, hand_changed: false, wait_ms: 0, tries: TRIES, fresh_ms: 0 });
            for state in [State::Loading(Some(7)), State::Creating(8), State::Failed, State::Here(o)] {
                props.items[0].state = state;
                assert!(!props.phone(), "aucune attache confirmée");
            }
            let check = |child, ped, held: &HeldItem| assert_eq!((child, ped, *held), (o, e, item));
            props.verify(e, 500, |_| true, |_| Some([8, 9]), check);
            assert!(!props.phone(), "autre personnage");
            props.verify(e, 1000, |_| true, |_| Some(e), |_, _, _| unreachable!());
            assert!(props.phone());
            props.verify(e, 1500, |_| true, |_| None, check);
            assert!(!props.phone(), "attache perdue");
            props.verify(e, 2000, |_| true, |_| Some(e), |_, _, _| unreachable!());
            assert!(props.phone());
            props.verify(e, 2500, |_| false, |_| unreachable!(), |_, _, _| unreachable!());
            assert!(!props.phone(), "objet disparu");
        }
    }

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
