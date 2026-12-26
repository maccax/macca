//! La couche Lua assemblée, telle que l'hôte la tient : en Mode Multiplayer, le client seul, relié au serveur
//! ([`Layer::multiplayer`]) ; en essai, un dossier de ressources et le côté serveur sur son fil ([`Layer::assembler`]).
//! Le tick, appelé d'une accroche du jeu, ne bloque jamais ; une panique y éteint la couche, jamais le jeu.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use crate::client::{self, Client, Order, Snapshot, Alone};
use crate::clock::Clock;
use crate::host::Host;
use crate::natives::TableNatives;
use crate::settings::Settings;
use crate::resmon::ResmonLine;
use crate::scriptings::{Catalog, Configuration, split, startup_plan};
use crate::server::{self, Input, Server};
use crate::output::Output;
use crate::transport::Transport;
use crate::value::ScriptValue;

/// Un client et ses états Luau, derrière le verrou [`CLIENTS`]. Les scripts du jeu changent de fil du système d'une
/// image à l'autre, et le client suit le script élu : il ne peut pas être attaché à un fil.
struct SharedClient(Client);

// SAFETY: le client (états Luau, `Rc`, `RefCell`) n'est jamais utilisé par deux fils à la fois : tout accès passe par le
// verrou `CLIENTS`, qui ordonne les accès. Ni Luau ni la couche ne gardent d'état propre à un fil (celui de mlua ne vit
// que le temps d'une compilation).
unsafe impl Send for SharedClient {}

/// Les clients, par numéro de couche (un seul en partie ; les essais en font plusieurs).
static CLIENTS: Mutex<Vec<(u64, SharedClient)>> = Mutex::new(Vec::new());

fn clients() -> std::sync::MutexGuard<'static, Vec<(u64, SharedClient)>> {
    CLIENTS.lock().unwrap_or_else(|e| e.into_inner())
}

static NUMBERS: AtomicU64 = AtomicU64::new(1);

/// Les commandes de la couche et de la console F8, pour la complétion par Tab.
const COMMANDS: [&str; 19] = ["disconnect", "ensure", "eventmon", "framegraph", "gametexts", "help", "netgraph", "nuidev", "pagemon", "profiler", "quit", "refresh", "resmon", "resources", "restart", "set", "setr", "start", "stop"];

/// Les commandes que la couche connaît d'elle-même.
const HELP: [&str; 18] = [
    "start <resource>      start a resource and its dependencies",
    "ensure <resource>     start a resource, or restart it if it is running",
    "stop <resource>       stop a resource and any resources that depend on it",
    "restart <resource>    stop and restart a resource on both the client and server",
    "refresh               rescan the resource directory for new resources and updated manifests",
    "resources             list running client and server resources",
    "resmon [1 | 0]        show timing for each resource (1: show the live in-game overlay, 0: hide it)",
    "framegraph [1 | 0]    show how long each frame of the game takes (in-game F8 console)",
    "netgraph [1 | 0]      show the connection to the server: round trip, loss, traffic (in-game F8 console)",
    "eventmon [1 | 0]      show the events the scripts exchange, the heaviest first (in-game F8 console)",
    "pagemon [1 | 0]       show the time each web page takes, and its heaviest function (in-game F8 console)",
    "profiler [seconds]    record what each resource does, then write a page to open in a browser (10 seconds by default)",
    "gametexts [words]     list the last texts the game showed and their hash, for SetGameText (in-game F8 console)",
    "nuidev <resource> [http://localhost:<port>/]   show its page from the tool that builds it on this PC (no address: its own files again)",
    "set | setr <name> <value>   set a convar (setr also replicates it to the client)",
    "help                  show this list",
    "disconnect            leave the server (the launcher shows its page again)",
    "quit                  close the game (from the in-game F8 console)",
];

