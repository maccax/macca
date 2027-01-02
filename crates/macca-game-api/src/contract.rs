//! Le contrat entre le pont, ouvert, et l'accès au jeu, fermé (`macca-game.dll`) : la liste de tout ce que l'un demande à
//! l'autre. Le compilateur la vérifie des deux côtés, et en tire les appels du pont ([`crate::client`]) comme les portes de
//! la DLL. Les fonctions se retrouvent par leur nom au chargement : en ajouter ou en retirer ne casse pas les autres.
//!
//! Sauf mention, tout s'appelle sur un fil de script du jeu, et rend du vide (`None`, 0, une liste vide) hors du jeu.

use std::sync::atomic::AtomicUsize;

/// À monter quand le sens d'un type partagé change sans que sa taille le dise.
pub const VERSION: u32 = 1;

/// Une fonction offerte : son nom (`module::fonction`), sa forme, son adresse.
#[repr(C)]
pub struct Entry {
    pub name: &'static u8,
    pub len: usize,
    pub shape: u64,
    pub call: *const (),
}

// SAFETY : des adresses de la DLL, écrites une fois pour toutes.
unsafe impl Sync for Entry {}

/// Ce que rend `macca_game` : tout ce que la DLL offre.
#[repr(C)]
pub struct Offer {
    pub version: u32,
    pub count: u32,
    pub entries: *const Entry,
}

// SAFETY : comme [`Entry`].
unsafe impl Sync for Offer {}

/// Une fonction attendue : son nom, sa forme, la case où va son adresse.
pub struct Slot {
    pub name: &'static str,
    pub shape: u64,
    pub at: &'static AtomicUsize,
}

/// Le type rendu, `()` quand il n'y en a pas.
#[macro_export]
macro_rules! returned {
    () => { () };
    ($r:ty) => { $r };
}

