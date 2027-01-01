//! Les outils de la console F8. Un bouton chacun, en haut de la console ; son
//! panneau, à droite, reste à l'écran la console fermée. Un outil fermé ne mesure rien et ne dessine rien.

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use macca_link::frames::NetStats;
use macca_locales::{format as say, text};
use macca_resources::ScriptValue;
use macca_resources::resmon::Choice;
use macca_resources::traffic::{self, Count, Seen, Way};

use super::canvas::{Canvas, Rgb, Scale, theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Tool {
    /// Le temps que prend chaque ressource (`resmon`).
    Resources,
    /// Le temps de chaque image du jeu.
    Frames,
    /// La connexion au serveur.
    Network,
    /// Ce que les scripts échangent.
    Events,
    /// Le temps que prend chaque page.
    Pages,
}

impl Tool {
    pub const ALL: [Tool; 5] = [Tool::Resources, Tool::Frames, Tool::Network, Tool::Events, Tool::Pages];

    /// Sa commande, à la console : `1` l'ouvre, `0` le ferme. Des noms qu'aucune ressource ne prend : la console les garde pour elle.
    pub fn command(self) -> &'static str {
        ["resmon", "framegraph", "netgraph", "eventmon", "pagemon"][self as usize]
    }

    pub fn name(self) -> &'static str {
        text(["macca.console.tool_resources", "macca.console.tool_frames", "macca.console.tool_network", "macca.console.tool_events", "macca.console.tool_pages"][self as usize])
    }

    /// En haut de son panneau : son nom, et la commande qui le ferme.
    pub fn title(self) -> String {
        say("macca.console.tool_title", &[&self.name(), &self.command()])
    }

    pub fn from_command(word: &str) -> Option<Tool> {
        Tool::ALL.into_iter().find(|t| t.command() == word)
    }
}

/// La commande de l'enregistreur, après celles des panneaux.
const PROFILER: &str = "profiler";

static SHOWN: AtomicU8 = AtomicU8::new(0);
/// Ceux que le serveur laisse à ce joueur, un bit chacun, l'enregistreur le dernier.
static ALLOWED: AtomicU8 = AtomicU8::new(u8::MAX);

/// Un outil réservé n'a pas de bouton ; sa commande dit pourquoi.
pub fn allowed(command: &str) -> bool {
    let rank = Tool::from_command(command).map_or(Tool::ALL.len(), |t| t as usize);
    ALLOWED.load(Relaxed) & 1 << rank != 0
}

/// Relit ce que le serveur permet (`console_playerTools`) ; sur le fil du jeu. Vrai si cela a changé.
pub fn follow_rights() -> bool {
    let commands = Tool::ALL.map(Tool::command).into_iter().chain([PROFILER]);
    let now = commands.enumerate().filter(|(_, c)| macca_resources::reserved::may_use(c)).fold(0, |all, (rank, _)| all | 1 << rank);
    let changed = ALLOWED.swap(now, Relaxed) != now;
    if changed {
        Tool::ALL.into_iter().filter(|t| !allowed(t.command())).for_each(|t| show(t, false));
    }
    changed
}

pub fn shown(t: Tool) -> bool {
    SHOWN.load(Relaxed) & 1 << t as u8 != 0
}

/// Ceux dont le panneau est à l'écran, un bit chacun.
pub fn all_shown() -> u8 {
    SHOWN.load(Relaxed)
}

/// Ouvre ou ferme son panneau. Il repart de zéro : rien ne s'est mesuré pendant qu'il était fermé.
pub fn show(t: Tool, on: bool) {
    if shown(t) == on {
        return;
    }
    match t {
        Tool::Resources => {}
        Tool::Frames => *lock(&FRAMES) = Frames::new(),
        Tool::Network => {
            lock(&NETWORK).clear();
            crate::multiplayer::watch_network(on);
        }
        Tool::Events => traffic::watch(on),
        Tool::Pages => {
            no_pages();
            super::pages::measure(on);
        }
    }
    if on { SHOWN.fetch_or(1 << t as u8, Relaxed) } else { SHOWN.fetch_and(!(1 << t as u8), Relaxed) };
}

/// Une ligne d'un tableau, et si elle vaut un coup d'œil : elle est alors rose.
pub type Line = (String, bool);

/// Une courbe est grise ; seul ce qui cloche est rose. Rouge et rose se confondraient.
const QUIET: Rgb = (0x7d, 0x78, 0x88);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

// --------------------------------------------------------- les images du jeu

/// Autant de colonnes sur la courbe : cinq secondes à 60 images par seconde.
const COLUMNS: usize = 300;

struct Frames {
    last: Option<Instant>,
    /// En microsecondes, la plus récente à la fin.
    times: VecDeque<u32>,
}

impl Frames {
    const fn new() -> Frames {
        Frames { last: None, times: VecDeque::new() }
    }
}

static FRAMES: Mutex<Frames> = Mutex::new(Frames::new());

