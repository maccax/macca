//! `--sign <dossier>` et `--check <dossier>` : l'auteur d'une ressource la signe sur son PC, et n'importe qui voit ce qui a changé depuis (`docs/scripting/signing.md`). Aucun serveur ne démarre.
//! `--replace-author-key` : sa clé volée ou perdue, une autre, que sa clé de secours nomme.
//! Sa clé naît ici, à la première signature, et ne quitte pas ce PC ; sa clé de secours, il la range ailleurs.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use macca_content::creation::{Signed, compare, fingerprint, sign};
use macca_content::{RecoveryKey, ServerKey, server_key};
use macca_listing::{SHEET_FILE, Sheet, Trust, key_text, name_key};
use macca_resources::manifest::{self, Found, Manifest};

use crate::{keys, texts};

const KEY_FILE: &str = "author.key";
const DEEDS_FILE: &str = "succession.json";
const RECOVERY_FILE: &str = "RECOVERY-KEY.txt";

/// Où vit la clé de l'auteur : `MACCA_AUTHOR_DIR`, sinon son dossier à lui, hors de toute ressource et de tout serveur.
fn home() -> Result<PathBuf, String> {
    let from = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let own = if cfg!(windows) { from("LOCALAPPDATA").map(|d| d.join("MaccaAuthor")) } else { from("XDG_DATA_HOME").or_else(|| from("HOME").map(|h| h.join(".local/share"))).map(|d| d.join("macca-author")) };
    from("MACCA_AUTHOR_DIR").or(own).ok_or_else(|| texts::t("sign_no_home"))
}

/// Sa clé et ses actes, faits la première fois ; rend aussi où est écrite la clé de secours quand elle vient de naître.
fn author(home: &Path) -> Result<(ServerKey, Vec<String>, Option<PathBuf>), String> {
    let (key, path) = (server_key(&home.join(KEY_FILE))?, home.join(DEEDS_FILE));
    let deeds = keys::read(&path)?;
    if deeds.is_empty() {
        let (recovery, text) = (RecoveryKey::generate()?, home.join(RECOVERY_FILE));
        recovery.write(&text, &texts::t("sign_recovery_file"))?;
        let deeds = name_key(&[], 1, &key.public(), (&recovery.public(), &|m| recovery.signer(m)), None);
        keys::save(&path, &deeds)?;
        return Ok((key, deeds, Some(text)));
    }
    // Des actes d'une autre clé : signer avec ferait croire à un autre auteur.
    if Trust::told_by(&deeds).is_none_or(|t| t.key != key.public()) {
        return Err(texts::tf("sign_other_deeds", &[&path.display()]));
    }
    Ok((key, deeds, None))
}

/// La ressource de ce dossier.
fn resource(folder: &Path) -> Result<Manifest, String> {
    let folder = folder.canonicalize().map(crate::simplify).map_err(|e| format!("{} : {e}", folder.display()))?;
    let name = folder.file_name().unwrap_or_default().to_string_lossy().into_owned();
    if !manifest::MANIFEST_FILES.iter().any(|f| folder.join(f).is_file()) {
        return Err(texts::tf("sign_not_resource", &[&folder.display(), &manifest::MANIFEST_FILES[0]]));
    }
    manifest::read(&Found { name, folder, categories: Vec::new() }, &[])
}

fn sign_in(home: &Path, folder: &Path) -> Result<Vec<String>, String> {
    let m = resource(folder)?;
    let (key, deeds, born) = author(home)?;
    let mut said: Vec<String> = born.iter().map(|text| texts::tf("sign_recovery", &[&home.display(), &text.display()])).collect();
    let whose = key_text(&key.public())[..8].to_owned();
    said.push(match sign(&m, &key, &deeds)? {
        Signed::New(number, files) => texts::tf("sign_done", &[&m.name, &number, &files, &whose]),
        Signed::Same(number) => texts::tf("sign_same", &[&m.name, &number]),
        Signed::Taken(author, files) => texts::tf("sign_taken", &[&m.name, &author, &files, &whose]),
    });
    Ok(said)
}

/// Rend ce qu'il faut dire, et si tout est comme l'auteur l'a signé.
fn check_in(folder: &Path) -> Result<(Vec<String>, bool), String> {
    let m = resource(folder)?;
    let bytes = match std::fs::read(m.folder.join(SHEET_FILE)) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok((vec![texts::tf("check_unsigned", &[&m.name])], false)),
        Err(e) => return Err(e.to_string()),
    };
    let Ok((key, sheet)) = Sheet::open(&bytes) else { return Ok((vec![texts::tf("creation_broken", &[&m.name])], false)) };
    let d = compare(&m.folder, &sheet, |p| fingerprint(p).ok())?;
    let mut said = vec![texts::tf("check_signed", &[&m.name, &sheet.author, &sheet.number, &&key_text(&key)[..8]])];
    said.push(if d.is_empty() { texts::t("check_intact") } else { d.told(usize::MAX) });
    if d.settled > 0 {
        said.push(texts::tf("check_settled", &[&d.settled]));
    }
    Ok((said, d.is_empty()))
}

