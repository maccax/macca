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
                     Essai_Sol\t0x10b\tposition:vecteur, hauteur:out(float), normale:out(vector3)\tbool\n\
                     Essai_Dates\t0x10c\tannee:inout(int), mois:inout(int)=12, juste:out(bool)\trien\n\
                     Essai_Fiche\t0x10d\tqui:out(entity), fiche:out(bytes(24)), code:out(hash), grand:out(int64), cle:in(16)\trien\n\
                     Essai_Modele\t0x10e\tmodele:modele\tmodele\n\
                     Essai_Liste\t0x10f\tcle:hash, liste:inout(int64)\tbool\n\
                     Essai_Nom64\t0x110\tdictionary:empreinte64\trien\n\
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
    // Le jeu répond 1,5 radian : le script lit des degrés.
    assert_eq!(l[3], "[sp-a] 200\t85.94367218017578\t0");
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
    assert_eq!(calls[8], note(12791, &[PED[0], PED[1], float(1.0_f32.to_radians())], 0));
    assert_eq!(calls.len(), 9);
}

/// Un point absurde arrêterait le jeu : refusé avec sa raison, par les deux chemins et par les créations ; un décalage, lui, n'est pas un endroit.
#[test]
fn a_point_outside_the_world_never_reaches_the_game() {
    let mut b = bench();
    b.natives += "Essai_Place\t0x120\tposition:vecteur\trien\nEssai_Decalage\t0x121\toffset:vecteur\trien\n";
    let code = r#"
        Essai_Place(12000.0, -9000.0, 800.0) Essai_Place(vector3(1.0, 2.0, 49000.0)) Essai_Decalage(vector3(0.0, 0.0, 90000.0))
        for _, wrong in ipairs({ vector3(0.0, 0.0, 3.4e38), vector3(0.0 / 0.0, 0.0, 0.0), vector3(60000.0, 0.0, 0.0) }) do print(pcall(Essai_Place, wrong)) end
        print(pcall(Essai_Place, 0.0, 1.0 / 0.0, 0.0)) print(pcall(Essai_Decalage, vector3(0.0 / 0.0, 0.0, 0.0)))
        CreateThread(function() print('created', CreatePed(4, 'player_story000_00', vector3(0.0, 0.0, 3.4e38), 0.0)) end)
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    for _ in 0..4 {
        b.round();
    }
    assert_eq!(b.host.calls().iter().filter(|c| matches!(c.id, 0x120 | 0x121)).count(), 3, "les trois bons seulement");
    let l = b.lines();
    let told = |t: &str| l.iter().filter(|l| l.contains(t)).count();
    assert_eq!((told("(position): (0, 0, 3.4e38) is outside the world"), told("three finite numbers are expected"), told("is outside the world")), (1, 3, 3), "{l:#?}");
    assert!(l.iter().any(|l| l == "[sp-a] created\t0"), "{l:#?}");
}

