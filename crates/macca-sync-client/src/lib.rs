//! La synchronisation côté joueur : les autres joueurs, leurs véhicules et la population partagée, montrés dans ce jeu. Rien de propre à notre
//! moteur, rien qui lise la mémoire du jeu : elle demande à `macca-game`. Le pont ne passe que par [`entry`]. Où travailler, comment essayer :
//! `docs/sync/guide.md`.
//!
//! Essais : `MACCA_POSE_RECORD=<out_file>` enregistre la pose du joueur ; `MACCA_PUPPET_REPLAY=<out_file>` la fait
//! rejouer en boucle par `MACCA_PUPPET_COUNT=<n>` marionnettes en grille devant le joueur, sur le sol (la foule des
//! mesures, sans le réseau), immobiles avec `MACCA_PUPPET_STILL=1` ; avec `MACCA_PUPPET_AT=x;y;z`, le joueur emmené là
//! et tourné au nord d'abord ; `MACCA_PUPPET_GROUND=1` : la foule suit le sol au lieu de la hauteur de la trace (un
//! terrain qui n'est pas plat). `MACCA_PUPPET_MIRROR=<ms>` : une marionnette suit le joueur à 3 m, avec ce retard (toute
//! la chaîne côté jeu, sans le réseau).

use macca_game_api::client as access;

use access::{engine, models, script, tasks};

pub mod entry;

mod air;
mod clips;
mod delay;
mod driver;
mod births;
mod blasts;
mod doors;
mod flights;
mod footing;
mod glass;
mod speech;
mod held;
mod loose;
mod gaze;
mod gesture;
mod hurt;
mod look;
mod mirror;
mod signals;
mod spared;
mod sprint;
mod steady;
mod network;
mod objects;
mod phone;
mod population;
mod puppet;
mod push;
mod suppress;
mod recorder;
mod ride;
mod vehicle;
mod vehicle_mirror;
mod vehicle_wear;

use access::game;
use access::game::{boarding, body, clothes, controls, cost, drops, gait, grab, melee, rail, skeleton, vehicle_look, vehicle_rail, watch};
use macca_game_api as api;

/// Un modèle pas chargé en 5 s est redemandé tant de fois.
const MODEL_TRIES: u8 = 12;

use api::joaat;
use driver::{DISPLAY_DELAY_MS, Gait, Pose, interpolate};
use game::Ref;
use puppet::Puppet;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// Un modèle de joueur, avec sa course et son sprint (le civil `ag_beuz_m_00` n'a pas d'animation au-delà de 2,6 m/s : il prenait
/// du retard et se téléportait).
const TEST_MODEL: &str = "player_story000_01";
/// La pause en fin de boucle, avant de repartir du début.
const LOOP_PAUSE_MS: u64 = 1000;

struct Replay {
    trace: Vec<Pose>,
    start: Instant,
    /// Le décalage de chaque marionnette, posé à la première image où le joueur existe.
    offsets: Option<Vec<[f32; 3]>>,
    puppets: Vec<Puppet>,
    /// La foule reste sur la première pose, sans marcher.
    still: bool,
    /// `MACCA_PUPPET_AT` : où emmener le joueur, et s'il y est.
    at: Option<[f32; 3]>,
    /// `MACCA_PUPPET_EXACT=1` : la trace rejouée à sa place exacte (le joueur posé à côté par `MACCA_PUPPET_AT`), pour
    /// les gestes qui dépendent du lieu (un obstacle à franchir).
    exact: bool,
    moved: bool,
    /// Depuis quand le joueur est là (ou emmené).
    since: Option<Instant>,
    /// `MACCA_PUPPET_GESTURE=<dictionnaire>/<clip>` : l'essai d'un geste sur la première marionnette.
    gesture: Option<gesture::GestureTest>,
    /// `MACCA_PUPPET_SPRINT=1` : l'essai du sprint sur la première marionnette ; avec `MACCA_PUPPET_GAIT=pair`, sur les
    /// PAIR_WATCHED premières.
    sprint: Vec<sprint::SprintTest>,
}

