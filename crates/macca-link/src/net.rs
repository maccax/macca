//! Le côté de `macca-net` de la liaison, ouverte par son nom ([`NetLink::open`]). Un [`Watcher`] bat son signe de vie
//! et regarde le jeu, sur un fil à part : `macca-net` ne vit pas sans le jeu. Pas de fil de rendu ici : il dort sur son
//! événement, que le réseau peut aussi lever ([`NetLink::wake`]).

use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::ring::{Writer, Reader, WriteRefusal};
use crate::memory::{self, Event, Process};
use crate::table::PoseTable;
use crate::frames;
use crate::{SharedLink, Settings};

/// Le côté de `macca-net`, tenu par son fil principal.
pub struct NetLink {
    shared_link: Arc<SharedLink>,
    /// Ce côté le signale ; le jeu l'attend.
    game_evt: Event,
    /// Ce côté l'attend ; le jeu (et le réseau) le signalent.
    evt_net: Arc<Event>,
    game: Option<Process>,
    writer: Writer,
    reader: Reader,
    game_life: u64,
    view_game_life: Instant,
    settings: Settings,
}

impl NetLink {
    /// Battement de l'en-tête serveur, indépendant des dates proposées par les joueurs.
    pub fn confirm_world_tick(&self, tick: u32) {
        self.shared_link.confirm_world_tick(tick);
    }

    /// Ouvre la liaison `name` (`--link`), faite par le jeu : seulement un nom tel que le jeu les tire au sort.
    pub fn open(name: &str, settings: Settings) -> Result<NetLink, String> {
        if !memory::valid_name(memory::PREFIX, name) {
            return Err(format!("'{}' is not a link name", name.escape_debug()));
        }
        let shared_link = Arc::new(SharedLink::open(name)?);
        let game_evt = Event::open(&format!("{name}-jeu"))?;
        let evt_net = Arc::new(Event::open(&format!("{name}-net"))?);
        shared_link.place_pid_net(std::process::id());
        shared_link.tick_net();
        let game = Process::open(shared_link.game_pid()).ok();
        let writer = shared_link.to_game().writer();
        // Une trame du jeu n'est jamais qu'un message de la couche (ou la fin).
        let reader = shared_link.to_net().reader(settings.limits.max_frame + 64);
        let game_life = shared_link.game_life();
        let view_game_life = Instant::now();
        Ok(NetLink { shared_link, game_evt, evt_net, game, writer, reader, game_life, view_game_life, settings })
    }

    /// De quoi battre le signe de vie de `macca-net` et regarder le jeu, sur un fil à part.
    pub fn watcher(&self) -> Watcher {
        Watcher {
            shared_link: self.shared_link.clone(),
            game: Process::open(self.shared_link.game_pid()).ok(),
            evt_net: self.evt_net.clone(),
            game_life: self.shared_link.game_life(),
            view: Instant::now(),
            settings: self.settings.clone(),
        }
    }

    /// `macca-net` écrit seul les cases distantes, sur un seul fil, et lit les locales.
    pub fn table(&self) -> PoseTable {
        self.shared_link.table()
    }

    /// Ce qui réveille le fil principal de `macca-net` (à donner au réseau : un message du serveur est arrivé).
    pub fn wake(&self) -> Arc<dyn Fn() + Send + Sync> {
        let evt = self.evt_net.clone();
        Arc::new(move || evt.signal())
    }

    /// Le jeu vit : son processus tourne, il n'a pas dit qu'il partait, et son signe de vie bat.
    pub fn alive_game(&mut self) -> bool {
        if self.shared_link.finished_game() || self.game.as_ref().is_some_and(Process::finished) {
            return false;
        }
        let v = self.shared_link.game_life();
        if v != self.game_life {
            (self.game_life, self.view_game_life) = (v, Instant::now());
        }
        self.view_game_life.elapsed() <= self.settings.life_delay
    }

