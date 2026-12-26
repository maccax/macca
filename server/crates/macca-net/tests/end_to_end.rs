//! Le jeu en Mode Multiplayer, sans le jeu : la couche côté client avec un faux hôte, sur la liaison, et le vrai
//! `macca-net.exe` relié en QUIC à un serveur d'essai sur 127.0.0.1. L'arrivée, les événements, un `restart` depuis la
//! console du joueur, une clé fausse, un serveur injoignable ou arrêté, un `macca-net` tué.

mod shared;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use shared::{DELAY, DEV_RIGHTS, FakeGame, Lines, TestServer, write};
use macca_link::Kind;
use macca_link::memory::Process;
use macca_link::frames::Step;

fn client_lua(version: u32) -> String {
    format!(
        "print('client', 'version', {version}, Lib.nom)\n\
         RegisterNetEvent('essai-contenu:pong', function(v) print('pong', v) end)\n\
         CreateThread(function() TriggerServerEvent('essai-contenu:ping', {version}) end)\n"
    )
}

/// Le dossier du serveur d'essai : `test-lib` (un script partagé, un script serveur) et `test-content` (le script de
/// la lib, un script client, un script serveur qui répond au ping).
fn folder(data: &Path) {
    write(data, "server.cfg", b"setr networkTest_color bleu\nensure essai-lib\nensure essai-contenu\n");
    write(
        data,
        "resources/[essais]/essai-lib/fxmanifest.lua",
        b"fx_version 'cerulean'\nshared_script 'lib.lua'\nserver_script 'sv_lib.lua'\n",
    );
    write(data, "resources/[essais]/essai-lib/lib.lua", b"Lib = { nom = 'lib' }\n");
    write(data, "resources/[essais]/essai-lib/sv_lib.lua", b"local s = 'SECRET-LIB-SERVEUR'\n");
    write(
        data,
        "resources/[essais]/essai-contenu/fxmanifest.lua",
        b"fx_version 'cerulean'\nshared_script '@essai-lib/lib.lua'\nclient_script 'cl.lua'\n\
          server_script 'sv.lua'\n",
    );
    write(data, "resources/[essais]/essai-contenu/cl.lua", client_lua(1).as_bytes());
    write(
        data,
        "resources/[essais]/essai-contenu/sv.lua",
        b"RegisterNetEvent('essai-contenu:ping', function(v) print('ping de', source, v) \
          TriggerClientEvent('essai-contenu:pong', source, v) end)\n\
          AddEventHandler('playerDropped', function(raison) print('part', source, raison) end)\n",
    );
}

/// Sur le disque du joueur, rien ne se lit : ni un mot du code reçu, ni un nom de fichier ou de ressource. Rend le nombre de fichiers regardés.
fn nothing_readable(folder: &Path) -> usize {
    let mut seen = 0;
    for f in std::fs::read_dir(folder).unwrap().flatten() {
        let path = f.path();
        if path.is_dir() {
            seen += nothing_readable(&path);
            continue;
        }
        let (name, bytes) = (path.display().to_string(), std::fs::read(&path).unwrap());
        for word in ["TriggerServerEvent", "essai-", "client_script", ".lua", "loadscreen", "<h1>"] {
            assert!(!name.contains(word) && !bytes.windows(word.len()).any(|w| w == word.as_bytes()), "« {word} » se lit dans {name}");
        }
        seen += 1;
    }
    seen
}

