//! La synchronisation des entités dans le programme serveur : ses réglages (les convars `sync_*`), son fil
//! (`macca-world`) sur la voie rapide du réseau, et le pont vers la couche des scripts (`EntitySync`).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use macca_world::{TickTime, Handle, Lockdown, Settings, SpeedCheck, PopulationMode, ClockSource, Command, Loose, Object, Orphan, ids};
use macca_resources::server::Server;
use macca_resources::ScriptValue;
use macca_resources::sync::{DAMAGE, EXPLOSION, EntityKind, EntityState, EntitySync, ObjectState, ScriptedEntity};
use macca_sync::{EntityMessage, FastLane};

use crate::launch::{convar, count};
use crate::robot::{ROBOT_PLAYER, Robot, RobotSettings};

mod diffusion;
#[cfg(test)]
mod diffusion_tests;

pub const CONVAR_ENTER: &str = "sync_zoneEnterMeters";
pub const CONVAR_EXIT: &str = "sync_zoneExitMeters";
pub const CONVAR_PEDS: &str = "sync_maxVisiblePeds";
pub const CONVAR_VEHICLES: &str = "sync_maxVisibleVehicles";
/// La zone grise des vitesses : `observe` (par défaut, notée et acceptée) ou `correct` (écartée).
pub const CONVAR_SPEED_CHECK: &str = "sync_speedCheck";
pub const CONVAR_PED_SPEED: &str = "sync_maxPedSpeed";
pub const CONVAR_VEHICLE_SPEED: &str = "sync_maxVehicleSpeed";
/// Les coups entre joueurs (1 par défaut ; 0 : aucun dégât d'un joueur à l'autre).
pub const CONVAR_PLAYER_DAMAGE: &str = "sync_playerDamage";
/// Sortir un autre joueur de son véhicule (1 par défaut ; 0 : sa place ne se prend pas).
pub const CONVAR_CARJACK: &str = "sync_carjack";
/// Une voiture garée qu'un joueur bouscule bouge pour tous (1 par défaut ; 0 : elle revient à sa place).
pub const CONVAR_PUSH_VEHICLES: &str = "sync_pushVehicles";
/// Les objets que tient un joueur, montrés aux autres (1 par défaut).
pub const CONVAR_HELD: &str = "sync_heldObjects";
pub const CONVAR_WEAPON_PARTS: &str = "sync_weaponParts";
pub const CONVAR_APPEARANCE: &str = "sync_appearance";
pub const CONVAR_OPACITY: &str = "sync_opacity";
pub const CONVAR_MOISTURE: &str = "sync_moisture";
/// Les portes que pousse un joueur, ouvertes aussi chez les autres (1 par défaut).
pub const CONVAR_DOORS: &str = "sync_doors";
pub const CONVAR_GLASS: &str = "sync_glass";
pub const CONVAR_LOOSE_OBJECTS: &str = "sync_looseObjects";
pub const CONVAR_DROPPED_WEAPONS: &str = "sync_droppedWeapons";
/// Les explosions d'un joueur et ce qu'il lance, refaits chez les autres (1 par défaut).
pub const CONVAR_BLASTS: &str = "sync_explosions";
/// Ce que dit le personnage d'un joueur, entendu chez les autres (1 par défaut).
pub const CONVAR_SPEECH: &str = "sync_speech";
/// La pose du corps des joueurs proches : jusqu'où (0 : jamais), et son budget.
pub const CONVAR_BODY: &str = "sync_bodyMeters";
pub const CONVAR_BODY_BYTES: &str = "sync_bodyBytesPerSecond";
/// Qui fait vivre la population (un `setr`, que les joueurs lisent aussi) : `shared` (par défaut) ou `local`.
pub const CONVAR_POPULATION: &str = "population_mode";
/// Les zones de la population : y entrer, en sortir (m), l'attente entre deux changements (ms).
pub const CONVAR_AREA_JOIN: &str = "population_areaJoinMeters";
pub const CONVAR_AREA_LEAVE: &str = "population_areaLeaveMeters";
pub const CONVAR_AREA_DWELL: &str = "population_areaDwellMs";

/// Les entités que créent pour tous les scripts des joueurs : permises ou non, et combien par joueur.
pub const CONVAR_LOCKDOWN: &str = "sv_entityLockdown";
pub const CONVAR_SCRIPT_ENTITIES: &str = "sync_maxScriptEntities";

