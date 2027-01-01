//! Les créations signées (`docs/scripting/signing.md`). L'auteur signe le dossier de sa ressource sur son PC ; le serveur dit à l'exploitant qui l'a faite et ce qui a changé depuis.
//! Rien ne se bloque : une ressource sans fiche, modifiée ou d'un autre auteur démarre comme les autres.

use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use macca_listing::{Broken, Purpose, SHEET_FILE, SHEET_FILES, SHEET_MAX, Sheet, SheetFile, Trust, key_bytes, key_text, seal};
use macca_locales::say;
use macca_resources::manifest::Manifest;
use macca_resources::scriptings::Catalog;

use crate::identity::ServerKey;

/// Ce que le serveur retient de chaque création, dans `data`.
const KNOWN_FILE: &str = "creations.json";
/// Les fichiers nommés dans une ligne de la console.
const NAMED: usize = 5;

/// Les fichiers d'un dossier et leur empreinte, dans l'ordre des chemins ; ni la fiche, ni ce qui commence par un point, ni ce qui passe par un lien.
pub fn files_of(folder: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let (mut found, mut left) = (Vec::new(), vec![(String::new(), folder.to_path_buf())]);
    while let Some((under, d)) = left.pop() {
        for entry in std::fs::read_dir(&d).map_err(|e| format!("{} : {e}", d.display()))?.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = format!("{under}{name}");
            let Ok(kind) = entry.file_type() else { continue };
            // Ce que Windows pose de lui-même dans un dossier ouvert.
            if name.starts_with('.') || path == SHEET_FILE || ["Thumbs.db", "desktop.ini"].contains(&name.as_str()) {
                continue;
            }
            if kind.is_dir() {
                left.push((path + "/", entry.path()));
            } else if kind.is_file() {
                found.push((path, entry.path()));
            }
            if found.len() > SHEET_FILES {
                return Err(say("creation_many_files", &[&SHEET_FILES]));
            }
        }
    }
    found.sort();
    Ok(found)
}

/// L'empreinte d'un fichier. Un texte vaut le même avec les fins de ligne de Windows ou de Linux : git les change en recopiant un dépôt.
pub fn fingerprint(path: &Path) -> std::io::Result<[u8; 32]> {
    let mut file = std::fs::File::open(path)?;
    let (mut hash, mut buffer) = (blake3::Hasher::new(), vec![0u8; 1 << 18]);
    let (mut text, mut held) = (None, false);
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        let read = &buffer[..n];
        // Le même signe que git : un zéro au début, ce n'est pas un texte.
        if !*text.get_or_insert_with(|| !read[..n.min(8000)].contains(&0)) {
            hash.update(read);
            continue;
        }
        // Un retour chariot ne compte pas juste avant une fin de ligne, même quand la lecture coupe entre les deux.
        let mut start = 0;
        if std::mem::take(&mut held) && read[0] != b'\n' {
            hash.update(b"\r");
        }
        for (i, b) in read.iter().enumerate() {
            if *b == b'\r' {
                match read.get(i + 1) {
                    Some(b'\n') => {}
                    None => held = true,
                    Some(_) => continue,
                }
                hash.update(&read[start..i]);
                start = i + 1;
            }
        }
        hash.update(&read[start..]);
    }
    if held {
        hash.update(b"\r");
    }
    Ok(*hash.finalize().as_bytes())
}

/// Ce qu'une signature a donné.
#[derive(Debug, PartialEq, Eq)]
pub enum Signed {
    /// L'édition, le nombre de fichiers.
    New(u64, usize),
    /// Rien n'a changé depuis la dernière : la fiche reste.
    Same(u64),
    /// La fiche d'avant était d'un autre auteur, celui-ci : la création est neuve.
    Taken(String, usize),
}

