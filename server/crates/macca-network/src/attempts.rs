//! Les tentatives de connexion par adresse IP : un seau par adresse, large par
//! défaut (une famille derrière une box ne s'en approche jamais), l'excès ignoré et noté au journal une fois par minute.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv6Addr};
use std::time::{Duration, Instant};

/// Les adresses suivies au plus, de chaque sorte ; au-delà, celles dont le seau est plein sont oubliées.
const TRACKED_MAX: usize = 16_384;
const LOG_PERIOD: Duration = Duration::from_secs(60);

/// L'abonné derrière une adresse : une IPv4 entière, une IPv6 par son bloc /64 (chaque box en reçoit au moins un, et y change d'adresse à volonté).
pub fn subscriber(ip: IpAddr) -> IpAddr {
    match ip.to_canonical() {
        IpAddr::V6(ip) => IpAddr::V6(Ipv6Addr::from_bits(ip.to_bits() & !u128::from(u64::MAX))),
        v4 => v4,
    }
}

/// Un seau : ses jetons, et quand on l'a regardé.
struct Bucket {
    tokens: f64,
    at: Instant,
}

pub(crate) struct Attempts {
    /// 0 : sans limite.
    burst: f64,
    per_second: f64,
    /// Les arrivées dont l'adresse n'a rien prouvé : un paquet peut porter celle d'un autre.
    asked: HashMap<IpAddr, Bucket>,
    /// Les adresses qui ont montré qu'elles reçoivent ; la dernière ligne au journal, et les tentatives tues depuis.
    proven: HashMap<IpAddr, (Bucket, Option<Instant>, u32)>,
}

/// Ce qu'il faut faire d'une tentative.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    Allow,
    /// L'adresse prouve d'abord qu'elle reçoit (le paquet « Retry » de QUIC, qui ne coûte rien au serveur).
    Prove,
    /// Ignorée ; `Some(n)` : une ligne au journal est due (n tentatives tues depuis la précédente).
    Ignore(Option<u32>),
}

impl Attempts {
    pub(crate) fn new(burst: u32, per_minute: u32) -> Attempts {
        Attempts { burst: f64::from(burst), per_second: f64::from(per_minute) / 60.0, asked: HashMap::new(), proven: HashMap::new() }
    }

