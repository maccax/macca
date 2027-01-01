//! Une voiture garée que quelqu'un bouscule. Ma copie vient de bouger : le serveur la confie à celui qui la pousse (`EntityMessage::Push`), le temps qu'elle s'arrête ; les autres la voient bouger,
//! et elle se gare là où elle finit, pour tous. Avant, chacun la remettait à sa place en plusieurs sauts, et le serveur n'en savait rien (01/01/2027). Le reste est au
//! serveur (`pushes.rs`) et à la population, qui la publie pendant ce temps.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// Ce serveur les confie (`sync_pushVehicles`, dit par `Rules`) ; un serveur d'avant ne le dit pas.
static ALLOWED: AtomicBool = AtomicBool::new(false);

pub fn allow(on: bool) {
    ALLOWED.store(on, Relaxed);
}

pub fn allowed() -> bool {
    ALLOWED.load(Relaxed)
}

/// À l'arrêt, elle va moins vite que ça, et depuis tant.
pub const STILL_MPS: f32 = 0.08;
const SETTLED_MS: u64 = 400;
/// Son conducteur en descend : plus vite que ça, elle roule encore.
pub const ROLLS_MPS: f32 = 1.5;
/// Déplacée ou tournée de plus que ça, on l'a bousculée. Un bateau flotte : il bouge tout seul.
pub const MOVED_M: f32 = 0.12;
pub const AFLOAT_M: f32 = 1.5;
const TURNED: f32 = 0.05;
/// Aussi loin de la place que dit le serveur, elle n'y est pas encore arrivée.
const ARRIVED_M: f32 = 1.0;
/// D'une image à l'autre : un script l'a déplacée, personne ne l'a poussée.
const LEAP_M: f32 = 3.0;
/// Celle que je viens de lâcher a roulé jusque-là avant que le serveur la gare.
const ROLLED_M: f32 = 60.0;
/// Bousculée, elle reste libre le temps que quelqu'un la prenne ; sinon elle revient à sa place, et ne se demande plus avant un moment.
const FREE_MS: u64 = 1500;
const AGAIN_MS: u64 = 4000;
/// Qui conduit tout contre elle la prend aussitôt. Les autres lui laissent ce temps, puis le plus proche la prend.
const GRACE_MS: u64 = 400;
pub const TOUCHING_M: f32 = 12.0;

/// Ce que le jeu montre d'une copie garée.
#[derive(Clone, Copy, Debug)]
pub struct Parked {
    pub at: [f32; 3],
    pub speed: f32,
    /// Là où le serveur la dit.
    pub wanted: [f32; 3],
    pub moved_m: f32,
    /// Jamais conduite : elle descend encore sur ses roues, ou remonte sur son socle. Sa hauteur ne dit rien.
    pub new: bool,
}

#[derive(Debug, Default)]
pub struct Push {
    /// Sa place à l'arrêt, ici, et son cap.
    rest: Option<([f32; 3], f32)>,
    still_ms: Option<u64>,
    last: Option<[f32; 3]>,
    bumped_ms: Option<u64>,
    asked: bool,
    again_ms: u64,
    /// Elle me revient (je la conduisais, ou je l'ai poussée), et roule peut-être encore : elle n'a pas à s'arrêter d'abord, et c'est à moi de la demander.
    mine: bool,
}

pub fn speed(v: [f32; 3]) -> f32 {
    v.iter().map(|x| x * x).sum::<f32>().sqrt()
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}

fn turn(a: f32, b: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    ((a - b + PI).rem_euclid(TAU) - PI).abs()
}

impl Push {
    /// Je viens de la lâcher : la vraie, dans mon jeu.
    pub fn mine() -> Push {
        Push { mine: true, ..Push::default() }
    }

    /// À chaque image d'une copie garée : vrai tant qu'il faut la laisser bouger. `yaw` : son cap, lu seulement quand il sert.
    pub fn is_bumped(&mut self, c: &Parked, yaw: impl Fn() -> f32, now: u64) -> bool {
        let leapt = self.last.replace(c.at).is_some_and(|before| distance(before, c.at) > LEAP_M);
        if let Some(since) = self.bumped_ms {
            if now < since + FREE_MS && !leapt {
                return true;
            }
            *self = Push { again_ms: now + AGAIN_MS, last: self.last, ..Push::default() };
            return false;
        }
        if leapt {
            (self.rest, self.still_ms, self.mine) = (None, None, false);
            return false;
        }
        if self.mine && self.rest.is_none() {
            self.mine = distance(c.at, c.wanted) < ROLLED_M;
            self.rest = self.mine.then(|| (c.wanted, yaw()));
        }
        let Some((rest, turned)) = self.rest else {
            if c.speed > STILL_MPS || distance(c.at, c.wanted) > ARRIVED_M {
                self.still_ms = None;
            } else if now >= *self.still_ms.get_or_insert(now) + SETTLED_MS {
                self.rest = Some((c.at, yaw()));
            }
            return false;
        };
        let from = if c.new { [rest[0], rest[1], c.at[2]] } else { rest };
        if distance(from, c.at) <= c.moved_m && (c.speed <= STILL_MPS || turn(turned, yaw()) <= TURNED) {
            return false;
        }
        if now < self.again_ms {
            (self.rest, self.still_ms) = (None, None);
            return false;
        }
        self.bumped_ms = Some(now);
        true
    }

