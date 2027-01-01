//! L'hôte de la couche Lua dans le jeu : les natives vérifiées sur la voie script, les modèles et les tâches du jeu ;
//! et le tick du client, une fois par image sur le passage du script élu, après l'arrivée dans le monde. Ni pages web
//! ni console F8 pour l'instant.
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::{AcqRel, Acquire, Release}};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use macca_resources::{self as resources, Host, LocalPlayer, ModelState, NativeBlock};

use crate::{memory, models, natives, player, script, tasks};

thread_local! {
    /// Vrai pendant le tick du client : ses natives ne partent au jeu que de là.
    static IN_SCRIPT: Cell<bool> = const { Cell::new(false) };
}

/// Les images vues sur la voie moteur, et la dernière dont le client a eu son tick.
static FRAMES: AtomicU64 = AtomicU64::new(0);
static CONSUMED: AtomicU64 = AtomicU64::new(0);
static BORN: AtomicBool = AtomicBool::new(false);
/// Les essais de développement, dits par l'hôte (`host`).
static EXPLORATION: AtomicBool = AtomicBool::new(false);
static END: AtomicBool = AtomicBool::new(false);
static END_TRIED: AtomicBool = AtomicBool::new(false);
static CLIENT_STOPPED: AtomicBool = AtomicBool::new(false);
static WORLD_READY: OnceLock<fn() -> bool> = OnceLock::new();
/// Les véhicules demandés par des scripts, pas encore nés.
static VEHICLES_ASKED: std::sync::Mutex<std::collections::BTreeSet<u64>> = std::sync::Mutex::new(std::collections::BTreeSet::new());

struct InScript;

impl Drop for InScript {
    fn drop(&mut self) {
        IN_SCRIPT.set(false);
    }
}

struct GameHost {
    start: Instant,
    /// Les natives en exploration : seulement en développement, avec un serveur sur ce PC.
    exploration: bool,
}

/// `GetSeatPedIsTryingToEnter` : qui ne monte nulle part n'a aucun siège, et la couche le rend elle-même.
const SEAT_PED_IS_TRYING_TO_ENTER: u32 = 10540;
const NO_SEAT: i32 = -3;
/// Une native qui a échoué dans le jeu : sans le filet de `macca-game`, il se fermait.
const FAILED_IN_GAME: &str = "it failed inside the game, which would have closed: its answer means nothing and is not given. Look at what you give it: an entity far from the player, of another kind, or already gone";

impl Host for GameHost {
    fn stream(&self, resource: &str, files: &[macca_resources::stream::StreamFile]) -> Vec<String> {
        crate::stream::enter(resource, files)
    }

    fn stream_close(&self, resource: &str) {
        crate::stream::leave(resource);
    }

    fn page_open(&self, page: &macca_resources::ResourcePage) {
        crate::overlay::pages::open(page);
    }

    fn page_lend(&self, files: &macca_resources::ResourcePage) {
        crate::overlay::pages::lend(files);
    }

    fn page_close(&self, resource: &str) {
        crate::overlay::pages::close(resource);
    }

    fn page_message(&self, resource: &str, json: &str) {
        crate::overlay::pages::message(resource, json);
    }

    fn screen_texts(&self, list: &str) {
        crate::overlay::pages::texts(list);
    }

    fn ask_text(&self, asked: Option<&macca_resources::TextAsked>) -> bool {
        crate::overlay::pages::ask_text(asked)
    }

    fn page_response(&self, id: u64, status: u16, body: &str) {
        crate::overlay::pages::reply(id, status, body);
    }

    fn page_heard(&self, id: u64) {
        crate::overlay::pages::heard(id);
    }

    fn page_focus(&self, resource: &str, keyboard: bool, mouse: bool) {
        crate::overlay::pages::focus(resource, keyboard, mouse);
    }

    fn page_keep_inputs(&self, resource: &str, keep: bool) {
        crate::overlay::pages::keep_inputs(resource, keep);
    }

