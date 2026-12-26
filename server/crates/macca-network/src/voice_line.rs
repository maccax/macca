//! La liaison d'un joueur avec la machine des voix, quand son serveur en a une à part : le billet que ce serveur lui a donné ([`crate::Invite`]), puis des voix dans les deux sens, comme sur la
//! connexion de jeu. Coupée, elle se refait seule ; la partie continue.

use std::net::{IpAddr, SocketAddr};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use crate::voice::{Inbox, KIND_VOICE};
use crate::voice_link::{open, present, resolve};
use crate::voice_pass::{Invite, PLAYER, WELCOME};
use crate::Settings;

const AGAIN: Duration = Duration::from_secs(3);
const DELAY: Duration = Duration::from_secs(5);

/// Vers ces adresses-là, un serveur ferait parler le PC du joueur à son propre réseau.
pub(crate) fn private(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(v4) => v4.is_loopback() || v4.is_private() || v4.is_link_local() || v4.is_unspecified() || v4.is_broadcast() || v4.is_multicast() || v4.octets()[0] == 0 || (v4.octets()[0] == 100 && v4.octets()[1] & 0xC0 == 64),
        IpAddr::V6(v6) => v6.is_loopback() || v6.is_unspecified() || v6.is_multicast() || v6.is_unique_local() || v6.is_unicast_link_local(),
    }
}

/// Un serveur sur Internet ne mène pas chez le joueur ; un serveur de son réseau, ou de son PC, si.
fn allowed(server: IpAddr, machine: IpAddr) -> bool {
    !private(machine) || private(server)
}

struct Shared {
    voices: Inbox,
    connection: Mutex<Option<quinn::Connection>>,
    /// Le dernier billet reçu : celui de la prochaine connexion.
    invite: Mutex<Invite>,
    stop: AtomicBool,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// La liaison en marche ; elle s'arrête avec cette valeur.
pub struct VoiceLine {
    shared: Arc<Shared>,
}

impl VoiceLine {
    /// `server` : l'adresse du serveur de jeu. `wake` : une voix est là.
    pub fn start(invite: Invite, server: SocketAddr, settings: Settings, wake: Arc<dyn Fn() + Send + Sync>) -> std::io::Result<VoiceLine> {
        let shared = Arc::new(Shared { voices: Inbox::default(), connection: Mutex::default(), invite: Mutex::new(invite), stop: AtomicBool::new(false) });
        let work = shared.clone();
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        std::thread::Builder::new().name("voix-ligne".to_owned()).spawn(move || runtime.block_on(run(&work, server.ip(), &settings, &*wake)))?;
        Ok(VoiceLine { shared })
    }

    /// C'est déjà cette machine-là : la ligne continue, et ce billet servira à la refaire. Faux : une autre machine, ou la même relancée.
    pub fn renew(&self, invite: &Invite) -> bool {
        let mut mine = lock(&self.shared.invite);
        let same = (&mine.address, mine.host_key) == (&invite.address, invite.host_key);
        if same {
            *mine = invite.clone();
        }
        same
    }

    pub fn receive(&self) -> Option<Vec<u8>> {
        self.shared.voices.take().map(|v| v.1)
    }