/// Écrit la fiche de la ressource `m`, signée par son auteur. `succession` : les actes de sa clé.
pub fn sign(m: &Manifest, key: &ServerKey, succession: &[String]) -> Result<Signed, String> {
    let path = m.folder.join(SHEET_FILE);
    // Un fichier caché que le manifeste nomme se charge, et la fiche ne les regarde pas : elle dirait « intact » d'un script changé.
    let mut named = [&m.shared_scripts, &m.scripts_client, &m.server_scripts, &m.data_scripts, &m.files].into_iter().flatten().filter_map(|s| s.path.strip_prefix(&m.folder).ok());
    if let Some(hidden) = named.find(|p| p.components().any(|part| part.as_os_str().to_string_lossy().starts_with('.'))) {
        return Err(say("creation_hidden", &[&hidden.display()]));
    }
    let editable = m.editable();
    let mut files = Vec::new();
    for (name, at) in files_of(&m.folder)? {
        let hash = fingerprint(&at).map_err(|e| format!("{name} : {e}"))?;
        files.push(SheetFile { editable: editable.contains(&name), path: name, hash: key_text(&hash) });
    }
    let text = |key: &str| m.metadata(key, 0).unwrap_or_default().to_owned();
    let mut sheet = Sheet { format: macca_listing::FORMAT, id: String::new(), name: m.name.clone(), version: text("version"), author: text("author"), number: 1, terms: text("license"), files, succession: succession.to_vec() };
    if sheet.author.trim().is_empty() {
        return Err(say("creation_no_author", &[&m.file]));
    }
    let count = sheet.files.len();
    let before = std::fs::read(&path).ok().and_then(|b| Sheet::open(&b).ok());
    let mine = sheet.trust(key.public());
    let mut out = Signed::New(1, count);
    match before {
        // La même clé, ou celle que sa clé de secours a remplacée.
        Some((signer, old)) if signer == key.public() || (mine.number > 0 && old.trust(signer).recovery == mine.recovery) => {
            (sheet.id, sheet.number) = (old.id.clone(), old.number);
            // Lue de la fiche, elle a déjà ses textes sur une ligne : on compare ce que l'une et l'autre montreraient.
            let shown = |s: &Sheet| Sheet::open(seal(Purpose::Creation, &key.public(), s, |m| key.signer(m)).as_bytes()).ok();
            if signer == key.public() && shown(&sheet).is_some_and(|(_, s)| s == old) {
                return Ok(Signed::Same(old.number));
            }
            sheet.number = old.number + 1;
            out = Signed::New(sheet.number, count);
        }
        Some((_, old)) => out = Signed::Taken(old.author, count),
        None => {}
    }
    if sheet.id.is_empty() {
        let mut id = [0u8; 16];
        getrandom::fill(&mut id).map_err(|e| e.to_string())?;
        sheet.id = crate::refusal::hex(&id);
    }
    let sealed = seal(Purpose::Creation, &key.public(), &sheet, |m| key.signer(m));
    if sealed.len() > SHEET_MAX {
        return Err(say("creation_heavy", &[]));
    }
    macca_resources::whole::write(&path, sealed.as_bytes()).map_err(|e| format!("{} : {e}", path.display()))?;
    Ok(out)
}

/// Ce qui n'est plus comme l'auteur l'a signé.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Difference {
    pub changed: Vec<String>,
    pub missing: Vec<String>,
    pub added: Vec<String>,
    /// Réglés par l'exploitant, comme prévu par l'auteur.
    pub settled: usize,
}

impl Difference {
    pub fn is_empty(&self) -> bool {
        self.changed.is_empty() && self.missing.is_empty() && self.added.is_empty()
    }

    /// « 2 modifiés (client.lua, web/app.js), 1 ajouté (x.lua) », sans plus de `most` noms chacun.
    pub fn told(&self, most: usize) -> String {
        let part = |key: &str, all: &[String]| {
            let named = all.iter().take(most).cloned().collect::<Vec<_>>().join(", ");
            let more = if all.len() > most { "…" } else { "" };
            (!all.is_empty()).then(|| say(key, &[&all.len(), &format!("{named}{more}")]))
        };
        [part("creation_changed", &self.changed), part("creation_missing", &self.missing), part("creation_added", &self.added)].into_iter().flatten().collect::<Vec<_>>().join(", ")
    }
}

/// Compare un dossier à sa fiche. `hash` : l'empreinte d'un de ses fichiers ; un fichier illisible compte comme modifié.
pub fn compare(folder: &Path, sheet: &Sheet, mut hash: impl FnMut(&Path) -> Option<[u8; 32]>) -> Result<Difference, String> {
    let mut left: BTreeMap<&str, &SheetFile> = sheet.files.iter().map(|f| (f.path.as_str(), f)).collect();
    let mut out = Difference::default();
    for (name, at) in files_of(folder)? {
        match left.remove(name.as_str()) {
            None => out.added.push(name),
            Some(f) if hash(&at).is_some_and(|h| Some(h) == key_bytes(&f.hash)) => {}
            Some(f) if f.editable => out.settled += 1,
            Some(_) => out.changed.push(name),
        }
    }
    out.missing = left.into_keys().map(str::to_owned).collect();
    Ok(out)
}

