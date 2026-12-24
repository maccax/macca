//! Ce que le jeu fait mal dans ses propres natives, corrigé sans changer leur forme : la fonction d'ici passe d'abord, puis la native répond.

use super::fast::{Args, Direct, Returned, Stack};

const ENTITY_EXISTS: u32 = 10220;
const TYRE_BURST: u32 = 15539;
const SET_AMMO: u32 = 12877;
const GET_AMMO: u32 = 10452;
const SET_WAYPOINT: u32 = 14166;
const GROUND: u32 = 13416;
const PLAYER_PED: u32 = 12570;
const PLACE: u32 = 10348;
/// Les natives appelées par leur numéro, et leur nom.
pub(crate) static NATIVES: [(u32, &str); 8] = [
    (ENTITY_EXISTS, "DoesEntityExist"),
    (TYRE_BURST, "SetVehicleTyreBurst"),
    (SET_AMMO, "SetPedAmmoByType"),
    (GET_AMMO, "GetPedAmmoByType"),
    (SET_WAYPOINT, "SetNewWaypoint"),
    (GROUND, "GetGroundZAndNormalFor3dCoord"),
    (PLAYER_PED, "PlayerPedId"),
    (PLACE, "GetEntityCoords"),
];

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

/// Le jeu ne baisse un compte de munitions que sous USED, DROPPED ou GIVEN, et sous une autre raison il ne fait rien : sans raison du script, celle qui convient.
fn set_ammo(s: &Stack) -> Returned {
    let (Ok(ped), Some(wanted), false) = (s.entity(1), s.number(3), s.given(4)) else { return Ok(None) };
    let (kind, wanted) = (u64::from(s.hash(2)), wanted.floor() as i64);
    if wanted >= i64::from(s.call(GET_AMMO, Args::new().entity(ped).wide(kind), 1)?[0] as i32) {
        return Ok(None);
    }
    s.call(SET_AMMO, Args::new().entity(ped).wide(kind).integer(wanted).wide(crate::hash::joaat(b"USED").into()), 0)?;
    Ok(Some(0))
}

/// Un point sur la carte n'a pas de hauteur : le sol s'il est chargé, sinon la hauteur du joueur. À 0, il serait sous la ville.
fn set_waypoint(s: &Stack) -> Returned {
    let Ok([Some(x), Some(y), None]) = s.flat::<3>(1) else { return Ok(None) };
    // Alignées, avec de la place en plus, comme les variables du chemin court.
    let (mut ground, mut normal) = ([0u128; 5], [0u128; 5]);
    let probe = Args::new().vector([x, y, 1000.0]).wide(ground.as_mut_ptr() as u64).wide(normal.as_mut_ptr() as u64);
    let z = if s.call(GROUND, probe, 1)?[0] as u8 != 0 {
        f32::from_bits(ground[0] as u32)
    } else {
        let me = s.call(PLAYER_PED, Args::new(), 2)?;
        f32::from_bits(s.call(PLACE, Args::new().entity(me).flag(true), 2)?[1] as u32)
    };
    s.call(SET_WAYPOINT, Args::new().float(x).float(y).float(z).integer(0), 0)?;
    Ok(Some(0))
}

/// Le jeu voit toujours une manette : la couche sait ce que le joueur a touché en dernier.
fn on_keyboard(s: &Stack) -> Returned {
    s.give_bool(!s.engine.on_pad.get())
}

pub(super) const FUNCTIONS: &[(&str, Direct)] =
    &[("DoesEntityExist", entity_exists), ("SetVehicleTyreBurst", burst_tyre), ("SetPedAmmoByType", set_ammo), ("SetNewWaypoint", set_waypoint), ("IsUsingKeyboardAndMouse", on_keyboard)];
