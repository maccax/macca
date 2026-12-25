//! Ce que le pare-feu de Windows ferme aux joueurs. Le serveur, lui, ne voit que le silence : le journal le dit une fois, et la console web le montre jusqu'à ce que ce soit ouvert.

use std::net::{SocketAddr, UdpSocket};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::texts;

/// À son premier démarrage, Windows demande à l'exploitant s'il laisse entrer ce programme : lui laisser le temps de répondre.
const FIRST: Duration = Duration::from_secs(15);
/// Lire ses centaines de règles prend un dixième de seconde : pas plus souvent, et plus du tout une fois ouvert.
const AGAIN: Duration = Duration::from_secs(30);

/// `UDP`, `TCP` ; vide : tout est ouvert, ou l'on n'en sait rien.
#[derive(Clone, Default)]
pub struct Closed(Arc<Mutex<Vec<&'static str>>>);

impl Closed {
    /// Un serveur qui n'écoute que son PC n'a personne à laisser entrer. `web` : il écoute aussi en TCP. `players` : les adresses de ceux qui sont là.
    pub fn watch(address: SocketAddr, web: bool, players: impl Fn() -> Vec<SocketAddr> + Send + 'static) -> Closed {
        let closed = Closed::default();
        if cfg!(windows)
            && (!address.ip().is_loopback() || macca_firewall::rehearsed())
            && let Ok(program) = std::env::current_exe()
        {
            let told = closed.clone();
            let _ = std::thread::Builder::new().name("macca-firewall".into()).spawn(move || told.follow(&program, address.port(), web, &players));
        }
        closed
    }

    pub fn now(&self) -> Vec<&'static str> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn follow(&self, program: &Path, port: u16, web: bool, players: &dyn Fn() -> Vec<SocketAddr>) {
        let mut wait = if macca_firewall::rehearsed() { Duration::ZERO } else { FIRST };
        let (mut entered, mut said) = (false, "");
        loop {
            std::thread::sleep(wait);
            wait = AGAIN;
            // Des règles qui ne se lisent pas ne disent rien : ce qu'on savait reste, et l'on y revient.
            let Some(mut closed) = macca_firewall::closed(program, port) else { continue };
            // Un joueur est entré depuis un autre PC : le port du jeu est ouvert, quoi qu'on lise.
            entered |= players().into_iter().any(from_elsewhere);
            closed.retain(|protocol| if *protocol == "UDP" { !entered } else { web });
            self.0.lock().unwrap_or_else(|e| e.into_inner()).clone_from(&closed);
            if closed.is_empty() {
                return;
            }
            // Sans TCP, les joueurs entrent quand même : ils prennent les fichiers par la connexion du jeu.
            let what = if closed.contains(&"UDP") { "firewall_closed" } else { "firewall_closed_files" };
            if said != what {
                tracing::warn!("{}", texts::tf(what, &[&port]));
                said = what;
            }
        }
    }
}

/// Windows laisse toujours un PC se parler, même par son adresse du réseau : on ne peut écouter que sur les siennes.
fn from_elsewhere(address: SocketAddr) -> bool {
    let ip = address.ip().to_canonical();
    !ip.is_loopback() && UdpSocket::bind((ip, 0)).is_err()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_of_this_machine_proves_nothing() {
        assert!(!["127.0.0.1:50000", "[::1]:50000", "[::ffff:127.0.0.1]:50000"].iter().any(|a| from_elsewhere(a.parse().unwrap())));
        assert!(from_elsewhere("192.0.2.7:50000".parse().unwrap()), "une adresse des documentations : aucun PC ne la porte");
    }
}
