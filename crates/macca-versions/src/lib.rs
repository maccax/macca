//! La liste signée des versions : celles du jeu, du lanceur et du serveur, chacune acceptée, dépréciée (elle marche,
//! on prévient, avec la date de son retrait) ou retirée (refusée, avec la raison). Elle est publiée avec
//! les fichiers de Macca (`files/versions.json`, sur GitHub), signée par la même clé que le manifeste du lanceur. Absente, illisible ou mal signée :
//! tout est accepté, une panne du réseau ne bloque personne. Seule l'équipe de Macca retire une version, annoncée avec sa date et sa
//! raison.
//!
//! L'équipe la tient à la main et la signe à chaque publication.
use ed25519_dalek::{Signature, VerifyingKey};
use serde_json::{Value, json};

pub const FORMAT: u64 = 1;
pub const APPLICATION: &str = "Macca";
/// L'adresse des fichiers de Macca, écrite ici seulement : le lanceur et le serveur la prennent là.
pub const CDN: &str = include!("../address.in");
/// Son chemin, à cette adresse.
pub const PATH: &str = "files/versions.json";
/// La clé publique de la plateforme, celle de la mise à jour du lanceur.
pub const PUBLIC_KEY: [u8; 32] = include!("../public_key.in");
/// La taille lue au plus.
pub const MAX_BYTES: u64 = 1 << 20;
/// Ce qui se dit d'une bonne version, sans date ni raison. Qui ne connaît pas ce mot passe la ligne.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// Celle que nous conseillons à qui veut être tranquille : éprouvée par des serveurs ouverts.
    Recommended,
    /// La dernière sortie.
    Latest,
}

impl Mark {
    pub fn name(self) -> &'static str {
        match self {
            Mark::Recommended => "recommended",
            Mark::Latest => "latest",
        }
    }

    fn parse(t: &str) -> Option<Mark> {
        [Mark::Recommended, Mark::Latest].into_iter().find(|m| m.name() == t)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Game,
    Launcher,
    Server,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Game => "game",
            Kind::Launcher => "launcher",
            Kind::Server => "server",
        }
    }

    fn parse(t: &str) -> Option<Kind> {
        [Kind::Game, Kind::Launcher, Kind::Server].into_iter().find(|k| k.name() == t)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reason {
    pub fr: String,
    pub en: String,
}

impl Reason {
    /// Le texte dans la langue `lang` (`fr`, `en-US`…), l'autre s'il manque.
    pub fn text(&self, lang: &str) -> &str {
        let (first, second) = if lang.starts_with("fr") { (&self.fr, &self.en) } else { (&self.en, &self.fr) };
        if first.is_empty() { second } else { first }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Accepted,
    /// Elle marche encore ; elle sera retirée le `until` (AAAA-MM-JJ).
    Deprecated { until: String, reason: Reason },
    /// Refusée depuis le `since`.
    Retired { since: String, reason: Reason },
}

/// Les versions qu'une ligne vise : une seule, ou toutes celles d'avant (`<0.3.10`, lanceur et serveur).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Target {
    Exact(String),
    Before([u32; 3]),
}

impl Target {
    fn parse(kind: Kind, t: &str) -> Result<Target, String> {
        if let Some(v) = t.strip_prefix('<') {
            if kind == Kind::Game {
                return Err(format!("« {t} » : une version du jeu se nomme, sans « < »"));
            }
            return numbers(v).map(Target::Before).ok_or(format!("« {t} » : version illisible"));
        }
        let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-');
        let ok = match kind {
            Kind::Game => (1..=32).contains(&t.len()) && t.bytes().all(plain),
            _ => numbers(t).is_some(),
        };
        if ok { Ok(Target::Exact(t.to_owned())) } else { Err(format!("« {t} » : version illisible")) }
    }

    fn covers(&self, version: &str) -> bool {
        match self {
            Target::Exact(v) => v == version || (numbers(v).is_some() && numbers(v) == numbers(version)),
            Target::Before(limit) => numbers(version).is_some_and(|n| n < *limit),
        }
    }

    fn text(&self) -> String {
        match self {
            Target::Exact(v) => v.clone(),
            Target::Before([a, b, c]) => format!("<{a}.{b}.{c}"),
        }
    }
}

/// `0.3.17` (ou `v0.3.17`, `0.3`, `0.3.17-dev`) en trois nombres.
fn numbers(v: &str) -> Option<[u32; 3]> {
    let v = v.trim().trim_start_matches('v');
    let v = v.split(['-', '+']).next()?;
    let mut out = [0u32; 3];
    let mut parts = v.split('.');
    for (k, o) in out.iter_mut().enumerate() {
        match parts.next() {
            Some(p) if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) => *o = p.parse().ok()?,
            None if k > 0 => {}
            _ => return None,
        }
    }
    parts.next().is_none().then_some(out)
}

