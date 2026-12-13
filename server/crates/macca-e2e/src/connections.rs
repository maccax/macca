//! Des rafales de connexions, de déconnexions et d'échos contre un serveur, derrière le trait [`Bench`] : chaque
//! connexion a un numéro neuf et croissant, jamais 0, 65535 ni réutilisé ; un écho revient à son envoyeur avec la
//! bonne `source` ; le serveur compte autant de joueurs que de connexions. [`InMemory`] : le transport en mémoire.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use macca_resources::client::Snapshot;
use macca_resources::clock::Clock;
use macca_resources::natives::TableNatives;
use macca_resources::scriptings::{Catalog, Configuration};
use macca_resources::server::{self, Server};
use macca_resources::output::Output;
use macca_resources::transport::{self, ClientEndpoint, Target, Message, Socket, Transport};
use macca_resources::{Settings, ScriptValue, msgpack};

use crate::random::Random;

/// Ce qu'une rafale demande à un serveur sous essai.
pub trait Bench {
    /// Une connexion neuve, jusqu'à son admission : rend le numéro (`source`) que le serveur lui a donné.
    fn connect(&mut self) -> Result<u32, String>;
    /// Coupe la connexion `source` : proprement (elle dit qu'elle part) ou brutalement (elle disparaît).
    fn disconnect(&mut self, source: u32, brutal: bool) -> Result<(), String>;
    /// Envoie au serveur, de la part de `source`, un écho marqué `mark`.
    fn send_echo(&mut self, source: u32, mark: u64) -> Result<(), String>;
    /// Les échos reçus depuis le dernier appel : la connexion qui l'a reçu, la marque, et la `source` que le serveur a
    /// vue à l'envoi.
    fn echos(&mut self) -> Vec<(u32, u64, u32)>;
    /// Le nombre de joueurs que le serveur compte, s'il sait le dire.
    fn seen_players(&mut self) -> Option<usize>;
    /// Fait avancer le serveur (un tour ; un peu d'attente pour un vrai réseau).
    fn advance(&mut self);
}

/// Ce qu'une rafale a fait et vu.
#[derive(Debug, Default)]
pub struct Summary {
    pub connections: usize,
    pub disconnections: usize,
    pub sent_echos: usize,
    pub received_echos: usize,
    pub faults: Vec<String>,
}

impl Summary {
    pub fn verify(&self, name: &str) {
        assert!(self.faults.is_empty(), "{name} : {} faute(s), les premières : {:?}", self.faults.len(), &self.faults[..self.faults.len().min(5)]);
    }
}

/// La rafale : `rounds` fois, au hasard, des connexions, des déconnexions (propres ou brutales) et des échos ; les règles
/// sont vérifiées à chaque pas. Au plus `concurrent` connexions ouvertes ensemble.
pub fn burst(bench: &mut impl Bench, seed: u64, rounds: usize, concurrent: usize) -> Summary {
    let mut a = Random::new(seed);
    let mut b = Summary::default();
    let mut open: Vec<u32> = Vec::new();
    let mut given: BTreeSet<u32> = BTreeSet::new();
    let mut largest = 0u32;
    // Chaque marque, et la connexion qui l'a envoyée.
    let mut sent: HashMap<u64, u32> = HashMap::new();
    let mut mark = 1u64;
    for round in 0..rounds {
        match a.under(10) {
            0..=2 if open.len() < concurrent => match bench.connect() {
                Ok(s) => {
                    b.connections += 1;
                    if s == 0 || s == 65_535 {
                        fault(&mut b, format!("tour {round} : numéro réservé donné ({s})"));
                    }
                    if !given.insert(s) {
                        fault(&mut b, format!("tour {round} : numéro {s} donné deux fois"));
                    }
                    if s <= largest {
                        fault(&mut b, format!("tour {round} : numéro {s} après {largest} (pas croissant)"));
                    }
                    largest = largest.max(s);
                    open.push(s);
                }
                Err(e) => fault(&mut b, format!("tour {round} : connexion refusée : {e}")),
            },
            3 | 4 if !open.is_empty() => {
                let s = open.swap_remove(a.under(open.len()));
                let brutal = a.on(2);
                if let Err(e) = bench.disconnect(s, brutal) {
                    fault(&mut b, format!("tour {round} : déconnexion de {s} : {e}"));
                }
                b.disconnections += 1;
            }
            _ if !open.is_empty() => {
                let s = *a.among(&open);
                if bench.send_echo(s, mark).is_ok() {
                    sent.insert(mark, s);
                    b.sent_echos += 1;
                }
                mark += 1;
            }
            _ => {}
        }
        bench.advance();
        for (received_per, m, seen) in bench.echos() {
            b.received_echos += 1;
            match sent.get(&m) {
                None => fault(&mut b, format!("tour {round} : écho {m} inconnu reçu par {received_per}")),
                Some(&from) if from != received_per => {
                    fault(&mut b, format!("tour {round} : écho de {from} reçu par {received_per} (mélange de joueurs)"))
                }
                Some(&from) if seen != from => fault(&mut b, format!("tour {round} : écho de {from}, le serveur y a vu {seen}")),
                Some(_) => {}
            }
        }
        if round % 64 == 63
            && let Some(n) = bench.seen_players()
            && n != open.len()
        {
            fault(&mut b, format!("tour {round} : le serveur compte {n} joueurs pour {} connexions", open.len()));
        }
    }
    b
}

/// Une faute de plus (les 64 premières sont gardées).
fn fault(b: &mut Summary, text: String) {
    if b.faults.len() < 64 {
        b.faults.push(text);
    }
}

