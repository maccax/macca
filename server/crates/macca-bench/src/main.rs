//! `macca-bench`, les bancs de mesure du programme serveur ; chaque passage écrit ses chiffres en lignes `clé value=…`.
//!
//! ```text
//! macca-bench resources --count 100 [--profile load|idle] [--seconds 60] [--restarts 20] [--players 0] [--timer-1ms]
//!                      [--metronome]
//! macca-bench program   --count 100 [--profile load|idle] [--seconds 30] [--restarts 10] [--exe <macca-server.exe>]
//!                      [--child-high-qos]
//! macca-bench network   --robots 1000 [--seconds 30] [--warmup 5] [--transport memory] [--layout dense|sparse]
//!                      [--requests 1] [--listen 10] [--threads 4] [--poll-ms 2] [--frozen 0] [--timer-1ms]
//!                      [--metronome]
//! macca-bench luau      [--states 200] [--calls 200000]
//! macca-bench timer     [--count 200] [--timer-1ms]
//! macca-bench sync      --robots 800 [--seconds 30] [--warmup 5] [--layout dense|sparse|city] [--pose-hz 30]
//!                      [--budget 64000] [--reads 2] [--still 0]
//! macca-bench voice     --players 200 [--talking 25] [--seconds 10] [--layout dense|city] [--exe <macca-server.exe>]
//! ```
//!
//! Pour tous, `--high-qos` : Windows n'étrangle pas le processus. Les trois premiers : `--data <folder>`, jamais le
//! dossier d'un vrai serveur. `--frozen <n>` : les n premiers robots cessent de lire. `--timer-1ms` et `--metronome` :
//! deux corrections de l'attente sous Windows. Mesurer en version optimisée, PC calme, médiane de trois passages.

mod assembly;
mod waits;
mod data;
mod luau;
mod program;
mod network;
mod resources;
mod robots;
mod stats;
mod sync;
mod system;
mod voice;

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

const USAGE: &str =
    "usage : macca-bench resources|program|network|luau|timer|sync|voice [options] (le détail : en tête de src/main.rs)";

/// Les options de la ligne de commande, en paires `--name value` (ou `--name` seul pour un drapeau).
struct Line {
    pairs: Vec<(String, Option<String>)>,
}

impl Line {
    fn read(arguments: &[String]) -> Result<Line, String> {
        let mut pairs = Vec::new();
        let mut i = 0;
        while i < arguments.len() {
            let name = arguments[i].strip_prefix("--").ok_or_else(|| format!("option attendue : {}", arguments[i]))?;
            let value = arguments.get(i + 1).filter(|v| !v.starts_with("--")).cloned();
            i += if value.is_some() { 2 } else { 1 };
            pairs.push((name.to_owned(), value));
        }
        Ok(Line { pairs })
    }

    fn text(&self, name: &str) -> Option<&str> {
        self.pairs.iter().rev().find(|(n, _)| n == name).and_then(|(_, v)| v.as_deref())
    }

    fn flag(&self, name: &str) -> bool {
        self.pairs.iter().any(|(n, _)| n == name)
    }

    fn count<T: std::str::FromStr>(&self, name: &str, default: T) -> Result<T, String> {
        match self.text(name) {
            Some(v) => v.parse().map_err(|_| format!("--{name} : nombre attendu, reçu {v}")),
            None => Ok(default),
        }
    }

    fn verify(&self, known: &[&str]) -> Result<(), String> {
        match self.pairs.iter().find(|(n, _)| !known.contains(&n.as_str())) {
            Some((n, _)) => Err(format!("option inconnue : --{n} (connues : --{})", known.join(", --"))),
            None => Ok(()),
        }
    }

    fn data(&self) -> PathBuf {
        self.text("data")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/macca-bench")))
    }
}