/// Une valeur illisible ou incohérente est une erreur de réglage, jamais une valeur devinée.
pub fn settings(convars: &[(String, String, bool)]) -> Result<Settings, String> {
    let mut r = Settings::default();
    if let Some(m) = count::<f32>(convars, CONVAR_ENTER)? {
        r.enter_m = m;
    }
    if let Some(m) = count::<f32>(convars, CONVAR_EXIT)? {
        r.exit_m = m;
    }
    if let Some(n) = count::<usize>(convars, CONVAR_PEDS)? {
        r.max_peds = n;
    }
    if let Some(n) = count::<usize>(convars, CONVAR_VEHICLES)? {
        r.max_vehicles = n;
    }
    if let Some(v) = convar(convars, CONVAR_SPEED_CHECK) {
        r.speed_check = SpeedCheck::read(v)
            .ok_or_else(|| macca_locales::say("sync_speed_check", &[&CONVAR_SPEED_CHECK, &v]))?;
    }
    if let Some(m) = count::<f32>(convars, CONVAR_PED_SPEED)? {
        r.max_ped_speed = m;
    }
    if let Some(m) = count::<f32>(convars, CONVAR_VEHICLE_SPEED)? {
        r.max_vehicle_speed = m;
    }
    if let Some(n) = count::<u8>(convars, CONVAR_PLAYER_DAMAGE)? {
        r.player_damage = n != 0;
    }
    if let Some(n) = count::<u8>(convars, CONVAR_CARJACK)? {
        r.carjack = n != 0;
    }
    if let Some(n) = count::<u8>(convars, CONVAR_PUSH_VEHICLES)? {
        r.push_vehicles = n != 0;
    }
    if let Some(n) = count::<u8>(convars, CONVAR_HELD)? {
        r.held_objects = n != 0;
    }
    if let Some(n) = count::<u8>(convars, CONVAR_WEAPON_PARTS)? {
        r.weapon_parts = n != 0;
    }
    if let Some(n) = count::<u8>(convars, CONVAR_APPEARANCE)? {
        r.appearance = n != 0;
    }
    if let Some(n) = count::<u8>(convars, CONVAR_OPACITY)? {
        r.opacity = n != 0;
    }
    if let Some(n) = count::<u8>(convars, CONVAR_MOISTURE)? {
        r.moisture = n != 0;
    }
    if let Some(n) = count::<u8>(convars, CONVAR_DOORS)? {
        r.doors = n != 0;
    }
    if let Some(n) = count::<u8>(convars, CONVAR_GLASS)? {
        r.glass = n != 0;
    }
    if let Some(n) = count::<u8>(convars, CONVAR_LOOSE_OBJECTS)? {
        r.loose_objects = n != 0;
    }
    if let Some(n) = count::<u8>(convars, CONVAR_DROPPED_WEAPONS)? {
        r.dropped_weapons = n != 0;
    }
    if let Some(n) = count::<u8>(convars, CONVAR_BLASTS)? {
        r.blasts = n != 0;
    }
    if let Some(n) = count::<u8>(convars, CONVAR_SPEECH)? {
        r.speech = n != 0;
    }
    if let Some(m) = count::<f32>(convars, CONVAR_BODY)? {
        r.body_m = m;
    }
    if let Some(n) = count::<usize>(convars, CONVAR_BODY_BYTES)? {
        r.body_bytes_per_second = n;
    }
    if let Some(v) = convar(convars, CONVAR_POPULATION) {
        r.population = PopulationMode::read(v)
            .ok_or_else(|| macca_locales::say("sync_population", &[&CONVAR_POPULATION, &v]))?;
    }
    if let Some(m) = count::<f32>(convars, CONVAR_AREA_JOIN)? {
        r.areas.join_m = m;
    }
    if let Some(m) = count::<f32>(convars, CONVAR_AREA_LEAVE)? {
        r.areas.leave_m = m;
    }
    if let Some(ms) = count::<u64>(convars, CONVAR_AREA_DWELL)? {
        r.areas.dwell_us = ms.saturating_mul(1000);
    }
    if let Some(v) = convar(convars, CONVAR_LOCKDOWN) {
        r.lockdown = Lockdown::read(v)
            .ok_or_else(|| macca_locales::say("sync_lockdown", &[&CONVAR_LOCKDOWN, &v]))?;
    }
    if let Some(n) = count::<usize>(convars, CONVAR_SCRIPT_ENTITIES)? {
        r.max_script_entities = n;
    }
    r.check().map_err(|e| macca_locales::say("sync_settings", &[&e]))?;
    Ok(r)
}

/// La poignée de `macca-world` vue de la couche : les messages en octets, les NetId en numéros d'entité ; le joueur
/// d'essai, s'il y en a un, avance à chaque relevé des messages (un par battement).
struct Bridge(Handle, Option<(RefCell<Vec<Robot>>, ClockSource)>);

impl EntitySync for Bridge {
    fn arrival(&self, player: u32, instance: u32) -> Option<Arc<[u8]>> {
        self.0.arrival(player, instance).map(|m| Arc::from(m.to_bytes()))
    }

    fn departure(&self, player: u32) {
        self.0.departure(player);
    }

    fn resume(&self, player: u32) {
        self.0.resume(player);
    }

