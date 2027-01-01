//! Le serveur lui-même : la couche des ressources côté serveur, seule dans son programme, sur le fil principal, avec
//! le réseau pour transport (`macca-network`) ; le contenu des joueurs se prépare hors du fil des scripts.

use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};

use macca_resources::Settings;
use macca_resources::client::Snapshot;
use macca_resources::clock::Clock;
use macca_resources::natives::TableNatives;
use macca_resources::rights::Rights;
use macca_resources::scriptings::{Catalog, Configuration, Order, is_true};
use macca_resources::server::{self, Setup, Server};
use macca_resources::output::{Level, Output, without_colors};
use macca_resources::transport::Transport;
use macca_content::{CONVAR_LIGHTEN, Shipping, SendSettings};
use macca_network::{ServerEndpoint, Congestion, ServerContent, Identity, Settings as NetworkSettings};
use macca_sync::FastLane;

use crate::secrets::Secrets;
use crate::{Arguments, SETTINGS_OUTPUT, stop, console, dev, directory, journal, metronome, panel, sync, texts, voice, web};

/// La convar du mode développeur (`set server_devMode 1`, ou `+set server_devMode 1` au lancement).
pub const CONVAR_DEV: &str = "server_devMode";

/// La version du jeu sur laquelle le serveur joue : le lanceur des joueurs démarre celle-là.
pub const CONVAR_GAME_VERSION: &str = "server_gameVersion";

/// Le port UDP du serveur par défaut : celui que le lanceur suppose quand une adresse n'en dit pas (`macca_listing::DEFAULT_PORT`).
pub const DEFAULT_PORT: u16 = 30121;

/// La valeur d'une convar (la dernière posée l'emporte), sans tenir compte de la casse du nom.
pub(crate) fn convar<'a>(convars: &'a [(String, String, bool)], name: &str) -> Option<&'a str> {
    convars.iter().rev().find(|(n, _, _)| n.eq_ignore_ascii_case(name)).map(|(_, v, _)| v.trim())
}

/// Lit une convar numérique ; une valeur illisible est une erreur de réglage.
pub(crate) fn count<T: std::str::FromStr>(convars: &[(String, String, bool)], name: &str) -> Result<Option<T>, String> {
    match convar(convars, name) {
        None => Ok(None),
        Some(v) => v.parse().map(Some).map_err(|_| texts::tf("invalid_convar", &[&name, &v])),
    }
}

fn game_version(convars: &[(String, String, bool)]) -> Result<String, String> {
    match convar(convars, CONVAR_GAME_VERSION).filter(|v| !v.is_empty()) {
        None => Ok(macca_resources::game_version::FIRST.to_owned()),
        Some(v) if macca_resources::game_version::valid(v) => Ok(v.to_owned()),
        Some(v) => Err(texts::tf("invalid_convar", &[&CONVAR_GAME_VERSION, &v])),
    }
}

/// L'entrée d'un serveur, et celle de la machine des voix : les tentatives de connexion d'une même IP (0 : sans limite).
pub(crate) fn read_attempts(convars: &[(String, String, bool)], r: &mut NetworkSettings) -> Result<(), String> {
    if let Some(n) = count::<u32>(convars, "network_attemptsBurst")? {
        r.attempts_burst = n;
    }
    if let Some(n) = count::<u32>(convars, "network_attemptsPerMinute")? {
        r.attempts_per_minute = n;
    }
    Ok(())
}

/// L'adresse d'écoute et les réglages du réseau, depuis les convars `network_*`. `network_bindAddress` vaut `127.0.0.1`
/// par défaut : `0.0.0.0` ouvre le serveur aux autres PC (il faut alors une règle du pare-feu, et derrière une box une
/// redirection du port). `network_resumeSeconds` : 3 600 au plus ; 0 fait d'une coupure un départ. `network_loadingSeconds` : une minute au moins ; 0, jamais.
fn network_settings(convars: &[(String, String, bool)]) -> Result<(SocketAddr, NetworkSettings), String> {
    let link = convar(convars, "network_bindAddress").unwrap_or("127.0.0.1");
    let link: IpAddr = link.parse().map_err(|_| texts::tf("invalid_convar", &[&"network_bindAddress", &link]))?;
    let port = count::<u16>(convars, "network_port")?.unwrap_or(DEFAULT_PORT);
    let mut r = NetworkSettings { game_version: game_version(convars)?, ..NetworkSettings::default() };
    if let Some(n) = count::<usize>(convars, "network_maxPlayers")? {
        r.max_players = n.max(1);
    }
    if let Some(n) = count::<usize>(convars, "network_maxWaiting")? {
        r.max_waiting = n;
    }
    if let Some(n) = count::<u32>(convars, "network_playerBytesPerSecond")? {
        r.bytes_per_second = n;
    }
    read_attempts(convars, &mut r)?;
    if let Some(n) = count::<u32>(convars, "network_playerFileBytesPerSecond")? {
        r.files_per_second = n;
    }
    if let Some(n) = count::<u32>(convars, "network_fileBytesPerSecond")? {
        r.files_total_per_second = n;
    }
    r.downloads = convar(convars, "web_content").is_none_or(is_true);
    // L'arrivée d'un joueur porte tous les états, les réglages et son personnage.
    r.arrival_bytes = state_bytes(convars)?.saturating_add(16 << 20);
    if let Some(n) = count::<u64>(convars, "network_resumeSeconds")? {
        r.resume_delay = std::time::Duration::from_secs(n.min(3600));
    }
    if let Some(n) = count::<u64>(convars, "network_loadingSeconds")? {
        r.loading_delay = std::time::Duration::from_secs(if n == 0 { 0 } else { n.clamp(60, 86_400) });
    }
    if let Some(n) = count::<usize>(convars, "network_datagramBufferBytes")? {
        if !macca_network::SERVER_DATAGRAM_RANGE.contains(&n) {
            return Err(texts::tf("invalid_convar", &[&"network_datagramBufferBytes", &n.to_string()]));
        }
        r.server_datagram_bytes = n;
    }
    match convar(convars, "network_congestionControl").map(str::to_lowercase).as_deref() {
        None | Some("cubic") => r.congestion = Congestion::Cubic,
        Some("bbr") => r.congestion = Congestion::Bbr,
        Some(other) => return Err(texts::tf("invalid_convar", &[&"network_congestionControl", &other])),
    }
    Ok((SocketAddr::new(link, port), r))
}

