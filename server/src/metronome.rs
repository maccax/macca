//! Le métronome du fil des scripts, sous Windows, où l'attente de la file s'arrondit au pas de l'horloge : un fil à
//! part attend l'heure demandée sur une minuterie à haute résolution, en boucle active les dernières millisecondes
//! avant un battement (`server_tickBusyWaitMs`), puis réveille le fil des scripts ([`Input::Time`]). Inutile ailleurs.

use std::sync::mpsc::Sender;
use std::time::Duration;

use macca_resources::server::{Input, Server};

/// La convar de la boucle active avant un battement des scripts, en millisecondes (de 0 à 20).
pub const ACTIVE_WAIT_CONVAR: &str = "server_tickBusyWaitMs";

/// La boucle active avant un battement des scripts, par défaut.
pub const DEFAULT_ACTIVE_WAIT: Duration = Duration::from_millis(5);

/// La boucle active réglée par les convars du lancement (la dernière posée l'emporte) ; une valeur illisible est dite au
/// journal et laisse le défaut.
fn active_wait(convars: &[(String, String, bool)]) -> Duration {
    let Some((_, value, _)) = convars.iter().rev().find(|(n, _, _)| n.eq_ignore_ascii_case(ACTIVE_WAIT_CONVAR)) else {
        return DEFAULT_ACTIVE_WAIT;
    };
    match value.trim().parse::<u64>() {
        Ok(ms) if ms <= 20 => Duration::from_millis(ms),
        _ => {
            tracing::warn!("{}", macca_locales::say("metronome_wait", &[&ACTIVE_WAIT_CONVAR, &value]));
            DEFAULT_ACTIVE_WAIT
        }
    }
}

