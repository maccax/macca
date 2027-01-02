//! Deux versions face à face, avec les vrais programmes et sans le jeu : `macca-net.exe` d'un côté, `macca-server.exe` de l'autre. Depuis la 0.8.2, le client et le serveur se mettent à jour chacun de
//! son côté : à jouer avant chaque version contre celles qui sont en service, dans les deux sens.
//!
//! `MACCA_NET_EXE` et `MACCA_SERVER_EXE` : les programmes joués ; sans eux, ceux de cette construction. `MACCA_NEXT_SERVER_EXE` : celui qui prend la place du serveur.
mod shared;

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use macca_link::Kind;
use macca_link::frames::Step;
use serde_json::Value;
use shared::program::Program;
use shared::{DELAY, FakeGame, net_program, server_program, write};

const BIG: usize = 3 << 20;

/// Une ressource qui se présente, répond, et porte un gros fichier.
fn folder(data: &Path) {
    write(data, "server.cfg", b"ensure essai-croise\n");
    write(data, "resources/essai-croise/manifest.lua", b"name 'essai-croise'\nclient_script 'cl.lua'\nserver_script 'sv.lua'\nfiles { 'gros.bin' }\n");
    write(data, "resources/essai-croise/cl.lua", b"RegisterNetEvent('croise:pong', function(n) print('pong', n) end)\nprint('gros', #LoadResourceFile(GetCurrentResourceName(), 'gros.bin'))\nCreateThread(function() TriggerServerEvent('croise:ping', 7) end)\n");
    write(data, "resources/essai-croise/sv.lua", b"RegisterNetEvent('croise:ping', function(n) print('ping de', source, n) TriggerClientEvent('croise:pong', source, n) end)\nAddEventHandler('playerDropped', function(why) print('part', source, why) end)\n");
    // Du bruit : il voyage comprimé, et ce qui se comprime ne pèse rien.
    let mut state = 1u64;
    let mut next = || {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (state >> 40) as u8
    };
    let noise: Vec<u8> = (0..BIG).map(|_| next()).collect();
    write(data, "resources/essai-croise/gros.bin", &noise);
}

/// Une question du lanceur, qui tient l'autre bout de son entrée : fermée, `macca-net` s'arrêterait.
fn asks(args: &[&str]) -> Output {
    let mut child = Command::new(net_program()).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let held = child.stdin.take();
    let out = child.wait_with_output().unwrap();
    drop(held);
    out
}

fn weight(folder: &Path) -> u64 {
    std::fs::read_dir(folder).into_iter().flatten().flatten().map(|f| if f.path().is_dir() { weight(&f.path()) } else { f.metadata().map_or(0, |m| m.len()) }).sum()
}

/// Un port libre en UDP et en TCP : le même serveur, puis un autre à sa place. Hors de ceux que le système distribue : un autre programme le prenait avant que le serveur ne
/// s'ouvre (02/01/2027).
fn free_port() -> u16 {
    static DRAWN: AtomicU32 = AtomicU32::new(0);
    loop {
        let draw = std::process::id().wrapping_add(7919 * DRAWN.fetch_add(1, Ordering::Relaxed));
        let port = 20_000 + (draw % 12_000) as u16;
        if std::net::UdpSocket::bind(("127.0.0.1", port)).is_ok() && std::net::TcpListener::bind(("127.0.0.1", port)).is_ok() {
            return port;
        }
    }
}

/// La sonde du lanceur : le serveur répond, avec sa clé ; une autre clé se dit.
#[test]
#[ignore = "croise deux versions"]
fn the_probe_answers() {
    let d = tempfile::tempdir().unwrap();
    folder(d.path());
    let s = Program::launch_as(&server_program(), d.path(), 0, true, &[]);
    let address = s.address.to_string();
    // Sans clé, un premier contact : elle vient en tête de la réponse. Avec la bonne, le reste seulement.
    for (key, first) in [(None, true), (Some(s.key.as_str()), false)] {
        let mut args = vec!["--probe", "--server", &address];
        args.extend(key.into_iter().flat_map(|k| ["--key", k]));
        let out = asks(&args);
        let said: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e} : {out:?}"));
        assert!(out.status.success() && said["slots"].as_u64().is_some() && (said["key"] == s.key.as_str()) == first, "{out:?}");
    }
    let out = asks(&["--probe", "--server", &address, "--key", &"11".repeat(32)]);
    assert!(!out.status.success(), "une autre clé passe : {out:?}");
}

/// Le lanceur télécharge, le jeu fermé ; puis le jeu entre avec ce qui est déjà là, et parle au serveur.
#[test]
#[ignore = "croise deux versions"]
fn the_files_come_first_then_the_game_enters() {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve) = (d.path().join("data"), d.path().join("reserve"));
    folder(&data);
    let s = Program::launch_as(&server_program(), &data, free_port(), true, &[]);
    // Ses fichiers préparés : plus tôt, un serveur d'avant la 0.7.3 répond « pas encore » (503).
    s.lines.wait_any(&["manifeste ", "manifest "]);
    let (address, start) = (s.address.to_string(), Instant::now());
    let out = asks(&["--fetch", "--server", &address, "--key", &s.key, "--cache", reserve.to_str().unwrap()]);
    let before = weight(&reserve);
    println!("téléchargé avant d'entrer : {before} octets en {} ms, sortie {:?}, {}", start.elapsed().as_millis(), out.status.code(), String::from_utf8_lossy(&out.stdout).lines().last().unwrap_or(""));
    assert!(out.status.success() && before > BIG as u64, "{out:?}");
    enters(&s, &reserve);
    assert!(weight(&reserve) < before + (BIG / 2) as u64, "le gros fichier est venu deux fois : {before} puis {}", weight(&reserve));
}

