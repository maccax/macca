//! Ce que les essais du réseau partagent : un serveur et des clients d'essai, chacun avec la couche des scripts sur son
//! fil, reliés par QUIC sur 127.0.0.1, avec les ressources de `test\` ; chaque côté se relit par ses [`Lines`].

#![allow(dead_code)]

pub mod content;

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use macca_network::{ClientEndpoint, ServerEndpoint, PublicKey, Identity, Settings, Monitor, ServerMonitor};
use macca_resources::client::{self, Client, Order, Snapshot};
use macca_resources::clock::Clock;
use macca_resources::host::FakeHost;
use macca_resources::natives::TableNatives;
use macca_resources::scriptings::{Catalog, Configuration};
use macca_resources::server::{self, Input, Setup, Server};
use macca_resources::output::{Output, without_colors};
use macca_resources::transport::Transport;

pub fn test_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("test")
}

/// La clé d'essai du serveur : une graine fixe, jamais une vraie clé de serveur.
pub fn test_identity() -> Identity {
    Identity::from_bytes(&[42u8; 32]).unwrap()
}

/// Ce qu'un côté a écrit (ses `print`, ses alertes), sans les couleurs.
#[derive(Clone)]
pub struct Lines(Arc<Mutex<Vec<String>>>);

impl Lines {
    pub fn new() -> (Output, Lines) {
        let lines = Lines(Arc::new(Mutex::new(Vec::new())));
        let copy = lines.0.clone();
        let output = Output::new(move |_, text| {
            copy.lock().unwrap_or_else(|e| e.into_inner()).push(without_colors(text).into_owned());
        });
        (output, lines)
    }

    pub fn all(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }

    pub fn count(&self, motif: &str) -> usize {
        self.0.lock().unwrap().iter().filter(|l| l.contains(motif)).count()
    }

