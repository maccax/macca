//! Ce que le système dit d'un processus : sa mémoire, son temps de processeur ; l'horloge des scripts ; la finesse
//! des attentes. Windows d'abord (les appels sont déclarés ici, sans dépendance) ; ailleurs, les relevés sont absents
//! et le banc le dit.

use std::time::Duration;

/// La mémoire d'un processus, en octets.
#[derive(Clone, Copy, Debug, Default)]
pub struct Memory {
    /// Les pages en mémoire vive (working set).
    pub resident: u64,
    /// Le plus haut atteint par `resident` depuis la naissance du processus.
    pub resident_peak: u64,
    /// La mémoire privée engagée (ce que le processus a réservé pour lui seul).
    pub private: u64,
}

impl Memory {
    pub fn text(m: Option<Memory>) -> String {
        match m {
            Some(m) => format!(
                "resident={:.1} pic={:.1} prive={:.1}",
                m.resident as f64 / 1048576.0,
                m.resident_peak as f64 / 1048576.0,
                m.private as f64 / 1048576.0
            ),
            None => "inconnue".to_owned(),
        }
    }
}

#[cfg(windows)]
mod windows {
    use std::ffi::c_void;
    use std::time::Duration;

    pub type Handle = *mut c_void;

    #[repr(C)]
    #[derive(Default)]
    struct CountersMemory {
        size: u32,
        page_faults: u32,
        resident_peak: usize,
        resident: usize,
        paginated_peak: usize,
        paginated: usize,
        paginated_non_peak: usize,
        paginated_non: usize,
        engage: usize,
        engage_peak: usize,
        private: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Date {
        low: u32,
        high: u32,
    }

    impl Date {
        fn duration(self) -> Duration {
            // En centaines de nanosecondes.
            Duration::from_nanos(((u64::from(self.high) << 32) | u64::from(self.low)) * 100)
        }
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> Handle;
        fn GetCurrentThread() -> Handle;
        fn K32GetProcessMemoryInfo(process: Handle, counters: *mut CountersMemory, size: u32) -> i32;
        fn GetProcessTimes(process: Handle, start: *mut Date, end: *mut Date, kernel: *mut Date, user: *mut Date)
        -> i32;
        fn GetThreadTimes(thread: Handle, start: *mut Date, end: *mut Date, kernel: *mut Date, user: *mut Date) -> i32;
        fn QueryPerformanceCounter(count: *mut i64) -> i32;
        fn QueryPerformanceFrequency(frequency: *mut i64) -> i32;
        fn SetProcessInformation(process: Handle, class: i32, information: *mut c_void, size: u32) -> i32;
        fn QueryThreadCycleTime(thread: Handle, cycles: *mut u64) -> i32;
        fn QueryProcessCycleTime(process: Handle, cycles: *mut u64) -> i32;
        fn CreateWaitableTimerExW(attributes: *mut c_void, name: *const u16, flags: u32, access: u32) -> Handle;
        fn SetWaitableTimer(
            timer: Handle,
            deadline: *const i64,
            period: i32,
            callback: *mut c_void,
            argument: *mut c_void,
            resume: i32,
        ) -> i32;
        fn WaitForSingleObject(object: Handle, ms: u32) -> u32;
        fn CloseHandle(object: Handle) -> i32;
    }

    /// PROCESS_POWER_THROTTLING_STATE.
    #[repr(C)]
    struct Throttling {
        version: u32,
        control: u32,
        state: u32,
    }

    #[link(name = "winmm")]
    unsafe extern "system" {
        fn timeBeginPeriod(ms: u32) -> u32;
        fn timeEndPeriod(ms: u32) -> u32;
    }

    pub fn memory(process: Option<Handle>) -> Option<super::Memory> {
        let mut c = CountersMemory { size: size_of::<CountersMemory>() as u32, ..Default::default() };
        // SAFETY: la poignée est celle du processus courant (pseudo-poignée) ou celle d'un enfant vivant que le banc
        // a créé ; la structure est la PROCESS_MEMORY_COUNTERS_EX du système, avec sa taille.
        let ok = unsafe {
            let p = process.unwrap_or_else(|| GetCurrentProcess());
            K32GetProcessMemoryInfo(p, &mut c, c.size)
        };
        (ok != 0).then_some(super::Memory {
            resident: c.resident as u64,
            resident_peak: c.resident_peak as u64,
            private: c.private as u64,
        })
    }

