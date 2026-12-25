//! Les pages web (NUI) des ressources : à la première page ouverte, le pont lance `macca-nui.exe` (Chromium hors écran,
//! sans fenêtre, à côté de la DLL) et lui parle par son entrée et sa sortie, une ligne JSON par ordre ou événement
//! (protocole dans `apps/macca-nui/src/lib.rs`). Le programme peint les pages dans une mémoire partagée, que le pont
//! prête au moteur sous ses panneaux ; les rappels des pages vont à la couche. Rien ici ne bloque le fil du jeu.

use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use macca_resources::json::{Options, decode, encode};
use macca_resources::{ResourcePage, ScriptValue};

use crate::host_api;

/// Ce qui part au programme : une ligne d'ordre, ou la page d'une ressource reçue en mémoire, dont le fil des ordres
/// lit et passe les fichiers avant de l'ouvrir (vrai : l'écran de chargement).
enum Send_ {
    Line(String),
    Page(ResourcePage, u32, u32, bool),
    Messages(Vec<Message>),
}

/// Un message d'un script à sa page : la ressource, son JSON, et si c'est pour l'écran de chargement.
type Message = (String, String, bool);

/// Les messages de cette image. Ils partent ensemble à sa fin ([`flush`]) : un seul réveil du fil des ordres, qui fait lui-même leurs lignes.
static MESSAGES: Mutex<Vec<Message>> = Mutex::new(Vec::new());

static ORDERS: OnceLock<Sender<Send_>> = OnceLock::new();
/// Le programme tourne ; faux avant, et pour de bon s'il n'a pu être lancé ou s'est arrêté.
static RUNNING: AtomicBool = AtomicBool::new(false);
/// La forme du pointeur voulue par la page qui a la souris.
static CURSOR: AtomicU8 = AtomicU8::new(host_api::CURSOR_ARROW);

/// Les pages qui ont demandé le focus, la plus récente à la fin : la ressource, le clavier, la souris.
static FOCUS: Mutex<Vec<(String, bool, bool)>> = Mutex::new(Vec::new());
/// Les ressources dont le jeu garde les entrées pendant leur focus (`SetNuiFocusKeepInput`).
static KEEP: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Les pages ouvertes, pour les rouvrir ; et celles que sert l'outil qui les construit sur ce PC (`nuidev`), avec son adresse.
static OPENED: Mutex<Vec<ResourcePage>> = Mutex::new(Vec::new());
static BUILT: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

/// Les ressources démarrées qui n'ont pas de page, avec leurs fichiers déclarés : les pages des autres peuvent les montrer.
static LENT: Mutex<Vec<Arc<ResourcePage>>> = Mutex::new(Vec::new());

/// La saisie d'un texte demandée par un script, dans la page de base : elle prend le focus comme une page, par-dessus toutes les autres
/// (« @ » : aucune ressource ne peut porter ce nom).
const TYPING: &str = "@typing";
/// Le programme ne s'est pas lancé, ou s'est arrêté : plus rien à demander.
static GONE: AtomicBool = AtomicBool::new(false);

/// Le panneau « Pages » de la console est ouvert : le programme mesure ce que prend chacune.
static MEASURED: AtomicBool = AtomicBool::new(false);

/// Les touches des menus en liste (Retour arrière, Tab, Entrée, Alt, Échap, les flèches, F, F6, Alt gauche) : une
/// page qui laisse ses entrées au jeu les garde pour elle.
const MENU_KEYS: [u16; 12] = [0x08, 0x09, 0x0d, 0x12, 0x1b, 0x25, 0x26, 0x27, 0x28, 0x46, 0x75, 0xa4];

pub(super) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn text(t: &str) -> ScriptValue {
    ScriptValue::text(t)
}

fn int(n: i64) -> ScriptValue {
    ScriptValue::Integer(n)
}

/// Une ligne JSON : un objet aux champs dans cet ordre.
fn line(fields: Vec<(&str, ScriptValue)>) -> String {
    let object = ScriptValue::Table(fields.into_iter().map(|(k, v)| (text(k), v)).collect());
    encode(&object, Options::default()).unwrap_or_default()
}

fn send(t: String) {
    send_to_program(Send_::Line(t));
}

fn send_to_program(what: Send_) {
    let orders = ORDERS.get_or_init(|| {
        let (to, from) = channel::<Send_>();
        let _ = std::thread::Builder::new().name("macca-nui orders".into()).spawn(move || drive(from));
        to
    });
    // Les messages d'avant cet ordre arrivent avant lui.
    let before = std::mem::take(&mut *lock(&MESSAGES));
    if !before.is_empty() {
        let _ = orders.send(Send_::Messages(before));
    }
    let _ = orders.send(what);
}

/// La cadence où les pages se peignent : relevée sur le jeu, un peu au-dessus. Une page peinte deux fois entre deux images du jeu
/// coûte sans se voir : environ 4 ms par image du jeu pour un cœur pris. Le minimum était à 30, presque deux dessins par image
/// pour un jeu à 17. Une page qui a le clavier ou la souris garde la plus haute : à 30, la surbrillance d'un menu traînait.
/// L'écran de chargement a la sienne (`loadscreen::rate`) : le jeu avance alors par à-coups.
struct Rate {
    since: Instant,
    frames: u32,
    given: u32,
}

const RATES: std::ops::RangeInclusive<u32> = 10..=60;
static RATE: Mutex<Option<Rate>> = Mutex::new(None);

/// La cadence des pages pour un jeu à `game` images par seconde : elle monte tout de suite, et ne baisse que de cinq au moins.
fn page_rate(game: f32, given: u32) -> u32 {
    let wanted = ((game * 1.1).ceil() as u32).clamp(*RATES.start(), *RATES.end());
    if wanted > given || wanted + 5 <= given { wanted } else { given }
}

