//! La langue du joueur, celle de son lanceur : un code court (`fr`, `zh-Hans`). Son jeu la dit dans son message d'arrivée, parmi ses
//! identifiants, comme la version du jeu ; le serveur la garde à part, pour `GetPlayerLanguage`.

/// Celle d'un joueur qui ne dit rien.
pub const DEFAULT: &str = "en";
/// La longueur d'un code, au plus.
pub const MAX: usize = 16;
const PREFIX: &str = "language:";

/// Deux ou trois lettres minuscules, puis au plus deux morceaux : `pt-BR`, `zh-Hant-TW`.
pub fn valid(code: &str) -> bool {
    let mut parts = code.split('-');
    let first = parts.next().unwrap_or_default();
    code.len() <= MAX
        && matches!(first.len(), 2 | 3)
        && first.bytes().all(|b| b.is_ascii_lowercase())
        && parts.clone().count() <= 2
        && parts.all(|p| (2..=8).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// Ce que le joueur ajoute à son message d'arrivée.
pub fn declaration(code: &str) -> String {
    format!("{PREFIX}{code}")
}

/// Sa déclaration, à passer de la connexion à la couche : la première, si elle se lit.
pub fn declared(identifiers: &[String]) -> Option<String> {
    identifiers.iter().find_map(|i| i.strip_prefix(PREFIX)).filter(|c| valid(c)).map(declaration)
}

/// Sa langue, retirée de ses identifiants : elle n'en est pas un.
pub fn take(identifiers: &mut Vec<String>) -> String {
    let said = declared(identifiers);
    identifiers.retain(|i| !i.starts_with(PREFIX));
    said.map_or_else(|| DEFAULT.to_owned(), |d| d[PREFIX.len()..].to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_language_is_a_short_code() {
        for good in ["fr", "en", "nb", "fil", "zh-Hans", "pt-BR", "zh-Hant-TW"] {
            assert!(valid(good), "{good}");
        }
        for bad in ["", "f", "FR", "french", "fr-", "-fr", "fr_FR", "fr-F", "fr\n", "fr-FR-x1-y2", "zh-Hant-abcdefghi", "é", "fr-<b>"] {
            assert!(!valid(bad), "{bad:?}");
        }
    }

    #[test]
    fn it_leaves_the_identifiers() {
        let mut said = vec!["ip:1".to_owned(), declaration("zh-Hans"), declaration("fr"), "macca:x".to_owned()];
        assert_eq!(take(&mut said), "zh-Hans");
        assert_eq!(said, ["ip:1", "macca:x"]);
        assert_eq!(take(&mut said), DEFAULT, "il ne dit rien");
        let mut wrong = vec![declaration("Français, et la suite")];
        assert_eq!(take(&mut wrong), DEFAULT);
        assert!(wrong.is_empty(), "illisible : pas gardé non plus parmi les identifiants");
        assert_eq!(declared(&[declaration("../..")]), None);
    }
}