    fn set_instance(&self, player: u32, instance: u32) {
        self.0.set_instance(player, instance);
    }

    fn player_sample(&self, player: u32) -> Option<macca_resources::sync::PlayerSample> {
        let s = self.0.player_sample(player)?;
        Some(macca_resources::sync::PlayerSample {
            position: s.position,
            time_us: s.time_us,
            epoch: s.epoch,
            sequence: s.sequence,
            instance: s.instance,
            alive: s.alive,
        })
    }

    fn driver_sample(&self, player: u32) -> Option<macca_resources::sync::DriverSample> {
        let s = self.0.driver_sample(player)?;
        Some(macca_resources::sync::DriverSample {
            vehicle: ids::script_id(s.vehicle),
            position: s.position,
            time_us: s.time_us,
            epoch: s.epoch,
            sequence: s.sequence,
            instance: s.instance,
        })
    }

    fn positions(&self, previous: Option<u64>, visit: &mut dyn FnMut(u32, Option<macca_resources::world::Position>)) -> Option<u64> {
        if !self.0.awake() {
            return None;
        }
        Some(self.0.player_positions(previous, |player, pose| {
            visit(player, pose.map(|(instance, xyz)| macca_resources::world::Position { instance, xyz: xyz.map(f64::from) }));
        }))
    }

    fn messages(&self) -> Vec<(u32, Arc<[u8]>)> {
        let mut all = self.0.messages();
        if let Some((robots, time)) = &self.1 {
            let mut robots = robots.borrow_mut();
            all.retain(|(player, m)| {
                let robot = player.checked_sub(ROBOT_PLAYER).and_then(|k| robots.get_mut(k as usize));
                let his = robot.is_some();
                if let Some(r) = robot {
                    r.receive(m);
                }
                !his
            });
            robots.iter_mut().for_each(|r| r.beat(&self.0, time()));
        }
        diffusion::encode(all)
    }

    fn ped(&self, player: u32) -> Option<i64> {
        self.0.ped(player).map(ids::script_id)
    }

    fn proposal(&self, payload: &[u8]) -> Option<(&'static str, ScriptValue)> {
        let table = |fields: Vec<(&str, ScriptValue)>| ScriptValue::Table(fields.into_iter().map(|(n, v)| (ScriptValue::text(n), v)).collect());
        match EntityMessage::from_bytes(payload).ok()? {
            EntityMessage::Hit { ped, from, damage, weapon } | EntityMessage::HitAt { ped, from, damage, weapon, .. } => Some((
                DAMAGE,
                table(vec![
                    ("hitGlobalId", ScriptValue::Integer(ids::script_id(ped))),
                    ("parentGlobalId", ScriptValue::Integer(if from.is_none() { 0 } else { ids::script_id(from) })),
                    ("weaponDamage", ScriptValue::Integer(damage.into())),
                    ("weaponType", ScriptValue::Integer(weapon.cast_signed().into())),
                ]),
            )),
            EntityMessage::Blast { kind, power, at, .. } if macca_sync::in_world(at) => Some((
                EXPLOSION,
                table(vec![
                    ("explosionType", ScriptValue::Integer(kind.into())),
                    ("damageScale", ScriptValue::Float(f64::from(power) / 100.0)),
                    ("posX", ScriptValue::Float(at[0].into())),
                    ("posY", ScriptValue::Float(at[1].into())),
                    ("posZ", ScriptValue::Float(at[2].into())),
                ]),
            )),
            _ => None,
        }
    }

    fn creating(&self, player: u32, payload: &[u8]) -> Option<i64> {
        if !macca_sync::is_scripted_spawn(payload) {
            return None;
        }
        let Ok(EntityMessage::SpawnScripted { token, kind, resource, model, pose }) = EntityMessage::from_bytes(payload) else { return Some(0) };
        Some(self.0.request_scripted(player, token, kind, resource, model, pose).map_or(0, ids::script_id))
    }

    fn settle(&self, script_id: i64, accepted: bool) -> bool {
        ids::from_script_id(script_id).is_some_and(|id| self.0.settle(id, accepted))
    }

    fn removed(&self) -> Vec<i64> {
        self.0.gone().into_iter().map(ids::script_id).collect()
    }

    fn scripted(&self, script_id: i64) -> Option<ScriptedEntity> {
        let s = self.0.script_entity(ids::from_script_id(script_id)?)?;
        Some(ScriptedEntity { creator: s.creator, resource: s.resource, orphan: s.orphan as i64 })
    }

    fn attached_to(&self, script_id: i64) -> Option<i64> {
        self.0.attached_to(ids::from_script_id(script_id)?).map(ids::script_id)
    }

    fn set_orphan(&self, script_id: i64, mode: i64) -> bool {
        ids::from_script_id(script_id).zip(Orphan::from_number(mode)).is_some_and(|(id, orphan)| self.0.set_orphan(id, orphan))
    }

