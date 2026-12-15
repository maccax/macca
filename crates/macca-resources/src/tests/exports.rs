//! Les exports entre ressources du même côté, les appels qui attendent, les promesses.

use super::Bench;

const LIB: &str = r#"
local appels = 0
exports('doubler', function(n) appels = appels + 1 return n * 2, appels end)
exports('ranger', function(t) t.vu = true t.liste[1] = 'changé' return t end)
exports('rien', function() end)
exports('casser', function() error('cassé dans la lib') end)
exports('qui', function() return GetCurrentResourceName(), GetInvokingResource() end)
exports('lent', function(n)
    Wait(50)
    return n + 1, 'après 50 ms'
end)
exports('lent_et_casse', function() Wait(10) error('cassé après avoir attendu') end)
exports('rappeler', function(rappel, valeur)
    SetTimeout(30, function() rappel(valeur .. ' rendu') end)
    return 'promis'
end)
"#;

#[test]
fn exports_between_resources() {
    let mut b = Bench::new();
    b.simple("sp-lib", LIB, "");
    b.simple(
        "sp-a",
        r#"
        print(exports['sp-lib']:doubler(21))
        print(exports['sp-lib']:doubler(4))
        local donnees = { liste = { 'origine' } }
        local rendue = exports['sp-lib']:ranger(donnees)
        print(donnees.vu, donnees.liste[1], rendue.vu, rendue.liste[1], rendue == donnees)
        print(select('#', exports['sp-lib']:rien()))
        print(exports['sp-lib']:qui())
        print(pcall(function() return exports['sp-lib']:casser() end))
        print(pcall(function() return exports['sp-lib']:absent() end))
        print(pcall(function() return exports['pas-la']:doubler(1) end))
        print(pcall(function() exports['sp-lib'].doubler = 1 end))
        print(pcall(function() exports.x = 1 end))
        exports['sp-lib']:casser()
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(l.len(), 11, "{l:#?}");
    assert_eq!(&l[..2], ["[sp-a] 42\t1", "[sp-a] 8\t2"]);
    // Les valeurs sont copiées : ce que l'export change ne change pas la table de l'appelant.
    assert_eq!(l[2], "[sp-a] nil\torigine\ttrue\tchangé\tfalse");
    assert_eq!(&l[3..5], ["[sp-a] 0", "[sp-a] sp-lib\tsp-a"]);
    let expected = "error in export 'casser' from sp-lib: sp-lib/cl.lua:6: cassé dans la lib";
    assert!(l[5].contains("false") && l[5].contains(expected), "{}", l[5]);
    assert!(l[6].contains("resource sp-lib has no export named 'absent'"), "{}", l[6]);
    assert!(l[7].contains("resource pas-la is not running"), "{}", l[7]);
    assert!(l[8].contains("cannot write to another resource's exports"), "{}", l[8]);
    assert!(l[9].contains("declare exports with exports('name', func)"), "{}", l[9]);
    // Sans pcall : l'erreur porte la ligne de l'appelant, et dit d'où elle vient.
    let expected = "[sp-a] error in sp-a/cl.lua: sp-a/cl.lua:14: error in export 'casser' from sp-lib";
    assert!(l[10].starts_with(expected), "{}", l[10]);
}

#[test]
fn export_waits_make_caller_wait() {
    let mut b = Bench::new();
    b.simple("sp-lib", LIB, "");
    b.simple(
        "sp-a",
        r#"
        -- Dans le code d'un fichier, on ne peut pas attendre : l'erreur le dit.
        print(pcall(function() return exports['sp-lib']:lent(1) end))
        CreateThread(function()
            print('avant')
            print(exports['sp-lib']:lent(41))
            print(pcall(function() return exports['sp-lib']:lent_et_casse() end))
            print('fin')
        end)
        CreateThread(function() print('les autres fils tournent pendant ce temps') end)
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert!(l[0].contains("false") && l[0].contains("the called function is waiting (Wait)"), "{}", l[0]);
    assert_eq!(&l[1..], ["[sp-a] avant", "[sp-a] les autres fils tournent pendant ce temps"]);
    b.advance(49);
    assert!(b.lines().is_empty());
    b.advance(1);
    assert_eq!(b.lines(), ["[sp-a] 42\taprès 50 ms"]);
    b.advance(10);
    let l = b.lines();
    assert!(l[0].contains("false") && l[0].contains("error in export 'lent_et_casse'"), "{}", l[0]);
    assert!(l[0].contains("cassé après avoir attendu"), "{}", l[0]);
    assert_eq!(l[1], "[sp-a] fin");
}

#[test]
fn resource_called_stopped_during_wait() {
    let mut b = Bench::new();
    b.simple("sp-lib", LIB, "");
    b.simple("sp-a", "CreateThread(function() print(pcall(function() return exports['sp-lib']:lent(1) end)) end)", "");
    b.launch_client_alone();
    b.command("stop sp-lib");
    b.round();
    let t = b.text();
    assert!(t.contains("false") && t.contains("resource sp-lib has stopped"), "{t}");
}

#[test]
fn function_callback_data_at_export() {
    let mut b = Bench::new();
    b.simple("sp-lib", LIB, "");
    b.simple(
        "sp-a",
        "print(exports['sp-lib']:rappeler(function(v)\n\
             print('rappelée chez', GetCurrentResourceName(), v)\n\
         end, 'colis'))",
        "",
    );
    b.launch_client_alone();
    assert_eq!(b.lines(), ["[sp-a] promis"]);
    b.advance(30);
    assert_eq!(b.lines(), ["[sp-a] rappelée chez\tsp-a\tcolis rendu"]);
    // Une fois la minuterie finie et les ramasse-miettes passés, plus aucune référence ne traîne.
    b.collect_client("sp-lib");
    b.round();
    assert_eq!(b.client.as_ref().unwrap().engine().references_count(), 0);
}

#[test]
fn exports_side_server_and_old_declaration_manifest() {
    let mut b = Bench::new();
    b.resource(
        "sp-lib",
        "server_script 'sv.lua'\nclient_script 'cl.lua'\nserver_exports { 'Ancienne' }\nexport 'AncienneClient'",
        &[
            (
                "sv.lua",
                "exports('nouvelle', function() return 'nouvelle, serveur' end)\n\
                 function Ancienne(n) return 'ancienne ' .. n end",
            ),
            ("cl.lua", "function AncienneClient() return 'ancienne, client' end"),
        ],
    );
    b.simple(
        "sp-a",
        "print(exports['sp-lib']:AncienneClient())\nprint(pcall(function() return exports['sp-lib']:nouvelle() end))",
        "print(exports['sp-lib']:nouvelle(), exports['sp-lib']:Ancienne(7))",
    );
    b.launch();
    let l = b.lines();
    assert_eq!(l[0], "[sp-a/server] nouvelle, serveur\tancienne 7");
    assert_eq!(l[1], "[sp-a] ancienne, client");
    // Un export du serveur n'existe pas côté client : chaque côté a les siens.
    assert!(l[2].contains("false") && l[2].contains("has no export named 'nouvelle'"), "{}", l[2]);
}

#[test]
fn two_resources_call_in_loop() {
    let mut b = Bench::new();
    b.simple("sp-a", "exports('ping', function(n) return exports['sp-b']:pong(n + 1) end)", "");
    b.simple(
        "sp-b",
        "exports('pong', function(n) return exports['sp-a']:ping(n + 1) end)\n\
         print(pcall(function() return exports['sp-a']:ping(0) end))",
        "",
    );
    b.launch_client_alone();
    let t = b.text();
    assert!(t.contains("false") && t.contains("more than 24 nested calls between resources"), "{t}");
}

#[test]
fn promises() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        print(pcall(Citizen.Await, promise.new()))
        print(pcall(Citizen.Await, 'pas une promesse'))
        CreateThread(function()
            local p = promise.new()
            SetTimeout(30, function() p:resolve('tenue') end)
            print('attend')
            print(Citizen.Await(p))
            -- Déjà tenue : pas d'attente.
            print(Citizen.Await(p))
            local q = promise.new()
            q:next(function(v) print('suite', v) end, function(e) print('rejet vu', e) end)
            SetTimeout(10, function() q:reject('refusée') end)
            print(pcall(Citizen.Await, q))
        end)
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert!(l[0].contains("Macca.Await called outside a thread"), "{}", l[0]);
    assert!(l[1].contains("a promise (promise.new()) is expected"), "{}", l[1]);
    assert_eq!(l[2], "[sp-a] attend");
    b.advance(30);
    assert_eq!(b.lines(), ["[sp-a] tenue", "[sp-a] tenue"]);
    b.advance(10);
    let l = b.lines();
    assert_eq!(l[0], "[sp-a] rejet vu\trefusée");
    assert!(l[1].contains("false") && l[1].contains("refusée"), "{}", l[1]);
}

#[test]
fn chained_promises() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        -- Une promesse tenue ou rejetée dans tant de millisecondes.
        local function dans(ms, valeur, rejetee)
            local p = promise.new()
            SetTimeout(ms, function() if rejetee then p:reject(valeur) else p:resolve(valeur) end end)
            return p
        end
        CreateThread(function()
            -- Chaque `next` rend une nouvelle promesse, tenue avec ce que sa fonction rend ; une erreur la rejette,
            -- une fonction de rejet la rattrape.
            local p = promise.new()
            local suite = p:next(function(v) return v * 2 end):next(function(v) return v + 1 end)
            local cassee = p:next(function() error('cassée') end)
            local reprise = cassee:next(nil, function() return 'reprise' end)
            p:resolve(20)
            print(Citizen.Await(suite), p.state, suite.state, cassee.state, Citizen.Await(reprise))
            print(pcall(Citizen.Await, cassee))
            -- Une promesse tenue avec une promesse attend celle-ci.
            local dehors = promise.new()
            dehors:resolve(dans(10, 'du dedans'))
            print(Citizen.Await(dehors))
            -- Toutes, la première, l'une après l'autre.
            local toutes = Citizen.Await(promise.all({ dans(20, 'a'), dans(10, 'b'), dans(30, 'c') }))
            print(table.concat(toutes, ','), #Citizen.Await(promise.all({})))
            print(Citizen.Await(promise.first({ dans(20, 'lente'), dans(10, 'rapide') })))
            print(table.concat(Citizen.Await(promise.map({ 1, 2, 3 }, function(n) return dans(10, n * 10) end)), ','))
            print(pcall(Citizen.Await, promise.all({ dans(10, 'bonne'), dans(20, 'mauvaise', true) })))
            print(Citizen.Await(promise.new(function(q) q:resolve('tout de suite') end)))
        end)
        "#,
        "",
    );
    b.launch_client_alone();
    for _ in 0..12 {
        b.advance(10);
    }
    let l = b.lines();
    assert_eq!(l.len(), 8, "{l:#?}");
    assert_eq!(l[0], "[sp-a] 41\t3\t3\t4\treprise");
    assert!(l[1].starts_with("[sp-a] false\t") && l[1].ends_with("cassée"), "{}", l[1]);
    assert_eq!(&l[2..6], ["[sp-a] du dedans", "[sp-a] a,b,c\t0", "[sp-a] rapide", "[sp-a] 10,20,30"]);
    assert!(l[6].starts_with("[sp-a] false\ttable: "), "{}", l[6]);
    assert_eq!(l[7], "[sp-a] tout de suite");
}

