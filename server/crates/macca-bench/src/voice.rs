//! Le banc `voice` : ce que coûtent les voix au serveur. D'abord leur relais seul (`macca_voice::relay`), à l'heure simulée. Puis, avec `--exe`, le vrai programme et une vraie connexion par joueur, tous sur la
//! même radio : son processeur sans une voix, quand certains parlent, quand tous parlent ; ce que chacun reçoit, et en combien de temps. Une voix du banc n'est pas du son : elle porte l'heure de son
//! départ, que le relais ne lit jamais.

use std::net::{SocketAddr, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};

use macca_network::{ClientEndpoint, HEARS, PlayerVoices, Settings};
use macca_resources::transport::{Message, Target, Transport};
use macca_voice::packet::{Reach, Routes, Spoken, heard};
use macca_voice::relay::Relay;
use macca_voice::{FRAME, FRAME_MS, VOICES};

use crate::stats::summarize;
use crate::system::{self, ns};
use crate::{data, program};

/// Les octets d'une voix de vingt millisecondes, à 24 kbit/s.
const VOICE: usize = 60;
const FRAMES_PER_SECOND: f64 = 1000.0 / FRAME_MS as f64;

/// `dense` : tous sur une place de vingt mètres ; `city` : des groupes de dix, loin les uns des autres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    Dense,
    City,
}

impl Layout {
    pub fn read(text: &str) -> Option<Layout> {
        match text {
            "dense" => Some(Layout::Dense),
            "city" => Some(Layout::City),
            _ => None,
        }
    }

    fn seat(self, i: usize) -> [f32; 3] {
        // Une spirale : la place se remplit sans que deux joueurs se touchent.
        let on = |i: usize, radius: f32, among: usize| {
            let (angle, far) = (i as f32 * 2.4, radius * ((i as f32 + 0.5) / among as f32).sqrt());
            [far * angle.cos(), far * angle.sin()]
        };
        match self {
            Layout::Dense => {
                let [x, y] = on(i % 200, 10.0, 200);
                [x, y, 0.0]
            }
            Layout::City => {
                let ([x, y], group) = (on(i % 10, 4.0, 10), i / 10);
                [x + (group % 20) as f32 * 200.0, y + (group / 20) as f32 * 200.0, 0.0]
            }
        }
    }
}

pub struct Options {
    pub players: usize,
    /// Ceux qui parlent à la fois, en pour cent.
    pub talking: usize,
    pub seconds: u64,
    pub layout: Layout,
    pub exe: Option<PathBuf>,
    pub data: PathBuf,
}

/// Ceux qui parlent sont répartis dans la foule.
fn talks(i: usize, for_cent: usize) -> bool {
    i * 37 % 100 < for_cent
}

fn relay_alone(o: &Options, talking: usize) {
    let mut relay = Relay::default();
    for i in 0..o.players {
        relay.enter(i as u32 + 1);
        relay.place(i as u32 + 1, Some((o.layout.seat(i), 0)));
    }
    let talkers: Vec<u32> = (0..o.players).filter(|i| talks(*i, talking)).map(|i| i as u32 + 1).collect();
    let (mut turns, mut batches, mut bytes, mut frame) = (Vec::new(), 0u64, 0u64, Vec::new());
    for turn in 0..o.seconds * 1000 / FRAME_MS {
        let start = Instant::now();
        for p in &talkers {
            frame.clear();
            Spoken { seq: turn as u16, clock: turn as u32 * FRAME as u32, routes: Routes::NEAR, reach: Reach::Talk, start: turn == 0, voice: &[7; VOICE] }.write(&mut frame);
            relay.spoken(turn * FRAME_MS, *p, &frame);
        }
        relay.turn(turn * FRAME_MS, |_, batch| {
            batches += 1;
            bytes += batch.len() as u64;
        });
        turns.push(ns(start.elapsed()));
    }
    let (seconds, heard) = (o.seconds as f64, relay.count().voices);
    let s = summarize(&mut turns);
    println!(
        "relais joueurs={} parlent={} tour_us {} ; {:.2} % d'un coeur ; voix_entendues_par_joueur={:.1} lots_s={:.0} octets_par_joueur_s={:.0}",
        o.players,
        talkers.len(),
        s.us(),
        s.mean / (FRAME_MS as f64 * 1e6) * 100.0,
        heard as f64 / seconds / FRAMES_PER_SECOND / o.players as f64,
        batches as f64 / seconds,
        bytes as f64 / seconds / o.players as f64
    );
}

