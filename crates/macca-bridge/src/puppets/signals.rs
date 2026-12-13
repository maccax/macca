//! Ce qu'une voiture montre et fait entendre, en drapeaux de sa pose (`macca_sync::vehicle_flags`) : feux, clignotants, klaxon,
//! sirène, moteur. Lus sur celle qu'on conduit, remis sur sa copie au changement ; le klaxon est une impulsion du jeu, redonnée
//! tant qu'il dure. Sur un fil de script.

use macca_sync::vehicle_flags::{BLINKER_0, BLINKER_1, ENGINE, HORN, LIGHTS, SIREN};

use super::controls;
use super::game::{self, Ref};

/// Ce que ce module lit et remet.
pub const ALL: u8 = LIGHTS | HORN | ENGINE | SIREN | BLINKER_0 | BLINKER_1;
/// Relus au plus souvent que ça : le klaxon doit partir vite, sans relire tout à chaque image.
pub const READ_MS: u64 = 100;
/// L'impulsion du klaxon, et son renouvellement.
const HORN_MS: u32 = 400;
const HORN_EVERY_MS: u64 = 250;

pub fn read(v: Ref) -> u8 {
    let bit = |on: bool, flag: u8| if on { flag } else { 0 };
    bit(game::light_group(v, game::HEADLIGHTS), LIGHTS)
        | bit(game::light_group(v, game::BLINKERS[0]), BLINKER_0)
        | bit(game::light_group(v, game::BLINKERS[1]), BLINKER_1)
        | bit(controls::horn(v), HORN)
        | bit(game::siren(v), SIREN)
        | bit(game::engine_running(v), ENGINE)
}

/// Un moteur n'est cru coupé qu'à l'arrêt : un client 0.0.4 ne l'annonce jamais, et sa copie roulait moteur coupé.
pub fn with_engine(flags: u8, speed: f32, throttle: f32) -> u8 {
    if speed > 1.0 || throttle > 0.05 { flags | ENGINE } else { flags }
}

/// Les signaux d'une copie : ceux déjà remis, et la dernière impulsion du klaxon.
#[derive(Default)]
pub struct Signals {
    given: Option<u8>,
    horn_ms: u64,
}

impl Signals {
    pub fn apply(&mut self, v: Ref, flags: u8, now_ms: u64) {
        let wanted = flags & ALL;
        if wanted & HORN != 0 && now_ms >= self.horn_ms + HORN_EVERY_MS {
            self.horn_ms = now_ms;
            game::sound_horn(v, HORN_MS);
        }
        // Une copie naît moteur allumé, sans feux ni sirène.
        let changed = wanted ^ self.given.unwrap_or(ENGINE);
        if changed & !HORN == 0 {
            self.given = Some(wanted);
            return;
        }
        let on = |flag: u8| wanted & flag != 0;
        if changed & LIGHTS != 0 {
            game::set_headlights(v, on(LIGHTS));
        }
        for (side, flag) in [BLINKER_0, BLINKER_1].into_iter().enumerate() {
            if changed & flag != 0 {
                game::set_blinker(v, side as u32, on(flag));
            }
        }
        if changed & SIREN != 0 {
            game::set_siren(v, on(SIREN));
        }
        if changed & ENGINE != 0 {
            game::set_engine(v, on(ENGINE));
        }
        tracing::info!(target: "macca_bridge", "véhicules : signaux {:#04x} -> {wanted:#04x}", self.given.unwrap_or(ENGINE));
        self.given = Some(wanted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_engine_is_off_only_at_rest() {
        assert_eq!(with_engine(LIGHTS, 5.0, 0.0), LIGHTS | ENGINE);
        assert_eq!(with_engine(0, 0.0, 0.4), ENGINE);
        assert_eq!(with_engine(LIGHTS, 0.2, 0.0), LIGHTS);
    }
}
