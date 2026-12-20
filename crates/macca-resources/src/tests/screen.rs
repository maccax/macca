//! Un « Appuyez sur E » d'un script déjà écrit, tel quel : le texte et l'aide à l'écran, le nom d'un repère, et les commandes par leur numéro du jeu précédent.

use super::Bench;
use crate::client::Order;
use crate::keyboard::PAD;

const E: u16 = b'E' as u16;

fn screen(b: &Bench) -> Vec<String> {
    std::mem::take(&mut *b.host.screen.lock().unwrap())
}

#[test]
fn a_drawn_text_lives_one_frame_and_goes_to_the_page_only_when_it_changes() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        AddTextEntry('SPEED', 'Vitesse ~a~ km/h sur ~1~')
        CreateThread(function()
            for _, speed in ipairs({ 80, 80, 90 }) do
                SetTextFont(4) SetTextScale(0.0, 0.35) SetTextColour(255, 0, 0, 200) SetTextCentre(true) SetTextOutline()
                BeginTextCommandDisplayText('SPEED') AddTextComponentInteger(speed) AddTextComponentInteger(130)
                EndTextCommandDisplayText(0.5, 0.9)
                -- Les réglages valent pour un seul texte.
                SetTextEntry('STRING') AddTextComponentString('~g~Garage') DrawText(0.1, 0.2)
                Wait(0)
            end
        end)
        "#,
        "",
    );
    b.launch_client_alone();
    b.rounds(4);
    let first = r#"[["Vitesse 80 km/h sur 130",0.5,0.9,0.35,4,255,0,0,200,1,0,1,2],["~g~Garage",0.1,0.2,0.5,0,255,255,255,255,0,0,1,0]]"#;
    assert_eq!(screen(&b), [first.to_owned(), first.replace("80", "90"), "[]".to_owned()]);
    assert!(b.lines().is_empty());
}

#[test]
fn a_help_shows_the_key_of_the_player_and_goes_when_nobody_asks_any_more() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        function Help(ms)
            BeginTextCommandDisplayHelp('STRING')
            AddTextComponentSubstringPlayerName('~INPUT_CONTEXT~ Ouvrir ~INPUT_AUTRE~')
            EndTextCommandDisplayHelp(0, false, true, ms or -1)
        end
        Help(2000)
        "#,
        "",
    );
    b.launch_client_alone();
    let shown = screen(&b);
    assert!(shown.len() == 1 && shown[0].starts_with(r#"[["~h~[E]~h~ Ouvrir ~INPUT_AUTRE~",0.015,0.115,"#), "{shown:?}");
    b.advance(1900);
    assert!(screen(&b).is_empty() && b.client_side::<bool>("sp-a", "return IsHelpMessageBeingDisplayed()"));
    b.advance(200);
    assert_eq!(screen(&b), ["[]"]);
    // À la manette, son bouton ; redemandée à chaque image, elle part 0,3 s après le dernier appel.
    b.orders.clone().unwrap().send(Order::Key(PAD + 2, true)).unwrap();
    b.round();
    b.client_side::<()>("sp-a", "Help() Help()");
    b.round();
    assert!(screen(&b)[0].contains("[▶]"));
    b.advance(400);
    assert_eq!(screen(&b), ["[]"]);
    // Un sous-titre, effacé par une autre ligne du script ; et le nom d'un repère.
    b.client_side::<()>("sp-a", "BeginTextCommandPrint('STRING') AddTextComponentSubstringPlayerName('Suivez-le') EndTextCommandPrint(3000, true)");
    b.round();
    assert!(screen(&b)[0].starts_with(r#"[["Suivez-le",0.5,"#));
    b.client_side::<()>("sp-a", "ClearPrints() BeginTextCommandSetBlipName('STRING') AddTextComponentString('Garage Éloi') EndTextCommandSetBlipName(7)");
    b.round();
    assert_eq!(screen(&b), ["repère 7 : Garage Éloi", "[]"]);
}

#[test]
fn the_controls_of_gta_5_are_read_by_their_number() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        function Keys()
            return ('%s %s %s %s'):format(tostring(IsControlJustPressed(0, 38)), tostring(IsControlPressed(0, 38)), tostring(IsControlJustReleased(0, 51)),
                tostring(IsDisabledControlPressed(0, 38)))
        end
        CreateThread(function()
            while true do
                if Cut then DisableControlAction(0, 38, true) end
                if All then DisableAllControlActions(0) EnableControlAction(0, 1, true) end
                print(Keys())
                Wait(0)
            end
        end)
        "#,
        "",
    );
    b.launch_client_alone();
    let orders = b.orders.clone().unwrap();
    let seen = |b: &mut Bench, key: Option<bool>| {
        if let Some(down) = key {
            orders.send(Order::Key(E, down)).unwrap();
        }
        b.lines();
        b.round();
        b.lines().pop().unwrap().replace("[sp-a] ", "")
    };
    assert_eq!(seen(&mut b, None), "false false false false");
    assert_eq!(seen(&mut b, Some(true)), "true true false true");
    assert_eq!(seen(&mut b, None), "false true false true");
    assert_eq!(seen(&mut b, Some(false)), "false false true false");
    assert_eq!(seen(&mut b, None), "false false false false");

    // Coupée : seules les lectures « Disabled » la voient, et le jeu coupe la sienne du même nom.
    b.client_side::<()>("sp-a", "Cut = true");
    b.host.calls();
    assert_eq!(seen(&mut b, Some(true)), "false false false true");
    let pickup = u64::from(crate::hash::joaat(b"INPUT_PICKUP"));
    let cut: Vec<_> = b.host.calls().into_iter().filter(|c| c.id == 10209).map(|c| c.arguments).collect();
    assert_eq!(cut, [vec![0, pickup, 1]]);
    b.client_side::<()>("sp-a", "Cut = nil");
    b.rounds(2);
    assert_eq!(seen(&mut b, None), "false true false true");

    // Toutes, sauf celles qu'un script rend.
    b.client_side::<()>("sp-a", "All = true");
    b.host.calls();
    assert_eq!(seen(&mut b, None), "false false false true");
    let cut: Vec<u64> = b.host.calls().into_iter().filter(|c| c.id == 10209).map(|c| c.arguments[1]).collect();
    assert_eq!((cut.len(), cut.contains(&pickup), cut.contains(&u64::from(crate::hash::joaat(b"INPUT_LOOK_LR")))), (360, true, false));
    // Une empreinte du jeu va au jeu, comme avant.
    b.client_side::<bool>("sp-a", "return IsControlPressed(0, 'INPUT_JUMP')");
    assert!(b.host.calls().iter().any(|c| c.id == 10667));
}

#[test]
fn a_blip_takes_its_colour_and_a_plate_is_short() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        SetBlipColour(7, 1) SetBlipColour(7, 0x11223344) SetBlipAlpha(7, 300)
        print(GetBlipColour(7) == 0x11223344, GetBlipAlpha(7), GetBlipColour(8))
        "#,
        "print(SetVehicleNumberPlateText(1, 'BEAUCOUP TROP'), SetVehicleNumberPlateText(1, 'é'))",
    );
    b.launch_client_alone();
    assert_eq!(b.lines(), ["[sp-a] true\t255\t0"]);
    assert_eq!(screen(&b), ["repère 7 : Some([224, 50, 50])", "repère 7 : Some([17, 34, 51])", "repère 7 : opacité 255"]);
}

