//! La table « dernière valeur » de la liaison, après les deux anneaux : une pose n'attend jamais derrière un fichier ou
//! une rafale d'événements. Un seul écrivain par case, un verrou de séquence sans attente ; le lecteur copie la case
//! hors de la mémoire partagée, et des octets faux donnent une pose refusée, jamais une lecture hors de la table.

use std::sync::atomic::Ordering::{Acquire, Relaxed, Release};
use std::sync::atomic::{AtomicU32, AtomicU64, fence};

use macca_sync::{NetId, Pose};

/// Le jeu écrit, `macca-net` lit : 0 mon personnage, 1 mon véhicule, 2 et 3 réservées, puis la population que je
/// partage (POPULATION_SLOTS cases à partir de POPULATION_FIRST) et les entités de scripts que je simule (à partir de SCRIPT_FIRST).
pub const LOCAL_SLOTS: usize = SCRIPT_FIRST + macca_sync::SCRIPT_SLOTS;
pub const SCRIPT_FIRST: usize = POPULATION_FIRST + POPULATION_SLOTS;
pub const POPULATION_FIRST: usize = 4;
pub const POPULATION_SLOTS: usize = macca_sync::POPULATION_SLOTS;
pub const LOCAL_PED: usize = 0;
/// Mon véhicule, quand je le conduis.
pub const LOCAL_VEHICLE: usize = 1;
/// `macca-net` écrit, le jeu lit. Une case retirée ne resert qu'une fois rendue par le jeu (trame `RELEASE`).
pub const REMOTE_SLOTS: usize = 512;
/// Les dernières poses gardées par case.
pub const POSES_PER_SLOT: usize = 4;
/// Octets d'une place : une pose en prend 48 ou 64, le reste à zéro.
pub const POSE_STRIDE: usize = 64;
/// L'en-tête d'une case, en octets.
pub const SLOT_HEADER: usize = 32;
/// Les octets utiles d'une case.
pub const SLOT: usize = SLOT_HEADER + POSES_PER_SLOT * POSE_STRIDE;
/// Le pas d'une case à la suivante, en octets : chaque case et chaque place ont leur ligne de cache.
pub const STRIDE: usize = 320;
/// La table entière, en octets.
pub const SIZE: usize = (LOCAL_SLOTS + REMOTE_SLOTS) * STRIDE;

/// Le verrou de séquence : impaire pendant une écriture.
const O_SEQUENCE: usize = 0;
/// 0 : libre ; 1 : une entité.
const O_OCCUPIED: usize = 4;
const O_INDEX: usize = 8;
const O_GENERATION: usize = 12;
/// Poses écrites depuis l'occupation ; la plus récente est à la place (poses − 1) mod 4.
const O_POSES: usize = 16;
/// Les poses commencent à la ligne de cache qui suit l'en-tête.
const SLOTS_O: usize = 64;
const HEADER_WORDS: usize = SLOT_HEADER / 4;
const POSE_WORDS: usize = POSE_STRIDE / 8;
/// Lectures d'une case au plus avant de renoncer : une écriture en cours dure quelques dizaines de nanosecondes.
const TRIES: usize = 64;

const _: () = assert!(SLOT <= STRIDE && STRIDE.is_multiple_of(64) && SLOTS_O + POSES_PER_SLOT * POSE_STRIDE <= STRIDE);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableError {
    OutOfRange,
    /// En écriture à chaque lecture (écrivain peut-être mort au milieu) : à relire à l'image suivante.
    BeingWritten,
    /// Un autre fil écrit déjà cette case : rien n'est écrit.
    Occupied,
}

impl std::fmt::Display for TableError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TableError::OutOfRange => write!(f, "not a slot of the pose table"),
            TableError::BeingWritten => write!(f, "the slot is being written"),
            TableError::Occupied => write!(f, "another thread is writing this slot"),
        }
    }
}

/// Une copie cohérente d'une case, hors de la mémoire partagée.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub occupied: bool,
    /// [`NetId::NONE`] : libre.
    pub netid: NetId,
    /// Les poses écrites depuis l'occupation de la case.
    pub count: u32,
    /// La plus récente d'abord ; `None` : pas encore de pose à cette place, ou des octets illisibles.
    pub poses: [Option<Pose>; POSES_PER_SLOT],
}

impl Slot {
    pub fn latest(&self) -> Option<&Pose> {
        self.poses[0].as_ref()
    }
}

