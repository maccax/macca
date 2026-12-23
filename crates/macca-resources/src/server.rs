//! Le côté serveur de la couche Lua, dans `macca-server` (sur son fil `macca-lua-server` dans les essais). Il ne touche
//! jamais au jeu et ne parle au client que par le transport. Comme FXServer, les messages sont traités dès leur
//! arrivée et les fils avancent à cadence fixe (`Settings::server_cadence`).

use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::client::Snapshot;
use crate::clock::Clock;
use crate::engine::{Side, Engine};
use crate::natives::TableNatives;
use crate::settings::Settings;
use crate::scriptings::{Catalog, Configuration, startup_plan};
use crate::output::Output;
use crate::transport::Transport;

/// Ce qui réveille le fil du serveur.
#[derive(Clone, Debug)]
pub enum Input {
    /// Un message est arrivé par le transport.
    Network,
    /// Une ligne de commande de la console.
    Command(String),
    /// La fin de la partie.
    Stop,
    /// L'heure demandée au réveil est venue ([`Server::wake_at_time`]) : rien à lire, le fil regarde l'heure.
    Time,
}

/// De quoi faire naître le serveur sur son fil.
pub struct Setup {
    pub settings: Settings,
    pub clock: Clock,
    pub output: Output,
    pub catalog: Arc<Catalog>,
    pub natives: Arc<TableNatives>,
    pub transport: Box<dyn Transport>,
    pub snapshot: Arc<Mutex<Snapshot>>,
}

pub struct Server {
    engine: Rc<Engine>,
    snapshot: Arc<Mutex<Snapshot>>,
    /// Le réveil à l'heure donné par le programme, s'il y en a un.
    at_time: std::cell::RefCell<Option<Box<dyn Fn(Instant, Instant)>>>,
    /// Le dernier relevé publié : le numéro des changements du moteur qu'il montre, et l'heure du suivant.
    publication: std::cell::Cell<(u64, u64)>,
}

impl Server {
    /// Fait naître le serveur : à appeler sur le fil qui le fera tourner.
    pub fn new(n: Setup) -> Server {
        let engine = Engine::new(crate::engine::Setup {
            side: Side::Server,
            settings: n.settings,
            clock: n.clock,
            output: n.output,
            catalog: n.catalog,
            natives: n.natives,
            host: None,
            transport: Some(n.transport),
        });
        // Les IP déjà bannies (data\bans.json) : refusées dès la poignée de main, avant la première arrivée.
        engine.push_banned_addresses();
        Server {
            engine,
            snapshot: n.snapshot,
            at_time: std::cell::RefCell::new(None),
            publication: std::cell::Cell::new((u64::MAX, 0)),
        }
    }

    /// Un réveil à l'heure, pour [`run`] : avant chaque attente, le fil lui donne l'heure de son réveil et celle de son
    /// prochain battement, et le réveil passe par sa file d'entrées ([`Input::Time`]). Sous Windows, l'attente de la
    /// file s'arrondit au pas de l'horloge du système : le programme serveur y branche son métronome.
    pub fn wake_at_time(&self, wake: impl Fn(Instant, Instant) + 'static) {
        *self.at_time.borrow_mut() = Some(Box::new(wake));
    }

    /// Applique la configuration : la liste de droits, les convars, puis les ressources dans l'ordre, chacune après ses
    /// dépendances. Celles que les réglages éteignent (`Settings::off`) sont laissées.
    pub fn apply(&self, configuration: &Configuration) {
        let m = &self.engine;
        for r in &configuration.notes {
            m.output.alert(r);
        }
        // Les droits avant les ressources : un script qui les lit à son démarrage les trouve.
        for directive in configuration.rights() {
            let done = m.rights.borrow_mut().apply(directive);
            if let Err(e) = done {
                m.rare_alert("droits:plein", || e);
            }
        }
        for (name, value, replicated) in configuration.convars() {
            // La cadence suit sa convar dans `place_convar`.
            m.place_convar(&name, &value, replicated);
        }
        let wanted: Vec<String> = configuration.to_start().into_iter().filter(|n| !m.settings.off(n)).collect();
        let (plan, notes) = startup_plan(&m.catalog(), &wanted);
        for r in &notes {
            m.output.alert(r);
        }
        for name in plan {
            if m.settings.off(&name) {
                tracing::info!("{}", macca_locales::say("scripts_off", &[&name]));
                continue;
            }
            if let Err(e) = m.start_one(&name) {
                m.output.alert(&e);
            }
        }
    }

    /// Traite les messages arrivés par le transport. Rend leur nombre.
    pub fn receive(&self) -> usize {
        self.engine.receive_messages()
    }

    /// La dernière réception a rendu la main avant d'avoir tout lu (son temps est borné) : la
    /// suite est à reprendre sans attendre, après le battement s'il est dû.
    pub fn interrupted_reception(&self) -> bool {
        self.engine.interrupted_reception()
    }

    /// Un tick : les messages, les fils dus, le ménage ; puis le relevé, publié au plus toutes les 500 ms, et tout de
    /// suite quand une ressource ou une commande arrive ou part. Jamais en attendant : s'il est lu, il part au suivant.
    pub fn tick(&self) {
        self.engine.beat();
        let now = self.engine.tick();
        let generation = self.engine.generation();
        let (published, next) = self.publication.get();
        if (generation != published || now >= next)
            && let Ok(mut r) = self.snapshot.try_lock()
        {
            r.lines = self.engine.snapshot();
            r.players = self.engine.players_snapshot();
            if generation != published {
                r.commands = self.engine.commands_names();
            }
            self.publication.set((generation, now + crate::client::SNAPSHOT_PERIOD));
        }
    }

