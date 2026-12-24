//! Ce que les scripts échangent, événement par événement, tant que quelqu'un regarde (le panneau « Événements » de la console F8). Personne ne regarde : un drapeau lu par événement, rien
//! de plus.
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Way {
    /// Du serveur à ce joueur.
    Received,
    /// De ce joueur au serveur.
    Sent,
    /// D'un script à la page de sa ressource (`SendNUIMessage`), qui porte alors son nom.
    Page,
}

/// Un script peut inventer un nom par appel : au-delà, les nouveaux se comptent ensemble.
const NAMES_MAX: usize = 512;
const OTHERS: &str = "…";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count {
    pub times: u64,
    pub bytes: u64,
}

pub type Seen = HashMap<(Way, String), Count>;

static WATCHED: AtomicBool = AtomicBool::new(false);
static SEEN: Mutex<Option<Seen>> = Mutex::new(None);

fn seen() -> MutexGuard<'static, Option<Seen>> {
    SEEN.lock().unwrap_or_else(|e| e.into_inner())
}

/// Commence à compter, de zéro, ou arrête et oublie tout.
pub fn watch(on: bool) {
    *seen() = on.then(Seen::new);
    WATCHED.store(on, Relaxed);
}

pub fn note(way: Way, name: &str, bytes: usize) {
    if WATCHED.load(Relaxed) {
        count(way, name, bytes);
    }
}

#[cold]
fn count(way: Way, name: &str, bytes: usize) {
    let mut guard = seen();
    let Some(all) = guard.as_mut() else { return };
    // Un nom déjà connu ne fait rien copier de plus que sa clé.
    let mut key = (way, name.to_owned());
    if all.len() >= NAMES_MAX && !all.contains_key(&key) {
        key.1 = OTHERS.to_owned();
    }
    let c = all.entry(key).or_default();
    c.times += 1;
    c.bytes += bytes as u64;
}

/// Tout ce qui est passé depuis [`watch`].
pub fn read() -> Seen {
    seen().clone().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_only_while_somebody_watches() {
        note(Way::Sent, "avant", 10);
        assert!(read().is_empty());
        watch(true);
        for _ in 0..3 {
            note(Way::Sent, "garage:open", 10);
        }
        note(Way::Received, "garage:open", 7);
        let all = read();
        assert_eq!(all.get(&(Way::Sent, "garage:open".into())), Some(&Count { times: 3, bytes: 30 }));
        assert_eq!(all.get(&(Way::Received, "garage:open".into())), Some(&Count { times: 1, bytes: 7 }));
        (0..2 * NAMES_MAX).for_each(|i| note(Way::Page, &format!("page-{i}"), 1));
        let all = read();
        assert!(all.len() <= NAMES_MAX + 1 && all[&(Way::Page, OTHERS.into())].times > NAMES_MAX as u64);
        watch(false);
        note(Way::Sent, "après", 10);
        assert!(read().is_empty());
    }
}