    /// Une arrivée ; `proven` : son adresse a montré qu'elle reçoit. Les deux sortes ont leur compte à part : des paquets qui portent l'adresse d'un
    /// autre ne lui prennent rien, il a seulement un aller-retour de plus. Ce PC (`127.0.0.1`, `::1`) n'est jamais limité : les essais, le banc, les
    /// outils locaux.
    pub(crate) fn check(&mut self, ip: IpAddr, proven: bool, now: Instant) -> Verdict {
        if self.free(ip) {
            return Verdict::Allow;
        }
        let ip = subscriber(ip);
        if !proven {
            self.make_room(now);
            let bucket = self.asked.entry(ip).or_insert(Bucket { tokens: self.burst, at: now });
            return if bucket.take(self.burst, self.per_second, now) { Verdict::Allow } else { Verdict::Prove };
        }
        self.make_room(now);
        let (bucket, logged, quiet) = self.proven.entry(ip).or_insert((Bucket { tokens: self.burst, at: now }, None, 0));
        if bucket.take(self.burst, self.per_second, now) {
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

    /// Une arrivée sans preuve a fini sa poignée de main : son adresse reçoit donc, et cette tentative compte pour elle.
    pub(crate) fn finished(&mut self, ip: IpAddr, now: Instant) {
        if !self.free(ip) {
            self.make_room(now);
            let (bucket, ..) = self.proven.entry(subscriber(ip)).or_insert((Bucket { tokens: self.burst, at: now }, None, 0));
            bucket.take(self.burst, self.per_second, now);
        }
    }

    fn free(&self, ip: IpAddr) -> bool {
        self.burst <= 0.0 || ip.to_canonical().is_loopback()
    }

    /// Oublie les seaux pleins quand un compte déborde ; un déluge d'adresses inventées ne vide que le sien, celui des adresses sans preuve.
    fn make_room(&mut self, now: Instant) {
        let full = if self.per_second > 0.0 { Duration::from_secs_f64(self.burst / self.per_second) } else { LOG_PERIOD };
        let recent = |at: Instant| now.duration_since(at) < full;
        if self.asked.len() >= TRACKED_MAX {
            self.asked.retain(|_, b| recent(b.at));
            if self.asked.len() >= TRACKED_MAX {
                self.asked.clear();
            }
        }
        if self.proven.len() >= TRACKED_MAX {
            self.proven.retain(|_, (b, ..)| recent(b.at));
            if self.proven.len() >= TRACKED_MAX {
                self.proven.clear();
            }
        }
    }
}

impl Bucket {
    fn take(&mut self, burst: f64, per_second: f64, now: Instant) -> bool {
        self.tokens = (self.tokens + now.duration_since(self.at).as_secs_f64() * per_second).min(burst);
        self.at = now;
        let left = self.tokens >= 1.0;
        if left {
            self.tokens -= 1.0;
        }
        left
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(text: &str) -> IpAddr {
        text.parse().unwrap()
    }

    /// Une tentative ordinaire : elle arrive sans preuve, et finit sa poignée de main.
    fn visit(a: &mut Attempts, from: IpAddr, now: Instant) -> Verdict {
        let v = a.check(from, false, now);
        if v == Verdict::Allow {
            a.finished(from, now);
        }
        v
    }

    #[test]
    fn a_family_behind_one_box_is_never_held_back() {
        let mut a = Attempts::new(30, 60);
        let t0 = Instant::now();
        // Quatre joueurs se connectent, se reconnectent et sondent la liste : 20 tentatives en une minute.
        assert!((0..20).all(|k| visit(&mut a, ip("203.0.113.7"), t0 + Duration::from_secs(3 * k)) == Verdict::Allow));
    }

    /// Attendre dans son lanceur ne coûte pas une tentative de plus : la sonde, l'attente, puis le jeu qui prend la place. Cinq joueurs d'une même box arrivent au même instant, et l'un d'eux
    /// frappe six fois de plus, son jeu venant de tomber.
    #[test]
    fn a_family_that_waits_together_gets_in() {
        let mut a = Attempts::new(30, 60);
        let t0 = Instant::now();
        assert!((0..5 * 4 + 6).all(|_| visit(&mut a, ip("203.0.113.7"), t0) == Verdict::Allow));
    }

    /// Une adresse qui n'a rien prouvé n'use la part de personne : celui dont on emprunte l'adresse entre toujours, d'un aller-retour de plus.
    #[test]
    fn a_forged_address_uses_nobodys_share() {
        let mut a = Attempts::new(30, 60);
        let (victim, t0) = (ip("198.51.100.9"), Instant::now());
        let verdicts: Vec<Verdict> = (0..10_000).map(|_| a.check(victim, false, t0)).collect();
        assert_eq!(verdicts.iter().filter(|v| **v == Verdict::Allow).count(), 30);
        assert!(verdicts[30..].iter().all(|v| *v == Verdict::Prove), "au-delà, on demande la preuve ; rien n'est ignoré");
        assert_eq!((0..40).filter(|_| a.check(victim, true, t0) == Verdict::Allow).count(), 30, "sa part à lui est entière");
        // Des adresses inventées par milliers ne font pas oublier celles qui ont prouvé.
        for n in 0..2 * TRACKED_MAX as u32 {
            a.check(IpAddr::from((0x0b00_0000 + n).to_be_bytes()), false, t0);
        }
        assert_eq!(a.check(victim, true, t0), Verdict::Ignore(None));
        assert!(a.asked.len() <= TRACKED_MAX);
    }

    /// Qui prouve son adresse et insiste reste limité : trente tentatives, puis une par seconde.
    #[test]
    fn a_flood_from_one_address_is_ignored_and_noted_once_a_minute() {
        let mut a = Attempts::new(30, 60);
        let (flood, t0) = (ip("198.51.100.9"), Instant::now());
        assert_eq!((0..100).filter(|_| visit(&mut a, flood, t0) == Verdict::Allow).count(), 30);
        assert_eq!(a.check(flood, false, t0), Verdict::Prove);
        assert_eq!(a.check(flood, true, t0), Verdict::Ignore(Some(0)), "la première ignorée : une ligne");
        assert!((0..69).all(|_| a.check(flood, true, t0) == Verdict::Ignore(None)), "les suivantes : tues");
        assert_eq!(a.check(ip("198.51.100.10"), true, t0), Verdict::Allow, "une autre adresse n'en pâtit pas");
        // Une seconde plus tard : un jeton (60 par minute) ; une minute plus tard, la ligne suivante dit les tues.
        assert_eq!(a.check(flood, true, t0 + Duration::from_secs(1)), Verdict::Allow);
        assert_eq!(a.check(flood, true, t0 + Duration::from_secs(1)), Verdict::Ignore(None));
        let later = t0 + Duration::from_millis(60_500);
        assert_eq!((0..30).filter(|_| a.check(flood, true, later) == Verdict::Allow).count(), 30, "le seau plein de nouveau");
        assert_eq!(a.check(flood, true, later), Verdict::Ignore(Some(70)));
    }

    /// Une box change d'IPv6 à volonté dans son bloc : tout le bloc compte ensemble, et lui seul.
    #[test]
    fn an_ipv6_counts_by_its_block() {
        let mut a = Attempts::new(3, 0);
        let t0 = Instant::now();
        let from = |n: u16| ip(&format!("2a01:e0a:1:2:{n:x}::1"));
        assert_eq!((0..9).filter(|n| a.check(from(*n), true, t0) == Verdict::Allow).count(), 3);
        assert_eq!(a.check(ip("2a01:e0a:1:3::1"), true, t0), Verdict::Allow, "le bloc voisin");
        assert_eq!((subscriber(ip("::ffff:51.77.10.4")), subscriber(ip("51.77.10.4"))), (ip("51.77.10.4"), ip("51.77.10.4")));
    }

    #[test]
    fn this_pc_and_zero_are_never_held_back() {
        let (mut a, mut none, now) = (Attempts::new(1, 0), Attempts::new(0, 0), Instant::now());
        for here in ["127.0.0.1", "::1", "::ffff:127.0.0.1"] {
            assert!((0..100).all(|k| a.check(ip(here), k % 2 == 0, now) == Verdict::Allow), "{here}");
        }
        assert!((0..1000).all(|k| none.check(ip("192.0.2.1"), k % 2 == 0, now) == Verdict::Allow));
    }
}
