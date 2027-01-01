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
}

impl Problem {
    pub fn text(self) -> &'static str {
        match self {
            Problem::Name => "content_stream_name",
            Problem::OlderGame => "content_stream_older",
            Problem::Foreign => "content_stream_foreign",
            Problem::Size => "content_stream_size",
            Problem::Skeleton => "content_stream_skeleton",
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

/// Le contenu d'un fichier déjà reconnu, chez le serveur. Un modèle à squelette porte son nombre d'os juste devant leur liste : le jeu le relit en rendant le modèle,
/// longtemps après l'avoir chargé, et s'arrête s'il est faux (vrai des 539 squelettes du jeu relus).
pub fn inspect(path: &str, file: &[u8]) -> Result<(), Problem> {
    if !name_of(path).ends_with(".zdr") {
        return Ok(());
    }
    let body = file.get(HEAD..).unwrap_or_default();
    let word = |at: usize| Some(u64::from_le_bytes(*body.get(at..)?.first_chunk()?));
    // Une adresse de sa première partie : 0x5000_0000, puis la place.
    let place = |at: usize| word(at).filter(|a| a >> 28 == 5).map(|a| (a & 0x0fff_ffff) as usize);
    let Some(skeleton) = place(0x18) else { return Ok(()) };
    let bones = word(skeleton + 0x68).map(|w| (w >> 32) & 0xffff);
    let labelled = place(skeleton + 0x28).and_then(|list| list.checked_sub(16)).is_some_and(|label| word(label) == bones && word(label + 8) == Some(0));
    if bones.is_some() && labelled { Ok(()) } else { Err(Problem::Skeleton) }
}

/// Ce que pèse un fichier dans la mémoire d'un joueur, au-delà de sa taille : rien pour ce qui n'est ni une forme de véhicule, ni une image.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Load {
    /// Les triangles d'un véhicule, du niveau de détail le plus proche au plus lointain. Zéro : ce fichier ne porte pas ce niveau.
    pub triangles: [u32; 4],
    /// Le plus grand côté de ses images, en points, et le poids de la plus lourde, en octets.
    pub side: u32,
    pub image: u64,
}

/// Le plus lourd des 327 véhicules du jeu, niveau par niveau (bus2_frag, rhino, flatdeck, dump), et la plus grande de leurs images (2 048 points en BC7, ses réductions comprises).
/// Relevé le 26/12/2026 sur leurs 981 fichiers.
pub const HEAVIEST: Load = Load { triangles: [277_474, 171_619, 66_993, 8_884], side: 2_048, image: 5_592_432 };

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

fn parts(kind: &str, file: &mut (impl Read + Seek)) -> Option<Load> {
    let mut head = [0; HEAD];
    file.seek(SeekFrom::Start(0)).ok()?;
    file.read_exact(&mut head).ok()?;
    let size = u32::from_le_bytes(*head[8..].first_chunk()?) & 0x7fff_fff0;
    let mut system = Vec::new();
    file.take(u64::from(size)).read_to_end(&mut system).ok()?;
    let word = |at: usize| Some(u64::from_le_bytes(*system.get(at..)?.first_chunk()?));
    let half = |at: usize| Some(usize::from(u16::from_le_bytes(*system.get(at..)?.first_chunk()?)));
    let place = |at: usize| word(at).filter(|a| a >> 28 == 5).map(|a| (a & 0x0fff_ffff) as usize);
    let mut out = Load::default();
    let pictures = if kind == "ztd" {
        Some(0)
    } else {
        let drawing = if kind == "zft" { place(0x18)? } else { 0 };
        if kind == "zft" {
            // Un véhicule tient en trois fichiers : le proche a un niveau, le moyen deux, le lointain un.
            let first = if name_end(&system, drawing).ends_with("_hi") { 0 } else if name_end(&system, drawing).ends_with("_mid") { 1 } else { 3 };
            for level in 0..4 - first {
                let Some(list) = place(drawing + 0x50 + 8 * level) else { continue };
                let (models, n) = (place(list)?, half(list + 8)?.min(MOST));
                for model in 0..n {
                    let model = place(models + 8 * model)?;
                    let shapes = place(model + 8)?;
                    for k in 0..half(model + 0x10)?.min(MOST) {
                        let index = place(place(place(shapes + 8 * k)? + 0x40)?)?;
                        let at = word(index + 0x18).filter(|a| a >> 28 == 6)? & 0x0fff_ffff;
                        let mut count = [0; 4];
                        file.seek(SeekFrom::Start(HEAD as u64 + u64::from(size) + at + 4)).ok()?;
                        file.read_exact(&mut count).ok()?;
                        out.triangles[first + level] = out.triangles[first + level].saturating_add(u32::from_le_bytes(count));
                    }
                }
            }
        }
        place(drawing + 0x10).and_then(|group| place(group + 8))
    };
    if let Some(all) = pictures
        && let Some(list) = place(all + 0x30)
    {
        for k in 0..half(all + 0x38)?.min(MOST) {
            let one = place(list + 8 * k)?;
            let bytes = (word(one + 8)? & 0xffff_ffff) * half(one + 0xc)? as u64;
            out.side = out.side.max(half(one + 0x38)?.max(half(one + 0x3a)?) as u32);
            out.image = out.image.max(bytes);
        }
    }
    Some(out)
}

/// Le nom que le fichier se donne, sans ce qui suit le point : c'est lui, pas celui du disque, qui dit sa distance.
fn name_end(system: &[u8], drawing: usize) -> &str {
    let at = system.get(drawing + 0xa8..).and_then(|b| b.first_chunk()).map(|b| u64::from_le_bytes(*b)).filter(|a| a >> 28 == 5).map(|a| (a & 0x0fff_ffff) as usize);
    let bytes = at.and_then(|at| system.get(at..)).unwrap_or_default();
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
    fn the_game_knows_a_file_by_its_last_name() {
        assert_eq!((name_of("stream/objets/Coffre.zdr").as_str(), name_of("coffre.zdr").as_str()), ("coffre.zdr", "coffre.zdr"));
    }
}