/// À chaque image ; la cadence se relit toutes les deux secondes.
fn follow_rate() {
    if !RUNNING.load(Ordering::Acquire) {
        return;
    }
    let mut rate = lock(&RATE);
    let r = rate.get_or_insert_with(|| Rate { since: Instant::now(), frames: 0, given: *RATES.end() });
    r.frames += 1;
    let seconds = r.since.elapsed().as_secs_f32();
    let fixed = if lock(&FOCUS).is_empty() { super::loadscreen::rate() } else { Some(*RATES.end()) };
    if seconds < 2.0 && fixed.is_none_or(|f| f == r.given) {
        return;
    }
    let wanted = fixed.unwrap_or_else(|| page_rate(r.frames as f32 / seconds, r.given));
    let changed = std::mem::replace(&mut r.given, wanted) != wanted;
    (r.since, r.frames) = (Instant::now(), 0);
    if changed {
        send(line(vec![("command", text("rate")), ("fps", int(wanted.into()))]));
    }
}

/// La manette va à la page qui a le focus (pas à la saisie d'un texte, qui a la sienne : [`pad`]).
fn follow_gamepad() {
    let page = lock(&FOCUS).last().map(|(r, _, _)| r.clone()).filter(|r| r != TYPING);
    for (page, s) in super::gamepad::follow(page.as_deref()) {
        let state = [i64::from(s.buttons)].into_iter().chain(s.axes.map(i64::from)).chain(s.triggers.map(i64::from)).map(int).collect();
        send(line(vec![("command", text("gamepad")), ("resource", text(&page)), ("state", ScriptValue::List(state))]));
    }
}

/// La fin d'une image : ses messages partent.
pub fn flush() {
    follow_setting();
    follow_rate();
    follow_gamepad();
    let Some(orders) = ORDERS.get() else { return };
    let all = std::mem::take(&mut *lock(&MESSAGES));
    if !all.is_empty() {
        let _ = orders.send(Send_::Messages(all));
    }
}

fn message_line((resource, json, loadscreen): &Message) -> String {
    let mut fields = vec![("command", text("message")), ("resource", text(resource)), ("json", text(json))];
    if *loadscreen {
        fields.push(("loadscreen", ScriptValue::Boolean(true)));
    }
    line(fields)
}

