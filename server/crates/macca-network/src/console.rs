//! La console web de loin (`docs/contracts/console.md`) : une écoute QUIC à elle, avec la clé du serveur, sans les joueurs ni le contenu. Elle ne porte que des lignes de JSON, bornées : une demande par flux, puis
//! sa réponse ou son fil de nouvelles. Qui entre prouve son identité comme pour jouer, sous une étiquette à elle.

use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use quinn::{Connection, Endpoint, Incoming, RecvStream, SendStream, VarInt};
use serde_json::{Value, json};
use tokio::runtime::Runtime;
use tokio::sync::mpsc;
use tokio::time::timeout;

use crate::attempts::{Attempts, Verdict as Attempt, subscriber};
use crate::identity::{Checker, Identity, Verification};
use crate::player_identity::{self, CONSOLE, PlayerKey, Verdict};

const ALPN: &[u8] = b"macca-console/1";
/// Des administrateurs, pas un public.
const CONSOLES_MAX: usize = 8;
/// Et chacun sur deux ou trois PC : personne ne prend toutes les places.
const CONSOLES_EACH: usize = 3;
/// Les flux d'une console : un fil par onglet ouvert, et quelques gestes à la fois.
const STREAMS_MAX: u32 = 16;
/// Ses demandes : soixante d'un coup, puis vingt par seconde, plus qu'un humain et sa page. Au-delà, une seule console remplirait la file du serveur, et les ordres des autres s'y perdraient.
const ASKS: (f64, f64) = (60.0, 20.0);
/// Une demande ; et chez l'administrateur, une ligne de réponse (`all` porte deux mille lignes de journal).
const ASK_MAX: usize = 4 << 10;
const LINE_MAX: usize = 32 << 20;
/// La poignée de main, droits compris : un serveur figé met trois secondes à ne pas répondre, puis ses fichiers se lisent.
const HANDSHAKE: Duration = Duration::from_secs(8);
/// Chez l'administrateur, la route en plus.
const ENTERING: Duration = Duration::from_secs(12);
const IDLE_MS: u32 = 30_000;
const HEARTBEAT: Duration = Duration::from_secs(10);
const NAME_MAX: usize = 32;
/// Une page qui ne lit plus ne retient pas un fil du serveur : un morceau doit partir en ce temps. Une ligne de plusieurs mégaoctets, elle, prend celui qu'il faut.
const SLOW: Duration = Duration::from_secs(10);
const PIECE: usize = 64 << 10;
/// Les poignées de main en cours, toutes adresses ensemble : personne n'y tient de la place longtemps.
const ENTERING_MAX: usize = 64;
/// Un fil pour chaque réponse qui attend : celles des consoles ouvertes, et chaque arrivée. Un serveur figé retient trois secondes ceux qui arrivent, jamais ceux qui sont entrés.
const THREADS: usize = CONSOLES_MAX * (STREAMS_MAX as usize + 2) + ENTERING_MAX;
/// Son droit se regarde de temps en temps, page ouverte ou non : retiré, il ne garde pas sa place parmi les huit.
const AGAIN: Duration = Duration::from_millis(if cfg!(test) { 200 } else { 10_000 });
/// Les tentatives d'une même adresse : dix d'un coup, puis trente par minute.
const ATTEMPTS: (u32, u32) = (10, 30);
/// Le même code pour un inconnu, un joueur sans le droit et une preuve fausse : rien ne se dit de ce serveur.
const REFUSED: u32 = 1;
/// Seulement à qui a le droit.
const FULL: u32 = 2;
/// Le temps que l'adieu parte : sans lui, l'autre bout attendrait la fin du silence.
const GOODBYE: Duration = Duration::from_millis(500);

/// Quelqu'un à la porte, puis dedans.
#[derive(Clone, Debug)]
pub struct Visitor {
    /// `macca:…`, prouvé.
    pub id: String,
    /// Le pseudo qu'il se donne : rien n'en est prouvé.
    pub name: String,
    pub password: Option<String>,
    pub from: SocketAddr,
}

