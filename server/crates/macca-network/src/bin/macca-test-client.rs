//! Le client d'essai du multijoueur, sans le jeu : la couche côté client avec un faux hôte, reliée par le réseau à un
//! serveur. `--cache` : ses ressources viennent du serveur et se gardent chiffrées ; `--resources` : un dossier local.
//!
//! ```text
//! macca-test-client --server 127.0.0.1:30130 --key <clé publique du serveur, 64 chiffres hexadécimaux>
//!                    [--name Essai] [--cache <dossier> | --resources <dossier>] [--duration <secondes>]
//!                    [--command "<ligne>"]…
//! ```
//!
//! `--command` : une ligne de console, une seconde après l'arrivée. Sortie : 0 fin de la durée, 3 renvoyé par le
//! serveur, 4 connexion perdue, 2 connexion impossible ou arguments faux.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use macca_content::{Limits, Reserve};
use macca_network::{ClientEndpoint, PublicKey, Closing, Settings};
use macca_resources::client::{self, Client, Order, Snapshot};
use macca_resources::clock::Clock;
use macca_resources::host::FakeHost;
use macca_resources::natives::TableNatives;
use macca_resources::scriptings::Catalog;
use macca_resources::source::ROOT_MEMORY;
use macca_resources::output::{Level, Output, without_colors};

struct Arguments {
    server: SocketAddr,
    key: PublicKey,
    name: String,
    /// Les ressources du joueur : sa réserve (prises au serveur), ou un dossier (les essais anciens).
    resources: Resources,
    duration: Option<Duration>,
    commands: Vec<String>,
}

enum Resources {
    Reserve(PathBuf),
    Folder(PathBuf),
}

fn parse_arguments() -> Result<Arguments, String> {
    let mut raw = std::env::args().skip(1);
    let (mut server, mut key, mut name, mut resources, mut duration, mut commands) =
        (None, None, "Essai".to_owned(), None, None, Vec::new());
    let mut reserve = None;
    while let Some(a) = raw.next() {
        let mut value = || raw.next().ok_or_else(|| format!("{a} : une valeur est attendue"));
        match a.as_str() {
            "--server" => server = Some(value()?.parse::<SocketAddr>().map_err(|e| format!("--server : {e}"))?),
            "--key" => key = Some(value()?.parse::<PublicKey>()?),
            "--name" => name = value()?,
            "--resources" => resources = Some(PathBuf::from(value()?)),
            "--cache" => reserve = Some(PathBuf::from(value()?)),
            "--duration" => {
                let s = value()?.replace(',', ".").parse::<f64>().map_err(|e| format!("--duration : {e}"))?;
                duration = Some(Duration::from_secs_f64(s.max(0.0)));
            }
            "--command" => commands.push(value()?),
            other => return Err(format!("argument inconnu : {other}")),
        }
    }
    let resources = match (reserve, resources) {
        (Some(_), Some(_)) => return Err("--cache ou --resources, pas les deux".to_owned()),
        (Some(r), None) => Resources::Reserve(r),
        (None, d) => Resources::Folder(d.unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("test"))),
    };
    let server = server.ok_or("--server <address:port> is expected")?;
    if !server.ip().is_loopback() {
        return Err(format!("{server}: the test client only joins a server of this PC (127.0.0.1)"));
    }
    Ok(Arguments {
        server,
        key: key.ok_or("--key <clé publique du serveur> est attendue")?,
        name,
        resources,
        duration,
        commands,
    })
}

fn main() -> ExitCode {
    let a = match parse_arguments() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let start = Instant::now();
    let output = Output::new(move |level, text| {
        let mark = if level == Level::Alert { "! " } else { "" };
        println!("[{:8.3} s] {mark}{}", start.elapsed().as_secs_f64(), without_colors(text));
    });
    let connection = match &a.resources {
        Resources::Reserve(folder) => {
            let reserve = Reserve::open(folder, Limits::default());
            ClientEndpoint::connect_with_reserve(a.server, a.key.pinned(), Settings::default(), reserve)
                .map(|(b, c)| (b, c, macca_resources::Settings::for_data(Path::new(ROOT_MEMORY))))
        }
        Resources::Folder(folder) => ClientEndpoint::connect(a.server, a.key.pinned(), Settings::default())
            .map(|b| (b, Arc::new(Catalog::read(folder)), macca_resources::Settings::for_data(folder))),
    };
    let (endpoint, catalog, mut settings) = match connection {
        Ok(c) => c,
        Err(e) => {
            println!("[{:8.3} s] connexion impossible : {e}", start.elapsed().as_secs_f64());
            return ExitCode::from(2);
        }
    };
    let monitor = endpoint.monitor();
    println!("[{:8.3} s] connecté à {}, joueur {}", start.elapsed().as_secs_f64(), a.server, monitor.player());
    if matches!(a.resources, Resources::Reserve(_)) {
        let m = monitor.measures();
        println!(
            "[{:8.3} s] contenu {} prêt : {} ressource(s), {} objet(s) reçu(s), {} octets",
            start.elapsed().as_secs_f64(),
            m.content,
            catalog.manifests.len(),
            m.objects,
            m.objects_bytes
        );
    }

    settings.natives = None;
    settings.kvp = None;
    settings.server = false;
    settings.player_name = Some(a.name.clone());
    let host = Arc::new(FakeHost::new());
    // Le faux hôte ne note pas les natives appelées : la mémoire reste la même pendant un long essai.
    host.silence();
    let (send_orders, orders) = channel();
    let client = Client::new(client::Setup {
        settings,
        clock: Clock::real(),
        output,
        catalog,
        natives: Arc::new(TableNatives::builtin()),
        host,
        transport: Some(Box::new(endpoint)),
        orders,
        snapshot: Arc::new(Mutex::new(Snapshot::default())),
        alone: None,
    });

    // Le tick du client, 60 fois par seconde, comme le jeu.
    let step = Duration::from_micros(16_667);
    let mut commands = Some(a.commands);
    let mut view_end: Option<Instant> = None;
    let code = loop {
        client.tick();
        if let Some(c) = commands.take_if(|_| start.elapsed() >= Duration::from_secs(1)) {
            for line in c {
                let _ = send_orders.send(Order::Command(line));
            }
        }
        if let Some(duration) = a.duration
            && start.elapsed() >= duration
        {
            break 0;
        }
        // La connexion fermée : quelques ticks encore, pour que la couche l'apprenne et le dise.
        if let Some((closing, reason)) = monitor.closing() {
            let view = *view_end.get_or_insert_with(Instant::now);
            if view.elapsed() >= Duration::from_millis(100) {
                println!("[{:8.3} s] connexion fermée : {reason}", start.elapsed().as_secs_f64());
                break if closing == Some(Closing::Kick) { 3 } else { 4 };
            }
        }
        std::thread::sleep(step);
    };
    let m = monitor.measures();
    println!(
        "[{:8.3} s] mesures : aller-retour {:.1} ms, {} messages envoyés ({} octets), {} reçus ({} octets), {} paquets \
         perdus sur {} ; contenu {} : {} objet(s) reçu(s) ({} octets), {} manifeste(s)",
        start.elapsed().as_secs_f64(),
        m.rtt.as_secs_f64() * 1000.0,
        m.sent_messages,
        m.sent_bytes,
        m.received_messages,
        m.received_bytes,
        m.lost_packets,
        m.sent_packets,
        m.content,
        m.objects,
        m.objects_bytes,
        m.manifests
    );
    client.stop();
    drop(client);
    ExitCode::from(code)
}
