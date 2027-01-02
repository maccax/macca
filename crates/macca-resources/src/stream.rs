//! Le dossier `stream/` d'une ressource : des fichiers du jeu faits par son auteur (modèles, textures, gestes, cartes). Aucun script ne les lit : le jeu les connaît
//! par leur nom, et vient chercher leurs octets quand il en a besoin.

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

pub const FOLDER: &str = "stream/";
/// Un fichier du jeu commence par là : ce qu'il est, sa version, ses tailles.
pub const HEAD: usize = 16;
/// Au-delà, un fichier part quand même, et le serveur le dit : 18 modèles du jeu sur 162 000 pèsent plus.
pub const HEAVY: u64 = 16 << 20;
/// Le nom d'un fichier, extension comprise : le jeu le range en minuscules.
const MAX_NAME: usize = 96;

/// Un fichier à donner au jeu. Chez le joueur il reste chiffré sur le disque ; `key` l'ouvre.
#[derive(Clone, PartialEq, Eq)]
pub struct StreamFile {
    /// Son chemin dans la ressource, `stream/` compris.
    pub path: String,
    pub head: [u8; HEAD],
    pub size: u64,
    pub object: PathBuf,
    pub key: [u8; 32],
}

impl std::fmt::Debug for StreamFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "StreamFile({}, {} octets)", self.path, self.size)
    }
}

/// Pourquoi un fichier de `stream/` ne peut pas aller au jeu : la clé de son explication dans `locales/`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// Un nom que le jeu ne saurait pas ranger.
    Name,
    /// Fait pour le jeu précédent.
    OlderGame,
    /// Pas un fichier du jeu.
    Foreign,
    /// Coupé, ou d'une autre taille que celle qu'il annonce.
    Size,
    /// Un modèle dont le squelette arrêterait le jeu ([`inspect`]).
    Skeleton,
    /// Un dictionnaire de modèles dont une adresse ne mène nulle part : le jeu s'arrête en le chargeant ([`models_fit`]).
    Model,
    /// Un plan d'intérieur qui arrêterait le jeu ([`crate::interiors`]).
    Interior,
    /// Des murs solides dont le jeu ne ferait rien, ou qui l'arrêteraient ([`crate::interiors::limits`]).
    Walls,
    /// Un fichier de définitions qui fait garder au jeu trop de ses pages, ou pas assez ([`inspect`]).
    Pages,
}

impl Problem {
    pub fn text(self) -> &'static str {
        match self {
            Problem::Name => "content_stream_name",
            Problem::OlderGame => "content_stream_older",
            Problem::Foreign => "content_stream_foreign",
            Problem::Size => "content_stream_size",
            Problem::Skeleton => "content_stream_skeleton",
            Problem::Model => "content_stream_model",
            Problem::Interior => "content_stream_interior",
            Problem::Walls => "content_stream_walls",
            Problem::Pages => "content_stream_pages",
        }
    }
}

/// Le nom sous lequel le jeu le connaît : le dernier morceau du chemin, en minuscules.
pub fn name_of(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase()
}

/// Les fichiers du dossier `stream/` d'une ressource, ses sous-dossiers compris, dans l'ordre des noms ; ceux dont le nom commence par un point, non.
pub fn files_of(resource: &Path) -> Vec<(String, PathBuf)> {
    let (mut found, mut to_see) = (Vec::new(), vec![(FOLDER.trim_end_matches('/').to_owned(), resource.join("stream"))]);
    while let Some((path, folder)) = to_see.pop() {
        for f in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let name = f.file_name().to_string_lossy().into_owned();
            let path = format!("{path}/{name}");
            match f.file_type() {
                _ if name.starts_with('.') => {}
                Ok(t) if t.is_dir() => to_see.push((path, f.path())),
                Ok(t) if t.is_file() => found.push((path, f.path())),
                _ => {}
            }
        }
    }
    found.sort();
    found
}

