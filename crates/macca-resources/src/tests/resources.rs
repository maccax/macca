//! Démarrer, arrêter, redémarrer à chaud, des deux côtés ; les dépendances ; ce qu'une ressource sait des autres.

use super::Bench;

/// Un témoin qui écrit chaque événement du cycle de vie qu'il voit.
const MONITOR: &str = r#"
for _, nom in ipairs({ 'onResourceStarting', 'onResourceStart', 'onResourceStop', 'onClientResourceStart',
    'onClientResourceStop', 'onServerResourceStart', 'onServerResourceStop' }) do
    AddEventHandler(nom, function(ressource) print(nom, ressource) end)
end
"#;

#[test]
fn sides_two_lifecycle() {
    let mut b = Bench::new();
    b.simple("sp-temoin", MONITOR, MONITOR);
    b.simple("sp-a", "print('a chargée côté client')", "print('a chargée côté serveur')");
    b.launch();
    assert_eq!(
        b.lines(),
        [
            // Le serveur démarre tout ce que resources.cfg demande, avant que le joueur n'arrive.
            "[sp-temoin/server] onResourceStart\tsp-temoin",
            "[sp-temoin/server] onServerResourceStart\tsp-temoin",
            "[sp-temoin/server] onResourceStarting\tsp-a",
            "[sp-a/server] a chargée côté serveur",
            "[sp-temoin/server] onResourceStart\tsp-a",
            "[sp-temoin/server] onServerResourceStart\tsp-a",
            // Puis le client, admis, démarre les mêmes dans le même ordre.
            "[sp-temoin] onResourceStart\tsp-temoin",
            "[sp-temoin] onClientResourceStart\tsp-temoin",
            "[sp-temoin] onResourceStarting\tsp-a",
            "[sp-a] a chargée côté client",
            "[sp-temoin] onResourceStart\tsp-a",
            "[sp-temoin] onClientResourceStart\tsp-a",
        ]
    );
    // Un redémarrage demandé au serveur : il fait le sien, et le client suit.
    b.server_command("restart sp-a");
    b.rounds(2);
    assert_eq!(
        b.lines(),
        [
            "[sp-temoin/server] onResourceStop\tsp-a",
            "[sp-temoin/server] onServerResourceStop\tsp-a",
            "[sp-temoin/server] onResourceStarting\tsp-a",
            "[sp-a/server] a chargée côté serveur",
            "[sp-temoin/server] onResourceStart\tsp-a",
            "[sp-temoin/server] onServerResourceStart\tsp-a",
            "[sp-temoin] onResourceStop\tsp-a",
            "[sp-temoin] onClientResourceStop\tsp-a",
            "[sp-temoin] onResourceStarting\tsp-a",
            "[sp-a] a chargée côté client",
            "[sp-temoin] onResourceStart\tsp-a",
            "[sp-temoin] onClientResourceStart\tsp-a",
        ]
    );
    // La console du client : « stop » part au serveur, qui arrête des deux côtés.
    b.command("stop sp-a");
    b.rounds(3);
    assert!(!b.runs_side_server("sp-a") && !b.runs_side_client("sp-a"));
    b.lines();
    b.server_command("stop sp-a");
    b.server_command("start inconnue");
    b.server_command("start");
    let l = b.lines();
    assert!(l[0].contains("sp-a is not running"), "{l:?}");
    assert!(l[1].contains("inconnue: resource not found"), "{l:?}");
    assert!(l[2].contains("start: expected a resource name"), "{l:?}");
    b.server_command("ensure sp-a");
    b.server_command("start sp-a");
    b.rounds(2);
    assert!(b.runs_side_server("sp-a") && b.runs_side_client("sp-a"));
    assert!(b.text().contains("sp-a is already running"));
}

#[test]
fn resource_sees_its_own_startup_and_its_stop() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        AddEventHandler('onClientResourceStart', function(r)
            if r == GetCurrentResourceName() then print('prête') end
        end)
        AddEventHandler('onResourceStop', function(r)
            if r ~= GetCurrentResourceName() then return end
            print('je range')
            Wait(0)
            print('jamais : la ressource est arrêtée')
        end)
        CreateThread(function() while true do Wait(0) print('tourne') end end)
        "#,
        "",
    );
    b.launch_client_alone();
    assert_eq!(b.lines(), ["[sp-a] prête"]);
    b.round();
    assert_eq!(b.lines(), ["[sp-a] tourne"]);
    b.command("stop sp-a");
    b.round();
    assert_eq!(b.lines(), ["[sp-a] je range"]);
    b.rounds(3);
    assert!(b.lines().is_empty());
}