fn run(arguments: &[String]) -> Result<(), String> {
    let Some((bench, rest)) = arguments.split_first() else { return Err(USAGE.to_owned()) };
    let l = Line::read(rest)?;
    if l.flag("high-qos") {
        println!("qos=haute accepte={}", system::without_throttling(None));
    }
    match bench.as_str() {
        "resources" => {
            l.verify(&[
                "count", "profile", "seconds", "restarts", "players", "data", "timer-1ms", "high-qos", "metronome",
            ])?;
            resources::launch(&resources::Options {
                n: l.count("count", 100)?,
                profile: profile(&l)?,
                seconds: l.count("seconds", 60)?,
                restarts: l.count("restarts", 20)?,
                players: l.count("players", 0)?,
                data: l.data(),
                fine_timer: l.flag("timer-1ms"),
                metronome: l.flag("metronome"),
            })
        }
        "program" => {
            l.verify(&["count", "profile", "seconds", "restarts", "data", "exe", "high-qos", "child-high-qos"])?;
            program::launch(&program::Options {
                n: l.count("count", 100)?,
                profile: profile(&l)?,
                seconds: l.count("seconds", 30)?,
                restarts: l.count("restarts", 10)?,
                data: l.data(),
                exe: l.text("exe").map(PathBuf::from),
                child_without_throttling: l.flag("child-high-qos"),
            })
        }
        "network" => {
            l.verify(&[
                "robots", "seconds", "warmup", "transport", "layout", "requests", "listen", "threads", "poll-ms",
                "frozen", "data", "timer-1ms", "high-qos", "metronome",
            ])?;
            let disposition = l.text("layout").unwrap_or("dense");
            network::launch(&network::Options {
                robots: l.count("robots", 100)?,
                seconds: l.count("seconds", 30)?,
                warmup: l.count("warmup", 5)?,
                transport: l.text("transport").unwrap_or("memory").to_owned(),
                disposition: network::Disposition::read(disposition)
                    .ok_or_else(|| format!("--layout : dense ou sparse, reçu {disposition}"))?,
                requests: l.count("requests", 1.0)?,
                listen: l.count("listen", 10)?,
                threads: l.count("threads", 4)?,
                period: Duration::from_millis(l.count("poll-ms", 2)?),
                frozen: l.count("frozen", 0)?,
                data: l.data(),
                fine_timer: l.flag("timer-1ms"),
                metronome: l.flag("metronome"),
            })
        }
        "sync" => {
            l.verify(&["robots", "seconds", "warmup", "layout", "pose-hz", "budget", "reads", "still", "high-qos"])?;
            let layout = l.text("layout").unwrap_or("dense");
            sync::launch(&sync::Options {
                robots: l.count("robots", 800)?,
                seconds: l.count("seconds", 30)?,
                warmup: l.count("warmup", 5)?,
                layout: sync::Layout::read(layout)
                    .ok_or_else(|| format!("--layout : dense, sparse ou city, reçu {layout}"))?,
                pose_hz: l.count("pose-hz", 30)?,
                budget: l.count("budget", 64_000)?,
                reads: l.count("reads", macca_sync::READS)?,
                still: l.count::<u32>("still", 0)?.min(100),
            })
        }
        "voice" => {
            l.verify(&["players", "talking", "seconds", "layout", "exe", "data", "high-qos"])?;
            let layout = l.text("layout").unwrap_or("dense");
            voice::launch(&voice::Options {
                players: l.count("players", 200)?,
                talking: l.count("talking", 25)?,
                seconds: l.count("seconds", 10)?,
                layout: voice::Layout::read(layout).ok_or_else(|| format!("--layout : dense ou city, reçu {layout}"))?,
                exe: l.text("exe").map(PathBuf::from),
                data: l.data(),
            })
        }
        "luau" => {
            l.verify(&["states", "calls", "high-qos"])?;
            luau::launch(l.count("states", 200)?, l.count("calls", 200_000)?)
        }
        "timer" => {
            l.verify(&["count", "timer-1ms", "high-qos"])?;
            let fine = l.flag("timer-1ms") && system::fine_timer(true);
            println!("banc=timer minuterie={}", if fine { "fine" } else { "defaut" });
            let r = waits::launch(l.count("count", 200)?);
            if fine {
                system::fine_timer(false);
            }
            r
        }
        other => Err(format!("banc inconnu : {other}\n{USAGE}")),
    }
}

fn profile(l: &Line) -> Result<data::Profile, String> {
    let p = l.text("profile").unwrap_or("load");
    data::Profile::read(p).ok_or_else(|| format!("--profile : load ou idle, reçu {p}"))
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match run(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("macca-bench : {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_line() {
        let a: Vec<String> =
            ["--count", "500", "--timer-1ms", "--profile", "idle"].iter().map(|s| (*s).to_owned()).collect();
        let l = Line::read(&a).unwrap();
        assert_eq!(l.count("count", 1).unwrap(), 500);
        assert!(l.flag("timer-1ms") && !l.flag("seconds"));
        assert_eq!(profile(&l).unwrap(), data::Profile::Idle);
        assert!(l.verify(&["count", "timer-1ms", "profile"]).is_ok());
        assert!(l.verify(&["count"]).is_err());
        assert!(Line::read(&["500".to_owned()]).is_err());
    }
}
