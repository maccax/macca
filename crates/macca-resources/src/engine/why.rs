//! `why <ressource> [secondes]`, à la console du serveur et depuis la console web : ce qui pèse
//! dans une ressource, jusqu'à la ligne de script et à l'événement. Éteint, rien de plus que les drapeaux de l'enregistreur et d'`eventmon`.

use std::collections::HashMap;
use std::rc::Rc;

use macca_locales::{say, text};

use super::flow::{By, Count};
use super::{Engine, Passage, Resource, What};
use crate::resmon::{Found, Sending, Work};
use crate::scriptings::split;

const SECONDS: u64 = 10;
const SECONDS_MAX: u64 = 60;
/// Ce qui se montre, pour le temps comme pour le réseau.
const SHOWN: usize = 5;
/// En dessous, l'attente de la machine ne change rien à ce qu'on lit.
const WAITED_SAID: f64 = 0.2;
/// Un script peut inventer un nom par passage : au-delà, les nouveaux ne se comptent plus que dans le total.
const NAMES_MAX: usize = 2_048;

pub(super) struct Why {
    resource: Rc<str>,
    start: u64,
    until: u64,
    /// Par genre et par nom : combien de fois, et combien de microsecondes à lui seul.
    time: HashMap<(&'static str, Box<str>), (u64, u64)>,
    total: u64,
    /// Ce que la machine a fait attendre, sur ce total.
    waited: u64,
    sent: Count,
}

impl Passage<'_> {
    /// Son genre et son nom. Un fil se reconnaît à la ligne où il attend ; un gestionnaire qui attend au milieu garde le nom de son événement.
    fn kind_and_name(&self) -> (&'static str, &str) {
        match self {
            Passage::Thread(What::Handler(name), _) => ("event", name),
            Passage::Thread(What::Command(name), _) => ("command", name),
            Passage::Thread(What::Export(name), _) => ("export", name),
            Passage::Thread(What::ScriptThread | What::Timer, place) => ("thread", place.as_deref().unwrap_or_default()),
            Passage::Thread(What::Reference, _) => ("other", ""),
            Passage::Loading(name) => ("other", name),
        }
    }
}

impl Why {
    fn worked(&mut self, passage: &Passage, own: u64) {
        self.total += own;
        let (kind, name) = passage.kind_and_name();
        let key = (kind, Box::from(name));
        if self.time.len() < NAMES_MAX || self.time.contains_key(&key) {
            let t = self.time.entry(key).or_default();
            *t = (t.0 + 1, t.1 + own);
        }
    }

    pub fn sent(&mut self, by: By, name: &str, weight: u64, readers: u64) {
        if let By::Resource(r) = by
            && *r == self.resource
        {
            self.sent.add(r.clone(), name, weight, readers);
        }
    }

    fn found(&self, now: u64) -> Found {
        let seconds = (now - self.start) as f64 / 1e6;
        let mut time: Vec<_> = self.time.iter().collect();
        time.sort_unstable_by(|a, b| b.1.1.cmp(&a.1.1).then_with(|| a.0.cmp(b.0)));
        let work = |((kind, name), (times, us)): (&(&'static str, Box<str>), &(u64, u64))| Work {
            place: name.to_string(),
            kind,
            rate: *times as f64 / seconds,
            each: *us as f64 / *times as f64,
            share: *us as f64 / self.total.max(1) as f64,
        };
        let sends = self.sent.heaviest().into_iter().take(SHOWN).map(|(name, s)| Sending {
            kind: if ["GlobalState.", "Entity.state.", "Player.state."].iter().any(|p| name.starts_with(p)) { "state" } else { "event" },
            name: name.to_owned(),
            rate: s.times as f64 / seconds,
            players: s.readers as f64 / s.times.max(1) as f64,
            bytes: s.bytes as f64 / seconds,
        });
        let waited = self.waited.min(self.total) as f64 / self.total.max(1) as f64;
        Found { resource: self.resource.to_string(), seconds, waited, time: time.into_iter().take(SHOWN).map(work).collect(), sends: sends.collect() }
    }
}

impl Found {
    /// La même chose, à lire dans une console.
    fn lines(&self) -> Vec<String> {
        let kind = |k: &str| text(&format!("macca.server.why_{k}")).to_owned();
        let mut out = vec![say(if self.time.is_empty() { "why_no_time" } else { "why_time" }, &[&self.resource, &format!("{:.0}", self.seconds)])];
        for w in &self.time {
            out.push(format!("  {:>5.1} %  {}  {}", w.share * 100.0, kind(w.kind), w.place).trim_end().to_owned() + &say("why_each", &[&format!("{:.1}", w.rate), &format!("{:.2}", w.each / 1000.0)]));
        }
        if self.waited >= WAITED_SAID {
            out.push(say("why_waited", &[&format!("{:.0}", self.waited * 100.0)]));
        }
        out.push(say(if self.sends.is_empty() { "why_no_sends" } else { "why_sends" }, &[&self.resource]));
        for s in &self.sends {
            out.push(format!("  {}  {}  {}", say("why_rate", &[&format!("{:.1}", s.bytes / 1024.0)]), kind(s.kind), s.name) + &say("why_players", &[&format!("{:.1}", s.rate), &format!("{:.0}", s.players)]));
        }
        out
    }
}

impl Engine {
    /// `why <ressource> [secondes]`, à la console du serveur ; faux si la ligne dit autre chose.
    pub(super) fn why_command(&self, line: &str) -> bool {
        let words = split(line, false);
        if !self.server() || !words.first().is_some_and(|w| w.eq_ignore_ascii_case("why")) {
            return false;
        }
        let asked = match &words[1..] {
            [name] => Some((name, SECONDS)),
            [name, s] => s.parse().ok().filter(|s| (1..=SECONDS_MAX).contains(s)).map(|s| (name, s)),
            _ => None,
        };
        let Some((name, seconds)) = asked else {
            self.output.alert(&say("why_usage", &[&SECONDS_MAX]));
            return true;
        };
        let Some(res) = self.active(name) else {
            self.output.alert(&say("why_unknown", &[&name]));
            return true;
        };
        let mut why = self.why.borrow_mut();
        if why.is_some() {
            self.output.alert(&say("why_busy", &[]));
            return true;
        }
        let start = self.clock.micros();
        *why = Some(Why { resource: res.name.clone(), start, until: start + seconds * 1_000_000, time: HashMap::new(), total: 0, waited: 0, sent: Count::from(start) });
        drop(why);
        self.somebody_looks();
        self.output.line(&say("why_started", &[&res.name, &seconds]));
        true
    }

