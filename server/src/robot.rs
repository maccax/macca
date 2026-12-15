//! Le joueur d'essai : un joueur sans jeu, dans le serveur, qui rejoue une trace de l'enregistreur du pont
//! (`ms x y z cap vx vy vz allure gestes`), pour essayer la réception sans second joueur. Réglages : `dev_robot` (le
//! fichier de la trace), `dev_robotModel` (le modèle, 64 bits ; Lucia par défaut), `dev_robotVehicle` (un modèle de
//! véhicule : un tour sur deux en véhicule), `dev_robotOutfit` (la tenue), `dev_robotWeapon` (l'arme : il vise et
//! tire sur une part de chaque tour à pied), `dev_robotCopyClothes` (1 : il porte les pièces de vêtement du joueur qui
//! les dit, pour voir sa marionnette les mettre), `dev_robotVehicleFirst` (1 : le premier tour en véhicule),
//! `dev_robotDie` (les ms de son tour à pied où il meurt, DEAD_MS durant), `dev_robotHitNpc` (1 : à pied, il tue
//! les passants des joueurs, un par seconde), `dev_robotPunch` (1 : à pied, un coup de poing sans dégât au premier
//! joueur toutes les 2,5 s), `dev_robotTurn` (1 : à la fin de son tour à pied, arrêté, il tourne sur place
//! par quarts de tour, puis vise en tournant), `dev_robotClip` (`dictionnaire/clip` : une animation jouée pendant cet arrêt,
//! avant de viser), `dev_robotMirror` (`x;y;z` : il refait ce que fait le joueur, décalé d'autant),
//! `dev_robotCount` (combien de joueurs d'essai, 1 par défaut : avec `dev_robotMirror`, une foule qui refait ce que fait le joueur),
//! `dev_robotLead` (1 : le premier joue quand même sa trace, par exemple au volant),
//! `dev_robotDoors` (un fichier `ms clé centièmes` : les portes qu'il pousse, aux heures de sa trace),
//! `dev_robotJack` (1 : il vient prendre la voiture du joueur arrêté ; 2 : au volant d'une `dev_robotVehicle` garée au champ, il se laisse
//! sortir ; 3 : il résiste), `dev_robotLeave` (les ms après son arrivée où il quitte la partie : sa population passe au joueur le plus proche).
//! Au volant, il envoie des commandes tirées de sa trace.

use std::collections::{HashMap, HashSet};

use macca_sync::{
    Clip, EntityMessage, Gait, Header, KIND_PED, NetId, OFFSET_MAX_US, PedPose, Pieces, Pose, VehicleLook, VehiclePose,
    angle_from_radians, cm_per_second, flags, heading_from_radians, vehicle_flags,
};
use macca_world::{Handle, TickTime};

use crate::launch::convar;

