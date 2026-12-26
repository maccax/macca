//! Un nom que le jeu n'a pas se dit à la console, une fois, avec la ligne du script.

use super::Bench;

/// Une fonction qui n'existe pas : son nom, et le plus proche ; un champ vide d'une table, rien de plus.
#[test]
fn a_missing_function_is_named_with_the_nearest_one() {
    let mut b = Bench::new();
    let code = r#"CreateThread(function() DrawRect(0.5, 0.5, 0.1, 0.1) end)
CreateThread(function() local t = {} if NotThere then end t.nothing() end)
CreateThread(function()
    Citizen.CreateThread(function()
        SetEntityCoord(PlayerPedId(), 1.0, 2.0, 3.0)
    end)
end)
CreateThread(function() CLOSED(1) end)"#;
    // Une native connue, pas encore ouverte : la première de la table, la liste change à chaque version.
    let closed = crate::natives::TableNatives::builtin().exploration.values().map(|n| n.name.clone()).filter(|n| !n.starts_with("Unnamed_")).min().unwrap();
    let code = code.replace("CLOSED", &closed);
    b.simple("sp-a", &code, "");
    b.launch_client_alone();
    b.rounds(3);
    let lines: Vec<String> = b.lines().into_iter().filter(|l| l.contains("nil value")).collect();
    assert_eq!(lines.len(), 4, "{lines:?}");
    let not_open = format!("cl.lua:8: attempt to call a nil value ('{closed}' is a native of the game that Macca has not opened yet: its page says \"status: experimental\")");
    assert!(lines.iter().any(|l| l.contains(&not_open)), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("cl.lua:1: attempt to call a nil value (there is no function called 'DrawRect': did you mean DrawRectRt?)")), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("cl.lua:2: attempt to call a nil value") && !l.contains("no function called")), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("cl.lua:5: attempt to call a nil value (there is no function called 'SetEntityCoord': did you mean SetEntityCoords?)")), "{lines:?}");
}

fn told(b: &Bench) -> Vec<String> {
    b.lines().into_iter().filter(|l| l.contains("the game has no") || l.contains("looped effect")).collect()
}

#[test]
fn a_name_the_game_does_not_have_is_told_once() {
    let mut b = Bench::new();
    let code = r#"local at, still, me = vector3(1.0, 2.0, 3.0), vector3(0.0, 0.0, 0.0), PlayerPedId()
for _ = 1, 3 do
    StartParticleFxLoopedAtCoord('bulb_g_01', at, still, 1.0, false, false, false)
    StartParticleFxNonLoopedAtCoord('bulb_g_01', at, still, 1.0, false, false, false)
    StartParticleFxNonLoopedAtCoord('not_an_effect', at, still, 1.0, false, false, false)
    TaskStartScenarioInPlaceHash(me, 'DPS_Lean_Counter_Front', 0, true, 0, 0.5, false)
    TaskStartScenarioInPlaceHash(me, 0x12345678, 0, true, 0, 0.5, false)
    RequestAnimDict('amb@not_there')
end"#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    b.rounds(2);
    let lines = told(&b);
    for line in [
        "cl.lua:4: StartParticleFxNonLoopedAtCoord: 'bulb_g_01' is a looped effect: start it with StartParticleFxLoopedAtCoord",
        "cl.lua:5: StartParticleFxNonLoopedAtCoord: the game has no effect called 'not_an_effect'",
        "cl.lua:7: TaskStartScenarioInPlaceHash: the game has no scenario called 0x12345678",
        "cl.lua:8: RequestAnimDict: the game has no animation dictionary called 'amb@not_there'",
    ] {
        assert_eq!(lines.iter().filter(|l| l.contains(line)).count(), 1, "{line} : {lines:?}");
    }
    assert_eq!(lines.len(), 4, "{lines:?}");
    // Le jeu a celui-là.
    let exists = crate::natives::TableNatives::builtin().find("DoesAnimDictExist").unwrap().id;
    let mut yes = [0; crate::host::RETURN_SLOTS];
    yes[0] = 1;
    b.host.returns(exists, yes);
    b.client_side::<()>("sp-a", "RequestAnimDict('amb@there')");
    assert_eq!(told(&b), [""; 0]);
}
