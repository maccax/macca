//! Le fil du relais des voix (`macca_voice::relay`) : toutes les vingt millisecondes, les trames des joueurs repartent vers ceux qui les entendent. Le serveur de jeu lui dit seulement qui est là, où, et
//! sur quel canal ([`Fact`]) ; il n'attend jamais après lui.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use macca_voice::choose::Reaches;
use macca_voice::relay::{Count, Relay};
use macca_voice::{FRAME_MS, VOICES};

use crate::ServerVoices;

/// Les joueurs et leurs connexions, vus du relais : ceux du serveur de jeu, ou ceux de la machine des voix (`voice_host`).
pub(crate) trait Lane: Send + 'static {
    fn players(&self) -> Vec<u32>;
    /// Combien de voix sa connexion peut porter.
    fn room(&self, player: u32) -> usize;
    fn receive(&self) -> Option<(u32, Vec<u8>)>;
    fn send(&self, player: u32, batch: &[u8]) -> bool;
    /// Ce que le relais a fait depuis son départ, et le temps qu'il y a passé : à chaque tour.
    fn done(&self, _count: Count, _busy: Duration) {}
}

impl Lane for ServerVoices {
    fn players(&self) -> Vec<u32> {
        ServerVoices::players(self)
    }
    fn room(&self, player: u32) -> usize {
        ServerVoices::room(self, player)
    }
    fn receive(&self) -> Option<(u32, Vec<u8>)> {
        ServerVoices::receive(self)
    }
    fn send(&self, player: u32, batch: &[u8]) -> bool {
        ServerVoices::send(self, player, batch)
    }
    fn done(&self, count: Count, busy: Duration) {
        ServerVoices::done(self, count, busy);
    }
}

/// Où sont les joueurs, qui est arrivé ou parti, et la place de chaque connexion se relisent dix fois par seconde.
const LOOK_EVERY: u64 = 5;
/// Un fil en retard de plus que ça repart de maintenant au lieu de rattraper ses tours.
const LATE: Duration = Duration::from_millis(100);
/// Les ordres et les trames d'un tour, au plus : une ressource qui en verse sans fin ne retient pas l'arrêt. Les voix attendent alors : un silence imposé ne passe jamais après elles.
const FACTS: usize = 4096;
const FRAMES: usize = 8192;

/// Où est un joueur, et son instance ; rien : on ne l'entend plus de près.
pub type Place = Option<([f32; 3], u32)>;

/// Donne la place de chaque joueur au relais, sur son fil à lui : le serveur de jeu n'attend rien.
pub type Places = Box<dyn FnMut(&mut dyn FnMut(u32, Place)) + Send>;

/// Ce que les scripts et l'exploitant décident.
#[derive(Clone, Debug, PartialEq)]
pub enum Fact {
    Radio { player: u32, channel: u32, may_talk: bool },
    LeaveRadio { player: u32, channel: u32 },
    TalksOn { player: u32, channel: Option<u32> },
    Call { player: u32, call: Option<u32> },
    Mute { player: u32, muted: bool },
    /// Il est parti : rien de ce qu'il avait ne reste, et ce qu'il disait s'arrête là.
    Left { player: u32 },
    Reaches(Reaches),
}

/// Le relais en marche ; il s'arrête avec cette valeur.
pub struct VoiceRelay {
    facts: Option<Sender<Fact>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<Count>>,
}

impl VoiceRelay {
    /// Les voix passent par la connexion de jeu de chaque joueur.
    pub fn beside_the_game(lane: ServerVoices, places: Places) -> std::io::Result<VoiceRelay> {
        VoiceRelay::start(lane, places, Vec::new())
    }

    /// `decided` : ce qui l'a été avant lui, su avant la première voix.
    pub(crate) fn start(lane: impl Lane, places: Places, decided: Vec<Fact>) -> std::io::Result<VoiceRelay> {
        let (facts, received) = channel();
        decided.into_iter().for_each(|f| drop(facts.send(f)));
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        let thread = std::thread::Builder::new().name("voix".to_owned()).spawn(move || run(&lane, places, &received, &stopping))?;
        Ok(VoiceRelay { facts: Some(facts), stop, thread: Some(thread) })
    }

