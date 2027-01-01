//! Le temps passé par ressource, pour `resmon` : chaque ressource garde ses [`WINDOW`] derniers ticks de
//! travail ; moyenne et maximum se calculent à la demande, un tick sans travail comptant pour zéro sans rien noter.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::{Duration, Instant};

/// La fenêtre glissante, en ticks.
pub const WINDOW: usize = 64;

#[derive(Clone, Debug)]
pub(crate) struct Measure {
    ticks: [u64; WINDOW],
    micros: [u32; WINDOW],
    place: usize,
    /// Le temps de toute la vie de la ressource.
    pub total_micros: u64,
}

impl Default for Measure {
    fn default() -> Measure {
        Measure { ticks: [0; WINDOW], micros: [0; WINDOW], place: 0, total_micros: 0 }
    }
}

impl Measure {
    /// Note le temps d'un tick (numéroté à partir de 1) où la ressource a travaillé.
    pub fn note(&mut self, tick: u64, micros: u64) {
        self.total_micros += micros;
        let previous = (self.place + WINDOW - 1) % WINDOW;
        if self.ticks[previous] == tick {
            self.micros[previous] = self.micros[previous].saturating_add(micros.min(u64::from(u32::MAX)) as u32);
            return;
        }
        self.ticks[self.place] = tick;
        self.micros[self.place] = micros.min(u64::from(u32::MAX)) as u32;
        self.place = (self.place + 1) % WINDOW;
    }

    /// La moyenne par tick et le maximum, en microsecondes, sur les [`WINDOW`] derniers ticks jusqu'à `tick`.
    pub fn read(&self, tick: u64) -> (f32, u32) {
        let first = tick.saturating_sub(WINDOW as u64 - 1).max(1);
        let (mut sum, mut max) = (0u64, 0u32);
        for i in 0..WINDOW {
            if self.ticks[i] >= first && self.ticks[i] <= tick {
                sum += u64::from(self.micros[i]);
                max = max.max(self.micros[i]);
            }
        }
        let ticks = (tick + 1 - first).max(1);
        (sum as f32 / ticks as f32, max)
    }
}

/// Un compte sur les dernières vingt-quatre heures : une case par heure, qui se vide quand son heure revient.
#[derive(Clone, Debug, Default)]
pub(crate) struct LastDay {
    hours: [u32; 24],
    /// La dernière heure vue, comptée depuis le départ de l'horloge.
    hour: u64,
}

impl LastDay {
    fn turn(&mut self, micros: u64) {
        let hour = micros / 3_600_000_000;
        for past in (self.hour + 1..=hour).rev().take(24) {
            self.hours[(past % 24) as usize] = 0;
        }
        self.hour = self.hour.max(hour);
    }

    pub fn add(&mut self, micros: u64) {
        self.turn(micros);
        let here = &mut self.hours[(self.hour % 24) as usize];
        *here = here.saturating_add(1);
    }

    pub fn read(&mut self, micros: u64) -> u32 {
        self.turn(micros);
        self.hours.iter().sum()
    }
}

/// L'état d'une ressource d'un côté, pour la commande `resmon`, la commande `resources` et le menu admin.
#[derive(Clone, Debug, PartialEq)]
pub struct ResmonLine {
    pub resource: String,
    pub server: bool,
    /// Le temps moyen par tick sur la fenêtre, en microsecondes.
    pub us_mean: f32,
    /// Le tick le plus long de la fenêtre, en microsecondes.
    pub max_us: u32,
    /// Le temps de toute la vie de la ressource, en microsecondes.
    pub total_us: u64,
    /// La mémoire de son état Lua, en octets.
    pub memory: u64,
    /// Ce qu'elle a envoyé aux joueurs, en octets, un compte par destinataire ; 0 tant que les mesures sont fermées.
    pub sent: u64,
    /// Ses erreurs des dernières vingt-quatre heures, depuis son démarrage au plus.
    pub errors: u32,
    /// Le temps passé à nettoyer sa mémoire (piloté par la couche), depuis sa naissance, en microsecondes.
    pub us_cleanup: u64,
    /// Ses fils en attente, ses gestionnaires d'événements.
    pub threads: u32,
    pub handlers: u32,
}

