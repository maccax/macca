//! La liste de droits du serveur (`add_ace`, `add_principal` et leurs `remove_`) : un objet
//! hérite de ses parents jusqu'à la racine `""`, un principal des siens, `builtin.everyone` est toujours compris, et un
//! seul `deny` l'emporte sur tout. Un joueur ne change jamais un principal qu'il porte.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::path::PathBuf;

/// Ce que chaque fichier de réglages donne, sous son chemin.
pub type Given = BTreeMap<PathBuf, Vec<Directive>>;

/// Le principal que tout le monde porte.
pub const WORLD_ALL: &str = "builtin.everyone";

/// Porté par une ressource (`add_principal resource.garage builtin.limited`) : elle n'a que ce qu'on lui accorde.
pub const LIMITED: &str = "builtin.limited";

/// Un nom de principal ou d'objet, au plus, en octets.
pub const MAX_NAME: usize = 256;

/// Les entrées de la liste, au plus : autant d'ACE, autant de liens entre principaux.
pub const MAX_INPUTS: usize = 65_536;

/// Les principaux parcourus par un contrôle, au plus : au-delà, le contrôle refuse.
const MAX_WALKED: usize = 1_024;

/// Ce que la liste dit d'un objet pour des principaux.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Aucune entrée n'en parle.
    Nothing,
    /// Au moins un `allow`, aucun `deny`.
    Allowed,
    /// Au moins un `deny` ; ou le contrôle n'a pas pu tout parcourir.
    Refuse,
}

/// Ce qu'un principal a pour un objet : les deux peuvent être posés, le refus l'emporte.
#[derive(Clone, Copy, Debug, Default)]
struct Kinds {
    allowed: bool,
    refusal: bool,
}

impl Kinds {
    /// Les entrées de ce couple, en lignes de cfg, le refus d'abord.
    fn lines(self, principal: &str, object: &str) -> impl Iterator<Item = String> {
        let line = |allowed| Directive::Ace { principal: principal.to_owned(), object: object.to_owned(), allowed, remove: false }.to_string();
        [self.refusal.then(|| line(false)), self.allowed.then(|| line(true))].into_iter().flatten()
    }
}

/// Une ligne qui change la liste, venue d'un cfg ou d'une console.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Directive {
    /// `add_ace` ou `remove_ace` ; l'objet est déjà en minuscules.
    Ace { principal: String, object: String, allowed: bool, remove: bool },
    /// `add_principal` ou `remove_principal`.
    Principal { child: String, parent: String, remove: bool },
}

impl Directive {
    /// La directive que portent ces mots (une ligne déjà découpée) : `None` si la ligne n'est pas une des quatre
    /// commandes, une erreur si ses mots ne vont pas.
    pub fn read(words: &[String]) -> Option<Result<Directive, String>> {
        let command = words.first()?.to_ascii_lowercase();
        let (ace, remove) = match command.as_str() {
            "add_ace" => (true, false),
            "remove_ace" => (true, true),
            "add_principal" => (false, false),
            "remove_principal" => (false, true),
            _ => return None,
        };
        Some(if ace { read_ace(&command, &words[1..], remove) } else { read_link(&command, &words[1..], remove) })
    }

    /// La commande qui la porte : le droit qu'il faut à un joueur est `command.<command>`.
    pub fn command(&self) -> &'static str {
        match self {
            Directive::Ace { remove: false, .. } => "add_ace",
            Directive::Ace { remove: true, .. } => "remove_ace",
            Directive::Principal { remove: false, .. } => "add_principal",
            Directive::Principal { remove: true, .. } => "remove_principal",
        }
    }

    /// La ligne qui la défait ; `None` : elle retire déjà.
    fn undone(&self) -> Option<Directive> {
        match self.clone() {
            Directive::Ace { principal, object, allowed, remove: false } => Some(Directive::Ace { principal, object, allowed, remove: true }),
            Directive::Principal { child, parent, remove: false } => Some(Directive::Principal { child, parent, remove: true }),
            _ => None,
        }
    }

    /// Le principal dont elle change les droits : celui d'une ACE, l'enfant d'un lien.
    pub fn principal(&self) -> &str {
        match self {
            Directive::Ace { principal, .. } => principal,
            Directive::Principal { child, .. } => child,
        }
    }
}

