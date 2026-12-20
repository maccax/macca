//! L'écran des scripts du jeu précédent : le texte, les rectangles, les images des menus, les écrans Scaleform, les aides, les notifications et les formes
//! dans le monde. Le jeu fait tout cela autrement ; les mêmes noms, les mêmes arguments et les mêmes unités restent. Chaque ressource garde ses
//! réglages ([`Screen`]). Le texte part à la page ([`Text`]), les rectangles et les images au jeu, les formes à l'hôte.
//!
//! Une page par fonction : `docs/reference/functions`.

use std::collections::{BTreeMap, HashMap, HashSet};

use super::fast::{Direct, Returned, Stack};
use super::metrics::{self, EM};
use super::shapes::Frame;
use crate::value::ScriptValue;

type Color = [u8; 4];
const WHITE: Color = [255; 4];

/// Les natives du jeu dont cet écran se sert.
const DRAW_RECT: u32 = 10245;
const DRAW_SPRITE: u32 = 10248;
const ASPECT: u32 = 10294;
const CAMERA: u32 = 10376;
const TEXTURES_LOADED: u32 = 10637;
const TEXTURES_REQUEST: u32 = 12661;
const TEXTURES_RELEASE: u32 = 13019;
const ON_SCREEN: u32 = 13449;
pub(crate) static NATIVES: [(u32, &str); 8] = [
    (DRAW_RECT, "DrawRectRt"),
    (DRAW_SPRITE, "DrawSpriteUv"),
    (ASPECT, "GetAspectRatio"),
    (CAMERA, "GetGameplayCamCoord"),
    (TEXTURES_LOADED, "HasStreamedTxdLoaded"),
    (TEXTURES_REQUEST, "RequestStreamedTxd"),
    (TEXTURES_RELEASE, "SetStreamedTxdAsNoLongerNeeded"),
    (ON_SCREEN, "GetScreenCoordFromWorldCoord"),
];

/// Un texte tel que la page le peint. Les places sont en part de l'écran ; `align` : à gauche, au milieu, à droite ; `flags` : ombre (1),
/// contour (2), cadre (4).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Text {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub font: i64,
    pub color: Color,
    pub align: u8,
    pub left: f32,
    pub right: f32,
    pub flags: u8,
}

impl Text {
    /// Dans l'ordre que lit la page.
    pub fn packed(&self) -> ScriptValue {
        let number = |x: f32| {
            let x = (f64::from(x) * 10_000.0).round() / 10_000.0;
            if x.fract() == 0.0 { ScriptValue::Integer(x as i64) } else { ScriptValue::Float(x) }
        };
        let mut item = vec![ScriptValue::text(self.text.chars().take(1000).collect::<String>()), number(self.x), number(self.y), number(self.size)];
        item.push(ScriptValue::Integer(self.font));
        item.extend(self.color.map(|c| ScriptValue::Integer(c.into())));
        item.push(ScriptValue::Integer(self.align.into()));
        item.extend([number(self.left), number(self.right), ScriptValue::Integer(self.flags.into())]);
        ScriptValue::List(item)
    }
}

/// Les réglages du prochain texte ; ils reviennent au défaut après lui.
#[derive(Clone, Debug)]
struct Style {
    font: i64,
    size: f32,
    color: Color,
    align: u8,
    left: f32,
    right: f32,
    flags: u8,
}

impl Default for Style {
    fn default() -> Style {
        Style { font: 0, size: 0.5, color: WHITE, align: 0, left: 0.0, right: 1.0, flags: 0 }
    }
}

/// L'ancrage du dessin (`SetScriptGfxAlign`) : `R` à droite, `B` en bas, `C` au milieu ; les autres lettres ne changent rien, la zone sûre étant
/// tout l'écran.
#[derive(Default)]
struct Anchor {
    letters: [i64; 2],
    offset: [f32; 2],
    size: [f32; 2],
}

impl Anchor {
    /// Le coin haut gauche d'un rectangle de cette taille.
    fn place(&self, at: [f32; 2], size: [f32; 2]) -> [f32; 2] {
        const FAR: [i64; 2] = [b'R' as i64, b'B' as i64];
        std::array::from_fn(|i| {
            let size = if self.size[i] > 0.0 { self.size[i] } else { size[i] };
            let from = match self.letters[i] {
                l if l == FAR[i] => 1.0 - size,
                l if l == i64::from(b'C') => 1.0 - size / 2.0,
                _ => 0.0,
            };
            at[i] + self.offset[i] + from
        })
    }
}

/// Un paramètre d'une méthode Scaleform.
enum Word {
    Number(f64),
    Text(String),
}

impl Word {
    fn text(&self) -> &str {
        if let Word::Text(t) = self { t } else { "" }
    }
}

/// Un écran Scaleform refait ici. le jeu n'a aucun film du jeu précédent.
enum Movie {
    /// Les boutons d'aide, par leur rang : le premier est le plus à droite.
    Buttons(BTreeMap<i64, String>),
    /// Un gros message : la taille du titre, celle du reste, sa hauteur ; puis le titre et le reste.
    Message([f32; 3], Option<(String, String)>),
    /// Un bandeau d'informations : le titre et le reste, les lignes qui défilent, celle qui se montre.
    News(Option<(String, String)>, HashMap<String, String>, Option<String>),
    Countdown(Option<(String, Color)>),
    /// Rien à montrer : le reflet des menus, ou un film inconnu.
    Nothing,
}

impl Movie {
    fn of(name: &str) -> Option<Movie> {
        Some(match name {
            "instructional_buttons" => Movie::Buttons(BTreeMap::new()),
            "mp_big_message_freemode" => Movie::Message([1.6, 0.5, 0.2], None),
            "mp_mission_name_freemode" => Movie::Message([0.9, 0.42, 0.2], None),
            "midsized_message" => Movie::Message([0.9, 0.42, 0.16], None),
            "breaking_news" => Movie::News(None, HashMap::new(), None),
            "countdown" => Movie::Countdown(None),
            "mp_menu_glare" => Movie::Nothing,
            _ => return None,
        })
    }
}