/// Le temps laissé à la sauvegarde et au monde pour se charger autour du joueur, avant de l'emmener ou de poser la foule (le jeu
/// remettait la position de la sauvegarde après un déplacement trop tôt).
const SETTLE_SECONDS: u64 = 20;
/// Emmené, il est arrivé à moins de ça.
const ARRIVED_M: f32 = 50.0;
/// La foule naît 1 m au-dessus du joueur et tombe sur le sol.
const SPAWN_LIFT: f32 = 1.0;

/// La foule des mesures : au plus 128, en grille de 8 colonnes espacées de 4 m, de 6 m devant le joueur ; chaque
/// marionnette rejoue la trace avec ce décalage dans le temps, pour ne pas marcher au pas.
const CROWD_MAX: usize = 128;
const CROWD_COLUMNS: usize = 8;
const CROWD_SPACING: f32 = 4.0;
const CROWD_PHASE_MS: u64 = 397;

/// Avec `MACCA_PUPPET_GAIT=pair` : l'écart entre deux marionnettes d'une trace rejouée à sa place, et combien sont mesurées.
const PAIR_SPACING: f32 = 2.5;
const PAIR_WATCHED: usize = 4;

static REPLAY: Mutex<Option<Replay>> = Mutex::new(None);

/// Après la pose des voies du pont : les accroches, puis les bancs que leurs réglages demandent.
fn install() {
    gait::install();
    rail::install();
    skeleton::install();
    game::doors::install();
    game::heard::install();
    game::weapon::install();
    controls::install();
    boarding::install();
    grab::install();
    drops::install();
    vehicle_look::install();
    melee::install();
    let var = |name: &str| std::env::var(name).ok().filter(|v| !v.trim().is_empty());
    // Une observation ne démarre aucun autre banc, même si l'environnement
    // d'un ancien essai comporte un déplacement initial ou une trace à rejouer.
    let mirror_delay = match mirror::benches() {
        mirror::Benches::Observer(delay) => {
            mirror::install(delay, true);
            return;
        }
        mirror::Benches::Disabled(reason) => {
            tracing::warn!(target: "macca_bridge", "bancs de marionnettes désactivés, {reason}");
            return;
        }
        mirror::Benches::Regular(delay) => delay,
    };
    if var("MACCA_GESTURE_WATCH").is_some_and(|v| v.trim() == "1") {
        watch::install();
    }
    if var("MACCA_COMPANION_WATCH").is_some_and(|v| v.trim() == "1") {
        watch::install_companion();
    }
    if let Some(path) = var("MACCA_POSE_RECORD")
        && recorder::install(&path)
    {
        crate::script::every_turn(recorder::tick);
    }
    if let Some(setting) = var("MACCA_DOOR_BENCH") {
        doors::bench(&setting);
    }
    if let Some(path) = var("MACCA_VEHICLE_MIRROR") {
        vehicle_mirror::install(path.trim());
    }
    if let Some(path) = var("MACCA_PUPPET_REPLAY") {
        match load(&path) {
            Some(trace) => {
                let count = var("MACCA_PUPPET_COUNT").and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(1);
                let count = count.clamp(1, CROWD_MAX);
                let still = var("MACCA_PUPPET_STILL").is_some_and(|v| v.trim() == "1");
                let at = var("MACCA_PUPPET_AT").and_then(|v| {
                    // Virgules ou points-virgules (certains lanceurs découpent leurs réglages sur les virgules).
                    let n: Vec<f32> = v.split([',', ';']).filter_map(|x| x.trim().parse().ok()).collect();
                    (n.len() == 3).then(|| [n[0], n[1], n[2]])
                });
                let how = if still { "immobiles" } else { "en marche" };
                // Un autre modèle que le civil, par son nom (`player_story000_01`).
                let model = var("MACCA_PUPPET_MODEL").map_or_else(|| TEST_MODEL.to_string(), |v| v.trim().to_string());
                tracing::info!(target: "macca_bridge", "marionnettes : rejeu de {path} ({} poses), {count} {how}, modèle {model}", trace.len());
                let ground = var("MACCA_PUPPET_GROUND").is_some_and(|v| v.trim() == "1");
                if let Some(s) = var("MACCA_PUPPET_TELEPORT").and_then(|v| v.trim().parse::<f32>().ok()).filter(|s| *s > 0.0) {
                    driver::TELEPORT_SECONDS.store(s.to_bits(), Relaxed);
                    tracing::info!(target: "macca_bridge", "marionnettes : replacées au-delà de {s} s de leur vitesse (essai)");
                }
                let puppets = (0..count)
                    .map(|_| Puppet::new(joaat(&model)))
                    .map(|p| if ground { p.follow_ground() } else { p })
                    .collect();
                *REPLAY.lock().unwrap_or_else(|e| e.into_inner()) = Some(Replay {
                    trace,
                    start: Instant::now(),
                    offsets: None,
                    puppets,
                    still,
                    at,
                    exact: var("MACCA_PUPPET_EXACT").is_some_and(|v| v.trim() == "1"),
                    moved: false,
                    since: None,
                    gesture: var("MACCA_PUPPET_GESTURE").and_then(|v| gesture::GestureTest::read(&v)),
                    sprint: match var("MACCA_PUPPET_SPRINT") {
                        Some(v) if v.trim() == "1" => {
                            let watched = if matches!(gait::mode(), gait::Mode::Pair | gait::Mode::Help) { PAIR_WATCHED.min(count) } else { 1 };
                            (0..watched).map(|_| sprint::SprintTest::default()).collect()
                        }
                        _ => Vec::new(),
                    },
                });
                crate::script::every_turn(replay_tick);
            }
            None => tracing::warn!(target: "macca_bridge", "marionnette : rien à rejouer dans {path}"),
        }
    }
    if let Some(delay_ms) = mirror_delay {
        mirror::install(delay_ms, false);
    }
}

