//! Télécharger avant d'entrer, par le port du jeu : un lanceur, le jeu fermé, reçoit la liste signée du serveur, puis chaque objet qu'il demande, d'où il en était. Personne n'est compté, et rien
//! ne se lit : tout est chiffré, les clés ne viennent qu'à l'accueil, une fois le joueur accepté. Cette ligne mesure ce que porte le chemin ([`crate::line`]) : loin du serveur ou en Wi-Fi,
//! elle va plusieurs fois plus vite que le web, que chaque paquet perdu ralentit.

use std::io::{Error, ErrorKind, Read, Seek, SeekFrom};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use macca_content::Hash;
use quinn::{ReadExactError, RecvStream, SendStream};
use tokio::time::timeout;

use crate::agreement::{self, Announcement};
use crate::identity::PublicKey;
use crate::server::{FilesBudget, Outage, Shared, next_request, send_object};
use crate::{Closing, Settings, content, stream};

/// Une demande : l'empreinte de l'objet, et l'octet d'où il reprend.
const REQUEST: usize = 32 + 8;
/// Ce qu'une demande coûte au débit, en octets, comme par le web : des milliers de petites ne prennent pas le processeur du serveur.
pub const REQUEST_COST: usize = 4 << 10;
/// Un lanceur qui ne demande plus rien tient une place pour rien.
const IDLE: Duration = Duration::from_secs(30);
/// Un morceau en plus de temps que cela : ce lanceur ne lit pas.
const CHUNK_TIME: Duration = Duration::from_secs(20);
/// Un serveur qui démarre prépare ses fichiers : le lanceur attend la liste, connecté. Un peu plus que sa patience la plus longue : c'est à lui de renoncer.
const STARTING: Duration = Duration::from_secs(11 * 60);
/// Chez le joueur : l'ouverture, puis le silence au milieu d'un objet. Avant un objet, le serveur relit celui-ci en entier, une fois : un gros, sur un disque lent, prend du temps.
const OPENING: Duration = Duration::from_secs(5);
const SILENCE: Duration = Duration::from_secs(10);
const ANSWER: Duration = Duration::from_secs(30);

/// Le serveur : la liste, puis les objets, dans l'ordre des demandes. L'erreur est celle que le lanceur a lue.
pub(crate) async fn serve(shared: &Arc<Shared>, connection: &quinn::Connection, (mut send, mut requests): (SendStream, RecvStream)) -> Result<(), String> {
    let refuse = |closing: Closing, reason: &str| {
        connection.close(closing.code().into(), reason.as_bytes());
        Err(reason.to_owned())
    };
    let Some(content) = shared.content.clone().filter(|_| shared.settings.downloads) else {
        return refuse(Closing::Protocol, "this server gives its files once the game is running");
    };
    let mut published = content.subscribe();
    let ready = tokio::select! {
        p = timeout(STARTING, content::wait(&mut published, content.generation(), true)) => p.ok().flatten(),
        _ = connection.closed() => return Ok(()),
    };
    let Some(preparation) = ready else { return refuse(Closing::Stop, "the server is still preparing its files") };
    let Some(place) = FilesBudget(shared.clone()).place(connection.remote_address().ip(), false) else { return refuse(Closing::Full, "too many downloads at once") };
    let network = |e: quinn::WriteError| e.to_string();
    send.write_all(&stream::content_frame(&preparation.manifest, &[])).await.map_err(network)?;
    let mut clock = None;
    loop {
        let mut request = [0u8; REQUEST];
        match timeout(IDLE, next_request(&mut requests, &mut request, &mut clock)).await {
            Ok(Ok(())) => {}
            Ok(Err(ReadExactError::FinishedEarly(n))) if n > 0 => return refuse(Closing::Protocol, "protocol error: file request cut"),
            // Il a tout, il est parti, ou il se tait.
            _ => break,
        }
        clock.get_or_insert_with(crate::clock::Fine::hold);
        let (hash, from) = request.split_at(32);
        let (hash, from) = (Hash(hash.try_into().unwrap_or_default()), u64::from_le_bytes(from.try_into().unwrap_or_default()));
        tokio::time::sleep(place.charge(REQUEST_COST)).await;
        let (p, c) = (preparation.clone(), content.clone());
        let open = tokio::task::spawn_blocking(move || {
            let (mut file, size) = c.open(&p, &hash)?.ok()?;
            file.seek(SeekFrom::Start(from)).ok()?;
            Some((file, size))
        });
        let status = match (preparation.object_size(&hash), open.await.ok().flatten()) {
            (Some(size), _) if from > size => stream::OBJECT_OUTSIDE_MANIFEST,
            (Some(_), Some((file, size))) => {
                let left = size - from;
                let most = CHUNK_TIME * u32::try_from(2 + (left >> 16)).unwrap_or(u32::MAX);
                match timeout(most, send_object(&mut send, |n| place.pay(n), &hash.0, file, left)).await {
                    Ok(Ok(())) => continue,
                    Ok(Err(Outage::Network(e))) => return Err(e),
                    // Parti à moitié : la suite ne se relirait plus.
                    Ok(Err(Outage::Disk(e))) => {
                        tracing::warn!("{}", macca_locales::say("download_cut", &[&hash.hex(), &e]));
                        return refuse(Closing::Stop, "the server could not read one of its files");
                    }
                    Err(_) => return refuse(Closing::Stop, "the player does not read its files"),
                }
            }
            // Le serveur refait cet objet.
            (Some(_), None) => stream::UNAVAILABLE_OBJECT,
            (None, _) => stream::OBJECT_OUTSIDE_MANIFEST,
        };
        send.write_all(&stream::object_header(status, &hash.0, 0)).await.map_err(network)?;
    }
    let _ = send.finish();
    let _ = timeout(Duration::from_secs(1), send.stopped()).await;
    connection.close(Closing::End.code().into(), b"downloaded");
    Ok(())
}

