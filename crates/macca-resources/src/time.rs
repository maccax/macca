//! Temps local injecté, en µs. Chaque connexion connaît sa session par l'accueil.
use std::collections::VecDeque;
use std::sync::atomic::Ordering::{Acquire, Relaxed, Release};
use std::sync::atomic::{AtomicU64, fence};

pub const SECOND: u64 = 1_000_000;
pub(crate) const PROBE_INTERVAL_US: u64 = SECOND / 2;
const MAX_TRIP_US: u64 = 2 * SECOND;
const HOLDOVER_US: u64 = 2 * SECOND;
// Garder la correction lente pour la gigue usuelle et la fin du rattrapage.
const SLOW_RANGE_US: u64 = 20_000;
// Inclure les deux bornes si l'envoi précède la réponse au même instant.
const PENDING: usize = (MAX_TRIP_US / PROBE_INTERVAL_US) as usize + 1;

#[cfg(test)]
mod tests;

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

struct Sample {
    trip: u64,
    // Chaque sens donne une borne au décalage serveur moins client.
    lower: i128,
    upper: i128,
    received: u64,
}

/// Une lecture commune aux résultats de GetNetworkTimeStatus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ClockStatus {
    pub now_ms: u64,
    pub age_ms: u64,
    pub rtt_ms: u64,
    pub uncertainty_ms: u64,
    pub live: bool,
    pub correction_ms: u64,
}

pub struct Client {
    session: u64,
    number: u64,
    in_flight: VecDeque<Probe>,
    window: VecDeque<Sample>,
    last: Option<(Mark, u64)>,
    // Limite d'extrapolation en temps local, commune aux scripts et aux lecteurs de poses.
    until_local: u64,
    observed_tick: Option<u32>,
    offset: i128,
    target: i128,
    // Intervalle des décalages compatibles au dernier calcul de la cible.
    bounds: (i128, i128),
    compatible: bool,
    local_adjustment: u64,
    time_last: u64,
    sv_last: u64,
}