/// Les poses du fichier, l'heure ramenée à zéro.
fn load(path: &str) -> Option<Vec<Pose>> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut trace: Vec<Pose> = text.lines().filter_map(recorder::parse_line).collect();
    let t0 = trace.first()?.time_ms;
    trace.iter_mut().for_each(|p| p.time_ms -= t0);
    (trace.len() >= 2).then_some(trace)
}

fn replay_tick() {
    static LAST: AtomicU64 = AtomicU64::new(0);
    static COST: cost::Meter = cost::Meter::new("rejeu");
    if !once_per_frame(&LAST) {
        return;
    }
    let _pass = COST.pass();
    let mut guard = REPLAY.lock().unwrap_or_else(|e| e.into_inner());
    let Some(r) = guard.as_mut() else { return };
    if r.offsets.is_none() {
        let Some(player) = game::player_ped() else { return };
        if r.since.get_or_insert_with(Instant::now).elapsed().as_secs() < SETTLE_SECONDS {
            return;
        }
        if let Some(at) = r.at
            && !r.moved
        {
            game::place(player, at, 0.0);
            r.moved = true;
            r.since = Some(Instant::now());
            tracing::info!(target: "macca_bridge", "marionnettes : le joueur emmené en {at:?}");
            return;
        }
        let Some(me) = game::coords(player) else { return };
        // La sauvegarde chargée après coup le remet à sa place : on recommence.
        if let Some(at) = r.at
            && driver::flat_distance(me, at) > ARRIVED_M
        {
            tracing::info!(target: "macca_bridge", "marionnettes : le joueur est en {me:.0?}, pas en {at:.0?} : emmené de nouveau");
            (r.moved, r.since) = (false, None);
            return;
        }
        let heading = game::heading(player).unwrap_or(0.0);
        let first = r.trace[0].position;
        let offsets = (0..r.puppets.len())
            .map(|i| {
                if r.exact {
                    return [i as f32 * PAIR_SPACING, 0.0, 0.0];
                }
                // Seule, elle est droit devant (pour la voir) ; en foule, la grille.
                let [dx, dy] = if r.puppets.len() == 1 { alone_ahead(heading) } else { crowd_ahead(i, heading) };
                [me[0] + dx - first[0], me[1] + dy - first[1], me[2] + SPAWN_LIFT - first[2]]
            })
            .collect();
        tracing::info!(target: "macca_bridge", "marionnettes : la foule posée devant le joueur en {me:?}, cap {heading:.0}°");
        r.offsets = Some(offsets);
        // La trace commence quand la foule est posée (pas pendant le chargement du jeu).
        r.start = Instant::now();
    }
    let Some(offsets) = r.offsets.as_ref() else { return };
    let now = r.start.elapsed().as_millis() as u64;
    let length = r.trace.last().map_or(0, |p| p.time_ms) + LOOP_PAUSE_MS;
    let shown = now.saturating_sub(DISPLAY_DELAY_MS);
    let pair = matches!(gait::mode(), gait::Mode::Pair | gait::Mode::Help);
    for (i, (puppet, offset)) in r.puppets.iter_mut().zip(offsets).enumerate() {
        // En paires : une marionnette sur deux a son allure donnée, et les rôles changent à chaque tour de la trace.
        let lap = (shown + i as u64 * CROWD_PHASE_MS) / length;
        let (smooth, kicks) = match gait::mode() {
            gait::Mode::Pair => ((i as u64 + lap) % 2 == 1, true),
            gait::Mode::Help => gait::TRIALS[((i as u64 + lap) % gait::TRIALS.len() as u64) as usize],
            mode => (mode == gait::Mode::On, true),
        };
        puppet.set_smooth(smooth);
        puppet.set_kicks(kicks);
        let wanted = if r.still {
            Some(Pose { time_ms: shown, velocity: [0.0; 3], gait: Gait::Still, ..r.trace[0] })
        } else {
            interpolate(&r.trace, (shown + i as u64 * CROWD_PHASE_MS) % length)
        };
        let Some(mut wanted) = wanted else { continue };
        for (w, o) in wanted.position.iter_mut().zip(offset) {
            *w += o;
        }
        puppet.update(&wanted, now);
        if let Some(s) = r.sprint.get_mut(i) {
            s.tick(puppet, wanted, pair.then_some((i, lap, u8::from(smooth) + u8::from(smooth && kicks))));
        }
    }
    if let Some(g) = r.gesture.as_mut() {
        g.tick(r.puppets.first().and_then(Puppet::entity));
    }
}

