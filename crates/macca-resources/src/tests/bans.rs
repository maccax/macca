//! Les expulsions et les bannissements de bout en bout : la console, un admin et ses
//! droits, un banni refusé à l'arrivée, le ban levé. La liste elle-même (durées, fichier) a ses essais dans `bans.rs`.
//! Les joueurs du banc portent l'identifiant `license:solo`.

use super::Bench;
use crate::banned::Banned;
use crate::bans::Ban;

/// Un banc réglé comme le programme serveur (la liste de droits décide), avec ces lignes dans `permissions.cfg`.
fn server(permissions: &str) -> Bench {
    let mut b = Bench::new();
    b.settings.all_rights = false;
    b.simple("sp-cible", "X = 1", "print('demarre')");
    b.write("permissions.cfg", permissions);
    b.write("resources.cfg", "exec permissions.cfg\nensure sp-cible\n");
    b.launch();
    b.lines();
    b
}

fn has(lines: &[String], start: &str) -> bool {
    lines.iter().any(|l| l.starts_with(start))
}

/// Les IP bannies sont données au transport du serveur (pour les refuser dès la poignée de main), au départ puis à
/// chaque ban et levée.
#[test]
fn banned_addresses_reach_the_transport() {
    let b = server("");
    assert_eq!(b.banned_addresses.lock().unwrap().as_deref(), Some(&[][..]), "la liste vide, dès le départ");
    b.server_command("ban ip:203.0.113.9 1h trop de bruit");
    b.rounds(1);
    let list = b.banned_addresses.lock().unwrap().clone().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].0, "203.0.113.9".parse::<std::net::IpAddr>().unwrap());
    assert!(list[0].1 > 0 && list[0].2.contains("trop de bruit"), "{list:?}");
    // Un ban sur un identifiant Macca n'en ajoute aucune ; la levée la retire.
    b.server_command("ban macca:0123456789abcdef0123456789abcdef perm");
    b.server_command("unban ip:203.0.113.9");
    b.rounds(1);
    assert_eq!(b.banned_addresses.lock().unwrap().as_deref(), Some(&[][..]));
}

#[test]
fn the_console_kicks_and_the_player_reads_why() {
    let b = server("");
    b.server_command("kick 1 trop bruyant");
    b.rounds(3);
    let lines = b.lines();
    assert!(lines.contains(&"player 1 kicked: trop bruyant".to_owned()), "{lines:?}");
    assert!(lines.contains(&"kicked by the server: trop bruyant".to_owned()), "{lines:?}");
    b.server_command("kick 1");
    b.rounds(1);
    assert_eq!(b.lines(), ["kick: player 1 is not connected"]);
    b.server_command("kick");
    b.rounds(1);
    assert!(has(&b.lines(), "kick: expected a connected player number"));
}

#[test]
fn a_banned_player_leaves_then_is_refused_until_the_ban_is_lifted() {
    let mut b = server("");
    b.server_command("ban license:solo perm triche au volant");
    b.rounds(3);
    let lines = b.lines();
    assert!(has(&lines, "banned: #1 [license:solo] permanent, by console on "), "{lines:?}");
    // Le joueur connecté qui porte l'identifiant part aussitôt, avec la raison.
    let expected = "kicked by the server: banned from this server permanently: triche au volant (ban #1)";
    assert!(lines.contains(&expected.to_owned()), "{lines:?}");
    // Il revient : refusé à l'arrivée, sans entrer.
    b.player_second();
    let lines = b.lines();
    assert!(lines.contains(&expected.to_owned()), "{lines:?}");
    b.server_command("bans");
    b.rounds(1);
    let lines = b.lines();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(has(&lines, "#1 [license:solo] permanent"), "{lines:?}");
    // Le ban levé, il entre.
    b.server_command("unban #1");
    b.rounds(1);
    assert_eq!(b.lines(), ["ban #1 lifted (license:solo)"]);
    b.player_second();
    let lines = b.lines();
    assert!(!has(&lines, "kicked by the server"), "{lines:?}");
    b.server_command("bans");
    b.rounds(1);
    assert_eq!(b.lines(), ["no active ban"]);
    b.server_command("unban #1");
    b.rounds(1);
    assert_eq!(b.lines(), ["unban: no ban matches '#1'"]);
}

