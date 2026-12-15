//! La suite des messages fiables d'une session, dans chaque sens, au-dessus des connexions qui la portent : chaque côté
//! numérote ce qu'il envoie et le garde jusqu'à l'accusé (pleine, sa mémoire bornée fait attendre l'envoi), compte ce
//! qu'il reçoit ; à la reprise, l'autre renvoie la suite, une seule fois. Le jeton ([`Token`]) change à chaque reprise.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use tokio::sync::Notify;

use crate::broadcast::Frame;

/// Un accusé de réception part au plus tous les tant, quand quelque chose est arrivé : assez souvent pour que la
/// mémoire de l'autre côté reste petite, assez peu pour ne pas doubler le nombre de trames d'un échange.
pub(crate) const ACK_DELAY: Duration = Duration::from_millis(50);

/// Le jeton de reprise : 32 octets tirés au sort par le serveur, que le joueur seul garde (le serveur n'en garde que
/// l'empreinte). Effacé de la mémoire quand on le lâche ; il ne s'écrit jamais (ni `Debug`, ni journal).
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Token([u8; 32]);

impl Token {
    /// Un jeton neuf, tiré au sort par le système.
    pub(crate) fn draw() -> Result<Token, String> {
        use ring::rand::SecureRandom;
        let mut j = Token([0; 32]);
        ring::rand::SystemRandom::new().fill(&mut j.0).map_err(|_| "the system gave no random bytes".to_owned())?;
        Ok(j)
    }

    /// Le jeton de ces octets (32 ; ce qui manque est à zéro, ce qui dépasse est laissé).
    pub(crate) fn from_bytes(bytes: &[u8]) -> Token {
        let mut j = Token([0; 32]);
        let n = bytes.len().min(32);
        j.0[..n].copy_from_slice(&bytes[..n]);
        j
    }

    pub(crate) fn bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Son empreinte (SHA-256) : ce que le serveur garde pour le reconnaître.
    pub(crate) fn hash(&self) -> [u8; 32] {
        let mut e = [0u8; 32];
        e.copy_from_slice(ring::digest::digest(&ring::digest::SHA256, &self.0).as_ref());
        e
    }
}

impl Drop for Token {
    fn drop(&mut self) {
        for o in self.0.iter_mut() {
            // SAFETY: une référence exclusive vers un octet du jeton, valide et alignée.
            unsafe { std::ptr::write_volatile(o, 0) };
        }
        std::sync::atomic::compiler_fence(SeqCst);
    }
}

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Jeton(…)")
    }
}

/// La suite d'une session, vue d'un côté : ce qu'il a envoyé sans accusé, et ce qu'il a reçu.
pub(crate) struct Sequence {
    send: Mutex<Send>,
    /// De la place s'est libérée dans la mémoire (un accusé est arrivé) : l'écrivain peut reprendre.
    pub(crate) freed: Notify,
    /// Les trames de l'autre côté remises à la couche.
    received_count: AtomicU64,
    /// Une trame est arrivée depuis le dernier accusé envoyé : l'écrivain doit en envoyer un.
    to_ack: AtomicBool,
    pub(crate) ack_signal: Notify,
    #[cfg(test)]
    postpone_once: Mutex<Option<Arc<AtomicBool>>>,
    /// Le dernier compte accusé à l'autre côté.
    sent_ack: AtomicU64,
    messages_max: usize,
    max_bytes: usize,
}

struct Send {
    /// Le numéro de la dernière trame envoyée (la première est la 1).
    sent: u64,
    /// Le dernier compte accusé par l'autre côté : les trames jusque-là sont arrivées.
    acked: u64,
    /// Les trames envoyées après `acked`, dans l'ordre : la première est la `acked + 1`.
    memory: VecDeque<Frame>,
    /// Poids des originaux, indépendant du format négocié sur chaque connexion.
    bytes: usize,
}

impl Sequence {
    /// Une suite neuve, sa mémoire bornée à tant de trames et tant d'octets (une mémoire vide prend toujours une trame).
    pub(crate) fn new(messages_max: usize, max_bytes: usize) -> Sequence {
        Sequence {
            send: Mutex::new(Send { sent: 0, acked: 0, memory: VecDeque::new(), bytes: 0 }),
            freed: Notify::new(),
            received_count: AtomicU64::new(0),
            to_ack: AtomicBool::new(false),
            ack_signal: Notify::new(),
            #[cfg(test)]
            postpone_once: Mutex::new(None),
            sent_ack: AtomicU64::new(0),
            messages_max: messages_max.max(1),
            max_bytes,
        }
    }

