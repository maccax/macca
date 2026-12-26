//! Attendre dans le lanceur, de bout en bout : le vrai `macca-net.exe --wait`, une ressource qui fait patienter, puis le faux jeu qui prend la place. Les scripts ne voient qu'une
//! arrivée, et chaque fin se dit au lanceur.

#![cfg(windows)]

mod shared;

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex, Once};
use std::time::{Duration, Instant};

use macca_link::Kind;
use macca_link::frames::Step;
use macca_network::Settings;
use serde_json::Value;
use shared::{DELAY, FakeGame, TestServer, write};

/// Une ressource qui fait patienter tout le monde, et ses commandes : laisser passer, refuser, demander qui est là.
fn folder(data: &Path) {
    // Ces essais ont leur propre clé de joueur : celle de ce PC ne sert jamais. Posée avant tout autre fil de l'essai.
    static IDENTITY: Once = Once::new();
    IDENTITY.call_once(|| {
        let folder = std::env::temp_dir().join(format!("macca-wait-{}", std::process::id()));
        // SAFETY: une seule fois, avant que cet essai ait lancé quoi que ce soit.
        unsafe { std::env::set_var("MACCA_IDENTITY_DIR", folder) };
    });
    write(data, "server.cfg", b"ensure essai-file\n");
    write(data, "resources/[essais]/essai-file/manifest.lua", b"name 'essai-file'\nclient_script 'cl.lua'\nserver_script 'sv.lua'\n");
    write(data, "resources/[essais]/essai-file/cl.lua", b"print('dans le jeu', GetPlayerServerId(PlayerId()))\n");
    write(
        data,
        "resources/[essais]/essai-file/sv.lua",
        "local attente
          AddEventHandler('playerConnecting', function(name, _, deferrals)
            print('frappe', source, name, GetPlayerLanguage(source), GetPlayerIdentifierByType(source, 'macca') ~= nil)
            deferrals.defer() attente = deferrals deferrals.update('Deux personnes devant vous.')
          end)
          AddEventHandler('playerJoining', function() print('entre', source, GetPlayerName(source)) end)
          AddEventHandler('playerDropped', function(raison) print('part', source, raison) end)
          RegisterCommand('laisser', function() attente.done() end)
          RegisterCommand('refuser', function() attente.done('Ce serveur est réservé à ses membres.') end)
          RegisterCommand('qui', function(_, args) print('nom', args[1], GetPlayerName(args[1])) end)\n"
            .as_bytes(),
    );
}

/// `macca-net --wait`, comme le lanceur le tient : ce qu'il écrit, et son entrée.
struct Waiter {
    child: Child,
    input: Option<ChildStdin>,
    said: Arc<Mutex<Vec<Value>>>,
}

