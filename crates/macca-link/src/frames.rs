//! Les trames que le jeu et `macca-net` s'écrivent dans les anneaux : `MESSAGE`, `VOICE` et `END` dans les deux sens, `RELEASE`
//! vers `macca-net`, `STATE`, `FILE`, `STREAM` et `CATALOG` vers le jeu. Petit-boutiste ; un texte : sa longueur (u32) puis
//! l'UTF-8. Le décodeur ne panique jamais : chaque longueur est bornée, des octets en trop sont un refus.

use macca_resources::stream::{HEAD, StreamFile};
use macca_sync::NetId;

use crate::Kind;

pub const MESSAGE: u8 = 1;
pub const END: u8 = 2;
pub const STATE: u8 = 3;
pub const FILE: u8 = 4;
pub const CATALOG: u8 = 5;
pub const RELEASE: u8 = 6;
/// La pose du corps d'un joueur (un `EntityMessage::Body`), donnée au jeu dès son arrivée, sans attendre le tick de la couche.
pub const BODY: u8 = 7;
/// Un fichier du dossier `stream/` d'une ressource : où il est sur le disque du joueur et de quoi l'ouvrir, jamais ses octets. Après son catalogue, avec
/// l'accueil du serveur.
pub const STREAM: u8 = 8;
/// Le jeu regarde les mesures de la connexion (1), ou ne les regarde plus (0).
pub const WATCH: u8 = 9;
/// Ces mesures ([`NetStats`]), plusieurs fois par seconde tant qu'il les regarde.
pub const STATS: u8 = 10;
/// Le vocal : les ordres du jeu au programme du son, et ce qu'il en dit (`macca_voice::wire`), tels quels.
pub const VOICE: u8 = 11;

/// Un nom de ressource, au plus.
pub const MAX_NAME: usize = 256;
/// Un chemin dans une ressource, au plus.
pub const MAX_PATH: usize = 1024;
/// Une raison ou une adresse, au plus.
pub const MAX_TEXT: usize = 4096;
/// Les octets d'un morceau de fichier, au plus.
pub const CHUNK: usize = 64 << 10;
/// Les fichiers d'une trame du catalogue, au plus.
pub const CATALOG_PER_FRAME: usize = 1024;

/// Une étape de la connexion, dite par `macca-net` au jeu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// La connexion au serveur commence.
    Connection { address: String },
    /// Les fichiers des ressources arrivent : ce qui est reçu, sur ce qui manquait.
    Download { received_objects: u64, total_objects: u64, received_bytes: u64, total_bytes: u64 },
    /// Tout est là : le jeu a les fichiers, la couche peut naître.
    Ready { resources: u32, files: u32, bytes: u64 },
    /// La connexion a échoué avant d'être prête.
    Refusal { kind: Kind, reason: String },
    /// La connexion, prête, s'est fermée (le serveur a renvoyé le joueur, s'est arrêté, ou ne répond plus).
    Cut { kind: Kind, reason: String },
    /// Le serveur ne répond plus, ou la connexion se reprend : le jeu montre « Reconnexion… » sans rien arrêter.
    Reconnect,
    /// La connexion répond de nouveau (reprise, ou revenue d'elle-même) : le jeu ne montre plus rien.
    Resume,
}

const CONNECTION: u8 = 1;
const DOWNLOAD: u8 = 2;
const READY: u8 = 3;
const REFUSAL: u8 = 4;
const CUT: u8 = 5;
const RECONNECT: u8 = 6;
const RESUME: u8 = 7;

fn u32_(v: &mut Vec<u8>, n: u32) {
    v.extend_from_slice(&n.to_le_bytes());
}

fn u64_(v: &mut Vec<u8>, n: u64) {
    v.extend_from_slice(&n.to_le_bytes());
}

/// Un texte coupé à `max` octets, sur un caractère entier.
fn text(v: &mut Vec<u8>, t: &str, max: usize) {
    let mut end = t.len().min(max);
    while !t.is_char_boundary(end) {
        end -= 1;
    }
    u32_(v, end as u32);
    v.extend_from_slice(&t.as_bytes()[..end]);
}

/// La lecture d'une charge, qui refuse au lieu de paniquer.
struct Reader<'a> {
    rest: &'a [u8],
}

impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> Result<&'a [u8], String> {
        if n > self.rest.len() {
            return Err(format!("truncated link frame ({n} bytes wanted, {} left)", self.rest.len()));
        }
        let (a, b) = self.rest.split_at(n);
        self.rest = b;
        Ok(a)
    }

    fn u8_(&mut self) -> Result<u8, String> {
        Ok(self.bytes(1)?[0])
    }

    fn u32_(&mut self) -> Result<u32, String> {
        let o = self.bytes(4)?;
        Ok(u32::from_le_bytes([o[0], o[1], o[2], o[3]]))
    }

    fn u64_(&mut self) -> Result<u64, String> {
        let o = self.bytes(8)?;
        let mut a = [0u8; 8];
        a.copy_from_slice(o);
        Ok(u64::from_le_bytes(a))
    }

    fn text(&mut self, max: usize, what: &str) -> Result<String, String> {
        let n = self.u32_()? as usize;
        if n > max {
            return Err(format!("{what} of {n} bytes in a link frame (maximum {max})"));
        }
        let o = self.bytes(n)?;
        std::str::from_utf8(o).map(str::to_owned).map_err(|_| format!("{what} is not UTF-8 in a link frame"))
    }

    fn end(&self) -> Result<(), String> {
        if self.rest.is_empty() { Ok(()) } else { Err(format!("{} extra bytes in a link frame", self.rest.len())) }
    }
}

/// La charge d'une trame `STATE`.
pub fn state(e: &Step) -> Vec<u8> {
    let mut v = Vec::with_capacity(64);
    match e {
        Step::Connection { address } => {
            v.push(CONNECTION);
            text(&mut v, address, MAX_TEXT);
        }
        Step::Download { received_objects, total_objects, received_bytes, total_bytes } => {
            v.push(DOWNLOAD);
            for n in [received_objects, total_objects, received_bytes, total_bytes] {
                u64_(&mut v, *n);
            }
        }
        Step::Ready { resources, files, bytes } => {
            v.push(READY);
            u32_(&mut v, *resources);
            u32_(&mut v, *files);
            u64_(&mut v, *bytes);
        }
        Step::Refusal { kind, reason } | Step::Cut { kind, reason } => {
            v.push(if matches!(e, Step::Refusal { .. }) { REFUSAL } else { CUT });
            v.push(*kind as u8);
            text(&mut v, reason, MAX_TEXT);
        }
        Step::Reconnect => v.push(RECONNECT),
        Step::Resume => v.push(RESUME),
    }
    v
}

pub fn read_state(payload: &[u8]) -> Result<Step, String> {
    let mut l = Reader { rest: payload };
    let e = match l.u8_()? {
        CONNECTION => Step::Connection { address: l.text(MAX_TEXT, "address")? },
        DOWNLOAD => Step::Download {
            received_objects: l.u64_()?,
            total_objects: l.u64_()?,
            received_bytes: l.u64_()?,
            total_bytes: l.u64_()?,
        },
        READY => Step::Ready { resources: l.u32_()?, files: l.u32_()?, bytes: l.u64_()? },
        g @ (REFUSAL | CUT) => {
            let kind = Kind::from(l.u8_()?);
            let reason = l.text(MAX_TEXT, "reason")?;
            if g == REFUSAL { Step::Refusal { kind, reason } } else { Step::Cut { kind, reason } }
        }
        RECONNECT => Step::Reconnect,
        RESUME => Step::Resume,
        other => return Err(format!("unknown link state {other}")),
    };
    l.end()?;
    Ok(e)
}

/// L'en-tête d'un morceau de fichier ; ses octets suivent dans la même trame.
pub fn file(resource: &str, path: &str, size: u64, place: u64) -> Vec<u8> {
    let mut v = Vec::with_capacity(32 + resource.len() + path.len());
    text(&mut v, resource, MAX_NAME);
    text(&mut v, path, MAX_PATH);
    u64_(&mut v, size);
    u64_(&mut v, place);
    v
}

/// Un morceau de fichier : sa ressource, son chemin, la taille entière du fichier, la place du morceau, ses octets.
pub struct Chunk<'a> {
    pub resource: String,
    pub path: String,
    pub size: u64,
    pub place: u64,
    pub bytes: &'a [u8],
}

