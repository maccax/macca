//! Les flux de QUIC d'une connexion : chacun commence par un octet de genre (contrôle, scripts, fichiers), puis chaque
//! trame par sa longueur (u32, petit-boutiste), comparée à la borne avant d'agrandir le tampon. Le contrôle porte la
//! poignée de main, le contenu et la reprise ; une trame du réseau dans le flux des scripts commence par 0.

use std::sync::Arc;

use macca_resources::frame::{self, Limits, Refusal};
use macca_resources::transport::Message;
use quinn::{ConnectionError, ReadError, ReadExactError, RecvStream, SendStream, WriteError};

use crate::Closing;
use crate::credit::Credit;
use crate::sequence::Token;

/// Le genre du flux de contrôle (le premier octet du flux).
pub(crate) const CONTROL_STREAM: u8 = 0;
/// Le genre du flux des scripts.
pub(crate) const SCRIPTS_STREAM: u8 = 1;
/// Le genre du flux des fichiers (le code des ressources), ouvert par un joueur qui prend ses ressources au serveur.
pub(crate) const FILES_STREAM: u8 = 2;

/// L'option du bonjour : le joueur prend ses ressources au serveur.
pub(crate) const CONTENT_OPTION: u8 = 1;
/// Ce bonjour reprend une session coupée ; la trame de la reprise le suit sur le
/// flux de contrôle.
pub(crate) const RESUME_OPTION: u8 = 2;
/// Ce bonjour n'est qu'une sonde (le lanceur attend qu'un serveur qui redémarre réponde) : le
/// serveur répond, puis ferme, sans prendre de place ni donner de numéro.
pub(crate) const PROBE_OPTION: u8 = 4;
/// Un lanceur attend à l'entrée, le jeu fermé : ni fichiers, ni monde. Seulement avec un serveur dont la sonde le dit ([`probe_filtered`]) : un autre refuse une option inconnue.
pub(crate) const WAIT_OPTION: u8 = 8;
/// Le jeu prend la place que son lanceur tenait ; la trame de la place ([`seat`]) suit le bonjour.
pub(crate) const SEAT_OPTION: u8 = 16;
/// Un lanceur télécharge avant d'entrer, le jeu fermé ([`crate::download`]) ; un serveur d'avant la 0.8.1 refuse cette option.
pub(crate) const DOWNLOAD_OPTION: u8 = 32;
/// Les options que ce protocole connaît.
pub(crate) const OPTIONS: u8 = CONTENT_OPTION | RESUME_OPTION | PROBE_OPTION | WAIT_OPTION | SEAT_OPTION | DOWNLOAD_OPTION;

/// La longueur qui précède chaque trame.
pub(crate) const HEADER: usize = 4;

/// La plus grande trame de la poignée de main.
pub(crate) const MAX_HANDLE: usize = 64;
/// La plus grande demande de place : la preuve d'identité en fait l'essentiel.
pub(crate) const MAX_SEAT: usize = 4 + 32 + 512;

/// La plus grande trame du flux de contrôle (le manifeste et le trousseau) : 16 Mio, plus de 150 000 fichiers.
pub(crate) const MAX_CONTROL: usize = 16 << 20;

/// Le genre d'une trame de contrôle : le contenu (le manifeste et le trousseau).
const CONTENT_CONTROL: u8 = 1;

/// Le premier octet d'une trame du réseau dans le flux des scripts (jamais une version de trame de la couche).
pub(crate) const NETWORK: u8 = 0;
/// Le genre d'une trame du réseau : la marque du contenu.
const MARK_NETWORK: u8 = 1;
/// Le genre d'une trame du réseau : l'accusé de réception des trames de l'autre côté.
const ACK_NETWORK: u8 = 2;

/// Le genre d'une réponse de la poignée de main : l'accueil d'un joueur neuf.
const WELCOME: u8 = 1;
/// Le genre d'une réponse de la poignée de main : une reprise acceptée.
const RESUME_WELCOME: u8 = 2;
/// Le genre d'une réponse de la poignée de main : la réponse à une sonde.
const PROBE_RESPONSE: u8 = 3;

