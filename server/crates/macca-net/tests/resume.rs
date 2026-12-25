//! Les trois cas d'une coupure, sans le jeu : le faux jeu et le vrai `macca-net.exe`, reliés à un serveur d'essai par
//! le simulateur de mauvais réseau. Une courte coupure reprend seule sans rien perdre ; au-delà du délai ou à l'arrêt
//! du serveur, la reconnexion est laissée au lanceur ; une expulsion dit sa raison, sans reconnexion.

mod shared;

use std::io::Write;
use std::path::Path;
use shared::program::Program;
use std::time::{Duration, Instant};

use shared::{FakeGame, Lines, TestServer, write};
use macca_link::Kind;
use macca_link::frames::Step;
use macca_network::Settings;
use macca_network::simulator::{Profile, Relay};

/// Le serveur d'essai de la reprise : une ressource qui compte ce qu'elle reçoit de chaque côté (un numéro manquant,
/// en double ou dans le désordre s'écrit « désordre »), avec ses commandes : `burst <n>` (le serveur envoie n numéros
/// à tous), `dehors <player> <reason>` (une expulsion) côté serveur, `send <n>` côté joueur.
fn folder(data: &Path) {
    write(data, "server.cfg", b"ensure essai-reprise\n");
    write(
        data,
        "resources/[essais]/essai-reprise/fxmanifest.lua",
        b"fx_version 'cerulean'\nclient_script 'cl.lua'\nserver_script 'sv.lua'\n",
    );
    write(
        data,
        "resources/[essais]/essai-reprise/cl.lua",
        b"local attendu = 1\n\
          RegisterNetEvent('essai-reprise:numero', function(n, total)\n\
            if n ~= attendu then print('desordre', n, attendu) end\n\
            attendu = n + 1\n\
            if n == total then print('recu', total) attendu = 1 end\n\
          end)\n\
          RegisterCommand('envoyer', function(_, args)\n\
            local total = tonumber(args[1]) or 100\n\
            for n = 1, total do TriggerServerEvent('essai-reprise:numero', n, total) end\n\
          end)\n\
          RegisterCommand('horloge', function(_, args)\n\
            TriggerServerEvent('essai-reprise:heure', args[1], GetNetworkTime() or -1)\n\
          end)\n\
          CreateThread(function() TriggerServerEvent('essai-reprise:bonjour') end)\n",
    );
    write(
        data,
        "resources/[essais]/essai-reprise/sv.lua",
        b"local attendus = {}\n\
          AddEventHandler('playerDropped', function(raison) print('part', source, raison) end)\n\
          RegisterNetEvent('essai-reprise:bonjour', function() print('bonjour de', source) end)\n\
          RegisterNetEvent('essai-reprise:numero', function(n, total)\n\
            local attendu = attendus[source] or 1\n\
            if n ~= attendu then print('desordre de', source, n, attendu) end\n\
            attendus[source] = n + 1\n\
            if n == total then print('recu de', source, total) attendus[source] = 1 end\n\
          end)\n\
          RegisterCommand('rafale', function(_, args)\n\
            local total = tonumber(args[1]) or 100\n\
            for n = 1, total do TriggerClientEvent('essai-reprise:numero', -1, n, total) end\n\
          end)\n\
          RegisterNetEvent('essai-reprise:heure', function(ref, ms)\n\
            print('horloge-' .. ref .. '=' .. (GetNetworkTime() - ms))\n\
          end)\n\
          RegisterCommand('dehors', function(_, args) DropPlayer(args[1], args[2] or 'dehors') end)\n",
    );
}

