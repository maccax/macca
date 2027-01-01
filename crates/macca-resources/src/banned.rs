//! Un ban, dans les mots du serveur : en anglais, toujours les mêmes. Le lanceur prend ce fichier tel quel (`launcher/src/main.rs`) pour le redire au joueur dans sa langue ; il ne dépend
//! donc de rien. Des serveurs en service parlent déjà ainsi : n'y rien changer.
use std::fmt;

const BANNED: &str = "banned from this server ";
const FOREVER: &str = "permanently: ";
const UNTIL: &str = "until ";
const ZONE: &str = " UTC: ";
const SILENT: &str = "no reason given";
const NUMBER: &str = " (ban #";

/// Un ban, tel que le joueur l'apprend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Banned<'a> {
    /// « 2026-12-11 07:40 », en temps universel ; `None` : sans fin.
    pub until: Option<&'a str>,
    /// Ce qu'a écrit l'admin ; vide : rien.
    pub reason: &'a str,
    /// `None` : le message est arrivé coupé.
    pub number: Option<u64>,
}

impl<'a> Banned<'a> {
    /// Ce ban, si ces mots en disent un.
    pub fn read(said: &'a str) -> Option<Self> {
        let rest = said.strip_prefix(BANNED)?;
        let (until, rest) = match rest.strip_prefix(FOREVER) {
            Some(rest) => (None, rest),
            None => rest.strip_prefix(UNTIL)?.split_once(ZONE).map(|(date, rest)| (Some(date), rest))?,
        };
        // Coupé en chemin, le message a perdu son numéro, ou la fin de son numéro.
        let (reason, number) = match rest.rsplit_once(NUMBER) {
            Some((reason, n)) if n.trim_end_matches(')').bytes().all(|b| b.is_ascii_digit()) => (reason, n.strip_suffix(')').and_then(|n| n.parse().ok())),
            _ => (rest, None),
        };
        Some(Banned { until, reason: if reason == SILENT { "" } else { reason }, number })
    }
}

impl fmt::Display for Banned<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(BANNED)?;
        match self.until {
            Some(date) => write!(f, "{UNTIL}{date}{ZONE}")?,
            None => f.write_str(FOREVER)?,
        }
        f.write_str(if self.reason.is_empty() { SILENT } else { self.reason })?;
        self.number.map_or(Ok(()), |n| write!(f, "{NUMBER}{n})"))
    }
}