/// Une vue sur une table en mémoire partagée entre le jeu et `macca-net`, ou dans le tas pour les essais.
#[derive(Clone, Copy, Debug)]
pub struct PoseTable {
    base: *mut u8,
}

// SAFETY: la table ne touche sa mémoire que par des atomiques ; celui qui la crée promet que la mémoire vit autant que
// lui (`PoseTable::at`).
unsafe impl Send for PoseTable {}
// SAFETY: la même raison ; chaque case n'a qu'un écrivain (promis par ses utilisateurs), les lecteurs ne font que lire.
unsafe impl Sync for PoseTable {}

impl PoseTable {
    /// # Safety
    /// `base` est aligné sur 64 octets, lisible et inscriptible sur [`SIZE`] octets, mis à zéro avant le premier
    /// usage, et le reste tant qu'une vue de cette table sert.
    pub unsafe fn at(base: *mut u8) -> PoseTable {
        debug_assert!((base as usize).is_multiple_of(64));
        PoseTable { base }
    }

    /// Le numéro dans la table de la case locale `slot`, population comprise.
    pub fn local(slot: usize) -> Result<usize, TableError> {
        if slot < LOCAL_SLOTS { Ok(slot) } else { Err(TableError::OutOfRange) }
    }

    /// Le numéro dans la table de la case distante `slot` (0 à 511, celle du message `Create`).
    pub fn remote(slot: u16) -> Result<usize, TableError> {
        let slot = usize::from(slot);
        if slot < REMOTE_SLOTS { Ok(LOCAL_SLOTS + slot) } else { Err(TableError::OutOfRange) }
    }

    fn word(&self, index: usize, offset: usize) -> &AtomicU32 {
        debug_assert!(index < LOCAL_SLOTS + REMOTE_SLOTS && offset < SLOT_HEADER);
        // SAFETY: un mot de l'en-tête d'une case de la table (index vérifié par les appelants), aligné sur 4, dans la
        // mémoire promise par `at`.
        unsafe { AtomicU32::from_ptr(self.base.add(index * STRIDE + offset).cast()) }
    }

    fn pose_word(&self, index: usize, place: usize, k: usize) -> &AtomicU64 {
        debug_assert!(place < POSES_PER_SLOT && k < POSE_WORDS);
        // SAFETY: un mot de 8 octets d'une place d'une case de la table, aligné sur 8, dans la mémoire promise par `at`.
        unsafe { AtomicU64::from_ptr(self.base.add(index * STRIDE + SLOTS_O + place * POSE_STRIDE + k * 8).cast()) }
    }

    fn check(index: usize) -> Result<(), TableError> {
        if index < LOCAL_SLOTS + REMOTE_SLOTS { Ok(()) } else { Err(TableError::OutOfRange) }
    }

    /// Toute la copie, même la décision de sauter une case libre, est protégée par la même paire de lectures.
    fn snapshot<T>(&self, index: usize, mut copy: impl FnMut() -> T) -> Result<T, TableError> {
        PoseTable::check(index)?;
        let sequence = self.word(index, O_SEQUENCE);
        for _ in 0..TRIES {
            // Acquire, avec la séquence paire écrite en Release : la copie voit toute l'écriture précédente.
            let before = sequence.load(Acquire);
            if before & 1 == 0 {
                let result = copy();
                // Avec le fence(Release) de `write` : si une copie a vu une écriture en cours, la relecture voit sa
                // séquence impaire, donc changée.
                fence(Acquire);
                if sequence.load(Relaxed) == before {
                    return Ok(result);
                }
            }
            std::hint::spin_loop();
        }
        Err(TableError::BeingWritten)
    }

    fn copy_pose(&self, index: usize, place: usize, words: &mut [u64; POSE_WORDS]) {
        for (k, m) in words.iter_mut().enumerate() {
            *m = self.pose_word(index, place, k).load(Relaxed);
        }
    }

    /// N'attend jamais : [`TableError::BeingWritten`] après quelques lectures tombées sur une écriture.
    pub fn read(&self, index: usize) -> Result<Slot, TableError> {
        let mut header = [0u32; HEADER_WORDS];
        let mut slots = [[0u64; POSE_WORDS]; POSES_PER_SLOT];
        self.snapshot(index, || {
            for (i, m) in header.iter_mut().enumerate() {
                *m = self.word(index, i * 4).load(Relaxed);
            }
            for (p, place) in slots.iter_mut().enumerate() {
                self.copy_pose(index, p, place);
            }
        })?;
        Ok(Slot::since(&header, &slots))
    }

