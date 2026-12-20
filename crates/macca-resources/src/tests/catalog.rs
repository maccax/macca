//! Le catalogue des modèles (`GetModelCatalog`, `GetAllVehicleModels`) et les valeurs
//! gardées des ressources (`SetResourceKvp`…), vus d'une ressource.

use super::Bench;

#[test]
fn resource_reads_catalog() {
    let mut b = Bench::new();
    let code = r#"
        local v = GetModelCatalog('vehicles')
        local streamer
        for _, m in ipairs(v) do if m.model == '216cstreamer' then streamer = m end end
        print(#v >= 3, streamer.label, streamer.category, streamer.hash == GetHashKey('216cstreamer'))
        print(#GetModelCatalog('peds') >= 1, #GetAllVehicleModels() == #v)
        print(pcall(GetModelCatalog, 'voitures'))
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    let lines = b.lines();
    assert_eq!(lines[0], "[sp-a] true\tStreamer 216-C\tavion\ttrue", "{lines:?}");
    assert_eq!(lines[1], "[sp-a] true\ttrue", "{lines:?}");
    assert!(lines[2].contains("false") && lines[2].contains("'vehicles'"), "{lines:?}");
}

#[test]
fn values_kept_remain_at_their_resource() {
    let mut b = Bench::new();
    let code_a = r#"
        SetResourceKvp('favori:adder', 'Adder')
        SetResourceKvpInt('compte', 3.7)
        SetResourceKvpFloat('volume', 0.5)
        print(GetResourceKvpString('favori:adder'), GetResourceKvpInt('compte'), GetResourceKvpFloat('volume'))
        print(GetResourceKvpString('compte'), GetResourceKvpInt('absente'), GetResourceKvpString('absente'))
        SetResourceKvp('favori:bati', 'Bati')
        DeleteResourceKvp('volume')
        local p, cles = StartFindKvp('favori:'), {}
        local cle = FindKvp(p)
        while cle do cles[#cles + 1] = cle; cle = FindKvp(p) end
        EndFindKvp(p)
        print(table.concat(cles, ','), GetResourceKvpFloat('volume'))
    "#;
    b.simple("sp-a", code_a, "");
    b.simple("sp-b", "print(GetResourceKvpString('favori:adder'))", "");
    b.launch_client_alone();
    let lines = b.lines();
    assert!(lines.contains(&"[sp-a] Adder\t3\t0.5".to_owned()), "{lines:?}");
    assert!(lines.contains(&"[sp-a] nil\t0\tnil".to_owned()), "un entier ne se lit pas comme un texte : {lines:?}");
    assert!(lines.contains(&"[sp-a] favori:adder,favori:bati\t0".to_owned()), "{lines:?}");
    assert!(lines.contains(&"[sp-b] nil".to_owned()), "chaque ressource a ses valeurs : {lines:?}");
}

#[test]
fn server_can_observe_its_own_background_save() {
    let mut b = Bench::new();
    b.settings.kvp = Some(b.root().join("kvp"));
    b.simple("mission", "", "N = 0");
    b.launch();
    assert!(b.client_side::<bool>("mission", "return GetResourceKvpStatus == nil"));
    b.server_side::<()>("mission", r#"
        assert(GetResourceKvpStatus() == "saved")
        SetResourceKvpInt("credit", 1)
        local etat = GetResourceKvpStatus()
        assert(etat == "pending" or etat == "saved")
        FlushResourceKvp()
        assert(GetResourceKvpStatus() == "saved")
    "#);
}

/// Une demande de modèle rend la main aussitôt ; le modèle se charge aux passages suivants.
#[test]
fn model_loaded_resource() {
    let mut b = Bench::new();
    let code = r#"
        local h = GetHashKey('216cstreamer')
        print(IsModelValid(h), IsModelValid('216cstreamer'), IsModelValid(GetHashKey('pas_un_modele')))
        print(IsModelAVehicle(h), IsModelAPed(h), IsModelInCdimage(h))
        print(HasModelLoaded(h))
        RequestModel(h)
        local vus = {}
        for i = 1, 3 do vus[i] = tostring(HasModelLoaded(h)) end
        print(table.concat(vus, ','))
        RequestModel('pas_un_modele')
        print(HasModelLoaded('pas_un_modele'))
        SetModelAsNoLongerNeeded(h)
        print(HasModelLoaded(h))
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    let lines = b.lines();
    assert_eq!(lines[0], "[sp-a] true\ttrue\tfalse", "{lines:?}");
    assert_eq!(lines[1], "[sp-a] true\tfalse\ttrue", "{lines:?}");
    assert_eq!(lines[2], "[sp-a] false", "rien de chargé avant la demande : {lines:?}");
    assert_eq!(lines[3], "[sp-a] false,true,true", "{lines:?}");
    assert_eq!(lines[4], "[sp-a] false", "un modèle inconnu ne se charge pas : {lines:?}");
    //  Relâché, le modèle n'est plus suivi par l'hôte : il ne le garde plus chargé.
    assert_eq!(lines[5], "[sp-a] false", "relâché, le modèle n'est plus suivi : {lines:?}");
    assert!(!lines.iter().any(|l| l.contains("error")), "{lines:?}");
}

/// Dans un fil, `CreateVehicle` attend la fin de la tâche et rend le numéro de l'entité ; un modèle inconnu rend 0.
#[test]
fn vehicle_created_resource() {
    let mut b = Bench::new();
    let code = r#"
        CreateThread(function()
            local v = CreateVehicle(GetHashKey('216cstreamer'), 1.0, 2.0, 3.0, 90.0, false, false)
            print('vehicule', v ~= 0, type(v))
            print('inconnu', CreateVehicle('pas_un_modele', 0.0, 0.0, 0.0, 0.0, false, false))
        end)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    for _ in 0..4 {
        b.round();
    }
    let lines = b.lines();
    assert!(lines.iter().any(|l| l == "[sp-a] vehicule\ttrue\tnumber"), "{lines:?}");
    assert!(lines.iter().any(|l| l == "[sp-a] inconnu\t0"), "{lines:?}");
}

/// `CreatePed` rend un numéro ; un véhicule est refusé avant le jeu, la raison à la console.
#[test]
fn ped_created_resource() {
    let mut b = Bench::new();
    let code = r#"
        CreateThread(function()
            local p = CreatePed(4, GetHashKey('player_story000_00'), 1.0, 2.0, 3.0, 90.0, false, false)
            print('personnage', p ~= 0, type(p))
            print('vehicule', CreatePed(4, GetHashKey('216cstreamer'), 0.0, 0.0, 0.0, 0.0, false, false))
        end)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    for _ in 0..4 {
        b.round();
    }
    let lines = b.lines();
    assert!(lines.iter().any(|l| l == "[sp-a] personnage\ttrue\tnumber"), "{lines:?}");
    assert!(lines.iter().any(|l| l == "[sp-a] vehicule\t0"), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("CreatePed: this model is not a ped")), "{lines:?}");
}

/// `ChangePlayerPed` sur un personnage créé : fait ; sur un numéro inconnu : refusé, la raison à la console.
#[test]
fn ped_change_resource() {
    let mut b = Bench::new();
    let code = r#"
        CreateThread(function()
            local p = CreatePed(4, GetHashKey('player_story000_00'), 1.0, 2.0, 3.0, 90.0, false, false)
            print('change', ChangePlayerPed(0, p, false, false))
            print('inconnu', ChangePlayerPed(0, 424242, false, false))
        end)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    for _ in 0..4 {
        b.round();
    }
    let lines = b.lines();
    assert!(lines.iter().any(|l| l == "[sp-a] change\ttrue"), "{lines:?}");
    assert!(lines.iter().any(|l| l == "[sp-a] inconnu\tfalse"), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("ChangePlayerPed: unknown entity")), "{lines:?}");
}

/// `SetPlayerModel` : un personnage, fait ; un véhicule, refusé avant le jeu et le joueur reste le même.
#[test]
fn player_model_changes() {
    let mut b = Bench::new();
    let code = r#"
        CreateThread(function()
            print('modele', SetPlayerModel(PlayerId(), 'player_story000_00'))
            print('vehicule', SetPlayerModel(PlayerId(), '216cstreamer'))
        end)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    for _ in 0..8 {
        b.round();
    }
    let lines = b.lines();
    assert!(lines.iter().any(|l| l == "[sp-a] modele\ttrue"), "{lines:?}");
    assert!(lines.iter().any(|l| l == "[sp-a] vehicule\tfalse"), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("CreatePed: this model is not a ped")), "{lines:?}");
}

/// Le don rend la main tout de suite, un à la fois ; une arme hors du catalogue est refusée.
#[test]
fn resource_gives_weapon() {
    let mut b = Bench::new();
    let code = r#"
        CreateThread(function()
            local p = CreatePed(4, GetHashKey('player_story000_00'), 1.0, 2.0, 3.0, 90.0, false, false)
            print('rendu', GiveWeaponToPed(p, GetHashKey('weaponspec_melee_bat_default'), 1, false, true))
            GiveWeaponToPed(p, 'pas_une_arme', 1, false, false)
        end)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    for _ in 0..6 {
        b.round();
    }
    let lines = b.lines();
    assert!(lines.iter().any(|l| l == "[sp-a] rendu"), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("GiveWeaponToPed: this weapon is not in the catalog")), "{lines:?}");
    assert!(!lines.iter().any(|l| l.contains("weaponspec_melee_bat_default") || l.contains("GiveWeaponToPed: model")), "{lines:?}");
}

