//! La liste de droits de bout en bout : les commandes d'un joueur, la console, les cfg,
//! `IsPlayerAceAllowed`, et le solo qui ne change pas. Les règles elles-mêmes (héritages, refus, boucles, plafonds) ont
//! leurs essais dans `rights.rs`.

use std::sync::mpsc::channel;

use super::Bench;
use crate::{Afar, Visitor, Wish};

/// Le côté serveur de la ressource d'essai : une ligne à chaque démarrage, une commande restreinte, une ouverte.
const SERVER: &str = r#"
print('demarre')
RegisterCommand('staff', function(source) print('staff', source) end, true)
RegisterCommand('ouverte', function(source) print('ouverte', source) end, false)
"#;

/// Un banc réglé comme le programme serveur (la liste de droits décide), avec ces lignes dans `permissions.cfg`, que
/// la configuration fait lire. Le joueur 1 porte `player.1` et `identifier.license:solo`.
fn multi(permissions: &str) -> Bench {
    let mut b = Bench::new();
    b.settings.all_rights = false;
    b.simple("sp-cible", "X = 1", SERVER);
    b.write("permissions.cfg", permissions);
    b.write("resources.cfg", "exec permissions.cfg\nensure sp-cible\n");
    b.launch();
    assert_eq!(b.lines(), ["[sp-cible/server] demarre"]);
    b
}

/// Une ligne tapée par le joueur à sa console F8 ; ce qui s'écrit ensuite, des deux côtés.
fn tape(b: &Bench, line: &str) -> Vec<String> {
    b.command(line);
    b.rounds(3);
    b.lines()
}

fn refused(lines: &[String], command: &str) -> bool {
    let expected = format!("server: access denied for command '{command}'");
    lines.iter().any(|l| l.starts_with(&expected))
}

#[test]
fn player_without_right_is_refuse() {
    let b = multi("");
    // Le joueur lit le refus à sa console ; le serveur l'écrit à son journal.
    assert_eq!(
        tape(&b, "restart sp-cible"),
        [
            "command 'restart' from player 1 (Essai) denied: no permission command.restart",
            "server: access denied for command 'restart' (no permission command.restart)",
        ]
    );
    assert!(refused(&tape(&b, "stop sp-cible"), "stop"));
    assert!(refused(&tape(&b, "set une_convar 1"), "set"));
    assert!(refused(&tape(&b, "refresh"), "refresh"));
    assert!(refused(&tape(&b, "add_ace player.1 command allow"), "add_ace"));
    assert!(b.runs_side_server("sp-cible") && b.runs_side_client("sp-cible"));
    assert_eq!(b.server_side::<Option<String>>("sp-cible", "return GetConvar('une_convar', nil)"), None);
    // Une commande restreinte : refusée, son gestionnaire ne tourne pas. Une commande ouverte passe.
    assert_eq!(
        tape(&b, "staff"),
        [
            "command 'staff' from player 1 (Essai) denied: no permission command.staff",
            "server: access denied for command 'staff' (no permission command.staff)",
        ]
    );
    assert_eq!(tape(&b, "ouverte"), ["[sp-cible/server] ouverte\t1"]);
    assert!(b.server_side::<bool>(
        "sp-cible",
        "return IsPlayerAceAllowed(1, 'command.ouverte') and not IsPlayerAceAllowed(1, 'command.staff') \
         and not IsPlayerAceAllowed(1, 'command.restart')"
    ));
}

#[test]
fn with_right_player_passes() {
    let b = multi(
        "# Par son identifiant et un groupe, ou par son numéro.\n\
         add_principal identifier.license:solo group.dev\nadd_ace group.dev command.restart allow\n\
         add_ace player.1 command.staff allow\n",
    );
    assert_eq!(tape(&b, "restart sp-cible"), ["[sp-cible/server] demarre", "server: sp-cible stopped", "server: sp-cible started"]);
    assert!(b.runs_side_client("sp-cible"));
    assert_eq!(tape(&b, "staff"), ["[sp-cible/server] staff\t1"]);
    // Le droit de redémarrer ne donne pas celui d'arrêter.
    assert!(refused(&tape(&b, "stop sp-cible"), "stop"));
    assert!(b.runs_side_server("sp-cible"));
}

