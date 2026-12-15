//! Le retard d'affichage d'un joueur et de sa voiture, réglé sur sa liaison. Sans le jeu.

use super::driver::DISPLAY_DELAY_MS;

/// Le retard d'affichage d'un joueur : DISPLAY_DELAY_MS, ou ce que ses poses du corps mettent vraiment à arriver, s'il faut plus
/// (elles ne s'extrapolent pas) ; sa place garde le même, pour que ses pieds ne glissent pas. Il change de DELAY_SLEW au plus, en
/// part du temps ; trop court de DELAY_SHORT_MS, il se rattrape vite : d'ici là, chaque pose manquante se voit (une liaison à 228
/// ms).
pub struct Delay {
    ms: f32,
    updated_ms: u64,
}

const DELAY_MAX_MS: u64 = 500;
const DELAY_SLEW: f32 = 0.06;
const DELAY_SHORT_MS: f32 = 40.0;
const DELAY_SLEW_SHORT: f32 = 0.25;

impl Default for Delay {
    fn default() -> Delay {
        Delay { ms: DISPLAY_DELAY_MS as f32, updated_ms: 0 }
    }
}

impl Delay {
    /// À chaque passage ; `late_ms` : ce que mettent les poses de son corps ([`super::skeleton::lateness`]).
    pub fn ms(&mut self, late_ms: Option<u64>, local_ms: u64) -> u64 {
        self.towards(late_ms.map(|ms| ms + 5), local_ms)
    }

    /// Vers ce retard, sans saut ; `None` : celui d'une bonne liaison.
    pub fn towards(&mut self, wanted: Option<u64>, local_ms: u64) -> u64 {
        let wanted = wanted.map_or(DISPLAY_DELAY_MS, |ms| ms.clamp(DISPLAY_DELAY_MS, DELAY_MAX_MS)) as f32;
        let slew = if wanted > self.ms + DELAY_SHORT_MS { DELAY_SLEW_SHORT } else { DELAY_SLEW };
        let step = local_ms.saturating_sub(std::mem::replace(&mut self.updated_ms, local_ms)).min(100) as f32 * slew;
        self.ms += (wanted - self.ms).clamp(-step, step);
        self.ms.round() as u64
    }

    pub fn now(&self) -> u64 {
        self.ms.round() as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_late_player_is_shown_later_not_by_jumps() {
        let mut d = Delay::default();
        assert_eq!(d.ms(None, 0), DISPLAY_DELAY_MS);
        assert_eq!(d.ms(Some(300), 50), DISPLAY_DELAY_MS + 13, "bien trop court : vite");
        let mut d = Delay { updated_ms: 0, ..Delay::default() };
        assert_eq!(d.ms(Some(130), 50), DISPLAY_DELAY_MS + 3);
        (1..=20).for_each(|k| { d.ms(Some(140), 50 + k * 50); });
        assert_eq!(d.ms(Some(140), 1100), 145);
        (1..=20).for_each(|k| { d.ms(Some(30), 1100 + k * 50); });
        assert_eq!(d.ms(Some(30), 2200), DISPLAY_DELAY_MS, "jamais moins");
    }
}
