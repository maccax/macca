//! Télécharger avant d'entrer (`--fetch`) : la liste signée du serveur par son port web, puis les gros objets qui manquent à la réserve du joueur. Le jeu n'est pas lancé, et le serveur ne
//! compte personne. Rien ne se lit : tout reste chiffré, les clés viennent avec l'accueil. Ce qui ne se prend pas ici (un serveur sans port web, les petits fichiers, une liste qui change
//! entre-temps) arrive par la connexion du jeu, comme sans ce téléchargement.
use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Error, ErrorKind, Read, Seek, SeekFrom, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use macca_content::{CheckedManifest, Hash, Reserve};

/// Les connexions à la fois : autant que le serveur en donne à une adresse.
const LINES: usize = 4;
/// Plus petit, un objet vient par la connexion du jeu, qui en demande seize d'avance : un par un, des milliers de petits fichiers prendraient plus de temps qu'un gros.
const LIGHT: u64 = 64 << 10;
/// La liste, au plus : plus de cent mille fichiers.
const LIST_MAX: u64 = 64 << 20;
const CONNECT: Duration = Duration::from_secs(5);
/// Rien ne vient depuis ce temps : la connexion est refaite, et reprend où elle en était.
const SILENCE: Duration = Duration::from_secs(10);
/// Rien n'avance nulle part depuis ce temps : le téléchargement s'arrête, ce qui est arrivé reste.
const STUCK: Duration = Duration::from_secs(20);
const PAUSE: Duration = Duration::from_secs(2);
const CHUNK: usize = 64 << 10;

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
    stream: BufReader<TcpStream>,
    host: String,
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
        stream.set_read_timeout(Some(SILENCE))?;
        stream.set_write_timeout(Some(SILENCE))?;
        let _ = stream.set_nodelay(true);
        Ok(Line { stream: BufReader::with_capacity(CHUNK, stream), host: host.to_owned() })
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
        self.stream.get_mut().write_all(request.as_bytes())?;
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
}

struct Work<'a> {
    reserve: &'a Reserve,
    list: &'a CheckedManifest,
    address: SocketAddr,
    host: &'a str,
    todo: Mutex<VecDeque<(Hash, u64)>>,
    received: AtomicU64,
    /// Les fils au travail.
    working: AtomicUsize,
    failure: Mutex<Option<Failure>>,
}

impl Work<'_> {
    /// Un objet, depuis ce qu'il en reste sur le disque.
    fn object(&self, line: &mut Option<Line>, hash: &Hash, size: u64) -> Result<End, Error> {
        let path = self.reserve.partial(self.list, hash).map_err(|e| self.disk(e.to_string()))?;
        // Pas « ajouter à la fin » : Windows ne laisse pas raccourcir un fichier ouvert ainsi.
        let mut file = OpenOptions::new().write(true).create(true).truncate(false).open(&path).map_err(|e| self.disk(format!("{} : {e}", path.display())))?;
        let mut have = file.seek(SeekFrom::End(0))?;
        if have > size {
            self.restart(&mut file, &mut have)?;
        }
        if have < size {
            if line.is_none() {
                *line = Some(Line::open(self.address, self.host)?);
            }
            let Some(open) = line else { return Ok(End::Busy) };
            let answer = open.ask(&format!("/content{}", place(hash)), have)?;
            let wanted = match answer.status {
                206 if answer.from == have => size - have,
                // Il ne sait pas reprendre : tout, depuis le début.
                200 => {
                    self.restart(&mut file, &mut have)?;
                    size
                }
                404 => {
                    *line = None;
                    let _ = std::fs::remove_file(&path);
                    self.received.fetch_sub(have, Relaxed);
                    return Ok(End::Gone);
                }
                _ => {
                    *line = None;
                    return Ok(End::Busy);
                }
            };
            if answer.length != wanted {
                return Err(Error::new(ErrorKind::InvalidData, "une autre taille que celle de la liste"));
            }
            let (mut left, mut chunk) = (wanted, vec![0; CHUNK]);
            while left > 0 {
                let n = left.min(CHUNK as u64) as usize;
                let n = open.stream.read(&mut chunk[..n])?;
                if n == 0 {
                    return Err(ErrorKind::UnexpectedEof.into());
                }
                file.write_all(&chunk[..n]).map_err(|e| self.disk(format!("{} : {e}", path.display())))?;
                self.received.fetch_add(n as u64, Relaxed);
                left -= n as u64;
            }
            if answer.close {
                *line = None;
            }
        }
        drop(file);
        match self.reserve.accept(self.list, hash) {
            Ok(()) => Ok(End::Kept),
            Err(macca_content::Refusal::Disk(e)) => Err(self.disk(e)),
            // Abîmé en route, ou un reste d'autre chose : effacé, il se redemande en entier.
            Err(e) => {
                self.received.fetch_sub(size, Relaxed);
                Err(Error::new(ErrorKind::InvalidData, e.to_string()))
            }
        }
    }

    fn restart(&self, file: &mut File, have: &mut u64) -> Result<(), Error> {
        file.set_len(0)?;
        file.rewind()?;
        self.received.fetch_sub(std::mem::take(have), Relaxed);
        Ok(())
    }

    /// Le disque du joueur refuse : inutile d'insister.
    fn disk(&self, why: String) -> Error {
        lock(&self.failure).get_or_insert(Failure::Disk(why.clone()));
        Error::other(why)
    }

    /// Un fil : un objet après l'autre, sur sa connexion. Un raté se remet à la fin de la file.
    fn run(&self) {
        let (mut line, mut tries) = (None, 0);
        while lock(&self.failure).is_none() {
            let Some((hash, size)) = lock(&self.todo).pop_front() else { break };
            match self.object(&mut line, &hash, size) {
                Ok(End::Kept | End::Gone) => {
                    tries = 0;
                    continue;
                }
                Ok(End::Busy) => {}
                Err(_) => line = None,
            }
            lock(&self.todo).push_back((hash, size));
            tries += 1;
            std::thread::sleep(PAUSE.min(Duration::from_millis(100 << tries.min(5))));
        }
        self.working.fetch_sub(1, Relaxed);
    }
}

