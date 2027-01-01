//! Les fils : `CreateThread`, `Wait`, les minuteries, l'ordre de passage, les erreurs, la garde.

use std::time::Duration;

use super::Bench;
use crate::clock::Clock;

#[test]
fn thread_part_at_next_tick_and_wait_0_waits_tick() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        "print('début')\n\
         CreateThread(function()\n\
             print('fil : départ')\n\
             Wait(0)\n\
             print('fil : après Wait(0)')\n\
             Citizen.Wait(50)\n\
             print('fil : après 50 ms')\n\
         end)\n\
         print('fin du fichier')",
        "",
    );
    b.launch_client_alone();
    // Le fichier a tourné en entier, puis le premier tick a lancé le fil jusqu'à son premier Wait.
    assert_eq!(b.lines(), ["[sp-a] début", "[sp-a] fin du fichier", "[sp-a] fil : départ"]);
    b.round();
    assert_eq!(b.lines(), ["[sp-a] fil : après Wait(0)"]);
    // Rien tant que les 50 ms ne sont pas passées, quel que soit le nombre de ticks.
    b.rounds(5);
    b.advance(49);
    assert!(b.lines().is_empty());
    b.advance(1);
    assert_eq!(b.lines(), ["[sp-a] fil : après 50 ms"]);
    b.rounds(3);
    assert!(b.lines().is_empty());
}

#[test]
fn order_threads_and_resources() {
    let mut b = Bench::new();
    // Deux ressources, trois fils chacune : à chaque tick, les fils dus d'une ressource passent dans l'ordre où ils se
    // sont mis en attente, les ressources dans l'ordre de démarrage.
    let code = "for i = 1, 3 do\n\
                    CreateThread(function()\n\
                        for tour = 1, 2 do\n\
                            print(GetCurrentResourceName() .. ' fil ' .. i .. ' tour ' .. tour)\n\
                            Wait(i == 2 and 30 or 0)\n\
                        end\n\
                    end)\n\
                end";
    b.simple("sp-a", code, "");
    b.simple("sp-b", code, "");
    b.launch_client_alone();
    let expected = |round: u32, threads: &[u32]| -> Vec<String> {
        let lines = |r: &&str| -> Vec<String> {
            threads.iter().map(|f| format!("[{r}] {r} fil {f} tour {round}")).collect()
        };
        ["sp-a", "sp-b"].iter().flat_map(lines).collect()
    };
    assert_eq!(b.lines(), expected(1, &[1, 2, 3]));
    // Le fil 2 dort 30 ms : les fils 1 et 3 passent seuls.
    b.round();
    assert_eq!(b.lines(), expected(2, &[1, 3]));
    b.advance(30);
    assert_eq!(b.lines(), expected(2, &[2]));
}

#[test]
fn thread_created_during_tick_waits_next() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        "CreateThread(function()\n\
             print('parent')\n\
             CreateThread(function() print('enfant') end)\n\
             local attend = Citizen.CreateThreadNow(function() print('tout de suite') Wait(0) print('suite') end)\n\
             print('parent : fin', attend)\n\
         end)",
        "",
    );
    b.launch_client_alone();
    assert_eq!(b.lines(), ["[sp-a] parent", "[sp-a] tout de suite", "[sp-a] parent : fin\ttrue"]);
    b.round();
    assert_eq!(b.lines(), ["[sp-a] enfant", "[sp-a] suite"]);
}

#[test]
fn timers() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        "SetTimeout(100, function() print('cent') end)\n\
         local a_retirer = SetTimeout(50, function() print('jamais') end)\n\
         Citizen.SetTimeout(0, function() print('zéro') end)\n\
         print(ClearTimeout(a_retirer), ClearTimeout(a_retirer), ClearTimeout(123456))",
        "",
    );
    b.launch_client_alone();
    assert_eq!(b.lines(), ["[sp-a] true\tfalse\tfalse", "[sp-a] zéro"]);
    b.advance(99);
    assert!(b.lines().is_empty());
    b.advance(1);
    assert_eq!(b.lines(), ["[sp-a] cent"]);
}

