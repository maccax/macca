//! `playerConnecting` : refuser un joueur à son arrivée, ou le faire patienter.

use std::sync::atomic::Ordering::SeqCst;

use super::Bench;

/// Un serveur dont la seule ressource filtre les arrivées ; le client est déjà entré, le second essaie.
fn bench(server_code: &str) -> Bench {
    with_slots(usize::MAX, server_code)
}

/// Le même, avec tant de places.
fn with_slots(slots: usize, server_code: &str) -> Bench {
    let mut b = Bench::new();
    b.settings.max_players = slots;
    b.simple("sp-a", "", &format!("Filtre = false AddEventHandler('playerConnecting', function(name, setKickReason, deferrals) if Filtre then {server_code} end end)
        AddEventHandler('playerJoining', function() print('entre', source, GetPlayerName(source)) end)"));
    b.launch();
    b.server_side::<()>("sp-a", "Filtre = true");
    b.lines();
    b
}

fn admitted(b: &Bench) -> bool {
    b.server_side::<i64>("sp-a", "#GetPlayers()") == 2
}

#[test]
fn a_cancelled_arrival_leaves_with_its_reason() {
    let mut b = bench("print(source, name, #GetPlayerIdentifiers(source) > 0, #GetPlayers()) setKickReason('reserve aux amis') CancelEvent()");
    b.player_second();
    let l = b.lines();
    assert_eq!(l[0], "[sp-a/server] 2\tEssai\ttrue\t1", "{l:#?}");
    assert!(l.iter().any(|x| x.contains("kicked by the server: reserve aux amis")), "{l:#?}");
    assert!(!admitted(&b) && !l.iter().any(|x| x.contains("entre")), "{l:#?}");
}

#[test]
fn a_deferred_player_waits_for_its_turn() {
    let mut b = bench("deferrals.defer() Attente = deferrals deferrals.update('3e dans la file') Wait(0) deferrals.update('2e dans la file')");
    b.player_second();
    assert!(!admitted(&b));
    // Il n'est pas encore un joueur, mais son nom se lit.
    assert_eq!(b.server_side::<String>("sp-a", "return GetPlayerName(2)"), "Essai");
    b.server_side::<()>("sp-a", "Attente.done()");
    b.rounds(2);
    assert!(admitted(&b));
    assert!(b.text().contains("[sp-a/server] entre\t2\tEssai"));
    let seen = b.host.waits.lock().unwrap().clone();
    let words: Vec<_> = seen.iter().flatten().cloned().collect();
    assert_eq!(words, ["3e dans la file", "2e dans la file"]);
    assert_eq!(seen.last(), Some(&None), "admis : l'écran reprend");
}

#[test]
fn a_deferral_can_refuse_late() {
    let mut b = bench("deferrals.defer() Attente = deferrals");
    b.player_second();
    b.server_side::<()>("sp-a", "Attente.done('banni') Attente.done()");
    b.rounds(2);
    assert!(b.text().contains("kicked by the server: banni"));
    assert!(!admitted(&b));
}

/// En faute pendant qu'elle le retient, une ressource ne le laisserait jamais entrer : il est refusé aussitôt, et sait par qui. Sans l'avoir retenu, elle n'empêche rien.
#[test]
fn a_fault_while_holding_refuses_at_once() {
    for (code, refused) in [("deferrals.defer() Absente()", true), ("deferrals.defer() Wait(0) deferrals.update('…') Absente()", true), ("Absente()", false)] {
        let mut b = bench(code);
        b.player_second();
        b.rounds(3);
        let text = b.text();
        assert_eq!(text.contains("kicked by the server: the resource sp-a of this server has an error"), refused, "{code} : {text}");
        assert_eq!(admitted(&b), !refused, "{code}");
        assert!(text.contains("error in a handler for 'playerConnecting': ") && text.contains("attempt to call a nil value"), "{code} : {text}");
    }
}

#[test]
fn every_resource_must_let_the_player_in() {
    let mut b = Bench::new();
    let code = "AddEventHandler('playerConnecting', function(_, _, deferrals) if Filtre then deferrals.defer() Attente = deferrals end end)";
    b.simple("sp-a", "", code);
    b.simple("sp-b", "", code);
    b.launch();
    for r in ["sp-a", "sp-b"] {
        b.server_side::<()>(r, "Filtre = true");
    }
    b.player_second();
    b.server_side::<()>("sp-a", "Attente.done()");
    b.rounds(2);
    assert!(!admitted(&b));
    // Une ressource arrêtée ne retient plus personne.
    b.server_command("stop sp-b");
    b.rounds(3);
    assert!(admitted(&b));
}

#[test]
fn a_silent_resource_does_not_hold_forever() {
    let mut b = bench("deferrals.defer()");
    b.player_second();
    b.advance(4 * 60 * 1000);
    assert!(!b.text().contains("kicked"));
    b.advance(61 * 1000);
    b.rounds(2);
    assert!(b.text().contains("kicked by the server: the server did not answer in time"));
}

#[test]
fn without_a_filter_everyone_enters() {
    let mut b = Bench::new();
    b.simple("sp-a", "", "");
    b.launch();
    b.player_second();
    assert!(admitted(&b) && !b.door.load(SeqCst));
}

const FULL: &str = "kicked by the server: the server is full (1 players)";

/// Une ressource qui laisse passer tout le monde n'est pas une file : un serveur plein se dit alors dès la sonde, de plus en plus longtemps.
#[test]
fn a_full_server_without_a_queue_closes_its_door() {
    let mut b = with_slots(1, "print('frappe', source)");
    assert!(b.door.load(SeqCst), "une ressource s'occupe des arrivées");
    for minutes in [5, 10, 20, 40, 60, 60] {
        b.player_second();
        let l = b.text();
        assert!(l.contains("frappe") && l.contains(FULL) && !l.contains("entre"), "{l}");
        assert!(!b.door.load(SeqCst));
        // Un autre, déjà en chemin, n'allonge rien.
        b.player_second();
        b.advance(minutes * 60_000 - 1_000);
        assert!(!b.door.load(SeqCst), "{minutes} min");
        b.advance(1_000);
        assert!(b.door.load(SeqCst), "{minutes} min");
    }
    // Une autre ressource démarre : c'est peut-être une file.
    b.player_second();
    assert!(!b.door.load(SeqCst));
    b.server_command("restart sp-a");
    b.rounds(1);
    assert!(b.door.load(SeqCst));
}

#[test]
fn a_queue_keeps_the_door_open() {
    let mut b = with_slots(1, "deferrals.defer() Attente = deferrals");
    b.player_second();
    b.advance(31_000);
    // La file se trompe et le laisse passer trop tôt : il n'entre pas, et la porte reste ouverte aux suivants.
    b.server_side::<()>("sp-a", "Attente.done()");
    b.rounds(2);
    assert!(b.text().contains(FULL) && b.door.load(SeqCst));
    // Une place se libère : celui qui attendait la prend.
    b.player_second();
    b.server_side::<()>("sp-a", "DropPlayer(1, 'place libre') Attente.done()");
    b.rounds(2);
    let l = b.text();
    assert!(l.contains("[sp-a/server] entre\t3\tEssai") && !l.contains("full"), "{l}");
}

/// La file redémarre en pleine soirée : ceux qui attendaient la retrouvent. Arrêtée pour de bon, elle ne fait entrer personne sans place.
#[test]
fn a_restarted_queue_takes_back_those_who_wait() {
    let mut b = Bench::new();
    b.settings.max_players = 1;
    b.simple("sp-a", "", "AddEventHandler('playerConnecting', function(_, _, deferrals) if GetNumPlayerIndices() == 0 then return end
        deferrals.defer() deferrals.update('file ' .. source) end)");
    b.launch();
    b.player_second();
    b.server_command("restart sp-a");
    b.rounds(3);
    let l = b.text();
    assert!(!l.contains("kicked"), "{l}");
    let words: Vec<_> = b.host.waits.lock().unwrap().iter().flatten().cloned().collect();
    assert_eq!(words, ["file 2", "file 2"]);
    b.server_command("stop sp-a");
    b.rounds(3);
    assert!(b.text().contains(FULL) && !b.door.load(SeqCst));
}

/// Ses droits et sa langue se lisent dès l'entrée : une liste d'invités, une priorité dans une file, un texte pour lui.
#[test]
fn rights_and_language_are_known_at_the_door() {
    let mut b = Bench::new();
    b.settings.all_rights = false;
    b.settings.language = Some("zh-Hans".to_owned());
    let code = "AddEventHandler('playerConnecting', function(_, _, deferrals) deferrals.defer() Attente = deferrals \
        print(IsPlayerAceAllowed(source, 'queue.staff'), IsPlayerAceAllowed(source, 'queue.friend'), GetPlayerLanguage(source), GetPlayerIdentifiers(source)[2]) end)";
    b.simple("sp-a", "", code);
    b.write("resources.cfg", "add_ace player.1 queue.staff allow\nensure sp-a\n");
    b.launch();
    // Sa langue n'est pas un de ses identifiants.
    assert_eq!(b.lines(), ["[sp-a/server] true\tfalse\tzh-Hans\tnil"]);
    b.server_side::<()>("sp-a", "Attente.done()");
    b.rounds(2);
    assert_eq!(b.server_side::<String>("sp-a", "return GetPlayerLanguage(1) .. ' ' .. GetPlayerLanguage(9)"), "zh-Hans en");
}

/// Banni pendant qu'il attend : il part, et n'entre pas quand la file le laisse passer.
#[test]
fn a_ban_reaches_those_who_wait() {
    let mut b = bench("deferrals.defer() Attente = deferrals");
    b.player_second();
    // (Au banc, les deux portent le même identifiant.)
    b.server_command("ban license:solo 1h triche");
    b.rounds(2);
    assert_eq!(b.lines().iter().filter(|l| l.contains("kicked by the server: banned")).count(), 2);
    b.server_side::<()>("sp-a", "Attente.done()");
    b.rounds(2);
    assert_eq!(b.server_side::<i64>("sp-a", "return #GetPlayers()"), 0);
}
