//! La plaque qu'un script a choisie pour un véhicule partagé : une clé de son état (`Entity(v).state`), que chaque jeu remet sur
//! sa copie quand elle naît.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use super::Engine;
use crate::value::ScriptValue;

/// La clé, écrite aussi dans prelude.lua.
pub(super) const KEY: &str = "macca:plate";
const EVERY_US: u64 = 500_000;

#[derive(Default)]
pub(super) struct Plates {
    next: Cell<u64>,
    /// Les plaques déjà mises : le véhicule, par son numéro réseau, et le texte.
    put: RefCell<HashMap<i64, ([u64; 2], String)>>,
}

impl Engine {
    /// Deux fois par seconde : les plaques choisies qui manquent à une copie. Un véhicule incomplet attend le tour suivant.
    pub(super) fn follow_plates(&self, now: u64) {
        let Some(host) = self.host.as_deref().filter(|_| !self.server() && now >= self.plates.next.get()) else { return };
        self.plates.next.set(now + EVERY_US);
        let wanted = self.entities_with(KEY);
        let mut put = self.plates.put.borrow_mut();
        put.retain(|id, _| wanted.iter().any(|w| w.0 == *id));
        for (id, value) in wanted {
            let (ScriptValue::Text(text), Some(vehicle)) = (value, host.network_entity(id)) else { continue };
            let text = String::from_utf8_lossy(&text).into_owned();
            if put.get(&id).is_none_or(|p| p.0 != vehicle || p.1 != text) && host.set_plate(vehicle, &text) {
                put.insert(id, (vehicle, text));
            }
        }
    }
}
