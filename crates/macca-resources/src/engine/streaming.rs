//! Les modèles que les ressources demandent (`RequestModel`) : chacun reste chargé tant qu'une ressource le tient, et se rend avec elle.

use super::Engine;

impl Engine {
    pub(super) fn ask_model(&self, resource: u32, model: u32) {
        let mut asked = self.models_asked.borrow_mut();
        let holders = asked.entry(model).or_default();
        if !holders.contains(&resource) {
            holders.push(resource);
        }
        if let Some(host) = &self.host {
            host.model_request(model);
        }
    }

    /// Sans effet pour une ressource qui ne l'avait pas demandé : il est à une autre, ou à une création.
    pub(super) fn release_model(&self, resource: u32, model: u32) {
        let mut asked = self.models_asked.borrow_mut();
        let Some(holders) = asked.get_mut(&model).filter(|h| h.contains(&resource)) else { return };
        holders.retain(|&r| r != resource);
        if holders.is_empty() {
            asked.remove(&model);
            if let Some(host) = &self.host {
                host.model_release(model);
            }
        }
    }

    /// La ressource s'arrête.
    pub(super) fn release_models(&self, resource: u32) {
        let held: Vec<u32> = self.models_asked.borrow().iter().filter(|(_, h)| h.contains(&resource)).map(|(&m, _)| m).collect();
        held.into_iter().for_each(|m| self.release_model(resource, m));
    }
}