/// La liste de ce serveur, prouvée par sa clé.
fn list(address: SocketAddr, host: &str, key: &[u8; 32], reserve: &Reserve) -> Result<CheckedManifest, Failure> {
    let off = |e: Error| Failure::Off(e.to_string());
    let mut line = Line::open(address, host).map_err(off)?;
    let answer = line.ask("/content", 0).map_err(off)?;
    if answer.status != 200 || answer.length > LIST_MAX {
        return Err(Failure::Off(format!("{}, {} octets", answer.status, answer.length)));
    }
    let mut bytes = vec![0; answer.length as usize];
    line.stream.read_exact(&mut bytes).map_err(off)?;
    reserve.verify(&bytes, key).map_err(|e| Failure::List(e.to_string()))
}

/// Télécharge ce qui manque ; `tell` dit où on en est, quatre fois par seconde.
pub fn run(address: SocketAddr, host: &str, key: &[u8; 32], reserve: &Reserve, mut tell: impl FnMut(Progress)) -> Result<Progress, Failure> {
    let list = list(address, host, key, reserve)?;
    let size = |h: &Hash| list.input(h).map_or(0, |(_, f)| f.object_size);
    let mut todo: Vec<(Hash, u64)> = reserve.missing(&list).hashes.iter().map(|h| (*h, size(h))).filter(|(_, s)| *s >= LIGHT).collect();
    // Les plus gros d'abord : les derniers finissent ensemble.
    todo.sort_by_key(|(_, s)| std::cmp::Reverse(*s));
    let total = todo.iter().map(|(_, s)| s).sum();
    let already = |h: &Hash| reserve.partial(&list, h).ok().and_then(|p| std::fs::metadata(p).ok()).map_or(0, |m| m.len());
    let received = todo.iter().map(|(h, _)| already(h)).sum();
    let count = todo.len().min(LINES);
    let work = Work {
        reserve,
        list: &list,
        address,
        host,
        todo: Mutex::new(todo.into()),
        received: AtomicU64::new(received),
        working: AtomicUsize::new(count),
        failure: Mutex::default(),
    };
    let now = || Progress { received: work.received.load(Relaxed).min(total), total };
    tell(now());
    std::thread::scope(|s| {
        for _ in 0..count {
            s.spawn(|| work.run());
        }
        let (mut last, mut since) = (now(), Instant::now());
        while work.working.load(Relaxed) > 0 {
            std::thread::sleep(Duration::from_millis(50));
            let p = now();
            if p != last {
                (last, since) = (p, Instant::now());
                tell(p);
                // Le pas de ce qui se dit.
                std::thread::sleep(Duration::from_millis(200));
            } else if since.elapsed() > STUCK {
                lock(&work.failure).get_or_insert(Failure::Lost(format!("{} octets sur {}", p.received, p.total)));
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
    use macca_resources::scriptings::Catalog;

    use super::*;

    const KEY: [u8; 32] = [6; 32];

    /// Un port web de serveur, bien ou mal portant.
    #[derive(Default)]
    struct Web {
        list: Vec<u8>,
        objects: HashMap<String, Vec<u8>>,
        /// Combien d'octets de chaque réponse passent avant que la connexion ne tombe ; zéro : toutes entières.
        cut: AtomicU64,
        /// Un octet changé dans chaque objet, une fois.
        lies: AtomicBool,
        whole: AtomicBool,
        /// Chaque objet demandé, et d'où.
        asked: Mutex<Vec<(String, u64)>>,
    }

    impl Web {
        fn serve(self: Arc<Web>) -> SocketAddr {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let address = listener.local_addr().unwrap();
            std::thread::spawn(move || {
                for s in listener.incoming().flatten() {
                    let web = self.clone();
                    std::thread::spawn(move || web.answer(s));
                }
            });
            address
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
                    if let Some(r) = line.strip_prefix("Range: bytes=") {
                        from = r.trim().trim_end_matches('-').parse().unwrap();
                    }
                    if line == "\r\n" {
                        break;
                    }
                }
                let hash = path.rsplit('/').next().filter(|h| h.len() == 64).unwrap_or_default().to_owned();
                let mut body = if hash.is_empty() { Some(self.list.clone()) } else { self.objects.get(&hash).cloned() };
                if !hash.is_empty() {
                    self.asked.lock().unwrap().push((hash.clone(), from));
                    if let Some(b) = body.as_mut().filter(|_| self.lies.swap(false, Relaxed)) {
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
    fn server(folder: &std::path::Path) -> Web {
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
        let shipping = Shipping::new(ServerKey::from_seed(&KEY), &folder.join("cache"), SendSettings::default());
        let p = shipping.prepare(&Catalog::read(folder), &["sp-a".to_owned()]).unwrap();
        let objects = p.content.resources[0].files.iter().map(|f| (f.hash.hex(), p.object(&f.hash).unwrap().unwrap())).collect();
        Web { list: p.manifest.to_vec(), objects, ..Web::default() }
    }

    fn fetch(address: SocketAddr, reserve: &Reserve) -> (Result<Progress, Failure>, Vec<Progress>) {
        let mut told = Vec::new();
        let end = run(address, "serveur", &ServerKey::from_seed(&KEY).public(), reserve, |p| told.push(p));
        (end, told)
    }

    /// Les gros descendent, les petits restent à la connexion du jeu ; la fois suivante, une question suffit.
    #[test]
    fn what_weighs_comes_before_the_door() {
        let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let web = Arc::new(server(d.path()));
        let address = web.clone().serve();
        let reserve = Reserve::open(j.path(), Limits::default());
        let (end, told) = fetch(address, &reserve);
        let end = end.unwrap();
        assert!(end.received == end.total && end.total > 1_300_000 && told[0] == Progress { received: 0, total: end.total }, "{told:?}");
        assert_eq!(web.asked.lock().unwrap().len(), 2);
        let list = reserve.verify(&web.list, &ServerKey::from_seed(&KEY).public()).unwrap();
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
        let web = Arc::new(server(d.path()));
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

    /// Un octet changé en route se voit, et le fichier se redemande ; une liste signée par un autre est refusée ; un port web absent se dit.
    #[test]
    fn nothing_false_is_kept() {
        let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let web = Arc::new(server(d.path()));
        web.lies.store(true, Relaxed);
        let address = web.clone().serve();
        let reserve = Reserve::open(j.path(), Limits::default());
        assert!(fetch(address, &reserve).0.is_ok());
        assert_eq!(web.asked.lock().unwrap().len(), 3, "le faux a été redemandé");
        assert!(matches!(run(address, "serveur", &[9; 32], &reserve, |_| {}), Err(Failure::List(_))));
        let nobody = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        assert!(matches!(run(nobody, "serveur", &KEY, &reserve, |_| {}), Err(Failure::Off(_))));
    }
}
