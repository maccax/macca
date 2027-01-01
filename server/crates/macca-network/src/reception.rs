//! Le code des ressources chez le joueur, reçu par la connexion : le manifeste est vérifié contre la clé prouvée avant
//! toute autre lecture, seuls les objets manquants sont demandés, chacun vérifié puis gardé chiffré. Le contenu prêt
//! passe à la couche à sa marque, jamais avant ; il vit au-dessus des connexions et survit à une reprise.

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use macca_content::{Hash, CheckedManifest, Reserve, Keyring, SourceMemory};
use macca_resources::scriptings::Catalog;
use macca_resources::source::Plain;
use quinn::{RecvStream, SendStream};
use tokio::sync::watch;

use crate::client::ClientShared;
use crate::stream::{self, StreamReadError};
use crate::identity::PublicKey;

/// Les demandes de fichiers en vol à la fois : un serveur a des milliers de petits fichiers, et seize par aller-retour, à cent millisecondes, c'étaient cent cinquante par seconde au plus.
const IN_FLIGHT: usize = 256;
/// Au-delà de tant d'octets demandés, une seule demande d'avance : quand un manifeste plus récent arrive, ce qui est demandé se lit jusqu'au bout.
const IN_FLIGHT_BYTES: u64 = 4 << 20;

/// Un objet que le serveur ne peut pas lire en ce moment (il le refait) se redemande, au plus tant de fois.
const MAX_TESTS: u32 = 5;

/// Un objet se lit par morceaux de cette taille : chacun compte comme un progrès de la réception.
const READ_CHUNK: usize = 64 << 10;

/// Le contenu chez le joueur : sa réserve, le dernier contenu prêt, le dernier progrès.
pub(crate) struct ClientContent {
    pub(crate) reserve: Reserve,
    /// Le dernier contenu prêt (tous ses fichiers reçus et vérifiés).
    pub(crate) ready: watch::Sender<Option<Ready>>,
    /// Le dernier progrès de la réception (un manifeste, un objet) : sans progrès pendant `delay`, elle échoue.
    pub(crate) progress: Mutex<Instant>,
    pub(crate) delay: Duration,
    /// Avant la première liste, le serveur prépare peut-être encore ses fichiers : on l'attend plus longtemps.
    pub(crate) list_delay: Duration,
    /// Où en est le téléchargement, pour l'écran de chargement du jeu.
    pub(crate) tracked: Arc<Tracked>,
    /// Le rang du dernier manifeste reçu, et celui du dernier traité jusqu'au bout
    /// (prêt, ou sans rien de neuf) : une connexion reprise traite de nouveau celui qui ne l'était pas.
    received_watch: AtomicU64,
    pub(crate) handled: AtomicU64,
}

/// Où en est la réception du contenu en cours, lisible de n'importe
/// quel fil pendant que la connexion l'attend (`macca-net` le dit au jeu, qui le montre au joueur).
#[derive(Debug, Default)]
pub struct Tracked {
    /// Ce qui manquait à la réserve pour ce contenu : les objets, et leurs octets.
    pub objects_to_receive: AtomicU64,
    pub bytes_to_receive: AtomicU64,
    /// Ce qui est arrivé de ces objets.
    pub received_objects: AtomicU64,
    pub received_bytes: AtomicU64,
    /// Ce que ce contenu compte, sans les fichiers du jeu : ressources, fichiers, octets en clair.
    pub resources: AtomicU64,
    pub files: AtomicU64,
    pub bytes: AtomicU64,
}

/// Un contenu prêt (tous ses objets sont là) : le numéro de son manifeste, ses fichiers, et le catalogue de ce qui s'en lit déjà. Avant l'acceptation du joueur, ce n'est
/// que l'écran de chargement.
#[derive(Clone)]
pub(crate) struct Ready {
    pub number: u64,
    pub catalog: Arc<Catalog>,
    pub source: Arc<SourceMemory>,
}

/// Un contenu reçu sur le flux de contrôle, pas encore vérifié, et son rang parmi ceux reçus.
pub(crate) struct ReceivedContent {
    pub(crate) rank: u64,
    manifest: Vec<u8>,
    keyring: Plain,
}

