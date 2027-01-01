//! Le côté du jeu de la liaison. [`Link::launch`] lance `macca-net.exe` dans un travail de Windows, qui meurt avec le
//! jeu, et le fil de la liaison, qui lit tout ce que `macca-net` écrit et bat les signes de vie. Le fil de rendu ne
//! touche que le [`LinkTransport`] et [`Link::image_end`] : jamais d'attente, au plus un appel au système par image.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed, Release};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize};

use macca_sync::{EntityMessage, NetId, Pose};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use macca_resources::scriptings::Catalog;
use macca_resources::source::{Plain, Files, erase};
use macca_resources::stream::StreamFile;
use macca_resources::frame::{self, Direction};
use macca_resources::transport::{Target, Message, Origin, Transport};

use crate::ring::{Writer, Reader, WriteRefusal};
use crate::memory::{self, Event, Work};
use crate::table::{REMOTE_SLOTS, LOCAL_SLOTS, Slot, TableError, PoseTable};
use crate::frames::{self, Step};
use crate::{SharedLink, Kind, Settings};

/// Ce que la liaison demande pour démarrer.
pub struct Launch {
    /// `macca-net.exe` ; `None` : aucun programme lancé (un essai ouvre l'autre côté par [`Link::name`]).
    pub program: Option<PathBuf>,
    /// Le serveur : `hôte:port`.
    pub address: String,
    /// Sa clé publique ed25519, épinglée : 64 chiffres hexadécimaux.
    pub key: String,
    /// La version du jeu chargé, comparée à celle du serveur dès la connexion ; `None` : rien n'est comparé.
    pub game: Option<String>,
    /// La place que le lanceur tient déjà à l'entrée de ce serveur ([`crate::seat`]) ; `None` : le jeu frappe lui-même.
    pub seat: Option<String>,
    /// Le dossier de la réserve du joueur (en production `%LOCALAPPDATA%\macca\objects`).
    pub reserve: PathBuf,
    pub settings: Settings,
    /// Où laisser au lanceur la suite d'une partie coupée (`MACCA_RETOUR`) ; `None` : hors du lanceur.
    pub return_path: Option<PathBuf>,
}

/// Fait naître la couche du jeu avec le premier catalogue et son transport. Sur le fil de la liaison.
pub type OnReady = Box<dyn FnOnce(Arc<Catalog>, LinkTransport) + Send>;

/// Dit au joueur chaque étape de la connexion. Sur le fil de la liaison : ne doit pas attendre longtemps.
pub type AtEachStep = Box<dyn Fn(&Step) + Send + Sync>;

/// Reçoit la pose du corps d'un joueur dès son arrivée. Sur le fil de la liaison : ne doit pas attendre.
pub type OnBody = Box<dyn Fn(&[u8]) + Send + Sync>;

/// Ce qui passe du fil de la liaison à la couche, dans l'ordre.
enum Arrive {
    /// Un message du serveur, et son poids (pour la borne de la file).
    Message(Message, usize),
    /// Un nouveau catalogue, à prendre avant le message qui suit.
    Catalog(Arc<Catalog>),
}

