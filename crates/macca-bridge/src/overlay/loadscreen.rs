//! L'écran de chargement du multijoueur : par défaut le nôtre, intégré au pont (la liste de ce qui se
//! charge), ouvert dès le lancement ; celui du serveur à sa place dès l'arrivée de ses ressources, si l'une en déclare
//! un (`loadscreen`). Par-dessus le jeu et ses pages, sans prendre les entrées. Qui le ferme :
//! une ressource (`ShutdownLoadingScreen`, sauf `loadscreen_manual_shutdown 'yes'` ; `ShutdownLoadingScreenNui`)
//! ou le pont quand le jeu a fini son arrivée (sa caméra près du joueur, et c'est elle qu'on voit ; au plus AUTO_CLOSE_MS après la couche prête),
//! et le son du jeu, s'il est coupé au départ, revient alors. La page reçoit :
//! `{"type":"loadingLog","code":…}` (connecting, downloading, resources, game, home, session, player, world, scripts,
//! spawn)
//! `{"type":"loadingStep","step":"game"|"home"|"world"|"spawn"}`, avec la langue,
//! et cinq fois par seconde `{"type":"loadingProgress","fraction":0.42}`, où en est le départ (`pace.rs`).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::Instant;

use macca_resources::ResourcePage;
use macca_resources::loadscreen::Loadscreen;
use macca_resources::scriptings::Catalog;
use macca_resources::source::{Files, Plain, Source};

use crate::host_api;

/// Notre écran : son nom de page dans macca-nui, ses fichiers.
const DEFAULT: &str = "macca-loading";
const TITLE_FONT: &str = "fonts/title.ttf";
const DEFAULT_FILES: [(&str, &[u8]); 8] = [
    ("index.html", include_bytes!("../../loadscreen/index.html")),
    ("style.css", include_bytes!("../../loadscreen/style.css")),
    ("app.js", include_bytes!("../../loadscreen/app.js")),
    ("texts.js", include_bytes!("../../loadscreen/texts.js")),
    ("art.webp", include_bytes!("../../loadscreen/art.webp")),
    (TITLE_FONT, include_bytes!("../../loadscreen/fonts/BarlowCondensed-ExtraBold.ttf")),
    ("fonts/poppins-regular.ttf", include_bytes!("../../loadscreen/fonts/Poppins-Regular.ttf")),
    ("fonts/poppins-medium.ttf", include_bytes!("../../loadscreen/fonts/Poppins-Medium.ttf")),
];

/// Le titre dans la police du jeu, si Macca l'a prise chez le joueur : `game-art`, à côté du pont.
fn game_title() -> Option<Vec<u8>> {
    std::fs::read(crate::multiplayer::dll_folder()?.join("game-art").join("gta_art_deco_condensed_heavy.ttf")).ok()
}

struct DefaultFiles;

impl Files for DefaultFiles {
    fn resources(&self) -> Vec<String> {
        vec![DEFAULT.to_owned()]
    }

    fn paths(&self, _resource: &str) -> Vec<String> {
        DEFAULT_FILES.iter().map(|(p, _)| (*p).to_owned()).collect()
    }

    fn read(&self, resource: &str, path: &str) -> Result<Option<Plain>, String> {
        let ours = (resource == DEFAULT).then(|| DEFAULT_FILES.iter().find(|(p, _)| p.eq_ignore_ascii_case(path))).flatten();
        Ok(ours.map(|(p, bytes)| Plain::new((*p == TITLE_FONT).then(game_title).flatten().unwrap_or_else(|| bytes.to_vec()))))
    }
}

