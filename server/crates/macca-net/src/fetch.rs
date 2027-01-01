//! Télécharger avant d'entrer (`--fetch`) : la liste signée du serveur, puis ce qui manque à la réserve du joueur, par le port du jeu ([`Download`]). Les hébergeurs que nomme la liste sont demandés d'abord,
//! pour ce qui pèse. Un serveur d'avant la 0.8.1 passe par le web, et n'y donne que ses gros objets. Le jeu n'est pas lancé, et le serveur ne compte personne. Rien ne se lit : tout reste
//! chiffré, les clés viennent avec l'accueil. Ce qui ne se prend pas ici (ce qui a changé entre-temps, un serveur qui ne donne rien) arrive par la connexion du jeu, comme sans ce téléchargement.
use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Error, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::{Acquire, Relaxed, Release}};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use macca_content::{CheckedManifest, Hash, Reserve};
use macca_network::{Answer as Reply, Download, PublicKey};

/// Par le port du jeu, une seule connexion, et des demandes d'avance : tant au plus, ou tant d'octets.
const AHEAD: usize = 256;
const AHEAD_BYTES: u64 = 4 << 20;
/// Par le web, les connexions à la fois : autant que le serveur en donne à une adresse.
const LINES: usize = 4;
/// Vers un hébergeur, fait pour cela.
const MIRROR_LINES: usize = 8;
/// Un hébergeur qui rate tant de fois de suite est laissé ; un objet que le serveur donne faux tant de fois l'est aussi.
const GIVE_UP: usize = 3;
/// Une réponse d'un hébergeur se coupe là, et la suite se redemande : muette, elle ne retient jamais un fil plus longtemps.
const PART: Duration = Duration::from_secs(20);
/// Par le web, plus petit, un objet reste à la connexion du jeu : un par un, des milliers de petits fichiers prendraient plus de temps qu'un gros.
const LIGHT: u64 = 64 << 10;
/// Ce que répond un serveur qui démarre (`server/src/web.rs`).
const STARTS: &[u8] = br#"{"error":"starting"}"#;
/// La liste, au plus : plus de cent mille fichiers.
const LIST_MAX: u64 = 64 << 20;
const CONNECT: Duration = Duration::from_secs(5);
/// Rien ne vient depuis ce temps : la connexion est refaite, et reprend où elle en était.
const SILENCE: Duration = Duration::from_secs(10);
const PAUSE: Duration = Duration::from_secs(2);
const CHUNK: usize = 64 << 10;

/// Le temps laissé à un serveur avant de continuer sans lui.
#[derive(Clone, Copy)]
struct Patience {
    /// La liste entière, au plus ; après, le jeu la prendra par sa connexion.
    list: Duration,
    /// Moins d'un morceau en tout depuis ce temps : le téléchargement s'arrête, ce qui est arrivé reste. Un octet de temps en temps ne retient pas le joueur.
    stuck: Duration,
    /// Un serveur qui démarre prépare ses fichiers, et le dit : on l'attend ce temps. Au-delà, le jeu s'ouvre et les prendra lui-même.
    starting: Duration,
}

const PATIENCE: Patience = Patience { list: Duration::from_secs(60), stuck: Duration::from_secs(20), starting: Duration::from_secs(10 * 60) };

/// Pourquoi rien n'est venu, ou pas tout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// Ce serveur ne donne rien par le web, ou n'y répond pas : le jeu prendra tout à l'entrée.
    Off(String),
    /// Une liste qui n'est pas de ce serveur.
    List(String),
    /// Plus rien n'arrive.
    Lost(String),
    /// Ce PC ne peut pas les garder.
    Disk(String),
}

/// Où en est le téléchargement, en octets ; ce qu'une partie d'avant avait déjà reçu d'un fichier compte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub received: u64,
    pub total: u64,
}

/// La place d'un objet sous `/content` : celle qu'il a dans le cache du serveur.
fn place(hash: &Hash) -> String {
    let h = hash.hex();
    format!("/{}/{h}", &h[..2])
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Une connexion au port web, gardée d'une demande à l'autre.
struct Line {
    stream: BufReader<Socket>,
    host: String,
}

/// Une prise qui a une heure limite : le délai du système, lui, repart à chaque octet reçu.
struct Socket {
    stream: TcpStream,
    until: Option<Instant>,
}

impl Read for Socket {
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize, Error> {
        let left = self.until.map_or(Some(SILENCE), |u| u.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()));
        self.stream.set_read_timeout(Some(left.ok_or(ErrorKind::TimedOut)?.min(SILENCE)))?;
        self.stream.read(buffer)
    }
}

struct Answer {
    status: u16,
    length: u64,
    /// Où commence ce qui vient (`Content-Range`).
    from: u64,
    close: bool,
}

impl Line {
    fn open(address: SocketAddr, host: &str) -> Result<Line, Error> {
        let stream = TcpStream::connect_timeout(&address, CONNECT)?;
        stream.set_write_timeout(Some(SILENCE))?;
        let _ = stream.set_nodelay(true);
        Ok(Line { stream: BufReader::with_capacity(CHUNK, Socket { stream, until: None }), host: host.to_owned() })
    }

    /// Ce qui se lit d'ici là, sinon la connexion est perdue ; `None` : tant qu'il vient quelque chose.
    fn until(&mut self, end: Option<Instant>) {
        self.stream.get_mut().until = end;
    }

    /// Une ligne d'en-tête, bornée : elle vient d'un autre programme.
    fn head(&mut self) -> Result<String, Error> {
        let mut line = String::new();
        (&mut self.stream).take(4096).read_line(&mut line)?;
        if !line.ends_with('\n') {
            return Err(Error::new(ErrorKind::InvalidData, "réponse illisible"));
        }
        Ok(line.trim_end().to_owned())
    }

