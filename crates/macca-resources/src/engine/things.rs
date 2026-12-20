//! Le monde des scripts du jeu précédent : personnages, armes, véhicules, entités, repères, caméras, gestes et calculs. Le jeu a les mêmes gestes sous d'autres
//! natives ; chaque fonction d'ici les appelle, avec le nom, les arguments et les unités du jeu précédent. Celles qui attendent le jeu restent dans
//! `compat.lua`.
//!
//! Une page par fonction : `docs/reference/functions`.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use super::controls;
use super::fast::{Args, Direct, Returned, Stack};
use crate::models;

/// Les natives du jeu appelées d'ici, par leur numéro ; un essai vérifie leur nom.
macro_rules! natives {
    ($($id:ident = $number:literal $name:literal),* $(,)?) => {
        $(const $id: u32 = $number;)*
        pub(crate) static NATIVES: &[(u32, &str)] = &[$(($number, $name)),*];
    };
}
natives! {
    ARMOUR_MAX = 10059 "ArmourZoneMax",
    BLIP_AT = 10067 "BlipAddForCoords",
    BLIP_ON_VOLUME = 10070 "BlipAddForVolume",
    BLIP_STATE_ADD = 10071 "BlipAddModifier",
    BLIP_STATE_REMOVE = 10073 "BlipRemoveModifier",
    CAMERA_NEW = 10144 "CreateCamera",
    CAMERA_NEW_WITH = 10145 "CreateCameraWithParams",
    VOLUME_NEW = 10166 "CreateVolumeByHash",
    WEAPON_SWITCH = 10254 "EnableWeaponSelection",
    BLIP_COORDS = 10298 "GetBlipCoords",
    UNARMED = 10336 "GetDefaultUnarmedWeaponHash",
    CAN_BE_DAMAGED = 10345 "GetEntityCanBeDamaged",
    COORDS = 10348 "GetEntityCoords",
    FORWARD = 10349 "GetEntityForwardVector",
    MODEL = 10358 "GetEntityModel",
    OFFSET = 10447 "GetOffsetFromEntityInWorldCoords",
    AMMO = 10452 "GetPedAmmoByType",
    AMMO_KIND = 10453 "GetPedAmmoTypeFromWeapon",
    BONE_COORDS = 10462 "GetPedBoneCoords",
    ARMOUR = 10503 "GetPedTotalArmour",
    UNIX_TIME = 10568 "GetUnixTimeSeconds",
    ENTERING = 10582 "GetVehiclePedIsEntering",
    VEHICLE_OF = 10583 "GetVehiclePedIsUsing",
    WAYPOINT_COORDS = 10595 "GetWaypointCoords",
    DICT_LOADED = 10608 "HasAnimDictLoaded",
    CLIP_SET_LOADED = 10611 "HasClipSetLoaded",
    INVENTORY = 10643 "InventoryGetInventoryIdFromPed",
    IS_PED = 10673 "IsEntityAPed",
    IS_VEHICLE = 10681 "IsEntityAVehicle",
    IN_SCENARIO = 10701 "IsPedUsingScenarioHash",
    SCENE_LOADED = 10731 "IsLoadSceneLoaded",
    IS_COP = 10741 "IsPedACop",
    IS_PLAYER = 10745 "IsPedAPlayer",
    IS_HUMAN = 10778 "IsPedHuman",
    IS_MALE = 10797 "IsPedMale",
    IS_BOAT = 10874 "IsThisModelABoat",
    DOOR_BROKEN = 10888 "IsVehicleDoorBroken",
    WAYPOINT_ACTIVE = 10901 "IsWaypointActive",
    WEAPON_VALID = 10924 "IsWeaponValid",
    SCENE_START = 10949 "LoadSceneStart",
    SCENE_START_SPHERE = 10950 "LoadSceneStartSphere",
    SCENE_STOP = 10951 "LoadSceneStop",
    CAMERA_LOOK_AT = 12574 "PointCamAtCoord",
    CLIP_SET_REMOVE = 12596 "RemoveClipSet",
    DECALS_REMOVE = 12600 "RemoveDecalsFromVehicle",
    CLIP_SET_REQUEST = 12647 "RequestClipSet",
    ARMOUR_PROFILE = 12708 "SetArmourProfile",
    ARMOUR_SET = 12709 "SetArmourZoneHealth",
    CONTROL_VALUE = 12742 "SetControlValueNextFrame",
    COORDS_SET = 12784 "SetEntityCoords",
    INVINCIBLE = 12793 "SetEntityInvincible",
    AMMO_SET = 12877 "SetPedAmmoByType",
    SCENARIO_GROUP = 13001 "SetScenarioGroupEnabledHash",
    WANTED = 13103 "SetWantedLevelForPed",
    LEAVE_VEHICLE = 13222 "TaskLeaveAnyVehicle",
    SCENARIO = 13245 "TaskStartScenarioInPlaceHash",
    WEAPON_IN_HAND = 13408 "GetCurrentPedWeapon",
    INVENTORY_ROOT = 13421 "GetInventoryRootItemGuid",
    PLAY_ANIM = 13507 "PlayEntityScriptedAnim",
    MY_PED = 12570 "PlayerPedId",
    PED_RELEASE = 13530 "SetPedAsNoLongerNeeded",
    VEHICLE_RELEASE = 13531 "SetVehicleAsNoLongerNeeded",
}
/// Les natives fermées aux scripts, dont nous faisons nous-mêmes les arguments.
const BLIP_ON_ENTITY: u32 = 10068;
const WALK: u32 = 13201;
const ITEM: u32 = 13467;
const ITEM_CHILD: u32 = 13468;
const ITEM_REMOVE: u32 = 13515;
const RAGDOLL: u32 = 15017;

type Entity = [u64; 2];
const NONE: Entity = [0; 2];
/// Le point du joueur sur la carte, que le jeu précédent range avec ses repères (GetFirstBlipInfoId(8)) : un numéro à lui.
const WAYPOINT: i64 = -8;

/// Les repères dont une ressource a changé la couleur, l'opacité ou la place.
#[derive(Default)]
pub(crate) struct Things {
    colour: HashMap<i32, i64>,
    alpha: HashMap<i32, u8>,
    view: HashMap<i32, u32>,
}

