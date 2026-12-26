//! Le bout du serveur : ce que la console web demande, et ce qu'il lui dit. Tout se lit dans des relevés que le serveur tient déjà ; personne ne regarde, rien ne se calcule. Ses lignes, elle les lit dans son journal (`tail.rs`).

use std::collections::{BTreeMap, BTreeSet};
use std::io::PipeWriter;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use macca_resources::Wish;
use macca_resources::client::{PublicPlayer, Snapshot};
use macca_resources::resmon::Found;
use macca_resources::server::Input;
use macca_resources::visits::{Decided, Visits, What};
use serde_json::{Value, json};

use super::here::Ask;
use super::room::idle;
use super::{questions, tubes};
use crate::console::{COMMANDS, Console};
use crate::firewall::Closed;
use crate::web::Numbers;

const SECOND: Duration = Duration::from_secs(1);
/// Les allers et retours de tous les joueurs, une fois sur tant de secondes : ils bougent peu.
const TRIPS: u32 = 5;

/// Ce que demande le surveillant, et que dit l'autre fil.
enum Say {
    Watch(bool),
    Answer(Value),
    /// Le serveur finit : ce qui est arrivé depuis la dernière seconde, puis le dire à qui l'attend.
    Last(Sender<()>),
}

/// Ce que ce serveur dit à sa console, jusqu'à la fin.
pub struct Voice(Sender<Say>);

impl Voice {
    /// Une expulsion juste avant l'arrêt se lit encore. Un surveillant qui n'écoute plus ne retient pas la fin.
    pub fn last_words(self) {
        let (done, said) = channel();
        if self.0.send(Say::Last(done)).is_ok() {
            let _ = said.recv_timeout(SECOND);
        }
    }
}

