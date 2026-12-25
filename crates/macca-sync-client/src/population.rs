//! La population partagée par zones : le serveur dit à chacun qui fournit sa population (`Source`). Trois rôles :
//! - **fournisseur** : il publie ce que son jeu fait vivre autour de lui et de ceux qui le suivent ; le serveur le numérote à son nom
//!   (`Spawn`, `Spawned`), les autres le voient en marionnettes et en copies ;
//! - **receveur** : il ne publie rien ; sa population est coupée (par les densités du moteur, cachée puis effacée : [`super::suppress`]),
//!   sauf ses animaux ; il montre les copies de celle de son fournisseur ;
//! - **local** (`population_mode local`, ou pas encore de source) : sa population aux densités du serveur, rien de partagé.
//!
//! Seule la population du jeu se partage ainsi ([`shareable`]) ; les animaux restent chez chacun. Une entité qu'un script crée pour tous suit ses propres
//! règles ([`scripted`]).

mod scripted;
pub use scripted::{Sharing, is_an_object};
pub(crate) use scripted::{PACE_STEPS, style_of};

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use super::controls;
use super::game::{self, Ref};
use super::game::pools::{self, PED_POOL, VEHICLE_POOL, world_position};
use super::suppress::{Kinds, Suppress};
use macca_sync::{EntityMessage, Gait, Header, KIND_PED, KIND_VEHICLE, NetId, PartChanges, PedPose, Pose, VehicleLook, VehiclePose, VehicleWear, cm_per_second, heading_from_radians};

/// Partagé : à moins de SHARE_M de moi ou d'un joueur qui me suit, quand un autre joueur est à moins de PLAYERS_M ; gardé jusqu'à
/// LEAVE_M.
const SHARE_M: f32 = 120.0;
const LEAVE_M: f32 = 150.0;
const PLAYERS_M: f32 = 300.0;
/// Au plus, par genre, et de nouvelles demandes par passage (un suiveur qui arrive attend toute la rue d'un coup). Les garées ont
/// leur plafond à part : immobiles, elles ne coûtent presque rien une fois nées, et sans elles la rue du receveur est vide (24
/// garées sur 32 à 90 m restaient au fournisseur). Ensemble : POPULATION_SLOTS.
const MAX_PEDS: usize = 64;
const MAX_VEHICLES: usize = 32;
const MAX_PARKED: usize = 64;
const _: () = assert!(MAX_PEDS + MAX_VEHICLES + MAX_PARKED == macca_link::table::POPULATION_SLOTS);
const NEW_PER_SCAN: usize = 48;
/// Le classement : ce qui était déjà partagé compte STICKY_M plus près (les garées PARKED_STICKY_M) ; les passants à pied après les
/// véhicules et leurs occupants, les garées après la circulation et seulement jusqu'à PARKED_SHARE_M.
const STICKY_M: f32 = 20.0;
const PARKED_STICKY_M: f32 = 60.0;
const WALKER_RANK_M: f32 = 1000.0;
const PARKED_RANK_M: f32 = 300.0;
const PARKED_SHARE_M: f32 = 90.0;
/// Les tables relues toutes les SCAN_MS ; les places des personnages toutes les SEATS_MS (un passant tiré de sa voiture) ; une pose
/// publiée toutes les WRITE_MS au plus (STILL_MS si rien ne bouge) ; la tenue relue toutes les LOOK_MS ; une demande sans réponse
/// oubliée après ASK_MS.
const SCAN_MS: u64 = 1000;
const SEATS_MS: u64 = 250;
const WRITE_MS: u64 = 100;
/// Loin de tout autre joueur, une pose part moins souvent : personne n'y voit la différence, et le débit montant va à mon personnage.
const FAR_M: [(f32, u64); 2] = [(40.0, WRITE_MS), (80.0, 2 * WRITE_MS)];
const FARTHEST_MS: u64 = 4 * WRITE_MS;
/// Les feux, le klaxon et la sirène d'un véhicule de ma population.
const SIGNALS_MS: u64 = 500;
const STILL_MS: u64 = 1000;
const STOP_MS: u64 = 200;
/// L'état d'une voiture relu ; illisible à sa naissance, réessayé plus tôt.
const CAR_LOOK_MS: u64 = 5000;
const FIRST_LOOK_MS: u64 = 250;
const LOOK_MS: u64 = 10_000;
const ASK_MS: u64 = 5000;
/// Un NetId rendu au serveur ne me revient pas avant ce délai : un `Ownership` en route pour lui est ignoré.
const RETURNED_MS: u64 = 10_000;
const RETURNED_MAX: usize = 512;
/// Les personnages joués de l'histoire : jamais partagés comme des passants.
const PLAYED: [&str; 2] = ["player_story000_00", "player_story000_01"];
/// Les types de population des scripts dans le jeu. Relevé au banc : 8 pour la seule entité de script, 6 pour les 107 véhicules
/// garés ou roulants et une partie des passants ; 7, le « permanent » du jeu précédent décalé, par prudence.
const SCRIPT_ORIGINS: [u32; 2] = [7, 8];
/// `MACCA_POPULATION_BENCH=1` : le relevé du banc, toutes les BENCH_MS, jusqu'à BENCH_M de moi.
const BENCH_MS: u64 = 2000;
const BENCH_M: f32 = 150.0;

fn bench_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("MACCA_POPULATION_BENCH").is_some())
}

/// `MACCA_POPULATION_SHARE_SCRIPTED=1`, au banc seulement : les entités des scripts se partagent comme la population (un passant
/// au volant créé par une ressource, tiré dehors par l'autre joueur : aucune ressource ne crée de passant partagé).
fn share_scripted() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("MACCA_POPULATION_SHARE_SCRIPTED").is_some_and(|v| v == "1"))
}

/// Ce que le jeu dit d'une entité, pour savoir si elle se partage.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Traits {
    pub kind: u8,
    pub origin: Option<u32>,
    pub mission: bool,
    pub human: bool,
    /// Le modèle d'un personnage joué (les deux de l'histoire, le mien), ou le compagnon de l'histoire.
    pub played: bool,
    /// Une copie que j'ai reprise : elle est à nous, donc « de mission », mais de la population.
    pub inherited: bool,
}

/// La population du jeu seulement : jamais une entité des scripts (sauf une reprise), un animal, un oiseau ni un personnage joué.
pub(super) fn shareable(t: &Traits) -> bool {
    if t.inherited {
        return true;
    }
    if t.mission || t.origin.is_some_and(|o| SCRIPT_ORIGINS.contains(&o)) {
        return false;
    }
    t.kind != KIND_PED || (t.human && !t.played)
}

/// Qui fait vivre la population (`population_mode`, un `setr` du serveur) : partagée par le serveur (par défaut), ou chacun la sienne.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Shared,
    Local,
}

impl Mode {
    pub fn read(text: &str) -> Option<Mode> {
        match text.trim().to_ascii_lowercase().as_str() {
            "shared" => Some(Mode::Shared),
            "local" => Some(Mode::Local),
            _ => None,
        }
    }
}

/// Les réglages du serveur pour la population, relus toutes les RULES_MS : un `setr` peut changer en cours de partie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rules {
    pub mode: Mode,
    /// Les densités, de 0 (personne) à 1 (comme le jeu) : passants, circulation, garées.
    pub densities: [f32; 3],
}

const RULES_MS: u64 = 1000;
/// Les convars des densités, dans l'ordre de [`Rules::densities`].
const DENSITIES: [&str; 3] = ["population_pedDensity", "population_vehicleDensity", "population_parkedVehicleDensity"];

impl Default for Rules {
    fn default() -> Rules {
        Rules { mode: Mode::Shared, densities: [1.0; 3] }
    }
}

impl Rules {
    /// Une convar absente, illisible ou pas encore lisible garde la valeur d'avant.
    pub fn read(previous: Rules, convar: impl Fn(&str) -> Option<String>) -> Rules {
        let mode = convar("population_mode").as_deref().and_then(Mode::read).unwrap_or(previous.mode);
        let density = |k: usize| {
            convar(DENSITIES[k]).and_then(|t| t.trim().parse::<f32>().ok()).filter(|v| v.is_finite()).map_or(previous.densities[k], |v| v.clamp(0.0, 1.0))
        };
        Rules { mode, densities: [density(0), density(1), density(2)] }
    }
}