impl ClientContent {
    pub(crate) fn new(reserve: Reserve, [delay, list_delay]: [Duration; 2], tracked: Arc<Tracked>) -> ClientContent {
        ClientContent {
            reserve,
            ready: watch::channel(None).0,
            progress: Mutex::new(Instant::now()),
            delay,
            list_delay,
            tracked,
            received_watch: AtomicU64::new(0),
            handled: AtomicU64::new(0),
        }
    }

    pub(crate) fn advance(&self) {
        *self.progress.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
    }

    /// Pourquoi on n'attend plus, si c'est le cas : le serveur n'a pas fini de préparer ses fichiers, ou ceux qu'il envoie ne descendent plus. (Le 27/12/2026, 1,5 Go à préparer : le jeu renonçait après 30 s, en disant que
    /// ses fichiers étaient refusés.)
    pub(crate) fn given_up(&self) -> Option<String> {
        let still = self.still();
        if self.received_watch.load(SeqCst) == 0 {
            (still > self.list_delay).then(|| "the server is still preparing its files".to_owned())
        } else {
            (still > self.delay).then(|| format!("the files from the server did not progress for {} s", self.delay.as_secs()))
        }
    }

    /// Depuis combien de temps rien n'a avancé.
    pub(crate) fn still(&self) -> Duration {
        self.progress.lock().unwrap_or_else(|e| e.into_inner()).elapsed()
    }
}

/// Lit le flux de contrôle d'une connexion : chaque contenu reçu remplace le précédent qui n'est pas encore traité.
pub(crate) async fn read_control(
    p: Arc<ClientShared>,
    content: Arc<ClientContent>,
    connection: quinn::Connection,
    mut control: RecvStream,
    received_watch: watch::Sender<Option<Arc<ReceivedContent>>>,
) {
    let mut buffer = Vec::new();
    loop {
        match stream::read(&mut control, &mut buffer, stream::MAX_CONTROL).await {
            Ok(()) => {}
            Err(StreamReadError::End | StreamReadError::Cut(..)) => return,
            Err(StreamReadError::Protocol(e)) => {
                let reason = format!("protocol error on the control stream: {e}");
                p.close_here(&connection, crate::Closing::Protocol, &reason);
                return;
            }
        }
        let read = stream::read_content(&buffer).map(|(m, t)| ReceivedContent {
            rank: content.received_watch.fetch_add(1, SeqCst) + 1,
            manifest: m.to_vec(),
            keyring: Plain::new(t.to_vec()),
        });
        // (La trame porte les clés de la session.)
        macca_resources::source::erase(&mut buffer);
        match read {
            Ok(received) => {
                p.counters.manifests.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                content.advance();
                received_watch.send_replace(Some(Arc::new(received)));
            }
            Err(e) => {
                p.close_here(&connection, crate::Closing::Protocol, &format!("protocol error on the control stream: {e}"));
                return;
            }
        }
    }
}

/// Tient le contenu du joueur sur le flux des fichiers d'une connexion : chaque manifeste vérifié, ses objets manquants
/// demandés et gardés, puis prêt ; au premier prêt, la réserve se range. La connexion tombée, la tâche s'arrête.
pub(crate) async fn hold(
    p: Arc<ClientShared>,
    content: Arc<ClientContent>,
    key: PublicKey,
    mut received_watch: watch::Receiver<Option<Arc<ReceivedContent>>>,
    (mut requests, mut responses): (SendStream, RecvStream),
    connection: quinn::Connection,
) {
    // Une connexion reprise : le dernier manifeste reçu, s'il n'a pas été traité jusqu'au bout, l'est maintenant.
    if received_watch.borrow().as_ref().is_some_and(|r| r.rank > content.handled.load(SeqCst)) {
        received_watch.mark_changed();
    }
    loop {
        tokio::select! {
            change = received_watch.changed() => {
                if change.is_err() {
                    return;
                }
            }
            // (Le manifeste suivant sera pour la tâche de la connexion reprise.)
            _ = connection.closed() => return,
        }
        let Some(received) = received_watch.borrow_and_update().clone() else { continue };
        match apply(&p, &content, key, &received, &mut requests, &mut responses, &received_watch).await {
            Ok(None) => {}
            Ok(Some((ready, m))) => {
                content.handled.fetch_max(received.rank, SeqCst);
                let last = content.ready.borrow().as_ref().map_or(0, |p| p.number);
                if ready.number > last {
                    let first = last == 0;
                    p.counters.content.fetch_max(ready.number, std::sync::atomic::Ordering::Relaxed);
                    content.ready.send_replace(Some(ready));
                    //  Qui attend la couche (macca-net) peut prendre le nouveau catalogue.
                    p.wake();
                    if first {
                        let reserve = content.reserve.clone();
                        let removed = tokio::task::spawn_blocking(move || reserve.cleanup(&m)).await.unwrap_or(0);
                        tracing::debug!("contenu : {removed} objet(s) d'anciennes versions retiré(s) de la réserve");
                    }
                }
            }
            Err(reason) => {
                // La connexion est tombée : la reprise s'en occupe, et cette réception reprendra sur la suivante.
                if connection.close_reason().is_some() {
                    return;
                }
                tracing::warn!("contenu : {reason}");
                p.close_here(&connection, crate::Closing::Protocol, &reason);
                return;
            }
        }
    }
}

