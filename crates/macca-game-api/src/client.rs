//! Le pont sans le code de l'accès au jeu : les mêmes modules et les mêmes fonctions que `macca-game`, qui passent par
//! `macca-game.dll`. Tant qu'elle n'est pas chargée, tout rend du vide.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::atomic::Ordering::Relaxed;

use crate::contract::{EVENTS_VERSION, Entry, Offer, SCRIPTS_VERSION, Slot, VERSION, names};
use crate::wire::{Arg, Wire, mix};

macro_rules! asked {
    ($(mod $m:ident { $(fn $f:ident($($a:ident: $t:ty),*) $(-> $r:ty)?;)* })*) => {
        /// Les cases où le chargement range les adresses.
        #[allow(non_upper_case_globals)]
        mod slots { $(
            pub mod $m { $(pub static $f: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);)* }
        )* }

        /// Les appels, tels que la liste les dit.
        #[allow(clippy::too_many_arguments)]
        pub(super) mod raw { $(
            pub mod $m {
                #[allow(unused_imports)]
                use super::super::{Arg, Relaxed, Wire, names::*, slots};

                $(pub fn $f($($a: $t),*) $(-> $r)? {
                    type Out = $crate::returned!($($r)?);
                    let at = slots::$m::$f.load(Relaxed);
                    // SAFETY : l'adresse vient de la DLL, sous ce nom et cette forme ; à zéro, une valeur vide.
                    unsafe {
                        <Out as Wire>::take(if at == 0 {
                            std::mem::zeroed()
                        } else {
                            std::mem::transmute::<usize, unsafe extern "C" fn($(<$t as Arg>::Raw),*) -> <Out as Wire>::Raw>(at)($(<$t as Arg>::send($a)),*)
                        })
                    }
                })*
            }
        )* }

        pub(super) fn wanted() -> Vec<Slot> {
            #[allow(unused_imports)]
            use names::*;
            vec![$($(Slot {
                name: concat!(stringify!($m), "::", stringify!($f)),
                shape: { let shape = <$crate::returned!($($r)?) as Wire>::SHAPE; $(let shape = mix(shape, <$t as Arg>::SHAPE);)* shape },
                at: &slots::$m::$f,
            },)*)*]
        }
    };
}

crate::contract!(asked);

/// Les DLL de données, chacune sa liste.
mod scripts_side {
    use super::{Arg, Relaxed, Slot, Wire, mix, names};
    crate::scripts_contract!(asked);
}

mod events_side {
    use super::{Arg, Relaxed, Slot, Wire, mix, names};
    crate::events_contract!(asked);
}

pub use events_side::raw::event_shapes;
pub use scripts_side::raw::scripts;

/// Pourquoi une DLL n'est pas prise.
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Sa version du contrat, et la nôtre.
    Version(u32, u32),
    /// Ce que le pont attend et qu'elle n'a pas, ou sous une autre forme.
    Missing(Vec<&'static str>),
    /// Ce qu'une autre DLL offre déjà.
    Twice(String),
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::Version(theirs, ours) => write!(f, "it speaks version {theirs} of the contract, this bridge speaks version {ours}"),
            Refusal::Missing(names) => write!(f, "it lacks {} function(s) this bridge needs: {}", names.len(), names.join(", ")),
            Refusal::Twice(name) => write!(f, "another file already gives {name}"),
        }
    }
}

/// Une extension facultative peut manquer. Une forme différente reste une erreur.
fn address(slot: &Slot, entry: Option<&Entry>) -> Option<usize> {
    match entry {
        None if matches!(slot.name, "clips::read_pair" | "skeleton::film_respawn" | "game::presence") => Some(0),
        Some(e) if e.shape == slot.shape => Some(e.call as usize),
        _ => None,
    }
}

