//! Les redémarrages prévus : des heures du jour, celles de cette machine, réglées dans la page et gardées dans `data\console.json` (jamais dans les `.cfg` de l'exploitant). Les joueurs présents sont prévenus 15, 5 et 1 minutes avant.

use std::path::PathBuf;

use chrono::{Duration, Local, LocalResult, NaiveDateTime, NaiveTime, TimeZone};
use serde_json::{Value, json};

/// Les minutes d'avance, que le joueur lit dans sa langue (`apps/macca-nui/page/notice-texts.js`).
const WARNINGS: [u32; 3] = [15, 5, 1];
const MINUTE: i64 = 60_000;
/// Une par heure : au-delà, ce n'est plus un redémarrage prévu.
const HOURS_MAX: usize = 24;
/// Passée depuis plus longtemps, l'heure est manquée : la machine dormait, ou le programme était arrêté. On attend la suivante.
const MISSED: i64 = MINUTE;

/// Ce qu'il est temps de faire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Due {
    Warn(u32),
    Restart,
}

pub struct Schedule {
    path: PathBuf,
    hours: Vec<NaiveTime>,
    /// Le prochain ; celui qu'on a dit de sauter ; et l'avance déjà annoncée du prochain.
    next: Option<i64>,
    skipped: Option<i64>,
    warned: u32,
}

/// « 06:00 », et rien d'autre.
fn hour(text: &str) -> Option<NaiveTime> {
    (text.len() == 5).then(|| NaiveTime::parse_from_str(text, "%H:%M").ok()).flatten()
}

fn hours(all: Option<&Value>) -> Option<Vec<NaiveTime>> {
    let mut all: Vec<NaiveTime> = all?.as_array()?.iter().map(|h| hour(h.as_str()?)).collect::<Option<_>>()?;
    all.sort_unstable();
    all.dedup();
    (all.len() <= HOURS_MAX).then_some(all)
}

fn here(time: NaiveDateTime) -> LocalResult<i64> {
    Local.from_local_datetime(&time).map(|t| t.timestamp_millis())
}

/// Le premier de ces moments après `after`, cherché à partir de ce jour-là, `from`. `at` : une heure de la machine, en millisecondes depuis 1970. Au passage à l'heure d'hiver, 02:30 existe deux fois : une seule compte, la première. À l'heure d'été, elle n'existe pas :
/// c'est la première heure qui existe ensuite.
fn next(hours: &[NaiveTime], from: NaiveDateTime, after: i64, at: impl Fn(NaiveDateTime) -> LocalResult<i64>) -> Option<i64> {
    let real = |time: NaiveDateTime| (0..=180).find_map(|minute| at(time + Duration::minutes(minute)).earliest());
    (0..=2).flat_map(|day| hours.iter().map(move |h| (from.date() + Duration::days(day)).and_time(*h))).filter_map(real).filter(|t| *t > after).min()
}

impl Schedule {
    /// Illisible, il n'y a pas de redémarrage prévu : la page le montre, et l'exploitant le remet.
    pub fn open(path: PathBuf) -> Schedule {
        let kept: Value = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let mut schedule = Schedule { path, hours: hours(kept.get("restarts")).unwrap_or_default(), next: None, skipped: kept.get("skipped").and_then(Value::as_i64), warned: u32::MAX };
        schedule.look(Local::now().timestamp_millis());
        schedule
    }

    /// Le prochain, après celui qu'on saute.
    fn look(&mut self, now: i64) {
        let after = self.skipped.map_or(now, |s| s.max(now));
        // Depuis le jour de celui qu'on saute : en sauter trois de suite en trouve un quatrième.
        let from = Local.timestamp_millis_opt(after).earliest().map_or_else(|| Local::now().naive_local(), |t| t.naive_local());
        let found = next(&self.hours, from, after, here);
        // Le même qu'avant : ce qui en est déjà dit aux joueurs ne se redit pas.
        if found != self.next {
            (self.next, self.warned) = (found, u32::MAX);
        }
    }

    fn save(&self) -> std::io::Result<()> {
        let hours: Vec<String> = self.hours.iter().map(|h| h.format("%H:%M").to_string()).collect();
        macca_resources::whole::write(&self.path, json!({ "restarts": hours, "skipped": self.skipped }).to_string().as_bytes())
    }

