//! Le miroir du joueur (`MACCA_PUPPET_MIRROR=<ms>`) : une marionnette à côté de lui le suit avec ce retard, par la même chaîne
//! que le réseau (pose, arme, visée, recharge, coups). `MACCA_PUPPET_MIRROR_OUT=<fichier>` : les deux relevés à chaque
//! passage, pour comparer ce que le joueur fait et ce que les autres en voient.
//! `MACCA_PUPPET_MIRROR_ARMS=<fichier.tsv>` : écarts des deux bras avec la première copie, à pied.

use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use super::driver::{self, Pose, flat_distance, interpolate};
use super::game::{self, Ref};
use super::puppet::Puppet;
use super::skeleton::{self, Film};
use super::{body, gaze, cost, look, melee, recorder};
use crate::tasks;

struct Mirror {
    poses: VecDeque<Pose>,
    /// Celles de mon corps ; la première marionnette les reçoit, pas la seconde.
    bodies: Arc<Mutex<Film>>,
    report_ms: u64,
    start: Instant,
    delay_ms: u64,
    /// Une, ou deux avec `MACCA_PUPPET_MIRROR_PAIR=1` : la seconde sans l'élan (à changer selon l'essai).
    pair: bool,
    puppets: Vec<Puppet>,
    out: Option<BufWriter<File>>,
    start_place: StartPlace,
    /// L'écart de hauteur du sol sous chaque marionnette.
    rise: [f32; 2],
    last_shot: Option<u32>,
    shoot_until_ms: u64,
    reloading: bool,
    /// Mon échelle et mon parachute, dits à elle.
    air: super::air::Teller,
    phone: super::phone::Teller,
    clip: super::clips::Teller,
    /// `MACCA_PUPPET_MIRROR_CLIPS=1` : un script me fait jouer des animations ; la dernière donnée.
    clips: bool,
    played: u64,
    strike: Option<(u64, u32)>,
    weapon_ms: u64,
    /// Mon arme et la sienne, telles qu'elles sont montées.
    build: Option<macca_sync::WeaponBuild>,
    her_build: Option<macca_sync::WeaponBuild>,
    /// `MACCA_PUPPET_MIRROR_AT=<x;y>` : où elle marche par rapport à moi (OFFSET sinon) ; `<droite;devant;vue>` : vu de la caméra au
    /// départ, pour la prendre en photo.
    offset: [f32; 3],
    in_view: bool,
    /// `MACCA_PUPPET_MIRROR_CAR=1` : je reste au volant, elle est assise dans une copie de ma voiture, à côté.
    car: Option<Car>,
    falls: bool,
    fall_ms: u64,
}

#[derive(Clone, Copy)]
enum Car {
    Wanted,
    Asked(u64),
    Here(Ref),
}

static MIRROR: Mutex<Option<Mirror>> = Mutex::new(None);
/// Le miroir marche à côté du joueur, hors de portée de ses coups (à 3 m, il la boxait).
const OFFSET: [f32; 3] = [6.0, 0.0, 0.0];
/// Au champ, loin de la voiture de la sauvegarde.
pub(super) const OPEN_FIELD: [f32; 3] = [-6171.6, 4735.0, 5.6];
const SHOT_HELD_MS: u64 = 150;
const WEAPON_CHECK_MS: u64 = 100;
const FALL_EVERY_MS: u64 = 17_000;
const HANDS: [&str; 2] = ["skel_l_hand", "skel_r_hand"];
/// Les animations de l'essai : des pompes (tout le corps, en boucle), une chemise essayée (le haut du corps, une fois) ; chacune
/// CLIP_MS, puis autant de repos.
const CLIP_MS: u64 = 7000;
const CLIPS: [macca_sync::Clip; 2] = [
    macca_sync::Clip { dict: 0x0295_7f12, clip: 0x44e2_1c90, phase: 0.0, speed: 0.0, rate: 1.0, filter: 0, flags: macca_sync::clip_flags::LOOP },
    macca_sync::Clip { dict: 0x6ceb_9375, clip: 0xd8a0_fb22, phase: 0.0, speed: 0.0, rate: 1.0, filter: 0x35b1_d869, flags: macca_sync::clip_flags::LAYER },
];

/// Le miroir ordinaire peut déplacer le joueur. Ne jamais l'installer en repli d'une observation.
fn observation(setting: Option<&str>, _input_script: bool) -> Result<bool, &'static str> {
    match setting.map(str::trim) {
        None | Some("" | "0") => Ok(false),
        Some("1") => Err("observation indisponible sur ce pont"),
        _ => Err("réglage d'observation inconnu"),
    }
}