#[test]
fn clear_timeout_in_a_mission_burst_keeps_the_first_and_last_step() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        local pending = {}
        Received, Cancelled, Applied = 0, 0, {}
        RegisterNetEvent('convoy:step', function(n)
            Received += 1
            pending[n] = SetTimeout(0, function()
                if n == 70 then
                    for i = 71, 82 do
                        if ClearTimeout(pending[i]) then Cancelled += 1 end
                        assert(not ClearTimeout(pending[i]))
                    end
                end
                table.insert(Applied, tostring(n))
            end)
        end)
        "#,
        "",
    );
    b.launch();
    // Les quatorze étapes observées ensemble au siège 0 du convoi 541.
    b.server_side::<()>("sp-a", "for n = 70, 83 do TriggerClientEvent('convoy:step', 1, n) end");
    b.round();
    assert_eq!(b.client_side::<(i64, i64)>("sp-a", "return Received, #Applied"), (14, 0));
    b.round();
    assert_eq!(b.client_side::<(i64, String)>("sp-a", "return Cancelled, table.concat(Applied, ',')"), (12, "70,83".into()));
    assert!(b.lines().is_empty());
}

#[test]
fn clear_timeout_before_a_due_thread_starts_preserves_order_and_wait() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        local first, nextThread
        first = SetTimeout(0, function()
            print('départ', ClearTimeout(first), Macca.ClearTimeout(nextThread))
            SetTimeout(0, function() print('nouvelle') end)
            Wait(0)
            print('suite')
        end)
        nextThread = CreateThread(function() print('annulée') end)
        SetTimeout(0, function() print('après', ClearTimeout(first), ClearTimeout(0)) end)
        "#,
        "",
    );
    b.simple("sp-b", "CreateThread(function() print('autre') end)", "");
    b.launch_client_alone();
    assert_eq!(b.lines(), ["[sp-a] départ\tfalse\ttrue", "[sp-a] après\tfalse\tfalse", "[sp-b] autre"]);
    b.round();
    assert_eq!(b.lines(), ["[sp-a] nouvelle", "[sp-a] suite"]);
}

#[test]
fn clear_timeout_only_affects_its_resource_and_unstarted_work() {
    let mut b = Bench::new();
    b.simple("sp-a", "", "Timer = SetTimeout(50, function() print('déjà partie') Wait(10) print('fin') end)");
    b.simple("sp-b", "", "SetTimeout(50, function() print('autre') end)");
    b.launch();
    let id = b.server_side::<i64>("sp-a", "return Timer");
    assert!(!b.server_side::<bool>("sp-b", &format!("return ClearTimeout({id})")));
    b.advance(50);
    assert_eq!(b.lines(), ["[sp-a/server] déjà partie", "[sp-b/server] autre"]);
    assert!(!b.server_side::<bool>("sp-a", "return Citizen.ClearTimeout(Timer)"));
    b.advance(10);
    assert_eq!(b.lines(), ["[sp-a/server] fin"]);
}

#[test]
fn wait_outside_thread_and_bad_arguments() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        "print(pcall(Wait, 10))\n\
         print(pcall(CreateThread, 'pas une fonction'))\n\
         print(pcall(SetTimeout, 'x', function() end))\n\
         CreateThread(function() print(pcall(Wait, 'longtemps')) end)\n\
         Wait(5)\n\
         print('jamais atteint')",
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(l.len(), 5, "{l:?}");
    assert!(l[0].contains("false") && l[0].contains("Wait called outside a thread"), "{}", l[0]);
    assert!(l[1].contains("CreateThread: a function is expected, got string"), "{}", l[1]);
    assert!(l[2].contains("SetTimeout: a duration in milliseconds"), "{}", l[2]);
    // Le fichier s'arrête sur son Wait, avec son nom et la ligne.
    assert!(l[3].starts_with("[sp-a] error in sp-a/cl.lua: sp-a/cl.lua:5: Wait called outside a thread"), "{}", l[3]);
    assert!(l[4].contains("Wait: a duration in milliseconds is expected, got string"), "{}", l[4]);
}

