//! L'essai des copies de voitures, sans le réseau : `MACCA_VEHICLE_MIRROR=<trace>` refait un trajet enregistré en
//! conduisant (sa partie de plus de START_SPEED). Une voiture de tête le suit librement, par la tâche de conduite du
//! jeu et sans jamais être replacée (comme un vrai joueur : ses sauts fausseraient la mesure), le joueur assis à côté ;
//! deux copies refont ce qu'elle a vraiment fait (pose et commandes lues) FOLLOW_MS plus tard chacune,
//! l'une par les commandes tenues, l'autre aussi sur son rail, en échangeant à chaque tour. Le bilan de chaque
//! tour au journal. `MACCA_VEHICLE_MIRROR_MODEL=<nom>` : un autre modèle.

use std::sync::Mutex;
use std::sync::atomic::AtomicU64;
use std::time::Instant;

use super::controls;
use super::game::{self, Ref};
use super::vehicle::{Mode, Pose, RemoteVehicle};
use crate::{models, tasks};
use macca_sync::{NetId, vehicle_flags};

const START_SPEED: f32 = 5.0;
const FOLLOW_MS: u64 = 1500;
const LAPS: u32 = 4;
/// Le monde de la sauvegarde, puis celui du départ, le temps de se charger ; l'arrêt avant chaque tour.
const SETTLE_S: u64 = 20;
const ARRIVE_S: u64 = 12;
const GRID_MS: u64 = 8000;
/// Les copies attendent derrière la tête, à cette distance chacune.
const GRID_M: f32 = 9.0;
/// Le bilan commence après ce temps de marche : les départs arrêtés à part.
const WARM_MS: u64 = 4000;
/// La tête vise un point de la route à LOOK_S de sa vitesse (au moins LOOK_M), toutes les LEAD_TASK_MS ; un tour dure
/// au plus LAP_MAX_MS.
const LOOK_S: f32 = 1.0;
const LOOK_M: f32 = 8.0;
const LEAD_TASK_MS: u64 = 250;
const LEAD_SPEED_MAX: f32 = 30.0;
const LAP_MAX_MS: u64 = 75_000;
/// Les signaux de la tête, tour à tour : le drapeau, quand, pendant combien de temps (ms du tour).
const SIGNALS: [(u16, u64, u64); 5] = [
    (vehicle_flags::LIGHTS, 3000, 12_000),
    (vehicle_flags::BLINKER_0, 18_000, 6000),
    (vehicle_flags::BLINKER_1, 27_000, 6000),
    (vehicle_flags::HORN, 36_000, 3000),
    (vehicle_flags::SIREN, 42_000, 8000),
];
/// Le temps qu'un signal arrive et se voie, avant de comparer.
const SIGNAL_SLACK_MS: u64 = 700;
const DRIVER: &str = "player_story000_01";
/// Celui des essais du serveur (`dev_robotVehicle`).
const VEHICLE: u32 = 0xd3be_5f0c;

#[derive(Default)]
struct Tally {
    frames: u32,
    gap: f32,
    gap_max: f32,
    yaw: f32,
    yaw_max: f32,
    speed: f32,
    steer: f32,
    steers: u32,
    /// Les images où son conducteur est au volant, où il est complet (il reçoit des ordres), où il est mort.
    seated: u32,
    whole: u32,
    dead: u32,
    /// Par signal : les images comparées, et celles où la copie montre la même chose que sa pose.
    signals: [(u32, u32); 5],
    /// Les drapeaux voulus, et depuis quand.
    flags: (u16, u64),
}

struct Car {
    vehicle: RemoteVehicle,
    driver: Driver,
    tally: Tally,
    /// Les remises en place au début du tour.
    placed: u32,
}

enum Driver {
    Waiting,
    Creating(u64),
    Ready(Ref),
}

struct Mirror {
    /// Le trajet, l'heure ramenée à zéro.
    route: Vec<Pose>,
    started: Option<Instant>,
    arrived: Option<Instant>,
    cars: Vec<Car>,
    seated: bool,
    /// Le tour en cours et son départ.
    lap: u32,
    grid: Option<Instant>,
    /// Où en est la tête sur la route, et sa dernière consigne.
    at: usize,
    lead_ms: u64,
    signals: super::signals::Signals,
    done: bool,
}

