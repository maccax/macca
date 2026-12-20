//! Un texte libre à l'écran, composé comme dans le jeu précédent : des réglages, une étiquette, des morceaux, puis sa place. Chaque ressource garde les siens.
//! La couche donne la liste à la page de Macca, qui la peint (`apps/macca-nui`). Aide, notification, consigne et nom d'un repère ne sont pas ici : le
//! jeu sait les montrer (`UiFeedPost…`, `UilogSetCachedObjective`, `SetBlipName`).

use std::collections::HashMap;
use std::fmt::Write;

use crate::abi::Word;
use crate::metrics::{self, EM};
use crate::{Answer, Asked, Function, State};

type Color = [u8; 4];

/// Un texte tel que la page le peint. Les places sont en part de l'écran ; `align` : à gauche, au milieu, à droite ; `flags` : ombre (1),
/// contour (2).
#[derive(Clone, Debug, PartialEq)]
struct Shown {
    text: String,
    at: [f32; 2],
    style: Style,
}

/// Les réglages du prochain texte ; ils reviennent au défaut après lui.
#[derive(Clone, Debug, PartialEq)]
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
        Style { font: 0, size: 0.5, color: [255; 4], align: 0, left: 0.0, right: 1.0, flags: 0 }
    }
}

/// Le texte d'une ressource.
#[derive(Default)]
pub struct Page {
    style: Style,
    /// Le texte en cours : son étiquette, et ce qui y est ajouté.
    label: String,
    parts: Vec<String>,
    entries: HashMap<String, String>,
    origin: Option<[f32; 3]>,
}

impl Page {
    /// Le texte en cours, fini : le modèle de AddTextEntry (`~a~`, `~1~` : ce qui a été ajouté, dans l'ordre), sinon ce qui a été ajouté.
    fn compose(&mut self) -> String {
        let (label, parts) = (std::mem::take(&mut self.label), std::mem::take(&mut self.parts));
        let Some(model) = self.entries.get(&label) else {
            return if parts.is_empty() && label != "STRING" { label } else { parts.concat() };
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
}

/// La liste de ce tick, et celle déjà donnée : un texte fixe ne coûte que sa comparaison.
#[derive(Default)]
pub struct Drawn {
    now: Vec<Shown>,
    given: Vec<Shown>,
    json: String,
}

impl Drawn {
    /// Au plus tant de textes par image ; le reste ne se voit pas.
    const MAX: usize = 256;

    fn add(&mut self, text: Shown) {
        if self.now.len() < Drawn::MAX {
            self.now.push(text);
        }
    }

    /// La fin du tick : la liste en JSON, et si elle a changé.
    pub fn close(&mut self) -> (&str, bool) {
        let changed = self.now != self.given;
        if changed {
            self.json.clear();
            self.json.push('[');
            for (i, shown) in self.now.iter().enumerate() {
                if i > 0 {
                    self.json.push(',');
                }
                shown.pack(&mut self.json);
            }
            self.json.push(']');
            std::mem::swap(&mut self.now, &mut self.given);
        }
        self.now.clear();
        (&self.json, changed)
    }
}

impl Shown {
    /// Dans l'ordre que lit la page : le texte, sa place, sa taille, sa police, sa couleur, son alignement, ses bords, ses options.
    fn pack(&self, out: &mut String) {
        out.push_str("[\"");
        for c in self.text.chars().take(1000) {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                c if c.is_control() => {}
                c => out.push(c),
            }
        }
        out.push('"');
        let s = &self.style;
        let number = |x: f32| if x.is_finite() { (f64::from(x) * 10_000.0).round() / 10_000.0 } else { 0.0 };
        let _ = write!(out, ",{},{},{},{}", number(self.at[0]), number(self.at[1]), number(s.size), s.font);
        for c in s.color {
            let _ = write!(out, ",{c}");
        }
        let _ = write!(out, ",{},{},{},{}]", s.align, number(s.left), number(s.right), s.flags);
    }
}

impl State {
    fn page(&mut self, a: &Asked) -> &mut Page {
        self.pages.entry(a.0.resource).or_default()
    }