/// Ce que donne la commande d'un joueur lui revient : une faute de frappe dans sa console F8 ne se perd pas dans le journal du serveur.
#[test]
fn outcome_returns_to_who_typed_it() {
    let b = multi("add_ace player.1 command allow\n");
    let told = |line: &str| -> Vec<String> { tape(&b, line).iter().filter_map(|l| l.strip_prefix("server: ").map(str::to_owned)).collect() };
    assert_eq!(told("restart sp-cible"), ["sp-cible stopped", "sp-cible started"]);
    assert_eq!(told("start sp-cible"), ["sp-cible is already running"]);
    assert_eq!(told("stop sp-cible"), ["sp-cible stopped"]);
    assert_eq!(told("stop sp-cible"), ["sp-cible is not running"]);
    assert_eq!(told("ensure sp-cible"), ["sp-cible started"]);
    assert_eq!(told("restart"), ["restart: expected a resource name"]);
    assert_eq!(told("set seul"), ["set: expected a name and a value"]);
    assert_eq!(told("set scripting_serverTickRate 5"), ["scripting_serverTickRate expects an integer from 30 to 120 Hz"]);
    assert_eq!(told("refresh"), ["refresh: 1 resource(s)"]);
    // Le nom mal tapé et la raison, sans le dossier de la machine du serveur.
    assert_eq!(told("restart sp-cibel"), ["sp-cibel: resource not found in the server's resources (no directory with a manifest.lua)"]);
    // Un fichier fautif : le joueur l'apprend, le contenu de l'erreur reste au serveur.
    b.write("sp-cible/sv.lua", "error('mot de passe')");
    let lines = tape(&b, "restart sp-cible");
    assert!(lines.contains(&"server: sp-cible started, with errors in its files: see the server log".to_owned()), "{lines:?}");
    assert!(lines.iter().any(|l| l.starts_with("[sp-cible/server]") && l.contains("mot de passe")), "{lines:?}");
    assert!(!lines.iter().any(|l| l.starts_with("server: ") && l.contains("mot de passe")), "{lines:?}");
    // La même commande à la console du serveur ne dit rien aux joueurs.
    b.server_command("restart sp-cible");
    b.rounds(3);
    let lines = b.lines();
    assert!(!lines.iter().any(|l| l.starts_with("server: ")), "{lines:?}");
}

/// Une catégorie se démarre, se redémarre et s'arrête aussi à la console, comme dans un `.cfg` ; chacune des siennes une seule fois.
#[test]
fn a_category_at_the_console() {
    let mut b = Bench::new();
    b.settings.all_rights = false;
    b.simple("sp-cible", "X = 1", SERVER);
    let manifest = |rest: &str| format!("{}server_script 'sv.lua'\n{rest}", super::BASE);
    b.write("[equipe]/sp-a/fxmanifest.lua", &manifest(""));
    b.write("[equipe]/sp-a/sv.lua", "print('a')");
    b.write("[equipe]/sp-b/fxmanifest.lua", &manifest("dependency 'sp-a'\n"));
    b.write("[equipe]/sp-b/sv.lua", "print('b')");
    b.write("permissions.cfg", "add_ace player.1 command allow\n");
    b.write("resources.cfg", "exec permissions.cfg\nensure sp-cible\n");
    b.launch();
    b.lines();
    let typed = |line: &str| -> Vec<String> {
        b.server_command(line);
        b.rounds(3);
        b.lines()
    };
    assert_eq!(typed("ensure [equipe]"), ["[sp-a/server] a", "[sp-b/server] b"]);
    // sp-b suit sp-a dans son redémarrage : elle n'en refait pas un second.
    let again = typed("restart [equipe]");
    assert_eq!(again.iter().filter(|l| *l == "[sp-b/server] b").count(), 1, "{again:?}");
    assert_eq!(again.iter().filter(|l| *l == "[sp-a/server] a").count(), 1, "{again:?}");
    assert_eq!(typed("start [equipe]"), [""; 0]);
    typed("stop [equipe]");
    assert!(!b.runs_side_server("sp-a") && !b.runs_side_server("sp-b") && b.runs_side_server("sp-cible"));
    assert_eq!(typed("ensure [rien]"), ["category [rien] is empty or missing"]);
    // Un joueur aussi, et il lit ce que ça donne.
    let told: Vec<String> = tape(&b, "ensure [equipe]").into_iter().filter(|l| l.starts_with("server: ")).collect();
    assert_eq!(told, ["server: sp-a started", "server: sp-b started"]);
}