/// Ce que cette version sait du jeu : des correspondances, des empreintes, la forme de ses blocs. Donné par l'hôte (`Host::compat_values`), une
/// ligne par valeur : la table, la clé, la valeur.
#[derive(Default)]
pub(crate) struct Known {
    values: HashMap<String, u32>,
    views: HashMap<i64, u32>,
    blocks: HashMap<String, Block>,
}

/// Un bloc que le jeu lit : sa taille, et ses champs, « nom:genre:place » ; « =valeur » : toujours la même.
#[derive(Default)]
struct Block {
    size: usize,
    fields: Vec<(String, char, usize)>,
}

impl Known {
    pub fn read(text: &str) -> Known {
        let number = |t: &str| t.strip_prefix("0x").map_or_else(|| t.parse().ok(), |h| u32::from_str_radix(h, 16).ok());
        let mut known = Known::default();
        for line in text.lines() {
            let [table, key, value] = line.split('\t').collect::<Vec<_>>()[..] else { continue };
            match table {
                "value" => known.values.extend(number(value).map(|v| (key.to_owned(), v))),
                "blip_view" => known.views.extend(key.parse().ok().zip(number(value))),
                "block" => {
                    let mut words = value.split(' ');
                    let size = words.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                    let field = |word: &str| {
                        let mut parts = word.rsplitn(3, ':');
                        let at = parts.next()?.parse().ok()?;
                        Some((parts.next()?.chars().next()?, at, parts.next()?.to_owned()))
                    };
                    let fields = words.filter_map(field).map(|(kind, at, name)| (name, kind, at)).collect();
                    known.blocks.insert(key.to_owned(), Block { size, fields });
                }
                _ => {}
            }
        }
        known
    }

    fn value(&self, key: &str) -> Result<u32, String> {
        self.values.get(key).copied().ok_or_else(|| format!("{key}: this host does not know this value"))
    }

    /// Le bloc rempli : un champ absent vaut zéro.
    fn block(&self, name: &str, given: &[(&str, f64)]) -> Result<Vec<u8>, String> {
        let shape = self.blocks.get(name).ok_or_else(|| format!("{name}: this host does not know its shape"))?;
        let mut bytes = vec![0u8; shape.size];
        for (field, kind, at) in &shape.fields {
            let constant = field.strip_prefix('=').and_then(|c| c.strip_prefix("0x").map_or_else(|| c.parse().ok(), |h| u32::from_str_radix(h, 16).ok().map(f64::from)));
            let Some(value) = constant.or_else(|| given.iter().find(|g| g.0 == field).map(|g| g.1)) else { continue };
            let word = match kind {
                'f' => (value as f32).to_bits(),
                'i' => value as i32 as u32,
                _ => value as u32,
            };
            if let Some(to) = bytes.get_mut(*at..*at + 4) {
                to.copy_from_slice(&word.to_le_bytes());
            }
        }
        Ok(bytes)
    }
}

fn done() -> Returned {
    Ok(Some(0))
}
fn flag(r: [u64; 2]) -> bool {
    r[0] as u8 != 0
}
fn float(r: [u64; 2]) -> f32 {
    f32::from_bits(r[0] as u32)
}
fn vector(r: [u64; 2]) -> [f32; 3] {
    [f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]
}
/// Une native qui prend une entité et rend un booléen.
fn asks(s: &Stack, native: u32, e: Entity) -> Result<bool, String> {
    s.call(native, Args::new().entity(e), 1).map(flag)
}
fn vehicle_of(s: &Stack, ped: Entity) -> Result<Entity, String> {
    s.call(VEHICLE_OF, Args::new().entity(ped).flag(false), 2)
}
/// Le personnage du joueur donné : le mien, ou celui d'un autre joueur présent ici par son indice (GetActivePlayers).
fn ped_of_player(s: &Stack) -> Result<Entity, String> {
    let player = s.integer(1);
    if player == -1 || player == s.engine.local_player.as_ref().map_or(0, |j| i64::from(j.index)) {
        return s.call(MY_PED, Args::new(), 2);
    }
    let others = s.host().map(|h| h.other_players()).unwrap_or_default();
    Ok(others.into_iter().find(|p| i64::from(p.0) == player).map_or(NONE, |p| p.1))
}

// --- Les repères.

fn add_blip(s: &Stack) -> Returned {
    let blip = s.call(BLIP_AT, Args::new().name("blip_style_activity").vector(s.vector(1)), 1)?;
    s.give_number(f64::from(blip[0] as i32))
}
fn add_blip_for_entity(s: &Stack) -> Returned {
    let group = s.known().value("blip_group")?;
    let args = Args::new().name("blip_style_activity").entity(s.entity(1)?).hash(group).integer(0).entity(NONE).flag(true);
    let blip = s.call_own(BLIP_ON_ENTITY, args, 1)?;
    s.give_number(f64::from(blip[0] as i32))
}
/// Un cercle sur la carte : un volume du monde, et le repère qui le montre.
fn add_blip_for_radius(s: &Stack) -> Returned {
    let size = s.float(if s.vector3(1).is_some() { 2 } else { 4 }, 100.0) * 2.0;
    let volume = s.call(VOLUME_NEW, Args::new().name("volCylinder").vector(s.vector(1)).vector([0.0; 3]).vector([size, size, 100.0]), 1)?;
    let blip = s.call(BLIP_ON_VOLUME, Args::new().name("blip_style_radius").integer(i64::from(volume[0] as i32)).flag(true), 1)?;
    s.give_number(f64::from(blip[0] as i32))
}
fn blip_coords(s: &Stack) -> Returned {
    let blip = s.integer(1);
    let args = if blip == WAYPOINT { Args::new() } else { Args::new().integer(blip) };
    s.give_vector(vector(s.call(if blip == WAYPOINT { WAYPOINT_COORDS } else { BLIP_COORDS }, args, 2)?))
}
/// Le premier repère d'une icône : seul le point du joueur (8) se retrouve, les icônes du jeu étant des noms.
fn first_blip(s: &Stack) -> Returned {
    let set = s.integer(1) == 8 && flag(s.call(WAYPOINT_ACTIVE, Args::new(), 1)?);
    s.give_number(if set { WAYPOINT as f64 } else { 0.0 })
}
fn blip_exists(s: &Stack) -> Returned {
    if s.integer(1) != WAYPOINT {
        return Ok(None);
    }
    s.give_bool(flag(s.call(WAYPOINT_ACTIVE, Args::new(), 1)?))
}
fn zero(s: &Stack) -> Returned {
    s.give_number(0.0)
}
fn waypoint_sprite(s: &Stack) -> Returned {
    s.give_number(8.0)
}

