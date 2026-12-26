//! `--console` : la console web d'un serveur, de loin (`docs/contracts/console.md`). La page est celle que porte ce programme ; du serveur ne viennent que des lignes de JSON ([`ConsoleLink`]). Coupé, le tunnel se rouvre
//! seul quand la page redemande.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use macca_console::{Door, Far, News, Reply, Site};
use macca_network::{ConsoleLines, ConsoleLink, ConsoleRefusal, PublicKey};
use serde_json::{Value, json};

/// Le serveur demande un droit au fil de ses scripts, puis agit.
const PATIENCE: Duration = Duration::from_secs(15);
/// Plus aucune page depuis ce temps : le tunnel se ferme, et rend sa place chez le serveur.
const ALONE: Duration = Duration::from_secs(120);
/// Refusée, la page a le temps de le lire.
const REFUSED: Duration = Duration::from_secs(5);
/// Le serveur dit un mot toutes les cinq secondes au moins : passé ce temps, le fil est mort sans l'avoir dit.
const SILENCE: Duration = Duration::from_secs(45);
/// Les nouvelles données d'un coup à la page.
const TOGETHER: usize = 256;

/// Ouvre un tunnel vers ce serveur, ou dit pourquoi non.
pub type Reach = Box<dyn Fn() -> Result<ConsoleLink, ConsoleRefusal> + Send + Sync>;

struct Held {
    link: Option<Arc<ConsoleLink>>,
    /// La dernière fois qu'il n'a pas pu se rouvrir, et ce que la page en sait.
    failed: Option<(Instant, Reply)>,
}

struct Inside {
    reach: Reach,
    held: Mutex<Held>,
    pages: AtomicUsize,
    /// La dernière fois qu'une page a demandé quelque chose, ou s'est fermée.
    seen: Mutex<Instant>,
    /// Le serveur ne laisse plus regarder : ce tunnel finit, le prochain repartira de zéro, avec un mot de passe s'il le faut.
    refused: AtomicBool,
}

/// Le tunnel d'une page, partagé avec le petit serveur qui la donne.
#[derive(Clone)]
pub struct Tunnel(Arc<Inside>);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Tunnel {
    pub fn open(reach: Reach) -> Result<Tunnel, ConsoleRefusal> {
        let held = Mutex::new(Held { link: Some(Arc::new(reach()?)), failed: None });
        Ok(Tunnel(Arc::new(Inside { reach, held, pages: AtomicUsize::new(0), seen: Mutex::new(Instant::now()), refused: AtomicBool::new(false) })))
    }

    /// Une page est là, ou va revenir.
    pub fn seen(&self) {
        *lock(&self.0.seen) = Instant::now();
    }

    /// Le tunnel ouvert ; coupé, il se rouvre. Le serveur revenu dit alors lui-même si l'on entre encore.
    fn link(&self) -> Result<Arc<ConsoleLink>, Reply> {
        let asked = Instant::now();
        let mut held = lock(&self.0.held);
        if let Some(link) = held.link.as_ref().filter(|l| l.over().is_none()) {
            return Ok(link.clone());
        }
        // Une autre page a essayé pendant que celle-ci attendait : la réponse vaut pour les deux.
        if let Some((_, why)) = held.failed.filter(|(at, _)| *at > asked) {
            return Err(why);
        }
        held.link = None;
        match (self.0.reach)() {
            Ok(link) => Ok(held.link.insert(Arc::new(link)).clone()),
            Err(e) => {
                let why = match e {
                    ConsoleRefusal::Closed | ConsoleRefusal::Key(_) => Reply::Refused,
                    ConsoleRefusal::Full | ConsoleRefusal::Silent(_) => Reply::NotNow,
                };
                held.failed = Some((Instant::now(), why));
                Err(why)
            }
        }
    }

    /// Une demande qui n'a qu'une ligne de réponse. Elle ne rouvre pas le tunnel : elle partirait bien après le clic.
    fn one(&self, asked: &Value) -> Option<Value> {
        self.seen();
        let link = self.0.held.try_lock().ok()?.link.clone().filter(|l| l.over().is_none())?;
        let said = link.ask(&asked.to_string())?.next(PATIENCE)??;
        serde_json::from_str(&said).ok()
    }

    fn look(&self) -> Result<Box<dyn News>, Reply> {
        let mut lines = self.link()?.ask(&json!({ "do": "stream" }).to_string()).ok_or(Reply::NotNow)?;
        // Sa première ligne dit ce que l'on peut y faire, ou que l'on n'y a plus droit.
        let first = lines.next(PATIENCE).flatten().ok_or(Reply::NotNow)?;
        match serde_json::from_str::<Value>(&first).ok().as_ref().map(reply) {
            Some(None) => {}
            Some(Some(refusal)) => return Err(refusal),
            None => return Err(Reply::NotNow),
        }
        self.0.pages.fetch_add(1, Relaxed);
        Ok(Box::new(Wire { first: Some(first.into()), lines, heard: Instant::now(), coming: 0, inside: self.0.clone() }))
    }