    /// Attend une ligne qui contient `motif` ; sinon, échoue en montrant tout ce qui a été écrit.
    pub fn wait(&self, motif: &str, delay: Duration) -> String {
        let start = Instant::now();
        loop {
            if let Some(l) = self.0.lock().unwrap().iter().find(|l| l.contains(motif)) {
                return l.clone();
            }
            assert!(start.elapsed() < delay, "« {motif} » attendu en {delay:?} ; écrit :\n{:#?}", self.all());
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

/// Attend que `f` soit vrai.
pub fn wait_until(what: &str, delay: Duration, mut f: impl FnMut() -> bool) {
    let start = Instant::now();
    while !f() {
        assert!(start.elapsed() < delay, "{what} : pas en {delay:?}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Un serveur d'essai : la couche côté serveur sur son fil (comme `macca-server`), son transport sur QUIC.
pub struct TestServer {
    pub address: SocketAddr,
    pub key: PublicKey,
    pub lines: Lines,
    pub monitor: ServerMonitor,
    inputs: Sender<Input>,
    thread: Option<JoinHandle<()>>,
}

impl TestServer {
    pub fn launch(network: Settings) -> TestServer {
        let endpoint = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &test_identity(), network).unwrap();
        let (address, key, monitor) = (endpoint.address(), endpoint.public_key(), endpoint.monitor());
        let (output, lines) = Lines::new();
        let (send_inputs, inputs) = channel();
        let for_thread = send_inputs.clone();
        let thread = std::thread::Builder::new()
            .name("serveur-essai".into())
            .spawn(move || {
                let folder = test_folder();
                let catalog = Arc::new(Catalog::read(&folder));
                let configuration = Configuration::read(&catalog);
                let mut settings = macca_resources::Settings::for_data(&folder);
                settings.natives = None;
                settings.kvp = None;
                // Les rafales de l'essai dépassent les limites ordinaires d'un joueur : elles mesurent le réseau.
                settings.events_per_second = 1e6;
                settings.events_burst = 1e6;
                settings.bytes_per_second = 1e9;
                settings.bytes_burst = 1e9;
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
                server::run(&server, &inputs, &in_flight, |_| {});
            })
            .unwrap();
        TestServer { address, key, lines, monitor, inputs: send_inputs, thread: Some(thread) }
    }

    /// Une ligne de la console du serveur.
    pub fn command(&self, text: &str) {
        self.inputs.send(Input::Command(text.to_owned())).unwrap();
    }

    pub fn stop(&mut self) {
        if let Some(thread) = self.thread.take() {
            let _ = self.inputs.send(Input::Stop);
            thread.join().unwrap();
        }
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Un client d'essai : la couche côté client sur son fil, avec un faux hôte, reliée au serveur par QUIC.
pub struct TestClient {
    pub name: String,
    pub lines: Lines,
    pub monitor: Monitor,
    orders: Sender<Order>,
    suspended: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl TestClient {
    pub fn launch(name: &str, to: SocketAddr, key: PublicKey, network: Settings) -> TestClient {
        TestClient::try_new(name, to, key.pinned(), network).unwrap_or_else(|e| panic!("{name} : {e}"))
    }

    /// Se connecte (la raison d'un refus, sinon), puis fait tourner la couche à 250 tours par seconde.
    pub fn try_new(
        name: &str,
        to: SocketAddr,
        verification: macca_network::Verification,
        network: Settings,
    ) -> Result<TestClient, String> {
        let (output, lines) = Lines::new();
        let (send_orders, orders) = channel();
        let (send_monitor, received_monitor) = channel();
        let suspended = Arc::new(AtomicBool::new(false));
        let stop = Arc::new(AtomicBool::new(false));
        let (s, a, n) = (suspended.clone(), stop.clone(), name.to_owned());
        let thread = std::thread::Builder::new()
            .name(format!("client-{name}"))
            .spawn(move || {
                let endpoint = match ClientEndpoint::connect(to, verification, network) {
                    Ok(b) => b,
                    Err(e) => {
                        let _ = send_monitor.send(Err(e));
                        return;
                    }
                };
                let _ = send_monitor.send(Ok(endpoint.monitor()));
                let folder = test_folder();
                let mut settings = macca_resources::Settings::for_data(&folder);
                settings.natives = None;
                settings.kvp = None;
                settings.server = false;
                settings.player_name = Some(n);
                let host = Arc::new(FakeHost::new());
                host.silence();
                let client = Client::new(client::Setup {
                    settings,
                    clock: Clock::real(),
                    output,
                    catalog: Arc::new(Catalog::read(&folder)),
                    natives: Arc::new(TableNatives::builtin()),
                    host,
                    transport: Some(Box::new(endpoint) as Box<dyn Transport>),
                    orders,
                    snapshot: Arc::new(Mutex::new(Snapshot::default())),
                    alone: None,
                });
                while !a.load(Relaxed) {
                    if !s.load(Relaxed) {
                        client.tick();
                    }
                    std::thread::sleep(Duration::from_millis(4));
                }
                client.stop();
            })
            .unwrap();
        match received_monitor.recv().unwrap() {
            Ok(monitor) => Ok(TestClient {
                name: name.to_owned(),
                lines,
                monitor,
                orders: send_orders,
                suspended,
                stop,
                thread: Some(thread),
            }),
            Err(e) => {
                let _ = thread.join();
                Err(e)
            }
        }
    }

    /// Une ligne de la console du client.
    pub fn command(&self, text: &str) {
        let _ = self.orders.send(Order::Command(text.to_owned()));
    }

    /// Le client ne fait plus ses tours : il ne lit plus rien.
    pub fn suspend(&self, oui: bool) {
        self.suspended.store(oui, Relaxed);
    }

    /// Quitte le serveur (« Exiting »).
    pub fn stop(&mut self) {
        if let Some(thread) = self.thread.take() {
            self.stop.store(true, Relaxed);
            thread.join().unwrap();
        }
    }
}

impl Drop for TestClient {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Le nombre écrit après un motif (« flots 123 ») dans la dernière ligne qui le contient.
pub fn count_after(lines: &Lines, motif: &str) -> Option<u64> {
    let all = lines.all();
    let l = all.iter().rev().find(|l| l.contains(motif))?;
    l.rsplit('\t').next()?.trim().parse().ok()
}