#[test]
fn observing_never_falls_back_to_controlling_the_player() {
    assert_eq!(observation(None, true), Ok(false));
    assert_eq!(observation(Some("0"), false), Ok(false));
    assert!(observation(Some("1"), true).is_err());
    assert!(observation(Some("oui"), false).is_err());
    assert!(observation(Some(" 1 "), false).is_err());
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Benches {
    Regular(Option<u64>),
    Observer(u64),
    Disabled(&'static str),
}

fn select_benches(observe: Result<bool, &'static str>, delay: Option<u64>) -> Benches {
    match (observe, delay) {
        (Ok(false), _) => Benches::Regular(delay),
        (Ok(true), Some(ms)) => Benches::Observer(ms),
        (Ok(true), None) => Benches::Disabled("délai MACCA_PUPPET_MIRROR absent ou invalide"),
        (Err(reason), _) => Benches::Disabled(reason),
    }
}

#[test]
fn an_incomplete_observation_never_enables_other_benches_or_network_recording() {
    assert_eq!(select_benches(Ok(true), Some(100)), Benches::Observer(100));
    assert!(matches!(select_benches(Ok(true), None), Benches::Disabled(_)));
    assert!(matches!(select_benches(observation(Some("1"), true), Some(100)), Benches::Disabled(_)));
    assert!(matches!(select_benches(observation(Some("?"), false), None), Benches::Disabled(_)));
    for delay in [None, Some(100)] {
        assert_eq!(select_benches(Ok(false), delay), Benches::Regular(delay));
    }
}

// Les deux entrées indépendantes (installation et relevé du premier joueur du
// réseau) doivent garder la même décision pendant toute la vie du pont.
pub(super) fn benches() -> Benches {
    static MODE: std::sync::OnceLock<Benches> = std::sync::OnceLock::new();
    *MODE.get_or_init(|| {
        let setting = std::env::var_os("MACCA_PUPPET_MIRROR_OBSERVER");
        let value = setting.as_ref().map(|s| s.to_str().ok_or("réglage d'observation illisible")).transpose();
        let input = std::env::var_os("MACCA_INPUT_SCRIPT").is_some_and(|s| !s.is_empty());
        let delay = std::env::var("MACCA_PUPPET_MIRROR").ok().and_then(|v| v.trim().parse().ok());
        select_benches(value.and_then(|setting| observation(setting, input)), delay)
    })
}

pub(super) fn install(delay_ms: u64, observe: bool) {
    let source = if observe { "deux marionnettes" } else { "miroir du joueur" };
    tracing::info!(target: "macca_bridge", "marionnette : {source}, {delay_ms} ms de retard");
    let pair = std::env::var("MACCA_PUPPET_MIRROR_PAIR").is_ok_and(|v| v.trim() == "1");
    let car = std::env::var("MACCA_PUPPET_MIRROR_CAR").is_ok_and(|v| v.trim() == "1").then_some(Car::Wanted);
    let out = std::env::var("MACCA_PUPPET_MIRROR_OUT").ok().filter(|p| !observe && !p.trim().is_empty()).and_then(|p| File::create(p.trim()).ok()).map(BufWriter::new);
    *MIRROR.lock().unwrap_or_else(|e| e.into_inner()) = Some(Mirror {
        poses: VecDeque::new(),
        bodies: Default::default(),
        report_ms: 0,
        start: Instant::now(),
        delay_ms,
        pair,
        puppets: Vec::new(),
        start_place: StartPlace { ready: out.is_none() || car.is_some(), ..Default::default() },
        out,
        rise: [0.0; 2],
        last_shot: None,
        shoot_until_ms: 0,
        reloading: false,
        air: Default::default(),
        phone: Default::default(),
        clip: Default::default(),
        clips: std::env::var("MACCA_PUPPET_MIRROR_CLIPS").is_ok_and(|v| v.trim() == "1"),
        played: 0,
        strike: None,
        weapon_ms: 0,
        build: None,
        her_build: None,
        offset: std::env::var("MACCA_PUPPET_MIRROR_AT").ok().and_then(|v| {
            let n: Vec<f32> = v.split(';').filter_map(|x| x.trim().parse().ok()).collect();
            (n.len() == 2).then(|| [n[0], n[1], 0.0])
        }).unwrap_or(OFFSET),
        in_view: std::env::var("MACCA_PUPPET_MIRROR_AT").is_ok_and(|v| v.trim().ends_with("vue")),
        car,
        falls: std::env::var("MACCA_PUPPET_MIRROR_FALL").is_ok_and(|v| v.trim() == "1"),
        fall_ms: 0,
    });
    crate::script::every_turn(tick);
}

/// L'endroit dégagé où le joueur est emmené, sorti de sa voiture, avant un relevé.
#[derive(Default)]
struct StartPlace {
    moving: Option<Instant>,
    ready: bool,
    /// `MACCA_PUPPET_MIRROR_PLACE=<x;y;z>` : là plutôt qu'au champ ; `eau` : l'eau libre la plus proche du champ, cherchée une fois.
    at: Option<[f32; 3]>,
}

/// Le large : l'eau la plus loin de tout bord, à OFF_SHORE m au plus de `from`. Plus loin, hors de la carte, le jeu abîme les
/// moteurs et tue. L'eau du jeu passe sous les petites îles : l'eau « libre » la plus proche est parfois une plage.
pub(super) fn open_water(from: [f32; 3]) -> Option<[f32; 3]> {
    const OFF_SHORE: f32 = 2500.0;
    const STEP: f32 = 200.0;
    const REACH: i32 = 40;
    const SIDE: i32 = 2 * REACH + 1;
    let at = |k: i32| [from[0] + (k % SIDE - REACH) as f32 * STEP, from[1] + (k / SIDE - REACH) as f32 * STEP, from[2]];
    let height: Vec<Option<f32>> = (0..SIDE * SIDE).map(|k| game::water_height(at(k))).collect();
    // L'eau au pas du bord : une case de plus à chaque tour, celles dont tous les voisins en sont.
    let mut far = vec![0u8; height.len()];
    for round in 1..=REACH as u8 {
        let before = far.clone();
        for k in 0..SIDE * SIDE {
            let (x, y) = (k % SIDE, k / SIDE);
            let inside = height[k as usize].is_some() && x > 0 && y > 0 && x < SIDE - 1 && y < SIDE - 1;
            if inside && (-1..=1).all(|i| (-1..=1).all(|j| before[((y + j) * SIDE + x + i) as usize] >= round - 1)) {
                far[k as usize] = round;
            }
        }
    }
    let best = (0..SIDE * SIDE).filter(|&k| far[k as usize] > 0 && flat_distance(at(k), from) <= OFF_SHORE).max_by_key(|&k| far[k as usize])?;
    tracing::info!(target: "macca_bridge", "miroir : le large à {:?}, à {} m de tout bord", at(best), f32::from(far[best as usize]) * STEP);
    Some([at(best)[0], at(best)[1], height[best as usize]?])
}

impl StartPlace {
    /// À pied, au champ : le relevé peut commencer.
    fn prepare(&mut self, me: Ref) -> bool {
        if self.ready {
            return true;
        }
        if self.moving.is_some_and(|t| t.elapsed().as_secs() < 4) {
            return false;
        }
        self.moving = Some(Instant::now());
        let wanted = std::env::var("MACCA_PUPPET_MIRROR_PLACE").unwrap_or_default();
        let place = self.at.unwrap_or(OPEN_FIELD);
        match (game::vehicle_of(me), game::coords(me)) {
            (Some(_), _) => game::leave_vehicle(me),
            (None, Some(at)) if flat_distance(at, place) < 6.0 => {
                let next = match (self.at, wanted.trim()) {
                    (None, "eau") => open_water(OPEN_FIELD),
                    (None, v) => {
                        let n: Vec<f32> = v.split(';').filter_map(|x| x.trim().parse().ok()).collect();
                        (n.len() == 3).then(|| [n[0], n[1], n[2]])
                    }
                    _ => None,
                };
                match next {
                    Some(next) => {
                        self.at = Some(next);
                        game::place(me, next, 0.0);
                    }
                    None => {
                        self.ready = true;
                        game::unnoticed(me);
                    }
                }
            }
            _ => game::place(me, place, 0.0),
        }
        false
    }
}

impl Mirror {
    /// La copie de ma voiture, créée à `offset` de la mienne (sa droite, son avant) ; `None` : pas encore là.
    fn copy_of_my_car(&mut self, me: Ref) -> Option<Ref> {
        match self.car? {
            Car::Here(v) => return Some(v),
            Car::Asked(task) => match tasks::status(task) {
                Some(tasks::Status::Pending) => {}
                Some(tasks::Status::Done(v)) => {
                    game::wake_physics(v);
                    self.car = Some(Car::Here(v));
                }
                other => {
                    tracing::warn!(target: "macca_bridge", "miroir : pas de copie de ma voiture : {other:?}");
                    self.car = None;
                }
            },
            Car::Wanted => {
                let mine = game::vehicle_of(me)?;
                let (at, h) = (game::coords(mine)?, game::heading(mine)?);
                let (sin, cos) = h.sin_cos();
                let [side, ahead, _] = self.offset;
                let place = [at[0] + side * cos - ahead * sin, at[1] + side * sin + ahead * cos, at[2] + 0.3];
                self.car = Some(Car::Asked(tasks::vehicle_like(game::model(mine)?, place, h, super::vehicle_look::read(mine))));
            }
        }
        None
    }

    /// Fait jouer à mon personnage les animations de l'essai, comme le ferait un script.
    fn play_clips(&mut self, me: Ref, now_ms: u64) {
        let (turn, round) = (now_ms / CLIP_MS, now_ms / CLIP_MS / 2);
        let clip = &CLIPS[round as usize % CLIPS.len()];
        if turn == self.played {
            return;
        }
        if turn % 2 == 1 {
            self.played = turn;
            game::stop_anim(me, clip.dict, clip.clip, 0.125);
        } else if !game::anim_dict_loaded(clip.dict) {
            game::request_anim_dict(clip.dict);
        } else {
            self.played = turn;
            game::play_anim(me, clip);
            tracing::info!(target: "macca_bridge", "miroir : un script me fait jouer {:08x}/{:08x}", clip.dict, clip.clip);
        }
    }

    /// Ce que le réseau dirait d'autre que la pose : l'arme, le point visé, le tir, la recharge, un coup.
    fn tell(&mut self, me: Ref, p: &mut Pose, now_ms: u64) {
        let object = body::ped_of(me);
        let shot = object.and_then(body::last_shot);
        if game::shooting(me) || body::fired(self.last_shot, shot) {
            self.shoot_until_ms = now_ms + SHOT_HELD_MS;
        }
        self.last_shot = shot;
        if now_ms < self.shoot_until_ms {
            p.flags |= macca_sync::flags::SHOOT;
        }
        if now_ms >= self.weapon_ms + WEAPON_CHECK_MS {
            self.weapon_ms = now_ms;
            let weapon = game::held_weapon(me).unwrap_or(0);
            let build = game::weapon::read(me);
            skeleton::set_armed(0, build.is_some());
            if let Some(b) = build.filter(|b| self.build != Some(*b)) {
                tracing::info!(target: "macca_bridge", "miroir : mon arme {:#x}, lampe {}, pièces {:x?}", b.weapon, b.light, b.parts());
                self.build = build;
            }
            let hers = self.puppets.first().and_then(|p| p.entity()).and_then(game::weapon::read);
            if let Some(b) = hers.filter(|b| self.her_build != Some(*b)) {
                tracing::info!(target: "macca_bridge", "miroir : la sienne {:#x}, lampe {}, pièces {:x?}", b.weapon, b.light, b.parts());
                self.her_build = hers;
            }
            for p in &mut self.puppets {
                p.set_look(0, weapon);
                if let Some(b) = self.build {
                    p.set_build(0, b);
                }
            }
        }
        let aim = game::gameplay_camera().map(|(at, turn)| look::camera_ray(at, turn, p.position)).map(|(from, far)| game::ray_hit(from, far, me).unwrap_or(far));
        // En visée, le point sous le réticule ; sinon, où pointe mon visage, vu de sa place à elle.
        let gaze = || gaze::read(me).map(|g| [0, 1, 2].map(|i| g[i] + self.offset[i]));
        let aim = if p.flags & macca_sync::flags::AIM != 0 { aim } else { gaze() };
        self.puppets.iter_mut().for_each(|p| p.set_aim(aim));
        let reloading = game::reloading(me);
        if reloading && !self.reloading {
            self.puppets.iter_mut().for_each(|p| p.act(macca_sync::acts::RELOAD));
        }
        self.reloading = reloading;
        let free = game::vehicle_of(me).is_none();
        let ladder = free && p.flags & macca_sync::flags::CLIMB != 0 && game::on_ladder(me);
        let sky = self.air.read_sky(now_ms).then(|| if free { game::parachute_state(me) } else { None });
        if let Some(act) = self.air.tell(ladder, sky, now_ms) {
            if self.air.changed() {
                tracing::info!(target: "macca_bridge", "miroir : {}", super::air::describe(act));
            }
            self.puppets.iter_mut().for_each(|p| p.act(act));
        }
        self.clip.tell(me, now_ms, |pair| {
            tracing::info!(target: "macca_bridge", "miroir : mes animations {pair:x?}");
            self.puppets.iter_mut().for_each(|p| p.schedule_clips(now_ms as u32, pair));
            true
        });
        if let Some(act) = self.phone.tell(me, now_ms) {
            self.puppets.iter_mut().for_each(|p| p.act(act));
        }
        let strike = object.and_then(melee::given);
        if strike != self.strike
            && let (Some((_, key)), Some(target)) = (strike, game::melee_target(me))
        {
            self.puppets.iter_mut().for_each(|p| {
                p.strike(target, key, now_ms);
            });
        }
        self.strike = strike;
    }
}

/// Mes explosions et ce que je lance, refaits par elle `delay_ms` plus tard, décalés d'autant (les bancs).
pub fn throws(me: Ref, her: Option<Ref>, offset: [f32; 3], delay_ms: u64, now: u64) {
    {
        // Mes explosions, refaites `delay_ms` plus tard au nom de la marionnette, là où elle est.
        static SINCE: Mutex<(u64, VecDeque<(u64, super::blasts::Blast)>)> = Mutex::new((0, VecDeque::new()));
        let mut since = SINCE.lock().unwrap_or_else(|e| e.into_inner());
        let (new, last) = super::blasts::after(since.0);
        since.0 = last;
        let mine = body::ped_of(me);
        for b in new {
            tracing::info!(target: "macca_bridge", "miroir : explosion {b:?}, de moi : {}", Some(b.author) == mine);
            if Some(b.author) == mine {
                since.1.push_back((now + delay_ms, b));
            }
        }
        while since.1.front().is_some_and(|(due, _)| now >= *due) {
            let Some((_, b)) = since.1.pop_front() else { break };
            super::blasts::replay(her, b.kind, [0, 1, 2].map(|i| b.at[i] + offset[i]), b.power);
        }
    }
    {
        // Ce que je lance, refait par elle.
        static MINE: Mutex<(super::flights::Teller, Option<super::flights::Flight>)> =
            Mutex::new((super::flights::Teller::new(), None));
        let mut mine = MINE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(mut p) = mine.0.tell(me, game::shooting(me), now) {
            p.at = [0, 1, 2].map(|i| p.at[i] + offset[i]);
            tracing::info!(target: "macca_bridge", "miroir : en vol {:x} en {:.2?}", p.model, p.at);
            if p.model != 0 && mine.1.is_none() {
                mine.1 = Some(super::flights::Flight::new(p.model));
            }
            if let Some(f) = mine.1.as_mut() {
                f.arrived(now, p);
            }
        }
        if mine.1.as_mut().is_some_and(|f| !f.update(now.saturating_sub(delay_ms))) {
            mine.1 = None;
        }
    }
}

type Carried = Vec<(macca_sync::HeldItem, macca_sync::WeaponBuild)>;

/// Ce que porte quelqu'un, pour le journal.
fn told(all: &Carried) -> String {
    let one = |(i, b): &(macca_sync::HeldItem, macca_sync::WeaponBuild)| match b.weapon {
        0 => format!("{:#x} sur {:#x}", i.model, i.bone),
        w => format!("l'arme {w:#x} ({} pièces) sur {:#x}", b.parts().len(), i.bone),
    };
    all.iter().map(one).collect::<Vec<_>>().join(", ")
}

fn arm_step_ms() -> u64 {
    static STEP_MS: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *STEP_MS.get_or_init(|| std::env::var("MACCA_ARM_STEP").ok().and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(25) * 1000)
}

/// `MACCA_ARM_PARTS=<empreintes;…>` : les pièces de l'arme de `MACCA_ARM_ME`, en hexadécimal ; une seconde liste après une barre la remplace
/// `MACCA_ARM_STEP` secondes plus tard (25). `MACCA_ARM_LIST=1` : les pièces qui vont dessus au journal. `MACCA_ARM_LIGHT=1` : sa lampe allumée et éteinte toutes les 8 s.
fn arm_parts(me: Ref, weapon: u32, now: u64) -> Option<macca_sync::WeaponBuild> {
    static LISTS: std::sync::OnceLock<Vec<Vec<u32>>> = std::sync::OnceLock::new();
    static STATE: Mutex<(u64, usize, u64, bool)> = Mutex::new((0, 0, 0, false));
    let lists = LISTS.get_or_init(|| {
        let all = std::env::var("MACCA_ARM_PARTS").unwrap_or_default();
        all.split('|').map(|l| l.split(';').filter_map(|p| u32::from_str_radix(p.trim(), 16).ok()).collect()).filter(|l: &Vec<u32>| !l.is_empty()).collect()
    });
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if s.0 == 0 {
        (s.0, s.2) = (now, now + 8000);
    }
    let at = ((now - s.0) / arm_step_ms()) as usize;
    if at != s.1 && at < lists.len() {
        s.1 = at;
        if let Some(guid) = game::weapon_guid(me) {
            tracing::info!(target: "macca_bridge", "miroir : mes pièces changent");
            game::remove_weapon(me, &guid);
        }
    }
    if std::env::var_os("MACCA_ARM_LIGHT").is_some()
        && now >= s.2
        && let Some(w) = game::weapon_in_hand(me, 0)
    {
        (s.2, s.3) = (now + 8000, !s.3);
        game::set_weapon_light(w, s.3);
    }
    lists.get(s.1).map(|parts| macca_sync::WeaponBuild::new(weapon, parts))
}

/// `MACCA_ARM_ME=<weaponspec_… ou 0x…>` : cette arme, donnée et prise en main 5 s après le départ ; redonnée si elle me quitte.
/// Plusieurs séparées par `|` : l'une après l'autre, toutes les `MACCA_ARM_STEP` secondes.
pub fn arm_me(me: Ref, now: u64) {
    static WEAPONS: std::sync::OnceLock<Vec<u32>> = std::sync::OnceLock::new();
    static START: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    static STEP: Mutex<(u64, Option<u64>)> = Mutex::new((0, None));
    let hash = |v: &str| v.strip_prefix("0x").and_then(|h| u32::from_str_radix(h, 16).ok()).unwrap_or_else(|| super::joaat(v));
    let weapons = WEAPONS.get_or_init(|| std::env::var("MACCA_ARM_ME").unwrap_or_default().split('|').map(str::trim).filter(|v| !v.is_empty()).map(hash).collect());
    let turn = (now - START.get_or_init(|| now)) / arm_step_ms();
    let Some(&weapon) = weapons.get((turn as usize).min(weapons.len().saturating_sub(1))) else { return };
    let mut step = STEP.lock().unwrap_or_else(|e| e.into_inner());
    if step.0 == 0 {
        step.0 = now + 5000;
    }
    if now < step.0 {
        return;
    }
    step.0 = now + 2000;
    if let Some(task) = step.1.take() {
        tracing::info!(target: "macca_bridge", "miroir : mon arme {weapon:#x} : {:?}", tasks::status(task));
    }
    // `MACCA_ARM_HOLD=0` : seulement donnée, à choisir soi-même dans la roue.
    static HOLD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let hold = *HOLD.get_or_init(|| !std::env::var("MACCA_ARM_HOLD").is_ok_and(|v| v.trim() == "0"));
    let build = arm_parts(me, weapon, now);
    if !game::has_weapon(me, weapon) {
        step.1 = Some(build.map_or_else(|| tasks::weapon(me, weapon), |b| tasks::weapon_like(me, b)));
    } else if hold && game::held_weapon(me) != Some(weapon) {
        game::equip_weapon(me, weapon, true);
    }
}

/// `MACCA_PUPPET_MIRROR_HOLD=<objet>` : un objet dans ma main droite, 10 s sur 20, pour voir s'il vient aussi dans la sienne.
fn hold_something(me: Ref, now: u64) {
    enum Step {
        Nothing,
        Creating(u64),
        Here(Ref, u64),
    }
    static MODEL: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    static STEP: Mutex<(Step, u64)> = Mutex::new((Step::Nothing, 0));
    let Some(model) = *MODEL.get_or_init(|| std::env::var("MACCA_PUPPET_MIRROR_HOLD").ok().map(|v| super::joaat(v.trim()))) else { return };
    let mut guard = STEP.lock().unwrap_or_else(|e| e.into_inner());
    let (step, since) = &mut *guard;
    match *step {
        Step::Nothing if now >= *since + 10_000 => match crate::models::status(model) {
            crate::models::Status::Nothing => crate::models::ask(model),
            crate::models::Status::Loaded if super::may_create() => {
                if let (Ok(m), Some(at)) = (crate::models::resolve(model), game::coords(me)) {
                    *step = Step::Creating(tasks::object(m.id, at));
                }
            }
            crate::models::Status::Failure(e) => tracing::warn!(target: "macca_bridge", "miroir : objet {model:#x} : {e:?}"),
            _ => {}
        },
        Step::Nothing => {}
        Step::Creating(task) => match tasks::status(task) {
            Some(tasks::Status::Pending) => {}
            Some(tasks::Status::Done(o)) => {
                let bone = game::bone_index(me, super::joaat("skel_r_hand")).map_or(-1, |b| b as i32);
                game::attach(o, me, bone, [0.10, 0.03, -0.02], [0.2, 1.5, 0.4]);
                tracing::info!(target: "macca_bridge", "miroir : un objet dans ma main (os {bone})");
                *step = Step::Here(o, now);
            }
            other => {
                tracing::warn!(target: "macca_bridge", "miroir : objet pas créé : {other:?}");
                (*step, *since) = (Step::Nothing, now);
            }
        },
        Step::Here(o, at) if now >= at + 10_000 => {
            game::delete_object(o);
            (*step, *since) = (Step::Nothing, now);
        }
        Step::Here(..) => {}
    }
}

/// `MACCA_PUPPET_MIRROR_SHIFT` : de combien son corps est montré à côté de sa place (m, vers l'est, un peu plus haut).
fn shift() -> [f32; 3] {
    static SHIFT: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    let shift = *SHIFT.get_or_init(|| std::env::var("MACCA_PUPPET_MIRROR_SHIFT").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0.0));
    [shift, 0.0, 0.4 * shift]
}

/// `MACCA_PUPPET_MIRROR_RAYS=1` : ce qu'une balle toucherait. Deux fois par seconde, un rayon à travers chaque os montré, et un autre
/// où l'animation du jeu le laisse ; au journal, combien touchent la marionnette, toutes les 10 s.
fn rays(e: Ref, me: Ref, now: u64) {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    static STATE: Mutex<(u64, u64, [[u32; 3]; 5])> = Mutex::new((0, 0, [[0; 3]; 5]));
    const BONES: [&str; 5] = ["skel_head", "skel_spine2", "skel_l_forearm", "skel_r_calf", "skel_pelvis"];
    if !*ON.get_or_init(|| std::env::var("MACCA_PUPPET_MIRROR_RAYS").is_ok_and(|v| v.trim() == "1")) {
        return;
    }
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if now < state.0 + 500 {
        return;
    }
    state.0 = now;
    let touched = |at: [f32; 3]| game::ray_hit_what([at[0], at[1] + 0.8, at[2]], [at[0], at[1] - 0.8, at[2]], me, game::RAY_LIMBS).is_some_and(|(_, who)| who == e);
    for (name, count) in BONES.iter().zip(&mut state.2) {
        let Some(at) = game::bone(e, super::joaat(name)) else { continue };
        count[0] += 1;
        count[1] += u32::from(touched(at));
        count[2] += u32::from(touched([0, 1, 2].map(|i| at[i] - shift()[i])));
    }
    if now >= state.1 + 10_000 {
        state.1 = now;
        let told: Vec<String> = BONES.iter().zip(&state.2).map(|(n, c)| format!("{n} {}/{} (à côté {})", c[1], c[0], c[2])).collect();
        tracing::info!(target: "macca_bridge", "miroir : rayons qui touchent : {}", told.join(", "));
        state.2 = [[0; 3]; 5];
    }
}

/// Une ligne : l'heure (ms depuis 1970), qui, sa place, son cap, sa vitesse, son allure courante, ses gestes, ses tâches, l'allure et le
/// cap que sa tâche demande, ses états de mouvement demandé et traité, ses pieds (gauche, droit) et le
/// point où pointe son visage, vus de lui, son arme et l'objet en main, ses mains
/// (gauche, droite) dans son repère.
fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}