    fn loadscreen_close(&self, forced: bool) {
        crate::overlay::loadscreen::close(forced);
    }

    fn loadscreen_message(&self, json: &str) -> bool {
        crate::overlay::loadscreen::message(json)
    }

    fn call_native(&self, id: u32, block: &mut NativeBlock) -> Result<(), String> {
        if !IN_SCRIPT.get() {
            return Err("call outside the owning script context".into());
        }
        let n = natives::rights(id).ok_or("this native is not in the running version of the game")?;
        if !n.typed && !(n.exploration && self.exploration) {
            return Err("experimental: allowed only in development, with a server on this PC".into());
        }
        if n.vm {
            return Err("natives marked 'vm' are disabled".into());
        }
        let args = block.arguments.get(..block.argument_slots as usize).ok_or("more than 32 argument slots")?;
        if block.return_slots > 2 {
            return Err("return slot count does not match the typed native table".into());
        }
        if id == SEAT_PED_IS_TRYING_TO_ENTER {
            let seat = args.first_chunk().and_then(|e| crate::game::entering(*e)).map_or(NO_SEAT, |v| i32::from(v.1));
            block.returns = [seat as u32 as u64, 0, 0, 0];
            return Ok(());
        }
        if crate::game::before_native(id, args) {
            block.returns = [0; 4];
            return Ok(());
        }
        block.returns = script::call(id, args, block.return_slots).ok_or_else(|| if script::faulted() { FAILED_IN_GAME } else { "the bridge refused the call" })?;
        Ok(())
    }

    fn requires_signature(&self) -> bool {
        true
    }

