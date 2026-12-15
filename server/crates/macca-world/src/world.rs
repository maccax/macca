//! Le registre des entités, l'acceptation des poses, les zones d'intérêt et le relais. Sans fil ni horloge :
//! [`crate::worker`] le fait battre, les essais et le banc le conduisent à la main.

use std::collections::{BTreeMap, HashMap};

use macca_sync::{
    BODY_SIZE, Body, Clip, DOOR_BROKEN, Frame, Hands, Held, loose, NO_SLOT, WeaponBuild, VERSION_BODY, read_bodies, write_bodies, PedPose, Header, KIND_PED, KIND_VEHICLE, BATCH_MAX, EntityMessage, NetId, Pieces, Pose, VehicleLook, VehiclePose, VehicleWear, BATCH_HEADER_SIZE,
    PED_SIZE, VEHICLE_SIZE, FastLane, angle_to_radians, heading_to_radians, write_batch, read_batch, CompactPed,
    COMPACT_PED_SIZE, VERSION, VERSION_COMPACT, same_state,
};

/// Un personnage immobile (le même état au centimètre près, l'heure mise à part) n'est relayé qu'une fois par
/// seconde : ce renvoi répare seul une pose perdue (docs/sync-work.md, étape 3.3).
const STILL_REFRESH_US: u64 = 1_000_000;

use crate::grid::{Cell, Grid};
use crate::alert_log::{AlertLog, Reason};
use crate::ids::{GENERATION_MAX, INDEX_MAX};
use crate::settings::{Settings, SpeedCheck};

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
    /// Une arme de ce joueur, telle qu'elle est montée (son `EntityMessage::Weapon`).
    Weapon { player: u32, bone: u32, build: WeaponBuild },
    /// Un coup porté par ce joueur au personnage `target` (son `EntityMessage::Hit`).
    Hit { player: u32, target: NetId, damage: u16, weapon: u32 },
    /// Un geste ponctuel de ce joueur (son `EntityMessage::Act`), redit aux autres.
    Act { player: u32, act: u8 },
    /// L'animation de script de ce joueur (son `EntityMessage::Clip`), redite à ceux qui le voient.
    Clip { player: u32, clip: Clip },
    /// Une entité de la population de ce joueur, déjà numérotée : créée à son nom, il reçoit `Spawned`.
    Spawn { player: u32, token: u32, netid: NetId, kind: u8, model: u64, pose: Pose },
    /// La place d'un personnage de la population d'un joueur (−3 : à pied), redite aux autres.
    NpcSeat { ped: NetId, vehicle: NetId, seat: i8 },
    /// La tenue et l'arme d'un personnage de la population d'un joueur, redites aux autres.
    NpcLook { ped: NetId, outfit: u32, weapon: u32 },
    /// Le point que vise ce joueur (son `EntityMessage::Aim`), redit à ceux qui le voient.
    Aim { player: u32, point: [f32; 3] },
    /// Un coup de mêlée de ce joueur (son `EntityMessage::Strike`), redit à ceux qui le voient.
    Strike { player: u32, target: NetId, key: u32 },
    /// Ce joueur commence à monter dans un véhicule (son `EntityMessage::Board`), redit à ceux qui le voient.
    Board { player: u32, vehicle: NetId, seat: i8 },
    /// L'apparence d'un véhicule que ce joueur simule (son `EntityMessage::VehicleLook`).
    VehicleLook { player: u32, vehicle: NetId, look: VehicleLook },
    /// Son état (son `EntityMessage::VehicleWear`).
    VehicleWear { player: u32, vehicle: NetId, wear: VehicleWear },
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
        | Command::Flight { player, .. }
        | Command::Loose { player, .. }
        | Command::Dropped { player, .. }
        | Command::Speech { player, .. }
        | Command::Aboard { player, .. }
        | Command::Hands { player, .. }
        | Command::Aim { player, .. }
        | Command::Act { player, .. }
        | Command::Clip { player, .. }
        | Command::Strike { player, .. }
        | Command::Look { player, .. }
        | Command::Held { player, .. }
        | Command::Weapon { player, .. }
        | Command::Clothes { player, .. }
        | Command::PedModel { player, .. } => Some(player),
        _ => None,
    }
}

