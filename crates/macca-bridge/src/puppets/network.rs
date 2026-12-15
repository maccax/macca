//! Les autres joueurs par le réseau : les messages d'entité de la couche, les poses de la table de la liaison.

use super::delay::Delay;
use super::driver::{self, Pose, interpolate};
use super::game::Ref;
use super::puppet::Puppet;
use super::doors::{Doors, Other};
use super::skeleton::{self, Film};
use super::vehicle::RemoteVehicle;
use super::{TEST_MODEL, controls, game, joaat, recorder, signals, vehicle_look, vehicle_wear};
use macca_sync::{
    EntityMessage, Header, KIND_PED, KIND_VEHICLE, NO_SLOT, NetId, PedPose, VehicleLook, VehiclePose, VehicleWear, angle_from_radians, cm_per_second,
    heading_from_radians, heading_to_radians,
};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// L'heure de scène du serveur, estimée maintenant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneTime {
    pub tick: u32,
    pub offset_us: u16,
    pub hz: u32,
}

impl SceneTime {
    fn ms(self) -> u64 {
        scene_ms(self.tick, self.offset_us, self.hz)
    }
}

fn scene_ms(tick: u32, offset_us: u16, hz: u32) -> u64 {
    u64::from(tick) * 1000 / u64::from(hz.max(1)) + u64::from(offset_us) / 1000
}

/// Ce que le jeu donne au pont : la table des poses de la liaison et l'horloge commune.
pub trait Network: Send {
    /// Les poses de personnage de la case `slot` si `netid` la tient, de la plus ancienne à la plus récente.
    fn remote(&self, slot: u16, netid: NetId, out: &mut Vec<PedPose>);
    fn write_local(&self, pose: &PedPose);
    /// Après le « Retirer » : `macca-net` peut redonner la case.
    fn release(&self, slot: u16, netid: NetId);
    /// `None` tant que l'horloge n'est pas réglée.
    fn scene_time(&self) -> Option<SceneTime>;
    /// Faux si rien n'est parti (lien occupé) : réessayer.
    fn send_ped_model(&self, model: u64) -> bool;
    /// Les poses de véhicule de la case `slot` si `netid` la tient, de la plus ancienne à la plus récente.
    fn remote_vehicles(&self, slot: u16, netid: NetId, out: &mut Vec<VehiclePose>);
    /// La pose du véhicule que je simule.
    fn write_local_vehicle(&self, pose: &VehiclePose);
    /// Je ne simule plus de véhicule : sa case se vide.
    fn clear_local_vehicle(&self);
    /// Ma place au serveur (`EntityMessage::Drive`) ; faux si rien n'est parti.
    fn send_drive(&self, vehicle: NetId, model: u64, seat: i8, pose: macca_sync::Pose) -> bool;
    /// Ma tenue et mon arme en main au serveur (`EntityMessage::Look`) ; faux si rien n'est parti.
    fn send_look(&self, outfit: u32, weapon: u32) -> bool;
    /// Mes pièces de vêtement au serveur (`EntityMessage::Clothes`) ; faux si rien n'est parti.
    fn send_clothes(&self, pieces: &[(u32, u32)]) -> bool;
    /// Un coup que je porte au personnage `ped` (`EntityMessage::Hit`) ; faux si rien n'est parti.
    fn send_hit(&self, ped: NetId, damage: u16, weapon: u32) -> bool;
    /// Un geste ponctuel (`EntityMessage::Act`) ; faux si rien n'est parti.
    fn send_act(&self, act: u8) -> bool;
    /// Un message d'entité quelconque (la population) ; faux si rien n'est parti.
    fn send_message(&self, m: &EntityMessage) -> bool;
    /// De quoi envoyer la pose de mon corps depuis le dessin, sans attendre le pont.
    fn body_sender(&self) -> skeleton::Post;
    /// La case locale `slot` de la population ; `None` : vidée.
    fn write_population(&self, slot: usize, pose: Option<&macca_sync::Pose>);
}

/// La population parle au réseau par lui.
struct NetLink<'a>(&'a dyn Network);

impl super::population::Link for NetLink<'_> {
    fn send(&self, m: &EntityMessage) -> bool {
        self.0.send_message(m)
    }

    fn write(&self, slot: usize, pose: Option<&macca_sync::Pose>) {
        self.0.write_population(slot, pose);
    }
}

/// Le véhicule que je simule : son NetId, son mandat, la séquence de ses poses, et le véhicule du jeu qu'il est.
struct MyVehicle {
    netid: NetId,
    epoch: u32,
    sequence: u32,
    local: Ref,
    /// Ses signaux (feux, klaxon…) et leur dernière lecture.
    signals: (u16, u64),
}

/// Une création de véhicule redemandée au plus souvent que ça, faute de réponse.
const DRIVE_RETRY_MS: u64 = 3000;

struct Remote {
    netid: NetId,
    puppet: Puppet,
    /// Heure de scène en ms.
    poses: VecDeque<Pose>,
    /// Celles de son corps, tant que je suis assez près de lui.
    bodies: Arc<Mutex<Film>>,
    delay: Delay,
    /// Ce qu'ont mis ses dernières poses à venir (ms) : le retard à prendre avant que son corps arrive.
    transits: VecDeque<u16>,
    last: Option<(u32, u32)>,
    /// Celle du « Créer », prise au premier tick (il faut la cadence).
    first: Option<PedPose>,
    /// Son modèle pas encore trouvé ici : son identité, la prochaine recherche, les essais restants (puis le modèle
    /// d'essai).
    unknown: Option<(u64, u64, u8)>,
    /// Les armes données à sa marionnette : lesquelles (le compte de `builds`).
    armed: u32,
    /// Sa marionnette a le modèle d'essai, faute du sien : un autre squelette, sans la pose de son corps.
    substitute: bool,
    /// Ce que les portes et les explosions savent d'elle, d'un passage à l'autre.
    seen: Option<Other>,
}

const TRANSITS_MAX: usize = 60;
/// Une pose du corps part toutes les 33 ms, et se montre un peu après l'animation qui la prend.
const BODY_EVERY_MS: u64 = 50;

/// Un modèle inconnu est recherché de nouveau toutes les MODEL_RETRY_MS (le registre se relit à part en 0,4 s).
const MODEL_RETRY_MS: u64 = 500;
const MODEL_TRIES: u8 = 6;

struct State {
    net: Box<dyn Network>,
    /// Mon personnage : NetId et mandat (l'accueil).
    me: Option<(NetId, u32)>,
    sequence: u32,
    /// Le modèle de mon personnage dit au serveur, et quand il a été relu.
    model_sent: Option<u64>,
    model_read_ms: u64,
    remotes: HashMap<u16, Remote>,
    start: Instant,
    scratch: Vec<PedPose>,
    /// Les véhicules des autres, par case.
    vehicles: HashMap<u16, RemoteVehicle>,
    vehicle_scratch: Vec<VehiclePose>,
    /// Le véhicule que je simule ; ceux que j'ai conduits (leur `Create`, quand je les quitte, ne fait pas de copie chez
    /// moi : le vrai est là) ; ma place dite au serveur, et quand.
    my_vehicle: Option<MyVehicle>,
    mine: HashMap<NetId, Ref>,
    seat_sent: Option<((NetId, i8), u64)>,
    /// La place de chaque personnage, par son NetId (`Seat`).
    seats: HashMap<NetId, (NetId, i8)>,
    /// La tenue et l'arme en main de chaque personnage, par son NetId (`Look`) : à appliquer aux marionnettes.
    looks: HashMap<NetId, (u32, u32)>,
    /// L'apparence de chaque véhicule d'un autre (`VehicleLook`) ; celle du mien dite au serveur, et quand elle a été relue.
    car_looks: HashMap<NetId, VehicleLook>,
    car_look_sent: Option<(NetId, VehicleLook)>,
    car_look_ms: u64,
    /// De même, leur état (`VehicleWear`).
    car_wears: HashMap<NetId, VehicleWear>,
    car_wear_sent: Option<(NetId, VehicleWear)>,
    car_wear_ms: u64,
    /// Le véhicule que je viens de quitter, suivi jusqu'à cette heure.
    left: Option<(NetId, Ref, u64)>,
    /// Les pièces de vêtement de chaque personnage, par son NetId (`Clothes`).
    clothes: HashMap<NetId, macca_sync::Pieces>,
    /// Ma tenue et mon arme dites au serveur, et quand elles ont été relues ; le bit du tir tenu jusque-là.
    look_sent: Option<(u32, u32)>,
    look_read_ms: u64,
    weapon_read_ms: u64,
    shoot_until_ms: u64,
    /// L'heure du moteur à mon dernier tir.
    last_shot: Option<u32>,
    /// Mon coup de mêlée en cours (sa tâche, sa clé) ; ceux des autres, reçus.
    strike: Option<(u64, u32)>,
    strikes: Vec<(NetId, NetId, u32)>,
    /// Le véhicule où je monte, et la place.
    entering: Option<(Ref, i8)>,
    spared: super::spared::Spared,
    /// Mes pièces de vêtement dites au serveur.
    clothes_sent: Option<Vec<(u32, u32)>>,
    /// Les objets tenus : par personnage, et les miens tels que dits (heure locale de la dernière lecture).
    held: HashMap<NetId, macca_sync::Held>,
    /// Leurs armes telles qu'elles sont montées, par os (0 : en main), et combien de fois elles ont changé.
    builds: HashMap<NetId, (u32, HashMap<u32, macca_sync::WeaponBuild>)>,
    doors: Doors,
    /// Les explosions déjà dites (leur heure) ; celles des autres, à leur heure ; ce que je lance, ce qu'ils lancent.
    blasts_ms: u64,
    /// Le véhicule sur lequel je suis debout, tel que dit ; celui de chacun des autres.
    aboard: NetId,
    /// La dernière fois que je l'ai touché.
    aboard_ms: u64,
    aboards: HashMap<NetId, NetId>,
    /// Mes répliques déjà dites aux autres (leur heure).
    speech_ms: u64,
    blasts: Vec<(u64, NetId, super::blasts::Blast)>,
    panes: super::glass::Panes,
    /// Les personnages qui sont ceux d'un joueur.
    players: std::collections::HashSet<NetId>,
    throw: super::flights::Teller,
    flights: HashMap<NetId, super::flights::Flight>,
    /// Les objets du décor déplacés.
    loose: super::loose::Loose,
    /// Les passants dont le corps part aussi, jusqu'à quand ; et le prochain choix.
    lent: (Vec<(Ref, NetId, u64)>, u64),
    held_sent: macca_sync::Held,
    /// Mes armes telles que je les ai dites, par os (`EntityMessage::Weapon`).
    builds_sent: HashMap<u32, macca_sync::WeaponBuild>,
    held_ms: u64,
    /// Je rechargeais à l'image d'avant.
    reloading: bool,
    phone: super::phone::Teller,
    clip: super::clips::Teller,
    /// Les personnages et les véhicules de mon jeu que je partage.
    population: super::population::Population,
    /// Le point que je vise, dit au serveur, et quand ; celui de chaque personnage, par son NetId, et quand il est
    /// arrivé (heure locale).
    aim_sent: Option<([f32; 3], u64)>,
    aims: HashMap<NetId, ([f32; 3], u64)>,
    /// Le dernier rayon de visée (heure locale) : un au plus toutes les AIM_EVERY_MS.
    aim_ray_ms: u64,
    /// Le dernier regard lu.
    gaze_ms: u64,
    /// L'écart des marionnettes à leur pose depuis le dernier relevé (début, somme, pire, mesures, remises en place d'avant).
    gaps: (u64, f32, f32, u32, u32),
    /// Des coups reçus, pas encore portés : la cible ou le tireur simplifiés par le jeu (leur santé le fermerait).
    hits: Vec<PendingHit>,
}

