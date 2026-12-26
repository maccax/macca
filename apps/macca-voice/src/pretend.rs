//! Un faux micro et un faux casque, pour le banc à deux jeux : le micro de personne ne s'ouvre, aucun son ne sort. Le reste du vocal est le vrai. Absent de ce qui se publie (`--features pretend`).
//!     BRIDGE_VOICE_TONE=440        la note que dit ce faux micro : sept dixièmes au début de chaque seconde de l'heure du PC, la même pour les deux jeux ; muet sans elle
//!     BRIDGE_VOICE_HEARD=<f.wav>   ce qu'entend ce faux casque ; l'heure de son premier échantillon, en microsecondes, dans <f.wav>.txt. Un dossier : <joueur>.wav
//!     BRIDGE_VOICE_TALK=near       il parle sans que personne tienne de touche : near, radio (de près et à la radio)
//! Les deux jeux d'un banc partagent leurs réglages : « bench-A=440;bench-B=660 » donne à chacun le sien, par son nom (MACCA_LUA_PLAYER).

use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use macca_voice::packet::Routes;
use macca_voice::{FRAME, FRAME_MS, RATE};

const SECOND_US: u64 = 1_000_000;
/// Le silence qui reste est plus court qu'une respiration (`lips.rs`) : les lèvres bougent sans s'arrêter.
const NOTE_US: u64 = 700_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Microphone,
    Headphones,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub usual: bool,
}

/// Ceux du vrai (`device.rs`) ; ici, tout marche tout de suite.
#[allow(dead_code)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Opening,
    Running,
    Forbidden,
    Missing(String),
}

pub fn list(way: Way) -> windows::core::Result<Vec<Device>> {
    let name = if way == Way::Microphone { "Pretend microphone" } else { "Pretend headphones" };
    Ok(vec![Device { id: name.to_owned(), name: name.to_owned(), usual: true }])
}

pub struct Running {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

/// Un seul de chaque : rien ne change jamais.
pub fn wanted(_: Way, _: &str) -> Option<String> {
    None
}

impl Running {
    pub fn state(&self) -> State {
        State::Running
    }

    pub fn opened(&self) -> Option<String> {
        None
    }

    pub fn reopen(&self) {}

