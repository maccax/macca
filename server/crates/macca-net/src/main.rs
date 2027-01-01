//! `macca-net.exe`, le programme réseau du joueur en Mode Multiplayer : le jeu ne parle jamais au réseau. Il ouvre la
//! liaison du jeu, se connecte en QUIC à la clé épinglée, passe au jeu les étapes, les fichiers déchiffrés (en mémoire
//! seulement) et les messages, et reprend seul une coupure. Rien ne part d'ici ailleurs qu'au serveur.
//!
//! ```text
//! macca-net.exe --server <hôte:port> --key <clé publique du serveur, 64 chiffres hexadécimaux>
//!               --cache <dossier de la réserve> --link <nom de la liaison> [--game <version du jeu>] [--seat <place>]
//! macca-net.exe --probe --server <hôte:port> [--key <clé publique du serveur>]
//! macca-net.exe --fetch --server <hôte:port> --key <clé publique du serveur> --cache <dossier de la réserve>
//! macca-net.exe --wait --server <hôte:port> --key <clé publique du serveur> [--name <pseudo>] [--game <version du jeu>] [--language <code>]
//! macca-net.exe --console --server <hôte:port de sa console> --key <clé publique du serveur> [--name <pseudo>]
//! ```
//!
//! Sortie : 0 partie finie, 1 erreur de la liaison, 2 arguments faux ou liaison introuvable, 3 connexion refusée. La
//! sonde du lanceur : 0 répond avec cette clé, 3 ne répond pas, 4 autre clé, 5 autre version, 2 arguments faux ; à 0, une ligne
//! sur la sortie : `{"players":64,"slots":64,"game":"dev","waiting":6,"room":58}` (`game` : absent d'un serveur qui ne le dit pas ; `waiting` : ceux qui
//! attendent une place, `room` : combien peuvent encore les rejoindre, absents d'un serveur d'avant Macca 0.5.8 ; `"filtered":true` : une ressource y regarde qui
//! arrive, le lanceur peut frapper avant de démarrer le jeu). Sans `--key`, la sonde
//! commence sa ligne par la clé du serveur, `"key":"…"`, pour un premier contact. Entrer demande toujours `--key`. La ligne finit par les actes de cette
//! clé, tels que le serveur les montre : `"succession":["<acte signé>",…]`. À 5, elle dit si la version du serveur est plus récente que celle-ci : `{"newer":true}`.
//!
//! `--fetch` télécharge avant d'entrer ([`fetch`]). Une ligne par progrès, `{"received":<octets>,"total":<octets>}`. 0 : tout est là ; 1 : plus rien n'arrive ; 3 : ce serveur ne
//! donne rien avant l'entrée ; 4 : la liste n'est pas de ce serveur ; 6 : le disque du joueur refuse. Dans tous les cas, l'entrée prend ce qui manque. Il s'arrête avec celui qui l'a
//! lancé, quand son entrée se ferme.
//!
//! `--wait` attend à l'entrée, le jeu fermé ([`wait`]). Une ligne par nouvelle : `{"waiting":"<ce que dit le serveur>"}`, puis `{"turn":180,"seat":"<place>"}`, son tour : le jeu a tant de
//! secondes pour venir avec `--seat <place>`. `go` sur son entrée : le jeu démarre ; `leave` : il est tombé, la place est rendue. Son entrée se ferme avant `go` : le joueur renonce.
//! 0 : le jeu a pris la place, ou le joueur a renoncé ;
//! 3 : le serveur l'a renvoyé, ou ne répond plus, et la dernière ligne dit pourquoi, `{"end":"refused","reason":"…"}` ; 6 : pas de clé de joueur, le jeu attendra lui-même.
//!
//! `--console` ouvre la console web d'un serveur ([`tunnel`]). Il lit une ligne sur son entrée, `{"password":"…"}` ou `{}` : un mot de passe ne va jamais sur une ligne de commande. Puis une ligne sur la sortie, l'adresse à
//! ouvrir dans le navigateur : `{"open":"http://…"}`. Chaque ligne de plus sur l'entrée en demande une neuve : la page se rouvre. Il finit avec celui qui l'a lancé, ou deux minutes après la dernière page : 0 fini, 3 personne ne
//! répond, 4 une autre clé, 7 on n'y entre pas, 8 toutes ses places sont prises.

use std::process::ExitCode;

#[cfg(windows)]
mod awake;
#[cfg_attr(not(windows), allow(dead_code))]
mod fetch;
#[cfg(windows)]
mod poses;
#[cfg(windows)]
mod sound;
#[cfg(windows)]
mod tunnel;
#[cfg(windows)]
mod wait;

fn main() -> ExitCode {
    #[cfg(windows)]
    {
        ExitCode::from(program::principal())
    }
    #[cfg(not(windows))]
    {
        eprintln!("macca-net : ce programme ne sert que sous Windows (le jeu)");
        ExitCode::from(2)
    }
}

