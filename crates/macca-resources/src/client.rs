//! Le côté client de la couche Lua. L'hôte appelle [`Client::tick`] une fois par image sur le fil du jeu, seul fil où
//! ce Lua tourne : `Wait(0)` veut dire « à l'image suivante ». Le tick n'attend jamais ; le client
//! naît sur ce fil à son premier tick, de ce que porte [`Setup`], car l'état Lua ne change pas de fil.

use std::rc::Rc;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

use crate::clock::Clock;
use crate::host::Host;
use crate::engine::{Side, Engine, Source};
use crate::natives::TableNatives;
use crate::settings::Settings;
use crate::resmon::ResmonLine;
use crate::scriptings::Catalog;
use crate::output::Output;
use crate::transport::Transport;
use crate::value::ScriptValue;

/// Ce qu'on demande au client depuis un autre fil ; fait au tick suivant.
#[derive(Clone, Debug)]
pub enum Order {
    /// Une ligne de commande (la console F8).
    Command(String),
    /// Un événement local à déclencher (l'hôte : le monde est chargé, une touche…).
    Event(String, Vec<ScriptValue>),
    /// Le dossier des ressources a été relu.
    Catalog(Arc<Catalog>),
    /// Un rappel de la page web d'une ressource (`fetch("https://<resource>/<name>")`) : numéro, ressource, nom, corps.
    PageCallback(u64, String, String, Vec<u8>),
    /// Une touche du clavier (code Windows) enfoncée ou relâchée dans la fenêtre du jeu (`RegisterKeyMapping`).
    Key(u16, bool),
    /// Le joueur choisit la touche d'une commande, sur un appareil ; `None` : celle du créateur.
    Rebind(String, u8, Option<u16>),
    /// La réponse du joueur à une saisie : son numéro, et le texte, ou rien s'il abandonne.
    Typed(u32, Option<String>),
}

/// L'état des ressources d'un côté, publié de temps en temps pour qui le lit d'un autre fil.
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub lines: Vec<ResmonLine>,
    /// Les commandes des ressources de ce côté.
    pub commands: Vec<String>,
    /// Côté serveur : les joueurs (vide chez un joueur).
    pub players: Vec<PublicPlayer>,
    /// Côté serveur : ce que pèse le fil des scripts, tenu à jour par lui.
    pub load: Arc<crate::server::Load>,
    /// Côté serveur : ce que la dernière commande `why` a trouvé, pour qui le prend.
    pub found: Option<crate::resmon::Found>,
    /// Côté serveur : ce qui est arrivé aux joueurs depuis qu'on l'a pris.
    pub visits: crate::visits::Visits,
}

/// Un joueur vu du serveur, pour ce qu'il publie de lui (`/players.json`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PublicPlayer {
    pub id: u32,
    /// Sans caractère de contrôle, 64 au plus (« Player n » s'il est vide).
    pub name: String,
    /// `ip:…`, `macca:…` et ceux que les ressources voient.
    pub identifiers: Vec<String>,
}

/// Ce qu'un client seul (sans côté serveur) doit démarrer lui-même.
#[derive(Clone, Debug, Default)]
pub struct Alone {
    pub resources: Vec<String>,
    pub convars: Vec<(String, String)>,
}

/// De quoi faire naître le client sur le fil du jeu.
pub struct Setup {
    pub settings: Settings,
    pub clock: Clock,
    pub output: Output,
    pub catalog: Arc<Catalog>,
    pub natives: Arc<TableNatives>,
    pub host: Arc<dyn Host>,
    /// Le bout du transport vers le serveur ; `None` : pas de serveur.
    pub transport: Option<Box<dyn Transport>>,
    pub orders: Receiver<Order>,
    pub snapshot: Arc<Mutex<Snapshot>>,
    /// Sans serveur : ce que le client démarre lui-même.
    pub alone: Option<Alone>,
}

/// Le relevé est publié toutes les tant de microsecondes.
pub(crate) const SNAPSHOT_PERIOD: u64 = 500_000;

pub struct Client {
    engine: Rc<Engine>,
    orders: Receiver<Order>,
    snapshot: Arc<Mutex<Snapshot>>,
    snapshot_next: std::cell::Cell<u64>,
    /// L'âge de la liste des commandes publiée ([`Engine::generation`]).
    commands_of: std::cell::Cell<Option<u64>>,
}

impl Client {
    /// Fait naître le client : à appeler sur le fil qui fera les ticks.
    pub fn new(n: Setup) -> Client {
        let with_server = n.transport.is_some();
        let engine = Engine::new(crate::engine::Setup {
            side: Side::Client,
            settings: n.settings,
            clock: n.clock,
            output: n.output,
            catalog: n.catalog,
            natives: n.natives,
            host: Some(n.host),
            transport: n.transport,
        });
        if with_server {
            engine.introduce();
        }
        if let Some(alone) = n.alone {
            for (name, value) in &alone.convars {
                engine.place_convar(name, value, false);
            }
            for name in &alone.resources {
                if let Err(e) = engine.start(name) {
                    engine.output.alert(&e);
                }
            }
        }
        Client { engine, orders: n.orders, snapshot: n.snapshot, snapshot_next: std::cell::Cell::new(0), commands_of: std::cell::Cell::new(None) }
    }

    /// Un tick : une fois par image, sur le fil du jeu.
    pub fn tick(&self) {
        self.engine.wakes();
        while let Ok(order) = self.orders.try_recv() {
            match order {
                Order::Command(text) => self.engine.command_line(&text),
                Order::Event(name, arguments) => {
                    self.engine.trigger(&name, &arguments, Source::Locale);
                }
                Order::Catalog(catalog) => self.engine.change_catalog(catalog),
                Order::PageCallback(id, resource, name, body) => self.engine.page_callback(id, &resource, &name, &body),
                Order::Key(vk, pressed) => self.engine.key(vk, pressed),
                Order::Rebind(command, device, code) => self.engine.rebind(&command, device, code),
                Order::Typed(id, text) => self.engine.typed(id, text.as_deref()),
            }
        }
        self.engine.deliver_game_events();
        let now = self.engine.tick();
        self.engine.tell_keys();
        if now >= self.snapshot_next.get() {
            self.snapshot_next.set(now + SNAPSHOT_PERIOD);
            // Sans attendre : si quelqu'un lit le relevé à cet instant, il sera publié au tour suivant.
            if let Ok(mut r) = self.snapshot.try_lock() {
                r.lines = self.engine.snapshot();
                // Des centaines de noms à copier et à trier : seulement quand une ressource ou une commande arrive ou part.
                let generation = Some(self.engine.generation());
                if self.commands_of.replace(generation) != generation {
                    r.commands = self.engine.commands_names();
                }
            } else {
                self.snapshot_next.set(now);
            }
        }
    }

    /// Arrête toutes les ressources du client (la fin de la partie).
    pub fn stop(&self) {
        self.engine.all_stop();
        self.engine.deliver_game_events();
    }

    /// L'heure du serveur estimée par cette couche, lisible de tout fil.
    pub fn server_clock(&self) -> crate::time::ServerClock {
        self.engine.server_clock.clone()
    }

    pub(crate) fn engine(&self) -> &Rc<Engine> {
        &self.engine
    }
}
