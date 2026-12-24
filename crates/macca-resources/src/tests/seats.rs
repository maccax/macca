//! La ressource de base `[macca]/macca-seats` (17/12/2026) : les touches des chiffres changent de place dans le véhicule où l'on
//! est assis, par SetPedIntoVehicle ; la place doit exister et être libre.

use super::Bench;
use crate::client::Order;
use crate::natives::TableNatives;

const MANIFEST: &str = include_str!("../../../../server/resources/[macca]/macca-seats/manifest.lua");
const MAIN: &str = include_str!("../../../../server/resources/[macca]/macca-seats/bootstrap/sh_main.lua");
const FR: &str = include_str!("../../../../server/resources/[macca]/macca-seats/locales/fr.lua");
const EN: &str = include_str!("../../../../server/resources/[macca]/macca-seats/locales/en.lua");
const SEATS: &str = include_str!("../../../../server/resources/[macca]/macca-seats/modules/seats/cl_seats.lua");

const PED: [u64; 2] = [0xaaaa_bbbb_cccc_dddd, 0x1111];
const CAR: [u64; 2] = [0x1234_5678_9abc_def0, 0x2222];

fn id(name: &str) -> u32 {
    TableNatives::builtin().find(name).unwrap_or_else(|| panic!("{name} n'est pas ouverte")).id
}

/// Le joueur assis dans une voiture de trois places passagers, toutes libres (le faux hôte rend la même chose à chaque appel).
fn seated() -> Bench {
    let mut b = Bench::new();
    b.settings.language = Some("fr".to_owned());
    for (path, text) in [("manifest.lua", MANIFEST), ("bootstrap/sh_main.lua", MAIN), ("locales/fr.lua", FR), ("locales/en.lua", EN), ("modules/seats/cl_seats.lua", SEATS)] {
        b.write(&format!("macca-seats/{path}"), text);
    }
    b.write("resources.cfg", "ensure macca-seats\n");
    b.host.returns(id("PlayerPedId"), [PED[0], PED[1], 0, 0]);
    b.host.returns(id("GetVehiclePedIsUsing"), [CAR[0], CAR[1], 0, 0]);
    b.host.returns(id("IsPedSittingInAnyVehicle"), [1, 0, 0, 0]);
    b.host.returns(id("GetVehicleMaxNumberOfPassengers"), [3, 0, 0, 0]);
    b.launch_client_alone();
    b.lines();
    b.host.calls();
    b
}

fn key(b: &Bench, vk: u16) {
    let orders = b.orders.clone().unwrap();
    orders.send(Order::Key(vk, true)).unwrap();
    orders.send(Order::Key(vk, false)).unwrap();
    b.round();
}

#[test]
fn a_digit_key_moves_to_that_seat_if_it_exists() {
    let b = seated();
    let into = id("SetPedIntoVehicle");
    // La touche 3 : la place 1 (la première derrière).
    key(&b, 0x33);
    let calls: Vec<_> = b.host.calls().into_iter().filter(|c| c.id == into).collect();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].arguments, [PED[0], PED[1], CAR[0], CAR[1], 1]);
    assert!(b.lines().is_empty(), "rien à dire");
    // La touche 9 : la place 7, que cette voiture n'a pas.
    b.host.set_time(10_000);
    key(&b, 0x39);
    assert!(!b.host.calls().iter().any(|c| c.id == into));
    assert_eq!(b.lines(), ["[macca-seats] Ce véhicule n'a pas de place 9."]);
    // Tenue, la touche ne refait rien avant Config.EveryMs.
    key(&b, 0x32);
    assert!(!b.host.calls().iter().any(|c| c.id == into));
}

#[test]
fn on_foot_the_digit_keys_do_nothing() {
    let b = seated();
    b.host.returns(id("GetVehiclePedIsUsing"), [0, 0, 0, 0]);
    key(&b, 0x32);
    assert!(!b.host.calls().iter().any(|c| c.id == id("SetPedIntoVehicle")));
    assert!(b.lines().is_empty());
}
