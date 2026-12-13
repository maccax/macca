//! Temps local injecté, en µs. Chaque connexion connaît sa session par l'accueil.
use std::collections::VecDeque;
use std::sync::atomic::Ordering::{Acquire, Relaxed, Release};
use std::sync::atomic::{AtomicU64, fence};

pub const SECOND: u64 = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid {
    pub us_origin: u64,
    pub sv_origin: u64,
    pub hz: u32,
}

impl Grid {
    pub fn new(hz: u32, us_origin: u64, sv_origin: u64) -> Option<Self> {
        (30..=120).contains(&hz).then_some(Self {
            us_origin,
            sv_origin,
            hz,
        })
    }
    pub fn rank(self, us: u64) -> u64 {
        let n = u128::from(us.saturating_sub(self.us_origin)) * u128::from(self.hz);
        self.sv_origin.saturating_add((n / u128::from(SECOND)) as u64)
    }
    pub fn date(self, sv: u64) -> u64 {
        let n = u128::from(sv.saturating_sub(self.sv_origin)) * u128::from(SECOND);
        let delta = u64::try_from(n.div_ceil(u128::from(self.hz))).unwrap_or(u64::MAX);
        self.us_origin.saturating_add(delta)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    pub session: u64,
    pub grid: Grid,
    pub sv: u64,
    pub us: u64,
}

pub struct Server {
    pub session: u64,
    pub grid: Grid,
    pub sv: u64,
}

impl Server {
    pub fn beat(&mut self, us: u64, mut simulate: impl FnMut(u64, u64)) -> u64 {
        let delay = self.grid.rank(us);
        for _ in 0..delay.saturating_sub(self.sv).min(4) {
            self.sv += 1;
            simulate(self.sv, self.grid.date(self.sv));
        }
        delay.saturating_sub(self.sv)
    }
    pub fn mark(&self, us: u64) -> Mark {
        Mark {
            session: self.session,
            grid: self.grid,
            sv: self.sv,
            us,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Probe {
    pub session: u64,
    pub number: u64,
    pub t0: u64,
}

pub struct Client {
    session: u64,
    number: u64,
    in_flight: Option<Probe>,
    // (RTT réseau, décalage signé, heure locale de réception)
    window: VecDeque<(u64, i128, u64)>,
    last: Option<(Mark, u64)>,
    offset: i128,
    target: i128,
    local_adjustment: u64,
    time_last: u64,
    sv_last: u64,
}

impl Client {
    pub fn new(session: u64) -> Self {
        Self {
            session,
            number: 0,
            in_flight: None,
            window: VecDeque::new(),
            last: None,
            offset: 0,
            target: 0,
            local_adjustment: 0,
            time_last: 0,
            sv_last: 0,
        }
    }
    pub fn probe(&mut self, local_us: u64) -> Probe {
        self.number += 1;
        let s = Probe {
            session: self.session,
            number: self.number,
            t0: local_us,
        };
        self.in_flight = Some(s);
        s
    }
    pub fn receive(&mut self, s: Probe, t1: u64, reply: Mark, t3: u64) -> bool {
        if self.in_flight != Some(s) || reply.session != self.session {
            return false;
        }
        let Some(trip) = t3
            .checked_sub(s.t0)
            .and_then(|n| n.checked_sub(reply.us.checked_sub(t1)?))
        else {
            return false;
        };
        if trip > 2 * SECOND
            || reply.sv > reply.grid.rank(reply.us)
            || self
                .last
                .is_some_and(|(m, _)| reply.us < m.us || reply.sv < m.sv)
        {
            return false;
        }
        self.in_flight = None;
        self.adjust(t3);
        let offset = (i128::from(t1) - i128::from(s.t0) + i128::from(reply.us) - i128::from(t3)) / 2;
        self.window
            .retain(|&(_, _, date)| t3.saturating_sub(date) <= 8 * SECOND);
        if self.window.len() == 8 {
            self.window.pop_front();
        }
        self.window.push_back((trip, offset, t3));
        self.target = self.window.iter().rev().min_by_key(|e| e.0).unwrap().1;
        if self.last.is_none() {
            self.offset = self.target;
        }
        self.last = Some((reply, t3));
        true
    }
    fn adjust(&mut self, local: u64) {
        // Correction de fréquence de ±0,5 % maximum. Conserver le reste sub-200 µs.
        let step = local.saturating_sub(self.local_adjustment) / 200;
        let limit = i128::from(step);
        self.offset += (self.target - self.offset).clamp(-limit, limit);
        self.local_adjustment += step * 200;
    }
    /// Heure serveur estimée, battement estimé, durée depuis la dernière réponse, en µs.
    pub fn read(&mut self, local: u64) -> Option<(u64, u64, u64)> {
        let (mark, date) = self.last?;
        let age = local.saturating_sub(date);
        let extrapolated = date.saturating_add(age.min(2 * SECOND));
        self.adjust(extrapolated);
        let us = (i128::from(extrapolated) + self.offset).clamp(0, i128::from(u64::MAX)) as u64;
        self.time_last = self.time_last.max(us);
        let supplement = mark
            .grid
            .rank(us)
            .saturating_sub(mark.grid.rank(mark.us));
        self.sv_last = self.sv_last.max(mark.sv.saturating_add(supplement));
        Some((self.time_last, self.sv_last, age))
    }
    pub fn rtt_best(&self) -> Option<u64> {
        self.window.iter().map(|e| e.0).min()
    }
    /// La grille du serveur, connue dès la première réponse.
    pub fn grid(&self) -> Option<Grid> {
        self.last.map(|(m, _)| m.grid)
    }
}

/// L'heure du serveur estimée par la couche client, lisible de tout fil sans attendre
/// (le jeu en date ses poses). Un seul écrivain, la couche ; les lecteurs relisent pendant une écriture.
#[derive(Clone)]
pub struct ServerClock(std::sync::Arc<ClockShare>);

struct ClockShare {
    local: crate::clock::Clock,
    seq: AtomicU64,
    /// Heure du serveur moins heure locale, en µs (un i64).
    offset_us: AtomicU64,
    origin_us: AtomicU64,
    origin_tick: AtomicU64,
    /// 0 : pas encore d'estimation.
    hz: AtomicU64,
}

impl ServerClock {
    pub(crate) fn new(local: crate::clock::Clock) -> ServerClock {
        ServerClock(std::sync::Arc::new(ClockShare {
            local,
            seq: AtomicU64::new(0),
            offset_us: AtomicU64::new(0),
            origin_us: AtomicU64::new(0),
            origin_tick: AtomicU64::new(0),
            hz: AtomicU64::new(0),
        }))
    }

    fn write(&self, offset_us: i64, grid: Option<Grid>) {
        let c = &self.0;
        let s = c.seq.load(Relaxed);
        c.seq.store(s + 1, Relaxed);
        fence(Release);
        c.offset_us.store(offset_us as u64, Relaxed);
        c.origin_us.store(grid.map_or(0, |g| g.us_origin), Relaxed);
        c.origin_tick.store(grid.map_or(0, |g| g.sv_origin), Relaxed);
        c.hz.store(grid.map_or(0, |g| u64::from(g.hz)), Relaxed);
        c.seq.store(s + 2, Release);
    }

    pub(crate) fn publish(&self, offset_us: i64, grid: Grid) {
        self.write(offset_us, Some(grid));
    }

    pub(crate) fn clear(&self) {
        self.write(0, None);
    }

    /// (décalage, grille), sans attendre : `None` sans estimation, ou si l'écrivain tient la place trop longtemps.
    fn read(&self) -> Option<(i64, Grid)> {
        let c = &self.0;
        for _ in 0..64 {
            let s = c.seq.load(Acquire);
            if s % 2 == 1 {
                std::hint::spin_loop();
                continue;
            }
            let offset = c.offset_us.load(Relaxed) as i64;
            let (origin_us, origin_tick, hz) =
                (c.origin_us.load(Relaxed), c.origin_tick.load(Relaxed), c.hz.load(Relaxed));
            // (Les lectures ci-dessus avant la relecture du compteur.)
            fence(Acquire);
            if c.seq.load(Relaxed) == s {
                return Grid::new(u32::try_from(hz).ok()?, origin_us, origin_tick).map(|g| (offset, g));
            }
        }
        None
    }

    /// L'horloge locale de la couche, en µs : celle qu'attend [`ServerClock::at`].
    pub fn local_us(&self) -> u64 {
        self.0.local.micros()
    }

    /// Les battements par seconde du serveur.
    pub fn hz(&self) -> Option<u32> {
        self.read().map(|(_, g)| g.hz)
    }

    /// Le battement du serveur à cette heure locale, et le temps écoulé depuis son début (µs).
    pub fn at(&self, local_us: u64) -> Option<(u64, u16)> {
        let (offset, grid) = self.read()?;
        let us = u64::try_from(i128::from(local_us) + i128::from(offset)).ok()?;
        let tick = grid.rank(us);
        Some((tick, u16::try_from(us.saturating_sub(grid.date(tick))).unwrap_or(u16::MAX)))
    }

    pub fn now(&self) -> Option<(u64, u16)> {
        self.at(self.local_us())
    }
}
