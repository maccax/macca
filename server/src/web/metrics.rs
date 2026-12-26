//! Les mesures du serveur, pour Prometheus et Grafana : `/metrics`, au format texte de Prometheus. Sans `metrics_key` dans `secrets.cfg`, cette
//! page n'existe pas ; avec elle, elle ne répond qu'à cette clé. Des nombres et les noms des ressources, jamais rien d'un joueur. Rien ne se calcule tant que personne ne la lit.
use std::fmt::Write;
use std::time::Duration;

use macca_database::Activity;
use macca_network::{Traffic, VoicesDone};
use macca_resources::ResmonLine;
use macca_resources::server::{BOUNDS, LoadRead};

use super::process::Process;

pub const PATH: &str = "/metrics";
/// Dans `secrets.cfg`.
pub const KEY: &str = "metrics_key";
/// Plus courte, elle se devine.
pub const KEY_MIN: usize = 16;

/// Ce que la page montre, relevé quand on la lit.
#[derive(Default)]
pub struct Numbers {
    pub version: String,
    pub game_version: String,
    pub players: usize,
    pub waiting: usize,
    pub max_players: usize,
    pub resources: Vec<ResmonLine>,
    pub load: LoadRead,
    pub database: Activity,
    pub traffic: Traffic,
    /// Vide : les voix ne passent pas par ce serveur.
    pub voices: Option<VoicesDone>,
    /// L'aller et retour de chaque joueur, par son numéro.
    pub round_trips: Vec<(u32, Duration)>,
    pub process: Option<Process>,
}

pub struct Metrics {
    key: String,
    read: Box<dyn Fn() -> Numbers + Send + Sync>,
}

impl Metrics {
    pub fn new(key: &str, read: impl Fn() -> Numbers + Send + Sync + 'static) -> Metrics {
        Metrics { key: key.to_owned(), read: Box::new(read) }
    }

    /// `Authorization: Bearer <clé>`. Comparée en entier : le temps de la réponse ne dit pas combien de lettres sont justes.
    pub fn opens(&self, given: Option<&str>) -> bool {
        let given = given.and_then(|v| v.split_once(' ')).filter(|(kind, _)| kind.eq_ignore_ascii_case("bearer")).map_or("", |(_, key)| key.trim());
        given.len() == self.key.len() && given.bytes().zip(self.key.bytes()).fold(0, |all, (a, b)| all | (a ^ b)) == 0
    }

    pub fn page(&self) -> String {
        page(&(self.read)())
    }
}

