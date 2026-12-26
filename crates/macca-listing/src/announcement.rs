//! L'annonce : ce qu'un serveur dit de lui à l'annuaire, signé par sa clé, et ce que l'annuaire lui répond.
use serde::{Deserialize, Serialize};

use crate::{Address, Code, DEED_MAX, FORMAT, SUCCESSION_MAX};

/// Les types de jeu qu'un serveur peut déclarer ; le lanceur a leur nom et leur icône.
pub const GAME_TYPES: [&str; 7] = ["roleplay", "race", "freeroam", "combat", "survival", "creative", "minigames"];

const NAME_MAX: usize = 64;
const DESCRIPTION_MAX: usize = 160;
const TAGS_MAX: usize = 10;
const TAG_MAX: usize = 24;
const VERSION_MAX: usize = 32;
const SLOTS_MAX: u32 = 10_000;

/// Un champ absent prend sa valeur par défaut, un champ inconnu est ignoré : un serveur et un annuaire d'âges différents se comprennent.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Announcement {
    pub format: u32,
    /// L'annuaire à qui elle est faite, comme le serveur le nomme : copiée, elle ne sert pas ailleurs.
    pub directory: String,
    /// L'heure du serveur, en secondes UTC ; chaque annonce est plus récente que la précédente.
    pub time: u64,
    /// Tiré à chaque démarrage. Deux valeurs vivantes pour une même clé : deux serveurs la portent.
    pub instance: String,
    /// `false` : le serveur s'arrête, il sort aussitôt de la liste.
    pub open: bool,
    pub port: u16,
    /// `server_publicAddress` : l'adresse à montrer, au lieu de celle d'où vient l'annonce.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// `false` : pas dans la liste, seulement par son code.
    pub listed: bool,
    pub name: String,
    pub description: String,
    /// Langue et pays (`fr-FR`), ou langue seule.
    pub locale: String,
    pub game_type: String,
    pub tags: Vec<String>,
    pub players: u32,
    pub slots: u32,
    pub version: String,
    /// La version du jeu sur laquelle il joue.
    pub game: String,
    pub resources: u32,
    pub download_bytes: u64,
    /// Les actes de sa clé, signés par sa clé de secours : une clé remplacée garde ses codes.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub succession: Vec<String>,
    /// Réservé : la licence de ce serveur, signée par la plateforme.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
}

impl Announcement {
    /// Les textes tels que la liste les montre : une ligne, à leur longueur, sans caractère invisible ni code de couleur (`^1`). Une langue ou un type de
    /// jeu inconnus disparaissent. Le serveur s'en sert avant d'annoncer, l'annuaire en recevant.
    pub fn tidy(mut self) -> Announcement {
        self.name = line(&self.name, NAME_MAX);
        self.description = line(&self.description, DESCRIPTION_MAX);
        self.version = line(&self.version, VERSION_MAX);
        self.game = line(&self.game, VERSION_MAX);
        self.slots = self.slots.min(SLOTS_MAX);
        self.players = self.players.min(self.slots);
        self.locale = locale(&self.locale);
        if !GAME_TYPES.contains(&self.game_type.as_str()) {
            self.game_type.clear();
        }
        let mut tags: Vec<String> = Vec::new();
        for tag in self.tags.iter().map(|t| line(t, TAG_MAX).to_lowercase()).filter(|t| !t.is_empty()) {
            if tags.len() < TAGS_MAX && !tags.contains(&tag) {
                tags.push(tag);
            }
        }
        self.tags = tags;
        self.succession.truncate(SUCCESSION_MAX);
        if self.succession.iter().any(|d| d.len() > DEED_MAX) {
            self.succession.clear();
        }
        self
    }

    /// Ce programme sait-il la lire ?
    pub fn is_known(&self) -> bool {
        self.format == FORMAT
    }

    /// L'adresse déclarée, vérifiée ; `None` : celle d'où vient l'annonce.
    pub fn public_address(&self) -> Option<Result<Address, Refusal>> {
        self.address.as_deref().filter(|a| !a.trim().is_empty()).map(|a| Address::parse(a).map_err(|_| Refusal::Address))
    }
}

/// Une ligne de `max` caractères au plus, sans rien d'invisible ni de quoi déborder : ce qu'un serveur dit se montre toujours ainsi.
pub fn line(text: &str, max: usize) -> String {
    let mut out = String::new();
    let (mut count, mut marks) = (0, 0);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        // `^1` : un code de couleur.
        if c == '^' && chars.peek().is_some_and(char::is_ascii_digit) {
            chars.next();
            continue;
        }
        let c = if c.is_whitespace() || c.is_control() { ' ' } else { c };
        // Invisibles, ou qui retournent le sens de lecture. Les deux jointures (200C, 200D) servent au persan et aux émojis.
        if matches!(c, '\u{200b}' | '\u{200e}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}') || c == ' ' && (out.is_empty() || out.ends_with(' ')) {
            continue;
        }
        // Deux signes empilés sur une lettre au plus : au-delà, ils débordent sur les lignes voisines.
        marks = if is_mark(c) { marks + 1 } else { 0 };
        if marks > 2 {
            continue;
        }
        if count == max {
            break;
        }
        out.push(c);
        count += 1;
    }
    out.truncate(out.trim_end().len());
    out
}

fn is_mark(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' | '\u{483}'..='\u{489}' | '\u{1ab0}'..='\u{1aff}' | '\u{1dc0}'..='\u{1dff}' | '\u{20d0}'..='\u{20ff}' | '\u{fe20}'..='\u{fe2f}')
}