/// Mon rôle dans la population.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Partagée, mais le serveur n'a pas encore dit ma source : comme `Local`.
    Unknown,
    /// Chacun la sienne : aux densités du serveur, rien de partagé.
    Local,
    /// Je fournis la population de ma zone.
    Provider,
    /// Je reçois celle d'un autre.
    Receiver,
}

/// Le rôle, du mode du serveur et de ma source (`Source` : le personnage de mon fournisseur ; nul : personne).
pub(super) fn role_of(mode: Mode, source: Option<NetId>, me: Option<NetId>) -> Role {
    match (mode, source, me) {
        (Mode::Local, ..) => Role::Local,
        (Mode::Shared, Some(p), _) if p.is_none() => Role::Local,
        (Mode::Shared, Some(p), Some(m)) if p == m => Role::Provider,
        (Mode::Shared, Some(_), Some(_)) => Role::Receiver,
        (Mode::Shared, ..) => Role::Unknown,
    }
}

/// Un receveur laisse naître cette part de la foule de son jeu : la coupe en retire les passants et lui laisse ses animaux, que
/// le partage n'envoie pas. Mesuré au banc : 36 animaux pour 0,4 image/s à la moitié, 113 pour 3 images/s en entier. Partagés,
/// ils prenaient la place des passants (57 → 13).
const OWN_ANIMALS: f32 = 0.5;

/// Les densités données au moteur : celles du serveur ; pour un receveur (la population vient de son fournisseur), de quoi garder ses
/// animaux.
pub(super) fn densities_for(rules: &Rules, role: Role) -> [f32; 3] {
    if role == Role::Receiver { [rules.densities[0] * OWN_ANIMALS, 0.0, 0.0] } else { rules.densities }
}

/// Les garées ne sont plus coupées depuis REFILL_MS : le jeu les refait, une fois. Un rôle qui change encore entre-temps repousse ou annule.
const REFILL_MS: u64 = 1500;
fn refill_due(was_cut: &mut bool, due: &mut Option<u64>, cut: bool, now_ms: u64) -> bool {
    if std::mem::replace(was_cut, cut) && !cut {
        *due = Some(now_ms + REFILL_MS);
    } else if cut {
        *due = None;
    }
    due.take_if(|at| now_ms >= *at).is_some()
}

/// Ce qui se coupe dans mon jeu : tout chez un receveur ; sinon, ce dont la densité vaut 0 (elle ne fait qu'arrêter les naissances).
pub(super) fn cut_for(rules: &Rules, role: Role) -> Kinds {
    if role == Role::Receiver {
        return Kinds::ALL;
    }
    let [peds, traffic, parked] = rules.densities.map(|d| d <= 0.0);
    Kinds { peds, traffic, parked }
}

/// Le modèle d'un personnage joué : le mien, ou celui d'un des deux de l'histoire.
fn played(model: u64, mine: Option<u64>) -> bool {
    Some(model) == mine || crate::models::joaat_of(model).is_some_and(|j| PLAYED.iter().any(|name| super::joaat(name) == j))
}

/// Le classement d'un candidat au partage : plus petit, partagé d'abord.
pub(super) fn rank(kind: u8, d: f32, known: bool, aboard: bool, parked: bool) -> Option<f32> {
    if kind == KIND_PED {
        return Some(d - if known { STICKY_M } else { 0.0 } + if aboard { 0.0 } else { WALKER_RANK_M });
    }
    if parked {
        return (known || d <= PARKED_SHARE_M).then_some(d - if known { PARKED_STICKY_M } else { 0.0 } + PARKED_RANK_M);
    }
    Some(d - if known { STICKY_M } else { 0.0 })
}

/// Ce que la population demande au réseau.
pub trait Link {
    fn send(&self, m: &EntityMessage) -> bool;
    /// La case locale `slot` (POPULATION_FIRST et suivantes) ; `None` : vidée.
    fn write(&self, slot: usize, pose: Option<&Pose>);
}

/// Ce que le réseau dit de mes alentours, à chaque image.
pub struct Around<'a> {
    pub me: Ref,
    pub my_id: Option<NetId>,
    /// Les personnages des autres joueurs, et leur place.
    pub players: &'a [(NetId, [f32; 3])],
    /// Le réseau : mes marionnettes, les copies, mes véhicules, ceux qui partent.
    pub exclude: &'a [Ref],
    /// Les marionnettes des personnages (pour l'ombre des entités des scripts).
    pub copies: &'a [Ref],
    pub vehicles: &'a dyn Fn(Ref) -> Option<NetId>,
    /// Le véhicule où je suis (s'il est partagé, sa pose part à chaque image).
    pub inside: Option<Ref>,
    /// L'heure commune, en ms.
    pub time_ms: u32,
}

enum State {
    Asked { token: u32, since_ms: u64 },
    Live { netid: NetId, epoch: u32, slot: usize },
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Motion {
    position: [f32; 3],
    rotation: [i16; 3],
    velocity: [i16; 3],
    gait: Option<Gait>,
    flags: u8,
}

impl Motion {
    fn refresh_after(&self, previous: Option<Self>) -> u64 {
        let Some(before) = previous else { return STILL_MS };
        let stopped = match (before.gait, self.gait) {
            (Some(a), Some(b)) => b.stopped_after(a),
            (None, None) => {
                let moving = |v: [i16; 3]| v.iter().any(|c| c.unsigned_abs() >= 30);
                moving(before.velocity) && !moving(self.velocity)
            }
            _ => false,
        };
        if stopped { STOP_MS } else { STILL_MS }
    }

    fn of(pose: &Pose) -> Self {
        match pose {
            Pose::Ped(p) => Self {
                position: p.position, rotation: [0, 0, p.heading as i16], velocity: p.velocity, gait: Some(p.gait), flags: p.flags,
            },
            Pose::Vehicle(v) => Self {
                position: v.position, rotation: v.rotation, velocity: v.velocity, gait: None, flags: 0,
            },
        }
    }

    fn unchanged(&self, next: &Self) -> bool {
        // Le cap et les rotations emploient un tour sur 16 bits. Comparer le
        // petit arc en radians et les vitesses au pas de 10 cm/s du personnage.
        (self.gait, self.flags) == (next.gait, next.flags)
            && distance(self.position, next.position) < 0.02
            && self.velocity.iter().zip(next.velocity).all(|(&a, b)| a.abs_diff(b) < 10)
            && self.rotation.iter().zip(next.rotation).all(|(&a, b)| {
                macca_sync::angle_to_radians(a.wrapping_sub(b)).abs() < 0.01
            })
    }
}

struct Shared {
    kind: u8,
    /// Créée pour tous par un script : l'empreinte de sa ressource. Rien de la foule ne la concerne.
    script: Option<u32>,
    state: State,
    sequence: u32,
    /// Dernière lecture et prochaine confirmation si la pose reste inchangée.
    read_ms: u64,
    refresh_ms: u64,
    /// Dernière pose publiée, conservée jusqu'au prochain envoi.
    last: Option<Motion>,
    /// La place dite (le véhicule et la place), la tenue dite, et quand elle a été relue.
    seat: Option<(NetId, i8)>,
    look: Option<(u32, u32)>,
    look_ms: u64,
    /// L'apparence dite d'un véhicule.
    car_look: Option<VehicleLook>,
    car_wear: Option<VehicleWear>,
    /// Les pièces qu'un script y a changées, telles que dites, et quand elles ont été relues.
    parts: Option<PartChanges>,
    parts_ms: u64,
    /// Ce que son script a changé à son apparence, tel que dit ; et l'animation qu'il lui fait jouer.
    worn: scripted::Worn,
    clips: super::clips::Teller,
    /// Les signaux d'un véhicule (feux, klaxon…), relus toutes les SIGNALS_MS.
    signals: u16,
    signals_ms: u64,
    /// Le dernier tir d'un personnage de script se voit jusqu'à cette heure.
    shoot_until_ms: u64,
}

impl Shared {
    /// Ses gestes. Un passant ne dit que sa chute ; le personnage d'un script, tout ce qu'un joueur dit du sien.
    fn gestures(&mut self, e: Ref, now_ms: u64) -> u8 {
        use macca_sync::flags::{CROUCH, RAGDOLL, SHOOT};
        if self.script.is_none() {
            return if game::fallen(e) { RAGDOLL } else { 0 };
        }
        if game::shooting(e) {
            self.shoot_until_ms = now_ms + super::network::SHOT_HELD_MS;
        }
        let crouched = crate::body::ped_of(e).and_then(crate::body::posture_of).is_some_and(|(_, selected)| selected == 1);
        game::gesture_flags(e) | if crouched { CROUCH } else { 0 } | if now_ms < self.shoot_until_ms { SHOOT } else { 0 }
    }

