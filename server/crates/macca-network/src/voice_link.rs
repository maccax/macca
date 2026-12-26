//! La liaison d'un serveur de jeu avec la machine des voix ([`crate::voice_host`]), à la place du relais d'ici. Elle dit qui est là, où, et ce que les scripts ont décidé ; elle donne à chaque joueur de
//! quoi s'y connecter. Coupée, elle se refait seule et redit tout : la partie, elle, n'en sait rien.

use std::collections::{BTreeMap, BTreeSet};
use std::net::{SocketAddr, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use macca_voice::choose::Reaches;

use crate::identity::Checker;
use crate::voice_pass::{self, ALPN, GAME, GameId, HELLO_MAX, Invite, KIND_PLACES, PLACE, PLACES_HEAD, Said, TICKET_RENEWED, VoiceKey, WELCOME};
use crate::voice_relay::{Fact, Places};
use crate::{ServerVoices, Settings};

/// Qui est là, et où : dix fois par seconde.
const EVERY: Duration = Duration::from_millis(100);
/// Entre deux essais de la liaison.
const AGAIN: Duration = Duration::from_secs(5);
const DELAY: Duration = Duration::from_secs(5);
/// Les places d'un datagramme : il passe partout sans être coupé.
const PLACES: usize = 55;

/// Ce qui se dit à la console du serveur.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkState {
    Up,
    /// Coupée, ou jamais faite ; et pourquoi.
    Down(String),
}

pub struct VoiceLink {
    facts: Mutex<Sender<Fact>>,
    /// Une par joueur, la dernière : les scripts ne les portent pas toujours aussitôt.
    invites: Arc<Mutex<BTreeMap<u32, Vec<u8>>>>,
    stop: Arc<AtomicBool>,
}

/// Où est la machine, le secret partagé, et le nom de ce serveur pour sa console.
pub struct Target {
    pub address: String,
    pub key: VoiceKey,
    pub name: String,
}

impl VoiceLink {
    pub fn start(target: Target, lane: ServerVoices, places: Places, settings: Settings, say: Box<dyn Fn(LinkState) + Send>) -> std::io::Result<VoiceLink> {
        let (facts, received) = channel();
        let (invites, stop) = (Arc::default(), Arc::new(AtomicBool::new(false)));
        let mut link = Link { target, lane, places, settings, say, facts: received, invites: Arc::clone(&invites), stop: stop.clone(), all: Decided::default() };
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        // Son fil finit de lui-même, au plus tard à la fin de son attente en cours : l'arrêt du serveur ne l'attend pas.
        std::thread::Builder::new().name("voix-liaison".to_owned()).spawn(move || runtime.block_on(link.run()))?;
        Ok(VoiceLink { facts: Mutex::new(facts), invites, stop })
    }

    pub fn tell(&self, fact: Fact) {
        let _ = self.facts.lock().unwrap_or_else(|e| e.into_inner()).send(fact);
    }

    /// De quoi se connecter, pour chaque joueur qui doit le recevoir ([`Invite`]).
    pub fn invites(&self) -> Vec<(u32, Vec<u8>)> {
        std::mem::take(&mut *self.invites.lock().unwrap_or_else(|e| e.into_inner())).into_iter().collect()
    }

    pub fn stop(&self) {
        self.stop.store(true, Relaxed);
    }
}

impl Drop for VoiceLink {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Tout ce qui a été décidé, pour le redire à une machine qui vient d'arriver.
#[derive(Default)]
struct Decided {
    radios: BTreeMap<(u32, u32), bool>,
    talks_on: BTreeMap<u32, u32>,
    calls: BTreeMap<u32, u32>,
    muted: BTreeSet<u32>,
    reaches: Option<Reaches>,
}

impl Decided {
    fn learn(&mut self, fact: &Fact) {
        match *fact {
            Fact::Radio { player, channel, may_talk } => drop(self.radios.insert((player, channel), may_talk)),
            Fact::LeaveRadio { player, channel } => drop(self.radios.remove(&(player, channel))),
            Fact::TalksOn { player, channel } => match channel {
                Some(c) => drop(self.talks_on.insert(player, c)),
                None => drop(self.talks_on.remove(&player)),
            },
            Fact::Call { player, call } => match call {
                Some(c) => drop(self.calls.insert(player, c)),
                None => drop(self.calls.remove(&player)),
            },
            Fact::Mute { player, muted } => drop(if muted { self.muted.insert(player) } else { self.muted.remove(&player) }),
            Fact::Left { player } => self.forget(player),
            Fact::Reaches(r) => self.reaches = Some(r),
        }
    }