#[test]
fn fake_game_plays_on_server_through_macca_net() {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve) = (d.path().join("data"), d.path().join("reserve"));
    folder(&data);
    let s = TestServer::launch(&data, DEV_RIGHTS);
    let start = Instant::now();
    let mut game = FakeGame::launch(&s.address.to_string(), &s.key.to_string(), &reserve);

    // Les étapes : la connexion, le téléchargement, prêt.
    game.wait_step("la connexion", |e| matches!(e, Step::Connection { .. }));
    let ready = game.wait_step("prêt", |e| matches!(e, Step::Ready { .. }));
    println!("prêt en {:.0} ms : {ready:?}", start.elapsed().as_secs_f64() * 1000.0);
    assert!(matches!(ready, Step::Ready { resources: 2, .. }), "{ready:?}");
    assert!(game.steps.lock().unwrap().iter().any(|e| matches!(e, Step::Download { .. })));

    // L'arrivée : la couche naît, se présente, ses ressources démarrent sur les fichiers reçus ; les événements dans
    // les deux sens (ping du client au serveur, pong du serveur au client).
    game.lines.wait("[essai-contenu] client\tversion\t1\tlib");
    s.lines.wait("ping de\t1\t1");
    game.lines.wait("[essai-contenu] pong\t1");
    println!("arrivée et premier aller-retour en {:.0} ms", start.elapsed().as_secs_f64() * 1000.0);

    // `restart` tapé à la console du joueur : il part au serveur, qui a les droits ; la ressource redémarre chez le
    // joueur sur son nouveau code (le seul fichier changé repasse par macca-net).
    write(&data, "resources/[essais]/essai-contenu/cl.lua", client_lua(2).as_bytes());
    game.command("restart essai-contenu");
    game.lines.wait("[essai-contenu] client\tversion\t2\tlib");
    game.lines.wait("[essai-contenu] pong\t2");
    assert_eq!(game.lines.count("client\tversion\t1"), 1, "{:#?}", game.lines.all());
    assert_eq!(game.lines.count("access denied"), 0, "{:#?}", game.lines.all());

    // Le joueur quitte : macca-net ferme la connexion (« Exiting ») et s'en va.
    let pid = game.link.pid_net().unwrap();
    let net = Process::open(pid).unwrap();
    game.stop();
    drop(game);
    s.lines.wait("part\t1\tExiting");
    let start = Instant::now();
    while !net.finished() {
        assert!(start.elapsed() < Duration::from_secs(3), "macca-net est encore là");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(nothing_readable(&reserve) >= 5, "les fichiers reçus sont là");
}

