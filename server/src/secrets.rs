//! `data\secrets.cfg`, les secrets du serveur, lus par le programme seul et jamais en convar (`GetConvar` les rendrait
//! lisibles à tout script) : le serveur refuse de démarrer si un secret porte le nom d'une convar, et le journal masque
//! leurs valeurs. La forme d'un cfg : `set name "value"`, commentaires `#` et `//`.

use std::collections::BTreeMap;
use std::path::Path;

use crate::texts;

pub const FILE: &str = "secrets.cfg";
/// Ceux que le programme connaît : écrits dans un autre cfg, ils n'ouvriraient rien, et tous les scripts les liraient.
pub const NAMES: [&str; 4] = ["console_password", "database_url", "metrics_key", "voice_key"];

/// Un dossier de serveur finit souvent dans un dépôt git, parfois public : ce qui est secret n'y part pas.
const IGNORED: &str = "/keys/\n/RECOVERY-KEY*.txt\n/secrets.cfg\n/console.key\n";
/// Ni ce qui est aux joueurs : leurs adresses, leurs noms, leurs heures. Et ce qui se refait tout seul.
const PLAYERS: &str = "/players.db*\n/bans.json*\n/logs/\n/kvp/\n/profiles/\n/cache/\n";

/// Écrit `data\.gitignore` s'il n'y en a pas, et complète celui d'une version d'avant ; celui de l'exploitant reste tel quel. Vrai s'il vient d'être écrit.
pub fn keep_out_of_git(folder: &Path) -> bool {
    let path = folder.join(".gitignore");
    let ours = |text: &str| text.starts_with("# ") && text.split_once('\n').is_some_and(|(_, rest)| rest.replace('\r', "") == IGNORED);
    let replace = std::fs::read_to_string(&path).map_or_else(|_| !path.exists(), |text| ours(&text));
    // D'un coup : coupé en route, il ne protégerait plus rien, et ne serait plus reconnu pour le nôtre.
    replace && macca_resources::whole::write(&path, format!("# {}\n{IGNORED}{PLAYERS}", texts::t("gitignore_why")).as_bytes()).is_ok()
}

/// Lisible par le seul compte du serveur : sous Linux, un fichier neuf l'est sinon par tous ceux de la machine.
fn create(path: &Path, text: &str) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    std::io::Write::write_all(&mut options.open(path)?, text.as_bytes())
}

/// Écrit par une version d'avant, sous Linux, tous les comptes de la machine le lisaient. Rend ce qu'il faut en dire : le journal n'est pas encore ouvert.
fn close(_path: &Path) -> Option<String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if std::fs::metadata(_path).is_ok_and(|m| m.permissions().mode() & 0o077 != 0) {
            // Refusé, il est à un autre compte : l'exploitant est le seul à pouvoir le fermer.
            return Some(match std::fs::set_permissions(_path, std::fs::Permissions::from_mode(0o600)) {
                Ok(()) => texts::tf("secrets_closed", &[&FILE]),
                Err(e) => texts::tf("secrets_open", &[&FILE, &e]),
            });
        }
    }
    None
}

#[derive(Default)]
pub struct Secrets {
    values: BTreeMap<String, String>,
    /// Ce qu'il faut dire de son fichier, une fois le journal ouvert.
    pub note: Option<String>,
}

impl Secrets {
    /// Lit le fichier ; le crée vide (avec son mode d'emploi) s'il n'existe pas.
    pub fn read(folder: &Path) -> Result<(Secrets, bool), String> {
        let path = folder.join(FILE);
        if !path.exists() {
            create(&path, &texts::t("secrets_file")).map_err(|e| format!("{} : {e}", path.display()))?;
            return Ok((Secrets::default(), true));
        }
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{} : {e}", path.display()))?;
        Ok((Secrets { note: close(&path), ..Secrets::interpreter(&text) }, false))
    }

    /// Ce que dit le fichier en ce moment, sans jamais le créer ; rien s'il ne se lit pas.
    pub fn on_disk(folder: &Path) -> Secrets {
        std::fs::read_to_string(folder.join(FILE)).map(|text| Secrets::interpreter(&text)).unwrap_or_default()
    }