/// La liste, donnée à `$with!`.
#[macro_export]
macro_rules! contract {
    ($with:ident) => { $with! {
        // Le lancement et les deux voies du jeu.
        mod start {
            fn attach(base: usize, size: usize, on_frame: Option<OnFrame>, log: Log) -> bool;
        }
        mod engine {
            fn every_frame(f: Call);
            fn frame_number() -> u64;
            // Le nom de la version du jeu chargé ; vide avant `attach`. Sur tout fil.
            fn game_version() -> &'static str;
        }
        mod script {
            fn every_turn(f: Call);
            fn call(id: u32, arguments: &[u64], return_slots: u32) -> Option<[u64; 4]>;
            // Le dernier `call` de ce fil a échoué dans le jeu, et s'est arrêté en route ; une seule réponse par échec.
            fn faulted() -> bool;
            fn reference(entity: u64) -> Ref;
        }
        mod natives {
            fn rights(id: u32) -> Option<Rights>;
            fn guards() -> String;
            fn list(address: u64) -> Option<(u32, Vec<u8>)>;
        }
        mod memory {
            fn read_memory(address: u64, n: usize) -> Option<Vec<u8>>;
        }
        mod player {
            fn change(target: Ref) -> Result<(), &'static str>;
        }
        mod cost {
            fn counts() -> (u64, u64);
            fn report_natives(frames: u64);
        }

        // Ce qui demande du temps au jeu : une demande, puis son état.
        mod models {
            fn abandon(joaat: u32);
            fn ask(joaat: u32);
            fn exists(joaat: u32) -> bool;
            fn joaat_of(id: u64) -> Option<u32>;
            fn joaat_on(e: Ref, id: u64) -> Option<u32>;
            fn keep(joaat: u32);
            fn refresh();
            fn resolve(joaat: u32) -> Result<GameModel, ModelError>;
            fn status(joaat: u32) -> ModelStatus;
        }
        mod tasks {
            fn abandon(id: u64, delete: CallOn);
            fn create_ped(model: u64, position: [f32; 3], heading: f32) -> u64;
            fn object(model: u64, position: [f32; 3]) -> u64;
            fn outfit(ped: Ref, outfit: u32) -> u64;
            fn outfit_piece(ped: Ref, kit: u32, variant: u32) -> u64;
            fn pieces(id: u64) -> Option<[u32; 2]>;
            fn status(id: u64) -> Option<Result<Option<Ref>, &'static str>>;
            fn vehicle(model: u64, position: [f32; 3], heading: f32) -> u64;
            fn vehicle_prepared(preparation: u32, position: [f32; 3], heading: f32) -> u64;
            fn vehicle_like(model: u64, position: [f32; 3], heading: f32, birth: Option<VehicleLook>) -> u64;
            fn weapon(ped: Ref, weapon: u32) -> u64;
            fn weapon_like(ped: Ref, build: WeaponBuild) -> u64;
            fn weapon_object(build: WeaponBuild, position: [f32; 3]) -> u64;
            fn weapon_pickup(build: WeaponBuild, position: [f32; 3]) -> u64;
        }

        // Les personnages, les véhicules et les objets.
        mod game {
            fn partner_ped() -> Option<Ref>;
            fn player_ped() -> Option<Ref>;
            fn exists(e: Ref) -> bool;
            fn presence(e: Ref) -> Option<bool>;
            fn coords(e: Ref) -> Option<[f32; 3]>;
            fn heading(e: Ref) -> Option<f32>;
            fn velocity(e: Ref) -> Option<[f32; 3]>;
            fn model(e: Ref) -> Option<u64>;
            fn gait(e: Ref) -> Option<Gait>;
            fn prepare(e: Ref) -> bool;
            fn place(e: Ref, position: [f32; 3], h: f32);
            fn water_height(at: [f32; 3]) -> Option<f32>;
            fn slide(e: Ref, position: [f32; 3], h: f32);
            fn set_heading(e: Ref, h: f32);
            fn anim_dict_exists(dict: u32) -> Option<bool>;
            fn request_anim_dict(dict: u32);
            fn anim_dict_loaded(dict: u32) -> bool;
            fn remove_anim_dict(dict: u32);
            fn playing_anim(e: Ref, dict: u32, clip: u32) -> bool;
            fn anim_phase(e: Ref, dict: u32, clip: u32) -> Option<f32>;
            fn play_anim(e: Ref, clip: &Clip);
            fn play_facial_anim(e: Ref, dict: u32, clip: u32);
            fn stop_anim(e: Ref, dict: u32, clip: u32, blend_out: f32);
            fn desired_move_ratio(e: Ref) -> Option<f32>;
            fn current_move_axes(e: Ref) -> Option<[f32; 2]>;
            fn current_move_ratio(e: Ref) -> Option<f32>;
            fn is_jumping(e: Ref) -> bool;
            fn is_climbing(e: Ref) -> bool;
            fn gesture_flags(e: Ref) -> u8;
            fn task_active(e: Ref, task_type: u32) -> bool;
            fn driving_by(e: Ref) -> bool;
            fn free_aiming() -> bool;
            fn melee_action(e: Ref) -> bool;
            fn seat(e: Ref) -> Option<i32>;
            fn item_interaction_state(e: Ref) -> Option<i32>;
            fn profile_speed(e: Ref, ratio: f32) -> Option<f32>;
            fn go_to(e: Ref, target: [f32; 3], heading: f32, intensity: f32);
            fn keep_going(e: Ref, target: [f32; 3], heading: f32, intensity: f32);
            fn force_motion_state(e: Ref, state: u32) -> bool;
            fn jump_to(e: Ref, target: [f32; 3]);
            fn jump(e: Ref);
            fn climb(e: Ref);
            fn on_ladder(e: Ref) -> bool;
            fn parachute_state(e: Ref) -> Option<u8>;
            fn climb_ladder(e: Ref, at: [f32; 3]);
            fn sky_dive(e: Ref);
            fn open_parachute(e: Ref);
            fn set_move_rate(e: Ref, rate: f32);
            fn turn_to(e: Ref, h: f32);
            fn clear_tasks(e: Ref);
            fn stop(e: Ref, h: f32);
            fn enter_vehicle(e: Ref, v: Ref, seat: i8, ms: i32);
            fn enter_vehicle_with(e: Ref, v: Ref, seat: i8, ms: i32, flags: u32);
            fn open_door(v: Ref, door: u32);
            fn shut_door(v: Ref, door: u32);
            fn door_angle(v: Ref, door: u32) -> Option<f32>;
            fn at_the_door_of(e: Ref) -> Option<Ref>;
            fn entering(e: Ref) -> Option<(Ref, i8)>;
            fn place_taken(e: Ref) -> Option<(Ref, i8)>;
            fn vehicle_of(e: Ref) -> Option<Ref>;
            fn rotation(e: Ref) -> Option<[f32; 3]>;
            fn set_rotation(e: Ref, rotation: [f32; 3]);
            fn set_velocity(e: Ref, v: [f32; 3]);
            fn into_vehicle(ped: Ref, vehicle: Ref, seat: i8);
            fn leave_vehicle(ped: Ref);
            fn delete_vehicle(v: Ref);
            // Le jeu l'a rangé lui-même, et nous le recréons : celui qu'il remettra est de trop.
            fn vanished(v: Ref);
            fn deleted_by_scripts() -> Vec<Ref>;
            fn delete_for_server(e: Ref);
            fn engine_on(v: Ref);
            fn delete_ped(e: Ref);
            fn equipped_outfit(e: Ref) -> Option<u32>;
            fn selected_weapon(e: Ref) -> Option<u32>;
            fn held_weapon(e: Ref) -> Option<u32>;
            fn has_weapon(e: Ref, weapon: u32) -> bool;
            fn equip_weapon(e: Ref, weapon: u32, at_once: bool);
            fn unarmed_weapon(e: Ref) -> Option<u32>;
            fn infinite_clip(e: Ref);
            fn shooting(e: Ref) -> bool;
            fn reloading(e: Ref) -> bool;
            fn reload(e: Ref);
            fn go_to_aiming(e: Ref, target: [f32; 3], aim: [f32; 3], intensity: f32);
            fn ray_hit(from: [f32; 3], to: [f32; 3], ignore: Ref) -> Option<[f32; 3]>;
            fn ray_hit_what(from: [f32; 3], to: [f32; 3], ignore: Ref, what: u64) -> Option<([f32; 3], Ref)>;
            fn entity_between(from: [f32; 3], to: [f32; 3]) -> Option<Ref>;
            fn break_glass(e: Ref, at: [f32; 3], radius: f32, push: [f32; 3], profile: u8);
            fn remove_outfit_kit(e: Ref, kit: u32);
            fn freeze(e: Ref, on: bool);
            fn frozen(e: Ref) -> bool;
            fn opacity(e: Ref) -> Option<u8>;
            fn set_opacity(e: Ref, alpha: u8);
            fn moisture(e: Ref) -> Option<(u8, u8)>;
            fn set_moisture(e: Ref, wet: u8, sweat: u8);
            fn is_dead(e: Ref) -> bool;
            fn health(e: Ref) -> Option<i32>;
            fn max_health(e: Ref) -> Option<i32>;
            fn set_health(e: Ref, health: i32, source: Ref);
            fn set_max_health(e: Ref, health: i32);
            fn set_invincible(e: Ref, invincible: bool);
            fn damaged_by(e: Ref, damager: Ref) -> bool;
            fn clear_last_damage(e: Ref);
            fn set_entity_max_health(e: Ref, health: i32);
            fn weapon_guid(e: Ref) -> Option<[u32; 4]>;
            fn remove_weapon(e: Ref, guid: &[u32; 4]);
            fn weapon_light(e: Ref) -> bool;
            fn set_weapon_light(w: Ref, on: bool);
            fn set_ammo_in_clip(e: Ref, guid: &[u32; 4], ammo: u32) -> bool;
            fn set_handbrake(v: Ref, on: bool);
            fn ground_ready(e: Ref) -> bool;
            fn wake_physics(e: Ref);
            fn let_fall(v: Ref);
            fn set_forward_speed(v: Ref, speed: f32);
            fn push(e: Ref, force: [f32; 3]);
            fn set_dynamic(e: Ref, dynamic: bool);
            fn drive_to(driver: Ref, vehicle: Ref, target: [f32; 3], speed: f32, style: u32);
            fn vehicle_action(driver: Ref, vehicle: Ref, action: u32, ms: u32);
            fn light_group(v: Ref, group: u32) -> bool;
            fn set_headlights(v: Ref, on: bool);
            fn passengers_max(v: Ref) -> i8;
            fn seat_free(v: Ref, seat: i8) -> bool;
            fn set_full_beam(v: Ref, on: bool);
            fn set_blinker(v: Ref, side: u32, on: bool);
            fn sound_horn(v: Ref, ms: u32);
            fn siren(v: Ref) -> bool;
            fn set_siren(v: Ref, on: bool);
            fn engine_running(v: Ref) -> bool;
            fn set_engine(v: Ref, on: bool);
            fn set_door(v: Ref, door: u32, angle: f32);
            fn door_broken(v: Ref, door: u32) -> bool;
            fn break_door(v: Ref, door: u32);
            fn tyre_burst(v: Ref, tyre: u32) -> bool;
            fn burst_tyre(v: Ref, tyre: u32);
            fn fix_tyre(v: Ref, tyre: u32);
            fn window_intact(v: Ref, window: u32) -> bool;
            fn break_window(v: Ref, window: u32);
            fn engine_health(v: Ref) -> Option<f32>;
            fn set_engine_health(v: Ref, health: f32);
            fn hull_damage(v: Ref) -> Option<f32>;
            fn damage_hull(v: Ref, level: f32);
            fn look_at(e: Ref, target: [f32; 3], ms: u32);
            fn clear_look(e: Ref);
            fn phone(e: Ref) -> Option<Option<u8>>;
            fn take_phone(e: Ref, mode: u8);
            fn set_phone_mode(e: Ref, mode: u8);
            fn put_phone_away(e: Ref);
            fn set_can_fall(e: Ref, on: bool);
            fn fall(e: Ref, down_ms: i32) -> bool;
            fn hold_down(e: Ref, ms: i32);
            fn let_rise(e: Ref);
            fn fallen(e: Ref) -> bool;
            fn rise(e: Ref);
            fn rising(e: Ref) -> bool;
            fn set_vehicle_dirt(v: Ref, level: f32);
            fn on_all_wheels(v: Ref) -> Option<bool>;
            fn depth(e: Ref) -> Option<f32>;
            fn height_above_ground(e: Ref) -> Option<f32>;
            fn pull_trigger(e: Ref, target: [f32; 3], damage: f32);
            fn hold_aim(e: Ref, target: [f32; 3], fire_ms: Option<i32>);
            fn melee(e: Ref, target: Option<Ref>, key: u32);
            fn relation(from: Ref, to: Ref) -> Option<u32>;
            fn relation_group(e: Ref) -> Option<u32>;
            fn set_relation_group(e: Ref, group: u32);
            fn set_group_relation(from: u32, to: u32, relation: u32);
            fn set_damage_to_player(e: Ref, scale: f32);
            fn set_hurt_by_group(e: Ref, group: u32, hurt: bool);
            fn proofs(e: Ref) -> Option<u32>;
            fn set_proofs(e: Ref, mask: u32);
            fn melee_target(e: Ref) -> Option<Ref>;
            fn fight(e: Ref, target: Ref);
            fn let_go(e: Ref);
            fn right_hand(e: Ref) -> Option<[f32; 3]>;
            fn on_a_vehicle(e: Ref) -> bool;
            fn on_this_vehicle(e: Ref, v: Ref) -> bool;
            fn detach(o: Ref);
            fn before_native(native: u32, arguments: &[u64]) -> bool;
            fn door_target(key: u64, ratio: f32, from: [f32; 3], towards: bool);
            fn unnoticed(me: Ref);
            fn pass_through(e: Ref, other: Ref);
            fn tear_door(key: u64);
            fn on_fire(e: Ref) -> bool;
            fn explode(owner: Option<Ref>, at: [f32; 3], kind: u32, power: f32);
            fn projectile(e: Ref, weapon: u32, radius: f32) -> Option<Ref>;
            fn no_collision(o: Ref);
            fn place_object(o: Ref, at: [f32; 3], turn: [f32; 3]);
            fn rest_object(o: Ref, at: [f32; 3], turn: [f32; 3]);
            fn show_object(o: Ref, shown: bool);
            fn attached_to(e: Ref) -> Option<Ref>;
            fn pin(model: u64, at: [f32; 3]) -> Option<u32>;
            fn pinned(pin: u32) -> Option<Ref>;
            fn unpin(pin: u32);
            fn say(e: Ref, l: Line) -> bool;
            fn say_as(e: Ref, l: Line) -> bool;
            fn hush(e: Ref);
            fn delete_object(o: Ref);
            fn weapon_in_hand(e: Ref, hand: u32) -> Option<Ref>;
            fn attach(child: Ref, parent: Ref, bone: i32, offset: [f32; 3], angles: [f32; 3]);
            fn bone_index(e: Ref, name: u32) -> Option<u32>;
            fn bone(e: Ref, name: u32) -> Option<[f32; 3]>;
            fn gameplay_camera() -> Option<([f32; 3], [f32; 3])>;
            fn gameplay_camera_shown() -> bool;
        }
        mod body {
            fn asked(e: u64) -> Option<(f32, f32)>;
            fn crouched() -> bool;
            fn fired(before: Option<u32>, now: Option<u32>) -> bool;
            fn has_parts(r: Ref, needed: [u64; 2]) -> bool;
            fn identity() -> Option<(u64, u32)>;
            fn last_shot(e: u64) -> Option<u32>;
            fn motion_of(e: u64) -> Option<(u32, u32)>;
            fn parts_report(e: u64) -> String;
            fn ped_of(r: Ref) -> Option<u64>;
            fn posture_of(e: u64) -> Option<(u32, u32)>;
            fn takes_damage(e: u64) -> bool;
            fn takes_damage_of(r: Ref) -> bool;
            fn takes_orders(e: u64) -> bool;
            fn tasks_report(e: Ref) -> String;
        }
        mod cameras {
            fn rendering() -> Option<i32>;
        }
        mod clips {
            fn duration(dict: u32, clip: u32) -> Option<f32>;
            fn read(e: Ref) -> Option<(Clip, u64)>;
            // Extension facultative : le pont reprend read si l'ancienne DLL ne l'offre pas.
            fn read_pair(e: Ref) -> (Option<(Clip, u64)>, Option<(Clip, u64)>);
        }
        mod clothes {
            fn worn(e: u64) -> Option<Vec<(u32, u32)>>;
            fn body_parts(e: u64) -> Option<Vec<(u32, u32)>>;
            fn everything(e: u64) -> Option<Vec<(u32, u32)>>;
            fn pieces(e: u64, body: bool) -> Option<Vec<(u32, u32, u32)>>;
            fn coming(kit: u32) -> bool;
            fn layers(e: u64) -> Option<u32>;
            fn added(e: u64) -> Vec<(u32, u32)>;
            fn takes(e: u64, kit: u32) -> bool;
            fn place(kit: u32) -> Option<(u32, bool)>;
            fn leaving(ped: Ref, kit: u32) -> bool;
        }
        mod styles {
            fn of(e: Ref) -> (u32, f32);
            fn give(e: Ref, motion: u32, pace: f32) -> bool;
        }
        mod held {
            fn read(me: Ref) -> Option<Vec<(HeldItem, WeaponBuild)>>;
            fn grip(object: Ref, carrier: Ref) -> Option<HeldItem>;
        }
        mod weapon {
            fn install();
            fn read(e: Ref) -> Option<WeaponBuild>;
            fn of_object(o: Ref) -> Option<WeaponBuild>;
        }
        mod pools {
            fn alive(pool: u64) -> Vec<u64>;
            fn free(reserve: &str) -> Option<u32>;
            fn make_room() -> bool;
            fn object_alive(id: u32) -> bool;
            fn object_id(e: Ref) -> Option<u32>;
            fn object_reference(id: u32) -> Option<Ref>;
            fn player() -> Option<u64>;
            fn room() -> u32;
            fn world_position(e: u64) -> Option<[f32; 3]>;
        }
        mod crowd {
            fn animal(e: Ref) -> bool;
            fn at_post(point: Ref) -> Option<Ref>;
            fn bird(e: Ref) -> bool;
            fn fill_vehicles();
            fn free(e: Ref, walking: bool);
            fn height(e: Ref) -> Option<f32>;
            fn hide(e: Ref, hidden: bool);
            fn human(e: Ref) -> bool;
            fn mission(e: Ref) -> bool;
            fn origin(e: Ref) -> Option<u32>;
            fn post(e: Ref) -> Option<(Ref, [f32; 3], f32)>;
            fn take_nearest_post(e: Ref, at: [f32; 3], radius: f32);
            fn take_post(e: Ref, point: Ref);
        }
        mod feed {
            fn busy(text: &str) -> bool;
            fn objective(text: &str) -> bool;
            fn post(channel: u32, seconds: f32, style: u32, first: &str, second: &str, third: &str) -> Option<u32>;
            fn remove(channel: u32, id: u32);
        }
        mod portraits {
            fn ask(key: u32, ped: Ref, mood: u8) -> bool;
            fn image(key: u32) -> u64;
        }
        mod markers {
            fn draw(shape: u32, at: [f32; 3], direction: [f32; 3], rotation: [f32; 3], scale: [f32; 3], color: [u8; 4]) -> bool;
        }
        mod gps {
            fn show(points: &[[f32; 3]], color: u32, by_roads: bool) -> bool;
            fn show_blip(blip: i32, color: u32) -> bool;
            fn clear();
        }
        mod ground {
            fn look_ahead(metres: f32);
        }
        mod music {
            fn set_volume(db: f32, fade: f32) -> bool;
            fn reset();
        }
        mod plates {
            fn read(v: Ref) -> Option<String>;
            fn write(v: Ref, text: &str) -> bool;
        }
        mod settings_keys {
            fn publish(title: &str, lines: &str);
            fn chosen() -> Option<u64>;
            fn rename(id: u64, text: &str) -> bool;
        }
        mod prompts {
            fn handled(native: u32, arguments: &[u64]) -> bool;
        }
        mod texts {
            fn change(key: u32, text: Option<&str>) -> bool;
            fn shown() -> Vec<u32>;
        }
        mod labels {
            fn name_blip(blip: i32, text: &str) -> bool;
            fn prompt_text(prompt: i32, text: &str) -> bool;
            fn read(key: u32) -> Option<String>;
            fn region(at: [f32; 3], level: i32) -> Option<u32>;
        }
        mod arrival {
            fn over() -> bool;
            fn without_scene();
        }
        mod population {
            fn set(peds: f32, traffic: f32, parked: f32) -> bool;
        }
        mod hud {
            fn block_pause_menu(blocked: bool) -> bool;
            fn counts() -> (u64, u64);
            fn hide(id: u32, on: bool);
            fn install() -> bool;
            fn radar_hidden() -> Option<bool>;
            fn pause_menu() -> bool;
            fn state(id: u32) -> Option<(u32, u32)>;
        }
        mod save {
            fn block_story_saves() -> bool;
        }
        // Un fichier à nous, hors des archives du jeu : son numéro, ou pourquoi il n'est pas pris ; puis gardé toute la partie.
        mod loose_files {
            fn keep(number: u32) -> Result<(), String>;
            // Pareil, pour le volume d'un intérieur.
            fn keep_volume(number: u32) -> Result<(), String>;
            fn loaded(number: u32) -> bool;
            // Cette carte pose des intérieurs dont les plans sont dans ces fichiers de types, par leur nom court (`joaat`, sans extension) : à dire avant de la donner.
            fn needs_types(map: &str, types: &[u32]) -> Result<(), String>;
            // Ces murs solides (`.zbn`) vont de là à là, le bas puis le haut : sans cela, le jeu ne les charge jamais. `inside` : dans leur pièce, et non dans le monde. Sur un fil de script du jeu.
            fn walls(file: &str, limits: [f32; 6], inside: bool);
            // Les modèles et les plans d'intérieur que pose un fichier de carte, par leur nom de 64 bits ; et ceux que le jeu n'a pas encore à son registre, sur un fil de script du jeu.
            fn posed(map: &[u8]) -> Vec<u64>;
            fn unknown(models: &[u64]) -> Vec<u64>;
            // Les cartes que demande une liste d'objets à poser, pour ces modèles-là : le nom et les octets de chacune.
            fn place(name: &str, list: &[u8], models: &[u64]) -> Result<Vec<(String, Vec<u8>)>, String>;
            // Les images de ce dictionnaire à nous passent devant celles du jeu de même nom, une fois chargé. Sur un fil de script du jeu.
            fn publish_pictures(name: &str, number: u32) -> Result<(), String>;
            fn ready() -> bool;
            fn register(path: &str) -> Result<u32, String>;
            // Les octets restent chez le pont : `fill` les donne, sous ce numéro, quand le jeu les demande.
            fn serve(name: &str, head: [u8; 16], size: u64, number: u64, fill: Fill) -> Result<u32, String>;
            // Les fichiers qui attendaient que le jeu lâche le sien : ce qui vient d'entrer, ou n'entrera pas ; le nom, une tabulation, la raison ou rien, une ligne chacun. À chaque tour.
            fn turn() -> String;
        }
        // Les objets du jeu qu'une ressource déplace ou cache : `give`, chacune de ses listes, rend pourquoi une n'est pas prise ; `settle` les fait valoir toutes, et rend ce qui n'aura pas d'effet ;
        // `withdraw` les retire. Sur tout fil.
        mod map_changes {
            fn give(resource: &str, path: &str, list: &[u8]) -> String;
            fn settle(resource: &str) -> String;
            fn withdraw(resource: &str);
        }
        // Les vêtements qu'une ressource ajoute : la liste d'un de ses fichiers. Ils entrent dès que le jeu a les pièces dont ils partent ; rend ce qui est faux dans la liste. Sur tout fil.
        mod added_clothes {
            fn give(resource: &str, list: &[u8]) -> String;
            // Celui de cette empreinte est donné, et pas encore dans le jeu.
            fn is_coming(kit: u32) -> bool;
        }
        // Les véhicules qu'une ressource ajoute : la liste d'un de ses fichiers, ses carrosseries déjà données. Ils s'inscrivent dès que le jeu a lu les siens ; rend ce qui est faux dans la liste. Sur tout fil.
        mod added_vehicles {
            fn give(resource: &str, list: &[u8]) -> String;
            // Celui de ce nom, par son empreinte ou son code de 64 bits, est donné, et pas encore dans le jeu.
            fn is_coming(name: u64) -> bool;
            // Les véhicules, les vêtements et les armes que le jeu n'a pas pris depuis la dernière question : la ressource, une tabulation, la phrase ; une ligne chacun.
            fn refusals() -> String;
        }
        // Les armes qu'une ressource ajoute : la liste d'un de ses fichiers. Elles entrent dès que le jeu a celles dont elles partent ; rend ce qui est faux dans la liste. Sur tout fil.
        mod added_weapons {
            fn give(resource: &str, list: &[u8]) -> String;
            // Celle de cette empreinte est donnée, et pas encore dans le jeu.
            fn is_coming(weapon: u32) -> bool;
        }
        mod start_media {
            fn start_state() -> (bool, bool);
            fn in_load_menu() -> bool;
            fn mute_until_released() -> bool;
            fn release_sound() -> u64;
            fn skip_home_screen() -> bool;
            fn skip_splash_and_tune() -> bool;
        }
        mod melee {
            fn current(e: u64) -> Option<(u64, u32)>;
            fn given(e: u64) -> Option<(u64, u32)>;
            fn install();
            fn playable(key: u32) -> Option<u32>;
            fn state(e: u64) -> Option<u32>;
            fn strike(e: Ref, target: Option<Ref>, key: u32);
            fn unfriend(e: Ref);
        }
        mod doors {
            fn ask(hash: u32) -> Option<u64>;
            fn install();
            fn leave(id: u64);
            fn lock(id: u64);
            fn now_us() -> u64;
            fn object(key: u64) -> Option<Ref>;
            fn open(id: u64, ratio: f32, at_once: bool);
            fn recent(ms: u64) -> Vec<Seen>;
            fn room() -> Option<u32>;
            fn state(id: u64) -> Option<u32>;
            fn unlock(id: u64);
        }
        mod heard {
            fn install();
            fn blasts_after(since_ms: u64) -> (Vec<Blast>, u64);
            fn blasts_recent(ms: u64) -> Vec<Blast>;
            fn speech_after(since_ms: u64) -> (Vec<Said>, u64);
            fn speech_recent(ms: u64) -> Vec<Said>;
            fn glass_after(since_ms: u64) -> (Vec<Impact>, u64);
            fn glass_recent(ms: u64) -> Vec<Impact>;
        }
        mod watch {
            fn active() -> bool;
            fn install();
            fn install_companion();
            fn mark();
        }

        mod drops {
            fn install();
            fn dropped() -> Vec<(Ref, Ref)>;
            fn let_go(e: Ref) -> bool;
        }
        mod grab {
            fn install();
            fn taken() -> Vec<(Ref, [f32; 3])>;
        }
        mod events {
            fn listen(kinds: &[[u32; 2]]);
            fn take() -> Vec<Event>;
        }
        mod programs {
            fn install() -> bool;
            fn rule(only: bool, kept: &[u32], cut: &[u32]) -> bool;
            fn seen() -> Vec<ScriptSeen>;
        }
        mod boarding {
            fn changed() -> u32;
            fn install();
            fn keep_wheel(v: Ref, seat: Option<i8>);
        }
        mod ride {
            fn occupant(v: Ref, seat: i8) -> Option<Ref>;
            fn jacking(e: Ref) -> bool;
            fn being_jacked(e: Ref) -> bool;
            fn jack_target(e: Ref) -> Option<Ref>;
            fn stop_now(e: Ref);
            fn model_seats(v: Ref) -> Option<i32>;
            fn set_exclusive_driver(v: Ref, d: Ref);
            fn clear_exclusive_drivers(v: Ref);
            fn mission_entity(e: Ref) -> Option<bool>;
            fn set_flag(e: Ref, flag: u32, on: bool);
            fn flag(e: Ref, flag: u32) -> Option<bool>;
            fn control_held(control: u32) -> bool;
            fn leave_with(e: Ref, flags: u32);
        }

        // Ce qui se tient d'un passage à l'autre : `*_take` rend un numéro, à rendre par `*_free`.
        mod pad {
            fn read_disabled(on: bool);
        }
        mod controls {
            fn horn(v: Ref) -> bool;
            fn let_full_beam(v: Ref, allowed: bool) -> bool;
            fn install();
            fn object(v: Ref) -> Option<u64>;
            // Ce véhicule a-t-il ces morceaux (un bit par case) ? Vrai si ça ne peut pas se savoir.
            fn has_components(v: Ref, needed: u64) -> bool;
            fn read(v: Ref) -> Option<Controls>;
            fn hold_take(v: Ref) -> Option<u64>;
            fn hold_set(hold: u64, v: Ref, c: &Controls, now_ms: u64) -> bool;
            fn hold_counts(hold: u64) -> (u32, [u32; 4]);
            fn hold_free(hold: u64);
        }
        mod vehicle_look {
            fn apply(v: Ref, wanted: &VehicleLook) -> Option<VehicleLook>;
            fn dirt_level(v: Ref) -> Option<f32>;
            // Une pièce de plus vers celles demandées par `set_parts`. Vrai : il en reste.
            fn fit_parts(v: Ref) -> bool;
            fn install();
            // Ce que des scripts ont changé à ses pièces ; `None` : rien, ou elle n'a pas encore celles qu'elle attend.
            fn part_changes(v: Ref) -> Option<PartChanges>;
            fn read(v: Ref) -> Option<VehicleLook>;
            fn set_parts(v: Ref, wanted: &PartChanges);
        }
        mod vehicle_rail {
            fn bodiless(v: Ref) -> bool;
            fn family(v: Ref) -> Option<Family>;
            fn fly(v: Ref, current: [f32; 3], rotation: [f32; 3], wanted: VehiclePath, spin: [f32; 3]);
            fn lead(v: Ref, current: [f32; 3], rotation: [f32; 3], velocity: [f32; 3], wanted: VehiclePath, turn: f32);
            fn sail(v: Ref, current: [f32; 3], rotation: [f32; 3], wanted: VehiclePath, spin: [f32; 3]);
        }
        mod gait {
            fn install();
            fn profile(model: u32, e: Ref) -> Option<Profile>;
            fn grip_take(e: u64) -> Option<u64>;
            fn grip_holds(grip: u64, e: u64) -> bool;
            fn grip_set(grip: u64, ratio_heading: Option<[f32; 2]>);
            fn grip_walk(grip: u64) -> Option<(f32, f32)>;
            fn grip_counts(grip: u64) -> (u32, u32);
            fn grip_free(grip: u64);
            fn goal_find(e: u64, target: [f32; 3]) -> Option<u64>;
            fn goal_last(goal: u64) -> [f32; 2];
            fn goal_report(goal: u64) -> String;
            fn goal_same(goal: u64, other: u64) -> bool;
            fn goal_set(goal: u64, target: [f32; 3], heading: f32) -> bool;
            fn goal_strayed(goal: u64) -> bool;
            fn goal_free(goal: u64);
        }
        mod rail {
            fn install();
            fn keep_time();
            fn rail_take(e: u64) -> Option<u64>;
            fn rail_holds(rail: u64, e: u64) -> bool;
            fn rail_set(rail: u64, at: Option<Pose>, pace: Option<Pace>, aloft: bool);
            fn rail_steps(rail: u64) -> u32;
            fn rail_free(rail: u64);
        }
        mod skeleton {
            fn arrived(payload: &[u8]);
            fn common_ms(low: u32) -> Option<u64>;
            fn install();
            fn publish(me: Ref, ped: NetId, near: bool) -> bool;
            fn publish_by(ped: NetId, sender: Sender);
            fn lend(which: u32, e: Option<Ref>, netid: NetId);
            fn report() -> Option<(u32, f32, u32, u32)>;
            fn report_waits() -> Option<(f32, u32)>;
            fn set_armed(which: usize, armed: bool);
            fn set_clock(common_ms: u64);
            fn stand_on(vehicle: Option<u64>);
            fn film_new() -> u64;
            fn film_of(id: NetId) -> u64;
            fn film_respawn(film: u64, at: u64);
            fn film_mirror(film: u64, me: Ref, now_ms: u64, delay_ms: u64, offset: [f32; 3]);
            fn film_hands(film: u64, time_ms: u32, angles: &[i8; HAND_ANGLES], right: Option<HandGrip>, left: Option<HandGrip>);
            fn film_lateness(film: u64) -> Option<u64>;
            fn film_silent(film: u64) -> bool;
            fn film_free(film: u64);
            fn body_take(e: Ref, object: u64, film: u64) -> Option<u64>;
            fn body_set(body: u64, e: Ref, aboard: Option<u64>, shown_ms: u64);
            fn body_shown(body: u64) -> bool;
            fn body_standing(body: u64) -> Option<([f32; 3], f32)>;
            fn body_sitting(body: u64) -> bool;
            fn body_pause(body: u64, paused: bool);
            fn body_free(body: u64);
        }
    } };
}