/// L'écran d'une ressource.
#[derive(Default)]
pub(crate) struct Screen {
    style: Style,
    /// Le texte en cours : son étiquette, et ce qui y est ajouté.
    label: String,
    parts: Vec<String>,
    entries: HashMap<String, String>,
    /// Les étiquettes du jeu déjà cherchées : leur texte, ou l'heure à laquelle chercher encore.
    labels: HashMap<String, Result<String, u64>>,
    origin: Option<[f32; 3]>,
    anchor: Anchor,
    last_help: Option<u64>,
    movies: BTreeMap<i64, (String, Movie)>,
    last_movie: i64,
    method: Option<(i64, String, Vec<Word>)>,
    asked: HashMap<String, u64>,
    told: HashSet<String>,
}

// --- Le texte.

/// Un texte du jeu, par son étiquette, son empreinte, ou une clé de GetNameOfZone (une empreinte écrite en texte).
fn game_text(s: &Stack, key: &str) -> Option<String> {
    /// Une étiquette absente peut arriver avec un groupe de textes chargé plus tard.
    const AGAIN_MS: u64 = 5000;
    let now = s.game_ms();
    match s.screen().labels.get(key) {
        Some(Ok(text)) => return Some(text.clone()),
        Some(Err(again)) if now < *again => return None,
        _ => {}
    }
    let hash = key.strip_prefix("0x").or_else(|| key.strip_prefix("0X")).and_then(|h| u32::from_str_radix(h, 16).ok());
    let text = s.host()?.label(hash.unwrap_or_else(|| crate::hash::joaat(key.as_bytes())));
    s.screen().labels.insert(key.to_owned(), text.clone().ok_or(now + AGAIN_MS));
    text
}

/// Le texte en cours, fini : le modèle de AddTextEntry ou du jeu (`~a~`, `~1~` : ce qui a été ajouté, dans l'ordre), sinon ce qui a été ajouté.
fn composed(s: &Stack) -> String {
    let (label, parts) = {
        let mut screen = s.screen();
        (std::mem::take(&mut screen.label), std::mem::take(&mut screen.parts))
    };
    let mine = s.screen().entries.get(&label).cloned();
    let model = mine.or_else(|| if label == "STRING" || label.is_empty() { None } else { game_text(s, &label) });
    let Some(model) = model else {
        return match parts.len() {
            0 if label == "STRING" => String::new(),
            0 => label,
            1 => parts.into_iter().next().unwrap_or_default(),
            _ => parts.concat(),
        };
    };
    let (mut out, mut rest, mut parts) = (String::with_capacity(model.len() + 32), model.as_str(), parts.into_iter());
    while let Some(at) = rest.find('~') {
        if rest[at..].starts_with("~a~") || rest[at..].starts_with("~1~") {
            out.push_str(&rest[..at]);
            out.push_str(&parts.next().unwrap_or_default());
            rest = &rest[at + 3..];
        } else {
            out.push_str(&rest[..=at]);
            rest = &rest[at + 1..];
        }
    }
    out + rest
}

/// Les commandes du texte (`~INPUT_CONTEXT~`) : leur touche, ou leur bouton si le joueur tient la manette.
fn with_keys(s: &Stack, text: String) -> String {
    if !text.contains("~INPUT_") {
        return text;
    }
    let (mut out, mut rest) = (String::with_capacity(text.len()), text.as_str());
    while let Some(at) = rest.find("~INPUT_") {
        let name = &rest[at + 1..];
        let Some(end) = name.find('~') else { break };
        out.push_str(&rest[..at]);
        match s.engine.control_label(&name[..end]) {
            Some(label) => out.extend(["~h~[", label.as_str(), "]~h~"]),
            None => out.extend(["~", &name[..end], "~"]),
        }
        rest = &name[end + 1..];
    }
    out + rest
}

fn style(s: &Stack, change: impl FnOnce(&mut Style)) -> Returned {
    change(&mut s.screen().style);
    Ok(Some(0))
}

fn set_align(s: &Stack, align: u8) -> Returned {
    let on = s.flag(1);
    style(s, |st| {
        if on {
            st.align = align;
        } else if st.align == align {
            st.align = 0;
        }
    })
}

fn set_text_font(s: &Stack) -> Returned {
    style(s, |st| st.font = s.integer(1))
}
fn set_text_scale(s: &Stack) -> Returned {
    style(s, |st| st.size = s.float(2, 0.5))
}
fn set_text_colour(s: &Stack) -> Returned {
    style(s, |st| st.color = s.color(1))
}
fn set_text_centre(s: &Stack) -> Returned {
    set_align(s, 1)
}
fn set_text_right(s: &Stack) -> Returned {
    set_align(s, 2)
}
fn set_text_justification(s: &Stack) -> Returned {
    style(s, |st| st.align = [1, 0, 2].get(s.integer(1) as usize).copied().unwrap_or(0))
}
fn set_text_wrap(s: &Stack) -> Returned {
    style(s, |st| (st.left, st.right) = (s.float(1, 0.0), s.float(2, 1.0)))
}
fn set_text_shadow(s: &Stack) -> Returned {
    style(s, |st| st.flags |= 1)
}
fn set_text_shadow_of(s: &Stack) -> Returned {
    if s.float(1, 1.0) > 0.0 { set_text_shadow(s) } else { Ok(Some(0)) }
}
fn set_text_outline(s: &Stack) -> Returned {
    style(s, |st| st.flags |= 2)
}
/// Sans effet, dans le jeu précédent non plus.
fn nothing(_: &Stack) -> Returned {
    Ok(Some(0))
}

fn add_text_entry(s: &Stack) -> Returned {
    let (key, text) = (s.text(1), s.text(2));
    s.screen().entries.insert(key, text);
    Ok(Some(0))
}
fn does_label_exist(s: &Stack) -> Returned {
    let key = s.text(1);
    let mine = s.screen().entries.contains_key(&key);
    s.give_bool(mine || game_text(s, &key).is_some())
}
/// Un texte de la ressource, sinon du jeu, sinon la clé elle-même : GetDisplayNameFromVehicleModel rend déjà un nom lisible.
fn get_label_text(s: &Stack) -> Returned {
    if let Some(key) = s.number(1) {
        return match s.host().and_then(|h| h.label(key as i64 as u32)) {
            Some(text) => s.give_text(&text),
            None => s.give_back(1),
        };
    }
    let key = s.text(1);
    s.give_text(&label_text(s, &key).unwrap_or(key))
}
/// Le texte de cette étiquette : celui de la ressource (AddTextEntry), sinon celui du jeu.
pub(super) fn label_text(s: &Stack, key: &str) -> Option<String> {
    let mine = s.screen().entries.get(key).cloned();
    mine.or_else(|| game_text(s, key))
}
fn get_street_name(s: &Stack) -> Returned {
    s.give_text(&s.host().and_then(|h| h.label(s.hash(1))).unwrap_or_default())
}
/// Le quartier, sinon la ville, sinon le secteur : 26 quartiers sur 182 ont un nom dans le jeu. En mer, rien.
fn get_name_of_zone(s: &Stack) -> Returned {
    let at = s.vector(1);
    let key = s.host().and_then(|h| [5, 4, 3].into_iter().find_map(|level| h.region(at, level).filter(|&key| h.label(key).is_some())));
    s.give_text(&key.map_or_else(String::new, |k| format!("0x{k:08x}")))
}

