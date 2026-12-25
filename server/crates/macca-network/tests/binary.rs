//! Le client d'essai, le vrai binaire : deux processus reliés à un serveur d'essai sur ce PC. L'un est renvoyé (code de
//! sortie 3), l'autre quitte à la fin de sa durée (code 0, le serveur voit « Exiting »).

mod shared;

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::time::Duration;

use shared::TestServer;
use macca_network::Settings;

#[test]
fn two_clients_test_in_process() {
    let s = TestServer::launch(Settings::default());
    let launch = |name: &str, duration: &str| {
        Command::new(env!("CARGO_BIN_EXE_macca-test-client"))
            .args(["--server", &s.address.to_string(), "--key", &s.key.to_string(), "--name", name, "--duration", duration])
            .args(["--command", "couleur"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap()
    };
    let a = launch("Alice", "6");
    let b = launch("Bob", "60");
    let d = Duration::from_secs(20);
    let b_arrival = s.lines.wait("\tBob\t", d);
    let id_b: u32 = b_arrival.split('\t').nth(1).unwrap().parse().unwrap();
    let arrival_a = s.lines.wait("\tAlice\t", d);
    let id_a: u32 = arrival_a.split('\t').nth(1).unwrap().parse().unwrap();
    s.lines.wait(&format!("bonjour de\t{id_b}\tsalut"), d);
    s.command(&format!("dehors {id_b} \"fin de l'essai\""));
    let b_output = b.wait_with_output().unwrap();
    let b_text = String::from_utf8_lossy(&b_output.stdout);
    assert_eq!(b_output.status.code(), Some(3), "{b_text}");
    for expected in ["couleur\tbleu", "feu\trouge", "réponse\tSALUT\tvert", "kicked by the server: fin de l'essai"] {
        assert!(b_text.contains(expected), "« {expected} » attendu :\n{b_text}");
    }
    let output_a = a.wait_with_output().unwrap();
    let text_a = String::from_utf8_lossy(&output_a.stdout);
    assert_eq!(output_a.status.code(), Some(0), "{text_a}");
    assert!(text_a.contains("réponse\tSALUT\tvert") && text_a.contains("mesures : aller-retour"), "{text_a}");
    s.lines.wait(&format!("part\t{id_a}\tExiting"), d);
    s.lines.wait(&format!("part\t{id_b}\tfin de l'essai"), d);
    // Une clé fausse : refusé avant tout, code 2.
    let mut fake = s.key;
    fake.0[5] ^= 1;
    let refusal = Command::new(env!("CARGO_BIN_EXE_macca-test-client"))
        .args(["--server", &s.address.to_string(), "--key", &fake.to_string()])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&refusal.stdout);
    assert_eq!(refusal.status.code(), Some(2), "{text}");
    assert!(text.contains("server key refused"), "{text}");
}

/// Deux fois de suite avec la même réserve : la première télécharge tout, la seconde rien.
#[test]
fn client_test_takes_its_resources_at_server() {
    use shared::content::{ContentServer, content_folder};
    let d = tempfile::tempdir().unwrap();
    let (data, reserve) = (d.path().join("data"), d.path().join("reserve"));
    content_folder(&data, 32 << 10);
    let s = ContentServer::launch(&data, Settings::default());
    let launch = || {
        let mut client = Command::new(env!("CARGO_BIN_EXE_macca-test-client"))
            .args(["--server", &s.address.to_string(), "--key", &s.key.to_string(), "--duration", "60"])
            .arg("--cache")
            .arg(&reserve)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        // Il part dès qu'il a tout dit : une durée fixe est trop courte sur un PC plein, trop longue ailleurs.
        let mut lines = BufReader::new(client.stdout.take().unwrap()).lines().map_while(Result::ok);
        let mut missing = vec!["client\tversion\t1\tlib", "gros\t32768", "pong\t1", "serveur lisible\tfalse"];
        let mut text = String::new();
        while !missing.is_empty()
            && let Some(line) = lines.next()
        {
            missing.retain(|expected| !line.contains(expected));
            text += &(line + "\n");
        }
        let _ = writeln!(client.stdin.take().unwrap());
        text.extend(lines.map(|line| line + "\n"));
        assert_eq!((client.wait().unwrap().code(), missing), (Some(0), vec![]), "{text}");
        text
    };
    let first = launch();
    assert!(first.contains("0 ressource(s) lisible(s) avant l'accueil, 5 objet(s) reçu(s)"), "{first}");
    let second = launch();
    assert!(second.contains("0 ressource(s) lisible(s) avant l'accueil, 0 objet(s) reçu(s), 0 octets"), "{second}");
    // Les deux options à la fois : refusé.
    let refusal = Command::new(env!("CARGO_BIN_EXE_macca-test-client"))
        .args(["--server", &s.address.to_string(), "--key", &s.key.to_string(), "--resources", "x", "--cache", "y"])
        .output()
        .unwrap();
    assert_eq!(refusal.status.code(), Some(2));
}
