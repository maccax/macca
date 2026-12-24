//! Des entrées aléatoires et abîmées sur un décodeur d'octets quelconque (`FnMut(&[u8]) -> bool`, vrai si accepté) :
//! ni panique, ni durée sans borne, ni mémoire démesurée par octet. Une entrée qui bloque arrête le programme d'essai
//! après [`Setting::blocking`] en l'écrivant : une attente sans fin vaut un échec, avec de quoi la refaire.

use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::random::Random;
use crate::memory;

#[derive(Clone, Debug)]
pub struct Setting {
    pub seed: u64,
    pub rounds: usize,
    /// La taille d'une entrée tirée au hasard, au plus (les entrées agrandies vont jusqu'à seize fois plus).
    pub max_size: usize,
    /// Au-delà, une entrée est notée trop lente.
    pub max_duration: Duration,
    /// Au-delà, une entrée bloque : le programme d'essai s'arrête en l'écrivant.
    pub blocking: Duration,
    /// La mémoire tenue pour une entrée, au plus : `per_byte` fois sa taille, plus `margin` (mesurée seulement si le
    /// compteur de [`memory`] est l'allocateur du programme).
    pub per_byte: usize,
    pub margin: usize,
    /// Pour une longue épreuve (« une heure d'entrées aléatoires ») : on s'arrête là, même avant `rounds`.
    pub total_duration: Option<Duration>,
}

/// `MACCA_TEST_SLOW` : combien de fois plus de temps laisser aux essais, sur une machine lente ou chargée (1 sinon).
fn slowness() -> u32 {
    std::env::var("MACCA_TEST_SLOW").ok().and_then(|v| v.parse().ok()).filter(|&n| n > 0).unwrap_or(1)
}

impl Default for Setting {
    fn default() -> Setting {
        Setting {
            seed: 1,
            rounds: 10_000,
            max_size: 256,
            max_duration: Duration::from_millis(100) * slowness(),
            blocking: Duration::from_secs(30),
            per_byte: 64,
            margin: 64 << 10,
            total_duration: None,
        }
    }
}

/// Ce que l'épreuve a vu. Les entrées fautives sont gardées (les huit premières de chaque genre).
#[derive(Debug, Default)]
pub struct Summary {
    pub inputs: usize,
    pub accepted: usize,
    pub panics: Vec<Vec<u8>>,
    pub slow: Vec<(Vec<u8>, Duration)>,
    pub oversized: Vec<(Vec<u8>, usize)>,
    pub slow_more: Duration,
    /// La plus grosse mémoire tenue pour une entrée, et la taille de cette entrée.
    pub greedy_more: (usize, usize),
    pub memory_measured: bool,
}

/// Une entrée en hexadécimal, coupée à 256 octets.
pub fn hex(o: &[u8]) -> String {
    let mut s: String = o.iter().take(256).map(|x| format!("{x:02x}")).collect();
    if o.len() > 256 {
        s.push_str(&format!("… ({} octets)", o.len()));
    }
    s
}

impl Summary {
    /// Échoue (panique) si une entrée a paniqué, traîné ou tenu trop de mémoire, en écrivant la première de chaque genre.
    pub fn verify(&self, name: &str) {
        let mut faults = Vec::new();
        if let Some(e) = self.panics.first() {
            faults.push(format!("{} panique(s), la première sur {}", self.panics.len(), hex(e)));
        }
        if let Some((e, d)) = self.slow.first() {
            faults.push(format!("{} entrée(s) lente(s), la première en {d:?} : {}", self.slow.len(), hex(e)));
        }
        if let Some((e, m)) = self.oversized.first() {
            faults.push(format!(
                "{} entrée(s) démesurée(s), la première tient {m} octets pour {} lus : {}",
                self.oversized.len(),
                e.len(),
                hex(e)
            ));
        }
        assert!(faults.is_empty(), "{name} : {}", faults.join(" ; "));
    }
}

