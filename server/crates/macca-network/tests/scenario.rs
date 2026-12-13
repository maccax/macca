//! Un serveur et deux clients d'essai, la couche des scripts des deux côtés, reliés par QUIC sur ce PC puis à travers
//! un mauvais réseau simulé : arrivée, événements, `GlobalState`, convars répliquées, expulsion, départ.

mod shared;

use std::time::{Duration, Instant};

use shared::{TestClient, Lines, TestServer, wait_until};
use macca_network::simulator::{Profile, Relay};
use macca_network::{Closing, Settings};

/// Le scénario, le même sur ce PC et à travers le mauvais réseau.
fn unfold(s: &TestServer, a: &mut TestClient, b: &TestClient, delay: Duration, burst: u32, request: u32) {
    let start = Instant::now();
    // L'arrivée : le numéro donné par le serveur, l'identifiant prouvé par la connexion (pas celui que dit le joueur).
    let (ia, ib) = (a.monitor.player(), b.monitor.player());
    s.lines.wait(&format!("arrive\t{ia}\tAlice\tip:127.0.0.1"), delay);
    s.lines.wait(&format!("arrive\t{ib}\tBob\tip:127.0.0.1"), delay);
    for c in [&*a, b] {
        // La convar répliquée à l'arrivée ; l'état global lu dans l'ordre des événements.
        c.lines.wait("couleur\tbleu", delay);
        c.lines.wait("feu\trouge", delay);
        c.lines.wait("réponse\tSALUT\tvert", delay);
    }
    s.lines.wait(&format!("bonjour de\t{ia}\tsalut"), delay);
    s.lines.wait(&format!("bonjour de\t{ib}\tsalut"), delay);
    println!("arrivées et premiers échanges : {:.2} s", start.elapsed().as_secs_f64());

    // Le serveur à tous, d'un coup : chaque numéro arrive, une fois, dans l'ordre.
    let t = Instant::now();
    s.command(&format!("rafale {burst}"));
    a.lines.wait(&format!("reçu\t{burst}"), delay);
    b.lines.wait(&format!("reçu\t{burst}"), delay);
    println!("rafale de {burst} événements à deux joueurs : {:.2} s", t.elapsed().as_secs_f64());

    // Chaque joueur au serveur.
    let t = Instant::now();
    s.command(&format!("demander {request}"));
    s.lines.wait(&format!("reçu de\t{ia}\t{request}"), delay);
    s.lines.wait(&format!("reçu de\t{ib}\t{request}"), delay);
    println!("{request} événements de chaque joueur au serveur : {:.2} s", t.elapsed().as_secs_f64());
    for (who, l) in [("serveur", &s.lines), ("Alice", &a.lines), ("Bob", &b.lines)] {
        assert_eq!(l.count("désordre"), 0, "{who} : {:#?}", l.all());
    }

    // Une convar changée en cours de partie.
    s.command("setr networkTest_color vert");
    for c in [&*a, b] {
        wait_until("la convar changée", delay, || {
            c.command("couleur");
            std::thread::sleep(Duration::from_millis(50));
            c.lines.count("couleur\tvert") > 0
        });
    }

    // L'expulsion : le serveur la voit tout de suite, le joueur la lit, puis sa connexion se ferme.
    s.command(&format!("dehors {ib} \"au revoir\""));
    s.lines.wait(&format!("part\t{ib}\tau revoir"), delay);
    b.lines.wait("kicked by the server: au revoir", delay);
    wait_until("la connexion de Bob fermée", delay, || b.monitor.closing().is_some());
    println!("fermeture vue par Bob : {:?}", b.monitor.closing());

    // Le départ.
    a.stop();
    let part = s.lines.wait(&format!("part\t{ia}\t"), delay + Duration::from_secs(25));
    println!("départ vu par le serveur : {part}");
    wait_until("plus aucun joueur", delay, || s.monitor.players().is_empty());
    // Rien de ce que le serveur a écrit n'est une erreur de transport.
    assert_eq!(s.lines.count("message not sent"), 0, "{:#?}", s.lines.all());
    println!("scénario complet : {:.2} s", start.elapsed().as_secs_f64());
}

fn show(who: &str, lines: &Lines) {
    println!("--- {who}");
    for l in lines.all() {
        println!("  {l}");
    }
}

#[test]
fn server_and_two_clients_on_this_pc() {
    let s = TestServer::launch(Settings::default());
    let mut a = TestClient::launch("Alice", s.address, s.key, Settings::default());
    let b = TestClient::launch("Bob", s.address, s.key, Settings::default());
    unfold(&s, &mut a, &b, Duration::from_secs(10), 2000, 1000);
    // Sur ce PC, rien ne se perd : l'expulsion ferme la connexion avec son code et sa raison, et le départ est dit par
    // le joueur lui-même.
    assert_eq!(b.monitor.closing(), Some((Some(Closing::Kick), "au revoir".to_owned())));
    s.lines.wait(&format!("part\t{}\tExiting", a.monitor.player()), Duration::from_secs(1));
}

#[test]
fn network_bad_through() {
    // 300 à 500 ms d'aller-retour, 5 % de pertes et 2 % de paquets doublés, dans chaque sens.
    let profile = Profile::half(Duration::from_millis(300), Duration::from_millis(500), 0.05, 0.02);
    // Une perte de connexion se voit en 10 s plutôt qu'en 20 : l'essai reste court si le dernier paquet se perd.
    let network = Settings { inactivity_delay: Duration::from_secs(10), ..Settings::default() };
    let s = TestServer::launch(network.clone());
    let relay_a = Relay::launch(s.address, profile, profile, 1).unwrap();
    let b_relay = Relay::launch(s.address, profile, profile, 2).unwrap();
    let t = Instant::now();
    let mut a = TestClient::launch("Alice", relay_a.address(), s.key, network.clone());
    let b = TestClient::launch("Bob", b_relay.address(), s.key, network.clone());
    println!("deux connexions à travers le relais : {:.2} s", t.elapsed().as_secs_f64());
    unfold(&s, &mut a, &b, Duration::from_secs(60), 1000, 500);
    let (ca, cb) = (relay_a.counters(), b_relay.counters());
    println!("relais de Alice : {ca:?}");
    println!("relais de Bob : {cb:?}");
    assert!(ca.lost > 0 && ca.unordered > 0 && cb.lost > 0, "le relais a bien abîmé la liaison");
    show("serveur", &s.lines);
}
