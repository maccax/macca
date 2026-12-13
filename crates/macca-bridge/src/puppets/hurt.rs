//! Les coups portés aux marionnettes : touchable, avec une grande santé remise après chaque coup ; ce qu'elle perd par
//! mes coups (mon arme ou mon véhicule) part au serveur (`EntityMessage::Hit`), qui le transmet au joueur touché, dont
//! le personnage perd autant (`network.rs`). Les coups d'un personnage du jeu ne comptent pas : chacun a sa population.

use super::game::{self, Ref};

/// La santé voulue d'une marionnette (le jeu peut la plafonner : la sienne relue sert de référence).
const PUPPET_HEALTH: i32 = 10_000;

#[derive(Default)]
pub struct Hurt {
    /// Sa santé pleine, une fois réglée.
    full: Option<i32>,
}

impl Hurt {
    /// Une marionnette recréée : à régler de nouveau.
    pub fn reset(&mut self) {
        self.full = None;
    }

    /// Sa santé pleine, une fois réglée.
    pub fn full(&self) -> Option<i32> {
        self.full
    }

    /// À chaque passage d'une marionnette prête : les points perdus par mes coups depuis le passage d'avant.
    /// `health` : la sienne, lue à ce passage.
    pub fn update(&mut self, e: Ref, me: Option<Ref>, health: i32) -> Option<u16> {
        let Some(full) = self.full else {
            game::set_invincible(e, false);
            game::set_max_health(e, PUPPET_HEALTH);
            game::set_entity_max_health(e, PUPPET_HEALTH);
            let full = game::max_health(e).filter(|&h| h > 0).unwrap_or(PUPPET_HEALTH).min(PUPPET_HEALTH);
            game::set_health(e, full, [0; 2]);
            tracing::info!(target: "macca_bridge", "marionnette : touchable, santé {full}");
            self.full = Some(full);
            return None;
        };
        if health >= full {
            return None;
        }
        game::set_health(e, full, [0; 2]);
        let mine = me.is_some_and(|m| game::damaged_by(e, m));
        game::clear_last_damage(e);
        mine.then(|| (full - health).clamp(1, i32::from(u16::MAX)) as u16)
    }
}

/// Ma santé après un coup de `damage` points (jamais sous zéro).
pub fn after_hit(health: i32, damage: u16) -> i32 {
    (health - i32::from(damage)).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hit_lowers_health_down_to_zero() {
        assert_eq!(after_hit(200, 25), 175);
        assert_eq!(after_hit(10, 25), 0);
    }
}