#[test]
fn refusal_takes_on_right() {
    let b = multi(
        "add_principal player.1 group.admin\nadd_ace group.admin command allow\n\
         add_ace builtin.everyone command.stop deny\nadd_ace identifier.license:solo command.ouverte deny\n",
    );
    assert_eq!(tape(&b, "restart sp-cible")[0], "[sp-cible/server] demarre");
    assert_eq!(tape(&b, "staff"), ["[sp-cible/server] staff\t1"]);
    assert!(refused(&tape(&b, "stop sp-cible"), "stop"));
    assert!(b.runs_side_server("sp-cible"));
    // Un refus ferme même une commande ouverte, à ce joueur seulement.
    assert!(refused(&tape(&b, "ouverte"), "ouverte"));
}

#[test]
fn console_and_scripts_server_have_all_rights() {
    let b = multi("add_ace builtin.everyone \"\" deny\n");
    b.server_command("restart sp-cible");
    assert_eq!(b.lines(), ["[sp-cible/server] demarre"]);
    b.server_command("staff");
    assert_eq!(b.lines(), ["[sp-cible/server] staff\t0"]);
    b.server_side::<()>("sp-cible", "ExecuteCommand('set depuis_le_script 1')");
    let read_back = b.server_side::<Option<String>>("sp-cible", "return GetConvar('depuis_le_script', nil)");
    assert_eq!(read_back.as_deref(), Some("1"));
    // ExecuteCommand d'un script du client part au serveur au nom du joueur : refusé.
    b.rounds(2);
    b.lines();
    b.client_side::<()>("sp-cible", "ExecuteCommand('restart sp-cible')");
    b.rounds(3);
    assert!(refused(&b.lines(), "restart"));
}

#[test]
fn is_player_ace_allowed_answers_really() {
    let b = multi(
        "add_principal identifier.license:solo group.dev\nadd_ace group.dev command.restart allow\n\
         add_ace group.dev vehicule allow\nadd_ace group.dev vehicule.avion deny\n\
         add_ace builtin.everyone command.ouverte deny\n",
    );
    let is_true = |code: &str| b.server_side::<bool>("sp-cible", &format!("return {code}"));
    assert!(is_true("IsPlayerAceAllowed(1, 'command.restart')"));
    assert!(is_true("IsPlayerAceAllowed('1', 'Vehicule.Voiture')"));
    assert!(!is_true("IsPlayerAceAllowed(1, 'vehicule.avion')"));
    assert!(!is_true("IsPlayerAceAllowed(1, 'command.stop')"));
    assert!(!is_true("IsPlayerAceAllowed(1, 'command.staff')"));
    assert!(!is_true("IsPlayerAceAllowed(1, 'command.ouverte')"));
    assert!(!is_true("IsPlayerAceAllowed(2, 'command.restart')"));
    assert!(!is_true("IsPlayerAceAllowed(1)"));
    assert!(is_true("IsPrincipalAceAllowed('group.dev', 'command.restart')"));
    assert!(is_true("IsPrincipalAceAllowed('identifier.license:solo', 'vehicule')"));
    assert!(!is_true("IsPrincipalAceAllowed('group.autre', 'vehicule')"));
    assert!(!is_true("pcall(IsPrincipalAceAllowed, 'group.dev')"));
}

