//! Un anneau d'octets sans verrou entre deux processus, avec un seul écrivain et un seul lecteur. Une trame n'est
//! jamais coupée par la fin des données (bourrage). L'autre côté n'est pas cru : toute position ou longueur lue est
//! vérifiée et la charge copiée avant de servir ; sinon l'anneau est abîmé ([`Damaged`]) et la liaison s'arrête.

use std::sync::atomic::Ordering::{Acquire, Relaxed, Release, SeqCst};
use std::sync::atomic::{AtomicU32, AtomicU64};

/// La place du bloc de commande, avant les données.
pub const BLOCK: usize = 128;
/// L'en-tête d'une trame : sa longueur (u32), son genre (u8), trois octets à zéro.
pub const HEADER: usize = 8;
/// Le genre réservé au bourrage (la fin des données, sautée par le lecteur). Une trame ordinaire a un autre genre.
pub const PADDING: u8 = 0;
/// La plus petite capacité permise (et toute capacité est une puissance de deux).
pub const MIN_CAPACITY: usize = 4096;

const WRITTEN: usize = 0;
const READ: usize = 64;
const WAITS: usize = 72;

/// `n` arrondi au multiple de 8 au-dessus.
const fn rounded(n: u64) -> u64 {
    (n + 7) & !7
}

/// Une vue sur un anneau rangé dans une mémoire (partagée entre deux processus, ou du tas pour les essais).
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    base: *mut u8,
    capacity: usize,
}

// SAFETY: l'anneau ne touche sa mémoire que par des atomiques (le bloc) et par des copies dont l'ordre est réglé par
// ces atomiques (les données) ; celui qui le crée promet que la mémoire vit autant que lui (`Ring::on`).
unsafe impl Send for Ring {}
// SAFETY: la même raison ; chaque bout (écrivain, lecteur) n'est tenu que par un seul fil à la fois.
unsafe impl Sync for Ring {}

impl Ring {
    /// La place qu'un anneau de cette capacité prend : le bloc, puis les données.
    pub const fn size(capacity: usize) -> usize {
        BLOCK + capacity
    }

    /// Une vue sur l'anneau rangé à `base`.
    ///
    /// # Safety
    /// `base` est aligné sur 64 octets, lisible et inscriptible sur [`Ring::size`] octets, et le reste tant qu'une
    /// vue, un écrivain ou un lecteur de cet anneau sert. `capacity` est une puissance de deux d'au moins
    /// [`MIN_CAPACITY`].
    pub unsafe fn on(base: *mut u8, capacity: usize) -> Ring {
        debug_assert!(capacity.is_power_of_two() && capacity >= MIN_CAPACITY);
        debug_assert!((base as usize).is_multiple_of(64));
        Ring { base, capacity }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    fn counter(&self, offset: usize) -> &AtomicU64 {
        // SAFETY: le bloc est dans la mémoire promise par `on`, aligné sur 64 octets ; `offset` est un multiple de 8.
        unsafe { AtomicU64::from_ptr(self.base.add(offset).cast()) }
    }

    fn written(&self) -> &AtomicU64 {
        self.counter(WRITTEN)
    }

    fn read(&self) -> &AtomicU64 {
        self.counter(READ)
    }

    fn waits(&self) -> &AtomicU32 {
        // SAFETY: comme `counter`, un mot de 4 octets aligné sur 8.
        unsafe { AtomicU32::from_ptr(self.base.add(WAITS).cast()) }
    }

    fn data(&self) -> *mut u8 {
        // SAFETY: les données suivent le bloc, dans la mémoire promise par `on`.
        unsafe { self.base.add(BLOCK) }
    }

    /// Remet l'anneau à vide. Seulement par celui qui crée la mémoire, avant que l'autre côté ne l'ouvre.
    pub fn clear(&self) {
        self.written().store(0, SeqCst);
        self.read().store(0, SeqCst);
        self.waits().store(0, SeqCst);
    }

    /// Le lecteur dort, ou va dormir : celui qui vient d'écrire doit le réveiller. À regarder après l'écriture.
    pub fn asleep_reader(&self) -> bool {
        self.waits().load(SeqCst) != 0
    }

    /// La plus grande charge qu'une trame peut porter : même au pire endroit (juste avant la fin des données, avec
    /// un bourrage), elle tient dans un anneau vide.
    pub fn max_payload(&self) -> usize {
        self.capacity - 2 * HEADER
    }

    /// L'écrivain de cet anneau. Un seul à la fois.
    pub fn writer(self) -> Writer {
        let written = self.written().load(Acquire);
        let read = self.read().load(Acquire);
        Writer { ring: self, written, seen_read: read }
    }

    /// Le lecteur de cet anneau, qui refuse toute charge plus grande que `max_payload`. Un seul à la fois.
    pub fn reader(self, max_payload: usize) -> Reader {
        let read = self.read().load(Acquire);
        Reader { ring: self, read, written_seen: read, max_payload: max_payload.min(self.max_payload()) }
    }
}

/// Pourquoi une trame n'a pas été écrite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteRefusal {
    /// Pas la place maintenant (le lecteur est en retard) : rien n'est écrit, c'est à réessayer.
    Full,
    /// Plus grande que l'anneau ne pourra jamais la tenir.
    LargeTooMany,
    /// Le lecteur a écrit des positions impossibles : l'anneau est abîmé.
    Damaged,
}

