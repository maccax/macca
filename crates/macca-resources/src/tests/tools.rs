//! Les petits outils de toute ressource : convars, json, msgpack, vecteurs, empreintes, fichiers, bac à sable.

use super::Bench;

#[test]
fn replication_and_convars() {
    let mut b = Bench::new();
    let read = r#"
        function Lire()
            print(GetConvar('sp:langue', 'défaut'), GetConvar('secret', 'défaut'), GetConvar('absente', 'défaut'),
                GetConvarInt('sp:places', 7), GetConvarInt('sp:langue', 7), GetConvarInt('absente', 7),
                GetConvarBool('sp:vrai', false), GetConvarFloat('sp:reel', 0.5))
        end
    "#;
    let change = "RegisterCommand('changer', function()\n\
                       SetConvarReplicated('sp:langue', 'en')\n\
                       SetConvar('secret', 'z')\n\
                   end)";
    b.simple("sp-a", read, &format!("{read}\n{change}"));
    b.write(
        "resources.cfg",
        "setr sp:langue fr\nsetr sp:places 48\nsetr sp:vrai true\nsetr sp:reel 1.25\nset secret \"a b\"\nensure sp-a\n",
    );
    b.launch();
    b.server_side::<()>("sp-a", "Lire()");
    b.client_side::<()>("sp-a", "Lire()");
    assert_eq!(
        b.lines(),
        [
            "[sp-a/server] fr\ta b\tdéfaut\t48\t7\t7\ttrue\t1.25",
            // Le client ne voit que les convars répliquées (setr).
            "[sp-a] fr\tdéfaut\tdéfaut\t48\t7\t7\ttrue\t1.25",
        ]
    );
    // Changées en partie : celle qui est répliquée arrive au client, l'autre non. La console aussi pose une convar.
    b.server_command("changer");
    b.server_command("setr sp:places 64");
    b.rounds(2);
    b.client_side::<()>("sp-a", "Lire()");
    assert_eq!(b.lines(), ["[sp-a] en\tdéfaut\tdéfaut\t64\t7\t7\ttrue\t1.25"]);
    assert!(b.client_side::<bool>("sp-a", "return SetConvar == nil and SetConvarReplicated == nil"));
}

