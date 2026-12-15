//! Le fil de la synchronisation, sur la grille commune du serveur, et la poignée que garde le fil des scripts. Aucun
//! des deux n'attend l'autre : des files dans les deux sens et un état publié remplacé d'un coup. Sans voie rapide, la
//! synchronisation dort : ni fil ni message, mais les fonctions des scripts répondent.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use macca_sync::{Clip, KIND_PED, KIND_VEHICLE, EntityMessage, NetId, FastLane, Hands, Held, Pieces, Pose, VehicleLook, VehicleWear, WeaponBuild};

use crate::world::{Command, Loose, TickTime, World, Snapshot};
use crate::ids::Allocator;

/// Les véhicules créés au nom d'un joueur, au plus (un jeu qui en demanderait sans fin) : le plus ancien part.
const MAX_OWN_VEHICLES: usize = 4;
/// Les entités de sa population qu'un joueur partage, au plus (les cases locales de la liaison) : au-delà, refusées.
const MAX_SPAWNED: usize = 96;
use crate::settings::Settings;

/// L'heure commune de la couche des scripts (`Server::shared_clock`).
pub type ClockSource = Arc<dyn Fn() -> TickTime + Send + Sync>;

/// Pas encore connu du serveur : le jeu prend son modèle par défaut.
pub const UNKNOWN_MODEL: u64 = 0;

/// Ce que les scripts savent d'une entité.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    pub kind: u8,
    pub model: u64,
    /// Le joueur qui la simule ; 0 : le serveur.
    pub owner: u32,
    pub instance: u32,
    /// (position en m, cap en degrés de 0 à 360) de la dernière pose acceptée ; `None` avant la première.
    pub pose: Option<([f32; 3], f32)>,
}

struct LocalRecord {
    netid: NetId,
    kind: u8,
    model: u64,
    owner: u32,
    instance: u32,
}

#[derive(Default)]
struct Local {
    ids: Allocator,
    /// Le personnage de chaque joueur.
    peds: HashMap<u32, NetId>,
    /// Les véhicules créés au nom de chaque joueur, du plus ancien au plus récent (au plus MAX_OWN_VEHICLES).
    vehicles: HashMap<u32, Vec<NetId>>,
    /// Les entités de sa population que chaque joueur partage (au plus MAX_SPAWNED).
    spawned: HashMap<u32, Vec<NetId>>,
    /// Les entités vivantes, par index.
    records: HashMap<u32, LocalRecord>,
}

/// Quand la synchronisation est en marche.
struct Link {
    commands: Sender<Command>,
    leaving: Receiver<(u32, EntityMessage)>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

/// La synchronisation, vue du fil des scripts.
pub struct Handle {
    local: RefCell<Local>,
    link: Option<Link>,
    snapshot: Arc<Mutex<Arc<Snapshot>>>,
}

impl Handle {
    /// Sans voie rapide, ni fil, ni message.
    pub fn asleep() -> Handle {
        Handle { local: RefCell::default(), link: None, snapshot: Arc::default() }
    }

    pub fn launch(r: Settings, lane: Arc<dyn FastLane>, time: ClockSource) -> Result<Handle, String> {
        r.check()?;
        let (commands, got) = channel();
        let (outbox, leaving) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let snapshot: Arc<Mutex<Arc<Snapshot>>> = Arc::default();
        let world = World::new(r);
        let (a, p) = (stop.clone(), snapshot.clone());
        let worker = std::thread::Builder::new()
            .name("macca-sync".into())
            .spawn(move || run(world, lane, time, got, outbox, p, a))
            .map_err(|e| format!("le fil de la synchronisation ne démarre pas : {e}"))?;
        Ok(Handle {
            local: RefCell::default(),
            link: Some(Link { commands, leaving, stop, worker: Some(worker) }),
            snapshot,
        })
    }

    pub fn awake(&self) -> bool {
        self.link.is_some()
    }

    fn command(&self, c: Command) {
        if let Some(link) = &self.link {
            // Fil arrêté : plus personne à prévenir.
            let _ = link.commands.send(c);
        }
    }