#[test]
fn startup_can_be_cancelled() {
    let mut b = Bench::new();
    b.simple(
        "sp-garde",
        "",
        "AddEventHandler('onResourceStarting', function(r) if r == 'sp-interdite' then CancelEvent() end end)",
    );
    b.simple("sp-interdite", "print('ne doit pas tourner')", "print('ne doit pas tourner')");
    b.launch();
    let t = b.text();
    assert!(t.contains("sp-interdite: startup canceled by a resource (onResourceStarting)"), "{t}");
    assert!(!t.contains("ne doit pas tourner"));
    assert!(!b.runs_side_server("sp-interdite") && !b.runs_side_client("sp-interdite"));
}

#[test]
fn dependencies_start_before_and_stop_after() {
    let mut b = Bench::new();
    for (name, manifest) in [("sp-a", ""), ("sp-b", "dependency 'sp-a'\n"), ("sp-c", "dependencies { 'sp-b' }\n")] {
        let manifest = format!("{manifest}server_script 'sv.lua'\nclient_script 'cl.lua'");
        b.resource(name, &manifest, &[("sv.lua", "print('démarre')"), ("cl.lua", "print('démarre')")]);
    }
    b.resource("sp-d", "dependency 'absente'\nserver_script 'sv.lua'", &[("sv.lua", "print('démarre')")]);
    b.write("resources.cfg", "ensure sp-c\nensure sp-d\n");
    b.launch();
    let l = b.lines();
    assert!(l[0].contains("absente: resource not found"), "{l:?}");
    assert!(l[1].contains("sp-d did not start: its dependency absente could not start"), "{l:?}");
    assert_eq!(
        &l[2..],
        [
            "[sp-a/server] démarre",
            "[sp-b/server] démarre",
            "[sp-c/server] démarre",
            "[sp-a] démarre",
            "[sp-b] démarre",
            "[sp-c] démarre",
        ]
    );
    // Arrêter la base arrête d'abord ce qui en dépend, la plus lointaine en premier.
    b.server_command("stop sp-a");
    b.rounds(2);
    assert_eq!(b.lines(), ["sp-c is stopping because it depends on sp-a", "sp-b is stopping because it depends on sp-a"]);
    assert!(!b.runs_side_server("sp-b") && !b.runs_side_client("sp-c") && !b.runs_side_client("sp-a"));
    // Démarrer la plus lointaine ramène toute la chaîne ; redémarrer la base redémarre ce qui en dépend.
    b.server_command("start sp-c");
    b.rounds(2);
    assert_eq!(b.lines().len(), 6);
    b.server_command("restart sp-a");
    b.rounds(2);
    let l = b.lines();
    assert_eq!(l.len(), 8, "{l:?}");
    assert_eq!(&l[2..5], ["[sp-a/server] démarre", "[sp-b/server] démarre", "[sp-c/server] démarre"]);
    assert!(b.runs_side_client("sp-a") && b.runs_side_client("sp-b") && b.runs_side_client("sp-c"));
}

#[test]
fn resource_restarted_or_stopped_it_same() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        Generation = (Generation or 0) + 1
        print('chargée')
        RegisterCommand('moi', function(_, args)
            ExecuteCommand(args[1] .. ' ' .. GetCurrentResourceName())
            print('la commande finit quand même')
            Wait(0)
            print('jamais')
        end)
        "#,
        "",
    );
    b.launch_client_alone();
    b.command("moi restart");
    b.round();
    assert_eq!(b.lines(), ["[sp-a] chargée", "[sp-a] chargée", "[sp-a] la commande finit quand même"]);
    // L'état Lua est neuf : rien ne reste de l'ancien.
    assert_eq!(b.client_side::<i64>("sp-a", "return Generation"), 1);
    b.command("moi stop");
    b.rounds(3);
    assert_eq!(b.lines(), ["[sp-a] la commande finit quand même"]);
    assert!(!b.runs_side_client("sp-a"));
    // Sa commande est partie avec elle.
    b.command("moi stop");
    b.round();
    assert!(b.text().contains("unknown command: moi"));
}