#[test]
fn msgpack_and_json() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        print(json.encode({ 1, 'deux', true }), json.encode({}), json.encode({ a = { b = 1.5 } }),
            json.encode(vector3(1, 2, 3)))
        print(json.encode({ b = 1, a = { 2 } }, { indent = true, sort_keys = true }))
        local t = json.decode('{"nom":"Alice","liste":[1,2.5,null,"x"],"vide":[],"sous":{"ok":true}}')
        print(t.nom, #t.liste, math.type(t.liste[1]), t.liste[2], t.liste[3], t.liste[4], #t.vide, t.sous.ok)
        print(json.decode('{"cassé"'))
        print(json.decode(12))
        print(pcall(json.encode, { f = print }))
        local octets = msgpack.pack('a', 7, { x = vector2(1, 2) }, nil)
        print(type(octets), #octets)
        local a, n, v, rien = msgpack.unpack(octets)
        print(a, n, type(v.x), v.x.y, rien, select('#', msgpack.unpack(octets)))
        print(pcall(msgpack.unpack, 'pas du msgpack \xc1'))
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(l[0], "[sp-a] [1,\"deux\",true]\t[]\t{\"a\":{\"b\":1.5}}\t{\"x\":1.0,\"y\":2.0,\"z\":3.0}");
    assert_eq!(
        &l[1..7],
        ["[sp-a] {", "[sp-a]     \"a\": [", "[sp-a]         2", "[sp-a]     ],", "[sp-a]     \"b\": 1", "[sp-a] }"]
    );
    assert_eq!(l[7], "[sp-a] Alice\t4\tinteger\t2.5\tnil\tx\t0\ttrue");
    assert!(l[8].starts_with("[sp-a] nil\tJSON:"), "{}", l[8]);
    assert!(l[9].starts_with("[sp-a] nil\tjson.decode: a string is expected"), "{}", l[9]);
    assert!(l[10].contains("false") && l[10].contains("json.encode: cannot copy a function here"), "{}", l[10]);
    // 'a' (2 octets), 7 (1), la table d'un champ (1 + 2 + le vecteur de 18), nil (1).
    assert_eq!(l[11], "[sp-a] string\t25");
    // Luau : `type` d'un vector2 est 'table' ; 2.0 s'écrit 2.
    assert_eq!(l[12], "[sp-a] a\t7\ttable\t2\tnil\t4");
    assert!(l[13].contains("false") && l[13].contains("msgpack.unpack:"), "{}", l[13]);
}

#[test]
fn vectors() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        local v = vector3(1, 2, 3)
        print(v, v.x, v.y, v.z, v.w, math.type(v.x), type(v), type({}), type(vector2(0, 0)), type(vec4(1, 2, 3, 4)))
        print(#vector3(3, 4, 0), #vector2(3, 4), #(vector3(1, 1, 1) - vector3(1, 1, 1)))
        print(v + vector3(1, 1, 1), v - vector3(1, 1, 1), v * 2, 2 * v, v / 2, -v, v * vector3(2, 2, 2))
        print(v == vector3(1, 2, 3), v == vector3(1, 2, 4), v ~= vector3(1, 2, 3), vector2(1, 2) == vector3(1, 2, 0))
        print(v.xy, v.zyx, vector4(1, 2, 3, 4).xyz, vector4(1, 2, 3, 4).w, v.xw)
        print(vector3(v.xy, 9), vector4(v, 0.5), vector3(vector4(1, 2, 3, 4)), vector3(5), vector3(), vec(1, 2),
            vec3(1, 2, 3) == v)
        print(norm(vector3(0, 3, 4)), norm(vector3(0, 0, 0)))
        print(pcall(function() v.x = 5 end))
        print(pcall(function() return v + vector2(1, 2) end))
        print(pcall(vector3, 'a', 2, 3))
        print(pcall(vec, 1))
        local distance = #(vector3(10, 0, 0) - vector3(7, 4, 0))
        print(distance, distance < 5.1)
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    // Luau : vector3 est le vecteur natif (`type` 'vector'), vector2 et vector4 des tables ; un seul genre de nombre,
    // 1.0 s'écrit 1.
    assert_eq!(l[0], "[sp-a] vector3(1.0, 2.0, 3.0)\t1\t2\t3\tnil\tinteger\tvector\ttable\ttable\ttable");
    assert_eq!(l[1], "[sp-a] 5\t5\t0");
    assert_eq!(
        l[2],
        "[sp-a] vector3(2.0, 3.0, 4.0)\tvector3(0.0, 1.0, 2.0)\tvector3(2.0, 4.0, 6.0)\tvector3(2.0, 4.0, 6.0)\t\
         vector3(0.5, 1.0, 1.5)\tvector3(-1.0, -2.0, -3.0)\tvector3(2.0, 4.0, 6.0)"
    );
    assert_eq!(l[3], "[sp-a] true\tfalse\tfalse\tfalse");
    assert_eq!(l[4], "[sp-a] vector2(1.0, 2.0)\tvector3(3.0, 2.0, 1.0)\tvector3(1.0, 2.0, 3.0)\t4\tnil");
    assert_eq!(
        l[5],
        "[sp-a] vector3(1.0, 2.0, 9.0)\tvector4(1.0, 2.0, 3.0, 0.5)\tvector3(1.0, 2.0, 3.0)\tvector3(5.0, 5.0, 5.0)\t\
         vector3(0.0, 0.0, 0.0)\tvector2(1.0, 2.0)\ttrue"
    );
    assert_eq!(l[6], "[sp-a] vector3(0.0, 0.6, 0.8)\tvector3(0.0, 0.0, 0.0)");
    // Le vecteur natif de Luau ne se modifie pas : c'est la machine qui le dit.
    assert!(l[7].contains("false") && l[7].contains("sp-a/cl.lua:11: attempt to index vector with 'x'"), "{}", l[7]);
    assert!(l[8].contains("false") && l[8].contains("a vector of the same size"), "{}", l[8]);
    assert!(l[9].contains("vector3: numbers or vectors are expected, got string"), "{}", l[9]);
    assert!(l[10].contains("vec: two, three, or four numbers"), "{}", l[10]);
    assert_eq!(l[11], "[sp-a] 5\ttrue");
}

#[test]
fn hashes_and_accents_grave() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        "print(GetHashKey('adder'), GetHashKey('ADDER'), joaat('mp_m_freemode_01'), `adder`,\n\
             `adder` == GetHashKey('adder'))\n\
         local modeles = { [`adder`] = 'voiture' }\n\
         print(modeles[GetHashKey('adder')], 'un `accent` dans un texte reste')",
        "",
    );
    b.launch_client_alone();
    assert_eq!(
        b.lines(),
        [
            "[sp-a] -1216765807\t-1216765807\t1885233650\t-1216765807\ttrue",
            "[sp-a] voiture\tun `accent` dans un texte reste",
        ]
    );
}