/// Branche tout ce que la liste demande sur ce que la DLL offre, ou rien du tout. Un nom offert par deux DLL est une erreur, jamais une
/// affaire d'ordre.
///
/// # Safety
/// `offer` vient d'une DLL qui ne sera jamais déchargée.
unsafe fn plug(offer: &Offer, version: u32, wanted: Vec<Slot>) -> Result<(), Refusal> {
    static TAKEN: Mutex<BTreeSet<Vec<u8>>> = Mutex::new(BTreeSet::new());
    if offer.version != version {
        return Err(Refusal::Version(offer.version, version));
    }
    // SAFETY : la promesse de l'appelant.
    let offered: std::collections::HashMap<&[u8], &Entry> =
        unsafe { std::slice::from_raw_parts(offer.entries, offer.count as usize).iter().map(|e| (std::slice::from_raw_parts(e.name, e.len), e)).collect() };
    let found: Vec<_> = wanted.into_iter().map(|s| (address(&s, offered.get(s.name.as_bytes()).copied()), s)).collect();
    let missing: Vec<_> = found.iter().filter(|(call, _)| call.is_none()).map(|(_, s)| s.name).collect();
    if !missing.is_empty() {
        return Err(Refusal::Missing(missing));
    }
    let mut taken = TAKEN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(name) = offered.keys().find(|n| taken.contains(**n)) {
        return Err(Refusal::Twice(String::from_utf8_lossy(name).into_owned()));
    }
    for (call, slot) in found {
        slot.at.store(call.unwrap_or(0), Relaxed);
    }
    taken.extend(offered.keys().map(|n| n.to_vec()));
    Ok(())
}

/// `macca-game.dll`, l'accès au jeu : sans elle, pas de pont.
///
/// # Safety
/// `offer` vient de `macca_game`, dans une DLL qui ne sera jamais déchargée.
pub unsafe fn connect(offer: &Offer) -> Result<(), Refusal> {
    // SAFETY : la promesse de l'appelant.
    unsafe { plug(offer, VERSION, wanted()) }?;
    let _ = crate::cost::OTHER_SIDE.set((raw::cost::counts, raw::cost::report_natives));
    Ok(())
}

/// `macca-scripts.dll`, facultative.
///
/// # Safety
/// `offer` vient de `macca_scripts`, dans une DLL qui ne sera jamais déchargée.
pub unsafe fn connect_scripts(offer: &Offer) -> Result<(), Refusal> {
    // SAFETY : la promesse de l'appelant.
    unsafe { plug(offer, SCRIPTS_VERSION, scripts_side::wanted()) }
}

/// `macca-events.dll`, facultative.
///
/// # Safety
/// `offer` vient de `macca_events`, dans une DLL qui ne sera jamais déchargée.
pub unsafe fn connect_events(offer: &Offer) -> Result<(), Refusal> {
    // SAFETY : la promesse de l'appelant.
    unsafe { plug(offer, EVENTS_VERSION, events_side::wanted()) }
}

/// Une ligne de l'autre côté, dans notre journal.
extern "C" fn write(level: u32, at: *const u8, len: usize) {
    // SAFETY : les octets prêtés par la DLL le temps de l'appel.
    let text = String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(at, len) });
    match level {
        1 => tracing::error!(target: "macca_bridge", "{text}"),
        2 => tracing::warn!(target: "macca_bridge", "{text}"),
        3 => tracing::info!(target: "macca_bridge", "{text}"),
        4 => tracing::debug!(target: "macca_bridge", "{text}"),
        _ => tracing::trace!(target: "macca_bridge", "{text}"),
    }
}

/// Reconnaît le jeu, vérifie ses fonctions et pose les deux voies, celle du moteur sur l'accroche par image qu'il prête
/// (`on_frame`) s'il y en a une. `false` : ce n'est pas le jeu attendu, rien n'est posé.
///
/// # Safety
/// `base` est l'image du jeu, chargée et liée, de `size` octets, et aucun fil du jeu ne tourne encore.
pub unsafe fn attach(base: usize, size: usize, on_frame: Option<extern "C" fn(extern "C" fn())>) -> bool {
    raw::start::attach(base, size, on_frame.map(names::OnFrame), names::Log(write))
}

pub mod engine {
    pub use super::raw::engine::{frame_number, game_version};

    /// Inscrit `f`, faite à chaque image sur le fil du jeu.
    pub fn every_frame(f: fn()) {
        super::raw::engine::every_frame(super::names::Call::of(f));
    }
}

pub mod script {
    pub use super::raw::script::{call, faulted, reference};

    /// Inscrit `f`, faite à chaque passage du fil de script élu : c'est là que les natives s'appellent.
    pub fn every_turn(f: fn()) {
        super::raw::script::every_turn(super::names::Call::of(f));
    }
}

