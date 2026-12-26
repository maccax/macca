//! Attendre à l'entrée d'un serveur, le jeu fermé (`--wait`). Pour le serveur, c'est un joueur comme un autre ; le lanceur lit ici ce qu'il lui dit. Son tour venu, le jeu prend sa
//! place ([`macca_link::seat`]), et ce programme finit.

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::time::{Duration, Instant};

use macca_link::Kind;
use macca_link::seat::KeptSeat;
use crate::program::{classify, kind_closing};
use macca_network::player_identity::PlayerKey;
use macca_network::{ClientEndpoint, Closing, PublicKey, Settings};
use macca_resources::transport::{ALREADY_HERE, EXITING, FULL, Message, TURN_EVENT, Target, Transport, WAITING_EVENT};
use macca_resources::{ScriptValue, game_version, msgpack, player_language};

/// Un jeu qui vient de planter joue encore, pour le serveur, jusqu'à ce qu'il tienne sa connexion pour perdue.
const GHOST: Duration = Duration::from_secs(12);
const AGAIN: Duration = Duration::from_secs(2);
/// Au-delà de sa place gardée, plus rien n'est à attendre, même d'un serveur qui ne dit plus rien.
const SPARE: Duration = Duration::from_secs(60);

/// Celui qui frappe : le serveur, et ce que le jeu lui dirait de ce joueur.
pub struct Knock {
    pub address: SocketAddr,
    pub key: PublicKey,
    pub identity: PlayerKey,
    pub name: String,
    pub game: Option<String>,
    pub language: Option<String>,
}

/// Ce qui réveille l'attente.
pub enum Signal {
    Network,
    /// Le jeu démarre : sa place l'attend, même si le lanceur se ferme.
    Go,
    /// Le jeu est tombé avant de la prendre : elle est rendue.
    Leave,
    /// Le lanceur ne dit plus rien : le joueur renonce, sauf si le jeu démarre.
    Left,
}

/// Ce que lit le lanceur.
#[derive(Debug, PartialEq, Eq)]
pub enum Said {
    /// Pourquoi il patiente ; vide tant que le serveur n'en dit rien.
    Waiting(String),
    /// Son tour : sa place l'attend tant de secondes, sous ce nom.
    Turn(i64, String),
}

impl Knock {
    /// Attend jusqu'à ce que le jeu ait pris la place, ou que le joueur renonce. Une erreur : le serveur l'a renvoyé, ou ne répond plus.
    pub fn wait(&self, wake: &Sender<Signal>, signals: &Receiver<Signal>, say: &dyn Fn(Said)) -> Result<(), (Kind, String)> {
        let start = Instant::now();
        loop {
            let end = self.once(wake, signals, say);
            if !end.as_ref().is_err_and(|(_, reason)| reason == ALREADY_HERE) || start.elapsed() >= GHOST {
                return end;
            }
            let next = Instant::now() + AGAIN;
            loop {
                match signals.recv_timeout(next.saturating_duration_since(Instant::now())) {
                    Err(RecvTimeoutError::Timeout) => break,
                    Ok(Signal::Leave | Signal::Left) | Err(RecvTimeoutError::Disconnected) => return Ok(()),
                    Ok(_) => {}
                }
            }
        }
    }

    fn once(&self, wake: &Sender<Signal>, signals: &Receiver<Signal>, say: &dyn Fn(Said)) -> Result<(), (Kind, String)> {
        let mut endpoint = ClientEndpoint::wait_without_game(self.address, self.key.pinned(), Settings::default())
            .map_err(|reason| (outside(classify(&reason), &reason), reason))?;
        let monitor = endpoint.monitor();
        let wake = wake.clone();
        endpoint.at_wake(Arc::new(move || drop(wake.send(Signal::Network))));
        // Annulé pendant la connexion : se présenter chasserait celui qui vient de frapper de nouveau.
        loop {
            match signals.try_recv() {
                Ok(Signal::Network | Signal::Go) => {}
                Err(TryRecvError::Empty) => break,
                Ok(Signal::Leave | Signal::Left) | Err(TryRecvError::Disconnected) => {
                    endpoint.close(EXITING);
                    return Ok(());
                }
            }
        }
        let game = self.game.as_deref().map(game_version::declaration);
        let language = self.language.as_deref().map(player_language::declaration);
        let identifiers = [game, language, endpoint.identity_proof(&self.identity)].into_iter().flatten().collect();
        endpoint.send(Target::Server, Message::Arrival { name: self.name.clone(), identifiers }).map_err(|reason| (Kind::Lost, reason))?;
        say(Said::Waiting(String::new()));
        let (mut kept, mut resumes, mut goes, mut told, mut until) = (None::<KeptSeat>, 0, false, None, None::<Instant>);
        loop {
            // Lue avant les messages : ceux qui la précèdent sont alors tous arrivés.
            let closing = monitor.closing();
            while let Some((_, message)) = endpoint.receive() {
                match message {
                    Message::Event { name, payload } if &*name == WAITING_EVENT => {
                        if let Some(text) = first(&payload).as_ref().and_then(ScriptValue::as_text) {
                            say(Said::Waiting(text.to_owned()));
                        }
                    }
                    Message::Event { name, payload } if &*name == TURN_EVENT => {
                        let Some(ScriptValue::Integer(seconds)) = first(&payload) else { continue };
                        resumes = monitor.resumes();
                        until = Some(Instant::now() + Duration::from_secs(u64::try_from(seconds).unwrap_or(0).min(3_600)) + SPARE);
                        let seat = KeptSeat::new(&endpoint.seat().to_bytes()).map_err(|reason| (Kind::Link, reason))?;
                        say(Said::Turn(seconds, seat.name().to_owned()));
                        kept = Some(seat);
                    }
                    // Plus longue que celle de la fermeture.
                    Message::Kick { reason } => told = Some(reason),
                    _ => {}
                }
            }
            // La connexion est revenue d'une coupure avec un autre jeton : le jeu doit lire celui-là.
            if let Some(seat) = &kept
                && monitor.resumes() != resumes
            {
                resumes = monitor.resumes();
                seat.write(&endpoint.seat().to_bytes());
            }
            if let Some((closing, reason)) = closing {
                let reason = told.unwrap_or(reason);
                return if closing == Some(Closing::End) { Ok(()) } else { Err((outside(kind_closing(closing, &reason), &reason), reason)) };
            }
            if until.is_some_and(|end| Instant::now() > end) {
                endpoint.close(EXITING);
                return Ok(());
            }
            match signals.recv_timeout(Duration::from_secs(1)) {
                Ok(Signal::Go) => goes = true,
                Ok(Signal::Left) | Err(RecvTimeoutError::Disconnected) if goes => {}
                Ok(Signal::Leave | Signal::Left) | Err(RecvTimeoutError::Disconnected) => {
                    endpoint.close(EXITING);
                    return Ok(());
                }
                Ok(Signal::Network) | Err(RecvTimeoutError::Timeout) => {}
            }
        }
    }
}

/// Le premier argument d'un message du serveur.
fn first(payload: &[u8]) -> Option<ScriptValue> {
    msgpack::decode_arguments(payload).ok()?.into_iter().next()
}

/// Pour un joueur qui n'était pas entré : renvoyé, il a été refusé ; ou le serveur est plein, et aucune file ne l'a retenu.
pub fn outside(kind: Kind, reason: &str) -> Kind {
    match kind {
        Kind::Kicked if reason.starts_with(FULL) => Kind::Full,
        Kind::Kicked => Kind::Refused,
        kind => kind,
    }
}
