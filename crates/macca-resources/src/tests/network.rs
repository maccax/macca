//! Les événements réseau et les joueurs : le client et le serveur ensemble, sur le transport en mémoire.

use super::Bench;

#[test]
fn values_cross_in_two_direction() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        RegisterNetEvent('sp-a:client:echo', function(texte, entier, reel, vrai, rien, liste, pos, creuse)
            print('client', #texte, math.type(entier), math.type(reel), vrai, rien, liste[3].a, type(pos), pos.z,
                creuse[5], source)
        end)
        CreateThread(function()
            TriggerServerEvent('sp-a:server:echo', 'un\0deux', 7, 7.5, true, nil, { 1, 2, { a = 'b' } },
                vector3(1, 2, 3.5),
                { [5] = 'cinq' })
        end)
        "#,
        r#"
        RegisterNetEvent('sp-a:server:echo', function(texte, entier, reel, vrai, rien, liste, pos, creuse)
            print('serveur', #texte, math.type(entier), math.type(reel), vrai, rien, liste[3].a, type(pos), #pos,
                creuse[5], source)
            TriggerClientEvent('sp-a:client:echo', source, texte, entier, reel, vrai, rien, liste, pos, creuse)
        end)
        "#,
    );
    b.launch();
    b.rounds(2);
    assert_eq!(
        b.lines(),
        [
            // Le vector3 natif de Luau : `type` 'vector', composantes en réels de 32 bits.
            "[sp-a/server] serveur\t7\tinteger\tfloat\ttrue\tnil\tb\tvector\t4.153311729431152\tcinq\t1",
            "[sp-a] client\t7\tinteger\tfloat\ttrue\tnil\tb\tvector\t3.5\tcinq\t65535",
        ]
    );
}

#[test]
fn event_non_declare_is_refuse_and_written() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        AddEventHandler('sp-a:client:pas-declare', function() print('ne doit pas passer') end)
        RegisterNetEvent('sp-a:client:sans-gestionnaire')
        RegisterNetEvent('sp-a:client:declare', function(n) print('client reçoit', n, source) end)
        CreateThread(function()
            TriggerServerEvent('sp-a:server:pas-declare', 1)
            TriggerServerEvent('sp-a:server:inconnu', 2)
            TriggerServerEvent('sp-a:server:declare', 3)
            TriggerEvent('sp-a:client:declare', 'local')
        end)
        "#,
        r#"
        AddEventHandler('sp-a:server:pas-declare', function() print('ne doit pas passer') end)
        RegisterNetEvent('sp-a:server:declare', function(n)
            print('serveur reçoit', n, source)
            TriggerClientEvent('sp-a:client:pas-declare', source)
            TriggerClientEvent('sp-a:client:inconnu', source)
            TriggerClientEvent('sp-a:client:sans-gestionnaire', source)
            TriggerClientEvent('sp-a:client:declare', source, 4)
        end)
        "#,
    );
    // Une seconde ressource l'écoute sans le déclarer : elle ne le reçoit pas, la première si.
    b.simple("sp-b", "", "AddEventHandler('sp-a:server:declare', function() print('ne doit pas passer') end)");
    b.launch();
    b.rounds(2);
    let l = b.lines();
    assert_eq!(l.len(), 8, "{l:#?}");
    assert_eq!(l[0], "[sp-a] client reçoit\tlocal\t");
    let expected = "[sp-a/server] network event 'sp-a:server:pas-declare' rejected";
    assert!(l[1].contains(expected), "{}", l[1]);
    let expected = "'sp-a:server:inconnu' from player 1 rejected: no resource registered it";
    assert!(l[2].contains(expected), "{}", l[2]);
    assert_eq!(l[3], "[sp-a/server] serveur reçoit\t3\t1");
    assert!(l[4].contains("[sp-b/server] network event 'sp-a:server:declare' rejected"), "{}", l[4]);
    assert!(l[5].contains("[sp-a] network event 'sp-a:client:pas-declare' rejected"), "{}", l[5]);
    assert!(l[6].contains("'sp-a:client:inconnu' from the server rejected"), "{}", l[6]);
    assert_eq!(l[7], "[sp-a] client reçoit\t4\t65535");
    assert!(!l.iter().any(|x| x.contains("ne doit pas passer")));
}

