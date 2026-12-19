//! Les natives depuis Lua, par le faux hôte : il note les blocs reçus et rend ce qu'on lui a dit de rendre.

use super::Bench;
use crate::host::NoteCall;

/// Des natives d'essai, une par genre.
const TEST: &str = "Essai_Entier\t0x100\tn:entier\tentier\n\
                     Essai_Naturel\t0x101\tn:naturel\tnaturel\n\
                     Essai_Reel\t0x102\tx:reel\treel\n\
                     Essai_Bool\t0x103\tb:bool\tbool\n\
                     Essai_Long\t0x104\tn:entier64\tentier64\n\
                     Essai_Empreinte\t0x105\tnom:empreinte\tempreinte\n\
                     Essai_Texte\t0x106\tt:texte\ttexte\n\
                     Essai_Bloc\t0x107\tb:bloc(16), n:entier\trien\n\
                     Essai_Cache\t0x108\ta:entier, _fixe:entier=77, _libre:entier64, b:bool=vrai, c:reel=1.5\trien\n\
                     Essai_Vecteurs\t0x109\ta:vecteur, n:entier, b:vecteur\tvecteur\n\
                     Essai_Vm\t0x10a\t-\tentier\tsûr\tvm\n";

const PED: [u64; 2] = [0xaaaa_bbbb_cccc_dddd, 0x1111];
const ID_PED: u32 = 12570;
const ID_COORDS: u32 = 10348;
const ID_PLACER: u32 = 12781;

fn float(x: f32) -> u64 {
    u64::from(x.to_bits())
}

fn two(x: f32, y: f32) -> u64 {
    float(x) | float(y) << 32
}

fn bench() -> Bench {
    let mut b = Bench::new();
    b.natives = TEST.to_owned();
    b.host.returns(ID_PED, [PED[0], PED[1], 0, 0]);
    b.host.returns(ID_COORDS, [two(10.5, -20.25), float(30.0), 0, 0]);
    b
}