struct PendingHit {
    ped: NetId,
    from: NetId,
    damage: u16,
    weapon: u32,
    /// Heure locale d'arrivée.
    since_ms: u64,
}

/// Un coup attend que sa cible soit complète au plus HIT_WAIT_MS ; mortel, DEADLY_WAIT_MS (elle est dite morte d'ici là).
const HIT_WAIT_MS: u64 = 10_000;
const DEADLY_WAIT_MS: u64 = 120_000;

/// Le point visé : redit au plus toutes les AIM_EVERY_MS s'il bouge de plus de AIM_MOVE_M, toutes les AIM_STILL_MS
/// sinon ; chez les autres, oublié après AIM_FRESH_MS.
const AIM_EVERY_MS: u64 = 100;
const HELD_EVERY_MS: u64 = 100;
/// Un véhicule n'a pas de pont plus loin que ça de son centre.
const ABOARD_M: f32 = 40.0;
/// Le temps qu'un pied peut décoller d'un véhicule sans l'avoir quitté.
const STEP_OFF_MS: u64 = 500;
/// Une explosion reçue attend que sa marionnette en soit au même moment.
const BLAST_WAIT_MS: u64 = 60;
/// Celle d'une voiture a lieu dedans.
const CAR_BLAST_M: f32 = 3.0;
const AIM_STILL_MS: u64 = 1000;
const AIM_MOVE_M: f32 = 0.25;
const AIM_FRESH_MS: u64 = 1000;
/// Le regard : lu toutes les GAZE_EVERY_MS, redit toutes les GAZE_STILL_MS s'il ne bouge pas, oublié chez les autres après
/// GAZE_FRESH_MS.
const GAZE_EVERY_MS: u64 = 250;
const GAZE_STILL_MS: u64 = 3000;
const GAZE_FRESH_MS: u64 = 7000;
/// `MACCA_AIM_PROBE=1` : sans viser, le rayon de visée fait et noté toutes les AIM_PROBE_MS (essai sans joueur).
const AIM_PROBE_MS: u64 = 2000;

fn aim_probe() -> bool {
    static PROBE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *PROBE.get_or_init(|| std::env::var_os("MACCA_AIM_PROBE").is_some())
}

/// Relire le modèle de mon personnage au plus souvent que ça ; ma tenue et mon arme en main aussi.
const MODEL_CHECK_MS: u64 = 1000;
const LOOK_CHECK_MS: u64 = 500;
const WEAPON_CHECK_MS: u64 = 100;
/// La pose de mon corps part quand un autre joueur est à moins de ça (le serveur ne la relaie qu'à 30 m par défaut).
const BODY_NEAR_M: f32 = 40.0;
const CAR_LOOK_MS: u64 = 1000;
const CAR_WEAR_MS: u64 = 300;
const LEFT_MS: u64 = 8000;
/// Ma balle arrive, et le pneu se dégonfle, un peu après mon tir.
const HIT_AFTER_MS: u64 = 1000;
/// Après mon dernier tir, la santé des passants est relue à chaque image pendant ce temps ; sinon une image sur HURT_EVERY.
const THREAT_MS: u64 = 2000;
const HURT_EVERY: u32 = 5;
/// Le relevé de l'écart des marionnettes au journal.
const GAPS_MS: u64 = 15_000;
/// Un tir se voit sur une image ; tenu ce temps dans mes poses, il passe le relais (qui n'en garde pas toutes).
const SHOT_HELD_MS: u64 = 150;
/// Un joueur immobile n'est relayé qu'une fois par seconde : quand il repart, sa pose
/// immobile est reprise juste avant la nouvelle, sinon le départ s'étalerait sur la seconde d'écart.
const STILL_GAP_MS: u64 = 150;
const STILL_EDGE_MS: u64 = 50;

static STATE: Mutex<Option<State>> = Mutex::new(None);
/// À part : la couche y dépose pendant que le tick tient l'état.
static INBOX: Mutex<Vec<EntityMessage>> = Mutex::new(Vec::new());

/// Au lancement de la liaison (Mode Multiplayer).
pub fn attach(net: Box<dyn Network>) {
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = Some(State {
        net,
        me: None,
        sequence: 0,
        model_sent: None,
        model_read_ms: 0,
        remotes: HashMap::new(),
        start: Instant::now(),
        scratch: Vec::new(),
        vehicles: HashMap::new(),
        vehicle_scratch: Vec::new(),
        my_vehicle: None,
        mine: HashMap::new(),
        seat_sent: None,
        seats: HashMap::new(),
        looks: HashMap::new(),
        car_looks: HashMap::new(),
        car_look_sent: None,
        car_look_ms: 0,
        car_wears: HashMap::new(),
        car_wear_sent: None,
        car_wear_ms: 0,
        left: None,
        look_sent: None,
        look_read_ms: 0,
        weapon_read_ms: 0,
        shoot_until_ms: 0,
        last_shot: None,
        strike: None,
        strikes: Vec::new(),
        entering: None,
        spared: Default::default(),
        clothes: HashMap::new(),
        clothes_sent: None,
        held: HashMap::new(),
        builds: HashMap::new(),
        doors: Doors::default(),
        blasts_ms: 0,
        speech_ms: 0,
        aboard: NetId::NONE,
        aboard_ms: 0,
        aboards: HashMap::new(),
        blasts: Vec::new(),
        panes: super::glass::Panes::default(),
        players: Default::default(),
        throw: super::flights::Teller::new(),
        flights: HashMap::new(),
        loose: Default::default(),
        lent: Default::default(),
        held_sent: macca_sync::Held::default(),
        builds_sent: HashMap::new(),
        held_ms: 0,
        reloading: false,
        phone: Default::default(),
        clip: Default::default(),
        population: super::population::Population::default(),
        aim_sent: None,
        aim_ray_ms: 0,
        gaze_ms: 0,
        gaps: (0, 0.0, 0.0, 0, 0),
        hits: Vec::new(),
        aims: HashMap::new(),
    });
    crate::script::every_turn(tick);
}

/// Une marionnette d'un autre joueur (pour le banc).
pub fn any_puppet() -> Option<Ref> {
    STATE.try_lock().ok()?.as_ref()?.remotes.values().find_map(|r| r.puppet.entity())
}

/// La charge d'un `Message::Entity`, reçue par la couche.
pub fn entity_message(payload: &[u8]) {
    match EntityMessage::from_bytes(payload) {
        Ok(m) => INBOX.lock().unwrap_or_else(|e| e.into_inner()).push(m),
        Err(e) => tracing::warn!(target: "macca_bridge", "marionnettes : message d'entité illisible ({e:?})"),
    }
}