fn default_page() -> ResourcePage {
    ResourcePage {
        resource: DEFAULT.to_owned(),
        folder: PathBuf::new(),
        input: "index.html".to_owned(),
        files: DEFAULT_FILES.iter().map(|(p, _)| (*p).to_owned()).collect(),
        hosts: Vec::new(),
        media_hosts: None,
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
/// Le personnage reste adossé à un mur cinq secondes, sous une autre caméra, avant que le joueur n'ait la main (vu en jeu le 01/01/2027) : l'écran attend la bonne, mais pas plus que cela. Une
/// ressource peut avoir pris la caméra dès son départ.
const AUTO_SEEN_MS: u128 = 6_000;

/// L'écran peut-il se fermer ? La caméra du jeu est près du joueur depuis `near` ms, on la voit ou non, la couche est prête depuis `waited` ms.
fn arrived(near: Option<u128>, seen: bool, waited: u128) -> bool {
    near.is_some_and(|ms| ms >= AUTO_STEADY_MS) && (seen || waited >= AUTO_SEEN_MS)
}

/// Le départ en cours : depuis quand il compte, ce qu'il devrait durer, le téléchargement (reçu, total), et le fichier des durées.
static SINCE: Mutex<Option<Instant>> = Mutex::new(None);
static EXPECTED_MS: AtomicU64 = AtomicU64::new(0);
static DOWNLOAD: Mutex<Option<(u64, u64)>> = Mutex::new(None);
static TIMES: OnceLock<PathBuf> = OnceLock::new();
/// Le serveur a fait patienter le joueur : ce départ ne dit rien du PC.
static WAITED: AtomicBool = AtomicBool::new(false);

fn lock() -> MutexGuard<'static, Option<Shown>> {
    SHOWN.lock().unwrap_or_else(|e| e.into_inner())
}

fn say(t: &str) {
    tracing::info!(target: "macca_bridge", "écran de chargement : {t}");
    macca_resources::console::add(&format!("[loadscreen] {t}"));
}

/// Celle du joueur, même si nos textes ne l'ont pas : la page d'un serveur peut l'avoir.
fn language() -> &'static str {
    macca_locales::player_language()
}

