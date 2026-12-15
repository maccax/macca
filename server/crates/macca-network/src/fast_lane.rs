//! La voie rapide sur les datagrammes de QUIC : un octet de genre, puis un lot de poses ([`KIND_BATCH`]). Rien n'attend
//! ni n'est rejoué ; à l'arrivée, une file bornée garde les plus récents, et ce qui dépasse le budget de l'autre côté
//! ou est mal formé est jeté et compté, sans fermer la connexion.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
#[cfg(any(debug_assertions, test))]
use std::time::Duration;

use macca_sync::{BATCH_MAX, SendError, BATCH_HEADER_SIZE};

use crate::credit::{Credit, RateCap};

/// Le genre d'un datagramme qui porte un lot de poses.
pub const KIND_BATCH: u8 = 1;

/// Le genre et un lot plein.
pub(crate) const DATAGRAM_MAX: usize = 1 + BATCH_MAX;

/// Le tampon d'envoi des datagrammes de QUIC, en octets : sous la congestion, QUIC y jette les plus vieux.
pub(crate) const SEND_BUFFER: usize = 8 << 10;

/// Laisser passer les rafales ordinaires. Un aller-retour minimal déjà long
/// laisse peu de marge au dessin si la file dépasse un datagramme plein.
#[cfg(any(debug_assertions, test))]
pub(crate) fn congested(capacity: usize, free: usize, min_rtt: impl FnOnce() -> Duration) -> bool {
    capacity.saturating_sub(free) > 1280 && min_rtt() >= Duration::from_millis(250)
}

/// Par joueur : le relais les lit à chaque battement, un joueur en envoie un par battement.
pub(crate) const SERVER_QUEUE: usize = 16;

/// `macca-net` les lit dès qu'ils arrivent ; le serveur en envoie plusieurs par battement dans une foule.
pub(crate) const PLAYER_QUEUE: usize = 64;

/// Un joueur vu du serveur, ou le serveur vu d'un joueur.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FastLaneStats {
    /// Les lots partis et leurs octets, genre compris.
    pub batches_sent: u64,
    pub bytes_sent: u64,
    /// Les lots arrivés et gardés, et leurs octets.
    pub batches_received: u64,
    pub bytes_received: u64,
    /// Datagrammes de rappel, compris dans les octets, séparés des lots de poses.
    pub stops_sent: u64,
    /// Trames d'arrêt remises en avance, jusqu'à quatre pour un seul rappel.
    pub stops_advanced: u64,
    pub clocks_sent_with_stop: u64,
    pub clocks_advanced: u64,
    /// Refusés à l'envoi : crédit insuffisant ou reprise en cours ; trop grands pour `BATCH_MAX` ou le chemin.
    pub refused_credit: u64,
    pub refused_size: u64,
    /// Jetés à l'arrivée : au-delà du budget de l'autre côté ; file pleine (les plus vieux) ; mal formés.
    pub dropped_flood: u64,
    pub dropped_queue: u64,
    pub dropped_malformed: u64,
}

/// Les compteurs de la voie rapide d'une liaison.
#[derive(Default)]
pub(crate) struct FastLaneCounters {
    batches_sent: AtomicU64,
    bytes_sent: AtomicU64,
    batches_received: AtomicU64,
    bytes_received: AtomicU64,
    stops_sent: AtomicU64,
    pub(crate) stops_advanced: AtomicU64,
    clocks_sent_with_stop: AtomicU64,
    pub(crate) clocks_advanced: AtomicU64,
    pub(crate) refused_credit: AtomicU64,
    refused_size: AtomicU64,
    dropped_flood: AtomicU64,
    dropped_queue: AtomicU64,
    dropped_malformed: AtomicU64,
}

impl FastLaneCounters {
    pub(crate) fn stats(&self) -> FastLaneStats {
        FastLaneStats {
            batches_sent: self.batches_sent.load(Relaxed),
            bytes_sent: self.bytes_sent.load(Relaxed),
            batches_received: self.batches_received.load(Relaxed),
            bytes_received: self.bytes_received.load(Relaxed),
            stops_sent: self.stops_sent.load(Relaxed),
            stops_advanced: self.stops_advanced.load(Relaxed),
            clocks_sent_with_stop: self.clocks_sent_with_stop.load(Relaxed),
            clocks_advanced: self.clocks_advanced.load(Relaxed),
            refused_credit: self.refused_credit.load(Relaxed),
            refused_size: self.refused_size.load(Relaxed),
            dropped_flood: self.dropped_flood.load(Relaxed),
            dropped_queue: self.dropped_queue.load(Relaxed),
            dropped_malformed: self.dropped_malformed.load(Relaxed),
        }
    }
}