static MIRROR: Mutex<Option<Mirror>> = Mutex::new(None);

/// La partie roulée du trajet.
fn route(poses: &[super::driver::Pose]) -> Vec<Pose> {
    let pace = |p: &super::driver::Pose| p.velocity[0].hypot(p.velocity[1]);
    let Some(first) = poses.iter().position(|p| pace(p) > START_SPEED) else { return Vec::new() };
    let end = poses.iter().rposition(|p| pace(p) > START_SPEED).unwrap_or(first);
    let t0 = poses[first].time_ms;
    poses[first..=end]
        .iter()
        .map(|p| Pose { time_ms: p.time_ms - t0, position: p.position, rotation: [0.0, 0.0, p.heading], velocity: p.velocity, controls: None, flags: 0 })
        .collect()
}

pub fn install(path: &str) {
    let route = super::load(path).map(|t| route(&t)).unwrap_or_default();
    if route.len() < 10 {
        tracing::warn!(target: "macca_bridge", "voitures en miroir : pas de conduite dans {path}");
        return;
    }
    let model = std::env::var("MACCA_VEHICLE_MIRROR_MODEL").map_or(VEHICLE, |name| super::joaat(name.trim()));
    let cars = (0..3)
        .map(|i| Car {
            vehicle: RemoteVehicle::new(NetId { index: 900 + i, generation: 1 }, model, None),
            driver: Driver::Waiting,
            tally: Tally::default(),
            placed: 0,
        })
        .collect();
    tracing::info!(target: "macca_bridge", "voitures en miroir : {} poses sur {:.0} s, modèle {model:#x}", route.len(), route.last().map_or(0, |p| p.time_ms) as f32 / 1000.0);
    *MIRROR.lock().unwrap_or_else(|e| e.into_inner()) =
        Some(Mirror { route, started: None, arrived: None, cars, seated: false, lap: 0, grid: None, at: 0, lead_ms: 0, signals: super::signals::Signals::default(), done: false });
    crate::script::every_turn(tick);
}

/// La place de départ de la voiture `i`, arrêtée derrière la tête.
fn grid(route: &[Pose], i: usize, time_ms: u64) -> Pose {
    let p = route[0];
    let (sin, cos) = p.rotation[2].sin_cos();
    let back = GRID_M * i as f32;
    Pose { time_ms, position: [p.position[0] + sin * back, p.position[1] - cos * back, p.position[2]], velocity: [0.0; 3], ..p }
}

fn mode(i: usize, lap: u32) -> Mode {
    match i {
        0 => Mode::Task,
        _ if (i as u32 + lap).is_multiple_of(2) => Mode::Wheels,
        _ => Mode::Rail,
    }
}

/// Le conducteur de la voiture, créé puis assis.
fn driver(car: &mut Car, at: &Pose) -> Option<Ref> {
    let v = car.vehicle.entity();
    match car.driver {
        Driver::Waiting => {
            let model = super::joaat(DRIVER);
            match models::status(model) {
                models::Status::Nothing => models::ask(model),
                models::Status::Loaded if v.is_some() && super::may_create() => {
                    if let Ok(m) = models::resolve(model) {
                        let p = at.position;
                        car.driver = Driver::Creating(tasks::create_ped(m.id, [p[0] + 3.0, p[1], p[2] + 1.0], 0.0));
                    }
                }
                _ => {}
            }
            None
        }
        Driver::Creating(task) => {
            if let Some(tasks::Status::Done(e)) = tasks::status(task) {
                car.driver = Driver::Ready(e);
            }
            None
        }
        // Tué dans un choc : un autre prend le volant.
        Driver::Ready(d) if game::is_dead(d) => {
            game::delete_ped(d);
            car.driver = Driver::Waiting;
            None
        }
        Driver::Ready(d) => {
            if let Some(v) = v
                && game::vehicle_of(d) != Some(v)
            {
                game::into_vehicle(d, v, -1);
            }
            Some(d)
        }
    }
}

/// La pose de la route la plus proche de la voiture, sans revenir en arrière.
fn lead(route: &[Pose], at: &mut usize, position: [f32; 3], velocity: [f32; 3]) {
    let gap = |p: &Pose| (p.position[0] - position[0]).hypot(p.position[1] - position[1]);
    let reach = 10.0 + velocity[0].hypot(velocity[1]);
    let mut k = *at;
    while k + 1 < route.len() && gap(&route[k + 1]) < reach {
        k += 1;
        if gap(&route[k]) <= gap(&route[*at]) {
            *at = k;
        }
    }
}