    fn ask(&mut self, path: &str, from: u64) -> Result<Answer, Error> {
        let range = if from > 0 { format!("Range: bytes={from}-\r\n") } else { String::new() };
        let request = format!("GET {path} HTTP/1.1\r\nHost: {}\r\nUser-Agent: macca-net\r\n{range}\r\n", self.host);
        self.stream.get_mut().stream.write_all(request.as_bytes())?;
        let bad = || Error::new(ErrorKind::InvalidData, "réponse illisible");
        let first = self.head()?;
        let status = first.strip_prefix("HTTP/1.").and_then(|l| l.split(' ').nth(1)).and_then(|s| s.parse().ok()).ok_or_else(bad)?;
        let (mut length, mut answer) = (None, Answer { status, length: 0, from: 0, close: false });
        for _ in 0..64 {
            let line = self.head()?;
            if line.is_empty() {
                answer.length = length.ok_or_else(bad)?;
                return Ok(answer);
            }
            let (name, value) = line.split_once(':').map(|(n, v)| (n.to_ascii_lowercase(), v.trim())).ok_or_else(bad)?;
            match name.as_str() {
                "content-length" => length = Some(value.parse().map_err(|_| bad())?),
                "content-range" => answer.from = value.strip_prefix("bytes ").and_then(|v| v.split_once('-')).and_then(|(from, _)| from.parse().ok()).ok_or_else(bad)?,
                "connection" => answer.close = value.eq_ignore_ascii_case("close"),
                _ => {}
            }
        }
        Err(bad())
    }
}

/// Ce que devient un objet demandé.
enum End {
    Kept,
    /// Le serveur ne l'a plus : sa liste a changé. Il viendra, ou pas, par la connexion du jeu.
    Gone,
    /// Toutes ses places sont prises, ou il refait cet objet.
    Busy,
    /// Cet hébergeur ne l'a pas : au suivant, puis au serveur.
    Elsewhere,
}

/// Ce que rend un hébergeur.
enum Given {
    Whole,
    /// Pas encore chez lui, ou trop de monde : il va bien.
    Absent,
    /// Autre chose que ce qui était demandé.
    Wrong,
}

/// Un objet à prendre.
struct Wanted {
    hash: Hash,
    size: u64,
    /// Combien d'hébergeurs ne l'ont pas donné.
    tried: usize,
    /// Combien de fois le serveur l'a donné faux.
    wrong: usize,
    /// Ce qu'il compte dans ce qui est reçu.
    counted: u64,
}

fn agent() -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .timeout_connect(Some(CONNECT))
        .timeout_recv_response(Some(SILENCE))
        .timeout_recv_body(Some(PART))
        .max_idle_connections_per_host(MIRROR_LINES)
        .http_status_as_error(false)
        .https_only(!cfg!(debug_assertions))
        .user_agent("macca-net")
        .tls_config(ureq::tls::TlsConfig::builder().unversioned_rustls_crypto_provider(Arc::new(macca_network::crypto_provider())).build());
    config.build().into()
}

struct Work<'a> {
    reserve: &'a Reserve,
    list: &'a CheckedManifest,
    address: SocketAddr,
    host: &'a str,
    /// À prendre chez un hébergeur ou par le web, et par le port du jeu.
    todo: Mutex<VecDeque<Wanted>>,
    by_game: Mutex<VecDeque<Wanted>>,
    /// Le serveur donne ses fichiers par le port du jeu : le web ne lui demande rien.
    game: bool,
    /// Les fils des hébergeurs : ce qu'aucun ne donne passe au port du jeu.
    feeding: AtomicUsize,
    /// Pour les hébergeurs de la liste, s'il y en a.
    agent: Option<ureq::Agent>,
    /// Les ratés de suite de chacun.
    failed: Vec<AtomicUsize>,
    received: AtomicU64,
    /// Les fils au travail, et ceux qui relisent un objet arrivé : un gros, sur un disque lent, prend du temps sans que rien n'arrive.
    working: AtomicUsize,
    checking: AtomicUsize,
    failure: Mutex<Option<Failure>>,
}

