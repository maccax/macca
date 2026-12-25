//! L'entrée de la console web : un lien qui ne sert qu'une fois, donné à qui est sur la machine du serveur, contre un jeton de session. Sur le disque, seulement la preuve d'être sur la machine
//! (`data\console.key`), refaite à chaque démarrage ; les liens et les jetons vivent en mémoire.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

pub const FILE: &str = "console.key";
const LINK_LIFE: Duration = Duration::from_secs(5 * 60);
/// Compté depuis la dernière fois que la page s'en est servie : ouverte, elle ne le perd pas.
const SESSION_LIFE: Duration = Duration::from_secs(12 * 3600);
/// Au-delà, celui qui finit le premier s'en va.
const KEPT: usize = 64;

/// 256 bits au hasard.
fn random() -> Result<String, String> {
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed).map_err(|e| e.to_string())?;
    Ok(seed.iter().map(|b| format!("{b:02x}")).collect())
}

/// Comparés en entier : le temps de la réponse ne dit pas combien de lettres sont justes.
pub fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |all, (a, b)| all | (a ^ b)) == 0
}

/// Des mots de passe au hasard, chacun avec sa fin.
#[derive(Default)]
struct Passes(Mutex<Vec<(String, Instant)>>);

impl Passes {
    fn still_good(&self, now: Instant) -> MutexGuard<'_, Vec<(String, Instant)>> {
        let mut all = self.0.lock().unwrap_or_else(|e| e.into_inner());
        all.retain(|(_, until)| *until > now);
        all
    }

    fn give(&self, life: Duration, now: Instant) -> Result<String, String> {
        let text = random()?;
        let mut all = self.still_good(now);
        if all.len() >= KEPT
            && let Some(at) = (0..all.len()).min_by_key(|i| all[*i].1)
        {
            all.swap_remove(at);
        }
        all.push((text.clone(), now + life));
        Ok(text)
    }
}

pub struct Door {
    machine: String,
    links: Passes,
    sessions: Passes,
}

impl Door {
    /// Une preuve neuve à chaque démarrage : celle d'avant ne vaut plus rien. Le port de la page va avec elle : il peut n'être que sur la ligne de commande.
    pub fn new(data: &Path, port: u16) -> Result<Door, String> {
        let door = Door { machine: random()?, links: Passes::default(), sessions: Passes::default() };
        let path = data.join(FILE);
        write_private(&path, &format!("{port} {}", door.machine)).map_err(|e| format!("{} : {e}", path.display()))?;
        Ok(door)
    }

    /// De loin, personne n'est sur la machine du serveur : ses liens se donnent à qui tient le tunnel ([`Door::give`]).
    pub fn afar() -> Result<Door, String> {
        Ok(Door { machine: random()?, links: Passes::default(), sessions: Passes::default() })
    }

    pub fn give(&self) -> Result<String, String> {
        self.links.give(LINK_LIFE, Instant::now())
    }

    /// Qui lit `console.key` est sur la machine, avec le compte du serveur : un lien pour lui.
    pub fn link(&self, machine: &str, now: Instant) -> Option<String> {
        same(&self.machine, machine.trim()).then(|| self.links.give(LINK_LIFE, now).ok())?
    }

    /// Le lien contre un jeton. Il ne sert qu'une fois.
    pub fn enter(&self, link: &str, now: Instant) -> Option<String> {
        let mut links = self.links.still_good(now);
        let at = links.iter().position(|(l, _)| same(l, link))?;
        links.remove(at);
        drop(links);
        self.sessions.give(SESSION_LIFE, now).ok()
    }

    /// Un jeton encore bon ; s'en servir le prolonge.
    pub fn known(&self, token: &str, now: Instant) -> bool {
        let mut all = self.sessions.still_good(now);
        let Some((_, until)) = all.iter_mut().find(|(t, _)| same(t, token)) else { return false };
        *until = now + SESSION_LIFE;
        true
    }
}

/// Le port et la preuve qu'a laissés [`Door::new`], pour qui est sur la machine, avec le compte du serveur.
pub fn left_by_the_door(data: &Path) -> std::io::Result<(u16, String)> {
    let text = std::fs::read_to_string(data.join(FILE))?;
    let read = || Some((text.split_once(' ')?.0.parse().ok()?, text.split_once(' ')?.1.trim().to_owned()));
    read().ok_or_else(|| std::io::ErrorKind::InvalidData.into())
}

/// Lisible par le seul compte du serveur sous Linux ; sous Windows, par qui lit déjà `secrets.cfg` et la clé du serveur, dans le même dossier.
fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    // Celui d'avant garderait ses droits : un fichier neuf à chaque fois.
    let _ = std::fs::remove_file(path);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)?.write_all(text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_opens_once_and_a_session_lasts_half_a_day() {
        let folder = tempfile::tempdir().unwrap();
        assert!(left_by_the_door(folder.path()).is_err(), "personne n'a ouvert");
        let door = Door::new(folder.path(), 40120).unwrap();
        let (port, machine) = left_by_the_door(folder.path()).unwrap();
        let now = Instant::now();
        assert_eq!(port, 40120);
        assert!(door.link("0000", now).is_none() && door.link("", now).is_none(), "il faut être sur la machine");
        let link = door.link(&format!("{machine}\r\n"), now).unwrap();
        assert!(!door.known(&link, now), "un lien n'est pas un jeton");
        let token = door.enter(&link, now).unwrap();
        assert!(door.enter(&link, now).is_none(), "une seule fois");
        let hours = |n: u64| now + Duration::from_secs(n * 3600);
        assert!(!door.known("", now) && door.known(&token, hours(11)) && door.known(&token, hours(22)), "une page ouverte le garde");
        assert!(!door.known(&token, hours(34)), "douze heures sans elle");
        let late = door.link(&machine, now).unwrap();
        assert!(door.enter(&late, now + LINK_LIFE).is_none(), "cinq minutes");
        Door::new(folder.path(), 40121).unwrap();
        let next = left_by_the_door(folder.path()).unwrap();
        assert!(next.0 == 40121 && next.1 != machine, "une preuve neuve à chaque démarrage");
    }

    #[test]
    fn from_afar_only_the_tunnel_gives_links() {
        let door = Door::afar().unwrap();
        let (link, now) = (door.give().unwrap(), Instant::now());
        assert!(door.link("", now).is_none() && door.link(&link, now).is_none());
        assert!(door.enter(&link, now).is_some() && door.enter(&link, now).is_none());
        assert!(door.enter(&door.give().unwrap(), now).is_some(), "la page redemandée");
    }

    #[test]
    fn passes_do_not_pile_up() {
        let (passes, now) = (Passes::default(), Instant::now());
        let (first, soon) = (passes.give(2 * LINK_LIFE, now).unwrap(), passes.give(LINK_LIFE / 2, now).unwrap());
        (0..KEPT - 1).for_each(|_| drop(passes.give(LINK_LIFE, now)));
        let all = passes.still_good(now);
        assert!(all.len() == KEPT && all.iter().any(|(t, _)| *t == first) && all.iter().all(|(t, _)| *t != soon), "celui qui finissait le premier");
    }
}