const INTERESTING: [u8; 12] = [0x00, 0x01, 0x7f, 0x80, 0xff, 0xfe, 0xc0, 0xc1, 0xdc, 0xdd, 0xdf, b'"'];

/// Abîme une entrée.
pub fn mutate(a: &mut Random, mut o: Vec<u8>, max_size: usize) -> Vec<u8> {
    for _ in 0..1 + a.under(4) {
        match a.under(8) {
            0 if !o.is_empty() => {
                let i = a.under(o.len());
                o[i] ^= 1 << a.under(8);
            }
            1 if !o.is_empty() => {
                let n = a.under(o.len());
                o.truncate(n);
            }
            2 => {
                let i = a.under(o.len() + 1);
                let x = a.next_u64() as u8;
                o.insert(i, x);
            }
            3 if !o.is_empty() => {
                let i = a.under(o.len());
                o[i] = *a.among(&INTERESTING);
            }
            4 if o.len() >= 2 && o.len() < max_size * 4 => {
                let i = a.under(o.len());
                let j = i + a.under(o.len() - i);
                let chunk = o[i..j].to_vec();
                let k = a.under(o.len() + 1);
                o.splice(k..k, chunk);
            }
            5 if o.len() >= 4 => {
                // Une longueur gonflée, en gros ou en petit boutiste, sur deux ou quatre octets.
                let large: [u32; 6] = [0xffff_ffff, 0x7fff_ffff, 0x8000_0000, 0x0001_0000, 0xffff, o.len() as u32 + 1];
                let v = *a.among(&large);
                let i = a.under(o.len() - 3);
                let bytes = if a.on(2) { v.to_be_bytes() } else { v.to_le_bytes() };
                let n = if a.on(2) { 2 } else { 4 };
                o[i..i + n].copy_from_slice(&bytes[4 - n..]);
            }
            6 if !o.is_empty() => {
                let i = a.under(o.len());
                o.remove(i);
            }
            _ => {
                let i = a.under(o.len() + 1);
                o.splice(i..i, [0xff, 0xff, 0xff, 0xff]);
            }
        }
    }
    o
}

/// L'entrée du tour `round`.
fn draw(a: &mut Random, corpus: &[Vec<u8>], max_size: usize, round: usize) -> Vec<u8> {
    if corpus.is_empty() || round.is_multiple_of(5) {
        let n = a.under(max_size + 1);
        return a.bytes(n);
    }
    match round % 5 {
        1 | 2 => {
            let base = a.among(corpus).clone();
            mutate(a, base, max_size)
        }
        3 => {
            let mut o = a.among(corpus).clone();
            o.extend_from_slice(a.among(corpus));
            mutate(a, o, max_size)
        }
        _ => {
            // Agrandie : une entrée recopiée jusqu'à seize fois la taille de tirage.
            let base = a.among(corpus).clone();
            let mut o = Vec::new();
            while o.len() < max_size * 16 && !base.is_empty() {
                o.extend_from_slice(&base);
            }
            mutate(a, o, max_size * 16)
        }
    }
}

