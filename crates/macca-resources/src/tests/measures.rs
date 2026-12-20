//! Le temps compté par ressource, la couche assemblée avec son vrai fil de serveur, et les mesures du tick, ignorées
//! par défaut (PC calme, jeu fermé) : `cargo test --release --offline -p macca-resources measure -- --ignored
//! --nocapture --test-threads=1`.

use std::sync::Arc;
use std::time::{Duration, Instant};

use super::{BASE, Bench};
use crate::layer::Layer;
use crate::clock::Clock;
use crate::host::FakeHost;
use crate::settings::Settings;
use crate::output::Output;

#[test]
fn time_is_counted_per_resource_and_budget_watched() {
    let mut b = Bench::new();
    // Chaque appel de native « coûte » 300 µs : le faux hôte avance l'horloge de l'essai.
    let clock = b.clock.clone();
    b.host.at_each_call(move |_| clock.advance(Duration::from_micros(300)));
    b.simple(
        "sp-lente",
        "CreateThread(function() while true do Wait(0) GetClockHours() end end)\n\
         RegisterCommand('pic', function() for _ = 1, 10 do GetClockHours() end end)",
        "",
    );
    b.simple("sp-lib", "exports('travailler', function() GetClockHours() GetClockHours() end)", "");
    b.simple(
        "sp-appelante",
        "CreateThread(function() while true do Wait(0) exports['sp-lib']:travailler() GetClockHours() end end)",
        "",
    );
    b.simple("sp-calme", "AddEventHandler('jamais', function() end)", "");
    b.launch_client_alone();
    b.rounds(10);
    let engine = b.client.as_ref().unwrap().engine().clone();
    let snapshot = engine.snapshot();
    let line = |name: &str| snapshot.iter().find(|l| l.resource == name).unwrap().clone();
    // Dix ticks de travail sur onze : la moyenne est juste sous le coût d'un tick.
    assert_eq!(line("sp-lente").max_us, 300);
    assert!((250.0..=300.0).contains(&line("sp-lente").us_mean), "{}", line("sp-lente").us_mean);
    // Le temps passé dans un export est compté à la ressource qui l'offre, pas à celle qui l'appelle.
    assert_eq!((line("sp-lib").max_us, line("sp-appelante").max_us), (600, 300));
    assert_eq!((line("sp-calme").max_us, line("sp-calme").us_mean, line("sp-calme").handlers), (0, 0.0, 1));
    assert_eq!((line("sp-lente").threads, line("sp-lente").server), (1, false));
    assert!(line("sp-lente").memory > 10_000 && line("sp-lente").total_us == 3000);
    assert!(b.lines().is_empty());
    // Un tick au-delà du budget (2 ms) : une alerte ; les suivantes sont comptées, pas répétées.
    b.command("pic");
    b.round();
    let l = b.lines();
    assert_eq!(l.len(), 1, "{l:?}");
    assert!(l[0].contains("[sp-lente] took 3.30 ms in one tick (budget: 2.00 ms)"), "{}", l[0]);
    for _ in 0..3 {
        b.command("pic");
        b.round();
    }
    assert!(b.lines().is_empty());
    b.advance(5000);
    b.command("pic");
    b.round();
    assert!(b.text().contains("3 more overruns since the last warning"));
    // Le tableau de la commande resmon.
    let array = crate::resmon::array(&engine.snapshot());
    assert_eq!(array.len(), 5);
    assert!(array[0].starts_with("resource") && array[4].starts_with("sp-lib"), "{array:#?}");
}

