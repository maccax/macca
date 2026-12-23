//! L'écran de chargement du multijoueur : par défaut le nôtre, intégré au pont (la liste de ce qui se
//! charge), ouvert dès le lancement ; celui du serveur à sa place dès l'arrivée de ses ressources, si l'une en déclare
//! un (`loadscreen`). Par-dessus le jeu et ses pages, sans prendre les entrées. Qui le ferme :
//! une ressource (`ShutdownLoadingScreen`, sauf `loadscreen_manual_shutdown 'yes'` ; `ShutdownLoadingScreenNui`)
//! ou le pont quand le jeu a fini son arrivée (la caméra près du joueur, au plus AUTO_CLOSE_MS après la couche prête),
//! et le son du jeu, s'il est coupé au départ, revient alors. La page reçoit :
//! `{"type":"loadingLog","code":…}` (connecting, downloading, resources, game, home, session, player, world, scripts,
//! spawn)
//! et `{"type":"loadingStep","step":"game"|"home"|"world"|"spawn"}`, avec la langue.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use macca_resources::ResourcePage;
use macca_resources::loadscreen::Loadscreen;
use macca_resources::scriptings::Catalog;
use macca_resources::source::{Files, Plain, Source};

use crate::host_api;

/// Notre écran : son nom de page dans macca-nui, ses fichiers.
const DEFAULT: &str = "macca-loading";
const DEFAULT_FILES: [(&str, &[u8]); 6] = [
    ("index.html", include_bytes!("../../loadscreen/index.html")),
    ("style.css", include_bytes!("../../loadscreen/style.css")),
    ("app.js", include_bytes!("../../loadscreen/app.js")),
    ("fonts/bowlbyone-regular.ttf", include_bytes!("../../loadscreen/fonts/BowlbyOne-Regular.ttf")),
    ("fonts/intertab-regular.ttf", include_bytes!("../../loadscreen/fonts/InterTab-Regular.ttf")),
    ("fonts/intertab-semibold.ttf", include_bytes!("../../loadscreen/fonts/InterTab-SemiBold.ttf")),
];

struct DefaultFiles;

impl Files for DefaultFiles {
    fn resources(&self) -> Vec<String> {
        vec![DEFAULT.to_owned()]
    }

    fn paths(&self, _resource: &str) -> Vec<String> {
        DEFAULT_FILES.iter().map(|(p, _)| (*p).to_owned()).collect()
    }

    fn read(&self, resource: &str, path: &str) -> Result<Option<Plain>, String> {
        Ok((resource == DEFAULT)
            .then(|| DEFAULT_FILES.iter().find(|(p, _)| p.eq_ignore_ascii_case(path)))
            .flatten()
            .map(|(_, bytes)| Plain::new(bytes.to_vec())))
    }
}

fn default_page() -> ResourcePage {
    ResourcePage {
        resource: DEFAULT.to_owned(),
        folder: PathBuf::new(),
        input: "index.html".to_owned(),
        files: DEFAULT_FILES.iter().map(|(p, _)| (*p).to_owned()).collect(),
        source: Source::Memory(Arc::new(DefaultFiles)),
    }
}

struct Shown {
    resource: String,
    manual: bool,
    step: &'static str,
    /// Les lignes dites (le code et ses champs en JSON), rejouées pour l'écran du serveur.
    log: Vec<String>,
    /// Les étapes du jeu déjà dites.
    session: bool,
    player: bool,
    /// Un appui du clavier ou de la souris à l'écran d'accueil du jeu : le monde se charge.
    home_left: bool,
}