#[test]
fn at_player_at_all_at_nobody() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        "RegisterNetEvent('sp-a:client:annonce', function(texte) print(GetPlayerServerId(PlayerId()), texte) end)",
        r#"
        RegisterCommand('annoncer', function()
            TriggerClientEvent('sp-a:client:annonce', -1, 'à tous')
            TriggerClientEvent('sp-a:client:annonce', '2', 'au second')
            TriggerLatentClientEvent('sp-a:client:annonce', 1, 50000, 'au premier, en « latent »')
            TriggerClientEvent('sp-a:client:annonce', 9, 'à personne')
            print(pcall(TriggerClientEvent, 'sp-a:client:annonce', 'x', 'mauvaise cible'))
        end)
        "#,
    );
    b.launch();
    b.player_second();
    b.lines();
    b.server_command("annoncer");
    b.rounds(2);
    let mut l = b.lines();
    l.sort();
    assert_eq!(l.len(), 6, "{l:#?}");
    assert!(l[0].contains("[sp-a/server] false") && l[0].contains("an integer is expected, got string"), "{}", l[0]);
    assert_eq!(&l[1..3], ["[sp-a] 1\tau premier, en « latent »", "[sp-a] 1\tà tous"]);
    assert_eq!(&l[3..5], ["[sp-a] 2\tau second", "[sp-a] 2\tà tous"]);
    assert!(l[5].contains("message not sent: player 9 is not connected"), "{}", l[5]);
}

/// Trois cents lignes de cent caractères : trop pour l'événement permis dans ces essais.
const ROWS: &str = "local rows = {} for i = 1, 300 do rows[i] = ('ligne %03d '):format(i):rep(10) end\n";

