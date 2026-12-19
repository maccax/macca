//! Les événements locaux : remise immédiate à toutes les ressources, valeurs copiées, `source`, annulation, erreurs,
//! fonctions passées d'une ressource à l'autre.

use super::Bench;
use crate::client::Order;
use crate::value::ScriptValue;

#[test]
fn restored_sequence_copies_all_resource_values() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        AddEventHandler('sp:essai', function(texte, entier, reel, t, rien, vrai)
            print('a', #texte, entier, math.type(entier), reel, math.type(reel), t.liste[2], t.sous.x, rien, vrai,
                source == '')
            t.liste[2] = 'changé chez a'
        end)
        "#,
        "",
    );
    b.simple(
        "sp-b",
        r#"
        local donnees = { liste = { 1, 'deux', 3 }, sous = { x = 'y' } }
        AddEventHandler('sp:essai', function(_, _, _, t) print('b', t.liste[2], t == donnees) end)
        CreateThread(function()
            TriggerEvent('sp:essai', 'texte\0binaire', 7, 7.0, donnees, nil, true)
            print('après', donnees.liste[2], source)
        end)
        "#,
        "",
    );
    b.launch_client_alone();
    assert_eq!(
        b.lines(),
        [
            // Luau n'a qu'un genre de nombre : 7.0 est l'entier 7.
            "[sp-a] a\t13\t7\tinteger\t7\tinteger\tdeux\ty\tnil\ttrue\ttrue",
            "[sp-b] b\tdeux\tfalse",
            "[sp-b] après\tdeux\tnil",
        ]
    );
}

#[test]
fn remove_handler_and_cancel_event() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        local un = AddEventHandler('e', function() print('un') end)
        AddEventHandler('e', function() print('deux') CancelEvent() end)
        print(type(un), un.name, math.type(un.key))
        CreateThread(function()
            TriggerEvent('e')
            print(WasEventCanceled())
            RemoveEventHandler(un)
            TriggerEvent('e')
            TriggerEvent('personne')
            print(WasEventCanceled())
            print(pcall(RemoveEventHandler, 'pas ça'))
            print(pcall(AddEventHandler, 12, print))
            print(pcall(AddEventHandler, 'e', 'pas une fonction'))
        end)
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(
        &l[..6],
        ["[sp-a] table\te\tinteger", "[sp-a] un", "[sp-a] deux", "[sp-a] true", "[sp-a] deux", "[sp-a] false"]
    );
    assert!(l[6].contains("false") && l[6].contains("the handle returned by AddEventHandler"), "{}", l[6]);
    assert!(l[7].contains("a string is expected, got number"), "{}", l[7]);
    assert!(l[8].contains("AddEventHandler: a function is expected, got string"), "{}", l[8]);
}

#[test]
fn table_calls_is_handler() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        local objet = setmetatable({}, { __call = function(_, a) print('appelée', a) end })
        AddEventHandler('e', objet)
        TriggerEvent('e', 5)
        "#,
        "",
    );
    b.launch_client_alone();
    assert_eq!(b.lines(), ["[sp-a] appelée\t5"]);
}

#[test]
fn error_in_handler_leaves_pass_others() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        AddEventHandler('e', function() error('cassé exprès') end)
        AddEventHandler('e', function() print('le second passe') end)
        TriggerEvent('e')
        print('et le fichier continue')
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(l.len(), 3, "{l:?}");
    assert!(l[0].starts_with("[sp-a] error in a handler for 'e': sp-a/cl.lua:2: cassé exprès"), "{}", l[0]);
    assert_eq!(&l[1..], ["[sp-a] le second passe", "[sp-a] et le fichier continue"]);
}

#[test]
fn handler_can_wait_and_source_stays_valid() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        AddEventHandler('e', function(n)
            print('avant', n, source == '')
            Wait(20)
            print('après', n, source)
        end)
        TriggerEvent('e', 1)
        TriggerEvent('e', 2)
        print('déclenchés', source)
        "#,
        "",
    );
    b.launch_client_alone();
    assert_eq!(b.lines(), ["[sp-a] avant\t1\ttrue", "[sp-a] avant\t2\ttrue", "[sp-a] déclenchés\tnil"]);
    b.advance(20);
    assert_eq!(b.lines(), ["[sp-a] après\t1\tnil", "[sp-a] après\t2\tnil"]);
}