/// Le genre de la trame qui suit la réponse à une sonde : la version du jeu du serveur (depuis Macca 0.3.16).
const PROBE_GAME: u8 = 4;
/// Un acte de sa clé, signé par sa clé de secours ; une trame par acte.
const PROBE_DEED: u8 = 5;
/// La salle d'attente d'un serveur plein (depuis Macca 0.5.8).
const PROBE_WAITING: u8 = 6;
/// Une ressource regarde qui arrive (depuis Macca 0.8.0) : un lanceur peut frapper avant de démarrer le jeu.
const PROBE_FILTERED: u8 = 7;
/// La plus grande trame d'une sonde après la première.
pub(crate) const MAX_PROBE: usize = 1 + (1 << 10);
/// Les trames d'une sonde après la première : la version du jeu, huit actes, et de la place pour la suite.
pub(crate) const PROBE_FRAMES: usize = 16;

/// La taille d'une demande de fichier : l'empreinte de l'objet.
pub(crate) const REQUEST: usize = 32;
/// La taille de l'en-tête d'une réponse : le statut, l'empreinte, la taille.
pub(crate) const OBJECT_HEADER: usize = 1 + 32 + 8;

/// Le statut d'une réponse : l'objet suit.
pub(crate) const SENT_OBJECT: u8 = 0;
/// Le statut d'une réponse : l'empreinte n'est pas au dernier manifeste remis à ce joueur.
pub(crate) const OBJECT_OUTSIDE_MANIFEST: u8 = 1;
/// Le statut d'une réponse : le serveur ne peut pas lire l'objet en ce moment (il le refait) ; à redemander.
pub(crate) const UNAVAILABLE_OBJECT: u8 = 2;

const MAGIC: &[u8; 5] = b"MACCA";

/// Une trame prête à partir : sa longueur, puis ses octets. Codée une fois, partagée par tous ses destinataires.
pub(crate) fn frame_message(message: &Message, limits: &Limits) -> Result<Arc<[u8]>, Refusal> {
    let mut buffer = Vec::with_capacity(HEADER + 16 + message.weight());
    buffer.extend_from_slice(&[0; HEADER]);
    frame::encode(message, limits, &mut buffer)?;
    let length = (buffer.len() - HEADER) as u32;
    buffer[..HEADER].copy_from_slice(&length.to_le_bytes());
    Ok(buffer.into())
}

pub(crate) fn frame_bytes(bytes: &[u8]) -> Vec<u8> {
    let mut buffer = Vec::with_capacity(HEADER + bytes.len());
    buffer.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    buffer.extend_from_slice(bytes);
    buffer
}

/// Pourquoi la lecture d'un flux s'arrête.
#[derive(Debug)]
pub(crate) enum StreamReadError {
    /// L'autre côté a fini son flux, entre deux trames.
    End,
    /// La connexion est perdue ou fermée : sa raison.
    Cut(String),
    /// L'autre côté n'a pas respecté le cadrage.
    Protocol(String),
}

fn cut(e: ReadError) -> StreamReadError {
    match e {
        ReadError::ConnectionLost(e) => StreamReadError::Cut(reason_of(&e).1),
        other => StreamReadError::Protocol(format!("stream interrupted ({other})")),
    }
}

/// Lit le genre d'un flux (son premier octet).
pub(crate) async fn read_kind(stream: &mut RecvStream) -> Result<u8, StreamReadError> {
    let mut kind = [0u8; 1];
    match stream.read_exact(&mut kind).await {
        Ok(()) => Ok(kind[0]),
        Err(ReadExactError::FinishedEarly(_)) => Err(StreamReadError::Protocol("empty stream".to_owned())),
        Err(ReadExactError::ReadError(e)) => Err(cut(e)),
    }
}

