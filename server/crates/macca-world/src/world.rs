//! Le registre des entités, l'acceptation des poses, les zones d'intérêt et le relais. Sans fil ni horloge :
//! [`crate::worker`] le fait battre, les essais et le banc le conduisent à la main.

use std::collections::{BTreeMap, HashMap, HashSet};
mod actions;
mod objects;
mod population;
mod pushes;
mod scripts;

use macca_sync::{
    BODY_SIZE, Body, Clip, DOOR_BROKEN, Frame, Hands, Held, loose, NO_SLOT, WeaponBuild, VERSION_BODY, read_bodies, write_bodies, PedPose, Header, KIND_PED, KIND_VEHICLE, BATCH_MAX, EntityMessage, NetId, PartChanges, Pieces, Pose, VehicleLook, VehiclePose, VehicleWear, BATCH_HEADER_SIZE,
    PED_SIZE, VEHICLE_SIZE, FastLane, angle_to_radians, heading_to_radians, write_batch, read_batch, CompactPed,
    COMPACT_PED_SIZE, CompactSpeed, READS_SCENE, VERSION, VERSION_COMPACT, same_state,
    COMPACT_VEHICLE_SIZE, READS_RIDE, READS_SCRIPTS, compact_vehicle_prefix, write_compact_vehicle,
};

/// Rappel d'un personnage immobile, rapproché une seule fois à l'arrêt.
const STILL_REFRESH_US: u64 = 1_000_000;
const STOP_REFRESH_US: u64 = 100_000;

use crate::areas::Areas;
use crate::grid::{Cell, Grid};
use crate::alert_log::{AlertLog, Reason};
use crate::ids::{GENERATION_MAX, INDEX_MAX};
use crate::settings::{Settings, SpeedCheck};
pub use objects::Object;
pub use scripts::Orphan;

/// L'heure commune d'un battement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TickTime {
    /// Le battement en cours de la grille commune.
    pub tick: u64,
    /// Début de ce battement, en µs depuis le début de la session.
    pub start_us: u64,
    /// L'heure présente, en µs depuis le début de la session.
    pub us: u64,
}

impl TickTime {
    /// Pour les essais et le banc : une grille à `hz` partie de zéro.
    pub fn at_tick(tick: u64, hz: u32) -> TickTime {
        let start_us = (tick * 1_000_000).div_ceil(u64::from(hz.max(1)));
        TickTime { tick, start_us, us: start_us }
    }
}

/// Ce que le fil des scripts demande au monde, dans son ordre.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Le personnage est déjà numéroté par le fil des scripts ; le joueur voit et est vu dès sa première pose acceptée.
    Arrival { player: u32, instance: u32, ped: NetId, model: u64 },
    /// Son personnage part avec lui.
    Departure { player: u32 },
    /// Mandat 1 ; visible tout de suite avec une pose de départ.
    Create { netid: NetId, kind: u8, model: u64, owner: u32, instance: u32, pose: Option<Pose> },
    Destroy { netid: NetId },
    /// Un objet des scripts du serveur, posé ou changé ; puis ôté pour tous.
    PlaceObject { netid: NetId, object: Object },
    RemoveObject { netid: NetId },
    /// Les scripts veulent savoir qui connaît cette entité ([`World::witnesses`]), ou ne le veulent plus.
    Watch { netid: NetId, on: bool },
    /// Le créateur le retire. Le numéro ne revient au fil des scripts qu'une fois le véhicule vide.
    RetireVehicle { netid: NetId },
    /// Il ne simule plus cette entité de sa population (`Despawn`) : elle part pour tous, jamais redonnée (un véhicule occupé
    /// attend sa dernière sortie).
    Despawn { player: u32, netid: NetId },
    /// Ses entités le suivent sous un nouveau mandat, chacune avec un `Ownership`.
    Instance { player: u32, instance: u32 },
    /// Après une coupure : l'accueil et les `Create` de sa zone sont renvoyés, sans rejouer de vieille pose.
    Resume { player: u32 },
    /// Le modèle du personnage de ce joueur change : ceux qui le voient reçoivent un nouveau `Create`.
    PedModel { player: u32, model: u64 },
    /// La place de ce joueur (son `EntityMessage::Drive`) ; `pose` : un véhicule à créer à son nom (déjà numéroté).
    Drive { player: u32, vehicle: NetId, model: u64, seat: i8, pose: Option<Pose> },
    /// La tenue et l'arme en main de ce joueur (son `EntityMessage::Look`).
    Look { player: u32, outfit: u32, weapon: u32 },
    /// Une pose faite par le serveur pour un joueur d'essai, contrôlée comme une pose reçue.
    Pose { player: u32, pose: Pose },
    /// Les pièces de vêtement de ce joueur (son `EntityMessage::Clothes`).
    Clothes { player: u32, pieces: Pieces },
    /// Une part du reste de son apparence (son `EntityMessage::Appearance`).
    Appearance { player: u32, part: u8, pieces: Pieces },
    /// Invisible ou transparent : lui (`NetId::NONE`), ou la voiture qu'il conduit (son `EntityMessage::Opacity`).
    Opacity { player: u32, entity: NetId, alpha: u8 },
    /// Mouillé ou en sueur par un script (son `EntityMessage::Moisture`).
    Moisture { player: u32, wet: u8, sweat: u8 },
    /// La démarche qu'un script lui donne (son `EntityMessage::Style`).
    Style { player: u32, motion: u32, pace: u8 },
    /// Figé par un script : lui (`NetId::NONE`), ou une voiture qu'il simule (son `EntityMessage::Frozen`).
    Frozen { player: u32, entity: NetId, on: bool },
    /// Une explosion de ce joueur, ou ce qu'il a lancé (ses `EntityMessage::Blast` et `Flight`, déjà à son nom vide), redits à ceux qui le
    /// voient ; comptés, au plus SHOWS_PER_SECOND de chaque.
    Blast { player: u32, kind: u8, power: u16, at: [f32; 3] },
    /// Une vitre qu'il frappe (son `EntityMessage::Glass`), redite à ceux qui le voient.
    Glass { player: u32, at: [f32; 3], push: [f32; 3], profile: u8 },
    Flight { player: u32, model: u64, time_ms: u32, at: [f32; 3], turn: [i16; 3] },
    /// Une arme tombée (son `EntityMessage::Dropped`).
    Dropped { player: u32, key: u64, build: WeaponBuild, time_ms: u32, at: [f32; 3] },
    /// Un objet du décor qu'il déplace (son `EntityMessage::Loose`).
    Loose { player: u32, key: u64, object: Loose },
    /// Le véhicule sur lequel ce joueur est debout (son `EntityMessage::Aboard`).
    Aboard { player: u32, vehicle: NetId },
    /// Une réplique de ce joueur (son `EntityMessage::Speech`), redite à ceux qui le voient.
    Speech { player: u32, voice: u32, line: u32, take: u32 },
    /// Une porte qu'il pousse (son `EntityMessage::Door`), redite à ceux qui le voient.
    Door { player: u32, door: u64, time_ms: u32, ratio: i8 },
    /// Ses doigts (son `EntityMessage::Hands`), redits à ceux qui voient son corps copié.
    Hands { player: u32, hands: Hands },
    /// Les objets que tient ce joueur (son `EntityMessage::Held`).
    Held { player: u32, held: Held },
    /// Objet et mode sont deux états indépendants, chacun daté sur l'horloge des poses.
    HeldAt { player: u32, held: Held, epoch: u32, time_ms: u32 },
    PhoneAt { player: u32, act: u8, epoch: u32, time_ms: u32 },
    /// Une arme de ce joueur, telle qu'elle est montée (son `EntityMessage::Weapon`).
    Weapon { player: u32, bone: u32, build: WeaponBuild },
    /// Un coup porté par ce joueur au personnage `target` (son `EntityMessage::Hit`).
    Hit { player: u32, from: NetId, target: NetId, damage: u16, weapon: u32, stamp: Option<macca_sync::HitStamp> },
    /// Un geste ponctuel de ce joueur (son `EntityMessage::Act`), redit aux autres.
    Act { player: u32, act: u8 },
    /// L'animation de script de ce joueur (son `EntityMessage::Clip`), redite à ceux qui le voient.
    Clip { player: u32, clip: Clip },
    /// La tâche principale et celle du haut du corps, à l'heure de la même lecture.
    Clips { player: u32, time_ms: u32, clips: macca_sync::ClipPair },
    /// Une entité de la population de ce joueur, déjà numérotée : créée à son nom, il reçoit `Spawned`.
    Spawn { player: u32, token: u32, netid: NetId, kind: u8, model: u64, pose: Pose },
    /// Une entité qu'un script de ce joueur crée pour tous, déjà numérotée et acceptée par les ressources ; il reçoit `Spawned`.
    SpawnScripted { player: u32, token: u32, netid: NetId, kind: u8, resource: u32, model: u64, pose: Pose, orphan: Orphan },
    /// Ce qu'elle devient sans personne pour la simuler.
    Orphan { netid: NetId, orphan: Orphan },
    /// Ce joueur ne peut pas la simuler ; ou un de ses scripts veut le faire.
    Decline { player: u32, netid: NetId },
    Control { player: u32, netid: NetId },
    /// Son jeu vient de bousculer cette voiture garée.
    Push { player: u32, vehicle: NetId },
    /// Un script du serveur la supprime.
    EndScript { netid: NetId },
    /// Un objet que les scripts de ce joueur tiennent : sa place, sa rotation (radians), son opacité dans son jeu.
    MoveObject { player: u32, netid: NetId, position: [f32; 3], rotation: [f32; 3], alpha: u8 },
    AttachObject { player: u32, netid: NetId, on: macca_sync::Attachment, alpha: u8 },
    /// La place d'un personnage de la population d'un joueur (−3 : à pied), redite aux autres.
    NpcSeat { ped: NetId, vehicle: NetId, seat: i8 },
    /// Un personnage créé par un script du serveur, à personne.
    ServerPed { netid: NetId, resource: u32, model: u64, instance: u32, pose: Pose },
    /// La tenue et l'arme d'un personnage de la population d'un joueur, redites aux autres.
    NpcLook { ped: NetId, outfit: u32, weapon: u32 },
    /// Ce qu'un script a changé à l'apparence d'un personnage que ce joueur simule : `Clothes`, `Appearance`, `Moisture` ou `Opacity`, avec son NetId.
    NpcShown { ped: NetId, state: EntityMessage },
    /// L'animation qu'un script lui fait jouer (son `EntityMessage::Clips`).
    NpcClips { ped: NetId, time_ms: u32, clips: macca_sync::ClipPair },
    /// Le point que vise ce joueur (son `EntityMessage::Aim`), redit à ceux qui le voient.
    Aim { player: u32, point: [f32; 3] },
    /// Un coup de mêlée de ce joueur (son `EntityMessage::Strike`), redit à ceux qui le voient.
    Strike { player: u32, target: NetId, key: u32 },
    /// Ce joueur commence à monter dans un véhicule (son `EntityMessage::Board`), redit à ceux qui le voient ; `take` : il veut la
    /// place qu'un autre joueur tient.
    Board { player: u32, vehicle: NetId, seat: i8, take: bool },
    /// L'apparence d'un véhicule que ce joueur simule (son `EntityMessage::VehicleLook`).
    VehicleLook { player: u32, vehicle: NetId, look: VehicleLook },
    /// Son état (son `EntityMessage::VehicleWear`).
    VehicleWear { player: u32, vehicle: NetId, wear: VehicleWear },
    /// Ce que ses scripts ont changé à ses pièces (son `EntityMessage::VehicleParts`).
    VehicleParts { player: u32, vehicle: NetId, parts: PartChanges },
    /// Ce qu'il a cassé en tirant sur la voiture d'un autre (son `EntityMessage::VehicleHit`).
    VehicleHit { player: u32, vehicle: NetId, tyres: u8, windows: u8 },
}

/// Compte un fait de plus dans la seconde en cours ; vrai : il y en a trop.
fn too_many(counter: &mut (u64, u32), us: u64, most: u32) -> bool {
    let second = us / 1_000_000;
    if counter.0 != second {
        *counter = (second, 0);
    }
    counter.1 += 1;
    counter.1 > most
}

/// Le joueur d'une commande qu'un miroir refait.
fn commander(c: &Command) -> Option<u32> {
    match *c {
        Command::Blast { player, .. }
        | Command::Glass { player, .. }
        | Command::Despawn { player, .. }
        | Command::Flight { player, .. }
        | Command::Loose { player, .. }
        | Command::Dropped { player, .. }
        | Command::Speech { player, .. }
        | Command::Aboard { player, .. }
        | Command::Hands { player, .. }
        | Command::Aim { player, .. }
        | Command::Act { player, .. }
        | Command::Clip { player, .. }
        | Command::Clips { player, .. }
        | Command::Strike { player, .. }
        | Command::Look { player, .. }
        | Command::Held { player, .. }
        | Command::HeldAt { player, .. }
        | Command::PhoneAt { player, .. }
        | Command::Weapon { player, .. }
        | Command::Clothes { player, .. }
        | Command::Appearance { player, .. }
        | Command::Opacity { player, .. }
        | Command::Moisture { player, .. }
        | Command::Style { player, .. }
        | Command::Frozen { player, .. }
        | Command::PedModel { player, .. } => Some(player),
        _ => None,
    }
}

/// Ce que fait le joueur du miroir (essais) quand un autre fait `c`.
fn mirrored(c: &Command, (robot, offset): (u32, [f32; 3])) -> Option<Command> {
    let other = |player: u32| player != robot;
    Some(match *c {
        Command::Aim { player, point } if other(player) => Command::Aim { player: robot, point: [0, 1, 2].map(|i| point[i] + offset[i]) },
        // Le robot a son propre mandat.
        Command::Act { player, act } | Command::PhoneAt { player, act, .. } if other(player) => Command::Act { player: robot, act },
        Command::Clip { player, clip } if other(player) => Command::Clip { player: robot, clip },
        Command::Clips { player, time_ms, clips } if other(player) => Command::Clips { player: robot, time_ms, clips },
        Command::Strike { player, target, key } if other(player) => Command::Strike { player: robot, target, key },
        Command::Look { player, outfit, weapon } if other(player) => Command::Look { player: robot, outfit, weapon },
        Command::Blast { player, kind, power, at } if other(player) => Command::Blast { player: robot, kind, power, at: [0, 1, 2].map(|i| at[i] + offset[i]) },
        Command::Glass { player, at, push, profile } if other(player) => Command::Glass { player: robot, at: [0, 1, 2].map(|i| at[i] + offset[i]), push, profile },
        Command::Flight { player, model, time_ms, at, turn } if other(player) => {
            Command::Flight { player: robot, model, time_ms, at: [0, 1, 2].map(|i| at[i] + offset[i]), turn }
        }
        Command::Dropped { player, key, build, time_ms, at } if other(player) => {
            Command::Dropped { player: robot, key: !key, build, time_ms, at: [0, 1, 2].map(|i| at[i] + offset[i]) }
        }
        Command::Loose { object, .. } if object.state == loose::TAKEN => return None,
        Command::Loose { player, key, object } if other(player) => {
            let aside = |p: [f32; 3]| [0, 1, 2].map(|i| p[i] + offset[i]);
            Command::Loose { player: robot, key: !key, object: Loose { from: aside(object.from), at: aside(object.at), ..object } }
        }
        Command::Aboard { player, vehicle } if other(player) => Command::Aboard { player: robot, vehicle },
        Command::Speech { player, voice, line, take } if other(player) => Command::Speech { player: robot, voice, line, take },
        Command::Hands { player, hands } if other(player) => Command::Hands { player: robot, hands },
        Command::Held { player, held } | Command::HeldAt { player, held, .. } if other(player) => Command::Held { player: robot, held },
        Command::Weapon { player, bone, build } if other(player) => Command::Weapon { player: robot, bone, build },
        Command::Clothes { player, pieces } if other(player) => Command::Clothes { player: robot, pieces },
        Command::Appearance { player, part, pieces } if other(player) => Command::Appearance { player: robot, part, pieces },
        Command::Opacity { player, entity, alpha } if other(player) && entity.is_none() => Command::Opacity { player: robot, entity, alpha },
        Command::Moisture { player, wet, sweat } if other(player) => Command::Moisture { player: robot, wet, sweat },
        Command::Style { player, motion, pace } if other(player) => Command::Style { player: robot, motion, pace },
        Command::Frozen { player, entity, on } if other(player) && entity.is_none() => Command::Frozen { player: robot, entity, on },
        Command::PedModel { player, model } if other(player) => Command::PedModel { player: robot, model },
        _ => return None,
    })
}

/// Un objet du décor déplacé : son modèle, sa place d'origine, ce qu'il devient ([`macca_sync::loose`]), l'heure commune, sa place, sa rotation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loose {
    pub model: u64,
    pub from: [f32; 3],
    pub state: u8,
    pub time_ms: u32,
    pub at: [f32; 3],
    pub turn: [i16; 3],
}

impl Loose {
    fn message(&self, ped: NetId, key: u64) -> EntityMessage {
        let Loose { model, from, state, time_ms, at, turn } = *self;
        EntityMessage::Loose { ped, key, model, from, state, time_ms, at, turn }
    }
}

/// L'instance du décor et la clé locale, même après le départ de l'auteur.
type SceneryKey = (u32, u64);

/// Une place prise à un autre joueur, en attente de sa réponse ; `at` : où était le véhicule.
struct Claim {
    player: u32,
    vehicle: NetId,
    seat: i8,
    since_us: u64,
    at: [f32; 3],
}

/// Il doit être à la portière ; l'occupant a ce temps pour être sorti chez lui (la lutte dure 4 à 7 s dans le jeu) ; s'il a roulé
/// plus loin que ça, il est parti.
const CLAIM_REACH_M: f32 = 15.0;
/// Les portières d'une voiture qu'il ne simule pas, dites par un joueur à moins de ça d'elle (il y monte, assis compris).
const DOOR_REACH_M: f32 = 6.0;
/// Même portée que le pont pour les personnages debout sur un bateau ou une autre grande plateforme.
const ABOARD_REACH_M: f32 = 40.0;
const CLAIM_US: u64 = 9_000_000;
const CLAIM_AWAY_M: f32 = 8.0;
/// L'intention de prendre la place d'un joueur (`Board` avec `take`) vaut pour un `Drive` vers elle pendant ce temps (la prise
/// se joue 4 à 7 s chez le preneur avant qu'il s'y assoie).
const TAKE_US: u64 = 15_000_000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum RiderDistance {
    Near,
    Uncertain,
    Far,
}

/// Les explosions d'un joueur : au plus tant par seconde, de cette puissance (centièmes), à la portée d'un coup ; au-delà, écartées sans
/// sanction.
const BLASTS_PER_SECOND: u32 = 10;
/// Une vitre se frappe d'aussi près (un véhicule compris).
const PANES_PER_SECOND: u32 = 10;
const PANE_RANGE_M: f32 = 12.0;
/// Les répliques d'un personnage : au plus tant par seconde.
const LINES_PER_SECOND: u32 = 4;
const BLAST_POWER_MAX: u16 = 2000;

/// Une porte arrachée l'est pour ceux qui arrivent pendant dix minutes ; au plus tant de portes retenues.
const DOOR_BROKEN_US: u64 = 600_000_000;
const DOORS_MAX: usize = 512;

/// Les voitures du miroir d'essai, hors des numéros que le serveur donne.
const MIRROR_CARS: u32 = 60_000;

/// Plus loin, des doigts ne se voient pas (au plus `sync_bodyMeters`).
const HANDS_M: f32 = 20.0;
/// Entré à `sync_bodyMeters`, un corps n'est plus relayé qu'au-delà de tant de fois cette distance : au bord, le corps copié et
/// l'animation du jeu ne se succèdent plus à chaque pas.
const BODY_EXIT: f32 = 1.15;
/// Les objets du décor déplacés : tant à la fois, à cette portée de la main, jetés à cette distance, rendus au décor après ce temps.
const LOOSE_MAX: usize = 256;
const LOOSE_HAND_M: f32 = 6.0;
const LOOSE_THROWN_M: f32 = 120.0;
const LOOSE_US: u64 = 600_000_000;
const LOOSE_PER_SECOND: u32 = 60;
/// Une arme tombée : moins longtemps, comme dans le jeu ; à cette distance de qui la simule ou la prend.
const DROPPED_US: u64 = 170_000_000;
const DROPPED_M: f32 = 400.0;
const DROPPED_HAND_M: f32 = 8.0;
/// Les corps de passants pris dans un lot.
const BATCH_BODIES: usize = 8;

/// Un coup n'est transmis qu'à cette distance au plus entre le tireur et sa cible, plafonné à HIT_DAMAGE_MAX, et au
/// plus HITS_PER_SECOND par tireur et par seconde : au-delà, écarté sans sanction.
const HIT_RANGE_M: f32 = 500.0;
const HIT_DAMAGE_MAX: u16 = 1000;
const HITS_PER_SECOND: u32 = 30;

/// Pourquoi une pose reçue est écartée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoseError {
    /// Le joueur n'est pas (ou plus) là.
    UnknownPlayer,
    /// Aucune entité à cet index.
    Unknown,
    /// Une autre génération : l'entité qu'elle visait n'existe plus.
    Generation,
    /// L'entité n'est pas simulée par ce joueur.
    Owner,
    /// Un ancien mandat (avant un changement de propriétaire ou d'instance).
    Epoch,
    /// Une pose de véhicule pour un personnage, ou l'inverse.
    Kind,
    /// L'entité n'est pas dans l'instance du joueur.
    Instance,
    /// Une séquence qui n'avance pas (un doublon, un paquet en retard).
    Sequence,
    /// Datée trop loin dans le futur.
    Future,
    /// Trop vieille pour la fenêtre réseau ou incompatible avec la chronologie du véhicule ou du personnage.
    Stale,
    /// Hors du monde : plus loin que [`WORLD_LIMIT_M`] du centre, ou hors de [`WORLD_FLOOR_M`] à [`WORLD_CEILING_M`].
    OutOfWorld,
    /// Une vitesse déclarée qu'aucun véhicule n'atteint ([`IMPOSSIBLE_SPEED`]).
    ImpossibleSpeed,
    /// Plus vite que le plafond, ou un saut, avec `sync_speedCheck correct` (sinon notée et acceptée).
    TooFast,
}

