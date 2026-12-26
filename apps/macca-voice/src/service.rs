//! Au service du programme réseau du jeu (`macca-net`) : ses ordres arrivent par l'entrée, les trames du micro et les niveaux des voix repartent par la sortie (`macca_voice::wire`). L'entrée fermée,
//! tout s'arrête.
//!
//! Le micro n'est même pas ouvert tant que le joueur n'a pas parlé : Windows montre son témoin à la première pression de la touche, et l'éteint une minute après la dernière.

use std::collections::HashMap;
use std::sync::mpsc::{SyncSender, sync_channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime};

use macca_voice::listen::Listener;
use macca_voice::mix::{Ear, Place, level};
use macca_voice::packet::{Reach, Routes};
use macca_voice::speak::{Mouth, clock_at};
use macca_voice::wire::{self, DeviceState, FromSound, ToSound};
use windows::Win32::System::Threading::{GetCurrentProcess, HIGH_PRIORITY_CLASS, SetPriorityClass};

use crate::device::{self, Running, State, Way};

/// Vingt fois par seconde : assez pour des lèvres et un témoin.
const LEVELS_EVERY: Duration = Duration::from_millis(50);
/// Le micro se referme quand le joueur ne parle plus depuis ce temps. À sa prise de parole suivante, il lui faut un dixième de seconde pour se rouvrir.
const MICROPHONE_REST: Duration = Duration::from_secs(60);
/// Le jeu redit sa touche quatre fois par seconde. Sans nouvelles pendant ce temps, la bouche se ferme : un ordre perdu, un jeu figé ou tombé ne laissent jamais un micro ouvert.
const UNSAID: Duration = Duration::from_millis(1500);
/// Le micro qui ne donne rien pendant ce temps n'est plus là : sa mesure ne dit plus rien, et à son retour le mot recommence.
const GAP: Duration = Duration::from_millis(200);
/// Sans nouvelles du jeu pendant ce temps, on ne sait plus où sont les autres : les voix de près se taisent, les radios et les appels restent.
const PLACES_LAST: Duration = Duration::from_secs(2);
/// L'appareil choisi revient, ou celui de Windows change : on regarde aussi souvent, et l'état des appareils se redit.
const WATCH_EVERY: Duration = Duration::from_secs(2);
/// Ce qui attend la sortie. Au-delà, le réseau ne lit plus : le plus neuf tombe.
const WAITING: usize = 64;

struct Ears {
    listener: Listener,
    ear: Ear,
    places: HashMap<u32, Place>,
    placed: Option<Instant>,
    /// Le volume choisi pour un joueur ; sous 0, celui de toutes les voix.
    volumes: HashMap<u32, f32>,
}

impl Ears {
    fn turn(&mut self, now_ms: u64, out: &mut [[f32; 2]; macca_voice::FRAME]) {
        let known = self.placed.is_some_and(|at| at.elapsed() < PLACES_LAST);
        let Ears { listener, ear, places, volumes, .. } = self;
        let all = volumes.get(&0).copied().unwrap_or(1.0);
        listener.turn(now_ms, ear, |p| places.get(&p).copied().filter(|_| known), |p| all * volumes.get(&p).copied().unwrap_or(1.0), out);
    }
}

struct Talk {
    open: bool,
    routes: Routes,
    reach: Reach,
    /// La force de sa propre voix, pour son témoin et ses lèvres, et quand elle a été prise.
    level: f32,
    measured: Instant,
    /// Quand le jeu l'a dit ouverte pour la dernière fois ; vide : le micro peut se reposer.
    said: Option<Instant>,
}