/// Des octets en base 64 (l'alphabet standard, avec `=`).
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut t = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for block in bytes.chunks(3) {
        let n = (u32::from(block[0]) << 16) | (u32::from(block.get(1).copied().unwrap_or(0)) << 8) | u32::from(block.get(2).copied().unwrap_or(0));
        for i in 0..4 {
            t.push(if i <= block.len() { ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    t
}

/// Les lignes d'une page reçue en mémoire : ses fichiers (lus dans la mémoire de la couche), puis l'ordre de l'ouvrir.
fn page_lines(page: &ResourcePage, width: u32, height: u32, loadscreen: bool) -> Vec<String> {
    let mut lines = Vec::with_capacity(page.files.len() + 1);
    for path in &page.files {
        let Some(content) = page.read(path) else {
            say(&format!("page de {} : {path} n'a pas été reçu du serveur", page.resource));
            continue;
        };
        lines.push(line(vec![
            ("command", text("file")),
            ("resource", text(&page.resource)),
            ("path", text(path)),
            ("base64", text(&base64(&content))),
        ]));
    }
    lines.push(open_line(page, width, height, true, loadscreen));
    lines
}

fn open_line(page: &ResourcePage, width: u32, height: u32, memory: bool, loadscreen: bool) -> String {
    let list = |all: &[String]| ScriptValue::List(all.iter().map(|t| text(t)).collect());
    let mut fields = vec![
        ("command", text("open")),
        ("resource", text(&page.resource)),
        ("folder", text(if memory { String::new() } else { page.folder.to_string_lossy().into_owned() }.as_str())),
        ("entry", text(&page.input)),
        ("files", list(&page.files)),
        ("hosts", list(&page.hosts)),
        ("width", int(i64::from(width))),
        ("height", int(i64::from(height))),
        ("painted", int(i64::from(painted()))),
        ("memory", ScriptValue::Boolean(memory)),
        ("loadscreen", ScriptValue::Boolean(loadscreen)),
        ("dev", text(&if loadscreen { String::new() } else { built_by(&page.resource).unwrap_or_default() })),
    ];
    // Absent : ses images et ses sons viennent de tous les sites.
    fields.extend(page.media_hosts.as_deref().map(|m| ("media_hosts", list(m))));
    line(fields)
}

/// L'adresse de l'outil qui sert la page de cette ressource, si `nuidev` en a donné une.
fn built_by(resource: &str) -> Option<String> {
    lock(&BUILT).iter().find(|(r, _)| r == resource).map(|(_, url)| url.clone())
}

/// `nuidev <ressource> [adresse]` : la page de cette ressource vient de l'outil qui la construit sur ce PC, jusqu'à la fin de la partie ; sans adresse, de nouveau de ses fichiers.
/// Sur un serveur de ce PC seulement : ailleurs, elle remplacerait la page d'un autre. Rend ce qui se dit au joueur.
pub fn dev(resource: &str, url: Option<&str>) -> String {
    let said = |key: &str| macca_locales::text(&format!("macca.console.nuidev_{key}")).replace("{0}", resource).replace("{1}", url.unwrap_or_default());
    if !crate::multiplayer::server_is_local() {
        return said("elsewhere");
    }
    if url.is_some_and(|u| !is_this_computer(u)) {
        return said("address");
    }
    if !build_with(resource, url) {
        return said("none");
    }
    said(if url.is_some() { "on" } else { "off" })
}

/// Retient d'où vient cette page, et la rouvre si elle l'est ; vrai si elle l'était.
fn build_with(resource: &str, url: Option<&str>) -> bool {
    {
        let mut built = lock(&BUILT);
        built.retain(|(r, _)| r != resource);
        built.extend(url.map(|u| (resource.to_owned(), u.to_owned())));
    }
    let page = lock(&OPENED).iter().find(|p| p.resource == resource).cloned();
    page.as_ref().inspect(|p| open_frame(p, false)).is_some()
}

/// `setr nui_devPages "garage http://localhost:5173/, hud http://localhost:5174/"` : la même chose que `nuidev`, sans le taper à chaque partie. Relu une image sur soixante, hors du tick de
/// la couche, qui garde ses convars pour elle.
fn follow_setting() {
    static TURN: AtomicU32 = AtomicU32::new(0);
    static LAST: Mutex<String> = Mutex::new(String::new());
    if !TURN.fetch_add(1, Ordering::Relaxed).is_multiple_of(60) {
        return;
    }
    if super::tools::follow_rights() {
        super::console::repaint();
    }
    if !crate::multiplayer::server_is_local() {
        return;
    }
    let now = macca_resources::convar_client("nui_devPages").unwrap_or_default();
    if *lock(&LAST) == now {
        return;
    }
    let before = std::mem::replace(&mut *lock(&LAST), now.clone());
    // Les messages déjà envoyés sont pour la page qui s'ouvre, pas pour celle qu'elle remplace.
    let messages = std::mem::take(&mut *lock(&MESSAGES));
    let now = named_pages(&now);
    for (resource, _) in named_pages(&before).iter().filter(|(r, _)| !now.iter().any(|(n, _)| n == r)) {
        build_with(resource, None);
    }
    for (resource, url) in &now {
        build_with(resource, Some(url));
        say(&macca_locales::text("macca.console.nuidev_on").replace("{0}", resource).replace("{1}", url));
    }
    lock(&MESSAGES).splice(0..0, messages);
}

/// « ressource adresse, ressource adresse » : celles dont l'adresse est de ce PC.
fn named_pages(text: &str) -> Vec<(String, String)> {
    let one = |part: &str| part.trim().split_once(char::is_whitespace).map(|(r, url)| (r.to_owned(), url.trim().to_owned())).filter(|(_, url)| is_this_computer(url));
    text.split(',').filter_map(one).collect()
}

/// `http://localhost:<port>/…`, sans chiffrement : ce que donne Vite.
fn is_this_computer(url: &str) -> bool {
    let host = url.strip_prefix("http://").map(|rest| rest.split('/').next().unwrap_or_default());
    host.and_then(|h| h.rsplit_once(':')).is_some_and(|(name, port)| ["localhost", "127.0.0.1", "[::1]"].contains(&name) && port.parse::<u16>().is_ok_and(|p| p != 0))
}

/// Au journal et dans la console F8.
fn say(t: &str) {
    tracing::info!(target: "macca_bridge", "pages : {t}");
    macca_resources::console::add(&format!("[pages] {t}"));
}

/// La taille de l'image du jeu, ou une taille par défaut avant sa première présentation.
fn size() -> (u32, u32) {
    match host_api::picture_size() {
        (0, _) | (_, 0) => (1920, 1080),
        s => s,
    }
}

/// Les lignes à peindre d'une image de `picture` montrée dans une fenêtre de `window` : pas plus que la fenêtre n'en montre ; 0, toutes.
fn painted_for(picture: (u32, u32), window: (u32, u32)) -> u32 {
    if window.0 == 0 || window.1 == 0 || picture.0 == 0 {
        return 0;
    }
    // L'image est posée entière dans la fenêtre : c'est le plus petit des deux rapports qui compte.
    let lines = (u64::from(picture.1) * u64::from(window.0) / u64::from(picture.0)).min(u64::from(window.1)) as u32;
    if lines < picture.1 { lines.max(720) } else { 0 }
}

/// Les lignes que le programme des pages doit peindre. Un moteur d'avant la version 5 ne sait pas agrandir : toutes.
fn painted() -> u32 {
    if host_api::version() < 5 {
        return 0;
    }
    static LAST: AtomicU32 = AtomicU32::new(0);
    let mut r = windows_sys::Win32::Foundation::RECT { left: 0, top: 0, right: 0, bottom: 0 };
    // SAFETY: la fenêtre du jeu, une simple lecture ; elle peut avoir disparu.
    let seen = unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect(host_api::game_window() as *mut _, &mut r) } != 0;
    if seen && r.right > 0 && r.bottom > 0 {
        LAST.store(painted_for(size(), (r.right as u32, r.bottom as u32)), Ordering::Relaxed);
    }
    // Réduite dans la barre des tâches, elle n'a plus de taille : on garde la dernière.
    LAST.load(Ordering::Relaxed)
}

// ----------------------------------------------------------------------------------------------------------------
// Ce que la couche demande (le fil du jeu, au tick du client).
// --------------------------------------------------------------------------------

pub fn open(page: &ResourcePage) {
    open_frame(page, false);
}

/// L'écran de chargement du serveur : son propre cadre, au-dessus de toutes les pages, sans focus.
pub fn open_loadscreen(page: &ResourcePage) {
    open_frame(page, true);
}

fn open_frame(page: &ResourcePage, loadscreen: bool) {
    if !host_api::draws() {
        return;
    }
    if !loadscreen {
        let mut opened = lock(&OPENED);
        opened.retain(|p| p.resource != page.resource);
        opened.push(page.clone());
    }
    let (width, height) = size();
    if page.source.in_memory() {
        send_to_program(Send_::Page(page.clone(), width, height, loadscreen));
    } else {
        send(open_line(page, width, height, false, loadscreen));
    }
}

/// Rien ne part au programme : il demande chaque fichier quand une page en a besoin (`wanted`).
pub fn lend(files: &ResourcePage) {
    let mut lent = lock(&LENT);
    lent.retain(|f| f.resource != files.resource);
    lent.push(Arc::new(files.clone()));
}

/// Un fichier d'une ressource sans page, ou pourquoi une page ne l'a pas (la fin d'une clé `macca.page.*`).
fn lent(resource: &str, path: &str) -> Result<macca_resources::source::Plain, &'static str> {
    let files = lock(&LENT).iter().find(|f| f.resource.eq_ignore_ascii_case(resource)).cloned().ok_or("stopped")?;
    if !files.files.contains(&path.to_lowercase()) {
        return Err("undeclared");
    }
    files.read(path).ok_or("missing")
}

/// L'écran de chargement s'efface en fondu.
pub fn close_loadscreen(resource: &str) {
    if ORDERS.get().is_some() {
        send(line(vec![("command", text("close")), ("resource", text(resource)), ("loadscreen", ScriptValue::Boolean(true))]));
    }
}

/// Un message pour l'écran de chargement. Il part aussitôt, avec ceux d'avant : pendant le chargement, la couche ne fait pas d'image, et rien ne partirait avant l'arrivée (de la 0.5.3 à la 0.5.7, la barre
/// restait à 33 %).
pub fn loadscreen_message(resource: &str, json: &str) {
    let Some(orders) = ORDERS.get() else { return };
    let mut all = std::mem::take(&mut *lock(&MESSAGES));
    all.push((resource.to_owned(), json.to_owned(), true));
    let _ = orders.send(Send_::Messages(all));
}

pub fn close(resource: &str) {
    if ORDERS.get().is_some() {
        send(line(vec![("command", text("close")), ("resource", text(resource))]));
    }
    lock(&OPENED).retain(|p| p.resource != resource);
    lock(&LENT).retain(|f| f.resource != resource);
    let had = lock(&FOCUS).iter().any(|(r, _, _)| r == resource);
    lock(&KEEP).retain(|r| r != resource);
    if had {
        focus(resource, false, false);
    }
}

/// Ouvre ou ferme la mesure des pages. Elle ne lance pas le programme : sans page, il n'y a rien à mesurer.
pub fn measure(on: bool) {
    MEASURED.store(on, Ordering::Release);
    if ORDERS.get().is_some() {
        send(measure_line(on));
    }
}

fn measure_line(on: bool) -> String {
    line(vec![("command", text("measure")), ("on", ScriptValue::Boolean(on))])
}

/// `SendNUIMessage`.
pub fn message(resource: &str, json: &str) {
    macca_resources::traffic::note(macca_resources::traffic::Way::Page, resource, json.len());
    if ORDERS.get().is_some() {
        lock(&MESSAGES).push((resource.to_owned(), json.to_owned(), false));
    }
}

/// Le texte des scripts, toute la liste ; le programme des pages se lance s'il le faut.
pub fn texts(list: &str) {
    if !host_api::draws() || (list == "[]" && ORDERS.get().is_none()) {
        return;
    }
    let (width, height) = size();
    send(line(vec![
        ("command", text("texts")),
        ("list", text(list)),
        ("width", int(i64::from(width))),
        ("height", int(i64::from(height))),
        ("painted", int(i64::from(painted()))),
    ]));
}

/// Une ligne à remplir par le joueur, ou la fermeture de celle qui est ouverte ; faux si rien ne peut la montrer.
pub fn ask_text(asked: Option<&macca_resources::TextAsked>) -> bool {
    let Some(asked) = asked else {
        if ORDERS.get().is_some() {
            send(line(vec![("command", text("type"))]));
        }
        focus(TYPING, false, false);
        return true;
    };
    if !host_api::draws() || GONE.load(Ordering::Acquire) {
        return false;
    }
    let say = |key: &str| text(macca_locales::text(&format!("macca.typing.{key}")));
    let labels = ["ok", "cancel", "choose", "erase", "space", "shift", "enter", "escape"].map(|k| (text(k), say(k)));
    let french = macca_locales::selected_tag().is_some_and(|t| t.starts_with("fr"));
    let what = ScriptValue::Table(vec![
        (text("id"), int(asked.id.into())),
        (text("title"), if asked.title.is_empty() { say("title") } else { text(&asked.title) }),
        (text("text"), text(&asked.text)),
        (text("max"), int(asked.max.into())),
        (text("layout"), text(if french { "fr" } else { "en" })),
        (text("pad"), ScriptValue::Boolean(asked.on_pad)),
        (text("labels"), ScriptValue::Table(labels.into())),
    ]);
    let (width, height) = size();
    send(line(vec![
        ("command", text("type")),
        ("asked", what),
        ("width", int(i64::from(width))),
        ("height", int(i64::from(height))),
        ("painted", int(i64::from(painted()))),
    ]));
    focus(TYPING, true, true);
    true
}

/// Un bouton de la manette pendant une saisie ; faux s'il n'est pas pour elle.
pub fn pad(code: u32, down: bool) -> bool {
    let Some(button) = code.checked_sub(macca_resources::keyboard::PAD.into()) else { return false };
    if !lock(&FOCUS).iter().any(|(r, _, _)| r == TYPING) {
        return false;
    }
    send(line(vec![("command", text("pad")), ("button", int(button.into())), ("down", ScriptValue::Boolean(down))]));
    // Relâché, il se dit aussi aux ressources : « -commande » suit « +commande ».
    down
}

/// La réponse au rappel `id` d'une page.
pub fn reply(id: u64, status: u16, body: &str) {
    if RUNNING.load(Ordering::Acquire) {
        send(line(vec![("command", text("reply")), ("id", int(id as i64)), ("json", text(body)), ("status", int(i64::from(status)))]));
    }
}

/// Le rappel `id` est arrivé à son script, qui n'a pas encore répondu : son délai part maintenant.
pub fn heard(id: u64) {
    if RUNNING.load(Ordering::Acquire) {
        send(line(vec![("command", text("heard")), ("id", int(id as i64))]));
    }
}

/// `SetNuiFocus` : la page la plus récente à le demander l'a ; quand elle le rend, la précédente.
pub fn focus(resource: &str, keyboard: bool, mouse: bool) {
    {
        let mut f = lock(&FOCUS);
        f.retain(|(r, _, _)| r != resource);
        if keyboard || mouse {
            f.push((resource.to_owned(), keyboard, mouse));
        }
        // La saisie reste devant une page qui demande le focus pendant ce temps.
        f.sort_by_key(|(r, _, _)| r == TYPING);
    }
    apply_focus(resource);
}

/// `SetNuiFocusKeepInput`.
pub fn keep_inputs(resource: &str, keep: bool) {
    {
        let mut k = lock(&KEEP);
        k.retain(|r| r != resource);
        if keep {
            k.push(resource.to_owned());
        }
    }
    apply_focus(resource);
}

/// Le focus en vigueur : (clavier, souris, le jeu garde ses entrées).
pub fn current() -> (bool, bool, bool) {
    if !RUNNING.load(Ordering::Acquire) {
        return (false, false, false);
    }
    let Some((resource, keyboard, mouse)) = lock(&FOCUS).last().cloned() else { return (false, false, false) };
    let keep = lock(&KEEP).contains(&resource);
    (keyboard, mouse, keep)
}

pub fn cursor() -> u8 {
    CURSOR.load(Ordering::Relaxed)
}

/// Les touches que le jeu ne reçoit plus : celles des menus, quand une page a le clavier et lui laisse ses entrées.
pub fn kept_keys() -> [u64; 4] {
    let (keyboard, _, keep) = current();
    let mut mask = [0u64; 4];
    if keyboard && keep {
        for vk in MENU_KEYS {
            mask[usize::from(vk) / 64] |= 1 << (vk % 64);
        }
    }
    mask
}

/// Une page a le clavier ou la souris, sans les laisser au jeu.
pub fn focused() -> bool {
    let (keyboard, mouse, keep) = current();
    (keyboard || mouse) && !keep
}

/// Une touche gardée par la page (le jeu et les raccourcis des ressources ne la voient pas).
pub fn key_kept(vk: u16) -> bool {
    let (keyboard, _, keep) = current();
    keyboard && keep && MENU_KEYS.contains(&vk)
}

fn apply_focus(changed: &str) {
    let active = lock(&FOCUS).last().cloned();
    let (resource, keyboard, mouse) = active.unwrap_or_else(|| (changed.to_owned(), false, false));
    if !mouse {
        CURSOR.store(host_api::CURSOR_ARROW, Ordering::Relaxed);
    }
    super::refresh_input();
    if ORDERS.get().is_some() {
        send(line(vec![
            ("command", text("focus")),
            ("resource", text(&resource)),
            ("keyboard", ScriptValue::Boolean(keyboard)),
            ("mouse", ScriptValue::Boolean(mouse)),
        ]));
    }
}

// --------------------------------------------------------------------------------
// Les entrées de la fenêtre du jeu pour la page qui a le focus.
// --------------------------------------------------------------------------------

/// Le code Windows commun d'une touche de côté (Maj, Ctrl, Alt), comme Chromium l'attend.
fn without_side(vk: u32) -> u32 {
    match vk {
        0xA0 | 0xA1 => 0x10,
        0xA2 | 0xA3 => 0x11,
        0xA4 | 0xA5 => 0x12,
        other => other,
    }
}

/// Une entrée pour la page qui a le focus. Vrai : le jeu ne la reçoit pas.
pub fn input(e: &host_api::Input) -> bool {
    use host_api::*;
    let (keyboard, mouse, keep) = current();
    if !keyboard && !mouse {
        return false;
    }
    let taken = !keep;
    let b = |v: bool| ScriptValue::Boolean(v);
    match e.kind {
        MOUSE_MOVE if mouse => send(line(vec![("command", text("mouse")), ("x", int(e.x.into())), ("y", int(e.y.into()))])),
        BUTTON_DOWN | BUTTON_UP if mouse => send(line(vec![
            ("command", text("click")),
            ("x", int(e.x.into())),
            ("y", int(e.y.into())),
            ("button", int(e.code.into())),
            ("up", b(e.kind == BUTTON_UP)),
        ])),
        WHEEL if mouse => send(line(vec![
            ("command", text("wheel")),
            ("x", int(e.x.into())),
            ("y", int(e.y.into())),
            ("dx", int(e.dx.into())),
            ("dy", int(e.dy.into())),
        ])),
        KEY_DOWN | KEY_UP | CHAR if keyboard => {
            let kind = match e.kind {
                KEY_DOWN => 0,
                KEY_UP => 1,
                _ => 2,
            };
            let code = if e.kind == CHAR { e.code } else { without_side(e.code) };
            send(line(vec![
                ("command", text("key")),
                ("kind", int(kind)),
                ("code", int(code.into())),
                ("native", int(e.native)),
                ("system", b(e.flags & SYSTEM != 0)),
                ("shift", b(e.flags & SHIFT != 0)),
                ("ctrl", b(e.flags & CTRL != 0)),
                ("alt", b(e.flags & ALT != 0)),
            ]));
            // Une page qui laisse ses entrées au jeu garde quand même les touches de son menu.
            return taken || (e.kind != CHAR && MENU_KEYS.contains(&(e.code as u16)));
        }
        _ => return false,
    }
    taken
}

// --------------------------------------------------------------------------------
// Le programme.
// --------------------------------------------------------------------------------

#[link(name = "shell32")]
unsafe extern "system" {
    fn IsUserAnAdmin() -> i32;
}

/// Le programme des pages et Chromium, dans un même dossier : `macca-nui.exe` est le programme de CEF qui crée le bac à sable,
/// `macca-nui.dll` la nôtre. Les processus enfermés ne cherchent rien ailleurs : libcef.dll dans un autre dossier, et les pages
/// restent blanches.
const TOGETHER: [&str; 4] = ["macca-nui.exe", "macca-nui.dll", "libcef.dll", "chrome_elf.dll"];

/// Lance le programme si tout est là ; sinon dit pourquoi.
fn launch() -> Option<(std::process::ChildStdin, ChildStdout)> {
    let folder = crate::multiplayer::dll_folder()?.join("cef");
    let places = [std::env::var_os("MACCA_NUI_CEF").map(PathBuf::from), Some(folder.clone())];
    let Some(cef) = places.into_iter().flatten().find(|d| TOGETHER.iter().all(|f| d.join(f).is_file())) else {
        say(&format!("les pages ne s'ouvrent pas : il faut {} ensemble dans {}, ou dans le dossier de MACCA_NUI_CEF", TOGETHER.join(", "), folder.display()));
        return None;
    };
    let exe = cef.join(TOGETHER[0]);
    // Chromium refuse de tourner en administrateur, et des pages d'un serveur ne doivent jamais en avoir les droits.
    // SAFETY: ne fait que lire le jeton du processus.
    if unsafe { IsUserAnAdmin() } != 0 {
        say("le jeu tourne en administrateur : les pages ne s'ouvrent pas. Relancez-le sans les droits d'administrateur.");
        return None;
    }
    let work = crate::multiplayer::nui_folder()?;
    let child = Command::new(&exe)
        .arg(&work)
        .env("MACCA_NUI_CEF", &cef)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW)
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => {
            say(&format!("{} ne se lance pas : {e}", exe.display()));
            return None;
        }
    };
    tracing::info!(target: "macca_bridge", pid = child.id(), "pages : macca-nui lancé");
    Some((child.stdin.take()?, child.stdout.take()?))
}

