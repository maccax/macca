//! Le dossier `stream/` d'une ressource : des fichiers du jeu faits par son auteur (modèles, textures, gestes, cartes). Aucun script ne les lit : le jeu les connaît
//! par leur nom, et vient chercher leurs octets quand il en a besoin.

use std::path::PathBuf;

pub const FOLDER: &str = "stream/";
/// Leurs clés, du serveur au joueur qu'il vient d'accepter, juste avant son accueil : `macca-net` s'en sert et ne passe jamais cet événement au jeu.
pub const KEYS_EVENT: &str = "macca:streamKeys";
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
}

impl Problem {
    pub fn text(self) -> &'static str {
        match self {
            Problem::Name => "content_stream_name",
            Problem::OlderGame => "content_stream_older",
            Problem::Foreign => "content_stream_foreign",
            Problem::Size => "content_stream_size",
        }
    }
}

/// Le nom sous lequel le jeu le connaît : le dernier morceau du chemin, en minuscules.
pub fn name_of(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase()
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
    fn the_game_knows_a_file_by_its_last_name() {
        assert_eq!((name_of("stream/objets/Coffre.zdr").as_str(), name_of("coffre.zdr").as_str()), ("coffre.zdr", "coffre.zdr"));
    }
}