/// Lit la trame suivante dans `buffer` : sa longueur est vérifiée (de 2 à `max`) avant d'agrandir le tampon.
pub(crate) async fn read(stream: &mut RecvStream, buffer: &mut Vec<u8>, max: usize) -> Result<(), StreamReadError> {
    let mut header = [0u8; HEADER];
    match stream.read_exact(&mut header).await {
        Ok(()) => {}
        Err(ReadExactError::FinishedEarly(0)) => return Err(StreamReadError::End),
        Err(ReadExactError::FinishedEarly(n)) => {
            return Err(StreamReadError::Protocol(format!("stream ended in the middle of a length ({n} bytes)")));
        }
        Err(ReadExactError::ReadError(e)) => return Err(cut(e)),
    }
    let length = u32::from_le_bytes(header) as usize;
    if !(2..=max).contains(&length) {
        return Err(StreamReadError::Protocol(format!("frame of {length} bytes (from 2 to {max})")));
    }
    buffer.clear();
    // Un gros message passé ne garde pas sa place pour toujours.
    if buffer.capacity() > 64 << 10 && length <= 64 << 10 {
        buffer.shrink_to(64 << 10);
    }
    buffer.resize(length, 0);
    match stream.read_exact(buffer).await {
        Ok(()) => Ok(()),
        Err(ReadExactError::FinishedEarly(_)) => {
            Err(StreamReadError::Protocol("stream ended in the middle of a frame".to_owned()))
        }
        Err(ReadExactError::ReadError(e)) => Err(cut(e)),
    }
}

/// Écrit une trame cadrée par tranches, chacune payée avant de partir au crédit commun des scripts et des poses.
pub(crate) async fn write(stream: &mut SendStream, frame: &[u8], credit: &Credit) -> Result<(), WriteError> {
    if credit.unlimited() {
        return stream.write_all(frame).await;
    }
    for chunk in frame.chunks(credit.chunk()) {
        credit.pay(chunk.len()).await;
        stream.write_all(chunk).await?;
    }
    Ok(())
}

/// Le début du flux de contrôle du joueur : son genre, puis le bonjour (sans option : le joueur a ses ressources).
pub(crate) fn bonjour() -> Vec<u8> {
    bonjour_with(0)
}

/// Le même, avec ces options ([`CONTENT_OPTION`]).
pub(crate) fn bonjour_with(options: u8) -> Vec<u8> {
    hello_from(crate::agreement::HELLO, frame::VERSION, options)
}

pub(crate) fn hello_from(protocol: u16, frames_version: u8, options: u8) -> Vec<u8> {
    let mut body = MAGIC.to_vec();
    body.extend_from_slice(&protocol.to_le_bytes());
    body.push(frames_version);
    body.push(options);
    let mut all = vec![CONTROL_STREAM];
    all.extend(frame_bytes(&body));
    all
}

/// Le protocole, la version des trames et les options annoncés par un bonjour. Celui du protocole 1, sans options, se
/// lit aussi : un joueur trop ancien reçoit le refus des versions, avec son message clair.
pub(crate) fn read_bonjour(body: &[u8]) -> Result<(u16, u8, u8), String> {
    // La magie, le protocole, la version des trames, puis les options (absentes au protocole 1).
    let options = match body.len() {
        8 => 0,
        9 => body[8],
        _ => return Err("unreadable handshake".to_owned()),
    };
    if body[..5] != *MAGIC {
        return Err("unreadable handshake".to_owned());
    }
    Ok((u16::from_le_bytes([body[5], body[6]]), body[7], options))
}

/// La trame de contrôle du contenu : le manifeste signé, puis le trousseau. Elle porte les clés de la session : à
/// effacer (`macca_resources::source::erase`) une fois écrite.
pub(crate) fn content_frame(manifest: &[u8], keyring: &[u8]) -> Vec<u8> {
    let body = 1 + 4 + manifest.len() + keyring.len();
    let mut buffer = Vec::with_capacity(HEADER + body);
    buffer.extend_from_slice(&(body as u32).to_le_bytes());
    buffer.push(CONTENT_CONTROL);
    buffer.extend_from_slice(&(manifest.len() as u32).to_le_bytes());
    buffer.extend_from_slice(manifest);
    buffer.extend_from_slice(keyring);
    buffer
}