fn tick() {
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    static COST: super::cost::Meter = super::cost::Meter::new("réseau");
    static FRAME: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    if !super::once_per_frame(&LAST) {
        return;
    }
    let _pass = COST.pass();
    let frame = FRAME.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let cost = super::cost::section("messages reçus");
    let inbox = std::mem::take(&mut *INBOX.lock().unwrap_or_else(|e| e.into_inner()));
    let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(s) = guard.as_mut() else { return };
    for m in inbox {
        let _part = super::cost::section(match m {
            EntityMessage::Remove { .. } => "· départs",
            EntityMessage::Create { .. } => "· arrivées",
            _ => "· autres messages",
        });
        s.apply(m);
    }
    {
        let _part = super::cost::section("· ôtés du jeu");
        super::one_leaves();
    }
    s.apply_hits();
    let Some(now) = s.net.scene_time() else { return };
    skeleton::set_clock(now.ms());
    let local_ms = s.start.elapsed().as_millis() as u64;
    s.apply_strikes(local_ms);
    drop(cost);
    {
        let _c = super::cost::section("ma pose");
        s.publish(now, local_ms);
    }
    {
        let _c = super::cost::section("mon véhicule");
        s.drive(now, local_ms);
    }
    let my_weapon = s.look_sent.map_or(0, |(_, weapon)| weapon);
    let driving = s.my_vehicle.as_ref().map(|m| m.netid);
    let State { net, remotes, scratch, vehicles, vehicle_scratch, mine, seats, looks, clothes, held, builds, doors, blasts, panes, players, shoot_until_ms, flights, loose, lent, aboards, population, aims, car_looks, car_wears, gaps, .. } = s;
    let me = game::player_ped();
    // Le conducteur de chaque copie : la marionnette assise à son volant (place −1).
    let drivers: HashMap<NetId, (Ref, Option<u64>)> = seats
        .iter()
        .filter(|(_, place)| place.1 == -1)
        .filter_map(|(ped, place)| {
            let r = remotes.values().find(|r| r.netid == *ped)?;
            Some((place.0, (r.puppet.entity()?, players.contains(ped).then(|| r.delay.now()))))
        })
        .collect();
    let cost = super::cost::section("véhicules des autres");
    let here = me.and_then(game::coords).unwrap_or_default();
    for (&slot, v) in vehicles.iter_mut() {
        vehicle_scratch.clear();
        if driving == Some(v.netid) {
            v.hold();
            continue;
        }
        net.remote_vehicles(slot, v.netid, vehicle_scratch);
        for p in vehicle_scratch.iter() {
            v.take(p, scene_ms(p.header.tick, p.header.offset_us, now.hz));
        }
        if let Some(look) = car_looks.get(&v.netid) {
            v.set_look(look);
        }
        if let Some(wear) = car_wears.get(&v.netid) {
            v.set_wear(wear);
        }
        let driver = drivers.get(&v.netid).copied();
        // Celle d'un joueur a le retard de son corps : devinée au-delà, elle sortait des virages, et ses mains quittaient le
        // volant.
        let by = driver.and_then(|d| d.1);
        let shown = now.ms().saturating_sub(v.delay.towards(by, local_ms));
        v.update(shown, driver.map(|d| d.0));
        v.keep_driver(by.is_some(), here, local_ms);
        if let Some((tyres, windows)) = me.filter(|_| local_ms < *shoot_until_ms + HIT_AFTER_MS).and_then(|m| v.hit_by(m, local_ms)) {
            net.send_message(&EntityMessage::VehicleHit { vehicle: v.netid, tyres, windows });
            tracing::info!(target: "macca_bridge", "véhicules : mes balles cassent sur {:?} : pneus {tyres:#b}, vitres {windows:#b}, dit au serveur", v.netid);
        }
    }
    drop(cost);
    let cost = super::cost::section("marionnettes");
    give_turn(remotes);
    let taken = me.and_then(game::place_taken);
    let threat = local_ms < *shoot_until_ms + THREAT_MS || me.is_some_and(|m| game::vehicle_of(m).is_some() || game::melee_action(m));
    let mut others: Vec<Other> = Vec::new();
    for (&slot, r) in remotes.iter_mut() {
        if let Some((model, at, tries)) = r.unknown {
            if local_ms < at {
                continue;
            }
            match crate::models::joaat_of(model) {
                Some(j) => (r.puppet, r.unknown) = (Puppet::new(j), None),
                None if tries == 0 => {
                    tracing::warn!(target: "macca_bridge", "marionnettes : {:?}, modèle {model:#x} inconnu ici : le modèle d'essai", r.netid);
                    (r.unknown, r.substitute) = (None, true);
                }
                None => {
                    r.unknown = Some((model, local_ms + MODEL_RETRY_MS, tries - 1));
                    continue;
                }
            }
        }
        // Un joueur à chaque image ; un passant lointain une sur deux ou trois, ses poses gardées.
        let person = players.contains(&r.netid);
        let every = if person { 1 } else { r.poses.back().map_or(1, |p| every_nth(driver::flat_distance(p.position, here))) };
        if !(frame + u32::from(slot)).is_multiple_of(every) {
            scratch.clear();
            net.remote(slot, r.netid, scratch);
            for p in scratch.iter() {
                r.take(p, now.hz);
            }
            others.extend(r.seen.filter(|o| r.puppet.entity() == Some(o.puppet)));
            continue;
        }
        // Sa place : dans un de mes véhicules (le vrai) ou dans la copie de celui d'un autre, quand elle est là.
        let seat = seats.get(&r.netid).and_then(|&(vehicle, seat)| {
            let local = mine.get(&vehicle).copied().or_else(|| vehicles.values().find(|v| v.netid == vehicle).and_then(RemoteVehicle::entity));
            local.map(|v| (v, seat))
        });
        r.puppet.sit(seat);
        let under = aboards.get(&r.netid).and_then(|id| {
            mine.get(id).copied().or_else(|| vehicles.values().find(|v| v.netid == *id).and_then(RemoteVehicle::entity)).or_else(|| population.entity_of(*id))
        });
        r.puppet.stand_on(under.filter(|_| seat.is_none() && !r.puppet.boards()));
        r.puppet.contest(taken);
        if let Some(&(outfit, weapon)) = looks.get(&r.netid) {
            r.puppet.set_look(outfit, weapon);
        }
        // À chaque changement seulement, celle qu'il tient en dernier : une arme sortie du dos y laisse son ancien montage.
        if let Some((version, all)) = builds.get(&r.netid).filter(|(version, _)| *version != r.armed) {
            r.armed = *version;
            all.iter().filter(|(bone, _)| **bone != 0).chain(all.get_key_value(&0)).for_each(|(&bone, &build)| r.puppet.set_build(bone, build));
        }
        if let Some(&held) = held.get(&r.netid) {
            r.puppet.set_held(held);
        }
        if let Some(pieces) = clothes.get(&r.netid) {
            r.puppet.set_clothes(pieces.as_slice());
        }
        let part = super::cost::section("· leurs poses");
        let late = skeleton::lateness(&r.bodies).or_else(|| r.lateness().filter(|_| person));
        let shown = now.ms().saturating_sub(r.delay.ms(late, local_ms));
        let newest = r.poses.back().map(|p| p.time_ms);
        scratch.clear();
        net.remote(slot, r.netid, scratch);
        if let Some(p) = r.first.take() {
            r.take(&p, now.hz);
        }
        for p in scratch.iter() {
            r.take(p, now.hz);
        }
        if let Some(p) = r.poses.back().filter(|p| newest.is_some_and(|n| n != p.time_ms)) {
            r.transits.push_back(now.ms().saturating_sub(p.time_ms).min(1000) as u16);
            if r.transits.len() > TRANSITS_MAX {
                r.transits.pop_front();
            }
        }
        while r.poses.len() > 2 && r.poses[1].time_ms < shown {
            r.poses.pop_front();
        }
        if let Some(wanted) = interpolate(r.poses.make_contiguous(), shown) {
            let fresh = if wanted.flags & macca_sync::flags::AIM != 0 { AIM_FRESH_MS } else { GAZE_FRESH_MS };
            r.puppet.set_aim(aims.get(&r.netid).filter(|(_, at)| local_ms < at + fresh).map(|&(point, _)| point));
            r.puppet.set_pace(driver::pace(r.poses.make_contiguous(), shown));
            drop(part);
            let part = super::cost::section("· leur conduite");
            r.puppet.update(&wanted, local_ms);
            drop(part);
            let part = super::cost::section("· leur corps");
            if !r.substitute {
                r.puppet.set_body(&r.bodies, shown);
            }
            drop(part);
            let _part = super::cost::section("· relevés d'essai");
            // Un passant est où le dit sa pose, à quelques centimètres : une native de moins pour chacun.
            if let Some((puppet, at)) = r.puppet.entity().and_then(|e| Some((e, if person { game::coords(e)? } else { wanted.position }))) {
                let other = Other { id: r.netid, puppet, at, shown_ms: shown };
                r.seen = Some(other);
                others.push(other);
            }
            trace(shown, slot, &wanted, &r.puppet);
            if others.len() == 1 {
                super::mirror::record(r.puppet.entity());
            }
            if let Some(gap) = r.puppet.take_gap() {
                (gaps.1, gaps.2, gaps.3) = (gaps.1 + gap, gaps.2.max(gap), gaps.3 + 1);
            }
        }
        let _part = super::cost::section("· leurs coups reçus");
        // La santé d'un passant, quand rien ne vient de moi : une image sur HURT_EVERY.
        if !person && !threat && !(frame / every + u32::from(slot)).is_multiple_of(HURT_EVERY) {
            continue;
        }
        if let Some(damage) = r.puppet.hurt(me, local_ms)
            && net.send_hit(r.netid, damage, my_weapon)
        {
            tracing::info!(target: "macca_bridge", "marionnettes : je touche {:?} : {damage} points", r.netid);
        }
    }
    drop(cost);
    let cost = super::cost::section("portes, explosions, lancers");
    // Les portes : celles que je pousse, dites à ceux qui me voient ; les leurs, menées comme chez eux.
    if let Some(at) = me.filter(|_| !others.is_empty()).and_then(game::coords) {
        for (door, ratio) in doors.tell(at, &others, now.ms()) {
            net.send_message(&EntityMessage::Door { ped: NetId::NONE, door, time_ms: now.ms() as u32, ratio });
        }
    }
    doors.follow(&others);
    panes.follow(local_ms);
    blasts.retain(|&(arrived, ped, b)| {
        let by = others.iter().find(|o| o.id == ped);
        let due = local_ms >= arrived + BLAST_WAIT_MS;
        if due {
            super::blasts::replay(by.map(|o| o.puppet), b.kind, b.at, b.power);
            // Ce qui vient d'exploser ne vole plus.
            if flights.get(&ped).is_some_and(|f| f.near(b.at)) {
                flights.remove(&ped).iter_mut().for_each(super::flights::Flight::remove);
            }
        }
        !due
    });
    flights.retain(|ped, f| match others.iter().find(|o| o.id == *ped) {
        Some(by) => f.update(by.shown_ms),
        None => {
            f.remove();
            false
        }
    });
    if me.is_some() {
        loose.follow(here, &mut PuppetHands { remotes, others: &others, shown: now.ms().saturating_sub(super::driver::DISPLAY_DELAY_MS) }, local_ms);
    }
    if let (Some(me), Some(first)) = (me, others.first()) {
        super::doors::note(me, Some(first.puppet));
        super::mirror::arm_me(me, local_ms);
        super::speech::bench(me, local_ms);
        if let Some(v) = vehicles.values().filter(|v| !mine.contains_key(&v.netid)).find_map(RemoteVehicle::entity) {
            aboard_bench(me, v, &others.iter().map(|o| o.puppet).collect::<Vec<_>>(), local_ms);
        }
    }
    drop(cost);
    let _c = super::cost::section("population");
    if local_ms >= gaps.0 + GAPS_MS {
        let placed = remotes.values().map(|r| r.puppet.given().0).sum::<u32>();
        if gaps.3 > 0 {
            let delay = remotes.values().map(|r| r.delay.now()).max().unwrap_or(0);
            tracing::info!(target: "macca_bridge", "marionnettes : écart à leur joueur {:.2} m en moyenne, {:.2} au plus, {} remises en place, montrées avec {delay} ms de retard", gaps.1 / gaps.3 as f32, gaps.2, placed.saturating_sub(gaps.4));
        }
        *gaps = (local_ms, 0.0, 0.0, 0, placed);
        if let Some((part, furthest)) = skeleton::report_waits() {
            tracing::info!(target: "macca_bridge", "marionnettes : {:.1} % des poses du corps prolongées faute de la suivante, de {furthest} ms au plus", part * 100.0);
        }
        if let Some((n, us, median, kept)) = skeleton::report() {
            tracing::info!(target: "macca_bridge", "marionnettes : {n} poses du corps mises en {:.0} s, {us:.0} µs chacune en moyenne, {median} µs pour une sur deux ; {kept} gardées au dessin", GAPS_MS as f32 / 1000.0);
        }
    }
    // La population : partagée quand d'autres sont dans les parages (leurs marionnettes ; un passant d'un autre joueur
    // n'est là que si ce joueur est près de moi).
    let Some(me) = me else { return };
    let person = |id: NetId| players.contains(&id);
    let seen_by: Vec<[f32; 3]> = remotes.values().filter_map(|r| r.poses.back().map(|p| p.position)).collect();
    let mut exclude: Vec<Ref> = remotes.values().filter_map(|r| r.puppet.entity()).collect();
    exclude.extend(vehicles.values().filter_map(RemoteVehicle::entity));
    exclude.extend(mine.values().copied());
    exclude.extend(super::leaving());
    let netid_of_vehicle = |v: Ref| -> Option<NetId> {
        mine.iter().find(|&(_, &l)| l == v).map(|(&id, _)| id).or_else(|| vehicles.values().find(|o| o.entity() == Some(v)).map(|o| o.netid))
    };
    let inside = game::vehicle_of(me);
    population.update(&NetLink(&**net), me, &seen_by, &exclude, &netid_of_vehicle, inside, (now.tick, now.offset_us), local_ms);
    if local_ms >= lent.1 {
        lent.1 = local_ms + LEND_EVERY_MS;
        // Autour de moi et des autres joueurs : c'est peut-être l'un d'eux qui frappe un de mes passants.
        let spots: Vec<[f32; 3]> = std::iter::once(here).chain(remotes.values().filter(|r| person(r.netid)).filter_map(|r| r.poses.back().map(|p| p.position))).collect();
        lend(&mut lent.0, population, me, &spots, local_ms);
    }
}

/// Le corps d'un passant part comme le mien quand il se bat, tombe ou que je le tiens, et encore LEND_MS après ; à cette distance d'un joueur.
const LEND_EVERY_MS: u64 = 150;
const LEND_MS: u64 = 4000;
const LEND_M: f32 = 18.0;
const HANDS_ON_M: f32 = 2.0;

