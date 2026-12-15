//! Le téléphone : son mode (regarder l'écran, appeler, photographier…) lu sur un joueur, donné à sa marionnette ; le jeu met
//! l'objet en main et choisit l'animation. Le mode voyage comme un geste ponctuel ([`macca_sync::acts`]), redit tant que le
//! téléphone est sorti. Sur un fil de script.

use macca_sync::acts;

use super::game::{self, Ref};

/// Redit tant qu'il est sorti : un joueur qui arrive le voit aussi.
const AGAIN_MS: u64 = 5000;
/// Un ordre sans effet est redonné au plus souvent que ça, TRIES fois : le jeu le refuse parfois (son contexte).
const RETRY_MS: u64 = 800;
const TRIES: u8 = 6;
/// Le temps que l'objet lui-même arrive, ou que le mode « rangé » le suive : copié dans sa main avec son corps, il n'y a pas d'ordre
/// à donner.
const FIRST_MS: u64 = 1500;
/// Les modes du joueur seul (l'écran d'accueil ; la pose par défaut) : pour elle, regarder l'écran. Donné tel quel, elle ne le
/// sortait qu'au deuxième essai.
const PLAYER_ONLY: [u8; 2] = [9, 29];

/// Le téléphone de mon personnage, tel qu'il a été dit.
#[derive(Default)]
pub struct Teller {
    told: Option<u8>,
    told_ms: u64,
}

impl Teller {
    /// Ce qu'il y a à dire à ce passage.
    pub fn tell(&mut self, me: Ref, now_ms: u64) -> Option<u8> {
        let now = match game::phone(me) {
            // Sorti, son mode illisible (il change) : le précédent vaut encore.
            Some(None) => self.told?,
            Some(Some(mode)) => acts::phone(Some(mode)),
            None => acts::phone(None),
        };
        let out = acts::phone_mode(now).is_some_and(|m| m.is_some());
        let due = self.told.unwrap_or(acts::phone(None)) != now || (out && now_ms >= self.told_ms + AGAIN_MS);
        due.then(|| {
            (self.told, self.told_ms) = (Some(now), now_ms);
            now
        })
    }
}

/// Le téléphone d'une marionnette.
#[derive(Default)]
pub struct Phone {
    wanted: Option<u8>,
    given: Option<u8>,
    tries: u8,
    next_ms: u64,
    since_ms: u64,
}

impl Phone {
    pub fn want(&mut self, mode: Option<u8>) {
        if mode != self.wanted {
            if self.wanted.is_none() {
                self.since_ms = 0;
            }
            (self.wanted, self.tries, self.next_ms) = (mode, 0, 0);
        }
    }

    /// Son joueur l'a sorti.
    pub fn out(&self) -> bool {
        self.wanted.is_some()
    }

    /// Sorti, ou à ranger : il y a quelque chose à suivre.
    pub fn busy(&self) -> bool {
        self.wanted.is_some() || self.given.is_some()
    }

    /// `copied` : son corps et l'objet viennent de son joueur ; le jeu le mettrait dans son autre main.
    pub fn update(&mut self, e: Ref, copied: bool, now_ms: u64) {
        if self.wanted.is_some() && (self.since_ms == 0 || copied) {
            self.since_ms = now_ms.max(1);
        }
        let wanted = self.wanted.filter(|_| !copied);
        if copied && self.given.is_some() && self.tries >= TRIES {
            self.tries = 0;
        }
        if (wanted.is_none() && self.given.is_none())
            || (self.given.is_none() && now_ms < self.since_ms + FIRST_MS)
            || now_ms < self.next_ms
            || self.tries >= TRIES
        {
            return;
        }
        let out = game::phone(e);
        match (wanted, out) {
            (Some(mode), Some(_)) if self.given == Some(mode) => return,
            (Some(mode), Some(_)) if PLAYER_ONLY.contains(&mode) => {
                self.given = Some(mode);
                return;
            }
            (Some(mode), Some(_)) => game::set_phone_mode(e, mode),
            (Some(mode), None) => game::take_phone(e, if PLAYER_ONLY.contains(&mode) { 0 } else { mode }),
            (None, Some(_)) => game::put_phone_away(e),
            (None, None) => {
                (self.given, self.tries) = (None, 0);
                return;
            }
        }
        tracing::info!(target: "macca_bridge", "marionnette : téléphone {wanted:?} (elle : {out:?}, essai {})", self.tries + 1);
        (self.given, self.tries, self.next_ms) = (wanted.or(self.given), self.tries + 1, now_ms + RETRY_MS);
    }
}
