//! Un mauvais réseau pour les essais : un relais UDP sur 127.0.0.1 entre un joueur et le serveur, qui retarde, perd,
//! désordonne et peut couper les paquets de chaque sens. Le retard dérive lentement entre deux bornes, plus une gigue ;
//! le hasard part d'une graine, et rien ne touche au réseau du PC.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use tokio::net::UdpSocket;
use tokio::sync::Notify;

/// Un sens d'une liaison.
#[derive(Clone, Copy, Debug)]
pub struct Profile {
    /// Le retard du sens dérive entre ces deux bornes.
    pub min_delay: Duration,
    pub max_delay: Duration,
    /// Une gigue tirée pour chaque paquet, de zéro à cette valeur, en plus.
    pub jitter: Duration,
    /// La part des paquets perdus (0,05 : 5 %).
    pub losses: f64,
    /// La part des paquets retenus de `delay_disorder` en plus : ceux d'après les doublent.
    pub disorder: f64,
    pub delay_disorder: Duration,
}

impl Profile {
    /// Aucun défaut : le relais passe tout, tout de suite.
    pub const PERFECT: Profile = Profile {
        min_delay: Duration::ZERO,
        max_delay: Duration::ZERO,
        jitter: Duration::ZERO,
        losses: 0.0,
        disorder: 0.0,
        delay_disorder: Duration::ZERO,
    };

    /// Un sens d'une liaison dont l'aller-retour va de `min` à `max` (la moitié dans chaque sens), avec ces pertes et
    /// ce désordre.
    pub fn half(min_round_trip: Duration, max_round_trip: Duration, losses: f64, disorder: f64) -> Profile {
        Profile {
            min_delay: min_round_trip / 2,
            max_delay: max_round_trip / 2,
            jitter: Duration::from_millis(4),
            losses,
            disorder,
            delay_disorder: Duration::from_millis(40),
        }
    }
}

/// Ce que le relais a fait des paquets, dans les deux sens.
#[derive(Clone, Copy, Debug, Default)]
pub struct RelayCounters {
    pub passes: u64,
    /// Pertes aléatoires et éventuels refus pour saturation ou taille excessive.
    pub lost: u64,
    pub unordered: u64,
    pub cuts: u64,
}

#[derive(Default)]
struct State {
    cut: AtomicBool,
    max_payload: AtomicU64,
    oversized: AtomicU64,
    limit: Option<Arc<Limited>>,
    /// Entre la décision de transmettre et le retard simulé, dans chaque sens.
    upstream: AtomicU64,
    downstream: AtomicU64,
    // Tout ce que les prises reçoivent, même pendant une coupure.
    sent_up: AtomicU64,
    sent_down: AtomicU64,
    passes: AtomicU64,
    lost: AtomicU64,
    unordered: AtomicU64,
    cuts: AtomicU64,
}

impl State {
    fn packet(&self, from_player: bool, bytes: usize) -> bool {
        let counter = if from_player { &self.sent_up } else { &self.sent_down };
        counter.fetch_add(bytes as u64, Relaxed);
        self.accepts(bytes)
    }

    fn accepts(&self, bytes: usize) -> bool {
        if self.cut.load(Relaxed) {
            self.cuts.fetch_add(1, Relaxed);
            return false;
        }
        let limit = self.max_payload.load(Relaxed);
        if limit != 0 && bytes as u64 > limit {
            self.oversized.fetch_add(1, Relaxed);
            self.lost.fetch_add(1, Relaxed);
            return false;
        }
        true
    }
}

/// Un relais lancé : il vit jusqu'à ce qu'on le lâche.
pub struct Relay {
    address: SocketAddr,
    state: Arc<State>,
    runtime: Option<tokio::runtime::Runtime>,
}

impl Relay {
    /// Lance un relais vers ce serveur : `go` pour les paquets du joueur au serveur, `return_path` pour l'autre sens.
    pub fn launch(server: SocketAddr, go: Profile, return_path: Profile, seed: u64) -> io::Result<Relay> {
        Relay::launch_on(([127, 0, 0, 1], 0).into(), server, go, return_path, seed)
    }

    /// Tous les joueurs se partagent le débit de retour en octets de charge UDP par seconde.
    /// La file borne les octets restant à transmettre, paquet en cours inclus. Après la
    /// transmission, le profil de retour détermine la propagation, le désordre et les pertes.
    pub fn launch_limited(
        server: SocketAddr,
        go: Profile,
        return_path: Profile,
        seed: u64,
        bytes_per_second: u64,
        queue_bytes: usize,
    ) -> io::Result<Relay> {
        let limit = Limited::new(bytes_per_second, queue_bytes, return_path)?;
        Self::start(([127, 0, 0, 1], 0).into(), server, go, return_path, seed, Some(Arc::new(limit)))
    }