    /// Avant toute arrivée, sinon les joueurs déjà admis n'ont pas de personnage.
    pub fn attach_sync(&self, s: Rc<dyn crate::sync::EntitySync>) {
        self.engine.attach_sync(s);
    }

    /// Avant [`Server::apply`] : une ressource peut demander dès son démarrage.
    pub fn attach_http(&self, link: Rc<dyn crate::http::Http>) {
        self.engine.attach_http(link);
    }

    /// Avant [`Server::apply`], comme les requêtes HTTP.
    pub fn attach_database(&self, link: Rc<dyn crate::database::Database>) {
        self.engine.attach_database(link);
    }

    /// À prendre après [`Server::apply`], qui pose `scripting_serverTickRate`.
    pub fn shared_clock(&self) -> SharedClock {
        self.engine.shared_clock()
    }

    /// Alimente l'index depuis la position monde acceptée par le serveur, sur son fil.
    pub fn checked_position(&self, player: u32, position: crate::world::Position) -> bool {
        self.engine.checked_position(player,position)
    }

    /// Exécute une ligne de commande de la console.
    pub fn command(&self, text: &str) {
        self.engine.command_line(text);
    }

    pub fn stop(&self) {
        self.engine.say_all_left();
        self.engine.all_stop();
    }

    pub(crate) fn engine(&self) -> &Rc<Engine> {
        &self.engine
    }
}

/// L'heure commune du serveur, celle des sondes des joueurs, lisible d'un autre fil.
#[derive(Clone, Debug)]
pub struct SharedClock {
    pub(crate) clock: Clock,
    pub(crate) origin_us: u64,
    pub(crate) grid: crate::time::Grid,
}

impl SharedClock {
    /// (µs depuis le début de la session, battement à cette heure, début de ce battement en µs).
    pub fn read(&self) -> (u64, u64, u64) {
        let us = self.clock.micros().saturating_sub(self.origin_us);
        let tick = self.grid.rank(us);
        (us, tick, self.grid.date(tick))
    }

    pub fn hz(&self) -> u32 {
        self.grid.hz
    }
}

/// Le réveil à donner au transport : il prévient le fil du serveur qu'un message est arrivé, une fois par rafale.
pub fn wake(inputs: Sender<Input>, in_flight: Arc<AtomicBool>) -> crate::transport::Wake {
    Arc::new(move || {
        if !in_flight.swap(true, Relaxed) {
            let _ = inputs.send(Input::Network);
        }
    })
}

/// Au-delà de ce retard sur un tick, une alerte (la valeur de FXServer).
const ALERT_DELAY: Duration = Duration::from_millis(150);
/// Sans fil en attente, le serveur se réveille quand même de temps en temps (relevé à jour).
const MAX_SLEEP: Duration = Duration::from_secs(1);

/// La boucle du fil du serveur : jusqu'à [`Input::Stop`], ou jusqu'à ce que plus personne ne puisse lui écrire.
pub fn run(
    server: &Server,
    inputs: &Receiver<Input>,
    in_flight_wake: &AtomicBool,
    on_catalog: impl Fn(Arc<Catalog>) + 'static,
) {
    let m = server.engine();
    m.at_each_catalog(on_catalog);
    let step = m.settings.server_cadence.as_micros().max(1000);
    let departure = Instant::now();
    let mut tick_last = departure;
    let mut lua_wake: Option<Instant> = None;
    loop {
        // Les ticks tombent sur une grille (départ + k × cadence). Le prochain : le premier point de la grille, après
        // le dernier tick, où un fil sera dû ; sans fil en attente, dans une seconde au plus.
        let now = Instant::now();
        let delay = m.deadline_next().map_or(MAX_SLEEP, Duration::from_micros).min(MAX_SLEEP);
        let next_rank = (tick_last - departure).as_micros() / step + 1;
        let rank = (now + delay - departure).as_micros().div_ceil(step).max(next_rank);
        let candidate = departure + Duration::from_micros((rank * step) as u64);
        let next = lua_wake.map_or(candidate, |date| date.min(candidate));
        lua_wake = Some(next);
        let until_at_tick = next.saturating_duration_since(now);
        let sleep = until_at_tick.min(m.tick_delay());
        // Une réception interrompue (son temps est borné) reprend sans attendre, après le battement s'il est dû.
        let rest = server.interrupted_reception();
        if !rest && let Some(wake) = &*server.at_time.borrow() {
            wake(now + sleep, next);
        }
        match inputs.recv_timeout(if rest { Duration::ZERO } else { sleep }) {
            Ok(Input::Network) => {
                in_flight_wake.store(false, Relaxed);
                server.receive();
            }
            Ok(Input::Command(text)) => server.command(&text),
            Ok(Input::Stop) | Err(RecvTimeoutError::Disconnected) => break,
            Ok(Input::Time) | Err(RecvTimeoutError::Timeout) => {
                if rest {
                    server.receive();
                }
            }
        }
        let now = Instant::now();
        if now < next {
            m.beat();
            continue;
        }
        lua_wake = None;
        if now - next > ALERT_DELAY {
            let delay = (now - next).as_millis();
            m.output.alert(&format!("the server thread is {delay} ms behind its scheduled tick"));
        }
        server.tick();
        tick_last = now;
    }
    server.stop();
}
