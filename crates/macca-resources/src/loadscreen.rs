//! L'écran de chargement d'un serveur : la page `loadscreen` du manifeste d'une de ses ressources. Le pont la montre dès
//! l'arrivée des ressources, par-dessus tout, jusqu'à l'apparition du joueur (`playerSpawned`), ou jusqu'à ce que la
//! ressource la ferme (`loadscreen_manual_shutdown 'yes'`, puis `ShutdownLoadingScreenNui`). Macca n'en impose aucun :
//! sans ressource qui en déclare un, celui du jeu reste.

use crate::host::ResourcePage;
use crate::scriptings::Catalog;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loadscreen {
    pub page: ResourcePage,
    /// La ressource le ferme elle-même (`ShutdownLoadingScreenNui`) ; sinon, il se ferme à l'apparition.
    pub manual: bool,
}

impl Loadscreen {
    /// Celui des ressources reçues : la première par son nom. Les notes : ce qui est écarté, et pourquoi.
    pub fn of(catalog: &Catalog) -> (Option<Loadscreen>, Vec<String>) {
        let mut notes = Vec::new();
        let mut found: Vec<Loadscreen> = Vec::new();
        for manifest in catalog.manifests.values() {
            match ResourcePage::declared(manifest, "loadscreen", &catalog.source) {
                Ok(Some(page)) => {
                    let manual = manifest.metadata("loadscreen_manual_shutdown", 0).is_some_and(|v| v.trim().eq_ignore_ascii_case("yes"));
                    found.push(Loadscreen { page, manual });
                }
                Ok(None) => {}
                Err(e) => notes.push(e),
            }
        }
        let mut found = found.into_iter();
        let chosen = found.next();
        if let Some(c) = &chosen {
            for other in found {
                notes.push(format!("{}: loadscreen ignored, {} already shows one", other.page.resource, c.page.resource));
            }
        }
        (chosen, notes)
    }
}