    /// Bousculée, et pas encore demandée.
    pub fn waits(&self) -> bool {
        self.bumped_ms.is_some() && !self.asked
    }

    /// Est-ce à moi de la demander ? Une seule fois. `touching` : je conduis tout contre elle ; `nearest` : aucun joueur n'en est plus près.
    pub fn asks(&mut self, touching: bool, nearest: impl FnOnce() -> bool, now: u64) -> bool {
        let Some(since) = self.bumped_ms.filter(|_| !self.asked) else { return false };
        self.asked = touching || self.mine || now >= since + GRACE_MS && nearest();
        self.asked
    }
}

/// La copie des autres : ils n'apprennent qu'après coup qu'on l'a poussée. Elle rejoint sa route depuis là où elle est, de moins en moins vite, comme une voiture qui freine.
/// Avant, elle y sautait (0,52 m en une image, série du 01/01/2027).
#[derive(Clone, Copy, Debug)]
pub struct Glide {
    since_ms: u64,
    for_ms: f32,
    /// Ce qui l'en séparait au départ : à plat, et son cap.
    away: [f32; 2],
    turned: f32,
}

/// Son freinage, en m/s², et le temps qu'elle y met au plus.
const GLIDE_BRAKE: f32 = 8.0;
const GLIDE_MS: std::ops::RangeInclusive<f32> = 100.0..=600.0;
/// Plus près, rien ne se voit ; plus loin, un script l'a emmenée : elle y est remise d'un coup.
const GLIDE_M: std::ops::Range<f32> = 0.05..8.0;

impl Glide {
    /// `at` et `route` : sa place et son cap, et ceux de sa route à cet instant.
    pub fn new(at: ([f32; 3], f32), route: ([f32; 3], f32), now: u64) -> Option<Glide> {
        use std::f32::consts::{PI, TAU};
        let away = [at.0[0] - route.0[0], at.0[1] - route.0[1]];
        let turned = (at.1 - route.1 + PI).rem_euclid(TAU) - PI;
        let far = away[0].hypot(away[1]);
        let for_ms = ((2.0 * far / GLIDE_BRAKE).sqrt() * 1000.0).clamp(*GLIDE_MS.start(), *GLIDE_MS.end());
        (GLIDE_M.contains(&far) || far < GLIDE_M.start && turned.abs() > TURNED).then_some(Glide { since_ms: now, for_ms, away, turned })
    }

