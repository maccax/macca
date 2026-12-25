//! `data\secrets.cfg`, les secrets du serveur, lus par le programme seul et jamais en convar (`GetConvar` les rendrait
//! lisibles à tout script) : le serveur refuse de démarrer si un secret porte le nom d'une convar, et le journal masque
//! leurs valeurs. La forme d'un cfg : `set name "value"`, commentaires `#` et `//`.

use std::collections::BTreeMap;
use std::path::Path;

use crate::texts;

pub const FILE: &str = "secrets.cfg";

/// Un dossier de serveur finit souvent dans un dépôt git, parfois public : ce qui est secret n'y part pas.
const IGNORED: &str = "/keys/\n/RECOVERY-KEY*.txt\n/secrets.cfg\n/console.key\n";

/// Écrit `data\.gitignore` s'il n'y en a pas ; celui de l'exploitant reste tel quel. Vrai s'il vient d'être écrit.
pub fn keep_out_of_git(folder: &Path) -> bool {
    let path = folder.join(".gitignore");
    !path.exists() && std::fs::write(path, format!("# {}\n{IGNORED}", texts::t("gitignore_why"))).is_ok()
}

#[derive(Default)]
pub struct Secrets {
    values: BTreeMap<String, String>,
}

impl Secrets {
    /// Lit le fichier ; le crée vide (avec son mode d'emploi) s'il n'existe pas.
    pub fn read(folder: &Path) -> Result<(Secrets, bool), String> {
        let path = folder.join(FILE);
        if !path.exists() {
            std::fs::write(&path, texts::t("secrets_file")).map_err(|e| format!("{} : {e}", path.display()))?;
            return Ok((Secrets::default(), true));
        }
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{} : {e}", path.display()))?;
        Ok((Secrets::interpreter(&text), false))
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
            let value = value.strip_prefix('"').and_then(|v| v.strip_suffix('"')).unwrap_or(value);
            if !name.is_empty() && !value.is_empty() {
                values.insert(name.to_owned(), value.to_owned());
            }
        }
        Secrets { values }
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
    }

    #[test]
    fn secrets_stay_out_of_git() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join(".gitignore");
        assert!(keep_out_of_git(d.path()));
        let written = std::fs::read_to_string(&path).unwrap();
        assert!(["/keys/", "/RECOVERY-KEY*.txt", "/secrets.cfg", "/console.key"].iter().all(|n| written.lines().any(|l| l == *n)));
        std::fs::write(&path, "logs\n").unwrap();
        assert!(!keep_out_of_git(d.path()));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "logs\n", "celui de l'exploitant");
    }
}