    /// Rend l'accueil à n'envoyer qu'à lui ; `None` quand la synchronisation dort ou pour un joueur déjà là.
    pub fn arrival(&self, player: u32, instance: u32) -> Option<EntityMessage> {
        let netid = {
            let mut l = self.local.borrow_mut();
            if l.peds.contains_key(&player) {
                return None;
            }
            let Some(netid) = l.ids.allocate() else {
                tracing::error!("synchro : plus aucun numéro d'entité libre, le joueur {player} n'a pas de personnage");
                return None;
            };
            l.peds.insert(player, netid);
            let record = LocalRecord { netid, kind: KIND_PED, model: UNKNOWN_MODEL, owner: player, instance };
            l.records.insert(netid.index, record);
            netid
        };
        self.link.as_ref()?;
        self.command(Command::Arrival { player, instance, ped: netid, model: UNKNOWN_MODEL });
        Some(EntityMessage::Welcome { netid, epoch: 1 })
    }

    /// Son personnage part aussi, et les véhicules créés à son nom (détruits, même conduits par un autre) ; leurs
    /// numéros ne visent plus rien, même réemployés.
    pub fn departure(&self, player: u32) {
        let created = {
            let mut l = self.local.borrow_mut();
            let Some(netid) = l.peds.remove(&player) else { return };
            l.ids.free(netid);
            l.records.remove(&netid.index);
            let mut created = l.vehicles.remove(&player).unwrap_or_default();
            created.extend(l.spawned.remove(&player).unwrap_or_default());
            for v in &created {
                l.ids.free(*v);
                l.records.remove(&v.index);
            }
            created
        };
        for netid in created {
            self.command(Command::Destroy { netid });
        }
        self.command(Command::Departure { player });
    }

    /// Avec les entités qu'il simule.
    pub fn set_instance(&self, player: u32, instance: u32) {
        {
            let mut l = self.local.borrow_mut();
            if !l.peds.contains_key(&player) {
                return;
            }
            for f in l.records.values_mut().filter(|f| f.owner == player) {
                f.instance = instance;
            }
        }
        self.command(Command::Instance { player, instance });
    }

    /// Sa place, dite par son jeu (`EntityMessage::Drive`) : un véhicule que le serveur ne connaît pas (`vehicle` à
    /// `NONE`, `seat` −1) est créé à son nom, le plus ancien retiré au-delà de MAX_OWN_VEHICLES ; un véhicule connu doit
    /// vivre. Le monde change les propriétaires et prévient les autres.
    pub fn drive(&self, player: u32, vehicle: NetId, model: u64, seat: i8, pose: Pose) {
        let (vehicle, pose, retired) = {
            let mut l = self.local.borrow_mut();
            let Some(&ped) = l.peds.get(&player) else { return };
            let instance = l.records.get(&ped.index).map_or(0, |f| f.instance);
            if vehicle.is_none() && seat == -1 {
                if model == 0 || !matches!(pose, Pose::Vehicle(_)) {
                    return;
                }
                let Some(netid) = l.ids.allocate() else {
                    tracing::error!("synchro : plus aucun numéro d'entité libre pour le véhicule du joueur {player}");
                    return;
                };
                l.records.insert(netid.index, LocalRecord { netid, kind: KIND_VEHICLE, model, owner: player, instance });
                let mine = l.vehicles.entry(player).or_default();
                mine.push(netid);
                let retired = (mine.len() > MAX_OWN_VEHICLES).then(|| mine.remove(0));
                if let Some(old) = retired {
                    l.ids.free(old);
                    l.records.remove(&old.index);
                }
                (netid, Some(pose), retired)
            } else {
                let known = vehicle.is_none() || l.records.get(&vehicle.index).is_some_and(|f| f.netid == vehicle && f.kind == KIND_VEHICLE);
                if !known {
                    return;
                }
                (vehicle, None, None)
            }
        };
        if let Some(old) = retired {
            self.command(Command::Destroy { netid: old });
        }
        self.command(Command::Drive { player, vehicle, model, seat, pose });
    }

    /// Retire un véhicule créé à son nom (le robot d'essai, sa voiture d'avant).
    pub fn retire_vehicle(&self, player: u32, netid: NetId) {
        {
            let mut l = self.local.borrow_mut();
            let Some(mine) = l.vehicles.get_mut(&player) else { return };
            let Some(i) = mine.iter().position(|&n| n == netid) else { return };
            mine.remove(i);
            l.ids.free(netid);
            l.records.remove(&netid.index);
        }
        self.command(Command::Destroy { netid });
    }