fn begin_text(s: &Stack) -> Returned {
    let label = s.text(1);
    let mut screen = s.screen();
    screen.label = label;
    screen.parts.clear();
    Ok(Some(0))
}
fn add_part(s: &Stack, part: String) -> Returned {
    s.screen().parts.push(part);
    Ok(Some(0))
}
fn add_text(s: &Stack) -> Returned {
    add_part(s, s.text(1))
}
fn add_integer(s: &Stack) -> Returned {
    add_part(s, s.integer(1).to_string())
}
fn add_float(s: &Stack) -> Returned {
    add_part(s, format!("{:.*}", s.float(2, 2.0).clamp(0.0, 10.0) as usize, s.number(1).unwrap_or(0.0)))
}
fn add_label(s: &Stack) -> Returned {
    let key = s.text(1);
    let mine = s.screen().entries.get(&key).cloned();
    add_part(s, mine.or_else(|| game_text(s, &key)).unwrap_or(key))
}

fn end_text(s: &Stack) -> Returned {
    let text = with_keys(s, composed(s));
    let (st, origin) = {
        let mut screen = s.screen();
        (std::mem::take(&mut screen.style), screen.origin)
    };
    if text.is_empty() {
        return Ok(Some(0));
    }
    let mut at = [s.float(1, 0.0), s.float(2, 0.0)];
    if let Some(origin) = origin {
        let Some(shown) = s.on_screen(ON_SCREEN, origin)? else { return Ok(Some(0)) };
        at = [at[0] + shown[0], at[1] + shown[1]];
    }
    let [x, y] = s.screen().anchor.place(at, [0.0; 2]);
    s.engine.draw_text(Text { text, x, y, size: st.size, font: st.font, color: st.color, align: st.align, left: st.left, right: st.right, flags: st.flags });
    Ok(Some(0))
}
/// Le point du monde d'où part le prochain texte, jusqu'à ClearDrawOrigin.
fn set_origin(s: &Stack) -> Returned {
    s.screen().origin = Some(s.vector(1));
    Ok(Some(0))
}
fn clear_origin(s: &Stack) -> Returned {
    s.screen().origin = None;
    Ok(Some(0))
}

// --- L'aide, le sous-titre, l'attente, les notifications : les mêmes places pour toutes les ressources.

const HELP: usize = 0;
const SUBTITLE: usize = 1;
const WAITING: usize = 2;

/// Sous les barres de santé du jeu, en haut à gauche de l'écran.
fn show_help(s: &Stack, ms: u64) -> Returned {
    let text = with_keys(s, composed(s));
    let help = Text { text, x: 0.015, y: 0.115, size: 0.36, font: 0, color: WHITE, align: 0, left: 0.0, right: 0.27, flags: 4 };
    s.engine.banner(HELP, Some((help, ms)));
    Ok(Some(0))
}
/// Redemandée à chaque image, elle part avec le dernier appel ; demandée une fois, elle reste 5 s, ou la durée donnée.
fn end_help(s: &Stack) -> Returned {
    let now = s.game_ms();
    let before = s.screen().last_help.replace(now);
    let asked = s.number(4).filter(|&ms| ms > 0.0);
    show_help(s, if before.is_some_and(|t| now.saturating_sub(t) < 200) { 300 } else { asked.map_or(5000, |ms| ms as u64) })
}
fn help_of_label(s: &Stack) -> Returned {
    begin_text(s)?;
    show_help(s, 100)
}
fn clear_help(s: &Stack) -> Returned {
    s.engine.banner(HELP, None);
    Ok(Some(0))
}
fn is_help_shown(s: &Stack) -> Returned {
    s.give_bool(s.engine.banner_shown(HELP))
}
fn end_print(s: &Stack) -> Returned {
    let text = with_keys(s, composed(s));
    let subtitle = Text { text, x: 0.5, y: 0.89, size: 0.48, font: 0, color: WHITE, align: 1, left: 0.2, right: 0.8, flags: 1 };
    s.engine.banner(SUBTITLE, Some((subtitle, s.number(1).unwrap_or(5000.0).max(0.0) as u64)));
    Ok(Some(0))
}
fn clear_prints(s: &Stack) -> Returned {
    s.engine.banner(SUBTITLE, None);
    Ok(Some(0))
}
/// Jusqu'à BusyspinnerOff.
fn end_busy(s: &Stack) -> Returned {
    let text = format!("◌  {}", with_keys(s, composed(s)));
    let waiting = Text { text, x: 0.985, y: 0.89, size: 0.32, font: 0, color: WHITE, align: 2, left: 0.6, right: 0.985, flags: 4 };
    s.engine.banner(WAITING, Some((waiting, 600_000)));
    Ok(Some(0))
}
/// Le jeu garde la sienne ; celle d'un script est la nôtre.
fn busy_off(s: &Stack) -> Returned {
    s.engine.banner(WAITING, None);
    Ok(None)
}
fn busy_is_on(s: &Stack) -> Returned {
    if s.engine.banner_shown(WAITING) { s.give_bool(true) } else { Ok(None) }
}