/// Un manifeste reçu, jusqu'au contenu prêt. `Ok(None)` : un manifeste plus récent est arrivé entre-temps (il sera
/// traité au tour suivant) ; une erreur ferme la connexion.
async fn apply(
    p: &ClientShared,
    content: &ClientContent,
    key: PublicKey,
    received: &ReceivedContent,
    requests: &mut SendStream,
    responses: &mut RecvStream,
    received_watch: &watch::Receiver<Option<Arc<ReceivedContent>>>,
) -> Result<Option<(Ready, CheckedManifest)>, String> {
    let start = Instant::now();
    let reserve = content.reserve.clone();
    let manifest = received.manifest.clone();
    let checked = tokio::task::spawn_blocking(move || {
        let m = reserve.verify(&manifest, key.bytes())?;
        let missing = reserve.missing(&m);
        Ok::<_, macca_content::Refusal>((m, missing))
    })
    .await
    .map_err(|e| e.to_string())?;
    let (m, missing) = checked.map_err(|refusal| format!("the server's resource list was refused: {refusal}"))?;
    let m = Arc::new(m);
    let number = m.number;
    let (objects, bytes) = (missing.hashes.len(), missing.bytes);
    let s = &content.tracked;
    s.received_objects.store(0, Relaxed);
    s.received_bytes.store(0, Relaxed);
    s.objects_to_receive.store(objects as u64, Relaxed);
    s.bytes_to_receive.store(bytes, Relaxed);
    let listed = || m.resources.iter().flat_map(|r| &r.files).filter(|f| f.kind != macca_content::Kind::Stream);
    s.resources.store(m.resources.len() as u64, Relaxed);
    s.files.store(listed().count() as u64, Relaxed);
    s.bytes.store(listed().map(|f| f.size).sum(), Relaxed);
    if !download(p, content, &m, missing.hashes, requests, responses, received_watch).await? {
        return Ok(None);
    }
    let keyring =
        Keyring::decode(&received.keyring).map_err(|refusal| format!("the session keys were refused: {refusal}"))?;
    let reserve = content.reserve.clone();
    let m = Arc::try_unwrap(m).unwrap_or_else(|m| (*m).clone());
    let kept = m.clone();
    let done = tokio::task::spawn_blocking(move || {
        reserve.remember(&m);
        let source = Arc::new(reserve.source(m, keyring));
        (Catalog::from_memory(source.clone()), source)
    });
    let (catalog, source) = done.await.map_err(|e| e.to_string())?;
    for (name, e) in &catalog.errors {
        tracing::warn!("contenu : {name} : {e}");
    }
    tracing::info!(
        "contenu : manifeste {number} prêt, {} ressource(s) dont {} lisible(s) ; {objects} objet(s) reçu(s) ({bytes} octets) en {:.0} ms",
        kept.resources.len(),
        catalog.manifests.len(),
        start.elapsed().as_secs_f64() * 1000.0
    );
    Ok(Some((Ready { number, catalog: Arc::new(catalog), source }, kept)))
}

/// Peut-on demander un objet de plus ? Celui qui se lit n'est plus dans la file : il en faut deux pour ne jamais attendre le suivant.
fn more(in_flight: &VecDeque<(Hash, u64)>) -> bool {
    in_flight.len() < 2 || in_flight.len() < IN_FLIGHT && in_flight.iter().map(|e| e.1).sum::<u64>() < IN_FLIGHT_BYTES
}

