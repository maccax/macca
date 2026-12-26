//! Ce que les deux bouts partagent : la file sortante bornée d'une liaison, son budget d'octets, ses compteurs. Le fil
//! des scripts y pose des trames cadrées sans jamais attendre (une place ou un refus) ; l'écrivain du réseau la vide au
//! rythme du budget, et s'arrête sur une marque du contenu tant que ce contenu n'est pas remis au joueur.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use tokio::sync::Notify;

use crate::Closing;
use crate::broadcast::Frame;

/// Ce qui attend dans une file sortante.
#[derive(Clone, Debug)]
pub(crate) enum OutgoingItem {
    /// Une trame cadrée, pour le flux des scripts.
    Frame(Frame),
    /// Le contenu de cette demande (ou un plus récent) doit être remis au joueur avant la suite.
    Content(u64),
    /// Toutes les clés du contenu remis : le joueur est accepté.
    Keys,
}

/// Où une trame tombe dans l'arrivée d'un joueur. L'accueil l'ouvre ; l'état du serveur (les réglages, l'état global, celui de chaque joueur présent) la remplit, d'un coup ; le
/// premier message ordinaire la ferme. Ce qu'elle pose n'est pas un retard : la borne de la file ne compte que ce qui vient ensuite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Moment {
    Begin,
    Within,
    After,
}

/// Comment une liaison se termine, dit à son écrivain.
#[derive(Clone, Debug)]
pub(crate) struct End {
    pub closing: Closing,
    /// La raison, envoyée à l'autre côté avec la fermeture.
    pub reason: String,
    /// Écrire d'abord ce qui attend (une expulsion, un départ) ; sinon, l'abandonner.
    pub clear: bool,
}

/// Pourquoi une trame n'entre pas dans la file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum QueueRefusal {
    /// La file est à sa borne : l'autre côté ne suit pas.
    Full,
    /// La liaison se termine.
    Closed,
}

pub(crate) struct OutgoingQueue {
    state: Mutex<OutgoingEntry>,
    signal: Notify,
    messages_max: usize,
    max_bytes: usize,
    /// Ce que l'arrivée d'un joueur peut poser, en octets.
    arrival_max: usize,
}

struct OutgoingEntry {
    queue: VecDeque<OutgoingItem>,
    bytes: usize,
    end: Option<End>,
    /// Son arrivée est en cours.
    arriving: bool,
    /// De ce qui attend, ce que son arrivée a posé : toujours devant. Des messages, des octets.
    arrival: (usize, usize),
}

impl OutgoingEntry {
    /// Y a-t-il la place pour `messages` de plus, qui pèsent `bytes` ?
    fn room(&self, messages: usize, bytes: usize, of: &OutgoingQueue) -> bool {
        if self.arriving {
            return self.bytes.saturating_add(bytes) <= of.arrival_max;
        }
        self.queue.len() + messages <= of.messages_max + self.arrival.0 && self.bytes + bytes <= of.max_bytes + self.arrival.1
    }

    fn add(&mut self, messages: usize, bytes: usize) {
        self.bytes += bytes;
        if self.arriving {
            self.arrival = (self.arrival.0 + messages, self.arrival.1 + bytes);
        }
    }

    /// Vrai : elle vient de son arrivée.
    fn pop(&mut self) -> Option<(OutgoingItem, bool)> {
        let outgoing = self.queue.pop_front()?;
        let bytes = if let OutgoingItem::Frame(t) = &outgoing { t.len() } else { 0 };
        self.bytes -= bytes;
        let arriving = self.arrival.0 > 0;
        self.arrival = if self.arrival.0 > 1 { (self.arrival.0 - 1, self.arrival.1.saturating_sub(bytes)) } else { (0, 0) };
        Some((outgoing, arriving))
    }
}

