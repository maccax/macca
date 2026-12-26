//! L'annonce et l'avertissement d'un bout à l'autre (`notice.rs`, `engine/notices.rs`) : la commande du serveur, l'événement chez le joueur, et ce que l'équipe en apprend. Rien ne se dessine ici : c'est aux
//! ressources.

use std::path::Path;
use std::sync::atomic::Ordering::Relaxed;

use super::Bench;
use crate::clock::Clock;
use crate::host::PageCall;
use crate::value::ScriptValue;
use crate::visits::{Decided, What};

/// Une ressource qui écoute les deux événements, et garde le numéro du dernier avertissement.
const LISTENS: &str = "AddEventHandler('serverAnnouncement', function(kind, text, minutes) print(('annonce : %s [%s] %s'):format(kind, text, minutes)) end)
    AddEventHandler('playerWarned', function(id, text) Dernier = id print(('averti : [%s]'):format(text)) end)";

fn server(client: &str) -> Bench {
    let mut b = Bench::new();
    (b.settings.all_rights, b.settings.visits, b.proven) = (false, true, true);
    b.simple("sp-cible", client, "X = 1");
    b.write("permissions.cfg", "add_ace identifier.macca:1 command.warn allow\n");
    b.write("resources.cfg", "exec permissions.cfg\nensure sp-cible\n");
    b.launch();
    b.lines();
    b
}

/// Ce que la ressource du joueur a reçu depuis la dernière fois.
fn heard(b: &Bench) -> Vec<String> {
    b.advance(50);
    b.lines().into_iter().filter_map(|l| Some(l.strip_prefix("[sp-cible] ")?.to_owned())).collect()
}

/// Le temps d'un aller et d'un retour.
fn nothing_unread(b: &Bench) -> bool {
    b.play(100);
    b.server.as_ref().unwrap().engine().nothing_unread()
}

#[test]
fn an_announcement_reaches_the_resources_of_every_player() {
    let b = server(LISTENS);
    b.server_command("announce Course  à 21 h, \"au port\"");
    assert_eq!(heard(&b), ["annonce : announce [Course  à 21 h, \"au port\"] 0"], "les espaces et les guillemets restent");
    b.server_command("announce");
    assert!(heard(&b).is_empty());
    b.server.as_ref().unwrap().engine().announce_restart(5);
    assert_eq!(heard(&b), ["annonce : restart [] 5"], "la ressource l'écrit dans la langue du joueur");
}

#[test]
fn a_warning_is_read_once_and_the_team_knows() {
    let b = server(LISTENS);
    b.server_command("warn 1 Pas de véhicule dans la zone verte");
    assert_eq!(heard(&b), ["averti : [Pas de véhicule dans la zone verte]"]);
    b.advance(60_000);
    assert!(!nothing_unread(&b), "le temps ne dit pas qu'il l'a lu");
    let confirm = |id: &str| b.client_side::<bool>("sp-cible", &format!("return ConfirmWarning({id})"));
    assert!(!confirm("Dernier + 1") && !confirm("-1") && !nothing_unread(&b), "un numéro qu'il n'a pas reçu ne dit rien");
    assert!(confirm("Dernier") && nothing_unread(&b), "le serveur l'a appris");
    assert!(!confirm("Dernier"), "une fois de chacun");
    let happened: Vec<What> = std::mem::take(&mut b.server_snapshot.lock().unwrap().visits).list.into_iter().map(|h| h.what).collect();
    let warned = What::Decided { what: Decided::Warned, who: "macca:1".into(), name: "Essai".into(), by: "console".into(), reason: "Pas de véhicule dans la zone verte".into(), until: None };
    assert!(happened.contains(&warned), "{happened:?}");
}

/// Aucune ressource n'écoute : le joueur n'a rien vu, et l'équipe ne le croit pas prévenu.
#[test]
fn the_team_learns_when_no_resource_shows_it() {
    let b = server("X = 1");
    b.server_command("warn 1 zone verte");
    assert!(nothing_unread(&b), "ce joueur ne pourra jamais dire qu'il l'a lu");
    let unseen = |b: &Bench| {
        b.play(100);
        b.server.as_ref().unwrap().engine().announced_unseen()
    };
    b.server_command("announce bonsoir");
    assert!(unseen(&b), "l'annonce est signalée, une fois");
    // Une ressource qui l'écoute démarre : plus rien à signaler.
    let b = server(LISTENS);
    b.server_command("announce bonsoir");
    assert!(!unseen(&b));
}

