//! Le fil de la synchronisation, sur la grille commune du serveur, et la poignée que garde le fil des scripts. Aucun
//! des deux n'attend l'autre : des files dans les deux sens et un état publié remplacé d'un coup. Sans voie rapide, la
//! synchronisation dort : ni fil ni message, mais les fonctions des scripts répondent.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use macca_sync::{Attachment, Clip, KIND_OBJECT, KIND_PED, KIND_VEHICLE, EntityMessage, NetId, FastLane, PartChanges, refusals, Hands, Held, Pieces, Pose, VehicleLook, VehicleWear, WeaponBuild};

use crate::world::{Command, DriverSample, PlayerSample, Loose, Object, Orphan, TickTime, World, Snapshot};
use crate::ids::Allocator;

/// Les véhicules créés au nom d'un joueur, au plus (un jeu qui en demanderait sans fin) : le plus ancien part.
const MAX_OWN_VEHICLES: usize = 4;
/// Les entités de sa population qu'un joueur partage, au plus (les cases locales de la liaison) : au-delà, refusées.
const MAX_SPAWNED: usize = macca_sync::POPULATION_SLOTS;
use crate::settings::{Lockdown, Settings};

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

/// Au plus tant d'objets posés par les scripts, dans tout le monde.
const OBJECTS_MAX: usize = 10_000;

struct LocalRecord {
    netid: NetId,
    kind: u8,
    model: u64,
    owner: u32,
    instance: u32,
}

/// Une entité créée pour tous par un script d'un joueur, ou un personnage d'un script du serveur, telle que les scripts du serveur la connaissent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScriptEntity {
    /// Le joueur dont le script l'a créée, même s'il ne la simule plus ; 0 : le serveur.
    pub creator: u32,
    /// L'empreinte du nom de sa ressource.
    pub resource: u32,
    pub orphan: Orphan,
}

struct LocalScript {
    entity: ScriptEntity,
    /// Où elle est née : lu tant que le monde ne l'a pas publiée.
    born: ([f32; 3], f32),
    /// Sa demande (le jeton, la pose), tant que les ressources n'ont pas répondu ; et si l'une d'elles l'a déjà supprimée.
    pending: Option<(u32, Pose)>,
    doomed: bool,
}

struct DriveRequest {
    token: u32,
    active: NetId,
    awaiting: bool,
}

#[derive(Default)]
struct Local {
    ids: Allocator,
    /// Le personnage de chaque joueur.
    peds: HashMap<u32, NetId>,
    /// Rang de sa dernière demande de place ou de changement d'instance dans la file du monde.
    sample_changes: HashMap<u32, u64>,
    /// Les véhicules créés au nom de chaque joueur, du plus ancien au plus récent (au plus MAX_OWN_VEHICLES).
    vehicles: HashMap<u32, Vec<NetId>>,
    /// Dernière demande de création par joueur. NONE après une autre prise de place.
    requested: HashMap<u32, DriveRequest>,
    /// Les entités de sa population que chaque joueur partage (au plus MAX_SPAWNED).
    spawned: HashMap<u32, Vec<NetId>>,
    /// Les entités vivantes, par index.
    records: HashMap<u32, LocalRecord>,
    /// Les témoins des entités surveillées, pas encore lus.
    witnesses: Vec<(u32, NetId, bool)>,
    /// Les véhicules des scripts du serveur, et où chacun est né : lu tant que le monde ne l'a pas publié.
    scripted: HashMap<NetId, ([f32; 3], f32)>,
    objects: HashMap<NetId, Object>,
    /// Les entités créées pour tous par les scripts des joueurs, et celles parties depuis la dernière lecture.
    client_scripts: HashMap<NetId, LocalScript>,
    gone: Vec<NetId>,
    /// Les refus à envoyer au prochain relevé des messages.
    replies: Vec<(u32, EntityMessage)>,
    /// Ce que leurs scripts peuvent créer dans une instance (`SetRoutingBucketEntityLockdownMode`) ; absente : le réglage du serveur.
    lockdowns: HashMap<u32, Lockdown>,
}

/// Ce que le monde rend au fil des scripts : un numéro libre, ou une entité de population passée à un autre joueur.
pub(crate) enum Ended {
    Retired(NetId),
    Handed(NetId, u32),
    /// Ce joueur connaît cette entité surveillée, ou plus.
    Witness(u32, NetId, bool),
}

/// Le monde cède directement les messages d'un battement au fil des scripts.
type Deliveries = Vec<(u32, EntityMessage)>;

/// Quand la synchronisation est en marche.
struct Link {
    commands: Sender<Command>,
    sent: Cell<u64>,
    leaving: Receiver<Deliveries>,
    retired: Receiver<Ended>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

/// La place des joueurs, lue d'un autre fil que celui des scripts, sans jamais l'attendre.
pub struct Whereabouts(Arc<Mutex<Arc<Snapshot>>>);

impl Whereabouts {
    /// Chaque joueur dont le personnage a une pose, avec son instance et sa place. Rend le battement lu ; le même que `previous` : rien de neuf, rien n'est dit.
    pub fn read(&self, previous: Option<u64>, visit: impl FnMut(u32, u32, [f32; 3])) -> u64 {
        let snapshot = self.0.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if previous != Some(snapshot.tick) {
            snapshot.players_at(visit);
        }
        snapshot.tick
    }
}

/// La synchronisation, vue du fil des scripts.
pub struct Handle {
    local: RefCell<Local>,
    max_script_entities: usize,
    lockdown: Cell<Lockdown>,
    link: Option<Link>,
    snapshot: Arc<Mutex<Arc<Snapshot>>>,
}

impl Handle {
    /// Sans voie rapide, ni fil, ni message.
    pub fn asleep() -> Handle {
        Handle { local: RefCell::default(), max_script_entities: 0, lockdown: Cell::default(), link: None, snapshot: Arc::default() }
    }

