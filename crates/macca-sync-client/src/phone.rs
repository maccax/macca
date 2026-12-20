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
const SCREEN: u8 = 0;
/// Le jeu signale le rangement avant que la tâche disparaisse.
const PUT_AWAY: u8 = 5;

/// Le mode réel reste disponible pour savoir si l'objet est encore en main.
/// Seul le geste de la copie assimile le rangement à la fin de la tâche.
fn native_mode(mode: Option<u8>) -> Option<u8> {
    match mode {
        Some(PUT_AWAY) => None,
        Some(m) if PLAYER_ONLY.contains(&m) => Some(SCREEN),
        other => other,
    }
}

/// Le téléphone de mon personnage, tel qu'il a été dit.
#[derive(Default)]
pub struct Teller {
    told: Option<u8>,
    told_ms: u64,
    retry: bool,
    /// Attendre la prise ou le retrait réel, même si le geste a déjà commencé.
    pending_item: Option<(bool, u64)>,
}

impl Teller {
    /// Ne resserrer la lecture coûteuse des attaches que pendant un changement.
    pub fn check_items(&self, last: u64, now: u64) -> bool {
        let changing = self.pending_item.is_some_and(|(_, until)| now < until);
        // Conserver une petite marge sur les images de 33 ms et les rafraîchissements à 60 Hz.
        now.saturating_sub(last) >= if changing { 30 } else { 100 }
    }

    pub fn saw_item(&mut self, present: bool) {
        if self.pending_item.is_some_and(|(wanted, _)| wanted == present) {
            self.pending_item = None;
        }
    }

    pub fn retry(&mut self) {
        self.retry = true;
    }

    pub fn refresh(&mut self) {
        self.retry |= self.told.is_some_and(|act| act != acts::phone(None));
    }

    /// Ce qu'il y a à dire à ce passage.
    pub fn tell(&mut self, me: Ref, now_ms: u64) -> Option<u8> {
        self.observe(game::phone(me), now_ms)
    }

    fn observe(&mut self, mode: Option<Option<u8>>, now_ms: u64) -> Option<u8> {
        let now = match mode {
            // Sorti, son mode illisible (il change) : le précédent vaut encore.
            Some(None) => self.told?,
            Some(Some(mode)) => acts::phone(Some(mode)),
            None => acts::phone(None),
        };
        let out = acts::phone_mode(now).is_some_and(|m| m.is_some());
        let due = std::mem::take(&mut self.retry) || self.told.unwrap_or(acts::phone(None)) != now || (out && now_ms >= self.told_ms + AGAIN_MS);
        due.then(|| {
            // Un rappel, un nouvel appel ou la fin du mode de rangement ne relancent pas la recherche.
            let holding = |act| native_mode(acts::phone_mode(act).flatten()).is_some();
            if self.told.is_some_and(holding) != holding(now) {
                self.pending_item = Some((holding(now), now_ms + FIRST_MS));
            }
            (self.told, self.told_ms) = (Some(now), now_ms);
            now
        })
    }
}

#[cfg(test)]
mod timing;

/// Le téléphone d'une marionnette.
#[derive(Default)]
pub struct Phone {
    wanted: Option<u8>,
    given: Option<u8>,
    copied: bool,
    changed: bool,
    tries: u8,
    next_ms: u64,
    first_ms: u64,
}

#[derive(Debug, PartialEq)]
enum Command {
    Take(u8),
    Mode(u8),
    PutAway,
}

impl Phone {
    /// La demande appartient au joueur. Les essais et le mode appliqué concernaient son ancienne copie.
    pub fn recreate(&mut self) {
        *self = Self { wanted: self.wanted, ..Self::default() };
    }

    pub fn want(&mut self, mode: Option<u8>) {
        // Deux modes du joueur qui demandent le même geste à la copie ne
        // justifient pas une relance, y compris en fin de rangement.
        let previous = native_mode(self.wanted);
        self.wanted = mode;
        if native_mode(mode) != previous {
            if previous.is_none() {
                self.first_ms = 0;
                self.copied = false;
            }
            // Réagir dès ce passage, sans perdre la date à laquelle vérifier
            // une sortie native encore invisible au moment de l'annulation.
            (self.tries, self.changed) = (0, true);
        }
    }

