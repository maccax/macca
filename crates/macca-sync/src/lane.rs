//! La voie rapide vue du serveur : l'interface vers le transport (les datagrammes QUIC de `macca-network`), et sa
//! version en mémoire pour les essais.

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, MutexGuard};

use crate::BATCH_MAX;

/// Pourquoi un lot n'est pas parti.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendError {
    /// Le joueur n'est pas (ou plus) connecté.
    Unknown,
    /// Crédit insuffisant : rien n'est parti.
    Credit,
    /// Plus grand qu'un datagramme ([`FastLane::batch_max`]).
    TooLarge,
}

/// Des lots de poses jamais rejoués ni en file derrière la voie fiable ; aucune méthode n'attend. Le crédit est le
/// budget du joueur (`network_playerBytesPerSecond`), commun aux deux voies.
pub trait FastLane: Send + Sync {
    /// Rien n'est envoyé sans assez de crédit.
    fn send(&self, player: u32, batch: &[u8]) -> Result<(), SendError>;
    /// Le lot suivant reçu, avec son joueur.
    fn receive(&self) -> Option<(u32, Vec<u8>)>;
    /// Octets que ce joueur peut encore recevoir ; 0 s'il n'est pas connecté.
    fn credit(&self, player: u32) -> usize;
    /// Une file de datagrammes chargée sur un chemin lent. Le monde peut alors
    /// espacer les poses du corps sans ralentir les positions et les arrêts.
    fn congested(&self, _player: u32) -> bool { false }
    /// Octets débités en plus du lot à chaque envoi. Ils ne font pas partie de `batch_max`.
    fn batch_overhead(&self) -> usize {
        0
    }
    /// Le plus grand lot qui tient dans un datagramme vers ce joueur, 0 s'il n'est pas connecté : sous [`BATCH_MAX`]
    /// tant que QUIC n'a pas mesuré le chemin.
    fn batch_max(&self, _player: u32) -> usize {
        BATCH_MAX
    }
}

/// Pour les essais : le crédit se règle à la main.
#[derive(Default)]
pub struct MemoryLane {
    state: Mutex<State>,
    kind_byte: bool,
}

#[derive(Default)]
struct State {
    received: VecDeque<(u32, Vec<u8>)>,
    sent: HashMap<u32, Vec<Vec<u8>>>,
    credits: HashMap<u32, usize>,
}

impl MemoryLane {
    /// Facturer le genre de chaque datagramme comme sur la voie QUIC.
    pub fn with_datagram_kind() -> Self {
        Self { kind_byte: true, ..Self::default() }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn connect(&self, player: u32, credit: usize) {
        let mut e = self.state();
        e.credits.insert(player, credit);
        e.sent.entry(player).or_default();
    }

    pub fn disconnect(&self, player: u32) {
        let mut e = self.state();
        e.credits.remove(&player);
        e.sent.remove(&player);
    }

    pub fn set_credit(&self, player: u32, credit: usize) {
        if let Some(c) = self.state().credits.get_mut(&player) {
            *c = credit;
        }
    }

    /// Simule un lot reçu de ce joueur.
    pub fn deliver(&self, player: u32, batch: Vec<u8>) {
        self.state().received.push_back((player, batch));
    }

    /// Les lots envoyés à ce joueur depuis la dernière lecture.
    pub fn take_sent(&self, player: u32) -> Vec<Vec<u8>> {
        self.state().sent.get_mut(&player).map(std::mem::take).unwrap_or_default()
    }
}

impl FastLane for MemoryLane {
    fn send(&self, player: u32, batch: &[u8]) -> Result<(), SendError> {
        if batch.len() > BATCH_MAX {
            return Err(SendError::TooLarge);
        }
        let mut e = self.state();
        let credit = e.credits.get_mut(&player).ok_or(SendError::Unknown)?;
        let cost = batch.len() + self.batch_overhead();
        if *credit < cost {
            return Err(SendError::Credit);
        }
        *credit -= cost;
        e.sent.entry(player).or_default().push(batch.to_vec());
        Ok(())
    }

    fn receive(&self) -> Option<(u32, Vec<u8>)> {
        self.state().received.pop_front()
    }

    fn credit(&self, player: u32) -> usize {
        self.state().credits.get(&player).copied().unwrap_or(0)
    }

    fn batch_overhead(&self) -> usize {
        usize::from(self.kind_byte)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_lane_round_trip() {
        let v = MemoryLane::default();
        assert_eq!(v.send(1, &[0; 10]), Err(SendError::Unknown));
        v.connect(1, 100);
        assert_eq!(v.send(1, &[0; BATCH_MAX + 1]), Err(SendError::TooLarge));
        assert_eq!(v.send(1, &[1; 60]), Ok(()));
        assert_eq!(v.credit(1), 40);
        assert_eq!(v.send(1, &[2; 60]), Err(SendError::Credit), "rien ne part sans crédit");
        assert_eq!(v.take_sent(1), vec![vec![1; 60]]);
        v.set_credit(1, 100);
        assert_eq!(v.send(1, &[2; 60]), Ok(()));
        v.deliver(1, vec![9]);
        assert_eq!(v.receive(), Some((1, vec![9])));
        assert_eq!(v.receive(), None);
        v.disconnect(1);
        assert_eq!(v.credit(1), 0);
    }
}
