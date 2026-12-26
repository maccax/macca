//! Ce que porte la ligne d'un joueur, pour tout ce que le serveur lui envoie.
//!
//! Cubic prend chaque perte pour un embouteillage : sur une fibre qui perd un paquet sur mille, il tenait à un mébioctet par seconde, et à un tiers en Wi-Fi (mesuré le 26/12/2026, `what_a_far_player_waits`).
//! Ici, la fenêtre suit ce que la ligne livre : le meilleur débit des derniers allers-retours, fois le plus court d'entre eux, et une marge pour sonder. Une file qui se remplit n'augmente donc pas le débit
//! livré, ni la fenêtre : le reste de la maison respire. Quelques pertes ne disent rien ; quand elles montent, c'est la marge qui déborde : elle baisse.

use std::time::{Duration, Instant};

/// Le débit retenu est le meilleur d'autant de tours : un creux ne le baisse pas, une ligne qui change, si.
const ROUNDS: usize = 10;
/// La fenêtre double à chaque tour au départ, tant que la ligne livre davantage ; ensuite, deux fois ce qu'elle contient : les accusés arrivent par paquets, et il faut de quoi sonder.
const START: f64 = 2.9;
const MOST: f64 = 2.0;
const LEAST: f64 = 1.1;
/// Trois tours sans un quart de plus : la ligne est pleine.
const STALLS: u8 = 3;
/// La part de pertes d'un tour : au-delà, la marge baisse ; en deçà, elle remonte ; au départ, la ligne déborde.
const MANY: f64 = 0.02;
const FEW: f64 = 0.01;
const FLOOD: f64 = 0.05;
const FIRST_PACKETS: u64 = 32;

#[derive(Clone, Debug)]
pub(crate) struct Line {
    mtu: u64,
    last_sent: u64,
    /// Le tour finit quand arrive un paquet parti après son début.
    ends: u64,
    began: Instant,
    arrived: u64,
    lost: u64,
    /// Rien de plus à envoyer pendant ce tour : son débit est celui des fichiers, pas celui de la ligne.
    idle: bool,
    rates: [f64; ROUNDS],
    round: usize,
    stalls: u8,
    margin: f64,
    shortest: Duration,
}

impl Line {
    pub(crate) fn new(now: Instant, mtu: u16) -> Line {
        Line {
            mtu: u64::from(mtu),
            last_sent: 0,
            ends: 0,
            began: now,
            arrived: 0,
            lost: 0,
            idle: false,
            rates: [0.0; ROUNDS],
            round: 0,
            stalls: 0,
            margin: START,
            shortest: Duration::ZERO,
        }
    }

    pub(crate) fn sent(&mut self, packet: u64) {
        self.last_sent = packet;
    }

    /// `shortest` : le plus court aller-retour de cette connexion.
    pub(crate) fn arrived(&mut self, bytes: u64, idle: bool, shortest: Duration) {
        self.arrived += bytes;
        self.idle |= idle;
        self.shortest = shortest;
    }

    pub(crate) fn lost(&mut self, bytes: u64) {
        self.lost += bytes;
    }

    pub(crate) fn mtu(&mut self, mtu: u16) {
        self.mtu = u64::from(mtu);
    }

    fn best(&self) -> f64 {
        self.rates.iter().copied().fold(0.0, f64::max)
    }