/// Un numéro de joueur qu'aucune connexion ne prend.
pub const ROBOT_PLAYER: u32 = 0x7FFF_FF01;
/// Lucia (`player_story000_00`, empreinte 0xe472b687), par son identité 64 bits (relevée en jeu le 11/12/2026).
const LUCIA: u64 = 0x6b13_b6b4_3f95_9856;
/// La hauteur du centre d'un véhicule sous celle d'un personnage debout.
const VEHICLE_BELOW_M: f32 = 0.4;
/// La part de chaque tour à pied passée à viser, et l'écart entre deux tirs.
const AIM_FROM: f32 = 0.2;
const AIM_TO: f32 = 0.45;
const SHOT_EVERY_MS: u64 = 1500;
const SHOT_HELD_MS: u64 = 150;
/// Ses commandes au volant regardent la trace LOOK_MS plus loin.
const LOOK_MS: u64 = 250;
/// Mort (`dev_robotDie`), il reste à terre DEAD_MS ; un passant touché (`dev_robotHitNpc`) perd NPC_DAMAGE points.
const DEAD_MS: u64 = 6000;
/// À la fin de son tour (`dev_robotTurn`) : arrêté TURN_MS, un quart de tour toutes les TURN_STEP_MS, en visée sur la
/// seconde moitié.
const TURN_MS: u64 = 12_000;
const TURN_STEP_MS: u64 = 2000;
const NPC_DAMAGE: u16 = 1000;
/// Son animation de script (`dev_robotClip`), en boucle sur la première moitié de cet arrêt ; redite toutes les CLIP_AGAIN_MS, comme un
/// vrai joueur, pour un clip de CLIP_S secondes (des pompes).
const CLIP_AGAIN_MS: u64 = 2000;
const CLIP_S: f32 = 4.8;
/// Ses coups (`dev_robotPunch`) au premier joueur, à tour de rôle et sans dégât : une prise et un coup de poing du jeu, lus
/// sur Jason (essai du 12/12/2026).
const PUNCHES: [u32; 2] = [0xf674_f890, 0xea9f_8b72];
/// Sa voiture : toujours la même (une recette relevée sur le modèle des essais, le 12/12/2026), à moitié sale.
const VEHICLE_LOOK: VehicleLook = VehicleLook {
    seed: 0x2db6,
    dirt: 128,
    parts: 0,
    recipe: {
        let mut recipe = VehicleLook::EMPTY_RECIPE;
        (recipe[0], recipe[1], recipe[2], recipe[3]) = (0x4ef7_544d, 0x65, 0x6115_b9b7, 0x65);
        recipe
    },
};
/// Sa voiture quittée reste garée ce temps.
const PARKED_US: u64 = 4_000_000;
const PUNCH_EVERY_MS: u64 = 2500;
const PUNCH_SERIES: u64 = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Sample {
    ms: u64,
    position: [f32; 3],
    heading: f32,
    velocity: [f32; 3],
    gait: Gait,
    flags: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RobotSettings {
    trace: Vec<Sample>,
    model: u64,
    vehicle: Option<u64>,
    outfit: u32,
    weapon: u32,
    copy_clothes: bool,
    vehicle_first: bool,
    die: Option<u64>,
    leave: Option<u64>,
    hit_npc: bool,
    punch: bool,
    turn: bool,
    clip: Option<(u32, u32)>,
    jack: u8,
    doors: Vec<(u64, u64, i8)>,
    /// Le monde lui fait refaire ce que font les joueurs, décalé d'autant : il ne joue rien de lui-même.
    pub mirror: Option<[f32; 3]>,
    /// La population du joueur lui revient en double (`dev_robotPopulation 1`, avec le miroir).
    pub population: bool,
    /// Il était là avant le joueur : il tient déjà chaque place de la rue (`dev_robotPopulation 2`).
    pub first: bool,
    /// Le premier joue sa trace, les autres refont ce que fait le joueur (`dev_robotLead`).
    pub lead: bool,
    /// Combien ils sont (`dev_robotCount`) : en rangs de huit, à 2 m les uns des autres.
    pub count: u32,
}

impl RobotSettings {
    /// Chacun et son décalage, s'ils refont ce que fait le joueur.
    pub fn mirrors(&self) -> &'static [(u32, [f32; 3])] {
        let Some(by) = self.mirror else { return &[] };
        let place = |k: u32| if self.count <= 1 + u32::from(self.lead) { by } else { [by[0] + ((k % 8) as f32 - 3.5) * 2.0, by[1] + (k / 8) as f32 * 2.0, by[2]] };
        // Un réglage d'essai, lu une fois au lancement : gardé jusqu'à l'arrêt.
        Box::leak((u32::from(self.lead)..self.count).map(|k| (ROBOT_PLAYER + k, place(k))).collect())
    }
}

/// `None` sans `dev_robot` ; une trace illisible est une erreur de réglage.
pub fn settings(convars: &[(String, String, bool)]) -> Result<Option<RobotSettings>, String> {
    let Some(path) = convar(convars, "dev_robot").filter(|p| !p.is_empty()) else { return Ok(None) };
    let text = std::fs::read_to_string(path).map_err(|e| format!("dev_robot : {path} : {e}"))?;
    let trace = parse(&text).map_err(|e| format!("dev_robot : {path} : {e}"))?;
    let number = |name: &str| -> Result<Option<u64>, String> {
        convar(convars, name).filter(|v| !v.is_empty()).map(|v| parse_number(v).ok_or_else(|| format!("{name} : un nombre attendu, reçu « {v} »"))).transpose()
    };
    let weapon = match convar(convars, "dev_robotWeapon").filter(|v| !v.is_empty()) {
        None => 0,
        Some(v) if v.to_ascii_lowercase().starts_with("weaponspec_") => macca_world::joaat(v),
        Some(v) => parse_number(v).ok_or_else(|| format!("dev_robotWeapon : un nom weaponspec_… ou un nombre attendu, reçu « {v} »"))? as u32,
    };
    let clip = match convar(convars, "dev_robotClip").filter(|v| !v.is_empty()) {
        None => None,
        Some(v) => Some(v.split_once('/').map(|(dict, clip)| (macca_world::joaat(dict), macca_world::joaat(clip))).ok_or_else(|| format!("dev_robotClip : « dictionnaire/clip » attendu, reçu « {v} »"))?),
    };
    let mirror = match convar(convars, "dev_robotMirror").filter(|v| !v.is_empty()) {
        None => None,
        Some(v) => {
            let n: Vec<f32> = v.split(';').filter_map(|x| x.trim().parse().ok()).collect();
            Some(<[f32; 3]>::try_from(n).map_err(|_| format!("dev_robotMirror : « x;y;z » en mètres attendu, reçu « {v} »"))?)
        }
    };
    let doors = match convar(convars, "dev_robotDoors").filter(|v| !v.is_empty()) {
        None => Vec::new(),
        Some(v) => std::fs::read_to_string(v)
            .map_err(|e| format!("dev_robotDoors : {v} : {e}"))?
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| {
                let mut c = l.split_whitespace();
                Some((c.next()?.parse().ok()?, u64::from_str_radix(c.next()?, 16).ok()?, c.next()?.parse().ok()?))
            })
            .collect::<Option<_>>()
            .ok_or_else(|| format!("dev_robotDoors : {v} : « ms clé centièmes » attendu à chaque ligne"))?,
    };
    Ok(Some(RobotSettings {
        trace,
        doors,
        clip,
        mirror,
        population: number("dev_robotPopulation")? == Some(1),
        first: number("dev_robotPopulation")? == Some(2),
        lead: number("dev_robotLead")?.is_some_and(|n| n != 0),
        count: number("dev_robotCount")?.unwrap_or(1).clamp(1, 64) as u32,
        model: number("dev_robotModel")?.unwrap_or(LUCIA),
        vehicle: number("dev_robotVehicle")?,
        outfit: number("dev_robotOutfit")?.unwrap_or(0) as u32,
        weapon,
        copy_clothes: number("dev_robotCopyClothes")?.is_some_and(|n| n != 0),
        vehicle_first: number("dev_robotVehicleFirst")?.is_some_and(|n| n != 0),
        die: number("dev_robotDie")?,
        leave: number("dev_robotLeave")?,
        hit_npc: number("dev_robotHitNpc")?.is_some_and(|n| n != 0),
        punch: number("dev_robotPunch")?.is_some_and(|n| n != 0),
        turn: number("dev_robotTurn")?.is_some_and(|n| n != 0),
        jack: number("dev_robotJack")?.unwrap_or(0) as u8,
    }))
}