/// Ce que le jeu a laissé au lanceur, s'il a laissé quelque chose.
fn return_path(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// Attend que le jeu ait laissé son retour au lanceur.
fn wait_return(path: &Path) -> String {
    let start = Instant::now();
    loop {
        if let Some(t) = return_path(path) {
            return t;
        }
        assert!(start.elapsed() < Duration::from_secs(30), "rien n'est laissé au lanceur dans {}", path.display());
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// La console d'un serveur : celui de l'essai, ou le vrai programme.
trait Console {
    fn command(&mut self, line: &str);
    fn lines(&self) -> &Lines;
}

impl Console for TestServer {
    fn command(&mut self, line: &str) {
        TestServer::command(self, line);
    }

    fn lines(&self) -> &Lines {
        &self.lines
    }
}

/// Une coupure de `duration` pendant laquelle chaque côté envoie `total` numéros : la reprise, la même source (`1`),
/// pas de départ, tout arrive une fois et dans l'ordre, même au-delà de la rafale permise. Une coupure courte passe
/// par QUIC seul, sans reprise.
fn cut(server: &mut dyn Console, game: &FakeGame, relay: &Relay, duration: Duration, total: u32) {
    let cut = Instant::now();
    relay.cut(true);
    std::thread::sleep(Duration::from_millis(200));
    game.command(&format!("envoyer {total}"));
    server.command(&format!("rafale {total}"));
    std::thread::sleep(duration.saturating_sub(cut.elapsed()));
    relay.cut(false);
    let end = Instant::now();
    let from_player = format!("recu de\t1\t{total}");
    let from_server = format!("[essai-reprise] recu\t{total}");
    let start = Instant::now();
    while server.lines().count(&from_player) < 1 || game.lines.count(&from_server) < 1 {
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "après une coupure de {duration:?} : serveur {:#?}\njeu {:#?}",
            server.lines().all(),
            game.lines.all()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    println!(
        "coupure de {:.0} s : {total} numéros dans chaque sens, tous arrivés {:.2} s après la fin de la coupure",
        duration.as_secs_f64(),
        end.elapsed().as_secs_f64()
    );
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(server.lines().count(&from_player), 1, "chacun une fois");
    assert_eq!(game.lines.count(&from_server), 1, "chacun une fois");
    assert_eq!(server.lines().count("desordre"), 0, "{:#?}", server.lines().all());
    assert_eq!(game.lines.count("desordre"), 0, "{:#?}", game.lines.all());
    assert_eq!(server.lines().count("part\t"), 0, "pas de playerDropped : {:#?}", server.lines().all());
}

/// La différence inclut le transport local de la commande jusqu'au serveur.
fn clock_after_resume(server: &Lines, game: &FakeGame, seconds: u32) {
    let mut gaps = Vec::new();
    let start = Instant::now();
    for i in 0..10 {
        let tag = format!("{seconds}-{i}");
        let prefix = format!("horloge-{tag}=");
        game.command(&format!("horloge {tag}"));
        let line = server.wait(&prefix);
        let gap = line.split_once(&prefix).unwrap().1.trim().parse::<i64>().unwrap();
        gaps.push(gap);
        if gap.unsigned_abs() <= 100 {
            println!("Horloge après {seconds} s de coupure, serveur moins client en ms {gaps:?}, contrôle en {} ms", start.elapsed().as_millis());
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("horloge non recalée après une coupure de {seconds} s, écarts en ms {gaps:?}");
}

#[test]
fn outage_2_then_10_resumes_session_losing_nothing() {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve, return_file) = (d.path().join("data"), d.path().join("reserve"), d.path().join("retour.json"));
    folder(&data);
    let mut s = TestServer::launch(&data, "");
    let relay = Relay::launch(s.address, Profile::PERFECT, Profile::PERFECT, 21).unwrap();
    let game = FakeGame::launch_with(&relay.address().to_string(), &s.key.to_string(), &reserve, Some(return_file.clone()));
    s.lines.wait("bonjour de\t1");
    cut(&mut s, &game, &relay, Duration::from_secs(2), 150);
    cut(&mut s, &game, &relay, Duration::from_secs(10), 400);
    // Pendant la coupure de 10 s, le jeu a vu « Reconnexion… », puis la reprise.
    let steps = game.steps.lock().unwrap().clone();
    let reconnect = steps.iter().position(|e| *e == Step::Reconnect).expect("« Reconnexion… » dit au jeu");
    assert!(steps[reconnect..].contains(&Step::Resume), "{steps:?}");
    assert!(!steps.iter().any(|e| matches!(e, Step::Cut { .. })), "{steps:?}");
    assert_eq!(return_path(&return_file), None, "rien n'est laissé au lanceur");
}

#[test]
fn outage_more_long_closed_delay_session_and_request_reconnect() {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve, return_file) = (d.path().join("data"), d.path().join("reserve"), d.path().join("retour.json"));
    folder(&data);
    let network = Settings { resume_delay: Duration::from_secs(2), ..Settings::default() };
    let s = TestServer::launch_with(&data, "", network);
    let relay = Relay::launch(s.address, Profile::PERFECT, Profile::PERFECT, 22).unwrap();
    let address = relay.address().to_string();
    let game = FakeGame::launch_with(&address, &s.key.to_string(), &reserve, Some(return_file.clone()));
    s.lines.wait("bonjour de\t1");
    relay.cut(true);
    let cut = Instant::now();
    // Le départ, à la fin du délai (6 s sans nouvelles, puis 2 s de session).
    let part = s.lines.wait("part\t1\t");
    let seen = cut.elapsed();
    assert!(part.contains("connection timed out"), "{part}");
    assert!(seen >= Duration::from_secs(7) && seen < Duration::from_secs(20), "{seen:?}");
    // La coupure, dite au jeu, et la demande de reconnexion laissée au lanceur.
    let e = game.wait_step("la coupure", |e| matches!(e, Step::Cut { .. }));
    assert!(matches!(e, Step::Cut { kind: Kind::Lost, .. }), "{e:?}");
    let text = wait_return(&return_file);
    assert!(text.contains("\"next\": \"reconnect\"") && text.contains("\"kind\": \"lost\""), "{text}");
    assert!(text.contains(&format!("\"server\": \"{address}\"")) && text.contains(&s.key.to_string()), "{text}");
    println!("départ vu {:.1} s après la coupure ; laissé au lanceur :\n{text}", seen.as_secs_f64());
}

#[test]
fn stop_closed_server_session_and_request_reconnect() {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve, return_file) = (d.path().join("data"), d.path().join("reserve"), d.path().join("retour.json"));
    folder(&data);
    let mut s = TestServer::launch(&data, "");
    let game = FakeGame::launch_with(&s.address.to_string(), &s.key.to_string(), &reserve, Some(return_file.clone()));
    s.lines.wait("bonjour de\t1");
    s.stop();
    let e = game.wait_step("la coupure", |e| matches!(e, Step::Cut { .. }));
    assert!(matches!(&e, Step::Cut { kind: Kind::Stop, reason } if reason.contains("shutting down")), "{e:?}");
    let text = wait_return(&return_file);
    assert!(text.contains("\"next\": \"reconnect\"") && text.contains("\"kind\": \"stop\""), "{text}");
    assert!(text.contains(&format!("\"pid\": {}", std::process::id())), "{text}");
}

#[test]
fn closed_kick_session_without_reconnect() {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve, return_file) = (d.path().join("data"), d.path().join("reserve"), d.path().join("retour.json"));
    folder(&data);
    let s = TestServer::launch(&data, "");
    let game = FakeGame::launch_with(&s.address.to_string(), &s.key.to_string(), &reserve, Some(return_file.clone()));
    s.lines.wait("bonjour de\t1");
    s.command("dehors 1 tricheur");
    let e = game.wait_step("l'expulsion", |e| matches!(e, Step::Cut { .. }));
    assert!(matches!(&e, Step::Cut { kind: Kind::Kicked, reason } if reason == "tricheur"), "{e:?}");
    let text = wait_return(&return_file);
    assert!(text.contains("\"next\": \"kicked\"") && text.contains("\"reason\": \"tricheur\""), "{text}");
    assert!(!text.contains("reconnect"), "{text}");
    s.lines.wait("part\t1\ttricheur");
}

// --------------------------------------------------------------------------- le vrai programme serveur

impl Console for Program {
    fn command(&mut self, line: &str) {
        writeln!(self.console, "{line}").unwrap();
    }

    fn lines(&self) -> &Lines {
        &self.lines
    }
}

/// Le vrai programme serveur : des coupures de 2 s et de 10 s reprises sans rien perdre, puis `quit` : la coupure dite
/// au jeu et la demande de reconnexion laissée au lanceur.
#[test]
#[ignore]
fn on_real_macca_server_outages_then_quit() {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve, return_file) = (d.path().join("data"), d.path().join("reserve"), d.path().join("retour.json"));
    folder(&data);
    let mut s = Program::launch(&data, &[]);
    let relay = Relay::launch(s.address, Profile::PERFECT, Profile::PERFECT, 23).unwrap();
    let game = FakeGame::launch_with(&relay.address().to_string(), &s.key, &reserve, Some(return_file.clone()));
    s.lines.wait("bonjour de\t1");
    cut(&mut s, &game, &relay, Duration::from_secs(2), 150);
    clock_after_resume(&s.lines, &game, 2);
    cut(&mut s, &game, &relay, Duration::from_secs(10), 400);
    clock_after_resume(&s.lines, &game, 10);
    // `status` pendant que tout va bien : une reprise comptée.
    s.command("status");
    println!("status : {}", s.lines.wait_any(&["reprise(s)", "resume(s)"]));
    s.quit();
    let e = game.wait_step("la coupure", |e| matches!(e, Step::Cut { .. }));
    assert!(matches!(e, Step::Cut { kind: Kind::Stop, .. }), "{e:?}");
    let text = wait_return(&return_file);
    assert!(text.contains("\"next\": \"reconnect\"") && text.contains("\"kind\": \"stop\""), "{text}");
    println!("laissé au lanceur après quit :\n{text}");
}

/// Le vrai programme serveur, `network_resumeSeconds 3` : une coupure au-delà du délai (`playerDropped`, puis la
/// demande de reconnexion), puis un autre joueur expulsé, sans reconnexion.
#[test]
#[ignore]
fn on_real_macca_server_delay_then_kick() {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve) = (d.path().join("data"), d.path().join("reserve"));
    folder(&data);
    let s = Program::launch(&data, &["+set network_resumeSeconds 3"]);
    let relay = Relay::launch(s.address, Profile::PERFECT, Profile::PERFECT, 24).unwrap();
    let first = d.path().join("retour-1.json");
    let game = FakeGame::launch_with(&relay.address().to_string(), &s.key, &reserve, Some(first.clone()));
    s.lines.wait("bonjour de\t1");
    relay.cut(true);
    let cut = Instant::now();
    let part = s.lines.wait("part\t1\t");
    println!("départ vu {:.1} s après la coupure : {part}", cut.elapsed().as_secs_f64());
    assert!(part.contains("connection timed out"), "{part}");
    let e = game.wait_step("la coupure", |e| matches!(e, Step::Cut { .. }));
    assert!(matches!(e, Step::Cut { kind: Kind::Lost, .. }), "{e:?}");
    let text = wait_return(&first);
    assert!(text.contains("\"next\": \"reconnect\"") && text.contains("\"kind\": \"lost\""), "{text}");
    drop(game);
    // Un autre joueur, expulsé.
    let second = d.path().join("retour-2.json");
    let mut s = s;
    let game = FakeGame::launch_with(&s.address.to_string(), &s.key, &reserve, Some(second.clone()));
    s.lines.wait("bonjour de\t2");
    s.command("dehors 2 tricheur");
    let e = game.wait_step("l'expulsion", |e| matches!(e, Step::Cut { .. }));
    assert!(matches!(&e, Step::Cut { kind: Kind::Kicked, reason } if reason == "tricheur"), "{e:?}");
    let text = wait_return(&second);
    assert!(text.contains("\"next\": \"kicked\"") && !text.contains("reconnect"), "{text}");
    s.quit();
}

