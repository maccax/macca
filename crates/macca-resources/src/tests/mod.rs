//! Les essais de la couche entière, sans le jeu : le [`Bench`] monte un dossier de ressources, un serveur et un client
//! reliés en mémoire, un faux hôte et une horloge manuelle, tout sur le fil de l'essai.

mod rights;
mod bans;
mod bags;
mod connecting;
mod compat;
mod database;
mod doors;
mod http;
mod events;
mod examples;
mod exports;
mod javascript;
mod threads;
mod limits;
mod catalog;
mod memory;
mod admin_menu;
mod measures;
mod names;
mod natives;
mod notices;
mod tools;
mod pages;
mod portraits;
mod shortcuts;
mod network;
mod resources;
mod returns;
mod robustness;
mod sync;
mod reference_cards;
mod seats;
mod shared;
mod texts;
mod visits;
mod voice;

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::client::{self, Client, Order, Snapshot, Alone};
use crate::clock::Clock;
use crate::host::FakeHost;
use crate::natives::TableNatives;
use crate::settings::Settings;
use crate::scriptings::{Catalog, Configuration};
use crate::server::{self, Server};
use crate::output::Output;
use crate::transport::Socket;

/// Le début de tout manifeste d'essai (les règles de Macca).
pub(crate) const BASE: &str = "fx_version 'cerulean'\n";

pub(crate) struct Bench {
    /// Le dossier des ressources ; `_temporary` le tient en vie quand c'est un dossier d'essai.
    root: PathBuf,
    _temporary: Option<tempfile::TempDir>,
    pub clock: Clock,
    pub host: Arc<FakeHost>,
    pub settings: Settings,
    /// Des natives d'essai, en plus de la table du dépôt.
    pub natives: String,
    /// Des noms remplacés d'essai (`natives/old-names.tsv`).
    pub old_names: String,
    output: Output,
    written: Arc<Mutex<Vec<String>>>,
    /// Les ressources écrites par [`Bench::resource`], dans l'ordre : le `resources.cfg` par défaut.
    created: Vec<String>,
    pub server: Option<Server>,
    pub client: Option<Client>,
    /// Un second joueur, pour les envois à tous.
    pub second: Option<Client>,
    pub orders: Option<Sender<Order>>,
    socket: Option<Socket>,
    /// Le relevé que publie le serveur.
    pub server_snapshot: Arc<Mutex<Snapshot>>,
    /// Une synchronisation des entités, branchée sur le serveur avant l'arrivée du client.
    pub sync: Option<std::rc::Rc<dyn crate::sync::EntitySync>>,
    /// Les requêtes HTTP du serveur, sans réseau.
    pub http: Option<std::rc::Rc<dyn crate::http::Http>>,
    /// Les bases de données du serveur, sans base.
    pub database: Option<std::rc::Rc<dyn crate::database::Database>>,
    /// La dernière liste d'IP bannies donnée au transport du serveur (`banned_addresses`).
    pub banned_addresses: Arc<Mutex<Option<Vec<(std::net::IpAddr, u64, String)>>>>,
    /// La porte d'un serveur plein, telle que la couche l'a dite au transport ; une ressource regarde-t-elle qui arrive.
    pub door: Arc<std::sync::atomic::AtomicBool>,
    pub filtered: Arc<std::sync::atomic::AtomicBool>,
    /// Combien elle en retient, telle que la couche l'a dit.
    pub held: Arc<std::sync::atomic::AtomicUsize>,
    /// Ceux qui attendent dans leur lanceur, sans leur jeu.
    pub away: Arc<Mutex<std::collections::BTreeSet<u32>>>,
    /// Chaque joueur prouve son identité, comme par le vrai réseau : `macca:1`, `macca:2`.
    pub proven: bool,
}

/// Le transport du serveur, qui garde la liste des IP bannies qu'on lui donne.
struct BanWatch {
    inside: crate::transport::ServerEndpoint,
    proven: bool,
    seen: Arc<Mutex<Option<Vec<(std::net::IpAddr, u64, String)>>>>,
    door: Arc<std::sync::atomic::AtomicBool>,
    filtered: Arc<std::sync::atomic::AtomicBool>,
    held: Arc<std::sync::atomic::AtomicUsize>,
    away: Arc<Mutex<std::collections::BTreeSet<u32>>>,
}

impl crate::transport::Transport for BanWatch {
    fn send(&mut self, target: crate::transport::Target, message: crate::transport::Message) -> Result<(), String> {
        self.inside.send(target, message)
    }

    fn receive(&mut self) -> Option<(crate::transport::Origin, crate::transport::Message)> {
        let mut received = self.inside.receive();
        if let Some((crate::transport::Origin::Player(player), crate::transport::Message::Arrival { identifiers, .. })) = &mut received
            && self.proven
        {
            identifiers.push(format!("macca:{player}"));
        }
        received
    }