#[test]
fn a_label_of_the_game_is_read_by_its_name_or_its_hash() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        AddTextEntry('mine', 'À moi')
        print(GetLabelText('street_ocean'), GetStreetNameFromHashKey(GetHashKey('street_ocean')), GetLabelText('mine'), GetLabelText('Akane'), GetStreetNameFromHashKey(0) == '')
        print(DoesTextLabelExist('street_ocean'), DoesTextLabelExist('mine'), DoesTextLabelExist('rien'))
        local zone = GetNameOfZone(-5.0, 0.0, 0.0)
        print(zone == ('0x%08x'):format(bit32.band(GetHashKey('street_ocean'), 0xffffffff)), GetLabelText(zone), GetLabelText(zone:upper()), GetNameOfZone(vector3(5.0, 0.0, 0.0)) == '')
        "#,
        "",
    );
    b.launch_client_alone();
    assert_eq!(b.lines(), ["[sp-a] Ocean Drive\tOcean Drive\tÀ moi\tAkane\ttrue", "[sp-a] true\ttrue\tfalse", "[sp-a] true\tOcean Drive\tOcean Drive\ttrue"]);
}

#[test]
fn shapes_of_the_world_live_one_frame() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        CreateThread(function()
            for _ = 1, 2 do
                DrawMarker(1, 10.0, 20.0, 30.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 2.0, 1.0, 255, 128, 0, 100, false, false, 2, false, nil, nil, false)
                DrawLine(vector3(0, 0, 0), vector3(0, 0, 5), 1, 2, 3, 4)
                DrawPoly(0, 0, 0, 1, 0, 0, 0, 1, 0, 255, 255, 255, 255)
                DrawSphere(1.0, 2.0, 3.0, 4.0, 0, 255, 0, 0.5)
                Wait(0)
            end
            print(pcall(DrawLine, 0, 0, 0 / 0, 1, 1, 1, 1, 1, 1, 1))
        end)
        "#,
        "",
    );
    b.launch_client_alone();
    b.rounds(4);
    let shapes = std::mem::take(&mut *b.host.shapes.lock().unwrap());
    assert_eq!(shapes.iter().map(|s| s.is_empty()).collect::<Vec<_>>(), [false, false, true], "puis plus rien, dit une fois");
    let colors: std::collections::HashSet<[u8; 4]> = shapes[0].iter().map(|v| v.color).collect();
    assert!([[255, 128, 0, 100], [1, 2, 3, 4], [255; 4], [0, 255, 0, 127]].iter().all(|c| colors.contains(c)), "{colors:?}");
    assert!(shapes[0].len().is_multiple_of(3) && shapes[0] == shapes[1]);
    assert!(b.text().contains("a finite number is expected"));
}

