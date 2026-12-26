//! Ce que les essais de bout en bout partagent : un serveur d'essai réglé comme `macca-server`, sa voie rapide et
//! l'envoi d'un message d'entité, et le faux jeu avec le vrai `macca-net.exe`.

#![allow(dead_code)]

pub mod program;

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use macca_content::{ServerKey, Shipping, SendSettings};
use macca_link::game::{AtEachStep, OnReady, Launch, Link, LinkTransport};
use macca_link::frames::Step;
use macca_link::Settings as LinkSettings;
use macca_network::{ServerEndpoint, PublicKey, ServerContent, Identity, Settings, ServerMonitor};
use macca_resources::Layer;
use macca_resources::client::Snapshot;
use macca_resources::clock::Clock;
use macca_resources::host::{FakeHost, Host};
use macca_resources::natives::TableNatives;
use macca_resources::scriptings::{Catalog, Configuration};
use macca_resources::server::{self, Input, Setup, Server};
use macca_resources::output::{Output, without_colors};
use macca_resources::source::ROOT_MEMORY;
use macca_resources::transport::{Target, Message, Origin, Wake, Transport};
use macca_sync::{EntityMessage, FastLane};

pub const DELAY: Duration = Duration::from_secs(20);

/// La graine de la clé d'essai du serveur (jamais une vraie clé).
pub const SEED: [u8; 32] = [42; 32];

/// Ce qu'un côté a écrit, sans les couleurs.
#[derive(Clone)]
pub struct Lines(pub Arc<Mutex<Vec<(Instant, String)>>>);

impl Lines {
    pub fn new() -> (Output, Lines) {
        let lines = Lines(Arc::new(Mutex::new(Vec::new())));
        let copy = lines.clone();
        let output = Output::new(move |_, text| {
            copy.record(without_colors(text).into_owned());
        });
        (output, lines)
    }

    pub fn record(&self, line: String) {
        // Date commune aux deux hôtes simulés, avant l'attente éventuelle du verrou.
        let at = Instant::now();
        self.0.lock().unwrap_or_else(|e| e.into_inner()).push((at, line));
    }

    pub fn first(&self, motif: &str) -> Option<(Instant, String)> {
        self.0.lock().unwrap().iter().find(|(_, line)| line.contains(motif)).cloned()
    }

    pub fn all(&self) -> Vec<String> {
        self.0.lock().unwrap().iter().map(|(_, line)| line.clone()).collect()
    }

    pub fn count(&self, motif: &str) -> usize {
        self.0.lock().unwrap().iter().filter(|(_, l)| l.contains(motif)).count()
    }

    pub fn wait(&self, motif: &str) -> String {
        self.wait_any(&[motif])
    }