/// Celui qui tient l'écoute. Il peut faire attendre ses réponses : elles se font hors des fils du réseau.
pub trait Keeper: Send + Sync + 'static {
    /// Ce qu'il retire du visiteur, un mot de passe qu'il n'a pas eu à lire, ne revient plus ensuite.
    fn enters(&self, visitor: &mut Visitor) -> bool;
    /// Il a sa place.
    fn entered(&self, visitor: &Visitor);
    /// Il a encore le droit d'être là.
    fn stays(&self, visitor: &Visitor) -> bool;
    /// Ce qu'il demande, une ligne de JSON. `say` écrit une ligne de réponse, et rend faux quand il n'est plus là.
    fn answer(&self, visitor: &Visitor, asked: &str, say: &mut dyn FnMut(&str) -> bool);
}

fn transport(streams: u32) -> quinn::TransportConfig {
    let mut t = quinn::TransportConfig::default();
    t.max_concurrent_bidi_streams(VarInt::from_u32(streams));
    t.max_concurrent_uni_streams(VarInt::from_u32(0));
    t.max_idle_timeout(Some(VarInt::from_u32(IDLE_MS).into()));
    t.keep_alive_interval(Some(HEARTBEAT));
    t.datagram_receive_buffer_size(None);
    if streams > 0 {
        // Chez le serveur : personne n'y pose d'avance plus que ses demandes.
        t.stream_receive_window(VarInt::from_u32(2 * ASK_MAX as u32));
        t.receive_window(VarInt::from_u32(2 * ASK_MAX as u32 * streams));
    }
    t
}

/// Une ligne, son retour compris ; `None` : l'autre a fini, ou elle est trop longue.
async fn line(from: &mut RecvStream, rest: &mut Vec<u8>, most: usize) -> Option<String> {
    let mut seen = 0;
    loop {
        if let Some(at) = rest[seen..].iter().position(|b| *b == b'\n').map(|at| seen + at).filter(|at| *at <= most) {
            let after = rest.split_off(at + 1);
            let mut line = std::mem::replace(rest, after);
            line.pop();
            return String::from_utf8(line).ok();
        }
        if rest.len() > most {
            return None;
        }
        seen = rest.len();
        rest.extend_from_slice(&from.read_chunk(PIECE, true).await.ok()??.bytes);
    }
}