/// Regarde le nom et le début d'un fichier de `size` octets, sans lire le reste. Le jeu s'arrête net sur certains fichiers faux : ils ne partent pas.
pub fn check(path: &str, head: &[u8], size: u64) -> Result<(), Problem> {
    let name = name_of(path);
    let plain = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'+' | b'^' | b'@');
    let named = name.rsplit_once('.').is_some_and(|(stem, extension)| !stem.is_empty() && !extension.is_empty() && stem.bytes().chain(extension.bytes()).all(plain));
    if !named || name.len() > MAX_NAME {
        return Err(Problem::Name);
    }
    if head.starts_with(b"RSC7") || head.starts_with(b"7CSR") {
        return Err(Problem::OlderGame);
    }
    if !head.starts_with(b"RSC8") {
        return Err(Problem::Foreign);
    }
    let Some(head) = head.first_chunk::<HEAD>() else { return Err(Problem::Size) };
    let word = |i: usize| u32::from_le_bytes([head[i * 4], head[i * 4 + 1], head[i * 4 + 2], head[i * 4 + 3]]);
    let (kind, system, graphics) = (word(1), word(2), word(3));
    // Sa version est dite deux fois, et il annonce la taille de ses deux parties.
    let version = kind & 0xff;
    let whole = HEAD as u64 + u64::from(system & 0x7fff_fff0) + u64::from(graphics & 0xffff_fff0);
    if version == 0 || version != ((system & 15) << 4) | (graphics & 15) || (kind >> 8) & 0x1f != 0x1f || whole != size {
        return Err(Problem::Size);
    }
    Ok(())
}

/// Le contenu d'un fichier déjà reconnu, chez le serveur : ce qui arrêterait le jeu n'en part pas.
pub fn inspect(path: &str, file: &[u8]) -> Result<(), Problem> {
    if !pages_fit(file) {
        return Err(Problem::Pages);
    }
    let name = name_of(path);
    match name.rsplit('.').next().unwrap_or_default() {
        "ztyp" => crate::interiors::plans(file).map(|_| ()).map_err(|_| Problem::Interior),
        "zbn" => crate::interiors::limits(file).map(|_| ()).ok_or(Problem::Walls),
        "zdd" => models_fit(file),
        "zdr" if !System::read(&mut std::io::Cursor::new(file)).is_none_or(|s| bones_counted(&s, 0)) => Err(Problem::Skeleton),
        _ => Ok(()),
    }
}

/// Un modèle à squelette porte son nombre d'os juste devant leur liste : le jeu le relit en rendant le modèle, longtemps après l'avoir chargé, et s'arrête s'il est faux (vrai des
/// 14 532 squelettes du jeu relus). Sans squelette, rien à dire.
fn bones_counted(s: &System, model: usize) -> bool {
    let Some(skeleton) = s.place(model + 0x18) else { return true };
    let bones = s.word(skeleton + 0x68).map(|w| (w >> 32) & 0xffff);
    bones.is_some() && s.place(skeleton + 0x28).and_then(|list| list.checked_sub(16)).is_some_and(|label| s.word(label) == bones && s.word(label + 8) == Some(0))
}

/// Un dictionnaire de modèles (`.zdd`), la forme d'un vêtement par exemple. En le chargeant, le jeu suit ses adresses une à une, et s'arrête sur celle qui ne mène nulle part dans le fichier : une tunique dont le modèle
/// finissait seize octets trop tôt fermait la partie (02/01/2027). Les 46 802 dictionnaires du jeu relus, 155 066 modèles : à ces places, rien, ou une adresse juste.
fn models_fit(file: &[u8]) -> Result<(), Problem> {
    const LONG: usize = 0xe0;
    const ADDRESSES: [usize; 13] = [0x10, 0x18, 0x50, 0x58, 0x60, 0x68, 0xa0, 0xa8, 0xb0, 0xc0, 0xc8, 0xd0, 0xd8];
    let s = System::read(&mut std::io::Cursor::new(file)).ok_or(Problem::Model)?;
    let (system, graphics) = (s.0.len(), file.len() - HEAD - s.0.len());
    let leads = |at: usize| {
        s.word(at).is_some_and(|a| {
            let inside = (a & 0x0fff_ffff) as usize;
            a == 0 || a >> 28 == 5 && inside < system || a >> 28 == 6 && inside < graphics
        })
    };
    let models = (0..s.half(0x38).unwrap_or(0)).map(|k| s.place(s.place(0x30)? + 8 * k)).collect::<Option<Vec<_>>>();
    let models = models.filter(|_| [0x08, 0x20, 0x30].into_iter().all(leads)).ok_or(Problem::Model)?;
    for model in models {
        if model + LONG > system || !ADDRESSES.iter().all(|at| leads(model + at)) {
            return Err(Problem::Model);
        }
        if !bones_counted(&s, model) {
            return Err(Problem::Skeleton);
        }
    }
    Ok(())
}