/// L'anneau est abîmé : une position ou une trame lue dans la mémoire partagée est impossible. La liaison s'arrête.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Damaged(pub String);

impl std::fmt::Display for Damaged {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "damaged link ring: {}", self.0)
    }
}

/// Le côté qui écrit dans un anneau.
pub struct Writer {
    ring: Ring,
    /// La position d'écriture : la copie de ce côté (l'autre côté ne l'écrit jamais).
    written: u64,
    /// La dernière position de lecture vue, relue seulement quand la place semble manquer.
    seen_read: u64,
}

impl Writer {
    pub fn ring(&self) -> Ring {
        self.ring
    }

    /// Écrit une trame de ce genre, dont la charge est faite de ces morceaux mis bout à bout. Rien n'attend jamais :
    /// sans la place, rien n'est écrit et c'est [`WriteRefusal::Full`]. Aucun appel au système.
    pub fn write(&mut self, kind: u8, chunks: &[&[u8]]) -> Result<(), WriteRefusal> {
        if kind == PADDING {
            return Err(WriteRefusal::LargeTooMany);
        }
        let length: usize = chunks.iter().map(|m| m.len()).sum();
        if length > self.ring.max_payload() {
            return Err(WriteRefusal::LargeTooMany);
        }
        let c = self.ring.capacity as u64;
        let need = HEADER as u64 + rounded(length as u64);
        let here = self.written & (c - 1);
        let padding = if here + need > c { c - here } else { 0 };
        let total = padding + need;
        if self.written - self.seen_read + total > c {
            let read = self.ring.read().load(Acquire);
            if read > self.written || self.written - read > c || !read.is_multiple_of(8) {
                return Err(WriteRefusal::Damaged);
            }
            self.seen_read = read;
            if self.written - read + total > c {
                return Err(WriteRefusal::Full);
            }
        }
        // SAFETY: chaque écriture tombe dans les données (les positions sont prises modulo la capacité, et une trame
        // qui ne tient pas avant la fin est précédée d'un bourrage), dans une place que le lecteur a rendue.
        unsafe {
            if padding > 0 {
                self.header(here, (padding - HEADER as u64) as u32, PADDING);
            }
            let start = (self.written + padding) & (c - 1);
            self.header(start, length as u32, kind);
            let mut p = self.ring.data().add(start as usize + HEADER);
            for m in chunks {
                std::ptr::copy_nonoverlapping(m.as_ptr(), p, m.len());
                p = p.add(m.len());
            }
            // Les octets d'alignement : à zéro, pour ne rien laisser traîner d'une trame précédente.
            let rest = rounded(length as u64) as usize - length;
            std::ptr::write_bytes(p, 0, rest);
        }
        self.written += total;
        // SeqCst, comme `waits` levé puis la relecture de `before_sleep` : le lecteur voit cette trame, ou l'écrivain
        // voit `waits` et le réveille.
        self.ring.written().store(self.written, SeqCst);
        Ok(())
    }

    /// # Safety
    /// `here` est une position des données, multiple de 8, à 8 octets au moins de leur fin.
    unsafe fn header(&self, here: u64, length: u32, kind: u8) {
        let mut e = [0u8; HEADER];
        e[..4].copy_from_slice(&length.to_le_bytes());
        e[4] = kind;
        // SAFETY: la promesse de l'appelant.
        unsafe { std::ptr::copy_nonoverlapping(e.as_ptr(), self.ring.data().add(here as usize), HEADER) };
    }