    fn new(kind: u8, state: State) -> Shared {
        Shared {
            kind, script: None, state, sequence: 0, read_ms: 0, refresh_ms: 0, last: None, seat: None, look: None, look_ms: 0,
            car_look: None, car_wear: None, parts: None, parts_ms: 0, worn: Default::default(), clips: Default::default(), signals: 0, signals_ms: 0, shoot_until_ms: 0,
        }
    }
}

pub struct Population {
    /// Les entités des scripts : leurs cases libres, les réponses pas encore lues, celles qu'un autre joueur simule maintenant, et leur prochain contrôle.
    script_slots: Vec<usize>,
    answers: HashMap<Ref, Sharing>,
    handed: HashMap<NetId, scripted::Handed>,
    scripts_ms: u64,
    shared: HashMap<Ref, Shared>,
    next_token: u32,
    scan_ms: u64,
    seats_ms: u64,
    free_slots: Vec<usize>,
    checked: bool,
    /// La position lue en mémoire concorde avec la native (vérifié au premier passage) ; sinon, la native.
    memory_positions: bool,
    /// Tués par un coup avant que le jeu ne les recomplète ([`Population::condemn`]).
    condemned: HashSet<Ref>,
    /// Ce qui ne se partage pas ([`shareable`]), relevé une fois : les animaux et les oiseaux restent chez chacun (quatre
    /// entités sur dix en ville), comme les entités des scripts.
    refused: HashSet<Ref>,
    /// Les copies reprises : le jeu ne les retire jamais lui-même (elles sont à nous), ce joueur le fait quand elles s'éloignent.
    inherited: HashMap<Ref, u8>,
    /// Passées à un autre fournisseur (`Release`) : jamais repartagées.
    given: HashSet<Ref>,
    /// Les NetId rendus au serveur, et quand ; l'heure de la dernière image.
    returned: VecDeque<(NetId, u64)>,
    now_ms: u64,
    /// Les réglages du serveur, et quand ils ont été relus ; les densités données au moteur.
    rules: Rules,
    rules_ms: Option<u64>,
    /// Les garées sont coupées ; et quand le jeu refait celles que la coupe a effacées.
    parked_cut: bool,
    refill_ms: Option<u64>,
    applied: Option<[f32; 3]>,
    /// Ma source (le personnage de mon fournisseur), ceux qui reçoivent la mienne, mon rôle.
    source: Option<NetId>,
    followers: HashSet<NetId>,
    role: Role,
    /// La coupe de ma propre population.
    suppress: Suppress,
    bench_ms: u64,
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

impl Default for Population {
    fn default() -> Population {
        let first = macca_link::table::POPULATION_FIRST;
        Population {
            script_slots: scripted::script_slots(), answers: HashMap::new(), handed: HashMap::new(), scripts_ms: 0,
            shared: HashMap::new(),
            next_token: 1,
            scan_ms: 0,
            seats_ms: 0,
            free_slots: (first..first + macca_link::table::POPULATION_SLOTS).rev().collect(),
            checked: false,
            memory_positions: false,
            condemned: HashSet::new(), refused: HashSet::new(), inherited: HashMap::new(), given: HashSet::new(),
            returned: VecDeque::new(), now_ms: 0,
            rules: Rules::default(), rules_ms: None, parked_cut: false, refill_ms: None, applied: None,
            source: None, followers: HashSet::new(), role: Role::Unknown,
            suppress: Suppress::default(),
            bench_ms: 0,
        }
    }
}

impl Population {
    /// Le personnage ou le véhicule de mon jeu que porte ce NetId.
    pub fn entity_of(&self, netid: NetId) -> Option<Ref> {
        self.shared.iter().find(|(_, s)| matches!(s.state, State::Live { netid: n, .. } if n == netid)).map(|(&e, _)| e)
    }

    /// Tué par un coup alors que le jeu l'a simplifié : il part mort chez les autres en attendant de l'être vraiment.
    pub fn condemn(&mut self, e: Ref) {
        self.condemned.insert(e);
    }

    /// Son état vient de changer : relu tout de suite.
    pub fn look_again(&mut self, e: Ref) {
        if let Some(s) = self.shared.get_mut(&e) {
            s.look_ms = 0;
        }
        self.scan_ms = 0;
    }

    /// Mes passants partagés à `reach` d'un de ces endroits, du plus proche au plus lointain.
    pub fn around(&self, spots: &[[f32; 3]], reach: f32) -> Vec<(Ref, NetId)> {
        let mut all: Vec<(f32, Ref, NetId)> = self
            .shared
            .iter()
            .filter(|(_, s)| s.kind == KIND_PED)
            .filter_map(|(&e, s)| match (&s.state, s.last) {
                (State::Live { netid, .. }, Some(p)) => Some((spots.iter().map(|&at| distance(p.position, at)).fold(f32::MAX, f32::min), e, *netid)),
                _ => None,
            })
            .filter(|(d, ..)| *d <= reach)
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.into_iter().map(|(_, e, id)| (e, id)).collect()
    }

    pub fn netid_of(&self, e: Ref) -> Option<NetId> {
        match self.shared.get(&e)?.state {
            State::Live { netid, .. } => Some(netid),
            State::Asked { .. } => None,
        }
    }

    /// Mon rôle (pour le banc et les copies des voitures garées).
    pub fn role(&self) -> Role {
        self.role
    }

    /// Un Spawn déjà en vol reste l'unique création, même si le joueur vient de prendre le volant.
    /// Une réponse après expiration sera rendue au serveur par spawned.
    pub fn awaiting_vehicle(&mut self, e: Ref, now_ms: u64) -> bool {
        let Some(Shared { kind: KIND_VEHICLE, state: State::Asked { since_ms, .. }, .. }) = self.shared.get(&e) else {
            return false;
        };
        if now_ms.saturating_sub(*since_ms) <= ASK_MS {
            return true;
        }
        self.shared.remove(&e);
        false
    }

    /// Même entité et même case dans une nouvelle instance. La prochaine lecture
    /// doit pouvoir repartir même si le personnage ou la voiture est immobile.
    pub fn renew(&mut self, netid: NetId, epoch: u32) -> bool {
        for s in self.shared.values_mut() {
            if let State::Live { netid: id, epoch: current, .. } = &mut s.state
                && *id == netid
            {
                if super::network::renew_epoch(current, &mut s.sequence, epoch) {
                    s.last = None;
                    s.read_ms = 0;
                }
                return true;
            }
        }
        false
    }

    /// La source d'un joueur (`Source`) : la mienne, ou celle d'un autre (il me suit, ou plus).
    pub fn source(&mut self, ped: NetId, provider: NetId, me: Option<NetId>) {
        if Some(ped) == me {
            self.source = Some(provider);
        } else if me.is_some() && Some(provider) == me {
            if self.followers.insert(ped) {
                // Il attend toute la rue d'un coup.
                self.scan_ms = 0;
            }
        } else {
            self.followers.remove(&ped);
        }
    }

    /// Les densités, posées par les accroches du moteur à chaque changement : la seule coupe qu'un script ne défait pas.
    fn apply_densities(&mut self, wanted: [f32; 3]) {
        if self.applied == Some(wanted) {
            return;
        }
        let [peds, traffic, parked] = wanted;
        if crate::entry::population(peds, traffic, parked) {
            tracing::info!(target: "macca_bridge", "population : densités {peds} (passants), {traffic} (circulation), {parked} (garées)");
        } else if self.applied.is_none() {
            tracing::warn!(target: "macca_bridge", "population : moteur d'avant la version 3, les densités du serveur ne se posent pas");
        }
        self.applied = Some(wanted);
    }

    /// Rendue au serveur, qui la retire pour tous ; notée pour ne pas la reprendre.
    pub fn give_back(&mut self, link: &dyn Link, netid: NetId) {
        link.send(&EntityMessage::Despawn { netid });
        if self.returned.len() >= RETURNED_MAX {
            self.returned.pop_front();
        }
        self.returned.push_back((netid, self.now_ms));
    }