    fn send(&self) -> MutexGuard<'_, Send> {
        self.send.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// La mémoire a-t-elle de la place pour une trame de plus ?
    pub(crate) fn has_room(&self) -> bool {
        let e = self.send();
        e.memory.is_empty() || (e.memory.len() < self.messages_max && e.bytes < self.max_bytes)
    }

    #[cfg(debug_assertions)]
    pub(crate) fn pending_bytes(&self) -> usize {
        self.send().bytes
    }

    #[cfg(debug_assertions)]
    pub(crate) fn first_pending(&self) -> Option<u64> {
        let e = self.send();
        (!e.memory.is_empty()).then(|| e.acked + 1)
    }

    /// Une trame part : elle est gardée jusqu'à son accusé. Rend son numéro.
    pub(crate) fn note(&self, frame: Arc<[u8]>) -> u64 {
        self.note_frame(Frame::Plain(frame))
    }

    /// Une diffusion garde aussi son encodage partagé. La dernière trame admise peut faire dépasser
    /// la limite (même seule). Dans ce cas seul son original reste en mémoire. Les encodages gardés
    /// coûtent ainsi au plus 3/4 de `max_bytes` supplémentaires, sans déplacer le seuil de blocage.
    pub(crate) fn note_frame(&self, frame: Frame) -> u64 {
        let mut e = self.send();
        e.sent += 1;
        e.bytes += frame.len();
        let frame = if e.bytes > self.max_bytes && matches!(&frame, Frame::Shared(_)) {
            Frame::Plain(frame.original().clone())
        } else {
            frame
        };
        e.memory.push_back(frame);
        e.sent
    }

    /// Prendre une copie déjà présente dans la mémoire de reprise, sans la déplacer ni l'acquitter.
    pub(crate) fn unacked(&self, number: u64) -> Option<Arc<[u8]>> {
        let e = self.send();
        let index = number.checked_sub(e.acked)?.checked_sub(1)?;
        Some(e.memory.get(usize::try_from(index).ok()?)?.original().clone())
    }

    /// L'autre côté a reçu `n` trames : celles-là quittent la mémoire. Un compte qui recule, ou qui dépasse ce qui a été
    /// envoyé, est une faute de protocole.
    pub(crate) fn ack(&self, n: u64) -> Result<(), String> {
        let mut e = self.send();
        if n < e.acked || n > e.sent {
            return Err(format!(
                "protocol error: {n} frames acknowledged, {} already acknowledged and {} sent",
                e.acked, e.sent
            ));
        }
        let mut freed = false;
        while e.acked < n {
            let Some(t) = e.memory.pop_front() else { break };
            e.bytes -= t.len();
            e.acked += 1;
            freed = true;
        }
        drop(e);
        if freed {
            self.freed.notify_one();
        }
        Ok(())
    }

    /// À la reprise : l'autre côté a reçu `n` trames ; rend celles qui suivent, dans l'ordre, à renvoyer avant tout le
    /// reste. Elles restent en mémoire jusqu'à leur accusé. Un compte hors de la mémoire est une faute de protocole.
    pub(crate) fn to_resend(&self, n: u64) -> Result<Vec<Frame>, String> {
        self.ack(n)?;
        Ok(self.send().memory.iter().cloned().collect())
    }

    /// Le compte `n` peut-il servir à une reprise (sans rien changer) ?
    pub(crate) fn can_resume(&self, n: u64) -> bool {
        let e = self.send();
        (e.acked..=e.sent).contains(&n)
    }

    /// Une trame de l'autre côté est arrivée et remise : elle est comptée, et un accusé partira.
    pub(crate) fn mark_received(&self) {
        self.received_count.fetch_add(1, SeqCst);
        if !self.to_ack.swap(true, SeqCst) {
            self.ack_signal.notify_one();
        }
    }

    /// Les trames de l'autre côté remises jusqu'ici.
    pub(crate) fn received_count(&self) -> u64 {
        self.received_count.load(SeqCst)
    }

    /// Le précédent écrivain a pu consommer le signal et perdre son minuteur à la
    /// coupure. L'accusé obligatoire de la nouvelle liaison couvre ce reçu et réarme
    /// le signal. Même si l'accusé se perd, l'essai suivant redonne le compte entier.
    pub(crate) fn initial_ack(&self) -> u64 {
        self.take_ack().0
    }