pub fn read_file(payload: &[u8]) -> Result<Chunk<'_>, String> {
    let mut l = Reader { rest: payload };
    let resource = l.text(MAX_NAME, "resource name")?;
    let path = l.text(MAX_PATH, "file path")?;
    let size = l.u64_()?;
    let place = l.u64_()?;
    let bytes = l.rest;
    if bytes.len() > CHUNK {
        return Err(format!("file piece of {} bytes in a link frame (maximum {CHUNK})", bytes.len()));
    }
    Ok(Chunk { resource, path, size, place, bytes })
}

/// Un fichier de `stream/`, avec sa ressource.
pub fn stream(resource: &str, file: &StreamFile) -> Vec<u8> {
    let object = file.object.to_string_lossy();
    let mut v = Vec::with_capacity(80 + resource.len() + file.path.len() + object.len());
    text(&mut v, resource, MAX_NAME);
    text(&mut v, &file.path, MAX_PATH);
    text(&mut v, &object, MAX_TEXT);
    v.extend_from_slice(&file.head);
    u64_(&mut v, file.size);
    v.extend_from_slice(&file.key);
    v
}

pub fn read_stream(payload: &[u8]) -> Result<(String, StreamFile), String> {
    let mut l = Reader { rest: payload };
    let resource = l.text(MAX_NAME, "resource name")?;
    let path = l.text(MAX_PATH, "file path")?;
    let object = l.text(MAX_TEXT, "object path")?.into();
    let head = l.bytes(HEAD)?.try_into().map_err(|_| "malformed stream frame")?;
    let size = l.u64_()?;
    let key = l.bytes(32)?.try_into().map_err(|_| "malformed stream frame")?;
    l.end()?;
    Ok((resource, StreamFile { path, head, size, object, key }))
}

/// Une trame du catalogue : son numéro, si elle est la dernière, et ses fichiers (ressource, chemin).
pub fn catalog(number: u64, last: bool, files: &[(String, String)]) -> Vec<u8> {
    let mut v = Vec::with_capacity(16 + files.len() * 48);
    u64_(&mut v, number);
    v.push(u8::from(last));
    u32_(&mut v, files.len() as u32);
    for (r, c) in files {
        text(&mut v, r, MAX_NAME);
        text(&mut v, c, MAX_PATH);
    }
    v
}

pub fn read_catalog(payload: &[u8]) -> Result<(u64, bool, Vec<(String, String)>), String> {
    let mut l = Reader { rest: payload };
    let number = l.u64_()?;
    let last = match l.u8_()? {
        0 => false,
        1 => true,
        other => return Err(format!("malformed boolean {other} in a link frame")),
    };
    let n = l.u32_()? as usize;
    if n > CATALOG_PER_FRAME {
        return Err(format!("{n} files in a catalogue frame (maximum {CATALOG_PER_FRAME})"));
    }
    let mut files = Vec::with_capacity(n);
    for _ in 0..n {
        let r = l.text(MAX_NAME, "resource name")?;
        let c = l.text(MAX_PATH, "file path")?;
        files.push((r, c));
    }
    l.end()?;
    Ok((number, last, files))
}

/// Ce que la connexion a passé depuis son début ; une connexion reprise repart de zéro. En octets UDP, QUIC compris.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NetStats {
    pub round_trip_us: u32,
    pub sent: u64,
    pub received: u64,
    pub sent_packets: u64,
    pub lost_packets: u64,
}

pub fn stats(s: &NetStats) -> Vec<u8> {
    let mut v = Vec::with_capacity(36);
    u32_(&mut v, s.round_trip_us);
    [s.sent, s.received, s.sent_packets, s.lost_packets].into_iter().for_each(|n| u64_(&mut v, n));
    v
}

pub fn read_stats(payload: &[u8]) -> Result<NetStats, String> {
    let mut l = Reader { rest: payload };
    let s = NetStats { round_trip_us: l.u32_()?, sent: l.u64_()?, received: l.u64_()?, sent_packets: l.u64_()?, lost_packets: l.u64_()? };
    l.end()?;
    Ok(s)
}

pub fn read_watch(payload: &[u8]) -> Result<bool, String> {
    match payload {
        [0] => Ok(false),
        [1] => Ok(true),
        _ => Err("malformed watch frame".to_owned()),
    }
}

/// La charge d'une trame `END` : la raison.
pub fn end(reason: &str) -> Vec<u8> {
    let mut v = Vec::with_capacity(4 + reason.len());
    text(&mut v, reason, MAX_TEXT);
    v
}

pub fn read_end(payload: &[u8]) -> Result<String, String> {
    let mut l = Reader { rest: payload };
    let reason = l.text(MAX_TEXT, "reason")?;
    l.end()?;
    Ok(reason)
}

