//! Les zones de la population : chaque
//! joueur reçoit la population d'un fournisseur, lui-même ou un joueur de son instance à moins de `join_m`. Au-delà de
//! `leave_m` de son fournisseur, il fournit la sienne ; deux fournisseurs à moins de `join_m` n'en font plus qu'un, celui
//! qui était là. Un changement tient au moins `dwell_us`, sauf au-delà de deux fois `leave_m`.

use std::collections::BTreeMap;

/// Les rayons et l'attente (`population_areaJoinMeters`, `population_areaLeaveMeters`, `population_areaDwellMs`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AreaSettings {
    pub join_m: f32,
    pub leave_m: f32,
    pub dwell_us: u64,
}

impl Default for AreaSettings {
    fn default() -> AreaSettings {
        AreaSettings { join_m: 100.0, leave_m: 160.0, dwell_us: 10_000_000 }
    }
}

/// Les places sont relevées à ce pas, pour savoir qui est venu et qui était là.
const TRACK_US: u64 = 5_000_000;
/// Deux fournisseurs se rejoignent : celui qui a bougé d'autant de plus que l'autre en 5 à 10 s le suit.
const MOVED_MARGIN_M: f32 = 15.0;

#[derive(Clone, Copy, Debug)]
struct Track {
    at: [f32; 3],
    instance: u32,
    /// La place d'il y a 5 à 10 s, et la plus récente des deux relevées, avec son heure.
    older: [f32; 3],
    newer: [f32; 3],
    newer_us: u64,
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

#[derive(Debug, Default)]
pub struct Areas {
    s: AreaSettings,
    /// Chaque joueur placé, et celui dont il reçoit la population (lui-même : il la fournit).
    source: BTreeMap<u32, u32>,
    track: BTreeMap<u32, Track>,
    /// Le dernier changement de source de chacun : quand, et vers qui.
    changed: BTreeMap<u32, (u64, u32)>,
    now_us: u64,
}

impl Areas {
    pub fn new(s: AreaSettings) -> Areas {
        Areas { s, ..Areas::default() }
    }

    /// Celui dont ce joueur reçoit la population ; `None` : pas encore placé.
    pub fn source_of(&self, player: u32) -> Option<u32> {
        self.source.get(&player).copied()
    }

    pub fn provides(&self, player: u32) -> bool {
        self.source_of(player) == Some(player)
    }

    /// Ceux qui reçoivent la population de `provider`, lui exclu.
    pub fn followers(&self, provider: u32) -> impl Iterator<Item = u32> + '_ {
        self.source.iter().filter(move |&(&p, &s)| s == provider && p != provider).map(|(&p, _)| p)
    }

    /// Tous les placés, avec leur source.
    pub fn sources(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.source.iter().map(|(&p, &s)| (p, s))
    }

    /// Les joueurs placés et leur place (instance, position) ; un absent de la liste n'est plus placé. Rend chaque changement :
    /// (joueur, nouvelle source).
    pub fn place(&mut self, players: &[(u32, u32, [f32; 3])], now_us: u64) -> Vec<(u32, Option<u32>)> {
        self.track.retain(|p, _| players.iter().any(|(q, ..)| q == p));
        for &(player, instance, at) in players {
            match self.track.get_mut(&player) {
                Some(t) => {
                    (t.at, t.instance) = (at, instance);
                    if now_us.saturating_sub(t.newer_us) >= TRACK_US {
                        (t.older, t.newer, t.newer_us) = (t.newer, at, now_us);
                    }
                }
                None => {
                    self.track.insert(player, Track { at, instance, older: at, newer: at, newer_us: now_us });
                }
            }
        }
        self.now_us = self.now_us.max(now_us);
        self.assign()
    }

    /// Il part : ceux qui le suivaient se replacent.
    pub fn remove(&mut self, player: u32) -> Vec<(u32, Option<u32>)> {
        self.track.remove(&player);
        self.assign()
    }

    /// Sa source a changé il y a moins de `dwell_us` (un joueur qui sautait d'un bord à l'autre changeait 13 fois de
    /// source, et chaque passage refaisait naître la population en double).
    fn settling(&self, player: u32) -> bool {
        let now = self.source.get(&player).copied();
        self.changed.get(&player).is_some_and(|&(at, s)| Some(s) == now && self.now_us.saturating_sub(at) < self.s.dwell_us)
    }

