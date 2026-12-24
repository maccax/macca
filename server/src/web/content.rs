//! Le contenu du serveur par le web : la liste signée (`/content`) et chaque objet (`/content/<deux premiers chiffres>/<empreinte>`, le rangement du cache), tels que le joueur les
//! garde, compressés et chiffrés. De quoi télécharger avant d'entrer, et de quoi placer un hébergement devant : le serveur n'envoie alors chaque fichier qu'une fois. Rien ne s'y lit :
//! les clés ne viennent que de la connexion du jeu, une fois le joueur accepté.
use std::collections::{HashMap, HashSet};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::net::{IpAddr, Ipv4Addr, TcpStream};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use macca_content::{Hash, Preparation};
use macca_network::{FilesBudget, FilesSender, ServerContent};

use super::{Request, Response, read_request};

pub const PATH: &str = "/content";
/// Les connexions qui téléchargent en même temps, et celles d'une même adresse. Au-delà, la réponse le dit : le joueur prend ses fichiers par la connexion du jeu.
const TRANSFERS_MAX: usize = 32;
const PER_ADDRESS: usize = 4;
/// Un hébergeur se sert de quelques adresses, pour tous les joueurs. Rien ne dit qu'une adresse est la sienne : aucune ne prend plus de la moitié des places.
const PER_HOST: usize = 16;
/// Une connexion fait ses demandes l'une après l'autre ; entre deux, elle n'attend pas plus.
const IDLE: Duration = Duration::from_secs(if cfg!(test) { 60 } else { 5 });
const REQUESTS_MAX: usize = 1000;
const CHUNK: usize = 64 << 10;
/// Ce qu'une demande coûte au débit, en octets, même quand sa réponse est vide : des milliers de petites demandes ne prennent pas le processeur du serveur.
const REQUEST_COST: usize = 4 << 10;
/// Un morceau en plus de temps que cela : ce client tient une place pour rien.
const CHUNK_TIME: Duration = Duration::from_secs(20);
const KNOWN_MAX: usize = 1 << 17;

pub struct Content {
    server: Arc<ServerContent>,
    budget: FilesBudget,
    /// `web_contentMirrors` est réglé : un hébergeur se sert ici.
    hosted: bool,
    /// Les connexions de chaque adresse, et le débit qu'elles se partagent.
    places: Mutex<HashMap<IpAddr, (usize, FilesSender)>>,
    /// Les objets déjà relus et vérifiés : une reprise en leur milieu ne les relit pas en entier.
    known: Mutex<HashSet<Hash>>,
}

/// Une place, rendue quand la connexion finit, comment qu'elle finisse.
struct Place<'a> {
    content: &'a Content,
    ip: IpAddr,
    sender: FilesSender,
}