/// Ce que le fil de la liaison, le transport de la couche et le jeu partagent.
struct GameShared {
    shared_link: SharedLink,
    name: String,
    /// Ce côté l'attend ; `macca-net` le signale.
    game_evt: Event,
    /// Ce côté le signale ; `macca-net` l'attend.
    evt_net: Event,
    /// L'écrivain vers `macca-net`, pour le transport (fil de rendu, sans attendre le verrou) et la fin de la partie.
    writer: Mutex<Writer>,
    /// Des messages écrits depuis le dernier réveil de `macca-net`.
    to_wake: AtomicBool,
    /// Les réveils faits par `image_end` (les appels au système du fil de rendu), pour les mesures.
    wakes: AtomicU64,
    sent_end: AtomicBool,
    /// La dernière étape de la connexion.
    step: Mutex<Option<Step>>,
    /// La liaison ne porte plus rien : `macca-net` est parti (ou mort), ou l'anneau est abîmé.
    cut: AtomicBool,
    /// Les messages qui attendent le tick de la couche, et leurs octets.
    queued: AtomicUsize,
    queued_bytes: AtomicUsize,
    stop: AtomicBool,
    settings: Settings,
    /// Où laisser au lanceur la suite d'une partie coupée, et pour quel serveur ; écrit une fois.
    return_path: Option<(PathBuf, String, String)>,
    return_written: AtomicBool,
    /// La table des poses, un écrivain par case locale, les cases rendues (un bit chacune).
    table: PoseTable,
    local_writing: [AtomicBool; LOCAL_SLOTS],
    to_release: [AtomicU64; REMOTE_SLOTS / 64],
    released: Box<[AtomicU64]>,
    release_pending: AtomicBool,
    on_body: std::sync::OnceLock<OnBody>,
    on_voice: std::sync::OnceLock<OnBody>,
    on_stats: std::sync::OnceLock<fn(frames::NetStats)>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// La liaison du jeu, de son lancement à la fin de la partie.
pub struct Link {
    shared: Arc<GameShared>,
    child: Arc<Mutex<Option<Child>>>,
    /// `macca-net` s'arrête quand ce travail se ferme (avec la liaison, ou avec le jeu s'il tombe).
    _work: Option<Work>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Link {
    /// `on_ready` part au premier contenu, `at_each_step` à chaque étape de la connexion, sur le fil de la liaison.
    pub fn launch(l: Launch, on_ready: OnReady, at_each_step: Option<AtEachStep>) -> Result<Link, String> {
        let name = memory::random_name(memory::PREFIX)?;
        let shared_link = SharedLink::create(&name, std::process::id())?;
        let game_evt = Event::create(&format!("{name}-jeu"))?;
        let evt_net = Event::create(&format!("{name}-net"))?;
        let writer = shared_link.to_net().writer();
        let table = shared_link.table();
        let shared = Arc::new(GameShared {
            shared_link,
            name,
            game_evt,
            evt_net,
            writer: Mutex::new(writer),
            to_wake: AtomicBool::new(false),
            wakes: AtomicU64::new(0),
            sent_end: AtomicBool::new(false),
            step: Mutex::new(None),
            cut: AtomicBool::new(false),
            queued: AtomicUsize::new(0),
            queued_bytes: AtomicUsize::new(0),
            stop: AtomicBool::new(false),
            settings: l.settings.clone(),
            return_path: l.return_path.clone().map(|path| (path, l.address.clone(), l.key.clone())),
            return_written: AtomicBool::new(false),
            table,
            local_writing: std::array::from_fn(|_| AtomicBool::new(false)),
            to_release: Default::default(),
            released: (0..REMOTE_SLOTS).map(|_| AtomicU64::new(0)).collect(),
            release_pending: AtomicBool::new(false),
            on_body: std::sync::OnceLock::new(),
            on_voice: std::sync::OnceLock::new(),
            on_stats: std::sync::OnceLock::new(),
        });
        let (child, work) = match &l.program {
            Some(program) => {
                let (child, work) = launch_net(program, &l, &shared.name)?;
                (Some(child), work)
            }
            None => (None, None),
        };
        let child = Arc::new(Mutex::new(child));
        let (to_layer, received_watch) = channel();
        let (p, e) = (shared.clone(), child.clone());
        let thread = std::thread::Builder::new()
            .name("macca-link".into())
            .spawn(move || hold(p, e, to_layer, received_watch, on_ready, at_each_step))
            .map_err(|e| format!("cannot start the link thread: {e}"));
        let thread = match thread {
            Ok(f) => f,
            Err(e) => {
                if let Some(c) = lock(&child).as_mut() {
                    let _ = c.kill();
                }
                return Err(e);
            }
        };
        Ok(Link { shared, child, _work: work, thread: Mutex::new(Some(thread)) })
    }

    /// Le nom de la liaison (ce que `macca-net` reçoit par `--link`).
    pub fn name(&self) -> &str {
        &self.shared.name
    }

    /// La dernière étape de la connexion ; `None` : `macca-net` n'a encore rien dit.
    pub fn step(&self) -> Option<Step> {
        lock(&self.shared.step).clone()
    }

    /// Le numéro du processus de `macca-net`, s'il a été lancé.
    pub fn pid_net(&self) -> Option<u32> {
        lock(&self.child).as_ref().map(Child::id)
    }

    /// Demande les mesures de la connexion, ou ne les demande plus. `f` les reçoit, sur le fil de la liaison ; la première donnée reste.
    pub fn watch_network(&self, on: bool, f: fn(frames::NetStats)) {
        let p = &self.shared;
        let _ = p.on_stats.set(f);
        if !p.sent_end.load(Acquire) && lock(&p.writer).write(frames::WATCH, &[&[u8::from(on)]]).is_ok() {
            p.evt_net.signal();
        }
    }

    /// Une fois ; avant, les poses du corps reçues sont laissées.
    pub fn receive_bodies(&self, f: OnBody) {
        let _ = self.shared.on_body.set(f);
    }

    /// Ce que dit le programme du son (`macca_voice::wire::FromSound`), une fois ; avant, rien n'est gardé.
    pub fn receive_voice(&self, f: OnBody) {
        let _ = self.shared.on_voice.set(f);
    }

    /// Les poses de la table, de n'importe quel fil.
    pub fn poses(&self) -> GamePoses {
        GamePoses { shared: self.shared.clone() }
    }

    /// **Une fois par image, après le tick de la couche** : dit à `macca-net` les cases rendues, et le réveille s'il
    /// dort et que des messages l'attendent. Au plus un appel au système, souvent aucun ; n'attend jamais.
    pub fn image_end(&self) {
        let p = &self.shared;
        flush_releases(p);
        if p.to_wake.swap(false, Relaxed) && p.shared_link.to_net().asleep_reader() {
            p.wakes.fetch_add(1, Relaxed);
            p.evt_net.signal();
        }
    }

    /// Le joueur quitte le serveur de lui-même (F8 `disconnect`) : la suite `left` pour le lanceur, à la place de
    /// toute autre. Faux si une suite était déjà écrite ou ne peut pas l'être.
    pub fn leave(&self) -> bool {
        self.tell_launcher(crate::return_path::Return::left)
    }

    /// Le jeu n'a pas su lire sa partie de départ : le lanceur le relancera, une fois fermé. Faux comme pour [`Link::leave`].
    pub fn restart(&self) -> bool {
        self.tell_launcher(crate::return_path::Return::start)
    }

    /// Le jeu ne peut pas jouer sur ce serveur : une fois fermé, le lanceur donne `reason`. Faux comme pour [`Link::leave`].
    pub fn give_up(&self, reason: &str) -> bool {
        self.tell_launcher(|address, key| crate::return_path::Return::new(Kind::Other, reason, address, key))
    }

    fn tell_launcher(&self, what: impl FnOnce(&str, &str) -> crate::return_path::Return) -> bool {
        let p = &self.shared;
        let Some((path, address, key)) = &p.return_path else { return false };
        if p.return_written.swap(true, AcqRel) {
            return false;
        }
        let r = what(address, key);
        match crate::return_path::write(path, &r) {
            Ok(()) => {
                tracing::info!("liaison : « {} » laissé au lanceur dans {}", r.kind, path.display());
                true
            }
            Err(e) => {
                tracing::warn!("liaison : « {} » n'a pas pu être écrit dans {} ({e})", r.kind, path.display());
                false
            }
        }
    }

    /// Les réveils de `macca-net` faits par [`Link::image_end`] depuis le lancement.
    pub fn wakes(&self) -> u64 {
        self.shared.wakes.load(Relaxed)
    }

    /// Arrête la liaison : dit au revoir à `macca-net` (si la couche ne l'a pas déjà fait), attend qu'il parte, au
    /// plus `delay`, puis l'arrête. Ce qui ne part pas à temps part avec le travail, à la fermeture du jeu.
    pub fn stop(&self, delay: Duration) {
        send_end(&self.shared, macca_resources::transport::EXITING);
        self.shared.stop.store(true, Release);
        self.shared.game_evt.signal();
        let thread = lock(&self.thread).take();
        if let Some(thread) = thread {
            let _ = thread.join();
        }
        let start = Instant::now();
        loop {
            let mut child = lock(&self.child);
            let Some(c) = child.as_mut() else { return };
            if !matches!(c.try_wait(), Ok(None)) {
                return;
            }
            if start.elapsed() >= delay {
                tracing::warn!("liaison : macca-net n'est pas parti en {} ms : arrêté", delay.as_millis());
                let _ = c.kill();
                let _ = c.wait();
                return;
            }
            drop(child);
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Pour les essais : arrête `macca-net` d'un coup, comme s'il tombait.
    pub fn kill_net(&self) -> bool {
        lock(&self.child).as_mut().is_some_and(|c| c.kill().is_ok())
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        self.stop(Duration::from_millis(1500));
    }
}

/// Lance `macca-net.exe` pour cette liaison, sans fenêtre, dans un travail qui l'arrêtera avec le jeu.
fn launch_net(program: &std::path::Path, l: &Launch, name: &str) -> Result<(Child, Option<Work>), String> {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let game = l.game.iter().flat_map(|g| ["--game", g.as_str()]);
    let seat = l.seat.iter().flat_map(|s| ["--seat", s.as_str()]);
    let child = Command::new(program)
        .args(game)
        .args(seat)
        .arg("--server")
        .arg(&l.address)
        .arg("--key")
        .arg(&l.key)
        .arg("--cache")
        .arg(&l.reserve)
        .arg("--link")
        .arg(name)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        // Ses erreurs avant la liaison (et une panique) vont au journal du jeu, sur ce PC : rien ne part ailleurs.
        .stderr(Stdio::inherit())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("cannot start {}: {e}", program.display()))?;
    let work = match Work::new().and_then(|t| t.add(&child).map(|()| t)) {
        Ok(t) => Some(t),
        Err(e) => {
            // Le signe de vie le remplace : macca-net s'arrête seul quand le jeu ne bat plus.
            tracing::warn!("liaison : macca-net hors d'un travail de Windows ({e})");
            None
        }
    };
    tracing::info!(pid = child.id(), "liaison : macca-net lancé");
    Ok((child, work))
}

#[cfg(test)]
#[test]
fn giving_up_leaves_its_reason_to_the_launcher_once() {
    let file = std::env::temp_dir().join(format!("macca-give-up-{}.json", std::process::id()));
    let launch = Launch {
        program: None, address: "127.0.0.1:30122".into(), key: "00".repeat(32), game: None, seat: None,
        reserve: PathBuf::new(), settings: Settings::default(), return_path: Some(file.clone()),
    };
    let game = Link::launch(launch, Box::new(|_, _| {}), None).unwrap();
    assert!(game.give_up("the scripts are silent"));
    assert!(!game.leave(), "the first word stays");
    let told = std::fs::read_to_string(&file).unwrap();
    assert!(told.contains(r#""next": "error""#) && told.contains(r#""reason": "the scripts are silent""#), "{told}");
    let _ = std::fs::remove_file(&file);
}

#[cfg(test)]
#[test]
fn the_departure_flag_waits_for_the_last_writer() {
    let launch = Launch {
        program: None, address: "127.0.0.1:30121".into(), key: "00".repeat(32), game: None, seat: None,
        reserve: PathBuf::new(), settings: Settings::default(), return_path: None,
    };
    let game = Link::launch(launch, Box::new(|_, _| {}), None).unwrap();
    let mut net = crate::net::NetLink::open(game.name(), Settings::default()).unwrap();
    let mut payload = Vec::new();
    assert_eq!(net.read(&mut payload).unwrap(), None);
    let mut writer = lock(&game.shared.writer);
    let shared = game.shared.clone();
    let closing = std::thread::spawn(move || send_end(&shared, "Exiting"));
    let start = Instant::now();
    while !game.shared.sent_end.load(Acquire) {
        assert!(start.elapsed() < Duration::from_secs(2));
        std::thread::yield_now();
    }
    writer.write(frames::MESSAGE, &[b"last"]).unwrap();
    let premature = game.shared.shared_link.finished_game();
    drop(writer);
    closing.join().unwrap();
    assert!(!premature);
    assert!(!net.alive_game());
    assert!(net.has_final_frames());
    assert_eq!(net.read(&mut payload).unwrap(), Some(frames::MESSAGE));
    assert_eq!(payload, b"last");
    assert!(net.has_final_frames());
    assert_eq!(net.read(&mut payload).unwrap(), Some(frames::END));
    assert_eq!(frames::read_end(&payload).unwrap(), "Exiting");
    assert!(!net.has_final_frames());
}

/// La trame `END` vers `macca-net`, une seule fois (la place peut manquer un instant : macca-net lit).
fn send_end(p: &GameShared, reason: &str) {
    if p.sent_end.swap(true, AcqRel) {
        return;
    }
    let payload = frames::end(reason);
    let start = Instant::now();
    let mut e = lock(&p.writer);
    while let Err(WriteRefusal::Full) = e.write(frames::END, &[&payload]) {
        if p.cut.load(Relaxed) || start.elapsed() > Duration::from_millis(500) {
            break;
        }
        p.evt_net.signal();
        std::thread::sleep(Duration::from_millis(1));
    }
    // Le veilleur peut réveiller le lecteur dès le drapeau. Publier la
    // dernière trame avant lui, tant que nous tenons encore l'écrivain.
    p.shared_link.finish_game();
    drop(e);
    p.evt_net.signal();
}

// ---------------------------------------------------------------------------------------------------------------
// Les poses.

/// De n'importe quel fil, le fil de rendu compris : rien n'y attend ni n'appelle le système.
#[derive(Clone)]
pub struct GamePoses {
    shared: Arc<GameShared>,
}

/// Lâche le verrou d'écriture de la case locale.
struct Guard<'a>(&'a AtomicBool);

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Release);
    }
}

impl GamePoses {
    fn guard(&self, slot: usize) -> Result<(usize, Guard<'_>), TableError> {
        let index = PoseTable::local(slot)?;
        let flag = &self.shared.local_writing[slot];
        if flag.swap(true, Acquire) {
            return Err(TableError::Occupied);
        }
        Ok((index, Guard(flag)))
    }

