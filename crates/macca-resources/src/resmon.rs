//! Le temps passé par ressource, pour `resmon` : chaque ressource garde ses [`WINDOW`] derniers ticks de
//! travail ; moyenne et maximum se calculent à la demande, un tick sans travail comptant pour zéro sans rien noter.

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
    /// Le temps passé à nettoyer sa mémoire (piloté par la couche), depuis sa naissance, en microsecondes.
    pub us_cleanup: u64,
    /// Ses fils en attente, ses gestionnaires d'événements.
    pub threads: u32,
    pub handlers: u32,
}

/// Le tableau de `resmon` : une ligne par ressource, le client puis le serveur.
pub fn array(lines: &[ResmonLine]) -> Vec<String> {
    marked(lines).into_iter().map(|(line, _)| line).collect()
}

/// Au-delà, une ressource vaut un coup d'œil : le quart du budget d'un tick en moyenne, ou le budget entier en une fois, en microsecondes ; chez le joueur, puis au serveur.
const HEAVY: [(f32, u32); 2] = [(500.0, 2_000), (2_500.0, 10_000)];

/// Le même, et si la ligne vaut un coup d'œil.
pub fn marked(lines: &[ResmonLine]) -> Vec<(String, bool)> {
    // Une seule lecture des lignes, rangées par nom, plutôt qu'une recherche de chaque ressource dans toute la liste.
    let mut per_name: std::collections::BTreeMap<&str, [Option<&ResmonLine>; 2]> = std::collections::BTreeMap::new();
    for l in lines {
        per_name.entry(l.resource.as_str()).or_default()[usize::from(l.server)].get_or_insert(l);
    }
    let large = per_name.keys().map(|n| n.chars().count()).max().unwrap_or(9).max(10);
    let title = |key: &str| macca_locales::text(&format!("macca.console.resmon_{key}")).to_owned();
    let mut output = vec![(format!("{:large$}  {:>23}  {:>23}  {:>9}", title("resource"), title("client"), title("server"), title("memory")), false)];
    let unit = title("unit");
    let heavy = |l: Option<&ResmonLine>| l.is_some_and(|l| l.us_mean > HEAVY[usize::from(l.server)].0 || l.max_us > HEAVY[usize::from(l.server)].1);
    let side = |l: Option<&ResmonLine>| match l {
        Some(l) => format!("{:.3} / {:.3}", l.us_mean / 1000.0, l.max_us as f32 / 1000.0),
        None => "-".to_owned(),
    };
    for (name, [client, server]) in per_name {
        let memory: u64 = client.iter().chain(server.iter()).map(|l| l.memory).sum();
        output.push((format!("{name:large$}  {:>23}  {:>23}  {:>6} {unit:>2}", side(client), side(server), memory / 1024), heavy(client) || heavy(server)));
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heavy_resource_is_marked_on_its_side() {
        let line = |resource: &str, server, us_mean, max_us| ResmonLine { resource: resource.into(), server, us_mean, max_us, total_us: 0, memory: 0, sent: 0, us_cleanup: 0, threads: 0, handlers: 0 };
        // 3 ms d'un coup : trop chez le joueur, rien au serveur.
        let all = [line("a", false, 20.0, 3_000), line("b", true, 20.0, 3_000), line("c", false, 600.0, 900), line("d", true, 3_000.0, 9_000), line("e", false, 100.0, 1_000)];
        let marks: Vec<bool> = marked(&all).into_iter().map(|(_, look)| look).collect();
        assert_eq!(marks, [false, true, false, true, true, false]);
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
