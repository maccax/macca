//! Les vitres cassées à la main : chaque impact que le jeu retient sur un panneau de verre (une vitrine, une fenêtre, un
//! présentoir). Une marionnette tire pour de vrai, ses balles cassent déjà les vitres ; un coup de poing ou de batte, lui, se
//! redit.

use macca_sync::NetId;

use super::game::{self, Ref};
pub use super::game::heard::Impact;

/// Un joueur frappe d'aussi près.
const REACH_M: f32 = 2.5;
/// Deux chocs au même endroit dans ce temps n'en font qu'un : le mien que je viens de refaire, ou celui qu'une marionnette a déjà donné.
const SAME_M: f32 = 0.3;
const SAME_MS: u64 = 800;
/// Au plus un choc dit toutes les 100 ms.
const EVERY_MS: u64 = 100;
/// Il se refait quand la marionnette le montre.
const SHOWN_MS: u64 = 60;

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}

/// Les vitres d'une partie : mes chocs à dire, ceux des autres à refaire.
#[derive(Default)]
pub struct Panes {
    since: u64,
    said_ms: u64,
    here: Vec<(u64, [f32; 3])>,
    waiting: Vec<(u64, NetId, Impact)>,
}

impl Panes {
    /// Les chocs de ma main depuis la dernière fois ; `shooting` : mes balles, que ma marionnette tire elle aussi.
    pub fn mine(&mut self, me: [f32; 3], shooting: bool, now_ms: u64) -> Vec<Impact> {
        let (new, last) = game::heard::GLASS.after(self.since);
        self.since = last;
        self.sort(new, me, shooting, now_ms)
    }

    fn sort(&mut self, new: Vec<Impact>, me: [f32; 3], shooting: bool, now_ms: u64) -> Vec<Impact> {
        self.here.retain(|(at, _)| now_ms < at + SAME_MS);
        let mut mine = Vec::new();
        for i in new {
            let again = self.known(i.at);
            self.here.push((now_ms, i.at));
            if !again && !shooting && now_ms >= self.said_ms + EVERY_MS && distance(me, i.at) < REACH_M {
                self.said_ms = now_ms;
                mine.push(i);
            }
        }
        mine
    }

    fn known(&self, at: [f32; 3]) -> bool {
        self.here.iter().any(|(_, p)| distance(*p, at) < SAME_M)
    }

    pub fn arrived(&mut self, by: NetId, i: Impact, now_ms: u64) {
        if self.waiting.len() < 64 {
            self.waiting.push((now_ms + SHOWN_MS, by, i));
        }
    }

    /// À chaque passage : les chocs des autres, sauf ceux que leur marionnette a déjà donnés.
    pub fn follow(&mut self, now_ms: u64) {
        for k in (0..self.waiting.len()).rev().filter(|&k| now_ms >= self.waiting[k].0).collect::<Vec<_>>() {
            let (_, by, i) = self.waiting.swap_remove(k);
            let had = self.known(i.at);
            self.here.push((now_ms, i.at));
            let done = !had && replay(i.at, i.push, i.profile);
            tracing::info!(target: "macca_bridge", "marionnettes : {by:?} frappe une vitre en {:.2?} : {}", i.at, if had { "déjà cassée ici" } else if done { "refait ici" } else { "pas de vitre ici" });
        }
    }
}

/// Refait un impact ici : le panneau est ce que touche un rayon court au même endroit.
pub fn replay(at: [f32; 3], push: [f32; 3], profile: u8) -> bool {
    let size = push.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-3);
    let way = push.map(|v| v / size);
    let end = |k: f32| [0, 1, 2].map(|i| at[i] + way[i] * k);
    let Some(target) = game::entity_between(end(-0.4), end(0.4)) else { return false };
    game::break_glass(target, at, 0.05, push, profile);
    true
}

/// L'entité d'un impact, pour le journal.
pub fn describe(i: &Impact) -> Option<(Ref, Option<u64>)> {
    let size = i.push.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-3);
    let end = |k: f32| [0, 1, 2].map(|n| i.at[n] + i.push[n] / size * k);
    game::entity_between(end(-0.4), end(0.4)).map(|e| (e, game::model(e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_my_own_blows_are_told_once() {
        let mut p = Panes::default();
        let blow = |x: f32| Impact { at: [x, 0.0, 1.0], push: [0.0, 4.0, 0.0], profile: 0 };
        assert_eq!(p.sort(vec![blow(1.0), blow(1.1)], [0.0; 3], false, 1000).len(), 1, "le même choc, deux fois");
        assert_eq!(p.sort(vec![blow(9.0)], [0.0; 3], false, 2000).len(), 0, "trop loin de moi");
        assert_eq!(p.sort(vec![blow(1.0)], [0.0; 3], true, 4000).len(), 0, "une balle");
        assert_eq!(p.sort(vec![blow(1.0)], [0.0; 3], false, 6000).len(), 1);
        // Celui d'un autre, que je viens de refaire, ne repart pas.
        p.arrived(NetId { index: 2, generation: 1 }, blow(2.0), 8000);
        p.follow(8100);
        assert_eq!(p.sort(vec![blow(2.0)], [0.0; 3], false, 8200).len(), 0);
    }
}
