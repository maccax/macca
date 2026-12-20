//! La saisie d'un texte par le joueur : une seule à la fois, pour toutes les ressources. La couche montre la ligne à remplir et rend le texte.

use crate::abi::{Game, Text, Word};
use crate::{Answer, Asked, Function, State};

#[derive(Default, PartialEq)]
enum Step {
    /// Rien demandé encore.
    #[default]
    Never,
    Open,
    Done(String),
    Cancelled,
}

#[derive(Default)]
pub struct Typing {
    id: u32,
    /// La ressource qui a demandé.
    owner: u32,
    max: usize,
    step: Step,
}

impl Typing {
    /// Ce que le joueur a écrit, ou `None` s'il abandonne. Le numéro 0 vaut pour toute saisie ouverte (la page s'est arrêtée).
    pub fn answered(&mut self, id: u32, text: Option<&str>) {
        if self.step == Step::Open && (id == 0 || id == self.id) {
            self.step = text.map_or(Step::Cancelled, |text| Step::Done(line(text, self.max)));
        }
    }

    /// Ferme la saisie ouverte, abandonnée ; celle d'une ressource seulement, si elle est donnée.
    pub fn close(&mut self, game: &Game, of: Option<u32>) {
        if self.step == Step::Open && of.is_none_or(|n| n == self.owner) {
            (game.close)(game.host);
            self.step = Step::Cancelled;
        }
    }
}

/// Une seule ligne, sans caractère de commande, jamais plus longue que demandé.
fn line(text: &str, max: usize) -> String {
    text.chars().filter(|c| !c.is_control()).take(max).collect()
}

/// `parts` : les morceaux du texte déjà écrit, à partir du quatrième argument ; la longueur suit.
fn ask(s: &mut State, a: &mut Asked, parts: usize) -> Answer {
    const MAX: i64 = 1000;
    let key = a.text(2);
    // Une étiquette du jeu précédent que personne n'a écrite (« FMMC_KEY_TIP8 ») : la page met son titre.
    let title = s.entry(a.0.resource, &key).unwrap_or_else(|| if key.contains(' ') { key } else { String::new() });
    let max = match a.integer(4 + parts) {
        n if n > 0 => n.min(MAX),
        _ => MAX,
    } as usize;
    let text: String = (4..4 + parts).map(|at| a.text(at)).collect();
    let (title, text) = (crate::metrics::plain(&title).replace('\n', " "), line(&text, max));
    let t = &mut s.typing;
    t.id = t.id.wrapping_add(1).max(1);
    (t.owner, t.max) = (a.0.resource, max);
    let game = a.game();
    // Sans page pour la montrer, elle est abandonnée : un script qui attend la suite ne reste pas bloqué.
    t.step = if (game.ask)(game.host, t.id, Text::new(&title), Text::new(&text), max as u32) { Step::Open } else { Step::Cancelled };
    Ok(0)
}
fn display(s: &mut State, a: &mut Asked) -> Answer {
    ask(s, a, 4)
}
fn display_long(s: &mut State, a: &mut Asked) -> Answer {
    ask(s, a, 8)
}
/// -1 : rien demandé ; 0 : le joueur écrit ; 1 : il a validé ; 2 : il a abandonné.
fn update(s: &mut State, a: &mut Asked) -> Answer {
    a.give(
        0,
        Word::number(match s.typing.step {
            Step::Never => -1.0,
            Step::Open => 0.0,
            Step::Done(_) => 1.0,
            Step::Cancelled => 2.0,
        }),
    )
}
fn result(s: &mut State, a: &mut Asked) -> Answer {
    match &s.typing.step {
        Step::Done(text) => {
            s.said.clone_from(text);
            a.give(0, Word::text(&s.said))
        }
        _ => a.give(0, Word::NIL),
    }
}
fn cancel(s: &mut State, a: &mut Asked) -> Answer {
    s.typing.close(a.game(), None);
    Ok(0)
}

pub const FUNCTIONS: &[(&str, Function)] = &[
    ("DisplayOnscreenKeyboard", display),
    ("DisplayOnscreenKeyboardWithLongerInitialString", display_long),
    ("UpdateOnscreenKeyboard", update),
    ("GetOnscreenKeyboardResult", result),
    ("CancelOnscreenKeyboard", cancel),
];