fn parse_number(v: &str) -> Option<u64> {
    let v = v.trim();
    match v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
        Some(hex) => u64::from_str_radix(hex, 16).ok(),
        None => v.parse().ok(),
    }
}

fn parse(text: &str) -> Result<Vec<Sample>, String> {
    let mut trace = Vec::new();
    for (n, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let v: Vec<f32> = line.split_whitespace().map(str::parse).collect::<Result<_, _>>().map_err(|_| format!("ligne {} illisible", n + 1))?;
        if v.len() < 9 {
            return Err(format!("ligne {} : 9 colonnes au moins", n + 1));
        }
        let gait = match v[8] as u8 {
            0 => Gait::Still,
            1 => Gait::Walk,
            2 => Gait::Run,
            _ => Gait::Sprint,
        };
        trace.push(Sample {
            ms: v[0] as u64,
            position: [v[1], v[2], v[3]],
            heading: v[4],
            velocity: [v[5], v[6], v[7]],
            gait,
            flags: v.get(9).map_or(0, |&f| f as u8),
        });
    }
    if trace.len() < 2 || trace.windows(2).any(|w| w[1].ms < w[0].ms) {
        return Err("deux poses au moins, dans l'ordre du temps".into());
    }
    Ok(trace)
}

/// À la fin du tour : la pose où il s'arrête, tournée d'un quart de tour à chaque pas, et s'il vise (la seconde
/// moitié). `None` avant.
fn turn_at(trace: &[Sample], ms: u64, duration: u64) -> Option<(Sample, bool)> {
    let start = duration.checked_sub(TURN_MS)?;
    let since = ms.checked_sub(start)?;
    let mut s = sample_at(trace, start);
    s.velocity = [0.0; 3];
    s.gait = Gait::Still;
    s.flags = 0;
    s.heading += (since / TURN_STEP_MS) as f32 * std::f32::consts::FRAC_PI_2;
    Some((s, since >= TURN_MS / 2))
}

/// Des commandes de conducteur tirées de la trace : le volant suit le virage des LOOK_MS à venir (à gauche : positif,
/// comme le jeu les lit), l'accélérateur la vitesse, le frein le ralentissement et l'arrêt. Comme la pose les porte :
/// volant et accélérateur sur −127 à 127, frein sur 0 à 255.
fn controls_at(trace: &[Sample], ms: u64, duration: u64) -> (i8, u8, u8) {
    use std::f32::consts::{PI, TAU};
    let (now, next) = (sample_at(trace, ms), sample_at(trace, (ms + LOOK_MS).min(duration)));
    let turn_per_s = ((next.heading - now.heading + PI).rem_euclid(TAU) - PI) * 1000.0 / LOOK_MS as f32;
    let speed = |s: &Sample| s.velocity[0].hypot(s.velocity[1]);
    let (v0, v1) = (speed(&now), speed(&next));
    let steer = (turn_per_s * 0.6).clamp(-1.0, 1.0);
    let throttle = if v1 > 0.5 { (0.35 + (v1 - v0) * 0.5).clamp(0.0, 1.0) } else { 0.0 };
    let brake = if v1 < 0.3 { 1.0 } else { ((v0 - v1) * 0.5).clamp(0.0, 1.0) };
    ((steer * 127.0).round() as i8, (throttle * 127.0).round() as i8 as u8, (brake * 255.0).round() as u8)
}

/// La pose de la trace à `ms` (position interpolée, le reste de la pose d'avant).
fn sample_at(trace: &[Sample], ms: u64) -> Sample {
    let i = trace.partition_point(|s| s.ms <= ms).clamp(1, trace.len() - 1);
    let (a, b) = (trace[i - 1], trace[i]);
    let span = b.ms.saturating_sub(a.ms).max(1) as f32;
    let k = (ms.saturating_sub(a.ms) as f32 / span).clamp(0.0, 1.0);
    let mut s = a;
    for j in 0..3 {
        s.position[j] = a.position[j] + (b.position[j] - a.position[j]) * k;
    }
    s.ms = ms;
    s
}

