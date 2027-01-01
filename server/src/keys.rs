//! Les clés du serveur dans le temps : sa clé de secours, et les actes par lesquels elle nomme sa clé (`docs/contracts/net-protocol.md`). La sonde les
//! montre, et un lanceur reconnaît le serveur après un vol. `--replace-key` fait la nouvelle clé sur le PC de l'exploitant, pas sur la machine du
//! serveur : le voleur y est peut-être encore, et la clé de secours ne doit jamais y passer.

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use macca_content::{NotAKey, RecoveryKey, ServerKey, server_key};
use macca_listing::{Trust, name_key};

use crate::texts;

/// Dans `data\keys` : les actes, du plus ancien au plus récent.
const SUCCESSION_FILE: &str = "succession.json";
/// Dans `data` : la clé de secours, pour l'exploitant.
const RECOVERY_FILE: &str = "RECOVERY-KEY.txt";
/// Les essais laissés à une clé de secours mal copiée.
const TRIES: usize = 5;

/// Les actes que ce serveur montre, faits au premier démarrage avec sa clé de secours. Rien ici ne l'empêche de démarrer ; ce que l'exploitant doit
/// faire se dit à la console. `local` : il n'écoute que ce PC, un essai.
pub fn succession(data: &Path, key: &ServerKey, local: bool) -> Vec<String> {
    let path = data.join("keys").join(SUCCESSION_FILE);
    // Une clé toute neuve à côté d'actes d'avant : un serveur copié, qu'on a voulu à part. Ils parlent de l'autre.
    let read = if key.created() && path.exists() { set_aside(&path).map(|_| Vec::new()) } else { read(&path) };
    match read {
        Err(e) => tracing::warn!("{}", texts::tf("succession_unread", &[&path.display(), &e])),
        Ok(list) if list.is_empty() => match create(data, &path, key) {
            Ok((list, text)) => {
                tracing::warn!("{}", texts::tf("recovery_created", &[&text.display()]));
                return list;
            }
            Err(e) => tracing::warn!("{}", texts::tf("recovery_failed", &[&e])),
        },
        Ok(list) if Trust::told_by(&list).is_some_and(|t| t.key == key.public()) => {
            let text = data.join(RECOVERY_FILE);
            if !local && text.exists() {
                tracing::warn!("{}", texts::tf("recovery_exposed", &[&text.display()]));
            }
            return list;
        }
        Ok(_) => tracing::warn!("{}", texts::tf("succession_other", &[&path.display()])),
    }
    Vec::new()
}

/// La clé de secours, écrite pour l'exploitant, et son premier acte ; rend aussi où elle est.
fn create(data: &Path, path: &Path, key: &ServerKey) -> Result<(Vec<String>, PathBuf), String> {
    let (recovery, text) = (RecoveryKey::generate()?, data.join(RECOVERY_FILE));
    if text.exists() {
        // Celle du serveur copié : elle n'est peut-être rangée nulle part ailleurs.
        set_aside(&text)?;
    }
    recovery.write(&text, &texts::t("recovery_file"))?;
    let list = name_key(&[], 1, &key.public(), (&recovery.public(), &|m| recovery.signer(m)), None);
    save(path, &list)?;
    Ok((list, text))
}

/// Le premier nom libre après celui-ci : `succession-1.json`.
pub fn set_aside(path: &Path) -> Result<PathBuf, String> {
    let part = |p: Option<&std::ffi::OsStr>| p.unwrap_or_default().to_string_lossy().into_owned();
    let (stem, extension) = (part(path.file_stem()), part(path.extension()));
    let free = (1..).map(|n| path.with_file_name(format!("{stem}-{n}.{extension}"))).find(|p| !p.exists()).unwrap_or_default();
    std::fs::rename(path, &free).map_err(|e| told(path, &e))?;
    Ok(free)
}

/// Les actes du fichier ; absent : aucun.
pub fn read(path: &Path) -> Result<Vec<String>, String> {
    match std::fs::read_to_string(path) {
        Ok(t) => serde_json::from_str(t.trim_start_matches('\u{feff}')).map_err(|e| e.to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e.to_string()),
    }
}

pub fn save(path: &Path, list: &[String]) -> Result<(), String> {
    let text = serde_json::to_string_pretty(list).map_err(|e| e.to_string())?;
    macca_resources::whole::write(path, text.as_bytes()).map_err(|e| told(path, &e))
}