#[test]
fn events_nested_and_loop_without_end() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        Profondeur = 0
        AddEventHandler('descendre', function(n)
            if n > 0 then TriggerEvent('descendre', n - 1) end
            print('remonte', n)
        end)
        AddEventHandler('boucle', function() Profondeur = Profondeur + 1 TriggerEvent('boucle') end)
        TriggerEvent('descendre', 2)
        TriggerEvent('boucle')
        print('toujours là', Profondeur)
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(&l[..3], ["[sp-a] remonte\t0", "[sp-a] remonte\t1", "[sp-a] remonte\t2"]);
    assert!(l[3].contains("event 'boucle' dropped: more than 24 nested calls"), "{}", l[3]);
    assert_eq!(l[4], "[sp-a] toujours là\t24");
}

#[test]
fn function_passed_at_other_resource_calls_at_it() {
    let mut b = Bench::new();
    // La façon d'ESX : une ressource donne son objet (une table de fonctions) par une fonction de rappel.
    b.simple(
        "sp-lib",
        r#"
        local compteur = 0
        AddEventHandler('lib:obtenir', function(rappel)
            print(type(rappel), rawget(rappel, '__macca_functionReference') ~= nil, pcall(function() return rappel.x end))
            rappel({
                nom = 'lib',
                doubler = function(n) compteur = compteur + 1 return n * 2, 'fois ' .. compteur end,
                qui = function() return GetCurrentResourceName(), GetInvokingResource() end,
                casser = function() error('cassé chez lib') end,
            })
        end)
        "#,
        "",
    );
    b.simple(
        "sp-b",
        r#"
        TriggerEvent('lib:obtenir', function(objet) Lib = objet end)
        print(Lib.nom, type(Lib.doubler), Lib.doubler(21))
        print(Lib.doubler(4))
        print(Lib.qui())
        print(pcall(Lib.casser))
        print(GetInvokingResource())
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert!(l[0].starts_with("[sp-lib] table\ttrue\tfalse\t") && l[0].contains("cannot index"), "{}", l[0]);
    assert_eq!(&l[1..4], ["[sp-b] lib\ttable\t42\tfois 1", "[sp-b] 8\tfois 2", "[sp-b] sp-lib\tsp-b"]);
    assert!(l[4].starts_with("[sp-b] false\t") && l[4].contains("sp-lib/cl.lua:9: cassé chez lib"), "{}", l[4]);
    assert_eq!(l[5], "[sp-b] nil");
    // Le registre garde les quatre fonctions de l'objet tant que sp-b le tient ; la fonction de rappel, elle, n'est
    // plus tenue que par la variable locale du gestionnaire de sp-lib, que son ramasse-miettes lâche.
    let engine = b.client.as_ref().unwrap().engine().clone();
    b.collect_client("sp-lib");
    b.round();
    assert_eq!(engine.references_count(), 3);
    b.client_side::<()>("sp-b", "Lib.qui = nil");
    b.collect_client("sp-b");
    b.round();
    assert_eq!(engine.references_count(), 2);
    // La ressource qui a donné les fonctions s'arrête : les appeler est une erreur claire, pas un plantage.
    engine.stop("sp-lib");
    let (ok, message): (bool, String) = b.client_side("sp-b", "return pcall(Lib.doubler, 1)");
    assert!(!ok && message.contains("this function no longer exists"), "{message}");
    assert_eq!(engine.references_count(), 0);
}

#[test]
fn this_copy_not_is_error_at_right_place() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        AddEventHandler('e', function() end)
        local boucle = {}
        boucle.moi = boucle
        print(pcall(TriggerEvent, 'e', boucle))
        print(pcall(TriggerEvent, 'e', coroutine.create(function() end)))
        print(pcall(TriggerEvent))
        TriggerEvent('e', boucle)
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert!(l[0].contains("table too deep"), "{}", l[0]);
    assert!(l[1].contains("cannot copy a value of type thread"), "{}", l[1]);
    assert!(l[2].contains("argument 1 (event name): a string is expected, got nil"), "{}", l[2]);
    // Sans pcall : l'erreur désigne la ligne du script qui a appelé TriggerEvent.
    assert!(l[3].starts_with("[sp-a] error in sp-a/cl.lua: sp-a/cl.lua:8: table too deep"), "{}", l[3]);
}