/// Une date `AAAA-MM-JJ`.
fn is_date(d: &str) -> bool {
    let b = d.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter().enumerate().all(|(k, c)| k == 4 || k == 7 || c.is_ascii_digit())
        && (1..=12).contains(&d[5..7].parse::<u32>().unwrap_or(0))
        && (1..=31).contains(&d[8..10].parse::<u32>().unwrap_or(0))
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    kind: Kind,
    target: Target,
    status: Status,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct List {
    entries: Vec<Entry>,
    marks: Vec<(Kind, Mark, String)>,
}

impl List {
    /// L'état de `version` : retirée si une ligne la retire, sinon dépréciée si une ligne la déprécie, sinon acceptée.
    pub fn status(&self, kind: Kind, version: &str) -> Status {
        let mut found = Status::Accepted;
        for e in self.entries.iter().filter(|e| e.kind == kind && e.target.covers(version)) {
            match &e.status {
                Status::Retired { .. } => return e.status.clone(),
                Status::Deprecated { .. } if found == Status::Accepted => found = e.status.clone(),
                _ => {}
            }
        }
        found
    }

    /// La plus récente qui porte cette marque. Une version que cette liste déprécie ou retire ne s'annonce jamais.
    pub fn marked(&self, kind: Kind, mark: Mark) -> Option<&str> {
        let good = self.marks.iter().filter(|(k, m, v)| (*k, *m) == (kind, mark) && self.status(kind, v) == Status::Accepted);
        good.map(|(_, _, v)| v.as_str()).max_by_key(|v| numbers(v))
    }

    /// Ce que cette version est aujourd'hui. Les deux à la fois : « recommandée » dit plus.
    pub fn mark(&self, kind: Kind, version: &str) -> Option<Mark> {
        numbers(version)?;
        [Mark::Recommended, Mark::Latest].into_iter().find(|m| self.marked(kind, *m).is_some_and(|v| numbers(v) == numbers(version)))
    }

    /// La version où aller depuis celle-ci : la recommandée si elle est plus récente, sinon la dernière. `None` : il n'y a pas mieux, ou personne ne le dit.
    pub fn newer(&self, kind: Kind, version: &str) -> Option<(Mark, &str)> {
        let ours = numbers(version)?;
        [Mark::Recommended, Mark::Latest].into_iter().find_map(|m| Some((m, self.marked(kind, m).filter(|v| numbers(v) > Some(ours))?)))
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

fn entry(kind: Kind, version: &str, state: &str, date: &str, reason: Reason) -> Result<Entry, String> {
    let target = Target::parse(kind, version)?;
    if !is_date(date) {
        return Err(format!("{version} : date « {date} » illisible (AAAA-MM-JJ)"));
    }
    if reason.fr.trim().is_empty() || reason.en.trim().is_empty() {
        return Err(format!("{version} : la raison manque, en français et en anglais"));
    }
    let status = match state {
        "deprecated" => Status::Deprecated { until: date.to_owned(), reason },
        "retired" => Status::Retired { since: date.to_owned(), reason },
        _ => return Err(format!("{version} : état « {state} » inconnu (deprecated, retired)")),
    };
    Ok(Entry { kind, target, status })
}

/// Lit le contenu signé. Une ligne d'un genre ou d'un état inconnus (une liste plus récente) est passée.
pub fn parse(content: &str) -> Result<List, String> {
    let v: Value = serde_json::from_str(content).map_err(|_| "liste des versions illisible".to_owned())?;
    if v.get("format").and_then(Value::as_u64) != Some(FORMAT) {
        return Err("format de la liste des versions inconnu".into());
    }
    if v.get("application").and_then(Value::as_str) != Some(APPLICATION) {
        return Err("liste des versions d'une autre application".into());
    }
    let (mut entries, mut marks) = (Vec::new(), Vec::new());
    for e in v.get("entries").and_then(Value::as_array).ok_or("liste des versions sans lignes")? {
        let s = |k: &str| e.get(k).and_then(Value::as_str).unwrap_or("");
        let Some(kind) = Kind::parse(s("kind")) else { continue };
        if let Some(mark) = Mark::parse(s("state")).filter(|_| numbers(s("version")).is_some()) {
            marks.push((kind, mark, s("version").to_owned()));
        }
        if !matches!(s("state"), "deprecated" | "retired") {
            continue;
        }
        let r = |k: &str| e.get("reason").and_then(|r| r.get(k)).and_then(Value::as_str).unwrap_or("").to_owned();
        entries.push(entry(kind, s("version"), s("state"), s("date"), Reason { fr: r("fr"), en: r("en") })?);
    }
    Ok(List { entries, marks })
}

fn from_hex<const N: usize>(t: &str) -> Option<[u8; N]> {
    let t = t.trim();
    if t.len() != 2 * N {
        return None;
    }
    let mut out = [0u8; N];
    for (k, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(t.get(2 * k..2 * k + 2)?, 16).ok()?;
    }
    Some(out)
}

/// Ouvre l'enveloppe (`{"format":1,"key","content","signature"}`, celle du manifeste) : la signature d'abord.
pub fn open(envelope: &[u8], key: &[u8; 32]) -> Result<List, String> {
    let v: Value = serde_json::from_slice(envelope).map_err(|_| "enveloppe illisible".to_owned())?;
    let content = v.get("content").and_then(Value::as_str).ok_or("enveloppe sans contenu")?;
    let sig = v.get("signature").and_then(Value::as_str).and_then(from_hex::<64>).ok_or("signature illisible")?;
    let key = VerifyingKey::from_bytes(key).map_err(|_| "clé publique fausse".to_owned())?;
    key.verify_strict(content.as_bytes(), &Signature::from_bytes(&sig))
        .map_err(|_| "signature fausse : liste des versions refusée".to_owned())?;
    parse(content)
}

/// Le contenu à signer, depuis `versions.tsv` : genre (`game`, `launcher`, `server`), version (`dev`, `0.3.17`,
/// `<0.3.10`), état (`deprecated`, `retired`), date (le retrait prévu, ou fait), raison en français, raison en
/// anglais. Sans date ni raison : `latest`, la dernière sortie du lanceur ou du serveur, et `recommended`, la seule version du serveur que nous conseillons. `#` commente. Une ligne fausse arrête
/// tout : rien ne part à moitié.
pub fn content_from_tsv(tsv: &str, published_at: &str) -> Result<String, String> {
    let mut list = Vec::new();
    for (n, line) in tsv.lines().enumerate() {
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let c: Vec<&str> = line.split('\t').map(str::trim).collect();
        if c.len() != 6 {
            return Err(format!("ligne {} : six colonnes attendues, {} lues", n + 1, c.len()));
        }
        let kind = Kind::parse(c[0]).ok_or(format!("ligne {} : genre « {} » inconnu (game, launcher, server)", n + 1, c[0]))?;
        if let Some(mark) = Mark::parse(c[2]) {
            if kind == Kind::Game || numbers(c[1]).is_none() {
                return Err(format!("ligne {} : « {} » veut une version du lanceur ou du serveur, comme 0.8.1", n + 1, mark.name()));
            }
            // Le joueur, lui, choisit entre stable et expérimentale. Deux lignes : la plus récente l'emporterait sans le dire.
            if mark == Mark::Recommended && (kind != Kind::Server || list.iter().any(|l: &Value| l["state"] == mark.name())) {
                return Err(format!("ligne {} : une seule version recommandée, et du serveur", n + 1));
            }
            list.push(json!({"kind": kind.name(), "version": c[1], "state": mark.name()}));
            continue;
        }
        let e = entry(kind, c[1], c[2], c[3], Reason { fr: c[4].to_owned(), en: c[5].to_owned() })
            .map_err(|e| format!("ligne {} : {e}", n + 1))?;
        list.push(json!({"kind": kind.name(), "version": e.target.text(), "state": c[2], "date": c[3], "reason": {"fr": c[4], "en": c[5]}}));
    }
    let content = json!({"format": FORMAT, "application": APPLICATION, "published_at": published_at, "entries": list});
    serde_json::to_string_pretty(&content).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    const TSV: &str = "# genre\tversion\tétat\tdate\tfr\ten\n\
        game\tdev\tdeprecated\t2027-02-01\tRemplacée par la version PC.\tReplaced by the PC version.\n\
        launcher\t<0.3.10\tretired\t2026-12-21\tTrop ancienne.\tToo old.\n\
        server\t0.3.12\tdeprecated\t2027-01-15\tUn défaut du réseau.\tA network fault.\n\
        server\t0.3.12\tretired\t2027-01-15\tUn défaut du réseau.\tA network fault.\n";

    /// Chaque programme y ajoute « / » et un chemin : ni barre à la fin, ni autre chose que https.
    #[test]
    fn the_address_takes_a_path() {
        let name = CDN.strip_prefix("https://").expect("https");
        assert!(name.contains('.') && !name.ends_with('/') && !name.contains(char::is_whitespace), "{CDN}");
    }

    fn envelope(content: &str, key: &SigningKey) -> Vec<u8> {
        let sig = key.sign(content.as_bytes()).to_bytes();
        let hex: String = sig.iter().map(|b| format!("{b:02x}")).collect();
        serde_json::to_vec(&json!({"format": 1, "key": "00000000", "content": content, "signature": hex})).unwrap()
    }

    #[test]
    fn a_signed_list_says_each_version_status() {
        let key = SigningKey::from_bytes(&[7; 32]);
        let content = content_from_tsv(TSV, "0").unwrap();
        let list = open(&envelope(&content, &key), &key.verifying_key().to_bytes()).unwrap();
        assert_eq!(list.len(), 4);
        let Status::Deprecated { until, reason } = list.status(Kind::Game, "dev") else { panic!() };
        assert_eq!((until.as_str(), reason.text("fr-FR"), reason.text("en")), ("2027-02-01", "Remplacée par la version PC.", "Replaced by the PC version."));
        assert!(matches!(list.status(Kind::Launcher, "0.3.9"), Status::Retired { .. }));
        assert!(matches!(list.status(Kind::Launcher, "0.2.40"), Status::Retired { .. }));
        assert_eq!(list.status(Kind::Launcher, "0.3.10"), Status::Accepted);
        // Retirée l'emporte sur dépréciée ; une autre sorte n'est pas visée.
        assert!(matches!(list.status(Kind::Server, "0.3.12"), Status::Retired { .. }));
        assert_eq!(list.status(Kind::Launcher, "0.3.12"), Status::Accepted);
        assert_eq!(list.status(Kind::Game, "pc-1"), Status::Accepted);
    }

    #[test]
    fn a_list_signed_by_another_key_or_changed_is_refused() {
        let key = SigningKey::from_bytes(&[7; 32]);
        let other = SigningKey::from_bytes(&[8; 32]);
        let content = content_from_tsv(TSV, "0").unwrap();
        assert!(open(&envelope(&content, &other), &key.verifying_key().to_bytes()).is_err());
        let mut changed = envelope(&content, &key);
        let at = changed.windows(7).position(|w| w == b"retired").unwrap();
        changed[at..at + 7].copy_from_slice(b"retireD");
        assert!(open(&changed, &key.verifying_key().to_bytes()).is_err());
        assert!(open(b"{}", &PUBLIC_KEY).is_err());
    }

    #[test]
    fn a_wrong_line_stops_the_signing() {
        for bad in [
            "game\t<dev\tretired\t2026-12-21\ta\tb",
            "launcher\tdev\tretired\t2026-12-21\ta\tb",
            "server\t0.3.1\tgone\t2026-12-21\ta\tb",
            "server\t0.3.1\tretired\t21/12/2026\ta\tb",
            "server\t0.3.1\tretired\t2026-12-21\t\tb",
            "client\t0.3.1\tretired\t2026-12-21\ta\tb",
            "server\t0.3.1\tretired\t2026-12-21\ta",
            "game\tdev\tlatest\t\t\t",
            "server\t<0.3.1\tlatest\t\t\t",
        ] {
            assert!(content_from_tsv(bad, "0").is_err(), "{bad}");
        }
        assert_eq!(parse(&content_from_tsv("# rien\n", "0").unwrap()).unwrap(), List::default());
    }

    #[test]
    fn a_newer_list_keeps_what_it_knows() {
        let content = r#"{"format":1,"application":"Macca","entries":[
            {"kind":"engine","version":"x","state":"retired","date":"2026-12-21","reason":{"fr":"a","en":"b"}},
            {"kind":"server","version":"0.3.1","state":"paused","date":"2026-12-21","reason":{"fr":"a","en":"b"}},
            {"kind":"server","version":"0.3.2","state":"retired","date":"2026-12-21","reason":{"fr":"a","en":"b"}}]}"#;
        let list = parse(content).unwrap();
        assert_eq!(list.len(), 1);
        assert!(matches!(list.status(Kind::Server, "v0.3.2"), Status::Retired { .. }));
    }

    /// Dite pour chaque programme à part, elle ne retire rien à personne ; et personne n'a rien à apprendre de sa propre version.
    #[test]
    fn a_newer_version_is_told() {
        let list = parse(&content_from_tsv("server\t0.8.1\tlatest\t\t\t\nserver\t0.10.0\tlatest\t\t\t\nlauncher\t0.8.2\tlatest\t\t\t\n", "0").unwrap()).unwrap();
        assert_eq!(["0.8.0", "0.9.9", "0.10.0", "0.11.0", "dev"].map(|v| list.newer(Kind::Server, v)), [Some((Mark::Latest, "0.10.0")), Some((Mark::Latest, "0.10.0")), None, None, None]);
        assert_eq!((list.newer(Kind::Launcher, "0.8.0"), list.newer(Kind::Game, "0.1.0")), (Some((Mark::Latest, "0.8.2")), None));
        assert!(list.is_empty() && list.status(Kind::Server, "0.8.0") == Status::Accepted);
        // Retirée depuis : c'est la dernière bonne qui s'annonce.
        let list = parse(&content_from_tsv("server\t0.8.1\tlatest\t\t\t\nserver\t0.8.2\tlatest\t\t\t\nserver\t0.8.2\tretired\t2026-12-28\tUn défaut.\tA fault.\n", "0").unwrap()).unwrap();
        assert_eq!((list.newer(Kind::Server, "0.8.0"), list.mark(Kind::Server, "0.8.2")), (Some((Mark::Latest, "0.8.1")), None));
    }

    /// Une recommandée s'annonce avant la dernière ; qui l'a déjà apprend quand même que la suivante est sortie. Un lanceur ou un serveur d'avant la 0.8.2 passe sa ligne.
    #[test]
    fn a_recommended_version_comes_first() {
        let list = parse(&content_from_tsv("server\t0.8.2\trecommended\t\t\t\nserver\t0.8.4\tlatest\t\t\t\n", "0").unwrap()).unwrap();
        let (recommended, latest) = (Some((Mark::Recommended, "0.8.2")), Some((Mark::Latest, "0.8.4")));
        assert_eq!(["0.8.0", "0.8.2", "0.8.3", "0.8.4"].map(|v| list.newer(Kind::Server, v)), [recommended, latest, latest, None]);
        assert_eq!(["0.8.0", "0.8.2", "0.8.3", "0.8.4", "dev"].map(|v| list.mark(Kind::Server, v)), [None, Some(Mark::Recommended), None, Some(Mark::Latest), None]);
        let both = parse(&content_from_tsv("server\t0.8.4\tlatest\t\t\t\nserver\t0.8.4\trecommended\t\t\t\n", "0").unwrap()).unwrap();
        assert_eq!((both.newer(Kind::Server, "0.8.0"), both.mark(Kind::Server, "0.8.4")), (Some((Mark::Recommended, "0.8.4")), Some(Mark::Recommended)));
        assert_eq!((both.marked(Kind::Server, Mark::Recommended), both.marked(Kind::Launcher, Mark::Recommended)), (Some("0.8.4"), None));
        for wrong in ["game\tdev\trecommended\t\t\t", "launcher\t0.8.4\trecommended\t\t\t", "server\t0.8.2\trecommended\t\t\t\nserver\t0.8.4\trecommended\t\t\t"] {
            assert!(content_from_tsv(wrong, "0").is_err(), "{wrong}");
        }
        // Retirée depuis, elle ne se recommande plus : la dernière s'annonce.
        let gone = "server\t0.8.2\trecommended\t\t\t\nserver\t0.8.2\tretired\t2026-12-28\tUn défaut.\tA fault.\nserver\t0.8.4\tlatest\t\t\t\n";
        let list = parse(&content_from_tsv(gone, "0").unwrap()).unwrap();
        assert_eq!((list.marked(Kind::Server, Mark::Recommended), list.newer(Kind::Server, "0.8.0")), (None, latest));
    }

    #[test]
    fn versions_compare_by_their_numbers() {
        assert_eq!(numbers("0.3.17"), Some([0, 3, 17]));
        assert_eq!(numbers("v1.2"), Some([1, 2, 0]));
        assert_eq!(numbers("0.3.17-dev"), Some([0, 3, 17]));
        assert_eq!(numbers("dev"), None);
        assert_eq!(numbers("1.2.3.4"), None);
        assert!(Target::Before([0, 3, 10]).covers("0.3.9"));
        assert!(!Target::Before([0, 3, 10]).covers("0.10.0"));
        assert!(is_date("2027-01-15") && !is_date("2027-13-01") && !is_date("2027-1-15"));
    }
}