/// La tenue rend la main tout de suite ; un personnage inconnu se dit à la console.
#[test]
fn resource_dresses_ped() {
    let mut b = Bench::new();
    let code = r#"
        CreateThread(function()
            local p = CreatePed(4, GetHashKey('player_story000_00'), 1.0, 2.0, 3.0, 90.0, false, false)
            print('rendu', SetPedOutfit(p))
            SetPedOutfit(123456)
        end)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    for _ in 0..6 {
        b.round();
    }
    let lines = b.lines();
    assert!(lines.iter().any(|l| l == "[sp-a] rendu"), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("SetPedOutfit: unknown entity")), "{lines:?}");
    assert!(!lines.iter().any(|l| l.contains("SetPedOutfit: no ped")), "{lines:?}");
}

/// Les personnages et les véhicules présents ; ce que le jeu ne donne pas se dit.
#[test]
fn resource_reads_the_pools_of_the_game() {
    let mut b = Bench::new();
    let code = r#"
        local peds, cars = GetGamePool('CPed'), GetGamePool('CVehicle')
        local again = GetGamePool('CPed')
        print('présents', #peds, #cars, peds[1] ~= peds[2], peds[1] == again[1], peds ~= again)
        print(pcall(GetGamePool, 'CObject'))
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    let lines = b.lines();
    assert_eq!(lines[0], "[sp-a] présents\t3\t2\ttrue\ttrue\ttrue", "un numéro par entité, le même à chaque lecture");
    assert!(lines[1].contains("false") && lines[1].contains("'CObject' is not available"), "{}", lines[1]);
}

/// Les pièces se lisent en liste de { kit, variante } et se posent une à une ; un personnage inconnu se dit.
#[test]
fn resource_copies_clothes() {
    let mut b = Bench::new();
    let code = r#"
        CreateThread(function()
            local p = CreatePed(4, GetHashKey('player_story000_00'), 1.0, 2.0, 3.0, 90.0, false, false)
            local pieces = GetPedClothes(p)
            print('pièces', #pieces, pieces[1][1], pieces[1][2])
            SetPedClothes(p, pieces)
            SetPedClothes(123456, pieces)
            print('inconnu', #GetPedClothes(123456))
        end)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    for _ in 0..8 {
        b.round();
    }
    let lines = b.lines();
    assert!(lines.iter().any(|l| l == "[sp-a] pièces\t2\t1228934310\t1155669136"), "{lines:?}");
    assert!(lines.iter().any(|l| l == "[sp-a] inconnu\t0"), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("SetPedClothes: unknown entity")), "{lines:?}");
}

/// Les fonctions du jeu précédent refaites (`compat.lua`) : chargées au premier nom, avec les unités et l'ordre du jeu précédent.
#[test]
fn older_functions_call_the_game_their_way() {
    let mut b = Bench::new();
    b.host.returns(10608, [1, 0, 0, 0]);
    let code = r#"
        print('type', type(TaskPlayAnim), type(PasUneFonction), Sin(30.0) > 0.49, GetDistanceBetweenCoords(0.0, 0.0, 0.0, 3.0, 4.0, 9.0))
        DoScreenFadeOut(500)
        DoScreenFadeOut(500)
        DoScreenFadeIn(250)
        CreateCamWithParams('DEFAULT_SCRIPTED_CAMERA', 1.0, 2.0, 3.0, 0.0, 0.0, 180.0, 50.0, true, 2)
        DrawRect(0.5, 0.25, 0.1, 0.1, 255, 0, 0, 128)
        print('nom', GetLabelText(GetDisplayNameFromVehicleModel('akane')) ~= 'CARNOTFOUND', GetDisplayNameFromVehicleModel('rien'))
        print('son', GetSoundId() >= 1000, HasSoundFinished(1000))
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    for _ in 0..3 {
        b.round();
    }
    let (lines, calls) = (b.lines(), b.host.calls());
    let said = |l: &str| assert!(lines.iter().any(|x| x == l), "{l} : {lines:?}");
    said("[sp-a] type\tfunction\tnil\ttrue\t5");
    said("[sp-a] nom\ttrue\tCARNOTFOUND");
    said("[sp-a] son\ttrue\ttrue");
    let of = |id: u32| calls.iter().filter(|c| c.id == id).collect::<Vec<_>>();
    assert_eq!((of(13693).len(), of(14169).len()), (1, 1), "une demande de noir par ressource, levée une fois");
    assert_eq!((of(13693)[0].arguments[1], of(14169)[0].arguments[0]), (500, of(13693)[0].arguments[0]));
    // La rotation en radians : (x, y) dans une case, z dans la suivante.
    assert_eq!(of(10145)[0].arguments[4], u64::from(std::f32::consts::PI.to_bits()));
    assert_eq!(of(10245)[0].arguments[0] as i64, -1, "l'écran");
}

/// Ce que `compat.lua` sait du jeu vient de l'hôte : une correspondance, et un bloc rempli champ par champ. Sans la forme, une erreur qui le dit.
#[test]
fn compat_values_come_from_the_host() {
    let mut b = Bench::new();
    b.host.writes(15017, 2, &[0; 16]);
    let code = r#"
        SetWeatherTypeNow('rain')
        SetWeatherTypeNow('AM_Autre')
        SetPedToRagdoll(PlayerPedId(), 700, 900)
        print('sans forme', pcall(TaskGoStraightToCoord, PlayerPedId(), 1.0, 2.0, 3.0))
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    let (lines, calls) = (b.lines(), b.host.calls());
    let weather: Vec<u64> = calls.iter().filter(|c| c.id == 13106).map(|c| c.arguments[0]).collect();
    assert_eq!(weather, [b"essai_pluie".as_slice(), b"AM_Autre"].map(|n| u64::from(crate::hash::joaat(n))));
    assert_eq!(b.host.read_before_writing(), [[0x10i32, 700, 0, 900].iter().flat_map(|n| n.to_le_bytes()).collect::<Vec<u8>>()]);
    assert!(lines.iter().any(|l| l.contains("sans forme\tfalse") && l.contains("walk: this host does not know its shape")), "{lines:?}");
}

/// Aucune fonction de `compat.lua` ne cache une native ouverte ou une fonction du prélude.
#[test]
fn older_functions_never_hide_a_native() {
    let t = crate::natives::TableNatives::builtin();
    let names = crate::engine::compat_names();
    assert!(names.len() > 50, "{}", names.len());
    let prelude = include_str!("../engine/prelude.lua");
    for name in names {
        assert!(t.find(name).is_none(), "{name} est une native ouverte : à retirer de compat.lua");
        assert!(!prelude.contains(&format!("function {name}(")), "{name} est dans le prélude");
    }
}