fn note(s: &Stack, text: String) -> Returned {
    const SIZE: f32 = 0.33;
    const LEFT: f32 = 0.015;
    const RIGHT: f32 = 0.2;
    let text = with_keys(s, text);
    let lines = metrics::lines(&text, 0, SIZE, (RIGHT - LEFT) * s.aspect(ASPECT)? - 0.024);
    let id = s.engine.notify(lines, Text { text, x: LEFT, y: 0.0, size: SIZE, font: 0, color: WHITE, align: 0, left: LEFT, right: RIGHT, flags: 4 });
    s.give_number(id as f64)
}
fn end_note(s: &Stack) -> Returned {
    note(s, composed(s))
}
/// Un message : qui parle et son objet, puis le texte. Les portraits du jeu précédent n'existent pas ici.
fn end_message(s: &Stack) -> Returned {
    let (sender, subject) = (s.text(5), s.text(6));
    let subject = if subject.is_empty() { subject } else { format!("~n~{subject}~s~") };
    note(s, format!("~h~{sender}~h~{subject}~n~{}", composed(s)))
}
fn remove_note(s: &Stack) -> Returned {
    s.engine.forget_note(s.integer(1));
    Ok(Some(0))
}

/// Le nom d'un repère sur la carte.
fn end_blip_name(s: &Stack) -> Returned {
    let text = composed(s);
    if let Some(host) = s.host() {
        host.name_blip(s.integer(1) as i32, &text);
    }
    Ok(Some(0))
}
/// Le texte libre d'une invite du jeu ; UiPromptSetText ne prend qu'une étiquette.
fn prompt_text(s: &Stack) -> Returned {
    s.give_bool(s.host().is_some_and(|h| h.prompt_text(s.integer(1) as i32, &s.text(2))))
}

// --- La place d'un texte, mesurée avec les polices de Macca.

fn end_width(s: &Stack) -> Returned {
    let text = with_keys(s, composed(s));
    let st = std::mem::take(&mut s.screen().style);
    s.give_number((metrics::width(&text, st.font, st.size) / s.aspect(ASPECT)?).into())
}
fn end_lines(s: &Stack) -> Returned {
    let text = with_keys(s, composed(s));
    let st = std::mem::take(&mut s.screen().style);
    let x = s.float(1, 0.0);
    let room = match st.align {
        0 => st.right - x,
        1 => 2.0 * (x - st.left).min(st.right - x),
        _ => st.right - st.left,
    };
    s.give_number(metrics::lines(&text, st.font, st.size, room.max(0.02) * s.aspect(ASPECT)?).into())
}
fn character_height(s: &Stack) -> Returned {
    s.give_number((EM * s.float(1, 0.0)).into())
}

// --- Les rectangles et les images.

fn set_anchor(s: &Stack) -> Returned {
    s.screen().anchor.letters = [s.integer(1), s.integer(2)];
    Ok(Some(0))
}
fn set_anchor_params(s: &Stack) -> Returned {
    let mut screen = s.screen();
    screen.anchor.offset = [s.float(1, 0.0), s.float(2, 0.0)];
    screen.anchor.size = [s.float(3, 0.0), s.float(4, 0.0)];
    Ok(Some(0))
}
fn reset_anchor(s: &Stack) -> Returned {
    s.screen().anchor = Anchor::default();
    Ok(Some(0))
}
fn anchored(s: &Stack) -> Returned {
    let [x, y] = s.screen().anchor.place([s.float(1, 0.0), s.float(2, 0.0)], [0.0; 2]);
    s.give_number(x.into())?;
    s.give_number(y.into())?;
    Ok(Some(2))
}

/// Un rectangle par son centre.
fn rect(s: &Stack, [x, y, w, h]: [f32; 4], color: Color) -> Result<(), String> {
    let mut slots = [0u64; 10];
    slots[0] = -1i64 as u64;
    for (slot, v) in slots[1..6].iter_mut().zip([x, y, w, h, 0.0f32]) {
        *slot = v.to_bits().into();
    }
    for (slot, c) in slots[6..].iter_mut().zip(color) {
        *slot = c.into();
    }
    s.native(DRAW_RECT, &slots, 0).map(drop)
}
/// Le centre et la taille d'un rectangle, une fois ancré.
fn centered(s: &Stack, first: i32) -> [f32; 4] {
    let [x, y, w, h] = std::array::from_fn(|i| s.float(first + i as i32, 0.0));
    let [left, top] = s.screen().anchor.place([x - w / 2.0, y - h / 2.0], [w, h]);
    [left + w / 2.0, top + h / 2.0, w, h]
}
fn draw_rect(s: &Stack) -> Returned {
    rect(s, centered(s, 1), s.color(5))?;
    Ok(Some(0))
}

