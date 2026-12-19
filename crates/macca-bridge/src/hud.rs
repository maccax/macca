//! Le menu pause refusé (`DisableFrontendThisFrame`, `SetPauseMenuDisabled`) suit le même chemin, sous un numéro à part.
//! L'affichage du jeu demandé par les ressources : les emplacements cachés pour le tick (`HideHudComponentThisFrame`) et
//! jusqu'à la levée (`SetHudComponentHidden`, `DisplayRadar`), par ressource. Après chaque tick du client, leur union va au jeu. L'accroche est posée
//! au lancement, avec les autres ([`crate::puppets::install`]).

use std::collections::HashMap;
use std::sync::Mutex;

use crate::game::hud;

#[derive(Default)]
struct Wanted {
    /// Par ressource, jusqu'à la levée.
    kept: HashMap<String, u128>,
    /// Demandés pendant ce tick.
    frame: u128,
    /// Ce que le jeu a reçu.
    applied: u128,
}

/// Le numéro du menu pause, juste après ceux de l'affichage.
const PAUSE_MENU: u32 = macca_resources::PAUSE_MENU_SLOT;
const _: () = assert!(PAUSE_MENU == hud::SLOTS);

static WANTED: Mutex<Option<Wanted>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Wanted) -> R) -> R {
    f(WANTED.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Wanted::default))
}

pub fn request(resource: &str, slot: u32, hidden: bool, frame: bool) {
    if slot > PAUSE_MENU {
        return;
    }
    let bit = 1u128 << slot;
    with(|w| match (frame, hidden) {
        (true, true) => w.frame |= bit,
        (true, false) => {}
        (false, true) => *w.kept.entry(resource.to_owned()).or_default() |= bit,
        (false, false) => {
            if let Some(k) = w.kept.get_mut(resource) {
                *k &= !bit;
            }
        }
    });
}

pub fn release(resource: &str) {
    with(|w| w.kept.remove(resource));
}

/// Après le tick du client : l'union des demandes au jeu, les changements seulement.
pub fn turn() {
    with(|w| {
        let now = w.kept.values().fold(std::mem::take(&mut w.frame), |a, &k| a | k);
        let changed = now ^ w.applied;
        if changed == 0 {
            return;
        }
        for slot in (0..hud::SLOTS).filter(|&s| changed & (1u128 << s) != 0) {
            hud::hide(slot, now & (1u128 << slot) != 0);
        }
        if changed & (1u128 << PAUSE_MENU) != 0 {
            hud::block_pause_menu(now & (1u128 << PAUSE_MENU) != 0);
        }
        w.applied = now;
    });
}