/// Le manifeste et le trousseau d'une trame de contrôle.
pub(crate) fn read_content(body: &[u8]) -> Result<(&[u8], &[u8]), String> {
    match body {
        [CONTENT_CONTROL, l0, l1, l2, l3, rest @ ..] => {
            let length = u32::from_le_bytes([*l0, *l1, *l2, *l3]) as usize;
            if length > rest.len() {
                return Err(format!("resource list of {length} bytes in a frame of {}", body.len()));
            }
            Ok(rest.split_at(length))
        }
        [kind, ..] => Err(format!("unknown control frame kind {kind}")),
        [] => Err("empty control frame".to_owned()),
    }
}

/// La marque du contenu, cadrée, pour le flux des scripts : ce qui suit demande le manifeste `number`.
pub(crate) fn mark(number: u64) -> Arc<[u8]> {
    network_frame(MARK_NETWORK, number)
}

/// L'accusé de réception, cadré, pour le flux des scripts : `received_count` trames de
/// l'autre côté sont arrivées.
pub(crate) fn ack(received_count: u64) -> Arc<[u8]> {
    network_frame(ACK_NETWORK, received_count)
}

fn network_frame(kind: u8, n: u64) -> Arc<[u8]> {
    let mut body = vec![NETWORK, kind];
    body.extend_from_slice(&n.to_le_bytes());
    frame_bytes(&body).into()
}

/// Une trame du réseau dans le flux des scripts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Network {
    /// La marque du contenu (serveur → joueur) : ce qui suit demande le manifeste de ce numéro.
    Mark(u64),
    /// L'accusé de réception (les deux sens) : tant de trames de l'autre côté sont arrivées.
    Ack(u64),
}

/// Une trame du réseau (son premier octet à [`NETWORK`]).
pub(crate) fn read_network(body: &[u8]) -> Result<Network, String> {
    match body {
        [NETWORK, kind @ (MARK_NETWORK | ACK_NETWORK), n @ ..] if n.len() == 8 => {
            let n = u64::from_le_bytes(n.try_into().unwrap_or([0; 8]));
            Ok(if *kind == MARK_NETWORK { Network::Mark(n) } else { Network::Ack(n) })
        }
        [NETWORK, kind, ..] => Err(format!("unknown network frame kind {kind} ({} bytes)", body.len())),
        _ => Err("not a network frame".to_owned()),
    }
}

/// L'en-tête d'une réponse du flux des fichiers.
pub(crate) fn object_header(status: u8, hash: &[u8; 32], size: u64) -> [u8; OBJECT_HEADER] {
    let mut e = [0u8; OBJECT_HEADER];
    e[0] = status;
    e[1..33].copy_from_slice(hash);
    e[33..].copy_from_slice(&size.to_le_bytes());
    e
}

/// Le statut, l'empreinte et la taille d'une réponse.
pub(crate) fn read_header_object(e: &[u8; OBJECT_HEADER]) -> (u8, [u8; 32], u64) {
    let mut hash = [0u8; 32];
    hash.copy_from_slice(&e[1..33]);
    let mut size = [0u8; 8];
    size.copy_from_slice(&e[33..]);
    (e[0], hash, u64::from_le_bytes(size))
}

/// L'accueil d'un joueur, tel que le serveur le donne : son numéro, et son jeton de reprise et
/// le temps que le serveur lui garde sa place si la connexion se perd.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Welcome {
    pub player: u32,
    pub token: Token,
    pub ms_delay: u32,
}

/// L'accueil d'un joueur neuf. Il porte le jeton de reprise : à effacer une fois écrit.
pub(crate) fn welcome(player: u32, token: &Token, ms_delay: u32) -> Vec<u8> {
    let mut body = vec![WELCOME];
    body.extend_from_slice(&player.to_le_bytes());
    body.extend_from_slice(token.bytes());
    body.extend_from_slice(&ms_delay.to_le_bytes());
    let wrap_frame = frame_bytes(&body);
    macca_resources::source::erase(&mut body);
    wrap_frame
}

pub(crate) fn read_welcome(body: &[u8]) -> Result<Welcome, String> {
    match body {
        [WELCOME, n @ ..] if n.len() == 4 + 32 + 4 => Ok(Welcome {
            player: u32::from_le_bytes([n[0], n[1], n[2], n[3]]),
            token: Token::from_bytes(&n[4..36]),
            ms_delay: u32::from_le_bytes([n[36], n[37], n[38], n[39]]),
        }),
        _ => Err("the server answered the handshake with something unreadable".to_owned()),
    }
}

