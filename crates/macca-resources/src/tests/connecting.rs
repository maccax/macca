//! `playerConnecting` : refuser un joueur à son arrivée, ou le faire patienter.

use super::Bench;

/// Un serveur dont la seule ressource filtre les arrivées ; le client est déjà entré, le second essaie.
fn bench(server_code: &str) -> Bench {
    let mut b = Bench::new();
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
    assert!(admitted(&b));
}