    pub fn launch(r: Settings, lane: Arc<dyn FastLane>, time: ClockSource) -> Result<Handle, String> {
        r.check()?;
        let (commands, got) = channel();
        let (outbox, leaving) = channel();
        let (retire, retired) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let snapshot: Arc<Mutex<Arc<Snapshot>>> = Arc::default();
        let (max_script_entities, lockdown) = (r.max_script_entities, Cell::new(r.lockdown));
        let world = World::new(r);
        let (a, p) = (stop.clone(), snapshot.clone());
        let worker = std::thread::Builder::new()
            .name("macca-sync".into())
            .spawn(move || run(world, lane, time, got, (outbox, retire), p, a))
            .map_err(|e| macca_locales::say("sync_thread", &[&e]))?;
        Ok(Handle {
            local: RefCell::default(),
            max_script_entities,
            lockdown,
            link: Some(Link { commands, sent: Cell::new(0), leaving, retired, stop, worker: Some(worker) }),
            snapshot,
        })
    }

    pub fn awake(&self) -> bool {
        self.link.is_some()
    }

    fn command(&self, c: Command) {
        if let Some(link) = &self.link {
            let next = link.sent.get() + 1;
            if let Command::Drive { player, .. } | Command::Instance { player, .. } = &c {
                self.local.borrow_mut().sample_changes.insert(*player, next);
            }
            link.sent.set(next);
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
                tracing::error!("{}", macca_locales::say("sync_full_player", &[&player]));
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

    /// Le monde seul connaît les places accordées. Il rend le numéro du véhicule une fois vide.
    fn retire(&self, netid: NetId) {
        let mut l = self.local.borrow_mut();
        if self.awake() && l.records.get(&netid.index).is_some_and(|f| f.netid == netid && f.kind == KIND_VEHICLE) {
            self.command(Command::RetireVehicle { netid });
        } else if l.ids.free(netid) {
            l.records.remove(&netid.index);
            self.command(Command::Destroy { netid });
        }
    }

    fn collect_retired(&self) {
        let Some(link) = &self.link else { return };
        for ended in link.retired.try_iter() {
            let mut l = self.local.borrow_mut();
            match ended {
                Ended::Retired(id) => {
                    if l.ids.free(id) {
                        l.records.remove(&id.index);
                        l.spawned.values_mut().for_each(|all| all.retain(|&n| n != id));
                        l.objects.remove(&id);
                        if l.client_scripts.remove(&id).is_some() | l.scripted.remove(&id).is_some() {
                            l.gone.push(id);
                        }
                    }
                }
                Ended::Witness(player, id, knows) => l.witnesses.push((player, id, knows)),
                Ended::Handed(id, heir) => {
                    l.spawned.values_mut().for_each(|all| all.retain(|&n| n != id));
                    // 0 : plus personne ne la simule.
                    if heir != 0 {
                        l.spawned.entry(heir).or_default().push(id);
                    }
                    if let Some(f) = l.records.get_mut(&id.index).filter(|f| f.netid == id) {
                        f.owner = heir;
                    }
                }
            }
        }
    }

    /// Son personnage et sa population partent. Un véhicule occupé reste jusqu'à la dernière sortie.
    pub fn departure(&self, player: u32) {
        let created = {
            let mut l = self.local.borrow_mut();
            let Some(netid) = l.peds.remove(&player) else { return };
            l.sample_changes.remove(&player);
            l.requested.remove(&player);
            l.ids.free(netid);
            l.records.remove(&netid.index);
            // Sa population passe au plus proche qui la voit : le monde le dit, ou rend leurs numéros.
            l.spawned.remove(&player);
            l.vehicles.remove(&player).unwrap_or_default()
        };
        for netid in created {
            self.retire(netid);
        }
        self.command(Command::Departure { player });
    }

    /// Avec les entités qu'il simule.
    pub fn set_instance(&self, player: u32, instance: u32) {
        {
            let mut l = self.local.borrow_mut();
            let Some(ped) = l.peds.get(&player) else { return };
            if l.records.get(&ped.index).is_some_and(|f| f.netid == *ped && f.instance == instance) {
                return;
            }
            let l = &mut *l;
            // Ce que ses scripts ont créé pour tous reste dans l'ancienne.
            for f in l.records.values_mut().filter(|f| f.owner == player && f.kind != KIND_OBJECT && !l.client_scripts.contains_key(&f.netid)) {
                f.instance = instance;
            }
        }
        self.command(Command::Instance { player, instance });
    }

    /// Un véhicule des scripts du serveur : à personne, montré à qui approche, à qui le conduit ensuite. Le départ d'un joueur n'y change
    /// rien ; `delete` le retire. `None` quand la synchronisation dort.
    pub fn create_vehicle(&self, model: u64, instance: u32, position: [f32; 3], heading_degrees: f32) -> Option<NetId> {
        self.link.as_ref()?;
        let netid = {
            let mut l = self.local.borrow_mut();
            let netid = l.ids.allocate()?;
            l.records.insert(netid.index, LocalRecord { netid, kind: KIND_VEHICLE, model, owner: 0, instance });
            l.scripted.insert(netid, (position, heading_degrees.rem_euclid(360.0)));
            netid
        };
        let rotation = [0, 0, macca_sync::angle_from_radians(heading_degrees.to_radians())];
        let pose = Pose::Vehicle(macca_sync::VehiclePose { position, rotation, ..Default::default() });
        self.command(Command::Create { netid, kind: KIND_VEHICLE, model, owner: 0, instance, pose: Some(pose) });
        Some(netid)
    }

    /// Un personnage des scripts du serveur, debout à sa place : le plus proche de ceux qui le voient le simule, et ses scripts lui donnent des ordres. Sans
    /// personne, il garde sa place ; `delete` le retire. `None` quand la synchronisation dort.
    pub fn create_ped(&self, model: u64, instance: u32, position: [f32; 3], heading_degrees: f32, resource: u32) -> Option<NetId> {
        self.link.as_ref()?;
        let heading = heading_degrees.rem_euclid(360.0);
        let pose = Pose::Ped(macca_sync::PedPose { position, heading: macca_sync::heading_from_radians(heading.to_radians()), ..Default::default() });
        let netid = {
            let mut l = self.local.borrow_mut();
            let netid = l.ids.allocate()?;
            l.records.insert(netid.index, LocalRecord { netid, kind: KIND_PED, model, owner: 0, instance });
            let entity = ScriptEntity { creator: 0, resource, orphan: Orphan::Kept };
            l.client_scripts.insert(netid, LocalScript { entity, born: (position, heading), pending: None, doomed: false });
            netid
        };
        self.command(Command::ServerPed { netid, resource, model, instance, pose });
        Some(netid)
    }

    /// Un objet des scripts du serveur : immobile, à personne, montré à qui approche. `None` quand la synchronisation dort, ou au-delà d'OBJECTS_MAX.
    pub fn create_object(&self, object: Object) -> Option<NetId> {
        self.link.as_ref()?;
        self.collect_retired();
        let netid = {
            let mut l = self.local.borrow_mut();
            if l.objects.len() >= OBJECTS_MAX {
                return None;
            }
            let netid = l.ids.allocate()?;
            l.records.insert(netid.index, LocalRecord { netid, kind: KIND_OBJECT, model: object.model, owner: 0, instance: object.instance });
            l.objects.insert(netid, object);
            netid
        };
        self.command(Command::PlaceObject { netid, object });
        Some(netid)
    }

    /// Porté, sa place est celle de son porteur.
    pub fn object(&self, netid: NetId) -> Option<Object> {
        let o = self.local.borrow().objects.get(&netid).copied()?;
        let at = o.on.and_then(|on| self.carrier_at(on.to));
        Some(Object { position: at.unwrap_or(o.position), ..o })
    }

    fn carrier_at(&self, mut to: NetId) -> Option<[f32; 3]> {
        let l = self.local.borrow();
        for _ in 0..8 {
            let Some(o) = l.objects.get(&to) else { return self.snapshot().entity(to).map(|r| r.position) };
            let Some(on) = o.on else { return Some(o.position) };
            to = on.to;
        }
        None
    }

    /// Le déplace, le tourne, le cache ; porté, un déplacement le détache. Faux : pas un objet.
    pub fn change_object(&self, netid: NetId, change: impl FnOnce(&mut Object)) -> bool {
        let at = self.object(netid);
        let object = {
            let mut l = self.local.borrow_mut();
            let Some((o, at)) = l.objects.get_mut(&netid).zip(at) else { return false };
            o.position = at.position;
            change(o);
            if (o.position, o.rotation) != (at.position, at.rotation) {
                o.on = None;
            }
            if *o == at {
                return true;
            }
            *o
        };
        self.command(Command::PlaceObject { netid, object });
        true
    }

    /// Retire un véhicule, de qui qu'il vienne, pour tous ; occupé, à la dernière sortie. Un objet du serveur ou un personnage d'un script, tout de suite.
    /// Faux : rien de tout cela.
    pub fn delete(&self, netid: NetId) -> bool {
        self.collect_retired();
        if let Some(s) = self.local.borrow_mut().client_scripts.get_mut(&netid) {
            // Pas encore répondu (`entityCreating`) : ce sera un refus.
            if s.pending.is_some() {
                s.doomed = true;
            } else {
                self.command(Command::EndScript { netid });
            }
            return true;
        }
        if self.local.borrow_mut().objects.remove(&netid).is_some() {
            self.local.borrow_mut().gone.push(netid);
            self.command(Command::RemoveObject { netid });
            return true;
        }
        {
            let mut l = self.local.borrow_mut();
            if !l.records.get(&netid.index).is_some_and(|f| f.netid == netid && f.kind == KIND_VEHICLE) {
                return false;
            }
            l.vehicles.values_mut().for_each(|all| all.retain(|&n| n != netid));
        }
        self.retire(netid);
        true
    }

    /// Sa place, dite par son jeu (`EntityMessage::Drive`) : un véhicule que le serveur ne connaît pas (`vehicle` à
    /// `NONE`, `seat` −1) est créé à son nom, le plus ancien retiré au-delà de MAX_OWN_VEHICLES ; un véhicule connu doit
    /// vivre. Le monde change les propriétaires et prévient les autres.
    pub fn drive(&self, player: u32, vehicle: NetId, model: u64, seat: i8, pose: Pose) {
        if self.place(player, vehicle, model, seat, pose).is_none() {
            return;
        }
        let l = &mut *self.local.borrow_mut();
        if let Some(r) = l.requested.get_mut(&player)
            && (seat != -1 || vehicle != r.active)
        {
            // Sorti avant la réponse : le monde ne la donnera plus, mais son jeu doit savoir quel numéro a la voiture qu'il vient de laisser, ou de supprimer. Mandat zéro : pas le volant.
            if r.awaiting && !r.active.is_none() {
                l.replies.push((player, EntityMessage::DrivingNew { token: r.token, vehicle: r.active, epoch: 0 }));
            }
            r.active = NetId::NONE;
            r.awaiting = false;
        }
    }

    /// Sur une relance, redonner le même mandat sans allouer une deuxième voiture.
    /// Un ancien numéro ne doit jamais reprendre le volant après une sortie.
    pub fn drive_new(&self, player: u32, token: u32, model: u64, pose: macca_sync::VehiclePose) {
        if token == 0 || model == 0 { return; }
        let mut known = NetId::NONE;
        {
            let l = self.local.borrow();
            if let Some(r) = l.requested.get(&player) {
                if token == r.token {
                    let id = r.active;
                    if id.is_none() || !l.records.get(&id.index).is_some_and(|r| r.netid == id && r.model == model) {
                        return;
                    }
                    known = id;
                } else if token.wrapping_sub(r.token) as i32 <= 0 {
                    return;
                }
            }
        }
        if let Some(id) = self.place(player, known, model, -1, Pose::Vehicle(pose)) {
            self.local.borrow_mut().requested.insert(player, DriveRequest { token, active: id, awaiting: true });
        }
    }

    fn place(&self, player: u32, vehicle: NetId, model: u64, seat: i8, pose: Pose) -> Option<NetId> {
        let (vehicle, pose, retired) = {
            let mut l = self.local.borrow_mut();
            let &ped = l.peds.get(&player)?;
            let instance = l.records.get(&ped.index).map_or(0, |f| f.instance);
            if vehicle.is_none() && seat == -1 {
                if model == 0 || !matches!(pose, Pose::Vehicle(_)) {
                    return None;
                }
                let Some(netid) = l.ids.allocate() else {
                    tracing::error!("{}", macca_locales::say("sync_full_vehicle", &[&player]));
                    return None;
                };
                l.records.insert(netid.index, LocalRecord { netid, kind: KIND_VEHICLE, model, owner: player, instance });
                let mine = l.vehicles.entry(player).or_default();
                mine.push(netid);
                let retired = (mine.len() > MAX_OWN_VEHICLES).then(|| mine.remove(0));
                (netid, Some(pose), retired)
            } else {
                let known = vehicle.is_none() || l.records.get(&vehicle.index).is_some_and(|f| f.netid == vehicle && f.kind == KIND_VEHICLE);
                if !known {
                    return None;
                }
                (vehicle, None, None)
            }
        };
        if let Some(old) = retired {
            self.retire(old);
        }
        self.command(Command::Drive { player, vehicle, model, seat, pose });
        Some(vehicle)
    }

    /// Retire un véhicule créé à son nom (le robot d'essai, sa voiture d'avant).
    pub fn retire_vehicle(&self, player: u32, netid: NetId) {
        {
            let mut l = self.local.borrow_mut();
            let Some(mine) = l.vehicles.get_mut(&player) else { return };
            let Some(i) = mine.iter().position(|&n| n == netid) else { return };
            mine.remove(i);
        }
        self.retire(netid);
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

    pub fn held_at(&self, player: u32, held: Held, epoch: u32, time_ms: u32) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::HeldAt { player, held, epoch, time_ms });
        }
    }