/// Les couleurs des repères du jeu précédent, par leur numéro ; au-delà, 0xRRVVBBAA.
const BLIP_COLOURS: [u32; 86] = [
    0xfefefe, 0xe03232, 0x71cb71, 0x5db6e5, 0xfefefe, 0xeec64e, 0xc25050, 0x9c6eaf, 0xfe7ac3, 0xf59d79, 0xb18f83, 0x8dcea7, 0x70a8ae, 0xd3d1e7, 0x8f7e98,
    0x6ac4bf, 0xd5c398, 0xea8e50, 0x97cae9, 0xb26287, 0x8d8d44, 0xa6755e, 0xafa8a8, 0xe78b93, 0xbbd65b, 0x0c7b56, 0x7ac3fe, 0xab3ce6, 0xc2a18c, 0x365e95,
    0x426976, 0xcfb489, 0xd3d1e7, 0xf09021, 0xfbbf1e, 0xf5e54b, 0xe0daba, 0x4e4e4e, 0xf15757, 0xed972f, 0xa4b8c9, 0xaab7a7, 0x65b4d4, 0xabedab, 0xffae70,
    0xf1f1f1, 0xecb442, 0xff7122, 0xff6685, 0xe03232, 0x8a6de3, 0xff8b5c, 0x416420, 0xb3ddf3, 0x3a6479, 0xa0a0a0, 0x847232, 0x65b4d4, 0x525a83, 0xe03232,
    0xf0cb58, 0xcd3f98, 0xcfcfcf, 0x276a9f, 0xd87b1b, 0x8e8393, 0xf0cb58, 0x689f78, 0x5db6e5, 0x5db6e5, 0xeabe00, 0xf0cb58, 0x000000, 0xe03232, 0x5db6e5,
    0xe03232, 0x782323, 0x5db6e5, 0x3a6479, 0xe03232, 0x5db6e5, 0xf2a40c, 0xa4ccaa, 0xa854f2, 0x65b4d4, 0x65b4d4,
];
fn set_blip_colour(s: &Stack) -> Returned {
    let (blip, colour) = (s.integer(1) as i32, s.integer(2));
    let rgb = usize::try_from(colour).ok().and_then(|c| BLIP_COLOURS.get(c).copied()).unwrap_or(colour as u32 >> 8);
    if s.host().is_some_and(|h| h.blip_tint(blip, Some([(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8]))) {
        s.things().colour.insert(blip, colour);
    }
    done()
}
fn get_blip_colour(s: &Stack) -> Returned {
    let colour = s.things().colour.get(&(s.integer(1) as i32)).copied();
    s.give_number(colour.unwrap_or(0) as f64)
}
fn set_blip_alpha(s: &Stack) -> Returned {
    let (blip, alpha) = (s.integer(1) as i32, s.integer(2).clamp(0, 255) as u8);
    if s.host().is_some_and(|h| h.blip_opacity(blip, alpha)) {
        s.things().alpha.insert(blip, alpha);
    }
    done()
}
fn get_blip_alpha(s: &Stack) -> Returned {
    let alpha = s.things().alpha.get(&(s.integer(1) as i32)).copied();
    s.give_number(alpha.unwrap_or(255).into())
}
/// Où il se voit : 0 nulle part, 3 et 4 sur la carte seule, 5 et 9 sur le radar seul, 2, 6, 8 et 10 partout. Des états du jeu, posés et retirés.
fn set_blip_display(s: &Stack) -> Returned {
    let blip = s.integer(1) as i32;
    let new = s.known().views.get(&s.integer(2)).copied();
    let old = match new {
        Some(view) => s.things().view.insert(blip, view),
        None => s.things().view.remove(&blip),
    };
    if old != new {
        for (native, state) in [(BLIP_STATE_REMOVE, old), (BLIP_STATE_ADD, new)] {
            if let Some(state) = state {
                s.call(native, Args::new().integer(blip.into()).hash(state), 1)?;
            }
        }
    }
    done()
}
fn set_blip_short_range(s: &Stack) -> Returned {
    let native = if s.flag(2) { BLIP_STATE_ADD } else { BLIP_STATE_REMOVE };
    s.call(native, Args::new().integer(s.integer(1)).name("blip_modifier_short_range"), 1)?;
    done()
}

// --- L'affichage du jeu ; l'emplacement 34 est la mini-carte.

const HUD_LAST: u32 = 124;
const RADAR: u32 = 34;
fn hide_hud(s: &Stack) -> Returned {
    if let Some(host) = s.host() {
        (1..=HUD_LAST).for_each(|slot| host.hud_hide(s.name(), slot, true, true));
    }
    done()
}
fn display_hud(s: &Stack) -> Returned {
    if let Some(host) = s.host() {
        (1..=HUD_LAST).filter(|&slot| slot != RADAR).for_each(|slot| host.hud_hide(s.name(), slot, !s.flag(1), false));
    }
    done()
}
fn hide_help(s: &Stack) -> Returned {
    if let Some(host) = s.host() {
        [24, 51].into_iter().for_each(|slot| host.hud_hide(s.name(), slot, true, true));
    }
    done()
}

// --- Les commandes.

/// Le joueur perd ses commandes, jusqu'à ce qu'on les lui rende ou que la ressource s'arrête.
fn set_player_control(s: &Stack) -> Returned {
    s.engine.controls.lock(s.number_of_resource(), !s.flag(2));
    done()
}
fn set_control_value(s: &Stack) -> Returned {
    let control = s.number(2).and_then(|n| controls::table().get(n as usize)).map_or_else(|| s.hash(2), |c| c.hash);
    s.give_bool(flag(s.call(CONTROL_VALUE, Args::new().integer(s.integer(1)).hash(control).float(s.float(3, 0.0)), 1)?))
}

// --- Les caméras. Les rotations sont en degrés, comme sous le jeu précédent ; SetCamRot et GetCamRot du jeu sont en radians.

fn create_cam(s: &Stack) -> Returned {
    let cam = s.call(CAMERA_NEW, Args::new().hash(s.hash(1)).flag(s.flag(2)), 1)?;
    s.give_number(f64::from(cam[0] as i32))
}
fn create_cam_with(s: &Stack) -> Returned {
    let place: [f32; 3] = std::array::from_fn(|i| s.float(2 + i as i32, 0.0));
    let turn: [f32; 3] = std::array::from_fn(|i| s.float(5 + i as i32, 0.0).to_radians());
    let order = s.number(10).unwrap_or(2.0) as i64;
    let args = Args::new().hash(s.hash(1)).vector(place).vector(turn).float(s.float(8, 50.0)).flag(s.flag(9)).integer(order);
    s.give_number(f64::from(s.call(CAMERA_NEW_WITH, args, 1)?[0] as i32))
}
/// La caméra de script qui rend l'image, quelle que soit sa ressource ; −1 : celle du jeu.
fn rendering_cam(s: &Stack) -> Returned {
    s.give_number(s.host().and_then(|h| h.rendering_cam()).unwrap_or(-1).into())
}
/// À rappeler à chaque image : la cible bouge.
fn point_cam_at_bone(s: &Stack) -> Returned {
    let bone = s.call(BONE_COORDS, Args::new().entity(s.entity(2)?).integer(s.integer(3)).vector(s.vector(4)), 2)?;
    s.call(CAMERA_LOOK_AT, Args::new().integer(s.integer(1)).vector(vector(bone)), 0)?;
    done()
}
fn scene_start(s: &Stack) -> Returned {
    let [at, way] = [1, 4].map(|first| std::array::from_fn(|i| s.float(first + i as i32, 0.0)));
    let args = Args::new().vector(at).vector(way).float(s.float(7, 0.0)).integer(s.integer(8));
    s.give_bool(flag(s.call(SCENE_START, args, 1)?))
}
fn scene_start_sphere(s: &Stack) -> Returned {
    let after = if s.vector3(1).is_some() { 2 } else { 4 };
    let args = Args::new().vector(s.vector(1)).float(s.float(after, 0.0)).integer(s.integer(after + 1));
    s.give_bool(flag(s.call(SCENE_START_SPHERE, args, 1)?))
}
fn scene_stop(s: &Stack) -> Returned {
    s.call(SCENE_STOP, Args::new(), 0)?;
    done()
}
fn scene_loaded(s: &Stack) -> Returned {
    s.give_bool(flag(s.call(SCENE_LOADED, Args::new(), 1)?))
}

// --- Les gestes.

/// Les drapeaux traduits : 1 en boucle, 16 haut du corps, 32 par-dessus la marche (48 et 49, les plus courants, donnent les deux). Les autres sont
/// ignorés. Le dictionnaire doit être chargé (RequestAnimDict).
fn play_anim(s: &Stack) -> Returned {
    let (ped, dict) = (s.entity(1)?, s.hash(2));
    if !flag(s.call(DICT_LOADED, Args::new().hash(dict), 1)?) {
        return done();
    }
    let fade = |at: i32| {
        let speed = s.float(at, 8.0).abs();
        if speed >= 1000.0 { 0.0 } else { f64::from(1.0 / speed.max(0.01)) }
    };
    let flags = s.integer(7);
    let known = s.known();
    let upper = if flags & 16 != 0 { f64::from(known.value("upper_body")?) } else { 0.0 };
    let block = known.block(
        "anim",
        &[
            ("dict", dict.into()),
            ("clip", s.hash(3).into()),
            ("phase", s.float(8, 0.0).into()),
            ("part", upper),
            ("blend_in", fade(4)),
            ("blend_out", fade(5)),
            ("duration", s.number(6).unwrap_or(-1.0).floor()),
            ("loop", f64::from(u8::from(flags & 1 != 0))),
            ("layer", f64::from(u8::from(flags & 32 != 0))),
        ],
    )?;
    s.call_object(PLAY_ANIM, Args::new().entity(ped), &block)?;
    done()
}
fn request_clip_set(s: &Stack) -> Returned {
    s.call(CLIP_SET_REQUEST, Args::new().hash(s.hash(1)), 0)?;
    done()
}
fn clip_set_loaded(s: &Stack) -> Returned {
    s.give_bool(flag(s.call(CLIP_SET_LOADED, Args::new().hash(s.hash(1)), 1)?))
}
fn remove_clip_set(s: &Stack) -> Returned {
    s.call(CLIP_SET_REMOVE, Args::new().hash(s.hash(1)), 0)?;
    done()
}
fn start_scenario(s: &Stack) -> Returned {
    let args = Args::new().entity(s.entity(1)?).hash(s.hash(2)).integer(s.integer(3)).flag(s.flag(4)).integer(0).float(-1.0).flag(false);
    s.call(SCENARIO, args, 0)?;
    done()
}
fn in_scenario(s: &Stack) -> Returned {
    s.give_bool(flag(s.call(IN_SCENARIO, Args::new().entity(s.entity(1)?).hash(s.hash(2)), 1)?))
}
fn scenario_group(s: &Stack) -> Returned {
    s.call(SCENARIO_GROUP, Args::new().hash(s.hash(1)).flag(s.flag(2)), 0)?;
    done()
}
/// En secondes ; 0 si le dictionnaire n'est pas chargé.
fn anim_duration(s: &Stack) -> Returned {
    s.give_number(s.host().and_then(|h| h.anim_duration(s.hash(1), s.hash(2))).unwrap_or(0.0).into())
}

// --- Les personnages.

fn total_armour(s: &Stack, ped: Entity) -> Result<f32, String> {
    s.call(ARMOUR, Args::new().entity(ped), 1).map(float)
}
fn get_armour(s: &Stack) -> Returned {
    s.give_number((total_armour(s, s.entity(1)?)? + 0.01).floor().into())
}
/// Ce que chaque zone peut porter ; l'armure du jeu en a six.
fn armour_zones(s: &Stack, ped: Entity) -> Result<[f32; 6], String> {
    let mut most = [0.0; 6];
    for (zone, most) in most.iter_mut().enumerate() {
        *most = float(s.call(ARMOUR_MAX, Args::new().entity(ped).integer(zone as i64), 1)?).max(0.0);
    }
    Ok(most)
}
/// Chaque zone reçoit la même part. Sans gilet, celui du joueur par défaut.
fn wear_armour(s: &Stack, ped: Entity, amount: f32) -> Returned {
    let mut zones = armour_zones(s, ped)?;
    if amount > 0.0 && zones.iter().sum::<f32>() == 0.0 {
        s.call(ARMOUR_PROFILE, Args::new().entity(ped).hash(s.known().value("armour_profile")?), 0)?;
        zones = armour_zones(s, ped)?;
    }
    let total: f32 = zones.iter().sum();
    let part = if total > 0.0 { (amount / total).clamp(0.0, 1.0) } else { 0.0 };
    for (zone, most) in zones.into_iter().enumerate().filter(|z| z.1 > 0.0) {
        s.call(ARMOUR_SET, Args::new().entity(ped).float(most * part).integer(zone as i64), 0)?;
    }
    done()
}
fn set_armour(s: &Stack) -> Returned {
    wear_armour(s, s.entity(1)?, s.float(2, 0.0))
}
fn add_armour(s: &Stack) -> Returned {
    let ped = s.entity(1)?;
    wear_armour(s, ped, total_armour(s, ped)? + s.float(2, 0.0))
}
/// Les genres du jeu précédent : 2 un joueur, 4 un homme, 5 une femme, 6 un policier, 28 un animal.
fn ped_type(s: &Stack) -> Returned {
    let ped = s.entity(1)?;
    let kind = if asks(s, IS_PLAYER, ped)? {
        2
    } else if !asks(s, IS_HUMAN, ped)? {
        28
    } else if asks(s, IS_COP, ped)? {
        6
    } else if asks(s, IS_MALE, ped)? {
        4
    } else {
        5
    };
    s.give_number(kind.into())
}
fn set_player_invincible(s: &Stack) -> Returned {
    let ped = ped_of_player(s)?;
    if ped != NONE {
        s.call(INVINCIBLE, Args::new().entity(ped).flag(s.flag(2)), 0)?;
    }
    done()
}
fn is_player_invincible(s: &Stack) -> Returned {
    let ped = ped_of_player(s)?;
    s.give_bool(ped != NONE && !asks(s, CAN_BE_DAMAGED, ped)?)
}
/// Il tombe `duration` ms au moins ; les derniers arguments du jeu précédent sont sans effet.
fn ragdoll(s: &Stack) -> Returned {
    let low = s.number(2).unwrap_or(1000.0).floor();
    let block = s.known().block("ragdoll", &[("shortest", low), ("longest", s.number(3).unwrap_or(low).floor())])?;
    s.give_bool(flag(s.call_lent(RAGDOLL, Args::new().entity(s.entity(1)?), &block)?))
}
/// L'allure, le délai en ms, le cap d'arrivée en degrés (40000 : n'importe lequel).
fn go_straight(s: &Stack) -> Returned {
    let after = if s.vector3(2).is_some() { 3 } else { 5 };
    let ([x, y, z], heading) = (s.vector(2).map(f64::from), s.float(after + 2, 40_000.0));
    let block = s.known().block(
        "walk",
        &[
            ("x", x),
            ("y", y),
            ("z", z),
            ("speed", s.float(after, 1.0).into()),
            ("timeout", s.number(after + 1).unwrap_or(-1.0).floor()),
            ("slide", s.float(after + 3, 0.5).into()),
            ("heading", if heading < 40_000.0 { heading.to_radians() } else { heading }.into()),
        ],
    )?;
    s.call_own(WALK, Args::new().entity(s.entity(1)?).bytes(&block), 0)?;
    done()
}

// --- Les armes et leurs munitions.

fn unarmed(s: &Stack, ped: Entity) -> Result<u32, String> {
    s.call(UNARMED, Args::new().entity(ped), 1).map(|r| r[0] as u32)
}
fn weapon_in_hand(s: &Stack) -> Returned {
    let ped = s.entity(1)?;
    let (found, weapon) = s.call_out(WEAPON_IN_HAND, Args::new().entity(ped), Args::new().integer(0).flag(false))?;
    let weapon = if found { weapon[0] as u32 } else { unarmed(s, ped)? };
    s.give_number(f64::from(weapon as i32))
}
fn ammo_kind(s: &Stack, ped: Entity) -> Result<u32, String> {
    s.call(AMMO_KIND, Args::new().entity(ped).hash(s.hash(2)), 1).map(|r| r[0] as u32)
}
fn ammo_of(s: &Stack, ped: Entity, kind: u32) -> Result<i64, String> {
    s.call(AMMO, Args::new().entity(ped).hash(kind), 1).map(|r| i64::from(r[0] as i32))
}
/// Le jeu n'ajoute que sous le motif SET_AMOUNT et ne retire que sous USED, DROPPED ou GIVEN ; sous un autre, il ne fait rien.
fn put_ammo(s: &Stack, ped: Entity, kind: u32, amount: i64) -> Returned {
    let why = if amount < ammo_of(s, ped, kind)? { "USED" } else { "SET_AMOUNT" };
    s.call(AMMO_SET, Args::new().entity(ped).hash(kind).integer(amount).name(why), 0)?;
    done()
}
fn set_ammo(s: &Stack) -> Returned {
    let ped = s.entity(1)?;
    let kind = ammo_kind(s, ped)?;
    if kind == 0 { done() } else { put_ammo(s, ped, kind, s.integer(3)) }
}
fn get_ammo(s: &Stack) -> Returned {
    let ped = s.entity(1)?;
    let kind = ammo_kind(s, ped)?;
    s.give_number(if kind == 0 { 0.0 } else { ammo_of(s, ped, kind)? as f64 })
}
fn add_ammo(s: &Stack) -> Returned {
    let ped = s.entity(1)?;
    let kind = ammo_kind(s, ped)?;
    if kind == 0 { done() } else { put_ammo(s, ped, kind, ammo_of(s, ped, kind)? + s.integer(3)) }
}
/// Les armes que porte un personnage, à la main ou rangées : chacune est un objet de son inventaire, un arbre à parcourir. `wanted` : celle-là seule.
fn remove_weapons(s: &Stack, wanted: Option<u32>) -> Returned {
    const OBJECTS_MAX: usize = 4096;
    let ped = s.entity(1)?;
    let inventory = i64::from(s.call(INVENTORY, Args::new().entity(ped), 1)?[0] as i32);
    if inventory == -1 {
        return done();
    }
    let known = s.known();
    let [kind_at, children_at] = [known.value("item_hash")? as usize, known.value("item_children")? as usize];
    let word = |record: &[u8], at: usize| record.get(at..at + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let bare = unarmed(s, ped)?;
    let root = s.call_for(INVENTORY_ROOT, Args::new().integer(inventory), None, None, false)?.1[0];
    let (mut seen, mut queue, mut found) = (HashSet::from([root]), vec![root], Vec::new());
    while let Some(parent) = queue.pop().filter(|_| seen.len() < OBJECTS_MAX) {
        let (there, record) = s.call_for(ITEM, Args::new().integer(inventory), Some(parent), None, true)?;
        let children = if there { word(bytes_of(&record), children_at) } else { 0 };
        for child in 0..children.min(OBJECTS_MAX as u32) {
            let (there, record) = s.call_for(ITEM_CHILD, Args::new().integer(inventory), Some(parent), Some(child.into()), true)?;
            if !there || !seen.insert(record[0]) {
                continue;
            }
            queue.push(record[0]);
            let kind = word(bytes_of(&record), kind_at);
            let good = kind != bare && wanted.is_none_or(|w| w == kind) && flag(s.call(WEAPON_VALID, Args::new().hash(kind), 1)?);
            if good {
                found.push(record[0]);
            }
        }
    }
    let why = known.value("remove_reason")?;
    for guid in found {
        s.call_guid(ITEM_REMOVE, Args::new().entity(ped), guid, why)?;
    }
    done()
}
fn bytes_of(record: &[u128; 8]) -> &[u8] {
    // SAFETY : huit mots de seize octets, lus comme cent vingt-huit octets.
    unsafe { std::slice::from_raw_parts(record.as_ptr().cast(), size_of_val(record)) }
}
fn remove_weapon(s: &Stack) -> Returned {
    remove_weapons(s, Some(s.hash(2)))
}
fn remove_all_weapons(s: &Stack) -> Returned {
    remove_weapons(s, None)
}
fn can_switch_weapon(s: &Stack) -> Returned {
    s.call(WEAPON_SWITCH, Args::new().entity(s.entity(1)?).flag(s.flag(2)), 0)?;
    done()
}
fn set_wanted_level(s: &Stack) -> Returned {
    let ped = ped_of_player(s)?;
    if ped != NONE {
        s.call(WANTED, Args::new().entity(ped).integer(s.integer(2)), 0)?;
    }
    done()
}

// --- Les véhicules.

fn get_vehicle(s: &Stack) -> Returned {
    s.give_entity(vehicle_of(s, s.entity(1)?)?)
}
fn get_vehicle_entering(s: &Stack) -> Returned {
    s.give_entity(s.call(ENTERING, Args::new().entity(s.entity(1)?).flag(false), 2)?)
}
fn leave_vehicle(s: &Stack) -> Returned {
    s.call(LEAVE_VEHICLE, Args::new().entity(s.entity(1)?).integer(0).integer(s.integer(3)), 0)?;
    done()
}
fn move_with_vehicle(s: &Stack) -> Returned {
    let ped = s.entity(1)?;
    let vehicle = vehicle_of(s, ped)?;
    let moved = if vehicle == NONE { ped } else { vehicle };
    s.call(COORDS_SET, Args::new().entity(moved).vector(s.vector(2)).flag(false).flag(true).flag(true).flag(false).float(-1.0), 0)?;
    done()
}
fn door_damaged(s: &Stack) -> Returned {
    s.give_bool(flag(s.call(DOOR_BROKEN, Args::new().entity(s.entity(1)?).integer(s.integer(2)), 1)?))
}
fn any_vehicle_near(s: &Stack) -> Returned {
    let (at, radius) = (s.vector(1), s.float(if s.vector3(1).is_some() { 2 } else { 4 }, 0.0));
    for vehicle in s.host().map(|h| h.entity_pool(true)).unwrap_or_default() {
        let place = vector(s.call(COORDS, Args::new().entity(vehicle).flag(true), 2)?);
        if (0..3).map(|i| (place[i] - at[i]).powi(2)).sum::<f32>() <= radius * radius {
            return s.give_bool(true);
        }
    }
    s.give_bool(false)
}

/// Un véhicule du catalogue, par son empreinte.
fn model(hash: u32) -> Option<&'static models::Model> {
    static VEHICLES: OnceLock<HashMap<u32, &'static models::Model>> = OnceLock::new();
    VEHICLES.get_or_init(|| models::list(models::Kind::Vehicles).iter().map(|m| (m.hash, m)).collect()).get(&hash).copied()
}
fn model_of(s: &Stack, e: Entity) -> Result<Option<&'static models::Model>, String> {
    let code = s.call(MODEL, Args::new().entity(e), 1)?[0];
    Ok(s.host().and_then(|h| h.model_hash(code)).and_then(model))
}
/// Un nom déjà lisible : GetLabelText le rend tel quel.
fn display_name(s: &Stack) -> Returned {
    s.give_text(model(s.hash(1)).map_or("CARNOTFOUND", |m| if m.label.is_empty() { m.name } else { m.label }))
}
/// Les classes du jeu précédent que le catalogue distingue ; une voiture est « berline » (1).
fn class_of(m: Option<&models::Model>) -> u8 {
    match m.map_or("", |m| m.category) {
        "moto" | "scooter" => 8,
        "quad" => 9,
        "engin de chantier" | "engin industriel" => 10,
        "utilitaire" | "remorque" | "engin agricole" => 11,
        "fourgon" | "fourgon blindé" | "transport blindé" => 12,
        "vélo" | "trottinette électrique" => 13,
        "bateau" | "moto nautique" | "flotteur" => 14,
        "hélicoptère" => 15,
        "avion" | "aéronef" => 16,
        "bus" => 17,
        "ambulance" => 18,
        "véhicule militaire" | "char" => 19,
        "camion" => 20,
        "train" => 21,
        _ => 1,
    }
}
fn class_from_name(s: &Stack) -> Returned {
    s.give_number(class_of(model(s.hash(1))).into())
}
fn vehicle_class(s: &Stack) -> Returned {
    let found = model_of(s, s.entity(1)?)?;
    s.give_number(class_of(found).into())
}
fn rides(s: &Stack, category: &str) -> Returned {
    let vehicle = vehicle_of(s, s.entity(1)?)?;
    s.give_bool(vehicle != NONE && model_of(s, vehicle)?.is_some_and(|m| m.category == category))
}
fn in_plane(s: &Stack) -> Returned {
    rides(s, "avion")
}
fn in_heli(s: &Stack) -> Returned {
    rides(s, "hélicoptère")
}
fn in_boat(s: &Stack) -> Returned {
    let vehicle = vehicle_of(s, s.entity(1)?)?;
    if vehicle == NONE {
        return s.give_bool(false);
    }
    let code = s.call(MODEL, Args::new().entity(vehicle), 1)?[0];
    s.give_bool(flag(s.call(IS_BOAT, Args::new().wide(code), 1)?))
}
/// De 0 (propre) à 1, comme SetVehicleDirtLevel dans le jeu.
fn dirt_level(s: &Stack) -> Returned {
    let vehicle = s.entity(1)?;
    s.give_number(s.host().and_then(|h| h.vehicle_dirt(vehicle)).unwrap_or(0.0).into())
}
fn wash_decals(s: &Stack) -> Returned {
    s.call(DECALS_REMOVE, Args::new().entity(s.entity(1)?), 0)?;
    done()
}

