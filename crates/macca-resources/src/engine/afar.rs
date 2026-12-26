//! Un administrateur qui n'est pas en jeu : la console web à distance (`docs/contracts/console.md`). Sa ligne part comme celle d'une console, mais avec ses droits à lui : chaque commande demande `command.<nom>` donné
//! explicitement, même une commande ouverte, parce que les scripts donnent tout à une console.

use std::net::IpAddr;
use std::rc::Rc;
use std::sync::mpsc::Sender;

use super::Engine;
use crate::scriptings::split;
use crate::visits::Decided;

/// Son numéro, le temps de sa commande : aucun joueur ne le porte.
pub(super) const AFAR: u32 = u32::MAX;

/// Qui demande. Ses principaux sont prouvés ; son nom est celui sous lequel le serveur l'a vu jouer, jamais celui qu'il se donne. Vide : jamais venu.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Visitor {
    pub name: String,
    /// `identifier.macca:…`, et `console.password` s'il l'a donné.
    pub principals: Vec<String>,
    /// D'où il vient. Elle ne lui donne aucun droit : un banni par son adresse n'en a plus.
    pub address: Option<IpAddr>,
}

impl Visitor {
    /// Ce que vise un bannissement : son identifiant, son adresse.
    pub fn identifiers(&self) -> Vec<String> {
        let proven = self.principals.iter().filter_map(|p| p.strip_prefix("identifier.")).map(str::to_owned);
        proven.chain(self.address.map(|a| format!("ip:{}", a.to_canonical()))).collect()
    }
}

/// Son nom, sinon son identifiant raccourci (« macca:7f3a9c21…e04b »), comme dans le lanceur.
pub(super) fn called(v: &Visitor) -> String {
    if !v.name.trim().is_empty() {
        return v.name.trim().to_owned();
    }
    let first = v.principals.first().map_or("", String::as_str);
    let id = first.strip_prefix("identifier.").unwrap_or(first);
    if id.len() > 20 && id.is_ascii() { format!("{}…{}", &id[..14], &id[id.len() - 4..]) } else { id.to_owned() }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wish {
    /// A-t-il ces droits ?
    May(Vec<String>),
    /// Une ligne de commande.
    Run(String),
    /// Expulser, bannir, débannir : à champs, une raison ne devient jamais une autre commande.
    Decide(Decision),
}

/// Ce que l'équipe décide d'un joueur, là ou parti, par son identifiant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub what: Decided,
    /// Son identifiant. Pour expulser, « #12 » : le joueur 12, quand il n'en a pas de Macca.
    pub who: String,
    /// Celui qu'elle lui connaît, pour la liste des bannis.
    pub name: String,
    pub reason: String,
    /// Un bannissement, en secondes ; `None` : sans fin.
    pub seconds: Option<u64>,
}

/// Une demande venue de loin. La réponse : un oui ou un non par droit, dans leur ordre ; pour une commande, un seul, et elle est alors faite.
#[derive(Clone, Debug)]
pub struct Afar {
    /// `None` : la console web de cette machine, qui a tous les droits. Elle ne demande que des décisions.
    pub by: Option<Visitor>,
    pub wish: Wish,
    pub answer: Sender<Vec<bool>>,
}

impl Engine {
    pub(crate) fn from_afar(self: &Rc<Self>, asked: Afar) {
        let source = if asked.by.is_some() { AFAR } else { 0 };
        // Banni, il n'a plus aucun droit, de loin comme en jeu : il se débannirait lui-même.
        let ids = asked.by.as_ref().map(Visitor::identifiers).unwrap_or_default();
        let banned = self.bans.borrow().find(&ids, crate::bans::now()).is_some();
        *self.visitor.borrow_mut() = asked.by;
        let yes = match asked.wish {
            Wish::May(objects) if banned => vec![false; objects.len()],
            _ if banned => vec![false],
            Wish::May(objects) => {
                let (rights, principals) = (self.rights.borrow(), self.principals(AFAR).unwrap_or_default());
                objects.iter().map(|o| rights.allowed(&principals, o)).collect()
            }
            Wish::Run(line) => vec![self.run_from_afar(&line)],
            Wish::Decide(decision) => vec![self.decide(decision, source)],
        };
        self.visitor.take();
        let _ = asked.answer.send(yes);
    }

    fn run_from_afar(self: &Rc<Self>, line: &str) -> bool {
        let Some(name) = split(line, false).into_iter().next().map(|n| n.to_lowercase()) else { return true };
        if !self.allowed_command(AFAR, &name, true) {
            self.refuse_command(AFAR, &name, &format!("no permission command.{name}"));
            return false;
        }
        if !self.tool_command(line) && !self.command(line, AFAR) {
            self.unknown_command(line);
        }
        true
    }

    /// Faux : pas le droit, ou plus rien à faire, parce qu'il est déjà parti, ou n'est pas banni.
    fn decide(self: &Rc<Self>, d: Decision, source: u32) -> bool {
        let name = match d.what {
            Decided::Warned => "warn",
            Decided::Kicked => "kick",
            Decided::Banned => "ban",
            Decided::Unbanned => "unban",
        };
        if !self.allowed_command(source, name, true) {
            self.refuse_command(source, name, &format!("no permission command.{name}"));
            return false;
        }
        // Bornée comme celle d'une commande : elle doit tenir dans le message d'expulsion et dans la liste.
        let reason: String = d.reason.chars().filter(|c| !c.is_control()).take(200).collect();
        match d.what {
            Decided::Warned | Decided::Kicked => {
                let number = d.who.strip_prefix('#').and_then(|n| n.parse().ok());
                // Un numéro resservirait après un redémarrage : le nom doit être le bon aussi.
                let him = |n: u32, j: &super::Player| number.map_or_else(|| j.identifiers.contains(&d.who), |number| n == number && j.name.trim() == d.name.trim());
                let here: Vec<u32> = self.players.borrow().iter().filter(|(n, j)| him(**n, j)).map(|(n, _)| *n).collect();
                if here.is_empty() {
                    self.answer(source, &format!("{name}: {} has already left", if d.name.is_empty() { &d.who } else { &d.name }));
                }
                // Tous : une même identité peut en avoir deux, le temps d'une reconnexion.
                let act = |player: &&u32| if d.what == Decided::Warned { self.warn_for(**player, &reason, source) } else { self.kick_for(**player, &reason, source) };
                here.iter().filter(act).count() > 0
            }
            Decided::Banned => {
                self.ban_for(vec![d.who], &d.name, &reason, d.seconds, source);
                true
            }
            Decided::Unbanned => self.unban_for(&d.who, source),
        }
    }
}
