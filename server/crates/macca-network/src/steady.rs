//! Le contrôle de congestion du jeu : vers un joueur, ce que porte sa ligne ([`crate::line`]) ; dans l'autre sens, celui de QUIC ; et un plancher aux deux.
//!
//! Cubic ralentit à chaque perte et ne remonte que si la connexion est pleine ; la nôtre ne l'est presque jamais. Sur une ligne qui perd un paquet sur cent, il finissait donc à un paquet en vol par
//! aller-retour : neuf kilo-octets par seconde à cent quarante millisecondes, moins que les poses et les voix d'une rue (vu à deux jeux le 26/12/2026, les mots troués). Le plancher laisse passer ce
//! qu'il faut au jeu, que le budget de chaque joueur borne déjà ([`crate::credit`]).
//!
//! Quelques pertes au hasard ne disent rien ; beaucoup disent que la ligne déborde. Le plancher suit la règle des appels vidéo : sous deux pour cent il remonte, entre deux et dix il tient, au-delà il descend.

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

use quinn::congestion::{Controller, ControllerFactory, ControllerMetrics};
use quinn_proto::RttEstimator;

use crate::line::Line;

/// Le plancher, en octets par seconde : au départ et au plus, le budget d'un joueur ; au moins, de quoi suivre ceux qui l'entourent.
const MOST: f64 = 64_000.0;
const LEAST: f64 = 16_000.0;
/// Un accusé attend jusqu'à vingt-cinq millisecondes chez celui qui reçoit ; le double, pour un PC occupé.
const ACK_DELAY: Duration = Duration::from_millis(50);
/// Une part de pertes se juge sur une seconde et cinquante paquets au moins : sur dix, un seul en ferait dix pour cent.
const JUDGED_EVERY: Duration = Duration::from_secs(1);
const JUDGED_ON: u64 = 50;

pub(crate) struct SteadyConfig<F> {
    pub(crate) inner: Arc<F>,
    /// Vers un joueur : sa ligne est à ses fichiers tant qu'il charge ; une fois dans le monde ([`entered`]), tant d'octets en vol au plus, qu'une ressource qui redémarre ne prenne pas la place du jeu.
    pub(crate) playing: Option<u64>,
}

/// Ce joueur est dans le monde : la ligne revient aux règles du jeu, pour de bon.
pub(crate) fn entered(connection: &quinn::Connection) {
    if let Some(player) = connection.congestion_state().into_any().downcast::<Steady>().ok().and_then(|s| s.player) {
        player.loads.store(false, Relaxed);
    }
}

/// Ses fichiers ont-ils la ligne ?
#[cfg(test)]
pub(crate) fn loads(connection: &quinn::Connection) -> bool {
    connection.congestion_state().into_any().downcast::<Steady>().is_ok_and(|s| s.player.is_some_and(|p| p.loads.load(Relaxed)))
}

impl<F: ControllerFactory + Send + Sync + 'static> ControllerFactory for SteadyConfig<F> {
    fn build(self: Arc<Self>, now: Instant, mtu: u16) -> Box<dyn Controller> {
        Box::new(Steady {
            inner: self.inner.clone().build(now, mtu),
            floor: Floor::new(now, mtu),
            player: self.playing.map(|playing| Player { loads: Arc::new(AtomicBool::new(true)), line: Line::new(now, mtu), playing }),
        })
    }
}

/// Les mesures seulement : la ligne telle qu'elle était, pour comparer (`MACCA_NO_FLOOR`).
fn without() -> bool {
    #[cfg(any(test, debug_assertions))]
    {
        static WITHOUT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *WITHOUT.get_or_init(|| std::env::var_os("MACCA_NO_FLOOR").is_some())
    }
    #[cfg(not(any(test, debug_assertions)))]
    false
}

#[derive(Clone, Debug)]
struct Floor {
    rate: f64,
    rtt: Duration,
    mtu: u64,
    since: Instant,
    arrived: u64,
    arrived_bytes: u64,
    lost_bytes: u64,
}

impl Floor {
    fn new(now: Instant, mtu: u16) -> Floor {
        Floor { rate: MOST, rtt: Duration::from_millis(100), mtu: u64::from(mtu), since: now, arrived: 0, arrived_bytes: 0, lost_bytes: 0 }
    }

    /// Ce qui est en vol à ce débit ; QUIC garde toujours la place d'un paquet plein, et un second passe d'avance.
    fn window(&self) -> u64 {
        (self.rate * (self.rtt + ACK_DELAY).as_secs_f64()) as u64 + 2 * self.mtu
    }

    fn judge(&mut self, now: Instant) {
        if self.arrived < JUDGED_ON || now.saturating_duration_since(self.since) < JUDGED_EVERY {
            return;
        }
        let lost = self.lost_bytes as f64 / (self.lost_bytes + self.arrived_bytes).max(1) as f64;
        self.rate = match lost {
            l if l < 0.02 => self.rate * 1.05,
            l if l <= 0.10 => self.rate,
            l => self.rate * (1.0 - 0.5 * l),
        }
        .clamp(LEAST, MOST);
        (self.since, self.arrived, self.arrived_bytes, self.lost_bytes) = (now, 0, 0, 0);
    }
}