pub mod natives {
    pub use super::raw::natives::{guards, list, rights};
    pub use crate::shared::natives::Rights;
}

pub mod memory {
    pub use super::raw::memory::read_memory;
}

pub mod player {
    pub use super::raw::player::change;
}

pub mod models {
    pub use super::raw::models::{abandon, ask, exists, joaat_of, joaat_on, keep, refresh, resolve, status};
    pub use crate::shared::models::*;
}

pub mod tasks {
    pub use super::raw::tasks::{create_ped, object, outfit, outfit_piece, pieces, vehicle, vehicle_like, vehicle_prepared, weapon, weapon_like, weapon_object, weapon_pickup};
    pub use crate::shared::tasks::Status;

    /// Plus personne ne veut de cette création : `delete` retire ce qui en naît.
    pub fn abandon(id: u64, delete: fn([u64; 2])) {
        super::raw::tasks::abandon(id, super::names::CallOn::of(delete));
    }

    /// Où en est la demande `id` ; une demande finie (faite ou en échec) est oubliée une fois lue.
    pub fn status(id: u64) -> Option<Status> {
        super::raw::tasks::status(id).map(|s| match s {
            Ok(None) => Status::Pending,
            Ok(Some(e)) => Status::Done(e),
            Err(why) => Status::Failure(why),
        })
    }
}

pub mod game {
    pub use super::raw::game::*;
    pub use crate::shared::Ref;
    pub use crate::shared::game::*;

    pub mod body {
        pub use super::super::raw::body::*;
    }

    pub mod clips {
        use macca_sync::{Clip, clip_flags};
        use super::Ref;
        use super::super::{Relaxed, raw, slots};
        pub use raw::clips::{duration, read};

        /// L'ancienne DLL ne donne qu'un clip, qui peut être la couche supérieure.
        pub fn read_pair(e: Ref) -> (Option<(Clip, u64)>, Option<(Clip, u64)>) {
            if slots::clips::read_pair.load(Relaxed) != 0 {
                return raw::clips::read_pair(e);
            }
            single(read(e))
        }

        fn single(one: Option<(Clip, u64)>) -> (Option<(Clip, u64)>, Option<(Clip, u64)>) {
            if one.is_some_and(|(clip, _)| clip.flags & clip_flags::LAYER != 0) { (None, one) } else { (one, None) }
        }

        #[cfg(test)]
        mod tests {
            use super::*;
            use crate::client::{Entry, address, wanted};

            #[test]
            fn only_the_absent_extension_falls_back() {
                let slots = wanted();
                let pair = slots.iter().find(|s| s.name == "clips::read_pair").unwrap();
                let respawn = slots.iter().find(|s| s.name == "skeleton::film_respawn").unwrap();
                let presence = slots.iter().find(|s| s.name == "game::presence").unwrap();
                let old = slots.iter().find(|s| s.name == "clips::read").unwrap();
                assert_eq!(address(pair, None), Some(0));
                assert_eq!(address(respawn, None), Some(0));
                assert_eq!(address(presence, None), Some(0));
                assert_eq!(address(old, None), None);
                let wrong = Entry { name: &pair.name.as_bytes()[0], len: pair.name.len(), shape: old.shape, call: std::ptr::null() };
                assert_eq!(address(pair, Some(&wrong)), None);
                assert_eq!(address(respawn, Some(&wrong)), None);
                assert_eq!(address(presence, Some(&wrong)), None);
            }

            #[test]
            fn a_legacy_overlay_does_not_take_over_the_body() {
                let main = Some((Clip { dict: 1, clip: 2, ..Clip::NONE }, 9));
                let overlay = Some((Clip { dict: 1, clip: 3, flags: clip_flags::LAYER, ..Clip::NONE }, 8));
                assert_eq!(single(None), (None, None));
                assert_eq!(single(main), (main, None));
                assert_eq!(single(overlay), (None, overlay));
            }
        }
    }

    pub mod clothes {
        pub use super::super::raw::clothes::*;
        pub use crate::shared::clothes::*;
    }

    pub mod cost {
        pub use crate::cost::*;
    }