    /// Je viens de la rendre : un `Ownership` pour elle est ignoré.
    pub fn returned(&self, netid: NetId) -> bool {
        self.returned.iter().any(|&(n, at)| n == netid && self.now_ms < at + RETURNED_MS)
    }

    /// Une copie que ce joueur reprend (son fournisseur est parti, ou il fournit maintenant cette rue) : elle est de sa population, à sa
    /// place, sous ce mandat.
    pub fn inherit(&mut self, link: &dyn Link, e: Ref, kind: u8, netid: NetId, epoch: u32) -> bool {
        self.inherited.insert(e, kind);
        self.given.remove(&e);
        let Some(slot) = self.free_slots.pop() else {
            self.give_back(link, netid);
            return false;
        };
        self.shared.insert(e, Shared::new(kind, State::Live { netid, epoch, slot }));
        true
    }

    /// Passée à un autre fournisseur (`Release`) : je ne la publie plus, et ne la repartage jamais.
    pub fn release(&mut self, link: &dyn Link, netid: NetId) -> bool {
        let Some(e) = self.entity_of(netid) else { return false };
        if self.shared.get(&e).is_some_and(|s| s.script.is_some()) {
            self.hand_off(link, e, false);
            return true;
        }
        if let Some(Shared { state: State::Live { slot, .. }, .. }) = self.shared.remove(&e) {
            self.vacate(link, slot);
        }
        self.condemned.remove(&e);
        self.given.insert(e);
        true
    }

    /// Les reprises et les cédées qui sont loin de moi partent : le jeu ne retirerait jamais les reprises (elles sont à nous).
    fn let_go(&mut self, here: [f32; 3]) {
        let (shared, given) = (&self.shared, &mut self.given);
        self.inherited.retain(|&e, &mut kind| match game::coords(e) {
            None => false,
            Some(at) if distance(at, here) > LEAVE_M && !shared.contains_key(&e) => {
                if kind == KIND_PED { game::delete_ped(e) } else { game::delete_vehicle(e) }
                given.remove(&e);
                false
            }
            Some(_) => true,
        });
        self.given.retain(|&e| game::exists(e));
    }

    /// Un autre joueur en a pris la simulation (il conduit ce véhicule) : je ne le publie plus, sans le rendre au
    /// serveur ; rend l'entité du jeu, qui suivra ses poses.
    pub fn taken(&mut self, link: &dyn Link, netid: NetId) -> Option<Ref> {
        let e = self.entity_of(netid)?;
        if self.shared.get(&e).is_some_and(|s| s.script.is_some()) {
            self.hand_off(link, e, true);
        } else if let Some(Shared { state: State::Live { slot, .. }, .. }) = self.shared.remove(&e) {
            self.vacate(link, slot);
        }
        Some(e)
    }

    /// Une nouvelle session (le serveur a tout oublié) : les cases vidées, sans rien rendre ; les sources à redire.
    pub fn reset(&mut self, link: &dyn Link) {
        self.drop_all(link);
        self.drop_scripts(link, |e, kind| super::take_away(e, kind == KIND_VEHICLE));
        self.source = None;
        self.followers.clear();
    }

    /// La réponse à un `Spawn` : sa case locale ; un jeton inconnu (oublié entre-temps) est rendu au serveur.
    pub fn spawned(&mut self, link: &dyn Link, token: u32, netid: NetId, epoch: u32) {
        let Some(s) = self.shared.values_mut().find(|s| matches!(s.state, State::Asked { token: t, .. } if t == token)) else {
            self.give_back(link, netid);
            return;
        };
        match if s.script.is_some() { &mut self.script_slots } else { &mut self.free_slots }.pop() {
            Some(slot) => s.state = State::Live { netid, epoch, slot },
            None => {
                self.give_back(link, netid);
                self.shared.retain(|_, s| !matches!(s.state, State::Asked { token: t, .. } if t == token));
            }
        }
    }

    /// Toute la foule rendue au serveur, qui la retire (plus aucun autre joueur, ou chacun la sienne).
    pub fn clear(&mut self, link: &dyn Link) {
        for s in self.take_crowd() {
            if let State::Live { netid, slot, .. } = s.state {
                self.give_back(link, netid);
                self.vacate(link, slot);
            }
        }
    }

    /// Ce que je partage de la population du jeu, sans les entités des scripts.
    fn take_crowd(&mut self) -> Vec<Shared> {
        self.shared.extract_if(|_, s| s.script.is_none()).map(|(_, s)| s).collect()
    }

    /// Tout oublié sans rien rendre : le serveur s'en est déjà chargé (passé à d'autres, ou retiré).
    fn drop_all(&mut self, link: &dyn Link) {
        for s in self.take_crowd() {
            if let State::Live { slot, .. } = s.state {
                self.vacate(link, slot);
            }
        }
        let shared = &self.shared;
        self.condemned.retain(|e| shared.contains_key(e));
    }

    /// Un changement de rôle. Fournisseur qui devient receveur : le serveur a déjà passé ses entités à d'autres ou les a retirées ;
    /// ses reprises (à nous) sont effacées, le reste de sa population l'est par la coupe.
    fn become_role(&mut self, link: &dyn Link, role: Role) {
        let before = std::mem::replace(&mut self.role, role);
        tracing::info!(target: "macca_bridge", "population : {before:?} → {role:?}, {} partagées, {} me suivent", self.shared.len(), self.followers.len());
        match (before, role) {
            (Role::Provider, Role::Receiver) => {
                self.drop_all(link);
                for (e, kind) in self.inherited.drain() {
                    self.suppress.drop_ours(e, kind == KIND_VEHICLE);
                }
                self.given.clear();
            }
            (Role::Provider, _) => self.clear(link),
            (_, Role::Provider) => self.scan_ms = 0,
            _ => {}
        }
    }

    /// À chaque image : les réglages et le rôle, la coupe de ma population, et, fournisseur, le partage (les tables relues toutes les
    /// SCAN_MS, les places toutes les SEATS_MS, les poses publiées).
    pub fn update(&mut self, link: &dyn Link, a: &Around, tick: (u32, u16), now_ms: u64) {
        self.now_ms = now_ms;
        if self.rules_ms.is_none_or(|at| now_ms >= at + RULES_MS) {
            self.rules_ms = Some(now_ms);
            let rules = Rules::read(self.rules, macca_resources::convar_client);
            if rules != self.rules {
                tracing::info!(target: "macca_bridge", "population : réglages du serveur {rules:?}");
                self.rules = rules;
            }
        }
        let role = role_of(self.rules.mode, self.source, a.my_id);
        if role != self.role {
            self.become_role(link, role);
        }
        self.apply_densities(densities_for(&self.rules, role));
        let cut = cut_for(&self.rules, role);
        if refill_due(&mut self.parked_cut, &mut self.refill_ms, cut.parked, now_ms) {
            tracing::info!(target: "macca_bridge", "population : les voitures garées reviennent");
            game::crowd::fill_vehicles();
        }
        self.tend_scripts(link, now_ms);
        let (shared, inherited) = (&self.shared, &self.inherited);
        self.suppress.update(cut, a.me, a.exclude, &|e| shared.contains_key(&e) || inherited.contains_key(&e), a.copies, now_ms);
        let others: Vec<[f32; 3]> = a.players.iter().map(|p| p.1).collect();
        if role == Role::Provider && now_ms >= self.scan_ms + SCAN_MS {
            self.scan_ms = now_ms;
            let _c = super::cost::section("pop. relevé");
            let centers: Vec<[f32; 3]> = a.players.iter().filter(|p| self.followers.contains(&p.0)).map(|p| p.1).collect();
            self.scan(link, a.me, &others, &centers, a.exclude, cut, now_ms);
        } else if role != Role::Provider && !self.inherited.is_empty() && now_ms >= self.scan_ms + SCAN_MS {
            self.scan_ms = now_ms;
            if let Some(here) = game::coords(a.me) {
                self.let_go(here);
            }
        }
        if now_ms >= self.seats_ms + SEATS_MS {
            self.seats_ms = now_ms;
            let _c = super::cost::section("pop. états");
            self.states(link, a.vehicles, now_ms);
        }
        // Les animations de mes personnages de script, lues aussi souvent que les miennes.
        for (&e, s) in self.shared.iter_mut().filter(|(_, s)| s.script.is_some() && s.kind == KIND_PED) {
            if let State::Live { netid, .. } = s.state {
                s.clips.tell(e, now_ms, |clips| link.send(&EntityMessage::Clips { ped: netid, time_ms: a.time_ms, clips }));
            }
        }
        // Sa couleur tout de suite après son numéro : dite au relevé suivant, elle arrivait après la naissance de la copie,
        // refaite alors une seconde fois.
        for (&e, s) in self.shared.iter_mut().filter(|(_, s)| s.kind == KIND_VEHICLE && s.car_look.is_none() && now_ms >= s.look_ms + FIRST_LOOK_MS) {
            if let State::Live { netid, .. } = s.state {
                tell_car(link, e, s, netid, now_ms);
            }
        }
        let _c = super::cost::section("pop. poses");
        self.publish(link, &others, a.inside, tick, now_ms);
        if bench_on() && now_ms >= self.bench_ms + BENCH_MS {
            self.bench_ms = now_ms;
            self.bench(a);
        }
    }