/// Un vecteur rangé dans une table globale, lu par `Table.champ.y`.
#[test]
fn a_vector_in_a_global_table_keeps_its_fields() {
    let mut b = Bench::new();
    b.simple(
        "sp-v",
        r#"
        Lieux = { depart = vector3(1.5, 2.5, 3.5), liste = { vector3(4, 5, 6) } }
        print(Lieux.depart.y, Lieux.depart.z, Lieux.liste[1].x)
        local l = Lieux.depart
        print(l.y)
        Citizen.CreateThread(function()
            Wait(0)
            print(Lieux.depart.y, #Lieux.liste)
            Lieux.depart = vector3(7, 8, 9)
            print(Lieux.depart.y)
        end)
        "#,
        "",
    );
    b.launch_client_alone();
    b.rounds(3);
    let l = b.lines();
    assert_eq!(l, ["[sp-v] 2.5\t3.5\t4", "[sp-v] 2.5", "[sp-v] 2.5\t1", "[sp-v] 8"], "{l:#?}");
}

/// Le même vecteur, copié d'une ressource à l'autre : par un export, puis par un événement.
#[test]
fn a_vector_inside_a_table_survives_exports_and_events() {
    let mut b = Bench::new();
    b.simple("sp-lieux", r#"
        Lieux = { depart = vector3(1.5, 2.5, 3.5) }
        exports('lieux', function() return Lieux end)
        AddEventHandler('sp:lieux', function(t) print(type(t.depart), t.depart and t.depart.y) end)
    "#, "");
    b.simple("sp-lire", r#"
        Citizen.CreateThread(function()
            Wait(0)
            local t = exports['sp-lieux']:lieux()
            print(type(t.depart), t.depart.y)
            TriggerEvent('sp:lieux', { depart = vector3(4, 5, 6) })
        end)
    "#, "");
    b.launch_client_alone();
    b.rounds(4);
    let l = b.lines();
    assert_eq!(l, ["[sp-lire] vector\t2.5", "[sp-lieux] vector\t5"], "{l:#?}");
}

/// La table dans un fichier, réécrite dans un fil d'un autre par un vecteur calculé.
#[test]
fn a_global_vector_path_follows_a_computed_replacement() {
    let mut b = Bench::new();
    b.resource("sp-sim", "server_scripts { 'stubs.lua', 'run.lua' }", &[
        ("stubs.lua", "Sim = { ped = vector3(500, 500, 30), car = vector3(0, 0, 14), seated = false }\n"),
        ("run.lua", r#"
            local function track(d) return vector3(d, -34.5, 2) end
            CreateThread(function()
                Wait(0)
                Sim.car = track(10)
                local car, sim = Sim.car, Sim
                print('a', Sim.car.y, sim.car.y, car.y)
                local A, dir = vector3(1, 2, 3), vector3(0, 1, 0)
                Sim.car = A - dir * 3
                print('b', Sim.car.y, #(Sim.ped - Sim.car) > 1)
            end)
        "#),
    ]);
    b.launch();
    b.rounds(3);
    assert_eq!(b.lines(), ["[sp-sim/server] a\t-34.5\t-34.5\t-34.5", "[sp-sim/server] b\t-1\ttrue"]);
}
