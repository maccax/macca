//! Le journal des gestes : qui est entré, ce qu'il a lancé, les plantages. Une ligne JSON par geste, un fichier par mois (`data\logs\console-2026-12.jsonl`), gardé trente jours au moins.

use std::collections::VecDeque;
use std::io::Write;
use std::sync::Mutex;

use chrono::{Datelike, Local, NaiveDate};
use macca_resources::Visitor;
use serde_json::{Value, json};

use crate::journal::Journal;

/// Ce qu'une page neuve en reçoit ; et parmi eux, les mots de passe faux : un inconnu ne chasse pas du journal ce qu'ont fait les administrateurs.
const SHOWN: usize = 200;
const WRONG_SHOWN: usize = 20;
/// Un nom, une commande : ce qui se tape en une ligne.
const WORDS_MAX: usize = 400;

pub struct Deeds {
    /// Son dossier, et ce qu'il masque : une commande tapée dans une page porte parfois un secret.
    journal: Journal,
    /// L'heure du dernier écrit : deux gestes n'ont jamais la même, la page les distingue par elle.
    writing: Mutex<u64>,
}

fn name(day: NaiveDate) -> String {
    format!("console-{}.jsonl", day.format("%Y-%m"))
}

fn short(words: &str) -> String {
    words.chars().filter(|c| !c.is_control()).take(WORDS_MAX).collect()
}

fn wrong(deed: &Value) -> bool {
    deed["what"] == "wrong_password"
}

/// Ajoute un geste à ceux que les pages montrent, et n'en garde que les derniers.
pub fn keep(all: &mut VecDeque<Value>, deed: Value) {
    all.push_back(deed);
    let too_many = all.iter().filter(|d| wrong(d)).count() > WRONG_SHOWN;
    let first = if too_many { all.iter().position(wrong) } else { (all.len() > SHOWN).then_some(0) };
    if let Some(at) = first {
        all.remove(at);
    }
}

/// Son identifiant prouvé, sans ce qui l'entoure dans la liste de droits.
fn id(by: &Visitor) -> &str {
    let first = by.principals.first().map_or("", String::as_str);
    first.strip_prefix("identifier.").unwrap_or(first)
}

/// Comment l'appeler : le nom sous lequel le serveur le connaît, sinon son identifiant raccourci (« macca:7f3a9c21…e04b »), comme dans le lanceur.
pub fn called(by: &Visitor) -> String {
    let (name, id) = (short(by.name.trim()), id(by));
    if name.is_empty() && id.len() > 20 && id.is_ascii() { format!("{}…{}", &id[..14], &id[id.len() - 4..]) } else if name.is_empty() { id.to_owned() } else { name }
}

impl Deeds {
    pub fn new(journal: &Journal) -> Deeds {
        let deeds = Deeds { journal: journal.clone(), writing: Mutex::default() };
        deeds.purge(Local::now().date_naive());
        deeds
    }