fn lend(lent: &mut Vec<(Ref, NetId, u64)>, population: &super::population::Population, me: Ref, spots: &[[f32; 3]], now_ms: u64) {
    let around = population.around(spots, LEND_M);
    let fighting = game::melee_action(me);
    let close = if fighting { population.around(&spots[..1], HANDS_ON_M) } else { Vec::new() };
    for &(e, id) in around.iter().take(12) {
        if close.iter().any(|c| c.0 == e) || game::fallen(e) || game::melee_action(e) || game::attached_to(e) == Some(me) {
            lent.retain(|l| l.0 != e);
            lent.push((e, id, now_ms + LEND_MS));
        }
    }
    lent.retain(|l| now_ms < l.2 && around.iter().any(|a| a.0 == l.0));
    // Les derniers à bouger d'abord.
    lent.sort_by_key(|l| std::cmp::Reverse(l.2));
    static TOLD: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    if TOLD.swap(lent.len(), std::sync::atomic::Ordering::Relaxed) != lent.len() {
        tracing::info!(target: "macca_bridge", "population : {} corps de passants partent avec le mien", lent.len().min(skeleton::GUESTS));
    }
    for which in 0..skeleton::GUESTS {
        let guest = lent.get(which);
        skeleton::lend(which as u32, guest.map(|g| g.0), guest.map_or(NetId::NONE, |g| g.1));
    }
}

/// `MACCA_PUPPET_TRACE=<fichier>` : à chaque passage, la pose voulue de chaque marionnette du réseau et ce qu'elle fait.
fn trace(shown: u64, slot: u16, wanted: &Pose, puppet: &Puppet) {
    type Out = Mutex<(std::io::BufWriter<std::fs::File>, u64)>;
    static OUT: std::sync::OnceLock<Option<Out>> = std::sync::OnceLock::new();
    let out = OUT.get_or_init(|| std::env::var("MACCA_PUPPET_TRACE").ok().and_then(|p| std::fs::File::create(p.trim()).ok()).map(|f| Mutex::new((std::io::BufWriter::new(f), 0))));
    let Some(out) = out.as_ref() else { return };
    let Some(line) = puppet.trace() else { return };
    let mut out = out.lock().unwrap_or_else(|e| e.into_inner());
    let p = wanted.position;
    let _ = std::io::Write::write_fmt(&mut out.0, format_args!("{shown}\t{slot}\t{:.3}\t{:.3}\t{:.3}\t{:.2}\t{}\t{line}\n", p[0], p[1], p[2], driver::ground_speed(wanted.velocity), wanted.flags));
    if shown >= out.1 + 1000 {
        out.1 = shown;
        let _ = std::io::Write::flush(&mut out.0);
    }
}

/// `MACCA_ABOARD_BENCH=<droite;avant;haut>` ou `pont` (le plus grand plat dégagé de son dessus) : 6 s après l'arrivée du premier véhicule, je
/// suis posé sur lui, à cet endroit vu de lui ; toutes les 5 s, au journal, de combien la marionnette bouge par rapport à moi, vue du véhicule.
fn aboard_bench(me: Ref, v: Ref, puppets: &[Ref], now: u64) {
    static SETTING: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    static PLACE: Mutex<Option<[f32; 3]>> = Mutex::new(None);
    static STEP: Mutex<(u64, u64, Vec<[f32; 3]>)> = Mutex::new((0, 0, Vec::new()));
    let Some(setting) = SETTING.get_or_init(|| std::env::var("MACCA_ABOARD_BENCH").ok()) else { return };
    let (Some(at), Some(h)) = (game::coords(v), game::heading(v)) else { return };
    let mut place = PLACE.lock().unwrap_or_else(|e| e.into_inner());
    if place.is_none() {
        *place = if setting.trim() == "pont" { deck(v, at, h) } else { setting.split(';').filter_map(|x| x.trim().parse().ok()).collect::<Vec<f32>>().try_into().ok() };
        tracing::info!(target: "macca_bridge", "à bord : ma place vue de lui {place:.2?}");
    }
    let Some(by) = *place else { return };
    let mut step = STEP.lock().unwrap_or_else(|e| e.into_inner());
    if step.0 == 0 {
        (step.0, step.1) = (now, now + 6000);
    }
    let (sin, cos) = h.sin_cos();
    // Celle qui refait mes gestes est la plus près de moi ; l'autre tient la barre, parfois juste sous mes pieds.
    let far = |e: Ref| game::coords(e).zip(game::coords(me)).map_or(f32::MAX, |(a, b)| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>());
    let Some(&puppet) = puppets.iter().min_by(|a, b| far(**a).total_cmp(&far(**b))) else { return };
    let seen = |p: [f32; 3]| [(p[0] - at[0]) * cos + (p[1] - at[1]) * sin, (p[1] - at[1]) * cos - (p[0] - at[0]) * sin, p[2] - at[2]];
    if now >= step.1 {
        let Some(mine) = game::coords(me).map(seen) else { return };
        let fell = mine[2] < by[2] - 1.0 || (mine[0] - by[0]).hypot(mine[1] - by[1]) > 3.0;
        tracing::info!(target: "macca_bridge", "à bord : moi en {mine:.2?} vu de lui, debout dessus : {}, elle en {:.2?}", game::on_this_vehicle(me, v), game::coords(puppet).map(seen));
        if step.2.len() > 10 {
            let n = step.2.len() as f32;
            let mean = [0, 1, 2].map(|i| step.2.iter().map(|d| d[i]).sum::<f32>() / n);
            let worst = step.2.iter().map(|d| (0..3).map(|i| (d[i] - mean[i]).powi(2)).sum::<f32>().sqrt()).fold(0.0, f32::max);
            let spread = step.2.iter().map(|d| (0..3).map(|i| (d[i] - mean[i]).powi(2)).sum::<f32>().sqrt()).sum::<f32>() / n;
            tracing::info!(target: "macca_bridge", "à bord : elle est à {mean:.2?} de moi, à {:.1} cm près en moyenne, {:.1} au plus", spread * 100.0, worst * 100.0);
        }
        step.2.clear();
        if fell {
            // À la vitesse du véhicule, et rien ne blesse : un mort renaît ailleurs, et l'essai est perdu.
            game::set_proofs(me, u32::MAX);
            game::place(me, [at[0] + by[0] * cos - by[1] * sin, at[1] + by[1] * cos + by[0] * sin, at[2] + by[2]], h);
            game::set_velocity(me, game::velocity(v).unwrap_or_default());
        }
        step.1 = now + 5000;
    }
    // La tête de chacun : le corps montré, pas l'entité.
    let head = |e: Ref| game::bone(e, super::joaat("skel_head")).map(seen);
    if let (Some(a), Some(b)) = (head(me), head(puppet)) {
        step.2.push([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
    }
}

/// Le plat le plus dégagé du dessus d'un véhicule, vu de lui : des rayons du haut vers le bas, tous les 30 cm ; le plus loin d'une marche.
fn deck(v: Ref, at: [f32; 3], h: f32) -> Option<[f32; 3]> {
    const STEP: f32 = 0.3;
    const SIDE: i32 = 31;
    let (sin, cos) = h.sin_cos();
    let local = |k: i32| [(k % SIDE - SIDE / 2) as f32 * STEP, (k / SIDE - SIDE / 2) as f32 * STEP];
    let top: Vec<Option<f32>> = (0..SIDE * SIDE)
        .map(|k| {
            let [x, y] = local(k);
            let end = |z: f32| [at[0] + x * cos - y * sin, at[1] + y * cos + x * sin, at[2] + z];
            game::ray_hit_what(end(8.0), end(-2.0), [0; 2], 511).filter(|(_, e)| *e == v).map(|(p, _)| p[2] - at[2])
        })
        .collect();
    let flat = |k: i32, r: i32| {
        let (x, y) = (k % SIDE, k / SIDE);
        (-r..=r).all(|i| (-r..=r).all(|j| (0..SIDE).contains(&(x + i)) && (0..SIDE).contains(&(y + j)) && matches!((top[k as usize], top[((y + j) * SIDE + x + i) as usize]), (Some(a), Some(b)) if (a - b).abs() < 0.12)))
    };
    let room = |k: i32| (1..6).take_while(|&r| flat(k, r)).count();
    let best = (0..SIDE * SIDE).filter(|&k| room(k) > 0).max_by_key(|&k| room(k))?;
    let [x, y] = local(best);
    Some([x, y, top[best as usize]? + 1.05])
}

/// Les mains des marionnettes, pour les objets du décor.
struct PuppetHands<'a> {
    remotes: &'a mut HashMap<u16, Remote>,
    others: &'a [Other],
    shown: u64,
}

impl super::loose::Holders for PuppetHands<'_> {
    fn take(&mut self, by: NetId, model: u64) -> Option<Ref> {
        self.remotes.values_mut().find(|r| r.netid == by)?.puppet.give(model)
    }

    fn holds(&self, by: NetId, model: u64) -> bool {
        self.remotes.values().find(|r| r.netid == by).is_some_and(|r| r.puppet.holds(model))
    }

    fn shown(&self, by: NetId) -> u64 {
        self.others.iter().find(|o| o.id == by).map_or(self.shown, |o| o.shown_ms)
    }
}

/// Un passant à cette distance est suivi une image sur tant.
fn every_nth(away_m: f32) -> u32 {
    if away_m < 25.0 {
        1
    } else if away_m < 60.0 {
        2
    } else {
        3
    }
}

/// Les créations sont espacées : la plus proche du joueur naît d'abord (celle qu'il a devant lui n'attend pas derrière
/// une autre à 200 m). Sa position n'est lue que si une marionnette attend.
fn give_turn(remotes: &mut HashMap<u16, Remote>) {
    // Un modèle encore recherché ne prend le tour de personne.
    let waiting = |r: &Remote| r.puppet.waiting() && r.unknown.is_none();
    if !remotes.values().any(waiting) {
        return;
    }
    let Some(me) = game::player_ped().and_then(game::coords) else { return };
    let waiting = remotes
        .iter()
        .filter(|(_, r)| waiting(r))
        .filter_map(|(&slot, r)| Some((slot, r.poses.back().map(|p| p.position).or(r.first.map(|p| p.position))?)));
    let next = nearest(me, waiting);
    for (&slot, r) in remotes.iter_mut() {
        r.puppet.set_turn(Some(slot) == next);
    }
}

fn nearest(me: [f32; 3], candidates: impl Iterator<Item = (u16, [f32; 3])>) -> Option<u16> {
    let d2 = |p: [f32; 3]| (p[0] - me[0]).powi(2) + (p[1] - me[1]).powi(2) + (p[2] - me[2]).powi(2);
    candidates.min_by(|a, b| d2(a.1).total_cmp(&d2(b.1))).map(|(slot, _)| slot)
}