impl fmt::Display for Directive {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Directive::Ace { principal, object, allowed, .. } => {
                let object = if object.is_empty() { "\"\"" } else { object };
                write!(f, "{} {principal} {object} {}", self.command(), if *allowed { "allow" } else { "deny" })
            }
            Directive::Principal { child, parent, .. } => write!(f, "{} {child} {parent}", self.command()),
        }
    }
}

fn read_ace(command: &str, words: &[String], remove: bool) -> Result<Directive, String> {
    let [principal, object, kind] = words else {
        return Err(format!("{command}: expected <principal> <object> allow|deny"));
    };
    let allowed = match kind.to_ascii_lowercase().as_str() {
        "allow" => true,
        "deny" => false,
        _ => return Err(format!("{command}: expected allow or deny, got '{}'", short(kind))),
    };
    verify_name(command, "principal", principal, false)?;
    verify_name(command, "object", object, true)?;
    Ok(Directive::Ace { principal: principal.clone(), object: object.to_ascii_lowercase(), allowed, remove })
}

fn read_link(command: &str, words: &[String], remove: bool) -> Result<Directive, String> {
    let [child, parent] = words else {
        return Err(format!("{command}: expected <child principal> <parent principal>"));
    };
    verify_name(command, "principal", child, false)?;
    verify_name(command, "principal", parent, false)?;
    if child == parent {
        return Err(format!("{command}: a principal cannot inherit from itself ({child})"));
    }
    Ok(Directive::Principal { child: child.clone(), parent: parent.clone(), remove })
}

/// Un nom de principal ou d'objet : [`MAX_NAME`] octets au plus, sans blanc ni caractère de contrôle (il s'écrit au
/// journal). Seul un objet peut être vide : la racine.
fn verify_name(command: &str, what: &str, name: &str, allowed_empty: bool) -> Result<(), String> {
    if name.is_empty() && !allowed_empty {
        return Err(format!("{command}: the {what} is empty"));
    }
    if name.len() > MAX_NAME {
        return Err(format!("{command}: the {what} is longer than {MAX_NAME} bytes"));
    }
    if name.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(format!("{command}: the {what} '{}' contains a blank or a control character", short(name)));
    }
    Ok(())
}

/// Un mot pour un message : ses 64 premiers caractères, ceux de contrôle échappés.
fn short(word: &str) -> String {
    let mut s = String::new();
    for c in word.chars().take(64) {
        if c.is_control() {
            s.extend(c.escape_default());
        } else {
            s.push(c);
        }
    }
    if word.chars().nth(64).is_some() {
        s.push('…');
    }
    s
}

/// La liste de droits du serveur.
#[derive(Debug, Default)]
pub struct Rights {
    /// Par objet (en minuscules), puis par principal.
    aces: HashMap<String, HashMap<String, Kinds>>,
    /// Les couples (principal, objet) de `aces`.
    aces_count: usize,
    /// Par principal, ceux dont il hérite.
    parents: HashMap<String, Vec<String>>,
    links_count: usize,
    /// Une ligne a parlé d'une ressource : sans aucune, rien à chercher à chacun de leurs appels.
    about_resources: bool,
}

impl Rights {
    /// Les principaux que porte un joueur : `player.<source>`, puis `identifier.<identifier>` pour chacun de ses
    /// identifiants, dans leur ordre.
    pub fn player_principals(source: u32, identifiers: &[String]) -> Vec<String> {
        let mut principals = Vec::with_capacity(identifiers.len() + 1);
        principals.push(format!("player.{source}"));
        principals.extend(identifiers.iter().map(|i| format!("identifier.{i}")));
        principals
    }

    /// Applique une directive. Une erreur seulement quand la liste est pleine ; retirer ce qui n'y est pas ne fait
    /// rien.
    pub fn apply(&mut self, directive: &Directive) -> Result<(), String> {
        self.about_resources |= directive.principal().starts_with("resource.");
        match directive {
            Directive::Ace { principal, object, allowed, remove: false } => self.add_ace(principal, object, *allowed),
            Directive::Ace { principal, object, allowed, remove: true } => {
                self.remove_ace(principal, object, *allowed);
                Ok(())
            }
            Directive::Principal { child, parent, remove: false } => self.add_link(child, parent),
            Directive::Principal { child, parent, remove: true } => {
                self.remove_link(child, parent);
                Ok(())
            }
        }
    }