/// Le fil des ordres : lance le programme au premier, puis les lui écrit dans l'ordre.
fn drive(orders: Receiver<Send_>) {
    let Ok(first) = orders.recv() else { return };
    let Some((mut to, from)) = launch() else {
        gone();
        while orders.recv().is_ok() {}
        return;
    };
    RUNNING.store(true, Ordering::Release);
    // Un focus demandé avant que le programme tourne.
    super::refresh_input();
    let _ = std::thread::Builder::new().name("macca-nui events".into()).spawn(move || read(from));
    let _ = std::thread::Builder::new().name("macca-nui size".into()).spawn(watch_size);
    if MEASURED.load(Ordering::Acquire) {
        let _ = writeln!(to, "{}", measure_line(true));
    }
    'orders: for what in std::iter::once(first).chain(orders.iter()) {
        let lines = match what {
            Send_::Line(t) => vec![t],
            Send_::Page(page, w, h, loadscreen) => page_lines(&page, w, h, loadscreen),
            Send_::Messages(all) => all.iter().map(message_line).collect(),
        };
        if lines.iter().try_for_each(|t| writeln!(to, "{t}")).and_then(|()| to.flush()).is_err() {
            break 'orders;
        }
    }
    RUNNING.store(false, Ordering::Release);
    while orders.recv().is_ok() {}
}