/// Ce qui pèse dans une ressource, d'après une mesure de quelques secondes (`why`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub resource: String,
    pub seconds: f64,
    /// De 0 à 1 : la part de son temps passée à attendre la machine, processeur ou disque.
    pub waited: f64,
    pub time: Vec<Work>,
    pub sends: Vec<Sending>,
}

/// Une ligne de script, un événement, une commande : combien de fois par seconde, combien de microsecondes à chaque fois, quelle part de tout ce que prend la ressource. `kind` : `thread`, `event`, `command`,
/// `export` ou `other` ; `place` : sa ligne, ou son nom ; vide, on ne sait pas.
#[derive(Clone, Debug, PartialEq)]
pub struct Work {
    pub place: String,
    pub kind: &'static str,
    pub rate: f64,
    pub each: f64,
    pub share: f64,
}

/// Un événement ou un état envoyé (`event`, `state`) : combien de fois par seconde, à combien de joueurs, combien d'octets par seconde pour tous.
#[derive(Clone, Debug, PartialEq)]
pub struct Sending {
    pub name: String,
    pub kind: &'static str,
    pub rate: f64,
    pub players: f64,
    pub bytes: f64,
}

/// Le tableau de `resmon` : une ligne par ressource, le client puis le serveur.
pub fn array(lines: &[ResmonLine]) -> Vec<String> {
    marked(lines).into_iter().map(|(line, _)| line).collect()
}

/// Au-delà, une ressource vaut un coup d'œil : le quart du budget d'un tick en moyenne, ou le budget entier en une fois, en microsecondes ; chez le joueur, puis au serveur.
const HEAVY: [(f32, u32); 2] = [(500.0, 2_000), (2_500.0, 10_000)];

/// Le même, et si la ligne vaut un coup d'œil.
pub fn marked(lines: &[ResmonLine]) -> Vec<(String, bool)> {
    let (title, rows) = rows(lines);
    std::iter::once((title, false)).chain(rows.into_iter().map(|(_, line, look)| (line, look))).collect()
}

/// La ligne des titres, puis chaque ressource, par nom : son nom, sa ligne, et si elle vaut un coup d'œil.
fn rows(lines: &[ResmonLine]) -> (String, Vec<(&str, String, bool)>) {
    // Une seule lecture des lignes, rangées par nom, plutôt qu'une recherche de chaque ressource dans toute la liste.
    let mut per_name: BTreeMap<&str, [Option<&ResmonLine>; 2]> = BTreeMap::new();
    for l in lines {
        per_name.entry(l.resource.as_str()).or_default()[usize::from(l.server)].get_or_insert(l);
    }
    let large = per_name.keys().map(|n| n.chars().count()).max().unwrap_or(9).max(10);
    let title = |key: &str| macca_locales::text(&format!("macca.console.resmon_{key}")).to_owned();
    let titles = format!("{:large$}  {:>23}  {:>23}  {:>9}", title("resource"), title("client"), title("server"), title("memory"));
    let unit = title("unit");
    let heavy = |l: Option<&ResmonLine>| l.is_some_and(|l| l.us_mean > HEAVY[usize::from(l.server)].0 || l.max_us > HEAVY[usize::from(l.server)].1);
    let side = |l: Option<&ResmonLine>| match l {
        Some(l) => format!("{:.3} / {:.3}", l.us_mean / 1000.0, l.max_us as f32 / 1000.0),
        None => "-".to_owned(),
    };
    let rows = per_name.into_iter().map(|(name, [client, server])| {
        let memory: u64 = client.iter().chain(server.iter()).map(|l| l.memory).sum();
        (name, format!("{name:large$}  {:>23}  {:>23}  {:>6} {unit:>2}", side(client), side(server), memory / 1024), heavy(client) || heavy(server))
    });
    (titles, rows.collect())
}

/// Le temps entre deux choix : la moyenne d'une ligne ne porte que sur une seconde, et choisir d'après elle ferait sauter les lignes.
const CHOICE: Duration = Duration::from_secs(5);

/// Les ressources qu'un panneau montre quand elles n'y tiennent pas toutes : celles qui ont pris le plus de temps depuis le choix d'avant, toujours rangées par nom.
#[derive(Default)]
pub struct Choice {
    /// L'heure du dernier choix, et ce que chaque ressource avait pris depuis son démarrage.
    last: Option<(Instant, HashMap<String, u64>)>,
    shown: HashSet<String>,
}