/// Entrer sans rien avoir téléchargé : tout vient par la connexion du jeu.
#[test]
#[ignore = "croise deux versions"]
fn the_game_enters_and_takes_its_files() {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve) = (d.path().join("data"), d.path().join("reserve"));
    folder(&data);
    let s = Program::launch_as(&server_program(), &data, 0, false, &[]);
    enters(&s, &reserve);
}

fn enters(s: &Program, reserve: &Path) {
    let mut game = FakeGame::launch(&s.address.to_string(), &s.key, reserve);
    game.wait_step("prêt", |e| matches!(e, Step::Ready { .. }));
    game.lines.wait(&format!("gros\t{BIG}"));
    s.lines.wait("ping de\t1\t7");
    game.lines.wait("pong\t7");
    game.stop();
    drop(game);
    s.lines.wait("part\t1\tExiting");
}

/// `macca-net --wait`, comme le lanceur le tient.
struct Waiter {
    child: Child,
    input: ChildStdin,
    said: Arc<Mutex<Vec<Value>>>,
}

impl Waiter {
    fn knocks(s: &Program) -> Waiter {
        let mut child = Command::new(net_program())
            .args(["--wait", "--server", &s.address.to_string(), "--key", &s.key, "--game", macca_resources::game_version::FIRST, "--language", "fr"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let said = Arc::new(Mutex::new(Vec::new()));
        let (copy, out) = (said.clone(), child.stdout.take().unwrap());
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                copy.lock().unwrap().extend(serde_json::from_str::<Value>(&line));
            }
        });
        Waiter { input: child.stdin.take().unwrap(), child, said }
    }

    fn hears(&self, what: &str, found: impl Fn(&Value) -> bool) -> Value {
        let start = Instant::now();
        loop {
            if let Some(v) = self.said.lock().unwrap().iter().find(|v| found(v)) {
                return v.clone();
            }
            assert!(start.elapsed() < DELAY, "{what} attendu ; dit : {:?}", self.said.lock().unwrap());
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

impl Drop for Waiter {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// L'attente à l'entrée, le jeu fermé : ce que dit le serveur, le tour qui vient, puis le jeu qui prend la place. Les deux programmes la connaissent depuis la 0.8.1.
#[test]
#[ignore = "croise deux versions"]
fn the_launcher_waits_for_a_turn() {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve) = (d.path().join("data"), d.path().join("reserve"));
    folder(&data);
    let door = "local held\nAddEventHandler('playerConnecting', function(_, _, deferrals) deferrals.defer() held = deferrals deferrals.update('Deux personnes devant vous.') end)\n\
                AddEventHandler('playerJoining', function() print('entre', source) end)\nRegisterCommand('laisser', function() held.done() end)\n";
    write(&data, "resources/essai-porte/manifest.lua", b"name 'essai-porte'\nserver_script 'sv.lua'\n");
    write(&data, "resources/essai-porte/sv.lua", door.as_bytes());
    write(&data, "server.cfg", b"ensure essai-porte\nensure essai-croise\n");
    let mut s = Program::launch_as(&server_program(), &data, 0, false, &[]);
    let mut launcher = Waiter::knocks(&s);
    launcher.hears("ce que dit le serveur", |v| v["waiting"].as_str().is_some_and(|t| t.contains("Deux personnes")));
    writeln!(s.console, "laisser").unwrap();
    let seat = launcher.hears("son tour", |v| v.get("seat").is_some())["seat"].as_str().unwrap().to_owned();
    writeln!(launcher.input, "go").unwrap();
    let game = FakeGame::launch_seated(&s.address.to_string(), &s.key, &reserve, &seat);
    game.wait_step("prêt", |e| matches!(e, Step::Ready { .. }));
    game.lines.wait("pong\t7");
    assert_eq!(s.lines.count("entre\t"), 1, "{:#?}", s.lines.all());
}

/// Le serveur tombe, et une autre version prend sa place, au même endroit, pendant que le joueur attend de reprendre. Sa partie est perdue : il l'apprend vite, avec une raison, et entre de nouveau.
#[test]
#[ignore = "croise deux versions"]
fn another_version_takes_the_place_of_the_server() {
    let d = tempfile::tempdir().unwrap();
    let (data, reserve, back) = (d.path().join("data"), d.path().join("reserve"), d.path().join("retour.json"));
    folder(&data);
    let next = std::env::var_os("MACCA_NEXT_SERVER_EXE").map_or_else(server_program, PathBuf::from);
    let port = free_port();
    let mut s = Program::launch_as(&server_program(), &data, port, false, &[]);
    let game = FakeGame::launch_with(&s.address.to_string(), &s.key, &reserve, Some(back.clone()));
    game.lines.wait("pong\t7");
    s.crash();
    // Le temps que le joueur voie la coupure et commence à frapper.
    std::thread::sleep(Duration::from_secs(4));
    let new = Program::launch_as(&next, &data, port, false, &[]);
    assert_eq!(new.key, s.key, "la clé du serveur a changé");
    let start = Instant::now();
    let end = game.wait_step("la fin de la partie", |e| matches!(e, Step::Cut { .. } | Step::Refusal { .. }));
    println!("il l'apprend {} ms après le retour du serveur : {end:?}", start.elapsed().as_millis());
    assert!(matches!(&end, Step::Cut { kind: Kind::Lost | Kind::Stop, reason } if !reason.is_empty()), "{end:?}");
    drop(game);
    let said = std::fs::read_to_string(&back).unwrap();
    assert!(said.contains("\"next\": \"reconnect\""), "{said}");
    enters(&new, &reserve);
}