/// La vue de la mémoire où macca-nui peint les pages.
struct View {
    handle: windows_sys::Win32::Foundation::HANDLE,
    address: *const u8,
    len: usize,
}

// SAFETY: une vue en lecture seule, gardée sous le verrou de VIEW.
unsafe impl Send for View {}

impl View {
    fn open(name: &str) -> Option<View> {
        use windows_sys::Win32::System::Memory::{FILE_MAP_READ, MEMORY_BASIC_INFORMATION, MapViewOfFile, OpenFileMappingW, VirtualQuery};
        let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        // SAFETY: une section nommée ouverte en lecture, sa vue entière, et sa taille demandée au système.
        unsafe {
            let handle = OpenFileMappingW(FILE_MAP_READ, 0, wide.as_ptr());
            if handle.is_null() {
                return None;
            }
            let address = MapViewOfFile(handle, FILE_MAP_READ, 0, 0, 0).Value as *const u8;
            if address.is_null() {
                windows_sys::Win32::Foundation::CloseHandle(handle);
                return None;
            }
            let mut info: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
            let read = VirtualQuery(address.cast(), &mut info, size_of::<MEMORY_BASIC_INFORMATION>());
            Some(View { handle, address, len: if read == 0 { 0 } else { info.RegionSize } })
        }
    }
}