impl Drop for Place<'_> {
    fn drop(&mut self) {
        let mut places = lock(&self.content.places);
        if let Some((n, _)) = places.get_mut(&self.ip) {
            *n -= 1;
            if *n == 0 {
                places.remove(&self.ip);
            }
        }
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// La liste, ou un objet : ce chemin est à nous.
pub(super) fn ours(path: &str) -> bool {
    path.strip_prefix(PATH).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// `/ab/ab…` : les deux premiers chiffres, puis les soixante-quatre, hexadécimaux et en minuscules.
fn hash_of(rest: &str) -> Option<Hash> {
    let (folder, name) = rest.strip_prefix('/')?.split_once('/')?;
    let digits = name.as_bytes();
    let digit = |b: u8| match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    };
    let mut hash = [0u8; 32];
    if digits.len() != 64 || folder.as_bytes() != &digits[..2] {
        return None;
    }
    for (to, [high, low]) in hash.iter_mut().zip(digits.as_chunks::<2>().0) {
        *to = digit(*high)? << 4 | digit(*low)?;
    }
    Some(Hash(hash))
}

impl Content {
    pub fn new(server: Arc<ServerContent>, budget: FilesBudget, hosted: bool) -> Content {
        Content { server, budget, hosted, places: Mutex::default(), known: Mutex::default() }
    }

    /// Les demandes d'un hébergeur ne se comptent pas comme celles d'un passant.
    pub(super) fn hosted(&self) -> bool {
        self.hosted
    }

    fn place(&self, ip: IpAddr) -> Option<Place<'_>> {
        let mut places = lock(&self.places);
        let most = if self.hosted { PER_HOST } else { PER_ADDRESS };
        if places.values().map(|(n, _)| n).sum::<usize>() >= TRANSFERS_MAX || places.get(&ip).is_some_and(|(n, _)| *n >= most) {
            return None;
        }
        let (n, sender) = places.entry(ip).or_insert_with(|| (0, self.budget.sender(self.hosted)));
        *n += 1;
        Some(Place { content: self, ip, sender: sender.clone() })
    }

    /// Répond à cette demande, puis à celles qui la suivent sur la même connexion.
    pub(super) fn serve(&self, stream: &mut TcpStream, ip: Option<IpAddr>, mut request: Request) {
        // Une IPv6 compte par son bloc, comme pour les autres pages.
        let Some(place) = self.place(macca_network::subscriber(ip.unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED)))) else {
            let _ = stream.write_all(&Response::busy().bytes(request.head));
            return;
        };
        for _ in 0..REQUESTS_MAX {
            if !self.answer(stream, &place.sender, &request) || request.close {
                return;
            }
            match read_request(stream, IDLE) {
                Some(next) if ours(&next.path) => request = next,
                _ => return,
            }
        }
    }

    /// Vrai si la connexion peut servir à la suite.
    fn answer(&self, stream: &mut TcpStream, sender: &FilesSender, r: &Request) -> bool {
        sender.charge(REQUEST_COST);
        if r.other_method {
            return last(stream, r, Response::other_method());
        }
        // Le serveur démarre encore : sa liste n'est pas faite.
        let Some(p) = self.server.last() else { return last(stream, r, Response::busy()) };
        let rest = &r.path[PATH.len()..];
        if rest.is_empty() {
            let tag = format!("\"{}\"", p.content.number);
            let head = format!("ETag: {tag}\r\nCache-Control: public, max-age=5\r\n");
            if r.have.as_deref() == Some(tag.as_str()) {
                return write(stream, headers(r, "304 Not Modified", None, &head).as_bytes()).is_ok();
            }
            return send(stream, sender, r, &mut &*p.manifest, p.manifest.len() as u64, "200 OK", &head);
        }
        let Some((hash, size)) = hash_of(rest).and_then(|h| Some((h, p.object_size(&h)?))) else { return last(stream, r, Response::not_found()) };
        // Un objet porte son empreinte pour nom : il ne change jamais.
        let head = format!("ETag: \"{}\"\r\nAccept-Ranges: bytes\r\nCache-Control: public, max-age=31536000, immutable\r\n", hash.hex());
        if r.have.as_deref().is_some_and(|t| t.trim_matches('"') == hash.hex()) {
            return write(stream, headers(r, "304 Not Modified", None, &head).as_bytes()).is_ok();
        }
        let (from, to) = match r.range {
            None => (0, size),
            Some((from, to)) if from < size => (from, to.map_or(size, |t| t.saturating_add(1).min(size))),
            Some(_) => return write(stream, headers(r, "416 Range Not Satisfiable", Some(0), &format!("Content-Range: bytes */{size}\r\n")).as_bytes()).is_ok(),
        };
        let mut file = match self.open(&p, &hash) {
            Ok(f) => f,
            Err(e) => {
                tracing::warn!("web : {} : {e}", hash.hex());
                return last(stream, r, Response::busy());
            }
        };
        if from > 0 && file.seek(SeekFrom::Start(from)).is_err() {
            return last(stream, r, Response::busy());
        }
        let (status, head) = if r.range.is_some() { ("206 Partial Content", format!("{head}Content-Range: bytes {from}-{}/{size}\r\n", to - 1)) } else { ("200 OK", head) };
        send(stream, sender, r, &mut file, to - from, status, &head)
    }

    /// L'objet, relu en entier la première fois. Abîmé dans le cache, il est refait : la demande suivante le trouvera.
    fn open(&self, p: &Preparation, hash: &Hash) -> Result<std::fs::File, String> {
        let missing = || "absent".to_owned();
        if lock(&self.known).contains(hash) {
            return p.open_known(hash).ok_or_else(missing)?.map(|(f, _)| f).map_err(|e| e.to_string());
        }
        match p.open_object(hash).ok_or_else(missing)? {
            Ok((file, _)) => {
                let mut known = lock(&self.known);
                if known.len() >= KNOWN_MAX {
                    known.clear();
                }
                known.insert(*hash);
                Ok(file)
            }
            Err(e) => {
                self.server.repair(hash);
                Err(e)
            }
        }
    }
}

