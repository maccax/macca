//! Les natives qu'un script du serveur appelle sur l'entité d'un joueur : le jeu qui la simule fait l'appel. Sans personne pour la simuler,
//! rien ne se passe. Le serveur vérifie les arguments ; le client ne fait que les natives de cette liste.

use std::sync::OnceLock;

use mlua::Value;

use super::Engine;
use super::api::integer_of;
use crate::natives::{Native, TableNatives};
use crate::transport::{Message, Target};
use crate::value::ScriptValue;

/// Le serveur demande une native ; aucune ressource ne le reçoit.
pub(super) const EVENT: &str = "macca:native";

/// Leur premier argument est l'entité. Seulement des valeurs simples : ni adresse, ni texte, ni retour attendu.
pub(crate) const NATIVES: [&str; 60] = [
    "SetEntityCoords",
    "SetEntityCoordsNoOffset",
    "SetEntityHeading",
    "SetEntityRotation",
    "SetEntityVelocity",
    "SetEntityHealth",
    "SetEntityInvincible",
    "SetEntityVisible",
    "SetEntityCollision",
    "SetEntityAlpha",
    "FreezeEntityPosition",
    "ActivatePhysics",
    "SetVehicleDoorsLocked",
    "SetVehicleDoorOpen",
    "SetVehicleDoorShut",
    "SetVehicleEngineOn",
    "SetVehicleEngineHealth",
    "SetVehicleBodyHealth",
    "SetVehicleDirtLevel",
    "SetVehicleFixed",
    "SetVehicleUndriveable",
    "SetVehicleForwardSpeed",
    "SetVehicleOnGroundProperly",
    "SetPedIntoVehicle",
    "TaskWarpPedIntoVehicle",
    "TaskEnterVehicle",
    "TaskLeaveAnyVehicle",
    "ClearPedTasks",
    "ClearPedTasksImmediately",
    "ClearPedSecondaryTask",
    "SetCurrentPedWeapon",
    "SetPedCanRagdoll",
    "ClearPedBloodDamage",
    "ResurrectPed",
    "ClearPlayerWantedLevel",
    // Un personnage du serveur : où aller, qui combattre, comment se tenir.
    "TaskGoToCoordAnyMeans",
    "TaskGoToEntity",
    "TaskFollowToOffsetOfEntity",
    "TaskWanderStandard",
    "TaskWanderInArea",
    "TaskStandStill",
    "TaskTurnPedToFaceEntity",
    "TaskTurnPedToFaceCoord",
    "TaskCombatPed",
    "TaskHandsUp",
    "TaskCower",
    "TaskVehicleDriveToCoord",
    "TaskVehicleDriveWander",
    "SetBlockingOfNonTemporaryEvents",
    "SetPedKeepTask",
    "SetPedRelationshipGroupHash",
    "SetPedAccuracy",
    "SetPedCombatAbility",
    "SetPedCombatAttributes",
    "SetPedFleeAttributes",
    "SetPedMaxMoveBlendRatio",
    "ResetPedMaxMoveBlendRatio",
    "SetPedMaxHealth",
    "SetEntityMaxHealth",
    "SetEntityCanBeDamaged",
];

/// La table, celle du programme du serveur : lue une fois, au démarrage ([`prepare`]).
fn table() -> &'static TableNatives {
    static TABLE: OnceLock<TableNatives> = OnceLock::new();
    TABLE.get_or_init(TableNatives::builtin)
}

/// Lit la table à côté : 13 ms au premier appel d'un script, autrement.
pub(super) fn prepare() {
    std::thread::spawn(table);
}

/// Une native de la liste.
fn native(name: &str) -> Option<&'static Native> {
    table().find(name).map(|n| &**n)
}

impl Engine {
    /// Vrai : la demande est partie vers le jeu qui simule l'entité. Faux : elle n'existe pas, ou personne ne la simule.
    pub(super) fn ask_native(&self, name: &str, given: Vec<Value>) -> Result<bool, String> {
        if let Some(done) = self.change_object(name, &given) {
            return done;
        }
        let native = native(name).ok_or_else(|| format!("{name} is not available"))?;
        let entity = integer_of(given.first()).ok_or_else(|| format!("{name}: argument 1: an entity is expected"))?;
        let arguments = native.plain(given)?;
        let owner = self.sync().and_then(|s| s.entity(entity)).map_or(0, |e| e.owner);
        if owner == 0 {
            return Ok(false);
        }
        let payload = crate::msgpack::encoder_arguments(&[ScriptValue::text(name), ScriptValue::List(arguments)])?;
        self.send(Target::Player(owner), Message::Event { name: EVENT.into(), payload: payload.into() });
        Ok(true)
    }

    /// Côté client. Une entité pas encore arrivée ici, ou déjà partie : rien.
    pub(super) fn asked_native(&self, payload: &[u8]) {
        let Some(host) = self.host.as_deref() else { return };
        let arguments = crate::msgpack::decode_arguments(payload).unwrap_or_default();
        let [name, ScriptValue::List(values)] = &arguments[..] else { return };
        let Some(native) = name.as_text().filter(|n| NATIVES.contains(n)).and_then(|n| self.natives.find(n)) else { return };
        if let Err(e) = native.call_plain(values, host) {
            self.rare_alert(&format!("native-serveur:{}", native.name), || format!("server call not done: {e}"));
        }
    }
}