/// Ce que chacun a reçu pendant une mesure.
#[derive(Default)]
struct Received {
    delays_us: Vec<u64>,
    bytes: u64,
}

/// Les bouches et les oreilles de tous les joueurs du banc, chacune sur son fil.
struct Crowd {
    /// Combien, en pour cent, parlent en ce moment.
    talking: Arc<AtomicUsize>,
    measure: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    mouths: std::thread::JoinHandle<u64>,
    ears: std::thread::JoinHandle<Vec<Received>>,
}

/// Trois moments : personne ne parle, puis certains, puis tous. Chaque mesure a ses oreilles.
fn crowd(voices: Vec<PlayerVoices>) -> Crowd {
    let (talking, measure, stop) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
    let epoch = Instant::now();
    let mouths = std::thread::spawn({
        let (voices, talking, stop) = (voices.clone(), talking.clone(), stop.clone());
        move || {
            let (mut refused, mut frame, mut voice) = (0u64, Vec::new(), [7u8; VOICE]);
            for turn in 0u64.. {
                std::thread::sleep(Duration::from_millis(turn * FRAME_MS).saturating_sub(epoch.elapsed()));
                if stop.load(Relaxed) {
                    break;
                }
                let some = talking.load(Relaxed);
                for v in voices.iter().enumerate().filter(|(i, _)| talks(*i, some)).map(|(_, v)| v) {
                    voice[..8].copy_from_slice(&(epoch.elapsed().as_micros() as u64).to_le_bytes());
                    frame.clear();
                    Spoken { seq: turn as u16, clock: turn as u32 * FRAME as u32, routes: Routes::RADIO, reach: Reach::Talk, start: false, voice: &voice }.write(&mut frame);
                    refused += u64::from(!v.send(&frame));
                }
            }
            refused
        }
    });
    let ears = std::thread::spawn({
        let (measure, stop) = (measure.clone(), stop.clone());
        move || {
            let (mut all, mut on) = (Vec::new(), false);
            while !stop.load(Relaxed) {
                let now = measure.load(Relaxed);
                if now && !on {
                    all.push(Received::default());
                }
                on = now;
                for v in &voices {
                    while let Some(batch) = v.receive() {
                        let Some(r) = all.last_mut().filter(|_| on) else { continue };
                        r.bytes += batch.len() as u64;
                        let arrived = epoch.elapsed().as_micros() as u64;
                        r.delays_us.extend(heard(&batch).filter_map(|h| Some(arrived.saturating_sub(u64::from_le_bytes(h.voice.first_chunk::<8>().copied()?)))));
                    }
                }
                std::thread::sleep(Duration::from_millis(1));
            }
            all
        }
    });
    Crowd { talking, measure, stop, mouths, ears }
}