static SHOWN: Mutex<Option<Shown>> = Mutex::new(None);
static WATCHING: AtomicBool = AtomicBool::new(false);
/// L'écran est fermé : le son est rendu.
/// Le joueur attend que le serveur l'admette : l'écran reste.
static HELD: AtomicBool = AtomicBool::new(false);
static REVEALED: AtomicBool = AtomicBool::new(false);
/// L'écran d'accueil du jeu est sauté (`MACCA_START_SKIP_HOME`) : pas d'étape « home ».
static HOME_SKIPPED: AtomicBool = AtomicBool::new(false);
/// La fermeture par le pont : posée une fois, la couche prête ; depuis quand la caméra est près du joueur.
static AUTO_CLOSE: std::sync::Once = std::sync::Once::new();
static AUTO_SINCE: Mutex<Option<(std::time::Instant, Option<std::time::Instant>)>> = Mutex::new(None);
/// La caméra à moins de tant du joueur, depuis tant : l'arrivée du jeu est finie (sa caméra flottante, ou une ressource qui
/// le déplace). Au plus tant après la couche prête : personne ne reste au chargement.
const AUTO_NEAR_M: f32 = 30.0;
const AUTO_STEADY_MS: u128 = 1000;
const AUTO_CLOSE_MS: u128 = 30_000;

fn lock() -> MutexGuard<'static, Option<Shown>> {
    SHOWN.lock().unwrap_or_else(|e| e.into_inner())
}

fn say(t: &str) {
    tracing::info!(target: "macca_bridge", "écran de chargement : {t}");
    macca_resources::console::add(&format!("[loadscreen] {t}"));
}

fn language() -> &'static str {
    macca_locales::selected_tag().unwrap_or("en")
}

/// Au lancement du multijoueur : notre écran, jusqu'à l'arrivée des ressources du serveur.
pub fn open_default(home_skipped: bool) {
    HOME_SKIPPED.store(home_skipped, Ordering::Release);
    super::pages::open_loadscreen(&default_page());
    say("par défaut ouvert");
    *lock() = Some(Shown {
        resource: DEFAULT.to_owned(),
        manual: false,
        step: "",
        log: Vec::new(),
        session: false,
        player: false,
        home_left: false,
    });
    log_line("game", "");
    watch_start();
}

/// À l'arrivée des ressources du serveur : le sien à la place du nôtre, s'il en déclare un.
pub fn open(catalog: &Catalog) {
    let (found, notes) = Loadscreen::of(catalog);
    for n in &notes {
        say(n);
    }
    let Some(l) = found else {
        say("le serveur n'en déclare pas : le nôtre reste");
        return;
    };
    let mut shown = lock();
    let Some(s) = shown.as_mut() else { return };
    super::pages::open_loadscreen(&l.page);
    say(&format!("{} ouvert{}", l.page.resource, if l.manual { ", fermé par sa ressource" } else { "" }));
    s.resource = l.page.resource;
    s.manual = l.manual;
    for line in &s.log {
        super::pages::loadscreen_message(&s.resource, line);
    }
    if !s.step.is_empty() {
        tell(&s.resource, s.step);
    }
}