    /// La fin d'un lot d'accusés ; `last` : le dernier paquet arrivé.
    pub(crate) fn turn(&mut self, now: Instant, last: Option<u64>) {
        let took = now.saturating_duration_since(self.began).as_secs_f64();
        if last.is_none_or(|p| p <= self.ends) || took <= 0.0 {
            return;
        }
        let (rate, best) = (self.arrived as f64 / took, self.best());
        let share = self.lost as f64 / (self.lost + self.arrived).max(1) as f64;
        if !self.idle || rate > best {
            self.round = (self.round + 1) % ROUNDS;
            self.rates[self.round] = rate;
        }
        if self.margin > MOST {
            // Le départ finit quand la ligne ne livre plus davantage, ou qu'elle déborde.
            self.stalls = if rate > best * 1.25 { 0 } else { self.stalls + u8::from(!self.idle) };
            if self.stalls >= STALLS || share > FLOOD {
                self.margin = MOST;
            }
        } else if share > MANY {
            self.margin = (self.margin * (1.0 - share)).max(LEAST);
        } else if share < FEW {
            self.margin = (self.margin + 0.02).min(MOST);
        }
        (self.ends, self.began, self.arrived, self.lost, self.idle) = (self.last_sent, now, 0, 0, false);
    }

    pub(crate) fn window(&self) -> u64 {
        let held = (self.margin * self.best() * self.shortest.as_secs_f64()) as u64;
        held.max(FIRST_PACKETS * self.mtu)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    const MTU: u64 = 1200;

    /// Une ligne : son débit en octets par seconde, son aller-retour, sa file en octets, un paquet perdu tous les `one_in` (0 : aucun), et des accusés qui reviennent par rafales (0 : non).
    #[derive(Clone, Copy, Debug)]
    struct Wire {
        rate: u64,
        trip_ms: u64,
        queue: u64,
        one_in: u64,
        burst_ms: u64,
    }

    /// Des fichiers sans fin sur cette ligne, milliseconde par milliseconde, jusqu'à `till`. Rend ce qui est arrivé par seconde, la part de pertes et la file moyenne, en millisecondes, à partir de `counts`.
    fn run(l: &mut Line, start: Instant, (from_ms, counts, till): (u64, u64, u64), line: Wire) -> (f64, f64, f64) {
        // Les paquets en vol : leur numéro, la milliseconde où leur accusé revient, ou celle où leur perte se voit.
        let (mut flying, mut queue_free, mut next) = (VecDeque::<(u64, f64, bool)>::new(), from_ms as f64, l.last_sent + 1);
        let per_ms = line.rate as f64 / 1000.0;
        let (mut came, mut gone, mut waits, mut counted) = (0u64, 0u64, 0.0, 0u64);
        for ms in from_ms..till {
            let now = start + Duration::from_millis(ms);
            let (mut last, settled) = (None, ms >= counts);
            while flying.front().is_some_and(|p| p.1 <= ms as f64) {
                let (n, _, lost) = flying.pop_front().unwrap();
                if lost {
                    l.lost(MTU);
                    gone += MTU * u64::from(settled);
                } else {
                    l.arrived(MTU, false, Duration::from_millis(line.trip_ms));
                    came += MTU * u64::from(settled);
                    last = Some(n);
                }
            }
            l.turn(now, last);
            while flying.len() as u64 * MTU + MTU <= l.window() {
                let wait = (queue_free - ms as f64).max(0.0);
                let full = wait * per_ms + MTU as f64 > line.queue as f64;
                let lost = full || line.one_in != 0 && next % line.one_in == 0;
                if !full {
                    queue_free = queue_free.max(ms as f64) + MTU as f64 / per_ms;
                }
                let back = queue_free + line.trip_ms as f64;
                let back = if line.burst_ms > 0 { (back / line.burst_ms as f64).ceil() * line.burst_ms as f64 } else { back };
                // Dans l'ordre : une perte se voit quand un suivant arrive.
                let back = flying.back().map_or(back, |p| p.1.max(back));
                flying.push_back((next, back, lost));
                l.sent(next);
                next += 1;
                if settled {
                    waits += wait;
                    counted += 1;
                }
            }
        }
        (came as f64 * 1000.0 / (till - counts) as f64, gone as f64 / (gone + came).max(1) as f64, waits / counted.max(1) as f64)
    }

    const FIBRE: Wire = Wire { rate: 12_000_000, trip_ms: 40, queue: 600_000, one_in: 0, burst_ms: 0 };

    fn alone(line: Wire) -> (f64, f64, f64) {
        let now = Instant::now();
        run(&mut Line::new(now, MTU as u16), now, (0, 2000, 12_000), line)
    }

    /// Une petite ressource doit descendre vite elle aussi.
    #[test]
    fn it_starts_fast() {
        let now = Instant::now();
        let (rate, ..) = run(&mut Line::new(now, MTU as u16), now, (0, 0, 1000), FIBRE);
        assert!(rate > 0.75 * FIBRE.rate as f64, "{rate:.0} octets pendant la première seconde");
    }

    #[test]
    fn random_losses_do_not_slow_it() {
        for one_in in [0, 1000, 200, 100] {
            let (now, line) = (Instant::now(), Wire { one_in, ..FIBRE });
            let mut l = Line::new(now, MTU as u16);
            let (rate, ..) = run(&mut l, now, (0, 2000, 12_000), line);
            assert!(rate > 0.9 * FIBRE.rate as f64, "un perdu sur {one_in} : {rate:.0} octets par seconde");
            assert!(l.margin == MOST || one_in == 100, "un perdu sur {one_in} : ce n'est pas la marge qui déborde");
        }
    }

    /// Le Wi-Fi rend ses accusés par rafales : dix à vingt millisecondes sans rien, puis tous à la fois.
    #[test]
    fn answers_in_bursts_do_not_fool_it() {
        for line in [Wire { burst_ms: 20, ..FIBRE }, Wire { burst_ms: 10, one_in: 200, ..FIBRE }, Wire { trip_ms: 10, burst_ms: 10, ..FIBRE }] {
            let (rate, ..) = alone(line);
            assert!(rate > 0.95 * FIBRE.rate as f64, "{line:?} : {rate:.0}");
        }
    }

    /// Une box qui garde une seconde de file : elle ne se remplit pas, et le reste de la maison respire.
    #[test]
    fn a_long_queue_stays_short() {
        let (rate, lost, wait) = alone(Wire { rate: 1_200_000, trip_ms: 40, queue: 1_200_000, one_in: 0, burst_ms: 0 });
        assert!(rate > 1_080_000.0 && lost == 0.0 && wait < 60.0, "{rate:.0}, {lost:.3}, {wait:.0} ms");
    }

    /// Presque aucune file : ce qui déborde se perd, et la marge baisse.
    #[test]
    fn a_short_queue_is_not_flooded() {
        let (rate, lost, _) = alone(Wire { queue: 48_000, ..FIBRE });
        assert!(rate > 0.95 * FIBRE.rate as f64 && lost < 0.025, "{rate:.0}, {lost:.3}");
    }

    #[test]
    fn a_line_that_shrinks_is_followed() {
        let now = Instant::now();
        let mut l = Line::new(now, MTU as u16);
        run(&mut l, now, (0, 0, 6000), FIBRE);
        let small = Wire { rate: 2_000_000, ..FIBRE };
        // Quatre secondes pour oublier l'ancienne : dix tours, longs au début, la file étant pleine.
        let (rate, lost, wait) = run(&mut l, now, (6000, 10_000, 18_000), small);
        assert!(rate > 1_800_000.0 && lost < 0.05 && wait < 60.0, "{rate:.0}, {lost:.3}, {wait:.0} ms");
    }

    /// Des fichiers qui viennent au compte-gouttes ne disent rien de la ligne : la fenêtre garde ce qu'elle savait.
    #[test]
    fn a_quiet_moment_changes_nothing() {
        let now = Instant::now();
        let mut l = Line::new(now, MTU as u16);
        run(&mut l, now, (0, 0, 6000), FIBRE);
        let before = l.window();
        for n in 0..40u64 {
            l.sent(l.last_sent + 1);
            l.arrived(MTU, true, Duration::from_millis(40));
            l.turn(now + Duration::from_millis(6000 + 50 * n), Some(l.last_sent));
        }
        assert!(l.window() >= before * 9 / 10, "{before} puis {}", l.window());
    }
}
