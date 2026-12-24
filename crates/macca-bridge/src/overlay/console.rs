//! La console F8 dans l'image du jeu : un panneau en haut, sur toute la largeur, le journal de
//! la couche au-dessus de la ligne de saisie ; sa hauteur se tire au bord du bas. Ouverte, elle prend le clavier et la
//! souris. Peinte ici, par le pont.
//!
//! Touches : Entrée envoie ; haut et bas, l'historique ; gauche, droite, Début, Fin (Ctrl : d'un mot) ; Retour arrière
//! et Suppr (Ctrl : un mot) ; Page haut et bas, et la molette, font défiler ; Ctrl+Début et Ctrl+Fin ; Tab complète ;
//! Ctrl+C copie le texte choisi à la souris ; Ctrl+V colle au curseur ; Échap ou F8 ferment. `quit` ferme le jeu, `disconnect` quitte le serveur.
//! En haut, les boutons de ses outils ([`super::tools`]).

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use super::canvas::{Canvas, Rgb, Scale, theme};
use super::picture::Picture;
use super::tools::{self, Tool};

const LINES: usize = 2000;
const HISTORY: usize = 100;
/// La hauteur du panneau, en part de l'image : au départ, au moins, au plus.
const HEIGHT_START: f32 = 0.4;
const HEIGHT_MIN: f32 = 0.15;
const HEIGHT_MAX: f32 = 0.9;
/// À combien de points du bord du bas la souris le prend.
const EDGE_GRIP: i32 = 8;
/// Au plus un dessin dans ce temps.
const BETWEEN_PAINTS: Duration = Duration::from_millis(33);

const VK_BACK: u16 = 0x08;
const VK_TAB: u16 = 0x09;
const VK_RETURN: u16 = 0x0D;
const VK_ESCAPE: u16 = 0x1B;
const VK_PRIOR: u16 = 0x21;
const VK_NEXT: u16 = 0x22;
const VK_END: u16 = 0x23;
const VK_HOME: u16 = 0x24;
const VK_LEFT: u16 = 0x25;
const VK_UP: u16 = 0x26;
const VK_RIGHT: u16 = 0x27;
const VK_DOWN: u16 = 0x28;
const VK_DELETE: u16 = 0x2E;
const VK_C: u16 = 0x43;
const VK_V: u16 = 0x56;
pub const VK_F8: u16 = 0x77;

struct State {
    lines: VecDeque<String>,
    input: Vec<char>,
    cursor: usize,
    history: VecDeque<String>,
    rank: Option<usize>,
    draft: Vec<char>,
    /// Les rangées remontées depuis le bas (0 : collé au bas) ; une page, au dernier dessin.
    scroll: usize,
    page: usize,
    height: f32,
    dragging: bool,
    hovering: bool,
    /// Change à chaque modification : le panneau se repeint.
    version: u64,
    /// Le numéro de la première ligne gardée.
    first: u64,
    selection: Option<(Place, Place)>,
    selecting: bool,
    /// Où le dernier dessin a mis le journal, pour la souris.
    map: Map,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Place {
    line: u64,
    column: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Row {
    line: u64,
    start: usize,
    len: usize,
    y: i32,
}

#[derive(Debug)]
struct Map {
    rows: Vec<Row>,
    margin: i32,
    advance: f32,
    row_height: i32,
}

static STATE: Mutex<State> = Mutex::new(State {
    lines: VecDeque::new(),
    input: Vec::new(),
    cursor: 0,
    history: VecDeque::new(),
    rank: None,
    draft: Vec::new(),
    scroll: 0,
    page: 10,
    height: HEIGHT_START,
    dragging: false,
    hovering: false,
    version: 1,
    first: 0,
    selection: None,
    selecting: false,
    map: Map { rows: Vec::new(), margin: 0, advance: 1.0, row_height: 1 },
});

static OPEN: AtomicBool = AtomicBool::new(false);
/// Réveille le fil de la console (une touche, la souris, une ouverture).
static WAKE: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Un bouton de plus ou de moins : elle se redessine, si elle est ouverte.
pub fn repaint() {
    state().version += 1;
    wake();
}

fn wake() {
    let (m, c) = &WAKE;
    *m.lock().unwrap_or_else(|e| e.into_inner()) = true;
    c.notify_one();
}

pub fn is_open() -> bool {
    OPEN.load(Relaxed)
}

/// La souris est sur le bord du bas, ou le tire.
pub fn on_edge() -> bool {
    is_open() && {
        let e = state();
        e.hovering || e.dragging
    }
}

/// F8 : ouvre ou ferme la console.
pub fn toggle() {
    set_open(!is_open());
}

fn set_open(open: bool) {
    OPEN.store(open, Relaxed);
    {
        let mut e = state();
        e.dragging = false;
        e.hovering = false;
        e.selecting = false;
        e.version += 1;
    }
    super::refresh_input();
    wake();
}

fn ordered((a, b): (Place, Place)) -> (Place, Place) {
    if a <= b { (a, b) } else { (b, a) }
}

/// Le texte entre deux places, ses lignes séparées comme Windows les colle.
fn text_between(lines: &VecDeque<String>, first: u64, choice: (Place, Place)) -> String {
    let (a, b) = ordered(choice);
    let mut parts = Vec::new();
    for line in a.line..=b.line {
        let Some(text) = line.checked_sub(first).and_then(|i| lines.get(usize::try_from(i).ok()?)) else { continue };
        let chars: Vec<char> = text.chars().collect();
        let start = if line == a.line { a.column.min(chars.len()) } else { 0 };
        let end = if line == b.line { b.column.min(chars.len()) } else { chars.len() };
        parts.push(chars[start..end.max(start)].iter().collect::<String>());
    }
    parts.join("\r\n")
}

/// La place du journal sous `(x, y)`. `bounded` : au-dessus, le début de la première rangée ; au-dessous, la fin de
/// la dernière.
fn place_at(map: &Map, x: i32, y: i32, bounded: bool) -> Option<Place> {
    let (first, last) = (map.rows.first()?, map.rows.last()?);
    if y < first.y {
        return bounded.then_some(Place { line: first.line, column: first.start });
    }
    if y >= last.y + map.row_height {
        return bounded.then_some(Place { line: last.line, column: last.start + last.len });
    }
    let r = map.rows.iter().rev().find(|r| y >= r.y)?;
    let column = ((x - map.margin) as f32 / map.advance.max(1.0)).round().max(0.0) as usize;
    Some(Place { line: r.line, column: r.start + column.min(r.len) })
}

pub(super) fn clipboard(text: &str) -> bool {
    use windows_sys::Win32::Foundation::GlobalFree;
    use windows_sys::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
    use windows_sys::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
    const UNICODE_TEXT: u32 = 13;
    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    // SAFETY: le presse-papiers ouvert puis refermé sur ce fil ; un bloc rempli puis donné au système (rendu ici si
    // le système ne l'a pas pris).
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return false;
        }
        let mut done = false;
        if EmptyClipboard() != 0 {
            let block = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2);
            if !block.is_null() {
                let to = GlobalLock(block).cast::<u16>();
                if !to.is_null() {
                    std::ptr::copy_nonoverlapping(wide.as_ptr(), to, wide.len());
                    GlobalUnlock(block);
                    done = !SetClipboardData(UNICODE_TEXT, block).is_null();
                }
                if !done {
                    GlobalFree(block);
                }
            }
        }
        CloseClipboard();
        done
    }
}