fn finish(done: Result<(Vec<String>, bool), String>) -> ExitCode {
    match done {
        Ok((said, good)) => {
            said.iter().for_each(|l| println!("{l}"));
            if good { ExitCode::SUCCESS } else { ExitCode::FAILURE }
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(crate::SETTINGS_OUTPUT)
        }
    }
}

/// Une nouvelle clé d'auteur, nommée par sa clé de secours. L'ancienne est mise de côté. Sans les actes d'avant (un PC perdu), la clé de secours suffit.
fn replace_in(home: &Path, recovery: &RecoveryKey) -> Result<ServerKey, String> {
    let (path, file) = (home.join(DEEDS_FILE), home.join(KEY_FILE));
    let before = keys::read(&path)?;
    if !before.is_empty() && Trust::told_by(&before).is_none_or(|t| t.recovery != recovery.public()) {
        return Err(texts::tf("replace_other", &[&path.display()]));
    }
    if file.exists() {
        keys::set_aside(&file)?;
    }
    let key = server_key(&file)?;
    // L'heure pour numéro : il monte, même sans les actes d'avant.
    let number = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    keys::save(&path, &name_key(&before, number, &key.public(), (&recovery.public(), &|m| recovery.signer(m)), None))?;
    Ok(key)
}

pub fn replace_command() -> ExitCode {
    match home() {
        Ok(home) => keys::with_recovery(&texts::tf("author_replace_intro", &[&home.display()]), |r| replace_in(&home, r).map(|k| texts::tf("author_replace_done", &[&&key_text(&k.public())[..8]]))),
        Err(e) => finish(Err(e)),
    }
}

pub fn sign_command(folder: &Path) -> ExitCode {
    finish(home().and_then(|h| sign_in(&h, folder)).map(|said| (said, true)))
}

