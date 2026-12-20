//! La saisie d'un texte par le joueur (`DisplayOnscreenKeyboard`) : une seule à la fois, pour toutes les ressources. L'hôte montre la ligne à
//! remplir et rend le texte ; tant qu'elle est ouverte, le jeu ne reçoit aucune commande.

use std::cell::{Cell, RefCell};

use super::Engine;
use super::fast::{Direct, Returned, Stack};
use crate::host::TextAsked;

/// Qui tient les commandes du joueur pendant la saisie ([`super::controls::Controls::lock`]) ; aucune ressource n'a ce numéro.
const HOLDER: u32 = u32::MAX;

#[derive(Default, PartialEq)]
enum State {
    /// Rien demandé encore.
    #[default]
    Never,
    Open,
    Done(String),
    Cancelled,
}

#[derive(Default)]
pub(crate) struct Typing {
    id: Cell<u32>,
    /// La ressource qui a demandé.
    owner: Cell<u32>,
    max: Cell<usize>,
    state: RefCell<State>,
}

impl Engine {
    fn ask_text(&self, owner: u32, title: String, text: String, max: usize) {
        let t = &self.typing;
        t.id.set(t.id.get().wrapping_add(1));
        t.owner.set(owner);
        t.max.set(max);
        let asked = TextAsked { id: t.id.get(), title, text, max: max as u32, on_pad: self.controls.on_pad() };
        let open = self.host.as_ref().is_some_and(|h| h.ask_text(Some(&asked)));
        // Sans page pour la montrer, elle est abandonnée : un script qui attend la suite ne reste pas bloqué.
        t.state.replace(if open { State::Open } else { State::Cancelled });
        self.controls.lock(HOLDER, open);
    }

    /// Ce que le joueur a écrit, ou `None` s'il abandonne. Le numéro 0 vaut pour toute saisie ouverte (la page s'est arrêtée).
    pub(crate) fn typed(&self, id: u32, text: Option<&str>) {
        let t = &self.typing;
        if *t.state.borrow() != State::Open || id != 0 && id != t.id.get() {
            return;
        }
        t.state.replace(text.map_or(State::Cancelled, |text| State::Done(line(text, t.max.get()))));
        self.controls.lock(HOLDER, false);
    }

    /// La saisie ouverte se ferme, abandonnée ; celle d'une ressource seulement, si elle est donnée.
    pub(crate) fn close_typing(&self, of: Option<u32>) {
        if *self.typing.state.borrow() != State::Open || of.is_some_and(|n| n != self.typing.owner.get()) {
            return;
        }
        if let Some(host) = &self.host {
            host.ask_text(None);
        }
        self.typed(0, None);
    }
}

/// Une seule ligne, sans caractère de commande, jamais plus longue que demandé.
fn line(text: &str, max: usize) -> String {
    text.chars().filter(|c| !c.is_control()).take(max).collect()
}

/// Sans les codes de couleur du jeu précédent (`~r~`, `~s~`…), que la page de saisie n'a pas.
fn plain(text: &str) -> String {
    let (mut out, mut rest) = (String::with_capacity(text.len()), text);
    while let Some(at) = rest.find('~') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        match after.find('~').filter(|&end| after[..end].bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')) {
            Some(end) => rest = &after[end + 1..],
            None => {
                out.push('~');
                rest = after;
            }
        }
    }
    out + rest
}

/// `parts` : les morceaux du texte déjà écrit, à partir du quatrième argument ; la longueur suit.
fn display_of(s: &Stack, parts: i32) -> Returned {
    const MAX: i64 = 1000;
    let key = s.text(2);
    // Une étiquette du jeu précédent que personne n'a écrite (« FMMC_KEY_TIP8 ») : l'hôte met son titre.
    let title = super::screen::label_text(s, &key).unwrap_or_else(|| if key.contains(' ') { key } else { String::new() });
    let max = match s.integer(4 + parts) {
        n if n > 0 => n.min(MAX),
        _ => MAX,
    } as usize;
    let text: String = (4..4 + parts).map(|at| s.text(at)).collect();
    s.engine.ask_text(s.number_of_resource(), plain(&title), line(&text, max), max);
    Ok(Some(0))
}
fn display(s: &Stack) -> Returned {
    display_of(s, 4)
}
fn display_long(s: &Stack) -> Returned {
    display_of(s, 8)
}
/// -1 : rien demandé ; 0 : le joueur écrit ; 1 : il a validé ; 2 : il a abandonné.
fn update(s: &Stack) -> Returned {
    let state = match &*s.engine.typing.state.borrow() {
        State::Never => -1.0,
        State::Open => 0.0,
        State::Done(_) => 1.0,
        State::Cancelled => 2.0,
    };
    s.give_number(state)
}
fn result(s: &Stack) -> Returned {
    match &*s.engine.typing.state.borrow() {
        State::Done(text) => s.give_text(text),
        _ => s.give_nil(),
    }
}
fn cancel(s: &Stack) -> Returned {
    s.engine.close_typing(None);
    Ok(Some(0))
}

pub(super) const FUNCTIONS: &[(&str, Direct)] = &[
    ("DisplayOnscreenKeyboard", display),
    ("DisplayOnscreenKeyboardWithLongerInitialString", display_long),
    ("UpdateOnscreenKeyboard", update),
    ("GetOnscreenKeyboardResult", result),
    ("CancelOnscreenKeyboard", cancel),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_loses_its_colours_and_a_text_its_extra() {
        assert_eq!(plain("~b~Montant~s~ à ~h~déposer~h~ ~ 50 ~"), "Montant à déposer ~ 50 ~");
        assert_eq!(line("ab\ncé\u{7}def", 4), "abcé");
    }
}
