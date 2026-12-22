//! L'entrée de la synchronisation : tout ce que le pont lui demande, et ce qu'il lui prête. Rien d'autre ne passe de l'un à l'autre. Une autre
//! synchronisation (celle du jeu, s'il apporte un jour son mode en ligne) se branche en remplissant [`Synchronization`] : le pont choisit laquelle
//! tourne (`MACCA_SYNC`), et les deux s'essaient l'une après l'autre sans le changer.

use std::sync::OnceLock;

use crate::game::Ref;
pub use crate::network::{Network, Post, SceneTime};
pub use crate::population::Sharing;

/// Sauf mention, tout s'appelle sur un fil de script du jeu.
pub trait Synchronization: Sync {
    /// Son nom, pour `MACCA_SYNC` et le journal.
    fn name(&self) -> &'static str;

    /// Avant que le jeu tourne : elle pose ses accroches.
    fn install(&self, around: Surroundings);

    /// Le joueur rejoint un serveur : elle fait sa part à chaque image, et parle par `network`.
    fn attach(&self, network: Box<dyn Network>);

    /// Un message d'entité du serveur, à sa place parmi les messages des scripts.
    fn message(&self, payload: &[u8]);

    /// Une pose de corps, dès son arrivée. Sur le fil de la liaison : ne doit pas attendre.
    fn body_arrived(&self, payload: &[u8]);

    /// Le numéro d'une entité du jeu pour tous les joueurs (`NetworkGetNetworkIdFromEntity`) ; `None` : elle n'est pas partagée.
    fn network_id(&self, entity: Ref) -> Option<i64>;

    /// L'entité de ce jeu qui porte ce numéro.
    fn entity(&self, network_id: i64) -> Option<Ref>;

    /// Ce joueur simule-t-il cette entité pour les autres ?
    fn simulates(&self, entity: Ref) -> bool;

    /// Un script veut montrer cette entité à tous (`resource` : l'empreinte du nom de sa ressource) ; la réponse vient par `sharing`.
    fn share(&self, _entity: Ref, _resource: u32) {}

    fn sharing(&self, _entity: Ref) -> Sharing {
        Sharing::Local
    }

    /// Un script demande à la simuler (`NetworkRequestControlOfEntity`) ; accordé, `simulates` le dit.
    fn request_control(&self, _entity: Ref) {}

    /// Le numéro au serveur du joueur qui simule cette copie (0 : personne) ; `None` : ce n'est pas l'entité d'un autre.
    fn owner(&self, _entity: Ref) -> Option<u32> {
        None
    }

    /// La ressource dont un script l'a créée pour tous (l'empreinte de son nom).
    fn script(&self, _entity: Ref) -> Option<u32> {
        None
    }

    /// Les autres joueurs montrés : leur numéro au serveur et leur personnage.
    fn players(&self) -> Vec<(u32, Ref)>;
}

/// Ce que le pont lui prête du moteur.
#[derive(Clone, Copy)]
pub struct Surroundings {
    /// Les densités de la population du jeu : passants, circulation, véhicules garés ; faux si le moteur ne sait pas les régler.
    pub population: fn(f32, f32, f32) -> bool,
}

static AROUND: OnceLock<Surroundings> = OnceLock::new();

pub(crate) fn population(peds: f32, traffic: f32, parked: f32) -> bool {
    AROUND.get().is_some_and(|a| (a.population)(peds, traffic, parked))
}

/// La nôtre.
pub struct Ours;

impl Synchronization for Ours {
    fn name(&self) -> &'static str {
        "macca"
    }

    fn install(&self, around: Surroundings) {
        let _ = AROUND.set(around);
        crate::install();
    }

    fn attach(&self, network: Box<dyn Network>) {
        crate::network::attach(network);
    }

    fn message(&self, payload: &[u8]) {
        crate::network::entity_message(payload);
    }

    fn body_arrived(&self, payload: &[u8]) {
        crate::skeleton::arrived(payload);
    }

    fn network_id(&self, entity: Ref) -> Option<i64> {
        crate::network::network_id(entity)
    }

    fn entity(&self, network_id: i64) -> Option<Ref> {
        crate::network::network_entity(network_id)
    }

    fn simulates(&self, entity: Ref) -> bool {
        crate::network::simulates(entity)
    }

    fn share(&self, entity: Ref, resource: u32) {
        crate::network::share(entity, resource);
    }

    fn sharing(&self, entity: Ref) -> Sharing {
        crate::network::sharing(entity)
    }

    fn request_control(&self, entity: Ref) {
        crate::network::request_control(entity);
    }

    fn owner(&self, entity: Ref) -> Option<u32> {
        crate::network::owner(entity)
    }

    fn script(&self, entity: Ref) -> Option<u32> {
        crate::network::script(entity)
    }

    fn players(&self) -> Vec<(u32, Ref)> {
        crate::shown_players()
    }
}