    fn set_lockdown(&self, instance: u32, mode: &str) -> bool {
        Lockdown::read(mode).map(|l| self.0.set_lockdown(Some(instance), l)).is_some()
    }

    fn player_message(&self, player: u32, payload: &[u8]) {
        match EntityMessage::from_bytes(payload) {
            // Avant toute autre ligne : aucune place hors du monde ne se redit.
            Ok(m) if !m.in_world() => tracing::debug!("synchro : le joueur {player} dit une place hors du monde : {m:?}"),
            Ok(EntityMessage::PedModel { model }) => self.0.set_ped_model(player, model),
            Ok(EntityMessage::Drive { vehicle, model, seat, pose }) => self.0.drive(player, vehicle, model, seat, pose),
            Ok(EntityMessage::DriveNew { token, model, pose }) => self.0.drive_new(player, token, model, pose),
            Ok(EntityMessage::Look { ped, outfit, weapon }) if ped.is_none() => self.0.look(player, outfit, weapon),
            Ok(EntityMessage::Look { ped, outfit, weapon }) => self.0.population_state(player, Command::NpcLook { ped, outfit, weapon }),
            Ok(EntityMessage::Seat { ped, vehicle, seat }) => self.0.population_state(player, Command::NpcSeat { ped, vehicle, seat }),
            Ok(EntityMessage::Spawn { token, kind, model, pose }) => self.0.spawn(player, token, kind, model, pose),
            Ok(EntityMessage::Despawn { netid }) => self.0.despawn(player, netid),
            Ok(EntityMessage::Release { netid }) => self.0.decline(player, netid),
            Ok(EntityMessage::Control { netid }) => self.0.control(player, netid),
            Ok(EntityMessage::Push { vehicle }) => self.0.push(player, vehicle),
            Ok(EntityMessage::ObjectAt { netid, alpha, position, rotation }) => self.0.object_at(player, netid, position, rotation.map(macca_sync::angle_to_radians), alpha),
            Ok(EntityMessage::ObjectOn { netid, alpha, on }) => self.0.object_on(player, netid, on, alpha),
            Ok(EntityMessage::Blast { kind, power, at, .. }) => self.0.blast(player, kind, power, at),
            Ok(EntityMessage::Glass { at, push, profile, .. }) => self.0.glass(player, at, push, profile),
            Ok(EntityMessage::Flight { model, time_ms, at, turn, .. }) => self.0.flight(player, model, time_ms, at, turn),
            Ok(EntityMessage::Dropped { key, build, time_ms, at, .. }) => self.0.dropped(player, key, build, time_ms, at),
            Ok(EntityMessage::Loose { key, model, from, state, time_ms, at, turn, .. }) => self.0.loose(player, key, Loose { model, from, state, time_ms, at, turn }),
            Ok(EntityMessage::Aboard { vehicle, .. }) => self.0.aboard(player, vehicle),
            Ok(EntityMessage::Speech { voice, line, take, .. }) => self.0.speech(player, voice, line, take),
            Ok(EntityMessage::Door { door, time_ms, ratio, .. }) => self.0.door(player, door, time_ms, ratio),
            Ok(EntityMessage::Hands { hands, .. }) => self.0.hands(player, hands),
            Ok(EntityMessage::Held { held, .. }) => self.0.held(player, held),
            Ok(EntityMessage::HeldAt { held, epoch, time_ms, .. }) => self.0.held_at(player, held, epoch, time_ms),
            Ok(EntityMessage::Weapon { bone, build, .. }) => self.0.weapon(player, bone, build),
            Ok(state @ (EntityMessage::Clothes { ped, .. } | EntityMessage::Appearance { ped, .. } | EntityMessage::Moisture { ped, .. } | EntityMessage::Style { ped, .. })) if !ped.is_none() => {
                self.0.population_state(player, Command::NpcShown { ped, state });
            }
            Ok(EntityMessage::Clothes { pieces, .. }) => self.0.clothes(player, pieces),
            Ok(EntityMessage::Appearance { part, pieces, .. }) => self.0.appearance(player, part, pieces),
            Ok(EntityMessage::Opacity { entity, alpha }) => self.0.opacity(player, entity, alpha),
            Ok(EntityMessage::Moisture { ped, wet, sweat }) if ped.is_none() => self.0.moisture(player, wet, sweat),
            Ok(EntityMessage::Style { motion, pace, .. }) => self.0.style(player, motion, pace),
            Ok(EntityMessage::Frozen { entity, on }) => self.0.frozen(player, entity, on),
            Ok(EntityMessage::Hit { ped, from, damage, weapon }) => self.0.hit_at(player, from, ped, damage, weapon, None),
            Ok(EntityMessage::HitAt { ped, from, damage, weapon, stamp }) => self.0.hit_at(player, from, ped, damage, weapon, Some(stamp)),
            Ok(EntityMessage::Clip { clip, .. }) => self.0.clip(player, clip),
            Ok(EntityMessage::Clips { ped, time_ms, clips }) if !ped.is_none() => self.0.population_state(player, Command::NpcClips { ped, time_ms, clips }),
            Ok(EntityMessage::Clips { time_ms, clips, .. }) => self.0.clips(player, time_ms, clips),
            Ok(EntityMessage::Act { act, .. }) => self.0.act(player, act),
            Ok(EntityMessage::PhoneAt { act, epoch, time_ms, .. }) => self.0.phone_at(player, act, epoch, time_ms),
            Ok(EntityMessage::Aim { point, .. }) => self.0.aim(player, point),
            Ok(EntityMessage::Board { vehicle, seat, take, .. }) => self.0.board(player, vehicle, seat, take),
            Ok(EntityMessage::VehicleLook { vehicle, look }) => self.0.vehicle_look(player, vehicle, look),
            Ok(EntityMessage::VehicleHit { vehicle, tyres, windows }) => self.0.vehicle_hit(player, vehicle, tyres, windows),
            Ok(EntityMessage::VehicleWear { vehicle, wear }) => self.0.vehicle_wear(player, vehicle, wear),
            Ok(EntityMessage::VehicleParts { vehicle, parts }) => self.0.vehicle_parts(player, vehicle, parts),
            Ok(EntityMessage::Strike { target, key, .. }) => self.0.strike(player, target, key),
            // (Au débit des événements du joueur, compté par la couche : au journal de débogage seulement.)
            Ok(other) => tracing::debug!("synchro : le joueur {player} envoie un message réservé au serveur : {other:?}"),
            Err(e) => tracing::debug!("synchro : message d'entité illisible du joueur {player} : {e}"),
        }
    }