    fn take_ack(&self) -> (u64, bool) {
        // Réarmer avant la lecture pour qu'un reçu concurrent soit compris dans le
        // compte ou réveille l'écrivain (éventuellement les deux).
        self.to_ack.store(false, SeqCst);
        let n = self.received_count.load(SeqCst);
        (n, n > self.sent_ack.fetch_max(n, SeqCst))
    }

    /// Le compte à accuser maintenant, s'il a avancé depuis le dernier accusé.
    pub(crate) fn ack_to_send(&self) -> Option<u64> {
        let (n, advanced) = self.take_ack();
        advanced.then_some(n)
    }

    pub(crate) fn ack_delay(&self) -> Duration {
        #[cfg(test)]
        if let Some(armed) = self.postpone_once.lock().unwrap().take() {
            armed.store(true, SeqCst);
            return Duration::from_secs(60);
        }
        ACK_DELAY
    }

    /// Pour couper de façon reproductible entre le signal reçu et le départ de l'accusé.
    #[cfg(test)]
    pub(crate) fn postpone_next_ack(&self) -> Arc<AtomicBool> {
        let armed = Arc::new(AtomicBool::new(false));
        *self.postpone_once.lock().unwrap() = Some(armed.clone());
        armed
    }

    /// Les trames envoyées, et ce qui attend son accusé (trames, octets).
    #[cfg(test)]
    pub(crate) fn in_memory(&self) -> (u64, usize, usize) {
        let e = self.send();
        (e.sent, e.memory.len(), e.bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(n: u8, size: usize) -> Arc<[u8]> {
        vec![n; size].into()
    }

    #[test]
    fn memory_guard_is_not_ack_and_returns_sequence() {
        let s = Sequence::new(3, 100);
        assert!(s.has_room());
        for n in 1..=3u8 {
            assert_eq!(s.note(frame(n, 10)), u64::from(n));
        }
        assert!(!s.has_room(), "trois trames : la mémoire est pleine");
        s.ack(1).unwrap();
        assert!(s.has_room());
        assert_eq!(s.in_memory(), (3, 2, 20));
        // La reprise : l'autre a reçu 2 trames ; seule la 3 est à renvoyer, et elle reste gardée.
        assert!(s.can_resume(2) && !s.can_resume(0) && !s.can_resume(4));
        let r = s.to_resend(2).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].original()[0], 3);
        assert_eq!(s.in_memory(), (3, 1, 10));
        // Un compte qui recule, ou qui dépasse ce qui est parti : refusé.
        assert!(s.ack(1).is_err() && s.ack(4).is_err() && s.to_resend(9).is_err());
        s.ack(3).unwrap();
        assert_eq!(s.in_memory(), (3, 0, 0));
        // Une mémoire vide prend toujours une trame, même plus grosse que sa borne.
        s.note(frame(4, 500));
        assert!(!s.has_room());
    }

    #[test]
    fn initial_ack_rearms_a_consumed_signal_even_if_the_first_resume_is_lost() {
        let s = Sequence::new(1, 100);
        let consume_signal = || {
            let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
            std::pin::pin!(s.ack_signal.notified()).poll(&mut cx).is_ready()
        };
        s.mark_received();
        assert!(consume_signal());
        s.mark_received();
        assert!(!consume_signal(), "l'ancien écrivain a déjà armé son minuteur");
        assert_eq!(s.initial_ack(), 2);
        assert_eq!(s.initial_ack(), 2, "un nouvel essai renvoie le compte même sans progression");
        s.mark_received();
        assert!(consume_signal());
        assert_eq!(s.ack_to_send(), Some(3));
        assert_eq!(s.ack_to_send(), None, "aucun doublon ordinaire");
    }

    #[test]
    fn ack_part_when_some_chose_is_arrive() {
        let s = Sequence::new(8, 1000);
        assert_eq!(s.ack_to_send(), None);
        s.mark_received();
        s.mark_received();
        assert_eq!(s.received_count(), 2);
        assert_eq!(s.ack_to_send(), Some(2));
        assert_eq!(s.ack_to_send(), None, "rien de neuf");
        s.mark_received();
        assert_eq!(s.ack_to_send(), Some(3));
    }

    #[test]
    fn token_draws_at_sort_and_shows_not() {
        let (a, b) = (Token::draw().unwrap(), Token::draw().unwrap());
        assert_ne!(a, b);
        assert_ne!(a.bytes(), &[0; 32]);
        assert_eq!(a.hash(), Token::from_bytes(a.bytes()).hash());
        assert_ne!(a.hash(), b.hash());
        assert_eq!(format!("{a:?}"), "Jeton(…)");
    }
}
