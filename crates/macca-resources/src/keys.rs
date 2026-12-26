//! Les touches des ressources (`RegisterKeyMapping`) : celle que le créateur propose, et celle que le joueur a choisie à la place, gardée pour ce serveur.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::host::VoiceKey;
use crate::keyboard;

/// Le « numéro de ressource » des touches de Macca lui-même : aucune ressource ne l'a.
pub(crate) const PLATFORM: u32 = u32::MAX;

/// Les touches du vocal : ce qu'elles font, leur nom de rangement (deux mots : aucune ressource ne peut en déclarer un pareil), leur texte et leur touche d'origine. À la manette, le jeu prend déjà
/// tous les boutons : le joueur choisit celui qu'il laisse à sa voix.
pub(crate) const VOICE: [(VoiceKey, &str, &str, u16); 6] = [
    (VoiceKey::Talk, "macca voice talk", "macca.voice.key_talk", 0x4E),
    (VoiceKey::Radio, "macca voice radio", "macca.voice.key_radio", 0xA4),
    (VoiceKey::Reach, "macca voice reach", "macca.voice.key_reach", 0x7A),
    (VoiceKey::Talk, "macca voice talk", "macca.voice.pad_talk", keyboard::NO_BUTTON),
    (VoiceKey::Radio, "macca voice radio", "macca.voice.pad_radio", keyboard::NO_BUTTON),
    (VoiceKey::Reach, "macca voice reach", "macca.voice.pad_reach", keyboard::NO_BUTTON),
];

/// Une commande et sa touche.
#[derive(Clone, Debug)]
pub(crate) struct Shortcut {
    /// Le numéro de la ressource ([`PLATFORM`] : Macca), et son nom.
    pub resource: u32,
    pub owner: String,
    pub command: String,
    pub label: String,
    /// Celle du créateur, et celle qui sert.
    pub default: u16,
    pub code: u16,
}

impl Shortcut {
    /// Une commande a une touche par appareil : le clavier, la souris, la molette et la manette, d'après celle du créateur.
    pub fn device(&self) -> u8 {
        keyboard::device(self.default)
    }
}

/// Une touche telle que le menu la montre.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyLine {
    pub resource: String,
    pub command: String,
    pub label: String,
    /// L'appareil de la touche du créateur ([`keyboard::device`]).
    pub device: u8,
    pub default: u16,
    pub code: u16,
}

/// Les choix du joueur, dans un fichier du dossier de ce serveur : `commande<TAB>appareil<TAB>code`.
#[derive(Default)]
pub(crate) struct Choices {
    file: Option<PathBuf>,
    all: BTreeMap<(String, u8), u16>,
}

impl Choices {
    pub fn open(file: Option<PathBuf>) -> Choices {
        let text = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
        let all = text
            .lines()
            .filter_map(|l| {
                let mut c = l.split('\t');
                Some(((c.next()?.to_owned(), c.next()?.parse().ok()?), c.next()?.parse().ok()?))
            })
            .collect();
        Choices { file, all }
    }

    pub fn get(&self, command: &str, device: u8) -> Option<u16> {
        self.all.get(&(command.to_owned(), device)).copied()
    }

    /// `None` : celle du créateur revient.
    pub fn set(&mut self, command: &str, device: u8, code: Option<u16>) -> std::io::Result<()> {
        let key = (command.to_owned(), device);
        match code {
            Some(c) => drop(self.all.insert(key, c)),
            None => drop(self.all.remove(&key)),
        }
        let Some(file) = &self.file else { return Ok(()) };
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder)?;
        }
        // À côté puis à la place : une coupure ne laisse jamais un fichier à moitié écrit.
        let aside = file.with_extension("new");
        std::fs::write(&aside, self.all.iter().map(|((c, d), k)| format!("{c}\t{d}\t{k}\n")).collect::<String>())?;
        std::fs::rename(aside, file)
    }
}

/// Le texte d'une touche donné par un créateur, sans ce que l'affichage du jeu lirait comme un ordre.
pub(crate) fn clean(label: &str, command: &str) -> String {
    let text: String = label.chars().map(|c| if c.is_control() { ' ' } else { c }).filter(|c| !matches!(c, '~' | '<' | '>')).collect();
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() { command.trim_start_matches('+').to_owned() } else { text.chars().take(80).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_is_kept_and_given_back() {
        let folder = tempfile::tempdir().unwrap();
        let file = || Some(folder.path().join("serveur").join("keys.tsv"));
        let mut c = Choices::open(file());
        assert_eq!(c.get("+viser", 1), None);
        c.set("+viser", 1, Some(0x75)).unwrap();
        c.set("menu", 2, Some(0x102)).unwrap();
        let mut again = Choices::open(file());
        assert_eq!((again.get("+viser", 1), again.get("menu", 2), again.get("menu", 1)), (Some(0x75), Some(0x102), None));
        again.set("+viser", 1, None).unwrap();
        assert_eq!(Choices::open(file()).get("+viser", 1), None);
    }

    #[test]
    fn a_label_gives_no_order_to_the_game() {
        assert_eq!(clean("  Ouvrir ~r~le\n<b>coffre</b> ", "coffre"), "Ouvrir rle bcoffre/b");
        assert_eq!(clean(" ~ ", "+viser"), "viser");
    }
}