/// Un script ajoute ses fonctions aux bibliothèques, comme bien des menus ; celles d'une autre ressource ne bougent pas.
#[test]
fn a_script_adds_its_own_functions_to_the_libraries() {
    let mut b = Bench::new();
    let code = r#"
        function math.round(x) return math.floor(x + 0.5) end
        function string.starts(text, start) return text:sub(1, #start) == start end
        function table.clone2(t) local r = {} for k, v in pairs(t) do r[k] = v end return r end
        print(math.round(2.6), ('garage'):starts('gar'), #table.clone2({ 1, 2, 3 }))
    "#;
    b.simple("sp-a", code, "");
    b.simple("sp-b", "print(table.clone2, string.starts)", "");
    b.launch_client_alone();
    assert_eq!(b.lines(), ["[sp-a] 3\ttrue\t3", "[sp-b] nil\tnil"]);
}

#[test]
fn bac_at_sandbox() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        print(io, package, dofile, loadfile, string.dump, os.execute, os.exit, os.getenv, os.remove, os.rename)
        print(debug.sethook, debug.getregistry, debug.setupvalue, debug.getupvalue, debug.setmetatable)
        print(type(os.time()), type(os.clock()), type(os.date('%Y')), os.difftime(10, 4))
        print(load('return 1 + 1')(), load('return x', 'morceau', 't', { x = 'env' })())
        -- Du code compilé (l'en-tête de Lua) : refusé, seul le texte se charge.
        print(load('\27Lua\84\0\25\147\r\n\26\n'))
        print(type(debug.traceback()), debug.traceback('message'):match('^message\nstack traceback:') ~= nil,
            debug.traceback(12))
        local function ici() return debug.getinfo(1) end
        local i = ici()
        print(i.short_src, i.currentline, i.what, debug.getinfo(print).what, debug.getinfo(99))
        print('une\nligne', '^1rouge^7 et ^3jaune')
        Citizen.Trace('trace\n')
        "#,
        "",
    );
    b.launch_client_alone();
    let l = b.lines();
    assert_eq!(l[0], "[sp-a] nil\tnil\tnil\tnil\tnil\tnil\tnil\tnil\tnil\tnil");
    assert_eq!(l[1], "[sp-a] nil\tnil\tnil\tnil\tnil");
    // Luau n'a qu'un genre de nombre : 6.0 s'écrit 6.
    assert_eq!(l[2], "[sp-a] number\tnumber\tstring\t6");
    assert_eq!(l[3], "[sp-a] 2\tenv");
    assert!(l[4].starts_with("[sp-a] nil\t") && l[4].contains("attempt to load a binary chunk"), "{}", l[4]);
    assert_eq!(l[5], "[sp-a] string\ttrue\t12");
    // (`print` est écrit en Lua dans le prélude : « Lua », pas « C ».)
    assert_eq!(l[6], "[sp-a] sp-a/cl.lua\t10\tLua\tLua\tnil");
    assert_eq!(&l[7..], ["[sp-a] une", "[sp-a] ligne\trouge et jaune", "[sp-a] trace"]);
}

/// `require` : un fichier exécuté une fois par ressource, sa valeur gardée ; un nom à points, à barres, ou le fichier d'une autre ressource. Ses défauts se disent, et ne restent pas.
#[test]
fn a_script_in_several_files() {
    let mut b = Bench::new();
    let main = r#"
        local money, same = require 'modules.money', require 'modules/money.lua'
        money.add(5)
        print(money == same, same.held(), select('#', require 'modules.money'), require 'modules.nothing')
        print(require('@sp-lib/tools.text').shout('hello'))
        local function why(name) return select(2, pcall(require, name)) end
        print(why('modules.absent'))
        print(why('modules.broken'))
        print(why('modules.broken'))
        print(why('modules.left'))
        print(why(5))
        CreateThread(function() print('first', require 'modules.slow') end)
        CreateThread(function() print('second', require 'modules.slow') end)
    "#;
    b.resource(
        "sp-a",
        "files { 'modules/*.lua' }\nclient_script 'cl.lua'\nserver_script 'cl.lua'",
        &[
            ("cl.lua", main),
            ("modules/money.lua", "local held = 0 print('loaded', ...) return { add = function(n) held = held + n end, held = function() return held end }, 'lost'"),
            ("modules/nothing.lua", ""),
            ("modules/broken.lua", "\nlocal x = nil\nreturn x.y"),
            ("modules/left.lua", "return require 'modules.right'"),
            ("modules/right.lua", "return require 'modules.left'"),
            ("modules/slow.lua", "print('slow once') Wait(0) return 'ready'"),
        ],
    );
    b.resource("sp-lib", "files { 'tools/*.lua' }", &[("tools/text.lua", "return { shout = function(s) return s:upper() end }")]);
    b.launch();
    b.rounds(4);
    let all = b.lines();
    for (side, hint) in [("sp-a]", " (on the client, list it in files { })"), ("sp-a/server]", "")] {
        let said: Vec<&str> = all.iter().filter_map(|l| l.split_once(side)).map(|l| l.1.trim()).filter(|l| !l.contains("LoadResourceFile")).collect();
        let expected = [
            "loaded\tmodules.money".to_owned(),
            "true\t5\t1\ttrue".to_owned(),
            "HELLO".to_owned(),
            format!("require: no file 'modules/absent.lua' in 'sp-a'{hint}"),
            "sp-a/modules/broken.lua:3: attempt to index nil with 'y'".to_owned(),
            "sp-a/modules/broken.lua:3: attempt to index nil with 'y'".to_owned(),
            "require: 'modules.left' asks for itself, directly or through another file".to_owned(),
            "require: a string is expected, got number".to_owned(),
            "slow once".to_owned(),
            "first\tready".to_owned(),
            "second\tready".to_owned(),
        ];
        assert_eq!(said.len(), expected.len(), "{all:#?}");
        // Une erreur dit aussi sa ligne : la fin seule compte.
        assert!(said.iter().zip(&expected).all(|(s, e)| s.ends_with(e.as_str())), "{side} {said:#?}");
    }
}

#[test]
fn resource_files() {
    let mut b = Bench::new();
    let read = r#"
        function Lire(...) print(LoadResourceFile(...)) end
    "#;
    b.resource(
        "sp-a",
        "files { 'donnees/*.json' }\nclient_script 'cl.lua'\nserver_script 'sv.lua'",
        &[("cl.lua", read), ("sv.lua", read), ("donnees/reglages.json", "{\"a\":1}"), ("prive/secret.txt", "secret")],
    );
    b.resource("sp-b", "files { 'ouvert.txt' }", &[("ouvert.txt", "chez b")]);
    b.write("hors.txt", "hors des ressources");
    b.launch();
    for code in [
        "Lire('sp-a', 'donnees/reglages.json')",
        "Lire('sp-a', 'Donnees\\\\Reglages.JSON')",
        "Lire('sp-b', 'ouvert.txt')",
        "Lire('sp-a', 'prive/secret.txt')",
        "Lire('sp-a', 'absent.txt')",
        "Lire('absente', 'x.txt')",
        "Lire('sp-a', '../hors.txt')",
        "Lire('sp-a', 'donnees/../../hors.txt')",
        "Lire('sp-a', 'C:/Windows/win.ini')",
        "Lire('sp-a', '/etc/passwd')",
    ] {
        b.server_side::<()>("sp-a", code);
        b.client_side::<()>("sp-a", code);
    }
    let l = b.lines();
    let from_script = |x: &&String| x.starts_with("[sp-a") && !x.contains("LoadResourceFile");
    let (server, client): (Vec<&String>, Vec<&String>) =
        l.iter().filter(from_script).partition(|x| x.contains("/server]"));
    let read = |v: &[&String]| -> Vec<String> {
        v.iter().map(|x| x.split("] ").nth(1).unwrap_or("").to_owned()).collect()
    };
    // Le serveur lit tout fichier d'une ressource ; rien hors de son dossier, d'aucune façon.
    assert_eq!(read(&server), ["{\"a\":1}", "{\"a\":1}", "chez b", "secret", "nil", "nil", "nil", "nil", "nil", "nil"]);
    // Le client ne lit que ce que le manifeste lui donne (files, et ses scripts).
    assert_eq!(read(&client), ["{\"a\":1}", "{\"a\":1}", "chez b", "nil", "nil", "nil", "nil", "nil", "nil", "nil"]);
    assert!(l.iter().any(|x| x.contains("'prive/secret.txt' is not listed in files { } for sp-a")), "{l:#?}");
    assert!(l.iter().any(|x| x.contains("file '../hors.txt' in sp-a rejected")), "{l:#?}");

    // Écrire : côté serveur seulement, dans le dossier de la ressource seulement.
    assert!(b.client_side::<bool>("sp-a", "return SaveResourceFile == nil"));
    let write = "return SaveResourceFile('sp-a', 'sauvegardes/essai/partie.json', '{\"ok\":true}', -1), \
                  SaveResourceFile('sp-a', 'court.txt', 'abcdef', 3), SaveResourceFile('sp-a', '../dehors.txt', 'x'), \
                  SaveResourceFile('absente', 'x.txt', 'x'), LoadResourceFile('sp-a', 'court.txt')";
    let (a, c, d, e, reread): (bool, bool, bool, bool, String) = b.server_side("sp-a", write);
    assert_eq!((a, c, d, e, reread.as_str()), (true, true, false, false, "abc"));
    let written = std::fs::read_to_string(b.root().join("sp-a/sauvegardes/essai/partie.json")).unwrap();
    assert_eq!(written, "{\"ok\":true}");
    assert!(!b.root().join("dehors.txt").exists());
}

#[test]
fn global_state() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        "function Lire()\n\
             print(GlobalState.manche, GlobalState.meteo and GlobalState.meteo.nom, GlobalState.absente)\n\
         end",
        r#"
        GlobalState.manche = 1
        GlobalState.meteo = { nom = 'pluie', force = 0.5, centre = vector3(1, 2, 3) }
        print(GlobalState.manche, GlobalState.meteo.nom, type(GlobalState.meteo.centre), GlobalState.absente)
        -- Chaque lecture rend une copie : la changer ne change pas l'état.
        GlobalState.meteo.nom = 'soleil'
        print(GlobalState.meteo.nom)
        print(pcall(function() GlobalState.rappel = print end))
        RegisterCommand('suite', function()
            GlobalState:set('manche', 2, true)
            GlobalState.meteo = nil
        end)
        "#,
    );
    b.launch();
    let l = b.lines();
    // Luau : `type` d'un vector3 natif est 'vector'.
    assert_eq!(&l[..2], ["[sp-a/server] 1\tpluie\tvector\tnil", "[sp-a/server] pluie"]);
    let refusal = "GlobalState.rappel: cannot copy a function here";
    assert!(l[2].contains("false") && l[2].contains(refusal), "{}", l[2]);
    // Le client reçoit l'état à son arrivée, puis chaque changement.
    b.client_side::<()>("sp-a", "Lire()");
    assert_eq!(b.lines(), ["[sp-a] 1\tpluie\tnil"]);
    b.server_command("suite");
    b.rounds(2);
    b.client_side::<()>("sp-a", "Lire()");
    assert_eq!(b.lines(), ["[sp-a] 2\tnil\tnil"]);
    // Un joueur arrivé après reçoit l'état du moment.
    b.player_second();
    let engine = b.second.as_ref().unwrap().engine().clone();
    assert_eq!(engine.read_state("manche"), Some(crate::ScriptValue::Integer(2)));
    assert_eq!(engine.read_state("meteo"), None);
    // Le client lit, il n'écrit pas.
    let (ok, message): (bool, String) = b.client_side("sp-a", "return pcall(function() GlobalState.manche = 9 end)");
    assert!(!ok && message.contains("GlobalState can only be written on the server"), "{message}");
    // Une valeur est bornée comme un événement réseau ; une clé nombre se lit comme elle s'écrit.
    let too_many = "return pcall(function() GlobalState.gros = ('x'):rep(200000) end)";
    let (ok, message): (bool, String) = b.server_side("sp-a", too_many);
    assert!(!ok && message.contains("GlobalState.gros: 200") && message.contains("maximum 131072"), "{message}");
    assert_eq!(b.server_side::<String>("sp-a", "GlobalState[7] = 'sept' return GlobalState[7]"), "sept");
    assert_eq!(b.server_side::<Option<bool>>("sp-a", "return GlobalState.gros"), None);
}