/// Les lots arrivés par une connexion, en attente d'être lus.
pub(crate) struct Arrivals {
    queue: VecDeque<Vec<u8>>,
    max_batches: usize,
    cap: RateCap,
    /// Côté serveur : le joueur est dans la liste de ceux qui ont des lots à remettre.
    pub(crate) listed: bool,
}

impl Arrivals {
    /// `bytes_per_second` : le budget de l'autre côté, 0 sans limite ; une demi-seconde passe d'un coup (la gigue).
    pub(crate) fn new(bytes_per_second: u32, max_batches: usize) -> Arrivals {
        let burst = (bytes_per_second as usize / 2).max(4 * DATAGRAM_MAX);
        Arrivals {
            queue: VecDeque::new(),
            max_batches: max_batches.max(1),
            cap: RateCap::new(bytes_per_second, burst),
            listed: false,
        }
    }

    /// Vrai si le lot est gardé. Seuls son genre et sa longueur sont vérifiés : le relais et `macca-net` le lisent.
    pub(crate) fn deliver(&mut self, datagram: &[u8], c: &FastLaneCounters) -> bool {
        let batch = match datagram.split_first() {
            Some((&KIND_BATCH, batch)) if (BATCH_HEADER_SIZE..=BATCH_MAX).contains(&batch.len()) => batch,
            _ => {
                c.dropped_malformed.fetch_add(1, Relaxed);
                return false;
            }
        };
        if !self.cap.take(datagram.len()) {
            c.dropped_flood.fetch_add(1, Relaxed);
            return false;
        }
        if self.queue.len() >= self.max_batches {
            self.queue.pop_front();
            c.dropped_queue.fetch_add(1, Relaxed);
        }
        self.queue.push_back(batch.to_vec());
        c.batches_received.fetch_add(1, Relaxed);
        c.bytes_received.fetch_add(datagram.len() as u64, Relaxed);
        true
    }

    pub(crate) fn allow_stop(&mut self, len: usize, c: &FastLaneCounters) -> bool {
        if !(crate::stop::SIZE..=crate::stop::MAX_SIZE).contains(&len) {
            c.dropped_malformed.fetch_add(1, Relaxed);
            return false;
        }
        if !self.cap.take(len) {
            c.dropped_flood.fetch_add(1, Relaxed);
            return false;
        }
        c.bytes_received.fetch_add(len as u64, Relaxed);
        true
    }

    pub(crate) fn take(&mut self) -> Option<Vec<u8>> {
        self.queue.pop_front()
    }

    pub(crate) fn empty(&self) -> bool {
        self.queue.is_empty()
    }

    /// Après une reprise (des poses d'avant la coupure) ou un départ.
    pub(crate) fn clear(&mut self) {
        self.queue.clear();
    }
}

/// Sous `BATCH_MAX` tant que la découverte du MTU n'a pas fini ; 0 si l'autre côté refuse les datagrammes.
pub(crate) fn batch_max(connection: &quinn::Connection) -> usize {
    connection.max_datagram_size().map_or(0, |n| n.saturating_sub(1).min(BATCH_MAX))
}

/// Un seul essai. Une connexion remplacée ne reprend pas le rappel.
pub(crate) fn send_stop(connection: &quinn::Connection, c: &FastLaneCounters, reminder: crate::stop::Reminder) {
    let size = reminder.bytes.len();
    if connection.send_datagram(reminder.bytes.into()).is_ok() {
        c.stops_sent.fetch_add(1, Relaxed);
        if reminder.clock { c.clocks_sent_with_stop.fetch_add(1, Relaxed); }
        c.bytes_sent.fetch_add(size as u64, Relaxed);
    }
}