pub struct Layer {
    number: u64,
    output: Output,
    to_client: Sender<Order>,
    to_server: Option<Sender<Input>>,
    setup: Mutex<Option<client::Setup>>,
    client_snapshot: Arc<Mutex<Snapshot>>,
    server_snapshot: Arc<Mutex<Snapshot>>,
    server_thread: Mutex<Option<JoinHandle<()>>>,
    /// Une panique a été retenue dans le tick : la couche ne fait plus rien.
    off: AtomicBool,
    /// Le dossier des ressources (la complétion par Tab y lit leurs noms).
    scriptings: std::path::PathBuf,
}

impl Layer {
    /// Les essais : la couche entière sur le dossier de ressources des réglages ; le côté serveur sur son fil, relié au
    /// client en mémoire, ou sans lui (`server: false`) un client qui démarre seul ce que `server.cfg` demande.
    pub fn assembler(settings: Settings, host: Arc<dyn Host>, output: Output, clock: Clock) -> Layer {
        let catalog = Arc::new(Catalog::read(&settings.scriptings));
        let scriptings = settings.scriptings.clone();
        for r in &catalog.notes {
            output.alert(r);
        }
        let mut natives = TableNatives::guarded_by(&host.native_guards());
        natives.allowed_exploration = settings.natives_exploration;
        if let Some(folder) = &settings.natives {
            natives.add_folder(folder);
        }
        for r in &natives.refusal {
            output.alert(&format!("native table: {r}"));
        }
        for r in &natives.replaced {
            tracing::info!("lua : table des natives : {r} remplacée");
        }
        let natives = Arc::new(natives);
        let configuration =
            if settings.start_none { Configuration::default() } else { Configuration::read(&catalog) };
        tracing::info!(
            "lua : {} ressource(s) dans {}, {} à démarrer, {} natives connues, côté serveur {}",
            catalog.manifests.len(),
            settings.scriptings.display(),
            configuration.to_start().len(),
            natives.count(),
            if settings.server { "sur son fil" } else { "éteint" }
        );
        let (to_client, orders) = channel();
        let client_snapshot = Arc::new(Mutex::new(Snapshot::default()));
        let server_snapshot = Arc::new(Mutex::new(Snapshot::default()));
        let mut setup = client::Setup {
            settings: settings.clone(),
            clock: clock.clone(),
            output: output.clone(),
            catalog: catalog.clone(),
            natives: natives.clone(),
            host,
            transport: None,
            orders,
            snapshot: client_snapshot.clone(),
            alone: None,
        };
        let (mut to_server, mut server_thread) = (None, None);
        if settings.server {
            let (server_endpoint, socket) = crate::transport::in_memory();
            setup.transport = Some(Box::new(socket.attach()));
            let (send_inputs, inputs) = channel();
            let in_flight = Arc::new(AtomicBool::new(false));
            let mut server_endpoint = server_endpoint;
            server_endpoint.at_wake(server::wake(send_inputs.clone(), in_flight.clone()));
            let n = server::Setup {
                settings: settings.clone(),
                clock,
                output: output.clone(),
                catalog,
                natives,
                transport: Box::new(server_endpoint),
                snapshot: server_snapshot.clone(),
            };
            let for_client = to_client.clone();
            let thread_output = output.clone();
            let lance = std::thread::Builder::new().name("macca-lua-serveur".into()).spawn(move || {
                // Une panique ne doit pas se perdre en silence : le fil s'arrête, et c'est dit.
                let done = catch_unwind(AssertUnwindSafe(|| {
                    let server = Server::new(n);
                    server.apply(&configuration);
                    server::run(&server, &inputs, &in_flight, move |catalog| {
                        let _ = for_client.send(Order::Catalog(catalog));
                    });
                }));
                if done.is_err() {
                    thread_output.alert(
                        "the server side of the Lua runtime stopped after an internal error (see the log)",
                    );
                }
            });
            match lance {
                Ok(thread) => {
                    server_thread = Some(thread);
                    to_server = Some(send_inputs);
                }
                Err(e) => output.alert(&format!("could not start the server thread ({e}): the server side is unavailable")),
            }
        } else {
            // Pas de serveur : le client démarre lui-même ce que `server.cfg` demande.
            for r in &configuration.notes {
                output.alert(r);
            }
            let wanted: Vec<String> =
                configuration.to_start().into_iter().filter(|n| !settings.off(n)).collect();
            let (plan, notes) = startup_plan(&catalog, &wanted);
            for r in &notes {
                output.alert(r);
            }
            setup.alone = Some(Alone {
                resources: plan.into_iter().filter(|n| !settings.off(n)).collect(),
                convars: configuration.convars().into_iter().map(|(n, v, _)| (n, v)).collect(),
            });
        }
        Layer {
            number: NUMBERS.fetch_add(1, Relaxed),
            output,
            to_client,
            to_server,
            setup: Mutex::new(Some(setup)),
            client_snapshot,
            server_snapshot,
            server_thread: Mutex::new(server_thread),
            off: AtomicBool::new(false),
            scriptings,
        }
    }