#[test]
fn refresh_sees_new_resource_and_restart_rereads_files() {
    let mut b = Bench::new();
    b.simple("sp-a", "print('version 1')", "print('version 1')");
    b.launch();
    b.lines();
    // Le fichier change sur le disque : un redémarrage suffit.
    b.write("sp-a/cl.lua", "print('version 2')");
    b.write("sp-a/sv.lua", "print('version 2')");
    b.command("restart sp-a");
    b.rounds(3);
    assert_eq!(b.lines(), ["[sp-a/server] version 2", "[sp-a] version 2"]);
    // Une ressource écrite après le lancement : inconnue jusqu'à « refresh ».
    b.write("sp-nouvelle/fxmanifest.lua", "fx_version 'cerulean'\nclient_script 'cl.lua'\n");
    b.write("sp-nouvelle/cl.lua", "print('nouvelle')");
    b.server_command("start sp-nouvelle");
    assert!(b.text().contains("sp-nouvelle: resource not found"));
    b.server_command("refresh");
    b.server_command("start sp-nouvelle");
    b.rounds(2);
    let l = b.lines();
    assert!(l[0].starts_with("refresh: 2 resource(s)"), "{l:?}");
    assert_eq!(l[1], "[sp-nouvelle] nouvelle");
}

#[test]
fn this_resource_knows_others() {
    let mut b = Bench::new();
    b.settings.off = vec!["sp-eteinte".to_owned()];
    b.resource(
        "sp-a",
        "version '1.2.3'\ndescription 'Essai'\nmon_reglage 'un'\nmon_reglage 'deux'\nclient_script 'cl.lua'",
        &[(
            "cl.lua",
            r#"
            print(GetResourceState('sp-a'), GetResourceState('sp-eteinte'), GetResourceState('absente'))
            print(GetNumResources(), GetResourceByFindIndex(0), GetResourceByFindIndex(1), GetResourceByFindIndex(2))
            print(GetResourceMetadata('sp-a', 'version', 0), GetNumResourceMetadata('sp-a', 'mon_reglage'),
                GetResourceMetadata('sp-a', 'mon_reglage', 1), GetResourceMetadata('sp-a', 'mon_reglage', 2),
                GetResourceMetadata('absente', 'version', 0))
            print(GetResourcePath('sp-a') ~= nil, GetResourcePath('absente'), GetInvokingResource())
            AddEventHandler('onClientResourceStart', function(r) print(r, GetResourceState(r)) end)
            "#,
        )],
    );
    b.simple("sp-eteinte", "print('ne doit pas tourner')", "print('ne doit pas tourner')");
    b.launch();
    assert_eq!(
        b.lines(),
        [
            "[sp-a] starting\tstopped\tmissing",
            "[sp-a] 2\tsp-a\tsp-eteinte\tnil",
            "[sp-a] 1.2.3\t2\tdeux\tnil\tnil",
            "[sp-a] true\tnil\tnil",
            "[sp-a] sp-a\tstarted",
        ]
    );
}

#[test]
fn shared_scripts_and_file_other_resource() {
    let mut b = Bench::new();
    let shared = "Lib = { nom = 'lib', cote = IsDuplicityVersion() and 'serveur' or 'client' }";
    b.resource("sp-lib", "", &[("partage.lua", shared)]);
    b.resource(
        "sp-a",
        "shared_scripts { '@sp-lib/partage.lua', 'bootstrap/sh_main.lua' }\n\
         client_scripts { 'bootstrap/cl_main.lua', 'modules/**/cl_*.lua' }\n\
         server_scripts { 'bootstrap/sv_main.lua', 'modules/**/sv_*.lua' }\n\
         data_scripts { 'modules/**/dt_*.lua' }",
        &[
            ("bootstrap/sh_main.lua", "Config = { Salut = 'bonjour' }"),
            ("bootstrap/cl_main.lua", "print(Config.Salut, Lib.nom, Lib.cote)"),
            ("bootstrap/sv_main.lua", "print(Config.Salut, Lib.nom, Lib.cote)"),
            ("modules/un/cl_un.lua", "print('module client')"),
            ("modules/un/sv_un.lua", "print('module serveur')"),
            ("modules/un/dt_un.lua", "error('un script de données ne tourne pas ici')"),
        ],
    );
    b.write("resources.cfg", "ensure sp-a\n");
    b.launch();
    assert_eq!(
        b.lines(),
        [
            "[sp-a/server] bonjour\tlib\tserveur",
            "[sp-a/server] module serveur",
            "[sp-a] bonjour\tlib\tclient",
            "[sp-a] module client",
        ]
    );
}