    fn forget(&mut self, player: u32) {
        self.radios.retain(|(p, _), _| *p != player);
        self.talks_on.remove(&player);
        self.calls.remove(&player);
        self.muted.remove(&player);
    }

    fn of(&self, player: u32) -> Vec<Fact> {
        let radios = self.radios.range((player, 0)..=(player, u32::MAX)).map(|(&(player, channel), &may_talk)| Fact::Radio { player, channel, may_talk });
        let mut all: Vec<_> = radios.collect();
        all.extend(self.talks_on.get(&player).map(|c| Fact::TalksOn { player, channel: Some(*c) }));
        all.extend(self.calls.get(&player).map(|c| Fact::Call { player, call: Some(*c) }));
        all.extend(self.muted.get(&player).map(|_| Fact::Mute { player, muted: true }));
        all
    }
}

struct Link {
    target: Target,
    lane: ServerVoices,
    places: Places,
    settings: Settings,
    say: Box<dyn Fn(LinkState) + Send>,
    facts: Receiver<Fact>,
    invites: Arc<Mutex<BTreeMap<u32, Vec<u8>>>>,
    stop: Arc<AtomicBool>,
    all: Decided,
}

impl Link {
    async fn run(&mut self) {
        let mut id: GameId = [0; 16];
        if let Err(e) = getrandom::fill(&mut id) {
            return (self.say)(LinkState::Down(e.to_string()));
        }
        let mut last = None;
        while !self.stop.load(Relaxed) {
            let why = match self.connect(&id).await {
                Ok((connection, send, host_key)) => {
                    last = None;
                    (self.say)(LinkState::Up);
                    self.speak(&id, &connection, send, host_key).await
                }
                Err(e) => e,
            };
            // La même raison ne se répète pas toutes les cinq secondes.
            if last.as_ref() != Some(&why) && !self.stop.load(Relaxed) {
                (self.say)(LinkState::Down(why.clone()));
                last = Some(why);
            }
            for _ in 0..AGAIN.as_millis() / EVERY.as_millis() {
                if self.stop.load(Relaxed) {
                    return;
                }
                // Rien ne se perd pendant une coupure.
                self.facts.try_iter().for_each(|f| self.all.learn(&f));
                tokio::time::sleep(EVERY).await;
            }
        }
    }

    async fn connect(&self, id: &GameId) -> Result<(quinn::Connection, quinn::SendStream, [u8; 32]), String> {
        let mut why = "no address".to_owned();
        // Un nom mène parfois à plusieurs adresses : la première ne répond pas toujours.
        for address in resolve(&self.target.address)? {
            match self.connect_to(address, id).await {
                Ok(done) => return Ok(done),
                Err(e) => why = e,
            }
        }
        Err(why)
    }

    async fn connect_to(&self, address: SocketAddr, id: &GameId) -> Result<(quinn::Connection, quinn::SendStream, [u8; 32]), String> {
        let work = async {
            // La clé de la machine se lit, puis se vérifie par le secret : personne ne se fait passer pour elle.
            let (connection, host_key) = open(address, None, &self.settings).await?;
            let binding = voice_pass::binding(&connection).ok_or("no key material")?;
            let name: String = self.target.name.char_indices().take_while(|(i, c)| i + c.len_utf8() <= HELLO_MAX - 16 - 32).map(|(_, c)| c).collect();
            let hello = [&id[..], self.target.key.proof(GAME, &binding).as_bytes(), name.as_bytes()].concat();
            let (send, mut receive) = present(&connection, GAME, &hello).await?;
            let mut answer = [0u8; 33];
            receive.read_exact(&mut answer).await.map_err(|_| "refused: is voice_key the same on both machines?".to_owned())?;
            let theirs = blake3::Hash::from_bytes(answer[1..].try_into().map_err(|_| "short answer")?);
            if answer[0] != WELCOME || self.target.key.proof(WELCOME, &binding) != theirs {
                return Err("this machine does not have the same voice_key".to_owned());
            }
            Ok((connection, send, host_key))
        };
        tokio::time::timeout(DELAY, work).await.unwrap_or_else(|_| Err("no answer".to_owned()))
    }

