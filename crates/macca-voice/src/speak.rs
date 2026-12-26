//! Du micro au paquet : une trame de son devient une trame Opus, prête à partir. Rien ne sort d'ici tant que le joueur ne parle pas.

use opus_pure::{Application, OpusEncoder, RateControl};

use crate::packet::{Reach, Routes, Spoken, VOICE_MAX};
use crate::{FRAME, RATE};

/// En bits par seconde. Vingt-quatre mille : une voix claire, trois kilooctets par seconde.
pub const BITRATE: i32 = 24_000;
/// La perte que l'on prévoit au départ, en pour cent : une copie en petit de chaque trame voyage avec la suivante.
const LOSS: i32 = 5;

pub struct Mouth {
    encoder: OpusEncoder,
    seq: u16,
    clock: u32,
    open: bool,
    /// Par où passait sa dernière trame : le mot finit en douceur là où il a été dit.
    by: (Routes, Reach),
    /// L'encodeur garde le souvenir de ce qu'il a codé : il repart de zéro à chaque prise de parole.
    fresh: bool,
}

impl Mouth {
    /// `clock` : l'heure du PC, en échantillons ([`clock_at`]). Une bouche rouverte repart ainsi après celle d'avant : ceux qui l'écoutent savent que ses numéros ont recommencé.
    pub fn new(clock: u32) -> Result<Mouth, String> {
        let mut encoder = OpusEncoder::new(RATE as i32, 1, Application::Voip).map_err(|e| e.to_string())?;
        encoder.bitrate_bps = BITRATE;
        encoder.rate_control = RateControl::Cbr;
        encoder.use_inband_fec = true;
        encoder.packet_loss_perc = LOSS;
        Ok(Mouth { encoder, seq: 0, clock, open: false, by: Default::default(), fresh: true })
    }

    /// Le micro s'est tu tout ce temps sans qu'on le lui demande : débranché puis revenu, ou le PC endormi. Son horloge rattrape, sa dernière trame déjà comptée, et le mot recommence.
    pub fn resume(&mut self, gap: std::time::Duration) {
        let missed = (gap.as_micros() as u64 * u64::from(RATE) / 1_000_000).saturating_sub(FRAME as u64);
        self.clock = self.clock.wrapping_add(missed as u32);
        self.open = false;
    }

    /// La perte vue par ceux qui l'écoutent, en pour cent : plus elle monte, plus la copie est bonne, au prix de la voix elle-même.
    pub fn set_loss(&mut self, percent: u8) {
        self.encoder.packet_loss_perc = i32::from(percent.min(30));
    }

    /// Le débit, entre l'économe et le fin.
    pub fn set_bitrate(&mut self, bits_per_second: i32) {
        self.encoder.bitrate_bps = bits_per_second.clamp(12_000, 32_000);
    }

    /// Vingt millisecondes du micro. `open` : il tient sa touche, ou sa voix a été reconnue. Rend les octets de [`Spoken`], ou rien à envoyer.
    pub fn frame(&mut self, sound: &[f32; FRAME], open: bool, routes: Routes, reach: Reach) -> Option<Vec<u8>> {
        let clock = self.clock;
        self.clock = self.clock.wrapping_add(FRAME as u32);
        let was = std::mem::replace(&mut self.open, open);
        if open {
            self.by = (routes, reach);
        }
        let (routes, reach) = self.by;
        if !open && !was || routes.none() {
            return None;
        }
        // Le début et la fin glissent : un mot coupé net claque dans le casque.
        let mut soft = *sound;
        let slope = |i: usize| (i as f32 / (FRAME / 4) as f32).min(1.0);
        if !was {
            soft.iter_mut().enumerate().for_each(|(i, x)| *x *= slope(i));
        } else if !open {
            soft.iter_mut().enumerate().for_each(|(i, x)| *x *= 1.0 - slope(i));
        }
        let start = !was;
        if start && !std::mem::take(&mut self.fresh) {
            self.encoder.reset_state().ok()?;
        }
        let mut voice = [0u8; VOICE_MAX];
        let n = self.encoder.encode(&soft, FRAME, &mut voice).ok().filter(|n| *n > 2)?;
        let mut bytes = Vec::with_capacity(n + 7);
        Spoken { seq: self.seq, clock, routes, reach, start, voice: &voice[..n] }.write(&mut bytes);
        self.seq = self.seq.wrapping_add(1);
        Some(bytes)
    }
}