impl Drop for View {
    fn drop(&mut self) {
        use windows_sys::Win32::System::Memory::{MEMORY_MAPPED_VIEW_ADDRESS, UnmapViewOfFile};
        // SAFETY: la vue et la poignée faites par `open`.
        unsafe {
            UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS { Value: self.address as *mut _ });
            windows_sys::Win32::Foundation::CloseHandle(self.handle);
        }
    }
}

static VIEW: Mutex<Option<View>> = Mutex::new(None);

/// La mémoire des pages (son nom), prêtée au moteur ; `None` : plus de page. L'ancienne vue part après que le moteur a
/// lâché sa mémoire.
fn surface(name: Option<&str>) {
    let view = name.and_then(|n| {
        let v = View::open(n);
        if v.is_none() {
            say(&format!("mémoire de l'image illisible ({n}) : rien dans l'image"));
        }
        v
    });
    let mut current = lock(&VIEW);
    host_api::image(host_api::UNDER, view.as_ref().map(|v| (v.address, v.len)));
    *current = view;
}

/// La fenêtre du jeu est celle que le joueur a devant lui.
pub fn in_front() -> bool {
    // SAFETY: une simple lecture.
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() as isize == host_api::game_window() }
}

/// Les événements du programme.
fn read(from: ChildStdout) {
    for t in BufReader::new(from).lines() {
        let Ok(t) = t else { break };
        let Ok(v) = decode(t.as_bytes()) else { continue };
        let field = |name: &str| v.field(name).and_then(ScriptValue::as_text).unwrap_or("").to_owned();
        match field("event").as_str() {
            "ready" => tracing::info!(target: "macca_bridge", "pages : macca-nui prêt"),
            "surface" => surface(Some(&field("memory"))),
            "loaded" => say(&format!("page de {} chargée", field("resource"))),
            "callback" => {
                let id = v.field("id").and_then(ScriptValue::as_integer).unwrap_or(0) as u64;
                macca_resources::page_callback(id, &field("resource"), &field("name"), field("json").as_bytes());
            }
            // Écrire seulement, jamais lire ; et rien dans le dos du joueur : le jeu est devant, et la console dit qui a copié.
            "copy" => {
                let (id, copied) = (v.field("id").and_then(ScriptValue::as_integer).unwrap_or(0) as u64, field("text"));
                let done = in_front() && super::console::clipboard(&copied);
                reply(id, if done { 204 } else { 403 }, "");
                let said = macca_locales::text(if done { "macca.page.copied" } else { "macca.page.not_copied" }).replace("{0}", &copied.chars().count().to_string());
                macca_resources::console::add(&format!("[{}] {said}", field("resource")));
            }
            // Une page demande un fichier d'une ressource sans page. Lu ici : ni le jeu ni les scripts n'attendent.
            "wanted" => {
                let id = v.field("id").and_then(ScriptValue::as_integer).unwrap_or(0);
                let mut answer = vec![("command", text("given")), ("id", int(id))];
                match lent(&field("resource"), &field("path")) {
                    Ok(content) => answer.push(("base64", text(&base64(&content)))),
                    Err(why) => answer.push(("why", text(why))),
                }
                send(line(answer));
            }
            "typed" => {
                // `{ id, text }` : sans texte, le joueur a abandonné.
                let Ok(v) = decode(field("json").as_bytes()) else { continue };
                let id = v.field("id").and_then(ScriptValue::as_integer).unwrap_or(0) as u32;
                focus(TYPING, false, false);
                macca_resources::typed(id, v.field("text").and_then(ScriptValue::as_text).map(str::to_owned));
            }
            "blocked" => {
                let (resource, site) = (field("resource"), field("site"));
                let said = macca_locales::text(&format!("macca.page.{}", field("why"))).replace("{0}", &site).replace("{1}", &resource);
                tracing::info!(target: "macca_bridge", "page de {resource} : {said}");
                macca_resources::console::add(&format!("[{resource}] {said}"));
            }
            "log" => say(&field("text")),
            "measures" => super::tools::pages(&v),
            "cursor" => {
                let shape = match field("shape").as_str() {
                    "hand" => host_api::CURSOR_HAND,
                    "text" => host_api::CURSOR_TEXT,
                    "none" if host_api::version() >= 4 => host_api::CURSOR_NONE,
                    _ => host_api::CURSOR_ARROW,
                };
                if CURSOR.swap(shape, Ordering::Relaxed) != shape {
                    super::refresh_input();
                }
            }
            _ => {}
        }
    }
    RUNNING.store(false, Ordering::Release);
    surface(None);
    super::tools::no_pages();
    gone();
    say("macca-nui s'est arrêté : plus de page dans l'image");
}