    /// Son joueur l'a sorti.
    pub fn out(&self) -> bool {
        self.wanted.is_some()
    }

    /// Sorti, ou à ranger : il y a quelque chose à suivre.
    #[cfg(test)]
    pub fn busy(&self) -> bool {
        self.wanted.is_some() || self.given.is_some()
    }

    pub fn update(&mut self, e: Ref, body: bool, carried: bool, now_ms: u64) {
        match self.command(body, carried, now_ms, || game::phone(e)) {
            Some(Command::Take(mode)) => game::take_phone(e, mode),
            Some(Command::Mode(mode)) => game::set_phone_mode(e, mode),
            Some(Command::PutAway) => game::put_phone_away(e),
            None => {}
        }
    }

    fn command(&mut self, body: bool, carried: bool, now_ms: u64, read: impl FnOnce() -> Option<Option<u8>>) -> Option<Command> {
        let copied = body && carried && self.out();
        // Le corps s'estompe et l'objet copié est retiré au même passage. Si seul
        // l'objet disparaît, attendre encore le message « téléphone rangé ».
        let leaving = self.copied && !body;
        let switching = self.copied != copied;
        if switching {
            (self.copied, self.tries) = (copied, 0);
        }
        if leaving {
            self.first_ms = now_ms;
        } else if copied || (self.out() && self.first_ms == 0 && self.given.is_none()) {
            self.first_ms = now_ms + FIRST_MS;
        }
        let changed = std::mem::take(&mut self.changed);
        let wanted = native_mode(self.wanted).filter(|_| !copied);
        if (wanted.is_none() && self.given.is_none())
            || (wanted.is_some() && now_ms < self.first_ms)
            || (!switching && !changed && now_ms < self.next_ms)
            || self.tries >= TRIES
        {
            return None;
        }
        let out = read();
        let command = match (wanted, out) {
            (Some(mode), Some(Some(actual))) if actual == mode => {
                self.given = Some(mode);
                return None;
            }
            // Le jeu choisit parfois une variante, notamment pour les appels.
            // Pour l'écran, un autre mode lisible confirme que le geste manque.
            (Some(mode), Some(actual)) if self.given == Some(mode) && (mode != SCREEN || actual.is_none()) => return None,
            (Some(mode), Some(_)) => Command::Mode(mode),
            (Some(mode), None) => Command::Take(mode),
            (None, Some(_)) => Command::PutAway,
            (None, None) => {
                // Un ordre de sortie tout récent peut être encore en attente dans le jeu.
                if now_ms < self.next_ms {
                    return None;
                }
                (self.given, self.tries) = (None, 0);
                return None;
            }
        };
        tracing::info!(target: "macca_bridge", "marionnette : téléphone {wanted:?} (elle : {out:?}, essai {})", self.tries + 1);
        (self.given, self.tries, self.next_ms) = (wanted.or(self.given), self.tries + 1, now_ms + RETRY_MS);
        Some(command)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hand_relay_does_not_put_the_native_phone_away_for_another_hand_prop() {
        use super::super::held::phone_and_other_prop;
        let mut p = Phone::default();
        p.want(Some(9));
        assert_eq!(p.command(false, false, 100, || unreachable!()), None);
        assert_eq!(p.command(false, false, 1600, || None), Some(Command::Take(0)));
        // Le corps a repris. Seul l'objet de l'autre main est déjà confirmé.
        let waiting = phone_and_other_prop(false);
        assert_eq!(p.command(true, waiting.phone(), 1650, || Some(Some(0))), None);
        let both = phone_and_other_prop(true);
        assert_eq!(p.command(true, both.phone(), 1683, || Some(Some(0))), Some(Command::PutAway));
    }

    #[test]
    fn a_player_screen_replaces_an_existing_call_or_selfie_on_the_copy() {
        for old in [3, 4] {
            for screen in [9, 29] {
                let mut p = Phone::default();
                p.want(Some(old));
                assert_eq!(p.command(false, false, 100, || unreachable!()), None);
                assert_eq!(p.command(false, false, 1600, || None), Some(Command::Take(old)));
                p.want(Some(screen));
                assert_eq!(p.command(false, false, 1650, || Some(Some(old))), Some(Command::Mode(0)));
                // Les deux modes du joueur demandent le même geste à la copie.
                p.want(Some(if screen == 9 { 29 } else { 9 }));
                assert_eq!(p.command(false, false, 1670, || unreachable!()), None);
                assert_eq!(p.command(false, false, 2450, || Some(None)), None);
                assert_eq!(p.command(false, false, 2500, || Some(Some(old))), Some(Command::Mode(0)));
                assert_eq!(p.command(false, false, 3300, || Some(Some(0))), None);
                p.want(Some(old));
                assert_eq!(p.command(false, false, 3310, || Some(Some(0))), Some(Command::Mode(old)));
            }
        }
    }

    #[test]
    fn the_player_screen_never_restarts_the_correct_pose_or_overrides_a_copied_phone() {
        let mut p = Phone::default();
        p.want(Some(9));
        assert_eq!(p.command(false, false, 100, || unreachable!()), None);
        assert_eq!(p.command(false, false, 1600, || Some(Some(0))), None);
        p.want(Some(29));
        assert_eq!(p.command(false, false, 1610, || Some(Some(0))), None);
        assert_eq!(p.command(true, true, 1620, || Some(Some(0))), Some(Command::PutAway));
        assert_eq!(p.command(true, true, 2420, || None), None);
        for mode in [3, 9, 4, 29] {
            p.want(Some(mode));
            assert_eq!(p.command(true, true, 2500, || unreachable!()), None);
        }
    }

    #[test]
    fn body_range_a_put_away_mode_never_opens_a_phone_when_the_body_fades() {
        let mut p = Phone::default();
        p.want(Some(9));
        assert_eq!(p.command(true, true, 100, || unreachable!()), None);
        p.want(Some(5));
        assert_eq!(p.command(false, false, 140, || None), None);
        assert_eq!(p.command(false, false, 950, || None), None);
        p.want(None);
        assert_eq!(p.command(false, false, 1100, || None), None);
        assert!(!p.busy());
    }

    #[test]
    fn a_remote_stop_keeps_watch_over_an_unconfirmed_native_take() {
        for stop in [None, Some(5)] {
            let mut p = Phone::default();
            p.want(Some(9));
            assert_eq!(p.command(false, false, 100, || unreachable!()), None);
            assert_eq!(p.command(false, false, 1600, || None), Some(Command::Take(0)));
            p.want(stop);
            assert_eq!(p.command(false, false, 1650, || None), None);
            assert_eq!(p.command(false, false, 1700, || unreachable!()), None);
            assert_eq!(p.command(false, false, 2400, || Some(Some(0))), Some(Command::PutAway));
            p.want(None);
            assert_eq!(p.command(false, false, 3200, || None), None);
            assert!(!p.busy());
        }
    }

    #[test]
    fn a_put_away_stops_a_visible_native_phone_without_waiting_for_the_retry() {
        let mut p = Phone::default();
        p.want(Some(4));
        assert_eq!(p.command(false, false, 100, || unreachable!()), None);
        assert_eq!(p.command(false, false, 1600, || None), Some(Command::Take(4)));
        p.want(Some(5));
        assert_eq!(p.command(false, false, 1640, || Some(Some(4))), Some(Command::PutAway));
        assert!(p.out(), "le téléphone du joueur est en cours de rangement");
        p.want(None);
        assert!(!p.out());
        assert_eq!(p.command(false, false, 1700, || unreachable!()), None);
        assert_eq!(p.command(false, false, 2440, || None), None);
        assert_eq!(p.command(false, false, 2600, || unreachable!()), None);
        assert!(!p.busy());
    }

    #[test]
    fn body_range_switches_the_phone_on_the_first_eligible_frame() {
        let mut p = Phone::default();
        p.want(Some(9));
        assert_eq!(p.command(true, true, 100, || unreachable!()), None);
        assert_eq!(p.command(true, true, 2000, || unreachable!()), None);
        assert_eq!(p.command(false, true, 2010, || None), Some(Command::Take(0)));
        assert_eq!(p.command(false, true, 2020, || unreachable!()), None);
        assert_eq!(p.command(true, true, 2050, || Some(Some(0))), Some(Command::PutAway));
        assert_eq!(p.command(true, true, 2060, || unreachable!()), None);
    }

    #[test]
    fn body_range_returning_before_the_native_retry_still_puts_the_phone_away() {
        let mut p = Phone::default();
        p.want(Some(3));
        assert_eq!(p.command(false, false, 100, || unreachable!()), None);
        assert_eq!(p.command(false, false, 1600, || None), Some(Command::Take(3)));
        assert_eq!(p.command(true, true, 1650, || Some(Some(3))), Some(Command::PutAway));
        for i in 1..TRIES {
            let now = 1650 + u64::from(i) * RETRY_MS;
            assert_eq!(p.command(true, true, now, || Some(Some(3))), Some(Command::PutAway));
        }
        assert_eq!(p.command(true, true, 7000, || unreachable!()), None);
    }

    #[test]
    fn body_range_a_brief_attachment_loss_does_not_undo_a_recent_put_away() {
        let mut p = Phone::default();
        p.want(Some(3));
        assert_eq!(p.command(false, false, 100, || unreachable!()), None);
        assert_eq!(p.command(false, false, 1600, || None), Some(Command::Take(3)));
        assert_eq!(p.command(true, false, 1620, || unreachable!()), None);
        assert_eq!(p.command(true, true, 1650, || Some(Some(3))), Some(Command::PutAway));
        assert_eq!(p.command(true, false, 1700, || None), None);
        assert_eq!(p.command(true, true, 1750, || None), None);
        assert_eq!(p.command(false, false, 1800, || None), Some(Command::Take(3)));
        assert_eq!(p.command(false, false, 2600, || None), Some(Command::Take(3)));
    }

    #[test]
    fn body_range_a_delayed_native_take_is_checked_again_after_return() {
        let mut p = Phone::default();
        p.want(Some(3));
        assert_eq!(p.command(false, false, 100, || unreachable!()), None);
        assert_eq!(p.command(false, false, 1600, || None), Some(Command::Take(3)));
        assert_eq!(p.command(true, true, 1650, || None), None);
        assert_eq!(p.command(true, true, 2400, || Some(Some(3))), Some(Command::PutAway));
    }

    #[test]
    fn body_range_preserves_the_initial_wait_and_a_missing_objects_grace_period() {
        let mut p = Phone::default();
        p.want(Some(3));
        assert_eq!(p.command(false, false, 100, || unreachable!()), None);
        assert_eq!(p.command(false, false, 100 + FIRST_MS - 1, || unreachable!()), None);
        assert_eq!(p.command(false, false, 100 + FIRST_MS, || None), Some(Command::Take(3)));
        p.recreate();
        assert_eq!(p.command(true, true, 2000, || unreachable!()), None);
        assert_eq!(p.command(true, false, 2200, || unreachable!()), None);
        p.want(None);
        assert_eq!(p.command(false, false, 3800, || unreachable!()), None);
    }

    #[test]
    fn backpressure_keeps_the_latest_phone_state_even_when_put_away() {
        let mut t = Teller::default();
        let out = Some(Some(9));
        assert_eq!(t.observe(out, 100), Some(acts::phone(Some(9))));
        t.refresh();
        assert_eq!(t.observe(out, 120), Some(acts::phone(Some(9))));
        assert_eq!(t.observe(None, 140), Some(acts::phone(None)));
        t.retry();
        assert_eq!(t.observe(None, 160), Some(acts::phone(None)));
        assert_eq!(t.observe(None, 180), None);
        assert_eq!(t.observe(out, 200), Some(acts::phone(Some(9))));
        t.retry();
        assert_eq!(t.observe(Some(Some(3)), 220), Some(acts::phone(Some(3))));
    }
}