#[test]
fn error_stopped_ni_others_threads_ni_others_resources() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        "CreateThread(function()\n\
             Wait(0)\n\
             local t = nil\n\
             print(t.champ)\n\
         end)\n\
         CreateThread(function() while true do Wait(0) print('a vit') end end)",
        "",
    );
    b.simple("sp-b", "CreateThread(function() while true do Wait(0) print('b vit') end end)", "");
    b.launch_client_alone();
    b.lines();
    b.round();
    let l = b.lines();
    assert_eq!(l.len(), 3, "{l:?}");
    // Le message de Luau ne nomme pas la variable.
    let expected = "[sp-a] error in a thread: sp-a/cl.lua:4: attempt to index nil with 'champ'";
    assert!(l[0].starts_with(expected), "{}", l[0]);
    assert!(l[0].contains("stack traceback"), "{}", l[0]);
    assert_eq!(&l[1..], ["[sp-a] a vit", "[sp-b] b vit"]);
    b.round();
    assert_eq!(b.lines(), ["[sp-a] a vit", "[sp-b] b vit"]);
}

#[test]
fn error_syntax_leaves_load_others_files() {
    let mut b = Bench::new();
    b.resource(
        "sp-a",
        "client_scripts { 'un.lua', 'deux.lua', 'trois.lua' }",
        &[("un.lua", "Un = 1"), ("deux.lua", "local x = \nfonction cassée ("), ("trois.lua", "print('trois', Un)")],
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(l.len(), 2, "{l:?}");
    assert!(l[0].starts_with("[sp-a] error in sp-a/deux.lua: sp-a/deux.lua:2:"), "{}", l[0]);
    assert_eq!(l[1], "[sp-a] trois\t1");
}

#[test]
fn guard_cut_loop_without_wait() {
    let mut b = Bench::with_clock(Clock::real());
    b.settings.guard = Duration::from_millis(50);
    // (Sans l'alerte de budget : avec l'horloge réelle, elle s'ajouterait aux lignes attendues.)
    b.settings.client_budget = Duration::ZERO;
    b.simple(
        "sp-a",
        "CreateThread(function() while true do end end)\n\
         CreateThread(function() Wait(0) print('le suivant tourne') end)\n\
         AddEventHandler('essai', function() local n = 0 while true do n = n + 1 end end)\n\
         CreateThread(function() while true do pcall(function() while true do end end) end end)\n\
         CreateThread(function() coroutine.wrap(function() while true do end end)() print('après la coroutine') end)",
        "",
    );
    b.simple("sp-b", "CreateThread(function() print('b tourne') end)", "");
    let start = crate::clock::computed();
    b.launch_client_alone();
    let l = b.lines();
    // L'horloge réelle : sur un PC plein, la même coupure dit que c'est lui (`watch::tests` tient les deux messages).
    let cut = "[sp-a] error in a thread: sp-a/cl.lua:1: script interrupted: ";
    assert!(l[0].starts_with(cut), "{l:?}");
    // Un `pcall` ne rattrape pas la coupure : la main est retirée au fil, qui est jeté.
    assert!(l[1].starts_with("[sp-a] error in a thread: sp-a/cl.lua:4: script interrupted"), "{l:?}");
    // Une boucle dans une coroutine du script : la coroutine perd la main, le fil qui l'a lancée finit, et c'est dit.
    assert_eq!(l[2], "[sp-a] après la coroutine");
    assert!(l[3].starts_with("[sp-a] error in a thread: sp-a/cl.lua:5: script interrupted"), "{l:?}");
    assert_eq!(&l[4..], ["[sp-b] b tourne"]);
    b.round();
    assert_eq!(b.lines(), ["[sp-a] le suivant tourne"]);
    // Un gestionnaire d'événement aussi, et le jeu a repris la main après moins d'une seconde de calcul à chaque fois.
    b.orders.as_ref().unwrap().send(crate::client::Order::Event("essai".to_owned(), vec![])).unwrap();
    b.round();
    let t = b.text();
    assert!(t.contains("error in a handler for 'essai': sp-a/cl.lua:3: script interrupted"), "{t}");
    assert!(crate::clock::computed() - start < 2_000_000);
}

/// Sur un PC plein, l'heure avance sans le script : un script sain passe son échéance et finit. Une boucle sans fin est coupée quand même, et le message dit pourquoi si tard.
#[test]
fn a_busy_pc_does_not_cut_a_sound_script() {
    let mut b = Bench::with_clock(Clock::from_busy_pc());
    b.settings.guard = Duration::from_millis(50);
    b.settings.client_budget = Duration::ZERO;
    // Au serveur, `GetGameTimer` suit l'horloge de la garde.
    b.resource("sp-js", "server_script 'sv.js'", &[("sv.js", "const until = GetGameTimer() + 150; while (GetGameTimer() < until) {} console.log('fini')")]);
    b.simple("sp-lua", "", "local limit = GetGameTimer() + 150 while GetGameTimer() < limit do end print('fini')");
    b.simple("sp-sans-fin", "", "while true do end");
    b.launch();
    let l = b.lines();
    assert!(l.contains(&"[sp-js/server] fini".to_owned()) && l.contains(&"[sp-lua/server] fini".to_owned()), "{l:?}");
    assert!(l.iter().any(|l| l.contains("sp-sans-fin/sv.lua:1: script interrupted: this PC is too busy")), "{l:?}");
    assert_eq!(l.iter().filter(|l| l.contains("interrupted")).count(), 1, "{l:?}");
}

/// Sur l'horloge de la garde, le temps se compte en demandes de la garde : le même résultat sur un PC chargé.
#[test]
fn guard_cut_also_body_file() {
    let mut b = Bench::with_clock(Clock::from_guard());
    b.settings.guard = Duration::from_millis(50);
    // (Sans l'alerte de budget : le temps des boucles coupées s'ajouterait aux lignes attendues.)
    b.settings.client_budget = Duration::ZERO;
    // Le corps d'un fichier n'est pas dans un fil : la main ne peut pas lui être retirée, la garde lève une erreur.
    let un = "print('un')\n\
              while true do end";
    // Une coroutine du script, elle, perd la main : le fichier va au bout, et la coupure est dite.
    let two = "coroutine.wrap(function() while true do end end)()\n\
                print('deux')";
    // Une fonction appelée par `table.sort` ne peut pas rendre la main non plus : une erreur, qu'un `pcall` voit.
    let three = "local t = { 3, 1, 2 }\n\
                 print(pcall(table.sort, t, function() while true do end end))\n\
                 CreateThread(function() print('trois') end)";
    b.resource(
        "sp-a",
        "client_scripts { 'un.lua', 'deux.lua', 'trois.lua' }",
        &[("un.lua", un), ("deux.lua", two), ("trois.lua", three)],
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(l.len(), 7, "{l:?}");
    assert_eq!(l[0], "[sp-a] un");
    let cut = "[sp-a] error in sp-a/un.lua: sp-a/un.lua:2: script interrupted: did not yield within 50 ms";
    assert!(l[1].starts_with(cut), "{}", l[1]);
    assert_eq!(l[2], "[sp-a] deux");
    assert!(l[3].starts_with("[sp-a] error in sp-a/deux.lua: sp-a/deux.lua:1: script interrupted"), "{}", l[3]);
    assert!(l[4].starts_with("[sp-a] false") && l[4].contains("sp-a/trois.lua:2: script interrupted"), "{}", l[4]);
    assert!(l[5].starts_with("[sp-a] error in sp-a/trois.lua: sp-a/trois.lua:2: script interrupted"), "{}", l[5]);
    assert_eq!(l[6], "[sp-a] trois");
}

#[test]
fn guard_cut_export_loop_not_resource_calls() {
    let mut b = Bench::with_clock(Clock::real());
    b.settings.guard = Duration::from_millis(50);
    b.settings.client_budget = Duration::ZERO;
    b.simple("sp-lib", "exports('boucler', function() while true do end end)", "");
    // L'appelante a attendu 50 ms chez l'autre : ce temps ne compte pas pour sa propre garde, elle finit son travail
    // (assez d'instructions pour que la garde regarde l'heure).
    b.simple(
        "sp-a",
        "CreateThread(function()\n\
             print(pcall(function() return exports['sp-lib']:boucler() end))\n\
             local x = 0\n\
             for i = 1, 200000 do x = x + i end\n\
             print('sp-a continue', x)\n\
         end)",
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(l.len(), 2, "{l:?}");
    let cut = "error in export 'boucler' from sp-lib: sp-lib/cl.lua:1: script interrupted";
    assert!(l[0].starts_with("[sp-a] false") && l[0].contains(cut), "{}", l[0]);
    assert_eq!(l[1], "[sp-a] sp-a continue\t20000100000");
}

/// Une boucle sans fin qui appelle une autre ressource à chaque tour est coupée à son heure : ce que l'autre prend recule son échéance, sans remettre son compte à zéro.
#[test]
fn a_loop_of_calls_is_cut_on_time() {
    // Une horloge d'essai : un pas à chaque regard de la garde, et 300 µs à chaque appel, chez l'autre ressource. À la vraie, un PC plein arrêtait parfois le script assez longtemps pour le couper, défaut ou pas.
    // Jamais coupée, la boucle tournerait sans fin : à part, pour que l'essai échoue au lieu d'attendre.
    let (done, told) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let clock = Clock::from_guard();
        let mut b = Bench::with_clock(clock.clone());
        b.host.at_each_call(move |_| clock.advance(Duration::from_micros(300)));
        b.settings.guard = Duration::from_millis(50);
        b.settings.client_budget = Duration::ZERO;
        b.simple("sp-lib", "exports('rien', function(f) GetClockHours() if f then f() end end)", "");
        b.simple("sp-a", "CreateThread(function() while true do exports['sp-lib']:rien() end end)", "");
        // Rappelée par l'autre à chaque tour.
        b.simple("sp-b", "CreateThread(function() while true do exports['sp-lib']:rien(function() end) end end)", "");
        b.launch_client_alone();
        let _ = done.send(b.lines());
    });
    let seen = told.recv_timeout(Duration::from_secs(60)).expect("la boucle n'est jamais coupée");
    for r in ["sp-a", "sp-b"] {
        let said = format!("{r}/cl.lua:1: script interrupted: did not yield within 50 ms, ");
        let computed = seen.iter().find_map(|l| l.split_once(&said)?.1.split_once(" of them")?.0.parse::<u64>().ok());
        assert!(computed.is_some_and(|ms| (20..=100).contains(&ms)), "{r} : {seen:?}");
    }
}

#[test]
fn memory_resource_is_bounded() {
    let mut b = Bench::new();
    b.settings.memory_max = 8 << 20;
    b.simple(
        "sp-a",
        "CreateThread(function()\n\
             local t = {}\n\
             for i = 1, 100000000 do t[i] = ('x'):rep(1000) .. i end\n\
         end)\n\
         CreateThread(function() Wait(0) print('vivante') end)",
        "",
    );
    b.launch_client_alone();
    assert!(b.text().contains("not enough memory"));
    b.collect_client("sp-a");
    b.round();
    assert_eq!(b.lines(), ["[sp-a] vivante"]);
}