/// En un datagramme, s'il tient et si le crédit le permet ; n'attend jamais.
pub(crate) fn send(
    connection: &quinn::Connection,
    credit: &Credit,
    c: &FastLaneCounters,
    batch: &[u8],
) -> Result<(), SendError> {
    if batch.len() > batch_max(connection) {
        c.refused_size.fetch_add(1, Relaxed);
        return Err(if connection.max_datagram_size().is_none() { SendError::Unknown } else { SendError::TooLarge });
    }
    let size = 1 + batch.len();
    if !credit.take_fast(size) {
        c.refused_credit.fetch_add(1, Relaxed);
        return Err(SendError::Credit);
    }
    let mut datagram = Vec::with_capacity(size);
    datagram.push(KIND_BATCH);
    datagram.extend_from_slice(batch);
    match connection.send_datagram(datagram.into()) {
        Ok(()) => {
            c.batches_sent.fetch_add(1, Relaxed);
            c.bytes_sent.fetch_add(size as u64, Relaxed);
            Ok(())
        }
        Err(quinn::SendDatagramError::TooLarge) => {
            c.refused_size.fetch_add(1, Relaxed);
            Err(SendError::TooLarge)
        }
        // Connexion perdue (reprise ou fin de session) : rien ne part maintenant.
        Err(quinn::SendDatagramError::ConnectionLost(_)) => {
            c.refused_credit.fetch_add(1, Relaxed);
            Err(SendError::Credit)
        }
        Err(_) => Err(SendError::Unknown),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_pressure_requires_both_a_slow_path_and_a_backlog() {
        let slow = || Duration::from_millis(250);
        assert!(!congested(8192, 8192 - 1280, || panic!("inutile de lire le temps de trajet")));
        assert!(congested(8192, 8192 - 1281, slow));
        assert!(!congested(8192, 0, || Duration::from_millis(249)));
        assert!(!congested(1280, 0, slow));
        assert!(!congested(8192, 8160, slow));
    }

    fn datagram(batch: usize) -> Vec<u8> {
        let mut d = vec![KIND_BATCH];
        d.resize(1 + batch, 0);
        d
    }

    #[test]
    fn datagram_shape_is_checked() {
        let c = FastLaneCounters::default();
        let mut a = Arrivals::new(0, 8);
        assert!(!a.deliver(&[], &c));
        assert!(!a.deliver(&[KIND_BATCH], &c), "un lot sans son en-tête");
        assert!(!a.deliver(&datagram(BATCH_MAX + 1), &c), "plus grand qu'un lot");
        let mut other = datagram(20);
        other[0] = 9;
        assert!(!a.deliver(&other, &c), "un genre inconnu");
        assert!(a.deliver(&datagram(BATCH_HEADER_SIZE), &c));
        assert!(a.deliver(&datagram(BATCH_MAX), &c));
        let m = c.stats();
        assert_eq!((m.dropped_malformed, m.batches_received, m.bytes_received), (4, 2, (2 + BATCH_HEADER_SIZE + BATCH_MAX) as u64));
        assert_eq!(a.take().map(|l| l.len()), Some(BATCH_HEADER_SIZE), "le genre est retiré");
    }

    /// La file pleine garde les plus récents ; une inondation au-delà du budget est jetée.
    #[test]
    fn flood_fills_nothing() {
        let c = FastLaneCounters::default();
        let mut a = Arrivals::new(0, 4);
        for i in 0..10u8 {
            let mut d = datagram(10);
            d[1] = i;
            a.deliver(&d, &c);
        }
        assert_eq!(c.stats().dropped_queue, 6);
        let firsts: Vec<u8> = std::iter::from_fn(|| a.take()).map(|l| l[0]).collect();
        assert_eq!(firsts, [6, 7, 8, 9], "les plus vieux sont jetés d'abord");
        // 32 000 octets/s : une demi-seconde passe d'un coup, le reste est jeté.
        let mut a = Arrivals::new(32_000, 1_000);
        let mut kept = 0;
        for _ in 0..1_000 {
            if a.deliver(&datagram(BATCH_MAX), &c) {
                kept += 1;
            }
        }
        assert!((13..=15).contains(&kept), "{kept}");
        assert!(c.stats().dropped_flood >= 985);
    }
}
