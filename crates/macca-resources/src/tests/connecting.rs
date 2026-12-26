//! `playerConnecting` : refuser un joueur à son arrivée, ou le faire patienter.

use std::sync::atomic::Ordering::SeqCst;

use super::Bench;
use crate::transport::{ClientEndpoint, Message, TURN_EVENT, Target, Transport, WAITING_EVENT};
use crate::value::ScriptValue;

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
    let unreadable = "deferrals.defer() deferrals.done(setmetatable({}, { __tostring = function() Absente() end }))";
    for (code, refused) in [("deferrals.defer() Absente()", true), ("deferrals.defer() Wait(0) deferrals.update('…') Absente()", true), (unreadable, true), ("Absente()", false)] {
        let mut b = bench(code);
        b.player_second();
        b.rounds(3);
        let text = b.text();
        assert_eq!(text.contains("kicked by the server: the resource sp-a of this server has an error"), refused, "{code} : {text}");
        assert_eq!(admitted(&b), !refused, "{code}");
        assert!(text.contains("error in a handler for 'playerConnecting': ") && text.contains("attempt to call a nil value"), "{code} : {text}");
    }
}

/// Une ressource laisse entrer, puis tombe en faute en finissant son travail : le joueur qu'une autre retient encore n'est pas refusé pour ça.
#[test]
fn a_fault_after_the_yes_refuses_nobody() {
    let mut b = Bench::new();
    for (r, code) in [("sp-a", "deferrals.defer() Wait(0) deferrals.done() Absente()"), ("sp-b", "deferrals.defer() Attente = deferrals")] {
        b.simple(r, "", &format!("Filtre = false AddEventHandler('playerConnecting', function(_, _, deferrals) if Filtre then {code} end end)"));
    }
    b.launch();
    for r in ["sp-a", "sp-b"] {
        b.server_side::<()>(r, "Filtre = true");
    }
    b.player_second();
    b.rounds(3);
    let text = b.text();
    assert!(text.contains("attempt to call a nil value") && !text.contains("kicked by the server") && !admitted(&b), "{text}");
    b.server_side::<()>("sp-b", "Attente.done()");
    b.rounds(2);
    assert!(admitted(&b));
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
    assert!(admitted(&b) && !b.door.load(SeqCst) && !b.filtered.load(SeqCst));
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
        // La porte est close, mais quelqu'un regarde toujours qui arrive.
        assert!(!b.door.load(SeqCst) && b.filtered.load(SeqCst));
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

/// Une liste d'invités redémarre au milieu d'une vérification : la nouvelle repose sa question, même s'il reste des places. Personne n'entre sans réponse.
#[test]
fn a_restarted_allow_list_asks_again() {
    let mut b = Bench::new();
    b.simple("sp-a", "", "AddEventHandler('playerConnecting', function(_, _, deferrals) local who = source if who == 1 then return end
        deferrals.defer() print('demande', who) Wait(2000) deferrals.done('pas invité') end)");
    b.launch();
    b.player_second();
    b.server_command("restart sp-a");
    b.rounds(3);
    let l = b.text();
    assert!(l.matches("demande\t2").count() == 2 && b.server_side::<i64>("sp-a", "return #GetPlayers()") == 1, "{l}");
    b.advance(2_000);
    b.rounds(2);
    assert!(b.text().contains("kicked by the server: pas invité"));
}

/// Deux ressources le retiennent, et l'une redémarre : elle seule repose sa question, et l'autre qui le laisse passer ne suffit pas.
#[test]
fn only_the_one_that_came_back_asks_again() {
    let mut b = Bench::new();
    for r in ["sp-a", "sp-b"] {
        b.simple(r, "", "AddEventHandler('playerConnecting', function(_, _, deferrals) local who = source if who == 1 then return end
            deferrals.defer() Attente = deferrals print('demande', who) end)");
    }
    b.launch();
    b.player_second();
    b.server_command("restart sp-b");
    b.rounds(3);
    let l = b.text();
    assert_eq!(["sp-a", "sp-b"].map(|r| l.matches(&format!("[{r}/server] demande\t2")).count()), [1, 2], "{l}");
    b.server_side::<()>("sp-a", "Attente.done()");
    b.rounds(2);
    assert!(!admitted(&b));
    b.server_side::<()>("sp-b", "Attente.done()");
    b.rounds(2);
    assert!(admitted(&b));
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

/// Un joueur qui attend dans son lanceur, le jeu fermé.
struct Waiter(ClientEndpoint);

impl Waiter {
    /// Son lanceur frappe.
    fn knocks(b: &Bench) -> Waiter {
        let mut w = Waiter(b.socket.as_ref().unwrap().attach());
        b.away.lock().unwrap().insert(w.0.id());
        w.presents(b, "Lanceur");
        w
    }

    fn presents(&mut self, b: &Bench, name: &str) {
        self.presents_from(b, name, "ip:192.0.2.1");
    }

    fn presents_from(&mut self, b: &Bench, name: &str, address: &str) {
        self.0.send(Target::Server, Message::Arrival { name: name.into(), identifiers: vec!["license:ailleurs".into(), address.into(), "language:de".into()] }).unwrap();
        b.rounds(2);
    }

    /// Son jeu a pris la place de son lanceur, puis, le monde chargé, il se présente.
    fn plays(&mut self, b: &Bench) {
        b.away.lock().unwrap().remove(&self.0.id());
        b.rounds(1);
        self.presents(b, "Jeu");
    }

    /// Ce que le serveur lui a dit depuis la dernière fois.
    fn reads(&mut self) -> Vec<String> {
        let mut said = Vec::new();
        while let Some((_, m)) = self.0.receive() {
            match m {
                Message::Event { name, payload } if [WAITING_EVENT, TURN_EVENT].contains(&&*name) => {
                    let first = crate::msgpack::decode_arguments(&payload).unwrap().into_iter().next();
                    said.push(match first {
                        Some(ScriptValue::Integer(seconds)) => format!("votre tour, {seconds} s"),
                        other => other.as_ref().and_then(ScriptValue::as_text).unwrap_or_default().to_owned(),
                    });
                }
                Message::Welcome { .. } => said.push("entre".into()),
                Message::Kick { reason } => said.push(format!("renvoyé : {reason}")),
                _ => {}
            }
        }
        said
    }
}

const PLAYERS: &str = "return #GetPlayers()";

/// Il attend dans son lanceur : les ressources voient un joueur comme un autre. Son tour venu, sa place l'attend, et il n'entre qu'avec son jeu.
#[test]
fn a_player_waits_without_the_game() {
    let b = bench("print('frappe', source, name) deferrals.defer() Attente = deferrals deferrals.update('2e dans la file')");
    assert!(b.filtered.load(SeqCst), "le lanceur sait qu'il faut frapper");
    let mut w = Waiter::knocks(&b);
    assert_eq!((w.reads(), b.held.load(SeqCst)), (vec!["2e dans la file".to_owned()], 1), "la sonde ne le compte pas parmi ceux qui jouent");
    b.server_side::<()>("sp-a", "Attente.done()");
    b.rounds(2);
    assert_eq!((w.reads(), b.held.load(SeqCst)), (vec!["votre tour, 180 s".to_owned()], 0));
    // Pas encore un joueur, mais son nom se lit : une file sait ainsi qu'il est en chemin. Le laisser passer deux fois, ou le refuser après coup, ne change rien.
    b.server_side::<()>("sp-a", "Attente.done() Attente.done('trop tard') Attente.update('trop tard')");
    w.presents(&b, "Lanceur");
    assert_eq!((b.server_side::<i64>("sp-a", PLAYERS), b.server_side::<String>("sp-a", "return GetPlayerName(2)")), (1, "Lanceur".into()));
    assert!(w.reads().is_empty() && !b.text().contains("entre"));
    w.plays(&b);
    assert_eq!(w.reads(), ["entre"]);
    let l = b.text();
    assert!(l.contains("[sp-a/server] entre\t2\tLanceur") && !l.contains("frappe"), "l'événement n'est venu qu'une fois : {l}");
    assert_eq!((b.server_side::<i64>("sp-a", PLAYERS), b.server_side::<String>("sp-a", "return GetPlayerLanguage(2)")), (2, "de".into()));
}

/// Son jeu arrive avant son tour : il attend la suite sur son écran de chargement, et entre dès qu'on le laisse passer.
#[test]
fn the_game_may_come_before_the_turn() {
    let b = bench("deferrals.defer() Attente = deferrals");
    let mut w = Waiter::knocks(&b);
    w.plays(&b);
    b.server_side::<()>("sp-a", "Attente.done()");
    b.rounds(2);
    assert_eq!(w.reads(), ["entre"]);
    // Son jeu a pris la place, mais son monde charge encore : il n'entre pas avant de s'être présenté.
    let mut w = Waiter::knocks(&b);
    b.away.lock().unwrap().remove(&w.0.id());
    b.server_side::<()>("sp-a", "Attente.done()");
    b.rounds(2);
    assert_eq!(w.reads(), ["votre tour, 180 s"]);
    w.presents(&b, "Jeu");
    assert_eq!(w.reads(), ["entre"]);
}

/// La place gardée compte ; si son jeu ne vient pas, elle se libère, et personne n'est dit parti.
#[test]
fn a_kept_slot_counts_until_the_time_is_up() {
    let mut b = with_slots(2, "print('frappe', source)");
    b.server_side::<()>("sp-a", "AddEventHandler('playerDropped', function() print('parti', source) end)");
    let mut w = Waiter::knocks(&b);
    assert_eq!(w.reads(), ["votre tour, 180 s"]);
    b.player_second();
    assert!(b.text().contains("kicked by the server: the server is full (2 players)"), "la place est prise");
    b.advance(179_000);
    assert!(w.reads().is_empty());
    b.advance(1_000);
    assert_eq!(w.reads(), ["renvoyé : your slot was given to someone else: your game did not come in time"]);
    assert!(b.server_side::<bool>("sp-a", "return GetPlayerName(2) == nil"));
    b.player_second();
    let l = b.text();
    assert!(l.contains("entre\t4") && !l.contains("parti"), "{l}");
}

/// Le même cas dès dix secondes d'attente, avant que la file soit reconnue pour une file.
#[test]
fn a_turn_given_too_early_is_kept_from_the_start() {
    let b = with_slots(1, "deferrals.defer() while #GetPlayers() >= 1 do Wait(1000) end deferrals.done()");
    let (mut first, mut second) = (Waiter::knocks(&b), Waiter::knocks(&b));
    b.advance(10_000);
    b.server_side::<()>("sp-a", "DropPlayer(1, 'place libre')");
    b.advance(1_000);
    b.rounds(2);
    assert_eq!([first.reads(), second.reads()], [vec!["votre tour, 180 s".to_owned()], vec![]], "une place, un tour ; l'autre garde le sien");
}

/// Une file écrite pour une autre plateforme compte les joueurs, pas les places gardées à ceux dont le jeu démarre : ceux qu'elle laisse passer trop tôt gardent leur tour, et la prochaine place est à eux.
#[test]
fn a_player_let_in_too_early_keeps_the_turn() {
    let b = with_slots(1, "deferrals.defer() while #GetPlayers() >= 1 do deferrals.update('plein') Wait(1000) end deferrals.done()");
    let (mut first, mut second, mut third) = (Waiter::knocks(&b), Waiter::knocks(&b), Waiter::knocks(&b));
    let news = |w: &mut Waiter| w.reads().into_iter().filter(|t| t != "plein").collect::<Vec<_>>();
    // Une demi-minute devant un serveur plein : c'est une file.
    b.advance(31_000);
    b.server_side::<()>("sp-a", "DropPlayer(1, 'place libre')");
    b.advance(1_000);
    b.rounds(2);
    assert_eq!([news(&mut first), news(&mut second), news(&mut third)], [vec!["votre tour, 180 s".to_owned()], vec![], vec![]], "une place, un tour ; les autres ne sont pas renvoyés");
    // Le jeu du premier ne vient pas : la place passe au deuxième, sans que la file ait rien à refaire.
    b.advance(180_000);
    b.rounds(1);
    assert!(news(&mut first)[0].starts_with("renvoyé : your slot"));
    assert_eq!([news(&mut second), news(&mut third)], [vec!["votre tour, 180 s".to_owned()], vec![]]);
    second.plays(&b);
    assert_eq!(news(&mut second), ["entre"]);
    // Plein pour de bon : le troisième attend encore, même sans nouvelles de la file. Un quatrième arrive : il passera après lui.
    b.advance(600_000);
    let mut fourth = Waiter::knocks(&b);
    b.server_side::<()>("sp-a", "DropPlayer(3, 'place libre')");
    b.advance(1_000);
    b.rounds(2);
    assert_eq!([news(&mut third), news(&mut fourth)], [vec!["votre tour, 180 s".to_owned()], vec![]]);
}

/// Renvoyé, il redit son nom avant que sa connexion se ferme : la question ne se repose pas aux ressources.
#[test]
fn who_is_sent_away_does_not_knock_again() {
    let b = bench("print('frappe', source) deferrals.done('sur invitation')");
    let mut w = Waiter::knocks(&b);
    (0..3).for_each(|_| w.presents(&b, "Lanceur"));
    assert_eq!(w.reads(), ["renvoyé : sur invitation"]);
    assert_eq!(b.text().matches("frappe").count(), 1);
}

/// Son jeu vient d'une autre adresse que son lanceur : c'est celle du jeu que lisent les scripts et les bannissements.
#[test]
fn the_address_of_the_game_is_the_one_that_counts() {
    let b = bench("");
    let game_from = |b: &Bench, address: &str| {
        let mut w = Waiter::knocks(b);
        b.away.lock().unwrap().remove(&w.0.id());
        w.presents_from(b, "Jeu", address);
        (w.reads(), w)
    };
    let (said, _here) = game_from(&b, "ip:192.0.2.7");
    assert_eq!((said.last().map(String::as_str), b.server_side::<String>("sp-a", "return GetPlayerIdentifiers(2)[2]")), (Some("entre"), "ip:192.0.2.7".into()));
    b.server_command("ban ip:192.0.2.9 1h triche");
    let (said, _away) = game_from(&b, "ip:192.0.2.9");
    assert!(said.last().unwrap().starts_with("renvoyé : banned") && b.server_side::<bool>("sp-a", "return GetPlayerName(3) == nil"), "{said:?}");
}

/// Son jeu arrivé, le délai ne court plus : un PC lent charge à son rythme.
#[test]
fn a_slow_game_keeps_the_slot() {
    let b = bench("");
    let mut w = Waiter::knocks(&b);
    b.away.lock().unwrap().remove(&w.0.id());
    b.advance(600_000);
    assert_eq!(w.reads(), ["votre tour, 180 s"]);
    w.presents(&b, "Jeu");
    assert_eq!(w.reads(), ["entre"]);
    // Il quitte pendant son attente, ou sa place gardée : elle est libre aussitôt.
    let w = Waiter::knocks(&b);
    drop(w);
    b.rounds(2);
    assert!(b.server_side::<bool>("sp-a", "return GetPlayerName(3) == nil") && b.server_side::<i64>("sp-a", PLAYERS) == 2);
}

/// Un renvoi, un ban : ils touchent aussi celui dont la place est gardée. Sans ressource qui regarde, son tour vient tout de suite.
#[test]
fn a_called_player_can_be_sent_away() {
    let b = bench("");
    let mut w = Waiter::knocks(&b);
    b.server_side::<()>("sp-a", "DropPlayer(2, 'changement de programme')");
    b.rounds(1);
    assert_eq!(w.reads(), ["votre tour, 180 s", "renvoyé : changement de programme"]);
    let mut w = Waiter::knocks(&b);
    b.server_command("ban license:ailleurs 1h triche");
    b.rounds(1);
    let said = w.reads();
    assert!(said.len() == 2 && said[1].starts_with("renvoyé : banned"), "{said:?}");
    // Banni, son lanceur l'apprend sans lancer le jeu.
    let said = Waiter::knocks(&b).reads();
    assert!(said.len() == 1 && said[0].starts_with("renvoyé : banned"), "{said:?}");

    let mut b = Bench::new();
    b.simple("sp-a", "", "");
    b.launch();
    assert_eq!(Waiter::knocks(&b).reads(), ["votre tour, 180 s"]);
}