/// Demande les objets manquants et garde chacun, vérifié. Faux : un manifeste plus récent est arrivé (le serveur a
/// refusé un objet de celui-ci) ; les réponses déjà en route sont lues jusqu'au bout, pour garder le flux en ordre.
async fn download(
    p: &ClientShared,
    content: &ClientContent,
    m: &Arc<CheckedManifest>,
    missing: Vec<Hash>,
    requests: &mut SendStream,
    responses: &mut RecvStream,
    received_watch: &watch::Receiver<Option<Arc<ReceivedContent>>>,
) -> Result<bool, String> {
    let mut to_request: VecDeque<Hash> = missing.into();
    // Chaque objet demandé et sa taille, dans l'ordre où ils arriveront.
    let mut in_flight: VecDeque<(Hash, u64)> = VecDeque::new();
    let mut tests: HashMap<Hash, u32> = HashMap::new();
    let mut exceeds = false;
    let cut = |e: &dyn std::fmt::Display| format!("the file transfer was cut ({e})");
    loop {
        while !exceeds && more(&in_flight) {
            let Some(e) = to_request.pop_front() else { break };
            requests.write_all(&e.0).await.map_err(|e| cut(&e))?;
            in_flight.push_back((e, m.input(&e).map_or(0, |(_, i)| i.object_size)));
        }
        let Some((expected, _)) = in_flight.pop_front() else { return Ok(!exceeds) };
        let mut header = [0u8; stream::OBJECT_HEADER];
        responses.read_exact(&mut header).await.map_err(|e| cut(&e))?;
        let (status, hash, size) = stream::read_header_object(&header);
        if hash != expected.0 {
            return Err("protocol error: the server answered a file request out of order".to_owned());
        }
        content.advance();
        match status {
            stream::SENT_OBJECT => {
                // La taille annoncée est celle du manifeste signé : rien n'est réservé au-delà.
                let planned = m.input(&expected).map(|(_, e)| e.object_size);
                if planned != Some(size) {
                    let announce = format!("a file of {size} bytes, expected {planned:?}");
                    return Err(format!("protocol error: the server announced {announce}"));
                }
                // Lu par morceaux : chacun est un progrès (un gros fichier sur une liaison lente n'est pas une panne).
                let mut object = vec![0u8; size as usize];
                for chunk in object.chunks_mut(READ_CHUNK) {
                    responses.read_exact(chunk).await.map_err(|e| cut(&e))?;
                    content.advance();
                    content.tracked.received_bytes.fetch_add(chunk.len() as u64, Relaxed);
                }
                let (reserve, m) = (content.reserve.clone(), m.clone());
                let guard = tokio::task::spawn_blocking(move || reserve.receive(&m, &expected, &object)).await;
                let guard = guard.map_err(|e| e.to_string())?;
                guard.map_err(|refusal| format!("a file from the server was refused: {refusal}"))?;
                p.counters.object(size);
                content.tracked.received_objects.fetch_add(1, Relaxed);
            }
            stream::OBJECT_OUTSIDE_MANIFEST => {
                // Le serveur a remis un manifeste plus récent, en route ou déjà là : celui-ci est dépassé.
                p.counters.refuses_objects.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if !exceeds {
                    exceeds = true;
                    let mut watch = received_watch.clone();
                    if !watch.has_changed().unwrap_or(false) {
                        let arrive = tokio::time::timeout(content.delay, watch.changed()).await;
                        if !matches!(arrive, Ok(Ok(()))) {
                            return Err("the server refused a file of its own resource list".to_owned());
                        }
                    }
                }
            }
            stream::UNAVAILABLE_OBJECT => {
                // Le serveur ne peut pas le lire en ce moment (il le refait) : redemandé un peu plus tard.
                p.counters.refuses_objects.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let n = tests.entry(expected).or_insert(0);
                *n += 1;
                if *n > MAX_TESTS {
                    return Err("the server could not send a resource file".to_owned());
                }
                tokio::time::sleep(Duration::from_millis(250 * u64::from(*n))).await;
                to_request.push_back(expected);
            }
            other => return Err(format!("protocol error: unknown file answer {other}")),
        }
    }
}