    /// Ce que la page montre : les heures, celles de cette machine, son décalage en minutes (la page est peut-être ouverte dans un autre pays), et le prochain.
    pub fn shown(&self) -> Value {
        let mut all = json!({ "hours": self.hours.iter().map(|h| h.format("%H:%M").to_string()).collect::<Vec<_>>(), "offset": Local::now().offset().local_minus_utc() / 60 });
        if let Some(next) = self.next {
            all["next"] = next.into();
        }
        all
    }

    /// Gardé sur le disque, ou rien n'a changé : la page ne montre jamais des heures qu'un redémarrage du programme oublierait.
    fn keep(&mut self, hours: Vec<NaiveTime>, skipped: Option<i64>) -> bool {
        let before = (std::mem::replace(&mut self.hours, hours), std::mem::replace(&mut self.skipped, skipped));
        if let Err(e) = self.save() {
            crate::journal::tell(&format!("console : {} : {e}", self.path.display()));
            (self.hours, self.skipped) = before;
            return false;
        }
        self.look(Local::now().timestamp_millis());
        true
    }

    /// Ces heures se lisent-elles ?
    pub fn reads(all: &Value) -> bool {
        hours(Some(all)).is_some()
    }

    /// D'autres heures ; faux si elles ne se lisent pas, ou ne se gardent pas. Ce qu'on avait dit de sauter ne vaut plus.
    pub fn change(&mut self, all: &Value) -> bool {
        hours(Some(all)).is_some_and(|hours| self.keep(hours, None))
    }

    /// Saute le prochain, une fois ; faux s'il n'y en a pas. `seen` : celui que montrait la page. Deux pages qui sautent le même n'en sautent qu'un.
    pub fn skip(&mut self, seen: Option<i64>) -> bool {
        match self.next {
            Some(next) if seen.is_none_or(|s| s == next) => self.keep(self.hours.clone(), Some(next)),
            Some(_) => true,
            None => false,
        }
    }