/// Sur le vrai `macca-server.exe`, construit à côté de `macca-net.exe` (`cargo build --offline -p macca-server`) :
/// `cargo test --offline -p macca-net true_macca_server -- --ignored --nocapture`.
#[test]
#[ignore]
fn fake_game_plays_on_real_macca_server() {
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Command, Stdio};
    let program = PathBuf::from(env!("CARGO_BIN_EXE_macca-net")).with_file_name(format!("macca-server{}", std::env::consts::EXE_SUFFIX));
    let missing = format!("le programme serveur manque : cargo build --offline -p macca-server ({})", program.display());
    assert!(program.is_file(), "{missing}");
    let d = tempfile::tempdir().unwrap();
    let (data, reserve) = (d.path().join("data"), d.path().join("reserve"));
    folder(&data);
    write(&data, "server.cfg", format!("ensure essai-lib\nensure essai-contenu\n{DEV_RIGHTS}").as_bytes());
    let mut server = Command::new(&program)
        .args(["--no-watchdog", "--data"])
        .arg(&data)
        .args(["+exec", "server.cfg", "+set", "network_port", "0"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut console = server.stdin.take().unwrap();
    let lines = Lines(Arc::new(Mutex::new(Vec::new())));
    let (copy, output) = (lines.clone(), server.stdout.take().unwrap());
    std::thread::spawn(move || {
        for l in BufReader::new(output).lines().map_while(Result::ok) {
            copy.record(l);
        }
    });
    // « Réseau : à l'écoute sur 127.0.0.1:<port> (QUIC). Les joueurs le rejoignent par son adresse. Sa clé publique : <clé> »
    let listen = lines.wait("(QUIC)");
    let address = listen.split_whitespace().find(|m| m.starts_with("127.0.0.1:")).unwrap().to_owned();
    let key = listen.split(|c: char| !c.is_ascii_hexdigit()).find(|m| m.len() == 64).unwrap().to_owned();
    println!("macca-server écoute sur {address}, clé {key}");

    let start = Instant::now();
    let game = FakeGame::launch(&address, &key, &reserve);
    game.wait_step("prêt", |e| matches!(e, Step::Ready { .. }));
    game.lines.wait("[essai-contenu] client\tversion\t1\tlib");
    game.lines.wait("[essai-contenu] pong\t1");
    println!("arrivée et premier aller-retour en {:.0} ms", start.elapsed().as_secs_f64() * 1000.0);
    // `status` à la console du serveur : le joueur, et le contenu qui lui a été remis.
    writeln!(console, "status").unwrap();
    println!("status : {}", lines.wait_any(&["ressources : manifeste", "resources: list"]));
    // `restart` tapé à la console F8 du joueur, permis par les lignes de développement.
    write(&data, "resources/[essais]/essai-contenu/cl.lua", client_lua(2).as_bytes());
    game.command("restart essai-contenu");
    game.lines.wait("[essai-contenu] client\tversion\t2\tlib");
    game.lines.wait("[essai-contenu] pong\t2");
    drop(game);
    lines.wait("part\t1\tExiting");
    writeln!(console, "quit").unwrap();
    let end = Instant::now();
    while server.try_wait().unwrap().is_none() {
        assert!(end.elapsed() < DELAY, "macca-server ne s'arrête pas");
        std::thread::sleep(Duration::from_millis(20));
    }
    for l in lines.all().iter().filter(|l| l.contains("essai-contenu") || l.contains("ping de") || l.contains("part")) {
        println!("serveur : {l}");
    }
}

#[test]
fn key_fake_is_refused_and_told_at_game() {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve) = (d.path().join("data"), d.path().join("reserve"));
    folder(&data);
    let s = TestServer::launch(&data, "");
    let game = FakeGame::launch(&s.address.to_string(), &"11".repeat(32), &reserve);
    let e = game.wait_step("le refus", |e| matches!(e, Step::Refusal { .. }));
    assert!(matches!(&e, Step::Refusal { kind: Kind::ContentKey, reason } if reason.contains("server key")), "{e:?}");
    // Rien n'a été reçu ni démarré.
    std::thread::sleep(Duration::from_millis(200));
    assert!(game.layer.get().is_none());
}

/// Le serveur joue sur une autre version du jeu : dit tout de suite, avant de rien télécharger.
#[test]
fn another_game_version_is_refused_before_the_download() {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve) = (d.path().join("data"), d.path().join("reserve"));
    folder(&data);
    let settings = macca_network::Settings { game_version: "pc-1.1".into(), ..Default::default() };
    let s = TestServer::launch_with(&data, "", settings);
    let game = FakeGame::launch(&s.address.to_string(), &s.key.to_string(), &reserve);
    let e = game.wait_step("le refus", |e| matches!(e, Step::Refusal { .. }));
    assert!(matches!(&e, Step::Refusal { kind: Kind::Version, reason } if reason.contains("pc-1.1")), "{e:?}");
    assert!(game.layer.get().is_none() && !s.lines.all().iter().any(|l| l.contains("connecté")), "rien n'a été reçu");
}

#[test]
fn server_unreachable_is_told_to_game() {
    // Un port libre, où personne n'écoute.
    let free = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let d = tempfile::tempdir().unwrap();
    let back = d.path().join("return.json");
    let game = FakeGame::launch_with(&free.to_string(), &"22".repeat(32), &d.path().join("reserve"), Some(back.clone()));
    let e = game.wait_step("le refus", |e| matches!(e, Step::Refusal { .. }));
    assert!(matches!(e, Step::Refusal { kind: Kind::Unreachable, .. }), "{e:?}");
    // Écrit avant que le jeu ne l'apprenne : fermé, il laisse au lanceur de quoi le dire.
    let text = std::fs::read_to_string(back).unwrap();
    assert!(text.contains("\"next\": \"error\"") && text.contains("\"kind\": \"unreachable\""), "{text}");
    // Une adresse illisible, de même.
    let game = FakeGame::launch("pas une adresse", &"22".repeat(32), &d.path().join("reserve"));
    let e = game.wait_step("le refus", |e| matches!(e, Step::Refusal { .. }));
    assert!(matches!(e, Step::Refusal { kind: Kind::Address, .. }), "{e:?}");
}