const ERROR_COUNT: usize = 13;

/// Les limites du monde, larges : seul l'impossible est écarté. Le monde du jeu tient dans
/// quelques kilomètres autour du centre.
pub const WORLD_LIMIT_M: f32 = macca_sync::WORLD_M;
pub const WORLD_FLOOR_M: f32 = -2_000.0;
pub const WORLD_CEILING_M: f32 = 20_000.0;
/// En m/s : aucun véhicule du jeu ne va si vite (le format plafonne la vitesse déclarée à 327 m/s).
pub const IMPOSSIBLE_SPEED: f32 = 300.0;

/// Les compteurs du monde, depuis son départ.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Counters {
    pub poses_accepted: u64,
    /// Celles qui changent quelque chose, ou le renvoi d'une seconde d'un immobile : les seules relayées.
    pub poses_relayable: u64,
    /// Par [`PoseError`], dans l'ordre de l'énumération.
    pub refused: [u64; ERROR_COUNT],
    pub unreadable_batches: u64,
    /// Les poses acceptées au-delà des plafonds de l'anti-triche.
    pub speed_alerts: u64,
    pub teleport_alerts: u64,
    /// Les messages d'entité produits.
    pub create: u64,
    pub remove: u64,
    pub ownership_changes: u64,
    /// Ce qui est parti par la voie rapide.
    pub batches_sent: u64,
    pub poses_sent: u64,
    pub bodies_sent: u64,
    pub bytes_sent: u64,
    /// Les lots que la voie a refusés (plus de crédit, joueur parti).
    pub sends_refused: u64,
}

impl Counters {
    pub fn refused(&self, r: PoseError) -> u64 {
        self.refused[r as usize]
    }

    pub fn total_refused(&self) -> u64 {
        self.refused.iter().sum()
    }
}

/// Une entité du registre.
#[derive(Clone, Debug)]
pub struct Record {
    pub netid: NetId,
    pub kind: u8,
    /// L'identité de sa fiche dans le moteur du jeu ; 0 : pas encore connue.
    pub model: u64,
    /// Le joueur qui la simule ; 0 : le serveur.
    pub owner: u32,
    pub epoch: u32,
    pub instance: u32,
    /// La dernière pose acceptée, ou celle de sa création.
    pub pose: Option<Pose>,
    /// La séquence de la dernière pose acceptée sous ce mandat.
    pub sequence: Option<u32>,
    /// L'heure de capture de cette pose, en µs de la session.
    pub time_us: u64,
    /// Monte à chaque pose acceptée qui change quelque chose (ou une fois par seconde) : « plus neuve que la dernière
    /// envoyée ».
    pub version: u64,
    cell: Option<Cell>,
    /// À partir de quand relayer aussi une capture inchangée, en µs de la session.
    refresh_us: u64,
    /// Début de la série continue de captures du véhicule dans ce mandat.
    trip_us: u64,
    /// Née de la population d'un joueur (`Spawn`) : à son départ, elle passe au plus proche qui la voit.
    population: bool,
}

/// Ce qu'un joueur voit.
struct View {
    instance: u32,
    /// L'heure d'entrée dans une nouvelle instance. Les corps datés d'avant ne doivent pas y apparaître.
    changed_ms: Option<u64>,
    /// Dernière transition entre vie et mort du personnage du joueur.
    life_us: Option<u64>,
    carry: actions::CarryClock,
    /// Une correction d'horloge pendant la marche n'efface pas la date la plus récente du personnage.
    last_pose_us: u64,
    ped: NetId,
    visible: Vec<Visible>,
    /// Index trié des grandes zones. L'ordre des poses et des créations ne change pas.
    visible_keys: Vec<u64>,
    /// À refaire au prochain battement : arrivée, première pose, instance, reprise.
    zone_due: bool,
    /// Les personnages qui suivent dans la nouvelle instance ont encore leur ancienne copie.
    refresh_peds: bool,
    /// Sinon, le battement où la refaire : une échéance, pas un modulo, qu'un battement sauté ne fait pas rater.
    next_zone: u64,
    /// La plus haute version de lot qu'il annonce lire (ses propres lots) ; 0 : un programme d'avant.
    reads: u8,
    /// Même un conducteur isolé doit pouvoir négocier les créations numérotées.
    advertised: bool,
    /// Ce que le serveur permet (`Rules`) lui a été dit.
    rules_told: bool,
    /// Sa place dans un véhicule (−1 : il le conduit) ; `None` : à pied.
    seat: Option<(NetId, i8)>,
    /// Mandat de la voiture qui corrobore la dernière pose du passager. Zéro à la sortie.
    passenger_epoch: u32,
    /// Deux captures ordinaires consécutives à la même place, en mouvement.
    steady_passenger: bool,
    /// Mandat et séquence d'une voiture qu'il simulait déjà avant de prendre le volant.
    before_driving: Option<(u32, u32)>,
    /// Les portes arrachées avant lui lui ont été dites.
    doors_told: bool,
    /// Ses explosions de cette seconde.
    blasts: (u64, u32),
    /// Ses vitres frappées, de même.
    panes: (u64, u32),
    /// Ses objets déplacés, de même.
    loose: (u64, u32),
    /// Ses répliques de cette seconde.
    lines: (u64, u32),
    /// Les entités de scripts qu'il a demandé à simuler, de même.
    controls: (u64, u32),
    /// Les octets de corps qu'il peut encore recevoir.
    body_credit: f32,
    /// Dernier petit crédit laissé à la voie pour atteindre les 72 octets d'une voiture.
    vehicle_hold: u8,
    /// Le joueur dont il reçoit la population (lui-même : il la fournit ; 0 : personne).
    source: u32,
    /// Les sources de tous ceux de son instance lui sont à redire (arrivée, reprise, instance).
    sources_due: bool,
    /// Il envoie ses poses par la voie rapide : un vrai jeu. Le joueur d'essai du serveur n'en envoie pas, et ne fait vivre aucune
    /// population : il n'entre pas dans les zones.
    lane: bool,
}

impl View {
    fn key(id: NetId) -> u64 {
        u64::from(id.index) << 32 | u64::from(id.generation)
    }

    fn index_visible(&mut self) {
        self.visible_keys.clear();
        if self.visible.len() >= 32 {
            self.visible_keys.extend(self.visible.iter().map(|v| Self::key(v.netid)));
            self.visible_keys.sort_unstable();
        }
    }

    fn sees(&self, id: NetId) -> bool {
        if self.visible_keys.is_empty() {
            self.visible.iter().any(|v| v.netid == id)
        } else {
            self.visible_keys.binary_search(&Self::key(id)).is_ok()
        }
    }

    /// Il reçoit le corps de ce personnage.
    fn body_near(&self, id: NetId) -> bool {
        self.visible.iter().any(|v| v.netid == id && v.body_near)
    }
}

/// La place d'un personnage ; à pied : −3, sans véhicule.
fn seat_message(ped: NetId, seat: Option<(NetId, i8)>) -> EntityMessage {
    match seat {
        Some((vehicle, seat)) => EntityMessage::Seat { ped, vehicle, seat },
        None => EntityMessage::Seat { ped, vehicle: NetId::NONE, seat: -3 },
    }
}

/// Délai maximal du rattrapage du décor à l'arrivée.
const DOORS_TOLD_S: u64 = 5;
/// Au plus tant d'états gardés par personnage : sa place, sa tenue, ses vêtements, son apparence, ses objets, ses armes.
const SHOWN_MAX: usize = 20;

/// L'état d'un personnage qui n'a rien de spécial : à pied, les mains vides, sans rien porter. Celui de sa naissance.
fn is_plain(m: &EntityMessage) -> bool {
    match m {
        EntityMessage::Seat { vehicle, .. } | EntityMessage::Aboard { vehicle, .. } => vehicle.is_none(),
        EntityMessage::Look { outfit, weapon, .. } => (*outfit, *weapon) == (0, 0),
        EntityMessage::Clothes { pieces, .. } | EntityMessage::Appearance { pieces, .. } => pieces.as_slice().is_empty(),
        EntityMessage::Opacity { alpha, .. } => *alpha == u8::MAX,
        EntityMessage::Moisture { wet, sweat, .. } => (*wet, *sweat) == (0, 0),
        EntityMessage::Style { motion, pace, .. } => (*motion, *pace) == (0, 0),
        EntityMessage::Frozen { on, .. } => !on,
        EntityMessage::Held { held, .. } => held.as_slice().is_empty(),
        EntityMessage::Weapon { build, .. } => build.weapon == 0,
        _ => false,
    }
}

/// Un programme de ce niveau lit ce message ; les plus anciens états se lisent tous.
fn read_by(m: &EntityMessage, reads: u8) -> bool {
    let level = match m {
        EntityMessage::Style { .. } => macca_sync::READS_STYLE,
        EntityMessage::Frozen { .. } => macca_sync::READS_FROZEN,
        EntityMessage::VehicleParts { .. } => macca_sync::READS_PARTS,
        _ => 0,
    };
    reads >= level
}

/// Le même état d'un personnage : la nouvelle valeur remplace l'ancienne.
fn same_subject(a: &EntityMessage, b: &EntityMessage) -> bool {
    match (a, b) {
        (EntityMessage::Weapon { bone: a, .. }, EntityMessage::Weapon { bone: b, .. }) => a == b,
        (EntityMessage::Appearance { part: a, .. }, EntityMessage::Appearance { part: b, .. }) => a == b,
        _ => std::mem::discriminant(a) == std::mem::discriminant(b),
    }
}

/// Une entité visible d'un joueur, et ce qu'il en a reçu.
#[derive(Clone, Copy, Debug)]
struct Visible {
    netid: NetId,
    kind: u8,
    /// Celui qui la simule, tel qu'il le sait.
    owner: u32,
    /// La version de la dernière pose envoyée (celle du `Create` au départ).
    sent_version: u64,
    /// Le battement de cet envoi.
    send_tick: u64,
    /// L'heure (ms) du dernier corps envoyé, et son battement.
    sent_body: Option<u32>,
    body_tick: u64,
    /// Son corps est à portée ([`BODY_EXIT`]).
    body_near: bool,
}

/// Une alerte de l'anti-triche.
enum Alert {
    Speed { m_s: f32, cap: f32 },
    Teleport { meters: f32, seconds: f32 },
}

/// Ce qu'une entité montre aux scripts : sa dernière pose acceptée.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Summary {
    pub generation: u32,
    pub position: [f32; 3],
    /// Le cap en degrés, de 0 à 360.
    pub heading_degrees: f32,
    pub owner: u32,
    pub instance: u32,
}

/// Dernière pose réelle du personnage, même lorsqu'il est dans un véhicule.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerSample {
    pub position: [f32; 3],
    /// Heure de capture en microsecondes de la session. Vérifier son âge à l'utilisation.
    pub time_us: u64,
    pub epoch: u32,
    pub sequence: u32,
    pub instance: u32,
    /// Vrai si la dernière pose du personnage ne porte pas l'allure `Dead`.
    pub alive: bool,
}

/// Dernière pose du véhicule reçue sous le mandat du conducteur, après sa prise de place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DriverSample {
    pub vehicle: NetId,
    pub position: [f32; 3],
    /// Heure commune de capture en microsecondes, indépendante du battement de publication.
    pub time_us: u64,
    pub epoch: u32,
    pub sequence: u32,
    pub instance: u32,
}

/// Une seconde avant de croire qu'un joueur ne connaît plus une entité surveillée.
const WITNESS_TICKS: u64 = 60;

/// Publié à chaque battement pour le fil des scripts.
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub tick: u64,
    /// Par index d'entité : son résumé, si elle a une pose.
    entities: Vec<Option<Summary>>,
    /// Triés par numéro de joueur. Son personnage distingue deux sessions du même numéro.
    characters: Vec<(u32, NetId, PlayerSample)>,
    drivers: Vec<(u32, NetId, DriverSample)>,
    /// Qui est assis où : le personnage, le véhicule, la place (−1 : le conducteur).
    pub seats: Vec<(NetId, NetId, i8)>,
    pub(crate) applied_commands: u64,
    pub counters: Counters,
    pub players: usize,
    /// Durée du dernier battement, en µs ; posée par le fil, comme les trois suivants.
    pub duration_us: u64,
    /// Battements faits et sautés depuis le départ du fil, puis retard du dernier réveil sur son battement, en µs.
    pub ticks: u64,
    pub skipped_ticks: u64,
    pub wake_delay_us: u64,
}

impl Snapshot {
    fn sample<T: Copy>(rows: &[(u32, NetId, T)], player: u32, ped: NetId) -> Option<T> {
        let i = rows.binary_search_by_key(&player, |row| row.0).ok()?;
        let (_, current, sample) = rows[i];
        (ped == current).then_some(sample)
    }

    pub(crate) fn players_at(&self, mut visit: impl FnMut(u32, u32, [f32; 3])) {
        self.characters.iter().for_each(|(player, _, s)| visit(*player, s.instance, s.position));
    }

    pub(crate) fn player_sample(&self, player: u32, ped: NetId) -> Option<PlayerSample> {
        Self::sample(&self.characters, player, ped)
    }

    pub(crate) fn driver_sample(&self, player: u32, ped: NetId) -> Option<DriverSample> {
        Self::sample(&self.drivers, player, ped)
    }

    /// Si elle existe et a une pose.
    pub fn entity(&self, id: NetId) -> Option<&Summary> {
        self.entities.get(id.index as usize)?.as_ref().filter(|r| r.generation == id.generation)
    }
}

/// Le miroir serré d'une fiche : ce que les zones et le relais lisent à chaque battement, sans la pose entière.
#[derive(Clone, Copy, Default)]
struct Mirror {
    /// 0 : aucune entité à cet index.
    generation: u32,
    instance: u32,
    owner: u32,
    kind: u8,
    with_pose: bool,
    player: bool,
    /// La présence et l'heure du corps tiennent dans les octets d'alignement du miroir.
    with_body: bool,
    body_ms: u32,
    position: [f32; 3],
    version: u64,
    /// Une entité de la population : le fournisseur de sa zone, seuls ceux qui la reçoivent de lui la voient ; 0 : tous.
    area: u32,
}

/// Le miroir de ce NetId, s'il vit.
fn live_mirror(mirrors: &[Mirror], id: NetId) -> Option<&Mirror> {
    mirrors.get(id.index as usize).filter(|p| p.generation == id.generation && p.generation != 0)
}

fn vehicle_in(mirrors: &[Mirror], id: NetId, instance: u32) -> bool {
    live_mirror(mirrors, id).is_some_and(|v| v.kind == KIND_VEHICLE && v.instance == instance)
}

fn dead(pose: Option<&Pose>) -> bool {
    matches!(pose, Some(Pose::Ped(p)) if p.gait == macca_sync::Gait::Dead)
}

/// Le relais ne consultera la table des corps que pour les poses effectivement retenues.
fn keep_body(mirrors: &mut [Mirror], bodies: &mut HashMap<NetId, Body>, id: NetId, body: Body) {
    if let Some(p) = mirrors.get_mut(id.index as usize).filter(|p| p.generation == id.generation && p.generation != 0) {
        (p.with_body, p.body_ms) = (true, body.time_ms);
        bodies.insert(id, body);
    }
}

/// Celle du datagramme du chemin vers ce joueur, jamais plus que `BATCH_MAX`.
fn batch_max_size(lane: &dyn FastLane, player: u32) -> usize {
    lane.batch_max(player).min(BATCH_MAX)
}

#[derive(Clone, Copy, Default)]
enum CompactPose {
    #[default]
    Full,
    Ped { ordinary: [u8; COMPACT_PED_SIZE], speed: CompactSpeed },
    Vehicle([u8; 6]),
}

impl CompactPose {
    fn vehicle_prefix(&self, reads: u8) -> Option<[u8; 6]> {
        match self {
            Self::Vehicle(prefix) if reads >= READS_SCENE => Some(*prefix),
            _ => None,
        }
    }
}

pub struct World {
    r: Settings,
    /// Par index.
    records: Vec<Option<Record>>,
    /// Les seuls index simulés par chaque joueur, dans l'ordre du registre.
    by_owner: HashMap<u32, Vec<u32>>,
    /// Par index, le miroir serré des fiches.
    mirrors: Vec<Mirror>,
    /// Par index, la dernière pose acceptée déjà au format figé : le relais ne fait que la copier.
    bytes: Vec<[u8; VEHICLE_SIZE]>,
    /// Par index, la pose courte du personnage ou le préfixe du véhicule.
    compact: Vec<CompactPose>,
    grid: Grid,
    players: BTreeMap<u32, View>,
    /// La dernière pose du corps de chaque joueur qui l'envoie.
    bodies: HashMap<NetId, Body>,
    /// Passagers dont le trajet est confirmé par le conducteur, pour ce relais seulement.
    riders: HashMap<NetId, Rider>,
    /// Les portes arrachées : par qui, et quand (µs).
    broken_doors: HashMap<SceneryKey, (NetId, u64)>,
    /// Les objets du décor déplacés, par clé : l'objet, le joueur qui l'a touché en dernier et son personnage, l'heure.
    loose: HashMap<SceneryKey, (Loose, u32, NetId, u64)>,
    /// Parmi eux, les armes tombées.
    dropped: HashMap<SceneryKey, WeaponBuild>,
    /// La dernière version donnée à une pose acceptée.
    version: u64,
    /// Par index, la dernière passe qui l'a marqué. Chaque zone et chaque relais ont leur propre passe.
    marks: Vec<u64>,
    pass: u64,
    alert_log: AlertLog,
    pub counters: Counters,
    // Des tampons gardés d'un battement à l'autre.
    candidates: Vec<(f32, u32, u8)>,
    ranking: Vec<(f32, bool, usize)>,
    to_remove: Vec<NetId>,
    outbox: Vec<(u64, f32, usize)>,
    /// Les corps à relayer à ce témoin : (passant, battement du dernier envoi, visible).
    body_due: Vec<(bool, u64, usize)>,
    /// Le lot en cours, en-tête compris, et les visibles qu'il porte.
    batch: Vec<u8>,
    members: Vec<usize>,
    /// L'en-tête des lots de ce battement.
    batch_header: [u8; BATCH_HEADER_SIZE],
    buffer: Vec<u8>,
    /// Prochain rattrapage du décor, avancé au premier battement lors d'un changement d'instance.
    next_scenery_tick: u64,
    /// Ce qui dure d'un personnage (sa place, sa tenue, ce qu'il porte) : dit à qui le voit à chaque changement, et avec son `Create`.
    shown: HashMap<NetId, Vec<EntityMessage>>,
    /// Places annoncées par la population. Une confirmation de joueur libère uniquement sa place.
    npc_seats: HashMap<(NetId, i8), NetId>,
    /// Les entités surveillées, et ce qui a changé : ce joueur la connaît (il la voit ou la simule), ou plus. Le fil des scripts écarte les
    /// répétitions.
    watched: HashSet<NetId>,
    /// Celles à vérifier, et à quel battement.
    reviews: HashMap<NetId, u64>,
    pub(crate) witnesses: Vec<(u32, NetId, bool)>,
    /// Dernière confirmation de volant à vérifier à la clôture du battement.
    driving_due: HashMap<u32, NetId>,
    actions: HashMap<NetId, actions::Active>,
    life_resets: HashMap<NetId, actions::Reset>,
    /// Échéance du contrôle de position, uniquement pour les retours en véhicule ambigus.
    return_checks: HashMap<NetId, u64>,
    next_expiry_ms: u64,
    /// Par tireur : la seconde en cours et ses coups transmis.
    hit_rate: HashMap<u32, (u64, u32)>,
    claims: Vec<Claim>,
    /// L'intention de chaque joueur de prendre une place qu'un autre tient (`Board` avec `take`) : laquelle, depuis quand.
    takes: HashMap<u32, (NetId, i8, u64)>,
    /// L'apparence des véhicules, dite avec leur `Create`.
    vehicle_looks: HashMap<NetId, VehicleLook>,
    vehicle_wears: HashMap<NetId, VehicleWear>,
    /// Celles qu'un script a changées seulement.
    vehicle_parts: HashMap<NetId, PartChanges>,
    /// Les voitures cachées ou transparentes, et celles qu'un script a figées.
    vehicle_opacities: HashMap<NetId, u8>,
    vehicles_frozen: HashSet<NetId>,
    objects: objects::Objects,
    /// Le dernier à avoir simulé chaque véhicule garé.
    last_drivers: HashMap<NetId, u32>,
    /// Position définitive à confirmer si la voiture reste garée à la fin du battement.
    parked: HashSet<NetId>,
    /// Véhicules à retirer dès la dernière sortie. Le booléen marque ceux encore occupés lors du contrôle.
    retiring: HashMap<NetId, bool>,
    seats_changed: bool,
    /// Vérifier les liens après le dernier déplacement du groupe, avant les zones.
    check_vehicle_links: bool,
    pub(super) retired: Vec<NetId>,
    /// Les entités de population passées à un autre joueur, pour le fil des scripts.
    pub(super) handed: Vec<(NetId, u32)>,
    /// Essais : la voiture d'un joueur du miroir, par celle qu'elle copie.
    mirror_cars: HashMap<(u32, NetId), NetId>,
    mirror_next: u32,
    /// Les zones de la population, refaites au pas des zones, et aussitôt après une arrivée, un départ ou un changement d'instance.
    areas: Areas,
    next_areas: u64,
    areas_due: bool,
    /// Les entités créées par les scripts des joueurs, et le battement de leur prochaine relecture.
    scripts: HashMap<NetId, scripts::Script>,
    next_scripts: u64,
    /// Les voitures garées que des joueurs bousculent, et le battement de leur prochaine relecture.
    pushed: HashMap<NetId, pushes::Pushed>,
    next_pushed: u64,
}

