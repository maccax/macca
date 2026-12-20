//! Ce que le jeu fait mal dans ses propres natives, corrigé sans changer leur forme : la fonction d'ici passe d'abord, puis la native répond.

use super::fast::{Args, Direct, Returned, Stack};

const ENTITY_EXISTS: u32 = 10220;
const TYRE_BURST: u32 = 15539;
/// Les natives appelées par leur numéro, et leur nom.
pub(crate) static NATIVES: [(u32, &str); 2] = [(ENTITY_EXISTS, "DoesEntityExist"), (TYRE_BURST, "SetVehicleTyreBurst")];

/// Un numéro que la couche ne connaît plus, ou `nil` : l'entité n'existe pas, sans erreur.
fn entity_exists(s: &Stack) -> Returned {
    match s.entity(1) {
        Ok(e) => s.give_bool(s.call(ENTITY_EXISTS, Args::new().entity(e), 1)?[0] as u8 != 0),
        Err(_) => s.give_bool(false),
    }
}

/// Le premier coup sur les pneus d'un véhicule neuf est perdu : un coup sans dégâts d'abord, puis la native donne le vrai (essai `premier-b`).
fn burst_tyre(s: &Stack) -> Returned {
    let wheel = s.integer(2);
    if (0..8).contains(&wheel) {
        s.call(TYRE_BURST, Args::new().entity(s.entity(1)?).integer(wheel).flag(false).float(0.0), 0)?;
    }
    Ok(None)
}

/// Le jeu voit toujours une manette : la couche sait ce que le joueur a touché en dernier.
fn on_keyboard(s: &Stack) -> Returned {
    s.give_bool(!s.engine.on_pad.get())
}

pub(super) const FUNCTIONS: &[(&str, Direct)] =
    &[("DoesEntityExist", entity_exists), ("SetVehicleTyreBurst", burst_tyre), ("IsUsingKeyboardAndMouse", on_keyboard)];