    /// Jusqu'à la coupure, dont elle rend la raison.
    async fn speak(&mut self, id: &GameId, connection: &quinn::Connection, mut send: quinn::SendStream, host_key: [u8; 32]) -> String {
        // Ceux que la machine connaît, et quand ils ont reçu leur dernier billet.
        let mut known: BTreeMap<u32, Instant> = BTreeMap::new();
        let (mut lines, mut first, mut placed) = (Vec::new(), true, 0u32);
        let add = |lines: &mut Vec<u8>, said: &Said| {
            let bytes = said.to_bytes();
            lines.push(bytes.len() as u8);
            lines.extend(bytes);
        };
        self.facts.try_iter().for_each(|f| self.all.learn(&f));
        if let Some(r) = self.all.reaches {
            add(&mut lines, &Said::Fact(Fact::Reaches(r)));
        }
        loop {
            if self.stop.load(Relaxed) {
                connection.close(0u32.into(), b"stopping");
                return "stopping".to_owned();
            }
            let (here, now): (BTreeSet<u32>, _) = (self.lane.players().into_iter().collect(), Instant::now());
            known.retain(|player, _| {
                let stays = here.contains(player);
                if !stays {
                    add(&mut lines, &Said::Gone(*player));
                    self.all.forget(*player);
                }
                stays
            });
            let mut invites = Vec::new();
            for player in here {
                let new = !known.contains_key(&player);
                if new {
                    add(&mut lines, &Said::Here(player));
                    self.all.of(player).into_iter().for_each(|f| add(&mut lines, &Said::Fact(f)));
                }
                // Un billet neuf bien avant la fin de l'ancien : celui qui joue plus d'un jour refait sa ligne comme les autres.
                if new || known.get(&player).is_some_and(|given| now.duration_since(*given) > TICKET_RENEWED) {
                    known.insert(player, now);
                    let ticket = self.target.key.ticket(id, player);
                    invites.push((player, Invite { address: self.target.address.clone(), host_key, ticket }.to_bytes()));
                }
            }
            for fact in self.facts.try_iter() {
                self.all.learn(&fact);
                add(&mut lines, &Said::Fact(fact));
            }
            // Tout est redit : la machine laisse la liaison d'avant, et ceux qui sont partis pendant la coupure.
            if std::mem::take(&mut first) {
                add(&mut lines, &Said::Ready);
            }
            if !lines.is_empty() {
                // Une machine qui ne lit plus se quitte : les décisions s'empileraient sans qu'aucune ne parte.
                match tokio::time::timeout(DELAY, send.write_all(&lines)).await {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => return e.to_string(),
                    Err(_) => {
                        connection.close(0u32.into(), b"");
                        return "the voice machine stopped reading".to_owned();
                    }
                }
            }
            lines.clear();
            // Le billet part après l'annonce : la machine connaît le joueur quand il arrive.
            {
                let mut all = self.invites.lock().unwrap_or_else(|e| e.into_inner());
                all.extend(invites);
                all.retain(|player, _| known.contains_key(player));
            }
            placed = placed.wrapping_add(1);
            let mut bytes = Vec::with_capacity(PLACES_HEAD + PLACES * PLACE);
            (self.places)(&mut |player, at| {
                if bytes.is_empty() {
                    bytes.push(KIND_PLACES);
                    bytes.extend(placed.to_le_bytes());
                }
                voice_pass::put_place(&mut bytes, player, at);
                if bytes.len() >= PLACES_HEAD + PLACES * PLACE {
                    let _ = connection.send_datagram(std::mem::take(&mut bytes).into());
                }
            });
            if !bytes.is_empty() {
                let _ = connection.send_datagram(bytes.into());
            }
            tokio::select! {
                e = connection.closed() => return e.to_string(),
                () = tokio::time::sleep(EVERY) => {}
            }
        }
    }
}

/// Les adresses de ce nom, quatre au plus. Celles en IPv4 d'abord : bien des joueurs n'ont pas l'IPv6, et l'essai de chacune prend des secondes.
pub(crate) fn resolve(address: &str) -> Result<Vec<SocketAddr>, String> {
    let mut all: Vec<_> = address.to_socket_addrs().map_err(|e| format!("{address}: {e}"))?.collect();
    all.sort_by_key(SocketAddr::is_ipv6);
    all.truncate(4);
    if all.is_empty() { Err(format!("{address}: no address")) } else { Ok(all) }
}

/// Cette adresse ne mène qu'à ce PC ou à son réseau : le jeu d'un joueur venu d'Internet la refuse ([`crate::voice_line`]).
pub fn only_inside(address: &str) -> bool {
    resolve(address).is_ok_and(|all| all.iter().all(|a| crate::voice_line::private(a.ip())))
}

/// Une connexion à la machine des voix, et la clé qu'elle montre ; `expected` : celle qu'elle doit avoir.
pub(crate) async fn open(address: SocketAddr, expected: Option<[u8; 32]>, settings: &Settings) -> Result<(quinn::Connection, [u8; 32]), String> {
    let checker = Arc::new(Checker::new(Arc::new(move |key| if expected.is_none_or(|e| e == key.0) { Ok(()) } else { Err("another machine answered".to_owned()) })));
    let presented = checker.presented.clone();
    let tls = checker.config_tls(vec![ALPN.to_vec()])?;
    let quic = quinn::crypto::rustls::QuicClientConfig::try_from(tls).map_err(|e| format!("TLS: {e}"))?;
    let mut config = quinn::ClientConfig::new(Arc::new(quic));
    config.transport_config(Arc::new(crate::server::transport(settings, 0)?));
    let local: SocketAddr = if address.is_ipv4() { ([0, 0, 0, 0], 0).into() } else { ([0u16; 8], 0).into() };
    let point = quinn::Endpoint::client(local).map_err(|e| format!("network: {e}"))?;
    let connection = point.connect_with(config, address, crate::TLS_NAME).map_err(|e| e.to_string())?.await.map_err(|e| e.to_string())?;
    let key = presented.lock().unwrap_or_else(|e| e.into_inner()).take().ok_or("no key")?;
    Ok((connection, key.0))
}

/// Se présente sur le premier flux.
pub(crate) async fn present(connection: &quinn::Connection, role: u8, hello: &[u8]) -> Result<(quinn::SendStream, quinn::RecvStream), String> {
    let (mut send, receive) = connection.open_bi().await.map_err(|e| e.to_string())?;
    let size = u16::try_from(hello.len()).map_err(|_| "too long")?;
    send.write_all(&[&[role][..], &size.to_le_bytes(), hello].concat()).await.map_err(|e| e.to_string())?;
    Ok((send, receive))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_of_this_network_is_not_one_for_the_players() {
        assert!(["127.0.0.1:30122", "192.168.1.20:30122", "172.18.0.3:30122", "[::1]:30122"].into_iter().all(only_inside));
        // Un nom que personne ne connaît se dit déjà, avec la liaison qui ne se fait pas.
        assert!(!["203.0.113.9:30122", "[2001:db8::1]:30122", "sans-port"].into_iter().any(only_inside));
    }

    #[test]
    fn everything_decided_is_said_again_and_a_player_gone_is_forgotten() {
        let mut d = Decided::default();
        for f in [
            Fact::Radio { player: 1, channel: 7, may_talk: true },
            Fact::Radio { player: 1, channel: 8, may_talk: false },
            Fact::LeaveRadio { player: 1, channel: 8 },
            Fact::TalksOn { player: 1, channel: Some(7) },
            Fact::Call { player: 1, call: Some(3) },
            Fact::Mute { player: 1, muted: true },
            Fact::Radio { player: 2, channel: 7, may_talk: true },
        ] {
            d.learn(&f);
        }
        assert_eq!(d.of(1), [Fact::Radio { player: 1, channel: 7, may_talk: true }, Fact::TalksOn { player: 1, channel: Some(7) }, Fact::Call { player: 1, call: Some(3) }, Fact::Mute { player: 1, muted: true }]);
        d.learn(&Fact::Left { player: 1 });
        assert_eq!((d.of(1).len(), d.of(2).len()), (0, 1));
    }
}
