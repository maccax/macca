//! Partager les octets d'une sortie de voiture vue par plusieurs joueurs.
//! Le pont conserve chaque destinataire et l'ordre de remise du monde, y compris entre joueurs.

use std::sync::Arc;

use macca_sync::{EntityMessage, NetId};

pub(super) const MIN_BATCH: usize = 32;
pub(super) const SLOTS: usize = 512;

pub(super) type Messages = Vec<(u32, EntityMessage)>;
pub(super) type Encoded = Vec<(u32, Arc<[u8]>)>;
type Shared = Option<(State, Arc<[u8]>)>;

// Tous les champs du format. +0.0 et -0.0 sont égaux en jeu mais diffèrent sur le fil.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Seat(NetId, NetId, i8),
    Parked(NetId, u32, u32, u16, [u32; 3], [i16; 3]),
}

fn state(message: &EntityMessage) -> Option<(usize, State)> {
    match *message {
        EntityMessage::Seat { ped, vehicle, seat } => Some((ped.index as usize, State::Seat(ped, vehicle, seat))),
        EntityMessage::Parked { vehicle, epoch, tick, flags, position, rotation } => {
            Some((vehicle.index as usize, State::Parked(vehicle, epoch, tick, flags, position.map(f32::to_bits), rotation)))
        }
        _ => None,
    }
}

pub(super) fn separate(messages: Messages) -> Encoded {
    messages.into_iter().map(|(player, m)| (player, Arc::from(m.to_bytes()))).collect()
}

// Une seule apparition par index possible : même les grands lots de créations ou de
// sièges distincts restent sur le chemin ordinaire. Une collision ne vaut pas égalité.
pub(super) fn may_repeat(messages: &[(u32, EntityMessage)]) -> bool {
    let mut seen = [0u64; SLOTS / 64];
    for (_, m) in messages {
        let id = match m {
            EntityMessage::Seat { ped, .. } => ped,
            EntityMessage::Parked { vehicle, .. } => vehicle,
            _ => continue,
        };
        let i = id.index as usize % SLOTS;
        let bit = 1u64 << (i % 64);
        if seen[i / 64] & bit != 0 {
            return true;
        }
        seen[i / 64] |= bit;
    }
    false
}

pub(super) fn encode(messages: Messages) -> Encoded {
    if messages.len() < MIN_BATCH || !may_repeat(&messages) {
        return separate(messages);
    }
    // Au plus 512 états, libérés à la fin de cet appel. Un index qui tombe dans la même
    // case remplace l'occupant après comparaison de l'état complet, génération comprise.
    let size = messages.len().min(SLOTS).next_power_of_two();
    let mut cache: Vec<Shared> = vec![None; size];
    messages.into_iter().map(|(player, m)| {
        let Some((index, key)) = state(&m) else { return (player, Arc::from(m.to_bytes())) };
        let slot = &mut cache[index % size];
        if let Some((prior, payload)) = slot && *prior == key {
            return (player, payload.clone());
        }
        let payload: Arc<[u8]> = m.to_bytes().into();
        *slot = Some((key, payload.clone()));
        (player, payload)
    }).collect()
}
