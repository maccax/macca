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
        ("UiFeedPostMission('a', 5, {})", "argument 3 (style): a name or its hash is expected"),
    ] {
        let said = b.client_side::<String>("affichage", &format!("local ok, e = pcall(function() {code} end) return tostring(e)"));
        assert!(said.contains(why), "{code} : {said}");
    }
}

/// La page dit « un nom ou son empreinte » : le nom était refusé (24/12/2026).
#[test]
fn the_style_of_a_message_is_a_name_or_its_hash() {
    let b = bench();
    b.client_side::<()>("affichage", "UiFeedPostMission('a', 5, 'some_style') UiFeedPostMission('b', 5, joaat('some_style')) UiFeedPostMission('c')");
    let style = crate::hash::joaat(b"some_style");
    assert_eq!(shown(&b), [format!("fil 6, 5 s, style {style:x} : a |  | "), format!("fil 6, 5 s, style {style:x} : b |  | "), "fil 6, 5 s, style 0 : c |  | ".to_owned()]);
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

#[test]
fn the_music_volume_goes_back_with_its_resource() {
    let b = bench();
    let run = |code: &str| b.client_side::<String>("affichage", &format!("{code} return 'fait'"));
    run("assert(SetMusicVolume(-6) == true) SetMusicVolume(-150, 2.5) SetMusicVolume(3, 90)");
    assert_eq!(shown(&b), ["musique de affichage : -6 dB en 0 s", "musique de affichage : -100 dB en 2.5 s", "musique de affichage : 0 dB en 60 s"]);
    for (code, why) in [("SetMusicVolume()", "a volume in decibels"), ("SetMusicVolume(0/0)", "a volume in decibels"), ("SetMusicVolume(-6, -1)", "a number of seconds")] {
        let error = b.client_side::<String>("affichage", &format!("local ok, e = pcall(function() {code} end) return tostring(e)"));
        assert!(error.contains(why), "{code} : {error}");
    }
    b.client.as_ref().unwrap().engine().stop("affichage");
    assert_eq!(shown(&b), ["musique de affichage rendue"], "la ressource arrêtée rend la musique du jeu");
}

#[test]
fn a_route_follows_the_points_of_the_script() {
    let b = bench();
    let run = |code: &str| b.client_side::<String>("affichage", &format!("{code} return 'fait'"));
    run("StartGpsMultiRoute('COLOR_RED')
         AddPointToGpsMultiRoute(1, 2, 3)
         AddPointToGpsMultiRoute(vector3(4, 5, 6))");
    assert!(shown(&b).is_empty(), "rien avant d'être demandé");
    run("SetGpsMultiRouteRender(true) SetGpsMultiRouteRender(false) SetGpsMultiRouteRender(true) ClearGpsMultiRoute()");
    let route = "trajet de affichage : [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]], 333fc632, par les routes";
    let seen = shown(&b);
    assert_eq!((seen[0].as_str(), seen[2].as_str()), (route, route), "cachée, elle garde ses points");
    assert!(seen[1].starts_with("trajet de affichage : [],") && seen[3].starts_with("trajet de affichage : [],"));
    run("StartGpsMultiRoute() AddPointToGpsMultiRoute(7, 8, 9) SetGpsMultiRouteRender(true)");
    assert_eq!(shown(&b), ["trajet de affichage : [[7.0, 8.0, 9.0]], 490deb3, par les routes"], "une nouvelle, de la couleur d'un objectif");
    run("StartGpsCustomRoute() AddPointToGpsCustomRoute(1, 1, 1) AddPointToGpsCustomRoute(2, 2, 2) SetGpsCustomRouteRender(true, 8, 8)");
    assert_eq!(shown(&b), ["trajet de affichage : [[1.0, 1.0, 1.0], [2.0, 2.0, 2.0]], 490deb3, tel quel"], "la ligne telle quelle, avec ses propres points");
    for (code, why) in [
        ("ClearGpsMultiRoute() SetGpsMultiRouteRender(true)", "add points to the route first"),
        ("AddPointToGpsMultiRoute(1, 2)", "three numbers or a vector3"),
        ("AddPointToGpsMultiRoute(0/0, 1, 2) SetGpsMultiRouteRender(true)", "a point of the route is not a place"),
    ] {
        let said = run(&format!("local ok, e = pcall(function() {code} end) do return tostring(e) end"));
        assert!(said.contains(why), "{code} : {said}");
    }
    run("StartGpsMultiRoute() AddPointToGpsMultiRoute(7, 8, 9) SetGpsMultiRouteRender(true)");
    b.client.as_ref().unwrap().engine().stop("affichage");
    assert!(shown(&b).contains(&"trajet de affichage rendu".to_owned()));
}

#[test]
fn a_marker_takes_vectors_or_numbers() {
    let b = bench();
    b.client_side::<()>(
        "affichage",
        "DrawMarker(0x94FDAE17, vector3(1, 2, 3), 0.0, 0.0, 0.0, vector3(0, 0, 90), 2.0, 2.0, 0.5, 255, 0, 80, 120)
         DrawMarker('MARKERTYPE_CYLINDER', 1, 2, 3)",
    );
    let shown = shown(&b);
    assert_eq!(shown[0], "Marker { shape: 2499653143, at: [1.0, 2.0, 3.0], direction: [0.0, 0.0, 0.0], rotation: [0.0, 0.0, 1.5707964], scale: [2.0, 2.0, 0.5], color: [255, 0, 80, 120] }");
    assert!(shown[1].starts_with("Marker { shape: 2499653143,") && shown[1].contains("scale: [1.0, 1.0, 1.0], color: [255, 255, 255, 255]"), "{}", shown[1]);
    let refused = b.client_side::<String>("affichage", "local ok, e = pcall(DrawMarker, 1, 0/0, 0, 0) return tostring(e)");
    assert!(refused.contains("a finite number is expected"), "{refused}");
}
