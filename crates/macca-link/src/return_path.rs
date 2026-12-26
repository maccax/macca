//! Ce que le jeu laisse à son lanceur quand une partie multijoueur finit sans que le joueur l'ait voulu : le jeu ne
//! retire jamais à chaud les contenus du serveur, il se ferme, et le lanceur reconnecte ou dit la raison
//! ([`sequence_of`]). Le lanceur ne croit ce fichier que pour son jeu et son serveur : jamais l'adresse ni la clé lues.

use std::path::Path;

use crate::Kind;

/// Le format du fichier (contrat launch v2, en anglais) : le lanceur refuse les autres.
pub const FORMAT: u32 = 2;

/// Une raison, au plus (en caractères) : le lanceur n'en montre pas plus.
pub const MAX_REASON: usize = 1000;

/// Ce que le lanceur fait d'une partie coupée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sequence {
    /// Attendre que le serveur réponde, puis relancer le jeu sur lui.
    Reconnect,
    /// Afficher la raison de l'expulsion, sans reconnexion.
    Kick,
    /// Afficher la raison, sans reconnexion.
    Error,
    /// Le joueur a quitté le serveur (F8 `disconnect`) : le lanceur revient sur la page du serveur.
    Left,
}

impl Sequence {
    /// Son nom dans le fichier.
    pub fn name(self) -> &'static str {
        match self {
            Sequence::Reconnect => "reconnect",
            Sequence::Kick => "kicked",
            Sequence::Error => "error",
            Sequence::Left => "left",
        }
    }
}

/// Le début d'un refus pour cause de build du jeu (`macca_resources::game_version::REFUSAL`, le même texte) : le lanceur relance le bon build.
pub const BUILD_REFUSAL: &str = "game version mismatch";

/// Ce refus-là : le serveur joue sur un autre build du jeu.
pub fn is_build_refusal(kind: Kind, reason: &str) -> bool {
    kind == Kind::Version && reason.starts_with(BUILD_REFUSAL)
}

/// Un refus entre deux programmes qui ne partagent aucun protocole : le serveur est-il en avance sur nous ? Sa raison porte quatre nombres, dans des mots qui ne changent pas
/// (`macca-network/src/agreement.rs`) : son protocole et sa trame, puis les nôtres. Illisible, c'est un vieux serveur : les suivants gardent tous ces mots.
pub fn server_is_ahead(reason: &str) -> bool {
    let pair = |after: &str| {
        let mut n = reason.split_once(after)?.1.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse::<u32>().ok());
        Some((n.next()?, n.next()))
    };
    let (Some(server), Some(ours)) = (pair("the server speaks protocol "), pair("the player protocol ")) else { return false };
    server > ours
}

/// Refusé, le jeu se ferme : c'est le lanceur qui parle au joueur, sa raison est dans `file`, et il propose la suite. Sans ce fichier (aucun lanceur, un disque plein), le jeu la dit lui-même et reste ouvert : fermé,
/// il passerait pour planté. Un retour d'avant, que rien n'a pu remplacer, n'est pas le sien : le lanceur ne le croirait pas non plus.
pub fn launcher_knows(file: Option<&Path>) -> bool {
    let ours = format!("\"pid\": {},", std::process::id());
    file.and_then(|f| std::fs::read_to_string(f).ok()).is_some_and(|text| text.contains(&ours))
}

/// La suite d'une coupure de ce genre.
pub fn sequence_of(kind: Kind) -> Sequence {
    match kind {
        Kind::Stop | Kind::Lost | Kind::Link => Sequence::Reconnect,
        Kind::Kicked | Kind::Refused => Sequence::Kick,
        Kind::Other | Kind::ContentKey | Kind::Version | Kind::Unreachable | Kind::Full | Kind::Content | Kind::Address => {
            Sequence::Error
        }
    }
}

/// Le nom d'un genre dans le fichier.
pub fn name_kind(kind: Kind) -> &'static str {
    match kind {
        Kind::Other => "other",
        Kind::ContentKey => "key",
        Kind::Version => "version",
        Kind::Unreachable => "unreachable",
        Kind::Full => "full",
        Kind::Kicked => "kicked",
        Kind::Content => "content",
        Kind::Stop => "stop",
        Kind::Lost => "lost",
        Kind::Address => "address",
        Kind::Link => "link",
        Kind::Refused => "refused",
    }
}