/// Le texte du presse-papiers, sur une ligne : les retours à la ligne deviennent des espaces.
fn pasted() -> Option<String> {
    use windows_sys::Win32::Foundation::HGLOBAL;
    use windows_sys::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
    use windows_sys::Win32::System::Memory::{GlobalLock, GlobalUnlock};
    const UNICODE_TEXT: u32 = 13;
    // SAFETY: le presse-papiers ouvert puis refermé sur ce fil ; le bloc du système lu verrouillé, jusqu'à son zéro.
    let text = unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return None;
        }
        let block = GetClipboardData(UNICODE_TEXT) as HGLOBAL;
        let mut text = None;
        if !block.is_null() {
            let from = GlobalLock(block).cast::<u16>();
            if !from.is_null() {
                let mut n = 0;
                while n < 64 * 1024 && *from.add(n) != 0 {
                    n += 1;
                }
                text = Some(String::from_utf16_lossy(std::slice::from_raw_parts(from, n)));
                GlobalUnlock(block);
            }
        }
        CloseClipboard();
        text?
    };
    Some(text.replace("\r\n", " ").replace(['\r', '\n'], " ").chars().filter(|c| !c.is_control()).collect())
}

fn switch(word: &str) -> Option<bool> {
    match word {
        "1" | "on" | "true" => Some(true),
        "0" | "off" | "false" => Some(false),
        _ => None,
    }
}

fn word_start(s: &[char], mut i: usize) -> usize {
    while i > 0 && !s[i - 1].is_whitespace() {
        i -= 1;
    }
    i
}

fn common_start(words: &[&String]) -> String {
    let Some(first) = words.first() else { return String::new() };
    let mut n = first.chars().count();
    for w in &words[1..] {
        n = n.min(first.chars().zip(w.chars()).take_while(|(a, b)| a.to_lowercase().eq(b.to_lowercase())).count());
    }
    first.chars().take(n).collect()
}