/// Ce que fait le joueur du miroir (essais) quand un autre fait `c`.
fn mirrored(c: &Command, (robot, offset): (u32, [f32; 3])) -> Option<Command> {
    let other = |player: u32| player != robot;
    Some(match *c {
        Command::Aim { player, point } if other(player) => Command::Aim { player: robot, point: [0, 1, 2].map(|i| point[i] + offset[i]) },
        Command::Act { player, act } if other(player) => Command::Act { player: robot, act },
        Command::Clip { player, clip } if other(player) => Command::Clip { player: robot, clip },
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
        Command::Held { player, held } if other(player) => Command::Held { player: robot, held },
        Command::Weapon { player, bone, build } if other(player) => Command::Weapon { player: robot, bone, build },
        Command::Clothes { player, pieces } if other(player) => Command::Clothes { player: robot, pieces },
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
const CLAIM_US: u64 = 9_000_000;
const CLAIM_AWAY_M: f32 = 8.0;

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
/// Une pose du corps plus vieille que la dernière de moins que ça l'a suivie en route ; de plus : son horloge a été remise.
const BODY_RESTART_MS: u32 = 2000;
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
    /// Trop vieille.
    Stale,
    /// Hors du monde : plus loin que [`WORLD_LIMIT_M`] du centre, ou hors de [`WORLD_FLOOR_M`] à [`WORLD_CEILING_M`].
    OutOfWorld,
    /// Une vitesse déclarée qu'aucun véhicule n'atteint ([`IMPOSSIBLE_SPEED`]).
    ImpossibleSpeed,
    /// Plus vite que le plafond, ou un saut, avec `sync_speedCheck correct` (sinon notée et acceptée).
    TooFast,
}

const ERROR_COUNT: usize = 13;

/// Les limites du monde, larges : seul l'impossible est écarté (le point 6 de docs/server-work.md ; la carte de
/// Le monde du jeu tient dans quelques kilomètres autour du centre).
pub const WORLD_LIMIT_M: f32 = 50_000.0;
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
    /// L'heure de la dernière montée de `version`, en µs de la session.
    relayed_us: u64,
}

/// Ce qu'un joueur voit.
struct View {
    instance: u32,
    ped: NetId,
    visible: Vec<Visible>,
    /// À refaire au prochain battement : arrivée, première pose, instance, reprise.
    zone_due: bool,
    /// Sinon, le battement où la refaire : une échéance, pas un modulo, qu'un battement sauté ne fait pas rater.
    next_zone: u64,
    /// La plus haute version de lot qu'il annonce lire (ses propres lots) ; 0 : un programme d'avant.
    reads: u8,
    /// Sa place dans un véhicule (−1 : il le conduit) ; `None` : à pied.
    seat: Option<(NetId, i8)>,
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
    /// Les octets de corps qu'il peut encore recevoir.
    body_credit: f32,
}

/// La place d'un personnage ; à pied : −3, sans véhicule.
fn seat_message(ped: NetId, seat: Option<(NetId, i8)>) -> EntityMessage {
    match seat {
        Some((vehicle, seat)) => EntityMessage::Seat { ped, vehicle, seat },
        None => EntityMessage::Seat { ped, vehicle: NetId::NONE, seat: -3 },
    }
}

/// Les portes arrachées se disent aux nouveaux venus toutes les DOORS_TOLD_S.
const DOORS_TOLD_S: u64 = 5;
/// Au plus tant d'états gardés par personnage : sa place, sa tenue, ses vêtements, ses objets, ses armes.
const SHOWN_MAX: usize = 16;

/// L'état d'un personnage qui n'a rien de spécial : à pied, les mains vides, sans rien porter. Celui de sa naissance.
fn is_plain(m: &EntityMessage) -> bool {
    match m {
        EntityMessage::Seat { vehicle, .. } | EntityMessage::Aboard { vehicle, .. } => vehicle.is_none(),
        EntityMessage::Look { outfit, weapon, .. } => (*outfit, *weapon) == (0, 0),
        EntityMessage::Clothes { pieces, .. } => pieces.as_slice().is_empty(),
        EntityMessage::Held { held, .. } => held.as_slice().is_empty(),
        EntityMessage::Weapon { build, .. } => build.weapon == 0,
        _ => false,
    }
}

/// Le même état d'un personnage : la nouvelle valeur remplace l'ancienne.
fn same_subject(a: &EntityMessage, b: &EntityMessage) -> bool {
    match (a, b) {
        (EntityMessage::Weapon { bone: a, .. }, EntityMessage::Weapon { bone: b, .. }) => a == b,
        _ => std::mem::discriminant(a) == std::mem::discriminant(b),
    }
}

/// Une entité visible d'un joueur, et ce qu'il en a reçu.
#[derive(Clone, Copy, Debug)]
struct Visible {
    netid: NetId,
    kind: u8,
    /// La version de la dernière pose envoyée (celle du `Create` au départ).
    sent_version: u64,
    /// Le battement de cet envoi.
    send_tick: u64,
    /// L'heure (ms) du dernier corps envoyé, et son battement.
    sent_body: Option<u32>,
    body_tick: u64,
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
}

/// Publié à chaque battement pour le fil des scripts.
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub tick: u64,
    /// Par index d'entité : son résumé, si elle a une pose.
    entities: Vec<Option<Summary>>,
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
    position: [f32; 3],
    version: u64,
}

/// Le miroir de ce NetId, s'il vit.
fn live_mirror(mirrors: &[Mirror], id: NetId) -> Option<&Mirror> {
    mirrors.get(id.index as usize).filter(|p| p.generation == id.generation && p.generation != 0)
}

/// Celle du datagramme du chemin vers ce joueur, jamais plus que `BATCH_MAX`.
fn batch_max_size(lane: &dyn FastLane, player: u32) -> usize {
    lane.batch_max(player).min(BATCH_MAX)
}

fn size_of_kind(kind: u8, compact: bool) -> usize {
    match (kind == KIND_PED, compact) {
        (true, true) => COMPACT_PED_SIZE,
        (true, false) => PED_SIZE,
        (false, _) => VEHICLE_SIZE,
    }
}

