//! Les outils de la console F8 qui montrent des noms d'événements et de fonctions vont à qui a le droit de leur commande (`command.eventmon`…) : le serveur dit les siens à chaque
//! joueur. `console_playerTools 1` les ouvre à tous. Cela cache des noms aux curieux ; un tricheur qui a ses propres outils les trouve toujours.
//! Le même message dit le port de la console web à distance à qui a le droit d'y entrer : son lanceur en montre alors le bouton.
use std::sync::atomic::{AtomicU8, AtomicU32, Ordering::Relaxed};

pub const CONVAR: &str = "console_playerTools";
pub const COMMANDS: [&str; 3] = ["eventmon", "pagemon", "profiler"];
/// Le droit d'entrer dans la console web de loin.
pub const CONSOLE: &str = "console";
/// Du serveur : un octet, un bit par commande permise, dans l'ordre de [`COMMANDS`] ; puis deux, le port de sa console web, absents si elle est fermée à ce joueur.
pub(crate) const EVENT: &str = "__macca:tools";

/// Sans serveur, tout est ouvert.
static GIVEN: AtomicU8 = AtomicU8::new(u8::MAX);

/// Ce que le serveur a dit de sa console à ce joueur ; [`UNTOLD`] tant qu'il n'a rien dit, 0 si elle lui est fermée.
static CONSOLE_PORT: AtomicU32 = AtomicU32::new(UNTOLD);
const UNTOLD: u32 = u32::MAX;

pub(crate) fn hear(payload: &[u8]) {
    GIVEN.store(payload.first().copied().unwrap_or(0), Relaxed);
    let port = payload.get(1..3).map_or(0, |p| u16::from_be_bytes([p[0], p[1]]));
    CONSOLE_PORT.store(port.into(), Relaxed);
}

/// Le port de la console web de ce serveur pour ce joueur, 0 si elle lui est fermée ; `None` tant que le serveur n'a rien dit.
pub fn console_port() -> Option<u16> {
    u16::try_from(CONSOLE_PORT.load(Relaxed)).ok()
}

/// Ce qui se dit à un joueur, d'après ses droits ; `console` : le port de la console web, si elle lui est ouverte.
pub(crate) fn told(allowed: impl Fn(&str) -> bool, console: Option<u16>) -> Vec<u8> {
    let tools = COMMANDS.iter().enumerate().filter(|(_, c)| allowed(c)).fold(0, |all, (rank, _)| all | 1 << rank);
    [tools].into_iter().chain(console.into_iter().flat_map(u16::to_be_bytes)).collect()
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
        let (staff, player) = (told(|c| c != "pagemon", None)[0], told(|_| false, None)[0]);
        assert_eq!((staff, player), (0b101, 0));
        for value in [None, Some("0"), Some("")] {
            assert_eq!([0, 1, 2].map(|rank| opens(rank, value, staff)), [true, false, true], "{value:?}");
            assert_eq!([0, 1, 2].map(|rank| opens(rank, value, player)), [false; 3], "{value:?}");
        }
        assert!([0, 1, 2].iter().all(|rank| opens(*rank, Some(" 1 "), player) && opens(*rank, None, u8::MAX)), "ouverts à tous, ou sans serveur");
        assert!(may_use("resmon"));
    }

    /// Un client d'avant ne lit que le premier octet.
    #[test]
    fn the_console_is_told_to_those_who_may_enter() {
        assert_eq!((told(|_| true, Some(40125)), told(|_| false, None)), (vec![0b111, 0x9C, 0xBD], vec![0]));
        hear(&told(|_| true, Some(40125)));
        assert_eq!(console_port(), Some(40125));
        hear(&told(|_| true, None));
        assert_eq!(console_port(), Some(0), "le droit lui a été retiré");
        GIVEN.store(u8::MAX, Relaxed);
    }
}
