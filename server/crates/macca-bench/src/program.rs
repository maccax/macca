//! Le banc `program` : le vrai `macca-server.exe`, lancé seul sur les données synthétiques et conduit par sa console,
//! comme un exploitant : le démarrage, la mémoire et le processeur au calme, `resmon`, un `restart` et l'arrêt. Ses
//! textes sont lus en anglais (`MACCA_MENU_LANGUAGE=en` pour lui seul).

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use crate::data::{self, Profile};
use crate::stats::summarize;
use crate::system::{self, Memory, ns};

pub struct Options {
    pub n: usize,
    pub profile: Profile,
    pub seconds: u64,
    pub restarts: usize,
    pub data: PathBuf,
    pub exe: Option<PathBuf>,
    /// Le programme lancé hors de l'étranglement de Windows (`system::without_throttling`), dès sa naissance.
    pub child_without_throttling: bool,
}

/// La console du programme : ce qu'on lui écrit, ce qu'il répond (chaque ligne avec l'heure de son arrivée).
pub(crate) struct Console {
    input: ChildStdin,
    lines: Receiver<(Instant, String)>,
    read: usize,
    alerts: Vec<String>,
}

impl Console {
    pub(crate) fn write(&mut self, text: &str) -> Result<Instant, String> {
        let t = Instant::now();
        writeln!(self.input, "{text}").and_then(|_| self.input.flush()).map_err(|e| format!("console : {e}"))?;
        Ok(t)
    }

    /// La prochaine ligne qui contient `motif`, au plus tard après `delay`. Les autres sont comptées (et les alertes
    /// gardées).
    pub(crate) fn wait(&mut self, motif: &str, delay: Duration) -> Result<(Instant, String), String> {
        let end = Instant::now() + delay;
        loop {
            let rest = end.saturating_duration_since(Instant::now());
            match self.lines.recv_timeout(rest) {
                Ok((t, line)) => {
                    self.read += 1;
                    if (line.contains(" WARN ") || line.contains(" ERROR ") || line.starts_with("stderr"))
                        && self.alerts.len() < 20
                    {
                        self.alerts.push(line.clone());
                    }
                    if line.contains(motif) {
                        return Ok((t, line));
                    }
                }
                Err(RecvTimeoutError::Timeout) => return Err(format!("« {motif} » attendu en vain ({delay:?})")),
                Err(RecvTimeoutError::Disconnected) => return Err(format!("« {motif} » : le programme s'est arrêté")),
            }
        }
    }

    /// Les lignes arrivées pendant `duration` (sans motif).
    fn clear(&mut self, duration: Duration) -> Vec<String> {
        let end = Instant::now() + duration;
        let mut v = Vec::new();
        while let Ok((_, l)) = self.lines.recv_timeout(end.saturating_duration_since(Instant::now())) {
            self.read += 1;
            v.push(l);
        }
        v
    }

    /// Un `bench_ping` : le temps jusqu'à son « pong ».
    fn ping(&mut self) -> Result<Duration, String> {
        let t = self.write("bench_ping")?;
        let (arrival, _) = self.wait("] pong ", Duration::from_secs(30))?;
        Ok(arrival - t)
    }
}

/// Le texte d'une ligne du journal, sans sa date ni son niveau.
fn message(line: &str) -> &str {
    for level in [" INFO ", " WARN ", " ERROR "] {
        if let Some(i) = line.find(level) {
            return line[i + level.len()..].trim_start();
        }
    }
    line
}

/// Une ligne du tableau de `resmon` : la ressource, et sa colonne du serveur (moyenne et max, en ms).
fn resmon_line(text: &str) -> Option<(String, f64, f64)> {
    let words: Vec<&str> = message(text).split_whitespace().collect();
    // Nom, client (« - »), moyenne, « / », max, mémoire, son unité
    match words.as_slice() {
        [name, "-", mean, "/", max, _, "Ko" | "KB"] => Some(((*name).to_owned(), mean.parse().ok()?, max.parse().ok()?)),
        _ => None,
    }
}

pub(crate) fn launch_program(exe: &Path, data: &Path) -> Result<(Child, Console, Instant), String> {
    let departure = Instant::now();
    let mut child = Command::new(exe)
        .arg("--no-watchdog")
        .arg("--data")
        .arg(data)
        .env("MACCA_MENU_LANGUAGE", "en")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{} : {e}", exe.display()))?;
    let (send, lines) = channel();
    let output = child.stdout.take().ok_or("pas de sortie")?;
    let errors = child.stderr.take().ok_or("pas de sortie d'erreur")?;
    let e2 = send.clone();
    std::thread::spawn(move || {
        for l in BufReader::new(output).lines() {
            let Ok(l) = l else { break };
            if send.send((Instant::now(), l)).is_err() {
                break;
            }
        }
    });
    std::thread::spawn(move || {
        for l in BufReader::new(errors).lines() {
            let Ok(l) = l else { break };
            if e2.send((Instant::now(), format!("stderr : {l}"))).is_err() {
                break;
            }
        }
    });
    let input = child.stdin.take().ok_or("pas d'entrée")?;
    Ok((child, Console { input, lines, read: 0, alerts: Vec::new() }, departure))
}