    /// Le mois courant et les deux d'avant restent : début mars, février seul ne ferait pas trente jours. Un mois en avance aussi : l'horloge a reculé. Un nom à un signe près n'est pas à nous, c'est une copie de l'exploitant.
    fn purge(&self, today: NaiveDate) {
        let oldest = before(before(today)).with_day(1);
        for e in std::fs::read_dir(self.journal.folder()).into_iter().flatten().flatten() {
            let file = e.file_name().to_string_lossy().into_owned();
            let month = file.get(8..15).and_then(|m| NaiveDate::parse_from_str(&format!("{m}-01"), "%Y-%m-%d").ok()).filter(|m| file == name(*m));
            if month.is_some() && month < oldest {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }

    /// Les derniers, du plus ancien au plus récent. Une ligne abîmée se saute.
    pub fn last(&self) -> Vec<Value> {
        let today = Local::now().date_naive();
        let (mut all, mut strangers) = (VecDeque::new(), 0);
        for text in [today, before(today)].iter().filter_map(|day| std::fs::read_to_string(self.journal.folder().join(name(*day))).ok()) {
            for deed in text.lines().rev().filter_map(|l| serde_json::from_str::<Value>(l).ok()) {
                strangers += usize::from(wrong(&deed));
                if all.len() < SHOWN && !(wrong(&deed) && strangers > WRONG_SHOWN) {
                    all.push_front(deed);
                }
            }
        }
        all.into()
    }

    /// Écrit un geste et le rend, tel que les pages le montrent. Le nom de qui l'a fait, il se l'est donné ; son identifiant, lui, est prouvé. Sans personne : la machine du serveur.
    pub fn write(&self, by: Option<&Visitor>, what: &str, detail: &str, report: Option<&str>) -> Value {
        let mut last = self.writing.lock().unwrap_or_else(|e| e.into_inner());
        *last = super::room::now().max(*last + 1);
        let mut deed = json!({ "at": *last, "who": by.map_or_else(String::new, called), "what": what, "detail": short(&self.journal.hide(detail)) });
        if let Some(by) = by {
            deed["id"] = id(by).into();
        }
        if let Some(report) = report {
            deed["report"] = report.into();
        }
        let done = std::fs::OpenOptions::new().create(true).append(true).open(self.journal.folder().join(name(Local::now().date_naive()))).and_then(|mut f| f.write_all(format!("{deed}\n").as_bytes()));
        if let Err(e) = done {
            crate::journal::tell(&format!("console : {e}"));
        }
        deed
    }
}

fn before(day: NaiveDate) -> NaiveDate {
    day.with_day(1).and_then(|d| d.pred_opt()).unwrap_or(day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deeds_come_back_and_old_ones_leave() {
        let folder = tempfile::tempdir().unwrap();
        let journal = Journal::new(folder.path(), vec!["un-mot-secret".into()]).unwrap();
        std::fs::write(folder.path().join("console-2024-01.jsonl"), "{}\n").unwrap();
        std::fs::write(folder.path().join("server-2024-01-01.log"), "x").unwrap();
        let early_march = NaiveDate::from_ymd_opt(2027, 3, 1).unwrap();
        ["2026-12", "2027-01", "2027-02"].iter().for_each(|m| std::fs::write(folder.path().join(format!("console-{m}.jsonl")), "").unwrap());
        Deeds { journal: journal.clone(), writing: Mutex::default() }.purge(early_march);
        assert!(!folder.path().join("console-2026-12.jsonl").exists() && folder.path().join("console-2027-01.jsonl").exists(), "trente jours au moins");
        std::fs::write(folder.path().join("console-2024-01.jsonl"), "{}\n").unwrap();
        // Une copie de l'exploitant, et un mois qu'une horloge avancée a écrit.
        let others = ["console-export.jsonl", "console-2024-01-copie.jsonl", "console-2999-01.jsonl"].map(|n| folder.path().join(n));
        others.iter().for_each(|f| std::fs::write(f, "").unwrap());
        let deeds = Deeds::new(&journal);
        assert!(others.iter().all(|f| f.exists()));
        assert!(!folder.path().join("console-2024-01.jsonl").exists() && folder.path().join("server-2024-01-01.log").exists());
        deeds.write(Some(&Visitor { name: "Zoé\n".into(), principals: vec!["identifier.macca:0a".into()], address: None }), "command", "say un\nun-mot-secret", None);
        std::fs::OpenOptions::new().append(true).open(folder.path().join(name(Local::now().date_naive()))).unwrap().write_all(b"{abime\n").unwrap();
        deeds.write(None, "crash", "", Some("crash-2026-12-24_04-12-08.txt"));
        let all = Deeds::new(&journal).last();
        assert_eq!(all.len(), 2);
        assert!(all[0]["at"].as_u64() < all[1]["at"].as_u64(), "jamais la même heure");
        assert_eq!((all[0]["detail"].as_str(), all[1]["report"].as_str()), (Some("say un***"), Some("crash-2026-12-24_04-12-08.txt")), "une ligne reste une ligne, et un secret ne s'écrit pas");
        assert_eq!((all[0]["who"].as_str(), all[0]["id"].as_str(), all[1]["who"].as_str(), all[1].get("id")), (Some("Zoé"), Some("macca:0a"), Some(""), None));
        // Mille mots de passe faux ne cachent pas ce qu'ont fait les administrateurs.
        let mut shown = VecDeque::from(all.clone());
        for _ in 0..1_000 {
            keep(&mut shown, deeds.write(None, "wrong_password", "192.0.2.1", None));
        }
        assert_eq!((shown.len(), &shown[0], &shown[1]), (2 + WRONG_SHOWN, &all[0], &all[1]));
        assert_eq!(VecDeque::from(deeds.last()), shown, "les mêmes après un redémarrage");
        let nameless = Visitor { name: " ".into(), principals: vec!["identifier.macca:7f3a9c21d05e4b7886f1c3a90b2de04b".into()], address: None };
        assert_eq!(called(&nameless), "macca:7f3a9c21…e04b");
        assert_eq!(before(NaiveDate::from_ymd_opt(2027, 1, 3).unwrap()), NaiveDate::from_ymd_opt(2026, 12, 31).unwrap());
    }
}