    /// Le texte que cette ressource a donné à cette étiquette.
    pub fn entry(&self, resource: u32, key: &str) -> Option<String> {
        self.pages.get(&resource)?.entries.get(key).cloned()
    }
}

fn align(s: &mut State, a: &mut Asked, to: u8) -> Answer {
    let on = a.flag(1);
    let style = &mut s.page(a).style;
    if on {
        style.align = to;
    } else if style.align == to {
        style.align = 0;
    }
    Ok(0)
}
fn centre(s: &mut State, a: &mut Asked) -> Answer {
    align(s, a, 1)
}
fn right(s: &mut State, a: &mut Asked) -> Answer {
    align(s, a, 2)
}
fn justification(s: &mut State, a: &mut Asked) -> Answer {
    s.page(a).style.align = [1, 0, 2].get(a.integer(1) as usize).copied().unwrap_or(0);
    Ok(0)
}
fn font(s: &mut State, a: &mut Asked) -> Answer {
    s.page(a).style.font = a.integer(1);
    Ok(0)
}
fn scale(s: &mut State, a: &mut Asked) -> Answer {
    s.page(a).style.size = a.float(2, 0.5);
    Ok(0)
}
fn colour(s: &mut State, a: &mut Asked) -> Answer {
    s.page(a).style.color = crate::color(&a.flat::<4>());
    Ok(0)
}
fn wrap(s: &mut State, a: &mut Asked) -> Answer {
    let style = &mut s.page(a).style;
    (style.left, style.right) = (a.float(1, 0.0), a.float(2, 1.0));
    Ok(0)
}
fn shadow(s: &mut State, a: &mut Asked) -> Answer {
    s.page(a).style.flags |= 1;
    Ok(0)
}
fn shadow_of(s: &mut State, a: &mut Asked) -> Answer {
    if a.float(1, 1.0) > 0.0 { shadow(s, a) } else { Ok(0) }
}
fn outline(s: &mut State, a: &mut Asked) -> Answer {
    s.page(a).style.flags |= 2;
    Ok(0)
}
/// Sans effet, dans le jeu précédent non plus.
fn nothing(_: &mut State, _: &mut Asked) -> Answer {
    Ok(0)
}

fn add_entry(s: &mut State, a: &mut Asked) -> Answer {
    let (key, text) = (a.text(1), a.text(2));
    s.page(a).entries.insert(key, text);
    Ok(0)
}
fn begin(s: &mut State, a: &mut Asked) -> Answer {
    let page = s.page(a);
    page.label = a.text(1);
    page.parts.clear();
    Ok(0)
}
fn add(s: &mut State, a: &mut Asked) -> Answer {
    let part = a.text(1);
    s.page(a).parts.push(part);
    Ok(0)
}
fn add_integer(s: &mut State, a: &mut Asked) -> Answer {
    let part = a.integer(1).to_string();
    s.page(a).parts.push(part);
    Ok(0)
}
fn add_float(s: &mut State, a: &mut Asked) -> Answer {
    let part = format!("{:.*}", a.float(2, 2.0).clamp(0.0, 10.0) as usize, a.number(1).unwrap_or(0.0));
    s.page(a).parts.push(part);
    Ok(0)
}
fn add_label(s: &mut State, a: &mut Asked) -> Answer {
    let key = a.text(1);
    let page = s.page(a);
    let part = page.entries.get(&key).cloned().unwrap_or(key);
    page.parts.push(part);
    Ok(0)
}

fn end(s: &mut State, a: &mut Asked) -> Answer {
    let mut at = [a.float(1, 0.0), a.float(2, 0.0)];
    let page = s.page(a);
    let (text, style, origin) = (page.compose(), std::mem::take(&mut page.style), page.origin);
    if let Some(origin) = origin {
        let (game, mut shown) = (a.game(), [0.0f32; 2]);
        if !(game.on_screen)(game.host, &raw const origin, &raw mut shown) {
            return Ok(0);
        }
        at = [at[0] + shown[0], at[1] + shown[1]];
    }
    if !text.is_empty() {
        s.drawn.add(Shown { text, at, style });
    }
    Ok(0)
}
/// Le point du monde d'où part le prochain texte, jusqu'à ClearDrawOrigin.
fn set_origin(s: &mut State, a: &mut Asked) -> Answer {
    s.page(a).origin = Some(crate::place(&a.flat::<3>()));
    Ok(0)
}
fn clear_origin(s: &mut State, a: &mut Asked) -> Answer {
    s.page(a).origin = None;
    Ok(0)
}

// --- La place d'un texte, mesurée avec les polices de Macca.

fn width(s: &mut State, a: &mut Asked) -> Answer {
    let page = s.page(a);
    let (text, style) = (page.compose(), std::mem::take(&mut page.style));
    let aspect = (a.game().aspect)(a.game().host).max(0.1);
    a.give(0, Word::number((metrics::width(&text, style.font, style.size) / aspect).into()))
}
fn lines(s: &mut State, a: &mut Asked) -> Answer {
    let x = a.float(1, 0.0);
    let page = s.page(a);
    let (text, style) = (page.compose(), std::mem::take(&mut page.style));
    let room = match style.align {
        0 => style.right - x,
        1 => 2.0 * (x - style.left).min(style.right - x),
        _ => style.right - style.left,
    };
    let aspect = (a.game().aspect)(a.game().host).max(0.1);
    a.give(0, Word::number(metrics::lines(&text, style.font, style.size, room.max(0.02) * aspect).into()))
}
fn height(_: &mut State, a: &mut Asked) -> Answer {
    a.give(0, Word::number((EM * a.float(1, 0.0)).into()))
}

pub const FUNCTIONS: &[(&str, Function)] = &[
    ("SetTextFont", font),
    ("SetTextScale", scale),
    ("SetTextColour", colour),
    ("SetTextCentre", centre),
    ("SetTextJustification", justification),
    ("SetTextRightJustify", right),
    ("SetTextWrap", wrap),
    ("SetTextDropShadow", shadow),
    ("SetTextDropshadow", shadow_of),
    ("SetTextOutline", outline),
    ("SetTextEdge", nothing),
    ("SetTextProportional", nothing),
    ("AddTextEntry", add_entry),
    ("BeginTextCommandDisplayText", begin),
    ("AddTextComponentSubstringPlayerName", add),
    ("AddTextComponentInteger", add_integer),
    ("AddTextComponentFloat", add_float),
    ("AddTextComponentSubstringTextLabel", add_label),
    ("EndTextCommandDisplayText", end),
    ("SetDrawOrigin", set_origin),
    ("ClearDrawOrigin", clear_origin),
    ("BeginTextCommandGetScreenWidthOfDisplayText", begin),
    ("EndTextCommandGetScreenWidthOfDisplayText", width),
    ("BeginTextCommandGetNumberOfLinesForString", begin),
    ("EndTextCommandGetNumberOfLinesForString", lines),
    ("GetRenderedCharacterHeight", height),
    // Les anciens noms que portent encore bien des scripts.
    ("SetTextEntry", begin),
    ("AddTextComponentString", add),
    ("DrawText", end),
];