#[test]
fn list_change_at_console_never_for_self() {
    let b = multi("add_ace player.1 command.add_ace allow\nadd_ace player.1 command.add_principal allow\n");
    let is_true = |code: &str| b.server_side::<bool>("sp-cible", &format!("return {code}"));
    // Un principal que le joueur porte, lui-même, par héritage ou par tous : refusé.
    for line in [
        "add_ace player.1 command allow",
        "add_ace identifier.license:solo command allow",
        "add_ace builtin.everyone command allow",
        "add_principal player.1 group.admin",
    ] {
        let l = tape(&b, line);
        assert!(l.iter().any(|x| x.ends_with("(a player cannot change their own permissions)")), "{line} : {l:?}");
    }
    assert!(!is_true("IsPlayerAceAllowed(1, 'command.restart')"));
    // Un autre principal : fait, et gardé au journal du serveur.
    assert_eq!(tape(&b, "add_ace group.mod command.kick allow"), ["Essai (player 1): add_ace group.mod command.kick allow"]);
    assert!(is_true("IsPrincipalAceAllowed('group.mod', 'command.kick')"));
    // Sans le droit de la commande : refusé.
    assert!(refused(&tape(&b, "remove_ace group.mod command.kick allow"), "remove_ace"));
    assert!(is_true("IsPrincipalAceAllowed('group.mod', 'command.kick')"));
    // Une ligne fausse : dite au joueur.
    assert_eq!(tape(&b, "add_ace group.mod"), ["server: add_ace: expected <principal> <object> allow|deny"]);
    // La console change tout, sans un mot.
    b.server_command("add_principal player.1 group.mod");
    b.server_command("add_ace group.mod command.restart allow");
    assert!(b.lines().is_empty());
    assert!(is_true("IsPlayerAceAllowed(1, 'command.restart')"));
    assert_eq!(tape(&b, "restart sp-cible"), ["[sp-cible/server] demarre", "server: sp-cible stopped", "server: sp-cible started"]);
    // Group.mod est désormais à lui : il ne le change plus.
    assert!(refused(&tape(&b, "add_ace group.mod command allow"), "add_ace"));
}

/// De loin, par la console web : ses droits à lui, même pour une commande ouverte. Pour un script, il est la console.
#[test]
fn an_admin_from_afar_only_has_their_own_rights() {
    let b = multi("add_ace identifier.macca:zoe console allow\nadd_ace identifier.macca:zoe command.staff allow\nadd_ace identifier.macca:zoe command.add_ace allow\n");
    let ask = |who: &str, wish: Wish| {
        let (answer, said) = channel();
        b.server.as_ref().unwrap().engine().from_afar(Afar { by: Some(Visitor { name: "Zoé".into(), principals: vec![format!("identifier.macca:{who}")], ..Visitor::default() }), wish, answer });
        said.recv().unwrap()
    };
    let may = |who: &str, object: &str| ask(who, Wish::May(vec![object.into()]))[0];
    let run = |line: &str| (ask("zoe", Wish::Run(line.into()))[0], b.text());
    assert_eq!(ask("zoe", Wish::May(["command.staff", "command.restart", "console"].map(str::to_owned).to_vec())), [true, false, true], "un oui ou un non chacun, dans l'ordre");
    assert!(may("zoe", "console") && !may("autre", "console") && !may("zoe", "command.restart"));
    assert_eq!(run("staff"), (true, "[sp-cible/server] staff\t0".into()));
    for refused in ["ouverte", "restart sp-cible", "why sp-cible", "inconnue"] {
        let name = refused.split(' ').next().unwrap();
        assert_eq!(run(refused), (false, format!("access denied for command '{name}' (no permission command.{name})")));
    }
    // Ses propres droits, jamais ; ceux d'un autre, avec son nom au journal.
    assert!(run("add_ace identifier.macca:zoe command allow").1.contains("cannot change their own permissions") && !may("zoe", "command.restart"));
    assert_eq!(run("add_ace group.mod command.kick allow"), (true, "Zoé (identifier.macca:zoe): add_ace group.mod command.kick allow".into()));
    // Sa commande finie, il n'est plus personne.
    assert!(!b.server_side::<bool>("sp-cible", "return IsPlayerAceAllowed(4294967295, 'console')"));
}