/// La clé d'identité du serveur (`data\keys\server.key`, créée si elle manque), le contenu des joueurs préparé dans
/// `data\cache\send` et signé par elle, et le bout serveur du réseau qui le leur remet ; et les actes de cette clé.
fn open_network(
    data: &std::path::Path,
    convars: &[(String, String, bool)],
    catalog: Arc<Catalog>,
) -> Result<(ServerEndpoint, Arc<ServerContent>, Vec<String>), String> {
    let (address, settings) = network_settings(convars)?;
    let path = key_file(data);
    let key = macca_content::server_key(&path).map_err(|e| texts::tf("key_failed", &[&path.display(), &e]))?;
    let identity = Identity::read(&path).map_err(|e| texts::tf("key_failed", &[&path.display(), &e]))?;
    let succession = crate::keys::succession(data, &key, address.ip().is_loopback());
    let settings = NetworkSettings { succession: succession.clone(), ..settings };
    let lighten = convar(convars, CONVAR_LIGHTEN).is_some_and(is_true);
    let mut send = SendSettings { lighten, mirrors: mirrors(convars)?, ..SendSettings::default() };
    if let Some(n) = count::<u32>(convars, "web_contentWarnPercent")? {
        send.warn_percent = n;
    }
    macca_content::rename_old_folder(&data.join("cache").join("envoi"), &data.join("cache").join("send"));
    let shipping = Shipping::new(key, &data.join("cache").join("send"), send);
    let impossible = |e: String| texts::tf("network_failed", &[&address, &e]);
    let content = ServerContent::launch(Arc::new(shipping), catalog).map_err(impossible)?;
    let endpoint = ServerEndpoint::listen_with(address, &identity, settings, Some(content.clone())).map_err(impossible)?;
    Ok((endpoint, content, succession))
}

/// `web_contentMirrors` : les adresses où les joueurs trouvent aussi les fichiers, séparées par des espaces, dans l'ordre où les demander.
fn mirrors(convars: &[(String, String, bool)]) -> Result<Vec<String>, String> {
    const NAME: &str = "web_contentMirrors";
    let all: Vec<String> = convar(convars, NAME).unwrap_or_default().split_whitespace().map(|m| m.trim_end_matches('/').to_owned()).collect();
    let wrong = if all.len() > macca_content::MAX_MIRRORS { Some(all.join(" ")) } else { all.iter().find(|m| !macca_content::valid_mirror(m)).cloned() };
    wrong.map_or(Ok(all), |w| Err(texts::tf("invalid_convar", &[&NAME, &w])))
}

/// Le texte de configuration du lancement : les `+set` et `+exec` de la ligne de commande dans leur ordre ; sans
/// `+exec`, `server.cfg` est lu après eux.
fn launch_text(arguments: &Arguments) -> String {
    let mut text = String::new();
    for line in &arguments.lines {
        text.push_str(line);
        text.push('\n');
    }
    if arguments.input.is_none() {
        text.push_str("exec server.cfg\n");
    }
    text
}

/// Ses fichiers, tels que le serveur les lira, sans parcourir ses ressources.
fn read_configuration(data: &Path, arguments: &Arguments) -> Configuration {
    let folder = Catalog { scriptings: data.to_path_buf(), ..Catalog::default() };
    Configuration::interpreter(&launch_text(arguments), &folder)
}

pub(crate) fn read_convars(data: &Path, arguments: &Arguments) -> Vec<(String, String, bool)> {
    read_configuration(data, arguments).convars()
}

/// La liste de droits qu'aura le serveur à son démarrage.
pub(crate) fn read_rights(data: &Path, arguments: &Arguments) -> Rights {
    let mut rights = Rights::default();
    for order in read_configuration(data, arguments).orders {
        if let Order::Right(directive) = order {
            // La liste est pleine : le serveur refusera la même ligne.
            let _ = rights.apply(&directive);
        }
    }
    rights
}

pub(crate) fn is_on(convars: &[(String, String, bool)], name: &str) -> bool {
    convar(convars, name).is_some_and(is_true)
}

/// Un réglage allumé d'office, que l'exploitant a éteint.
pub(crate) fn is_off(convars: &[(String, String, bool)], name: &str) -> bool {
    convar(convars, name).is_some_and(|v| !is_true(v))
}

/// Les bannissements décidés par un admin ou un script (`kick`, `ban`, `unban`, `bans`).
pub(crate) fn bans_file(data: &Path) -> PathBuf {
    data.join("bans.json")
}

/// L'adresse d'écoute ; une illisible est dite par le serveur, qui ne démarre pas.
pub(crate) fn bind_address(convars: &[(String, String, bool)]) -> IpAddr {
    convar(convars, "network_bindAddress").and_then(|a| a.parse().ok()).unwrap_or(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST))
}

pub(crate) fn key_file(data: &Path) -> PathBuf {
    data.join("keys").join("server.key")
}

/// Le repère de ce serveur pour le lanceur de ce PC (« Connexion localhost », `launcher\src\servers.rs`), dans
/// `%LOCALAPPDATA%\macca\local-servers\<port>.json` : écrit une fois le réseau à l'écoute, effacé à l'arrêt propre ;
/// après un plantage, le lanceur le retire en voyant que son processus ne vit plus.
pub struct MarkerLocal(PathBuf);

impl Drop for MarkerLocal {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Le dossier des repères, celui de Macca chez le joueur : `%LOCALAPPDATA%\macca\local-servers`.
fn markers_folder() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("macca").join("local-servers"))
}

/// Le nom que l'exploitant donne à son serveur (`config_sv.cfg`), montré par le lanceur.
pub(crate) const NAME_CONVAR: &str = "server_name";