/// Devant le joueur (cap du jeu en degrés, 0 au nord, vers l'ouest à 90) : 8 par rang centrés sur lui, tous les 4 m,
/// de 6 m devant lui vers l'avant.
/// Une marionnette seule : droit devant le joueur, à 5 m.
fn alone_ahead(heading: f32) -> [f32; 2] {
    let (sin, cos) = heading.to_radians().sin_cos();
    [-5.0 * sin, 5.0 * cos]
}

fn crowd_ahead(i: usize, heading: f32) -> [f32; 2] {
    let (column, row) = ((i % CROWD_COLUMNS) as f32, (i / CROWD_COLUMNS) as f32);
    let (side, ahead) = ((column - 3.5) * CROWD_SPACING, 6.0 + row * CROWD_SPACING);
    let (sin, cos) = heading.to_radians().sin_cos();
    [side * cos - ahead * sin, side * sin + ahead * cos]
}

/// Le passage du fil élu revient à chaque `PlayerPedId` des scripts du jeu, plusieurs fois par image : une fois par image suffit.
const FRAME_MIN_US: u64 = 8_000;

/// Une création de personnage toutes les CREATE_GAP_US au plus : 64 d'un coup figeaient le jeu 1,0 à 1,3 s ; une toutes les 8 ms,
/// encore 0,46 s.
const CREATE_GAP_US: u64 = 100_000;

fn may_create() -> bool {
    static LAST: AtomicU64 = AtomicU64::new(0);
    at_most_every(&LAST, CREATE_GAP_US)
}

/// Les marionnettes et les copies dont le joueur est parti : `DeletePed` prend 0,5 ms, et dix partent souvent ensemble. Une par image,
/// les personnages d'abord (sans sa voiture, un conducteur tombait sur la route).
static LEAVING: Mutex<VecDeque<(Ref, bool)>> = Mutex::new(VecDeque::new());
const LEAVING_MAX: usize = 16;

fn take_away(e: Ref, vehicle: bool) {
    LEAVING.lock().unwrap_or_else(|e| e.into_inner()).push_back((e, vehicle));
}

/// Les autres joueurs présents ici (numéro sur le serveur, personnage), pour les ressources : refaits à chaque image.
static SHOWN: std::sync::Mutex<Vec<(u32, Ref)>> = std::sync::Mutex::new(Vec::new());