/// À chaque image du jeu, sur son fil.
pub fn frame() {
    if !shown(Tool::Frames) {
        return;
    }
    let now = Instant::now();
    let mut f = lock(&FRAMES);
    if let Some(last) = f.last.replace(now) {
        if f.times.len() == COLUMNS {
            f.times.pop_front();
        }
        f.times.push_back((now - last).as_micros().min(1_000_000) as u32);
    }
}

/// Au-delà, l'image se voit : moitié plus longue que l'ordinaire, et de six millisecondes au moins.
fn hitch(median: u32) -> u32 {
    median + (median / 2).max(6_000)
}

/// La plus haute durée de la courbe. Fixe : une échelle qui suit l'image la plus longue ferait bouger toutes les autres.
const TOP_US: u32 = 50_000;

fn paint_frames(times: &[u32], scale: Scale) -> Option<Canvas> {
    let mut sorted = times.to_vec();
    sorted.sort_unstable();
    let at = |part: f32| sorted.get(((sorted.len().max(1) - 1) as f32 * part) as usize).copied().unwrap_or(0);
    let mean = times.iter().map(|t| u64::from(*t)).sum::<u64>() as f32 / times.len().max(1) as f32;
    let (median, worst) = (at(0.5), at(1.0));
    let hitches = times.iter().filter(|t| **t > hitch(median)).count();
    let ms = |us: f32| format!("{:5.1}", us / 1000.0);
    let rate = if mean > 0.0 { 1e6 / mean } else { 0.0 };
    let lines = [
        say("macca.console.frames_now", &[&format!("{rate:4.0}"), &ms(mean), &ms(worst as f32)]),
        say("macca.console.frames_slow", &[&ms(at(0.99) as f32), &format!("{hitches:3}")]),
    ];
    let bars = times.iter().map(|t| (*t as f32 / TOP_US as f32, if *t > hitch(median) { theme::ACCENT } else { QUIET }));
    // Les deux repères que tout joueur connaît.
    paint_graph(Tool::Frames, &lines, bars, &[(1e6 / 30.0 / TOP_US as f32, "30"), (1e6 / 60.0 / TOP_US as f32, "60")], scale)
}

// --------------------------------------------------------- le réseau

/// Entre deux relevés du programme réseau.
pub const NETWORK_EVERY: Duration = Duration::from_millis(200);

/// Les derniers relevés, avec leur heure : une minute.
static NETWORK: Mutex<VecDeque<(Instant, NetStats)>> = Mutex::new(VecDeque::new());

/// Un relevé arrive du programme réseau.
pub fn network(s: NetStats) {
    let mut n = lock(&NETWORK);
    if n.len() > COLUMNS {
        n.pop_front();
    }
    n.push_back((Instant::now(), s));
}

/// La plus basse échelle où tout tient, en octets par seconde : elle ne change que par paliers de quatre.
fn network_top(most: f32) -> f32 {
    let mut top = 64.0 * 1024.0;
    while top < most {
        top *= 4.0;
    }
    top
}

fn speed(bytes: f32) -> String {
    if bytes < 1024.0 * 1024.0 { say("macca.console.kib", &[&format!("{:6.1}", bytes / 1024.0)]) } else { say("macca.console.mib", &[&format!("{:6.2}", bytes / 1024.0 / 1024.0)]) }
}

fn paint_network(all: &[(Instant, NetStats)], scale: Scale) -> Option<Canvas> {
    let Some((_, last)) = all.last() else {
        return paint_graph(Tool::Network, &[text("macca.console.network_none").to_owned(), String::new()], std::iter::empty(), &[], scale);
    };
    // Une connexion reprise repart de zéro : ce relevé-là ne compte pas.
    let rate = |a: &(Instant, NetStats), b: &(Instant, NetStats), of: fn(&NetStats) -> u64| of(&b.1).saturating_sub(of(&a.1)) as f32 / (b.0 - a.0).as_secs_f32().max(0.001);
    let received: Vec<f32> = all.windows(2).map(|w| rate(&w[0], &w[1], |s| s.received)).collect();
    // Les chiffres suivent les deux dernières secondes : assez pour se lire.
    let recent = &all[all.len().saturating_sub(11)..];
    let over = |of: fn(&NetStats) -> u64| rate(&recent[0], &recent[recent.len() - 1], of);
    let (sent_packets, lost) = (over(|s| s.sent_packets), over(|s| s.lost_packets));
    let lines = [
        say("macca.console.network_trip", &[&format!("{:4.0}", last.round_trip_us as f32 / 1000.0), &format!("{:4.1}", if sent_packets > 0.0 { 100.0 * lost / sent_packets } else { 0.0 })]),
        say("macca.console.network_flow", &[&speed(over(|s| s.received)), &speed(over(|s| s.sent))]),
    ];
    let top = network_top(received.iter().copied().fold(0.0, f32::max));
    let mark = if top < 1024.0 * 1024.0 { say("macca.console.kib", &[&(top / 1024.0)]) } else { say("macca.console.mib", &[&(top / 1024.0 / 1024.0)]) };
    paint_graph(Tool::Network, &lines, received.iter().map(|r| (r / top, QUIET)), &[(1.0, mark.trim())], scale)
}

