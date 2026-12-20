//! La version du jeu : un nom court (`dev`). Le serveur choisit la sienne (`server_gameVersion`), et le lanceur démarre celle-là ; le
//! joueur dit la sienne dans son message d'arrivée, parmi ses identifiants, que le serveur ne garde jamais.

/// La première : la version de développement. Un joueur qui ne dit rien
/// (avant Macca 0.3.16) joue sur elle ; un serveur sans réglage aussi.
pub const FIRST: &str = "dev";
/// La longueur d'un nom, au plus.
pub const MAX: usize = 32;
const PREFIX: &str = "game:";

/// Des minuscules, des chiffres, des points et des tirets.
pub fn valid(name: &str) -> bool {
    (1..=MAX).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-'))
}

/// Ce que le joueur ajoute à son message d'arrivée.
pub fn declaration(version: &str) -> String {
    format!("{PREFIX}{version}")
}

/// Pourquoi ce joueur n'entre pas sur un serveur qui joue sur `server`, d'après ce qu'il déclare ; `None` : la même version.
pub fn refusal(server: &str, declared: &[String]) -> Option<String> {
    let player = declared.iter().find_map(|d| d.strip_prefix(PREFIX)).unwrap_or(FIRST);
    // Un texte venu du joueur : lisible, ou tu.
    let shown = if valid(player) { player } else { "unknown" };
    (player != server).then(|| format!("{REFUSAL}: this server plays on {server}, this game is {shown}"))
}

/// Le début de ce refus, que le jeu reconnaît.
pub const REFUSAL: &str = "game version mismatch";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_enters_on_the_version_of_the_server_only() {
        let says = |v: &str| vec!["license:solo".to_owned(), declaration(v)];
        assert_eq!(refusal(FIRST, &says(FIRST)), None);
        assert_eq!(refusal("pc-1.1", &says("pc-1.1")), None);
        let r = refusal("pc-1.1", &says(FIRST)).unwrap();
        assert!(r.starts_with(REFUSAL) && r.contains("pc-1.1") && r.contains(FIRST), "{r}");
        // Un joueur d'avant ne dit rien : la première version.
        assert_eq!(refusal(FIRST, &[]), None);
        assert!(refusal("pc-1.1", &["ip:1".to_owned()]).is_some());
        // Un nom illisible n'entre pas, et ne se répète pas.
        assert!(refusal(FIRST, &says("Jeu\n[faux]")).unwrap().ends_with("unknown"));
        assert!(valid(FIRST) && !valid("") && !valid("Jeu 1") && !valid(&"a".repeat(MAX + 1)));
    }
}
