//! Ce qui voyage : la trame d'un joueur vers le serveur ([`Spoken`]), puis un lot de voix vers chacun de ceux qui l'entendent ([`Batch`]). Une trame perdue ne se redemande pas.

/// Par où passe une voix, un bit chacun ; à la fois près de lui et à la radio, par exemple.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Routes(pub u8);

impl Routes {
    pub const NEAR: Routes = Routes(1);
    pub const RADIO: Routes = Routes(2);
    pub const CALL: Routes = Routes(4);
    const ALL: u8 = 7;

    pub fn has(self, other: Routes) -> bool {
        self.0 & other.0 != 0
    }
    pub fn and(self, other: Routes) -> Routes {
        Routes(self.0 & other.0)
    }
    pub fn with(self, other: Routes) -> Routes {
        Routes(self.0 | other.0)
    }
    pub fn none(self) -> bool {
        self.0 == 0
    }
}

/// Chuchoter, parler, crier : le serveur donne à chacune sa portée.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reach {
    Whisper,
    #[default]
    Talk,
    Shout,
}

/// La plus longue trame Opus qu'on accepte : 32 kbit/s en laisse 80, avec de la marge pour un débit variable.
pub const VOICE_MAX: usize = 200;
/// Un lot tient dans un datagramme.
pub const BATCH_MAX: usize = 1100;
const SPOKEN_HEAD: usize = 7;
const HEARD_HEAD: usize = 12;

/// Les trois premiers bits : par où elle passe ; deux pour la portée ; un pour la reprise.
fn flags(routes: Routes, reach: Reach, start: bool) -> u8 {
    routes.0 & Routes::ALL | (reach as u8) << 3 | u8::from(start) << 5
}

/// Rien : des bits qui n'existent pas, ou une voix qui ne passe nulle part.
fn unflagged(flags: u8) -> Option<(Routes, Reach, bool)> {
    let reach = match flags >> 3 & 3 {
        0 => Reach::Whisper,
        1 => Reach::Talk,
        2 => Reach::Shout,
        _ => return None,
    };
    (flags >> 6 == 0 && flags & Routes::ALL != 0).then_some((Routes(flags & Routes::ALL), reach, flags & 1 << 5 != 0))
}

/// Une trame du micro d'un joueur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spoken<'a> {
    pub seq: u16,
    /// Le premier échantillon de la trame, sur l'horloge du micro : elle avance aussi pendant les silences, où rien ne part.
    pub clock: u32,
    pub routes: Routes,
    pub reach: Reach,
    /// Il se remet à parler : ce n'est pas la suite de la trame d'avant.
    pub start: bool,
    pub voice: &'a [u8],
}

impl<'a> Spoken<'a> {
    pub fn write(&self, out: &mut Vec<u8>) {
        out.extend(self.seq.to_le_bytes());
        out.extend(self.clock.to_le_bytes());
        out.push(flags(self.routes, self.reach, self.start));
        out.extend(&self.voice[..self.voice.len().min(VOICE_MAX)]);
    }

    /// Rien : trop court, trop long, ou des bits qui n'existent pas.
    pub fn read(bytes: &'a [u8]) -> Option<Spoken<'a>> {
        let (head, voice) = bytes.split_at_checked(SPOKEN_HEAD)?;
        if voice.is_empty() || voice.len() > VOICE_MAX {
            return None;
        }
        let (routes, reach, start) = unflagged(head[6])?;
        Some(Spoken { seq: u16::from_le_bytes([head[0], head[1]]), clock: u32::from_le_bytes([head[2], head[3], head[4], head[5]]), routes, reach, start, voice })
    }
}

/// Une voix telle qu'elle arrive chez celui qui l'entend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Heard<'a> {
    /// Le numéro du joueur qui parle : le serveur n'en redonne jamais un.
    pub player: u32,
    pub seq: u16,
    pub clock: u32,
    /// Seulement celles par où ce joueur-ci a le droit de l'entendre.
    pub routes: Routes,
    pub reach: Reach,
    pub start: bool,
    pub voice: &'a [u8],
}

