//! Le journal du serveur, suivi dans son fichier : la page montre ce qui est écrit, du premier réglage refusé à la dernière ligne avant un plantage. Les secrets y sont déjà masqués, et le serveur n'attend jamais la page.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDate, NaiveDateTime, TimeZone};

use super::room::{LINES, Line, now};
use crate::journal::{MAX_END, day_name};

/// Un script peut écrire tout un tableau en une ligne : la page en montre le début, le fichier garde tout.
const WORDS_MAX: usize = 2_000;
/// Plus long, ce qui est entre crochets n'est pas le nom d'une ressource.
const NAME_MAX: usize = 100;

pub struct Tail {
    folder: PathBuf,
    day: NaiveDate,
    /// Ce qui est déjà lu du fichier de ce jour.
    at: u64,
}

impl Tail {
    pub fn new(folder: &Path) -> Tail {
        Tail { folder: folder.to_path_buf(), day: Local::now().date_naive(), at: 0 }
    }

    /// Ce qui s'est écrit depuis la dernière fois ; la première, la fin du journal du jour.
    pub fn read(&mut self) -> Vec<Line> {
        self.read_on(Local::now().date_naive())
    }

    fn read_on(&mut self, today: NaiveDate) -> Vec<Line> {
        // Le fichier du jour existe : plus rien ne s'écrira dans celui d'hier.
        let over = today != self.day && self.folder.join(day_name(today)).exists();
        let mut text = self.grown();
        if over {
            (self.day, self.at) = (today, 0);
            text += &self.grown();
        }
        lines(&text)
    }

    /// La suite du fichier, en lignes entières : un morceau attend la fin de la sienne. Un journal inondé se lit par la fin.
    fn grown(&mut self) -> String {
        let Ok(mut file) = File::open(self.folder.join(day_name(self.day))) else { return String::new() };
        let size = file.metadata().map_or(0, |m| m.len());
        // Plus court qu'avant : quelqu'un l'a vidé.
        let at = if size < self.at { 0 } else { self.at };
        let from = at.max(size.saturating_sub(MAX_END));
        let mut bytes = Vec::new();
        if size == at || file.seek(SeekFrom::Start(from)).is_err() || file.take(MAX_END).read_to_end(&mut bytes).is_err() {
            return String::new();
        }
        let Some(end) = bytes.iter().rposition(|b| *b == b'\n') else { return String::new() };
        // Pris au milieu d'une ligne : elle est retirée.
        let start = if from > at { bytes.iter().position(|b| *b == b'\n').map_or(0, |p| p + 1) } else { 0 };
        self.at = from + end as u64 + 1;
        String::from_utf8_lossy(&bytes[start..=end]).into_owned()
    }
}

/// Les dernières lignes d'un morceau de journal. Ce qui n'a pas d'heure continue la ligne d'avant : un message peut en porter plusieurs.
fn lines(text: &str) -> Vec<Line> {
    let raw: Vec<&str> = text.lines().collect();
    let mut out: Vec<Line> = Vec::new();
    for l in &raw[raw.len().saturating_sub(LINES)..] {
        match parse(l) {
            Some(line) => out.push(line),
            None => match out.last_mut() {
                Some(before) => before.text += &format!("\n{l}"),
                None => out.push(Line { at: now(), level: "info", from: String::new(), text: (*l).to_owned() }),
            },
        }
    }
    for l in &mut out {
        if let Some((cut, _)) = l.text.char_indices().nth(WORDS_MAX) {
            l.text.truncate(cut);
            l.text.push('…');
        }
    }
    out
}