#[test]
fn a_menu_of_gta_5_draws_its_pictures_its_text_and_its_buttons() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        print(HasStreamedTextureDictLoaded('commonmenu'), GetSafeZoneSize())
        local movie = RequestScaleformMovie('INSTRUCTIONAL_BUTTONS')
        print(movie == RequestScaleformMovie('instructional_buttons'), HasScaleformMovieLoaded(movie))
        PushScaleformMovieFunction(movie, 'CLEAR_ALL') PopScaleformMovieFunctionVoid()
        for slot, b in ipairs({ { 191, 'Choisir' }, { 194, 'Retour' } }) do
            BeginScaleformMovieMethod(movie, 'SET_DATA_SLOT')
            ScaleformMovieMethodAddParamInt(slot - 1)
            PushScaleformMovieMethodParameterButtonName(GetControlInstructionalButton(2, b[1], true))
            PushScaleformMovieMethodParameterString(b[2])
            EndScaleformMovieMethod()
        end
        CallScaleformMovieMethod(movie, 'DRAW_INSTRUCTIONAL_BUTTONS')
        SetScriptGfxAlign(76, 84) SetScriptGfxAlignParams(0.01, 0.02, 0.0, 0.0)
        DrawSprite('commonmenu', 'gradient_nav', 0.1, 0.1, 0.2, 0.04, 0.0, 255, 128, 0, 200)
        DrawSprite('commonmenu', 'shop_box_tickb', 0.1, 0.1, 0.02, 0.0555, 0.0, 255, 255, 255, 255)
        ResetScriptGfxAlign()
        SetScriptGfxAlign(82, 66)
        print(GetScriptGfxPosition(-0.25, -0.5))
        ResetScriptGfxAlign()
        DrawScaleformMovieFullscreen(movie, 255, 255, 255, 255, 0)
        RequestScaleformMovie('digiscanner') RequestScaleformMovie('digiscanner')
        "#,
        "",
    );
    b.launch_client_alone();
    let lines = b.lines();
    assert_eq!(lines[..3], ["[sp-a] true\t1", "[sp-a] true\ttrue", "[sp-a] 0.75\t0.5"]);
    assert_eq!(lines[3..], ["[sp-a] RequestScaleformMovie: 'digiscanner' is not in le jeu and Macca has nothing in its place: it draws nothing"]);
    let shown = screen(&b);
    assert!(shown[0].contains("☑\u{FE0E}") && shown[0].contains("0.11,") && shown[0].contains("Retour  ~h~[") && shown[0].contains("]~h~     Choisir  ~h~["), "{shown:?}");
    let floats = |c: &crate::host::NoteCall| c.arguments[1..5].iter().map(|&x| f32::from_bits(x as u32)).collect::<Vec<_>>();
    let rects: Vec<_> = b.host.calls().iter().filter(|c| c.id == 10245).map(|c| (floats(c), c.arguments[6..10].iter().map(|&x| x as i32).collect::<Vec<_>>())).collect();
    assert_eq!(rects.len(), 1);
    assert!((rects[0].0[0] - 0.11).abs() < 1e-5 && (rects[0].0[1] - 0.12).abs() < 1e-5 && rects[0].1 == [255, 128, 0, 200], "{rects:?}");
}