fn row(out: &mut impl Write, who: &str, e: Ref, crouched: bool) {
    let epoch = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let (Some(p), Some(h), Some(v)) = (game::coords(e), game::heading(e), game::velocity(e)) else { return };
    let object = body::ped_of(e);
    let asked = object.and_then(body::asked).unwrap_or((-1.0, 0.0));
    let motion = object.and_then(body::motion_of).unwrap_or_default();
    let feet = game::FEET.map(|bone| game::bone(e, bone).map_or([0.0; 3], |f| [f[0] - p[0], f[1] - p[1], f[2] - p[2]]));
    let feet: String = feet.iter().flatten().map(|v| format!("\t{v:.3}")).collect();
    let looks = gaze::read(e).map_or([0.0; 3], |g| [g[0] - p[0], g[1] - p[1], g[2] - p[2]]);
    let looks: String = looks.iter().map(|v| format!("\t{v:.2}")).collect();
    // Son arme en main, et l'objet qu'elle tient.
    let weapon = game::held_weapon(e).unwrap_or(0);
    let in_hand = game::weapon_guid(e).map_or(0, |g| g[0]);
    // Ses mains, dans son repère (droite, devant, haut).
    let (sin, cos) = h.sin_cos();
    let hands = HANDS.map(|name| game::bone(e, super::joaat(name)).map_or([0.0; 3], |b| {
        let d = [b[0] - p[0], b[1] - p[1]];
        [d[0] * cos + d[1] * sin, d[1] * cos - d[0] * sin, b[2] - p[2]]
    }));
    let hands: String = hands.iter().flatten().map(|v| format!("\t{v:.3}")).collect();
    // Ses doigts : la distance de la main au bout de chacun (cm), la main gauche puis la droite, qui ne dépend pas d'où elle est.
    let fingers: String = ["l", "r"]
        .iter()
        .flat_map(|side| {
            let hand = game::bone(e, super::joaat(&format!("skel_{side}_hand")));
            ["02", "13", "23", "33", "43"].map(|f| hand.zip(game::bone(e, super::joaat(&format!("skel_{side}_finger{f}")))).map_or(-1.0, |(a, b)| distance(a, b) * 100.0))
        })
        .map(|d| format!("\t{d:.2}"))
        .collect();
    let flags = game::gesture_flags(e) | if crouched { macca_sync::flags::CROUCH } else { 0 };
    let _ = writeln!(
        out,
        "{epoch}\t{who}\t{:.3}\t{:.3}\t{:.3}\t{h:.4}\t{:.3}\t{:.3}\t{:.2}\t{flags}\t{}\t{:.2}\t{:.4}\t{:08x}\t{:08x}{feet}{looks}\t{weapon:08x}\t{in_hand:08x}{hands}{fingers}",
        p[0],
        p[1],
        p[2],
        v[0].hypot(v[1]),
        v[2],
        game::current_move_ratio(e).unwrap_or(-1.0),
        body::tasks_report(e),
        asked.0,
        asked.1,
        motion.0,
        motion.1
    );
}

