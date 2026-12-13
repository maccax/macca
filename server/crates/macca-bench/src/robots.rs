//! Les robots : des joueurs sans jeu, chacun sur un bout client de transport. Ils se présentent, vident leur file à
//! chaque tour, envoient des demandes (`bench:request`) et, pour une part, mesurent l'âge des événements datés.
//! Quelques fils se partagent les robots : le fil des scripts du serveur reste seul sur le sien.

use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use macca_resources::msgpack;
use macca_resources::transport::{Target, Message, Transport};
use macca_resources::value::ScriptValue;

use crate::stats::Histogram;
use crate::system::lua_clock;

/// Les phases du banc, lues par les fils des robots.
pub const WARMUP: u8 = 0;
pub const MEASURE: u8 = 1;
pub const END: u8 = 2;
/// Après la mesure : les robots vident encore leur file, sans plus rien compter.
pub const AFTER: u8 = 3;

/// Le nom de la demande d'un robot, et son poids sur le fil (le nom, hors charge).
const REQUEST: &str = "bench:request";

#[derive(Clone, Copy, Debug)]
pub struct RobotsSettings {
    /// Les demandes envoyées par chaque robot, par seconde (0 : aucune).
    pub requests_per_second: f64,
    /// La part des robots qui décodent et datent ce qu'ils reçoivent.
    pub listen_for_cent: usize,
    /// L'attente entre deux tours d'un fil de robots.
    pub period: Duration,
    pub threads: usize,
    /// Les premiers robots cessent de vider leur file pendant la mesure (un joueur figé) : leur file grandit.
    pub frozen: usize,
}

/// Ce que les robots et le banc partagent.
#[derive(Default)]
pub struct Shared {
    pub phase: AtomicU8,
    pub admitted: AtomicUsize,
    pub kicked: AtomicUsize,
    /// Le rang de chaque robot admis et le numéro que le serveur lui a donné, dans l'ordre des admissions.
    pub ids: Mutex<Vec<(usize, u32)>>,
}

struct Robot {
    link: Box<dyn Transport>,
    rank: usize,
    id: u32,
    listen: bool,
    frozen: bool,
    next: Option<Instant>,
    received_watch: u64,
    bytes: u64,
    sent: u64,
    sent_bytes: u64,
}

/// Ce qu'un fil de robots a relevé pendant la mesure.
pub struct Summary {
    /// L'âge des événements et des écritures datés, du script du serveur au robot, en microsecondes.
    pub ages_us: Vec<u64>,
    /// L'aller et retour d'une demande (robot, serveur, robot), en microsecondes.
    pub us_round_trips: Vec<u64>,
    /// Les messages trouvés dans la file d'un robot à un tour (les tours où il y en avait).
    pub queues: Histogram,
    /// Le temps réel entre deux tours du fil, en microsecondes.
    pub us_rounds: Vec<u64>,
    /// Par robot (hors robots figés), pendant la mesure : messages et octets reçus, messages et octets envoyés.
    pub per_robot: Vec<[u64; 4]>,
    /// Ce que les robots figés avaient en file à la fin de la mesure : messages et octets.
    pub frozen: Vec<(u64, u64)>,
    pub errors: u64,
    /// Des événements datés dont la date ne se lit pas, ou n'est pas sur la même horloge.
    pub unreadable: u64,
}

impl Summary {
    fn new() -> Summary {
        Summary {
            ages_us: Vec::new(),
            us_round_trips: Vec::new(),
            queues: Histogram::new(1 << 16),
            us_rounds: Vec::new(),
            per_robot: Vec::new(),
            frozen: Vec::new(),
            errors: 0,
            unreadable: 0,
        }
    }

    /// Réunit les bilans des fils.
    pub fn gather(summaries: Vec<Summary>) -> Summary {
        let mut all = Summary::new();
        for b in summaries {
            all.ages_us.extend(b.ages_us);
            all.us_round_trips.extend(b.us_round_trips);
            all.queues.add(&b.queues);
            all.us_rounds.extend(b.us_rounds);
            all.per_robot.extend(b.per_robot);
            all.frozen.extend(b.frozen);
            all.errors += b.errors;
            all.unreadable += b.unreadable;
        }
        all
    }
}

/// La date `os.clock()` portée en premier par un événement du banc, ou par le champ `t` d'une écriture d'état.
fn date(message: &Message) -> Option<f64> {
    match message {
        Message::Event { payload, .. } => msgpack::decode_arguments(payload).ok()?.first()?.as_float(),
        Message::State { payload, .. } => msgpack::decode(payload).ok()?.field("t")?.as_float(),
        _ => None,
    }
}

fn is_dated(message: &Message) -> bool {
    match message {
        Message::Event { name, .. } => name.starts_with("bench"),
        Message::State { key, .. } => key.starts_with("bench"),
        _ => false,
    }
}

impl Robot {
    fn introduce(&mut self) -> Result<(), String> {
        let rank = self.rank;
        self.link.send(
            Target::Server,
            Message::Arrival { name: format!("robot {rank}"), identifiers: vec![format!("bench:{rank}")] },
        )
    }