#[test]
fn a_text_is_measured_and_notes_pile_up_above_the_map() {
    let mut b = Bench::new();
    b.host.returns(10294, [f32::to_bits(16.0 / 9.0).into(), 0, 0, 0]);
    b.simple(
        "sp-a",
        r#"
        local function wide(text) SetTextFont(0) SetTextScale(1.0, 0.5) BeginTextCommandWidth('STRING') AddTextComponentSubstringPlayerName(text) return EndTextCommandGetWidth(true) end
        print(wide('') == 0, wide('mm') > wide('ii'), math.abs(wide('mm') - 2 * wide('m')) < 1e-6, wide('m') > 0.005 and wide('m') < 0.02)
        SetTextScale(1.0, 0.5) SetTextWrap(0.0, 0.1)
        BeginTextCommandLineCount('STRING') AddTextComponentSubstringPlayerName('une phrase assez longue pour trois lignes') print(GetTextScreenLineCount(0.0, 0.0) >= 3)
        SetNotificationTextEntry('STRING') AddTextComponentString('Première') local first = DrawNotification(false, false)
        BeginTextCommandThefeedPost('STRING') AddTextComponentSubstringPlayerName('Deuxième') EndTextCommandThefeedPostTicker(false, true)
        function Forget() ThefeedRemoveItem(first) end
        "#,
        "",
    );
    b.launch_client_alone();
    assert_eq!(b.lines(), ["[sp-a] true\ttrue\ttrue\ttrue", "[sp-a] true"]);
    let shown = screen(&b);
    let top = |text: &str, name: &str| text.split(&format!("\"{name}\",0.015,")).nth(1).unwrap().split(',').next().unwrap().parse::<f64>().unwrap();
    assert!(top(&shown[0], "Première") < top(&shown[0], "Deuxième") && top(&shown[0], "Deuxième") < 0.7, "{shown:?}");
    b.client_side::<mlua::Value>("sp-a", "Forget()");
    b.rounds(1);
    assert!(!screen(&b)[0].contains("Première"));
    b.advance(7100);
    assert_eq!(screen(&b), ["[]"]);
}

#[test]
fn an_old_name_of_gta_5_leads_to_the_one_of_today() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        print(World3dToScreen2d ~= nil, UseParticleFxAssetNextCall ~= nil, GetGameplayCamCoords ~= nil, UneFonctionInconnue == nil)
        World3dToScreen2d(1.0, 2.0, 3.0)
        "#,
        "",
    );
    b.launch_client_alone();
    assert_eq!(b.lines(), ["[sp-a] true\ttrue\ttrue\ttrue"]);
    assert_eq!(b.host.calls().len(), 1);
}

/// La saisie la plus courante des scripts : on attend, on lit, sans jamais rester bloqué.
#[test]
fn a_text_is_asked_then_read_and_the_controls_come_back() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        function Ask(title, text, max)
            AddTextEntry('FMMC_KEY_TIP1', title)
            DisplayOnscreenKeyboard(1, 'FMMC_KEY_TIP1', '', text, '', '', '', max)
            while UpdateOnscreenKeyboard() ~= 1 and UpdateOnscreenKeyboard() ~= 2 do Wait(0) end
            return GetOnscreenKeyboardResult()
        end
        print('avant ' .. UpdateOnscreenKeyboard() .. ' ' .. tostring(GetOnscreenKeyboardResult()))
        CreateThread(function()
            print('lu ' .. tostring(Ask('~b~Montant~s~', '1500', 5)))
            print('lu ' .. tostring(Ask('Nom', '', 30)))
            DisplayOnscreenKeyboard(1, 'FMMC_KEY_TIP8', '', '', '', '', '', 0)
            CancelOnscreenKeyboard()
            print('fermée ' .. UpdateOnscreenKeyboard())
            Ask('Encore', '', 10)
        end)
        "#,
        "",
    );
    b.launch_client_alone();
    b.rounds(2);
    let off = |b: &Bench| b.client_side::<bool>("sp-a", "return IsControlEnabled(0, 24) == false");
    assert_eq!(screen(&b), ["saisie 1 « Montant » : « 1500 », 5 au plus"]);
    assert!(b.text().contains("avant -1 nil") && off(&b));
    let answer = |id: u32, text: Option<&str>| b.orders.as_ref().unwrap().send(Order::Typed(id, text.map(str::to_owned))).unwrap();
    // Une vieille réponse ne compte pas ; la bonne est coupée à la longueur demandée.
    answer(9, Some("non"));
    b.rounds(1);
    assert!(screen(&b).is_empty());
    answer(1, Some("12345678"));
    b.rounds(2);
    assert!(b.text().ends_with("lu 12345"));
    assert_eq!(screen(&b), ["saisie 2 « Nom » : «  », 30 au plus"]);
    // Abandonnée : rien à lire ; puis fermée par le script, et par l'arrêt de la ressource.
    answer(0, None);
    b.rounds(2);
    let said = b.text();
    assert!(said.contains("lu nil") && said.contains("fermée 2"), "{said}");
    assert_eq!(screen(&b), ["saisie 3 «  » : «  », 1000 au plus", "saisie fermée", "saisie 4 « Encore » : «  », 10 au plus"]);
    b.command("stop sp-a");
    b.rounds(1);
    assert_eq!(screen(&b), ["saisie fermée"]);
}