/// Un fichier de définitions (cartes, types, volumes) dit combien de ses pages de quatre Kio le jeu garde après l'avoir lu ; zéro, toutes. Plus qu'il n'en a, et le jeu s'arrête un peu plus tard, n'importe où
/// (vu en jeu le 31/12/2026). Moins que son contenu, et le jeu prête la fin à un autre fichier pendant qu'il s'en sert : les salles d'une boutique, reconnues 45 secondes, puis plus jamais
/// (01/01/2027 ; des 14 436 fichiers du jeu relus, aucun n'en garde moins).
fn pages_fit(file: &[u8]) -> bool {
    const PAGE: usize = 4096;
    let body = file.get(HEAD..).unwrap_or_default();
    if body.get(0x10..0x16) != Some(b"0DRP\x7a\0") {
        return true;
    }
    let short = |at: usize| body.get(at..).and_then(|b| b.first_chunk()).map_or(0, |b| usize::from(u16::from_le_bytes(*b)));
    let kept = short(0x4e) * PAGE;
    kept == 0 || kept <= body.len() && end_of_content(body, short(0x4c)).is_none_or(|end| end <= kept)
}

/// Où finit le dernier de ses blocs : leur liste est à +38, seize octets chacun, la taille puis l'adresse.
fn end_of_content(body: &[u8], blocks: usize) -> Option<usize> {
    let address = |at: usize| Some((u64::from_le_bytes(*body.get(at..)?.first_chunk()?) & 0x0fff_ffff) as usize);
    let list = address(0x38)?;
    (0..blocks).map(|k| {
        let size = u32::from_le_bytes(*body.get(list + 16 * k + 4..)?.first_chunk()?);
        Some(address(list + 16 * k + 8)? + size as usize)
    }).try_fold(0, |end, block| Some(end.max(block?)))
}

/// Combien d'os porte ce modèle ; aucun s'il n'a pas de squelette.
pub fn bones(file: &[u8]) -> u16 {
    let body = file.get(HEAD..).unwrap_or_default();
    let at = body.get(0x18..).and_then(|b| b.first_chunk()).map(|b| u64::from_le_bytes(*b)).filter(|a| a >> 28 == 5);
    at.and_then(|a| body.get((a & 0x0fff_ffff) as usize + 0x6c..)?.first_chunk()).map_or(0, |b| u16::from_le_bytes(*b))
}

/// Ce que pèse un fichier dans la mémoire d'un joueur, au-delà de sa taille, et ce qu'il risque de ne pas montrer : rien pour ce qui n'est ni un modèle, ni une image.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Load {
    /// Les triangles d'un véhicule, du niveau de détail le plus proche au plus lointain. Zéro : ce fichier ne porte pas ce niveau.
    pub triangles: [u32; 4],
    /// Le plus grand côté de ses images, en points, et le poids de la plus lourde, en octets.
    pub side: u32,
    pub image: u64,
    /// Les morceaux dont l'identifiant empiète sur les huit bits que le jeu se garde : selon ce qui s'y trouve, un morceau ne se dessine pas, son sol et son ombre pourtant là (vu en jeu le 30/12/2026 ; à zéro dans les
    /// 6 917 morceaux du jeu relus).
    pub hidden: u32,
}

/// Le plus lourd des 327 véhicules du jeu, niveau par niveau (bus2_frag, rhino, flatdeck, dump), et la plus grande de leurs images (2 048 points en BC7, ses réductions comprises).
/// Relevé le 26/12/2026 sur leurs 981 fichiers.
pub const HEAVIEST: Load = Load { triangles: [277_474, 171_619, 66_993, 8_884], side: 2_048, image: 5_592_432, hidden: 0 };

