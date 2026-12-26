//! Le programme du son (`macca-voice.exe`), à côté de celui-ci : lancé quand le jeu ouvre le vocal, mort avec lui. Les ordres du jeu et les voix du serveur y entrent, les trames du micro et les
//! niveaux en sortent (`macca_voice::wire`). S'il tombe, la partie continue : il est relancé, et ce que le jeu avait dit lui est redit.

use std::collections::{HashMap, VecDeque};
use std::io::{BufReader, BufWriter};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::time::{Duration, Instant};

use macca_voice::wire::{self, FromSound, ToSound};

/// Ni fenêtre ni console.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// Les messages qui attendent d'un côté ou de l'autre ; au-delà, les plus neufs tombent.
const WAITING: usize = 256;
/// Un programme qui tombe, ou ne démarre pas, se relance après ce temps ; après autant de chutes de suite, une fois par minute seulement.
const AGAIN: Duration = Duration::from_secs(2);
const FALLS_MAX: u32 = 5;
const LATER: Duration = Duration::from_secs(60);
/// Tenu ce temps, ses chutes d'avant s'oublient.
const STEADY: Duration = Duration::from_secs(60);

struct Running {
    child: Child,
    orders: SyncSender<Vec<u8>>,
    said: Receiver<FromSound>,
    since: Instant,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Ce que le jeu a dit une seule fois, pour le redire à un programme relancé. Les places et la touche, elles, reviennent toutes seules : une vieille touche tenue ne rouvre jamais un micro.
#[derive(Default)]
struct Known {
    devices: Option<ToSound>,
    reaches: Option<ToSound>,
    volumes: HashMap<u32, ToSound>,
}

pub struct Sound {
    program: PathBuf,
    wake: Arc<dyn Fn() + Send + Sync>,
    running: Option<Running>,
    known: Known,
    /// Ce qui attend une place : le dernier mot sur chaque chose, dit dès qu'il y en a.
    owed: VecDeque<ToSound>,
    falls: u32,
    again: Option<Instant>,
}

impl Sound {
    pub fn new(wake: Arc<dyn Fn() + Send + Sync>) -> Sound {
        let program = std::env::current_exe().map(|p| p.with_file_name("macca-voice.exe")).unwrap_or_default();
        Sound { program, wake, running: None, known: Known::default(), owed: VecDeque::new(), falls: 0, again: None }
    }

    /// Le programme est là : à son arrivée, le joueur dit au serveur qu'il sait jouer les voix. Le vocal ne s'ouvre qu'après l'accueil, avec les réglages du serveur.
    pub fn installed(&self) -> bool {
        self.program.is_file()
    }

    /// Un ordre du jeu, tel qu'il l'a écrit. Un lot de voix ne vient que du serveur.
    pub fn obey(&mut self, order: &[u8]) {
        let Some(read) = ToSound::read(order).filter(|o| !matches!(o, ToSound::Batch(_))) else { return };
        let first = self.known.devices.is_none() && matches!(read, ToSound::Devices { .. });
        match &read {
            ToSound::Devices { .. } => self.known.devices = Some(read.clone()),
            ToSound::Reaches(_) => self.known.reaches = Some(read.clone()),
            // Le volume ordinaire n'a rien à redire.
            ToSound::Volume { player, volume } if *volume == 1.0 => drop(self.known.volumes.remove(player)),
            ToSound::Volume { player, .. } => drop(self.known.volumes.insert(*player, read.clone())),
            ToSound::Talk { .. } | ToSound::Scene { .. } | ToSound::Batch(_) => {}
        }
        if first {
            self.launch();
        } else if matches!(read, ToSound::Scene { .. }) {
            // Elles reviennent trente fois par seconde.
            self.give(order.to_vec());
        } else {
            self.owe(read);
            self.settle();
        }
    }

    /// Les voix passent après ce qui attend : un joueur qu'on vient de bloquer ne s'entend plus.
    pub fn play(&self, voices: Vec<u8>) {
        if self.owed.is_empty() {
            self.give(ToSound::Batch(voices).to_bytes());
        }
    }

    /// Faux : pas de place.
    fn give(&self, message: Vec<u8>) -> bool {
        self.running.as_ref().is_some_and(|r| r.orders.try_send(message).is_ok())
    }

    fn owe(&mut self, order: ToSound) {
        let same = |o: &ToSound| match (o, &order) {
            (ToSound::Volume { player: a, .. }, ToSound::Volume { player: b, .. }) => a == b,
            (a, b) => std::mem::discriminant(a) == std::mem::discriminant(b),
        };
        self.owed.retain(|o| !same(o));
        self.owed.push_back(order);
    }

    fn settle(&mut self) {
        while let Some(order) = self.owed.front().map(ToSound::to_bytes)
            && self.give(order)
        {
            self.owed.pop_front();
        }
    }

    /// Ce que le programme a dit depuis la dernière fois ; relancé s'il est tombé.
    pub fn said(&mut self) -> Option<FromSound> {
        if self.again.is_some_and(|at| Instant::now() >= at) {
            self.launch();
        }
        self.settle();
        let r = self.running.as_ref()?;
        match r.said.try_recv() {
            Ok(m) => Some(m),
            Err(std::sync::mpsc::TryRecvError::Empty) => None,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.falls = if r.since.elapsed() > STEADY { 1 } else { self.falls + 1 };
                eprintln!("macca-net : le programme du son est tombé ({} fois)", self.falls);
                self.rest();
                None
            }
        }
    }