    /// Le même, à l'écoute sur ce port de la boucle locale (le relais d'essai, pour le vrai
    /// jeu). Une autre adresse que la boucle locale est refusée : rien ne s'ouvre sur le réseau du PC.
    pub fn launch_on(listen: SocketAddr, server: SocketAddr, go: Profile, return_path: Profile, seed: u64) -> io::Result<Relay> {
        Self::start(listen, server, go, return_path, seed, None)
    }

    fn start(
        listen: SocketAddr,
        server: SocketAddr,
        go: Profile,
        return_path: Profile,
        seed: u64,
        limit: Option<Arc<Limited>>,
    ) -> io::Result<Relay> {
        if !listen.ip().is_loopback() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "the test relay only listens on this PC (127.0.0.1)"));
        }
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .thread_name("macca-relais")
            .enable_all()
            .build()?;
        let listen = std::net::UdpSocket::bind(listen)?;
        listen.set_nonblocking(true)?;
        let address = listen.local_addr()?;
        let listen = {
            let _in = runtime.enter();
            Arc::new(UdpSocket::from_std(listen)?)
        };
        if let Some(link) = &limit {
            runtime.spawn(link.clone().deliver(listen.clone()));
        }
        let state = Arc::new(State { limit, ..State::default() });
        runtime.spawn(go_at_server(listen, server, go, return_path, seed, state.clone()));
        Ok(Relay { address, state, runtime: Some(runtime) })
    }

    /// L'adresse où le joueur se connecte (au lieu du serveur).
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// Coupe la liaison (tout est jeté, dans les deux sens), ou la rétablit.
    pub fn cut(&self, cut: bool) {
        self.state.cut.store(cut, Relaxed);
    }

    /// Charge UDP maximale du chemin simulé dans les deux sens. Zéro désactive la limite.
    pub fn set_max_payload(&self, bytes: u16) {
        self.state.max_payload.store(u64::from(bytes), Relaxed);
    }

    /// Paquets trop grands depuis le début, sondes comprises. Inclus dans les pertes.
    pub fn oversized(&self) -> u64 {
        self.state.oversized.load(Relaxed)
    }

    pub fn counters(&self) -> RelayCounters {
        let e = &self.state;
        RelayCounters {
            passes: e.passes.load(Relaxed),
            lost: e.lost.load(Relaxed),
            unordered: e.unordered.load(Relaxed),
            cuts: e.cuts.load(Relaxed),
        }
    }

    /// Paquets acceptés par le relais, joueur vers serveur puis serveur vers joueur.
    /// Comprend les acquittements et sondes. Le relais ne connaît pas le contenu QUIC.
    pub fn directions(&self) -> [u64; 2] {
        [self.state.upstream.load(Relaxed), self.state.downstream.load(Relaxed)]
    }

    /// Octets de charge UDP reçus avant filtrage, du joueur puis du serveur.
    pub fn offered_bytes(&self) -> [u64; 2] {
        [self.state.sent_up.load(Relaxed), self.state.sent_down.load(Relaxed)]
    }

    /// Octets admis au retour avant perte aléatoire, paquets refusés pour saturation
    /// (transmission ou stockage des livraisons), attente maximale avant le premier
    /// octet en µs (arrondie au supérieur). Trois zéros sans limite.
    pub fn limits(&self) -> (u64, u64, u64) {
        let Some(link) = &self.state.limit else { return (0, 0, 0) };
        let line = link.line.lock().unwrap();
        (line.bytes, line.drops, line.max_wait_us)
    }
}

impl Drop for Relay {
    fn drop(&mut self) {
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}

/// Le tirage d'un sens : le hasard, et le retard qui dérive.
struct Draw {
    random: u64,
    profile: Profile,
    /// Le segment de la dérive : de (t0, d0) à (t1, d1).
    t0: Instant,
    d0: Duration,
    t1: Instant,
    d1: Duration,
}

/// Le pas de la dérive : un point nouveau toutes les deux secondes.
const DRIFT_STEP: Duration = Duration::from_secs(2);

impl Draw {
    fn new(seed: u64, profile: Profile) -> Draw {
        let now = Instant::now();
        let mut t = Draw { random: seed, profile, t0: now, d0: Duration::ZERO, t1: now, d1: Duration::ZERO };
        t.d0 = t.random_delay();
        t.d1 = t.random_delay();
        t.t1 = now + DRIFT_STEP;
        t
    }

