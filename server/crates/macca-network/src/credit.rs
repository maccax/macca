//! Le crédit commun d'un sens d'une liaison : scripts et poses paient au même budget. La moitié est garantie aux poses,
//! même quand les scripts sont en dette ; au-delà, elles prennent ce que les scripts laissent, sauf une réserve. Les
//! poses n'attendent jamais et n'ont pas de rafale : une pose qui attend vieillit.

use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use crate::fast_lane::DATAGRAM_MAX;

/// Garantie aux poses, même quand les scripts ont mis le seau commun en dette (la moitié depuis le 11/12/2026 : 64 voisins
/// proches).
const FAST_SHARE: f64 = 0.5;

/// La réserve des scripts dans le seau commun, en secondes de budget.
const RESERVE_SECONDS: f64 = 0.25;

/// Le serveur en a un par joueur, le joueur un seul.
pub(crate) struct Credit {
    buckets: Mutex<Buckets>,
    /// En octets par seconde des trames et datagrammes, sans l'enveloppe de QUIC ; 0 : sans limite.
    rate: f64,
    /// La rafale du seau commun, en octets.
    capacity: f64,
    /// Ce que les poses laissent aux scripts dans le seau commun.
    reserve: f64,
    /// La rafale des poses (leur part et leur plafond).
    fast_capacity: f64,
}

struct Buckets {
    shared: f64,
    /// La part garantie des poses.
    share: f64,
    /// Le plafond des poses.
    fast_lane: f64,
    since: Instant,
}

impl Credit {
    /// `bytes_per_second` à 0 : sans limite.
    pub(crate) fn new(bytes_per_second: u32, burst: u32) -> Credit {
        let rate = f64::from(bytes_per_second);
        let capacity = f64::from(burst.max(1));
        // Deux lots pleins, ou un quinzième de seconde de budget (quatre battements à 60 Hz).
        let fast_capacity = (2.0 * DATAGRAM_MAX as f64).max(rate / 15.0);
        let reserve = (rate * RESERVE_SECONDS).min(capacity);
        Credit {
            buckets: Mutex::new(Buckets { shared: capacity, share: fast_capacity, fast_lane: fast_capacity, since: Instant::now() }),
            rate,
            capacity,
            reserve,
            fast_capacity,
        }
    }

    pub(crate) fn unlimited(&self) -> bool {
        self.rate == 0.0
    }

    /// Un trentième de seconde de budget, pour que le débit reste régulier et laisse passer le reste.
    pub(crate) fn chunk(&self) -> usize {
        ((self.rate / 30.0) as usize).clamp(1200, 16 << 10).min(self.capacity as usize).max(1)
    }

    /// Remplis jusqu'à maintenant.
    fn buckets(&self) -> MutexGuard<'_, Buckets> {
        self.buckets_at(Instant::now())
    }

    /// Remplis jusqu'à cette heure : les essais donnent la leur, un PC plein n'y change rien.
    fn buckets_at(&self, now: Instant) -> MutexGuard<'_, Buckets> {
        let mut s = self.buckets.lock().unwrap_or_else(|e| e.into_inner());
        let elapsed = now.saturating_duration_since(s.since).as_secs_f64();
        s.since = now;
        s.shared = (s.shared + elapsed * self.rate).min(self.capacity);
        s.share = (s.share + elapsed * self.rate * FAST_SHARE).min(self.fast_capacity);
        s.fast_lane = (s.fast_lane + elapsed * self.rate).min(self.fast_capacity);
        s
    }

    /// Rend la dette à rembourser avant d'écrire la suite ; zéro s'il y avait de quoi.
    pub(crate) fn pay_scripts(&self, n: usize) -> Duration {
        self.pay_scripts_at(n, Instant::now())
    }

    fn pay_scripts_at(&self, n: usize, now: Instant) -> Duration {
        if self.unlimited() {
            return Duration::ZERO;
        }
        let mut s = self.buckets_at(now);
        s.shared -= n as f64;
        if s.shared < 0.0 { Duration::from_secs_f64(-s.shared / self.rate) } else { Duration::ZERO }
    }

    /// Attend la fin de la dette ; une trame plus grosse que la rafale se rembourse de même.
    pub(crate) async fn pay(&self, n: usize) {
        let wait = self.pay_scripts(n);
        if !wait.is_zero() {
            tokio::time::sleep(wait).await;
        }
    }

    /// Un rappel facultatif laisse la réserve des scripts et de quoi envoyer un lot plein.
    pub(crate) fn take_spare(&self, n: usize) -> bool {
        if self.unlimited() {
            return true;
        }
        let mut s = self.buckets();
        let need = (n + DATAGRAM_MAX) as f64;
        if s.fast_lane < need || s.shared < self.reserve + need {
            return false;
        }
        s.shared -= n as f64;
        s.fast_lane -= n as f64;
        true
    }

    /// Tout de suite ou pas du tout.
    pub(crate) fn take_fast(&self, n: usize) -> bool {
        self.take_fast_at(n, Instant::now())
    }

    fn take_fast_at(&self, n: usize, now: Instant) -> bool {
        if self.unlimited() {
            return true;
        }
        let n = n as f64;
        let mut s = self.buckets_at(now);
        if s.fast_lane < n {
            return false;
        }
        if s.shared - n >= self.reserve {
            // Ce que les scripts n'utilisent pas.
        } else if s.share >= n {
            // La part garantie : le seau commun peut passer en dette, les scripts attendront.
            s.share -= n;
        } else {
            return false;
        }
        // Payé aussi au seau commun : à la longue, les deux voies ensemble ne dépassent pas le budget.
        s.shared -= n;
        s.fast_lane -= n;
        true
    }

    /// `usize::MAX` sans limite.
    pub(crate) fn fast_available(&self) -> usize {
        self.fast_available_at(Instant::now())
    }

    fn fast_available_at(&self, now: Instant) -> usize {
        if self.unlimited() {
            return usize::MAX;
        }
        let s = self.buckets_at(now);
        let allowed = (s.shared - self.reserve).max(s.share).min(s.fast_lane);
        allowed.max(0.0) as usize
    }
}

