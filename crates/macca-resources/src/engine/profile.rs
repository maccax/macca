//! L'enregistreur (`profiler <secondes>`) : chaque passage d'une ressource, quand il a eu lieu et ce que c'était ; puis une page à ouvrir dans un navigateur
//! (`profile.html`), qui n'a besoin de rien et n'envoie rien. Éteint, il ne coûte qu'un drapeau lu par passage.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{SystemTime, UNIX_EPOCH};

use macca_locales::say;

use super::{Engine, Passage, Resource};
use crate::json::{Options, encode};
use crate::value::ScriptValue;

const PAGE: &str = include_str!("profile.html");
const PLACE: &str = "/*DATA*/";
/// Au-delà, les passages se comptent sans être gardés : une page de quelques Mo s'ouvre encore.
const SPANS_MAX: usize = 300_000;
/// Un nom vient des scripts, et chacun peut en inventer un par passage : sa longueur, et combien de différents. Au-delà, les nouveaux s'écrivent ensemble.
const NAME_MAX: usize = 160;
const NAMES_MAX: usize = 20_000;
const OTHERS: &str = "…";
const SECONDS: u64 = 10;
const SECONDS_MAX: u64 = 120;

/// Du côté du joueur, pour le bouton de la console F8.
static AT_PLAYER: AtomicBool = AtomicBool::new(false);

pub(crate) fn profiling() -> bool {
    AT_PLAYER.load(Relaxed)
}

/// Des noms qui reviennent sans cesse : chacun s'écrit une fois, et se cite par son rang.
#[derive(Default)]
struct Names(HashMap<String, u32>);

impl Names {
    fn rank(&mut self, name: &str) -> u32 {
        let mut name = name.char_indices().nth(NAME_MAX).map_or(name, |(end, _)| &name[..end]);
        if let Some(rank) = self.0.get(name) {
            return *rank;
        }
        if self.0.len() >= NAMES_MAX {
            name = OTHERS;
            if let Some(rank) = self.0.get(name) {
                return *rank;
            }
        }
        let rank = self.0.len() as u32;
        self.0.insert(name.to_owned(), rank);
        rank
    }

    fn text(&self) -> String {
        let mut list = vec![""; self.0.len()];
        for (name, rank) in &self.0 {
            list[*rank as usize] = name;
        }
        list.iter().map(|n| quoted(n)).collect::<Vec<_>>().join(",")
    }
}

pub(super) struct Recording {
    start: u64,
    until: u64,
    resources: Names,
    what: Names,
    /// Le début de chaque battement, en microsecondes depuis `start`.
    ticks: Vec<u32>,
    /// Un passage : début, durée, durée à elle seule, en microsecondes ; sa ressource, ce que c'était, sa profondeur.
    spans: Vec<[u32; 6]>,
    dropped: u64,
}

/// Ce que dit le haut de la page.
struct About {
    side: &'static str,
    name: String,
    version: &'static str,
    language: &'static str,
    budget_us: u64,
    started: u64,
}

fn short(us: u64) -> u32 {
    u32::try_from(us).unwrap_or(u32::MAX)
}

/// Un texte JSON, qui ne peut pas fermer la balise où il se trouve.
fn quoted(text: &str) -> String {
    encode(&ScriptValue::text(text), Options { indented: false, sorted_keys: false }).unwrap_or_else(|_| "\"?\"".to_owned()).replace('<', "\\u003c")
}

fn numbers<'a>(all: impl Iterator<Item = &'a u32>) -> String {
    let mut out = String::new();
    for n in all {
        if !out.is_empty() {
            out.push(',');
        }
        out.push_str(&n.to_string());
    }
    out
}

fn page(r: &Recording, about: &About) -> String {
    let data = format!(
        "{{\"side\":{},\"name\":{},\"version\":{},\"language\":{},\"started\":{},\"length_us\":{},\"budget_us\":{},\"dropped\":{},\"resources\":[{}],\"names\":[{}],\"ticks\":[{}],\"spans\":[{}]}}",
        quoted(about.side),
        quoted(&about.name),
        quoted(about.version),
        quoted(about.language),
        about.started,
        r.until - r.start,
        about.budget_us,
        r.dropped,
        r.resources.text(),
        r.what.text(),
        numbers(r.ticks.iter()),
        numbers(r.spans.iter().flatten()),
    );
    PAGE.replacen(PLACE, &data, 1)
}