    fn next(&mut self) -> u64 {
        self.random = self.random.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let x = self.random;
        (x ^ (x >> 33)).wrapping_mul(0xff51afd7ed558ccd) ^ (x >> 29)
    }

    /// Un réel dans [0, 1).
    fn float(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn random_delay(&mut self) -> Duration {
        let (min, max) = (self.profile.min_delay, self.profile.max_delay.max(self.profile.min_delay));
        min + (max - min).mul_f64(self.float())
    }

    fn slow_delay(&mut self, now: Instant) -> Duration {
        while now >= self.t1 {
            self.t0 = self.t1;
            self.d0 = self.d1;
            self.t1 = self.t0 + DRIFT_STEP;
            self.d1 = self.random_delay();
        }
        let part = (now - self.t0).as_secs_f64() / DRIFT_STEP.as_secs_f64();
        let (d0, d1) = (self.d0.as_secs_f64(), self.d1.as_secs_f64());
        Duration::from_secs_f64((d0 + (d1 - d0) * part).max(0.0))
    }

    /// Quand ce paquet arrive ; `None` : il est perdu.
    fn arrival(&mut self, now: Instant, state: &State) -> Option<Instant> {
        if self.float() < self.profile.losses {
            state.lost.fetch_add(1, Relaxed);
            return None;
        }
        let mut delay = self.slow_delay(now) + self.profile.jitter.mul_f64(self.float());
        if self.float() < self.profile.disorder {
            delay += self.profile.delay_disorder;
            state.unordered.fetch_add(1, Relaxed);
        }
        Some(now + delay)
    }
}

/// Une seule file de transmission pour toutes les prises de retour.
struct Limited {
    line: Mutex<Line>,
    wake: Notify,
}

const BILLION: u128 = 1_000_000_000;
type Delivery = Reverse<(Instant, u64, SocketAddr, Vec<u8>)>;

struct Line {
    rate: u128,
    capacity: u128,
    debt: u128,
    last: Instant,
    bytes: u64,
    drops: u64,
    max_wait_us: u64,
    // En attente de livraison, y compris pendant la propagation.
    pending: BinaryHeap<Delivery>,
    order: u64,
    held: u128,
    max_held: u128,
}

impl Line {
    /// Travail restant en milliardièmes d'octet. Seule la date de sortie est
    /// arrondie, pour ne pas ajouter une fraction de temps à chaque paquet.
    fn reserve(&mut self, now: Instant, size: usize) -> Option<Duration> {
        let elapsed = now.saturating_duration_since(self.last).as_nanos();
        self.last = self.last.max(now);
        self.debt = self.debt.saturating_sub(elapsed.saturating_mul(self.rate));
        let total = self.debt + size as u128 * BILLION;
        if total > self.capacity || self.held + size.max(1) as u128 > self.max_held {
            self.drops = self.drops.saturating_add(1);
            return None;
        }
        let wait_us = self.debt.div_ceil(self.rate * 1_000).min(u128::from(u64::MAX));
        self.max_wait_us = self.max_wait_us.max(wait_us as u64);
        self.bytes = self.bytes.saturating_add(size as u64);
        self.debt = total;
        let ns = total.div_ceil(self.rate);
        Some(Duration::new((ns / BILLION) as u64, (ns % BILLION) as u32))
    }