impl State {
    fn apply(&mut self, m: EntityMessage) {
        match m {
            EntityMessage::Welcome { netid, epoch } => {
                tracing::info!(target: "macca_bridge", "marionnettes : mon personnage est {netid:?}, mandat {epoch}");
                if self.me.is_none() {
                    // Avant l'arrivée des autres : leurs modèles se reconnaissent tout de suite.
                    crate::models::refresh();
                }
                if self.me.is_none_or(|(_, e)| e != epoch) {
                    self.sequence = 0;
                    self.population.reset(&NetLink(&*self.net));
                }
                self.me = Some((netid, epoch));
                self.model_sent = None;
                self.look_sent = None;
                (self.car_look_sent, self.car_wear_sent) = (None, None);
                (self.clothes_sent, self.held_sent) = (None, macca_sync::Held::default());
                self.builds_sent.clear();
            }
            EntityMessage::Create { netid, kind, model, slot, pose, .. } => {
                self.drop_netid(netid);
                if slot == NO_SLOT || self.me.is_some_and(|(id, _)| id == netid) {
                    return;
                }
                if kind == KIND_VEHICLE {
                    self.create_vehicle(netid, model, slot);
                    return;
                }
                if kind != KIND_PED {
                    self.net.release(slot, netid);
                    return;
                }
                if let Some(old) = self.remotes.remove(&slot) {
                    self.forget(slot, old);
                }
                // Pas encore dit par son joueur (0) : le modèle d'essai ; inconnu ici : recherché encore un peu.
                let known = if model == 0 { None } else { crate::models::joaat_of(model) };
                let unknown = (known.is_none() && model != 0).then_some((model, 0, MODEL_TRIES));
                let joaat = known.unwrap_or_else(|| joaat(TEST_MODEL));
                tracing::info!(target: "macca_bridge", "marionnettes : {netid:?} arrive (case {slot}, modèle {model:#x}, empreinte {joaat:#x}{})", if unknown.is_some() { ", recherché" } else { "" });
                let first = match pose {
                    macca_sync::Pose::Ped(p) => Some(p),
                    macca_sync::Pose::Vehicle(_) => None,
                };
                let puppet = Puppet::new(joaat);
                self.remotes.insert(slot, Remote { netid, puppet, poses: VecDeque::new(), bodies: skeleton::film_of(netid), delay: Delay::default(), transits: VecDeque::new(), last: None, first, unknown, armed: 0, substitute: false, seen: None });
            }
            EntityMessage::Remove { netid } => self.drop_netid(netid),
            EntityMessage::Seat { ped, vehicle, seat } => {
                if self.me.is_some_and(|(id, _)| id == ped) {
                    // La place que j'ai prise à un autre ne m'est pas donnée : il a résisté, ou il est parti.
                    if let Some(me) = game::player_ped().filter(|_| seat == -3)
                        && game::vehicle_of(me).is_some_and(|v| self.vehicle_of(vehicle) == Some(v))
                    {
                        tracing::info!(target: "macca_bridge", "véhicules : ma place dans {vehicle:?} est refusée, je redescends");
                        game::leave_vehicle(me);
                    }
                    return;
                }
                if seat == -3 || vehicle.is_none() {
                    self.seats.remove(&ped);
                } else {
                    self.seats.insert(ped, (vehicle, seat));
                }
            }
            EntityMessage::Driving { .. } if self.population_vehicle(m) => {}
            EntityMessage::Driving { vehicle, epoch } => {
                let Some(local) = game::player_ped().and_then(game::vehicle_of) else {
                    tracing::warn!(target: "macca_bridge", "véhicules : le serveur me donne {vehicle:?}, mais je ne suis plus dans un véhicule");
                    return;
                };
                // Le même mandat redit (ma place confirmée) : la séquence continue, sinon mes poses seraient jetées.
                let same = self.my_vehicle.as_ref().filter(|m| m.netid == vehicle && m.epoch == epoch && m.local == local);
                let sequence = same.map_or(0, |m| m.sequence);
                if same.is_none() {
                    tracing::info!(target: "macca_bridge", "véhicules : je simule {vehicle:?} (mandat {epoch})");
                }
                self.mine.insert(vehicle, local);
                for copy in self.vehicles.values_mut().filter(|v| v.netid == vehicle) {
                    copy.keep();
                }
                self.my_vehicle = Some(MyVehicle { netid: vehicle, epoch, sequence, local, signals: (0, 0) });
            }
            EntityMessage::Look { ped, outfit, weapon } => {
                if self.looks.insert(ped, (outfit, weapon)) != Some((outfit, weapon)) {
                    tracing::info!(target: "macca_bridge", "marionnettes : {ped:?} : tenue {outfit:#x}, arme {weapon:#x}");
                }
            }
            EntityMessage::VehicleLook { vehicle, look } => {
                if self.car_looks.insert(vehicle, look) != Some(look) {
                    tracing::info!(target: "macca_bridge", "véhicules : {vehicle:?} : tirage {:#x}, saleté {}", look.seed, look.dirt);
                }
            }
            EntityMessage::VehicleWear { vehicle, wear } => {
                if self.car_wears.insert(vehicle, wear) != Some(wear) {
                    tracing::debug!(target: "macca_bridge", "véhicules : {vehicle:?} : {wear:?}");
                }
            }
            EntityMessage::Aim { ped, point } => {
                self.aims.insert(ped, (point, self.start.elapsed().as_millis() as u64));
            }
            EntityMessage::Strike { ped, target, key } => self.strikes.push((ped, target, key)),
            EntityMessage::Board { ped, vehicle, seat } => {
                let local_ms = self.start.elapsed().as_millis() as u64;
                // Ma place : le jeu joue la lutte à la portière, et me propose de résister. Sinon son corps copié y monte (`Aboard`).
                let mine = game::player_ped().and_then(game::place_taken);
                if let Some(v) = self.vehicle_of(vehicle).filter(|&v| mine == Some((v, seat)))
                    && let Some(r) = self.remotes.values_mut().find(|r| r.netid == ped)
                {
                    r.puppet.board(v, seat, local_ms);
                }
            }
            // Rangée dès son arrivée (`skeleton::arrived`), jamais par ici.
            EntityMessage::Body { .. } => {}
            EntityMessage::Clip { ped, clip } => {
                let local_ms = self.start.elapsed().as_millis() as u64;
                if let Some(r) = self.remotes.values_mut().find(|r| r.netid == ped) {
                    r.puppet.clip(clip, local_ms);
                }
            }
            EntityMessage::Act { ped, act } => {
                if let Some(r) = self.remotes.values_mut().find(|r| r.netid == ped) {
                    r.puppet.act(act);
                }
            }
            EntityMessage::Hit { ped, from, damage, weapon } => {
                let since_ms = self.start.elapsed().as_millis() as u64;
                self.hits.push(PendingHit { ped, from, damage, weapon, since_ms });
            }
            EntityMessage::Aboard { ped, vehicle } => {
                if vehicle.is_none() {
                    self.aboards.remove(&ped);
                } else {
                    self.aboards.insert(ped, vehicle);
                }
            }
            EntityMessage::Speech { ped, voice, line, take } => {
                let puppet = self.remotes.values().find(|r| r.netid == ped).and_then(|r| r.puppet.entity());
                if let Some(e) = puppet {
                    let taken = game::say_as(e, super::speech::Line { voice, line, take });
                    tracing::info!(target: "macca_bridge", "marionnettes : {ped:?} dit {line:#x} (prise {take}) : {}", if taken { "dit ici" } else { "refusé" });
                }
            }
            EntityMessage::Blast { ped, kind, power, at } => {
                // Montrée quand sa marionnette l'est : elle vient de partir de chez lui.
                let blast = super::blasts::Blast { kind: u32::from(kind), author: 0, at, power: f32::from(power) / 100.0 };
                self.blasts.push((self.start.elapsed().as_millis() as u64, ped, blast));
            }
            EntityMessage::Glass { ped, at, push, profile } => {
                self.panes.arrived(ped, super::glass::Impact { profile, at, push }, self.start.elapsed().as_millis() as u64);
            }
            EntityMessage::Flight { ped, model, time_ms, at, turn } => {
                if let Some(when) = skeleton::common_ms(time_ms) {
                    let p = super::flights::Place { model, at, turn: turn.map(|a| f32::from(a) / 1000.0) };
                    if model != 0 && !self.flights.contains_key(&ped) && self.flights.len() < 32 {
                        self.flights.insert(ped, super::flights::Flight::new(model));
                    }
                    if let Some(f) = self.flights.get_mut(&ped) {
                        f.arrived(when, p);
                    }
                }
            }
            EntityMessage::Dropped { ped, key, build, time_ms, at } => {
                if let Some(when) = skeleton::common_ms(time_ms) {
                    self.loose.dropped(ped, key, build, when, at, self.start.elapsed().as_millis() as u64);
                }
            }
            EntityMessage::Loose { ped, key, model, from, state, time_ms, at, turn } => {
                if let Some(when) = skeleton::common_ms(time_ms) {
                    let p = super::flights::Place { model, at, turn: turn.map(|a| f32::from(a) / 1000.0) };
                    self.loose.arrived(ped, key, from, state, when, p, self.start.elapsed().as_millis() as u64);
                }
            }
            EntityMessage::Door { ped, door, time_ms, ratio } => {
                if let Some(at) = skeleton::common_ms(time_ms) {
                    self.doors.arrived(ped, door, at, ratio);
                }
            }
            EntityMessage::Hands { ped, hands } => {
                if let Some(r) = self.remotes.values().find(|r| r.netid == ped) {
                    skeleton::hands_arrived(&r.bodies, &hands);
                }
            }
            EntityMessage::Weapon { ped, bone, build } => {
                let (version, all) = self.builds.entry(ped).or_default();
                *version += 1;
                all.insert(bone, build);
            }
            EntityMessage::Held { ped, held } => {
                self.held.insert(ped, held);
            }
            EntityMessage::Clothes { ped, pieces } => {
                if self.me.is_some_and(|(id, _)| id == ped) {
                    return;
                }
                if self.clothes.insert(ped, pieces) != Some(pieces) {
                    tracing::info!(target: "macca_bridge", "marionnettes : {ped:?} : {} pièces de vêtement", pieces.as_slice().len());
                }
            }
            EntityMessage::Player { ped, .. } => {
                self.players.insert(ped);
            }
            EntityMessage::VehicleHit { vehicle, tyres, windows } => {
                let shared = self.population.entity_of(vehicle);
                if let Some(v) = self.mine.get(&vehicle).copied().or(shared) {
                    vehicle_wear::suffer(v, tyres, windows);
                    self.population.look_again(v);
                    tracing::info!(target: "macca_bridge", "véhicules : on tire sur ma voiture {vehicle:?} : pneus {tyres:#b}, vitres {windows:#b}");
                }
            }
            EntityMessage::Spawned { token, netid, epoch } => self.population.spawned(&NetLink(&*self.net), token, netid, epoch),
            EntityMessage::Ownership { .. }
            | EntityMessage::PedModel { .. }
            | EntityMessage::Drive { .. }
            | EntityMessage::Spawn { .. }
            | EntityMessage::Despawn { .. } => {}
        }
    }

    /// `Driving` pour un véhicule de ma population : sa pose part déjà par elle (à chaque image tant que j'y suis).
    fn population_vehicle(&self, m: EntityMessage) -> bool {
        let EntityMessage::Driving { vehicle, .. } = m else { return false };
        let mine = game::player_ped().and_then(game::vehicle_of).and_then(|v| self.population.netid_of(v)) == Some(vehicle);
        if mine {
            tracing::debug!(target: "macca_bridge", "véhicules : {vehicle:?}, de ma population, je le conduis");
        }
        mine
    }