/// Les listes de scripts du jeu (`macca-scripts.dll`) et la forme de ses événements (`macca-events.dll`) : des données, sans accroche.
/// Chacune a sa DLL, facultative : sans elle, ses fonctions rendent du vide et le jeu continue.
pub const SCRIPTS_VERSION: u32 = 1;
pub const EVENTS_VERSION: u32 = 1;

#[macro_export]
macro_rules! scripts_contract {
    ($with:ident) => { $with! {
        mod scripts {
            fn family(name: &str) -> Vec<u32>;
            fn checked(program: u32) -> bool;
            fn checked_names() -> String;
            fn needed(program: u32) -> bool;
            fn libraries() -> Vec<u32>;
        }
    } };
}

#[macro_export]
macro_rules! events_contract {
    ($with:ident) => { $with! {
        mod event_shapes {
            fn kinds(names: &str, every: bool) -> Vec<[u32; 2]>;
            fn name(kind: u32) -> String;
            fn read(kind: u32, data: &[u8]) -> Vec<(String, u32, [u32; 4])>;
        }
    } };
}

/// Ce qu'une DLL donne au pont : chaque fonction de sa liste, sous sa forme C, prise dans `paths`. Une panique s'arrête ici et rend du vide.
#[macro_export]
macro_rules! offered {
    ($(mod $m:ident { $(fn $f:ident($($a:ident: $t:ty),*) $(-> $r:ty)?;)* })*) => {
        static ENTRIES: &[Entry] = &[$($({
            type Out = $crate::returned!($($r)?);
            const NAME: &str = concat!(stringify!($m), "::", stringify!($f));
            #[allow(clippy::too_many_arguments)]
            unsafe extern "C" fn call($($a: <$t as Arg>::Raw),*) -> <Out as Wire>::Raw {
                $crate::caught(NAME, || {
                    // SAFETY : les arguments viennent de `Arg::send`, dans le pont, et vivent pendant l'appel.
                    $(let $a = unsafe { <$t as Arg>::receive($a) };)*
                    <Out as Wire>::put(paths::$m::$f($($a),*))
                })
                // SAFETY : la promesse de `Wire` : à zéro, une valeur vide.
                .unwrap_or_else(|| unsafe { std::mem::zeroed() })
            }
            Entry {
                name: &NAME.as_bytes()[0],
                len: NAME.len(),
                shape: { let shape = <Out as Wire>::SHAPE; $(let shape = mix(shape, <$t as Arg>::SHAPE);)* shape },
                call: call as *const (),
            }
        },)*)*];
    };
}