pub struct Robot {
    /// Son numéro de joueur : ROBOT_PLAYER, plus son rang.
    pub player: u32,
    r: RobotSettings,
    ped: Option<NetId>,
    start_us: u64,
    sequence: u32,
    /// Le tour en cours (impair : en véhicule, si `dev_robotVehicle`).
    lap: u64,
    asked: bool,
    /// Le véhicule qu'il simule : NetId, mandat, séquence.
    vehicle: Option<(NetId, u32, u32)>,
    /// Les pièces de vêtement recopiées, et si elles restent à dire.
    clothes: Option<Pieces>,
    clothes_due: bool,
    /// Un vrai joueur vu (le premier personnage qui entre dans sa zone) : sa trace repart de zéro, une fois.
    met: bool,
    restart: bool,
    /// Le tour de sa dernière recharge.
    reloaded: Option<u64>,
    /// Ce qu'il voit (personnages et véhicules, par genre), et le dernier relevé au journal.
    seen: HashMap<NetId, u8>,
    seen_logged: (usize, usize),
    /// Les personnages des joueurs (ceux qui disent leurs vêtements) : les autres sont des passants.
    players: HashSet<NetId>,
    /// Mort à ce tour ; la seconde de son dernier coup à un passant, et ceux qu'il a touchés.
    dead: bool,
    npc_hit: Option<u64>,
    punched: u64,
    /// Son animation dite, la dernière fois.
    clip_told: Option<u64>,
    /// La voiture qu'il vient de quitter, et quand.
    parked: Option<(NetId, u64)>,
    npcs_hit: HashSet<NetId>,
    /// L'éjection (`dev_robotJack`) : la voiture, depuis quand, l'étape.
    jack: Option<(NetId, u64, u8)>,
    /// La voiture qu'un joueur conduit.
    driven: Option<NetId>,
    /// L'état de sa voiture, à redire quand on tire dessus.
    wear: macca_sync::VehicleWear,
    wear_due: bool,
    /// Le moment de sa trace jusqu'où il a dit ses portes.
    doors_ms: u64,
    /// Arrivé à cette heure ; parti (`dev_robotLeave`).
    arrived_us: u64,
    gone: bool,
}

/// La voiture du joueur d'essai à sortir : à 3 m à droite du champ des essais.
const JACK_CAR: [f32; 3] = [-6168.6, 4735.0, 4.9];
const JACK_WAIT_US: u64 = 10_000_000;
/// Le temps d'ouvrir la portière et de sortir l'autre, chez lui.
const JACK_TAKES_US: u64 = 4_000_000;

impl Robot {
    /// Son rôle dans une éjection : il prend la voiture d'un joueur, ou se fait prendre la sienne.
    fn play_jack(&mut self, sync: &Handle, h: TickTime, ped: NetId) {
        let header = |netid, epoch, sequence| Header { netid, epoch, sequence, tick: h.tick as u32, offset_us: h.us.saturating_sub(h.start_us).min(u64::from(OFFSET_MAX_US)) as u16 };
        let parked = |at: [f32; 3]| VehiclePose { flags: vehicle_flags::CONTROLS | vehicle_flags::ENGINE, position: at, ..VehiclePose::default() };
        let mut place = (JACK_CAR, 0.0f32);
        if self.r.jack == 1 {
            let car = self.jack.map(|j| j.0).or(self.driven);
            // Tant qu'il ne la voit pas, il attend au champ : sans place, il ne verrait rien.
            place = ([JACK_CAR[0] - 6.0, JACK_CAR[1], JACK_CAR[2] + VEHICLE_BELOW_M], 0.0);
            if let Some((car, (at, degrees))) = car.and_then(|car| Some((car, sync.state(car)?.pose?))) {
                let heading = degrees.to_radians();
                let (_, since, step) = *self.jack.get_or_insert((car, h.us, 0));
                let beside = [at[0] - 3.0 * heading.cos(), at[1] - 3.0 * heading.sin(), at[2] + VEHICLE_BELOW_M];
                place = if self.vehicle.is_some() { (at, heading) } else { (beside, heading - std::f32::consts::FRAC_PI_2) };
                if step == 0 && h.us >= since + JACK_WAIT_US {
                    tracing::info!("joueur d'essai : il vient prendre {car:?} à son conducteur");
                    sync.board(self.player, car, -1);
                    self.jack = Some((car, h.us, 1));
                } else if step == 1 && h.us >= since + JACK_TAKES_US {
                    tracing::info!("joueur d'essai : chez lui, il est au volant");
                    sync.drive(self.player, car, 0, -1, Pose::Ped(PedPose::default()));
                    self.jack = Some((car, h.us, 2));
                }
            }
        } else if !self.asked {
            self.asked = true;
            if let Some(model) = self.r.vehicle {
                sync.drive(self.player, NetId::NONE, model, -1, Pose::Vehicle(parked(JACK_CAR)));
            }
        } else if let Some((_, since, 1)) = self.jack {
            // Sorti chez lui, ou il tient bon.
            if self.r.jack == 2 && h.us >= since + JACK_TAKES_US {
                tracing::info!("joueur d'essai : il est sorti de sa voiture");
                sync.drive(self.player, NetId::NONE, 0, -3, Pose::Ped(PedPose::default()));
                (self.vehicle, self.jack) = (None, Some((NetId::NONE, h.us, 2)));
            }
        }
        if self.jack.is_some_and(|j| j.2 == 2) && self.r.jack == 2 {
            place = ([JACK_CAR[0] - 2.0, JACK_CAR[1] + 1.0, JACK_CAR[2] + VEHICLE_BELOW_M], 0.0);
        }
        if let Some((netid, epoch, sequence)) = self.vehicle.as_mut() {
            *sequence = sequence.wrapping_add(1);
            sync.pose(self.player, Pose::Vehicle(VehiclePose { header: header(*netid, *epoch, *sequence), rotation: [0, 0, angle_from_radians(place.1)], ..parked(place.0) }));
        }
        self.sequence = self.sequence.wrapping_add(1);
        sync.pose(self.player, Pose::Ped(PedPose { header: header(ped, 1, self.sequence), gait: Gait::Still, flags: 0, heading: heading_from_radians(place.1), position: place.0, velocity: [0; 3] }));
    }

