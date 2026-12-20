//! `macca-compat.dll` vue d'un script : ses fonctions existent quand elle est là, et pas autrement.

use super::Bench;

const ON_SCREEN: u32 = 13449;

fn bench(with: bool) -> Bench {
    let mut b = Bench::new();
    if with {
        // SAFETY : la même forme (le même fichier), fixe.
        let _ = b.host.compat.set(unsafe { &*macca_compat::macca_compat().cast() });
    }
    b.simple("ecran", "", "");
    b.launch_client_alone();
    b.host.screen.lock().unwrap().clear();
    b
}

#[test]
fn a_script_draws_with_the_dll_and_the_picture_empties_when_it_stops() {
    let b = bench(true);
    b.client_side::<()>(
        "ecran",
        "CreateThread(function()
            while true do
                BeginTextCommandDisplayText('STRING')
                AddTextComponentSubstringPlayerName('Bonjour')
                EndTextCommandDisplayText(0.5, 0.25)
                DrawLine(vector3(0, 0, 0), 5.0, 0.0, 0.0, 255, 0, 0, 255)
                Wait(0)
            end
        end)",
    );
    b.rounds(3);
    let shown = std::mem::take(&mut *b.host.screen.lock().unwrap());
    assert_eq!(shown, [r#"[["Bonjour",0.5,0.25,0.5,0,255,255,255,255,0,0,1,0]]"#], "une seule fois : elle ne change pas");
    let shapes = std::mem::take(&mut *b.host.shapes.lock().unwrap());
    assert!(shapes.len() >= 2 && shapes.iter().all(|s| s.len() == 12), "à chaque image");
    assert_eq!(shapes[0][0].color, [255, 0, 0, 255]);
    b.client.as_ref().unwrap().engine().stop("ecran");
    b.rounds(2);
    assert_eq!(*b.host.screen.lock().unwrap(), ["[]"]);
    assert_eq!(b.host.shapes.lock().unwrap().iter().map(Vec::len).collect::<Vec<_>>(), [0]);
}

#[test]
fn the_player_answers_a_script() {
    let b = bench(true);
    b.client_side::<()>("ecran", "DisplayOnscreenKeyboard(1, 'Votre nom', '', 'Jason', '', '', '', 20)");
    assert_eq!(b.client_side::<f64>("ecran", "return UpdateOnscreenKeyboard()"), 0.0);
    let engine = b.client.as_ref().unwrap().engine();
    engine.typed(0, Some("Lucia"));
    assert_eq!(b.client_side::<(f64, String)>("ecran", "return UpdateOnscreenKeyboard(), GetOnscreenKeyboardResult()"), (1.0, "Lucia".into()));
}

#[test]
fn a_place_of_the_world_is_asked_to_the_game() {
    let b = bench(true);
    b.host.returns(ON_SCREEN, [1, 0, 0, 0]);
    b.host.writes(ON_SCREEN, 2, &0.75f32.to_le_bytes());
    b.host.writes(ON_SCREEN, 3, &0.5f32.to_le_bytes());
    b.client_side::<()>("ecran", "SetDrawOrigin(1.0, 2.0, 3.0, 0) SetTextEntry('STRING') AddTextComponentString('ici') DrawText(0.0, 0.0) ClearDrawOrigin()");
    b.rounds(1);
    assert!(b.host.screen.lock().unwrap()[0].starts_with(r#"[["ici",0.75,0.5,"#), "{:?}", b.host.screen.lock().unwrap());
}

#[test]
fn without_the_dll_its_functions_do_not_exist() {
    let b = bench(false);
    assert!(b.client_side::<bool>("ecran", "return DrawText == nil and DrawLine == nil and DisplayOnscreenKeyboard == nil"));
    b.rounds(2);
    assert!(b.host.screen.lock().unwrap().is_empty() && b.host.shapes.lock().unwrap().is_empty());
}