impl Engine {
    /// `profiler [secondes]`, à la console ; faux si la ligne dit autre chose.
    pub(super) fn profiler_command(&self, text: &str) -> bool {
        let words: Vec<&str> = text.split_whitespace().collect();
        if !words.first().is_some_and(|w| w.eq_ignore_ascii_case("profiler")) {
            return false;
        }
        let seconds = match words[1..] {
            [] => Some(SECONDS),
            [s] => s.parse().ok().filter(|s| (1..=SECONDS_MAX).contains(s)),
            _ => None,
        };
        if self.recording.borrow().is_some() {
            self.output.alert(&say("profiler_busy", &[]));
        } else if self.settings.profiles.is_none() {
            self.output.alert(&say("profiler_nowhere", &[]));
        } else if let Some(s) = seconds {
            let start = self.clock.micros();
            let new = Recording { start, until: start + s * 1_000_000, resources: Names::default(), what: Names::default(), ticks: vec![0], spans: Vec::new(), dropped: 0 };
            *self.recording.borrow_mut() = Some(new);
            self.profiled.set(true);
            AT_PLAYER.fetch_or(!self.server(), Relaxed);
            self.output.line(&say("profiler_started", &[&s]));
        } else {
            self.output.alert(&say("profiler_usage", &[&SECONDS_MAX]));
        }
        true
    }

    /// Un battement commence, l'enregistreur en marche.
    pub(super) fn profiler_tick(&self) {
        let now = self.clock.micros();
        let mut slot = self.recording.borrow_mut();
        if let Some(r) = slot.as_mut().filter(|r| now < r.until) {
            r.ticks.push(short(now - r.start));
            return;
        }
        // Un autre regarde (`why`) : l'enregistreur ne tourne pas.
        let Some(done) = slot.take() else { return };
        drop(slot);
        self.somebody_looks();
        AT_PLAYER.fetch_and(self.server(), Relaxed);
        self.write_profile(done);
    }

    /// Le passage qui vient de finir.
    pub(super) fn profile(&self, res: &Resource, passage: &Passage) {
        let mut slot = self.recording.borrow_mut();
        let Some(r) = slot.as_mut() else { return };
        if r.spans.len() >= SPANS_MAX {
            r.dropped += 1;
            return;
        }
        let (start, total, depth) = self.passage.get();
        let (resource, what) = (r.resources.rank(&res.name), r.what.rank(&passage.to_string()));
        r.spans.push([short(start.saturating_sub(r.start)), short(total), short(self.own.get()), resource, what, depth]);
    }

    /// La page se fait et s'écrit sur un fil à part : les scripts ne l'attendent pas.
    fn write_profile(&self, r: Recording) {
        let Some(folder) = self.settings.profiles.clone() else { return };
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        let about = About {
            side: if self.server() { "server" } else { "client" },
            name: self.convar("server_name").unwrap_or_default(),
            version: self.settings.version,
            language: macca_locales::player_language(),
            budget_us: self.budget,
            started: (now.as_millis() as u64).saturating_sub((r.until - r.start) / 1000),
        };
        // `2026-12-24 06:14`, en temps universel : un nom qui se range tout seul.
        let date = crate::bans::date(now.as_secs()).replace(' ', "-").replace(':', "");
        let path = folder.join(format!("profile-{}-{date}-{:02}.html", about.side, now.as_secs() % 60));
        let output = self.output.clone();
        let done = std::thread::Builder::new().name("macca-profile".into()).spawn(move || match crate::whole::write(&path, page(&r, &about).as_bytes()) {
            Ok(()) => output.line(&say("profiler_done", &[&path.display()])),
            Err(e) => output.alert(&say("profiler_failed", &[&path.display(), &e])),
        });
        if let Err(e) = done {
            self.output.alert(&say("profiler_failed", &[&"", &e]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invented_names_do_not_pile_up() {
        let mut names = Names::default();
        let long = "é".repeat(5_000);
        assert_eq!((names.rank("a"), names.rank(&long), names.rank("a"), names.rank(&format!("{long}autre"))), (0, 1, 0, 1), "coupés au même endroit, ils n'en font qu'un");
        for i in 0..2 * NAMES_MAX {
            names.rank(&format!("evenement-{i}"));
        }
        assert_eq!(names.0.len(), NAMES_MAX + 1);
        assert_eq!(names.rank("un de plus"), names.0[OTHERS]);
        assert!(names.text().chars().count() < NAMES_MAX * 20 + NAME_MAX);
    }
}