    pub fn new(r: RobotSettings, rank: u32) -> Robot {
        Robot {
            player: ROBOT_PLAYER + rank,
            r,
            ped: None,
            start_us: 0,
            sequence: 0,
            lap: 0,
            asked: false,
            vehicle: None,
            clothes: None,
            clothes_due: false,
            met: false,
            restart: false,
            reloaded: None,
            seen: HashMap::new(),
            seen_logged: (0, 0),
            players: HashSet::new(),
            dead: false,
            npc_hit: None,
            punched: 0,
            clip_told: None,
            parked: None,
            npcs_hit: HashSet::new(),
            jack: None,
            wear: macca_sync::VehicleWear::default(),
            wear_due: false,
            driven: None,
            doors_ms: 0,
            arrived_us: 0,
            gone: false,
        }
    }

    /// Ce que le serveur lui envoie : son véhicule et son mandat ; les pièces de vêtement d'un joueur, à recopier.
    pub fn receive(&mut self, m: &EntityMessage) {
        match *m {
            EntityMessage::Driving { vehicle, epoch } => {
                if self.vehicle.is_none_or(|(id, e, _)| id != vehicle || e != epoch) {
                    tracing::info!("joueur d'essai : il conduit {vehicle:?} (mandat {epoch})");
                    self.vehicle = Some((vehicle, epoch, 0));
                }
            }
            EntityMessage::VehicleHit { vehicle, tyres, windows } if self.vehicle.is_some_and(|v| v.0 == vehicle) => {
                tracing::info!("joueur d'essai : on tire sur sa voiture : pneus {tyres:#b}, vitres {windows:#b}");
                (self.wear.tyres, self.wear.windows, self.wear_due) = (self.wear.tyres | tyres, self.wear.windows | windows, true);
            }
            EntityMessage::Board { ped, vehicle, seat: -1 } if self.vehicle.is_some_and(|v| v.0 == vehicle) && self.jack.is_none() => {
                tracing::info!("joueur d'essai : {ped:?} vient prendre sa voiture");
                self.jack = Some((vehicle, 0, 0));
            }
            EntityMessage::Seat { ped, vehicle, seat: -1 } if self.players.contains(&ped) => self.driven = Some(vehicle),
            EntityMessage::Seat { ped, vehicle, seat: -3 } if Some(ped) == self.ped => tracing::info!("joueur d'essai : {vehicle:?} lui est refusé"),
            EntityMessage::Clothes { ped, pieces } => {
                self.players.insert(ped);
                if self.r.copy_clothes && Some(pieces) != self.clothes {
                    (self.clothes, self.clothes_due) = (Some(pieces), true);
                }
            }
            EntityMessage::Create { netid, kind, .. } => {
                if kind == KIND_PED && !self.met {
                    (self.met, self.restart) = (true, true);
                }
                self.seen.insert(netid, kind);
            }
            EntityMessage::Remove { netid } => {
                self.seen.remove(&netid);
            }
            _ => {}
        }
    }

