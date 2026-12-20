//! La partie multijoueur dans le jeu : la liaison avec `macca-net` (installé à côté de la DLL), la naissance de la
//! couche quand l'hôte et le premier contenu sont là, et les marionnettes sur la table des poses. Contrat launch v2 :
//! `MACCA_MODE=multiplayer`, `MACCA_SERVER`, `MACCA_SERVER_KEY`, `MACCA_RETURN_FILE`.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::Duration;

use macca_link::Kind;
use macca_link::frames::Step;
use macca_link::game::{AtEachStep, Launch, Link, LinkTransport, OnReady};
use macca_resources::scriptings::Catalog;
use macca_resources::source::ROOT_MEMORY;
use macca_resources::time::ServerClock;
use macca_resources::{Host, Settings};

use crate::puppets::network::{self, Network, SceneTime};

/// Les natives en exploration, posé sur ce PC au lancement ; valable seulement avec un serveur sur ce PC.
const EXPLORATION: &str = "MACCA_LUA_NATIVES_EXPLORATION";

fn variable(name: &str) -> Option<String> {
    std::env::var(name).ok().map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// `MACCA_HOME`, sinon `%LOCALAPPDATA%\macca`.
fn home() -> Option<PathBuf> {
    std::env::var_os("MACCA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("macca")))
}

/// La boucle locale ou `localhost`.
fn is_local(address: &str) -> bool {
    if let Ok(a) = address.parse::<std::net::SocketAddr>() {
        return a.ip().is_loopback();
    }
    address.rsplit_once(':').map_or(address, |(host, _)| host).eq_ignore_ascii_case("localhost")
}

fn readable_key(key: &str) -> bool {
    key.len() == 64 && key.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Le dossier de cette DLL : `macca-net.exe` y est installé avec elle.
pub(crate) fn dll_folder() -> Option<PathBuf> {
    use windows_sys::Win32::System::LibraryLoader::{
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleFileNameW,
        GetModuleHandleExW,
    };
    let mut module = std::ptr::null_mut();
    let flags = GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
    // SAFETY: une adresse de cette DLL, et un emplacement pour la poignée.
    if unsafe { GetModuleHandleExW(flags, dll_folder as *const () as *const u16, &mut module) } == 0 {
        return None;
    }
    let mut buffer = vec![0u16; 1024];
    // SAFETY: notre module et un tampon de cette longueur.
    let n = unsafe { GetModuleFileNameW(module, buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    (n > 0 && n < buffer.len()).then(|| PathBuf::from(String::from_utf16_lossy(&buffer[..n])))?.parent().map(Path::to_path_buf)
}

/// Le kvp de ce serveur. L'ancien `serveurs\<clé>` est renommé une fois en `servers\<clé>`.
fn kvp_folder(home: &Path, key: &str) -> PathBuf {
    let new = home.join("servers").join(key);
    let old = home.join("serveurs").join(key);
    if !new.exists() && old.is_dir() {
        let _ = std::fs::create_dir_all(home.join("servers"));
        match std::fs::rename(&old, &new) {
            Ok(()) => tracing::info!(target: "macca_bridge", "multijoueur : {} devient {}", old.display(), new.display()),
            Err(e) => tracing::warn!(target: "macca_bridge", "multijoueur : {} non renommé : {e}", old.display()),
        }
    }
    new.join("kvp")
}

/// La couche en multijoueur : ni dossier de ressources, ni côté serveur, ni natives en plus ; le kvp rangé par serveur.
fn layer_settings(home: &Path, address: &str, key: &str) -> Settings {
    let mut s = Settings::for_data(Path::new(ROOT_MEMORY));
    s.natives = None;
    s.server = false;
    s.natives_vm = false;
    s.natives_exploration = variable(EXPLORATION).as_deref() == Some("1") && is_local(address);
    if s.natives_exploration {
        tracing::warn!(target: "macca_bridge", "multijoueur : natives en exploration permises ({EXPLORATION}=1, serveur sur ce PC)");
    }
    s.start_none = false;
    s.off.clear();
    s.kvp = Some(kvp_folder(home, key));
    s.game_version = Some(crate::engine::game_version().to_owned()).filter(|v| !v.is_empty());
    if let Some(used) = s.game_version.as_deref().and_then(macca_resources::models::choose) {
        tracing::warn!(target: "macca_bridge", "modèles : pas de liste pour cette version du jeu, celle de la {used} sert");
    }
    s.player_name = variable("MACCA_LUA_PLAYER").or_else(|| variable("MACCA_LUA_JOUEUR"));
    s
}

static LINK: OnceLock<Link> = OnceLock::new();
/// `MACCA_RETURN_FILE` : le lanceur y lit la suite, et `.ready` quand le jeu est à son écran d'accueil.
static RETURN_FILE: OnceLock<PathBuf> = OnceLock::new();
static READY_WRITTEN: AtomicBool = AtomicBool::new(false);
/// Le dossier de ce serveur : `home\servers\<clé>`.
static SERVER_FOLDER: OnceLock<PathBuf> = OnceLock::new();

/// Le dossier de Chromium pour les pages de ce serveur (son cache, son stockage), à part de tout autre serveur.
pub(crate) fn nui_folder() -> Option<PathBuf> {
    SERVER_FOLDER.get().map(|f| f.join("nui"))
}

/// La couche naît quand l'hôte du jeu et le premier contenu du serveur sont là.
struct Meeting {
    host: Option<(Settings, Arc<dyn Host>)>,
    content: Option<(Arc<Catalog>, LinkTransport)>,
}

static MEETING: Mutex<Meeting> = Mutex::new(Meeting { host: None, content: None });

fn be_born(m: &mut Meeting) {
    if m.host.is_none() || m.content.is_none() {
        return;
    }
    let (Some((settings, host)), Some((catalog, transport))) = (m.host.take(), m.content.take()) else { return };
    let n = catalog.manifests.len();
    if macca_resources::start_multiplayer(settings, host, catalog, Box::new(transport)) {
        tracing::info!(target: "macca_bridge", "multijoueur : la couche naît avec les {n} ressource(s) du serveur");
    }
}

/// En multijoueur : la liaison et `macca-net`, l'hôte de la couche, ses ticks et les marionnettes. Sinon, rien.
pub fn start() {
    if !variable("MACCA_MODE").is_some_and(|m| m.eq_ignore_ascii_case("multiplayer")) {
        return;
    }
    let address = variable("MACCA_SERVER").unwrap_or_default();
    let key = variable("MACCA_SERVER_KEY").unwrap_or_default().to_lowercase();
    if address.is_empty() || !readable_key(&key) {
        tracing::warn!(target: "macca_bridge", "multijoueur : MACCA_SERVER ou MACCA_SERVER_KEY manquant ou illisible");
        return;
    }
    let Some(program) = dll_folder().map(|d| d.join("macca-net.exe")).filter(|p| p.is_file()) else {
        tracing::warn!(target: "macca_bridge", "multijoueur : macca-net.exe absent à côté de macca-bridge.dll");
        return;
    };
    let Some(home) = home() else {
        tracing::warn!(target: "macca_bridge", "multijoueur : pas de dossier pour nos fichiers (LOCALAPPDATA)");
        return;
    };
    // Le Mode Histoire ne sauvegarde jamais en multijoueur.
    crate::game::save::block_story_saves();
    // Le jeu reprend la partie du dossier du multijoueur : celle que le lanceur y pose, jamais une partie du Mode Histoire ; tous
    // les scripts du jeu actifs, le joueur apparaît par les ressources du serveur. Le départ sans les médias du jeu, normal : le
    // son coupé jusqu'à la fermeture de l'écran de chargement, le logo et la musique de chargement retirés, l'écran d'accueil
    // sauté sans appui (la manette rangée pour le joueur). « 0 » pour s'en passer (les essais dans le champ).
    let on = |name: &str| variable(name).as_deref() != Some("0");
    let loadscreen = on("MACCA_START_LOADSCREEN");
    if on("MACCA_START_MUTE") && loadscreen {
        let _ = crate::game::start_media::mute_until_released();
    }
    if on("MACCA_START_SKIP_MEDIA") {
        let _ = crate::game::start_media::skip_splash_and_tune();
    }
    // Avant que les scripts du jeu tournent : une ressource pourra en couper (`SetGameScriptEnabled`).
    let _ = crate::game::programs::install();
    let home_skipped = on("MACCA_START_SKIP_HOME") && crate::game::start_media::skip_home_screen();
    let settings = layer_settings(&home, &address, &key);
    let _ = SERVER_FOLDER.set(home.join("servers").join(&key));
    let exploration = settings.natives_exploration;
    let launch = Launch {
        program: Some(program),
        address: address.clone(),
        key,
        game: settings.game_version.clone(),
        reserve: {
            // L'ancienne réserve (objets) est renommée une fois.
            let (old, new) = (home.join("objets"), home.join("objects"));
            if !new.exists() && old.is_dir() {
                let _ = std::fs::rename(&old, &new);
            }
            new
        },
        settings: macca_link::Settings::default(),
        return_path: variable("MACCA_RETURN_FILE").map(PathBuf::from),
    };
    if let Some(p) = &launch.return_path {
        let _ = RETURN_FILE.set(p.clone());
        crate::engine::every_frame(ready_check);
    }
    let on_ready: OnReady = Box::new(|catalog, transport| {
        crate::overlay::loadscreen::open(&catalog);
        let mut m = lock(&MEETING);
        m.content = Some((catalog, transport));
        be_born(&mut m);
    });
    macca_locales::initialize(None);
    // L'écran de chargement, dès le lancement : le nôtre, puis celui du serveur s'il en a un.
    if loadscreen {
        crate::overlay::loadscreen::open_default(home_skipped);
    }
    let at_each_step: AtEachStep = Box::new(on_step);
    match Link::launch(launch, on_ready, Some(at_each_step)) {
        Ok(link) => {
            tracing::info!(target: "macca_bridge", link = link.name(), pid = ?link.pid_net(), "multijoueur : macca-net lancé vers {address}");
            link.receive_bodies(Box::new(crate::puppets::skeleton::arrived));
            network::attach(Box::new(PuppetNetwork { poses: link.poses(), clock: Mutex::new(None) }));
            let _ = LINK.set(link);
        }
        Err(e) => {
            tracing::warn!(target: "macca_bridge", "multijoueur : liaison impossible : {e}");
            return;
        }
    }
    {
        let mut m = lock(&MEETING);
        m.host = Some((settings, crate::layer::host(exploration)));
        be_born(&mut m);
    }
    crate::layer::install_ticks(layer_ready);
    // Après le tick de la couche, à chaque image.
    crate::script::every_turn(end_of_frame);
}

/// Les ressources du serveur peuvent démarrer : le monde est là.
pub(crate) fn layer_ready() -> bool {
    crate::host_api::world_ready()
}

/// Le pont ne peut rien poser dans ce jeu : c'est dit au joueur, et au lanceur dans le fichier de retour. Le jeu reste ouvert,
/// sans multijoueur.
pub(crate) fn refuse(why: &str) {
    tracing::error!(target: "macca_bridge", "pont : rien n'est posé : {why}");
    if !variable("MACCA_MODE").is_some_and(|m| m.eq_ignore_ascii_case("multiplayer")) {
        return;
    }
    macca_locales::initialize(None);
    let title = macca_locales::text("macca.multiplayer.refusal.bridge");
    if let (Some(path), Some(address), Some(key)) = (variable("MACCA_RETURN_FILE"), variable("MACCA_SERVER"), variable("MACCA_SERVER_KEY")) {
        let back = macca_link::return_path::Return::new(Kind::Other, &format!("{title} ({why})"), &address, &key.to_lowercase());
        if let Err(e) = macca_link::return_path::write(Path::new(&path), &back) {
            tracing::warn!(target: "macca_bridge", "multijoueur : {path} non écrit ({e})");
        }
    }
    warn_player(format!("{title}\n\n{}", macca_locales::format("macca.multiplayer.reason", &[&why])));
}

fn end_of_frame() {
    if let Some(l) = LINK.get() {
        l.image_end();
    }
}

/// Le jeu arrive à son écran d'accueil : `<MACCA_RETURN_FILE>.ready` pour le lanceur (il se cache), une fois.
fn ready_check() {
    if READY_WRITTEN.load(Ordering::Relaxed) || !crate::host_api::home_screen() {
        return;
    }
    READY_WRITTEN.store(true, Ordering::Relaxed);
    let Some(file) = RETURN_FILE.get() else { return };
    let mut name = file.as_os_str().to_owned();
    name.push(".ready");
    let ready = PathBuf::from(name);
    let text = format!("{{\"format\": 2, \"pid\": {}}}\n", std::process::id());
    let written = write_then_rename(&ready, &text);
    match written {
        Ok(()) => tracing::info!(target: "macca_bridge", "multijoueur : écran d'accueil, dit au lanceur ({})", ready.display()),
        Err(e) => tracing::warn!(target: "macca_bridge", "multijoueur : {} non écrit ({e})", ready.display()),
    }
}

/// Écrit d'abord à côté, puis renomme : le lanceur ne lit jamais un fichier à moitié écrit.
fn write_then_rename(path: &Path, text: &str) -> std::io::Result<()> {
    let mut name = path.as_os_str().to_owned();
    name.push(".tmp");
    let temporary = PathBuf::from(name);
    std::fs::write(&temporary, text)?;
    std::fs::rename(&temporary, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&temporary);
    })
}

/// F8 `disconnect` : le joueur quitte le serveur ; le lanceur revient sur sa page.
pub fn disconnect() {
    match LINK.get() {
        Some(link) => {
            link.leave();
            tracing::info!(target: "macca_bridge", "multijoueur : le joueur quitte le serveur ; le jeu se ferme");
            crate::host_api::quit_game();
        }
        None => macca_resources::console::add(macca_locales::text("macca.console.not_connected")),
    }
}

/// La fin du jeu commence : le client de la couche s'arrête à son prochain passage.
pub(crate) fn end_requested() {
    crate::layer::request_end();
}

/// Avant la suspension du jeu : le client de la couche a fini, et `macca-net` quitte le serveur (« Exiting »).
pub(crate) fn before_suspend() {
    if !crate::layer::wait_client_stopped(Duration::from_millis(250)) {
        tracing::warn!(target: "macca_bridge", "multijoueur : le client de la couche n'a pas fini avant la suspension");
    }
    crate::overlay::pages::stop();
    if let Some(l) = LINK.get() {
        l.stop(Duration::from_millis(1500));
    }
}

/// Chaque étape de la connexion. Un refus se dit au joueur, le jeu reste ouvert ; une coupure ferme le jeu, et le
/// lanceur, qui a déjà sa suite dans le fichier de retour, reconnecte ou dit la raison.
fn on_step(step: &Step) {
    crate::overlay::loadscreen::step(step);
    match step {
        Step::Download { .. } => {}
        Step::Refusal { kind, reason } => {
            let title = refusal_text(*kind, reason);
            tracing::warn!(target: "macca_bridge", "multijoueur : {title} ({reason})");
            warn_player(format!("{title}\n\n{}", macca_locales::format("macca.multiplayer.reason", &[reason])));
        }
        Step::Cut { kind, reason } => {
            static ONCE: AtomicBool = AtomicBool::new(false);
            if ONCE.swap(true, Ordering::AcqRel) {
                return;
            }
            tracing::warn!(target: "macca_bridge", "multijoueur : {} ({reason}) ; le jeu se ferme", refusal_text(*kind, reason));
            // Hors du fil de la liaison : la fin du jeu l'arrête.
            let _ = std::thread::Builder::new().name("macca-bridge-quit".into()).spawn(crate::host_api::quit_game);
        }
        other => tracing::info!(target: "macca_bridge", "multijoueur : {other:?}"),
    }
}

/// Les deux protocoles d'un refus de version, lus dans la raison du serveur (« the server speaks protocol N … the
/// player protocol M »).
fn refusal_protocols(reason: &str) -> Option<(u32, u32)> {
    let number = |before: &str| -> Option<u32> {
        let start = reason.find(before)? + before.len();
        reason[start..].chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok()
    };
    Some((number("the server speaks protocol ")?, number("the player protocol ")?))
}

fn refusal_text(kind: Kind, reason: &str) -> &'static str {
    macca_locales::text(match kind {
        Kind::ContentKey => "macca.multiplayer.refusal.key",
        Kind::Version if reason.contains(macca_resources::game_version::REFUSAL) => "macca.multiplayer.refusal.game_version",
        Kind::Version => match refusal_protocols(reason) {
            Some((server, game)) if server < game => "macca.multiplayer.refusal.version_server_older",
            Some((server, game)) if server > game => "macca.multiplayer.refusal.version_game_older",
            _ => "macca.multiplayer.refusal.version",
        },
        Kind::Unreachable => "macca.multiplayer.refusal.unreachable",
        Kind::Full => "macca.multiplayer.refusal.full",
        Kind::Kicked => "macca.multiplayer.refusal.kicked",
        Kind::Content => "macca.multiplayer.refusal.content",
        Kind::Stop => "macca.multiplayer.refusal.stop",
        Kind::Lost => "macca.multiplayer.refusal.lost",
        Kind::Address => "macca.multiplayer.refusal.address",
        Kind::Link => "macca.multiplayer.refusal.link",
        Kind::Other => "macca.multiplayer.refusal.other",
    })
}

/// Un message, sur un fil à lui : rien n'attend que le joueur le ferme.
fn warn_player(text: String) {
    let _ = std::thread::Builder::new()
        .name("macca-bridge-notice".into())
        .spawn(move || crate::notice::show(macca_locales::text("macca.multiplayer.title"), &text));
}

/// Les marionnettes sur la table des poses de la liaison.
struct PuppetNetwork {
    poses: macca_link::game::GamePoses,
    /// Prise à la naissance du client de la couche.
    clock: Mutex<Option<ServerClock>>,
}

impl Network for PuppetNetwork {
    fn remote(&self, slot: u16, netid: macca_sync::NetId, out: &mut Vec<macca_sync::PedPose>) {
        let Ok(s) = self.poses.read_remote(slot) else { return };
        if !s.occupied || s.netid != netid {
            return;
        }
        out.extend(s.poses.iter().flatten().filter_map(|p| match p {
            macca_sync::Pose::Ped(p) => Some(*p),
            macca_sync::Pose::Vehicle(_) => None,
        }));
        out.sort_by_key(|p| (p.header.epoch, p.header.sequence));
    }

    fn write_local(&self, pose: &macca_sync::PedPose) {
        let _ = self.poses.write_local(macca_link::table::LOCAL_PED, &macca_sync::Pose::Ped(*pose));
    }

    fn release(&self, slot: u16, netid: macca_sync::NetId) {
        let _ = self.poses.release_slot(slot, netid);
    }

    fn scene_time(&self) -> Option<SceneTime> {
        let mut clock = lock(&self.clock);
        if clock.is_none() {
            *clock = macca_resources::server_clock();
        }
        let c = clock.as_ref()?;
        let ((tick, offset_us), hz) = (c.now()?, c.hz()?);
        Some(SceneTime { tick: tick as u32, offset_us, hz })
    }

    fn send_ped_model(&self, model: u64) -> bool {
        self.poses.send_ped_model(model).is_ok()
    }

    fn remote_vehicles(&self, slot: u16, netid: macca_sync::NetId, out: &mut Vec<macca_sync::VehiclePose>) {
        let Ok(s) = self.poses.read_remote(slot) else { return };
        if !s.occupied || s.netid != netid {
            return;
        }
        out.extend(s.poses.iter().flatten().filter_map(|p| match p {
            macca_sync::Pose::Vehicle(v) => Some(*v),
            macca_sync::Pose::Ped(_) => None,
        }));
        out.sort_by_key(|p| (p.header.epoch, p.header.sequence));
    }

    fn write_local_vehicle(&self, pose: &macca_sync::VehiclePose) {
        let _ = self.poses.write_local(macca_link::table::LOCAL_VEHICLE, &macca_sync::Pose::Vehicle(*pose));
    }

    fn clear_local_vehicle(&self) {
        let _ = self.poses.free_local(macca_link::table::LOCAL_VEHICLE);
    }

    fn send_drive(&self, vehicle: macca_sync::NetId, model: u64, seat: i8, pose: macca_sync::Pose) -> bool {
        self.poses.send_entity(&macca_sync::EntityMessage::Drive { vehicle, model, seat, pose }).is_ok()
    }

    fn send_clothes(&self, pieces: &[(u32, u32)]) -> bool {
        let pieces = macca_sync::Pieces::from_slice(pieces);
        self.poses.send_entity(&macca_sync::EntityMessage::Clothes { ped: macca_sync::NetId::NONE, pieces }).is_ok()
    }

    fn send_hit(&self, ped: macca_sync::NetId, damage: u16, weapon: u32) -> bool {
        // Le serveur met le personnage du tireur.
        self.poses.send_entity(&macca_sync::EntityMessage::Hit { ped, from: macca_sync::NetId::NONE, damage, weapon }).is_ok()
    }

    fn send_act(&self, act: u8) -> bool {
        self.poses.send_entity(&macca_sync::EntityMessage::Act { ped: macca_sync::NetId::NONE, act }).is_ok()
    }

    fn send_message(&self, m: &macca_sync::EntityMessage) -> bool {
        self.poses.send_entity(m).is_ok()
    }

    fn body_sender(&self) -> crate::puppets::skeleton::Post {
        let poses = self.poses.clone();
        Box::new(move |m| {
            let _ = poses.send_now(m);
        })
    }

    fn write_population(&self, slot: usize, pose: Option<&macca_sync::Pose>) {
        let _ = match pose {
            Some(p) => self.poses.write_local(slot, p),
            None => self.poses.free_local(slot),
        };
    }

    fn send_look(&self, outfit: u32, weapon: u32) -> bool {
        // Le serveur prend le personnage du joueur, pas celui-ci.
        self.poses.send_entity(&macca_sync::EntityMessage::Look { ped: macca_sync::NetId::NONE, outfit, weapon }).is_ok()
    }
}
