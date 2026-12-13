//! Un compteur d'allocations. Posé comme allocateur d'un programme d'essai (`#[global_allocator]`), il dit ce qu'un
//! appel tient au plus en mémoire : un décodeur qui réserve sur la foi d'un en-tête se voit tout de suite. Il ne se pose
//! jamais dans un programme livré. Sans lui, les mesures rendent zéro.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard};

/// L'allocateur du système, compté.
pub struct Counter;

static CURRENT: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
/// Le nombre de prises : il ne fait que croître, quoi que fassent les autres fils.
static SOCKETS: AtomicUsize = AtomicUsize::new(0);

fn take(n: usize) {
    SOCKETS.fetch_add(1, Relaxed);
    let current = CURRENT.fetch_add(n, Relaxed) + n;
    PEAK.fetch_max(current, Relaxed);
}

fn release(n: usize) {
    CURRENT.fetch_sub(n, Relaxed);
}

// SAFETY: chaque demande passe telle quelle à l'allocateur du système ; on ne fait que compter les tailles.
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, shape: Layout) -> *mut u8 {
        // SAFETY: la forme vient de l'appelant, qui en répond.
        let p = unsafe { System.alloc(shape) };
        if !p.is_null() {
            take(shape.size());
        }
        p
    }

    unsafe fn alloc_zeroed(&self, shape: Layout) -> *mut u8 {
        // SAFETY: comme `alloc`.
        let p = unsafe { System.alloc_zeroed(shape) };
        if !p.is_null() {
            take(shape.size());
        }
        p
    }

    unsafe fn dealloc(&self, p: *mut u8, shape: Layout) {
        // SAFETY: `p` vient de cet allocateur, avec cette forme.
        unsafe { System.dealloc(p, shape) };
        release(shape.size());
    }

    unsafe fn realloc(&self, p: *mut u8, shape: Layout, size: usize) -> *mut u8 {
        // SAFETY: `p` vient de cet allocateur, avec cette forme ; la nouvelle taille vient de l'appelant.
        let q = unsafe { System.realloc(p, shape, size) };
        if !q.is_null() {
            if size >= shape.size() {
                take(size - shape.size());
            } else {
                release(shape.size() - size);
            }
        }
        q
    }
}

/// Les octets alloués en ce moment (0 si le compteur n'est pas l'allocateur du programme).
pub fn current() -> usize {
    CURRENT.load(Relaxed)
}

/// Vrai si le compteur est l'allocateur du programme.
pub fn pose() -> bool {
    let before = SOCKETS.load(Relaxed);
    let test = std::hint::black_box(vec![0u8; 4096]);
    let pose = SOCKETS.load(Relaxed) > before;
    drop(test);
    pose
}

/// Lance `f` et rend ce qu'elle rend, avec le plus d'octets tenus d'un coup pendant l'appel au-delà de ce qui l'était
/// avant. Un seul fil doit allouer pendant la mesure : les essais qui mesurent passent un à un ([`one_at_a_time`]).
pub fn measure<R>(f: impl FnOnce() -> R) -> (R, usize) {
    let before = CURRENT.load(Relaxed);
    PEAK.store(before, Relaxed);
    let r = f();
    (r, PEAK.load(Relaxed).saturating_sub(before))
}

/// Les essais qui mesurent la mémoire passent un à un : les autres fils d'essai alloueraient pendant la mesure.
pub fn one_at_a_time() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}
