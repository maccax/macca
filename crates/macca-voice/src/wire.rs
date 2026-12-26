//! Ce que se disent le jeu, le programme réseau et celui du son : des messages courts, chacun avec sa longueur devant dans un tuyau. Le jeu et le réseau n'ouvrent jamais une voix. Un message
//! abîmé se laisse tomber : rien ne panique, aucune longueur ne sort des bornes.

use std::io::{Read, Write};

use crate::choose::Reaches;
use crate::mix::{Ear, Place};
use crate::packet::{BATCH_MAX, Reach, Routes, VOICE_MAX};

/// Ceux que le jeu place autour du joueur, au plus : les plus proches. Le serveur n'envoie que six voix.
pub const PLACES_MAX: usize = 48;
/// Le nom d'un appareil, en octets.
const NAME_MAX: usize = 512;
/// Un message, au plus.
const MESSAGE_MAX: usize = 2048;

/// Vers le programme du son.
#[derive(Clone, Debug, PartialEq)]
pub enum ToSound {
    /// Un lot de voix du serveur ([`crate::packet::Batch`]), tel quel.
    Batch(Vec<u8>),
    /// Les oreilles du joueur, et où sont ceux qu'il peut entendre de près.
    Scene { ear: Ear, places: Vec<(u32, Place)> },
    /// Sa touche : ouverte ou non, par où passe sa voix, et jusqu'où elle porte.
    Talk { open: bool, routes: Routes, reach: Reach },
    /// Le volume d'un joueur, 0 pour bloqué ; du joueur 0 : celui de toutes les voix.
    Volume { player: u32, volume: f32 },
    /// Les portées de ce serveur, en mètres.
    Reaches(Reaches),
    /// Les appareils choisis, par leur nom ; vide : ceux de Windows.
    Devices { microphone: String, headphones: String },
}

/// Où en est un appareil.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeviceState {
    #[default]
    Opening,
    Running,
    /// Windows interdit le micro aux programmes.
    Forbidden,
    Missing,
    /// Le micro se repose : fermé tant que le joueur ne parle pas.
    Resting,
}

/// Du programme du son.
#[derive(Clone, Debug, PartialEq)]
pub enum FromSound {
    /// Une trame du micro ([`crate::packet::Spoken`]), pour le serveur, telle quelle.
    Frame(Vec<u8>),
    /// Ceux qu'on entend en ce moment, leur force de 0 à 255 et par où ; le joueur lui-même sous le numéro 0. Pour les lèvres et le témoin du micro. À zéro : il parle près d'ici, mais aucune place ne le
    /// dit ; le jeu le place d'abord, devant une foule muette.
    Levels(Vec<(u32, u8, Routes)>),
    Devices { microphone: DeviceState, headphones: DeviceState },
}

/// De quoi lire sans jamais dépasser.
struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*head)
    }
    fn byte(&mut self) -> Option<u8> {
        self.take::<1>().map(|b| b[0])
    }
    fn number(&mut self) -> Option<u32> {
        self.take().map(u32::from_le_bytes)
    }
    /// Un réel fini : le mélange n'en supporte pas d'autre.
    fn real(&mut self) -> Option<f32> {
        self.take().map(f32::from_le_bytes).filter(|f| f.is_finite())
    }
    fn point(&mut self) -> Option<[f32; 3]> {
        Some([self.real()?, self.real()?, self.real()?])
    }
    fn text(&mut self) -> Option<String> {
        let length = usize::from(self.take().map(u16::from_le_bytes)?);
        let (text, rest) = self.0.split_at_checked(length).filter(|_| length <= NAME_MAX)?;
        self.0 = rest;
        std::str::from_utf8(text).ok().map(str::to_owned)
    }
    /// Tout est lu : un octet de trop est un message abîmé.
    fn end<T>(self, value: T) -> Option<T> {
        self.0.is_empty().then_some(value)
    }
}

fn put_point(out: &mut Vec<u8>, p: [f32; 3]) {
    p.iter().for_each(|c| out.extend(c.to_le_bytes()));
}

fn put_text(out: &mut Vec<u8>, text: &str) {
    let whole = (0..=text.len().min(NAME_MAX)).rev().find(|end| text.is_char_boundary(*end)).unwrap_or(0);
    let text = &text.as_bytes()[..whole];
    out.extend((text.len() as u16).to_le_bytes());
    out.extend(text);
}

fn reach_of(byte: u8) -> Option<Reach> {
    [Reach::Whisper, Reach::Talk, Reach::Shout].into_iter().find(|r| *r as u8 == byte)
}