/// Au lancement du multijoueur : notre écran, jusqu'à l'arrivée des ressources du serveur. `home` : notre dossier, où se garde la durée des départs.
pub fn open_default(home_skipped: bool, home: &Path) {
    HOME_SKIPPED.store(home_skipped, Ordering::Release);
    let times = TIMES.get_or_init(|| home.join("start-times.txt"));
    EXPECTED_MS.store(super::pace::expected(times), Ordering::Release);
    *SINCE.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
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
            *DOWNLOAD.lock().unwrap_or_else(|e| e.into_inner()) = Some((*received_bytes, *total_bytes));
            log_line("downloading", &format!(r#","received":{received_bytes},"total":{total_bytes}"#));
        }
        Step::Ready { resources, bytes, .. } => {
            *DOWNLOAD.lock().unwrap_or_else(|e| e.into_inner()) = None;
            log_line("resources", &format!(r#","count":{resources},"bytes":{bytes}"#));
        }
        _ => {}
    }
}

/// Le serveur fait patienter le joueur à l'entrée (`playerConnecting`) : son texte sur l'écran, gardé jusqu'à l'admission (`None`).
pub fn server_waits(text: Option<&str>) {
    let waited = HELD.swap(text.is_some(), Ordering::AcqRel);
    match text {
        Some(text) => {
            WAITED.store(true, Ordering::Release);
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

/// Pendant la préparation des shaders, la barre reste à 0 ; elle part au retour de la fenêtre du jeu. Toutes les 50 ms, jusqu'à
/// la fermeture de l'écran ; son avancée, toutes les 200.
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
        if off {
            *SINCE.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
        }
        if turn.is_multiple_of(4)
            && let Some(elapsed) = elapsed_ms()
            && let Some(s) = lock().as_ref()
        {
            let download = *DOWNLOAD.lock().unwrap_or_else(|e| e.into_inner());
            let fraction = if off { 0.0 } else { super::pace::fraction(elapsed, EXPECTED_MS.load(Ordering::Acquire), download) };
            super::pages::loadscreen_message(&s.resource, &format!(r#"{{"type":"loadingProgress","fraction":{fraction:.3}}}"#));
        }
        turn = turn.wrapping_add(1);
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// Depuis combien de temps ce départ compte.
fn elapsed_ms() -> Option<u64> {
    SINCE.lock().unwrap_or_else(|e| e.into_inner()).map(|t| t.elapsed().as_millis() as u64)
}

/// La durée de ce départ quand la couche est prête, tant que l'écran n'est pas fermé (0 : pas encore, ou déjà notée).
static READY_MS: AtomicU64 = AtomicU64::new(0);

/// L'écran se ferme : ce départ sert à prévoir le suivant. Fermé parce que le joueur a la main, il compte en entier ; sinon jusqu'à la couche prête, car un joueur peut choisir son
/// personnage pendant deux minutes.
fn note_pace(whole: bool) {
    let ready = READY_MS.swap(0, Ordering::AcqRel);
    if ready == 0 {
        return;
    }
    let (ms, Some(times)) = (elapsed_ms().filter(|_| whole).unwrap_or(ready), TIMES.get()) else { return };
    let expected = EXPECTED_MS.load(Ordering::Acquire);
    tracing::info!(target: "macca_bridge", "écran de chargement : ce départ a pris {ms} ms, {expected} attendues");
    if !WAITED.load(Ordering::Acquire)
        && let Err(e) = super::pace::note(times, ms)
    {
        tracing::warn!(target: "macca_bridge", "écran de chargement : {} non écrit ({e})", times.display());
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
    // L'écran d'accueil atteint et sauté : la partie se charge, presque jusqu'à l'arrivée.
    let session = session || HOME_SKIPPED.load(Ordering::Acquire) && host_api::home_screen();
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
                    READY_MS.store(elapsed_ms().unwrap_or(0), Ordering::Release);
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
        say(&format!("étape {code}"));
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
    let waited = now.duration_since(ready_at).as_millis();
    let steady = arrived(near_since.map(|t| now.duration_since(t).as_millis()), crate::game::gameplay_camera_shown(), waited);
    let late = waited >= AUTO_CLOSE_MS;
    if steady || late {
        say(if steady { "fermé par le pont : le joueur est arrivé" } else { "fermé par le pont : 30 s après la couche prête" });
        note_pace(steady);
        close_by_bridge();
    }
}

/// Aucun script ne tournera, ni celui d'une ressource ni `auto_close` : rien d'autre ne fermerait l'écran.
pub fn give_up() {
    say("closed by the bridge: the scripts do not run");
    note_pace(false);
    close_by_bridge();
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

/// La cadence où il se peint, s'il est à l'écran : soixante pour celui d'un serveur ; trente pour le nôtre, aux mouvements lents, qui laisse le processeur au jeu qui charge.
pub fn rate() -> Option<u32> {
    lock().as_ref().map(|s| if s.resource == DEFAULT { 30 } else { 60 })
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
    note_pace(false);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn ours(path: &str) -> String {
        String::from_utf8_lossy(&DefaultFiles.read(DEFAULT, path).unwrap().unwrap_or_else(|| panic!("{path} manque"))).into_owned()
    }

    /// Le joueur voit le jeu quand il peut jouer ; une ressource qui a pris la caméra ne le retient pas.
    #[test]
    fn the_screen_closes_on_a_camera_the_player_sees() {
        assert!(!arrived(None, true, 20_000), "la caméra est encore loin");
        assert!(!arrived(Some(AUTO_STEADY_MS - 1), true, 2_000) && arrived(Some(AUTO_STEADY_MS), true, 2_000));
        assert!(!arrived(Some(4_000), false, AUTO_SEEN_MS - 1) && arrived(Some(4_000), false, AUTO_SEEN_MS));
    }

    /// Une langue du lanceur sans ses textes s'afficherait en anglais.
    #[test]
    fn our_screen_speaks_every_language_of_the_launcher() {
        let texts = ours("texts.js");
        let mut spoken = 0;
        // Celles que propose le lanceur.
        const LANGUAGES: &str = "ar cs da de en es fi fr hu id it ja ko nb nl pl pt ro ru sv th tr uk zh-Hans zh-Hant";
        for name in LANGUAGES.split(' ') {
            let line = texts.lines().find(|l| l.trim_start().trim_start_matches('"').strip_prefix(name).is_some_and(|l| l.trim_start_matches('"').starts_with(": {")));
            let line = line.unwrap_or_else(|| panic!("{name} : pas de textes"));
            for text in ["tagline", "connecting", "downloading", "resources", "game", "home", "session", "player", "world", "scripts", "waiting", "spawn"] {
                assert!(line.contains(&format!("{text}: \"")), "{name} : {text} manque");
            }
            assert!(["{a}", "{r}", "{t}", "{n}"].iter().all(|hole| line.contains(hole)), "{name} : un trou manque");
            spoken += 1;
        }
        assert!(spoken >= 25, "{spoken} langues");
    }

    /// Ce que la page demande est dans la DLL : un fichier oublié ne se verrait qu'en jeu.
    #[test]
    fn our_screen_has_all_its_files() {
        let pages = ["index.html", "style.css"].map(ours).concat();
        let asked: Vec<&str> = ["src=\"", "href=\"", "url(\""].iter().flat_map(|mark| pages.split(mark).skip(1)).filter_map(|rest| rest.split('"').next()).collect();
        assert!(asked.len() >= 6, "{asked:?}");
        for path in asked {
            assert!(DefaultFiles.read(DEFAULT, path).unwrap().is_some(), "{path} manque");
        }
    }
}