/// Ce que ce serveur montre à sa console.
pub struct Shown {
    pub name: String,
    pub slots: usize,
    /// Celui des joueurs, et ce que le pare-feu leur en ferme.
    pub port: u16,
    pub firewall: Closed,
    /// Combien attendent leur tour à l'entrée.
    pub waiting: Box<dyn Fn() -> usize + Send>,
    /// Les chiffres du moment, ceux de `/metrics`. Pris seulement quand quelqu'un regarde.
    pub numbers: Box<dyn Fn() -> Numbers + Send>,
    /// Le catalogue, et ce qu'est chaque ressource quand elle ne tourne pas : `stopped`, ou `failed`.
    pub known: Box<dyn Fn() -> Vec<(String, &'static str)> + Send>,
}

/// Relie ce serveur à la console web de son surveillant ; `console` : ce que fait une ligne tapée dans sa fenêtre.
pub fn attach(name: &str, shown: Shown, console: Arc<Console>) -> Option<Voice> {
    let (read, write) = tubes::received(name)?;
    let (say, said) = channel();
    let voice = Voice(say.clone());
    let snapshot = console.snapshot.clone();
    // Les réponses du fil des scripts, dans l'ordre des questions. Figé, il n'en donne aucune : on ne l'attend qu'ici, et un arrêt n'attend derrière personne.
    let (asked, answers) = channel::<(Value, Receiver<Vec<bool>>)>();
    let said_back = say.clone();
    let answers = move || {
        for (id, answer) in answers {
            if let Ok(yes) = answer.recv() {
                let _ = said_back.send(Say::Answer(json!({ "answer": id, "yes": yes })));
            }
        }
    };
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
                    if let (Some(id), Some(by)) = (ask.get("id"), questions::read(&ask)) {
                        let _ = asked.send((id.clone(), console.ask(&by, Wish::May(rights))));
                    }
                }
                "why" => run(&format!("why \"{}\" {}", word("resource"), ask.get("seconds").and_then(Value::as_u64).unwrap_or(10))),
                "stop" => {
                    let _ = console.inputs.send(Input::Stop);
                }
                "warn" | "kick" | "ban" | "unban" => {
                    if let Some(Ask::Decide(decision)) = Ask::read(&ask) {
                        console.decide(questions::read(&ask).as_ref(), decision);
                    }
                }
                "restarting" => {
                    let minutes = ask.get("minutes").and_then(Value::as_u64).and_then(|m| u32::try_from(m).ok()).unwrap_or(0);
                    let _ = console.inputs.send(Input::Restarting(minutes));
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
    let _ = std::thread::Builder::new().name("console-answers".into()).spawn(answers);
    let _ = std::thread::Builder::new().name("console-says".into()).spawn(move || speak(write, &said, &shown, &snapshot));
    Some(voice)
}

/// Écrit au surveillant : ses chiffres chaque seconde, une réponse aussitôt.
fn speak(mut to: PipeWriter, said: &Receiver<Say>, shown: &Shown, snapshot: &Mutex<Snapshot>) {
    // Quelqu'un regarde, depuis tant de secondes.
    let mut watching: Option<u32> = None;
    let mut before: Option<(Instant, Numbers)> = None;
    let mut hello = Value::Null;
    let mut worked = Duration::ZERO;
    let mut next = Instant::now();
    loop {
        match said.recv_timeout(next.saturating_duration_since(Instant::now())) {
            Ok(Say::Watch(on)) => (watching, before) = (on.then_some(0), None),
            Ok(Say::Answer(answer)) => {
                if tubes::send(&mut to, &answer).is_err() {
                    return;
                }
            }
            Ok(Say::Last(done)) => {
                let visits = std::mem::take(&mut snapshot.lock().unwrap_or_else(|e| e.into_inner()).visits);
                happened(&visits, None).iter().all(|last| tubes::send(&mut to, last).is_ok());
                let _ = done.send(());
                return;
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
        let (commands, load, longest, found, players, visits) = {
            let mut s = snapshot.lock().unwrap_or_else(|e| e.into_inner());
            let visits = std::mem::take(&mut s.visits);
            // Il en a perdu : ce qui reste vrai, c'est qui est là.
            let here = (visits.lost > 0).then(|| s.players.clone());
            (s.commands.clone(), s.load.read(), s.load.take_longest(), s.found.take(), s.players.len(), (visits, here))
        };
        // Celles des ressources, puis celles du serveur.
        let commands: BTreeSet<&str> = commands.iter().map(String::as_str).chain(COMMANDS).collect();
        let mut news = Vec::new();
        let standing = crate::versions::standing();
        let now = json!({ "name": shown.name, "version": env!("CARGO_PKG_VERSION"), "slots": shown.slots, "port": shown.port, "shut": shown.firewall.now(), "mark": standing.mark.map(macca_versions::Mark::name), "newer": standing.newer.as_ref().map(|(_, v)| v), "newer_mark": standing.newer.as_ref().map(|(m, _)| m.name()), "commands": commands });
        if now != hello {
            hello = now;
            news.push(json!({ "hello": hello }));
        }
        // Le fil des scripts travaille au moins une fois par seconde : s'il n'a rien fait depuis la dernière fois, il est arrêté quelque part, et on ne dit pas qu'il vit.
        if load.busy != worked {
            worked = load.busy;
            news.push(json!({ "alive": { "players": players, "waiting": (shown.waiting)() } }));
        }
        news.extend(happened(&visits.0, visits.1.as_deref()));
        if let Some(found) = found {
            news.push(why(&found));
        }
        if let Some(seconds) = &mut watching {
            let (at, n) = (Instant::now(), (shown.numbers)());
            if let Some((then, old)) = &before {
                news.extend(rates(old, &n, (at - *then).as_secs_f64(), longest, &(shown.known)()));
            }
            if *seconds % TRIPS == 0 {
                news.push(json!({ "trips": n.round_trips.iter().map(|(player, trip)| (player, trip.as_millis() as u64)).collect::<Vec<_>>() }));
            }
            *seconds += 1;
            before = Some((at, n));
        }
        if news.iter().any(|m| tubes::send(&mut to, m).is_err()) {
            return;
        }
    }
}

/// Ce qui est arrivé aux joueurs. `here` : ceux qui sont là, quand il en a perdu.
fn happened(visits: &Visits, here: Option<&[PublicPlayer]>) -> Option<Value> {
    if visits.list.is_empty() && here.is_none() {
        return None;
    }
    let one = |what: &What| match what {
        What::Joined { player, name, who: Some(who) } => json!({ "joined": player, "name": name, "who": who }),
        What::Joined { player, name, who: None } => json!({ "joined": player, "name": name }),
        What::Left { player } => json!({ "left": player }),
        What::Decided { what, who, name, by, reason, until } => {
            let what = match what {
                Decided::Warned => "warned",
                Decided::Kicked => "kicked",
                Decided::Banned => "banned",
                Decided::Unbanned => "unbanned",
            };
            let mut all = json!({ "decided": what, "who": who, "name": name, "by": by, "reason": reason });
            if let Some(until) = until {
                all["until"] = (*until).into();
            }
            all
        }
    };
    let list = visits.list.iter().map(|h| {
        let mut said = one(&h.what);
        said["at"] = h.at.into();
        said
    });
    let mut all = json!({ "happened": list.collect::<Vec<_>>() });
    if let Some(here) = here {
        all["here"] = here.iter().map(|p| p.id).collect::<Vec<_>>().into();
    }
    Some(all)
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
    // Les fichiers donnés avant l'entrée ne passent pas par la connexion d'un joueur ; ceux d'une partie, si.
    let all = per(new.traffic.sent + new.traffic.web, old.traffic.sent + old.traffic.web);
    let files = per(new.traffic.web + new.traffic.files, old.traffic.web + old.traffic.files);
    let packets = new.traffic.sent_packets.saturating_sub(old.traffic.sent_packets);
    let lost = new.traffic.lost_packets.saturating_sub(old.traffic.lost_packets);
    let mut trips: Vec<Duration> = new.round_trips.iter().map(|(_, trip)| *trip).collect();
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
        let mut n = Numbers { resources: vec![line("garage", garage), line("neuve", 9_999)], round_trips: [30, 200, 45].map(|ms| (1, Duration::from_millis(ms))).to_vec(), ..Numbers::default() };
        n.load.busy = Duration::from_millis(busy_ms);
        // La moitié des fichiers avant l'entrée, l'autre par la connexion du jeu.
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

    #[test]
    fn what_happens_to_the_players_is_said_once_and_only_if_something_did() {
        use macca_resources::visits::Happened;
        assert_eq!(happened(&Visits::default(), None), None);
        let at = |at, what| Happened { at, what };
        let banned = What::Decided { what: Decided::Banned, who: "macca:aa".into(), name: "Karim".into(), by: "console".into(), reason: "triche".into(), until: Some(9) };
        let kicked = What::Decided { what: Decided::Kicked, who: "macca:aa".into(), name: "Karim".into(), by: "garage".into(), reason: String::new(), until: None };
        let list = vec![at(1, What::Joined { player: 4, name: "Karim".into(), who: Some("macca:aa".into()) }), at(2, What::Joined { player: 5, name: "?".into(), who: None }), at(3, What::Left { player: 5 }), at(4, banned), at(5, kicked)];
        let here = [PublicPlayer { id: 4, ..PublicPlayer::default() }];
        assert_eq!(
            happened(&Visits { list, lost: 2 }, Some(&here)),
            Some(json!({ "happened": [
                { "at": 1, "joined": 4, "name": "Karim", "who": "macca:aa" },
                { "at": 2, "joined": 5, "name": "?" },
                { "at": 3, "left": 5 },
                { "at": 4, "decided": "banned", "who": "macca:aa", "name": "Karim", "by": "console", "reason": "triche", "until": 9 },
                { "at": 5, "decided": "kicked", "who": "macca:aa", "name": "Karim", "by": "garage", "reason": "" },
            ], "here": [4] }))
        );
    }
}