    pub mod styles {
        pub use super::super::raw::styles::*;
    }
    pub mod held {
        pub use super::super::raw::held::*;
        pub use crate::shared::held::*;
    }

    pub mod weapon {
        pub use super::super::raw::weapon::*;
    }

    pub mod crowd {
        pub use super::super::raw::crowd::*;
    }

    pub mod pools {
        pub use super::super::raw::pools::*;
        pub use crate::shared::pools::*;
    }

    pub mod pad {
        pub use super::super::raw::pad::*;
    }

    pub mod cameras {
        pub use super::super::raw::cameras::*;
    }

    pub mod feed {
        pub use super::super::raw::feed::*;
    }

    pub mod gps {
        pub use super::super::raw::gps::*;
    }

    pub mod ground {
        pub use super::super::raw::ground::*;
    }

    pub mod music {
        pub use super::super::raw::music::*;
    }

    pub mod markers {
        pub use super::super::raw::markers::*;
    }

    pub mod portraits {
        pub use super::super::raw::portraits::*;
    }

    pub mod plates {
        pub use super::super::raw::plates::*;
    }

    pub mod labels {
        pub use super::super::raw::labels::*;
    }

    pub mod settings_keys {
        pub use super::super::raw::settings_keys::*;
    }

    pub mod texts {
        pub use super::super::raw::texts::*;
    }

    pub mod prompts {
        pub use super::super::raw::prompts::*;
    }

    pub mod arrival {
        pub use super::super::raw::arrival::*;
    }
    pub mod population {
        pub use super::super::raw::population::*;
    }
    pub mod hud {
        pub use super::super::raw::hud::*;
        pub use crate::shared::hud::*;
    }

    pub mod save {
        pub use super::super::raw::save::*;
    }

    pub mod loose_files {
        pub use super::super::raw::loose_files::*;
    }

    pub mod map_changes {
        pub use super::super::raw::map_changes::*;
    }

    pub mod added_clothes {
        pub use super::super::raw::added_clothes::*;
    }

    pub mod added_vehicles {
        pub use super::super::raw::added_vehicles::*;
    }

    pub mod added_weapons {
        pub use super::super::raw::added_weapons::*;
    }

    pub mod start_media {
        pub use super::super::raw::start_media::*;
    }

    pub mod melee {
        pub use super::super::raw::melee::*;
        pub use crate::shared::melee::*;
    }

    pub mod doors {
        pub use super::super::raw::doors::*;
        pub use crate::shared::doors::*;
    }

    pub mod watch {
        pub use super::super::raw::watch::*;
        pub use crate::shared::watch::*;
    }

    pub mod heard {
        use super::super::raw::heard as raw;
        pub use crate::shared::heard::*;
        pub use raw::install;

        /// Les derniers faits d'un genre, avec leur heure.
        pub struct Heard<T: 'static> {
            after: fn(u64) -> (Vec<T>, u64),
            recent: fn(u64) -> Vec<T>,
        }

        impl<T> Heard<T> {
            /// Ceux d'après `since_ms`, et l'heure où reprendre.
            pub fn after(&self, since_ms: u64) -> (Vec<T>, u64) {
                let (facts, last) = (self.after)(since_ms);
                (facts, last.max(since_ms))
            }

            /// Un fait de moins de `ms` répond-il à `test` ?
            pub fn any(&self, ms: u64, test: impl Fn(&T) -> bool) -> bool {
                (self.recent)(ms).iter().any(test)
            }
        }

