//! Le serveur hors de l'étranglement de Windows 11, qui ralentit les processus sans fenêtre au premier plan (cœurs
//! économes, fréquence basse, minuterie fine ignorée) : au lancement, le programme le refuse pour son processus
//! (`SetProcessInformation`, `ProcessPowerThrottling`). Rien à faire ailleurs.

/// Refuse l'étranglement pour ce processus. Rend faux si le système refuse (un Windows sans ce réglage).
pub fn refuse() -> bool {
    #[cfg(windows)]
    return windows::refuse();
    #[cfg(not(windows))]
    false
}

#[cfg(windows)]
mod windows {
    use std::ffi::c_void;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn SetProcessInformation(process: *mut c_void, class: i32, information: *mut c_void, size: u32) -> i32;
    }

    /// PROCESS_POWER_THROTTLING_STATE.
    #[repr(C)]
    struct Throttling {
        version: u32,
        control: u32,
        state: u32,
    }

    /// ProcessPowerThrottling ; PROCESS_POWER_THROTTLING_EXECUTION_SPEED et _IGNORE_TIMER_RESOLUTION.
    const CLASS: i32 = 4;
    const SPEED: u32 = 0x1;
    const TIMERS: u32 = 0x4;

    pub fn refuse() -> bool {
        let mut e = Throttling { version: 1, control: SPEED | TIMERS, state: 0 };
        // SAFETY: la pseudo-poignée du processus courant ; la structure du système, avec sa taille.
        unsafe {
            SetProcessInformation(
                GetCurrentProcess(),
                CLASS,
                (&mut e as *mut Throttling).cast(),
                size_of::<Throttling>() as u32,
            ) != 0
        }
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn system_accepted_not_throttle_server() {
            assert!(super::refuse());
        }
    }
}