impl OutgoingQueue {
    pub(crate) fn new(messages_max: usize, max_bytes: usize) -> OutgoingQueue {
        OutgoingQueue {
            state: Mutex::new(OutgoingEntry { queue: VecDeque::new(), bytes: 0, end: None, arriving: false, arrival: (0, 0) }),
            signal: Notify::new(),
            messages_max: messages_max.max(1),
            max_bytes,
            arrival_max: max_bytes,
        }
    }

    pub(crate) fn arriving_with(self, arrival_max: usize) -> OutgoingQueue {
        OutgoingQueue { arrival_max, ..self }
    }

    fn state(&self) -> MutexGuard<'_, OutgoingEntry> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Pose une trame, sans attendre. Une file vide prend toujours une trame, même plus grosse que sa borne.
    pub(crate) fn push(&self, frame: Arc<[u8]>) -> Result<(), QueueRefusal> {
        self.push_frame(Frame::Plain(frame), Moment::After)
    }

    pub(crate) fn push_frame(&self, frame: Frame, moment: Moment) -> Result<(), QueueRefusal> {
        self.place(OutgoingItem::Frame(frame), moment)
    }

    /// Une seule prise du verrou et un réveil pour des trames consécutives. Si le lot
    /// ne tient pas en entier, l'appelant conserve toutes les trames pour la voie habituelle.
    pub(crate) fn try_frames(&self, frames: &mut Vec<Arc<[u8]>>) -> bool {
        let bytes: usize = frames.iter().map(|f| f.len()).sum();
        let mut e = self.state();
        if e.end.is_some() || !e.room(frames.len(), bytes, self) {
            return false;
        }
        e.add(frames.len(), bytes);
        e.queue.extend(frames.drain(..).map(|f| OutgoingItem::Frame(Frame::Plain(f))));
        drop(e);
        self.signal.notify_one();
        true
    }

    /// Pose une marque du contenu, sans attendre : elle compte comme un message, sans octets.
    pub(crate) fn push_content(&self, generation: u64) -> Result<(), QueueRefusal> {
        self.place(OutgoingItem::Content(generation), Moment::Within)
    }

    /// Pose la marque des clés, sans attendre.
    pub(crate) fn push_keys(&self) -> Result<(), QueueRefusal> {
        self.place(OutgoingItem::Keys, Moment::Within)
    }

    fn place(&self, outgoing: OutgoingItem, moment: Moment) -> Result<(), QueueRefusal> {
        let bytes = match &outgoing {
            OutgoingItem::Frame(t) => t.len(),
            OutgoingItem::Content(_) | OutgoingItem::Keys => 0,
        };
        let mut e = self.state();
        if e.end.is_some() {
            return Err(QueueRefusal::Closed);
        }
        match moment {
            Moment::Begin => e.arriving = true,
            Moment::Within => {}
            Moment::After => e.arriving = false,
        }
        if !e.queue.is_empty() && !e.room(1, bytes, self) {
            return Err(QueueRefusal::Full);
        }
        e.add(1, bytes);
        e.queue.push_back(outgoing);
        drop(e);
        self.signal.notify_one();
        Ok(())
    }

    /// Termine la file : plus rien n'y entre. Faux si elle l'était déjà.
    pub(crate) fn finish(&self, end: End) -> bool {
        let mut e = self.state();
        if e.end.is_some() {
            return false;
        }
        if !end.clear {
            e.queue.clear();
            (e.bytes, e.arrival) = (0, (0, 0));
        }
        e.end = Some(end);
        drop(e);
        self.signal.notify_one();
        true
    }

    /// Les octets en attente.
    pub(crate) fn bytes(&self) -> usize {
        self.state().bytes
    }

    /// La trame (ou la marque) suivante ; quand la file est terminée (et vidée, s'il le faut), sa fin.
    pub(crate) async fn next(&self) -> Result<OutgoingItem, End> {
        self.next_or_arrival().await.map(|(outgoing, _)| outgoing)
    }