/// Une création déjà vue par ce serveur.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Known {
    resource: String,
    author: String,
    key: String,
    recovery: String,
    /// Le numéro du dernier acte, puis l'édition.
    deed: u64,
    number: u64,
}

impl Known {
    fn of(resource: &str, sheet: &Sheet, trust: &Trust) -> Known {
        Known { resource: resource.to_owned(), author: sheet.author.clone(), key: key_text(&trust.key), recovery: key_text(&trust.recovery), deed: trust.number, number: sheet.number }
    }

    fn trust(&self) -> Option<Trust> {
        Some(Trust { key: key_bytes(&self.key)?, recovery: key_bytes(&self.recovery)?, number: self.deed })
    }
}

/// Une ligne pour la console ; `alert` : à regarder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Told {
    pub alert: bool,
    pub text: String,
}

/// Les créations d'un serveur : ce qu'il en retient, et ce qu'il en a déjà dit.
pub struct Creations {
    file: PathBuf,
    kept: Mutex<Kept>,
}

#[derive(Default)]
struct Kept {
    /// Elles ont été regardées une fois.
    looked: bool,
    /// Par numéro de création.
    known: Option<BTreeMap<String, Known>>,
    /// Par ressource, la dernière ligne dite.
    said: HashMap<String, Told>,
    /// Les empreintes déjà calculées : la taille et la date du fichier, puis elle.
    hashes: HashMap<PathBuf, (u64, Option<SystemTime>, [u8; 32])>,
}

impl Creations {
    pub fn of(data: &Path) -> Creations {
        Creations { file: data.join(KNOWN_FILE), kept: Mutex::default() }
    }

    /// Regarde ces ressources ; rend ce qui est nouveau depuis la dernière fois. Lit leurs fichiers : jamais sur le fil des scripts.
    pub fn look(&self, catalog: &Catalog, names: &[String]) -> Vec<Told> {
        let mut kept = self.kept.lock().unwrap_or_else(|e| e.into_inner());
        let first = !std::mem::replace(&mut kept.looked, true);
        let mut known = self.stored(&mut kept);
        let before = known.clone();
        let (mut out, mut intact) = (Vec::new(), 0);
        for m in names.iter().filter_map(|n| catalog.manifests.get(n)) {
            let now = judge(m, &mut known, &mut kept.hashes);
            match now {
                Seen::Unsigned => {
                    kept.said.remove(&m.name);
                }
                Seen::Intact => {
                    intact += 1;
                    kept.said.remove(&m.name);
                }
                Seen::Told(t) => {
                    if kept.said.insert(m.name.clone(), t.clone()).as_ref() != Some(&t) {
                        out.push(t);
                    }
                }
            }
        }
        if first && intact > 0 {
            out.push(Told { alert: false, text: say("creation_intact", &[&intact]) });
        }
        if known != before {
            self.save(&known, &mut out);
        }
        kept.known = Some(known);
        out
    }

    /// Celles que ce serveur connaît, une ligne chacune.
    pub fn lines(&self) -> Vec<String> {
        let known = self.stored(&mut self.kept.lock().unwrap_or_else(|e| e.into_inner()));
        let mut all: Vec<&Known> = known.values().collect();
        all.sort_by(|a, b| a.resource.cmp(&b.resource));
        all.iter().map(|k| say("creation_line", &[&k.resource, &k.author, &k.number, &short(&k.key)])).collect()
    }

    /// L'exploitant accepte l'auteur, l'édition ou l'absence de fiche d'aujourd'hui ; rend la réponse de la console.
    pub fn accept(&self, catalog: &Catalog, name: &str) -> String {
        let Some(m) = catalog.manifests.get(name) else { return say("content_unknown", &[&name]) };
        let mut kept = self.kept.lock().unwrap_or_else(|e| e.into_inner());
        let mut known = self.stored(&mut kept);
        let sheet = std::fs::read(m.folder.join(SHEET_FILE)).ok().and_then(|b| Sheet::open(&b).ok());
        known.retain(|id, k| k.resource != m.name && sheet.as_ref().is_none_or(|(_, s)| s.id != *id));
        let text = match sheet {
            Some((key, s)) => {
                let text = say("creation_accepted", &[&m.name, &s.author, &s.number]);
                known.insert(s.id.clone(), Known::of(&m.name, &s, &s.trust(key)));
                text
            }
            None => say("creation_accepted_unsigned", &[&m.name]),
        };
        let mut wrong = Vec::new();
        self.save(&known, &mut wrong);
        kept.said.remove(&m.name);
        kept.known = Some(known);
        wrong.pop().map_or(text, |w| w.text)
    }