    /// À chaque image de simulation ; `macca-net` l'envoie à son battement si sa séquence a changé. Rien n'est écrit
    /// si un autre fil écrit déjà la case ([`TableError::Occupied`]).
    pub fn write_local(&self, slot: usize, pose: &Pose) -> Result<(), TableError> {
        let (index, _guard) = self.guard(slot)?;
        self.shared.table.put(index, pose)
    }

    /// Quand je ne conduis plus : un passager ne publie rien.
    pub fn free_local(&self, slot: usize) -> Result<(), TableError> {
        let (index, _guard) = self.guard(slot)?;
        self.shared.table.free(index)
    }

    /// Telle que `macca-net` la lit.
    pub fn read_local(&self, slot: usize) -> Result<Slot, TableError> {
        self.shared.table.read(PoseTable::local(slot)?)
    }

    /// Vérifier le NetId avant d'appliquer une pose : une case se réemploie.
    pub fn read_remote(&self, slot: u16) -> Result<Slot, TableError> {
        self.shared.table.read(PoseTable::remote(slot)?)
    }

    /// Après le `Remove` de son entité ; dit à `macca-net` à la fin de l'image ([`Link::image_end`]).
    pub fn release_slot(&self, slot: u16, netid: NetId) -> Result<(), TableError> {
        PoseTable::remote(slot)?;
        let p = &self.shared;
        let slot = usize::from(slot);
        p.released[slot].store((u64::from(netid.index) << 32) | u64::from(netid.generation), Release);
        p.to_release[slot / 64].fetch_or(1 << (slot % 64), AcqRel);
        p.release_pending.store(true, Release);
        Ok(())
    }

