//! Ce que tout le programme prend à la machine.
use std::sync::OnceLock;
use std::time::{Duration, SystemTime};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Process {
    /// Tous ses fils ensemble, depuis son démarrage.
    pub cpu: Duration,
    pub memory: u64,
    /// En secondes depuis 1970.
    pub started: f64,
}

/// L'heure du premier appel, au démarrage du serveur.
pub fn started() -> f64 {
    static AT: OnceLock<f64> = OnceLock::new();
    *AT.get_or_init(|| SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64()))
}

pub fn read() -> Option<Process> {
    let (cpu, memory) = system()?;
    Some(Process { cpu, memory, started: started() })
}

#[cfg(windows)]
fn system() -> Option<(Duration, u64)> {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    const NONE: FILETIME = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut born, mut dead, mut kernel, mut user) = (NONE, NONE, NONE, NONE);
    let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    // SAFETY : que des entiers ; zéro est une valeur juste.
    let mut memory = PROCESS_MEMORY_COUNTERS { cb: size, ..unsafe { std::mem::zeroed() } };
    // SAFETY : ce programme lui-même, et des places de la bonne taille pour les réponses.
    let ok = unsafe { GetProcessTimes(GetCurrentProcess(), &mut born, &mut dead, &mut kernel, &mut user) != 0 && K32GetProcessMemoryInfo(GetCurrentProcess(), &mut memory, size) != 0 };
    let time = |t: FILETIME| (u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime)) * 100;
    ok.then(|| (Duration::from_nanos(time(kernel) + time(user)), memory.WorkingSetSize as u64))
}

#[cfg(unix)]
fn system() -> Option<(Duration, u64)> {
    // SAFETY : deux constantes du système, sans pointeur.
    let (ticks, page) = unsafe { (libc::sysconf(libc::_SC_CLK_TCK), libc::sysconf(libc::_SC_PAGESIZE)) };
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    let time = cpu_ticks(&stat)? as f64 / ticks.max(1) as f64;
    let pages: u64 = std::fs::read_to_string("/proc/self/statm").ok()?.split(' ').nth(1)?.parse().ok()?;
    Some((Duration::from_secs_f64(time), pages * page.max(0) as u64))
}

/// `utime` et `stime`, les 14e et 15e champs. Le deuxième est le nom du programme, entre parenthèses, où tout est permis : on compte après la dernière.
#[cfg(any(unix, test))]
fn cpu_ticks(stat: &str) -> Option<u64> {
    let mut fields = stat.rsplit_once(')')?.1.split_whitespace().skip(11);
    Some(fields.next()?.parse::<u64>().ok()? + fields.next()?.parse::<u64>().ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_program_measures_itself() {
        let before = read().unwrap();
        assert!(before.memory > 1 << 20 && before.started > 1.7e9, "{before:?}");
        let mut x = 0u64;
        let since = std::time::Instant::now();
        while since.elapsed() < Duration::from_millis(120) {
            x = std::hint::black_box(x.wrapping_mul(31).wrapping_add(7));
        }
        let after = read().unwrap();
        assert!(after.cpu > before.cpu && after.started == before.started, "{before:?} {after:?}");
        assert_eq!(cpu_ticks("4021 (mon (serveur) 1) S 1 4021 4021 0 -1 4194560 9 0 0 0 250 50 0 0 20 0 12 0 1 2 3"), Some(300));
    }
}
