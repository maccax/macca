//! Le banc `network` : des centaines ou des milliers de robots sur un transport, le serveur assemblé dans le banc et la
//! charge de `bench-traffic`. Il relève les débits, les files, l'âge des messages, le battement du fil des scripts et
//! la mémoire. Un transport à éprouver se branche dans [`wiring`] ([`Wiring`]), sans rien changer au reste.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

use macca_resources::world::Position;
use macca_resources::transport::{self, ServerEndpoint, Socket, Transport};

use crate::assembly::{self, Snapshots};
use crate::data;
use crate::resources::STEP;
use crate::robots::{self, Summary, Shared, RobotsSettings};
use crate::stats::{Resume, summarize};
use crate::system::{self, Memory};

/// Un transport à éprouver.
pub trait Wiring {
    /// Son nom, pour le relevé.
    fn name(&self) -> &'static str;
    /// Le bout du serveur, une seule fois : le banc pose son réveil et le donne au `Server`.
    fn server(&mut self) -> Result<Box<dyn Transport>, String>;
    /// Un robot de plus : un bout client, branché sur ce serveur.
    fn robot(&mut self) -> Result<Box<dyn Transport>, String>;
    /// Ce que le transport a compté lui-même (files, refus, octets sur le fil), pour le relevé : rien par défaut.
    fn counters(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

/// Le transport en mémoire de la couche : des files sans borne entre les fils, aucune socket.
pub struct InMemory {
    endpoint: Option<ServerEndpoint>,
    socket: Socket,
}

impl InMemory {
    pub fn new() -> InMemory {
        let (endpoint, socket) = transport::in_memory();
        InMemory { endpoint: Some(endpoint), socket }
    }
}

impl Wiring for InMemory {
    fn name(&self) -> &'static str {
        "memory"
    }

    fn server(&mut self) -> Result<Box<dyn Transport>, String> {
        self.endpoint.take().map(|b| Box::new(b) as Box<dyn Transport>).ok_or_else(|| "bout du serveur déjà pris".to_owned())
    }

    fn robot(&mut self) -> Result<Box<dyn Transport>, String> {
        Ok(Box::new(self.socket.attach()))
    }
}

/// Le transport nommé.
pub fn wiring(name: &str) -> Result<Box<dyn Wiring>, String> {
    match name {
        "memory" => Ok(Box::new(InMemory::new())),
        // Le vrai réseau, sur 127.0.0.1 seulement, avec un bout client par robot : à brancher ici.
        "quic" => Err("le transport QUIC (serveur\\crates\\macca-network) n'est pas encore livré : \
                       à brancher dans macca-bench, reseau.rs, fonction branchement"
            .to_owned()),
        other => Err(format!("transport inconnu : {other} (connu : memory)")),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disposition {
    /// Tous les robots dans 100 m : chaque événement de proximité les touche tous.
    Dense,
    /// Un robot tous les 128 m : un événement de proximité en touche un.
    Sparse,
}

impl Disposition {
    pub fn read(text: &str) -> Option<Disposition> {
        match text {
            "dense" => Some(Disposition::Dense),
            "sparse" => Some(Disposition::Sparse),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Disposition::Dense => "dense",
            Disposition::Sparse => "sparse",
        }
    }

    /// La place du robot de rang `i`.
    fn position(self, i: usize) -> Position {
        let (x, y) = match self {
            Disposition::Dense => (i % 32, (i / 32) % 32),
            Disposition::Sparse => (128 * (i % 100), 128 * (i / 100)),
        };
        Position { instance: 0, xyz: [x as f64, y as f64, 0.0] }
    }
}

pub struct Options {
    pub robots: usize,
    pub seconds: u64,
    pub warmup: u64,
    pub transport: String,
    pub disposition: Disposition,
    pub requests: f64,
    pub listen: usize,
    pub threads: usize,
    pub period: Duration,
    pub frozen: usize,
    pub data: PathBuf,
    pub fine_timer: bool,
    pub metronome: bool,
}

fn per_second(series: impl Iterator<Item = u64>, window: f64) -> Resume {
    let mut v: Vec<u64> = series.map(|x| (x as f64 / window).round() as u64).collect();
    summarize(&mut v)
}

pub fn launch(o: &Options) -> Result<(), String> {
    if o.robots == 0 {
        return Err("--robots : au moins un robot".to_owned());
    }
    let data = data::network(&o.data)?;
    let fine = o.fine_timer && system::fine_timer(true);
    let mut b = wiring(&o.transport)?;
    let a = assembly::assembler(&data, b.server()?, STEP, o.metronome);
    let memory_before = system::memory(None);
    let mut links = Vec::with_capacity(o.robots);
    for _ in 0..o.robots {
        links.push(b.robot()?);
    }
    let shared = Arc::new(Shared::default());
    let settings = RobotsSettings {
        requests_per_second: o.requests,
        listen_for_cent: o.listen,
        period: o.period,
        threads: o.threads,
        frozen: o.frozen,
    };

    // L'admission : tous les robots se présentent d'un coup.
    let t = Instant::now();
    let threads = robots::launch(links, shared.clone(), settings);
    let mut admission = Snapshots::default();
    let wanted = o.robots;
    a.beat(Duration::from_secs(120), Some(&mut admission), |_| shared.admitted.load(Relaxed) < wanted);
    let admission_time = t.elapsed();
    let admitted = shared.admitted.load(Relaxed);
    let memory_admitted = system::memory(None);

    // Les places, comme les donnerait la synchronisation.
    let ids = shared.ids.lock().map(|v| v.clone()).unwrap_or_default();
    let slots = ids.iter().filter(|(rank, id)| a.server.checked_position(*id, o.disposition.position(*rank))).count();

    let cycles = system::Cycles::calibrate();
    a.beat(Duration::from_secs(o.warmup), None, |_| true);
    shared.phase.store(robots::MEASURE, Relaxed);
    let mut r = Snapshots::default();
    let (cpu_before, t) = (cycles.read(None), Instant::now());
    let process_before = cycles.read(Some(None));
    a.beat(Duration::from_secs(o.seconds), Some(&mut r), |_| true);
    let (duration, cpu_after) = (t.elapsed(), cycles.read(None));
    let process_after = cycles.read(Some(None));
    let window = duration.as_secs_f64();
    let memory_end = system::memory(None);
    shared.phase.store(robots::END, Relaxed);
    let mut summary = Summary::gather(threads.into_iter().filter_map(|f| f.join().ok()).collect());
    a.server.stop();

    println!(
        "banc=network transport={} robots={} disposition={} secondes={} demandes_par_seconde={} ecoute_pour_cent={} \
         fils_robots={} periode_ms={} figes={} minuterie={} metronome={}",
        b.name(),
        o.robots,
        o.disposition.name(),
        o.seconds,
        o.requests,
        o.listen,
        o.threads,
        o.period.as_millis(),
        o.frozen,
        if fine { "fine" } else { "defaut" },
        o.metronome
    );
    println!(
        "admission admis={admitted} places={slots} ms={:.1} plus_long={:.2}ms({}) battements={} receptions={}",
        admission_time.as_secs_f64() * 1e3,
        admission.longest.0 as f64 / 1e6,
        admission.longest.1,
        admission.ticks.len(),
        admission.receptions.len()
    );
    let ticks = summarize(&mut r.ticks);
    println!("battement_us {}", ticks.us());
    println!("retard_us {}", summarize(&mut r.delays).us());
    let receptions = summarize(&mut r.receptions);
    let occupation = (ticks.mean * ticks.n as f64 + receptions.mean * receptions.n as f64) / window / 1e7;
    println!("reception_us {} messages={}", receptions.us(), r.messages);
    let text = |c: Option<f64>| c.map_or("inconnu".to_owned(), |c| format!("{c:.2}"));
    println!(
        "fil_scripts occupation_pour_cent={occupation:.2} cpu_cycles_pour_cent={} processus_cycles_pour_cent={} \
         plus_long={:.2}ms({})",
        text(cycles.for_cent(cpu_before, cpu_after, duration)),
        text(cycles.for_cent(process_before, process_after, duration)),
        r.longest.0 as f64 / 1e6,
        r.longest.1
    );
    let measures: Vec<&[u64; 4]> = summary.per_robot.iter().collect();
    println!("par_joueur recu_messages_s {}", per_second(measures.iter().map(|p| p[0]), window).raw());
    println!("par_joueur recu_octets_s {}", per_second(measures.iter().map(|p| p[1]), window).raw());
    println!("par_joueur envoye_octets_s {}", per_second(measures.iter().map(|p| p[3]), window).raw());
    let received_total: u64 = measures.iter().map(|p| p[1]).sum();
    println!("serveur envoye_octets_s={:.0} (charge des messages, sans le cadrage du réseau)", received_total as f64 / window);
    println!(
        "files messages_par_tour p50={} p99={} max={} tours_non_vides={}",
        summary.queues.percentile(50),
        summary.queues.percentile(99),
        summary.queues.max(),
        summary.queues.total()
    );
    println!("tours_robots_us {}", summarize(&mut summary.us_rounds).raw());
    println!("age_us {}", summarize(&mut summary.ages_us).raw());
    println!("aller_retour_us {}", summarize(&mut summary.us_round_trips).raw());
    if !summary.frozen.is_empty() {
        let (n, bytes) = summary.frozen.iter().fold((0, 0), |(a, b), (n, o)| (a + n, b + o));
        println!(
            "figes robots={} file_messages={} file_octets={} par_seconde_octets={:.0}",
            summary.frozen.len(),
            n,
            bytes,
            bytes as f64 / window / summary.frozen.len() as f64
        );
    }
    println!("memoire_mo avant_robots {}", Memory::text(memory_before));
    println!("memoire_mo apres_admission {}", Memory::text(memory_admitted));
    println!("memoire_mo fin {}", Memory::text(memory_end));
    for (key, value) in b.counters() {
        println!("transport {key}={value}");
    }
    println!(
        "robots erreurs={} illisibles={} expulses={} couche_lignes={} couche_alertes={}",
        summary.errors,
        summary.unreadable,
        shared.kicked.load(Relaxed),
        a.written.lines.load(Relaxed),
        a.written.alerts.load(Relaxed)
    );
    for alert in a.written.first.lock().map(|p| p.clone()).unwrap_or_default().iter().take(5) {
        println!("  alerte : {alert}");
    }
    if fine {
        system::fine_timer(false);
    }
    if admitted < o.robots {
        return Err(format!("{admitted} robot(s) admis sur {}", o.robots));
    }
    Ok(())
}
