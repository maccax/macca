//! Les véhicules des scripts du serveur : à personne tant que nul ne les conduit, montrés à qui approche, retirés avec la ressource qui les a
//! créés. Un véhicule qu'un joueur simule se supprime d'abord chez lui ([`DELETE_EVENT`]).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use mlua::Value;

use super::api::integer_of;
use super::{Engine, Resource};
use crate::models::{self, Kind};
use crate::transport::{Message, Target};
use crate::value::ScriptValue;

/// Le serveur fait supprimer une entité par le jeu qui la simule ; aucune ressource ne le reçoit.
pub(super) const DELETE_EVENT: &str = "macca:deleteEntity";
/// Le monde, comme pour une pose reçue.
const LIMIT_M: f32 = 50_000.0;

/// Les véhicules créés, par numéro de ressource ; et ceux déjà supprimés que le monde montre encore.
#[derive(Default)]
pub(super) struct Created(RefCell<HashMap<u32, Vec<i64>>>, RefCell<HashSet<i64>>);

impl Engine {
    pub(super) fn create_vehicle(&self, r: &Resource, model: u32, position: [f32; 3], heading: f32) -> Result<i64, String> {
        let known = models::list(Kind::Vehicles).iter().find(|m| m.hash == model).ok_or("this model is not a vehicle")?;
        if !heading.is_finite() || !position.iter().all(|x| x.abs() < LIMIT_M) {
            return Err("a position in the world and a heading in degrees are expected".to_owned());
        }
        // Le code du nom, celui des jeux ; sans nom connu, son empreinte, que les jeux savent lire.
        let code = if known.name.is_empty() { u64::from(model) } else { crate::hash::code64(known.name.to_ascii_lowercase().as_bytes()) };
        let id = self.sync().and_then(|s| s.create_vehicle(code, position, heading)).ok_or("the synchronization of entities is not running")?;
        self.created.0.borrow_mut().entry(r.number).or_default().push(id);
        Ok(id)
    }

    /// Un objet du serveur : son modèle n'est dans aucune liste, le jeu de chaque joueur le cherche.
    pub(super) fn create_object(&self, r: &Resource, model: u32, position: [f32; 3]) -> Result<i64, String> {
        if model == 0 || !position.iter().all(|x| x.abs() < LIMIT_M) {
            return Err("a model and a position in the world are expected".to_owned());
        }
        let id = self.sync().and_then(|s| s.create_object(u64::from(model), position)).ok_or("no object can be created now: the synchronization of entities is not running, or there are too many")?;
        self.created.0.borrow_mut().entry(r.number).or_default().push(id);
        Ok(id)
    }

    /// Ce qu'un script du serveur change à un objet du serveur : sa place, sa rotation (en degrés chez le script, en radians sur le fil), s'il se voit.
    /// `None` : ce n'en est pas un.
    pub(super) fn change_object(&self, name: &str, a: &[Value]) -> Option<Result<bool, String>> {
        let (sync, id) = (self.sync()?, integer_of(a.first())?);
        let mut to = sync.object(id)?;
        let number = |i: usize| match a.get(i) {
            Some(Value::Integer(n)) => Ok(*n as f32),
            Some(Value::Number(x)) if x.is_finite() => Ok(*x as f32),
            _ => Err(format!("{name}: argument {}: a number is expected", i + 1)),
        };
        let three = || match a.get(1) {
            Some(Value::Vector(v)) => Ok([v.x(), v.y(), v.z()]),
            _ => Ok([number(1)?, number(2)?, number(3)?]),
        };
        let changed = match name {
            "SetEntityCoords" | "SetEntityCoordsNoOffset" => three().map(|p| to.position = p),
            "SetEntityRotation" => three().map(|r| to.rotation = r.map(f32::to_radians)),
            "SetEntityHeading" => number(1).map(|h| to.rotation = [0.0, 0.0, h.to_radians()]),
            "SetEntityAlpha" => number(1).map(|n| to.alpha = n.clamp(0.0, 255.0) as u8),
            "SetEntityVisible" => match a.get(1) {
                Some(Value::Boolean(shown)) => {
                    to.alpha = if *shown { u8::MAX } else { 0 };
                    Ok(())
                }
                _ => Err(format!("{name}: argument 2: true or false is expected")),
            },
            // Il l'est toujours.
            "FreezeEntityPosition" => return Some(Ok(true)),
            _ => return Some(Err(format!("{name} is not available on an object of the server"))),
        };
        Some(changed.and_then(|()| {
            if !to.position.iter().all(|x| x.abs() < LIMIT_M) || !to.rotation.iter().all(|x| x.is_finite()) {
                return Err(format!("{name}: a place in the world is expected"));
            }
            Ok(sync.change_object(id, to))
        }))
    }

    /// Faux : pas un véhicule connu, ou déjà supprimé.
    pub(super) fn delete_entity(&self, id: i64) -> bool {
        let Some(sync) = self.sync() else { return false };
        let owner = sync.entity(id).map_or(0, |e| e.owner);
        // Le monde le retire à son prochain pas, ou à la sortie de son conducteur.
        let mut leaving = self.created.1.borrow_mut();
        leaving.retain(|&n| sync.entity(n).is_some());
        if leaving.contains(&id) || !sync.delete(id) {
            return false;
        }
        leaving.insert(id);
        drop(leaving);
        self.created.0.borrow_mut().values_mut().for_each(|all| all.retain(|&n| n != id));
        if owner != 0 && let Ok(payload) = crate::msgpack::encoder_arguments(&[ScriptValue::Integer(id)]) {
            self.send(Target::Player(owner), Message::Event { name: DELETE_EVENT.into(), payload: payload.into() });
        }
        true
    }

    /// Une ressource arrêtée emporte ses véhicules.
    pub(super) fn delete_created(&self, resource: u32) {
        let all = self.created.0.borrow_mut().remove(&resource).unwrap_or_default();
        for id in all {
            self.delete_entity(id);
        }
    }

    /// Côté client : le serveur supprime une entité que mon jeu simule.
    pub(super) fn told_to_delete(&self, payload: &[u8]) {
        let arguments = crate::msgpack::decode_arguments(payload).unwrap_or_default();
        if let (Some(ScriptValue::Integer(id)), Some(host)) = (arguments.first(), &self.host) {
            host.delete_entity(*id);
        }
    }
}