/// La pose de la route à `distance` mètres de celle de rang `at`.
fn ahead(route: &[Pose], at: usize, distance: f32) -> Pose {
    let mut left = distance;
    for w in route[at..].windows(2) {
        left -= (w[1].position[0] - w[0].position[0]).hypot(w[1].position[1] - w[0].position[1]);
        if left <= 0.0 {
            return w[1];
        }
    }
    route[route.len() - 1]
}

fn tick() {
    static LAST: AtomicU64 = AtomicU64::new(0);
    if !super::once_per_frame(&LAST) {
        return;
    }
    let mut guard = MIRROR.lock().unwrap_or_else(|e| e.into_inner());
    let Some(m) = guard.as_mut() else { return };
    let Some(player) = game::player_ped().filter(|_| !m.done) else { return };
    let started = *m.started.get_or_insert_with(Instant::now);
    if started.elapsed().as_secs() < SETTLE_S {
        return;
    }
    let first = m.route[0];
    let arrived = *m.arrived.get_or_insert_with(|| {
        let p = first.position;
        game::place(player, [p[0] + 4.0, p[1], p[2]], 0.0);
        tracing::info!(target: "macca_bridge", "voitures en miroir : le joueur emmené au départ {p:.0?}");
        Instant::now()
    });
    if arrived.elapsed().as_secs() < ARRIVE_S {
        return;
    }
    // La sauvegarde chargée après coup le remet à sa place : on recommence.
    if !m.seated
        && let Some(me) = game::coords(player)
        && super::driver::flat_distance(me, first.position) > super::ARRIVED_M
    {
        tracing::info!(target: "macca_bridge", "voitures en miroir : le joueur est en {me:.0?} : emmené de nouveau");
        m.arrived = None;
        return;
    }
    let now = arrived.elapsed().as_millis() as u64;
    // Avant le départ : chacune à sa place.
    let grid_since = *m.grid.get_or_insert_with(Instant::now);
    let waiting = grid_since.elapsed().as_millis() as u64;
    let ready = m.cars.iter().all(|c| c.vehicle.entity().is_some() && matches!(c.driver, Driver::Ready(_)));
    if waiting < GRID_MS || !ready || !m.seated {
        for (i, car) in m.cars.iter_mut().enumerate() {
            let at = grid(&m.route, i, now);
            car.vehicle.hold();
            car.vehicle.feed(at);
            let d = driver(car, &at);
            car.vehicle.update(now, d);
            (car.tally, car.placed) = (Tally::default(), car.vehicle.placed());
        }
        if let Some(lead) = m.cars[0].vehicle.entity().filter(|_| !m.seated && ready && waiting > GRID_MS / 2) {
            game::into_vehicle(player, lead, 0);
            m.seated = true;
        }
        if !m.seated {
            m.grid = Some(Instant::now() - std::time::Duration::from_millis(waiting.min(GRID_MS / 2 + 100)));
        }
        return;
    }
    let run = waiting - GRID_MS;
    if m.at + 2 >= m.route.len() || run >= LAP_MAX_MS {
        for (i, car) in m.cars.iter_mut().enumerate() {
            let t = std::mem::take(&mut car.tally);
            let n = t.frames.max(1) as f32;
            tracing::info!(
                target: "macca_bridge",
                "voitures en miroir : tour {}, {} ({:?}) : écart {:.2} m (au plus {:.1}), cap {:.1}° (au plus {:.0}), vitesse {:.2} m/s, volant {:.3}, {} remises en place, {} images (au volant {}, complet {}, mort {} ; signaux pareils {:?}){}",
                m.lap,
                if i == 0 { "la tête" } else { "copie" },
                mode(i, m.lap),
                t.gap / n,
                t.gap_max,
                (t.yaw / n).to_degrees(),
                t.yaw_max.to_degrees(),
                t.speed / n,
                t.steer / t.steers.max(1) as f32,
                car.vehicle.placed() - car.placed,
                t.frames,
                t.seated,
                t.whole,
                t.dead,
                t.signals.map(|(seen, same)| format!("{same}/{seen}")),
                car.vehicle.hold_counts().map_or_else(String::new, |(p, f)| format!(", {p} passes, commandes remplacées {f:?}"))
            );
            car.vehicle.hold();
        }
        (m.lap, m.at, m.lead_ms) = (m.lap + 1, 0, 0);
        m.done = m.lap >= LAPS;
        m.grid = None;
        if m.done {
            tracing::info!(target: "macca_bridge", "voitures en miroir : fini");
            // Rien ne reste en travers de l'essai suivant.
            for car in &mut m.cars {
                car.vehicle.remove();
                if let Driver::Ready(d) = car.driver {
                    game::delete_ped(d);
                }
            }
        }
        return;
    }
    // La tête : la route, à son rythme. Les copies : ce que la tête a vraiment fait.
    let mut seen = None;
    for (i, car) in m.cars.iter_mut().enumerate() {
        car.vehicle.set_mode(mode(i, m.lap));
        if i == 0 {
            let d = driver(car, &grid(&m.route, 0, now));
            let (Some(v), Some(d)) = (car.vehicle.entity(), d) else { continue };
            let (Some(position), Some(rotation), Some(velocity)) = (game::coords(v), game::rotation(v), game::velocity(v)) else { continue };
            seen = Some(Pose { time_ms: now, position, rotation, velocity, controls: controls::read(v), flags: super::signals::read(v) });
            lead(&m.route, &mut m.at, position, velocity);
            m.signals.apply(v, vehicle_flags::ENGINE | SIGNALS.iter().filter(|s| (s.1..s.1 + s.2).contains(&run)).fold(0, |f, s| f | s.0), now);
            if now >= m.lead_ms + LEAD_TASK_MS {
                m.lead_ms = now;
                let look = (velocity[0].hypot(velocity[1]) * LOOK_S).max(LOOK_M);
                let aim = ahead(&m.route, m.at, look);
                let pace = aim.velocity[0].hypot(aim.velocity[1]).clamp(START_SPEED, LEAD_SPEED_MAX);
                game::drive_to(d, v, aim.position, pace, 0);
            }
            car.tally.frames += 1;
            continue;
        }
        if let Some(p) = seen {
            car.vehicle.feed(p);
        }
        let shown = now - FOLLOW_MS * i as u64;
        let at = grid(&m.route, i, now);
        let d = driver(car, &at);
        let wanted = car.vehicle.shown(shown);
        car.vehicle.update(shown, d);
        let Some(v) = car.vehicle.entity() else { continue };
        if let Some(d) = d {
            let t = &mut car.tally;
            t.seated += u32::from(game::vehicle_of(d) == Some(v));
            t.whole += u32::from(super::body::ped_of(d).is_some_and(super::body::takes_orders));
            t.dead += u32::from(game::is_dead(d));
        }
        let (Some(position), Some(rotation), Some(velocity)) = (game::coords(v), game::rotation(v), game::velocity(v)) else { continue };
        let read = controls::read(v);
        if let Some(w) = &wanted {
            let t = &mut car.tally;
            if t.flags.0 != w.flags & super::signals::ALL {
                t.flags = (w.flags & super::signals::ALL, now);
            }
            if now >= t.flags.1 + SIGNAL_SLACK_MS {
                let shown = super::signals::read(v);
                for (s, (seen, same)) in SIGNALS.iter().zip(t.signals.iter_mut()) {
                    (*seen, *same) = (*seen + 1, *same + u32::from((shown ^ w.flags) & s.0 == 0));
                }
            }
        }
        let Some(w) = wanted.filter(|_| run > WARM_MS + FOLLOW_MS * i as u64) else { continue };
        let t = &mut car.tally;
        let gap = (position[0] - w.position[0]).hypot(position[1] - w.position[1]);
        (t.frames, t.gap, t.gap_max) = (t.frames + 1, t.gap + gap, t.gap_max.max(gap));
        let yaw = super::vehicle::angle_gap(rotation[2], w.rotation[2]);
        (t.yaw, t.yaw_max) = (t.yaw + yaw, t.yaw_max.max(yaw));
        t.speed += (velocity[0].hypot(velocity[1]) - w.velocity[0].hypot(w.velocity[1])).abs();
        if let (Some(r), Some(c)) = (read, w.controls) {
            (t.steer, t.steers) = (t.steer + (r.steer - c.steer).abs(), t.steers + 1);
        }
    }
}
