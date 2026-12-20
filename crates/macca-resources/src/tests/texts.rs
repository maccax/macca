//! Un texte d'une ressource dans l'affichage du jeu.

use super::Bench;

fn bench() -> Bench {
    let mut b = Bench::new();
    b.simple("affichage", "", "");
    b.launch_client_alone();
    shown(&b);
    b
}

fn shown(b: &Bench) -> Vec<String> {
    std::mem::take(&mut *b.host.screen.lock().unwrap())
}

#[test]
fn a_resource_writes_in_the_messages_of_the_game() {
    let b = bench();
    let said = b.client_side::<String>(
        "affichage",
        "local blip, prompt = SetBlipName(4, 'Garage'), UiPromptSetLiteralText(2, 'Ouvrir')
         local goal, busy = UilogSetCachedObjective('Suivez la voiture'), BusyspinnerSetText('Chargement')
         local help, kept = UiFeedPostHelp('Approchez'), UiFeedPostToast('Garage', nil, -1)
         UiFeedPostCentral('MISSION', 'Réussie', nil, 4)
         UiFeedPostGameUpdate('Carte mise à jour', 2.5)
         local all = { blip, prompt, goal, busy, help, kept, UiFeedPostTicker('') }
         for i, v in ipairs(all) do all[i] = tostring(v) end
         return table.concat(all, ' ')",
    );
    assert_eq!(said, "true true true true 74 82 0");
    assert_eq!(
        shown(&b),
        [
            "repère 4 : Garage",
            "invite 2 : Ouvrir",
            "consigne : Suivez la voiture",
            "attente : Chargement",
            "fil 4, 5 s, style 0 : Approchez |  | ",
            "fil 12, -1 s, style 0 : Garage |  | ",
            "fil 1, 4 s, style 0 : MISSION | Réussie | ",
            "fil 3, 2.5 s, style 6ed20db5 : Carte mise à jour |  | ",
            "fil 11, 5 s, style 0 :  |  | ",
        ]
    );
    // Ce qu'elle a laissé part avec elle : le message gardé, pas celui que le jeu retire lui-même.
    b.client.as_ref().unwrap().engine().stop("affichage");
    assert_eq!(shown(&b), ["fil 12 : 82 retiré"]);
}

#[test]
fn a_wrong_message_says_what_is_expected() {
    let b = bench();
    for (code, why) in [
        ("UiFeedPostTicker()", "UiFeedPostTicker: argument 1 (text): a string is expected"),
        ("UiFeedPostTicker('a', 0)", "argument 2 (seconds): more than 0"),
        ("UiFeedPostToast('a', 'b', 'c')", "argument 3 (seconds): a number is expected"),
    ] {
        let said = b.client_side::<String>("affichage", &format!("local ok, e = pcall(function() {code} end) return tostring(e)"));
        assert!(said.contains(why), "{code} : {said}");
    }
}

/// Le jeu répond toujours « manette » : la couche dit ce que le joueur a touché en dernier.
#[test]
fn the_last_device_touched_is_known() {
    let b = bench();
    let asked = || b.client_side::<bool>("affichage", "return IsUsingKeyboardAndMouse()");
    assert!(asked());
    let engine = b.client.as_ref().unwrap().engine();
    engine.key(crate::keyboard::PAD + 2, true);
    assert!(!asked());
    engine.key(0x45, true);
    assert!(asked());
}