/// Lit ce que pèse un fichier de `stream/`, sans lire ses points ni ses images : sa première partie, puis quatre octets par morceau.
pub fn load(path: &str, file: &mut (impl Read + Seek)) -> Load {
    let name = name_of(path);
    let kind = name.rsplit('.').next().unwrap_or_default();
    if !matches!(kind, "zft" | "zdr" | "ztd") {
        return Load::default();
    }
    parts(kind, file).unwrap_or_default()
}

/// Plus de morceaux, de modèles ou d'images que ça : le fichier est faux.
const MOST: usize = 4_096;

/// La première partie d'un fichier du jeu : des mots, et des adresses qui y commencent toutes par 5.
struct System(Vec<u8>);

impl System {
    fn read(file: &mut (impl Read + Seek)) -> Option<Self> {
        let mut head = [0; HEAD];
        file.seek(SeekFrom::Start(0)).ok()?;
        file.read_exact(&mut head).ok()?;
        let size = u32::from_le_bytes(*head[8..].first_chunk()?) & 0x7fff_fff0;
        let mut bytes = Vec::new();
        file.take(u64::from(size)).read_to_end(&mut bytes).ok()?;
        (bytes.len() == size as usize).then_some(Self(bytes))
    }
    fn word(&self, at: usize) -> Option<u64> {
        Some(u64::from_le_bytes(*self.0.get(at..)?.first_chunk()?))
    }
    fn half(&self, at: usize) -> Option<usize> {
        Some(usize::from(u16::from_le_bytes(*self.0.get(at..)?.first_chunk()?)))
    }
    fn place(&self, at: usize) -> Option<usize> {
        self.word(at).filter(|a| a >> 28 == 5).map(|a| (a & 0x0fff_ffff) as usize)
    }
}

/// Les images d'un dictionnaire (`.ztd`), par le code que le jeu cherche ; lues comme il les lit pour les montrer avant les siennes. `None` : un fichier faux, ou une image sans code.
pub fn picture_codes(file: &mut (impl Read + Seek)) -> Option<Vec<u64>> {
    const BY_CODE: u64 = 5;
    let s = System::read(file)?;
    let list = s.place(0x30)?;
    let one = |k: usize| {
        let name = s.place(s.place(list + 8 * k)? + 0x30)?;
        if s.word(name)? & 7 == BY_CODE { s.word(name + 8) } else { None }
    };
    (0..s.half(0x28)?.min(MOST)).map(one).collect()
}

fn parts(kind: &str, file: &mut (impl Read + Seek)) -> Option<Load> {
    let s = System::read(file)?;
    let mut out = Load::default();
    let pictures = if kind == "ztd" {
        Some(0)
    } else {
        let drawing = if kind == "zft" { s.place(0x18)? } else { 0 };
        if kind == "zft" {
            // Un véhicule tient en trois fichiers : le proche a un niveau, le moyen deux, le lointain un.
            let first = if name_end(&s, drawing).ends_with("_hi") { 0 } else if name_end(&s, drawing).ends_with("_mid") { 1 } else { 3 };
            for level in 0..4 - first {
                let Some(list) = s.place(drawing + 0x50 + 8 * level) else { continue };
                let (models, n) = (s.place(list)?, s.half(list + 8)?.min(MOST));
                for model in 0..n {
                    let model = s.place(models + 8 * model)?;
                    let shapes = s.place(model + 8)?;
                    for k in 0..s.half(model + 0x10)?.min(MOST) {
                        let index = s.place(s.place(s.place(shapes + 8 * k)? + 0x40)?)?;
                        let at = s.word(index + 0x18).filter(|a| a >> 28 == 6)? & 0x0fff_ffff;
                        let mut count = [0; 4];
                        file.seek(SeekFrom::Start((HEAD + s.0.len()) as u64 + at + 4)).ok()?;
                        file.read_exact(&mut count).ok()?;
                        out.triangles[first + level] = out.triangles[first + level].saturating_add(u32::from_le_bytes(count));
                    }
                }
            }
        }
        out.hidden = hidden(&s, drawing).unwrap_or(0);
        s.place(drawing + 0x10).and_then(|group| s.place(group + 8))
    };
    if let Some(all) = pictures
        && let Some(list) = s.place(all + 0x30)
    {
        for k in 0..s.half(all + 0x38)?.min(MOST) {
            let one = s.place(list + 8 * k)?;
            let bytes = (s.word(one + 8)? & 0xffff_ffff) * s.half(one + 0xc)? as u64;
            out.side = out.side.max(s.half(one + 0x38)?.max(s.half(one + 0x3a)?) as u32);
            out.image = out.image.max(bytes);
        }
    }
    Some(out)
}

