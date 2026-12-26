//! Les voix sur les datagrammes de QUIC, à côté des poses : un octet de genre, puis la trame d'un joueur vers le serveur, ou un lot de voix vers lui (`macca-voice`). Une voix en retard ne sert plus à
//! rien : rien n'attend ni n'est rejoué. Elles paient au budget du joueur, comme les poses, qui gardent leur part.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard};

use macca_sync::BATCH_MAX;

use crate::credit::{Credit, RateCap};

/// Le genre d'un datagramme qui porte des voix.
pub const KIND_VOICE: u8 = 4;
/// Ce que le programme d'un joueur dit en arrivant quand il sait jouer les voix. Les autres n'en reçoivent jamais.
pub const HEARS: &str = "reads:voice";

/// Ce qui attend le relais, tous joueurs ensemble : bien plus qu'un tour de vingt millisecondes d'un serveur plein. Au-delà, les plus vieilles tombent.
const WAITING: usize = 4096;
/// Ce qu'un joueur peut dire, en octets par seconde : le double d'une voix à 32 kbit/s. Le surplus d'un joueur qui inonde le serveur est jeté.
const PLAYER_BYTES_PER_SECOND: u32 = 10_000;
/// Une voix dans un lot, en octets : de quoi compter combien tiennent.
const ONE_VOICE: usize = 80;

/// Les voix arrivées, dans l'ordre, avec leur joueur (0 chez le joueur : le serveur).
#[derive(Default)]
pub(crate) struct Inbox {
    queue: Mutex<VecDeque<(u32, Vec<u8>)>>,
    dropped: AtomicU64,
}

impl Inbox {
    fn queue(&self) -> MutexGuard<'_, VecDeque<(u32, Vec<u8>)>> {
        self.queue.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn put(&self, player: u32, voice: &[u8]) {
        let mut q = self.queue();
        if q.len() >= WAITING {
            q.pop_front();
            self.dropped.fetch_add(1, Relaxed);
        }
        q.push_back((player, voice.to_vec()));
    }

    pub(crate) fn take(&self) -> Option<(u32, Vec<u8>)> {
        self.queue().pop_front()
    }

    pub(crate) fn dropped(&self) -> u64 {
        self.dropped.load(Relaxed)
    }
}

/// La limite d'un joueur ; une demi-seconde passe d'un coup, le temps d'une secousse du réseau.
pub(crate) fn player_cap() -> RateCap {
    RateCap::new(PLAYER_BYTES_PER_SECOND, PLAYER_BYTES_PER_SECOND as usize / 2)
}

/// Combien de voix tiennent dans ce qui reste au joueur, une fois un lot de poses mis de côté.
pub(crate) fn room(credit: &Credit) -> usize {
    credit.fast_available().saturating_sub(BATCH_MAX) / ONE_VOICE
}

/// En un datagramme, s'il tient et si le budget le permet ; n'attend jamais. Faux : rien n'est parti.
pub(crate) fn send(connection: &quinn::Connection, credit: &Credit, voice: &[u8]) -> bool {
    let size = 1 + voice.len();
    if voice.is_empty() || connection.max_datagram_size().is_none_or(|most| size > most) || !credit.take_fast(size) {
        return false;
    }
    let mut datagram = Vec::with_capacity(size);
    datagram.push(KIND_VOICE);
    datagram.extend_from_slice(voice);
    connection.send_datagram(datagram.into()).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_inbox_keeps_the_newest_voices() {
        let inbox = Inbox::default();
        (0..WAITING as u32 + 10).for_each(|n| inbox.put(n, &[1]));
        assert_eq!((inbox.take(), inbox.dropped()), (Some((10, vec![1])), 10));
    }

    #[test]
    fn a_flood_of_voices_is_cut_and_a_voice_is_not() {
        let mut cap = player_cap();
        let taken = (0..1000).filter(|_| cap.take(68)).count();
        assert!((70..=80).contains(&taken), "une demi-seconde d'un coup, pas plus : {taken}");
        const { assert!(PLAYER_BYTES_PER_SECOND > 50 * 88, "une voix à 32 kbit/s passe") };
    }

    #[test]
    fn poses_keep_their_share() {
        assert!(room(&Credit::new(0, 1)) > 100, "sans limite");
        let tight = Credit::new(32_000, 128 << 10);
        assert!(room(&tight) < 20);
        while tight.take_fast(400) {}
        assert_eq!(room(&tight), 0, "les poses ont tout pris : aucune voix");
    }
}