/// Le port de la console web ne se dit qu'à qui a le droit d'y entrer de loin, et seulement quand sa porte est ouverte.
#[test]
fn the_door_of_the_console_is_told_to_those_who_may_enter() {
    let b = multi("add_ace player.1 console allow\n");
    let engine = b.server.as_ref().unwrap().engine();
    assert_eq!(engine.console_for(1), None, "personne ne l'a ouverte");
    engine.open_console(40125);
    assert_eq!((engine.console_for(1), engine.console_for(2)), (Some(40125), None));
    b.server_command("remove_ace player.1 console allow");
    assert_eq!(engine.console_for(1), None);
}

/// `exec permissions.cfg` pendant que le serveur tourne : ce que le fichier ne donne plus est repris, ce que la console a donné reste, rien ne redémarre.
#[test]
fn permissions_read_again_while_running() {
    let mut b = multi("add_principal player.1 group.admin\nadd_ace group.admin command allow\n");
    let has = |b: &Bench, object: &str| b.server_side::<bool>("sp-cible", &format!("return IsPlayerAceAllowed(1, '{object}')"));
    b.server_command("add_ace player.1 par.la.console allow");
    b.write("permissions.cfg", "add_ace player.1 command.exec allow\nset une_convar neuve\n");
    assert!(has(&b, "command.restart"));
    b.server_command("exec permissions.cfg");
    assert!(!has(&b, "command.restart") && has(&b, "command.exec") && has(&b, "par.la.console"));
    assert_eq!(b.server_side::<String>("sp-cible", "return GetConvar('une_convar', '')"), "neuve");
    // Rien n'a redémarré.
    assert!(b.lines().is_empty());
    // Le joueur qui a `command.exec` lit la réponse à sa console ; sans lui, refusé.
    b.write("permissions.cfg", "add_ace group.mod command.kick allow\n");
    let answer = tape(&b, "exec permissions.cfg");
    assert!(answer.len() == 1 && answer[0].starts_with("server: permissions.cfg "), "{answer:?}");
    assert!(refused(&tape(&b, "exec permissions.cfg"), "exec"));
    // Un fichier qui ne se lit pas ne reprend rien, et le dit.
    b.write("permissions.cfg", "add_ace player.1 command.stop allow\n");
    b.server_command("exec permissions.cfg");
    std::fs::remove_file(b.root().join("permissions.cfg")).unwrap();
    b.server_command("exec permissions.cfg");
    assert!(has(&b, "command.stop"));
    assert!(b.text().contains("cannot read permissions.cfg"));
    b.server_command("exec");
    assert!(b.text().contains("exec: expected a .cfg file"));
    // Ses ressources : celle qui manque démarre, celle qui tourne reste ; `stop` arrête.
    b.simple("sp-autre", "X = 1", "print('autre')");
    b.write("resources2.cfg", "ensure sp-cible\nensure sp-autre\n");
    b.server_command("refresh");
    b.lines();
    b.server_command("exec resources2.cfg");
    assert_eq!(b.lines(), ["[sp-autre/server] autre"]);
    b.write("resources2.cfg", "stop sp-autre\n");
    b.server_command("exec resources2.cfg");
    assert!(b.runs_side_server("sp-cible") && !b.runs_side_server("sp-autre"));
}

