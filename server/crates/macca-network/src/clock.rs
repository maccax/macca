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

    /// Ce fil passe devant les autres : réveillé, il tourne aussitôt. Il finit avec son essai.
    #[cfg(windows)]
    fn go_first() {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentThread() -> isize;
            fn SetThreadPriority(thread: isize, priority: i32) -> i32;
        }
        const TIME_CRITICAL: i32 = 15;
        // SAFETY: le fil en cours, sans pointeur.
        assert!(unsafe { SetThreadPriority(GetCurrentThread(), TIME_CRITICAL) } != 0);
    }

    #[cfg(not(windows))]
    fn go_first() {}

    /// Vingt attentes d'une milliseconde : trois cents sans elle, une quarantaine avec. Sur un PC plein, un fil ordinaire attendait son tour de processeur, pas l'horloge : plus de cinq cents, dix secondes de suite
    /// (1/1/2027). Un trou reste possible : dix secondes pour réussir une fois.
    #[test]
    fn a_short_wait_is_short() {
        go_first();
        let _fine = Fine::hold();
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
        let twenty = |()| {
            let since = Instant::now();
            runtime.block_on(async {
                for _ in 0..20 {
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
            });
            since.elapsed()
        };
        let until = Instant::now() + Duration::from_secs(10);
        let mut best = twenty(());
        while best >= Duration::from_millis(200) && Instant::now() < until {
            best = best.min(twenty(()));
        }
        assert!(best < Duration::from_millis(200), "{best:?}");
    }
}