/// Ce que le serveur répond à une demande.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Tant d'octets suivent, à lire sur la ligne.
    Sent(u64),
    /// Sa liste a changé : il ne l'a plus.
    Gone,
    /// Il refait cet objet : à redemander.
    Busy,
}

/// La ligne d'un téléchargement, chez le joueur. Ses appels attendent : un fil lui est consacré. (Un délai se crée dans le moteur, d'où les `async` : ailleurs, il l'arrête net.)
pub struct Download {
    runtime: tokio::runtime::Runtime,
    point: quinn::Endpoint,
    connection: quinn::Connection,
    requests: SendStream,
    answers: RecvStream,
}

impl Download {
    /// Se connecte, et reçoit la liste signée. Un serveur qui démarre la fait attendre, `patience` au plus ; un serveur d'avant la 0.8.1, ou qui ne donne rien avant l'entrée, refuse.
    pub fn open(address: SocketAddr, key: PublicKey, patience: Duration) -> Result<(Download, Vec<u8>), String> {
        // Un fil à elle : les accusés partent pendant que celui du joueur écrit sur le disque.
        let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(1).thread_name("macca-files").enable_all().build().map_err(|e| e.to_string())?;
        let settings = Settings { handle_delay: OPENING, ..Settings::default() };
        let (point, config) = crate::client::dialer(&runtime, address, &Arc::new(crate::identity::Checker::new(key.pinned())), &settings)?;
        let (connection, requests, answers, list) = runtime.block_on(async {
            let dial = async {
                let connection = point.connect_with(config, address, crate::TLS_NAME).map_err(|e| e.to_string())?.await.map_err(|e| stream::reason_of(&e).1)?;
                let (mut requests, mut answers) = connection.open_bi().await.map_err(|e| stream::reason_of(&e).1)?;
                let announced = agreement::negotiated(&connection);
                let hello = agreement::opening(announced, stream::bonjour_with(stream::DOWNLOAD_OPTION), &settings.announces);
                requests.write_all(&hello).await.map_err(|e| e.to_string())?;
                if announced && let Ok(theirs) = Announcement::receive(&mut answers).await {
                    agreement::agree(&theirs, &settings.announces)?;
                }
                Ok::<_, String>((connection, requests, answers))
            };
            let slow = |_| format!("the server at {address} did not answer in time");
            let (connection, requests, mut answers) = timeout(OPENING, dial).await.map_err(slow)??;
            let mut frame = Vec::new();
            let read = timeout(patience, stream::read(&mut answers, &mut frame, stream::MAX_CONTROL)).await.map_err(slow)?;
            read.map_err(|e| connection.close_reason().map_or_else(|| format!("{e:?}"), |c| stream::reason_of(&c).1))?;
            let list = stream::read_content(&frame)?.0.to_vec();
            Ok::<_, String>((connection, requests, answers, list))
        })?;
        Ok((Download { runtime, point, connection, requests, answers }, list))
    }

    /// Demande cet objet, à partir de cet octet. Les réponses viennent dans l'ordre des demandes ; en faire d'avance épargne un aller-retour à chacune.
    pub fn ask(&mut self, hash: &Hash, from: u64) -> Result<(), Error> {
        let mut request = [0u8; REQUEST];
        request[..32].copy_from_slice(&hash.0);
        request[32..].copy_from_slice(&from.to_le_bytes());
        self.runtime.block_on(async { timeout(SILENCE, self.requests.write_all(&request)).await }).map_err(|_| Error::from(ErrorKind::TimedOut))?.map_err(Error::other)
    }

    /// La réponse à la plus ancienne des demandes, qui était pour cet objet.
    pub fn answer(&mut self, hash: &Hash) -> Result<Answer, Error> {
        let mut header = [0u8; stream::OBJECT_HEADER];
        let read = self.runtime.block_on(async { timeout(ANSWER, self.answers.read_exact(&mut header)).await });
        read.map_err(|_| Error::from(ErrorKind::TimedOut))?.map_err(Error::other)?;
        match stream::read_header_object(&header) {
            (stream::SENT_OBJECT, told, size) if told == hash.0 => Ok(Answer::Sent(size)),
            (stream::OBJECT_OUTSIDE_MANIFEST, told, _) if told == hash.0 => Ok(Answer::Gone),
            (stream::UNAVAILABLE_OBJECT, told, _) if told == hash.0 => Ok(Answer::Busy),
            _ => Err(ErrorKind::InvalidData.into()),
        }
    }
}

/// Les octets de l'objet annoncé par [`Download::answer`] ; au-delà de sa taille viendrait la réponse suivante.
impl Read for Download {
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize, Error> {
        match self.runtime.block_on(async { timeout(SILENCE, self.answers.read(buffer)).await }) {
            Ok(Ok(n)) => Ok(n.unwrap_or(0)),
            Ok(Err(e)) => Err(Error::other(e)),
            Err(_) => Err(ErrorKind::TimedOut.into()),
        }
    }
}

impl Drop for Download {
    fn drop(&mut self) {
        self.connection.close(Closing::End.code().into(), b"downloaded");
        let _ = self.runtime.block_on(async { timeout(Duration::from_millis(200), self.point.wait_idle()).await });
    }
}