fn hidden(s: &System, drawing: usize) -> Option<u32> {
    let mut found = 0;
    for level in 0..4 {
        let Some(list) = s.place(drawing + 0x50 + 8 * level) else { continue };
        let models = s.place(list)?;
        for model in 0..s.half(list + 8)?.min(MOST) {
            let model = s.place(models + 8 * model)?;
            let shapes = s.place(model + 8)?;
            for k in 0..s.half(model + 0x10)?.min(MOST) {
                found += u32::from(s.word(s.place(shapes + 8 * k)? + 0x30)? & 0xff != 0);
            }
        }
    }
    Some(found)
}

/// Le nom que le fichier se donne, sans ce qui suit le point : c'est lui, pas celui du disque, qui dit sa distance.
fn name_end(s: &System, drawing: usize) -> &str {
    let bytes = s.place(drawing + 0xa8).and_then(|at| s.0.get(at..)).unwrap_or_default();
    let end = bytes.iter().take(MAX_NAME).position(|b| matches!(b, 0 | b'.')).unwrap_or(0);
    std::str::from_utf8(&bytes[..end]).unwrap_or_default()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Un faux fichier du jeu, complet : sa version, puis ses deux tailles (des multiples de 16).
    pub fn file(version: u8, system: u32, graphics: u32) -> Vec<u8> {
        let mut f = b"RSC8".to_vec();
        f.extend([version, 0x1f, 0, 0]);
        f.extend((system | u32::from(version) >> 4).to_le_bytes());
        f.extend((graphics | u32::from(version) & 15).to_le_bytes());
        f.resize(HEAD + (system + graphics) as usize, 7);
        f
    }

    include!("tests/fake_files.rs");

    #[test]
    fn a_file_says_what_it_weighs() {
        let seen = |path: &str, file: &[u8]| load(path, &mut std::io::Cursor::new(file));
        // Le nom que le fichier se donne dit sa distance, même renommé sur le disque.
        assert_eq!(seen("stream/a_hi.zft", &vehicle("a_hi", &[&[7, 5]])).triangles, [12, 0, 0, 0]);
        assert_eq!(seen("stream/b.zft", &vehicle("a_mid", &[&[7], &[2, 1]])).triangles, [0, 7, 3, 0]);
        assert_eq!(seen("stream/a.zft", &vehicle("a", &[&[9]])).triangles, [0, 0, 0, 9]);
        assert_eq!(seen("stream/a.ztd", &pictures(&[(64, 512), (128, 128)])), Load { side: 512, image: 32_768, ..Load::default() });
        // Un morceau sur deux empiète sur ce que le jeu se garde.
        assert_eq!((seen("stream/a_hi.zft", &vehicle_that_hides("a_hi")).hidden, seen("stream/a_hi.zft", &vehicle("a_hi", &[&[7, 5]])).hidden), (1, 0));
        // Un fichier coupé, faux ou d'une autre sorte ne pèse rien, et n'arrête personne.
        let whole = vehicle("a_hi", &[&[7, 5]]);
        for cut in 0..whole.len() {
            seen("stream/a.zft", &whole[..cut]);
        }
        for at in (0..whole.len()).step_by(3) {
            let mut wrong = whole.clone();
            wrong[at] = 0xff;
            seen("stream/a.zft", &wrong);
        }
        assert_eq!((seen("stream/a.zcd", &whole), seen("stream/a.zft", b"")), (Load::default(), Load::default()));
    }

    #[test]
    fn a_dictionary_says_the_codes_of_its_pictures() {
        let seen = |file: &[u8]| picture_codes(&mut std::io::Cursor::new(file));
        let two = named_pictures(&[(0x7ab1_a787_474a_9ff4, (256, 1024)), (0x3049_3a0a_ef79_bf54, (64, 64))]);
        assert_eq!(seen(&two), Some(vec![0x7ab1_a787_474a_9ff4, 0x3049_3a0a_ef79_bf54]));
        assert_eq!(seen(&pictures(&[(64, 64)])), None, "une image sans nom");
        assert_eq!((seen(&[]), seen(&file(0x0e, 4096, 16))), (None, None), "ce n'est pas un dictionnaire");
        for cut in 0..two.len() - 16 {
            assert_eq!(seen(&two[..cut]), None, "coupé à {cut}");
        }
        for at in 0..two.len() {
            let mut wrong = two.clone();
            wrong[at] = 0xff;
            seen(&wrong);
        }
    }

    #[test]
    fn a_file_of_the_game_is_recognized_by_its_head() {
        let model = file(0xb1, 4096, 160);
        let seen = |path: &str, head: &[u8], size: usize| check(path, head, size as u64);
        assert_eq!(seen("stream/coffre.zdr", &model[..HEAD], model.len()), Ok(()));
        assert_eq!(seen("stream/a/b/Coffre_01a.ZDR", &model, model.len()), Ok(()));
        assert_eq!(seen("stream/coffre.zdr", &model, model.len() - 16), Err(Problem::Size), "coupé en route");
        assert_eq!(seen("stream/coffre.zdr", b"RSC8", 4), Err(Problem::Size));
        assert_eq!(seen("stream/coffre.ydr", b"RSC7\x02\0\0\0\0\0\0\0\0\0\0\0", 400), Err(Problem::OlderGame));
        assert_eq!(seen("stream/lisez-moi.txt", b"Bonjour, ceci est", 400), Err(Problem::Foreign));
        assert_eq!(seen("stream/vide.zdr", b"", 0), Err(Problem::Foreign));
        for name in ["stream/sans-extension", "stream/.zdr", "stream/mon coffre.zdr", "stream/été.zdr", "stream/a.b.zdr"] {
            assert_eq!(seen(name, &model, model.len()), Err(Problem::Name), "{name}");
        }
        assert_eq!(seen(&format!("stream/{}.zdr", "a".repeat(100)), &model, model.len()), Err(Problem::Name));
        let mut other = model.clone();
        other[8] ^= 1;
        assert_eq!(seen("stream/coffre.zdr", &other, model.len()), Err(Problem::Size), "ses tailles disent une autre version");
    }

    #[test]
    fn a_skeleton_says_how_many_bones_it_has() {
        let mut model = file(0xb1, 4096, 160);
        let mut put = |at: usize, value: u64| model[HEAD + at..HEAD + at + 8].copy_from_slice(&value.to_le_bytes());
        // Son squelette en 0x100, dix-sept os, leur liste en 0x410 ; devant elle, le nombre puis zéro.
        put(0x18, 0x5000_0100);
        put(0x128, 0x5000_0410);
        put(0x168, 0x0003_0011_ffff_ffff);
        put(0x400, 17);
        put(0x408, 0);
        assert_eq!(inspect("stream/bras.zdr", &model), Ok(()));
        for (at, value) in [(0x400, 16), (0x408, 1), (0x128, 0), (0x128, 0x5000_0008), (0x128, 0x5fff_0000), (0x18, 0x5fff_fff0)] {
            let mut wrong = model.clone();
            wrong[HEAD + at..HEAD + at + 8].copy_from_slice(&u64::to_le_bytes(value));
            assert_eq!(inspect("stream/bras.zdr", &wrong), Err(Problem::Skeleton), "{at:#x} {value:#x}");
            assert_eq!(inspect("stream/bras.zcd", &wrong), Ok(()), "pas un modèle");
        }
        // Un objet sans squelette, ou un fichier vide : rien à dire.
        model[HEAD + 0x18..HEAD + 0x20].fill(0);
        assert_eq!((inspect("stream/coffre.zdr", &model), inspect("stream/coffre.zdr", b"")), (Ok(()), Ok(())));
    }

    #[test]
    fn every_address_of_a_model_leads_somewhere() {
        let whole = models();
        let with = |at: usize, value: u64| {
            let mut f = whole.clone();
            f[HEAD + at..HEAD + at + 8].copy_from_slice(&value.to_le_bytes());
            inspect("stream/veste_hi.zdd", &f)
        };
        assert_eq!((inspect("stream/veste_hi.zdd", &whole), with(0x120 + 0xd0, 0x6000_0010)), (Ok(()), Ok(())), "vide, ou dans une de ses deux parties");
        // La tunique qui fermait le jeu : le bloc suivant commençait avant la fin du modèle.
        assert_eq!(with(0x40 + 0xd0, 0x0800_001d_0000_0401), Err(Problem::Model));
        for (at, value) in [(0x40 + 0x10, 0x5000_1000), (0x120 + 0xd8, 0x6000_00a0), (0x40 + 0xa8, 0x7000_0000), (0x30, 0), (0x30, 0x5000_0ff8), (0xe18, 0x5000_0f30), (0xe18, 0), (0x20, 3), (0x38, 0xffff)] {
            assert_eq!(with(at, value), Err(Problem::Model), "{at:#x} {value:#x}");
        }
        assert_eq!(with(0x600, 16), Err(Problem::Skeleton));
        for cut in (0..HEAD + 0x1000).step_by(7) {
            assert!(inspect("stream/veste_hi.zdd", &whole[..cut]).is_err(), "coupé à {cut}");
        }
        assert_eq!(inspect("stream/veste_hi.zcd", &whole[..40]), Ok(()), "pas un dictionnaire de modèles");
    }

    /// Un fichier de `size` octets dont le contenu finit à `end`, et qui demande au jeu d'en garder `pages`.
    #[test]
    fn a_file_keeps_all_its_content_and_no_more_than_it_has() {
        let file = |size: usize, end: usize, pages: u16| {
            let mut f = vec![0; HEAD + size];
            let mut put = |at: usize, bytes: &[u8]| f[HEAD + at..HEAD + at + bytes.len()].copy_from_slice(bytes);
            put(0x10, b"0DRP\x7a\0");
            put(0x38, &0x5000_0060u64.to_le_bytes());
            put(0x4c, &[2, pages].map(u16::to_le_bytes).concat());
            for (k, (at, size)) in [(0x100, 16), (0x200, end - 0x200)].into_iter().enumerate() {
                put(0x60 + 16 * k, &[&7u32.to_le_bytes()[..], &(size as u32).to_le_bytes(), &(0x5000_0000 + at as u64).to_le_bytes()].concat());
            }
            inspect("stream/salle.zmt", &f)
        };
        for (size, end, pages) in [(1872, 1000, 1), (4095, 1000, 1), (8191, 5000, 2)] {
            assert_eq!(file(size, end, pages), Err(Problem::Pages), "plus qu'il n'en a");
        }
        assert_eq!((file(6800, 6000, 1), file(9000, 8193, 2)), (Err(Problem::Pages), Err(Problem::Pages)), "sa fin partait");
        for (size, end, pages) in [(1872, 1000, 0), (4096, 4096, 1), (6800, 6000, 0), (9000, 8192, 2), (20_080, 600, 3)] {
            assert_eq!(file(size, end, pages), Ok(()));
        }
    }

    #[test]
    fn walls_without_a_size_stay_at_the_server() {
        let mut f = vec![0; HEAD + 0x40];
        assert_eq!(inspect("stream/salle.zbn", &f), Err(Problem::Walls));
        f[HEAD + 0x20..HEAD + 0x2c].copy_from_slice(&[1.0f32; 3].map(f32::to_le_bytes).concat());
        assert_eq!(inspect("stream/salle.zbn", &f), Ok(()));
    }

    #[test]
    fn the_game_knows_a_file_by_its_last_name() {
        assert_eq!((name_of("stream/objets/Coffre.zdr").as_str(), name_of("coffre.zdr").as_str()), ("coffre.zdr", "coffre.zdr"));
    }
}