    /// Ce qui l'en sépare encore, à plat et en cap, et la vitesse qui l'y mène. Rien : elle y est.
    pub fn left(&self, now: u64) -> Option<([f32; 2], f32, [f32; 2])> {
        let k = 1.0 - now.saturating_sub(self.since_ms) as f32 / self.for_ms;
        (k > 0.0).then(|| (self.away.map(|x| x * k * k), self.turned * k * k, self.away.map(|x| -2000.0 * x * k / self.for_ms)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: [f32; 3] = [100.0, 50.0, 8.0];

    fn parked(x: f32, speed: f32) -> Parked {
        Parked { at: [x, 50.0, 8.0], speed, wanted: HOME, moved_m: MOVED_M, new: false }
    }

    impl Push {
        fn sees(&mut self, c: Parked, now: u64) -> bool {
            self.is_bumped(&c, || 3.1, now)
        }
    }

    /// Garée depuis une demi-seconde.
    fn settled() -> Push {
        let mut p = Push::default();
        for now in [1000, 1200, 1400] {
            assert!(!p.sees(parked(100.02, 0.0), now));
        }
        p
    }

    #[test]
    fn who_drives_into_it_asks_at_once_and_only_once() {
        let mut p = settled();
        assert!(!p.sees(parked(100.10, 0.5), 2000), "elle tremble sur ses ressorts");
        assert!(p.sees(parked(100.30, 1.5), 2016) && p.waits());
        assert!(p.asks(true, || unreachable!(), 2016));
        assert!(!p.waits() && !p.asks(true, || true, 2032));
        assert!(p.sees(parked(102.0, 1.0), 3000), "laissée libre en attendant la réponse");
    }

    #[test]
    fn the_others_let_them_then_the_nearest_asks() {
        let mut p = settled();
        assert!(p.sees(parked(100.30, 1.5), 2000));
        assert!(!p.asks(false, || unreachable!(), 2300));
        assert!(!p.asks(false, || false, 2500), "un autre en est plus près");
        assert!(p.asks(false, || true, 2600));
    }

    #[test]
    fn nobody_took_it_so_it_goes_home_for_a_while() {
        let mut p = settled();
        assert!(p.sees(parked(100.30, 1.5), 2000) && p.sees(parked(100.8, 0.0), 3400));
        assert!(!p.sees(parked(100.8, 0.0), 3600), "elle revient à sa place");
        // Remise à sa place, bousculée de nouveau tout de suite : pas encore ; puis si.
        for now in [3700, 4200] {
            assert!(!p.sees(parked(100.0, 0.0), now));
        }
        assert!(!p.sees(parked(100.4, 1.0), 4300));
        for now in [7000, 7600] {
            assert!(!p.sees(parked(100.0, 0.0), now));
        }
        assert!(p.sees(parked(100.4, 1.0), 7700));
    }

    #[test]
    fn only_a_shove_counts() {
        let mut p = settled();
        assert!(!p.sees(parked(180.0, 0.0), 2000), "un script l'a déplacée d'un coup");
        let mut p = Push::default();
        for now in [1000, 1500, 2000] {
            assert!(!p.sees(parked(104.0, 0.0), now), "pas encore à sa place");
        }
        assert!(p.rest.is_none());
        let mut p = settled();
        assert!(!p.sees(Parked { moved_m: AFLOAT_M, ..parked(100.9, 0.4) }, 2000), "un bateau sur ses vagues");
        assert!(p.is_bumped(&parked(100.02, 0.4), || -3.1, 2016), "tournée sur place, de part et d'autre du demi-tour");
    }

    /// Née à un mètre du sol, elle y descend, ou son socle la reprend : personne ne l'a touchée (une sur cinq se demandait). Poussée de côté, si.
    #[test]
    fn a_new_car_settling_on_its_wheels_is_not_shoved() {
        for z in [7.6, 7.0, 9.2] {
            let mut p = settled();
            assert!(!p.sees(Parked { at: [100.02, 50.0, z], new: true, ..parked(0.0, 1.5) }, 2000), "{z}");
            assert!(p.sees(Parked { at: [100.30, 50.0, z], new: true, ..parked(0.0, 1.5) }, 2016));
        }
        assert!(settled().sees(Parked { at: [100.02, 50.0, 7.6], ..parked(0.0, 1.5) }, 2000), "conduite, puis soulevée ou enfoncée");
    }

    /// Apprise après coup, la poussée se rattrape sans saut, à 22 images par seconde aussi : chaque image avance moins que la précédente, à la vitesse dite, et elle finit sur sa route.
    #[test]
    fn a_late_shove_is_caught_up_without_a_leap() {
        assert!(Glide::new((HOME, 3.1), ([100.03, 50.0, 8.4], 3.12), 1000).is_none(), "sur ses ressorts");
        assert!(Glide::new((HOME, 3.1), ([100.0, 50.0, 8.0], 2.9), 1000).is_some(), "tournée sur place");
        assert!(Glide::new((HOME, 3.1), ([100.0, 90.0, 8.0], 3.1), 1000).is_none(), "emmenée plus loin");
        for far in [0.17, 0.52, 1.6, 4.0] {
            let g = Glide::new((HOME, -3.1), ([100.0 + far, 50.0, 8.0], 3.1), 1000).unwrap();
            let (away, turned, speed) = g.left(1000).unwrap();
            assert!((away[0] + far).abs() < 1e-4 && (turned - 0.083).abs() < 0.001, "elle part de là où elle est, par le petit côté : {away:?}, {turned}");
            assert!(speed[0] > 0.0 && speed[1] == 0.0, "vers sa route");
            let (mut before, mut steps) = (away[0], Vec::new());
            for now in (1045..1700).step_by(45) {
                let (here, ..) = g.left(now).unwrap_or_default();
                steps.push(here[0] - before);
                before = here[0];
            }
            assert_eq!(before, 0.0, "arrivée");
            assert!(steps.windows(2).all(|w| w[1] <= w[0] + 1e-4), "{far} m : {steps:?}");
            assert!(steps[0] < 0.36 * far.max(0.5), "{far} m : {steps:?}");
        }
    }

    /// Je saute d'une voiture qui roule, ou je la rends et elle est poussée de nouveau : elle continue, sans attendre.
    #[test]
    fn the_one_i_just_let_go_rolls_on() {
        let mut p = Push::mine();
        assert!(!p.sees(parked(100.0, 9.0), 50));
        assert!(p.sees(parked(100.5, 9.0), 66) && p.asks(false, || unreachable!(), 66));
        let mut p = Push::mine();
        assert!(!p.sees(parked(180.0, 0.0), 50), "un script l'a emmenée");
    }
}