/// Plus de programme : la saisie ouverte est abandonnée, son script ne l'attend pas sans fin.
fn gone() {
    GONE.store(true, Ordering::Release);
    lock(&FOCUS).retain(|(r, _, _)| r != TYPING);
    super::refresh_input();
    macca_resources::typed(0, None);
}

/// La taille de l'image et le nombre de lignes à en peindre.
type Sizes = ((u32, u32), u32);

/// Faut-il dire cette taille ? Deux lectures de suite la même : une fenêtre qu'on étire à la souris ne refait pas la page à chaque pas.
fn to_tell(told: Option<Sizes>, before: Sizes, now: Sizes) -> bool {
    told != Some(now) && now == before
}

/// Dit au programme la taille de l'image, et combien de lignes en peindre : une fois au début, puis quand elles changent. La première page a pu
/// se demander avant la première image, avec la taille par défaut, et le programme ne démarrer qu'après.
fn watch_size() {
    let mut told = None;
    let mut before = (size(), painted());
    while RUNNING.load(Ordering::Acquire) {
        std::thread::sleep(Duration::from_millis(250));
        let now = (size(), painted());
        if to_tell(told, before, now) {
            told = Some(now);
            let ((width, height), lines) = now;
            send(line(vec![
                ("command", text("size")),
                ("width", int(i64::from(width))),
                ("height", int(i64::from(height))),
                ("painted", int(i64::from(lines))),
            ]));
        }
        before = now;
    }
}