    /// Dernière pose d'une case occupée, sans copier son historique. Une dernière pose illisible
    /// donne `None` même si les précédentes sont valides. Même nombre d'essais que [`Self::read`].
    pub fn read_latest(&self, index: usize) -> Result<Option<Pose>, TableError> {
        let mut words = [0u64; POSE_WORDS];
        let netid = self.snapshot(index, || {
            if self.word(index, O_OCCUPIED).load(Relaxed) == 0 {
                return None;
            }
            let count = self.word(index, O_POSES).load(Relaxed);
            if count == 0 {
                return None;
            }
            let id = NetId {
                index: self.word(index, O_INDEX).load(Relaxed),
                generation: self.word(index, O_GENERATION).load(Relaxed),
            };
            self.copy_pose(index, (count as usize - 1) % POSES_PER_SLOT, &mut words);
            Some(id)
        })?;
        Ok(netid.and_then(|id| Slot::decode_pose(id, &words)))
    }

    /// `f` écrit entre les deux pas du verrou de séquence. Par le seul écrivain de la case.
    fn write(&self, index: usize, f: impl FnOnce(&PoseTable)) -> Result<(), TableError> {
        PoseTable::check(index)?;
        let sequence = self.word(index, O_SEQUENCE);
        // Une séquence restée impaire (écrivain mort au milieu) le reste ; la fin la rend paire.
        let odd = sequence.load(Relaxed) | 1;
        sequence.store(odd, Relaxed);
        // Release avant les écritures : un lecteur qui en copie une voit aussi la séquence impaire (son fence Acquire).
        fence(Release);
        f(self);
        // Release : la case entière avant la séquence paire.
        sequence.store(odd.wrapping_add(1), Release);
        Ok(())
    }

    /// Sans pose. Par le seul écrivain de la case.
    pub fn occupy(&self, index: usize, netid: NetId) -> Result<(), TableError> {
        self.write(index, |t| t.header(index, true, netid, 0))
    }

    /// Par le seul écrivain de la case.
    pub fn free(&self, index: usize) -> Result<(), TableError> {
        self.write(index, |t| t.header(index, false, NetId::NONE, 0))
    }

    /// La case garde son entité mais perd toutes ses poses.
    pub fn forget(&self, index: usize) -> Result<(), TableError> {
        self.write(index, |t| t.word(index, O_POSES).store(0, Relaxed))
    }

    /// À la reprise, garder seulement la dernière pose, horodatage et séquence inchangés.
    /// Une seule écriture protégée : la case ne paraît jamais vide entre deux lectures.
    pub fn keep_latest(&self, index: usize) -> Result<(), TableError> {
        self.write(index, |t| {
            let count = t.word(index, O_POSES).load(Relaxed);
            if count <= 1 {
                return;
            }
            let place = (count as usize - 1) % POSES_PER_SLOT;
            if place != 0 {
                for k in 0..POSE_WORDS {
                    let word = t.pose_word(index, place, k).load(Relaxed);
                    t.pose_word(index, 0, k).store(word, Relaxed);
                }
            }
            t.word(index, O_POSES).store(1, Relaxed);
        })
    }

    /// Remplace la plus vieille des quatre poses. Une pose d'une autre entité, ou une case libre, occupe d'abord la
    /// case pour elle, sans les poses d'avant. Par le seul écrivain de la case.
    pub fn put(&self, index: usize, pose: &Pose) -> Result<(), TableError> {
        let bytes: [u8; POSE_STRIDE] = pose.padded();
        let netid = pose.header().netid;
        self.write(index, |t| {
            let same = t.word(index, O_OCCUPIED).load(Relaxed) != 0
                && t.word(index, O_INDEX).load(Relaxed) == netid.index
                && t.word(index, O_GENERATION).load(Relaxed) == netid.generation;
            let count = if same { t.word(index, O_POSES).load(Relaxed) } else { 0 };
            if !same {
                t.header(index, true, netid, 0);
            }
            let place = count as usize % POSES_PER_SLOT;
            for (k, word) in bytes.chunks_exact(8).enumerate() {
                let mut m = [0u8; 8];
                m.copy_from_slice(word);
                t.pose_word(index, place, k).store(u64::from_le_bytes(m), Relaxed);
            }
            t.word(index, O_POSES).store(count.wrapping_add(1), Relaxed);
        })
    }

