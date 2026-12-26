//! Les scripts JavaScript d'une ressource : les mêmes fonctions que le Lua, les événements, les promesses, les exports, les fautes et les limites.

use super::Bench;

/// Une ressource d'un fichier JavaScript par côté ; un code vide : pas de fichier de ce côté.
fn js(b: &mut Bench, name: &str, client: &str, server: &str) {
    let (mut manifest, mut files) = (String::new(), Vec::new());
    if !client.is_empty() {
        manifest.push_str("client_script 'cl.js'\n");
        files.push(("cl.js", client));
    }
    if !server.is_empty() {
        manifest.push_str("server_script 'sv.js'\n");
        files.push(("sv.js", server));
    }
    b.resource(name, &manifest, &files);
}

#[test]
fn a_script_runs_and_writes() {
    let mut b = Bench::new();
    js(
        &mut b,
        "sp-a",
        r#"
        console.log('salut', GetCurrentResourceName(), IsDuplicityVersion(), null, undefined);
        const { a, ...rest } = { a: 1, b: [1, 'deux', { trois: 3 }], c: null };
        console.log(a, rest, [1, 2.5, -0], new Map([['k', 1]]), () => 1);
        class Garage { #cars = []; add(c) { this.#cars.push(c); return this; } get size() { return this.#cars.length; } }
        console.log(new Garage().add('x').add('y').size, [3, 1, 2].toSorted().at(-1), `é${'à'.repeat(2)}`);
        "#,
        "",
    );
    b.launch_client_alone();
    assert_eq!(
        b.lines(),
        [
            "[sp-a] salut sp-a false null undefined",
            "[sp-a] 1 { b: [1, \"deux\", { trois: 3 }], c: null } [1, 2.5, 0] Map { k: 1 } [Function anonymous]",
            "[sp-a] 2 3 éàà",
        ]
    );
}

/// Un aller et retour par le serveur, comme `sides_two_resource` en Lua ; et une ressource Lua qui parle à une JavaScript.
#[test]
fn events_between_sides_and_languages() {
    let mut b = Bench::new();
    js(
        &mut b,
        "sp-js",
        r#"
        onNet('sp-js:client:reponse', (texte, n, liste) => console.log('reçu', texte, n, liste, source));
        on('sp-local', (o, f) => f(o.nom.toUpperCase(), [1, 2, 3], new Vector3(1, 2, 3), { x: 1, y: 2, z: 3 }));
        setTimeout(() => emitNet('sp-js:server:question', 'salut', 41, [1, 2, 3]), 100);
        "#,
        r#"
        onNet('sp-js:server:question', (texte, n, liste) => { emitNet('sp-js:client:reponse', source, texte.toUpperCase(), n + 1, liste.length); });
        "#,
    );
    b.simple(
        "sp-lua",
        r#"
        AddEventHandler('onClientResourceStart', function(name)
            if name ~= 'sp-lua' then return end
            TriggerEvent('sp-local', { nom = 'lua' }, function(nom, liste, place, points)
                print(nom, #liste, liste[3], type(place), place.y, type(points), points.z)
            end)
        end)
        "#,
        "",
    );
    b.launch();
    assert_eq!(b.lines(), ["[sp-lua] LUA\t3\t3\tvector\t2\ttable\t3"]);
    b.advance(100);
    b.rounds(2);
    assert_eq!(b.lines(), ["[sp-js] reçu SALUT 42 3 65535"]);
}

#[test]
fn time_and_promises() {
    let mut b = Bench::new();
    js(
        &mut b,
        "sp-a",
        r#"
        let n = 0;
        const every = setInterval(() => { n++; if (n === 3) clearInterval(every); console.log('intervalle', n); }, 10);
        const never = setTimeout(() => console.log('jamais'), 15);
        clearTimeout(never);
        (async () => {
            console.log('avant');
            await Wait(25);
            console.log('après', n);
            const all = await Promise.all([Delay(5).then(() => 'a'), 'b']);
            console.log(all);
        })();
        console.log('fin du fichier');
        let images = 0;
        const tick = setTick(() => { if (++images === 2) { clearTick(tick); console.log('deux images'); } });
        "#,
        "",
    );
    b.launch_client_alone();
    assert_eq!(b.lines(), ["[sp-a] avant", "[sp-a] fin du fichier"]);
    b.round();
    assert_eq!(b.lines(), ["[sp-a] deux images"]);
    for _ in 0..8 {
        b.advance(5);
    }
    assert_eq!(b.lines(), ["[sp-a] intervalle 1", "[sp-a] intervalle 2", "[sp-a] après 2", "[sp-a] intervalle 3", "[sp-a] [\"a\", \"b\"]"]);
    b.advance(1000);
    assert!(b.lines().is_empty());
}

/// Une fonction `async` de `setTick` finit avant de reprendre ; une faute se dit une fois, et le tour suivant se fait.
#[test]
fn a_tick_waits_for_its_promise_and_survives_a_fault() {
    let mut b = Bench::new();
    js(
        &mut b,
        "sp-a",
        r#"
        let started = 0;
        setTick(async () => { started++; await Wait(20); });
        let turns = 0;
        setTick(() => { turns++; undefined.x; });
        on('dis', () => console.log(started, turns));
        "#,
        "",
    );
    b.simple("sp-b", "RegisterCommand('dis', function() TriggerEvent('dis') end)", "");
    b.launch_client_alone();
    b.rounds(4);
    let said = b.lines();
    assert_eq!(said.len(), 1, "{said:#?}");
    assert!(said[0].starts_with("[sp-a] error in JavaScript: in setTick: sp-a/cl.js:5: TypeError: "), "{}", said[0]);
    b.advance(20);
    b.rounds(2);
    b.command("dis");
    b.round();
    assert_eq!(b.lines(), ["[sp-a] 2 8"]);
}

#[test]
fn exports_both_ways() {
    let mut b = Bench::new();
    b.simple(
        "sp-lua",
        r#"
        exports('doubler', function(n) return n * 2 end)
        exports('deux', function() return 'un', 'deux' end)
        exports('lent', function(n) Wait(50) return n + 1 end)
        exports('casser', function() error('cassé') end)
        exports('rappeler', function(f) return f(20) + 1 end)
        "#,
        "",
    );
    js(
        &mut b,
        "sp-js",
        r#"
        exports('tripler', (n) => n * 3);
        exports('attendre', async (n) => { await Wait(30); return [n, 'attendu']; });
        exports('rater', async () => { throw new Error('raté'); });
        const lib = exports['sp-lua'];
        console.log(lib.doubler(21), lib.deux(), lib.rappeler((n) => n * 2));
        try { lib.casser(); } catch (e) { console.log('attrapé', e.message); }
        (async () => { console.log('lent', await lib.lent(1), await lib.doubler(4)); })();
        "#,
        "",
    );
    b.simple(
        "sp-a",
        r#"
        CreateThread(function()
            print(exports['sp-js']:tripler(5))
            local r = exports['sp-js']:attendre(7)
            print(r[1], r[2])
            print(pcall(function() return exports['sp-js']:rater() end))
        end)
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(l[0], "[sp-js] 42 [\"un\", \"deux\"] 41");
    assert!(l[1].starts_with("[sp-js] attrapé ") && l[1].contains("cassé"), "{}", l[1]);
    assert_eq!(&l[2..], ["[sp-a] 15"]);
    b.advance(30);
    let l = b.lines();
    assert_eq!(l[0], "[sp-a] 7\tattendu");
    assert!(l[1].starts_with("[sp-a] false\t") && l[1].contains("raté"), "{}", l[1]);
    b.advance(30);
    assert_eq!(b.lines(), ["[sp-js] lent 2 8"]);
}

/// Une native reçoit une place en tableau, en objet ou en vecteur ; elle en rend une qui se lit des deux façons.
#[test]
fn natives_are_those_of_lua() {
    let mut b = Bench::new();
    js(
        &mut b,
        "sp-a",
        r#"
        const me = PlayerPedId();
        const at = GetEntityCoords(me);
        console.log(typeof me, at.length, Array.isArray(at), at.x === at[0], at instanceof Vector3);
        const [x, y, z] = at;
        SetEntityCoords(me, [x + 1, y, z], false, false, false, false);
        SetEntityCoords(me, { x: x + 2, y, z }, false, false, false, false);
        SetEntityCoords(me, new Vector3(x + 3, y, z), false, false, false, false);
        SetEntityCoords(me, x + 4, y, z, false, false, false, false);
        console.log(at.add([1, 0, 0]).distance(at), at.add(1).sub(1).distance2d(at), JSON.stringify(new Vector3(1, 2, 3)));
        const four = new Vector4(1, 2, 3, 4);
        four.w += 1;
        console.log(four.w, four.length, new Vector2(5).y, at.mul(2).sub(at).distance(at));
        try { at.mul([1, 2, 3]); } catch (e) { console.log(e.message); }
        console.log(typeof PasUneNative);
        try { PasUneNative(); } catch (e) { console.log(e.name, e.message); }
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(l[0], "[sp-a] number 3 true true true", "{l:#?}");
    assert_eq!(&l[1..], ["[sp-a] 1 0 {\"x\":1,\"y\":2,\"z\":3}", "[sp-a] 5 4 0 0", "[sp-a] a number is expected", "[sp-a] undefined", "[sp-a] ReferenceError PasUneNative is not defined"]);
}

/// Rien à rendre : la fiche promet une liste, et `const [at, when] = …` ne jette pas.
#[test]
fn several_results_are_always_an_array() {
    let mut b = Bench::new();
    js(
        &mut b,
        "sp-a",
        r#"
        const [label, name] = GetKeyMappingKey('nobody', 'keyboard');
        const [now, , , , live] = GetNetworkTimeStatus();
        console.log(label, name, now, live);
        "#,
        "",
    );
    b.launch_client_alone();
    assert_eq!(b.lines(), ["[sp-a] null null null null"]);
    let mut b = Bench::new();
    js(
        &mut b,
        "sp-b",
        "",
        r#"
        const [at, when] = GetPlayerPoseSample(99);
        const [car, where] = GetPlayerDriverSample(99);
        console.log(at, when, car, where);
        "#,
    );
    b.launch();
    assert!(b.lines().iter().any(|l| l.ends_with("null null null null")));
}

#[test]
fn faults_tell_their_file_and_line() {
    let mut b = Bench::new();
    let manifest = "client_scripts { 'syntaxe.js', 'faute.js', 'promesse.js', 'lua.js', 'bon.js', 'type.ts' }";
    b.resource(
        "sp-a",
        manifest,
        &[
            ("syntaxe.js", "const a = 1;\nconst b = ;\n"),
            ("faute.js", "function f() {\n  const o = null;\n  return o.x;\n}\nf();\n"),
            ("promesse.js", "(async () => {\n  await Wait(5);\n  throw new Error('plus tard');\n})();\n"),
            ("lua.js", "\nRegisterCommand(12);\n"),
            ("bon.js", "console.log('les autres fichiers se lisent');"),
            ("type.ts", "const a: number = 1"),
        ],
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(l.len(), 5, "{l:#?}");
    assert!(l[0].starts_with("[sp-a] error in sp-a/syntaxe.js: sp-a/syntaxe.js:2: SyntaxError"), "{}", l[0]);
    assert!(l[1].starts_with("[sp-a] error in sp-a/faute.js: sp-a/faute.js:3: TypeError") && l[1].contains("at f (sp-a/faute.js:3"), "{}", l[1]);
    assert!(l[2].starts_with("[sp-a] error in sp-a/lua.js: sp-a/lua.js:2: Error: RegisterCommand (command name): a string is expected"), "{}", l[2]);
    assert_eq!(l[3], "[sp-a] les autres fichiers se lisent");
    assert!(l[4].contains("build it into one .js file first"), "{}", l[4]);
    b.advance(5);
    let l = b.lines();
    assert!(l.len() == 1 && l[0].starts_with("[sp-a] error in JavaScript: in a promise: sp-a/promesse.js:3: Error: plus tard"), "{l:#?}");
}

/// En faute pendant qu'elle retient un joueur, même après un `await`, une ressource ne le laisse pas à la porte : il est refusé aussitôt, et sait par qui. Sans l'avoir retenu, elle n'empêche rien.
#[test]
fn a_fault_after_an_await_refuses_who_was_held() {
    for (code, refused) in [("d.defer(); absente();", true), ("d.defer(); await Wait(0); d.update('…'); await Wait(0); absente();", true), ("await Wait(0); absente();", false)] {
        let mut b = Bench::new();
        js(&mut b, "sp-a", "", &format!("let first = true;\non('playerConnecting', async (name, kick, d) => {{\n  if (first) return void (first = false);\n  {code}\n}});"));
        b.launch();
        b.lines();
        b.player_second();
        b.rounds(4);
        let text = b.text();
        assert_eq!(text.contains("kicked by the server: the resource sp-a of this server has an error"), refused, "{code} : {text}");
        assert_eq!(b.server_side::<i64>("sp-a", "#GetPlayers()"), if refused { 1 } else { 2 }, "{code}");
        assert!(text.contains("error in a handler for 'playerConnecting': sp-a/sv.js:4: ReferenceError"), "{code} : {text}");
    }
}

/// Une faute qui ne se lit pas (`throw Object.create(null)`, une trace qui en lève une autre) refuse aussi tout de suite celui qu'elle retient.
#[test]
fn a_fault_without_words_refuses_too() {
    for thrown in ["Object.create(null)", "{ get stack() { throw new Error('non'); } }"] {
        let mut b = Bench::new();
        js(&mut b, "sp-a", "", &format!("let first = true;\non('playerConnecting', async (name, kick, d) => {{\n  if (first) return void (first = false);\n  d.defer(); await Wait(0); throw {thrown};\n}});"));
        b.launch();
        b.lines();
        b.player_second();
        b.rounds(4);
        let text = b.text();
        assert!(text.contains("kicked by the server: the resource sp-a of this server has an error"), "{thrown} : {text}");
    }
}

/// Une promesse rejetée puis attrapée ne se dit pas ; une promesse donnée sans `await` se dit bien.
#[test]
fn a_forgotten_await_is_told() {
    let mut b = Bench::new();
    js(
        &mut b,
        "sp-a",
        r#"
        const p = Promise.reject(new Error('attrapée après'));
        p.catch(() => {});
        try { emit('x', Wait(1)); } catch (e) { console.log(e.message); }
        try { emit('x', new Map()); } catch (e) { console.log(e.message); }
        const loop = {}; loop.self = loop;
        try { emit('x', loop); } catch (e) { console.log(e.message); }
        "#,
        "",
    );
    b.launch_client_alone();
    assert_eq!(
        b.lines(),
        [
            "[sp-a] a promise was given: put `await` in front of it",
            "[sp-a] a Map or a Set cannot leave JavaScript: give Object.fromEntries(map) or [...set]",
            "[sp-a] this value is too large to copy, or it contains itself",
        ]
    );
}

#[test]
fn shared_states() {
    let mut b = Bench::new();
    js(
        &mut b,
        "sp-a",
        "on('lis', () => console.log(GlobalState.meteo, GlobalState.absent, LocalPlayer.state.metier));",
        r#"
        GlobalState.meteo = { ciel: 'bleu', degres: 25 };
        on('playerJoining', () => { Player(source).state.set('metier', 'police', true); });
        "#,
    );
    b.simple("sp-b", "RegisterCommand('lis', function() TriggerEvent('lis') end)", "");
    b.launch();
    b.rounds(3);
    b.command("lis");
    b.round();
    let l = b.text();
    assert!(l.contains("[sp-a] { ciel: \"bleu\", degres: 25 } null") || l.contains("[sp-a] { degres: 25, ciel: \"bleu\" } null"), "{l}");
    assert!(l.contains("police"), "{l}");
}

/// Une boucle sans fin est coupée, une boucle de promesses aussi ; le reste du jeu continue.
#[test]
fn endless_scripts_are_cut() {
    let mut b = Bench::with_clock(crate::clock::Clock::from_guard());
    js(&mut b, "sp-a", "on('boucle', () => { while (true) {} });\non('bon', () => console.log('je tourne encore'));", "");
    js(&mut b, "sp-b", "on('promesses', async () => { while (true) await null; });\non('bon', () => console.log('plus rien ici'));", "");
    b.simple("sp-c", "for _, n in ipairs({ 'boucle', 'promesses', 'bon' }) do RegisterCommand(n, function() TriggerEvent(n) end) end", "");
    b.launch_client_alone();
    b.lines();
    b.command("boucle");
    b.round();
    let l = b.lines();
    assert!(l.iter().filter(|l| l.contains("cl.js:1: script interrupted: did not yield within")).count() == 1, "{l:#?}");
    b.command("promesses");
    b.round();
    let l = b.lines();
    assert!(l.iter().filter(|l| l.contains("its promises never stop")).count() == 1, "{l:#?}");
    b.command("bon");
    b.round();
    let l = b.lines();
    assert!(l.iter().any(|l| l == "[sp-a] je tourne encore") && !l.iter().any(|l| l.contains("plus rien ici")), "{l:#?}");
}

/// Un script qui dépasse sa mémoire s'arrête là, sans pouvoir le rattraper ; ce qu'il tenait est rendu, et le reste de la ressource continue.
#[test]
fn memory_has_a_limit_and_is_counted() {
    let mut b = Bench::new();
    b.settings.memory_max = 32 << 20;
    let full = "(() => { const all = [];\nwhile (true) all.push(new Array(1000).fill(1)); })();";
    b.resource("sp-a", "client_scripts { 'full.js', 'rest.js' }", &[("full.js", full), ("rest.js", "console.log('je tourne encore', new Array(1000).fill(1).length);")]);
    b.launch_client_alone();
    let l = b.lines();
    assert!(l[0].contains("error in sp-a/full.js") && (l[0].contains("out of memory") || l[0].contains("memory is full")), "{l:#?}");
    assert!(!l[0].contains("did not yield") && l[1].ends_with("je tourne encore 1000"), "{l:#?}");
    let engine = b.client.as_ref().unwrap().engine();
    let line = engine.snapshot().into_iter().find(|r| r.resource == "sp-a").unwrap();
    assert!(line.memory > 100 << 10 && line.memory < 32 << 20, "{} octets", line.memory);
}

/// Une ressource JavaScript s'arrête et redémarre sans rien laisser : ses fonctions tenues par Lua, ses promesses en attente, ses références chez une autre.
#[test]
fn a_resource_restarts_cleanly() {
    let mut b = Bench::new();
    js(
        &mut b,
        "sp-a",
        r#"
        exports('compter', ((n) => () => ++n)(0));
        on('onResourceStop', (name) => { if (name === GetCurrentResourceName()) console.log('au revoir'); });
        setTick(async () => { await Wait(3); });
        const self = {}; self.f = () => self; on('garde', self.f);
        (async () => { await Wait(100000); })();
        console.log('là', exports['sp-a'].compter());
        "#,
        "",
    );
    b.simple("sp-b", "AddEventHandler('sp-b:garde', function(f) Garde = f end)", "");
    b.launch_client_alone();
    for _ in 0..30 {
        b.command("restart sp-a");
        b.advance(5);
        b.round();
    }
    let l = b.lines();
    assert_eq!(l.iter().filter(|l| *l == "[sp-a] au revoir").count(), 30, "{l:#?}");
    assert_eq!(l.iter().filter(|l| *l == "[sp-a] là 1").count(), 31, "{l:#?}");
    assert!(!l.iter().any(|l| l.contains("error")), "{l:#?}");
}

/// Les fonctions passent d'un langage à l'autre et restent elles-mêmes ; ce que Lua lâche, JavaScript le lâche aussi.
#[test]
fn functions_cross_and_are_let_go() {
    let mut b = Bench::new();
    js(
        &mut b,
        "sp-a",
        r#"
        RegisterCommand('essai', (src, args, raw) => { console.log(src, args, raw); emit('rappel', args[0], (v) => console.log('rappelé', v)); });
        on('rappel', (v, cb) => cb(v + '!'));
        let kept = 0;
        const registry = new FinalizationRegistry(() => { kept--; });
        on('charge', () => { for (let i = 0; i < 500; i++) { const f = () => i; kept++; registry.register(f, 0); emit('rien', f); } });
        on('compte', () => console.log('tenues', kept < 500));
        "#,
        "",
    );
    b.simple("sp-b", "for _, n in ipairs({ 'charge', 'compte' }) do RegisterCommand(n, function() TriggerEvent(n) end) end", "");
    b.launch_client_alone();
    b.command("essai un deux");
    b.round();
    assert_eq!(b.lines(), ["[sp-a] 0 [\"un\", \"deux\"] essai un deux", "[sp-a] rappelé un!"]);
    b.command("charge");
    b.round();
    b.collect_client("sp-a");
    b.round();
    // Rendues à l'entrée suivante, comptées par le registre juste après.
    for _ in 0..2 {
        b.command("compte");
        b.round();
    }
    assert_eq!(b.lines().last().map(String::as_str), Some("[sp-a] tenues true"));
}

/// Un script reçu du serveur ne reste pas en clair dans la mémoire du jeu : QuickJS ne garde le texte ni d'une fonction, ni d'une classe.
#[test]
fn the_text_of_a_script_is_not_kept() {
    let mut b = Bench::new();
    let code = "function f() { return () => 'mon texte'; }\nclass C { m() {} }\nconsole.log([f, f(), C, new C().m].map((x) => /texte|return|class|m\\(\\) \\{\\}/.test(String(x))).join(' '), f()());";
    js(&mut b, "sp-a", code, "");
    b.launch_client_alone();
    assert_eq!(b.lines(), ["[sp-a] false false false false mon texte"]);
}

/// Une mesure, pas un essai : `cargo test --profile fast -p macca-resources javascript_costs -- --ignored --nocapture`.
#[test]
#[ignore]
fn javascript_costs() {
    let mut b = Bench::with_clock(crate::clock::Clock::real());
    let code = r#"
        const per = (n, f) => { const t = performance.now(); for (let i = 1; i <= n; i++) f(i); return ((performance.now() - t) / n * 1e6).toFixed(0); };
        const me = PlayerPedId(), n = 200000, keep = GetEntityCoords(me);
        console.log(`native ${per(n, () => GetEntityHeading(me))} ns, vecteur ${per(n, () => GetEntityCoords(me))} ns, sa lecture par x ${per(n, () => keep.x)} ns, par [0] ${per(n, () => keep[0])} ns`);
        console.log(`tableau ${per(n, () => [1, 2, 3])} ns, new Vector3 ${per(n, () => new Vector3(1, 2, 3))} ns, distance ${per(n, () => keep.distance(keep))} ns, texte ${per(n, () => GetHashKey('akane'))} ns`);
    "#;
    js(&mut b, "sp-mesure", code, "");
    for i in 0..40 {
        js(&mut b, &format!("sp-js-{i}"), "const at = GetEntityCoords(PlayerPedId()); setTick(() => {}); on('x', () => at);", "");
        b.simple(&format!("sp-lua-{i}"), "local at = GetEntityCoords(PlayerPedId()) CreateThread(function() while true do Wait(0) end end) AddEventHandler('x', function() return at end)", "");
    }
    b.launch_client_alone();
    println!("{}", b.text());
    let engine = b.client.as_ref().unwrap().engine();
    for kind in ["sp-lua-", "sp-js-"] {
        let start = std::time::Instant::now();
        for i in 1..40 {
            engine.restart(&format!("{kind}{i}"));
        }
        let each = start.elapsed().as_secs_f64() * 1000.0 / 39.0;
        let memory: u64 = engine.snapshot().iter().filter(|r| r.resource.starts_with(kind)).map(|r| r.memory).sum::<u64>() / 40;
        println!("{kind} : un arrêt et un démarrage en {each:.2} ms, {} Kio", memory >> 10);
    }
}
