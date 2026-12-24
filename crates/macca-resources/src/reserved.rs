//! Les outils de la console F8 qui montrent des noms d'événements et de fonctions vont à qui a le droit de leur commande (`command.eventmon`…) : le serveur dit les siens à chaque
//! joueur. `console_playerTools 1` les ouvre à tous. Cela cache des noms aux curieux ; un tricheur qui a ses propres outils les trouve toujours.
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

pub const CONVAR: &str = "console_playerTools";
pub const COMMANDS: [&str; 3] = ["eventmon", "pagemon", "profiler"];
/// Du serveur : un octet, un bit par commande permise, dans l'ordre de [`COMMANDS`].
pub(crate) const EVENT: &str = "__macca:tools";

/// Sans serveur, tout est ouvert.
static GIVEN: AtomicU8 = AtomicU8::new(u8::MAX);

pub(crate) fn hear(payload: &[u8]) {
    GIVEN.store(payload.first().copied().unwrap_or(0), Relaxed);
}

/// L'octet d'un joueur, d'après ses droits.
pub(crate) fn told(allowed: impl Fn(&str) -> bool) -> [u8; 1] {
    [COMMANDS.iter().enumerate().filter(|(_, c)| allowed(c)).fold(0, |all, (rank, _)| all | 1 << rank)]
}

/// Ce joueur peut-il se servir de cette commande de F8 ? Sur le fil du client.
pub fn may_use(command: &str) -> bool {
    let Some(rank) = COMMANDS.iter().position(|c| *c == command) else { return true };
    opens(rank, crate::convar_client(CONVAR).as_deref(), GIVEN.load(Relaxed))
}

fn opens(rank: usize, value: Option<&str>, given: u8) -> bool {
    value.map(str::trim) == Some("1") || given & 1 << rank != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_for_the_staff_unless_the_server_opens_them() {
        let [staff] = told(|c| c != "pagemon");
        let [player] = told(|_| false);
        assert_eq!((staff, player), (0b101, 0));
        for value in [None, Some("0"), Some("")] {
            assert_eq!([0, 1, 2].map(|rank| opens(rank, value, staff)), [true, false, true], "{value:?}");
            assert_eq!([0, 1, 2].map(|rank| opens(rank, value, player)), [false; 3], "{value:?}");
        }
        assert!([0, 1, 2].iter().all(|rank| opens(*rank, Some(" 1 "), player) && opens(*rank, None, u8::MAX)), "ouverts à tous, ou sans serveur");
        assert!(may_use("resmon"));
    }
}
