//! Les commandes du joueur par leur numéro du jeu précédent, de 0 à 360, que la couche lit elle-même ([`super::controls`]). le jeu les nomme par une
//! empreinte : tout autre nombre va à sa native.

use super::controls::{self, Ask};
use super::fast::{Direct, Returned, Stack};

const NORMALS: u32 = 1;

/// Le deuxième argument, si c'est un numéro du jeu précédent.
fn control(s: &Stack, at: i32) -> Option<usize> {
    s.number(at).filter(|n| (0.0..=360.0).contains(n)).map(|n| n as usize)
}

fn state(s: &Stack, ask: Ask, even_off: bool, wanted: bool) -> Returned {
    let Some(n) = control(s, 2) else { return Ok(None) };
    let tick = s.engine.tick_number.get();
    s.give_bool(((even_off || !s.engine.controls.is_off(n, tick)) && s.engine.controls.state(n, ask, tick)) == wanted)
}
fn pressed(s: &Stack) -> Returned {
    state(s, Ask::Down, false, true)
}
fn just_pressed(s: &Stack) -> Returned {
    state(s, Ask::Pressed, false, true)
}
fn just_released(s: &Stack) -> Returned {
    state(s, Ask::Released, false, true)
}
fn released(s: &Stack) -> Returned {
    state(s, Ask::Down, false, false)
}
fn disabled_pressed(s: &Stack) -> Returned {
    state(s, Ask::Down, true, true)
}
fn disabled_just_pressed(s: &Stack) -> Returned {
    state(s, Ask::Pressed, true, true)
}
fn disabled_just_released(s: &Stack) -> Returned {
    state(s, Ask::Released, true, true)
}
fn disabled_released(s: &Stack) -> Returned {
    state(s, Ask::Down, true, false)
}

/// Couper ou rendre une commande, ici et dans le jeu.
fn turn(s: &Stack, on: bool) -> Returned {
    let Some(n) = control(s, 2) else { return Ok(None) };
    s.engine.controls.turn(n, on, s.engine.tick_number.get());
    if let Some(known) = controls::table().get(n) {
        s.engine.cut_in_game(known.hash, on);
    }
    Ok(Some(0))
}
fn disable(s: &Stack) -> Returned {
    turn(s, false)
}
fn enable(s: &Stack) -> Returned {
    turn(s, true)
}
fn disable_all(s: &Stack) -> Returned {
    s.engine.controls.turn_all_off(s.engine.tick_number.get());
    Ok(Some(0))
}
fn enable_all(s: &Stack) -> Returned {
    s.engine.controls.turn_all_on();
    Ok(Some(0))
}
fn is_enabled(s: &Stack) -> Returned {
    s.give_bool(!s.engine.controls.is_off(s.integer(2) as usize, s.engine.tick_number.get()))
}

/// Un axe se lit dans le jeu ; une touche vaut 1. Le curseur (239 et 240) n'a pas d'équivalent : le milieu de l'écran, qui n'est sur aucun menu.
fn normal(s: &Stack, even_off: bool) -> Returned {
    let Some(n) = control(s, 2) else { return Ok(None) };
    let tick = s.engine.tick_number.get();
    if !even_off && s.engine.controls.is_off(n, tick) {
        return s.give_number(0.0);
    }
    if n == 239 || n == 240 {
        return s.give_number(0.5);
    }
    if s.engine.controls.state(n, Ask::Down, tick) {
        return s.give_number(1.0);
    }
    let Some(known) = controls::table().get(n) else { return s.give_number(0.0) };
    if even_off {
        s.host().inspect(|h| h.read_disabled_controls(true));
    }
    let read = s.native(s.own, &[s.integer(1) as i32 as i64 as u64, known.hash.into()], NORMALS);
    if even_off {
        s.host().inspect(|h| h.read_disabled_controls(false));
    }
    s.give_number(f32::from_bits(read?[0] as u32).into())
}
fn control_normal(s: &Stack) -> Returned {
    normal(s, false)
}
fn disabled_control_normal(s: &Stack) -> Returned {
    normal(s, true)
}

/// Le jeu voit toujours une manette : lui répondrait faux à qui joue au clavier.
fn on_keyboard(s: &Stack) -> Returned {
    s.give_bool(!s.engine.controls.on_pad())
}

pub(super) const FUNCTIONS: &[(&str, Direct)] = &[
    ("DisableAllControlActions", disable_all),
    ("EnableAllControlActions", enable_all),
    ("IsControlEnabled", is_enabled),
    ("IsUsingKeyboard", on_keyboard),
    ("IsInputDisabled", on_keyboard),
];

/// Les natives du jeu qui répondent d'ici à un numéro du jeu précédent.
pub(super) const OVER: &[(&str, Direct)] = &[
    ("IsControlPressed", pressed),
    ("IsControlJustPressed", just_pressed),
    ("IsControlJustReleased", just_released),
    ("IsControlReleased", released),
    ("IsDisabledControlPressed", disabled_pressed),
    ("IsDisabledControlJustPressed", disabled_just_pressed),
    ("IsDisabledControlJustReleased", disabled_just_released),
    ("IsDisabledControlReleased", disabled_released),
    ("DisableControlAction", disable),
    ("EnableControlAction", enable),
    ("GetControlNormal", control_normal),
    ("GetControlUnboundNormal", control_normal),
    ("GetDisabledControlNormal", disabled_control_normal),
    ("GetDisabledControlUnboundNormal", disabled_control_normal),
    ("IsUsingKeyboardAndMouse", on_keyboard),
];
