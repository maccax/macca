//! L'arrêt propre : Ctrl+C, Ctrl+Pause ou la fermeture de la fenêtre arrêtent le serveur comme `quit`. Fermer la
//! fenêtre laisse environ 5 s sous Windows : le gestionnaire attend la fin de l'arrêt, au plus 4,5 s.

use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::mpsc::Sender;
use std::sync::{Mutex, OnceLock};

use macca_resources::server::Input;

static TO_SERVER: OnceLock<Mutex<Option<Sender<Input>>>> = OnceLock::new();
static REQUEST: AtomicBool = AtomicBool::new(false);
static FINISHED: AtomicBool = AtomicBool::new(false);

/// Installe le gestionnaire. `inputs` : où envoyer l'arrêt ; `None` (le surveillant) : l'arrêt est seulement noté,
/// l'enfant le reçoit de son côté (la même console).
pub fn installer(inputs: Option<Sender<Input>>) {
    let _ = TO_SERVER.set(Mutex::new(inputs));
    #[cfg(windows)]
    windows::installer();
}

/// Un arrêt a-t-il été demandé (Ctrl+C, fermeture) ?
pub fn request() -> bool {
    REQUEST.load(SeqCst)
}

/// Le serveur a fini de s'arrêter : le gestionnaire peut rendre la main au système.
pub fn finished() {
    FINISHED.store(true, SeqCst);
}

fn signal() {
    REQUEST.store(true, SeqCst);
    if let Some(m) = TO_SERVER.get()
        && let Some(s) = m.lock().ok().and_then(|g| g.clone())
    {
        let _ = s.send(Input::Stop);
    }
}

#[cfg(windows)]
mod windows {
    use std::time::{Duration, Instant};

    use windows_sys::Win32::System::Console::{
        CTRL_BREAK_EVENT, CTRL_C_EVENT, CTRL_CLOSE_EVENT, CTRL_LOGOFF_EVENT, CTRL_SHUTDOWN_EVENT,
        SetConsoleCtrlHandler,
    };

    use super::{FINISHED, SeqCst};

    unsafe extern "system" fn handler(kind: u32) -> i32 {
        match kind {
            CTRL_C_EVENT | CTRL_BREAK_EVENT => {
                super::signal();
                1
            }
            CTRL_CLOSE_EVENT | CTRL_LOGOFF_EVENT | CTRL_SHUTDOWN_EVENT => {
                super::signal();
                // Le système termine le programme au retour : attendre que le serveur ait fini.
                let start = Instant::now();
                while !FINISHED.load(SeqCst) && start.elapsed() < Duration::from_millis(4500) {
                    std::thread::sleep(Duration::from_millis(50));
                }
                1
            }
            _ => 0,
        }
    }

    pub fn installer() {
        // SAFETY: le gestionnaire est une fonction `extern "system"` qui vit tout le programme ; il ne touche qu'à
        // des valeurs atomiques et à une file protégée par un verrou.
        unsafe {
            SetConsoleCtrlHandler(Some(handler), 1);
        }
    }
}