    /// Le relevé du banc (`MACCA_POPULATION_BENCH=1`), au journal : mon rôle et ma source, ce que je partage, ce que la coupe a
    /// retiré depuis le relevé d'avant, et ce que mon jeu fait vivre sans le partager à BENCH_M de moi, par genre et par type de
    /// population (ceux du jeu sont à relever) ; les entités des scripts à part.
    fn bench(&mut self, a: &Around) {
        let Some(here) = game::coords(a.me) else { return };
        let (mut types, mut scripts, mut total) = (BTreeMap::new(), 0, 0);
        for (kind, pool) in [(KIND_PED, PED_POOL), (KIND_VEHICLE, VEHICLE_POOL)] {
            for address in pools::alive(pool) {
                if world_position(address).is_none_or(|at| distance(at, here) > BENCH_M) {
                    continue;
                }
                let e = crate::script::reference(address);
                if e == [0; 2] || e == a.me || a.exclude.contains(&e) || self.shared.contains_key(&e) {
                    continue;
                }
                let label = if kind == KIND_VEHICLE { "véhicule" } else if game::crowd::human(e) { "passant" } else { "animal" };
                scripts += u32::from(game::crowd::mission(e));
                *types.entry((label, game::crowd::origin(e).unwrap_or(u32::MAX))).or_insert(0u32) += 1;
                total += 1;
            }
        }
        let live = |k: u8| self.shared.values().filter(|s| s.kind == k && matches!(s.state, State::Live { .. })).count();
        let cut = std::mem::take(&mut self.suppress.cut);
        let types: Vec<String> = types.iter().map(|((label, t), n)| format!("{label} {t} : {n}")).collect();
        tracing::info!(target: "macca_bridge", "population (banc) : {:?}, source {:?}, {} me suivent ; partagées {} passants, {} véhicules ; coupées {} passants, {} véhicules ; à moi à {BENCH_M} m : {total}, dont {scripts} des scripts ; types : {}",
            self.role, self.source, self.followers.len(), live(KIND_PED), live(KIND_VEHICLE), cut.0, cut.1, types.join(", "));
    }

    /// Fournisseur : ce que mon jeu fait vivre autour de moi et de ceux qui me suivent (`centers`), partagé au serveur.
    #[allow(clippy::too_many_arguments)]
    fn scan(&mut self, link: &dyn Link, me: Ref, others: &[[f32; 3]], centers: &[[f32; 3]], exclude: &[Ref], cut: Kinds, now_ms: u64) {
        let Some(here) = game::coords(me) else { return };
        if !self.inherited.is_empty() || !self.given.is_empty() {
            self.let_go(here);
        }
        if centers.is_empty() && !others.iter().any(|&p| distance(p, here) <= PLAYERS_M) {
            if self.shared.values().any(|s| s.script.is_none()) {
                tracing::info!(target: "macca_bridge", "population : plus aucun joueur près de moi, je ne partage plus rien");
                self.clear(link);
            }
            return;
        }
        if !self.checked {
            // Une adresse de la table donne la même référence que celle d'un script : sinon mes marionnettes ne
            // seraient pas reconnues et repartiraient chez leur joueur. La position en mémoire, celle de la native.
            self.checked = true;
            let address = pools::player();
            let player = address.map(crate::script::reference);
            tracing::info!(target: "macca_bridge", "population : référence d'une adresse {}", if player == Some(me) { "identique à celle des scripts" } else { "DIFFÉRENTE de celle des scripts" });
            let in_memory = address.and_then(world_position);
            self.memory_positions = in_memory.is_some_and(|p| distance(p, here) < 0.5);
            tracing::info!(target: "macca_bridge", "population : position en mémoire {in_memory:.2?}, native {here:.2?} : {}", if self.memory_positions { "lue en mémoire" } else { "lue par la native" });
        }
        let spots: Vec<[f32; 3]> = std::iter::once(here).chain(centers.iter().copied()).collect();
        let nearest = |p: [f32; 3]| spots.iter().map(|&c| distance(p, c)).fold(f32::MAX, f32::min);
        // Les candidats : (référence, genre, classement).
        let mut wanted: Vec<(Ref, u8, f32, bool)> = Vec::new();
        let mut refused = HashSet::new();
        let (mine, partner) = (game::model(me), game::partner_ped());
        for (kind, k) in [(KIND_PED, PED_POOL), (KIND_VEHICLE, VEHICLE_POOL)] {
            for address in pools::alive(k) {
                // Assez près d'abord (en mémoire, sans native) ; la référence et le reste, pour ceux-là seulement.
                let near = if self.memory_positions { world_position(address).map(nearest) } else { None };
                if near.is_some_and(|d| d > LEAVE_M) {
                    continue;
                }
                let e = crate::script::reference(address);
                if e == [0; 2] || e == me || exclude.contains(&e) || self.given.contains(&e) {
                    continue;
                }
                let Some(d) = near.or_else(|| game::coords(e).map(nearest)) else { continue };
                let known = self.shared.get(&e);
                if known.is_some_and(|s| s.script.is_some()) {
                    continue;
                }
                let known = known.is_some();
                if d > if known { LEAVE_M } else { SHARE_M } {
                    continue;
                }
                // Relevé une fois pour un nouveau ; un partagé que prend un script cesse de l'être.
                let inherited = self.inherited.contains_key(&e);
                let shared = if known {
                    inherited || share_scripted() || !game::crowd::mission(e)
                } else if self.refused.contains(&e) {
                    false
                } else {
                    let ped = kind == KIND_PED;
                    shareable(&Traits {
                        kind,
                        origin: if share_scripted() { None } else { game::crowd::origin(e) },
                        mission: !share_scripted() && game::crowd::mission(e),
                        human: ped && game::crowd::human(e),
                        played: ped && (Some(e) == partner || game::model(e).is_some_and(|m| played(m, mine))),
                        inherited,
                    })
                };
                if !shared {
                    refused.insert(e);
                    continue;
                }
                let (aboard, parked) = if kind == KIND_PED {
                    (game::vehicle_of(e).is_some(), false)
                } else {
                    (false, game::seat_free(e, -1) && game::velocity(e).is_none_or(|v| v[0] * v[0] + v[1] * v[1] + v[2] * v[2] < 0.25))
                };
                // Ce qu'une densité à 0 coupe ne se partage pas : la coupe l'efface.
                if (kind == KIND_PED && cut.peds) || (kind == KIND_VEHICLE && if parked { cut.parked } else { cut.traffic }) {
                    continue;
                }
                if let Some(r) = rank(kind, d, known, aboard, parked) {
                    wanted.push((e, kind, r, parked));
                }
            }
        }
        self.refused = refused;
        wanted.sort_by(|a, b| a.2.total_cmp(&b.2));
        let (mut peds, mut cars, mut parked_cars) = (0, 0, 0);
        wanted.retain(|&(_, kind, _, parked)| {
            let (count, max) = match (kind == KIND_PED, parked) {
                (true, _) => (&mut peds, MAX_PEDS),
                (false, true) => (&mut parked_cars, MAX_PARKED),
                (false, false) => (&mut cars, MAX_VEHICLES),
            };
            *count += 1;
            *count <= max
        });
        // Ceux qui sortent : rendus.
        let gone: Vec<Ref> = self.shared.iter().filter(|(e, s)| s.script.is_none() && !wanted.iter().any(|w| w.0 == **e)).map(|(&e, _)| e).collect();
        for e in gone {
            if let Some(s) = self.shared.remove(&e)
                && let State::Live { netid, slot, .. } = s.state
            {
                self.give_back(link, netid);
                self.vacate(link, slot);
            }
        }
        // Les demandes sans réponse : oubliées ; les morts annoncées de ceux qui ne sont plus partagés aussi.
        self.shared.retain(|_, s| s.script.is_some() || !matches!(s.state, State::Asked { since_ms, .. } if now_ms > since_ms + ASK_MS));
        let shared = &self.shared;
        self.condemned.retain(|e| shared.contains_key(e));
        // Ceux qui entrent : demandés au serveur, une partie par passage.
        let mut asked = 0;
        for &(e, kind, _, _) in &wanted {
            if asked >= NEW_PER_SCAN || self.free_slots.len() <= self.asked() {
                break;
            }
            if self.shared.contains_key(&e) {
                continue;
            }
            let (Some(model), Some(pose)) = (game::model(e), pose_of(e, kind)) else { continue };
            let token = self.token();
            if link.send(&EntityMessage::Spawn { token, kind, model, pose }) {
                asked += 1;
                self.shared.insert(e, Shared::new(kind, State::Asked { token, since_ms: now_ms }));
            }
        }
        if asked > 0 {
            tracing::debug!(target: "macca_bridge", "population : {asked} demandées, {} partagées", self.shared.len());
        }
    }