/// Une réponse qui finit la connexion.
fn last(stream: &mut TcpStream, r: &Request, response: Response) -> bool {
    let _ = write(stream, &response.bytes(r.head));
    false
}

/// `length` : `None` pour une réponse qui n'a jamais de corps.
fn headers(r: &Request, status: &str, length: Option<u64>, more: &str) -> String {
    let length = length.map_or(String::new(), |n| format!("Content-Type: application/octet-stream\r\nContent-Length: {n}\r\n"));
    let then = if r.close { "close" } else { "keep-alive" };
    format!("HTTP/1.1 {status}\r\n{length}{more}X-Content-Type-Options: nosniff\r\nConnection: {then}\r\n\r\n")
}

/// Écrit tout, en [`CHUNK_TIME`] au plus : le délai du système, lui, repart à chaque octet pris.
fn write(stream: &mut TcpStream, mut bytes: &[u8]) -> std::io::Result<()> {
    let end = Instant::now() + CHUNK_TIME;
    while !bytes.is_empty() {
        let left = end.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()).ok_or(ErrorKind::TimedOut)?;
        stream.set_write_timeout(Some(left))?;
        match stream.write(bytes) {
            Ok(0) => return Err(ErrorKind::WriteZero.into()),
            Ok(n) => bytes = &bytes[n..],
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

/// Envoie `length` octets de `from`, au débit des fichiers. Faux si la connexion est perdue, ou trop lente.
fn send(stream: &mut TcpStream, sender: &FilesSender, r: &Request, from: &mut impl Read, length: u64, status: &str, head: &str) -> bool {
    if write(stream, headers(r, status, Some(length), head).as_bytes()).is_err() {
        return false;
    }
    let (mut left, mut chunk) = (if r.head { 0 } else { length }, vec![0; CHUNK]);
    while left > 0 {
        let n = left.min(CHUNK as u64) as usize;
        if from.read_exact(&mut chunk[..n]).is_err() {
            return false;
        }
        sender.pay(n);
        if write(stream, &chunk[..n]).is_err() {
            return false;
        }
        left -= n as u64;
    }
    true
}

#[cfg(test)]
mod tests {
    use macca_content::{ContentManifest, Limits, SendSettings, ServerKey, Shipping};
    use macca_network::{Identity, ServerEndpoint, Settings};
    use macca_resources::scriptings::Catalog;

    use super::super::{Public, WebSettings, serve};
    use super::*;

    struct Bench {
        folder: tempfile::TempDir,
        _endpoint: ServerEndpoint,
        address: std::net::SocketAddr,
        key: [u8; 32],
        content: Arc<ServerContent>,
    }

    /// Un serveur avec une ressource, et son port web.
    fn bench(settings: Settings) -> Bench {
        bench_with(settings, false)
    }

    fn bench_with(settings: Settings, hosted: bool) -> Bench {
        let folder = tempfile::tempdir().unwrap();
        let write = |path: &str, bytes: &[u8]| {
            let p = folder.path().join("resources/sp-a").join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, bytes).unwrap();
        };
        write("manifest.lua", b"client_script 'cl.lua'\nfiles { 'son.bin' }\n");
        write("cl.lua", b"print('un secret')\n");
        // Ne se compresse pas : l'objet pèse autant.
        let (mut noise, mut n) = (Vec::new(), 7u32);
        while noise.len() < 300_000 {
            n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            noise.push((n >> 24) as u8);
        }
        write("son.bin", &noise);
        let shipping = Shipping::new(ServerKey::from_seed(&[5; 32]), &folder.path().join("cache"), SendSettings::default());
        let content = ServerContent::launch(Arc::new(shipping), Arc::new(Catalog::read(folder.path()))).unwrap();
        let endpoint = ServerEndpoint::listen_with("127.0.0.1:0".parse().unwrap(), &Identity::from_bytes(&[5; 32]).unwrap(), settings, Some(content.clone())).unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        serve(listener, WebSettings::default(), Arc::new(Public::default), Some(Content::new(content.clone(), endpoint.files_budget(), hosted)), None).unwrap();
        let key = content.public_key();
        Bench { folder, _endpoint: endpoint, address, key, content }
    }

    fn path(h: &Hash) -> String {
        let h = h.hex();
        format!("{PATH}/{}/{h}", &h[..2])
    }

    impl Bench {
        fn ready(&self) {
            self.content.change_catalog(Arc::new(Catalog::read(self.folder.path())));
            start(&self.content);
            let since = Instant::now();
            while self.content.last().is_none_or(|p| p.content.resources.is_empty()) {
                assert!(since.elapsed() < Duration::from_secs(10), "pas de contenu");
                std::thread::sleep(Duration::from_millis(5));
            }
        }

        fn open(&self) -> TcpStream {
            let s = TcpStream::connect(self.address).unwrap();
            s.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
            s
        }

        /// Tant de places prises. Chacune demande aussitôt ouverte : le serveur ferme celle qui tarde, et un PC chargé tarde.
        fn hold(&self, n: usize) -> Vec<TcpStream> {
            let one = |_| {
                let mut s = self.open();
                assert!(ask(&mut s, "HEAD /content HTTP/1.1\r\n\r\n").0.contains("200"));
                s
            };
            (0..n).map(one).collect()
        }
    }

    /// La ressource est démarrée, comme le ferait la couche.
    fn start(content: &ServerContent) {
        content.start_resource("sp-a");
    }

    /// Une demande sur cette connexion : la première ligne, les en-têtes, le corps.
    fn ask(s: &mut TcpStream, request: &str) -> (String, String, Vec<u8>) {
        s.write_all(request.as_bytes()).unwrap();
        let (mut head, mut byte) = (Vec::new(), [0; 1]);
        while !head.ends_with(b"\r\n\r\n") {
            s.read_exact(&mut byte).unwrap();
            head.push(byte[0]);
        }
        let head = String::from_utf8(head).unwrap();
        let length = head.lines().find_map(|l| l.strip_prefix("Content-Length: ")?.parse().ok());
        assert_eq!(length.is_none(), head.contains(" 304 "), "{head}");
        let mut body = vec![0; length.filter(|_| !request.starts_with("HEAD")).unwrap_or(0)];
        s.read_exact(&mut body).unwrap();
        (head.lines().next().unwrap().to_owned(), head, body)
    }

    /// La liste, puis ses objets, sur une seule connexion : ce sont ceux de la connexion du jeu, et rien ne s'y lit.
    #[test]
    fn the_list_and_its_objects() {
        let b = bench(Settings::default());
        let mut s = b.open();
        assert!(ask(&mut s, "GET /content HTTP/1.1\r\n\r\n").0.contains("503"), "le serveur démarre");
        b.ready();
        let mut s = b.open();
        let (status, head, list) = ask(&mut s, "GET /content HTTP/1.1\r\n\r\n");
        assert!(status.ends_with("200 OK") && head.contains("max-age=5"), "{head}");
        let list = ContentManifest::verify(&list, &b.key, &Limits::default()).unwrap();
        let files = &list.resources[0].files;
        assert_eq!(files.len(), 3);
        for f in files {
            let (_, head, object) = ask(&mut s, &format!("GET {} HTTP/1.1\r\n\r\n", path(&f.hash)));
            assert!(head.contains("immutable") && Hash::of(&object) == f.hash, "{} : {head}", f.path);
            assert!(!object.windows(9).any(|w| w == b"un secret"));
        }
        // La même liste ne se redonne pas ; un objet déjà gardé non plus.
        let tag = head.lines().find_map(|l| l.strip_prefix("ETag: ")).unwrap();
        assert!(ask(&mut s, &format!("GET /content HTTP/1.1\r\nif-none-match: {tag}\r\n\r\n")).0.contains("304"));
        // Une reprise au milieu, deux fois.
        let sound = files.iter().find(|f| f.path == "son.bin").unwrap();
        let path = path(&sound.hash);
        let whole = ask(&mut s, &format!("GET {path} HTTP/1.1\r\n\r\n")).2;
        for from in [1, 250_000] {
            let (status, head, end) = ask(&mut s, &format!("GET {path} HTTP/1.1\r\nRange: bytes={from}-\r\n\r\n"));
            assert!(status.contains("206") && head.contains(&format!("Content-Range: bytes {from}-{}/{}", whole.len() - 1, whole.len())), "{head}");
            assert!(end == whole[from..]);
        }
        assert_eq!(ask(&mut s, &format!("GET {path} HTTP/1.1\r\nRange: bytes=10-19\r\n\r\n")).2, whole[10..20]);
        let (status, head, body) = ask(&mut s, &format!("HEAD {path} HTTP/1.1\r\n\r\n"));
        assert!(status.contains("200") && head.contains(&format!("Content-Length: {}", whole.len())) && body.is_empty(), "{head}");
        assert!(ask(&mut s, &format!("GET {path} HTTP/1.1\r\nIf-None-Match: \"{}\"\r\n\r\n", sound.hash.hex())).0.contains("304"));
        assert!(ask(&mut s, &format!("GET {path} HTTP/1.1\r\nRange: bytes=999999999-\r\n\r\n")).0.contains("416"));
        // Un intervalle à l'envers n'en est pas un ; la connexion a servi à toutes ces demandes.
        assert_eq!(ask(&mut s, &format!("GET {path} HTTP/1.1\r\nRange: bytes=20-10\r\n\r\n")).2.len(), whole.len());
    }

    /// Une empreinte inconnue ne se distingue pas d'une adresse inconnue ; rien ne s'écrit.
    #[test]
    fn what_is_not_there_says_nothing() {
        let b = bench(Settings::default());
        b.ready();
        let get = |request: String| {
            let mut s = b.open();
            s.write_all(request.as_bytes()).unwrap();
            let mut out = Vec::new();
            s.read_to_end(&mut out).unwrap();
            out
        };
        let unknown = get("GET /rien HTTP/1.1\r\n\r\n".into());
        assert!(unknown.starts_with(b"HTTP/1.1 404"));
        let (small, big) = ("ab".repeat(32), "AB".repeat(32));
        for path in [format!("/content/ab/{small}"), format!("/content/{small}"), "/content/".into(), "/content/../server.cfg".into(), format!("/content/AB/{big}"), "/contents".into()] {
            assert_eq!(get(format!("GET {path} HTTP/1.1\r\n\r\n")), unknown, "{path}");
        }
        assert!(get("PUT /content HTTP/1.1\r\n\r\n".into()).starts_with(b"HTTP/1.1 405"));
    }

    /// Un corps n'est pas une demande de plus : une seule réponse, et la connexion finit.
    #[test]
    fn a_body_is_never_the_next_request() {
        let b = bench(Settings::default());
        b.ready();
        let (mut s, hidden) = (b.open(), "GET /content HTTP/1.1\r\n\r\n");
        let (status, head, _) = ask(&mut s, &format!("HEAD /content HTTP/1.1\r\nContent-Length: {}\r\n\r\n", hidden.len()));
        assert!(status.contains("200") && head.contains("Connection: close"), "{head}");
        let _ = s.write_all(hidden.as_bytes());
        assert!(matches!(s.read(&mut [0; 1]), Ok(0) | Err(_)), "une seconde réponse");
        // Collée à la première : pas de réponse perdue sans que le client le sache.
        let mut s = b.open();
        assert!(ask(&mut s, &format!("HEAD /content HTTP/1.1\r\n\r\n{hidden}")).1.contains("Connection: close"));
        assert!(matches!(s.read(&mut [0; 1]), Ok(0) | Err(_)));
    }

    /// Quatre connexions par adresse, la cinquième est renvoyée ; une place se rend. Un client qui n'écrit pas sa demande est fermé, au goutte à goutte aussi.
    #[test]
    fn places_are_counted_and_the_slow_are_closed() {
        let b = bench(Settings::default());
        b.ready();
        let mut held = b.hold(PER_ADDRESS);
        assert!(ask(&mut b.open(), "GET /content HTTP/1.1\r\n\r\n").0.contains("503"));
        // Les autres pages répondent toujours.
        assert!(ask(&mut b.open(), "GET /info.json HTTP/1.1\r\n\r\n").0.contains("200"));
        held.pop();
        let since = Instant::now();
        while ask(&mut b.open(), "HEAD /content HTTP/1.1\r\n\r\n").0.contains("503") {
            assert!(since.elapsed() < Duration::from_secs(5), "la place ne se rend pas");
            std::thread::sleep(Duration::from_millis(50));
        }
        let mut drop_by_drop = b.open();
        let since = Instant::now();
        while drop_by_drop.write_all(b"G").is_ok() && since.elapsed() < Duration::from_secs(9) {
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(since.elapsed() < Duration::from_secs(8), "un client au goutte à goutte tient sa place");
    }

    /// Un hébergeur prend jusqu'à la moitié des places d'une même adresse, sans le débit d'un joueur.
    #[test]
    fn a_host_takes_more_but_not_everything() {
        let b = bench_with(Settings { files_per_second: 1000, burst_files: 1000, ..Settings::default() }, true);
        b.ready();
        let list = ContentManifest::verify(&ask(&mut b.open(), "GET /content HTTP/1.1\r\n\r\n").2, &b.key, &Limits::default()).unwrap();
        let sound = list.resources[0].files.iter().find(|f| f.path == "son.bin").unwrap().hash;
        let mut held = b.hold(PER_HOST);
        assert!(ask(&mut b.open(), "GET /content HTTP/1.1\r\n\r\n").0.contains("503"));
        let since = Instant::now();
        let sizes: Vec<usize> = (0..2).map(|i| ask(&mut held[i], &format!("GET {} HTTP/1.1\r\n\r\n", path(&sound))).2.len()).collect();
        assert!(sizes[0] >= 300_000 && sizes[0] == sizes[1], "{sizes:?}");
        assert!(since.elapsed() < Duration::from_secs(5), "à mille octets par seconde, il y serait encore");
    }

    /// Mille petites demandes coûtent comme de vrais fichiers.
    #[test]
    fn small_requests_are_not_free() {
        let b = bench(Settings { files_per_second: 100 * REQUEST_COST as u32, burst_files: 1000, ..Settings::default() });
        b.ready();
        let (mut s, since) = (b.open(), Instant::now());
        (0..60).for_each(|_| assert!(ask(&mut s, "HEAD /content HTTP/1.1\r\n\r\n").0.contains("200")));
        assert!(since.elapsed() > Duration::from_millis(500), "soixante demandes en {:?}", since.elapsed());
    }

    /// Le web paie au budget de tous les fichiers du serveur, et les connexions d'un joueur se partagent le sien.
    #[test]
    fn it_pays_the_budget_of_the_files() {
        let slow = [
            (1, Settings { files_total_per_second: 200_000, burst_total_files: 1000, ..Settings::default() }),
            (2, Settings { files_per_second: 400_000, burst_files: 1000, ..Settings::default() }),
        ];
        for (lines, settings) in slow {
            let b = bench(settings);
            b.ready();
            let list = ContentManifest::verify(&ask(&mut b.open(), "GET /content HTTP/1.1\r\n\r\n").2, &b.key, &Limits::default()).unwrap();
            let sound = list.resources[0].files.iter().find(|f| f.path == "son.bin").unwrap().hash;
            let since = Instant::now();
            std::thread::scope(|s| {
                (0..lines).for_each(|_| drop(s.spawn(|| ask(&mut b.open(), &format!("GET {} HTTP/1.1\r\n\r\n", path(&sound))))));
            });
            assert!(since.elapsed() > Duration::from_millis(1200), "{lines} fois 300 Ko en {:?}", since.elapsed());
        }
    }
}