/// Le nom du serveur dans son repère : `server_name` s'il est donné (64 caractères au plus, sans caractère de
/// contrôle), sinon celui de son dossier (qui porte `data` et `server`), sinon celui de `data`.
pub(crate) fn server_name(data: &Path, convars: &[(String, String, bool)]) -> String {
    if let Some(name) = convar(convars, NAME_CONVAR).map(str::trim).filter(|n| !n.is_empty()) {
        return name.chars().filter(|c| !c.is_control()).take(64).collect();
    }
    let folder = if data.file_name().is_some_and(|n| n.eq_ignore_ascii_case("data")) { data.parent().unwrap_or(data) } else { data };
    folder.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// La clé du serveur (`data\keys\server.key`), créée si elle
/// manque, et sa clé publique (64 chiffres hexadécimaux), celle que les joueurs épinglent.
fn server_public_key(data: &Path) -> Result<String, String> {
    let path = key_file(data);
    macca_content::server_key(&path)
        .and_then(|_| Identity::read(&path))
        .map(|identity| identity.public_key().to_string())
        .map_err(|e| texts::tf("key_failed", &[&path.display(), &e]))
}

/// `--key` : la clé publique du serveur, seule sur sa ligne de la sortie ; rien d'autre ne démarre (ni journal, ni
/// réseau). Pour un lien complet, `macca://hôte:port/<clé>`, qui n'accepte que ce serveur-là.
pub fn write_key(arguments: &Arguments) -> ExitCode {
    let result = arguments.data_folder().and_then(|data| server_public_key(&data));
    match result {
        Ok(key) => {
            println!("{key}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(SETTINGS_OUTPUT)
        }
    }
}

/// Le texte du repère, en JSON (les champs que lit le lanceur, `servers::parse_marker`).
fn text_marker(address: SocketAddr, key: &str, name: &str, pid: u32) -> String {
    let mut json_name = String::with_capacity(name.len());
    for c in name.chars() {
        match c {
            '"' => json_name.push_str("\\\""),
            '\\' => json_name.push_str("\\\\"),
            c if c.is_control() => json_name.push_str(&format!("\\u{:04x}", c as u32)),
            c => json_name.push(c),
        }
    }
    format!(
        "{{\n  \"port\": {},\n  \"key\": \"{key}\",\n  \"name\": \"{json_name}\",\n  \"pid\": {pid},\n  \"address\": \"{address}\"\n}}\n",
        address.port()
    )
}

/// Écrit le repère dans `folder`, d'abord à côté puis renommé : le lanceur ne lit jamais un repère à moitié écrit.
fn write_marker(folder: &Path, address: SocketAddr, key: &str, name: &str) -> Result<MarkerLocal, String> {
    std::fs::create_dir_all(folder).map_err(|e| format!("{} : {e}", folder.display()))?;
    let path = folder.join(format!("{}.json", address.port()));
    let temporary = folder.join(format!("{}.json.tmp", address.port()));
    std::fs::write(&temporary, text_marker(address, key, name, std::process::id()))
        .map_err(|e| format!("{} : {e}", temporary.display()))?;
    std::fs::rename(&temporary, &path).map_err(|e| {
        let _ = std::fs::remove_file(&temporary);
        format!("{} : {e}", path.display())
    })?;
    Ok(MarkerLocal(path))
}

/// Les chiffres de ce serveur en ce moment, pour `/metrics` et pour sa console web.
fn numbers(
    convars: &[(String, String, bool)], endpoint: &ServerEndpoint, snapshot: &Arc<Mutex<Snapshot>>, databases: &Arc<macca_database::Databases>,
) -> impl Fn() -> web::Numbers + Send + Sync + use<> {
    let (monitor, snapshot, databases) = (endpoint.monitor(), snapshot.clone(), databases.clone());
    let (max_players, game_version) = (max_players(convars), game_version_or_first(convars));
    move || {
        let (resources, players, load) = snapshot.lock().map(|s| (s.lines.clone(), s.players.len(), s.load.read())).unwrap_or_default();
        web::Numbers {
            version: env!("CARGO_PKG_VERSION").to_owned(),
            game_version: game_version.clone(),
            players,
            waiting: monitor.waiting(),
            max_players,
            resources,
            load,
            database: databases.activity(),
            traffic: monitor.traffic(),
            voices: monitor.voices(),
            round_trips: monitor.measures().iter().filter(|m| m.in_resume.is_none()).map(|m| (m.player, m.rtt)).collect(),
            process: web::read_process(),
        }
    }
}

/// Les points d'accès publics (`/info.json`, `/players.json`, `/dynamic.json`), sur le même port en TCP ; sans eux
/// (port pris, `web_enabled 0`), le jeu fonctionne de même. Rend vrai s'ils sont ouverts.
fn open_web(
    data: &Path,
    convars: &[(String, String, bool)],
    endpoint: &ServerEndpoint,
    snapshot: &Arc<Mutex<Snapshot>>,
    content: &Arc<ServerContent>,
    secrets: &Secrets,
    databases: &Arc<macca_database::Databases>,
) -> bool {
    if is_off(convars, "web_enabled") {
        return false;
    }
    let settings = web::WebSettings {
        show_identifiers: convar(convars, "web_showIdentifiers").is_some_and(is_true),
        show_addresses: convar(convars, "web_showAddresses").is_some_and(is_true),
    };
    let (max_players, game_version) = (max_players(convars), game_version_or_first(convars));
    let address = endpoint.address();
    let metrics = metrics_key(secrets).map(|key| {
        tracing::info!("{}", texts::tf("metrics_open", &[&address]));
        web::Metrics::new(key, numbers(convars, endpoint, snapshot, databases))
    });
    let (name, monitor, snapshot) = (server_name(data, convars), endpoint.monitor(), snapshot.clone());
    let source = Arc::new(move || {
        let (resources, players) = snapshot.lock().map(|s| (running(&s), s.players.clone())).unwrap_or_default();
        let measures = monitor.measures();
        let players = players
            .into_iter()
            .map(|p| {
                let m = measures.iter().find(|m| m.player == p.id);
                web::PublicPlayer {
                    id: p.id,
                    name: p.name,
                    ping_ms: m.map_or(0, |m| m.rtt.as_millis().min(u128::from(u32::MAX)) as u32),
                    identifiers: p.identifiers,
                    address: m.and_then(|m| m.address),
                }
            })
            .collect();
        web::Public {
            name: name.clone(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            protocol: u32::from(macca_network::PROTOCOL),
            game_version: game_version.clone(),
            max_players,
            waiting: monitor.waiting(),
            resources,
            players,
        }
    });
    // Ce qui se télécharge avant d'entrer ; sans lui, tout passe par la connexion du jeu.
    let content = convar(convars, "web_content").is_none_or(is_true).then(|| web::Content::new(content.clone(), endpoint.files_budget(), convar(convars, "web_contentMirrors").is_some_and(|m| !m.trim().is_empty())));
    let open = std::net::TcpListener::bind(address).and_then(|l| web::serve(l, settings, source, content, metrics));
    match &open {
        Ok(()) => tracing::info!("{}", texts::tf("web_listening", &[&address])),
        Err(e) => tracing::warn!("{}", texts::tf("web_failed", &[&address, e])),
    }
    open.is_ok()
}

/// Ce que les envois étalés prennent ensemble vers un joueur : la moitié de son budget, le reste du jeu garde l'autre.
fn latent_per_second(convars: &[(String, String, bool)]) -> f64 {
    match count::<u32>(convars, "network_playerBytesPerSecond").ok().flatten() {
        Some(0) => f64::INFINITY,
        budget => f64::from(budget.unwrap_or(NetworkSettings::default().bytes_per_second)) / 2.0,
    }
}

/// Ce qu'un joueur peut envoyer d'événements, et quand celui qui dépasse sans répit s'en va (0 : jamais, le défaut). Un débit à 0 : sans limite.
fn event_limits(convars: &[(String, String, bool)], r: &mut Settings) -> Result<(), String> {
    const BOUNDLESS: f64 = 1.0e12;
    for (name, place) in [
        ("scripting_playerEventsPerSecond", &mut r.events_per_second),
        ("scripting_playerEventsBurst", &mut r.events_burst),
        ("scripting_playerEventBytesPerSecond", &mut r.bytes_per_second),
        ("scripting_playerEventBytesBurst", &mut r.bytes_burst),
    ] {
        if let Some(n) = count::<u32>(convars, name)? {
            *place = if n == 0 { BOUNDLESS } else { f64::from(n) };
        }
    }
    if let Some(n) = count::<u32>(convars, "scripting_floodKickSeconds")? {
        r.flood_kick = std::time::Duration::from_secs(n.into());
    }
    if let Some(n) = count::<usize>(convars, "scripting_playerStateBytes")? {
        r.player_state_max = if n == 0 { usize::MAX } else { n };
    }
    r.state_max = state_bytes(convars)?;
    Ok(())
}

/// Ce que pèsent tous les états du serveur, au plus ; 0 : sans limite.
fn state_bytes(convars: &[(String, String, bool)]) -> Result<usize, String> {
    Ok(match count::<usize>(convars, "scripting_stateBytes")? {
        Some(0) => usize::MAX,
        Some(n) => n,
        None => Settings::default().state_max,
    })
}

/// La clé de la page de mesures, si l'exploitant en a mis une. Trop courte, elle se devine : la page reste fermée, et la console le dit.
fn metrics_key(secrets: &Secrets) -> Option<&str> {
    let key = secrets.value(web::KEY)?;
    let long = key.chars().count() >= web::KEY_MIN;
    if !long {
        tracing::warn!("{}", texts::tf("metrics_key_short", &[&web::KEY_MIN]));
    }
    long.then_some(key)
}

fn max_players(convars: &[(String, String, bool)]) -> usize {
    count::<usize>(convars, "network_maxPlayers").ok().flatten().unwrap_or(NetworkSettings::default().max_players).max(1)
}

/// Le temps donné au jeu de celui qui attendait dans son lanceur, une fois son tour venu.
fn arrival(convars: &[(String, String, bool)]) -> std::time::Duration {
    let seconds = count::<u64>(convars, "network_arrivalSeconds").ok().flatten();
    seconds.map_or(macca_resources::Settings::default().arrival, |n| std::time::Duration::from_secs(n.clamp(5, 3600)))
}

fn game_version_or_first(convars: &[(String, String, bool)]) -> String {
    game_version(convars).unwrap_or_else(|_| macca_resources::game_version::FIRST.to_owned())
}

/// Toutes les ressources du dossier, et ce qu'elles sont quand elles ne tournent pas : `failed`, leur manifeste ne se lit pas.
fn known(catalog: &Catalog) -> Vec<(String, &'static str)> {
    catalog.manifests.keys().map(|n| (n.clone(), "stopped")).chain(catalog.errors.keys().map(|n| (n.clone(), "failed"))).collect()
}

/// Les ressources en marche, chacune une fois.
fn running(s: &Snapshot) -> Vec<String> {
    let mut resources: Vec<String> = s.lines.iter().map(|l| l.resource.clone()).collect();
    resources.sort();
    resources.dedup();
    resources
}

/// L'annonce à l'annuaire, si `server_directory` en donne un. Une erreur de réglage se dit, et le serveur marche sans.
fn announce(data: &Path, convars: &[(String, String, bool)], address: SocketAddr, succession: Vec<String>, snapshot: &Arc<Mutex<Snapshot>>) -> Option<directory::Announcer> {
    let fixed = macca_listing::Announcement {
        name: server_name(data, convars),
        port: address.port(),
        slots: u32::try_from(max_players(convars)).unwrap_or(u32::MAX),
        game: game_version_or_first(convars),
        succession,
        ..macca_listing::Announcement::default()
    };
    let path = key_file(data);
    let ready = directory::Directory::read(convars, fixed).and_then(|d| {
        let Some(d) = d else { return Ok(None) };
        // Il n'écoute que ce PC : personne ne viendrait. Un annuaire de ce PC, lui, est un essai.
        if address.ip().is_loopback() && !d.is_here() {
            return Err(texts::t("directory_local"));
        }
        let key = macca_content::server_key(&path).map_err(|e| texts::tf("key_failed", &[&path.display(), &e]))?;
        Ok(Some((d, key)))
    });
    let (directory, key) = ready.unwrap_or_else(|e| {
        tracing::warn!("{e}");
        None
    })?;
    let snapshot = snapshot.clone();
    Some(directory.announce(key, Arc::new(move || snapshot.lock().map_or((0, 0), |s| (s.players.len() as u32, running(&s).len() as u32)))))
}

pub fn launch(arguments: &Arguments) -> ExitCode {
    let data = match arguments.data_folder() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(SETTINGS_OUTPUT);
        }
    };
    let (secrets, created_secrets) = match Secrets::read(&data) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(SETTINGS_OUTPUT);
        }
    };
    let ignored = crate::secrets::keep_out_of_git(&data);
    let journal = match journal::installer(&data.join("logs"), secrets.to_hide()) {
        Ok(j) => j,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(SETTINGS_OUTPUT);
        }
    };
    tracing::info!("{}", texts::tf("startup", &[&env!("CARGO_PKG_VERSION"), &data.display()]));
    if created_secrets {
        tracing::info!("{}", texts::t("secrets_created"));
    } else {
        tracing::info!("{}", texts::tf("secrets_read", &[&secrets.count()]));
    }
    if let Some(note) = &secrets.note {
        tracing::warn!("{note}");
    }
    if ignored {
        tracing::info!("{}", texts::t("gitignore_created"));
    }

    // Le catalogue des ressources et la configuration, comme dans le jeu.
    let catalog = Arc::new(Catalog::read(&data));
    let configuration = Configuration::interpreter(&launch_text(arguments), &catalog);
    // Un secret ne doit jamais être une convar : les scripts le liraient.
    let convars = configuration.convars();
    let secret = |name: &str| secrets.contains(name) || crate::secrets::NAMES.iter().any(|n| n.eq_ignore_ascii_case(name));
    if let Some((name, _, _)) = convars.iter().find(|(name, _, _)| secret(name)) {
        tracing::error!("{}", texts::tf("secret_in_convar", &[name]));
        return ExitCode::from(SETTINGS_OUTPUT);
    }
    let mode_dev = convars.iter().rev().find(|(name, _, _)| name.eq_ignore_ascii_case(CONVAR_DEV)).is_some_and(|(_, v, _)| is_true(v));
    // Les listes de modèles de la version du jeu du serveur, avant toute ressource ; un réglage illisible est dit par `open_network`.
    if let Ok(version) = game_version(&convars)
        && let Some(used) = macca_resources::models::choose(&version)
    {
        tracing::warn!("{}", texts::tf("game_lists_missing", &[&version, &used]));
    }
    // Les réglages de la synchronisation des entités.
    let mut sync_settings = match sync::settings(&convars) {
        Ok(r) => r,
        Err(e) => {
            tracing::error!("{e}");
            return ExitCode::from(SETTINGS_OUTPUT);
        }
    };
    let robot_settings = match crate::robot::settings(&convars) {
        Ok(r) => r,
        Err(e) => {
            tracing::error!("{e}");
            return ExitCode::from(SETTINGS_OUTPUT);
        }
    };
    sync_settings.mirror = robot_settings.as_ref().map_or(&[], crate::robot::RobotSettings::mirrors);
    sync_settings.mirror_population = robot_settings.as_ref().is_some_and(|r| r.population);

    let output = Output::new(|level, text| {
        let text = without_colors(text);
        match level {
            Level::Line => tracing::info!("{text}"),
            Level::Alert => tracing::warn!("{text}"),
        }
    });
    for r in &catalog.notes {
        output.alert(r);
    }
    let mut settings = Settings {
        // Le serveur n'appelle aucune native : pas de table à lire.
        natives: None,
        server: true,
        kvp: Some(data.join("kvp")),
        profiles: Some(data.join("profiles")),
        measured: secrets.value(web::KEY).is_some_and(|k| k.chars().count() >= web::KEY_MIN),
        bans: Some(bans_file(&data)),
        // La console web raconte ce qui arrive aux joueurs ; sans elle, personne ne le lirait.
        visits: arguments.panel.is_some(),
        max_players: max_players(&convars),
        arrival: arrival(&convars),
        latent_per_second: latent_per_second(&convars),
        // Les joueurs n'ont que les droits que permissions.cfg leur donne (en solo, dans le jeu, le joueur a tout).
        all_rights: false,
        version: env!("CARGO_PKG_VERSION"),
        ..Settings::for_data(&data)
    };
    if let Err(e) = event_limits(&convars, &mut settings) {
        tracing::error!("{e}");
        return ExitCode::from(SETTINGS_OUTPUT);
    }

    // Le transport : le réseau. Il réveille le fil du serveur à chaque arrivée, et remet aux joueurs le code des
    // ressources.
    let (mut endpoint, content, succession) = match open_network(&data, &convars, catalog.clone()) {
        Ok(b) => b,
        Err(e) => {
            tracing::error!("{e}");
            return ExitCode::from(SETTINGS_OUTPUT);
        }
    };
    tracing::info!("{}", texts::tf("network_listening", &[&endpoint.address(), &endpoint.public_key()]));
    if convar(&convars, "network_port").is_none() {
        tracing::warn!("{}", texts::tf("port_default", &[&DEFAULT_PORT]));
    }
    // « Connexion localhost » : le repère de ce serveur pour le lanceur de ce PC, effacé à l'arrêt propre.
    let marker = markers_folder().and_then(|d| {
        write_marker(&d, endpoint.address(), &endpoint.public_key().to_string(), &server_name(&data, &convars))
            .map_err(|e| tracing::warn!("{}", texts::tf("marker_failed", &[&e])))
            .ok()
    });
    // La liste signée des versions, dans un fil à part : une version retirée refuse les nouveaux joueurs.
    crate::versions::watch(endpoint.monitor(), game_version(&convars).unwrap_or_else(|_| macca_resources::game_version::FIRST.to_owned()));
    let monitor = endpoint.monitor();
    let (send_inputs, inputs) = channel();
    let in_flight = Arc::new(AtomicBool::new(false));
    endpoint.at_wake(server::wake(send_inputs.clone(), in_flight.clone()));
    let snapshot = Arc::new(Mutex::new(Snapshot::default()));

    stop::installer(Some(send_inputs.clone()));
    let players: console::Players = Arc::new(move || {
        monitor
            .measures()
            .into_iter()
            .map(|m| {
                let address = m.address.map(|a| a.to_string()).unwrap_or_default();
                let rtt = format!("{:.1}", m.rtt.as_secs_f64() * 1000.0);
                let mut line = texts::tf("status_line", &[&m.player, &address, &rtt]);
                // Son identifiant Macca vérifié, ou son absence (un ancien client, une preuve refusée).
                match &m.identity {
                    Some(id) => line.push_str(&texts::tf("status_identity", &[id])),
                    None => line.push_str(&texts::t("status_no_identity")),
                }
                // Le code des ressources remis à ce joueur, s'il les prend au serveur.
                if m.manifests > 0 {
                    let kib = m.objects_bytes.div_ceil(1024);
                    line.push_str(&texts::tf("status_content", &[&m.content, &m.objects, &kib, &m.refuses_objects]));
                }
                // Sa connexion perdue (sa session l'attend), ses reprises.
                if let Some(from) = m.in_resume {
                    line.push_str(&texts::tf("status_resume", &[&from.as_secs()]));
                }
                if m.resumes > 0 {
                    line.push_str(&texts::tf("status_resumes", &[&m.resumes]));
                }
                line
            })
            .collect()
    });
    // Les bases de données, avant les ressources : elles peuvent demander dès leur démarrage.
    let databases = match open_databases(&data, &convars, &secrets, server::wake(send_inputs.clone(), in_flight.clone())) {
        Ok(d) => Arc::new(d),
        Err(e) => {
            tracing::error!("{e}");
            return ExitCode::from(SETTINGS_OUTPUT);
        }
    };
    let tested = databases.clone();
    let database: console::Test = Arc::new(move || test_database(&tested));
    content.follow_creations(macca_content::Creations::of(&data));
    let signed = content.clone();
    let creations: console::Asked = Arc::new(move |words| signed.creations(words));
    let console = Arc::new(console::Console { inputs: send_inputs.clone(), snapshot: snapshot.clone(), players, database, creations, output: output.clone() });
    console::launch(console.clone());
    let web = open_web(&data, &convars, &endpoint, &snapshot, &content, &secrets, &databases);
    let entered = endpoint.monitor();
    let firewall = crate::firewall::Closed::watch(endpoint.address(), web, move || entered.measures().iter().filter_map(|m| m.address).collect());
    // La console web, chez le surveillant.
    let catalogued = Arc::new(Mutex::new(known(&catalog)));
    let mut voice = None;
    if let Some(tubes) = &arguments.panel {
        let (list, numbers, monitor) = (catalogued.clone(), numbers(&convars, &endpoint, &snapshot, &databases), endpoint.monitor());
        let waiting = Box::new(move || monitor.waiting());
        let shown = panel::Shown { name: server_name(&data, &convars), slots: max_players(&convars), port: endpoint.address().port(), firewall, waiting, numbers: Box::new(numbers), known: Box::new(move || list.lock().map(|l| l.clone()).unwrap_or_default()) };
        voice = panel::attach(tubes, shown, console);
    }
    let address = endpoint.address();
    if mode_dev {
        tracing::info!("{}", texts::t("dev_active"));
        dev::watch(data.clone(), snapshot.clone(), send_inputs.clone());
    }

    // La voie rapide, prise avant que `endpoint` parte dans le serveur.
    let fast_lane: Option<Arc<dyn FastLane>> = Some(endpoint.fast_lane());
    let voices = endpoint.voices();
    let server = Server::new(Setup {
        settings,
        clock: Clock::real(),
        output: output.clone(),
        catalog,
        natives: Arc::new(TableNatives::empty()),
        transport: Box::new(endpoint),
        snapshot: snapshot.clone(),
    });
    // Le fil des scripts réveillé à l'heure de chaque battement, pas au pas de l'horloge du système.
    metronome::attach(&server, send_inputs.clone(), &convars);
    // Les requêtes HTTP des ressources, avant elles ; leurs réponses réveillent le fil des scripts comme un message de joueur.
    let local = convar(&convars, "http_localAddresses").is_none_or(is_true);
    match crate::http::Requests::new(server::wake(send_inputs.clone(), in_flight.clone()), local) {
        Ok(http) => server.attach_http(std::rc::Rc::new(http)),
        Err(e) => tracing::warn!("http : {e}"),
    }
    server.attach_database(std::rc::Rc::new(DatabaseLink(databases.clone())));
    server.apply(&configuration);
    // Avant toute arrivée de joueur, et après `scripting_serverTickRate`, dont elle prend la grille.
    let whereabouts = sync::attach(&server, sync_settings, fast_lane, robot_settings);
    let relay = voice::launch(&convars, &secrets, server_name(&data, &convars), voices, whereabouts);
    if let Some(r) = &relay {
        server.attach_voice(voice::link(r));
    }
    // Les ressources de server.cfg ont démarré : leur contenu se prépare pour les joueurs, puis le cache se range.
    content.finished_startup();
    // Le premier relevé, pour dire ce qui a démarré.
    server.tick();
    let started = snapshot.lock().map(|r| r.lines.len()).unwrap_or(0);
    tracing::info!("{}", texts::tf("ready", &[&started]));
    let announcer = announce(&data, &convars, address, succession, &snapshot);
    drop(send_inputs);

    // `refresh` : le catalogue relu sert aussi aux préparations suivantes du contenu.
    let for_content = content.clone();
    server::run(&server, &inputs, &in_flight, move |catalog| {
        if let Ok(mut all) = catalogued.lock() {
            *all = known(&catalog);
        }
        for_content.change_catalog(catalog);
    });
    if let Some(r) = relay {
        r.stop();
    }
    voice.into_iter().for_each(panel::Voice::last_words);
    // Le serveur sort de la liste aussitôt, pendant que la base finit d'écrire.
    let goodbye = announcer.map(directory::Announcer::leave);
    // Ce que les ressources ont demandé en s'arrêtant s'écrit d'abord.
    let left = databases.close(DATABASE_PATIENCE);
    if let Some(wait) = goodbye {
        wait();
    }
    if left > 0 {
        tracing::error!("{}", texts::tf("database_left", &[&left]));
    }
    tracing::info!("{}", texts::t("stopped"));
    // Le repère part avant la main rendue au système (la fermeture de la console n'attend que la fin de l'arrêt), et
    // pendant que le port est encore tenu : un serveur relancé sur ce port ne voit jamais le sien effacé.
    drop(marker);
    let _ = journal;
    stop::finished();
    ExitCode::SUCCESS
}

