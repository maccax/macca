//! La voix : chaque réplique que le jeu lance (un passant salué, une menace, un juron), avec sa voix, son nom et la prise
//! choisie. Les miennes partent aux autres, dont la marionnette dit la même, lèvres comprises ; elle se tait d'elle-même.

use std::sync::{Mutex, OnceLock};

use super::game::{self, Ref};
pub use super::game::heard::Line;

/// `MACCA_SPEECH_BENCH=<nom de réplique, en nombre>` : toutes les 7 s, je la dis.
pub fn bench(me: Ref, now_ms: u64) {
    static LINE: OnceLock<Vec<u32>> = OnceLock::new();
    static NEXT: Mutex<(u64, usize)> = Mutex::new((0, 0));
    let lines = LINE.get_or_init(|| std::env::var("MACCA_SPEECH_BENCH").unwrap_or_default().split(';').filter_map(|v| v.trim().parse().ok()).collect());
    if lines.is_empty() {
        return;
    }
    let mut next = NEXT.lock().unwrap_or_else(|e| e.into_inner());
    if now_ms >= next.0 {
        let line = lines[next.1 % lines.len()];
        *next = (now_ms + 7000, next.1 + 1);
        let taken = game::say(me, Line { voice: 0, line, take: 0 });
        tracing::info!(target: "macca_bridge", "voix : je dis {line:#x}, pris : {taken}");
    }
}
