//! Les bannissements du serveur : décidés par un admin ou un script, jamais
//! automatiques. Un ban vise des identifiants vérifiés (`macca:…`, `ip:…`), avec une raison, un auteur, une date et une
//! fin (ou aucune). Gardés dans `bans.json`, réécrit entier (à côté puis renommé) ; un fichier illisible est mis de côté,
//! jamais écrasé.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::json::{Options, decode, encode};
use crate::value::ScriptValue;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ban {
    pub number: u64,
    pub identifiers: Vec<String>,
    /// Le nom du joueur au moment du ban (pour la liste).
    pub name: String,
    pub reason: String,
    /// Qui a banni : `console`, ou le nom et le numéro d'un admin, ou une ressource.
    pub author: String,
    /// En secondes depuis 1970 (UTC).
    pub created: u64,
    /// La fin, en secondes depuis 1970 ; 0 : sans fin.
    pub expires: u64,
}

impl Ban {
    pub fn active(&self, now: u64) -> bool {
        self.expires == 0 || now < self.expires
    }

    /// Ce que lit le joueur banni (en anglais, comme les autres raisons du réseau).
    pub fn message(&self) -> String {
        let until =
            if self.expires == 0 { "permanently".to_owned() } else { format!("until {} UTC", date(self.expires)) };
        let reason = if self.reason.is_empty() { "no reason given" } else { &self.reason };
        format!("banned from this server {until}: {reason} (ban #{})", self.number)
    }

    /// Une ligne de la liste `bans`.
    pub fn line(&self) -> String {
        let until =
            if self.expires == 0 { "permanent".to_owned() } else { format!("until {} UTC", date(self.expires)) };
        // Un ban posé sur un identifiant (joueur absent) n'a pas de nom.
        let name = if self.name.is_empty() { String::new() } else { format!("{} ", self.name) };
        format!(
            "#{} {name}[{}] {until}, by {} on {} UTC: {}",
            self.number,
            self.identifiers.join(", "),
            self.author,
            date(self.created),
            if self.reason.is_empty() { "-" } else { &self.reason }
        )
    }
}

/// La liste des bans d'un serveur.
#[derive(Debug, Default)]
pub struct Bans {
    /// `None` : en mémoire seulement (les essais, le mode solo).
    path: Option<PathBuf>,
    list: Vec<Ban>,
}