    fn asked(&self) -> usize {
        self.shared.values().filter(|s| s.script.is_none() && matches!(s.state, State::Asked { .. })).count()
    }

    /// La place et la tenue des personnages partagés, dites quand elles changent.
    fn states(&mut self, link: &dyn Link, vehicles: &dyn Fn(Ref) -> Option<NetId>, now_ms: u64) {
        let live: HashMap<Ref, NetId> = self
            .shared
            .iter()
            .filter_map(|(&e, s)| match s.state {
                State::Live { netid, .. } => Some((e, netid)),
                State::Asked { .. } => None,
            })
            .collect();
        for (&e, s) in self.shared.iter_mut().filter(|(_, s)| s.kind == KIND_VEHICLE) {
            let State::Live { netid, .. } = s.state else { continue };
            // Sans attendre le reste : figée en l'air, sa copie tomberait.
            if s.script.is_some() {
                s.worn.tell_frozen(link, netid, game::frozen(e));
            }
            // L'atelier : une voiture qu'un script a touchée ; reprise d'un autre avant d'avoir toutes ses pièces, elle les finit d'abord.
            if now_ms >= s.parts_ms + super::network::CAR_PARTS_MS {
                s.parts_ms = now_ms;
                if !super::vehicle_look::fit_parts(e)
                    && let Some(parts) = super::vehicle_look::part_changes(e).filter(|p| s.parts != Some(*p))
                    && link.send(&EntityMessage::VehicleParts { vehicle: netid, parts })
                {
                    s.parts = Some(parts);
                }
            }
            if s.car_look.is_some() && now_ms < s.look_ms + CAR_LOOK_MS {
                continue;
            }
            tell_car(link, e, s, netid, now_ms);
            if s.script.is_some() {
                s.worn.tell_opacity(link, netid, game::opacity(e));
            }
        }
        for (&e, s) in self.shared.iter_mut().filter(|(_, s)| s.kind == KIND_PED) {
            let State::Live { netid, .. } = s.state else { continue };
            let inside = game::vehicle_of(e).and_then(|v| live.get(&v).copied().or_else(|| vehicles(v)));
            let seat = inside.map(|v| (v, game::seat(e).unwrap_or(-1).clamp(-3, 15) as i8));
            if seat != s.seat {
                let (vehicle, place) = seat.unwrap_or((NetId::NONE, -3));
                if link.send(&EntityMessage::Seat { ped: netid, vehicle, seat: place }) {
                    s.seat = seat;
                }
            }
            // Sans attendre le reste : figé en l'air, sa copie tomberait.
            if s.script.is_some() {
                s.worn.tell_frozen(link, netid, game::frozen(e));
            }
            if now_ms >= s.look_ms + if s.script.is_some() { scripted::SCRIPT_LOOK_MS } else { LOOK_MS } || s.look.is_none() {
                s.look_ms = now_ms;
                let look = Some((game::equipped_outfit(e).unwrap_or(0), game::held_weapon(e).unwrap_or(0)));
                if look != s.look
                    && let Some((outfit, weapon)) = look
                    && link.send(&EntityMessage::Look { ped: netid, outfit, weapon })
                {
                    s.look = look;
                }
                if s.script.is_some() {
                    s.worn.tell(link, e, netid);
                }
            }
        }
    }