// --------------------------------------------------------- les événements

const EVENTS_SHOWN: usize = 14;
const NAME_WIDTH: usize = 40;

/// Un nom à sa largeur : trop long, il est coupé.
fn cut(name: &str, width: usize) -> String {
    match name.char_indices().nth(width) {
        Some(_) => name.chars().take(width - 1).chain(['…']).collect(),
        None => name.to_owned(),
    }
}

/// Les chiffres suivent ce temps.
const EVENTS_OVER: Duration = Duration::from_secs(2);

/// Au-delà de tant de fois par seconde, ou de tant de Ko par seconde, un échange se dit presque toujours autrement.
const EVENTS_HEAVY: (f32, f32) = (30.0, 64.0);

/// Les lignes du tableau : les plus lourds des deux dernières secondes, puis ceux qui se sont tus, du plus lourd au plus léger depuis l'ouverture.
fn events(before: &Seen, now: &Seen, seconds: f32) -> Vec<Line> {
    let mut lines: Vec<(&(Way, String), Count, Count)> = now
        .iter()
        .map(|(key, all)| {
            let old = before.get(key).copied().unwrap_or_default();
            (key, Count { times: all.times.saturating_sub(old.times), bytes: all.bytes.saturating_sub(old.bytes) }, *all)
        })
        .collect();
    // À égalité, par nom : une ligne ne change pas de place sans raison.
    lines.sort_unstable_by(|a, b| (b.1.bytes, b.2.bytes, a.0).cmp(&(a.1.bytes, a.2.bytes, b.0)));
    let way = |w: Way| text(["macca.console.way_received", "macca.console.way_sent", "macca.console.way_page"][w as usize]);
    let header = format!("{:NAME_WIDTH$}  {:8}  {:>7}  {:>9}  {:>10}", text("macca.console.event"), text("macca.console.way"), text("macca.console.per_second"), text("macca.console.kib_per_second"), text("macca.console.total"));
    let row = |(key, new, all): &(&(Way, String), Count, Count)| {
        let (times, weight) = (new.times as f32 / seconds, new.bytes as f32 / 1024.0 / seconds);
        let line = format!("{:NAME_WIDTH$}  {:8}  {times:>7.1}  {weight:>9.1}  {:>10.1}", cut(&key.1, NAME_WIDTH), way(key.0), all.bytes as f32 / 1024.0);
        (line, times > EVENTS_HEAVY.0 || weight > EVENTS_HEAVY.1)
    };
    std::iter::once((header, false)).chain(lines.iter().take(EVENTS_SHOWN).map(row)).collect()
}

// --------------------------------------------------------- les pages

/// Le dernier relevé des pages, prêt à montrer.
static PAGES: Mutex<Vec<Line>> = Mutex::new(Vec::new());
const PAGES_SHOWN: usize = 14;
/// Une page qui prend plus de tant de millisecondes par seconde travaille sans arrêt, ou trop à la fois.
const PAGE_HEAVY: f64 = 50.0;
const PAGE_WIDTH: usize = 24;

pub fn no_pages() {
    lock(&PAGES).clear();
}

/// Un relevé arrive du programme des pages.
pub fn pages(v: &ScriptValue) {
    if let Some(lines) = page_lines(v) {
        *lock(&PAGES) = lines;
    }
}

/// `pages`, une liste par page (nom, millisecondes par seconde, animations, éléments, sa fonction la plus lourde) ; `rest`, le temps de mise en page et de dessin, que personne ne signe ;
/// `painted`, les images peintes par seconde.
fn page_lines(v: &ScriptValue) -> Option<Vec<Line>> {
    let number = |name: &str| v.field(name).and_then(ScriptValue::as_float).unwrap_or(0.0);
    let Some(ScriptValue::List(all)) = v.field("pages") else { return None };
    let row = |name: &str, ms: f64, animations: String, elements: String, top: &str| {
        format!("{:PAGE_WIDTH$}  {ms:>6.1}  {animations:>10}  {elements:>8}  {:NAME_WIDTH$}", cut(name, PAGE_WIDTH), cut(top, NAME_WIDTH))
    };
    let [page, time, animations, elements, heaviest] = ["page", "ms_per_second", "animations", "elements", "heaviest"].map(|k| macca_locales::format(&format!("macca.console.{k}"), &[]));
    let mut lines = vec![(format!("{page:PAGE_WIDTH$}  {time:>6}  {animations:>10}  {elements:>8}  {heaviest:NAME_WIDTH$}"), false)];
    for p in all.iter().take(PAGES_SHOWN) {
        let ScriptValue::List(p) = p else { continue };
        let at = |i: usize| p.get(i);
        let name = at(0).and_then(ScriptValue::as_text).unwrap_or("");
        let ms = at(1).and_then(ScriptValue::as_float).unwrap_or(0.0);
        // La nôtre porte le texte des scripts et la saisie : elle n'a rien à dire du reste.
        let count = |i: usize| if name.is_empty() { String::new() } else { at(i).and_then(ScriptValue::as_integer).unwrap_or(0).to_string() };
        lines.push((row(if name.is_empty() { "Macca" } else { name }, ms, count(2), count(3), at(4).and_then(ScriptValue::as_text).unwrap_or("")), ms > PAGE_HEAVY));
    }
    lines.push((row(text("macca.console.pages_drawing"), number("rest"), String::new(), String::new(), &say("macca.console.pages_painted", &[&number("painted")])), false));
    Some(lines)
}

