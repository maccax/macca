//! La synchronisation qui tourne, et ce que le pont lui prête : le réseau, l'heure commune, la population du moteur. Son code est dans
//! `macca-sync-client` ; le pont ne passe que par son entrée ([`Synchronization`]).

use std::sync::{Mutex, OnceLock};

use macca_resources::time::ServerClock;
use macca_sync_client::entry::{Network, Ours, Post, SceneTime, Surroundings, Synchronization};
pub(crate) use macca_sync_client::entry::Sharing;

/// Celles qui existent : la nôtre. La première tourne, sauf si `MACCA_SYNC` en nomme une autre (les essais).
static ALL: [&dyn Synchronization; 1] = [&Ours];

pub(crate) fn chosen() -> &'static dyn Synchronization {
    static CHOSEN: OnceLock<&'static dyn Synchronization> = OnceLock::new();
    *CHOSEN.get_or_init(|| {
        let Some(name) = std::env::var("MACCA_SYNC").ok().filter(|n| !n.trim().is_empty()) else { return ALL[0] };
        let found = ALL.iter().find(|s| s.name().eq_ignore_ascii_case(name.trim()));
        match found {
            Some(s) => tracing::info!(target: "macca_bridge", "synchronisation : {} (MACCA_SYNC)", s.name()),
            None => tracing::warn!(target: "macca_bridge", "synchronisation : MACCA_SYNC={} inconnue, {} tourne", name.trim(), ALL[0].name()),
        }
        *found.unwrap_or(&ALL[0])
    })
}

/// Pourquoi le serveur n'a pas voulu d'une entité, pour la console du créateur ([`macca_sync::refusals`]).
pub(crate) fn refusal(reason: u8) -> &'static str {
    use macca_sync::refusals;
    match reason {
        refusals::FULL => "this player already has as many shared entities as the server allows (sync_maxScriptEntities)",
        refusals::LOCKED => "this server does not let client scripts create shared entities (sv_entityLockdown)",
        refusals::CANCELLED => "a server resource refused it (entityCreating)",
        refusals::INVALID => "only a ped, a vehicle or an object that exists can be shared",
        refusals::EXHAUSTED => "the server has no network ID left",
        _ => "the server refused to share it",
    }
}

/// Avant que le jeu tourne.
pub(crate) fn install() {
    chosen().install(Surroundings { population });
}

/// La liaison avec le serveur est ouverte.
pub(crate) fn attach(poses: macca_link::game::GamePoses) {
    chosen().attach(Box::new(PoseTable { poses, clock: Mutex::new(None) }));
}

/// Le réseau de la synchronisation, sur la table des poses de la liaison.
struct PoseTable {
    poses: macca_link::game::GamePoses,
    /// Prise à la naissance du client de la couche.
    clock: Mutex<Option<ServerClock>>,
}

impl Network for PoseTable {
    fn remote(&self, slot: u16, netid: macca_sync::NetId, out: &mut Vec<macca_sync::PedPose>) {
        let Ok(s) = self.poses.read_remote(slot) else { return };
        if !s.occupied || s.netid != netid {
            return;
        }
        out.extend(s.poses.iter().flatten().filter_map(|p| match p {
            macca_sync::Pose::Ped(p) => Some(*p),
            macca_sync::Pose::Vehicle(_) => None,
        }));
        out.sort_by_key(|p| (p.header.epoch, p.header.sequence));
    }

    fn write_local(&self, pose: &macca_sync::PedPose) {
        let _ = self.poses.write_local(macca_link::table::LOCAL_PED, &macca_sync::Pose::Ped(*pose));
    }

    fn release(&self, slot: u16, netid: macca_sync::NetId) {
        let _ = self.poses.release_slot(slot, netid);
    }

    fn scene_time(&self) -> Option<SceneTime> {
        let mut clock = self.clock.lock().unwrap_or_else(|e| e.into_inner());
        if clock.is_none() {
            *clock = macca_resources::server_clock();
        }
        let c = clock.as_ref()?;
        let ((tick, offset_us), hz) = (c.now()?, c.hz()?);
        Some(SceneTime { tick: tick as u32, offset_us, hz })
    }