/// Une image du jeu précédent que les menus dessinent : un fond de cette couleur, ou un signe, sa part de la hauteur, et noir s'il se pose sur un fond clair.
enum Picture {
    Fill([u8; 3], f32),
    Sign(&'static str, f32, bool),
}

fn picture(name: &str) -> Option<Picture> {
    use Picture::{Fill, Sign};
    Some(match name {
        "interaction_bgd" | "header" => Fill([24, 66, 120], 1.0),
        "gradient_bgd" => Fill([0; 3], 0.75),
        "gradient_nav" => Fill([255; 3], 1.0),
        // U+FE0E : le signe dans la couleur demandée, jamais en image de couleur.
        "shop_arrows_upanddown" => Sign("▲\u{FE0E}~n~▼\u{FE0E}", 0.36, false),
        "arrowleft" => Sign("◄", 0.6, false),
        "arrowright" => Sign("►", 0.6, false),
        "arrowup" => Sign("▲\u{FE0E}", 0.6, false),
        "arrowdown" => Sign("▼\u{FE0E}", 0.6, false),
        "shop_box_blank" => Sign("☐", 0.72, false),
        "shop_box_blankb" => Sign("☐", 0.72, true),
        "shop_box_tick" => Sign("☑\u{FE0E}", 0.72, false),
        "shop_box_tickb" => Sign("☑\u{FE0E}", 0.72, true),
        "shop_box_cross" => Sign("☒", 0.72, false),
        "shop_box_crossb" => Sign("☒", 0.72, true),
        "shop_tick_icon" => Sign("✔\u{FE0E}", 0.6, false),
        "shop_lock" => Sign("🔒\u{FE0E}", 0.5, false),
        "shop_new_star" => Sign("★", 0.6, false),
        "mp_hostcrown" => Sign("♛", 0.6, false),
        "mp_alerttriangle" => Sign("⚠\u{FE0E}", 0.6, false),
        "mp_specitem_cash" => Sign("$", 0.6, false),
        "shop_health_icon_a" => Sign("♥\u{FE0E}", 0.6, false),
        "shop_health_icon_b" => Sign("♥\u{FE0E}", 0.6, true),
        "shop_garage_icon_a" => Sign("⌂", 0.6, false),
        "shop_garage_icon_b" => Sign("⌂", 0.6, true),
        "mp_medal_gold" | "mp_medal_silver" | "mp_medal_bronze" => Sign("●", 0.6, false),
        _ => return None,
    })
}
/// Les dictionnaires d'images du jeu précédent refaits ici, ou dont le manque ne gêne pas.
fn familiar(dict: &str) -> bool {
    ["commonmenu", "commonmenutu", "mpleaderboard", "mpinventory"].iter().any(|d| dict.eq_ignore_ascii_case(d))
}
fn code_of(dict: &str) -> u64 {
    crate::hash::code64(dict.to_ascii_lowercase().as_bytes())
}
fn textures_loaded(s: &Stack, txd: u64) -> Result<bool, String> {
    Ok(s.native(TEXTURES_LOADED, &[txd], 1)?[0] != 0)
}

/// Une image inconnue ne dessine rien.
fn draw_sprite(s: &Stack) -> Returned {
    let (dict, at, color) = (s.text(1), centered(s, 3), s.color(8));
    if !familiar(&dict) {
        let txd = code_of(&dict);
        if textures_loaded(s, txd)? {
            let mut slots = [0u64; 15];
            slots[..2].copy_from_slice(&[txd, s.hash(2).into()]);
            for (slot, v) in slots[2..7].iter_mut().zip(at.into_iter().chain([s.float(7, 0.0)])) {
                *slot = v.to_bits().into();
            }
            for (slot, c) in slots[7..11].iter_mut().zip(color) {
                *slot = c.into();
            }
            slots[13..].fill(1.0f32.to_bits().into());
            s.native(DRAW_SPRITE, &slots, 0)?;
        }
        return Ok(Some(0));
    }
    let [x, y, _, height] = at;
    match picture(&s.text(2).to_ascii_lowercase()) {
        Some(Picture::Fill(base, part)) => {
            let tint = |i: usize| (u16::from(color[i]) * u16::from(base[i]) / 255) as u8;
            rect(s, at, [tint(0), tint(1), tint(2), (f32::from(color[3]) * part) as u8])?;
        }
        Some(Picture::Sign(sign, part, dark)) => {
            let size = height * part / EM;
            let rows = if sign.contains("~n~") { 2 } else { 1 };
            let color = if dark { [0, 0, 0, color[3]] } else { color };
            let y = y - metrics::height(rows, size) / 2.0;
            s.engine.draw_text(Text { text: sign.to_owned(), x, y, size, font: 0, color, align: 1, left: 0.0, right: 1.0, flags: 0 });
        }
        None => {}
    }
    Ok(Some(0))
}
fn request_textures(s: &Stack) -> Returned {
    let dict = s.text(1);
    if !familiar(&dict) {
        s.native(TEXTURES_REQUEST, &[code_of(&dict)], 0)?;
    }
    Ok(Some(0))
}
fn are_textures_loaded(s: &Stack) -> Returned {
    /// Un script attend souvent sans fin un dictionnaire du jeu précédent : lui dire pourquoi.
    const PATIENCE_MS: u64 = 10_000;
    let dict = s.text(1);
    if familiar(&dict) || textures_loaded(s, code_of(&dict))? {
        return s.give_bool(true);
    }
    let now = s.game_ms();
    let since = *s.screen().asked.entry(dict.clone()).or_insert(now);
    if now.saturating_sub(since) > PATIENCE_MS {
        tell_once(s, &dict, || format!("HasStreamedTextureDictLoaded: '{dict}' has not loaded after 10 s. The pictures of le jeu précédent are not in le jeu"));
    }
    s.give_bool(false)
}
fn release_textures(s: &Stack) -> Returned {
    let dict = s.text(1);
    if !familiar(&dict) {
        s.native(TEXTURES_RELEASE, &[code_of(&dict)], 0)?;
    }
    Ok(Some(0))
}
fn tell_once(s: &Stack, key: &str, text: impl FnOnce() -> String) {
    let new = s.screen().told.insert(key.to_owned());
    if new {
        s.say(&text());
    }
}

// --- Les écrans Scaleform.

fn new_movie(s: &Stack, name: String) -> Returned {
    let movie = Movie::of(&name);
    if movie.is_none() {
        tell_once(s, &name, || format!("RequestScaleformMovie: '{name}' is not in le jeu and Macca has nothing in its place: it draws nothing"));
    }
    let id = {
        let mut screen = s.screen();
        screen.last_movie += 1;
        let id = screen.last_movie;
        screen.movies.insert(id, (name, movie.unwrap_or(Movie::Nothing)));
        id
    };
    s.give_number(id as f64)
}
fn request_movie_instance(s: &Stack) -> Returned {
    new_movie(s, s.text(1).to_ascii_lowercase())
}
/// Le même film redemandé, comme le font les menus à chaque image : son numéro.
fn request_movie(s: &Stack) -> Returned {
    let name = s.text(1).to_ascii_lowercase();
    let known = s.screen().movies.iter().find(|(_, m)| m.0 == name).map(|(&id, _)| id);
    match known {
        Some(id) => s.give_number(id as f64),
        None => new_movie(s, name),
    }
}
fn is_movie_loaded(s: &Stack) -> Returned {
    let known = s.screen().movies.contains_key(&s.integer(1));
    s.give_bool(known)
}
fn release_movie(s: &Stack) -> Returned {
    s.screen().movies.remove(&s.integer(1));
    Ok(Some(0))
}

fn begin_method(s: &Stack) -> Returned {
    let id = s.integer(1);
    let known = {
        let mut screen = s.screen();
        screen.method = Some((id, s.text(2).to_ascii_uppercase(), Vec::new()));
        screen.movies.contains_key(&id)
    };
    s.give_bool(known)
}
fn add_word(s: &Stack, word: Word) -> Returned {
    if let Some(method) = &mut s.screen().method {
        method.2.push(word);
    }
    Ok(Some(0))
}
fn add_number_word(s: &Stack) -> Returned {
    add_word(s, Word::Number(s.number(1).unwrap_or(0.0)))
}
fn add_flag_word(s: &Stack) -> Returned {
    add_word(s, Word::Number(f64::from(u8::from(s.flag(1)))))
}
fn add_text_word(s: &Stack) -> Returned {
    add_word(s, Word::Text(s.text(1)))
}
fn add_empty_word(s: &Stack) -> Returned {
    add_word(s, Word::Text(String::new()))
}
fn end_text_word(s: &Stack) -> Returned {
    let text = with_keys(s, composed(s));
    add_word(s, Word::Text(text))
}
fn end_method(s: &Stack) -> Returned {
    let taken = s.screen().method.take();
    let Some((id, name, words)) = taken else { return Ok(Some(0)) };
    let word = |i: usize| words.get(i).map_or("", Word::text).to_owned();
    let number = |i: usize| if let Some(Word::Number(n)) = words.get(i) { Some(*n) } else { None };
    // Le rang, une touche ou plusieurs, puis ce qu'elles font.
    let button = (name == "SET_DATA_SLOT").then(|| {
        let mut texts: Vec<&str> = words.iter().skip(1).map_while(|w| if let Word::Text(t) = w { Some(t.as_str()) } else { None }).collect();
        let does = texts.pop().unwrap_or_default();
        let keys: Vec<String> = texts.iter().map(|code| key_names(s, code)).filter(|k| !k.is_empty()).collect();
        (number(0).unwrap_or(0.0) as i64, format!("{does}  {}", keys.join(" ")))
    });
    let mut screen = s.screen();
    let Some((_, movie)) = screen.movies.get_mut(&id) else { return Ok(Some(0)) };
    match movie {
        Movie::Buttons(slots) => match (name.as_str(), button) {
            ("CLEAR_ALL" | "SET_DATA_SLOT_EMPTY", _) => slots.clear(),
            (_, Some((slot, text))) => _ = slots.insert(slot, text),
            _ => {}
        },
        Movie::Message(_, shown) => {
            if name.starts_with("SHOW_") && name.ends_with("MESSAGE") {
                *shown = Some((word(0), word(1)));
            } else if name.starts_with("TRANSITION_") || name.ends_with("_OUT") || name == "ROLL_UP_BACKGROUND" || name == "RESET_MOVIE" {
                *shown = None;
            }
        }
        Movie::News(title, lines, shown) => {
            let place = format!("{:?}/{:?}", number(0), number(1));
            match name.as_str() {
                "SET_TEXT" => *title = Some((word(0), word(1))),
                "SET_SCROLL_TEXT" => _ = lines.insert(place, word(2)),
                "DISPLAY_SCROLL_TEXT" => *shown = lines.get(&place).cloned(),
                "CLEAR_SCROLL_TEXT" => *shown = None,
                _ => {}
            }
        }
        Movie::Countdown(shown) => {
            if name == "SET_MESSAGE" {
                let text = number(0).map_or_else(|| word(0), |n| n.to_string());
                let part = |i: usize| number(i).unwrap_or(255.0).clamp(0.0, 255.0) as u8;
                *shown = Some((text, [part(1), part(2), part(3), 255]));
            }
        }
        Movie::Nothing => {}
    }
    Ok(Some(0))
}
/// Aucun de ces écrans ne répond : la réponse est là tout de suite, et vaut zéro.
fn end_method_with_return(s: &Stack) -> Returned {
    end_method(s)?;
    s.give_number(1.0)
}
fn always_true(s: &Stack) -> Returned {
    s.give_bool(true)
}
fn always_false(s: &Stack) -> Returned {
    s.give_bool(false)
}
fn always_zero(s: &Stack) -> Returned {
    s.give_number(0.0)
}
fn always_one(s: &Stack) -> Returned {
    s.give_number(1.0)
}
fn always_empty(s: &Stack) -> Returned {
    s.give_text("")
}
fn call_method(s: &Stack) -> Returned {
    s.screen().method = Some((s.integer(1), s.text(2).to_ascii_uppercase(), Vec::new()));
    end_method(s)
}

/// Les touches d'un bouton d'aide : « t_E » une lettre, « b_194 » un signe, « ~INPUT_CONTEXT~ » une commande ; « % » entre deux touches.
fn key_names(s: &Stack, code: &str) -> String {
    let name = |one: &str| -> String {
        if let Some(number) = one.strip_prefix("b_").and_then(|n| n.parse::<u32>().ok()) {
            return key_sign(number);
        }
        if let Some((start, letter)) = one.split_once('_')
            && ["t", "T", "w", "W"].contains(&start)
        {
            return letter.to_owned();
        }
        match one.strip_prefix('~').and_then(|n| n.strip_suffix('~')).filter(|n| n.starts_with("INPUT_")) {
            Some(control) => s.engine.control_label(control).unwrap_or_default(),
            None => one.to_owned(),
        }
    };
    code.split('%').map(name).filter(|n| !n.is_empty()).map(|n| format!("~h~[{n}]~h~")).collect::<Vec<_>>().join(" ")
}
fn key_sign(number: u32) -> String {
    let sign = match number {
        100 => "🖱\u{FE0E} 1",
        101 => "🖱\u{FE0E} 2",
        102 => "🖱\u{FE0E} 3",
        115 => "🖱\u{FE0E} ▲\u{FE0E}",
        116 => "🖱\u{FE0E} ▼\u{FE0E}",
        170..=181 => return format!("F{}", number - 169),
        194 => "↑",
        195 => "↓",
        196 => "←",
        197 => "→",
        198 => "Del",
        199 => "Esc",
        1000 => "Shift",
        1002 => "Tab",
        1003 => "Enter",
        1004 => "Backspace",
        1013 => "Ctrl",
        1015 => "Alt",
        2000 => "Space",
        _ => "",
    };
    sign.to_owned()
}
fn button_of_control(s: &Stack) -> Returned {
    let label = s.engine.control_label(&s.integer(2).to_string());
    s.give_text(&label.map_or_else(String::new, |l| format!("t_{l}")))
}

/// À chaque image. La place de DrawScaleformMovie ne compte pas : chaque écran refait a la sienne.
fn draw_movie(s: &Stack, id: i64, alpha: f32) -> Returned {
    let dim = |part: f32| (alpha * part) as u8;
    let text = |text: &str, [x, y]: [f32; 2], size: f32, font: i64, align: u8, [left, right]: [f32; 2], flags: u8| {
        if !text.is_empty() {
            s.engine.draw_text(Text { text: text.to_owned(), x, y, size, font, color: [255, 255, 255, dim(1.0)], align, left, right, flags });
        }
    };
    let screen = s.screen();
    let Some((_, movie)) = screen.movies.get(&id) else { return Ok(Some(0)) };
    match movie {
        Movie::Buttons(slots) => {
            let line: Vec<&str> = slots.values().rev().map(String::as_str).collect();
            text(&line.join("     "), [0.985, 0.935], 0.32, 0, 2, [0.1, 0.985], 4);
        }
        Movie::Message([big, small, top], Some((title, rest))) => {
            let title_tall = metrics::height(1, *big);
            let tall = title_tall + if rest.is_empty() { 0.0 } else { metrics::height(1, small + 0.1) };
            rect(s, [0.5, top + tall / 2.0, 1.0, tall + 0.03], [0, 0, 0, dim(0.45)])?;
            text(title, [0.5, *top], *big, 7, 1, [0.05, 0.95], 1);
            text(rest, [0.5, top + title_tall], *small, 0, 1, [0.1, 0.9], 1);
        }
        Movie::News(Some((title, rest)), _, shown) => {
            rect(s, [0.5, 0.86, 1.0, 0.1], [176, 16, 24, dim(0.92)])?;
            text(title, [0.06, 0.82], 0.8, 4, 0, [0.0, 0.95], 0);
            text(rest, [0.06, 0.872], 0.42, 0, 0, [0.0, 0.95], 0);
            if let Some(line) = shown {
                rect(s, [0.5, 0.93, 1.0, 0.04], [12, 12, 14, dim(0.92)])?;
                text(line, [0.06, 0.916], 0.36, 0, 0, [0.0, 0.95], 0);
            }
        }
        Movie::Countdown(Some((number, [r, g, b, _]))) => {
            let color = [*r, *g, *b, dim(1.0)];
            s.engine.draw_text(Text { text: number.clone(), x: 0.5, y: 0.3, size: 4.0, font: 7, color, align: 1, left: 0.0, right: 1.0, flags: 1 });
        }
        _ => {}
    }
    Ok(Some(0))
}
fn draw_movie_fullscreen(s: &Stack) -> Returned {
    draw_movie(s, s.integer(1), s.float(5, 255.0).clamp(0.0, 255.0))
}
fn draw_movie_masked(s: &Stack) -> Returned {
    let alpha = s.float(6, 255.0).clamp(0.0, 255.0);
    draw_movie(s, s.integer(1), alpha)?;
    draw_movie(s, s.integer(2), alpha)
}
fn draw_movie_placed(s: &Stack) -> Returned {
    draw_movie(s, s.integer(1), s.float(9, 255.0).clamp(0.0, 255.0))
}

// --- Les formes dans le monde, pour cette image : derrière les murs, elles se cachent.

/// Les arguments à la suite, trois nombres ou un vecteur partout : les mêmes nombres.
fn flat<const N: usize>(s: &Stack) -> Result<[Option<f32>; N], String> {
    let (mut out, mut n) = ([None; N], 0);
    for at in 1..=s.count() {
        let values = match s.vector3(at) {
            Some(v) => v.map(Some),
            None => [s.number(at).map(|x| x as f32).or_else(|| s.is_bool(at).then(|| f32::from(u8::from(s.flag(at))))), None, None],
        };
        let many = if s.vector3(at).is_some() { 3 } else { 1 };
        for v in values.into_iter().take(many) {
            if n < N {
                out[n] = v;
                n += 1;
            }
        }
    }
    if out.iter().flatten().all(|x| x.is_finite()) { Ok(out) } else { Err("a finite number is expected".to_owned()) }
}
fn color_at<const N: usize>(a: &[Option<f32>; N], first: usize) -> Color {
    std::array::from_fn(|i| a[first + i].unwrap_or(255.0).clamp(0.0, 255.0) as u8)
}
fn at<const N: usize>(a: &[Option<f32>; N], first: usize) -> [f32; 3] {
    std::array::from_fn(|i| a[first + i].unwrap_or(0.0))
}

/// bob : il monte et descend ; face : tourné vers la caméra ; spin : il tourne.
fn draw_marker(s: &Stack) -> Returned {
    let a = flat::<21>(s)?;
    let on = |i: usize| a[i].is_some_and(|x| x != 0.0);
    let (mut place, mut rotation, now) = (at(&a, 1), at(&a, 7), s.game_ms() as f64);
    if on(17) {
        place[2] += ((now / 400.0).sin() * 0.12) as f32;
    }
    if on(18) {
        let r = s.native(CAMERA, &[], 2)?;
        let (x, y) = (f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32));
        rotation[2] = (y - place[1]).atan2(x - place[0]).to_degrees() + 90.0;
    }
    if on(20) {
        rotation[2] += (now * 0.09 % 360.0) as f32;
    }
    let scale = std::array::from_fn(|i| a[10 + i].unwrap_or(1.0));
    s.engine.shapes.borrow_mut().marker(a[0].unwrap_or(0.0) as i64, &Frame::new(place, at(&a, 4), rotation, scale), color_at(&a, 13));
    Ok(Some(0))
}
fn draw_line(s: &Stack) -> Returned {
    let a = flat::<10>(s)?;
    s.engine.shapes.borrow_mut().line(at(&a, 0), at(&a, 3), color_at(&a, 6));
    Ok(Some(0))
}
fn draw_poly(s: &Stack) -> Returned {
    let a = flat::<13>(s)?;
    s.engine.shapes.borrow_mut().triangle([at(&a, 0), at(&a, 3), at(&a, 6)], [color_at(&a, 9); 3]);
    Ok(Some(0))
}
fn draw_box(s: &Stack) -> Returned {
    let a = flat::<10>(s)?;
    s.engine.shapes.borrow_mut().cuboid(at(&a, 0), at(&a, 3), color_at(&a, 6));
    Ok(Some(0))
}
/// L'opacité va de 0 à 1.
fn draw_sphere(s: &Stack) -> Returned {
    let mut a = flat::<8>(s)?;
    a[7] = Some(a[7].map_or(255.0, |o| if o <= 1.0 { o * 255.0 } else { o }));
    s.engine.shapes.borrow_mut().sphere(at(&a, 0), a[3].unwrap_or(0.0), color_at(&a, 4));
    Ok(Some(0))
}