    pub fn interpreter(text: &str) -> Secrets {
        let mut values = BTreeMap::new();
        for line in text.trim_start_matches('\u{feff}').lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
                continue;
            }
            let Some(rest) = line.strip_prefix("set ").or_else(|| line.strip_prefix("set\t")) else { continue };
            let rest = rest.trim_start();
            let (name, value) = match rest.split_once(char::is_whitespace) {
                Some((n, v)) => (n, v.trim()),
                None => continue,
            };
            // Un commentaire peut suivre le guillemet qui ferme, comme dans les autres cfg.
            let comment = |after: &str| after.starts_with(char::is_whitespace) && (after.trim_start().starts_with('#') || after.trim_start().starts_with("//"));
            let quoted = value.strip_prefix('"').and_then(|v| v.split_once('"')).filter(|(_, after)| comment(after));
            let value = quoted.map_or_else(|| value.strip_prefix('"').and_then(|v| v.strip_suffix('"')).unwrap_or(value), |(v, _)| v);
            // La dernière ligne compte, même vide : `set console_password ""` retire celui qui est écrit plus haut.
            match (name, value) {
                ("", _) => {}
                (_, "") => drop(values.remove(name)),
                _ => drop(values.insert(name.to_owned(), value.to_owned())),
            }
        }
        Secrets { values, note: None }
    }

    pub fn count(&self) -> usize {
        self.values.len()
    }

    pub fn contains(&self, name: &str) -> bool {
        self.values.keys().any(|n| n.eq_ignore_ascii_case(name))
    }

    /// La valeur d'un secret, pour le programme (`database_url`).
    pub fn value(&self, name: &str) -> Option<&str> {
        self.values.get(name).map(String::as_str)
    }

    /// Les valeurs à masquer dans le journal : celles d'au moins 4 caractères (plus court, le masque abîmerait des
    /// mots ordinaires sans rien protéger).
    pub fn to_hide(&self) -> Vec<String> {
        // Le mot de passe d'une adresse (`mysql://compte:mot de passe@hôte`) se masque aussi seul, comme il est écrit et comme il se lit.
        let inside = self.values.values().filter_map(|v| {
            let (account, _) = v.split_once("://")?.1.rsplit_once('@')?;
            let written = account.split_once(':')?.1;
            Some([written.to_owned(), macca_database::Address::parse(v).ok().and_then(|a| a.password().map(str::to_owned)).unwrap_or_default()])
        });
        let mut v: Vec<String> = self.values.values().cloned().chain(inside.flatten()).filter(|v| v.chars().count() >= 4).collect();
        // Les plus longues d'abord : une valeur qui en contient une autre est masquée entière.
        v.sort_by_key(|s| std::cmp::Reverse(s.len()));
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cfg_shape() {
        let s = Secrets::interpreter(
            "# commentaire\nset db_password \"un mot de passe\"\nset\tdb_user macca\n// autre\nset vide\nensure x\n",
        );
        assert_eq!(s.count(), 2);
        assert_eq!(s.value("db_password"), Some("un mot de passe"));
        assert_eq!(s.value("db_user"), Some("macca"));
        assert!(s.contains("DB_PASSWORD"));
        assert_eq!(s.to_hide(), ["un mot de passe", "macca"]);
        let s = Secrets::interpreter("set a \"abc12345\" # l'équipe\nset b \"abc\" // la même\nset c \"x\"y\"\nset d a#b\n");
        assert_eq!(["a", "b", "c", "d"].map(|n| s.value(n)), [Some("abc12345"), Some("abc"), Some("x\"y"), Some("a#b")]);
        // Deux fois le même : la dernière ligne compte, et vide elle le retire.
        let s = Secrets::interpreter("set a \"un\"\nset b \"un\"\nset c \"un\"\nset a \"deux\"\nset b \"\"\nset c \"\" # plus de mot de passe\n");
        assert_eq!((s.value("a"), s.value("b"), s.value("c"), s.count()), (Some("deux"), None, None, 1));
    }

    #[test]
    fn secrets_stay_out_of_git() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join(".gitignore");
        assert!(keep_out_of_git(d.path()));
        let written = std::fs::read_to_string(&path).unwrap();
        assert!(["/keys/", "/RECOVERY-KEY*.txt", "/secrets.cfg", "/console.key", "/players.db*", "/bans.json*", "/logs/"].iter().all(|n| written.lines().any(|l| l == *n)));
        assert!(!keep_out_of_git(d.path()), "déjà fait");
        std::fs::write(&path, format!("# d'une version d'avant\r\n{}", IGNORED.replace('\n', "\r\n"))).unwrap();
        assert!(keep_out_of_git(d.path()) && std::fs::read_to_string(&path).unwrap() == written, "il se complète");
        std::fs::write(&path, "logs\n").unwrap();
        assert!(!keep_out_of_git(d.path()));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "logs\n", "celui de l'exploitant");
    }
}