    fn game_time_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }

    fn local_player(&self) -> LocalPlayer {
        LocalPlayer { name: "Player".into(), index: 0 }
    }

    fn read_text(&self, address: u64) -> Option<Vec<u8>> {
        if address == 0 || !IN_SCRIPT.get() {
            return None;
        }
        let mut text = Vec::new();
        while text.len() < 4096 {
            let here = address.checked_add(text.len() as u64)?;
            // Jamais au-delà de la page : sa suivante peut ne pas être lisible.
            let n = (4096 - text.len()).min(128).min(4096 - (here as usize & 4095));
            let bytes = memory::read_memory(here, n)?;
            if let Some(end) = bytes.iter().position(|&b| b == 0) {
                text.extend_from_slice(&bytes[..end]);
                return Some(text);
            }
            text.extend_from_slice(&bytes);
        }
        None
    }

    fn listen_game_events(&self, names: &[String], every: bool) {
        crate::game_events::listen(names, every);
    }

    fn game_events(&self) -> Vec<macca_resources::GameEvent> {
        crate::game_events::take()
    }

    fn entity(&self, payload: &[u8]) {
        crate::sync::chosen().message(payload);
    }

    fn hud_hide(&self, resource: &str, slot: u32, hidden: bool, frame: bool) {
        crate::hud::request(resource, slot, hidden, frame);
    }

    fn game_script(&self, resource: &str, program: u32, enabled: bool) -> Result<(), String> {
        crate::programs::set(resource, program, enabled, self.exploration)
    }

    fn game_script_release(&self, resource: &str) {
        crate::programs::release(resource);
    }

    fn game_text(&self, resource: &str, label: u32, text: Option<&str>) -> Result<bool, String> {
        crate::texts::set(resource, label, text)
    }

    fn game_text_release(&self, resource: &str) {
        crate::texts::release(resource);
    }

    fn world_shapes(&self, vertices: &[macca_resources::host::ShapeVertex]) {
        crate::host_api::world_shapes(vertices);
    }

    fn name_blip(&self, blip: i32, text: &str) -> bool {
        crate::game::labels::name_blip(blip, text)
    }

    fn label(&self, key: u32) -> Option<String> {
        crate::game::labels::read(key)
    }

    fn region(&self, at: [f32; 3], level: i32) -> Option<u32> {
        crate::game::labels::region(at, level)
    }

    fn game_list(&self, address: u64) -> Option<(u32, Vec<u8>)> {
        crate::natives::list(address)
    }

    fn anim_duration(&self, dict: u32, clip: u32) -> Option<f32> {
        crate::game::clips::duration(dict, clip)
    }

    fn rendering_cam(&self) -> Option<i32> {
        crate::game::cameras::rendering()
    }

    fn vehicle_dirt(&self, vehicle: [u64; 2]) -> Option<f32> {
        crate::game::vehicle_look::dirt_level(vehicle)
    }

    fn plate(&self, vehicle: [u64; 2]) -> Option<String> {
        crate::game::plates::read(vehicle)
    }

    fn set_plate(&self, vehicle: [u64; 2], text: &str) -> bool {
        crate::game::plates::write(vehicle, text)
    }

    fn player_coords(&self) -> Option<[f32; 3]> {
        crate::game::coords(crate::game::player_ped()?)
    }

    fn door_room(&self) -> Option<u32> {
        crate::game::doors::room()
    }

    fn ask_door(&self, door: u32) -> Option<u64> {
        crate::game::doors::ask(door)
    }

    fn door_state(&self, id: u64) -> Option<(bool, bool)> {
        crate::game::doors::state(id).map(|s| (s & 1 != 0, s & 2 != 0))
    }

    fn lock_door(&self, id: u64, locked: bool) {
        if locked { crate::game::doors::lock(id) } else { crate::game::doors::unlock(id) }
    }

    fn open_door(&self, id: u64, ratio: f32, at_once: bool) {
        crate::game::doors::open(id, ratio, at_once);
    }

    fn leave_door(&self, id: u64) {
        crate::game::doors::leave(id);
    }

    fn compat(&self) -> Option<&'static macca_resources::compat::Compat> {
        crate::game_dll::compat()
    }

    fn ask_portrait(&self, key: u32, ped: [u64; 2], mood: u8) -> bool {
        crate::game::portraits::ask(key, ped, mood)
    }

    fn portrait(&self, key: u32) -> u64 {
        crate::game::portraits::image(key)
    }

    fn draw_marker(&self, m: &macca_resources::host::Marker) -> bool {
        crate::game::markers::draw(m.shape, m.at, m.direction, m.rotation, m.scale, m.color)
    }

    fn objective_text(&self, text: &str) -> bool {
        crate::game::feed::objective(text)
    }

    fn busy_text(&self, text: &str) -> bool {
        crate::game::feed::busy(text)
    }

    fn feed_post(&self, channel: u32, seconds: f32, style: u32, texts: [&str; 3]) -> Option<u32> {
        crate::game::feed::post(channel, seconds, style, texts[0], texts[1], texts[2])
    }

    fn feed_remove(&self, channel: u32, id: u32) {
        crate::game::feed::remove(channel, id);
    }

    fn prompt_text(&self, prompt: i32, text: &str) -> bool {
        crate::game::labels::prompt_text(prompt, text)
    }

    fn pause_menu(&self) -> bool {
        crate::game::hud::pause_menu()
    }

    fn keys(&self, lines: Vec<macca_resources::keys::KeyLine>) {
        crate::overlay::key_page::update(lines);
    }

    fn key_label(&self, code: u16) -> String {
        crate::overlay::key_page::name(code)
    }

    fn voice_key(&self, key: macca_resources::host::VoiceKey, pressed: bool) {
        crate::voice::key(key, pressed);
    }

    fn voice_state(&self) -> Option<macca_resources::voice::VoiceState> {
        crate::voice::state()
    }

    fn voice_talking(&self) -> Vec<macca_resources::voice::Talking> {
        crate::voice::talking()
    }

    fn voice_volume(&self, player: u32, volume: f32) -> bool {
        crate::voice::volume(player, volume)
    }

    fn voice_reach(&self, reach: &str) -> bool {
        crate::voice::reach(reach)
    }

    fn hud_release(&self, resource: &str) {
        crate::hud::release(resource);
    }

    fn gps_route(&self, resource: &str, points: &[[f32; 3]], color: u32, by_roads: bool) -> Result<(), String> {
        let mut owner = GPS_OWNER.lock().unwrap_or_else(|e| e.into_inner());
        if points.is_empty() {
            // Le trajet d'une autre ressource reste.
            if owner.as_deref() == Some(resource) {
                crate::game::gps::clear();
                *owner = None;
            }
            return Ok(());
        }
        if !crate::game::gps::show(points, color, by_roads) {
            return Err(format!("the route was refused ({} points)", points.len()));
        }
        *owner = Some(resource.to_owned());
        Ok(())
    }

    fn gps_blip(&self, resource: &str, blip: i32, color: u32) -> Result<(), String> {
        if !crate::game::gps::show_blip(blip, color) {
            return Err(format!("no route to the blip {blip}"));
        }
        *GPS_OWNER.lock().unwrap_or_else(|e| e.into_inner()) = Some(resource.to_owned());
        Ok(())
    }

    fn gps_release(&self, resource: &str) {
        let _ = self.gps_route(resource, &[], 0, true);
    }

    fn music_volume(&self, resource: &str, db: f32, fade: f32) -> Result<(), String> {
        let mut owner = MUSIC_OWNER.lock().unwrap_or_else(|e| e.into_inner());
        if !crate::game::music::set_volume(db, fade) {
            return Err("the music volume cannot be set in this game version".to_owned());
        }
        *owner = Some(resource.to_owned());
        Ok(())
    }

    fn music_release(&self, resource: &str) {
        let mut owner = MUSIC_OWNER.lock().unwrap_or_else(|e| e.into_inner());
        if owner.as_deref() == Some(resource) {
            crate::game::music::reset();
            *owner = None;
        }
    }

    fn native_guards(&self) -> String {
        crate::natives::guards()
    }

    fn entity_exists(&self, entity: [u64; 2]) -> bool {
        crate::game::exists(entity)
    }

    fn has_parts(&self, entity: [u64; 2], vehicle: bool, needed: u128) -> bool {
        if vehicle {
            return crate::game::controls::has_components(entity, needed as u64);
        }
        crate::game::body::has_parts(entity, [needed as u64, (needed >> 64) as u64])
    }

    // Les modèles : la demande se note tout de suite et avance à chaque image.
    fn model_id(&self, joaat: u32) -> Option<u64> {
        models::resolve(joaat).ok().map(|m| m.id)
    }

    fn model_hash(&self, id: u64) -> Option<u32> {
        models::joaat_of(id)
    }

    fn entity_model_hash(&self, entity: [u64; 2], id: u64) -> Option<u32> {
        models::joaat_on(entity, id)
    }

    fn valid_model(&self, joaat: u32) -> bool {
        models::exists(joaat)
    }

    fn model_coming(&self, joaat: u32) -> bool {
        crate::game::added_vehicles::is_coming(joaat.into())
    }

    fn piece_coming(&self, kit: u32) -> bool {
        crate::game::added_clothes::is_coming(kit)
    }

    fn weapon_coming(&self, weapon: u32) -> bool {
        crate::game::added_weapons::is_coming(weapon)
    }

    fn model_request(&self, joaat: u32) {
        models::keep(joaat);
    }

    fn model_lend(&self, joaat: u32) {
        models::ask(joaat);
    }

    fn model_release(&self, joaat: u32) {
        models::abandon(joaat);
    }

    fn model_state(&self, joaat: u32) -> ModelState {
        match models::status(joaat) {
            models::Status::Nothing => ModelState::Nothing,
            models::Status::Pending => ModelState::InProgress,
            models::Status::Loaded => ModelState::Loaded,
            // Pas chargé à temps (jeu occupé) : un script demande une fois puis attend sans fin, la demande repart donc.
            models::Status::Failure(models::ModelError::Delay) => {
                tracing::info!(target: "macca_bridge", "couche : modèle {joaat:#x} toujours pas chargé, redemandé");
                models::keep(joaat);
                ModelState::InProgress
            }
            models::Status::Failure(e) => ModelState::Failure(e.to_string()),
        }
    }

    // Les créations par une tâche du jeu : le cap en radians pour le jeu ; la demande avance à chaque passage.
    fn vehicle_task(&self, joaat: u32, position: [f32; 3], heading_degrees: f32, preparation: Option<u32>) -> Result<u64, String> {
        let m = models::resolve(joaat).map_err(|e| format!("this model {e}"))?;
        let id = match preparation {
            Some(p) => tasks::vehicle_prepared(p, position, heading_degrees.to_radians()),
            None => tasks::vehicle(m.id, position, heading_degrees.to_radians()),
        };
        VEHICLES_ASKED.lock().unwrap_or_else(|e| e.into_inner()).insert(id);
        Ok(id)
    }

    fn ped_task(&self, joaat: u32, position: [f32; 3], heading_degrees: f32) -> Result<u64, String> {
        let m = models::resolve(joaat).map_err(|e| format!("this model {e}"))?;
        Ok(tasks::create_ped(m.id, position, heading_degrees.to_radians()))
    }

    fn object_task(&self, joaat: u32, position: [f32; 3]) -> Result<u64, String> {
        let m = models::resolve(joaat).map_err(|e| format!("this model {e}"))?;
        Ok(tasks::object(m.id, position))
    }

    fn change_ped(&self, target: [u64; 2]) -> Result<(), String> {
        if !IN_SCRIPT.get() {
            return Err("call outside the owning script context".into());
        }
        player::change(target).map_err(str::to_owned)
    }

    fn weapon_task(&self, ped: [u64; 2], weapon: u32, components: &[u32]) -> Result<u64, String> {
        Ok(if components.is_empty() { tasks::weapon(ped, weapon) } else { tasks::weapon_like(ped, macca_sync::WeaponBuild::new(weapon, components)) })
    }

    fn weapon_object_task(&self, weapon: u32, position: [f32; 3], components: &[u32]) -> Result<u64, String> {
        Ok(tasks::weapon_object(macca_sync::WeaponBuild::new(weapon, components), position))
    }

    fn weapon_pieces(&self, request: u64) -> Option<[u32; 2]> {
        tasks::pieces(request)
    }

    fn piece_task(&self, ped: [u64; 2], kit: u32, variant: u32) -> Result<u64, String> {
        if crate::game::body::ped_of(ped).is_some_and(|e| !crate::game::clothes::takes(e, kit)) {
            return Err(format!("{kit:#x} left out: the game keeps {} added pieces on a ped; take one off with RemoveOutfitKitFromPed", crate::game::clothes::LAYERS - 1));
        }
        Ok(tasks::outfit_piece(ped, kit, variant))
    }

    fn pieces_to_put(&self, ped: [u64; 2], pieces: Vec<(u32, u32)>) -> Vec<(u32, u32)> {
        use crate::game::clothes;
        let Some(e) = crate::game::body::ped_of(ped) else { return pieces };
        let worn = [false, true].into_iter().filter_map(|body| clothes::pieces(e, body)).flatten().map(|(kit, state, _)| (kit, state)).collect::<Vec<_>>();
        clothes::changes(&worn, &pieces, clothes::place)
    }

    fn ped_clothes(&self, ped: [u64; 2], body: bool) -> Option<Vec<(u32, u32, u32)>> {
        use crate::game::clothes::pieces;
        let e = crate::game::body::ped_of(ped)?;
        // Une pièce sans objet d'inventaire (des bottes, un collier) passe pour une partie du corps : sa place dit ce qu'elle est.
        let (worn, parts): (Vec<_>, Vec<_>) = pieces(e, true)?.into_iter().partition(|p| macca_resources::clothes::is_worn(p.2));
        if body { Some(parts) } else { Some([pieces(e, false)?, worn].concat()) }
    }

    fn entity_pool(&self, vehicles: bool) -> Vec<[u64; 2]> {
        use crate::game::pools;
        let pool = if vehicles { pools::VEHICLE_POOL } else { pools::PED_POOL };
        pools::alive(pool).into_iter().map(crate::script::reference).filter(|r| r[0] != 0).collect()
    }

    fn object_id(&self, entity: [u64; 2]) -> Option<u32> {
        crate::game::pools::object_id(entity)
    }

    fn object_reference(&self, id: u32) -> Option<[u64; 2]> {
        crate::game::pools::object_reference(id)
    }

    fn object_alive(&self, id: u32) -> bool {
        crate::game::pools::object_alive(id)
    }

    fn entity_room(&self) -> u32 {
        crate::game::pools::room()
    }

    fn free_places(&self, reserve: &str) -> Option<u32> {
        crate::game::pools::free(reserve)
    }

    fn read_disabled_controls(&self, on: bool) {
        crate::game::pad::read_disabled(on);
    }

    fn server_waits(&self, text: Option<&str>) {
        crate::overlay::loadscreen::server_waits(text);
    }

    fn network_id(&self, entity: [u64; 2]) -> Option<i64> {
        crate::sync::chosen().network_id(entity)
    }

    fn simulates(&self, entity: [u64; 2]) -> bool {
        crate::sync::chosen().simulates(entity)
    }

    fn network_entity(&self, id: i64) -> Option<[u64; 2]> {
        crate::sync::chosen().entity(id)
    }

    fn share(&self, entity: [u64; 2], resource: u32) {
        crate::sync::chosen().share(entity, resource);
    }

    fn sharing(&self, entity: [u64; 2]) -> macca_resources::Sharing {
        use macca_resources::Sharing;
        match crate::sync::chosen().sharing(entity) {
            crate::sync::Sharing::Pending => Sharing::Pending,
            crate::sync::Sharing::Shared => Sharing::Shared,
            crate::sync::Sharing::Local => Sharing::Local,
            crate::sync::Sharing::Refused(reason) => Sharing::Refused(crate::sync::refusal(reason).to_owned()),
        }
    }

    fn request_control(&self, entity: [u64; 2]) {
        crate::sync::chosen().request_control(entity);
    }

    fn entity_owner(&self, entity: [u64; 2]) -> Option<u32> {
        crate::sync::chosen().owner(entity)
    }

    fn entity_script(&self, entity: [u64; 2]) -> Option<u32> {
        crate::sync::chosen().script(entity)
    }

    fn delete_entity(&self, id: i64) {
        if let Some(e) = self.network_entity(id) {
            crate::game::delete_for_server(e);
        }
    }

    fn other_players(&self) -> Vec<(u32, [u64; 2])> {
        crate::sync::chosen().players()
    }

    fn outfit_task(&self, ped: [u64; 2], outfit: u32) -> Result<u64, String> {
        let outfit = if outfit != 0 { outfit } else { crate::game::equipped_outfit(ped).ok_or("this ped has no outfit to put on")? };
        Ok(tasks::outfit(ped, outfit))
    }

    fn task_state(&self, request: u64) -> Option<Result<[u64; 2], String>> {
        let state = match tasks::status(request) {
            None => Some(Err("unknown request".to_owned())),
            Some(tasks::Status::Pending) => None,
            Some(tasks::Status::Done(reference)) => Some(Ok(reference)),
            Some(tasks::Status::Failure(reason)) => Some(Err(reason.to_owned())),
        };
        // Un véhicule qui vient de naître pour un script.
        if let Some(done) = &state
            && VEHICLES_ASKED.lock().unwrap_or_else(|e| e.into_inner()).remove(&request)
            && let Ok(v) = done
        {
            crate::game::let_fall(*v);
        }
        state
    }
}