    fn due(&mut self, now: Instant) -> Result<(SocketAddr, Vec<u8>), Option<Instant>> {
        let Some(Reverse((at, ..))) = self.pending.peek() else { return Err(None) };
        if *at > now {
            return Err(Some(*at));
        }
        let Reverse((_, _, player, packet)) = self.pending.pop().unwrap();
        self.held -= packet.len().max(1) as u128;
        Ok((player, packet))
    }
}

impl Limited {
    fn new(rate: u64, capacity: usize, profile: Profile) -> io::Result<Self> {
        if rate == 0 || capacity == 0 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "zero return rate or queue size"));
        }
        let rate = u128::from(rate);
        let propagation = profile
            .min_delay
            .max(profile.max_delay)
            .saturating_add(profile.jitter)
            .saturating_add(profile.delay_disorder);
        // Borner aussi la mémoire si les réveils tardent. Une file en transmission,
        // une de marge pour le paquet entamé et les octets en propagation.
        let max_held = 2 * capacity as u128 + propagation.as_nanos().saturating_mul(rate).div_ceil(BILLION);
        let line = Line {
            rate,
            capacity: capacity as u128 * BILLION,
            debt: 0,
            last: Instant::now(),
            bytes: 0,
            drops: 0,
            max_wait_us: 0,
            pending: BinaryHeap::new(),
            order: 0,
            held: 0,
            max_held,
        };
        Ok(Self { line: Mutex::new(line), wake: Notify::new() })
    }

    fn schedule(&self, now: Instant, player: SocketAddr, packet: &[u8], draw: &mut Draw, state: &State) -> bool {
        let mut line = self.line.lock().unwrap();
        let Some(delay) = line.reserve(now, packet.len()) else {
            state.lost.fetch_add(1, Relaxed);
            return false;
        };
        let Some(arrival) = draw.arrival(now, state).and_then(|at| at.checked_add(delay)) else { return false };
        let earlier = line.pending.peek().is_none_or(|Reverse((at, ..))| arrival < *at);
        let order = line.order;
        line.order = order.wrapping_add(1);
        line.held += packet.len().max(1) as u128;
        line.pending.push(Reverse((arrival, order, player, packet.to_vec())));
        if earlier {
            self.wake.notify_one();
        }
        true
    }

    /// Un seul réveil pour les paquets dus ensemble. À date égale, garder l'ordre
    /// d'admission même quand la résolution du minuteur dépasse le temps d'un paquet.
    async fn deliver(self: Arc<Self>, listen: Arc<UdpSocket>) {
        loop {
            let due = self.line.lock().unwrap().due(Instant::now());
            match due {
                Ok((player, packet)) => {
                    let _ = listen.send_to(&packet, player).await;
                }
                Err(Some(at)) => tokio::select! {
                    _ = tokio::time::sleep_until(at.into()) => (),
                    _ = self.wake.notified() => (),
                },
                Err(None) => self.wake.notified().await,
            }
        }
    }
}

/// Fait suivre un paquet à son heure d'arrivée.
fn ship(socket: Arc<UdpSocket>, packet: Vec<u8>, to: Option<SocketAddr>, arrival: Instant) {
    tokio::spawn(async move {
        tokio::time::sleep_until(tokio::time::Instant::from_std(arrival)).await;
        let _ = match to {
            Some(address) => socket.send_to(&packet, address).await,
            None => socket.send(&packet).await,
        };
    });
}

/// Les paquets des joueurs vers le serveur : chaque joueur (par son adresse) a sa prise vers le serveur.
async fn go_at_server(listen: Arc<UdpSocket>, server: SocketAddr, go: Profile, return_path: Profile, seed: u64, state: Arc<State>) {
    let mut draw = Draw::new(seed, go);
    let mut sockets: HashMap<SocketAddr, Arc<UdpSocket>> = HashMap::new();
    let mut buffer = vec![0u8; 65536];
    loop {
        let (n, player) = match listen.recv_from(&mut buffer).await {
            Ok(received) => received,
            // (Sous Windows, un paquet envoyé vers une prise fermée revient en erreur à la lecture suivante.)
            Err(_) => continue,
        };
        let socket = match sockets.get(&player) {
            Some(p) => p.clone(),
            None => {
                let Ok(p) = UdpSocket::bind("127.0.0.1:0").await else { continue };
                if p.connect(server).await.is_err() {
                    continue;
                }
                let p = Arc::new(p);
                let return_seed = seed ^ (0x9e37_79b9_7f4a_7c15u64.wrapping_mul(sockets.len() as u64 + 1));
                tokio::spawn(return_at_player(p.clone(), listen.clone(), player, return_path, return_seed, state.clone()));
                sockets.insert(player, p.clone());
                p
            }
        };
        if !state.packet(true, n) { continue; }
        if let Some(arrival) = draw.arrival(Instant::now(), &state) {
            state.passes.fetch_add(1, Relaxed);
            state.upstream.fetch_add(1, Relaxed);
            ship(socket, buffer[..n].to_vec(), None, arrival);
        }
    }
}

