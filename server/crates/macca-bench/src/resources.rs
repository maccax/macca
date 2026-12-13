//! Le banc `resources` : le serveur assemblé dans le banc avec N ressources synthétiques, et ce qu'il coûte (démarrage,
//! battements et retard sur la grille, `resmon`, mémoire, `restart`, arrêt, `SetResourceKvp`), avec ou sans robots.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

use macca_resources::transport::{self, Transport};

use crate::assembly::{self, Snapshots};
use crate::data::{self, Profile};
use crate::robots::{self, Summary, Shared, RobotsSettings};
use crate::stats::{Resume, summarize};
use crate::system::{self, Memory, ns};

/// La cadence du fil des scripts du programme serveur, qui garde celle par défaut (`Settings::server_cadence`).
pub const STEP: Duration = Duration::from_millis(20);

pub struct Options {
    pub n: usize,
    pub profile: Profile,
    pub seconds: u64,
    pub restarts: usize,
    pub players: usize,
    pub data: PathBuf,
    pub fine_timer: bool,
    pub metronome: bool,
}

fn mo(m: Option<Memory>) -> String {
    Memory::text(m)
}

pub fn launch(o: &Options) -> Result<(), String> {
    if o.n == 0 {
        return Err("--count : au moins une ressource".to_owned());
    }
    let data = data::resources(&o.data, o.n, o.profile)?;
    let fine = o.fine_timer && system::fine_timer(true);
    let memory_before = system::memory(None);
    let (endpoint, socket) = transport::in_memory();
    let a = assembly::assembler(&data, Box::new(endpoint), STEP, o.metronome);
    let memory_started = system::memory(None);
    let started = a.resources();
    if started != o.n + 1 {
        return Err(format!("{started} ressource(s) démarrée(s) sur {} : {:?}", o.n + 1, a.written.first.lock()));
    }

    // Les joueurs : ils se présentent et vident leur file, sans rien demander.
    let shared = Arc::new(Shared::default());
    let threads = if o.players > 0 {
        let links: Vec<Box<dyn Transport>> =
            (0..o.players).map(|_| Box::new(socket.attach()) as Box<dyn Transport>).collect();
        let r = RobotsSettings {
            requests_per_second: 0.0,
            listen_for_cent: 10,
            period: Duration::from_millis(2),
            threads: 1 + o.players / 1000,
            frozen: 0,
        };
        robots::launch(links, shared.clone(), r)
    } else {
        Vec::new()
    };
    // L'étalonnage du compteur des cycles (100 ms sans battre), puis l'amorçage : les fils se décalent sur la
    // première seconde, les joueurs arrivent.
    let cycles = system::Cycles::calibrate();
    a.beat(Duration::from_secs(3), None, |_| true);
    let admitted = shared.admitted.load(Relaxed);

    // La fenêtre de mesure.
    shared.phase.store(robots::MEASURE, Relaxed);
    let mut r = Snapshots::default();
    let (cpu_before, cycles_before, t) = (system::current_thread_time(), cycles.read(None), Instant::now());
    a.beat(Duration::from_secs(o.seconds), Some(&mut r), |_| true);
    let (window, cpu_after, cycles_after) = (t.elapsed(), system::current_thread_time(), cycles.read(None));
    shared.phase.store(robots::AFTER, Relaxed);
    let memory_window = system::memory(None);
    let lines = a.snapshot.lock().map(|r| r.lines.clone()).unwrap_or_default();

    // Les redémarrages, comme la commande de la console : chacun suivi de 200 ms de battements.
    let mut restarts = Vec::new();
    for k in 0..o.restarts {
        let name = data::name(1 + (k * 7919) % o.n);
        let t = Instant::now();
        a.server.command(&format!("restart {name}"));
        restarts.push(ns(t.elapsed()));
        a.beat(Duration::from_millis(200), None, |_| true);
    }
    a.beat(Duration::from_secs(2), None, |_| true);
    let memory_restarts = system::memory(None);
    let still = a.resources();

    // SetResourceKvp sur le fil des scripts : 10, 100 puis 1 000 écritures (la table du pouls grandit jusqu'à 1 000
    // clés).
    let mut kvp = Vec::new();
    for n in [10usize, 100, 1000] {
        let t = Instant::now();
        a.server.command(&format!("bench_kvp {n}"));
        kvp.push((n, t.elapsed()));
        a.beat(Duration::from_millis(100), None, |_| true);
    }

    // L'arrêt de toutes les ressources (`quit`).
    shared.phase.store(robots::END, Relaxed);
    let t = Instant::now();
    a.server.stop();
    let stop = t.elapsed();
    let memory_stop = system::memory(None);
    let summary = Summary::gather(threads.into_iter().filter_map(|f| f.join().ok()).collect());

    // Le relevé.
    let d = a.startup;
    println!(
        "banc=resources n={} profil={} secondes={} joueurs={} admis={admitted} minuterie={} metronome={}",
        o.n,
        o.profile.name(),
        o.seconds,
        o.players,
        if fine { "fine" } else { "defaut" },
        o.metronome
    );
    println!(
        "demarrage_ms total={:.1} catalogue={:.1} configuration={:.1} naissance={:.1} appliquer={:.1} \
         premier_battement={:.2}",
        d.total().as_secs_f64() * 1e3,
        d.catalog.as_secs_f64() * 1e3,
        d.configuration.as_secs_f64() * 1e3,
        d.setup.as_secs_f64() * 1e3,
        d.apply.as_secs_f64() * 1e3,
        d.first.as_secs_f64() * 1e3
    );
    let ticks: Resume = summarize(&mut r.ticks);
    println!("battement_us {}", ticks.us());
    println!("retard_us {}", summarize(&mut r.delays).us());
    println!("reception_us {} messages={}", summarize(&mut r.receptions).us(), r.messages);
    let per_second = ticks.n as f64 / window.as_secs_f64();
    let cpu = match (cpu_before, cpu_after) {
        (Some(a), Some(b)) => format!("{:.2}", (b - a).as_secs_f64() / window.as_secs_f64() * 100.0),
        _ => "inconnu".to_owned(),
    };
    let cpu_cycles =
        cycles.for_cent(cycles_before, cycles_after, window).map_or("inconnu".to_owned(), |c| format!("{c:.2}"));
    println!(
        "fil_scripts battements_par_seconde={per_second:.1} occupation_pour_cent={:.2} cpu_cycles_pour_cent={cpu_cycles} \
         cpu_windows_pour_cent={cpu} frequence_compteur_ghz={:.3}",
        ticks.mean * ticks.n as f64 / window.as_secs_f64() / 1e7,
        cycles.frequency() / 1e9
    );
    // Le temps par ressource, tel que `resmon` le montre (fenêtre des 64 derniers battements).
    let means_sum: f64 = lines.iter().map(|l| f64::from(l.us_mean)).sum();
    let max = lines.iter().map(|l| l.max_us).max().unwrap_or(0);
    let lua: u64 = lines.iter().map(|l| l.memory).sum();
    let gc: u64 = lines.iter().map(|l| l.us_cleanup).sum();
    let mut sorted: Vec<_> = lines.iter().filter(|l| l.resource != "bench-pulse").collect();
    sorted.sort_by(|a, b| b.us_mean.total_cmp(&a.us_mean));
    let pulse = lines.iter().find(|l| l.resource == "bench-pulse");
    println!(
        "resmon_us lignes={} somme_des_moyennes={means_sum:.1} max={max} pouls_moyenne={:.1} plus_lourde={} \
         {:.1}/{} mediane_moyenne={:.2}",
        lines.len(),
        pulse.map_or(0.0, |l| l.us_mean),
        sorted.first().map_or("-", |l| l.resource.as_str()),
        sorted.first().map_or(0.0, |l| l.us_mean),
        sorted.first().map_or(0, |l| l.max_us),
        sorted.get(sorted.len() / 2).map_or(0.0, |l| l.us_mean)
    );
    println!(
        "lua_mo total={:.1} par_ressource_ko={:.0} nettoyage_ms_cumule={:.1} fils={} gestionnaires={}",
        lua as f64 / 1048576.0,
        lua as f64 / 1024.0 / lines.len().max(1) as f64,
        gc as f64 / 1000.0,
        lines.iter().map(|l| u64::from(l.threads)).sum::<u64>(),
        lines.iter().map(|l| u64::from(l.handlers)).sum::<u64>()
    );
    println!("memoire_mo avant {}", mo(memory_before));
    println!("memoire_mo demarre {}", mo(memory_started));
    println!("memoire_mo fin_fenetre {}", mo(memory_window));
    println!("memoire_mo apres_redemarrages {}", mo(memory_restarts));
    println!("memoire_mo apres_arret {}", mo(memory_stop));
    println!("redemarrage_ms {} ressources_apres={still}", summarize(&mut restarts).ms());
    println!("arret_ms total={:.1}", stop.as_secs_f64() * 1e3);
    println!(
        "kvp_ecriture_us {}",
        kvp.iter()
            .map(|(n, d)| format!("par_ecriture_{n}={:.1}", d.as_secs_f64() * 1e6 / *n as f64))
            .collect::<Vec<_>>()
            .join(" ")
    );
    if o.players > 0 {
        let received_watch: Vec<u64> = summary.per_robot.iter().map(|p| p[1]).collect();
        let mean = received_watch.iter().sum::<u64>() as f64 / received_watch.len().max(1) as f64 / window.as_secs_f64();
        let mut ages = summary.ages_us.clone();
        println!(
            "joueurs recu_octets_s_moyenne={mean:.0} age_us {} illisibles={}",
            summarize(&mut ages).raw(),
            summary.unreadable
        );
    }
    println!(
        "couche lignes={} alertes={} plus_long={:.2}ms({})",
        a.written.lines.load(Relaxed),
        a.written.alerts.load(Relaxed),
        r.longest.0 as f64 / 1e6,
        r.longest.1
    );
    for alert in a.written.first.lock().map(|p| p.clone()).unwrap_or_default().iter().take(5) {
        println!("  alerte : {alert}");
    }
    if fine {
        system::fine_timer(false);
    }
    Ok(())
}
