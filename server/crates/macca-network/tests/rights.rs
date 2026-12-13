//! La liste de droits à travers le vrai réseau (`all_rights` à faux) : le joueur est reconnu par l'adresse que la
//! connexion prouve, jamais par ce qu'il dit. Sans droit, son `restart` est refusé ; avec `permissions.cfg`, il passe.

mod shared;

use std::net::SocketAddr;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use shared::{TestClient, Lines, wait_until, test_folder, test_identity};
use macca_network::{ServerEndpoint, PublicKey, Settings};
use macca_resources::client::Snapshot;
use macca_resources::clock::Clock;
use macca_resources::natives::TableNatives;
use macca_resources::scriptings::{Catalog, Configuration};
use macca_resources::server::{self, Input, Setup, Server};
use macca_resources::transport::Transport;

const DELAY: Duration = Duration::from_secs(20);

/// Un serveur d'essai réglé comme le programme serveur, sa configuration : `server.cfg` de l'essai, puis `rights`.
struct RightsServer {
    address: SocketAddr,
    key: PublicKey,
    lines: Lines,
    inputs: Sender<Input>,
    thread: Option<JoinHandle<()>>,
}

impl RightsServer {
    fn launch(rights: &str) -> RightsServer {
        let endpoint = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &test_identity(), Settings::default()).unwrap();
        let (address, key) = (endpoint.address(), endpoint.public_key());
        let (output, lines) = Lines::new();
        let (inputs, received_count) = channel();
        let for_thread = inputs.clone();
        let text = format!("exec server.cfg\n{rights}");
        let thread = std::thread::spawn(move || {
            let folder = test_folder();
            let catalog = Arc::new(Catalog::read(&folder));
            let configuration = Configuration::interpreter(&text, &catalog);
            let settings = macca_resources::Settings {
                natives: None,
                kvp: None,
                all_rights: false,
                ..macca_resources::Settings::for_data(&folder)
            };
            let in_flight = Arc::new(AtomicBool::new(false));
            let mut endpoint = endpoint;
            endpoint.at_wake(server::wake(for_thread, in_flight.clone()));
            let server = Server::new(Setup {
                settings,
                clock: Clock::real(),
                output,
                catalog,
                natives: Arc::new(TableNatives::empty()),
                transport: Box::new(endpoint),
                snapshot: Arc::new(Mutex::new(Snapshot::default())),
            });
            server.apply(&configuration);
            server::run(&server, &received_count, &in_flight, |_| {});
        });
        RightsServer { address, key, lines, inputs, thread: Some(thread) }
    }
}

impl Drop for RightsServer {
    fn drop(&mut self) {
        if let Some(thread) = self.thread.take() {
            let _ = self.inputs.send(Input::Stop);
            let _ = thread.join();
        }
    }
}

/// Un joueur se connecte ; rend le client, une fois sa ressource démarrée.
fn player(s: &RightsServer) -> TestClient {
    let c = TestClient::launch("Alice", s.address, s.key, Settings::default());
    s.lines.wait(&format!("arrive\t{}\tAlice\tip:127.0.0.1", c.monitor.player()), DELAY);
    c.lines.wait("couleur\tbleu", DELAY);
    c
}

#[test]
fn without_right_restart_is_refuse_and_player_reads() {
    let s = RightsServer::launch("");
    let mut c = player(&s);
    c.command("restart essai-reseau");
    c.lines.wait("server: access denied for command 'restart' (no permission command.restart)", DELAY);
    s.lines.wait(&format!("command 'restart' from player {} (Alice) denied", c.monitor.player()), DELAY);
    // La ressource n'a pas redémarré : son côté client ne s'est pas présenté une seconde fois.
    assert_eq!(c.lines.count("couleur\tbleu"), 1);
    c.stop();
}

#[test]
fn with_lines_development_restart_passes() {
    let s = RightsServer::launch("add_principal identifier.ip:127.0.0.1 group.admin\nadd_ace group.admin command allow\n");
    let mut c = player(&s);
    c.command("restart essai-reseau");
    // La ressource redémarre des deux côtés : son côté client se présente de nouveau.
    wait_until("le redémarrage chez le joueur", DELAY, || c.lines.count("couleur\tbleu") == 2);
    assert_eq!(c.lines.count("access denied"), 0, "{:#?}", c.lines.all());
    c.stop();
}