    fn header(&self, index: usize, occupied: bool, netid: NetId, count: u32) {
        self.word(index, O_OCCUPIED).store(u32::from(occupied), Relaxed);
        self.word(index, O_INDEX).store(netid.index, Relaxed);
        self.word(index, O_GENERATION).store(netid.generation, Relaxed);
        self.word(index, O_POSES).store(count, Relaxed);
    }
}

impl Slot {
    fn decode_pose(netid: NetId, words: &[u64; POSE_WORDS]) -> Option<Pose> {
        let mut bytes = [0u8; POSE_STRIDE];
        for (i, word) in words.iter().enumerate() {
            bytes[i * 8..i * 8 + 8].copy_from_slice(&word.to_le_bytes());
        }
        // Une pose d'une autre entité que la case vient d'octets faux : écartée.
        Pose::read(&bytes).ok().map(|(p, _)| p).filter(|p| p.header().netid == netid)
    }

    fn since(header: &[u32; HEADER_WORDS], slots: &[[u64; POSE_WORDS]; POSES_PER_SLOT]) -> Slot {
        let occupied = header[O_OCCUPIED / 4] != 0;
        let netid = NetId { index: header[O_INDEX / 4], generation: header[O_GENERATION / 4] };
        let count = header[O_POSES / 4];
        let mut poses = [None; POSES_PER_SLOT];
        let valid = (count as usize).min(POSES_PER_SLOT);
        for (k, pose) in poses.iter_mut().enumerate().take(valid) {
            let place = (count as usize + POSES_PER_SLOT - 1 - k) % POSES_PER_SLOT;
            *pose = Self::decode_pose(netid, &slots[place]);
        }
        Slot { occupied, netid: if occupied { netid } else { NetId::NONE }, count, poses }
    }
}

/// Pour les essais de la liaison et de `macca-net`.
pub struct HeapTable {
    memory: *mut u8,
}

// SAFETY: la mémoire est à elle seule, et ne se touche que par la table (des atomiques).
unsafe impl Send for HeapTable {}
// SAFETY: la même raison.
unsafe impl Sync for HeapTable {}

impl Default for HeapTable {
    fn default() -> HeapTable {
        HeapTable::new()
    }
}

impl HeapTable {
    fn layout() -> std::alloc::Layout {
        // SIZE n'est pas nulle et 64 est une puissance de deux.
        std::alloc::Layout::from_size_align(SIZE, 64).unwrap_or_else(|_| unreachable!())
    }

    pub fn new() -> HeapTable {
        // SAFETY: une disposition de taille non nulle.
        let memory = unsafe { std::alloc::alloc_zeroed(HeapTable::layout()) };
        if memory.is_null() {
            std::alloc::handle_alloc_error(HeapTable::layout());
        }
        HeapTable { memory }
    }

    /// Valable tant que `self` vit.
    pub fn table(&self) -> PoseTable {
        // SAFETY: SIZE octets alignés sur 64, mis à zéro, qui vivent autant que `self`.
        unsafe { PoseTable::at(self.memory) }
    }
}

impl Drop for HeapTable {
    fn drop(&mut self) {
        // SAFETY: la mémoire vient de `alloc_zeroed` avec cette disposition.
        unsafe { std::alloc::dealloc(self.memory, HeapTable::layout()) };
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU64 as Counter};
    use std::time::{Duration, Instant};

    use macca_sync::{Gait, Header, PedPose, VehiclePose};

    use super::*;

    fn ped(netid: NetId, sequence: u32) -> Pose {
        Pose::Ped(PedPose {
            header: Header { netid, epoch: 1, sequence, tick: sequence, offset_us: 0 },
            flags: 0,
            gait: Gait::Walk,
            heading: sequence as u16,
            position: [sequence as f32, -(sequence as f32), 2.0],
            velocity: [sequence as i16, 0, 0],
        })
    }

    fn vehicle(netid: NetId, sequence: u32) -> Pose {
        Pose::Vehicle(VehiclePose {
            header: Header { netid, epoch: 2, sequence, tick: sequence, offset_us: 100 },
            flags: 1,
            position: [sequence as f32; 3],
            rotation: [1, 2, 3],
            velocity: [4, 5, 6],
            angular_velocity: [7, 8, 9],
            steering: -3,
            throttle: 200,
            brake: 0,
        })
    }