        pub static BLASTS: Heard<Blast> = Heard { after: raw::blasts_after, recent: raw::blasts_recent };
        pub static SPEECH: Heard<Said> = Heard { after: raw::speech_after, recent: raw::speech_recent };
        pub static GLASS: Heard<Impact> = Heard { after: raw::glass_after, recent: raw::glass_recent };
    }

    pub mod drops {
        pub use super::super::raw::drops::{dropped, install, let_go};
    }

    pub mod grab {
        pub use super::super::raw::grab::{install, taken};
    }

    pub mod events {
        pub use super::super::raw::events::{listen, take};
        pub use crate::shared::events::*;
    }

    pub mod programs {
        pub use super::super::raw::programs::{install, rule, seen};
        pub use crate::shared::programs::*;
    }

    pub mod boarding {
        pub use super::super::raw::boarding::{changed, install, keep_wheel};
    }

    pub mod ride {
        pub use super::super::raw::ride::*;
    }

    pub mod controls {
        use super::super::raw::controls as raw;
        use crate::Controls;
        use crate::shared::Ref;
        pub use raw::{has_components, horn, install, let_full_beam, object, read};

        /// Les quatre commandes d'un véhicule, tenues à chaque passe jusqu'à ce que la prise disparaisse.
        pub struct Hold(u64);

        impl Hold {
            pub fn take(v: Ref) -> Option<Hold> {
                raw::hold_take(v).map(Hold)
            }

            /// À chaque passage ; faux si la prise est à refaire.
            pub fn set(&mut self, v: Ref, c: &Controls, now_ms: u64) -> bool {
                raw::hold_set(self.0, v, c, now_ms)
            }

            /// Les passes vues et les demandes trouvées par commande, depuis le dernier appel.
            pub fn counts(&self) -> (u32, [u32; 4]) {
                raw::hold_counts(self.0)
            }
        }

        impl Drop for Hold {
            fn drop(&mut self) {
                raw::hold_free(self.0);
            }
        }
    }

    pub mod vehicle_look {
        pub use super::super::raw::vehicle_look::*;
        pub use crate::shared::vehicle_look::*;
    }

    pub mod vehicle_rail {
        use super::super::raw::vehicle_rail as raw;
        use crate::VehiclePath;
        use crate::shared::Ref;
        pub use crate::shared::turn::turn_between;
        pub use crate::shared::vehicle_rail::*;
        pub use raw::{bodiless, family};

        /// Mène la copie en l'air vers `wanted`.
        pub fn fly(v: Ref, current: [f32; 3], rotation: [f32; 3], wanted: &VehiclePath, spin: [f32; 3]) {
            raw::fly(v, current, rotation, *wanted, spin);
        }

        /// Mène la copie au sol : sa vitesse et son cap, le reste à ses suspensions.
        pub fn lead(v: Ref, current: [f32; 3], rotation: [f32; 3], velocity: [f32; 3], wanted: &VehiclePath, turn: f32) {
            raw::lead(v, current, rotation, velocity, *wanted, turn);
        }

        /// Mène la copie sur l'eau, sa houle à elle.
        pub fn sail(v: Ref, current: [f32; 3], rotation: [f32; 3], wanted: &VehiclePath, spin: [f32; 3]) {
            raw::sail(v, current, rotation, *wanted, spin);
        }
    }

    pub mod gait {
        use super::super::raw::gait as raw;
        pub use crate::shared::gait::*;
        pub use raw::{install, profile};

        /// La prise sur l'allure d'une marionnette, rendue quand elle disparaît.
        pub struct Grip(u64);

        impl Grip {
            /// `e` : l'adresse du personnage, complet.
            pub fn take(e: u64) -> Option<Grip> {
                raw::grip_take(e).map(Grip)
            }

            /// Tient encore le personnage d'adresse `e` ; sinon, le jeu lui en a donné une autre depuis.
            pub fn holds(&self, e: u64) -> bool {
                raw::grip_holds(self.0, e)
            }

            /// L'allure et le cap (radians) à tenir ; `None` : ceux de ses tâches.
            pub fn set(&mut self, walk: Option<(f32, f32)>) {
                raw::grip_set(self.0, walk.map(|(ratio, heading)| [ratio, heading]));
            }

            pub fn walk(&self) -> Option<(f32, f32)> {
                raw::grip_walk(self.0)
            }

            /// Les demandes vues et remplacées depuis le dernier appel.
            pub fn counts(&self) -> (u32, u32) {
                raw::grip_counts(self.0)
            }
        }

        impl Drop for Grip {
            fn drop(&mut self) {
                raw::grip_free(self.0);
            }
        }

        /// Le but de la tâche de marche en cours : le déplacer tourne la marionnette sans l'arrêter.
        pub struct Goal(u64);

        impl Goal {
            /// Le but que l'ordre `target` vient de donner au personnage d'adresse `e`.
            pub fn find(e: u64, target: [f32; 3]) -> Option<Goal> {
                raw::goal_find(e, target).map(Goal)
            }

            /// La même tâche, au même endroit.
            pub fn same(&self, other: &Goal) -> bool {
                raw::goal_same(self.0, other.0)
            }

            /// Le dernier but donné.
            pub fn last(&self) -> [f32; 2] {
                raw::goal_last(self.0)
            }

            /// Le jeu a repris une vieille demande de marche.
            pub fn strayed(&self) -> bool {
                raw::goal_strayed(self.0)
            }

            /// Pour le journal.
            pub fn report(&self) -> String {
                raw::goal_report(self.0)
            }

            /// Déplace le but et le cap d'arrivée ; faux si la tâche n'est plus la nôtre : rien n'est écrit.
            pub fn set(&mut self, target: [f32; 3], heading: f32) -> bool {
                raw::goal_set(self.0, target, heading)
            }
        }

        impl Drop for Goal {
            fn drop(&mut self) {
                raw::goal_free(self.0);
            }
        }
    }

    pub mod rail {
        use super::super::raw::rail as raw;
        use crate::{Pace, Pose};
        pub use raw::{install, keep_time};

        /// La place d'une marionnette, menée à chaque image du jeu, rendue quand elle disparaît.
        pub struct Rail(u64);

        impl Rail {
            pub fn take(e: u64) -> Option<Rail> {
                raw::rail_take(e).map(Rail)
            }

            /// Tient encore le personnage d'adresse `e` ; sinon, le jeu lui en a donné une autre depuis.
            pub fn holds(&self, e: u64) -> bool {
                raw::rail_holds(self.0, e)
            }

            /// La pose à suivre et son allure ; `None` : le jeu la mène.
            pub fn set(&self, path: Option<(&Pose, Pace)>, aloft: bool) {
                raw::rail_set(self.0, path.map(|(at, _)| *at), path.map(|(_, pace)| pace), aloft);
            }

            /// Les pas menés depuis le dernier appel.
            pub fn steps(&self) -> u32 {
                raw::rail_steps(self.0)
            }
        }

        impl Drop for Rail {
            fn drop(&mut self) {
                raw::rail_free(self.0);
            }
        }
    }

    pub mod skeleton {
        use std::sync::{Arc, Mutex};

        use macca_sync::{Hands, NetId};

        use super::super::raw::skeleton as raw;
        use crate::call::Sender;
        use crate::shared::Ref;
        pub use crate::shared::skeleton::*;
        pub use crate::shared::turn::{Quat, conjugate, multiply};
        pub use raw::{arrived, common_ms, install, lend, report, report_waits, set_armed, set_clock, stand_on};

        /// Les poses du corps d'un joueur, rangées dès leur arrivée.
        pub struct Film(u64);

        impl Default for Film {
            fn default() -> Film {
                Film(raw::film_new())
            }
        }

        impl Drop for Film {
            fn drop(&mut self) {
                raw::film_free(self.0);
            }
        }

        fn number(film: &Mutex<Film>) -> u64 {
            film.lock().unwrap_or_else(|e| e.into_inner()).0
        }

        /// Celui de ce joueur, oublié quand plus personne ne le garde.
        pub fn film_of(id: NetId) -> Arc<Mutex<Film>> {
            Arc::new(Mutex::new(Film(raw::film_of(id))))
        }

        /// Avec une ancienne DLL, le film garde son comportement initial.
        pub fn respawn(film: &Mutex<Film>, at: u64) {
            raw::film_respawn(number(film), at);
        }

        /// Ce que mettent ses poses à arriver (ms) ; `None` : trop peu pour le dire.
        pub fn lateness(film: &Mutex<Film>) -> Option<u64> {
            raw::film_lateness(number(film))
        }

        /// Personne n'a encore envoyé de corps pour lui.
        pub fn silent(film: &Mutex<Film>) -> bool {
            raw::film_silent(number(film))
        }

        /// Pour un miroir : mon propre corps y entre à chaque passage, déplacé de `offset`, et y reste `delay_ms`.
        pub fn mirror(film: &Mutex<Film>, me: Ref, now_ms: u64, delay_ms: u64, offset: [f32; 3]) {
            raw::film_mirror(number(film), me, now_ms, delay_ms, offset);
        }

        /// Les doigts d'un joueur.
        pub fn hands_arrived(film: &Mutex<Film>, hands: &Hands) {
            let [right, left] = hands.grips;
            raw::film_hands(number(film), hands.time_ms, &hands.angles, right, left);
        }

        /// À chaque passage du pont : mon personnage est `ped` ; sa pose part si quelqu'un est assez près (`near`).
        pub fn publish(me: Ref, ped: NetId, near: bool, post: impl FnOnce() -> Post) {
            if raw::publish(me, ped, near) {
                raw::publish_by(ped, Sender::of(post()));
            }
        }

        /// Le corps d'une marionnette, rendu au jeu quand elle disparaît.
        pub struct Body(u64);

        impl Body {
            pub fn take(e: Ref, object: u64, film: &Arc<Mutex<Film>>) -> Option<Body> {
                raw::body_take(e, object, number(film)).map(Body)
            }

            /// Où son joueur est debout sur son véhicule, vu de lui : la place de ses pieds à peu près, et son cap.
            pub fn standing(&self) -> Option<([f32; 3], f32)> {
                raw::body_standing(self.0)
            }

            /// Elle montre la pose de son joueur, pas l'animation du jeu.
            pub fn shown(&self) -> bool {
                raw::body_shown(self.0)
            }

            /// Son joueur est assis dans un véhicule, d'après sa dernière pose reçue.
            pub fn sitting(&self) -> bool {
                raw::body_sitting(self.0)
            }

            /// Pendant une tâche du jeu qu'elle joue elle-même, la pose de son joueur n'est pas mise.
            pub fn pause(&self, paused: bool) {
                raw::body_pause(self.0, paused);
            }

            /// Elle montre `shown_ms` maintenant. À chaque passage du pont.
            pub fn set(&self, e: Ref, aboard: Option<u64>, shown_ms: u64) {
                raw::body_set(self.0, e, aboard, shown_ms);
            }
        }

        impl Drop for Body {
            fn drop(&mut self) {
                raw::body_free(self.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une DLL d'essai qui offre ces fonctions, sous ces formes.
    fn plugged(version: u32, functions: &[(&'static str, u64)], wanted: Vec<Slot>) -> Result<(), Refusal> {
        let entries: &'static [Entry] =
            functions.iter().map(|f| Entry { name: &f.0.as_bytes()[0], len: f.0.len(), shape: f.1, call: 8 as *const () }).collect::<Vec<_>>().leak();
        // SAFETY : des entrées qui ne se libèrent jamais ; aucune n'est appelée.
        unsafe { plug(&Offer { version, count: entries.len() as u32, entries: entries.as_ptr() }, 1, wanted) }
    }

    fn slot(name: &'static str, shape: u64) -> Slot {
        Slot { name, shape, at: Box::leak(Box::default()) }
    }

    #[test]
    fn a_data_dll_is_plugged_whole_or_not_at_all() {
        let one = slot("lists_test::one", 1);
        let at = one.at;
        assert_eq!(plugged(2, &[("lists_test::one", 1)], vec![slot("lists_test::one", 1)]), Err(Refusal::Version(2, 1)));
        let two = slot("lists_test::two", 2);
        assert_eq!(plugged(1, &[("lists_test::one", 1)], vec![one, two]), Err(Refusal::Missing(vec!["lists_test::two"])));
        assert_eq!(at.load(Relaxed), 0, "rien n'est branché à moitié");
        let again = slot("lists_test::one", 1);
        let at = again.at;
        assert_eq!(plugged(1, &[("lists_test::one", 1)], vec![again]), Ok(()));
        assert_eq!(at.load(Relaxed), 8);
        let twice = plugged(1, &[("lists_test::three", 3), ("lists_test::one", 1)], vec![slot("lists_test::three", 3)]);
        assert_eq!(twice, Err(Refusal::Twice("lists_test::one".into())), "offert par deux DLL : refusé, quel que soit l'ordre");
    }

    #[test]
    fn without_its_dll_a_list_is_empty() {
        assert!(scripts::family("races").is_empty() && !scripts::checked(1) && scripts::checked_names().is_empty());
        assert!(event_shapes::kinds("", true).is_empty() && event_shapes::name(1).is_empty() && event_shapes::read(1, &[0; 4]).is_empty());
    }
}