    pub fn process_time(process: Option<Handle>) -> Option<Duration> {
        let mut d = [Date::default(); 4];
        // SAFETY: comme `memory` ; quatre dates FILETIME en sortie.
        let ok = unsafe {
            let p = process.unwrap_or_else(|| GetCurrentProcess());
            let [a, b, c, e] = &mut d;
            GetProcessTimes(p, a, b, c, e)
        };
        (ok != 0).then(|| d[2].duration() + d[3].duration())
    }

    pub fn current_thread_time() -> Option<Duration> {
        let mut d = [Date::default(); 4];
        // SAFETY: la pseudo-poignée du fil courant ; quatre dates FILETIME en sortie.
        let ok = unsafe {
            let [a, b, c, e] = &mut d;
            GetThreadTimes(GetCurrentThread(), a, b, c, e)
        };
        (ok != 0).then(|| d[2].duration() + d[3].duration())
    }

    pub fn current_thread_cycles() -> Option<u64> {
        let mut c = 0u64;
        // SAFETY: la pseudo-poignée du fil courant ; un entier en sortie.
        (unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut c) } != 0).then_some(c)
    }

    pub fn process_cycles(process: Option<Handle>) -> Option<u64> {
        let mut c = 0u64;
        // SAFETY: le processus courant ou un enfant vivant créé par le banc ; un entier en sortie.
        (unsafe { QueryProcessCycleTime(process.unwrap_or_else(|| GetCurrentProcess()), &mut c) } != 0).then_some(c)
    }

    pub fn lua_clock() -> f64 {
        let (mut count, mut frequency) = (0i64, 0i64);
        // SAFETY: deux entiers en sortie ; ces appels ne peuvent pas échouer depuis Windows XP.
        unsafe {
            QueryPerformanceCounter(&mut count);
            QueryPerformanceFrequency(&mut frequency);
        }
        count as f64 / frequency.max(1) as f64
    }

    pub fn without_throttling(process: Option<Handle>) -> bool {
        // ProcessPowerThrottling (4) : vitesse d'exécution (0x1) et finesse des minuteries (0x4) prises en main, leur
        // étranglement éteint (état 0) : Windows honore la demande de minuterie même sans fenêtre visible.
        let mut e = Throttling { version: 1, control: 0x1 | 0x4, state: 0 };
        // SAFETY: la pseudo-poignée du processus courant, ou celle d'un enfant vivant créé par le banc (tous les droits) ;
        // la structure du système, avec sa taille.
        unsafe {
            SetProcessInformation(
                process.unwrap_or_else(|| GetCurrentProcess()),
                4,
                (&mut e as *mut Throttling).cast(),
                size_of::<Throttling>() as u32,
            ) != 0
        }
    }

    /// Une minuterie à haute résolution (Windows 10 1803 et après), pour attendre au plus juste.
    pub struct Timer(Handle);

    impl Timer {
        pub fn new() -> Option<Timer> {
            // CREATE_WAITABLE_TIMER_HIGH_RESOLUTION (0x2), TIMER_ALL_ACCESS.
            // SAFETY: sans attributs ni nom ; la poignée est fermée par `Drop`.
            let p = unsafe { CreateWaitableTimerExW(std::ptr::null_mut(), std::ptr::null(), 0x2, 0x1F_0003) };
            (!p.is_null()).then_some(Timer(p))
        }

        pub fn wait(&self, d: Duration) {
            // Une échéance relative : négative, en centaines de nanosecondes.
            let deadline = -((d.as_nanos() / 100).max(1) as i64);
            // SAFETY: une poignée de minuterie vivante ; sans rappel.
            unsafe {
                if SetWaitableTimer(self.0, &deadline, 0, std::ptr::null_mut(), std::ptr::null_mut(), 0) != 0 {
                    WaitForSingleObject(self.0, u32::MAX);
                }
            }
        }
    }

    impl Drop for Timer {
        fn drop(&mut self) {
            // SAFETY: la poignée vient de CreateWaitableTimerExW et n'est fermée qu'ici.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }

    pub fn fine_timer(light: bool) -> bool {
        // SAFETY: sans pointeur ; chaque `timeBeginPeriod` est rendu par un `timeEndPeriod` de même valeur.
        unsafe { (if light { timeBeginPeriod(1) } else { timeEndPeriod(1) }) == 0 }
    }
}

/// La poignée d'un processus enfant, pour le lire.
#[cfg(windows)]
pub fn handle(child: &std::process::Child) -> Option<windows::Handle> {
    use std::os::windows::io::AsRawHandle;
    Some(child.as_raw_handle())
}

#[cfg(windows)]
pub use windows::Handle;
#[cfg(not(windows))]
pub type Handle = ();

#[cfg(not(windows))]
pub fn handle(_child: &std::process::Child) -> Option<Handle> {
    None
}

/// La mémoire du processus courant (`None`) ou d'un enfant.
pub fn memory(process: Option<Handle>) -> Option<Memory> {
    #[cfg(windows)]
    return windows::memory(process);
    #[cfg(not(windows))]
    {
        let _ = process;
        None
    }
}

/// Le temps de processeur (noyau et utilisateur) d'un processus, depuis sa naissance. Windows le compte au pas de
/// son horloge (15,6 ms) : à lire sur des fenêtres de plusieurs secondes.
pub fn process_time(process: Option<Handle>) -> Option<Duration> {
    #[cfg(windows)]
    return windows::process_time(process);
    #[cfg(not(windows))]
    {
        let _ = process;
        None
    }
}

/// Le temps de processeur du fil courant, depuis sa naissance (même pas que `process_time`).
pub fn current_thread_time() -> Option<Duration> {
    #[cfg(windows)]
    return windows::current_thread_time();
    #[cfg(not(windows))]
    None
}

/// Le temps de processeur en cycles (`QueryThreadCycleTime` pour le fil courant, `QueryProcessCycleTime` pour un
/// processus), compté à chaque changement de fil : juste même pour un fil qui travaille par salves courtes.
pub struct Cycles {
    frequency: f64,
}

impl Cycles {
    /// Étalonne la fréquence du compteur (100 ms).
    pub fn calibrate() -> Cycles {
        #[cfg(target_arch = "x86_64")]
        {
            let t = std::time::Instant::now();
            // SAFETY: l'instruction lit le compteur du processeur, sans effet ; tout processeur x86-64 l'a.
            #[allow(unused_unsafe)]
            let a = unsafe { core::arch::x86_64::_rdtsc() };
            std::thread::sleep(Duration::from_millis(100));
            #[allow(unused_unsafe)]
            let b = unsafe { core::arch::x86_64::_rdtsc() };
            Cycles { frequency: b.wrapping_sub(a) as f64 / t.elapsed().as_secs_f64() }
        }
        #[cfg(not(target_arch = "x86_64"))]
        Cycles { frequency: f64::NAN }
    }

    pub fn frequency(&self) -> f64 {
        self.frequency
    }

    /// Les cycles du fil courant (`None`) ou d'un processus, depuis sa naissance.
    pub fn read(&self, process: Option<Option<Handle>>) -> Option<u64> {
        #[cfg(windows)]
        return match process {
            None => windows::current_thread_cycles(),
            Some(p) => windows::process_cycles(p),
        };
        #[cfg(not(windows))]
        {
            let _ = process;
            None
        }
    }

    /// La part d'un cœur occupée entre deux lectures, sur `duration`, en pour cent.
    pub fn for_cent(&self, before: Option<u64>, after: Option<u64>, duration: Duration) -> Option<f64> {
        let (a, b) = (before?, after?);
        Some(b.saturating_sub(a) as f64 / self.frequency / duration.as_secs_f64() * 100.0)
    }
}

/// L'horloge que lit `os.clock()` dans un script (Luau : le compteur de performance du système, en secondes) : un
/// robot compare une date écrite par un script à la sienne, au microseconde près.
pub fn lua_clock() -> f64 {
    #[cfg(windows)]
    return windows::lua_clock();
    #[cfg(not(windows))]
    f64::NAN
}

/// Demande au système des attentes à la milliseconde (`timeBeginPeriod(1)`) pour ce processus, ou rend la demande ;
/// sans elle, Windows réveille un fil au pas de son horloge.
pub fn fine_timer(light: bool) -> bool {
    #[cfg(windows)]
    return windows::fine_timer(light);
    #[cfg(not(windows))]
    {
        let _ = light;
        false
    }
}

/// Éteint l'étranglement de Windows 11 (cœurs économes, fréquence basse, minuterie ignorée sans fenêtre visible) pour
/// le processus courant (`None`) ou un enfant. Rend faux si refusé.
pub fn without_throttling(process: Option<Handle>) -> bool {
    #[cfg(windows)]
    return windows::without_throttling(process);
    #[cfg(not(windows))]
    {
        let _ = process;
        false
    }
}

#[cfg(windows)]
pub use windows::Timer;

/// Des nanosecondes, en entier.
pub fn ns(d: Duration) -> u64 {
    d.as_nanos().min(u128::from(u64::MAX)) as u64
}