    /// Les octets écrits que le lecteur n'a pas encore pris (relus dans l'anneau).
    pub fn pending(&mut self) -> u64 {
        let read = self.ring.read().load(Acquire);
        if read <= self.written {
            self.seen_read = read;
        }
        self.written.saturating_sub(read)
    }

    /// Le lecteur dort, ou va dormir : à réveiller.
    pub fn asleep_reader(&self) -> bool {
        self.ring.asleep_reader()
    }
}

/// Le côté qui lit un anneau.
pub struct Reader {
    ring: Ring,
    /// La position de lecture : la copie de ce côté.
    read: u64,
    /// La dernière position d'écriture vue.
    written_seen: u64,
    max_payload: usize,
}

impl Reader {
    pub fn ring(&self) -> Ring {
        self.ring
    }

    /// La trame suivante : son genre, sa charge copiée dans `payload` (vidée d'abord). `Ok(None)` : rien à lire. Une
    /// erreur : l'anneau est abîmé, et rien ne se lit plus. Aucun appel au système.
    pub fn read(&mut self, payload: &mut Vec<u8>) -> Result<Option<u8>, Damaged> {
        let c = self.ring.capacity as u64;
        loop {
            if self.written_seen == self.read {
                self.written_seen = self.ring.written().load(Acquire);
                if self.written_seen == self.read {
                    return Ok(None);
                }
            }
            if self.written_seen < self.read || self.written_seen - self.read > c || !self.written_seen.is_multiple_of(8) {
                return Err(Damaged(format!("write position {} with read position {}", self.written_seen, self.read)));
            }
            let available = self.written_seen - self.read;
            if available < HEADER as u64 {
                return Err(Damaged(format!("{available} bytes written, less than a frame header")));
            }
            let here = self.read & (c - 1);
            let mut e = [0u8; HEADER];
            // SAFETY: `here` est un multiple de 8 dans les données, donc à 8 octets au moins de leur fin.
            unsafe { std::ptr::copy_nonoverlapping(self.ring.data().add(here as usize), e.as_mut_ptr(), HEADER) };
            let length = u64::from(u32::from_le_bytes([e[0], e[1], e[2], e[3]]));
            let kind = e[4];
            if kind == PADDING {
                // Le bourrage va exactement jusqu'à la fin des données.
                if here + HEADER as u64 + length != c || available < c - here {
                    return Err(Damaged(format!("padding of {length} bytes at {here}")));
                }
                self.read += c - here;
                self.ring.read().store(self.read, Release);
                continue;
            }
            let total = HEADER as u64 + rounded(length);
            if length > self.max_payload as u64 || total > available || here + total > c {
                return Err(Damaged(format!("frame of {length} bytes (kind {kind}) at {here}, {available} bytes written")));
            }
            payload.clear();
            payload.reserve(length as usize);
            // SAFETY: la charge est dans les données (vérifié ci-dessus) ; la réserve de `payload` en tient `length`.
            unsafe {
                std::ptr::copy_nonoverlapping(
                    self.ring.data().add(here as usize + HEADER),
                    payload.as_mut_ptr(),
                    length as usize,
                );
                payload.set_len(length as usize);
            }
            self.read += total;
            // La place est rendue à l'écrivain une fois la charge copiée.
            self.ring.read().store(self.read, Release);
            return Ok(Some(kind));
        }
    }

    /// Rien d'écrit à lire, vu à l'instant.
    pub fn empty(&mut self) -> bool {
        self.written_seen = self.ring.written().load(Acquire);
        self.written_seen == self.read
    }

    /// Avant de dormir : lève `waits` puis regarde une dernière fois. Vrai : le lecteur peut dormir sur son événement
    /// (puis [`Reader::wakes`]) ; faux : une trame est là.
    pub fn before_sleep(&mut self) -> bool {
        self.ring.waits().store(1, SeqCst);
        self.written_seen = self.ring.written().load(SeqCst);
        if self.written_seen != self.read {
            self.ring.waits().store(0, Relaxed);
            return false;
        }
        true
    }

