//! La synchronisation des entités vue du fil des scripts du serveur. Elle vit sur son propre fil (`macca-world`),
//! branchée par le programme serveur ([`crate::server::Server::attach_sync`]) ; la couche ne l'attend jamais.
//! Le numéro d'une entité vu des scripts est un entier positif, 0 pour « aucune entité ».

use std::sync::Arc;

/// Ce que les scripts lisent d'une entité.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EntityState {
    /// Sa dernière position acceptée, en mètres ; l'origine avant sa première pose.
    pub position: [f32; 3],
    /// En degrés, de 0 à 360.
    pub heading_degrees: f32,
    /// Le joueur qui la simule ; 0 : le serveur.
    pub owner: u32,
    pub kind: EntityKind,
    /// Son modèle, par le code de 64 bits de son nom ([`crate::hash::code64`]) ; 0 : pas encore connu.
    pub model: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EntityKind {
    #[default]
    Ped,
    Vehicle,
    /// Posé par un script du serveur : immobile, à personne.
    Object,
}

/// La place d'un objet du serveur, sa rotation (radians), son opacité (0 : caché ; 255 : opaque).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectState {
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub alpha: u8,
}

/// Une entité qu'un script d'un joueur a créée pour tous.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScriptedEntity {
    /// Le joueur dont le script l'a créée, même s'il ne la simule plus.
    pub creator: u32,
    /// L'empreinte (joaat) du nom de sa ressource.
    pub resource: u32,
    /// Ce qu'elle devient sans lui (`SetEntityOrphanMode` : 0, 1 ou 2).
    pub orphan: i64,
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
/// Une entité d'un script : d'un joueur, elle va naître (`CancelEvent` la refuse) puis est née ; du serveur, elle est née ; de l'un ou de l'autre, elle est partie.
pub const CREATING: &str = "entityCreating";
pub const CREATED: &str = "entityCreated";
pub const SERVER_CREATED: &str = "serverEntityCreated";
pub const REMOVED: &str = "entityRemoved";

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
    /// Toutes celles que le serveur connaît : les joueurs, leurs véhicules, la population partagée.
    fn entities(&self) -> Vec<(i64, EntityKind)> {
        Vec::new()
    }
    /// Un véhicule à personne, que le serveur garde jusqu'à [`EntitySync::delete`] ; `None` : la synchronisation dort.
    fn create_vehicle(&self, _model: u64, _position: [f32; 3], _heading_degrees: f32) -> Option<i64> {
        None
    }
    /// Un personnage que le joueur le plus proche simule, gardé jusqu'à [`EntitySync::delete`] (`resource` : l'empreinte du nom de sa ressource) ; `None` : la
    /// synchronisation dort.
    fn create_ped(&self, _model: u64, _position: [f32; 3], _heading_degrees: f32, _resource: u32) -> Option<i64> {
        None
    }
    /// Un objet immobile, que le serveur garde jusqu'à [`EntitySync::delete`] ; `None` : la synchronisation dort, ou il y en a trop.
    fn create_object(&self, _model: u64, _position: [f32; 3]) -> Option<i64> {
        None
    }
    fn object(&self, _script_id: i64) -> Option<ObjectState> {
        None
    }
    /// Faux : pas un objet du serveur.
    fn change_object(&self, _script_id: i64, _to: ObjectState) -> bool {
        false
    }
    /// Retire un véhicule pour tous (occupé : à la dernière sortie), ou un objet du serveur ; faux : ni l'un ni l'autre.
    fn delete(&self, _script_id: i64) -> bool {
        false
    }
    /// Elle sait dire qui connaît une entité : l'état d'une entité ne part alors qu'à ses témoins.
    fn tells_witnesses(&self) -> bool {
        false
    }
    fn watch(&self, _script_id: i64, _on: bool) {}
    /// Depuis la dernière lecture : ce joueur connaît cette entité surveillée (il la voit ou la simule), ou plus. Des répétitions possibles.
    fn witnesses(&self) -> Vec<(u32, i64, bool)> {
        Vec::new()
    }
    /// Qui est assis où : le personnage, le véhicule, la place (−1 : le conducteur).
    fn seats(&self) -> Vec<(i64, i64, i8)> {
        Vec::new()
    }
    /// Ce message d'un joueur, s'il est de ceux qu'un script peut refuser : son événement ([`PROPOSALS`]) et ses données.
    fn proposal(&self, _payload: &[u8]) -> Option<(&'static str, crate::value::ScriptValue)> {
        None
    }
    /// Ce message d'un joueur demande une entité pour tous, de la part d'un de ses scripts : son numéro, réservé jusqu'à [`EntitySync::settle`] ; 0 : refusée
    /// d'emblée, il le saura. `None` : un autre message.
    fn creating(&self, _player: u32, _payload: &[u8]) -> Option<i64> {
        None
    }
    /// Les ressources ont répondu. Vrai : elle existe ; faux : refusée, ou déjà supprimée.
    fn settle(&self, _script_id: i64, _accepted: bool) -> bool {
        false
    }
    /// Les entités des scripts (des joueurs et du serveur) parties depuis la dernière lecture.
    fn removed(&self) -> Vec<i64> {
        Vec::new()
    }
    fn scripted(&self, _script_id: i64) -> Option<ScriptedEntity> {
        None
    }
    /// L'entité qui porte celle-ci.
    fn attached_to(&self, _script_id: i64) -> Option<i64> {
        None
    }
    /// Faux : pas une entité d'un script d'un joueur, ou un mode inconnu.
    fn set_orphan(&self, _script_id: i64, _mode: i64) -> bool {
        false
    }
    /// Ce que les scripts des joueurs peuvent créer dans cette instance (`sv_entityLockdown`). Faux : un mode inconnu.
    fn set_lockdown(&self, _instance: u32, _mode: &str) -> bool {
        false
    }
    /// Un message d'entité reçu de ce joueur (seul `PedModel` est permis).
    fn player_message(&self, _player: u32, _payload: &[u8]) {}
}
