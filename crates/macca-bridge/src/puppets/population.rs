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
/// L'état d'une voiture relu ; illisible à sa naissance, réessayé plus tôt.
const CAR_LOOK_MS: u64 = 5000;
const FIRST_LOOK_MS: u64 = 250;
const LOOK_MS: u64 = 10_000;
const ASK_MS: u64 = 5000;

/// Ce que la population demande au réseau.
pub trait Link {
    fn send(&self, m: &EntityMessage) -> bool;
    /// La case locale `slot` (POPULATION_FIRST et suivantes) ; `None` : vidée.
    fn write(&self, slot: usize, pose: Option<&Pose>);
}

enum State {
    Asked { token: u32, since_ms: u64 },
    Live { netid: NetId, epoch: u32, slot: usize },
}

struct Shared {
    kind: u8,
    state: State,
    sequence: u32,
    /// Dernière lecture de sa pose, dernier envoi.
    read_ms: u64,
    written_ms: u64,
    /// La dernière pose publiée (position, cap) : immobile, elle n'est redite que toutes les STILL_MS.
    last: Option<([f32; 3], f32, bool)>,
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
            condemned: HashSet::new(),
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
                (State::Live { netid, .. }, Some((p, ..))) => Some((spots.iter().map(|&at| distance(p, at)).fold(f32::MAX, f32::min), e, *netid)),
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
                let keep = if self.shared.contains_key(&e) { LEAVE_M } else { SHARE_M };
                if d <= keep {
                    wanted.push((e, kind, d));
                }
            }
        }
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
            let (Some(model), Some(pose)) = (game::model(e), pose_of(e, kind)) else { continue };
            let token = self.next_token;
            self.next_token = self.next_token.wrapping_add(1).max(1);
            if link.send(&EntityMessage::Spawn { token, kind, model, pose }) {
                asked += 1;
                self.shared.insert(e, Shared { kind, state: State::Asked { token, since_ms: now_ms }, sequence: 0, read_ms: 0, written_ms: 0, last: None, seat: None, look: None, look_ms: 0, car_look: None, car_wear: None, signals: 0, signals_ms: 0 });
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
                State::Asked { .. } => None,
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
            let near = s.last.map_or(0.0, |(at, ..)| others.iter().map(|&o| distance(o, at)).fold(f32::MAX, f32::min));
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
            let here = (pose.position(), heading_of(&pose), matches!(pose, Pose::Ped(PedPose { gait: Gait::Dead, .. })));
            // Une mort part tout de suite, sans attendre le rythme des immobiles.
            let still = s.last.is_some_and(|(p, h, dead)| distance(p, here.0) < 0.02 && (h - here.1).abs() < 0.01 && dead == here.2);
            if still && !every_frame && now_ms < s.written_ms + STILL_MS {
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
            (s.written_ms, s.last) = (now_ms, Some(here));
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

fn heading_of(p: &Pose) -> f32 {
    match p {
        Pose::Ped(p) => f32::from(p.heading),
        Pose::Vehicle(v) => f32::from(v.rotation[2]),
    }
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
}