pub fn check_command(folder: &Path) -> ExitCode {
    finish(check_in(folder))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use macca_content::Creations;
    use macca_resources::scriptings::Catalog;

    use super::*;

    fn put(root: &Path, path: &str, text: &str) {
        let p = root.join(path);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }

    /// Une clé d'auteur volée, puis un PC perdu : les serveurs suivent l'auteur, le voleur n'emmène personne.
    #[test]
    fn a_stolen_author_keeps_the_creations() {
        let (pc, d) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (root, own) = (d.path(), d.path().join("resources/garage"));
        put(root, "resources/garage/manifest.lua", "author 'Zoé'\n");
        let look = || Creations::of(root).look(&Catalog::read(root), &["garage".to_owned()]);
        let number = || Sheet::open(&fs::read(own.join(SHEET_FILE)).unwrap()).unwrap().1.number;
        sign_in(pc.path(), &own).unwrap();
        assert!(!look()[0].alert);
        let thief = tempfile::tempdir().unwrap();
        for f in [KEY_FILE, DEEDS_FILE] {
            fs::copy(pc.path().join(f), thief.path().join(f)).unwrap();
        }
        let recovery = RecoveryKey::parse(&fs::read_to_string(pc.path().join(RECOVERY_FILE)).unwrap()).ok().unwrap();

        assert!(replace_in(pc.path(), &RecoveryKey::generate().unwrap()).is_err(), "la clé de secours d'un autre");
        let second = replace_in(pc.path(), &recovery).unwrap().public();
        sign_in(pc.path(), &own).unwrap();
        assert!(number() == 2 && !look()[0].alert, "la même création, son auteur suivi");
        // Un PC neuf : rien que la clé de secours.
        let new = tempfile::tempdir().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(1100));
        assert_ne!(replace_in(new.path(), &recovery).unwrap().public(), second);
        sign_in(new.path(), &own).unwrap();
        assert!(number() == 3 && !look()[0].alert);
        put(root, "resources/garage/porte.lua", "");
        sign_in(thief.path(), &own).unwrap();
        assert!(look()[0].alert, "l'ancienne clé ne vaut plus rien ici");
    }

    /// Une ressource signée chez son auteur, copiée chez un exploitant : ce que sa console dit, d'un démarrage à l'autre.
    #[test]
    fn a_signed_resource_says_what_changed() {
        let (pc, thief, d) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let root = d.path();
        let own = root.join("resources/garage");
        put(root, "resources/garage/manifest.lua", "author 'Zoé'\nversion '1.0'\nclient_script 'cl.lua'\neditable_files { 'config.lua', 'lang/*.json' }\n");
        put(root, "resources/garage/cl.lua", "print(1)\nprint(2)\n");
        put(root, "resources/garage/config.lua", "PRICE = 5\n");
        put(root, "resources/garage/lang/fr.json", "{}\n");
        fs::write(own.join("logo.png"), b"\x89PNG\0\r\n\r\n").unwrap();
        put(root, "resources/garage/.git/HEAD", "x");
        let names = vec!["garage".to_owned()];
        let look = |c: &Creations| c.look(&Catalog::read(root), &names).into_iter().map(|t| (t.alert, t.text)).collect::<Vec<_>>();
        let start = || look(&Creations::of(root));

        assert!(start().is_empty(), "sans fiche, rien à dire");
        assert_eq!(sign_in(pc.path(), &own).unwrap().len(), 2, "la clé de secours vient de naître");
        assert!(sign_in(pc.path(), &own).unwrap()[0].contains('1') && check_in(&own).unwrap().1);
        let first = fs::read(own.join(SHEET_FILE)).unwrap();
        assert!(matches!(&start()[..], [(false, one)] if one.contains('1')));

        // Réglé comme l'auteur l'a prévu, et recopié par git sous Windows : intact.
        put(root, "resources/garage/config.lua", "PRICE = 9\n");
        put(root, "resources/garage/cl.lua", "print(1)\r\nprint(2)\r\n");
        assert!(check_in(&own).unwrap().1 && !start()[0].1.contains("cl.lua"));
        // Une image n'est pas un texte : le moindre octet compte.
        fs::write(own.join("logo.png"), b"\x89PNG\0\n\n").unwrap();
        put(root, "resources/garage/cl.lua", "print(3)\n");
        put(root, "resources/garage/porte.lua", "");
        fs::remove_file(own.join("lang/fr.json")).unwrap();
        let running = Creations::of(root);
        let told = look(&running);
        assert!(matches!(&told[..], [(false, t)] if ["Zoé", "cl.lua", "logo.png", "porte.lua", "lang/fr.json"].iter().all(|n| t.contains(n)) && !t.contains("config.lua")), "{told:?}");
        assert!(look(&running).is_empty(), "la même chose ne se redit pas");

        // L'auteur sort une deuxième édition ; remettre la première se voit.
        sign_in(pc.path(), &own).unwrap();
        let second = fs::read(own.join(SHEET_FILE)).unwrap();
        assert!(!start()[0].0);
        fs::write(own.join(SHEET_FILE), &first).unwrap();
        assert!(start()[0].0);

        // Un autre la signe à son nom : une autre création, dite jusqu'à ce que l'exploitant l'accepte.
        fs::write(own.join(SHEET_FILE), &second).unwrap();
        put(root, "resources/garage/manifest.lua", "author 'Voleur'\nclient_script 'cl.lua'\n");
        sign_in(thief.path(), &own).unwrap();
        for _ in 0..2 {
            assert!(matches!(&start()[..], [(true, t)] if t.contains("Zoé") && t.contains("Voleur")));
        }
        let owner = Creations::of(root);
        look(&owner);
        assert!(owner.accept(&Catalog::read(root), "garage").contains("Voleur") && !start()[0].0 && owner.lines().len() == 1);
        // Une fiche retouchée à la main, puis enlevée.
        let sheet = fs::read_to_string(own.join(SHEET_FILE)).unwrap();
        fs::write(own.join(SHEET_FILE), sheet.replace("Voleur", "Zoé")).unwrap();
        assert!(start()[0].0 && !check_in(&own).unwrap().1);
        fs::remove_file(own.join(SHEET_FILE)).unwrap();
        assert!(matches!(&start()[..], [(true, t)] if t.contains("Voleur")));
        let owner = Creations::of(root);
        look(&owner);
        owner.accept(&Catalog::read(root), "garage");
        assert!(start().is_empty());
    }
    /// « creations accept » tapé avant que le serveur ait regardé ses ressources : les autres auteurs restent connus. Et un script caché ne se signe pas.
    #[test]
    fn accepting_one_early_keeps_the_others() {
        let (pc, d) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let root = d.path();
        for name in ["garage", "mairie"] {
            put(root, &format!("resources/{name}/manifest.lua"), "author 'Zoé'\nclient_script 'cl.lua'\n");
            put(root, &format!("resources/{name}/cl.lua"), "print(1)\n");
            sign_in(pc.path(), &root.join("resources").join(name)).unwrap();
        }
        Creations::of(root).look(&Catalog::read(root), &["garage".to_owned(), "mairie".to_owned()]);
        let early = Creations::of(root);
        early.accept(&Catalog::read(root), "garage");
        assert_eq!((early.lines().len(), Creations::of(root).lines().len()), (2, 2));

        put(root, "resources/garage/manifest.lua", "author 'Zoé'\nclient_script '.x/cl.lua'\n");
        put(root, "resources/garage/.x/cl.lua", "print(2)\n");
        assert!(sign_in(pc.path(), &root.join("resources/garage")).unwrap_err().contains("cl.lua"));
    }
}