/// Ce que le joueur présente pour reprendre sa session, après le bonjour de la reprise.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Resume {
    /// Son numéro (sa `source`).
    pub player: u32,
    pub token: Token,
    /// Les trames du serveur qu'il a reçues (le serveur renvoie la suite).
    pub received_count: u64,
    /// Le numéro de son dernier contenu prêt (le serveur lui remet de nouveau le sien, s'il est plus récent).
    pub content: u64,
}

/// La trame de la reprise, cadrée. Elle porte le jeton : à effacer une fois écrite.
pub(crate) fn resume(r: &Resume) -> Vec<u8> {
    let mut body = Vec::with_capacity(4 + 32 + 16);
    body.extend_from_slice(&r.player.to_le_bytes());
    body.extend_from_slice(r.token.bytes());
    body.extend_from_slice(&r.received_count.to_le_bytes());
    body.extend_from_slice(&r.content.to_le_bytes());
    let wrap_frame = frame_bytes(&body);
    macca_resources::source::erase(&mut body);
    wrap_frame
}

pub(crate) fn read_resume(body: &[u8]) -> Result<Resume, String> {
    if body.len() != 4 + 32 + 16 {
        return Err(format!("protocol error: a resume request of {} bytes", body.len()));
    }
    let u64_ = |o: &[u8]| u64::from_le_bytes(o.try_into().unwrap_or([0; 8]));
    Ok(Resume {
        player: u32::from_le_bytes([body[0], body[1], body[2], body[3]]),
        token: Token::from_bytes(&body[4..36]),
        received_count: u64_(&body[36..44]),
        content: u64_(&body[44..52]),
    })
}

/// Ce que le jeu présente pour prendre la place que son lanceur tenait : le jeton ne suffit pas, il prouve la même identité.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct SeatRequest {
    pub player: u32,
    pub token: Token,
    pub proof: String,
}

/// La trame de la place, cadrée. Elle porte le jeton : à effacer une fois écrite.
pub(crate) fn seat(r: &SeatRequest) -> Vec<u8> {
    let mut body = Vec::with_capacity(4 + 32 + r.proof.len());
    body.extend_from_slice(&r.player.to_le_bytes());
    body.extend_from_slice(r.token.bytes());
    body.extend_from_slice(r.proof.as_bytes());
    let wrap_frame = frame_bytes(&body);
    macca_resources::source::erase(&mut body);
    wrap_frame
}

pub(crate) fn read_seat(body: &[u8]) -> Result<SeatRequest, String> {
    let unreadable = || format!("protocol error: an unreadable slot request ({} bytes)", body.len());
    let (player, rest) = body.split_first_chunk::<4>().ok_or_else(unreadable)?;
    let (token, proof) = rest.split_first_chunk::<32>().ok_or_else(unreadable)?;
    Ok(SeatRequest { player: u32::from_le_bytes(*player), token: Token::from_bytes(token), proof: std::str::from_utf8(proof).map_err(|_| unreadable())?.to_owned() })
}

/// La réponse à une reprise acceptée.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct AcceptedResume {
    pub player: u32,
    /// Les trames du joueur que le serveur a reçues (le joueur renvoie la suite).
    pub received_count: u64,
    /// Le nouveau jeton : l'ancien ne sert plus.
    pub token: Token,
    pub ms_delay: u32,
}

/// La réponse à une reprise acceptée, cadrée. Elle porte le nouveau jeton : à effacer une fois écrite.
pub(crate) fn accepted_resume(r: &AcceptedResume) -> Vec<u8> {
    let mut body = vec![RESUME_WELCOME];
    body.extend_from_slice(&r.player.to_le_bytes());
    body.extend_from_slice(&r.received_count.to_le_bytes());
    body.extend_from_slice(r.token.bytes());
    body.extend_from_slice(&r.ms_delay.to_le_bytes());
    let wrap_frame = frame_bytes(&body);
    macca_resources::source::erase(&mut body);
    wrap_frame
}