/// Le lanceur relit un ban pour le redire dans la langue du joueur. Les phrases sont écrites ici en toutes lettres : des serveurs en service les disent déjà, elles ne changent plus.
#[test]
fn the_launcher_reads_every_ban() {
    let ban = |reason: &str, expires| Ban { number: 12, identifiers: Vec::new(), name: String::new(), reason: reason.to_owned(), author: String::new(), created: 0, expires };
    for (ban, said, until, reason) in [
        (ban("triche au volant", 0), "banned from this server permanently: triche au volant (ban #12)", None, "triche au volant"),
        (ban("", 1_796_974_800), "banned from this server until 2026-12-11 07:40 UTC: no reason given (ban #12)", Some("2026-12-11 07:40"), ""),
        // Un admin écrit ce qu'il veut, même ce qui ressemble à la suite.
        (ban("encore (ban #3) : until 2026 UTC: fin", 0), "banned from this server permanently: encore (ban #3) : until 2026 UTC: fin (ban #12)", None, "encore (ban #3) : until 2026 UTC: fin"),
    ] {
        assert_eq!(ban.message(), said);
        assert_eq!(Banned::read(said), Some(Banned { until, reason, number: Some(12) }), "{said}");
    }
    // Coupé en route, il dit encore qui et pourquoi, jamais un faux numéro.
    let whole = ban("triche", 0).message();
    for end in whole.len() - 9..whole.len() {
        let cut = Banned::read(&whole[..end]).unwrap();
        assert!(cut.number.is_none() && cut.reason.starts_with("triche"), "{} : {cut:?}", &whole[..end]);
    }
    for other in ["", "réservé aux membres", "You are banned from this server", "banned from this server until demain"] {
        assert_eq!(Banned::read(other), None, "{other}");
    }
}

#[test]
fn wrong_commands_are_explained() {
    let b = server("");
    for (command, answer) in [
        ("ban", "ban: expected a player number or an identifier"),
        ("ban 1", "ban: expected a player number or an identifier"),
        ("ban 1 3x", "ban: unreadable duration '3x'"),
        ("ban 7 7d", "ban: player 7 is not connected"),
        ("ban nimporte 7d", "ban: expected a player number or an identifier"),
        // Le joueur du banc n'a ni identifiant Macca ni IP : rien à bannir par son numéro.
        ("ban 1 7d", "ban: no identifier to ban for this player"),
        ("unban", "unban: expected a ban number"),
    ] {
        b.server_command(command);
        b.rounds(1);
        let lines = b.lines();
        assert!(has(&lines, answer), "{command} : {lines:?}");
    }
}

#[test]
fn a_player_needs_the_right_to_kick_or_ban() {
    let b = server("");
    for command in ["kick 1", "ban license:solo 7d", "unban #1", "bans"] {
        b.command(command);
        b.rounds(3);
        let name = command.split(' ').next().unwrap_or_default();
        let lines = b.lines();
        assert!(has(&lines, &format!("server: access denied for command '{name}'")), "{command} : {lines:?}");
    }
    b.server_command("bans");
    b.rounds(1);
    assert_eq!(b.lines(), ["no active ban"]);
}

/// Une ressource du serveur bannit et lève un ban par `ExecuteCommand`, avec les droits de la console ;
/// `DropPlayer` reste l'expulsion des scripts.
#[test]
fn a_server_script_bans_through_execute_command() {
    let b = server("");
    b.server_side::<()>("sp-cible", "ExecuteCommand('ban license:solo 1h depuis un script')");
    b.rounds(3);
    let lines = b.lines();
    assert!(has(&lines, "banned: #1 [license:solo] until "), "{lines:?}");
    assert!(has(&lines, "kicked by the server: banned from this server until "), "{lines:?}");
    b.server_side::<()>("sp-cible", "ExecuteCommand('unban license:solo')");
    b.rounds(1);
    assert_eq!(b.lines(), ["ban #1 lifted (license:solo)"]);
}

#[test]
fn an_admin_bans_and_reads_the_answer_at_his_console() {
    let b = server("add_ace player.1 command.ban allow\nadd_ace player.1 command.bans allow\n");
    b.command("bans");
    b.rounds(3);
    assert_eq!(b.lines(), ["server: no active ban"]);
    b.command("ban license:solo 30m spam");
    b.rounds(3);
    let lines = b.lines();
    // Sa réponse à sa console F8 ; il porte lui-même l'identifiant du banc, il part donc aussi.
    assert!(has(&lines, "server: banned: #1 [license:solo] until "), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("by Essai (player 1)")), "{lines:?}");
    assert!(has(&lines, "kicked by the server: banned from this server until "), "{lines:?}");
}

/// Une raison démesurée est coupée à 200 caractères : l'expulsion part quand même.
#[test]
fn a_long_reason_is_cut_to_200_characters() {
    let b = server("");
    b.server_command(&format!("ban license:solo 1h {}", "x".repeat(1_000)));
    b.rounds(3);
    let lines = b.lines();
    let kicked = lines.iter().find(|l| l.starts_with("kicked by the server: ")).expect("le joueur part");
    assert!(kicked.contains(&"x".repeat(200)) && !kicked.contains(&"x".repeat(201)), "{kicked}");
}
