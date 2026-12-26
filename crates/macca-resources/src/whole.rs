//! Un fichier écrit en entier, ou pas du tout.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Écrit `bytes` à côté de `path`, sur le disque pour de bon, puis prend sa place : après une panne de courant, le fichier est l'ancien ou le nouveau, jamais vide ni à moitié.
pub fn write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut beside = path.as_os_str().to_owned();
    beside.push(".new");
    let new = PathBuf::from(beside);
    let placed = std::fs::File::create(&new).and_then(|mut f| f.write_all(bytes).and_then(|()| f.sync_all())).and_then(|()| replace(&new, path));
    placed.inspect_err(|_| {
        let _ = std::fs::remove_file(&new);
    })
}

/// Lit un fichier. Tenu par un autre programme (un antivirus), il se rend presque toujours dans la seconde ; absent, il l'est tout de suite.
pub fn read_patiently(path: &Path) -> std::io::Result<Vec<u8>> {
    for _ in 0..20 {
        match std::fs::read(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => std::thread::sleep(Duration::from_millis(100)),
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
}
