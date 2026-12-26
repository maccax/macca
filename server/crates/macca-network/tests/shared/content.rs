//! Un serveur d'essai qui sert le code des ressources, et des clients d'essai qui le prennent
//! au serveur et le gardent dans leur réserve. La couche des scripts des deux côtés, reliée par QUIC sur 127.0.0.1.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use macca_content::{ServerKey, Shipping, Limits, Reserve, SendSettings};
use macca_network::{ClientEndpoint, ServerEndpoint, PublicKey, ServerContent, Identity, Settings, Monitor, ServerMonitor};
use macca_resources::client::{self, Client, Order, Snapshot};
use macca_resources::clock::Clock;
use macca_resources::host::FakeHost;
use macca_resources::natives::TableNatives;
use macca_resources::scriptings::{Catalog, Configuration};
use macca_resources::server::{self, Input, Setup, Server};
use macca_resources::source::ROOT_MEMORY;
use macca_resources::transport::Transport;

use super::Lines;

/// La graine de la clé d'essai du serveur (jamais une vraie clé) : la même pour TLS et pour les manifestes.
pub const SEED: [u8; 32] = [42; 32];

/// Ce qu'aucun joueur ne doit jamais recevoir : le code des scripts serveur.
pub const SERVER_SECRETS: [&str; 2] = ["SECRET-SERVEUR", "SECRET-LIB-SERVEUR"];

pub fn write(root: &Path, path: &str, content: &[u8]) {
    let p = root.join(path);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

/// Le script client de `test-content`, à sa version.
pub fn client_lua(version: u32) -> String {
    format!(
        "print('client', 'version', {version}, Lib.nom)\n\
         local gros = LoadResourceFile(GetCurrentResourceName(), 'donnees/gros.bin')\n\
         print('gros', gros and #gros or 0)\n\
         print('serveur lisible', LoadResourceFile(GetCurrentResourceName(), 'sv.lua') ~= nil)\n\
         RegisterNetEvent('essai-contenu:pong', function(v) print('pong', v) end)\n\
         CreateThread(function() TriggerServerEvent('essai-contenu:ping', {version}) end)\n"
    )
}

/// Le dossier d'un serveur d'essai du contenu : `test-lib` (un script partagé, un script serveur) et `test-content`
/// (le script de la lib par `@test-lib/…`, un client, un serveur, `big` octets de données incompressibles).
pub fn content_folder(data: &Path, big: usize) {
    content_files(data, 1, big);
}

/// Un fichier qui ne se compresse pas (un tirage à graine fixe) : ce qui se mesure en débit.
fn noise(seed: u64, bytes: usize) -> Vec<u8> {
    let mut x = 0x9e37_79b9_7f4a_7c15u64.wrapping_mul(seed | 1);
    let next = |_| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x as u8
    };
    (0..bytes).map(next).collect()
}

/// Le même, avec autant de fichiers de cette taille, tous différents.
pub fn content_files(data: &Path, count: usize, size: usize) {
    write(data, "server.cfg", b"setr networkTest_color bleu\nensure essai-lib\nensure essai-contenu\n");
    write(
        data,
        "resources/[essais]/essai-lib/fxmanifest.lua",
        b"fx_version 'cerulean'\nshared_script 'lib.lua'\nserver_script 'sv_lib.lua'\n",
    );
    write(data, "resources/[essais]/essai-lib/lib.lua", b"Lib = { nom = 'lib' }\n");
    write(data, "resources/[essais]/essai-lib/sv_lib.lua", b"local s = 'SECRET-LIB-SERVEUR'\nprint('lib serveur')\n");
    write(
        data,
        "resources/[essais]/essai-contenu/fxmanifest.lua",
        b"fx_version 'cerulean'\nshared_script '@essai-lib/lib.lua'\nclient_script 'cl.lua'\n\
          server_script 'sv.lua'\nfiles { 'donnees/*' }\n",
    );
    write(data, "resources/[essais]/essai-contenu/cl.lua", client_lua(1).as_bytes());
    write(
        data,
        "resources/[essais]/essai-contenu/sv.lua",
        b"local secret = 'SECRET-SERVEUR'\nprint('serveur', 'essai-contenu')\n\
          RegisterNetEvent('essai-contenu:ping', function(v) print('ping de', source, v) TriggerClientEvent('essai-contenu:pong', source, v) end)\n",
    );
    write(data, "resources/[essais]/essai-contenu/donnees/gros.bin", &noise(1, size));
    for n in 1..count {
        write(data, &format!("resources/[essais]/essai-contenu/donnees/petit-{n}.bin"), &noise(2 * n as u64 + 1, size));
    }
}

/// Un serveur d'essai qui sert le code des ressources : la couche côté serveur sur son fil (comme `macca-server`), le
/// contenu préparé dans `data\cache\send`.
pub struct ContentServer {
    pub address: SocketAddr,
    pub key: PublicKey,
    pub lines: Lines,
    pub monitor: ServerMonitor,
    pub content: Arc<ServerContent>,
    inputs: Sender<Input>,
    thread: Option<JoinHandle<()>>,
}