fn with_the_program(o: &Options, exe: &Path) -> Result<(), String> {
    let port = UdpSocket::bind("127.0.0.1:0").and_then(|s| s.local_addr()).map_err(|e| e.to_string())?.port();
    let data = data::voices(&o.data, port, o.players)?;
    let (mut child, mut console, _) = program::launch_program(exe, &data)?;
    let handle = system::handle(&child);
    let result = (|| -> Result<(), String> {
        console.wait("Server ready:", Duration::from_secs(120))?;
        let address: SocketAddr = ([127, 0, 0, 1], port).into();
        let (key, _) = macca_network::discover(address, Duration::from_secs(10)).map_err(|e| format!("{e:?}"))?;
        let mut players = Vec::with_capacity(o.players);
        for i in 0..o.players {
            let mut endpoint = ClientEndpoint::connect(address, key.pinned(), Settings::default())?;
            endpoint.send(Target::Server, Message::Arrival { name: format!("Voice {}", i + 1), identifiers: vec![HEARS.to_owned()] })?;
            players.push(endpoint);
        }
        // Ce que le serveur leur dit se lit et s'oublie, pour qu'aucune file ne se remplisse.
        let empty = |players: &mut Vec<ClientEndpoint>, during: Duration| {
            let (end, mut welcomed) = (Instant::now() + during, 0);
            while Instant::now() < end {
                for p in players.iter_mut() {
                    while let Some((_, m)) = p.receive() {
                        welcomed += usize::from(matches!(m, Message::Welcome { .. }));
                    }
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            welcomed
        };
        let inside = empty(&mut players, Duration::from_secs(5));
        if inside != o.players {
            return Err(format!("{inside} joueurs accueillis sur {}", o.players));
        }
        let c = crowd(players.iter().map(ClientEndpoint::voices).collect());
        let cycles = system::Cycles::calibrate();
        let mut lines = Vec::new();
        for some in [0, o.talking, 100] {
            c.talking.store(some, Relaxed);
            empty(&mut players, Duration::from_secs(2));
            let (before, t) = (cycles.read(Some(handle)), Instant::now());
            c.measure.store(true, Relaxed);
            empty(&mut players, Duration::from_secs(o.seconds));
            c.measure.store(false, Relaxed);
            let window = t.elapsed();
            lines.push((some, cycles.for_cent(before, cycles.read(Some(handle)), window), window.as_secs_f64()));
            empty(&mut players, Duration::from_millis(50));
        }
        c.stop.store(true, Relaxed);
        let refused = c.mouths.join().unwrap_or_default();
        let received = c.ears.join().unwrap_or_default();
        for ((some, cpu, window), mut r) in lines.into_iter().zip(received) {
            let talkers = (0..o.players).filter(|i| talks(*i, some)).count();
            // Chacun entend au plus six voix ; qui parle ne s'entend pas.
            let due: usize = (0..o.players).map(|i| (talkers - usize::from(talks(i, some))).min(VOICES)).sum();
            let (got, due) = (r.delays_us.len() as f64, due as f64 * FRAMES_PER_SECOND * window);
            println!(
                "serveur joueurs={} parlent={talkers} processeur={} % d'un coeur ; voix_recues={:.1} % des attendues, {:.1} par joueur ; octets_par_joueur_s={:.0} ; retard_us {}",
                o.players,
                cpu.map_or("inconnu".to_owned(), |c| format!("{c:.1}")),
                if due > 0.0 { got / due * 100.0 } else { 100.0 },
                got / window / FRAMES_PER_SECOND / o.players as f64,
                r.bytes as f64 / window / o.players as f64,
                summarize(&mut r.delays_us).raw()
            );
        }
        println!("trames non parties, faute de place dans la connexion : {refused}");
        players.iter_mut().for_each(|p| p.close("the bench is over"));
        console.write("quit")?;
        console.wait("Server stopped.", Duration::from_secs(60)).map(|_| ())
    })();
    program::finish(&mut child, &console, result.is_ok());
    result
}

pub fn launch(o: &Options) -> Result<(), String> {
    if !(2..=2_000).contains(&o.players) || o.talking > 100 || o.seconds == 0 {
        return Err("--players : de 2 à 2 000 ; --talking : de 0 à 100 ; --seconds : au moins une".to_owned());
    }
    println!("banc=voice joueurs={} parlent={} % secondes={} disposition={:?}", o.players, o.talking, o.seconds, o.layout);
    for talking in [o.talking, 100] {
        relay_alone(o, talking);
    }
    o.exe.as_deref().map_or(Ok(()), |exe| with_the_program(o, exe))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_share_of_the_crowd_talks() {
        for (among, some, expected) in [(100, 25, 25), (200, 25, 50), (64, 100, 64), (64, 0, 0)] {
            assert_eq!((0..among).filter(|i| talks(*i, some)).count(), expected, "{among} joueurs, {some} %");
        }
    }

    #[test]
    fn nobody_stands_on_anybody() {
        for (layout, wide) in [(Layout::Dense, 10.0), (Layout::City, 4.0)] {
            let all: Vec<[f32; 3]> = (0..200).map(|i| layout.seat(i)).collect();
            let gap = |a: &[f32; 3], b: &[f32; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
            let nearest = all.iter().enumerate().flat_map(|(i, a)| all[..i].iter().map(move |b| gap(a, b))).fold(f32::MAX, f32::min);
            assert!(nearest > 0.4, "{layout:?} : {nearest}");
            assert!(gap(&all[0], &all[9]) <= wide * 2.0, "{layout:?}");
        }
    }
}