    fn entity(&self, script_id: i64) -> Option<EntityState> {
        let e = self.0.state(ids::from_script_id(script_id)?)?;
        let (position, heading_degrees) = e.pose.unwrap_or(([0.0; 3], 0.0));
        Some(EntityState { position, heading_degrees, owner: e.owner, kind: kind(e.kind), model: e.model })
    }

    fn entities(&self) -> Vec<(i64, EntityKind)> {
        self.0.entities().into_iter().map(|(id, k)| (ids::script_id(id), kind(k))).collect()
    }

    fn create_vehicle(&self, model: u64, position: [f32; 3], heading_degrees: f32) -> Option<i64> {
        self.0.create_vehicle(model, 0, position, heading_degrees).map(ids::script_id)
    }

    fn create_ped(&self, model: u64, position: [f32; 3], heading_degrees: f32, resource: u32) -> Option<i64> {
        self.0.create_ped(model, 0, position, heading_degrees, resource).map(ids::script_id)
    }

    fn create_object(&self, model: u64, position: [f32; 3]) -> Option<i64> {
        self.0.create_object(Object { model, instance: 0, owner: 0, position, rotation: [0.0; 3], alpha: u8::MAX, on: None }).map(ids::script_id)
    }

    fn object(&self, script_id: i64) -> Option<ObjectState> {
        let o = self.0.object(ids::from_script_id(script_id)?)?;
        Some(ObjectState { position: o.position, rotation: o.rotation, alpha: o.alpha })
    }

    fn change_object(&self, script_id: i64, to: ObjectState) -> bool {
        ids::from_script_id(script_id).is_some_and(|id| self.0.change_object(id, |o| (o.position, o.rotation, o.alpha) = (to.position, to.rotation, to.alpha)))
    }

    fn delete(&self, script_id: i64) -> bool {
        ids::from_script_id(script_id).is_some_and(|id| self.0.delete(id))
    }

    fn tells_witnesses(&self) -> bool {
        self.0.awake()
    }

    fn watch(&self, script_id: i64, on: bool) {
        if let Some(id) = ids::from_script_id(script_id) {
            self.0.watch(id, on);
        }
    }

    fn witnesses(&self) -> Vec<(u32, i64, bool)> {
        self.0.witnesses().into_iter().map(|(player, id, knows)| (player, ids::script_id(id), knows)).collect()
    }

    fn seats(&self) -> Vec<(i64, i64, i8)> {
        self.0.snapshot().seats.iter().map(|&(ped, vehicle, seat)| (ids::script_id(ped), ids::script_id(vehicle), seat)).collect()
    }
}

fn kind(number: u8) -> EntityKind {
    match number {
        macca_sync::KIND_VEHICLE => EntityKind::Vehicle,
        macca_sync::KIND_OBJECT => EntityKind::Object,
        _ => EntityKind::Ped,
    }
}

