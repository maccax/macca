//! Ce qui arrive aux joueurs d'un serveur, pour qui en tient l'histoire (la console web, `docs/contracts/console.md`) : une arrivée, un départ, ce que l'équipe ou un script a décidé. Une liste qu'on vide, pas un dernier état : deux
//! départs entre deux lectures y sont tous les deux.

use std::time::{SystemTime, UNIX_EPOCH};

/// Personne ne la vide depuis longtemps : le plus ancien se perd, et on dit combien.
const KEPT: usize = 4_096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decided {
    Warned,
    Kicked,
    Banned,
    Unbanned,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    /// `who` : son identifiant `macca:…`. Sans lui, personne ne le reconnaîtra la fois d'après.
    Joined { player: u32, name: String, who: Option<String> },
    Left { player: u32 },
    /// `who` : un identifiant ; `by` : la console, un administrateur, une ressource ; `until` : la fin d'un bannissement, comme [`Happened::at`], s'il en a une.
    Decided { what: Decided, who: String, name: String, by: String, reason: String, until: Option<u64> },
}

/// Son heure, en millisecondes depuis 1970.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Happened {
    pub at: u64,
    pub what: What,
}

#[derive(Clone, Debug, Default)]
pub struct Visits {
    pub list: Vec<Happened>,
    /// Ceux d'avant, perdus faute de lecteur.
    pub lost: u64,
}

impl Visits {
    pub(crate) fn push(&mut self, what: What) {
        let at = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        self.list.push(Happened { at, what });
        self.shorten();
    }

    /// À la suite de ce que l'autre porte déjà.
    pub(crate) fn append(&mut self, mut newer: Visits) {
        self.lost += newer.lost;
        self.list.append(&mut newer.list);
        self.shorten();
    }

    fn shorten(&mut self) {
        let over = self.list.len().saturating_sub(KEPT);
        self.list.drain(..over);
        self.lost += over as u64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_lost_until_nobody_reads_for_a_long_time() {
        let (mut engine, mut shared) = (Visits::default(), Visits::default());
        for player in 0..3 {
            engine.push(What::Left { player });
        }
        shared.append(std::mem::take(&mut engine));
        engine.push(What::Left { player: 3 });
        shared.append(std::mem::take(&mut engine));
        let left = |v: &Visits| v.list.iter().map(|h| h.what.clone()).collect::<Vec<_>>();
        assert_eq!((left(&shared), shared.lost), ((0..4).map(|player| What::Left { player }).collect(), 0));
        for player in 0..KEPT as u32 {
            shared.push(What::Left { player });
        }
        assert_eq!((shared.list.len(), shared.lost, &shared.list[0].what), (KEPT, 4, &What::Left { player: 0 }));
    }
}