    /// Il n'est plus là : il se relancera.
    fn rest(&mut self) {
        self.running = None;
        self.owed.clear();
        self.again = Some(Instant::now() + if self.falls < FALLS_MAX { AGAIN } else { LATER });
    }

    fn launch(&mut self) {
        self.again = None;
        match self.start() {
            Ok(r) => {
                self.running = Some(r);
                let k = &self.known;
                self.owed = [&k.devices, &k.reaches].into_iter().flatten().chain(k.volumes.values()).cloned().collect();
                self.settle();
            }
            Err(e) => {
                self.falls += 1;
                eprintln!("macca-net : le programme du son ne démarre pas ({e})");
                self.rest();
            }
        }
    }

    fn start(&self) -> std::io::Result<Running> {
        let mut child = Command::new(&self.program).arg("--service").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW).spawn()?;
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else { return Err(std::io::ErrorKind::BrokenPipe.into()) };
        let (orders, waiting) = sync_channel::<Vec<u8>>(WAITING);
        let (tell, said) = sync_channel(WAITING);
        let wake = self.wake.clone();
        let threads = || -> std::io::Result<()> {
            std::thread::Builder::new().name("voix-ordres".into()).spawn(move || {
                let mut pipe = BufWriter::new(input);
                while waiting.recv().is_ok_and(|m| wire::write(&mut pipe, &m).is_ok()) {}
            })?;
            std::thread::Builder::new().name("voix-retour".into()).spawn(move || {
                let (mut pipe, mut message) = (BufReader::new(output), Vec::new());
                while wire::read(&mut pipe, &mut message).unwrap_or(false) {
                    if let Some(m) = FromSound::read(&message) {
                        let _ = tell.try_send(m);
                        wake();
                    }
                }
            })?;
            Ok(())
        };
        if let Err(e) = threads() {
            let _ = child.kill();
            return Err(e);
        }
        Ok(Running { child, orders, said, since: Instant::now() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macca_voice::packet::{Reach, Routes};

    fn devices() -> Vec<u8> {
        ToSound::Devices { microphone: String::new(), headphones: String::new() }.to_bytes()
    }

    #[test]
    fn nothing_runs_until_the_game_opens_the_voice() {
        let mut s = Sound::new(Arc::new(|| {}));
        s.obey(&ToSound::Talk { open: true, routes: Routes::NEAR, reach: Reach::Talk }.to_bytes());
        s.play(vec![1, 2, 3]);
        assert!(s.running.is_none() && s.said().is_none());
        s.obey(&ToSound::Volume { player: 4, volume: 0.0 }.to_bytes());
        s.obey(&ToSound::Volume { player: 5, volume: 0.5 }.to_bytes());
        s.obey(&ToSound::Volume { player: 5, volume: 1.0 }.to_bytes());
        assert_eq!(s.known.volumes.len(), 1, "un joueur bloqué le reste, pour le jour où il s'ouvre");
        s.obey(&[250, 1, 2]);
        s.obey(&ToSound::Batch(vec![1]).to_bytes());
        assert!(s.running.is_none(), "un ordre abîmé, et une voix qui ne vient pas du serveur");
    }

    /// Le programme ne lit plus : le dernier mot sur chaque chose attend, jamais une file sans fin.
    #[test]
    fn only_the_last_word_waits() {
        let mut s = Sound::new(Arc::new(|| {}));
        let talk = |open| ToSound::Talk { open, routes: Routes::NEAR, reach: Reach::Talk };
        for k in 0..1_000u16 {
            s.obey(&ToSound::Volume { player: 1 + u32::from(k % 3), volume: f32::from(k) / 1000.0 }.to_bytes());
            s.obey(&talk(k % 2 == 0).to_bytes());
        }
        assert_eq!(s.owed.len(), 4, "trois joueurs et une touche");
        assert!(s.owed.contains(&ToSound::Volume { player: 1, volume: 0.999 }) && s.owed.contains(&talk(false)), "{:?}", s.owed);
    }

    /// Un programme absent, ou un autre à sa place, ne bloque rien et se relance, de moins en moins souvent.
    #[test]
    fn a_program_that_falls_does_not_take_the_game_with_it() {
        let mut s = Sound::new(Arc::new(|| {}));
        s.obey(&devices());
        assert!(!s.installed() && s.running.is_none() && s.again.is_some(), "pas de programme à côté de celui-ci : il réessaiera");
        s.falls = 0;
        // Celui des essais refuse « --service » et sort tout de suite.
        s.program = std::env::current_exe().unwrap();
        s.launch();
        let start = Instant::now();
        while s.falls < 2 && start.elapsed() < Duration::from_secs(30) {
            assert!(s.said().is_none());
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(s.falls, 2);
        s.falls = FALLS_MAX - 1;
        s.again = None;
        s.launch();
        while s.running.is_some() && start.elapsed() < Duration::from_secs(60) {
            let _ = s.said();
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(s.running.is_none() && s.again.is_some_and(|at| at > Instant::now() + AGAIN * 2), "au bout de cinq chutes, une fois par minute");
    }
}
