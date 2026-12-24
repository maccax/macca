//! Le sol demandé devant un joueur qui roule vite (macca-game, `ground.rs`) : à quelle distance. Pour l'instant un réglage d'essai du serveur, à changer en cours de partie pour comparer :
//! `setr dev_groundAhead 100`, en mètres ; 0, ou rien, laisse faire le jeu.

use std::sync::Mutex;
use std::time::{Duration, Instant};

const AHEAD: &str = "dev_groundAhead";
const EVERY: Duration = Duration::from_secs(1);

/// À chaque image : le réglage, relu toutes les secondes.
pub fn turn() {
    static LAST: Mutex<(Option<Instant>, f32)> = Mutex::new((None, 0.0));
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if last.0.is_some_and(|at| at.elapsed() < EVERY) {
        return;
    }
    last.0 = Some(Instant::now());
    // Pas encore lisible (le verrou est pris) : la valeur d'avant.
    let metres = macca_resources::convar_client(AHEAD).map_or(last.1, |v| v.trim().parse().unwrap_or(0.0));
    if metres != last.1 {
        crate::game::ground::look_ahead(metres);
        tracing::info!(target: "macca_bridge", "sol : {metres} m demandés devant un joueur qui roule vite ({AHEAD})");
        last.1 = metres;
    }
}