    /// Une trame de son micro. Faux : rien n'est parti, elle est perdue.
    pub fn send(&self, frame: &[u8]) -> bool {
        let connection = lock(&self.shared.connection).clone();
        connection.is_some_and(|c| c.send_datagram([&[KIND_VOICE][..], frame].concat().into()).is_ok())
    }
}

impl Drop for VoiceLine {
    fn drop(&mut self) {
        self.shared.stop.store(true, Relaxed);
        if let Some(c) = lock(&self.shared.connection).take() {
            c.close(0u32.into(), b"left");
        }
    }
}

async fn run(shared: &Shared, server: IpAddr, settings: &Settings, wake: &(dyn Fn() + Send + Sync)) {
    let mut last = String::new();
    while !shared.stop.load(Relaxed) {
        let invite = lock(&shared.invite).clone();
        let why = match tokio::time::timeout(DELAY * 2, connect(&invite, server, settings)).await {
            Ok(Ok(connection)) => {
                last.clear();
                {
                    // La ligne s'arrête peut-être à cet instant : elle ferme la connexion qu'elle trouve, ou voici l'arrêt.
                    let mut kept = lock(&shared.connection);
                    if shared.stop.load(Relaxed) {
                        return connection.close(0u32.into(), b"left");
                    }
                    *kept = Some(connection.clone());
                }
                let why = listen(shared, &connection, wake).await;
                *lock(&shared.connection) = None;
                why
            }
            Ok(Err(e)) => e,
            Err(_) => "no answer".to_owned(),
        };
        if why != last && !shared.stop.load(Relaxed) {
            eprintln!("macca-net : la machine des voix : {why}");
            last = why;
        }
        for _ in 0..30 {
            if shared.stop.load(Relaxed) {
                return;
            }
            tokio::time::sleep(AGAIN / 30).await;
        }
    }
}

async fn connect(invite: &Invite, server: IpAddr, settings: &Settings) -> Result<quinn::Connection, String> {
    let mut why = "no address".to_owned();
    // Un nom mène parfois à plusieurs adresses : la première ne répond pas toujours.
    for address in resolve(&invite.address)? {
        if !allowed(server, address.ip()) {
            why = format!("{address} is on this player's own network: refused");
            continue;
        }
        match tokio::time::timeout(DELAY, enter(invite, address, settings)).await {
            Ok(Ok(connection)) => return Ok(connection),
            Ok(Err(e)) => why = e,
            Err(_) => why = "no answer".to_owned(),
        }
    }
    Err(why)
}

async fn enter(invite: &Invite, address: SocketAddr, settings: &Settings) -> Result<quinn::Connection, String> {
    let (connection, _) = open(address, Some(invite.host_key), settings).await?;
    let (_send, mut receive) = present(&connection, PLAYER, &invite.ticket).await?;
    let mut answer = [0u8; 1];
    receive.read_exact(&mut answer).await.map_err(|_| "ticket refused".to_owned())?;
    if answer[0] == WELCOME { Ok(connection) } else { Err("ticket refused".to_owned()) }
}

async fn listen(shared: &Shared, connection: &quinn::Connection, wake: &(dyn Fn() + Send + Sync)) -> String {
    loop {
        match connection.read_datagram().await {
            Ok(datagram) => {
                if let Some((&KIND_VOICE, voices)) = datagram.split_first() {
                    shared.voices.put(0, voices);
                    wake();
                }
            }
            Err(e) => return e.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_on_the_internet_never_leads_to_the_player_s_own_network() {
        let ip = |t: &str| t.parse::<IpAddr>().unwrap();
        for inside in ["127.0.0.1", "192.168.1.1", "10.0.0.8", "172.16.4.4", "169.254.1.1", "100.64.0.1", "0.0.0.0", "::1", "fe80::1", "fd00::1", "::ffff:192.168.1.1", "224.0.0.1"] {
            assert!(!allowed(ip("51.10.20.30"), ip(inside)), "{inside}");
            assert!(allowed(ip("192.168.1.20"), ip(inside)), "un serveur du même réseau : {inside}");
        }
        assert!(allowed(ip("51.10.20.30"), ip("203.0.113.9")) && allowed(ip("51.10.20.30"), ip("2001:db8::1")));
    }

    #[test]
    fn a_newer_ticket_of_the_same_machine_keeps_the_line() {
        // Un port que personne n'écoute : la ligne essaie, sans plus.
        let invite = Invite { address: "127.0.0.1:9".to_owned(), host_key: [1; 32], ticket: vec![1; 60] };
        let line = VoiceLine::start(invite.clone(), "127.0.0.1:30121".parse().unwrap(), Settings::default(), Arc::new(|| {})).unwrap();
        let newer = Invite { ticket: vec![2; 60], ..invite.clone() };
        assert!(line.renew(&newer) && lock(&line.shared.invite).ticket == newer.ticket);
        assert!(!line.renew(&Invite { host_key: [2; 32], ..invite.clone() }), "la machine relancée a une autre clé");
        assert!(!line.renew(&Invite { address: "127.0.0.1:10".to_owned(), ..invite }));
        assert_eq!(lock(&line.shared.invite).ticket, newer.ticket);
    }
}