pub(crate) fn read_resume_accepted(body: &[u8]) -> Result<AcceptedResume, String> {
    match body {
        [RESUME_WELCOME, n @ ..] if n.len() == 4 + 8 + 32 + 4 => Ok(AcceptedResume {
            player: u32::from_le_bytes([n[0], n[1], n[2], n[3]]),
            received_count: u64::from_le_bytes(n[4..12].try_into().unwrap_or([0; 8])),
            token: Token::from_bytes(&n[12..44]),
            ms_delay: u32::from_le_bytes([n[44], n[45], n[46], n[47]]),
        }),
        _ => Err("the server answered the resume with something unreadable".to_owned()),
    }
}

/// La réponse à une sonde : les joueurs connectés et les places.
pub(crate) fn probe_response(players: u32, slots: u32) -> Vec<u8> {
    let mut body = vec![PROBE_RESPONSE];
    body.extend_from_slice(&players.to_le_bytes());
    body.extend_from_slice(&slots.to_le_bytes());
    frame_bytes(&body)
}

pub(crate) fn read_response_probe(body: &[u8]) -> Result<(u32, u32), String> {
    match body {
        [PROBE_RESPONSE, j0, j1, j2, j3, p0, p1, p2, p3] => {
            Ok((u32::from_le_bytes([*j0, *j1, *j2, *j3]), u32::from_le_bytes([*p0, *p1, *p2, *p3])))
        }
        _ => Err("the server answered the probe with something unreadable".to_owned()),
    }
}

/// Ceux qui attendent une place, et combien peuvent encore les rejoindre (0 : plein pour de bon).
pub(crate) fn probe_waiting(waiting: u32, room: u32) -> Vec<u8> {
    let mut body = vec![PROBE_WAITING];
    body.extend_from_slice(&waiting.to_le_bytes());
    body.extend_from_slice(&room.to_le_bytes());
    frame_bytes(&body)
}

pub(crate) fn read_probe_waiting(body: &[u8]) -> Option<(u32, u32)> {
    let [PROBE_WAITING, w0, w1, w2, w3, r0, r1, r2, r3] = body else { return None };
    Some((u32::from_le_bytes([*w0, *w1, *w2, *w3]), u32::from_le_bytes([*r0, *r1, *r2, *r3])))
}

/// Une ressource regarde qui arrive. Sans cette trame, un lanceur démarre le jeu tout de suite, comme avec un serveur d'avant.
pub(crate) fn probe_filtered() -> Vec<u8> {
    frame_bytes(&[PROBE_FILTERED, 1])
}

pub(crate) fn read_probe_filtered(body: &[u8]) -> bool {
    matches!(body, [PROBE_FILTERED, 1])
}

/// La version du jeu, dans sa trame à elle : un programme d'avant lit la première et s'en va, un serveur d'avant n'envoie pas la seconde.
pub(crate) fn probe_game(version: &str) -> Vec<u8> {
    let mut body = vec![PROBE_GAME];
    body.extend_from_slice(version.as_bytes());
    frame_bytes(&body)
}

/// Les actes du serveur. Un acte trop long pour une trame ne part pas.
pub(crate) fn probe_succession(deeds: &[String]) -> Vec<u8> {
    deeds.iter().filter(|d| d.len() < MAX_PROBE).flat_map(|d| frame_bytes(&[&[PROBE_DEED][..], d.as_bytes()].concat())).collect()
}

/// L'acte de cette trame ; `None` : elle dit autre chose.
pub(crate) fn read_probe_deed(body: &[u8]) -> Option<String> {
    let [PROBE_DEED, text @ ..] = body else { return None };
    std::str::from_utf8(text).ok().map(str::to_owned)
}

pub(crate) fn read_probe_game(body: &[u8]) -> Option<String> {
    let [PROBE_GAME, name @ ..] = body else { return None };
    std::str::from_utf8(name).ok().filter(|n| macca_resources::game_version::valid(n)).map(str::to_owned)
}