    /// À chaque battement : son arrivée, puis sa pose (et celle de son véhicule) à l'heure commune.
    pub fn beat(&mut self, sync: &Handle, h: TickTime) {
        if self.gone {
            return;
        }
        let Some(ped) = self.ped.or_else(|| self.arrive(sync, h)) else { return };
        if let Some(ms) = self.r.leave && h.us >= self.arrived_us + ms * 1000 {
            tracing::info!("joueur d'essai : il quitte la partie");
            sync.departure(self.player);
            self.gone = true;
            return;
        }
        if self.r.mirror.is_some() && !(self.r.lead && self.player == ROBOT_PLAYER) {
            return;
        }
        if let Some((car, 0, 0)) = self.jack {
            self.jack = Some((car, h.us, 1));
        }
        if std::mem::take(&mut self.wear_due) && let Some((vehicle, ..)) = self.vehicle {
            sync.vehicle_wear(self.player, vehicle, self.wear);
        }
        if self.r.jack > 0 {
            return self.play_jack(sync, h, ped);
        }
        let counts = (self.seen.values().filter(|&&k| k == KIND_PED).count(), self.seen.values().filter(|&&k| k != KIND_PED).count());
        if counts != self.seen_logged && (h.tick.is_multiple_of(600) || counts.0.abs_diff(self.seen_logged.0) + counts.1.abs_diff(self.seen_logged.1) >= 10) {
            tracing::info!("joueur d'essai : il voit {} personnages et {} véhicules", counts.0, counts.1);
            self.seen_logged = counts;
        }
        if std::mem::take(&mut self.restart) {
            tracing::info!("joueur d'essai : un joueur le voit, sa trace repart de zéro");
            if let Some((old, ..)) = self.vehicle.take() {
                sync.drive(self.player, NetId::NONE, 0, -3, Pose::Ped(PedPose::default()));
                sync.retire_vehicle(self.player, old);
            }
            (self.start_us, self.lap, self.asked, self.reloaded) = (h.us, 0, false, None);
        }
        if let Some(pieces) = self.clothes.filter(|_| std::mem::take(&mut self.clothes_due)) {
            tracing::info!("joueur d'essai : il porte {} pièces de vêtement recopiées", pieces.as_slice().len());
            sync.clothes(self.player, pieces);
        }
        let duration = self.r.trace.last().map_or(1, |s| s.ms).max(1);
        let elapsed_ms = h.us.saturating_sub(self.start_us) / 1000;
        let lap = elapsed_ms / duration;
        let ms = elapsed_ms % duration;
        let in_vehicle = self.r.vehicle.is_some() && (lap % 2 == 1) != self.r.vehicle_first;
        if lap != self.lap {
            self.lap = lap;
            self.asked = false;
            if !in_vehicle && let Some((old, ..)) = self.vehicle.take() {
                // Il descend : le véhicule repasse au serveur, garé ; retiré PARKED_US plus tard, il ne barre pas le tour suivant.
                self.parked = Some((old, h.us));
                sync.drive(self.player, NetId::NONE, 0, -3, Pose::Ped(PedPose::default()));
                tracing::info!("joueur d'essai : il descend de son véhicule (tour {lap})");
            }
        }
        if let Some((old, since)) = self.parked
            && h.us >= since + PARKED_US
        {
            self.parked = None;
            sync.retire_vehicle(self.player, old);
        }
        let s = sample_at(&self.r.trace, ms);
        let header = |netid, epoch, sequence| Header {
            netid,
            epoch,
            sequence,
            tick: h.tick as u32,
            offset_us: h.us.saturating_sub(h.start_us).min(u64::from(OFFSET_MAX_US)) as u16,
        };
        if in_vehicle {
            let (steering, throttle, brake) = controls_at(&self.r.trace, ms, duration);
            let pose = VehiclePose {
                flags: vehicle_flags::CONTROLS | vehicle_flags::ENGINE | vehicle_flags::LIGHTS,
                position: [s.position[0], s.position[1], s.position[2] - VEHICLE_BELOW_M],
                rotation: [0, 0, angle_from_radians(s.heading)],
                velocity: s.velocity.map(cm_per_second),
                steering,
                throttle,
                brake,
                ..VehiclePose::default()
            };
            if !self.asked {
                self.asked = true;
                if let Some(model) = self.r.vehicle {
                    sync.drive(self.player, NetId::NONE, model, -1, Pose::Vehicle(pose));
                    tracing::info!("joueur d'essai : il monte dans un véhicule {model:#x} (tour {lap})");
                }
            }
            if let Some((netid, epoch, sequence)) = self.vehicle.as_mut() {
                if *sequence == 0 {
                    sync.vehicle_look(self.player, *netid, VEHICLE_LOOK);
                }
                *sequence = sequence.wrapping_add(1);
                sync.pose(self.player, Pose::Vehicle(VehiclePose { header: header(*netid, *epoch, *sequence), ..pose }));
            }
        }
        if !in_vehicle {
            let from = if ms < self.doors_ms { 0 } else { self.doors_ms };
            for &(_, door, ratio) in self.r.doors.iter().filter(|(at, ..)| (from..ms).contains(at)) {
                sync.door(self.player, door, (h.us / 1000) as u32, ratio);
            }
            self.doors_ms = ms;
        }
        self.sequence = self.sequence.wrapping_add(1);
        let flags = if in_vehicle { 0 } else { s.flags | self.weapon_flags(ms, duration) };
        // À la fin de sa visée, il recharge (une fois par tour).
        let reload_at = (AIM_TO * duration as f32) as u64;
        if self.r.weapon != 0 && !in_vehicle && ms >= reload_at && self.reloaded != Some(lap) {
            self.reloaded = Some(lap);
            sync.act(self.player, macca_sync::acts::RELOAD);
            tracing::info!("joueur d'essai : il recharge (tour {lap})");
        }
        // À pied, il tue chaque passant d'un joueur qu'il voit, un par seconde : les simplifiés par la distance aussi.
        let second = h.us / 1_000_000;
        if self.r.hit_npc && !in_vehicle && self.npc_hit != Some(second) {
            self.npc_hit = Some(second);
            let npc = self.seen.iter().find(|&(id, &k)| k == KIND_PED && Some(*id) != self.ped && !self.players.contains(id) && !self.npcs_hit.contains(id)).map(|(&id, _)| id);
            if let Some(npc) = npc {
                self.npcs_hit.insert(npc);
                sync.hit(self.player, npc, NPC_DAMAGE, self.r.weapon);
                tracing::info!("joueur d'essai : il touche le passant {npc:?} ({NPC_DAMAGE} points, tour {lap})");
            }
        }
        let turn = h.us / 1000 / PUNCH_EVERY_MS;
        // Une série de PUNCH_SERIES coups, une pause aussi longue.
        if self.r.punch && !in_vehicle && self.punched != turn {
            self.punched = turn;
            if (turn / PUNCH_SERIES).is_multiple_of(2)
                && let Some(&player) = self.players.iter().next() {
                sync.strike(self.player, player, PUNCHES[(turn % 2) as usize]);
            }
        }
        // Mort à `dev_robotDie` ms de son tour à pied, à terre là où il est tombé.
        let died = self.r.die.filter(|&at| !in_vehicle && (at..at + DEAD_MS).contains(&ms));
        if died.is_some() != self.dead {
            self.dead = died.is_some();
            tracing::info!("joueur d'essai : {} (tour {lap})", if self.dead { "il meurt" } else { "il revit" });
        }
        let s = died.map_or(s, |at| Sample { velocity: [0.0; 3], flags: 0, ..sample_at(&self.r.trace, at) });
        let turning = (self.r.turn && !in_vehicle && died.is_none()).then(|| turn_at(&self.r.trace, ms, duration)).flatten();
        match self.r.clip.zip(turning.filter(|(_, aims)| !aims)) {
            Some(((dict, clip), _)) => {
                if self.clip_told.is_none_or(|at| ms >= at + CLIP_AGAIN_MS) {
                    self.clip_told = Some(ms);
                    let since = (ms - (duration - TURN_MS)) as f32 / 1000.0;
                    let (phase, flags) = ((since / CLIP_S).fract(), macca_sync::clip_flags::LOOP);
                    sync.clip(self.player, Clip { dict, clip, phase, speed: 1.0 / CLIP_S, rate: 1.0, filter: 0, flags });
                    tracing::info!("joueur d'essai : son animation {dict:08x}/{clip:08x} à {phase:.2} (tour {lap})");
                }
            }
            None if self.clip_told.take().is_some() => sync.clip(self.player, Clip::NONE),
            None => {}
        }
        let flags = turning.map_or(flags, |(_, aims)| if aims && self.r.weapon != 0 { macca_sync::flags::AIM } else { 0 });
        let s = turning.map_or(s, |(t, _)| t);
        sync.pose(
            self.player,
            Pose::Ped(PedPose {
                header: header(ped, 1, self.sequence),
                flags: if died.is_some() { 0 } else { flags },
                gait: if died.is_some() { Gait::Dead } else if in_vehicle { Gait::Still } else { s.gait },
                heading: heading_from_radians(s.heading),
                position: s.position,
                velocity: s.velocity.map(cm_per_second),
            }),
        );
    }