/// Un dossier d'essai, retiré à la fin.
struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const ECHO: &str = "epreuves:echo";
const COUNT: &str = "epreuves:compte";

/// Le côté serveur des ressources sur le transport en mémoire, avec une ressource d'écho ; les clients sont des bouts
/// du transport, sans le jeu.
pub struct InMemory {
    _folder: Folder,
    server: Server,
    socket: Socket,
    clock: Clock,
    clients: BTreeMap<u32, ClientEndpoint>,
    echos: Vec<(u32, u64, u32)>,
    count: Option<usize>,
    /// Ce que le serveur a écrit (ses alertes), pour l'essai.
    pub lines: Arc<Mutex<Vec<String>>>,
}

impl InMemory {
    /// Monte le serveur dans un dossier neuf sous `base` (retiré à la fin).
    pub fn new(base: &Path) -> InMemory {
        let folder = base.join(format!("macca-e2e-{}-{}", std::process::id(), base_unique()));
        let resource = folder.join("resources").join("[epreuves]").join("echo");
        std::fs::create_dir_all(&resource).expect("dossier d'essai");
        std::fs::write(resource.join("fxmanifest.lua"), "fx_version 'cerulean'\nserver_script 'sv.lua'\n")
            .expect("manifeste");
        let script = format!(
            "RegisterNetEvent('{ECHO}', function(m) TriggerClientEvent('{ECHO}', source, m, source) end)\n\
             RegisterNetEvent('{COUNT}', function() TriggerClientEvent('{COUNT}', source, #GetPlayers()) end)\n"
        );
        std::fs::write(resource.join("sv.lua"), script).expect("script");
        std::fs::write(folder.join("server.cfg"), "ensure echo\n").expect("server.cfg");
        let catalog = Arc::new(Catalog::read(&folder));
        let (endpoint, socket) = transport::in_memory();
        let (output, lines) = Output::memory();
        let clock = Clock::manual();
        let settings = Settings { server: true, kvp: None, natives: None, ..Settings::for_data(&folder) };
        let server = Server::new(server::Setup {
            settings,
            clock: clock.clone(),
            output,
            catalog: catalog.clone(),
            natives: Arc::new(TableNatives::empty()),
            transport: Box::new(endpoint),
            snapshot: Arc::new(Mutex::new(Snapshot::default())),
        });
        server.apply(&Configuration::read(&catalog));
        InMemory {
            _folder: Folder(folder),
            server,
            socket,
            clock,
            clients: BTreeMap::new(),
            echos: Vec::new(),
            count: None,
            lines,
        }
    }

    /// Lit ce que chaque client a reçu : les échos et les comptes sont gardés, le reste est laissé.
    fn record(&mut self) {
        for (&id, c) in &mut self.clients {
            while let Some((_, m)) = c.receive() {
                let Message::Event { name, payload } = m else { continue };
                let values = msgpack::decode_arguments(&payload).unwrap_or_default();
                let integer = |i: usize| values.get(i).and_then(ScriptValue::as_integer).unwrap_or(-1);
                match &*name {
                    ECHO => self.echos.push((id, integer(0) as u64, integer(1) as u32)),
                    COUNT => self.count = usize::try_from(integer(0)).ok(),
                    _ => {}
                }
            }
        }
    }
}

/// Un nombre différent à chaque banc d'un même processus.
fn base_unique() -> u64 {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

impl Bench for InMemory {
    fn connect(&mut self) -> Result<u32, String> {
        let mut c = self.socket.attach();
        let id = c.id();
        c.send(Target::Server, Message::Arrival { name: format!("épreuve {id}"), identifiers: vec![format!("macca:{id}")] })?;
        self.server.receive();
        // L'accueil dit le numéro donné par le serveur.
        let mut gives = None;
        while let Some((_, m)) = c.receive() {
            if let Message::Welcome { id } = m {
                gives = Some(id);
            }
        }
        let gives = gives.ok_or_else(|| format!("pas d'accueil pour la connexion {id}"))?;
        if gives != id {
            return Err(format!("le transport a branché {id}, le serveur a accueilli {gives}"));
        }
        self.clients.insert(gives, c);
        Ok(gives)
    }

    fn disconnect(&mut self, source: u32, brutal: bool) -> Result<(), String> {
        let mut c = self.clients.remove(&source).ok_or_else(|| format!("{source} n'est pas connecté"))?;
        if !brutal {
            c.send(Target::Server, Message::Departure { reason: "épreuve".to_owned() })?;
        }
        // Lâché, le bout dit au serveur que la liaison tombe.
        drop(c);
        Ok(())
    }

    fn send_echo(&mut self, source: u32, mark: u64) -> Result<(), String> {
        let c = self.clients.get_mut(&source).ok_or_else(|| format!("{source} n'est pas connecté"))?;
        let payload = msgpack::encoder_arguments(&[ScriptValue::Integer(mark as i64)])?;
        c.send(Target::Server, Message::Event { name: ECHO.into(), payload: payload.into() })
    }

    fn echos(&mut self) -> Vec<(u32, u64, u32)> {
        self.record();
        std::mem::take(&mut self.echos)
    }

    fn seen_players(&mut self) -> Option<usize> {
        let c = self.clients.values_mut().next()?;
        let payload = msgpack::encoder_arguments(&[]).ok()?;
        c.send(Target::Server, Message::Event { name: COUNT.into(), payload: payload.into() }).ok()?;
        self.count = None;
        self.advance();
        self.record();
        self.count
    }

    fn advance(&mut self) {
        // 20 ms par tour : le débit des joueurs se recharge comme en vrai.
        self.clock.advance(Duration::from_millis(20));
        self.server.receive();
        self.server.tick();
    }
}