    fn send_ped_model(&self, model: u64) -> bool {
        self.poses.send_ped_model(model).is_ok()
    }

    fn remote_vehicles(&self, slot: u16, netid: macca_sync::NetId, out: &mut Vec<macca_sync::VehiclePose>) {
        let Ok(s) = self.poses.read_remote(slot) else { return };
        if !s.occupied || s.netid != netid {
            return;
        }
        out.extend(s.poses.iter().flatten().filter_map(|p| match p {
            macca_sync::Pose::Vehicle(v) => Some(*v),
            macca_sync::Pose::Ped(_) => None,
        }));
        out.sort_by_key(|p| (p.header.epoch, p.header.sequence));
    }

    fn write_local_vehicle(&self, pose: &macca_sync::VehiclePose) {
        let _ = self.poses.write_local(macca_link::table::LOCAL_VEHICLE, &macca_sync::Pose::Vehicle(*pose));
    }

    fn clear_local_vehicle(&self) {
        let _ = self.poses.free_local(macca_link::table::LOCAL_VEHICLE);
    }

    fn send_drive(&self, vehicle: macca_sync::NetId, model: u64, seat: i8, pose: macca_sync::Pose) -> bool {
        self.poses.send_entity(&macca_sync::EntityMessage::Drive { vehicle, model, seat, pose }).is_ok()
    }

    fn send_clothes(&self, pieces: &[(u32, u32)]) -> bool {
        let pieces = macca_sync::Pieces::from_slice(pieces);
        self.poses.send_entity(&macca_sync::EntityMessage::Clothes { ped: macca_sync::NetId::NONE, pieces }).is_ok()
    }

    fn send_appearance(&self, part: u8, pieces: &[(u32, u32)]) -> bool {
        let pieces = macca_sync::Pieces::from_slice(pieces);
        self.poses.send_entity(&macca_sync::EntityMessage::Appearance { ped: macca_sync::NetId::NONE, part, pieces }).is_ok()
    }

    fn send_hit(&self, ped: macca_sync::NetId, damage: u16, weapon: u32) -> bool {
        // Le serveur met le personnage du tireur.
        self.poses.send_entity(&macca_sync::EntityMessage::Hit { ped, from: macca_sync::NetId::NONE, damage, weapon }).is_ok()
    }

    fn send_act(&self, act: u8) -> bool {
        self.poses.send_entity(&macca_sync::EntityMessage::Act { ped: macca_sync::NetId::NONE, act }).is_ok()
    }

    fn send_message(&self, m: &macca_sync::EntityMessage) -> bool {
        self.poses.send_entity(m).is_ok()
    }

    fn body_sender(&self) -> Post {
        let poses = self.poses.clone();
        Box::new(move |m| {
            let _ = poses.send_now(m);
        })
    }

    fn write_population(&self, slot: usize, pose: Option<&macca_sync::Pose>) {
        let _ = match pose {
            Some(p) => self.poses.write_local(slot, p),
            None => self.poses.free_local(slot),
        };
    }

    fn send_look(&self, outfit: u32, weapon: u32) -> bool {
        // Le serveur prend le personnage du joueur, pas celui-ci.
        self.poses.send_entity(&macca_sync::EntityMessage::Look { ped: macca_sync::NetId::NONE, outfit, weapon }).is_ok()
    }
}

/// Les densités de la foule que demande le serveur : par nos accroches, dans tout programme ; sinon, par celles que prête le moteur.
fn population(peds: f32, traffic: f32, parked: f32) -> bool {
    if crate::game::population::set(peds, traffic, parked) {
        // Celles du moteur, s'il en a, se multiplieraient aux nôtres : le choix du joueur dans F1 ne vaut pas chez un serveur.
        crate::host_api::population(1.0, 1.0, 1.0);
        return true;
    }
    crate::host_api::population(peds, traffic, parked)
}