/// La charge d'une trame RELEASE : la case distante rendue et le NetId qu'elle portait.
pub fn release(slot: u16, netid: NetId) -> [u8; 10] {
    let mut v = [0u8; 10];
    v[..2].copy_from_slice(&slot.to_le_bytes());
    v[2..6].copy_from_slice(&netid.index.to_le_bytes());
    v[6..].copy_from_slice(&netid.generation.to_le_bytes());
    v
}

pub fn read_release(payload: &[u8]) -> Result<(u16, NetId), String> {
    let mut l = Reader { rest: payload };
    let slot = l.bytes(2)?;
    let slot = u16::from_le_bytes([slot[0], slot[1]]);
    let netid = NetId { index: l.u32_()?, generation: l.u32_()? };
    l.end()?;
    Ok((slot, netid))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_frame_reads_back_as_written() {
        let steps = [
            Step::Connection { address: "127.0.0.1:30121".into() },
            Step::Download { received_objects: 3, total_objects: 9, received_bytes: 1000, total_bytes: u64::MAX },
            Step::Ready { resources: 7, files: 28, bytes: 72_000 },
            Step::Refusal { kind: Kind::ContentKey, reason: "server key refused: é".into() },
            Step::Cut { kind: Kind::Kicked, reason: "kicked".into() },
            Step::Reconnect,
            Step::Resume,
        ];
        for e in steps {
            assert_eq!(read_state(&state(&e)), Ok(e));
        }
        let mut f = file("sp-lib", "html/index.html", 10, 4);
        f.extend_from_slice(b"abcdef");
        let m = read_file(&f).unwrap();
        let read = (m.resource.as_str(), m.path.as_str(), m.size, m.place, m.bytes);
        assert_eq!(read, ("sp-lib", "html/index.html", 10, 4, &b"abcdef"[..]));
        let list = vec![("a".to_owned(), "fxmanifest.lua".to_owned()), ("b".to_owned(), "c/d.lua".to_owned())];
        assert_eq!(read_catalog(&catalog(5, true, &list)), Ok((5, true, list)));
        assert_eq!(read_end(&end("Exiting")), Ok("Exiting".to_owned()));
        let netid = NetId { index: 70_000, generation: 3 };
        assert_eq!(read_release(&release(511, netid)), Ok((511, netid)));
        assert!(read_release(&release(1, netid)[..9]).is_err());
        assert!(read_release(&[0; 11]).is_err());
    }

    #[test]
    fn frame_bad_formed_is_refused_without_panic() {
        assert!(read_state(&[]).is_err());
        assert!(read_state(&[99]).is_err());
        assert!(read_state(&[CONNECTION, 255, 255, 255, 255]).is_err());
        let mut long = state(&Step::Ready { resources: 1, files: 1, bytes: 1 });
        long.push(0);
        assert!(read_state(&long).is_err());
        assert!(read_end(&[3, 0, 0, 0, 0xff, 0xfe, 0xfd]).is_err());
        assert!(read_catalog(&catalog(1, true, &[])[..12]).is_err());
        let mut too_many = Vec::new();
        u64_(&mut too_many, 1);
        too_many.push(2);
        u32_(&mut too_many, 0);
        assert!(read_catalog(&too_many).is_err());
        let mut big = file("a", "b", 1 << 20, 0);
        big.extend(std::iter::repeat_n(0u8, CHUNK + 1));
        assert!(read_file(&big).is_err());
        // Des octets au hasard (graine fixe) : jamais de panique.
        let mut x = 0x2545_f491_4f6c_dd1du64;
        for _ in 0..20_000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let n = (x % 40) as usize;
            let bytes: Vec<u8> = (0..n).map(|i| (x >> (i % 8 * 8)) as u8).collect();
            let _ = (read_state(&bytes), read_file(&bytes), read_catalog(&bytes), read_end(&bytes));
        }
    }

    #[test]
    fn text_too_many_long_is_cut_on_char_integer() {
        let reason = "é".repeat(MAX_TEXT);
        let Step::Refusal { reason: read_back, .. } = read_state(&state(&Step::Refusal { kind: Kind::Other, reason })).unwrap()
        else {
            panic!()
        };
        assert!(read_back.len() <= MAX_TEXT && read_back.chars().all(|c| c == 'é'));
    }
}
