//! La synchronisation des entités vue du fil des scripts du serveur. Elle vit sur son propre fil (`macca-world`),
//! branchée par le programme serveur ([`crate::server::Server::attach_sync`]) ; la couche ne l'attend jamais.
//! Le numéro d'une entité vu des scripts est un entier positif, 0 pour « aucune entité ».

use std::sync::Arc;

/// Ce que les scripts lisent d'une entité.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntityState {
    /// Sa dernière position acceptée, en mètres ; l'origine avant sa première pose.
    pub position: [f32; 3],
    /// En degrés, de 0 à 360.
    pub heading_degrees: f32,
    /// Le joueur qui la simule ; 0 : le serveur.
    pub owner: u32,
}

/// Une seule lecture du véhicule effectivement conduit, de son mandat et de l'heure de sa pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DriverSample {
    pub vehicle: i64,
    pub position: [f32; 3],
    pub time_us: u64,
    pub epoch: u32,
    pub sequence: u32,
    pub instance: u32,
}

/// Le personnage du joueur, à l'heure de sa dernière pose acceptée dans l'instance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerSample {
    pub position: [f32; 3],
    pub time_us: u64,
    pub epoch: u32,
    pub sequence: u32,
    pub instance: u32,
    pub alive: bool,
}

/// Les événements qu'un script du serveur peut refuser (`CancelEvent`) avant que les autres joueurs en sachent rien.
pub const DAMAGE: &str = "weaponDamageEvent";
pub const EXPLOSION: &str = "explosionEvent";
pub(crate) const PROPOSALS: [&str; 2] = [DAMAGE, EXPLOSION];

pub trait EntitySync {
    /// Crée son personnage et rend l'accueil à n'envoyer qu'à lui ; `None` quand la synchronisation dort.
    fn arrival(&self, player: u32, instance: u32) -> Option<Arc<[u8]>>;
    /// Retire son personnage.
    fn departure(&self, player: u32);
    /// Retour d'une coupure : les entités de sa zone lui seront renvoyées.
    fn resume(&self, _player: u32) {}
    /// Changement demandé par les scripts du serveur pour le joueur et les entités qu'il simule.
    fn set_instance(&self, _player: u32, _instance: u32) {}
    fn driver_sample(&self, _player: u32) -> Option<DriverSample> {
        None
    }
    fn player_sample(&self, _player: u32) -> Option<PlayerSample> {
        None
    }
    /// Positions des personnages du dernier relevé publié. Une absence de pose ne vaut pas l'origine.
    /// Le numéro rendu permet de ne parcourir le même relevé qu'une fois pour tous les envois de proximité.
    fn positions(&self, _previous: Option<u64>, _visit: &mut dyn FnMut(u32, Option<crate::world::Position>)) -> Option<u64> {
        None
    }
    /// À envoyer maintenant : (joueur, charge), dans leur ordre.
    fn messages(&self) -> Vec<(u32, Arc<[u8]>)>;
    /// Le numéro du personnage de ce joueur.
    fn ped(&self, player: u32) -> Option<i64>;
    fn entity(&self, script_id: i64) -> Option<EntityState>;
    /// Ce message d'un joueur, s'il est de ceux qu'un script peut refuser : son événement ([`PROPOSALS`]) et ses données.
    fn proposal(&self, _payload: &[u8]) -> Option<(&'static str, crate::value::ScriptValue)> {
        None
    }
    /// Un message d'entité reçu de ce joueur (seul `PedModel` est permis).
    fn player_message(&self, _player: u32, _payload: &[u8]) {}
}