/// Tab : complète le mot sous le curseur (une commande, puis une ressource après start, ensure, stop, restart).
fn complete(e: &mut State, commands: &[String], resources: &[String]) {
    let start = word_start(&e.input, e.cursor);
    let word: String = e.input[start..e.cursor].iter().collect();
    let before: String = e.input[..start].iter().collect();
    let one_zero: Vec<String> = ["1".to_owned(), "0".to_owned()].into();
    let candidates: &[String] = match before.split_whitespace().collect::<Vec<_>>().as_slice() {
        [] => commands,
        [c] if matches!(c.to_lowercase().as_str(), "start" | "ensure" | "stop" | "restart") => resources,
        [c] if Tool::from_command(&c.to_lowercase()).is_some() => &one_zero,
        _ => &[],
    };
    let low = word.to_lowercase();
    let choices: Vec<&String> = candidates.iter().filter(|c| c.to_lowercase().starts_with(&low)).collect();
    let put = |e: &mut State, text: &str, blank: bool| {
        let mut new: Vec<char> = text.chars().collect();
        if blank && e.input.get(e.cursor).is_none_or(|c| !c.is_whitespace()) {
            new.push(' ');
        }
        let n = new.len();
        e.input.splice(start..e.cursor, new);
        e.cursor = start + n;
    };
    match choices.len() {
        0 => {}
        1 => put(e, choices[0], true),
        _ => {
            let common = common_start(&choices);
            if common.chars().count() > word.chars().count() {
                put(e, &common, false);
            } else {
                let list: Vec<&str> = choices.iter().map(|c| c.as_str()).collect();
                e.lines.push_back(format!("  {}", list.join("   ")));
                e.scroll = 0;
            }
        }
    }
}

fn word_before(s: &[char], mut i: usize) -> usize {
    while i > 0 && s[i - 1].is_whitespace() {
        i -= 1;
    }
    while i > 0 && !s[i - 1].is_whitespace() {
        i -= 1;
    }
    i
}

fn word_after(s: &[char], mut i: usize) -> usize {
    while i < s.len() && !s[i].is_whitespace() {
        i += 1;
    }
    while i < s.len() && s[i].is_whitespace() {
        i += 1;
    }
    i
}

/// Les commandes de la console : celles de la couche, et les nôtres.
fn completions() -> (Vec<String>, Vec<String>) {
    let (mut commands, resources) = macca_resources::completions();
    commands.extend(["disconnect", "nuidev", "quit"].into_iter().chain(Tool::ALL.map(Tool::command)).map(String::from));
    commands.sort_unstable();
    commands.dedup();
    (commands, resources)
}

/// `framegraph 1`, `resmon 0`, ou `framegraph` seul : l'outil, et s'il s'ouvre.
fn tool_order(word: &str, value: Option<&str>) -> Option<(Tool, bool)> {
    let tool = Tool::from_command(word)?;
    let on = match value {
        Some(v) => switch(v)?,
        None if tool == Tool::Resources => return None,
        None => !tools::shown(tool),
    };
    Some((tool, on))
}

/// Ce qu'une ligne saisie demande, hors de la couche.
enum Order {
    None,
    Send(String),
    Quit,
    Disconnect,
    /// La page d'une ressource, servie par l'outil qui la construit : sa ressource, et son adresse ou rien.
    Page(String, Option<String>),
    /// Le panneau d'un outil, ouvert ou fermé.
    Show(Tool, bool),
}

/// Ce que demande cette ligne ; ce que la console en dit aussitôt s'ajoute à `lines`.
fn entered(text: &str, lines: &mut VecDeque<String>) -> Order {
    let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
    let (note, order) = match words.as_slice() {
        [] => return Order::None,
        [w] if w == "quit" => (None, Order::Quit),
        [w] if w == "disconnect" => (None, Order::Disconnect),
        [w, ..] if !tools::allowed(w) && macca_resources::reserved::COMMANDS.contains(&w.as_str()) => (Some(macca_locales::format("macca.console.tool_reserved", &[w])), Order::None),
        // Seul, `resmon` écrit son tableau dans la console ; les autres changent d'état.
        [w, ..] if words.len() <= 2 && let Some((tool, on)) = tool_order(w, words.get(1).map(String::as_str)) => {
            let note = if on { "macca.console.tool_opened" } else { "macca.console.tool_closed" };
            (Some(macca_locales::format(note, &[&tool.name(), &tool.command()])), Order::Show(tool, on))
        }
        [w, _] | [w, _, _] if w == "nuidev" => {
            let mut words = text.split_whitespace().skip(1).map(str::to_owned);
            (None, Order::Page(words.next().unwrap_or_default(), words.next()))
        }
        [w, ..] if w == "nuidev" => (Some(macca_locales::text("macca.console.nuidev_usage").to_owned()), Order::None),
        // La couche écrit « > texte » au journal, puis l'exécute.
        _ => return Order::Send(text.to_owned()),
    };
    lines.push_back(format!("> {text}"));
    lines.extend(note);
    order
}

impl Order {
    fn act(self) {
        match self {
            Order::Send(text) => macca_resources::console::capture(&text),
            Order::Quit => crate::host_api::quit_game(),
            Order::Disconnect => crate::multiplayer::disconnect(),
            Order::Page(resource, url) => macca_resources::console::add(&super::pages::dev(&resource, url.as_deref())),
            Order::Show(tool, on) => tools::show(tool, on),
            Order::None => {}
        }
    }
}