#[test]
fn by_name_on_request() {
    let mut b = bench();
    b.host.returns(10353, [200, 0, 0, 0]);
    b.host.returns(10352, [float(1.5), 0, 0, 0]);
    b.simple(
        "sp-a",
        r#"
        -- Rien n'est fabriqué tant qu'un script n'a pas nommé la native.
        print(rawget(_G, 'PlayerPedId'), type(PlayerPedId), rawget(_G, 'PlayerPedId') ~= nil,
            rawget(_G, 'GetClockHours'))
        local ped = PlayerPedId()
        print(ped, math.type(ped), PlayerPedId() == ped, GetPlayerPed(-1) == ped, GetPlayerPed(3))
        local pos = GetEntityCoords(ped)
        print(type(pos), pos)
        SetEntityCoordsNoOffset(ped, 1.5, 2.5, 3.5)
        SetEntityCoordsNoOffset(ped, vector3(4, 5, 6), true, false, true, 0.25)
        print(GetEntityHealth(ped), GetEntityHeading(ped), select('#', SetEntityHeading(ped, 1.0)))
        print(SetCetteNativeNExistePas, pcall(function() SetCetteNativeNExistePas(1) end))
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    // Luau fige les globales de base : la native faite au premier usage se garde à part. `type` d'un vector3 natif :
    // 'vector'.
    assert_eq!(l[0], "[sp-a] nil\tfunction\tfalse\tnil");
    assert_eq!(l[1], "[sp-a] 1\tinteger\ttrue\ttrue\t0");
    assert_eq!(l[2], "[sp-a] vector\tvector3(10.5, -20.25, 30.0)");
    assert_eq!(l[3], "[sp-a] 200\t1.5\t0");
    assert!(l[4].starts_with("[sp-a] nil\tfalse\t"), "{}", l[4]);
    // Le message de Luau ne nomme pas la globale.
    assert!(l[4].contains("sp-a/cl.lua:12: attempt to call a nil value"), "{}", l[4]);
    let calls = b.host.calls();
    let note = |id: u32, arguments: &[u64], return_slots: u32| NoteCall {
        id,
        arguments: arguments.to_vec(),
        return_slots,
    };
    assert_eq!(calls[0], note(ID_PED, &[], 2));
    // PlayerPedId trois fois, puis les coordonnées : la référence de 16 octets et l'option par défaut (vrai).
    assert_eq!(calls[3], note(ID_COORDS, &[PED[0], PED[1], 1], 2));
    // Trois nombres ou un vector3 : le même bloc de 16 octets ; les options absentes valent zéro.
    assert_eq!(calls[4], note(ID_PLACER, &[PED[0], PED[1], two(1.5, 2.5), float(3.5), 0, 0, 0, 0], 0));
    assert_eq!(calls[5], note(ID_PLACER, &[PED[0], PED[1], two(4.0, 5.0), float(6.0), 1, 0, 1, float(0.25)], 0));
    assert_eq!(calls[6], note(10353, &[PED[0], PED[1]], 1));
    assert_eq!(calls[8], note(12791, &[PED[0], PED[1], float(1.0)], 0));
    assert_eq!(calls.len(), 9);
}

/// Un ancien nom, de native ou de fonction de la couche, marche comme le nouveau et le dit une fois, des deux côtés.
#[test]
fn an_old_name_still_works_and_says_so_once() {
    let mut b = bench();
    b.old_names = "OldPedId\tPlayerPedId\t0.3.0\nOldTimer\tGetGameTimer\t0.3.1\nOldGone\tNowhere\t0.3.0\n".to_owned();
    b.host.returns(ID_COORDS, [two(10.5, -20.25), float(30.0), 0, 0]);
    b.simple(
        "sp-a",
        r#"
        print(OldPedId() == PlayerPedId(), OldPedId == OldPedId, OldTimer() == GetGameTimer(), OldGone, NeverKnown)
        print(Macca.InvokeNative('OldPedId', Macca.ResultAsEntity()) == PlayerPedId())
        "#,
        "print(type(OldTimer()), NeverKnown)",
    );
    b.launch();
    let l = b.lines();
    let count = |t: &str| l.iter().filter(|x| x.contains(t)).count();
    assert_eq!(count("[sp-a] true\ttrue\ttrue\tnil\tnil"), 1, "{l:#?}");
    assert_eq!(count("[sp-a] true"), 2, "{l:#?}");
    assert_eq!(count("number\tnil"), 1, "{l:#?}");
    assert_eq!(count("OldPedId is now called PlayerPedId (since 0.3.0)"), 1, "{l:#?}");
    assert_eq!(count("OldTimer is now called GetGameTimer (since 0.3.1)"), 2, "une fois de chaque côté : {l:#?}");
}

#[test]
fn each_kind_argument_and_return() {
    let mut b = bench();
    b.host.returns(0x100, [0xffff_ffff_ffff_fff9, 0, 0, 0]);
    b.host.returns(0x101, [0xffff_fff9, 0, 0, 0]);
    b.host.returns(0x102, [float(-2.5), 0, 0, 0]);
    b.host.returns(0x103, [1, 0, 0, 0]);
    b.host.returns(0x104, [0x7fff_ffff_ffff_ffff, 0, 0, 0]);
    b.host.returns(0x105, [0xb779_a091, 0, 0, 0]);
    b.host.returns(0x106, [0x5000, 0, 0, 0]);
    b.host.text(0x5000, b"texte du jeu");
    b.host.returns(0x109, [two(1.0, 2.0), float(3.0), 0, 0]);
    b.simple(
        "sp-a",
        r#"
        print(Essai_Entier(-7), Essai_Naturel(4000000000), Essai_Reel(0.1), Essai_Bool(true), Essai_Bool(false))
        print(Essai_Long(-1), Essai_Empreinte('adder'), Essai_Empreinte(`adder`), Essai_Texte('bonjour'))
        Essai_Bloc(string.pack('<I4 I4 d', 1, 2, 1.5), 9)
        Essai_Cache(5)
        Essai_Cache(5, false, 2.0)
        print(Essai_Vecteurs(vector3(1, 2, 3), 7, 4, 5, 6))
        print(Essai_Entier(), Essai_Entier(3.0), Essai_Bool(1), Essai_Bool(0), Essai_Reel(2))
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(l[0], "[sp-a] -7\t4294967289\t-2.5\ttrue\ttrue");
    // Luau : un entier de 64 bits devient un réel, exact jusqu'à 2^53 seulement.
    assert_eq!(l[1], "[sp-a] 9223372036854776000\t-1216765807\t-1216765807\ttexte du jeu");
    assert_eq!(l[2], "[sp-a] vector3(1.0, 2.0, 3.0)");
    let a: Vec<Vec<u64>> = b.host.calls().into_iter().map(|a| a.arguments).collect();
    assert_eq!(a[0], [(-7i64) as u64]);
    assert_eq!(a[1], [4_000_000_000]);
    assert_eq!(a[2], [float(0.1)]);
    assert_eq!((&a[3], &a[4]), (&vec![1], &vec![0]));
    assert_eq!(a[5], [u64::MAX]);
    assert_eq!((&a[6], &a[7]), (&vec![0xb779_a091], &vec![0xb779_a091]));
    // Un texte : l'adresse d'une copie terminée par un zéro, vivante le temps de l'appel.
    assert!(a[8].len() == 1 && a[8][0] != 0);
    // Un bloc d'octets tels quels (deux entiers de 32 bits, un réel de 64), puis l'argument suivant.
    assert_eq!(a[9], [1 | 2 << 32, 1.5f64.to_bits(), 9]);
    // Les cases cachées ne se donnent pas : la fixe vaut 77, la libre zéro ; les valeurs par défaut se remplacent.
    assert_eq!(a[10], [5, 77, 0, 1, float(1.5)]);
    assert_eq!(a[11], [5, 77, 0, 0, float(2.0)]);
    assert_eq!(a[12], [two(1.0, 2.0), float(3.0), 7, two(4.0, 5.0), float(6.0)]);
    // Rien : zéro ; un réel entier passe pour un entier ; un nombre pour un booléen.
    assert_eq!((&a[13], &a[14], &a[15], &a[16], &a[17]), (&vec![0], &vec![3], &vec![1], &vec![0], &vec![float(2.0)]));
}

#[test]
fn errors_clear_never_crash() {
    let mut b = bench();
    b.host.refuses(0x100, "adresse hors du code du jeu");
    b.simple(
        "sp-a",
        r#"
        local ped = PlayerPedId()
        print(pcall(GetEntityCoords, 'pas une entité'))
        print(pcall(GetEntityCoords, 9999))
        print(pcall(SetEntityCoordsNoOffset, ped, 'x', 2, 3))
        print(pcall(SetEntityCoordsNoOffset, ped, { 1, 2, 3 }))
        print(pcall(Essai_Texte, 12))
        print(pcall(Essai_Bloc, ('x'):rep(17), 1))
        print(pcall(Essai_Entier, 1))
        print(pcall(Essai_Vm))
        print(GetEntityCoords(0))
        GetEntityCoords('pas une entité')
        "#,
        "print(pcall(PlayerPedId))\n\
         print(pcall(function() return Citizen.InvokeNative(0x100) end))\n\
         print(GetClockHoursInconnue)",
    );
    b.launch();
    let l = b.lines();
    let expected = "PlayerPedId is a game native and can only be called on the client";
    assert!(l[0].contains("[sp-a/server] false") && l[0].contains(expected), "{}", l[0]);
    // Le message de Luau ne nomme pas le champ.
    assert!(l[1].contains("attempt to call a nil value"), "{}", l[1]);
    assert_eq!(l[2], "[sp-a/server] nil");
    assert!(l[3].contains("GetEntityCoords: argument 1 (entity): expected an entity, got string"), "{}", l[3]);
    let expected = "GetEntityCoords: argument 1 (entity): 9999 is not an entity returned by a native";
    assert!(l[4].contains(expected), "{}", l[4]);
    let expected = "SetEntityCoordsNoOffset: argument 2 (position): expected a vector or three numbers, got string";
    assert!(l[5].contains(expected), "{}", l[5]);
    assert!(l[6].contains("argument 2 (position): expected a vector or three numbers, got table"), "{}", l[6]);
    assert!(l[7].contains("Essai_Texte: argument 1 (t): expected a string, got integer"), "{}", l[7]);
    assert!(l[8].contains("Essai_Bloc: argument 1 (b): 17 bytes given, maximum 16"), "{}", l[8]);
    assert!(l[9].contains("Essai_Entier: adresse hors du code du jeu"), "{}", l[9]);
    assert!(l[10].contains("Essai_Vm requires an active game script VM: call rejected"), "{}", l[10]);
    // Zéro : « pas d'entité », passé tel quel au jeu.
    assert_eq!(l[11], "[sp-a] vector3(10.5, -20.25, 30.0)");
    // Sans pcall : le fichier et la ligne du script.
    let expected = "[sp-a] error in sp-a/cl.lua: sp-a/cl.lua:12: GetEntityCoords: argument 1";
    assert!(l[12].starts_with(expected), "{}", l[12]);
}

#[test]
fn native_marked_vm_allowed_by_setting() {
    let mut b = bench();
    b.settings.natives_vm = true;
    b.host.returns(0x10a, [5, 0, 0, 0]);
    b.simple("sp-a", "print(Essai_Vm())", "");
    b.launch_client_alone();
    assert_eq!(b.lines(), ["[sp-a] 5"]);
}

#[test]
fn native_per_image_in_loop() {
    let mut b = bench();
    b.simple(
        "sp-a",
        "CreateThread(function()\n\
             while true do\n\
                 Wait(0)\n\
                 SetVehicleDensityMultiplierThisFrame(0.1)\n\
                 SetPedDensityMultiplierThisFrame(0.1)\n\
             end\n\
         end)",
        "",
    );
    b.launch_client_alone();
    assert!(b.host.calls().is_empty());
    // Une image, un appel de chaque : ni plus, ni moins, dans l'ordre du script.
    for _ in 0..5 {
        b.round();
        let calls = b.host.calls();
        assert_eq!(calls.len(), 2);
        assert_eq!((calls[0].id, &calls[0].arguments), (13048, &vec![float(0.1)]));
        assert_eq!((calls[1].id, calls[1].return_slots), (12913, 0));
    }
    assert!(b.lines().is_empty());
}

/// `RemoveBlip` prend l'adresse du numéro : la couche tient la variable, et rien ne part sans numéro.
#[test]
fn a_blip_goes_by_reference() {
    const REMOVE_BLIP: u32 = 13512;
    let mut b = bench();
    b.simple("sp-a", "RemoveBlip(4242)\nprint(pcall(RemoveBlip))\nprint(pcall(RemoveBlip, 'x'))", "");
    b.launch_client_alone();
    let l = b.lines();
    assert!(l[0].contains("argument 1 (blip): expected an integer, got nil"), "{}", l[0]);
    assert!(l[1].contains("expected an integer"), "{}", l[1]);
    let calls = b.host.calls();
    assert_eq!((calls.len(), calls[0].id, calls[0].arguments.len(), calls[0].return_slots), (1, REMOVE_BLIP, 1, 0));
    // Une adresse alignée, pas le numéro.
    assert!(calls[0].arguments[0] > 0x10000 && calls[0].arguments[0].is_multiple_of(16));
}

#[test]
fn low_level_call() {
    let mut b = bench();
    b.host.returns(0x200, [0xffff_ffff_ffff_fff9, 0, 0, 0]);
    b.host.returns(0x201, [two(1.0, 2.0), float(3.0), 0, 0]);
    b.host.returns(0x202, [0x5000, 0, 0, 0]);
    b.host.text(0x5000, b"un texte");
    b.host.returns(0x203, [PED[0], PED[1], 0, 0]);
    b.host.returns(0x204, [float(2.5), 0, 0, 0]);
    b.simple(
        "sp-a",
        r#"
        local ped = PlayerPedId()
        -- Le numéro d'une native, en nombre ou en texte, ou son nom dans la table.
        print(Citizen.InvokeNative(0x200, Citizen.ResultAsInteger()),
            Citizen.InvokeNative('512', Citizen.ResultAsLong()),
            Citizen.InvokeNative('0x200', Citizen.ReturnResultAnyway()),
            Citizen.InvokeNative('0x204', Citizen.ResultAsFloat()),
            Citizen.InvokeNative('GetEntityCoords', Citizen.EntityRef(ped), true, Citizen.ResultAsVector()))
        print(select('#', Citizen.InvokeNative(0x200)), Citizen.InvokeNative(0x200, Citizen.ResultAsBoolean()))
        print(Citizen.InvokeNative(0x201, 7, 1.5, true, false, nil, 'texte', vector3(1, 2, 3), Citizen.EntityRef(ped),
            Citizen.ResultAsVector()))
        print(Citizen.InvokeNative(0x202, Citizen.ResultAsString()),
            Citizen.InvokeNative(0x203, Citizen.ResultAsEntity()) == ped)
        print(pcall(Citizen.InvokeNative))
        print(pcall(Citizen.InvokeNative, 0x200, {}))
        print(pcall(Citizen.InvokeNative, 0x200, Citizen.EntityRef(4242)))
        print(pcall(Citizen.InvokeNative, 0))
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(l[0], "[sp-a] -7\t-7\t-7\t2.5\tvector3(10.5, -20.25, 30.0)");
    assert_eq!(l[1], "[sp-a] 0\ttrue");
    assert_eq!(l[2], "[sp-a] vector3(1.0, 2.0, 3.0)");
    assert_eq!(l[3], "[sp-a] un texte\ttrue");
    assert!(l[4].contains("a native is expected"), "{}", l[4]);
    assert!(l[5].contains("argument 1: tables are not supported"), "{}", l[5]);
    assert!(l[6].contains("4242 is not an entity returned by a native"), "{}", l[6]);
    assert!(l[7].contains("a native is expected"), "{}", l[7]);
    let calls = b.host.calls();
    // Trois écritures du même numéro, un autre, puis les coordonnées par leur nom.
    assert!(calls[1..4].iter().all(|a| a.id == 0x200) && calls[4].id == 0x204);
    assert_eq!((calls[5].id, calls[5].return_slots), (ID_COORDS, 2));
    assert_eq!(calls[5].arguments, [PED[0], PED[1], 1]);
    // Un argument de chaque genre : entier, réel de 32 bits, booléens, rien, adresse d'un texte, vecteur, entité.
    let a = &calls[8];
    assert_eq!(a.id, 0x201);
    assert_eq!(&a.arguments[..5], [7, float(1.5), 1, 0, 0]);
    assert!(a.arguments[5] != 0);
    assert_eq!(&a.arguments[6..], [two(1.0, 2.0), float(3.0), PED[0], PED[1]]);
}

#[test]
fn local_player_and_time_game() {
    let mut b = bench();
    b.host.set_time(123_456);
    b.simple(
        "sp-a",
        "print(PlayerId(), GetPlayerServerId(PlayerId()), GetPlayerName(PlayerId()), GetPlayerFromServerId(1),\n\
             GetPlayerFromServerId(5), GetGameTimer())",
        "print(GetGameTimer())",
    );
    b.launch();
    // Côté serveur, l'heure est celle de la couche ; côté client, celle du jeu.
    assert_eq!(b.lines(), ["[sp-a/server] 0", "[sp-a] 0\t1\tEssai\t0\t-1\t123456"]);
}

/// Un identifiant de 64 bits écrit en texte (les couches du monde de Gellhorn) ; mal écrit, il est refusé, jamais arrondi.
#[test]
fn a_wide_integer_can_be_given_as_text() {
    let mut b = bench();
    b.simple(
        "sp-a",
        r#"
        Essai_Long('0xE527E53C6FD1A159')
        Essai_Long('0X7')
        for _, bad in ipairs({ 'E527E53C6FD1A159', '0x', '0x1E527E53C6FD1A159', '0x+7', 'bonjour' }) do
            print(pcall(Essai_Long, bad))
        end
        "#,
        "",
    );
    b.launch_client_alone();
    let calls: Vec<Vec<u64>> = b.host.calls().into_iter().map(|a| a.arguments).collect();
    assert_eq!(calls, [[0xE527_E53C_6FD1_A159], [7]]);
    let l = b.lines();
    assert_eq!(l.len(), 5);
    assert!(l.iter().all(|l| l.contains("expected an integer or '0x…' text, got string")), "{l:?}");
}

/// Les couches du monde par leur nom : le numéro se calcule, sans tenir compte de la casse ; un numéro en texte passe tel quel.
#[test]
fn a_layer_of_the_world_is_known_by_its_name() {
    let mut b = bench();
    b.host.returns(10726, [1, 0, 0, 0]);
    b.simple(
        "sp-a",
        r#"
        RequestIpl('lo_rtrk_track_basic_loop')
        print(IsIplActive('LO_RTRK_Track_Basic_Loop'))
        RemoveIpl('0xE527E53C6FD1A159')
        print(pcall(RequestIpl, 12))
        "#,
        "",
    );
    b.launch_client_alone();
    let calls: Vec<(u32, Vec<u64>)> = b.host.calls().into_iter().map(|a| (a.id, a.arguments)).collect();
    let layer = vec![0xE527_E53C_6FD1_A159];
    assert_eq!(calls, [(12650, layer.clone()), (10726, layer.clone()), (12608, layer)]);
    let l = b.lines();
    assert_eq!(l[0], "[sp-a] true");
    assert!(l[1].contains("RequestIpl (name of a layer)"), "{}", l[1]);
}

#[test]
fn a_resource_knows_that_the_pause_menu_is_open() {
    let mut b = bench();
    b.simple("sp-a", "print(IsPauseMenuActive())", "print(IsPauseMenuActive == nil)");
    b.launch_client_alone();
    assert_eq!(b.lines()[0], "[sp-a] true");
}

/// Un programme du jeu coupé par une ressource : refusé s'il est indispensable, rendu quand elle le dit ou s'arrête.
#[test]
fn a_game_script_stays_off_until_its_resource_stops() {
    let mut b = bench();
    b.simple(
        "sp-race",
        r#"
        print(SetGameScriptEnabled(0x9EDAAB12, false), SetGameScriptEnabled('another_script', false))
        print(SetGameScriptEnabled('another_script', true))
        print(pcall(SetGameScriptEnabled, 1, false))
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(l[0], "[sp-race] true\ttrue", "{l:?}");
    assert!(l.iter().any(|l| l.contains("the game needs it")), "{l:?}");
    assert_eq!(b.host.programs(), [("sp-race".to_owned(), 0x9EDA_AB12)]);
    b.command("stop sp-race");
    b.rounds(2);
    assert!(b.host.programs().is_empty());
}