    fn sequence(p: &Option<Pose>) -> Option<u32> {
        p.as_ref().map(|p| p.header().sequence)
    }

    #[test]
    fn a_slot_is_the_network_pose_with_zero_padding() {
        let id = NetId { index: 17, generation: 42 };
        for sequence in [0, 1, 256, 65_535, u32::MAX] {
            for pose in [ped(id, sequence), vehicle(id, sequence)] {
                let mut wire = Vec::new();
                pose.write(&mut wire);
                assert_eq!(wire.len(), pose.size());
                wire.resize(POSE_STRIDE, 0);
                assert_eq!(pose.padded().as_slice(), wire);
            }
        }
    }

    #[test]
    #[ignore = "mesure du coût de l'encodage des cases, à lancer en release"]
    fn slot_encoding_cost() {
        use std::hint::black_box;
        let id = NetId { index: 17, generation: 42 };
        let poses = [ped(id, 7), vehicle(id, 91)];
        const N: usize = 500_000;
        for round in 0..6 {
            for heap in [round % 2 == 0, round % 2 != 0] {
                let start = Instant::now();
                for i in 0..N {
                    let pose = black_box(&poses[i % 2]);
                    if heap {
                        let mut bytes = Vec::with_capacity(POSE_STRIDE);
                        pose.write(&mut bytes);
                        bytes.resize(POSE_STRIDE, 0);
                        black_box(bytes.as_slice());
                    } else {
                        black_box(pose.padded().as_slice());
                    }
                }
                eprintln!("encodage tour {round}, tas {heap}, {:.2} ns/pose", start.elapsed().as_nanos() as f64 / N as f64);
            }
        }
    }

    #[test]
    fn read_latest_matches_the_occupied_slot_without_falling_back() {
        let heap = HeapTable::new();
        let t = heap.table();
        let c = PoseTable::local(LOCAL_VEHICLE).unwrap();
        let a = NetId { index: 19, generation: 1 };
        let b = NetId { generation: 2, ..a };
        let check = |expected| {
            let slot = t.read(c).unwrap();
            assert_eq!(slot.latest().copied().filter(|_| slot.occupied), expected);
            assert_eq!(t.read_latest(c).unwrap(), expected);
        };
        check(None);
        t.occupy(c, a).unwrap();
        check(None);
        for s in 1..=11 {
            t.put(c, &vehicle(a, s)).unwrap();
            check(Some(vehicle(a, s)));
        }
        // La troisième place contient la plus récente. Les autres restent valides.
        t.pose_word(c, 2, 0).store(0, Relaxed);
        assert!(t.read(c).unwrap().poses[1].is_some());
        check(None);
        t.put(c, &vehicle(a, 12)).unwrap();
        t.word(c, O_GENERATION).store(b.generation, Relaxed);
        check(None);
        t.occupy(c, b).unwrap();
        t.put(c, &ped(b, 1)).unwrap();
        t.put(c, &ped(b, 2)).unwrap();
        t.keep_latest(c).unwrap();
        check(Some(ped(b, 2)));
        t.forget(c).unwrap();
        check(None);
        t.put(c, &ped(b, 3)).unwrap();
        t.word(c, O_OCCUPIED).store(0, Relaxed);
        check(None);
        t.free(c).unwrap();
        check(None);
        assert_eq!(t.read_latest(LOCAL_SLOTS + REMOTE_SLOTS), Err(TableError::OutOfRange));
    }

    /// Coût de la lecture des 100 cases locales d'un battement, sans encodage ni écriture concurrente.
    #[test]
    #[ignore = "comparaison des lectures de la grille locale à lancer en release"]
    fn latest_local_scan_cost() {
        fn scan(read: impl Fn(usize) -> Option<Pose>) -> f64 {
            const N: usize = 5_000;
            let start = Instant::now();
            for _ in 0..N {
                for i in 0..LOCAL_SLOTS {
                    let _ = std::hint::black_box(read(i));
                }
            }
            start.elapsed().as_secs_f64() * 1e6 / N as f64
        }

        let heap = HeapTable::new();
        let t = heap.table();
        let history = |i| {
            let slot = t.read(i).unwrap();
            slot.latest().copied().filter(|_| slot.occupied)
        };
        let latest = |i| t.read_latest(i).unwrap();
        for full in [false, true] {
            for i in 0..LOCAL_SLOTS {
                if full {
                    let id = NetId { index: i as u32 + 1, generation: 1 };
                    for n in 1..=POSES_PER_SLOT as u32 {
                        let pose = if i % 2 == 0 { ped(id, n) } else { vehicle(id, n) };
                        t.put(i, &pose).unwrap();
                    }
                }
                assert_eq!(history(i), latest(i));
            }
            for round in 0..6 {
                let (before, after) = if round % 2 == 0 {
                    (scan(history), scan(latest))
                } else {
                    let after = scan(latest);
                    (scan(history), after)
                };
                eprintln!("pleine {full}, tour {round}, historique {before:.3} µs, dernière {after:.3} µs pour {LOCAL_SLOTS} cases");
            }
        }
    }