/// Les paquets du serveur vers un joueur.
async fn return_at_player(socket: Arc<UdpSocket>, listen: Arc<UdpSocket>, player: SocketAddr, profile: Profile, seed: u64, state: Arc<State>) {
    let mut draw = Draw::new(seed, profile);
    let mut buffer = vec![0u8; 65536];
    loop {
        let n = match socket.recv(&mut buffer).await {
            Ok(n) => n,
            Err(_) => continue,
        };
        if !state.packet(false, n) { continue; }
        if let Some(link) = &state.limit {
            if link.schedule(Instant::now(), player, &buffer[..n], &mut draw, &state) {
                state.passes.fetch_add(1, Relaxed);
                state.downstream.fetch_add(1, Relaxed);
            }
        } else if let Some(arrival) = draw.arrival(Instant::now(), &state) {
            state.passes.fetch_add(1, Relaxed);
            state.downstream.fetch_add(1, Relaxed);
            ship(listen.clone(), buffer[..n].to_vec(), Some(player), arrival);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_payload_limit_counts_only_oversized_udp_packets_outside_cuts() {
        let state = State::default();
        assert!(state.accepts(1400));
        state.max_payload.store(1200, Relaxed);
        assert!(state.accepts(1200));
        assert!(!state.accepts(1201));
        state.cut.store(true, Relaxed);
        assert!(!state.accepts(1400));
        assert_eq!(state.cuts.load(Relaxed), 1);
        assert_eq!(state.lost.load(Relaxed), 1);
        assert_eq!(state.oversized.load(Relaxed), 1);
    }

    fn without_socket(limit: Option<Limited>) -> Relay {
        Relay {
            address: ([127, 0, 0, 1], 0).into(),
            state: Arc::new(State { limit: limit.map(Arc::new), ..State::default() }),
            runtime: None,
        }
    }

    #[test]
    fn offered_bytes_count_both_directions_including_drops() {
        let relay = without_socket(None);
        assert!(relay.state.packet(true, 430));
        relay.cut(true);
        assert!(!relay.state.packet(true, 156));
        assert!(!relay.state.packet(false, 1400));
        relay.cut(false);
        assert!(relay.state.packet(false, 215));
        assert_eq!(relay.offered_bytes(), [586, 1615]);
        assert_eq!(relay.counters().cuts, 2);
    }

    #[test]
    fn limited_return_shares_one_queue_and_adds_propagation_after_serialization() {
        let ms = Duration::from_millis;
        let profile = Profile { min_delay: ms(50), max_delay: ms(50), ..Profile::PERFECT };
        let relay = without_socket(Some(Limited::new(10_000, 3_000, profile).unwrap()));
        let link = relay.state.limit.as_ref().unwrap();
        let a = ([127, 0, 0, 1], 10).into();
        let b = ([127, 0, 0, 1], 11).into();
        let mut first = Draw::new(42, profile);
        let mut other = Draw::new(43, profile);
        let t = Instant::now();
        assert!(link.schedule(t, a, &[1; 1_200], &mut first, &relay.state));
        assert!(link.schedule(t, b, &[2; 1_800], &mut other, &relay.state));
        assert_eq!(relay.limits(), (3_000, 0, 120_000));
        assert!(!link.schedule(t, a, &[3], &mut first, &relay.state));
        // Après 49 ms il reste 2 510 octets, après 50 ms exactement 2 500.
        assert!(!link.schedule(t + ms(49), a, &[4; 500], &mut first, &relay.state));
        assert!(link.schedule(t + ms(50), a, &[5; 500], &mut first, &relay.state));
        assert_eq!(relay.limits(), (3_500, 2, 250_000));
        assert_eq!(relay.counters().lost, 2);
        let mut line = link.line.lock().unwrap();
        assert_eq!(line.due(t + ms(169)), Err(Some(t + ms(170))));
        assert_eq!(line.due(t + ms(170)), Ok((a, vec![1; 1_200])));
        assert_eq!(line.due(t + ms(349)), Err(Some(t + ms(350))));
        assert_eq!(line.due(t + ms(350)), Ok((b, vec![2; 1_800])));
        assert_eq!(line.due(t + ms(400)), Ok((a, vec![5; 500])));
        assert_eq!(line.due(t + ms(400)), Err(None));
        assert_eq!(line.held, 0);
    }

    #[test]
    fn limited_return_preserves_fractional_bytes_and_has_no_idle_credit() {
        let link = Limited::new(3, 3, Profile::PERFECT).unwrap();
        let mut line = link.line.lock().unwrap();
        let t = Instant::now();
        assert_eq!(line.reserve(t, 4), None);
        assert_eq!(line.reserve(t, 1), Some(Duration::from_nanos(333_333_334)));
        assert_eq!(line.reserve(t, 1), Some(Duration::from_nanos(666_666_667)));
        assert_eq!(line.reserve(t, 1), Some(Duration::from_secs(1)));
        assert_eq!(line.reserve(t + Duration::from_micros(333_333), 1), None);
        assert_eq!(line.reserve(t + Duration::from_micros(333_334), 1), Some(Duration::from_nanos(999_999_334)));
        assert_eq!(line.reserve(t + Duration::from_secs(30), 3), Some(Duration::from_secs(1)));
        assert_eq!((line.bytes, line.drops, line.max_wait_us), (7, 2, 666_667));
    }

    #[test]
    fn limited_return_distinguishes_a_full_queue_from_a_lost_packet() {
        let profile = Profile { losses: 1.0, ..Profile::PERFECT };
        let relay = without_socket(Some(Limited::new(1_000, 100, profile).unwrap()));
        let link = relay.state.limit.as_ref().unwrap();
        let mut draw = Draw::new(1, profile);
        let t = Instant::now();
        assert!(!link.schedule(t, relay.address(), &[1; 100], &mut draw, &relay.state));
        assert!(!link.schedule(t, relay.address(), &[2], &mut draw, &relay.state));
        assert_eq!(relay.counters().lost, 2);
        assert_eq!(relay.limits(), (100, 1, 0));
        assert!(link.line.lock().unwrap().pending.is_empty());
    }

    #[test]
    fn limited_return_bounds_pending_packets_and_keeps_equal_deadlines_in_order() {
        let relay = without_socket(Some(Limited::new(u64::MAX, 2, Profile::PERFECT).unwrap()));
        let link = relay.state.limit.as_ref().unwrap();
        let mut draw = Draw::new(1, Profile::PERFECT);
        let t = Instant::now();
        let player = relay.address();
        // Les deux paquets ont la même échéance à la nanoseconde près.
        assert!(link.schedule(t, player, &[4], &mut draw, &relay.state));
        assert!(link.schedule(t, player, &[3], &mut draw, &relay.state));
        let later = t + Duration::from_millis(1);
        assert!(link.schedule(later, player, &[2, 2], &mut draw, &relay.state));
        let end = later + Duration::from_millis(1);
        assert!(!link.schedule(end, player, &[1], &mut draw, &relay.state));
        assert_eq!(relay.limits(), (4, 1, 1));
        let mut line = link.line.lock().unwrap();
        assert_eq!(line.due(end), Ok((player, vec![4])));
        assert_eq!(line.due(end), Ok((player, vec![3])));
        assert_eq!(line.due(end), Ok((player, vec![2, 2])));
        assert_eq!(line.held, 0);
    }

    #[test]
    fn limited_return_rejects_zero_limits_and_is_optional() {
        for (rate, queue) in [(0, 100), (100, 0)] {
            let result = Limited::new(rate, queue, Profile::PERFECT);
            assert!(result.is_err_and(|e| e.kind() == io::ErrorKind::InvalidInput));
        }
        assert_eq!(without_socket(None).limits(), (0, 0, 0));
    }

    #[test]
    fn draw_holds_its_bounds_and_its_parts() {
        let profile = Profile::half(Duration::from_millis(300), Duration::from_millis(500), 0.05, 0.02);
        let state = State::default();
        let mut t = Draw::new(42, profile);
        let start = Instant::now();
        let (mut lost, mut min, mut max) = (0, Duration::MAX, Duration::ZERO);
        for i in 0..100_000u64 {
            // Un paquet toutes les 2 ms (200 s simulées, cent points de dérive) : la dérive parcourt ses bornes.
            let now = start + Duration::from_micros(2000 * i);
            match t.arrival(now, &state) {
                None => lost += 1,
                Some(arrival) => {
                    let delay = arrival - now;
                    min = min.min(delay);
                    max = max.max(delay);
                }
            }
        }
        let part = lost as f64 / 100_000.0;
        assert!((0.045..0.055).contains(&part), "{part}");
        assert!(min >= Duration::from_millis(150) && max <= Duration::from_millis(250 + 4 + 40), "{min:?} {max:?}");
        // La dérive va vraiment d'un bout à l'autre.
        assert!(min < Duration::from_millis(165) && max > Duration::from_millis(235), "{min:?} {max:?}");
        let disorder = state.unordered.load(Relaxed) as f64 / 100_000.0;
        assert!((0.015..0.025).contains(&disorder), "{disorder}");
    }
}