/// Qui a quoi, et par quelle ligne : à la console, et chez un joueur qui a le droit de le demander.
#[test]
fn the_list_says_who_has_what_and_why() {
    let b = multi(
        "add_ace group.admin command allow\nadd_ace group.admin command.quit deny\nadd_principal player.1 group.admin\nadd_ace builtin.everyone chat allow\n",
    );
    let ask = |line: &str| {
        b.server_command(line);
        b.rounds(1);
        b.lines()
    };
    assert_eq!(ask("test_ace 1 command.restart"), ["1 command.restart: allowed", "  add_ace group.admin command allow"]);
    assert_eq!(ask("test_ace player.1 command.quit"), ["player.1 command.quit: denied", "  add_ace group.admin command.quit deny", "  add_ace group.admin command allow"]);
    assert_eq!(ask("test_ace group.mod chat.hello"), ["group.mod chat.hello: allowed", "  add_ace builtin.everyone chat allow"]);
    assert_eq!(ask("test_ace group.mod shop"), ["group.mod shop: not given: a restricted command stays closed, an open one stays open"]);
    assert_eq!(ask("test_ace 7 shop"), ["test_ace: no player 7"]);
    assert_eq!(ask("test_ace 1"), ["test_ace: expected <player number or principal> <object>"]);
    assert_eq!(ask("list_aces"), ["add_ace builtin.everyone chat allow", "add_ace group.admin command allow", "add_ace group.admin command.quit deny"]);
    assert_eq!(ask("list_aces quit"), ["add_ace group.admin command.quit deny"]);
    assert_eq!(ask("list_principals"), ["add_principal player.1 group.admin"]);
    assert_eq!(ask("list_principals nobody"), ["list_principals: nothing"]);
    // Le joueur a toutes les commandes par son groupe ; sans lui, refusé.
    assert_eq!(tape(&b, "list_aces chat"), ["server: add_ace builtin.everyone chat allow"]);
    b.server_command("remove_principal player.1 group.admin");
    assert!(refused(&tape(&b, "list_aces"), "list_aces"));
    // Une grande liste : deux cents lignes, et combien il en reste.
    for n in 0..230 {
        b.server_command(&format!("add_ace group.many object.{n} allow"));
    }
    let many = ask("list_aces group.many");
    assert_eq!((many.len(), many.last().map(String::as_str)), (201, Some("list_aces: 30 more, add a word to narrow the list")));
}

#[test]
fn refusal_written_at_journal_without_flood() {
    let b = multi("");
    for _ in 0..50 {
        b.command("restart sp-cible");
    }
    b.rounds(3);
    let l = b.lines();
    let journal = l.iter().filter(|x| x.starts_with("command 'restart' from player 1")).count();
    let player = l.iter().filter(|x| x.starts_with("server: access denied")).count();
    assert_eq!((journal, player), (1, 50), "{l:?}");
    // Une commande inconnue, venue du joueur : dite au joueur ; au journal, une ligne par joueur, le nom coupé et sans
    // caractère de contrôle.
    for i in 0..20 {
        b.command(&format!("{}{i}\u{1b}[2J", "x".repeat(500)));
    }
    b.rounds(3);
    let l = b.lines();
    let journal: Vec<&String> = l.iter().filter(|x| x.starts_with("unknown command from player 1")).collect();
    assert_eq!(journal.len(), 1, "{l:?}");
    assert!(journal[0].chars().count() < 200 && !journal[0].contains('\u{1b}'), "{}", journal[0]);
    assert_eq!(l.iter().filter(|x| x.starts_with("server: unknown command: xxx")).count(), 20, "{l:?}");
}

#[test]
fn solo_does_not_change() {
    let mut b = Bench::new();
    assert!(b.settings.all_rights);
    b.simple("sp-cible", "X = 1", SERVER);
    // Même un refus de la liste ne touche pas le joueur du solo : il est la console.
    b.write("permissions.cfg", "add_ace builtin.everyone \"\" deny\n");
    b.write("resources.cfg", "exec permissions.cfg\nensure sp-cible\n");
    b.launch();
    assert_eq!(b.lines(), ["[sp-cible/server] demarre"]);
    assert_eq!(tape(&b, "restart sp-cible"), ["[sp-cible/server] demarre"]);
    assert_eq!(tape(&b, "staff"), ["[sp-cible/server] staff\t1"]);
    assert!(tape(&b, "set une_convar 1").is_empty());
    assert!(b.server_side::<bool>(
        "sp-cible",
        "return IsPlayerAceAllowed(1, 'command.restart') and IsPlayerAceAllowed('1', 'n.importe.quoi') \
         and IsPlayerAceAllowed(1) and not IsPlayerAceAllowed(2, 'x') and GetConvar('une_convar', '') == '1'"
    ));
    // Une commande inconnue : écrite comme avant, à chaque fois, sans passer par le joueur.
    for _ in 0..2 {
        let l = tape(&b, "rien-de-connu");
        assert_eq!(l.len(), 1, "{l:?}");
        assert!(l[0].starts_with("unknown command: rien-de-connu"), "{l:?}");
    }
}