    /// Le chemin parcouru en 5 à 10 s.
    fn moved(&self, player: u32) -> f32 {
        self.track.get(&player).map_or(0.0, |t| distance(t.at, t.older))
    }

    /// La distance entre deux joueurs de la même instance ; `None` : instances différentes ou pas placés.
    fn between(&self, a: u32, b: u32) -> Option<f32> {
        let (ta, tb) = (self.track.get(&a)?, self.track.get(&b)?);
        (ta.instance == tb.instance).then(|| distance(ta.at, tb.at))
    }

    fn providers(&self) -> Vec<u32> {
        self.source.iter().filter(|(p, s)| p == s).map(|(&p, _)| p).collect()
    }

    fn assign(&mut self) -> Vec<(u32, Option<u32>)> {
        let before = self.source.clone();
        let track = &self.track;
        self.source.retain(|p, _| track.contains_key(p));
        // Deux fournisseurs qui se rejoignent : celui qui est venu suit celui qui était là (le plus petit numéro si aucun n'a
        // beaucoup bougé) ; la place garde sa population.
        loop {
            let providers = self.providers();
            let mut merged = None;
            'pairs: for (i, &a) in providers.iter().enumerate() {
                for &b in &providers[i + 1..] {
                    if self.between(a, b).is_none_or(|d| d >= self.s.join_m) {
                        continue;
                    }
                    let loser = if self.moved(a) > self.moved(b) + MOVED_MARGIN_M { a } else { b };
                    if self.settling(loser) {
                        continue;
                    }
                    merged = Some((loser, if loser == a { b } else { a }));
                    break 'pairs;
                }
            }
            let Some((loser, winner)) = merged else { break };
            self.source.insert(loser, winner);
        }
        // Les suiveurs : leur fournisseur fournit encore, dans leur instance, à portée.
        let far = 2.0 * self.s.leave_m;
        let lost: Vec<u32> = self
            .source
            .iter()
            .filter(|(p, s)| p != s)
            .filter(|&(&p, &s)| {
                let kept = self.source.get(&s) == Some(&s)
                    && self.between(p, s).is_some_and(|d| d <= self.s.leave_m || (self.settling(p) && d <= far));
                !kept
            })
            .map(|(&p, _)| p)
            .collect();
        for p in lost {
            self.source.remove(&p);
        }
        // Les autres : le fournisseur le plus proche à moins de `join_m`, sinon ils fournissent (les plus petits numéros d'abord).
        let unplaced: Vec<u32> = self.track.keys().copied().filter(|p| !self.source.contains_key(p)).collect();
        for p in unplaced {
            let nearest = self
                .providers()
                .into_iter()
                .filter_map(|q| Some((self.between(p, q)?, q)))
                .filter(|&(d, _)| d < self.s.join_m)
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            self.source.insert(p, nearest.map_or(p, |(_, q)| q));
        }
        let mut changes = Vec::new();
        for &p in before.keys().chain(self.source.keys()) {
            let now = self.source.get(&p).copied();
            if before.get(&p).copied() != now && !changes.iter().any(|&(q, _)| q == p) {
                changes.push((p, now));
            }
        }
        for &(p, now) in &changes {
            match now {
                Some(s) => {
                    self.changed.insert(p, (self.now_us, s));
                }
                None => {
                    self.changed.remove(&p);
                }
            }
        }
        changes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: u64 = 1_000_000;

    fn at(x: f32) -> [f32; 3] {
        [x, 0.0, 0.0]
    }

    #[test]
    fn a_lone_player_provides_and_a_newcomer_follows() {
        let mut a = Areas::new(AreaSettings::default());
        assert_eq!(a.place(&[(1, 0, at(0.0))], 0), [(1, Some(1))]);
        assert_eq!(a.place(&[(1, 0, at(0.0)), (2, 0, at(60.0))], S), [(2, Some(1))]);
        assert!(a.provides(1) && !a.provides(2));
        assert_eq!(a.followers(1).collect::<Vec<_>>(), [2]);
        // Pas encore placé : aucune source.
        assert_eq!(a.source_of(3), None);
    }