/// Les fonctions, par leur nom ; l'outil des fiches et les essais lisent cette table.
pub(super) const FUNCTIONS: &[(&str, Direct)] = &[
    ("SetTextFont", set_text_font),
    ("SetTextScale", set_text_scale),
    ("SetTextColour", set_text_colour),
    ("SetTextCentre", set_text_centre),
    ("SetTextJustification", set_text_justification),
    ("SetTextRightJustify", set_text_right),
    ("SetTextWrap", set_text_wrap),
    ("SetTextDropShadow", set_text_shadow),
    ("SetTextDropshadow", set_text_shadow_of),
    ("SetTextOutline", set_text_outline),
    ("SetTextEdge", nothing),
    ("SetTextProportional", nothing),
    ("AddTextEntry", add_text_entry),
    ("DoesTextLabelExist", does_label_exist),
    ("GetLabelText", get_label_text),
    ("GetStreetNameFromHashKey", get_street_name),
    ("GetNameOfZone", get_name_of_zone),
    ("BeginTextCommandDisplayText", begin_text),
    ("AddTextComponentSubstringPlayerName", add_text),
    ("AddTextComponentInteger", add_integer),
    ("AddTextComponentFloat", add_float),
    ("AddTextComponentSubstringTextLabel", add_label),
    ("EndTextCommandDisplayText", end_text),
    ("SetDrawOrigin", set_origin),
    ("ClearDrawOrigin", clear_origin),
    ("BeginTextCommandDisplayHelp", begin_text),
    ("EndTextCommandDisplayHelp", end_help),
    ("DisplayHelpTextThisFrame", help_of_label),
    ("ClearHelp", clear_help),
    ("ClearAllHelpMessages", clear_help),
    ("IsHelpMessageBeingDisplayed", is_help_shown),
    ("BeginTextCommandPrint", begin_text),
    ("EndTextCommandPrint", end_print),
    ("ClearPrints", clear_prints),
    ("BeginTextCommandSetBlipName", begin_text),
    ("EndTextCommandSetBlipName", end_blip_name),
    ("UiPromptSetLiteralText", prompt_text),
    // Les anciens noms les plus employés ; les autres passent par natives/previous-names.tsv.
    ("SetTextEntry", begin_text),
    ("AddTextComponentString", add_text),
    ("AddTextComponentSubstringKeyboardDisplay", add_text),
    ("DrawText", end_text),
    ("SetTextComponentFormat", begin_text),
    ("DisplayHelpTextFromStringLabel", end_help),
    ("SetTextEntry_2", begin_text),
    ("DrawSubtitleTimed", end_print),
    ("BeginTextCommandGetScreenWidthOfDisplayText", begin_text),
    ("EndTextCommandGetScreenWidthOfDisplayText", end_width),
    ("BeginTextCommandGetNumberOfLinesForString", begin_text),
    ("EndTextCommandGetNumberOfLinesForString", end_lines),
    ("GetRenderedCharacterHeight", character_height),
    ("GetSafeZoneSize", always_one),
    ("SetScriptGfxAlign", set_anchor),
    ("SetScriptGfxAlignParams", set_anchor_params),
    ("ResetScriptGfxAlign", reset_anchor),
    ("GetScriptGfxAlignPosition", anchored),
    ("DrawRect", draw_rect),
    ("DrawSprite", draw_sprite),
    ("RequestStreamedTextureDict", request_textures),
    ("HasStreamedTextureDictLoaded", are_textures_loaded),
    ("SetStreamedTextureDictAsNoLongerNeeded", release_textures),
    ("RequestScaleformMovie", request_movie),
    ("RequestScaleformMovieInstance", request_movie_instance),
    ("RequestScaleformMovieSkipRenderWhilePaused", request_movie),
    ("HasScaleformMovieLoaded", is_movie_loaded),
    ("SetScaleformMovieAsNoLongerNeeded", release_movie),
    ("BeginScaleformMovieMethod", begin_method),
    ("ScaleformMovieMethodAddParamInt", add_number_word),
    ("ScaleformMovieMethodAddParamFloat", add_number_word),
    ("ScaleformMovieMethodAddParamBool", add_flag_word),
    ("ScaleformMovieMethodAddParamTextureNameString", add_text_word),
    ("ScaleformMovieMethodAddParamPlayerNameString", add_text_word),
    ("ScaleformMovieMethodAddParamLatestBriefString", add_empty_word),
    ("BeginTextCommandScaleformString", begin_text),
    ("EndTextCommandScaleformString", end_text_word),
    ("EndTextCommandUnparsedScaleformString", end_text_word),
    ("EndScaleformMovieMethod", end_method),
    ("EndScaleformMovieMethodReturnValue", end_method_with_return),
    ("IsScaleformMovieMethodReturnValueReady", always_true),
    ("GetScaleformMovieMethodReturnValueInt", always_zero),
    ("GetScaleformMovieMethodReturnValueBool", always_false),
    ("GetScaleformMovieMethodReturnValueString", always_empty),
    ("CallScaleformMovieMethod", call_method),
    ("DrawScaleformMovieFullscreen", draw_movie_fullscreen),
    ("DrawScaleformMovieFullscreenMasked", draw_movie_masked),
    ("DrawScaleformMovie", draw_movie_placed),
    ("GetControlInstructionalButtonsString", button_of_control),
    ("BeginTextCommandThefeedPost", begin_text),
    ("EndTextCommandThefeedPostTicker", end_note),
    ("EndTextCommandThefeedPostTickerForced", end_note),
    ("EndTextCommandThefeedPostTickerWithTokens", end_note),
    ("EndTextCommandThefeedPostMpticker", end_note),
    ("EndTextCommandThefeedPostMessagetext", end_message),
    ("EndTextCommandThefeedPostMessagetextTu", end_message),
    ("EndTextCommandThefeedPostMessagetextWithCrewTag", end_message),
    ("EndTextCommandThefeedPostMessagetextWithCrewTagAndAdditionalIcon", end_message),
    ("ThefeedRemoveItem", remove_note),
    ("BeginTextCommandBusyspinnerOn", begin_text),
    ("EndTextCommandBusyspinnerOn", end_busy),
    ("DrawMarker", draw_marker),
    ("DrawLine", draw_line),
    ("DrawPoly", draw_poly),
    ("DrawBox", draw_box),
    ("DrawSphere", draw_sphere),
];

/// Les natives du jeu que cet écran complète : sans réponse d'ici, la native répond.
pub(super) const OVER: &[(&str, Direct)] = &[("BusyspinnerOff", busy_off), ("BusyspinnerIsOn", busy_is_on)];