/// Au premier battement, tout de suite quand une ressource ou une commande arrive ou part, sinon au plus toutes les
/// 500 ms.
#[test]
fn snapshot_server_published_when_it_change() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        "",
        "RegisterCommand('sv_plus', function() CreateThread(function() Wait(3600000) end) end)",
    );
    b.launch();
    let read = |b: &Bench| {
        let r = b.server_snapshot.lock().unwrap();
        (r.lines.iter().map(|l| (l.resource.clone(), l.threads)).collect::<Vec<_>>(), r.commands.clone())
    };
    assert_eq!(read(&b), (vec![("sp-a".to_owned(), 0)], vec!["sv_plus".to_owned()]));
    // Un fil de plus : le relevé publié garde l'ancien compte jusqu'à 500 ms plus tard.
    b.server_command("sv_plus");
    b.rounds(3);
    assert_eq!(read(&b).0, [("sp-a".to_owned(), 0)]);
    b.advance(499);
    assert_eq!(read(&b).0, [("sp-a".to_owned(), 0)]);
    b.advance(1);
    assert_eq!(read(&b).0, [("sp-a".to_owned(), 1)]);
    // Une ressource qui s'arrête, qui démarre : tout de suite, avec ses commandes.
    b.server_command("stop sp-a");
    b.round();
    assert_eq!(read(&b), (Vec::new(), Vec::new()));
    b.server_command("start sp-a");
    b.round();
    assert_eq!(read(&b), (vec![("sp-a".to_owned(), 0)], vec!["sv_plus".to_owned()]));
}

/// Un fichier se charge en bytecode et s'exécute aussitôt ; son code natif arrive aux ticks suivants, un fichier par tick,
/// et ses fonctions déjà créées marchent avant comme après.
#[test]
fn files_run_before_and_after_their_native_code() {
    let mut b = Bench::new();
    let code = "local function fib(n) if n < 2 then return n end return fib(n - 1) + fib(n - 2) end\n\
                function Fib(n) return fib(n) end\nprint(Fib(15))";
    b.resource("sp-calc", "client_scripts { 'a.lua', 'b.lua' }\n", &[("a.lua", code), ("b.lua", "print('b')")]);
    b.launch_client_alone();
    assert!(b.lines().iter().any(|l| l == "[sp-calc] 610"));
    assert_eq!(b.client_side::<i64>("sp-calc", "return Fib(20)"), 6765);
    b.rounds(5);
    assert_eq!(b.client_side::<i64>("sp-calc", "return Fib(20)"), 6765);
}

/// Le serveur démarre et arrête une ressource depuis un script ; elle peut s'arrêter elle-même.
#[test]
fn a_script_starts_and_stops_a_resource() {
    let mut b = Bench::new();
    b.simple("sp-a", "", "print(StopResource('sp-b'), GetResourceState('sp-b')) print(StopResource('sp-b')) print(StartResource('sp-b'), StartResource('sp-b'), GetResourceState('sp-b')) print(StartResource('sp-inconnue'))");
    b.simple("sp-b", "", "RegisterCommand('fini', function() print(StopResource(GetCurrentResourceName())) print('jamais') end, false)");
    b.launch();
    b.round();
    b.lines();
    b.server_command("restart sp-a");
    b.round();
    let lines = b.lines();
    let said: Vec<_> = lines.iter().filter(|l| l.starts_with("[sp-a/server]")).collect();
    assert_eq!(said, ["[sp-a/server] true\tstopped", "[sp-a/server] false", "[sp-a/server] true\ttrue\tstarted", "[sp-a/server] false"], "{lines:?}");
    b.server_command("fini");
    b.round();
    assert!(!b.lines().iter().any(|l| l.contains("error")));
}