    /// Sa tenue et son arme en main, dites par son jeu (`EntityMessage::Look`).
    pub fn look(&self, player: u32, outfit: u32, weapon: u32) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Look { player, outfit, weapon });
        }
    }

    /// Une explosion à lui (`EntityMessage::Blast`) ; une place qui n'est pas finie, écartée.
    pub fn blast(&self, player: u32, kind: u8, power: u16, at: [f32; 3]) {
        if at.iter().all(|v| v.is_finite()) && self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Blast { player, kind, power, at });
        }
    }

    /// Une vitre qu'il frappe (`EntityMessage::Glass`) ; une place ou un choc qui ne sont pas finis, écartés.
    pub fn glass(&self, player: u32, at: [f32; 3], push: [f32; 3], profile: u8) {
        if at.iter().chain(&push).all(|v| v.is_finite()) && self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Glass { player, at, push, profile });
        }
    }

    /// Ce qu'il a lancé, en vol (`EntityMessage::Flight`).
    pub fn flight(&self, player: u32, model: u64, time_ms: u32, at: [f32; 3], turn: [i16; 3]) {
        if at.iter().all(|v| v.is_finite()) && self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Flight { player, model, time_ms, at, turn });
        }
    }

    /// Une arme tombée de lui ou d'un passant qu'il simule (`EntityMessage::Dropped`).
    pub fn dropped(&self, player: u32, key: u64, build: WeaponBuild, time_ms: u32, at: [f32; 3]) {
        if build.weapon != 0 && at.iter().all(|v| v.is_finite()) && self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Dropped { player, key, build, time_ms, at });
        }
    }

    /// Un objet du décor qu'il déplace (`EntityMessage::Loose`) ; une place qui n'est pas finie, écartée.
    pub fn loose(&self, player: u32, key: u64, object: Loose) {
        if object.from.iter().chain(&object.at).all(|v| v.is_finite()) && self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Loose { player, key, object });
        }
    }

    /// Le véhicule sur lequel il est debout (`EntityMessage::Aboard`).
    pub fn aboard(&self, player: u32, vehicle: NetId) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Aboard { player, vehicle });
        }
    }

    /// Une réplique de son personnage (`EntityMessage::Speech`).
    pub fn speech(&self, player: u32, voice: u32, line: u32, take: u32) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Speech { player, voice, line, take });
        }
    }

    /// Une porte qu'il pousse (`EntityMessage::Door`), redite à ceux qui le voient.
    pub fn door(&self, player: u32, door: u64, time_ms: u32, ratio: i8) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Door { player, door, time_ms, ratio });
        }
    }

    /// Ses doigts (`EntityMessage::Hands`), redits à ceux qui sont tout près.
    pub fn hands(&self, player: u32, hands: Hands) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Hands { player, hands });
        }
    }

    /// Une de ses armes telle qu'elle est montée, dite par son jeu (`EntityMessage::Weapon`).
    pub fn weapon(&self, player: u32, bone: u32, build: WeaponBuild) {
        self.command(Command::Weapon { player, bone, build });
    }

    /// Les objets qu'il tient, dits par son jeu (`EntityMessage::Held`).
    pub fn held(&self, player: u32, held: Held) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Held { player, held });
        }
    }

    /// Ses pièces de vêtement, dites par son jeu (`EntityMessage::Clothes`).
    pub fn clothes(&self, player: u32, pieces: Pieces) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Clothes { player, pieces });
        }
    }

    /// Un coup qu'il porte au personnage `target` (`EntityMessage::Hit`), contrôlé par le monde.
    pub fn hit(&self, player: u32, target: NetId, damage: u16, weapon: u32) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Hit { player, target, damage, weapon });
        }
    }

    /// Le point qu'il vise (`EntityMessage::Aim`), redit aux autres ; un point qui n'est pas fini, écarté.
    pub fn aim(&self, player: u32, point: [f32; 3]) {
        if point.iter().all(|v| v.is_finite()) && self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Aim { player, point });
        }
    }

    /// Un coup de mêlée (`EntityMessage::Strike`), redit aux autres.
    pub fn strike(&self, player: u32, target: NetId, key: u32) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Strike { player, target, key });
        }
    }

    /// Il commence à monter dans un véhicule (`EntityMessage::Board`), redit aux autres.
    pub fn board(&self, player: u32, vehicle: NetId, seat: i8) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Board { player, vehicle, seat });
        }
    }

    /// L'apparence d'un véhicule qu'il simule (`EntityMessage::VehicleLook`), gardée et redite à ceux qui le voient.
    pub fn vehicle_look(&self, player: u32, vehicle: NetId, look: VehicleLook) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::VehicleLook { player, vehicle, look });
        }
    }

    /// L'état d'un véhicule qu'il simule (`EntityMessage::VehicleWear`), de même.
    pub fn vehicle_wear(&self, player: u32, vehicle: NetId, wear: VehicleWear) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::VehicleWear { player, vehicle, wear });
        }
    }

    /// Ce qu'il a cassé sur la voiture d'un autre (`EntityMessage::VehicleHit`).
    pub fn vehicle_hit(&self, player: u32, vehicle: NetId, tyres: u8, windows: u8) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::VehicleHit { player, vehicle, tyres, windows });
        }
    }

    /// L'animation qu'un script lui fait jouer (`EntityMessage::Clip`), redite à ceux qui le voient ; des réels impossibles, écartés.
    pub fn clip(&self, player: u32, clip: Clip) {
        if clip.is_valid() && self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Clip { player, clip });
        }
    }

    /// Un geste ponctuel (`EntityMessage::Act`), redit aux autres.
    pub fn act(&self, player: u32, act: u8) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Act { player, act });
        }
    }

    /// Un personnage ou un véhicule de sa population qu'il partage (`EntityMessage::Spawn`) : créé à son nom (il en
    /// simule les poses), il reçoit `Spawned` avec son numéro ; au-delà de MAX_SPAWNED, rien.
    pub fn spawn(&self, player: u32, token: u32, kind: u8, model: u64, pose: Pose) {
        let netid = {
            let mut l = self.local.borrow_mut();
            let Some(&ped) = l.peds.get(&player) else { return };
            if !matches!(kind, KIND_PED | KIND_VEHICLE) || pose.kind() != kind {
                return;
            }
            if l.spawned.get(&player).map_or(0, Vec::len) >= MAX_SPAWNED {
                return;
            }
            let instance = l.records.get(&ped.index).map_or(0, |f| f.instance);
            let Some(netid) = l.ids.allocate() else {
                tracing::error!("synchro : plus aucun numéro d'entité libre pour la population du joueur {player}");
                return;
            };
            l.records.insert(netid.index, LocalRecord { netid, kind, model, owner: player, instance });
            l.spawned.entry(player).or_default().push(netid);
            netid
        };
        self.command(Command::Spawn { player, token, netid, kind, model, pose });
    }

    /// Il ne partage plus cette entité de sa population (`EntityMessage::Despawn`) : elle part chez les autres.
    pub fn despawn(&self, player: u32, netid: NetId) {
        {
            let mut l = self.local.borrow_mut();
            let Some(list) = l.spawned.get_mut(&player) else { return };
            let Some(i) = list.iter().position(|&n| n == netid) else { return };
            list.swap_remove(i);
            l.ids.free(netid);
            l.records.remove(&netid.index);
        }
        self.command(Command::Destroy { netid });
    }

    /// La place ou la tenue d'un personnage de sa population (`Seat`, `Look` avec son NetId) : redite aux autres.
    pub fn population_state(&self, player: u32, c: Command) {
        let ped = match c {
            Command::NpcSeat { ped, .. } | Command::NpcLook { ped, .. } => ped,
            _ => return,
        };
        if self.local.borrow().spawned.get(&player).is_some_and(|list| list.contains(&ped)) {
            self.command(c);
        }
    }

    /// Une pose du joueur d'essai (`server/src/robot.rs`), contrôlée par le monde comme une pose reçue.
    pub fn pose(&self, player: u32, pose: Pose) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Pose { player, pose });
        }
    }

    /// Après une coupure : l'accueil, et la dernière pose de chacun de ses voisins (`macca-net` garde ses cases et oublie
    /// leurs poses).
    pub fn resume(&self, player: u32) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Resume { player });
        }
    }

    /// Depuis le dernier appel, dans leur ordre.
    pub fn messages(&self) -> Vec<(u32, EntityMessage)> {
        self.link.as_ref().map(|l| l.leaving.try_iter().collect()).unwrap_or_default()
    }

    /// Le modèle du personnage de ce joueur, envoyé par son jeu : ceux qui le voient le recréent.
    pub fn set_ped_model(&self, player: u32, model: u64) {
        {
            let mut l = self.local.borrow_mut();
            let Some(&netid) = l.peds.get(&player) else { return };
            match l.records.get_mut(&netid.index) {
                Some(f) if f.netid == netid && f.model != model => f.model = model,
                _ => return,
            }
        }
        self.command(Command::PedModel { player, model });
    }

    /// Le personnage de ce joueur.
    pub fn ped(&self, player: u32) -> Option<NetId> {
        self.local.borrow().peds.get(&player).copied()
    }

    pub fn exists(&self, id: NetId) -> bool {
        self.local.borrow().ids.alive(id)
    }

    pub fn state(&self, id: NetId) -> Option<State> {
        let l = self.local.borrow();
        let f = l.records.get(&id.index).filter(|f| f.netid == id)?;
        let pose = self.snapshot().entity(id).map(|r| (r.position, r.heading_degrees));
        Some(State { kind: f.kind, model: f.model, owner: f.owner, instance: f.instance, pose })
    }

    /// Le dernier état publié par le fil ; vide quand la synchronisation dort.
    pub fn snapshot(&self) -> Arc<Snapshot> {
        self.snapshot.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        if let Some(link) = &mut self.link {
            link.stop.store(true, Ordering::Release);
            if let Some(worker) = link.worker.take() {
                let _ = worker.join();
            }
        }
    }
}