/// La fin de la partie : le programme se ferme (il le ferait aussi seul, son entrée close).
pub fn stop() {
    if RUNNING.load(Ordering::Acquire) {
        send(line(vec![("command", text("quit"))]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_painted_at_the_pace_of_the_game() {
        assert_eq!(page_rate(31.0, 60), 35);
        assert_eq!(page_rate(33.0, 35), 37, "elle monte tout de suite");
        assert_eq!(page_rate(30.0, 37), 37, "une petite baisse ne la change pas");
        assert_eq!((page_rate(17.0, 37), page_rate(3.0, 37), page_rate(90.0, 35)), (19, 10, 60));
    }

    #[test]
    fn a_page_is_painted_at_the_size_of_the_window() {
        let picture = (3840, 2160);
        assert_eq!(painted_for(picture, (2560, 1440)), 1440);
        assert_eq!(painted_for(picture, (1920, 1440)), 1080, "la largeur commande");
        assert_eq!(painted_for(picture, (3840, 2160)), 0, "toutes");
        assert_eq!(painted_for(picture, (5120, 2880)), 0, "jamais plus que l'image");
        assert_eq!(painted_for(picture, (320, 180)), 720, "lisible même dans une petite fenêtre");
        assert_eq!(painted_for(picture, (0, 0)), 0);
    }

    #[test]
    fn a_page_shows_the_declared_files_of_a_started_resource() {
        let folder = std::env::temp_dir().join(format!("macca-lent-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("img")).unwrap();
        std::fs::write(folder.join("img/a.png"), "png").unwrap();
        std::fs::write(folder.join("cl.lua"), "code").unwrap();
        let files = ["img/a.png", "img/b.png"].map(str::to_owned).to_vec();
        lend(&ResourcePage { resource: "images".into(), folder: folder.clone(), input: String::new(), files, hosts: vec![], media_hosts: None, source: macca_resources::source::Source::Folder(folder.clone()) });
        let read = |resource: &str, path: &str| lent(resource, path).map(|c| c.to_vec());
        assert_eq!(read("images", "Img/A.png").as_deref(), Ok(&b"png"[..]));
        assert_eq!(read("images", "cl.lua"), Err("undeclared"), "jamais ses scripts");
        assert_eq!(read("images", "img/b.png"), Err("missing"));
        assert_eq!(read("autre", "img/a.png"), Err("stopped"));
        close("images");
        assert_eq!(read("images", "img/a.png"), Err("stopped"));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_page_in_development_comes_from_this_computer() {
        assert!(is_this_computer("http://localhost:5173/") && is_this_computer("http://127.0.0.1:5173/web/") && is_this_computer("http://[::1]:5173"));
        for wrong in ["https://localhost:5173/", "http://localhost/", "http://exemple.fr:80/", "http://localhost.exemple.fr:80/", "localhost:5173", ""] {
            assert!(!is_this_computer(wrong), "{wrong}");
        }
        let two = |a: &str, b: &str| (a.to_owned(), b.to_owned());
        assert_eq!(named_pages(" garage http://localhost:5173/ ,hud  http://127.0.0.1:5174/web/, loin https://exemple.fr/, seul"), [two("garage", "http://localhost:5173/"), two("hud", "http://127.0.0.1:5174/web/")]);
        assert!(named_pages("").is_empty());
    }

    #[test]
    fn the_size_is_told_once_even_if_the_picture_came_before_the_program() {
        let (small, full) = (((1920, 1080), 0), ((3840, 2160), 0));
        assert!(to_tell(None, full, full), "déjà la bonne au démarrage du programme : elle se dit quand même");
        assert!(!to_tell(Some(full), full, full), "une seule fois");
        assert!(!to_tell(Some(small), small, full), "elle change encore");
        assert!(to_tell(Some(small), full, full));
    }

    #[test]
    fn base64_is_the_standard_one() {
        for (plain, expected) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")] {
            assert_eq!(base64(plain.as_bytes()), expected);
        }
        assert_eq!(base64(&[0xff, 0xfe, 0x00]), "//4A");
    }

    #[test]
    fn messages_keep_their_order_and_their_words() {
        assert_eq!(message_line(&("a".to_owned(), r#"{"x":1}"#.to_owned(), false)), r#"{"command":"message","resource":"a","json":"{\"x\":1}"}"#);
        assert!(message_line(&("a".to_owned(), "1".to_owned(), true)).ends_with(r#""json":"1","loadscreen":true}"#));
    }

    /// Une mesure, pas un essai : `cargo test --profile fast -p macca-bridge --no-default-features message_cost -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn message_cost() {
        send(line(vec![("command", text("focus"))]));
        for bytes in [200usize, 2000, 20_000] {
            let json = format!("{{\"a\":\"{}\"}}", "é\"x ".repeat(bytes / 6).replace('"', "\\\""));
            let time = |n: u32, f: &mut dyn FnMut()| {
                let start = std::time::Instant::now();
                (0..n).for_each(|_| f());
                start.elapsed().as_nanos() as f64 / f64::from(n) / 1000.0
            };
            let before = time(2000, &mut || send(line(vec![("command", text("message")), ("resource", text("a")), ("json", text(&json))])));
            let mut n = 0;
            let after = time(2000, &mut || {
                message("a", &json);
                n += 1;
                if n % 5 == 0 {
                    flush();
                }
            });
            println!("{} octets : {before:.1} µs avant, {after:.1} µs maintenant", json.len());
        }
    }

    /// Une page attend la fin de l'image ; l'écran de chargement, non : il n'y a pas encore d'image.
    #[test]
    fn the_loading_screen_does_not_wait_for_a_frame() {
        let (to, from) = channel::<Send_>();
        assert!(ORDERS.set(to).is_ok(), "un autre essai a déjà lancé les pages");
        message("a", "1");
        assert!(from.try_recv().is_err());
        loadscreen_message("macca-loading", "2");
        let Ok(Send_::Messages(sent)) = from.try_recv() else { panic!("rien n'est parti") };
        assert_eq!(sent, [("a".to_owned(), "1".to_owned(), false), ("macca-loading".to_owned(), "2".to_owned(), true)]);
    }

    #[test]
    fn a_command_line() {
        let l = line(vec![("command", text("focus")), ("resource", text("macca-a")), ("keyboard", ScriptValue::Boolean(true))]);
        assert_eq!(l, r#"{"command":"focus","resource":"macca-a","keyboard":true}"#);
    }
}
