//! L'histoire des joueurs (`visits.rs`) et ce que l'équipe décide par la console web : qui arrive, qui part, qui a été renvoyé, par qui.

use std::sync::mpsc::channel;

use super::Bench;
use crate::visits::{Decided, What};
use crate::{Afar, Decision, Visitor, Wish};

fn server(permissions: &str, visits: bool) -> Bench {
    let mut b = Bench::new();
    (b.settings.all_rights, b.settings.visits, b.proven) = (false, visits, true);
    b.simple("sp-cible", "X = 1", "function Dehors(n) DropPlayer(n, 'trop longtemps absent') end");
    b.write("permissions.cfg", permissions);
    b.write("resources.cfg", "exec permissions.cfg\nensure sp-cible\n");
    b.launch();
    b.lines();
    b
}

/// Ce qui est arrivé depuis la dernière fois, comme le prend le programme. La fin d'un bannissement se compte depuis l'heure de l'histoire : ici, ce qu'il dure, en heures.
fn happened(b: &Bench) -> Vec<What> {
    // Le relevé se publie au plus toutes les 500 ms.
    b.advance(600);
    let all = std::mem::take(&mut b.server_snapshot.lock().unwrap().visits).list;
    all.into_iter()
        .map(|h| match h.what {
            What::Decided { what, who, name, by, reason, until } => What::Decided { what, who, name, by, reason, until: until.map(|end| (end.saturating_sub(h.at) + 5_000) / 3_600_000) },
            other => other,
        })
        .collect()
}

fn joined(player: u32) -> What {
    What::Joined { player, name: "Essai".into(), who: Some(format!("macca:{player}")) }
}

fn decided(what: Decided, player: u32, name: &str, by: &str, reason: &str) -> What {
    What::Decided { what, who: format!("macca:{player}"), name: name.into(), by: by.into(), reason: reason.into(), until: None }
}

fn banned(player: u32, name: &str, by: &str, reason: &str, hours: u64) -> What {
    What::Decided { what: Decided::Banned, who: format!("macca:{player}"), name: name.into(), by: by.into(), reason: reason.into(), until: Some(hours) }
}

fn decide(b: &Bench, by: Option<&str>, what: Decided, who: &str, reason: &str) -> bool {
    let (answer, said) = channel();
    let by = by.map(|who| Visitor { name: "Zoé".into(), principals: vec![format!("identifier.macca:{who}")], ..Visitor::default() });
    let decision = Decision { what, who: who.into(), name: "Karim".into(), reason: reason.into(), seconds: (what == Decided::Banned).then_some(3_600) };
    b.server.as_ref().unwrap().engine().from_afar(Afar { by, wish: Wish::Decide(decision), answer });
    said.recv().unwrap()[0]
}

#[test]
fn everything_that_happens_to_a_player_is_told_once() {
    let mut b = server("", true);
    b.player_second();
    assert_eq!(happened(&b), [joined(1), joined(2)]);
    // Une ressource le renvoie : son départ, puis pourquoi, à son nom.
    b.server_side::<()>("sp-cible", "Dehors(2)");
    assert_eq!(happened(&b), [What::Left { player: 2 }, decided(Decided::Kicked, 2, "Essai", "sp-cible", "trop longtemps absent")]);
    b.server_command("ban 1 7d triche");
    // Banni, il part avec la raison du bannissement : une seule décision, pas une expulsion de plus.
    assert_eq!(happened(&b), [banned(1, "Essai", "console", "triche", 7 * 24), What::Left { player: 1 }]);
    b.server_command("unban #1");
    assert_eq!(happened(&b), [decided(Decided::Unbanned, 1, "Essai", "console", "")]);
    assert_eq!(happened(&b), []);
}

#[test]
fn nobody_keeps_the_story_and_nothing_is_kept() {
    let b = server("", false);
    b.server_command("kick 1 trop bruyant");
    assert_eq!(happened(&b), []);
}

#[test]
fn the_team_decides_with_its_own_rights_and_a_reason_stays_a_reason() {
    let mut b = server("add_ace identifier.macca:zoe command.kick allow\nadd_ace identifier.macca:chef command allow\n", true);
    b.player_second();
    happened(&b);
    assert!(!decide(&b, Some("zoe"), Decided::Banned, "macca:1", ""), "elle n'a que « kick »");
    assert_eq!(happened(&b), []);
    // Des guillemets, un retour à la ligne : ni une autre commande, ni une autre ligne.
    assert!(decide(&b, Some("zoe"), Decided::Kicked, "macca:1", "il dit \"stop\"\nquit"));
    assert_eq!(happened(&b), [What::Left { player: 1 }, decided(Decided::Kicked, 1, "Essai", "Zoé (identifier.macca:zoe)", "il dit \"stop\"quit")]);
    assert!(!decide(&b, Some("zoe"), Decided::Kicked, "macca:1", ""), "il est déjà parti");
    // Parti, il se bannit encore ; la machine du serveur a tous les droits.
    assert!(decide(&b, Some("chef"), Decided::Banned, "macca:1", "triche"));
    assert_eq!(happened(&b), [banned(1, "Karim", "Zoé (identifier.macca:chef)", "triche", 1)]);
    assert!(decide(&b, None, Decided::Unbanned, "macca:1", ""));
    assert!(!decide(&b, None, Decided::Unbanned, "macca:1", ""), "plus rien à lever");
    assert_eq!(happened(&b), [decided(Decided::Unbanned, 1, "Karim", "console", "")]);
}

/// Sans identifiant Macca, il n'est désigné que par son numéro : après un redémarrage, ce numéro est à un autre.
#[test]
fn a_player_without_identity_is_kicked_by_number_and_name() {
    let mut b = server("", true);
    b.player_second();
    happened(&b);
    let kick = |who: &str, name: &str| {
        let (answer, said) = channel();
        let decision = Decision { what: Decided::Kicked, who: who.into(), name: name.into(), reason: String::new(), seconds: None };
        b.server.as_ref().unwrap().engine().from_afar(Afar { by: None, wish: Wish::Decide(decision), answer });
        said.recv().unwrap()[0]
    };
    assert!(!kick("#2", "Karim") && !kick("#9", "Essai") && !kick("#", "Essai") && !kick("2", "Essai"));
    assert_eq!(happened(&b), []);
    assert!(kick("#2", "Essai"));
    assert_eq!(happened(&b), [What::Left { player: 2 }, decided(Decided::Kicked, 2, "Essai", "console", "kicked by an admin")]);
}