/// `2026-12-24 21:04:12  INFO [garage] prêt` : son heure, son niveau, sa ressource, le reste. Rien si elle n'a pas d'heure.
fn parse(text: &str) -> Option<Line> {
    let (time, rest) = text.split_at_checked(19)?;
    let time = NaiveDateTime::parse_from_str(time, "%Y-%m-%d %H:%M:%S").ok()?;
    let at = Local.from_local_datetime(&time).earliest().map_or_else(now, |t| t.timestamp_millis().unsigned_abs());
    let rest = rest.trim_start();
    let (word, words) = rest.split_once(' ').unwrap_or((rest, ""));
    let (level, words) = match word {
        "ERROR" => ("error", words),
        "WARN" => ("alert", words),
        "INFO" | "DEBUG" | "TRACE" => ("info", words),
        // Les lignes du surveillant n'ont pas de niveau.
        _ => ("info", rest),
    };
    let words = words.trim_start();
    let (from, words) = words.strip_prefix('[').and_then(|w| w.split_once("] ")).filter(|(name, _)| name.len() <= NAME_MAX && !name.contains(char::is_whitespace)).unwrap_or(("", words));
    // Une erreur de script est un avertissement pour le serveur, une erreur pour qui l'écrit.
    let level = if level == "alert" && !from.is_empty() && words.starts_with("error") { "error" } else { level };
    // Ici, tout est du serveur : `[garage/server]` se lit « garage ».
    let from = from.strip_suffix("/server").unwrap_or(from);
    Some(Line { at, level, from: from.to_owned(), text: words.to_owned() })
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    fn add(folder: &Path, day: NaiveDate, text: &str) {
        std::fs::OpenOptions::new().create(true).append(true).open(folder.join(day_name(day))).unwrap().write_all(text.as_bytes()).unwrap();
    }
    fn words(lines: &[Line]) -> Vec<&str> {
        lines.iter().map(|l| l.text.as_str()).collect()
    }

    #[test]
    fn a_line_tells_its_hour_its_level_and_its_resource() {
        let read = |text: &str| parse(text).map(|l| [l.level.to_owned(), l.from, l.text]);
        let is = |level: &str, from: &str, text: &str| Some([level.to_owned(), from.to_owned(), text.to_owned()]);
        assert_eq!(read("2026-12-24 21:04:12  INFO [garage] prêt : 12 places"), is("info", "garage", "prêt : 12 places"));
        assert_eq!(read("2026-12-24 21:04:12  WARN [garage/server] error in event garage:store: nil"), is("error", "garage", "error in event garage:store: nil"));
        assert_eq!(read("2026-12-24 21:04:12  WARN the server thread is late"), is("alert", "", "the server thread is late"));
        assert_eq!(read("2026-12-24 21:04:12 ERROR [deux mots] x"), is("error", "", "[deux mots] x"));
        let long = format!("[{}] x", "a".repeat(NAME_MAX + 1));
        assert_eq!(read(&format!("2026-12-24 21:04:12 ERROR {long}")), is("error", "", &long));
        assert_eq!(read("2026-12-24 21:04:12 Le serveur s'est arrêté seul"), is("info", "", "Le serveur s'est arrêté seul"), "le surveillant");
        assert!(["", "stack traceback:", "2026-12-24", "deux mille ans é é é é"].iter().all(|t| read(t).is_none()));
        assert_eq!(Local.timestamp_millis_opt(parse("2026-12-24 21:04:12 x").unwrap().at as i64).unwrap().format("%H:%M:%S").to_string(), "21:04:12");
    }

    #[test]
    fn the_file_is_followed_line_by_line_and_past_midnight() {
        let folder = tempfile::tempdir().unwrap();
        let (friday, saturday) = (NaiveDate::from_ymd_opt(2026, 12, 25).unwrap(), NaiveDate::from_ymd_opt(2026, 12, 26).unwrap());
        let mut tail = Tail { folder: folder.path().to_path_buf(), day: friday, at: 0 };
        assert!(tail.read_on(friday).is_empty(), "pas encore de journal");
        add(folder.path(), friday, "2026-12-25 23:59:58  INFO un\n2026-12-25 23:59:58  WARN [garage] error in x: nil\nstack traceback:\n\tsv.lua:3\n2026-12-25 23:59:59  INFO à moi");
        let read = tail.read_on(friday);
        assert_eq!(words(&read), ["un", "error in x: nil\nstack traceback:\n\tsv.lua:3"], "un morceau de ligne attend sa fin");
        assert!(tail.read_on(friday).is_empty());
        add(folder.path(), friday, "tié\n");
        assert!(tail.read_on(saturday).iter().map(|l| l.text.as_str()).eq(["à moitié"]), "minuit est passé, rien d'écrit encore");
        add(folder.path(), friday, "2026-12-25 23:59:59  INFO dernière\n");
        add(folder.path(), saturday, "2026-12-26 00:00:01  INFO première\n");
        assert_eq!(words(&tail.read_on(saturday)), ["dernière", "première"]);
        std::fs::write(folder.path().join(day_name(saturday)), "2026-12-26 00:00:02  INFO vidé\n").unwrap();
        assert_eq!(words(&tail.read_on(saturday)), ["vidé"]);
    }

    #[test]
    fn a_flood_is_read_by_its_end() {
        let folder = tempfile::tempdir().unwrap();
        let day = NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
        let mut tail = Tail { folder: folder.path().to_path_buf(), day, at: 0 };
        let many: String = (0..30_000).map(|i| format!("2026-12-25 12:00:00  INFO ligne {i:06} {}\n", "x".repeat(60))).collect();
        add(folder.path(), day, &many);
        let read = tail.read_on(day);
        assert!(read.len() == LINES && read[LINES - 1].text.starts_with("ligne 029999 ") && read.iter().all(|l| l.text.starts_with("ligne ")));
        add(folder.path(), day, &format!("2026-12-25 12:00:01  INFO {}\n", "é".repeat(9_000)));
        let read = tail.read_on(day);
        assert_eq!((read.len(), read[0].text.chars().count()), (1, WORDS_MAX + 1), "le début, et qu'il en manque");
    }
}