/// L'attente des dernières écritures à l'arrêt : Windows tue une console fermée après cinq secondes.
const DATABASE_PATIENCE: std::time::Duration = std::time::Duration::from_secs(4);
/// Les connexions gardées ouvertes vers la base de l'exploitant (`database_connections`).
const DATABASE_CONNECTIONS: usize = 4;

/// Le même tuyau pour les scripts et pour la console.
struct DatabaseLink(Arc<macca_database::Databases>);

impl macca_resources::database::Database for DatabaseLink {
    fn send(&self, id: u64, demand: macca_resources::database::Demand) -> Result<(), String> {
        self.0.send(id, demand)
    }

    fn answers(&self) -> Vec<(u64, Result<macca_resources::database::Answer, String>)> {
        self.0.answers()
    }
}

/// `Sqlite` marche toujours ; `Database` seulement si `secrets.cfg` donne son adresse (`database_url`).
fn open_databases(
    data: &Path, convars: &[(String, String, bool)], secrets: &Secrets, wake: macca_resources::transport::Wake,
) -> Result<macca_database::Databases, String> {
    let address = match secrets.value("database_url") {
        None => None,
        Some(url) => Some(macca_database::Address::parse(url).map_err(|key| texts::t(&format!("database_{key}")))?),
    };
    if let Some(a) = address.as_ref().filter(|a| a.exposed()) {
        tracing::warn!("{}", texts::tf("database_exposed", &[&a.name]));
    }
    let connections = match convar(convars, "database_connections") {
        None => DATABASE_CONNECTIONS,
        Some(v) => v.trim().parse().ok().filter(|n| (1..=64).contains(n)).ok_or_else(|| texts::tf("invalid_convar", &[&"database_connections", &v]))?,
    };
    let settings = macca_database::Settings { folder: data.join("sqlite"), address, connections };
    macca_database::Databases::new(settings, wake).map_err(|e| e.to_string())
}

