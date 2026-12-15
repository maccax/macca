//! Le coût du pont pour les marionnettes, par image : le temps passé et les natives appelées, au journal toutes les
//! 5 s. Une lecture d'horloge et un compteur par appel, rien de plus.

use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

/// Les natives appelées par le pont pour les marionnettes, et les lectures de la mémoire du jeu : comptées par l'accès au jeu.
pub static CALLS: AtomicU64 = AtomicU64::new(0);
pub static READS: AtomicU64 = AtomicU64::new(0);

/// D'où viennent les comptes, et le relevé par native, quand l'accès au jeu est une DLL à part.
pub(crate) static OTHER_SIDE: OnceLock<(fn() -> (u64, u64), fn(u64))> = OnceLock::new();

/// Les natives appelées et les lectures faites jusqu'ici.
pub fn counts() -> (u64, u64) {
    OTHER_SIDE.get().map_or_else(own_counts, |(counts, _)| counts())
}

/// Celles de ce côté-ci.
pub fn own_counts() -> (u64, u64) {
    (CALLS.load(Relaxed), READS.load(Relaxed))
}

const PERIOD_S: u64 = 5;

/// Par poste : le temps (ns), les natives et les lectures de mémoire depuis le dernier relevé.
static SECTIONS: Mutex<Vec<(&'static str, u64, u64, u64)>> = Mutex::new(Vec::new());
/// De même, pour l'image en cours ; et la pire depuis le dernier relevé.
static FRAME: Mutex<Vec<(&'static str, u64, u64, u64)>> = Mutex::new(Vec::new());
static WORST: Mutex<String> = Mutex::new(String::new());

/// `MACCA_COST=1` : le relevé détaillé, par poste et par native.
pub fn detailed() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("MACCA_COST").is_some())
}

