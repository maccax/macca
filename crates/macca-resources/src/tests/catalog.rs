//! Le catalogue des modèles (`GetModelCatalog`, `GetAllVehicleModels`) et les valeurs
//! gardées des ressources (`SetResourceKvp`…), vus d'une ressource.

use super::Bench;

#[test]
fn resource_reads_catalog() {
    let mut b = Bench::new();
    b.settings.language = Some("fr".to_owned());
    let code = r#"
        local v = GetModelCatalog('vehicles')
        local streamer
        for _, m in ipairs(v) do if m.model == '216cstreamer' then streamer = m end end
        print(#v >= 3, streamer.label, streamer.category, streamer.family, streamer.hash == GetHashKey('216cstreamer'))
        print(#GetModelCatalog('peds') >= 3, #GetAllVehicleModels() == #v)
        local ok, why = pcall(GetModelCatalog, 'voitures')
        print(ok, type(why), why)
        local function bat(...) for _, m in ipairs(GetModelCatalog('weapons', ...)) do if m.model == 'weaponspec_melee_bat_default' then return m.label end end end
        print(GetPlayerLanguage(), bat(), bat('en'), bat('de'))
        print(pcall(GetModelCatalog, 'weapons', 5))
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    let lines = b.lines();
    assert_eq!(lines[0], "[sp-a] true\tStreamer 216-C\tplane\taircraft\ttrue", "{lines:?}");
    assert_eq!(lines[1], "[sp-a] true\ttrue", "{lines:?}");
    assert!(lines[2].contains("false\tstring\t") && lines[2].contains("'vehicles'"), "un script attrape un texte, d'une ligne : {lines:?}");
    assert_eq!(lines[3], "[sp-a] fr\tBatte de baseball\tBaseball Bat\tBaseball Bat", "{lines:?}");
    assert!(lines[4].contains("false") && lines[4].contains("a string is expected"), "{lines:?}");
    // Une ressource ajoute un véhicule : il est dans la liste avec les autres, rangé comme son original, et `CreateVehicle` le prend. Après les comptes d'ici : la liste vaut pour tout le programme.
    let own = crate::added_vehicles::read(br#"{"format":1,"vehicles":{"macca_streamer_rose":{"like":"216cstreamer"}}}"#).unwrap();
    crate::models::add_vehicles(&own);
    let mut b = Bench::new();
    let code = r#"
        local own
        for _, m in ipairs(GetModelCatalog('vehicles')) do if m.model == 'macca_streamer_rose' then own = m end end
        print(own.category, own.family, own.label == '', own.hash == GetHashKey('macca_streamer_rose'), IsModelAVehicle('macca_streamer_rose'), IsModelAPed('macca_streamer_rose'))
        CreateThread(function() print(CreateVehicle('macca_streamer_rose', 1.0, 2.0, 3.0, 90.0, false, false) ~= 0) end)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    b.rounds(8);
    let lines = b.lines();
    assert_eq!(lines[..2], ["[sp-a] plane\taircraft\ttrue\ttrue\ttrue\tfalse", "[sp-a] true"], "{lines:?}");
}

/// Les tenues d'un personnage, au client comme au serveur ; un modèle inconnu n'en a aucune, et rien n'est pas un modèle.
#[test]
fn a_script_reads_the_outfits_of_a_model() {
    let mut b = Bench::new();
    let code = r#"
        local two = GetModelOutfits('cs_hotel_squatter')
        print(#two, two[1], two[2], GetModelOutfits(GetHashKey('cs_hotel_squatter'))[2], #GetModelOutfits('nobody'))
        print(pcall(GetModelOutfits))
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    let lines = b.lines();
    assert_eq!(lines[0], format!("[sp-a] 2\t{}\toutfit_01\toutfit_01\t0", 0x735b_3f82u32 as i32), "{lines:?}");
    assert!(lines[1].contains("false") && lines[1].contains("character model"), "{lines:?}");
}

/// Les lieux de la carte, tous ou d'une catégorie, dans la langue du joueur ou dans celle qu'on demande.
#[test]
fn a_script_reads_the_places_of_the_map() {
    let mut b = Bench::new();
    b.settings.language = Some("fr".to_owned());
    let code = r#"
        local function one(list, name) for _, p in ipairs(list) do if p.name == name then return p end end end
        local bank = one(GetPlaceCatalog('public'), 'location_fleecabank')
        print(#GetPlaceCatalog() >= 8, bank.label, bank.category, #bank.spots, bank.coords == bank.spots[1], ('%.1f'):format(bank.coords.x))
        local camp = 'location_illegalcampsite'
        print(one(GetPlaceCatalog(), camp).label, one(GetPlaceCatalog('nature', 'en'), camp).label, one(GetPlaceCatalog(nil, 'de'), camp).label)
        print(pcall(GetPlaceCatalog, 'castles'))
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    let lines = b.lines();
    assert_eq!(lines[0], "[sp-a] true\tFleeca Bank\tpublic\t8\ttrue\t-941.9", "{lines:?}");
    assert_eq!(lines[1], "[sp-a] Site de camping illégal\tIllegal Campsite\tIllegal Campsite", "{lines:?}");
    assert!(lines[2].contains("unknown category 'castles': expected boats, cars, food"), "{lines:?}");
}

/// Le type TypeScript connaît chaque genre de lieu : il en oubliait quatre (24/12/2026).
#[test]
fn the_type_of_a_place_knows_every_category() {
    let line = include_str!("../../../../types/runtime.d.ts").lines().find(|l| l.contains("function GetPlaceCatalog(")).expect("son type");
    let typed: std::collections::BTreeSet<&str> = line.split(", language").next().unwrap().split('\'').skip(1).step_by(2).collect();
    assert_eq!(typed, crate::models::places().iter().map(|p| p.category).collect());
}

/// Les places de parking autour d'un point, des deux côtés : la plus proche d'abord, cinquante mètres sans rien dire.
#[test]
fn a_script_finds_where_to_park() {
    let mut b = Bench::new();
    let code = r#"
        local first = GetParkingSpots(vector3(0.0, 0.0, 5.0), 1000)[1]
        local near = GetParkingSpots(first.coords)
        print(near[1].coords == first.coords, near[1].heading == first.heading, #near <= #GetParkingSpots(first.coords, 500.0), #GetParkingSpots(vector3(0.0, 0.0, 9000.0)))
        print(pcall(GetParkingSpots, 12))
        print(pcall(GetParkingSpots, first.coords, 5000))
        local kinds = {}
        for _, spot in ipairs(GetParkingSpots(vector3(0.0, 0.0, 5.0), 1000)) do kinds[spot.kind] = true end
        print(kinds.ground, GetParkingSpots(vector3(-6483.4, 5674.5, 0.3), 1.0)[1].kind)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    let lines = b.lines();
    assert_eq!(lines[0], "[sp-a] true\ttrue\ttrue\t0", "{lines:?}");
    assert!(lines[1].contains("a vector3 is expected") && lines[2].contains("1000 metres at most"), "{lines:?}");
    assert_eq!(lines[3], "[sp-a] true\twater", "dans une marina, une place de bateau");
}

/// Côté client, la langue de ce joueur-ci, avec ou sans son numéro ; celle d'un autre ne se sait qu'au serveur, où les noms sont en anglais sauf demande.
#[test]
fn a_script_speaks_the_language_of_its_player() {
    let mut b = Bench::new();
    b.settings.language = Some("fr".to_owned());
    b.simple("sp-a", "", "");
    b.launch();
    b.rounds(2);
    let own = "local ok, why = pcall(GetPlayerLanguage, 99) return table.concat({ GetPlayerLanguage(), GetPlayerLanguage(GetPlayerServerId(PlayerId())), tostring(ok), why }, ' ')";
    let said = b.client_side::<String>("sp-a", own);
    assert!(said.starts_with("fr fr false ") && said.contains("only the language of this player is known"), "{said}");
    let bat = "local t = {} for _, l in ipairs({ false, 'fr' }) do for _, m in ipairs(GetModelCatalog('weapons', l or nil)) do if m.model == 'weaponspec_melee_bat_default' then t[#t + 1] = m.label end end end return table.concat(t, ', ')";
    assert_eq!(b.server_side::<String>("sp-a", bat), "Baseball Bat, Batte de baseball");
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

/// Un modèle reste chargé tant qu'une ressource le tient : une autre ne le rend pas à sa place, et l'arrêt rend tout.
#[test]
fn a_model_belongs_to_the_resources_that_asked_for_it() {
    let mut b = Bench::new();
    let code = r#"
        RequestModel('akane')
        HasModelLoaded('akane')
        AddEventHandler('rendre', function(qui) if qui == GetCurrentResourceName() then SetModelAsNoLongerNeeded('akane') end end)
        AddEventHandler('voir', function() print(tostring(HasModelLoaded('akane'))) end)
    "#;
    for name in ["sp-a", "sp-b", "sp-c"] {
        b.simple(name, if name == "sp-c" { "AddEventHandler('rendre', function() SetModelAsNoLongerNeeded('akane') end)" } else { code }, "");
    }
    b.launch_client_alone();
    let loaded = |b: &mut Bench, what: &str| {
        b.lines();
        b.client.as_ref().unwrap().engine().trigger("voir", &[], crate::engine::Source::Locale);
        b.rounds(1);
        let lines = b.lines();
        assert!(!lines.is_empty() && !lines.iter().any(|l| l.contains("error")), "{what} : {lines:?}");
        lines[0].ends_with("true")
    };
    assert!(loaded(&mut b, "demandé par deux"));
    b.client.as_ref().unwrap().engine().trigger("rendre", &["sp-a".into()], crate::engine::Source::Locale);
    b.rounds(1);
    assert!(loaded(&mut b, "rendu par sp-a, et par sp-c qui ne l'avait pas"), "sp-b le tient encore");
    b.client.as_ref().unwrap().engine().stop("sp-b");
    assert!(!loaded(&mut b, "sp-b arrêtée"), "plus personne ne le tient");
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
            print('vecteur', CreateVehicle('216cstreamer', vector3(1, 2, 3), 90.0, true, false, false) ~= 0, CreatePed(4, 'player_story000_00', vector3(1, 2, 3), 90.0) ~= 0)
        end)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    for _ in 0..8 {
        b.round();
    }
    let lines = b.lines();
    assert!(lines.iter().any(|l| l == "[sp-a] vehicule\ttrue\tnumber"), "{lines:?}");
    assert!(lines.iter().any(|l| l == "[sp-a] vecteur\ttrue\ttrue"), "{lines:?}");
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
            GiveWeaponToPed(p, 'weaponspec_melee_bat_default', 1, false, true, { 'une_piece', 7 })
            GiveWeaponToPed(p, 'weaponspec_melee_bat_default', 1, false, true, 'une_piece')
        end)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    for _ in 0..10 {
        b.round();
    }
    let lines = b.lines();
    let bat = crate::hash::joaat(b"weaponspec_melee_bat_default");
    assert_eq!(*b.host.components.lock().unwrap(), [(bat, vec![]), (bat, vec![crate::hash::joaat(b"une_piece"), 7])]);
    assert!(lines.iter().any(|l| l.contains("GiveWeaponToPed: the components are a list of names or hashes")), "{lines:?}");
    // Demandée en main, elle y va une fois donnée ; refusée, non.
    let drawn = crate::natives::TableNatives::builtin().find("SetCurrentPedWeapon").unwrap().id;
    assert_eq!(b.host.calls().iter().filter(|c| c.id == drawn).count(), 2, "les deux battes données");
    assert!(lines.iter().any(|l| l == "[sp-a] rendu"), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("GiveWeaponToPed: this weapon is not in the catalog")), "{lines:?}");
    assert!(!lines.iter().any(|l| l.contains("weaponspec_melee_bat_default") || l.contains("GiveWeaponToPed: model")), "{lines:?}");
}

/// Une arme posée dans le monde : la place en vecteur ou en nombres, avec ou sans pièces ; un refus rend 0 et dit pourquoi.
#[test]
fn a_weapon_is_laid_in_the_world() {
    let mut b = Bench::new();
    let code = r#"
        CreateThread(function()
            print('bare', CreateWeaponObject('weaponspec_melee_bat_default', vector3(1.0, 2.0, 3.0)) ~= 0)
            print('built', CreateWeaponObject('weaponspec_melee_bat_default', 1.0, 2.0, 3.0, { 'one_piece', 7 }) ~= 0)
            print('unknown', CreateWeaponObject('not_a_weapon', vector3(1.0, 2.0, 3.0)))
            print('pieces', CreateWeaponObject('weaponspec_melee_bat_default', vector3(1.0, 2.0, 3.0), 'one_piece'))
        end)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    for _ in 0..10 {
        b.round();
    }
    let (lines, bat) = (b.lines(), crate::hash::joaat(b"weaponspec_melee_bat_default"));
    for line in ["bare\ttrue", "built\ttrue", "unknown\t0", "pieces\t0"] {
        assert!(lines.contains(&format!("[sp-a] {line}")), "{line} : {lines:?}");
    }
    assert_eq!(*b.host.components.lock().unwrap(), [(bat, vec![]), (bat, vec![crate::hash::joaat(b"one_piece"), 7])]);
    for why in ["this weapon is not in the catalog", "the components are a list of names or hashes"] {
        assert!(lines.iter().any(|l| l.contains(&format!("CreateWeaponObject: {why}"))), "{lines:?}");
    }
}

/// Une pièce prend la place de celle d'origine du même emplacement ; les autres emplacements gardent les leurs. Une liste qui a la carcasse est entière.
#[test]
fn a_weapon_keeps_its_other_pieces() {
    let mut b = Bench::new();
    let code = r#"
        CreateThread(function()
            local pistol, of = 'weaponspec_pistol_service_default', 'weaponmod_pistol_service_'
            CreateWeaponObject(pistol, vector3(1.0, 2.0, 3.0), { of .. 'muzzle_suppressor_01', of .. 'pgrip_regular_02' })
            CreateWeaponObject(pistol, vector3(1.0, 2.0, 3.0))
            CreateWeaponObject(pistol, vector3(1.0, 2.0, 3.0), { of .. 'frame_regular_02', of .. 'barrel_regular_02' })
            GiveWeaponToPed(PlayerPedId(), pistol, 1, false, true)
            GiveWeaponToPed(PlayerPedId(), pistol, 1, false, true, { of .. 'muzzle_suppressor_01' })
            CreateWeaponObject('weaponspec_autorifle_carbine_default', vector3(1.0, 2.0, 3.0), { 'weaponkit_autorifle_carbine_character_raul_02' })
            GiveWeaponToPed(PlayerPedId(), 'weaponspec_autorifle_carbine_default', 1, false, true, { 'weaponkit_autorifle_carbine_character_raul_02' })
            local slots, originals = {}, 0
            for _, part in ipairs(GetWeaponComponents(pistol, 'fr')) do
                slots[part.slot] = (slots[part.slot] or 0) + 1
                if part.original then originals = originals + 1 end
                if part.name == of .. 'muzzle_suppressor_01' then print(part.slot, part.original, part.label, part.hash == GetHashKey(part.name)) end
            end
            print(slots.muzzle, slots.barrel, originals, #GetWeaponComponents('weaponspec_special_stungun_default'))
            print(select(2, pcall(GetWeaponComponents, {})))
        end)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    for _ in 0..12 {
        b.round();
    }
    let hashes = |names: &[&str]| -> Vec<u32> { names.iter().map(|n| crate::hash::joaat(format!("weaponmod_pistol_service_{n}").as_bytes())).collect() };
    let mut built: Vec<Vec<u32>> = b.host.components.lock().unwrap().iter().map(|(_, list)| list.clone()).collect();
    // Une allure entière : ses pièces pour une arme posée, elle seule pour une arme donnée, que le jeu déplie. Les dons se font l'un après l'autre, à part : la posée passe devant eux.
    let kit = crate::hash::joaat(b"weaponkit_autorifle_carbine_character_raul_02");
    assert_eq!(built.pop(), Some(vec![kit]));
    let laid = built.remove(3);
    assert!(laid.len() > 8 && !laid.contains(&kit) && laid.contains(&crate::hash::joaat(b"weaponmod_autorifle_carbine_frame_regular_01")), "{laid:x?}");
    let quiet = ["muzzle_suppressor_01", "barrel_regular_01", "frame_regular_01", "pgrip_regular_01", "sight_regular_01", "mag_regular_01", "slide_regular_01", "trigger_regular_01"];
    let expected = [
        hashes(&["muzzle_suppressor_01", "pgrip_regular_02", "barrel_regular_01", "frame_regular_01", "sight_regular_01", "mag_regular_01", "slide_regular_01", "trigger_regular_01"]),
        hashes(&quiet[1..]),
        hashes(&["frame_regular_02", "barrel_regular_02"]),
        Vec::new(),
        hashes(&quiet),
    ];
    assert_eq!(built, expected, "les demandées, puis celles d'origine par emplacement");
    let lines = b.lines();
    assert!(lines.contains(&"[sp-a] muzzle\tfalse\tSilencieux Deever Tech\ttrue".to_owned()), "{lines:?}");
    assert!(lines.contains(&"[sp-a] 6\t2\t7\t0".to_owned()), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("argument 1 (weapon): the name or the hash of a weapon is expected")), "{lines:?}");
}

/// Ce qui se peint sur une arme, zone par zone, et la pièce à donner : seule, elle laisse à l'arme toutes ses pièces d'origine.
#[test]
fn a_weapon_is_painted_zone_by_zone() {
    let mut b = Bench::new();
    let code = r#"
        CreateThread(function()
            local carbine = 'weaponspec_autorifle_carbine_default'
            local zones = {}
            for _, zone in ipairs(GetWeaponFinishZones(carbine, 'fr')) do zones[#zones + 1] = zone.name .. ' = ' .. zone.label end
            print(table.concat(zones, ', '))
            local kinds, all, camo = {}, true, nil
            for _, zone in ipairs(GetWeaponFinishZones(carbine)) do
                for _, finish in ipairs(GetWeaponFinishes(carbine, zone.name, 'en')) do
                    kinds[finish.kind] = (kinds[finish.kind] or 0) + 1
                    all = all and #finish.label > 0 and (finish.kind ~= 'color' or finish.color ~= nil) and (not finish.color or finish.color:match('^#%x%x%x%x%x%x$') ~= nil)
                    if finish.name == 'weapondeco_pattern_ss72_004_02' then camo = finish end
                end
            end
            print(all, (kinds.color or 0) > 100, (kinds.metal or 0) > 10, (kinds.camouflage or 0) > 50, camo.label, camo.hash == GetHashKey(camo.name))
            print(#GetWeaponFinishes(carbine, 'wood'), #GetWeaponFinishes(carbine, 'nothing'), #GetWeaponFinishZones('weaponspec_melee_bat_default'))
            GiveWeaponToPed(PlayerPedId(), carbine, 1, false, true, { camo.hash })
            for _, part in ipairs(GetWeaponComponents(carbine)) do
                if part.name == 'weaponmod_autorifle_carbine_accs_flash_01' then
                    local found = 0
                    for _, name in ipairs(part.needs) do
                        for _, other in ipairs(GetWeaponComponents(carbine)) do if other.name == name then found = found + 1 end end
                    end
                    print('needs', #part.needs > 1, found == #part.needs)
                elseif part.name == 'weaponmod_autorifle_carbine_hguard_rail_01' then print('rail', part.needs) end
            end
            print(select(2, pcall(GetWeaponFinishes, carbine)))
            local light = 'weaponmod_autorifle_carbine_accs_flash_01'
            CreateWeaponObject(carbine, vector3(1.0, 2.0, 3.0), { light, 'weaponmod_autorifle_carbine_hguard_rail_01' })
            print('nothing missing')
            GiveWeaponToPed(PlayerPedId(), carbine, 1, false, true, { light })
        end)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    for _ in 0..24 {
        b.round();
    }
    let lines = b.lines();
    let has = |line: &str| lines.iter().any(|l| l.contains(line));
    assert!(has("metalprimary = Métal principal, ") && has("pattern = Camouflage"), "{lines:?}");
    for line in ["true\ttrue\ttrue\ttrue\tAmerican Angels\ttrue", "needs\ttrue\ttrue", "rail\tnil", "argument 2 (zone): a string is expected"] {
        assert!(has(line), "{line} : {lines:?}");
    }
    // La lampe seule se dit ; avec son garde-main, rien.
    let (missing, fine) = ("GiveWeaponToPed: weaponmod_autorifle_carbine_accs_flash_01 does not show without one of these: weaponmod_autorifle_carbine_hguard_rail_01, ", "nothing missing");
    let place = |text: &str| lines.iter().position(|l| l.contains(text)).unwrap_or_else(|| panic!("{text} : {lines:?}"));
    assert!(place(fine) < place(missing) && !has("CreateWeaponObject: weaponmod"), "{lines:?}");
    let weapon = crate::hash::joaat(b"weaponspec_autorifle_carbine_default");
    let camouflage = crate::hash::joaat(b"weapondeco_pattern_ss72_004_02");
    let painted = b.host.components.lock().unwrap().iter().map(|(_, list)| list.clone()).find(|list| list[0] == camouflage).expect("l'arme peinte");
    let originals: Vec<u32> = crate::models::weapon_parts(weapon).iter().filter(|p| p.original).map(|p| p.hash).collect();
    assert_eq!(painted[1..], originals[..]);
    assert!(originals.len() > 5);
}

/// Une arme ajoutée : au catalogue avec celles du jeu, rangée comme son originale, avec ses pièces et ses peintures ; elle se donne par son nom.
#[test]
fn an_added_weapon_is_given_like_the_others() {
    let own = crate::added_weapons::read(r#"{"format":1,"weapons":{"macca_rose_pistol":{"like":"weaponspec_pistol_polymer_default","title":"Le Rosé"},"macca_plain_pistol":{"like":"5875b5dc"}}}"#.as_bytes()).unwrap();
    crate::models::add_weapons(&own);
    let mut b = Bench::new();
    let code = r#"
        local from, own = 'weaponspec_pistol_polymer_default', {}
        for _, w in ipairs(GetModelCatalog('weapons', 'fr')) do own[w.model] = w end
        local rose, plain = own.macca_rose_pistol, own.macca_plain_pistol
        print('own', rose.label, plain.label == own[from].label, rose.category == own[from].category, rose.hash == GetHashKey('macca_rose_pistol'))
        print('parts', #GetWeaponComponents('macca_rose_pistol') == #GetWeaponComponents(from), #GetWeaponComponents(from) > 3, #GetWeaponFinishZones('macca_rose_pistol') == #GetWeaponFinishZones(from))
        CreateThread(function()
            GiveWeaponToPed(PlayerPedId(), 'macca_rose_pistol', 1, false, true)
            GiveWeaponToPed(PlayerPedId(), 'macca_no_pistol', 1, false, true)
        end)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    for _ in 0..12 {
        b.round();
    }
    let lines = b.lines();
    for line in ["own\tLe Rosé\ttrue\ttrue\ttrue", "parts\ttrue\ttrue\ttrue", "GiveWeaponToPed: this weapon is not in the catalog"] {
        assert_eq!(lines.iter().filter(|l| l.contains(line)).count(), 1, "{line} : {lines:?}");
    }
    let given: Vec<u32> = b.host.components.lock().unwrap().iter().map(|(w, _)| *w).collect();
    assert_eq!(given, [crate::hash::joaat(b"macca_rose_pistol")]);
}

/// Les pièces que son créateur lui donne : à chaque naissance, avec celles d'origine aux autres places ; ce que le script demande passe devant, à la même place.
#[test]
fn an_added_weapon_is_born_with_its_own_parts() {
    let text = r#"{"format":1,"weapons":{"macca_dressed":{"like":"weaponspec_autorifle_carbine_default","parts":["weaponmod_autorifle_carbine_hguard_rail_01","weapondeco_pattern_ss72_004_02","weaponmod_pistol_service_muzzle_suppressor_01"]}}}"#;
    let own = crate::added_weapons::read(text.as_bytes()).unwrap();
    assert_eq!(crate::added_weapons::strange_parts(&own["macca_dressed"]), ["weaponmod_pistol_service_muzzle_suppressor_01"]);
    crate::models::add_weapons(&own);
    let hash = |n: &str| crate::hash::joaat(n.as_bytes());
    let (weapon, rail, camo) = (hash("macca_dressed"), hash("weaponmod_autorifle_carbine_hguard_rail_01"), hash("weapondeco_pattern_ss72_004_02"));
    let parts = crate::models::weapon_parts(weapon);
    let guards: Vec<u32> = parts.iter().filter(|p| p.slot == parts.iter().find(|p| p.hash == rail).unwrap().slot).map(|p| p.hash).collect();
    let (only, originals) = (|list: &[u32]| list.iter().filter(|p| guards.contains(p)).copied().collect::<Vec<_>>(), parts.iter().filter(|p| p.original).count());
    let bare = crate::models::mounted(weapon, Vec::new());
    assert!(bare.contains(&camo) && only(&bare) == [rail] && bare.len() > originals, "{bare:x?}");
    // Un autre garde-main et un autre camouflage, demandés par le script : les siens cèdent leur place, elle garde le reste.
    let other = parts.iter().find(|p| p.original && guards.contains(&p.hash)).unwrap().hash;
    let pattern = crate::models::weapon_finishes(weapon, "pattern").iter().map(|f| f.1).find(|p| *p != camo).unwrap();
    let asked = crate::models::mounted(weapon, vec![other, pattern]);
    assert!(only(&asked) == [other] && asked.contains(&pattern) && !asked.contains(&camo), "{asked:x?}");
    // Un métal et une couleur vont ensemble sur une zone : la couleur du script laisse le métal du créateur.
    let on = |zone: &str, kind: &str| crate::models::weapon_finishes(weapon, zone).iter().filter(|f| f.0.kind == kind).map(|f| f.1).collect::<Vec<_>>();
    let (metals, colors) = (on("metalprimary", "metal"), on("metalprimary", "color"));
    let text = format!(r#"{{"format":1,"weapons":{{"macca_gilded":{{"like":"weaponspec_autorifle_carbine_default","parts":["{:08x}","{:08x}"]}}}}}}"#, metals[0], colors[0]);
    crate::models::add_weapons(&crate::added_weapons::read(text.as_bytes()).unwrap());
    let gilded = crate::models::mounted(hash("macca_gilded"), vec![colors[1]]);
    assert!(gilded.contains(&metals[0]) && gilded.contains(&colors[1]) && !gilded.contains(&colors[0]), "{gilded:x?}");
    assert!(!crate::models::mounted(hash("macca_gilded"), vec![metals[1]]).contains(&metals[0]));
    // Une carcasse donnée par le créateur : l'arme garde sa glissière, son canon et son chargeur ; une allure entière reste seule.
    let pistol = "weaponspec_pistol_polymer_default";
    let text = format!(r#"{{"format":1,"weapons":{{"macca_framed":{{"like":"{pistol}","parts":["weaponmod_pistol_polymer_frame_regular_02"]}},
        "macca_kitted":{{"like":"weaponspec_autorifle_carbine_default","parts":["weaponkit_autorifle_carbine_character_raul_02"]}}}}}}"#);
    crate::models::add_weapons(&crate::added_weapons::read(text.as_bytes()).unwrap());
    let framed = crate::models::mounted(hash("macca_framed"), Vec::new());
    let originals = crate::models::weapon_parts(hash(pistol)).iter().filter(|p| p.original).count();
    assert!(framed.len() == originals && framed[0] == hash("weaponmod_pistol_polymer_frame_regular_02"), "{framed:x?}");
    assert_eq!(crate::models::mounted(hash("macca_kitted"), Vec::new()), [hash("weaponkit_autorifle_carbine_character_raul_02")]);
    // Trente-deux peintures : les pièces d'abord, ce que les autres joueurs ne reçoivent pas n'est que peinture.
    let paints: Vec<String> = colors.iter().take(32).map(|c| format!("\"{c:08x}\"")).collect();
    let text = format!(r#"{{"format":1,"weapons":{{"macca_painted":{{"like":"weaponspec_autorifle_carbine_default","parts":[{}]}}}}}}"#, paints.join(","));
    crate::models::add_weapons(&crate::added_weapons::read(text.as_bytes()).unwrap());
    let painted = crate::models::mounted(hash("macca_painted"), Vec::new());
    let pieces = crate::models::weapon_parts(hash("macca_painted")).iter().filter(|p| p.original).map(|p| p.hash).collect::<Vec<_>>();
    assert!(painted.len() > 40 && painted[..pieces.len()] == pieces[..], "{painted:x?}");
    // L'arme du jeu dont elle vient, elle, ne porte rien de plus.
    assert!(!crate::models::mounted(hash("weaponspec_autorifle_carbine_default"), Vec::new()).contains(&camo));
    let mut b = Bench::new();
    b.simple("sp-a", "CreateThread(function() GiveWeaponToPed(PlayerPedId(), 'macca_dressed', 1, false, true) end)", "");
    b.launch_client_alone();
    for _ in 0..12 {
        b.round();
    }
    assert_eq!(b.host.components.lock().unwrap()[..], [(weapon, bare)]);
}

/// Des pièces laissées de côté par le jeu se disent, une fois par arme.
#[test]
fn pieces_left_out_are_told() {
    let mut b = Bench::new();
    let code = r#"
        CreateThread(function()
            local here, bat = vector3(1.0, 2.0, 3.0), 'weaponspec_melee_bat_default'
            CreateWeaponObject(bat, here)
            CreateWeaponObject(bat, here, { 'a', 'b' })
            CreateWeaponObject(bat, here, { 'a', 'b', 'c', 'd' })
            CreateWeaponObject(bat, here, { 'a', 'b', 'c', 'd' })
            GiveWeaponToPed(PlayerPedId(), 'weaponspec_melee_bat_metal', 1, false, true, { 'a', 'b', 'c' })
            GiveWeaponToPed(PlayerPedId(), 'weaponspec_revolver_magnum_default', 1, false, true)
        end)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    for _ in 0..24 {
        b.round();
    }
    let lines = b.lines();
    let told: Vec<_> = lines.iter().filter(|l| l.contains("component")).collect();
    assert_eq!(told.len(), 2, "{lines:?}");
    assert!(told[0].contains("CreateWeaponObject: weaponspec_melee_bat_default: 2 of its 4 components were left out"), "{told:?}");
    assert!(told[1].contains("GiveWeaponToPed: weaponspec_melee_bat_metal: 1 of its 3 components were left out"), "{told:?}");
}

fn native(name: &str) -> u32 {
    crate::natives::TableNatives::builtin().find(name).unwrap().id
}

fn yes(first: u64) -> [u64; crate::host::RETURN_SLOTS] {
    let mut r = [0; crate::host::RETURN_SLOTS];
    r[0] = first;
    r
}

fn pistol() -> u32 {
    crate::hash::joaat(b"weaponspec_pistol_polymer_default")
}

/// L'inventaire d'essai : le personnage, qui contient le pistolet.
fn armed() -> (Bench, [u8; 64]) {
    let mut item = [0u8; 64];
    item[..16].copy_from_slice(&[7; 16]);
    item[16..20].copy_from_slice(&pistol().to_le_bytes());
    item[56..60].copy_from_slice(&1u32.to_le_bytes());
    let b = Bench::new();
    b.host.returns(native("InventoryGetInventoryIdFromPed"), yes(5));
    b.host.writes(native("GetCharacterInventoryItemGuid"), 1, &[3; 16]);
    b.host.returns(native("InventoryGetInventoryItem"), yes(1));
    b.host.writes(native("InventoryGetInventoryItem"), 2, &item);
    b.host.returns(native("InventoryGetInventoryItemChild"), yes(1));
    b.host.writes(native("InventoryGetInventoryItemChild"), 3, &item);
    b.host.returns(native("IsWeaponValid"), yes(1));
    b.host.returns(native("HasPedGotWeapon"), yes(1));
    (b, item)
}

/// Le joueur arrive les mains vides : l'arme de sa partie de départ s'en va une seule fois, avant le premier script, et toutes les ressources démarrent (le 23/12/2026, la première ne démarrait plus).
#[test]
fn the_player_arrives_empty_handed() {
    let (place, dropped, script) = (native("GetPedWeaponGuidAtAttachPoint"), native("MakePedDropWeapon"), native("SetEntityHealth"));
    for worn in [true, false] {
        let (mut b, mut item) = armed();
        b.settings.bare_hands = true;
        item[36..40].copy_from_slice(&crate::hash::joaat(b"slotid_owned_weapons_0").to_le_bytes());
        b.host.writes(native("InventoryGetInventoryItemChild"), 3, &item);
        b.host.returns(native("DoesEntityExist"), yes(1));
        b.host.returns(dropped, [9, 9, 0, 0]);
        b.host.writes(place, 2, &item[..16]);
        b.host.returns(place, yes(u64::from(worn)));
        for name in ["sp-a", "sp-b"] {
            b.simple(name, "SetEntityHealth(PlayerPedId(), 50) print('prête')", "");
        }
        b.launch_client_alone();
        let mut calls = b.host.calls();
        // Elle ne s'accroche à lui qu'un peu après : il la lâche dès qu'elle y est.
        b.host.returns(place, yes(1));
        for _ in 0..4 {
            b.advance(60);
        }
        calls.extend(b.host.calls());
        let at = |id: u32| calls.iter().position(|c| c.id == id);
        assert_eq!(calls.iter().filter(|c| c.id == dropped).count(), 1, "portée {worn} : {:?}", b.lines());
        assert_eq!(at(dropped) < at(script), worn, "portée {worn} : {calls:?}");
        let lines = b.lines();
        assert_eq!(lines.iter().filter(|l| l.ends_with("prête")).count(), 2, "portée {worn} : {lines:?}");
        assert!(!lines.iter().any(|l| l.contains("rror")), "portée {worn} : {lines:?}");
    }
}

/// Une arme donnée se reprend dans l'inventaire du personnage, par son numéro. Celle qui lui appartient n'en sort pas : il la lâche, et elle s'efface.
/// Donnée habillée, la nouvelle prend la place de la sienne ; donnée nue, non.
#[test]
fn a_weapon_is_taken_back_from_the_inventory() {
    let (pistol, bare) = (pistol(), crate::hash::joaat(b"weaponspec_unarmed_default"));
    let (mut b, mut item) = armed();
    let code = r#"
        CreateThread(function()
            local p, pistol = PlayerPedId(), 'weaponspec_pistol_polymer_default'
            for name, step in pairs({
                a_une = function() RemoveWeaponFromPed(p, pistol) end,
                b_empreinte = function() RemoveWeaponFromPed(p, GetHashKey(pistol)) end,
                c_une_autre = function() RemoveWeaponFromPed(p, 'weaponspec_melee_bat_default') end,
                d_toutes = function() RemoveAllPedWeapons(p) end,
                e_nue = function() GiveWeaponToPed(p, pistol) Wait(200) end,
                f_habillee = function() GiveWeaponToPed(p, pistol, 0, false, false, { 'une_piece' }) Wait(200) end,
            }) do Steps[#Steps + 1] = { name, step } end
            table.sort(Steps, function(a, b) return a[1] < b[1] end)
        end)
        Steps = {}
        RegisterCommand('step', function(_, args) Steps[tonumber(args[1])][2]() end)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    let removed = native("RemoveWeaponFromPedByGuid");
    for (step, times) in [(1, 1), (2, 1), (3, 0), (4, 1), (5, 0), (6, 1)] {
        b.host.calls();
        b.command(&format!("step {step}"));
        b.rounds(12);
        assert_eq!(b.host.calls().iter().filter(|c| c.id == removed).count(), times, "geste {step} : {:?}", b.lines());
    }
    // Celle qui lui appartient : jamais reprise ; lâchée puis effacée si elle est sur lui.
    let (dropped, erased) = (native("MakePedDropWeapon"), native("DeleteEntity"));
    let (ammo, reload) = (native("GetPedAmmoTypeFromWeapon"), native("SetPedAmmoByType"));
    b.host.returns(dropped, [9, 9, 0, 0]);
    b.host.returns(ammo, yes(77));
    b.host.returns(native("GetPedAmmoByType"), yes(40));
    item[36..40].copy_from_slice(&crate::hash::joaat(b"slotid_owned_weapons_0").to_le_bytes());
    b.host.writes(native("InventoryGetInventoryItemChild"), 3, &item);
    for (worn, times) in [(false, 0), (true, 1)] {
        if worn {
            b.host.returns(native("GetPedWeaponGuidAtAttachPoint"), yes(1));
            b.host.writes(native("GetPedWeaponGuidAtAttachPoint"), 2, &item[..16]);
        }
        b.host.calls();
        b.command("step 1");
        b.rounds(2);
        let calls = b.host.calls();
        let count = |id: u32| calls.iter().filter(|c| c.id == id).count();
        assert_eq!((count(removed), count(dropped), count(erased), count(reload)), (0, times, times, times), "portée {worn} : {:?}", b.lines());
        // Le chargeur parti avec elle lui revient : autant de balles qu'avant.
        assert!(calls.iter().filter(|c| c.id == reload).all(|c| c.arguments[2..4] == [77, 40]), "{calls:?}");
    }
    // Reprise avant d'être sur lui (un garde qui vient d'arriver) : il la lâche dès qu'elle y est, une seule fois.
    b.host.returns(native("DoesEntityExist"), yes(1));
    b.host.returns(native("GetPedWeaponGuidAtAttachPoint"), yes(0));
    b.command("step 1");
    b.rounds(4);
    b.host.calls();
    b.host.returns(native("GetPedWeaponGuidAtAttachPoint"), yes(1));
    for _ in 0..4 {
        b.advance(60);
    }
    assert_eq!(b.host.calls().iter().filter(|c| c.id == dropped).count(), 1, "{:?}", b.lines());
    // Les mains nues sont une arme pour le jeu : elles restent, même demandées.
    item[16..20].copy_from_slice(&bare.to_le_bytes());
    b.host.writes(native("InventoryGetInventoryItemChild"), 3, &item);
    b.host.calls();
    b.command("step 4");
    b.rounds(2);
    assert!(b.host.calls().iter().all(|c| c.id != removed && c.id != dropped), "{:?}", b.lines());
    item[16..20].copy_from_slice(&pistol.to_le_bytes());
    // Un outil (la lampe de poche) reste quand on reprend tout ; demandé par son nom, il s'en va.
    item[36..40].copy_from_slice(&crate::hash::joaat(b"slotid_tool").to_le_bytes());
    b.host.writes(native("InventoryGetInventoryItemChild"), 3, &item);
    for (step, times) in [(4, 0), (1, 1)] {
        b.host.calls();
        b.command(&format!("step {step}"));
        b.rounds(2);
        assert_eq!(b.host.calls().iter().filter(|c| c.id == removed).count(), times, "outil, geste {step} : {:?}", b.lines());
    }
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

/// Une tenue par son nom : redemandée tant que le personnage ne la porte pas, trois secondes au plus ; la dernière demandée l'emporte.
#[test]
fn an_outfit_is_asked_until_it_is_worn() {
    let code = |ask: &str| format!("CreateThread(function() local p = CreatePed(4, GetHashKey('player_story000_00'), 1.0, 2.0, 3.0, 90.0, false, false) {ask} end)");
    let run = |ask: &str, worn: &[u8], frames: usize| {
        let mut b = Bench::new();
        b.host.returns(native("DoesEntityExist"), yes(1));
        b.host.returns(native("GetEquippedOutfitForPed"), yes(u64::from(crate::hash::joaat(worn))));
        b.simple("sp-a", &code(ask), "");
        b.launch_client_alone();
        for frame in 0..frames {
            b.host.set_time(frame as u64 * 50);
            b.round();
        }
        let (asked, awaited) = (b.host.outfits.lock().unwrap().clone(), b.host.awaited.lock().unwrap().clone());
        (asked, b.lines(), awaited)
    };
    let second = crate::hash::joaat(b"outfit_02");
    let (asked, lines, awaited) = run("SetPedOutfit(p, 'outfit_02')", b"outfit_02", 40);
    // Ses pièces l'attendent, puis plus.
    assert_eq!((asked, awaited), (vec![second], vec![5000, 0]), "{lines:?}");
    let (asked, lines, awaited) = run("SetPedOutfit(p, 'outfit_02')", b"outfit_09", 120);
    assert_eq!((asked, awaited), (vec![second; 12], vec![5000, 0]), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("SetPedOutfit: this ped has no such outfit")), "{lines:?}");
    let (asked, lines, awaited) = run("SetPedOutfit(p, 'outfit_01') SetPedOutfit(p, 'outfit_02')", b"outfit_02", 40);
    assert_eq!(asked, [crate::hash::joaat(b"outfit_01"), second], "la première ne revient pas : {lines:?}");
    assert_eq!(awaited, [5000, 5000, 0], "seule la dernière dit qu'elle est là");
    assert!(!lines.iter().any(|l| l.contains("SetPedOutfit")), "{lines:?}");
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

/// Les pièces se lisent en liste de { kit, variante } et se posent ; un personnage inconnu se dit, pour chacune.
#[test]
fn resource_copies_clothes() {
    let mut b = Bench::new();
    let code = r#"
        CreateThread(function()
            local p = CreatePed(4, GetHashKey('player_story000_00'), 1.0, 2.0, 3.0, 90.0, false, false)
            local pieces = GetPedClothes(p)
            print('pièces', #pieces, pieces[1][1], pieces[1][2], GetPedBodyParts(p)[1][3])
            SetPedClothes(p, pieces)
            RemoveOutfitKitFromPed(p, pieces[1][1])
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
    assert!(lines.iter().any(|l| l == "[sp-a] pièces\t2\t1228934310\t1155669136\thair"), "{lines:?}");
    assert!(lines.iter().any(|l| l == "[sp-a] inconnu\t0"), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("SetPedClothes: unknown entity")), "{lines:?}");
    // Retirée, une pièce encore en route ne vient plus.
    assert_eq!(*b.host.pieces.lock().unwrap(), [(0x4940_0ca6, 0x44e2_1c90), (0x6539_db49, 0x44e2_1c90), (0x4940_0ca6, 0)]);
}

/// Une pièce se donne par son nom, dans la version faite pour ce corps ; un nom inconnu se dit, et le reste se pose.
#[test]
fn a_piece_goes_by_its_name() {
    let mut b = Bench::new();
    let code = r#"
        CreateThread(function()
            local p = CreatePed(4, GetHashKey('player_story000_00'), 1.0, 2.0, 3.0, 90.0, false, false)
            SetPedClothes(p, { 'hair_color_jet_black', 'Tie_Front_Shrug_Black_Crochet', { 7, 8 }, 'une_piece_inconnue' })
            SetPedClothes(p, 'hair_color_jet_black')
            local found
            for _, piece in ipairs(GetClothesCatalog('hairColor')) do
                for i, name in ipairs(piece.names) do if name == 'hair_color_jet_black' then found = piece.kits[i] end end
            end
            print('au vestiaire', ('%x'):format(found))
        end)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    for _ in 0..12 {
        b.round();
    }
    let lines = b.lines();
    assert!(lines.iter().any(|l| l == "[sp-a] au vestiaire\t9002d44"), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("SetPedClothes: no piece is called 'une_piece_inconnue'")), "{lines:?}");
    assert_eq!(lines.iter().filter(|l| l.contains("SetPedClothes: no such piece")).count(), 1, "ce que le jeu refuse se dit une fois : {lines:?}");
    let put = b.host.pieces.lock().unwrap().clone();
    assert_eq!(put, [(0x0900_2d44, 0x44e2_1c90), (0x2ee6_64f4, 0x44e2_1c90), (7, 8), (0x0900_2d44, 0x44e2_1c90)], "{put:x?}");
}

/// Une ressource qui s'arrête emporte ses repères, ses invites, ses caméras, ses ensembles et ses marques ; ce qu'elle a déjà supprimé n'est pas redemandé :
/// le jeu a pu donner ce numéro à une autre ressource.
#[test]
fn a_stopped_resource_takes_what_it_made() {
    let mut b = Bench::new();
    let code = r#"
        BlipAddForCoords('BLIP_STYLE', 1.0, 2.0, 3.0)
        UiPromptRegisterBegin()
        CreateCameraWithParams('DEFAULT_SCRIPTED_CAMERA', vector3(1.0, 2.0, 3.0), vector3(0.0, 0.0, 0.0), 50.0, true, 2)
        AddDecal('un_genre', vector3(1.0, 2.0, 3.0), vector3(0.0, 0.0, -1.0), vector3(0.0, 1.0, 0.0), 1.0, 1.0, 0.0, 1.0, 1.0, 1.0, 1.0, -1.0)
        UiPromptDelete(12)
        DestroyItemSet(CreateItemSet(true))
        CreateItemSet(true)
    "#;
    let table = crate::natives::TableNatives::builtin();
    let id = |name: &str| table.find(name).unwrap_or_else(|| panic!("{name}")).id;
    b.host.returns(id("CreateItemSet"), [15, 0, 0, 0]);
    b.host.returns(id("IsItemSetValid"), [1, 0, 0, 0]);
    b.host.returns(id("BlipAddForCoords"), [11, 0, 0, 0]);
    b.host.returns(id("UiPromptRegisterBegin"), [12, 0, 0, 0]);
    b.host.returns(id("CreateCameraWithParams"), [13, 0, 0, 0]);
    b.host.returns(id("AddDecal"), [14, 0, 0, 0]);
    // Le repère et la caméra sont encore là.
    b.host.returns(id("DoesBlipExist"), [1, 0, 0, 0]);
    b.host.returns(id("DoesCamExist"), [1, 0, 0, 0]);
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    b.round();
    assert!(b.lines().is_empty());
    b.host.calls();
    b.command("stop sp-a");
    b.round();
    let calls = b.host.calls();
    let of = |name: &str| calls.iter().filter(|c| c.id == id(name)).map(|c| c.arguments.clone()).collect::<Vec<_>>();
    let blip = of("RemoveBlip");
    assert!(blip.len() == 1 && blip[0][0] > 0xFFFF, "l'adresse du numéro, pas le numéro : {blip:x?}");
    assert_eq!(of("DestroyCam"), [vec![13, 0]]);
    assert_eq!(of("RemoveDecal"), [vec![14]]);
    assert_eq!((of("UiPromptIsValid").len(), of("UiPromptDelete").len()), (0, 0), "l'invite, supprimée par le script");
    assert_eq!(of("DestroyItemSet"), [vec![15]], "le second ensemble, lui seul");
}

/// Les places que le jeu compte reviennent aussi : un son est arrêté puis libéré, avant son jeu de sons ; une zone part avant son volume ; un modèle caché revient, redit comme il a été caché.
#[test]
fn a_stopped_resource_gives_back_its_sounds_its_areas_and_what_it_hid() {
    let mut b = Bench::new();
    let table = crate::natives::TableNatives::builtin();
    let id = |name: &str| table.find(name).unwrap_or_else(|| panic!("{name}")).id;
    b.host.returns(id("RequestSoundSet"), [4, 0, 0, 0]);
    b.host.returns(id("CreateSound"), [0, 0, 0, 0]);
    b.host.returns(id("CreateVolumeByHash"), [9, 0, 0, 0]);
    b.host.returns(id("AddDispatchSpawnBlockingArea"), [0, 0, 0, 0]);
    b.host.returns(id("AddScenarioBlockingVolume"), [0xffff_ffff, 0, 0, 0]);
    b.host.returns(id("AddNavmeshBlockingObject"), [6, 0, 0, 0]);
    b.host.returns(id("DoesVolumeExist"), [1, 0, 0, 0]);
    let code = r#"
        local at, size = vector3(1.0, 2.0, 3.0), vector3(4.0, 4.0, 4.0)
        local set = RequestSoundSet('HUD_SOUNDS', false)
        CreateSound(set, 'UN_SON')
        StartAudioScene(3) StartAudioScene(3) StopAudioScene(3)
        CreateModelHide(at, 5.0, 'prop_palm_01', false)
        CreateModelHide(size, 5.0, 'prop_palm_01', false) RemoveModelHide(size, 5.0, 'prop_palm_01', false)
        local volume = CreateVolumeByHash('volBox', at, at, size)
        AddDispatchSpawnBlockingArea(volume) AddScenarioBlockingVolume(volume, 0) AddNavmeshBlockingVolume(volume, 7)
        AddNavmeshBlockingObject(at, size, 0.0, 7)
        RemoveNavmeshBlockingObject(6) AddNavmeshBlockingObject(at, size, 0.0, 7)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    b.round();
    assert!(b.lines().is_empty());
    let hidden = b.host.calls().into_iter().find(|c| c.id == id("CreateModelHide")).unwrap().arguments;
    b.command("stop sp-a");
    b.round();
    let calls = b.host.calls();
    let names = ["StopSound", "ReleaseSound", "ReleaseSoundSet", "StopAudioScene", "RemoveModelHide", "RemoveNavmeshBlockingObject", "RemoveNavmeshBlockingVolume", "RemoveScenarioBlockingArea", "RemoveDispatchSpawnBlockingArea", "DeleteVolume"];
    let said: Vec<_> = calls.iter().filter_map(|c| names.iter().find(|n| id(n) == c.id).map(|n| (*n, c.arguments.clone()))).collect();
    // Une zone que le jeu a refusée (-1) n'est pas rendue.
    assert_eq!(said.iter().map(|s| s.0).collect::<Vec<_>>(), ["StopSound", "ReleaseSound", "ReleaseSoundSet", "StopAudioScene", "RemoveModelHide", "RemoveNavmeshBlockingObject", "RemoveNavmeshBlockingVolume", "RemoveDispatchSpawnBlockingArea", "DeleteVolume"]);
    let of = |name: &str| said.iter().find(|s| s.0 == name).unwrap().1.clone();
    assert_eq!((of("StopSound"), of("ReleaseSound")[0], of("ReleaseSoundSet")[0], of("StopAudioScene")[0], of("RemoveNavmeshBlockingVolume")[0], of("DeleteVolume")[0]), (vec![0, 0], 0, 4, 3, 9, 9));
    assert_eq!((&of("RemoveModelHide")[..4], of("RemoveModelHide")[4]), (&hidden[..4], 0), "la même place, le même rayon, le même modèle");
    assert!(of("RemoveNavmeshBlockingObject")[0] > 0xffff, "l'adresse du numéro, pas le numéro");
}

/// Huit chemins pour tout le jeu : ceux d'une ressource qui s'arrête reviennent à tous, et la console nomme qui les garde quand plus personne n'en a. Une horde refusée à chaque image, elle, ne dit rien.
#[test]
fn the_paths_of_a_stopped_resource_come_back_and_forgotten_ones_are_named() {
    let mut b = Bench::new();
    let table = crate::natives::TableNatives::builtin();
    let id = |name: &str| table.find(name).unwrap_or_else(|| panic!("{name}")).id;
    let (ask, clear) = (id("NavmeshRequestPath"), id("NavmeshClearRequestedPath"));
    b.host.returns(id("PlayerPedId"), [5, 0, 0, 0]);
    b.host.share_entities(&[(1, [5, 0])]);
    b.host.returns(id("NavmeshRequestedPathQueryStatus"), [2, 0, 0, 0]);
    let code = "function path() return NavmeshRequestPath(PlayerPedId(), vector3(1.0, 2.0, 3.0), vector3(9.0, 2.0, 3.0), 1) end";
    b.simple("sp-horde", code, "");
    b.simple("sp-oublie", code, "");
    b.launch_client_alone();
    b.lines();
    let path = |b: &Bench, who: &str, answer: u64| {
        b.host.returns(ask, [answer, 0, 0, 0]);
        b.client_side::<i64>(who, "return path()")
    };
    assert_eq!([path(&b, "sp-oublie", 1), path(&b, "sp-oublie", 2), path(&b, "sp-horde", 3)], [1, 2, 3]);
    // Refusée juste après une demande prise : la vie d'une horde.
    assert_eq!(path(&b, "sp-horde", 0xffff_ffff), -1);
    b.advance(2_000);
    path(&b, "sp-horde", 0xffff_ffff);
    b.client_side::<()>("sp-horde", "NavmeshClearRequestedPath(3)");
    assert!(b.lines().is_empty());
    b.advance(2_000);
    path(&b, "sp-horde", 0xffff_ffff);
    path(&b, "sp-horde", 0xffff_ffff);
    let said = b.lines();
    assert!(said.len() == 1 && said[0].ends_with("no path for 4 s. The game holds eight at once, and these were not given back with NavmeshClearRequestedPath: sp-oublie 2"), "{said:?}");
    let given = |b: &Bench| b.host.calls().iter().filter(|c| c.id == clear).map(|c| c.arguments[0]).collect::<Vec<_>>();
    assert_eq!(given(&b), [3]);
    b.command("stop sp-oublie");
    b.round();
    let mut last = given(&b);
    last.sort_unstable();
    assert!(last.ends_with(&[1, 2]) || last == [1, 2], "{last:?}");
}

/// Le jeu n'inscrit qu'une fois un dictionnaire demandé, et un seul retrait annule tout : rendu par une ressource, il reste à l'autre, et part avec la dernière. Par le chemin court
/// (`RemoveAnimDict`) comme par le long (`RemoveVehicleAsset`).
#[test]
fn an_asset_stays_while_another_resource_holds_it() {
    for (ask, leave, name) in [("RequestAnimDict", "RemoveAnimDict", "anim@une_danse"), ("RequestVehicleAsset", "RemoveVehicleAsset", "akane")] {
        let mut b = Bench::new();
        let table = crate::natives::TableNatives::builtin();
        let id = |name: &str| table.find(name).unwrap_or_else(|| panic!("{name}")).id;
        let given = |b: &Bench| b.host.calls().iter().filter(|c| c.id == id(leave)).count();
        let more = if ask == "RequestVehicleAsset" { ", 31" } else { "" };
        b.host.returns(id("DoesAnimDictExist"), [1, 0, 0, 0]);
        for r in ["sp-a", "sp-b", "sp-c"] {
            let asks = if r == "sp-c" { String::new() } else { format!("{ask}('{name}'{more}) {ask}('{name}'{more})\n") };
            b.simple(r, &format!("{asks}AddEventHandler('rendre', function(who) if who == GetCurrentResourceName() then {leave}('{name}') end end)"), "");
        }
        b.launch_client_alone();
        b.round();
        assert_eq!((b.lines().len(), given(&b)), (0, 0));
        let leaves = |b: &mut Bench, who: &str| {
            b.client.as_ref().unwrap().engine().trigger("rendre", &[who.into()], crate::engine::Source::Locale);
            b.rounds(1);
        };
        leaves(&mut b, "sp-c");
        assert_eq!(given(&b), 0, "{leave} : elle ne l'avait pas demandé");
        leaves(&mut b, "sp-a");
        assert_eq!(given(&b), 0, "{leave} : l'autre s'en sert");
        b.command("stop sp-a");
        b.round();
        assert_eq!(given(&b), 0, "{leave} : déjà rendu");
        b.command("stop sp-b");
        b.round();
        assert_eq!(given(&b), 1, "{leave} : la dernière le rend");
    }
}

/// Des milliers de marques au sol, qui s'effacent seules, ne font pas oublier un repère.
#[test]
fn many_marks_do_not_make_macca_forget_a_blip() {
    let mut b = Bench::new();
    let table = crate::natives::TableNatives::builtin();
    let id = |name: &str| table.find(name).unwrap_or_else(|| panic!("{name}")).id;
    b.host.returns(id("BlipAddForCoords"), [11, 0, 0, 0]);
    b.host.returns(id("DoesBlipExist"), [1, 0, 0, 0]);
    b.host.returns(id("AddDecal"), [14, 0, 0, 0]);
    let code = "local at = vector3(1.0, 2.0, 3.0)\nBlipAddForCoords('BLIP_STYLE', 1.0, 2.0, 3.0)\nfor _ = 1, 5000 do AddDecal('un_genre', at, at, at, 1.0, 1.0, 0.0, 1.0, 1.0, 1.0, 1.0, -1.0) end";
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    b.round();
    assert!(b.lines().is_empty());
    b.host.calls();
    b.command("stop sp-a");
    b.round();
    let calls = b.host.calls();
    assert_eq!(calls.iter().filter(|c| c.id == id("RemoveBlip")).count(), 1);
    assert_eq!(calls.iter().filter(|c| c.id == id("RemoveDecal")).count(), 2952, "les plus récentes");
}

/// Un film du jeu, numéro 0 compris, est arrêté puis rendu avec la ressource qui l'a ouvert ; tant qu'une autre a le même, il reste.
#[test]
fn a_movie_goes_back_to_the_game_with_its_last_resource() {
    let mut b = Bench::new();
    let table = crate::natives::TableNatives::builtin();
    let id = |name: &str| table.find(name).unwrap_or_else(|| panic!("{name}")).id;
    b.host.returns(id("SetBinkMovie"), [0, 0, 0, 0]);
    b.host.returns(id("GetBinkMovieState"), [2, 0, 0, 0]);
    for name in ["sp-a", "sp-b"] {
        b.simple(name, "print(SetBinkMovie('TV/INFO_SWMP'))", "");
    }
    b.launch_client_alone();
    b.round();
    assert_eq!(b.lines(), ["[sp-a] 0", "[sp-b] 0"]);
    let calls = b.host.calls();
    let asked = calls.iter().find(|c| c.id == id("SetBinkMovie")).unwrap();
    assert_eq!((asked.arguments[0] as u32, asked.arguments[3]), (0x364e_ca2e, 0), "{asked:x?}");
    let of = |b: &Bench, command: &str| {
        b.command(command);
        b.round();
        let ours = [id("StopBinkMovie"), id("ReleaseBinkMovie")];
        b.host.calls().iter().filter(|c| ours.contains(&c.id)).map(|c| (c.id == ours[1], c.arguments[0])).collect::<Vec<_>>()
    };
    assert!(of(&b, "stop sp-a").is_empty(), "l'autre ressource le montre encore");
    assert_eq!(of(&b, "stop sp-b"), [(false, 0), (true, 0)], "arrêté, puis rendu");
}

/// Un film posé sur une télévision du monde quitte son écran avant d'être rendu ; -1 l'enlève, et un numéro qui n'existe pas se dit.
#[test]
fn a_movie_leaves_the_screens_of_the_world_first() {
    let mut b = Bench::new();
    let table = crate::natives::TableNatives::builtin();
    let id = |name: &str| table.find(name).unwrap_or_else(|| panic!("{name}")).id;
    b.host.returns(id("SetBinkMovie"), [3, 0, 0, 0]);
    b.host.returns(id("GetBinkMovieState"), [2, 0, 0, 0]);
    b.host.returns(id("SetEntityBinkMovie"), [1, 0, 0, 0]);
    let code = "local movie, me = SetBinkMovie('TV/INFO_SWMP'), PlayerPedId()\nprint(SetEntityBinkMovie(me, 0, movie))\nprint(pcall(SetEntityBinkMovie, me, 0, 8))\nprint(pcall(SetEntityBinkMovie, me, 1, movie))";
    b.host.returns(id("PlayerPedId"), [0xbe, 7, 0, 0]);
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    b.round();
    let lines = b.lines();
    assert_eq!(lines[0], "[sp-a] true", "{lines:?}");
    assert!(lines[1].contains("movie goes from 0 to 7, or -1 for none") && lines[2].contains("screen can only be 0"), "{lines:?}");
    b.host.calls();
    b.command("stop sp-a");
    b.round();
    let said: Vec<_> = b.host.calls().into_iter().map(|c| (c.id, c.arguments[0], c.arguments.last().copied().unwrap_or(0) as i32)).collect();
    let at = |name: &str| said.iter().position(|c| c.0 == id(name)).unwrap_or_else(|| panic!("{name} : {said:?}"));
    assert_eq!((said[at("SetEntityBinkMovie")].1, said[at("SetEntityBinkMovie")].2), (0xbe, -1));
    assert!(at("SetEntityBinkMovie") < at("ReleaseBinkMovie"));
}

/// La valeur qui arrête le jeu est refusée avec sa raison, et une faute de numéro ne lui parvient pas.
#[test]
fn a_movie_refuses_what_stops_the_game() {
    let mut b = Bench::new();
    b.simple("sp-a", "print(pcall(SetBinkMovie, 'TV/INFO_SWMP', false, false, -1))\nprint(GetBinkMovieState(-1), GetBinkMovieState(8), PlayBinkMovie(-1))", "");
    b.launch_client_alone();
    let lines = b.lines();
    assert!(lines[0].starts_with("[sp-a] false") && lines[0].contains("SetBinkMovie: variant can only be 0"), "{lines:?}");
    assert_eq!(lines[1], "[sp-a] 0\t0", "{lines:?}");
    assert!(b.host.calls().is_empty());
}

/// Une boucle sur toutes les portes arrêtait le jeu : la 501e est refusée avec sa raison, celles déjà demandées répondent toujours.
#[test]
fn the_doors_a_script_asks_for_are_counted() {
    let mut b = Bench::new();
    b.simple("sp-a", "for door = 1, 500 do GetDoorIdFromHash(door) end\nprint(pcall(GetDoorIdFromHash, 501))\nprint(pcall(GetDoorIdFromHash, 500))", "");
    b.launch_client_alone();
    let lines = b.lines();
    assert!(lines[0].starts_with("[sp-a] false") && lines[0].contains("GetDoorIdFromHash: scripts hold 500 different doors"), "{lines:?}");
    assert!(lines[1].starts_with("[sp-a] true"), "{lines:?}");
    assert_eq!(b.host.calls().len(), 501, "la porte refusée n'arrive pas au jeu");
}

/// Le jeu en a besoin aussi : quand sa réserve baisse, une porte neuve est refusée avant les 500, et celles déjà tenues répondent toujours.
#[test]
fn a_new_door_waits_for_the_game_to_have_room() {
    let mut b = Bench::new();
    *b.host.door_room.lock().unwrap() = Some(201);
    b.simple("sp-a", "CreateThread(function()\nprint(pcall(GetDoorIdFromHash, 1))\nWait(100)\nprint(pcall(GetDoorIdFromHash, 2))\nprint(pcall(GetDoorIdFromHash, 1))\nend)", "");
    b.launch_client_alone();
    *b.host.door_room.lock().unwrap() = Some(200);
    b.advance(200);
    let lines = b.lines();
    assert!(lines[0].starts_with("[sp-a] true") && lines[2].starts_with("[sp-a] true"), "{lines:?}");
    assert!(lines[1].starts_with("[sp-a] false") && lines[1].contains("scripts hold 1 different doors"), "{lines:?}");
}

/// Pleine, une réserve du jeu le ferme dès qu'il y veut une place : les scripts s'arrêtent avant, avec une erreur, et reprennent quand elle se vide.
#[test]
fn a_reserve_of_the_game_keeps_places_for_it() {
    let mut b = Bench::new();
    let left = |b: &Bench, n| b.host.free.lock().unwrap().insert("item_sets".to_owned(), n);
    left(&b, 100);
    b.simple("sp-a", "CreateThread(function()\nprint(pcall(CreateItemSet, true))\nWait(100)\nprint(pcall(CreateItemSet, true))\nend)", "");
    b.launch_client_alone();
    left(&b, 101);
    b.advance(200);
    let lines = b.lines();
    assert!(lines[0].starts_with("[sp-a] false") && lines[0].contains("CreateItemSet: the game has 100 places left"), "{lines:?}");
    assert!(lines[1].starts_with("[sp-a] true"), "{lines:?}");
    assert_eq!(b.host.calls().len(), 1, "la refusée n'arrive pas au jeu");
}

/// De même pour ce que créent les scripts : objets, personnages et véhicules partagent une réserve.
#[test]
fn a_script_that_creates_without_end_is_told_before_the_game_stops() {
    let mut b = Bench::new();
    b.host.free.lock().unwrap().insert("script_things".to_owned(), 100);
    b.simple("sp-a", "CreateThread(function()\nprint(CreateVehicle('akane', 1.0, 2.0, 3.0, 0.0))\nprint(CreatePed(4, 's_m_x_di_privatesecurity_00', 1.0, 2.0, 3.0, 0.0))\nprint('la suite')\nend)", "");
    b.launch_client_alone();
    b.advance(500);
    let lines = b.lines();
    assert_eq!(lines.iter().filter(|l| l.contains("no room left for one more")).count(), 2, "{lines:?}");
    assert_eq!(lines.iter().filter(|l| *l == "[sp-a] 0").count(), 2, "elles rendent 0 : {lines:?}");
    assert!(lines.iter().any(|l| l == "[sp-a] la suite"), "et le script continue : {lines:?}");
}

/// Un numéro que le jeu n'a pas donné inscrit une porte neuve, et se compte aussi ; celui qu'il a rendu a déjà sa place, et zéro n'est aucune porte.
#[test]
fn a_door_given_by_its_number_is_counted_once() {
    let mut b = Bench::new();
    let id = |name: &str| crate::natives::TableNatives::builtin().find(name).unwrap_or_else(|| panic!("{name}")).id;
    b.host.returns(id("GetDoorIdFromHash"), [77, 0, 0, 0]);
    let code = "local door = GetDoorIdFromHash(1)\nfor n = 1, 499 do SetDoorActionFlags(1000 + n, 1, true) end\n\
        print(pcall(SetDoorActionFlags, 5000, 1, true))\nprint(pcall(SetDoorActionFlags, door, 1, true), pcall(SetDoorActionFlags, 1001, 1, true), pcall(SetDoorActionFlags, 0, 1, true))\nprint(pcall(GetDoorIdFromHash, 2))";
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    let lines = b.lines();
    assert!(lines[0].starts_with("[sp-a] false") && lines[0].contains("SetDoorActionFlags: scripts hold 500 different doors"), "{lines:?}");
    assert!(!lines[1].contains("false"), "le numéro du jeu, un numéro déjà compté, zéro : {lines:?}");
    assert!(lines[2].starts_with("[sp-a] false"), "les deux façons partagent les mêmes places : {lines:?}");
}

/// Une recherche s'arrête avec un message quand le jeu n'a plus la place de ce qu'elle trouverait.
#[test]
fn a_search_needs_room() {
    let mut b = Bench::new();
    let code = "print(pcall(GetEntitiesNearPoint, vector3(1.0, 2.0, 3.0), 20.0, 15, 3))";
    b.host.room(455);
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    let lines = b.lines();
    assert!(lines[0].contains("false") && lines[0].contains("Wait(0)"), "{lines:?}");
}

/// Les places du vestiaire, puis les pièces d'une place ; une place inconnue se dit.
#[test]
fn a_script_reads_the_wardrobe() {
    // Les pièces nommées sont dans la liste complète du SDK (`tools/setup.ps1`).
    if !cfg!(full_models) {
        return;
    }
    let mut b = Bench::new();
    let code = r#"
        local slots = GetClothesSlots()
        print(#slots > 60, table.find(slots, 'hair') ~= nil, table.find(slots, 'shoes') ~= nil)
        for _, piece in ipairs(GetClothesCatalog('hair')) do
            if piece.model:find('^player_story000_00_hairbob_fr1_001') and piece.color == '' then print(piece.gender, piece.state, piece.kits[1]) end
        end
        for _, piece in ipairs(GetClothesCatalog('hairColor')) do
            if piece.color == 'blonde' then print(#piece.kits > 50) end
        end
        print(pcall(GetClothesCatalog, 'chapeaux'))
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    let lines = b.lines();
    assert_eq!(lines[0], "[sp-a] true\ttrue\ttrue", "{lines:?}");
    assert!(lines[1].starts_with("[sp-a] female\t1155669136\t"), "{lines:?}");
    assert_eq!(lines[2], "[sp-a] true", "{lines:?}");
    assert!(lines[3].starts_with("[sp-a] false") && lines[3].contains("unknown slot 'chapeaux'"), "{lines:?}");
}