fn distance2(a: [f32; 3], b: [f32; 3]) -> f32 {
    let (x, y, z) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    x * x + y * y + z * z
}

fn norm_cm(v: [i16; 3]) -> f32 {
    v.iter().map(|&c| f32::from(c) * f32::from(c)).sum::<f32>().sqrt()
}

fn header_mut(p: &mut Pose) -> &mut Header {
    match p {
        Pose::Ped(x) => &mut x.header,
        Pose::Vehicle(v) => &mut v.header,
    }
}

/// La fiche de ce NetId, s'il vit.
fn alive(records: &[Option<Record>], id: NetId) -> Option<&Record> {
    records.get(id.index as usize)?.as_ref().filter(|f| f.netid == id)
}

/// L'heure de capture d'une pose, en µs de la session : le début de son battement (compté depuis celui en cours) et
/// son décalage.
fn capture_us(hz: u32, e: &Header, h: TickTime) -> i64 {
    // Seuls les 32 bits bas voyagent. La fenêtre d'admission est beaucoup plus courte qu'un demi-tour.
    let gap = i64::from(e.tick.wrapping_sub(h.tick as u32) as i32);
    let base = h.start_us as i64 + i64::from(e.offset_us);
    if gap == 0 {
        return base;
    }
    // Comme Grid::date, arrondir chaque borne vers le haut. Tronquer la durée entre les deux
    // avançait parfois une capture identique de 1 µs selon l'heure de réception. Une seconde
    // suffit pour retrouver la phase, même quand le battement reçu précède le retour à zéro.
    let hz = i64::from(hz.max(1));
    let phase = (h.tick % hz as u64) as i64;
    let date = |tick: i64| -(-tick * 1_000_000).div_euclid(hz);
    base + date(phase + gap) - date(phase)
}

/// La pose dépasse-t-elle les plafonds de l'anti-triche, par rapport à la précédente ?
fn cap(r: &Settings, before: &Pose, before_us: u64, pose: &Pose, capture: i64) -> Option<Alert> {
    let d = distance2(before.position(), pose.position()).sqrt();
    // (Deux poses du même instant : un battement de 10 ms au moins entre elles.)
    let seconds = (capture - before_us as i64).max(10_000) as f32 / 1e6;
    let declared = match pose {
        Pose::Ped(p) => norm_cm(p.velocity),
        Pose::Vehicle(v) => norm_cm(v.velocity),
    } / 100.0;
    let cap = if pose.kind() == KIND_PED { r.max_ped_speed } else { r.max_vehicle_speed };
    let m_s = (d / seconds).max(declared);
    if m_s <= cap {
        return None;
    }
    Some(if d > r.teleport_m { Alert::Teleport { meters: d, seconds } } else { Alert::Speed { m_s, cap } })
}

const RIDE_SKEW_US: u64 = 250_000;

enum Rider {
    /// Les positions se taisent mais la voiture confirme encore la portée des gestes.
    Following([f32; 3]),
    /// La position peut accompagner celle de la voiture au battement suivant.
    Steady(NetId),
}

fn steady_ride(before: Option<&Pose>, now: &Pose) -> bool {
    let (Some(Pose::Ped(a)), Pose::Ped(b)) = (before, now) else { return false };
    a.gait == macca_sync::Gait::Still && b.gait == a.gait && a.flags == 0 && b.flags == 0
        && norm_cm(a.velocity) >= 100.0 && norm_cm(b.velocity) >= 100.0
        && a.velocity.iter().zip(b.velocity).all(|(&old, new)| old.abs_diff(new) <= 200)
}

/// La dernière position du passager et la voiture actuelle appartiennent
/// au même trajet, sans interruption ni changement de pilote.
fn passenger_car<'a>(records: &'a [Option<Record>], view: &View, previous_us: u64) -> Option<&'a Record> {
    let (id, seat) = view.seat?;
    if seat < 0 || view.passenger_epoch == 0 { return None; }
    alive(records, id).filter(|car| car.kind == KIND_VEHICLE && car.instance == view.instance
        && car.epoch == view.passenger_epoch && car.owner != 0 && car.sequence.is_some()
        && car.trip_us <= previous_us && car.time_us > previous_us)
}

fn passenger_scope(records: &[Option<Record>], view: &View) -> Option<[f32; 3]> {
    if view.passenger_epoch == 0 { return None; }
    let car = passenger_car(records, view, view.last_pose_us)?;
    if car.time_us - view.last_pose_us <= RIDE_SKEW_US { return None; }
    car.pose.as_ref().map(Pose::position)
}

/// Le déplacement rapide d'un occupant doit être corroboré par la voiture.
fn riding_fast(r: &Settings, records: &[Option<Record>], view: &View, player: u32, ped: &PedPose, at: u64, speed: f32) -> bool {
    const PASSENGER_DELAY: f32 = 0.5;
    const BRAKING_SEAT_M: f32 = 3.0;
    let Some((id, seat)) = view.seat else { return false };
    if seat < -1 || speed > r.max_vehicle_speed || view.ped != ped.header.netid {
        return false;
    }
    let Some(car) = alive(records, id) else { return false };
    if car.instance != view.instance || car.owner == 0 || (seat == -1) != (car.owner == player)
        || car.sequence.is_none() || at.abs_diff(car.time_us) > RIDE_SKEW_US.min(r.age_max_us)
    {
        return false;
    }
    let Some(Pose::Vehicle(v)) = car.pose.as_ref() else { return false };
    let velocity = v.velocity.map(|c| f32::from(c) / 100.0);
    let speed2 = velocity.iter().map(|c| c * c).sum::<f32>();
    // Au plus 20 m/s² de variation sur les 750 ms de décalage possibles et
    // 6 m/s de correction du rail. Réduire cette marge si le serveur a
    // choisi un plafond à pied très bas et que la voiture roule au pas.
    let pace = speed2.sqrt();
    let margin = (pace * 0.5).min(21.0);
    if pace > r.max_vehicle_speed {
        return false;
    }
    // À la reprise après freinage, la moyenne sur tout le trajet peut
    // dépasser la vitesse actuelle. Garder le plafond absolu et exiger
    // une place proche, confirmée avant et après le silence.
    let braking = speed > pace + margin;
    if braking && (at.saturating_sub(view.last_pose_us) <= RIDE_SKEW_US
        || passenger_car(records, view, view.last_pose_us).is_none())
    {
        return false;
    }
    if pace < 1.0 {
        return seat >= 0 && norm_cm(ped.velocity) < 100.0
            && distance2(ped.position, v.position) <= BRAKING_SEAT_M * BRAKING_SEAT_M;
    }
    if ped.velocity == [0; 3] {
        // Certains sièges donnent une vitesse relative nulle. Le déplacement
        // qui a déclenché l'alerte doit alors aller dans le sens de la voiture.
        let Some(last) = alive(records, view.ped).and_then(|p| p.pose.as_ref()) else { return false };
        let before = last.position();
        if (0..3).map(|i| (ped.position[i] - before[i]) * velocity[i]).sum::<f32>() <= 0.0 {
            return false;
        }
    } else if distance2(velocity, ped.velocity.map(|c| f32::from(c) / 100.0)) > margin * margin {
        return false;
    }
    // Ramener la voiture à la date du personnage. Le passager peut encore
    // se trouver en arrière sur la trajectoire affichée de son conducteur.
    let dt = (at as i64 - car.time_us as i64) as f32 / 1e6;
    let delta = [0, 1, 2].map(|i| ped.position[i] - v.position[i] - velocity[i] * dt);
    let behind = if seat == -1 { 0.0 } else {
        let along = (0..3).map(|i| velocity[i] * delta[i]).sum::<f32>() / speed2;
        along.clamp(-PASSENGER_DELAY, 0.0)
    };
    let reach = if braking { BRAKING_SEAT_M } else { CLAIM_REACH_M };
    distance2(delta, velocity.map(|c| c * behind)) <= reach * reach
}

impl World {
    pub fn new(r: Settings) -> World {
        World {
            next_scenery_tick: DOORS_TOLD_S * u64::from(r.hz.max(1)),
            hit_rate: HashMap::new(),
            shown: HashMap::new(),
            npc_seats: HashMap::new(),
            watched: HashSet::new(),
            reviews: HashMap::new(),
            witnesses: Vec::new(),
            driving_due: HashMap::new(),
            actions: HashMap::new(),
            life_resets: HashMap::new(),
            return_checks: HashMap::new(),
            next_expiry_ms: 0,
            claims: Vec::new(),
            takes: HashMap::new(),
            vehicle_looks: HashMap::new(),
            vehicle_wears: HashMap::new(),
            vehicle_parts: HashMap::new(),
            vehicle_opacities: HashMap::new(),
            vehicles_frozen: HashSet::new(),
            objects: Default::default(),
            last_drivers: HashMap::new(),
            parked: HashSet::new(),
            retiring: HashMap::new(),
            seats_changed: false,
            check_vehicle_links: false,
            retired: Vec::new(),
            handed: Vec::new(),
            mirror_cars: HashMap::new(),
            mirror_next: 0,
            areas: Areas::new(r.areas),
            next_areas: 0,
            areas_due: false,
            scripts: HashMap::new(),
            next_scripts: 0,
            pushed: HashMap::new(),
            next_pushed: 0,
            grid: Grid::new(r.cell_m),
            alert_log: AlertLog::new(r.log_period_us),
            r,
            records: Vec::new(),
            by_owner: HashMap::new(),
            mirrors: Vec::new(),
            bytes: Vec::new(),
            compact: Vec::new(),
            players: BTreeMap::new(),
            bodies: HashMap::new(),
            riders: HashMap::new(),
            broken_doors: HashMap::new(),
            loose: HashMap::new(),
            dropped: HashMap::new(),
            version: 0,
            marks: Vec::new(),
            pass: 0,
            counters: Counters::default(),
            candidates: Vec::new(),
            ranking: Vec::new(),
            to_remove: Vec::new(),
            outbox: Vec::new(),
            body_due: Vec::new(),
            batch: Vec::with_capacity(BATCH_MAX),
            members: Vec::new(),
            batch_header: [0; BATCH_HEADER_SIZE],
            buffer: Vec::with_capacity(VEHICLE_SIZE),
        }
    }

    /// Au format figé, et compacte pour un personnage, pour le relais. Rend faux si l'état d'un personnage n'a pas
    /// changé depuis la pose d'avant (l'heure mise à part).
    fn write_bytes(&mut self, i: usize, pose: &Pose) -> bool {
        self.buffer.clear();
        pose.write(&mut self.buffer);
        self.bytes[i][..self.buffer.len()].copy_from_slice(&self.buffer);
        let Pose::Ped(p) = pose else {
            self.compact[i] = compact_vehicle_prefix(&self.bytes[i]).map_or(CompactPose::Full, CompactPose::Vehicle);
            return true;
        };
        self.buffer.clear();
        CompactPed::from_pose(p).write(&mut self.buffer);
        let Ok(new) = <[u8; COMPACT_PED_SIZE]>::try_from(&self.buffer[..]) else { return true };
        let speed = CompactSpeed::from_velocity(p.velocity);
        let changed = !matches!(&self.compact[i], CompactPose::Ped { ordinary, speed: old }
            if *old == speed && same_state(ordinary, &new));
        self.compact[i] = CompactPose::Ped { ordinary: new, speed };
        changed
    }

    pub fn settings(&self) -> &Settings {
        &self.r
    }

    /// Si elle vit.
    pub fn record(&self, id: NetId) -> Option<&Record> {
        alive(&self.records, id)
    }

    pub fn object(&self, id: NetId) -> Option<&Object> {
        self.objects.get(id)
    }

    /// Ce joueur a une copie de cet objet.
    pub fn sees_object(&self, player: u32, id: NetId) -> bool {
        self.objects.sees(player, id)
    }

    /// Dans l'ordre de leur entrée.
    pub fn visible(&self, player: u32) -> Vec<NetId> {
        self.players.get(&player).map(|v| v.visible.iter().map(|v| v.netid).collect()).unwrap_or_default()
    }

    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    pub fn entity_count(&self) -> usize {
        self.records.iter().flatten().count()
    }

    /// Les cases occupées de la grille des positions.
    pub fn occupied_cells(&self) -> usize {
        self.grid.cells()
    }

    /// Les lignes écrites au journal depuis le départ.
    pub fn log_lines(&self) -> u64 {
        self.alert_log.lines
    }

    // -----------------------------------------------------------------------------------------------------------
    // Les commandes du fil des scripts.