    /// Pareil ; vrai si elle vient de l'arrivée du joueur, qui part au débit des fichiers.
    pub(crate) async fn next_or_arrival(&self) -> Result<(OutgoingItem, bool), End> {
        loop {
            // (Le signal est pris avant de regarder la file : une trame posée entre les deux n'est pas manquée.)
            let wait = self.signal.notified();
            {
                let mut e = self.state();
                if let Some(outgoing) = e.pop() {
                    return Ok(outgoing);
                }
                if let Some(end) = &e.end {
                    return Err(end.clone());
                }
            }
            wait.await;
        }
    }
}

/// Le budget d'octets d'un sens d'une liaison : un seau qui se remplit au débit permis, jusqu'à la rafale.
pub(crate) struct Bucket {
    rate: f64,
    capacity: f64,
    tokens: f64,
    from: Instant,
}

impl Bucket {
    /// `bytes_per_second` à 0 : sans limite.
    pub(crate) fn new(bytes_per_second: u32, burst: u32) -> Bucket {
        let capacity = f64::from(burst.max(1));
        Bucket { rate: f64::from(bytes_per_second), capacity, tokens: capacity, from: Instant::now() }
    }

    pub(crate) fn unlimited(&self) -> bool {
        self.rate == 0.0
    }

    /// Prend `n` octets, et rend combien attendre avant de les envoyer : le temps que le seau se remplisse. Une dette (une trame plus grosse que la rafale, ou plusieurs qui
    /// puisent au même seau) se rembourse de la même façon.
    pub(crate) fn take(&mut self, n: usize) -> Duration {
        if self.unlimited() {
            return Duration::ZERO;
        }
        let now = Instant::now();
        let elapsed = now.saturating_duration_since(self.from).as_secs_f64();
        self.tokens = (self.tokens + elapsed * self.rate).min(self.capacity) - n as f64;
        self.from = now;
        if self.tokens < 0.0 { Duration::from_secs_f64(-self.tokens / self.rate) } else { Duration::ZERO }
    }

    pub(crate) async fn pay(&mut self, n: usize) {
        let wait = self.take(n);
        if !wait.is_zero() {
            tokio::time::sleep(wait).await;
        }
    }
}

/// Ce qu'une liaison a fait passer.
#[derive(Default)]
pub(crate) struct Counters {
    pub sent_messages: AtomicU64,
    pub received_messages: AtomicU64,
    pub sent_bytes: AtomicU64,
    pub received_bytes: AtomicU64,
    /// Le contenu : les objets passés (servis par le serveur, reçus par le joueur) et leurs octets, les
    /// demandes refusées, les manifestes passés, et le numéro du dernier contenu (remis, ou prêt chez le joueur).
    pub objects: AtomicU64,
    pub objects_bytes: AtomicU64,
    /// Les morceaux d'objets partis, finis ou pas : il en prend encore.
    pub chunks: AtomicU64,
    pub refuses_objects: AtomicU64,
    pub manifests: AtomicU64,
    pub content: AtomicU64,
}

impl Counters {
    pub(crate) fn sent(&self, bytes: usize) {
        self.sent_messages.fetch_add(1, Relaxed);
        self.sent_bytes.fetch_add(bytes as u64, Relaxed);
    }

    pub(crate) fn received(&self, bytes: usize) {
        self.received_messages.fetch_add(1, Relaxed);
        self.received_bytes.fetch_add(bytes as u64, Relaxed);
    }

    /// Un objet passé (servi, ou reçu et gardé).
    pub(crate) fn object(&self, bytes: u64) {
        self.objects.fetch_add(1, Relaxed);
        self.objects_bytes.fetch_add(bytes, Relaxed);
    }

    /// Un manifeste passé, de ce numéro.
    pub(crate) fn manifest(&self, number: u64) {
        self.manifests.fetch_add(1, Relaxed);
        self.content.fetch_max(number, Relaxed);
    }

