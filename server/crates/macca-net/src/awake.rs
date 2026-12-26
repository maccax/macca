//! Tant que le joueur attend sa place ou ses fichiers, Windows ne met pas le PC en veille : endormi, il perdrait sa place. L'écran, lui, peut s'éteindre.
use std::marker::PhantomData;

use windows_sys::Win32::System::Power::{ES_CONTINUOUS, ES_SYSTEM_REQUIRED, SetThreadExecutionState};

/// Tenu, le PC reste éveillé. La demande est celle du fil qui l'a faite : il ne change pas de fil.
pub struct Awake(PhantomData<*const ()>);

impl Awake {
    pub fn keep() -> Awake {
        // SAFETY : un appel sans mémoire partagée ; l'état est celui de ce fil, et `drop` le rend.
        unsafe { SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED) };
        Awake(PhantomData)
    }
}

impl Drop for Awake {
    fn drop(&mut self) {
        // SAFETY : pareil.
        unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pc_stays_awake_only_as_long_as_needed() {
        // SAFETY : pareil ; chaque appel rend l'état d'avant.
        let before = || unsafe { SetThreadExecutionState(ES_CONTINUOUS) } & ES_SYSTEM_REQUIRED;
        let held = Awake::keep();
        assert_ne!(before(), 0);
        drop(held);
        assert_eq!(before(), 0);
    }
}