/// L'exemple livré : une chose à la fois ; une annonce s'en va seule, un avertissement attend sa touche, tenue une seconde, et que le menu du jeu soit fermé.
#[test]
fn the_example_shows_them_one_at_a_time() {
    let folder = tempfile::tempdir().unwrap();
    let data = folder.path().join("data");
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../server/resources/[examples]/macca-example-notices");
    super::admin_menu::copy_tree(&example, &data.join("resources/[examples]/macca-example-notices"));
    std::fs::write(data.join("server.cfg"), "ensure macca-example-notices\n").unwrap();
    let mut b = Bench::on(&data, Clock::manual());
    b.launch();
    let l = b.lines();
    assert!(!l.iter().any(|x| x.contains("error")), "{l:#?}");
    // La touche que montre la carte.
    let key = std::cell::RefCell::new(String::new());
    // Ce que la page a reçu pendant tant de millisecondes : le geste, et le texte ou la durée.
    let page = |ms: u64| -> Vec<String> {
        b.play(ms);
        let said = |text: &str| {
            let v = crate::json::decode(text.as_bytes()).unwrap();
            let word = |k: &str| v.field(k).and_then(ScriptValue::as_text).unwrap_or_default().to_owned();
            key.replace(word("key"));
            let held = if let Some(ScriptValue::Integer(ms)) = v.field("ms") { ms.to_string() } else { word("text") };
            format!("{} {held}", word("action")).trim_end().to_owned()
        };
        b.host.pages().iter().filter_map(|p| if let PageCall::Message(_, json) = p { Some(said(json)) } else { None }).collect()
    };
    page(500);
    b.server_command("announce un");
    b.server_command("announce deux");
    assert_eq!(page(500), ["show un"]);
    assert_eq!(page(10_000), ["close", "show deux"]);
    b.host.menu.store(true, Relaxed);
    b.server_command("warn 1 zone verte");
    assert_eq!(page(12_000), ["close"], "le menu du jeu est ouvert : Entrée y choisirait une ligne");
    b.host.menu.store(false, Relaxed);
    assert_eq!(page(500), ["show zone verte"]);
    assert_eq!(*key.borrow(), "RETURN");
    let press = |code, pressed| b.client.as_ref().unwrap().engine().key(code, pressed);
    press(0x0D, true);
    assert_eq!(page(500), ["hold 1000"]);
    press(0x0D, false);
    assert_eq!((page(2_000), nothing_unread(&b)), (vec!["hold 0".to_owned()], false), "relâchée trop tôt");
    press(0x0D, true);
    assert_eq!(page(1_200), ["hold 1000", "close"]);
    assert!(nothing_unread(&b), "l'équipe sait qu'il l'a lu");
    // Un redémarrage annoncé pendant un avertissement qu'il met une minute à lire : trop tard pour le dire.
    b.client.as_ref().unwrap().engine().rebind("+readwarning", 1, Some(0x45));
    b.server_command("warn 1 encore");
    page(500);
    assert_eq!(*key.borrow(), "E", "le joueur a changé la touche : la carte le sait");
    b.server.as_ref().unwrap().engine().announce_restart(5);
    page(60_000);
    press(0x45, true);
    assert_eq!(page(1_500), ["hold 1000", "close"]);
}

#[test]
fn only_the_team_speaks_and_a_resource_keeps_its_own_command() {
    let b = server(LISTENS);
    let from_player = |line: &str| b.client.as_ref().unwrap().engine().command_line(line);
    from_player("announce je ne devrais pas");
    assert!(heard(&b).is_empty());
    from_player("warn 1 à moi-même");
    assert_eq!(heard(&b), ["averti : [à moi-même]"], "lui a command.warn");
    b.server_command("warn 9 personne");
    b.server_command("warn 1");
    b.server_command("warn Karim zone");
    assert!(heard(&b).is_empty());

    let mut b = Bench::new();
    b.simple("sp-cible", LISTENS, "RegisterCommand('warn', function(_, a) print('le mien : ' .. a[1]) end)");
    b.write("resources.cfg", "ensure sp-cible\n");
    b.launch();
    b.lines();
    b.server_command("warn 1 zone");
    b.advance(50);
    let l = b.text();
    assert!(l.contains("le mien : 1") && !l.contains("averti"), "{l}");
}