impl Bans {
    /// Lit la liste ; un fichier illisible est mis de côté (le texte rendu le dit) et la liste part vide.
    pub fn open(path: Option<PathBuf>) -> (Bans, Option<String>) {
        let Some(p) = path.clone() else { return (Bans::default(), None) };
        // Tenue un instant par un antivirus, elle partirait vide, et les bannis entreraient jusqu'au redémarrage suivant.
        let bytes = match crate::whole::read_patiently(&p) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Bans { path, list: Vec::new() }, None),
            Err(e) => {
                return (
                    Bans { path: None, list: Vec::new() },
                    Some(format!("{}: {e} (bans kept in memory only)", p.display())),
                );
            }
        };
        match read(&bytes) {
            Ok(list) => (Bans { path, list }, None),
            Err(e) => {
                let aside = p.with_extension(format!("json.unreadable-{}", now()));
                let note = match std::fs::rename(&p, &aside) {
                    Ok(()) => format!("{}: unreadable ({e}), kept aside as {}", p.display(), aside.display()),
                    // Sans pouvoir le mettre de côté, on ne l'écrase pas : la liste reste en mémoire.
                    Err(r) => {
                        return (Bans::default(), Some(format!("{}: unreadable ({e}), not moved ({r})", p.display())));
                    }
                };
                (Bans { path, list: Vec::new() }, Some(note))
            }
        }
    }

    /// Le premier ban en cours qui vise l'un de ces identifiants.
    pub fn find(&self, identifiers: &[String], now: u64) -> Option<&Ban> {
        self.list.iter().find(|b| b.active(now) && b.identifiers.iter().any(|i| identifiers.contains(i)))
    }

    /// Les bans en cours, du plus ancien au plus récent.
    pub fn active(&self, now: u64) -> Vec<&Ban> {
        self.list.iter().filter(|b| b.active(now)).collect()
    }

    /// Les adresses IP des bans actifs (`ip:…`), leur fin et leur message : refusées dès la poignée de main.
    pub fn addresses(&self, now: u64) -> Vec<(std::net::IpAddr, u64, String)> {
        let mut out = Vec::new();
        for b in self.list.iter().filter(|b| b.active(now)) {
            for ip in b.identifiers.iter().filter_map(|i| i.strip_prefix("ip:")?.parse().ok()) {
                out.push((ip, b.expires, b.message()));
            }
        }
        out
    }

    /// Ajoute un ban ; `duration` en secondes, `None` sans fin. Écrit la liste (une erreur d'écriture est rendue, le
    /// ban reste en mémoire).
    pub fn add(
        &mut self,
        identifiers: Vec<String>,
        name: &str,
        reason: &str,
        author: &str,
        now: u64,
        duration: Option<u64>,
    ) -> (Ban, Result<(), String>) {
        let number = self.list.iter().map(|b| b.number).max().unwrap_or(0) + 1;
        let expires = duration.map_or(0, |d| now.saturating_add(d.max(1)));
        let ban = Ban {
            number,
            identifiers,
            name: name.to_owned(),
            reason: reason.to_owned(),
            author: author.to_owned(),
            created: now,
            expires,
        };
        self.list.push(ban.clone());
        (ban, self.save())
    }

    /// Lève les bans visés par `target` : `#3` ou `3` (le numéro), sinon un identifiant. Rend ceux levés.
    pub fn remove(&mut self, target: &str) -> (Vec<Ban>, Result<(), String>) {
        let number = target.strip_prefix('#').unwrap_or(target).parse::<u64>().ok();
        let (lifted, kept): (Vec<Ban>, Vec<Ban>) = std::mem::take(&mut self.list)
            .into_iter()
            .partition(|b| Some(b.number) == number || b.identifiers.iter().any(|i| i == target));
        self.list = kept;
        let written = if lifted.is_empty() { Ok(()) } else { self.save() };
        (lifted, written)
    }

    fn save(&self) -> Result<(), String> {
        let Some(path) = &self.path else { return Ok(()) };
        let list = ScriptValue::List(self.list.iter().map(value).collect());
        let text = encode(&list, Options { indented: true, sorted_keys: false })?;
        crate::whole::write(path, text.as_bytes()).map_err(|e| format!("{}: {e}", path.display()))
    }
}

fn value(b: &Ban) -> ScriptValue {
    let text = |s: &str| ScriptValue::Text(s.as_bytes().to_vec());
    let integer = |n: u64| ScriptValue::Integer(i64::try_from(n).unwrap_or(i64::MAX));
    ScriptValue::Table(vec![
        (text("number"), integer(b.number)),
        (text("identifiers"), ScriptValue::List(b.identifiers.iter().map(|i| text(i)).collect())),
        (text("name"), text(&b.name)),
        (text("reason"), text(&b.reason)),
        (text("author"), text(&b.author)),
        (text("created"), integer(b.created)),
        (text("expires"), integer(b.expires)),
    ])
}

fn read(bytes: &[u8]) -> Result<Vec<Ban>, String> {
    let ScriptValue::List(items) = decode(bytes)? else {
        // Une liste vide s'écrit `[]`, lue comme une table vide.
        return match decode(bytes)? {
            ScriptValue::Table(t) if t.is_empty() => Ok(Vec::new()),
            _ => Err("a list of bans is expected".to_owned()),
        };
    };
    items.iter().enumerate().map(|(n, item)| ban(item).ok_or_else(|| format!("ban {} unreadable", n + 1))).collect()
}

