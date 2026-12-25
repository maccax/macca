//! Le serveur assemblé dans le processus du banc comme le fait `launch.rs`, et sa propre boucle, chronométrée : la
//! même grille et les mêmes entrées que `server::run`, qui n'offre aucune prise pour chronométrer un battement. Avec
//! `--metronome`, un fil à part réveille le fil des scripts à chaque pas, sur une minuterie à haute résolution.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use macca_resources::Settings;
use macca_resources::client::Snapshot;
use macca_resources::clock::Clock;
use macca_resources::natives::TableNatives;
use macca_resources::scriptings::{Catalog, Configuration};
use macca_resources::server::{self, Input, Setup, Server};
use macca_resources::output::{Level, Output};
use macca_resources::transport::Transport;

use crate::system::ns;

/// Les temps du démarrage, comme le programme le fait.
#[derive(Clone, Copy, Debug, Default)]
pub struct Startup {
    /// `Catalog::read` : le dossier parcouru, chaque `manifest.lua` lu.
    pub catalog: Duration,
    /// `Configuration::interpreter` : `server.cfg` et ses `exec`.
    pub configuration: Duration,
    /// `Server::new`.
    pub setup: Duration,
    /// `Server::apply` : les convars, puis chaque ressource démarrée.
    pub apply: Duration,
    /// Le premier battement (le premier relevé).
    pub first: Duration,
}

impl Startup {
    pub fn total(&self) -> Duration {
        self.catalog + self.configuration + self.setup + self.apply + self.first
    }
}

/// Ce que la sortie de la couche a écrit : le nombre de lignes, et les alertes (les premières).
#[derive(Default)]
pub struct Written {
    pub lines: AtomicUsize,
    pub alerts: AtomicUsize,
    pub first: Mutex<Vec<String>>,
}

/// Le serveur assemblé, et ce qu'il faut pour le faire battre.
pub struct Assemble {
    pub server: Server,
    pub snapshot: Arc<Mutex<Snapshot>>,
    pub startup: Startup,
    pub written: Arc<Written>,
    inputs: Receiver<Input>,
    /// Gardé pour que la file des entrées reste ouverte, comme la console du programme la garde.
    _send: Sender<Input>,
    in_flight: Arc<AtomicBool>,
    step: Duration,
    departure: Instant,
    rank_last: std::cell::Cell<u64>,
}

/// Les relevés d'une fenêtre de battements, en nanosecondes.
#[derive(Default)]
pub struct Snapshots {
    /// La durée de chaque battement (`Server::tick`).
    pub ticks: Vec<u64>,
    /// Le retard de chaque battement sur son pas de la grille (ce que l'attente du système ajoute).
    pub delays: Vec<u64>,
    /// La durée de chaque réception (`Server::receive`, réveillé par le transport).
    pub receptions: Vec<u64>,
    /// Les messages reçus par ces réceptions.
    pub messages: u64,
    /// Le plus long : réception ou battement, avec ce qu'il était.
    pub longest: (u64, &'static str),
}

impl Snapshots {
    fn note_long(&mut self, d: u64, what: &'static str) {
        if d > self.longest.0 {
            self.longest = (d, what);
        }
    }
}

/// Assemble le serveur sur le dossier des données `data`, sur ce fil (qui le fera battre), avec ce transport.
pub fn assembler(data: &Path, mut transport: Box<dyn Transport>, step: Duration, metronome: bool) -> Assemble {
    let mut d = Startup::default();
    // Le catalogue et la configuration : comme `launch.rs`, sans argument (`exec server.cfg`).
    let t = Instant::now();
    let catalog = Arc::new(Catalog::read(data));
    d.catalog = t.elapsed();
    let t = Instant::now();
    let configuration = Configuration::interpreter("exec server.cfg\n", &catalog);
    d.configuration = t.elapsed();
    let written = Arc::new(Written::default());
    let e = written.clone();
    let output = Output::new(move |level, text| {
        e.lines.fetch_add(1, Relaxed);
        if level == Level::Alert && e.alerts.fetch_add(1, Relaxed) < 20 {
            e.first.lock().unwrap_or_else(|p| p.into_inner()).push(text.to_owned());
        }
    });
    for r in &catalog.notes {
        output.alert(r);
    }
    let settings = Settings { natives: None, server: true, kvp: Some(data.join("kvp")), ..Settings::for_data(data) };
    let (send, inputs) = channel();
    let in_flight = Arc::new(AtomicBool::new(false));
    transport.at_wake(server::wake(send.clone(), in_flight.clone()));
    let snapshot = Arc::new(Mutex::new(Snapshot::default()));
    let t = Instant::now();
    let server = Server::new(Setup {
        settings,
        clock: Clock::real(),
        output,
        catalog,
        natives: Arc::new(TableNatives::empty()),
        transport,
        snapshot: snapshot.clone(),
    });
    d.setup = t.elapsed();
    let t = Instant::now();
    server.apply(&configuration);
    d.apply = t.elapsed();
    let t = Instant::now();
    server.tick();
    d.first = t.elapsed();
    let departure = Instant::now();
    if metronome {
        launch_metronome(send.clone(), in_flight.clone(), departure, step);
    }
    Assemble {
        server,
        snapshot,
        startup: d,
        written,
        inputs,
        _send: send,
        in_flight,
        step,
        departure,
        rank_last: std::cell::Cell::new(0),
    }
}

impl Assemble {
    /// Les ressources qui tournent (le relevé du dernier battement).
    pub fn resources(&self) -> usize {
        self.snapshot.lock().map(|r| r.lines.len()).unwrap_or(0)
    }

