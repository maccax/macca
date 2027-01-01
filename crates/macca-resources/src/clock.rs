//! L'horloge de la couche Lua, en µs depuis son départ, pour `Wait`, les minuteries, les mesures et les limites de
//! débit. En partie, le temps réel (un `Wait(1000)` dure une seconde même en pause) ; manuelle en essai.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct Clock(Kind);

#[derive(Clone, Debug)]
enum Kind {
    Real(Instant),
    Manual(Arc<AtomicU64>),
    /// Une horloge manuelle que la garde fait aussi avancer ([`Clock::from_guard`]) ; `true` : celle d'un PC plein ([`Clock::from_busy_pc`]).
    Guard(Arc<AtomicU64>, bool),
}

impl Clock {
    pub fn real() -> Clock {
        Clock(Kind::Real(Instant::now()))
    }

    /// Une horloge qui n'avance que par [`Clock::advance`] ; ses copies avancent ensemble.
    pub fn manual() -> Clock {
        Clock(Kind::Manual(Arc::new(AtomicU64::new(0))))
    }

    /// Une horloge d'essai pour la garde : manuelle, et avancée d'un pas à chaque demande de la garde au script en
    /// cours (`engine::watch`), pour qu'un essai donne le même résultat sur un PC chargé.
    pub fn from_guard() -> Clock {
        Clock(Kind::Guard(Arc::new(AtomicU64::new(0)), false))
    }

    /// La même, sur un PC plein : le temps passe, et le script en cours ne reçoit qu'un vingtième du processeur.
    #[cfg(test)]
    pub fn from_busy_pc() -> Clock {
        Clock(Kind::Guard(Arc::new(AtomicU64::new(0)), true))
    }

    /// C'est une horloge de la garde (essais).
    pub(crate) fn guard_follows(&self) -> bool {
        matches!(self.0, Kind::Guard(..))
    }

    pub fn micros(&self) -> u64 {
        match &self.0 {
            Kind::Real(departure) => departure.elapsed().as_micros() as u64,
            Kind::Manual(t) | Kind::Guard(t, _) => t.load(Relaxed),
        }
    }

    /// Le temps de calcul de ce fil ([`computed`]) ; d'une horloge d'essai, son heure, ou ce qu'un PC plein en aurait donné.
    pub(crate) fn computed(&self) -> u64 {
        match &self.0 {
            Kind::Real(_) => computed(),
            Kind::Guard(t, true) => t.load(Relaxed) / 20,
            Kind::Manual(t) | Kind::Guard(t, false) => t.load(Relaxed),
        }
    }

    /// Où en est ce fil. Presque gratuit : un repère par tour.
    pub(crate) fn mark(&self) -> Mark {
        let at = self.micros();
        let (given, passed) = match &self.0 {
            Kind::Real(_) => given_and_passed(),
            Kind::Guard(_, true) => (self.computed(), at),
            Kind::Manual(_) | Kind::Guard(_, false) => (at, at),
        };
        Mark { at, given, passed }
    }

    /// Les microsecondes que ce fil a passées à attendre depuis ce repère, pris sur lui : un processeur, un disque, un verrou. Jamais du travail de script.
    pub(crate) fn waited(&self, since: &Mark) -> u64 {
        let now = self.mark();
        let (given, passed) = (now.given.saturating_sub(since.given), now.passed.saturating_sub(since.passed));
        let wall = now.at.saturating_sub(since.at);
        // Jamais posé, il ne dit rien.
        if passed == 0 || since.passed == 0 && matches!(self.0, Kind::Real(_)) { 0 } else { (wall as f64 * (1.0 - given as f64 / passed as f64).max(0.0)) as u64 }
    }

    /// Avance une horloge manuelle (sans effet sur l'horloge réelle).
    pub fn advance(&self, by: Duration) {
        if let Kind::Manual(t) | Kind::Guard(t, _) = &self.0 {
            t.fetch_add(by.as_micros() as u64, Relaxed);
        }
    }
}

/// Un instant d'un fil : l'heure, ce qu'il a reçu du processeur, ce qui est passé dans la même unité.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Mark {
    at: u64,
    given: u64,
    passed: u64,
}