/// `MACCA_PUPPET_RECORD=<fichier>` : mon relevé et celui d'une marionnette du réseau à chaque passage, au format du miroir (avec
/// `dev_robotMirror` sur le serveur, elle fait ce que je fais).
pub fn record(puppet: Option<Ref>) {
    static OUT: std::sync::OnceLock<Option<Mutex<BufWriter<File>>>> = std::sync::OnceLock::new();
    let out = OUT.get_or_init(|| {
        if !matches!(benches(), Benches::Regular(_)) {
            return None;
        }
        std::env::var("MACCA_PUPPET_RECORD").ok().and_then(|p| File::create(p.trim()).ok()).map(|f| Mutex::new(BufWriter::new(f)))
    });
    static PLACE: Mutex<StartPlace> = Mutex::new(StartPlace { moving: None, ready: false, at: None });
    let (Some(out), Some(her), Some(me)) = (out, puppet, game::player_ped()) else { return };
    if !PLACE.lock().unwrap_or_else(|e| e.into_inner()).prepare(me) {
        return;
    }
    let mut out = out.lock().unwrap_or_else(|e| e.into_inner());
    let crouched = |e: Ref| body::ped_of(e).and_then(body::posture_of).is_some_and(|(_, selected)| selected == 1);
    row(&mut *out, "moi", me, crouched(me));
    row(&mut *out, "elle", her, crouched(her));
    let _ = out.flush();
}