fn told(path: &Path, e: &dyn std::fmt::Display) -> String {
    format!("{} : {e}", path.display())
}

/// Une nouvelle clé de serveur dans `folder`, nommée par `recovery` ; `renew` : une nouvelle clé de secours aussi, qui prend la main. Rend les fichiers à
/// copier sur le serveur, et celui à garder.
fn make(folder: &Path, recovery: &RecoveryKey, renew: bool) -> Result<(Vec<PathBuf>, Option<PathBuf>), String> {
    let (key_file, list_file, text_file) = (folder.join(macca_content::identity::FILE), folder.join(SUCCESSION_FILE), folder.join(RECOVERY_FILE));
    // Jamais par-dessus un autre : l'ancienne clé du serveur, ou la clé de secours qui sert en ce moment.
    for file in [Some(&key_file), renew.then_some(&text_file)].into_iter().flatten() {
        if file.exists() {
            return Err(texts::tf("replace_exists", &[&file.display()]));
        }
    }
    let before = read(&list_file).map_err(|e| told(&list_file, &e))?;
    // Les actes du serveur sont là : ils disent quelle clé de secours sert.
    if !before.is_empty() && Trust::told_by(&before).is_none_or(|t| t.recovery != recovery.public()) {
        return Err(texts::tf("replace_other", &[&list_file.display()]));
    }
    let key = server_key(&key_file)?.public();
    let next = if renew { Some(RecoveryKey::generate()?) } else { None };
    if let Some(next) = &next {
        next.write(&text_file, &texts::t("recovery_file"))?;
    }
    let next = next.as_ref().map(|n| (n.public(), |m: &[u8]| n.signer(m)));
    // L'heure pour numéro : il monte, même sans les actes d'avant.
    let number = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let list = name_key(&before, number, &key, (&recovery.public(), &|m| recovery.signer(m)), next.as_ref().map(|(k, s)| (k, s as &dyn Fn(&[u8]) -> [u8; 64])));
    save(&list_file, &list)?;
    Ok((vec![key_file, list_file], next.map(|_| text_file)))
}

/// `--replace-key [--new-recovery]`, dans le dossier courant : demande la clé de secours, puis écrit les fichiers.
pub fn replace_key(renew: bool) -> ExitCode {
    let folder = std::env::current_dir().unwrap_or_default();
    with_recovery(&texts::tf("replace_intro", &[&folder.display()]), |recovery| {
        let (files, kept) = make(&folder, recovery, renew)?;
        let names: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
        let kept = kept.map(|k| format!("\n{}", texts::tf("replace_new_recovery", &[&k.display()]))).unwrap_or_default();
        Ok(texts::tf("replace_done", &[&names.join("\n  ")]) + &kept)
    })
}