    /// Les poses, au plus toutes les WRITE_MS par entité (toutes les STILL_MS si elle ne bouge pas).
    fn publish(&mut self, link: &dyn Link, others: &[[f32; 3]], inside: Option<Ref>, (tick, offset_us): (u32, u16), now_ms: u64) {
        for (&e, s) in self.shared.iter_mut() {
            let State::Live { netid, epoch, slot } = s.state else { continue };
            let every_frame = inside == Some(e);
            let near = s.last.map_or(0.0, |p| others.iter().map(|&o| distance(o, p.position)).fold(f32::MAX, f32::min));
            // Depuis la dernière lecture, pas le dernier envoi : immobile, il était relu à chaque image (220 natives en ville).
            if !every_frame && now_ms < s.read_ms + pace(near) {
                continue;
            }
            s.read_ms = now_ms;
            let Some(mut pose) = pose_of(e, s.kind) else { continue };
            if let Pose::Ped(p) = &mut pose {
                p.flags = s.gestures(e, now_ms);
            }
            if self.condemned.contains(&e)
                && let Pose::Ped(p) = &mut pose
            {
                p.gait = Gait::Dead;
            }
            let here = Motion::of(&pose);
            let still = s.last.is_some_and(|last| last.unchanged(&here));
            if still && !every_frame && now_ms < s.refresh_ms {
                continue;
            }
            if let Pose::Vehicle(v) = &mut pose
                && let Some(c) = controls::read(e)
            {
                super::api::put(v, &c);
                if now_ms >= s.signals_ms + SIGNALS_MS {
                    (s.signals_ms, s.signals) = (now_ms, super::signals::read(e));
                }
                v.flags |= s.signals;
            }
            s.sequence = s.sequence.wrapping_add(1);
            *header_mut(&mut pose) = Header { netid, epoch, sequence: s.sequence, tick, offset_us };
            link.write(slot, Some(&pose));
            s.refresh_ms = now_ms.saturating_add(here.refresh_after(s.last));
            s.last = Some(here);
        }
    }
}

/// L'apparence et l'état d'une voiture partagée, s'ils ont changé.
fn tell_car(link: &dyn Link, e: Ref, s: &mut Shared, netid: NetId, now_ms: u64) {
    s.look_ms = now_ms;
    if let Some(look) = super::vehicle_look::read(e)
        && s.car_look.is_none_or(|t| super::vehicle_look::changed(&t, &look))
        && link.send(&EntityMessage::VehicleLook { vehicle: netid, look })
    {
        s.car_look = Some(look);
    }
    let wear = super::vehicle_wear::read(e);
    if s.car_wear.is_none_or(|t| super::vehicle_wear::changed(&t, &wear)) && link.send(&EntityMessage::VehicleWear { vehicle: netid, wear }) {
        s.car_wear = Some(wear);
    }
}

/// Le temps entre deux poses d'une entité à cette distance du joueur le plus proche d'elle.
fn pace(near_m: f32) -> u64 {
    FAR_M.iter().find(|(m, _)| near_m <= *m).map_or(FARTHEST_MS, |&(_, ms)| ms)
}

/// La pose d'un personnage ou d'un véhicule du jeu, sans en-tête ; `None` s'il vient d'être ôté : sa place se lit alors à zéro, et les autres
/// le voyaient filer à 7 km.
fn pose_of(e: Ref, kind: u8) -> Option<Pose> {
    let (position, velocity) = (game::coords(e).filter(|p| *p != [0.0; 3])?, game::velocity(e)?);
    if kind == KIND_VEHICLE {
        let rotation = game::rotation(e)?;
        return Some(Pose::Vehicle(VehiclePose {
            position,
            rotation: rotation.map(macca_sync::angle_from_radians),
            velocity: velocity.map(cm_per_second),
            ..VehiclePose::default()
        }));
    }
    let heading = game::heading(e)?;
    let speed = (velocity[0] * velocity[0] + velocity[1] * velocity[1]).sqrt();
    Some(Pose::Ped(PedPose {
        header: Header::default(),
        flags: 0,
        gait: if game::is_dead(e) { Gait::Dead } else { Gait::from_speed(speed) },
        heading: heading_from_radians(heading),
        position,
        velocity: velocity.map(cm_per_second),
    }))
}

fn header_mut(p: &mut Pose) -> &mut Header {
    match p {
        Pose::Ped(p) => &mut p.header,
        Pose::Vehicle(v) => &mut v.header,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Le réseau des essais : ce qui part, et les cases écrites (vidées : faux).
    #[derive(Default)]
    pub(super) struct Wire {
        pub(super) sent: RefCell<Vec<EntityMessage>>,
        slots: RefCell<Vec<(usize, bool)>>,
    }

    impl Link for Wire {
        fn send(&self, m: &EntityMessage) -> bool {
            self.sent.borrow_mut().push(*m);
            true
        }

        fn write(&self, slot: usize, pose: Option<&Pose>) {
            self.slots.borrow_mut().push((slot, pose.is_some()));
        }
    }

    pub(super) fn live(p: &mut Population, e: Ref, kind: u8, index: u32) -> (NetId, usize) {
        let netid = NetId { index, generation: 1 };
        let slot = p.free_slots.pop().unwrap();
        p.shared.insert(e, Shared::new(kind, State::Live { netid, epoch: 1, slot }));
        (netid, slot)
    }

    /// Receveur puis seul : les garées effacées reviennent une fois, pas si le rôle change de nouveau entre-temps.
    #[test]
    fn the_parked_cars_come_back_once_after_the_cut() {
        let (mut was, mut due) = (false, None);
        let mut step = |cut, now| refill_due(&mut was, &mut due, cut, now);
        assert!(!step(false, 0) && !step(false, 9000), "jamais coupées : rien");
        assert!(!step(true, 10_000) && !step(false, 11_000) && !step(false, 12_000));
        assert!(step(false, 12_500) && !step(false, 12_501) && !step(false, 60_000), "une fois");
        assert!(!step(true, 70_000) && !step(false, 71_000) && !step(true, 71_500) && !step(true, 90_000), "coupées de nouveau : annulé");
    }

    #[test]
    fn the_server_rules_keep_their_last_readable_value() {
        let convars = |pairs: &'static [(&'static str, &'static str)]| move |name: &str| pairs.iter().find(|p| p.0 == name).map(|p| p.1.to_owned());
        let start = Rules::default();
        assert_eq!(start.mode, Mode::Shared, "partagée par défaut");
        let local = Rules::read(start, convars(&[("population_mode", " Local ")]));
        assert_eq!(local.mode, Mode::Local);
        assert_eq!(Rules::read(local, convars(&[])), local, "pas encore lisible : la valeur d'avant");
        assert_eq!(Rules::read(local, convars(&[("population_mode", "partagée")])), local, "illisible : la valeur d'avant");
        assert_eq!(Rules::read(local, convars(&[("population_mode", "shared")])).mode, Mode::Shared);
        assert_eq!(start.densities, [1.0; 3], "sans réglage : comme le jeu");
        let cut = Rules::read(start, convars(&[("population_pedDensity", "0.1"), ("population_vehicleDensity", "0"), ("population_parkedVehicleDensity", "3")]));
        assert_eq!(cut.densities, [0.1, 0.0, 1.0]);
        assert_eq!(Rules::read(cut, convars(&[("population_pedDensity", "nan"), ("population_vehicleDensity", "moitié")])).densities, cut.densities);
    }

    #[test]
    fn only_the_game_population_is_shared() {
        let walker = Traits { kind: KIND_PED, origin: Some(4), human: true, ..Traits::default() };
        let car = Traits { kind: KIND_VEHICLE, origin: Some(6), ..Traits::default() };
        assert!(shareable(&walker) && shareable(&car));
        assert!(shareable(&Traits { origin: Some(6), ..walker }), "le type 6 est de la population dans le jeu");
        assert!(shareable(&Traits { origin: None, ..walker }), "un type illisible ne suffit pas à refuser");
        for refused in [
            Traits { mission: true, ..walker },
            Traits { origin: Some(7), ..walker },
            Traits { origin: Some(8), ..walker },
            Traits { human: false, ..walker },
            Traits { played: true, ..walker },
            Traits { mission: true, ..car },
            Traits { origin: Some(8), ..car },
        ] {
            assert!(!shareable(&refused), "{refused:?}");
        }
        assert!(shareable(&Traits { mission: true, origin: Some(7), inherited: true, ..walker }), "une copie reprise est de la population");
        assert!(shareable(&Traits { human: false, ..car }), "un véhicule n'a pas à être humain");
    }

    #[test]
    fn the_role_comes_from_the_mode_and_the_source() {
        let (me, other) = (NetId { index: 1, generation: 1 }, NetId { index: 2, generation: 1 });
        assert_eq!(role_of(Mode::Local, Some(me), Some(me)), Role::Local);
        assert_eq!(role_of(Mode::Shared, None, Some(me)), Role::Unknown, "pas encore de source");
        assert_eq!(role_of(Mode::Shared, Some(me), None), Role::Unknown, "pas encore mon personnage");
        assert_eq!(role_of(Mode::Shared, Some(NetId::NONE), Some(me)), Role::Local, "personne ne fournit");
        assert_eq!(role_of(Mode::Shared, Some(me), Some(me)), Role::Provider);
        assert_eq!(role_of(Mode::Shared, Some(other), Some(me)), Role::Receiver);
    }

    #[test]
    fn a_receiver_cuts_all_of_its_population_and_the_others_only_what_is_at_zero() {
        let rules = Rules { mode: Mode::Shared, densities: [0.1, 0.0, 0.5] };
        assert_eq!(densities_for(&rules, Role::Receiver), [0.1 * OWN_ANIMALS, 0.0, 0.0], "de quoi garder ses animaux, la coupe retire le reste");
        let nobody = Rules { densities: [0.0; 3], ..rules };
        assert_eq!(densities_for(&nobody, Role::Receiver), [0.0; 3], "la population coupée par le serveur l'est pour tous");
        for role in [Role::Provider, Role::Local, Role::Unknown] {
            assert_eq!(densities_for(&rules, role), [0.1, 0.0, 0.5]);
            assert_eq!(cut_for(&rules, role), Kinds { peds: false, traffic: true, parked: false });
        }
        assert_eq!(cut_for(&rules, Role::Receiver), Kinds::ALL);
        assert!(!cut_for(&Rules::default(), Role::Provider).any(), "comme le jeu : rien de coupé");
    }

    #[test]
    fn the_rank_puts_traffic_first_then_walkers_and_near_parked_cars() {
        let car = rank(KIND_VEHICLE, 50.0, false, false, false).unwrap();
        let driver = rank(KIND_PED, 50.0, false, true, false).unwrap();
        let walker = rank(KIND_PED, 10.0, false, false, false).unwrap();
        let parked = rank(KIND_VEHICLE, 10.0, false, false, true).unwrap();
        assert!(driver < walker, "les occupants avant les passants à pied");
        assert!(car < parked, "la circulation avant les garées");
        assert_eq!(rank(KIND_VEHICLE, 95.0, false, false, true), None, "une garée nouvelle au-delà de 90 m");
        assert!(rank(KIND_VEHICLE, 95.0, true, false, true).is_some(), "une garée déjà partagée reste");
        assert!(rank(KIND_PED, 60.0, true, false, false).unwrap() < rank(KIND_PED, 45.0, false, false, false).unwrap(), "collant : 20 m d'avance");
    }

    #[test]
    fn my_followers_come_and_go_with_their_source() {
        let mut p = Population::default();
        let (me, a, b) = (NetId { index: 1, generation: 1 }, NetId { index: 2, generation: 1 }, NetId { index: 3, generation: 1 });
        p.source(me, me, Some(me));
        assert_eq!(p.source, Some(me));
        p.scan_ms = 5;
        p.source(a, me, Some(me));
        p.source(b, a, Some(me));
        assert_eq!(p.followers.iter().copied().collect::<Vec<_>>(), [a]);
        assert_eq!(p.scan_ms, 0, "un nouveau suiveur : la rue partagée tout de suite");
        p.source(a, b, Some(me));
        assert!(p.followers.is_empty());
        p.source(b, me, None);
        assert!(p.followers.is_empty(), "sans mon personnage, rien ne me suit");
    }

    #[test]
    fn a_released_entity_is_no_longer_published_nor_shared_again() {
        let (mut p, wire) = (Population::default(), Wire::default());
        let e = [7, 8];
        let (netid, slot) = live(&mut p, e, KIND_PED, 4);
        assert!(p.release(&wire, netid));
        assert_eq!(p.netid_of(e), None);
        assert!(p.given.contains(&e));
        assert_eq!(*wire.slots.borrow(), [(slot, false)]);
        assert!(wire.sent.borrow().is_empty(), "rien rendu : il est à un autre maintenant");
        assert!(p.free_slots.contains(&slot));
        assert!(!p.release(&wire, netid), "une seule fois");
    }

    #[test]
    fn a_provider_turned_receiver_gives_nothing_back_and_a_local_one_gives_all() {
        for (to, despawned) in [(Role::Receiver, 0), (Role::Local, 2)] {
            let (mut p, wire) = (Population::default(), Wire::default());
            p.role = Role::Provider;
            live(&mut p, [1, 1], KIND_PED, 4);
            live(&mut p, [2, 2], KIND_VEHICLE, 5);
            p.inherited.insert([1, 1], KIND_PED);
            p.become_role(&wire, to);
            assert!(p.shared.is_empty());
            assert_eq!(wire.sent.borrow().iter().filter(|m| matches!(m, EntityMessage::Despawn { .. })).count(), despawned, "{to:?}");
            assert_eq!(wire.slots.borrow().len(), 2, "les deux cases vidées");
            assert_eq!(p.inherited.is_empty(), to == Role::Receiver, "les reprises effacées chez un receveur");
        }
    }

    #[test]
    fn a_stationary_population_keeps_gait_and_velocity_changes() {
        let person = |gait| Motion::of(&Pose::Ped(PedPose { gait, ..PedPose::default() }));
        let still = person(Gait::Still);
        for gait in [Gait::Walk, Gait::Run, Gait::Sprint, Gait::Dead] {
            assert!(!still.unchanged(&person(gait)), "{gait:?}");
            assert!(!person(gait).unchanged(&still));
        }
        let car = Motion::of(&Pose::Vehicle(VehiclePose::default()));
        for next in [Motion { velocity: [0, 25, 0], ..car }, Motion { rotation: [300, 0, 0], ..car }] {
            assert!(!car.unchanged(&next));
            assert!(!next.unchanged(&car));
        }
    }

    #[test]
    fn a_population_stop_brings_forward_only_the_next_capture() {
        let walk = Motion::of(&Pose::Ped(PedPose { gait: Gait::Walk, ..PedPose::default() }));
        let parked = Motion::of(&Pose::Vehicle(VehiclePose::default()));
        let driving = Motion { velocity: [0, -300, 0], ..parked };
        let idle = Motion { gait: Some(Gait::Still), ..walk };
        let dead = Motion { gait: Some(Gait::Dead), ..walk };
        for (before, after) in [(driving, parked), (walk, idle), (walk, dead), (idle, dead)] {
            assert_eq!(after.refresh_after(None), 1000);
            assert_eq!(after.refresh_after(Some(before)), 200);
            assert_eq!(after.refresh_after(Some(after)), 1000);
            assert_eq!(before.refresh_after(Some(after)), 1000);
        }
    }

    #[test]
    fn a_stationary_population_ignores_small_turns_across_zero() {
        let person = |angle| Motion::of(&Pose::Ped(PedPose {
            heading: heading_from_radians(angle), ..PedPose::default()
        }));
        let mut last = None;
        let mut count = 0;
        for n in 0u64..100 {
            let at = n * WRITE_MS;
            let reading = person(if n.is_multiple_of(2) { 0.003 } else { -0.003 });
            if last.is_none_or(|(sent, p): (u64, Motion)| at >= sent + STILL_MS || !p.unchanged(&reading)) {
                count += 1;
                last = Some((at, reading));
            }
        }
        println!("Population immobile, cap alterné, {count} poses en dix secondes");
        assert_eq!(count, 10);
        assert!(!person(0.003).unchanged(&person(-0.008)));
        let edge = std::f32::consts::PI - 0.002;
        assert!(person(edge).unchanged(&person(-edge)));
        let car = Motion::of(&Pose::Vehicle(VehiclePose::default()));
        let tilted = |angle| Motion { rotation: [macca_sync::angle_from_radians(angle), 0, 0], ..car };
        assert!(tilted(edge).unchanged(&tilted(-edge)));
        assert!(car.unchanged(&Motion { velocity: [9, 0, 0], ..car }));
        assert!(!car.unchanged(&Motion { velocity: [10, 0, 0], ..car }));
        assert!(!car.unchanged(&Motion { position: [0.02, 0.0, 0.0], ..car }));
    }

    #[test]
    fn far_from_everyone_is_told_less_often() {
        assert_eq!([0.0, 40.0, 41.0, 200.0].map(pace), [100, 100, 200, 400]);
    }

    #[test]
    fn slots_are_the_population_ones() {
        let p = Population::default();
        assert_eq!(p.free_slots.len(), macca_link::table::POPULATION_SLOTS);
        assert!(p.free_slots.iter().all(|s| (macca_link::table::POPULATION_FIRST..macca_link::table::SCRIPT_FIRST).contains(s)));
        assert_eq!(p.script_slots.len(), macca_sync::SCRIPT_SLOTS);
        assert!(p.script_slots.iter().all(|s| (macca_link::table::SCRIPT_FIRST..macca_link::table::LOCAL_SLOTS).contains(s)));
        assert_eq!(*p.free_slots.last().unwrap(), macca_link::table::POPULATION_FIRST, "la première case sort d'abord");
    }

    #[test]
    fn a_spawn_already_sent_takes_priority_until_expiry() {
        let mut p = Population::default();
        let e = [1, 2];
        p.shared.insert(e, Shared {
            kind: KIND_VEHICLE, script: None, state: State::Asked { token: 3, since_ms: 10 }, sequence: 0,
            read_ms: 0, refresh_ms: 0, last: None, seat: None, look: None, look_ms: 0,
            car_look: None, car_wear: None, parts: None, parts_ms: 0, worn: Default::default(), clips: Default::default(), signals: 0, signals_ms: 0, shoot_until_ms: 0,
        });
        assert!(!p.awaiting_vehicle([1, 3], 12));
        assert!(p.awaiting_vehicle(e, 10 + ASK_MS));
        assert!(!p.awaiting_vehicle(e, 11 + ASK_MS));
        assert_eq!(p.asked(), 0);
    }

    #[test]
    fn a_new_instance_keeps_the_local_slot_and_refreshes_a_stationary_vehicle() {
        let mut p = Population::default();
        let e = [1, 2];
        let id = NetId { index: 2, generation: 3 };
        let slot = p.free_slots.pop().unwrap();
        let last = Some(Motion::of(&Pose::Vehicle(VehiclePose::default())));
        p.shared.insert(e, Shared {
            kind: KIND_VEHICLE, script: None, state: State::Live { netid: id, epoch: 3, slot }, sequence: 25,
            read_ms: 450, refresh_ms: 1450, last, seat: None, look: None, look_ms: 0,
            car_look: None, car_wear: None, parts: None, parts_ms: 0, worn: Default::default(), clips: Default::default(), signals: 0, signals_ms: 0, shoot_until_ms: 0,
        });
        p.renew(NetId { generation: 2, ..id }, 4);
        p.renew(id, 3);
        assert_eq!((p.shared[&e].sequence, p.shared[&e].last), (25, last));
        p.renew(id, 4);
        let s = &p.shared[&e];
        assert!(matches!(s.state, State::Live { netid, epoch: 4, slot: n } if netid == id && n == slot));
        assert_eq!((s.sequence, s.read_ms, s.last), (0, 0, None));
        assert!(!p.free_slots.contains(&slot));
    }
}