impl ContentServer {
    pub fn launch(data: &Path, network: Settings) -> ContentServer {
        let catalog = Arc::new(Catalog::read(data));
        let shipping =
            Shipping::new(ServerKey::from_seed(&SEED), &data.join("cache").join("send"), SendSettings::default());
        let content = ServerContent::launch(Arc::new(shipping), catalog.clone()).unwrap();
        let identity = Identity::from_bytes(&SEED).unwrap();
        let endpoint = ServerEndpoint::listen_with("127.0.0.1:0".parse().unwrap(), &identity, network, Some(content.clone())).unwrap();
        let (address, key, monitor) = (endpoint.address(), endpoint.public_key(), endpoint.monitor());
        let (output, lines) = Lines::new();
        let (send_inputs, inputs) = channel();
        let for_thread = send_inputs.clone();
        let (for_content, folder) = (content.clone(), data.to_path_buf());
        let thread = std::thread::Builder::new()
            .name("serveur-contenu".into())
            .spawn(move || {
                let configuration = Configuration::read(&catalog);
                let mut settings = macca_resources::Settings::for_data(&folder);
                settings.natives = None;
                settings.kvp = None;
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
                for_content.finished_startup();
                let content = for_content.clone();
                server::run(&server, &inputs, &in_flight, move |c| content.change_catalog(c));
            })
            .unwrap();
        ContentServer { address, key, lines, monitor, content, inputs: send_inputs, thread: Some(thread) }
    }

    /// Une ligne de la console du serveur.
    pub fn command(&self, text: &str) {
        self.inputs.send(Input::Command(text.to_owned())).unwrap();
    }

    /// Les mesures du joueur `id`, vues du serveur.
    pub fn measures(&self, id: u32) -> macca_network::Measures {
        self.monitor.measures().into_iter().find(|m| m.player == id).unwrap_or_default()
    }

    pub fn stop(&mut self) {
        if let Some(thread) = self.thread.take() {
            let _ = self.inputs.send(Input::Stop);
            thread.join().unwrap();
        }
    }
}

impl Drop for ContentServer {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Un client d'essai qui prend ses ressources au serveur : la couche côté client sur son fil, avec un faux hôte, sa
/// réserve dans `reserve`.
pub struct ContentClient {
    pub lines: Lines,
    pub monitor: Monitor,
    /// Le temps de la connexion, jusqu'au premier contenu prêt (avant que la couche naisse).
    pub connection: Duration,
    orders: Sender<Order>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl ContentClient {
    pub fn launch(name: &str, to: SocketAddr, key: PublicKey, network: Settings, reserve: &Path) -> ContentClient {
        ContentClient::try_new(name, to, key, network, reserve).unwrap_or_else(|e| panic!("{name} : {e}"))
    }

    pub fn try_new(name: &str, to: SocketAddr, key: PublicKey, network: Settings, reserve: &Path) -> Result<ContentClient, String> {
        let (output, lines) = Lines::new();
        let (send_orders, orders) = channel();
        let (send_ready, ready) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let (a, n, folder) = (stop.clone(), name.to_owned(), reserve.to_path_buf());
        let thread = std::thread::Builder::new()
            .name(format!("client-{name}"))
            .spawn(move || {
                let start = Instant::now();
                let reserve = Reserve::open(&folder, Limits::default());
                let (endpoint, catalog) = match ClientEndpoint::connect_with_reserve(to, key.pinned(), network, reserve) {
                    Ok(c) => c,
                    Err(e) => {
                        let _ = send_ready.send(Err(e));
                        return;
                    }
                };
                let _ = send_ready.send(Ok((endpoint.monitor(), start.elapsed())));
                let mut settings = macca_resources::Settings::for_data(&PathBuf::from(ROOT_MEMORY));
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
                    catalog,
                    natives: Arc::new(TableNatives::builtin()),
                    host,
                    transport: Some(Box::new(endpoint) as Box<dyn Transport>),
                    orders,
                    snapshot: Arc::new(Mutex::new(Snapshot::default())),
                    alone: None,
                });
                while !a.load(Relaxed) {
                    client.tick();
                    std::thread::sleep(Duration::from_millis(4));
                }
                client.stop();
            })
            .unwrap();
        match ready.recv().unwrap() {
            Ok((monitor, connection)) => Ok(ContentClient { lines, monitor, connection, orders: send_orders, stop, thread: Some(thread) }),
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

    /// Quitte le serveur (« Exiting »).
    pub fn stop(&mut self) {
        if let Some(thread) = self.thread.take() {
            self.stop.store(true, Relaxed);
            thread.join().unwrap();
        }
    }
}

impl Drop for ContentClient {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Les fichiers d'un dossier, et leur contenu.
pub fn files_of(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut to_see = vec![folder.to_path_buf()];
    let mut v = Vec::new();
    while let Some(d) = to_see.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                to_see.push(p);
            } else {
                v.push((p.clone(), std::fs::read(&p).unwrap()));
            }
        }
    }
    v
}

/// Kio par seconde.
pub fn rate(bytes: u64, duration: Duration) -> f64 {
    bytes as f64 / 1024.0 / duration.as_secs_f64().max(1e-9)
}