#[test]
fn server_stop_is_told_to_game() {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve) = (d.path().join("data"), d.path().join("reserve"));
    folder(&data);
    let mut s = TestServer::launch(&data, "");
    let game = FakeGame::launch(&s.address.to_string(), &s.key.to_string(), &reserve);
    game.lines.wait("[essai-contenu] pong\t1");
    s.stop();
    let e = game.wait_step("la coupure", |e| matches!(e, Step::Cut { .. }));
    assert!(matches!(e, Step::Cut { kind: Kind::Stop | Kind::Lost, .. }), "{e:?}");
    // La couche l'a appris : ses ressources s'arrêtent, la raison est dite.
    game.lines.wait("kicked by the server");
}

/// Refusé à l'entrée par une ressource, dans sa langue : le lanceur l'apprend comme un refus, pas comme une expulsion.
#[test]
fn a_player_refused_at_the_door_is_told_so() {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve, back) = (d.path().join("data"), d.path().join("reserve"), d.path().join("return.json"));
    folder(&data);
    let refuses = b"AddEventHandler('playerConnecting', function(_, refuse) refuse('guests only, ' .. GetPlayerLanguage(source)) CancelEvent() end)\n";
    write(&data, "resources/[essais]/essai-contenu/sv.lua", refuses);
    // L'écran de chargement du serveur se montre à la porte : lui seul.
    write(&data, "server.cfg", b"ensure essai-lib\nensure essai-contenu\nensure essai-ecran\n");
    write(&data, "resources/[essais]/essai-ecran/manifest.lua", b"loadscreen 'index.html'\nfiles { 'index.html' }\n");
    write(&data, "resources/[essais]/essai-ecran/index.html", b"<h1>Bienvenue</h1>");
    let s = TestServer::launch(&data, "");
    let game = FakeGame::launch_with(&s.address.to_string(), &s.key.to_string(), &reserve, Some(back.clone()));
    let e = game.wait_step("la coupure", |e| matches!(e, Step::Cut { .. }));
    assert!(matches!(&e, Step::Cut { kind: Kind::Refused, reason } if reason == "guests only, pt"), "{e:?}");
    let said = std::fs::read_to_string(&back).unwrap();
    assert!(said.contains(r#""next": "kicked""#) && said.contains(r#""kind": "refused""#), "{said}");
    assert!(!s.lines.all().iter().any(|l| l.contains("ping de")), "il n'a rien joué");
    assert_eq!(game.given.lock().unwrap().clone(), ["essai-ecran"], "à la porte, le jeu n'a que l'écran de chargement");
    assert!(nothing_readable(&reserve) >= 7, "tout est là, et rien ne se lit");
}

#[test]
fn macca_net_killed_is_seen_and_told_by_game() {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve) = (d.path().join("data"), d.path().join("reserve"));
    folder(&data);
    let s = TestServer::launch(&data, "");
    let game = FakeGame::launch(&s.address.to_string(), &s.key.to_string(), &reserve);
    game.lines.wait("[essai-contenu] pong\t1");
    let killed = Instant::now();
    assert!(game.link.kill_net());
    let e = game.wait_step("la coupure", |e| matches!(e, Step::Cut { .. }));
    assert!(matches!(e, Step::Cut { kind: Kind::Link, .. }), "{e:?}");
    println!("macca-net tué : vu par le jeu en {:.0} ms", killed.elapsed().as_secs_f64() * 1000.0);
    assert!(killed.elapsed() < Duration::from_secs(2), "{:?}", killed.elapsed());
    game.lines.wait("connection lost: the network program (macca-net) stopped");
    // Le serveur, lui, ne voit le joueur partir que par l'expiration de la connexion : macca-net n'a rien pu dire.
    drop(s);
}