impl Choice {
    /// Le tableau en `room` rangées au plus, titres compris, et combien de ressources n'y sont pas ; leur compte prend la dernière. Une ligne qui vaut un coup d'œil entre aussitôt.
    pub fn table(&mut self, lines: &[ResmonLine], room: usize, now: Instant) -> (Vec<(String, bool)>, usize) {
        let (title, rows) = rows(lines);
        let places = if rows.len() < room { rows.len() } else { room.saturating_sub(2) };
        if places < rows.len() {
            let (mut totals, mut means) = (HashMap::<&str, u64>::new(), HashMap::<&str, f32>::new());
            for l in lines {
                *totals.entry(&l.resource).or_default() += l.total_us;
                *means.entry(&l.resource).or_default() += l.us_mean;
            }
            let due = self.last.as_ref().is_none_or(|(at, _)| now.duration_since(*at) >= CHOICE);
            // Redémarrée depuis, une ressource repart de zéro ; au premier choix, il n'y a que la moyenne.
            let spent = |name: &str| self.last.as_ref().map_or(0, |(_, before)| {
                let (total, before) = (totals[name], before.get(name).copied().unwrap_or(0));
                total.checked_sub(before).unwrap_or(total)
            });
            let mut order: Vec<_> = rows.iter().map(|(name, _, look)| (*look, !due && self.shown.contains(*name), spent(name), means[name], *name)).collect();
            order.sort_by(|a, b| (b.0, b.1, b.2).cmp(&(a.0, a.1, a.2)).then(b.3.total_cmp(&a.3)).then(a.4.cmp(b.4)));
            self.shown = order[..places].iter().map(|o| o.4.to_owned()).collect();
            if due {
                self.last = Some((now, totals.into_iter().map(|(name, total)| (name.to_owned(), total)).collect()));
            }
        } else {
            *self = Choice::default();
        }
        let hidden = rows.len() - places;
        let kept = rows.into_iter().filter(|(name, ..)| hidden == 0 || self.shown.contains(*name)).map(|(_, line, look)| (line, look));
        (std::iter::once((title, false)).chain(kept).collect(), hidden)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heavy_resource_is_marked_on_its_side() {
        let line = |resource: &str, server, us_mean, max_us| ResmonLine { resource: resource.into(), server, us_mean, max_us, total_us: 0, memory: 0, sent: 0, errors: 0, us_cleanup: 0, threads: 0, handlers: 0 };
        // 3 ms d'un coup : trop chez le joueur, rien au serveur.
        let all = [line("a", false, 20.0, 3_000), line("b", true, 20.0, 3_000), line("c", false, 600.0, 900), line("d", true, 3_000.0, 9_000), line("e", false, 100.0, 1_000)];
        let marks: Vec<bool> = marked(&all).into_iter().map(|(_, look)| look).collect();
        assert_eq!(marks, [false, true, false, true, true, false]);
    }

    /// Quarante ressources pour vingt rangées, et la plus lourde est la dernière de l'alphabet.
    #[test]
    fn the_heaviest_resource_is_never_hidden() {
        let line = |resource: &str, us_mean: f32, max_us, total_us| ResmonLine { resource: resource.into(), server: false, us_mean, max_us, total_us, memory: 0, sent: 0, errors: 0, us_cleanup: 0, threads: 0, handlers: 0 };
        // Chacune coûte son rang, et rien ne vaut un coup d'œil ; `extra` : ce que celle-là a pris depuis.
        let all = |extra: &[(&str, u64)]| -> Vec<ResmonLine> {
            let names = (1..40u64).map(|i| (format!("r{i:02}"), i)).chain([("zone".to_owned(), 100)]);
            names.map(|(name, cost)| line(&name, cost as f32, 0, 1_000_000 + extra.iter().find(|(n, _)| *n == name).map_or(0, |(_, t)| *t))).collect()
        };
        let names = |table: &[(String, bool)]| -> Vec<String> { table[1..].iter().map(|(l, _)| l.split(' ').next().unwrap().to_owned()).collect() };
        let (mut choice, start) = (Choice::default(), Instant::now());
        let (table, hidden) = choice.table(&all(&[]), 20, start);
        let first = names(&table);
        assert_eq!((table.len(), hidden, first.len()), (19, 22, 18));
        assert!(first.contains(&"zone".to_owned()) && first.is_sorted() && first[0] == "r23", "{first:?}");

        // Une autre se met à peser : rien ne bouge avant cinq secondes, puis elle entre, et le temps d'avant ne compte plus.
        let (table, _) = choice.table(&all(&[("r01", 9_000)]), 20, start + Duration::from_secs(4));
        assert_eq!(names(&table), first, "aucune ligne ne saute");
        let (table, _) = choice.table(&all(&[("r01", 9_000)]), 20, start + CHOICE);
        assert!(names(&table).contains(&"r01".to_owned()));

        // En rose, elle entre tout de suite, à la place de la moins coûteuse, et reste même si la suivante lui ressemble.
        let mut pink = all(&[("r01", 9_000)]);
        pink[1].max_us = 9_000;
        let later = start + CHOICE + Duration::from_millis(500);
        let (table, hidden) = choice.table(&pink, 20, later);
        assert!(hidden == 22 && names(&table).contains(&"r02".to_owned()) && table.iter().any(|(l, look)| *look && l.starts_with("r02")));
        let (calm, _) = choice.table(&all(&[("r01", 9_000)]), 20, later + Duration::from_millis(500));
        assert_eq!(names(&calm), names(&table));

        // Tout tient, titres compris : tout se montre. Un rang de moins, et le compte prend sa place.
        assert_eq!(choice.table(&all(&[]), 41, later), (marked(&all(&[])), 0));
        assert_eq!(choice.table(&all(&[]), 40, later).1, 2);
    }

    #[test]
    fn a_day_forgets_hour_by_hour() {
        const HOUR: u64 = 3_600_000_000;
        let mut day = LastDay::default();
        assert_eq!(day.read(5 * HOUR), 0);
        (0..3).for_each(|_| day.add(5 * HOUR));
        day.add(7 * HOUR + 1);
        assert_eq!((day.read(28 * HOUR), day.read(29 * HOUR), day.read(31 * HOUR)), (4, 1, 0), "les plus vieilles s'en vont d'abord");
        day.add(31 * HOUR);
        assert_eq!(day.read(400 * HOUR), 0, "des jours sans rien : tout est vide");
    }

    #[test]
    fn sliding_window() {
        let mut m = Measure::default();
        assert_eq!(m.read(10), (0.0, 0));
        // Un tick sur deux, 100 µs, puis un tick long.
        for tick in (2..=20).step_by(2) {
            m.note(tick, 100);
        }
        m.note(20, 50);
        let (mean, max) = m.read(20);
        assert_eq!(max, 150);
        assert!((mean - 1050.0 / 20.0).abs() < 0.01, "{mean}");
        // Soixante-quatre ticks plus tard, la fenêtre a tout oublié.
        let (mean, max) = m.read(20 + WINDOW as u64);
        assert_eq!((mean, max), (0.0, 0));
        // Plus de notes que la fenêtre : les plus vieilles sont écrasées, pas comptées.
        let mut m = Measure::default();
        for tick in 1..=200 {
            m.note(tick, 10);
        }
        assert_eq!(m.read(200), (10.0, 10));
        assert_eq!(m.total_micros, 2000);
    }

    #[test]
    fn sides_two_array() {
        let l = |name: &str, server, us_mean| ResmonLine {
            resource: name.to_owned(),
            server,
            us_mean,
            max_us: 2500,
            total_us: 0,
            memory: 2048,
            sent: 0,
            errors: 0,
            us_cleanup: 0,
            threads: 0,
            handlers: 0,
        };
        let t = array(&[l("sp-b", false, 120.0), l("sp-a", true, 30.0), l("sp-b", true, 1.0)]);
        assert_eq!(t.len(), 3);
        assert!(t[1].starts_with("sp-a") && t[1].contains("0.030 / 2.500") && t[1].contains('-'), "{}", t[1]);
        assert!(t[2].contains("0.120 / 2.500") && t[2].contains("0.001 / 2.500") && t[2].contains("     4 K"), "{}", t[2]);
    }
}
