//! La population partagée : chacun partage les personnages et les véhicules que son jeu fait vivre
//! près de lui quand un autre joueur est dans les parages ; le serveur les numérote à son nom (`Spawn`, `Spawned`), il
//! en publie les poses dans ses cases locales, et les autres les voient en marionnettes et en copies. Tous voient donc
//! les mêmes : ceux de chacun. Un personnage assis dans un véhicule partagé y est assis chez les autres ; sa tenue
//! les suit.

use std::collections::{HashMap, HashSet};

use super::controls;
use super::game::{self, Ref};
use super::game::pools::{self, PED_POOL, VEHICLE_POOL, world_position};
use macca_sync::{EntityMessage, Gait, Header, KIND_PED, KIND_VEHICLE, NetId, PedPose, Pose, VehicleLook, VehiclePose, VehicleWear, cm_per_second, heading_from_radians};

/// Partagé : à moins de SHARE_M de moi, quand un autre joueur est à moins de PLAYERS_M ; gardé jusqu'à LEAVE_M.
const SHARE_M: f32 = 120.0;
const LEAVE_M: f32 = 150.0;
const PLAYERS_M: f32 = 300.0;
/// Au plus, par genre, et de nouvelles demandes par passage.
const MAX_PEDS: usize = 64;
const MAX_VEHICLES: usize = 32;
const NEW_PER_SCAN: usize = 16;
/// Les tables relues toutes les SCAN_MS ; une pose publiée toutes les WRITE_MS au plus (STILL_MS si rien ne bouge) ;
/// la tenue relue toutes les LOOK_MS ; une demande sans réponse oubliée après ASK_MS.
const SCAN_MS: u64 = 1000;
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
/// Une copie attendue à ma place : modèle à charger compris.
const YIELD_MS: u64 = 15_000;

/// Ce que la population demande au réseau.
pub trait Link {
    fn send(&self, m: &EntityMessage) -> bool;
    /// La case locale `slot` (POPULATION_FIRST et suivantes) ; `None` : vidée.
    fn write(&self, slot: usize, pose: Option<&Pose>);
}

enum State {
    Asked { token: u32, since_ms: u64 },
    Live { netid: NetId, epoch: u32, slot: usize },
    /// Sa place est tenue par `by`, d'un autre joueur : elle s'efface dès que sa copie est là.
    Yields { by: NetId, since_ms: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Motion {
    position: [f32; 3],
    rotation: [i16; 3],
    velocity: [i16; 3],
    gait: Option<Gait>,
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
                position: p.position, rotation: [0, 0, p.heading as i16], velocity: p.velocity, gait: Some(p.gait),
            },
            Pose::Vehicle(v) => Self {
                position: v.position, rotation: v.rotation, velocity: v.velocity, gait: None,
            },
        }
    }

    fn unchanged(&self, next: &Self) -> bool {
        // Le cap et les rotations emploient un tour sur 16 bits. Comparer le
        // petit arc en radians et les vitesses au pas de 10 cm/s du personnage.
        self.gait == next.gait
            && distance(self.position, next.position) < 0.02
            && self.velocity.iter().zip(next.velocity).all(|(&a, b)| a.abs_diff(b) < 10)
            && self.rotation.iter().zip(next.rotation).all(|(&a, b)| {
                macca_sync::angle_to_radians(a.wrapping_sub(b)).abs() < 0.01
            })
    }
}

struct Shared {
    kind: u8,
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
    /// Les signaux d'un véhicule (feux, klaxon…), relus toutes les SIGNALS_MS.
    signals: u16,
    signals_ms: u64,
}

pub struct Population {
    shared: HashMap<Ref, Shared>,
    next_token: u32,
    scan_ms: u64,
    states_due: bool,
    free_slots: Vec<usize>,
    checked: bool,
    /// La position lue en mémoire concorde avec la native (vérifié au premier passage) ; sinon, la native.
    memory_positions: bool,
    /// Tués par un coup avant que le jeu ne les recomplète ([`Population::condemn`]).
    condemned: HashSet<Ref>,
    /// Les oiseaux restent chez chacun : quatre entités sur dix en ville, ils prenaient la place des passants.
    birds: HashSet<Ref>,
    /// Les copies reprises d'un joueur parti : le jeu ne les retire jamais lui-même, ce joueur le fait quand elles s'éloignent.
    inherited: HashMap<Ref, u8>,
}