/// Les voix d'une même période, pour un seul joueur : un datagramme au lieu de six.
#[derive(Default)]
pub struct Batch {
    pub bytes: Vec<u8>,
}

impl Batch {
    /// Faux : plus de place, le lot part d'abord.
    pub fn push(&mut self, h: &Heard) -> bool {
        let voice = &h.voice[..h.voice.len().min(VOICE_MAX)];
        if self.bytes.len() + HEARD_HEAD + voice.len() > BATCH_MAX {
            return false;
        }
        self.bytes.extend(h.player.to_le_bytes());
        self.bytes.extend(h.seq.to_le_bytes());
        self.bytes.extend(h.clock.to_le_bytes());
        self.bytes.push(flags(h.routes, h.reach, h.start));
        self.bytes.push(voice.len() as u8);
        self.bytes.extend(voice);
        true
    }
}

/// Les voix d'un lot. Un lot coupé ou faux s'arrête là où il cesse de se lire.
pub fn heard(mut bytes: &[u8]) -> impl Iterator<Item = Heard<'_>> {
    std::iter::from_fn(move || {
        let (head, rest) = bytes.split_at_checked(HEARD_HEAD)?;
        let (voice, rest) = rest.split_at_checked(head[11] as usize)?;
        let four = |i: usize| u32::from_le_bytes([head[i], head[i + 1], head[i + 2], head[i + 3]]);
        if voice.is_empty() || voice.len() > VOICE_MAX {
            return None;
        }
        let (routes, reach, start) = unflagged(head[10])?;
        bytes = rest;
        Some(Heard {
            player: four(0),
            seq: u16::from_le_bytes([head[4], head[5]]),
            clock: four(6),
            routes,
            reach,
            start,
            voice,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_comes_back_as_it_left() {
        let voice = [7u8; 60];
        for reach in [Reach::Whisper, Reach::Talk, Reach::Shout] {
            let said = Spoken { seq: 65_535, clock: 4_000_000_000, routes: Routes::NEAR.with(Routes::RADIO), reach, start: true, voice: &voice };
            let mut bytes = Vec::new();
            said.write(&mut bytes);
            assert_eq!(bytes.len(), 67);
            assert_eq!(Spoken::read(&bytes), Some(said));
        }
    }

    #[test]
    fn a_wrong_frame_is_refused() {
        let good = Spoken { seq: 1, clock: 2, routes: Routes::NEAR, reach: Reach::Talk, start: false, voice: &[1, 2, 3] };
        let mut bytes = Vec::new();
        good.write(&mut bytes);
        assert!(Spoken::read(&bytes[..7]).is_none(), "sans voix");
        assert!(Spoken::read(&[]).is_none() && Spoken::read(&bytes[..5]).is_none());
        for flags in [0b0000_0000, 0b0001_1001, 0b0100_0001, 0b1000_0001] {
            bytes[6] = flags;
            assert!(Spoken::read(&bytes).is_none(), "{flags:08b}");
        }
        bytes[6] = 1;
        bytes.resize(7 + VOICE_MAX + 1, 0);
        assert!(Spoken::read(&bytes).is_none(), "trop long");
    }

    #[test]
    fn six_voices_fit_in_one_datagram_and_a_cut_one_stops_there() {
        let voice = [9u8; 60];
        let one = |player: u32| Heard { player: 70_000 + player, seq: 10 + player as u16, clock: 960, routes: Routes::NEAR, reach: Reach::Shout, start: player == 2, voice: &voice };
        let mut batch = Batch::default();
        assert!((0..6).all(|s| batch.push(&one(s))));
        assert_eq!(batch.bytes.len(), 6 * 72);
        assert_eq!(heard(&batch.bytes).collect::<Vec<_>>(), (0..6).map(one).collect::<Vec<_>>());
        assert_eq!(heard(&batch.bytes[..3 * 72 + 20]).count(), 3, "coupé dans la quatrième");
        assert!((6..15).all(|s| batch.push(&one(s))) && !batch.push(&one(15)), "plein : quinze voix");
        assert!(batch.bytes.len() <= BATCH_MAX);
    }
}