    #[test]
    fn keep_latest_preserves_every_ring_position_without_replaying_history() {
        let heap = HeapTable::new();
        let t = heap.table();
        let c = PoseTable::remote(7).unwrap();
        let id = NetId { index: 3, generation: 1 };
        t.keep_latest(c).unwrap();
        assert!(!t.read(c).unwrap().occupied);
        for n in 0..=2 * POSES_PER_SLOT as u32 {
            t.occupy(c, id).unwrap();
            for sequence in 1..=n {
                t.put(c, &vehicle(id, sequence)).unwrap();
            }
            let latest = t.read(c).unwrap().poses[0];
            t.keep_latest(c).unwrap();
            t.keep_latest(c).unwrap();
            let got = t.read(c).unwrap();
            assert!(got.occupied && got.netid == id);
            assert_eq!(got.poses, [latest, None, None, None]);
            t.put(c, &vehicle(id, n + 1)).unwrap();
            assert_eq!(t.read(c).unwrap().poses, [Some(vehicle(id, n + 1)), latest, None, None]);
        }
    }

    #[test]
    fn slot_lifecycle() {
        let heap = HeapTable::new();
        let t = heap.table();
        let c = PoseTable::remote(7).unwrap();
        let empty = t.read(c).unwrap();
        assert!(!empty.occupied && empty.netid.is_none() && empty.latest().is_none());
        let a = NetId { index: 3, generation: 1 };
        t.occupy(c, a).unwrap();
        let got = t.read(c).unwrap();
        assert!(got.occupied && got.netid == a && got.count == 0 && got.latest().is_none());
        for s in 1..=6 {
            t.put(c, &ped(a, s)).unwrap();
        }
        let got = t.read(c).unwrap();
        assert_eq!(got.count, 6);
        assert_eq!(got.poses.map(|p| sequence(&p)), [Some(6), Some(5), Some(4), Some(3)]);
        assert_eq!(got.latest(), Some(&ped(a, 6)), "la pose relue est celle écrite");
        // Les cases voisines ne bougent pas.
        let v = NetId { index: 9, generation: 4 };
        t.put(PoseTable::remote(8).unwrap(), &vehicle(v, 1)).unwrap();
        assert_eq!(t.read(PoseTable::remote(8).unwrap()).unwrap().latest(), Some(&vehicle(v, 1)));
        assert_eq!(t.read(c).unwrap().count, 6);
        // Une pose d'une autre entité occupe la case pour elle, sans les poses d'avant.
        let b = NetId { index: 3, generation: 2 };
        t.put(c, &ped(b, 1)).unwrap();
        let got = t.read(c).unwrap();
        assert_eq!((got.netid, got.count, sequence(&got.poses[0]), sequence(&got.poses[1])), (b, 1, Some(1), None));
        t.forget(c).unwrap();
        let got = t.read(c).unwrap();
        assert!(got.occupied && got.netid == b && got.latest().is_none());
        t.free(c).unwrap();
        assert!(!t.read(c).unwrap().occupied);
        // Les locales et les distantes ne se mêlent pas ; hors de la table : refusé.
        assert_eq!(PoseTable::local(LOCAL_VEHICLE), Ok(1));
        assert_eq!(PoseTable::remote(0), Ok(LOCAL_SLOTS));
        assert_eq!(PoseTable::local(LOCAL_SLOTS), Err(TableError::OutOfRange));
        assert_eq!(PoseTable::remote(REMOTE_SLOTS as u16), Err(TableError::OutOfRange));
        assert_eq!(t.read(LOCAL_SLOTS + REMOTE_SLOTS).unwrap_err(), TableError::OutOfRange);
    }

