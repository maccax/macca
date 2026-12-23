//! Où en est le départ, de 0 à 1 : le temps passé, rapporté à ce que prennent les derniers départs de ce PC. Le jeu ne dit rien
//! de son avancée, et ses étapes arrivent presque toutes à la fin : la barre restait à 33 % pendant tout le chargement.

use std::path::Path;

/// Sans départ connu : à peu près la médiane de nos départs d'essai. Les cinq derniers prévoient le suivant à 10 % près ; la durée du seul démarrage du jeu ne fait pas mieux.
const UNKNOWN_MS: u64 = 60_000;
const SHORTEST_MS: u64 = 10_000;
const LONGEST_MS: u64 = 600_000;
const KEPT: usize = 5;

fn read(file: &Path) -> Vec<u64> {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    text.lines().filter_map(|l| l.trim().parse().ok()).filter(|t| (SHORTEST_MS..=LONGEST_MS).contains(t)).collect()
}

/// La durée attendue : la médiane des derniers départs.
pub fn expected(file: &Path) -> u64 {
    let mut times = read(file);
    times.sort_unstable();
    times.get(times.len() / 2).copied().unwrap_or(UNKNOWN_MS)
}

/// Ce départ a pris `ms` : gardé avec les quatre d'avant.
pub fn note(file: &Path, ms: u64) -> std::io::Result<()> {
    let mut times = read(file);
    times.push(ms.clamp(SHORTEST_MS, LONGEST_MS));
    let last = &times[times.len().saturating_sub(KEPT)..];
    crate::multiplayer::write_then_rename(file, &last.iter().map(|t| format!("{t}\n")).collect::<String>())
}

/// Au rythme attendu jusqu'à 85 %, puis de plus en plus lentement, sans jamais s'arrêter ni finir. Un téléchargement (reçu, total) en retard la retient.
pub fn fraction(elapsed_ms: u64, expected_ms: u64, download: Option<(u64, u64)>) -> f32 {
    let x = elapsed_ms as f32 / expected_ms.max(1) as f32;
    let by_time = if x < 1.0 { 0.85 * x } else { 0.85 + 0.14 * (1.0 - (-1.2 * (x - 1.0)).exp()) };
    match download {
        Some((received, total)) if received < total => by_time.min(0.05 + 0.8 * received as f32 / total as f32),
        _ => by_time,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_never_stops_nor_ends() {
        let at = |ms| fraction(ms, 60_000, None);
        assert_eq!(at(0), 0.0);
        assert!((at(30_000) - 0.425).abs() < 0.001 && (at(60_000) - 0.85).abs() < 0.001);
        // Un départ quatre fois plus long que d'habitude avance encore.
        let all: Vec<f32> = (0..=240).map(|s| at(s * 1000)).collect();
        assert!(all.windows(2).all(|w| w[1] > w[0]) && all[240] < 0.99, "{all:?}");
    }

    #[test]
    fn a_late_download_holds_the_bar() {
        assert!((fraction(60_000, 60_000, Some((50, 100))) - 0.45).abs() < 0.001);
        assert!((fraction(60_000, 60_000, Some((100, 100))) - 0.85).abs() < 0.001);
        // En avance sur le jeu, il ne la pousse pas.
        assert!((fraction(6_000, 60_000, Some((90, 100))) - 0.085).abs() < 0.001);
    }

    #[test]
    fn the_pace_is_the_one_of_the_last_starts() {
        let file = std::env::temp_dir().join(format!("macca-start-times-{}.txt", std::process::id()));
        let _ = std::fs::remove_file(&file);
        assert_eq!(expected(&file), UNKNOWN_MS);
        for ms in [150_000, 50_000, 52_000, 48_000, 400_000, 51_000, 3] {
            note(&file, ms).unwrap();
        }
        // Les cinq derniers : 52, 48, 400, 51, et 3 ms ramenés à 10 s. Un départ très long ne change pas le rythme.
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "52000\n48000\n400000\n51000\n10000\n");
        assert_eq!(expected(&file), 51_000);
        std::fs::write(&file, "abc\n99999999999\n\n").unwrap();
        assert_eq!(expected(&file), UNKNOWN_MS);
        let _ = std::fs::remove_file(&file);
    }
}