    /// Une ligne qui contient l'un de ces motifs (le français ou l'anglais du programme serveur, selon Windows).
    pub fn wait_any(&self, patterns: &[&str]) -> String {
        let start = Instant::now();
        loop {
            if let Some((_, l)) = self.0.lock().unwrap().iter().find(|(_, l)| patterns.iter().any(|m| l.contains(m))) {
                return l.clone();
            }
            assert!(start.elapsed() < DELAY, "« {patterns:?} » attendu ; écrit :\n{:#?}", self.all());
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

/// Les programmes joués : ceux de cette construction, ou ceux d'une autre version (`MACCA_NET_EXE`, `MACCA_SERVER_EXE`), pour les croiser.
pub fn net_program() -> PathBuf {
    std::env::var_os("MACCA_NET_EXE").map_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_macca-net")), PathBuf::from)
}

pub fn server_program() -> PathBuf {
    let ours = || PathBuf::from(env!("CARGO_BIN_EXE_macca-net")).with_file_name(format!("macca-server{}", std::env::consts::EXE_SUFFIX));
    let program = std::env::var_os("MACCA_SERVER_EXE").map_or_else(ours, PathBuf::from);
    assert!(program.is_file(), "le programme serveur manque : cargo build --offline -p macca-server ({})", program.display());
    program
}

pub fn write(root: &Path, path: &str, content: &[u8]) {
    let p = root.join(path);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

/// Un serveur d'essai réglé comme `macca-server` : la couche côté serveur sur son fil, les joueurs sans autres droits
/// que ceux de sa configuration (`rights`, après `server.cfg`), le code des ressources préparé et servi.
pub struct TestServer {
    pub address: SocketAddr,
    pub key: PublicKey,
    pub lines: Lines,
    /// La voie rapide du serveur, et de quoi suivre ses joueurs.
    pub lane: Arc<dyn FastLane>,
    pub monitor: ServerMonitor,
    injections: Arc<Mutex<VecDeque<(Target, Message)>>>,
    inputs: Sender<Input>,
    thread: Option<JoinHandle<()>>,
}

/// Envoie aussi, sur le fil du serveur, les messages que l'essai lui confie, avant ce qu'il reçoit ensuite.
struct Injector {
    endpoint: ServerEndpoint,
    injections: Arc<Mutex<VecDeque<(Target, Message)>>>,
}

impl Transport for Injector {
    fn send(&mut self, target: Target, message: Message) -> Result<(), String> {
        self.endpoint.send(target, message)
    }

    fn receive(&mut self) -> Option<(Origin, Message)> {
        let injections: Vec<_> = self.injections.lock().unwrap().drain(..).collect();
        for (target, message) in injections {
            let _ = self.endpoint.send(target, message);
        }
        self.endpoint.receive()
    }

    fn at_wake(&mut self, wake: Wake) {
        self.endpoint.at_wake(wake);
    }

    fn resume(&mut self) -> Option<(u32, Duration)> {
        self.endpoint.resume()
    }

    fn door(&mut self, open: bool, filtered: bool, held: usize) {
        self.endpoint.door(open, filtered, held);
    }

    fn away(&self, player: u32) -> bool {
        self.endpoint.away(player)
    }
}

impl TestServer {
    pub fn launch(data: &Path, rights: &str) -> TestServer {
        TestServer::launch_with(data, rights, Settings::default())
    }

    /// Le même, avec ces réglages du réseau (le délai de la reprise, par exemple).
    pub fn launch_with(data: &Path, rights: &str, network: Settings) -> TestServer {
        let catalog = Arc::new(Catalog::read(data));
        let cache = data.join("cache").join("send");
        let shipping = Shipping::new(ServerKey::from_seed(&SEED), &cache, SendSettings::default());
        let content = ServerContent::launch(Arc::new(shipping), catalog.clone()).unwrap();
        let identity = Identity::from_bytes(&SEED).unwrap();
        let endpoint =
            ServerEndpoint::listen_with("127.0.0.1:0".parse().unwrap(), &identity, network, Some(content.clone())).unwrap();
        let (address, key) = (endpoint.address(), endpoint.public_key());
        let (lane, monitor) = (endpoint.fast_lane(), endpoint.monitor());
        let injections = Arc::new(Mutex::new(VecDeque::new()));
        let for_injector = injections.clone();
        let (output, lines) = Lines::new();
        let (inputs, received_count) = channel();
        let for_thread = inputs.clone();
        let (folder, text) = (data.to_path_buf(), format!("exec server.cfg\n{rights}"));
        let thread = std::thread::spawn(move || {
            let configuration = Configuration::interpreter(&text, &catalog);
            let settings = macca_resources::Settings {
                natives: None,
                kvp: None,
                all_rights: false,
                ..macca_resources::Settings::for_data(&folder)
            };
            let in_flight = Arc::new(AtomicBool::new(false));
            let mut endpoint = Injector { endpoint, injections: for_injector };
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
            content.finished_startup();
            let for_content = content.clone();
            server::run(&server, &received_count, &in_flight, move |c| for_content.change_catalog(c));
        });
        TestServer { address, key, lines, lane, monitor, injections, inputs, thread: Some(thread) }
    }

    /// Par la voie fiable, envoyé par le fil du serveur qu'on réveille.
    pub fn send_entity(&self, player: u32, m: EntityMessage) {
        let message = Message::Entity { payload: m.to_bytes().into() };
        self.injections.lock().unwrap().push_back((Target::Player(player), message));
        let _ = self.inputs.send(Input::Network);
    }

    pub fn stop(&mut self) {
        if let Some(thread) = self.thread.take() {
            let _ = self.inputs.send(Input::Stop);
            let _ = thread.join();
        }
    }

    /// Une ligne tapée à la console du serveur.
    pub fn command(&self, line: &str) {
        self.inputs.send(Input::Command(line.to_owned())).unwrap();
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Le faux jeu : la liaison du jeu et le vrai `macca-net.exe`, la couche assemblée comme le jeu l'assemble en
/// multijoueur (au premier contenu, sur le fil de la liaison), ses ticks sur un fil, puis `image_end` après chacun.
pub struct FakeGame {
    pub link: Arc<Link>,
    pub layer: Arc<OnceLock<Arc<Layer>>>,
    pub lines: Lines,
    pub steps: Arc<Mutex<Vec<Step>>>,
    /// Les ressources du premier contenu : ce qui se lit avant l'accueil du serveur.
    pub given: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl FakeGame {
    pub fn launch(address: &str, key: &str, reserve: &Path) -> FakeGame {
        FakeGame::launch_with(address, key, reserve, None)
    }

    /// Le même, avec le fichier où laisser la suite d'une partie coupée (comme le lanceur le
    /// donne au jeu par `MACCA_RETOUR`).
    pub fn launch_with(address: &str, key: &str, reserve: &Path, return_path: Option<PathBuf>) -> FakeGame {
        let host = Arc::new(FakeHost::new());
        host.silence();
        Self::launch_with_host(address, key, reserve, return_path, host)
    }

    pub fn launch_with_host(address: &str, key: &str, reserve: &Path, return_path: Option<PathBuf>, host: Arc<dyn Host>) -> FakeGame {
        Self::launch_with_transport(address, key, reserve, return_path, host, |transport| Box::new(transport))
    }

    pub fn launch_with_transport(
        address: &str, key: &str, reserve: &Path, return_path: Option<PathBuf>, host: Arc<dyn Host>,
        adapt: impl FnOnce(LinkTransport) -> Box<dyn Transport> + Send + 'static,
    ) -> FakeGame {
        Self::assemble(address, key, reserve, return_path, None, host, adapt)
    }

    /// Le même, à la place que son lanceur tient sous ce nom.
    pub fn launch_seated(address: &str, key: &str, reserve: &Path, seat: &str) -> FakeGame {
        let host = Arc::new(FakeHost::new());
        host.silence();
        Self::assemble(address, key, reserve, None, Some(seat.to_owned()), host, |transport| Box::new(transport))
    }

    fn assemble(
        address: &str, key: &str, reserve: &Path, return_path: Option<PathBuf>, seat: Option<String>, host: Arc<dyn Host>,
        adapt: impl FnOnce(LinkTransport) -> Box<dyn Transport> + Send + 'static,
    ) -> FakeGame {
        let (output, lines) = Lines::new();
        let steps = Arc::new(Mutex::new(Vec::new()));
        let layer: Arc<OnceLock<Arc<Layer>>> = Arc::new(OnceLock::new());
        let given = Arc::new(Mutex::new(Vec::new()));
        let (for_ready, first) = (layer.clone(), given.clone());
        let on_ready: OnReady = Box::new(move |catalog: Arc<Catalog>, transport: LinkTransport| {
            first.lock().unwrap().extend(catalog.manifests.keys().cloned());
            let mut settings = macca_resources::Settings::for_data(&PathBuf::from(ROOT_MEMORY));
            settings.natives = None;
            settings.kvp = None;
            settings.server = false;
            settings.player_name = Some("Essai".to_owned());
            settings.language = Some("pt".to_owned());
            let c = Layer::assembler_client(
                settings,
                host,
                output,
                Clock::real(),
                catalog,
                adapt(transport),
            );
            let _ = for_ready.set(Arc::new(c));
        });
        let for_thread = steps.clone();
        let at_each: AtEachStep = Box::new(move |e: &Step| for_thread.lock().unwrap().push(e.clone()));
        let launch = Launch {
            program: Some(net_program()),
            address: address.to_owned(),
            key: key.to_owned(),
            game: Some(macca_resources::game_version::FIRST.to_owned()),
            seat,
            reserve: reserve.to_path_buf(),
            settings: LinkSettings::default(),
            return_path,
        };
        let link = Arc::new(Link::launch(launch, on_ready, Some(at_each)).unwrap());
        let stop = Arc::new(AtomicBool::new(false));
        let (l, c, a) = (link.clone(), layer.clone(), stop.clone());
        // Le « fil de rendu » : le tick de la couche, puis le réveil de macca-net, comme le jeu à chaque image.
        let thread = std::thread::spawn(move || {
            while !a.load(Relaxed) {
                if let Some(layer) = c.get() {
                    layer.tick_client();
                }
                l.image_end();
                std::thread::sleep(Duration::from_millis(4));
            }
            if let Some(layer) = c.get() {
                layer.stop();
            }
        });
        FakeGame { link, layer, lines, steps, given, stop, thread: Some(thread) }
    }

    pub fn wait_step(&self, what: &str, f: impl Fn(&Step) -> bool) -> Step {
        let start = Instant::now();
        loop {
            if let Some(e) = self.steps.lock().unwrap().iter().find(|e| f(e)) {
                return e.clone();
            }
            assert!(
                start.elapsed() < DELAY,
                "{what} attendu ; étapes : {:#?}\nlignes : {:#?}",
                self.steps.lock().unwrap(),
                self.lines.all()
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Une ligne tapée à la console F8 du joueur.
    pub fn command(&self, text: &str) {
        self.layer.get().expect("la couche est née").command(text);
    }

    pub fn stop(&mut self) {
        if let Some(thread) = self.thread.take() {
            self.stop.store(true, Relaxed);
            let _ = thread.join();
        }
    }
}

impl Drop for FakeGame {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Le serveur d'essai, avec les deux lignes de développement de `permissions.cfg` : le joueur de ce PC a toutes les
/// commandes.
pub const DEV_RIGHTS: &str = "add_principal identifier.ip:127.0.0.1 group.admin\nadd_ace group.admin command allow\n";