fn tick() {
    static LAST: AtomicU64 = AtomicU64::new(0);
    static COST: cost::Meter = cost::Meter::new("miroir");
    if !super::once_per_frame(&LAST) {
        return;
    }
    let _pass = COST.pass();
    let mut guard = MIRROR.lock().unwrap_or_else(|e| e.into_inner());
    let (Some(m), Some(me)) = (guard.as_mut(), game::player_ped()) else { return };
    let now = m.start.elapsed().as_millis() as u64;
    if now < super::SETTLE_SECONDS * 1000 {
        return;
    }
    if !m.start_place.prepare(me) {
        return;
    }
    if m.puppets.is_empty() {
        // Le modèle du joueur, comme sur le réseau : un autre a d'autres vitesses et d'autres animations.
        let Some(model) = game::model(me).and_then(crate::models::joaat_of) else { return };
        if m.in_view
            && let (Some((eye, _)), Some(at)) = (game::gameplay_camera(), game::coords(me))
        {
            let ((sin, cos), [right, ahead, _]) = ((eye[0] - at[0]).atan2(at[1] - eye[1]).sin_cos(), m.offset);
            m.offset = [right * cos - ahead * sin, right * sin + ahead * cos, 0.0];
        }
        tracing::info!(target: "macca_bridge", "miroir : modèle {model:#x}, à {:.2} {:.2}", m.offset[0], m.offset[1]);
        m.puppets.push(Puppet::new(model));
        if m.pair {
            let mut other = Puppet::new(model);
            other.set_kicks(false);
            m.puppets.push(other);
        }
    }
    hold_something(me, now);
    if let Some(held) = super::held::read(me) {
        static LAST: Mutex<Option<Carried>> = Mutex::new(None);
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        if last.as_ref() != Some(&held) {
            tracing::info!(target: "macca_bridge", "miroir : je tiens {}", told(&held));
            *last = Some(held.clone());
        }
        skeleton::set_armed(1, held.iter().any(|(i, _)| i.bone == skeleton::CARRY_KEY));
        m.puppets.iter_mut().for_each(|p| p.set_carried(&held));
        // Ce que la marionnette tient vraiment, relu de la même façon.
        static HERS: Mutex<Option<Carried>> = Mutex::new(None);
        if let Some(hers) = m.puppets.first().and_then(|p| p.entity()).and_then(super::held::read) {
            let mut last = HERS.lock().unwrap_or_else(|e| e.into_inner());
            if last.as_ref() != Some(&hers) {
                tracing::info!(target: "macca_bridge", "miroir : elle tient {}", told(&hers));
                *last = Some(hers);
            }
        }
    }
    // `MACCA_PUPPET_MIRROR_FALL=1` : mon corps tombe toutes les FALL_EVERY_MS.
    if m.falls && now >= m.fall_ms + FALL_EVERY_MS {
        m.fall_ms = now;
        tracing::info!(target: "macca_bridge", "miroir : je tombe ({})", game::fall(me, 1500));
        game::let_rise(me);
    }
    // `MACCA_PUPPET_MIRROR_DIE=1` : je meurs en courant, 25 s après le départ ; `2` : projeté au loin.
    static DIES: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    let dies = *DIES.get_or_init(|| std::env::var("MACCA_PUPPET_MIRROR_DIE").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0));
    if dies > 0 {
        static BORN: AtomicU64 = AtomicU64::new(0);
        let _ = BORN.compare_exchange(0, now, Relaxed, Relaxed);
        if now >= BORN.load(Relaxed) + 25_000 && BORN.swap(u64::MAX / 2, Relaxed) < u64::MAX / 2 {
            tracing::info!(target: "macca_bridge", "miroir : je meurs");
            if dies == 2 {
                game::fall(me, 4000);
                game::set_velocity(me, [0.0, 12.0, 6.0]);
            }
            game::set_health(me, 0, [0; 2]);
        }
    }
    if m.clips {
        m.play_clips(me, now);
    }
    if let Some(mut p) = recorder::player_pose(now) {
        m.tell(me, &mut p, now);
        m.poses.push_back(p);
    }
    let body_offset = [0, 1, 2].map(|i| m.offset[i] + shift()[i]);
    skeleton::mirror(&m.bodies, me, now, m.delay_ms, body_offset);
    let shown = now.saturating_sub(m.delay_ms);
    if now >= m.report_ms + 10_000 {
        m.report_ms = now;
        tracing::info!(target: "macca_bridge", "miroir : corps faits et leur coût (µs) : {:?}", skeleton::report());
    }
    while m.poses.len() > 2 && m.poses[1].time_ms < shown {
        m.poses.pop_front();
    }
    let Some(wanted) = interpolate(m.poses.make_contiguous(), shown) else { return };
    let pace = driver::pace_within(m.poses.make_contiguous(), shown, m.puppets.first().map_or(driver::PACE_MAX, Puppet::pace_max));
    let crouched = |e: Ref| body::ped_of(e).and_then(body::posture_of).is_some_and(|(_, selected)| selected == 1);
    let copy = m.copy_of_my_car(me);
    if let Some(out) = m.out.as_mut() {
        row(out, "moi", me, crouched(me));
    }
    let offset = m.offset;
    super::blasts::bench(me, now);
    super::speech::bench(me, now);
    {
        // Mes répliques, redites par elle.
        static SINCE: Mutex<(u64, VecDeque<(u64, super::speech::Line)>)> = Mutex::new((0, VecDeque::new()));
        let mut since = SINCE.lock().unwrap_or_else(|e| e.into_inner());
        let (new, last) = game::heard::SPEECH.after(since.0);
        since.0 = last;
        let (mine, hers) = (body::ped_of(me), m.puppets.first().and_then(|p| p.entity()));
        for s in new {
            let who = if Some(s.speaker) == mine { "moi" } else if hers.and_then(body::ped_of) == Some(s.speaker) { "elle" } else { "un autre" };
            tracing::info!(target: "macca_bridge", "miroir : réplique de {who} : {:x?}, famille {}", s.line, s.family);
            if who == "moi" {
                // En décalé, pour entendre les deux.
                since.1.push_back((now + 3000, s.line));
            }
        }
        while since.1.front().is_some_and(|(due, _)| now >= *due) {
            let Some((_, l)) = since.1.pop_front() else { break };
            tracing::info!(target: "macca_bridge", "miroir : elle doit dire {l:x?}, pris : {:?}", hers.map(|e| game::say_as(e, l)));
        }
    }
    arm_me(me, now);
    throws(me, m.puppets.first().and_then(|p| p.entity()), m.offset, m.delay_ms, now);
    {
        // Les vitres : chaque impact noté ; les miens, refaits décalés d'autant.
        static SINCE: Mutex<(u64, VecDeque<(u64, super::glass::Impact)>)> = Mutex::new((0, VecDeque::new()));
        let mut since = SINCE.lock().unwrap_or_else(|e| e.into_inner());
        let (new, last) = game::heard::GLASS.after(since.0);
        since.0 = last;
        for i in new {
            let near = game::coords(me).map_or(-1.0, |p| distance(p, i.at));
            tracing::info!(target: "macca_bridge", "miroir : vitre {i:.2?}, à {near:.2} m de moi, sur {:x?}", super::glass::describe(&i));
            if (0.0..2.5).contains(&near) {
                since.1.push_back((now + m.delay_ms, i));
            }
        }
        while since.1.front().is_some_and(|(due, _)| now >= *due) {
            let Some((_, i)) = since.1.pop_front() else { break };
            let at = [0, 1, 2].map(|k| i.at[k] + m.offset[k]);
            tracing::info!(target: "macca_bridge", "miroir : son impact en {at:.2?} : {}", super::glass::replay(at, i.push, i.profile));
        }
    }
    super::doors::replay(me, m.puppets.first().and_then(|p| p.entity()), m.delay_ms, now);
    super::doors::note(me, m.puppets.first().and_then(|p| p.entity()));
    for (i, puppet) in m.puppets.iter_mut().enumerate() {
        let mut its = wanted;
        for (w, o) in its.position.iter_mut().zip(offset) {
            *w += o * (i + 1) as f32;
        }
        // Le sol sous elle n'est pas le mien : sa hauteur en l'air part du sien.
        const ALOFT: u8 = macca_sync::flags::JUMP | macca_sync::flags::FALL;
        if let Some(at) = puppet.entity().and_then(game::coords).filter(|_| wanted.flags & ALOFT == 0 && !puppet.aloft()) {
            m.rise[i] = at[2] - wanted.position[2];
        }
        its.position[2] += m.rise[i];
        puppet.set_pace(pace);
        if let Some(copy) = copy {
            puppet.sit(game::seat(me).map(|seat| (copy, seat as i8)));
        }
        puppet.present_clips(shown, now);
        puppet.update(&its, now);
        if i == 0 {
            puppet.set_body(&m.bodies, shown);
            if let Some(e) = puppet.entity() {
                rays(e, me, now);
            }
        }
        if let (Some(out), Some(e)) = (m.out.as_mut(), puppet.entity()) {
            row(out, ["elle", "elle2"][i], e, crouched(e));
        }
    }
    if let Some(out) = m.out.as_mut() {
        let _ = out.flush();
    }
}
