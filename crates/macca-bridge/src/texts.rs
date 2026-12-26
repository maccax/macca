//! Les textes du jeu qu'une ressource change (`SetGameText`), et les derniers que le jeu a montrés (`gametexts`, console F8).

use std::collections::BTreeMap;
use std::sync::Mutex;

use crate::game::{labels, texts};

/// Le jeu couperait un texte plus long, au milieu d'une phrase.
const LONGEST: usize = 500;
/// Au-delà, la console en dit le nombre : un mot de plus les trie.
const TOLD: usize = 100;

/// Par étiquette, ce que chaque ressource demande ; la dernière l'emporte.
#[derive(Default)]
struct Wishes(BTreeMap<u32, Vec<(String, String)>>);

impl Wishes {
    /// Rend le texte à montrer désormais.
    fn set(&mut self, resource: &str, label: u32, text: Option<&str>) -> Option<&str> {
        let all = self.0.entry(label).or_default();
        all.retain(|(r, _)| r != resource);
        all.extend(text.map(|t| (resource.to_owned(), t.to_owned())));
        if all.is_empty() {
            self.0.remove(&label);
        }
        self.0.get(&label).and_then(|all| all.last()).map(|(_, t)| t.as_str())
    }

    fn of(&self, resource: &str) -> Vec<u32> {
        self.0.iter().filter(|(_, all)| all.iter().any(|(r, _)| r == resource)).map(|(label, _)| *label).collect()
    }
}

static WISHES: Mutex<Wishes> = Mutex::new(Wishes(BTreeMap::new()));
/// Les mots demandés, jusqu'à la prochaine image d'un script : un texte ne se lit que là.
static LOOKING: Mutex<Option<String>> = Mutex::new(None);

/// Ce texte à la place de celui du jeu, ou le sien de nouveau. Vrai si le jeu connaît cette étiquette en ce moment. **Sur un fil de script.**
pub fn set(resource: &str, label: u32, text: Option<&str>) -> Result<bool, String> {
    if label == 0 {
        return Err("the label of a text of the game is expected: its name or its hash".to_owned());
    }
    if text.is_some_and(|t| t.len() > LONGEST) {
        return Err(format!("a text of {LONGEST} bytes at most is expected"));
    }
    let known = labels::read(label).is_some();
    let mut wishes = WISHES.lock().unwrap_or_else(|e| e.into_inner());
    if !texts::change(label, wishes.set(resource, label, text)) {
        return Err("the texts of this game cannot be changed any more: too many different ones since it started".to_owned());
    }
    Ok(known)
}

/// La ressource s'arrête : ses textes redeviennent ceux du jeu, ou ceux d'une autre ressource.
pub fn release(resource: &str) {
    let mut wishes = WISHES.lock().unwrap_or_else(|e| e.into_inner());
    for label in wishes.of(resource) {
        texts::change(label, wishes.set(resource, label, None));
    }
}

/// `gametexts [mots]` : les derniers textes que le jeu a montrés, dits dans la console.
pub fn look(words: &str) {
    *LOOKING.lock().unwrap_or_else(|e| e.into_inner()) = Some(words.to_lowercase());
}

/// À chaque image d'un script.
pub fn turn() {
    let Some(words) = LOOKING.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    let shown: Vec<(u32, String)> = texts::shown().into_iter().filter_map(|label| Some((label, labels::read(label)?))).collect();
    for line in told(&shown, &words) {
        tracing::info!(target: "macca_bridge", "gametexts : {line}");
        macca_resources::console::add(&line);
    }
}

/// Une ligne par texte : son numéro, prêt à copier dans un script, et ce que le joueur lit.
fn told(shown: &[(u32, String)], words: &str) -> Vec<String> {
    let wanted: Vec<_> = shown.iter().filter(|(_, text)| text.to_lowercase().contains(words)).collect();
    let mut lines: Vec<String> = wanted.iter().take(TOLD).map(|(label, text)| format!("0x{label:08X}  {}", text.replace(['\r', '\n'], " "))).collect();
    if wanted.is_empty() {
        lines.push(macca_locales::text("macca.console.gametexts_none").to_owned());
    } else if wanted.len() > TOLD {
        lines.push(macca_locales::format("macca.console.gametexts_more", &[&(wanted.len() - TOLD)]));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_resource_wins_and_gives_back() {
        let mut w = Wishes::default();
        assert_eq!(w.set("a", 7, Some("A")), Some("A"));
        assert_eq!(w.set("b", 7, Some("B")), Some("B"));
        assert_eq!(w.set("a", 7, Some("A2")), Some("A2"), "la dernière demande");
        assert_eq!((w.of("a"), w.of("c")), (vec![7], vec![]));
        assert_eq!(w.set("a", 7, None), Some("B"), "celle d'une autre ressource revient");
        assert_eq!(w.set("b", 7, None), None);
        assert!(w.0.is_empty());
        assert_eq!(w.set("b", 7, None), None, "rien à rendre");
    }

    #[test]
    fn the_console_tells_the_last_texts_of_the_game() {
        let shown = [(0x1A2B, "Paramètres".to_owned()), (0xFFFF_0001, "Une\nCarte".to_owned())];
        assert_eq!(told(&shown, ""), ["0x00001A2B  Paramètres", "0xFFFF0001  Une Carte"]);
        assert_eq!(told(&shown, "carte"), ["0xFFFF0001  Une Carte"]);
        assert_eq!(told(&shown, "radio"), [macca_locales::text("macca.console.gametexts_none")]);
        let many: Vec<_> = (0..130).map(|i| (i, format!("texte {i}"))).collect();
        assert_eq!((told(&many, "").len(), told(&many, "")[100].as_str()), (101, macca_locales::format("macca.console.gametexts_more", &[&30]).as_str()));
    }
}