/// Une connexion perdue ainsi se reprend : tombée d'elle-même, sans fermeture exprès, ou fermée par l'autre côté avec
/// le code de la reprise (une tentative abandonnée). Toute autre fermeture ne se reprend pas.
pub(crate) fn resumable(e: &ConnectionError) -> bool {
    match e {
        ConnectionError::TimedOut
        | ConnectionError::Reset
        | ConnectionError::TransportError(_)
        | ConnectionError::ConnectionClosed(_)
        | ConnectionError::CidsExhausted => true,
        ConnectionError::ApplicationClosed(f) => Closing::from(f.error_code.into_inner()) == Some(Closing::Resume),
        _ => false,
    }
}

/// La fermeture et sa raison, telles que la couche les reçoit (en anglais, comme ses autres messages).
pub(crate) fn reason_of(e: &ConnectionError) -> (Option<Closing>, String) {
    match e {
        ConnectionError::ApplicationClosed(f) => {
            let closing = Closing::from(f.error_code.into_inner());
            let reason = String::from_utf8_lossy(&f.reason).into_owned();
            (closing, if reason.is_empty() { "connection closed".to_owned() } else { reason })
        }
        ConnectionError::TimedOut => (None, "connection timed out".to_owned()),
        ConnectionError::Reset => (None, "connection reset by the other side".to_owned()),
        ConnectionError::LocallyClosed => (None, "connection closed".to_owned()),
        ConnectionError::VersionMismatch => (Some(Closing::Version), "QUIC version mismatch".to_owned()),
        other => (None, format!("connection lost ({other})")),
    }
}