impl Talk {
    /// Le jeu l'a redit il y a peu.
    fn fresh(&self) -> bool {
        self.said.is_some_and(|at| at.elapsed() < UNSAID)
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn state(running: Option<&Running>) -> DeviceState {
    match running.map(Running::state) {
        None | Some(State::Missing(_)) => DeviceState::Missing,
        Some(State::Opening) => DeviceState::Opening,
        Some(State::Running) => DeviceState::Running,
        Some(State::Forbidden) => DeviceState::Forbidden,
    }
}

#[derive(Default)]
struct Devices {
    /// Le jeu a ouvert le vocal : le casque doit tourner.
    asked: bool,
    microphone: Option<Running>,
    headphones: Option<Running>,
    /// Ceux que le joueur a choisis, par leur nom ; vide : ceux de Windows.
    names: (String, String),
}

#[derive(Clone)]
struct Service {
    start: Instant,
    ears: Arc<Mutex<Ears>>,
    talk: Arc<Mutex<Talk>>,
    devices: Arc<Mutex<Devices>>,
    out: SyncSender<Vec<u8>>,
}

impl Service {
    fn now_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }

    fn open(&self, microphone: String, headphones: String) {
        // Les anciens se ferment d'abord, hors du verrou : certains pilotes n'ouvrent un appareil qu'une fois. D'ici là, personne d'autre n'en ouvre.
        let old = std::mem::replace(&mut *lock(&self.devices), Devices { names: (microphone, headphones), ..Devices::default() });
        drop(old);
        let mut devices = lock(&self.devices);
        devices.asked = true;
        self.open_headphones(&mut devices);
    }

    fn open_headphones(&self, devices: &mut Devices) {
        let me = self.clone();
        devices.headphones = device::headphones(devices.names.1.clone(), move |out| lock(&me.ears).turn(me.now_ms(), out)).ok();
    }

    /// Il parle : le micro s'ouvre, s'il ne l'est pas déjà.
    fn open_microphone(&self) -> Result<(), String> {
        let mut devices = lock(&self.devices);
        if devices.microphone.is_some() {
            return Ok(());
        }
        let (mut mouth, talk, out, mut heard_at) = (Mouth::new(clock_at(SystemTime::now()))?, self.talk.clone(), self.out.clone(), Instant::now());
        let heard = device::microphone(devices.names.0.clone(), move |sound| {
            // Débranché puis revenu, ou le PC endormi : un mot recommence, à l'heure.
            let gap = std::mem::replace(&mut heard_at, Instant::now()).elapsed();
            if gap > GAP {
                mouth.resume(gap);
            }
            let (open, routes, reach) = {
                let mut t = lock(&talk);
                // Jugé ici aussi : le fil qui surveille attend parfois Windows.
                let open = t.open && t.fresh();
                (t.level, t.measured) = (if open { level(sound) } else { 0.0 }, Instant::now());
                (open, t.routes, t.reach)
            };
            if let Some(frame) = mouth.frame(sound, open, routes, reach) {
                let _ = out.try_send(FromSound::Frame(frame).to_bytes());
            }
        });
        devices.microphone = heard.ok();
        Ok(())
    }

    fn obey(&self, order: ToSound) -> Result<(), String> {
        match order {
            ToSound::Batch(voices) => lock(&self.ears).listener.receive(self.now_ms(), &voices),
            ToSound::Scene { ear, places } => {
                let mut e = lock(&self.ears);
                (e.ear, e.placed) = (ear, Some(Instant::now()));
                e.places.clear();
                e.places.extend(places);
            }
            ToSound::Talk { open, routes, reach } => {
                // Au banc à deux jeux, sans clavier ni vrai micro.
                #[cfg(feature = "pretend")]
                let (open, routes) = device::talk().map_or((open, routes), |by| (true, by));
                {
                    let mut t = lock(&self.talk);
                    (t.open, t.routes, t.reach) = (open, routes, reach);
                    if open {
                        t.said = Some(Instant::now());
                    } else {
                        t.level = 0.0;
                    }
                }
                if open {
                    self.open_microphone()?;
                }
            }
            ToSound::Volume { player, volume } => {
                lock(&self.ears).volumes.insert(player, volume);
            }
            ToSound::Reaches(r) => lock(&self.ears).listener.reaches = r,
            ToSound::Devices { microphone, headphones } => self.open(microphone, headphones),
        }
        Ok(())
    }

    /// Le micro fermé après un long silence. Décidé et pris sous les deux verrous : une touche pressée à cet instant n'y perd pas son micro.
    fn rest(&self) {
        let old = {
            let (mut devices, mut talk) = (lock(&self.devices), lock(&self.talk));
            if talk.open && !talk.fresh() {
                (talk.open, talk.level) = (false, 0.0);
            }
            let rests = !talk.open && talk.said.is_some_and(|at| at.elapsed() > MICROPHONE_REST);
            if rests {
                talk.said = None;
                devices.microphone.take()
            } else {
                None
            }
        };
        // Hors des verrous : fermer un appareil attend son fil, qui les veut parfois.
        drop(old);
    }

    /// Chaque appareil suit celui que le joueur a choisi, ou celui de Windows : un casque rebranché reprend sa place. Le casque qui n'a pas pu s'ouvrir réessaie.
    fn follow(&self) {
        let running = {
            let d = lock(&self.devices);
            [(Way::Microphone, &d.microphone, &d.names.0), (Way::Headphones, &d.headphones, &d.names.1)].map(|(way, r, name)| (way, r.as_ref().and_then(Running::opened), name.clone()))
        };
        // Windows répond hors du verrou.
        let moved = running.map(|(way, opened, name)| (way, opened.is_some_and(|id| device::wanted(way, &name).is_some_and(|other| other != id))));
        let mut d = lock(&self.devices);
        for (way, _) in moved.into_iter().filter(|m| m.1) {
            if let Some(r) = if way == Way::Microphone { &d.microphone } else { &d.headphones } {
                r.reopen();
            }
        }
        if d.asked && d.headphones.is_none() {
            self.open_headphones(&mut d);
        }
    }

    /// Ceux qu'on entend, et moi.
    fn levels(&self) -> Vec<(u32, u8, Routes)> {
        let force = |l: f32| (l.clamp(0.0, 1.0) * 255.0) as u8;
        let now = self.now_ms();
        let mut all: Vec<(u32, u8, Routes)> = lock(&self.ears).listener.speaking(now).map(|(p, l, by)| (p, force(l), by)).collect();
        let t = lock(&self.talk);
        if t.open && t.level > 0.0 && t.measured.elapsed() < GAP {
            all.push((0, force(t.level), t.routes));
        }
        all
    }

    /// Le fil des niveaux : ce qui a changé, et ce qui se surveille.
    fn keep(&self) {
        let (mut quiet, mut told, mut looked) = (true, None, Instant::now());
        loop {
            std::thread::sleep(LEVELS_EVERY);
            self.rest();
            let all = self.levels();
            // Le silence se dit une fois, quand il est arrivé jusqu'au réseau.
            let none = all.is_empty();
            if !(none && quiet) {
                quiet = self.out.try_send(FromSound::Levels(all).to_bytes()).is_ok() && none;
            }
            if looked.elapsed() >= WATCH_EVERY {
                (looked, told) = (Instant::now(), None);
                self.follow();
            }
            let now = {
                let d = lock(&self.devices);
                let microphone = if d.microphone.is_some() { state(d.microphone.as_ref()) } else { DeviceState::Resting };
                (microphone, state(d.headphones.as_ref()))
            };
            if told != Some(now) && self.out.try_send(FromSound::Devices { microphone: now.0, headphones: now.1 }.to_bytes()).is_ok() {
                told = Some(now);
            }
        }
    }
}

pub fn run() -> Result<(), String> {
    // Le jeu prend tout le processeur : un fil d'ici qui tient le mélange ne doit pas attendre son tour pendant que le casque se vide. Ce programme ne prend presque rien.
    // SAFETY : la priorité de ce programme, par sa propre poignée.
    let _ = unsafe { SetPriorityClass(GetCurrentProcess(), HIGH_PRIORITY_CLASS) };
    let (out, waiting) = sync_channel::<Vec<u8>>(WAITING);
    std::thread::Builder::new()
        .name("voix-sortie".to_owned())
        .spawn(move || {
            let mut pipe = std::io::stdout().lock();
            // Une sortie fermée : le programme réseau n'est plus là.
            while waiting.recv().is_ok_and(|m| wire::write(&mut pipe, &m).is_ok()) {}
            std::process::exit(0);
        })
        .map_err(|e| e.to_string())?;
    let service = Service {
        start: Instant::now(),
        ears: Arc::new(Mutex::new(Ears { listener: Listener::default(), ear: Ear { at: [0.0; 3], right: [1.0, 0.0, 0.0] }, places: HashMap::new(), placed: None, volumes: HashMap::new() })),
        talk: Arc::new(Mutex::new(Talk { open: false, routes: Routes::NEAR, reach: Reach::Talk, level: 0.0, measured: Instant::now(), said: None })),
        devices: Arc::default(),
        out,
    };
    let keeper = service.clone();
    std::thread::Builder::new().name("voix-niveaux".to_owned()).spawn(move || keeper.keep()).map_err(|e| e.to_string())?;
    let (mut pipe, mut message) = (std::io::stdin().lock(), Vec::new());
    while wire::read(&mut pipe, &mut message).map_err(|e| e.to_string())? {
        // Un ordre abîmé se laisse tomber.
        if let Some(order) = ToSound::read(&message) {
            service.obey(order)?;
        }
    }
    Ok(())
}