/// Avant toute arrivée de joueur. Sans voie, ou si son fil ne démarre pas : endormie, et le journal le dit.
/// Rend de quoi lire la place des joueurs, pour le vocal.
pub fn attach(server: &Server, mut r: Settings, lane: Option<Arc<dyn FastLane>>, robot: Option<RobotSettings>) -> macca_world::Whereabouts {
    let shared_link = server.shared_clock();
    // Le battement de la synchronisation est celui de la grille commune (`scripting_serverTickRate`).
    r.hz = shared_link.hz();
    if r.hz != 60 {
        tracing::warn!("{}", macca_locales::say("sync_grid", &[&r.hz]));
    }
    let summary = macca_locales::say("sync_summary", &[&r.hz, &r.enter_m, &r.exit_m, &r.max_peds, &r.max_vehicles]);
    let time: ClockSource = Arc::new(move || {
        let (us, tick, start_us) = shared_link.read();
        TickTime { tick, start_us, us }
    });
    let handle = match lane {
        Some(lane) => {
            match Handle::launch(r, lane, time.clone()) {
                Ok(p) => {
                    tracing::info!("{}", macca_locales::say("sync_running", &[&summary]));
                    p
                }
                Err(e) => {
                    tracing::error!("{}", macca_locales::say("sync_asleep", &[&e]));
                    Handle::asleep()
                }
            }
        }
        None => {
            tracing::info!("{}", macca_locales::say("sync_no_fast_path", &[]));
            Handle::asleep()
        }
    };
    let robot = robot.filter(|_| handle.awake()).map(|settings| {
        tracing::info!("joueur d'essai : en marche (dev_robot)");
        let robots = (0..settings.count).map(|k| Robot::new(settings.clone(), k)).collect();
        (RefCell::new(robots), time)
    });
    let whereabouts = handle.whereabouts();
    server.attach_sync(Rc::new(Bridge(handle, robot)));
    whereabouts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(v: &[(&str, &str)]) -> Vec<(String, String, bool)> {
        v.iter().map(|(n, x)| ((*n).to_owned(), (*x).to_owned(), false)).collect()
    }

    #[test]
    fn sync_settings_from_convars() {
        let r = settings(&[]).unwrap();
        assert_eq!((r.enter_m, r.exit_m, r.max_peds, r.max_vehicles), (150.0, 180.0, 64, 96));
        let r = settings(&c(&[
            ("sync_zoneEnterMeters", "100"),
            ("SYNC_zoneExitMeters", " 120.5 "),
            ("sync_maxVisiblePeds", "32"),
            ("sync_maxVisibleVehicles", "16"),
        ]))
        .unwrap();
        assert_eq!((r.enter_m, r.exit_m, r.max_peds, r.max_vehicles), (100.0, 120.5, 32, 16));
        // Illisible, incohérent, au-delà des cases de la liaison : des erreurs de réglage.
        assert!(settings(&c(&[("sync_zoneEnterMeters", "loin")])).is_err());
        assert!(settings(&c(&[("sync_zoneExitMeters", "100")])).is_err(), "la sortie avant l'entrée");
        assert!(settings(&c(&[("sync_maxVisiblePeds", "-1")])).is_err());
        assert!(settings(&c(&[("sync_maxVisiblePeds", "400"), ("sync_maxVisibleVehicles", "200")])).is_err());
        // Ce que créent les scripts des joueurs : permis et 50 au plus par défaut ; `relaxed` et `strict` le ferment.
        let r = settings(&[]).unwrap();
        assert_eq!((r.lockdown, r.max_script_entities), (Lockdown::Inactive, 50));
        let r = settings(&c(&[("sv_entityLockdown", "Strict"), ("sync_maxScriptEntities", "0")])).unwrap();
        assert_eq!((r.lockdown, r.max_script_entities), (Lockdown::Closed, 0));
        assert!(settings(&c(&[("sv_entityLockdown", "on")])).is_err());
        assert!(settings(&c(&[("sync_maxScriptEntities", "65")])).is_err(), "au-delà des cases de la liaison");
        // La zone grise des vitesses : observer par défaut, corriger sur réglage ; les plafonds positifs.
        assert_eq!(settings(&[]).unwrap().speed_check, SpeedCheck::Observe);
        let r = settings(&c(&[("sync_speedCheck", "Correct"), ("sync_maxPedSpeed", "45"), ("sync_maxVehicleSpeed", "120")]))
            .unwrap();
        assert_eq!((r.speed_check, r.max_ped_speed, r.max_vehicle_speed), (SpeedCheck::Correct, 45.0, 120.0));
        assert!(settings(&c(&[("sync_speedCheck", "punir")])).is_err());
        assert!(settings(&c(&[("sync_maxPedSpeed", "0")])).is_err());
        // La population : partagée par zones par défaut, de 100 m à 160 m, 10 s entre deux changements.
        let r = settings(&[]).unwrap();
        assert_eq!((r.population, r.areas.join_m, r.areas.leave_m, r.areas.dwell_us), (PopulationMode::Shared, 100.0, 160.0, 10_000_000));
        let r = settings(&c(&[("population_mode", "local"), ("population_areaJoinMeters", "80"), ("population_areaLeaveMeters", "120"), ("population_areaDwellMs", "5000")]))
            .unwrap();
        assert_eq!((r.population, r.areas.join_m, r.areas.leave_m, r.areas.dwell_us), (PopulationMode::Local, 80.0, 120.0, 5_000_000));
        assert!(settings(&c(&[("population_mode", "partout")])).is_err());
        assert!(settings(&c(&[("population_areaLeaveMeters", "50")])).is_err(), "la sortie avant l'entrée");
    }

    /// Le maximum qu'une page de réglage annonce est celui du code : juste lui passe, un de plus arrête le lancement.
    #[test]
    fn the_pages_tell_the_real_limits() {
        for (name, most) in [
            ("sync_bodyMeters", 200),
            ("sync_zoneExitMeters", 2_000),
            ("population_areaLeaveMeters", 2_000),
            ("population_areaDwellMs", 600_000),
            ("sync_maxScriptEntities", 64),
        ] {
            let page = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../docs/reference/convars/{name}.md"));
            assert!(std::fs::read_to_string(page).unwrap().contains(&most.to_string()), "{name} : sa page ne dit pas {most}");
            assert!(settings(&c(&[(name, &most.to_string())])).is_ok(), "{name} {most}");
            assert!(settings(&c(&[(name, &(most + 1).to_string())])).is_err(), "{name} : au-delà de {most}");
        }
    }

    #[test]
    fn a_hit_and_an_explosion_are_shown_to_the_scripts_with_their_fields() {
        let bridge = Bridge(Handle::asleep(), None);
        let field = |data: &ScriptValue, name: &str| {
            let ScriptValue::Table(t) = data else { panic!("{data:?}") };
            t.iter().find(|f| f.0 == ScriptValue::text(name)).map(|f| f.1.clone())
        };
        let ped = macca_sync::NetId { index: 3, generation: 1 };
        let hit = EntityMessage::Hit { ped, from: macca_sync::NetId::NONE, damage: 40, weapon: 0xfedc_ba98 };
        let (name, data) = bridge.proposal(&hit.to_bytes()).unwrap();
        assert_eq!((name, field(&data, "hitGlobalId")), (DAMAGE, Some(ScriptValue::Integer(ids::script_id(ped)))));
        assert_eq!(field(&data, "parentGlobalId"), Some(ScriptValue::Integer(0)), "le joueur lui-même");
        assert_eq!(field(&data, "weaponDamage"), Some(ScriptValue::Integer(40)));
        assert_eq!(field(&data, "weaponType"), Some(ScriptValue::Integer(i64::from(0xfedc_ba98_u32.cast_signed()))), "signée, comme en Lua");
        let blast = EntityMessage::Blast { ped: macca_sync::NetId::NONE, kind: 2, power: 150, at: [1.0, 2.0, 3.0] };
        let (name, data) = bridge.proposal(&blast.to_bytes()).unwrap();
        assert_eq!((name, field(&data, "damageScale"), field(&data, "posZ")), (EXPLOSION, Some(ScriptValue::Float(1.5)), Some(ScriptValue::Float(3.0))));
        assert!(bridge.proposal(&EntityMessage::PedModel { model: 1 }.to_bytes()).is_none());
        assert!(bridge.proposal(&[255, 0]).is_none(), "illisible");
    }

    /// Deux joueurs côte à côte : ce que l'un dit d'un point hors du monde n'arrive pas chez l'autre, et le message suivant passe.
    #[test]
    fn a_place_out_of_the_world_never_reaches_another_player() {
        use std::sync::atomic::{AtomicU64, Ordering};
        use macca_sync::{Header, KIND_OBJECT, KIND_PED, NetId, PedPose, Pose, VehiclePose};
        let tick = Arc::new(AtomicU64::new(60));
        let time: ClockSource = { let tick = tick.clone(); Arc::new(move || TickTime::at_tick(tick.load(Ordering::Acquire), 60)) };
        let lane = Arc::new(macca_sync::MemoryLane::default());
        let p = Bridge(Handle::launch(Settings::default(), lane.clone(), time).unwrap(), None);
        let mut got: Vec<(u32, EntityMessage)> = Vec::new();
        type Done<'a> = &'a dyn Fn(&[(u32, EntityMessage)]) -> bool;
        let mut wait = |what: &str, done: Done| {
            for _ in 0..3000 {
                got.extend(p.messages().iter().map(|(player, m)| (*player, EntityMessage::from_bytes(m).unwrap())));
                if done(&got) {
                    return std::mem::take(&mut got);
                }
                tick.fetch_add(1, Ordering::AcqRel);
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            panic!("{what} n'arrive pas : {got:?}");
        };
        let ped = |at| Pose::Ped(PedPose { position: at, ..PedPose::default() });
        let car = |at| VehiclePose { position: at, ..VehiclePose::default() };
        for player in [1, 2] {
            lane.connect(player, 1 << 20);
            p.arrival(player, 0).unwrap();
            let header = Header { netid: p.0.ped(player).unwrap(), epoch: 1, sequence: 1, tick: 60, offset_us: 0 };
            p.0.pose(player, Pose::Ped(PedPose { header, position: [player as f32, 0.0, 0.0], ..PedPose::default() }));
        }
        wait("l'un chez l'autre", &|got| got.iter().filter(|(_, m)| matches!(m, EntityMessage::Create { .. })).count() == 2);
        let scripted = |kind, at| EntityMessage::SpawnScripted { token: 1, kind, resource: 1, model: 5, pose: if kind == KIND_PED { ped(at) } else { Pose::Vehicle(car(at)) } };
        let object = p.creating(1, &scripted(KIND_OBJECT, [3.0, 0.0, 0.0]).to_bytes()).unwrap();
        assert!(p.settle(object, true));
        let object = ids::from_script_id(object).unwrap();
        wait("l'objet", &|got| got.iter().any(|(to, m)| *to == 2 && matches!(m, EntityMessage::Create { netid, .. } if *netid == object)));
        let me = NetId::NONE;
        for (n, bad) in [[0.0, 0.0, f32::MAX], [1e6, 0.0, 0.0], [0.0, -60_000.0, 5.0]].into_iter().enumerate() {
            for kind in [KIND_PED, KIND_OBJECT] {
                assert_eq!(p.creating(1, &scripted(kind, bad).to_bytes()), Some(0), "refusée, et il l'apprend");
            }
            for m in [
                EntityMessage::Aim { ped: me, point: bad },
                EntityMessage::Flight { ped: me, model: 9, time_ms: 1, at: bad, turn: [0; 3] },
                EntityMessage::ObjectAt { netid: object, alpha: 255, position: bad, rotation: [0; 3] },
                EntityMessage::Spawn { token: 2, kind: KIND_PED, model: 5, pose: ped(bad) },
                EntityMessage::DriveNew { token: 3, model: 5, pose: car(bad) },
                EntityMessage::Drive { vehicle: me, model: 5, seat: -1, pose: Pose::Vehicle(car(bad)) },
                EntityMessage::Blast { ped: me, kind: 0, power: 1, at: bad },
                EntityMessage::Glass { ped: me, at: [1.0, 0.0, 0.0], push: bad, profile: 0 },
            ] {
                p.player_message(1, &m.to_bytes());
            }
            let good = [n as f32, 2.0, 3.0];
            p.player_message(1, &EntityMessage::Flight { ped: me, model: 9, time_ms: 1, at: good, turn: [0; 3] }.to_bytes());
            let after = wait("le bon message", &|got| got.iter().any(|(to, m)| *to == 2 && matches!(m, EntityMessage::Flight { at, .. } if *at == good)));
            assert!(after.iter().all(|(_, m)| m.in_world()), "{after:?}");
            assert!(!after.iter().any(|(_, m)| matches!(m, EntityMessage::Spawned { .. } | EntityMessage::Driving { .. } | EntityMessage::DrivingNew { .. } | EntityMessage::Glass { .. })), "{after:?}");
        }
    }

    /// Endormie : le personnage existe quand même, à l'origine, sans accueil ni message.
    #[test]
    fn bridge_asleep() {
        let p = Bridge(Handle::asleep(), None);
        assert_eq!(p.arrival(3, 0), None);
        let ped = p.ped(3).unwrap();
        assert_eq!(ped, 1 << 24, "l'index 0, la génération 1");
        assert_eq!(p.entity(ped), Some(EntityState { owner: 3, ..EntityState::default() }));
        assert_eq!(p.entity(ped + 1), None);
        assert_eq!(p.entity(0), None);
        assert!(p.messages().is_empty());
        p.departure(3);
        assert_eq!(p.entity(ped), None, "parti");
        assert_eq!(p.ped(3), None);
    }

    /// L'accueil sort en octets du format figé.
    #[test]
    fn bridge_running() {
        let lane = Arc::new(macca_sync::MemoryLane::default());
        let time: ClockSource = Arc::new(|| TickTime::at_tick(60, 60));
        let p = Bridge(Handle::launch(Settings::default(), lane, time).unwrap(), None);
        let welcome = p.arrival(1, 0).unwrap();
        let expected_one = macca_sync::EntityMessage::Welcome { netid: macca_sync::NetId { index: 0, generation: 1 }, epoch: 1 };
        assert_eq!(macca_sync::EntityMessage::from_bytes(&welcome), Ok(expected_one));
        assert_eq!(p.ped(1), Some(1 << 24));
    }
}