async fn write(to: &mut SendStream, line: &str) -> bool {
    for piece in line.as_bytes().chunks(PIECE).chain([b"\n".as_slice()]) {
        if !matches!(timeout(SLOW, to.write_all(piece)).await, Ok(Ok(()))) {
            return false;
        }
    }
    true
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

// --------------------------------------------------------- chez le serveur

struct Inside {
    keeper: Arc<dyn Keeper>,
    key: [u8; 32],
    version: String,
    attempts: Mutex<Attempts>,
    /// Les adresses en pleine poignée de main : une à la fois chacune.
    entering: Mutex<HashSet<IpAddr>>,
    /// Les consoles ouvertes, par identifiant.
    consoles: Mutex<HashMap<String, usize>>,
}

/// Une des places, rendue quand sa console se ferme.
struct Place(Arc<Inside>, String);

impl Place {
    fn take(inside: &Arc<Inside>, id: &str) -> Option<Place> {
        let mut all = lock(&inside.consoles);
        let (here, mine) = (all.values().sum::<usize>(), all.get(id).copied().unwrap_or(0));
        if here >= CONSOLES_MAX || mine >= CONSOLES_EACH {
            return None;
        }
        all.insert(id.to_owned(), mine + 1);
        Some(Place(inside.clone(), id.to_owned()))
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut all = lock(&self.0.consoles);
        match all.get(&self.1).copied() {
            Some(n) if n > 1 => drop(all.insert(self.1.clone(), n - 1)),
            _ => drop(all.remove(&self.1)),
        }
    }
}

/// Le tour d'une adresse, rendu quand sa poignée de main finit.
struct Turn(Arc<Inside>, IpAddr);

impl Drop for Turn {
    fn drop(&mut self) {
        lock(&self.0.entering).remove(&self.1);
    }
}

/// L'écoute, sur un fil à elle. Lâchée, elle ferme tout.
pub struct ConsoleEndpoint {
    point: Endpoint,
    address: SocketAddr,
    runtime: Option<Runtime>,
}

impl ConsoleEndpoint {
    pub fn listen(address: SocketAddr, identity: &Identity, version: &str, keeper: Arc<dyn Keeper>) -> Result<ConsoleEndpoint, String> {
        let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(1).max_blocking_threads(THREADS).thread_name("macca-console").enable_all().build().map_err(|e| e.to_string())?;
        let quic = quinn::crypto::rustls::QuicServerConfig::try_from(identity.config_tls(vec![ALPN.to_vec()])?).map_err(|e| format!("TLS: {e}"))?;
        let mut config = quinn::ServerConfig::with_crypto(Arc::new(quic));
        config.transport_config(Arc::new(transport(STREAMS_MAX)));
        config.incoming_buffer_size_total(1 << 20);
        let socket = std::net::UdpSocket::bind(address).map_err(|e| e.to_string())?;
        let point = {
            let _in = runtime.enter();
            Endpoint::new(quinn::EndpointConfig::default(), Some(config), socket, Arc::new(quinn::TokioRuntime)).map_err(|e| e.to_string())?
        };
        let address = point.local_addr().map_err(|e| e.to_string())?;
        let inside = Arc::new(Inside {
            keeper,
            key: *identity.public_key().bytes(),
            version: version.to_owned(),
            attempts: Mutex::new(Attempts::new(ATTEMPTS.0, ATTEMPTS.1)),
            entering: Mutex::default(),
            consoles: Mutex::default(),
        });
        runtime.spawn(accept(point.clone(), inside));
        Ok(ConsoleEndpoint { point, address, runtime: Some(runtime) })
    }

    pub fn address(&self) -> SocketAddr {
        self.address
    }
}

impl Drop for ConsoleEndpoint {
    fn drop(&mut self) {
        self.point.close(VarInt::from_u32(0), b"");
        if let Some(runtime) = self.runtime.take() {
            let _ = runtime.block_on(async { timeout(GOODBYE, self.point.wait_idle()).await });
            // Un fil de nouvelles attend peut-être encore : il finira tout seul.
            runtime.shutdown_background();
        }
    }
}

async fn accept(point: Endpoint, inside: Arc<Inside>) {
    while let Some(arrival) = point.accept().await {
        // Avant tout calcul, l'adresse prouve qu'elle reçoit : un paquet peut porter celle d'un autre.
        if !arrival.remote_address_validated() {
            if let Err(e) = arrival.retry() {
                e.into_incoming().ignore();
            }
            continue;
        }
        let from = arrival.remote_address().ip();
        let who = subscriber(from);
        let patient = matches!(lock(&inside.attempts).check(from, true, Instant::now()), Attempt::Allow);
        let turn = {
            let mut entering = lock(&inside.entering);
            patient && entering.len() < ENTERING_MAX && entering.insert(who)
        };
        if turn { drop(tokio::spawn(one(arrival, Turn(inside.clone(), who)))) } else { arrival.ignore() }
    }
}

/// Une console, de la poignée de main à son départ.
async fn one(arrival: Incoming, turn: Turn) {
    let inside = turn.0.clone();
    let entered = timeout(HANDSHAKE, enter(arrival, &inside)).await.ok().flatten();
    drop(turn);
    let Some((connection, visitor, mut to)) = entered else { return };
    let Some(_place) = Place::take(&inside, &visitor.id) else { return connection.close(VarInt::from_u32(FULL), b"") };
    // Accepté : il l'apprend par notre version.
    if !write(&mut to, &json!({ "version": inside.version }).to_string()).await {
        return;
    }
    drop(to);
    let (keeper, here) = (inside.keeper.clone(), visitor.clone());
    tokio::task::spawn_blocking(move || keeper.entered(&here));
    let watch = tokio::spawn(watch(inside.keeper.clone(), visitor.clone(), connection.clone()));
    let (mut left, mut last) = (ASKS.0, Instant::now());
    while let Ok((to, from)) = connection.accept_bi().await {
        let now = Instant::now();
        (left, last) = ((left + now.duration_since(last).as_secs_f64() * ASKS.1).min(ASKS.0), now);
        // Trop vite : cette demande-là se ferme sans réponse, les suivantes passeront.
        if left >= 1.0 {
            left -= 1.0;
            tokio::spawn(serve(inside.keeper.clone(), visitor.clone(), to, from));
        }
    }
    watch.abort();
}

/// Ferme la console de celui qui a perdu son droit.
async fn watch(keeper: Arc<dyn Keeper>, visitor: Arc<Visitor>, connection: Connection) {
    loop {
        tokio::time::sleep(AGAIN).await;
        let (keeper, visitor) = (keeper.clone(), visitor.clone());
        if matches!(tokio::task::spawn_blocking(move || keeper.stays(&visitor)).await, Ok(false)) {
            return connection.close(VarInt::from_u32(REFUSED), b"");
        }
    }
}

/// Le premier flux : sa version et sa preuve ; il attend la réponse. `None` : fermé, sans rien dire de plus.
async fn enter(arrival: Incoming, inside: &Arc<Inside>) -> Option<(Connection, Arc<Visitor>, SendStream)> {
    let from = arrival.remote_address();
    let connection = arrival.accept().ok()?.await.ok()?;
    let refuse = || connection.close(VarInt::from_u32(REFUSED), b"");
    let (to, mut hello) = connection.accept_bi().await.ok()?;
    let said: Value = line(&mut hello, &mut Vec::new(), ASK_MAX).await.and_then(|l| serde_json::from_str(&l).ok()).unwrap_or_default();
    let word = |key: &str| said.get(key).and_then(Value::as_str).map(str::to_owned);
    let binding = player_identity::binding(&connection, CONSOLE)?;
    let Verdict::Valid(id) = player_identity::verify(&[word("proof").unwrap_or_default()], &inside.key, &binding) else {
        refuse();
        return None;
    };
    let name = word("name").unwrap_or_default().chars().filter(|c| !c.is_control()).take(NAME_MAX).collect();
    let (keeper, mut visitor) = (inside.keeper.clone(), Visitor { id, name, password: word("password"), from });
    let Ok(Some(visitor)) = tokio::task::spawn_blocking(move || keeper.enters(&mut visitor).then_some(visitor)).await else {
        refuse();
        return None;
    };
    Some((connection, Arc::new(visitor), to))
}

/// Une demande et sa réponse. Celui qui répond travaille sur un fil à part, aussi longtemps que dure un fil de nouvelles.
async fn serve(keeper: Arc<dyn Keeper>, visitor: Arc<Visitor>, mut to: SendStream, mut from: RecvStream) {
    let Ok(Some(asked)) = timeout(HANDSHAKE, line(&mut from, &mut Vec::new(), ASK_MAX)).await else { return };
    // Une ligne d'avance, pas plus : il va au pas de celui qui lit, et apprend ainsi son départ.
    let (say, mut said) = mpsc::channel::<String>(1);
    tokio::task::spawn_blocking(move || keeper.answer(&visitor, &asked, &mut |line| say.blocking_send(line.to_owned()).is_ok()));
    while let Some(line) = said.recv().await {
        if !write(&mut to, &line).await {
            return;
        }
    }
    let _ = to.finish();
}

// --------------------------------------------------------- chez l'administrateur

/// Pourquoi on n'entre pas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Ce n'est pas la clé attendue.
    Key(String),
    /// Pas le droit : il l'a dit.
    Closed,
    /// Il a déjà toutes ses consoles ouvertes.
    Full,
    /// Personne ne répond à cette adresse, ou la connexion s'est perdue.
    Silent(String),
}