// --- Les entités, le réseau et les calculs.

fn flat_forward(s: &Stack) -> Result<[f32; 2], String> {
    let [x, y, _] = vector(s.call(FORWARD, Args::new().entity(s.entity(1)?), 2)?);
    let long = x.hypot(y);
    Ok(if long > 1e-6 { [x / long, y / long] } else { [0.0; 2] })
}
fn forward_x(s: &Stack) -> Returned {
    s.give_number(flat_forward(s)?[0].into())
}
fn forward_y(s: &Stack) -> Returned {
    s.give_number(flat_forward(s)?[1].into())
}
/// L'avant, la droite, le haut, la position.
fn matrix(s: &Stack) -> Returned {
    let entity = s.entity(1)?;
    let at = vector(s.call(COORDS, Args::new().entity(entity).flag(true), 2)?);
    let forward = vector(s.call(FORWARD, Args::new().entity(entity), 2)?);
    let side = vector(s.call(OFFSET, Args::new().entity(entity).vector([1.0, 0.0, 0.0]), 2)?);
    let right: [f32; 3] = std::array::from_fn(|i| side[i] - at[i]);
    let up = [right[1] * forward[2] - right[2] * forward[1], right[2] * forward[0] - right[0] * forward[2], right[0] * forward[1] - right[1] * forward[0]];
    for v in [forward, right, up, at] {
        s.give_vector(v)?;
    }
    Ok(Some(4))
}
/// Le jeu peut retirer l'entité quand personne ne la voit plus.
fn release_entity(s: &Stack) -> Returned {
    let entity = s.entity(1)?;
    if asks(s, IS_PED, entity)? {
        s.call_ref(PED_RELEASE, entity)?;
    } else if asks(s, IS_VEHICLE, entity)? {
        s.call_ref(VEHICLE_RELEASE, entity)?;
    }
    done()
}
fn networked(s: &Stack) -> Returned {
    let entity = s.entity(1).unwrap_or(NONE);
    s.give_bool(entity != NONE && s.host().is_some_and(|h| h.entity_exists(entity) && h.network_id(entity).is_some_and(|id| id != 0)))
}
/// Le jeu qui simule une entité ne change pas sur demande : il suit le conducteur et le joueur le plus proche. Côté serveur, les natives sur une
/// entité vont au bon jeu toutes seules.
fn controls_entity(s: &Stack) -> Returned {
    let entity = s.entity(1).unwrap_or(NONE);
    s.give_bool(entity != NONE && s.host().is_some_and(|h| h.entity_exists(entity) && h.simulates(entity)))
}
/// Un numéro qu'aucune native n'a rendu : faux, sans erreur.
fn entity_exists(s: &Stack) -> Returned {
    if s.entity(1).is_err() { s.give_bool(false) } else { Ok(None) }
}
/// Sans effet ici : Macca partage déjà les entités, et la session est toujours prête.
fn nothing(_: &Stack) -> Returned {
    done()
}
fn always(s: &Stack) -> Returned {
    s.give_bool(true)
}
fn never(s: &Stack) -> Returned {
    s.give_bool(false)
}
fn distance(s: &Stack) -> Returned {
    // Deux vecteurs, ou six nombres ; puis : compter la hauteur.
    let second = if s.vector3(1).is_some() { 2 } else { 4 };
    let (a, b) = (s.vector(1), s.vector(second));
    let tall = if s.flag(second + if s.vector3(second).is_some() { 1 } else { 3 }) { b[2] - a[2] } else { 0.0 };
    s.give_number(f64::from((b[0] - a[0]).hypot(b[1] - a[1]).hypot(tall)))
}
/// En degrés.
fn sine(s: &Stack) -> Returned {
    s.give_number(s.number(1).unwrap_or(0.0).to_radians().sin())
}
fn cosine(s: &Stack) -> Returned {
    s.give_number(s.number(1).unwrap_or(0.0).to_radians().cos())
}
fn round(s: &Stack) -> Returned {
    s.give_number((s.number(1).unwrap_or(0.0) + 0.5).floor())
}
fn unix_time(s: &Stack) -> Returned {
    s.give_number(f64::from(s.call(UNIX_TIME, Args::new(), 1)?[0] as u32))
}

