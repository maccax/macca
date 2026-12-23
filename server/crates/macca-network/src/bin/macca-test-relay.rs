//! Le relais d'essai, une liaison qu'on coupe à la main pour essayer la reprise avec le vrai jeu, sans toucher au
//! réseau du PC : il écoute sur 127.0.0.1 seulement (`MACCA_SERVEUR=127.0.0.1:30131` pour le jeu). Console :
//! `cut <seconds>`, `cut` jusqu'à `restore`, `quit`. Sortie : 0 à la fin, 2 arguments faux ou écoute impossible.
//! Une liaison lointaine : `--round-trip <ms>` (la moitié dans chaque sens), `--jitter <ms>` (0 à cette valeur, par paquet et par sens),
//! `--losses <pour cent>`.

use std::io::BufRead;
use std::net::SocketAddr;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, Instant};

use macca_network::simulator::{Profile, Relay};

const RATE_EVERY: Duration = Duration::from_secs(5);

fn parse_arguments() -> Result<(SocketAddr, SocketAddr, Profile), String> {
    let mut way = Profile::PERFECT;
    let (mut listen, mut server): (SocketAddr, SocketAddr) =
        (([127, 0, 0, 1], 30131).into(), ([127, 0, 0, 1], 30121).into());
    let mut raw = std::env::args().skip(1);
    while let Some(name) = raw.next() {
        let value = raw.next().ok_or_else(|| format!("{name} : une valeur est attendue"))?;
        let address = || value.parse::<SocketAddr>().map_err(|e| format!("{name} {value} : {e}"));
        match name.as_str() {
            "--listen" => listen = address()?,
            "--server" => server = address()?,
            "--round-trip" | "--jitter" | "--losses" => {
                let n = value.parse::<f64>().ok().filter(|n| (0.0..=2000.0).contains(n)).ok_or_else(|| format!("{name} {value} : un nombre est attendu"))?;
                match name.as_str() {
                    "--round-trip" => (way.min_delay, way.max_delay) = (Duration::from_secs_f64(n / 2000.0), Duration::from_secs_f64(n / 2000.0)),
                    "--jitter" => way.jitter = Duration::from_secs_f64(n / 1000.0),
                    _ => way.losses = (n / 100.0).min(1.0),
                }
            }
            other => return Err(format!("argument inconnu : {other}")),
        }
    }
    // Un outil d'essai : rien n'écoute ni ne part hors de ce PC.
    if !listen.ip().is_loopback() || !server.ip().is_loopback() {
        return Err(format!("{listen} et {server} : le relais ne travaille que sur la boucle locale (127.0.0.1)"));
    }
    Ok((listen, server, way))
}

fn main() -> ExitCode {
    let (listen, server, way) = match parse_arguments() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("macca-test-relay : {e}");
            eprintln!("usage : macca-test-relay [--listen 127.0.0.1:30131] [--server 127.0.0.1:30121] [--round-trip 228] [--jitter 20] [--losses 1]");
            return ExitCode::from(2);
        }
    };
    let relay = match Relay::launch_on(listen, server, way, way, 1) {
        Ok(r) => Arc::new(r),
        Err(e) => {
            eprintln!("macca-test-relay : l'écoute sur {listen} est impossible ({e})");
            return ExitCode::from(2);
        }
    };
    let start = Instant::now();
    let tell = move |text: &str| println!("[{:8.3} s] {text}", start.elapsed().as_secs_f64());
    tell(&format!(
        "relais à l'écoute sur {} vers le serveur {server} : MACCA_SERVEUR={} (la même clé que le serveur)",
        relay.address(),
        relay.address()
    ));
    tell("commandes : « cut <secondes> », « cut », « restore », « quit »");
    // Le débit, pour mesurer ce que coûte un partage.
    let r = relay.clone();
    std::thread::spawn(move || {
        let mut before = r.offered_bytes();
        loop {
            std::thread::sleep(RATE_EVERY);
            let now = r.offered_bytes();
            let [up, down] = [0, 1].map(|k| (now[k] - before[k]) as f64 / 1000.0 / RATE_EVERY.as_secs_f64());
            println!("[{:8.3} s] débit : {up:.1} ko/s vers le serveur, {down:.1} ko/s vers le joueur", start.elapsed().as_secs_f64());
            before = now;
        }
    });
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            ["cut"] => {
                relay.cut(true);
                tell("liaison coupée (« restore » pour la rétablir)");
            }
            ["cut", seconds] => match seconds.replace(',', ".").parse::<f64>() {
                Ok(s) if s > 0.0 && s <= 3600.0 => {
                    relay.cut(true);
                    tell(&format!("liaison coupée pour {s} s"));
                    let r = relay.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_secs_f64(s));
                        r.cut(false);
                        println!("[{:8.3} s] liaison rétablie", start.elapsed().as_secs_f64());
                    });
                }
                _ => tell("« cut <secondes> » : un nombre de secondes, de 0 à 3 600"),
            },
            ["restore"] => {
                relay.cut(false);
                tell("liaison rétablie");
            }
            ["quit"] => break,
            [] => {}
            _ => tell("commandes : « cut <secondes> », « cut », « restore », « quit »"),
        }
    }
    let c = relay.counters();
    tell(&format!("fin : {} paquet(s) passé(s), {} perdu(s), {} jeté(s) par les coupures", c.passes, c.lost, c.cuts));
    ExitCode::SUCCESS
}