    /// La couche du jeu en Mode Multiplayer, sur les ressources reçues et le transport vers le serveur : le client ne
    /// démarre que ce que le serveur dit, et les commandes du moteur partent au serveur, qui a les droits.
    pub fn multiplayer(
        settings: Settings,
        host: Arc<dyn Host>,
        catalog: Arc<Catalog>,
        transport: Box<dyn Transport>,
    ) -> Layer {
        Layer::assembler_client(settings, host, Output::journal(), Clock::real(), catalog, transport)
    }

    /// La même, avec cette sortie et cette horloge (les essais donnent les leurs).
    pub fn assembler_client(
        settings: Settings,
        host: Arc<dyn Host>,
        output: Output,
        clock: Clock,
        catalog: Arc<Catalog>,
        transport: Box<dyn Transport>,
    ) -> Layer {
        for r in &catalog.notes {
            output.alert(r);
        }
        for (name, e) in &catalog.errors {
            output.alert(&format!("{name}: {e}"));
        }
        // Les natives du programme seulement, sans dossier de tables ; l'exploration suit les réglages du jeu.
        let mut natives = TableNatives::guarded_by(&host.native_guards());
        natives.allowed_exploration = settings.natives_exploration;
        let natives = Arc::new(natives);
        tracing::info!(
            "lua : {} ressource(s) reçue(s) du serveur, {} natives connues",
            catalog.manifests.len(),
            natives.count()
        );
        let (to_client, orders) = channel();
        let client_snapshot = Arc::new(Mutex::new(Snapshot::default()));
        let setup = client::Setup {
            settings: settings.clone(),
            clock,
            output: output.clone(),
            catalog,
            natives,
            host,
            transport: Some(transport),
            orders,
            snapshot: client_snapshot.clone(),
            alone: None,
        };
        Layer {
            number: NUMBERS.fetch_add(1, Relaxed),
            output,
            to_client,
            to_server: None,
            setup: Mutex::new(Some(setup)),
            client_snapshot,
            server_snapshot: Arc::new(Mutex::new(Snapshot::default())),
            server_thread: Mutex::new(None),
            off: AtomicBool::new(false),
            scriptings: settings.scriptings,
        }
    }

    /// La valeur d'une convar vue par le client (les `setr` du serveur) ; `None` pendant un tick (le verrou est pris)
    /// ou si elle n'existe pas. Pour l'hôte : les densités de la population.
    pub fn convar_client(&self, name: &str) -> Option<String> {
        let clients = CLIENTS.try_lock().ok()?;
        let (_, client) = clients.iter().find(|(n, _)| *n == self.number)?;
        client.0.engine().convar(name)
    }

    /// L'horloge commune du client, une fois né ; `None` pendant un tick (verrou pris).
    pub fn server_clock(&self) -> Option<crate::time::ServerClock> {
        let clients = CLIENTS.try_lock().ok()?;
        let (_, client) = clients.iter().find(|(n, _)| *n == self.number)?;
        Some(client.0.server_clock())
    }