/// Les fonctions, par leur nom ; l'outil des fiches et les essais lisent cette table.
pub(super) const FUNCTIONS: &[(&str, Direct)] = &[
    ("AddBlipForCoord", add_blip),
    ("AddBlipForEntity", add_blip_for_entity),
    ("AddBlipForRadius", add_blip_for_radius),
    ("GetBlipInfoIdCoord", blip_coords),
    ("GetFirstBlipInfoId", first_blip),
    ("GetNextBlipInfoId", zero),
    ("GetWaypointBlipEnumId", waypoint_sprite),
    ("SetBlipColour", set_blip_colour),
    ("GetBlipColour", get_blip_colour),
    ("SetBlipAlpha", set_blip_alpha),
    ("GetBlipAlpha", get_blip_alpha),
    ("SetBlipDisplay", set_blip_display),
    ("SetBlipAsShortRange", set_blip_short_range),
    ("HideHudAndRadarThisFrame", hide_hud),
    ("DisplayHud", display_hud),
    ("HideHelpTextThisFrame", hide_help),
    ("SetPlayerControl", set_player_control),
    ("SetControlNormal", set_control_value),
    ("CreateCam", create_cam),
    ("CreateCamWithParams", create_cam_with),
    ("GetRenderingCam", rendering_cam),
    ("PointCamAtPedBone", point_cam_at_bone),
    ("NewLoadSceneStart", scene_start),
    ("NewLoadSceneStartSphere", scene_start_sphere),
    ("NewLoadSceneStop", scene_stop),
    ("IsNewLoadSceneLoaded", scene_loaded),
    ("TaskPlayAnim", play_anim),
    ("RequestAnimSet", request_clip_set),
    ("HasAnimSetLoaded", clip_set_loaded),
    ("RemoveAnimSet", remove_clip_set),
    ("TaskStartScenarioInPlace", start_scenario),
    ("IsPedUsingScenario", in_scenario),
    ("SetScenarioGroupEnabled", scenario_group),
    ("GetAnimDuration", anim_duration),
    ("GetPedArmour", get_armour),
    ("SetPedArmour", set_armour),
    ("AddArmourToPed", add_armour),
    ("GetPedType", ped_type),
    ("SetPlayerInvincible", set_player_invincible),
    ("GetPlayerInvincible", is_player_invincible),
    ("SetPedToRagdoll", ragdoll),
    ("TaskGoStraightToCoord", go_straight),
    ("GetSelectedPedWeapon", weapon_in_hand),
    ("SetPedAmmo", set_ammo),
    ("GetAmmoInPedWeapon", get_ammo),
    ("AddAmmoToPed", add_ammo),
    ("RemoveWeaponFromPed", remove_weapon),
    ("RemoveAllPedWeapons", remove_all_weapons),
    ("SetPedCanSwitchWeapon", can_switch_weapon),
    ("SetPlayerWantedLevel", set_wanted_level),
    ("GetVehiclePedIsIn", get_vehicle),
    ("GetVehiclePedIsTryingToEnter", get_vehicle_entering),
    ("TaskLeaveVehicle", leave_vehicle),
    ("SetPedCoordsKeepVehicle", move_with_vehicle),
    ("IsVehicleDoorDamaged", door_damaged),
    ("IsAnyVehicleNearPoint", any_vehicle_near),
    ("GetDisplayNameFromVehicleModel", display_name),
    ("GetVehicleClassFromName", class_from_name),
    ("GetVehicleClass", vehicle_class),
    ("IsPedInAnyPlane", in_plane),
    ("IsPedInAnyHeli", in_heli),
    ("IsPedInAnyBoat", in_boat),
    ("GetVehicleDirtLevel", dirt_level),
    ("WashDecalsFromVehicle", wash_decals),
    ("GetEntityForwardX", forward_x),
    ("GetEntityForwardY", forward_y),
    ("GetEntityMatrix", matrix),
    ("SetEntityAsNoLongerNeeded", release_entity),
    ("NetworkGetEntityIsNetworked", networked),
    ("NetworkHasControlOfEntity", controls_entity),
    ("NetworkRequestControlOfEntity", controls_entity),
    ("SetNetworkIdCanMigrate", nothing),
    ("SetNetworkIdExistsOnAllMachines", nothing),
    ("SetNetworkIdSyncToPlayer", nothing),
    ("NetworkRegisterEntityAsNetworked", nothing),
    ("NetworkIsSessionStarted", always),
    ("IsNetworkLoadingScene", never),
    ("GetDistanceBetweenCoords", distance),
    ("Sin", sine),
    ("Cos", cosine),
    ("Round", round),
    ("GetCloudTimeAsInt", unix_time),
];

/// Les natives du jeu que celles-ci complètent : sans réponse d'ici, la native répond.
pub(super) const OVER: &[(&str, Direct)] = &[("DoesBlipExist", blip_exists), ("GetBlipCoords", blip_coords), ("DoesEntityExist", entity_exists)];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_is_filled_by_the_names_of_its_fields() {
        let known = Known::read("value\tarmour_profile\t0x11223344\nblip_view\t3\t0xaabbccdd\nblock\twalk\t16 =0x10:I4:0 x:f:4 wait:i4:8\n");
        assert_eq!((known.value("armour_profile"), known.views.get(&3).copied()), (Ok(0x1122_3344), Some(0xaabb_ccdd)));
        let words: Vec<u32> = known.block("walk", &[("x", 1.5), ("wait", -1.0)]).unwrap().chunks(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
        assert_eq!(words, [0x10, 1.5f32.to_bits(), u32::MAX, 0]);
        assert!(known.block("anim", &[]).is_err_and(|e| e.contains("does not know its shape")));
    }
}
