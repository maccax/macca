//! La partie multijoueur dans le jeu : la liaison avec `macca-net` (installé à côté de la DLL), la naissance de la
//! couche quand l'hôte et le premier contenu sont là. Contrat launch v2 :
//! `MACCA_MODE=multiplayer`, `BRIDGE_SERVER`, `BRIDGE_SERVER_KEY`, `MACCA_RETURN_FILE` ; `BRIDGE_LAUNCHER`, le lanceur lui-même ;
//! `BRIDGE_SEAT`, s'il tient déjà une place à l'entrée du serveur.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use macca_link::Kind;
use macca_link::frames::Step;
use macca_link::game::{AtEachStep, Launch, Link, LinkTransport, OnReady};
use macca_link::memory::Process;
use macca_resources::scriptings::Catalog;
use macca_resources::source::ROOT_MEMORY;
use macca_resources::{Host, Settings};

/// Les natives en exploration, posé sur ce PC au lancement ; valable seulement avec un serveur sur ce PC.
const EXPLORATION: &str = "MACCA_LUA_NATIVES_EXPLORATION";

fn variable(name: &str) -> Option<String> {
    std::env::var(name).ok().map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

/// L'adresse du serveur et sa clé. Sans MACCA_ depuis la 0.7.1 : le moteur perdait ses images prêtes à chaque serveur nouveau (`engines.rs` du lanceur). Nos essais donnent encore les anciens noms.
fn server_address() -> Option<String> {
    variable("BRIDGE_SERVER").or_else(|| variable("MACCA_SERVER"))
}

fn server_key() -> Option<String> {
    variable("BRIDGE_SERVER_KEY").or_else(|| variable("MACCA_SERVER_KEY"))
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

/// Le serveur rejoint tourne sur ce PC : celui d'un créateur qui essaie ses ressources.
pub fn server_is_local() -> bool {
    server_address().is_some_and(|a| is_local(&a))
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

/// Où vont les fichiers des serveurs : le dossier choisi par le joueur dans Macca, s'il s'ouvre et se laisse écrire ; sinon la place habituelle.
fn files_folder(home: &Path, chosen: Option<PathBuf>) -> PathBuf {
    // L'ancienne réserve est renommée une fois.
    let (old, usual) = (home.join("objets"), home.join("objects"));
    if !usual.exists() && old.is_dir() {
        let _ = std::fs::rename(&old, &usual);
    }
    let Some(chosen) = chosen else { return usual };
    match opens(&chosen) {
        Ok(()) => chosen,
        Err(e) => {
            tracing::warn!(target: "macca_bridge", "multijoueur : {} ne s'ouvre pas ({e}) : les fichiers du serveur vont à la place habituelle", chosen.display());
            usual
        }
    }
}

/// Ce dossier est là ou se crée, et se laisse écrire : un disque débranché se voit ici, pas au milieu d'un téléchargement.
fn opens(folder: &Path) -> std::io::Result<()> {
    if !folder.is_absolute() {
        return Err(std::io::Error::other("un chemin complet est attendu"));
    }
    std::fs::create_dir_all(folder)?;
    let probe = folder.join(format!(".macca-{}", std::process::id()));
    std::fs::write(&probe, b"")?;
    std::fs::remove_file(&probe)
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

/// La version de Macca, celle du serveur : tout ce qui sort avec lui la porte. Lue à la construction : seul le numéro entre dans la DLL, pas la fiche.
fn version() -> &'static str {
    const SHEET: &[u8] = include_bytes!("../../../server/Cargo.toml");
    const PLACE: (usize, usize) = version_place(SHEET);
    const NUMBER: [u8; PLACE.1] = {
        let (mut number, mut i) = ([0; PLACE.1], 0);
        while i < PLACE.1 {
            number[i] = SHEET[PLACE.0 + i];
            i += 1;
        }
        number
    };
    std::str::from_utf8(&NUMBER).unwrap_or("0.0.0")
}

/// Où est le premier numéro de version d'une fiche `Cargo.toml`, et sa longueur.
const fn version_place(sheet: &[u8]) -> (usize, usize) {
    let key = b"\nversion = \"";
    let mut at = 0;
    while at + key.len() < sheet.len() {
        let mut same = 0;
        while same < key.len() && sheet[at + same] == key[same] {
            same += 1;
        }
        if same == key.len() {
            let start = at + same;
            let mut end = start;
            while sheet[end] != b'"' {
                end += 1;
            }
            return (start, end - start);
        }
        at += 1;
    }
    panic!("pas de version dans cette fiche")
}

/// La couche en multijoueur : ni dossier de ressources, ni côté serveur, ni natives en plus ; le kvp rangé par serveur.
fn layer_settings(home: &Path, address: &str, key: &str) -> Settings {
    let mut s = Settings::for_data(Path::new(ROOT_MEMORY));
    s.version = version();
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
    s.profiles = Some(home.join("profiles"));
    s.keys = s.kvp.as_ref().and_then(|k| k.parent()).map(|server| server.join("keys.tsv"));
    s.game_version = Some(crate::engine::game_version().to_owned()).filter(|v| !v.is_empty());
    if let Some(used) = s.game_version.as_deref().and_then(macca_resources::models::choose) {
        tracing::warn!(target: "macca_bridge", "modèles : pas de liste pour cette version du jeu, celle de la {used} sert");
    }
    s.bare_hands = true;
    s.language = Some(macca_locales::player_language().to_owned());
    s.player_name = variable("MACCA_LUA_PLAYER").or_else(|| variable("MACCA_LUA_JOUEUR"));
    s
}

static LINK: OnceLock<Link> = OnceLock::new();
/// `MACCA_RETURN_FILE` : le lanceur y lit la suite, `.joined` quand le serveur a accepté le joueur, et `.ready` quand le jeu est à son écran d'accueil.
static RETURN_FILE: OnceLock<PathBuf> = OnceLock::new();
/// `BRIDGE_LAUNCHER` : le lanceur de cette partie, ouvert dès le départ. Plus tard, son numéro pourrait être celui d'un autre programme.
static LAUNCHER: OnceLock<Process> = OnceLock::new();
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
    let address = server_address().unwrap_or_default();
    let key = server_key().unwrap_or_default().to_lowercase();
    if address.is_empty() || !readable_key(&key) {
        tracing::warn!(target: "macca_bridge", "multijoueur : BRIDGE_SERVER ou BRIDGE_SERVER_KEY manquant ou illisible");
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
    // Avant que le jeu tourne : il crée ses réserves à son départ.
    let _ = crate::game::pools::make_room();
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
    // Sans la scène de reprise du jeu : neuf secondes de moins avant d'avoir la main. « 1 » la laisse, pour comparer.
    if variable("MACCA_ARRIVAL_SCENE").as_deref() != Some("1") {
        crate::game::arrival::without_scene();
    }
    macca_locales::initialize(None);
    let settings = layer_settings(&home, &address, &key);
    let _ = SERVER_FOLDER.set(home.join("servers").join(&key));
    let exploration = settings.natives_exploration;
    let launch = Launch {
        program: Some(program),
        address: address.clone(),
        key,
        game: settings.game_version.clone(),
        seat: variable("BRIDGE_SEAT"),
        reserve: files_folder(&home, variable("MACCA_FILES_DIR").map(PathBuf::from)),
        settings: macca_link::Settings::default(),
        return_path: variable("MACCA_RETURN_FILE").map(PathBuf::from),
    };
    if let Some(p) = variable("BRIDGE_LAUNCHER").and_then(|pid| Process::open(pid.parse().ok()?).ok()) {
        let _ = LAUNCHER.set(p);
    }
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
    // L'écran de chargement, dès le lancement : le nôtre, puis celui du serveur s'il en a un.
    if loadscreen {
        crate::overlay::loadscreen::open_default(home_skipped, &home);
    }
    let at_each_step: AtEachStep = Box::new(on_step);
    match Link::launch(launch, on_ready, Some(at_each_step)) {
        Ok(link) => {
            tracing::info!(target: "macca_bridge", link = link.name(), pid = ?link.pid_net(), "multijoueur : macca-net lancé vers {address}");
            link.receive_bodies(Box::new(|pose| crate::sync::chosen().body_arrived(pose)));
            crate::sync::attach(link.poses());
            crate::voice::attach(link.poses());
            link.receive_voice(Box::new(crate::voice::said));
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
    crate::engine::every_frame(script_check);
    watch_start();
}

/// Le départ, jusqu'à ce que le monde soit là. De temps en temps, le jeu ne sait pas lire sa partie : il ouvre son menu « Charger
/// une partie », sous notre écran de chargement, et attend sans fin un choix que personne ne peut faire. Il se ferme alors, et le
/// lanceur le relance. Le personnage du joueur ne dit rien : dans ce menu, le jeu en a déjà un.
fn watch_start() {
    let _ = std::thread::Builder::new().name("macca start".into()).spawn(|| {
        let mut waiting = 0;
        while waiting < 4 {
            std::thread::sleep(Duration::from_millis(500));
            if layer_ready() {
                return;
            }
            waiting = if crate::game::start_media::in_load_menu() { waiting + 1 } else { 0 };
        }
        let again = launcher_there() && RETURN_FILE.get().is_some_and(|p| may_restart(p, now())) && LINK.get().is_some_and(Link::restart);
        tracing::warn!(target: "macca_bridge", "départ : le jeu n'a pas su lire sa partie et attend dans son menu « Charger une partie » ; relancé : {again}");
        if again {
            crate::host_api::quit_game();
        } else {
            warn_player(macca_locales::text("macca.multiplayer.start_failed").to_owned());
        }
    });
}

/// Le monde là, le jeu peut dessiner tant de temps sans un tour de ses scripts.
const SCRIPTS_LATE: Duration = Duration::from_secs(30);

/// Depuis combien de temps le jeu dessine, ses scripts muets.
struct Silence {
    last: Option<Instant>,
    drawn: Duration,
}

impl Silence {
    /// Une image de plus ; vrai quand c'est trop long. Une image compte 100 ms au plus : un gel fait taire les scripts aussi.
    fn frame(&mut self, now: Instant) -> bool {
        self.drawn += self.last.replace(now).map_or(Duration::ZERO, |last| now.duration_since(last).min(Duration::from_millis(100)));
        self.drawn >= SCRIPTS_LATE
    }
}

/// À chaque image, jusqu'au premier tour. Les ressources et la fin de l'écran de chargement vivent dans les scripts du jeu : sans
/// eux, le joueur attendrait à 98 % sans fin.
fn script_check() {
    static DONE: AtomicBool = AtomicBool::new(false);
    static SILENCE: Mutex<Silence> = Mutex::new(Silence { last: None, drawn: Duration::ZERO });
    if DONE.load(Ordering::Relaxed) {
        return;
    }
    if !crate::layer::awaits_first_tick() {
        DONE.store(true, Ordering::Relaxed);
        return;
    }
    // Derrière une autre fenêtre, le jeu peut mettre ses scripts en pause.
    if layer_ready() && crate::overlay::pages::in_front() && lock(&SILENCE).frame(Instant::now()) {
        DONE.store(true, Ordering::Relaxed);
        without_scripts();
    }
}

/// Les scripts ne tourneront pas. Le lanceur le dit une fois le jeu fermé ; sans lanceur, le jeu le dit, et reste ouvert hors du serveur.
fn without_scripts() {
    let reason = macca_locales::text("macca.multiplayer.refusal.scripts");
    if let Some(link) = LINK.get() {
        link.give_up(reason);
    }
    let told = launcher_told();
    tracing::error!(target: "macca_bridge", told, "multiplayer: the world is there, but no script has run for {} s", SCRIPTS_LATE.as_secs());
    if told {
        close_game(Duration::ZERO);
        return;
    }
    crate::overlay::loadscreen::give_up();
    warn_player(reason.to_owned());
    // Pas sur le fil du jeu : il attend `macca-net`.
    let _ = std::thread::Builder::new().name("macca give up".into()).spawn(|| {
        if let Some(link) = LINK.get() {
            link.stop(Duration::from_millis(1500));
        }
    });
}

/// L'heure, en secondes.
fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Trois relances en dix minutes au plus : au-delà, recommencer ne sert à rien. Leurs heures sont gardées à côté du fichier de retour, que le lanceur retire avant chaque partie.
fn may_restart(return_file: &Path, now: u64) -> bool {
    let mut name = return_file.as_os_str().to_owned();
    name.push(".restarts");
    let path = PathBuf::from(name);
    let mut times: Vec<u64> = std::fs::read_to_string(&path).unwrap_or_default().lines().filter_map(|l| l.parse().ok()).filter(|t| now.saturating_sub(*t) < 600).collect();
    if times.len() >= 3 {
        return false;
    }
    times.push(now);
    write_then_rename(&path, &times.iter().map(|t| format!("{t}\n")).collect::<String>()).is_ok()
}

/// Les ressources du serveur peuvent démarrer : le jeu a rendu la main au joueur (`arrival.rs`). S'il ne le dit jamais, le monde du moteur, une demi-minute plus tard.
pub(crate) fn layer_ready() -> bool {
    const PATIENCE: std::time::Duration = std::time::Duration::from_secs(30);
    static WORLD: OnceLock<std::time::Instant> = OnceLock::new();
    static LATE: AtomicBool = AtomicBool::new(false);
    if crate::game::arrival::over() || LATE.load(Ordering::Relaxed) {
        return true;
    }
    if !crate::host_api::world_ready() || WORLD.get_or_init(std::time::Instant::now).elapsed() < PATIENCE {
        return false;
    }
    tracing::warn!(target: "macca_bridge", "multijoueur : le jeu n'a pas dit qu'il rend la main, 30 s après le monde ; les ressources démarrent quand même");
    LATE.store(true, Ordering::Relaxed);
    true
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
    if let (Some(path), Some(address), Some(key)) = (variable("MACCA_RETURN_FILE"), server_address(), server_key()) {
        let back = macca_link::return_path::Return::new(Kind::Other, &format!("{title} ({why})"), &address, &key.to_lowercase());
        if let Err(e) = macca_link::return_path::write(Path::new(&path), &back) {
            tracing::warn!(target: "macca_bridge", "multijoueur : {path} non écrit ({e})");
        }
    }
    warn_player(format!("{title}\n\n{}", macca_locales::format("macca.multiplayer.reason", &[&why])));
}

fn end_of_frame() {
    crate::stream::turn();
    crate::voice::turn();
    if let Some(l) = LINK.get() {
        l.image_end();
        say_console();
    }
}

/// Le jeu arrive à son écran d'accueil : `<MACCA_RETURN_FILE>.ready` pour le lanceur (il se cache), une fois.
fn ready_check() {
    if READY_WRITTEN.load(Ordering::Relaxed) || !crate::host_api::home_screen() {
        return;
    }
    READY_WRITTEN.store(true, Ordering::Relaxed);
    tell_launcher(".ready", "écran d'accueil", "");
}

/// Le serveur a accepté le joueur et ses fichiers sont là : `<MACCA_RETURN_FILE>.joined`, une fois. Le lanceur retient alors la clé de ce serveur.
fn say_joined() {
    static ONCE: AtomicBool = AtomicBool::new(false);
    if !ONCE.swap(true, Ordering::AcqRel) {
        tell_launcher(".joined", "entré sur le serveur", "");
    }
}

/// Le serveur dit si sa console web est ouverte à ce joueur, et son nom : `<MACCA_RETURN_FILE>.console`, avec son port, 0 si elle lui est fermée. Le lanceur en montre le bouton, et écrit ce nom à la place de l'adresse.
fn say_console() {
    use macca_resources::reserved::{console_port, heard, server_name};
    static TOLD: AtomicU32 = AtomicU32::new(0);
    static TRIES: AtomicU32 = AtomicU32::new(0);
    static LAST: Mutex<String> = Mutex::new(String::new());
    let now = heard();
    if now == TOLD.load(Ordering::Relaxed) {
        return;
    }
    let text = format!(", \"port\": {}, \"name\": {}", console_port().unwrap_or(0), macca_link::return_path::string(&server_name()));
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    // Un fichier que le lanceur lit au même instant refuse parfois l'écriture : trois essais, pas un de plus.
    if *last == text || tell_launcher(".console", "la console et le nom du serveur", &text) || TRIES.fetch_add(1, Ordering::Relaxed) >= 2 {
        *last = text;
        TOLD.store(now, Ordering::Relaxed);
        TRIES.store(0, Ordering::Relaxed);
    }
}

/// Un signe au lanceur : le fichier de retour, suivi de `suffix`, avec le numéro de ce processus, et `more`, d'autres champs. Faux : pas écrit.
fn tell_launcher(suffix: &str, what: &str, more: &str) -> bool {
    let Some(file) = RETURN_FILE.get() else { return true };
    let mut name = file.as_os_str().to_owned();
    name.push(suffix);
    let sign = PathBuf::from(name);
    let text = format!("{{\"format\": 2, \"pid\": {}{more}}}\n", std::process::id());
    let written = write_then_rename(&sign, &text);
    match &written {
        Ok(()) => tracing::info!(target: "macca_bridge", "multijoueur : {what}, dit au lanceur ({})", sign.display()),
        Err(e) => tracing::warn!(target: "macca_bridge", "multijoueur : {} non écrit ({e})", sign.display()),
    }
    written.is_ok()
}

/// Écrit d'abord à côté, puis renomme : le lanceur ne lit jamais un fichier à moitié écrit.
pub(crate) fn write_then_rename(path: &Path, text: &str) -> std::io::Result<()> {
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

/// Le panneau « Réseau » de la console F8 s'ouvre ou se ferme.
pub fn watch_network(on: bool) {
    if let Some(link) = LINK.get() {
        link.watch_network(on, crate::overlay::tools::network);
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

/// Ferme le jeu, une fois, hors du fil de la liaison : la fin du jeu l'arrête.
fn close_game(after: Duration) {
    static ONCE: AtomicBool = AtomicBool::new(false);
    if !ONCE.swap(true, Ordering::AcqRel) {
        let _ = std::thread::Builder::new().name("macca-bridge-quit".into()).spawn(move || {
            std::thread::sleep(after);
            crate::host_api::quit_game();
        });
    }
}

/// Le lanceur vit encore : il lira le fichier de retour. Un lanceur d'avant la 0.8.2 ne donne pas son numéro : on le croit là, comme avant.
fn launcher_there() -> bool {
    LAUNCHER.get().is_none_or(|p| !p.finished())
}

/// Le lanceur est là, et son fichier de retour est le nôtre : il dira la raison.
fn launcher_told() -> bool {
    launcher_there() && macca_link::return_path::launcher_knows(RETURN_FILE.get().map(PathBuf::as_path))
}

/// Refusé, renvoyé ou coupé : ce que le jeu montre au joueur, et dans combien de temps il se ferme. Le lanceur, qui a déjà sa suite dans le fichier de retour (`told`), dit la raison, redemande ou reconnecte. Ce qu'il
/// ne lira pas (aucun lanceur, fermé de force pendant la partie, un disque plein), personne d'autre ne le dirait : le jeu le dit, et reste ouvert. `None` : la partie continue.
fn ending(step: &Step, told: impl Fn() -> bool) -> Option<(Option<String>, Option<Duration>)> {
    let (Step::Refusal { kind, reason } | Step::Cut { kind, reason }) = step else { return None };
    Some(if !told() {
        (Some(format!("{}\n\n{}", refusal_text(*kind, reason), macca_locales::format("macca.multiplayer.reason", &[reason]))), None)
    } else if macca_link::return_path::is_build_refusal(*kind, reason) {
        // Le lanceur relance le build du serveur : le temps de le lire.
        (Some(macca_locales::text("macca.multiplayer.switch_build").to_owned()), Some(Duration::from_secs(3)))
    } else {
        (None, Some(Duration::ZERO))
    })
}

/// Chaque étape de la connexion.
fn on_step(step: &Step) {
    crate::overlay::loadscreen::step(step);
    if let Some((says, closes)) = ending(step, launcher_told)
        && let Step::Refusal { kind, reason } | Step::Cut { kind, reason } = step
    {
        let then = if closes.is_some() { " ; le jeu se ferme, le lanceur le dit" } else { "" };
        tracing::warn!(target: "macca_bridge", "multijoueur : {} ({reason}){then}", refusal_text(*kind, reason));
        says.into_iter().for_each(warn_player);
        closes.into_iter().for_each(close_game);
        return;
    }
    match step {
        Step::Download { .. } => {}
        other => {
            if matches!(other, Step::Ready { .. }) {
                say_joined();
            }
            tracing::info!(target: "macca_bridge", "multijoueur : {other:?}");
        }
    }
}

fn refusal_text(kind: Kind, reason: &str) -> &'static str {
    macca_locales::text(match kind {
        Kind::ContentKey => "macca.multiplayer.refusal.key",
        Kind::Version if reason.contains(macca_resources::game_version::REFUSAL) => "macca.multiplayer.refusal.game_version",
        Kind::Version if macca_link::return_path::server_is_ahead(reason) => "macca.multiplayer.refusal.version_game_older",
        Kind::Version => "macca.multiplayer.refusal.version_server_older",
        Kind::Unreachable => "macca.multiplayer.refusal.unreachable",
        Kind::Full => "macca.multiplayer.refusal.full",
        Kind::Kicked => "macca.multiplayer.refusal.kicked",
        Kind::Refused => "macca.multiplayer.refusal.refused",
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Renvoyé sans lanceur pour le dire, à la connexion comme en pleine partie : le jeu dit la raison et reste ouvert. Avec lui, il se ferme aussitôt et sans rien montrer, sauf pour un autre build.
    #[test]
    fn without_a_launcher_the_game_says_why_and_stays_open() {
        let reason = "Essai : cette porte est fermée".to_owned();
        for kind in [Kind::Refused, Kind::Kicked, Kind::Lost, Kind::Full] {
            for step in [Step::Refusal { kind, reason: reason.clone() }, Step::Cut { kind, reason: reason.clone() }] {
                let (says, closes) = ending(&step, || false).unwrap();
                assert!(says.is_some_and(|text| text.contains(&reason)) && closes.is_none(), "{step:?}");
                assert_eq!(ending(&step, || true), Some((None, Some(Duration::ZERO))), "{step:?}");
            }
        }
        let build = Step::Refusal { kind: Kind::Version, reason: format!("{}: essai", macca_link::return_path::BUILD_REFUSAL) };
        assert!(ending(&build, || true).is_some_and(|(says, closes)| says.is_some() && closes > Some(Duration::ZERO)));
        assert!(ending(&build, || false).is_some_and(|(says, closes)| says.is_some() && closes.is_none()));
        assert_eq!(ending(&Step::Ready { resources: 1, files: 1, bytes: 1 }, || panic!("rien n'a fini")), None);
    }

    /// Trente secondes à 60 images par seconde ; un gel ne compte pas.
    #[test]
    fn silent_scripts_are_given_up_after_thirty_seconds_of_frames() {
        let mut silence = Silence { last: None, drawn: Duration::ZERO };
        let mut now = Instant::now();
        assert!(!silence.frame(now));
        now += Duration::from_secs(600);
        assert!(!silence.frame(now), "one long frame is a freeze");
        let frame = Duration::from_micros(16_667);
        let frames = (1u32..).find(|_| {
            now += frame;
            silence.frame(now)
        });
        assert!(frames.is_some_and(|n| (29.0..=30.0).contains(&(frame * n).as_secs_f32())), "{frames:?}");
    }

    #[test]
    fn three_restarts_in_ten_minutes_at_most() {
        let file = std::env::temp_dir().join(format!("macca-restarts-{}.json", std::process::id()));
        let asked = [1000, 1060, 1120, 1180, 1590, 1661].map(|t| may_restart(&file, t));
        assert_eq!(asked, [true, true, true, false, false, true]);
        let _ = std::fs::remove_file(file.with_extension("json.restarts"));
    }

    /// Le dossier choisi par le joueur, s'il s'ouvre ; un disque débranché ou un chemin incomplet ne l'empêche pas d'entrer.
    #[test]
    fn the_files_go_where_the_player_wants() {
        let home = std::env::temp_dir().join(format!("macca-files-{}", std::process::id()));
        let (usual, chosen) = (home.join("objects"), home.join("ailleurs").join("Macca").join("objects"));
        assert_eq!(files_folder(&home, None), usual);
        assert_eq!(files_folder(&home, Some(chosen.clone())), chosen);
        assert!(chosen.read_dir().unwrap().next().is_none(), "rien n'y reste");
        std::fs::write(home.join("fichier"), b"").unwrap();
        for wrong in [home.join("fichier").join("Macca"), PathBuf::from("Macca")] {
            assert_eq!(files_folder(&home, Some(wrong)), usual);
        }
        std::fs::remove_dir_all(&home).unwrap();
    }
}