/// Une étape de la connexion au serveur.
pub fn step(step: &macca_link::frames::Step) {
    use macca_link::frames::Step;
    match step {
        Step::Connection { address } => log_line("connecting", &format!(r#","address":{}"#, json_text(address))),
        Step::Download { received_bytes, total_bytes, .. } if *total_bytes > 0 => {
            log_line("downloading", &format!(r#","received":{received_bytes},"total":{total_bytes}"#));
        }
        Step::Ready { resources, bytes, .. } => log_line("resources", &format!(r#","count":{resources},"bytes":{bytes}"#)),
        _ => {}
    }
}

/// Le serveur fait patienter le joueur à l'entrée (`playerConnecting`) : son texte sur l'écran, gardé jusqu'à l'admission (`None`).
pub fn server_waits(text: Option<&str>) {
    let waited = HELD.swap(text.is_some(), Ordering::AcqRel);
    match text {
        Some(text) => {
            if !waited {
                say("gardé : le serveur fait patienter le joueur");
            }
            log_line("waiting", &format!(r#","text":{}"#, json_text(text)));
        }
        None if waited => {
            say("le joueur est admis");
            // Les 30 s au plus comptent depuis l'admission.
            if let Some(since) = AUTO_SINCE.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                *since = (std::time::Instant::now(), None);
            }
            log_line("spawn", "");
        }
        None => {}
    }
}

fn json_text(t: &str) -> String {
    let value = macca_resources::ScriptValue::text(t);
    macca_resources::json::encode(&value, macca_resources::json::Options::default()).unwrap_or_else(|_| "\"\"".to_owned())
}

/// Une ligne de ce qui se charge : son code, et ses champs déjà en JSON (`,"clé":valeur`).
fn log_line(code: &str, fields: &str) {
    let line = format!(r#"{{"type":"loadingLog","code":"{code}"{fields},"language":"{}"}}"#, language());
    let mut shown = lock();
    let Some(s) = shown.as_mut() else { return };
    super::pages::loadscreen_message(&s.resource, &line);
    // Le téléchargement et l'attente remplacent leur ligne.
    if matches!(code, "downloading" | "waiting") && s.log.last().is_some_and(|l| l.contains(&format!(r#""code":"{code}""#))) {
        s.log.pop();
    }
    s.log.push(line);
}

/// Le suivi du départ à chaque image. Une fois.
pub fn watch_start() {
    if !WATCHING.swap(true, Ordering::AcqRel) {
        crate::engine::every_frame(watch);
        // Sur un fil à part : le jeu, retenu à la fin de la préparation des shaders, ne fait plus ses images.
        let _ = std::thread::Builder::new().name("macca loadscreen window".into()).spawn(watch_window);
    }
}

/// Pendant la préparation des shaders, la barre reste à 0 ; au retour de la fenêtre du jeu, elle remonte jusqu'à l'avancée.
/// Toutes les 50 ms, jusqu'à la fermeture de l'écran.
fn watch_window() {
    let mut was_off = false;
    let mut turn = 0u32;
    while !REVEALED.load(Ordering::Acquire) {
        let off = game_window_off_screen();
        // Tant qu'elle attend, redit toutes les 500 ms : la page peut s'ouvrir après le premier envoi.
        let again = off && turn.is_multiple_of(10);
        if (off != was_off || again)
            && let Some(s) = lock().as_ref()
        {
            let kind = if off { "gameWindowHidden" } else { "gameWindowShown" };
            super::pages::loadscreen_message(&s.resource, &format!(r#"{{"type":"{kind}"}}"#));
            if off != was_off {
                tracing::info!(target: "macca_bridge", "écran de chargement : fenêtre du jeu {}", if off { "hors de l'écran, la barre attend" } else { "ouverte, la barre remonte" });
            }
            was_off = off;
        }
        turn = turn.wrapping_add(1);
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// Le départ est fini : le son revient.
fn reveal() {
    if !REVEALED.swap(true, Ordering::AcqRel) {
        crate::game::start_media::release_sound();
    }
}

/// La fenêtre du jeu attend hors de l'écran, derrière la fenêtre de préparation des shaders du moteur.
fn game_window_off_screen() -> bool {
    let hwnd = host_api::game_window();
    if hwnd == 0 {
        return false;
    }
    let mut place: windows_sys::Win32::Foundation::RECT = unsafe { std::mem::zeroed() };
    // SAFETY : la fenêtre du jeu, prêtée par le moteur ; seule sa place est lue.
    let read = unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect(hwnd as _, &mut place) } != 0;
    read && place.left <= -30000
}

/// À chaque image : ce qui se charge, dit à la page quand ça change.
fn watch() {
    if REVEALED.load(Ordering::Acquire) {
        return;
    }
    let (session, player) = crate::game::start_media::start_state();
    let ready = crate::multiplayer::layer_ready();
    let mut lines = Vec::new();
    {
        let mut shown = lock();
        let Some(s) = shown.as_mut() else { return };
        let step = if ready {
            "spawn"
        } else if s.home_left || HOME_SKIPPED.load(Ordering::Acquire) || session {
            "world"
        } else if host_api::home_screen() {
            "home"
        } else {
            "game"
        };
        if session && !s.session {
            s.session = true;
            lines.push("session");
        }
        if player && !s.player {
            s.player = true;
            lines.push("player");
        }
        if step != s.step {
            match step {
                "spawn" => {
                    lines.extend(["world", "scripts", "spawn"]);
                    // Plus de ressource d'apparition par défaut : le pont ferme l'écran quand le jeu a fini.
                    AUTO_CLOSE.call_once(|| {
                        *AUTO_SINCE.lock().unwrap_or_else(|e| e.into_inner()) = Some((std::time::Instant::now(), None));
                        crate::script::every_turn(auto_close);
                    });
                }
                "home" => lines.push("home"),
                _ => {}
            }
            s.step = step;
            tell(&s.resource, step);
        }
    }
    for code in lines {
        log_line(code, "");
    }
}

/// Sur le fil de script, la couche prête : l'écran se ferme quand la caméra du jeu a rejoint le joueur, sauf s'il attend sa
/// ressource (`loadscreen_manual_shutdown 'yes'`) ou qu'une ressource l'a déjà fermé.
fn auto_close() {
    if REVEALED.load(Ordering::Acquire) {
        return;
    }
    let Some((ready_at, near_since)) = *AUTO_SINCE.lock().unwrap_or_else(|e| e.into_inner()) else { return };
    if HELD.load(Ordering::Acquire) {
        return;
    }
    if lock().as_ref().is_none_or(|s| s.manual) {
        return;
    }
    let near = crate::game::player_ped()
        .and_then(crate::game::coords)
        .zip(crate::game::gameplay_camera().map(|(at, _)| at))
        .is_some_and(|(p, c)| (p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) + (p[2] - c[2]).powi(2) < AUTO_NEAR_M * AUTO_NEAR_M);
    let now = std::time::Instant::now();
    let near_since = if near { Some(near_since.unwrap_or(now)) } else { None };
    *AUTO_SINCE.lock().unwrap_or_else(|e| e.into_inner()) = Some((ready_at, near_since));
    let steady = near_since.is_some_and(|t| now.duration_since(t).as_millis() >= AUTO_STEADY_MS);
    let late = now.duration_since(ready_at).as_millis() >= AUTO_CLOSE_MS;
    if steady || late {
        say(if steady { "fermé par le pont : le joueur est arrivé" } else { "fermé par le pont : 30 s après la couche prête" });
        close_by_bridge();
    }
}

/// Comme `ShutdownLoadingScreen` d'une ressource.
fn close_by_bridge() {
    let mut shown = lock();
    let Some(s) = shown.as_ref() else { return };
    super::pages::close_loadscreen(&s.resource);
    *shown = None;
    drop(shown);
    reveal();
}

fn tell(resource: &str, step: &str) {
    super::pages::loadscreen_message(resource, &format!(r#"{{"type":"loadingStep","step":"{step}","language":"{}"}}"#, language()));
}

/// Une entrée de la fenêtre : à l'écran d'accueil, l'appui qui le passe.
pub fn input(kind: u32) {
    if kind != host_api::KEY_DOWN && kind != host_api::BUTTON_DOWN {
        return;
    }
    if let Some(s) = lock().as_mut()
        && s.step == "home"
    {
        s.home_left = true;
    }
}

/// Est-il à l'écran ?
pub fn shown() -> bool {
    lock().is_some()
}

/// `forced` (`ShutdownLoadingScreenNui`) : toujours ; sinon (`ShutdownLoadingScreen`), sauf s'il attend sa ressource.
pub fn close(forced: bool) {
    let mut shown = lock();
    let Some(s) = shown.as_ref() else { return };
    if s.manual && !forced {
        return;
    }
    super::pages::close_loadscreen(&s.resource);
    say(if forced { "fermé par ShutdownLoadingScreenNui" } else { "fermé par ShutdownLoadingScreen" });
    *shown = None;
    reveal();
}

/// `SendLoadingScreenMessage` ; faux s'il n'est plus là.
pub fn message(json: &str) -> bool {
    match lock().as_ref() {
        Some(s) => {
            super::pages::loadscreen_message(&s.resource, json);
            true
        }
        None => false,
    }
}
