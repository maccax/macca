//! Ce que les ressources du serveur envoient aux joueurs : chaque événement et chaque état partagé,
//! compté à la sortie, une fois par destinataire, sous le nom de sa ressource. Personne ne regarde : un drapeau lu par envoi, rien de plus.
//!
//! - `eventmon [secondes]`, à la console du serveur : compte ce temps-là, puis dit les plus lourds ;
//! - `metrics_key` posé : le total de chaque ressource, depuis le démarrage, pour Grafana.

use std::collections::HashMap;
use std::rc::Rc;

use macca_locales::{say, text};

use super::Engine;
use crate::transport::Target;

/// Un script peut inventer un nom par envoi : au-delà, les nouveaux se comptent ensemble.
const NAMES_MAX: usize = 2_048;
const OTHERS: &str = "…";
const SECONDS: u64 = 10;
const SECONDS_MAX: u64 = 120;
const SHOWN: usize = 25;
const NAME_WIDTH: usize = 40;

/// Ceux qui ne sont pas des ressources, tels que les mesures les nomment ; la console les dit dans sa langue.
const PLAYERS: &str = "(players)";
const ARRIVALS: &str = "(arrivals)";
const MACCA: &str = "(macca)";

/// D'où vient un envoi.
#[derive(Clone, Copy)]
pub(crate) enum By<'a> {
    Resource(&'a Rc<str>),
    /// Un script chez un joueur : son état, redit aux autres.
    Players,
    /// Un joueur entre : tous les états du serveur, d'un coup.
    Arrivals,
    /// La plateforme elle-même : le nom d'un joueur, l'heure du monde.
    Macca,
}