    /// Les messages d'entité produits vont dans `out` : (joueur, message).
    pub fn apply(&mut self, c: Command, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        // Valider avant de recopier la commande sur un éventuel joueur d'essai.
        match c {
            Command::HeldAt { player, epoch, time_ms, .. } if !self.r.held_objects
                || !self.accept_carry(player, epoch, time_ms, false, h) => return,
            Command::PhoneAt { player, epoch, time_ms, act } if macca_sync::acts::phone_mode(act).is_none()
                || !self.accept_carry(player, epoch, time_ms, true, h) => return,
            _ => {}
        }
        for &m in self.r.mirror {
            if self.r.mirror.iter().any(|(robot, _)| commander(&c) == Some(*robot)) {
                break;
            }
            if let Some(again) = mirrored(&c, m) {
                self.apply(again, h, out);
            }
            self.mirror_car(&c, m, h, out);
            if self.r.mirror_population {
                self.mirror_population(&c, m, h, out);
            }
        }
        match c {
            Command::Arrival { player, instance, ped, model } => {
                // Une seconde arrivée du même numéro repart de zéro.
                if let Some(old) = self.players.remove(&player) {
                    self.seats_changed |= old.seat.is_some();
                    self.destroy(old.ped);
                    self.leave_scene(player, old.instance, h, out);
                    self.release_vehicles(player, h);
                }
                self.create(ped, KIND_PED, model, player, instance, None, h);
                if let Some(m) = self.mirrors.get_mut(ped.index as usize).filter(|m| m.generation == ped.generation) {
                    m.player = true;
                }
                self.shown.insert(ped, vec![EntityMessage::Player { ped, player }]);
                let view = View {
                    instance,
                    changed_ms: None,
                    life_us: None,
                    carry: Default::default(),
                    last_pose_us: 0,
                    ped,
                    visible: Vec::new(),
                    visible_keys: Vec::new(),
                    zone_due: true,
                    refresh_peds: false,
                    next_zone: 0,
                    reads: 0,
                    advertised: false,
                    rules_told: false,
                    seat: None,
                    passenger_epoch: 0,
                    steady_passenger: false,
                    before_driving: None,
                    doors_told: false,
                    blasts: (0, 0),
                    panes: (0, 0),
                    loose: (0, 0),
                    lines: (0, 0),
                    controls: (0, 0),
                    body_credit: 0.0,
                    vehicle_hold: 0,
                    source: 0,
                    sources_due: true,
                    lane: false,
                };
                self.players.insert(player, view);
                self.areas_due = true;
            }
            Command::Departure { player } => {
                self.objects.left(player);
                let population = self.population_of(player);
                let mut driven = None;
                if let Some(view) = self.players.remove(&player) {
                    driven = view.seat.filter(|s| s.1 == -1).map(|s| s.0);
                    self.seats_changed |= view.seat.is_some();
                    self.destroy(view.ped);
                    self.leave_scene(player, view.instance, h, out);
                }
                self.settle_all_pushed(player, h, out);
                // Ceux qui le suivaient se replacent ; sa population passe au fournisseur le plus proche qui la voit.
                self.leave_areas(player, population, h, out);
                self.leave_scripts(player, driven, h, out);
                self.hit_rate.remove(&player);
                self.takes.remove(&player);
                self.release_vehicles(player, h);
                self.alert_log.forget(player);
            }
            Command::Create { netid, kind, model, owner, instance, pose } => {
                self.create(netid, kind, model, owner, instance, pose, h)
            }
            Command::Destroy { netid } => self.destroy(netid),
            Command::PlaceObject { netid, object } => self.change_object(netid, object, out),
            Command::RemoveObject { netid } => self.remove_object(netid, out),
            Command::Despawn { player, netid } => self.despawn(netid, player, h, out),
            Command::RetireVehicle { netid } => {
                // Un passager seul conserve le véhicule garé, sans l'ancien simulateur de la population.
                if let Some(f) = self.record(netid).filter(|f| f.kind == KIND_VEHICLE && f.owner != 0)
                    && self.players.get(&f.owner).and_then(|v| v.seat) != Some((netid, -1))
                {
                    self.set_owner(netid, 0, h);
                }
                self.retiring.insert(netid, false);
                self.seats_changed = true;
            }
            Command::Instance { player, instance } => self.set_instance(player, instance, h, out),
            Command::PedModel { player, model } => self.set_ped_model(player, model, out),
            Command::Drive { player, vehicle, model, seat, pose } => self.drive(player, vehicle, model, seat, pose, h, out),
            Command::Look { player, outfit, weapon } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
                self.show(ped, EntityMessage::Look { ped, outfit, weapon }, out);
            }
            Command::Pose { player, pose } => {
                let _ = self.accept(player, pose, h);
            }
            Command::Hit { player, from, target, damage, weapon, stamp } => self.hit(player, from, target, (damage, weapon), stamp, h, out),
            Command::Spawn { player, token, netid, kind, model, pose } => {
                let Some(instance) = self.players.get(&player).map(|v| v.instance) else { return };
                // Pas encore placé (sa première pose est de ce battement) : les zones tout de suite.
                if self.areas.source_of(player).is_none() {
                    self.areas_due = true;
                    self.tick_areas(h, out);
                }
                // Seul le fournisseur de sa zone fait vivre la population ; refusé, le numéro est rendu (le pont oublie sa demande).
                if !self.provides(player) {
                    self.retired.push(netid);
                    return;
                }
                self.create(netid, kind, model, player, instance, Some(pose), h);
                self.mark_population(netid);
                out.push((player, EntityMessage::Spawned { token, netid, epoch: 1 }));
            }
            Command::SpawnScripted { player, token, netid, kind, resource, model, pose, orphan } => self.spawn_scripted(player, token, netid, kind, resource, model, pose, orphan, h, out),
            Command::Orphan { netid, orphan } => self.set_orphan(netid, orphan, h, out),
            Command::Decline { player, netid } if self.pushes(player, netid) => self.settle_pushed(netid, h),
            Command::Decline { player, netid } => self.decline_script(player, netid, h, out),
            Command::Control { player, netid } => self.control_script(player, netid, h, out),
            Command::Push { player, vehicle } => self.push_vehicle(player, vehicle, h, out),
            Command::EndScript { netid } => self.end_script(netid, 0, h, out),
            Command::MoveObject { player, netid, position, rotation, alpha } => self.move_object(player, netid, (position, rotation, alpha), out),
            Command::AttachObject { player, netid, on, alpha } => self.attach_object(player, netid, on, alpha, out),
            Command::NpcSeat { ped, vehicle, seat } => {
                let Some(p) = live_mirror(&self.mirrors, ped).filter(|p| p.kind == KIND_PED && !p.player) else { return };
                let seated = seat != -3 && !vehicle.is_none();
                if seated && (!vehicle_in(&self.mirrors, vehicle, p.instance)
                    || self.occupant(vehicle, seat, 0).is_some()
                    || self.npc_seats.get(&(vehicle, seat)).is_some_and(|&other| other != ped))
                {
                    return;
                }
                self.show(ped, seat_message(ped, seated.then_some((vehicle, seat))), out);
            }
            Command::NpcLook { ped, outfit, weapon } => {
                if alive(&self.records, ped).is_some() {
                    self.show(ped, EntityMessage::Look { ped, outfit, weapon }, out);
                }
            }
            Command::ServerPed { netid, resource, model, instance, pose } => self.server_ped(netid, resource, model, instance, pose, h),
            Command::NpcClips { ped, time_ms, clips } => self.set_npc_clips(ped, time_ms, clips, h, out),
            Command::NpcShown { ped, state } => {
                let allowed = match state {
                    EntityMessage::Clothes { .. } | EntityMessage::Style { .. } | EntityMessage::Frozen { .. } => true,
                    EntityMessage::Appearance { .. } => self.r.appearance,
                    EntityMessage::Moisture { .. } => self.r.moisture,
                    EntityMessage::Opacity { .. } => self.r.opacity,
                    _ => false,
                };
                // La population n'a que sa tenue de naissance : seul un script habille quelqu'un.
                if allowed && self.scripts.contains_key(&ped) && alive(&self.records, ped).is_some_and(|f| f.kind == KIND_PED) {
                    self.show(ped, state, out);
                }
            }
            Command::Aim { player, point } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
                let m = EntityMessage::Aim { ped, point };
                self.tell_viewers(ped, m, out);
            }
            Command::Strike { player, target, key } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
                if !self.can_exchange(ped, target, out) {
                    return;
                }
                let m = EntityMessage::Strike { ped, target, key };
                self.tell_viewers(ped, m, out);
            }
            Command::Board { player, vehicle, seat, take } => {
                let Some(view) = self.players.get(&player).filter(|v| vehicle_in(&self.mirrors, vehicle, v.instance)) else { return };
                if self.late_vehicle_link(view, vehicle, CLAIM_REACH_M, h) {
                    return;
                }
                let ped = view.ped;
                // Un client d'avant ne dit pas son intention : sa montée vers la place d'un joueur était toujours une prise.
                let take = take || view.reads < READS_RIDE;
                let held = self.occupant(vehicle, seat, player).is_some();
                // La place d'un autre joueur, sans vouloir la prendre ou là où elle ne se prend pas : il n'en saura rien (partie
                // du 17/12 : le jeu d'un passager la visait de lui-même).
                if (held && !(take && self.r.carjack)) || !self.can_interact(ped, out) {
                    return;
                }
                if held {
                    self.takes.insert(player, (vehicle, seat, h.us));
                }
                let m = EntityMessage::Board { ped, vehicle, seat, take: false };
                self.tell_viewers(ped, m, out);
            }
            Command::VehicleLook { player, vehicle, look } => {
                if self.drives(player, vehicle) && self.vehicle_looks.insert(vehicle, look) != Some(look) {
                    self.tell_viewers(vehicle, EntityMessage::VehicleLook { vehicle, look }, out);
                }
            }
            Command::VehicleWear { player, vehicle, wear } => {
                // Les bosses aussi de celui qui la bouscule.
                if self.drives(player, vehicle) || self.pushes(player, vehicle) {
                    if self.vehicle_wears.insert(vehicle, wear) != Some(wear) {
                        self.tell_viewers(vehicle, EntityMessage::VehicleWear { vehicle, wear }, out);
                    }
                } else if let Some(owner) = self.door_owner(player, vehicle) {
                    // Les portières qu'il ouvre pour monter dans la voiture d'un autre (banc du 18/12 : fermées chez celui-ci) : à celui
                    // qui la simule de les ouvrir chez lui ; son état les redit ensuite à tous. Le reste de l'état n'est pas le sien.
                    let known = self.vehicle_wears.get(&vehicle).copied().unwrap_or_default();
                    if wear.doors != known.doors {
                        out.push((owner, EntityMessage::VehicleWear { vehicle, wear: VehicleWear { doors: wear.doors, ..known } }));
                    }
                }
            }
            Command::VehicleParts { player, vehicle, parts } => {
                if self.drives(player, vehicle) {
                    let had = if parts.is_none() { self.vehicle_parts.remove(&vehicle) } else { self.vehicle_parts.insert(vehicle, parts) };
                    if had.unwrap_or(PartChanges::NONE) != parts {
                        self.tell_viewers(vehicle, EntityMessage::VehicleParts { vehicle, parts }, out);
                    }
                }
            }
            Command::Clip { player, clip } => {
                self.set_clips(player, (h.us / 1000) as u32, macca_sync::ClipPair::single(clip), h, out);
            }
            Command::Clips { player, time_ms, clips } => {
                self.set_clips(player, time_ms, clips, h, out);
            }
            Command::Act { player, act } | Command::PhoneAt { player, act, .. } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
                let stamp = match c {
                    Command::PhoneAt { epoch, time_ms, .. } => Some(EntityMessage::PhoneAt { ped, epoch, time_ms, act }),
                    _ => None,
                };
                if let Some(mode) = macca_sync::acts::phone_mode(act) {
                    if mode.is_some() && self.record(ped).is_some_and(|f| dead(f.pose.as_ref())) {
                        return;
                    }
                    let at = stamp.and_then(|_| self.players[&player].carry.phone).unwrap_or(h.us / 1000);
                    self.actions.entry(ped).or_default().phone = mode.map(|_| (at, act));
                }
                let m = EntityMessage::Act { ped, act };
                self.tell_carry(ped, m, stamp, 0, out);
            }
            Command::Blast { player, kind, power, at } => {
                // Sans dégâts entre joueurs, une explosion refaite en ferait quand même : elle ne se redit pas.
                if !self.r.player_damage || !self.r.blasts {
                    return;
                }
                let Some(view) = self.players.get_mut(&player) else { return };
                let ped = view.ped;
                let many = too_many(&mut view.blasts, h.us, BLASTS_PER_SECOND);
                let Some(place) = live_mirror(&self.mirrors, ped).map(|p| p.position) else { return };
                if many || distance2(place, at) > HIT_RANGE_M * HIT_RANGE_M {
                    return;
                }
                self.tell_viewers(ped, EntityMessage::Blast { ped, kind, power: power.min(BLAST_POWER_MAX), at }, out);
            }
            Command::Glass { player, at, push, profile } => {
                let Some(view) = self.players.get_mut(&player).filter(|_| self.r.glass) else { return };
                let ped = view.ped;
                let many = too_many(&mut view.panes, h.us, PANES_PER_SECOND);
                let Some(place) = live_mirror(&self.mirrors, ped).map(|p| p.position) else { return };
                if many || distance2(place, at) > PANE_RANGE_M * PANE_RANGE_M {
                    return;
                }
                self.tell_viewers(ped, EntityMessage::Glass { ped, at, push, profile }, out);
            }
            Command::Flight { player, model, time_ms, at, turn } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
                if self.r.blasts {
                    self.tell_viewers(ped, EntityMessage::Flight { ped, model, time_ms, at, turn }, out);
                }
            }
            Command::Loose { player, key, object } => self.move_loose(player, key, object, h, out),
            Command::Dropped { player, key, build, time_ms, at } => self.drop_weapon(player, key, build, time_ms, at, h, out),
            Command::VehicleHit { player, vehicle, tyres, windows } => self.hit_vehicle(player, vehicle, tyres, windows, h, out),
            Command::Aboard { player, vehicle } => {
                let Some(view) = self.players.get(&player) else { return };
                if !vehicle.is_none() && (!vehicle_in(&self.mirrors, vehicle, view.instance)
                    || self.late_vehicle_link(view, vehicle, ABOARD_REACH_M, h))
                {
                    return;
                }
                let ped = view.ped;
                if !vehicle.is_none() {
                    self.watch_late_link(player, h);
                }
                self.show(ped, EntityMessage::Aboard { ped, vehicle }, out);
            }
            Command::Speech { player, voice, line, take } => {
                let Some(view) = self.players.get_mut(&player) else { return };
                let ped = view.ped;
                let second = h.us / 1_000_000;
                if view.lines.0 != second {
                    view.lines = (second, 0);
                }
                view.lines.1 += 1;
                if self.r.speech && view.lines.1 <= LINES_PER_SECOND && self.can_interact(ped, out) {
                    self.tell_viewers(ped, EntityMessage::Speech { ped, voice, line, take }, out);
                }
            }
            Command::Door { player, door, time_ms, ratio } => {
                let Some(view) = self.players.get(&player).filter(|v| v.current(h, time_ms)) else { return };
                let (ped, instance) = (view.ped, view.instance);
                if !self.r.doors {
                    return;
                }
                if ratio == DOOR_BROKEN {
                    // Le plafond reste global. Seule une porte de cette instance peut céder sa place.
                    let id = (instance, door);
                    if self.broken_doors.len() >= DOORS_MAX && !self.broken_doors.contains_key(&id)
                        && let Some(old) = self.broken_doors.iter().filter(|(k, _)| k.0 == instance)
                            .min_by_key(|(_, (_, at))| *at).map(|(&k, _)| k)
                    {
                        self.broken_doors.remove(&old);
                    }
                    if self.broken_doors.len() < DOORS_MAX || self.broken_doors.contains_key(&id) {
                        self.broken_doors.insert(id, (ped, h.us));
                    }
                }
                self.tell_viewers(ped, EntityMessage::Door { ped, door, time_ms, ratio }, out);
            }
            Command::Hands { player, hands } => {
                let Some(view) = self.players.get(&player).filter(|v| v.current_life(h, hands.time_ms)) else { return };
                let ped = view.ped;
                let Some(at) = self.center(view) else { return };
                let m = EntityMessage::Hands { ped, hands };
                // Une arme se voit d'aussi loin que le corps copié, sa marge comprise ; des doigts, non.
                let grips = hands.grips.iter().any(Option::is_some);
                let reach = if grips { self.r.body_m } else { self.r.body_m.min(HANDS_M) };
                if reach <= 0.0 { return; }
                let reach_for = |v: &View| if grips && v.body_near(ped) { reach * BODY_EXIT } else { reach };
                let near = |v: &View| v.instance == view.instance && self.center(v).is_some_and(|c| distance2(c, at) <= reach_for(v).powi(2)) && v.sees(ped);
                out.extend(self.players.iter().filter(|(_, v)| near(v)).map(|(&p, _)| (p, m)));
            }
            Command::Held { player, held } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped).filter(|_| self.r.held_objects) else { return };
                self.show_held(ped, held, None, out);
            }
            Command::HeldAt { player, held, epoch, time_ms } => {
                let ped = self.players[&player].ped;
                self.show_held(ped, held, Some((epoch, time_ms)), out);
            }
            Command::Weapon { player, bone, build } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped).filter(|_| self.r.weapon_parts) else { return };
                self.show(ped, EntityMessage::Weapon { ped, bone, build }, out);
            }
            Command::Clothes { player, pieces } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
                self.show(ped, EntityMessage::Clothes { ped, pieces }, out);
            }
            Command::Appearance { player, part, pieces } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped).filter(|_| self.r.appearance) else { return };
                self.show(ped, EntityMessage::Appearance { ped, part, pieces }, out);
            }
            Command::Style { player, motion, pace } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
                self.show(ped, EntityMessage::Style { ped, motion, pace }, out);
            }
            Command::Frozen { player, entity, on } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
                if entity.is_none() {
                    self.show(ped, EntityMessage::Frozen { entity: ped, on }, out);
                } else if self.drives(player, entity) {
                    let changed = if on { self.vehicles_frozen.insert(entity) } else { self.vehicles_frozen.remove(&entity) };
                    if changed {
                        self.tell_viewers(entity, EntityMessage::Frozen { entity, on }, out);
                    }
                }
            }
            Command::Moisture { player, wet, sweat } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped).filter(|_| self.r.moisture) else { return };
                self.show(ped, EntityMessage::Moisture { ped, wet, sweat }, out);
            }
            Command::Opacity { player, entity, alpha } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped).filter(|_| self.r.opacity) else { return };
                if entity.is_none() {
                    self.show(ped, EntityMessage::Opacity { entity: ped, alpha }, out);
                } else if self.drives(player, entity) {
                    let had = if alpha == u8::MAX { self.vehicle_opacities.remove(&entity) } else { self.vehicle_opacities.insert(entity, alpha) };
                    if had.unwrap_or(u8::MAX) != alpha {
                        self.tell_viewers(entity, EntityMessage::Opacity { entity, alpha }, out);
                    }
                }
            }
            Command::Watch { netid, on } => {
                if !on {
                    self.watched.remove(&netid);
                    self.reviews.remove(&netid);
                } else if self.watched.insert(netid) {
                    self.tell_all_witnesses(netid, false);
                }
            }
            Command::Resume { player } => {
                // La voie fiable a gardé sa liste. Recaler les gestes encore actifs sans recréer les voisins.
                if let Some(view) = self.players.get_mut(&player) {
                    view.advertised = false;
                    view.rules_told = false;
                    view.sources_due = true;
                    for v in &mut view.visible {
                        (v.sent_version, v.send_tick) = (0, 0);
                    }
                    view.zone_due = true;
                    if let Some(f) = alive(&self.records, view.ped) {
                        out.push((player, EntityMessage::Welcome { netid: f.netid, epoch: f.epoch }));
                    }
                    for v in &view.visible {
                        if let Some(active) = self.actions.get(&v.netid)
                            && live_mirror(&self.mirrors, v.netid).is_some_and(|m| m.instance == view.instance && m.owner != player)
                        {
                            active.replay(player, view.reads, v.netid, h.us / 1000, out);
                        }
                    }
                }
            }
        }
    }

    /// La place d'un joueur : un véhicule à créer à son nom, celui qu'il conduit dont il reprend la simulation (il reçoit
    /// `Driving`), celui qu'il quitte qui repasse au serveur (garé à sa dernière pose) ; les autres reçoivent sa place.
    #[allow(clippy::too_many_arguments)]
    fn drive(&mut self, player: u32, vehicle: NetId, model: u64, seat: i8, pose: Option<Pose>, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(view) = self.players.get(&player) else { return };
        let (ped, instance, before) = (view.ped, view.instance, view.seat);
        // Une confirmation peut tomber entre les deux transferts. Le bilan du battement tranchera.
        let missing = pose.is_none() && seat != -3 && !vehicle.is_none() && !vehicle_in(&self.mirrors, vehicle, instance);
        // Un doublon n'ouvre pas neuf nouvelles secondes et ne court-circuite pas la vérification finale.
        if (missing && before == Some((vehicle, seat)))
            || self.claims.iter().any(|c| c.player == player && c.vehicle == vehicle && c.seat == seat)
        {
            return;
        }
        if pose.is_none() && seat != -3 && !vehicle.is_none() && before != Some((vehicle, seat))
            && self.late_vehicle_link(view, vehicle, CLAIM_REACH_M, h)
        {
            return;
        }
        self.claims.retain(|c| c.player != player);
        // L'ordre peut croiser le retrait du véhicule avant que le fil des scripts le sache.
        if missing {
            out.push((player, EntityMessage::Seat { ped, vehicle, seat: -3 }));
            return;
        }
        // La place d'un autre : celui qui y est décide. Sorti chez lui, il le dira et elle sera donnée ([`World::settle_claims`]).
        if seat != -3 && pose.is_none() && self.occupant(vehicle, seat, player).is_some() {
            if dead(self.record(ped).and_then(|p| p.pose.as_ref())) {
                return;
            }
            let place = |id: NetId| live_mirror(&self.mirrors, id).filter(|m| m.with_pose).map(|m| m.position);
            let near = place(ped).zip(place(vehicle)).is_some_and(|(a, b)| distance2(a, b) <= CLAIM_REACH_M * CLAIM_REACH_M);
            // Seulement s'il a dit vouloir la prendre (un client d'avant le voulait toujours).
            let reads = self.players.get(&player).map_or(0, |v| v.reads);
            let asked = reads < READS_RIDE
                || self.takes.get(&player).is_some_and(|&(v, s, at)| (v, s) == (vehicle, seat) && h.us < at + TAKE_US);
            if self.r.carjack && near && asked {
                self.claims.push(Claim { player, vehicle, seat, since_us: h.us, at: place(vehicle).unwrap_or_default() });
            } else {
                // Ignorée : il garde la place que le serveur lui tient dans ce véhicule (un changement de place refusé, le jeu
                // d'un passager qui le mettait au volant), sinon il en descend.
                let back = match before {
                    Some((v, s)) if v == vehicle => EntityMessage::Seat { ped, vehicle, seat: s },
                    _ => EntityMessage::Seat { ped, vehicle, seat: -3 },
                };
                if reads >= READS_RIDE {
                    tracing::info!("{}", macca_locales::say("sync_seat_taken", &[&player, &seat, &format_args!("{vehicle:?}")]));
                }
                out.push((player, back));
            }
            return;
        }
        if pose.is_some() {
            self.create(vehicle, KIND_VEHICLE, model, player, instance, pose, h);
        }
        let on_foot = seat == -3 || vehicle.is_none();
        if let Some((old, -1)) = before
            && (on_foot || old != vehicle || seat != -1)
        {
            // Elle roule encore ? Il la simule jusqu'à son arrêt.
            if !self.pushes(player, old) {
                self.set_owner(old, 0, h);
            }
        }
        if !on_foot && seat == -1 && let Some(epoch) = self.set_owner(vehicle, player, h) {
            self.unshare(vehicle);
            // Il la poussait, et prend son volant : le voilà son conducteur.
            if let Some(p) = self.pushed.get_mut(&vehicle).filter(|p| p.player == player) {
                p.driver = Some(player);
            }
            self.driving_due.insert(player, vehicle);
            out.push((player, EntityMessage::Driving { vehicle, epoch }));
        }
        let now = (!on_foot).then_some((vehicle, seat));
        if now != before {
            if let Some(&other) = now.as_ref().and_then(|place| self.npc_seats.get(place)) {
                // Un passant de la circulation a pu être annoncé dans le même lot.
                out.retain(|(_, m)| !matches!(m, EntityMessage::Seat { ped, .. } if *ped == other));
                self.show(other, seat_message(other, None), out);
                // Ceux qui le voient l'ont su ; son propriétaire, jamais (partie du 17/12) : il le fait descendre chez lui.
                if let Some(owner) = live_mirror(&self.mirrors, other).map(|m| m.owner).filter(|&o| o != 0 && o != player)
                    && self.players.get(&owner).is_some_and(|v| v.reads >= READS_RIDE)
                {
                    out.push((owner, EntityMessage::Evict { ped: other, vehicle, seat, by: ped }));
                }
            }
            if let Some(view) = self.players.get_mut(&player) {
                view.seat = now;
                view.passenger_epoch = 0;
                view.before_driving = match now {
                    Some((id, -1)) => alive(&self.records, id).and_then(|f| Some((f.epoch, f.sequence?))),
                    _ => None,
                };
            }
            self.seats_changed = true;
            if !on_foot && pose.is_none() {
                self.watch_late_link(player, h);
            }
            self.show(ped, seat_message(ped, now), out);
        }
    }

    /// Ce joueur conduit ce véhicule, ou l'a conduit en dernier et personne ne l'a repris (sa portière se referme après lui). Celui qui le bouscule n'y gagne rien : il pouvait le repeindre, le cacher ou le
    /// supprimer pour tous (01/01/2027).
    fn drives(&self, player: u32, vehicle: NetId) -> bool {
        let Some(view) = self.players.get(&player) else { return false };
        let Some(f) = alive(&self.records, vehicle).filter(|f| f.kind == KIND_VEHICLE && f.instance == view.instance) else { return false };
        let driver = match self.pushed.get(&vehicle).filter(|p| p.player == f.owner) {
            Some(p) => p.driver,
            None if f.owner == 0 => self.last_drivers.get(&vehicle).copied(),
            None => Some(f.owner),
        };
        driver == Some(player)
    }

    /// Les pneus et les vitres qu'un joueur a cassés en tirant : celui qui simule la voiture les casse chez lui et redit son état ; garée,
    /// sans personne pour la simuler, le serveur le redit lui-même. La même instance, à portée, dans le débit des coups.
    fn hit_vehicle(&mut self, player: u32, vehicle: NetId, tyres: u8, windows: u8, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(shooter) = self.players.get(&player).map(|v| v.ped) else { return };
        let Some(car) = alive(&self.records, vehicle).filter(|f| f.kind == KIND_VEHICLE && f.owner != player) else { return };
        let (owner, instance, at) = (car.owner, car.instance, car.pose.map(|p| p.position()));
        let from = alive(&self.records, shooter).filter(|f| f.instance == instance).and_then(|f| f.pose).map(|p| p.position());
        if !from.zip(at).is_some_and(|(a, b)| distance2(a, b) <= HIT_RANGE_M * HIT_RANGE_M) {
            return;
        }
        // Sans dégâts entre joueurs, la voiture où l'un d'eux est assis n'en prend pas non plus.
        if !self.r.player_damage && self.players.iter().any(|(&p, v)| p != player && v.seat.is_some_and(|(id, _)| id == vehicle)) {
            return;
        }
        let second = h.us / 1_000_000;
        let rate = self.hit_rate.entry(player).or_insert((second, 0));
        if rate.0 != second {
            *rate = (second, 0);
        }
        if rate.1 >= HITS_PER_SECOND {
            return;
        }
        rate.1 += 1;
        if self.players.contains_key(&owner) {
            return out.push((owner, EntityMessage::VehicleHit { vehicle, tyres, windows }));
        }
        let had = self.vehicle_wears.get(&vehicle).copied().unwrap_or_default();
        let wear = VehicleWear { tyres: had.tyres | tyres, windows: had.windows | windows, ..had };
        if wear != had {
            self.vehicle_wears.insert(vehicle, wear);
            self.tell_viewers(vehicle, EntityMessage::VehicleWear { vehicle, wear }, out);
        }
    }

    /// Ce qui dure d'un personnage : gardé ; dit à ceux qui le voient s'il change, et à chacun avec son `Create` ([`World::bring_in`]).
    fn show(&mut self, ped: NetId, m: EntityMessage, out: &mut Vec<(u32, EntityMessage)>) {
        if self.remember(ped, m) {
            self.tell_viewers(ped, m, out);
        }
    }

    /// À l'entrée en portée, annoncer l'état actuel sans rejouer son changement passé.
    fn remember(&mut self, ped: NetId, m: EntityMessage) -> bool {
        let kept = self.shown.entry(ped).or_default();
        let old = match kept.iter().position(|had| same_subject(had, &m)) {
            Some(i) if kept[i] == m => return false,
            Some(i) if is_plain(&m) => Some(kept.swap_remove(i)),
            Some(i) => Some(std::mem::replace(&mut kept[i], m)),
            None if is_plain(&m) || kept.len() == SHOWN_MAX => return false,
            None => {
                kept.push(m);
                None
            }
        };
        if let EntityMessage::Seat { vehicle, seat, .. } = m
            && live_mirror(&self.mirrors, ped).is_some_and(|p| !p.player)
        {
            if let Some(EntityMessage::Seat { vehicle, seat, .. }) = old {
                self.npc_seats.remove(&(vehicle, seat));
            }
            if !vehicle.is_none() {
                self.npc_seats.insert((vehicle, seat), ped);
            }
        }
        true
    }

    /// La prise du téléphone doit aussi être adaptée à l'entrée en portée.
    fn carry_for(m: EntityMessage, reads: u8) -> EntityMessage {
        if reads >= macca_sync::READS_SCENE { return m; }
        match m {
            EntityMessage::Held { ped, held } => EntityMessage::Held { ped, held: held.for_reader(reads) },
            EntityMessage::HeldAt { ped, held, epoch, time_ms } =>
                EntityMessage::HeldAt { ped, held: held.for_reader(reads), epoch, time_ms },
            _ => m,
        }
    }

    /// Celui qui simule `vehicle`, quand `player` est à sa portière : un autre joueur, la même instance, à moins de DOOR_REACH_M.
    fn door_owner(&self, player: u32, vehicle: NetId) -> Option<u32> {
        let view = self.players.get(&player)?;
        let car = live_mirror(&self.mirrors, vehicle).filter(|m| m.kind == KIND_VEHICLE && m.instance == view.instance && m.with_pose)?;
        let me = live_mirror(&self.mirrors, view.ped).filter(|m| m.with_pose)?;
        let near = distance2(me.position, car.position) <= DOOR_REACH_M * DOOR_REACH_M;
        (near && car.owner != player && self.players.contains_key(&car.owner)).then_some(car.owner)
    }

    /// À ceux qui voient cette entité.
    fn tell_viewers(&self, netid: NetId, m: EntityMessage, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(entity) = live_mirror(&self.mirrors, netid) else { return };
        out.extend(self.players.iter().filter(|(p, v)| **p != entity.owner && v.instance == entity.instance
            && v.sees(netid) && read_by(&m, v.reads)).map(|(&p, v)| (p, Self::carry_for(m, v.reads))));
    }

    /// Un coup au personnage d'un autre joueur, ou à un passant de sa population, transmis à celui-ci après contrôle :
    /// la même instance, à portée, dans les plafonds (`sync_playerDamage 0` : aucun coup entre joueurs).
    #[allow(clippy::too_many_arguments)]
    fn hit(&mut self, player: u32, from: NetId, target: NetId, (damage, weapon): (u16, u32), stamp: Option<macca_sync::HitStamp>,
           h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(source) = self.players.get(&player) else { return };
        // Un personnage de script qu'il simule frappe à son propre nom ; tout le reste vient du joueur.
        let shooter = if self.owns_script(player, from) { from } else { source.ped };
        let (Some(a), Some(b)) = (alive(&self.records, shooter), alive(&self.records, target)) else { return };
        let owner = b.owner;
        let Some(receiver) = self.players.get(&owner) else { return };
        if owner == player || b.kind != KIND_PED || a.instance != b.instance {
            return;
        }
        let victim = receiver.ped == target;
        if victim && !self.r.player_damage {
            return;
        }
        let (Some(pa), Some(pb)) = (a.pose.map(|p| p.position()), b.pose.map(|p| p.position())) else { return };
        if distance2(pa, pb) > HIT_RANGE_M * HIT_RANGE_M {
            return;
        }
        let damage = damage.min(HIT_DAMAGE_MAX);
        let mut message = EntityMessage::Hit { ped: target, from: shooter, damage, weapon };
        if let Some(stamp) = stamp {
            let now_ms = (h.us / 1000) as u32;
            let age = i64::from(now_ms.wrapping_sub(stamp.time_ms) as i32) * 1000;
            if !victim || a.epoch != stamp.epoch || !stamp.targets(b.epoch, None)
                || a.sequence.is_none() || b.sequence.is_none()
                || age > self.r.age_max_us as i64 || age < -(self.r.future_max_us as i64)
                || !source.after_return(h, stamp.time_ms) || !receiver.after_return(h, stamp.target_ms)
                // L'arrondi du décalage compact peut franchir la milliseconde suivante.
                || stamp.target_ms.wrapping_sub((receiver.last_pose_us / 1000) as u32) as i32 > 1
            {
                return;
            }
            if receiver.reads >= macca_sync::READS_SCENE {
                message = EntityMessage::HitAt { ped: target, from: shooter, damage, weapon, stamp };
            }
        } else if victim && source.reads >= macca_sync::READS_SCENE
            && (source.life_us.is_some() || receiver.life_us.is_some() || source.changed_ms.is_some() || receiver.changed_ms.is_some())
        {
            // Après une transition, un ancien message rejoué n'identifie plus la vie observée.
            return;
        }
        if !self.can_exchange(shooter, target, out) {
            return;
        }
        let second = h.us / 1_000_000;
        let rate = self.hit_rate.entry(player).or_insert((second, 0));
        if rate.0 != second {
            *rate = (second, 0);
        }
        if rate.1 >= HITS_PER_SECOND {
            return;
        }
        rate.1 += 1;
        out.push((owner, message));
    }

    /// Le joueur, autre que `except`, assis à cette place.
    fn occupant(&self, vehicle: NetId, seat: i8, except: u32) -> Option<u32> {
        self.players.iter().find(|&(&p, v)| p != except && v.seat == Some((vehicle, seat))).map(|(&p, _)| p)
    }

    /// La session se termine. Les voitures passent au serveur en attendant l'attribution des places.
    fn release_vehicles(&mut self, player: u32, h: TickTime) {
        self.claims.retain(|c| c.player != player);
        let owned: Vec<NetId> = self.by_owner.get(&player).into_iter().flatten()
            .filter_map(|&i| self.records[i as usize].as_ref())
            .filter(|f| f.owner == player && f.kind == KIND_VEHICLE).map(|f| f.netid).collect();
        for v in owned {
            self.set_owner(v, 0, h);
        }
        self.last_drivers.retain(|_, p| *p != player);
        self.check_vehicle_links = true;
    }

    /// Seul le joueur concerné a besoin de l'ancienne clé pour descendre avant le retrait de sa copie.
    fn release_separated_riders(&mut self, out: &mut Vec<(u32, EntityMessage)>) {
        for (&player, view) in &mut self.players {
            if let Some((vehicle, _)) = view.seat
                && !vehicle_in(&self.mirrors, vehicle, view.instance)
            {
                view.seat = None;
                view.passenger_epoch = 0;
                view.before_driving = None;
                self.seats_changed = true;
                out.push((player, EntityMessage::Seat { ped: view.ped, vehicle, seat: -3 }));
            }
        }
    }

    /// Le retrait vient de se décider. Nettoyer les états rejoués au Create, y compris les passants.
    fn clean_vehicle_links(&mut self, out: &mut Vec<(u32, EntityMessage)>) {
        let mut clear = Vec::new();
        for (&ped, shown) in &self.shown {
            let Some(p) = live_mirror(&self.mirrors, ped) else { continue };
            for m in shown {
                let reset = match *m {
                    EntityMessage::Seat { vehicle, .. } if !vehicle_in(&self.mirrors, vehicle, p.instance) => seat_message(ped, None),
                    EntityMessage::Aboard { vehicle, .. } if !vehicle_in(&self.mirrors, vehicle, p.instance) =>
                        EntityMessage::Aboard { ped, vehicle: NetId::NONE },
                    _ => continue,
                };
                clear.push((ped, reset));
            }
        }
        for (ped, m) in clear {
            self.show(ped, m, out);
        }
        // Une annonce peut être en attente depuis le début du battement, avant le changement du témoin.
        out.retain(|(player, m)| match *m {
            EntityMessage::Seat { ped, vehicle, .. } | EntityMessage::Aboard { ped, vehicle } | EntityMessage::Board { ped, vehicle, .. } => {
                let Some(v) = self.players.get(player) else { return false };
                if v.ped == ped && matches!(m, EntityMessage::Seat { seat: -3, .. }) {
                    return true;
                }
                // Les personnages qui suivent seront recréés avec leur seule place de fin de battement.
                if v.refresh_peds && matches!(m, EntityMessage::Seat { .. } | EntityMessage::Aboard { .. }) {
                    return false;
                }
                live_mirror(&self.mirrors, ped).is_some_and(|p| p.instance == v.instance)
                    && (vehicle.is_none() || vehicle_in(&self.mirrors, vehicle, v.instance))
            }
            EntityMessage::VehicleLook { vehicle, .. } | EntityMessage::VehicleWear { vehicle, .. } | EntityMessage::VehicleParts { vehicle, .. } =>
                self.players.get(player).is_some_and(|v| vehicle_in(&self.mirrors, vehicle, v.instance)),
            EntityMessage::Ownership { netid, epoch, .. } => self.objects.get(netid).is_some_and(|o| o.owner == *player)
                || self.record(netid).is_some_and(|f| f.owner == *player && f.epoch == epoch),
            _ => true,
        });
    }

    /// Le conducteur peut descendre, changer de véhicule ou de mandat avant la publication.
    fn confirm_drivers(&mut self, out: &mut Vec<(u32, EntityMessage)>) {
        if self.driving_due.is_empty() {
            return;
        }
        out.retain_mut(|(player, m)| {
            let EntityMessage::Driving { vehicle, epoch } = m else { return true };
            if self.driving_due.get(player) != Some(vehicle)
                || self.players.get(player).and_then(|v| v.seat) != Some((*vehicle, -1))
            {
                return false;
            }
            let Some(car) = alive(&self.records, *vehicle).filter(|f| f.owner == *player) else { return false };
            *epoch = car.epoch;
            self.driving_due.remove(player);
            true
        });
        self.driving_due.clear();
    }

    /// Les liens fiables n'ont pas d'horodatage. Durant la fenêtre des poses en retard, ne pas
    /// rattacher un joueur revenu manifestement ailleurs. Une vraie approche reste possible.
    fn late_vehicle_link(&self, view: &View, vehicle: NetId, reach: f32, h: TickTime) -> bool {
        view.life_us.is_some_and(|start| h.us.saturating_sub(start) <= self.r.age_max_us)
            && self.record(view.ped).is_some_and(|f| f.sequence.is_some() && !dead(f.pose.as_ref()))
            && self.rider_distance(view.ped, vehicle, reach) == RiderDistance::Far
    }

    /// Comparer deux captures prises à des instants différents. Un passager en retard de 500 ms
    /// peut encore être à bord d'une voiture qui a parcouru 60 m entre les deux poses.
    fn rider_distance(&self, ped: NetId, vehicle: NetId, reach: f32) -> RiderDistance {
        let (Some(actor), Some(car)) = (self.record(ped), self.record(vehicle)) else { return RiderDistance::Uncertain };
        if actor.instance != car.instance {
            return RiderDistance::Uncertain; // Une séparation de mission suit le chemin de sortie forcée.
        }
        let (Some(p), Some(Pose::Vehicle(v))) = (actor.pose.as_ref(), car.pose.as_ref()) else { return RiderDistance::Uncertain };
        let distance = distance2(p.position(), v.position);
        if distance <= reach * reach {
            return RiderDistance::Near;
        }
        let skew = actor.time_us.abs_diff(car.time_us).min(self.r.age_max_us);
        // Le stationnement remet la vitesse à zéro. Le passager peut encore dater d'avant l'arrêt.
        let parked_before = car.owner == 0 && car.time_us <= actor.time_us;
        let speed = if parked_before { 0.0 } else { self.r.max_vehicle_speed.max(norm_cm(v.velocity) / 100.0) };
        let limit = reach + speed * (skew as f32 / 1e6);
        if distance > limit * limit { RiderDistance::Far } else { RiderDistance::Uncertain }
    }

    /// Ce que le serveur permet, dit une fois à chaque joueur qui sait le lire (et redit à la reprise).
    fn tell_rules(&mut self, out: &mut Vec<(u32, EntityMessage)>) {
        let flags = if self.r.carjack { macca_sync::rules::CARJACK } else { 0 } | if self.r.push_vehicles { macca_sync::rules::PUSHES } else { 0 };
        for (&player, view) in self.players.iter_mut().filter(|(_, v)| !v.rules_told && v.reads >= READS_RIDE) {
            view.rules_told = true;
            out.push((player, EntityMessage::Rules { flags }));
        }
    }

    /// Les places demandées à leur occupant : les limites s'appliquent aussi au battement où il descend.
    fn settle_claims(&mut self, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        for c in std::mem::take(&mut self.claims) {
            let Some(view) = self.players.get(&c.player) else { continue };
            let ped = view.ped;
            let left = live_mirror(&self.mirrors, c.vehicle).is_none_or(|m| distance2(m.position, c.at) > CLAIM_AWAY_M * CLAIM_AWAY_M);
            if !vehicle_in(&self.mirrors, c.vehicle, view.instance) || left || h.us >= c.since_us + CLAIM_US
                || self.rider_distance(ped, c.vehicle, CLAIM_REACH_M) == RiderDistance::Far
            {
                out.push((c.player, EntityMessage::Seat { ped, vehicle: c.vehicle, seat: -3 }));
                continue;
            }
            if self.occupant(c.vehicle, c.seat, c.player).is_none() {
                self.drive(c.player, c.vehicle, 0, c.seat, None, h, out);
            } else {
                self.claims.push(c);
            }
        }
    }

    /// Après les changements de place du battement, conducteur et passagers compris.
    fn retire_empty(&mut self, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        if !std::mem::take(&mut self.seats_changed) || self.retiring.is_empty() {
            return;
        }
        for view in self.players.values() {
            if let Some((vehicle, _)) = view.seat
                && let Some(occupied) = self.retiring.get_mut(&vehicle)
            {
                *occupied = true;
            }
        }
        let first = self.retired.len();
        self.retiring.retain(|&id, occupied| {
            if std::mem::take(occupied) {
                return true;
            }
            self.retired.push(id);
            false
        });
        for i in first..self.retired.len() {
            let netid = self.retired[i];
            // Son conducteur vient d'en sortir : elle n'est pas encore revenue dans sa vue, il l'apprend à part.
            if let Some(&driver) = self.last_drivers.get(&netid) && let Some(v) = self.players.get(&driver).filter(|v| !v.sees(netid)) {
                // Celle d'un script : le `Remove` qui suit une prise du volant ne veut pas dire « supprimée », il faut le dire autrement.
                if v.reads >= READS_SCRIPTS && self.scripts.contains_key(&netid) {
                    out.push((driver, EntityMessage::Despawn { netid }));
                }
                out.push((driver, EntityMessage::Remove { netid }));
            }
            self.apply(Command::Destroy { netid }, h, out);
        }
    }

    /// Création, changement de conducteur ou destruction. Le serveur (0) ne change pas d'instance.
    fn index_owner(&mut self, index: u32, previous: u32, next: u32) {
        if previous != 0 && let Some(ids) = self.by_owner.get_mut(&previous) {
            if let Ok(i) = ids.binary_search(&index) {
                ids.remove(i);
            }
            if ids.is_empty() {
                self.by_owner.remove(&previous);
            }
        }
        if next != 0 {
            let ids = self.by_owner.entry(next).or_default();
            if let Err(i) = ids.binary_search(&index) {
                ids.insert(i, index);
            }
        }
    }

    /// Un nouveau propriétaire sous un nouveau mandat, ses poses d'avant ne valent plus.
    fn set_owner(&mut self, netid: NetId, owner: u32, h: TickTime) -> Option<u32> {
        let i = netid.index as usize;
        let f = self.records.get_mut(i)?.as_mut().filter(|f| f.netid == netid)?;
        if f.owner == owner {
            return Some(f.epoch);
        }
        if owner == 0 {
            self.last_drivers.insert(netid, f.owner);
        }
        let previous = std::mem::replace(&mut f.owner, owner);
        self.mirrors[i].owner = owner;
        self.index_owner(netid.index, previous, owner);
        self.renew_epoch(i, h)
    }

    /// La dernière pose sert de départ au nouveau mandat, pour le Create et le relais.
    /// Sinon la liaison la refuse et une voiture garée n'en envoie plus jamais d'autre.
    fn renew_epoch(&mut self, i: usize, h: TickTime) -> Option<u32> {
        let f = self.records[i].as_mut()?;
        f.epoch = f.epoch.wrapping_add(1).max(1);
        f.sequence = None;
        self.counters.ownership_changes += 1;
        let epoch = f.epoch;
        if let Some(mut pose) = f.pose {
            let header = header_mut(&mut pose);
            (header.epoch, header.sequence) = (epoch, 0);
            if f.owner == 0 && let Pose::Ped(p) = &mut pose {
                // Plus personne ne le simule : à l'arrêt là où il est.
                p.velocity = [0; 3];
                if p.gait != macca_sync::Gait::Dead {
                    p.gait = macca_sync::Gait::Still;
                }
            }
            if f.owner == 0 && let Pose::Vehicle(v) = &mut pose {
                // Garée ici : le dernier élan du conducteur ne doit plus la faire avancer.
                (v.header.tick, v.header.offset_us) = (h.tick as u32, 0);
                (v.velocity, v.angular_velocity) = ([0; 3], [0; 3]);
                v.flags &= !macca_sync::vehicle_flags::CONTROLS;
                (v.steering, v.throttle, v.brake) = (0, 0, 0);
                f.time_us = h.start_us;
                self.parked.insert(f.netid);
            }
            self.version += 1;
            (f.pose, f.version, f.refresh_us) = (Some(pose), self.version, h.us.saturating_add(STILL_REFRESH_US));
            self.mirrors[i].version = self.version;
            self.write_bytes(i, &pose);
        }
        Some(epoch)
    }

    /// Un changement durable du décor concerne toute l'instance, même hors de la zone de l'auteur.
    fn tell_instance(&self, instance: u32, except: Option<u32>, m: EntityMessage, out: &mut Vec<(u32, EntityMessage)>) {
        out.extend(self.players.iter().filter(|(p, v)| v.instance == instance && Some(**p) != except).map(|(&p, _)| (p, m)));
    }

    /// Une arme tombe dans cette instance.
    #[allow(clippy::too_many_arguments)]
    fn drop_weapon(&mut self, player: u32, key: u64, build: WeaponBuild, time_ms: u32, at: [f32; 3], h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(view) = self.players.get_mut(&player).filter(|v| self.r.dropped_weapons && v.current(h, time_ms)) else { return };
        let ped = view.ped;
        let id = (view.instance, key);
        if too_many(&mut view.loose, h.us, LOOSE_PER_SECOND) || self.loose.contains_key(&id) || self.loose.len() >= LOOSE_MAX {
            return;
        }
        if live_mirror(&self.mirrors, ped).is_none_or(|p| distance2(p.position, at) > DROPPED_M * DROPPED_M) {
            return;
        }
        let object = Loose { model: u64::from(build.weapon), from: at, state: loose::MOVING, time_ms, at, turn: [0; 3] };
        self.loose.insert(id, (object, player, ped, h.us));
        self.dropped.insert(id, build);
        self.tell_instance(id.0, Some(player), EntityMessage::Dropped { ped, key, build, time_ms, at }, out);
    }

    /// Un joueur ramasse une arme tombée : le premier l'a ; le second l'apprend.
    fn take_weapon(&mut self, player: u32, id: SceneryKey, object: Loose, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let key = id.1;
        let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
        let here = live_mirror(&self.mirrors, ped).map(|p| p.position);
        let near = |at: [f32; 3]| here.is_some_and(|p| distance2(p, at) <= DROPPED_HAND_M * DROPPED_HAND_M);
        if self.dropped.contains_key(&id) && self.loose.get(&id).is_some_and(|l| near(l.0.at)) {
            self.end_loose(id, loose::GONE, h, out);
            out.retain(|(p, m)| *p != player || !matches!(m, EntityMessage::Loose { key: k, state: loose::GONE, .. } if *k == key));
            self.loose.remove(&id);
            self.dropped.remove(&id);
        } else {
            out.push((player, Loose { state: loose::LOST, ..object }.message(ped, key)));
        }
    }

    /// Un objet du décor qu'un joueur prend, lâche ou pose : sa place d'origine et son modèle ne changent plus ensuite.
    fn move_loose(&mut self, player: u32, key: u64, mut object: Loose, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(view) = self.players.get_mut(&player).filter(|v| v.current(h, object.time_ms)) else { return };
        let id = (view.instance, key);
        if object.state == loose::TAKEN {
            return self.take_weapon(player, id, object, h, out);
        }
        let weapon = self.dropped.contains_key(&id);
        if !self.r.loose_objects && !weapon {
            return;
        }
        let ped = view.ped;
        if too_many(&mut view.loose, h.us, LOOSE_PER_SECOND) {
            return;
        }
        let Some(place) = live_mirror(&self.mirrors, ped).map(|p| p.position) else { return };
        let within = |p: [f32; 3], m: f32| distance2(place, p) <= m * m;
        if object.state > loose::GONE || !within(object.at, if object.state == loose::HELD { LOOSE_HAND_M } else if weapon { DROPPED_M } else { LOOSE_THROWN_M }) {
            return;
        }
        match self.loose.get(&id) {
            Some((had, by, ..)) => {
                (object.model, object.from) = (had.model, had.from);
                // Lâché par celui qui le tient, pris par qui l'a sous la main.
                if object.state != loose::HELD && *by != player {
                    return;
                }
            }
            None if object.state != loose::HELD || !within(object.from, LOOSE_HAND_M) => return,
            None if self.loose.len() >= LOOSE_MAX => {
                let Some(oldest) = self.loose.iter().filter(|(k, l)| k.0 == id.0 && l.0.state != loose::HELD)
                    .min_by_key(|(_, l)| l.3).map(|(&k, _)| k) else { return };
                self.end_loose(oldest, loose::BACK, h, out);
            }
            None => {}
        }
        self.loose.insert(id, (object, player, ped, h.us));
        if object.state == loose::MOVING {
            return self.tell_viewers(ped, object.message(ped, key), out);
        }
        self.tell_instance(id.0, Some(player), object.message(ped, key), out);
    }

    /// Un objet déplacé disparaît ([`loose::GONE`]), ou revient à sa place ([`loose::BACK`]) et s'oublie.
    fn end_loose(&mut self, id: SceneryKey, state: u8, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some((object, _, ped, at)) = self.loose.get_mut(&id) else { return };
        (object.state, *at) = (state, h.us);
        let m = object.message(*ped, id.1);
        self.tell_instance(id.0, None, m, out);
        if state == loose::BACK {
            self.loose.remove(&id);
            self.dropped.remove(&id);
        }
    }

    /// Le joueur a déjà quitté cette instance. Les objets posés restent, ceux qu'il animait disparaissent.
    fn leave_scene(&mut self, player: u32, instance: u32, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        // Un seul parcours du lot de sortie pour les gestes et le décor. Garder les rappels de nettoyage.
        let switched = self.players.contains_key(&player);
        out.retain(|(to, m)| match *m {
            EntityMessage::Act { ped, .. } | EntityMessage::Clip { ped, .. } | EntityMessage::Clips { ped, .. }
            | EntityMessage::Held { ped, .. } | EntityMessage::HeldAt { ped, .. } | EntityMessage::PhoneAt { ped, .. }
            | EntityMessage::Hands { ped, .. } | EntityMessage::Board { ped, .. }
            | EntityMessage::Speech { ped, .. } =>
                *to != player && live_mirror(&self.mirrors, ped).is_some_and(|p| p.owner != player),
            EntityMessage::Door { .. } | EntityMessage::Dropped { .. } => *to != player,
            EntityMessage::Loose { state, .. } => *to != player || (switched && state == loose::BACK),
            _ => actions::participants(m).is_none_or(|pair| *to != player
                && pair.into_iter().all(|id| id.is_none() || live_mirror(&self.mirrors, id).is_some_and(|p| p.owner != player))),
        });
        let mut held = Vec::new();
        for (&id, (object, by, _, _)) in &self.loose {
            if id.0 != instance {
                continue;
            }
            if switched {
                // La clé suffit au pont. Ne pas transmettre la dernière pose de l'ancien décor.
                let back = Loose { model: 0, from: [0.0; 3], state: loose::BACK, time_ms: (h.us / 1000) as u32, at: [0.0; 3], turn: [0; 3] };
                out.push((player, back.message(NetId::NONE, id.1)));
            }
            if *by == player && matches!(object.state, loose::HELD | loose::MOVING) {
                held.push(id);
            }
        }
        for id in held {
            self.end_loose(id, loose::GONE, h, out);
        }
    }

    /// Les portes arrachées et les objets déplacés avant eux, aux nouveaux venus.
    fn tell_broken_doors(&mut self, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        if h.tick < self.next_scenery_tick {
            return;
        }
        self.next_scenery_tick = h.tick + DOORS_TOLD_S * u64::from(self.r.hz.max(1));
        self.broken_doors.retain(|_, (_, at)| h.us < *at + DOOR_BROKEN_US);
        let over: Vec<SceneryKey> = self.loose.iter().filter(|(k, l)| l.0.state != loose::HELD && h.us >= l.3 + if self.dropped.contains_key(k) { DROPPED_US } else { LOOSE_US }).map(|(&k, _)| k).collect();
        for key in over {
            self.end_loose(key, loose::BACK, h, out);
        }
        for (&player, view) in &mut self.players {
            if !std::mem::replace(&mut view.doors_told, true) {
                out.extend(self.broken_doors.iter().filter(|(k, _)| k.0 == view.instance)
                    .map(|(&(_, door), &(ped, _))| (player, EntityMessage::Door { ped, door, time_ms: 0, ratio: DOOR_BROKEN })));
                for (&id, (object, _, ped, _)) in &self.loose {
                    if id.0 != view.instance {
                        continue;
                    }
                    let key = id.1;
                    if let Some(&build) = self.dropped.get(&id) {
                        out.push((player, EntityMessage::Dropped { ped: *ped, key, build, time_ms: object.time_ms, at: object.at }));
                    }
                    out.push((player, object.message(*ped, key)));
                }
            }
        }
    }

    fn set_ped_model(&mut self, player: u32, model: u64, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
        let Some(Some(f)) = self.records.get_mut(ped.index as usize) else { return };
        if f.netid != ped || f.model == model {
            return;
        }
        f.model = model;
        // Retiré des vues qui l'ont, puis recréé avec son modèle au prochain passage des zones ; ceux qui sont entre la
        // zone d'entrée et celle de sortie ne le reverraient pas : sans `Remove`, il restait figé chez eux.
        for (&p, view) in self.players.iter_mut() {
            let before = view.visible.len();
            view.visible.retain(|v| v.netid != ped);
            if view.visible.len() != before {
                view.index_visible();
                view.zone_due = true;
                out.push((p, EntityMessage::Remove { netid: ped }));
            }
        }
    }

    // Chaque argument est un champ de la fiche.
    #[allow(clippy::too_many_arguments)]
    fn mark_population(&mut self, netid: NetId) {
        if let Some(f) = self.records.get_mut(netid.index as usize).and_then(Option::as_mut).filter(|f| f.netid == netid) {
            f.population = true;
            self.mirrors[netid.index as usize].area = f.owner;
        }
    }

    /// Une entité de la population de `player` qu'il ne simule plus : retirée pour tous, jamais redonnée (le renvoi à un héritier sans
    /// copie tournait en ping-pong : 5 722 reprises ratées en 5 min le 17/12/2026). Un véhicule occupé attend sa dernière sortie.
    fn despawn(&mut self, netid: NetId, player: u32, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let created = self.left_to_its_creator(player, netid);
        // Il l'a seulement bousculée : elle n'est pas à lui. Ôtée de son jeu, elle se gare là où il l'a dite, et lui revient.
        if self.shoves(player, netid) && !created {
            return self.settle_pushed(netid, h);
        }
        // Un script le fait descendre et supprime la voiture, le geste d'un garage : sa sortie arrive d'abord, et elle n'est plus à lui. Elle revenait, vide, devant lui (01/01/2027).
        let his = self.drives(player, netid);
        if self.owns_script(player, netid) || self.scripts.contains_key(&netid) && (his || created) {
            return self.end_script(netid, player, h, out);
        }
        let Some(f) = alive(&self.records, netid).filter(|f| his || f.owner == player && f.population) else { return };
        if f.kind == KIND_VEHICLE {
            self.apply(Command::RetireVehicle { netid }, h, out);
        } else {
            self.destroy(netid);
            self.retired.push(netid);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn create(&mut self, netid: NetId, kind: u8, model: u64, owner: u32, instance: u32, pose: Option<Pose>, h: TickTime) {
        if netid.generation == 0 || netid.generation >= GENERATION_MAX || netid.index >= INDEX_MAX {
            return;
        }
        let i = netid.index as usize;
        if i >= self.records.len() {
            self.records.resize_with(i + 1, || None);
            self.mirrors.resize(i + 1, Mirror::default());
            self.bytes.resize(i + 1, [0; VEHICLE_SIZE]);
            self.compact.resize(i + 1, CompactPose::Full);
            self.marks.resize(i + 1, 0);
        }
        // Dans l'ordre des commandes, l'entité d'avant sur cet index est déjà détruite ; sinon, elle part.
        if let Some(old) = self.records[i].as_ref().map(|f| f.netid) {
            self.destroy(old);
        }
        let mut f = Record {
            netid,
            kind,
            model,
            owner,
            epoch: 1,
            instance,
            pose: None,
            sequence: None,
            time_us: h.us,
            version: 0,
            cell: None,
            refresh_us: h.us.saturating_add(STILL_REFRESH_US),
            trip_us: h.us,
            population: false,
        };
        let mut mirror = Mirror { generation: netid.generation, instance, owner, kind, ..Mirror::default() };
        if let Some(mut p) = pose.filter(|p| p.kind() == kind) {
            // La pose de départ, sous le premier mandat, datée de maintenant.
            *header_mut(&mut p) = Header { netid, epoch: 1, sequence: 0, tick: h.tick as u32, offset_us: 0 };
            self.version += 1;
            f.version = self.version;
            let c = self.grid.cell(instance, p.position());
            self.grid.add(c, netid.index);
            f.cell = Some(c);
            f.pose = Some(p);
            (mirror.with_pose, mirror.position, mirror.version) = (true, p.position(), self.version);
            let _ = self.write_bytes(i, &p);
        }
        self.records[i] = Some(f);
        self.mirrors[i] = mirror;
        self.index_owner(netid.index, 0, owner);
    }

    /// Ceux qui la voient reçoivent leur `Remove` à leur prochain relais.
    fn destroy(&mut self, netid: NetId) {
        let Some(entry) = self.records.get_mut(netid.index as usize) else { return };
        let Some(record) = entry.take_if(|f| f.netid == netid) else { return };
        self.index_owner(netid.index, record.owner, 0);
        self.scripts.remove(&netid);
        self.check_vehicle_links |= record.kind == KIND_VEHICLE;
        if let Some(c) = record.cell {
            self.grid.remove(c, netid.index);
        }
        self.mirrors[netid.index as usize] = Mirror::default();
        if let Some(shown) = self.shown.remove(&netid) {
            for m in shown {
                if let EntityMessage::Seat { vehicle, seat, .. } = m {
                    if self.npc_seats.get(&(vehicle, seat)) == Some(&netid) {
                        self.npc_seats.remove(&(vehicle, seat));
                    }
                    self.check_vehicle_links = true;
                } else if matches!(m, EntityMessage::Aboard { .. }) {
                    self.check_vehicle_links = true;
                }
            }
        }
        self.actions.remove(&netid);
        self.life_resets.remove(&netid);
        self.return_checks.remove(&netid);
        self.vehicle_looks.remove(&netid);
        self.vehicle_wears.remove(&netid);
        self.vehicle_parts.remove(&netid);
        self.vehicle_opacities.remove(&netid);
        self.vehicles_frozen.remove(&netid);
        self.last_drivers.remove(&netid);
        self.bodies.remove(&netid);
    }

    fn set_instance(&mut self, player: u32, instance: u32, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(view) = self.players.get_mut(&player) else { return };
        if view.instance == instance {
            return;
        }
        let previous = std::mem::replace(&mut view.instance, instance);
        self.return_checks.remove(&view.ped);
        view.changed_ms = Some(h.us / 1000);
        view.passenger_epoch = 0;
        view.carry = Default::default();
        view.zone_due = true;
        view.refresh_peds = true;
        view.before_driving = None;
        view.doors_told = false;
        view.sources_due = true;
        self.objects.look_again();
        self.areas_due = true;
        self.next_scenery_tick = h.tick;
        self.check_vehicle_links = true;
        self.last_drivers.retain(|_, p| *p != player);
        self.leave_scene(player, previous, h, out);
        self.settle_all_pushed(player, h, out);
        self.leave_scripts_behind(player, h, out);
        let Some(owned) = self.by_owner.remove(&player) else { return };
        for &index in &owned {
            let i = index as usize;
            let Some(f) = self.records[i].as_mut().filter(|f| f.owner == player) else { continue };
            f.instance = instance;
            self.mirrors[i].instance = instance;
            if let (Some(c), Some(p)) = (f.cell, f.pose) {
                self.grid.remove(c, f.netid.index);
                let n = self.grid.cell(instance, p.position());
                self.grid.add(n, f.netid.index);
                f.cell = Some(n);
            }
            let netid = f.netid;
            self.bodies.remove(&netid);
            self.mirrors[i].with_body = false;
            self.actions.remove(&netid);
            let Some(epoch) = self.renew_epoch(i, h) else { continue };
            let m = EntityMessage::Ownership { netid, epoch, owner: player, effective_tick: h.tick as u32 };
            out.push((player, m));
        }
        self.by_owner.insert(player, owned);
    }

    // -----------------------------------------------------------------------------------------------------------
    // Les poses reçues.

    pub fn receive(&mut self, player: u32, batch: &[u8], h: TickTime) {
        if batch.first() == Some(&VERSION_BODY) {
            return self.receive_body(player, batch, h);
        }
        match read_batch(batch) {
            Ok((header, poses)) => {
                if let Some(view) = self.players.get_mut(&player) {
                    view.reads = header.reads;
                    view.lane = true;
                }
                for p in poses {
                    let accepted = self.accept(player, p, h).is_ok();
                    if let (true, Pose::Vehicle(p), false) = (accepted, p, self.mirror_cars.is_empty()) {
                        for &(robot, offset) in self.r.mirror {
                            self.mirror_car_pose(robot, p, offset, h);
                        }
                    }
                    if let (true, Pose::Ped(p), true) = (accepted, p, self.r.mirror_population) {
                        for &(robot, offset) in self.r.mirror {
                            let copy = self.mirror_cars.get(&(robot, p.header.netid)).and_then(|&v| alive(&self.records, v));
                            if let Some((netid, epoch, sequence)) = copy.map(|f| (f.netid, f.epoch, f.sequence.unwrap_or(0).wrapping_add(1))) {
                                let position = [0, 1, 2].map(|i| p.position[i] + offset[i]);
                                let _ = self.accept(robot, Pose::Ped(PedPose { header: Header { netid, epoch, sequence, ..p.header }, position, ..p }), h);
                            }
                        }
                    }
                    if let (true, Pose::Ped(p)) = (accepted, p)
                        && !self.r.mirror.iter().any(|(robot, _)| *robot == player)
                        && self.players.get(&player).is_some_and(|v| v.ped == p.header.netid)
                    {
                        for &(robot, offset) in self.r.mirror {
                            self.mirror_pose(robot, p, offset, h);
                        }
                    }
                }
            }
            Err(e) => {
                self.counters.unreadable_batches += 1;
                self.alert_log.note(h.us, player, Reason::Batch, || macca_locales::say("sync_bad_poses", &[&player, &e]));
            }
        }
    }

    pub fn accept(&mut self, player: u32, pose: Pose, h: TickTime) -> Result<(), PoseError> {
        let result = self.accept_uncounted(player, pose, h);
        match result {
            Ok(()) => self.counters.poses_accepted += 1,
            Err(refused) => {
                self.counters.refused[refused as usize] += 1;
                let e = *pose.header();
                let gap_us = capture_us(self.r.hz, &e, h) - h.us as i64;
                let gap_ms = gap_us / 1000;
                let (future, age) = (self.r.future_max_us / 1000, self.r.age_max_us / 1000);
                let (index, generation) = (e.netid.index, e.netid.generation);
                let j = &mut self.alert_log;
                match refused {
                    // Encore en route quand elle est passée à un autre : elle était à lui.
                    PoseError::Owner if alive(&self.records, e.netid).is_some_and(|f| e.epoch < f.epoch) => false,
                    PoseError::Owner => j.note(h.us, player, Reason::Owner, || {
                        macca_locales::say("sync_not_theirs", &[&player, &index, &generation])
                    }),
                    PoseError::Future => j.note(h.us, player, Reason::Future, || {
                        macca_locales::say("sync_future", &[&player, &gap_ms, &future])
                    }),
                    PoseError::Stale if -gap_us <= self.r.age_max_us as i64 && pose.kind() == KIND_VEHICLE => j.note(h.us, player, Reason::Stale, || {
                        macca_locales::say("sync_captured", &[&index, &generation])
                    }),
                    PoseError::Stale if -gap_us <= self.r.age_max_us as i64 => j.note(h.us, player, Reason::Stale, || {
                        macca_locales::say("sync_life", &[&player])
                    }),
                    PoseError::Stale => j.note(h.us, player, Reason::Stale, || {
                        macca_locales::say("sync_old", &[&player, &(-gap_ms), &age])
                    }),
                    PoseError::OutOfWorld | PoseError::ImpossibleSpeed => j.note(h.us, player, Reason::Impossible, || {
                        let p = pose.position();
                        let why = if refused == PoseError::OutOfWorld { macca_locales::text("macca.server.sync_out_of_world") } else { macca_locales::text("macca.server.sync_speed") };
                        macca_locales::say("sync_impossible", &[&player, &index, &why, &format_args!("{:.0}", p[0]), &format_args!("{:.0}", p[1]), &format_args!("{:.0}", p[2])])
                    }),
                    PoseError::TooFast => j.note(h.us, player, Reason::Speed, || {
                        macca_locales::say("sync_corrected", &[&player, &index])
                    }),
                    _ => false,
                };
            }
        }
        result
    }

    fn accept_uncounted(&mut self, player: u32, pose: Pose, h: TickTime) -> Result<(), PoseError> {
        let view = self.players.get_mut(&player).ok_or(PoseError::UnknownPlayer)?;
        let instance = view.instance;
        let e = *pose.header();
        let i = e.netid.index;
        let f = self.records.get(i as usize).and_then(Option::as_ref).ok_or(PoseError::Unknown)?;
        if f.netid.generation != e.netid.generation {
            return Err(PoseError::Generation);
        }
        if f.owner != player {
            return Err(PoseError::Owner);
        }
        if f.epoch != e.epoch {
            return Err(PoseError::Epoch);
        }
        if f.kind != pose.kind() {
            return Err(PoseError::Kind);
        }
        if f.instance != instance {
            return Err(PoseError::Instance);
        }
        if f.sequence.is_some_and(|s| e.sequence <= s) {
            return Err(PoseError::Sequence);
        }
        let capture = match &f.pose {
            // À l'intérieur d'un même battement du véhicule, seul le décalage change. Garder
            // cette origine exacte, même après un recalage de la grille en cours de session.
            Some(Pose::Vehicle(v)) if f.sequence.is_some() && e.tick == v.header.tick =>
                f.time_us as i64 + i64::from(e.offset_us) - i64::from(v.header.offset_us),
            _ => capture_us(self.r.hz, &e, h),
        };
        let now = h.us as i64;
        if capture > now + self.r.future_max_us as i64 {
            return Err(PoseError::Future);
        }
        if now - capture > self.r.age_max_us as i64 {
            return Err(PoseError::Stale);
        }
        // Dans un mandat de véhicule, le temps du trajet et la séquence doivent tous deux avancer.
        // Ni la pose de création ni celle héritée au transfert n'ont de séquence admise.
        if f.kind == KIND_VEHICLE && f.sequence.is_some() && capture <= f.time_us as i64 {
            return Err(PoseError::Stale);
        }
        // L'impossible est écarté, sans sanction : la dernière pose admise reste celle que les autres voient.
        let p = pose.position();
        if p[0].abs() > WORLD_LIMIT_M || p[1].abs() > WORLD_LIMIT_M || !(WORLD_FLOOR_M..=WORLD_CEILING_M).contains(&p[2]) {
            return Err(PoseError::OutOfWorld);
        }
        let declared = match pose {
            Pose::Ped(x) => norm_cm(x.velocity),
            Pose::Vehicle(v) => norm_cm(v.velocity),
        } / 100.0;
        if declared > IMPOSSIBLE_SPEED {
            return Err(PoseError::ImpossibleSpeed);
        }
        let captured_us = capture.max(0) as u64;
        // Un script déplace d'un coup ce qu'il a créé : ce n'est pas un saut de triche. Pas celui qui l'a bousculée.
        let scripted = self.scripts.contains_key(&e.netid) && !self.pushed.contains_key(&e.netid);
        let mut alert = f.pose.as_ref().filter(|_| !scripted).and_then(|before| cap(&self.r, before, f.time_us, &pose, capture));
        let mut passenger_epoch = 0;
        if let Pose::Ped(p) = &pose && view.ped == e.netid && let Some((id, seat)) = view.seat {
            let speed = match &alert {
                Some(Alert::Speed { m_s, .. }) => Some(*m_s),
                // Un trou sur la seule liaison du passager peut dépasser le seuil
                // de téléportation. Exiger les deux extrémités du même trajet et
                // toute la série du conducteur entre les deux.
                Some(Alert::Teleport { meters, seconds }) => passenger_car(&self.records, view, f.time_us)
                    .map(|_| declared.max(meters / seconds)),
                None if seat >= 0 => Some(declared),
                None => None,
            };
            if let Some(speed) = speed
                && riding_fast(&self.r, &self.records, view, player, p, captured_us, speed)
            {
                alert = None;
                if seat >= 0 {
                    passenger_epoch = alive(&self.records, id).map_or(0, |car| car.epoch);
                }
            }
        }
        // La zone grise : notée et acceptée, sauf si le serveur la corrige (`sync_speedCheck correct`).
        if alert.is_some() && self.r.speed_check == SpeedCheck::Correct {
            return Err(PoseError::TooFast);
        }
        let first = f.version == 0;
        let actor = view.ped == e.netid;
        let life_changed = actor && dead(f.pose.as_ref()) != dead(Some(&pose));
        // La date exacte du retour est ambiguë. Donner aussi la première capture
        // strictement postérieure, même si le joueur reste immobile.
        let after_return = actor && !life_changed && !dead(Some(&pose)) && view.life_us.is_some_and(|start| {
            view.last_pose_us / 1000 == start / 1000 && captured_us / 1000 > start / 1000
        });
        if actor {
            // Une transition doit suivre les captures de la vie précédente, même si la séquence avance.
            if (life_changed && captured_us < view.last_pose_us) || view.life_us.is_some_and(|start| captured_us < start) {
                return Err(PoseError::Stale);
            }
            view.steady_passenger = passenger_epoch != 0 && view.passenger_epoch == passenger_epoch
                && captured_us > view.last_pose_us && captured_us - view.last_pose_us <= 100_000
                && steady_ride(f.pose.as_ref(), &pose);
            view.last_pose_us = view.last_pose_us.max(captured_us);
            view.passenger_epoch = if life_changed || dead(Some(&pose)) { 0 } else { passenger_epoch };
            view.zone_due |= first;
        }
        let refresh = after_return || h.us >= f.refresh_us;
        let stopped = matches!((&f.pose, &pose), (Some(Pose::Ped(before)), Pose::Ped(now))
            if f.sequence.is_some() && now.gait.stopped_after(before.gait));
        let f = self.records[i as usize].as_mut().ok_or(PoseError::Unknown)?;
        if f.kind == KIND_VEHICLE && (f.sequence.is_none() || alert.is_some()
            || captured_us.saturating_sub(f.time_us) > RIDE_SKEW_US.min(self.r.age_max_us))
        {
            f.trip_us = captured_us;
        }
        f.pose = Some(pose);
        f.sequence = Some(e.sequence);
        f.time_us = captured_us;
        let cell = self.grid.cell(f.instance, pose.position());
        if f.cell != Some(cell) {
            if let Some(old) = f.cell {
                self.grid.remove(old, i);
            }
            self.grid.add(cell, i);
            f.cell = Some(cell);
        }
        let changed = self.write_bytes(i as usize, &pose);
        let mirror = &mut self.mirrors[i as usize];
        (mirror.with_pose, mirror.position) = (true, pose.position());
        // La confirmation exige une nouvelle capture. Aucune pose mémorisée
        // n'est rejouée pendant une coupure ou après un changement de mandat.
        if first || changed || refresh {
            self.version += 1;
            mirror.version = self.version;
            if let Some(f) = self.records[i as usize].as_mut() {
                f.version = self.version;
                f.refresh_us = h.us.saturating_add(if stopped { STOP_REFRESH_US } else { STILL_REFRESH_US });
            }
            self.counters.poses_relayable += 1;
        }
        if life_changed {
            self.change_life(player, e.netid, captured_us, h);
        }
        match alert {
            Some(Alert::Speed { m_s, cap }) => {
                self.counters.speed_alerts += 1;
                self.alert_log.note(h.us, player, Reason::Speed, || {
                    macca_locales::say("sync_fast", &[&player, &i, &format_args!("{m_s:.0}"), &format_args!("{cap:.0}")])
                });
            }
            Some(Alert::Teleport { meters, seconds }) => {
                self.counters.teleport_alerts += 1;
                self.alert_log.note(h.us, player, Reason::Teleport, || {
                    macca_locales::say("sync_jump", &[&player, &i, &format_args!("{meters:.0}"), &format_args!("{seconds:.2}")])
                });
            }
            None => {}
        }
        Ok(())
    }

    // -----------------------------------------------------------------------------------------------------------
    // Le battement : les zones, puis le relais.

    /// Les zones dues, puis le relais ; les `Create`, `Remove` et `Ownership` vont dans `out`, pour la voie fiable.
    /// La pose d'un joueur, refaite par celui du miroir (essais).
    fn mirror_pose(&mut self, robot: u32, mut p: PedPose, offset: [f32; 3], h: TickTime) {
        let Some(record) = self.players.get(&robot).and_then(|v| alive(&self.records, v.ped)) else { return };
        (p.header.netid, p.header.epoch) = (record.netid, record.epoch);
        p.header.sequence = record.sequence.unwrap_or(0).wrapping_add(1);
        for (at, by) in p.position.iter_mut().zip(offset) {
            *at += by;
        }
        let _ = self.accept(robot, Pose::Ped(p), h);
    }

    fn mirror_id(&mut self) -> NetId {
        self.mirror_next += 1;
        NetId { index: MIRROR_CARS + self.mirror_next, generation: 1 }
    }

    /// Essais (`dev_robotPopulation`) : la population d'un joueur lui revient en double, décalée, au nom du joueur du miroir. Le coût de
    /// celle d'un autre joueur, sans lui.
    fn mirror_population(&mut self, c: &Command, (robot, offset): (u32, [f32; 3]), h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let copy = |m: &HashMap<(u32, NetId), NetId>, v: NetId| m.get(&(robot, v)).copied();
        match *c {
            Command::Spawn { player, netid, kind, model, mut pose, .. } | Command::SpawnScripted { player, netid, kind, model, mut pose, .. }
                if player != robot && if matches!(c, Command::SpawnScripted { .. }) { kind == KIND_PED } else { self.provides(player) } =>
            {
                let Some(instance) = self.players.get(&robot).map(|v| v.instance) else { return };
                let id = self.mirror_id();
                match &mut pose {
                    Pose::Ped(p) => p.position.iter_mut().zip(offset).for_each(|(at, by)| *at += by),
                    Pose::Vehicle(v) => v.position.iter_mut().zip(offset).for_each(|(at, by)| *at += by),
                }
                self.mirror_cars.insert((robot, netid), id);
                self.create(id, kind, model, robot, instance, Some(pose), h);
            }
            Command::NpcSeat { ped, vehicle, seat } => {
                if let (Some(ped), vehicle) = (copy(&self.mirror_cars, ped), copy(&self.mirror_cars, vehicle).unwrap_or(NetId::NONE)) {
                    self.apply(Command::NpcSeat { ped, vehicle, seat }, h, out);
                }
            }
            Command::NpcLook { ped, outfit, weapon } => {
                if let Some(ped) = copy(&self.mirror_cars, ped) {
                    self.apply(Command::NpcLook { ped, outfit, weapon }, h, out);
                }
            }
            Command::NpcClips { ped, time_ms, clips } => {
                if let Some(ped) = copy(&self.mirror_cars, ped) {
                    self.apply(Command::NpcClips { ped, time_ms, clips }, h, out);
                }
            }
            _ => {}
        }
    }

    /// Le joueur du miroir conduit une copie de la voiture de l'autre, décalée d'autant.
    fn mirror_car(&mut self, c: &Command, (robot, offset): (u32, [f32; 3]), h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let copy = |m: &HashMap<(u32, NetId), NetId>, v: NetId| m.get(&(robot, v)).copied();
        match *c {
            Command::Drive { player, vehicle, model, seat, pose } if player != robot => {
                let had = copy(&self.mirror_cars, vehicle);
                let known = alive(&self.records, vehicle).filter(|_| !vehicle.is_none()).map(|f| (f.pose, f.model));
                let start = pose.or_else(|| known.and_then(|f| f.0)).filter(|_| had.is_none() && seat != -3);
                let (id, pose) = match (had, start) {
                    (Some(id), _) => (id, None),
                    (None, Some(mut p)) => {
                        let id = self.mirror_id();
                        if let Pose::Vehicle(v) = &mut p {
                            v.position.iter_mut().zip(offset).for_each(|(at, by)| *at += by);
                        }
                        self.mirror_cars.insert((robot, vehicle), id);
                        (id, Some(p))
                    }
                    (None, None) => (NetId::NONE, None),
                };
                let model = known.map_or(model, |f| f.1);
                if seat == -3 || !id.is_none() {
                    self.drive(robot, id, model, seat, pose, h, out);
                }
            }
            // La mienne supprimée, la sienne part aussi : sinon elles naissaient l'une dans l'autre d'un essai à l'autre, et une portière ne s'ouvrait plus.
            Command::Destroy { netid } | Command::RetireVehicle { netid } | Command::Despawn { netid, .. } => {
                if let Some(id) = self.mirror_cars.remove(&(robot, netid)) {
                    self.destroy(id);
                }
            }
            // Garée, et je la bouscule, ou j'en saute : la sienne bouge avec elle, jusqu'à ce que je la rende.
            Command::Push { player, vehicle } if player != robot => {
                if let Some(vehicle) = copy(&self.mirror_cars, vehicle) {
                    self.take_pushed(robot, vehicle, h);
                }
            }
            Command::Decline { player, netid } if player != robot => {
                if let Some(netid) = copy(&self.mirror_cars, netid) {
                    self.settle_pushed(netid, h);
                }
            }
            // Debout sur ma voiture, ou en train d'y monter : lui, sur la sienne.
            Command::Aboard { player, vehicle } if player != robot => {
                if let Some(vehicle) = copy(&self.mirror_cars, vehicle) {
                    self.apply(Command::Aboard { player: robot, vehicle }, h, out);
                }
            }
            Command::VehicleLook { player, vehicle, look } if player != robot => {
                if let Some(vehicle) = copy(&self.mirror_cars, vehicle) {
                    self.apply(Command::VehicleLook { player: robot, vehicle, look }, h, out);
                }
            }
            Command::Opacity { player, entity, alpha } if player != robot && !entity.is_none() => {
                if let Some(entity) = copy(&self.mirror_cars, entity) {
                    self.apply(Command::Opacity { player: robot, entity, alpha }, h, out);
                }
            }
            Command::Frozen { player, entity, on } if player != robot && !entity.is_none() => {
                if let Some(entity) = copy(&self.mirror_cars, entity) {
                    self.apply(Command::Frozen { player: robot, entity, on }, h, out);
                }
            }
            Command::VehicleParts { player, vehicle, parts } if player != robot => {
                if let Some(vehicle) = copy(&self.mirror_cars, vehicle) {
                    self.apply(Command::VehicleParts { player: robot, vehicle, parts }, h, out);
                }
            }
            Command::VehicleWear { player, vehicle, wear } if player != robot => {
                if let Some(vehicle) = copy(&self.mirror_cars, vehicle) {
                    self.apply(Command::VehicleWear { player: robot, vehicle, wear }, h, out);
                }
            }
            _ => {}
        }
    }

    fn mirror_car_pose(&mut self, robot: u32, mut p: VehiclePose, offset: [f32; 3], h: TickTime) {
        let Some(record) = self.mirror_cars.get(&(robot, p.header.netid)).and_then(|&v| alive(&self.records, v)) else { return };
        (p.header.netid, p.header.epoch) = (record.netid, record.epoch);
        p.header.sequence = record.sequence.unwrap_or(0).wrapping_add(1);
        for (at, by) in p.position.iter_mut().zip(offset) {
            *at += by;
        }
        let _ = self.accept(robot, Pose::Vehicle(p), h);
    }

    /// Même fenêtre de capture que les déplacements. L'heure des corps est en millisecondes
    /// sur 32 bits, commune à toute la session, y compris après une reprise.
    fn body_in_window(&self, h: TickTime, time_ms: u32) -> bool {
        let delta = time_ms.wrapping_sub((h.us / 1000) as u32) as i32;
        let gap = u64::from(delta.unsigned_abs()) * 1000;
        gap <= if delta > 0 { self.r.future_max_us } else { self.r.age_max_us }
    }

    fn new_body(&self, view: &View, h: TickTime, id: NetId, time_ms: u32) -> bool {
        let current = if id == view.ped { view.current_life(h, time_ms) } else { view.current(h, time_ms) };
        self.body_in_window(h, time_ms) && current
            && self.bodies.get(&id).is_none_or(|old| (time_ms.wrapping_sub(old.time_ms) as i32) > 0
                || !self.body_in_window(h, old.time_ms))
    }

    /// Le corps du joueur et ceux des passants qu'il simule.
    fn receive_body(&mut self, player: u32, batch: &[u8], h: TickTime) {
        match read_bodies(batch) {
            Ok((_, bodies)) => {
                let Some(view) = self.players.get(&player) else { return };
                let ped = view.ped;
                // Les passants qu'il simule : ceux qu'il tient ou qui tombent près de lui.
                for (id, body) in bodies.iter().filter(|(id, _)| *id != ped).take(BATCH_BODIES) {
                    if alive(&self.records, *id).is_some_and(|f| f.kind == KIND_PED && f.owner == player && f.instance == view.instance)
                        && body.frame == Frame::World && self.new_body(view, h, *id, body.time_ms)
                    {
                        keep_body(&mut self.mirrors, &mut self.bodies, *id, *body);
                        for &(robot, offset) in self.r.mirror {
                            if let Some(&copy) = self.mirror_cars.get(&(robot, *id)) {
                                let root = [0, 1, 2].map(|i| body.root[i].saturating_add((offset[i] * 1000.0) as i32));
                                keep_body(&mut self.mirrors, &mut self.bodies, copy, Body { root, ..*body });
                            }
                        }
                    }
                }
                // Une pose doublée en route par la suivante ne prend pas sa place (32 bits, en ms).
                if let Some((_, body)) = bodies.into_iter().rfind(|(id, b)| *id == ped && self.new_body(view, h, ped, b.time_ms)) {
                    keep_body(&mut self.mirrors, &mut self.bodies, ped, body);
                    for &(id, offset) in self.r.mirror {
                        let Some(robot) = self.players.get(&id) else { continue };
                        // Sur un véhicule : le même que le mien (un bateau), à côté ; sa copie du mien, à la même place.
                        let copied = body.frame == Frame::Vehicle && self.mirror_cars.keys().any(|(r, _)| *r == id);
                        let by = offset.map(|v| if body.frame == Frame::Ped || copied { 0 } else { (v * 1000.0) as i32 });
                        let root = [0, 1, 2].map(|i| body.root[i].saturating_add(by[i]));
                        keep_body(&mut self.mirrors, &mut self.bodies, robot.ped, Body { root, ..body });
                    }
                }
            }
            Err(e) => {
                self.counters.unreadable_batches += 1;
                self.alert_log.note(h.us, player, Reason::Batch, || macca_locales::say("sync_bad_bodies", &[&player, &e]));
            }
        }
    }

    /// Les corps neufs à portée, au plus un lot, triés : les joueurs avant les passants, puis ceux qui attendent depuis le plus
    /// longtemps (`body_due`). Rend ce que la foule doit laisser de la voie aux corps des joueurs : le double de leur lot, puisqu'un
    /// lot de corps ne prend que la moitié du crédit restant.
    fn choose_bodies(&mut self, player: u32, view: &mut View, h: TickTime, lane: &dyn FastLane) -> usize {
        self.body_due.clear();
        let each = self.r.body_bytes_per_second as f32 / self.r.hz as f32;
        view.body_credit = (view.body_credit + each).min(self.r.body_bytes_per_second as f32 / 4.0);
        if view.reads < VERSION_BODY || self.bodies.is_empty() || self.r.body_m == 0.0 || view.body_credit < (BATCH_HEADER_SIZE + BODY_SIZE) as f32 {
            return 0;
        }
        let Some(c) = self.center(view) else { return 0 };
        let (enter2, exit2) = (self.r.body_m * self.r.body_m, (self.r.body_m * BODY_EXIT).powi(2));
        let most = (BATCH_MAX - BATCH_HEADER_SIZE) / BODY_SIZE;
        let mut interval = None;
        for (k, v) in view.visible.iter_mut().enumerate().filter(|(_, v)| v.kind == KIND_PED) {
            let Some(&p) = live_mirror(&self.mirrors, v.netid).filter(|p| p.with_body && p.instance == view.instance) else { continue };
            // Le repère d'un corps assis suit la voiture. Une racine absolue
            // antérieure au trajet ne doit pas replacer le joueur au départ.
            let mut at = p.position;
            if self.marks[v.netid.index as usize] == self.pass
                && let Some(&Rider::Following(seat)) = self.riders.get(&v.netid)
            {
                if self.bodies.get(&v.netid).is_none_or(|b| b.frame != Frame::Ped) { continue; }
                at = seat;
            }
            v.body_near = distance2(c, at) <= if v.body_near { exit2 } else { enter2 };
            if !v.body_near || v.sent_body == Some(p.body_ms) || !self.body_in_window(h, p.body_ms) {
                continue;
            }
            // Sur un chemin lent et encombré, espacer les corps à 15 Hz sans file supplémentaire. Un corps
            // différé sera remplacé par le plus récent au battement suivant.
            if cfg!(any(debug_assertions, test)) && v.sent_body.is_some() {
                let step = *interval.get_or_insert_with(|| {
                    if lane.congested(player) { u64::from(self.r.hz.div_ceil(15)) } else { 0 }
                });
                if h.tick.saturating_sub(v.body_tick) < step { continue; }
            }
            // Même ordre que le tri complet, en gardant seulement les premiers.
            let rank = (!p.player, v.body_tick, k);
            if self.body_due.len() == most && rank >= self.body_due[most - 1] {
                continue;
            }
            self.body_due.truncate(most - 1);
            let at = self.body_due.partition_point(|x| *x < rank);
            self.body_due.insert(at, rank);
        }
        let players = self.body_due.iter().take_while(|(crowd, _, _)| !crowd).count();
        if players == 0 {
            return 0;
        }
        let fit = batch_max_size(lane, player).min(view.body_credit as usize).saturating_sub(BATCH_HEADER_SIZE) / BODY_SIZE;
        2 * (lane.batch_overhead() + BATCH_HEADER_SIZE + players.min(fit) * BODY_SIZE)
    }

    /// Les corps choisis, dans son budget : les positions sont déjà parties, les autres poses gardent la moitié du crédit.
    fn relay_bodies(&mut self, player: u32, view: &mut View, h: TickTime, lane: &dyn FastLane) {
        if self.body_due.is_empty() {
            return;
        }
        let room = (lane.credit(player) / 2).saturating_sub(lane.batch_overhead());
        let max = batch_max_size(lane, player).min(view.body_credit as usize).min(room);
        let limit = max.saturating_sub(BATCH_HEADER_SIZE) / BODY_SIZE;
        let due = std::mem::take(&mut self.body_due);
        let chosen = &due[..limit.min(due.len())];
        if !chosen.is_empty() {
            let bodies = chosen.iter().filter_map(|&(_, _, k)| Some((view.visible[k].netid, self.bodies.get(&view.visible[k].netid)?)));
            let mut batch = std::mem::take(&mut self.batch);
            let count = write_bodies(h.tick as u32, bodies, max, &mut batch);
            if count > 0 && lane.send(player, &batch).is_ok() {
                view.body_credit -= batch.len() as f32;
                for &(_, _, k) in chosen.iter().take(count) {
                    let v = &mut view.visible[k];
                    (v.sent_body, v.body_tick) = (Some(self.mirrors[v.netid.index as usize].body_ms), h.tick);
                }
                self.counters.batches_sent += 1;
                self.counters.bodies_sent += count as u64;
                self.counters.bytes_sent += batch.len() as u64;
            }
            self.batch = batch;
        }
        self.body_due = due;
    }

    pub fn tick(&mut self, h: TickTime, lane: &dyn FastLane, out: &mut Vec<(u32, EntityMessage)>) {
        self.tick_zones(h, out);
        self.tick_relay(h, lane, out);
    }

    fn knows(&self, player: u32, netid: NetId) -> bool {
        self.players.get(&player).is_some_and(|v| v.ped == netid || v.sees(netid)) || self.objects.sees(player, netid)
            || alive(&self.records, netid).is_some_and(|f| f.owner == player)
    }

    /// Ceux qui la connaissent maintenant ; avec `lost`, aussi ceux qui ne la connaissent pas.
    fn tell_all_witnesses(&mut self, netid: NetId, lost: bool) {
        let told = self.players.keys().map(|&player| (player, netid, self.knows(player, netid))).filter(|w| w.2 || lost);
        let told: Vec<_> = told.collect();
        self.witnesses.extend(told);
    }

    /// À la fin d'un battement : les témoins des entités surveillées, d'après ce qu'il dit aux joueurs. Une entrée en vue se dit tout de
    /// suite. Une perte se vérifie après [`WITNESS_TICKS`] : un conducteur qui descend, un personnage qui change de modèle, disparaissent
    /// une fraction de seconde avant d'être revus.
    pub(crate) fn note_witnesses(&mut self, out: &[(u32, EntityMessage)], tick: u64) {
        if self.watched.is_empty() {
            return;
        }
        for (player, message) in out {
            match *message {
                EntityMessage::Create { netid, .. } if self.watched.contains(&netid) => self.witnesses.push((*player, netid, true)),
                EntityMessage::Remove { netid }
                | EntityMessage::Ownership { netid, .. }
                | EntityMessage::Driving { vehicle: netid, .. }
                | EntityMessage::Parked { vehicle: netid, .. }
                    if self.watched.contains(&netid) =>
                {
                    self.reviews.insert(netid, tick + WITNESS_TICKS);
                }
                _ => {}
            }
        }
        let due: Vec<NetId> = self.reviews.iter().filter(|r| *r.1 <= tick).map(|r| *r.0).collect();
        for netid in due {
            self.reviews.remove(&netid);
            self.tell_all_witnesses(netid, true);
        }
    }

    /// La première moitié d'un battement : les zones dues.
    pub fn tick_zones(&mut self, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        self.tell_rules(out);
        self.expire_actions(h, out);
        self.tell_broken_doors(h, out);
        if self.check_vehicle_links {
            self.release_separated_riders(out);
        }
        self.settle_claims(h, out);
        self.retire_empty(h, out);
        if std::mem::take(&mut self.check_vehicle_links) {
            self.clean_vehicle_links(out);
        }
        self.confirm_drivers(out);
        self.tick_areas(h, out);
        self.tick_pushed(h, out);
        self.tick_scripts(h, out);
        let mut players = std::mem::take(&mut self.players);
        // Les témoins déjà proches doivent garder le passager. Ceux qui entrent
        // en zone pendant la coupure le trouvent avec sa voiture, y compris si
        // elle a changé de case. Seul l'index de visibilité suit le siège.
        let mut displaced = Vec::new();
        for view in players.values() {
            let Some(position) = passenger_scope(&self.records, view) else { continue };
            let Some(cell) = alive(&self.records, view.ped).and_then(|f| f.cell) else { continue };
            let i = view.ped.index;
            let target = self.grid.cell(view.instance, position);
            if cell != target {
                self.grid.remove(cell, i);
                self.grid.add(target, i);
            }
            let initial = std::mem::replace(&mut self.mirrors[i as usize].position, position);
            displaced.push((i, initial, cell, target));
        }
        let step = self.r.zone_step;
        for (&player, view) in players.iter_mut() {
            if view.zone_due || h.tick >= view.next_zone {
                // Après une zone demandée, un battement propre au joueur : ceux arrivés ensemble se répartissent.
                view.next_zone = if view.zone_due { h.tick + 1 + u64::from(player) % step } else { h.tick + step };
                view.zone_due = false;
                if self.rebuild_zone(player, view, h, out) {
                    view.index_visible();
                }
                if std::mem::take(&mut view.refresh_peds) {
                    // Create remplace la marionnette et son historique sans changer de case. Garder la voiture.
                    for v in view.visible.iter_mut().filter(|v| v.kind == KIND_PED && v.send_tick != h.tick) {
                        if let Some(new) = self.announce(player, view.reads, v.netid.index, h, out) {
                            *v = new;
                        }
                    }
                }
            }
        }
        for (i, initial, cell, target) in displaced {
            self.mirrors[i as usize].position = initial;
            if cell != target {
                self.grid.remove(target, i);
                self.grid.add(cell, i);
            }
        }
        self.players = players;
        self.tick_objects(h, out);
    }

    /// Après les transferts et les créations. La voie rapide garde la priorité à l'écran,
    /// mais un véhicule garé n'aura plus de conducteur pour renouveler sa dernière pose.
    fn confirm_parking(&mut self, out: &mut Vec<(u32, EntityMessage)>) {
        if self.parked.is_empty() {
            return;
        }
        for (&player, view) in &self.players {
            if view.reads < macca_sync::READS_SCENE {
                continue;
            }
            for v in &view.visible {
                if v.kind != KIND_VEHICLE || !self.parked.contains(&v.netid) {
                    continue;
                }
                let Some(f) = self.record(v.netid) else { continue };
                // Le Create d'une nouvelle visibilité porte déjà la bonne position.
                if f.owner != 0 || f.instance != view.instance || v.sent_version >= f.version {
                    continue;
                }
                let Some(Pose::Vehicle(car)) = f.pose else { continue };
                out.push((player, EntityMessage::Parked {
                    vehicle: v.netid, epoch: f.epoch, tick: car.header.tick,
                    flags: car.flags, position: car.position, rotation: car.rotation,
                }));
            }
        }
        self.parked.clear();
    }

    /// La seconde moitié : le relais de chaque joueur.
    pub fn tick_relay(&mut self, h: TickTime, lane: &dyn FastLane, out: &mut Vec<(u32, EntityMessage)>) {
        self.confirm_parking(out);
        // Le nombre de poses se pose à l'envoi.
        if let Ok(header) = write_batch(h.tick as u32, &[]) {
            self.batch_header.copy_from_slice(&header);
        }
        let mut players = std::mem::take(&mut self.players);
        // Une seule passe pour tous les témoins. Les marques des zones sont déjà consommées.
        self.pass += 1;
        self.riders.clear();
        for view in players.values() {
            if let Some((car, _)) = view.seat && vehicle_in(&self.mirrors, car, view.instance) {
                self.marks[car.index as usize] = self.pass;
                if view.passenger_epoch == 0 { continue; }
                if let Some(at) = passenger_scope(&self.records, view) {
                    // Les marques des personnages évitent de consulter la table pour les autres corps.
                    self.marks[view.ped.index as usize] = self.pass;
                    self.riders.insert(view.ped, Rider::Following(at));
                } else if view.steady_passenger && h.us.abs_diff(view.last_pose_us) <= RIDE_SKEW_US
                    && alive(&self.records, car).is_some_and(|v| v.epoch == view.passenger_epoch)
                {
                    self.riders.insert(view.ped, Rider::Steady(car));
                }
            }
        }
        for (&player, view) in players.iter_mut() {
            self.forget_gone(player, view, out);
            // Les poses des joueurs, puis leurs corps, puis la foule : sur une voie encombrée, les passants proches gardaient tout.
            let reserve = self.choose_bodies(player, view, h, lane);
            self.relay_to(player, view, h, lane, reserve);
            self.relay_bodies(player, view, h, lane);
        }
        self.players = players;
    }

    /// Pendant une coupure du passager seul, la zone reste sur son trajet
    /// confirmé. Ne jamais déplacer sa pose publiée ni lui prêter une commande.
    fn center(&self, view: &View) -> Option<[f32; 3]> {
        if let Some(position) = passenger_scope(&self.records, view) { return Some(position); }
        let p = live_mirror(&self.mirrors, view.ped)?;
        (p.instance == view.instance && p.with_pose).then_some(p.position)
    }

    /// Vrai si la liste des visibles a pu changer, y compris à effectif constant.
    fn rebuild_zone(&mut self, player: u32, view: &mut View, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) -> bool {
        let center = self.center(view);
        self.pass += 1;
        let pass = self.pass;
        // Distances au carré. Un visible compte la sienne réduite du rapport des deux zones : au plafond, un nouveau
        // venu doit être nettement plus proche pour prendre sa place.
        let exit2 = self.r.exit_m * self.r.exit_m;
        let enter2 = self.r.enter_m * self.r.enter_m;
        let ratio2 = enter2 / exit2;
        // Par genre (1 : personnage, 2 : véhicule) : les visibles gardés, et la plus grande de leurs distances réduites.
        let (mut kept, mut worst) = ([0usize; 3], [0f32; 3]);

        // 1. Les visibles : gardés dans la zone de sortie, retirés au-delà ou disparus.
        let (mirrors, marks) = (&self.mirrors, &mut self.marks);
        let mut removed = 0;
        let tells = view.reads >= READS_SCRIPTS;
        view.visible.retain_mut(|v| {
            let d2 = center.and_then(|c| {
                let p = live_mirror(mirrors, v.netid)?;
                let d2 = distance2(c, p.position);
                (p.instance == view.instance && p.owner != player && p.with_pose && d2 <= exit2 && (p.area == 0 || p.area == view.source))
                    .then_some(d2)
            });
            match d2 {
                Some(d2) => {
                    marks[v.netid.index as usize] = pass;
                    let owner = mirrors[v.netid.index as usize].owner;
                    if tells && std::mem::replace(&mut v.owner, owner) != owner {
                        out.push((player, EntityMessage::Owner { netid: v.netid, owner }));
                    }
                    let g = usize::from(v.kind.min(2));
                    kept[g] += 1;
                    worst[g] = worst[g].max(d2 * ratio2);
                    true
                }
                None => {
                    out.push((player, EntityMessage::Remove { netid: v.netid }));
                    removed += 1;
                    false
                }
            }
        });
        self.counters.remove += removed;
        let Some(c) = center else { return removed != 0 };

        // 2. Les candidats dans la zone d'entrée ; au plafond, seuls ceux plus proches que le pire visible.
        let full = [true, kept[1] >= self.r.max_peds, kept[2] >= self.r.max_vehicles];
        let thresholds = [0.0, worst[1].min(enter2), worst[2].min(enter2)];
        self.candidates.clear();
        let (mirrors, marks, candidates) = (&self.mirrors, &self.marks, &mut self.candidates);
        let source = view.source;
        self.grid.around(view.instance, c, self.r.enter_m, |i| {
            let k = i as usize;
            let p = &mirrors[k];
            let g = usize::from(p.kind);
            // La population d'une autre zone ne se voit pas : deux fournisseurs voisins la montreraient en double.
            if marks[k] == pass || !p.with_pose || p.owner == player || !(1..=2).contains(&g) || (p.area != 0 && p.area != source) {
                return;
            }
            let d2 = distance2(c, p.position);
            if (full[g] && d2 < thresholds[g]) || (!full[g] && d2 <= enter2) {
                candidates.push((d2, i, p.kind));
            }
        });
        if self.candidates.is_empty() {
            return removed != 0;
        }

        // 3. Les plafonds, genre par genre : les plus proches d'abord (au carré, les visibles réduits).
        for (kind, max) in [(KIND_PED, self.r.max_peds), (KIND_VEHICLE, self.r.max_vehicles)] {
            let added = self.candidates.iter().filter(|x| x.2 == kind).count();
            if added == 0 {
                continue;
            }
            let already = view.visible.iter().filter(|v| v.kind == kind).count();
            if already + added <= max {
                for k in 0..self.candidates.len() {
                    let (_, i, g) = self.candidates[k];
                    if g == kind {
                        self.bring_in(player, view, i, h, out);
                    }
                }
                continue;
            }
            self.ranking.clear();
            for (k, v) in view.visible.iter().enumerate().filter(|(_, v)| v.kind == kind) {
                let d2 = live_mirror(&self.mirrors, v.netid).map_or(f32::MAX, |p| distance2(c, p.position));
                self.ranking.push((d2 * ratio2, true, k));
            }
            for (k, x) in self.candidates.iter().enumerate().filter(|(_, x)| x.2 == kind) {
                self.ranking.push((x.0, false, k));
            }
            // Plus d'entrées que le plafond : après ce tri partiel, les `max` premières sont les plus proches.
            self.ranking.select_nth_unstable_by(max, |a, b| a.0.total_cmp(&b.0));
            self.to_remove.clear();
            for &(_, visible, k) in &self.ranking[max..] {
                if visible {
                    self.to_remove.push(view.visible[k].netid);
                }
            }
            for n in 0..max {
                let (_, visible, k) = self.ranking[n];
                if !visible {
                    let i = self.candidates[k].1;
                    self.bring_in(player, view, i, h, out);
                }
            }
            if !self.to_remove.is_empty() {
                let to_remove = &self.to_remove;
                view.visible.retain(|v| !to_remove.contains(&v.netid));
                for &netid in to_remove {
                    out.push((player, EntityMessage::Remove { netid }));
                }
                self.counters.remove += to_remove.len() as u64;
            }
        }
        true
    }

    fn bring_in(&mut self, player: u32, view: &mut View, i: u32, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        if let Some(v) = self.announce(player, view.reads, i, h, out) {
            view.visible.push(v);
        }
    }

    /// Son `Create`, avec sa dernière pose et tous ses états encore valides.
    fn announce(&mut self, player: u32, reads: u8, i: u32, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) -> Option<Visible> {
        let f = self.records.get(i as usize)?.as_ref()?;
        let pose = f.pose?;
        out.push((
            player,
            EntityMessage::Create {
                netid: f.netid,
                epoch: f.epoch,
                kind: f.kind,
                model: f.model,
                owner: f.owner,
                instance: f.instance,
                slot: NO_SLOT,
                pose,
            },
        ));
        if reads >= READS_SCRIPTS && let Some(s) = self.scripts.get(&f.netid) {
            out.push((player, EntityMessage::Scripted { netid: f.netid, resource: s.resource }));
        }
        if let Some(&alpha) = self.vehicle_opacities.get(&f.netid) {
            out.push((player, EntityMessage::Opacity { entity: f.netid, alpha }));
        }
        if reads >= macca_sync::READS_FROZEN && self.vehicles_frozen.contains(&f.netid) {
            out.push((player, EntityMessage::Frozen { entity: f.netid, on: true }));
        }
        if let Some(&look) = self.vehicle_looks.get(&f.netid) {
            out.push((player, EntityMessage::VehicleLook { vehicle: f.netid, look }));
        }
        if let Some(&wear) = self.vehicle_wears.get(&f.netid) {
            out.push((player, EntityMessage::VehicleWear { vehicle: f.netid, wear }));
        }
        if reads >= macca_sync::READS_PARTS && let Some(&parts) = self.vehicle_parts.get(&f.netid) {
            out.push((player, EntityMessage::VehicleParts { vehicle: f.netid, parts }));
        }
        out.extend(self.shown.get(&f.netid).into_iter().flatten().filter(|m| read_by(m, reads)).map(|&m| (player, Self::carry_for(m, reads))));
        if let Some(active) = self.actions.get(&f.netid) {
            active.replay(player, reads, f.netid, h.us / 1000, out);
        }
        self.counters.create += 1;
        Some(Visible { netid: f.netid, kind: f.kind, owner: f.owner, sent_version: f.version, send_tick: h.tick, sent_body: None, body_tick: 0, body_near: false })
    }

    /// Les visibles détruits, réemployés, changés d'instance ou passés à lui : retirés sans attendre sa zone.
    fn forget_gone(&mut self, player: u32, view: &mut View, out: &mut Vec<(u32, EntityMessage)>) {
        let mirrors = &self.mirrors;
        let mut removed = 0;
        view.visible.retain(|v| {
            let present = live_mirror(mirrors, v.netid)
                .is_some_and(|p| p.instance == view.instance && p.owner != player && (p.area == 0 || p.area == view.source));
            if !present {
                out.push((player, EntityMessage::Remove { netid: v.netid }));
                removed += 1;
            }
            present
        });
        self.counters.remove += removed;
        if removed != 0 {
            view.index_visible();
        }
    }

    /// `reserve` : les octets que la foule laisse aux corps des joueurs ([`World::choose_bodies`]).
    fn relay_to(&mut self, player: u32, view: &mut View, h: TickTime, lane: &dyn FastLane, reserve: usize) {
        let held = std::mem::take(&mut view.vehicle_hold);
        if view.visible.is_empty() {
            if !view.advertised && view.reads >= macca_sync::READS_SCENE
                && lane.credit(player).saturating_sub(lane.batch_overhead()) >= BATCH_HEADER_SIZE
            {
                if lane.send(player, &self.batch_header).is_ok() {
                    view.advertised = true;
                    self.counters.batches_sent += 1;
                    self.counters.bytes_sent += BATCH_HEADER_SIZE as u64;
                } else {
                    self.counters.sends_refused += 1;
                }
            }
            return;
        }
        let Some(c) = self.center(view) else { return };
        // Le genre consomme le crédit à chaque datagramme. Le premier
        // est réservé ici et les suivants à chaque fermeture de lot.
        let overhead = lane.batch_overhead();
        let credit = lane.credit(player).saturating_sub(overhead);
        let max_batch = batch_max_size(lane, player);
        // La pose compacte des personnages pour qui la lit.
        let compact = view.reads >= VERSION_COMPACT;
        let ped_size = if compact { COMPACT_PED_SIZE } else { PED_SIZE };
        if credit < BATCH_HEADER_SIZE + ped_size || max_batch < BATCH_HEADER_SIZE + ped_size {
            return;
        }

        // Les poses dues : plus neuves que la dernière envoyée, et leur pas selon la distance écoulé.
        let (close2, medium2) = (self.r.near_m * self.r.near_m, self.r.mid_m * self.r.mid_m);
        self.outbox.clear();
        for (k, v) in view.visible.iter().enumerate() {
            let Some(p) = live_mirror(&self.mirrors, v.netid) else { continue };
            if !p.with_pose || p.version <= v.sent_version {
                continue;
            }
            let d2 = distance2(c, p.position);
            let step = if d2 <= close2 {
                1
            } else if d2 <= medium2 {
                self.r.mid_step
            } else {
                self.r.far_step
            };
            let gap = h.tick.saturating_sub(v.send_tick);
            if gap >= step {
                // Retard en 64es de pas. Un joueur ou sa voiture compte triple en concurrence
                // avec la population. Un passant qui attend peut toujours reprendre la tête.
                let occupied = p.kind == KIND_VEHICLE && self.marks[v.netid.index as usize] == self.pass;
                let weight = if p.player || occupied { 3 } else { 1 };
                self.outbox.push((gap * (64 * weight) / step, d2, k));
            }
        }
        if self.outbox.is_empty() || self.wait_for_car(view, h, credit.min(max_batch), ped_size) {
            return;
        }
        // Par priorité, puis la plus proche ; seules celles que le crédit laisse passer sont triées.
        let order = |a: &(u64, f32, usize), b: &(u64, f32, usize)| b.0.cmp(&a.0).then(a.1.total_cmp(&b.1));
        let fit = credit / ped_size + 1;
        if self.outbox.len() > fit {
            self.outbox.select_nth_unstable_by(fit, order);
            self.outbox[..fit].sort_unstable_by(order);
        } else {
            self.outbox.sort_unstable_by(order);
        }

        // Si chaque recharge paie juste un personnage, la voiture la plus en retard risque
        // de ne jamais partir. Laisser le solde grossir uniquement tant que la voie le reporte.
        let first = &view.visible[self.outbox[0].2];
        if first.kind == KIND_VEHICLE && credit < BATCH_HEADER_SIZE + VEHICLE_SIZE
        {
            let short = self.compact[first.netid.index as usize].vehicle_prefix(view.reads).is_some();
            let need = BATCH_HEADER_SIZE + if short { COMPACT_VEHICLE_SIZE } else { VEHICLE_SIZE };
            if credit < need && max_batch >= need {
                view.vehicle_hold = credit as u8;
                if credit > usize::from(held) {
                    return;
                }
            }
        }

        // Des lots de `max_batch` octets au plus, tous dans le crédit ; les poses déjà écrites sont copiées.
        self.batch.clear();
        self.batch.extend_from_slice(&self.batch_header);
        self.batch[0] = if compact { VERSION_COMPACT } else { VERSION };
        self.members.clear();
        let mut remaining = credit;
        for n in 0..self.outbox.len() {
            let k = self.outbox[n].2;
            let i = view.visible[k].netid.index as usize;
            let kind = self.mirrors[i].kind;
            let prefix = self.compact[i].vehicle_prefix(view.reads);
            let t = if kind == KIND_PED { ped_size } else if prefix.is_some() { COMPACT_VEHICLE_SIZE } else { VEHICLE_SIZE };
            if BATCH_HEADER_SIZE + t > max_batch {
                // Un véhicule trop grand pour ce datagramme : un personnage passera peut-être.
                continue;
            }
            if self.batch.len() + t > max_batch {
                match self.send_batch(player, view, h, lane) {
                    Some(bytes) => remaining = remaining.saturating_sub(bytes).saturating_sub(overhead),
                    None => return,
                }
            }
            // La foule laisse leur part aux corps des joueurs.
            let crowd = !self.mirrors[i].player && !(kind == KIND_VEHICLE && self.marks[i] == self.pass);
            if self.batch.len() + t + if crowd { reserve } else { 0 } > remaining {
                // Elle ne tient plus : une plus petite, peut-être.
                continue;
            }
            if compact && let CompactPose::Ped { ordinary, speed } = &self.compact[i] {
                let start = self.batch.len();
                self.batch.extend_from_slice(ordinary);
                if view.reads >= READS_SCENE {
                    speed.apply(&mut self.batch[start..]);
                }
            } else if let Some(prefix) = prefix {
                write_compact_vehicle(&mut self.batch, prefix, &self.bytes[i]);
            } else {
                self.batch.extend_from_slice(&self.bytes[i][..t]);
            }
            self.members.push(k);
        }
        if !self.members.is_empty() {
            self.send_batch(player, view, h, lane);
        }
    }

    /// Si seuls les autres passagers stables de la même voiture attendent,
    /// essayer de les grouper avec elle. La voiture vient de partir au battement
    /// précédent. Sans nouvelle pose à relayer, ce test sera faux au suivant.
    fn wait_for_car(&self, view: &View, h: TickTime, room: usize, ped_size: usize) -> bool {
        let Some((car, 0..)) = view.seat else { return false };
        // En cas de petit crédit, ne pas créer de concurrence avec le pilote et sa voiture.
        if self.r.hz < 60 || self.riders.is_empty()
            || BATCH_HEADER_SIZE + VEHICLE_SIZE + (1 + self.outbox.len()) * ped_size > room
            || !matches!(self.riders.get(&view.ped), Some(Rider::Steady(id)) if *id == car)
        {
            return false;
        }
        self.outbox.iter().all(|&(_, _, k)| {
            let v = &view.visible[k];
            v.sent_version != 0 && h.tick.saturating_sub(v.send_tick) <= 2
                && matches!(self.riders.get(&v.netid), Some(Rider::Steady(id)) if *id == car)
        }) && view.visible.iter().any(|v| v.netid == car && h.tick.saturating_sub(v.send_tick) == 1)
    }

    /// Rend les octets envoyés ; `None` si la voie refuse le lot, et plus rien ne part ce battement.
    fn send_batch(&mut self, player: u32, view: &mut View, h: TickTime, lane: &dyn FastLane) -> Option<usize> {
        // L'octet 1 de l'en-tête : le nombre de poses, au plus 24 dans un lot.
        self.batch[1] = self.members.len() as u8;
        let sent_one = lane.send(player, &self.batch).is_ok();
        let bytes = self.batch.len();
        if sent_one {
            view.advertised = true;
            for &k in &self.members {
                let v = &mut view.visible[k];
                if let Some(p) = live_mirror(&self.mirrors, v.netid) {
                    v.sent_version = p.version;
                    v.send_tick = h.tick;
                }
            }
            self.counters.batches_sent += 1;
            self.counters.poses_sent += self.members.len() as u64;
            self.counters.bytes_sent += bytes as u64;
        } else {
            self.counters.sends_refused += 1;
        }
        self.batch.truncate(BATCH_HEADER_SIZE);
        self.members.clear();
        sent_one.then_some(bytes)
    }

    // -----------------------------------------------------------------------------------------------------------
    // La publication.

    fn driver_sample(&self, player: u32, view: &View) -> Option<DriverSample> {
        let (vehicle, -1) = view.seat? else { return None };
        let car = self.record(vehicle)?;
        if car.kind != KIND_VEHICLE || car.owner != player || car.instance != view.instance {
            return None;
        }
        if view.life_us.is_some_and(|start| car.time_us < start) {
            return None;
        }
        // La création et le transfert conservent une pose de départ sans séquence acceptée.
        let sequence = car.sequence?;
        let Pose::Vehicle(pose) = car.pose? else { return None };
        if view.before_driving == Some((car.epoch, sequence)) || !pose.position.iter().all(|x| x.is_finite()) {
            return None;
        }
        Some(DriverSample { vehicle, position: pose.position, time_us: car.time_us, epoch: car.epoch, sequence, instance: car.instance })
    }

    /// La dernière pose acceptée de chaque entité, et les compteurs.
    pub fn publish(&self, h: TickTime) -> Snapshot {
        let entities = self
            .records
            .iter()
            .map(|f| {
                let f = f.as_ref()?;
                // Le cap d'un véhicule : l'angle autour de la verticale (le troisième, dans l'ordre 2), en radians.
                let (position, heading_degrees) = match f.pose? {
                    Pose::Ped(p) => (p.position, heading_to_radians(p.heading).to_degrees()),
                    Pose::Vehicle(v) => (v.position, angle_to_radians(v.rotation[2]).to_degrees().rem_euclid(360.0)),
                };
                Some(Summary { generation: f.netid.generation, position, heading_degrees, owner: f.owner, instance: f.instance })
            })
            .collect();
        let mut characters = Vec::with_capacity(self.players.len());
        let mut drivers = Vec::new();
        for (&player, view) in &self.players {
            let Some(ped) = self.record(view.ped) else { continue };
            if ped.kind != KIND_PED || ped.owner != player || ped.instance != view.instance {
                continue;
            }
            if let (Some(Pose::Ped(p)), Some(sequence)) = (ped.pose.as_ref(), ped.sequence)
                && p.position.iter().all(|x| x.is_finite())
            {
                let sample = PlayerSample { position: p.position, time_us: ped.time_us, epoch: ped.epoch, sequence,
                    instance: ped.instance, alive: !dead(ped.pose.as_ref()) };
                characters.push((player, view.ped, sample));
            }
            if !dead(ped.pose.as_ref()) && let Some(sample) = self.driver_sample(player, view) {
                drivers.push((player, view.ped, sample));
            }
        }
        let players = self.players.values().filter_map(|view| view.seat.map(|(vehicle, seat)| (view.ped, vehicle, seat)));
        let seats = players.chain(self.npc_seats.iter().map(|(&(vehicle, seat), &ped)| (ped, vehicle, seat))).collect();
        Snapshot { tick: h.tick, entities, characters, drivers, seats, counters: self.counters.clone(), players: self.players.len(), ..Snapshot::default() }
    }
}