    /// À chaque seconde. Vrai avec lui : la page doit montrer le suivant.
    pub fn beat(&mut self, now: i64) -> (Option<Due>, bool) {
        let Some(next) = self.next else { return (None, false) };
        let left = next - now;
        if left <= 0 {
            self.look(now);
            return ((left > -MISSED).then_some(Due::Restart), true);
        }
        // La plus courte avance atteinte, une fois. Réveillée à trois minutes de l'heure, la machine dit « 5 » : c'est encore vrai à peu près, et mieux que rien.
        let reached = WARNINGS.into_iter().filter(|m| left <= i64::from(*m) * MINUTE).min();
        let due = reached.filter(|m| *m < self.warned);
        self.warned = due.unwrap_or(self.warned);
        (due.map(Due::Warn), false)
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;

    const HOUR: i64 = 60 * MINUTE;

    fn day(d: u32, time: &str) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2027, 3, d).unwrap().and_time(hour(time).unwrap())
    }
    fn utc(time: NaiveDateTime) -> i64 {
        time.and_utc().timestamp_millis()
    }
    fn at(hours: &[&str]) -> Vec<NaiveTime> {
        hours.iter().map(|h| hour(h).unwrap()).collect()
    }

    #[test]
    fn the_next_one_is_today_or_tomorrow() {
        let plain = |t| LocalResult::Single(utc(t));
        let hours = at(&["06:00", "18:00"]);
        let next = |now: NaiveDateTime| next(&hours, now, utc(now), plain).unwrap();
        assert_eq!((next(day(3, "05:59")), next(day(3, "06:00")), next(day(3, "23:00"))), (utc(day(3, "06:00")), utc(day(3, "18:00")), utc(day(4, "06:00"))));
        assert_eq!(super::next(&[], day(3, "05:59"), 0, plain), None);
    }

    /// Le 28, l'heure d'été : 02:00 devient 03:00. 02:30 n'existe pas, et le redémarrage a lieu quand même, une fois.
    #[test]
    fn an_hour_that_does_not_exist_becomes_the_first_that_does() {
        let summer = |t: NaiveDateTime| if t < day(28, "02:00") { LocalResult::Single(utc(t) - HOUR) } else if t < day(28, "03:00") { LocalResult::None } else { LocalResult::Single(utc(t) - 2 * HOUR) };
        for wanted in ["02:07", "02:59"] {
            assert_eq!(next(&at(&[wanted]), day(28, "00:10"), utc(day(28, "00:10")) - HOUR, summer), Some(utc(day(28, "03:00")) - 2 * HOUR), "{wanted}");
        }
        let hours = at(&["02:30"]);
        let first = next(&hours, day(28, "00:10"), utc(day(28, "00:10")) - HOUR, summer).unwrap();
        assert_eq!(first, utc(day(28, "03:00")) - 2 * HOUR);
        assert_eq!(next(&hours, day(28, "03:00"), first, summer), Some(utc(day(29, "02:30")) - 2 * HOUR), "une seule fois");
    }

    /// Le 28, l'heure d'hiver : à 03:00 il est de nouveau 02:00. 02:30 passe deux fois, et ne redémarre qu'à la première.
    #[test]
    fn an_hour_that_comes_twice_counts_once() {
        let winter = |t: NaiveDateTime| {
            if t < day(28, "02:00") {
                LocalResult::Single(utc(t) - 2 * HOUR)
            } else if t < day(28, "03:00") {
                LocalResult::Ambiguous(utc(t) - 2 * HOUR, utc(t) - HOUR)
            } else {
                LocalResult::Single(utc(t) - HOUR)
            }
        };
        let hours = at(&["02:30"]);
        let first = next(&hours, day(28, "00:10"), utc(day(28, "00:10")) - 2 * HOUR, winter).unwrap();
        assert_eq!(first, utc(day(28, "02:30")) - 2 * HOUR);
        assert_eq!(next(&hours, day(28, "02:31"), first + MINUTE, winter), Some(utc(day(29, "02:30")) - HOUR));
    }

    fn schedule(next: i64) -> (Schedule, tempfile::TempDir) {
        let folder = tempfile::tempdir().unwrap();
        (Schedule { path: folder.path().join("console.json"), hours: Vec::new(), next: Some(next), skipped: None, warned: u32::MAX }, folder)
    }

    #[test]
    fn players_are_told_three_times_then_it_restarts_once() {
        let (mut s, _folder) = schedule(20 * MINUTE);
        let all: Vec<(i64, Due)> = (0..30 * 60).filter_map(|second| s.beat(second * 1_000).0.map(|due| (second / 60, due))).collect();
        assert_eq!(all, [(5, Due::Warn(15)), (15, Due::Warn(5)), (19, Due::Warn(1)), (20, Due::Restart)]);
    }

    #[test]
    fn a_machine_that_slept_does_not_restart_hours_later() {
        let (mut s, _folder) = schedule(20 * MINUTE);
        assert_eq!(s.beat(17 * MINUTE).0, Some(Due::Warn(5)), "réveillée juste avant : prévenus une fois, pas trois");
        assert_eq!(s.beat(17 * MINUTE + 1_000).0, None);
        assert_eq!(s.beat(8 * HOUR), (None, true), "manqué, il ne se rattrape pas");
    }

    #[test]
    fn hours_are_kept_and_a_skipped_one_is_skipped_once() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("console.json");
        let mut s = Schedule::open(path.clone());
        assert_eq!((&s.shown()["hours"], s.shown().get("next"), s.skip(None)), (&json!([]), None, false));
        for wrong in [json!(["6:00"]), json!(["25:00"]), json!(["06:00:00"]), json!([6]), json!("06:00"), json!(vec!["06:00"; 1].into_iter().chain(["xx:yy"]).collect::<Vec<_>>())] {
            assert!(!s.change(&wrong), "{wrong}");
        }
        assert!(s.change(&json!(["18:30", "06:00", "18:30"])));
        let next = s.next.unwrap();
        assert_eq!(s.shown()["hours"], json!(["06:00", "18:30"]));
        assert!(s.skip(Some(next)));
        let after = s.next.unwrap();
        assert!(after > next);
        assert!(s.skip(Some(next)) && s.next == Some(after), "l'autre page l'avait déjà sauté");
        assert_eq!(Schedule::open(path.clone()).next, Some(after), "gardé d'un lancement à l'autre");
        s.warned = 15;
        assert!(s.change(&json!(["06:00", "18:30"])));
        let one = s.next.unwrap();
        s.warned = 15;
        assert!(s.change(&json!(["18:30", "06:00"])) && (s.next, s.warned) == (Some(one), 15), "les mêmes heures : rien ne se redit");
        // Une seule heure par jour, sautée cinq fois de suite : il en reste toujours une.
        assert!(s.change(&json!(["06:00"])));
        for _ in 0..5 {
            let next = s.next.unwrap();
            assert!(s.skip(None) && s.next.is_some_and(|n| n > next + 20 * HOUR));
        }
        assert!(s.change(&json!([])) && s.next.is_none());
        std::fs::write(&path, "abimé").unwrap();
        assert_eq!(Schedule::open(path).next, None);
    }
}