pub struct World {
    r: Settings,
    /// Par index.
    records: Vec<Option<Record>>,
    /// Par index, le miroir serré des fiches.
    mirrors: Vec<Mirror>,
    /// Par index, la dernière pose acceptée déjà au format figé : le relais ne fait que la copier.
    bytes: Vec<[u8; VEHICLE_SIZE]>,
    /// Par index, celle d'un personnage au format compact, pour les joueurs qui le lisent.
    compact: Vec<[u8; COMPACT_PED_SIZE]>,
    grid: Grid,
    players: BTreeMap<u32, View>,
    /// La dernière pose du corps de chaque joueur qui l'envoie.
    bodies: HashMap<NetId, Body>,
    /// Les portes arrachées : par qui, et quand (µs).
    broken_doors: HashMap<u64, (NetId, u64)>,
    /// Les objets du décor déplacés, par clé : l'objet, le joueur qui l'a touché en dernier et son personnage, l'heure.
    loose: HashMap<u64, (Loose, u32, NetId, u64)>,
    /// Parmi eux, les armes tombées.
    dropped: HashMap<u64, WeaponBuild>,
    /// La dernière version donnée à une pose acceptée.
    version: u64,
    /// Par index : la dernière passe de zone qui l'a vue visible.
    marks: Vec<u64>,
    pass: u64,
    alert_log: AlertLog,
    pub counters: Counters,
    // Des tampons gardés d'un battement à l'autre.
    candidates: Vec<(f32, u32, u8)>,
    ranking: Vec<(f32, bool, usize)>,
    to_remove: Vec<NetId>,
    outbox: Vec<(u64, f32, usize)>,
    /// Le lot en cours, en-tête compris, et les visibles qu'il porte.
    batch: Vec<u8>,
    members: Vec<usize>,
    /// L'en-tête des lots de ce battement.
    batch_header: [u8; BATCH_HEADER_SIZE],
    buffer: Vec<u8>,
    /// Le battement où les portes arrachées ont été dites.
    doors_told: u64,
    /// Ce qui dure d'un personnage (sa place, sa tenue, ce qu'il porte) : dit à qui le voit à chaque changement, et avec son `Create`.
    shown: HashMap<NetId, Vec<EntityMessage>>,
    /// Par tireur : la seconde en cours et ses coups transmis.
    hit_rate: HashMap<u32, (u64, u32)>,
    claims: Vec<Claim>,
    /// L'apparence des véhicules, dite avec leur `Create`.
    vehicle_looks: HashMap<NetId, VehicleLook>,
    vehicle_wears: HashMap<NetId, VehicleWear>,
    /// Le dernier à avoir simulé chaque véhicule garé.
    last_drivers: HashMap<NetId, u32>,
    /// Essais : la voiture d'un joueur du miroir, par celle qu'elle copie.
    mirror_cars: HashMap<(u32, NetId), NetId>,
    mirror_next: u32,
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
    let gap = i64::from(e.tick) - h.tick as i64;
    h.start_us as i64 + gap * 1_000_000 / i64::from(hz.max(1)) + i64::from(e.offset_us)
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

impl World {
    pub fn new(r: Settings) -> World {
        World {
            doors_told: 0,
            hit_rate: HashMap::new(),
            shown: HashMap::new(),
            claims: Vec::new(),
            vehicle_looks: HashMap::new(),
            vehicle_wears: HashMap::new(),
            last_drivers: HashMap::new(),
            mirror_cars: HashMap::new(),
            mirror_next: 0,
            grid: Grid::new(r.cell_m),
            alert_log: AlertLog::new(r.log_period_us),
            r,
            records: Vec::new(),
            mirrors: Vec::new(),
            bytes: Vec::new(),
            compact: Vec::new(),
            players: BTreeMap::new(),
            bodies: HashMap::new(),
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
        let Pose::Ped(p) = pose else { return true };
        self.buffer.clear();
        CompactPed::from_pose(p).write(&mut self.buffer);
        let Ok(new) = <[u8; COMPACT_PED_SIZE]>::try_from(&self.buffer[..]) else { return true };
        let changed = !same_state(&self.compact[i], &new);
        self.compact[i] = new;
        changed
    }

    pub fn settings(&self) -> &Settings {
        &self.r
    }

    /// Si elle vit.
    pub fn record(&self, id: NetId) -> Option<&Record> {
        alive(&self.records, id)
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
                    self.destroy(old.ped);
                }
                self.create(ped, KIND_PED, model, player, instance, None, h);
                self.shown.insert(ped, vec![EntityMessage::Player { ped, player }]);
                let view = View {
                    instance,
                    ped,
                    visible: Vec::new(),
                    zone_due: true,
                    next_zone: 0,
                    reads: 0,
                    seat: None,
                    doors_told: false,
                    blasts: (0, 0),
                    panes: (0, 0),
                    loose: (0, 0),
                    lines: (0, 0),
                    body_credit: 0.0,
                };
                self.players.insert(player, view);
            }
            Command::Departure { player } => {
                if let Some(view) = self.players.remove(&player) {
                    self.destroy(view.ped);
                }
                self.hit_rate.remove(&player);
                // Ce qu'il avait en main part avec lui.
                let held: Vec<u64> = self.loose.iter().filter(|(_, l)| l.1 == player && matches!(l.0.state, loose::HELD | loose::MOVING)).map(|(&k, _)| k).collect();
                for key in held {
                    self.end_loose(key, loose::GONE, h, out);
                }
                // Les véhicules qu'il a créés, le fil des scripts les détruit (`Destroy`, avant ce départ) ; celui
                // d'un autre qu'il conduisait reste, garé.
                let owned: Vec<NetId> =
                    self.records.iter().flatten().filter(|f| f.owner == player && f.kind == KIND_VEHICLE).map(|f| f.netid).collect();
                for v in owned {
                    self.set_owner(v, 0);
                }
                self.alert_log.forget(player);
            }
            Command::Create { netid, kind, model, owner, instance, pose } => {
                self.create(netid, kind, model, owner, instance, pose, h)
            }
            Command::Destroy { netid } => self.destroy(netid),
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
            Command::Hit { player, target, damage, weapon } => self.hit(player, target, damage, weapon, h, out),
            Command::Spawn { player, token, netid, kind, model, pose } => {
                let Some(instance) = self.players.get(&player).map(|v| v.instance) else { return };
                self.create(netid, kind, model, player, instance, Some(pose), h);
                out.push((player, EntityMessage::Spawned { token, netid, epoch: 1 }));
            }
            Command::NpcSeat { ped, vehicle, seat } => {
                if alive(&self.records, ped).is_some() {
                    self.show(ped, seat_message(ped, (seat != -3 && !vehicle.is_none()).then_some((vehicle, seat))), out);
                }
            }
            Command::NpcLook { ped, outfit, weapon } => {
                if alive(&self.records, ped).is_some() {
                    self.show(ped, EntityMessage::Look { ped, outfit, weapon }, out);
                }
            }
            Command::Aim { player, point } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
                let m = EntityMessage::Aim { ped, point };
                self.tell_viewers(ped, m, out);
            }
            Command::Strike { player, target, key } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
                let m = EntityMessage::Strike { ped, target, key };
                self.tell_viewers(ped, m, out);
            }
            Command::Board { player, vehicle, seat } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
                // La place d'un autre, là où elle ne se prend pas : il n'en saura rien.
                if !self.r.carjack && self.occupant(vehicle, seat, player).is_some() {
                    return;
                }
                let m = EntityMessage::Board { ped, vehicle, seat };
                self.tell_viewers(ped, m, out);
            }
            Command::VehicleLook { player, vehicle, look } => {
                if self.drives(player, vehicle) && self.vehicle_looks.insert(vehicle, look) != Some(look) {
                    self.tell_viewers(vehicle, EntityMessage::VehicleLook { vehicle, look }, out);
                }
            }
            Command::VehicleWear { player, vehicle, wear } => {
                if self.drives(player, vehicle) && self.vehicle_wears.insert(vehicle, wear) != Some(wear) {
                    self.tell_viewers(vehicle, EntityMessage::VehicleWear { vehicle, wear }, out);
                }
            }
            Command::Clip { player, clip } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
                self.tell_viewers(ped, EntityMessage::Clip { ped, clip }, out);
            }
            Command::Act { player, act } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
                let m = EntityMessage::Act { ped, act };
                self.tell_viewers(ped, m, out);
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
                if !vehicle.is_none() && alive(&self.records, vehicle).is_none_or(|f| f.kind != KIND_VEHICLE) {
                    return;
                }
                let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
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
                if self.r.speech && view.lines.1 <= LINES_PER_SECOND {
                    self.tell_viewers(ped, EntityMessage::Speech { ped, voice, line, take }, out);
                }
            }
            Command::Door { player, door, time_ms, ratio } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
                if !self.r.doors {
                    return;
                }
                if ratio == DOOR_BROKEN {
                    // Au-delà, la plus vieille est oubliée : elle l'est aussi d'elle-même au bout de DOOR_BROKEN_US.
                    if self.broken_doors.len() >= DOORS_MAX
                        && let Some(old) = self.broken_doors.iter().min_by_key(|(_, (_, at))| *at).map(|(&k, _)| k)
                    {
                        self.broken_doors.remove(&old);
                    }
                    self.broken_doors.insert(door, (ped, h.us));
                }
                self.tell_viewers(ped, EntityMessage::Door { ped, door, time_ms, ratio }, out);
            }
            Command::Hands { player, hands } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
                let Some(at) = live_mirror(&self.mirrors, ped).map(|p| p.position) else { return };
                let m = EntityMessage::Hands { ped, hands };
                // Une arme se voit d'aussi loin que le corps copié ; des doigts, non.
                let reach = if hands.grips.iter().any(Option::is_some) { self.r.body_m } else { self.r.body_m.min(HANDS_M) };
                let near = |v: &View| self.center(v).is_some_and(|c| distance2(c, at) <= reach * reach) && v.visible.iter().any(|x| x.netid == ped);
                out.extend(self.players.iter().filter(|(_, v)| near(v)).map(|(&p, _)| (p, m)));
            }
            Command::Held { player, held } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped).filter(|_| self.r.held_objects) else { return };
                self.show(ped, EntityMessage::Held { ped, held }, out);
            }
            Command::Weapon { player, bone, build } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped).filter(|_| self.r.weapon_parts) else { return };
                self.show(ped, EntityMessage::Weapon { ped, bone, build }, out);
            }
            Command::Clothes { player, pieces } => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
                self.show(ped, EntityMessage::Clothes { ped, pieces }, out);
            }
            Command::Resume { player } => {
                // Sa liste, la voie fiable la lui a gardée : seules les dernières poses repartent (`macca-net` les a
                // oubliées). Vidée, elle recréait tous ses voisins et figeait ceux de 150 à 180 m.
                if let Some(view) = self.players.get_mut(&player) {
                    for v in &mut view.visible {
                        (v.sent_version, v.send_tick) = (0, 0);
                    }
                    view.zone_due = true;
                    if let Some(f) = alive(&self.records, view.ped) {
                        out.push((player, EntityMessage::Welcome { netid: f.netid, epoch: f.epoch }));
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
        self.claims.retain(|c| c.player != player);
        // La place d'un autre : celui qui y est décide. Sorti chez lui, il le dira et elle sera donnée ([`World::settle_claims`]).
        if seat != -3 && pose.is_none() && self.occupant(vehicle, seat, player).is_some() {
            let place = |id: NetId| live_mirror(&self.mirrors, id).filter(|m| m.with_pose).map(|m| m.position);
            let near = place(ped).zip(place(vehicle)).is_some_and(|(a, b)| distance2(a, b) <= CLAIM_REACH_M * CLAIM_REACH_M);
            if self.r.carjack && near {
                self.claims.push(Claim { player, vehicle, seat, since_us: h.us, at: place(vehicle).unwrap_or_default() });
            } else {
                out.push((player, EntityMessage::Seat { ped, vehicle, seat: -3 }));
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
            self.set_owner(old, 0);
        }
        if !on_foot && seat == -1 && let Some(epoch) = self.set_owner(vehicle, player) {
            out.push((player, EntityMessage::Driving { vehicle, epoch }));
        }
        let now = (!on_foot).then_some((vehicle, seat));
        if let Some(view) = self.players.get_mut(&player) {
            view.seat = now;
        }
        if now != before {
            self.show(ped, seat_message(ped, now), out);
        }
    }

    /// Ce joueur simule ce véhicule, ou vient de le quitter et personne ne l'a repris (sa portière se referme après lui).
    fn drives(&self, player: u32, vehicle: NetId) -> bool {
        let last = || self.last_drivers.get(&vehicle) == Some(&player);
        alive(&self.records, vehicle).is_some_and(|f| f.kind == KIND_VEHICLE && (f.owner == player || (f.owner == 0 && last())))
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
        let kept = self.shown.entry(ped).or_default();
        match kept.iter().position(|had| same_subject(had, &m)) {
            Some(i) if kept[i] == m => return,
            Some(i) if is_plain(&m) => drop(kept.swap_remove(i)),
            Some(i) => kept[i] = m,
            None if is_plain(&m) || kept.len() == SHOWN_MAX => return,
            None => kept.push(m),
        }
        self.tell_viewers(ped, m, out);
    }

    /// À ceux qui voient cette entité.
    fn tell_viewers(&self, netid: NetId, m: EntityMessage, out: &mut Vec<(u32, EntityMessage)>) {
        out.extend(self.players.iter().filter(|(_, v)| v.visible.iter().any(|x| x.netid == netid)).map(|(&p, _)| (p, m)));
    }

    /// Un coup au personnage d'un autre joueur, ou à un passant de sa population, transmis à celui-ci après contrôle :
    /// la même instance, à portée, dans les plafonds (`sync_playerDamage 0` : aucun coup entre joueurs).
    fn hit(&mut self, player: u32, target: NetId, damage: u16, weapon: u32, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(shooter) = self.players.get(&player).map(|v| v.ped) else { return };
        let victim = self.players.iter().find(|(_, v)| v.ped == target).map(|(&p, _)| p);
        if victim.is_some() && !self.r.player_damage {
            return;
        }
        let npc_owner = || alive(&self.records, target).filter(|f| f.kind == KIND_PED).map(|f| f.owner).filter(|o| self.players.contains_key(o));
        let Some(owner) = victim.or_else(npc_owner).filter(|&p| p != player) else { return };
        let (Some(a), Some(b)) = (alive(&self.records, shooter), alive(&self.records, target)) else { return };
        if a.instance != b.instance {
            return;
        }
        let (Some(pa), Some(pb)) = (a.pose.map(|p| p.position()), b.pose.map(|p| p.position())) else { return };
        if distance2(pa, pb) > HIT_RANGE_M * HIT_RANGE_M {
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
        out.push((owner, EntityMessage::Hit { ped: target, from: shooter, damage: damage.min(HIT_DAMAGE_MAX), weapon }));
    }

    /// Un nouveau propriétaire sous un nouveau mandat (ses poses d'avant ne valent plus) ; rend le mandat, s'il vit.
    /// Le joueur, autre que `except`, assis à cette place.
    fn occupant(&self, vehicle: NetId, seat: i8, except: u32) -> Option<u32> {
        self.players.iter().find(|&(&p, v)| p != except && v.seat == Some((vehicle, seat))).map(|(&p, _)| p)
    }

    /// Les places demandées à leur occupant : données dès qu'il n'y est plus ; refusées s'il résiste, ou s'il a démarré.
    fn settle_claims(&mut self, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        for c in std::mem::take(&mut self.claims) {
            let Some(ped) = self.players.get(&c.player).map(|v| v.ped) else { continue };
            if self.occupant(c.vehicle, c.seat, c.player).is_none() {
                self.drive(c.player, c.vehicle, 0, c.seat, None, h, out);
                continue;
            }
            let left = live_mirror(&self.mirrors, c.vehicle).is_none_or(|m| distance2(m.position, c.at) > CLAIM_AWAY_M * CLAIM_AWAY_M);
            if left || h.us >= c.since_us + CLAIM_US {
                out.push((c.player, EntityMessage::Seat { ped, vehicle: c.vehicle, seat: -3 }));
            } else {
                self.claims.push(c);
            }
        }
    }

    fn set_owner(&mut self, netid: NetId, owner: u32) -> Option<u32> {
        let f = self.records.get_mut(netid.index as usize)?.as_mut().filter(|f| f.netid == netid)?;
        if f.owner != owner {
            if owner == 0 {
                self.last_drivers.insert(netid, f.owner);
            }
            f.owner = owner;
            f.epoch = f.epoch.wrapping_add(1).max(1);
            f.sequence = None;
            self.mirrors[netid.index as usize].owner = owner;
            self.counters.ownership_changes += 1;
        }
        Some(f.epoch)
    }

    /// Une arme tombe : elle prend sa clé, et tous la voient.
    #[allow(clippy::too_many_arguments)]
    fn drop_weapon(&mut self, player: u32, key: u64, build: WeaponBuild, time_ms: u32, at: [f32; 3], h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(view) = self.players.get_mut(&player).filter(|_| self.r.dropped_weapons) else { return };
        let ped = view.ped;
        if too_many(&mut view.loose, h.us, LOOSE_PER_SECOND) || self.loose.contains_key(&key) || self.loose.len() >= LOOSE_MAX {
            return;
        }
        if live_mirror(&self.mirrors, ped).is_none_or(|p| distance2(p.position, at) > DROPPED_M * DROPPED_M) {
            return;
        }
        let object = Loose { model: u64::from(build.weapon), from: at, state: loose::MOVING, time_ms, at, turn: [0; 3] };
        self.loose.insert(key, (object, player, ped, h.us));
        self.dropped.insert(key, build);
        out.extend(self.players.keys().filter(|&&p| p != player).map(|&p| (p, EntityMessage::Dropped { ped, key, build, time_ms, at })));
    }

    /// Un joueur ramasse une arme tombée : le premier l'a ; le second l'apprend.
    fn take_weapon(&mut self, player: u32, key: u64, object: Loose, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
        let here = live_mirror(&self.mirrors, ped).map(|p| p.position);
        let near = |at: [f32; 3]| here.is_some_and(|p| distance2(p, at) <= DROPPED_HAND_M * DROPPED_HAND_M);
        if self.dropped.contains_key(&key) && self.loose.get(&key).is_some_and(|l| near(l.0.at)) {
            self.end_loose(key, loose::GONE, h, out);
            out.retain(|(p, m)| *p != player || !matches!(m, EntityMessage::Loose { key: k, state: loose::GONE, .. } if *k == key));
            self.loose.remove(&key);
            self.dropped.remove(&key);
        } else {
            out.push((player, Loose { state: loose::LOST, ..object }.message(ped, key)));
        }
    }

    /// Un objet du décor qu'un joueur prend, lâche ou pose : sa place d'origine et son modèle ne changent plus ensuite.
    fn move_loose(&mut self, player: u32, key: u64, mut object: Loose, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let weapon = self.dropped.contains_key(&key);
        if object.state == loose::TAKEN {
            return self.take_weapon(player, key, object, h, out);
        }
        let Some(view) = self.players.get_mut(&player).filter(|_| self.r.loose_objects || weapon) else { return };
        let ped = view.ped;
        if too_many(&mut view.loose, h.us, LOOSE_PER_SECOND) {
            return;
        }
        let Some(place) = live_mirror(&self.mirrors, ped).map(|p| p.position) else { return };
        let within = |p: [f32; 3], m: f32| distance2(place, p) <= m * m;
        match self.loose.get(&key) {
            Some((had, by, ..)) => {
                (object.model, object.from) = (had.model, had.from);
                // Lâché par celui qui le tient, pris par qui l'a sous la main.
                if object.state != loose::HELD && *by != player {
                    return;
                }
            }
            None if object.state != loose::HELD || !within(object.from, LOOSE_HAND_M) => return,
            None if self.loose.len() >= LOOSE_MAX => {
                let Some(oldest) = self.loose.iter().filter(|(_, l)| l.0.state != loose::HELD).min_by_key(|(_, l)| l.3).map(|(&k, _)| k) else { return };
                self.end_loose(oldest, loose::BACK, h, out);
            }
            None => {}
        }
        if object.state > loose::GONE || !within(object.at, if object.state == loose::HELD { LOOSE_HAND_M } else if weapon { DROPPED_M } else { LOOSE_THROWN_M }) {
            return;
        }
        self.loose.insert(key, (object, player, ped, h.us));
        if object.state == loose::MOVING {
            return self.tell_viewers(ped, object.message(ped, key), out);
        }
        out.extend(self.players.keys().filter(|&&p| p != player).map(|&p| (p, object.message(ped, key))));
    }

    /// Un objet déplacé disparaît ([`loose::GONE`]), ou revient à sa place ([`loose::BACK`]) et s'oublie.
    fn end_loose(&mut self, key: u64, state: u8, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some((object, _, ped, at)) = self.loose.get_mut(&key) else { return };
        (object.state, *at) = (state, h.us);
        let m = object.message(*ped, key);
        out.extend(self.players.keys().map(|&p| (p, m)));
        if state == loose::BACK {
            self.loose.remove(&key);
            self.dropped.remove(&key);
        }
    }

    /// Les portes arrachées et les objets déplacés avant eux, aux nouveaux venus.
    fn tell_broken_doors(&mut self, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        if h.tick < self.doors_told + DOORS_TOLD_S * u64::from(self.r.hz.max(1)) {
            return;
        }
        self.doors_told = h.tick;
        self.broken_doors.retain(|_, (_, at)| h.us < *at + DOOR_BROKEN_US);
        let over: Vec<u64> = self.loose.iter().filter(|(k, l)| l.0.state != loose::HELD && h.us >= l.3 + if self.dropped.contains_key(k) { DROPPED_US } else { LOOSE_US }).map(|(&k, _)| k).collect();
        for key in over {
            self.end_loose(key, loose::BACK, h, out);
        }
        for (&player, view) in &mut self.players {
            if !std::mem::replace(&mut view.doors_told, true) {
                out.extend(self.broken_doors.iter().map(|(&door, &(ped, _))| (player, EntityMessage::Door { ped, door, time_ms: 0, ratio: DOOR_BROKEN })));
                for (&key, (object, _, ped, _)) in &self.loose {
                    if let Some(&build) = self.dropped.get(&key) {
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
                view.zone_due = true;
                out.push((p, EntityMessage::Remove { netid: ped }));
            }
        }
    }

    // Chaque argument est un champ de la fiche.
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
            self.compact.resize(i + 1, [0; COMPACT_PED_SIZE]);
            self.marks.resize(i + 1, 0);
        }
        // Dans l'ordre des commandes, l'entité d'avant sur cet index est déjà détruite ; sinon, elle part.
        if let Some(c) = self.records[i].take().and_then(|a| a.cell) {
            self.grid.remove(c, netid.index);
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
            relayed_us: h.us,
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
    }

    /// Ceux qui la voient reçoivent leur `Remove` à leur prochain relais.
    fn destroy(&mut self, netid: NetId) {
        let Some(entry) = self.records.get_mut(netid.index as usize) else { return };
        if !entry.as_ref().is_some_and(|f| f.netid == netid) {
            return;
        }
        if let Some(c) = entry.take().and_then(|f| f.cell) {
            self.grid.remove(c, netid.index);
        }
        self.mirrors[netid.index as usize] = Mirror::default();
        self.shown.remove(&netid);
        self.vehicle_looks.remove(&netid);
        self.vehicle_wears.remove(&netid);
        self.last_drivers.remove(&netid);
        self.bodies.remove(&netid);
    }

    fn set_instance(&mut self, player: u32, instance: u32, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(view) = self.players.get_mut(&player) else { return };
        if view.instance == instance {
            return;
        }
        view.instance = instance;
        view.zone_due = true;
        for f in self.records.iter_mut().flatten().filter(|f| f.owner == player) {
            f.instance = instance;
            self.mirrors[f.netid.index as usize].instance = instance;
            f.epoch = f.epoch.wrapping_add(1).max(1);
            f.sequence = None;
            if let (Some(c), Some(p)) = (f.cell, f.pose) {
                self.grid.remove(c, f.netid.index);
                let n = self.grid.cell(instance, p.position());
                self.grid.add(n, f.netid.index);
                f.cell = Some(n);
            }
            let m = EntityMessage::Ownership { netid: f.netid, epoch: f.epoch, owner: player, effective_tick: h.tick as u32 };
            out.push((player, m));
            self.counters.ownership_changes += 1;
        }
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
                self.alert_log.note(h.us, player, Reason::Batch, || format!("synchro : le joueur {player} envoie un lot de poses illisible ({e})"));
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
                let gap_ms = (capture_us(self.r.hz, &e, h) - h.us as i64) / 1000;
                let (future, age) = (self.r.future_max_us / 1000, self.r.age_max_us / 1000);
                let (index, generation) = (e.netid.index, e.netid.generation);
                let j = &mut self.alert_log;
                match refused {
                    PoseError::Owner => j.note(h.us, player, Reason::Owner, || {
                        format!("synchro : le joueur {player} publie la pose de l'entité {index}:{generation}, qu'il ne simule pas (écartée)")
                    }),
                    PoseError::Future => j.note(h.us, player, Reason::Future, || {
                        format!("synchro : le joueur {player} date une pose de {gap_ms} ms dans le futur (écartée ; tolérance {future} ms)")
                    }),
                    PoseError::Stale => j.note(h.us, player, Reason::Stale, || {
                        format!("synchro : le joueur {player} envoie une pose vieille de {} ms (écartée ; {age} ms au plus)", -gap_ms)
                    }),
                    PoseError::OutOfWorld | PoseError::ImpossibleSpeed => j.note(h.us, player, Reason::Impossible, || {
                        let p = pose.position();
                        let why = if refused == PoseError::OutOfWorld { "hors du monde" } else { "vitesse impossible" };
                        format!(
                            "synchro : le joueur {player}, entité {index}, envoie une pose impossible ({why}, à [{:.0}, {:.0}, {:.0}]) : écartée, la dernière gardée",
                            p[0], p[1], p[2]
                        )
                    }),
                    PoseError::TooFast => j.note(h.us, player, Reason::Speed, || {
                        format!("synchro : le joueur {player}, entité {index}, trop rapide ou un saut : écartée (sync_speedCheck correct), la dernière gardée")
                    }),
                    _ => false,
                };
            }
        }
        result
    }

    fn accept_uncounted(&mut self, player: u32, pose: Pose, h: TickTime) -> Result<(), PoseError> {
        let instance = self.players.get(&player).ok_or(PoseError::UnknownPlayer)?.instance;
        let e = *pose.header();
        let i = e.netid.index;
        let f = self.records.get_mut(i as usize).and_then(Option::as_mut).ok_or(PoseError::Unknown)?;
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
        let capture = capture_us(self.r.hz, &e, h);
        let now = h.us as i64;
        if capture > now + self.r.future_max_us as i64 {
            return Err(PoseError::Future);
        }
        if now - capture > self.r.age_max_us as i64 {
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
        let alert = f.pose.as_ref().and_then(|before| cap(&self.r, before, f.time_us, &pose, capture));
        // La zone grise : notée et acceptée, sauf si le serveur la corrige (`sync_speedCheck correct`).
        if alert.is_some() && self.r.speed_check == SpeedCheck::Correct {
            return Err(PoseError::TooFast);
        }
        let first = f.version == 0;
        let refresh = h.us.saturating_sub(f.relayed_us) >= STILL_REFRESH_US;
        f.pose = Some(pose);
        f.sequence = Some(e.sequence);
        f.time_us = capture.max(0) as u64;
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
        // Relayée si elle change quelque chose, une fois par seconde sinon (le même état : un joueur immobile).
        if first || changed || refresh {
            self.version += 1;
            mirror.version = self.version;
            if let Some(f) = self.records[i as usize].as_mut() {
                (f.version, f.relayed_us) = (self.version, h.us);
            }
            self.counters.poses_relayable += 1;
        }
        // La première pose du personnage d'un joueur : sa zone se fait au battement qui suit.
        if first && let Some(view) = self.players.get_mut(&player) && view.ped == e.netid {
            view.zone_due = true;
        }
        match alert {
            Some(Alert::Speed { m_s, cap }) => {
                self.counters.speed_alerts += 1;
                self.alert_log.note(h.us, player, Reason::Speed, || {
                    format!("synchro : le joueur {player}, entité {i}, à {m_s:.0} m/s (plafond {cap:.0} ; pose acceptée)")
                });
            }
            Some(Alert::Teleport { meters, seconds }) => {
                self.counters.teleport_alerts += 1;
                self.alert_log.note(h.us, player, Reason::Teleport, || {
                    format!("synchro : le joueur {player}, entité {i}, un saut de {meters:.0} m en {seconds:.2} s (pose acceptée)")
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
            Command::Spawn { player, netid, kind, model, mut pose, .. } if player != robot => {
                let Some(instance) = self.players.get(&robot).map(|v| v.instance) else { return };
                let id = self.mirror_id();
                match &mut pose {
                    Pose::Ped(p) => p.position.iter_mut().zip(offset).for_each(|(at, by)| *at += by),
                    Pose::Vehicle(v) => v.position.iter_mut().zip(offset).for_each(|(at, by)| *at += by),
                }
                self.mirror_cars.insert((robot, netid), id);
                self.create(id, kind, model, robot, instance, Some(pose), h);
            }
            Command::Destroy { netid } => {
                if let Some(id) = self.mirror_cars.remove(&(robot, netid)) {
                    self.destroy(id);
                }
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

    /// La pose de son propre corps ; une autre est laissée.
    fn receive_body(&mut self, player: u32, batch: &[u8], h: TickTime) {
        match read_bodies(batch) {
            Ok((_, bodies)) => {
                let Some(ped) = self.players.get(&player).map(|v| v.ped) else { return };
                // Les passants qu'il simule : ceux qu'il tient ou qui tombent près de lui.
                for (id, body) in bodies.iter().filter(|(id, _)| *id != ped).take(BATCH_BODIES) {
                    if alive(&self.records, *id).is_some_and(|f| f.kind == KIND_PED && f.owner == player) && body.frame == Frame::World {
                        self.bodies.insert(*id, *body);
                        for &(robot, offset) in self.r.mirror {
                            if let Some(&copy) = self.mirror_cars.get(&(robot, *id)) {
                                self.bodies.insert(copy, Body { root: [0, 1, 2].map(|i| body.root[i].saturating_add((offset[i] * 1000.0) as i32)), ..*body });
                            }
                        }
                    }
                }
                // Une pose doublée en route par la suivante ne prend pas sa place (32 bits, en ms).
                let newer = |body: &Body| self.bodies.get(&ped).is_none_or(|b| (body.time_ms.wrapping_sub(b.time_ms) as i32) > 0 || b.time_ms.wrapping_sub(body.time_ms) > BODY_RESTART_MS);
                if let Some((_, body)) = bodies.into_iter().rfind(|(id, _)| *id == ped).filter(|(_, b)| newer(b)) {
                    self.bodies.insert(ped, body);
                    for &(id, offset) in self.r.mirror {
                        let Some(robot) = self.players.get(&id) else { continue };
                        // Sur un véhicule : le même que le mien (un bateau), à côté ; sa copie du mien, à la même place.
                        let copied = body.frame == Frame::Vehicle && self.mirror_cars.keys().any(|(r, _)| *r == id);
                        let by = offset.map(|v| if body.frame == Frame::Ped || copied { 0 } else { (v * 1000.0) as i32 });
                        self.bodies.insert(robot.ped, Body { root: [0, 1, 2].map(|i| body.root[i].saturating_add(by[i])), ..body });
                    }
                }
            }
            Err(e) => {
                self.counters.unreadable_batches += 1;
                self.alert_log.note(h.us, player, Reason::Batch, || format!("synchro : le joueur {player} envoie un lot de corps illisible ({e})"));
            }
        }
    }

    /// Les corps neufs des joueurs proches, dans son budget : d'abord ceux qui attendent depuis le plus longtemps.
    fn relay_bodies(&mut self, player: u32, view: &mut View, h: TickTime, lane: &dyn FastLane) {
        let each = self.r.body_bytes_per_second as f32 / self.r.hz as f32;
        view.body_credit = (view.body_credit + each).min(self.r.body_bytes_per_second as f32 / 4.0);
        if view.reads < VERSION_BODY || self.bodies.is_empty() || self.r.body_m == 0.0 || view.body_credit < (BATCH_HEADER_SIZE + BODY_SIZE) as f32 {
            return;
        }
        let Some(c) = self.center(view) else { return };
        // Les joueurs d'abord : les passants ont ce qui reste.
        let mut due: Vec<(bool, u64, usize)> = Vec::new();
        for (k, v) in view.visible.iter().enumerate().filter(|(_, v)| v.kind == KIND_PED) {
            let Some(body) = self.bodies.get(&v.netid) else { continue };
            let near = live_mirror(&self.mirrors, v.netid).is_some_and(|p| distance2(c, p.position) <= self.r.body_m * self.r.body_m);
            if near && v.sent_body != Some(body.time_ms) {
                due.push((!self.players.values().any(|p| p.ped == v.netid), v.body_tick, k));
            }
        }
        if due.is_empty() {
            return;
        }
        due.sort_unstable();
        // Les poses gardent la moitié du crédit de la voie.
        let max = batch_max_size(lane, player).min(view.body_credit as usize).min(lane.credit(player) / 2);
        let bodies = due.iter().filter_map(|&(_, _, k)| Some((view.visible[k].netid, self.bodies.get(&view.visible[k].netid)?)));
        let mut batch = std::mem::take(&mut self.batch);
        let count = write_bodies(h.tick as u32, bodies, max, &mut batch);
        if count > 0 && lane.send(player, &batch).is_ok() {
            view.body_credit -= batch.len() as f32;
            for &(_, _, k) in due.iter().take(count) {
                let v = &mut view.visible[k];
                (v.sent_body, v.body_tick) = (self.bodies.get(&v.netid).map(|b| b.time_ms), h.tick);
            }
            self.counters.batches_sent += 1;
            self.counters.bodies_sent += count as u64;
            self.counters.bytes_sent += batch.len() as u64;
        }
        self.batch = batch;
    }

    pub fn tick(&mut self, h: TickTime, lane: &dyn FastLane, out: &mut Vec<(u32, EntityMessage)>) {
        self.tick_zones(h, out);
        self.tick_relay(h, lane, out);
    }

    /// La première moitié d'un battement : les zones dues.
    pub fn tick_zones(&mut self, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        self.tell_broken_doors(h, out);
        self.settle_claims(h, out);
        let mut players = std::mem::take(&mut self.players);
        let step = self.r.zone_step;
        for (&player, view) in players.iter_mut() {
            if view.zone_due || h.tick >= view.next_zone {
                // Après une zone demandée, un battement propre au joueur : ceux arrivés ensemble se répartissent.
                view.next_zone = if view.zone_due { h.tick + 1 + u64::from(player) % step } else { h.tick + step };
                view.zone_due = false;
                self.rebuild_zone(player, view, h, out);
            }
        }
        self.players = players;
    }

    /// La seconde moitié : le relais de chaque joueur.
    pub fn tick_relay(&mut self, h: TickTime, lane: &dyn FastLane, out: &mut Vec<(u32, EntityMessage)>) {
        // Le nombre de poses se pose à l'envoi.
        if let Ok(header) = write_batch(h.tick as u32, &[]) {
            self.batch_header.copy_from_slice(&header);
        }
        let mut players = std::mem::take(&mut self.players);
        for (&player, view) in players.iter_mut() {
            self.relay_to(player, view, h, lane, out);
            self.relay_bodies(player, view, h, lane);
        }
        self.players = players;
    }

    /// La position d'un joueur : celle de son personnage, s'il a une pose.
    fn center(&self, view: &View) -> Option<[f32; 3]> {
        let p = live_mirror(&self.mirrors, view.ped)?;
        (p.instance == view.instance && p.with_pose).then_some(p.position)
    }

    fn rebuild_zone(&mut self, player: u32, view: &mut View, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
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
        view.visible.retain(|v| {
            let d2 = center.and_then(|c| {
                let p = live_mirror(mirrors, v.netid)?;
                let d2 = distance2(c, p.position);
                (p.instance == view.instance && p.owner != player && p.with_pose && d2 <= exit2).then_some(d2)
            });
            match d2 {
                Some(d2) => {
                    marks[v.netid.index as usize] = pass;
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
        let Some(c) = center else { return };

        // 2. Les candidats dans la zone d'entrée ; au plafond, seuls ceux plus proches que le pire visible.
        let full = [true, kept[1] >= self.r.max_peds, kept[2] >= self.r.max_vehicles];
        let thresholds = [0.0, worst[1].min(enter2), worst[2].min(enter2)];
        self.candidates.clear();
        let (mirrors, marks, candidates) = (&self.mirrors, &self.marks, &mut self.candidates);
        self.grid.around(view.instance, c, self.r.enter_m, |i| {
            let k = i as usize;
            let p = &mirrors[k];
            let g = usize::from(p.kind);
            if marks[k] == pass || !p.with_pose || p.owner == player || !(1..=2).contains(&g) {
                return;
            }
            let d2 = distance2(c, p.position);
            if (full[g] && d2 < thresholds[g]) || (!full[g] && d2 <= enter2) {
                candidates.push((d2, i, p.kind));
            }
        });
        if self.candidates.is_empty() {
            return;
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
    }

    /// Son `Create`, avec sa dernière pose.
    fn bring_in(&mut self, player: u32, view: &mut View, i: u32, h: TickTime, out: &mut Vec<(u32, EntityMessage)>) {
        let Some(Some(f)) = self.records.get(i as usize) else { return };
        let Some(pose) = f.pose else { return };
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
        if let Some(&look) = self.vehicle_looks.get(&f.netid) {
            out.push((player, EntityMessage::VehicleLook { vehicle: f.netid, look }));
        }
        if let Some(&wear) = self.vehicle_wears.get(&f.netid) {
            out.push((player, EntityMessage::VehicleWear { vehicle: f.netid, wear }));
        }
        out.extend(self.shown.get(&f.netid).into_iter().flatten().map(|&m| (player, m)));
        view.visible.push(Visible { netid: f.netid, kind: f.kind, sent_version: f.version, send_tick: h.tick, sent_body: None, body_tick: 0 });
        self.counters.create += 1;
    }

    fn relay_to(&mut self, player: u32, view: &mut View, h: TickTime, lane: &dyn FastLane, out: &mut Vec<(u32, EntityMessage)>) {
        // Les visibles détruits, réemployés, changés d'instance ou passés à lui : retirés sans attendre sa zone.
        let mirrors = &self.mirrors;
        let mut removed = 0;
        view.visible.retain(|v| {
            let present = live_mirror(mirrors, v.netid).is_some_and(|p| p.instance == view.instance && p.owner != player);
            if !present {
                out.push((player, EntityMessage::Remove { netid: v.netid }));
                removed += 1;
            }
            present
        });
        self.counters.remove += removed;
        if view.visible.is_empty() {
            return;
        }
        let Some(c) = self.center(view) else { return };
        let credit = lane.credit(player);
        let max_batch = batch_max_size(lane, player);
        // La pose compacte des personnages pour qui la lit (docs/sync-work.md, étape 3.2).
        let compact = view.reads >= VERSION_COMPACT;
        let ped_size = size_of_kind(KIND_PED, compact);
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
                // La priorité : le retard sur sa fréquence (en 64e de pas).
                self.outbox.push((gap * 64 / step, d2, k));
            }
        }
        if self.outbox.is_empty() {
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

        // Des lots de `max_batch` octets au plus, tous dans le crédit ; les poses déjà écrites sont copiées.
        self.batch.clear();
        self.batch.extend_from_slice(&self.batch_header);
        self.batch[0] = if compact { VERSION_COMPACT } else { VERSION };
        self.members.clear();
        let mut used = 0;
        for n in 0..self.outbox.len() {
            let k = self.outbox[n].2;
            let i = view.visible[k].netid.index as usize;
            let kind = self.mirrors[i].kind;
            let t = size_of_kind(kind, compact);
            if BATCH_HEADER_SIZE + t > max_batch {
                // Un véhicule trop grand pour ce datagramme : un personnage passera peut-être.
                continue;
            }
            if self.batch.len() + t > max_batch {
                match self.send_batch(player, view, h, lane) {
                    Some(bytes) => used += bytes,
                    None => return,
                }
            }
            if used + self.batch.len() + t > credit {
                // Elle ne tient plus : une plus petite, peut-être.
                continue;
            }
            if compact && kind == KIND_PED {
                self.batch.extend_from_slice(&self.compact[i]);
            } else {
                self.batch.extend_from_slice(&self.bytes[i][..t]);
            }
            self.members.push(k);
        }
        if !self.members.is_empty() {
            self.send_batch(player, view, h, lane);
        }
    }

    /// Rend les octets envoyés ; `None` si la voie refuse le lot, et plus rien ne part ce battement.
    fn send_batch(&mut self, player: u32, view: &mut View, h: TickTime, lane: &dyn FastLane) -> Option<usize> {
        // L'octet 1 de l'en-tête : le nombre de poses, au plus 24 dans un lot.
        self.batch[1] = self.members.len() as u8;
        let sent_one = lane.send(player, &self.batch).is_ok();
        let bytes = self.batch.len();
        if sent_one {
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
                Some(Summary { generation: f.netid.generation, position, heading_degrees, owner: f.owner })
            })
            .collect();
        Snapshot { tick: h.tick, entities, counters: self.counters.clone(), players: self.players.len(), ..Snapshot::default() }
    }
}