/// Une touche enfoncée, console ouverte. Elle les prend toutes.
pub fn key(vk: u16, ctrl: bool) -> bool {
    let known = if vk == VK_TAB { Some(completions()) } else { None };
    let mut order = Order::None;
    let mut copy = None;
    {
        let mut guard = state();
        let e = &mut *guard;
        match vk {
            VK_F8 | VK_ESCAPE => {
                drop(guard);
                set_open(false);
                return true;
            }
            VK_C if ctrl => copy = e.selection.filter(|(a, b)| a != b).map(|c| text_between(&e.lines, e.first, c)),
            // Coller une commande, une empreinte de musique.
            VK_V if ctrl => {
                if let Some(text) = pasted() {
                    let at = e.cursor.min(e.input.len());
                    let added: Vec<char> = text.chars().collect();
                    e.cursor = at + added.len();
                    e.input.splice(at..at, added);
                    e.rank = None;
                }
            }
            VK_RETURN => {
                let text = e.input.iter().collect::<String>().trim().to_owned();
                e.input.clear();
                e.cursor = 0;
                e.rank = None;
                e.scroll = 0;
                if !text.is_empty() && e.history.back() != Some(&text) {
                    e.history.push_back(text.clone());
                    while e.history.len() > HISTORY {
                        e.history.pop_front();
                    }
                }
                order = entered(&text, &mut e.lines);
            }
            VK_TAB => {
                if let Some((commands, resources)) = &known {
                    complete(e, commands, resources);
                }
            }
            VK_BACK => {
                let start = if ctrl { word_before(&e.input, e.cursor) } else { e.cursor.saturating_sub(1) };
                e.input.drain(start..e.cursor);
                e.cursor = start;
            }
            VK_DELETE => {
                let end = if ctrl { word_after(&e.input, e.cursor) } else { (e.cursor + 1).min(e.input.len()) };
                e.input.drain(e.cursor..end);
            }
            VK_LEFT => e.cursor = if ctrl { word_before(&e.input, e.cursor) } else { e.cursor.saturating_sub(1) },
            VK_RIGHT => e.cursor = if ctrl { word_after(&e.input, e.cursor) } else { (e.cursor + 1).min(e.input.len()) },
            VK_HOME if ctrl => e.scroll = usize::MAX,
            VK_END if ctrl => e.scroll = 0,
            VK_HOME => e.cursor = 0,
            VK_END => e.cursor = e.input.len(),
            VK_UP if !e.history.is_empty() => {
                let rank = match e.rank {
                    None => {
                        e.draft = e.input.clone();
                        e.history.len() - 1
                    }
                    Some(r) => r.saturating_sub(1),
                };
                e.rank = Some(rank);
                e.input = e.history[rank].chars().collect();
                e.cursor = e.input.len();
            }
            VK_DOWN => {
                if let Some(r) = e.rank {
                    if r + 1 < e.history.len() {
                        e.rank = Some(r + 1);
                        e.input = e.history[r + 1].chars().collect();
                    } else {
                        e.rank = None;
                        e.input = std::mem::take(&mut e.draft);
                    }
                    e.cursor = e.input.len();
                }
            }
            VK_PRIOR => e.scroll = e.scroll.saturating_add(e.page.max(1)),
            VK_NEXT => e.scroll = e.scroll.saturating_sub(e.page.max(1)),
            _ => {}
        }
        e.version += 1;
    }
    wake();
    order.act();
    if let Some(text) = copy
        && !clipboard(&text)
    {
        tracing::warn!(target: "macca_bridge", "console F8 : le presse-papiers n'a pas pris le texte choisi");
    }
    true
}

/// Un caractère tapé, console ouverte.
pub fn character(unit: u32) -> bool {
    if let Some(c) = char::from_u32(unit).filter(|c| !c.is_control()) {
        let mut e = state();
        let at = e.cursor.min(e.input.len());
        e.input.insert(at, c);
        e.cursor = at + 1;
        e.rank = None;
        e.version += 1;
        drop(e);
        wake();
    }
    true
}