    /// Le véhicule d'un autre, dans sa case ; un des miens (je l'ai quitté, le vrai est là) n'a pas de copie.
    fn create_vehicle(&mut self, netid: NetId, model: u64, slot: u16) {
        if let Some(mut old) = self.vehicles.remove(&slot) {
            old.remove();
        }
        // Un véhicule de ma population qu'un autre joueur conduit maintenant : le vrai suit ses poses, sans copie.
        if let Some(local) = self.population.taken(&NetLink(&*self.net), netid) {
            tracing::info!(target: "macca_bridge", "population : {netid:?} conduit par un autre joueur, suivi dans sa case {slot}");
            self.vehicles.insert(slot, RemoteVehicle::adopt(netid, 0, local));
            return;
        }
        // Un des miens (le vrai est là) : il suit les poses de celui qui le conduira, sans copie ; disparu du jeu, une
        // copie le remplace.
        if let Some(&local) = self.mine.get(&netid) {
            if game::exists(local) {
                tracing::info!(target: "macca_bridge", "véhicules : {netid:?}, le mien, suivi dans sa case {slot}");
                self.vehicles.insert(slot, RemoteVehicle::adopt(netid, 0, local));
                return;
            }
            self.mine.remove(&netid);
        }
        // Un modèle de 32 bits est déjà une empreinte (le joueur d'essai du serveur, qui ne connaît pas les identités du jeu).
        let Some(joaat) = u32::try_from(model).ok().or_else(|| crate::models::joaat_of(model)) else {
            tracing::warn!(target: "macca_bridge", "véhicules : {netid:?} au modèle pas encore connu ici ({model:#x}) : recherché de nouveau");
            self.vehicles.insert(slot, RemoteVehicle::unknown(netid, model));
            return;
        };
        tracing::info!(target: "macca_bridge", "véhicules : {netid:?} arrive (case {slot}, empreinte {joaat:#x})");
        self.vehicles.insert(slot, RemoteVehicle::new(netid, joaat, None));
    }

    fn drop_netid(&mut self, netid: NetId) {
        self.seats.remove(&netid);
        self.looks.remove(&netid);
        self.car_looks.remove(&netid);
        self.car_wears.remove(&netid);
        self.clothes.remove(&netid);
        self.held.remove(&netid);
        self.builds.remove(&netid);
        self.aims.remove(&netid);
        self.players.remove(&netid);
        let gone: Vec<u16> = self.vehicles.iter().filter(|(_, v)| v.netid == netid).map(|(&s, _)| s).collect();
        for slot in gone {
            if let Some(mut v) = self.vehicles.remove(&slot) {
                v.leave();
                self.net.release(slot, netid);
                tracing::info!(target: "macca_bridge", "véhicules : {netid:?} part (case {slot})");
            }
        }
        let slots: Vec<u16> = self.remotes.iter().filter(|(_, r)| r.netid == netid).map(|(&s, _)| s).collect();
        for slot in slots {
            if let Some(r) = self.remotes.remove(&slot) {
                self.forget(slot, r);
            }
        }
    }

    fn forget(&self, slot: u16, mut r: Remote) {
        r.puppet.leave();
        self.net.release(slot, r.netid);
        tracing::info!(target: "macca_bridge", "marionnettes : {:?} part (case {slot})", r.netid);
    }

    /// Une de mes armes, en main (`bone` 0) ou rangée sur cet os, si elle a changé.
    fn tell_build(&mut self, bone: u32, build: macca_sync::WeaponBuild) {
        if self.builds_sent.get(&bone).copied().unwrap_or_default() != build && self.net.send_message(&EntityMessage::Weapon { ped: NetId::NONE, bone, build }) {
            tracing::info!(target: "macca_bridge", "marionnettes : mon arme {:#x} sur {bone:#x}, {} pièces, lampe {}", build.weapon, build.parts().len(), build.light);
            self.builds_sent.insert(bone, build);
        }
    }

    /// Ma pose dans ma case locale, à chaque image ; mon modèle au serveur, à l'arrivée puis s'il change.
    fn publish(&mut self, now: SceneTime, local_ms: u64) {
        let Some((netid, epoch)) = self.me else { return };
        if self.model_sent.is_none() || local_ms.saturating_sub(self.model_read_ms) >= MODEL_CHECK_MS {
            self.model_read_ms = local_ms;
            if let Some(model) = game::player_ped().and_then(game::model)
                && self.model_sent != Some(model)
                && self.net.send_ped_model(model)
            {
                tracing::info!(target: "macca_bridge", "marionnettes : mon modèle {model:#x} dit au serveur");
                self.model_sent = Some(model);
            }
        }
        let cost = super::cost::section("· tenue et vêtements");
        let me = game::player_ped();
        let due = self.look_sent.is_none() || local_ms >= self.look_read_ms + LOOK_CHECK_MS;
        // L'arme plus souvent que la tenue : les autres voient le geste au même moment.
        if due || local_ms >= self.weapon_read_ms + WEAPON_CHECK_MS {
            self.weapon_read_ms = local_ms;
            let outfit = if due { me.and_then(game::equipped_outfit) } else { self.look_sent.map(|(outfit, _)| outfit) };
            // Ses pièces d'abord : elle naît montée chez les autres.
            let build = me.and_then(game::weapon::read);
            skeleton::set_armed(0, build.is_some());
            if let Some(build) = build {
                self.tell_build(0, build);
            }
            let look = outfit.zip(me.and_then(game::held_weapon));
            if let Some((outfit, weapon)) = look
                && self.look_sent != look
                && self.net.send_look(outfit, weapon)
            {
                tracing::info!(target: "macca_bridge", "marionnettes : ma tenue {outfit:#x} et mon arme {weapon:#x} dites au serveur");
                self.look_sent = look;
            }
        }
        if due {
            self.look_read_ms = local_ms;
            let worn = me.and_then(super::body::ped_of).and_then(super::clothes::worn);
            if let Some(pieces) = worn
                && self.clothes_sent.as_ref() != Some(&pieces)
                && self.net.send_clothes(&pieces)
            {
                tracing::info!(target: "macca_bridge", "marionnettes : mes {} pièces de vêtement dites au serveur : {pieces:x?}", pieces.len());
                self.clothes_sent = Some(pieces);
            }
        }
        drop(cost);
        let cost = super::cost::section("· pose du joueur");
        let Some(mut p) = recorder::player_pose(0) else { return };
        let me = game::player_ped();
        let shot = me.and_then(super::body::ped_of).and_then(super::body::last_shot);
        if me.is_some_and(game::shooting) || super::body::fired(self.last_shot, shot) {
            self.shoot_until_ms = local_ms + SHOT_HELD_MS;
        }
        self.last_shot = shot;
        drop(cost);
        let cost = super::cost::section("· objets tenus");
        // Ce que je tiens ou porte, quand ça change.
        if local_ms >= self.held_ms + HELD_EVERY_MS {
            self.held_ms = local_ms;
            let carried = me.and_then(super::held::read);
            skeleton::set_armed(1, carried.iter().flatten().any(|(i, _)| i.bone == skeleton::CARRY_KEY));
            carried.iter().flatten().for_each(|(item, build)| self.tell_build(item.bone, *build));
            if let Some(held) = carried.map(|all| macca_sync::Held::from_slice(&all.iter().map(|(i, _)| *i).collect::<Vec<_>>())).filter(|h| *h != self.held_sent)
                && self.net.send_message(&EntityMessage::Held { ped: NetId::NONE, held })
            {
                tracing::info!(target: "macca_bridge", "marionnettes : je tiens {:x?}", held.as_slice());
                self.held_sent = held;
            }
        }
        drop(cost);
        let cost = super::cost::section("· mêlée, montée");
        // Mes coups de mêlée : chacun une fois, avec celui que je vise.
        let strike = me.and_then(super::body::ped_of).and_then(super::melee::given);
        if strike != self.strike
            && let Some((_, key)) = strike
        {
            let target = me.and_then(game::melee_target).and_then(|t| self.netid_of(t)).unwrap_or(NetId::NONE);
            self.net.send_message(&EntityMessage::Strike { ped: NetId::NONE, target, key });
            tracing::info!(target: "macca_bridge", "marionnettes : mon coup de mêlée {key:#x} sur {target:?}");
        }
        self.strike = strike;
        // Le véhicule où je monte, dit une fois : les autres me voient monter au lieu d'apparaître assis.
        let entering = me.and_then(game::entering);
        if super::boarding::changed() > 0 {
            tracing::info!(target: "macca_bridge", "véhicules : un joueur est au volant, je monte passager");
        }
        if entering != self.entering
            && let Some((v, seat)) = entering
            && let Some(vehicle) = self.netid_of_vehicle(v)
        {
            self.net.send_message(&EntityMessage::Board { ped: NetId::NONE, vehicle, seat });
            tracing::info!(target: "macca_bridge", "véhicules : je monte dans {vehicle:?} (place {seat})");
        }
        self.entering = entering;
        drop(cost);
        let cost = super::cost::section("· visée, regard");
        // Assis, le jeu ne dit pas « il vise » mais « il tire à bord » : le point part avant le premier coup.
        let aiming = p.flags & (macca_sync::flags::AIM | macca_sync::flags::SHOOT) != 0 || me.is_some_and(|m| game::vehicle_of(m).is_some() && game::driving_by(m));
        if (aiming || aim_probe())
            && local_ms >= self.aim_ray_ms + if aiming { AIM_EVERY_MS } else { AIM_PROBE_MS }
            && let Some((camera, rotation)) = game::gameplay_camera()
        {
            self.aim_ray_ms = local_ms;
            // Le premier obstacle sous le réticule : la balle de la marionnette, partie de son canon, y arrive.
            let (from, far) = super::look::camera_ray(camera, rotation, p.position);
            // Dans un véhicule, c'est lui que le rayon traverse (2,6 m au-delà en moyenne).
            let hit = me.and_then(|m| game::ray_hit(from, far, game::vehicle_of(m).unwrap_or(m)));
            let point = hit.unwrap_or(far);
            let moved = self.aim_sent.is_none_or(|(at, _)| (0..3).map(|i| (at[i] - point[i]).powi(2)).sum::<f32>().sqrt() > AIM_MOVE_M);
            let due = self.aim_sent.is_none_or(|(_, ms)| local_ms >= ms + if moved { AIM_EVERY_MS } else { AIM_STILL_MS });
            if !aiming {
                let d = hit.map(|h| (0..3).map(|i| (h[i] - p.position[i]).powi(2)).sum::<f32>().sqrt());
                tracing::info!(target: "macca_bridge", "visée (sonde) : obstacle sous le réticule à {d:.1?} m de moi");
            } else if due && self.net.send_message(&EntityMessage::Aim { ped: NetId::NONE, point }) {
                self.aim_sent = Some((point, local_ms));
            }
        }
        // Hors visée, ce que regarde mon personnage, par le même message : seulement quand sa tête tourne.
        if !aiming
            && local_ms >= self.gaze_ms + GAZE_EVERY_MS
            && let Some(point) = me.filter(|&m| game::vehicle_of(m).is_none()).and_then(super::gaze::read)
        {
            self.gaze_ms = local_ms;
            let turned = self.aim_sent.is_none_or(|(at, ms)| super::gaze::angle(p.position, at, point) > super::gaze::STEP || local_ms >= ms + GAZE_STILL_MS);
            if turned && self.net.send_message(&EntityMessage::Aim { ped: NetId::NONE, point }) {
                self.aim_sent = Some((point, local_ms));
            }
        }
        drop(cost);
        let cost = super::cost::section("· corps");
        // Debout sur un véhicule connu des autres : la place de mon corps part vue de lui.
        let on_foot = me.filter(|&m| game::vehicle_of(m).is_none());
        let had = Some(self.aboard).filter(|id| !id.is_none()).and_then(|id| Some((id, self.vehicle_of(id)?)));
        let touched = on_foot.filter(|&m| game::on_a_vehicle(m)).and_then(|m| {
            let here = |v: &Ref| game::on_this_vehicle(m, *v);
            had.filter(|(_, v)| here(v)).or_else(|| {
                let known = self.mine.iter().map(|(&id, &v)| (id, v)).chain(self.vehicles.values().filter_map(|v| Some((v.netid, v.entity()?))));
                known.filter(|(_, v)| game::coords(*v).is_some_and(|c| driver::flat_distance(c, p.position) < ABOARD_M)).find(|(_, v)| here(v))
            })
        });
        // J'y monte : la portière ouverte, la vitre cassée, le pied posé se voient à leur place exacte, quoi que dure le geste.
        let touched = touched.or_else(|| on_foot.and_then(game::at_the_door_of).and_then(|v| Some((self.netid_of_vehicle(v)?, v))));
        if touched.is_some() {
            self.aboard_ms = local_ms;
        }
        // Un pont qui tangue, un petit saut : le pied décolle sans quitter le véhicule.
        let under = touched.or(had.filter(|_| on_foot.is_some() && local_ms < self.aboard_ms + STEP_OFF_MS));
        let aboard = under.map_or(NetId::NONE, |(id, _)| id);
        if aboard != self.aboard && self.net.send_message(&EntityMessage::Aboard { ped: NetId::NONE, vehicle: aboard }) {
            tracing::info!(target: "macca_bridge", "marionnettes : je suis debout sur {aboard:?}");
            self.aboard = aboard;
        }
        skeleton::stand_on(under.and_then(|(_, v)| super::controls::object(v)));
        // La pose de mon corps part d'elle-même à chaque dessin, tant qu'un autre joueur est assez près pour la voir.
        let near = self.remotes.values().filter_map(|r| r.poses.back()).any(|o| driver::flat_distance(o.position, p.position) < BODY_NEAR_M);
        if let Some(m) = me {
            skeleton::publish(m, netid, near, || self.net.body_sender());
        }
        drop(cost);
        let cost = super::cost::section("· recharge, animation");
        let reloading = me.is_some_and(game::reloading);
        if reloading && !self.reloading && self.net.send_act(macca_sync::acts::RELOAD) {
            tracing::info!(target: "macca_bridge", "marionnettes : je recharge, dit au serveur");
        }
        self.reloading = reloading;
        if let Some(clip) = me.and_then(|m| self.clip.tell(m, local_ms)) {
            self.net.send_message(&EntityMessage::Clip { ped: NetId::NONE, clip });
            tracing::debug!(target: "macca_bridge", "marionnettes : mon animation {clip:x?}");
        }
        drop(cost);
        let _c = super::cost::section("· téléphone, lancers");
        if let Some(act) = me.and_then(|m| self.phone.tell(m, local_ms)) {
            self.net.send_act(act);
            tracing::info!(target: "macca_bridge", "marionnettes : mon téléphone {:?}, dit au serveur", macca_sync::acts::phone_mode(act).flatten());
        }
        if let Some(m) = me {
            if let Some(f) = self.throw.tell(m, game::shooting(m), local_ms) {
                let turn = f.turn.map(|a| (a * 1000.0).round() as i16);
                self.net.send_message(&EntityMessage::Flight { ped: NetId::NONE, model: f.model, time_ms: now.ms() as u32, at: f.at, turn });
            }
            let (remotes, population) = (&self.remotes, &self.population);
            let whose = |p: Ref| {
                if p == m || population.netid_of(p).is_some() {
                    super::loose::Whose::Mine
                } else if remotes.values().any(|r| r.puppet.entity() == Some(p)) {
                    super::loose::Whose::Copy
                } else {
                    super::loose::Whose::Nobody
                }
            };
            for said in self.loose.tell(m, &whose, now.ms(), local_ms) {
                self.net.send_message(&said);
            }
            let (said, last) = game::heard::SPEECH.after(self.speech_ms);
            self.speech_ms = last;
            for s in said.iter().filter(|s| Some(s.speaker) == super::body::ped_of(m) && s.line.take > 0) {
                let super::speech::Line { voice, line, take } = s.line;
                self.net.send_message(&EntityMessage::Speech { ped: NetId::NONE, voice, line, take });
                tracing::info!(target: "macca_bridge", "marionnettes : je dis {line:#x} (voix {voice:#x}, prise {take})");
            }
            for i in self.panes.mine(p.position, game::shooting(m) || local_ms < self.shoot_until_ms, local_ms) {
                self.net.send_message(&EntityMessage::Glass { ped: NetId::NONE, at: i.at, push: i.push, profile: i.profile });
                tracing::info!(target: "macca_bridge", "marionnettes : je frappe une vitre en {:.2?}, dit au serveur", i.at);
            }
            let (new, last) = super::blasts::after(self.blasts_ms);
            self.blasts_ms = last;
            let mine = super::body::ped_of(m);
            for b in new {
                // Les miennes, et celles des voitures que je simule.
                let car = || self.mine.values().filter_map(|&v| game::coords(v)).any(|c| driver::flat_distance(c, b.at) < CAR_BLAST_M);
                if Some(b.author) == mine || car() {
                    let power = (b.power * 100.0).round().clamp(1.0, f32::from(u16::MAX)) as u16;
                    self.net.send_message(&EntityMessage::Blast { ped: NetId::NONE, kind: b.kind.min(255) as u8, power, at: b.at });
                    tracing::info!(target: "macca_bridge", "marionnettes : mon explosion (genre {}) en {:.1?}, dite au serveur", b.kind, b.at);
                }
            }
        }
        if local_ms < self.shoot_until_ms {
            p.flags |= macca_sync::flags::SHOOT;
        }
        self.sequence = self.sequence.wrapping_add(1);
        let speed = |v: f32| cm_per_second(v);
        self.net.write_local(&PedPose {
            header: Header { netid, epoch, sequence: self.sequence, tick: now.tick, offset_us: now.offset_us },
            flags: p.flags,
            gait: match p.gait {
                _ if p.dead => macca_sync::Gait::Dead,
                driver::Gait::Still => macca_sync::Gait::Still,
                driver::Gait::Walk => macca_sync::Gait::Walk,
                driver::Gait::Run => macca_sync::Gait::Run,
                driver::Gait::Sprint => macca_sync::Gait::Sprint,
            },
            heading: heading_from_radians(p.heading),
            position: p.position,
            velocity: [speed(p.velocity[0]), speed(p.velocity[1]), speed(p.velocity[2])],
        });
    }
}