    /// Le lecteur est réveillé : l'écrivain n'a plus à le faire.
    pub fn wakes(&self) {
        self.ring.waits().store(0, Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une mémoire du tas alignée sur 64 octets, pour un anneau d'essai.
    pub(crate) struct Memory {
        _bytes: Vec<u64>,
        pub ring: Ring,
    }

    impl Memory {
        pub(crate) fn new(capacity: usize) -> Memory {
            let mut bytes = vec![0u64; (Ring::size(capacity) + 64) / 8];
            let p = bytes.as_mut_ptr().cast::<u8>();
            let offset = p.align_offset(64);
            // SAFETY: le vecteur tient la taille de l'anneau après l'alignement, et vit autant que la vue.
            let ring = unsafe { Ring::on(p.add(offset), capacity) };
            ring.clear();
            Memory { _bytes: bytes, ring }
        }
    }

    /// La charge de la trame `n` : sa longueur varie, et chaque octet dit d'où il vient.
    fn payload(n: u64, max: usize) -> Vec<u8> {
        let length = ((n * 7919) % max as u64) as usize;
        (0..length).map(|i| (n as usize + i * 31) as u8).collect()
    }

    #[test]
    fn frames_arrive_in_order_thread_at_other() {
        let m = Memory::new(1 << 16);
        let (mut e, mut l) = (m.ring.writer(), m.ring.reader(1 << 16));
        const N: u64 = 200_000;
        let writer = std::thread::spawn(move || {
            let mut n = 0u64;
            while n < N {
                let c = payload(n, 3000);
                match e.write(1 + (n % 200) as u8, &[&n.to_le_bytes(), &c]) {
                    Ok(()) => n += 1,
                    Err(WriteRefusal::Full) => std::thread::yield_now(),
                    Err(other) => panic!("{other:?}"),
                }
            }
        });
        let mut buffer = Vec::new();
        let mut expected = 0u64;
        while expected < N {
            match l.read(&mut buffer).unwrap() {
                None => std::thread::yield_now(),
                Some(kind) => {
                    assert_eq!(kind, 1 + (expected % 200) as u8);
                    assert_eq!(u64::from_le_bytes(buffer[..8].try_into().unwrap()), expected);
                    assert_eq!(&buffer[8..], &payload(expected, 3000)[..], "trame {expected}");
                    expected += 1;
                }
            }
        }
        writer.join().unwrap();
        assert!(l.empty());
    }

    #[test]
    fn ring_is_bounded() {
        let m = Memory::new(4096);
        let (mut e, mut l) = (m.ring.writer(), m.ring.reader(4096));
        // La plus grande trame tient dans l'anneau vide ; un octet de plus, jamais.
        assert_eq!(e.write(1, &[&vec![7u8; 4096 - 2 * HEADER + 1]]), Err(WriteRefusal::LargeTooMany));
        assert_eq!(e.write(PADDING, &[b"x"]), Err(WriteRefusal::LargeTooMany));
        e.write(1, &[&vec![7u8; 4096 - 2 * HEADER]]).unwrap();
        // Il reste 8 octets avant la fin : une trame d'un octet (16) n'y tient pas, ni au début après un bourrage.
        assert_eq!(e.write(2, &[b"x"]), Err(WriteRefusal::Full));
        let mut t = Vec::new();
        assert_eq!(l.read(&mut t), Ok(Some(1)));
        assert_eq!(t.len(), 4096 - 2 * HEADER);
        assert_eq!(l.read(&mut t), Ok(None));
        // Pleine en trames de 100 octets (112 octets chacune avec l'en-tête et l'alignement, et un bourrage)…
        let mut n = 0;
        while e.write(3, &[&[n as u8; 100]]).is_ok() {
            n += 1;
        }
        assert!((30..=40).contains(&n), "{n} trames");
        assert_eq!(e.write(3, &[&[0u8; 100]]), Err(WriteRefusal::Full));
        // … une lue rend sa place.
        assert_eq!(l.read(&mut t), Ok(Some(3)));
        assert_eq!(t, [0u8; 100]);
        e.write(3, &[&[0xAAu8; 100]]).unwrap();
        for i in 1..n {
            assert_eq!(l.read(&mut t), Ok(Some(3)));
            assert_eq!(t, [i as u8; 100]);
        }
        assert_eq!(l.read(&mut t), Ok(Some(3)));
        assert_eq!(t, [0xAAu8; 100]);
        assert_eq!(l.read(&mut t), Ok(None));
        assert_eq!(e.pending(), 0);
    }

    #[test]
    fn frame_holds_not_before_end_resumes_at_start() {
        let m = Memory::new(4096);
        let (mut e, mut l) = (m.ring.writer(), m.ring.reader(4096));
        let mut t = Vec::new();
        // On avance jusqu'à 40 octets de la fin.
        e.write(1, &[&vec![1u8; 4096 - 40 - HEADER]]).unwrap();
        assert_eq!(l.read(&mut t), Ok(Some(1)));
        // 100 octets n'y tiennent pas : un bourrage, puis la trame entière au début, jamais coupée.
        e.write(2, &[b"debut-", &[9u8; 94]]).unwrap();
        assert_eq!(e.pending(), 40 + HEADER as u64 + 104);
        assert_eq!(l.read(&mut t), Ok(Some(2)));
        assert_eq!(&t[..6], b"debut-");
        assert_eq!(t.len(), 100);
        assert!(t[6..].iter().all(|&o| o == 9));
        // Une trame qui finit pile à la fin, puis une autre au début.
        let m = Memory::new(4096);
        let (mut e, mut l) = (m.ring.writer(), m.ring.reader(4096));
        e.write(1, &[&vec![1u8; 4096 - 2 * HEADER - 56]]).unwrap();
        e.write(2, &[&[2u8; 56]]).unwrap();
        assert_eq!(e.pending(), 4096);
        assert_eq!(l.read(&mut t), Ok(Some(1)));
        assert_eq!(l.read(&mut t), Ok(Some(2)));
        e.write(3, &[&[3u8; 5]]).unwrap();
        assert_eq!(l.read(&mut t), Ok(Some(3)));
        assert_eq!(t, [3u8; 5]);
    }

    #[test]
    fn damaged_ring_is_refuse_without_nothing_read_outside_it() {
        let mut t = Vec::new();
        // Une longueur impossible.
        let m = Memory::new(4096);
        let (mut e, mut l) = (m.ring.writer(), m.ring.reader(4096));
        e.write(1, &[b"bonjour"]).unwrap();
        // SAFETY: la mémoire de l'essai ; on écrase la longueur de la première trame.
        unsafe { std::ptr::copy_nonoverlapping(u32::MAX.to_le_bytes().as_ptr(), m.ring.data(), 4) };
        assert!(l.read(&mut t).is_err());
        // Une position d'écriture qui dépasse la capacité.
        let m = Memory::new(4096);
        let mut l = m.ring.reader(4096);
        m.ring.written().store(1 << 20, SeqCst);
        assert!(l.read(&mut t).is_err());
        // Une position d'écriture qui n'est pas alignée.
        let m = Memory::new(4096);
        let mut l = m.ring.reader(4096);
        m.ring.written().store(12, SeqCst);
        assert!(l.read(&mut t).is_err());
        // Un bourrage qui ne va pas jusqu'à la fin.
        let m = Memory::new(4096);
        let (mut e, mut l) = (m.ring.writer(), m.ring.reader(4096));
        e.write(1, &[b"x"]).unwrap();
        // SAFETY: la mémoire de l'essai ; la première trame devient un faux bourrage.
        unsafe { *m.ring.data().add(4) = PADDING };
        assert!(l.read(&mut t).is_err());
        // Une trame plus grande que ce que le lecteur accepte.
        let m = Memory::new(4096);
        let (mut e, mut l) = (m.ring.writer(), m.ring.reader(16));
        e.write(1, &[&[0u8; 17]]).unwrap();
        assert!(l.read(&mut t).is_err());
        // Un lecteur qui écrit une position de lecture impossible : l'écrivain le voit quand la place manque.
        let m = Memory::new(4096);
        let mut e = m.ring.writer();
        m.ring.read().store(1 << 30, SeqCst);
        let mut refusal = None;
        for _ in 0..64 {
            if let Err(r) = e.write(1, &[&[0u8; 200]]) {
                refusal = Some(r);
                break;
            }
        }
        assert_eq!(refusal, Some(WriteRefusal::Damaged));
    }

    #[test]
    fn sleeping_reader_is_seen_by_writer() {
        let m = Memory::new(4096);
        let (mut e, mut l) = (m.ring.writer(), m.ring.reader(4096));
        assert!(!e.asleep_reader());
        assert!(l.before_sleep());
        assert!(e.asleep_reader());
        e.write(1, &[b"debout"]).unwrap();
        // L'écrivain voit qu'il faut réveiller ; le lecteur, réveillé, lit.
        assert!(e.asleep_reader());
        l.wakes();
        assert!(!e.asleep_reader());
        // Une trame arrivée avant le dernier regard : le lecteur ne dort pas.
        e.write(1, &[b"encore"]).unwrap();
        assert!(!l.before_sleep());
        assert!(!e.asleep_reader());
        let mut t = Vec::new();
        assert_eq!(l.read(&mut t), Ok(Some(1)));
        assert_eq!(t, b"debout");
        assert_eq!(l.read(&mut t), Ok(Some(1)));
        assert_eq!(t, b"encore");
    }
}
