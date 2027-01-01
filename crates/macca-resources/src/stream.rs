//! Le dossier `stream/` d'une ressource : des fichiers du jeu faits par son auteur (modèles, textures, gestes, cartes). Aucun script ne les lit : le jeu les connaît
//! par leur nom, et vient chercher leurs octets quand il en a besoin.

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