    /// Des fichiers relus : une ligne qu'un fichier ne donne plus est reprise, sauf si un autre la donne encore. `known` : ce que chacun donnait, mis à jour.
    /// Rend le nombre de lignes reprises.
    pub fn take_back(&mut self, known: &mut Given, read: &Given) -> usize {
        let mut before = Vec::new();
        for (file, lines) in read {
            before.extend(known.insert(file.clone(), lines.clone()).unwrap_or_default());
        }
        let mut taken = 0;
        for undone in before.iter().filter(|d| !known.values().flatten().any(|k| k == *d)).filter_map(Directive::undone) {
            taken += usize::from(self.apply(&undone).is_ok());
        }
        taken
    }

    fn add_ace(&mut self, principal: &str, object: &str, allowed: bool) -> Result<(), String> {
        let new = !self.aces.get(object).is_some_and(|t| t.contains_key(principal));
        if new && self.aces_count >= MAX_INPUTS {
            return Err(format!("add_ace: the permission list is full ({MAX_INPUTS} entries)"));
        }
        let kinds = self.aces.entry(object.to_owned()).or_default().entry(principal.to_owned()).or_default();
        if allowed {
            kinds.allowed = true;
        } else {
            kinds.refusal = true;
        }
        if new {
            self.aces_count += 1;
        }
        Ok(())
    }

    fn remove_ace(&mut self, principal: &str, object: &str, allowed: bool) {
        let Some(table) = self.aces.get_mut(object) else { return };
        let Some(kinds) = table.get_mut(principal) else { return };
        if allowed {
            kinds.allowed = false;
        } else {
            kinds.refusal = false;
        }
        if !kinds.allowed && !kinds.refusal {
            table.remove(principal);
            self.aces_count -= 1;
            if table.is_empty() {
                self.aces.remove(object);
            }
        }
    }

    fn add_link(&mut self, child: &str, parent: &str) -> Result<(), String> {
        if self.parents.get(child).is_some_and(|p| p.iter().any(|x| x == parent)) {
            return Ok(());
        }
        if self.links_count >= MAX_INPUTS {
            return Err(format!("add_principal: the permission list is full ({MAX_INPUTS} links)"));
        }
        self.parents.entry(child.to_owned()).or_default().push(parent.to_owned());
        self.links_count += 1;
        Ok(())
    }

    fn remove_link(&mut self, child: &str, parent: &str) {
        let Some(parents) = self.parents.get_mut(child) else { return };
        let before = parents.len();
        parents.retain(|p| p != parent);
        self.links_count -= before - parents.len();
        if parents.is_empty() {
            self.parents.remove(child);
        }
    }

    /// Ces principaux, `builtin.everyone` et tous ceux dont ils héritent ; `None` au-delà de [`MAX_WALKED`].
    fn extend<'a>(&'a self, principals: &'a [String]) -> Option<HashSet<&'a str>> {
        self.reach(principals.iter().map(String::as_str).chain([WORLD_ALL]).collect())
    }

    fn reach<'a>(&'a self, mut to_see: Vec<&'a str>) -> Option<HashSet<&'a str>> {
        let mut seen: HashSet<&'a str> = HashSet::new();
        while let Some(p) = to_see.pop() {
            if !seen.insert(p) {
                continue;
            }
            if seen.len() > MAX_WALKED {
                return None;
            }
            if let Some(parents) = self.parents.get(p) {
                to_see.extend(parents.iter().map(String::as_str));
            }
        }
        Some(seen)
    }

    /// Ce que la liste dit de `object` pour ces principaux (et ceux dont ils héritent, et `builtin.everyone`).
    pub fn judge(&self, principals: &[String], object: &str) -> Verdict {
        if self.aces.is_empty() {
            return Verdict::Nothing;
        }
        // Un objet plus long que tout ce qui peut être dans la liste : ses parents pourraient y être, mais un nom
        // démesuré ne s'examine pas (le contrôle reste borné).
        if object.len() > MAX_NAME {
            return Verdict::Refuse;
        }
        self.extend(principals).map_or(Verdict::Refuse, |seen| self.weigh(&seen, object))
    }