/// Pour les scripts : son jeu plante, il revient vingt secondes plus tôt que le délai de reprise. `playerDropped` de l'ancienne partie, puis `playerConnecting` de la nouvelle : ce que la première
/// enregistre, la seconde le lit.
#[test]
fn a_script_saves_before_the_player_loads_again() {
    use macca_network::ClientEndpoint;
    use macca_network::player_identity::PlayerKey;
    use macca_resources::transport::{Message, Target, Transport};

    let d = tempfile::tempdir().unwrap();
    write(d.path(), "server.cfg", b"ensure essai-argent\n");
    write(d.path(), "resources/[essais]/essai-argent/manifest.lua", b"name 'essai-argent'\nserver_script 'sv.lua'\n");
    write(
        d.path(),
        "resources/[essais]/essai-argent/sv.lua",
        b"local garde, argent = {}, {}
          AddEventHandler('playerConnecting', function() local qui = GetPlayerIdentifierByType(source, 'macca')
            argent[source] = garde[qui] or 0 print('charge', source, argent[source]) end)
          AddEventHandler('playerJoining', function() argent[source] = argent[source] + 100 end)
          AddEventHandler('playerDropped', function(_, _, pourquoi) garde[GetPlayerIdentifierByType(source, 'macca')] = argent[source]
            print('garde', source, argent[source], pourquoi) end)\n",
    );
    let quick = Settings { inactivity_delay: Duration::from_millis(600), heartbeat: Duration::from_millis(150), ..Settings::default() };
    let server = TestServer::launch_with(d.path(), "", quick.clone());
    let relay = Relay::launch(server.address, Profile::PERFECT, Profile::PERFECT, 9).unwrap();
    let comes = |address| {
        let mut c = ClientEndpoint::connect(address, server.key.pinned(), quick.clone()).unwrap();
        let identifiers = vec![c.identity_proof(&PlayerKey::from_seed(&[5; 32])).unwrap()];
        c.send(Target::Server, Message::Arrival { name: "Riche".into(), identifiers }).unwrap();
        c
    };
    let _crashed = comes(relay.address());
    server.lines.wait("charge\t1\t0");
    relay.cut(true);
    std::thread::sleep(Duration::from_millis(1500));
    let _back = comes(server.address);
    server.lines.wait("charge\t2\t");
    let said: Vec<String> = server.lines.all().into_iter().filter(|l| l.contains("charge") || l.contains("garde")).collect();
    let said: Vec<&str> = said.iter().filter_map(|l| l.split("] ").nth(1)).collect();
    assert_eq!(said, ["charge\t1\t0", "garde\t1\t100\t5", "charge\t2\t100"]);
}