/// Demande une clé de secours, tapée ou collée, puis fait ce qu'elle autorise ; rien de ce qui est tapé ne se redit.
pub fn with_recovery(intro: &str, make: impl Fn(&RecoveryKey) -> Result<String, String>) -> ExitCode {
    println!("{intro}");
    let mut lines = std::io::stdin().lock().lines();
    for _ in 0..TRIES {
        print!("> ");
        let _ = std::io::stdout().flush();
        let Some(Ok(line)) = lines.next() else { break };
        let recovery = match RecoveryKey::parse(&line) {
            Ok(k) => k,
            Err(e) => {
                println!("{}", texts::t(if e == NotAKey::Shape { "replace_shape" } else { "replace_typo" }));
                continue;
            }
        };
        return match make(&recovery) {
            Ok(said) => {
                println!("{said}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{e}");
                ExitCode::from(crate::SETTINGS_OUTPUT)
            }
        };
    }
    ExitCode::from(crate::SETTINGS_OUTPUT)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un dossier de serveur, son démarrage, et ce que ses actes disent à un joueur.
    struct Home(tempfile::TempDir);

    impl Home {
        fn new() -> Home {
            let d = tempfile::tempdir().unwrap();
            std::fs::create_dir_all(d.path().join("keys")).unwrap();
            Home(d)
        }

        fn file(&self, name: &str) -> PathBuf {
            self.0.path().join(name)
        }

        fn start(&self) -> ([u8; 32], Vec<String>) {
            let key = server_key(&self.file("keys/server.key")).unwrap();
            (key.public(), succession(self.0.path(), &key, false))
        }

        fn text(&self) -> String {
            std::fs::read_to_string(self.file(RECOVERY_FILE)).unwrap()
        }

        /// La nouvelle clé, faite sur le PC de l'exploitant, puis copiée ici ; rend le texte de la nouvelle clé de secours.
        fn replace(&self, text: &str) -> String {
            let pc = tempfile::tempdir().unwrap();
            std::fs::copy(self.file("keys").join(SUCCESSION_FILE), pc.path().join(SUCCESSION_FILE)).unwrap();
            let recovery = RecoveryKey::parse(text).ok().unwrap();
            let (files, kept) = make(pc.path(), &recovery, true).unwrap();
            assert!(make(pc.path(), &recovery, false).is_err(), "jamais par-dessus une clé");
            for f in &files {
                std::fs::copy(f, self.file("keys").join(f.file_name().unwrap())).unwrap();
            }
            std::fs::read_to_string(kept.unwrap()).unwrap()
        }
    }

    /// Un exploitant volé deux fois : ses joueurs suivent, ceux qui étaient absents entre-temps aussi, et le voleur n'emmène personne.
    #[test]
    fn a_stolen_server_keeps_its_players() {
        let home = Home::new();
        let (stolen, first) = home.start();
        let known = Trust::told_by(&first).unwrap();
        assert_eq!((known.key, home.start()), (stolen, (stolen, first.clone())), "le redémarrage ne change rien");
        let text = home.text();
        std::fs::rename(home.file(RECOVERY_FILE), home.file("ailleurs.txt")).unwrap();

        let second = home.replace(&text);
        let (now, list) = home.start();
        let followed = known.follow(&list).unwrap();
        assert!(followed.key == now && now != stolen && !home.file(RECOVERY_FILE).exists(), "la clé de secours ne revient pas sur la machine");
        home.replace(&second);
        let (last, list) = home.start();
        assert_eq!((known.follow(&list).map(|t| t.key), followed.follow(&list).map(|t| t.key)), (Some(last), Some(last)));

        // Le voleur, avec la première clé et les premiers actes : sa clé de secours à lui n'est pas la bonne.
        let thief = Home::new();
        let his = RecoveryKey::generate().unwrap();
        std::fs::write(thief.file("keys").join(SUCCESSION_FILE), serde_json::to_string(&first).unwrap()).unwrap();
        assert!(make(&thief.file("keys"), &his, false).is_err_and(|e| e.contains(SUCCESSION_FILE)));
        let forged = name_key(&first, 9, &[9; 32], (&his.public(), &|m| his.signer(m)), None);
        assert_eq!(known.follow(&forged), None);
    }

    /// Les deux fichiers vont ensemble : un seul des deux copié, ou un fichier coupé, et le serveur démarre sans rien montrer ni rien écraser.
    #[test]
    fn half_a_copy_shows_nothing() {
        let (home, pc) = (Home::new(), tempfile::tempdir().unwrap());
        home.start();
        make(pc.path(), &RecoveryKey::generate().unwrap(), false).unwrap();
        let path = home.file("keys").join(SUCCESSION_FILE);
        std::fs::copy(pc.path().join(SUCCESSION_FILE), &path).unwrap();
        let text = std::fs::read(&path).unwrap();
        assert!(home.start().1.is_empty() && std::fs::read(&path).unwrap() == text);
        std::fs::write(&path, "[\"coupé").unwrap();
        assert!(home.start().1.is_empty() && std::fs::read(&path).unwrap() == "[\"coupé".as_bytes());
    }

    /// Un serveur copié, sa clé retirée pour en faire un autre : il en reçoit une, sa clé de secours aussi, et celles de l'original restent là.
    #[test]
    fn a_copied_server_becomes_another() {
        let home = Home::new();
        let (first, _) = home.start();
        let text = home.text();
        std::fs::rename(home.file("keys/server.key"), home.file("keys/avant.key")).unwrap();
        let (other, list) = home.start();
        assert!(other != first && Trust::told_by(&list).is_some_and(|t| t.key == other && t.number == 1));
        assert_ne!(home.text(), text);
        assert_eq!(std::fs::read_to_string(home.file("RECOVERY-KEY-1.txt")).unwrap(), text);
        assert!(home.file("keys/succession-1.json").exists());
    }
}
