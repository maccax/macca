//! Un fichier écrit en entier, ou pas du tout.

use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

/// Écrit `bytes` à côté de `path`, sur le disque pour de bon, puis prend sa place : après une panne de courant, le fichier est l'ancien ou le nouveau, jamais vide ni à moitié.
pub fn write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    place(path, bytes, true).map_err(|(_, e)| e)
}

/// Pour un script, qui enregistre parfois à chaque instant : pareil, sans attendre le disque. Serveur tué ou disque plein, le fichier est l'ancien ou le nouveau, entier. Le disque est prié juste après, sur un fil à
/// part : seule une panne de courant dans cet instant peut encore l'abîmer. Un lien reste un lien, et un fichier qui ne se remplace pas (monté seul dans un conteneur) s'écrit à sa place, comme avant.
pub fn write_at_once(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    static LATER: LazyLock<Sender<PathBuf>> = LazyLock::new(|| {
        let (send, receive) = channel::<PathBuf>();
        let _ = std::thread::Builder::new().name("macca-disk".into()).spawn(move || {
            while let Ok(first) = receive.recv() {
                let all: std::collections::BTreeSet<PathBuf> = std::iter::once(first).chain(receive.try_iter()).collect();
                for path in all {
                    let _ = std::fs::OpenOptions::new().append(true).open(path).and_then(|f| f.sync_all());
                }
            }
        });
        send
    });
    let target = if path.is_symlink() { std::fs::canonicalize(path).unwrap_or_else(|_| path.to_owned()) } else { path.to_owned() };
    // Un fichier où le serveur n'a pas le droit d'écrire (en lecture seule, ou à un autre compte) reste tel quel : renommer ne demanderait que le droit sur le dossier.
    if target.is_file() {
        std::fs::OpenOptions::new().write(true).open(&target)?;
    }
    match place(&target, bytes, false) {
        Err((Missed::Place, _)) if target.is_file() => std::fs::write(&target, bytes)?,
        end => end.map_err(|(_, e)| e)?,
    }
    let _ = LATER.send(target);
    Ok(())
}

/// Ce qui n'a pas marché : le contenu lui-même (disque plein, quota), et l'ancien fichier ne se touche surtout pas ; ou la place à côté, refusée, alors que le disque va bien.
#[derive(Debug, PartialEq)]
enum Missed {
    Content,
    Place,
}

fn place(path: &Path, bytes: &[u8], wait: bool) -> Result<(), (Missed, std::io::Error)> {
    let refused = |e: std::io::Error| (if matches!(e.kind(), ErrorKind::StorageFull | ErrorKind::QuotaExceeded) { Missed::Content } else { Missed::Place }, e);
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(refused)?;
    }
    let mut beside = path.as_os_str().to_owned();
    beside.push(".new");
    let new = PathBuf::from(beside);
    let mut f = std::fs::File::create(&new).map_err(refused)?;
    // Les droits de l'ancien, avant qu'on y lise quoi que ce soit : sous Linux, le nouveau aurait ceux d'un fichier ordinaire.
    #[cfg(unix)]
    let ready = std::fs::metadata(path).map_or(Ok(()), |old| f.set_permissions(old.permissions())).map_err(refused);
    #[cfg(not(unix))]
    let ready = Ok(());
    let written = ready.and_then(|()| f.write_all(bytes).and_then(|()| if wait { f.sync_all() } else { Ok(()) }).map_err(|e| (Missed::Content, e)));
    drop(f);
    written.and_then(|()| replace(&new, path).map_err(refused)).inspect_err(|_| {
        let _ = std::fs::remove_file(&new);
    })
}

/// Lit un fichier. Tenu par un autre programme (un antivirus), il se rend presque toujours dans la seconde ; absent, il l'est tout de suite.
pub fn read_patiently(path: &Path) -> std::io::Result<Vec<u8>> {
    for _ in 0..20 {
        match std::fs::read(path) {
            Err(e) if e.kind() != ErrorKind::NotFound => std::thread::sleep(Duration::from_millis(100)),
            end => return end,
        }
    }
    std::fs::read(path)
}

/// Un antivirus qui lit l'ancien fait refuser l'échange à Windows, un instant.
fn replace(new: &Path, path: &Path) -> std::io::Result<()> {
    let mut tries = 0;
    loop {
        match std::fs::rename(new, path) {
            Err(_) if tries < 10 && path.is_file() => tries += 1,
            end => return end,
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_file_is_the_old_one_or_the_new_one() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("un/dossier/liste.json");
        for text in ["un", "deux, plus long", ""] {
            super::write(&path, text.as_bytes()).unwrap();
            assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        }
        // Un dossier à sa place : rien ne s'écrit, rien ne reste.
        let folder = d.path().join("un/dossier/occupe");
        std::fs::create_dir(&folder).unwrap();
        assert!(super::write(&folder, b"x").is_err());
        assert_eq!(std::fs::read_dir(d.path().join("un/dossier")).unwrap().count(), 2);
    }

    #[test]
    fn a_script_saves_without_leaving_anything_beside() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("caisse.json");
        for k in 0..200 {
            let text = "x".repeat(k * 37 % 5000);
            super::write_at_once(&path, text.as_bytes()).unwrap();
            assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        }
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 1);
        assert!(super::write_at_once(d.path(), b"x").is_err());
        // En lecture seule, il ne change pas.
        let mut rights = std::fs::metadata(&path).unwrap().permissions();
        rights.set_readonly(true);
        std::fs::set_permissions(&path, rights.clone()).unwrap();
        let before = std::fs::read(&path).unwrap();
        assert_eq!(super::write_at_once(&path, b"autre").unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
        assert_eq!(std::fs::read(&path).unwrap(), before);
        #[allow(clippy::permissions_set_readonly_false)]
        rights.set_readonly(false);
        std::fs::set_permissions(&path, rights).unwrap();
    }

    /// La place à côté est prise par un dossier : il ne se remplace pas, il s'écrit à sa place, comme un fichier monté seul.
    #[test]
    fn a_file_that_cannot_be_replaced_is_still_written() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("monte.json");
        std::fs::write(&path, "un").unwrap();
        std::fs::create_dir(d.path().join("monte.json.new")).unwrap();
        super::write_at_once(&path, b"deux").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "deux");
    }

    /// Ce compte n'a pas le droit d'y écrire, son groupe si : comme un fichier donné à un autre compte, il n'est pas « en lecture seule » pour autant. Le dossier, lui, est à nous.
    #[cfg(unix)]
    #[test]
    fn a_file_this_account_cannot_write_stays() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("protege.json");
        std::fs::write(&path, "un").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o464)).unwrap();
        assert!(!std::fs::metadata(&path).unwrap().permissions().readonly());
        // Le compte root écrit partout : l'essai n'y dit rien.
        if std::fs::OpenOptions::new().write(true).open(&path).is_ok() {
            return;
        }
        assert_eq!(super::write_at_once(&path, b"autre").unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "un");
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_stays_a_link_and_the_rights_stay() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let (file, link) = (d.path().join("vrai.json"), d.path().join("lien.json"));
        std::fs::write(&file, "un").unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
        std::os::unix::fs::symlink(&file, &link).unwrap();
        super::write_at_once(&link, b"deux").unwrap();
        assert!(link.is_symlink());
        assert_eq!((std::fs::read_to_string(&file).unwrap().as_str(), std::fs::metadata(&file).unwrap().permissions().mode() & 0o777), ("deux", 0o600));
    }
}
