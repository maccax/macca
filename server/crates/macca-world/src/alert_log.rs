//! Les alertes de la synchronisation au journal : une ligne par joueur et par motif toutes les
//! [`crate::Settings::log_period_us`] au plus. L'anti-triche ne fait que noter, sans expulsion.

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reason {
    /// Plus vite que le plafond, par rapport à la pose précédente.
    Speed,
    /// Un saut plus grand que le seuil de téléportation, trop vite.
    Teleport,
    /// Une pose datée trop loin dans le futur.
    Future,
    /// Une pose trop vieille.
    Stale,
    /// Une pose d'une entité que ce joueur ne simule pas.
    Owner,
    /// Un lot illisible.
    Batch,
    /// Une pose impossible (hors du monde, vitesse déclarée impossible).
    Impossible,
}

pub struct AlertLog {
    period_us: u64,
    /// (heure de la dernière ligne écrite, lignes tues depuis), par joueur et par motif.
    latest_ones: HashMap<(u32, Reason), (u64, u32)>,
    /// Les lignes écrites, pour les essais.
    pub lines: u64,
}

impl AlertLog {
    pub fn new(period_us: u64) -> AlertLog {
        AlertLog { period_us, latest_ones: HashMap::new(), lines: 0 }
    }

    /// Un avertissement si ce joueur n'en a pas eu pour ce motif depuis une période, sinon compté parmi les tues.
    pub fn note(&mut self, now_us: u64, player: u32, reason: Reason, text: impl FnOnce() -> String) -> bool {
        let killed = match self.latest_ones.get_mut(&(player, reason)) {
            Some((latest, killed)) if now_us.saturating_sub(*latest) < self.period_us => {
                *killed += 1;
                return false;
            }
            Some((_, killed)) => *killed,
            None => 0,
        };
        let text = text();
        if killed > 0 {
            tracing::warn!("{}", macca_locales::say("alert_more", &[&text, &killed]));
        } else {
            tracing::warn!("{text}");
        }
        self.latest_ones.insert((player, reason), (now_us, 0));
        self.lines += 1;
        true
    }

    /// Au départ du joueur.
    pub fn forget(&mut self, player: u32) {
        self.latest_ones.retain(|(j, _), _| *j != player);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_line_per_period_and_reason() {
        let mut j = AlertLog::new(10);
        assert!(j.note(0, 1, Reason::Speed, || "a".into()), "la première, même à l'heure 0");
        assert!(!j.note(5, 1, Reason::Speed, || unreachable!()));
        assert!(j.note(5, 1, Reason::Teleport, || "b".into()), "un autre motif");
        assert!(j.note(5, 2, Reason::Speed, || "c".into()), "un autre joueur");
        assert!(j.note(10, 1, Reason::Speed, || "d".into()), "une période plus tard");
        assert!(!j.note(19, 1, Reason::Speed, || unreachable!()));
        assert_eq!(j.lines, 4);
        j.forget(1);
        assert!(j.note(11, 1, Reason::Speed, || "e".into()), "oublié au départ");
    }
}