    /// Celles qu'il connaît, lues du disque la première fois : demandées avant le premier regard, les autres étaient oubliées.
    fn stored(&self, kept: &mut Kept) -> BTreeMap<String, Known> {
        kept.known.get_or_insert_with(|| std::fs::read(&self.file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()).clone()
    }

    fn save(&self, known: &BTreeMap<String, Known>, out: &mut Vec<Told>) {
        let written = serde_json::to_vec_pretty(known).map_err(std::io::Error::other).and_then(|b| macca_resources::whole::write(&self.file, &b));
        if let Err(e) = written {
            out.push(Told { alert: true, text: say("creation_not_kept", &[&self.file.display(), &e]) });
        }
    }
}

/// Le début d'une clé, de quoi en distinguer deux dans la console.
fn short(key: &str) -> String {
    key.chars().take(8).collect()
}

enum Seen {
    /// Pas de fiche, et jamais vue avec.
    Unsigned,
    Intact,
    Told(Told),
}

fn judge(m: &Manifest, known: &mut BTreeMap<String, Known>, hashes: &mut HashMap<PathBuf, (u64, Option<SystemTime>, [u8; 32])>) -> Seen {
    let alert = |key: &str, values: &[&dyn std::fmt::Display]| Seen::Told(Told { alert: true, text: say(key, values) });
    let before = known.iter().find(|(_, k)| k.resource == m.name).map(|(id, k)| (id.clone(), k.clone()));
    let bytes = match std::fs::read(m.folder.join(SHEET_FILE)) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return before.map_or(Seen::Unsigned, |(_, k)| alert("creation_unsigned", &[&m.name, &k.author]));
        }
        Err(e) => return alert("creation_unread", &[&m.name, &e]),
    };
    let (key, sheet) = match Sheet::open(&bytes) {
        Ok(s) => s,
        Err(Broken::Newer) => return Seen::Told(Told { alert: false, text: say("creation_newer", &[&m.name]) }),
        Err(_) => return alert("creation_broken", &[&m.name]),
    };
    let trust = sheet.trust(key);
    match known.get(&sheet.id) {
        // Une autre création a pris la place de celle qu'on connaissait sous ce nom.
        None => {
            if let Some((_, k)) = before.as_ref().filter(|(_, k)| k.key != key_text(&key)) {
                return alert("creation_replaced", &[&m.name, &sheet.author, &k.author, &short(&key_text(&key)), &short(&k.key)]);
            }
        }
        Some(k) => {
            let same = k.trust().is_some_and(|t| t.key == key || t.follow(&sheet.succession).is_some_and(|t| t.key == key));
            if !same {
                return alert("creation_other_author", &[&m.name, &sheet.author, &k.author, &short(&key_text(&key)), &short(&k.key)]);
            }
            if sheet.number < k.number {
                return alert("creation_older", &[&m.name, &sheet.number, &k.number]);
            }
        }
    }
    if let Some((old, _)) = before.filter(|(id, _)| *id != sheet.id) {
        known.remove(&old);
    }
    known.insert(sheet.id.clone(), Known::of(&m.name, &sheet, &trust));
    let hash = |path: &Path| {
        let meta = std::fs::metadata(path).ok()?;
        let (size, date) = (meta.len(), meta.modified().ok());
        if let Some((s, d, h)) = hashes.get(path)
            && (*s, *d) == (size, date)
        {
            return Some(*h);
        }
        let h = fingerprint(path).ok()?;
        hashes.insert(path.to_owned(), (size, date, h));
        Some(h)
    };
    match compare(&m.folder, &sheet, hash) {
        Ok(d) if d.is_empty() => Seen::Intact,
        Ok(d) => Seen::Told(Told { alert: false, text: say("creation_modified", &[&m.name, &sheet.author, &d.told(NAMED)]) }),
        Err(e) => alert("creation_unread", &[&m.name, &e]),
    }
}