/// Sans attente : ce qui dépasse est refusé, comme les datagrammes d'un joueur qui inonde le serveur.
pub(crate) struct RateCap {
    tokens: f64,
    capacity: f64,
    rate: f64,
    since: Instant,
}

impl RateCap {
    /// `bytes_per_second` à 0 : sans limite.
    pub(crate) fn new(bytes_per_second: u32, capacity: usize) -> RateCap {
        let capacity = capacity.max(1) as f64;
        RateCap { tokens: capacity, capacity, rate: f64::from(bytes_per_second), since: Instant::now() }
    }

    pub(crate) fn take(&mut self, n: usize) -> bool {
        self.take_at(n, Instant::now())
    }

    fn take_at(&mut self, n: usize, now: Instant) -> bool {
        if self.rate == 0.0 {
            return true;
        }
        let elapsed = now.saturating_duration_since(self.since).as_secs_f64();
        self.since = now;
        self.tokens = (self.tokens + elapsed * self.rate).min(self.capacity);
        if self.tokens < n as f64 {
            return false;
        }
        self.tokens -= n as f64;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poses_do_not_burst() {
        let c = Credit::new(32_000, 128 << 10);
        let (mut taken, now) = (0, Instant::now());
        while c.take_fast_at(500, now) {
            taken += 500;
            assert!(taken < 10_000, "aucune rafale de poses");
        }
        assert!((2_000..=2_402).contains(&taken), "{taken}");
        assert!(c.fast_available_at(now) < 500);
        assert!(Credit::new(0, 1).take_fast(1 << 20), "sans limite");
        assert_eq!(Credit::new(32_000, 128 << 10).chunk(), 1200);
        assert!(Credit::new(0, 1).unlimited());
    }

    #[test]
    fn big_event_leaves_poses_their_share() {
        let c = Credit::new(32_000, 16 << 10);
        let start = Instant::now();
        let wait = c.pay_scripts_at(48 << 10, start);
        assert!(wait > Duration::from_millis(900), "{wait:?}");
        assert!(c.take_fast_at(1_200, start), "la part garantie des poses");
        assert!(c.take_fast_at(1_200, start));
        assert!(!c.take_fast_at(1_200, start), "la part est vide");
        // Les poses ont payé au seau commun aussi : l'attente des scripts s'allonge d'autant.
        assert!(c.buckets_at(start).shared < -32_768.0 - 2_000.0);
        // La part se remplit à la moitié du budget (16 000 octets/s), le plafond au budget entier.
        let later = start + Duration::from_millis(60);
        assert!(!c.take_fast_at(1_500, later), "la part, pas le plafond");
        assert!(c.take_fast_at(400, later));
    }

    /// Les poses n'y touchent pas tant qu'elles ont autre chose.
    #[test]
    fn scripts_reserve() {
        let c = Credit::new(32_000, 9_000);
        // Le seau commun à 9 000, la réserve à 8 000 : 1 000 au-dessus, puis la part.
        let now = Instant::now();
        assert!(c.take_fast_at(900, now));
        assert!(c.take_fast_at(900, now), "dans la part");
        assert_eq!(c.pay_scripts_at(7_000, now), Duration::ZERO, "les scripts ont encore leur réserve");
    }

    #[test]
    fn sharing_when_both_lanes_want_everything() {
        let c = Credit::new(32_000, 128 << 10);
        // Une seconde et demie de l'heure qu'on lui donne, une milliseconde à la fois. Le seau commun vidé par un gros message (sa rafale) : on part de zéro.
        let start = Instant::now();
        let _ = c.pay_scripts_at(128 << 10, start);
        let (mut poses, mut scripts) = (0usize, 0usize);
        let mut scripts_debt = start;
        for now in (0..1500).map(|ms| start + Duration::from_millis(ms)) {
            if c.take_fast_at(400, now) {
                poses += 400;
            }
            if now >= scripts_debt {
                let wait = c.pay_scripts_at(1_200, now);
                scripts += 1_200;
                scripts_debt = now + wait;
            }
        }
        let duration = 1.5;
        let (poses, scripts) = (poses as f64 / duration, scripts as f64 / duration);
        // Les poses : leur moitié (16 000 octets/s), plus leur rafale ; les scripts : le reste, à la dette près.
        assert!((14_000.0..20_000.0).contains(&poses), "poses {poses:.0} o/s, scripts {scripts:.0} o/s");
        assert!(scripts > 12_000.0, "poses {poses:.0} o/s, scripts {scripts:.0} o/s");
    }

    #[test]
    fn rate_cap_test() {
        let (mut p, now) = (RateCap::new(10_000, 1_000), Instant::now());
        assert!(p.take_at(600, now));
        assert!(!p.take_at(600, now));
        assert!(p.take_at(600, now + Duration::from_millis(60)));
        assert!(RateCap::new(0, 1).take(1 << 20));
    }
}