#[test]
fn host_triggers_event_side_client() {
    let mut b = Bench::new();
    b.simple("sp-a", "AddEventHandler('macca:monde', function(nom, pos) print(nom, pos.x, source == '') end)", "");
    b.launch_client_alone();
    let pos = ScriptValue::Table(vec![("x".into(), 1.5.into())]);
    b.orders.as_ref().unwrap().send(Order::Event("macca:monde".to_owned(), vec!["prêt".into(), pos])).unwrap();
    assert!(b.lines().is_empty());
    b.round();
    assert_eq!(b.lines(), ["[sp-a] prêt\t1.5\ttrue"]);
}

/// Les événements du jeu : rien ne se lit sans écouteur, chacun reçoit les siens, et l'arrêt du dernier éteint la lecture.
#[test]
fn game_events_reach_only_those_who_listen() {
    let mut b = Bench::new();
    b.simple("sp-none", "print('rien')", "");
    b.simple(
        "sp-seat",
        r#"
        AddEventHandler('EVENT_PED_ENTERED_TRANSPORT', function(data)
            print(data.transport, data.ped, data.seatIndex, data.transport == data.ped, source == '')
        end)
        "#,
        "",
    );
    b.simple(
        "sp-all",
        r#"
        AddEventHandler('gameEventTriggered', function(name, data)
            print(name, data.damage, data.source, data.victimPosition, data.ped)
        end)
        "#,
        "",
    );
    b.launch_client_alone();
    b.round();
    assert_eq!(b.lines(), ["[sp-none] rien"]);
    assert!(b.host.listened().len() > 400, "gameEventTriggered les demande tous");

    let mut entered = vec![0u8; 36];
    entered[0] = 7; // la voiture
    entered[16] = 9; // le personnage
    entered[32..].copy_from_slice(&(-1i32).to_le_bytes());
    b.host.game_event("EVENT_PED_ENTERED_TRANSPORT", &entered);
    let mut damaged = vec![0u8; 128];
    damaged[0] = 9;
    damaged[44..48].copy_from_slice(&12.5f32.to_le_bytes());
    for (i, v) in [1.0f32, 2.0, 3.0].into_iter().enumerate() {
        damaged[64 + 4 * i..68 + 4 * i].copy_from_slice(&v.to_le_bytes());
    }
    b.host.game_event("EVENT_ENTITY_DAMAGED", &damaged);
    // Illisible (une entité disparue) : l'événement arrive, sans ses données.
    b.host.game_event("EVENT_PED_CREATED", &[]);
    b.host.game_event("EVENT_NOBODY_KNOWS", &[1, 2, 3, 4]);
    b.round();
    assert_eq!(
        b.lines(),
        [
            "[sp-seat] 1\t2\t-1\tfalse\ttrue",
            "[sp-all] EVENT_PED_ENTERED_TRANSPORT\tnil\tnil\tnil\t2",
            "[sp-all] EVENT_ENTITY_DAMAGED\t12.5\t0\tvector3(1.0, 2.0, 3.0)\tnil",
            "[sp-all] EVENT_PED_CREATED\tnil\tnil\tnil\tnil",
        ]
    );

    b.command("stop sp-all");
    b.rounds(2);
    assert_eq!(b.host.listened(), [[0x9CC3_EB89, 36]], "ne reste que celui de sp-seat");
    b.command("stop sp-seat");
    b.rounds(2);
    assert!(b.host.listened().is_empty());
}