/// La part de mes alentours qu'un joueur à `d` mètres peuple aussi : l'intersection de deux disques de SHARE_M.
pub(super) fn overlap(d: f32) -> f32 {
    let x = (d / (2.0 * SHARE_M)).clamp(0.0, 1.0);
    std::f32::consts::FRAC_2_PI * (x.acos() - x * (1.0 - x * x).sqrt())
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

impl Default for Population {
    fn default() -> Population {
        let first = macca_link::table::POPULATION_FIRST;
        Population {
            shared: HashMap::new(),
            next_token: 1,
            scan_ms: 0,
            states_due: false,
            free_slots: (first..first + macca_link::table::POPULATION_SLOTS).rev().collect(),
            checked: false,
            memory_positions: false,
            condemned: HashSet::new(), birds: HashSet::new(), inherited: HashMap::new(),
        }
    }
}

impl Population {
    /// Le NetId d'une entité que je partage, par sa référence.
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
            State::Asked { .. } | State::Yields { .. } => None,
        }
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

    /// Une copie que ce joueur reprend (son joueur est parti ou s'est éloigné) : elle est maintenant de sa population, sous ce mandat.
    pub fn inherit(&mut self, link: &dyn Link, e: Ref, kind: u8, netid: NetId, epoch: u32) -> bool {
        self.inherited.insert(e, kind);
        let Some(slot) = self.free_slots.pop() else {
            link.send(&EntityMessage::Despawn { netid });
            return false;
        };
        self.shared.insert(e, Shared { kind, state: State::Live { netid, epoch, slot }, sequence: 0, read_ms: 0, refresh_ms: 0, last: None, seat: None, look: None, look_ms: 0, car_look: None, car_wear: None, signals: 0, signals_ms: 0 });
        true
    }

    /// Les reprises qui sont loin de moi partent : le jeu les tient pour des entités de mission et ne les retirerait jamais.
    fn let_go(&mut self, here: [f32; 3]) {
        self.inherited.retain(|&e, &mut kind| match game::coords(e) {
            None => false,
            Some(at) if distance(at, here) > LEAVE_M => {
                if kind == KIND_PED { game::delete_ped(e) } else { game::delete_vehicle(e) }
                false
            }
            Some(_) => true,
        });
    }

    /// Un autre joueur en a pris la simulation (il conduit ce véhicule) : je ne le publie plus, sans le rendre au
    /// serveur ; rend l'entité du jeu, qui suivra ses poses.
    pub fn taken(&mut self, link: &dyn Link, netid: NetId) -> Option<Ref> {
        let e = self.shared.iter().find_map(|(&e, s)| matches!(s.state, State::Live { netid: n, .. } if n == netid).then_some(e))?;
        if let Some(Shared { state: State::Live { slot, .. }, .. }) = self.shared.remove(&e) {
            link.write(slot, None);
            self.free_slots.push(slot);
        }
        Some(e)
    }

    /// La place demandée est déjà tenue par `by`.
    pub fn place_taken(&mut self, token: u32, by: NetId, now_ms: u64) {
        if let Some(s) = self.shared.values_mut().find(|s| matches!(s.state, State::Asked { token: t, .. } if t == token)) {
            s.state = State::Yields { by, since_ms: now_ms };
        }
    }

    /// Les miennes s'effacent devant les copies arrivées (`here`) ; si rien ne vient, elles redemandent.
    pub fn make_way(&mut self, now_ms: u64, here: impl Fn(u8, NetId) -> bool) {
        let mut gone = Vec::new();
        self.shared.retain(|&e, s| {
            let State::Yields { by, since_ms } = s.state else { return true };
            if here(s.kind, by) {
                gone.push((e, s.kind));
                return false;
            }
            now_ms < since_ms + YIELD_MS
        });
        for (e, kind) in gone {
            if kind == KIND_PED { game::delete_ped(e) } else { game::delete_vehicle(e) }
        }
    }

    /// Une nouvelle session (le serveur a tout oublié) : les cases vidées, sans rien rendre.
    pub fn reset(&mut self, link: &dyn Link) {
        for (_, s) in self.shared.drain() {
            if let State::Live { slot, .. } = s.state {
                link.write(slot, None);
                self.free_slots.push(slot);
            }
        }
    }

    /// La réponse à un `Spawn` : sa case locale ; un jeton inconnu (oublié entre-temps) est rendu au serveur.
    pub fn spawned(&mut self, link: &dyn Link, token: u32, netid: NetId, epoch: u32) {
        let Some(s) = self.shared.values_mut().find(|s| matches!(s.state, State::Asked { token: t, .. } if t == token)) else {
            link.send(&EntityMessage::Despawn { netid });
            return;
        };
        match self.free_slots.pop() {
            Some(slot) => s.state = State::Live { netid, epoch, slot },
            None => {
                link.send(&EntityMessage::Despawn { netid });
                self.shared.retain(|_, s| !matches!(s.state, State::Asked { token: t, .. } if t == token));
            }
        }
    }

    /// Tout rendu (plus aucun autre joueur, ou une nouvelle session).
    pub fn clear(&mut self, link: &dyn Link) {
        for (_, s) in self.shared.drain() {
            if let State::Live { netid, slot, .. } = s.state {
                link.send(&EntityMessage::Despawn { netid });
                link.write(slot, None);
                self.free_slots.push(slot);
            }
        }
    }

    /// À chaque image : les tables relues toutes les SCAN_MS (le partage décidé), les poses publiées.
    /// `others` : la position des autres joueurs ; `exclude` : mes marionnettes, les copies et mes véhicules.
    /// `inside` : le véhicule où je suis (s'il est partagé, sa pose part à chaque image).
    #[allow(clippy::too_many_arguments)]
    pub fn update(&mut self, link: &dyn Link, me: Ref, others: &[[f32; 3]], exclude: &[Ref], vehicles: &dyn Fn(Ref) -> Option<NetId>, inside: Option<Ref>, tick: (u32, u16), now_ms: u64) {
        if now_ms >= self.scan_ms + SCAN_MS {
            self.scan_ms = now_ms;
            let _c = super::cost::section("pop. relevé");
            self.scan(link, me, others, exclude, now_ms);
            self.states_due = true;
        } else if std::mem::take(&mut self.states_due) {
            // À l'image suivante : les deux ensemble faisaient les pires images (1 à 2 ms en ville).
            let _c = super::cost::section("pop. états");
            self.states(link, vehicles, now_ms);
        }
        // Sa couleur tout de suite après son numéro : dite au relevé suivant, elle arrivait après la naissance de la copie, refaite alors
        // une seconde fois (801 voitures sur 1 239 dans une partie).
        for (&e, s) in self.shared.iter_mut().filter(|(_, s)| s.kind == KIND_VEHICLE && s.car_look.is_none() && now_ms >= s.look_ms + FIRST_LOOK_MS) {
            if let State::Live { netid, .. } = s.state {
                tell_car(link, e, s, netid, now_ms);
            }
        }
        let _c = super::cost::section("pop. poses");
        self.publish(link, others, inside, tick, now_ms);
    }

    fn scan(&mut self, link: &dyn Link, me: Ref, others: &[[f32; 3]], exclude: &[Ref], now_ms: u64) {
        let Some(here) = game::coords(me) else { return };
        if !self.inherited.is_empty() {
            self.let_go(here);
        }
        if !others.iter().any(|&p| distance(p, here) <= PLAYERS_M) {
            if !self.shared.is_empty() {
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
        // Les candidats : (référence, genre, distance).
        let mut wanted: Vec<(Ref, u8, f32)> = Vec::new();
        let mut birds = HashSet::new();
        for (kind, k) in [(KIND_PED, PED_POOL), (KIND_VEHICLE, VEHICLE_POOL)] {
            for address in pools::alive(k) {
                // Assez près d'abord (en mémoire, sans native) ; la référence et le reste, pour ceux-là seulement.
                let near = if self.memory_positions { world_position(address).map(|p| distance(p, here)) } else { None };
                if near.is_some_and(|d| d > LEAVE_M) {
                    continue;
                }
                let e = crate::script::reference(address);
                if e == [0; 2] || e == me || exclude.contains(&e) {
                    continue;
                }
                let Some(d) = near.or_else(|| game::coords(e).map(|at| distance(at, here))) else { continue };
                let known = self.shared.contains_key(&e);
                if d <= if known { LEAVE_M } else { SHARE_M } {
                    if kind == KIND_PED && !known && (self.birds.contains(&e) || game::crowd::bird(e)) {
                        birds.insert(e);
                        continue;
                    }
                    wanted.push((e, kind, d));
                }
            }
        }
        self.birds = birds;
        wanted.sort_by(|a, b| a.2.total_cmp(&b.2));
        let (mut peds, mut cars) = (0, 0);
        wanted.retain(|&(_, kind, _)| {
            let (count, max) = if kind == KIND_PED { (&mut peds, MAX_PEDS) } else { (&mut cars, MAX_VEHICLES) };
            *count += 1;
            *count <= max
        });
        // Ceux qui sortent : rendus.
        let gone: Vec<Ref> = self.shared.keys().copied().filter(|e| !wanted.iter().any(|w| w.0 == *e)).collect();
        for e in gone {
            if let Some(s) = self.shared.remove(&e)
                && let State::Live { netid, slot, .. } = s.state
            {
                link.send(&EntityMessage::Despawn { netid });
                link.write(slot, None);
                self.free_slots.push(slot);
            }
        }
        // Les demandes sans réponse : oubliées ; les morts annoncées de ceux qui ne sont plus partagés aussi.
        self.shared.retain(|_, s| !matches!(s.state, State::Asked { since_ms, .. } if now_ms > since_ms + ASK_MS));
        let shared = &self.shared;
        self.condemned.retain(|e| shared.contains_key(e));
        // Ceux qui entrent : demandés au serveur, quelques-uns par passage.
        let mut asked = 0;
        for &(e, kind, _) in &wanted {
            if asked >= NEW_PER_SCAN || self.free_slots.len() <= self.asked() {
                break;
            }
            if self.shared.contains_key(&e) {
                continue;
            }
            let (Some(model), Some(mut pose)) = (game::model(e), pose_of(e, kind)) else { continue };
            // Le serveur ne garde qu'une entité par place : une voiture vide, quelqu'un sur un point du décor. Un conducteur au feu, un passant ou
            // un animal arrêté en chemin n'en tiennent pas : dits en mouvement, leur pose suivante le corrige.
            match &mut pose {
                Pose::Vehicle(v) if (-1..4).any(|seat| !game::seat_free(e, seat)) => v.flags |= macca_sync::vehicle_flags::ENGINE,
                Pose::Ped(p) if p.gait == Gait::Still && game::crowd::post(e).is_none() => p.gait = Gait::Walk,
                _ => {}
            }
            let token = self.next_token;
            self.next_token = self.next_token.wrapping_add(1).max(1);
            if link.send(&EntityMessage::Spawn { token, kind, model, pose }) {
                asked += 1;
                self.shared.insert(e, Shared { kind, state: State::Asked { token, since_ms: now_ms }, sequence: 0, read_ms: 0, refresh_ms: 0, last: None, seat: None, look: None, look_ms: 0, car_look: None, car_wear: None, signals: 0, signals_ms: 0 });
            }
        }
        if asked > 0 {
            tracing::debug!(target: "macca_bridge", "population : {asked} demandées, {} partagées", self.shared.len());
        }
    }

    fn asked(&self) -> usize {
        self.shared.values().filter(|s| matches!(s.state, State::Asked { .. })).count()
    }

    /// La place et la tenue des personnages partagés, dites quand elles changent.
    fn states(&mut self, link: &dyn Link, vehicles: &dyn Fn(Ref) -> Option<NetId>, now_ms: u64) {
        let live: HashMap<Ref, NetId> = self
            .shared
            .iter()
            .filter_map(|(&e, s)| match s.state {
                State::Live { netid, .. } => Some((e, netid)),
                State::Asked { .. } | State::Yields { .. } => None,
            })
            .collect();
        for (&e, s) in self.shared.iter_mut().filter(|(_, s)| s.kind == KIND_VEHICLE) {
            let State::Live { netid, .. } = s.state else { continue };
            if s.car_look.is_some() && now_ms < s.look_ms + CAR_LOOK_MS {
                continue;
            }
            tell_car(link, e, s, netid, now_ms);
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
            if now_ms >= s.look_ms + LOOK_MS || s.look.is_none() {
                s.look_ms = now_ms;
                let look = Some((game::equipped_outfit(e).unwrap_or(0), game::held_weapon(e).unwrap_or(0)));
                if look != s.look
                    && let Some((outfit, weapon)) = look
                    && link.send(&EntityMessage::Look { ped: netid, outfit, weapon })
                {
                    s.look = look;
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

    #[test]
    fn two_streets_overlap_less_and_less_as_players_part() {
        assert!((overlap(0.0) - 1.0).abs() < 1e-5);
        assert!((overlap(SHARE_M) - 0.391).abs() < 0.001);
        assert_eq!(overlap(2.0 * SHARE_M), 0.0);
        assert_eq!(overlap(900.0), 0.0);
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
        assert!(p.free_slots.iter().all(|s| (macca_link::table::POPULATION_FIRST..macca_link::table::LOCAL_SLOTS).contains(s)));
        assert_eq!(*p.free_slots.last().unwrap(), macca_link::table::POPULATION_FIRST, "la première case sort d'abord");
    }

    #[test]
    fn a_spawn_already_sent_takes_priority_until_expiry() {
        let mut p = Population::default();
        let e = [1, 2];
        p.shared.insert(e, Shared {
            kind: KIND_VEHICLE, state: State::Asked { token: 3, since_ms: 10 }, sequence: 0,
            read_ms: 0, refresh_ms: 0, last: None, seat: None, look: None, look_ms: 0,
            car_look: None, car_wear: None, signals: 0, signals_ms: 0,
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
            kind: KIND_VEHICLE, state: State::Live { netid: id, epoch: 3, slot }, sequence: 25,
            read_ms: 450, refresh_ms: 1450, last, seat: None, look: None, look_ms: 0,
            car_look: None, car_wear: None, signals: 0, signals_ms: 0,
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