/// L'hôte du jeu pour la couche (`macca_resources::start_multiplayer`).
pub fn host(exploration: bool) -> Arc<dyn Host> {
    EXPLORATION.store(exploration, Release);
    Arc::new(GameHost { start: Instant::now(), exploration })
}

fn frame() {
    FRAMES.fetch_add(1, Release);
    crate::overlay::tools::frame();
    crate::overlay::frame();
    let before = crate::overlay::key_page::waiting();
    crate::overlay::key_page::frame();
    if crate::overlay::key_page::waiting() != before {
        crate::overlay::refresh_input();
    }
}

/// Le passage du script élu : le tick du client, une fois par image (tous fils confondus), dans le monde.
fn turn() {
    crate::guarded("tick de la couche", || {
        let frame = FRAMES.load(Acquire);
        if frame == 0 {
            return;
        }
        if END.load(Acquire) {
            // La fin : le client s'arrête sur son fil, une fois.
            if BORN.load(Acquire) && !IN_SCRIPT.get() && !END_TRIED.swap(true, AcqRel) {
                IN_SCRIPT.set(true);
                let _script = InScript;
                if resources::stop_client() {
                    CLIENT_STOPPED.store(true, Release);
                    tracing::info!(target: "macca_bridge", "couche : client arrêté sur son fil");
                } else {
                    tracing::warn!(target: "macca_bridge", "couche : arrêt du client incomplet");
                }
            }
            return;
        }
        if !WORLD_READY.get().is_some_and(|ready| ready()) {
            return;
        }
        let done = CONSUMED.load(Acquire);
        if done >= frame || IN_SCRIPT.replace(true) {
            return;
        }
        let _script = InScript;
        // Avant le Lua, dont PlayerPedId peut repasser par le pont.
        if CONSUMED.compare_exchange(done, frame, AcqRel, Acquire).is_err() {
            return;
        }
        if !BORN.swap(true, AcqRel) {
            tracing::info!(target: "macca_bridge", frame, thread = ?std::thread::current().id(), "couche : premier tick");
        }
        resources::tick_client();
        crate::overlay::pages::flush();
        crate::hud::turn();
        crate::programs::turn(EXPLORATION.load(Acquire));
        crate::ground::turn();
        crate::texts::turn();
    });
}

