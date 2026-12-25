//! Un administrateur qui n'est pas en jeu : la console web à distance (`docs/contracts/console.md`). Sa ligne part comme celle d'une console, mais avec ses droits à lui : chaque commande demande `command.<nom>` donné
//! explicitement, même une commande ouverte, parce que les scripts donnent tout à une console.

use std::rc::Rc;
use std::sync::mpsc::Sender;

use super::Engine;
use crate::scriptings::split;

/// Son numéro, le temps de sa commande : aucun joueur ne le porte.
pub(super) const AFAR: u32 = u32::MAX;

/// Qui demande. Ses principaux sont prouvés ; son nom, non.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Visitor {
    pub name: String,
    /// `identifier.macca:…`, et `console.password` s'il l'a donné.
    pub principals: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wish {
    /// A-t-il ces droits ?
    May(Vec<String>),
    /// Une ligne de commande.
    Run(String),
}

/// Une demande venue de loin. La réponse : un oui ou un non par droit, dans leur ordre ; pour une commande, un seul, et elle est alors faite.
#[derive(Clone, Debug)]
pub struct Afar {
    pub by: Visitor,
    pub wish: Wish,
    pub answer: Sender<Vec<bool>>,
}

impl Engine {
    pub(crate) fn from_afar(self: &Rc<Self>, asked: Afar) {
        *self.visitor.borrow_mut() = Some(asked.by);
        let yes = match asked.wish {
            Wish::May(objects) => {
                let (rights, principals) = (self.rights.borrow(), self.principals(AFAR).unwrap_or_default());
                objects.iter().map(|o| rights.allowed(&principals, o)).collect()
            }
            Wish::Run(line) => vec![self.run_from_afar(&line)],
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
}