/// Un code de 64 bits se donne par son nom, sans égard aux majuscules, ou tel quel en texte.
#[test]
fn a_64_bit_code_goes_by_its_name() {
    let mut b = bench();
    b.simple("sp-a", "Essai_Nom64('blips') Essai_Nom64('BLIPS') Essai_Nom64('0x6d1cc0f2d54799bb') print(pcall(Essai_Nom64, true))", "");
    b.launch_client_alone();
    let given: Vec<u64> = b.host.calls().iter().map(|c| c.arguments[0]).collect();
    assert_eq!(given, [0x6d1c_c0f2_d547_99bb; 3]);
    let l = b.lines();
    assert!(l.iter().any(|l| l.contains("argument 1 (dictionary): expected a name or its '0x…' text, got boolean")), "{l:#?}");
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
    // Un nombre de Luau est exact jusqu'à 2^53 : au-delà, la valeur vient en texte, entière.
    assert_eq!(l[1], "[sp-a] 0x7fffffffffffffff\t-1216765807\t-1216765807\ttexte du jeu");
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

/// Une native qui écrit par adresse rend ses valeurs après son résultat, dans l'ordre ; le script ne donne que ce qu'elle lit.
#[test]
fn values_written_by_address_come_after_the_result() {
    let mut b = bench();
    b.host.returns(0x10b, [1, 0, 0, 0]);
    b.host.writes(0x10b, 2, &12.5f32.to_le_bytes());
    b.host.writes(0x10b, 3, &[0.0f32, 0.5, 1.0].iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>());
    b.host.writes(0x10c, 0, &2026i32.to_le_bytes());
    b.host.writes(0x10c, 1, &(-3i32).to_le_bytes());
    b.host.writes(0x10c, 2, &[1]);
    b.host.writes(0x10d, 0, &PED.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>());
    b.host.writes(0x10d, 1, b"vingt-quatre octets, oui");
    b.host.writes(0x10d, 2, &0x8000_0001u32.to_le_bytes());
    b.host.writes(0x10d, 3, &(-5i64).to_le_bytes());
    b.host.writes(0x10d, 4, &[0; 16]);
    b.simple(
        "sp-a",
        r#"
        print(Essai_Sol(vector3(1, 2, 3)))
        print(Essai_Dates(1999))
        print(Essai_Dates(-7, 5))
        local qui, fiche, code, grand, reste = Essai_Fiche('une cle')
        print(qui == PlayerPedId(), fiche, #fiche, code == -2147483647, grand, reste)
        print(pcall(Essai_Dates, 'texte'))
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(l[0], "[sp-a] true\t12.5\tvector3(0.0, 0.5, 1.0)");
    assert_eq!(l[1], "[sp-a] 2026\t-3\ttrue");
    assert_eq!(l[2], "[sp-a] 2026\t-3\ttrue");
    assert_eq!(l[3], "[sp-a] true\tvingt-quatre octets, oui\t24\ttrue\t-5\tnil");
    assert!(l[4].contains("argument 1 (annee): expected an integer"), "{}", l[4]);
    let int = |n: i32| n.to_le_bytes().to_vec();
    let read = b.host.read_before_writing();
    // Les sorties pures sont à zéro ; ce que le script donne, ou le défaut, est dans la variable avant l'appel.
    assert_eq!(read[..2], [vec![0; 4], vec![0; 12]]);
    assert_eq!(read[12], *b"une cle\0\0\0\0\0\0\0\0\0");
    assert_eq!(read[2..8], [int(1999), int(12), vec![0], int(-7), int(5), vec![0]]);
}

/// Un bloc donné par une table est celui que `string.pack` fabriquait ; un champ oublié, inconnu ou mal rempli se dit.
#[test]
fn a_block_is_given_as_a_table() {
    let mut b = bench();
    b.host.writes(13507, 2, &[0; 144]);
    b.host.writes(15231, 1, &[0; 80]);
    b.simple(
        "sp-a",
        r#"
        local me = PlayerPedId()
        PlayEntityScriptedAnim(me, string.pack('<I8I4I4fffI4ffi4I4I4I4I8I8I8f', 0, GetHashKey('dico') % 4294967296, GetHashKey('clip') % 4294967296, 0, 1, 1, 0x35B1D869, 0.5, 0.6, -1,
            0, 0, 0, 3, 1, 0, -1))
        PlayEntityScriptedAnim(me, { dict = 'dico', clip = 'clip', filter = 0x35B1D869, blendIn = 0.5, blendOut = 0.6, loop = true, hold = true, overlay = true })
        PlaySound(4, string.pack('<I8I4I8I8', 0, 1, 0, 0) .. string.rep('\0', 40) .. string.pack('<I4', 2))
        PlaySound(4)
        PlaySound(4, { entity = me })
        PlaySound(4, { position = vector3(1, 2, 3) })
        TaskGoStraightToCoord(me, { position = vector3(1, 2, 3), heading = 90.0 })
        for _, wrong in ipairs({ { dict = 'a' }, { dict = 'a', clip = 'b', boucle = true }, { dict = 'a', clip = 'b', rate = 'vite' }, 5 }) do print(pcall(PlayEntityScriptedAnim, me, wrong)) end
        print(pcall(PlayEntityScriptedAnim, me))
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    for (line, said) in l.iter().zip(["'clip' is missing", "no field 'boucle' (dict, clip, start", "'rate': expected a number, got string", "expected a table (dict, clip", "expected a table (dict, clip"]) {
        assert!(line.starts_with("[sp-a] false") && line.contains(said), "{line} : {said}");
    }
    let read = b.host.read_before_writing();
    assert_eq!(read[0], read[1], "les mêmes octets");
    let word = |r: &[u8], at: usize| u32::from_le_bytes(r[at..at + 4].try_into().unwrap());
    // Le son de l'interface : sans place, puis depuis une entité, puis depuis un endroit.
    assert_eq!([3, 4, 5].map(|i| (word(&read[i], 8), word(&read[i], 68))), [(0, 2), (1, 2), (2, 2)]);
    assert_eq!(read[4][12..28], PED.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()[..]);
    assert_eq!(word(&read[5], 44), 2.0f32.to_bits());
    let calls = b.host.calls();
    let go = &calls.iter().find(|c| c.id == 13201).unwrap().arguments[2..];
    assert_eq!(go[..5], [two(1.0, 2.0), float(3.0), float(1.0) | u64::from(u32::MAX) << 32, float(0.5) << 32, float(std::f32::consts::FRAC_PI_2)]);
}

/// Le script donne et reçoit des degrés, le jeu des radians : une rotation, un cap (de 0 à 360) et une valeur de sortie. `Citizen.InvokeNative` aussi.
#[test]
fn angles_are_in_degrees_for_the_script() {
    let mut b = bench();
    use std::f32::consts::{FRAC_PI_2, PI};
    b.host.signatures.store(true, std::sync::atomic::Ordering::Relaxed);
    b.host.returns(10361, [two(-FRAC_PI_2, 0.0), float(PI), 0, 0]);
    b.host.returns(15896, [float(-FRAC_PI_2), 0, 0, 0]);
    b.host.returns(13403, [1, 0, 0, 0]);
    b.host.writes(13403, 2, &[1.0f32, 2.0, 3.0].iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>());
    b.host.writes(13403, 3, &(-FRAC_PI_2).to_le_bytes());
    b.simple(
        "sp-a",
        r#"
        local me = PlayerPedId()
        print(GetEntityRotation(me), GetPedFacingHeading(me))
        print(GetClosestVehicleNodeWithHeading(vector3(1, 2, 3)))
        SetEntityRotation(me, 0.0, 0.0, 90.0)
        SetEntityRotation(me, vector3(0, 0, 90))
        Citizen.InvokeNative('SetEntityHeading', me, 180.0)
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(l[0], "[sp-a] vector3(-90.0, 0.0, 180.0)\t270");
    assert_eq!(l[1], "[sp-a] true\tvector3(1.0, 2.0, 3.0)\t270");
    let calls = b.host.calls();
    let given = |id: u32| calls.iter().filter(|c| c.id == id).map(|c| c.arguments[2..].to_vec()).collect::<Vec<_>>();
    // Trois nombres ou un vecteur : la même rotation, un quart de tour.
    assert_eq!(given(12805), vec![vec![0, float(FRAC_PI_2), 2, 1]; 2]);
    assert_eq!(given(12791), [[float(PI)]]);
}

/// `DoesEntityExist` répond faux à un numéro inconnu ; un pneu reçoit un coup sans dégâts, puis le vrai.
#[test]
fn two_natives_are_completed_by_the_layer() {
    let mut b = bench();
    b.simple(
        "sp-a",
        r#"
        print(DoesEntityExist(9999), DoesEntityExist(PlayerPedId()))
        SetVehicleTyreBurst(PlayerPedId(), 2, true, 800.0)
        "#,
        "",
    );
    b.host.returns(10220, [1, 0, 0, 0]);
    b.launch_client_alone();
    assert_eq!(b.lines(), ["[sp-a] false\ttrue"]);
    let hits: Vec<(u64, u64)> = b.host.calls().iter().filter(|c| c.id == 15539).map(|c| (c.arguments[3], c.arguments[4])).collect();
    assert_eq!(hits, [(0, 0), (1, float(800.0))]);
}

/// Sans raison, les munitions montent ou baissent sous celle que le jeu attend ; sans hauteur, un point est au sol, ou à la hauteur du joueur.
#[test]
fn what_a_script_leaves_out_is_what_fits() {
    let mut b = bench();
    b.simple(
        "sp-a",
        r#"
        for _, n in ipairs({ 80, 50, 20 }) do SetPedAmmoByType(PlayerPedId(), 7, n) end
        SetPedAmmoByType(PlayerPedId(), 7, 20, 'DROPPED')
        SetNewWaypoint(1.0, 2.0)
        SetNewWaypoint(1.0, 2.0, 3.0)
        "#,
        "",
    );
    b.host.returns(10452, [50, 0, 0, 0]);
    b.host.returns(13416, [1, 0, 0, 0]);
    b.host.writes(13416, 2, &12.5f32.to_le_bytes());
    b.launch_client_alone();
    assert!(b.lines().is_empty(), "{:?}", b.lines());
    let calls = b.host.calls();
    let all = |id: u32, slot: usize| calls.iter().filter(|c| c.id == id).map(|c| c.arguments[slot]).collect::<Vec<_>>();
    assert_eq!(all(12877, 3), [80, 50, 20, 20]);
    assert_eq!(all(12877, 4), [0x4eb1_d11a, 0x4eb1_d11a, 0x518e_5c1c, 0x8c64_6009]);
    assert_eq!(all(14166, 2), [float(12.5), float(3.0)]);

    // Le sol n'est pas chargé là-bas : la hauteur du joueur.
    let mut b = bench();
    b.simple("sp-a", "SetNewWaypoint(1.0, 2.0)", "");
    b.host.returns(10348, [0, float(7.5), 0, 0]);
    b.launch_client_alone();
    assert_eq!(b.host.calls().iter().filter(|c| c.id == 14166).map(|c| c.arguments.clone()).collect::<Vec<_>>(), [[float(1.0), float(2.0), float(7.5), 0]]);
}

/// La liste revient en table : des nombres, ou une table par élément quand il en a plusieurs.
#[test]
fn a_list_of_the_game_comes_back_as_a_table() {
    for (stride, words, expected) in [(4u32, vec![7i32, -5], "2\t7\t-5"), (8, vec![1, 2, 3, 4], "2\t1,2\t3,4"), (4, vec![], "0\tnil\tnil")] {
        let mut b = bench();
        b.host.returns(0x10f, [1, 0, 0, 0]);
        b.host.writes(0x10f, 1, &0x5000u64.to_le_bytes());
        b.host.lists.lock().unwrap().insert(0x5000, (stride, words.iter().flat_map(|w| w.to_le_bytes()).collect()));
        let code = r#"
            local ok, list = Essai_Liste('cle')
            local function show(x) return type(x) == 'table' and table.concat(x, ',') or x end
            print(#list, show(list[1]), show(list[2]))
        "#;
        b.simple("sp-a", code, "");
        b.launch_client_alone();
        assert_eq!(b.lines(), [format!("[sp-a] {expected}")]);
    }
}

/// Un modèle se donne par son nom, son empreinte (signée ou non) ou son identité en texte, et revient comme `GetHashKey`.
#[test]
fn a_model_goes_by_its_name_or_its_hash() {
    let mut b = bench();
    let akane = crate::hash::joaat(b"akane");
    let id = u64::from(akane) << 32 | u64::from(akane);
    b.host.returns(0x10e, [id, 0, 0, 0]);
    b.simple(
        "sp-a",
        r#"
        local hash = GetHashKey('akane')
        print(Essai_Modele('akane') == hash, Essai_Modele(hash) == hash, Essai_Modele(hash % 4294967296) == hash)
        Essai_Modele('0xE527E53C6FD1A159')
        Essai_Modele('pas_un_modele')
        print(pcall(Essai_Modele, vector3(1, 2, 3)))
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(l[0], "[sp-a] true\ttrue\ttrue");
    assert!(l[1].contains("expected a model name or its hash"), "{}", l[1]);
    let given: Vec<u64> = b.host.calls().iter().map(|c| c.arguments[0]).collect();
    assert_eq!(given, [id, id, id, 0xe527_e53c_6fd1_a159, u64::from(crate::hash::joaat(b"pas_un_modele"))]);
}

/// Le modèle d'une entité est nommé par ce qu'elle porte, même quand le registre des modèles ne le connaît pas encore ; sans nom, son identité reste un texte.
#[test]
fn the_model_of_an_entity_is_read_on_the_entity() {
    let mut b = bench();
    let id = 0xe527_e53c_6fd1_a159;
    b.host.returns(10358, [id, 0, 0, 0]);
    b.simple("sp-a", "", "");
    b.launch_client_alone();
    let read = "tostring(GetEntityModel(PlayerPedId())) .. ' ' .. type(GetEntityModel(PlayerPedId()))";
    assert_eq!(b.client_side::<String>("sp-a", read), "0xe527e53c6fd1a159 string");
    b.host.carried.lock().unwrap().insert(PED, (id, crate::hash::joaat(b"prop_bench")));
    assert!(b.client_side::<bool>("sp-a", "GetEntityModel(PlayerPedId()) == GetHashKey('prop_bench')"));
    b.host.carried.lock().unwrap().insert(PED, (1, 2));
    assert_eq!(b.client_side::<String>("sp-a", read), "0xe527e53c6fd1a159 string", "un autre modèle ne compte pas");
}

/// Une native gardée n'atteint pas le jeu avec une entité disparue : elle ne fait rien, sans erreur.
#[test]
fn a_guarded_native_never_reaches_the_game_with_a_missing_entity() {
    let mut b = bench();
    b.simple(
        "sp-a",
        r#"
        ped, push = PlayerPedId(), ApplyForceToEntityCenterOfMass
        push(ped, 1, vector3(0, 1, 0), true, true, false)
        "#,
        "",
    );
    b.launch_client_alone();
    let pushes = |b: &Bench| b.host.calls().iter().filter(|c| c.id == 10050).count();
    assert_eq!(pushes(&b), 1);
    b.host.entity_gone(PED);
    let answers = "select('#', push(ped, 1, vector3(0, 1, 0), true, true, false)) + select('#', push(0, 1, vector3(0, 1, 0), true, true, false))";
    assert_eq!(b.client_side::<i64>("sp-a", answers), 0);
    assert_eq!(pushes(&b), 0);
}

/// Une commande coupée se lit par sa lecture à part, qui ne touche que son propre appel.
#[test]
fn a_disabled_control_can_still_be_read() {
    let mut b = bench();
    b.simple("sp-a", "", "");
    b.launch_client_alone();
    let reads = "IsControlPressed(0, 'input_jump') == IsDisabledControlPressed(0, 'input_jump') and GetDisabledControlNormal(0, 'input_look_lr') == 0";
    assert!(b.client_side::<bool>("sp-a", reads));
    b.client_side::<()>("sp-a", "IsControlJustPressed(0, 'input_jump')");
    assert_eq!(b.host.calls().iter().map(|c| c.id).collect::<Vec<_>>(), [10667, 10667, 10323, 10665]);
    assert_eq!(b.host.read_disabled(), [10667, 10323]);
}

/// Les autres joueurs présents : leur indice est leur numéro sur le serveur, leur personnage une entité comme une autre.
#[test]
fn the_other_players_are_listed_with_their_ped() {
    let mut b = bench();
    b.host.show_players(&[(7, [0x77, 1]), (9, [0x99, 1])]);
    b.simple("sp-a", "", "");
    b.launch();
    assert_eq!(b.client_side::<String>("sp-a", "table.concat(GetActivePlayers(), ' ')"), "0 7 9");
    let seen = "GetPlayerPed(7) ~= 0 and GetPlayerPed(7) ~= GetPlayerPed(9) and GetPlayerPed(8) == 0 and GetPlayerPed(0) == PlayerPedId() \
        and NetworkGetPlayerIndexFromPed(GetPlayerPed(9)) == 9 and NetworkGetPlayerIndexFromPed(PlayerPedId()) == 0 \
        and GetPlayerServerId(7) == 7 and GetPlayerServerId(8) == 0 and GetPlayerFromServerId(9) == 9 and GetPlayerFromServerId(8) == -1 \
        and NetworkIsPlayerActive(7) and NetworkIsPlayerActive(0) and not NetworkIsPlayerActive(8)";
    assert!(b.client_side::<bool>("sp-a", seen));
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

/// Le sol d'un lieu posé par une couche : par son nom, ou par son numéro en texte.
#[test]
fn a_walkable_ground_is_known_by_its_name() {
    let mut b = bench();
    b.host.returns(12514, [1, 0, 0, 0]);
    b.simple(
        "sp-a",
        r#"
        NavmeshActivateSwap('Minigame_Survivor')
        print(NavmeshIsSwapActive('0xC10ECB071FD8B596'))
        NavmeshDeactivateSwap('minigame_survivor')
        "#,
        "",
    );
    b.launch_client_alone();
    let calls: Vec<(u32, Vec<u64>)> = b.host.calls().into_iter().map(|a| (a.id, a.arguments)).collect();
    let ground = vec![0xC10E_CB07_1FD8_B596];
    assert_eq!(calls, [(12511, ground.clone()), (12514, ground.clone()), (12513, ground)], "le numéro vu en jeu");
    assert_eq!(b.lines(), ["[sp-a] true"]);
}

#[test]
fn a_resource_knows_that_the_pause_menu_is_open() {
    let mut b = bench();
    b.simple("sp-a", "print(IsPauseMenuActive())", "print(IsPauseMenuActive == nil)");
    b.host.menu.store(true, std::sync::atomic::Ordering::Relaxed);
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

/// Un texte du jeu changé par une ressource : rendu quand elle le dit ou s'arrête.
#[test]
fn a_text_of_the_game_changes_until_its_resource_stops() {
    let mut b = bench();
    b.simple(
        "sp-brand",
        r#"
        print(SetGameText('blip_store_gun', 'Chez Lucky'), SetGameText(0x9EDAAB12, 'Carte'), SetGameText(1, 'inconnue'))
        print(SetGameText(0x9EDAAB12, nil), SetGameText(1))
        print(pcall(SetGameText, 'blip_store_gun', {}))
        print(pcall(SetGameText))
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(l[0], "[sp-brand] true\ttrue\tfalse", "{l:?}");
    assert!(l.iter().any(|l| l.contains("a text, or nil to give back the one of the game")), "{l:?}");
    assert!(l.iter().any(|l| l.contains("the label of a text of the game is expected")), "{l:?}");
    assert_eq!(b.host.game_texts(), [("sp-brand".to_owned(), crate::hash::joaat(b"blip_store_gun"), "Chez Lucky".to_owned())]);
    b.command("stop sp-brand");
    b.rounds(2);
    assert!(b.host.game_texts().is_empty());
}

/// Les natives que la couche appelle par leur numéro portent bien ces noms.
#[test]
fn the_layer_calls_the_natives_it_names() {
    let table = crate::natives::TableNatives::builtin();
    for (id, name) in crate::natives_called_by_the_layer() {
        assert_eq!(table.find(name).map(|n| n.id), Some(id), "{name}");
    }
}
