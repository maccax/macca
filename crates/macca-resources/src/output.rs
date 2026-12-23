//! Où va ce que la couche Lua écrit : en partie, le journal (`tracing`) et la console F8 ; en essai, une liste en
//! mémoire. Le client écrit depuis le fil du jeu : une sortie n'attend jamais.

use std::sync::{Arc, Mutex};

/// Le genre d'une ligne.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// Un `print`, une réponse à une commande.
    Line,
    /// Une erreur de script, un refus, un avertissement de temps.
    Alert,
}

#[derive(Clone)]
pub struct Output(Arc<dyn Fn(Level, &str) + Send + Sync>);

impl Output {
    pub fn new(f: impl Fn(Level, &str) + Send + Sync + 'static) -> Output {
        Output(Arc::new(f))
    }

    /// Le journal de la partie et la console F8.
    pub fn journal() -> Output {
        Output::new(|level, text| {
            match level {
                Level::Line => tracing::info!("{}", macca_locales::say("scripts_line", &[&text])),
                Level::Alert => tracing::warn!("{}", macca_locales::say("scripts_line", &[&text])),
            }
            crate::console::add(text);
        })
    }

    /// Une sortie qui garde tout en mémoire, et la liste à relire (essais).
    pub fn memory() -> (Output, Arc<Mutex<Vec<String>>>) {
        let lines = Arc::new(Mutex::new(Vec::new()));
        let copy = lines.clone();
        let output = Output::new(move |_, text| {
            copy.lock().unwrap_or_else(|e| e.into_inner()).push(text.to_owned());
        });
        (output, lines)
    }

    pub fn line(&self, text: &str) {
        (self.0)(Level::Line, text);
    }

    pub fn alert(&self, text: &str) {
        (self.0)(Level::Alert, text);
    }
}

impl std::fmt::Debug for Output {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Sortie")
    }
}

/// Retire les codes de couleur (`^0` à `^9`) d'un texte : la console et le journal n'ont pas de couleurs.
pub fn without_colors(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains('^') {
        return std::borrow::Cow::Borrowed(text);
    }
    let mut s = String::with_capacity(text.len());
    let mut c = text.chars().peekable();
    while let Some(x) = c.next() {
        if x == '^' && c.peek().is_some_and(char::is_ascii_digit) {
            c.next();
        } else {
            s.push(x);
        }
    }
    std::borrow::Cow::Owned(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removed_colors() {
        assert_eq!(without_colors("^1Erreur^7 : 2^3 = 8, x^y"), "Erreur : 2 = 8, x^y");
        assert_eq!(without_colors("rien"), "rien");
    }
}
