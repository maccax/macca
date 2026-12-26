//! Le vocal de Macca, côté joueur : le micro et le casque, dans leur propre programme : s'il tombe, la partie continue.
//!     macca-voice --service                 au service de macca-net, qui le lance (`service`)
//!     macca-voice --devices                 les micros et les casques de ce PC, pour le lanceur : {"microphones":[{"name":"…","usual":true}],"headphones":[…]}
//!     macca-voice --hear-myself [secondes] [--microphone <nom>] [--headphones <nom>] [--volume <force>]
//!                                           s'entendre soi-même, par toute la chaîne du vocal ; dix secondes si rien n'est dit. Vingt fois par seconde, une ligne :
//!                                           {"level":0.42,"microphone":"running","headphones":"running"}. Une ligne sur l'entrée change la force des voix ; l'entrée fermée l'arrête

#[cfg(all(windows, not(feature = "pretend")))]
mod device;
#[cfg(all(windows, feature = "pretend"))]
#[path = "pretend.rs"]
mod device;
#[cfg(windows)]
mod service;

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let done = match arguments.first().map(String::as_str) {
        Some("--service") => service::run(),
        Some("--devices") => devices(),
        Some("--hear-myself") => hear_myself(&arguments[1..]),
        _ => Err("macca-voice --service | --devices | --hear-myself [seconds] [--microphone <name>] [--headphones <name>] [--volume <strength>]".to_owned()),
    };
    match done {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(windows)]
fn devices() -> Result<(), String> {
    use serde_json::{Value, json};
    let list = |way| -> Result<Value, String> { Ok(device::list(way).map_err(|e| e.message())?.into_iter().map(|d| json!({ "name": d.name, "usual": d.usual })).collect()) };
    println!("{}", json!({ "microphones": list(device::Way::Microphone)?, "headphones": list(device::Way::Headphones)? }));
    Ok(())
}

/// Le micro du joueur, codé, mis en paquets, remis en ordre, décodé et rendu à ses oreilles : ce que les autres entendraient de lui.
#[cfg(windows)]
fn hear_myself(arguments: &[String]) -> Result<(), String> {
    use macca_voice::listen::{Listener, Place};
    use macca_voice::mix::Ear;
    use macca_voice::packet::{Batch, Heard, Reach, Routes, Spoken};
    use std::io::Write;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    let seconds = arguments.first().and_then(|s| s.parse().ok()).unwrap_or(10);
    let after = |name: &str| arguments.iter().position(|a| a == name).and_then(|i| arguments.get(i + 1)).map_or("", String::as_str);
    let volume = Arc::new(AtomicU32::new(strength(after("--volume")).unwrap_or(1.0).to_bits()));
    let stopped = Arc::new(AtomicBool::new(false));
    let (louder, stops) = (volume.clone(), stopped.clone());
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(Result::ok) {
            if let Some(v) = strength(&line) {
                louder.store(v.to_bits(), Relaxed);
            }
        }
        stops.store(true, Relaxed);
    });

    let start = Instant::now();
    let now = move || start.elapsed().as_millis() as u64;
    let ears = Arc::new(Mutex::new(Listener::default()));
    let mut mouth = macca_voice::speak::Mouth::new(0)?;
    let to = ears.clone();
    let microphone = device::microphone(after("--microphone").to_owned(), move |sound| {
        let Some(bytes) = mouth.frame(sound, true, Routes::NEAR, Reach::Talk) else { return };
        let Some(s) = Spoken::read(&bytes) else { return };
        let mut batch = Batch::default();
        batch.push(&Heard { player: 1, seq: s.seq, clock: s.clock, routes: s.routes, reach: s.reach, start: s.start, voice: s.voice });
        to.lock().unwrap_or_else(|e| e.into_inner()).receive(now(), &batch.bytes);
    })
    .map_err(|e| e.to_string())?;
    let from = ears.clone();
    let headphones = device::headphones(after("--headphones").to_owned(), move |out| {
        let ear = Ear { at: [0.0; 3], right: [1.0, 0.0, 0.0] };
        let loud = f32::from_bits(volume.load(Relaxed));
        from.lock().unwrap_or_else(|e| e.into_inner()).turn(now(), &ear, |_| Some(Place { at: [0.0, 1.0, 0.0], wall: 0.0 }), |_| loud, out);
    })
    .map_err(|e| e.to_string())?;
    let state = |s: device::State| match s {
        device::State::Opening => "opening",
        device::State::Running => "running",
        device::State::Forbidden => "forbidden",
        device::State::Missing(_) => "missing",
    };
    while start.elapsed() < Duration::from_secs(seconds) && !stopped.load(Relaxed) {
        std::thread::sleep(Duration::from_millis(50));
        let level = ears.lock().unwrap_or_else(|e| e.into_inner()).speaking(now()).next().map_or(0.0, |s| s.1);
        let level = f64::from((level * 100.0).round()) / 100.0;
        let line = serde_json::json!({ "level": level, "microphone": state(microphone.state()), "headphones": state(headphones.state()) });
        // Plus personne ne lit : c'est fini.
        if writeln!(std::io::stdout(), "{line}").is_err() {
            break;
        }
    }
    Ok(())
}

/// Une force pour les voix : 1, telles qu'elles arrivent.
#[cfg(windows)]
fn strength(text: &str) -> Option<f32> {
    text.trim().parse().ok().filter(|v| (0.0..=4.0).contains(v))
}

#[cfg(not(windows))]
fn main() {
    eprintln!("macca-voice only runs on Windows");
}