/// Qui demande à entrer.
pub struct Caller<'a> {
    pub key: &'a PlayerKey,
    pub name: &'a str,
    pub password: Option<&'a str>,
    /// La version de ce programme.
    pub version: &'a str,
}

/// Le tunnel vers la console d'un serveur. Lâché, il se ferme.
pub struct ConsoleLink {
    connection: Connection,
    point: Endpoint,
    /// Gardé aussi par les réponses en cours : l'une d'elles peut attendre encore quand le tunnel se ferme.
    runtime: Arc<Runtime>,
    /// La version de ce serveur.
    pub version: String,
}

impl ConsoleLink {
    pub fn open(address: SocketAddr, verification: Verification, caller: &Caller) -> Result<ConsoleLink, Refusal> {
        ConsoleLink::with_proof_for(CONSOLE, address, verification, caller)
    }

    fn with_proof_for(label: &[u8], address: SocketAddr, verification: Verification, caller: &Caller) -> Result<ConsoleLink, Refusal> {
        let silent = |e: String| Refusal::Silent(e);
        let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(1).thread_name("macca-console").enable_all().build().map_err(|e| silent(e.to_string()))?;
        let checker = Arc::new(Checker::new(verification));
        let (refusal, presented) = (checker.refusal.clone(), checker.presented.clone());
        let tls = checker.config_tls(vec![ALPN.to_vec()]).map_err(silent)?;
        let quic = quinn::crypto::rustls::QuicClientConfig::try_from(tls).map_err(|e| silent(e.to_string()))?;
        let mut config = quinn::ClientConfig::new(Arc::new(quic));
        config.transport_config(Arc::new(transport(0)));
        let here: SocketAddr = if address.is_ipv4() { ([0, 0, 0, 0], 0).into() } else { ([0u16; 8], 0).into() };
        let entered: Result<_, Refusal> = runtime.block_on(async {
            let point = Endpoint::client(here).map_err(|e| silent(e.to_string()))?;
            let enter = async {
                let connection = point.connect_with(config, address, crate::TLS_NAME).map_err(|e| silent(e.to_string()))?.await.map_err(|e| lock(&refusal).take().map_or_else(|| silent(e.to_string()), Refusal::Key))?;
                let server = lock(&presented).ok_or_else(|| silent(String::new()))?;
                let binding = player_identity::binding(&connection, label).ok_or_else(|| silent(String::new()))?;
                let (mut to, mut from) = connection.open_bi().await.map_err(|e| closed(&e))?;
                let hello = json!({ "version": caller.version, "name": caller.name, "password": caller.password, "proof": caller.key.proof(server.bytes(), &binding) }).to_string();
                // Refusé, il ferme tout : la raison est celle de la connexion, pas celle du flux.
                let said = if write(&mut to, &hello).await { line(&mut from, &mut Vec::new(), ASK_MAX).await } else { None };
                let Some(said) = said else { return Err(closed(&connection.closed().await)) };
                let said: Value = serde_json::from_str(&said).unwrap_or_default();
                Ok((connection, said.get("version").and_then(Value::as_str).unwrap_or_default().to_owned()))
            };
            let (connection, version) = timeout(ENTERING, enter).await.map_err(|_| silent(String::new()))??;
            Ok((point, connection, version))
        });
        let (point, connection, version) = entered?;
        Ok(ConsoleLink { connection, point, runtime: Arc::new(runtime), version })
    }