impl Work<'_> {
    /// Ce qu'il reste d'un objet sur le disque, prêt pour la suite.
    fn part(&self, w: &mut Wanted) -> Result<(File, PathBuf), Error> {
        let path = self.reserve.partial(self.list, &w.hash).map_err(|e| self.disk(e.to_string()))?;
        // Pas « ajouter à la fin » : Windows ne laisse pas raccourcir un fichier ouvert ainsi.
        let mut file = OpenOptions::new().write(true).create(true).truncate(false).open(&path).map_err(|e| self.disk(format!("{} : {e}", path.display())))?;
        self.count(w, file.seek(SeekFrom::End(0))?);
        if w.counted > w.size {
            self.restart(&mut file, w)?;
        }
        Ok((file, path))
    }

    /// Le serveur ne l'a plus : ce qu'il en restait s'efface.
    fn gone(&self, w: &mut Wanted, (file, path): (File, PathBuf)) -> End {
        drop(file);
        let _ = std::fs::remove_file(&path);
        self.count(w, 0);
        End::Gone
    }

    /// Le premier hébergeur qui n'a pas encore été essayé pour cet objet, et qui va bien.
    fn mirror(&self, w: &Wanted) -> Option<usize> {
        (w.tried..self.failed.len()).find(|i| w.counted < w.size && self.failed[*i].load(Relaxed) < GIVE_UP)
    }

    /// Un objet, par le web.
    fn object(&self, line: &mut Option<Line>, w: &mut Wanted) -> Result<End, Error> {
        let (mut file, path) = self.part(w)?;
        let mirror = self.mirror(w);
        if let Some(i) = mirror {
            let start = w.counted;
            match self.by_mirror(i, w, &mut file, &path) {
                Ok(Given::Whole) => self.failed[i].store(0, Relaxed),
                // Coupé après avoir donné quelque chose de plus : la suite se redemande au même. Un qui recommence du début à chaque coupure n'y arriverait jamais.
                Err(e) if w.counted > start => {
                    self.failed[i].store(0, Relaxed);
                    return Err(e);
                }
                other => {
                    if !matches!(other, Ok(Given::Absent)) {
                        self.failed[i].fetch_add(1, Relaxed);
                    }
                    w.tried = i + 1;
                    return Ok(End::Elsewhere);
                }
            }
        } else if w.counted < w.size {
            if line.is_none() {
                *line = Some(Line::open(self.address, self.host)?);
            }
            let Some(open) = line else { return Ok(End::Busy) };
            open.until(Some(Instant::now() + SILENCE));
            let answer = open.ask(&format!("/content{}", place(&w.hash)), w.counted)?;
            open.until(None);
            let wanted = match answer.status {
                206 if answer.from == w.counted => w.size - w.counted,
                // Il ne sait pas reprendre : tout, depuis le début.
                200 => {
                    self.restart(&mut file, w)?;
                    w.size
                }
                404 => {
                    *line = None;
                    return Ok(self.gone(w, (file, path)));
                }
                _ => {
                    *line = None;
                    return Ok(End::Busy);
                }
            };
            if answer.length != wanted {
                return Err(Error::new(ErrorKind::InvalidData, "une autre taille que celle de la liste"));
            }
            self.pour(&mut open.stream, w, &mut file, &path)?;
            if answer.close {
                *line = None;
            }
        }
        drop(file);
        self.keep(w, mirror)
    }

    /// L'objet est entier : relu, il est à nous.
    fn keep(&self, w: &mut Wanted, mirror: Option<usize>) -> Result<End, Error> {
        self.checking.fetch_add(1, Relaxed);
        let accepted = self.reserve.accept(self.list, &w.hash);
        self.checking.fetch_sub(1, Relaxed);
        match accepted {
            Ok(()) => Ok(End::Kept),
            Err(macca_content::Refusal::Disk(e)) => Err(self.disk(e)),
            // Abîmé en route, ou un reste d'autre chose : effacé, il se redemande en entier, et pas à l'hébergeur qui l'a donné.
            Err(e) => {
                self.count(w, 0);
                match mirror {
                    Some(i) => {
                        self.failed[i].fetch_add(1, Relaxed);
                        w.tried = i + 1;
                    }
                    None => w.wrong += 1,
                }
                // Toujours faux : la connexion du jeu le prendra, là où le serveur relit chaque objet et refait ceux qui sont abîmés.
                if w.wrong >= GIVE_UP { Ok(End::Gone) } else { Err(Error::new(ErrorKind::InvalidData, e.to_string())) }
            }
        }
    }

    /// Ce que cet objet a maintenant sur le disque.
    fn count(&self, w: &mut Wanted, now: u64) {
        // Un nombre qui baisse s'ajoute aussi : le compteur tourne en rond.
        self.received.fetch_add(now.wrapping_sub(w.counted), Relaxed);
        w.counted = now;
    }

    /// Par cet hébergeur.
    fn by_mirror(&self, i: usize, w: &mut Wanted, file: &mut File, path: &Path) -> Result<Given, Error> {
        let Some(agent) = &self.agent else { return Ok(Given::Wrong) };
        // Tel quel : une réponse compressée en route n'aurait plus sa taille.
        let mut ask = agent.get(format!("{}{}", self.list.mirrors[i], place(&w.hash))).header("Accept-Encoding", "identity");
        if w.counted > 0 {
            ask = ask.header("Range", format!("bytes={}-", w.counted));
        }
        let answer = ask.call().map_err(Error::other)?;
        let header = |name: &str| answer.headers().get(name).and_then(|v| v.to_str().ok());
        let from = header("content-range").and_then(|v| v.strip_prefix("bytes ")?.split_once('-')?.0.parse::<u64>().ok());
        let length = header("content-length").and_then(|v| v.parse::<u64>().ok());
        match answer.status().as_u16() {
            206 if from == Some(w.counted) => {}
            200 => self.restart(file, w)?,
            404 | 429 | 503 => return Ok(Given::Absent),
            _ => return Ok(Given::Wrong),
        }
        if length.is_some_and(|n| n != w.size - w.counted) {
            return Ok(Given::Wrong);
        }
        self.pour(&mut answer.into_body().into_reader(), w, file, path)?;
        Ok(Given::Whole)
    }

    /// Écrit la suite d'un objet au fil de son arrivée, jusqu'au bout.
    fn pour(&self, input: &mut impl Read, w: &mut Wanted, file: &mut File, path: &Path) -> Result<(), Error> {
        let mut chunk = vec![0; CHUNK];
        while w.counted < w.size {
            // Arrêté ailleurs : inutile de finir celui-ci.
            if lock(&self.failure).is_some() {
                return Err(ErrorKind::Interrupted.into());
            }
            let n = (w.size - w.counted).min(CHUNK as u64) as usize;
            let n = input.read(&mut chunk[..n])?;
            if n == 0 {
                return Err(ErrorKind::UnexpectedEof.into());
            }
            file.write_all(&chunk[..n]).map_err(|e| self.disk(format!("{} : {e}", path.display())))?;
            self.count(w, w.counted + n as u64);
        }
        Ok(())
    }

    fn restart(&self, file: &mut File, w: &mut Wanted) -> Result<(), Error> {
        file.set_len(0)?;
        file.rewind()?;
        self.count(w, 0);
        Ok(())
    }

    /// Le disque du joueur refuse : inutile d'insister.
    fn disk(&self, why: String) -> Error {
        lock(&self.failure).get_or_insert(Failure::Disk(why.clone()));
        Error::other(why)
    }

    /// Sa file, par le port du jeu, sur un fil. Une connexion perdue se refait, et chaque objet reprend où il en était.
    fn run_by_game(&self, line: Download, key: PublicKey) {
        let (mut line, mut tries) = (Some(line), 0);
        while lock(&self.failure).is_none() {
            // Lu avant la file : le fil d'un hébergeur y met d'abord le sien, puis s'en va.
            let last = self.feeding.load(Acquire) == 0;
            if lock(&self.by_game).is_empty() {
                if last {
                    break;
                }
                // Rien à demander pour l'instant : sa place chez le serveur se rend.
                line = None;
                std::thread::sleep(Duration::from_millis(50));
                continue;
            }
            let open = line.take().map_or_else(|| Download::open(self.address, key, SILENCE).map(|(line, _)| line), Ok);
            let before = self.received.load(Relaxed);
            match open.map_err(Error::other).and_then(|mut line| self.follow(&mut line)) {
                Ok(()) => {
                    tries = 0;
                    continue;
                }
                Err(_) => tries = if self.received.load(Relaxed) > before { 0 } else { tries + 1 },
            }
            std::thread::sleep(PAUSE.min(Duration::from_millis(100 << tries.min(5))));
        }
        self.working.fetch_sub(1, Relaxed);
    }

    /// Tout ce qui reste à prendre, par cette connexion.
    fn follow(&self, line: &mut Download) -> Result<(), Error> {
        let mut asked = VecDeque::new();
        let end = self.answers(line, &mut asked);
        // Demandé, pas venu : à la connexion suivante.
        lock(&self.by_game).extend(asked);
        end
    }

    /// Les demandes partent d'avance, les réponses viennent dans l'ordre.
    fn answers(&self, line: &mut Download, asked: &mut VecDeque<Wanted>) -> Result<(), Error> {
        loop {
            if lock(&self.failure).is_some() {
                return Err(ErrorKind::Interrupted.into());
            }
            while asked.len() < 2 || asked.len() < AHEAD && asked.iter().map(|w| w.size - w.counted).sum::<u64>() < AHEAD_BYTES {
                let Some(w) = lock(&self.by_game).pop_front() else { break };
                asked.push_back(w);
                let Some(w) = asked.back_mut() else { break };
                if w.counted > w.size {
                    self.part(w)?;
                }
                if w.counted < w.size {
                    line.ask(&w.hash, w.counted)?;
                }
            }
            let Some(w) = asked.front_mut() else { return Ok(()) };
            let end = if w.counted < w.size { self.by_game(line, w) } else { self.keep(w, None) };
            let busy = matches!(end?, End::Busy);
            let done = asked.pop_front();
            if busy {
                // Il refait cet objet : à redemander, après les autres.
                lock(&self.by_game).extend(done);
                std::thread::sleep(Duration::from_millis(250));
            }
        }
    }

    /// La réponse à la plus ancienne demande, et ses octets.
    fn by_game(&self, line: &mut Download, w: &mut Wanted) -> Result<End, Error> {
        let answer = line.answer(&w.hash)?;
        let (mut file, path) = self.part(w)?;
        match answer {
            Reply::Sent(n) if n == w.size - w.counted => self.pour(line, w, &mut file, &path)?,
            Reply::Sent(_) => return Err(Error::new(ErrorKind::InvalidData, "une autre taille que celle de la liste")),
            Reply::Gone => return Ok(self.gone(w, (file, path))),
            Reply::Busy => return Ok(End::Busy),
        }
        drop(file);
        self.keep(w, None)
    }

    /// Un fil, par le web : un objet après l'autre, sur sa connexion. Un raté se remet à la fin de la file.
    fn run(&self) {
        let (mut line, mut tries) = (None, 0);
        while lock(&self.failure).is_none() {
            let Some(mut wanted) = lock(&self.todo).pop_front() else { break };
            if self.game && self.mirror(&wanted).is_none() {
                lock(&self.by_game).push_back(wanted);
                continue;
            }
            match self.object(&mut line, &mut wanted) {
                Ok(End::Kept | End::Gone) => {
                    tries = 0;
                    continue;
                }
                Ok(End::Elsewhere) => {
                    lock(&self.todo).push_front(wanted);
                    continue;
                }
                Ok(End::Busy) => {}
                Err(_) => line = None,
            }
            lock(&self.todo).push_back(wanted);
            tries += 1;
            std::thread::sleep(PAUSE.min(Duration::from_millis(100 << tries.min(5))));
        }
        self.feeding.fetch_sub(1, Release);
        self.working.fetch_sub(1, Relaxed);
    }
}