/// Branche un métronome sur le fil des scripts de ce serveur, s'il y a lieu, avec la boucle active des convars. Il vit
/// tant que le serveur le garde (son réveil) et s'arrête avec lui.
pub fn attach(server: &Server, inputs: Sender<Input>, convars: &[(String, String, bool)]) {
    let active_wait = active_wait(convars);
    #[cfg(windows)]
    {
        match windows::Metronome::launch(inputs, active_wait) {
            Some(m) => server.wake_at_time(move |time, tick| m.request(time, tick)),
            None => tracing::info!("{}", macca_locales::say("metronome_none", &[])),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (server, inputs, active_wait);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn active_loop_rule() {
        let c = |v: &str| vec![(super::ACTIVE_WAIT_CONVAR.to_lowercase(), v.to_owned(), false)];
        assert_eq!(super::active_wait(&[]), super::DEFAULT_ACTIVE_WAIT);
        assert_eq!(super::active_wait(&c("0")), std::time::Duration::ZERO);
        assert_eq!(super::active_wait(&c(" 10 ")), std::time::Duration::from_millis(10));
        assert_eq!(super::active_wait(&c("50")), super::DEFAULT_ACTIVE_WAIT);
        assert_eq!(super::active_wait(&c("vite")), super::DEFAULT_ACTIVE_WAIT);
    }
}

#[cfg(windows)]
mod windows {
    use std::ffi::c_void;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::mpsc::Sender;
    use std::time::{Duration, Instant};

    use macca_resources::server::Input;

    type Handle = *mut c_void;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateEventW(attributes: *mut c_void, manual: i32, initial: i32, name: *const u16) -> Handle;
        fn SetEvent(event: Handle) -> i32;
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
        fn WaitForMultipleObjects(count: u32, objects: *const Handle, all: i32, ms: u32) -> u32;
        fn CloseHandle(object: Handle) -> i32;
    }

    /// CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS, INFINITE.
    const RESOLUTION_HIGH: u32 = 0x2;
    const RIGHTS_ALL: u32 = 0x1F_0003;
    const WITHOUT_END: u32 = u32::MAX;

    /// Pas d'heure demandée.
    const NONE: u64 = u64::MAX;

    /// Un battement des scripts qui suit l'heure demandée de moins que ceci est attendu directement (le retard
    /// possible d'une attente bloquante sur ce PC).
    const OVERFLOW: Duration = Duration::from_millis(10);

    /// Une poignée du système, fermée avec elle. Les objets du noyau (événement, minuterie) se partagent entre fils.
    struct Object(Handle);

    // SAFETY: une poignée d'objet du noyau s'utilise depuis n'importe quel fil ; elle n'est fermée qu'au `Drop`.
    unsafe impl Send for Object {}
    // SAFETY: comme plus haut ; `SetEvent` et les attentes sont faites pour être appelées de plusieurs fils.
    unsafe impl Sync for Object {}

    impl Drop for Object {
        fn drop(&mut self) {
            // SAFETY: la poignée vient de `CreateEventW` ou `CreateWaitableTimerExW` et n'est fermée qu'ici.
            unsafe { CloseHandle(self.0) };
        }
    }

    struct Shared {
        origin: Instant,
        /// L'heure demandée, en microsecondes depuis `origin` ; [`NONE`] : rien à faire.
        time: AtomicU64,
        /// C'est l'heure d'un battement des scripts (sinon celle de l'horloge du réseau).
        tick: AtomicBool,
        end: AtomicBool,
        /// Réveille le métronome : une heure a changé, ou la fin.
        signal: Object,
        /// La boucle active avant un battement des scripts, en microsecondes.
        active_us: u64,
    }

    impl Shared {
        fn signal(&self) {
            // SAFETY: un événement vivant (fermé seulement avec `Shared`).
            unsafe { SetEvent(self.signal.0) };
        }

        fn now(&self) -> u64 {
            self.origin.elapsed().as_micros() as u64
        }
    }

    pub struct Metronome {
        shared: Arc<Shared>,
    }

    impl Metronome {
        /// Lance le fil du métronome ; `None` sans minuterie à haute résolution.
        pub fn launch(inputs: Sender<Input>, active_wait: Duration) -> Option<Metronome> {
            // SAFETY: sans attributs ni nom ; chaque poignée est gardée par un `Object`, qui la ferme.
            let (signal, timer) = unsafe {
                let signal = CreateEventW(std::ptr::null_mut(), 0, 0, std::ptr::null());
                let timer =
                    CreateWaitableTimerExW(std::ptr::null_mut(), std::ptr::null(), RESOLUTION_HIGH, RIGHTS_ALL);
                (Object(signal), Object(timer))
            };
            if signal.0.is_null() || timer.0.is_null() {
                return None;
            }
            let shared = Arc::new(Shared {
                origin: Instant::now(),
                time: AtomicU64::new(NONE),
                tick: AtomicBool::new(false),
                end: AtomicBool::new(false),
                signal,
                active_us: active_wait.as_micros() as u64,
            });
            let p = shared.clone();
            std::thread::Builder::new()
                .name("macca-metronome".into())
                .spawn(move || beat(&p, &timer, &inputs))
                .ok()?;
            Some(Metronome { shared })
        }

        /// Le fil des scripts doit se réveiller à `time` (passée : tout de suite) ; `tick` : son prochain battement,
        /// tenu au plus juste. Un battement qui suit `time` de moins de [`OVERFLOW`] est attendu à sa place.
        pub fn request(&self, time: Instant, tick: Instant) {
            let p = &self.shared;
            let (time, just) =
                if tick <= time + OVERFLOW { (tick.max(time), true) } else { (time, false) };
            let us = time.saturating_duration_since(p.origin).as_micros().min(u128::from(NONE - 1)) as u64;
            p.tick.store(just, Ordering::Release);
            if p.time.swap(us, Ordering::AcqRel) != us {
                p.signal();
            }
        }
    }

    impl Drop for Metronome {
        fn drop(&mut self) {
            self.shared.end.store(true, Ordering::Release);
            self.shared.signal();
        }
    }

    /// Le fil du métronome : il attend l'heure demandée (sur la minuterie, puis en boucle active les dernières
    /// millisecondes d'un battement des scripts), ou un signal (une autre heure, la fin).
    fn beat(p: &Shared, timer: &Object, inputs: &Sender<Input>) {
        let objects = [p.signal.0, timer.0];
        while !p.end.load(Ordering::Acquire) {
            let time = p.time.load(Ordering::Acquire);
            if time == NONE {
                // SAFETY: un événement vivant.
                unsafe { WaitForSingleObject(p.signal.0, WITHOUT_END) };
                continue;
            }
            let now = p.now();
            if now >= time {
                // L'heure est venue : un réveil par heure demandée (une autre heure posée entre-temps reste à servir).
                if p.time.compare_exchange(time, NONE, Ordering::AcqRel, Ordering::Acquire).is_ok()
                    && inputs.send(Input::Time).is_err()
                {
                    return;
                }
                continue;
            }
            let active = if p.tick.load(Ordering::Acquire) { p.active_us } else { 0 };
            if time - now <= active {
                // La boucle active : jusqu'à l'heure, ou jusqu'à ce qu'elle change.
                while p.time.load(Ordering::Acquire) == time && p.now() < time && !p.end.load(Ordering::Acquire)
                {
                    std::thread::yield_now();
                }
                continue;
            }
            // Une échéance relative, négative, en centaines de nanosecondes : jusqu'au début de la boucle active.
            let deadline = -(((time - now - active) * 10) as i64);
            // SAFETY: une minuterie et un événement vivants, sans rappel ; on attend l'un ou l'autre.
            unsafe {
                if SetWaitableTimer(timer.0, &deadline, 0, std::ptr::null_mut(), std::ptr::null_mut(), 0) == 0 {
                    // (Ne devrait pas arriver : la minuterie est à nous.) Le fil des scripts garde l'attente de sa
                    // file ; le métronome ne fait plus rien.
                    tracing::warn!("{}", macca_locales::say("metronome_stopped", &[]));
                    return;
                }
                WaitForMultipleObjects(2, objects.as_ptr(), 0, WITHOUT_END);
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use std::sync::mpsc::channel;

        use super::*;

        /// La part du temps que d'autres programmes prennent à un fil qui ne s'arrête jamais : les trous entre deux lectures de l'heure.
        fn taken_by_others() -> f64 {
            let start = Instant::now();
            let (mut last, mut holes) = (start, Duration::ZERO);
            while last - start < Duration::from_millis(400) {
                let now = Instant::now();
                if now - last > Duration::from_micros(200) {
                    holes += now - last;
                }
                last = now;
            }
            holes.as_secs_f64() / (last - start).as_secs_f64()
        }

        /// Jamais avant l'heure ; une heure avancée en route passe d'abord ; il s'arrête avec son dernier propriétaire.
        #[test]
        fn metronome_wakes_at_time() {
            let (send, inputs) = channel();
            let m = Metronome::launch(send, Duration::from_millis(12)).expect("minuterie à haute résolution");
            // En boucle active toute l'attente : la médiane, bien sous la milliseconde. Un PC plein d'autres travaux la retarde aussi : trois séries au plus, une vraie lenteur les rate toutes.
            let series = || {
                let mut delays = Vec::new();
                for _ in 0..20 {
                    let time = Instant::now() + Duration::from_millis(7);
                    m.request(time, time);
                    assert!(matches!(inputs.recv_timeout(Duration::from_secs(5)), Ok(Input::Time)));
                    let now = Instant::now();
                    assert!(now >= time, "réveillé avant l'heure");
                    delays.push(now - time);
                }
                delays.sort();
                delays[10]
            };
            let medians: Vec<Duration> = (0..3).map(|_| series()).take_while(|d| *d >= Duration::from_millis(1)).collect();
            if medians.len() == 3 {
                let taken = taken_by_others();
                assert!(taken > 0.1, "{medians:?}, le PC ne prend pourtant que {:.0} % de notre temps", taken * 100.0);
                eprintln!("justesse non jugée, {medians:?} : le PC prend {:.0} % de notre temps", taken * 100.0);
            }
            // Une heure lointaine, puis une plus proche : la proche est servie.
            m.request(Instant::now() + Duration::from_secs(60), Instant::now() + Duration::from_secs(120));
            let near = Instant::now() + Duration::from_millis(5);
            m.request(near, near + Duration::from_secs(1));
            assert!(matches!(inputs.recv_timeout(Duration::from_secs(5)), Ok(Input::Time)));
            assert!(Instant::now() >= near);
            // La fin : le fil s'arrête et lâche la file.
            drop(m);
            assert!(inputs.recv_timeout(Duration::from_secs(5)).is_err());
        }

        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentProcess() -> Handle;
            fn QueryProcessCycleTime(process: Handle, cycles: *mut u64) -> i32;
        }

        /// La justesse du métronome et son coût, sur une grille de 20 ms, selon la boucle active :
        /// `cargo test --release -p macca-server metronome_measure -- --ignored --nocapture`.
        #[test]
        #[ignore = "mesure"]
        fn metronome_measure() {
            let frequency = {
                // SAFETY: l'instruction lit le compteur du processeur, sans effet.
                let a = unsafe { core::arch::x86_64::_rdtsc() };
                std::thread::sleep(Duration::from_millis(200));
                // SAFETY: comme plus haut.
                let b = unsafe { core::arch::x86_64::_rdtsc() };
                (b - a) as f64 / 0.2
            };
            let cycles = || {
                let mut c = 0u64;
                // SAFETY: la pseudo-poignée du processus courant ; un entier en sortie.
                unsafe { QueryProcessCycleTime(GetCurrentProcess(), &mut c) };
                c
            };
            for active_ms in [0u64, 1, 3, 5, 10] {
                let (send, inputs) = channel();
                let m = Metronome::launch(send, Duration::from_millis(active_ms)).expect("minuterie");
                let departure = Instant::now();
                let before = cycles();
                let mut delays = Vec::new();
                for k in 1..=250u64 {
                    let time = departure + Duration::from_millis(20 * k);
                    m.request(time, time);
                    assert!(matches!(inputs.recv(), Ok(Input::Time)));
                    delays.push(Instant::now().saturating_duration_since(time));
                }
                let duration = departure.elapsed().as_secs_f64();
                let cpu = (cycles() - before) as f64 / frequency / duration * 100.0;
                delays.sort();
                let q = |p: f64| delays[((delays.len() - 1) as f64 * p) as usize].as_secs_f64() * 1000.0;
                println!(
                    "métronome, boucle active {active_ms} ms : retard p50 {:.3} ms, p90 {:.3} ms, p99 {:.3} ms, max {:.3} \
                     ms ; processus {cpu:.1} % d'un cœur",
                    q(0.5),
                    q(0.9),
                    q(0.99),
                    q(1.0)
                );
            }
        }
    }
}
