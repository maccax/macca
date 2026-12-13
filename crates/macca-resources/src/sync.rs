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

pub trait EntitySync {
    /// Crée son personnage et rend l'accueil à n'envoyer qu'à lui ; `None` quand la synchronisation dort.
    fn arrival(&self, player: u32, instance: u32) -> Option<Arc<[u8]>>;
    /// Retire son personnage.
    fn departure(&self, player: u32);
    /// Retour d'une coupure : les entités de sa zone lui seront renvoyées.
    fn resume(&self, _player: u32) {}
    /// À envoyer maintenant : (joueur, charge), dans leur ordre.
    fn messages(&self) -> Vec<(u32, Arc<[u8]>)>;
    /// Le numéro du personnage de ce joueur.
    fn ped(&self, player: u32) -> Option<i64>;
    fn entity(&self, script_id: i64) -> Option<EntityState>;
    /// Un message d'entité reçu de ce joueur (seul `PedModel` est permis).
    fn player_message(&self, _player: u32, _payload: &[u8]) {}
}
