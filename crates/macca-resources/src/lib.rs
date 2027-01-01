//! La couche Lua du jeu : des ressources rangées par dossiers et écrites en Lua, côté client dans
//! le jeu en Mode Multiplayer, côté serveur dans `macca-server`. Elle ne sait rien du jeu, qui passe par le trait
//! [`Host`]. Pour le jeu : [`start_multiplayer`], [`tick_client`] à chaque image, [`command`] et [`stop`].

pub mod client;
pub mod console;
pub mod layer;
pub mod rights;
pub mod banned;
pub mod bans;
mod blocks;
pub mod hash;
pub mod clock;
pub mod compat;
pub mod host;
pub mod database;
pub mod voice;
pub mod http;
pub mod json;
pub mod kvp;
pub mod manifest;
pub mod added_clothes;
pub mod added_places;
pub mod added_vehicles;
pub mod added_weapons;
pub mod interiors;
pub mod map_changes;
pub mod clothes;
pub mod models;
mod engine;
mod game_events;
pub mod game_version;
pub mod player_language;
pub mod latent;
pub mod msgpack;
pub mod natives;
pub mod settings;
pub mod resmon;
pub mod reserved;
pub mod scriptings;
pub mod server;
pub mod output;
pub mod pictures;
pub mod source;
pub mod stream;
pub mod sync;
pub mod frame;
pub mod traffic;
pub mod transport;
pub mod time;
pub mod keyboard;
pub mod keys;
pub mod loadscreen;
mod notice;
pub mod visits;
pub mod world;
pub mod value;
pub mod whole;

use std::sync::{Arc, OnceLock};

pub use layer::Layer;
pub use host::{GameEvent, GameField, NativeBlock, ModelState, Host, LocalPlayer, PAUSE_MENU_SLOT, ResourcePage, Sharing, TextAsked};
pub use engine::{Afar, Decision, Side, Visitor, Wish};

/// Les natives que la couche appelle elle-même par leur numéro, et leur nom.
pub fn natives_called_by_the_layer() -> impl Iterator<Item = (u32, &'static str)> {
    engine::FIXED_NATIVES.iter().chain(&engine::TEXT_NATIVES).chain(&engine::LENT_NATIVES).chain(&engine::MARKER_NATIVES).chain(&engine::VIEW_NATIVES).copied()
}

pub use settings::Settings;
pub use resmon::ResmonLine;
pub use value::ScriptValue;

/// La couche de la partie.
static LAYER: OnceLock<Layer> = OnceLock::new();

/// Lance la couche du Mode Multiplayer, avec les ressources reçues du serveur (`catalog`) et le transport qui y mène ;
/// le client naîtra au premier [`tick_client`]. Une seule fois : faux si la couche l'était déjà.
pub fn start_multiplayer(
    settings: Settings,
    host: Arc<dyn Host>,
    catalog: Arc<scriptings::Catalog>,
    transport: Box<dyn transport::Transport>,
) -> bool {
    let mut done = false;
    LAYER.get_or_init(|| {
        done = true;
        console::at_input(command);
        Layer::multiplayer(settings, host, catalog, transport)
    });
    done
}

/// Le tick du client : une fois par image, sur le fil du jeu. Sans couche lancée : rien.
pub fn tick_client() {
    if let Some(c) = LAYER.get() {
        c.tick_client();
    }
}

/// L'horloge commune du client (le jeu en date ses poses). Sans client né : `None`.
pub fn server_clock() -> Option<time::ServerClock> {
    LAYER.get().and_then(Layer::server_clock)
}

/// La valeur d'une convar vue par le client (les `setr` du serveur), sur le fil du client. Sans couche : `None`.
pub fn convar_client(name: &str) -> Option<String> {
    LAYER.get().and_then(|c| c.convar_client(name))
}

/// Une ligne de commande, comme tapée dans la console F8. De n'importe quel fil.
pub fn command(text: &str) {
    if let Some(c) = LAYER.get() {
        c.command(text);
    }
}

/// Déclenche un événement local côté client au prochain tick. De n'importe quel fil.
pub fn client_event(name: &str, arguments: Vec<ScriptValue>) {
    if let Some(c) = LAYER.get() {
        c.client_event(name, arguments);
    }
}

/// Une touche du clavier (code Windows, avec son côté pour Maj, Ctrl et Alt) enfoncée ou relâchée dans la fenêtre du
/// jeu, quand ni nos menus ni une page web ne la prennent. De n'importe quel fil.
pub fn key(vk: u16, pressed: bool) {
    if let Some(c) = LAYER.get() {
        c.key(vk, pressed);
    }
}

/// Le joueur choisit la touche d'une commande, sur cet appareil ; `None` : celle du créateur. Pris au prochain tick. De n'importe quel fil.
pub fn rebind(command: &str, device: u8, code: Option<u16>) {
    if let Some(c) = LAYER.get() {
        c.rebind(command, device, code);
    }
}

/// Un rappel de la page web d'une ressource (`fetch("https://<resource>/<name>", { method: "POST", body })`), remis à
/// ses gestionnaires au prochain tick ; la réponse repart par [`Host::page_response`]. De n'importe quel fil.
pub fn page_callback(id: u64, resource: &str, name: &str, body: &[u8]) {
    if let Some(c) = LAYER.get() {
        c.page_callback(id, resource, name, body);
    }
}

/// Ce que le joueur a écrit dans la saisie `id` ([`Host::ask_text`]), ou `None` s'il abandonne ; 0 : celle qui est ouverte. De n'importe quel fil.
pub fn typed(id: u32, text: Option<String>) {
    if let Some(c) = LAYER.get() {
        c.typed(id, text);
    }
}

/// Le temps et l'état de chaque ressource, des deux côtés (pour le menu admin). De n'importe quel fil.
pub fn resmon() -> Vec<ResmonLine> {
    LAYER.get().map(Layer::resmon).unwrap_or_default()
}

/// Le tableau de `resmon`, pour le panneau en direct de la console F8 (`resmon 1`), en `room` rangées au plus : chaque ligne, et si elle vaut un coup d'œil ; puis combien n'y sont pas. De n'importe quel fil.
pub fn marked_resmon(choice: &mut resmon::Choice, room: usize) -> (Vec<(String, bool)>, usize) {
    choice.table(&resmon(), room, std::time::Instant::now())
}

/// L'enregistreur tourne-t-il du côté du joueur ? De n'importe quel fil.
pub fn profiling() -> bool {
    engine::profiling()
}

/// Les mots que la console F8 complète par Tab : les commandes, puis les ressources du dossier. De n'importe quel fil.
pub fn completions() -> (Vec<String>, Vec<String>) {
    LAYER.get().map(Layer::completions).unwrap_or_default()
}

pub fn stop_client() -> bool {
    LAYER.get().is_some_and(Layer::stop_client)
}

/// La fin de la partie : à appeler depuis le fil du jeu pour que les ressources du client s'arrêtent aussi.
pub fn stop() {
    if let Some(c) = LAYER.get() {
        c.stop();
    }
}

#[cfg(test)]
mod tests;
