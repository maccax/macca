//! Les tentatives de connexion par adresse IP (point 7 de docs/server-work.md) : un seau par adresse, large par
//! défaut (une famille derrière une box ne s'en approche jamais), l'excès ignoré et noté au journal une fois par minute.

use std::collections::HashMap;
use std::net::IpAddr;
use std::time::{Duration, Instant};

/// Les adresses suivies au plus ; au-delà, celles dont le seau est plein sont oubliées.
const TRACKED_MAX: usize = 16_384;
const LOG_PERIOD: Duration = Duration::from_secs(60);

pub(crate) struct Attempts {
    /// 0 : sans limite.
    burst: f64,
    per_second: f64,
    /// (jetons, dernière tentative, dernière ligne au journal, tentatives tues depuis).
    seen: HashMap<IpAddr, (f64, Instant, Option<Instant>, u32)>,
}

/// Ce qu'il faut faire d'une tentative.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    Allow,
    /// Ignorée ; `Some(n)` : une ligne au journal est due (n tentatives tues depuis la précédente).
    Ignore(Option<u32>),
}

impl Attempts {
    pub(crate) fn new(burst: u32, per_minute: u32) -> Attempts {
        Attempts { burst: f64::from(burst), per_second: f64::from(per_minute) / 60.0, seen: HashMap::new() }
    }

    /// Ce PC (`127.0.0.1`, `::1`) n'est jamais limité : les essais, le banc, les outils locaux.
    pub(crate) fn check(&mut self, ip: IpAddr, now: Instant) -> Verdict {
        if self.burst <= 0.0 || ip.is_loopback() {
            return Verdict::Allow;
        }
        if self.seen.len() >= TRACKED_MAX && !self.seen.contains_key(&ip) {
            let full = if self.per_second > 0.0 { Duration::from_secs_f64(self.burst / self.per_second) } else { LOG_PERIOD };
            self.seen.retain(|_, (_, at, _, _)| now.duration_since(*at) < full);
            if self.seen.len() >= TRACKED_MAX {
                self.seen.clear();
            }
        }
        let (tokens, at, logged, quiet) = self.seen.entry(ip).or_insert((self.burst, now, None, 0));
        *tokens = (*tokens + now.duration_since(*at).as_secs_f64() * self.per_second).min(self.burst);
        *at = now;
        if *tokens >= 1.0 {
            *tokens -= 1.0;
            return Verdict::Allow;
        }
        if logged.is_none_or(|l| now.duration_since(l) >= LOG_PERIOD) {
            let n = *quiet;
            (*logged, *quiet) = (Some(now), 0);
            return Verdict::Ignore(Some(n));
        }
        *quiet += 1;
        Verdict::Ignore(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_family_behind_one_box_is_never_held_back() {
        let mut a = Attempts::new(30, 60);
        let box_ip: IpAddr = "203.0.113.7".parse().unwrap();
        let t0 = Instant::now();
        // Quatre joueurs se connectent, se reconnectent et sondent la liste : 20 tentatives en une minute.
        assert!((0..20).all(|k| a.check(box_ip, t0 + Duration::from_secs(3 * k)) == Verdict::Allow));
    }

    #[test]
    fn a_flood_from_one_address_is_ignored_and_noted_once_a_minute() {
        let mut a = Attempts::new(30, 60);
        let (flood, other): (IpAddr, IpAddr) = ("198.51.100.9".parse().unwrap(), "198.51.100.10".parse().unwrap());
        let t0 = Instant::now();
        let verdicts: Vec<Verdict> = (0..100).map(|_| a.check(flood, t0)).collect();
        assert_eq!(verdicts.iter().filter(|v| **v == Verdict::Allow).count(), 30);
        assert_eq!(verdicts[30], Verdict::Ignore(Some(0)), "la première ignorée : une ligne");
        assert!(verdicts[31..].iter().all(|v| *v == Verdict::Ignore(None)), "les suivantes : tues");
        assert_eq!(a.check(other, t0), Verdict::Allow, "une autre adresse n'en pâtit pas");
        // Une seconde plus tard : un jeton (60 par minute) ; une minute plus tard, la ligne suivante dit les tues.
        assert_eq!(a.check(flood, t0 + Duration::from_secs(1)), Verdict::Allow);
        assert_eq!(a.check(flood, t0 + Duration::from_secs(1)), Verdict::Ignore(None));
        let later = t0 + Duration::from_millis(60_500);
        assert_eq!((0..30).filter(|_| a.check(flood, later) == Verdict::Allow).count(), 30, "le seau plein de nouveau");
        assert_eq!(a.check(flood, later), Verdict::Ignore(Some(70)));
    }

    #[test]
    fn this_pc_is_never_held_back() {
        let mut a = Attempts::new(1, 0);
        let here: IpAddr = "127.0.0.1".parse().unwrap();
        assert!((0..100).all(|_| a.check(here, Instant::now()) == Verdict::Allow));
    }

    #[test]
    fn zero_means_no_limit() {
        let mut a = Attempts::new(0, 0);
        let ip: IpAddr = "192.0.2.1".parse().unwrap();
        assert!((0..1000).all(|_| a.check(ip, Instant::now()) == Verdict::Allow));
    }
}