/// Cette heure sur l'horloge d'un micro ; elle repasse par zéro une fois par jour.
pub fn clock_at(at: std::time::SystemTime) -> u32 {
    let since = at.duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    (since.as_micros() * u128::from(RATE) / 1_000_000) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_of_a_microphone_follows_the_one_of_the_computer() {
        let at = |ms: u64| clock_at(std::time::UNIX_EPOCH + std::time::Duration::from_millis(1_800_000_000_000 + ms));
        assert_eq!((at(20).wrapping_sub(at(0)), at(3_600_000).wrapping_sub(at(0))), (FRAME as u32, 3_600 * RATE));
    }

    #[test]
    fn nothing_leaves_a_closed_microphone() {
        let mut mouth = Mouth::new(0).unwrap();
        let loud = [0.5; FRAME];
        assert!((0..100).all(|_| mouth.frame(&loud, false, Routes::NEAR, Reach::Talk).is_none()));
        assert!(mouth.frame(&loud, true, Routes(0), Reach::Talk).is_none(), "vers personne");
    }

    #[test]
    fn a_word_starts_ends_and_keeps_its_clock() {
        let mut mouth = Mouth::new(7).unwrap();
        let sound: [f32; FRAME] = std::array::from_fn(|i| (i as f32 * 0.05).sin() * 0.4);
        let mut sent = Vec::new();
        for period in 0..200 {
            let open = (10..60).contains(&period) || (150..160).contains(&period);
            sent.extend(mouth.frame(&sound, open, Routes::NEAR, Reach::Shout));
        }
        let read: Vec<Spoken> = sent.iter().map(|b| Spoken::read(b).unwrap()).collect();
        // Cinquante trames et dix, chacune suivie d'une qui s'éteint.
        assert_eq!(read.len(), 51 + 11);
        assert!(read.iter().enumerate().all(|(i, s)| s.seq == i as u16 && s.start == (i == 0 || i == 51) && s.reach == Reach::Shout));
        assert_eq!((read[0].clock, read[51].clock), (7 + 10 * 960, 7 + 150 * 960), "l'horloge avance pendant les silences");
        // La touche de la radio relâchée : la fin du mot part encore à la radio, puis plus rien.
        let radio = Routes::NEAR.with(Routes::RADIO);
        assert!(mouth.frame(&sound, true, radio, Reach::Talk).is_some());
        let last = mouth.frame(&sound, false, Routes::NEAR, Reach::Shout).unwrap();
        let last = Spoken::read(&last).unwrap();
        assert_eq!((last.routes, last.reach, last.start), (radio, Reach::Talk, false));
        assert!(mouth.frame(&sound, false, Routes::NEAR, Reach::Talk).is_none());
        // Le micro débranché une seconde en pleine parole : un mot neuf, à la bonne heure.
        let before = Spoken::read(&mouth.frame(&sound, true, radio, Reach::Talk).unwrap()).unwrap().clock;
        mouth.resume(std::time::Duration::from_secs(1));
        let after = mouth.frame(&sound, true, radio, Reach::Talk).unwrap();
        let after = Spoken::read(&after).unwrap();
        assert_eq!((after.start, after.clock.wrapping_sub(before)), (true, 48_000));
        assert!(read.iter().all(|s| (50..=70).contains(&s.voice.len())), "soixante octets, {:?}", read[5].voice.len());
    }
}