/// La molette (120 par cran) : trois rangées par cran.
pub fn wheel(delta: i32) -> bool {
    let notches = if delta / 120 == 0 { delta.signum() } else { delta / 120 };
    let mut e = state();
    let step = 3 * notches.unsigned_abs() as usize;
    e.scroll = if notches > 0 { e.scroll.saturating_add(step) } else { e.scroll.saturating_sub(step) };
    e.version += 1;
    drop(e);
    wake();
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mouse {
    Down,
    Move,
    Up,
}

/// La souris, en points de l'image (`height` : celle de l'image). Le bord du bas se tire ; dans le journal, le bouton
/// tenu choisit du texte.
pub fn mouse(what: Mouse, x: i32, y: i32, height: u32) -> bool {
    if height == 0 {
        return true;
    }
    if what == Mouse::Down && tools::click(x, y) {
        state().version += 1;
        wake();
        return true;
    }
    let mut guard = state();
    let e = &mut *guard;
    let edge = (e.height * height as f32).round() as i32;
    let near = (y - edge).abs() <= EDGE_GRIP;
    let was_on_edge = e.hovering || e.dragging;
    match what {
        Mouse::Down => {
            if near {
                e.dragging = true;
            } else {
                let place = place_at(&e.map, x, y, false);
                e.selection = place.map(|p| (p, p));
                e.selecting = place.is_some();
            }
            e.version += 1;
        }
        Mouse::Move => {
            if e.dragging {
                let h = (y as f32 / height as f32).clamp(HEIGHT_MIN, HEIGHT_MAX);
                if (h - e.height).abs() > f32::EPSILON {
                    e.height = h;
                    e.version += 1;
                }
            } else if e.selecting {
                if let (Some((start, here)), Some(place)) = (e.selection, place_at(&e.map, x, y, true))
                    && place != here
                {
                    e.selection = Some((start, place));
                    e.version += 1;
                }
            } else if near != e.hovering {
                e.hovering = near;
                e.version += 1;
            }
        }
        Mouse::Up => {
            if e.dragging {
                e.dragging = false;
                e.version += 1;
            }
            if std::mem::take(&mut e.selecting) {
                if e.selection.is_some_and(|(a, b)| a == b) {
                    e.selection = None;
                }
                e.version += 1;
            }
        }
    }
    let on_edge = e.hovering || e.dragging;
    drop(guard);
    if on_edge != was_on_edge {
        super::refresh_input();
    }
    wake();
    true
}

// --------------------------------------------------------------------------------
// Le dessin, sur le fil de la console.
// --------------------------------------------------------------------------------

fn colour_of(line: &str) -> Rgb {
    if line.starts_with("> ") {
        return theme::ACCENT;
    }
    let low = line.to_lowercase();
    if low.contains("error") || low.contains("erreur") || low.contains("panic") { theme::ERROR } else { theme::TEXT }
}

/// Peint le panneau, `width` sur `height`.
fn paint(width: u32, height: u32, scale: Scale) -> Option<Canvas> {
    let mut c = Canvas::new(width, height)?;
    let font = scale.font(15);
    let margin = scale.px(12) as i32;
    let edge = scale.px(3).max(2);
    let rule = scale.line();
    let row_height = c.line_height(font) + scale.px(3) as i32;
    let y_edge = height as i32 - edge as i32;
    let y_input = (y_edge - margin / 2 - row_height).max(0);
    let y_rule = (y_input - margin / 2).max(0);
    c.clear(theme::BG);
    let under_bar = tools::paint_bar(&mut c, scale) + margin / 2;
    let log_height = (y_rule - under_bar).max(0);
    let visible = (log_height / row_height).max(1) as usize;
    let room = (width as i32 - 2 * margin).max(1);

    let (lines, number, selection, input, cursor, scroll, edge_lit, empty) = {
        let e = state();
        let need = visible.saturating_add(e.scroll).min(e.lines.len());
        let lines: Vec<String> = e.lines.iter().skip(e.lines.len() - need).cloned().collect();
        let number = e.first + (e.lines.len() - need) as u64;
        let selection = e.selection.filter(|(a, b)| a != b).map(ordered);
        (lines, number, selection, e.input.clone(), e.cursor.min(e.input.len()), e.scroll, e.hovering || e.dragging, e.lines.is_empty())
    };

    // Les lignes trop longues passent à la rangée suivante ; chaque rangée garde sa ligne et ses caractères.
    let mut rows: Vec<(String, Rgb, Row)> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let colour = colour_of(l);
        let line = number + i as u64;
        let mut rest = l.as_str();
        let mut at = 0;
        if rest.is_empty() {
            rows.push((String::new(), colour, Row { line, start: 0, len: 0, y: 0 }));
        }
        while !rest.is_empty() {
            let part = c.fitted(rest, font, room);
            let n = if part.is_empty() { rest.chars().next().map_or(rest.len(), char::len_utf8) } else { part.len() };
            let len = rest[..n].chars().count();
            rows.push((rest[..n].to_owned(), colour, Row { line, start: at, len, y: 0 }));
            at += len;
            rest = &rest[n..];
        }
    }
    let top = rows.len().saturating_sub(visible);
    let scroll = scroll.min(top);
    let end = rows.len() - scroll;
    let start = end.saturating_sub(visible);
    for (i, (_, _, r)) in rows[start..end].iter_mut().enumerate() {
        r.y = under_bar + i as i32 * row_height;
    }
    let advance = c.text_width("MMMMMMMMMM", font) as f32 / 10.0;
    {
        let mut e = state();
        e.page = visible;
        if e.scroll > top {
            e.scroll = top;
        }
        let map_rows = rows[start..end].iter().map(|(_, _, r)| *r).collect();
        e.map = Map { rows: map_rows, margin, advance, row_height };
    }

    if empty {
        c.text(margin, under_bar, macca_locales::text("macca.console.hint"), font, theme::MUTED);
    }
    for (text, colour, r) in &rows[start..end] {
        if let Some((a, b)) = selection
            && (a.line..=b.line).contains(&r.line)
        {
            let from = if r.line == a.line { a.column.max(r.start) } else { r.start };
            let to = if r.line == b.line { b.column.min(r.start + r.len) } else { r.start + r.len };
            if to > from {
                let byte = |k: usize| text.char_indices().nth(k - r.start).map_or(text.len(), |(o, _)| o);
                let x0 = margin + c.text_width(&text[..byte(from)], font);
                let x1 = margin + c.text_width(&text[..byte(to)], font);
                c.fill_rect(x0.max(0) as u32, r.y.max(0) as u32, x1.max(0) as u32, (r.y + row_height).max(0) as u32, theme::SELECTION);
            }
        }
        c.text(margin, r.y, text, font, *colour);
    }
    if scroll > 0 {
        let note = macca_locales::format("macca.console.rows_below", &[&scroll]);
        c.text_right(width as i32 - margin, (y_rule - row_height).max(0), &note, font, theme::ACCENT);
    }
    c.fill_rect(0, y_rule as u32, width, (y_rule as u32 + rule).min(height), theme::DIVIDER);

    // La ligne de saisie : l'invite, le texte (décalé quand le curseur sortirait), le curseur.
    let prompt = "> ";
    let x0 = margin + c.text_width(prompt, font);
    let room = (width as i32 - margin - x0).max(1);
    let before: String = input[..cursor].iter().collect();
    let all: String = input.iter().collect();
    let before_width = c.text_width(&before, font);
    let shift = (before_width - (room - margin)).max(0);
    c.text(x0 - shift, y_input, &all, font, theme::TEXT);
    c.fill_rect(0, y_input as u32, x0.max(0) as u32, (y_input + row_height).min(height as i32) as u32, theme::BG);
    c.text(margin, y_input, prompt, font, theme::ACCENT);
    let xc = (x0 - shift + before_width).clamp(0, width as i32 - 1) as u32;
    let thick = scale.px(2).max(1);
    c.fill_rect(xc, (y_input + 2) as u32, (xc + thick).min(width), (y_input + row_height - 2).max(y_input + 3) as u32, theme::TEXT);

    c.fill_rect(0, y_edge.max(0) as u32, width, height, if edge_lit { theme::ACCENT } else { theme::BORDER });
    Some(c)
}

