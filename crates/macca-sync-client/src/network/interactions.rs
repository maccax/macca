//! Une reprise peut livrer un événement fiable après le retour en jeu de la cible.

use super::{EntityMessage, NetId, PendingHit, Remote, State};
use macca_sync::HitStamp;

#[derive(Default)]
pub(super) struct LocalLife {
    pub(super) dead: bool,
    returned_ms: Option<u32>,
}

impl State {
    pub(super) fn observe_life(&mut self, dead: bool, now_ms: u32) {
        if self.life.dead == dead {
            return;
        }
        self.life.dead = dead;
        // La pose qui signale la transition peut dépasser les derniers états fiables.
        self.held_sent = None;
        self.phone.refresh();
        if !dead {
            self.life.returned_ms = Some(now_ms);
        }
        if let Some((me, _)) = self.me {
            self.hits.retain(|h| h.ped != me);
            self.strikes.retain(|&(from, target, _)| from != me && target != me);
        }
    }

    pub(super) fn accepts_hit(&self, hit: &PendingHit) -> bool {
        let Some((_, epoch)) = self.me.filter(|&(id, _)| hit.ped == id) else {
            // Les passants gardent leur format et leur gestion de vie par la population.
            return hit.stamp.is_none();
        };
        !self.life.dead && hit.stamp.is_none_or(|s| s.targets(epoch, self.life.returned_ms))
    }
}

impl Remote {
    /// Un coup porté à ce joueur, daté : `from` est nul pour les miens, sinon le personnage de script qui l'a donné, sous son mandat `epoch`.
    pub(super) fn interaction(&self, from: NetId, epoch: u32, now: u64, shown: u64, damage: u16, weapon: u32) -> Option<EntityMessage> {
        let (target_epoch, _) = self.last?;
        let latest = self.poses.back()?;
        if latest.dead || self.poses.front()?.dead {
            return None;
        }
        // Une extrapolation ne prouve pas que la copie a déjà reçu une nouvelle vie.
        let target_ms = shown.min(latest.time_ms).min(now) as u32;
        let stamp = HitStamp { epoch, time_ms: now as u32, target_epoch, target_ms };
        Some(EntityMessage::HitAt { ped: self.netid, from, damage, weapon, stamp })
    }
}
