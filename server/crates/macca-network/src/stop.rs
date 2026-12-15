//! Rappel facultatif d'un arrêt d'animation sur une liaison lente. Le flux fiable
//! reste la seule source d'accusés et de reprise. Jamais de rappel du joueur au serveur.

use std::sync::Arc;
use std::time::Duration;

use macca_resources::frame::{self, Direction, Limits};
use macca_resources::transport::Message;
use macca_sync::{ClipPair, EntityMessage};

use crate::{fast_lane::KIND_BATCH, stream};

#[cfg(test)]
mod tests;

pub(crate) const KIND: u8 = 2;
pub(crate) const GROUP: u8 = 3;
const COUNT: usize = 4;
/// Une trame entité (version, genre, taille sur un octet) et Clips sans couche.
pub(crate) const FRAME: usize = 3 + 15;
pub(crate) const SIZE: usize = 1 + 8 + FRAME;
/// La réponse d'horloge comporte deux octets et dix entiers LEB128, dont une cadence de 30 à 120.
const CLOCK_MAX: usize = 2 + 9 * 10 + 1;
pub(crate) const MAX_SIZE: usize = 10 + COUNT * FRAME + CLOCK_MAX;
pub(crate) const WAIT: Duration = Duration::from_millis(110);
pub(crate) const MIN_RTT: Duration = Duration::from_millis(120);

/// Appelé après contrôle du genre, de la taille et du débit de ce lot de poses.
pub(crate) fn advertised(datagram: &[u8]) -> u8 {
    match datagram {
        [KIND_BATCH, macca_sync::VERSION, _, reads, 0, ..] if *reads >= macca_sync::READS_STOP => *reads,
        _ => 0,
    }
}

fn decode(bytes: &[u8], limits: &Limits) -> Option<Message> {
    if bytes.len() != FRAME {
        return None;
    }
    let message = frame::decode(bytes, limits, Direction::ToClient).ok()?;
    let Message::Entity { payload } = &message else { return None };
    match EntityMessage::from_bytes(payload).ok()? {
        EntityMessage::Clips { ped, clips, .. } if !ped.is_none() && clips == ClipPair::NONE => Some(message),
        _ => None,
    }
}

pub(crate) fn packet(number: u64, frame: &[u8], limits: &Limits) -> Option<[u8; SIZE]> {
    let bytes = frame.get(stream::HEADER..)?;
    decode(bytes, limits)?;
    let mut packet = [0; SIZE];
    packet[0] = KIND;
    packet[1..9].copy_from_slice(&number.to_le_bytes());
    packet[9..].copy_from_slice(bytes);
    Some(packet)
}

fn clock(bytes: &[u8], limits: &Limits) -> Option<Message> {
    if bytes.len() > CLOCK_MAX { return None; }
    let message = frame::decode(bytes, limits, Direction::ToClient).ok()?;
    matches!(message, Message::Response { .. }).then_some(message)
}

/// À l'échéance seulement, réutiliser la trame qui précède immédiatement cet arrêt.
/// Une action, une marque de contenu ou un autre geste attend toujours le flux fiable.
pub(crate) fn previous_clock(
    sequence: &crate::sequence::Sequence, number: u64, reads: u8, limits: &Limits,
) -> Option<Arc<[u8]>> {
    if reads < macca_sync::READS_CLOCK_STOP { return None; }
    let previous = sequence.unacked(number.checked_sub(1)?)?;
    clock(previous.get(stream::HEADER..)?, limits)?;
    Some(previous)
}

pub(crate) struct Reminder {
    pub bytes: Vec<u8>,
    pub clock: bool,
}