/// Une valeur d'étiquette : ce que le format protège.
fn label(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

#[derive(Default)]
struct Page(String);

impl Page {
    /// Une mesure et ses lignes : (étiquettes entre accolades ou rien, valeur).
    fn add(&mut self, name: &str, kind: &str, help: &str, lines: impl IntoIterator<Item = (String, f64)>) {
        let _ = writeln!(self.0, "# HELP {name} {help}\n# TYPE {name} {kind}");
        for (labels, value) in lines {
            let _ = writeln!(self.0, "{name}{labels} {value}");
        }
    }

    fn one(&mut self, name: &str, kind: &str, help: &str, value: f64) {
        self.add(name, kind, help, [(String::new(), value)]);
    }

    /// Un histogramme : chaque borne compte tout ce qui est en dessous d'elle.
    fn histogram(&mut self, name: &str, help: &str, bounds: &[u64], counts: &[u64], sum: Duration) {
        let _ = writeln!(self.0, "# HELP {name} {help}\n# TYPE {name} histogram");
        let mut under = 0;
        for (i, n) in counts.iter().enumerate() {
            under += n;
            let bound = bounds.get(i).map_or("+Inf".to_owned(), |us| (*us as f64 / 1e6).to_string());
            let _ = writeln!(self.0, "{name}_bucket{{le=\"{bound}\"}} {under}");
        }
        let _ = writeln!(self.0, "{name}_sum {}\n{name}_count {under}", sum.as_secs_f64());
    }
}

/// La valeur sous laquelle tombe cette part des mesures, rangées.
fn share(sorted: &[Duration], part: f64) -> f64 {
    let rank = ((sorted.len() as f64 * part).ceil() as usize).clamp(1, sorted.len().max(1)) - 1;
    sorted.get(rank).map_or(0.0, Duration::as_secs_f64)
}

pub fn page(n: &Numbers) -> String {
    let mut p = Page::default();
    let info = format!("{{version=\"{}\",game_version=\"{}\"}}", label(&n.version), label(&n.game_version));
    p.add("macca_info", "gauge", "The versions of this server.", [(info, 1.0)]);
    p.one("macca_players", "gauge", "Players on the server.", n.players as f64);
    p.one("macca_players_max", "gauge", "Its slots.", n.max_players as f64);
    p.one("macca_players_waiting", "gauge", "Players waiting at the door: for a slot, or for a resource to let them in.", n.waiting as f64);

    p.one("macca_scripts_busy_seconds_total", "counter", "Time the scripts thread has worked. Its rate is the share of this thread in use: at 1, the server is full.", n.load.busy.as_secs_f64());
    p.histogram("macca_tick_seconds", "How long each tick of the scripts lasted.", &BOUNDS, &n.load.ticks, n.load.ticks_time);
    p.one("macca_ticks_late_total", "counter", "Ticks that started more than 150 ms late: every player felt them.", n.load.late as f64);

    let per_resource = |value: fn(&ResmonLine) -> f64| n.resources.iter().map(move |r| (format!("{{resource=\"{}\"}}", label(&r.resource)), value(r))).collect::<Vec<_>>();
    p.add("macca_resource_seconds_total", "counter", "Time each resource has taken on the scripts thread.", per_resource(|r| r.total_us as f64 / 1e6));
    p.add("macca_resource_memory_bytes", "gauge", "Memory of the scripts of each resource.", per_resource(|r| r.memory as f64));
    p.add("macca_resource_sent_bytes_total", "counter", "Bytes the events and states of each resource sent to the players, once per player.", per_resource(|r| r.sent as f64));

    p.one("macca_database_queries_total", "counter", "Database requests finished.", n.database.done as f64);
    p.one("macca_database_seconds_total", "counter", "Time they took, without the wait.", n.database.took.as_secs_f64());
    p.one("macca_database_slow_total", "counter", "Those that took 200 ms or more.", n.database.slow as f64);
    p.one("macca_database_waiting", "gauge", "Requests waiting for an answer.", n.database.waiting as f64);

    let ways = [("sent", n.traffic.sent), ("received", n.traffic.received)];
    p.add("macca_network_bytes_total", "counter", "Bytes of the game connection, both ways.", ways.map(|(way, v)| (format!("{{way=\"{way}\"}}"), v as f64)));
    p.one("macca_network_packets_total", "counter", "Packets sent to the players.", n.traffic.sent_packets as f64);
    p.one("macca_network_packets_lost_total", "counter", "Those lost on the way.", n.traffic.lost_packets as f64);
    p.one("macca_files_web_bytes_total", "counter", "Bytes of files downloaded before entering, through the port of the game or over the web.", n.traffic.web as f64);
    let mut trips: Vec<Duration> = n.round_trips.iter().map(|(_, trip)| *trip).collect();
    trips.sort_unstable();
    // Sans joueur, pas de ligne : un zéro ferait croire à un réseau parfait.
    let quantiles = [0.5, 0.95].into_iter().filter(|_| !trips.is_empty()).map(|q| (format!("{{quantile=\"{q}\"}}"), share(&trips, q)));
    p.add("macca_network_round_trip_seconds", "gauge", "Round trip of the players: half of them, and 95 % of them, are under it.", quantiles);

    if let Some((voices, busy)) = &n.voices {
        p.one("macca_voice_received_total", "counter", "Pieces of voice received from the players, 20 ms each: 50 a second for each one who talks.", voices.received as f64);
        p.one("macca_voice_refused_total", "counter", "Those refused: a silenced player, or too many at once.", voices.refused as f64);
        p.one("macca_voice_sent_total", "counter", "Pieces of voice sent to those who hear them: a voice heard by ten players counts ten times.", voices.voices as f64);
        p.one("macca_voice_sent_bytes_total", "counter", "Their bytes, already in macca_network_bytes_total.", voices.bytes as f64);
        p.one("macca_voice_busy_seconds_total", "counter", "Time the thread of the voices has worked. Its rate is its share of one core.", busy.as_secs_f64());
    }

    if let Some(m) = &n.process {
        // Les noms que tout tableau de bord connaît.
        p.one("process_cpu_seconds_total", "counter", "Processor time of the whole server.", m.cpu.as_secs_f64());
        p.one("process_resident_memory_bytes", "gauge", "Memory of the whole server.", m.memory as f64);
        p.one("process_start_time_seconds", "gauge", "When it started, in seconds since 1970.", m.started);
    }
    p.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers() -> Numbers {
        let resource = |name: &str, total_us, memory| ResmonLine {
            resource: name.into(),
            server: true,
            us_mean: 0.0,
            max_us: 0,
            total_us,
            memory,
            sent: total_us / 2,
            errors: 0,
            us_cleanup: 0,
            threads: 0,
            handlers: 0,
        };
        let mut ticks = [0; BOUNDS.len() + 1];
        (ticks[0], ticks[2], ticks[BOUNDS.len()]) = (90, 9, 1);
        Numbers {
            version: "0.6.2".into(),
            game_version: "dev".into(),
            players: 3,
            max_players: 64,
            resources: vec![resource("macca-world", 2_500_000, 4096), resource("à \"moi\"\\", 1, 2)],
            load: LoadRead { busy: Duration::from_millis(1500), ticks, ticks_time: Duration::from_millis(400), late: 1 },
            database: Activity { done: 7, took: Duration::from_millis(35), slow: 1, waiting: 2 },
            traffic: Traffic { sent: 10, received: 20, sent_packets: 5, lost_packets: 1, web: 30, files: 4 },
            round_trips: [30, 10, 20].map(|ms| (ms as u32, Duration::from_millis(ms))).to_vec(),
            process: Some(Process { cpu: Duration::from_secs(12), memory: 1 << 20, started: 1_798_000_000.0 }),
            voices: Some((macca_voice::relay::Count { received: 100, refused: 1, batches: 90, voices: 400, bytes: 28_800 }, Duration::from_millis(250))),
            ..Numbers::default()
        }
    }

    /// Le format de Prometheus, ligne à ligne : une aide et un genre par mesure, avant ses valeurs ; un histogramme cumulé, fini par +Inf.
    #[test]
    fn the_page_is_what_prometheus_reads() {
        let page = page(&numbers());
        let (mut known, mut last) = (Vec::new(), String::new());
        for line in page.lines() {
            if let Some(rest) = line.strip_prefix("# HELP ") {
                last = rest.split(' ').next().unwrap().to_owned();
                assert!(!known.contains(&last), "{last} deux fois");
                known.push(last.clone());
            } else if let Some(rest) = line.strip_prefix("# TYPE ") {
                assert_eq!(rest.split(' ').next(), Some(last.as_str()));
            } else {
                let (name, value) = line.rsplit_once(' ').unwrap();
                assert!(name.starts_with(&last) && value.parse::<f64>().is_ok_and(f64::is_finite), "{line}");
            }
        }
        for line in [
            r#"macca_info{version="0.6.2",game_version="dev"} 1"#,
            "macca_players 3",
            "macca_scripts_busy_seconds_total 1.5",
            r#"macca_tick_seconds_bucket{le="0.001"} 90"#,
            r#"macca_tick_seconds_bucket{le="0.004"} 99"#,
            r#"macca_tick_seconds_bucket{le="0.25"} 99"#,
            r#"macca_tick_seconds_bucket{le="+Inf"} 100"#,
            "macca_tick_seconds_count 100",
            r#"macca_resource_seconds_total{resource="macca-world"} 2.5"#,
            r#"macca_resource_memory_bytes{resource="à \"moi\"\\"} 2"#,
            r#"macca_resource_sent_bytes_total{resource="macca-world"} 1250000"#,
            r#"macca_network_bytes_total{way="received"} 20"#,
            r#"macca_network_round_trip_seconds{quantile="0.5"} 0.02"#,
            r#"macca_network_round_trip_seconds{quantile="0.95"} 0.03"#,
            "process_resident_memory_bytes 1048576",
            "macca_voice_sent_total 400",
            "macca_voice_busy_seconds_total 0.25",
        ] {
            assert!(page.lines().any(|l| l == line), "{line}\n{page}");
        }
        let empty = super::page(&Numbers::default());
        assert!(!empty.contains("quantile") && !empty.contains("process_") && !empty.contains("voice"), "rien d'inventé : {empty}");
    }

    #[test]
    fn only_its_key_opens_it() {
        let m = Metrics::new("une clé assez longue", Numbers::default);
        assert!(m.opens(Some("Bearer une clé assez longue")) && m.opens(Some("bearer une clé assez longue ")));
        for given in [None, Some(""), Some("Bearer "), Some("Bearer une clé assez longuf"), Some("Bearer une"), Some("Basic une clé assez longue"), Some("une clé assez longue")] {
            assert!(!m.opens(given), "{given:?}");
        }
    }

    /// Un gros serveur : 800 ressources, 1000 joueurs. `cargo test --release -p macca-server a_big_page -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn a_big_page_is_cheap() {
        let mut n = numbers();
        n.resources = (0..800).map(|i| ResmonLine { resource: format!("resource-{i}"), ..n.resources[0].clone() }).collect();
        n.round_trips = (0..1000).map(|i| (i as u32, Duration::from_micros(i * 97 % 90_000))).collect();
        let since = std::time::Instant::now();
        let size = (0..100).map(|_| page(&n).len()).max().unwrap();
        println!("page de {} Ko en {:.2} ms", size / 1024, since.elapsed().as_secs_f64() * 10.0);
    }
}