// --------------------------------------------------------- le dessin

/// Une boîte de `inside` pixels, son titre écrit ; rend aussi la hauteur d'une ligne et le haut de ce qui suit.
fn boxed(title: &str, inside: (i32, i32), scale: Scale) -> Option<(Canvas, i32, i32)> {
    let (font, margin, rule) = (scale.font(13), scale.px(10) as i32, scale.line());
    let row = Canvas::new(1, 1)?.line_height(font) + scale.px(2) as i32;
    let (w, h) = ((inside.0 + 2 * margin).max(1) as u32, (row + inside.1 + 2 * margin).max(1) as u32);
    let mut c = Canvas::new(w, h)?;
    c.fill_rect(0, 0, w, h, theme::BORDER);
    c.fill_rect(rule, rule, w.saturating_sub(rule), h.saturating_sub(rule), theme::BG);
    c.text(margin, margin, title, font, theme::ACCENT);
    Some((c, row, margin + row))
}

/// Un titre et un tableau, dans une boîte aussi large que son texte ; ce qui ne tient pas se compte.
pub fn paint_table(title: &str, lines: &[Line], max_width: u32, max_height: u32, scale: Scale) -> Option<Canvas> {
    let room = rows_in(max_height, scale)?;
    let (shown, rest) = if lines.len() > room { (&lines[..room - 1], lines.len() - (room - 1)) } else { (lines, 0) };
    paint_rows(title, shown, rest, max_width, scale)
}

fn row_height(c: &Canvas, scale: Scale) -> i32 {
    c.line_height(scale.font(13)) + scale.px(2) as i32
}

/// Les rangées qui tiennent dans cette hauteur, sous le titre.
fn rows_in(max_height: u32, scale: Scale) -> Option<usize> {
    let row = row_height(&Canvas::new(1, 1)?, scale);
    Some(((max_height as i32 - 2 * scale.px(10) as i32) / row - 1).max(1) as usize)
}

/// Ces lignes, et combien n'y sont pas.
fn paint_rows(title: &str, shown: &[Line], rest: usize, max_width: u32, scale: Scale) -> Option<Canvas> {
    let (font, margin) = (scale.font(13), scale.px(10) as i32);
    let measure = Canvas::new(1, 1)?;
    let note = (rest > 0).then(|| say("macca.console.resmon_more", &[&rest]));
    let wide = std::iter::once(title).chain(shown.iter().map(|(l, _)| l.as_str())).chain(note.as_deref()).map(|t| measure.text_width(t, font)).max().unwrap_or(0);
    let rows = shown.len() + usize::from(note.is_some());
    let (mut c, row, mut y) = boxed(title, (wide.min(max_width as i32 - 2 * margin), rows as i32 * row_height(&measure, scale)), scale)?;
    for (i, (l, look)) in shown.iter().enumerate() {
        c.text(margin, y, l, font, if i == 0 { theme::MUTED } else if *look { theme::ACCENT } else { theme::TEXT });
        y += row;
    }
    if let Some(n) = &note {
        c.text(margin, y, n, font, theme::MUTED);
    }
    Some(c)
}

/// La largeur de la courbe, puis celle de la place à part où vont les noms des repères : ils ne passent jamais sur elle.
fn graph_width(scale: Scale) -> Option<(i32, i32)> {
    Some((scale.px(COLUMNS as u32) as i32, Canvas::new(1, 1)?.text_width("16 Mo/s", scale.font(13)) + scale.px(6) as i32))
}