/// Une raison de fermeture assez courte pour tenir dans un paquet (coupée sur un caractère entier).
pub(crate) fn short_reason(reason: &str) -> &[u8] {
    let mut end = reason.len().min(400);
    while !reason.is_char_boundary(end) {
        end -= 1;
    }
    &reason.as_bytes()[..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_handle() {
        let b = bonjour();
        assert_eq!(b[0], CONTROL_STREAM);
        assert_eq!(u32::from_le_bytes(b[1..5].try_into().unwrap()) as usize, b.len() - 5);
        assert_eq!(read_bonjour(&b[5..]), Ok((crate::PROTOCOL, frame::VERSION, 0)));
        let with = bonjour_with(CONTENT_OPTION);
        assert_eq!(read_bonjour(&with[5..]), Ok((crate::PROTOCOL, frame::VERSION, CONTENT_OPTION)));
        // Le bonjour du protocole 1, sans options : lu, pour que le refus des versions soit clair.
        assert_eq!(read_bonjour(b"MACCA\x01\x00\x01"), Ok((1, 1, 0)));
        assert!(read_bonjour(b"MACCB\x01\x00\x01").is_err() && read_bonjour(b"MACCA\x01\x00").is_err());
        assert!(read_bonjour(b"MACCA\x02\x00\x01\x01\x00").is_err());
        let token = Token::from_bytes(&[9; 32]);
        let w = welcome(70_000, &token, 30_000);
        let read = read_welcome(&w[4..]).unwrap();
        assert_eq!((read.player, read.token.bytes(), read.ms_delay), (70_000, &[9; 32], 30_000));
        assert!(read_welcome(&[1, 0, 0, 0, 0]).is_err(), "l'accueil du protocole 2, sans jeton");
        assert!(read_welcome(&w[5..]).is_err());
    }

    /// Une trame d'une autre longueur est refusée.
    #[test]
    fn resume_probe_and_ack() {
        let r = Resume { player: 7, token: Token::from_bytes(&[3; 32]), received_count: 1 << 40, content: 12 };
        let t = resume(&r);
        assert_eq!(u32::from_le_bytes(t[..4].try_into().unwrap()) as usize, t.len() - 4);
        assert!(t.len() - 4 <= MAX_HANDLE);
        assert_eq!(read_resume(&t[4..]), Ok(r));
        assert!(read_resume(&t[5..]).is_err());
        let a = AcceptedResume { player: 7, received_count: 99, token: Token::from_bytes(&[4; 32]), ms_delay: 5_000 };
        let t = accepted_resume(&a);
        assert!(t.len() - 4 <= MAX_HANDLE);
        assert_eq!(read_resume_accepted(&t[4..]), Ok(a));
        assert!(read_resume_accepted(&t[5..]).is_err() && read_resume_accepted(&welcome(1, &Token::from_bytes(&[0; 32]), 1)[4..]).is_err());
        let s = probe_response(3, 64);
        assert_eq!(read_response_probe(&s[4..]), Ok((3, 64)));
        let w = probe_waiting(6, 58);
        assert_eq!(read_probe_waiting(&w[4..]), Some((6, 58)));
        assert_eq!((read_probe_waiting(&s[4..]), read_probe_game(&w[4..]), read_probe_deed(&w[4..])), (None, None, None));
        assert!(read_response_probe(&s[5..]).is_err());
        let g = probe_game(macca_resources::game_version::FIRST);
        assert!(g.len() - 4 <= MAX_HANDLE && macca_resources::game_version::MAX < MAX_HANDLE);
        assert_eq!(read_probe_game(&g[4..]).as_deref(), Some(macca_resources::game_version::FIRST));
        assert!(read_probe_game(&s[4..]).is_none() && read_probe_game(&[PROBE_GAME, b'A', 0xff]).is_none() && read_probe_game(&[]).is_none());
        assert!(read_probe_filtered(&probe_filtered()[4..]) && !read_probe_filtered(&w[4..]) && !read_probe_filtered(&[PROBE_FILTERED, 0]) && !read_probe_filtered(&[]));
    }

    #[test]
    fn a_slot_request_reads_back() {
        let r = SeatRequest { player: 7, token: Token::draw().unwrap(), proof: "proof:ed25519:ab:cd".to_owned() };
        assert_eq!(read_seat(&seat(&r)[4..]), Ok(r));
        for bad in [&[][..], &[0; 35], &[0xff; 40]] {
            assert!(read_seat(bad).is_err(), "{} octets", bad.len());
        }
        let ac = ack(1 << 33);
        assert_eq!(read_network(&ac[4..]), Ok(Network::Ack(1 << 33)));
        assert_eq!(read_network(&mark(5)[4..]), Ok(Network::Mark(5)));
        assert!(read_network(&[NETWORK, ACK_NETWORK, 1]).is_err() && read_network(&[NETWORK, 9, 0, 0, 0, 0, 0, 0, 0, 0]).is_err());
        assert!(resumable(&ConnectionError::TimedOut) && !resumable(&ConnectionError::LocallyClosed));
    }

    #[test]
    fn content_mark_and_files() {
        let c = content_frame(b"manifeste", b"cles");
        assert_eq!(u32::from_le_bytes(c[..4].try_into().unwrap()) as usize, c.len() - 4);
        assert_eq!(read_content(&c[4..]), Ok((&b"manifeste"[..], &b"cles"[..])));
        assert!(read_content(&[CONTENT_CONTROL, 99, 0, 0, 0, 1]).is_err());
        assert!(read_content(&[7]).is_err() && read_content(&[]).is_err());
        let m = mark(1 << 40);
        assert_eq!(m[4], NETWORK);
        assert_eq!(read_network(&m[4..]), Ok(Network::Mark(1 << 40)));
        assert!(read_network(&[NETWORK, 9, 0]).is_err() && read_network(&[NETWORK, MARK_NETWORK, 1]).is_err());
        let e = object_header(OBJECT_OUTSIDE_MANIFEST, &[7; 32], 1 << 33);
        assert_eq!(read_header_object(&e), (OBJECT_OUTSIDE_MANIFEST, [7; 32], 1 << 33));
    }

    #[test]
    fn framed_frame() {
        let m = Message::Welcome { id: 3 };
        let t = frame_message(&m, &Limits::DEFAULT).unwrap();
        assert_eq!(&t[..], [3, 0, 0, 0, 1, 6, 3]);
        let too_many = Message::Command { text: "x".repeat(20 << 10) };
        assert!(frame_message(&too_many, &Limits::DEFAULT).is_err());
        assert_eq!(short_reason(&"é".repeat(300)).len(), 400);
        assert_eq!(short_reason(&format!("a{}", "é".repeat(300))).len(), 399);
    }
}