fn ban(item: &ScriptValue) -> Option<Ban> {
    let ScriptValue::Table(fields) = item else { return None };
    let field = |name: &str| fields.iter().find(|(k, _)| matches!(k, ScriptValue::Text(t) if t == name.as_bytes()));
    let text = |name: &str| match field(name) {
        Some((_, ScriptValue::Text(t))) => String::from_utf8(t.clone()).ok(),
        _ => None,
    };
    let integer = |name: &str| match field(name) {
        Some((_, ScriptValue::Integer(n))) => u64::try_from(*n).ok(),
        _ => None,
    };
    let identifiers = match field("identifiers") {
        Some((_, ScriptValue::List(l))) => l
            .iter()
            .map(|i| match i {
                ScriptValue::Text(t) => String::from_utf8(t.clone()).ok(),
                _ => None,
            })
            .collect::<Option<Vec<String>>>()?,
        _ => return None,
    };
    Some(Ban {
        number: integer("number")?,
        identifiers,
        name: text("name")?,
        reason: text("reason")?,
        author: text("author")?,
        created: integer("created")?,
        expires: integer("expires")?,
    })
}

/// La liste telle que le serveur l'a écrite, pour qui la regarde seulement : vide s'il n'y en a pas. Une liste qui ne se lit pas est une erreur, et le fichier reste où il est.
pub fn on_disk(path: &std::path::Path) -> Result<Vec<Ban>, String> {
    match std::fs::read(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        bytes => bytes.map_err(|e| e.to_string()).and_then(|b| read(&b)),
    }
}

/// Maintenant, en secondes depuis 1970 (UTC).
pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// `30m`, `12h`, `7d`, `2w`, ou `perm` : la durée en secondes, `Some(None)` sans fin ; `None` si illisible.
pub fn duration(text: &str) -> Option<Option<u64>> {
    let t = text.trim().to_lowercase();
    if matches!(t.as_str(), "perm" | "permanent" | "forever") {
        return Some(None);
    }
    let unit = match t.chars().last()? {
        'm' => 60,
        'h' => 3_600,
        'd' => 86_400,
        'w' => 604_800,
        _ => return None,
    };
    let count: u64 = t[..t.len() - 1].parse().ok().filter(|&n| n > 0)?;
    Some(Some(count.checked_mul(unit)?))
}