    /// Le passage qui vient de finir.
    pub(super) fn why_worked(&self, res: &Resource, passage: &Passage) {
        if let Some(why) = self.why.borrow_mut().as_mut().filter(|w| w.resource == res.name) {
            why.worked(passage, self.own.get());
        }
    }

    /// Ce tour de cette ressource est fini : ce qu'elle y a passé à attendre la machine.
    pub(super) fn why_waited(&self, res: &Resource, waited: &mut dyn FnMut() -> u64) {
        if let Some(why) = self.why.borrow_mut().as_mut().filter(|w| w.resource == res.name) {
            why.waited += waited();
        }
    }

    /// Un battement commence, quelqu'un regarde.
    pub(super) fn why_tick(&self) {
        let now = self.clock.micros();
        let Some(done) = self.why.borrow_mut().take_if(|w| now >= w.until) else { return };
        self.somebody_looks();
        let found = done.found(now);
        found.lines().iter().for_each(|l| self.output.line(l));
        self.found.set(Some(found));
    }

    /// Ce que la dernière recherche a trouvé, une fois.
    pub(crate) fn take_found(&self) -> Option<Found> {
        self.found.take()
    }

    /// Les deux drapeaux, d'après qui regarde encore.
    pub(super) fn somebody_looks(&self) {
        let why = self.why.borrow().is_some();
        self.profiled.set(why || self.recording.borrow().is_some());
        self.flowing.set(why || self.flow.borrow().counts());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_heaviest_first_and_only_this_resource() {
        let (garage, hud): (Rc<str>, Rc<str>) = ("garage".into(), "hud".into());
        let mut w = Why { resource: garage.clone(), start: 0, until: 0, time: HashMap::new(), total: 0, waited: 0, sent: Count::from(0) };
        let (thread, handler) = (What::ScriptThread, What::Handler("garage:store".into()));
        (0..500).for_each(|_| w.worked(&Passage::Thread(&thread, Some("sv.lua:212".into())), 4_600));
        // Un gestionnaire qui attend au milieu garde le nom de son événement, à chaque reprise.
        w.worked(&Passage::Thread(&handler, Some("sv.lua:40".into())), 90_000);
        w.worked(&Passage::Thread(&handler, None), 10_000);
        w.worked(&Passage::Loading("sv.lua"), 100_000);
        (0..20).for_each(|_| w.sent(By::Resource(&garage), "garage:list", 2_048, 100));
        w.sent(By::Resource(&garage), "GlobalState.meteo", 10, 100);
        w.sent(By::Resource(&hud), "hud:tout", 1 << 30, 100);
        w.sent(By::Players, "Player.state.nom", 1 << 30, 100);
        let f = w.found(10_000_000);
        let place = |i: usize| (f.time[i].kind, f.time[i].place.as_str());
        assert_eq!([place(0), place(1), place(2)], [("thread", "sv.lua:212"), ("event", "garage:store"), ("other", "sv.lua")]);
        assert!((f.time[0].share - 0.92).abs() < 1e-9 && f.time[0].rate == 50.0 && f.time[0].each == 4_600.0, "{:?}", f.time[0]);
        assert_eq!((f.time[1].rate, f.time[1].each), (0.2, 50_000.0));
        assert_eq!(f.sends.iter().map(|s| (s.kind, s.name.as_str(), s.players)).collect::<Vec<_>>(), [("event", "garage:list", 100.0), ("state", "GlobalState.meteo", 100.0)]);
        assert_eq!(f.sends[0].bytes, 409_600.0);
        assert_eq!((f.lines().len(), f.waited), (1 + 3 + 1 + 2, 0.0));
        // La moitié du temps, c'était la machine : une ligne le dit.
        w.waited = w.total / 2;
        let f = w.found(10_000_000);
        assert!(f.waited == 0.5 && f.lines().len() == 8 && f.lines()[4].contains("50 %"), "{:#?}", f.lines());
    }

    #[test]
    fn invented_names_do_not_pile_up() {
        let mut w = Why { resource: "a".into(), start: 0, until: 0, time: HashMap::new(), total: 0, waited: 0, sent: Count::from(0) };
        for i in 0..2 * NAMES_MAX {
            w.worked(&Passage::Thread(&What::Handler(format!("e{i}").into()), None), 1);
        }
        assert_eq!((w.time.len(), w.total), (NAMES_MAX, 2 * NAMES_MAX as u64), "le total reste juste");
    }
}
