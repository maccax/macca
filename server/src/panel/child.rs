//! Le bout du serveur : ce que la console web demande, et ce qu'il lui dit. Tout se lit dans des relevés que le serveur tient déjà ; personne ne regarde, rien ne se calcule. Ses lignes, elle les lit dans son journal (`tail.rs`).

use std::collections::{BTreeMap, BTreeSet};
use std::io::PipeWriter;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use macca_resources::client::Snapshot;
use macca_resources::resmon::Found;
use macca_resources::server::Input;
use serde_json::{Value, json};

use super::room::idle;
use super::{questions, tubes};
use crate::console::{COMMANDS, Console};
use crate::firewall::Closed;
use crate::web::Numbers;

const SECOND: Duration = Duration::from_secs(1);

/// Ce que demande le surveillant, et que dit l'autre fil.
enum Say {
    Watch(bool),
    Answer(Value),
}

/// Ce que ce serveur montre à sa console.
pub struct Shown {
    pub name: String,
    pub slots: usize,
    /// Celui des joueurs, et ce que le pare-feu leur en ferme.
    pub port: u16,
    pub firewall: Closed,
    /// Les chiffres du moment, ceux de `/metrics`.
    pub numbers: Box<dyn Fn() -> Numbers + Send>,
    /// Le catalogue, et ce qu'est chaque ressource quand elle ne tourne pas : `stopped`, ou `failed`.
    pub known: Box<dyn Fn() -> Vec<(String, &'static str)> + Send>,
}

/// Relie ce serveur à la console web de son surveillant ; `console` : ce que fait une ligne tapée dans sa fenêtre.
pub fn attach(name: &str, shown: Shown, console: Arc<Console>) {
    let Some((read, write)) = tubes::received(name) else { return };
    let (say, said) = channel();
    let snapshot = console.snapshot.clone();
    let hears = move || {
        tubes::each(read, |ask| {
            let word = |key: &str| ask.get(key).and_then(Value::as_str).unwrap_or_default();
            // De loin, une ligne part avec les droits de qui l'a tapée.
            let run = |line: &str| match questions::read(&ask) {
                Some(by) => console.run_for(&by, line),
                None => drop(console.run(line)),
            };
            match word("do") {
                "command" => run(word("line")),
                "may" => {
                    let rights = ask.get("rights").and_then(Value::as_array).into_iter().flatten().filter_map(|r| r.as_str().map(str::to_owned)).collect();
                    let yes = questions::read(&ask).map(|by| console.may(&by, rights)).unwrap_or_default();
                    let _ = say.send(Say::Answer(json!({ "answer": ask.get("id"), "yes": yes })));
                }
                "why" => run(&format!("why \"{}\" {}", word("resource"), ask.get("seconds").and_then(Value::as_u64).unwrap_or(10))),
                "stop" => {
                    let _ = console.inputs.send(Input::Stop);
                }
                "door" => {
                    let port = ask.get("port").and_then(Value::as_u64).and_then(|p| p.try_into().ok()).unwrap_or(0);
                    let _ = console.inputs.send(Input::Door(port));
                }
                "watch" => {
                    let on = ask.get("on") == Some(&Value::Bool(true));
                    let _ = console.inputs.send(Input::Watch(on));
                    let _ = say.send(Say::Watch(on));
                }
                _ => {}
            }
        });
    };
    let _ = std::thread::Builder::new().name("console-asks".into()).spawn(hears);
    let _ = std::thread::Builder::new().name("console-says".into()).spawn(move || speak(write, &said, &shown, &snapshot));
}

/// Écrit au surveillant : ses chiffres chaque seconde, une réponse aussitôt.
fn speak(mut to: PipeWriter, said: &Receiver<Say>, shown: &Shown, snapshot: &Mutex<Snapshot>) {
    let mut watching = false;
    let mut before: Option<(Instant, Numbers)> = None;
    let mut hello = Value::Null;
    let mut worked = Duration::ZERO;
    let mut next = Instant::now();
    loop {
        match said.recv_timeout(next.saturating_duration_since(Instant::now())) {
            Ok(Say::Watch(on)) => (watching, before) = (on, None),
            Ok(Say::Answer(answer)) => {
                if tubes::send(&mut to, &answer).is_err() {
                    return;
                }
            }
            // Le surveillant est parti.
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {}
        }
        // Des messages qui se suivent ne retardent pas son signe de vie.
        if Instant::now() < next {
            continue;
        }
        next = Instant::now() + SECOND;
        let (commands, load, longest, found) = {
            let mut s = snapshot.lock().unwrap_or_else(|e| e.into_inner());
            (s.commands.clone(), s.load.read(), s.load.take_longest(), s.found.take())
        };
        // Celles des ressources, puis celles du serveur.
        let commands: BTreeSet<&str> = commands.iter().map(String::as_str).chain(COMMANDS).collect();
        let mut news = Vec::new();
        let now = json!({ "name": shown.name, "version": env!("CARGO_PKG_VERSION"), "slots": shown.slots, "port": shown.port, "shut": shown.firewall.now(), "commands": commands });
        if now != hello {
            hello = now;
            news.push(json!({ "hello": hello }));
        }
        let n = (shown.numbers)();
        // Le fil des scripts travaille au moins une fois par seconde : s'il n'a rien fait depuis la dernière fois, il est arrêté quelque part, et on ne dit pas qu'il vit.
        if load.busy != worked {
            worked = load.busy;
            news.push(json!({ "alive": { "players": n.players, "waiting": n.waiting } }));
        }
        if let Some(found) = found {
            news.push(why(&found));
        }
        if watching {
            let at = Instant::now();
            if let Some((then, old)) = &before {
                news.extend(rates(old, &n, (at - *then).as_secs_f64(), longest, &(shown.known)()));
            }
            before = Some((at, n));
        }
        if news.iter().any(|m| tubes::send(&mut to, m).is_err()) {
            return;
        }
    }
}

fn why(f: &Found) -> Value {
    let time: Vec<Value> = f.time.iter().map(|w| json!({ "where": w.place, "kind": w.kind, "rate": w.rate, "each": w.each, "share": w.share })).collect();
    let sends: Vec<Value> = f.sends.iter().map(|s| json!({ "name": s.name, "kind": s.kind, "rate": s.rate, "players": s.players, "bytes": s.bytes })).collect();
    json!({ "why": { "resource": f.resource, "seconds": f.seconds.round() as u64, "time": time, "sends": sends } })
}

/// Les chiffres par seconde, d'après deux relevés.
fn rates(old: &Numbers, new: &Numbers, seconds: f64, longest: u64, known: &[(String, &'static str)]) -> [Value; 2] {
    let per = |new: u64, old: u64| (new.saturating_sub(old) as f64 / seconds).round() as u64;
    let sent: BTreeMap<&str, u64> = old.resources.iter().map(|r| (r.resource.as_str(), r.sent)).collect();
    let lines: Vec<(&macca_resources::ResmonLine, u64)> = new.resources.iter().map(|r| (r, per(r.sent, sent.get(r.resource.as_str()).copied().unwrap_or(r.sent)))).collect();
    let ours: u64 = lines.iter().map(|(_, sent)| sent).sum();
    // Le port web ne passe pas par la connexion du jeu ; les fichiers du jeu, si.
    let all = per(new.traffic.sent + new.traffic.web, old.traffic.sent + old.traffic.web);
    let files = per(new.traffic.web + new.traffic.files, old.traffic.web + old.traffic.files);
    let packets = new.traffic.sent_packets.saturating_sub(old.traffic.sent_packets);
    let lost = new.traffic.lost_packets.saturating_sub(old.traffic.lost_packets);
    let mut trips = new.round_trips.clone();
    trips.sort_unstable();
    let numbers = json!({
        "busy": new.load.busy.saturating_sub(old.load.busy).as_secs_f64() / seconds,
        "longest": longest,
        "sent": { "resources": ours, "game": all.saturating_sub(ours + files), "files": files },
        "trip": trips.get(trips.len() / 2).map_or(0, |t| t.as_millis() as u64),
        "lost": if packets == 0 { 0.0 } else { lost as f64 / packets as f64 },
        "memory": new.process.as_ref().map_or(0, |p| p.memory),
    });
    let running: Vec<Value> = lines
        .iter()
        .map(|(r, sent)| json!({ "name": r.resource, "state": "started", "mean": r.us_mean, "longest": r.max_us, "memory": r.memory, "sent": sent, "errors": r.errors }))
        .collect();
    let others = known.iter().filter(|(name, _)| !new.resources.iter().any(|r| r.resource == *name)).map(|(name, state)| idle(name, state));
    [json!({ "numbers": numbers }), json!({ "resources": running.into_iter().chain(others).collect::<Vec<_>>() })]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(busy_ms: u64, sent: u64, files: u64, garage: u64) -> Numbers {
        let line = |name: &str, sent| macca_resources::ResmonLine {
            resource: name.into(), server: true, us_mean: 5_120.0, max_us: 11_020, total_us: 0, memory: 1 << 20, sent, errors: 3, us_cleanup: 0, threads: 0, handlers: 0,
        };
        let mut n = Numbers { resources: vec![line("garage", garage), line("neuve", 9_999)], round_trips: [30, 200, 45].map(Duration::from_millis).to_vec(), ..Numbers::default() };
        n.load.busy = Duration::from_millis(busy_ms);
        // La moitié des fichiers par le port web, l'autre par la connexion du jeu.
        (n.traffic.sent, n.traffic.files, n.traffic.web) = (sent - files / 2, files / 2, files / 2);
        (n.traffic.sent_packets, n.traffic.lost_packets) = (sent / 1_000, sent / 100_000);
        n
    }

    /// Deux relevés à deux secondes d'écart : des débits par seconde, et chaque octet compté une fois.
    #[test]
    fn numbers_are_per_second_and_stopped_resources_are_there_too() {
        let (mut old, new) = (numbers(1_000, 0, 0, 0), numbers(1_760, 4_000_000, 400_000, 1_600_000));
        // Une ressource qui vient de démarrer : son total d'avant n'est pas connu, elle n'a encore rien envoyé.
        old.resources.truncate(1);
        let [n, r] = rates(&old, &new, 2.0, 13_800, &[("arretee", "stopped"), ("garage", "stopped"), ("neuve", "stopped"), ("cassee", "failed")].map(|(n, s)| (n.to_owned(), s)));
        let n = &n["numbers"];
        assert_eq!(n["sent"], json!({ "resources": 800_000, "game": 1_000_000, "files": 200_000 }), "le reste est au jeu : {n}");
        assert!((n["busy"].as_f64().unwrap() - 0.38).abs() < 1e-9 && n["longest"] == 13_800 && n["trip"] == 45 && n["lost"] == 0.01, "{n}");
        let r = r["resources"].as_array().unwrap();
        assert_eq!(r.iter().map(|r| (r["name"].as_str().unwrap(), r["state"].as_str().unwrap(), r["sent"].as_u64().unwrap())).collect::<Vec<_>>(),
            [("garage", "started", 800_000), ("neuve", "started", 0), ("arretee", "stopped", 0), ("cassee", "failed", 0)]);
        assert_eq!(rates(&new, &old, 1.0, 0, &[])[0]["numbers"]["sent"]["resources"], 0, "un compte remis à zéro ne fait pas un débit fou");
    }
}
