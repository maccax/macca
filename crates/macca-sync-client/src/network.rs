//! Les autres joueurs par le réseau : les messages d'entité de la couche, les poses de la table de la liaison.

use super::births::{self, Birth, Rank, Waiting};
use super::delay::Delay;
use super::driver::{self, Pose, interpolate};
use super::game::Ref;
use super::population::Sharing;
use super::push;
use super::puppet::Puppet;
use super::doors::{Doors, Other};
use super::skeleton::{self, Film};
use super::vehicle::RemoteVehicle;
use super::{TEST_MODEL, controls, game, joaat, recorder, signals, vehicle_look, vehicle_wear};
use macca_sync::{
    EntityMessage, Header, KIND_OBJECT, KIND_PED, KIND_VEHICLE, NO_SLOT, NetId, PartChanges, PedPose, VehicleLook, VehiclePose, VehicleWear, angle_from_radians, cm_per_second,
    heading_from_radians, heading_to_radians,
};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

mod carry;
mod interactions;
pub(super) use carry::Carry;
use interactions::LocalLife;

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

pub(super) fn scene_ms(tick: u32, offset_us: u16, hz: u32) -> u64 {
    // Même début de battement que Grid::date. Tronquer séparément les deux termes
    // retirait parfois 1 ms, soit plus de 8 cm à 300 km/h.
    let start_us = (u64::from(tick) * 1_000_000).div_ceil(u64::from(hz.max(1)));
    (start_us + u64::from(offset_us)) / 1000
}

/// De quoi envoyer une pose de corps sans attendre.
pub use super::skeleton::Post;

/// Ce que le pont prête à la synchronisation : la table des poses de la liaison et l'horloge commune.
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
    /// Une part du reste de mon apparence au serveur (`EntityMessage::Appearance`) ; faux si rien n'est parti.
    fn send_appearance(&self, part: u8, pieces: &[(u32, u32)]) -> bool;
    /// Un coup que je porte au personnage `ped` (`EntityMessage::Hit`) ; faux si rien n'est parti.
    fn send_hit(&self, ped: NetId, damage: u16, weapon: u32) -> bool;
    /// Un geste ponctuel (`EntityMessage::Act`) ; faux si rien n'est parti.
    fn send_act(&self, act: u8) -> bool;
    /// Un message d'entité quelconque (la population) ; faux si rien n'est parti.
    fn send_message(&self, m: &EntityMessage) -> bool;
    /// De quoi envoyer la pose de mon corps depuis le dessin, sans attendre le pont.
    fn body_sender(&self) -> Post;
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
const ASKED_MAX: usize = 8;

#[derive(Default)]
struct DriveRequests {
    token: u32,
    pending: Option<(Ref, u64)>,
    /// Les dernières demandes sans réponse : de quelle voiture elle parle, quand elle arrive après que j'en suis sorti.
    asked: VecDeque<(u32, Ref)>,
}

impl DriveRequests {
    fn request(&mut self, local: Ref, now: u64, send: impl FnOnce(u32) -> bool) -> bool {
        if let Some((v, at)) = self.pending && v == local {
            if now.saturating_sub(at) < DRIVE_RETRY_MS {
                return false;
            }
        } else {
            self.pending = None;
            self.token = self.token.wrapping_add(1).max(1);
        }
        if !send(self.token) {
            return false;
        }
        self.pending = Some((local, now));
        if self.asked.back() != Some(&(self.token, local)) {
            if self.asked.len() == ASKED_MAX {
                self.asked.pop_front();
            }
            self.asked.push_back((self.token, local));
        }
        true
    }

    /// La réponse à cette demande est là : sa voiture.
    fn answered(&mut self, token: u32) -> Option<Ref> {
        let k = self.asked.iter().position(|&(t, _)| t == token)?;
        self.asked.remove(k).map(|(_, local)| local)
    }

    fn accepts(&self, token: Option<u32>, local: Ref, known: Option<NetId>, vehicle: NetId) -> bool {
        match token {
            Some(t) => t == self.token && known.is_none() && self.pending.is_some_and(|(v, _)| v == local),
            None => known == Some(vehicle),
        }
    }
}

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
    /// La tranche de temps où elle a été menée en dernier ([`led_every_ms`]), et combien de fois elle l'a été.
    turn: Option<u64>,
    led: u32,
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
    life: LocalLife,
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
    borrowed: Borrowed,
    seat_sent: Option<(NetId, i8)>,
    drive_requests: DriveRequests,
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
    /// Les pièces qu'un script a changées sur chaque véhicule d'un autre ; celles du mien dites au serveur, et quand elles ont été relues.
    car_parts: HashMap<NetId, PartChanges>,
    car_parts_sent: Option<(NetId, PartChanges)>,
    car_parts_ms: u64,
    car_wear_sent: Option<(NetId, VehicleWear)>,
    car_wear_ms: u64,
    /// La voiture d'un autre où je monte, et la dernière fois que j'étais à sa portière ; ses portières dites à son conducteur.
    door_car: Option<(Ref, u64)>,
    door_sent: Option<(NetId, VehicleWear)>,
    door_ms: u64,
    /// Le véhicule que je viens de quitter, suivi jusqu'à cette heure.
    left: Option<(NetId, Ref, u64)>,
    /// Les pièces de vêtement de chaque personnage, par son NetId (`Clothes`).
    clothes: HashMap<NetId, macca_sync::Pieces>,
    /// Le reste de son apparence, par parts (`Appearance`) ; sans la première, rien n'est connu.
    appearances: HashMap<NetId, [Option<macca_sync::Pieces>; macca_sync::APPEARANCE_PARTS]>,
    /// Les joueurs invisibles ou transparents (`Opacity`).
    opacities: HashMap<NetId, u8>,
    /// Les joueurs mouillés ou en sueur par un script (`Moisture`).
    moistures: HashMap<NetId, (u8, u8)>,
    /// La démarche des personnages de script des autres (`EntityMessage::Style`).
    styles: HashMap<NetId, (u32, f32)>,
    /// Personnages et voitures qu'un script a figés là où ils sont (`EntityMessage::Frozen`).
    frozen: HashSet<NetId>,
    /// Rendus à la physique, et depuis quelle heure de la scène : leur copie attend d'être là où on les a lâchés ([`arrived`]).
    thawed: HashMap<NetId, Option<u64>>,
    /// Posés par les scripts du serveur.
    objects: super::objects::Objects,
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
    appearance_sent: [Option<Vec<(u32, u32)>>; macca_sync::APPEARANCE_PARTS],
    opacity_sent: u8,
    car_opacity_sent: Option<(NetId, u8)>,
    moisture_sent: (u8, u8),
    style_sent: (u32, u8),
    frozen_sent: bool,
    /// Les objets tenus : par personnage, et les miens tels que dits (heure locale de la dernière lecture).
    held: HashMap<NetId, Carry>,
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
    /// Le numéro de ces joueurs sur le serveur.
    numbers: HashMap<NetId, u32>,
    /// Le joueur qui simule chaque copie (0 : personne) ; la ressource de celles qu'un script a créées pour tous ; les dernières demandes de contrôle.
    owners: HashMap<NetId, u32>,
    scripts: HashMap<NetId, u32>,
    control_ms: HashMap<NetId, u64>,
    /// Les voitures garées que je viens de bousculer, demandées au serveur, et quand.
    pushing: HashMap<NetId, u64>,
    /// Les entités de script que le serveur me confie et dont la copie naît encore ici : leur mandat, et depuis quand.
    awaited: HashMap<NetId, (u32, u64)>,
    throw: super::flights::Teller,
    flights: HashMap<NetId, super::flights::Flight>,
    /// Les objets du décor déplacés.
    loose: super::loose::Loose,
    /// Les passants dont le corps part aussi, jusqu'à quand ; et le prochain choix.
    lent: (Vec<(Ref, NetId, u64)>, u64),
    /// Après une reprise, les mains vides doivent elles aussi être annoncées.
    held_sent: Option<macca_sync::Held>,
    /// Mes armes telles que je les ai dites, par os (`EntityMessage::Weapon`).
    builds_sent: HashMap<u32, macca_sync::WeaponBuild>,
    held_ms: u64,
    /// Je rechargeais à l'image d'avant.
    reloading: bool,
    /// Mon échelle et mon parachute, dits aux autres.
    air: super::air::Teller,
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
    /// Ma place dans les véhicules partagés : passager tenu, garde, montée ; et le relevé des places (`MACCA_SEAT_TRACE`).
    ride: super::ride::Ride,
}

struct PendingHit {
    ped: NetId,
    from: NetId,
    damage: u16,
    weapon: u32,
    stamp: Option<macca_sync::HitStamp>,
    /// Heure locale d'arrivée.
    since_ms: u64,
}

/// Un coup attend que sa cible soit complète au plus HIT_WAIT_MS ; mortel, DEADLY_WAIT_MS (elle est dite morte d'ici là).
const HIT_WAIT_MS: u64 = 10_000;
const DEADLY_WAIT_MS: u64 = 120_000;

/// Le point visé : redit au plus toutes les AIM_EVERY_MS s'il bouge de plus de AIM_MOVE_M, toutes les AIM_STILL_MS
/// sinon ; chez les autres, oublié après AIM_FRESH_MS.
const AIM_EVERY_MS: u64 = 100;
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
/// Son joueur ne dit plus rien d'elle : une copie rendue à la physique ne reste pas tenue plus longtemps.
const THAW_MAX_MS: u64 = 1500;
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
/// Les pièces d'un véhicule qu'un script a touché se relisent à ce pas ; les autres, jamais.
pub(super) const CAR_PARTS_MS: u64 = 400;
const CAR_WEAR_MS: u64 = 300;
/// Les portières de la voiture où je monte se disent encore tant après la portière quittée (elle se referme derrière moi).
const DOOR_AFTER_MS: u64 = 2500;
const LEFT_MS: u64 = 8000;
/// Ma balle arrive, et le pneu se dégonfle, un peu après mon tir.
const HIT_AFTER_MS: u64 = 1000;
/// Après mon dernier tir, la santé des passants est relue à chaque image pendant ce temps ; sinon une image sur HURT_EVERY.
const THREAT_MS: u64 = 2000;
const HURT_EVERY: u32 = 5;
/// Remettre des copies en place : 4 % du temps de l'image, entre ces deux bornes ; au moins une à chaque image. Chacune coûte 0,2
/// à 0,6 ms au jeu.
const SETTLING_US_PER_MS: u64 = 40;
const SETTLING_US: (u64, u64) = (300, 3_000);
/// Le relevé de l'écart des marionnettes au journal.
const GAPS_MS: u64 = 15_000;
/// Un tir se voit sur une image ; tenu ce temps dans mes poses, il passe le relais (qui n'en garde pas toutes).
pub(super) const SHOT_HELD_MS: u64 = 150;
/// Un joueur immobile n'est relayé qu'une fois par seconde : quand il repart, sa pose
/// immobile est reprise juste avant la nouvelle, sinon le départ s'étalerait sur la seconde d'écart.
const STILL_GAP_MS: u64 = 150;
const STILL_EDGE_MS: u64 = 50;

static STATE: Mutex<Option<State>> = Mutex::new(None);
/// À part : la couche y dépose pendant que le tick tient l'état.
static INBOX: Mutex<Vec<EntityMessage>> = Mutex::new(Vec::new());

/// Ce qu'un script demande pour une entité : la montrer à tous (avec l'empreinte de sa ressource), ou la simuler. Fait à l'image suivante, après les
/// messages du serveur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ask {
    Share(Ref, u32),
    Control(Ref),
}
static ASKS: Mutex<Vec<Ask>> = Mutex::new(Vec::new());
const ASKS_MAX: usize = 1024;
/// Une demande de contrôle n'est redite au serveur qu'après ce délai : un script la répète à chaque image.
const CONTROL_MS: u64 = 250;
/// Une voiture bousculée que le serveur ne m'a pas confiée depuis tant ne le sera plus.
const PUSHING_MS: u64 = 10_000;

/// Au lancement de la liaison (Mode Multiplayer).
pub fn attach(net: Box<dyn Network>) {
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = Some(session(net));
    crate::script::every_turn(tick);
}

fn session(net: Box<dyn Network>) -> State {
    State {
        net,
        me: None,
        life: LocalLife::default(),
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
        borrowed: Borrowed::default(),
        seat_sent: None,
        drive_requests: DriveRequests::default(),
        seats: HashMap::new(),
        looks: HashMap::new(),
        car_looks: HashMap::new(),
        car_look_sent: None,
        car_look_ms: 0,
        car_wears: HashMap::new(),
        car_parts: HashMap::new(),
        car_parts_sent: None,
        car_parts_ms: 0,
        car_wear_sent: None,
        car_wear_ms: 0,
        door_car: None,
        door_sent: None,
        door_ms: 0,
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
        appearances: HashMap::new(),
        opacities: HashMap::new(),
        moistures: HashMap::new(),
        styles: HashMap::new(),
        frozen: HashSet::new(),
        thawed: HashMap::new(),
        objects: Default::default(),
        clothes_sent: None,
        appearance_sent: Default::default(),
        opacity_sent: u8::MAX,
        car_opacity_sent: None,
        moisture_sent: (0, 0),
        style_sent: (0, 0),
        frozen_sent: false,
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
        numbers: HashMap::new(),
        owners: HashMap::new(),
        scripts: HashMap::new(),
        control_ms: HashMap::new(),
        pushing: HashMap::new(),
        awaited: HashMap::new(),
        throw: super::flights::Teller::new(),
        flights: HashMap::new(),
        loose: Default::default(),
        lent: Default::default(),
        held_sent: Some(macca_sync::Held::default()),
        builds_sent: HashMap::new(),
        held_ms: 0,
        reloading: false,
        air: super::air::Teller::default(),
        phone: Default::default(),
        clip: Default::default(),
        population: super::population::Population::default(),
        aim_sent: None,
        aim_ray_ms: 0,
        gaze_ms: 0,
        gaps: (0, 0.0, 0.0, 0, 0),
        hits: Vec::new(),
        aims: HashMap::new(),
        ride: Default::default(),
    }
}

/// La charge d'un `Message::Entity`, reçue par la couche.
pub fn entity_message(payload: &[u8]) {
    match EntityMessage::from_bytes(payload) {
        Ok(m) if !m.in_world() => tracing::warn!(target: "macca_bridge", "marionnettes : une place hors du monde ({m:?})"),
        Ok(m) => INBOX.lock().unwrap_or_else(|e| e.into_inner()).push(m),
        Err(e) => tracing::warn!(target: "macca_bridge", "marionnettes : message d'entité illisible ({e:?})"),
    }
}