/// L'épreuve : `setting.rounds` entrées passées à `decode`.
pub fn test(setting: &Setting, corpus: &[Vec<u8>], mut decode: impl FnMut(&[u8]) -> bool) -> Summary {
    let mut a = Random::new(setting.seed);
    let mut b = Summary { memory_measured: memory::pose(), ..Summary::default() };
    let start = Instant::now();
    // `MACCA_STRESS_TRACE` : chaque entrée est écrite avant d'être lue, en entier, pour retrouver celle qui fait tomber
    // le processus (une violation d'accès ne se rattrape pas).
    let tracer = std::env::var_os("MACCA_STRESS_TRACE").is_some();
    // La veille : si une entrée dépasse le blocage, elle est écrite et le programme d'essai s'arrête.
    let in_progress: Arc<Mutex<Vec<u8>>> = Arc::default();
    let from = Arc::new(AtomicU64::new(0));
    let finished = Arc::new(AtomicBool::new(false));
    let watch = {
        let (in_progress, from, finished, blocking) = (in_progress.clone(), from.clone(), finished.clone(), setting.blocking);
        std::thread::spawn(move || {
            while !finished.load(Relaxed) {
                std::thread::sleep(Duration::from_millis(50));
                let t = from.load(Relaxed);
                if t != 0 && start.elapsed().as_micros() as u64 > t + blocking.as_micros() as u64 {
                    let input = in_progress.lock().map(|e| hex(&e)).unwrap_or_default();
                    eprintln!("épreuve bloquée plus de {blocking:?} sur l'entrée {input}");
                    std::process::abort();
                }
            }
        })
    };
    for round in 0..setting.rounds {
        if setting.total_duration.is_some_and(|d| start.elapsed() > d) {
            break;
        }
        let input = draw(&mut a, corpus, setting.max_size, round);
        if tracer {
            let hex: String = input.iter().map(|x| format!("{x:02x}")).collect();
            eprintln!("entrée {round} : {hex}");
        }
        if let Ok(mut e) = in_progress.lock() {
            e.clone_from(&input);
        }
        from.store((start.elapsed().as_micros() as u64).max(1), Relaxed);
        let t = Instant::now();
        let (result, peak) = memory::measure(|| std::panic::catch_unwind(AssertUnwindSafe(|| decode(&input))));
        let mut duration = t.elapsed();
        // Un PC plein fait attendre n'importe quelle entrée : une lente se refait deux fois, et son meilleur temps compte.
        for _ in 0..2 {
            if duration > setting.max_duration {
                let again = Instant::now();
                let _ = std::panic::catch_unwind(AssertUnwindSafe(|| decode(&input)));
                duration = duration.min(again.elapsed());
            }
        }
        from.store(0, Relaxed);
        b.inputs += 1;
        match result {
            Ok(true) => b.accepted += 1,
            Ok(false) => {}
            Err(_) => {
                if b.panics.len() < 8 {
                    b.panics.push(input.clone());
                }
            }
        }
        b.slow_more = b.slow_more.max(duration);
        if duration > setting.max_duration && b.slow.len() < 8 {
            b.slow.push((input.clone(), duration));
        }
        if peak > b.greedy_more.0 {
            b.greedy_more = (peak, input.len());
        }
        if peak > input.len().saturating_mul(setting.per_byte).saturating_add(setting.margin) && b.oversized.len() < 8 {
            b.oversized.push((input, peak));
        }
    }
    finished.store(true, Relaxed);
    let _ = watch.join();
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutations_bounded_remain_and_vary() {
        let mut a = Random::new(3);
        let base = vec![0x92, 0x01, 0xa1, b'a'];
        let mut different = 0;
        for _ in 0..2000 {
            let o = mutate(&mut a, base.clone(), 64);
            assert!(o.len() <= 64 * 8 + 32, "{}", o.len());
            different += usize::from(o != base);
        }
        assert!(different > 1500);
    }

    #[test]
    fn panic_and_slowness_are_recorded() {
        let r = Setting { rounds: 200, max_duration: Duration::from_millis(10), ..Setting::default() };
        let mut slow = std::collections::HashSet::new();
        let b = test(&r, &[vec![1, 2, 3]], |o| {
            if o.first() == Some(&0xff) {
                panic!("essai : panique voulue");
            }
            if o.len() == 7 {
                slow.insert(o.to_vec());
                std::thread::sleep(Duration::from_millis(20));
            }
            true
        });
        assert_eq!(b.inputs, 200);
        assert!(!b.panics.is_empty() && b.panics.iter().all(|e| e[0] == 0xff));
        assert!(!slow.is_empty() && b.slow.len() >= slow.len().min(8), "{} lentes relevées sur {}", b.slow.len(), slow.len());
        let failure = std::panic::catch_unwind(|| b.verify("essai"));
        assert!(failure.is_err());
    }
}