    /// Une demande ; ses lignes viennent ensuite.
    pub fn ask(&self, asked: &str) -> Option<ConsoleLines> {
        let from = self.runtime.block_on(async {
            // Trop d'onglets ouverts : la demande renonce, la page n'attend pas sans fin.
            let (mut to, from) = timeout(HANDSHAKE, self.connection.open_bi()).await.ok()?.ok()?;
            write(&mut to, asked).await.then_some(from)
        })?;
        Some(ConsoleLines { from, rest: Vec::new(), runtime: self.runtime.clone() })
    }

    /// Le serveur a fermé, ou la connexion est tombée : la raison, s'il en a donné une.
    pub fn over(&self) -> Option<Refusal> {
        self.connection.close_reason().map(|e| closed(&e))
    }
}

impl Drop for ConsoleLink {
    fn drop(&mut self) {
        self.connection.close(VarInt::from_u32(0), b"");
        let _ = self.runtime.block_on(async { timeout(GOODBYE, self.point.wait_idle()).await });
    }
}

fn closed(e: &quinn::ConnectionError) -> Refusal {
    match e {
        quinn::ConnectionError::ApplicationClosed(c) if c.error_code == VarInt::from_u32(FULL) => Refusal::Full,
        quinn::ConnectionError::ApplicationClosed(c) if c.error_code == VarInt::from_u32(REFUSED) => Refusal::Closed,
        other => Refusal::Silent(other.to_string()),
    }
}

/// Les lignes d'une réponse.
pub struct ConsoleLines {
    from: RecvStream,
    rest: Vec<u8>,
    runtime: Arc<Runtime>,
}