/// Ce qu'un événement ne peut pas porter part par morceaux, dans les deux sens, et les autres passent entre eux.
#[test]
fn a_latent_event_carries_what_an_event_cannot() {
    let mut b = Bench::new();
    b.settings.max_event = 20_000;
    b.simple(
        "sp-a",
        r#"
        RegisterNetEvent('sp-a:client:big', function(rows, tag)
            print('client', #rows, rows[300]:sub(1, 9), tag, source)
            TriggerLatentServerEvent('sp-a:server:big', 0, rows)
        end)
        RegisterNetEvent('sp-a:client:small', function() print('petit') end)
        "#,
        &format!(
            r#"
            RegisterNetEvent('sp-a:server:big', function(rows) print('serveur', #rows, rows[300]:sub(1, 9), source) end)
            RegisterCommand('envoyer', function()
                {ROWS}
                TriggerLatentClientEvent('sp-a:client:big', -1, 100000, rows, 'fin')
                TriggerClientEvent('sp-a:client:small', -1)
            end)
            RegisterCommand('gros', function()
                {ROWS}
                TriggerClientEvent('sp-a:client:big', -1, rows)
                print(pcall(TriggerLatentClientEvent, 'sp-a:client:big', -1, 'vite', rows))
            end)
            "#
        ),
    );
    b.launch();
    b.server_command("gros");
    b.rounds(2);
    let l = b.lines();
    assert!(l[0].contains("event 'sp-a:client:big' not sent: 30") && l[0].contains("maximum 20000"), "{l:?}");
    assert!(l[1].contains("argument 3 (bytes per second): an integer is expected, got string"), "{l:?}");
    b.server_command("envoyer");
    // Environ 30 Ko à 32 000 octets par seconde, la moitié du budget du joueur : une seconde.
    for _ in 0..40 {
        b.advance(20);
    }
    assert_eq!(b.lines(), ["[sp-a] petit"]);
    for _ in 0..15 {
        b.advance(20);
    }
    assert_eq!(b.lines(), ["[sp-a] client\t300\tligne 300\tfin\t65535"]);
    for _ in 0..60 {
        b.advance(20);
    }
    assert_eq!(b.lines(), ["[sp-a/server] serveur\t300\tligne 300\t1"]);
}

/// Un jeu d'avant la 0.6.2 : il ne dit pas qu'il sait lire un envoi étalé.
struct Older(crate::transport::ClientEndpoint);

impl crate::transport::Transport for Older {
    fn send(&mut self, target: crate::transport::Target, message: crate::transport::Message) -> Result<(), String> {
        let message = match message {
            crate::transport::Message::Arrival { name, mut identifiers } => {
                identifiers.retain(|i| i != crate::latent::READS);
                crate::transport::Message::Arrival { name, identifiers }
            }
            other => other,
        };
        self.0.send(target, message)
    }

    fn receive(&mut self) -> Option<(crate::transport::Origin, crate::transport::Message)> {
        self.0.receive()
    }
}

#[test]
fn an_older_game_receives_it_as_an_event() {
    let mut b = Bench::new();
    b.settings.max_event = 20_000;
    b.simple(
        "sp-a",
        "RegisterNetEvent('sp-a:client:big', function(text) print('client', #text) TriggerLatentServerEvent('sp-a:server:big', 0, text) end)",
        "RegisterNetEvent('sp-a:server:big', function(text) print('serveur', #text) end)\n\
         RegisterCommand('envoyer', function(_, args) TriggerLatentClientEvent('sp-a:client:big', -1, 100000, ('x'):rep(tonumber(args[1]))) end)",
    );
    let catalog = b.catalog();
    b.launch_envelope(catalog.clone(), catalog, |endpoint| Box::new(Older(endpoint)));
    b.server_command("envoyer 10000");
    b.rounds(3);
    assert_eq!(b.lines(), ["[sp-a] client\t10000", "[sp-a/server] serveur\t10000"], "tout de suite, d'un coup, dans les deux sens");
    b.server_command("envoyer 30000");
    b.rounds(3);
    let l = b.lines();
    assert!(l.len() == 1 && l[0].contains("not sent: 300") && l[0].contains("maximum 20000"), "{l:?}");
}

#[test]
fn limits_size_and_rate() {
    let mut b = Bench::new();
    b.settings.max_event = 1000;
    b.settings.events_burst = 5.0;
    b.settings.events_per_second = 1.0;
    b.simple(
        "sp-a",
        r#"
        RegisterCommand('gros', function() TriggerServerEvent('sp-a:server:recu', ('x'):rep(2000)) end)
        RegisterCommand('rafale', function() for i = 1, 8 do TriggerServerEvent('sp-a:server:recu', i) end end)
        RegisterCommand('fonction', function()
            TriggerServerEvent('sp-a:server:recu', 'f', function() end, { f = print })
        end)
        "#,
        "Recus = {}\n\
         RegisterNetEvent('sp-a:server:recu', function(v, f, t) Recus[#Recus + 1] = { v, f, t and t.f } end)",
    );
    b.launch();
    // Trop gros : refusé à l'envoi, et dit.
    b.command("gros");
    b.rounds(2);
    assert!(b.text().contains("[sp-a] event 'sp-a:server:recu' not sent: 2020 bytes, maximum 1000"));
    assert_eq!(b.server_side::<i64>("sp-a", "return #Recus"), 0);
    // Huit d'un coup pour une rafale de cinq : trois refusés par le serveur, une seule ligne pour le dire.
    b.command("rafale");
    b.rounds(2);
    assert_eq!(b.server_side::<i64>("sp-a", "return #Recus"), 5);
    let l = b.lines();
    assert_eq!(l.len(), 1, "{l:?}");
    assert!(l[0].contains("from player 1 rejected: too many events at once"), "{}", l[0]);
    // Le débit rend un événement par seconde : trois secondes, trois de plus.
    b.advance(3000);
    b.command("rafale");
    b.rounds(2);
    assert_eq!(b.server_side::<i64>("sp-a", "return #Recus"), 8);
    // Une fonction ne traverse pas le réseau : nil à l'arrivée, et c'est dit à l'envoi.
    b.advance(10_000);
    b.lines();
    b.command("fonction");
    b.rounds(2);
    assert!(b.text().contains("a function argument cannot be sent over the network"));
    let nil_at_arrival = "local r = Recus[#Recus] return r[1] == 'f' and r[2] == nil and r[3] == nil";
    assert!(b.server_side::<bool>("sp-a", nil_at_arrival));
}

/// Une commande envoyée au serveur se compte comme un événement ; celles de sa propre console, jamais.
#[test]
fn commands_count_like_events() {
    let mut b = Bench::new();
    b.settings.events_burst = 5.0;
    b.settings.events_per_second = 1.0;
    b.simple(
        "sp-a",
        "RegisterCommand('rafale', function() for i = 1, 8 do ExecuteCommand('ici ' .. i) end end)",
        "Recues = 0\nRegisterCommand('ici', function() Recues = Recues + 1 end)",
    );
    b.launch();
    b.command("rafale");
    b.rounds(2);
    assert_eq!(b.server_side::<i64>("sp-a", "return Recues"), 5);
    let l = b.text();
    assert_eq!(l.matches("command from player 1 rejected: too many events at once").count(), 1, "{l}");
    for _ in 0..8 {
        b.server_command("ici");
    }
    assert_eq!(b.server_side::<i64>("sp-a", "return Recues"), 13);
}

/// Celui dont les événements dépassent sans répit s'en va, si le serveur l'a voulu ; un répit de deux secondes efface l'ardoise.
#[test]
fn a_player_who_floods_leaves_when_the_server_wants_it() {
    for (seconds, pause, leaves) in [(0, 1000, false), (10, 1000, true), (10, 4000, false)] {
        let mut b = Bench::new();
        b.settings.events_burst = 5.0;
        b.settings.events_per_second = 1.0;
        b.settings.flood_kick = std::time::Duration::from_secs(seconds);
        b.simple("sp-a", "RegisterCommand('rafale', function() for i = 1, 12 do TriggerServerEvent('sp-a:server:recu', i) end end)", "RegisterNetEvent('sp-a:server:recu', function() end)");
        b.launch();
        let mut gone = 0;
        for turn in 1..=14 {
            b.command("rafale");
            b.rounds(2);
            if b.text().contains("player 1 kicked: their events went over the limit for 10 s") {
                gone = turn;
                break;
            }
            b.advance(pause);
        }
        assert_eq!(gone != 0, leaves, "réglé à {seconds} s, un tour toutes les {pause} ms : parti au tour {gone}");
        assert!(!leaves || (10..=12).contains(&gone), "ni avant dix secondes, ni longtemps après : tour {gone}");
    }
}

/// Sa réserve reçoit pour quelques secondes ce qu'il aurait pu envoyer pendant la coupure ; ensuite, la garde revient.
#[test]
fn resume_loses_nothing() {
    let mut b = Bench::new();
    b.settings.events_burst = 5.0;
    b.settings.events_per_second = 1.0;
    b.simple(
        "sp-a",
        "RegisterCommand('rafale', function(_, args)\n\
             for i = 1, tonumber(args[1]) do TriggerServerEvent('sp-a:server:recu', i) end\n\
         end)",
        "Recus = 0\nRegisterNetEvent('sp-a:server:recu', function() Recus = Recus + 1 end)",
    );
    b.launch();
    b.lines();
    // Une coupure de 10 s : la rafale (5) et dix secondes au débit permis (10) passent, le seizième est refusé.
    b.resume(1, 10_000);
    b.command("rafale 16");
    b.rounds(2);
    assert_eq!(b.server_side::<i64>("sp-a", "return Recus"), 15);
    let l = b.lines();
    assert_eq!(l.len(), 1, "{l:?}");
    assert!(l[0].contains("from player 1 rejected: too many events at once"), "{}", l[0]);
    // Le surplus d'une reprise ne dure pas : 11 s plus tard, la rafale seule, comme avant.
    b.resume(1, 10_000);
    b.rounds(1);
    b.advance(11_000);
    b.command("rafale 8");
    b.rounds(2);
    assert_eq!(b.server_side::<i64>("sp-a", "return Recus"), 20);
}

#[test]
fn server_seen_players() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        "RegisterNetEvent('sp-a:client:x', function() end)",
        r#"
        AddEventHandler('playerJoining', function(ancien)
            print('arrive', source, type(source), ancien, GetPlayerName(source), #GetPlayers())
        end)
        AddEventHandler('playerDropped', function(raison) print('part', source, raison, GetPlayerName(source)) end)
        RegisterCommand('qui', function()
            local joueurs = GetPlayers()
            print(#joueurs, type(joueurs[1]), GetNumPlayerIndices(), GetPlayerFromIndex(0), GetPlayerFromIndex(5))
            print(GetPlayerName('1'), GetPlayerName(1), GetPlayerName(7))
            print(GetNumPlayerIdentifiers(1), GetPlayerIdentifier(1, 0), GetPlayerIdentifier(1, 3),
                #GetPlayerIdentifiers(1))
            print(GetPlayerIdentifierByType(1, 'license'), GetPlayerIdentifierByType(1, 'steam'), GetPlayerEndpoint(1))
            print(DoesPlayerExist(1), DoesPlayerExist(2), IsPlayerAceAllowed(1, 'command.qui'), GetPlayerPing(1))
        end)
        RegisterCommand('dehors', function(_, args) DropPlayer(args[1], args[2]) end)
        "#,
    );
    b.launch();
    assert_eq!(b.lines(), ["[sp-a/server] arrive\t1\tnumber\t1\tEssai\t1"]);
    b.server_command("qui");
    assert_eq!(
        b.lines(),
        [
            "[sp-a/server] 1\tstring\t1\t1\tnil",
            "[sp-a/server] Essai\tEssai\tnil",
            "[sp-a/server] 1\tlicense:solo\tnil\t1",
            "[sp-a/server] license:solo\tnil\t127.0.0.1",
            "[sp-a/server] true\tfalse\ttrue\t0",
        ]
    );
    // Le serveur renvoie le joueur : il part, et le client arrête ses ressources.
    assert!(b.runs_side_client("sp-a"));
    b.server_command("dehors 1 \"au revoir\"");
    b.rounds(2);
    let l = b.lines();
    assert_eq!(l[0], "[sp-a/server] part\t1\tau revoir\tEssai");
    assert!(l[1].contains("kicked by the server: au revoir"), "{}", l[1]);
    assert!(!b.runs_side_client("sp-a"));
    assert_eq!(b.server_side::<i64>("sp-a", "return #GetPlayers()"), 0);
    // Un joueur renvoyé n'est plus écouté.
    b.server_command("dehors 1");
    assert!(b.lines().is_empty());
}

/// `playerDropped` : la raison, la ressource qui a renvoyé le joueur (vide sinon), et pourquoi, avec les nombres d'un script converti.
#[test]
fn a_departure_says_who_and_why() {
    let left = |leave: fn(&mut Bench)| {
        let mut b = Bench::new();
        b.simple("sp-a", "", "AddEventHandler('playerDropped', function(reason, by, why) print(reason, by, why) end)
            RegisterCommand('dehors', function(_, args) DropPlayer(args[1], 'au revoir') end)");
        b.launch();
        b.lines();
        leave(&mut b);
        b.rounds(2);
        b.lines().into_iter().find(|l| l.starts_with("[sp-a/server]")).unwrap_or_default()
    };
    assert_eq!(left(|b| b.server_command("dehors 1")), "[sp-a/server] au revoir\tsp-a\t1");
    assert_eq!(left(|b| b.server_command("kick 1 dehors")), "[sp-a/server] dehors\t\t3");
    assert_eq!(left(|b| b.server_command("ban license:solo 1h")).split('\t').next_back(), Some("3"));
    assert_eq!(left(|b| b.client = None), "[sp-a/server] connection closed\t\t5");
    assert_eq!(left(|b| b.server.as_ref().unwrap().stop()), "[sp-a/server] the server is shutting down\t\t7");
}

#[test]
fn unknown_client_command_goes_to_server() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        "RegisterCommand('cl', function(source, args, texte)\n\
             print('client', source, #args, args[1], args[2], texte)\n\
         end)",
        "RegisterCommand('SV', function(source, args, texte)\n\
             print('serveur', source, #args, args[1], args[2], texte)\n\
         end)",
    );
    b.launch();
    b.command("CL un \"deux mots\"");
    b.command("sv un \"deux mots\"");
    b.command("rien-de-connu x");
    b.rounds(2);
    let l = b.lines();
    assert_eq!(l[0], "[sp-a] client\t0\t2\tun\tdeux mots\tCL un \"deux mots\"");
    assert_eq!(l[1], "[sp-a/server] serveur\t1\t2\tun\tdeux mots\tsv un \"deux mots\"");
    assert!(l[2].contains("unknown command: rien-de-connu"), "{}", l[2]);
    // La console du serveur : source 0. ExecuteCommand côté client passe par le même chemin.
    b.server_command("sv");
    assert_eq!(b.lines(), ["[sp-a/server] serveur\t0\t0\tnil\tnil\tsv"]);
    b.client_side::<()>("sp-a", "ExecuteCommand('sv depuis le client')");
    b.rounds(2);
    assert_eq!(b.lines(), ["[sp-a/server] serveur\t1\t3\tdepuis\tle\tsv depuis le client"]);
}

#[test]
fn targeting_luau_channel_and_point() {
    let mut b = Bench::new();
    b.simple("sp-g", "RegisterNetEvent('info', function(m) print(GetPlayerServerId(PlayerId()),m) end)", "N = 0");
    b.launch();
    b.player_second();
    assert!(b.server_side::<bool>("sp-g","return JoinPlayerChannel(2,'nord')"));
    let s = b.server.as_ref().unwrap();
    assert!(s.checked_position(1,crate::world::Position{instance:0,xyz:[1.5,0.,0.]}));
    assert!(s.checked_position(2,crate::world::Position{instance:0,xyz:[1.51,0.,0.]}));
    b.server_side::<()>("sp-g","TriggerClientEventNear('info',0,0,0,0,1.5,'proche')\nTriggerClientEventInChannel('info',0,'nord','canal')");
    b.round();
    assert_eq!(b.lines(), ["[sp-g] 1\tproche","[sp-g] 2\tcanal"]);
    assert!(s.checked_position(2,crate::world::Position{instance:1,xyz:[0.,0.,0.]}));
    b.server_side::<()>("sp-g","TriggerClientEventInChannel('info',0,'nord','ancien')\nTriggerClientEventNear('info',1,0,0,0,1.5,'instance')");
    b.round();
    assert_eq!(b.lines(), ["[sp-g] 2\tinstance"]);
    assert!(b.client_side::<bool>("sp-g","return TriggerClientEventNear==nil and JoinPlayerChannel==nil"));
}

#[test]
fn offset_decoding_guard_refusal() {
    use crate::transport::{Target,Message};
    let mut b = Bench::new();
    b.simple("sp-g", "RegisterNetEvent('vide') RegisterNetEvent('ecoute', function() end)", "N = 0");
    b.launch();
    let s = b.server.as_ref().unwrap().engine();
    for name in ["inconnu","vide","ecoute"] {
        s.send(Target::Player(1),Message::Event {name:name.into(),payload:std::sync::Arc::from([0xc1])});
    }
    b.round();
    let l=b.lines();
    assert_eq!(l.len(),2,"{l:?}");
    assert!(l[0].contains("inconnu") && l[0].contains("no resource"));
    assert!(l[1].contains("ecoute") && l[1].contains("cannot decode arguments"));
}

#[test]
fn network_time_status_in_lua_follows_the_shared_clock() {
    type Status = (i64, i64, i64, i64, bool, i64);
    let code = "return GetNetworkTimeStatus()";
    let mut b = Bench::new();
    b.simple("sp-t", "local t = GetNetworkTimeStatus()", "local t = GetNetworkTimeStatus()");
    b.launch();
    b.rounds(10);
    b.advance(50);
    assert_eq!(b.server_side::<Status>("sp-t", code), (50, 0, 0, 0, true, 0));
    assert_eq!(b.client_side::<Status>("sp-t", code), (50, 50, 0, 0, true, 0));
    // Sans nouveau tour du serveur, le client atteint la limite de la première réponse.
    b.clock.advance(std::time::Duration::from_millis(2_000));
    assert_eq!(b.client_side::<Status>("sp-t", code), (2_000, 2_050, 0, 50, false, 50));
    assert_eq!(b.client_side::<i64>("sp-t", "return GetNetworkTime()"), 2_000);
    assert_eq!(b.server_side::<Status>("sp-t", code), (2_050, 0, 0, 0, true, 0));
    b.rounds(3);
    assert_eq!(b.client_side::<Status>("sp-t", code), (2_050, 0, 0, 0, true, 0));

    let mut alone = Bench::new();
    alone.simple("sp-s", "local t = GetNetworkTimeStatus()", "");
    alone.launch_client_alone();
    assert!(alone.client_side::<bool>("sp-s", "return select('#', GetNetworkTimeStatus()) == 6 and GetNetworkTimeStatus() == nil"));
}

#[test]
fn distinct_clock_rounds_lua() {
    let mut b = Bench::new();
    b.simple("sp-t", "local t = GetServerTick()", "local t = GetNetworkTime()");
    b.launch();
    for _ in 0..10 { b.round(); }
    assert_eq!(b.server_side::<i64>("sp-t","return GetServerTick()"),0);
    assert_eq!(b.client_side::<i64>("sp-t","return GetNetworkTime()"),0);
    b.advance(50);
    assert_eq!(b.server_side::<i64>("sp-t","return GetServerTick()"),3);
    assert_eq!(b.client_side::<i64>("sp-t","return GetServerTick()"),3);
    assert_eq!(b.client_side::<i64>("sp-t","return GetNetworkTime()"),50);

    let mut alone = Bench::new();
    alone.simple("sp-s", "local t = GetNetworkTime()", "");
    alone.launch_client_alone();
    assert!(alone.client_side::<bool>("sp-s","return GetNetworkTime()==nil and GetServerTick()==nil"));
}

/// L'heure du serveur publiée par la couche client, lue d'un autre fil.
#[test]
fn server_clock_follows_the_server() {
    let mut b = Bench::new();
    b.simple("sp-t", "", "");
    b.launch();
    let clock = b.client.as_ref().unwrap().server_clock();
    b.rounds(10);
    b.advance(50);
    assert_eq!(clock.hz(), Some(60));
    let (tick, offset_us) = clock.now().unwrap();
    assert_eq!(tick, 3);
    assert!(offset_us < 16_667, "{offset_us}");
    let c = clock.clone();
    assert_eq!(std::thread::spawn(move || c.now().map(|t| t.0)).join().unwrap(), Some(3));
    assert_eq!(clock.at(clock.local_us() + 1_000_000).map(|t| t.0), Some(63));
}

#[test]
fn cadence_announced_and_first_round_client() {
    for (text,hz) in [("30",30),("120",120),("121",60)] {
        let mut b = Bench::new();
        b.simple("sp-t", "local t = GetNetworkTime()", "local t = GetServerTick()");
        b.write("resources.cfg",&format!("set scripting_serverTickRate {text}\nensure sp-t\n"));
        b.launch();
        b.advance(1000);
        // Au plus quatre pas de rattrapage par tour serveur. Aucun réveil de Wait ajouté.
        b.rounds(32);
        assert_eq!(b.server_side::<i64>("sp-t","return GetServerTick()"),hz);
        b.advance(501);
        b.rounds(32);
        b.advance(501);
        b.rounds(32);
        let time: i64 = b.client_side("sp-t","return GetNetworkTime()");
        assert_eq!(time,2002);
    }
}

/// Une valeur refusée ne change ni la cadence ni la convar.
#[test]
fn cadence_follows_its_convar_in_progress_session() {
    let mut b = Bench::new();
    b.simple("sp-t", "local t = GetNetworkTime()", "local t = GetServerTick()");
    b.write("resources.cfg", "set scripting_serverTickRate 30\nensure sp-t\n");
    b.launch();
    b.advance(1000);
    b.rounds(32);
    // `GetServerTick()` compte les tours du serveur : 30 en une seconde à 30 Hz.
    assert_eq!(b.server_side::<i64>("sp-t", "return GetServerTick()"), 30);
    b.server_command("set scripting_serverTickRate 120");
    b.rounds(8);
    // Aucun rattrapage : la nouvelle grille repart du tour en cours.
    assert_eq!(b.server_side::<i64>("sp-t", "return GetServerTick()"), 30);
    b.advance(1000);
    b.rounds(64);
    assert_eq!(b.server_side::<i64>("sp-t", "return GetServerTick()"), 150);
    assert_eq!(b.server_side::<String>("sp-t", "return GetConvar('scripting_serverTickRate', '')"), "120");
    b.server_command("set scripting_serverTickRate 500");
    b.advance(500);
    b.rounds(64);
    assert_eq!(b.server_side::<i64>("sp-t", "return GetServerTick()"), 210);
    assert_eq!(b.server_side::<String>("sp-t", "return GetConvar('scripting_serverTickRate', '')"), "120");
    assert!(b.text().contains("scripting_serverTickRate expects an integer from 30 to 120 Hz"), "{}", b.text());
}

#[test]
fn without_server_event_network_is_lost_and_c_is_says() {
    let mut b = Bench::new();
    b.simple("sp-a", "TriggerServerEvent('sp-a:server:x', 1)\nprint('le script continue')", "");
    b.launch_client_alone();
    let l = b.lines();
    assert!(l[0].contains("event 'sp-a:server:x' dropped: no remote endpoint is connected"), "{}", l[0]);
    assert_eq!(l[1], "[sp-a] le script continue");
}

/// Même quand des messages attendent, pour que le fil des scripts batte entre deux ; la suite se lit ensuite, dans
/// l'ordre, sans perte.
#[test]
fn server_receive_yields_after_its_time() {
    let mut b = Bench::with_clock(crate::clock::Clock::real());
    b.settings.events_per_second = 1.0e12;
    b.settings.events_burst = 1.0e12;
    b.settings.bytes_per_second = 1.0e12;
    b.settings.bytes_burst = 1.0e12;
    b.simple(
        "sp-a",
        "RegisterCommand('inonder', function() for i = 1, 20000 do TriggerServerEvent('sp-a:n', i) end end)",
        "local attendu = 1\n\
         RegisterNetEvent('sp-a:n', function(i) if i == attendu then attendu = attendu + 1 end end)\n\
         function Attendu() return attendu end",
    );
    b.launch();
    b.command("inonder");
    b.client.as_ref().unwrap().tick();
    let server = b.server.as_ref().unwrap();
    let mut calls = 0;
    loop {
        server.receive();
        calls += 1;
        if !server.interrupted_reception() {
            break;
        }
        assert!(calls < 100_000);
    }
    assert!(calls > 1, "20 000 événements lus d'un seul appel");
    assert_eq!(b.server_side::<i64>("sp-a", "return Attendu()"), 20001);
}

/// Un vecteur dans une table globale, envoyé du serveur au joueur dans une table (signalé le 15/12/2026).
#[test]
fn a_vector_inside_a_table_crosses_the_network() {
    let mut b = Bench::new();
    b.simple(
        "sp-v",
        r#"
        RegisterNetEvent('sp-v:client:lieux', function(t)
            print(type(t.depart), t.depart.y, t.liste[1].z)
        end)
        CreateThread(function() TriggerServerEvent('sp-v:server:pret') end)
        "#,
        r#"
        Lieux = { depart = vector3(1.5, 2.5, 3.5), liste = { vector3(4, 5, 6) } }
        RegisterNetEvent('sp-v:server:pret', function()
            print(Lieux.depart.y)
            TriggerClientEvent('sp-v:client:lieux', source, Lieux)
        end)
        "#,
    );
    b.launch();
    b.rounds(3);
    assert_eq!(b.lines(), ["[sp-v/server] 2.5", "[sp-v] vector\t2.5\t6"]);
}