    /// Une ressource du serveur a-t-elle cet objet ? Tout lui est permis, sauf refus ; si elle porte [`LIMITED`], rien, sauf accord. `builtin.everyone` ne compte pas ici : il parle des joueurs.
    pub fn resource_may(&self, name: &str, object: &str) -> bool {
        if !self.about_resources {
            return true;
        }
        let principal = format!("resource.{name}");
        // Un nom démesuré ne s'examine pas : il n'est refusé qu'à celle dont la liste parle.
        if object.len() > MAX_NAME {
            return !self.parents.contains_key(&principal);
        }
        let Some(seen) = self.reach(vec![&principal]) else { return false };
        match self.weigh(&seen, object) {
            Verdict::Allowed => true,
            Verdict::Refuse => false,
            Verdict::Nothing => !seen.contains(LIMITED),
        }
    }

    fn weigh(&self, seen: &HashSet<&str>, object: &str) -> Verdict {
        let object = object.to_ascii_lowercase();
        let mut level = object.as_str();
        let mut allowed = false;
        loop {
            if let Some(table) = self.aces.get(level) {
                for p in seen {
                    if let Some(kinds) = table.get(*p) {
                        if kinds.refusal {
                            return Verdict::Refuse;
                        }
                        allowed |= kinds.allowed;
                    }
                }
            }
            if level.is_empty() {
                break;
            }
            level = level.rfind('.').map_or("", |i| &level[..i]);
        }
        if allowed { Verdict::Allowed } else { Verdict::Nothing }
    }

    /// Les entrées qui parlent de `object` pour ces principaux et leurs parents, les refus d'abord, en lignes de cfg.
    pub fn reasons(&self, principals: &[String], object: &str) -> Vec<String> {
        let Some(seen) = self.extend(principals) else { return Vec::new() };
        let object = object.to_ascii_lowercase();
        let (mut level, mut lines) = (object.as_str(), Vec::new());
        loop {
            let table = self.aces.get(level).into_iter().flatten().filter(|(p, _)| seen.contains(p.as_str()));
            lines.extend(table.flat_map(|(p, kinds)| kinds.lines(p, level)));
            if level.is_empty() {
                break;
            }
            level = level.rfind('.').map_or("", |i| &level[..i]);
        }
        lines.sort_unstable_by(|a, b| b.ends_with(" deny").cmp(&a.ends_with(" deny")).then_with(|| a.cmp(b)));
        lines
    }

    /// Les ACE, ou les liens entre principaux, en lignes de cfg triées ; avec `word`, celles où il se trouve.
    pub fn lines(&self, aces: bool, word: &str) -> Vec<String> {
        let mut lines: Vec<String> = if aces {
            self.aces.iter().flat_map(|(object, table)| table.iter().flat_map(move |(p, kinds)| kinds.lines(p, object))).collect()
        } else {
            let link = |child: &String, parent: &String| Directive::Principal { child: child.clone(), parent: parent.clone(), remove: false }.to_string();
            self.parents.iter().flat_map(|(child, parents)| parents.iter().map(move |parent| link(child, parent))).collect()
        };
        lines.retain(|l| l.contains(word));
        lines.sort_unstable();
        lines
    }

    /// Si ces principaux ont `object` : permis, et rien ne le refuse.
    pub fn allowed(&self, principals: &[String], object: &str) -> bool {
        self.judge(principals, object) == Verdict::Allowed
    }

    /// Si ces principaux portent `principal`, eux-mêmes ou par héritage (`builtin.everyone` compris). Au-delà du
    /// parcours permis : oui (un joueur ne change pas une entrée qu'on ne sait pas hors de ses propres droits).
    pub fn carries(&self, principals: &[String], principal: &str) -> bool {
        self.extend(principals).is_none_or(|seen| seen.contains(principal))
    }