impl ConsoleLines {
    /// Ce qui est déjà là d'une ligne qui n'est pas finie.
    pub fn coming(&self) -> usize {
        self.rest.len()
    }

    /// La suivante ; `Some(None)` : rien d'ici là ; `None` : il n'y en aura plus.
    pub fn next(&mut self, patience: Duration) -> Option<Option<String>> {
        match self.runtime.block_on(async { timeout(patience, line(&mut self.from, &mut self.rest, LINE_MAX)).await }) {
            Ok(line) => line.map(Some),
            Err(_) => Some(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEED: [u8; 32] = [7; 32];
    /// Sur un PC plein, trois mégaoctets mettent plus de dix secondes.
    const PATIENCE: Duration = Duration::from_secs(60);

    /// Il connaît un seul administrateur, répond à « echo » et fait durer « news » tant qu'on l'écoute.
    struct Door {
        admin: String,
        said: Mutex<Vec<String>>,
        /// Son droit lui est retiré.
        lost: std::sync::atomic::AtomicBool,
    }

    impl Keeper for Door {
        fn enters(&self, v: &mut Visitor) -> bool {
            v.id == self.admin || v.password.as_deref() == Some("sésame")
        }

        fn entered(&self, _: &Visitor) {}

        fn stays(&self, _: &Visitor) -> bool {
            !self.lost.load(std::sync::atomic::Ordering::Relaxed)
        }

        fn answer(&self, v: &Visitor, asked: &str, say: &mut dyn FnMut(&str) -> bool) {
            lock(&self.said).push(format!("{asked} par {} ({})", v.name, v.id));
            match asked {
                "news" => while say("encore") {
                    std::thread::sleep(Duration::from_millis(20));
                },
                "big" => drop(say(&"x".repeat(3 << 20))),
                other => drop(say(other)),
            }
        }
    }

    fn server() -> (ConsoleEndpoint, Arc<Door>, PlayerKey) {
        let key = PlayerKey::from_seed(&[1; 32]);
        let door = Arc::new(Door { admin: key.identifier(), said: Mutex::default(), lost: Default::default() });
        (ConsoleEndpoint::listen("127.0.0.1:0".parse().unwrap(), &Identity::from_bytes(&SEED).unwrap(), "0.7.0", door.clone()).unwrap(), door, key)
    }

    fn caller<'a>(key: &'a PlayerKey, password: Option<&'a str>) -> Caller<'a> {
        Caller { key, name: "Zoé\n", password, version: "0.7.0" }
    }

    fn open(point: &ConsoleEndpoint, key: &PlayerKey) -> Result<ConsoleLink, Refusal> {
        ConsoleLink::open(point.address(), Identity::from_bytes(&SEED).unwrap().public_key().pinned(), &caller(key, None))
    }

    #[test]
    fn an_admin_asks_and_hears() {
        let (point, door, key) = server();
        let link = open(&point, &key).unwrap();
        assert_eq!(link.version, "0.7.0");
        let mut one = link.ask("bonjour").unwrap();
        assert_eq!((one.next(PATIENCE), one.next(PATIENCE)), (Some(Some("bonjour".into())), None));
        assert_eq!(link.ask("big").unwrap().next(PATIENCE).unwrap().unwrap().len(), 3 << 20);
        let mut news = link.ask("news").unwrap();
        assert!((0..5).all(|_| news.next(PATIENCE) == Some(Some("encore".into()))));
        assert_eq!(lock(&door.said)[0], format!("bonjour par Zoé ({})", key.identifier()));
        let end = Instant::now();
        drop(point);
        while news.next(PATIENCE).is_some() {}
        assert!(matches!(link.over(), Some(Refusal::Silent(_))) && end.elapsed() < HANDSHAKE, "son départ se voit aussitôt, et n'est pas un refus");
    }

    /// Une console qui demande sans arrêt n'est servie qu'au rythme d'un humain ; après une pause, elle l'est de nouveau.
    #[test]
    fn a_console_asks_at_a_human_pace() {
        let (point, door, key) = server();
        let (link, start) = (open(&point, &key).unwrap(), Instant::now());
        let answered = (0..300).filter(|_| link.ask("vite").is_some_and(|mut a| a.next(PATIENCE) == Some(Some("vite".into())))).count();
        let most = ASKS.0 + start.elapsed().as_secs_f64() * ASKS.1 + 1.0;
        assert!(answered >= ASKS.0 as usize && answered as f64 <= most && lock(&door.said).len() == answered, "{answered} sur 300, {most} au plus");
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(link.ask("encore là").unwrap().next(PATIENCE), Some(Some("encore là".into())));
    }

    /// Un inconnu, une autre clé de serveur, et une preuve faite pour le jeu : personne n'entre, et rien ne se dit du serveur.
    #[test]
    fn nobody_else_enters() {
        let (point, door, admin) = server();
        let (stranger, here) = (PlayerKey::from_seed(&[2; 32]), Identity::from_bytes(&SEED).unwrap().public_key());
        assert_eq!(open(&point, &stranger).err(), Some(Refusal::Closed));
        let other = Identity::from_bytes(&[8; 32]).unwrap().public_key().pinned();
        assert!(matches!(ConsoleLink::open(point.address(), other, &caller(&admin, None)).err(), Some(Refusal::Key(_))));
        assert!(lock(&door.said).is_empty());
        assert_eq!(ConsoleLink::open(point.address(), here.pinned(), &caller(&stranger, Some("autre"))).err(), Some(Refusal::Closed));
        assert!(ConsoleLink::open(point.address(), here.pinned(), &caller(&stranger, Some("sésame"))).is_ok());
        assert_eq!(ConsoleLink::with_proof_for(player_identity::PLAY, point.address(), here.pinned(), &caller(&admin, None)).err(), Some(Refusal::Closed), "une preuve faite pour jouer");
    }

    /// Trois chacun, huit en tout ; une console fermée rend sa place.
    #[test]
    fn eight_consoles_and_no_more() {
        let (point, _door, key) = server();
        let here = Identity::from_bytes(&SEED).unwrap().public_key();
        let enters = |n: u8| ConsoleLink::open(point.address(), here.pinned(), &caller(&PlayerKey::from_seed(&[n; 32]), Some("sésame")));
        let mut all: Vec<ConsoleLink> = (0..CONSOLES_EACH).map(|_| open(&point, &key).unwrap()).collect();
        assert_eq!(open(&point, &key).err(), Some(Refusal::Full), "trois chacun");
        all.extend((0..CONSOLES_MAX - CONSOLES_EACH).map(|n| enters(10 + n as u8).unwrap()));
        assert_eq!(enters(99).err(), Some(Refusal::Full), "huit en tout");
        all.remove(0);
        // Le temps qu'une tentative de plus lui soit permise : dix d'un coup, puis une toutes les deux secondes.
        std::thread::sleep(Duration::from_millis(4_200));
        assert_eq!(open(&point, &key).unwrap().ask("bonjour").unwrap().next(PATIENCE), Some(Some("bonjour".into())));
    }

    /// Son droit retiré, il ne garde pas une des huit places, même sans rien demander.
    #[test]
    fn a_lost_right_gives_the_seat_back() {
        let (point, door, key) = server();
        let link = open(&point, &key).unwrap();
        std::thread::sleep(2 * AGAIN);
        assert!(link.over().is_none());
        door.lost.store(true, std::sync::atomic::Ordering::Relaxed);
        let start = Instant::now();
        while link.over().is_none() {
            assert!(start.elapsed() < PATIENCE);
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(link.over(), Some(Refusal::Closed));
    }

    /// N'importe quoi sur ce port : il l'ignore, et la console répond toujours.
    #[test]
    fn noise_changes_nothing() {
        let (point, _door, key) = server();
        let link = open(&point, &key).unwrap();
        let noise = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let mut n = 7u32;
        for size in (1..1_400).cycle().take(20_000) {
            let bytes: Vec<u8> = (0..size).map(|_| { n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (n >> 24) as u8 }).collect();
            let _ = noise.send_to(&bytes, point.address());
        }
        assert_eq!(link.ask("bonjour").unwrap().next(PATIENCE), Some(Some("bonjour".into())));
        assert!(open(&point, &key).is_ok());
    }
}
