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

pub(super) const DELAY_MAX_MS: u64 = 500;
const DELAY_SLEW: f32 = 0.06;
const DELAY_SHORT_MS: f32 = 40.0;
const DELAY_SLEW_SHORT: f32 = 0.25;
/// À moins de 4 ms du retard visé, le rail absorbe seul l'écart (33 cm à 300 km/h).
const RAIL_SLACK_MS: f32 = 4.0;

impl Default for Delay {
    fn default() -> Delay {
        Delay { ms: DISPLAY_DELAY_MS as f32, updated_ms: 0 }
    }
}

impl Delay {
    #[cfg(test)]
    pub fn ms(&mut self, late_ms: Option<u64>, local_ms: u64) -> u64 {
        self.ms_with_floor(late_ms, local_ms, 0)
    }

    /// Même consigne pour le corps et le véhicule avant tout lissage.
    pub(super) fn requested(late_ms: Option<u64>) -> u64 {
        late_ms.map_or(DISPLAY_DELAY_MS, |ms| ms.saturating_add(5).max(DISPLAY_DELAY_MS))
    }

    #[cfg(test)]
    pub fn ms_with_floor(&mut self, late_ms: Option<u64>, local_ms: u64, floor: u64) -> u64 {
        self.towards(Some(Self::requested(late_ms).max(floor)), local_ms).0
    }

    /// Le retard et la cadence de la scène pendant le rattrapage. Les petites variations
    /// restent à la correction du rail : les suivre à chaque image ferait osciller la vitesse.
    pub fn towards(&mut self, wanted: Option<u64>, local_ms: u64) -> (u64, f32) {
        let wanted = wanted.map_or(DISPLAY_DELAY_MS, |ms| ms.clamp(DISPLAY_DELAY_MS, DELAY_MAX_MS)) as f32;
        let slew = if wanted > self.ms + DELAY_SHORT_MS { DELAY_SLEW_SHORT } else { DELAY_SLEW };
        let elapsed = local_ms.saturating_sub(std::mem::replace(&mut self.updated_ms, local_ms)) as f32;
        let step = elapsed.min(100.0) * slew;
        let remaining = wanted - self.ms;
        let change = remaining.clamp(-step, step);
        self.ms += change;
        let rate = if elapsed > 0.0 && remaining.abs() > RAIL_SLACK_MS { 1.0 - change / elapsed } else { 1.0 };
        (self.now(), rate)
    }

    pub fn now(&self) -> u64 {
        self.ms.round() as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rail_follows_the_display_clock_except_for_small_jitter() {
        let mut d = Delay::default();
        assert_eq!(d.towards(Some(350), 0), (100, 1.0));
        assert_eq!(d.towards(Some(350), 17), (104, 0.75), "avant l'arrondi à la ms");
        assert_eq!(d.towards(Some(350), 17), (104, 1.0));
        for ms in 18..100 {
            assert_eq!(d.towards(Some(if ms % 2 == 0 { 106 } else { 102 }), ms).1, 1.0);
        }
        assert_eq!(d.towards(Some(350), 299).1, 0.875, "le retard n'a grandi que de 25 ms en 200 ms");
        assert!((d.towards(None, 319).1 - 1.06).abs() < 1e-5);
    }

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