/// Deux lignes de chiffres, puis une courbe en colonnes, la dernière à droite. Une valeur va de 0 à 1 ; chaque repère, un trait et son nom.
fn paint_graph(tool: Tool, lines: &[String; 2], bars: impl ExactSizeIterator<Item = (f32, Rgb)>, marks: &[(f32, &str)], scale: Scale) -> Option<Canvas> {
    let (font, margin, rule) = (scale.font(13), scale.px(10) as i32, scale.line());
    let (high, gap) = (scale.px(90) as i32, scale.px(6) as i32);
    let row = Canvas::new(1, 1)?.line_height(font) + scale.px(2) as i32;
    let (wide, names) = graph_width(scale)?;
    let (mut c, _, mut y) = boxed(&tool.title(), (wide + names, 2 * row + gap + high), scale)?;
    c.text(margin, y, &lines[0], font, theme::TEXT);
    c.text(margin, y + row, &lines[1], font, theme::MUTED);
    y += 2 * row + gap;
    let (left, bottom) = (margin, y + high);
    c.fill_rect(left as u32, y as u32, (left + wide) as u32, bottom as u32, theme::DIVIDER);
    // La courbe grandit comme le texte, pas par pixels entiers : une colonne en prend un ou deux, sans trou entre elles.
    let edge = |column: usize| left + (column * wide as usize / COLUMNS) as i32;
    let first = COLUMNS - bars.len().min(COLUMNS);
    let skip = bars.len().saturating_sub(COLUMNS);
    for (i, (value, colour)) in bars.skip(skip).enumerate() {
        let (x, end) = (edge(first + i), edge(first + i + 1));
        let tall = ((value.clamp(0.0, 1.0) * high as f32).round() as i32).max(1);
        // Ce qui cloche est plus large : une colonne d'un pixel se perdrait dans l'image du jeu.
        let from = if colour == QUIET { x } else { (2 * x - end).max(left) };
        c.fill_rect(from as u32, (bottom - tall) as u32, end as u32, bottom as u32, colour);
    }
    let text_height = c.line_height(font);
    for (at, name) in marks {
        let line = bottom - (at.clamp(0.0, 1.0) * high as f32) as i32;
        // En tirets : un repère, pas une mesure.
        for x in (left..left + wide).step_by(10) {
            c.fill_rect(x as u32, line as u32, (x + 6).min(left + wide) as u32, line as u32 + rule, theme::MUTED);
        }
        c.text(left + wide + gap, (line - text_height / 2).clamp(y, bottom - text_height), name, font, theme::MUTED);
    }
    Some(c)
}

/// Les panneaux ouverts, tels que le fil de la console les tient : repeints quand leurs chiffres changent, deux ou dix fois par seconde.
#[derive(Default)]
pub struct Panels {
    boxes: [Option<Canvas>; 5],
    read: [Option<Instant>; 5],
    /// Les lignes du tableau, combien n'y tiennent pas, et le choix qui les tient.
    resources: (Vec<Line>, usize),
    choice: Choice,
    pages: Vec<Line>,
    /// Les événements des dernières lectures : ce qui s'est passé entre la plus vieille et maintenant.
    events: VecDeque<(Instant, Seen)>,
    drawn: Option<(u8, Scale)>,
    /// La hauteur qu'ils avaient sous leur place, au dernier passage.
    high: u32,
}

/// Le haut des panneaux, en part de la hauteur de l'image : sous le compteur du moteur, ouvert ou fermé, et sous l'argent du
/// joueur. Toujours le même, pour que rien ne bouge quand le compteur s'ouvre.
const TOP: f32 = 0.185;

/// Où ils commencent : à leur place, ou sous la console quand elle descend plus bas. `console` : sa hauteur, 0 quand elle est fermée.
pub fn top(height: u32, console: u32, margin: u32) -> u32 {
    ((height as f32 * TOP).round() as u32).max(console + margin)
}

fn every(t: Tool) -> Duration {
    match t {
        Tool::Frames => Duration::from_millis(100),
        Tool::Network => NETWORK_EVERY,
        Tool::Resources | Tool::Events | Tool::Pages => Duration::from_millis(500),
    }
}

impl Panels {
    /// Relit et repeint ceux dont l'heure est venue, dans une image large de `width` ; `high` : ce qui reste sous leur place. Rend ceux qui ont changé, un bit chacun.
    pub fn refresh(&mut self, width: u32, high: u32, scale: Scale) -> u8 {
        let all = all_shown();
        let same = self.drawn.replace((all, scale)) == Some((all, scale));
        let fits = std::mem::replace(&mut self.high, high) == high;
        let mut changed = 0;
        for t in Tool::ALL {
            let i = t as usize;
            if all & 1 << i == 0 {
                (self.boxes[i], self.read[i]) = (None, None);
                match t {
                    Tool::Events => self.events.clear(),
                    Tool::Resources => self.choice = Choice::default(),
                    _ => {}
                }
                continue;
            }
            // La console s'ouvre ou s'allonge : les tableaux qui peuvent être longs suivent aussitôt.
            let waits = fits || !matches!(t, Tool::Resources | Tool::Pages);
            if same && waits && self.read[i].is_some_and(|r| r.elapsed() < every(t)) {
                continue;
            }
            self.read[i] = Some(Instant::now());
            let most_wide = width.min(scale.px(1400)).max(1);
            self.boxes[i] = match t {
                Tool::Resources => {
                    let lines = macca_resources::marked_resmon(&mut self.choice, rows_in(high, scale).unwrap_or(1));
                    if same && self.boxes[i].is_some() && lines == self.resources {
                        continue;
                    }
                    self.resources = lines;
                    paint_rows(&t.title(), &self.resources.0, self.resources.1, most_wide, scale)
                }
                Tool::Pages => {
                    let mut lines = lock(&PAGES).clone();
                    if lines.is_empty() {
                        lines.push((text("macca.console.pages_none").to_owned(), false));
                    }
                    if same && fits && self.boxes[i].is_some() && lines == self.pages {
                        continue;
                    }
                    self.pages = lines;
                    paint_table(&t.title(), &self.pages, most_wide, high, scale)
                }
                // Copiés d'abord : le fil du jeu n'attend jamais un dessin.
                Tool::Frames => {
                    let times: Vec<u32> = lock(&FRAMES).times.iter().copied().collect();
                    paint_frames(&times, scale)
                }
                Tool::Network => {
                    let all: Vec<(Instant, NetStats)> = lock(&NETWORK).iter().copied().collect();
                    paint_network(&all, scale)
                }
                Tool::Events => {
                    let now = (Instant::now(), traffic::read());
                    while self.events.len() > 1 && now.0 - self.events[1].0 >= EVENTS_OVER {
                        self.events.pop_front();
                    }
                    let none = HashMap::new();
                    let (since, before) = self.events.front().map_or((0.5, &none), |(at, seen)| ((now.0 - *at).as_secs_f32().max(0.1), seen));
                    let lines = events(before, &now.1, since);
                    self.events.push_back(now);
                    paint_table(&t.title(), &lines, most_wide, high, scale)
                }
            };
            changed |= 1 << i;
        }
        changed
    }

