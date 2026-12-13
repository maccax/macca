//! Un mauvais réseau pour les essais : un relais UDP sur 127.0.0.1 entre un joueur et le serveur, qui retarde, perd,
//! désordonne et peut couper les paquets de chaque sens. Le retard dérive lentement entre deux bornes, plus une gigue ;
//! le hasard part d'une graine, et rien ne touche au réseau du PC.

use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use tokio::net::UdpSocket;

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
    pub lost: u64,
    pub unordered: u64,
    pub cuts: u64,
}

#[derive(Default)]
struct State {
    cut: AtomicBool,
    passes: AtomicU64,
    lost: AtomicU64,
    unordered: AtomicU64,
    cuts: AtomicU64,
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

    /// Le même, à l'écoute sur ce port de la boucle locale (le relais d'essai, pour le vrai
    /// jeu). Une autre adresse que la boucle locale est refusée : rien ne s'ouvre sur le réseau du PC.
    pub fn launch_on(listen: SocketAddr, server: SocketAddr, go: Profile, return_path: Profile, seed: u64) -> io::Result<Relay> {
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
        let state = Arc::new(State::default());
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

    pub fn counters(&self) -> RelayCounters {
        let e = &self.state;
        RelayCounters {
            passes: e.passes.load(Relaxed),
            lost: e.lost.load(Relaxed),
            unordered: e.unordered.load(Relaxed),
            cuts: e.cuts.load(Relaxed),
        }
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
        if state.cut.load(Relaxed) {
            state.cuts.fetch_add(1, Relaxed);
            continue;
        }
        if let Some(arrival) = draw.arrival(Instant::now(), &state) {
            state.passes.fetch_add(1, Relaxed);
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
        if state.cut.load(Relaxed) {
            state.cuts.fetch_add(1, Relaxed);
            continue;
        }
        if let Some(arrival) = draw.arrival(Instant::now(), &state) {
            state.passes.fetch_add(1, Relaxed);
            ship(listen.clone(), buffer[..n].to_vec(), Some(player), arrival);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