impl State {
    /// Le personnage d'un NetId, dans mon jeu : moi, la marionnette d'un joueur, ou un passant.
    fn entity_of(&self, id: NetId) -> Option<Ref> {
        if self.me.is_some_and(|(mine, _)| mine == id) {
            return game::player_ped();
        }
        let puppet = self.remotes.values().find(|r| r.netid == id).and_then(|r| r.puppet.entity());
        puppet.or_else(|| self.population.entity_of(id))
    }

    fn netid_of(&self, e: Ref) -> Option<NetId> {
        let puppet = self.remotes.values().find(|r| r.puppet.entity() == Some(e)).map(|r| r.netid);
        puppet.or_else(|| self.population.netid_of(e))
    }

    /// Un véhicule, dans mon jeu : le mien, la copie d'un autre, ou celui de ma population.
    fn vehicle_of(&self, id: NetId) -> Option<Ref> {
        let copy = || self.vehicles.values().find(|v| v.netid == id).and_then(RemoteVehicle::entity);
        self.mine.get(&id).copied().or_else(copy).or_else(|| self.population.entity_of(id))
    }

    fn netid_of_vehicle(&self, v: Ref) -> Option<NetId> {
        let mine = self.mine.iter().find(|&(_, &local)| local == v).map(|(&id, _)| id);
        let copy = || self.vehicles.values().find(|o| o.entity() == Some(v)).map(|o| o.netid);
        mine.or_else(copy).or_else(|| self.population.netid_of(v))
    }

    /// Les coups de mêlée des autres, joués par leurs marionnettes. Sans cible connue ici, rien : le jeu ne frappe pas
    /// dans le vide.
    fn apply_strikes(&mut self, local_ms: u64) {
        self.spared.update(local_ms);
        if self.strikes.is_empty() {
            return;
        }
        let others: Vec<Ref> = self.remotes.values().filter_map(|r| r.puppet.entity()).collect();
        for (ped, target, key) in std::mem::take(&mut self.strikes) {
            let Some(at) = self.entity_of(target) else {
                tracing::info!(target: "macca_bridge", "marionnettes : coup de {ped:?} sur {target:?}, inconnu ici");
                continue;
            };
            if let Some(r) = self.remotes.values_mut().find(|r| r.netid == ped) {
                // Une marionnette touchée se remet d'elle-même (`hurt.rs`) ; moi et mes passants, protégés le temps du coup.
                if r.puppet.strike(at, key, local_ms) && !others.contains(&at) {
                    self.spared.add(at, local_ms);
                }
            }
        }
    }

    /// Les coups reçus : à moi, ou à un passant de ma population (le serveur n'envoie que ceux-là), dès que sa cible et
    /// son tireur ont leurs parties.
    fn apply_hits(&mut self) {
        let now_ms = self.start.elapsed().as_millis() as u64;
        for h in std::mem::take(&mut self.hits) {
            let mine = self.me.is_some_and(|(id, _)| id == h.ped);
            // Parti entre-temps : plus rien à faire.
            let Some(target) = (if mine { game::player_ped() } else { self.population.entity_of(h.ped) }) else { continue };
            if game::is_dead(target) {
                continue;
            }
            if !super::body::takes_damage_of(target) {
                let deadly = !mine && game::health(target).is_some_and(|health| i32::from(h.damage) >= health);
                if deadly {
                    self.population.condemn(target);
                }
                if now_ms - h.since_ms < 20 {
                    let report = super::body::ped_of(target).map_or("introuvable".into(), super::body::parts_report);
                    tracing::info!(target: "macca_bridge", "marionnettes : coup sur {:?} en attente{}, parties {report}", h.ped, if deadly { " (mortel : dit mort)" } else { "" });
                }
                if now_ms < h.since_ms + if deadly { DEADLY_WAIT_MS } else { HIT_WAIT_MS } {
                    self.hits.push(h);
                } else {
                    tracing::info!(target: "macca_bridge", "marionnettes : coup de {:?} sur {:?} laissé, simplifié par le jeu", h.from, h.ped);
                }
                continue;
            }
            let Some(health) = game::health(target) else { continue };
            let after = super::hurt::after_hit(health, h.damage);
            let shooter = self.remotes.values().find(|r| r.netid == h.from).and_then(|r| r.puppet.entity());
            let source = shooter.filter(|&s| super::body::takes_damage_of(s)).unwrap_or([0; 2]);
            let parts = super::body::ped_of(target).map(super::body::parts_report).unwrap_or_default();
            game::set_health(target, after, source);
            let who = if mine { "me touche".to_owned() } else { format!("touche mon passant {:?}", h.ped) };
            tracing::info!(target: "macca_bridge", "marionnettes : {:?} {who} ({:#x}) : {} points, santé {health} → {after}, parties {parts}", h.from, h.weapon, h.damage);
        }
    }