/// Une date lisible en UTC : `2026-12-11 06:40`.
pub fn date(unix: u64) -> String {
    let days = (unix / 86_400) as i64;
    let (hour, minute) = ((unix % 86_400) / 3_600, (unix % 3_600) / 60);
    // Du nombre de jours au calendrier (algorithme « civil from days » de Howard Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_796_971_200; // 2026-12-11 06:40 UTC

    #[test]
    fn durations_read_like_an_admin_types_them() {
        assert_eq!(duration("30m"), Some(Some(1_800)));
        assert_eq!(duration("12h"), Some(Some(43_200)));
        assert_eq!(duration("7d"), Some(Some(604_800)));
        assert_eq!(duration("2W"), Some(Some(1_209_600)));
        assert_eq!(duration("perm"), Some(None));
        for wrong in ["", "d", "0d", "-3d", "3x", "1.5h", "99999999999999999999w"] {
            assert_eq!(duration(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn dates_are_in_utc() {
        assert_eq!(date(0), "1970-01-01 00:00");
        assert_eq!(date(951_782_400), "2000-02-29 00:00");
        assert_eq!(date(NOW), "2026-12-11 06:40");
    }

    #[test]
    fn a_ban_matches_any_of_its_identifiers_until_it_ends() {
        let mut b = Bans::default();
        let (ban, written) = b.add(vec!["macca:aa".into()], "Joueur", "triche", "console", NOW, Some(3_600));
        assert!(written.is_ok());
        assert_eq!(ban.number, 1);
        let player = ["ip:1.2.3.4".to_owned(), "macca:aa".to_owned()];
        assert_eq!(b.find(&player, NOW).map(|x| x.number), Some(1));
        assert!(b.find(&["ip:1.2.3.4".to_owned()], NOW).is_none());
        assert!(b.find(&player, NOW + 3_600).is_none(), "fini à l'heure dite");
        assert!(ban.message().contains("until 2026-12-11 07:40 UTC: triche (ban #1)"), "{}", ban.message());
        let (forever, _) = b.add(vec!["ip:5.6.7.8".into()], "Autre", "", "console", NOW, None);
        assert_eq!(forever.number, 2);
        assert!(forever.message().starts_with("banned from this server permanently: no reason given"));
        assert_eq!(
            ban.line(),
            "#1 Joueur [macca:aa] until 2026-12-11 07:40 UTC, by console on 2026-12-11 06:40 UTC: triche"
        );
        assert_eq!(forever.line(), "#2 Autre [ip:5.6.7.8] permanent, by console on 2026-12-11 06:40 UTC: -");
        assert_eq!(b.active(NOW + 10_000).len(), 1);
    }

    /// La mesure : `cargo test --release -p macca-resources --lib measure_arrival_against_many_bans -- --ignored
    /// --nocapture`.
    #[test]
    #[ignore]
    fn measure_arrival_against_many_bans() {
        let mut b = Bans::default();
        for n in 0..10_000 {
            b.add(vec![format!("macca:{n:032x}")], "J", "", "console", NOW, None).1.unwrap();
        }
        let player = ["ip:1.2.3.4".to_owned(), "macca:ffffffffffffffffffffffffffffffff".to_owned()];
        let start = std::time::Instant::now();
        for _ in 0..1_000 {
            assert!(b.find(&player, NOW).is_none());
        }
        println!("une arrivée contre 10 000 bans : {:.1} µs", start.elapsed().as_secs_f64() * 1e3);
    }

    #[test]
    fn unban_by_number_or_identifier() {
        let mut b = Bans::default();
        b.add(vec!["macca:aa".into()], "A", "", "console", NOW, None).1.unwrap();
        b.add(vec!["macca:bb".into()], "B", "", "console", NOW, None).1.unwrap();
        assert_eq!(b.remove("#1").0.len(), 1);
        assert_eq!(b.remove("macca:bb").0.len(), 1);
        assert!(b.remove("3").0.is_empty());
        assert!(b.active(NOW).is_empty());
    }

    #[test]
    fn the_list_survives_a_restart() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("bans.json");
        let (mut b, note) = Bans::open(Some(path.clone()));
        assert!(note.is_none());
        b.add(vec!["macca:aa".into(), "ip:1.2.3.4".into()], "Joueur « é »", "raison", "Admin (2)", NOW, None)
            .1
            .unwrap();
        let (again, note) = Bans::open(Some(path.clone()));
        assert!(note.is_none());
        assert_eq!(again.active(NOW), b.active(NOW));
        // Tout levé : le fichier garde une liste vide, relue telle quelle.
        let (mut b, _) = Bans::open(Some(path.clone()));
        b.remove("#1").1.unwrap();
        assert!(Bans::open(Some(path)).0.active(NOW).is_empty());
    }

    #[test]
    fn an_unreadable_file_is_kept_aside_never_overwritten() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("bans.json");
        std::fs::write(&path, b"{ not json").unwrap();
        let (b, note) = Bans::open(Some(path.clone()));
        assert!(b.active(NOW).is_empty());
        assert!(note.unwrap().contains("kept aside"));
        let aside: Vec<_> = std::fs::read_dir(folder.path()).unwrap().filter_map(Result::ok).collect();
        assert_eq!(aside.len(), 1);
        assert_eq!(std::fs::read(aside[0].path()).unwrap(), b"{ not json");
    }
}
