//! Les explosions : chacune de celles que le jeu accepte, quelle que soit son origine (une grenade, un cocktail, une roquette,
//! une voiture). Les miennes partent aux autres, qui les refont au nom de ma marionnette : chacun compte les dégâts de ce qui est
//! à lui (son joueur, ses voitures, ses passants), et les feux d'un cocktail prennent d'eux-mêmes.

use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};

use super::game::{self, Ref};
pub use super::game::heard::Blast;
use super::game::heard::BLASTS;

/// Celles que j'ai refaites : elles repassent par l'accroche, et ne sont pas à redire.
static REPLAYED: Mutex<VecDeque<(u32, [f32; 3])>> = Mutex::new(VecDeque::new());

/// Celles d'après `since_ms`, sans celles que j'ai refaites, et l'heure où reprendre.
pub fn after(since_ms: u64) -> (Vec<Blast>, u64) {
    let (mut new, last) = BLASTS.after(since_ms);
    let mut replayed = REPLAYED.lock().unwrap_or_else(|e| e.into_inner());
    new.retain(|b| match replayed.iter().position(|(kind, at)| *kind == b.kind && distance(*at, b.at) < 0.5) {
        Some(i) => {
            replayed.remove(i);
            false
        }
        None => true,
    });
    (new, last)
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}

/// Une explosion vient d'avoir lieu ici : ce que perd une marionnette à côté se compte chez son joueur.
const BLAST_M: f32 = 25.0;
const BLAST_MS: u64 = 600;
pub fn near(at: [f32; 3]) -> bool {
    BLASTS.any(BLAST_MS, |b| distance(b.at, at) < BLAST_M)
}

/// La même, déjà arrivée ici d'elle-même (un bidon touché par la première) : elle n'est pas refaite.
const SAME_M: f32 = 2.5;
const SAME_MS: u64 = 900;

/// L'explosion d'un autre joueur, refaite ici à son nom.
pub fn replay(owner: Option<Ref>, kind: u32, at: [f32; 3], power: f32) {
    if BLASTS.any(SAME_MS, |b| b.kind == kind && distance(b.at, at) < SAME_M) {
        return;
    }
    tracing::info!(target: "macca_bridge", "marionnettes : son explosion (genre {kind}, puissance {power:.2}) en {at:.1?}");
    let mut replayed = REPLAYED.lock().unwrap_or_else(|e| e.into_inner());
    replayed.push_back((kind, at));
    if replayed.len() > 16 {
        replayed.pop_front();
    }
    drop(replayed);
    game::explode(owner, at, kind, power);
}

/// `MACCA_BLAST_BENCH=<genre;droite;devant>` : toutes les 8 s, une explosion de moi à cet endroit vu du champ.
pub fn bench(me: Ref, now_ms: u64) {
    static SETTING: OnceLock<Option<[f32; 3]>> = OnceLock::new();
    static NEXT: Mutex<u64> = Mutex::new(0);
    let wanted = SETTING.get_or_init(|| {
        let v = std::env::var("MACCA_BLAST_BENCH").ok()?;
        let n: Vec<f32> = v.split(';').filter_map(|x| x.trim().parse().ok()).collect();
        n.try_into().ok()
    });
    let (Some([kind, x, y]), Some(at)) = (wanted, game::coords(me)) else { return };
    let mut next = NEXT.lock().unwrap_or_else(|e| e.into_inner());
    if *next == 0 {
        *next = now_ms + 8000;
    } else if now_ms >= *next {
        *next = now_ms + 8000;
        tracing::info!(target: "macca_bridge", "explosions : la mienne, genre {kind}, santé {:?}", game::health(me));
        game::explode(Some(me), [at[0] + x, at[1] + y, at[2] - 0.8], *kind as u32, 1.0);
    }
}