/// Copie `canvas` dans `pixels` (lignes de `width * 4` octets) à `(x, y)`, opaque.
fn place(pixels: &mut [u8], width: u32, canvas: &Canvas, (x, y): (u32, u32)) {
    let from = canvas.pixels();
    let w = canvas.width.min(width.saturating_sub(x)) as usize;
    for row in 0..canvas.height as usize {
        let to_at = ((y as usize + row) * width as usize + x as usize) * 4;
        let Some(to) = pixels.get_mut(to_at..to_at + w * 4) else { break };
        let from_at = row * canvas.width as usize * 4;
        for (t, f) in to.chunks_exact_mut(4).zip(from[from_at..from_at + w * 4].chunks_exact(4)) {
            t.copy_from_slice(&[f[0], f[1], f[2], 0xFF]);
        }
    }
}

/// Le fil de la console : il prend les lignes de la couche, repeint quand il faut, et prête l'image au moteur.
pub(super) fn thread() {
    let mut picture: Option<Picture> = None;
    let mut painted: Option<(u64, u32, u32, u8)> = None;
    let mut last_paint: Option<Instant> = None;
    let mut panels = tools::Panels::default();
    // Les panneaux changés depuis le dernier dessin, et où il les a mis : (gauche, haut, largeur, hauteur).
    let mut dirty = 0;
    let mut boxes: Vec<[u32; 4]> = Vec::new();
    loop {
        {
            let (m, c) = &WAKE;
            let mut woken = m.lock().unwrap_or_else(|e| e.into_inner());
            let wait = if is_open() || tools::all_shown() != 0 { BETWEEN_PAINTS } else { Duration::from_millis(250) };
            if !*woken {
                woken = c.wait_timeout(woken, wait).map(|(g, _)| g).unwrap_or_else(|e| e.into_inner().0);
            }
            *woken = false;
        }
        let (open, shown) = (is_open(), tools::all_shown());
        if open {
            let new = macca_resources::console::take();
            if !new.is_empty() {
                let mut e = state();
                for l in new {
                    for part in l.split('\n') {
                        e.lines.push_back(part.trim_end_matches('\r').to_owned());
                    }
                }
                while e.lines.len() > LINES {
                    e.lines.pop_front();
                    e.first += 1;
                }
                let first = Place { line: e.first, column: 0 };
                if let Some((a, b)) = e.selection {
                    e.selection = if a.max(b) < first { None } else { Some((a.max(first), b.max(first))) };
                }
                e.version += 1;
            }
        }
        if !open && shown == 0 {
            panels = tools::Panels::default();
            if let Some(old) = picture.take() {
                crate::host_api::image(crate::host_api::OVER, None);
                // Retirée au moteur avant de partir : libérée d'abord, il la lisait encore.
                drop(old);
                painted = None;
            }
            continue;
        }
        let (width, height) = crate::host_api::picture_size();
        if width == 0 || height == 0 {
            continue;
        }
        let scale = Scale::for_picture(height);
        dirty |= panels.refresh(width, height, scale);
        let (version, panel) = {
            let e = state();
            (e.version, if open { ((e.height * height as f32).round() as u32).clamp(1, height) } else { 0 })
        };
        let key = (version, width, panel, shown);
        if painted == Some(key) && dirty == 0 {
            continue;
        }
        if last_paint.is_some_and(|t| t.elapsed() < BETWEEN_PAINTS) {
            continue;
        }
        let margin = scale.px(12);
        let placed = panels.placed(width, height, if panel > 0 { panel + margin } else { margin }, margin);
        let total = placed.iter().map(|(_, b, (_, y))| y + b.height).fold(panel, u32::max).clamp(1, height);
        // Des chiffres qui changent ne repeignent que les lignes de leur panneau : ni la console au-dessus, ni les autres.
        let now: Vec<[u32; 4]> = placed.iter().map(|(_, b, (x, y))| [*x, *y, b.width, b.height]).collect();
        let whole = painted != Some(key) || now != boxes || now.iter().any(|b| b[1] < panel) || picture.as_ref().is_none_or(|p| p.height != total);
        boxes = now;
        let changed = placed.iter().filter(|(bit, ..)| dirty & bit != 0).map(|(_, b, (_, y))| (*y, y + b.height));
        let rows = if whole { (0, total) } else { changed.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap_or((0, 0)) };
        let console = if whole && open { paint(width, panel, scale) } else { None };
        if picture.as_ref().is_none_or(|p| (p.width, p.height) != (width, total)) {
            let new = Picture::new(width, total);
            let old = picture.replace(new);
            if let Some(p) = &picture {
                crate::host_api::image(crate::host_api::OVER, Some(p.memory()));
            }
            // Le moteur ne lit plus l'ancienne : elle peut partir.
            drop(old);
        }
        if let Some(p) = picture.as_mut() {
            p.write(rows, false, |pixels| {
                let line = width as usize * 4;
                pixels[rows.0 as usize * line..rows.1 as usize * line].fill(0);
                if let Some(c) = &console {
                    place(pixels, width, c, (0, 0));
                }
                for (_, b, at) in placed.iter().filter(|(_, b, (_, y))| *y < rows.1 && y + b.height > rows.0) {
                    place(pixels, width, b, *at);
                }
            });
        }
        dirty = 0;
        painted = Some(key);
        last_paint = Some(Instant::now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_input(text: &str) -> State {
        State {
            lines: VecDeque::new(),
            input: text.chars().collect(),
            cursor: text.chars().count(),
            history: VecDeque::new(),
            rank: None,
            draft: Vec::new(),
            scroll: 0,
            page: 10,
            height: HEIGHT_START,
            dragging: false,
            hovering: false,
            version: 1,
            first: 0,
            selection: None,
            selecting: false,
            map: Map { rows: Vec::new(), margin: 0, advance: 1.0, row_height: 1 },
        }
    }

    #[test]
    fn words_for_ctrl() {
        let s: Vec<char> = "start  macca-example".chars().collect();
        assert_eq!(word_before(&s, s.len()), 7);
        assert_eq!(word_before(&s, 7), 0);
        assert_eq!(word_after(&s, 0), 7);
        assert_eq!(word_after(&s, 7), s.len());
    }

    #[test]
    fn tab_completes() {
        let commands: Vec<String> = ["disconnect", "ensure", "resmon", "resources", "restart"].map(String::from).into();
        let resources: Vec<String> = ["macca-example-loop", "macca-example-natives"].map(String::from).into();
        let text = |e: &State| e.input.iter().collect::<String>();
        let mut e = with_input("dis");
        complete(&mut e, &commands, &resources);
        assert_eq!((text(&e), e.cursor), ("disconnect ".to_owned(), 11));
        let mut e = with_input("res");
        complete(&mut e, &commands, &resources);
        assert_eq!(e.lines.back().map(String::as_str), Some("  resmon   resources   restart"));
        let mut e = with_input("ensure MACCA-ex");
        complete(&mut e, &commands, &resources);
        assert_eq!(text(&e), "ensure macca-example-");
        let mut e = with_input("resmon ");
        complete(&mut e, &commands, &resources);
        assert_eq!(e.lines.back().map(String::as_str), Some("  1   0"));
    }

    #[test]
    fn line_colours() {
        assert_eq!(colour_of("> help"), theme::ACCENT);
        assert_eq!(colour_of("[macca-a] Error: x"), theme::ERROR);
        assert_eq!(colour_of("[macca-a] ready"), theme::TEXT);
    }

    #[test]
    fn chosen_text() {
        let lines: VecDeque<String> = ["> start macca-a", "[macca-a] prête : « page »", "fin"].map(String::from).into();
        let p = |line, column| Place { line, column };
        assert_eq!(text_between(&lines, 10, (p(11, 10), p(11, 15))), "prête");
        assert_eq!(text_between(&lines, 10, (p(12, 3), p(10, 2))), "start macca-a\r\n[macca-a] prête : « page »\r\nfin");
        assert_eq!(text_between(&lines, 10, (p(9, 0), p(10, 99))), "> start macca-a");
    }

    #[test]
    fn place_under_the_mouse() {
        let map = Map {
            rows: vec![Row { line: 4, start: 0, len: 10, y: 12 }, Row { line: 4, start: 10, len: 3, y: 32 }, Row { line: 5, start: 0, len: 0, y: 52 }],
            margin: 12,
            advance: 8.0,
            row_height: 20,
        };
        let p = |line, column| Some(Place { line, column });
        assert_eq!(place_at(&map, 12 + 3 * 8, 15, false), p(4, 3));
        assert_eq!(place_at(&map, 12 + 8, 40, false), p(4, 11));
        assert_eq!(place_at(&map, 900, 40, false), p(4, 13));
        assert_eq!(place_at(&map, 50, 2, false), None);
        assert_eq!(place_at(&map, 50, 2, true), p(4, 0));
        assert_eq!(place_at(&map, 50, 500, true), p(5, 0));
    }

    /// La console et resmon en images, sans le jeu, dans le dossier `MACCA_CONSOLE_OUT` (`console-1920x432.bgra`) : `cargo test -p macca-bridge -- --ignored a_picture_of_the_console`.
    #[test]
    #[ignore]
    fn a_picture_of_the_console() {
        let out = std::path::PathBuf::from(std::env::var_os("MACCA_CONSOLE_OUT").expect("MACCA_CONSOLE_OUT"));
        // La langue de Windows, ou celle de MACCA_MENU_LANGUAGE.
        macca_locales::initialize(None);
        let lines = [
            "Macca 0.6.0, connecté à play.exemple.fr", "[loadscreen] fermé par ShutdownLoadingScreen", "[macca-admin-menu] prêt : F6 ouvre le menu", "> resources",
            "  macca-base   démarrée", "  macca-admin-menu   démarrée", "[mon-garage] Error: client.lua:42: attempt to index a nil value (local 'vehicle')", "[mon-garage]   in function 'openGarage'", "[mon-garage] took 6.40 ms in one tick",
        ];
        *state() = State { lines: lines.map(String::from).into(), ..with_input("ensure mon-gar") };
        let save = |name: &str, c: Canvas| std::fs::write(out.join(format!("{name}-{}x{}.bgra", c.width, c.height)), c.pixels()).unwrap();
        save("console", paint(1920, 432, Scale::for_picture(1080)).unwrap());
        let line = |resource: &str, server, us_mean, max_us, memory| macca_resources::ResmonLine { resource: resource.into(), server, us_mean, max_us, total_us: 0, memory, sent: 0, us_cleanup: 0, threads: 1, handlers: 1 };
        let lines = [line("macca-admin-menu", false, 21.0, 90, 1 << 20), line("mon-garage", false, 710.0, 6_400, 3 << 20), line("mon-garage", true, 140.0, 900, 2 << 20), line("mon-hud", false, 180.0, 420, 1 << 20)];
        let table = macca_resources::resmon::marked(&lines);
        save("resmon", tools::paint_table(&Tool::Resources.title(), &table, 1920, 1080, Scale::for_picture(1080)).unwrap());
        for (name, c) in ["frames", "network", "events", "pages"].into_iter().zip(tools::tests::paint(Scale::for_picture(1080))) {
            save(name, c.unwrap());
        }
        // Deux outils ouverts : leurs boutons le montrent.
        tools::show(Tool::Frames, true);
        tools::show(Tool::Events, true);
        save("console-outils", paint(1920, 432, Scale::for_picture(1080)).unwrap());
        assert!(tools::click(40, 10) && tools::shown(Tool::Resources) && !tools::click(40, 200));
        Tool::ALL.into_iter().for_each(|t| tools::show(t, false));
    }

    #[test]
    fn a_tool_opens_by_its_command() {
        let mut lines = VecDeque::new();
        assert!(matches!(entered("netgraph 1", &mut lines), Order::Show(Tool::Network, true)) && matches!(entered("Quit", &mut lines), Order::Quit));
        assert!(matches!(entered("ensure a", &mut lines), Order::Send(t) if t == "ensure a") && matches!(entered("  ", &mut lines), Order::None));
        assert_eq!(lines.len(), 3, "les deux premières, et ce que la console en dit : {lines:?}");
        assert_eq!(tool_order("resmon", Some("1")), Some((Tool::Resources, true)));
        assert_eq!((tool_order("resmon", None), tool_order("framegraph", Some("x")), tool_order("autre", Some("1"))), (None, None, None));
        assert_eq!(tool_order("netgraph", Some("off")), Some((Tool::Network, false)));
        assert!(tool_order("netgraph", None).is_some_and(|(t, _)| t == Tool::Network));
    }

    #[test]
    fn a_panel_paints() {
        let c = paint(800, 300, Scale::for_picture(923)).expect("le panneau");
        assert_eq!((c.width, c.height), (800, 300));
    }
}