    /// Plus personne ne regarde depuis longtemps, ou n'en a plus le droit.
    pub fn over(&self) -> bool {
        let quiet = lock(&self.0.seen).elapsed();
        self.0.pages.load(Relaxed) == 0 && quiet > if self.0.refused.load(Relaxed) { REFUSED } else { ALONE }
    }

    /// Le serveur l'apprend aussitôt, et rend la place.
    pub fn leave(&self) {
        if let Ok(mut held) = self.0.held.try_lock() {
            held.link = None;
        }
    }
}

fn reply(said: &Value) -> Option<Reply> {
    match said.get("reply")?.as_str()? {
        "done" => Some(Reply::Done),
        "wrong" => Some(Reply::Wrong),
        "refused" => Some(Reply::Refused),
        // Un mot d'une version que l'on ne connaît pas : rien n'est promis.
        _ => Some(Reply::NotNow),
    }
}

impl Far for Tunnel {
    fn watch(&self) -> Result<Box<dyn News>, Reply> {
        // Une page qui attend le retour de son serveur redemande sans cesse : elle est là.
        self.seen();
        let news = self.look();
        self.0.refused.store(matches!(news, Err(Reply::Refused)), Relaxed);
        news
    }

    fn ask(&self, what: &Value) -> Reply {
        self.one(what).as_ref().and_then(reply).unwrap_or(Reply::NotNow)
    }

    fn find(&self, what: &Value) -> Option<Value> {
        self.one(what)?.get("found").filter(|found| !found.is_null()).cloned()
    }

    fn report(&self, name: &str) -> Option<Vec<u8>> {
        Some(self.one(&json!({ "do": "report", "name": name }))?.get("report")?.as_str()?.as_bytes().to_vec())
    }
}

/// Le fil des nouvelles, tel que le serveur l'envoie.
struct Wire {
    first: Option<Arc<str>>,
    lines: ConsoleLines,
    /// Le dernier signe du serveur, et ce qui était déjà là d'une longue ligne.
    heard: Instant,
    coming: usize,
    inside: Arc<Inside>,
}

impl Drop for Wire {
    fn drop(&mut self) {
        *lock(&self.inside.seen) = Instant::now();
        self.inside.pages.fetch_sub(1, Relaxed);
    }
}

impl News for Wire {
    fn next(&mut self, patience: Duration) -> Option<Vec<Arc<str>>> {
        let mut all: Vec<Arc<str>> = self.first.take().into_iter().collect();
        let end = Instant::now() + patience;
        while all.len() < TOGETHER {
            // Tout ce qui est là, d'un coup ; sans rien, on attend.
            let wait = if all.is_empty() { end.saturating_duration_since(Instant::now()) } else { Duration::ZERO };
            let next = self.lines.next(wait);
            if matches!(next, Some(Some(_))) || self.lines.coming() != self.coming {
                (self.heard, self.coming) = (Instant::now(), self.lines.coming());
            }
            match next {
                // Il est toujours là, et n'a rien à dire.
                Some(Some(line)) if line.is_empty() => {}
                Some(Some(line)) if serde_json::from_str::<serde::de::IgnoredAny>(&line).is_ok() => all.push(line.into()),
                // Ce n'est pas de notre protocole : la page ne le lira pas.
                Some(Some(_)) => return None,
                Some(None) if self.heard.elapsed() > SILENCE => return None,
                Some(None) => return Some(all),
                None => return (!all.is_empty()).then_some(all),
            }
        }
        Some(all)
    }
}

/// La page d'un tunnel, sur cette machine.
pub struct Page {
    door: Arc<Door>,
    at: String,
}

impl Page {
    /// Son adresse, avec un lien qui ne sert qu'une fois.
    pub fn open(&self) -> Result<String, String> {
        Ok(format!("{}#key-{}", self.at, self.door.give()?))
    }
}

pub fn serve(tunnel: Tunnel, key: &PublicKey) -> Result<Page, String> {
    let listeners = macca_console::listen_by_name().map_err(|e| e.to_string())?;
    let port = listeners[0].local_addr().map_err(|e| e.to_string())?.port();
    let door = Arc::new(Door::afar()?);
    // Le nom sous lequel le navigateur voit cette console : un par serveur, pour que la page de l'un ne lise jamais le jeton de l'autre.
    let name = format!("s{}.localhost", &key.to_string()[..16]);
    let page = Page { door: door.clone(), at: format!("http://{name}:{port}/") };
    macca_console::serve(Site { door, names: vec![name], far: Box::new(tunnel) }, listeners).map_err(|e| e.to_string())?;
    Ok(page)
}