#[cfg(windows)]
mod program {
    use std::collections::{HashMap, HashSet};
    use std::io::Write as _;
    use std::net::{SocketAddr, ToSocketAddrs};
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering::{Acquire, Relaxed, Release}};
    use std::sync::mpsc::{RecvTimeoutError, channel};
    use std::time::{Duration, Instant};

    use macca_content::Reserve;
    use macca_link::net::NetLink;
    use macca_link::frames::{self, Step};
    use macca_link::return_path::server_is_ahead;
    use macca_link::{Kind, Settings as LinkSettings};
    use macca_resources::banned::Banned;
    use macca_network::{Caller, ClientEndpoint, ConsoleLink, ConsoleRefusal, PublicKey, Closing, ProbeRefusal, Probing, SEAT_GONE, Seat, Settings, Tracked, Monitor};
    use macca_network::player_identity::{self, PlayerKey};
    use macca_resources::scriptings::Catalog;
    use macca_resources::source::Source;
    use macca_resources::frame::{self, Limits, Direction};
    use macca_resources::transport::{ALREADY_HERE, REPLACED, Target, Message, Transport};

    use macca_voice::wire::FromSound;

    use crate::awake::Awake;
    use crate::poses::Poses;
    use crate::sound::Sound;
    use crate::wait::{Knock, Said, Signal};

    const LINK_OUTPUT: u8 = 1;
    const ARGUMENTS_OUTPUT: u8 = 2;
    const REFUSAL_OUTPUT: u8 = 3;
    /// La sonde : le serveur répond avec une autre clé.
    const KEY_OUTPUT: u8 = 4;
    /// La sonde : le serveur ne parle pas la même version.
    const VERSION_OUTPUT: u8 = 5;
    const DISK_OUTPUT: u8 = 6;
    /// La console d'un serveur : pas le droit d'y entrer ; toutes ses places sont prises.
    const CLOSED_OUTPUT: u8 = 7;
    const FULL_OUTPUT: u8 = 8;

    /// Le temps que la sonde attend une réponse, comme celle de l'annuaire. QUIC redemande après une, trois, puis sept secondes : à trois, deux paquets perdus de suite, ou un PC chargé, faisaient dire d'un serveur ouvert
    /// qu'il ne répond pas. Le lanceur en laisse vingt, le nom compris (`PROBE_MAX`).
    const PROBE_DELAY: Duration = Duration::from_secs(5);

    /// Sans un paquet du serveur pendant ce temps (un signe de vie passe chaque
    /// seconde), le jeu montre « Reconnexion… ».
    const SILENCE: Duration = Duration::from_secs(3);

    /// Entre deux mesures de la connexion, tant que la console F8 les regarde.
    const STATS_EVERY: Duration = Duration::from_millis(200);

    /// Le battement des poses du joueur, 60 Hz.
    const TICK: Duration = Duration::from_micros(16_667);

    #[derive(Default)]
    struct Arguments {
        server: Option<String>,
        key: Option<String>,
        reserve: Option<PathBuf>,
        link: Option<String>,
        /// La version du jeu chargé : un serveur qui joue sur une autre est refusé avant tout téléchargement.
        game: Option<String>,
        /// La sonde (`--probe`) : seulement `--server`, et `--key` si on la connaît.
        probe: bool,
        /// Télécharger avant d'entrer : `--server`, `--key`, `--cache`.
        fetch: bool,
        /// La console d'un serveur : `--server`, `--key`, et `--name`.
        console: bool,
        name: Option<String>,
        /// L'identifiant Macca de ce PC (`--identity`), pour le lanceur qui le montre au joueur.
        identity: bool,
        /// Attendre à l'entrée, le jeu fermé : `--server`, `--key`, et ce que le jeu dirait du joueur.
        wait: bool,
        language: Option<String>,
        /// La place que le lanceur tient déjà ([`macca_link::seat`]).
        seat: Option<String>,
    }

    fn parse_arguments(raw: &[String]) -> Result<Arguments, String> {
        let mut a = Arguments::default();
        let mut i = raw.iter();
        while let Some(name) = i.next() {
            let mut value = || i.next().cloned().ok_or_else(|| format!("{name} : une valeur est attendue"));
            match name.as_str() {
                "--server" => a.server = Some(value()?),
                "--key" => a.key = Some(value()?),
                "--cache" => a.reserve = Some(PathBuf::from(value()?)),
                "--link" => a.link = Some(value()?),
                "--game" => a.game = Some(value()?),
                "--probe" => a.probe = true,
                "--fetch" => a.fetch = true,
                "--console" => a.console = true,
                "--name" => a.name = Some(value()?),
                "--identity" => a.identity = true,
                "--wait" => a.wait = true,
                "--language" => a.language = Some(value()?),
                "--seat" => a.seat = Some(value()?),
                other => return Err(format!("argument inconnu : {other}")),
            }
        }
        Ok(a)
    }

    pub(crate) fn principal() -> u8 {
        let raw: Vec<String> = std::env::args().skip(1).collect();
        let a = match parse_arguments(&raw) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("macca-net : {e}");
                return ARGUMENTS_OUTPUT;
            }
        };
        if a.probe {
            return probe(&a);
        }
        if a.fetch {
            return fetch(&a);
        }
        if a.console {
            return console(&a);
        }
        if a.identity {
            return identity();
        }
        if a.wait {
            return wait(&a);
        }
        let Some(name) = &a.link else {
            eprintln!("macca-net : --link <nom> est attendu (macca-net est lancé par le jeu)");
            return ARGUMENTS_OUTPUT;
        };
        let mut l = match NetLink::open(name, LinkSettings::default()) {
            Ok(l) => l,
            Err(e) => {
                eprintln!("macca-net : la liaison avec le jeu ne s'ouvre pas ({e})");
                return ARGUMENTS_OUTPUT;
            }
        };
        // Le signe de vie de macca-net, et le regard sur le jeu, sur leur fil : le fil principal peut attendre la
        // connexion plusieurs secondes.
        let gone_game = Arc::new(AtomicBool::new(false));
        let (mut watcher, gone) = (l.watcher(), gone_game.clone());
        let lance = std::thread::Builder::new().name("macca-net-veilleur".into()).spawn(move || {
            while watcher.beat() {
                std::thread::sleep(watcher.pulse());
            }
            gone.store(true, Release);
        });
        if lance.is_err() {
            return refuse(&mut l, Kind::Link, "cannot start the watch thread".to_owned());
        }
        run(&mut l, &a, &gone_game)
    }

    /// La sonde. Le serveur répond-il, avec cette clé ? Sans clé, avec laquelle ? Ce qu'il dit va sur la sortie, une erreur sur la sortie d'erreur.
    fn probe(a: &Arguments) -> u8 {
        let Some(server) = &a.server else {
            eprintln!("macca-net : --probe demande --server <hôte:port>");
            return ARGUMENTS_OUTPUT;
        };
        let expected = match a.key.as_deref().map(str::parse::<PublicKey>).transpose() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("macca-net : la clé du serveur est illisible ({e})");
                return ARGUMENTS_OUTPUT;
            }
        };
        let address = match resolve(server) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("macca-net : {e}");
                return if e.starts_with("unreadable") { ARGUMENTS_OUTPUT } else { REFUSAL_OUTPUT };
            }
        };
        let answer = match expected {
            Some(key) => macca_network::probe(address, key.pinned(), PROBE_DELAY).map(|p| (String::new(), p)),
            None => macca_network::discover(address, PROBE_DELAY).map(|(key, p)| (format!("\"key\":\"{key}\","), p)),
        };
        match answer {
            Ok((key, p)) => {
                // Le nom est vérifié à la lecture : rien à échapper.
                let game = p.game_version.map(|g| format!(",\"game\":\"{g}\"")).unwrap_or_default();
                let waiting = p.waiting.map(|(n, room)| format!(",\"waiting\":{n},\"room\":{room}")).unwrap_or_default();
                let filtered = if p.filtered { ",\"filtered\":true" } else { "" };
                let deeds = Some(p.succession).filter(|s| !s.is_empty()).and_then(|s| serde_json::to_string(&s).ok());
                let deeds = deeds.map(|d| format!(",\"succession\":{d}")).unwrap_or_default();
                // Une sortie fermée n'est pas une erreur : le code de sortie suffit.
                let _ = writeln!(std::io::stdout(), "{{{key}\"players\":{},\"slots\":{}{game}{waiting}{filtered}{deeds}}}", p.players, p.slots);
                0
            }
            Err(refusal) => {
                let (code, reason) = match refusal {
                    ProbeRefusal::ContentKey(r) => (KEY_OUTPUT, r),
                    ProbeRefusal::Version(r) => (VERSION_OUTPUT, r),
                    ProbeRefusal::Mute(r) => (REFUSAL_OUTPUT, r),
                };
                if code == VERSION_OUTPUT {
                    let _ = writeln!(std::io::stdout(), "{{\"newer\":{}}}", server_is_ahead(&reason));
                }
                eprintln!("macca-net : sonde de {server} : {reason}");
                code
            }
        }
    }

    fn console(a: &Arguments) -> u8 {
        let (Some(server), Some(key)) = (a.server.clone(), a.key.as_deref().and_then(|k| k.parse::<PublicKey>().ok())) else {
            eprintln!("macca-net : --console demande --server <hôte:port> et --key <clé>");
            return ARGUMENTS_OUTPUT;
        };
        if let Err(e) = resolve(&server) {
            eprintln!("macca-net : {e}");
            return if e.starts_with("unreadable") { ARGUMENTS_OUTPUT } else { REFUSAL_OUTPUT };
        }
        let mut first = String::new();
        let _ = std::io::stdin().read_line(&mut first);
        let password = serde_json::from_str::<serde_json::Value>(&first).ok().and_then(|v| v.get("password")?.as_str().map(str::to_owned));
        // Le lanceur tient l'autre bout de notre entrée : il redemande la page ; il se ferme, ou tombe, et la page avec lui.
        let (again, asked) = channel();
        let entered = Arc::new(AtomicBool::new(false));
        let inside = entered.clone();
        std::thread::spawn(move || {
            for _ in std::io::stdin().lines().map_while(Result::ok) {
                let _ = again.send(());
            }
            if !inside.load(Relaxed) {
                std::process::exit(0);
            }
        });
        let (Some(player), name) = (player_key(), a.name.clone().unwrap_or_default()) else {
            eprintln!("macca-net : pas de clé de joueur, la console ne s'ouvre pas");
            return CLOSED_OUTPUT;
        };
        let reach = move || {
            let address = resolve(&server).map_err(ConsoleRefusal::Silent)?;
            ConsoleLink::open(address, key.pinned(), &Caller { key: &player, name: &name, password: password.as_deref(), version: env!("CARGO_PKG_VERSION") })
        };
        let tunnel = match crate::tunnel::Tunnel::open(Box::new(reach)) {
            Ok(t) => t,
            Err(refusal) => {
                eprintln!("macca-net : console : {refusal:?}");
                return match refusal {
                    ConsoleRefusal::Key(_) => KEY_OUTPUT,
                    ConsoleRefusal::Closed => CLOSED_OUTPUT,
                    ConsoleRefusal::Full => FULL_OUTPUT,
                    ConsoleRefusal::Silent(_) => REFUSAL_OUTPUT,
                };
            }
        };
        entered.store(true, Relaxed);
        let page = crate::tunnel::serve(tunnel.clone(), &key);
        let show = || {
            let open = page.as_ref().map_err(String::clone)?.open()?;
            let mut out = std::io::stdout().lock();
            writeln!(out, "{}", serde_json::json!({ "open": open })).and_then(|()| out.flush()).map_err(|e| e.to_string())
        };
        if let Err(e) = show() {
            eprintln!("macca-net : la page de la console ne s'ouvre pas ({e})");
            return LINK_OUTPUT;
        }
        while !tunnel.over() {
            let start = Instant::now();
            match asked.recv_timeout(Duration::from_secs(1)) {
                Ok(()) => {
                    tunnel.seen();
                    let _ = show();
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            // Le PC sort de veille : la page va se manifester, lui en laisser le temps.
            if start.elapsed() > Duration::from_secs(20) {
                tunnel.seen();
            }
        }
        tunnel.leave();
        0
    }

    fn fetch(a: &Arguments) -> u8 {
        let (Some(server), Some(key), Some(reserve)) = (&a.server, a.key.as_deref().and_then(|k| k.parse::<PublicKey>().ok()), &a.reserve) else {
            eprintln!("macca-net : --fetch demande --server <hôte:port>, --key <clé> et --cache <dossier>");
            return ARGUMENTS_OUTPUT;
        };
        let address = match resolve(server) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("macca-net : {e}");
                return if e.starts_with("unreadable") { ARGUMENTS_OUTPUT } else { REFUSAL_OUTPUT };
            }
        };
        // Le lanceur tient l'autre bout de notre entrée : il se ferme, ou tombe, et nous avec. Ce qui est arrivé reste.
        std::thread::spawn(|| {
            let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
            std::process::exit(i32::from(LINK_OUTPUT));
        });
        let say = |p: crate::fetch::Progress| {
            let mut out = std::io::stdout().lock();
            let _ = writeln!(out, "{{\"received\":{},\"total\":{}}}", p.received, p.total).and_then(|()| out.flush());
        };
        let _awake = Awake::keep();
        match crate::fetch::run(address, server, key, &Reserve::open(reserve, macca_content::Limits::default()), say) {
            Ok(_) => 0,
            Err(e) => {
                eprintln!("macca-net : téléchargement : {e:?}");
                match e {
                    crate::fetch::Failure::Off(_) => REFUSAL_OUTPUT,
                    crate::fetch::Failure::Lost(_) => LINK_OUTPUT,
                    crate::fetch::Failure::List(_) => KEY_OUTPUT,
                    crate::fetch::Failure::Disk(_) => DISK_OUTPUT,
                }
            }
        }
    }

    /// Attendre à l'entrée, le jeu fermé.
    fn wait(a: &Arguments) -> u8 {
        let (Some(server), Some(key)) = (&a.server, a.key.as_deref().and_then(|k| k.parse::<PublicKey>().ok())) else {
            eprintln!("macca-net : --wait demande --server <hôte:port> et --key <clé>");
            return ARGUMENTS_OUTPUT;
        };
        let say = |v: serde_json::Value| {
            let mut out = std::io::stdout().lock();
            let _ = writeln!(out, "{v}").and_then(|()| out.flush());
        };
        let end = |kind: Kind, reason: &str| {
            let kind = match reason {
                ALREADY_HERE => "here",
                REPLACED => "replaced",
                _ => macca_link::return_path::name_kind(kind),
            };
            let mut said = serde_json::json!({ "end": kind, "reason": reason });
            if kind == "version" {
                said["newer"] = server_is_ahead(reason).into();
            }
            say(said);
            REFUSAL_OUTPUT
        };
        // Ses ordres s'écoutent d'abord : une annulation compte dès la recherche de l'adresse.
        let (wake, signals) = channel();
        let orders = wake.clone();
        std::thread::spawn(move || {
            for line in std::io::stdin().lines().map_while(Result::ok) {
                match line.trim() {
                    "go" => drop(orders.send(Signal::Go)),
                    "leave" => drop(orders.send(Signal::Leave)),
                    _ => {}
                }
            }
            let _ = orders.send(Signal::Left);
        });
        let address = match resolve(server) {
            Ok(a) => a,
            Err(e) if e.starts_with("unreadable") => {
                eprintln!("macca-net : {e}");
                return ARGUMENTS_OUTPUT;
            }
            Err(e) => return end(Kind::Unreachable, &e),
        };
        let Some(identity) = player_key() else { return DISK_OUTPUT };
        // Le jeu dit la même chose de tout joueur, tant qu'il ne sait pas son nom.
        let name = a.name.clone().unwrap_or_else(|| "Player".to_owned());
        let knock = Knock { address, key, identity, name, game: a.game.clone(), language: a.language.clone() };
        let told = |said: Said| {
            say(match said {
                Said::Waiting(text) => serde_json::json!({ "waiting": text }),
                Said::Turn(seconds, seat) => serde_json::json!({ "turn": seconds, "seat": seat }),
            });
        };
        // Une heure dans une file, sans souris ni clavier.
        let _awake = Awake::keep();
        match knock.wait(&wake, &signals, &told) {
            Ok(()) => 0,
            Err((kind, reason)) => end(kind, &reason),
        }
    }

    /// Dit au jeu que la connexion n'a pas abouti, et pourquoi, puis s'en va.
    fn refuse(l: &mut NetLink, kind: Kind, reason: String) -> u8 {
        let _ = l.tell(&Step::Refusal { kind, reason: reason.clone() });
        l.finish(&reason);
        REFUSAL_OUTPUT
    }

    /// Le genre d'un refus, d'après sa raison (les textes du réseau et de l'envoi du code).
    pub(crate) fn classify(reason: &str) -> Kind {
        // Banni par son adresse, un joueur l'apprend dès la porte. Son admin écrit ce qu'il veut : les mots cherchés ensuite n'y diraient rien.
        if Banned::read(reason).is_some() {
            return Kind::Refused;
        }
        let r = reason.to_lowercase();
        let any_of = |patterns: &[&str]| patterns.iter().any(|m| r.contains(m));
        if any_of(&["server key refused", "server key changed", "server certificate", "presented no key"]) {
            Kind::ContentKey
        } else if any_of(&["version mismatch"]) {
            Kind::Version
        } else if any_of(&["server is full", "no player number left"]) {
            Kind::Full
        } else if any_of(&["shutting down"]) {
            Kind::Stop
        } else if any_of(&[
            "resource list was refused",
            "file from the server was refused",
            "session keys were refused",
            "resources from the server",
            "resources could not be received",
            "could not send a resource file",
            "refused a file of its own",
        ]) {
            Kind::Content
        } else if any_of(&[
            "did not answer",
            "timed out",
            "cannot connect",
            "connection reset",
            "unreachable",
            "still preparing its files",
            "did not progress",
            "connection lost",
            "cannot be resumed",
        ]) {
            Kind::Unreachable
        } else if any_of(&["unreadable server address", "invalid socket address"]) {
            Kind::Address
        } else if any_of(&["kicked"]) {
            Kind::Kicked
        } else {
            Kind::Other
        }
    }

    /// Le genre d'une coupure, d'après le code de fermeture de la connexion (et sa raison, à défaut).
    pub(crate) fn kind_closing(closing: Option<Closing>, reason: &str) -> Kind {
        match closing {
            Some(Closing::Kick) => Kind::Kicked,
            Some(Closing::Stop) => Kind::Stop,
            Some(Closing::Version) => Kind::Version,
            Some(Closing::Full) => Kind::Full,
            // Une reprise refusée (la session finie chez le serveur, ou un serveur qui a
            // redémarré) : une connexion perdue, que le lanceur reprendra.
            Some(Closing::Slow | Closing::Resume) | None => Kind::Lost,
            Some(Closing::Protocol | Closing::End) => classify(reason),
        }
    }

    /// L'adresse du serveur : `hôte:port`, l'hôte résolu par le service de noms de Windows ; une adresse IPv4 d'abord
    /// (un serveur écoute sur 127.0.0.1 par défaut, et `localhost` peut se résoudre en IPv6 d'abord).
    fn resolve(text: &str) -> Result<SocketAddr, String> {
        let readable_port = text.rsplit_once(':').is_some_and(|(_, p)| p.parse::<u16>().is_ok_and(|p| p != 0));
        if !readable_port {
            return Err(format!("unreadable server address '{text}' (expected host:port)"));
        }
        let addresses: Vec<SocketAddr> = text
            .to_socket_addrs()
            .map_err(|e| format!("the server address '{text}' cannot be resolved: {e}"))?
            .collect();
        addresses
            .iter()
            .find(|a| a.is_ipv4())
            .or_else(|| addresses.first())
            .copied()
            .ok_or_else(|| format!("the server address '{text}' cannot be resolved"))
    }

    /// Le dossier de la clé de développement : `MACCA_DEV_IDENTITY`, sinon `%LOCALAPPDATA%\MaccaDev`.
    fn identity_folder() -> Option<PathBuf> {
        std::env::var_os("MACCA_DEV_IDENTITY")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("MaccaDev")))
    }

    /// Ce que tout serveur lira de ce joueur. Sa clé, elle, ne sort jamais d'ici.
    fn identity() -> u8 {
        let Some(key) = player_key() else { return DISK_OUTPUT };
        let _ = writeln!(std::io::stdout(), "{{\"identifier\":\"{}\"}}", key.identifier());
        0
    }

    /// La clé du développeur, lue ou créée. Sans elle, il entre quand même, avec son seul identifiant d'IP.
    fn player_key() -> Option<PlayerKey> {
        let key = identity_folder().ok_or_else(|| "no folder (LOCALAPPDATA)".to_owned());
        key.and_then(|folder| player_identity::store::load_or_create(&folder))
            .inspect_err(|e| eprintln!("macca-net: no development key ({e}): no Macca identifier"))
            .ok()
    }

    /// Pourquoi ce jeu n'entre pas sur ce serveur ; `None` : la même version, ou un serveur d'avant, qui ne la dit pas.
    fn other_game(server: &Probing, game: &str) -> Option<String> {
        macca_resources::game_version::refusal(server.game_version.as_deref()?, &[macca_resources::game_version::declaration(game)])
    }

    fn run(l: &mut NetLink, a: &Arguments, gone_game: &AtomicBool) -> u8 {
        crate::awake::first();
        let (Some(server), Some(key), Some(reserve)) = (&a.server, &a.key, &a.reserve) else {
            return refuse(l, Kind::Address, "macca-net needs --server, --key and --cache".to_owned());
        };
        let player_key = player_key().map(Arc::new);
        let _ = l.tell(&Step::Connection { address: server.clone() });
        let key: PublicKey = match key.parse() {
            Ok(c) => c,
            Err(e) => return refuse(l, Kind::ContentKey, format!("the server key is unreadable: {e}")),
        };
        let address = match resolve(server) {
            Ok(a) => a,
            Err(e) if e.starts_with("unreadable") => return refuse(l, Kind::Address, e),
            Err(e) => return refuse(l, Kind::Unreachable, e),
        };

        // La connexion et le téléchargement, sur leur fil ; celui-ci dit où en est le téléchargement, et voit le jeu
        // partir.
        let open = {
            let folder = reserve.clone();
            move || Reserve::open(&folder, macca_content::Limits::default())
        };
        let tracked = Arc::new(Tracked::default());
        let (send, received) = channel();
        let s = tracked.clone();
        let game = a.game.clone();
        let kept = a.seat.clone().zip(player_key.clone());
        let lance = std::thread::Builder::new().name("macca-net-connexion".into()).spawn(move || {
            // La place que le lanceur tenait. Elle n'est plus gardée : le joueur entre comme les autres.
            if let Some((name, player)) = kept {
                let mut before = None;
                // Refusée, elle a peut-être changé de jeton entre-temps, le lanceur revenant d'une coupure : elle se relit une fois.
                for _ in 0..2 {
                    let Some(seat) = kept_seat(&name).filter(|seat| before.as_ref() != Some(seat)) else { break };
                    before = Some(seat.clone());
                    let done = ClientEndpoint::take_seat(address, key.pinned(), Settings::default(), open(), s.clone(), (seat, player.clone()));
                    if !done.as_ref().is_err_and(|reason| reason == SEAT_GONE) {
                        let _ = send.send(done);
                        return;
                    }
                }
                eprintln!("macca-net : la place tenue par le lanceur n'est plus gardée : une arrivée ordinaire");
            }
            // Tout de suite : le jeu ne se présente au serveur qu'une fois le monde chargé. Un serveur muet ou refusé, la connexion le dira.
            if let Some(why) = game.and_then(|g| other_game(&macca_network::probe(address, key.pinned(), PROBE_DELAY).ok()?, &g)) {
                let _ = send.send(Err(why));
                return;
            }
            let enter = || ClientEndpoint::connect_with_reserve_tracked(address, key.pinned(), Settings::default(), open(), s.clone());
            let mut done = enter();
            // Le serveur a redémarré pendant que ses fichiers descendaient : une arrivée neuve, ce qui est arrivé reste.
            if done.as_ref().is_err_and(|reason| reason == SEAT_GONE) {
                done = enter();
            }
            let _ = send.send(done);
        });
        if lance.is_err() {
            return refuse(l, Kind::Link, "cannot start the connection thread".to_owned());
        }
        let mut told = (u64::MAX, u64::MAX);
        let download = |s: &Tracked| Step::Download {
            received_objects: s.received_objects.load(Relaxed),
            total_objects: s.objects_to_receive.load(Relaxed),
            received_bytes: s.received_bytes.load(Relaxed),
            total_bytes: s.bytes_to_receive.load(Relaxed),
        };
        let (mut endpoint, catalog) = loop {
            match received.recv_timeout(Duration::from_millis(100)) {
                Ok(Ok(c)) => break c,
                Ok(Err(reason)) => return refuse(l, classify(&reason), reason),
                Err(RecvTimeoutError::Timeout) => {
                    if gone_game.load(Acquire) {
                        // Le jeu n'est plus là : rien à dire à personne.
                        return 0;
                    }
                    let e = download(&tracked);
                    if let Step::Download { received_objects, received_bytes, total_objects, .. } = e
                        && total_objects > 0
                        && (received_objects, received_bytes) != told
                    {
                        told = (received_objects, received_bytes);
                        let _ = l.tell(&e);
                    }
                }
                Err(RecvTimeoutError::Disconnected) => {
                    return refuse(l, Kind::Other, "internal error: the connection thread stopped".to_owned());
                }
            }
        };
        if tracked.objects_to_receive.load(Relaxed) > 0 {
            let _ = l.tell(&download(&tracked));
        }
        let monitor = endpoint.monitor();
        // Le réseau réveille ce fil à chaque message du serveur : il dort sinon.
        endpoint.at_wake(l.wake());
        let mut sent = HashMap::new();
        let mut number = 1u64;
        // Avant l'acceptation, le jeu n'a que l'écran de chargement ; ce qui est dit au joueur, c'est tout ce qu'il a reçu.
        match send_catalog(l, &catalog, number, &mut sent) {
            Ok(()) => {
                let count = |n: &std::sync::atomic::AtomicU64| u32::try_from(n.load(Relaxed)).unwrap_or(u32::MAX);
                let _ = l.tell(&Step::Ready { resources: count(&tracked.resources), files: count(&tracked.files), bytes: tracked.bytes.load(Relaxed) });
            }
            Err(e) => {
                endpoint.close("the game could not take the resources");
                return refuse(l, Kind::Link, e);
            }
        }
        relay(l, &mut endpoint, &monitor, &mut sent, &mut number, gone_game, player_key.as_deref())
    }

    /// La place gardée sous ce nom, par celui qui attend dans le lanceur.
    fn kept_seat(name: &str) -> Option<Seat> {
        match macca_link::seat::read(name) {
            Ok(mut bytes) => {
                let seat = bytes.as_slice().try_into().ok().map(Seat::from_bytes);
                macca_resources::source::erase(&mut bytes);
                seat
            }
            Err(e) => {
                eprintln!("macca-net : la place tenue par le lanceur ne se lit pas ({e})");
                None
            }
        }
    }

    /// Passe au jeu les fichiers de ce catalogue qu'il n'a pas déjà (déchiffrés, en mémoire, par morceaux), puis la
    /// liste complète. Ceux des dossiers `stream/` restent sur le disque, chiffrés : le jeu apprend seulement où, et de quoi les ouvrir.
    fn send_catalog(
        l: &mut NetLink,
        catalog: &Catalog,
        number: u64,
        sent: &mut HashMap<(String, String), [u8; 32]>,
    ) -> Result<(), String> {
        let Source::Memory(files) = &catalog.source else {
            return Err("the resources from the server are not in memory".to_owned());
        };
        let mut resources = files.resources();
        resources.sort();
        let (mut list, mut seen) = (Vec::new(), HashSet::new());
        for r in &resources {
            if r.len() > frames::MAX_NAME {
                return Err(format!("resource name of {} bytes", r.len()));
            }
            for c in files.paths(r) {
                if c.len() > frames::MAX_PATH {
                    return Err(format!("{r}: file path of {} bytes", c.len()));
                }
                let plain = files.read(r, &c)?.ok_or_else(|| format!("{r}/{c}: missing from the reserve"))?;
                let hash = *blake3::hash(&plain).as_bytes();
                let key = (r.clone(), c.to_lowercase());
                if sent.get(&key) != Some(&hash) {
                    send_file(l, r, &c, &plain)?;
                    sent.insert(key.clone(), hash);
                }
                seen.insert(key);
                list.push((r.clone(), c));
            }
        }
        sent.retain(|key, _| seen.contains(key));
        let parts: Vec<&[(String, String)]> = list.chunks(frames::CATALOG_PER_FRAME).collect();
        if parts.is_empty() {
            l.write(frames::CATALOG, &[&frames::catalog(number, true, &[])])?;
        }
        for (i, part) in parts.iter().enumerate() {
            l.write(frames::CATALOG, &[&frames::catalog(number, i + 1 == parts.len(), part)])?;
        }
        for r in &resources {
            for f in files.stream(r) {
                l.write(frames::STREAM, &[&frames::stream(r, &f)])?;
            }
        }
        Ok(())
    }

    fn send_file(l: &mut NetLink, r: &str, c: &str, content: &[u8]) -> Result<(), String> {
        let mut place = 0;
        loop {
            let end = (place + frames::CHUNK).min(content.len());
            let header = frames::file(r, c, content.len() as u64, place as u64);
            l.write(frames::FILE, &[&header, &content[place..end]])?;
            place = end;
            if place >= content.len() {
                return Ok(());
            }
        }
    }

    /// La partie : les messages dans les deux sens, les nouveaux catalogues à leur place, jusqu'au départ du jeu ou à
    /// la fermeture de la connexion.
    #[allow(clippy::too_many_arguments)]
    fn relay(
        l: &mut NetLink,
        endpoint: &mut ClientEndpoint,
        monitor: &Monitor,
        sent: &mut HashMap<(String, String), [u8; 32]>,
        number: &mut u64,
        gone_game: &AtomicBool,
        player_key: Option<&PlayerKey>,
    ) -> u8 {
        let limits = Limits::DEFAULT;
        let (mut input, mut output) = (Vec::new(), Vec::new());
        let mut view_closed: Option<Instant> = None;
        let mut told_reconnect = false;
        // Le serveur l'a laissé entrer : renvoyé avant, il est refusé ; après, expulsé.
        let mut inside = false;
        // Les poses.
        let lane = endpoint.fast_lane();
        let mut poses = Poses::new(l.table());
        #[cfg(debug_assertions)]
        { poses.trace_player = monitor.player(); }
        // Les voix : du serveur au programme du son, et du micro au serveur.
        let voices = endpoint.voices();
        let mut sound = Sound::new(l.wake());
        // La machine des voix, quand ce serveur en a une à part : elle remplace la connexion de jeu.
        let mut line: Option<macca_network::voice_line::VoiceLine> = None;
        let mut next_tick = Instant::now();
        let mut resumes = monitor.resumes();
        // L'heure de la prochaine mesure de la connexion, si le jeu les regarde.
        let mut watched: Option<Instant> = None;
        'relay: loop {
            let mut work = false;
            // « Reconnexion… » au jeu quand le serveur ne répond plus depuis un
            // moment, ou que la connexion se reprend ; « Reprise » quand il répond de nouveau.
            if monitor.closing().is_none() {
                let in_resume = monitor.in_resume().is_some() || monitor.silence() >= SILENCE;
                if in_resume != told_reconnect {
                    told_reconnect = in_resume;
                    let _ = l.tell(if in_resume { &Step::Reconnect } else { &Step::Resume });
                }
            }
            // Du jeu au serveur.
            loop {
                match l.read(&mut input) {
                    Ok(None) => break,
                    Ok(Some(frames::MESSAGE)) => {
                        work = true;
                        match frame::decode(&input, &limits, Direction::ToServer) {
                            // Un envoi refusé (la file pleine, la connexion fermée) : la couche l'apprendra par la
                            // fermeture.
                            Ok(Message::Entity { payload }) => {
                                poses.forward(payload, |b| lane.send(b).is_ok(), |payload| {
                                    endpoint.send(Target::Server, Message::Entity { payload }).is_ok()
                                });
                            }
                            Ok(m) => {
                                let m = with_proof(m, endpoint, player_key, sound.installed(), &limits);
                                let _ = endpoint.send(Target::Server, m);
                            }
                            Err(e) => {
                                return broken_link(l, endpoint, format!("unreadable message from the game: {e}"));
                            }
                        }
                    }
                    Ok(Some(frames::END)) => {
                        let reason = frames::read_end(&input).unwrap_or_else(|_| macca_resources::transport::EXITING.to_owned());
                        endpoint.close(&reason);
                        return 0;
                    }
                    Ok(Some(frames::VOICE)) => sound.obey(&input),
                    Ok(Some(frames::WATCH)) => match frames::read_watch(&input) {
                        Ok(on) => watched = on.then(Instant::now),
                        Err(e) => return broken_link(l, endpoint, e),
                    },
                    // Le jeu rend une case distante après le `Remove` de son entité.
                    Ok(Some(frames::RELEASE)) => match frames::read_release(&input) {
                        Ok((slot, netid)) => poses.released(slot, netid),
                        Err(e) => return broken_link(l, endpoint, format!("unreadable slot return from the game: {e}")),
                    },
                    Ok(Some(other)) => {
                        return broken_link(l, endpoint, format!("unknown link frame kind {other} from the game"));
                    }
                    Err(e) => return broken_link(l, endpoint, e),
                }
            }
            // Du serveur au jeu : un catalogue (de nouveaux fichiers) passe avant le message qui le suit.
            loop {
                if let Some(c) = endpoint.catalog() {
                    *number += 1;
                    if let Err(e) = send_catalog(l, &c, *number, sent) {
                        if l.has_final_frames() { continue 'relay; }
                        return broken_link(l, endpoint, e);
                    }
                    work = true;
                }
                let Some((_, m)) = endpoint.receive() else { break };
                work = true;
                if let Message::Event { name, payload } = &m
                    && &**name == macca_resources::voice::HOST_EVENT
                {
                    // La même machine, un billet plus neuf : la ligne continue, et le prendra si elle doit se refaire.
                    if let Some(invite) = macca_network::Invite::read(payload)
                        && sound.installed()
                        && !line.as_ref().is_some_and(|l| l.renew(&invite))
                    {
                        line = macca_network::voice_line::VoiceLine::start(invite, monitor.server(), macca_network::Settings::default(), l.wake()).map_err(|e| eprintln!("macca-net : la machine des voix : {e}")).ok();
                    }
                    continue;
                }
                inside |= matches!(m, Message::Welcome { .. });
                // Un `Create` reçoit sa case de la table avant de passer au jeu.
                let m = match m {
                    Message::Entity { payload } => {
                        let Some(payload) = poses.message(&payload) else { continue };
                        Message::Entity { payload }
                    }
                    other => other,
                };
                output.clear();
                let code = frame::encode(&m, &limits, &mut output).is_ok();
                if code && l.write(frames::MESSAGE, &[&output]).is_err() {
                    if l.has_final_frames() { continue 'relay; }
                    endpoint.close("the game closed");
                    return 0;
                }
            }
            while let Some(batch) = line.as_ref().map_or_else(|| voices.receive(), |l| l.receive()) {
                sound.play(batch);
            }
            while let Some(m) = sound.said() {
                match m {
                    FromSound::Frame(frame) => drop(line.as_ref().map_or_else(|| voices.send(&frame), |l| l.send(&frame))),
                    other => drop(l.offer(frames::VOICE, &[&other.to_bytes()])),
                }
            }
            // Les lots du serveur dans les cases distantes, les miennes au battement.
            let r = monitor.resumes();
            if r != resumes {
                resumes = r;
                poses.resume();
            }
            while let Some(batch) = lane.receive() {
                for m in poses.batch(&batch) {
                    if l.write(frames::BODY, &[&m.to_bytes()]).is_err() {
                        if l.has_final_frames() { continue 'relay; }
                        endpoint.close("the game closed");
                        return 0;
                    }
                }
            }
            if let Some(tick) = poses.take_world_tick() {
                l.confirm_world_tick(tick);
                poses.refine_grip(|payload| endpoint.send(Target::Server, Message::Entity { payload }).is_ok());
            }
            let now = Instant::now();
            if now >= next_tick {
                poses.tick(|| (lane.credit(), lane.batch_max()), |batch| lane.send(batch).is_ok());
                next_tick += TICK;
                if next_tick <= now {
                    next_tick = now + TICK;
                }
            }
            if watched.is_some_and(|due| now >= due) {
                let m = monitor.measures();
                let s = frames::NetStats {
                    round_trip_us: u32::try_from(m.rtt.as_micros()).unwrap_or(u32::MAX),
                    sent: m.sent_udp,
                    received: m.received_udp,
                    sent_packets: m.sent_packets,
                    lost_packets: m.lost_packets,
                };
                let _ = l.write(frames::STATS, &[&frames::stats(&s)]);
                watched = Some(now + STATS_EVERY);
            }
            // La connexion fermée : ce qu'elle laisse (l'expulsion comprise, posée juste après) passe d'abord, puis la
            // coupure est dite au jeu.
            if let Some((closing, reason)) = monitor.closing() {
                let view = *view_closed.get_or_insert_with(Instant::now);
                if view.elapsed() >= Duration::from_millis(100) {
                    let kind = kind_closing(closing, &reason);
                    let kind = if inside { kind } else { crate::wait::outside(kind, &reason) };
                    let _ = l.tell(&Step::Cut { kind, reason: reason.clone() });
                    l.finish(&reason);
                    return 0;
                }
            }
            if gone_game.load(Acquire) || !l.alive_game() {
                // END peut avoir été publié juste après la dernière lecture.
                if l.has_final_frames() { continue; }
                endpoint.close("the game closed");
                return 0;
            }
            if !work {
                let until_at_tick = next_tick.saturating_duration_since(Instant::now());
                let delay = if view_closed.is_some() { Duration::from_millis(20) } else { until_at_tick };
                l.wait(delay.min(until_at_tick).max(Duration::from_millis(1)));
            }
        }
    }

    /// La liaison avec le jeu ne tient plus : la connexion au serveur se ferme, et le jeu l'apprend s'il lit encore.
    /// Le message d'arrivée part avec la preuve d'identité du joueur ([`player_identity`]), les autres tels quels. Sans
    /// clé ou sans export de clé, il part sans preuve : le joueur entre avec son identifiant d'IP.
    fn with_proof(m: Message, endpoint: &ClientEndpoint, key: Option<&PlayerKey>, hears: bool, limits: &Limits) -> Message {
        match m {
            Message::Arrival { name, identifiers } => {
                let proof = key.and_then(|k| endpoint.identity_proof(k));
                let mut identifiers = prove(identifiers, proof, limits.max_identifiers - 1);
                identifiers.extend(hears.then(|| macca_network::HEARS.to_owned()));
                Message::Arrival { name, identifiers }
            }
            other => other,
        }
    }

    /// Ce que déclare le jeu, sans rien qui se donne pour une preuve, puis la nôtre.
    fn prove(mut declared: Vec<String>, proof: Option<String>, max: usize) -> Vec<String> {
        declared.retain(|i| !i.starts_with(player_identity::PROOF_FAMILY));
        if let Some(proof) = proof {
            declared.truncate(max.saturating_sub(1));
            declared.push(proof);
        }
        declared
    }

    fn broken_link(l: &mut NetLink, endpoint: &mut ClientEndpoint, reason: String) -> u8 {
        endpoint.close("the link with the game broke");
        let _ = l.tell(&Step::Cut { kind: Kind::Link, reason: reason.clone() });
        l.finish(&reason);
        LINK_OUTPUT
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// Une preuve ne vient jamais du jeu, même d'une sorte que ce programme ne connaît pas, et même quand nous n'en avons pas.
        #[test]
        fn the_game_declares_no_proof() {
            let declared = || ["game:dev", "proof:ed25519:ab:cd", "proof:attestation:abc", "steam:1"].map(String::from).to_vec();
            assert_eq!(prove(declared(), None, 32), ["game:dev", "steam:1"]);
            assert_eq!(prove(declared(), Some("proof:ed25519:la:nôtre".into()), 2), ["game:dev", "proof:ed25519:la:nôtre"]);
        }

        #[test]
        fn each_reason_network_at_its_kind() {
            let cases = [
                ("server key refused: the server key changed: expected aa, the server presented bb", Kind::ContentKey),
                ("version mismatch: the server speaks protocol 2 with frames v1, the player protocol 3", Kind::Version),
                ("the server is full (64 players)", Kind::Full),
                ("the server at 127.0.0.1:30121 did not answer in time", Kind::Unreachable),
                ("cannot connect to 127.0.0.1:30121: invalid remote address", Kind::Unreachable),
                ("connection timed out", Kind::Unreachable),
                ("connection timed out; the server did not come back within 30 s", Kind::Unreachable),
                (SEAT_GONE, Kind::Unreachable),
                ("the server's resource list was refused: signature fausse", Kind::Content),
                ("a file from the server was refused: objet altéré", Kind::Content),
                // Rien n'est refusé : le serveur n'a pas fini, ou ne répond plus.
                ("the files from the server did not progress for 30 s", Kind::Unreachable),
                ("the server is still preparing its files", Kind::Unreachable),
                ("this server does not send resources: connect with your own resources", Kind::Other),
                ("the server is shutting down", Kind::Stop),
                ("unreadable server address 'abc' (expected host:port)", Kind::Address),
                ("quelque chose d'autre", Kind::Other),
            ];
            for (reason, kind) in cases {
                assert_eq!(classify(reason), kind, "{reason}");
            }
            assert_eq!(kind_closing(Some(Closing::Kick), "x"), Kind::Kicked);
            assert_eq!(kind_closing(None, "connection timed out"), Kind::Lost);
            assert_eq!(kind_closing(Some(Closing::Stop), "the server is shutting down"), Kind::Stop);
            assert_eq!(kind_closing(Some(Closing::Resume), "the session cannot be resumed"), Kind::Lost);
        }

        /// « Ses fichiers sont abîmés » ne se dit que de fichiers que ce PC écarte, ou que le serveur n'a pas su donner : jamais quand c'est lui qui refuse.
        #[test]
        fn a_server_that_refuses_never_means_damaged_files() {
            let banned = |reason: &str, expires| macca_resources::bans::Ban { number: 7, identifiers: Vec::new(), name: String::new(), reason: reason.to_owned(), author: String::new(), created: 0, expires };
            for (reason, expires) in [("", 0), ("took the resources from the server", 0), ("a file from the server was refused", 1_800_000_000), ("the server is full, timed out, kicked", 0)] {
                let said = banned(reason, expires).message();
                assert_eq!(classify(&said), Kind::Refused, "{said}");
            }
            let full = macca_resources::transport::full(64);
            for refused in [
                full.as_str(), SEAT_GONE, "no player number left", "this server does not send resources: connect with your own resources", "the server is shutting down",
                "the server is still preparing its files", "protocol error: unexpected handshake options (9)", "version mismatch: the server speaks protocol 2 with frames v1, the player protocol 3",
            ] {
                assert_ne!(classify(refused), Kind::Content, "{refused}");
            }
        }

        /// Un vrai serveur refuse, et le lanceur lit lequel des deux est en avance.
        #[test]
        fn a_refusal_tells_who_is_ahead() {
            for (oldest, ahead) in [(1, false), (900, true)] {
                let announces = macca_network::Announcement { oldest, newest: oldest, features: 0 };
                let key = macca_network::Identity::from_bytes(&[7; 32]).unwrap();
                let s = macca_network::ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &key, Settings { announces, ..Settings::default() }).unwrap();
                let Err(ProbeRefusal::Version(said)) = macca_network::probe(s.address(), s.public_key().pinned(), PROBE_DELAY) else { panic!("{oldest}") };
                assert_eq!((server_is_ahead(&said), classify(&said)), (ahead, Kind::Version), "{said}");
            }
        }

        #[test]
        fn address_reads_host_and_port() {
            assert_eq!(resolve("127.0.0.1:30121").unwrap(), "127.0.0.1:30121".parse().unwrap());
            assert_eq!(resolve("[::1]:30121").unwrap(), "[::1]:30121".parse().unwrap());
            assert!(resolve("127.0.0.1").unwrap_err().starts_with("unreadable"));
            assert!(resolve("127.0.0.1:0").unwrap_err().starts_with("unreadable"));
            assert!(resolve("127.0.0.1:99999").unwrap_err().starts_with("unreadable"));
            // `localhost` : l'adresse IPv4 d'abord.
            assert_eq!(resolve("localhost:30121").unwrap(), "127.0.0.1:30121".parse().unwrap());
        }


        #[test]
        fn read_arguments() {
            let raw = ["--server", "h:1", "--key", "k", "--cache", "r", "--link", "n"].map(String::from);
            let a = parse_arguments(&raw).unwrap();
            let read = (a.server.as_deref(), a.key.as_deref(), a.link.as_deref());
            assert_eq!(read, (Some("h:1"), Some("k"), Some("n")));
            assert!(parse_arguments(&["--server".to_owned()]).is_err());
            assert!(parse_arguments(&["--autre".to_owned(), "x".to_owned()]).is_err());
            let probe = ["--probe", "--server", "h:1", "--key", "k"].map(String::from);
            let a = parse_arguments(&probe).unwrap();
            assert!(a.probe && a.link.is_none());
            // Sans clé, seule la sonde marche : entrer (`run`) refuse ce qui n'en a pas.
            let first = parse_arguments(&["--probe", "--server", "h:1"].map(String::from)).unwrap();
            assert!(first.probe && first.key.is_none());
            let server = |v: Option<&str>| Probing { slots: 64, game_version: v.map(str::to_owned), ..Probing::default() };
            assert_eq!(other_game(&server(Some("dev")), "dev"), None);
            // Le lien reconnaît ce refus à son début : le lanceur relance alors le bon build.
            assert_eq!(macca_link::return_path::BUILD_REFUSAL, macca_resources::game_version::REFUSAL);
            assert_eq!(other_game(&server(None), "dev"), None);
            let why = other_game(&server(Some("9.9")), "dev").unwrap();
            assert!(why.contains("9.9") && classify(&why) == Kind::Version, "{why}");
        }
    }
}