/// `fr-FR`, `fr_fr` et `fr` ; vide : illisible.
fn locale(text: &str) -> String {
    let mut parts = text.trim().split(['-', '_']);
    let letters = |t: &str, sizes: std::ops::RangeInclusive<usize>| sizes.contains(&t.len()) && t.bytes().all(|b| b.is_ascii_alphabetic());
    match (parts.next().filter(|l| letters(l, 2..=3)), parts.next_back().filter(|c| letters(c, 2..=2))) {
        (Some(language), Some(country)) => format!("{}-{}", language.to_lowercase(), country.to_uppercase()),
        (Some(language), None) => language.to_lowercase(),
        _ => String::new(),
    }
}

/// Où en est un serveur chez l'annuaire.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum State {
    /// L'annuaire essaie de s'y connecter.
    Checking,
    /// Dans la liste.
    Listed,
    /// Joignable, et seulement par son code : il n'a pas demandé la liste.
    Unlisted,
    /// Personne n'a répondu avec sa clé, à cette adresse.
    Unreachable,
    /// Sorti, à sa demande.
    Closed,
    Refused,
    /// Un état d'un annuaire plus récent.
    #[default]
    #[serde(other)]
    Unknown,
}

/// Pourquoi une annonce est refusée.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Refusal {
    /// Illisible, mal signée, ou d'un format que l'annuaire ne connaît pas.
    Announcement,
    /// Faite pour un autre annuaire.
    Directory,
    /// L'heure du serveur est fausse, ou cette annonce a déjà servi.
    Clock,
    /// Une adresse illisible, ou d'un réseau privé.
    Address,
    /// Cette clé sert déjà à un autre serveur, qui tourne en ce moment.
    Twin,
    /// Trop d'annonces d'une même adresse.
    Often,
    /// Retiré par un modérateur.
    Moderated,
    /// Sa clé a été remplacée : ce n'est plus celle d'aucun serveur.
    Replaced,
    #[default]
    #[serde(other)]
    Unknown,
}

/// La réponse de l'annuaire à une annonce.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Reply {
    pub state: State,
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "crate::code::lenient")]
    pub code: Option<Code>,
    /// L'adresse que l'annuaire essaie : celle que verront les joueurs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refusal: Option<Refusal>,
    /// Ce qu'un modérateur a écrit pour l'exploitant.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Quand annoncer de nouveau, en secondes.
    pub again: u32,
    /// L'heure de l'annuaire, en secondes UTC.
    pub time: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_are_tidied() {
        let a = Announcement {
            name: "  ^1Sunset^7 \n Role\u{200b}play \u{202e}FR  ".into(),
            description: "é".repeat(400),
            locale: "FR_fr".into(),
            game_type: "tetris".into(),
            tags: ["Voix", "voix", " ", "a\tb"].map(String::from).into(),
            players: 900,
            slots: 64,
            ..Announcement::default()
        }
        .tidy();
        assert_eq!((a.name.as_str(), a.description.chars().count()), ("Sunset Roleplay FR", 160));
        assert_eq!((a.locale.as_str(), a.game_type.as_str(), a.tags.as_slice()), ("fr-FR", "", ["voix".to_owned(), "a b".to_owned()].as_slice()));
        assert_eq!((a.players, a.slots), (64, 64));
        assert_eq!(a.clone().tidy(), a, "rien ne change la seconde fois");
        let many = Announcement { tags: (0..30).map(|n| format!("tag {n}")).collect(), ..Announcement::default() };
        assert_eq!(many.tidy().tags.len(), TAGS_MAX);
    }

    #[test]
    fn languages_and_stacked_marks() {
        for (given, kept) in [("fr", "fr"), ("pt-br", "pt-BR"), ("zh-Hans-CN", "zh-CN"), ("français", ""), ("", ""), ("en-USA", "en"), ("e", "")] {
            assert_eq!(locale(given), kept, "{given}");
        }
        assert_eq!(line("Vie\u{302}\u{301}t", 9), "Vie\u{302}\u{301}t");
        assert_eq!(line(&format!("Z{}algo", "\u{301}".repeat(40)), 9), "Z\u{301}\u{301}algo");
        assert_eq!(line("👨‍👩‍👧 می‌خواهم", 20), "👨‍👩‍👧 می‌خواهم");
    }

    /// Un champ d'une version plus récente ne gêne pas, un champ absent non plus.
    #[test]
    fn older_and_newer_programs_understand_each_other() {
        let a: Announcement = serde_json::from_str(r#"{"format":1,"name":"Sunset","gameType":"race","weather":"rain"}"#).unwrap();
        assert_eq!((a.name.as_str(), a.game_type.as_str(), a.open, a.address.clone()), ("Sunset", "race", false, None));
        let r: Reply = serde_json::from_str(r#"{"state":"sleeping","refusal":"tooPretty","again":30}"#).unwrap();
        assert_eq!((r.state, r.refusal, r.again), (State::Unknown, Some(Refusal::Unknown), 30));
        let r = Reply { state: State::Listed, code: Code::parse("k7m2xq"), again: 180, time: 5, ..Reply::default() };
        assert_eq!(serde_json::to_string(&r).unwrap(), r#"{"state":"listed","code":"k7m2xq","again":180,"time":5}"#);
    }

    #[test]
    fn a_declared_address_is_checked() {
        let with = |a: &str| Announcement { address: Some(a.into()), ..Announcement::default() }.public_address().map(|r| r.map(|a| a.to_string()));
        assert_eq!(with("play.exemple.fr"), Some(Ok("play.exemple.fr:30121".into())));
        assert_eq!((with(" "), with("exemple.fr:0")), (None, Some(Err(Refusal::Address))));
        assert_eq!(Announcement::default().public_address(), None);
    }
}