    /// Écrit une trame au jeu. Sans la place (le jeu lit en retard), attend qu'il lise, tant qu'il vit. Le réveille
    /// s'il dort.
    pub fn write(&mut self, kind: u8, chunks: &[&[u8]]) -> Result<(), String> {
        loop {
            match self.writer.write(kind, chunks) {
                Ok(()) => {
                    if self.writer.asleep_reader() {
                        self.game_evt.signal();
                    }
                    return Ok(());
                }
                Err(WriteRefusal::Full) => {
                    if !self.alive_game() {
                        return Err("the game is gone".to_owned());
                    }
                    self.game_evt.signal();
                    std::thread::sleep(Duration::from_millis(1));
                }
                Err(WriteRefusal::LargeTooMany) => return Err("a frame too large for the link".to_owned()),
                Err(WriteRefusal::Damaged) => return Err("the link ring to the game is damaged".to_owned()),
            }
        }
    }

    /// Ce qui se redira dans un instant : sans la place, il tombe, et rien n'attend. Faux : rien n'est parti.
    pub fn offer(&mut self, kind: u8, chunks: &[&[u8]]) -> bool {
        let sent = self.writer.write(kind, chunks).is_ok();
        if sent && self.writer.asleep_reader() {
            self.game_evt.signal();
        }
        sent
    }

    /// Une étape de la connexion, dite au jeu.
    pub fn tell(&mut self, step: &frames::Step) -> Result<(), String> {
        self.write(frames::STATE, &[&frames::state(step)])
    }

    /// La trame suivante du jeu (son genre, sa charge dans `payload`) ; `Ok(None)` : rien.
    pub fn read(&mut self, payload: &mut Vec<u8>) -> Result<Option<u8>, String> {
        self.reader.read(payload).map_err(|e| e.to_string())
    }

    /// Le jeu a fini d'écrire depuis la dernière lecture. Lire sa fin et
    /// les messages qui la précèdent avant de conclure à une disparition.
    pub fn has_final_frames(&mut self) -> bool {
        self.shared_link.finished_game() && !self.reader.empty()
    }

    /// Dort jusqu'à ce que le jeu écrive (ou que le réseau réveille), que le jeu finisse, ou au plus `delay`.
    pub fn wait(&mut self, delay: Duration) {
        if !self.reader.before_sleep() {
            return;
        }
        let mut handles = vec![self.evt_net.handle()];
        if let Some(j) = &self.game {
            handles.push(j.handle());
        }
        memory::wait(&handles, delay);
        self.reader.wakes();
    }

    /// `macca-net` s'en va : la trame `END` au jeu (si elle trouve sa place à temps), et le drapeau de l'en-tête.
    pub fn finish(&mut self, reason: &str) {
        self.shared_link.finish_net();
        let payload = frames::end(reason);
        let start = Instant::now();
        while let Err(WriteRefusal::Full) = self.writer.write(frames::END, &[&payload]) {
            if start.elapsed() > Duration::from_millis(500) || !self.alive_game() {
                break;
            }
            self.game_evt.signal();
            std::thread::sleep(Duration::from_millis(1));
        }
        self.game_evt.signal();
    }
}

/// Le signe de vie de `macca-net` et le regard sur le jeu, pour un fil à part (le fil principal peut attendre la
/// connexion au serveur plusieurs secondes).
pub struct Watcher {
    shared_link: Arc<SharedLink>,
    game: Option<Process>,
    evt_net: Arc<Event>,
    game_life: u64,
    view: Instant,
    settings: Settings,
}

impl Watcher {
    /// Un battement : le signe de vie de `macca-net`, puis un regard sur le jeu. Faux : le jeu est parti (fini, ou muet
    /// depuis trop longtemps) ; le fil principal est réveillé pour le voir.
    pub fn beat(&mut self) -> bool {
        self.shared_link.tick_net();
        let gone = self.shared_link.finished_game() || self.game.as_ref().is_some_and(Process::finished);
        let v = self.shared_link.game_life();
        if v != self.game_life {
            (self.game_life, self.view) = (v, Instant::now());
        }
        let alive = !gone && self.view.elapsed() <= self.settings.life_delay;
        if !alive {
            self.evt_net.signal();
        }
        alive
    }

    /// La période du battement.
    pub fn pulse(&self) -> Duration {
        self.settings.pulse
    }
}