struct Steady {
    inner: Box<dyn Controller>,
    floor: Floor,
    /// Au bout de cette connexion, un joueur.
    player: Option<Player>,
}

#[derive(Clone)]
struct Player {
    /// Commun à toutes les copies que QUIC en fait : [`entered`] l'éteint sur l'une d'elles.
    loads: Arc<AtomicBool>,
    line: Line,
    playing: u64,
}

impl Controller for Steady {
    fn on_sent(&mut self, now: Instant, bytes: u64, last_packet_number: u64) {
        if let Some(p) = &mut self.player {
            p.line.sent(last_packet_number);
        }
        self.inner.on_sent(now, bytes, last_packet_number);
    }

    fn on_ack(&mut self, now: Instant, sent: Instant, bytes: u64, app_limited: bool, rtt: &RttEstimator) {
        self.floor.rtt = rtt.get();
        (self.floor.arrived, self.floor.arrived_bytes) = (self.floor.arrived + 1, self.floor.arrived_bytes + bytes);
        if let Some(p) = &mut self.player {
            p.line.arrived(bytes, app_limited, rtt.min());
        }
        self.inner.on_ack(now, sent, bytes, app_limited, rtt);
    }

    fn on_end_acks(&mut self, now: Instant, in_flight: u64, app_limited: bool, largest_packet_num_acked: Option<u64>) {
        self.floor.judge(now);
        if let Some(p) = &mut self.player {
            p.line.turn(now, largest_packet_num_acked);
        }
        self.inner.on_end_acks(now, in_flight, app_limited, largest_packet_num_acked);
    }

    fn on_congestion_event(&mut self, now: Instant, sent: Instant, is_persistent_congestion: bool, lost_bytes: u64) {
        self.floor.lost_bytes += lost_bytes;
        if let Some(p) = &mut self.player {
            p.line.lost(lost_bytes);
        }
        self.inner.on_congestion_event(now, sent, is_persistent_congestion, lost_bytes);
    }

    fn on_mtu_update(&mut self, new_mtu: u16) {
        self.floor.mtu = u64::from(new_mtu);
        if let Some(p) = &mut self.player {
            p.line.mtu(new_mtu);
        }
        self.inner.on_mtu_update(new_mtu);
    }

    fn window(&self) -> u64 {
        let window = match &self.player {
            _ if without() => return self.inner.window(),
            Some(p) if p.loads.load(Relaxed) => p.line.window(),
            Some(p) => p.line.window().min(p.playing),
            None => self.inner.window(),
        };
        window.max(self.floor.window())
    }

    fn metrics(&self) -> ControllerMetrics {
        let mut m = self.inner.metrics();
        m.congestion_window = self.window();
        m
    }

    fn clone_box(&self) -> Box<dyn Controller> {
        Box::new(Steady { inner: self.inner.clone_box(), floor: self.floor.clone(), player: self.player.clone() })
    }

    fn initial_window(&self) -> u64 {
        self.inner.initial_window()
    }

    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cent paquets par seconde pendant tant de secondes, un perdu tous les `one_in` (0 : aucun). Rend le débit du plancher à la fin.
    fn after(f: &mut Floor, now: &mut Instant, seconds: u64, one_in: u64) -> f64 {
        for n in 1..=seconds * 100 {
            *now += Duration::from_millis(10);
            if one_in != 0 && n % one_in == 0 {
                f.lost_bytes += 600;
            } else {
                (f.arrived, f.arrived_bytes) = (f.arrived + 1, f.arrived_bytes + 600);
            }
            f.judge(*now);
        }
        f.rate
    }

    #[test]
    fn a_few_losses_change_nothing_and_an_overflow_lowers_it() {
        let mut now = Instant::now();
        let mut f = Floor::new(now, 1_200);
        assert_eq!(after(&mut f, &mut now, 60, 0), MOST);
        assert_eq!(after(&mut f, &mut now, 60, 100), MOST, "un sur cent, une ligne ordinaire");
        assert_eq!(after(&mut f, &mut now, 60, 20), MOST, "un sur vingt, un mauvais Wi-Fi");
        assert!(after(&mut f, &mut now, 5, 2) < MOST / 2.0, "la moitié perdue : la ligne déborde");
        assert_eq!(after(&mut f, &mut now, 30, 2), LEAST, "jamais moins que de quoi jouer");
        assert_eq!(after(&mut f, &mut now, 60, 0), MOST, "la ligne libre, il revient");
    }

    #[test]
    fn it_lets_the_budget_fly() {
        let mut f = Floor::new(Instant::now(), 1_200);
        for (ms, least) in [(20u64, 4_400), (140, 12_000), (300, 22_000)] {
            f.rtt = Duration::from_millis(ms);
            // Ce qui est en vol à soixante-quatre kilo-octets par seconde, et la place d'un paquet plein que QUIC garde libre.
            assert!(f.window() >= least && f.window() as f64 >= MOST * (ms as f64 + 25.0) / 1e3 + 1_200.0, "{ms} ms : {}", f.window());
        }
    }
}