    fn at_wake(&mut self, wake: crate::transport::Wake) {
        self.inside.at_wake(wake);
    }

    fn catalog(&mut self) -> Option<Arc<Catalog>> {
        self.inside.catalog()
    }

    fn banned_addresses(&mut self, list: Vec<(std::net::IpAddr, u64, String)>) {
        *self.seen.lock().unwrap() = Some(list);
    }

    fn door(&mut self, open: bool, filtered: bool, held: usize) {
        self.held.store(held, std::sync::atomic::Ordering::SeqCst);
        self.door.store(open, std::sync::atomic::Ordering::SeqCst);
        self.filtered.store(filtered, std::sync::atomic::Ordering::SeqCst);
    }

    fn away(&self, player: u32) -> bool {
        self.away.lock().unwrap().contains(&player)
    }

    fn resume(&mut self) -> Option<(u32, std::time::Duration)> {
        self.inside.resume()
    }
}

impl Bench {
    pub fn new() -> Bench {
        Bench::with_clock(Clock::manual())
    }

    pub fn with_clock(clock: Clock) -> Bench {
        let folder = tempfile::tempdir().unwrap();
        let mut b = Bench::on(folder.path(), clock);
        b._temporary = Some(folder);
        b
    }

    /// Un banc sur un dossier de ressources qui existe déjà (celui du dépôt).
    pub fn on(root: &Path, clock: Clock) -> Bench {
        let (output, written) = Output::memory();
        let settings = Settings::for_data(root);
        Bench {
            root: root.to_path_buf(),
            _temporary: None,
            clock,
            host: Arc::new(FakeHost::new()),
            settings,
            natives: String::new(),
            old_names: String::new(),
            output,
            written,
            created: Vec::new(),
            server: None,
            client: None,
            second: None,
            orders: None,
            socket: None,
            server_snapshot: Arc::new(Mutex::new(Snapshot::default())),
            sync: None,
            http: None,
            database: None,
            banned_addresses: Arc::new(Mutex::new(None)),
            door: Arc::default(),
            filtered: Arc::default(),
            held: Arc::default(),
            away: Arc::default(),
            proven: false,
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn write(&self, path: &str, text: &str) {
        crate::manifest::tests::write(self.root(), path, text);
    }

    /// Écrit une ressource : la suite de son manifeste et ses fichiers.
    pub fn resource(&mut self, name: &str, manifest: &str, files: &[(&str, &str)]) {
        self.write(&format!("{name}/fxmanifest.lua"), &format!("{BASE}{manifest}\n"));
        for (path, code) in files {
            self.write(&format!("{name}/{path}"), code);
        }
        if !self.created.iter().any(|n| n == name) {
            self.created.push(name.to_owned());
        }
    }

    /// Une ressource d'un fichier par côté (`cl.lua`, `sv.lua`) ; un code vide : pas de fichier de ce côté.
    pub fn simple(&mut self, name: &str, code_client: &str, server_code: &str) {
        let (mut manifest, mut files) = (String::new(), Vec::new());
        if !code_client.is_empty() {
            manifest.push_str("client_script 'cl.lua'\n");
            files.push(("cl.lua", code_client));
        }
        if !server_code.is_empty() {
            manifest.push_str("server_script 'sv.lua'\n");
            files.push(("sv.lua", server_code));
        }
        self.resource(name, &manifest, &files);
    }

    fn catalog(&self) -> Arc<Catalog> {
        if !self.root().join("resources.cfg").is_file() {
            let cfg: String = self.created.iter().map(|n| format!("ensure {n}\n")).collect();
            self.write("resources.cfg", &cfg);
        }
        Arc::new(Catalog::read(self.root()))
    }

    fn table(&self) -> Arc<TableNatives> {
        // Quelques gardes de `natives/guards.tsv`, que l'hôte donne en jeu.
        let guards = [(10149, "CreateItemSet", "reserve:item_sets>100"), (10050, "ApplyForceToEntityCenterOfMass", "entities"), (10340, "GetEntitiesNearPoint", "room"), (16231, "SetBinkMovie", "variant<=0!"), (15343, "PlayBinkMovie", "movie<8"), (15054, "GetBinkMovieState", "movie<8"), (15249, "SetEntityBinkMovie", "movie<8?"), (15249, "SetEntityBinkMovie", "screen<=0!"), (15249, "SetEntityBinkMovie", "entities"), (14591, "GetDoorIdFromHash", "doors"), (15089, "SetDoorActionFlags", "doors"), (13508, "PlayPedAmbientSpeechNative", "parts:ped=14"), (10797, "IsPedMale", "parts:ped=12"), (13069, "SetVehicleHandbrake", "vehicle_parts:vehicle=0c")];
        let mut t = TableNatives::guarded_by(&guards.map(|(id, name, guard)| format!("{id}\t{name}\t{guard}\tessai")).join("\n"));
        t.add("essai.tsv", &self.natives);
        t.add_old_names(&self.old_names);
        assert!(t.refusal.is_empty(), "{:?}", t.refusal);
        Arc::new(t)
    }

    fn client_birth(&mut self, catalog: Arc<Catalog>, socket: Option<&Socket>, alone: Option<Alone>) -> Client {
        let transport = socket.map(|p| Box::new(p.attach()) as Box<dyn crate::transport::Transport>);
        self.birth_client_on(catalog, transport, alone)
    }

    /// Le même, avec ce transport.
    fn birth_client_on(
        &mut self,
        catalog: Arc<Catalog>,
        transport: Option<Box<dyn crate::transport::Transport>>,
        alone: Option<Alone>,
    ) -> Client {
        let (send, orders) = channel();
        self.orders.get_or_insert(send);
        Client::new(client::Setup {
            settings: self.settings.clone(),
            clock: self.clock.clone(),
            output: self.output.clone(),
            catalog,
            natives: self.table(),
            host: self.host.clone(),
            transport,
            orders,
            snapshot: Arc::new(Mutex::new(Snapshot::default())),
            alone,
        })
    }

    /// Lance le serveur (qui applique `resources.cfg`) et un client, reliés en mémoire, puis fait quelques tours : le
    /// client est admis et a démarré ses ressources.
    pub fn launch(&mut self) {
        let catalog = self.catalog();
        self.launch_with(catalog.clone(), catalog);
    }

    /// Comme [`Bench::launch`], le client sur son propre catalogue (le multijoueur : ce qu'il a reçu, en mémoire).
    pub fn launch_with(&mut self, catalog: Arc<Catalog>, from_client: Arc<Catalog>) {
        self.launch_envelope(catalog, from_client, |endpoint| Box::new(endpoint));
    }

    /// Comme [`Bench::launch_with`], le transport du client enveloppé par `wrap` (un
    /// essai qui se met entre le transport et le client, comme le réseau).
    pub fn launch_envelope(
        &mut self,
        catalog: Arc<Catalog>,
        from_client: Arc<Catalog>,
        wrap: impl FnOnce(crate::transport::ClientEndpoint) -> Box<dyn crate::transport::Transport>,
    ) {
        let same = Arc::ptr_eq(&catalog, &from_client);
        let (server_endpoint, socket) = crate::transport::in_memory();
        let server = Server::new(server::Setup {
            settings: Settings { language: None, ..self.settings.clone() },
            clock: self.clock.clone(),
            output: self.output.clone(),
            catalog: catalog.clone(),
            natives: self.table(),
            transport: Box::new(BanWatch {
                inside: server_endpoint,
                proven: self.proven,
                seen: self.banned_addresses.clone(),
                door: self.door.clone(),
                filtered: self.filtered.clone(),
                held: self.held.clone(),
                away: self.away.clone(),
            }),
            snapshot: self.server_snapshot.clone(),
        });
        if let Some(h) = self.http.clone() {
            server.attach_http(h);
        }
        if let Some(d) = self.database.clone() {
            server.attach_database(d);
        }
        server.apply(&Configuration::read(&catalog));
        if let Some(s) = self.sync.clone() {
            server.attach_sync(s);
        }
        let transport = wrap(socket.attach());
        self.client = Some(self.birth_client_on(from_client, Some(transport), None));
        // Comme la couche assemblée : le dossier relu par le serveur (`refresh`) est donné au client qui lit le même.
        let for_client = self.orders.clone().unwrap();
        if same {
            server.engine().at_each_catalog(move |c| {
                let _ = for_client.send(Order::Catalog(c));
            });
        }
        self.server = Some(server);
        self.socket = Some(socket);
        self.rounds(3);
    }

    /// Branche un second joueur sur le même serveur.
    pub fn player_second(&mut self) {
        let catalog = self.catalog();
        let socket = self.socket.clone().unwrap();
        self.second = Some(self.client_birth(catalog, Some(&socket), None));
        self.rounds(3);
    }

    /// Lance un client sans serveur, qui démarre lui-même ce que `resources.cfg` demande.
    pub fn launch_client_alone(&mut self) {
        let catalog = self.catalog();
        let cfg = Configuration::read(&catalog);
        let convars = cfg.convars().into_iter().map(|(n, v, _)| (n, v)).collect();
        let alone = Alone { resources: cfg.to_start(), convars };
        self.client = Some(self.client_birth(catalog, None, Some(alone)));
        self.rounds(1);
    }

    /// Un tour : le serveur traite ses messages et fait un tick, puis chaque client fait un tick.
    pub fn round(&self) {
        if let Some(s) = &self.server {
            s.receive();
            s.tick();
        }
        for c in self.client.iter().chain(&self.second) {
            c.tick();
        }
    }

    pub fn rounds(&self, n: usize) {
        for _ in 0..n {
            self.round();
        }
    }

    /// Le joueur `player` revient d'une coupure de `ms` millisecondes, comme le dirait le réseau.
    pub fn resume(&self, player: u32, ms: u64) {
        self.socket.as_ref().expect("le serveur est lancé").resume(player, Duration::from_millis(ms));
    }

    /// Avance l'horloge manuelle, puis fait un tour.
    pub fn advance(&self, ms: u64) {
        self.clock.advance(Duration::from_millis(ms));
        self.round();
    }

    /// Laisse jouer `ms` millisecondes, un tour toutes les 50 : l'heure du jeu avance avec celle de la couche.
    pub fn play(&self, ms: u64) {
        for _ in 0..ms.div_ceil(50) {
            self.host.set_time(crate::host::Host::game_time_ms(&*self.host) + 50);
            self.advance(50);
        }
    }

    /// Ce qui a été écrit depuis la dernière lecture.
    pub fn lines(&self) -> Vec<String> {
        std::mem::take(&mut *self.written.lock().unwrap())
    }

    /// Ce qui a été écrit depuis la dernière lecture, en un seul texte (pour `contains`).
    pub fn text(&self) -> String {
        self.lines().join("\n")
    }

    /// Une ligne de commande, comme tapée dans la console : elle passe par le client, au tour suivant.
    pub fn command(&self, text: &str) {
        self.orders.as_ref().unwrap().send(Order::Command(text.to_owned())).unwrap();
    }

    /// Une ligne de commande donnée droit au serveur (ce que fait la couche pour `start`, `stop`…).
    pub fn server_command(&self, text: &str) {
        self.server.as_ref().unwrap().command(text);
    }

    /// Fait passer le ramasse-miettes dans l'état d'une ressource côté client. (Les scripts ne le peuvent pas : le bac à
    /// sable de Luau ne leur laisse que `collectgarbage('count')`, le nettoyage est l'affaire de la couche.)
    pub fn collect_client(&self, resource: &str) {
        let engine = self.client.as_ref().unwrap().engine();
        let res = engine.active(resource).unwrap_or_else(|| panic!("{resource} ne tourne pas côté client"));
        res.lua.gc_collect().unwrap();
        res.lua.gc_collect().unwrap();
    }

    /// Évalue du Lua dans l'état d'une ressource côté client.
    pub fn client_side<R: mlua::FromLuaMulti>(&self, resource: &str, code: &str) -> R {
        let engine = self.client.as_ref().unwrap().engine();
        let res = engine.active(resource).unwrap_or_else(|| panic!("{resource} ne tourne pas côté client"));
        res.lua.load(code).eval().unwrap()
    }

    /// Évalue du Lua dans l'état d'une ressource côté serveur.
    pub fn server_side<R: mlua::FromLuaMulti>(&self, resource: &str, code: &str) -> R {
        let engine = self.server.as_ref().unwrap().engine();
        let res = engine.active(resource).unwrap_or_else(|| panic!("{resource} ne tourne pas côté serveur"));
        res.lua.load(code).eval().unwrap()
    }

    pub fn runs_side_client(&self, resource: &str) -> bool {
        self.client.as_ref().unwrap().engine().active(resource).is_some()
    }

    pub fn runs_side_server(&self, resource: &str) -> bool {
        self.server.as_ref().unwrap().engine().active(resource).is_some()
    }
}

/// Une ressource des deux côtés, de bout en bout.
#[test]
fn sides_two_resource() {
    let mut b = Bench::new();
    b.simple(
        "sp-essai",
        "print('client', GetCurrentResourceName(), IsDuplicityVersion())\n\
         RegisterNetEvent('sp-essai:client:reponse', function(texte, n) print('reçu', texte, n, source) end)\n\
         CreateThread(function() Wait(100) TriggerServerEvent('sp-essai:server:question', 'salut', 41) end)",
        "print('serveur', GetCurrentResourceName(), IsDuplicityVersion(), GetMaccaVersion())\n\
         RegisterNetEvent('sp-essai:server:question', function(texte, n)\n\
             TriggerClientEvent('sp-essai:client:reponse', source, texte:upper(), n + 1)\n\
         end)",
    );
    b.launch();
    assert_eq!(b.lines(), ["[sp-essai/server] serveur\tsp-essai\ttrue\t0.0.0", "[sp-essai] client\tsp-essai\tfalse"]);
    b.rounds(3);
    assert!(b.lines().is_empty());
    b.advance(100);
    b.rounds(2);
    assert_eq!(b.lines(), ["[sp-essai] reçu\tSALUT\t42\t65535"]);
}