    /// Le nombre d'ACE et de liens entre principaux.
    pub fn size(&self) -> (usize, usize) {
        (self.aces_count, self.links_count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(line: &str) -> Vec<String> {
        crate::scriptings::split(line, true)
    }

    /// Une liste faite de ces lignes de cfg.
    fn list(lines: &str) -> Rights {
        let mut d = Rights::default();
        for line in lines.lines().filter(|l| !l.trim().is_empty()) {
            let directive = Directive::read(&words(line)).expect("une directive").expect("une directive valable");
            d.apply(&directive).unwrap();
        }
        d
    }

    fn p(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| (*n).to_owned()).collect()
    }

    #[test]
    fn object_inherits_its_parents_then_root() {
        let d = list("add_ace group.admin command allow\nadd_ace group.dev command.restart allow\nadd_ace group.tout \"\" allow");
        let admin = p(&["group.admin"]);
        assert!(d.allowed(&admin, "command"));
        assert!(d.allowed(&admin, "command.restart"));
        assert!(d.allowed(&admin, "command.restart.sous"));
        // Un parent se compte par points : `command` ne donne ni `commander`, ni `commandx.y`.
        assert!(!d.allowed(&admin, "commander"));
        assert!(!d.allowed(&admin, "commandx.y"));
        assert!(!d.allowed(&admin, "vehicle.spawn"));
        // L'enfant ne donne pas le parent.
        let dev = p(&["group.dev"]);
        assert!(d.allowed(&dev, "command.restart") && !d.allowed(&dev, "command") && !d.allowed(&dev, "command.stop"));
        // La racine, l'objet vide, donne tout.
        let all = p(&["group.tout"]);
        assert!(d.allowed(&all, "command.restart") && d.allowed(&all, "n.importe.quoi") && d.allowed(&all, ""));
        // La casse d'un objet ne compte pas.
        assert!(d.allowed(&dev, "Command.RESTART"));
        assert_eq!(d.judge(&p(&["group.inconnu"]), "command"), Verdict::Nothing);
    }

    #[test]
    fn principal_inherits_its_parents() {
        let d = list(
            "add_principal identifier.ip:127.0.0.1 group.admin\nadd_principal group.admin group.mod\n\
             add_ace group.mod command.kick allow\nadd_ace group.admin command.restart allow",
        );
        let player = Rights::player_principals(3, &p(&["ip:127.0.0.1"]));
        assert_eq!(player, ["player.3", "identifier.ip:127.0.0.1"]);
        assert!(d.allowed(&player, "command.kick") && d.allowed(&player, "command.restart"));
        // Le parent n'hérite pas de l'enfant.
        assert!(!d.allowed(&p(&["group.mod"]), "command.restart"));
        let other = Rights::player_principals(4, &p(&["ip:10.0.0.2"]));
        assert!(!d.allowed(&other, "command.kick"));
        assert!(d.carries(&player, "group.mod") && d.carries(&player, "player.3") && d.carries(&player, WORLD_ALL));
        assert!(!d.carries(&other, "group.mod"));
        // La casse d'un principal compte.
        assert!(!d.allowed(&p(&["Group.Mod"]), "command.kick"));
    }

    #[test]
    fn refusal_takes_on_all() {
        let d = list(
            "add_ace group.admin command allow\nadd_ace group.admin command.quit deny\n\
             add_ace group.chef command deny\nadd_ace group.chef command.restart allow\n\
             add_principal player.1 group.admin\nadd_ace builtin.everyone command.stop deny\n\
             add_ace group.mixte objet allow\nadd_ace group.mixte objet deny",
        );
        let admin = p(&["group.admin"]);
        assert!(d.allowed(&admin, "command.restart"));
        // Un refus sur l'enfant, sur le parent, ou venu de `builtin.everyone`.
        assert_eq!(d.judge(&admin, "command.quit"), Verdict::Refuse);
        assert_eq!(d.judge(&p(&["group.chef"]), "command.restart"), Verdict::Refuse);
        assert_eq!(d.judge(&p(&["player.1"]), "command.stop"), Verdict::Refuse);
        assert_eq!(d.judge(&p(&["player.1"]), "command.stop.sous"), Verdict::Refuse);
        // Les deux genres sur la même entrée : le refus gagne ; retirer le refus laisse le permis.
        assert_eq!(d.judge(&p(&["group.mixte"]), "objet"), Verdict::Refuse);
        let mut d = d;
        d.apply(&Directive::read(&words("remove_ace group.mixte objet deny")).unwrap().unwrap()).unwrap();
        assert_eq!(d.judge(&p(&["group.mixte"]), "objet"), Verdict::Allowed);
    }

    #[test]
    fn builtin_everyone_is_always_included() {
        let d = list("add_ace builtin.everyone command.say allow");
        assert!(d.allowed(&[], "command.say"));
        assert!(d.allowed(&Rights::player_principals(9, &[]), "command.say"));
        assert!(!d.allowed(&[], "command.restart"));
    }

    #[test]
    fn finish_main_loops() {
        let d = list(
            "add_principal a b\nadd_principal b c\nadd_principal c a\nadd_principal c d\nadd_ace d objet allow\n\
             add_principal e e2\nadd_principal e2 e",
        );
        assert!(d.allowed(&p(&["a"]), "objet") && d.allowed(&p(&["b"]), "objet"));
        assert!(!d.allowed(&p(&["e"]), "objet"));
        assert!(d.carries(&p(&["e"]), "e2"));
        // Hériter de soi-même est refusé à la lecture.
        assert!(Directive::read(&words("add_principal x x")).unwrap().is_err());
    }

    #[test]
    fn remove_input_or_link() {
        let mut d = list("add_principal player.1 group.admin\nadd_ace group.admin command allow\nadd_ace group.admin command allow");
        assert_eq!(d.size(), (1, 1));
        let player = p(&["player.1"]);
        assert!(d.allowed(&player, "command.restart"));
        d.apply(&Directive::read(&words("remove_principal player.1 group.admin")).unwrap().unwrap()).unwrap();
        assert!(!d.allowed(&player, "command.restart") && d.allowed(&p(&["group.admin"]), "command.restart"));
        // Retirer le mauvais genre ne retire rien ; le bon retire tout.
        d.apply(&Directive::read(&words("remove_ace group.admin command deny")).unwrap().unwrap()).unwrap();
        assert!(d.allowed(&p(&["group.admin"]), "command"));
        d.apply(&Directive::read(&words("remove_ace group.admin command allow")).unwrap().unwrap()).unwrap();
        assert_eq!(d.judge(&p(&["group.admin"]), "command"), Verdict::Nothing);
        assert_eq!(d.size(), (0, 0));
        // Retirer ce qui n'existe pas ne fait rien.
        d.apply(&Directive::read(&words("remove_principal a b")).unwrap().unwrap()).unwrap();
        assert_eq!(d.size(), (0, 0));
    }

    /// Un fichier relu reprend les lignes qu'il ne donne plus, sauf si un autre fichier les donne encore.
    #[test]
    fn a_file_read_again_takes_back_its_lost_lines() {
        let lines = |text: &str| -> Vec<Directive> { text.lines().map(|l| Directive::read(&words(l)).unwrap().unwrap()).collect() };
        let (main, other) = (PathBuf::from("permissions.cfg"), PathBuf::from("staff.cfg"));
        let (mut rights, mut known) = (Rights::default(), Given::new());
        let mut read = |rights: &mut Rights, files: &[(&PathBuf, &str)]| -> usize {
            let given: Given = files.iter().map(|(f, text)| ((*f).clone(), lines(text))).collect();
            let taken = rights.take_back(&mut known, &given);
            given.values().flatten().for_each(|d| rights.apply(d).unwrap());
            taken
        };
        let both = "add_principal player.1 group.admin\nadd_ace group.admin command allow\nadd_ace group.mod command.kick allow";
        assert_eq!(read(&mut rights, &[(&main, both), (&other, "add_ace group.mod command.kick allow")]), 0);
        assert!(rights.allowed(&p(&["player.1"]), "command.restart") && rights.allowed(&p(&["group.mod"]), "command.kick"));
        // Deux lignes en moins : le lien part ; l'autre fichier donne encore `command.kick`.
        assert_eq!(read(&mut rights, &[(&main, "add_ace group.admin command allow")]), 1);
        assert!(!rights.allowed(&p(&["player.1"]), "command.restart") && rights.allowed(&p(&["group.mod"]), "command.kick"));
        // Vidé : plus rien ne vient de lui. Une ligne qui retirait ne se défait pas.
        assert_eq!(read(&mut rights, &[(&main, "remove_ace group.mod command.kick allow")]), 1);
        assert_eq!(rights.size(), (0, 0));
        assert_eq!(read(&mut rights, &[(&main, "")]), 0);
        assert_eq!(rights.size(), (0, 0));
    }

    #[test]
    fn words_directive_are_verifies() {
        assert_eq!(Directive::read(&words("ensure sp-a")), None);
        assert_eq!(Directive::read(&[]), None);
        let d = Directive::read(&words("ADD_ACE group.admin Command.Restart ALLOW")).unwrap().unwrap();
        assert_eq!(
            d,
            Directive::Ace { principal: "group.admin".into(), object: "command.restart".into(), allowed: true, remove: false }
        );
        assert_eq!(d.to_string(), "add_ace group.admin command.restart allow");
        assert_eq!(Directive::read(&words("add_ace group.x \"\" deny")).unwrap().unwrap().to_string(), "add_ace group.x \"\" deny");
        let link = Directive::read(&words("remove_principal player.2 group.mod")).unwrap().unwrap();
        assert_eq!((link.command(), link.principal()), ("remove_principal", "player.2"));
        for wrong in [
            "add_ace group.admin command",
            "add_ace group.admin command allow encore",
            "add_ace group.admin command maybe",
            "add_ace \"\" command allow",
            "add_ace \"group admin\" command allow",
            "add_ace group.admin \"command restart\" allow",
            "add_principal player.1",
            "remove_principal player.1 \"\"",
        ] {
            assert!(Directive::read(&words(wrong)).unwrap().is_err(), "{wrong}");
        }
        let long = "x".repeat(MAX_NAME + 1);
        assert!(Directive::read(&words(&format!("add_ace {long} command allow"))).unwrap().is_err());
        assert!(Directive::read(&words(&format!("add_ace group.a {long} allow"))).unwrap().is_err());
        let control = vec!["add_ace".to_owned(), "group.a\u{1b}[2J".to_owned(), "c".to_owned(), "allow".to_owned()];
        let e = Directive::read(&control).unwrap().unwrap_err();
        assert!(!e.contains('\u{1b}'), "{e}");
    }

    #[test]
    fn list_and_control_are_bounds() {
        let mut d = Rights::default();
        for i in 0..MAX_INPUTS {
            d.add_ace(&format!("p{i}"), "objet", true).unwrap();
        }
        assert!(d.add_ace("encore", "objet", true).is_err());
        // Changer une entrée qui existe reste permis quand la liste est pleine.
        d.add_ace("p0", "objet", false).unwrap();
        assert_eq!(d.size().0, MAX_INPUTS);
        for i in 0..MAX_INPUTS {
            d.add_link(&format!("e{i}"), "parent").unwrap();
        }
        assert!(d.add_link("encore", "parent").is_err());

        // Une chaîne de principaux plus longue que le parcours permis : non, même si le bout permet.
        let mut d = Rights::default();
        for i in 0..MAX_WALKED + 10 {
            d.add_link(&format!("c{i}"), &format!("c{}", i + 1)).unwrap();
        }
        d.add_ace(&format!("c{}", MAX_WALKED + 10), "objet", true).unwrap();
        d.add_ace("c5", "autre", true).unwrap();
        assert_eq!(d.judge(&p(&["c0"]), "objet"), Verdict::Refuse);
        assert_eq!(d.judge(&p(&["c0"]), "autre"), Verdict::Refuse);
        assert!(d.carries(&p(&["c0"]), "personne"));
        assert!(d.allowed(&p(&[&format!("c{}", MAX_WALKED)]), "objet"));
        // Un objet démesuré n'est pas examiné.
        let d = list("add_ace group.admin \"\" allow");
        assert_eq!(d.judge(&p(&["group.admin"]), &"a.".repeat(MAX_NAME)), Verdict::Refuse);
    }
}