    /// Envoie au serveur le modèle de mon personnage (`+0x60` du registre), à l'arrivée puis à chaque changement.
    /// Sans attendre : le lien occupé ou plein, rien ne part et l'appelant réessaie à l'image suivante.
    pub fn send_ped_model(&self, model: u64) -> Result<(), String> {
        self.send_entity(&EntityMessage::PedModel { model })
    }

    /// Un message d'entité au serveur (`PedModel`, `Drive`), par la voie fiable.
    pub fn send_entity(&self, m: &EntityMessage) -> Result<(), String> {
        let p = &self.shared;
        if p.cut.load(Relaxed) || p.sent_end.load(Relaxed) {
            return Err("the connection to the server is closed".to_owned());
        }
        let message = Message::Entity { payload: m.to_bytes().into() };
        let mut frame = Vec::new();
        frame::encode(&message, &p.settings.limits, &mut frame).map_err(|e| format!("message too large: {e}"))?;
        let Ok(mut e) = p.writer.try_lock() else {
            return Err("the link to the network program is busy".to_owned());
        };
        if p.sent_end.load(Acquire) {
            return Err("the connection to the server is closed".to_owned());
        }
        e.write(frames::MESSAGE, &[&frame]).map_err(|_| "the queue to the network program is full".to_owned())?;
        p.to_wake.store(true, Relaxed);
        Ok(())
    }

    /// Un ordre au programme du son (`macca_voice::wire::ToSound`). Sans attendre : le lien occupé ou plein, il est perdu, et le suivant le remplace. Faux : rien n'est parti.
    pub fn send_voice(&self, order: &[u8]) -> bool {
        let p = &self.shared;
        if p.cut.load(Relaxed) || p.sent_end.load(Relaxed) {
            return false;
        }
        let Ok(mut e) = p.writer.try_lock() else { return false };
        let sent = !p.sent_end.load(Acquire) && e.write(frames::VOICE, &[order]).is_ok();
        if sent {
            p.to_wake.store(true, Relaxed);
        }
        sent
    }