/// Le temps d'un poste, jusqu'à la fin de la portée de ce qui est rendu.
pub struct Section(Option<(&'static str, Instant, u64, u64)>);

pub fn section(name: &'static str) -> Section {
    Section(detailed().then(|| {
        let (calls, reads) = counts();
        (name, Instant::now(), calls, reads)
    }))
}

impl Drop for Section {
    fn drop(&mut self) {
        let Some((name, start, calls, reads)) = self.0 else { return };
        let (calls_now, reads_now) = counts();
        let (ns, calls, reads) = (start.elapsed().as_nanos() as u64, calls_now.wrapping_sub(calls), reads_now.wrapping_sub(reads));
        for all in [&SECTIONS, &FRAME] {
            let mut all = all.lock().unwrap_or_else(|e| e.into_inner());
            match all.iter_mut().find(|s| s.0 == name) {
                Some(s) => (s.1, s.2, s.3) = (s.1 + ns, s.2 + calls, s.3 + reads),
                None => all.push((name, ns, calls, reads)),
            }
        }
    }
}

/// L'image finit : si c'est la pire, ce qui l'a faite.
fn close_frame(worst: bool) {
    let mut s = std::mem::take(&mut *FRAME.lock().unwrap_or_else(|e| e.into_inner()));
    if worst {
        s.sort_by_key(|s| std::cmp::Reverse(s.1));
        let line: Vec<String> = s.iter().take(8).map(|(name, ns, calls, reads)| format!("{name} {} µs ({calls} natives, {reads} lectures)", ns / 1000)).collect();
        *WORST.lock().unwrap_or_else(|e| e.into_inner()) = line.join(", ");
    }
}

/// Par native, sous le nom que lui donne l'accès au jeu : (appels, ns).
static NATIVES: Mutex<Vec<(u32, u64, u64)>> = Mutex::new(Vec::new());
static NAME_OF: OnceLock<fn(u32) -> String> = OnceLock::new();

/// Un appel de la native `key` ; `name` la dit au journal.
pub fn native(key: u32, ns: u64, name: fn(u32) -> String) {
    NAME_OF.get_or_init(|| name);
    let mut all = NATIVES.lock().unwrap_or_else(|e| e.into_inner());
    match all.iter_mut().find(|n| n.0 == key) {
        Some(n) => (n.1, n.2) = (n.1 + 1, n.2 + ns),
        None => all.push((key, 1, ns)),
    }
}

/// Les seize natives les plus coûteuses depuis le dernier relevé.
pub fn report_natives(frames: u64) {
    let mut n = std::mem::take(&mut *NATIVES.lock().unwrap_or_else(|e| e.into_inner()));
    let Some(name) = NAME_OF.get() else { return };
    n.sort_by_key(|n| std::cmp::Reverse(n.2));
    let line: Vec<String> = n.iter().take(16).map(|(key, calls, ns)| format!("{} {:.0} µs ({:.1} × {:.1})", name(*key), *ns as f64 / 1000.0 / frames as f64, *calls as f64 / frames as f64, *ns as f64 / 1000.0 / *calls as f64)).collect();
    tracing::info!(target: "macca_bridge", "coût par native et par image : {}", line.join(", "));
}

fn report_details(frames: u64) {
    let mut s = std::mem::take(&mut *SECTIONS.lock().unwrap_or_else(|e| e.into_inner()));
    s.sort_by_key(|s| std::cmp::Reverse(s.1));
    let line: Vec<String> = s.iter().map(|(name, ns, calls, reads)| format!("{name} {:.0} µs ({:.1} natives, {:.0} lectures)", *ns as f64 / 1000.0 / frames as f64, *calls as f64 / frames as f64, *reads as f64 / frames as f64)).collect();
    tracing::info!(target: "macca_bridge", "coût par poste et par image : {}", line.join(", "));
    match OTHER_SIDE.get() {
        Some((_, report)) => report(frames),
        None => report_natives(frames),
    }
}

#[derive(Default)]
struct Totals {
    since: Option<Instant>,
    frames: u64,
    total_us: u64,
    max_us: u64,
    calls: u64,
    max_calls: u64,
}

/// Le relevé d'un passage par image (le rejeu, le réseau, le miroir).
pub struct Meter {
    what: &'static str,
    totals: Mutex<Totals>,
}

impl Meter {
    pub const fn new(what: &'static str) -> Meter {
        Meter {
            what,
            totals: Mutex::new(Totals { since: None, frames: 0, total_us: 0, max_us: 0, calls: 0, max_calls: 0 }),
        }
    }

    /// Mesure jusqu'à la fin de la portée de ce qui est rendu.
    pub fn pass(&'static self) -> Pass {
        Pass { meter: self, start: Instant::now(), calls: counts().0 }
    }

    fn record(&self, us: u64, calls: u64) {
        let mut t = self.totals.lock().unwrap_or_else(|e| e.into_inner());
        let since = *t.since.get_or_insert_with(Instant::now);
        if detailed() {
            close_frame(us > t.max_us);
        }
        t.frames += 1;
        t.total_us += us;
        t.max_us = t.max_us.max(us);
        t.calls += calls;
        t.max_calls = t.max_calls.max(calls);
        if since.elapsed().as_secs() >= PERIOD_S {
            let n = t.frames.max(1);
            tracing::info!(
                target: "macca_bridge",
                "marionnettes ({}) : par image {} µs en moyenne, {} µs au plus ; {} natives en moyenne, {} au plus ; {} images",
                self.what, t.total_us / n, t.max_us, t.calls / n, t.max_calls, t.frames
            );
            if detailed() {
                report_details(n);
                tracing::info!(target: "macca_bridge", "la pire image ({} µs) : {}", t.max_us, std::mem::take(&mut *WORST.lock().unwrap_or_else(|e| e.into_inner())));
            }
            *t = Totals { since: Some(Instant::now()), ..Totals::default() };
        }
    }
}

pub struct Pass {
    meter: &'static Meter,
    start: Instant,
    calls: u64,
}

impl Drop for Pass {
    fn drop(&mut self) {
        let us = self.start.elapsed().as_micros() as u64;
        self.meter.record(us, counts().0.wrapping_sub(self.calls));
    }
}
