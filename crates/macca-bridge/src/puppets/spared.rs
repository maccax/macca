//! Ceux que des marionnettes frappent, à l'épreuve de la mêlée le temps du coup : ils réagissent sans perdre de santé, la vraie
//! perte vient du réseau. Protéger la cible de leur groupe entier empêcherait le coup.

use super::game::{self, Ref};

/// Qui, ses protections d'avant, et jusqu'à quand.
#[derive(Default)]
pub struct Spared(Vec<(Ref, u32, u64)>);

const MELEE_PROOF: u32 = 16;
const SPARED_MS: u64 = 3000;

impl Spared {
    pub fn add(&mut self, target: Ref, now_ms: u64) {
        let until = now_ms + SPARED_MS;
        if let Some(known) = self.0.iter_mut().find(|s| s.0 == target) {
            known.2 = until;
            return;
        }
        let Some(before) = game::proofs(target) else { return };
        game::set_proofs(target, before | MELEE_PROOF);
        self.0.push((target, before, until));
    }

    /// À chaque passage : ceux que plus personne ne frappe retrouvent leurs protections d'avant.
    pub fn update(&mut self, now_ms: u64) {
        self.0.retain(|&(target, before, until)| {
            let keep = now_ms < until;
            if !keep && game::exists(target) {
                game::set_proofs(target, before);
            }
            keep
        });
    }
}
