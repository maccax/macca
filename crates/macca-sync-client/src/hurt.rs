//! Les coups portés aux marionnettes : touchable, avec une grande santé remise après chaque coup ; ce qu'elle perd par
//! mes coups (mon arme ou mon véhicule), ou par ceux d'un personnage de script que je simule, part au serveur (`EntityMessage::Hit`), qui le
//! transmet au joueur touché, dont le personnage perd autant (`network.rs`). Les coups d'un passant ne comptent pas : chacun a sa population.

use super::game::{self, Ref};
use macca_sync::NetId;

/// Un personnage de script que je simule, et son mandat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fighter {
    pub entity: Ref,
    pub netid: NetId,
    pub epoch: u32,
}

/// Ce qu'une marionnette vient de perdre, et par qui (`None` : par moi).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blow {
    pub damage: u16,
    pub by: Option<Fighter>,
}

/// Celui qui l'a touchée, d'après le jeu : moi d'abord.
pub fn striker(e: Ref, me: Option<Ref>, fighters: &[Fighter]) -> Option<Option<Fighter>> {
    if me.is_some_and(|m| game::damaged_by(e, m)) {
        return Some(None);
    }
    fighters.iter().find(|f| game::damaged_by(e, f.entity)).map(|&f| Some(f))
}

/// La santé voulue d'une marionnette (le jeu peut la plafonner : la sienne relue sert de référence).
const PUPPET_HEALTH: i32 = 10_000;

#[derive(Default)]
pub struct Hurt {
    /// Sa santé pleine, une fois réglée.
    full: Option<i32>,
    /// Sa santé relue après la dernière remise : un coup se compte depuis elle. Le jeu peut ne pas prendre la santé pleine.
    kept: Option<i32>,
}

impl Hurt {
    /// Une marionnette recréée : à régler de nouveau.
    pub fn reset(&mut self) {
        (self.full, self.kept) = (None, None);
    }

    /// Sa santé pleine, une fois réglée.
    pub fn full(&self) -> Option<i32> {
        self.full
    }

    /// À chaque passage d'une marionnette prête : les points perdus depuis le passage d'avant par mes coups ou ceux de mes personnages de script.
    /// `health` : la sienne, lue à ce passage.
    pub fn update(&mut self, e: Ref, me: Option<Ref>, fighters: &[Fighter], health: i32) -> Option<Blow> {
        let Some(full) = self.full else {
            game::set_invincible(e, false);
            game::set_max_health(e, PUPPET_HEALTH);
            game::set_entity_max_health(e, PUPPET_HEALTH);
            let full = game::max_health(e).filter(|&h| h > 0).unwrap_or(PUPPET_HEALTH).min(PUPPET_HEALTH);
            game::set_health(e, full, [0; 2]);
            self.kept = game::health(e);
            match self.kept {
                Some(kept) if kept < full => tracing::info!(target: "macca_bridge", "marionnette : touchable, santé {full} demandée, {kept} prise"),
                _ => tracing::info!(target: "macca_bridge", "marionnette : touchable, santé {full}"),
            }
            self.full = Some(full);
            return None;
        };
        let kept = self.kept.unwrap_or(full);
        if health >= kept {
            return None;
        }
        game::set_health(e, full, [0; 2]);
        self.kept = game::health(e);
        let by = striker(e, me, fighters);
        game::clear_last_damage(e);
        by.map(|by| Blow { damage: lost(kept, health), by })
    }
}

/// Les points d'un coup : depuis la santé qu'elle avait vraiment.
fn lost(kept: i32, health: i32) -> u16 {
    kept.saturating_sub(health).clamp(1, i32::from(u16::MAX)) as u16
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

    /// Une copie que le jeu laisse à 3 333 au lieu de 10 000 : un coup de 40 points en compte 40, pas 6 707.
    #[test]
    fn a_hit_counts_from_the_health_really_kept() {
        assert_eq!(lost(3333, 3293), 40);
        assert_eq!(lost(10_000, 9930), 70);
        assert_eq!(lost(100, 100), 1, "au moins un point");
        assert_eq!(lost(i32::MAX, -5), u16::MAX);
    }
}