impl ToSound {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        match self {
            ToSound::Batch(voices) => {
                out.push(1);
                out.extend(voices);
            }
            ToSound::Scene { ear, places } => {
                out.push(2);
                put_point(&mut out, ear.at);
                put_point(&mut out, ear.right);
                for (player, place) in places.iter().take(PLACES_MAX) {
                    out.extend(player.to_le_bytes());
                    put_point(&mut out, place.at);
                    out.extend(place.wall.to_le_bytes());
                }
            }
            ToSound::Talk { open, routes, reach } => out.extend([3, u8::from(*open), routes.0, *reach as u8]),
            ToSound::Volume { player, volume } => {
                out.push(4);
                out.extend(player.to_le_bytes());
                out.extend(volume.to_le_bytes());
            }
            ToSound::Reaches(r) => {
                out.push(5);
                put_point(&mut out, [r.whisper_m, r.talk_m, r.shout_m]);
            }
            ToSound::Devices { microphone, headphones } => {
                out.push(6);
                put_text(&mut out, microphone);
                put_text(&mut out, headphones);
            }
        }
        out
    }

    pub fn read(bytes: &[u8]) -> Option<ToSound> {
        let mut b = Bytes(bytes);
        let message = match b.byte()? {
            1 => return (b.0.len() <= BATCH_MAX).then(|| ToSound::Batch(b.0.to_vec())),
            2 => {
                let ear = Ear { at: b.point()?, right: b.point()? };
                let mut places = Vec::new();
                while !b.0.is_empty() {
                    if places.len() == PLACES_MAX {
                        return None;
                    }
                    places.push((b.number()?, Place { at: b.point()?, wall: b.real()?.clamp(0.0, 1.0) }));
                }
                ToSound::Scene { ear, places }
            }
            3 => ToSound::Talk { open: b.byte()? != 0, routes: Routes(b.byte()?), reach: reach_of(b.byte()?)? },
            4 => ToSound::Volume { player: b.number()?, volume: b.real()?.clamp(0.0, 4.0) },
            5 => {
                let [whisper_m, talk_m, shout_m] = b.point()?;
                ToSound::Reaches(Reaches { whisper_m, talk_m, shout_m })
            }
            6 => ToSound::Devices { microphone: b.text()?, headphones: b.text()? },
            _ => return None,
        };
        b.end(message)
    }
}

impl FromSound {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        match self {
            FromSound::Frame(frame) => {
                out.push(1);
                out.extend(frame);
            }
            FromSound::Levels(all) => {
                out.push(2);
                for (player, level, routes) in all {
                    out.extend(player.to_le_bytes());
                    out.extend([*level, routes.0]);
                }
            }
            FromSound::Devices { microphone, headphones } => out.extend([3, *microphone as u8, *headphones as u8]),
        }
        out
    }

    pub fn read(bytes: &[u8]) -> Option<FromSound> {
        let state = |byte| [DeviceState::Opening, DeviceState::Running, DeviceState::Forbidden, DeviceState::Missing, DeviceState::Resting].into_iter().find(|s| *s as u8 == byte);
        let mut b = Bytes(bytes);
        let message = match b.byte()? {
            1 => return (b.0.len() <= VOICE_MAX + 16).then(|| FromSound::Frame(b.0.to_vec())),
            2 => {
                let mut all = Vec::new();
                while !b.0.is_empty() {
                    all.push((b.number()?, b.byte()?, Routes(b.byte()?)));
                }
                FromSound::Levels(all)
            }
            3 => FromSound::Devices { microphone: state(b.byte()?)?, headphones: state(b.byte()?)? },
            _ => return None,
        };
        b.end(message)
    }
}

/// Dans un tuyau : la longueur, puis le message. Un message trop long est un défaut de celui qui l'écrit.
pub fn write(pipe: &mut impl Write, message: &[u8]) -> std::io::Result<()> {
    let length = u16::try_from(message.len()).ok().filter(|n| usize::from(*n) <= MESSAGE_MAX).ok_or(std::io::ErrorKind::InvalidInput)?;
    // D'un seul coup : l'autre bout ne se réveille qu'une fois.
    let mut whole = Vec::with_capacity(2 + message.len());
    whole.extend(length.to_le_bytes());
    whole.extend(message);
    pipe.write_all(&whole)?;
    pipe.flush()
}