/// Ce que le jeu laisse au lanceur.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Return {
    /// Le numéro du processus du jeu : le lanceur le compare à celui qu'il a lancé.
    pub pid: u32,
    pub sequence: Sequence,
    /// Le nom du genre dans le fichier ([`name_kind`], `left` ou `start`).
    pub kind: &'static str,
    /// La raison donnée (celle du serveur, en anglais, comme les autres messages de la couche).
    pub reason: String,
    /// Le serveur de la partie : `hôte:port` et sa clé publique (64 chiffres hexadécimaux), tels que le jeu les a reçus.
    pub address: String,
    pub key: String,
    /// Un refus de version : le serveur est-il en avance sur nous ([`server_is_ahead`]) ? `None` : autre chose.
    pub newer: Option<bool>,
}

impl Return {
    /// Le retour d'une coupure de ce genre, pour ce serveur.
    pub fn new(kind: Kind, reason: &str, address: &str, key: &str) -> Return {
        // Un autre build : le lanceur relance celui du serveur (`kind` « build »). Un lanceur d'avant attend le serveur, puis lance aussi son build.
        let build = is_build_refusal(kind, reason);
        Return {
            pid: std::process::id(),
            sequence: if build { Sequence::Reconnect } else { sequence_of(kind) },
            kind: if build { "build" } else { name_kind(kind) },
            reason: reason.chars().take(MAX_REASON).collect(),
            address: address.to_owned(),
            key: key.to_owned(),
            newer: (kind == Kind::Version && !build).then(|| server_is_ahead(reason)),
        }
    }

    /// Le joueur quitte le serveur de lui-même.
    pub fn left(address: &str, key: &str) -> Return {
        Return::from_game(Sequence::Left, "left", "", address, key)
    }

    /// Le jeu n'a pas su lire sa partie de départ : il se relance.
    pub fn start(address: &str, key: &str) -> Return {
        Return::from_game(Sequence::Reconnect, "start", "the game could not read its starting save", address, key)
    }

    fn from_game(sequence: Sequence, kind: &'static str, reason: &str, address: &str, key: &str) -> Return {
        Return { pid: std::process::id(), sequence, kind, reason: reason.to_owned(), address: address.to_owned(), key: key.to_owned(), newer: None }
    }

    /// Son texte, en JSON (écrit sans bibliothèque : des nombres et des textes échappés).
    pub fn text(&self) -> String {
        format!(
            "{{\n  \"format\": {FORMAT},\n  \"pid\": {},\n  \"next\": \"{}\",\n  \"kind\": \"{}\",\n  \"reason\": {},\n  \
             \"server\": {},\n  \"key\": {}{}\n}}\n",
            self.pid,
            self.sequence.name(),
            self.kind,
            string(&self.reason),
            string(&self.address),
            string(&self.key),
            self.newer.map(|n| format!(",\n  \"newer\": {n}")).unwrap_or_default()
        )
    }
}

/// Un texte en chaîne JSON, entre guillemets et échappé.
pub fn string(t: &str) -> String {
    let mut s = String::with_capacity(t.len() + 2);
    s.push('"');
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if c.is_control() => s.push_str(&format!("\\u{:04x}", c as u32)),
            c => s.push(c),
        }
    }
    s.push('"');
    s
}