/// La liste de ce serveur, prouvée par sa clé.
fn list(address: SocketAddr, host: &str, key: &[u8; 32], reserve: &Reserve, patience: Patience) -> Result<CheckedManifest, Failure> {
    let off = |e: Error| Failure::Off(e.to_string());
    let end = Instant::now() + patience.starting;
    loop {
        let mut line = Line::open(address, host).map_err(off)?;
        line.until(Some(Instant::now() + patience.list));
        let answer = line.ask("/content", 0).map_err(off)?;
        if answer.length > LIST_MAX {
            return Err(Failure::Off(format!("{}, {} octets", answer.status, answer.length)));
        }
        let mut bytes = vec![0; answer.length as usize];
        line.stream.read_exact(&mut bytes).map_err(off)?;
        match answer.status {
            200 => return reserve.verify(&bytes, key).map_err(|e| Failure::List(e.to_string())),
            503 if bytes == STARTS && Instant::now() < end => std::thread::sleep(PAUSE),
            status => return Err(Failure::Off(format!("{status}, {} octets", bytes.len()))),
        }
    }
}

/// Télécharge ce qui manque ; `tell` dit où on en est, quatre fois par seconde.
pub fn run(address: SocketAddr, host: &str, key: PublicKey, reserve: &Reserve, tell: impl FnMut(Progress)) -> Result<Progress, Failure> {
    if let Ok((line, bytes)) = Download::open(address, key, PATIENCE.starting) {
        let list = reserve.verify(&bytes, key.bytes()).map_err(|e| Failure::List(e.to_string()))?;
        return take((address, host, key), list, Some(line), reserve, tell, PATIENCE);
    }
    by_web(address, host, key, reserve, tell, PATIENCE)
}

fn by_web(address: SocketAddr, host: &str, key: PublicKey, reserve: &Reserve, tell: impl FnMut(Progress), patience: Patience) -> Result<Progress, Failure> {
    let list = list(address, host, key.bytes(), reserve, patience)?;
    take((address, host, key), list, None, reserve, tell, patience)
}