/// Au cycle près, quand [`computed`] avance par pas de 15,6 ms sous Windows. Sans réponse du système, tout est donné : rien n'est dit de l'attente.
fn given_and_passed() -> (u64, u64) {
    #[cfg(all(windows, target_arch = "x86_64"))]
    {
        use windows_sys::Win32::System::{Threading::GetCurrentThread, WindowsProgramming::QueryThreadCycleTime};
        let mut given = 0;
        // SAFETY : le fil en cours, et une place à nous.
        let done = unsafe { QueryThreadCycleTime(GetCurrentThread(), &raw mut given) } != 0;
        // SAFETY : une lecture du compteur du processeur, sans condition.
        let passed = unsafe { std::arch::x86_64::_rdtsc() };
        if done { (given, passed) } else { (passed, passed) }
    }
    #[cfg(not(all(windows, target_arch = "x86_64")))]
    {
        static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
        let passed = START.get_or_init(Instant::now).elapsed().as_micros() as u64;
        (if cfg!(target_os = "linux") { computed() } else { passed }, passed)
    }
}

/// Le temps de calcul que ce fil a reçu du processeur, en µs depuis un départ quelconque. Sur un PC plein, l'heure avance sans lui : une limite qui cherche une
/// boucle sans fin se compte ici, jamais à l'horloge. Windows le tient par pas de 15,6 ms.
pub(crate) fn computed() -> u64 {
    #[cfg(windows)]
    let read = {
        use windows_sys::Win32::Foundation::FILETIME;
        use windows_sys::Win32::System::Threading::{GetCurrentThread, GetThreadTimes};
        let mut t = [FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 }; 4];
        let [born, ended, kernel, user] = &mut t;
        // SAFETY : le fil en cours, et quatre places à nous.
        let done = unsafe { GetThreadTimes(GetCurrentThread(), born, ended, kernel, user) } != 0;
        let micros = |t: &FILETIME| (u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime)) / 10;
        done.then(|| micros(kernel) + micros(user))
    };
    #[cfg(target_os = "linux")]
    let read = {
        #[repr(C)]
        struct Time {
            seconds: i64,
            nanos: i64,
        }
        unsafe extern "C" {
            fn clock_gettime(clock: i32, time: *mut Time) -> i32;
        }
        /// `CLOCK_THREAD_CPUTIME_ID`.
        const THREAD: i32 = 3;
        let mut t = Time { seconds: 0, nanos: 0 };
        // SAFETY : la fonction de la bibliothèque C, et une place à nous.
        (unsafe { clock_gettime(THREAD, &raw mut t) } == 0).then_some(t.seconds as u64 * 1_000_000 + t.nanos as u64 / 1000)
    };
    #[cfg(not(any(windows, target_os = "linux")))]
    let read = None;
    // Sans réponse du système, l'heure : la limite d'avant.
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    read.unwrap_or_else(|| START.get_or_init(Instant::now).elapsed().as_micros() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dormir n'est pas calculer ; tourner, si.
    #[test]
    fn a_sleeping_thread_computes_nothing() {
        let from = computed();
        std::thread::sleep(Duration::from_millis(200));
        let slept = computed() - from;
        assert!(slept < 100_000, "{slept} µs de calcul en dormant");
        let start = Instant::now();
        while computed() - from < slept + 50_000 {
            assert!(start.elapsed() < Duration::from_secs(60), "le calcul ne se compte pas");
            std::hint::spin_loop();
        }
    }

    /// Dormir s'attend tout entier ; tourner finit par se compter comme du travail, si peu que la machine en donne. Le temps de calcul de Windows ne sert que d'ordre de grandeur : il donne ses 15,6 ms
    /// entières à qui tourne à cet instant, et en disait 60 quand le fil en avait reçu 24 (1/1/2027).
    #[test]
    fn a_sleep_is_waited_not_worked() {
        let clock = Clock::real();
        let from = clock.mark();
        std::thread::sleep(Duration::from_millis(100));
        let waited = clock.waited(&from);
        assert!((90_000..).contains(&waited), "{waited} µs attendues sur 100 ms de sommeil");
        let (from, start) = (clock.mark(), computed());
        loop {
            // L'heure d'abord : arrêté entre les deux lectures, le fil n'y gagne pas de travail.
            let (wall, waited) = (clock.micros() - from.at, clock.waited(&from));
            if wall.saturating_sub(waited) >= 60_000 {
                break;
            }
            assert!(wall < 60_000_000 && computed() - start < 1_000_000, "{waited} µs attendues sur {wall}, pour {} de calcul", computed() - start);
            std::hint::spin_loop();
        }
    }

    #[test]
    fn a_test_clock_waits_only_on_a_busy_pc() {
        for (clock, waited) in [(Clock::manual(), 0), (Clock::from_guard(), 0), (Clock::from_busy_pc(), 9_500)] {
            let from = clock.mark();
            clock.advance(Duration::from_millis(10));
            assert_eq!(clock.waited(&from), waited);
        }
    }
}