/// Le message suivant, dans `into`. Faux : l'autre bout a fermé, entre deux messages.
pub fn read(pipe: &mut impl Read, into: &mut Vec<u8>) -> std::io::Result<bool> {
    let mut length = [0; 2];
    match pipe.read_exact(&mut length) {
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(false),
        r => r?,
    }
    let length = usize::from(u16::from_le_bytes(length));
    if length > MESSAGE_MAX {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    into.resize(length, 0);
    pipe.read_exact(into)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn to_sound() -> Vec<ToSound> {
        let place = Place { at: [1.0, -2.0, 3.5], wall: 0.5 };
        vec![
            ToSound::Batch(vec![7; 300]),
            ToSound::Scene { ear: Ear { at: [1.0; 3], right: [0.0, 1.0, 0.0] }, places: vec![(4, place), (70_000, place)] },
            ToSound::Scene { ear: Ear { at: [0.0; 3], right: [1.0, 0.0, 0.0] }, places: Vec::new() },
            ToSound::Talk { open: true, routes: Routes::NEAR.with(Routes::RADIO), reach: Reach::Shout },
            ToSound::Volume { player: 12, volume: 0.25 },
            ToSound::Reaches(Reaches { whisper_m: 2.0, talk_m: 10.0, shout_m: 40.0 }),
            ToSound::Devices { microphone: "Micro (é)".to_owned(), headphones: String::new() },
        ]
    }

    fn from_sound() -> Vec<FromSound> {
        vec![
            FromSound::Frame(vec![1; 80]),
            FromSound::Levels(vec![(0, 200, Routes::NEAR), (9, 3, Routes::NEAR.with(Routes::RADIO))]),
            FromSound::Levels(Vec::new()),
            FromSound::Devices { microphone: DeviceState::Forbidden, headphones: DeviceState::Running },
        ]
    }

    #[test]
    fn every_message_comes_back_the_same() {
        for m in to_sound() {
            assert_eq!(ToSound::read(&m.to_bytes()), Some(m));
        }
        for m in from_sound() {
            assert_eq!(FromSound::read(&m.to_bytes()), Some(m));
        }
    }

    #[test]
    fn a_damaged_message_is_left_aside() {
        for whole in to_sound().iter().skip(1).map(ToSound::to_bytes) {
            // Coupé n'importe où, ou un octet de trop : refusé, sauf une scène coupée entre deux joueurs.
            for cut in 0..whole.len() {
                if let Some(ToSound::Scene { places, .. }) = ToSound::read(&whole[..cut]) {
                    assert_eq!((cut - 25) / 20, places.len());
                } else {
                    assert_eq!(ToSound::read(&whole[..cut]), None, "{cut} octets de {whole:?}");
                }
            }
            assert_eq!(ToSound::read(&[&whole[..], &[0]].concat()), None);
        }
        assert_eq!(ToSound::read(&ToSound::Volume { player: 1, volume: f32::NAN }.to_bytes()), None);
        assert_eq!(ToSound::read(&vec![1; BATCH_MAX + 2]), None);
        assert_eq!((ToSound::read(&[]), ToSound::read(&[99])), (None, None));
        assert_eq!((FromSound::read(&[]), FromSound::read(&[3, 9, 0])), (None, None));
    }

    #[test]
    fn a_crowded_scene_keeps_the_first_places() {
        let place = Place { at: [0.0; 3], wall: 2.0 };
        let crowd = ToSound::Scene { ear: Ear { at: [0.0; 3], right: [1.0, 0.0, 0.0] }, places: (0..200).map(|p| (p, place)).collect() };
        let Some(ToSound::Scene { places, .. }) = ToSound::read(&crowd.to_bytes()) else { panic!() };
        assert_eq!((places.len(), places[47].0, places[0].1.wall), (PLACES_MAX, 47, 1.0));
        assert!(crowd.to_bytes().len() <= MESSAGE_MAX);
    }

    #[test]
    fn messages_follow_each_other_in_a_pipe() {
        let mut pipe = Vec::new();
        let all: Vec<_> = to_sound().iter().map(ToSound::to_bytes).collect();
        all.iter().for_each(|m| write(&mut pipe, m).unwrap());
        assert!(write(&mut pipe, &vec![0; MESSAGE_MAX + 1]).is_err());
        let (mut from, mut into) = (&pipe[..], Vec::new());
        for m in &all {
            assert!(read(&mut from, &mut into).unwrap());
            assert_eq!(&into, m);
        }
        assert!(!read(&mut from, &mut into).unwrap(), "fermé entre deux messages");
        assert!(read(&mut &pipe[..5], &mut into).is_err(), "coupé au milieu d'un message");
        assert!(read(&mut &[255u8, 255, 0][..], &mut into).is_err(), "une longueur impossible");
    }
}