/// Écrit le retour dans `path`, d'abord à côté puis renommé : le lanceur ne lit jamais un fichier à moitié écrit.
pub fn write(path: &Path, r: &Return) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    let temporary = path.with_file_name(name);
    std::fs::write(&temporary, r.text())?;
    std::fs::rename(&temporary, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&temporary);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_at_its_sequence() {
        assert_eq!(sequence_of(Kind::Stop), Sequence::Reconnect);
        assert_eq!(sequence_of(Kind::Lost), Sequence::Reconnect);
        assert_eq!(sequence_of(Kind::Link), Sequence::Reconnect);
        assert_eq!(sequence_of(Kind::Kicked), Sequence::Kick);
        // Un lanceur d'avant y lit une expulsion : le même chemin, un autre titre.
        assert_eq!((sequence_of(Kind::Refused), name_kind(Kind::Refused)), (Sequence::Kick, "refused"));
        assert!((0..=11).all(|n| Kind::from(n) as u8 == n));
        for g in [Kind::Other, Kind::ContentKey, Kind::Version, Kind::Unreachable, Kind::Full, Kind::Content, Kind::Address] {
            assert_eq!(sequence_of(g), Sequence::Error, "{g:?}");
        }
    }

    /// Le texte que lit le lanceur, le même que dans les essais de `launcher\src\reconnect.rs`.
    #[test]
    fn return_text() {
        let key = "ab".repeat(32);
        let mut r = Return::new(Kind::Kicked, "tricheur \"vu\"\n\\ é\u{1}", "127.0.0.1:30121", &key);
        r.pid = 1234;
        assert_eq!(
            r.text(),
            format!(
                "{{\n  \"format\": 2,\n  \"pid\": 1234,\n  \"next\": \"kicked\",\n  \"kind\": \"kicked\",\n  \
                 \"reason\": \"tricheur \\\"vu\\\"\\n\\\\ é\\u0001\",\n  \"server\": \"127.0.0.1:30121\",\n  \"key\": \
                 \"{key}\"\n}}\n"
            )
        );
        let long = Return::new(Kind::Stop, &"x".repeat(5000), "h:1", &key);
        assert_eq!(long.reason.len(), MAX_REASON);
        assert_eq!(long.pid, std::process::id());
    }

    #[test]
    fn another_build_asks_the_launcher_to_start_it() {
        let r = Return::new(Kind::Version, &format!("{BUILD_REFUSAL}: this server plays on pc-1.1, this game is dev"), "h:1", &"ab".repeat(32));
        assert_eq!((r.sequence, r.kind), (Sequence::Reconnect, "build"));
        let protocol = Return::new(Kind::Version, "the server speaks protocol 9, the player protocol 8", "h:1", &"ab".repeat(32));
        assert_eq!((protocol.sequence, protocol.kind), (Sequence::Error, "version"));
        assert_eq!((r.newer, protocol.newer), (None, Some(true)));
        assert!(protocol.text().ends_with("\",\n  \"newer\": true\n}\n") && !r.text().contains("newer"));
    }

    #[test]
    fn a_refusal_tells_who_is_ahead() {
        let refusal = |server: (u32, u32), ours: (u32, u32)| {
            format!("version mismatch: the server speaks protocol {} with frames v{}, the player protocol {} with frames v{}", server.0, server.1, ours.0, ours.1)
        };
        for (server, ours, ahead) in [((5, 1), (4, 1), true), ((4, 9), (5, 1), false), ((5, 2), (5, 1), true), ((5, 1), (5, 2), false)] {
            assert_eq!(server_is_ahead(&refusal(server, ours)), ahead, "{server:?} {ours:?}");
        }
        // Un vieux serveur ne parle pas des trames, ou dit autre chose.
        for said in ["version mismatch: the server speaks protocol 2 with frames v1, the player protocol 3", "server full", ""] {
            assert!(!server_is_ahead(said), "{said}");
        }
    }

    #[test]
    fn file_written_at_side_then_renamed() {
        let d = std::env::temp_dir().join(format!("macca-link-retour-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let path = d.join("lanceur").join("retour-du-jeu.json");
        let r = Return::new(Kind::Stop, "the server is shutting down", "127.0.0.1:30121", &"cd".repeat(32));
        write(&path, &r).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), r.text());
        assert!(!d.join("lanceur").join("retour-du-jeu.json.tmp").exists());
        // Un second retour remplace le premier.
        let r2 = Return::new(Kind::Kicked, "dehors", "127.0.0.1:30121", &"cd".repeat(32));
        write(&path, &r2).unwrap();
        assert!(std::fs::read_to_string(&path).unwrap().contains("\"next\": \"kicked\""));
        let left = Return::left("127.0.0.1:30121", &"cd".repeat(32));
        write(&path, &left).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"next\": \"left\"") && text.contains("\"kind\": \"left\"") && text.contains("\"reason\": \"\""));
        // Le jeu ne se ferme sur un refus que si le lanceur lira le sien : pas celui d'une partie d'avant, resté là.
        assert!(launcher_knows(Some(&path)) && !launcher_knows(None) && !launcher_knows(Some(&d.join("absent"))));
        std::fs::write(&path, Return { pid: std::process::id() + 1, reason: format!("\"pid\": {},", std::process::id()), ..left }.text()).unwrap();
        assert!(!launcher_knows(Some(&path)));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
