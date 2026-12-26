//! L'horloge de Windows, qui ne réveille un programme que toutes les quinze millisecondes, rendue fine le temps d'un envoi.
//!
//! QUIC étale ce qu'il envoie par rafales de dix paquets, et attend entre deux : une rafale par réveil, c'était un mébioctet par seconde au plus vers un joueur, quoi que porte sa ligne
//! (mesuré le 26/12/2026, `what_a_far_player_waits`). La garder coûte à tout le PC : elle n'est tenue que tant que des fichiers partent. Linux se réveille déjà à la milliseconde.

/// Tant qu'elle vit, une attente de ce programme dure ce qu'elle doit, à la milliseconde.
pub(crate) struct Fine(());

impl Fine {
    pub(crate) fn hold() -> Fine {
        // SAFETY: sans pointeur ; rendue par `drop`, à la même valeur. Windows compte les demandes.
        #[cfg(windows)]
        unsafe {
            timeBeginPeriod(1);
        }
        Fine(())
    }
}

impl Drop for Fine {
    fn drop(&mut self) {
        // SAFETY: rend ce que `hold` a demandé.
        #[cfg(windows)]
        unsafe {
            timeEndPeriod(1);
        }
    }
}

#[cfg(windows)]
#[link(name = "winmm")]
unsafe extern "system" {
    fn timeBeginPeriod(ms: u32) -> u32;
    fn timeEndPeriod(ms: u32) -> u32;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    /// Vingt attentes d'une milliseconde : trois cents sans elle, une quarantaine avec. La meilleure de cinq fois, sur un PC chargé.
    #[test]
    fn a_short_wait_is_short() {
        let _fine = Fine::hold();
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
        let twenty = |_| {
            let since = Instant::now();
            runtime.block_on(async {
                for _ in 0..20 {
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
            });
            since.elapsed()
        };
        let best = (0..5).map(twenty).min().unwrap();
        assert!(best < Duration::from_millis(200), "{best:?}");
    }
}