    fn receive(&mut self, message: Message, measure: bool, shared: &Shared, r: &RobotsSettings, b: &mut Summary) {
        if measure {
            self.received_watch += 1;
            self.bytes += message.weight() as u64;
        }
        match &message {
            Message::Welcome { id } => {
                self.id = *id;
                if r.requests_per_second > 0.0 {
                    // Les demandes des robots s'étalent sur la première seconde.
                    let offset = (self.rank % 1000) as f64 / 1000.0 / r.requests_per_second;
                    self.next = Some(Instant::now() + Duration::from_secs_f64(offset));
                }
                shared.admitted.fetch_add(1, Relaxed);
                shared.ids.lock().unwrap_or_else(|p| p.into_inner()).push((self.rank, *id));
            }
            Message::Kick { .. } => {
                shared.kicked.fetch_add(1, Relaxed);
            }
            m if measure && self.listen && is_dated(m) => match date(m) {
                Some(t) => {
                    let age = lua_clock() - t;
                    if !(-0.001..=60.0).contains(&age) {
                        b.unreadable += 1;
                    } else if matches!(m, Message::Event { name, .. } if &**name == "bench:reply") {
                        b.us_round_trips.push((age.max(0.0) * 1e6) as u64);
                    } else {
                        b.ages_us.push((age.max(0.0) * 1e6) as u64);
                    }
                }
                None => b.unreadable += 1,
            },
            _ => {}
        }
    }

    fn request(&mut self, now: Instant, measure: bool, r: &RobotsSettings, b: &mut Summary) {
        let Some(next) = self.next else { return };
        if self.id == 0 || now < next {
            return;
        }
        let step = Duration::from_secs_f64(1.0 / r.requests_per_second);
        // En retard d'un pas ou plus : on repart d'ici, sans rafale de rattrapage.
        self.next = Some(if next + step < now { now + step } else { next + step });
        let payload = match msgpack::encoder_arguments(&[ScriptValue::Float(lua_clock())]) {
            Ok(c) => c,
            Err(_) => {
                b.errors += 1;
                return;
            }
        };
        let weight = (REQUEST.len() + payload.len()) as u64;
        match self.link.send(Target::Server, Message::Event { name: Arc::from(REQUEST), payload: Arc::from(payload) }) {
            Ok(()) if measure => {
                self.sent += 1;
                self.sent_bytes += weight;
            }
            Ok(()) => {}
            Err(_) => b.errors += 1,
        }
    }
}

fn make_run(mut robots: Vec<Robot>, shared: Arc<Shared>, r: RobotsSettings) -> Summary {
    let mut b = Summary::new();
    // L'attente entre deux tours : une minuterie à haute résolution sous Windows, où l'horloge est grossière.
    #[cfg(windows)]
    let timer = crate::system::Timer::new();
    let wait = |d: Duration| {
        #[cfg(windows)]
        if let Some(m) = &timer {
            m.wait(d);
            return;
        }
        std::thread::sleep(d);
    };
    for robot in &mut robots {
        if robot.introduce().is_err() {
            b.errors += 1;
        }
    }
    let mut round_last = Instant::now();
    let mut before = WARMUP;
    loop {
        let phase = shared.phase.load(Relaxed);
        if phase == END {
            break;
        }
        let measure = phase == MEASURE;
        if measure && before != MEASURE {
            for robot in &mut robots {
                (robot.received_watch, robot.bytes, robot.sent, robot.sent_bytes) = (0, 0, 0, 0);
            }
        }
        before = phase;
        let now = Instant::now();
        if measure {
            b.us_rounds.push((now - round_last).as_micros() as u64);
        }
        round_last = now;
        for robot in &mut robots {
            // Un robot figé ne lit plus rien et n'envoie plus rien pendant la mesure.
            if measure && robot.frozen {
                continue;
            }
            let mut found = 0;
            while let Some((_, message)) = robot.link.receive() {
                found += 1;
                robot.receive(message, measure, &shared, &r, &mut b);
            }
            if measure && found > 0 {
                b.queues.note(found);
            }
            robot.request(now, measure, &r, &mut b);
        }
        wait(r.period);
    }
    // Ce que les robots figés ont laissé s'accumuler dans leur file.
    for robot in robots.iter_mut().filter(|r| r.frozen) {
        let (mut n, mut bytes) = (0, 0);
        while let Some((_, m)) = robot.link.receive() {
            n += 1;
            bytes += m.weight() as u64;
        }
        b.frozen.push((n, bytes));
    }
    b.per_robot =
        robots.iter().filter(|r| !r.frozen).map(|r| [r.received_watch, r.bytes, r.sent, r.sent_bytes]).collect();
    // Les liens se ferment ici : le serveur l'apprend comme un départ.
    drop(robots);
    b
}

/// Lance les robots, un lien chacun, répartis sur `r.threads` fils.
pub fn launch(links: Vec<Box<dyn Transport>>, shared: Arc<Shared>, r: RobotsSettings) -> Vec<JoinHandle<Summary>> {
    let threads = r.threads.max(1);
    let mut batches: Vec<Vec<Robot>> = (0..threads).map(|_| Vec::new()).collect();
    for (rank, link) in links.into_iter().enumerate() {
        batches[rank % threads].push(Robot {
            link,
            rank,
            id: 0,
            listen: rank % 100 < r.listen_for_cent,
            frozen: rank < r.frozen,
            next: None,
            received_watch: 0,
            bytes: 0,
            sent: 0,
            sent_bytes: 0,
        });
    }
    batches.into_iter()
        .enumerate()
        .map(|(i, batch)| {
            let p = shared.clone();
            std::thread::Builder::new()
                .name(format!("macca-bench-robots-{i}"))
                .spawn(move || make_run(batch, p, r))
                .expect("fil des robots")
        })
        .collect()
}