    #[test]
    fn a_follower_leaves_past_160_m_once_settled_and_never_past_320_m() {
        let mut a = Areas::new(AreaSettings::default());
        a.place(&[(1, 0, at(0.0)), (2, 0, at(50.0))], 0);
        assert!(a.place(&[(1, 0, at(0.0)), (2, 0, at(150.0))], S).is_empty(), "sous 160 m : il suit encore");
        assert!(a.place(&[(1, 0, at(0.0)), (2, 0, at(200.0))], 2 * S).is_empty(), "arrivé il y a moins de 10 s : il suit encore");
        assert_eq!(a.place(&[(1, 0, at(0.0)), (2, 0, at(330.0))], 3 * S), [(2, Some(2))], "au-delà de 320 m : tout de suite");
        // Revenu tout près, il a changé il y a moins de 10 s : il fournit encore, sans fusion.
        assert!(a.place(&[(1, 0, at(0.0)), (2, 0, at(40.0))], 4 * S).is_empty());
        assert_eq!(a.place(&[(1, 0, at(0.0)), (2, 0, at(40.0))], 14 * S), [(2, Some(1))], "installé : il rejoint celui qui était là");
        // Installé, il s'éloigne à 170 m : il fournit.
        assert_eq!(a.place(&[(1, 0, at(0.0)), (2, 0, at(170.0))], 30 * S), [(2, Some(2))]);
    }

    #[test]
    fn two_providers_meeting_keep_the_one_that_was_there() {
        let mut a = Areas::new(AreaSettings::default());
        a.place(&[(1, 0, at(0.0)), (2, 0, at(500.0))], 0);
        assert!(a.provides(1) && a.provides(2));
        // Le 1 roule vers le 2, qui ne bouge pas : le 1 suit le 2.
        let mut changes = Vec::new();
        for (k, x) in [100.0, 200.0, 300.0, 380.0, 440.0].into_iter().enumerate() {
            changes = a.place(&[(1, 0, at(x)), (2, 0, at(500.0))], 20 * S + k as u64 * 5 * S);
        }
        assert_eq!(changes, [(1, Some(2))]);
        // Aucun n'a bougé (le 4 revient d'une mission, au même endroit) : le plus petit numéro reste.
        let mut b = Areas::new(AreaSettings::default());
        b.place(&[(3, 0, at(0.0)), (4, 9, at(50.0))], 0);
        assert!(b.provides(3) && b.provides(4));
        assert_eq!(b.place(&[(3, 0, at(0.0)), (4, 0, at(50.0))], 20 * S), [(4, Some(3))]);
    }

    #[test]
    fn the_followers_of_a_departed_provider_are_placed_again() {
        let mut a = Areas::new(AreaSettings::default());
        a.place(&[(1, 0, at(0.0)), (2, 0, at(80.0))], 0);
        assert_eq!(a.source_of(2), Some(1));
        assert_eq!(a.remove(1), [(1, None), (2, Some(2))]);
    }

    #[test]
    fn the_followers_of_a_merged_provider_follow_the_winner_or_provide() {
        let mut a = Areas::new(AreaSettings::default());
        let place = |a: &mut Areas, five: f32, us| a.place(&[(2, 0, at(0.0)), (5, 0, at(five)), (6, 0, at(290.0))], us);
        place(&mut a, 200.0, 0);
        assert_eq!((a.source_of(2), a.source_of(5), a.source_of(6)), (Some(2), Some(5), Some(5)));
        assert!(place(&mut a, 200.0, 20 * S).is_empty());
        // Le 5 s'approche du 2 : il le suit ; le 6, à 290 m du 2, fournit.
        assert_eq!(place(&mut a, 90.0, 25 * S), [(5, Some(2)), (6, Some(6))]);
    }

    #[test]
    fn instances_never_share_a_population() {
        let mut a = Areas::new(AreaSettings::default());
        a.place(&[(1, 0, at(0.0)), (2, 9, at(10.0))], 0);
        assert!(a.provides(1) && a.provides(2));
        a.place(&[(1, 0, at(0.0)), (2, 0, at(10.0))], 20 * S);
        assert_eq!(a.source_of(2), Some(1), "revenu dans l'instance, installé : il rejoint le 1");
        assert_eq!(a.place(&[(1, 0, at(0.0)), (2, 9, at(10.0))], 21 * S), [(2, Some(2))], "parti en mission : il fournit la sienne");
        assert_eq!(a.place(&[(1, 0, at(0.0))], 22 * S), [(2, None)], "sans place : plus de source");
    }
}
