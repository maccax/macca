//! Les programmes du jeu coupés à la demande des ressources (`SetGameScriptEnabled`) : leur union va au jeu, et l'arrêt d'une ressource
//! rend les siens.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use crate::game::programs::{self, CHECKED, MAX, NEEDED};

/// Par ressource, ceux qu'elle coupe.
static CUT: Mutex<BTreeMap<String, BTreeSet<u32>>> = Mutex::new(BTreeMap::new());

/// `exploration` : un serveur de développement sur ce PC peut essayer les autres, sauf les indispensables.
pub fn set(resource: &str, program: u32, enabled: bool, exploration: bool) -> Result<(), String> {
    if !enabled {
        allowed(program, exploration)?;
    }
    let mut cut = CUT.lock().unwrap_or_else(|e| e.into_inner());
    if enabled {
        if let Some(mine) = cut.get_mut(resource) {
            mine.remove(&program);
        }
    } else {
        let all = union(&cut);
        if all.len() >= MAX && !all.contains(&program) {
            return Err(format!("{MAX} programs are already turned off"));
        }
        cut.entry(resource.to_owned()).or_default().insert(program);
    }
    cut.retain(|_, programs| !programs.is_empty());
    if programs::cut(&union(&cut)) { Ok(()) } else { Err("not available in the running version of the game".into()) }
}

fn allowed(program: u32, exploration: bool) -> Result<(), String> {
    if NEEDED.contains(&program) {
        return Err(format!("the game needs {program:#010x}: it cannot be turned off"));
    }
    if program == 0 || !(exploration || CHECKED.contains(&program)) {
        return Err(format!("{program:#010x} has not been checked: turning it off could stop the game. Checked so far: {CHECKED:#010x?}"));
    }
    Ok(())
}

/// La ressource s'arrête : ses programmes reprennent, sauf ceux qu'une autre coupe aussi.
pub fn release(resource: &str) {
    let mut cut = CUT.lock().unwrap_or_else(|e| e.into_inner());
    if cut.remove(resource).is_some() {
        programs::cut(&union(&cut));
    }
}

fn union(cut: &BTreeMap<String, BTreeSet<u32>>) -> Vec<u32> {
    cut.values().flatten().copied().collect::<BTreeSet<_>>().into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_checked_scripts_can_be_turned_off() {
        assert!(allowed(CHECKED[0], false).is_ok());
        assert!(allowed(0xbab1_b2fb, false).is_err(), "pas vérifié : le jeu pourrait s'arrêter");
        assert!(allowed(0xbab1_b2fb, true).is_ok(), "en développement seulement");
        assert!(allowed(0, true).is_err());
        assert!(NEEDED.iter().all(|&p| allowed(p, true).is_err()));
    }
}
