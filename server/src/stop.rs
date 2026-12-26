//! L'arrêt propre : Ctrl+C, Ctrl+Pause ou la fermeture de la fenêtre arrêtent le serveur comme `quit`. Fermer la
//! fenêtre laisse environ 5 s sous Windows : le gestionnaire attend la fin de l'arrêt, au plus 4,5 s. Sous Linux, Ctrl+C et la demande
//! d'arrêt d'un service ou d'un conteneur (SIGTERM).

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use std::sync::mpsc::Sender;
use std::sync::{Mutex, OnceLock};

use macca_resources::server::Input;

static TO_SERVER: OnceLock<Mutex<Option<Sender<Input>>>> = OnceLock::new();
static REQUEST: AtomicBool = AtomicBool::new(false);
static FINISHED: AtomicBool = AtomicBool::new(false);
/// Chez le surveillant, le serveur qu'il a lancé ; 0, aucun.
static CHILD: AtomicU32 = AtomicU32::new(0);

/// Installe le gestionnaire. `inputs` : où envoyer l'arrêt ; `None` (le surveillant) : l'arrêt est seulement noté,
/// l'enfant le reçoit de son côté (la même console).
pub fn installer(inputs: Option<Sender<Input>>) {
    let _ = TO_SERVER.set(Mutex::new(inputs));
    #[cfg(windows)]
    windows::installer();
    #[cfg(unix)]
    unix::installer();
}

/// Un arrêt a-t-il été demandé (Ctrl+C, fermeture) ?
pub fn request() -> bool {
    REQUEST.load(SeqCst)
}

/// Attend qu'un arrêt soit demandé : pour la machine des voix, qui n'a pas de fil de scripts.
pub fn wait() {
    while !request() {
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

/// Le serveur que garde le surveillant (0 : aucun) : sous Linux, un arrêt demandé au surveillant lui est redit.
pub fn child(id: u32) {
    CHILD.store(id, SeqCst);
}

/// Le serveur a fini de s'arrêter : le gestionnaire peut rendre la main au système.
pub fn finished() {
    FINISHED.store(true, SeqCst);
}

/// Arrête, comme Ctrl+C.
pub fn signal() {
    REQUEST.store(true, SeqCst);
    if let Some(m) = TO_SERVER.get()
        && let Some(s) = m.lock().ok().and_then(|g| g.clone())
    {
        let _ = s.send(Input::Stop);
    }
}

#[cfg(unix)]
mod unix {
    use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};

    pub fn installer() {
        let Ok(mut signals) = signal_hook::iterator::Signals::new([SIGINT, SIGTERM, SIGHUP]) else {
            return tracing::warn!("{}", macca_locales::say("stop_signals", &[]));
        };
        let _ = std::thread::Builder::new().name("macca-signals".into()).spawn(move || {
            for _ in signals.forever() {
                super::signal();
                let child = super::CHILD.load(super::SeqCst).cast_signed();
                if child > 0 {
                    // SAFETY: un signal à l'enfant de ce programme, encore en vie : le surveillant remet 0 dès qu'il finit.
                    unsafe { libc::kill(child, SIGTERM) };
                }
            }
        });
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
