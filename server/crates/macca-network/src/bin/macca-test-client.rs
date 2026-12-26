//! Le client d'essai du multijoueur, sans le jeu : la couche côté client avec un faux hôte, reliée par le réseau à un
//! serveur. `--cache` : ses ressources viennent du serveur et se gardent chiffrées ; `--resources` : un dossier local.
//!
//! ```text
//! macca-test-client --server 127.0.0.1:30121 --key <clé publique du serveur, 64 chiffres hexadécimaux>
//!                    [--name Essai] [--cache <dossier> | --resources <dossier>] [--duration <secondes>]
//!                    [--command "<ligne>"]… [--identity <dossier>] [--language <code>] [--seat <place>]
//! ```
//!
//! `--command` : une ligne de console, une seconde après l'arrivée. `--identity` : le dossier de sa clé, créée si elle manque ; sans lui,
//! le serveur ne connaît que son adresse. `--language` : celle qu'il dit au serveur. `--seat` : la place que son lanceur tient déjà, en hexadécimal, avec `--cache` et
//! `--identity`. Une ligne à son clavier : il part, avec elle pour
//! raison (`the game closed` : un jeu qui plante) ; vide, comme un jeu qu'on ferme. Sortie : 0 la fin, 3 renvoyé par le serveur,
//! 4 connexion perdue, 2 connexion impossible ou arguments faux.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use macca_content::{Limits, Reserve};
use macca_network::player_identity::{self, PlayerKey};
use macca_network::{ClientEndpoint, PublicKey, Closing, Seat, Settings};
use macca_resources::client::{self, Client, Order, Snapshot};
use macca_resources::clock::Clock;
use macca_resources::host::FakeHost;
use macca_resources::natives::TableNatives;
use macca_resources::scriptings::Catalog;
use macca_resources::source::ROOT_MEMORY;
use macca_resources::output::{Level, Output, without_colors};
use macca_resources::transport::{EXITING, Message, Origin, Target, Transport};

struct Arguments {
    server: SocketAddr,
    key: PublicKey,
    name: String,
    /// Les ressources du joueur : sa réserve (prises au serveur), ou un dossier (les essais anciens).
    resources: Resources,
    duration: Option<Duration>,
    commands: Vec<String>,
    key_folder: Option<PathBuf>,
    language: Option<String>,
    seat: Option<Seat>,
}

/// La connexion du joueur, avec ce que `macca-net` y ajoute : la preuve de son identité à l'arrivée, et la raison de son départ.
struct Passenger {
    endpoint: ClientEndpoint,
    identity: Option<Arc<PlayerKey>>,
    leave: Arc<Mutex<String>>,
}

impl Transport for Passenger {
    fn send(&mut self, target: Target, mut message: Message) -> Result<(), String> {
        if let (Message::Arrival { identifiers, .. }, Some(key)) = (&mut message, &self.identity) {
            identifiers.extend(self.endpoint.identity_proof(key));
        }
        self.endpoint.send(target, message)
    }

    fn receive(&mut self) -> Option<(Origin, Message)> {
        self.endpoint.receive()
    }

    fn catalog(&mut self) -> Option<Arc<Catalog>> {
        self.endpoint.catalog()
    }
}

impl Drop for Passenger {
    fn drop(&mut self) {
        self.endpoint.close(&self.leave.lock().unwrap_or_else(|e| e.into_inner()));
    }
}

enum Resources {
    Reserve(PathBuf),
    Folder(PathBuf),
}