/// Pose les inscrits de la couche sur les voies du pont : le compte des images sur la voie moteur, le tick du client
/// sur le passage du script élu. `world_ready` dit si le joueur est dans le monde. Une seule fois.
pub fn install_ticks(world_ready: fn() -> bool) {
    if WORLD_READY.set(world_ready).is_err() {
        return;
    }
    crate::engine::every_frame(frame);
    script::every_turn(turn);
}

/// Les scripts du jeu n'ont pas encore donné son premier tour au client, et la partie ne finit pas.
pub fn awaits_first_tick() -> bool {
    !BORN.load(Acquire) && !END.load(Acquire)
}

/// La fin de la partie : au passage suivant, le client s'arrête sur son fil.
pub fn request_end() {
    END.store(true, Release);
}

/// Attend au plus `waiting` que le client soit arrêté ; vrai s'il l'est, ou s'il n'est jamais né.
pub fn wait_client_stopped(waiting: Duration) -> bool {
    let start = Instant::now();
    while BORN.load(Acquire) && !CLIENT_STOPPED.load(Acquire) && start.elapsed() < waiting {
        std::thread::sleep(Duration::from_millis(2));
    }
    !BORN.load(Acquire) || CLIENT_STOPPED.load(Acquire)
}

/// La ressource qui a réglé le volume de la musique la dernière.
static MUSIC_OWNER: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// La ressource dont le trajet est sur la carte.
static GPS_OWNER: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