fn tick() {
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    static COST: super::cost::Meter = super::cost::Meter::new("réseau");
    static BEFORE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    if !super::once_per_frame(&LAST) {
        return;
    }
    let _pass = COST.pass();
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
    let Some(now) = s.net.scene_time() else {
        // Le décès local peut tomber entièrement dans une coupure.
        if s.me.is_some() && game::player_ped().is_some_and(game::is_dead) {
            s.observe_life(true, 0);
        }
        return;
    };
    let mut local_pose = s.me.and_then(|_| recorder::player_pose(0));
    if let Some(p) = &local_pose {
        s.observe_life(p.dead, now.ms() as u32);
    } else if s.me.is_some() && game::player_ped().is_some_and(game::is_dead) {
        s.observe_life(true, 0);
    }
    if s.apply_hits() && let Some(p) = &mut local_pose {
        // L'état peut avoir changé pendant cette même image.
        p.dead |= game::player_ped().is_some_and(game::is_dead);
        s.observe_life(p.dead, now.ms() as u32);
    }
    skeleton::set_clock(now.ms());
    let local_ms = s.start.elapsed().as_millis() as u64;
    let took_ms = local_ms.saturating_sub(BEFORE.swap(local_ms, std::sync::atomic::Ordering::Relaxed));
    s.apply_strikes(local_ms);
    drop(cost);
    {
        let _c = super::cost::section("ma pose");
        s.publish(now, local_ms, local_pose);
    }
    {
        let _c = super::cost::section("mon véhicule");
        s.answer_scripts(local_ms);
        s.take_born(local_ms);
        s.ride_frame(local_ms);
        s.drive(now, local_ms);
    }
    if let Some(all) = s.objects.due(local_ms) {
        let carriers = all.into_iter().filter_map(|e| Some((e, s.id_of(e)?))).collect();
        let gone: Vec<NetId> = s.objects.told_carriers().into_iter().filter(|&id| s.anything(id).is_none()).collect();
        s.objects.tend(&NetLink(&*s.net), local_ms, &carriers, &gone);
    }
    let carriers = s.objects.carriers().into_iter().filter_map(|id| Some((id, s.anything(id)?))).collect();
    let opacities = &s.opacities;
    s.objects.frame(local_ms, |id| opacities.get(&id).copied().unwrap_or(u8::MAX), &carriers);
    let my_weapon = s.look_sent.map_or(0, |(_, weapon)| weapon);
    let driving = s.my_vehicle.as_ref().map(|m| (m.netid, m.epoch));
    let sender = s.me.filter(|_| !s.life.dead);
    let State { net, remotes, scratch, vehicles, vehicle_scratch, mine, seats, looks, clothes, appearances, opacities, moistures, styles, frozen, thawed, held, builds, doors, blasts, panes, players, shoot_until_ms, flights, loose, lent, aboards, population, aims, car_looks, car_wears, car_parts, gaps, ride, door_car, pushing, .. } = s;
    if !remotes.is_empty() || !vehicles.is_empty() {
        super::rail::keep_time();
    }
    let me = game::player_ped();
    // Son conducteur (place −1) peut déjà donner son retard avant la création de sa marionnette ; un joueur, ou un passant.
    let drivers: HashMap<NetId, (Option<Ref>, Option<u64>, bool)> = seats
        .iter()
        .filter(|(_, place)| place.1 == -1)
        .filter_map(|(ped, place)| {
            let r = remotes.values().find(|r| r.netid == *ped)?;
            let driver = r.puppet.entity();
            // Lisser deux fois le retard décalait la voiture de plus de 40 ms
            // pendant le rattrapage. Lire la consigne une seule fois pour les deux.
            let by = (players.contains(ped) && (driver.is_some() || r.delay.now() > driver::DISPLAY_DELAY_MS))
                .then(|| r.requested_delay(true));
            Some((place.0, (driver, by, players.contains(ped))))
        })
        .collect();
    // Les places que le serveur donne aux autres, joueurs et passants : on n'y monte pas.
    let held_seats: std::collections::HashSet<(NetId, i8)> = seats.values().copied().collect();
    // La place où je monte, ou celle où je suis : un volant qui est à moi n'a pas d'autre conducteur exclusif.
    let taken = me.and_then(game::place_taken);
    let my_wheel = taken.filter(|&(_, seat)| seat == -1).map(|(v, _)| v).or(ride.taking());
    let cost = super::cost::section("véhicules des autres");
    // Aucune allocation sur le trajet courant. Seuls les retards confirmés
    // des voitures en mouvement concernent aussi les corps de leurs occupants.
    let mut delayed_cars = HashMap::new();
    let here = me.and_then(game::coords).unwrap_or_default();
    let scene = now.ms();
    give_turn(remotes, vehicles, seats, players, driving);
    for (&slot, v) in vehicles.iter_mut() {
        vehicle_scratch.clear();
        if v.driven_here(driving) {
            continue;
        }
        let id = v.netid;
        if let Some(old) = v.check_original(local_ms, game::presence, || mine.get(&id).copied().or_else(|| population.entity_of(id))) {
            forget_missing_vehicle(mine, id, old);
        }
        net.remote_vehicles(slot, v.netid, vehicle_scratch);
        for p in vehicle_scratch.iter() {
            v.take(p, scene_ms(p.header.tick, p.header.offset_us, now.hz), scene);
        }
        if let Some(look) = car_looks.get(&v.netid) {
            v.set_look(look);
        }
        v.set_opacity(opacities.get(&v.netid).copied().unwrap_or(u8::MAX));
        if let Some(wear) = car_wears.get(&v.netid) {
            v.set_wear(wear);
        }
        if let Some(parts) = car_parts.get(&v.netid) {
            v.set_parts(parts);
        }
        // J'y monte : ses portières sont celles que mon jeu ouvre, pas l'écho, en retard, de son conducteur (banc prise-7 : elles battaient).
        v.hold_doors((*door_car).is_some_and(|(car, at)| v.entity() == Some(car) && local_ms < at + DOOR_AFTER_MS));
        let (driver, by, player) = drivers.get(&v.netid).copied().unwrap_or_default();
        // Celle d'un joueur a le retard de son corps : devinée au-delà, elle sortait des virages, et ses mains quittaient le
        // volant.
        let by = by.map(|ms| {
            let floor = v.moving_delay_ms(scene);
            if floor != 0 {
                delayed_cars.insert(id, floor);
            }
            ms.max(floor)
        });
        let (shown, rate) = v.display_time(scene, local_ms, by);
        v.set_frozen(frozen.contains(&id), arrived(thawed, id, scene, shown, v.latest_ms()));
        v.update_at_rate(shown, driver, rate);
        // Un joueur au volant selon le serveur suffit, même avant sa marionnette (une copie arrivée en retard visait son volant).
        v.keep_seat(player && v.entity() != ride.taking(), here, local_ms, |s| held_seats.contains(&(id, s)));
        // Seulement quand j'y suis ou j'y monte : posé de dehors, le jeu refusait toute montée, passager compris (banc passager-2).
        let my_ride = taken.map(|(car, _)| car);
        v.keep_exclusive(driver.filter(|_| player && v.entity().is_some() && v.entity() != my_wheel && v.entity() == my_ride), local_ms);
        if let Some(at) = v.bumped_at().filter(|_| sender.is_some()) {
            let touching = my_wheel.is_some() && driver::flat_distance(here, at) < push::TOUCHING_M;
            let nearest = || {
                let others = remotes.values().filter(|r| players.contains(&r.netid)).filter_map(|r| Some(driver::flat_distance(r.poses.back()?.position, at)));
                others.fold(f32::MAX, f32::min) >= driver::flat_distance(here, at)
            };
            if v.asks_push(touching, nearest, shown) && net.send_message(&EntityMessage::Push { vehicle: id }) {
                pushing.retain(|_, since| local_ms < *since + PUSHING_MS);
                pushing.insert(id, local_ms);
                tracing::info!(target: "macca_bridge", "véhicules : {id:?}, garée, vient d'être bousculée : demandée au serveur");
            }
        }
        if let Some((tyres, windows)) = me.filter(|_| local_ms < *shoot_until_ms + HIT_AFTER_MS).and_then(|m| v.hit_by(m, local_ms)) {
            net.send_message(&EntityMessage::VehicleHit { vehicle: v.netid, tyres, windows });
            tracing::info!(target: "macca_bridge", "véhicules : mes balles cassent sur {:?} : pneus {tyres:#b}, vitres {windows:#b}, dit au serveur", v.netid);
        }
    }
    drop(cost);
    let cost = super::cost::section("marionnettes");
    let mut blockers: Vec<Ref> = Vec::new();
    let threat = local_ms < *shoot_until_ms + THREAT_MS || me.is_some_and(|m| game::vehicle_of(m).is_some() || game::melee_action(m));
    let fighters = population.fighters();
    let mut others: Vec<Other> = Vec::new();
    let mut strays: Vec<(f32, u16)> = Vec::new();
    for (&slot, r) in remotes.iter_mut() {
        if let Some((model, at, tries)) = r.unknown {
            if local_ms < at {
                continue;
            }
            match crate::models::joaat_of(model) {
                Some(j) => r.resolve_model(j),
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
        let person = players.contains(&r.netid);
        r.puppet.set_ambient(!person);
        scratch.clear();
        net.remote(slot, r.netid, scratch);
        r.receive(scratch, person, now);
        // De loin, une fois par tranche de temps, chacune la sienne ; ses poses sont prises, et son rail la porte entre deux.
        let turn = match r.poses.back().map_or(0, |p| led_every_ms(driver::flat_distance(p.position, here), person)) {
            0 => None,
            every => Some((local_ms + u64::from(slot) * 7) / every),
        };
        if turn.is_some() && turn == r.turn {
            others.extend(r.seen.filter(|o| r.puppet.entity() == Some(o.puppet)));
            continue;
        }
        (r.turn, r.led) = (turn, r.led.wrapping_add(1));
        if let Some(&(outfit, weapon)) = looks.get(&r.netid) {
            r.puppet.set_look(outfit, weapon);
        }
        // À chaque changement seulement, celle qu'il tient en dernier : une arme sortie du dos y laisse son ancien montage.
        if let Some((version, all)) = builds.get(&r.netid).filter(|(version, _)| *version != r.armed) {
            r.armed = *version;
            all.iter().filter(|(bone, _)| **bone != 0).chain(all.get_key_value(&0)).for_each(|(&bone, &build)| r.puppet.set_build(bone, build));
        }
        if let Some(pieces) = clothes.get(&r.netid) {
            r.puppet.set_clothes(pieces.as_slice());
        }
        if let Some(parts) = appearances.get(&r.netid).filter(|parts| parts[0].is_some()) {
            r.puppet.set_appearance(parts.iter().flatten().flat_map(|p| p.as_slice()));
        }
        r.puppet.set_opacity(opacities.get(&r.netid).copied().unwrap_or(u8::MAX));
        r.puppet.set_moisture(moistures.get(&r.netid).copied().unwrap_or_default());
        r.puppet.set_style(styles.get(&r.netid).copied().unwrap_or_default());
        let part = super::cost::section("· leurs poses");
        let seat = seats.get(&r.netid).copied();
        let requested = seat.filter(|&(_, slot)| person && slot == -1)
            .and_then(|(id, _)| drivers.get(&id)?.1)
            .unwrap_or_else(|| r.requested_delay(person));
        let floor = seat.and_then(|(id, _)| delayed_cars.get(&id)).copied().unwrap_or(0);
        let shown = now.ms().saturating_sub(r.delay.towards(Some(requested.max(floor)), local_ms).0);
        let returned = r.advance(shown);
        r.puppet.set_frozen(frozen.contains(&r.netid), arrived(thawed, r.netid, scene, shown, r.poses.back().map(|p| p.time_ms)));
        if let Some(carry) = held.get_mut(&r.netid) {
            carry.present(&mut r.puppet, r.last.map(|p| p.0), shown as u32, returned);
        }
        // Une réapparition peut avoir détruit l'ancienne copie. Résoudre ensuite
        // les places, y compris celles d'un véhicule de ma population.
        let vehicle = |id| local_vehicle(id, mine, vehicles, |id| population.entity_of(id));
        if !r.assign_seat(seat, local_ms, vehicle) {
            r.puppet.present_clips(shown, local_ms);
            continue;
        }
        let under = aboards.get(&r.netid).copied().filter(|_| !seats.contains_key(&r.netid) && !r.puppet.boards()).and_then(vehicle);
        r.puppet.stand_on(under);
        r.puppet.contest(taken);
        blockers.extend(r.puppet.take_blocker());
        if let Some(wanted) = interpolate(r.poses.make_contiguous(), shown) {
            let fresh = if wanted.flags & macca_sync::flags::AIM != 0 { AIM_FRESH_MS } else { GAZE_FRESH_MS };
            r.puppet.set_aim(aims.get(&r.netid).filter(|(_, at)| local_ms < at + fresh).map(|&(point, _)| point));
            r.puppet.set_pace(driver::pace_within(r.poses.make_contiguous(), shown, r.puppet.pace_max()));
            r.puppet.set_viewer(here);
            drop(part);
            let part = super::cost::section("· leur conduite");
            r.puppet.present_clips(shown, local_ms);
            r.puppet.update_from(&wanted, local_ms, r.poses.back().map_or(shown, |p| p.time_ms));
            strays.extend(r.puppet.stray().map(|angle| (angle, slot)));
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
        // La santé d'un passant, quand rien ne vient de moi : une fois sur HURT_EVERY.
        if !person && !threat && !(r.led + u32::from(slot)).is_multiple_of(HURT_EVERY) {
            continue;
        }
        let Some(super::hurt::Blow { damage, by }) = r.puppet.hurt(me, &fighters, local_ms) else { continue };
        let (from, weapon) = by.map_or((NetId::NONE, my_weapon), |f| (f.netid, game::held_weapon(f.entity).unwrap_or(0)));
        let sent = if person {
            let epoch = by.map(|f| f.epoch).or(sender.map(|s| s.1));
            epoch.and_then(|epoch| r.interaction(from, epoch, now.ms(), shown, damage, weapon)).is_some_and(|event| net.send_message(&event))
        } else if by.is_some() {
            net.send_message(&EntityMessage::Hit { ped: r.netid, from, damage, weapon })
        } else {
            net.send_hit(r.netid, damage, weapon)
        };
        if sent {
            tracing::info!(target: "macca_bridge", "marionnettes : {} touche {:?} : {damage} points", by.map_or("je".to_owned(), |f| format!("{:?}", f.netid)), r.netid);
        }
    }
    // Ce que le jeu ne mène plus se remet en place, l'écart qui se voit le plus d'abord, dans une petite part du temps de l'image : les autres attendent la suivante.
    if !strays.is_empty() {
        let _part = super::cost::section("· remises en place");
        strays.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        let (start, most) = (Instant::now(), Duration::from_micros((took_ms * SETTLING_US_PER_MS).clamp(SETTLING_US.0, SETTLING_US.1)));
        for (_, slot) in strays {
            if let Some(r) = remotes.get_mut(&slot) {
                r.puppet.settle();
            }
            if start.elapsed() >= most {
                break;
            }
        }
    }
    // Une marionnette attend sa place, tenue ici par un personnage de mon jeu (un passant, jamais une autre marionnette) : il
    // descend, le serveur l'a donnée à son joueur.
    for x in blockers {
        if remotes.values().any(|r| r.puppet.entity() == Some(x)) || me == Some(x) {
            continue;
        }
        game::leave_vehicle(x);
        tracing::info!(target: "macca_bridge", "véhicules : {:?} (entité {:x}) tenait la place d'un joueur : il descend", population.netid_of(x), x[0]);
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
    // La population : celle de mon fournisseur, ou la mienne, partagée autour de moi et de ceux qui me suivent ; la mienne coupée
    // quand je reçois celle d'un autre.
    let Some(me) = me else { return };
    let person = |id: NetId| players.contains(&id);
    let players_at: Vec<(NetId, [f32; 3])> = remotes.values().filter(|r| person(r.netid)).filter_map(|r| r.poses.back().map(|p| (r.netid, p.position))).collect();
    let copies: Vec<Ref> = remotes.values().filter_map(|r| r.puppet.entity()).collect();
    super::publish_players(remotes.values().filter_map(|r| Some((*s.numbers.get(&r.netid)?, r.puppet.entity()?))));
    let mut exclude = copies.clone();
    exclude.extend(vehicles.values().filter_map(RemoteVehicle::entity));
    exclude.extend(mine.values().copied());
    exclude.extend(s.drive_requests.pending.map(|(v, _)| v));
    exclude.extend(super::leaving());
    let netid_of_vehicle = |v: Ref| -> Option<NetId> {
        mine.iter().find(|&(_, &l)| l == v).map(|(&id, _)| id).or_else(|| vehicles.values().find(|o| o.entity() == Some(v)).map(|o| o.netid))
    };
    let inside = game::vehicle_of(me);
    if super::ride::tracing_on() {
        let leaving = ride.leaving(local_ms);
        trace_seats(&mut ride.trace, me, inside.filter(|&v| netid_of_vehicle(v).is_some()), &netid_of_vehicle, seats, players, remotes, leaving, local_ms);
    }
    let around = super::population::Around {
        me, my_id: s.me.map(|m| m.0), players: &players_at, exclude: &exclude, copies: &copies, vehicles: &netid_of_vehicle, inside, time_ms: now.ms() as u32,
    };
    population.update(&NetLink(&**net), &around, (now.tick, now.offset_us), local_ms);
    if local_ms >= lent.1 {
        lent.1 = local_ms + LEND_EVERY_MS;
        // Autour de moi et des autres joueurs : c'est peut-être l'un d'eux qui frappe un de mes passants.
        let spots: Vec<[f32; 3]> = std::iter::once(here).chain(remotes.values().filter(|r| person(r.netid)).filter_map(|r| r.poses.back().map(|p| p.position))).collect();
        lend(&mut lent.0, population, me, &spots, local_ms);
    }
}

/// Qui le serveur met à cette place d'un véhicule : un joueur (vrai), un passant (faux), personne.
fn seat_holder(seats: &HashMap<NetId, (NetId, i8)>, players: &std::collections::HashSet<NetId>, vehicle: NetId, seat: i8) -> Option<bool> {
    seats.iter().find(|&(_, place)| *place == (vehicle, seat)).map(|(ped, _)| players.contains(ped))
}

/// Le NetId d'un véhicule d'ici : le mien, la copie de celui d'un autre, ou un de ma population. Les copies que j'ai conduites :
/// elles sont devenues des véhicules de mon jeu ([`State::mine`]). Retirées par le serveur (`Remove`), elles partent de mon jeu
/// aussi ; sinon une voiture supprimée pour tous restait chez son dernier conducteur. Un instant après : un `Create` peut suivre.
/// Le serveur retire aussi de ma vue la voiture dont je prends le volant : ce retrait-là ne compte pas.
#[derive(Default)]
struct Borrowed(HashMap<NetId, Option<u64>>);

const BORROWED_MS: u64 = 1000;

impl Borrowed {
    /// Une copie que je conduis, ou une des miennes que le serveur me renvoie.
    fn here(&mut self, id: NetId, copy: bool) {
        match self.0.get_mut(&id) {
            Some(gone) => *gone = None,
            None if copy => {
                self.0.insert(id, None);
            }
            None => {}
        }
    }

    fn removed(&mut self, id: NetId, now_ms: u64, driven: Option<NetId>) {
        if let Some(gone) = self.0.get_mut(&id).filter(|_| driven != Some(id)) {
            gone.get_or_insert(now_ms);
        }
    }

    /// Celles à ôter de mon jeu, sans celle que je conduis (`driven`).
    fn due(&mut self, now_ms: u64, driven: Option<NetId>) -> Vec<NetId> {
        let due = |id: &NetId, gone: &Option<u64>| Some(*id) != driven && gone.is_some_and(|at| now_ms >= at + BORROWED_MS);
        let all: Vec<NetId> = self.0.iter().filter(|(id, gone)| due(id, gone)).map(|(id, _)| *id).collect();
        self.0.retain(|id, _| !all.contains(id));
        all
    }
}

fn vehicle_netid(mine: &HashMap<NetId, Ref>, vehicles: &HashMap<u16, RemoteVehicle>, population: &super::population::Population, v: Ref) -> Option<NetId> {
    let own = mine.iter().find(|&(_, &local)| local == v).map(|(&id, _)| id);
    own.or_else(|| vehicles.values().find(|o| o.entity() == Some(v)).map(|o| o.netid)).or_else(|| population.netid_of(v))
}

/// La marionnette du joueur que le serveur met au volant de ce véhicule.
fn wheel_puppet(vehicle: NetId, seats: &HashMap<NetId, (NetId, i8)>, players: &std::collections::HashSet<NetId>, remotes: &HashMap<u16, Remote>) -> Option<Ref> {
    let (ped, _) = seats.iter().find(|&(ped, place)| *place == (vehicle, -1) && players.contains(ped))?;
    remotes.values().find(|r| r.netid == *ped)?.puppet.entity()
}

/// Une image du relevé des places (`MACCA_SEAT_TRACE`) : `inside`, mon véhicule s'il est partagé.
#[allow(clippy::too_many_arguments)]
fn trace_seats(
    trace: &mut super::ride::Trace,
    me: Ref,
    inside: Option<Ref>,
    netid_of_vehicle: &dyn Fn(Ref) -> Option<NetId>,
    seats: &HashMap<NetId, (NetId, i8)>,
    players: &std::collections::HashSet<NetId>,
    remotes: &HashMap<u16, Remote>,
    ordered_exit: bool,
    local_ms: u64,
) {
    use super::ride::{Seen, Who};
    trace.frame(inside, local_ms, |v| {
        let driver = netid_of_vehicle(v).and_then(|id| wheel_puppet(id, seats, players, remotes));
        Seen {
            seat: game::seat(me).unwrap_or(-3),
            jacking: game::ride::jacking(me),
            target: Who::of(game::ride::jack_target(me), me, driver),
            tasks: super::ride::watched_tasks(me),
            wheel: Who::of(game::ride::occupant(v, -1), me, driver),
            driver_mission: driver.and_then(game::ride::mission_entity),
            driver_jacked: driver.is_some_and(game::ride::being_jacked),
            ordered_exit,
        }
    });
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
    let active = |e| close.iter().any(|c| c.0 == e) || game::fallen(e) || game::melee_action(e) || game::attached_to(e) == Some(me);
    choose_guests(lent, &around, now_ms, active, skeleton::lend);
}

fn choose_guests(
    lent: &mut Vec<(Ref, NetId, u64)>, around: &[(Ref, NetId)], now_ms: u64,
    active: impl Fn(Ref) -> bool, mut give: impl FnMut(u32, Option<Ref>, NetId),
) {
    let before: [_; skeleton::GUESTS] = std::array::from_fn(|i| lent.get(i).copied());
    for &(e, id) in around.iter().take(12) {
        if active(e) {
            lent.retain(|l| l.0 != e);
            lent.push((e, id, now_ms + LEND_MS));
        }
    }
    lent.retain(|&(e, id, until)| now_ms < until && around.contains(&(e, id)));
    // Les derniers à bouger d'abord.
    lent.sort_by_key(|l| std::cmp::Reverse(l.2));
    static TOLD: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    if TOLD.swap(lent.len(), std::sync::atomic::Ordering::Relaxed) != lent.len() {
        tracing::info!(target: "macca_bridge", "population : {} corps de passants partent avec le mien", lent.len().min(skeleton::GUESTS));
    }
    for (which, old) in before.into_iter().enumerate() {
        let guest = lent.get(which);
        // Le jeu met en cache la référence locale. La retirer avant de redonner
        // le même passant sous une nouvelle identité réseau.
        if let (Some((e, id, _)), Some(&(next, netid, _))) = (old, guest)
            && e == next && id != netid
        {
            give(which as u32, None, NetId::NONE);
        }
        give(which as u32, guest.map(|g| g.0), guest.map_or(NetId::NONE, |g| g.1));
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
    fn take(&mut self, by: NetId, release: super::loose::Release) -> Option<Ref> {
        self.remotes.values_mut().find(|r| r.netid == by)?.puppet.give(release)
    }

    fn restore(&mut self, by: NetId, release: super::loose::Release, object: Ref, now_ms: u64) -> bool {
        self.remotes.values_mut().find(|r| r.netid == by)
            .is_some_and(|r| r.puppet.restore_held(release, object, now_ms))
    }

    fn holds(&self, by: NetId, model: u64) -> bool {
        self.remotes.values().find(|r| r.netid == by).is_some_and(|r| r.puppet.holds(model))
    }

    fn shown(&self, by: NetId) -> u64 {
        self.others.iter().find(|o| o.id == by).map_or(self.shown, |o| o.shown_ms)
    }
}

/// Une copie à cette distance est menée au plus une fois par autant de millisecondes (0 : à chaque image) ; son rail tient 150 ms
/// sans elle. Comptée en images (une sur trois de loin), la même règle le faisait lâcher sous vingt images par seconde. Un joueur
/// se regarde de plus loin qu'un passant.
fn led_every_ms(away_m: f32, person: bool) -> u64 {
    let (near, far) = if person { (60.0, 120.0) } else { (25.0, 60.0) };
    if away_m < near {
        0
    } else if away_m < far {
        30
    } else {
        45
    }
}

/// Même ordre de recherche pour les places et les personnages debout sur un véhicule.
fn local_vehicle(id: NetId, mine: &HashMap<NetId, Ref>, vehicles: &HashMap<u16, RemoteVehicle>, shared: impl FnOnce(NetId) -> Option<Ref>) -> Option<Ref> {
    mine.get(&id).copied()
        .or_else(|| vehicles.values().find(|v| v.netid == id).and_then(RemoteVehicle::entity))
        .or_else(|| shared(id))
}

/// La copie adoptée vient de disparaître du jeu. Son ancienne référence, prioritaire
/// dans mine, masquerait l'absence de véhicule à tous ses occupants.
fn forget_missing_vehicle(mine: &mut HashMap<NetId, Ref>, id: NetId, previous: Ref) {
    if mine.get(&id) == Some(&previous) {
        mine.remove(&id);
    }
}

/// Les modèles à demander au jeu et le prochain à naître, véhicules et personnages ensemble (`births`). Ma position n'est lue que si l'un d'eux attend.
fn give_turn(
    remotes: &mut HashMap<u16, Remote>,
    vehicles: &mut HashMap<u16, RemoteVehicle>,
    seats: &HashMap<NetId, (NetId, i8)>,
    players: &std::collections::HashSet<NetId>,
    driving: Option<(NetId, u32)>,
) {
    let cars = vehicles.iter().filter(|(_, v)| driving.is_none_or(|d| d.0 != v.netid)).filter_map(|(&slot, v)| {
        let (stage, at) = (v.stage()?, v.place()?);
        let carries = seats.iter().any(|(ped, place)| place.0 == v.netid && players.contains(ped));
        Some(Waiting { who: Birth::Vehicle(slot), rank: if carries { Rank::PlayersCar } else { Rank::Other }, at, stage })
    });
    // Un modèle encore recherché ne prend le tour de personne.
    let peds = remotes.iter().filter(|(_, r)| r.unknown.is_none()).filter_map(|(&slot, r)| {
        let (stage, at) = (r.puppet.stage()?, r.poses.back().map(|p| p.position).or(r.first.map(|p| p.position))?);
        Some(Waiting { who: Birth::Ped(slot), rank: if players.contains(&r.netid) { Rank::Player } else { Rank::Other }, at, stage })
    });
    let waiting: Vec<Waiting> = cars.chain(peds).collect();
    if waiting.is_empty() {
        return;
    }
    let (models, next) = births::choose(game::player_ped().and_then(game::coords).unwrap_or_default(), waiting);
    models.into_iter().for_each(crate::models::ask);
    for (&slot, v) in vehicles.iter_mut() {
        v.set_turn(next == Some(Birth::Vehicle(slot)));
    }
    for (&slot, r) in remotes.iter_mut() {
        r.puppet.set_turn(next == Some(Birth::Ped(slot)));
    }
}

/// Un mandat redit ne doit jamais relancer une séquence déjà acceptée.
pub(super) fn renew_epoch(current: &mut u32, sequence: &mut u32, epoch: u32) -> bool {
    if epoch == 0 || epoch.wrapping_sub(*current) as i32 <= 0 {
        return false;
    }
    (*current, *sequence) = (epoch, 0);
    true
}

impl State {
    fn leave_instance(&mut self) {
        // Le pont peut lire la fin d'une mission et le début de la suivante dans
        // la même image. Les événements en attente appartiennent à l'ancien monde.
        self.hits.clear();
        self.strikes.clear();
        self.life = LocalLife::default();
        self.held_sent = None;
        self.held.clear();
        self.doors.leave_instance();
        self.loose.leave_instance();
        for which in 0..self.lent.0.len().min(skeleton::GUESTS) {
            skeleton::lend(which as u32, None, NetId::NONE);
        }
        self.lent.0.clear();
        self.lent.1 = 0;
    }

    fn apply(&mut self, m: EntityMessage) {
        match m {
            EntityMessage::Welcome { netid, epoch } => {
                tracing::info!(target: "macca_bridge", "marionnettes : mon personnage est {netid:?}, mandat {epoch}");
                if self.me.is_none() {
                    // Avant l'arrivée des autres : leurs modèles se reconnaissent tout de suite.
                    crate::models::refresh();
                } else {
                    self.held_sent = None;
                }
                if self.me != Some((netid, epoch)) {
                    if self.me.is_some() {
                        self.leave_instance();
                    }
                    self.sequence = 0;
                    self.population.reset(&NetLink(&*self.net));
                    // Le nouveau serveur le redit s'il le permet (`Rules`).
                    push::allow(false);
                    self.objects.drop_mine().into_iter().for_each(game::delete_object);
                }
                self.me = Some((netid, epoch));
                self.clip.refresh();
                self.phone.refresh();
                self.model_sent = None;
                self.look_sent = None;
                (self.car_look_sent, self.car_wear_sent, self.car_parts_sent) = (None, None, None);
                self.clothes_sent = None;
                self.appearance_sent = Default::default();
                (self.opacity_sent, self.car_opacity_sent, self.moisture_sent, self.style_sent) = (u8::MAX, None, (0, 0), (0, 0));
                self.frozen_sent = false;
                self.builds_sent.clear();
            }
            EntityMessage::Create { netid, kind: KIND_OBJECT, model, owner, pose: macca_sync::Pose::Vehicle(pose), .. } => {
                self.owners.insert(netid, owner);
                self.objects.told(netid, model, &pose);
            }
            EntityMessage::Create { netid, epoch, kind, model, slot, pose, owner, .. } => {
                let original = if kind == KIND_VEHICLE {
                    self.vehicles.values().find(|v| v.netid == netid).and_then(RemoteVehicle::original)
                } else {
                    None
                };
                self.drop_netid(netid, Some(slot));
                if slot == NO_SLOT || self.me.is_some_and(|(id, _)| id == netid) {
                    return;
                }
                self.owners.insert(netid, owner);
                if kind == KIND_VEHICLE {
                    // Une voiture à l'arrêt : peut-être une garée de mon fournisseur, que mon jeu a aussi.
                    let parked = match pose {
                        macca_sync::Pose::Vehicle(v) if v.velocity.iter().map(|&c| f32::from(c).powi(2)).sum::<f32>() < 2500.0 => Some(v.position),
                        _ => None,
                    };
                    self.create_vehicle(netid, model, slot, original, parked);
                    // Créée par un script du serveur, et jamais conduite : personne n'a d'apparence à en dire, elle naît tout de suite.
                    if let Some(v) = self.vehicles.get_mut(&slot).filter(|_| owner == 0 && epoch == 1) {
                        v.has_no_look();
                    }
                    return;
                }
                if kind != KIND_PED {
                    self.net.release(slot, netid);
                    return;
                }
                if let Some(old) = self.remotes.get(&slot) {
                    self.drop_netid(old.netid, Some(slot));
                }
                // Pas encore dit par son joueur (0) : le modèle d'essai ; inconnu ici : recherché encore un peu.
                let known = if model == 0 { None } else { crate::models::joaat_of(model) };
                let unknown = (known.is_none() && model != 0).then_some((model, 0, MODEL_TRIES));
                let joaat = known.unwrap_or_else(|| joaat(TEST_MODEL));
                tracing::info!(target: "macca_bridge", "marionnettes : {netid:?} arrive (case {slot}, modèle {model:#x}, empreinte {joaat:#x}{})", if unknown.is_some() { ", recherché" } else { "" });
                // La liaison écarte déjà ces poses de la case, mais le Create
                // contient aussi sa propre copie. Attendre alors la première pose valide.
                let first = match pose {
                    macca_sync::Pose::Ped(p) if epoch != 0 && p.header.netid == netid && p.header.epoch == epoch => Some(p),
                    _ => None,
                };
                // Une des miennes, qu'un autre joueur simule maintenant : la vraie suit ses poses, sans renaître.
                let puppet = match self.population.original(netid) {
                    Some(e) => Puppet::adopt(joaat, e),
                    None => Puppet::new(joaat),
                };
                self.remotes.insert(slot, Remote { netid, puppet, poses: VecDeque::new(), bodies: skeleton::film_of(netid), delay: Delay::default(), transits: VecDeque::new(), last: None, first, unknown, armed: 0, substitute: false, seen: None, turn: None, led: 0 });
            }
            EntityMessage::Remove { netid } => {
                self.borrowed.removed(netid, self.start.elapsed().as_millis() as u64, self.my_vehicle.as_ref().map(|v| v.netid));
                self.population.unseen(netid);
                // Celle qu'il me confie ne m'est plus montrée ; sa copie naît encore ici, elle me reste ([`State::take_born`]).
                if !self.awaited.contains_key(&netid) {
                    self.drop_netid(netid, None);
                }
            }
            EntityMessage::Seat { ped, vehicle, seat } => {
                if self.me.is_some_and(|(id, _)| id == ped) {
                    let Some(me) = game::player_ped() else { return };
                    match game::vehicle_of(me).filter(|&v| self.vehicle_of(vehicle) == Some(v)) {
                        // La place que j'ai prise à un autre ne m'est pas donnée : il a résisté, ou il est parti.
                        Some(_) if seat == -3 => {
                            tracing::info!(target: "macca_bridge", "véhicules : ma place dans {vehicle:?} est refusée, je redescends");
                            game::leave_vehicle(me);
                            self.ride.exit_ordered(self.start.elapsed().as_millis() as u64);
                        }
                        // La place demandée est à un autre joueur : le serveur me redit la mienne, j'y retourne.
                        Some(v) if seat >= -1 && game::seat(me) != Some(i32::from(seat)) => {
                            if game::ride::occupant(v, seat).is_none() {
                                game::into_vehicle(me, v, seat);
                            }
                            tracing::info!(target: "macca_bridge", "véhicules : la place demandée dans {vehicle:?} est à un autre, je reviens à la {seat}");
                            let local_ms = self.start.elapsed().as_millis() as u64;
                            self.ride.notice("macca.seats.back", local_ms);
                        }
                        _ => {}
                    }
                    return;
                }
                if seat == -3 || vehicle.is_none() {
                    self.seats.remove(&ped);
                    if let Some(r) = self.remotes.values_mut().find(|r| r.netid == ped) {
                        r.puppet.cancel_boarding();
                    }
                } else {
                    self.seats.insert(ped, (vehicle, seat));
                }
            }
            EntityMessage::Driving { vehicle, epoch } => self.confirm_drive(vehicle, epoch, None),
            EntityMessage::DrivingNew { vehicle, epoch, token } => self.confirm_drive(vehicle, epoch, Some(token)),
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
            EntityMessage::VehicleParts { vehicle, parts } => {
                if self.car_parts.insert(vehicle, parts) != Some(parts) {
                    tracing::info!(target: "macca_bridge", "véhicules : {vehicle:?} : {} pièce(s) posée(s) par un script, {} retirée(s)", parts.fitted().len(), parts.bare().len());
                }
            }
            EntityMessage::VehicleWear { vehicle, wear } => {
                // Les portières qu'un autre joueur ouvre pour monter dans une voiture que je simule (`World::door_owner`).
                if let Some(v) = self.simulated(vehicle) {
                    if super::vehicle_wear::take_doors(v, &wear) > 0 {
                        tracing::info!(target: "macca_bridge", "véhicules : {vehicle:?}, un autre joueur y monte : ses portières {:?}", wear.doors);
                    }
                    return;
                }
                if self.car_wears.insert(vehicle, wear) != Some(wear) {
                    tracing::debug!(target: "macca_bridge", "véhicules : {vehicle:?} : {wear:?}");
                }
            }
            EntityMessage::Aim { ped, point } => {
                self.aims.insert(ped, (point, self.start.elapsed().as_millis() as u64));
            }
            EntityMessage::Strike { ped, target, key } => {
                if !self.life.dead || self.me.is_none_or(|(me, _)| me != target && me != ped) {
                    self.strikes.push((ped, target, key));
                }
            }
            EntityMessage::Board { ped, vehicle, seat, .. } => {
                let local_ms = self.start.elapsed().as_millis() as u64;
                // Ma place : le jeu joue la lutte à la portière, et me propose de résister. Sinon son corps copié y monte
                // (`Aboard`), la lutte pour la place d'un passant de ma population comprise : son issue vient avec `Evict`.
                let mine = game::player_ped().and_then(game::place_taken);
                let Some(v) = self.vehicle_of(vehicle) else { return };
                if mine == Some((v, seat))
                    && let Some(r) = self.remotes.values_mut().find(|r| r.netid == ped)
                {
                    r.puppet.board(v, seat, local_ms);
                }
            }
            EntityMessage::Evict { ped, vehicle, seat, by } => {
                let local_ms = self.start.elapsed().as_millis() as u64;
                // Un joueur a pris chez lui la place de mon passant : ici sa marionnette l'en tire par la prise du jeu, sinon il descend seul.
                let (Some(npc), Some(v)) = (self.population.entity_of(ped), self.vehicle_of(vehicle)) else { return };
                if game::vehicle_of(npc) != Some(v) {
                    return;
                }
                let pulled = self.remotes.values_mut().find(|r| r.netid == by).is_some_and(|r| r.puppet.pull(v, seat, local_ms));
                if !pulled {
                    game::leave_vehicle(npc);
                }
                tracing::info!(target: "macca_bridge", "population : {by:?} a pris la place {seat} de mon passant {ped:?} : il descend{}", if pulled { ", tiré par sa marionnette" } else { " seul" });
            }
            EntityMessage::Rules { flags } => {
                push::allow(flags & macca_sync::rules::PUSHES != 0);
                let carjack = flags & macca_sync::rules::CARJACK != 0;
                self.ride.set_carjack(carjack);
                tracing::info!(target: "macca_bridge", "véhicules : ce serveur {} de prendre la place d'un autre joueur", if carjack { "permet" } else { "ne permet pas" });
            }
            // Rangée dès son arrivée (`skeleton::arrived`), jamais par ici.
            EntityMessage::Body { .. } => {}
            EntityMessage::Clip { ped, clip } => {
                let local_ms = self.start.elapsed().as_millis() as u64;
                if let Some(r) = self.remotes.values_mut().find(|r| r.netid == ped) {
                    r.puppet.clip(clip, local_ms);
                }
            }
            EntityMessage::Clips { ped, time_ms, clips } => {
                if let Some(r) = self.remotes.values_mut().find(|r| r.netid == ped) {
                    r.puppet.schedule_clips(time_ms, clips);
                }
            }
            EntityMessage::Act { ped, act } => {
                // Instantané d'entrée en portée, expiration serveur ou ancien format.
                if macca_sync::acts::phone_mode(act).is_some() && let Some(carry) = self.held.get_mut(&ped) {
                    carry.clear_phone();
                }
                if let Some(r) = self.remotes.values_mut().find(|r| r.netid == ped) {
                    r.puppet.act(act);
                }
            }
            EntityMessage::PhoneAt { ped, act, epoch, time_ms } => {
                if self.carry_source(ped, epoch) && macca_sync::acts::phone_mode(act).is_some() {
                    self.held.entry(ped).or_default().phone(epoch, time_ms, act);
                }
            }
            EntityMessage::Hit { ped, from, damage, weapon } | EntityMessage::HitAt { ped, from, damage, weapon, .. } => {
                let since_ms = self.start.elapsed().as_millis() as u64;
                let stamp = if let EntityMessage::HitAt { stamp, .. } = m { Some(stamp) } else { None };
                let hit = PendingHit { ped, from, damage, weapon, stamp, since_ms };
                if self.accepts_hit(&hit) {
                    self.hits.push(hit);
                }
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
                self.held.entry(ped).or_default().snapshot(held);
            }
            EntityMessage::HeldAt { ped, held, epoch, time_ms } => {
                if self.carry_source(ped, epoch) {
                    self.held.entry(ped).or_default().items(epoch, time_ms, held);
                }
            }
            EntityMessage::Clothes { ped, pieces } => {
                if self.me.is_some_and(|(id, _)| id == ped) {
                    return;
                }
                if self.clothes.insert(ped, pieces) != Some(pieces) {
                    tracing::info!(target: "macca_bridge", "marionnettes : {ped:?} : {} pièces de vêtement", pieces.as_slice().len());
                }
            }
            EntityMessage::ObjectAt { netid, alpha, position, rotation } => {
                if !self.objects.shown_by_the_server(netid, alpha) {
                    self.opacities.insert(netid, alpha);
                }
                self.objects.moved(netid, (position, rotation.map(macca_sync::angle_to_radians)), None);
            }
            EntityMessage::ObjectOn { netid, alpha, on } => {
                if !self.objects.shown_by_the_server(netid, alpha) {
                    self.opacities.insert(netid, alpha);
                }
                self.objects.attached(netid, on);
            }
            EntityMessage::Opacity { entity, alpha } if self.objects.shown_by_the_server(entity, alpha) => {}
            EntityMessage::Opacity { entity, alpha } => {
                tracing::info!(target: "macca_bridge", "synchro : {entity:?} : opacité {alpha}");
                self.opacities.insert(entity, alpha);
            }
            EntityMessage::Style { ped, motion, pace } => {
                self.styles.insert(ped, (motion, f32::from(pace) / super::population::PACE_STEPS));
            }
            EntityMessage::Frozen { entity, on } => {
                if on {
                    self.frozen.insert(entity);
                    self.thawed.remove(&entity);
                } else if self.frozen.remove(&entity) {
                    self.thawed.insert(entity, None);
                }
            }
            EntityMessage::Moisture { ped, wet, sweat } => {
                tracing::info!(target: "macca_bridge", "synchro : {ped:?} : mouillure {wet}, sueur {sweat}");
                self.moistures.insert(ped, (wet, sweat));
            }
            EntityMessage::Appearance { ped, part, pieces } => {
                if self.me.is_some_and(|(id, _)| id == ped) {
                    return;
                }
                let Some(had) = self.appearances.entry(ped).or_default().get_mut(usize::from(part)) else { return };
                if had.replace(pieces) != Some(pieces) {
                    tracing::info!(target: "macca_bridge", "marionnettes : {ped:?} : {} pièces d'apparence (part {part})", pieces.as_slice().len());
                }
            }
            EntityMessage::Player { ped, player } => {
                self.players.insert(ped);
                self.numbers.insert(ped, player);
            }
            EntityMessage::VehicleHit { vehicle, tyres, windows } => {
                let shared = self.population.entity_of(vehicle);
                if let Some(v) = self.mine.get(&vehicle).copied().or(shared) {
                    vehicle_wear::suffer(v, tyres, windows);
                    self.population.look_again(v);
                    tracing::info!(target: "macca_bridge", "véhicules : on tire sur ma voiture {vehicle:?} : pneus {tyres:#b}, vitres {windows:#b}");
                }
            }
            EntityMessage::Spawned { token, netid, epoch } => {
                if !self.objects.numbered(token, netid) {
                    self.population.spawned(&NetLink(&*self.net), token, netid, epoch);
                }
            }
            EntityMessage::Source { ped, provider } => self.population.source(ped, provider, self.me.map(|m| m.0)),
            EntityMessage::Release { netid } if self.objects.release(netid, self.start.elapsed().as_millis() as u64) => {
                tracing::info!(target: "macca_bridge", "objets : {netid:?} n'est plus tenu par mes scripts");
            }
            EntityMessage::Release { netid } => {
                self.awaited.remove(&netid);
                if self.population.release(&NetLink(&*self.net), netid) {
                    tracing::info!(target: "macca_bridge", "population : {netid:?} passée à un autre joueur");
                }
            }
            EntityMessage::SpawnRefused { token, reason } => {
                if !self.objects.refused(token, reason) {
                    self.population.refused(token, reason);
                }
            }
            EntityMessage::Scripted { netid, resource } => {
                self.scripts.insert(netid, resource);
            }
            EntityMessage::Owner { netid, owner } => {
                self.owners.insert(netid, owner);
            }
            EntityMessage::Despawn { netid } => {
                if let Some(e) = self.objects.ended(netid) {
                    game::delete_object(e);
                }
                if let Some((e, kind)) = self.population.ended(&NetLink(&*self.net), netid) {
                    tracing::info!(target: "macca_bridge", "scripts : {netid:?} supprimée par le serveur, ôtée de mon jeu");
                    super::take_away(e, kind == KIND_VEHICLE);
                }
                if self.awaited.contains_key(&netid) {
                    self.drop_netid(netid, None);
                }
            }
            // Changement d'instance déjà effectué par le serveur. Lui seul envoie ce
            // renouvellement au propriétaire, avant les prochaines poses locales.
            EntityMessage::Ownership { netid, epoch, owner, .. } => {
                if owner == 0 {
                    return;
                }
                let resource = self.scripts.get(&netid).copied().unwrap_or(0);
                if let Some(taken) = self.objects.take(netid, resource) {
                    tracing::info!(target: "macca_bridge", "objets : {netid:?} confié à mes scripts : {taken}");
                    if !taken {
                        self.net.send_message(&EntityMessage::Release { netid });
                    }
                } else if let Some((_, current)) = self.me.as_mut().filter(|(id, _)| *id == netid) {
                    if renew_epoch(current, &mut self.sequence, epoch) {
                        self.leave_instance();
                        self.clip.refresh();
                        self.phone.refresh();
                    }
                } else if let Some(car) = self.my_vehicle.as_mut().filter(|v| v.netid == netid) {
                    if renew_epoch(&mut car.epoch, &mut car.sequence, epoch) {
                        for copy in self.vehicles.values_mut().filter(|v| v.netid == netid) {
                            copy.keep_local(car.local, epoch);
                        }
                    }
                } else if self.population.returned(netid) {
                    tracing::debug!(target: "macca_bridge", "population : {netid:?} vient d'être rendue, pas reprise");
                } else if !self.population.renew(netid, epoch) {
                    self.inherit(netid, epoch);
                }
            }
            EntityMessage::PedModel { .. }
            | EntityMessage::Drive { .. }
            | EntityMessage::DriveNew { .. }
            | EntityMessage::Parked { .. }
            | EntityMessage::Spawn { .. }
            | EntityMessage::SpawnScripted { .. }
            | EntityMessage::Control { .. }
            | EntityMessage::Push { .. } => {}
        }
    }

    /// Son joueur est parti ou s'est éloigné : la copie que j'en ai devient de ma population, à sa place, sans renaître.
    fn inherit(&mut self, netid: NetId, epoch: u32) {
        // Une copie que j'ai conduite redevient une des miennes : le `Remove` qui suit ce mandat ne doit pas l'ôter de mon jeu.
        self.borrowed.0.remove(&netid);
        self.mine.remove(&netid);
        let ped = self.remotes.iter().find(|(_, r)| r.netid == netid).map(|(&slot, _)| slot);
        let car = self.vehicles.iter().find(|(_, v)| v.netid == netid).map(|(&slot, _)| slot);
        let script = self.scripts.get(&netid).copied();
        // La voiture garée que j'ai bousculée : hors des règles de la foule, comme celle d'un script, jusqu'à ce qu'elle s'arrête.
        if self.pushing.remove(&netid).is_some() && car.is_some() {
            self.inherit_scripted(netid, epoch, ped, car, script.or(Some(0)));
            return self.population.pushed(netid);
        }
        if script.is_some() || (ped.is_none() && car.is_none() && self.population.is_handed(netid)) {
            return self.inherit_scripted(netid, epoch, ped, car, script);
        }
        let (entity, kind) = if let Some(slot) = ped {
            let mut r = self.remotes.remove(&slot).expect("trouvée");
            let walking = r.poses.back().is_some_and(|p| p.gait != driver::Gait::Still && !p.dead);
            self.net.release(slot, netid);
            self.seats.remove(&netid);
            self.looks.remove(&netid);
            self.aboards.remove(&netid);
            self.held.remove(&netid);
            self.clothes.remove(&netid);
            self.appearances.remove(&netid);
            self.opacities.remove(&netid);
            self.moistures.remove(&netid);
            self.frozen.remove(&netid);
            self.thawed.remove(&netid);
            self.builds.remove(&netid);
            let e = r.puppet.hand_over();
            if let Some(e) = e {
                game::crowd::free(e, walking);
            }
            (e, KIND_PED)
        } else if let Some(slot) = car {
            let mut v = self.vehicles.remove(&slot).expect("trouvée");
            self.net.release(slot, netid);
            self.car_looks.remove(&netid);
            self.car_wears.remove(&netid);
            self.opacities.remove(&netid);
            self.frozen.remove(&netid);
            self.thawed.remove(&netid);
            let e = v.hand_over();
            self.hand_parts(netid, e);
            (e, KIND_VEHICLE)
        } else {
            (None, KIND_PED)
        };
        let taken = entity.is_some_and(|e| self.population.inherit(&NetLink(&*self.net), e, kind, netid, epoch));
        if !taken && entity.is_none() {
            // Rien de lui ici : je ne peux pas le simuler. Le serveur le retire pour tous.
            self.population.give_back(&NetLink(&*self.net), netid);
        }
        tracing::info!(target: "macca_bridge", "population : {netid:?} reprise d'un joueur parti : {taken}");
    }

    /// Une copie devient la mienne : je la dis aux autres seulement une fois qu'elle a toutes les pièces que l'autre avait changées.
    fn hand_parts(&mut self, netid: NetId, e: Option<Ref>) {
        if let Some((parts, e)) = self.car_parts.remove(&netid).zip(e) {
            vehicle_look::set_parts(e, &parts);
        }
    }

    /// Celles dont la copie est née depuis : à moi ; celles qui se font trop attendre : au serveur, pour un autre.
    fn take_born(&mut self, now_ms: u64) {
        let ready: Vec<(NetId, u32, bool)> = self.awaited.iter()
            .map(|(&id, &(epoch, since))| (id, epoch, self.is_born(id), since))
            .filter(|&(_, _, born, since)| born || now_ms >= since + BIRTH_MS)
            .map(|(id, epoch, born, _)| (id, epoch, born)).collect();
        for (netid, epoch, born) in ready {
            self.awaited.remove(&netid);
            if born {
                self.inherit(netid, epoch);
            } else {
                // Le serveur me la remontrera, puisqu'elle n'est plus à moi.
                self.drop_netid(netid, None);
                self.net.send_message(&EntityMessage::Release { netid });
                tracing::info!(target: "macca_bridge", "scripts : {netid:?} n'est pas née ici à temps, à un autre joueur");
            }
        }
    }

    fn is_born(&self, netid: NetId) -> bool {
        let ped = self.remotes.values().find(|r| r.netid == netid).map(|r| r.puppet.entity().is_some());
        ped.or_else(|| self.vehicles.values().find(|v| v.netid == netid).map(|v| v.entity().is_some())).unwrap_or(false)
    }

    /// L'entité de script d'un autre passe à moi : la copie que j'en ai, telle quelle, attend les ordres d'un script. Pas encore née ici : dès qu'elle l'est
    /// ([`State::take_born`]). Plus de case : le serveur la donne à un autre, et je garde ma copie.
    fn inherit_scripted(&mut self, netid: NetId, epoch: u32, ped: Option<u16>, car: Option<u16>, script: Option<u32>) {
        let here = ped.map(|slot| self.remotes[&slot].puppet.entity()).or_else(|| car.map(|slot| self.vehicles[&slot].entity()));
        if here == Some(None) && self.population.has_script_slot() {
            let now_ms = self.start.elapsed().as_millis() as u64;
            self.awaited.entry(netid).or_insert((epoch, now_ms)).0 = epoch;
            return;
        }
        if here == Some(None) || !self.population.has_script_slot() || (here.is_none() && !self.population.is_handed(netid)) {
            self.net.send_message(&EntityMessage::Release { netid });
            tracing::info!(target: "macca_bridge", "scripts : {netid:?} ne peut pas être simulée ici, à un autre joueur");
            return;
        }
        let (kind, copy) = if let Some(slot) = ped {
            let mut r = self.remotes.remove(&slot).expect("trouvée");
            let e = r.puppet.hand_over();
            if let Some(e) = e {
                if game::vehicle_of(e).is_none() {
                    game::clear_tasks(e);
                }
                game::set_invincible(e, false);
                game::set_can_fall(e, true);
            }
            self.net.release(slot, netid);
            (KIND_PED, e)
        } else if let Some(slot) = car {
            let mut v = self.vehicles.remove(&slot).expect("trouvée");
            self.net.release(slot, netid);
            let e = v.hand_over();
            self.hand_parts(netid, e);
            (KIND_VEHICLE, e)
        } else {
            (0, None)
        };
        let back = self.population.handed_back(netid);
        self.drop_netid(netid, None);
        let taken = match (copy.or(back.map(|b| b.0)), script.or(back.map(|b| b.2))) {
            (Some(e), Some(resource)) => self.population.inherit_scripted(e, back.map_or(kind, |b| b.1), resource, netid, epoch),
            _ => false,
        };
        tracing::info!(target: "macca_bridge", "scripts : {netid:?} est maintenant simulée ici : {taken}");
    }

    /// Ce que les scripts ont demandé depuis l'image d'avant ; avant l'accueil du serveur, rien ne part.
    fn answer_scripts(&mut self, local_ms: u64) {
        if self.me.is_none() {
            return;
        }
        for ask in std::mem::take(&mut *ASKS.lock().unwrap_or_else(|e| e.into_inner())) {
            match ask {
                // Déjà partagée à un autre titre (moi, la voiture que je conduis, un passant, la copie d'un autre) : rien à demander.
                Ask::Share(e, _) if game::player_ped() == Some(e) || self.netid_of(e).or_else(|| self.netid_of_vehicle(e)).is_some() => {}
                Ask::Share(e, _) if self.objects.netid(e).is_some() => {}
                Ask::Share(e, resource) if super::population::is_an_object(e) => {
                    let token = self.population.token();
                    self.objects.share(&NetLink(&*self.net), e, resource, token, local_ms);
                }
                Ask::Share(e, resource) => self.population.share(&NetLink(&*self.net), e, resource, local_ms),
                Ask::Control(e) => {
                    let Some(id) = self.population.handed_netid(e).or_else(|| self.copy_of(e)).or_else(|| self.objects.copy_id(e)) else { continue };
                    if (self.scripts.contains_key(&id) || self.population.is_handed(id)) && self.control_ms.get(&id).is_none_or(|at| local_ms >= at + CONTROL_MS) {
                        self.control_ms.insert(id, local_ms);
                        self.net.send_message(&EntityMessage::Control { netid: id });
                    }
                }
            }
        }
    }

    /// Le numéro d'une copie de l'entité d'un autre.
    fn copy_of(&self, e: Ref) -> Option<NetId> {
        let ped = self.remotes.values().find(|r| r.puppet.entity() == Some(e)).map(|r| r.netid);
        ped.or_else(|| self.vehicles.values().find(|v| v.entity() == Some(e)).map(|v| v.netid))
    }

    fn confirm_drive(&mut self, vehicle: NetId, epoch: u32, token: Option<u32>) {
        let asked = token.and_then(|t| self.drive_requests.answered(t));
        let wheel = game::player_ped().filter(|&p| game::seat(p) == Some(-1)).and_then(game::vehicle_of);
        let Some(local) = wheel.filter(|&local| {
            !vehicle.is_none() && epoch != 0 && self.vehicle_of(vehicle).is_none_or(|v| v == local) && self.drive_requests.accepts(token, local, self.netid_of_vehicle(local), vehicle)
        }) else {
            return self.numbered_late(vehicle, asked, game::exists);
        };
        self.drive_requests.pending = None;
        // La demande de création valait déjà prise du volant. Éviter un deuxième
        // aller-retour Drive / Driving dès que le numéro du véhicule est connu.
        if token.is_some() {
            self.seat_sent = Some((vehicle, -1));
        }
        if self.population.netid_of(local) == Some(vehicle) {
            self.population.renew(vehicle, epoch);
            return;
        }
        if self.my_vehicle.as_ref().is_some_and(|m| m.netid == vehicle && m.local == local
            && (epoch.wrapping_sub(m.epoch) as i32) <= 0)
        {
            return;
        }
        tracing::info!(target: "macca_bridge", "véhicules : je simule {vehicle:?} (mandat {epoch})");
        // Une des miennes, qu'un autre conduisait : elle n'est plus chez lui, et ne doit pas partir avec sa copie.
        if let Some((_, _, resource)) = self.population.handed_back(vehicle) {
            self.scripts.insert(vehicle, resource);
        }
        self.borrowed.here(vehicle, self.vehicles.values().any(|v| v.netid == vehicle && v.is_copy_of(local)));
        self.mine.insert(vehicle, local);
        for copy in self.vehicles.values_mut().filter(|v| v.netid == vehicle) {
            copy.keep_local(local, epoch);
        }
        self.my_vehicle = Some(MyVehicle { netid: vehicle, epoch, sequence: 0, local, signals: (0, 0) });
    }

    /// Le numéro d'une voiture neuve, arrivé après que j'en suis sorti : le serveur l'a, garée. La vraie la suit, au lieu d'une copie dans elle ; supprimée entre-temps par un script, elle part pour tous (elle
    /// restait là, série du 02/01/2027).
    fn numbered_late(&mut self, vehicle: NetId, asked: Option<Ref>, exists: impl FnOnce(Ref) -> bool) {
        let Some(local) = asked.filter(|_| !vehicle.is_none() && self.vehicle_of(vehicle).is_none()) else { return };
        // Remonté dedans entre-temps, je l'ai demandée deux fois : le premier numéro lui reste, le second se rend.
        let here = self.netid_of_vehicle(local).is_none() && exists(local);
        if here {
            self.mine.insert(vehicle, local);
        } else {
            self.net.send_message(&EntityMessage::Despawn { netid: vehicle });
        }
        tracing::info!(target: "macca_bridge", "véhicules : {vehicle:?} numéroté après que j'en suis sorti : {}", if here { "la vraie est ici" } else { "plus à moi, rendu au serveur" });
    }

    /// Le véhicule d'un autre, dans sa case ; un des miens (je l'ai quitté, le vrai est là) n'a pas de copie.
    fn create_vehicle(&mut self, netid: NetId, model: u64, slot: u16, original: Option<Ref>, parked: Option<[f32; 3]>) {
        if let Some(mut old) = self.vehicles.remove(&slot) {
            old.remove();
        }
        self.borrowed.here(netid, false);
        // Un véhicule de ma population qu'un autre joueur conduit maintenant : le vrai suit ses poses, sans copie.
        if let Some(local) = self.population.taken(&NetLink(&*self.net), netid) {
            tracing::info!(target: "macca_bridge", "population : {netid:?} conduit par un autre joueur, suivi dans sa case {slot}");
            self.vehicles.insert(slot, RemoteVehicle::adopt(netid, model, local));
            return;
        }
        if let Some(local) = self.population.original(netid) {
            tracing::info!(target: "macca_bridge", "scripts : {netid:?}, à un autre joueur maintenant, suivi dans sa case {slot}");
            self.vehicles.insert(slot, RemoteVehicle::adopt(netid, model, local));
            return;
        }
        // Un des miens (le vrai est là) : il suit les poses de celui qui le conduira, sans copie ; disparu du jeu, une
        // copie le remplace.
        if let Some(local) = self.mine.get(&netid).copied().or(original) {
            tracing::info!(target: "macca_bridge", "véhicules : {netid:?}, déjà présent, suivi dans sa case {slot}");
            self.vehicles.insert(slot, RemoteVehicle::adopt(netid, model, local));
            return;
        }
        // Receveur : la voiture garée de mon jeu, du même modèle à la même place, devient la copie ; sinon la copie naîtrait sur
        // elle, et le jeu la refuse.
        if self.population.role() == super::population::Role::Receiver
            && let Some(local) = parked.and_then(|at| self.own_parked(model, at))
        {
            tracing::info!(target: "macca_bridge", "population : {netid:?}, garée de mon fournisseur, devient la mienne du même modèle (case {slot})");
            self.vehicles.insert(slot, RemoteVehicle::adopt(netid, model, local));
            return;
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

    /// Une voiture garée de mon jeu (personne au volant, ni des scripts, ni au réseau), de ce modèle, à 2,5 m au plus de `at`.
    fn own_parked(&self, model: u64, at: [f32; 3]) -> Option<Ref> {
        const SAME_PLACE_M: f32 = 2.5;
        let taken: Vec<Ref> = self.mine.values().copied()
            .chain(self.vehicles.values().filter_map(RemoteVehicle::entity))
            .chain(self.drive_requests.pending.map(|(v, _)| v))
            .chain(super::leaving())
            .chain(game::player_ped().and_then(game::vehicle_of))
            .collect();
        game::pools::alive(game::pools::VEHICLE_POOL).into_iter()
            .filter(|&a| game::pools::world_position(a).is_some_and(|p| driver::flat_distance(p, at) <= SAME_PLACE_M && (p[2] - at[2]).abs() < 2.0))
            .map(crate::script::reference)
            .find(|&v| v != [0; 2] && !taken.contains(&v) && game::model(v) == Some(model) && game::seat_free(v, -1) && !game::crowd::mission(v))
    }

    /// Un nouveau Create peut reprendre la même case. Seul le Remove la rend à la liaison.
    fn drop_netid(&mut self, netid: NetId, reused: Option<u16>) {
        self.objects.gone(netid);
        self.seats.remove(&netid);
        self.aboards.remove(&netid);
        self.looks.remove(&netid);
        self.car_looks.remove(&netid);
        self.car_wears.remove(&netid);
        self.car_parts.remove(&netid);
        self.clothes.remove(&netid);
        self.appearances.remove(&netid);
        self.opacities.remove(&netid);
        self.moistures.remove(&netid);
        self.styles.remove(&netid);
        self.frozen.remove(&netid);
        self.thawed.remove(&netid);
        self.held.remove(&netid);
        self.builds.remove(&netid);
        self.aims.remove(&netid);
        self.players.remove(&netid);
        self.numbers.remove(&netid);
        self.owners.remove(&netid);
        // La voiture d'un script, que je conduis, n'est plus une copie ; elle garde son origine.
        if !self.mine.contains_key(&netid) {
            self.scripts.remove(&netid);
        }
        self.control_ms.remove(&netid);
        self.pushing.remove(&netid);
        self.awaited.remove(&netid);
        let gone: Vec<u16> = self.vehicles.iter().filter(|(_, v)| v.netid == netid).map(|(&s, _)| s).collect();
        for slot in gone {
            if let Some(mut v) = self.vehicles.remove(&slot) {
                v.leave();
                if reused != Some(slot) {
                    self.net.release(slot, netid);
                }
                tracing::info!(target: "macca_bridge", "véhicules : {netid:?} part (case {slot})");
            }
        }
        let slots: Vec<u16> = self.remotes.iter().filter(|(_, r)| r.netid == netid).map(|(&s, _)| s).collect();
        for slot in slots {
            if let Some(mut r) = self.remotes.remove(&slot) {
                r.puppet.leave();
                if reused != Some(slot) {
                    self.net.release(slot, netid);
                }
                tracing::info!(target: "macca_bridge", "marionnettes : {netid:?} part (case {slot})");
            }
        }
    }

    fn tell_held(&mut self, held: macca_sync::Held, epoch: u32, time_ms: u32) {
        if self.held_sent.is_some_and(|old| old.as_slice().len() == held.as_slice().len()
            && old.as_slice().iter().zip(held.as_slice()).all(|(a, b)| super::held::same_grip(a, b))) {
            return;
        }
        if self.net.send_message(&EntityMessage::HeldAt { ped: NetId::NONE, held, epoch, time_ms }) {
            tracing::info!(target: "macca_bridge", "marionnettes : je tiens {:x?}", held.as_slice());
            self.held_sent = Some(held);
        }
    }

    /// À 300 km/h, une pose de passager vieille de 480 ms est déjà à 40 m.
    /// Si aucune pose de joueur n'est proche, vérifier la voiture où le jeu
    /// nous place maintenant. La dernière place envoyée peut dater d'avant la sortie.
    fn body_near_player(&self, here: [f32; 3], inside: Option<Ref>) -> bool {
        if self.players.is_empty() {
            return false;
        }
        if self.remotes.values().any(|r| r.poses.back().is_some_and(|p| driver::flat_distance(p.position, here) < BODY_NEAR_M)
            && self.players.contains(&r.netid))
        {
            return true;
        }
        let Some(local) = inside.filter(|_| !self.seats.is_empty()) else { return false };
        let Some(vehicle) = self.netid_of_vehicle(local).filter(|id| !id.is_none()) else { return false };
        self.remotes.values().any(|r| self.seats.get(&r.netid).is_some_and(|&(id, seat)| id == vehicle && (-1..=15).contains(&seat))
            && self.players.contains(&r.netid))
    }

    /// Une de mes armes, en main (`bone` 0) ou rangée sur cet os, si elle a changé.
    fn tell_build(&mut self, bone: u32, build: macca_sync::WeaponBuild) {
        if self.builds_sent.get(&bone).copied().unwrap_or_default() != build && self.net.send_message(&EntityMessage::Weapon { ped: NetId::NONE, bone, build }) {
            tracing::info!(target: "macca_bridge", "marionnettes : mon arme {:#x} sur {bone:#x}, {} pièces, lampe {}", build.weapon, build.parts().len(), build.light);
            self.builds_sent.insert(bone, build);
        }
    }

    /// Ma pose dans ma case locale, à chaque image ; mon modèle au serveur, à l'arrivée puis s'il change.
    fn publish(&mut self, now: SceneTime, local_ms: u64, pose: Option<Pose>) {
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
        // Un script m'a figé là où je suis, ou rendu à la physique : aussitôt, une copie en l'air tomberait.
        if let Some(on) = me.map(game::frozen).filter(|&on| on != self.frozen_sent) && self.net.send_message(&EntityMessage::Frozen { entity: NetId::NONE, on }) {
            self.frozen_sent = on;
        }
        if due {
            self.look_read_ms = local_ms;
            // Un script m'a caché, ou rendu transparent.
            if let Some(alpha) = me.and_then(game::opacity).filter(|a| *a != self.opacity_sent)
                && self.net.send_message(&EntityMessage::Opacity { entity: NetId::NONE, alpha })
            {
                tracing::info!(target: "macca_bridge", "marionnettes : mon opacité dite au serveur : {alpha}");
                self.opacity_sent = alpha;
            }
            // Un script m'a mouillé ou mis en sueur.
            if let Some(now) = me.and_then(game::moisture).map(quiet_moisture).filter(|&now| moisture_moved(self.moisture_sent, now))
                && self.net.send_message(&EntityMessage::Moisture { ped: NetId::NONE, wet: now.0, sweat: now.1 })
            {
                tracing::info!(target: "macca_bridge", "marionnettes : ma mouillure {} et ma sueur {} dites au serveur", now.0, now.1);
                self.moisture_sent = now;
            }
            // Un script m'a donné une démarche.
            if let Some(now) = me.map(super::population::style_of).filter(|&now| now != self.style_sent)
                && self.net.send_message(&EntityMessage::Style { ped: NetId::NONE, motion: now.0, pace: now.1 })
            {
                tracing::info!(target: "macca_bridge", "marionnettes : ma démarche {:08x} et mon allure {} dites au serveur", now.0, now.1);
                self.style_sent = now;
            }
            let object = me.and_then(super::body::ped_of);
            if let Some(pieces) = object.and_then(super::clothes::worn)
                && self.clothes_sent.as_ref() != Some(&pieces)
                && self.net.send_clothes(&pieces)
            {
                tracing::info!(target: "macca_bridge", "marionnettes : mes {} pièces de vêtement dites au serveur : {pieces:x?}", pieces.len());
                self.clothes_sent = Some(pieces);
            }
            // Mes cheveux, ma barbe, mes tatouages, ma corpulence : chaque part à son changement, une part vidée aussi.
            if let Some(mine) = object.and_then(|o| super::clothes::pieces(o, true)) {
                let mine: Vec<(u32, u32)> = mine.into_iter().map(|(kit, state, _)| (kit, state)).collect();
                for (part, sent) in self.appearance_sent.iter_mut().enumerate() {
                    let pieces = mine.chunks(macca_sync::MAX_PIECES).nth(part).unwrap_or_default();
                    if sent.as_deref().unwrap_or_default() != pieces && self.net.send_appearance(part as u8, pieces) {
                        tracing::info!(target: "macca_bridge", "marionnettes : mes {} pièces d'apparence dites au serveur (part {part}) : {pieces:x?}", pieces.len());
                        *sent = Some(pieces.to_vec());
                    }
                }
            }
        }
        drop(cost);
        let cost = super::cost::section("· pose du joueur");
        let Some(mut p) = pose else { return };
        let me = game::player_ped();
        let shot = me.and_then(super::body::ped_of).and_then(super::body::last_shot);
        if me.is_some_and(game::shooting) || super::body::fired(self.last_shot, shot) {
            self.shoot_until_ms = local_ms + SHOT_HELD_MS;
        }
        self.last_shot = shot;
        drop(cost);
        let cost = super::cost::section("· objets tenus");
        // Ce que je tiens ou porte, quand ça change.
        let phone_act = me.and_then(|m| self.phone.tell(m, local_ms));
        if self.phone.check_items(self.held_ms, local_ms) {
            self.held_ms = local_ms;
            let mut carried = me.and_then(super::held::read);
            // Un objet partagé que je porte a sa propre voie (`ObjectOn`).
            if let Some((all, me)) = carried.as_mut().zip(me) {
                for shared in self.objects.grips_on(me) {
                    if let Some(i) = all.iter().position(|(item, _)| *item == shared) {
                        all.remove(i);
                    }
                }
            }
            skeleton::set_armed(1, carried.iter().flatten().any(|(i, _)| i.bone == skeleton::CARRY_KEY));
            carried.iter().flatten().for_each(|(item, build)| self.tell_build(item.bone, *build));
            if let Some(all) = carried {
                let held = super::held::pack(&all);
                self.phone.saw_item(held.as_slice().iter().any(super::held::phone_item));
                self.tell_held(held, epoch, now.ms() as u32);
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
            // La place d'un autre joueur : seulement quand je la prends (la touche tenue) ; sinon `ride.rs` arrête la montée.
            let take = seat_holder(&self.seats, &self.players, vehicle, seat) == Some(true);
            if !take || self.ride.taking() == Some(v) {
                self.net.send_message(&EntityMessage::Board { ped: NetId::NONE, vehicle, seat, take });
                tracing::info!(target: "macca_bridge", "véhicules : je monte dans {vehicle:?} (place {seat}{})", if take { ", je la prends" } else { "" });
            }
        }
        self.entering = entering;
        // La portière que j'ouvre sur la voiture d'un autre : dite à celui qui la simule.
        if let Some(v) = me.and_then(game::at_the_door_of).or(entering.map(|(v, _)| v)) {
            self.door_car = Some((v, local_ms));
        }
        if let Some((v, at)) = self.door_car {
            if local_ms < at + DOOR_AFTER_MS { self.tell_doors(v, local_ms) } else { self.door_car = None }
        }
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
        let inside = me.and_then(game::vehicle_of);
        let on_foot = me.filter(|_| inside.is_none());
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
        if let Some(m) = me {
            skeleton::publish(m, netid, self.body_near_player(p.position, inside), || self.net.body_sender());
        }
        drop(cost);
        let cost = super::cost::section("· recharge, animation");
        let reloading = me.is_some_and(game::reloading);
        if reloading && !self.reloading && self.net.send_act(macca_sync::acts::RELOAD) {
            tracing::info!(target: "macca_bridge", "marionnettes : je recharge, dit au serveur");
        }
        self.reloading = reloading;
        // Sur une échelle, en parachute : les autres mènent alors aussi la hauteur de ma marionnette.
        if let Some(m) = me {
            let free = inside.is_none();
            let ladder = free && p.flags & macca_sync::flags::CLIMB != 0 && game::on_ladder(m);
            let sky = self.air.read_sky(local_ms).then(|| if free { game::parachute_state(m) } else { None });
            if let Some(act) = self.air.tell(ladder, sky, local_ms) {
                if !self.net.send_act(act) {
                    self.air.retry();
                } else if self.air.changed() {
                    tracing::info!(target: "macca_bridge", "marionnettes : {}, dit au serveur", super::air::describe(act));
                }
            }
            // Ma place du décor (un banc, un comptoir), relue à l'arrêt : au-delà de mon corps copié, ma copie prend la même.
            let still = free && p.gait == driver::Gait::Still && p.flags == 0;
            let posted = self.air.read_post(still, local_ms).then(|| game::crowd::post(m).is_some());
            if let Some(act) = self.air.tell_post(posted, local_ms) {
                if !self.net.send_act(act) {
                    self.air.retry_post();
                } else if self.air.post_changed() {
                    tracing::info!(target: "macca_bridge", "marionnettes : {}, dit au serveur", super::air::describe(act));
                }
            }
        }
        if let Some(m) = me {
            self.clip.tell(m, local_ms, |clips| {
                self.net.send_message(&EntityMessage::Clips { ped: NetId::NONE, time_ms: now.ms() as u32, clips })
            });
        }
        drop(cost);
        let _c = super::cost::section("· téléphone, lancers");
        if let Some(act) = phone_act {
            if self.net.send_message(&EntityMessage::PhoneAt { ped: NetId::NONE, act, epoch, time_ms: now.ms() as u32 }) {
                tracing::info!(target: "macca_bridge", "marionnettes : mon téléphone {:?}, dit au serveur", macca_sync::acts::phone_mode(act).flatten());
            } else {
                self.phone.retry();
            }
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

/// Le numéro réseau d'une entité de mon jeu, le même que pour les scripts du serveur ; `None` : elle n'est qu'ici.
pub fn network_id(e: Ref) -> Option<i64> {
    let guard = STATE.try_lock().ok()?;
    let s = guard.as_ref()?;
    s.id_of(e).map(NetId::script_id)
}

/// Mon jeu simule cette entité : mon personnage, ma voiture tant qu'un autre ne la conduit pas, ma population, ou une entité qui n'est
/// qu'ici. Une copie, non.
pub fn simulates(e: Ref) -> bool {
    let Ok(guard) = STATE.try_lock() else { return false };
    let Some(s) = guard.as_ref() else { return true };
    if game::player_ped() == Some(e) || s.population.netid_of(e).is_some() || s.my_vehicle.as_ref().is_some_and(|v| v.local == e) {
        return true;
    }
    if let Some((id, _)) = s.mine.iter().find(|(_, v)| **v == e) {
        return wheel_puppet(*id, &s.seats, &s.players, &s.remotes).is_none();
    }
    s.population.handed_netid(e).is_none() && s.netid_of(e).is_none() && s.objects.copy_id(e).is_none() && !s.vehicles.values().any(|v| v.entity() == Some(e))
}

/// Un script veut cette entité pour tous ; la réponse : [`sharing`]. Sans serveur, elle reste ici.
pub fn share(e: Ref, resource: u32) {
    if STATE.try_lock().is_ok_and(|s| s.is_none()) {
        return;
    }
    let mut asks = ASKS.lock().unwrap_or_else(|e| e.into_inner());
    if asks.len() < ASKS_MAX && !asks.contains(&Ask::Share(e, resource)) {
        asks.push(Ask::Share(e, resource));
    }
}

pub fn sharing(e: Ref) -> Sharing {
    if ASKS.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|a| matches!(a, Ask::Share(x, _) if *x == e)) {
        return Sharing::Pending;
    }
    let Ok(mut guard) = STATE.try_lock() else { return Sharing::Pending };
    guard.as_mut().map_or(Sharing::Local, |s| s.objects.sharing(e).unwrap_or_else(|| s.population.sharing(e)))
}

/// Un script demande à simuler une entité de script qu'un autre joueur simule ; accordé, [`simulates`] le dit.
pub fn request_control(e: Ref) {
    let mut asks = ASKS.lock().unwrap_or_else(|e| e.into_inner());
    if asks.len() < ASKS_MAX && !asks.contains(&Ask::Control(e)) {
        asks.push(Ask::Control(e));
    }
}

/// Le numéro du joueur qui simule cette copie (0 : personne) ; `None` : ce n'est pas la copie de l'entité d'un autre.
pub fn owner(e: Ref) -> Option<u32> {
    let guard = STATE.try_lock().ok()?;
    let s = guard.as_ref()?;
    s.owners.get(&s.copy_of(e).or_else(|| s.population.handed_netid(e)).or_else(|| s.objects.copy_id(e))?).copied()
}

/// La ressource dont un script a créé cette entité pour tous (l'empreinte de son nom).
pub fn script(e: Ref) -> Option<u32> {
    let guard = STATE.try_lock().ok()?;
    let s = guard.as_ref()?;
    // 0 : une voiture garée que j'ai bousculée, sans script.
    s.population.script_of(e).filter(|&resource| resource != 0).or_else(|| s.objects.script_of(e)).or_else(|| s.scripts.get(&s.id_of(e)?).copied())
}

/// L'entité de mon jeu qui porte ce numéro.
pub fn network_entity(id: i64) -> Option<Ref> {
    let id = NetId::from_script_id(id)?;
    let guard = STATE.try_lock().ok()?;
    let s = guard.as_ref()?;
    s.anything(id)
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

    /// Le numéro de n'importe quelle entité en réseau de mon jeu.
    fn id_of(&self, e: Ref) -> Option<NetId> {
        let mine = self.me.map(|(id, _)| id).filter(|_| game::player_ped() == Some(e));
        mine.or_else(|| self.netid_of(e)).or_else(|| self.netid_of_vehicle(e)).or_else(|| self.population.handed_netid(e)).or_else(|| self.objects.netid(e))
            .filter(|id| !id.is_none())
    }

    /// L'entité de ce numéro dans mon jeu, de n'importe quel genre.
    fn anything(&self, id: NetId) -> Option<Ref> {
        self.entity_of(id).or_else(|| self.vehicle_of(id)).or_else(|| self.population.handed_entity(id)).or_else(|| self.objects.entity(id))
    }

    /// Un véhicule, dans mon jeu : le mien, la copie d'un autre, ou celui de ma population.
    fn vehicle_of(&self, id: NetId) -> Option<Ref> {
        local_vehicle(id, &self.mine, &self.vehicles, |id| self.population.entity_of(id))
    }

    fn netid_of_vehicle(&self, v: Ref) -> Option<NetId> {
        vehicle_netid(&self.mine, &self.vehicles, &self.population, v)
    }

    /// Ma place dans les véhicules partagés, avant qu'elle parte au serveur : la garde du passager, la montée.
    fn ride_frame(&mut self, local_ms: u64) {
        let Some(me) = game::player_ped() else { return };
        let (seats, players, mine, vehicles, population) = (&self.seats, &self.players, &self.mine, &self.vehicles, &self.population);
        let holder = |vehicle: NetId, seat: i8| seat_holder(seats, players, vehicle, seat);
        let netid = |v: Ref| vehicle_netid(mine, vehicles, population, v);
        let full = |v: Ref| vehicles.values().any(|o| o.entity() == Some(v) && o.full());
        self.ride.frame(me, &netid, &holder, &full, local_ms);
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
    fn apply_hits(&mut self) -> bool {
        let now_ms = self.start.elapsed().as_millis() as u64;
        let mut changed = false;
        for h in std::mem::take(&mut self.hits) {
            if !self.accepts_hit(&h) {
                continue;
            }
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
            changed |= mine;
            let who = if mine { "me touche".to_owned() } else { format!("touche mon passant {:?}", h.ped) };
            tracing::info!(target: "macca_bridge", "marionnettes : {:?} {who} ({:#x}) : {} points, santé {health} → {after}, parties {parts}", h.from, h.weapon, h.damage);
        }
        changed
    }

    /// Ma place au serveur quand elle change (une création redemandée faute de réponse) ; la pose du véhicule que je simule, à
    /// chaque image. Les véhicules à moi qu'une ressource a supprimés (`DeleteEntity`) : oubliés et rendus au serveur, qui les
    /// retire, au lieu d'être recréés depuis leurs poses (le menu admin qui remplace la voiture conduite la voyait revenir, en
    /// double).
    fn retire_deleted(&mut self, scene_ms: u64, local_ms: u64) {
        for e in game::deleted_by_scripts() {
            self.deleted_here(e, scene_ms, local_ms);
        }
    }

    fn deleted_here(&mut self, e: Ref, scene_ms: u64, local_ms: u64) {
        // Ou celle que j'ai bousculée, ou qui roulait encore sans moi.
        let pushed = self.population.pushed_deleted(&NetLink(&*self.net), e);
        let mine = self.mine.iter().find(|&(_, &local)| local == e).map(|(&id, _)| id);
        // Ou celle d'un script, que je viens de laisser : le serveur sait si personne ne l'a reprise.
        let Some(netid) = mine.or(pushed).or_else(|| self.population.handed_netid(e)) else {
            // Garée, ou à un autre : elle part pour tous si je l'ai conduite en dernier, ou si un de mes scripts l'a créée. Le serveur le sait ; sinon elle renaît ici.
            for v in self.vehicles.values_mut() {
                if v.deleted_here(e, scene_ms, local_ms) {
                    self.net.send_message(&EntityMessage::Despawn { netid: v.netid });
                }
            }
            return;
        };
        self.mine.remove(&netid);
        self.population.handed_back(netid);
        self.scripts.remove(&netid);
        self.borrowed.0.remove(&netid);
        for v in self.vehicles.values_mut().filter(|v| v.netid == netid) {
            v.forget_original();
        }
        if self.my_vehicle.as_ref().is_some_and(|m| m.netid == netid) {
            self.my_vehicle = None;
            self.net.clear_local_vehicle();
        }
        self.net.send_message(&EntityMessage::Despawn { netid });
        tracing::info!(target: "macca_bridge", "véhicules : {netid:?} supprimé par une ressource, rendu au serveur");
    }

    /// La voiture dont je quitte le volant pour `next`, si elle roule encore et que le serveur me la laisse le temps qu'elle s'arrête.
    fn still_rolls(&self, next: (NetId, i8)) -> Option<(NetId, Ref)> {
        let netid = self.seat_sent.filter(|&(id, seat)| seat == -1 && !id.is_none() && (id, seat) != next)?.0;
        let local = self.my_vehicle.as_ref().filter(|m| m.netid == netid).map(|m| m.local).or_else(|| self.population.entity_of(netid))?;
        let rolls = push::allowed() && self.population.has_script_slot() && game::velocity(local).is_some_and(|v| push::speed(v) > push::ROLLS_MPS);
        rolls.then_some((netid, local))
    }

    /// Elle roule toute seule : je la simule encore, sous le même mandat, et elle se gare où elle s'arrête ([`push`]).
    fn let_roll(&mut self, netid: NetId, local: Ref, local_ms: u64) {
        let mandate = self.my_vehicle.take_if(|m| m.netid == netid).map(|m| (m.epoch, m.sequence));
        if mandate.is_some() {
            self.net.clear_local_vehicle();
        }
        self.left = Some((netid, local, local_ms + LEFT_MS));
        // Le serveur ne me la montre pas, elle est encore à moi : un `Remove` ne doit pas l'ôter de mon jeu.
        self.borrowed.0.remove(&netid);
        self.mine.remove(&netid);
        let resource = self.scripts.get(&netid).copied().unwrap_or(0);
        let kept = self.population.let_roll(local, netid, resource, mandate);
        tracing::info!(target: "macca_bridge", "véhicules : {netid:?} roule encore sans moi, simulée ici jusqu'à son arrêt : {kept}");
    }

    fn drive(&mut self, now: SceneTime, local_ms: u64) {
        self.retire_deleted(now.ms(), local_ms);
        for netid in self.borrowed.due(local_ms, self.my_vehicle.as_ref().map(|v| v.netid)) {
            if let Some(local) = self.mine.remove(&netid) {
                self.scripts.remove(&netid);
                tracing::info!(target: "macca_bridge", "véhicules : {netid:?}, que j'ai conduit, retiré par le serveur : ôté de mon jeu");
                super::take_away(local, true);
            }
        }
        let Some(me) = game::player_ped() else { return };
        let inside = game::vehicle_of(me);
        let seat = inside.and_then(|_| game::seat(me)).map_or(-3, |s| s.clamp(-3, 15) as i8);
        let known = inside.and_then(|v| self.netid_of_vehicle(v));
        // Passager : jamais le volant d'un autre joueur, et une sortie que rien n'a demandée attend un peu (`ride.rs`).
        let (seats, players) = (&self.seats, &self.players);
        let kept = self.ride.reported(known, seat, &|vehicle, place| seat_holder(seats, players, vehicle, place), local_ms);
        if let Some(local) = inside.filter(|&v| kept.is_none() && seat == -1 && known.is_none() && !self.population.awaiting_vehicle(v, local_ms)) {
            if self.drive_requests.request(local, local_ms, |token| {
                let Some((model, pose)) = game::model(local).zip(vehicle_pose(local)) else { return false };
                self.net.send_message(&EntityMessage::DriveNew { token, model, pose })
            }) {
                self.seat_sent = Some((NetId::NONE, -1));
            }
        } else {
            self.drive_requests.pending = None;
            let key = kept.unwrap_or_else(|| known.map_or((NetId::NONE, -3), |id| (id, seat)));
            if self.seat_sent != Some(key) {
                // Je lâche le volant en marche : dit avant ma sortie, qui la garerait d'un coup chez les autres.
                let rolls = self.still_rolls(key);
                if let Some((vehicle, _)) = rolls {
                    self.net.send_message(&EntityMessage::Push { vehicle });
                }
                if self.net.send_drive(key.0, 0, key.1, macca_sync::Pose::Vehicle(VehiclePose::default())) {
                    tracing::info!(target: "macca_bridge", "véhicules : ma place {:?}, {}", key.0, key.1);
                    self.seat_sent = Some(key);
                    if let Some((netid, local)) = rolls {
                        self.let_roll(netid, local, local_ms);
                    }
                }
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
        // L'atelier : les pièces qu'un script y a changées.
        if local_ms >= self.car_parts_ms + CAR_PARTS_MS {
            self.car_parts_ms = local_ms;
            if !vehicle_look::fit_parts(m.local)
                && let Some(parts) = vehicle_look::part_changes(m.local)
                && self.car_parts_sent != Some((m.netid, parts))
                && self.net.send_message(&EntityMessage::VehicleParts { vehicle: m.netid, parts })
            {
                tracing::info!(target: "macca_bridge", "véhicules : pièces du mien dites : {} posée(s), {} retirée(s)", parts.fitted().len(), parts.bare().len());
                self.car_parts_sent = Some((m.netid, parts));
            }
        }
        m.sequence = m.sequence.wrapping_add(1);
        p.header = Header { netid: m.netid, epoch: m.epoch, sequence: m.sequence, tick: now.tick, offset_us: now.offset_us };
        self.net.write_local_vehicle(&p);
        let (netid, local) = (m.netid, m.local);
        self.tell_wear(netid, local, local_ms);
    }

    /// Les portières de la voiture où je monte, que simule un autre joueur, quand elles changent : le serveur les lui donne.
    fn tell_doors(&mut self, v: Ref, local_ms: u64) {
        if local_ms < self.door_ms + CAR_WEAR_MS {
            return;
        }
        let Some(id) = self.netid_of_vehicle(v).filter(|&id| self.simulated(id).is_none()) else { return };
        self.door_ms = local_ms;
        let told = self.door_sent.filter(|(i, _)| *i == id).map(|(_, wear)| wear);
        let wear = vehicle_wear::read(v);
        if told.is_none_or(|t| vehicle_wear::doors_changed(&t, &wear)) && self.net.send_message(&EntityMessage::VehicleWear { vehicle: id, wear }) {
            tracing::info!(target: "macca_bridge", "véhicules : les portières de {id:?}, où je monte, dites à son conducteur : {:?}", wear.doors);
            self.door_sent = Some((id, wear));
        }
    }

    /// Un véhicule que je simule ici : celui que je conduis, un de ma population. Pas ceux que j'ai conduits (`mine`) : un autre
    /// joueur peut les avoir repris.
    fn simulated(&self, id: NetId) -> Option<Ref> {
        self.my_vehicle.as_ref().filter(|m| m.netid == id).map(|m| m.local).or_else(|| self.population.entity_of(id))
    }

    /// Les portières, les pneus, les vitres et la coque de mon véhicule, quand ils changent.
    fn tell_wear(&mut self, vehicle: NetId, local: Ref, local_ms: u64) {
        // Un script l'a figée, ou rendue à la physique : aussitôt. `self.frozen` garde ce que le serveur sait, dit par moi ou par un autre.
        let on = game::frozen(local);
        if on != self.frozen.contains(&vehicle) && self.net.send_message(&EntityMessage::Frozen { entity: vehicle, on }) {
            tracing::info!(target: "macca_bridge", "véhicules : le mien {}, dit", if on { "figé par un script" } else { "rendu à la physique" });
            if on { self.frozen.insert(vehicle) } else { self.frozen.remove(&vehicle) };
        }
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
        // Un script l'a cachée, ou rendue transparente.
        let had = self.car_opacity_sent.filter(|(id, _)| *id == vehicle).map_or(u8::MAX, |(_, alpha)| alpha);
        if let Some(alpha) = game::opacity(local).filter(|a| *a != had) && self.net.send_message(&EntityMessage::Opacity { entity: vehicle, alpha }) {
            tracing::info!(target: "macca_bridge", "véhicules : opacité du mien dite : {alpha}");
            self.car_opacity_sent = Some((vehicle, alpha));
        }
    }
}

/// La pose d'un véhicule du jeu, sans en-tête.
fn vehicle_pose(v: Ref) -> Option<VehiclePose> {
    let (position, rotation, velocity) = (game::coords(v)?, game::rotation(v)?, game::velocity(v)?);
    Some(VehiclePose { position, rotation: rotation.map(angle_from_radians), velocity: velocity.map(cm_per_second), ..VehiclePose::default() })
}

impl Remote {
    /// Ses poses arrivées depuis la dernière image.
    fn receive(&mut self, new: &[PedPose], person: bool, now: SceneTime) {
        let newest = self.poses.back().map(|p| p.time_ms);
        if let Some(p) = self.first.take() {
            self.take(&p, now.hz);
        }
        for p in new {
            self.take(p, now.hz);
        }
        if person && let Some(p) = self.poses.back().filter(|p| newest.is_some_and(|n| n != p.time_ms)) {
            self.record_transit(now.ms().saturating_sub(p.time_ms));
        }
    }

    /// Un véhicule absent ou en chargement ne signifie pas que l'occupant est sorti.
    /// La place reste valable jusqu'au prochain Seat ou au retrait du personnage.
    fn assign_seat(&mut self, seat: Option<(NetId, i8)>, now_ms: u64, resolve: impl FnOnce(NetId) -> Option<Ref>) -> bool {
        if let Some((vehicle, place)) = seat {
            let Some(v) = resolve(vehicle) else {
                self.seen = None;
                self.puppet.wait_for_vehicle(now_ms);
                return false;
            };
            self.puppet.sit(Some((v, place)));
        } else {
            self.puppet.sit(None);
        }
        true
    }

    /// Consommer chaque retour une seule fois, même si l'écran a sauté toute la période à terre.
    fn advance(&mut self, shown: u64) -> Option<u32> {
        let mut returned = None;
        while self.poses.len() >= 2 && self.poses[1].time_ms <= shown {
            let next = self.poses[1];
            if self.poses[0].dead && !next.dead {
                self.puppet.respawn(next.time_ms as u32);
                returned = Some(next.time_ms as u32);
                self.seen = None;
                self.armed = 0;
            } else if self.poses.len() == 2 || next.time_ms == shown {
                break;
            }
            self.poses.pop_front();
        }
        returned
    }

    fn resolve_model(&mut self, model: u32) {
        self.puppet.resolve_model(model);
        self.unknown = None;
    }

    fn requested_delay(&self, person: bool) -> u64 {
        Delay::requested(skeleton::lateness(&self.bodies).or_else(|| if person { self.lateness() } else { None }))
    }

    /// Seuls les joueurs ont besoin d'anticiper le retard de leur corps avant qu'il arrive.
    fn record_transit(&mut self, ms: u64) {
        if self.transits.len() == TRANSITS_MAX {
            self.transits.pop_front();
        }
        self.transits.push_back(ms.min(1000) as u16);
    }

    /// Le retard que demanderont ses poses du corps : le temps de venir (une sur vingt mise à part) et l'intervalle entre deux.
    fn lateness(&self) -> Option<u64> {
        let len = self.transits.len();
        if len < 10 {
            return None;
        }
        // La sélection réordonne ses données. Garder la file intacte sans allouer à chaque image.
        let mut samples = [0; TRANSITS_MAX];
        let (a, b) = self.transits.as_slices();
        samples[..a.len()].copy_from_slice(a);
        samples[a.len()..len].copy_from_slice(b);
        let rank = (len - 1) * 19 / 20;
        Some(u64::from(*samples[..len].select_nth_unstable(rank).1) + BODY_EVERY_MS)
    }

    /// Une pose de la case, si elle est neuve (séquence plus haute dans le même mandat).
    fn take(&mut self, p: &PedPose, hz: u32) {
        let (epoch, sequence) = (p.header.epoch, p.header.sequence);
        if let Some((last, before)) = self.last {
            if epoch == last {
                if sequence <= before {
                    return;
                }
            } else {
                if epoch == 0 || epoch.wrapping_sub(last) as i32 <= 0 {
                    return;
                }
                // Le nouveau mandat peut précéder son Create sur la voie rapide.
                // Ne pas tracer un trajet entre les deux scènes.
                self.puppet.act(macca_sync::acts::phone(None));
                self.poses.clear();
                self.transits.clear();
                self.seen = None;
                self.delay = Delay::default();
            }
        }
        self.last = Some((epoch, sequence));
        let pose = to_driver(p, hz);
        let Some(&back) = self.poses.back() else {
            self.poses.push_back(pose);
            return;
        };
        if pose.time_ms < back.time_ms || (pose.time_ms == back.time_ms && pose.dead == back.dead) {
            return;
        }
        if back.dead && !pose.dead {
            skeleton::respawn(&self.bodies, pose.time_ms);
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

/// Le pas de la mouillure et de la sueur dites au serveur : un dixième.
const MOISTURE_STEP: u8 = 26;

/// Une copie qui n'est pas née dans ce délai (modèle long à charger) laisse son mandat à un autre.
const BIRTH_MS: u64 = 4000;

/// Presque rien (la sueur d'un joueur au repos, la fin d'un séchage) : rien.
fn quiet(v: u8) -> u8 {
    if v < 8 { 0 } else { v }
}

pub(crate) fn quiet_moisture((wet, sweat): (u8, u8)) -> (u8, u8) {
    (quiet(wet), quiet(sweat))
}

/// Assez changé pour être redit : d'un pas, ou revenu à rien, ou parti de rien.
pub(crate) fn moisture_moved(sent: (u8, u8), now: (u8, u8)) -> bool {
    let moved = |a: u8, b: u8| a.abs_diff(b) >= MOISTURE_STEP || (a == 0) != (b == 0);
    moved(sent.0, now.0) || moved(sent.1, now.1)
}

/// Une copie rendue à la physique montre-t-elle enfin la place où on l'a lâchée ? Avant, elle tomberait de l'ancienne : un chien
/// monté de sous la rue s'est perdu à −110 m.
fn arrived(thawed: &mut HashMap<NetId, Option<u64>>, id: NetId, scene: u64, shown: u64, latest: Option<u64>) -> bool {
    let Some(since) = thawed.get_mut(&id) else { return true };
    let since = *since.get_or_insert(scene);
    let there = shown >= since && (latest.is_some_and(|ms| ms >= since) || shown >= since + THAW_MAX_MS);
    if there {
        thawed.remove(&id);
    }
    there
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rendue à la physique, une copie attend d'avoir montré la place où on l'a lâchée ; sans nouvelle de son joueur, une seconde et demie.
    #[test]
    fn a_freed_copy_waits_until_it_is_where_it_was_let_go() {
        let id = NetId { index: 7, generation: 1 };
        let mut thawed = HashMap::new();
        assert!(arrived(&mut thawed, id, 5000, 4700, Some(4900)), "jamais figée");
        thawed.insert(id, None);
        assert!(!arrived(&mut thawed, id, 5000, 4700, Some(4900)), "sa nouvelle place n'est pas arrivée");
        assert!(!arrived(&mut thawed, id, 5250, 4950, Some(5150)), "arrivée, pas encore montrée");
        assert!(!arrived(&mut thawed, id, 5320, 5020, Some(4990)), "montrée jusque-là, mais rien de neuf");
        assert!(arrived(&mut thawed, id, 5320, 5020, Some(5150)));
        assert!(thawed.is_empty());
        thawed.insert(id, None);
        assert!(!arrived(&mut thawed, id, 9000, 8700, Some(8000)) && !arrived(&mut thawed, id, 10_700, 10_400, Some(8000)));
        assert!(arrived(&mut thawed, id, 10_800, 10_500, Some(8000)), "son joueur ne dit plus rien");
    }

    #[test]
    fn a_place_out_of_the_world_stops_at_the_door() {
        let aim = |z| EntityMessage::Aim { ped: NetId { index: 4242, generation: 9 }, point: [1.0, 2.0, z] };
        entity_message(&aim(f32::MAX).to_bytes());
        entity_message(&aim(3.0).to_bytes());
        let inbox = INBOX.lock().unwrap_or_else(|e| e.into_inner());
        let mine: Vec<EntityMessage> = inbox.iter().filter(|m| matches!(m, EntityMessage::Aim { ped, .. } if ped.index == 4242)).copied().collect();
        assert_eq!(mine, [aim(3.0)]);
    }

    #[test]
    fn moisture_is_told_by_steps_and_when_it_ends() {
        assert!(!moisture_moved((0, 0), (quiet(5), quiet(3))), "la sueur d'un joueur au repos ne se dit pas");
        assert!(moisture_moved((0, 0), (255, 0)));
        assert!(!moisture_moved((255, 0), (240, 0)), "un séchage se dit par pas");
        assert!(moisture_moved((255, 0), (229, 0)));
        assert!(moisture_moved((30, 0), (quiet(7), 0)), "la fin du séchage se dit");
        assert!(moisture_moved((0, 0), (0, 255)));
    }

    #[test]
    fn changing_car_without_waiting_for_the_server_invalidates_the_first_reply() {
        let mut requests = DriveRequests::default();
        let (a, b) = ([2, 3], [2, 4]);
        let id = NetId { index: 13, generation: 2 };
        assert!(requests.request(a, 0, |n| n == 1));
        assert!(!requests.request(a, DRIVE_RETRY_MS - 1, |_| unreachable!()));
        assert!(requests.request(a, DRIVE_RETRY_MS, |n| n == 1));
        assert!(!requests.accepts(Some(1), b, None, id));
        assert!(requests.request(b, DRIVE_RETRY_MS + 1, |n| n == 2));
        assert!(!requests.accepts(Some(1), b, None, id));
        assert!(!requests.accepts(None, b, None, id));
        assert!(requests.accepts(Some(2), b, None, id));
        requests.pending = None;
        assert!(!requests.accepts(Some(2), b, None, id));
        assert!(requests.accepts(None, b, Some(id), id));
        assert!(!requests.accepts(None, b, Some(NetId { generation: 3, ..id }), id));
    }

    #[test]
    fn a_full_pipe_cannot_leave_the_old_car_eligible() {
        let mut requests = DriveRequests { token: u32::MAX - 1, ..Default::default() };
        let id = NetId { index: 15, generation: 4 };
        assert!(requests.request([1, 1], 0, |n| n == u32::MAX));
        assert!(!requests.request([1, 2], 1, |n| { assert_eq!(n, 1); false }));
        assert!(!requests.accepts(Some(u32::MAX), [1, 1], None, id));
        assert!(!requests.accepts(Some(1), [1, 2], None, id));
        assert!(requests.request([1, 1], 2, |n| n == 2));
        assert!(!requests.accepts(Some(u32::MAX), [1, 1], None, id));
    }

    /// Sans liaison ni jeu, relever les cases rendues et les objets annoncés.
    #[derive(Clone, Default)]
    struct Quiet {
        returned: Arc<Mutex<Vec<(u16, NetId)>>>,
        held: Arc<Mutex<Vec<macca_sync::Held>>>,
        told: Arc<Mutex<Vec<EntityMessage>>>,
        gone: Arc<Mutex<Vec<NetId>>>,
    }
    impl Network for Quiet {
        fn remote(&self, _: u16, _: NetId, _: &mut Vec<PedPose>) { unreachable!() }
        fn write_local(&self, _: &PedPose) { unreachable!() }
        fn release(&self, slot: u16, id: NetId) { self.returned.lock().unwrap().push((slot, id)); }
        fn scene_time(&self) -> Option<SceneTime> { unreachable!() }
        fn send_ped_model(&self, _: u64) -> bool { unreachable!() }
        fn remote_vehicles(&self, _: u16, _: NetId, _: &mut Vec<VehiclePose>) { unreachable!() }
        fn write_local_vehicle(&self, _: &VehiclePose) { unreachable!() }
        fn clear_local_vehicle(&self) { unreachable!() }
        fn send_drive(&self, _: NetId, _: u64, _: i8, _: macca_sync::Pose) -> bool { unreachable!() }
        fn send_look(&self, _: u32, _: u32) -> bool { unreachable!() }
        fn send_clothes(&self, _: &[(u32, u32)]) -> bool { unreachable!() }
        fn send_appearance(&self, _: u8, _: &[(u32, u32)]) -> bool { unreachable!() }
        fn send_hit(&self, _: NetId, _: u16, _: u32) -> bool { unreachable!() }
        fn send_act(&self, _: u8) -> bool { unreachable!() }
        fn send_message(&self, message: &EntityMessage) -> bool {
            // Un mandat pour une entité inconnue ici : elle est rendue au serveur, qui l'ignore si elle n'est pas de ma population.
            if let EntityMessage::Despawn { netid } = message {
                self.gone.lock().unwrap().push(*netid);
                return true;
            }
            if matches!(message, EntityMessage::Release { .. }) {
                self.told.lock().unwrap().push(*message);
                return true;
            }
            let EntityMessage::HeldAt { ped: NetId::NONE, held, epoch: 3, time_ms: 1000 | 1300 } = message else { unreachable!() };
            self.held.lock().unwrap().push(*held);
            true
        }
        fn body_sender(&self) -> skeleton::Post { unreachable!() }
        fn write_population(&self, _: usize, pose: Option<&macca_sync::Pose>) { assert!(pose.is_none(), "une case se vide, rien ne s'y écrit") }
    }

    #[test]
    fn a_borrowed_car_leaves_my_game_a_moment_after_the_server_removes_it() {
        let (car, own) = (NetId { index: 7, generation: 3 }, NetId { index: 8, generation: 1 });
        let mut b = Borrowed::default();
        b.here(car, true);
        b.here(own, false);
        // Le serveur la retire à qui en prend le volant.
        b.removed(car, 100, Some(car));
        b.removed(own, 100, None);
        assert!(b.due(5000, Some(car)).is_empty(), "celle de mes scripts n'est jamais ôtée");
        assert!(b.due(5000, None).is_empty(), "j'en descends : elle ne clignote pas");
        // Hors de vue, puis de nouveau là.
        b.removed(car, 6000, None);
        b.here(car, false);
        assert!(b.due(9000, None).is_empty());
        b.removed(car, 9000, None);
        assert!(b.due(9000 + BORROWED_MS - 1, None).is_empty());
        assert_eq!(b.due(9000 + BORROWED_MS, None), [car]);
        assert!(b.due(20_000, None).is_empty(), "une seule fois");
    }

    /// Je l'ai conduite, puis elle passe à moi (son joueur est parti, ou un script la demande) : le `Remove` qui suit ne l'ôte pas de mon jeu.
    #[test]
    fn a_car_i_once_drove_stays_when_i_take_it_over() {
        let (car, local) = (NetId { index: 7, generation: 3 }, [70, 1]);
        for script in [None, Some(0xcafe)] {
            let mut s = session(Box::new(Quiet::default()));
            s.me = Some((NetId { index: 1, generation: 1 }, 1));
            s.borrowed.here(car, true);
            s.mine.insert(car, local);
            s.vehicles.insert(4, RemoteVehicle::adopt(car, 17, local));
            if let Some(resource) = script {
                s.apply(EntityMessage::Scripted { netid: car, resource });
            }
            s.apply(EntityMessage::Ownership { netid: car, epoch: 5, owner: 9, effective_tick: 60 });
            s.apply(EntityMessage::Remove { netid: car });
            assert_eq!((s.population.netid_of(local), s.population.script_of(local)), (Some(car), script));
            assert!(s.vehicles.is_empty() && s.borrowed.due(u64::MAX, None).is_empty(), "{script:?}");
        }
    }

    /// La voiture garée que j'ai bousculée : à moi, hors de la foule, puis la même entité suit de nouveau le serveur quand elle est garée. Sans l'avoir demandée, c'est un passage de la foule.
    #[test]
    fn a_parked_car_i_bumped_is_mine_until_it_is_parked_again() {
        let (car, local) = (NetId { index: 7, generation: 3 }, [70, 1]);
        for asked in [true, false] {
            let mut s = session(Box::new(Quiet::default()));
            s.me = Some((NetId { index: 1, generation: 1 }, 1));
            s.vehicles.insert(4, RemoteVehicle::adopt(car, 17, local));
            if asked {
                s.pushing.insert(car, 0);
            }
            s.apply(EntityMessage::Ownership { netid: car, epoch: 5, owner: 9, effective_tick: 60 });
            s.apply(EntityMessage::Remove { netid: car });
            assert_eq!((s.population.netid_of(local), s.population.script_of(local)), (Some(car), asked.then_some(0)));
            assert!(s.vehicles.is_empty() && s.pushing.is_empty());
            s.apply(EntityMessage::Create { netid: car, epoch: 6, kind: KIND_VEHICLE, model: 17, owner: 0, instance: 0, slot: 4, pose: macca_sync::Pose::Vehicle(VehiclePose::default()) });
            assert_eq!((s.vehicle_of(car), s.population.netid_of(local)), (Some(local), None), "la vraie, sans copie");
        }
    }

    /// Son numéro arrive après que j'en suis sorti : la vraie suit le serveur, sans copie ; supprimée entre-temps, elle part pour tous. Une réponse à rien ne change rien.
    #[test]
    fn a_new_car_numbered_after_i_left_it_is_neither_doubled_nor_forgotten() {
        let (car, local) = (NetId { index: 7, generation: 3 }, [70, 1]);
        for here in [true, false] {
            let net = Quiet::default();
            let gone = net.gone.clone();
            let mut s = session(Box::new(net));
            s.me = Some((NetId { index: 1, generation: 1 }, 1));
            assert!(s.drive_requests.request(local, 0, |t| t == 1) && s.drive_requests.request([71, 1], 10, |t| t == 2));
            let asked = s.drive_requests.answered(1);
            assert_eq!((asked, s.drive_requests.answered(1)), (Some(local), None), "une réponse, une fois, même après une autre demande");
            s.numbered_late(car, asked, |_| here);
            s.numbered_late(NetId { index: 8, generation: 1 }, None, |_| unreachable!());
            assert_eq!((s.mine.get(&car).copied(), gone.lock().unwrap().clone()), (here.then_some(local), if here { vec![] } else { vec![car] }));
            if here {
                s.apply(EntityMessage::Create { netid: car, epoch: 2, kind: KIND_VEHICLE, model: 17, owner: 0, instance: 0, slot: 4, pose: macca_sync::Pose::Vehicle(VehiclePose::default()) });
                assert_eq!(s.vehicle_of(car), Some(local), "la vraie, sans copie");
                // Remonté dans la même avant la réponse : demandée deux fois, elle garde son premier numéro.
                let second = NetId { index: 9, generation: 1 };
                assert!(s.drive_requests.request(local, 20, |t| t == 3));
                let asked = s.drive_requests.answered(3);
                s.numbered_late(second, asked, |_| true);
                assert_eq!((s.vehicle_of(car), gone.lock().unwrap().clone()), (Some(local), vec![second]));
            }
        }
    }

    /// Un garage supprime la voiture longtemps après que je l'ai laissée, ou celle d'un autre : le serveur tranche, et rien ne l'oublie ici avant sa réponse.
    #[test]
    fn a_parked_car_a_script_deletes_is_up_to_the_server() {
        let (car, local) = (NetId { index: 7, generation: 3 }, [70, 1]);
        for here in [true, false] {
            let net = Quiet::default();
            let gone = net.gone.clone();
            let mut s = session(Box::new(net));
            s.vehicles.insert(4, RemoteVehicle::adopt(car, 17, local));
            s.deleted_here(if here { local } else { [71, 1] }, 5000, 9000);
            assert_eq!(*gone.lock().unwrap(), if here { vec![car] } else { vec![] });
            assert_eq!(s.vehicles[&4].original(), Some(local), "refusée, elle renaîtra de sa dernière pose");
        }
    }

    /// Une entité de script que le serveur me confie avant que sa copie soit née ici : elle attend, même quand il cesse de me la montrer. Trop tard, elle va à
    /// un autre ; supprimée entre-temps, elle s'en va.
    #[test]
    fn a_scripted_copy_not_born_yet_waits_then_is_declined() {
        let ped = NetId { index: 8, generation: 2 };
        let net = Quiet::default();
        let told = net.told.clone();
        let mut s = session(Box::new(net));
        s.me = Some((NetId { index: 1, generation: 1 }, 1));
        let shown = |s: &mut State| {
            s.apply(EntityMessage::Create { netid: ped, epoch: 1, kind: KIND_PED, model: 0x55, owner: 0, instance: 0, slot: 6, pose: macca_sync::Pose::Ped(PedPose::default()) });
            s.apply(EntityMessage::Scripted { netid: ped, resource: 0xcafe });
        };
        shown(&mut s);
        s.apply(EntityMessage::Ownership { netid: ped, epoch: 5, owner: 9, effective_tick: 60 });
        s.apply(EntityMessage::Remove { netid: ped });
        s.take_born(BIRTH_MS / 2);
        assert!(told.lock().unwrap().is_empty() && s.awaited.contains_key(&ped) && s.remotes[&6].netid == ped);
        s.take_born(2 * BIRTH_MS);
        assert_eq!(*told.lock().unwrap(), [EntityMessage::Release { netid: ped }]);
        assert!(s.awaited.is_empty() && s.remotes.is_empty());
        // Supprimée pendant l'attente.
        shown(&mut s);
        s.apply(EntityMessage::Ownership { netid: ped, epoch: 6, owner: 9, effective_tick: 90 });
        s.apply(EntityMessage::Remove { netid: ped });
        s.apply(EntityMessage::Despawn { netid: ped });
        assert!(s.awaited.is_empty() && s.remotes.is_empty());
        // Celui qui la simule change : les scripts d'ici le savent.
        shown(&mut s);
        s.apply(EntityMessage::Owner { netid: ped, owner: 12 });
        assert_eq!((s.owners.get(&ped), s.scripts.get(&ped)), (Some(&12), Some(&0xcafe)));
        s.apply(EntityMessage::Remove { netid: ped });
        assert!(s.owners.is_empty() && s.scripts.is_empty());
    }

    #[test]
    fn losing_sight_of_a_player_forgets_the_vehicle_under_their_feet() {
        let ped = NetId { index: 3, generation: 1 };
        let vehicle = NetId { index: 7, generation: 3 };
        let mut s = session(Box::new(Quiet::default()));
        s.apply(EntityMessage::Aboard { ped, vehicle });
        s.apply(EntityMessage::Remove { netid: vehicle });
        assert_eq!(s.aboards.get(&ped), Some(&vehicle));
        s.apply(EntityMessage::Remove { netid: ped });
        assert!(!s.aboards.contains_key(&ped));
    }

    #[test]
    fn returning_during_a_cut_rejects_both_a_queued_point_and_late_replays() {
        let me = NetId { index: 1, generation: 2 };
        let from = NetId { index: 2, generation: 1 };
        let npc = NetId { index: 3, generation: 1 };
        let mut s = session(Box::new(Quiet::default()));
        s.me = Some((me, 3));
        let point = |target_epoch, target_ms| EntityMessage::HitAt {
            ped: me, from, damage: 3, weapon: 0,
            stamp: macca_sync::HitStamp { epoch: 2, time_ms: 100, target_epoch, target_ms },
        };
        s.apply(point(3, u32::MAX - 100));
        let delayed = s.hits.pop().unwrap();
        s.apply(point(3, u32::MAX - 90));
        s.apply(EntityMessage::Hit { ped: npc, from, damage: 2, weapon: 0 });
        s.apply(EntityMessage::Strike { ped: from, target: me, key: 8 });
        s.observe_life(true, 0);
        s.apply(point(3, u32::MAX - 20));
        s.apply(EntityMessage::Strike { ped: from, target: me, key: 9 });
        assert!(s.strikes.is_empty());
        assert_eq!(s.hits.len(), 1);
        assert_eq!(s.hits[0].ped, npc);
        s.observe_life(false, u32::MAX - 10);
        assert!(!s.accepts_hit(&delayed));
        s.apply(EntityMessage::Welcome { netid: me, epoch: 3 });
        s.apply(point(3, u32::MAX - 40));
        s.apply(point(3, u32::MAX - 10));
        s.apply(point(2, 5));
        assert_eq!(s.hits.len(), 1);
        s.apply(point(3, 5));
        assert_eq!(s.hits.len(), 2);
        assert_eq!(s.hits.last().unwrap().ped, me);
    }

    #[test]
    fn interaction_uses_the_copy_and_never_claims_a_predicted_time() {
        let mut r = remote();
        assert!(r.interaction(NetId::NONE, 5, 1100, 1000, 3, 0).is_none());
        r.take(&ped(1, 60, 1.0), 60);
        r.take(&ped(2, 66, 1.1), 60);
        for (shown, expected) in [(1050, 1050), (1180, 1100)] {
            let Some(EntityMessage::HitAt { stamp, .. }) = r.interaction(NetId::NONE, 5, 1200, shown, 3, 0) else { panic!() };
            assert_eq!(stamp, macca_sync::HitStamp { epoch: 5, time_ms: 1200, target_epoch: 1, target_ms: expected });
        }
        let gone = PedPose { gait: macca_sync::Gait::Dead, ..ped(3, 72, 1.1) };
        r.take(&gone, 60);
        assert!(r.interaction(NetId::NONE, 5, 1250, 1170, 3, 0).is_none());
        r.take(&ped(4, 78, 1.1), 60);
        r.advance(1250);
        assert!(r.interaction(NetId::NONE, 5, 1350, 1250, 3, 0).is_none());
        r.advance(1320);
        assert!(r.interaction(NetId::NONE, 5, 1420, 1320, 3, 0).is_some());
    }

    #[test]
    fn pending_interactions_belong_to_the_instance_that_received_them() {
        let me = NetId { index: 1, generation: 2 };
        let other = NetId { index: 2, generation: 1 };
        let mut s = session(Box::new(Quiet::default()));
        s.me = Some((me, 3));
        let receive = |s: &mut State| {
            s.apply(EntityMessage::Hit { ped: me, from: other, damage: 3, weapon: 0 });
            s.apply(EntityMessage::Strike { ped: other, target: me, key: 19 });
        };
        let change = |epoch| EntityMessage::Ownership { netid: me, epoch, owner: 7, effective_tick: 135 };
        receive(&mut s);
        s.apply(change(3));
        assert_eq!((s.hits.len(), s.strikes.len()), (1, 1));
        s.apply(change(4));
        assert!(s.hits.is_empty() && s.strikes.is_empty());
        receive(&mut s);
        s.apply(EntityMessage::Welcome { netid: me, epoch: 4 });
        assert_eq!((s.hits.len(), s.strikes.len()), (1, 1));
        s.apply(EntityMessage::Welcome { netid: NetId { generation: 3, ..me }, epoch: 1 });
        assert!(s.hits.is_empty() && s.strikes.is_empty());
    }

    #[test]
    fn instance_move_renews_each_local_sender_once() {
        let me = NetId { index: 1, generation: 2 };
        let car = NetId { index: 2, generation: 1 };
        let mut s = session(Box::new(Quiet::default()));
        s.me = Some((me, 3));
        s.sequence = 70;
        s.my_vehicle = Some(MyVehicle { netid: car, epoch: 5, sequence: 82, local: [1, 2], signals: (44, 10) });
        let mut copy = RemoteVehicle::new(car, 0, None);
        copy.keep(5);
        s.vehicles.insert(7, copy);
        let change = |netid, epoch| EntityMessage::Ownership { netid, epoch, owner: 7, effective_tick: 135 };
        s.apply(change(NetId { generation: 1, ..me }, 4));
        assert_eq!((s.me, s.sequence), (Some((me, 3)), 70));
        s.apply(change(me, 4));
        assert_eq!((s.me, s.sequence), (Some((me, 4)), 0));
        assert_eq!(s.my_vehicle.as_ref().unwrap().sequence, 82);
        s.sequence = 1;
        s.apply(change(me, 4));
        s.apply(change(me, 3));
        s.apply(change(car, 6));
        assert_eq!((s.me, s.sequence), (Some((me, 4)), 1));
        let v = s.my_vehicle.as_mut().unwrap();
        assert_eq!((v.epoch, v.sequence, v.signals), (6, 0, (44, 10)));
        v.sequence = 12;
        s.apply(change(car, 6));
        s.apply(change(car, 0));
        assert_eq!(s.my_vehicle.unwrap().sequence, 12);
        // À la sortie du conducteur, une ancienne pose de la case ne reprend pas le volant.
        let copy = s.vehicles.get_mut(&7).unwrap();
        let mut packet = VehiclePose { header: Header { netid: car, epoch: 6, sequence: 12, ..Default::default() }, ..Default::default() };
        copy.take(&packet, 2300, 2400);
        assert!(copy.shown(2300).is_none());
        (packet.header.epoch, packet.header.sequence) = (7, 0);
        copy.take(&packet, 2375, 2420);
        assert_eq!(copy.shown(2375).unwrap().time_ms, 2375);
    }

    fn ped(sequence: u32, tick: u32, x: f32) -> PedPose {
        PedPose {
            header: Header { netid: NetId { index: 1, generation: 1 }, epoch: 1, sequence, tick, offset_us: 0 },
            position: [x, 0.0, 0.0],
            ..PedPose::default()
        }
    }

    fn remote_ped(epoch: u32) -> EntityMessage {
        let mut p = ped(0, 120, 4.0);
        p.header.epoch = epoch;
        EntityMessage::Create {
            netid: p.header.netid, epoch, kind: KIND_PED, model: 0,
            owner: 4, instance: epoch, slot: 7, pose: macca_sync::Pose::Ped(p),
        }
    }

    fn gestures(s: &mut State, ped: NetId) {
        let clip = macca_sync::Clip { dict: 3, clip: 4, rate: 1.0, ..macca_sync::Clip::NONE };
        s.apply(EntityMessage::Act { ped, act: macca_sync::acts::phone(Some(9)) });
        s.apply(EntityMessage::Clips { ped, clips: macca_sync::ClipPair::single(clip), time_ms: 2100 });
    }

    #[test]
    fn dated_phone_requires_a_known_character_and_tracks_its_mandate() {
        let mut s = session(Box::new(Quiet::default()));
        let id = ped(0, 0, 0.0).header.netid;
        let phone = |epoch| EntityMessage::PhoneAt {
            ped: id, epoch, time_ms: 2040, act: macca_sync::acts::phone(Some(9)),
        };
        s.apply(phone(1));
        assert!(s.held.is_empty());
        s.apply(remote_ped(2));
        s.apply(phone(1));
        assert!(s.held.is_empty());
        s.apply(phone(2));
        let carry = s.held.get_mut(&id).unwrap();
        let r = s.remotes.get_mut(&7).unwrap();
        let first = r.first.take().unwrap();
        r.take(&first, 60);
        carry.present(&mut r.puppet, Some(2), 2039, None);
        assert!(!r.puppet.pending_actions().0);
        carry.present(&mut r.puppet, Some(2), 2040, None);
        assert!(r.puppet.pending_actions().0);
        let mut renewed = ped(1, 130, 0.0);
        renewed.header.epoch = 3;
        r.take(&renewed, 60);
        assert!(!r.puppet.pending_actions().0);
        s.apply(EntityMessage::Remove { netid: id });
        assert!(s.held.is_empty());
    }

    #[test]
    fn resolving_the_model_preserves_the_phone_and_the_scheduled_clip() {
        let mut s = session(Box::new(Quiet::default()));
        s.apply(remote_ped(1));
        s.remotes.get_mut(&7).unwrap().unknown = Some((600, 500, 4));
        gestures(&mut s, ped(0, 0, 0.0).header.netid);
        let r = s.remotes.get_mut(&7).unwrap();
        r.resolve_model(123);
        assert!(r.unknown.is_none());
        assert_eq!(r.puppet.pending_actions(), (true, true));
    }

    #[test]
    fn a_create_cannot_seed_the_new_character_with_an_old_pose() {
        let mut s = session(Box::new(Quiet::default()));
        for (epoch, generation) in [(1, 1), (2, 2)] {
            let mut create = remote_ped(2);
            let EntityMessage::Create { pose: macca_sync::Pose::Ped(ref mut p), .. } = create else { unreachable!() };
            (p.header.epoch, p.header.netid.generation) = (epoch, generation);
            s.apply(create);
            assert!(s.remotes[&7].first.is_none());
        }
    }

    #[test]
    fn a_repeated_create_replaces_the_visual_state_without_returning_the_live_slot() {
        let net = Quiet::default();
        let mut s = session(Box::new(net.clone()));
        let id = ped(0, 0, 0.0).header.netid;
        let vehicle = NetId { index: 7, generation: 1 };
        let held = macca_sync::Held::from_slice(&[macca_sync::HeldItem { model: 5, ..Default::default() }]);
        s.apply(remote_ped(1));
        let film = s.remotes[&7].bodies.clone();
        gestures(&mut s, id);
        s.apply(EntityMessage::Player { ped: id, player: 4 });
        s.apply(EntityMessage::Seat { ped: id, vehicle, seat: 0 });
        s.apply(EntityMessage::Aboard { ped: id, vehicle });
        s.apply(EntityMessage::Held { ped: id, held });
        s.apply(EntityMessage::Clothes { ped: id, pieces: macca_sync::Pieces::from_slice(&[(3, 4)]) });
        s.apply(EntityMessage::Appearance { ped: id, part: 0, pieces: macca_sync::Pieces::from_slice(&[(5, 6)]) });
        assert_eq!(s.remotes[&7].puppet.pending_actions(), (true, true));
        s.apply(remote_ped(2));
        let r = &s.remotes[&7];
        assert_eq!(r.puppet.pending_actions(), (false, false));
        assert!(!Arc::ptr_eq(&film, &r.bodies));
        assert_eq!(r.first.unwrap().header.epoch, 2);
        assert!(s.players.is_empty() && s.seats.is_empty() && s.aboards.is_empty());
        assert!(s.held.is_empty() && s.clothes.is_empty() && s.appearances.is_empty());
        assert!(net.returned.lock().unwrap().is_empty());
        s.apply(EntityMessage::Held { ped: id, held });
        s.apply(EntityMessage::Remove { netid: id });
        s.apply(EntityMessage::Remove { netid: id });
        assert!(s.held.is_empty() && s.remotes.is_empty());
        assert_eq!(*net.returned.lock().unwrap(), [(7, id)]);
    }

    #[test]
    fn empty_hands_on_resume_replace_the_object_seen_before_disconnect() {
        let net = Quiet::default();
        let mut s = session(Box::new(net.clone()));
        let id = ped(0, 0, 0.0).header.netid;
        s.me = Some((id, 3));
        let held = macca_sync::Held::from_slice(&[macca_sync::HeldItem { model: 5, ..Default::default() }]);
        s.tell_held(held, 3, 1000);
        s.apply(EntityMessage::Welcome { netid: id, epoch: 3 });
        s.tell_held(Default::default(), 3, 1300);
        s.tell_held(Default::default(), 3, 1400);
        assert_eq!(*net.held.lock().unwrap(), [held, Default::default()]);
    }

    #[test]
    fn lending_the_same_ped_again_must_not_reuse_its_old_network_identity() {
        let e = [10, 20];
        let id = NetId { index: 3, generation: 1 };
        let next = NetId { generation: 2, ..id };
        let mut lent = vec![(e, id, 4000)];
        choose_guests(&mut lent, &[(e, next)], 200, |_| false, |_, _, _| {});
        assert!(lent.is_empty());
        lent.push((e, id, 4000));
        let mut assigned = Vec::new();
        choose_guests(&mut lent, &[(e, next)], 300, |_| true, |i, guest, netid| {
            if i == 0 {
                assigned.push((guest, netid));
            }
        });
        assert_eq!(assigned, [(None, NetId::NONE), (Some(e), next)]);
    }

    #[test]
    fn the_old_scene_stops_lending_bodies_only_on_a_real_move() {
        let mut s = session(Box::new(Quiet::default()));
        let me = ped(0, 0, 0.0).header.netid;
        s.me = Some((me, 2));
        s.lent = (vec![([10, 20], NetId { index: 5, generation: 1 }, 3000)], 600);
        let change = |epoch| EntityMessage::Ownership { netid: me, epoch, owner: 4, effective_tick: 90 };
        s.apply(change(2));
        assert_eq!(s.lent.0.len(), 1);
        s.apply(change(3));
        assert!(s.lent.0.is_empty());
        assert_eq!(s.lent.1, 0);
    }

    pub(super) fn remote() -> Remote {
        Remote { netid: NetId::NONE, puppet: Puppet::new(1), poses: VecDeque::new(), bodies: Default::default(), delay: Delay::default(), transits: VecDeque::new(), last: None, first: None, unknown: None, armed: 0, substitute: false, seen: None, turn: None, led: 0 }
    }

    #[test]
    fn occupant_repeated_create_retains_a_vehicle_taken_from_traffic() {
        let net = Quiet::default();
        let mut s = session(Box::new(net.clone()));
        let id = NetId { index: 3, generation: 1 };
        let local = [9, 17];
        // Après Population::taken, la voiture n'est plus dans la population ni dans mine.
        s.vehicles.insert(7, RemoteVehicle::adopt(id, 0x1_0000_0007, local));
        let create = |netid| EntityMessage::Create {
            netid, epoch: 2, kind: KIND_VEHICLE, model: 0x1_0000_0007, owner: 5, instance: 0,
            slot: 7, pose: macca_sync::Pose::Vehicle(VehiclePose::default()),
        };
        s.apply(create(id));
        assert_eq!(s.vehicle_of(id), Some(local));
        assert_eq!(s.vehicles.len(), 1);
        assert!(net.returned.lock().unwrap().is_empty());
        s.apply(EntityMessage::Remove { netid: id });
        assert!(s.vehicles.is_empty());
        assert_eq!(*net.returned.lock().unwrap(), [(7, id)]);
        let mut other = create(NetId { generation: 2, ..id });
        if let EntityMessage::Create { model, .. } = &mut other { *model = 7; }
        s.apply(other);
        assert!(s.vehicles[&7].original().is_none());
    }

    #[test]
    fn occupant_old_local_reference_cannot_mask_a_missing_vehicle_or_erase_a_replacement() {
        let id = NetId { index: 7, generation: 2 };
        let old = [1, 2];
        let mut mine = HashMap::from([(id, old)]);
        forget_missing_vehicle(&mut mine, id, old);
        assert!(!mine.contains_key(&id));
        let new = [2, 2];
        mine.insert(id, new);
        forget_missing_vehicle(&mut mine, id, old);
        assert_eq!(mine.get(&id), Some(&new));
    }

    #[test]
    fn occupant_body_keeps_a_player_in_the_same_car_near_during_a_pose_gap() {
        let mut s = session(Box::new(Quiet::default()));
        let passenger = ped(1, 60, 0.0);
        let id = passenger.header.netid;
        let vehicle = NetId { index: 7, generation: 4 };
        let local = [12, 4];
        s.mine.insert(vehicle, local);
        s.apply(remote_ped(1));
        s.remotes.get_mut(&7).unwrap().take(&passenger, 60);
        s.apply(EntityMessage::Player { ped: id, player: 4 });
        assert!(s.body_near_player([BODY_NEAR_M - 0.1, 0.0, 0.0], None));
        assert!(!s.body_near_player([BODY_NEAR_M, 0.0, 0.0], Some(local)));
        for seat in [-1, 0, 2] {
            s.apply(EntityMessage::Seat { ped: id, vehicle, seat });
            for silence in [0.5, 3.0] {
                let here = [300.0 / 3.6 * silence, 0.0, 0.0];
                assert!(s.body_near_player(here, Some(local)));
                s.seat_sent = Some((vehicle, 1));
                assert!(!s.body_near_player(here, None), "le joueur local vient de descendre");
                assert!(!s.body_near_player(here, Some([12, 5])), "autre référence locale");
            }
            s.apply(EntityMessage::Seat { ped: id, vehicle: NetId::NONE, seat: -3 });
            assert!(!s.body_near_player([250.0, 0.0, 0.0], Some(local)));
        }
    }

    #[test]
    fn occupant_body_ignores_traffic_and_unresolved_or_reused_cars() {
        let mut s = session(Box::new(Quiet::default()));
        let p = ped(1, 60, 0.0);
        let id = p.header.netid;
        let vehicle = NetId { index: 7, generation: 4 };
        let local = [12, 4];
        s.apply(remote_ped(1));
        s.remotes.get_mut(&7).unwrap().take(&p, 60);
        s.apply(EntityMessage::Seat { ped: id, vehicle, seat: 0 });
        s.mine.insert(vehicle, local);
        let far = [250.0, 0.0, 0.0];
        assert!(!s.body_near_player([0.0; 3], None), "passant seul");
        assert!(!s.body_near_player(far, Some(local)), "passant dans la voiture");
        s.apply(EntityMessage::Player { ped: NetId { generation: 2, ..id }, player: 4 });
        assert!(!s.body_near_player([0.0; 3], Some(local)), "ancienne génération du personnage");
        assert!(!s.body_near_player(far, Some(local)));
        s.apply(EntityMessage::Player { ped: id, player: 4 });
        s.mine.remove(&vehicle);
        assert!(!s.body_near_player(far, Some(local)), "voiture sans identifiant");
        s.mine.insert(NetId::NONE, local);
        assert!(!s.body_near_player(far, Some(local)), "identifiant en attente");
        s.mine.remove(&NetId::NONE);
        let next = NetId { generation: 5, ..vehicle };
        s.vehicles.insert(8, RemoteVehicle::adopt(next, 0x1_0000_0007, local));
        assert!(!s.body_near_player(far, Some(local)), "numéro de voiture réutilisé");
        s.apply(EntityMessage::Seat { ped: id, vehicle: next, seat: -1 });
        assert!(s.body_near_player(far, Some(local)));
        s.apply(EntityMessage::Remove { netid: id });
        assert!(!s.body_near_player(far, Some(local)));
    }

    #[test]
    fn occupant_hidden_vehicle_keeps_the_assignment_until_a_real_exit() {
        let mut s = session(Box::new(Quiet::default()));
        let ped = NetId { index: 5, generation: 2 };
        let vehicle = NetId { index: 7, generation: 4 };
        for seat in [-1, 0, 2] {
            let mut r = remote();
            r.netid = ped;
            s.apply(EntityMessage::Seat { ped, vehicle, seat });
            s.apply(EntityMessage::Remove { netid: vehicle });
            let assignment = s.seats.get(&ped).copied();
            assert_eq!(assignment, Some((vehicle, seat)));
            let replacement = NetId { generation: 5, ..vehicle };
            let mine = HashMap::from([(replacement, [22, 7])]);
            let vehicles = HashMap::new();
            assert!(!r.assign_seat(assignment, 100, |id| local_vehicle(id, &mine, &vehicles, |_| None)));
            assert!(!r.puppet.waiting(), "aucune création à pied devant une voiture absente");
            let shared = |id| (id == vehicle).then_some([23, 8]);
            assert!(r.assign_seat(assignment, 300, |id| local_vehicle(id, &mine, &vehicles, shared)));
            assert!(r.puppet.waiting(), "le véhicule de population est disponible");
            assert!(!r.assign_seat(assignment, 500, |_| None));
            s.apply(EntityMessage::Seat { ped, vehicle: NetId::NONE, seat: -3 });
            assert!(r.assign_seat(s.seats.get(&ped).copied(), 600, |_| unreachable!()));
            assert!(r.puppet.waiting(), "la sortie est arrivée avant le retour du véhicule");
        }
    }

    #[test]
    fn a_skipped_dead_frame_still_changes_life_and_keeps_the_new_action() {
        let mut r = remote();
        let mut gone = ped(2, 66, 0.0);
        gone.gait = macca_sync::Gait::Dead;
        for pose in [ped(1, 60, 0.0), gone, ped(3, 72, 21.0), ped(4, 75, 21.2)] {
            r.take(&pose, 60);
        }
        let layer = macca_sync::ClipPair::single(macca_sync::Clip { dict: 11, clip: 12, rate: 1.0, ..macca_sync::Clip::NONE });
        r.puppet.schedule_clips(1090, layer);
        r.puppet.schedule_clips(1200, layer);
        r.advance(1200);
        assert_eq!(r.poses.front().unwrap().time_ms, 1200);
        assert!(r.puppet.pending_actions().1);
        r.puppet.present_clips(1200, 40);
        r.advance(1201);
        r.puppet.schedule_clips(1199, layer);
        assert!(!r.puppet.pending_actions().1);
        r.puppet.schedule_clips(1201, layer);
        assert!(r.puppet.pending_actions().1);
    }

    #[test]
    fn transit_estimate_keeps_the_latest_samples_in_order() {
        let mut r = remote();
        let mut history = Vec::new();
        for i in 0..3 * TRANSITS_MAX {
            let transit = (i * 137 % 1109) as u64;
            r.record_transit(transit);
            history.push(transit.min(1000) as u16);
            let recent = &history[history.len().saturating_sub(TRANSITS_MAX)..];
            let mut ordered = recent.to_vec();
            ordered.sort_unstable();
            let expected = (recent.len() >= 10).then(|| u64::from(ordered[(recent.len() - 1) * 19 / 20]) + BODY_EVERY_MS);
            assert_eq!(r.lateness(), expected);
            assert_eq!(r.transits, recent);
        }
    }

    #[test]
    fn old_samples_in_the_same_slot_cannot_reopen_a_previous_epoch() {
        let mut r = remote();
        r.take(&ped(9, 60, 0.0), 60);
        let mut next = ped(1, 63, 1.0);
        next.header.epoch = 2;
        r.take(&next, 60);
        r.take(&ped(10, 65, 20.0), 60);
        assert_eq!(r.last, Some((2, 1)));
        assert_eq!(r.poses.back().unwrap().position[0], 1.0);
        assert_eq!(r.poses.len(), 1, "pas d'interpolation depuis l'instance précédente");
    }

    #[test]
    fn a_still_player_starts_on_time_after_a_gap() {
        let mut r = remote();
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
    fn scene_time_matches_the_server_grid_between_ticks() {
        for hz in [30, 60, 90, 120] {
            let grid = macca_resources::time::Grid::new(hz, 0, 0).unwrap();
            for ms in 0..=1000 {
                let us = ms * 1000;
                let tick = grid.rank(us);
                let offset_us = (us - grid.date(tick)) as u16;
                assert_eq!(scene_ms(tick as u32, offset_us, hz), ms, "{hz} Hz, décalage {offset_us} µs");
            }
        }
    }

    #[test]
    fn a_far_copy_is_led_often_enough_for_its_rail_at_any_frame_rate() {
        for (away, person) in [(10.0, false), (40.0, false), (200.0, false), (50.0, true), (90.0, true), (300.0, true)] {
            for frame_ms in [7u64, 16, 33, 50, 80] {
                let every = led_every_ms(away, person);
                let (mut last, mut worst, mut turn) = (0, 0, None);
                for now in (0..5000).step_by(frame_ms as usize) {
                    let t = (every != 0).then(|| (now + 21) / every);
                    if t.is_none() || t != turn {
                        (worst, last, turn) = (worst.max(now - last), now, t);
                    }
                }
                assert!(worst <= every + 2 * frame_ms && worst <= 140.max(frame_ms), "{away} m, {frame_ms} ms par image : {worst} ms sans elle");
            }
        }
        assert_eq!((led_every_ms(24.0, false), led_every_ms(59.0, true)), (0, 0), "de près, à chaque image");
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
            turn: None,
            led: 0,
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
