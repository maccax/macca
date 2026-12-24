//! Les fonctions données à l'autre côté : une adresse C, et de quoi retrouver la nôtre.

use macca_sync::EntityMessage;

use crate::shared::Ref;
use crate::shared::skeleton::Post;

/// Une fonction sans argument, rappelée telle quelle à chaque image ou à chaque tour.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Call {
    run: extern "C" fn(usize),
    with: usize,
}

extern "C" fn run(with: usize) {
    // SAFETY : l'adresse que `Call::of` a rangée.
    let f: fn() = unsafe { std::mem::transmute(with) };
    crate::guarded("inscrit du pont", f);
}

impl Call {
    pub fn of(f: fn()) -> Call {
        Call { run, with: f as usize }
    }

    pub fn call(self) {
        (self.run)(self.with);
    }
}

/// Une fonction sur une entité (retirer ce qu'une création abandonnée a fait naître).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOn {
    run: extern "C" fn(usize, u64, u64),
    with: usize,
}

extern "C" fn run_on(with: usize, a: u64, b: u64) {
    // SAFETY : l'adresse que `CallOn::of` a rangée.
    let f: fn(Ref) = unsafe { std::mem::transmute(with) };
    crate::guarded("entité abandonnée", || f([a, b]));
}

impl CallOn {
    pub fn of(f: fn(Ref)) -> CallOn {
        CallOn { run: run_on, with: f as usize }
    }

    pub fn call(self, e: Ref) {
        (self.run)(self.with, e[0], e[1]);
    }
}

/// Un envoi d'entité, gardé de l'autre côté : les messages passent dans leur forme du réseau.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sender {
    send: unsafe extern "C" fn(usize, *const u8, usize),
    free: unsafe extern "C" fn(usize),
    with: usize,
}

unsafe extern "C" fn send(with: usize, at: *const u8, len: usize) {
    // SAFETY : la boîte que `Sender::of` a lâchée, et les octets prêtés par `post`.
    let (post, bytes) = unsafe { (&*(with as *const Post), std::slice::from_raw_parts(at, len)) };
    if let Ok(m) = EntityMessage::from_bytes(bytes) {
        crate::guarded("envoi du corps", || post(&m));
    }
}

unsafe extern "C" fn free(with: usize) {
    // SAFETY : la boîte que `Sender::of` a lâchée, rendue une fois.
    drop(unsafe { Box::from_raw(with as *mut Post) });
}

impl Sender {
    pub fn of(post: Post) -> Sender {
        Sender { send, free, with: Box::into_raw(Box::new(post)) as usize }
    }

    /// L'envoi, de ce côté ; à ne prendre qu'une fois.
    pub fn post(self) -> Post {
        struct Kept(Sender);
        impl Drop for Kept {
            fn drop(&mut self) {
                // SAFETY : pris une fois, rendu une fois.
                unsafe { (self.0.free)(self.0.with) };
            }
        }
        let kept = Kept(self);
        Box::new(move |m| {
            let kept = &kept;
            let bytes = m.to_bytes();
            // SAFETY : les octets vivent pendant l'appel.
            unsafe { (kept.0.send)(kept.0.with, bytes.as_ptr(), bytes.len()) };
        })
    }
}

/// Le journal de ce côté, pour les lignes de l'autre : le niveau (1 erreur à 5 détail) et le texte.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Log(pub extern "C" fn(u32, *const u8, usize));

/// Remplit la place donnée avec les octets du fichier de ce numéro ; faux s'il ne se lit pas. Sur un fil à nous, jamais celui du jeu.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Fill(pub extern "C" fn(u64, *mut u8, usize) -> bool);

/// L'accroche par image que prête un moteur.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnFrame(pub extern "C" fn(extern "C" fn()));

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
    use std::sync::{Arc, Mutex};

    #[test]
    fn functions_go_and_come_back() {
        static SEEN: AtomicU64 = AtomicU64::new(0);
        Call::of(|| SEEN.store(SEEN.load(SeqCst) + 1, SeqCst)).call();
        CallOn::of(|e| SEEN.store(SEEN.load(SeqCst) + e[0] * 10 + e[1] * 100, SeqCst)).call([2, 3]);
        assert_eq!(SEEN.load(SeqCst), 321);
    }

    #[test]
    fn a_sender_passes_messages_and_is_given_back() {
        let said = Arc::new(Mutex::new(Vec::new()));
        let mine = said.clone();
        let post = Sender::of(Box::new(move |m| mine.lock().unwrap().push(*m))).post();
        let m = EntityMessage::PedModel { model: 7 };
        post(&m);
        assert_eq!(*said.lock().unwrap(), [m]);
        drop(post);
        assert_eq!(Arc::strong_count(&said), 1);
    }
}