/// La fin du programme : il sort de lui-même après « quit » ; sinon (une erreur du banc), on le ferme.
pub(crate) fn finish(child: &mut Child, console: &Console, clean: bool) {
    let end = Instant::now();
    let code = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s.code(),
            Ok(None) if end.elapsed() < Duration::from_secs(10) && clean => {
                std::thread::sleep(Duration::from_millis(20))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    println!(
        "programme sortie={} apres_ms={:.0} lignes_lues={} alertes={}",
        code.map_or("tué".to_owned(), |c| c.to_string()),
        end.elapsed().as_secs_f64() * 1e3,
        console.read,
        console.alerts.len()
    );
    for a in console.alerts.iter().take(5) {
        println!("  alerte : {a}");
    }
}

pub fn launch(o: &Options) -> Result<(), String> {
    if o.n == 0 {
        return Err("--count : au moins une ressource".to_owned());
    }
    let exe = match &o.exe {
        Some(e) => e.clone(),
        None => std::env::current_exe()
            .map_err(|e| e.to_string())?
            .with_file_name(if cfg!(windows) { "macca-server.exe" } else { "macca-server" }),
    };
    let data = data::resources(&o.data, o.n, o.profile)?;
    let (mut child, mut console, departure) = launch_program(&exe, &data)?;
    let handle = system::handle(&child);
    let qos = o.child_without_throttling && system::without_throttling(handle);
    let result = (|| -> Result<(), String> {
        let (ready, line) = console.wait("Server ready:", Duration::from_secs(600))?;
        let startup = ready - departure;
        // Le calme : les fils se décalent sur leur première seconde.
        console.clear(Duration::from_secs(3));
        let memory_ready = system::memory(handle);
        let cycles = system::Cycles::calibrate();
        // Le retard des battements sur la fenêtre, vu du pouls.
        console.write("bench_pulse_reset")?;
        let (cpu_before, cycles_before, t) =
            (system::process_time(handle), cycles.read(Some(handle)), Instant::now());
        console.clear(Duration::from_secs(o.seconds));
        let (window, cpu_after, cycles_after) =
            (t.elapsed(), system::process_time(handle), cycles.read(Some(handle)));
        let memory_window = system::memory(handle);
        console.write(&format!("bench_pulse_stats {}", crate::resources::STEP.as_millis()))?;
        let (_, pulse) = console.wait("pulse_stats ", Duration::from_secs(30))?;
        let pulse = message(&pulse).split_once("pulse_stats ").map_or(String::new(), |(_, s)| s.to_owned());

        // Resmon, tel que la console le montre.
        console.write("resmon")?;
        let lines: Vec<(String, f64, f64)> =
            console.clear(Duration::from_secs(3)).iter().filter_map(|l| resmon_line(l)).collect();

        // Le trajet d'une commande sans travail, puis chaque redémarrage suivi d'un ping.
        let mut pings = Vec::new();
        for _ in 0..7 {
            pings.push(ns(console.ping()?));
            console.clear(Duration::from_millis(100));
        }
        let base = summarize(&mut pings);
        let mut restarts = Vec::new();
        for k in 0..o.restarts {
            let name = data::name(1 + (k * 7919) % o.n);
            let t = console.write(&format!("restart {name}"))?;
            console.write("bench_ping")?;
            let (arrival, _) = console.wait("] pong ", Duration::from_secs(60))?;
            restarts.push(ns(arrival - t).saturating_sub(base.p50));
            console.clear(Duration::from_millis(200));
        }
        console.clear(Duration::from_secs(2));
        let memory_restarts = system::memory(handle);

        let t = console.write("quit")?;
        let (stopped, _) = console.wait("Server stopped.", Duration::from_secs(300))?;
        let stop = stopped - t;

        println!(
            "banc=program n={} profil={} secondes={} qos_enfant={} exe={}",
            o.n,
            o.profile.name(),
            o.seconds,
            if qos { "haute" } else { "defaut" },
            exe.display()
        );
        println!("demarrage_ms jusqu_au_pret={:.1} ({})", startup.as_secs_f64() * 1e3, message(&line));
        let cpu = match (cpu_before, cpu_after) {
            (Some(a), Some(b)) => format!("{:.2}", (b - a).as_secs_f64() / window.as_secs_f64() * 100.0),
            _ => "inconnu".to_owned(),
        };
        let cpu_cycles =
            cycles.for_cent(cycles_before, cycles_after, window).map_or("inconnu".to_owned(), |c| format!("{c:.2}"));
        println!(
            "processus cpu_cycles_pour_cent={cpu_cycles} cpu_windows_pour_cent={cpu} fenetre_s={:.1}",
            window.as_secs_f64()
        );
        println!("pouls_retard_ms {pulse}");
        println!("memoire_mo pret {}", Memory::text(memory_ready));
        println!("memoire_mo fin_fenetre {}", Memory::text(memory_window));
        println!("memoire_mo apres_redemarrages {}", Memory::text(memory_restarts));
        let sum: f64 = lines.iter().map(|l| l.1).sum();
        let max = lines.iter().map(|l| l.2).fold(0.0, f64::max);
        let pulse = lines.iter().find(|l| l.0 == "bench-pulse").map_or(0.0, |l| l.1);
        println!(
            "resmon_ms lignes={} somme_des_moyennes={sum:.3} max={max:.3} pouls_moyenne={pulse:.3}",
            lines.len()
        );
        println!("ping_ms {}", base.ms());
        println!("redemarrage_ms {}", summarize(&mut restarts).ms());
        println!("arret_ms jusqu_a_arrete={:.1}", stop.as_secs_f64() * 1e3);
        Ok(())
    })();
    finish(&mut child, &console, result.is_ok());
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn array_resmon_reads() {
        let l = "2026-12-09 04:00:00  INFO bench-0001                           -          0.012 / 0.050     421 Ko";
        assert_eq!(resmon_line(l), Some(("bench-0001".to_owned(), 0.012, 0.050)));
        assert_eq!(resmon_line("2026-12-09 04:00:00  INFO resource  client (avg / max ms)"), None);
        assert_eq!(message("2026-12-09 04:00:00  WARN lua : x"), "lua : x");
    }
}