    /// Le tick du client : **une fois par image**, dans le contexte d'un script du jeu (les natives en ont besoin), sur
    /// n'importe quel fil du système, jamais deux à la fois. Le premier appel fait naître le client. Ne panique pas.
    pub fn tick_client(&self) {
        if self.off.load(Relaxed) {
            return;
        }
        let done = catch_unwind(AssertUnwindSafe(|| {
            let mut clients = clients();
            if let Some((_, client)) = clients.iter().find(|(n, _)| *n == self.number) {
                client.0.tick();
                return;
            }
            let setup = self.setup.lock().ok().and_then(|mut n| n.take());
            if let Some(n) = setup {
                let client = Client::new(n);
                client.tick();
                clients.push((self.number, SharedClient(client)));
            }
        }));
        if done.is_err() {
            self.off.store(true, Relaxed);
            tracing::error!("lua : erreur interne dans le tick du client : la couche Lua s'éteint pour cette partie");
            self.output.alert("internal Lua runtime error: scripting is disabled for this session (see the log)");
        }
    }

    /// Une ligne de commande, comme tapée dans la console F8. De n'importe quel fil.
    pub fn command(&self, text: &str) {
        let words = split(text, false);
        let Some(first) = words.first().map(|m| m.to_lowercase()) else { return };
        match first.as_str() {
            "help" => self.help(),
            "resmon" => {
                for line in crate::resmon::array(&self.resmon()) {
                    self.output.line(&line);
                }
            }
            "resources" | "list" => self.list(),
            // Ce que le serveur décide : droit à lui, même si le jeu ne tourne pas encore ses ticks.
            "start" | "ensure" | "stop" | "restart" | "refresh" | "set" | "setr" | "sets"
                if self.to_server.is_some() =>
            {
                if let Some(s) = &self.to_server {
                    let _ = s.send(Input::Command(text.to_owned()));
                }
            }
            // Le reste va au client, qui le passe au serveur s'il ne le connaît pas.
            _ => {
                let _ = self.to_client.send(Order::Command(text.to_owned()));
            }
        }
    }

    /// Déclenche un événement local côté client, au prochain tick (ce que le jeu a à dire aux ressources : le monde
    /// est chargé, une touche…). De n'importe quel fil.
    pub fn client_event(&self, name: &str, arguments: Vec<ScriptValue>) {
        let _ = self.to_client.send(Order::Event(name.to_owned(), arguments));
    }

    /// Une touche du clavier (code Windows) enfoncée ou relâchée, pour les raccourcis. De n'importe quel fil.
    pub fn key(&self, vk: u16, pressed: bool) {
        let _ = self.to_client.send(Order::Key(vk, pressed));
    }

    /// Le joueur choisit la touche d'une commande. De n'importe quel fil.
    pub fn rebind(&self, command: &str, device: u8, code: Option<u16>) {
        let _ = self.to_client.send(Order::Rebind(command.to_owned(), device, code));
    }

    /// La réponse à une saisie, remise au prochain tick. De n'importe quel fil.
    pub fn typed(&self, id: u32, text: Option<String>) {
        let _ = self.to_client.send(Order::Typed(id, text));
    }

    /// Un rappel de la page web d'une ressource, remis à ses gestionnaires au prochain tick. De n'importe quel fil.
    pub fn page_callback(&self, id: u64, resource: &str, name: &str, body: &[u8]) {
        let _ = self.to_client.send(Order::PageCallback(id, resource.to_owned(), name.to_owned(), body.to_vec()));
    }