    /// Remplit les mesures avec ces compteurs et les chiffres de QUIC.
    pub(crate) fn measures(&self, connection: &quinn::Connection, m: &mut crate::Measures) {
        m.sent_messages = self.sent_messages.load(Relaxed);
        m.received_messages = self.received_messages.load(Relaxed);
        m.sent_bytes = self.sent_bytes.load(Relaxed);
        m.received_bytes = self.received_bytes.load(Relaxed);
        m.objects = self.objects.load(Relaxed);
        m.objects_bytes = self.objects_bytes.load(Relaxed);
        m.refuses_objects = self.refuses_objects.load(Relaxed);
        m.manifests = self.manifests.load(Relaxed);
        m.content = self.content.load(Relaxed);
        let stats = connection.stats();
        m.rtt = stats.path.rtt;
        m.sent_udp = stats.udp_tx.bytes;
        m.received_udp = stats.udp_rx.bytes;
        m.sent_packets = stats.path.sent_packets;
        m.lost_packets = stats.path.lost_packets;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(n: usize) -> Arc<[u8]> {
        vec![0u8; n].into()
    }

    #[test]
    fn queue_is_bounded_in_messages_and_to_bytes() {
        let f = OutgoingQueue::new(3, 100);
        assert_eq!(f.push(frame(60)), Ok(()));
        assert_eq!(f.push(frame(50)), Err(QueueRefusal::Full));
        assert_eq!(f.push(frame(40)), Ok(()));
        assert_eq!(f.bytes(), 100);
        let f = OutgoingQueue::new(2, 1000);
        assert!(f.push(frame(1)).is_ok() && f.push(frame(1)).is_ok());
        assert_eq!(f.push(frame(1)), Err(QueueRefusal::Full));
        // Une file vide prend une trame plus grosse que sa borne (un gros événement permis).
        let f = OutgoingQueue::new(8, 10);
        assert_eq!(f.push(frame(500)), Ok(()));
        assert_eq!(f.push(frame(1)), Err(QueueRefusal::Full));
    }

    /// La longueur de la trame suivante (une marque : `None`).
    async fn next(f: &OutgoingQueue) -> Result<Option<usize>, End> {
        f.next().await.map(|s| match s {
            OutgoingItem::Frame(t) => Some(t.len()),
            OutgoingItem::Content(_) | OutgoingItem::Keys => None,
        })
    }

    /// Un grand serveur a des milliers de valeurs à dire à celui qui arrive : ce n'est pas un retard. Ensuite, la borne vaut comme avant.
    #[test]
    fn an_arrival_does_not_count_as_lateness() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let f = OutgoingQueue::new(3, 100).arriving_with(20_900);
        let put = |bytes: usize, moment: Moment| f.push_frame(Frame::Plain(frame(bytes)), moment);
        put(10, Moment::Begin).unwrap();
        for _ in 0..500 {
            put(40, Moment::Within).unwrap();
        }
        assert!(f.try_frames(&mut vec![frame(40); 20]), "un lot aussi");
        assert_eq!(put(91, Moment::Within), Err(QueueRefusal::Full), "elle a sa borne");
        // Le premier message ordinaire ferme l'arrivée ; la borne ne compte que ce qui la suit.
        assert_eq!((put(40, Moment::After), put(40, Moment::Within), put(40, Moment::Within)), (Ok(()), Ok(()), Err(QueueRefusal::Full)));
        rt.block_on(async {
            for _ in 0..521 {
                next(&f).await.unwrap();
            }
            assert_eq!((f.bytes(), put(40, Moment::After), put(20, Moment::After)), (80, Err(QueueRefusal::Full), Ok(())));
            assert_eq!(put(0, Moment::After), Err(QueueRefusal::Full), "trois messages au plus");
            for _ in 0..3 {
                next(&f).await.unwrap();
            }
        });
        assert_eq!((f.push(frame(500)), f.push(frame(1))), (Ok(()), Err(QueueRefusal::Full)));
    }