    /// Ma place au serveur quand elle change (une création redemandée faute de réponse) ; la pose du véhicule que je
    /// simule, à chaque image.
    fn drive(&mut self, now: SceneTime, local_ms: u64) {
        let Some(me) = game::player_ped() else { return };
        let inside = game::vehicle_of(me);
        let seat = inside.and_then(|_| game::seat(me)).map_or(-3, |s| s.clamp(-3, 15) as i8);
        let mut create = None;
        let key = match inside {
            None => (NetId::NONE, -3),
            Some(v) => {
                if let Some((&id, _)) = self.mine.iter().find(|&(_, &local)| local == v) {
                    (id, seat)
                } else if let Some(other) = self.vehicles.values().find(|o| o.entity() == Some(v)) {
                    (other.netid, seat)
                } else if let Some(id) = self.population.netid_of(v) {
                    // Un véhicule de ma population : il garde son NetId, sa pose part par elle.
                    (id, seat)
                } else if seat == -1 {
                    create = game::model(v).zip(vehicle_pose(v));
                    (NetId::NONE, -1)
                } else {
                    // Passager d'un véhicule du jeu que personne ne simule : à pied pour les autres.
                    (NetId::NONE, -3)
                }
            }
        };
        let waiting = key == (NetId::NONE, -1);
        let due = self.seat_sent.is_none_or(|(k, at)| k != key || (waiting && local_ms >= at + DRIVE_RETRY_MS));
        if due && (!waiting || create.is_some()) {
            let (model, pose) = create.unwrap_or((0, VehiclePose::default()));
            if self.net.send_drive(key.0, model, key.1, macca_sync::Pose::Vehicle(pose)) {
                tracing::info!(target: "macca_bridge", "véhicules : ma place {:?}, {} (modèle {model:#x})", key.0, key.1);
                self.seat_sent = Some((key, local_ms));
            }
        }
        let driving = self.my_vehicle.as_ref().is_some_and(|m| inside == Some(m.local) && seat == -1);
        if !driving {
            if let Some(m) = self.my_vehicle.take() {
                self.net.clear_local_vehicle();
                self.left = Some((m.netid, m.local, local_ms + LEFT_MS));
            }
            // Je viens d'en sortir : sa portière se referme, et les autres doivent le voir.
            match self.left {
                Some((netid, local, until)) if local_ms < until && game::exists(local) => self.tell_wear(netid, local, local_ms),
                _ => self.left = None,
            }
            return;
        }
        self.left = None;
        let Some(m) = self.my_vehicle.as_mut() else { return };
        let Some(mut p) = vehicle_pose(m.local) else { return };
        if let Some(c) = controls::read(m.local) {
            super::api::put(&mut p, &c);
        }
        if local_ms >= m.signals.1 + signals::READ_MS {
            m.signals = (signals::read(m.local), local_ms);
        }
        p.flags |= m.signals.0;
        // Sa couleur, ses pièces, sa saleté : à la première pose, puis quand elles changent.
        if local_ms >= self.car_look_ms + CAR_LOOK_MS || self.car_look_sent.is_none_or(|(id, _)| id != m.netid) {
            self.car_look_ms = local_ms;
            let told = self.car_look_sent.filter(|(id, _)| *id == m.netid).map(|(_, look)| look);
            if let Some(look) = vehicle_look::read(m.local)
                && told.is_none_or(|t| vehicle_look::changed(&t, &look))
                && self.net.send_message(&EntityMessage::VehicleLook { vehicle: m.netid, look })
            {
                tracing::info!(target: "macca_bridge", "véhicules : apparence du mien dite (tirage {:#x}, saleté {})", look.seed, look.dirt);
                self.car_look_sent = Some((m.netid, look));
            }
        }
        m.sequence = m.sequence.wrapping_add(1);
        p.header = Header { netid: m.netid, epoch: m.epoch, sequence: m.sequence, tick: now.tick, offset_us: now.offset_us };
        self.net.write_local_vehicle(&p);
        let (netid, local) = (m.netid, m.local);
        self.tell_wear(netid, local, local_ms);
    }

    /// Les portières, les pneus, les vitres et la coque de mon véhicule, quand ils changent.
    fn tell_wear(&mut self, vehicle: NetId, local: Ref, local_ms: u64) {
        if local_ms < self.car_wear_ms + CAR_WEAR_MS {
            return;
        }
        self.car_wear_ms = local_ms;
        let told = self.car_wear_sent.filter(|(id, _)| *id == vehicle).map(|(_, wear)| wear);
        let wear = vehicle_wear::read(local);
        if told.is_none_or(|t| vehicle_wear::changed(&t, &wear)) && self.net.send_message(&EntityMessage::VehicleWear { vehicle, wear }) {
            tracing::info!(target: "macca_bridge", "véhicules : état du mien dit : {wear:?}");
            self.car_wear_sent = Some((vehicle, wear));
        }
    }
}

/// La pose d'un véhicule du jeu, sans en-tête.
fn vehicle_pose(v: Ref) -> Option<VehiclePose> {
    let (position, rotation, velocity) = (game::coords(v)?, game::rotation(v)?, game::velocity(v)?);
    Some(VehiclePose { position, rotation: rotation.map(angle_from_radians), velocity: velocity.map(cm_per_second), ..VehiclePose::default() })
}

impl Remote {
    /// Une pose de la case, si elle est neuve (séquence plus haute dans le même mandat).
    /// Le retard que demanderont ses poses du corps : le temps de venir (une sur vingt mise à part) et l'intervalle entre deux.
    fn lateness(&self) -> Option<u64> {
        let mut all: Vec<u16> = self.transits.iter().copied().collect();
        (all.len() >= 10).then(|| {
            let rank = (all.len() - 1) * 19 / 20;
            u64::from(*all.select_nth_unstable(rank).1) + BODY_EVERY_MS
        })
    }

    fn take(&mut self, p: &PedPose, hz: u32) {
        let (epoch, sequence) = (p.header.epoch, p.header.sequence);
        if self.last.is_some_and(|(e, s)| e == epoch && sequence <= s) {
            return;
        }
        self.last = Some((epoch, sequence));
        let pose = to_driver(p, hz);
        let Some(&back) = self.poses.back() else {
            self.poses.push_back(pose);
            return;
        };
        if pose.time_ms <= back.time_ms {
            return;
        }
        let still = back.gait == driver::Gait::Still && back.velocity.iter().all(|v| v.abs() < 0.1);
        let edge = pose.time_ms.saturating_sub(STILL_EDGE_MS);
        if still && pose.time_ms - back.time_ms > STILL_GAP_MS && edge > back.time_ms {
            self.poses.push_back(Pose { time_ms: edge, ..back });
        }
        self.poses.push_back(pose);
    }
}

fn to_driver(p: &PedPose, hz: u32) -> Pose {
    let v = |c: i16| f32::from(c) / 100.0;
    Pose {
        time_ms: scene_ms(p.header.tick, p.header.offset_us, hz),
        position: p.position,
        heading: heading_to_radians(p.heading),
        velocity: [v(p.velocity[0]), v(p.velocity[1]), v(p.velocity[2])],
        gait: match p.gait {
            macca_sync::Gait::Still | macca_sync::Gait::Dead => driver::Gait::Still,
            macca_sync::Gait::Walk => driver::Gait::Walk,
            macca_sync::Gait::Run => driver::Gait::Run,
            macca_sync::Gait::Sprint => driver::Gait::Sprint,
        },
        flags: p.flags,
        dead: p.gait == macca_sync::Gait::Dead,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ped(sequence: u32, tick: u32, x: f32) -> PedPose {
        PedPose {
            header: Header { netid: NetId { index: 1, generation: 1 }, epoch: 1, sequence, tick, offset_us: 0 },
            position: [x, 0.0, 0.0],
            ..PedPose::default()
        }
    }

    #[test]
    fn the_nearest_is_born_first() {
        let me = [10.0, 0.0, 0.0];
        let far = (1u16, [210.0, 0.0, 0.0]);
        let near = (2u16, [12.0, 1.0, 0.0]);
        let middle = (3u16, [10.0, 40.0, 0.0]);
        assert_eq!(nearest(me, [far, near, middle].into_iter()), Some(2));
        assert_eq!(nearest(me, [far, middle].into_iter()), Some(3));
        assert_eq!(nearest(me, std::iter::empty()), None);
    }

    #[test]
    fn a_still_player_starts_on_time_after_a_gap() {
        let mut r = Remote { netid: NetId::NONE, puppet: Puppet::new(1), poses: VecDeque::new(), bodies: Default::default(), delay: Delay::default(), transits: VecDeque::new(), last: None, first: None, unknown: None, armed: 0, substitute: false, seen: None };
        let at = |sequence: u32, tick: u32, x: f32, gait: macca_sync::Gait, vx: i16| PedPose {
            header: Header { netid: NetId::NONE, epoch: 1, sequence, tick, offset_us: 0 },
            flags: 0,
            gait,
            heading: 0,
            position: [x, 0.0, 0.0],
            velocity: [vx, 0, 0],
        };
        // Immobile à 0 (battement 60, 1 s), puis il repart : la pose suivante au battement 120 (2 s).
        r.take(&at(1, 60, 0.0, macca_sync::Gait::Still, 0), 60);
        r.take(&at(2, 120, 0.1, macca_sync::Gait::Walk, 150), 60);
        let times: Vec<u64> = r.poses.iter().map(|p| p.time_ms).collect();
        assert_eq!(times, [1000, 1950, 2000]);
        assert_eq!(r.poses[1].position, [0.0, 0.0, 0.0]);
        // 1,5 s : encore à sa place, pas à mi-chemin.
        assert_eq!(interpolate(r.poses.make_contiguous(), 1500).unwrap().position[0], 0.0);
        // En marche, des poses rapprochées : rien d'ajouté.
        r.take(&at(3, 123, 0.18, macca_sync::Gait::Walk, 150), 60);
        assert_eq!(r.poses.len(), 4);
    }

    #[test]
    fn scene_time_in_ms() {
        assert_eq!(scene_ms(60, 0, 60), 1000);
        assert_eq!(scene_ms(61, 8_000, 60), 1024);
    }

    #[test]
    fn a_remote_keeps_only_new_poses_in_order() {
        let mut r = Remote {
            netid: NetId { index: 1, generation: 1 },
            puppet: Puppet::new(0),
            poses: VecDeque::new(),
            bodies: Default::default(),
            delay: Delay::default(),
            transits: VecDeque::new(),
            last: None,
            first: None,
            unknown: None,
            armed: 0,
            substitute: false,
            seen: None,
        };
        r.take(&ped(1, 60, 0.0), 60);
        r.take(&ped(2, 62, 0.1), 60);
        // déjà vue, puis plus vieille
        r.take(&ped(2, 62, 0.1), 60);
        r.take(&ped(1, 60, 0.0), 60);
        r.take(&ped(3, 64, 0.2), 60);
        let times: Vec<u64> = r.poses.iter().map(|p| p.time_ms).collect();
        assert_eq!(times, [1000, 1033, 1066]);
    }
}