    /// Les mots que la console F8 complète par Tab : les commandes (de la couche et des ressources), puis les
    /// ressources du dossier, triées.
    pub fn completions(&self) -> (Vec<String>, Vec<String>) {
        let mut commands: Vec<String> = COMMANDS.iter().map(|c| (*c).to_owned()).collect();
        for snapshot in [&self.client_snapshot, &self.server_snapshot] {
            if let Ok(r) = snapshot.lock() {
                commands.extend(r.commands.iter().cloned());
            }
        }
        commands.sort_unstable();
        commands.dedup();
        let resources = Catalog::read(&self.scriptings).manifests.into_keys().collect();
        (commands, resources)
    }

    /// Le temps et l'état de chaque ressource, des deux côtés (le relevé du client paraît deux fois par seconde, celui
    /// du serveur à chaque tick). De n'importe quel fil.
    pub fn resmon(&self) -> Vec<ResmonLine> {
        let mut lines = self.client_snapshot.lock().map(|r| r.lines.clone()).unwrap_or_default();
        lines.extend(self.server_snapshot.lock().map(|r| r.lines.clone()).unwrap_or_default());
        lines
    }

    fn help(&self) {
        for line in HELP {
            self.output.line(line);
        }
        let commands = |r: &Arc<Mutex<Snapshot>>| r.lock().map(|r| r.commands.clone()).unwrap_or_default();
        let (client, server) = (commands(&self.client_snapshot), commands(&self.server_snapshot));
        if !client.is_empty() {
            self.output.line(&format!("resource commands (client): {}", client.join(", ")));
        }
        if !server.is_empty() {
            self.output.line(&format!("resource commands (server): {}", server.join(", ")));
        }
    }

    fn list(&self) {
        let lines = self.resmon();
        if lines.is_empty() {
            self.output.line("no resources are running");
            return;
        }
        let mut names: Vec<&str> = lines.iter().map(|l| l.resource.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        for name in names {
            let sides: Vec<String> = lines
                .iter()
                .filter(|l| l.resource == name)
                .map(|l| {
                    let side = if l.server { "server" } else { "client" };
                    format!("{side} (threads: {}, handlers: {})", l.threads, l.handlers)
                })
                .collect();
            self.output.line(&format!("  {name}: {}", sides.join(", ")));
        }
    }

    /// La fin de la partie : arrête le côté serveur et attend son fil ; appelée depuis le fil du jeu, arrête aussi les
    /// ressources du client.
    pub fn stop(&self) {
        let _ = self.stop_client();
        self.stop_server();
    }

    /// À appeler sur le propriétaire du client, en contexte script pour les onResourceStop.
    pub fn stop_client(&self) -> bool {
        self.off.store(true, Relaxed);
        catch_unwind(AssertUnwindSafe(|| {
            let client = {
                let mut clients = clients();
                let place = clients.iter().position(|(n, _)| *n == self.number);
                place.map(|p| clients.remove(p).1)
            };
            // (Hors du verrou : l'arrêt fait tourner les `onResourceStop` des scripts.)
            match client {
                Some(c) => {
                    c.0.stop();
                    true
                }
                None => false,
            }
        })).unwrap_or(false)
    }

    /// La jointure peut attendre. Depuis un fil de coordination.
    pub fn stop_server(&self) {
        self.off.store(true, Relaxed);
        if let Some(s) = &self.to_server {
            let _ = s.send(Input::Stop);
        }
        let thread = self.server_thread.lock().ok().and_then(|mut f| f.take());
        if let Some(thread) = thread {
            // Une échéance : un script du serveur qui ne rend pas la main ne bloque pas la fermeture du jeu, qui a la
            // sienne ; au-delà, le fil est laissé au processus qui se termine.
            let start = std::time::Instant::now();
            while !thread.is_finished() && start.elapsed() < std::time::Duration::from_millis(600) {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            if thread.is_finished() {
                let _ = thread.join();
            } else {
                tracing::warn!("lua : le fil du serveur n'a pas fini en 600 ms : laissé à la fermeture du jeu");
            }
        }
    }
}

impl Drop for Layer {
    fn drop(&mut self) {
        self.stop();
    }
}