/// `line` : le port du jeu, où tout se prend, sauf ce qui pèse quand la liste nomme un hébergeur ; sans elle, le web, pour ce qui pèse.
fn take(
    (address, host, key): (SocketAddr, &str, PublicKey),
    list: CheckedManifest,
    line: Option<Download>,
    reserve: &Reserve,
    mut tell: impl FnMut(Progress),
    patience: Patience,
) -> Result<Progress, Failure> {
    // Deux Macca ouverts sur le même serveur : le second attend, et trouve tout là.
    let _alone = reserve.alone(&list).map_err(|e| Failure::Disk(e.to_string()))?;
    // Ce que le serveur ne donne plus laisse sa place à la suite.
    reserve.cleanup(&list);
    let size = |h: &Hash| list.input(h).map_or(0, |(_, f)| f.object_size);
    let already = |h: &Hash| reserve.partial(&list, h).ok().and_then(|p| std::fs::metadata(p).ok()).map_or(0, |m| m.len());
    let wanted = |h: &Hash| Wanted { hash: *h, size: size(h), tried: 0, wrong: 0, counted: already(h) };
    let mut todo: Vec<Wanted> = reserve.missing(&list).hashes.iter().filter(|h| line.is_some() || size(h) >= LIGHT).map(wanted).collect();
    // Les plus gros d'abord : les derniers finissent ensemble.
    todo.sort_by_key(|w| std::cmp::Reverse(w.size));
    let total = todo.iter().map(|w| w.size).sum();
    let received = todo.iter().map(|w| w.counted).sum();
    let game = line.is_some();
    let line = line.filter(|_| !todo.is_empty());
    let (todo, by_game): (VecDeque<_>, VecDeque<_>) = todo.into_iter().partition(|w| !game || !list.mirrors.is_empty() && w.size >= LIGHT);
    let count = todo.len().min(if list.mirrors.is_empty() { LINES } else { MIRROR_LINES });
    let work = Work {
        reserve,
        list: &list,
        address,
        host,
        todo: Mutex::new(todo),
        by_game: Mutex::new(by_game),
        game,
        feeding: AtomicUsize::new(count),
        agent: (!list.mirrors.is_empty()).then(agent),
        failed: list.mirrors.iter().map(|_| AtomicUsize::new(0)).collect(),
        received: AtomicU64::new(received),
        working: AtomicUsize::new(count + usize::from(line.is_some())),
        checking: AtomicUsize::new(0),
        failure: Mutex::default(),
    };
    let now = || Progress { received: work.received.load(Relaxed).min(total), total };
    tell(now());
    std::thread::scope(|s| {
        if let Some(line) = line {
            s.spawn(|| work.run_by_game(line, key));
        }
        (0..count).for_each(|_| drop(s.spawn(|| work.run())));
        let (mut told, mut from, mut since) = (now(), now().received, Instant::now());
        while work.working.load(Relaxed) > 0 {
            std::thread::sleep(Duration::from_millis(50));
            let p = now();
            // Un objet recommencé baisse le compte : cela n'arrive qu'un nombre borné de fois.
            if p.received < from || p.received - from >= CHUNK as u64 || work.checking.load(Relaxed) > 0 {
                (from, since) = (p.received, Instant::now());
            }
            if since.elapsed() > patience.stuck {
                lock(&work.failure).get_or_insert(Failure::Lost(format!("{} octets sur {}", p.received, p.total)));
            }
            if p != told {
                told = p;
                tell(p);
                // Le pas de ce qui se dit.
                std::thread::sleep(Duration::from_millis(200));
            }
        }
    });
    // Même coupé : la suite ne relira pas ce qui est là.
    reserve.remember(&list);
    let failure = lock(&work.failure).take();
    match failure {
        Some(f) => Err(f),
        None => Ok(now()),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;

    use macca_content::{Limits, SendSettings, ServerKey, Shipping};
    use macca_network::simulator::{Profile, Relay};
    use macca_network::{Identity, ServerContent, ServerEndpoint, Settings};
    use macca_resources::scriptings::Catalog;

    use super::*;

    const KEY: [u8; 32] = [6; 32];
    /// Pour les essais où il faut renoncer. Les autres ont la vraie patience : un PC plein n'y change rien.
    const SHORT: Patience = Patience { list: Duration::from_secs(3), stuck: Duration::from_secs(6), starting: Duration::from_secs(5) };

    fn key() -> PublicKey {
        PublicKey(ServerKey::from_seed(&KEY).public())
    }

    /// Un port web de serveur, bien ou mal portant.
    #[derive(Default)]
    struct Web {
        list: Vec<u8>,
        objects: HashMap<String, Vec<u8>>,
        /// Combien d'octets de chaque réponse passent avant que la connexion ne tombe ; zéro : toutes entières.
        cut: AtomicU64,
        /// Combien d'objets auront encore un octet changé.
        lies: AtomicUsize,
        whole: AtomicBool,
        /// La liste, ou les objets, viennent octet par octet.
        drips: Mutex<Option<&'static str>>,
        /// Chaque objet demandé, et d'où.
        asked: Mutex<Vec<(String, u64)>>,
        /// Combien de fois il répond encore qu'il démarre.
        starting: AtomicUsize,
    }

    impl Web {
        fn serve(self: Arc<Web>) -> SocketAddr {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let address = listener.local_addr().unwrap();
            self.serve_on(listener);
            address
        }

        fn serve_on(self: Arc<Web>, listener: TcpListener) {
            std::thread::spawn(move || {
                for s in listener.incoming().flatten() {
                    let web = self.clone();
                    std::thread::spawn(move || web.answer(s));
                }
            });
        }

        fn answer(&self, stream: TcpStream) {
            let mut s = BufReader::new(stream);
            loop {
                let (mut path, mut from) = (String::new(), 0u64);
                loop {
                    let mut line = String::new();
                    if s.read_line(&mut line).unwrap_or(0) == 0 {
                        return;
                    }
                    if let Some(p) = line.strip_prefix("GET ") {
                        path = p.split(' ').next().unwrap().to_owned();
                    }
                    if let Some(r) = line.to_ascii_lowercase().strip_prefix("range: bytes=") {
                        from = r.trim().trim_end_matches('-').parse().unwrap();
                    }
                    if line == "\r\n" {
                        break;
                    }
                }
                let hash = path.rsplit('/').next().filter(|h| h.len() == 64).unwrap_or_default().to_owned();
                if self.starting.fetch_update(Relaxed, Relaxed, |n| n.checked_sub(1)).is_ok() {
                    let _ = write!(s.get_mut(), "HTTP/1.1 503 Service Unavailable\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", STARTS.len());
                    let _ = s.get_mut().write_all(STARTS);
                    return;
                }
                let mut body = if hash.is_empty() { Some(self.list.clone()) } else { self.objects.get(&hash).cloned() };
                if !hash.is_empty() {
                    self.asked.lock().unwrap().push((hash.clone(), from));
                    if let Some(b) = body.as_mut().filter(|_| self.lies.fetch_update(Relaxed, Relaxed, |n| n.checked_sub(1)).is_ok()) {
                        b[100] ^= 1;
                    }
                }
                let Some(body) = body else {
                    let _ = s.get_mut().write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    return;
                };
                if self.whole.load(Relaxed) {
                    from = 0;
                }
                let part = &body[from as usize..];
                let (status, range) = if from > 0 { ("206 Partial Content", format!("Content-Range: bytes {from}-{}/{}\r\n", body.len() - 1, body.len())) } else { ("200 OK", String::new()) };
                let _ = write!(s.get_mut(), "HTTP/1.1 {status}\r\nContent-Length: {}\r\n{range}\r\n", part.len());
                if *self.drips.lock().unwrap() == Some(if hash.is_empty() { "la liste" } else { "les objets" }) {
                    for b in part {
                        std::thread::sleep(Duration::from_millis(100));
                        if s.get_mut().write_all(&[*b]).is_err() {
                            return;
                        }
                    }
                }
                let cut = self.cut.load(Relaxed) as usize;
                if cut > 0 && !hash.is_empty() && part.len() > cut {
                    let _ = s.get_mut().write_all(&part[..cut]);
                    return;
                }
                if s.get_mut().write_all(part).is_err() {
                    return;
                }
            }
        }
    }

    /// Un serveur avec deux gros fichiers et un petit ; ce que son port web donne.
    fn server(folder: &std::path::Path, mirrors: Vec<String>) -> Web {
        let write = |path: &str, bytes: &[u8]| {
            let p = folder.join("resources/sp-a").join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, bytes).unwrap();
        };
        write("manifest.lua", b"client_script 'cl.lua'\nfiles { '*.bin' }\n");
        write("cl.lua", b"print(1)\n");
        for (name, seed, size) in [("un.bin", 3u32, 900_000), ("deux.bin", 11, 400_000)] {
            let (mut noise, mut n) = (Vec::new(), seed);
            while noise.len() < size {
                n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                noise.push((n >> 24) as u8);
            }
            write(name, &noise);
        }
        let shipping = Shipping::new(ServerKey::from_seed(&KEY), &folder.join("cache"), SendSettings { mirrors, ..SendSettings::default() });
        let p = shipping.prepare(&Catalog::read(folder), &["sp-a".to_owned()]).unwrap();
        let objects = p.content.resources[0].files.iter().map(|f| (f.hash.hex(), p.object(&f.hash).unwrap().unwrap())).collect();
        Web { list: p.manifest.to_vec(), objects, ..Web::default() }
    }

    fn fetch(address: SocketAddr, reserve: &Reserve) -> (Result<Progress, Failure>, Vec<Progress>) {
        let mut told = Vec::new();
        let end = by_web(address, "serveur", key(), reserve, |p| told.push(p), PATIENCE);
        (end, told)
    }

    /// Le joueur clique pendant que le serveur redémarre : ses fichiers descendent dès qu'ils sont prêts. S'il n'en finit pas, le jeu s'ouvre quand même.
    #[test]
    fn a_starting_server_is_waited_for_but_not_forever() {
        let folder = tempfile::tempdir().unwrap();
        let reserve = Reserve::open(&folder.path().join("reserve"), Limits::default());
        let web = Arc::new(server(folder.path(), Vec::new()));
        web.starting.store(1, Relaxed);
        let address = web.clone().serve();
        let (end, _) = fetch(address, &reserve);
        assert!(end.is_ok_and(|p| p.received > 1_000_000) && web.starting.load(Relaxed) == 0);
        web.starting.store(usize::MAX, Relaxed);
        let since = Instant::now();
        let tired = by_web(address, "serveur", key(), &reserve, |_| {}, SHORT);
        assert!(matches!(tired, Err(Failure::Off(_))) && since.elapsed() >= SHORT.starting, "{tired:?}");
    }

    /// Les gros descendent, les petits restent à la connexion du jeu ; la fois suivante, une question suffit.
    #[test]
    fn what_weighs_comes_before_the_door() {
        let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let web = Arc::new(server(d.path(), Vec::new()));
        let address = web.clone().serve();
        let reserve = Reserve::open(j.path(), Limits::default());
        let list = reserve.verify(&web.list, &ServerKey::from_seed(&KEY).public()).unwrap();
        let old = reserve.partial(&list, &Hash([7; 32])).unwrap().with_extension("");
        std::fs::write(&old, b"un objet d'une ancienne liste").unwrap();
        let (end, told) = fetch(address, &reserve);
        let end = end.unwrap();
        assert!(end.received == end.total && end.total > 1_300_000 && told[0] == Progress { received: 0, total: end.total }, "{told:?}");
        assert_eq!(web.asked.lock().unwrap().len(), 2);
        assert!(!old.exists(), "ce que le serveur ne donne plus laisse sa place");
        assert_eq!(reserve.missing(&list).hashes.len(), 2, "le manifeste et le script viendront à l'entrée");
        // Une autre partie, un autre programme : il ne relit ni ne redemande rien.
        let again = Reserve::open(j.path(), Limits::default());
        assert_eq!(fetch(address, &again).0, Ok(Progress::default()));
        assert_eq!(web.asked.lock().unwrap().len(), 2);
    }

    /// La connexion tombe sans cesse au milieu : chaque fois, la suite se demande d'où elle en était, et les fichiers sont justes.
    #[test]
    fn a_cut_download_goes_on_from_the_middle() {
        let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let web = Arc::new(server(d.path(), Vec::new()));
        web.cut.store(250_000, Relaxed);
        let address = web.clone().serve();
        let reserve = Reserve::open(j.path(), Limits::default());
        assert!(fetch(address, &reserve).0.is_ok());
        let asked = web.asked.lock().unwrap().clone();
        assert!(asked.iter().any(|(_, from)| *from >= 250_000) && asked.len() >= 5, "{asked:?}");
        let list = reserve.verify(&web.list, &ServerKey::from_seed(&KEY).public()).unwrap();
        assert_eq!(reserve.missing(&list).hashes.len(), 2);
        // Un serveur (ou un hébergement) qui ne sait pas reprendre renvoie tout : le résultat est le même.
        let other = tempfile::tempdir().unwrap();
        let reserve = Reserve::open(other.path(), Limits::default());
        let big = list.resources[0].files.iter().find(|f| f.path == "un.bin").unwrap().hash;
        std::fs::write(reserve.partial(&list, &big).unwrap(), &web.objects[&big.hex()][..1000]).unwrap();
        web.cut.store(0, Relaxed);
        web.whole.store(true, Relaxed);
        assert!(fetch(address, &reserve).0.is_ok());
        assert_eq!(reserve.missing(&list).hashes.len(), 2);
    }

    /// Un hébergeur devant le serveur : tout vient de lui. Ce qu'il n'a pas, ce qu'il abîme ou s'il a disparu, le serveur le donne.
    #[test]
    #[cfg_attr(not(debug_assertions), ignore = "un hébergeur sans https ne vaut qu'en développement")]
    fn a_mirror_takes_the_load() {
        let fresh = || tempfile::tempdir().unwrap();
        // Celui qui a tout, celui à qui il manque un fichier, celui qui ment une fois, celui qui coupe sans cesse, et une adresse où personne n'écoute.
        for case in ["complet", "incomplet", "menteur", "coupé", "disparu"] {
            let (d, j) = (fresh(), fresh());
            let host = TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}/depot", host.local_addr().unwrap());
            let web = Arc::new(server(d.path(), vec![url]));
            let mut mirror = Web { objects: web.objects.clone(), ..Web::default() };
            match case {
                "incomplet" => drop(mirror.objects.remove(&mirror.objects.iter().max_by_key(|(_, o)| o.len()).unwrap().0.clone())),
                "menteur" => mirror.lies.store(1, Relaxed),
                "coupé" => mirror.cut.store(250_000, Relaxed),
                _ => {}
            }
            let mirror = Arc::new(mirror);
            if case == "disparu" { drop(host) } else { mirror.clone().serve_on(host) };
            let address = web.clone().serve();
            let reserve = Reserve::open(j.path(), Limits::default());
            let end = fetch(address, &reserve).0.unwrap();
            let list = reserve.verify(&web.list, &ServerKey::from_seed(&KEY).public()).unwrap();
            assert_eq!((end.received == end.total, reserve.missing(&list).hashes.len()), (true, 2), "{case}");
            let (here, there) = (web.asked.lock().unwrap().len(), mirror.asked.lock().unwrap().len());
            match case {
                "complet" => assert_eq!((here, there), (0, 2)),
                "incomplet" => assert_eq!(here, 1),
                "menteur" => assert!(here == 1 && there == 2, "{here} {there}"),
                "coupé" => assert!(here == 0 && there >= 5, "{here} {there}"),
                _ => assert_eq!((here, there), (2, 0)),
            }
        }
    }

    /// Deux Macca ouverts sur le même serveur : le second attend le premier, et ne redemande rien.
    #[test]
    fn two_at_once_do_not_mix() {
        let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let web = Arc::new(server(d.path(), Vec::new()));
        let address = web.clone().serve();
        std::thread::scope(|s| {
            let all = [0; 3].map(|_| s.spawn(|| fetch(address, &Reserve::open(j.path(), Limits::default())).0));
            all.into_iter().for_each(|one| assert!(one.join().unwrap().is_ok()));
        });
        assert_eq!(web.asked.lock().unwrap().len(), 2);
    }

    /// Rien ne retient le joueur : un objet toujours faux est laissé à la connexion du jeu, et une réponse au goutte à goutte finit par lasser.
    #[test]
    fn it_always_ends() {
        let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let web = Arc::new(server(d.path(), Vec::new()));
        web.lies.store(usize::MAX, Relaxed);
        let address = web.clone().serve();
        let reserve = Reserve::open(j.path(), Limits::default());
        let end = fetch(address, &reserve).0.unwrap();
        assert_eq!((end.received, web.asked.lock().unwrap().len()), (0, 2 * GIVE_UP));
        for (what, time) in [("la liste", SHORT.list), ("les objets", SHORT.stuck)] {
            *web.drips.lock().unwrap() = Some(what);
            let since = Instant::now();
            let end = by_web(address, "serveur", key(), &reserve, |_| {}, SHORT);
            assert!(matches!((&end, what), (Err(Failure::Off(_)), "la liste") | (Err(Failure::Lost(_)), "les objets")), "{what} : {end:?}");
            assert!(since.elapsed() < time + SILENCE, "{what} : {:?}", since.elapsed());
        }
    }

    /// Un octet changé en route se voit, et le fichier se redemande ; une liste signée par un autre est refusée ; un port web absent se dit.
    #[test]
    fn nothing_false_is_kept() {
        let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let web = Arc::new(server(d.path(), Vec::new()));
        web.lies.store(1, Relaxed);
        let address = web.clone().serve();
        let reserve = Reserve::open(j.path(), Limits::default());
        assert!(fetch(address, &reserve).0.is_ok());
        assert_eq!(web.asked.lock().unwrap().len(), 3, "le faux a été redemandé");
        assert!(matches!(by_web(address, "serveur", PublicKey([9; 32]), &reserve, |_| {}, SHORT), Err(Failure::List(_))));
        let nobody = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        assert!(matches!(run(nobody, "serveur", key(), &reserve, |_| {}), Err(Failure::Off(_))), "ni l'un ni l'autre");
    }

    /// Un vrai serveur, son port du jeu, et ses deux gros fichiers parmi des petits.
    fn endpoint(folder: &std::path::Path, settings: Settings) -> (ServerEndpoint, Arc<ServerContent>, Vec<u8>) {
        let (endpoint, content, web) = endpoint_with(folder, settings, Vec::new());
        (endpoint, content, web.list)
    }

    /// Et ces hébergeurs dans sa liste ; ce que l'un d'eux aurait à donner.
    fn endpoint_with(folder: &std::path::Path, settings: Settings, mirrors: Vec<String>) -> (ServerEndpoint, Arc<ServerContent>, Web) {
        let web = server(folder, mirrors.clone());
        let shipping = Shipping::new(ServerKey::from_seed(&KEY), &folder.join("cache"), SendSettings { mirrors, ..SendSettings::default() });
        let content = ServerContent::launch(Arc::new(shipping), Arc::new(Catalog::read(folder))).unwrap();
        content.start_resource("sp-a");
        let endpoint = ServerEndpoint::listen_with("127.0.0.1:0".parse().unwrap(), &Identity::from_bytes(&KEY).unwrap(), settings, Some(content.clone())).unwrap();
        (endpoint, content, web)
    }

    /// Un hébergeur, et un serveur sans port web : ce qui pèse vient de l'un, les petits fichiers de l'autre, et aussi tout ce que l'hébergeur ne donne pas. Il ne reste rien pour l'entrée.
    #[test]
    #[cfg_attr(not(debug_assertions), ignore = "un hébergeur sans https ne vaut qu'en développement")]
    fn a_mirror_and_the_port_of_the_game_share_the_work() {
        for (case, given) in [("complet", 2), ("incomplet", 2), ("menteur", 2), ("disparu", 0)] {
            let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
            let host = TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}/depot", host.local_addr().unwrap());
            let (s, content, web) = endpoint_with(d.path(), Settings::default(), vec![url]);
            content.finished_startup();
            let mut mirror = Web { objects: web.objects.clone(), ..Web::default() };
            match case {
                "incomplet" => drop(mirror.objects.remove(&mirror.objects.iter().max_by_key(|(_, o)| o.len()).unwrap().0.clone())),
                "menteur" => mirror.lies.store(1, Relaxed),
                _ => {}
            }
            let mirror = Arc::new(mirror);
            if case == "disparu" { drop(host) } else { mirror.clone().serve_on(host) };
            let reserve = Reserve::open(j.path(), Limits::default());
            let end = run(s.address(), "serveur", key(), &reserve, |_| {});
            assert!(end.as_ref().is_ok_and(|p| p.received == p.total), "{case} : {end:?}");
            assert!(reserve.missing(&reserve.verify(&web.list, key().bytes()).unwrap()).hashes.is_empty(), "{case} : il ne reste rien pour l'entrée");
            assert_eq!(mirror.asked.lock().unwrap().len(), given, "{case} : seulement ce qui pèse");
        }
    }

    /// Par le port du jeu, tout vient avant l'entrée, les petits aussi ; la fois suivante, rien.
    #[test]
    fn everything_comes_by_the_port_of_the_game() {
        let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (s, content, list) = endpoint(d.path(), Settings::default());
        content.finished_startup();
        let reserve = Reserve::open(j.path(), Limits::default());
        let mut told = Vec::new();
        let end = run(s.address(), "serveur", key(), &reserve, |p| told.push(p)).unwrap();
        assert!(end.received == end.total && end.total > 1_300_000 && told[0].received == 0, "{told:?}");
        let list = reserve.verify(&list, key().bytes()).unwrap();
        assert!(reserve.missing(&list).hashes.is_empty(), "il ne reste rien pour l'entrée");
        assert_eq!(run(s.address(), "serveur", key(), &Reserve::open(j.path(), Limits::default()), |_| {}), Ok(Progress::default()));
    }

    /// La ligne tombe au milieu, longtemps : la suite se demande d'où elle en était, et les fichiers sont justes.
    #[test]
    fn a_lost_line_goes_on_from_the_middle() {
        let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let settings = Settings { inactivity_delay: Duration::from_secs(1), heartbeat: Duration::from_millis(200), files_per_second: 400_000, burst_files: 100_000, ..Settings::default() };
        let (s, content, list) = endpoint(d.path(), settings);
        content.finished_startup();
        let relay = Relay::launch(s.address(), Profile::PERFECT, Profile::PERFECT, 7).unwrap();
        let reserve = Reserve::open(j.path(), Limits::default());
        let most = AtomicU64::new(0);
        let end = std::thread::scope(|t| {
            t.spawn(|| {
                while most.load(Relaxed) < 300_000 {
                    std::thread::sleep(Duration::from_millis(5));
                }
                relay.cut(true);
                std::thread::sleep(Duration::from_secs(3));
                relay.cut(false);
            });
            run(relay.address(), "serveur", key(), &reserve, |p| {
                assert!(p.received >= most.load(Relaxed), "rien ne se reprend du début");
                most.store(p.received, Relaxed);
            })
        });
        assert!(end.is_ok_and(|p| p.received == p.total));
        assert!(reserve.missing(&reserve.verify(&list, key().bytes()).unwrap()).hashes.is_empty());
    }

    /// Quatre téléchargements par adresse, comme par le web : le cinquième l'apprend aussitôt, et une place lâchée se reprend.
    #[test]
    fn an_address_has_four_downloads() {
        let d = tempfile::tempdir().unwrap();
        let (s, content, _) = endpoint(d.path(), Settings::default());
        content.finished_startup();
        let open = || Download::open(s.address(), key(), SILENCE);
        let mut held: Vec<_> = (0..4).map(|_| open().unwrap()).collect();
        assert!(open().err().is_some_and(|e| e.contains("too many downloads")));
        held.pop();
        let since = Instant::now();
        while open().is_err() {
            assert!(since.elapsed() < Duration::from_secs(8), "la place ne se rend pas");
            std::thread::sleep(Duration::from_millis(500));
        }
    }

    /// Un serveur qui démarre fait attendre sa liste : elle vient dès qu'il est prêt, sans nouvelle question.
    #[test]
    fn a_starting_server_answers_when_it_is_ready() {
        let d = tempfile::tempdir().unwrap();
        let (s, content, _) = endpoint(d.path(), Settings::default());
        std::thread::scope(|t| {
            let line = t.spawn(|| Download::open(s.address(), key(), Duration::from_secs(30)).map(|(_, list)| list));
            std::thread::sleep(Duration::from_millis(800));
            assert!(!line.is_finished(), "sa liste n'est pas prête");
            content.finished_startup();
            assert!(line.join().unwrap().is_ok_and(|list| !list.is_empty()));
        });
    }

    /// Un serveur qui ne donne rien avant l'entrée le dit aussitôt ; un objet qu'il n'a plus est laissé à la connexion du jeu.
    #[test]
    fn what_the_server_does_not_give_is_left() {
        let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (s, content, _) = endpoint(d.path(), Settings { downloads: false, ..Settings::default() });
        content.finished_startup();
        let reserve = Reserve::open(j.path(), Limits::default());
        assert!(Download::open(s.address(), key(), SILENCE).err().is_some_and(|e| e.contains("once the game is running")));
        drop(s);
        let s = ServerEndpoint::listen_with("127.0.0.1:0".parse().unwrap(), &Identity::from_bytes(&KEY).unwrap(), Settings::default(), Some(content)).unwrap();
        let (mut line, _) = Download::open(s.address(), key(), SILENCE).unwrap();
        line.ask(&Hash([7; 32]), 0).unwrap();
        assert_eq!(line.answer(&Hash([7; 32])).unwrap(), Reply::Gone);
        drop(line);
        assert!(run(s.address(), "serveur", key(), &reserve, |_| {}).is_ok());
    }
}