/// La commande `database`.
fn test_database(databases: &macca_database::Databases) -> Vec<String> {
    let mut lines = vec![match databases.test() {
        None => texts::t("database_none"),
        Some(Ok((version, took))) => texts::tf("database_answers", &[&databases.name(), &version, &format!("{:.1}", took.as_secs_f64() * 1000.0)]),
        Some(Err(e)) => texts::tf("database_fails", &[&databases.name(), &e.text()]),
    }];
    lines.push(texts::tf("database_waiting", &[&databases.waiting()]));
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_command_passes_before_input() {
        let a = Arguments {
            lines: vec!["exec autre.cfg".to_owned(), "set server_devMode \"1\"".to_owned()],
            input: Some("autre.cfg".to_owned()),
            ..Arguments::default()
        };
        assert_eq!(launch_text(&a), "exec autre.cfg\nset server_devMode \"1\"\n");
        let b = Arguments { lines: vec!["set server_devMode \"1\"".to_owned()], ..Arguments::default() };
        assert_eq!(launch_text(&b), "set server_devMode \"1\"\nexec server.cfg\n");
        assert!(is_true(" On ") && is_true("1") && !is_true("0") && !is_true("non"));
    }

    #[test]
    fn the_events_of_a_player_have_their_settings() {
        let read = |pairs: &[(&str, &str)]| {
            let convars: Vec<_> = pairs.iter().map(|(n, x)| ((*n).to_owned(), (*x).to_owned(), false)).collect();
            let mut r = Settings::default();
            event_limits(&convars, &mut r).map(|()| (r.events_per_second, r.events_burst, r.bytes_per_second, r.bytes_burst, r.flood_kick.as_secs()))
        };
        assert_eq!(read(&[]).unwrap(), (50.0, 200.0, 131_072.0, 393_216.0, 0), "sans réglage : refusés, jamais renvoyé");
        let all = [("scripting_playerEventsPerSecond", "80"), ("scripting_playerEventsBurst", "0"), ("scripting_playerEventBytesPerSecond", "1000"), ("scripting_playerEventBytesBurst", "2000"), ("scripting_floodKickSeconds", "20")];
        assert_eq!(read(&all).unwrap(), (80.0, 1.0e12, 1000.0, 2000.0, 20));
        assert!(read(&[("scripting_floodKickSeconds", "souvent")]).is_err());
    }

    /// Relevés par l'exploitant, les deux totaux des états suivent, et l'arrivée d'un joueur avec eux ; 0 : sans limite.
    #[test]
    fn the_states_have_their_settings() {
        let read = |pairs: &[(&str, &str)]| {
            let convars: Vec<_> = pairs.iter().map(|(n, x)| ((*n).to_owned(), (*x).to_owned(), false)).collect();
            let mut r = Settings::default();
            event_limits(&convars, &mut r).unwrap();
            (r.player_state_max, r.state_max, network_settings(&convars).unwrap().1.arrival_bytes)
        };
        assert_eq!(read(&[]), (128 << 10, 32 << 20, 48 << 20));
        assert_eq!(read(&[("scripting_playerStateBytes", "1000"), ("scripting_stateBytes", "104857600")]), (1000, 100 << 20, 116 << 20));
        assert_eq!(read(&[("scripting_playerStateBytes", "0"), ("scripting_stateBytes", "0")]), (usize::MAX, usize::MAX, usize::MAX));
    }

    #[test]
    fn server_datagram_buffer_bounds_and_last_value() {
        let c = |v: &[(&str, &str)]| v.iter().map(|(n, x)| ((*n).to_owned(), (*x).to_owned(), false)).collect::<Vec<_>>();
        let read = |pairs: &[(&str, &str)]| network_settings(&c(pairs)).map(|(_, n)| n.server_datagram_bytes);
        assert_eq!(read(&[]).unwrap(), 8192);
        for value in ["1279", "8193", "0", "-1", "illisible"] {
            assert!(read(&[("network_datagramBufferBytes", value)]).is_err(), "{value}");
        }
        for value in [1280, 2560, 8192] {
            assert_eq!(read(&[("network_datagramBufferBytes", "4096"),
                ("NETWORK_DATAGRAMBUFFERBYTES", &value.to_string())]).unwrap(), value);
        }
    }

    #[test]
    fn network_settings_from_convars() {
        let c = |v: &[(&str, &str)]| v.iter().map(|(n, x)| ((*n).to_owned(), (*x).to_owned(), false)).collect::<Vec<_>>();
        // Par défaut : ce PC seulement, le premier port de la plage, Cubic.
        let (a, r) = network_settings(&c(&[])).unwrap();
        assert_eq!(a, "127.0.0.1:30121".parse().unwrap());
        assert_eq!(r.congestion, Congestion::Cubic);
        let set = c(&[
            ("network_port", "30131"),
            ("NETWORK_bindaddress", "0.0.0.0"),
            ("network_congestionControl", "BBR"),
            ("network_maxPlayers", "8"),
            ("network_maxWaiting", "0"),
        ]);
        let (a, r) = network_settings(&set).unwrap();
        assert_eq!(a, "0.0.0.0:30131".parse().unwrap());
        assert_eq!((r.congestion, r.max_players, r.max_waiting), (Congestion::Bbr, 8, 0));
        assert_eq!(network_settings(&c(&[])).unwrap().1.max_waiting, 64, "une file marche sans rien régler");
        // Le temps donné au jeu de celui qui attendait dans son lanceur : trois minutes, réglable, jamais moins de cinq secondes.
        let given = |v: &[(&str, &str)]| arrival(&c(v)).as_secs();
        assert_eq!((given(&[]), given(&[("network_arrivalSeconds", "600")]), given(&[("network_arrivalSeconds", "0")])), (180, 600, 5));
        // Les envois étalés : la moitié du budget de chaque joueur.
        let half = |v: &[(&str, &str)]| latent_per_second(&c(v));
        assert_eq!((half(&[]), half(&[("network_playerBytesPerSecond", "200000")]), half(&[("network_playerBytesPerSecond", "0")])), (32_000.0, 100_000.0, f64::INFINITY));
        // Le budget des fichiers de chaque joueur : 8 Mio/s par défaut, réglable.
        assert_eq!(network_settings(&c(&[])).unwrap().1.files_per_second, 8 << 20);
        let (_, r) = network_settings(&c(&[("network_playerFileBytesPerSecond", "1000000")])).unwrap();
        assert_eq!(r.files_per_second, 1_000_000);
        // Celui de tous les joueurs ensemble : 16 Mio/s par défaut, réglable.
        assert_eq!(network_settings(&c(&[])).unwrap().1.files_total_per_second, 16 << 20);
        let (_, r) = network_settings(&c(&[("network_fileBytesPerSecond", "0")])).unwrap();
        assert_eq!(r.files_total_per_second, 0);
        // La reprise : 30 s par défaut, réglable, 3 600 s au plus ; 0 l'éteint.
        assert_eq!(network_settings(&c(&[])).unwrap().1.resume_delay, std::time::Duration::from_secs(30));
        let (_, r) = network_settings(&c(&[("network_resumeSeconds", "5")])).unwrap();
        assert_eq!(r.resume_delay, std::time::Duration::from_secs(5));
        let (_, r) = network_settings(&c(&[("network_resumeSeconds", "0")])).unwrap();
        assert!(r.resume_delay.is_zero());
        let (_, r) = network_settings(&c(&[("network_resumeSeconds", "99999")])).unwrap();
        assert_eq!(r.resume_delay, std::time::Duration::from_secs(3600));
        assert!(network_settings(&c(&[("network_resumeSeconds", "-1")])).is_err());
        let loading = |given: &[(&str, &str)]| network_settings(&c(given)).unwrap().1.loading_delay.as_secs();
        assert_eq!((loading(&[]), loading(&[("network_loadingSeconds", "0")]), loading(&[("network_loadingSeconds", "5")])), (1_800, 0, 60));
        // Une valeur illisible est une erreur de réglage, jamais une valeur devinée.
        assert!(network_settings(&c(&[("network_port", "99999")])).is_err());
        assert!(network_settings(&c(&[("network_bindAddress", "ici")])).is_err());
        assert!(network_settings(&c(&[("network_congestionControl", "vite")])).is_err());
    }

    /// Écrit en entier (port, clé, nom échappé, processus, adresse), sans rien de provisoire, et retiré à l'arrêt
    /// propre ; dans un dossier d'essai, jamais celui du PC.
    #[test]
    fn marker_local_server() {
        let d = std::env::temp_dir().join(format!("macca-server-reperes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let key = "ab".repeat(32);
        let marker = write_marker(&d, "0.0.0.0:30131".parse().unwrap(), &key, "essai \"Macca\" \\ é\n").unwrap();
        let path = d.join("30131.json");
        let expected = format!(
            "{{\n  \"port\": 30131,\n  \"key\": \"{key}\",\n  \"name\": \"essai \\\"Macca\\\" \\\\ é\\u000a\",\n  \"pid\": {},\n  \"address\": \"0.0.0.0:30131\"\n}}\n",
            std::process::id()
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), expected);
        assert!(!d.join("30131.json.tmp").exists());
        // Un second lancement sur le même port remplace le repère
        let marker = {
            drop(marker);
            write_marker(&d, "127.0.0.1:30131".parse().unwrap(), &key, "x").unwrap()
        };
        assert!(std::fs::read_to_string(&path).unwrap().contains("\"address\": \"127.0.0.1:30131\""));
        drop(marker);
        assert!(!path.exists(), "effacé à l'arrêt propre");
        assert_eq!(server_name(Path::new("serveurs/first_test/data"), &[]), "first_test");
        assert_eq!(server_name(Path::new("serveurs/first_test/Data"), &[]), "first_test");
        assert_eq!(server_name(Path::new("serveurs/mon serveur"), &[]), "mon serveur");
        // Le nom donné par l'exploitant l'emporte sur celui du dossier.
        let named = [(NAME_CONVAR.to_owned(), "  Chez moi ".to_owned(), false)];
        assert_eq!(server_name(Path::new("serveurs/mon serveur"), &named), "Chez moi");
        let empty = [(NAME_CONVAR.to_owned(), "  ".to_owned(), false)];
        assert_eq!(server_name(Path::new("serveurs/mon serveur"), &empty), "mon serveur");
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// `--key` crée la clé une fois, puis rend toujours la même clé publique.
    #[test]
    fn key_server_for_installer() {
        let d = std::env::temp_dir().join(format!("macca-server-cle-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let premiere = server_public_key(&d).unwrap();
        assert_eq!(premiere.len(), 64, "{premiere}");
        assert!(premiere.chars().all(|c| c.is_ascii_hexdigit()), "{premiere}");
        assert!(d.join("keys").join("server.key").is_file());
        assert_eq!(server_public_key(&d).unwrap(), premiere, "la même clé ensuite");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