    /// Fait battre le serveur pendant `duration` (ou jusqu'à ce que `at_each`, appelé après chaque battement, rende
    /// faux). Rend faux si le serveur a reçu l'ordre de s'arrêter.
    pub fn beat(
        &self,
        duration: Duration,
        mut snapshots: Option<&mut Snapshots>,
        mut at_each: impl FnMut(&Server) -> bool,
    ) -> bool {
        let end = Instant::now() + duration;
        let step = ns(self.step).max(1);
        loop {
            let now = Instant::now();
            if now >= end {
                return true;
            }
            // Le prochain pas de la grille après le dernier battement : pas de rattrapage après un retard.
            let rank = (ns(now - self.departure) / step + 1).max(self.rank_last.get() + 1);
            let deadline = self.departure + Duration::from_nanos(rank * step);
            loop {
                let now = Instant::now();
                if now >= deadline {
                    break;
                }
                let receive = |snapshots: &mut Option<&mut Snapshots>| {
                    let t = Instant::now();
                    let n = self.server.receive();
                    // (Un réveil du métronome ne reçoit rien : il n'est pas une réception.)
                    if n > 0
                        && let Some(r) = snapshots.as_deref_mut()
                    {
                        let d = ns(t.elapsed());
                        r.receptions.push(d);
                        r.messages += n as u64;
                        r.note_long(d, "réception");
                    }
                };
                // Une réception interrompue (son temps est borné) reprend sans attendre, comme dans `run`.
                let rest = self.server.interrupted_reception();
                match self.inputs.recv_timeout(if rest { Duration::ZERO } else { deadline - now }) {
                    Ok(Input::Network) => {
                        self.in_flight.store(false, Relaxed);
                        receive(&mut snapshots);
                    }
                    Ok(Input::Command(text)) => self.server.command(&text),
                    // Le banc n'a pas de console web.
                    Ok(Input::Watch(_) | Input::Afar(_) | Input::Door(_) | Input::Restarting(_)) => {}
                    Ok(Input::Stop) | Err(RecvTimeoutError::Disconnected) => return false,
                    Ok(Input::Time) | Err(RecvTimeoutError::Timeout) => {
                        if rest {
                            receive(&mut snapshots);
                        }
                    }
                }
            }
            let start = Instant::now();
            self.server.tick();
            let d = ns(start.elapsed());
            self.rank_last.set(rank);
            if let Some(r) = snapshots.as_deref_mut() {
                r.ticks.push(d);
                r.delays.push(ns(start - deadline));
                r.note_long(d, "battement");
            }
            if !at_each(&self.server) {
                return true;
            }
        }
    }
}

/// Le métronome : un fil qui réveille le fil des scripts à chaque pas de la grille (`departure + k × step`), par une
/// minuterie à haute résolution sous Windows (`thread::sleep` ailleurs, déjà fin). Il s'arrête avec la file.
fn launch_metronome(send: Sender<Input>, in_flight: Arc<AtomicBool>, departure: Instant, step: Duration) {
    let _ = std::thread::Builder::new().name("macca-bench-metronome".into()).spawn(move || {
        #[cfg(windows)]
        let timer = crate::system::Timer::new();
        let step_ns = ns(step).max(1);
        loop {
            let now = Instant::now();
            let rank = ns(now - departure) / step_ns + 1;
            let deadline = departure + Duration::from_nanos(rank * step_ns);
            let wait = deadline.saturating_duration_since(now);
            #[cfg(windows)]
            match &timer {
                Some(m) => m.wait(wait),
                None => std::thread::sleep(wait),
            }
            #[cfg(not(windows))]
            std::thread::sleep(wait);
            // Un réveil à la fois, comme celui du transport.
            if !in_flight.swap(true, Relaxed) && send.send(Input::Network).is_err() {
                return;
            }
        }
    });
}