impl Waiter {
    fn knocks(server: &TestServer) -> Waiter {
        let mut child = Command::new(env!("CARGO_BIN_EXE_macca-net"))
            .args(["--wait", "--server", &server.address.to_string(), "--key", &server.key.to_string(), "--game", macca_resources::game_version::FIRST, "--language", "fr"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let said = Arc::new(Mutex::new(Vec::new()));
        let (copy, out) = (said.clone(), child.stdout.take().unwrap());
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                copy.lock().unwrap().push(serde_json::from_str(&line).unwrap());
            }
        });
        Waiter { input: child.stdin.take(), child, said }
    }

    /// La première ligne qui porte ce nom.
    fn hears(&self, name: &str) -> Value {
        let start = Instant::now();
        loop {
            if let Some(v) = self.said.lock().unwrap().iter().find(|v| v.get(name).is_some()) {
                return v.clone();
            }
            assert!(start.elapsed() < DELAY, "« {name} » attendu ; dit : {:?}", self.said.lock().unwrap());
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Ce que le serveur lui a dit en le faisant patienter.
    fn texts(&self) -> Vec<String> {
        self.said.lock().unwrap().iter().filter_map(|v| Some(v.get("waiting")?.as_str()?.to_owned())).collect()
    }

    fn order(&mut self, line: &str) {
        writeln!(self.input.as_mut().unwrap(), "{line}").unwrap();
    }

    fn ends(&mut self) -> Option<i32> {
        let start = Instant::now();
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status.code();
            }
            assert!(start.elapsed() < DELAY, "il ne finit pas ; dit : {:?}", self.said.lock().unwrap());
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

/// Le chemin d'un joueur : il attend, son tour vient, son jeu prend sa place et entre. Pour les scripts, une seule arrivée.
#[test]
fn the_launcher_waits_then_the_game_enters() {
    let d = tempfile::tempdir().unwrap();
    folder(d.path());
    let server = TestServer::launch(d.path(), "");
    let mut waiter = Waiter::knocks(&server);
    server.lines.wait("frappe\t1\tPlayer\tfr\ttrue");
    let start = Instant::now();
    while waiter.texts() != ["", "Deux personnes devant vous."] {
        assert!(start.elapsed() < DELAY, "{:?}", waiter.texts());
        std::thread::sleep(Duration::from_millis(5));
    }
    server.command("laisser");
    let turn = waiter.hears("turn");
    assert_eq!(turn["turn"], 180);
    // Le lanceur se ferme une fois le jeu parti : la place l'attend toujours.
    waiter.order("go");
    waiter.input = None;
    std::thread::sleep(Duration::from_millis(300));
    server.command("qui 1");
    server.lines.wait("nom\t1\tPlayer");
    let game = FakeGame::launch_seated(&server.address.to_string(), &server.key.to_string(), &d.path().join("reserve"), turn["seat"].as_str().unwrap());
    game.lines.wait("dans le jeu\t1");
    server.lines.wait("entre\t1\tPlayer");
    assert_eq!(waiter.ends(), Some(0), "le jeu a pris la place : il n'a plus rien à faire");
    assert_eq!((server.lines.count("frappe"), server.lines.count("part\t")), (1, 0), "{:#?}", server.lines.all());
    assert_eq!(server.monitor.players(), [1]);
}

/// La place n'est plus gardée quand le jeu arrive, ou son nom ne mène à rien : il entre comme avant, en frappant lui-même.
#[test]
fn a_game_without_its_slot_knocks_by_itself() {
    let d = tempfile::tempdir().unwrap();
    folder(d.path());
    let server = TestServer::launch(d.path(), "");
    let mut waiter = Waiter::knocks(&server);
    server.lines.wait("frappe\t1");
    server.command("laisser");
    let seat = waiter.hears("turn")["seat"].as_str().unwrap().to_owned();
    // Le jeu tombe avant d'avoir pris sa place : elle est rendue.
    waiter.order("go");
    waiter.order("leave");
    assert_eq!(waiter.ends(), Some(0));
    let game = FakeGame::launch_seated(&server.address.to_string(), &server.key.to_string(), &d.path().join("reserve"), &seat);
    server.lines.wait("frappe\t2");
    server.command("qui 1");
    server.lines.wait("nom\t1\tnil");
    server.command("laisser");
    game.lines.wait("dans le jeu\t2");
}

/// Le joueur renonce, le serveur refuse, ou s'arrête : chacun l'apprend, avec la raison.
#[test]
fn each_end_is_said() {
    let d = tempfile::tempdir().unwrap();
    folder(d.path());
    let mut server = TestServer::launch(d.path(), "");
    let mut gives_up = Waiter::knocks(&server);
    server.lines.wait("frappe\t1");
    gives_up.input = None;
    assert_eq!(gives_up.ends(), Some(0));
    server.command("qui 1");
    server.lines.wait("nom\t1\tnil");

    let mut refused = Waiter::knocks(&server);
    server.lines.wait("frappe\t2");
    server.command("refuser");
    assert_eq!(refused.hears("end"), serde_json::json!({ "end": "refused", "reason": "Ce serveur est réservé à ses membres." }));
    assert_eq!(refused.ends(), Some(3));

    // Le même joueur ouvre un second lanceur : le premier le sait. Puis le serveur s'arrête.
    let mut first = Waiter::knocks(&server);
    server.lines.wait("frappe\t3");
    let mut second = Waiter::knocks(&server);
    server.lines.wait("frappe\t4");
    assert_eq!((first.hears("end")["end"].as_str(), first.ends()), (Some("replaced"), Some(3)));
    server.stop();
    assert_eq!((second.hears("end")["end"].as_str(), second.ends()), (Some("stop"), Some(3)));
    assert!(server.lines.count("part\t") == 0, "aucun n'a jamais été un joueur");

    let mut silent = Waiter::knocks(&server);
    assert_eq!((silent.hears("end")["end"].as_str(), silent.ends()), (Some("unreachable"), Some(3)));
}

/// Il joue déjà : attendre en plus est refusé, et sa partie continue. Son jeu tombe : il est de nouveau attendu, sans rien redemander.
#[test]
fn a_player_in_the_game_does_not_wait_too() {
    let d = tempfile::tempdir().unwrap();
    folder(d.path());
    let quick = Settings { inactivity_delay: Duration::from_secs(2), heartbeat: Duration::from_millis(500), ..Settings::default() };
    let server = TestServer::launch_with(d.path(), "", quick);
    let game = FakeGame::launch(&server.address.to_string(), &server.key.to_string(), &d.path().join("reserve"));
    server.lines.wait("frappe\t1");
    server.command("laisser");
    game.lines.wait("dans le jeu\t1");
    let waiter = Waiter::knocks(&server);
    std::thread::sleep(Duration::from_secs(1));
    assert!(waiter.said.lock().unwrap().iter().all(|v| v.get("end").is_none()), "il réessaie d'abord : ce jeu vient peut-être de tomber");
    // Son programme réseau tombe, sans un mot au serveur.
    game.link.kill_net();
    assert!(matches!(game.wait_step("la coupure", |s| matches!(s, Step::Cut { .. })), Step::Cut { kind: Kind::Link, .. }));
    let start = Instant::now();
    while server.lines.count("frappe") < 2 {
        assert!(start.elapsed() < DELAY, "{:#?}", server.lines.all());
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(server.lines.count("part\t1"), 1, "sa partie d'avant est finie avant qu'il revienne");
    server.command("laisser");
    waiter.hears("turn");
}