fn publish_players(players: impl Iterator<Item = (u32, Ref)>) {
    let mut shown = SHOWN.lock().unwrap_or_else(|e| e.into_inner());
    shown.clear();
    shown.extend(players);
    shown.sort_unstable_by_key(|p| p.0);
}

fn shown_players() -> Vec<(u32, Ref)> {
    SHOWN.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Encore là, mais à personne : ma population ne doit pas les reprendre.
fn leaving() -> Vec<Ref> {
    LEAVING.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|l| l.0).collect()
}

/// Mon joueur descend d'un véhicule : sa place. Le véhicule ôté sous ses pieds, il tombe.
fn getting_out() -> Option<[f32; 3]> {
    game::player_ped().filter(|&me| game::task_active(me, ride::EXIT_TASK)).and_then(game::coords)
}
const GETTING_OUT_M: f32 = 6.0;

fn one_leaves() {
    if LEAVING.lock().unwrap_or_else(|e| e.into_inner()).is_empty() {
        return;
    }
    let me = getting_out();
    let waits = |v: Ref| me.zip(game::coords(v)).is_some_and(|(a, b)| driver::flat_distance(a, b) < GETTING_OUT_M);
    loop {
        let (next, left) = {
            let mut all = LEAVING.lock().unwrap_or_else(|e| e.into_inner());
            let Some(first) = all.iter().position(|l| !l.1).or_else(|| all.iter().position(|l| !waits(l.0))) else { return };
            (all.remove(first), all.len())
        };
        match next {
            Some((v, true)) => game::delete_vehicle(v),
            Some((e, false)) => game::delete_ped(e),
            None => return,
        }
        if left < LEAVING_MAX {
            return;
        }
    }
}

/// Au plus une fois par image du jeu (par son numéro ; sans la voie moteur, par l'heure).
fn once_per_frame(last: &AtomicU64) -> bool {
    match crate::engine::frame_number() {
        0 => at_most_every(last, FRAME_MIN_US),
        frame => last.swap(frame, Relaxed) != frame,
    }
}

fn at_most_every(last_us: &AtomicU64, gap_us: u64) -> bool {
    static START: OnceLock<Instant> = OnceLock::new();
    let now = (START.get_or_init(Instant::now).elapsed().as_micros() as u64).max(1);
    let last = last_us.load(Relaxed);
    if last != 0 && now.saturating_sub(last) < gap_us {
        return false;
    }
    last_us.store(now, Relaxed);
    true
}

#[cfg(test)]
mod tests {
    /// La frontière du pont : ce qui décide ne lit ni n'accroche le jeu (l'autre sens est tenu par les modules).
    #[test]
    fn what_decides_never_reads_the_game() {
        let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let files = |at: &std::path::Path| -> Vec<(String, String)> {
            let all = std::fs::read_dir(at).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "rs"));
            all.map(|p| (p.file_stem().unwrap().to_string_lossy().into_owned(), std::fs::read_to_string(&p).unwrap())).collect()
        };
        for (name, text) in files(&here).iter().filter(|(name, _)| !name.ends_with("bench") && name != "lib") {
            for word in ["crate::memory", "crate::hook", "game_image", "transmute", "unsafe "] {
                assert!(!text.contains(word), "{name}.rs : {word} va dans game/");
            }
        }
    }

    #[test]
    fn the_crowd_is_a_grid_ahead_of_the_player() {
        let near = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() < 1e-3 && (a[1] - b[1]).abs() < 1e-3;
        assert!(near(super::crowd_ahead(0, 0.0), [-14.0, 6.0]));
        assert!(near(super::crowd_ahead(63, 0.0), [14.0, 34.0]));
        // Tourné vers l'ouest : devant, c'est -x ; sa droite, le nord.
        assert!(near(super::crowd_ahead(0, 90.0), [-6.0, -14.0]));
        assert!(near(super::crowd_ahead(7, 90.0), [-6.0, 14.0]));
        // Vers le sud.
        assert!(near(super::crowd_ahead(63, 180.0), [-14.0, -34.0]));
        // Seule : droit devant, à 5 m.
        assert!(near(super::alone_ahead(0.0), [0.0, 5.0]));
        assert!(near(super::alone_ahead(90.0), [-5.0, 0.0]));
    }
}