fn parse_arguments() -> Result<Arguments, String> {
    let mut raw = std::env::args().skip(1);
    let (mut server, mut key, mut name, mut resources, mut duration, mut commands) =
        (None, None, "Essai".to_owned(), None, None, Vec::new());
    let (mut reserve, mut key_folder, mut language, mut seat) = (None, None, None, None);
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
            "--identity" => key_folder = Some(PathBuf::from(value()?)),
            "--language" => language = Some(value()?),
            "--seat" => {
                let text = value()?;
                let bytes: Vec<u8> = (0..text.len() / 2).filter_map(|i| u8::from_str_radix(text.get(2 * i..2 * i + 2)?, 16).ok()).collect();
                seat = Some(Seat::from_bytes(bytes.as_slice().try_into().map_err(|_| "--seat : 36 octets en hexadécimal".to_owned())?));
            }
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
        key_folder,
        language,
        seat,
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
    let identity = match a.key_folder.as_deref().map(player_identity::store::load_or_create).transpose() {
        Ok(k) => k.map(Arc::new),
        Err(e) => {
            println!("[{:8.3} s] identité illisible : {e}", start.elapsed().as_secs_f64());
            return ExitCode::from(2);
        }
    };
    let connection = match &a.resources {
        Resources::Reserve(folder) => {
            let reserve = Reserve::open(folder, Limits::default());
            let done = match a.seat.clone().zip(identity.clone()) {
                Some(seat) => ClientEndpoint::take_seat(a.server, a.key.pinned(), Settings::default(), reserve, Arc::default(), seat),
                None => ClientEndpoint::connect_with_reserve(a.server, a.key.pinned(), Settings::default(), reserve),
            };
            done.map(|(b, c)| (b, c, macca_resources::Settings::for_data(Path::new(ROOT_MEMORY))))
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
            "[{:8.3} s] contenu {} prêt : {} ressource(s) lisible(s) avant l'accueil, {} objet(s) reçu(s), {} octets",
            start.elapsed().as_secs_f64(),
            m.content,
            catalog.manifests.len(),
            m.objects,
            m.objects_bytes
        );
    }

    if let Some(key) = &identity {
        println!("[{:8.3} s] identité {}", start.elapsed().as_secs_f64(), key.identifier());
    }

    settings.natives = None;
    settings.kvp = None;
    settings.server = false;
    settings.language = a.language.clone();
    settings.player_name = Some(a.name.clone());
    let leave = Arc::new(Mutex::new(EXITING.to_owned()));
    let (goes, asked) = channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        if std::io::stdin().read_line(&mut line).is_ok_and(|n| n > 0) {
            let _ = goes.send(line.trim().to_owned());
        }
    });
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
        host: host.clone(),
        transport: Some(Box::new(Passenger { endpoint, identity, leave: leave.clone() })),
        orders,
        snapshot: Arc::new(Mutex::new(Snapshot::default())),
        alone: None,
    });

    // Le tick du client, 60 fois par seconde, comme le jeu.
    let step = Duration::from_micros(16_667);
    let mut commands = Some(a.commands);
    let mut view_end: Option<Instant> = None;
    let mut console = None;
    let code = loop {
        client.tick();
        // Ce que le vrai jeu laisse à son lanceur, qui montre alors le bouton de la console.
        let port = macca_resources::reserved::console_port();
        if std::mem::replace(&mut console, port) != port {
            println!("[{:8.3} s] console web : {}, sur « {} »", start.elapsed().as_secs_f64(), port.unwrap_or(0), macca_resources::reserved::server_name());
        }
        for said in std::mem::take(&mut *host.waits.lock().unwrap_or_else(|e| e.into_inner())) {
            match said {
                Some(text) => println!("[{:8.3} s] le serveur le fait attendre : {text}", start.elapsed().as_secs_f64()),
                None => println!("[{:8.3} s] admis", start.elapsed().as_secs_f64()),
            }
        }
        if let Some(c) = commands.take_if(|_| start.elapsed() >= Duration::from_secs(1)) {
            for line in c {
                let _ = send_orders.send(Order::Command(line));
            }
        }
        if let Ok(reason) = asked.try_recv() {
            if !reason.is_empty() {
                *leave.lock().unwrap_or_else(|e| e.into_inner()) = reason;
            }
            break 0;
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