    /// Le lecteur renonce sans attendre ; l'écriture suivante remet la case en état.
    #[test]
    fn writer_dead_midway() {
        let heap = HeapTable::new();
        let t = heap.table();
        let c = PoseTable::local(LOCAL_PED).unwrap();
        t.word(c, O_SEQUENCE).store(41, Relaxed);
        let start = Instant::now();
        assert_eq!(t.read(c), Err(TableError::BeingWritten));
        assert_eq!(t.read_latest(c), Err(TableError::BeingWritten));
        assert!(start.elapsed() < Duration::from_millis(5), "la lecture n'attend pas");
        let a = NetId { index: 1, generation: 1 };
        t.put(c, &ped(a, 1)).unwrap();
        assert_eq!(t.word(c, O_SEQUENCE).load(Relaxed), 42);
        assert_eq!(sequence(&t.read(c).unwrap().poses[0]), Some(1));
        assert_eq!(t.read_latest(c), Ok(Some(ped(a, 1))));
    }

    #[test]
    fn bad_bytes_make_no_pose() {
        let heap = HeapTable::new();
        let t = heap.table();
        let c = PoseTable::remote(511).unwrap();
        let a = NetId { index: 5, generation: 5 };
        t.put(c, &ped(a, 1)).unwrap();
        let mut x = 0x9e37_79b9_7f4a_7c15u64;
        for _ in 0..2_000 {
            for k in 0..POSE_WORDS {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                t.pose_word(c, 0, k).store(x, Relaxed);
            }
            t.word(c, O_POSES).store(x as u32, Relaxed);
            let got = t.read(c).unwrap();
            assert!(got.poses.iter().flatten().all(|p| p.header().netid == a));
            assert_eq!(t.read_latest(c).unwrap(), got.latest().copied());
        }
    }

    /// Écrivain et lecteur sur deux fils : chaque pose lue est entière, les numéros ne reculent jamais.
    #[test]
    fn never_a_torn_read() {
        let heap = Arc::new(HeapTable::new());
        let c = PoseTable::remote(3).unwrap();
        let a = NetId { index: 77, generation: 3 };
        let end = Arc::new(AtomicBool::new(false));
        let written = Arc::new(Counter::new(0));
        let writer = {
            let (heap, end, written) = (heap.clone(), end.clone(), written.clone());
            std::thread::spawn(move || {
                let t = heap.table();
                let mut s = 1u32;
                while !end.load(Relaxed) {
                    let pose = if s.is_multiple_of(3) { vehicle(a, s) } else { ped(a, s) };
                    t.put(c, &pose).unwrap();
                    written.store(u64::from(s), Relaxed);
                    s += 1;
                }
            })
        };
        let t = heap.table();
        let start = Instant::now();
        let (mut reads, mut refused, mut latest) = (0u64, 0u64, 0u32);
        while start.elapsed() < Duration::from_millis(1500) {
            match t.read(c) {
                Ok(slot) => {
                    reads += 1;
                    let Some(p) = slot.latest() else { continue };
                    let s = p.header().sequence;
                    let expected = if s.is_multiple_of(3) { vehicle(a, s) } else { ped(a, s) };
                    assert_eq!(*p, expected, "une pose déchirée");
                    assert!(s >= latest, "le numéro a reculé : {s} après {latest}");
                    latest = s;
                    // Les poses d'avant sont les numéros d'avant, dans l'ordre.
                    for (k, before) in slot.poses.iter().enumerate().skip(1) {
                        if let Some(before) = before {
                            assert_eq!(before.header().sequence + k as u32, s, "l'historique déchiré");
                        }
                    }
                    match t.read_latest(c) {
                        Ok(Some(p)) => {
                            let s = p.header().sequence;
                            assert!(s >= latest, "la lecture seule a reculé de {latest} à {s}");
                            assert_eq!(p, if s.is_multiple_of(3) { vehicle(a, s) } else { ped(a, s) });
                            latest = s;
                        }
                        Err(TableError::BeingWritten) => refused += 1,
                        other => panic!("la case ne se libère jamais pendant ce test, obtenu {other:?}"),
                    }
                }
                Err(TableError::BeingWritten) => refused += 1,
                Err(e) => panic!("{e}"),
            }
        }
        end.store(true, Relaxed);
        writer.join().unwrap();
        let written = written.load(Relaxed);
        println!("{written} poses écrites, {reads} cases lues (dernier numéro vu {latest}), {refused} renoncements");
        assert!(written > 10_000 && reads > 10_000, "{written} écrites, {reads} lues");
    }
}