/// Tourne les ticks du client jusqu'à ce que `finished` soit vrai (cinq secondes au plus).
fn until_a(layer: &Layer, mut finished: impl FnMut() -> bool) {
    let start = Instant::now();
    while !finished() {
        assert!(start.elapsed() < Duration::from_secs(5), "rien en cinq secondes");
        layer.tick_client();
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn test_folder() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let write = |path: &str, text: &str| crate::manifest::tests::write(d.path(), path, text);
    write("resources.cfg", "setr sp:salut bonjour\nensure [essais]\n");
    write("[essais]/sp-a/fxmanifest.lua", &format!("{BASE}client_script 'cl.lua'\nserver_script 'sv.lua'\n"));
    write(
        "[essais]/sp-a/cl.lua",
        "RegisterNetEvent('sp-a:client:reponse', function(texte) print('réponse', texte, EssaiEnPlus ~= nil) end)\n\
         AddEventHandler('hote:essai', function(n) print('de hôte', n) end)\n\
         AddEventHandler('onResourceStop', function(r) print('arrêt', r) end)\n\
         RegisterCommand('cl', function() print('commande du client') end)\n\
         CreateThread(function() TriggerServerEvent('sp-a:server:question') end)",
    );
    write(
        "[essais]/sp-a/sv.lua",
        "RegisterNetEvent('sp-a:server:question', function()\n\
             local joueur = source\n\
             Wait(30)\n\
             TriggerClientEvent('sp-a:client:reponse', joueur, GetConvar('sp:salut', '?'))\n\
         end)\n\
         RegisterCommand('sv', function(source) print('commande du serveur', source) end)",
    );
    // Une table de natives posée à côté des ressources complète celle du programme, sans recompiler.
    write("natives/essais.tsv", "EssaiEnPlus\t0x123\t-\tentier\tguess\nligne fausse\n");
    d
}

#[test]
fn layer_assembled_with_its_thread_server() {
    let d = test_folder();
    let (output, written) = Output::memory();
    let read = || std::mem::take(&mut *written.lock().unwrap()).join("\n");
    let layer = Layer::assembler(Settings::for_data(d.path()), Arc::new(FakeHost::new()), output, Clock::real());
    assert!(read().contains("native table: ") && layer.resmon().is_empty());
    // Le client naît au premier tick, se présente, démarre ce que le serveur lui dit, et l'échange a lieu : la
    // question part, le serveur attend 30 ms sur son fil, la réponse revient.
    let mut all = String::new();
    until_a(&layer, || {
        all.push_str(&read());
        all.contains("[sp-a] réponse\tbonjour\ttrue")
    });
    // Les commandes : celle du client, celle du serveur (passée par le client), un redémarrage, un événement de l'hôte.
    layer.command("cl");
    layer.command("sv");
    layer.command("restart sp-a");
    layer.client_event("hote:essai", vec![7.into()]);
    let mut all = String::new();
    until_a(&layer, || {
        all.push('\n');
        all.push_str(&read());
        all.contains("commande du client")
            && all.contains("commande du serveur\t1")
            && all.contains("de hôte\t7")
            && all.contains("[sp-a] arrêt\tsp-a")
            && all.matches("réponse\tbonjour").count() == 1
    });
    // Le relevé publié des deux côtés, et les commandes de la console qui le lisent.
    until_a(&layer, || layer.resmon().len() == 2);
    layer.command("resmon");
    layer.command("resources");
    layer.command("help");
    let t = read();
    assert!(t.contains("client (avg / max ms)") && t.contains("sp-a: client (") && t.contains("server ("), "{t}");
    assert!(t.contains("restart <resource>") && t.contains("(client): cl") && t.contains("(server): sv"), "{t}");
    // Le tick appelé d'un autre fil : le client le suit sans rien dire, comme les scripts du jeu qui changent de fil.
    std::thread::scope(|s| {
        s.spawn(|| {
            layer.command("cl");
            layer.tick_client();
            layer.tick_client();
        });
    });
    let t = read();
    assert!(!t.contains("autre fil") && t.contains("commande du client"), "{t}");
    // La fin : les ressources du client s'arrêtent, le fil du serveur aussi.
    layer.stop();
    assert!(read().contains("[sp-a] arrêt\tsp-a"));
    layer.tick_client();
    layer.command("cl");
    assert!(read().is_empty());
}

#[test]
fn layer_without_side_server() {
    let d = test_folder();
    let (output, written) = Output::memory();
    let read = || std::mem::take(&mut *written.lock().unwrap()).join("\n");
    let mut settings = Settings::for_data(d.path());
    settings.server = false;
    let layer = Layer::assembler(settings, Arc::new(FakeHost::new()), output, Clock::real());
    layer.tick_client();
    layer.tick_client();
    // Le client démarre lui-même ce que resources.cfg demande ; ce qu'il envoie au serveur est perdu, et c'est dit.
    assert!(read().contains("event 'sp-a:server:question' dropped"));
    layer.command("cl");
    layer.command("restart sp-a");
    layer.command("sv");
    layer.tick_client();
    let t = read();
    assert!(t.contains("commande du client") && t.contains("[sp-a] arrêt\tsp-a"), "{t}");
    assert!(t.contains("unknown command: sv"), "{t}");
    // `start_none` : rien ne démarre.
    let mut settings = Settings::for_data(d.path());
    settings.start_none = true;
    let (output, written) = Output::memory();
    let off = Layer::assembler(settings, Arc::new(FakeHost::new()), output, Clock::real());
    until_a(&off, || !off.resmon().iter().any(|l| l.resource == "sp-a"));
    for _ in 0..20 {
        off.tick_client();
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(off.resmon().is_empty());
    assert!(!written.lock().unwrap().iter().any(|l| l.contains("réponse")));
}

/// Dix ressources allumées des deux côtés, chacune avec ce qu'une vraie ressource pose : un fil, des gestionnaires,
/// une commande, un export. Le fil du client fait `thread` ; celui du serveur dort (les natives ne sont pas pour lui).
fn ten_resources(b: &mut Bench, thread: &str) {
    for i in 0..10 {
        let code = |thread: &str| {
            format!(
                "local n = 0\n\
                 AddEventHandler('sp-{i}:un', function() n = n + 1 end)\n\
                 RegisterNetEvent('sp-{i}:deux', function() n = n + 2 end)\n\
                 AddEventHandler('onResourceStop', function() end)\n\
                 RegisterCommand('cmd{i}', function() n = 0 end)\n\
                 exports('lire', function() return n end)\n\
                 CreateThread(function() {thread} end)"
            )
        };
        b.simple(&format!("sp-{i}"), &code(thread), &code("while true do Wait(3600000) end"));
    }
}

fn measure(what: &str, rounds: u32, mut f: impl FnMut()) -> f64 {
    for _ in 0..rounds / 20 {
        f();
    }
    let start = Instant::now();
    for _ in 0..rounds {
        f();
    }
    let ns = start.elapsed().as_nanos() as f64 / f64::from(rounds);
    println!("{what} : {ns:.0} ns par tick ({:.3} µs)", ns / 1000.0);
    ns
}

#[test]
#[ignore = "mesure"]
fn idle_tick_measure() {
    let mut b = Bench::with_clock(Clock::real());
    ten_resources(&mut b, "while true do Wait(3600000) end");
    b.launch();
    b.rounds(5);
    assert!(b.lines().is_empty());
    let client = b.client.as_ref().unwrap();
    let ns = measure("tick du client à vide, dix ressources allumées, relié au serveur", 5_000_000, || client.tick());
    assert!(ns < 5000.0, "objectif : moins de 5 µs à vide");
    let server = b.server.as_ref().unwrap();
    measure("tick du serveur à vide, dix ressources allumées", 5_000_000, || {
        server.engine().tick();
    });
    // Sans serveur : une file de moins à regarder.
    let mut alone = Bench::with_clock(Clock::real());
    ten_resources(&mut alone, "while true do Wait(3600000) end");
    alone.launch_client_alone();
    let client = alone.client.as_ref().unwrap();
    measure("tick du client à vide, dix ressources allumées, sans serveur", 5_000_000, || client.tick());
}

/// Ce que la couche a écrit pendant une mesure : une erreur ou un refus fausserait le chiffre, le reste (un tick
/// au-delà du budget parce que Windows a pris la main) est seulement montré.
fn verify(b: &Bench) {
    let written = b.text();
    assert!(!written.contains("error") && !written.contains("rejected"), "{written}");
    if !written.is_empty() {
        println!("  écrit pendant la mesure : {written}");
    }
}

/// Un banc à l'horloge réelle, avec ou sans la garde.
fn measure_bench(guard: bool) -> Bench {
    let mut b = Bench::with_clock(Clock::real());
    if !guard {
        b.settings.guard = Duration::ZERO;
    }
    b.host.silence();
    b
}

#[test]
#[ignore = "mesure"]
fn measure_tick_in_payload() {
    for guard in [true, false] {
        let with = if guard { "avec la garde" } else { "sans la garde" };
        // Dix ressources dont un fil tourne à chaque image.
        let mut b = measure_bench(guard);
        ten_resources(&mut b, "while true do Wait(0) end");
        b.launch();
        let client = b.client.as_ref().unwrap();
        measure(&format!("dix fils en Wait(0), rien d'autre, {with}"), 500_000, || client.tick());
        verify(&b);

        // Le travail ordinaire d'une ressource à chaque image : des natives, une distance.
        let mut b = measure_bench(guard);
        b.host.returns(12570, [0xaaaa, 0x1, 0, 0]);
        ten_resources(
            &mut b,
            "local but = vector3(10.0, 20.0, 30.0)\n\
             while true do\n\
                 Wait(0)\n\
                 local ped = PlayerPedId()\n\
                 local pos = GetEntityCoords(ped)\n\
                 if #(pos - but) < 5.0 then n = n + 1 end\n\
                 SetVehicleDensityMultiplierThisFrame(0.1)\n\
             end",
        );
        b.launch();
        let client = b.client.as_ref().unwrap();
        measure(&format!("dix fils par image, 3 natives et une distance chacun, {with}"), 200_000, || client.tick());
        verify(&b);

        // Un événement local remis à dix ressources, avec une table en argument.
        let mut b = measure_bench(guard);
        for i in 0..10 {
            b.simple(&format!("sp-{i}"), "AddEventHandler('sp:commun', function(t) Dernier = t.n end)", "");
        }
        b.simple(
            "sp-source",
            "function Lancer() TriggerEvent('sp:commun', { n = 1, nom = 'essai', pos = vector3(1, 2, 3) }) end",
            "",
        );
        b.launch_client_alone();
        let source = b.client.as_ref().unwrap().engine().active("sp-source").unwrap();
        let launch: mlua::Function = source.lua.globals().get("Lancer").unwrap();
        measure(&format!("un événement local remis à dix ressources, {with}"), 100_000, || {
            launch.call::<()>(()).unwrap();
        });
        verify(&b);

        // Un aller et retour client, serveur, client.
        let mut b = measure_bench(guard);
        b.simple(
            "sp-a",
            "RegisterNetEvent('sp-a:c', function(n) Recu = n end)\n\
             function Lancer() TriggerServerEvent('sp-a:s', 1, 'texte', { a = 1 }) end",
            "RegisterNetEvent('sp-a:s', function(n, t, tb) TriggerClientEvent('sp-a:c', source, n + 1) end)",
        );
        // Les limites de débit d'un joueur sont levées : la mesure envoie bien plus qu'un joueur.
        b.settings.events_per_second = 1.0e12;
        b.settings.events_burst = 1.0e12;
        b.settings.bytes_per_second = 1.0e12;
        b.settings.bytes_burst = 1.0e12;
        b.launch();
        let a = b.client.as_ref().unwrap().engine().active("sp-a").unwrap();
        let launch: mlua::Function = a.lua.globals().get("Lancer").unwrap();
        measure(&format!("un aller et retour d'événement réseau (les deux moteurs sur ce fil), {with}"), 100_000, || {
            launch.call::<()>(()).unwrap();
            b.round();
        });
        verify(&b);
        assert_eq!(b.client_side::<i64>("sp-a", "return Recu"), 2, "la réponse n'est pas revenue");

        // Un export appelé d'une ressource à l'autre.
        let mut b = measure_bench(guard);
        b.simple("sp-lib", "exports('doubler', function(n) return n * 2 end)", "");
        b.simple("sp-a", "function Lancer() return exports['sp-lib']:doubler(21) end", "");
        b.launch_client_alone();
        let a = b.client.as_ref().unwrap().engine().active("sp-a").unwrap();
        let launch: mlua::Function = a.lua.globals().get("Lancer").unwrap();
        measure(&format!("un export appelé d'une ressource à l'autre, {with}"), 200_000, || {
            launch.call::<i64>(()).unwrap();
        });
        verify(&b);
    }
}

/// Un `restart` côté client puis un tick : l'état Lua, le prélude, le script, et la destruction de l'état précédent.
#[test]
#[ignore = "mesure"]
fn resource_startup_measure() {
    let mut b = measure_bench(true);
    b.simple(
        "sp-a",
        "local n = 0\n\
         AddEventHandler('sp-a:x', function() n = n + 1 end)\n\
         RegisterCommand('sp_a', function() n = 0 end)\n\
         exports('lire', function() return n end)\n\
         CreateThread(function() while true do Wait(3600000) end end)",
        "",
    );
    b.launch_client_alone();
    let client = b.client.as_ref().unwrap();
    let ms = measure("un restart d'une ressource, puis un tick (client seul)", 200, || {
        client.engine().restart("sp-a");
        client.tick();
    }) / 1e6;
    println!("  soit {ms:.3} ms par restart");
    verify(&b);
}

/// Quand l'état global a 500 clés, qui partent toutes au joueur.
#[test]
#[ignore = "mesure"]
fn player_arrival_measure() {
    use crate::transport::{Target, Message, Transport};
    let mut b = measure_bench(true);
    b.simple(
        "sp-a",
        "",
        "for i = 1, 500 do GlobalState['cle' .. i] = { n = i, nom = 'valeur ' .. i, pos = vector3(i, 2.0, 3.0) } end",
    );
    b.launch();
    let server = b.server.as_ref().unwrap();
    let socket = b.socket.clone().unwrap();
    let mut clients = Vec::new();
    let n = 300u32;
    let mut total = Duration::ZERO;
    for i in 0..n {
        let mut c = socket.attach();
        c.send(Target::Server, Message::Arrival { name: format!("robot {i}"), identifiers: Vec::new() }).unwrap();
        let t = Instant::now();
        server.receive();
        total += t.elapsed();
        clients.push(c);
    }
    println!("l'arrivée d'un joueur, l'état global à 500 clés : {:.1} µs", total.as_secs_f64() * 1e6 / f64::from(n));
    verify(&b);
}

#[test]
#[ignore = "mesure"]
fn guard_cout_measure() {
    // Le même calcul en Lua pur, avec la garde et sans : ce que coûte le compte des instructions.
    let calculation = "function Calculer() local x = 0 for i = 1, 20000000 do x = x + i % 7 end return x end";
    let time = |guard: bool| {
        let mut b = measure_bench(guard);
        b.settings.guard *= 12;
        b.simple("sp-a", calculation, "");
        b.launch_client_alone();
        let a = b.client.as_ref().unwrap().engine().active("sp-a").unwrap();
        let compute: mlua::Function = a.lua.globals().get("Calculer").unwrap();
        let mut best = f64::MAX;
        for _ in 0..5 {
            let start = Instant::now();
            compute.call::<i64>(()).unwrap();
            best = best.min(start.elapsed().as_secs_f64() * 1000.0);
        }
        best
    };
    let (without, with) = (time(false), time(true));
    let gap = (with / without - 1.0) * 100.0;
    println!("20 millions de tours de boucle : {without:.1} ms sans garde, {with:.1} ms avec ({gap:+.1} %)");
}

#[test]
#[ignore = "mesure"]
fn measure_passage_main_in_lua_pure() {
    // Sans la couche : ce que coûte à Lua lui-même une coroutine qui rend la main et qu'on reprend (le plancher de
    // tout `Wait`), et un appel protégé qui échoue.
    let lua = mlua::Lua::new();
    let (passage, error): (f64, f64) = lua
        .load(
            "local co = coroutine.wrap(function() while true do coroutine.yield() end end)\n\
             local n = 2000000\n\
             local t = os.clock()\n\
             for _ = 1, n do co() end\n\
             local passage = (os.clock() - t) / n\n\
             t = os.clock()\n\
             for _ = 1, n do pcall(error, 'x') end\n\
             return passage * 1e9, (os.clock() - t) / n * 1e9",
        )
        .eval()
        .unwrap();
    println!("Lua seul : {passage:.0} ns pour rendre la main et la reprendre, {error:.0} ns pour un pcall qui échoue");
}

/// Le coût d'un appel des fonctions du jeu précédent refaites, vues d'un script ; à côté, une native seule et une fonction vide, le plancher.
#[test]
#[ignore = "mesure"]
fn older_functions_measure() {
    let mut b = measure_bench(true);
    b.settings.guard = Duration::from_secs(600);
    b.host.returns(12570, [0xaaaa, 0x1, 0, 0]);
    b.host.returns(10294, [f32::to_bits(16.0 / 9.0).into(), 0, 0, 0]);
    b.simple("sp-a", "", "");
    b.launch_client_alone();
    let a = b.client.as_ref().unwrap().engine().active("sp-a").unwrap();
    let cases = [
        ("une boucle vide", ""),
        ("GetClockHours() : une native seule", "GetClockHours()"),
        ("GetEntityCoords(1) : une native à vecteur", "GetScreenCoordFromWorldCoord(1.0, 2.0, 3.0)"),
        ("DrawRect", "DrawRect(0.5, 0.5, 0.2, 0.1, 255, 0, 0, 200)"),
        ("DrawRectRt : la native que DrawRect appelle", "DrawRectRt(-1, 0.5, 0.5, 0.2, 0.1, 0.0, 255, 0, 0, 200)"),
        ("DrawSprite d'un menu", "DrawSprite('commonmenu', 'gradient_nav', 0.5, 0.5, 0.2, 0.1, 0.0, 255, 0, 0, 200)"),
        (
            "DrawText complet (neuf appels)",
            "SetTextFont(4) SetTextScale(0.0, 0.35) SetTextColour(255, 0, 0, 200) SetTextCentre(true) SetTextOutline() SetTextDropShadow() \
             BeginTextCommandDisplayText('STRING') AddTextComponentSubstringPlayerName('Vitesse 80 km/h') EndTextCommandDisplayText(0.5, 0.9)",
        ),
        ("  dont les six réglages", "SetTextFont(4) SetTextScale(0.0, 0.35) SetTextColour(255, 0, 0, 200) SetTextCentre(true) SetTextOutline() SetTextDropShadow()"),
        ("DrawMarker", "DrawMarker(1, 10.0, 20.0, 30.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 2.0, 1.0, 255, 128, 0, 100, false, false, 2, false, nil, nil, false)"),
        ("DrawLine", "DrawLine(0.0, 0.0, 0.0, 0.0, 0.0, 5.0, 1, 2, 3, 4)"),
        ("IsControlJustPressed(0, 38)", "IsControlJustPressed(0, 38)"),
        ("DisableControlAction(0, 24, true)", "DisableControlAction(0, 24, true)"),
        ("GetDistanceBetweenCoords", "GetDistanceBetweenCoords(0.0, 0.0, 0.0, 3.0, 4.0, 9.0, true)"),
        ("GetVehiclePedIsIn", "GetVehiclePedIsIn(me, false)"),
        ("HasStreamedTextureDictLoaded('commonmenu')", "HasStreamedTextureDictLoaded('commonmenu')"),
        ("GetLabelText", "GetLabelText('street_ocean')"),
    ];
    let mut floor = 0.0;
    for (name, code) in cases {
        // Cent appels par tour : les textes et les formes d'une image ont une limite, rendue à chaque tick.
        let run: mlua::Function = a.lua.load(format!("local me = PlayerPedId() return function() for _ = 1, 100 do {code} end end")).eval().unwrap();
        let mut best = f64::MAX;
        for _ in 0..7 {
            let (mut spent, rounds) = (Duration::ZERO, 300u32);
            for _ in 0..rounds {
                let start = Instant::now();
                run.call::<()>(()).unwrap();
                spent += start.elapsed();
                b.rounds(1);
            }
            best = best.min(spent.as_nanos() as f64 / f64::from(rounds * 100));
        }
        if code.is_empty() {
            floor = best;
        }
        println!("{:>8.0} ns  {name}", best - if code.is_empty() { 0.0 } else { floor });
    }
    verify(&b);
}