/// Un seul datagramme par échéance. Les arrêts qui suivent doivent déjà être
/// dans la mémoire de reprise et consécutifs. On ne traverse aucune autre action.
pub(crate) fn reminder(
    first: &[u8; SIZE], sequence: &crate::sequence::Sequence, reads: u8, limits: &Limits, credit: &crate::credit::Credit,
) -> Option<Reminder> {
    if reads >= macca_sync::READS_CLOCK_STOP {
        let number = u64::from_le_bytes(first[1..9].try_into().ok()?);
        let previous = previous_clock(sequence, number, reads, limits);
        let prefix = previous.as_ref().map_or(&[][..], |f| &f[stream::HEADER..]);
        let mut frames = [[0; FRAME]; COUNT];
        frames[0].copy_from_slice(&first[9..]);
        let mut count = 1;
        while count < COUNT {
            let Some(n) = number.checked_add(count as u64) else { break };
            let Some(frame) = sequence.unacked(n) else { break };
            let payload = &frame[stream::HEADER..];
            if decode(payload, limits).is_none() { break; }
            frames[count].copy_from_slice(payload);
            count += 1;
        }
        // Garder le début du groupe si le budget se resserre.
        while count > 1 || (count == 1 && !prefix.is_empty()) {
            let size = 10 + count * FRAME + prefix.len();
            if credit.take_spare(size) {
                let mut bytes = Vec::with_capacity(size);
                bytes.push(GROUP);
                bytes.extend_from_slice(&first[1..9]);
                bytes.push(count as u8);
                bytes.extend_from_slice(frames[..count].as_flattened());
                bytes.extend_from_slice(prefix);
                return Some(Reminder { bytes, clock: !prefix.is_empty() });
            }
            count -= 1;
        }
    }
    credit.take_spare(SIZE).then(|| Reminder { bytes: first.to_vec(), clock: false })
}

/// Remise sous le verrou de la file cliente. Les copies restent à confirmer
/// dans l'ordre, même si la connexion reprend entre deux trames.
#[derive(Default)]
pub(crate) struct Pending {
    clock: Option<Box<[u8]>>,
    stops: std::collections::VecDeque<[u8; FRAME]>,
}

pub(crate) struct Preview {
    pub clock: Option<Message>,
    pub clock_weight: usize,
    pub stops: Vec<Message>,
}

impl Pending {
    pub(crate) fn accept(
        &mut self, packet: &[u8], limits: &Limits, received: u64, room: impl FnOnce(usize, usize) -> bool,
    ) -> Option<Preview> {
        if !self.stops.is_empty() || !(SIZE..=MAX_SIZE).contains(&packet.len()) {
            return None;
        }
        let number = u64::from_le_bytes(packet[1..9].try_into().ok()?);
        let (frames, extra) = match packet[0] {
            KIND if packet.len() == SIZE => (&packet[9..], &[][..]),
            GROUP if (1..=COUNT).contains(&(packet[9] as usize)) => {
                packet[10..].split_at_checked(packet[9] as usize * FRAME)?
            }
            _ => return None,
        };
        let next = received.checked_add(1)?;
        let last = number.checked_add((frames.len() / FRAME - 1) as u64)?;
        if number == 0 || next > last || number.saturating_sub(next) > 1 { return None; }
        let response = if !extra.is_empty() && number > 1 {
            let c = clock(extra, limits)?;
            (next < number).then_some(c)
        } else if !extra.is_empty() || next < number {
            return None;
        } else { None };
        let skip = next.saturating_sub(number) as usize;
        let clock_weight = if response.is_some() { extra.len() + stream::HEADER } else { 0 };
        let n = frames.len() / FRAME - skip;
        if !room(n + usize::from(response.is_some()), n * (FRAME + stream::HEADER) + clock_weight) {
            return None;
        }
        let (frames, _) = frames.as_chunks::<FRAME>();
        let mut stops = Vec::with_capacity(n);
        for (i, f) in frames.iter().enumerate() {
            let stop = decode(f, limits)?;
            if i >= skip { stops.push(stop); }
        }
        // Toute la validation précède la modification de la file.
        self.stops.extend(frames[skip..].iter().copied());
        self.clock = response.as_ref().map(|_| extra.into());
        Some(Preview { clock: response, clock_weight, stops })
    }

    /// Vrai si le prochain message fiable a déjà été remis. L'accusé reste à envoyer.
    pub(crate) fn confirm(&mut self, frame: &[u8]) -> Result<bool, ()> {
        if let Some(expected) = self.clock.take() {
            return if expected.as_ref() == frame { Ok(true) } else { Err(()) };
        }
        match self.stops.pop_front() {
            None => Ok(false),
            Some(expected) if expected == frame => Ok(true),
            Some(_) => Err(()),
        }
    }
}