impl By<'_> {
    fn name(self) -> Rc<str> {
        match self {
            By::Resource(name) => name.clone(),
            By::Players => PLAYERS.into(),
            By::Arrivals => ARRIVALS.into(),
            By::Macca => MACCA.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Sent {
    pub times: u64,
    /// Un par joueur qui le reçoit, à chaque envoi.
    pub readers: u64,
    pub bytes: u64,
}

pub(super) struct Count {
    start: u64,
    until: u64,
    /// Ce que la machine avait déjà envoyé aux joueurs, tout compris.
    before: Option<u64>,
    /// Par ressource et par nom : un événement, ou un état partagé (`GlobalState.meteo`, `Entity.state.plaque`).
    seen: HashMap<(Rc<str>, Box<str>), Sent>,
}

impl Count {
    /// Un compte neuf, que son propriétaire arrête lui-même.
    pub fn from(start: u64) -> Count {
        Count { start, until: u64::MAX, before: None, seen: HashMap::new() }
    }

    /// Les noms, le plus lourd d'abord ; à égalité, par nom.
    pub fn heaviest(&self) -> Vec<(&str, Sent)> {
        let mut all: Vec<_> = self.seen.iter().map(|((_, name), s)| (&**name, *s)).collect();
        all.sort_unstable_by(|a, b| b.1.bytes.cmp(&a.1.bytes).then_with(|| a.0.cmp(b.0)));
        all
    }

    pub fn add(&mut self, resource: Rc<str>, name: &str, weight: u64, readers: u64) {
        let mut key = (resource, Box::from(name));
        if self.seen.len() >= NAMES_MAX && !self.seen.contains_key(&key) {
            key.1 = OTHERS.into();
        }
        let s = self.seen.entry(key).or_default();
        s.times += 1;
        s.readers += readers;
        s.bytes += weight * readers;
    }

    /// Le tableau, le plus lourd d'abord. `now` : ce que la machine a envoyé depuis son démarrage ; le reste n'est à aucune ressource.
    fn table(&self, seconds: f64, now: Option<u64>) -> Vec<String> {
        let mut all: Vec<_> = self.seen.iter().collect();
        // À égalité, par nom : le même tableau deux fois de suite.
        all.sort_unstable_by(|a, b| b.1.bytes.cmp(&a.1.bytes).then_with(|| a.0.cmp(b.0)));
        let kib = |bytes: u64| bytes as f64 / 1024.0;
        let ours: u64 = all.iter().map(|(_, s)| s.bytes).sum();
        let rate = |bytes: u64| format!("{:.1}", kib(bytes) / seconds);
        let machine = self.before.zip(now).map(|(before, now)| say("eventmon_sum", &[&rate(now.saturating_sub(before)), &rate(ours)]));
        if all.is_empty() {
            // Rien des ressources : ce que la machine envoie quand même dit de chercher ailleurs.
            return std::iter::once(say("eventmon_nothing", &[])).chain(machine).collect();
        }
        let title = |key: &str| text(&format!("macca.server.eventmon_{key}")).to_owned();
        let who = |r: &str| match r {
            PLAYERS => title("by_players"),
            ARRIVALS => title("by_arrivals"),
            MACCA => title("by_macca"),
            _ => r.to_owned(),
        };
        let large = all.iter().take(SHOWN).map(|((r, _), _)| who(r).chars().count()).max().unwrap_or(0).max(10);
        let mut out = vec![format!(
            "{:large$}  {:NAME_WIDTH$}  {:>8}  {:>8}  {:>9}  {:>9}",
            title("resource"),
            title("name"),
            title("per_second"),
            title("players"),
            title("rate"),
            title("total")
        )];
        for ((resource, name), s) in all.iter().take(SHOWN) {
            let name = match name.char_indices().nth(NAME_WIDTH) {
                Some(_) => name.chars().take(NAME_WIDTH - 1).chain(['…']).collect(),
                None => name.to_string(),
            };
            out.push(format!(
                "{:large$}  {name:NAME_WIDTH$}  {:>8.1}  {:>8.1}  {:>9.1}  {:>9.1}",
                who(resource),
                s.times as f64 / seconds,
                s.readers as f64 / s.times.max(1) as f64,
                kib(s.bytes) / seconds,
                kib(s.bytes)
            ));
        }
        if all.len() > SHOWN {
            out.push(say("eventmon_more", &[&(all.len() - SHOWN)]));
        }
        out.push(machine.unwrap_or_else(|| say("eventmon_ours", &[&rate(ours)])));
        out
    }
}

pub(super) struct Flow {
    /// Par ressource, depuis le démarrage : pour les mesures, quand elles sont ouvertes.
    totals: Option<HashMap<Rc<str>, u64>>,
    count: Option<Count>,
}

impl Flow {
    /// `measured` : les mesures sont ouvertes, le total de chaque ressource se tient tout le temps.
    pub fn new(measured: bool) -> Flow {
        Flow { totals: measured.then(HashMap::new), count: None }
    }

    pub fn counts(&self) -> bool {
        self.totals.is_some() || self.count.is_some()
    }

    pub fn total(&self, resource: &str) -> u64 {
        self.totals.as_ref().and_then(|t| t.get(resource)).copied().unwrap_or(0)
    }
}

impl Engine {
    /// Un envoi aux joueurs vient de partir. Le drapeau avant tout le reste : presque toujours, personne ne regarde.
    pub(super) fn flows(&self, by: By, name: &str, weight: usize, target: &Target) {
        if self.flowing.get() {
            self.count_flow(by, name, weight as u64, target);
        }
    }

    #[cold]
    fn count_flow(&self, by: By, name: &str, weight: u64, target: &Target) {
        let readers = match target {
            Target::Server => return,
            Target::Player(_) => 1,
            Target::Group(all) => all.len() as u64,
            Target::All => self.players.borrow().len() as u64,
        };
        let (mut flow, resource) = (self.flow.borrow_mut(), by.name());
        if let Some(totals) = &mut flow.totals {
            *totals.entry(resource.clone()).or_default() += weight * readers;
        }
        if let Some(count) = &mut flow.count {
            count.add(resource, name, weight, readers);
        }
        if let Some(why) = &mut *self.why.borrow_mut() {
            why.sent(by, name, weight, readers);
        }
    }

    /// Quelqu'un regarde la console web : le total de chaque ressource se tient tant qu'il est là. Avec `metrics_key`, il se tient toujours.
    pub(crate) fn measure_flows(&self, on: bool) {
        if !self.settings.measured {
            self.flow.borrow_mut().totals = on.then(HashMap::new);
            self.somebody_looks();
        }
    }

    fn machine_sent(&self) -> Option<u64> {
        self.transport.borrow().as_ref().and_then(|t| t.sent_bytes())
    }

    /// `eventmon [secondes]`, à la console du serveur ; faux si la ligne dit autre chose.
    pub(super) fn eventmon_command(&self, line: &str) -> bool {
        let words: Vec<&str> = line.split_whitespace().collect();
        if !self.server() || !words.first().is_some_and(|w| w.eq_ignore_ascii_case("eventmon")) {
            return false;
        }
        let seconds = match words[1..] {
            [] => Some(SECONDS),
            [s] => s.parse().ok().filter(|s| (1..=SECONDS_MAX).contains(s)),
            _ => None,
        };
        let mut flow = self.flow.borrow_mut();
        if flow.count.is_some() {
            self.output.alert(&say("eventmon_busy", &[]));
        } else if let Some(s) = seconds {
            let start = self.clock.micros();
            flow.count = Some(Count { start, until: start + s * 1_000_000, before: self.machine_sent(), seen: HashMap::new() });
            self.flowing.set(true);
            self.output.line(&say("eventmon_started", &[&s]));
        } else {
            self.output.alert(&say("eventmon_usage", &[&SECONDS_MAX]));
        }
        true
    }

    /// Un battement commence, quelqu'un compte.
    pub(super) fn eventmon_tick(&self) {
        let now = self.clock.micros();
        let mut flow = self.flow.borrow_mut();
        let Some(count) = flow.count.take_if(|c| now >= c.until) else { return };
        drop(flow);
        self.somebody_looks();
        for line in count.table((now - count.start) as f64 / 1e6, self.machine_sent()) {
            self.output.line(&line);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count() -> Count {
        Count { start: 0, until: 0, before: Some(1_000), seen: HashMap::new() }
    }

    #[test]
    fn the_heaviest_first_and_the_rest_is_said() {
        let (garage, hud): (Rc<str>, Rc<str>) = ("garage".into(), "hud".into());
        let mut c = count();
        // Dix fois, à cent joueurs, un kilo : dix fois plus lourd qu'un seul envoi de cent kilos à un joueur.
        (0..10).for_each(|_| c.add(garage.clone(), "garage:list", 1_024, 100));
        c.add(hud.clone(), "hud:tout", 102_400, 1);
        c.add(hud, "GlobalState.meteo", 512, 100);
        let t = c.table(10.0, Some(1_000 + 2_048_000));
        assert!(t[1].starts_with("garage") && t[1].contains("garage:list") && t[1].contains("1.0") && t[1].contains("100.0") && t[1].contains("1000.0"), "{}", t[1]);
        assert!(t[2].contains("hud:tout") && t[3].contains("GlobalState.meteo"), "{t:#?}");
        assert!(t[4].contains("200.0") && t[4].contains("115.0"), "le total de la machine, et ce qui vient des ressources : {}", t[4]);
    }

    #[test]
    fn invented_names_do_not_pile_up() {
        let r: Rc<str> = "a".into();
        let mut c = count();
        (0..2 * NAMES_MAX).for_each(|i| c.add(r.clone(), &format!("evenement-{i}"), 1, 1));
        assert_eq!(c.seen.len(), NAMES_MAX + 1);
        assert_eq!(c.seen.values().map(|s| s.bytes).sum::<u64>(), 2 * NAMES_MAX as u64, "comptés ensemble, jamais perdus");
        assert_eq!(c.table(1.0, None).len(), SHOWN + 3);
        assert_eq!(count().table(1.0, None).len(), 1);
        let quiet = count().table(1.0, Some(1_000 + 20_480));
        assert!(quiet.len() == 2 && quiet[1].contains("20.0") && quiet[1].contains("0.0"), "rien des ressources, et ce que la machine envoie quand même : {quiet:?}");
    }
}