/// Les types que la liste nomme, pour les deux côtés.
pub mod names {
    pub use macca_sync::{Clip, Grip as HandGrip, HAND_ANGLES, HeldItem, NetId, PartChanges, VehicleLook, WeaponBuild};

    pub use crate::call::{Call, CallOn, Fill, Log, OnFrame, Sender};
    pub use crate::shared::Ref;
    pub use crate::shared::doors::Seen;
    pub use crate::shared::gait::Profile;
    pub use crate::shared::events::Event;
    pub use crate::shared::heard::{Blast, Impact, Line, Said};
    pub use crate::shared::models::{GameModel, ModelError, Status as ModelStatus};
    pub use crate::shared::natives::Rights;
    pub use crate::shared::programs::Seen as ScriptSeen;
    pub use crate::shared::vehicle_rail::Family;
    pub use crate::{Controls, Gait, Pace, Pose, VehiclePath};
}

crate::plain!(Gait, Controls, Pace, Pose, Clip, HandGrip, HeldItem, NetId, PartChanges, VehicleLook, WeaponBuild);

use names::*;

/// Ce qui ne se donne qu'en argument : une fonction de l'autre côté, jamais nulle.
macro_rules! functions {
    ($($t:ty),*) => { $(
        // SAFETY : repr(C), des adresses de fonctions C et un entier.
        unsafe impl crate::wire::Arg for $t {
            type Raw = $t;
            const SHAPE: u64 = crate::wire::mix(10, size_of::<$t>() as u64);
            fn send(self) -> $t {
                self
            }
            unsafe fn receive(raw: $t) -> $t {
                raw
            }
        }
    )* };
}

functions!(Call, CallOn, Fill, Log, OnFrame, Sender);

/// Une pose de véhicule, ses commandes à plat.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawPath {
    time_ms: u64,
    place: [[f32; 3]; 3],
    controls: <Option<Controls> as crate::wire::Wire>::Raw,
    flags: u16,
}

// SAFETY : champ par champ.
unsafe impl crate::wire::Arg for VehiclePath {
    type Raw = RawPath;
    const SHAPE: u64 = crate::wire::mix(11, size_of::<RawPath>() as u64);
    fn send(self) -> RawPath {
        RawPath { time_ms: self.time_ms, place: [self.position, self.rotation, self.velocity], controls: crate::wire::Wire::put(self.controls), flags: self.flags }
    }
    unsafe fn receive(raw: RawPath) -> VehiclePath {
        let [position, rotation, velocity] = raw.place;
        // SAFETY : posé par `send`.
        let controls = unsafe { crate::wire::Wire::take(raw.controls) };
        VehiclePath { time_ms: raw.time_ms, position, rotation, velocity, controls, flags: raw.flags }
    }
}