impl Client {
    pub fn new(session: u64) -> Self {
        Self {
            session,
            number: 0,
            in_flight: VecDeque::with_capacity(PENDING),
            window: VecDeque::with_capacity(8),
            last: None,
            until_local: 0,
            observed_tick: None,
            offset: 0,
            target: 0,
            bounds: (0, 0),
            compatible: false,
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
        if self.in_flight.len() == PENDING {
            self.in_flight.pop_front();
        }
        self.in_flight.push_back(s);
        s
    }
    pub fn receive(&mut self, s: Probe, t1: u64, reply: Mark, t3: u64) -> bool {
        let Some(index) = self.in_flight.iter().position(|p| *p == s) else { return false };
        if reply.session != self.session {
            return false;
        }
        let Some(trip) = t3
            .checked_sub(s.t0)
            .and_then(|n| n.checked_sub(reply.us.checked_sub(t1)?))
        else {
            return false;
        };
        if trip > MAX_TRIP_US
            || reply.sv > reply.grid.rank(reply.us)
            || self
                .last
                .is_some_and(|(m, received)| reply.us < m.us || reply.sv < m.sv || t3 < received)
        {
            return false;
        }
        // Une réponse consomme sa sonde et les plus anciennes, sans perdre les suivantes.
        self.in_flight.drain(..=index);
        self.adjust(t3);
        self.window
            .retain(|sample| t3.saturating_sub(sample.received) <= 8 * SECOND);
        if self.window.len() == 8 {
            self.window.pop_front();
        }
        let sample = Sample {
            trip,
            lower: i128::from(reply.us) - i128::from(t3),
            upper: i128::from(t1) - i128::from(s.t0),
            received: t3,
        };
        let (mut lower, mut upper) = (sample.lower, sample.upper);
        self.compatible = false;
        // Les deux sens n'ont pas nécessairement été rapides sur le même aller-retour.
        // Remonter tant que les bornes concordent, en privilégiant les réponses récentes.
        for prior in self.window.iter().rev() {
            if lower > prior.upper || upper < prior.lower {
                break;
            }
            lower = lower.max(prior.lower);
            upper = upper.min(prior.upper);
            self.compatible = true;
        }
        self.window.push_back(sample);
        self.target = (lower + upper) / 2;
        self.bounds = (lower, upper);
        if self.last.is_none() {
            self.offset = self.target;
        }
        self.last = Some((reply, t3));
        self.until_local = t3.saturating_add(HOLDOVER_US);
        true
    }
    // Un lot date l'avancement du monde, jamais le décalage des horloges. Sans
    // sonde valide, on ne connaît ni la grille ni la correspondance avec l'hôte.
    fn observe_world_tick(&mut self, tick: u32, local: u64) {
        let Some((mark, date)) = self.last else { return };
        if self.observed_tick.replace(tick) == Some(tick) {
            return;
        }
        let base = mark.grid.rank(mark.us);
        let delta = tick.wrapping_sub(base as u32) as i32;
        if delta <= 0 {
            return;
        }
        let server_us = mark.grid.date(base.saturating_add(delta as u64));
        let Ok(sent) = u64::try_from(i128::from(server_us) - self.offset) else { return };
        // Tolérer une petite asymétrie. Même une date en avance ne donne jamais
        // plus de deux secondes à compter de l'observation. Un lot en file a
        // déjà consommé une partie de ce délai avant de parvenir au joueur.
        if sent <= date || sent > local.saturating_add(SECOND / 4) || local.saturating_sub(sent) >= HOLDOVER_US {
            return;
        }
        self.until_local = self.until_local.max(sent.min(local).saturating_add(HOLDOVER_US));
    }
    fn adjust(&mut self, local: u64) {
        // Une première sonde retardée dans un seul sens peut fausser l'heure
        // de 100 ms. À 0,5 % la correction prendrait vingt secondes. Avec au
        // moins deux sondes compatibles, corriger à 4 % la seule part au-delà
        // de 20 ms. Les pas restants avancent à 0,5 %, même sur une lecture rare.
        let step = local.saturating_sub(self.local_adjustment) / 200;
        let mut limit = i128::from(step);
        if self.compatible {
            let excess = self.target.abs_diff(self.offset).saturating_sub(u128::from(SLOW_RANGE_US));
            let fast = excess.div_ceil(8).min(u128::from(step)) as u64;
            limit += i128::from((excess.min(u128::from(fast * 8)) as u64) - fast);
        }
        self.offset += (self.target - self.offset).clamp(-limit, limit);
        self.local_adjustment += step * 200;
    }
    /// Heure serveur estimée, battement estimé, durée depuis la dernière réponse, en µs.
    pub fn read(&mut self, local: u64) -> Option<(u64, u64, u64)> {
        let (mark, date) = self.last?;
        let age = local.saturating_sub(date);
        let extrapolated = local.max(date).min(self.until_local);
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

    /// Sous l'hypothèse d'horloges de même fréquence, les deux bornes suivent
    /// l'heure locale, même si l'estimation publiée est lissée ou plafonnée.
    pub(crate) fn status(&mut self, local: u64) -> Option<ClockStatus> {
        let (us, _, age) = self.read(local)?;
        let now_ms = us / 1000;
        // Prendre le décalage de la valeur réellement rendue, troncature comprise.
        let shown = i128::from(now_ms) * 1000 - i128::from(local);
        let (lower, upper) = self.bounds;
        let error = shown.abs_diff(lower).max(shown.abs_diff(upper));
        Some(ClockStatus {
            now_ms,
            age_ms: age.div_ceil(1000),
            rtt_ms: self.window.back()?.trip.div_ceil(1000),
            uncertainty_ms: error.div_ceil(1000) as u64,
            live: local < self.until_local,
            correction_ms: (i128::from(us) - i128::from(local)).abs_diff(self.target).div_ceil(1000) as u64,
        })
    }

    pub(crate) fn publish(&mut self, local: u64, tick: Option<u32>, clock: &ServerClock) {
        if let Some(tick) = tick {
            self.observe_world_tick(tick, local);
        }
        if let (Some((us, _, _)), Some(grid)) = (self.read(local), self.grid()) {
            let offset = i128::from(us) - i128::from(local.min(self.until_local));
            clock.write(offset.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64, Some(grid), self.until_local);
        }
    }
    pub fn rtt_best(&self) -> Option<u64> {
        self.window.iter().map(|e| e.trip).min()
    }
    /// La grille du serveur, connue dès la première réponse.
    pub fn grid(&self) -> Option<Grid> {
        self.last.map(|(m, _)| m.grid)
    }
}

/// L'heure du serveur estimée par la couche client, lisible de tout fil sans attendre
/// (le jeu en date ses poses). La couche est le seul écrivain. Pendant sa mise à
/// jour, les lecteurs gardent accès à la dernière publication complète.
#[derive(Clone)]
pub struct ServerClock(std::sync::Arc<ClockShare>);

struct ClockShare {
    local: crate::clock::Clock,
    seq: AtomicU64,
    slots: [ClockSlot; 2],
}

#[derive(Default)]
struct ClockSlot {
    /// Heure du serveur moins heure locale, en µs (un i64).
    offset_us: AtomicU64,
    until_local: AtomicU64,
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
            slots: Default::default(),
        }))
    }

    fn write(&self, offset_us: i64, grid: Option<Grid>, until_local: u64) {
        self.write_with(offset_us, grid, until_local, || {});
    }

    fn write_with(&self, offset_us: i64, grid: Option<Grid>, until_local: u64, before_publish: impl FnOnce()) {
        let next = self.0.seq.load(Relaxed).wrapping_add(1);
        let c = &self.0.slots[(next & 1) as usize];
        // Un lecteur très lent peut encore lire cette case deux publications
        // après son choix. S'il voit une nouvelle valeur, la barrière de sa
        // relecture lui fait voir aussi au moins le changement de numéro précédent.
        fence(Release);
        c.offset_us.store(offset_us as u64, Relaxed);
        c.until_local.store(until_local, Relaxed);
        c.origin_us.store(grid.map_or(0, |g| g.us_origin), Relaxed);
        c.origin_tick.store(grid.map_or(0, |g| g.sv_origin), Relaxed);
        c.hz.store(grid.map_or(0, |g| u64::from(g.hz)), Relaxed);
        before_publish();
        self.0.seq.store(next, Release);
    }

    pub(crate) fn clear(&self) {
        self.write(0, None, 0);
    }

    /// Décalage, grille et limite d'extrapolation lus ensemble, sans attendre.
    fn read(&self) -> Option<(i64, Grid, u64)> {
        for _ in 0..64 {
            let s = self.0.seq.load(Acquire);
            let c = &self.0.slots[(s & 1) as usize];
            let offset = c.offset_us.load(Relaxed) as i64;
            let until_local = c.until_local.load(Relaxed);
            let (origin_us, origin_tick, hz) =
                (c.origin_us.load(Relaxed), c.origin_tick.load(Relaxed), c.hz.load(Relaxed));
            // (Les lectures ci-dessus avant la relecture du compteur.)
            fence(Acquire);
            if self.0.seq.load(Relaxed) == s {
                return Grid::new(u32::try_from(hz).ok()?, origin_us, origin_tick).map(|g| (offset, g, until_local));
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
        self.read().map(|(_, g, _)| g.hz)
    }

    /// Le battement du serveur à cette heure locale, et le temps écoulé depuis son début (µs).
    pub fn at(&self, local_us: u64) -> Option<(u64, u16)> {
        let (offset, grid, until_local) = self.read()?;
        let us = u64::try_from(i128::from(local_us.min(until_local)) + i128::from(offset)).ok()?;
        let tick = grid.rank(us);
        Some((tick, u16::try_from(us.saturating_sub(grid.date(tick))).unwrap_or(u16::MAX)))
    }

    pub fn now(&self) -> Option<(u64, u16)> {
        self.at(self.local_us())
    }
}