    /// `turn` : une trame de plus, et l'heure de son premier échantillon.
    fn start(name: &str, mut turn: impl FnMut(u64) + Send + 'static) -> std::io::Result<Running> {
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        let thread = std::thread::Builder::new().name(name.to_owned()).spawn(move || {
            let (start, first) = (Instant::now(), SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_micros() as u64));
            for k in 0.. {
                let due = Duration::from_millis(k * FRAME_MS);
                std::thread::sleep(due.saturating_sub(start.elapsed()));
                if stopping.load(Relaxed) {
                    return;
                }
                turn(first + due.as_micros() as u64);
            }
        })?;
        Ok(Running { stop, thread: Some(thread) })
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Le réglage de ce joueur, dans celui du banc.
fn of(all: &str, player: &str) -> Option<String> {
    let mut each = all.split(';').map(|one| one.split_once('=').map_or((player, one), |(who, what)| (who.trim(), what)));
    each.find(|(who, _)| *who == player).map(|(_, what)| what.trim().to_owned()).filter(|what| !what.is_empty())
}

fn setting(name: &str) -> Option<String> {
    of(&std::env::var(name).ok()?, &std::env::var("MACCA_LUA_PLAYER").unwrap_or_default())
}

/// Ce que dit sa bouche, à la place de ses touches.
pub fn talk() -> Option<Routes> {
    match setting("BRIDGE_VOICE_TALK")?.as_str() {
        "near" => Some(Routes::NEAR.with(Routes::CALL)),
        "radio" => Some(Routes::NEAR.with(Routes::CALL).with(Routes::RADIO)),
        _ => None,
    }
}

/// La note à cet instant de l'heure du PC.
fn note(tone: f64, at_us: f64) -> f32 {
    let within = at_us % SECOND_US as f64;
    if tone <= 0.0 || within >= NOTE_US as f64 { 0.0 } else { ((within / SECOND_US as f64) * tone * std::f64::consts::TAU).sin() as f32 * 0.5 }
}

pub fn microphone(_: String, mut heard: impl FnMut(&[f32; FRAME]) + Send + 'static) -> std::io::Result<Running> {
    let tone = setting("BRIDGE_VOICE_TONE").and_then(|t| t.parse().ok()).unwrap_or(0.0);
    Running::start("faux-micro", move |at| heard(&std::array::from_fn(|i| note(tone, at as f64 + i as f64 * SECOND_US as f64 / f64::from(RATE)))))
}

/// Un en-tête de WAV, en seize bits et deux oreilles ; sa longueur ne se sait qu'à la fin, et ce programme est arrêté d'un coup : la plus grande.
fn header() -> [u8; 44] {
    let mut h = [0u8; 44];
    let mut put = |at: usize, bytes: &[u8]| h[at..at + bytes.len()].copy_from_slice(bytes);
    put(0, b"RIFF");
    put(4, &0x7fff_ffffu32.to_le_bytes());
    put(8, b"WAVEfmt ");
    put(16, &16u32.to_le_bytes());
    put(20, &1u16.to_le_bytes());
    put(22, &2u16.to_le_bytes());
    put(24, &RATE.to_le_bytes());
    put(28, &(RATE * 4).to_le_bytes());
    put(32, &4u16.to_le_bytes());
    put(34, &16u16.to_le_bytes());
    put(36, b"data");
    put(40, &(0x7fff_ffffu32 - 36).to_le_bytes());
    h
}

pub fn headphones(_: String, mut next: impl FnMut(&mut [[f32; 2]; FRAME]) + Send + 'static) -> std::io::Result<Running> {
    let path = setting("BRIDGE_VOICE_HEARD").map(PathBuf::from).map(|p| if p.is_dir() { p.join(format!("{}.wav", std::env::var("MACCA_LUA_PLAYER").unwrap_or_default())) } else { p });
    let mut file = path.as_ref().map(File::create).transpose()?;
    if let Some(f) = &mut file {
        f.write_all(&header())?;
    }
    let (mut frame, mut told) = ([[0.0f32; 2]; FRAME], false);
    Running::start("faux-casque", move |at| {
        next(&mut frame);
        let Some(f) = &mut file else { return };
        if !std::mem::replace(&mut told, true) {
            let mut beside = path.clone().unwrap_or_default().into_os_string();
            beside.push(".txt");
            let _ = std::fs::write(beside, at.to_string());
        }
        let bytes: Vec<u8> = frame.iter().flatten().flat_map(|s| ((s.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes()).collect();
        let _ = f.write_all(&bytes);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_note_is_the_same_for_everyone_at_the_same_second() {
        let at = |us: u64| note(440.0, us as f64);
        assert!(at(5 * SECOND_US + 500) > 0.4 && at(5 * SECOND_US + 500) == at(9 * SECOND_US + 500), "un quart de période après la seconde");
        assert_eq!((at(5 * SECOND_US + NOTE_US), at(5 * SECOND_US + 900_000), note(0.0, 500.0)), (0.0, 0.0, 0.0));
    }

    #[test]
    fn two_games_share_their_settings() {
        let both = "bench-A=440; bench-B = 660";
        assert_eq!((of(both, "bench-A").as_deref(), of(both, "bench-B").as_deref(), of(both, "autre")), (Some("440"), Some("660"), None));
        assert_eq!((of("880", "bench-A").as_deref(), of("", "bench-A")), (Some("880"), None));
    }

    #[test]
    fn the_header_is_one_of_a_stereo_wav() {
        let h = header();
        assert_eq!((&h[..4], &h[8..16], &h[36..40]), (&b"RIFF"[..], &b"WAVEfmt "[..], &b"data"[..]));
        assert_eq!((h[22], u32::from_le_bytes(h[24..28].try_into().unwrap()), h[34]), (2, 48_000, 16));
    }
}