    pub fn phone_at(&self, player: u32, act: u8, epoch: u32, time_ms: u32) {
        if self.local.borrow().peds.contains_key(&player) && macca_sync::acts::phone_mode(act).is_some() {
            self.command(Command::PhoneAt { player, act, epoch, time_ms });
        }
    }

    /// Ses pièces de vêtement, dites par son jeu (`EntityMessage::Clothes`).
    pub fn clothes(&self, player: u32, pieces: Pieces) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Clothes { player, pieces });
        }
    }

    /// Une part du reste de son apparence, dite par son jeu (`EntityMessage::Appearance`).
    pub fn appearance(&self, player: u32, part: u8, pieces: Pieces) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Appearance { player, part, pieces });
        }
    }

    /// La démarche qu'un script lui donne, dite par son jeu (`EntityMessage::Style`).
    pub fn style(&self, player: u32, motion: u32, pace: u8) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Style { player, motion, pace });
        }
    }

    /// Figé par un script, lui ou une voiture qu'il simule, dit par son jeu (`EntityMessage::Frozen`).
    pub fn frozen(&self, player: u32, entity: NetId, on: bool) {
        if self.is_ped(entity) {
            return self.population_state(player, Command::NpcShown { ped: entity, state: EntityMessage::Frozen { entity, on } });
        }
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Frozen { player, entity, on });
        }
    }

    /// Mouillé ou en sueur par un script, dit par son jeu (`EntityMessage::Moisture`).
    pub fn moisture(&self, player: u32, wet: u8, sweat: u8) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Moisture { player, wet, sweat });
        }
    }

    fn is_ped(&self, entity: NetId) -> bool {
        self.local.borrow().records.get(&entity.index).is_some_and(|f| f.netid == entity && f.kind == KIND_PED)
    }

    /// Invisible ou transparent, lui ou sa voiture, dit par son jeu (`EntityMessage::Opacity`).
    pub fn opacity(&self, player: u32, entity: NetId, alpha: u8) {
        if self.is_ped(entity) {
            return self.population_state(player, Command::NpcShown { ped: entity, state: EntityMessage::Opacity { entity, alpha } });
        }
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Opacity { player, entity, alpha });
        }
    }

    /// Un coup qu'il porte au personnage `target` (`EntityMessage::Hit`), contrôlé par le monde.
    pub fn hit(&self, player: u32, target: NetId, damage: u16, weapon: u32) {
        self.hit_at(player, NetId::NONE, target, damage, weapon, None);
    }

    /// `from` : un personnage de script que ce joueur simule, ou rien : lui-même.
    pub fn hit_at(&self, player: u32, from: NetId, target: NetId, damage: u16, weapon: u32, stamp: Option<macca_sync::HitStamp>) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Hit { player, from, target, damage, weapon, stamp });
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

    /// Il commence à monter dans un véhicule (`EntityMessage::Board`), redit aux autres ; `take` : il veut la place d'un joueur.
    pub fn board(&self, player: u32, vehicle: NetId, seat: i8, take: bool) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Board { player, vehicle, seat, take });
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

    /// Ce que ses scripts ont changé aux pièces d'un véhicule qu'il simule (`EntityMessage::VehicleParts`), de même.
    pub fn vehicle_parts(&self, player: u32, vehicle: NetId, parts: PartChanges) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::VehicleParts { player, vehicle, parts });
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

    pub fn clips(&self, player: u32, time_ms: u32, clips: macca_sync::ClipPair) {
        if clips.is_valid() && self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Clips { player, time_ms, clips });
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
            let population = |all: &Vec<NetId>| all.iter().filter(|n| !l.client_scripts.contains_key(n)).count();
            if l.spawned.get(&player).map_or(0, population) >= MAX_SPAWNED {
                return;
            }
            let instance = l.records.get(&ped.index).map_or(0, |f| f.instance);
            let Some(netid) = l.ids.allocate() else {
                tracing::error!("{}", macca_locales::say("sync_full_population", &[&player]));
                return;
            };
            l.records.insert(netid.index, LocalRecord { netid, kind, model, owner: player, instance });
            l.spawned.entry(player).or_default().push(netid);
            netid
        };
        self.command(Command::Spawn { player, token, netid, kind, model, pose });
    }

    /// Un script de ce joueur crée une entité pour tous (`EntityMessage::SpawnScripted`) : son numéro, réservé jusqu'à [`Handle::settle`], pour que les
    /// ressources la voient avant qu'elle existe. `None` : refusée, il l'apprendra avec la raison.
    pub fn request_scripted(&self, player: u32, token: u32, kind: u8, resource: u32, model: u64, pose: Pose) -> Option<NetId> {
        self.collect_retired();
        let mut l = self.local.borrow_mut();
        let ped = *l.peds.get(&player)?;
        let instance = l.records.get(&ped.index).map_or(0, |f| f.instance);
        // Un objet se dit par une pose de véhicule : sa place, sa rotation.
        let shape = if kind == KIND_OBJECT { KIND_VEHICLE } else { kind };
        let refusal = if !matches!(kind, KIND_PED | KIND_VEHICLE | KIND_OBJECT) || pose.kind() != shape || model == 0 || token == 0 || !macca_sync::in_world(pose.position()) {
            Some(refusals::INVALID)
        } else if l.lockdowns.get(&instance).copied().unwrap_or(self.lockdown.get()) == Lockdown::Closed {
            Some(refusals::LOCKED)
        } else if l.client_scripts.values().filter(|s| s.entity.creator == player).count() >= self.max_script_entities {
            Some(refusals::FULL)
        } else if kind == KIND_OBJECT && l.objects.len() >= OBJECTS_MAX {
            Some(refusals::EXHAUSTED)
        } else {
            None
        };
        let netid = match refusal {
            None => l.ids.allocate().ok_or(refusals::EXHAUSTED),
            Some(reason) => Err(reason),
        };
        match netid {
            Ok(netid) => {
                let heading = match &pose {
                    Pose::Ped(p) => macca_sync::heading_to_radians(p.heading),
                    Pose::Vehicle(v) => macca_sync::angle_to_radians(v.rotation[2]),
                };
                let entity = ScriptEntity { creator: player, resource, orphan: Orphan::default() };
                l.records.insert(netid.index, LocalRecord { netid, kind, model, owner: player, instance });
                if let (KIND_OBJECT, Pose::Vehicle(v)) = (kind, &pose) {
                    let rotation = v.rotation.map(macca_sync::angle_to_radians);
                    l.objects.insert(netid, Object { model, instance, owner: player, position: v.position, rotation, alpha: u8::MAX, on: None });
                }
                let born = (pose.position(), heading.to_degrees().rem_euclid(360.0));
                l.client_scripts.insert(netid, LocalScript { entity, born, pending: Some((token, pose)), doomed: false });
                Some(netid)
            }
            Err(reason) => {
                l.replies.push((player, EntityMessage::SpawnRefused { token, reason }));
                None
            }
        }
    }

    /// Les ressources ont répondu : créée pour tous, ou refusée. Vrai : elle existe.
    pub fn settle(&self, netid: NetId, accepted: bool) -> bool {
        let created = {
            let mut l = self.local.borrow_mut();
            let l = &mut *l;
            let Some(s) = l.client_scripts.get_mut(&netid) else { return false };
            let Some((token, pose)) = s.pending.take() else { return false };
            let ScriptEntity { creator: player, resource, orphan } = s.entity;
            let record = l.records.get(&netid.index).map(|f| (f.kind, f.model));
            if let Some((kind, model)) = record.filter(|_| accepted && !s.doomed && l.peds.contains_key(&player)) {
                l.spawned.entry(player).or_default().push(netid);
                Some(Command::SpawnScripted { player, token, netid, kind, resource, model, pose, orphan })
            } else {
                l.client_scripts.remove(&netid);
                l.objects.remove(&netid);
                l.records.remove(&netid.index);
                l.ids.free(netid);
                l.replies.push((player, EntityMessage::SpawnRefused { token, reason: refusals::CANCELLED }));
                None
            }
        };
        created.map(|c| self.command(c)).is_some()
    }

    /// Qui l'a créée, et ce qu'elle devient sans personne ; `None` : pas une entité d'un script d'un joueur.
    pub fn script_entity(&self, netid: NetId) -> Option<ScriptEntity> {
        self.collect_retired();
        self.local.borrow().client_scripts.get(&netid).map(|s| s.entity)
    }

    /// Faux : pas une entité d'un script d'un joueur.
    pub fn set_orphan(&self, netid: NetId, orphan: Orphan) -> bool {
        let live = {
            let mut l = self.local.borrow_mut();
            let Some(s) = l.client_scripts.get_mut(&netid) else { return false };
            s.entity.orphan = orphan;
            s.pending.is_none()
        };
        if live {
            self.command(Command::Orphan { netid, orphan });
        }
        true
    }

    /// Ce que les scripts des joueurs peuvent créer dans cette instance ; `None` : partout où rien n'est dit.
    pub fn set_lockdown(&self, instance: Option<u32>, lockdown: Lockdown) {
        match instance {
            Some(i) => drop(self.local.borrow_mut().lockdowns.insert(i, lockdown)),
            None => self.lockdown.set(lockdown),
        }
    }

    /// Les entités des scripts, des joueurs et du serveur, parties depuis la dernière lecture.
    pub fn gone(&self) -> Vec<NetId> {
        self.collect_retired();
        std::mem::take(&mut self.local.borrow_mut().gone)
    }

    /// Ce joueur ne peut pas simuler cette entité d'un script (`EntityMessage::Release`), ou demande à le faire (`EntityMessage::Control`).
    pub fn decline(&self, player: u32, netid: NetId) {
        // Ou il rend la voiture garée qu'il a bousculée.
        if self.local.borrow().client_scripts.contains_key(&netid) || self.state(netid).is_some_and(|s| s.owner == player) {
            self.command(Command::Decline { player, netid });
        }
    }

    pub fn control(&self, player: u32, netid: NetId) {
        let l = self.local.borrow();
        if l.peds.contains_key(&player) && l.client_scripts.contains_key(&netid) {
            self.command(Command::Control { player, netid });
        }
    }

    /// Son jeu vient de bousculer cette voiture garée (`EntityMessage::Push`).
    pub fn push(&self, player: u32, vehicle: NetId) {
        if self.local.borrow().peds.contains_key(&player) {
            self.command(Command::Push { player, vehicle });
        }
    }

    /// Un objet que ses scripts tiennent, là où il est dans son jeu (`EntityMessage::ObjectAt`). Rotation en radians.
    pub fn object_at(&self, player: u32, netid: NetId, position: [f32; 3], rotation: [f32; 3], alpha: u8) {
        self.collect_retired();
        {
            let mut l = self.local.borrow_mut();
            let held = l.client_scripts.contains_key(&netid) && l.records.get(&netid.index).is_some_and(|f| f.netid == netid && f.owner == player);
            if !held || !position.iter().chain(&rotation).all(|v| v.is_finite()) {
                return;
            }
            let Some(o) = l.objects.get_mut(&netid) else { return };
            (o.position, o.rotation, o.alpha, o.on) = (position, rotation, alpha, None);
        }
        self.command(Command::MoveObject { player, netid, position, rotation, alpha });
    }

    /// Un objet que ses scripts tiennent, attaché dans son jeu à une entité en réseau (`EntityMessage::ObjectOn`).
    pub fn object_on(&self, player: u32, netid: NetId, on: Attachment, alpha: u8) {
        self.collect_retired();
        {
            let mut l = self.local.borrow_mut();
            let held = l.client_scripts.contains_key(&netid) && l.records.get(&netid.index).is_some_and(|f| f.netid == netid && f.owner == player);
            if !held || on.to == netid || l.records.get(&on.to.index).is_none_or(|f| f.netid != on.to) {
                return;
            }
            let Some(o) = l.objects.get_mut(&netid) else { return };
            (o.alpha, o.on) = (alpha, Some(on));
        }
        self.command(Command::AttachObject { player, netid, on, alpha });
    }

    /// L'entité qui porte celle-ci ; `None` : aucune, ou inconnue.
    pub fn attached_to(&self, netid: NetId) -> Option<NetId> {
        self.collect_retired();
        let l = self.local.borrow();
        l.objects.get(&netid)?.on.map(|on| on.to).filter(|to| l.records.get(&to.index).is_some_and(|f| f.netid == *to))
    }

    /// Il ne partage plus cette entité de sa population (`EntityMessage::Despawn`) : elle part pour tous. Un véhicule à lui
    /// (une ressource l'a supprimé de son jeu, 15/12/2026) aussi.
    pub fn despawn(&self, player: u32, netid: NetId) {
        // Une entité tout juste reçue d'un joueur parti peut être rendue aussitôt.
        self.collect_retired();
        let own = self.local.borrow().vehicles.get(&player).is_some_and(|mine| mine.contains(&netid));
        if own {
            self.retire_vehicle(player, netid);
            return;
        }
        let asked = {
            let mut l = self.local.borrow_mut();
            let l = &mut *l;
            let listed = l.spawned.get_mut(&player).and_then(|list| Some(list.swap_remove(list.iter().position(|&n| n == netid)?)));
            // Un véhicule du serveur, ou d'un autre, qu'un script de son jeu a supprimé : le monde sait s'il le conduit, ou vient de le laisser.
            listed.is_some() || l.records.get(&netid.index).is_some_and(|f| f.netid == netid && f.kind == KIND_VEHICLE)
        };
        if asked {
            self.command(Command::Despawn { player, netid });
        }
    }

    /// La place, la tenue ou l'apparence d'un personnage de sa population ou de ses scripts (avec son NetId) : redite aux autres.
    pub fn population_state(&self, player: u32, c: Command) {
        let ped = match c {
            Command::NpcSeat { ped, .. } | Command::NpcLook { ped, .. } | Command::NpcShown { ped, .. } | Command::NpcClips { ped, .. } => ped,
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
        self.collect_retired();
        let Some(link) = self.link.as_ref() else { return Vec::new() };
        let mut l = self.local.borrow_mut();
        let mut all = take_deliveries(&link.leaving, &mut l);
        all.append(&mut l.replies);
        all
    }

    /// Suivre qui connaît cette entité ([`Handle::witnesses`]), ou cesser.
    pub fn watch(&self, netid: NetId, on: bool) {
        self.command(Command::Watch { netid, on });
    }

    /// Ce qui a changé depuis la dernière lecture : ce joueur connaît cette entité (il la voit ou la simule), ou plus. Des répétitions possibles.
    pub fn witnesses(&self) -> Vec<(u32, NetId, bool)> {
        self.collect_retired();
        std::mem::take(&mut self.local.borrow_mut().witnesses)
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

    /// Un seul instantané, sans parcourir le parc. Attendre les commandes en vol, même en cas
    /// d'aller-retour dans la même instance entre deux publications.
    fn sample_snapshot(&self, player: u32) -> Option<(Arc<Snapshot>, NetId, u32)> {
        let l = self.local.borrow();
        let ped = *l.peds.get(&player)?;
        let actor = l.records.get(&ped.index).filter(|f| f.netid == ped && f.owner == player && f.kind == KIND_PED)?;
        let snapshot = self.snapshot();
        if l.sample_changes.get(&player).is_some_and(|&sent| sent > snapshot.applied_commands) {
            return None;
        }
        Some((snapshot, ped, actor.instance))
    }

    /// La pose du personnage, indépendante de celle de son éventuel véhicule.
    pub fn player_sample(&self, player: u32) -> Option<PlayerSample> {
        let (snapshot, ped, instance) = self.sample_snapshot(player)?;
        snapshot.player_sample(player, ped).filter(|s| s.instance == instance)
    }

    /// La dernière pose reçue sous le mandat du conducteur.
    pub fn driver_sample(&self, player: u32) -> Option<DriverSample> {
        self.collect_retired();
        let (snapshot, ped, instance) = self.sample_snapshot(player)?;
        let sample = snapshot.driver_sample(player, ped).filter(|s| s.instance == instance)?;
        let l = self.local.borrow();
        let car = l.records.get(&sample.vehicle.index)?;
        (car.netid == sample.vehicle && car.kind == KIND_VEHICLE).then_some(sample)
    }

    /// Un seul instantané pour tous les joueurs, sans parcourir les véhicules et la population.
    pub fn player_positions(&self, previous: Option<u64>, mut visit: impl FnMut(u32, Option<(u32, [f32; 3])>)) -> u64 {
        let snapshot = self.snapshot();
        if previous != Some(snapshot.tick) {
            for (&player, &ped) in &self.local.borrow().peds {
                let pose = snapshot.entity(ped).filter(|r| r.owner == player).map(|r| (r.instance, r.position));
                visit(player, pose);
            }
        }
        snapshot.tick
    }

    pub fn exists(&self, id: NetId) -> bool {
        self.collect_retired();
        self.local.borrow().ids.alive(id)
    }

    pub fn state(&self, id: NetId) -> Option<State> {
        self.collect_retired();
        let l = self.local.borrow();
        let f = l.records.get(&id.index).filter(|f| f.netid == id)?;
        if f.kind == KIND_OBJECT {
            let o = self.object(id)?;
            return Some(State { kind: f.kind, model: f.model, owner: f.owner, instance: o.instance, pose: Some((o.position, o.rotation[2].to_degrees().rem_euclid(360.0))) });
        }
        let snapshot = self.snapshot();
        let entity = snapshot.entity(id);
        let born = || l.scripted.get(&id).copied().or_else(|| l.client_scripts.get(&id).map(|s| s.born));
        let pose = entity.map(|r| (r.position, r.heading_degrees)).or_else(born);
        let (owner, instance) = entity.filter(|_| f.kind == KIND_VEHICLE).map_or((f.owner, f.instance), |r| (r.owner, r.instance));
        Some(State { kind: f.kind, model: f.model, owner, instance, pose })
    }

    /// Toutes les entités connues, avec leur genre, dans l'ordre de leur naissance.
    pub fn entities(&self) -> Vec<(NetId, u8)> {
        self.collect_retired();
        let l = self.local.borrow();
        // Un objet ôté garde son numéro jusqu'au prochain battement.
        let here = |f: &&LocalRecord| f.kind != KIND_OBJECT || l.objects.contains_key(&f.netid);
        let mut all: Vec<_> = l.records.values().filter(here).map(|f| (f.netid, f.kind)).collect();
        all.sort_unstable_by_key(|(id, _)| (id.generation, id.index));
        all
    }

    pub fn whereabouts(&self) -> Whereabouts {
        Whereabouts(self.snapshot.clone())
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
    (leaving, retired): (Sender<Deliveries>, Sender<Ended>),
    snapshot: Arc<Mutex<Arc<Snapshot>>>,
    stop: Arc<AtomicBool>,
) {
    let period = world.settings().period_us();
    let receive_max = Duration::from_micros(world.settings().receive_max_us);
    let mut out = Vec::new();
    let mut last: Option<u64> = None;
    let (mut ticks, mut skipped, mut applied) = (0u64, 0u64, 0u64);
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
                Ok(c) => {
                    world.apply(c, h, &mut out);
                    applied += 1;
                }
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
        world.note_witnesses(&out, h.tick);
        let ended = world.retired.drain(..).map(Ended::Retired).chain(world.handed.drain(..).map(|(id, heir)| Ended::Handed(id, heir)));
        for ended in ended.chain(world.witnesses.drain(..).map(|(player, id, knows)| Ended::Witness(player, id, knows))) {
            if retired.send(ended).is_err() {
                return;
            }
        }
        if !out.is_empty() && leaving.send(std::mem::take(&mut out)).is_err() {
            return;
        }
        let mut p = world.publish(h);
        p.applied_commands = applied;
        p.duration_us = start.elapsed().as_micros() as u64;
        (p.ticks, p.skipped_ticks, p.wake_delay_us) = (ticks, skipped, h.us.saturating_sub(h.start_us));
        *snapshot.lock().unwrap_or_else(|e| e.into_inner()) = Arc::new(p);
        // Une échéance absolue, pas une suite de courts sommeils qui finissent chacun en retard.
        sleep_until(&time, h.start_us + period, period);
    }
}

/// Le premier lot est déjà le résultat attendu. Si le fil de script a pris du retard,
/// les battements suivants se placent après, sans interrompre une suite d'annonces.
fn take_deliveries(queue: &Receiver<Deliveries>, local: &mut Local) -> Deliveries {
    let mut batches = queue.try_iter();
    let Some(mut all) = batches.next() else { return Vec::new() };
    for mut next in batches {
        all.append(&mut next);
    }
    if !local.requested.is_empty() {
        for (player, message) in &mut all {
            if let EntityMessage::Driving { vehicle, epoch } = *message
                && let Some(r) = local.requested.get_mut(player)
                && r.active == vehicle && r.awaiting
            {
                r.awaiting = false;
                *message = EntityMessage::DrivingNew { token: r.token, vehicle, epoch };
            }
        }
    }
    all
}

#[cfg(test)]
mod deliveries;

#[cfg(test)]
mod requests {
    use super::*;

    #[test]
    fn a_token_names_one_car_until_exit_and_only_in_this_session() {
        let h = Handle::asleep();
        let pose = macca_sync::VehiclePose::default();
        h.arrival(1, 0);
        h.drive_new(1, 0, 42, pose);
        h.drive_new(1, 1, 0, pose);
        assert!(h.local.borrow().vehicles.is_empty());
        h.drive_new(1, u32::MAX, 42, pose);
        let first = h.local.borrow().requested[&1].active;
        h.drive_new(1, u32::MAX, 42, pose);
        h.drive_new(1, u32::MAX, 43, pose);
        assert_eq!(h.local.borrow().vehicles[&1], vec![first]);
        h.drive_new(1, 1, 43, pose);
        let second = h.local.borrow().requested[&1].active;
        assert_ne!(first, second);
        h.drive_new(1, u32::MAX, 42, pose);
        assert_eq!(h.local.borrow().requested[&1].active, second);
        h.drive(1, NetId::NONE, 0, -3, Pose::Vehicle(pose));
        // Sorti avant la réponse : le numéro se dit quand même, une fois, sans le volant.
        assert_eq!(h.local.borrow().replies, [(1, EntityMessage::DrivingNew { token: 1, vehicle: second, epoch: 0 })]);
        h.drive(1, NetId::NONE, 0, -3, Pose::Vehicle(pose));
        assert_eq!(h.local.borrow().replies.len(), 1);
        h.drive_new(1, 1, 43, pose);
        assert_eq!(h.local.borrow().vehicles[&1], vec![first, second]);
        assert!(h.local.borrow().requested[&1].active.is_none());
        assert!(!h.local.borrow().requested[&1].awaiting);
        h.departure(1);
        h.arrival(1, 0);
        h.drive_new(1, 1, 43, pose);
        assert_ne!(h.local.borrow().requested[&1].active, second);
    }
}