    fn arrive(&mut self, sync: &Handle, h: TickTime) -> Option<NetId> {
        sync.arrival(self.player, 0)?;
        let ped = sync.ped(self.player)?;
        sync.set_ped_model(self.player, self.r.model);
        sync.look(self.player, self.r.outfit, self.r.weapon);
        tracing::info!(
            "joueur d'essai : il arrive ({ped:?}, modèle {:#x}, tenue {:#x}, arme {:#x}, véhicule {:?}, trace de {} poses)",
            self.r.model,
            self.r.outfit,
            self.r.weapon,
            self.r.vehicle,
            self.r.trace.len()
        );
        self.ped = Some(ped);
        self.arrived_us = h.us;
        self.start_us = h.us;
        Some(ped)
    }

    /// Arme en main : il vise sur une part de chaque tour à pied, et tire à intervalles réguliers.
    fn weapon_flags(&self, ms: u64, duration: u64) -> u8 {
        if self.r.weapon == 0 {
            return 0;
        }
        let part = ms as f32 / duration as f32;
        if !(AIM_FROM..AIM_TO).contains(&part) {
            return 0;
        }
        let since = ms - (AIM_FROM * duration as f32) as u64;
        flags::AIM | if since % SHOT_EVERY_MS < SHOT_HELD_MS { flags::SHOOT } else { 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRACE: &str = "0 0 0 1 0 0 0 0 0 0\n1000 10 0 1 0 10 0 0 3 1\n2000 20 0 1 0 10 0 0 3\n";

    #[test]
    fn it_turns_on_the_spot_at_the_end_of_a_lap() {
        let trace = parse("0 0 0 0 0 0 0 0 0\n20000 10 0 0 1 0 0 0 0\n").unwrap();
        assert!(turn_at(&trace, 7_900, 20_000).is_none(), "pas encore");
        let (a, aims) = turn_at(&trace, 8_000, 20_000).unwrap();
        assert!((a.position[0] - 4.0).abs() < 1e-4 && a.gait == Gait::Still && !aims);
        let (b, _) = turn_at(&trace, 10_500, 20_000).unwrap();
        assert!((b.heading - a.heading - std::f32::consts::FRAC_PI_2).abs() < 1e-5, "un quart de tour après 2 s");
        assert!(turn_at(&trace, 15_000, 20_000).unwrap().1, "il vise sur la seconde moitié");
    }

    #[test]
    fn its_controls_follow_the_trace() {
        let trace = parse("0 0 0 0 0 0 0 0 0\n1000 10 0 0 0 10 0 0 3\n2000 20 0 0 0.5 10 0 0 3\n3000 20 0 0 0.5 0 0 0 0\n").unwrap();
        // À l'arrêt : freiné.
        assert_eq!(controls_at(&trace, 0, 3000), (0, 0, 255));
        // En ligne droite à vitesse tenue : l'accélérateur, ni volant ni frein.
        let (steer, throttle, brake) = controls_at(&trace, 1200, 3000);
        assert_eq!((steer, brake), (0, 0));
        assert!(throttle as i8 > 30, "{throttle}");
        // Le virage à gauche qui vient : le volant à gauche.
        assert!(controls_at(&trace, 1900, 3000).0 > 0);
    }

    #[test]
    fn a_trace_is_read_and_sampled() {
        let t = parse(TRACE).unwrap();
        assert_eq!(t.len(), 3);
        assert_eq!((t[1].gait, t[1].flags, t[2].flags), (Gait::Sprint, 1, 0));
        let s = sample_at(&t, 1500);
        assert_eq!(s.position, [15.0, 0.0, 1.0]);
        assert_eq!(sample_at(&t, 5000).position, [20.0, 0.0, 1.0]);
        assert!(parse("0 0 0").is_err());
        assert!(parse("10 0 0 0 0 0 0 0 0\n5 0 0 0 0 0 0 0 0").is_err());
    }

    #[test]
    fn settings_from_convars() {
        let path = std::env::temp_dir().join(format!("macca-robot-{}.txt", std::process::id()));
        std::fs::write(&path, TRACE).unwrap();
        let c = |v: &[(&str, &str)]| -> Vec<(String, String, bool)> { v.iter().map(|(n, x)| ((*n).into(), (*x).into(), false)).collect() };
        assert_eq!(settings(&c(&[])).unwrap(), None);
        let p = path.to_string_lossy().to_string();
        let r = settings(&c(&[("dev_robot", &p), ("dev_robotVehicle", "0x10"), ("dev_robotWeapon", "weaponspec_pistol_service_default")])).unwrap().unwrap();
        assert_eq!((r.model, r.vehicle, r.outfit), (LUCIA, Some(16), 0));
        assert_eq!(r.weapon, macca_world::joaat("weaponspec_pistol_service_default"));
        let r = settings(&c(&[("dev_robot", &p), ("dev_robotDie", "40000"), ("dev_robotHitNpc", "1"), ("dev_robotTurn", "1")])).unwrap().unwrap();
        assert_eq!((r.die, r.hit_npc, r.turn), (Some(40_000), true, true));
        assert!(settings(&c(&[("dev_robot", &p), ("dev_robotOutfit", "bleu")])).is_err());
        assert!(settings(&c(&[("dev_robot", "nulle-part.txt")])).is_err());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn it_aims_and_shoots_on_part_of_a_lap() {
        let mut r = Robot::new(settings_with_weapon(), 0);
        assert_eq!(r.weapon_flags(100, 10_000), 0, "avant la visée");
        assert_eq!(r.weapon_flags(2_050, 10_000), flags::AIM | flags::SHOOT, "un tir au début");
        assert_eq!(r.weapon_flags(2_400, 10_000), flags::AIM);
        assert_eq!(r.weapon_flags(3_550, 10_000), flags::AIM | flags::SHOOT, "le tir suivant");
        assert_eq!(r.weapon_flags(5_000, 10_000), 0, "après la visée");
        r.r.weapon = 0;
        assert_eq!(r.weapon_flags(2_050, 10_000), 0, "sans arme");
    }

    fn settings_with_weapon() -> RobotSettings {
        RobotSettings { trace: parse(TRACE).unwrap(), model: LUCIA, vehicle: None, outfit: 0, weapon: 1, copy_clothes: false, vehicle_first: false, die: None, leave: None, hit_npc: false, punch: false, turn: false, jack: 0, doors: Vec::new(), clip: None, mirror: None, population: false, first: false, lead: false, count: 1 }
    }
}
