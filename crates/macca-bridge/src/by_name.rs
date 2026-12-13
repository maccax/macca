//! Une native appelée par son nom public (`natives/natives.tsv`), pour essayer depuis le pont sans attendre une fonction du
//! contrat : celles qui n'ont pas encore de nom s'appellent aussi, par leur `Unnamed_<numéro>`.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::script;

/// Les natives par leur nom : leur numéro.
fn ids() -> &'static HashMap<&'static str, u32> {
    static IDS: OnceLock<HashMap<&'static str, u32>> = OnceLock::new();
    IDS.get_or_init(|| macca_resources::natives::public_names().into_iter().map(|(id, name)| (name, id)).collect())
}

/// Appelle `name` avec ses arguments en cases de 64 bits (une entité en prend deux, un vecteur deux), et rend ses cases de
/// retour. `None` : un nom inconnu, ou une native absente de ce jeu. Sur un fil de script ; un mauvais compte d'arguments peut
/// fermer le jeu.
pub fn native(name: &str, arguments: &[u64], return_slots: u32) -> Option<[u64; 4]> {
    let Some(&id) = ids().get(name) else {
        tracing::warn!(target: "macca_bridge", "native inconnue : {name}");
        return None;
    };
    script::call(id, arguments, return_slots)
}

/// Un réel en case.
pub fn real(v: f32) -> u64 {
    u64::from(v.to_bits())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_lead_to_ids() {
        assert!(ids().len() >= 3368);
        assert!(ids().contains_key("GetEntityCoords"));
        assert_eq!(native("GetEntityCoords", &[1, 2], 3), None, "pas de jeu");
        assert_eq!(native("NotANative", &[], 0), None);
    }
}