/// Une période au plus.
fn sleep_until(time: &ClockSource, next_us: u64, period_us: u64) {
    let rest = next_us.saturating_sub(time().us).min(period_us);
    if rest > 0 {
        std::thread::sleep(Duration::from_micros(rest));
    }
}

/// Un battement par pas de la grille, jusqu'à l'arrêt ou la disparition de la poignée.
fn run(
    mut world: World,
    lane: Arc<dyn FastLane>,
    time: ClockSource,
    commands: Receiver<Command>,
    leaving: Sender<(u32, EntityMessage)>,
    snapshot: Arc<Mutex<Arc<Snapshot>>>,
    stop: Arc<AtomicBool>,
) {
    let period = world.settings().period_us();
    let receive_max = Duration::from_micros(world.settings().receive_max_us);
    let mut out = Vec::new();
    let mut last: Option<u64> = None;
    let (mut ticks, mut skipped) = (0u64, 0u64);
    while !stop.load(Ordering::Acquire) {
        let h = time();
        if last.is_some_and(|tick| h.tick <= tick) {
            // Réveillé avant le battement suivant.
            sleep_until(&time, h.start_us + period, period);
            continue;
        }
        // Un battement manqué ne se rattrape pas : seules les dernières poses comptent.
        if let Some(tick) = last {
            skipped += h.tick - tick - 1;
        }
        ticks += 1;
        last = Some(h.tick);
        let start = Instant::now();
        loop {
            match commands.try_recv() {
                Ok(c) => world.apply(c, h, &mut out),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }
        let mut consumed = 0u32;
        while let Some((player, batch)) = lane.receive() {
            world.receive(player, &batch, h);
            consumed += 1;
            if consumed.is_multiple_of(32) && start.elapsed() >= receive_max {
                break;
            }
        }
        world.tick(h, &*lane, &mut out);
        for m in out.drain(..) {
            if leaving.send(m).is_err() {
                return;
            }
        }
        let mut p = world.publish(h);
        p.duration_us = start.elapsed().as_micros() as u64;
        (p.ticks, p.skipped_ticks, p.wake_delay_us) = (ticks, skipped, h.us.saturating_sub(h.start_us));
        *snapshot.lock().unwrap_or_else(|e| e.into_inner()) = Arc::new(p);
        // Une échéance absolue, pas une suite de courts sommeils qui finissent chacun en retard.
        sleep_until(&time, h.start_us + period, period);
    }
}