    pub fn tell(&self, fact: Fact) {
        if let Some(f) = &self.facts {
            let _ = f.send(fact);
        }
    }

    /// Le serveur s'arrête : plus une voix ne part.
    pub fn stop(&self) {
        self.stop.store(true, Relaxed);
    }

    /// Arrête le fil, et rend ce qu'il a fait.
    pub fn finish(mut self) -> Count {
        self.stop.store(true, Relaxed);
        self.thread.take().and_then(|t| t.join().ok()).unwrap_or_default()
    }
}

impl Drop for VoiceRelay {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Fact {
    /// Celui qui doit être là pour qu'il compte ; `None` : personne.
    fn player(&self) -> Option<u32> {
        match self {
            Fact::Radio { player, .. } | Fact::LeaveRadio { player, .. } | Fact::TalksOn { player, .. } | Fact::Call { player, .. } | Fact::Mute { player, .. } => Some(*player),
            Fact::Left { .. } | Fact::Reaches(_) => None,
        }
    }
}

fn learn(relay: &mut Relay, fact: Fact) {
    match fact {
        Fact::Radio { player, channel, may_talk } => {
            relay.radio(player, channel, may_talk);
        }
        Fact::LeaveRadio { player, channel } => relay.leave_radio(player, channel),
        Fact::TalksOn { player, channel } => relay.talks_on(player, channel),
        Fact::Call { player, call } => relay.call(player, call),
        Fact::Mute { player, muted } => relay.mute(player, muted),
        Fact::Left { player } => relay.leave(player),
        Fact::Reaches(r) => relay.reaches = r,
    }
}

/// Ceux qui sont là, où ils sont, et ce que leur connexion peut porter.
fn look(relay: &mut Relay, known: &mut BTreeSet<u32>, lane: &impl Lane, places: &mut Places) {
    let here: BTreeSet<u32> = lane.players().into_iter().collect();
    known.difference(&here).for_each(|p| relay.leave(*p));
    here.difference(known).for_each(|p| relay.enter(*p));
    *known = here;
    known.iter().for_each(|p| relay.most(*p, lane.room(*p).min(VOICES)));
    places(&mut |player, at| relay.place(player, at));
}

fn run(lane: &impl Lane, mut places: Places, facts: &Receiver<Fact>, stop: &AtomicBool) -> Count {
    let (mut relay, mut known) = (Relay::default(), BTreeSet::new());
    let start = Instant::now();
    let (mut next, mut turn, mut busy) = (start, 0u64, Duration::ZERO);
    while !stop.load(Relaxed) {
        next += Duration::from_millis(FRAME_MS);
        let now = Instant::now();
        if now > next + LATE {
            next = now;
        }
        std::thread::sleep(next.saturating_duration_since(now));
        let awake = Instant::now();
        if turn.is_multiple_of(LOOK_EVERY) {
            look(&mut relay, &mut known, lane, &mut places);
        }
        let mut told = 0;
        for fact in facts.try_iter().take(FACTS) {
            told += 1;
            // Un script met un joueur à la radio dès son arrivée : le relais ne l'a peut-être pas encore vu entrer.
            if fact.player().is_some_and(|p| !known.contains(&p)) {
                look(&mut relay, &mut known, lane, &mut places);
            }
            learn(&mut relay, fact);
        }
        let ms = start.elapsed().as_millis() as u64;
        for (player, frame) in std::iter::from_fn(|| lane.receive()).take(if told < FACTS { FRAMES } else { 0 }) {
            relay.spoken(ms, player, &frame);
        }
        turn += 1;
        relay.turn(ms, |player, batch| {
            lane.send(player, batch);
        });
        busy += awake.elapsed();
        lane.done(relay.count(), busy);
    }
    relay.count()
}