    /// Où va chacun (son bit, son image, son coin) : à droite, l'un sous l'autre depuis `top`, puis une colonne de plus à gauche quand la hauteur manque.
    pub fn placed(&self, width: u32, height: u32, top: u32, gap: u32) -> Vec<(u8, &Canvas, (u32, u32))> {
        let (mut right, mut y, mut widest) = (width.saturating_sub(gap), top, 0);
        let mut out = Vec::new();
        for (i, c) in self.boxes.iter().enumerate().filter_map(|(i, c)| Some((i, c.as_ref()?))) {
            if y > top && y + c.height > height {
                (right, y, widest) = (right.saturating_sub(widest + gap), top, 0);
            }
            out.push((1 << i, c, (right.saturating_sub(c.width), y.min(height.saturating_sub(c.height)))));
            y += c.height + gap;
            widest = widest.max(c.width);
        }
        out
    }
}

/// Où le dernier dessin a mis les boutons, pour la souris : la hauteur de leur rangée, puis (gauche, droite, outil) de chacun ; sans outil : l'enregistreur.
static BAR: Mutex<(i32, Vec<(i32, i32, Option<Tool>)>)> = Mutex::new((0, Vec::new()));

/// Peint les boutons en haut de la console ; rend la hauteur de leur rangée.
pub fn paint_bar(c: &mut Canvas, scale: Scale) -> i32 {
    let height = c.line_height(scale.font(13)) + scale.px(16) as i32;
    let (font, margin, inside, gap) = (scale.font(13), scale.px(12) as i32, scale.px(10) as i32, scale.px(6) as i32);
    let (top, bottom) = (scale.px(6) as i32, height - scale.px(2) as i32);
    let y = top + (bottom - top - c.line_height(font)) / 2;
    let mut x = margin;
    let mut places = Vec::new();
    // Le dernier ne montre pas de panneau : il enregistre dix secondes, et la console dit où est la page.
    let profile = allowed(PROFILER).then(|| (text("macca.console.tool_profile"), macca_resources::profiling(), None));
    let panels = Tool::ALL.into_iter().filter(|t| allowed(t.command())).map(|t| (t.name(), shown(t), Some(t)));
    for (name, on, tool) in panels.chain(profile) {
        let right = x + c.text_width(name, font) + 2 * inside;
        // Noir sur rose quand il est ouvert ; rien ne change de place.
        let (fill, colour) = if on { (theme::ACCENT, theme::BG) } else { (theme::SELECTION, theme::TEXT) };
        c.fill_rect(x as u32, top as u32, right as u32, bottom as u32, fill);
        c.text(x + inside, y, name, font, colour);
        places.push((x, right, tool));
        x = right + gap;
    }
    *lock(&BAR) = (height, places);
    height
}

