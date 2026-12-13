//! Le mode développeur (`set server_devMode 1`) : une ressource qui tourne et dont un fichier change redémarre seule,
//! après une seconde de calme ; une ressource nouvelle ou un `.cfg` changé est seulement dit. Le fil ne regarde que la
//! date et la taille des fichiers, une fois par seconde, et ne tourne pas en production.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use macca_resources::client::Snapshot;
use macca_resources::server::Input;

use crate::texts;

const PERIOD: Duration = Duration::from_secs(1);

/// Les dossiers qu'on ne regarde pas : ceux des outils, pas du code servi.
const IGNORES: [&str; 3] = ["node_modules", ".git", "target"];

/// L'empreinte d'un dossier : chaque fichier, sa date et sa taille.
type Hash = BTreeMap<PathBuf, (SystemTime, u64)>;

fn hash(folder: &Path) -> Hash {
    fn walk(d: &Path, e: &mut Hash) {
        let Ok(inputs) = std::fs::read_dir(d) else { return };
        for input in inputs.flatten() {
            let p = input.path();
            let name = input.file_name().to_string_lossy().into_owned();
            let Ok(m) = input.metadata() else { continue };
            if m.is_dir() {
                if !IGNORES.contains(&name.as_str()) {
                    walk(&p, e);
                }
            } else {
                e.insert(p, (m.modified().unwrap_or(SystemTime::UNIX_EPOCH), m.len()));
            }
        }
    }
    let mut e = Hash::new();
    walk(folder, &mut e);
    e
}

/// Les `.cfg` à la racine des données.
fn cfg_hash(data: &Path) -> Hash {
    let mut e = Hash::new();
    for input in std::fs::read_dir(data).into_iter().flatten().flatten() {
        let p = input.path();
        if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("cfg"))
            && let Ok(m) = input.metadata()
        {
            e.insert(p, (m.modified().unwrap_or(SystemTime::UNIX_EPOCH), m.len()));
        }
    }
    e
}

pub fn watch(data: PathBuf, snapshot: Arc<Mutex<Snapshot>>, inputs: Sender<Input>) {
    let lance = std::thread::Builder::new().name("macca-dev".into()).spawn(move || {
        let read = || -> BTreeMap<String, (PathBuf, Hash)> {
            let (found, _) = macca_resources::scriptings::resources(&data);
            found.into_iter().map(|t| (t.name, (t.folder.clone(), hash(&t.folder)))).collect()
        };
        let mut known = read();
        let mut cfg = cfg_hash(&data);
        // Les ressources changées, en attente d'une seconde de calme.
        let mut pending: BTreeSet<String> = BTreeSet::new();
        loop {
            std::thread::sleep(PERIOD);
            let now = read();
            let mut changed = BTreeSet::new();
            for (name, (_, e)) in &now {
                match known.get(name) {
                    Some((_, before)) if before != e => {
                        changed.insert(name.clone());
                    }
                    None => tracing::info!("{}", texts::tf("dev_new", &[name])),
                    _ => {}
                }
            }
            // Calmes depuis une seconde : on redémarre.
            let ready: Vec<String> = pending.difference(&changed).cloned().collect();
            pending = changed;
            if !ready.is_empty() {
                let run: BTreeSet<String> = snapshot
                    .lock()
                    .map(|r| r.lines.iter().map(|l| l.resource.clone()).collect())
                    .unwrap_or_default();
                for name in ready {
                    if run.contains(&name) {
                        tracing::info!("{}", texts::tf("dev_restarted", &[&name]));
                        if inputs.send(Input::Command(format!("restart {name}"))).is_err() {
                            return;
                        }
                    } else {
                        tracing::info!("{}", texts::tf("dev_not_started", &[&name]));
                    }
                }
            }
            known = now;
            let now_cfg = cfg_hash(&data);
            for (path, e) in &now_cfg {
                if cfg.get(path).is_some_and(|before| before != e) {
                    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    tracing::info!("{}", texts::tf("dev_cfg", &[&name]));
                }
            }
            cfg = now_cfg;
        }
    });
    if let Err(e) = lance {
        tracing::warn!("{}", texts::tf("dev_failed", &[&e]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_sees_change_and_skipped_tools() {
        let d = std::env::temp_dir().join(format!("macca-server-dev-{}", std::process::id()));
        std::fs::create_dir_all(d.join("node_modules")).unwrap();
        std::fs::write(d.join("cl.lua"), "print(1)").unwrap();
        std::fs::write(d.join("node_modules").join("x.js"), "x").unwrap();
        let before = hash(&d);
        assert_eq!(before.len(), 1);
        std::fs::write(d.join("cl.lua"), "print(12)").unwrap();
        assert_ne!(hash(&d), before);
        std::fs::remove_dir_all(&d).unwrap();
    }
}
