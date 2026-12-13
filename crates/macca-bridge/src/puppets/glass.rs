//! Les vitres cassées à la main : chaque impact que le jeu retient sur un panneau de verre (une vitrine, une fenêtre, un
//! présentoir). Une marionnette tire pour de vrai, ses balles cassent déjà les vitres ; un coup de poing ou de batte, lui, se
//! redit.

use super::game::{self, Ref};
pub use super::game::heard::Impact;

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