/// Un clic en `(x, y)` : vrai s'il est dans la rangée des boutons ; celui qu'il touche s'ouvre ou se ferme.
pub fn click(x: i32, y: i32) -> bool {
    let hit = {
        let bar = lock(&BAR);
        if y >= bar.0 {
            return false;
        }
        bar.1.iter().find(|(left, right, _)| (*left..*right).contains(&x)).map(|(_, _, tool)| *tool)
    };
    match hit {
        Some(Some(t)) => show(t, !shown(t)),
        Some(None) if !macca_resources::profiling() => macca_resources::console::capture(PROFILER),
        _ => {}
    }
    true
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// Cinq secondes de jeu à 72 images par seconde, avec trois à-coups.
    pub fn frames() -> Vec<u32> {
        (0..COLUMNS as u32).map(|i| if [80, 130, 190].contains(&i) { 41_000 } else { 13_900 + (i * 7919) % 1_800 }).collect()
    }

    pub fn network_minute() -> Vec<(Instant, NetStats)> {
        let start = Instant::now();
        let (mut s, mut all) = (NetStats { round_trip_us: 42_000, ..NetStats::default() }, Vec::new());
        for i in 0..COLUMNS as u64 {
            s.received += 9_000 + (i * 7919) % 6_000 + if (120..130).contains(&i) { 30_000 } else { 0 };
            s.sent += 1_100;
            s.sent_packets += 12;
            s.lost_packets += u64::from(i % 60 == 0);
            all.push((start + NETWORK_EVERY * i as u32, s));
        }
        all
    }

    pub fn exchanged(seconds: u64) -> Seen {
        let line = |way, name: &str, times: u64, bytes: u64| ((way, name.to_owned()), Count { times: times * seconds, bytes: bytes * seconds });
        [
            line(Way::Received, "mon-garage:vehicles", 2, 18_400),
            line(Way::Page, "mon-hud", 30, 9_600),
            line(Way::Received, "macca:entities", 10, 4_100),
            line(Way::Sent, "mon-metier:position-envoyee-beaucoup-trop-souvent", 60, 6_900),
            line(Way::Sent, "mon-garage:open", 0, 0),
        ]
        .into()
    }

    /// Ce que dit le programme des pages (`apps/macca-nui/src/measure.rs`).
    const MEASURES: &str = r#"{"event":"measures","painted":60,"rest":21.4,"pages":[["mon-hud",84.2,3,412,"updateHud (app.js:120)"],["mon-telephone",3.1,0,1290,"render (index-4f2a1.js:1)"],["",0.4,0,0,"post (root.html:61)"],["mon-garage",0.0,0,86,""]]}"#;

    /// L'ordre de [`Tool::ALL`], sans les ressources.
    pub fn paint(scale: Scale) -> [Option<Canvas>; 4] {
        let table = events(&exchanged(1), &exchanged(3), 2.0);
        let seen = page_lines(&macca_resources::json::decode(MEASURES.as_bytes()).unwrap()).unwrap();
        [
            paint_frames(&frames(), scale),
            paint_network(&network_minute(), scale),
            paint_table(&Tool::Events.title(), &table, 1920, 900, scale),
            paint_table(&Tool::Pages.title(), &seen, 1920, 900, scale),
        ]
    }

    #[test]
    fn each_page_has_its_line() {
        let lines = page_lines(&macca_resources::json::decode(MEASURES.as_bytes()).unwrap()).unwrap();
        assert_eq!(lines.len(), 6, "{lines:#?}");
        assert!(lines[1].0.starts_with("mon-hud ") && ["84.2", "412", "updateHud (app.js:120)"].iter().all(|t| lines[1].0.contains(t)), "{lines:#?}");
        assert!(lines[3].0.starts_with("Macca ") && !lines[3].0.contains(" 0 ") && lines[5].0.contains("21.4") && lines[5].0.contains("60"), "{lines:#?}");
        assert_eq!(lines.iter().filter(|(_, look)| *look).count(), 1, "la lourde, elle seule");
        let widths: Vec<usize> = lines.iter().map(|(l, _)| l.chars().count()).collect();
        assert!(widths.iter().all(|w| *w == widths[0]), "{widths:?}");
        assert!(page_lines(&ScriptValue::Nil).is_none(), "un relevé illisible ne change rien");
    }

    #[test]
    fn every_panel_paints_with_and_without_numbers() {
        let scale = Scale::for_picture(1080);
        let full = paint(scale).map(Option::unwrap);
        let empty = [paint_frames(&[], scale), paint_network(&[], scale)].map(Option::unwrap);
        // Rien ne bouge quand les chiffres arrivent.
        assert_eq!((full[0].width, full[0].height), (empty[0].width, empty[0].height));
        assert_eq!((full[1].width, full[1].height), (empty[1].width, empty[1].height));
        assert!(full.iter().all(|c| c.width < 1100 && c.height < 500));
    }

    /// Sous le compteur et l'argent, qui finissent plus haut ; sous la console quand elle descend plus bas.
    #[test]
    fn panels_start_under_the_counter_and_the_money() {
        assert_eq!([top(1080, 0, 12), top(1080, 162, 12), top(1080, 432, 12), top(720, 0, 8)], [200, 200, 444, 133]);
    }

    /// Un tableau plein, son compte en dernière rangée, prend la hauteur qui reste sous sa place, console ouverte ou non, sans la dépasser.
    #[test]
    fn a_full_table_stays_in_its_height() {
        for (picture, console) in [720u32, 1080, 1440, 2160].into_iter().flat_map(|p| [(p, 0), (p, p * 2 / 5), (p, p * 7 / 10)]) {
            let (scale, margin) = (Scale::for_picture(picture), Scale::for_picture(picture).px(12));
            let high = picture - top(picture, console, margin) - margin;
            let shown = vec![("ressource".to_owned(), false); rows_in(high, scale).unwrap() - 1];
            let height = |lines: &[Line]| paint_rows("Ressources", lines, 9, 1400, scale).unwrap().height;
            let one_more = [shown.as_slice(), &shown[..1]].concat();
            assert!(height(&shown) <= high && height(&one_more) > high, "{picture}, console {console} : {} pour {high}", height(&shown));
        }
    }

    /// Dans chaque langue, avec les plus grands nombres, à chaque hauteur d'image : à 1440, la courbe restait celle de 1080 et le
    /// texte débordait.
    #[test]
    fn the_numbers_fit_beside_their_graph() {
        for height in [720, 1080, 1200, 1353, 1440, 1600, 1800, 2160] {
            fit_at(Scale::for_picture(height), height);
        }
    }

    fn fit_at(scale: Scale, height: u32) {
        let (measure, (wide, names)) = (Canvas::new(1, 1).unwrap(), graph_width(scale).unwrap());
        let speed = "1024.0 KB/s";
        for (key, values) in [
            ("frames_now", ["1000", "100.0", "1000.0"]),
            ("frames_slow", ["1000.0", "300", ""]),
            ("network_trip", ["1000", "100.0", ""]),
            ("network_flow", [speed, speed, ""]),
            ("network_none", [""; 3]),
        ] {
            for text in macca_locales::in_every_language(&format!("macca.console.{key}")) {
                let line = values.iter().enumerate().fold(text.to_owned(), |t, (i, v)| t.replace(&format!("{{{i}}}"), v));
                assert!(measure.text_width(&line, scale.font(13)) <= wide + names, "à {height}, « {line} » dépasse");
            }
        }
    }

    #[test]
    fn the_heaviest_events_come_first_and_keep_their_width() {
        let lines = events(&exchanged(1), &exchanged(3), 2.0);
        assert!(lines[1].0.contains("mon-garage:vehicles") && lines[1].0.contains("18.0") && lines[1].0.contains("2.0") && !lines[1].1, "{lines:#?}");
        assert!(lines[3].0.contains('…') && lines[3].1, "soixante fois par seconde : rose {lines:#?}");
        let widths: Vec<usize> = lines.iter().map(|(l, _)| l.chars().count()).collect();
        assert!(widths.iter().all(|w| *w == widths[0]), "{widths:?}");
        assert_eq!(events(&Seen::new(), &Seen::new(), 1.0).len(), 1);
    }

    #[test]
    fn hitches_and_scales() {
        assert_eq!((hitch(8_000), hitch(33_000)), (14_000, 49_500));
        assert_eq!((network_top(0.0), network_top(65_537.0), network_top(900_000.0)), (65_536.0, 262_144.0, 1_048_576.0));
        assert_eq!(Tool::ALL.map(|t| Tool::from_command(t.command())), Tool::ALL.map(Some));
    }

    #[test]
    fn panels_stack_then_open_a_second_column() {
        let canvas = |w, h| Some(Canvas::new(w, h).unwrap());
        let p = Panels { boxes: [canvas(300, 400), canvas(200, 400), None, canvas(100, 300), None], ..Panels::default() };
        let at: Vec<(u8, (u32, u32))> = p.placed(1000, 1000, 50, 10).iter().map(|(bit, _, at)| (*bit, *at)).collect();
        assert_eq!(at, [(1, (690, 50)), (2, (790, 460)), (8, (580, 50))]);
    }

    /// Ce que coûtent les outils, sur le fil du jeu puis sur celui de la console : `cargo test --profile fast -p macca-bridge what_the_tools_cost -- --ignored --nocapture --test-threads=1`.
    #[test]
    #[ignore = "mesure"]
    fn what_the_tools_cost() {
        // La meilleure de sept passes : les autres programmes du PC ne comptent pas.
        let ns = |times: u32, f: &dyn Fn()| {
            let pass = || {
                let since = Instant::now();
                (0..times).for_each(|_| f());
                since.elapsed().as_nanos() as f64 / f64::from(times)
            };
            (0..7).map(|_| pass()).fold(f64::MAX, f64::min)
        };
        let event = || traffic::note(Way::Sent, "mon-garage:open", 400);
        println!("fermés : {:.1} ns par image du jeu, {:.1} ns par événement", ns(5_000_000, &frame), ns(5_000_000, &event));
        show(Tool::Frames, true);
        show(Tool::Events, true);
        println!("ouverts : {:.0} ns par image du jeu, {:.0} ns par événement", ns(500_000, &frame), ns(500_000, &event));
        show(Tool::Frames, false);
        show(Tool::Events, false);
        let (scale, times, minute) = (Scale::for_picture(1080), frames(), network_minute());
        let table = events(&exchanged(1), &exchanged(3), 2.0);
        let ms = |f: &dyn Fn()| ns(40, f) / 1e6;
        println!(
            "un dessin, sur le fil de la console : Images {:.2} ms (10 par s), Réseau {:.2} ms (5 par s), Événements {:.2} ms (2 par s)",
            ms(&|| drop(paint_frames(&times, scale))),
            ms(&|| drop(paint_network(&minute, scale))),
            ms(&|| drop(paint_table("Événements", &table, 1920, 900, scale))),
        );
    }
}