    /// [`GamePoses::send_entity`], et `macca-net` réveillé tout de suite s'il dort, sans attendre la fin de l'image.
    pub fn send_now(&self, m: &EntityMessage) -> Result<(), String> {
        self.send_entity(m)?;
        if self.shared.shared_link.to_net().asleep_reader() {
            self.shared.evt_net.signal();
        }
        Ok(())
    }
}

/// Une trame RELEASE par case rendue, sans attendre : anneau occupé ou plein, le reste part à l'image suivante.
fn flush_releases(p: &GameShared) {
    if !p.release_pending.swap(false, AcqRel) {
        return;
    }
    let Ok(mut e) = p.writer.try_lock() else {
        p.release_pending.store(true, Release);
        return;
    };
    if p.sent_end.load(Acquire) {
        return;
    }
    for (w, word) in p.to_release.iter().enumerate() {
        let mut bits = word.swap(0, AcqRel);
        while bits != 0 {
            let slot = w * 64 + bits.trailing_zeros() as usize;
            let released_id = p.released[slot].load(Acquire);
            let netid = NetId { index: (released_id >> 32) as u32, generation: released_id as u32 };
            if e.write(frames::RELEASE, &[&frames::release(slot as u16, netid)]).is_err() {
                word.fetch_or(bits, AcqRel);
                p.release_pending.store(true, Release);
                return;
            }
            p.to_wake.store(true, Relaxed);
            bits &= bits - 1;
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Le transport de la couche.

/// Le transport de la couche du jeu, sur la liaison : à donner à la couche (`client::Setup::transport`). Ni
/// `send`, ni `receive`, ni `catalog` n'attendent ou n'appellent le système.
pub struct LinkTransport {
    shared: Arc<GameShared>,
    received_watch: Receiver<Arrive>,
    /// Ce qui a été pris dans la file et attend son tour (un catalogue, quand on demandait un message, ou l'inverse).
    head: Option<Arrive>,
    /// Le tampon où chaque message envoyé se code (gardé d'un message à l'autre : rien n'est alloué en régime).
    buffer: Vec<u8>,
}

impl LinkTransport {
    fn take(&mut self) -> Option<Arrive> {
        self.head.take().or_else(|| self.received_watch.try_recv().ok())
    }
}

impl Transport for LinkTransport {
    fn world_tick(&self) -> Option<u32> {
        self.shared.shared_link.world_tick()
    }

    fn send(&mut self, target: Target, message: Message) -> Result<(), String> {
        if target != Target::Server {
            return Err(format!("a client can only send to the server, got {target:?}"));
        }
        if !frame::allowed(&message, Direction::ToServer) {
            return Err(format!("this message cannot be sent to the server: {message:?}"));
        }
        let p = &self.shared;
        if p.cut.load(Relaxed) || p.sent_end.load(Relaxed) {
            return Err("the connection to the server is closed".to_owned());
        }
        self.buffer.clear();
        frame::encode(&message, &p.settings.limits, &mut self.buffer).map_err(|e| format!("message too large: {e}"))?;
        let Ok(mut e) = p.writer.try_lock() else {
            return Err("the link to the network program is busy: message dropped".to_owned());
        };
        if p.sent_end.load(Acquire) {
            return Err("the connection to the server is closed".to_owned());
        }
        match e.write(frames::MESSAGE, &[&self.buffer]) {
            Ok(()) => {
                p.to_wake.store(true, Relaxed);
                Ok(())
            }
            Err(WriteRefusal::Full) => Err("the queue to the network program is full: message dropped".to_owned()),
            Err(WriteRefusal::LargeTooMany) => Err("message too large for the link".to_owned()),
            Err(WriteRefusal::Damaged) => {
                p.cut.store(true, Relaxed);
                Err("the link to the network program is damaged".to_owned())
            }
        }
    }

    fn receive(&mut self) -> Option<(Origin, Message)> {
        match self.take()? {
            Arrive::Message(m, weight) => {
                self.shared.queued.fetch_sub(1, Relaxed);
                self.shared.queued_bytes.fetch_sub(weight, Relaxed);
                Some((Origin::Server, m))
            }
            // Un catalogue passe avant le message qui le suit : `catalog` le prendra au prochain tour.
            other => {
                self.head = Some(other);
                None
            }
        }
    }

    fn catalog(&mut self) -> Option<Arc<Catalog>> {
        match self.take()? {
            Arrive::Catalog(c) => Some(c),
            other => {
                self.head = Some(other);
                None
            }
        }
    }
}

impl Drop for LinkTransport {
    /// La couche s'arrête : le joueur quitte le serveur.
    fn drop(&mut self) {
        send_end(&self.shared, macca_resources::transport::EXITING);
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Les fichiers reçus.

/// Un fichier reçu, en clair dans la mémoire du jeu : effacé quand plus rien ne le tient.
struct File(Vec<u8>);

impl Drop for File {
    fn drop(&mut self) {
        erase(&mut self.0);
    }
}

/// Les fichiers d'un contenu, vus par la couche (`Catalog::from_memory`) : ceux du serveur, en mémoire seulement.
/// Chaque lecture rend une copie, effacée quand la couche la lâche (le code d'un script, sitôt compilé).
#[derive(Default)]
pub struct ReceivedFiles {
    /// Par ressource : ses chemins, tels que le serveur les a envoyés.
    resources: BTreeMap<String, Vec<String>>,
    /// (ressource, chemin en minuscules) → le contenu.
    index: HashMap<(String, String), Arc<File>>,
    /// Ceux que le jeu lira lui-même, par ressource : ils viennent avec l'accueil du serveur, après ce catalogue.
    stream: Mutex<HashMap<String, Vec<StreamFile>>>,
}

impl ReceivedFiles {
    /// Redit, un fichier prend la place du premier.
    fn streamed(&self, resource: String, file: StreamFile) {
        let mut all = lock(&self.stream);
        let files = all.entry(resource).or_default();
        match files.iter_mut().find(|f| f.path == file.path) {
            Some(known) => *known = file,
            None => files.push(file),
        }
    }

    fn add(&mut self, resource: &str, path: &str, file: Arc<File>) {
        if self.index.insert((resource.to_owned(), path.to_lowercase()), file).is_none() {
            self.resources.entry(resource.to_owned()).or_default().push(path.to_owned());
        }
    }

    /// Les octets en clair de ce contenu.
    pub fn bytes(&self) -> u64 {
        self.index.values().map(|f| f.0.len() as u64).sum()
    }
}

impl Files for ReceivedFiles {
    fn resources(&self) -> Vec<String> {
        self.resources.keys().cloned().collect()
    }

    fn paths(&self, resource: &str) -> Vec<String> {
        self.resources.get(resource).cloned().unwrap_or_default()
    }

    fn read(&self, resource: &str, path: &str) -> Result<Option<Plain>, String> {
        let key = (resource.to_owned(), path.to_lowercase());
        Ok(self.index.get(&key).map(|f| Plain::new(f.0.clone())))
    }

    fn stream(&self, resource: &str) -> Vec<StreamFile> {
        lock(&self.stream).get(resource).cloned().unwrap_or_default()
    }
}

/// Le fichier en cours de réception.
struct InProgress {
    key: (String, String),
    path: String,
    size: u64,
    bytes: Vec<u8>,
}

/// Les fichiers reçus de `macca-net`, d'un contenu à l'autre : ceux qu'un nouveau contenu ne cite plus sont lâchés.
#[derive(Default)]
struct ReceivedItems {
    complete: HashMap<(String, String), (String, Arc<File>)>,
    in_progress: Option<InProgress>,
    /// Les octets des fichiers complets.
    bytes: u64,
    /// Le dernier catalogue donné : ce que le jeu lira lui-même s'y ajoute.
    current: Option<Arc<ReceivedFiles>>,
}

impl ReceivedItems {
    fn chunk(&mut self, m: frames::Chunk<'_>, r: &Settings) -> Result<(), String> {
        if m.size > r.max_file {
            return Err(format!("{}/{}: {} bytes, maximum {}", m.resource, m.path, m.size, r.max_file));
        }
        let key = (m.resource.clone(), m.path.to_lowercase());
        if m.place == 0 {
            if let Some(e) = &self.in_progress {
                return Err(format!("{}/{} was interrupted by another file", e.key.0, e.path));
            }
            if self.bytes.saturating_add(m.size) > r.max_files {
                return Err(format!("the server files exceed {} MiB in memory", r.max_files >> 20));
            }
            let bytes = Vec::with_capacity(m.size as usize);
            self.in_progress = Some(InProgress { key: key.clone(), path: m.path.clone(), size: m.size, bytes });
        }
        let Some(e) = self.in_progress.as_mut() else {
            return Err(format!("a piece of {}/{} arrived without its beginning", m.resource, m.path));
        };
        if e.key != key || e.size != m.size || e.bytes.len() as u64 != m.place {
            return Err(format!("a piece of {}/{} arrived out of order", m.resource, m.path));
        }
        if e.bytes.len() as u64 + m.bytes.len() as u64 > e.size {
            return Err(format!("a piece of {}/{} goes beyond its size", m.resource, m.path));
        }
        e.bytes.extend_from_slice(m.bytes);
        if e.bytes.len() as u64 == e.size {
            let Some(InProgress { key, path, size, bytes }) = self.in_progress.take() else { return Ok(()) };
            if let Some((_, old)) = self.complete.insert(key, (path, Arc::new(File(bytes)))) {
                self.bytes -= old.0.len() as u64;
            }
            self.bytes += size;
        }
        Ok(())
    }

    /// Les fichiers de ce catalogue, qui doivent tous être là. Ceux qu'il ne cite plus sont lâchés.
    fn instant(&mut self, list: &[(String, String)]) -> Result<ReceivedFiles, String> {
        if let Some(e) = &self.in_progress {
            return Err(format!("{}/{} was not finished before its catalogue", e.key.0, e.path));
        }
        let mut f = ReceivedFiles::default();
        let mut cites = HashSet::new();
        for (r, c) in list {
            let key = (r.clone(), c.to_lowercase());
            let Some((path, file)) = self.complete.get(&key) else {
                return Err(format!("{r}/{c} is in the catalogue but was not received"));
            };
            f.add(r, path, file.clone());
            cites.insert(key);
        }
        let bytes = &mut self.bytes;
        self.complete.retain(|key, (_, file)| {
            let guard = cites.contains(key);
            if !guard {
                *bytes -= file.0.len() as u64;
            }
            guard
        });
        Ok(f)
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Le fil de la liaison.

/// Ce que le fil de la liaison tient entre deux trames.
struct ScriptThread {
    p: Arc<GameShared>,
    child: Arc<Mutex<Option<Child>>>,
    to_layer: Sender<Arrive>,
    received_watch: Option<Receiver<Arrive>>,
    on_ready: Option<OnReady>,
    at_each_step: Option<AtEachStep>,
    files: ReceivedItems,
    catalog: Vec<(String, String)>,
    /// `macca-net` a dit qu'il s'en va (`END`) : son départ n'est pas une mort.
    received_end: bool,
    /// Une expulsion est déjà passée à la couche.
    view_kick: bool,
    /// Plus rien ne viendra : le fil s'arrête.
    finished: bool,
}

impl ScriptThread {
    fn tell(&self, e: Step) {
        // La suite est laissée au lanceur d'abord : le jeu, qui va se fermer, la sait écrite. Un refus aussi : le lanceur l'explique ou redemande (`launch.md`).
        if let Step::Cut { kind, reason } | Step::Refusal { kind, reason } = &e {
            self.leave_at_launcher(*kind, reason);
        }
        // « Reconnexion » et « Reprise » ne sont que dites : l'étape gardée reste celle de la connexion (prête).
        if !matches!(e, Step::Reconnect | Step::Resume) {
            *lock(&self.p.step) = Some(e.clone());
        }
        if let Some(f) = &self.at_each_step {
            f(&e);
        }
    }

    /// Le retour pour le lanceur (`return_path.rs`), une seule fois ; un échec se dit au journal.
    fn leave_at_launcher(&self, kind: Kind, reason: &str) {
        let Some((path, address, key)) = &self.p.return_path else { return };
        if self.p.return_written.swap(true, AcqRel) {
            return;
        }
        let r = crate::return_path::Return::new(kind, reason, address, key);
        match crate::return_path::write(path, &r) {
            Ok(()) => tracing::info!("liaison : suite laissée au lanceur ({}) dans {}", r.sequence.name(), path.display()),
            Err(e) => tracing::warn!("liaison : la suite pour le lanceur n'a pas pu être écrite dans {} ({e})", path.display()),
        }
    }

    fn push(&mut self, a: Arrive) {
        if let Arrive::Message(m, weight) = &a {
            self.view_kick |= matches!(m, Message::Kick { .. });
            self.p.queued.fetch_add(1, Relaxed);
            self.p.queued_bytes.fetch_add(*weight, Relaxed);
        }
        let _ = self.to_layer.send(a);
    }

    /// La couche est-elle née (le premier contenu lui a été donné) ?
    fn born(&self) -> bool {
        self.on_ready.is_none()
    }

    /// La liaison ne porte plus rien (`macca-net` est mort, muet, ou a écrit n'importe quoi) : il est arrêté s'il
    /// tourne encore, la couche l'apprend comme une connexion perdue, et le jeu le dit au joueur.
    fn cut(&mut self, kind: Kind, reason: String) {
        self.finished = true;
        if let Some(c) = lock(&self.child).as_mut() {
            let _ = c.kill();
        }
        self.announce_outage(kind, reason);
    }

    /// La couche apprend que la connexion est perdue (une seule fois), et le jeu le dit au joueur.
    fn announce_outage(&mut self, kind: Kind, reason: String) {
        if self.p.cut.swap(true, AcqRel) {
            return;
        }
        tracing::warn!("liaison : {reason}");
        if self.born() {
            if !self.view_kick {
                self.push(Arrive::Message(Message::Kick { reason: format!("connection lost: {reason}") }, 0));
            }
            self.tell(Step::Cut { kind, reason });
        } else {
            self.tell(Step::Refusal { kind, reason });
        }
    }

    fn handle(&mut self, kind: u8, payload: &[u8]) -> Result<(), String> {
        match kind {
            frames::MESSAGE => {
                let m = frame::decode(payload, &self.p.settings.limits, Direction::ToClient)
                    .map_err(|e| format!("unreadable message from the network program: {e}"))?;
                self.push(Arrive::Message(m, payload.len()));
            }
            frames::BODY => {
                if let Some(f) = self.p.on_body.get() {
                    f(payload);
                }
            }
            frames::VOICE => {
                if let Some(f) = self.p.on_voice.get() {
                    f(payload);
                }
            }
            frames::STATS => {
                let s = frames::read_stats(payload)?;
                if let Some(f) = self.p.on_stats.get() {
                    f(s);
                }
            }
            frames::STATE => {
                let e = frames::read_state(payload)?;
                if matches!(e, Step::Cut { .. } | Step::Refusal { .. }) {
                    self.p.cut.store(true, Release);
                }
                self.tell(e);
            }
            frames::FILE => {
                let m = frames::read_file(payload)?;
                self.files.chunk(m, &self.p.settings)?;
            }
            frames::STREAM => {
                let (resource, file) = frames::read_stream(payload)?;
                self.files.current.as_ref().ok_or("a streamed file arrived before its catalogue")?.streamed(resource, file);
            }
            frames::CATALOG => {
                let (number, last, mut files) = frames::read_catalog(payload)?;
                self.catalog.append(&mut files);
                if last {
                    let list = std::mem::take(&mut self.catalog);
                    self.catalog_new(number, &list)?;
                }
            }
            frames::END => {
                let reason = frames::read_end(payload)?;
                self.received_end = true;
                self.finished = true;
                let already = matches!(*lock(&self.p.step), Some(Step::Cut { .. } | Step::Refusal { .. }));
                if !already {
                    // Macca-net s'en va sans avoir dit pourquoi : la couche l'apprend tout de même.
                    self.announce_outage(Kind::Other, reason);
                } else if self.born() && !self.view_kick {
                    let reason = format!("connection closed: {reason}");
                    self.push(Arrive::Message(Message::Kick { reason }, 0));
                }
                self.p.cut.store(true, Release);
            }
            other => return Err(format!("unknown link frame kind {other}")),
        }
        Ok(())
    }

    fn catalog_new(&mut self, number: u64, list: &[(String, String)]) -> Result<(), String> {
        let start = Instant::now();
        let files = Arc::new(self.files.instant(list)?);
        let bytes = files.bytes();
        self.files.current = Some(files.clone());
        let catalog = Catalog::from_memory(files);
        for (name, e) in &catalog.errors {
            tracing::warn!("liaison : {name} : {e}");
        }
        tracing::info!(
            "liaison : contenu {number} reçu, {} ressource(s), {} fichier(s), {} octets ; catalogue fait en {:.1} ms",
            catalog.manifests.len(),
            list.len(),
            bytes,
            start.elapsed().as_secs_f64() * 1000.0
        );
        let catalog = Arc::new(catalog);
        match self.on_ready.take() {
            Some(on_ready) => {
                let Some(received_watch) = self.received_watch.take() else {
                    return Err("internal error: no queue for the runtime".into());
                };
                let transport =
                    LinkTransport { shared: self.p.clone(), received_watch, head: None, buffer: Vec::with_capacity(1024) };
                on_ready(catalog, transport);
            }
            None => self.push(Arrive::Catalog(catalog)),
        }
        Ok(())
    }
}

/// Le fil de la liaison : lit ce que `macca-net` écrit, bat le signe de vie, regarde celui de `macca-net`.
fn hold(
    p: Arc<GameShared>,
    child: Arc<Mutex<Option<Child>>>,
    to_layer: Sender<Arrive>,
    received_watch: Receiver<Arrive>,
    on_ready: OnReady,
    at_each_step: Option<AtEachStep>,
) {
    let mut reader: Reader = p.shared_link.to_game().reader(crate::CAPACITY_TO_GAME);
    let child_handle = lock(&child).as_ref().map(|c| c.as_raw_handle());
    let mut f = ScriptThread {
        p: p.clone(),
        child: child.clone(),
        to_layer,
        received_watch: Some(received_watch),
        on_ready: Some(on_ready),
        at_each_step,
        files: ReceivedItems::default(),
        catalog: Vec::new(),
        received_end: false,
        view_kick: false,
        finished: false,
    };
    let mut buffer = Vec::new();
    let (mut net_life, mut view_net_life) = (p.shared_link.net_life(), Instant::now());
    let mut pulse_next = Instant::now();
    let mut gone_child = false;
    while !p.stop.load(Acquire) && !f.finished {
        let now = Instant::now();
        if now >= pulse_next {
            pulse_next = now + p.settings.pulse;
            p.shared_link.tick_game();
            let v = p.shared_link.net_life();
            if v != net_life {
                (net_life, view_net_life) = (v, now);
            }
            if !gone_child {
                gone_child = lock(&child).as_mut().is_some_and(|c| !matches!(c.try_wait(), Ok(None)));
            }
            let delay = if net_life == 0 { p.settings.startup_delay } else { p.settings.life_delay };
            let mute = view_net_life.elapsed() > delay;
            if gone_child || mute {
                // Parti après l'avoir dit (`END`, le drapeau de l'en-tête, une coupure déjà dite) ou sur l'au revoir
                // du jeu, sans rien laisser au lanceur : le reste se lit, puis le fil s'arrête. Sinon, c'est une mort.
                let announce = f.received_end || p.shared_link.finished_net() || p.cut.load(Acquire) || p.sent_end.load(Acquire);
                if !announce {
                    let reason = if gone_child {
                        "the network program (macca-net) stopped".to_owned()
                    } else {
                        format!("the network program (macca-net) gave no sign of life for {:.1} s", delay.as_secs_f64())
                    };
                    f.cut(Kind::Link, reason);
                } else if reader.empty() {
                    f.finished = true;
                }
            }
        }
        let mut read = 0usize;
        let mut full = false;
        while !f.finished {
            let r = &p.settings;
            if p.queued.load(Relaxed) >= r.messages_queue || p.queued_bytes.load(Relaxed) >= r.bytes_queue {
                full = true;
                break;
            }
            match reader.read(&mut buffer) {
                Ok(None) => break,
                Ok(Some(kind)) => {
                    read += 1;
                    if let Err(e) = f.handle(kind, &buffer) {
                        f.cut(Kind::Link, e);
                        break;
                    }
                }
                Err(damaged) => {
                    f.cut(Kind::Link, damaged.to_string());
                    break;
                }
            }
            if read >= 256 {
                break;
            }
        }
        if f.finished {
            break;
        }
        if full {
            std::thread::sleep(Duration::from_millis(1));
        } else if read == 0 && reader.before_sleep() {
            let mut handles = vec![p.game_evt.handle()];
            if let Some(h) = child_handle
                && !gone_child
            {
                handles.push(h);
            }
            let rest = pulse_next.saturating_duration_since(Instant::now());
            // Macca-net vient de finir : le regard du signe de vie le constate tout de suite.
            if memory::wait(&handles, rest.max(Duration::from_millis(1))) == Some(1) {
                pulse_next = Instant::now();
            }
            reader.wakes();
        }
    }
    // Le code reçu part avec `f` : chaque fichier s'efface quand plus rien ne le tient.
    drop(f);
}