/// Ce qu'une ressource du serveur peut faire : tout, tant que `permissions.cfg` n'en dit rien ; limitée, ce qu'on lui accorde, en Lua comme en JavaScript.
#[test]
fn a_resource_does_what_the_server_gives_it() {
    let tries = |own: &str| {
        [
            ("commande", "ExecuteCommand('set a 1')".to_owned()),
            ("sienne", format!("ExecuteCommand('{own}')")),
            ("lire", "LoadResourceFile('sp-cible', 'sv.lua')".to_owned()),
            ("lire soi", format!("LoadResourceFile('{own}', 'manifest.lua')")),
            ("écrire", "SaveResourceFile('sp-cible', 'x.txt', 'x', -1)".to_owned()),
            ("arrêter", "StopResource('sp-absente')".to_owned()),
            ("convar", "SetConvar('b', '1')".to_owned()),
            ("expulser", "DropPlayer(99, 'x')".to_owned()),
        ]
    };
    // Le nom de ce qui est refusé, dans l'ordre.
    let refused = |permissions: &str, js: bool| {
        let mut b = Bench::new();
        b.settings.all_rights = false;
        b.simple("sp-cible", "", "");
        let (name, file, start) = if js { ("sp-js", "sv.js", "RegisterCommand('sp-js', () => {});\n") } else { ("sp-lua", "sv.lua", "RegisterCommand('sp-lua', function() end)\n") };
        let mut code = start.to_owned();
        for (what, call) in tries(name) {
            code += &if js { format!("try {{ {call} }} catch (e) {{ print('refus:{what}:' + e.message) }}\n") } else { format!("do local ok, e = pcall(function() return {call} end) if not ok then print('refus:{what}:' .. tostring(e)) end end\n") };
        }
        b.resource(name, &format!("server_script '{file}'\n"), &[(file, &code)]);
        b.write("permissions.cfg", permissions);
        b.write("resources.cfg", &format!("exec permissions.cfg\nensure sp-cible\nensure {name}\n"));
        b.launch();
        let lines = b.lines();
        lines.iter().filter_map(|l| l.split_once("refus:")).map(|(_, r)| r.split(':').next().unwrap().to_owned()).collect::<Vec<_>>()
    };
    for (js, name) in [(false, "sp-lua"), (true, "sp-js")] {
        assert!(refused("", js).is_empty(), "rien de dit : tout, comme avant");
        assert!(refused("add_ace builtin.everyone command.set deny", js).is_empty(), "ce qui est dit des joueurs ne la concerne pas");
        assert_eq!(refused(&format!("add_ace resource.{name} command deny"), js), ["commande"]);
        let limited = format!("add_principal resource.{name} builtin.limited\n");
        assert_eq!(refused(&limited, js), ["commande", "lire", "écrire", "arrêter", "convar", "expulser"]);
        let given = format!("{limited}add_ace resource.{name} command.set allow\nadd_ace resource.{name} access.files.sp-cible allow\nadd_principal resource.{name} group.tools\nadd_ace group.tools access.players allow");
        assert_eq!(refused(&given, js), ["arrêter", "convar"]);
        assert_eq!(refused(&format!("{limited}add_ace resource.{name} access allow\nadd_ace resource.{name} access.convars deny"), js), ["commande", "convar"]);
    }
}

/// `test_ace` répond pour une ressource comme ses appels le verront.
#[test]
fn the_console_says_what_a_resource_may_do() {
    let mut b = Bench::new();
    b.settings.all_rights = false;
    b.launch();
    let ask = |object: &str| {
        b.server_command(&format!("test_ace resource.sp-a {object}"));
        b.lines()[0].clone()
    };
    assert!(ask("access.http").ends_with(": allowed"));
    b.server_command("add_principal resource.sp-a builtin.limited");
    b.server_command("add_ace resource.sp-a access.http.example.org allow");
    b.lines();
    assert!(ask("access.http").ends_with(": denied") && ask("access.http.example.org").ends_with(": allowed"));
}