    #[test]
    fn grouped_frames_keep_order_and_do_not_consume_a_partial_batch() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let queue = OutgoingQueue::new(3, 100);
        queue.push_content(4).unwrap();
        let mut frames = vec![frame(60), frame(41)];
        assert!(!queue.try_frames(&mut frames));
        assert_eq!((queue.bytes(), frames.len()), (0, 2));
        frames[1] = frame(40);
        assert!(queue.try_frames(&mut frames));
        assert!(frames.is_empty());
        assert_eq!(queue.bytes(), 100);
        rt.block_on(async {
            assert_eq!(next(&queue).await.unwrap(), None);
            assert_eq!(next(&queue).await.unwrap(), Some(60));
            assert_eq!(next(&queue).await.unwrap(), Some(40));
        });
        assert_eq!(queue.bytes(), 0);
        let mut frames = vec![frame(1); 4];
        assert!(!queue.try_frames(&mut frames));
        assert_eq!(frames.len(), 4);
        queue.finish(End { closing: Closing::End, reason: String::new(), clear: false });
        frames.truncate(2);
        assert!(!queue.try_frames(&mut frames));
        assert_eq!((queue.bytes(), frames.len()), (0, 2));
    }

    #[test]
    fn end_emptied_or_abandoned() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let f = OutgoingQueue::new(8, 1000);
        f.push(frame(1)).unwrap();
        f.push(frame(2)).unwrap();
        assert!(f.finish(End { closing: Closing::Kick, reason: "x".into(), clear: true }));
        assert!(!f.finish(End { closing: Closing::End, reason: String::new(), clear: false }));
        assert_eq!(f.push(frame(1)), Err(QueueRefusal::Closed));
        rt.block_on(async {
            assert_eq!(next(&f).await.unwrap(), Some(1));
            assert_eq!(next(&f).await.unwrap(), Some(2));
            assert_eq!(next(&f).await.unwrap_err().closing, Closing::Kick);
        });
        let f = OutgoingQueue::new(8, 1000);
        f.push(frame(1)).unwrap();
        f.finish(End { closing: Closing::Slow, reason: String::new(), clear: false });
        assert_eq!(f.bytes(), 0);
        rt.block_on(async { assert_eq!(f.next().await.unwrap_err().closing, Closing::Slow) });
    }

    /// Une marque du contenu garde sa place entre les trames ; elle compte comme un message, sans octets.
    #[test]
    fn mark_guard_its_place() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let f = OutgoingQueue::new(3, 100);
        f.push(frame(10)).unwrap();
        f.push_content(7).unwrap();
        f.push(frame(20)).unwrap();
        assert_eq!(f.bytes(), 30);
        assert_eq!(f.push_content(8), Err(QueueRefusal::Full));
        rt.block_on(async {
            assert_eq!(next(&f).await.unwrap(), Some(10));
            assert!(matches!(f.next().await.unwrap(), OutgoingItem::Content(7)));
            assert_eq!(next(&f).await.unwrap(), Some(20));
        });
    }

    #[test]
    fn bucket_holds_its_rate() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        // 100 000 octets/s, rafale de 10 000 : 60 000 octets prennent environ 0,5 s.
        let mut s = Bucket::new(100_000, 10_000);
        let start = Instant::now();
        rt.block_on(async {
            for _ in 0..60 {
                s.pay(1000).await;
            }
        });
        let duration = start.elapsed().as_secs_f64();
        assert!((0.45..0.75).contains(&duration), "{duration}");
        assert!(Bucket::new(0, 1).unlimited());
        // Deux qui puisent au même seau : chacun attend aussi ce que l'autre a pris.
        let mut both = Bucket::new(1000, 1000);
        let waits = [both.take(1000), both.take(1000), both.take(1000)].map(|w| w.as_secs_f64().round() as u32);
        assert_eq!(waits, [0, 1, 2]);
    }
}
