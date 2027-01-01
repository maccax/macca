//! Une marionnette dans le jeu : modèle chargé, personnage créé par la tâche du jeu, piloté, retiré. Rien n'attend.

use super::air::{self, Air, Lead, Order};
use super::births::Stage;
use super::driver::{self, Command, Driver, Gait, Pace, Pose};
use super::footing::{self, Footing};
use super::game::{self, Ref, motion};
use super::body;
use super::gait::{self, Goal, Grip, Profile};
use super::hurt::Hurt;
use super::look::{self, Look};
use super::melee;
use super::gaze::Gaze;
use super::clips::Clips;
use super::phone::Phone;
use super::rail::Rail;
use super::held::Props;
use super::skeleton::{Body, Film};
use super::steady::Steady;
use crate::{models, tasks};
use macca_sync::flags::{AIM, CLIMB, CROUCH, JUMP, SHOOT};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

/// Un saut ou une escalade en cours : la marche reprend quand le jeu ne le dit plus (au moins GESTURE_MIN_MS après l'ordre, au
/// plus son plafond). Bloquer la marche 0,9 s faisait prendre du retard puis replacer.
const GESTURE_MIN_MS: u64 = 200;
const JUMP_MAX_MS: u64 = 1500;
const CLIMB_MAX_MS: u64 = 2500;
/// Une création ratée, refaite au plus tant de fois.
pub const BIRTHS_MAX: u8 = 4;
pub const BIRTH_AGAIN_MS: u64 = 1000;
/// Monter dans un véhicule : au plus ce temps, de moins loin que ça, et tant qu'il ne part pas (m/s).
const BOARD_MS: u64 = 7000;
const BOARD_GRACE_MS: u64 = 3000;
const BOARD_REACH_M: f32 = 8.0;
const BOARD_SPEED: f32 = 2.0;
/// La tâche du jeu en cours (montée, prise) n'est jamais coupée avant ce temps.
const BOARD_BUSY_MS: u64 = 12_000;
/// Tirer un passant de sa place : le délai donné à la tâche du jeu, l'occupant sorti même s'il lui est ami ; pas commencée en
/// PULL_START_MS, le passant descend seul.
const PULL_TASK_MS: i32 = 20_000;
const PULL_FLAGS: u32 = game::ENTER_RESUME | game::ENTER_JACK;
const PULL_START_MS: u64 = 2000;
/// La montée (157, 0x9d) et la prise côté preneur (159).
const ENTER_TASKS: [u32; 2] = [157, 159];
/// Un coup de mêlée : au plus ce temps, tenu pour refusé s'il n'a pas commencé, et jamais de plus loin.
const STRIKE: u8 = 0;
const STRIKE_MAX_MS: u64 = 1500;
const STRIKE_REFUSED_MS: u64 = 600;
const STRIKE_REACH_M: f32 = 6.0;
/// La posture de la marionnette relue au plus souvent que ça ; si elle n'est pas celle de la pose, l'état de mouvement est forcé
/// (un ordre « s'accroupir » ne tenait pas : la tâche de marche suivante le remplaçait).
const POSTURE_CHECK_MS: u64 = 200;
/// Se relever : une tâche de marche neuve laisse le jeu le faire ; l'état debout n'est forcé qu'au-delà de RISE_MS.
const RISE_MS: u64 = 600;
/// Le temps de vol d'un saut, pour prédire son point d'atterrissage avec la vitesse reçue ; le saut simple prend le
/// relais si le personnage n'a pas sauté au bout de JUMP_FALLBACK_MS (un point refusé par le jeu).
const JUMP_FLIGHT_S: f32 = 0.7;
const JUMP_FALLBACK_MS: u64 = 300;
const LEAP_AHEAD_M: f32 = 1.2;
/// Le franchissement se donne à l'endroit où le joueur l'a commencé, quand la marionnette y arrive (elle a du retard : donné à
/// l'instant, il partait devant rien) ; oublié au-delà de CLIMB_FORGET_MS.
const CLIMB_REACH_M: f32 = 1.5;
const CLIMB_FORGET_MS: u64 = 6000;
/// Un franchissement qui n'a pas commencé en CLIMB_REFUSED_MS est refusé ; redemandé toutes les CLIMB_RETRY_MS.
const CLIMB_REFUSED_MS: u64 = 250;
const CLIMB_RETRY_MS: u64 = 500;
/// Une marionnette qui ne bouge plus de STUCK_M en STUCK_MS alors que sa pose est à plus de STUCK_GAP_M : bloquée par
/// un décor (un obstacle, un objet absent chez le joueur), elle est replacée.
/// Assise : remise dans son véhicule au plus souvent que ça ; en descendre : replacée à sa pose au-delà de LEAVE_MS.
const SEAT_RETRY_MS: u64 = 1000;
const SEAT_TRIES: u8 = 3;
const LEAVE_MS: u64 = 3000;
/// Laisser à un véhicule déjà occupé une courte reprise locale avant de
/// retirer sa copie de personnage. La place reste annoncée par le serveur.
const SEAT_GRACE_MS: u64 = 250;
/// Sa place tenue ici par un autre personnage (ni moi, ni elle) depuis autant de temps : à l'appelant de voir s'il la libère.
const SEAT_BLOCKED_MS: u64 = 3000;

#[derive(Debug, PartialEq, Eq)]
enum SeatAction {
    Walk,
    Wait,
    Sit(Ref, i8),
    Leave,
    Place,
    Recreate,
}

/// Ce qu'une montée lit du jeu à un passage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Boarded {
    /// Le véhicule part, ou son joueur s'en éloigne.
    gone: bool,
    /// Elle est dans ce véhicule (en train d'y monter compris).
    there: bool,
    /// La tâche de montée ou de prise du jeu est en cours.
    busy: bool,
    /// Un autre qu'elle (ni moi) tient la place.
    other: Option<Ref>,
}

#[derive(Debug, PartialEq, Eq)]
enum BoardStep {
    Wait,
    /// La place libérée : la montée redonnée.
    Again,
    Done,
}

/// Elle tire de sa place le passant qui l'occupe ici : la prise a commencé, le passant a été rendu à l'appelant, la montée redonnée.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Pull {
    started: bool,
    handed: bool,
    again: bool,
}

/// Qui occupe ici la place voulue d'une marionnette.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Occupant {
    Free,
    Itself,
    /// Le joueur local : jamais délogé.
    Me,
    Other(Ref),
}
const STUCK_M: f32 = 0.3;
/// Un passant posé : immobile depuis POST_AFTER_MS, sa copie cherche le point du décor sous lui (un banc, un comptoir), et vérifie qu'elle l'a.
const POST_AFTER_MS: u64 = 700;
const POST_M: f32 = 0.4;
const POST_CHECK_MS: u64 = 3000;
const POST_TRIES: u8 = 2;
const STUCK_MS: u64 = 2000;
const STUCK_GAP_M: f32 = 1.5;
/// En visée à l'arrêt, le point visé est redonné quand sa direction a tourné de REAIM_ANGLE (4°), REAIM_MS au plus vite.
const REAIM_ANGLE: f32 = 0.07;
const REAIM_MS: u64 = 250;
/// Le jeu a-t-il encore la marionnette ? Demandé toutes les EXISTS_EVERY_MS.
const EXISTS_EVERY_MS: u64 = 1000;
/// Sans prise sur son allure, elle est redemandée au plus souvent que ça.
const GRIP_EVERY_MS: u64 = 1000;
/// Sans rail, il est redemandé à ce rythme : sa physique arrive parfois quelques images après elle.
const RAIL_EVERY_MS: u64 = 200;
/// Le temps de sa création, son joueur est déjà plus loin : à sa naissance, elle est posée à sa pose d'à présent au-delà de cet écart.
const BIRTH_GAP_M: f32 = 0.3;
/// Ce que prend au jeu une création, en moyenne sur les dernières ; de 150 à 500 ms selon le PC.
static BIRTH_TOOK_MS: AtomicU32 = AtomicU32::new(300);
/// Pas plus loin devant lui : il a pu tourner entre-temps. Ni plus haut ou plus bas : la pente, pas une chute.
const AHEAD_MAX_MS: u32 = 600;
const AHEAD_RISE_M: f32 = 0.5;

/// Où sera ce joueur quand sa copie naîtra : née à sa place du moment, celle d'un coureur se montrait deux mètres derrière lui.
fn birthplace(wanted: &Pose, took_ms: u32) -> [f32; 3] {
    let after = took_ms.min(AHEAD_MAX_MS) as f32 / 1000.0;
    let [vx, vy, vz] = wanted.velocity;
    let [x, y, z] = wanted.position;
    [x + vx * after, y + vy * after, z + (vz * after).clamp(-AHEAD_RISE_M, AHEAD_RISE_M)]
}
/// Égarée et sous STRAYED_LATE de la vitesse de sa pose STRAYED_PASSES passages de suite : sa marche est redonnée.
const STRAYED_LATE: f32 = 0.5;
const STRAYED_PASSES: u8 = 3;
/// Sous KICK_LATE de la vitesse de sa pose, elle prend son élan, KICK_EVERY_MS au plus tôt après le précédent : seule,
/// elle met 1,5 s à se lancer.
const KICK_EVERY_MS: u64 = 600;
/// Sans rail, l'élan ne sert qu'après une remise en place : forcé ailleurs, l'état retient son allure et elle ne s'arrête plus à
/// temps (1 m de trop à la marche, 3,5 m à la course).
const KICK_AFTER_PLACE_MS: u64 = 1000;
/// Sur son rail, à cette vitesse demandée, la course est forcée tant que le jeu montre la marche (1,3 s de trop sinon).
const RUN_SPEED: f32 = 3.5;
/// Sans aucun pas mené depuis autant de passages, le jeu l'a simplifiée : elle se remet en place quand son écart se voit, un
/// angle de deux à trois points sur un grand écran, et plus que ces quelques centimètres ; d'à moins de tant de mètres, comme de
/// là. À 0,2 m partout, un marcheur vu de près avançait par petits sauts.
const UNLED_PASSES: u8 = 3;
const SEEN_ANGLE: f32 = 0.0015;
const SEEN_M: f32 = 0.03;
const SEEN_FROM_M: f32 = 10.0;
/// Sur un banc d'essai, personne ne choisit laquelle remettre : dès cet écart.
const BENCH_M: f32 = 0.2;
/// Sur son rail, à plus que ça de sa pose depuis BLOCKED_MS : un obstacle la retient.
const BLOCKED_M: f32 = 1.5;
const BLOCKED_MS: u64 = 600;
/// Le cap suivi : dès cet écart (radians), à cette vitesse au plus (rad/s, 260° par seconde relevés sur le joueur).
const FACE_FROM: f32 = 0.05;
const FACE_RATE: f32 = 5.0;
const KICK_LATE: f32 = 0.7;
/// Morte chez moi sans que sa pose le dise : elle reste à terre DEATH_WAIT_MS (le temps que son propriétaire reçoive le
/// coup et la dise morte), puis renaît à sa pose.
const DEATH_WAIT_MS: u64 = 3000;

#[derive(Clone, Copy)]
enum Death {
    Local(u64),
    Confirmed,
}

impl Death {
    fn awaiting_confirmation(self, now_ms: u64) -> bool {
        matches!(self, Self::Local(since) if now_ms.saturating_sub(since) < DEATH_WAIT_MS)
    }
}

/// La place du décor qu'elle prend : où, la prochaine vérification, les essais, et si elle l'a (`None` : pas encore su).
struct Post {
    at: [f32; 3],
    check_ms: u64,
    tries: u8,
    held: Option<bool>,
}

/// L'angle, vu de `from`, entre les directions de deux points.
fn angle_between(from: [f32; 3], a: [f32; 3], b: [f32; 3]) -> f32 {
    let (u, v) = ([a[0] - from[0], a[1] - from[1], a[2] - from[2]], [b[0] - from[0], b[1] - from[1], b[2] - from[2]]);
    let dot = u.iter().zip(&v).map(|(x, y)| x * y).sum::<f32>();
    let norms = u.iter().map(|x| x * x).sum::<f32>().sqrt() * v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norms <= f32::EPSILON { 0.0 } else { (dot / norms).clamp(-1.0, 1.0).acos() }
}

/// Le saut ou l'escalade qui commence entre deux poses (le saut d'abord), à donner une seule fois.
fn started(before: u8, now: u8) -> Option<u8> {
    [JUMP, CLIMB].into_iter().find(|&bit| now & bit != 0 && before & bit == 0)
}

/// Le dedans d'une voiture vu d'en haut : à moins de tant de son axe, et de son milieu dans sa longueur (m).
const WITHIN_SIDE_M: f32 = 0.9;
const WITHIN_ALONG_M: f32 = 2.2;

/// `at` est dans la carrosserie de la voiture posée en `car`, au cap `heading` (radians, l'avant vers −sin, cos) : une place assise.
fn within(car: [f32; 3], heading: f32, at: [f32; 3]) -> bool {
    let (dx, dy) = (at[0] - car[0], at[1] - car[1]);
    let side = dx * heading.cos() + dy * heading.sin();
    let along = -dx * heading.sin() + dy * heading.cos();
    side.abs() < WITHIN_SIDE_M && along.abs() < WITHIN_ALONG_M
}

/// Le point d'atterrissage d'un saut qui part de la pose : sur place à l'arrêt, devant à la vitesse reçue sinon.
fn landing(p: &Pose) -> [f32; 3] {
    [p.position[0] + p.velocity[0] * JUMP_FLIGHT_S, p.position[1] + p.velocity[1] * JUMP_FLIGHT_S, p.position[2]]
}

/// Un saut ou une escalade en cours : le geste, l'heure de son ordre, si le jeu l'a dit en cours, si le saut simple
/// de secours est parti.
#[derive(Clone, Copy)]
struct Busy {
    kind: u8,
    since: u64,
    seen: bool,
    fallback: bool,
}

/// L'état de mouvement à forcer pour une posture et une allure.
fn motion_state(crouch: bool, gait: Gait) -> u32 {
    match (crouch, gait) {
        (true, Gait::Still) => motion::CROUCH_IDLE,
        (true, Gait::Walk) => motion::CROUCH_WALK,
        (true, _) => motion::CROUCH_RUN,
        (false, Gait::Still) => motion::IDLE,
        (false, Gait::Walk) => motion::WALK,
        (false, Gait::Run) => motion::RUN,
        (false, Gait::Sprint) => motion::SPRINT,
    }
}

struct Fall {
    since: u64,
    /// Le dernier ordre de tomber, ou de rester au sol.
    asked_ms: u64,
    started: bool,
    up: Option<u64>,
}

/// Le temps minimal au sol, redonné toutes les FALL_ASK_MS tant que son joueur y est ; après lui, elle a RISE_MAX_MS pour se
/// relever.
const FALL_HOLD_MS: i32 = 500;
const FALL_ASK_MS: u64 = 150;
const RISE_MAX_MS: u64 = 2500;
const FALL_REFUSED_MS: u64 = 600;

enum State {
    Loading,
    Creating(u64),
    Ready(Ref),
    Failed,
}

/// Le relevé au journal toutes les 5 s : de quoi régler le pilote sur de vraies parties.
#[derive(Default)]
struct Stats {
    since_ms: u64,
    task_count: u32,
    places: u32,
    max_gap: f32,
    /// La part de la hauteur dans l'écart.
    max_height_gap: f32,
    max_speed: f32,
    fastest: Option<Gait>,
    /// Sa propre vitesse, par ses positions.
    last: Option<([f32; 3], u64)>,
    max_own_speed: f32,
    max_rate: f32,
}

/// Une copie que rien ne mène, loin de sa pose : l'angle sous lequel cela se voit, l'écart, et où la remettre.
struct Stray {
    angle: f32,
    gap: f32,
    at: [f32; 3],
    heading: f32,
}

pub struct Puppet {
    model: u32,
    state: State,
    /// Le vrai personnage, qu'un script d'ici a créé et qu'un autre joueur simule maintenant : il ne quitte pas mon jeu avec elle.
    adopted: bool,
    driver: Driver,
    stats: Stats,
    /// Suit le sol, sans la hauteur voulue : la foule des essais, sur un terrain qui n'est pas plat.
    on_ground: bool,
    /// Son tour de naître, que donne le réseau (`births`) : sans lui, elle ne demande pas non plus son modèle. Prête : elle n'attend plus que lui.
    turn: bool,
    ready: bool,
    /// Les gestes de la pose précédente ; le saut ou l'escalade en cours et l'heure de son ordre (pas de tâche de marche
    /// avant sa fin : elle les couperait) ; la prochaine relecture de la posture.
    flags: u8,
    busy: Option<Busy>,
    /// Les créations refaites, et pas avant quand.
    births: u8,
    birth_ms: u64,
    /// Quand le jeu a reçu la demande de sa création.
    asked_ms: u64,
    /// Les demandes de son modèle restées sans réponse.
    model_tries: u8,
    /// Le véhicule où elle monte, et depuis quand ; une prise de la place d'un passant ; le dernier état dit au relevé.
    boarding: Option<(Ref, i8, u64)>,
    pull: Option<Pull>,
    board_said: Option<Boarded>,
    phone: Phone,
    clips: Clips,
    gaze: Gaze,
    /// Son corps est tombé avec celui de son joueur : depuis quand, puis depuis quand son joueur s'est relevé.
    fall: Option<Fall>,
    /// Le coup de mêlée en cours.
    strike_key: u32,
    /// Sa tâche de mêlée est peut-être encore là, à retirer.
    guarding: bool,
    /// Les coups de mêlée demandés, et ceux qu'elle a donnés.
    strikes: u32,
    struck: u32,
    posture_check_ms: u64,
    /// Depuis quand la marionnette doit se relever.
    rising_since: Option<u64>,
    /// Où et quand le joueur a commencé à franchir, pas encore fait par la marionnette.
    climb_at: Option<([f32; 3], u64)>,
    climb_try_ms: u64,
    /// Le dernier endroit où la marionnette a bougé, et quand.
    moved: Option<([f32; 3], u64)>,
    /// Sa place voulue (−1 conducteur), le prochain ordre, la prochaine lecture de place et l'attente du véhicule.
    seat: Option<(Ref, i8)>,
    seat_due_ms: u64,
    seat_check_ms: u64,
    seat_missing: Option<u64>,
    seat_tries: u8,
    leaving_since: Option<u64>,
    /// Sa place tenue ici par un autre : qui, depuis quand ; celui qu'elle signale à l'appelant ; le joueur local déjà dit.
    blocked: Option<(Ref, u64)>,
    blocker: Option<Ref>,
    yielded: bool,
    /// Sa tenue et son arme ; en visée (arme en main) à la pose précédente.
    look: Look,
    /// Invisible ou transparent chez son joueur, et ce qui lui est déjà remis (`EntityMessage::Opacity`).
    opacity: u8,
    shown: u8,
    /// Mouillée ou en sueur par un script chez son joueur (`EntityMessage::Moisture`), et ce qui lui est déjà remis.
    moisture: (u8, u8),
    moisture_shown: (u8, u8),
    /// Sa démarche (`EntityMessage::Style`), les essais qui lui restent (la façon de bouger se charge d'abord ; 0 : prise, ou laissée), et le prochain.
    style: ((u32, f32), u8),
    style_ms: u64,
    /// Figée là où elle est par un script chez son joueur (`EntityMessage::Frozen`), si elle l'est ici, et si, libérée, elle est enfin où il l'a lâchée.
    frozen: bool,
    still: bool,
    arrived: bool,
    /// Le script la tient encore : figée, ou libérée mais pas encore où il l'a lâchée. Sinon, seul un sol qui manque ici la tient.
    scripted: bool,
    footing: Footing,
    aiming: bool,
    hurt: Hurt,
    /// Le point que vise son joueur, s'il est frais (`EntityMessage::Aim`) ; le dernier donné au jeu, et quand.
    aim_target: Option<[f32; 3]>,
    aimed: Option<([f32; 3], u64)>,
    ambient: bool,
    post: Option<Post>,
    /// Depuis quand il ne bouge plus, et où.
    still_since: Option<(u64, [f32; 3])>,
    death_state: Option<Death>,
    respawn_ms: Option<u32>,
    /// Son adresse dans le jeu ; elle reçoit des ordres (la garde des parties, `body::takes_orders`).
    object: Option<u64>,
    orders: bool,
    /// La dernière fois que le jeu l'a dite là.
    exists_ms: u64,
    /// La cadence de marche donnée ; peut-être dans un véhicule (assise, ou en train d'en sortir).
    rate: f32,
    maybe_inside: bool,
    contested: bool,
    props: Props,
    /// Le véhicule sur lequel son joueur est debout, sa copie ici ; où elle y est attachée (vue de lui : place, cap).
    aboard: Option<Ref>,
    moored: Option<(Ref, [f32; 3], f32)>,
    /// Son allure donnée à chaque image (`gait`) : permise, la prise, la dernière demande de prise, les vitesses du modèle.
    smooth: bool,
    grip: Option<Grip>,
    grip_ms: u64,
    /// Elle vient de naître, pas encore posée à sa pose.
    fresh: bool,
    /// Son rail, la dernière demande ; la vitesse du chemin affiché ; elle le suit à ce passage.
    rail: Option<Rail>,
    rail_ms: u64,
    /// La pose de son corps entier, celle de son joueur.
    body: Option<Body>,
    /// Pas pris : réessayé à cette heure.
    body_ms: u64,
    pace: Option<Pace>,
    riding: bool,
    /// Les pas menés au dernier passage ; les passages de suite sans aucun.
    led: u32,
    unled: u8,
    /// Où est le joueur d'ici, et l'écart qu'il voit, à corriger.
    viewer: [f32; 3],
    stray: Option<Stray>,
    /// Arrêtée par un obstacle loin de sa pose, depuis quand.
    blocked_since: Option<u64>,
    /// Le but de sa tâche de marche, déplacé à chaque passage ; celui de l'ordre qui vient de partir.
    goal: Option<Goal>,
    ordered: Option<[f32; 3]>,
    /// Les passages de suite où elle traîne, sa marche égarée.
    slow_passes: u8,
    profile: Option<Profile>,
    /// L'élan de la marche tenue, permis ; le dernier donné.
    kicks: bool,
    kick_ms: u64,
    placed_ms: u64,
    /// Son cap a été suivi à cette heure.
    faced_ms: u64,
    /// L'écart au sol à sa pose au dernier passage, à pied.
    gap: Option<f32>,
    /// Les remises en place et les tâches de marche données (la mesure de la course les lit).
    given: (u32, u32),
    /// L'échelle et le parachute de son joueur ; l'heure du dernier passage, qui date ses annonces.
    air: Air,
    clock_ms: u64,
    /// Ses gestes tenus un instant, au-delà du corps copié.
    steady: Steady,
    /// Son joueur a pris une place du décor (`acts::POSTED`).
    post_told: bool,
}

/// `MACCA_PUPPET_CROUCH_GAIT=1` (l'essai du banc) : accroupie, elle garde aussi la marche tenue, l'état accroupi forcé, au lieu des
/// ordres de marche redonnés.
fn crouch_gait() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("MACCA_PUPPET_CROUCH_GAIT").is_ok_and(|v| v.trim() == "1"))
}

/// Tombée ou morte, son corps copié : plus loin de son joueur, elle y est remise.
const CARRY_M: f32 = 1.0;

/// Un corps pas pris est redemandé après ce temps.
const BODY_AGAIN_MS: u64 = 1000;
/// Une façon de bouger pas encore chargée est redemandée après ce temps, tant de fois.
const STYLE_AGAIN_MS: u64 = 250;
const STYLE_TRIES: u8 = 40;
/// Figée, elle est remise à sa place au-delà de ça : en mètres sur chaque axe, en radians.
const STILL_M: f32 = 0.02;
const STILL_TURN: f32 = 0.03;

/// Un sol, ici, sous elle à cette place ; `depth` : de son pivot à ses pieds ou à ses roues ; `under` : jusqu'où plus bas.
pub(super) fn ground_under(e: Ref, at: [f32; 3], depth: f32, under: f32) -> bool {
    game::ray_hit([at[0], at[1], at[2] + footing::SOUND_UP_M], [at[0], at[1], at[2] - depth - under], e).is_some()
}

impl Puppet {
    /// `model` : l'empreinte joaat du modèle de personnage.
    pub fn new(model: u32) -> Puppet {
        Puppet {
            model,
            state: State::Loading,
            adopted: false,
            driver: Driver::default(),
            stats: Stats::default(),
            on_ground: false,
            turn: true,
            ready: false,
            flags: 0,
            busy: None,
            births: 0,
            birth_ms: 0,
            asked_ms: 0,
            model_tries: 0,
            boarding: None,
            pull: None,
            board_said: None,
            phone: Phone::default(),
            clips: Clips::default(),
            gaze: Gaze::default(),
            fall: None,
            strike_key: 0,
            guarding: false,
            strikes: 0,
            struck: 0,
            posture_check_ms: 0,
            rising_since: None,
            climb_at: None,
            climb_try_ms: 0,
            moved: None,
            seat: None,
            seat_due_ms: 0,
            seat_check_ms: 0,
            seat_missing: None,
            seat_tries: 0,
            leaving_since: None,
            blocked: None,
            blocker: None,
            yielded: false,
            look: Look::default(),
            opacity: u8::MAX,
            shown: u8::MAX,
            moisture: (0, 0),
            moisture_shown: (0, 0),
            style: ((0, 0.0), 0),
            style_ms: 0,
            frozen: false,
            arrived: true,
            still: false,
            scripted: false,
            footing: Footing::default(),
            aiming: false,
            hurt: Hurt::default(),
            aim_target: None,
            aimed: None,
            ambient: false,
            post: None,
            still_since: None,
            death_state: None,
            respawn_ms: None,
            object: None,
            orders: true,
            exists_ms: 0,
            rate: 1.0,
            maybe_inside: false,
            contested: false,
            props: Props::default(),
            aboard: None,
            moored: None,
            smooth: gait::mode() == gait::Mode::On,
            grip: None,
            grip_ms: 0,
            fresh: false,
            rail: None,
            rail_ms: 0,
            body: None,
            body_ms: 0,
            pace: None,
            riding: false,
            led: 0,
            unled: 0,
            viewer: [0.0; 3],
            stray: None,
            blocked_since: None,
            goal: None,
            ordered: None,
            slow_passes: 0,
            profile: None,
            kicks: true,
            kick_ms: 0,
            placed_ms: 0,
            faced_ms: 0,
            gap: None,
            given: (0, 0),
            air: Air::default(),
            clock_ms: 0,
            steady: Steady::default(),
            post_told: false,
        }
    }

    /// Un personnage déjà là, que l'autre joueur mène désormais : préparé comme une copie, il garde sa place et sa tenue.
    pub(super) fn adopt(model: u32, e: Ref) -> Puppet {
        if game::vehicle_of(e).is_none() {
            game::clear_tasks(e);
        }
        game::prepare(e);
        melee::unfriend(e);
        game::hush(e);
        tracing::info!(target: "macca_bridge", "marionnette : un personnage de ce jeu suit maintenant les poses d'un autre joueur");
        let shown = game::opacity(e).unwrap_or(u8::MAX);
        let style = (game::styles::of(e), 0);
        Puppet { state: State::Ready(e), adopted: true, shown, moisture_shown: game::moisture(e).unwrap_or_default(), style, ..Puppet::new(model) }
    }

    /// Sur une échelle ou en parachute.
    pub fn aloft(&self) -> bool {
        self.air.aloft()
    }

    /// La plus grande vitesse au sol d'un chemin qui n'est pas un bond : plus grande en l'air (`driver::pace_within`).
    pub fn pace_max(&self) -> f32 {
        self.air.pace_max().unwrap_or(driver::PACE_MAX)
    }

    /// Où est le joueur d'ici.
    pub fn set_viewer(&mut self, at: [f32; 3]) {
        self.viewer = at;
    }

    /// Assise, posée sur un véhicule ou à terre : elle suit ce qui la porte. Remise en place, elle sortirait de sa voiture.
    fn carried(&self, wanted: &Pose) -> bool {
        self.seat.is_some() || self.maybe_inside || self.moored.is_some() || self.aboard.is_some() || self.death_state.is_some() || wanted.dead
    }

    /// Rien ne la mène : l'angle sous lequel se voit son écart, s'il se voit.
    fn astray(&mut self, gap: f32, wanted: &Pose) {
        let angle = gap / driver::flat_distance(self.viewer, wanted.position).max(SEEN_FROM_M);
        self.stray = (gap > SEEN_M && angle > SEEN_ANGLE).then_some(Stray { angle, gap, at: wanted.position, heading: wanted.heading });
    }

    /// Plus il est grand, plus son écart se voit. Remettre une copie en place coûte au jeu cent fois une lecture : celui qui les mène toutes choisit ([`Puppet::settle`]).
    pub(super) fn stray(&self) -> Option<f32> {
        self.stray.as_ref().map(|s| s.angle)
    }

    /// La remet où est son joueur.
    pub(super) fn settle(&mut self) {
        if let Some((e, s)) = self.entity().zip(self.stray.take()) {
            game::slide(e, s.at, s.heading);
        }
    }

    /// La vitesse du chemin affiché (`driver::pace`) ; `None` : sans rail.
    pub fn set_pace(&mut self, pace: Option<Pace>) {
        self.pace = pace;
    }

    /// Le point que vise son joueur (`None` : devant elle).
    pub fn set_aim(&mut self, target: Option<[f32; 3]>) {
        self.aim_target = target;
    }

    /// Les points qu'elle a perdus depuis le passage d'avant par mes coups, ou par ceux de mes personnages de script (prête seulement).
    pub fn hurt(&mut self, me: Option<Ref>, fighters: &[super::hurt::Fighter], now_ms: u64) -> Option<super::hurt::Blow> {
        let State::Ready(e) = self.state else { return None };
        if self.death_state.is_some() || !self.orders {
            return None;
        }
        let health = game::health(e)?;
        // Rien à changer : la plupart des passages. Sinon, ses parties d'abord (la santé ferme le jeu sans elles).
        if self.hurt.full().is_some_and(|full| health >= full) || !self.object.is_some_and(body::takes_damage) {
            return None;
        }
        // Une explosion et ses feux se comptent chez son joueur, où ils sont refaits.
        let blast = game::coords(e).is_some_and(super::blasts::near) || game::on_fire(e);
        let (me, fighters) = if blast { (None, &[][..]) } else { (me, fighters) };
        // Un coup plus fort que sa santé l'a tuée chez moi : le coup part à son propriétaire, elle attend sa pose.
        if health <= 0 {
            tracing::info!(target: "macca_bridge", "marionnette : morte chez moi");
            self.death_state = Some(Death::Local(now_ms));
            let damage = self.hurt.full().map(|f| f.clamp(1, i32::from(u16::MAX)) as u16);
            return damage.zip(super::hurt::striker(e, me, fighters)).map(|(damage, by)| super::hurt::Blow { damage, by });
        }
        self.hurt.update(e, me, fighters, health)
    }

    /// Morte par sa pose : elle meurt et reste à terre. Morte chez moi seulement : à terre DEATH_WAIT_MS, puis renaît.
    /// Vivante de nouveau (son joueur réapparaît) : renaît. Vrai : rien d'autre à faire à ce passage.
    fn death(&mut self, e: Ref, wanted: &Pose, now_ms: u64) -> bool {
        match (wanted.dead, self.death_state) {
            (false, None) => false,
            (true, None) if !self.object.is_some_and(body::takes_damage) => true,
            (true, None) => {
                game::set_health(e, 0, [0; 2]);
                self.death_state = Some(Death::Confirmed);
                tracing::info!(target: "macca_bridge", "marionnette : morte, sa pose le dit");
                true
            }
            (true, Some(_)) => {
                self.death_state = Some(Death::Confirmed);
                self.carry(e, wanted);
                self.look.disarm(e, now_ms);
                true
            }
            (false, Some(state)) if state.awaiting_confirmation(now_ms) => true,
            (false, Some(_)) => {
                tracing::info!(target: "macca_bridge", "marionnette : vivante pour son joueur, recréée");
                self.remove();
                true
            }
        }
    }

    /// Son joueur est projeté (un choc, une explosion) : elle le suit, en l'air aussi. Son corps montré est déjà à sa place dans le
    /// monde, mais ne s'écarte pas d'elle de plus de 1,5 m (`skeleton::REACH`) : il restait 13 m en arrière.
    fn carry(&self, e: Ref, wanted: &Pose) {
        let away = game::coords(e).map_or(0.0, |at| (0..3).map(|i| (at[i] - wanted.position[i]).powi(2)).sum::<f32>().sqrt());
        if away > CARRY_M && self.body.as_ref().is_some_and(Body::shown) {
            game::slide(e, wanted.position, wanted.heading);
        }
    }

    /// La tenue et l'arme de son joueur (`EntityMessage::Look`).
    pub fn set_look(&mut self, outfit: u32, weapon: u32) {
        self.look.set(outfit, weapon);
    }

    /// Elle montre les poses du corps de son joueur à `shown_ms` ; sans poses neuves, elle garde l'animation du jeu.
    pub fn set_body(&mut self, film: &Arc<Mutex<Film>>, shown_ms: u64) {
        let (State::Ready(e), Some(object), true) = (&self.state, self.object, self.orders) else { return };
        if self.body.is_none() {
            // Un passant n'en reçoit jamais, un animal n'a pas les os : chercher les siens à chaque image coûtait 335 natives en ville.
            if shown_ms < self.body_ms || super::skeleton::silent(film) {
                return;
            }
            self.body = Body::take(*e, object, film);
            self.body_ms = shown_ms + BODY_AGAIN_MS;
        }
        if let Some(body) = &self.body {
            body.set(*e, self.aboard.and_then(super::controls::object), shown_ms);
            // Elle monte ou tire quelqu'un dehors par la tâche du jeu : sinon la pose assise de son joueur se mettait sur elle, à la portière.
            body.pause(self.boarding.is_some());
        }
    }

    /// Son joueur est debout sur ce véhicule-là, ici (`EntityMessage::Aboard`).
    pub fn stand_on(&mut self, vehicle: Option<Ref>) {
        if vehicle != self.aboard {
            tracing::info!(target: "macca_bridge", "marionnette : {}", if vehicle.is_some() { "debout sur un véhicule" } else { "plus sur un véhicule" });
            self.aboard = vehicle;
        }
    }

    /// Un passant, pas un joueur : il peut être posé.
    pub fn set_ambient(&mut self, ambient: bool) {
        self.ambient = ambient;
    }

    /// Posé (assis, au comptoir, sur sa serviette) : elle prend ici le même point du décor que chez son joueur. Le jeu lui fait le même geste, et tient
    /// la place pour occupée : personne n'y renaît. Vrai : rien d'autre à faire. Un passant ; un joueur aussi s'il le dit (`acts::POSTED`), au-delà
    /// de son corps copié (de près, son corps copié fait déjà le geste).
    fn posted(&mut self, e: Ref, wanted: &Pose, copied: bool, now_ms: u64) -> bool {
        let may = (self.ambient || (self.post_told && !copied)) && !self.held_by_a_script();
        // Sur un ascenseur, il ne marche pas, et il n'est pas posé pour autant.
        let still = may && wanted.gait == Gait::Still && wanted.flags == 0 && driver::ground_speed(wanted.velocity) < 0.1 && wanted.velocity[2].abs() < 0.1;
        let here = |at: [f32; 3]| still && (0..3).all(|i| (at[i] - wanted.position[i]).abs() < POST_M);
        let Some(p) = self.post.as_mut().filter(|p| here(p.at)) else {
            // Il se lève, ou il est ailleurs : elle reprend la marche.
            if self.post.take().is_some_and(|p| p.held != Some(false)) {
                game::clear_tasks(e);
                self.driver.wake();
            }
            if !still {
                self.still_since = None;
                return false;
            }
            // Déplacé sans marcher (un script, une plateforme), il n'est pas posé : son temps repart de chaque endroit.
            let (since, _) = *self.still_since.insert(self.still_since.filter(|(_, at)| here(*at)).unwrap_or((now_ms, wanted.position)));
            if now_ms < since + POST_AFTER_MS {
                return false;
            }
            self.post = Some(Post { at: wanted.position, check_ms: now_ms + POST_CHECK_MS, tries: 1, held: None });
            if let Some(rail) = &self.rail {
                rail.set(None, false);
            }
            self.driver.forget_task();
            (self.goal, self.ordered) = (None, None);
            game::crowd::take_nearest_post(e, wanted.position, POST_M);
            return true;
        };
        if now_ms >= p.check_ms && p.held != Some(false) {
            p.check_ms = now_ms + POST_CHECK_MS;
            let has = game::crowd::post(e).is_some_and(|(_, at, _)| driver::flat_distance(at, p.at) < 2.0 * POST_M);
            if has {
                p.held = Some(true);
            } else if p.tries < POST_TRIES {
                p.tries += 1;
                game::crowd::take_nearest_post(e, p.at, POST_M);
            } else {
                // Pas de place du décor ici : il est seulement debout.
                p.held = Some(false);
                game::clear_tasks(e);
                self.driver.wake();
            }
        }
        p.held != Some(false)
    }

    /// Figée, ou prise par un geste de script : elle n'a pas de place à chercher. Elle restait sourde jusqu'à six secondes, et la
    /// copie d'un ennemi né figé sous la rue tombait à −70 m. Déjà assise à sa place, figée ou non, elle y reste.
    fn held_by_a_script(&self) -> bool {
        let settled = self.post.as_ref().is_some_and(|p| p.held == Some(true));
        self.clips.wants_body() || !settled && (self.frozen || self.still)
    }

    /// Debout sur un véhicule : attachée à sa copie, à la place où son joueur est sur le sien. Elle ne glisse plus sur une benne, ni ne
    /// flotte au-dessus d'un pont que d'autres vagues portent. Vrai : rien d'autre à faire.
    fn riding_along(&mut self, e: Ref, wanted: &Pose) -> bool {
        let standing = self.aboard.and_then(|v| Some((v, self.body.as_ref()?.standing()?)));
        let Some((vehicle, (at, turn))) = standing else {
            if let Some((car, ..)) = self.moored.take() {
                game::detach(e);
                // Assise ensuite : sa place dans la voiture suffit. Son joueur déjà assis : elle reste à la portière (posée à sa pose, elle
                // entrait dans la carrosserie, banc prise-1).
                let sitting = || {
                    self.body.as_ref().is_some_and(Body::sitting)
                        || game::coords(car).zip(game::heading(car)).is_some_and(|(at, h)| within(at, h, wanted.position))
                };
                if self.seat.is_none() && self.aboard.is_none() && !sitting() {
                    game::place(e, wanted.position, wanted.heading);
                }
                self.driver.forget_task();
            }
            return false;
        };
        if self.needs_attachment(vehicle, at, turn) {
            self.moored = Some((vehicle, at, turn));
            game::attach(e, vehicle, -1, at, [0.0, 0.0, turn]);
        }
        if let Some(rail) = &self.rail {
            rail.set(None, false);
        }
        true
    }

    fn needs_attachment(&self, vehicle: Ref, at: [f32; 3], turn: f32) -> bool {
        self.moored.is_none_or(|(old, had, yaw)| old != vehicle
            || (0..3).map(|i| (had[i] - at[i]).powi(2)).sum::<f32>() > 0.03 * 0.03
            || driver::angle_to(yaw, turn).abs() > 0.05)
    }

    /// Une arme de son joueur, telle qu'elle est montée : en main, ou rangée sur cet os (`EntityMessage::Weapon`).
    pub fn set_build(&mut self, bone: u32, build: macca_sync::WeaponBuild) {
        if bone == 0 {
            return self.look.set_build(build);
        }
        self.props.want_build(bone, build);
        self.look.learn(build);
    }

    /// Ce que porte un autre personnage, lu ici même (les bancs).
    pub fn set_carried(&mut self, all: &[(macca_sync::HeldItem, macca_sync::WeaponBuild)]) {
        all.iter().for_each(|(item, build)| self.set_build(item.bone, *build));
        self.set_held(super::held::pack(all));
    }

    /// Annonce datée reçue en avance. Aucune création ni attache avant `set_held`.
    pub(super) fn prepare_held(&self, held: macca_sync::Held) {
        self.props.prepare(&held);
    }

    /// Les objets que tient son joueur (`EntityMessage::Held`).
    pub fn set_held(&mut self, held: macca_sync::Held) {
        self.props.want(held);
    }

    pub(super) fn present_held(&mut self, held: macca_sync::Held, announced: bool, at_ms: Option<u32>) {
        if announced { self.props.announce(held, at_ms); } else { self.props.want(held); }
    }

    #[cfg(test)]
    pub(super) fn test_props(&mut self) -> &mut Props {
        &mut self.props
    }

    /// L'animation qu'un script fait jouer à son joueur (`EntityMessage::Clip`).
    pub fn clip(&mut self, clip: macca_sync::Clip, now_ms: u64) {
        self.clips.want(clip, now_ms);
    }

    pub fn schedule_clips(&mut self, at: u32, pair: macca_sync::ClipPair) {
        if self.respawn_ms.is_none_or(|since| at.wrapping_sub(since) as i32 >= 0) {
            self.clips.schedule(at, pair);
        }
    }

    pub(super) fn respawn(&mut self, since: u32) {
        let clips = self.clips.after_respawn(since);
        self.remove();
        self.clips = clips;
        self.respawn_ms = Some(since);
        self.body_ms = 0;
        self.phone.recreate();
    }

    pub fn present_clips(&mut self, shown: u64, now_ms: u64) {
        self.clips.present(shown, now_ms);
    }

    #[cfg(test)]
    pub(super) fn pending_actions(&self) -> (bool, bool) {
        (self.phone.out(), self.clips.pending())
    }

    /// Un geste ponctuel de son joueur (`EntityMessage::Act`).
    pub fn act(&mut self, act: u8) {
        if self.air.tell(act, self.clock_ms) {
            return;
        }
        if matches!(act, macca_sync::acts::POSTED | macca_sync::acts::POSTED_OFF) {
            self.post_told = act == macca_sync::acts::POSTED;
            return;
        }
        if let Some(mode) = macca_sync::acts::phone_mode(act) {
            self.phone.want(mode);
        }
        if let State::Ready(e) = self.state
            && act == macca_sync::acts::RELOAD
        {
            self.look.reload(e);
        }
    }

    /// Vrai tant que son corps est tombé, avec celui de son joueur, ou se relève : aucun ordre, qui couperait le geste. Elle part
    /// avec l'élan de son joueur, reste au sol tant qu'il y est, et se relève avec lui, sur son rail.
    fn falling(&mut self, e: Ref, current: [f32; 3], wanted: &Pose, now_ms: u64) -> bool {
        let down = wanted.flags & macca_sync::flags::RAGDOLL != 0;
        // Son corps fait déjà la chute de son joueur, à sa place dans le monde : elle reste sur son rail. Tombée pour de vrai,
        // elle dérivait de 0,2 à 1,1 m.
        let copied = self.body.as_ref().is_some_and(Body::shown);
        // Le corps recopié d'un passant arrive un instant après l'annonce de sa chute : il la joue mieux qu'elle.
        if copied && self.fall.as_ref().is_some_and(|f| !f.started) {
            game::set_can_fall(e, false);
            self.fall = None;
        }
        if self.fall.is_none() {
            if !down || copied {
                if down {
                    self.carry(e, wanted);
                }
                return false;
            }
            game::set_can_fall(e, true);
            // En marche, son ordre passait avant : elle tombait 0,9 s après son joueur.
            game::clear_tasks(e);
            if let Some(rail) = &self.rail {
                rail.set(None, false);
            }
            (self.busy, self.riding) = (None, false);
            self.driver.forget_task();
            tracing::info!(target: "macca_bridge", "marionnette : son joueur tombe");
            self.fall = Some(Fall { since: now_ms, asked_ms: 0, started: false, up: None });
        }
        let Some(fall) = self.fall.as_mut() else { return false };
        let fallen = game::fallen(e);
        if down && fall.up.is_none() {
            if now_ms >= fall.asked_ms + FALL_ASK_MS {
                fall.asked_ms = now_ms;
                if fallen { game::hold_down(e, FALL_HOLD_MS) } else if !fall.started { game::fall(e, FALL_HOLD_MS); }
            }
            if fallen && !fall.started {
                fall.started = true;
                if let Some(pace) = self.pace {
                    game::set_velocity(e, pace.velocity);
                }
            }
            // Refusée par le jeu : elle suit son joueur debout plutôt que de rester là.
            return fall.started || now_ms < fall.since + FALL_REFUSED_MS;
        }
        let up = *fall.up.get_or_insert_with(|| {
            game::let_rise(e);
            if fallen {
                game::rise(e);
            }
            now_ms
        });
        let late = now_ms >= up + RISE_MAX_MS;
        if !late && (fallen || game::rising(e)) {
            if !fallen {
                self.ride(e, current, wanted, Lead::Ground, now_ms);
            }
            return true;
        }
        tracing::info!(target: "macca_bridge", "marionnette : debout {} ms après son joueur, à {:.1} m de lui{}", now_ms - up, driver::flat_distance(current, wanted.position), if late { " (d'office)" } else { "" });
        // Interdire la chute rend aussi son corps à la marche, s'il est encore tombé.
        game::set_can_fall(e, false);
        self.fall = None;
        self.driver.wake();
        false
    }

    /// Le coup de mêlée de son joueur, vers `target`. Il ne blesse personne ici : la santé perdue vient du réseau.
    /// Faux : elle ne peut pas le donner.
    pub fn strike(&mut self, target: Ref, key: u32, now_ms: u64) -> bool {
        let State::Ready(e) = self.state else { return false };
        let near = game::coords(e).zip(game::coords(target)).is_some_and(|(a, b)| driver::flat_distance(a, b) <= STRIKE_REACH_M);
        if !self.orders || self.death_state.is_some() || self.seat.is_some() || !near {
            tracing::info!(target: "macca_bridge", "marionnette : coup de mêlée laissé (ordres {}, proche {near})", self.orders);
            return false;
        }
        let Some(key) = melee::playable(key) else {
            tracing::info!(target: "macca_bridge", "marionnette : coup de mêlée {key:#x} laissé, pas un coup à donner");
            return false;
        };
        // Le coup d'avant, coupé par celui-ci, a été donné aussi.
        self.struck += u32::from(self.busy.as_ref().is_some_and(|b| b.kind == STRIKE && b.seen));
        melee::strike(e, Some(target), key);
        self.busy = Some(Busy { kind: STRIKE, since: now_ms, seen: false, fallback: false });
        self.strike_key = key;
        self.strikes += 1;
        true
    }

    /// Vrai tant qu'elle frappe : ni marche ni demi-tour, qui couperaient son coup. Au bout, sa tâche de mêlée est retirée
    /// tout de suite : laissée, l'IA du jeu continuait le combat à sa façon.
    fn striking(&mut self, e: Ref, current: [f32; 3], wanted: &Pose, now_ms: u64) -> bool {
        if let Some(b) = self.busy.as_mut().filter(|b| b.kind == STRIKE) {
            let going = self.object.and_then(melee::current).is_some_and(|(_, key)| key == self.strike_key);
            b.seen |= going;
            let age = now_ms.saturating_sub(b.since);
            let over = age >= STRIKE_MAX_MS || (!going && (b.seen || age >= STRIKE_REFUSED_MS));
            if !over && driver::flat_distance(current, wanted.position) <= driver::TELEPORT_DISTANCE {
                if let Some(grip) = self.grip.as_mut() {
                    grip.set(None);
                }
                return true;
            }
            self.struck += u32::from(b.seen);
            tracing::info!(target: "macca_bridge", "marionnette : coup de mêlée {} en {age} ms ({} sur {})", if b.seen { "donné" } else { "refusé" }, self.struck, self.strikes);
            (self.busy, self.guarding) = (None, true);
        }
        if self.guarding {
            // (Quand elle encaisse, la tâche est la sienne de victime : laissée.)
            self.guarding = self.object.and_then(melee::state).is_some_and(|s| s != melee::VICTIM);
            if self.guarding {
                game::stop(e, wanted.heading);
                self.driver.forget_task();
                return true;
            }
        }
        false
    }

    /// Son joueur commence à monter dans `vehicle` : elle y monte aussi, avec l'animation du jeu.
    pub fn board(&mut self, vehicle: Ref, seat: i8, now_ms: u64) {
        let State::Ready(e) = self.state else { return };
        let near = || game::coords(e).zip(game::coords(vehicle)).is_some_and(|(a, b)| driver::flat_distance(a, b) <= BOARD_REACH_M);
        if !self.can_board(near, || game::vehicle_of(e).is_some()) {
            return;
        }
        self.unmoor(e);
        game::enter_vehicle(e, vehicle, seat, BOARD_MS as i32);
        (self.boarding, self.pull) = (Some((vehicle, seat, now_ms)), None);
        tracing::info!(target: "macca_bridge", "marionnette : elle monte dans un véhicule (place {seat})");
    }

    /// Son joueur a pris chez lui la place `seat` qu'un passant de ma population tient ici (`EntityMessage::Evict`) : elle l'en tire
    /// avec la prise du jeu, puis s'assoit. Faux : elle ne peut pas (trop loin, pas encore là) ; à l'appelant de faire descendre le passant.
    pub fn pull(&mut self, vehicle: Ref, seat: i8, now_ms: u64) -> bool {
        let State::Ready(e) = self.state else { return false };
        if self.pull.is_some() && self.boarding.is_some_and(|(v, s, _)| (v, s) == (vehicle, seat)) {
            return true;
        }
        let near = || game::coords(e).zip(game::coords(vehicle)).is_some_and(|(a, b)| driver::flat_distance(a, b) <= BOARD_REACH_M);
        if !self.can_pull(vehicle, seat, near, || game::vehicle_of(e).is_some()) {
            return false;
        }
        self.unmoor(e);
        game::enter_vehicle_with(e, vehicle, seat, PULL_TASK_MS, PULL_FLAGS);
        (self.boarding, self.pull, self.board_said) = (Some((vehicle, seat, now_ms)), Some(Pull::default()), None);
        tracing::info!(target: "macca_bridge", "marionnette : elle tire le passant de la place {seat}, par la prise du jeu");
        true
    }

    /// La place que le serveur lui donne peut déjà être dite (le même lot) ; jamais depuis un autre véhicule.
    fn can_pull(&self, vehicle: Ref, seat: i8, near: impl FnOnce() -> bool, inside: impl FnOnce() -> bool) -> bool {
        self.orders && self.death_state.is_none() && self.seat.is_none_or(|p| p == (vehicle, seat)) && near() && !inside()
    }

    /// Détachée du véhicule où son corps copié la tenait à la portière : la tâche du jeu part d'une marionnette libre.
    fn unmoor(&mut self, e: Ref) {
        if self.moored.take().is_some() {
            game::detach(e);
        }
        self.aboard = None;
    }

    fn can_board(&self, near: impl FnOnce() -> bool, still_inside: impl FnOnce() -> bool) -> bool {
        // Une sortie et la demande suivante peuvent être lues ensemble. Ne pas
        // donner une tâche de montée à une copie encore dans l'ancien véhicule.
        self.orders && self.death_state.is_none() && self.seat.is_none() && near() && (!self.maybe_inside || !still_inside())
    }

    /// Elle prend ma place, par la tâche du jeu.
    pub fn boards(&self) -> bool {
        self.boarding.is_some()
    }

    /// Une sortie explicitement confirmée met fin à l'attente du siège, même
    /// si le jeu a déjà commencé la montée. Vérifier ensuite l'occupation réelle.
    pub(super) fn cancel_boarding(&mut self) {
        // Clore la place dès la sortie fiable. À la fin du lot reçu, la même
        // place peut déjà être redemandée. La sortie physique reste à vérifier.
        self.sit(None);
        if self.boards() {
            self.finish_boarding(true);
        }
    }

    /// Vrai tant qu'elle monte : pas de marche, et pas de place imposée. Le véhicule qui part, son joueur qui s'éloigne ou
    /// BOARD_MS y mettent fin ; la tâche du jeu encore en cours, BOARD_BUSY_MS seulement.
    fn boarding(&mut self, e: Ref, wanted: &Pose, now_ms: u64) -> bool {
        let Some((vehicle, seat, since)) = self.boarding else { return false };
        let gone = match (game::coords(vehicle), game::velocity(vehicle)) {
            (Some(at), Some(v)) => driver::ground_speed(v) > BOARD_SPEED || (self.seat.is_none() && driver::flat_distance(at, wanted.position) > BOARD_REACH_M),
            _ => true,
        };
        let inside = game::vehicle_of(e);
        let me = game::player_ped();
        let b = Boarded {
            gone,
            there: inside == Some(vehicle),
            busy: ENTER_TASKS.iter().any(|&t| game::task_active(e, t)) || game::ride::jacking(e),
            other: game::ride::occupant(vehicle, seat).filter(|&o| o != e && Some(o) != me),
        };
        self.say_boarding(e, b, now_ms.saturating_sub(since));
        match self.board_step(b, now_ms) {
            BoardStep::Wait => true,
            BoardStep::Again => {
                game::enter_vehicle_with(e, vehicle, seat, PULL_TASK_MS, PULL_FLAGS);
                tracing::info!(target: "macca_bridge", "marionnette : la place {seat} est libre, elle y monte");
                true
            }
            BoardStep::Done => {
                self.finish_boarding(inside.is_some());
                false
            }
        }
    }

    /// Ce que devient la montée à ce passage. Une prise qui n'a pas commencé en PULL_START_MS rend le passant à l'appelant
    /// (`take_blocker`, il descend seul), puis la montée est redonnée sur la place libérée.
    fn board_step(&mut self, b: Boarded, now_ms: u64) -> BoardStep {
        let Some((_, _, since)) = self.boarding else { return BoardStep::Done };
        if let Some(pull) = &mut self.pull {
            pull.started |= b.busy;
            if !pull.started && !pull.handed && now_ms >= since + PULL_START_MS && let Some(o) = b.other {
                pull.handed = true;
                self.blocker = Some(o);
            }
            if pull.handed && !pull.again && b.other.is_none() && !b.busy && !b.there {
                pull.again = true;
                return BoardStep::Again;
            }
        }
        // Assise avant que la place de son joueur soit dite : elle attend là, sinon elle redescendrait.
        let wait = !b.gone
            && if b.busy {
                now_ms < since + BOARD_BUSY_MS
            } else if b.there {
                self.seat.is_none() && now_ms < since + BOARD_MS + BOARD_GRACE_MS
            } else {
                now_ms < since + if self.pull.is_some() { BOARD_BUSY_MS } else { BOARD_MS }
            };
        if wait { BoardStep::Wait } else { BoardStep::Done }
    }

    /// `MACCA_SEAT_TRACE` : chaque changement de la montée au journal (la tâche, la place, l'occupant).
    fn say_boarding(&mut self, e: Ref, b: Boarded, elapsed: u64) {
        if !super::ride::tracing_on() || self.board_said == Some(b) {
            return;
        }
        self.board_said = Some(b);
        // Sans tâche de montée, la lecture de la place visée plante sur une partie des personnages.
        let entering = if b.busy { game::entering(e).map(|(_, s)| s) } else { None };
        tracing::info!(
            target: "macca_bridge",
            "places : montée +{elapsed} ms : tâche {}, prise {}, dedans {}, place {:?}, entre {entering:?}, occupant {}, le véhicule part {}{}",
            b.busy, game::ride::jacking(e), b.there, game::seat(e), b.other.map_or("aucun".to_owned(), |o| format!("{:x}", o[1])), b.gone,
            self.pull.map_or(String::new(), |p| format!(", prise d'un passant {p:?}")),
        );
    }

    fn finish_boarding(&mut self, there: bool) {
        (self.boarding, self.pull, self.board_said) = (None, None, None);
        // La tâche du jeu peut avoir réussi avant que la place soit refusée.
        // Passer par seated pour en descendre avant de redonner la marche.
        self.maybe_inside |= there;
        if self.seat.is_none() {
            // Son joueur y a renoncé, ou sa place n'est pas encore dite : la marche reprend.
            self.driver.wake();
        }
    }

    /// Les pièces de vêtement de son joueur (`EntityMessage::Clothes`).
    pub fn set_clothes(&mut self, pieces: &[(u32, u32)]) {
        self.look.set_pieces(pieces);
    }

    /// Invisible (0) ou transparent chez son joueur (`EntityMessage::Opacity`).
    pub fn set_opacity(&mut self, alpha: u8) {
        self.opacity = alpha;
    }

    /// Sa mouillure et sa sueur posées par un script chez son joueur (`EntityMessage::Moisture`).
    pub fn set_moisture(&mut self, moisture: (u8, u8)) {
        self.moisture = moisture;
    }

    /// La démarche qu'un script a donnée à l'original (`EntityMessage::Style`).
    pub fn set_style(&mut self, style: (u32, f32)) {
        if self.style.0 != style {
            (self.style, self.style_ms) = ((style, STYLE_TRIES), 0);
        }
    }

    /// Figée par un script chez son joueur, ou rendue à la physique (`EntityMessage::Frozen`). `arrived` : la place montrée est celle où il l'a lâchée.
    pub fn set_frozen(&mut self, frozen: bool, arrived: bool) {
        (self.frozen, self.arrived) = (frozen, arrived);
    }

    /// Figée ici aussi : à la place exacte de l'original, que rien ne la porte ou non. De même celle dont le sol manque ici, à sa pose. Faux : elle vit comme les autres.
    fn stands_still(&mut self, e: Ref, current: [f32; 3], wanted: &Pose, now_ms: u64) -> bool {
        // Libérée trop tôt, elle tomberait de l'ancienne place.
        self.scripted = self.frozen || self.scripted && !self.arrived;
        // Figée par un script, elle ne cherche plus de sol, et ne reste pas tenue après coup.
        let was = self.footing.held();
        let footless = self.footing.holds(current, wanted.position, !self.scripted && footing::stands(wanted), false, now_ms, || ground_under(e, wanted.position, footing::FEET_M, footing::SOUND_UNDER_M));
        let still = self.scripted || footless;
        if footless != was && !self.scripted {
            tracing::info!(target: "macca_bridge", "marionnette : {}", if footless { "rien ne la porte ici, tenue à sa pose" } else { "le sol est là, rendue à ses pas" });
        }
        if still != self.still {
            game::freeze(e, still);
            self.still = still;
        }
        if !self.still {
            return false;
        }
        if let Some(rail) = &self.rail {
            rail.set(None, false);
        }
        self.driver.forget_task();
        (self.goal, self.ordered) = (None, None);
        if footless {
            // Elle marche sur ce qui n'est pas là : chaque remise en place coûte, elles vont à l'écart qui se voit.
            self.astray(current.iter().zip(wanted.position).map(|(a, b)| (a - b).powi(2)).sum::<f32>().sqrt(), wanted);
            return true;
        }
        let turned = game::heading(e).is_none_or(|h| driver::angle_gap(h, wanted.heading) > STILL_TURN);
        if turned || current.iter().zip(wanted.position).any(|(a, b)| (a - b).abs() > STILL_M) {
            game::slide(e, wanted.position, wanted.heading);
        }
        true
    }

    /// Le reste de l'apparence de son joueur (`EntityMessage::Appearance`).
    pub fn set_appearance<'a>(&mut self, pieces: impl Iterator<Item = &'a (u32, u32)> + Clone) {
        self.look.set_appearance(pieces);
    }

    /// Pas encore créée dans le jeu.
    pub fn waiting(&self) -> bool {
        matches!(self.state, State::Loading) && self.seat_missing.is_none()
    }

    /// Ce qu'elle attend pour naître. Assise dans une voiture pas encore là, son modèle se charge déjà.
    pub fn stage(&self) -> Option<Stage> {
        if !matches!(self.state, State::Loading) {
            return None;
        }
        match models::status(self.model) {
            models::Status::Nothing => Some(Stage::ToAsk(self.model)),
            models::Status::Pending => (self.model_tries == 0).then_some(Stage::Loading(self.model)),
            _ => (self.ready && self.waiting()).then_some(Stage::Ready),
        }
    }

    /// Pas encore créée. Elle peut déjà avoir reçu le téléphone et des clips.
    pub(super) fn resolve_model(&mut self, model: u32) {
        debug_assert!(self.waiting());
        self.model = model;
    }

    /// Son allure donnée à chaque image, ou les trois allures des tâches (les essais comparent).
    pub fn set_smooth(&mut self, smooth: bool) {
        self.smooth = smooth;
    }

    pub fn set_kicks(&mut self, kicks: bool) {
        self.kicks = kicks;
    }

    /// Les demandes d'allure vues et remplacées depuis le dernier appel (essais).
    pub fn gait_counts(&self) -> Option<(u32, u32)> {
        self.grip.as_ref().map(Grip::counts)
    }

    /// L'allure et le cap tenus (essais).
    pub fn walk(&self) -> Option<(f32, f32)> {
        self.grip.as_ref().and_then(Grip::walk)
    }

    /// Pour les relevés (`MACCA_PUPPET_TRACE`) : sa place et la vitesse que dit le jeu, sur son rail ou non, les pas menés, son geste,
    /// la vitesse du chemin.
    pub fn trace(&self) -> Option<String> {
        let State::Ready(e) = self.state else { return None };
        let (p, v) = (game::coords(e)?, game::velocity(e)?);
        let pace = self.pace.map_or(-1.0, |p| driver::ground_speed(p.velocity));
        let busy = self.busy.map_or(0, |b| b.kind);
        Some(format!("{:.3}\t{:.3}\t{:.3}\t{:.2}\t{}\t{}\t{busy}\t{pace:.2}", p[0], p[1], p[2], driver::ground_speed(v), u8::from(self.riding), self.led))
    }

    /// Son écart à sa pose à ce passage (à pied seulement), une fois.
    pub fn take_gap(&mut self) -> Option<f32> {
        self.gap.take()
    }

    pub fn given(&self) -> (u32, u32) {
        self.given
    }

    pub fn set_turn(&mut self, turn: bool) {
        self.turn = turn;
    }

    pub fn follow_ground(mut self) -> Puppet {
        self.on_ground = true;
        self
    }

    /// La place est connue mais le véhicule n'a pas de copie. Ne pas créer
    /// l'occupant à pied ni rejouer une descente pendant cette attente.
    pub(super) fn wait_for_vehicle(&mut self, now_ms: u64) {
        self.turn = false;
        let since = *self.seat_missing.get_or_insert(now_ms);
        if self.retire_unseated(now_ms.saturating_sub(since)) {
            self.recreate_copy();
            self.seat_missing = Some(since);
        }
    }

    fn retire_unseated(&self, elapsed: u64) -> bool {
        matches!(self.state, State::Creating(_)) || (matches!(self.state, State::Ready(_))
            && (self.seat.is_none() || elapsed >= SEAT_GRACE_MS))
    }

    /// Sa place dans un véhicule d'ici (`EntityMessage::Seat`) ; `None` : à pied.
    pub fn sit(&mut self, seat: Option<(Ref, i8)>) {
        if self.seat_missing.take().is_some() {
            self.seat_check_ms = 0;
        }
        if self.seat != seat {
            (self.seat_due_ms, self.seat_check_ms, self.seat_tries, self.leaving_since, self.contested) = (0, 0, 0, None, false);
            (self.blocked, self.blocker, self.yielded) = (None, None, false);
            if let Some(place) = seat && self.boarding.is_some_and(|(v, s, _)| (v, s) != place) {
                (self.boarding, self.pull, self.board_said) = (None, None, None);
            }
            match seat {
                Some((_, place)) => tracing::info!(target: "macca_bridge", "marionnette : assise dans un véhicule (place {place})"),
                None => tracing::info!(target: "macca_bridge", "marionnette : elle descend de son véhicule"),
            }
        }
        self.seat = seat;
    }

    pub fn entity(&self) -> Option<Ref> {
        match self.state {
            State::Ready(e) => Some(e),
            _ => None,
        }
    }

    /// Celui qui tient sa place ici depuis SEAT_BLOCKED_MS (ni moi, ni elle), une fois : l'appelant le sort s'il est à lui.
    pub(super) fn take_blocker(&mut self) -> Option<Ref> {
        self.blocker.take()
    }

    /// Un passage : avance la création, puis applique l'ordre du pilote pour `wanted`.
    pub fn update(&mut self, wanted: &Pose, now_ms: u64) {
        self.update_from(wanted, now_ms, wanted.time_ms);
        if self.stray.as_ref().is_some_and(|s| s.gap > BENCH_M) {
            self.settle();
        }
    }

    /// `latest_ms` date la dernière pose reçue sur l'horloge de scène.
    pub(super) fn update_from(&mut self, wanted: &Pose, now_ms: u64, latest_ms: u64) {
        self.clock_ms = now_ms;
        self.ready = false;
        self.stray = None;
        if matches!(self.state, State::Loading | State::Creating(_)) {
            self.clips.prepare(now_ms);
        }
        match self.state {
            State::Loading => match models::status(self.model) {
                models::Status::Nothing if !self.turn => {}
                models::Status::Nothing => models::ask(self.model),
                models::Status::Loaded if now_ms < self.birth_ms => {}
                models::Status::Loaded if !self.turn || !super::may_create() => self.ready = true,
                models::Status::Loaded => match models::resolve(self.model) {
                    Ok(m) => {
                        // Ce qui la portera l'emmènera : rien à deviner.
                        let at = if self.carried(wanted) { wanted.position } else { birthplace(wanted, BIRTH_TOOK_MS.load(Relaxed)) };
                        self.asked_ms = now_ms;
                        self.state = State::Creating(tasks::create_ped(m.id, at, wanted.heading));
                    }
                    Err(e) => self.fail(&format!("{e:?}")),
                },
                // Un disque lent : redemandé, au lieu de laisser son joueur invisible.
                models::Status::Failure(models::ModelError::Delay) if self.model_tries < super::MODEL_TRIES => {
                    self.model_tries += 1;
                    models::ask(self.model);
                }
                models::Status::Failure(e) => self.fail(&format!("{e:?}")),
                models::Status::Pending => {}
            },
            State::Creating(task) => match tasks::status(task) {
                Some(tasks::Status::Done(e)) => {
                    if !game::prepare(e) {
                        tracing::warn!(target: "macca_bridge", "marionnette : sans l'attente du sol (native absente)");
                    }
                    melee::unfriend(e);
                    game::hush(e);
                    if !self.ambient {
                        super::ride::flag_puppet(e);
                    }
                    tracing::info!(target: "macca_bridge", "marionnette créée");
                    self.look.reset();
                    self.hurt.reset();
                    self.births = 0;
                    self.fresh = true;
                    self.shown = u8::MAX;
                    self.moisture_shown = (0, 0);
                    (self.still, self.scripted, self.footing) = (false, false, Footing::default());
                    self.style.1 = if self.style.0 == (0, 0.0) { 0 } else { STYLE_TRIES };
                    self.state = State::Ready(e);
                    let took = now_ms.saturating_sub(self.asked_ms).min(u64::from(AHEAD_MAX_MS)) as u32;
                    BIRTH_TOOK_MS.store((BIRTH_TOOK_MS.load(Relaxed) * 3 + took) / 4, Relaxed);
                    // Dès cette image, et pas à la suivante : elle se montrerait à côté.
                    if !self.carried(wanted) && game::coords(e).is_some_and(|c| driver::flat_distance(c, wanted.position) > BIRTH_GAP_M) {
                        game::slide(e, wanted.position, wanted.heading);
                    }
                }
                Some(tasks::Status::Failure(e)) => self.try_again(e, now_ms),
                Some(tasks::Status::Pending) => {}
                None => self.try_again("tâche de création perdue", now_ms),
            },
            State::Ready(e) => {
                let part = super::cost::section("· · a ordres");
                // Supprimée par le jeu lui-même : sans cette question, son joueur restait invisible.
                if now_ms >= self.exists_ms + EXISTS_EVERY_MS {
                    self.exists_ms = now_ms;
                    if !game::exists(e) {
                        tracing::info!(target: "macca_bridge", "marionnette : plus là dans le jeu, recréée");
                        self.recreate_copy();
                        return;
                    }
                }
                if self.object.is_none() {
                    self.object = body::ped_of(e);
                }
                let orders = self.object.is_some_and(body::takes_orders);
                if orders != self.orders {
                    self.orders = orders;
                    if !orders {
                        self.clips.suspend();
                        self.body_ms = 0;
                    }
                    tracing::info!(target: "macca_bridge", "marionnette : {}", if orders { "reçoit de nouveau des ordres" } else { "simplifiée par le jeu (loin ?) : plus aucun ordre" });
                }
                if !orders {
                    (self.grip, self.goal, self.body, self.busy) = (None, None, None, None);
                    // Aucun ordre (il fermerait le jeu). Tant qu'il lui laisse sa physique, son rail la mène encore ; ensuite, elle se pose dès que son écart se voit.
                    if let Some(c) = game::coords(e) {
                        if !self.carried(wanted) && self.stands_still(e, c, wanted, now_ms) {
                            return;
                        }
                        if driver::flat_distance(c, wanted.position) > driver::TELEPORT_DISTANCE {
                            game::place(e, wanted.position, wanted.heading);
                        } else {
                            self.lead(e, c, wanted, self.pace.filter(|_| !self.carried(wanted)), false, now_ms);
                        }
                    }
                    return;
                }
                if self.death(e, wanted, now_ms) {
                    return;
                }
                drop(part);
                let part = super::cost::section("· · b apparence");
                // Sa main fait déjà le geste de son joueur : l'arme y vient d'un coup.
                let copied = self.body.as_ref().is_some_and(Body::shown);
                let hurry = wanted.flags & (AIM | SHOOT) != 0 || copied;
                self.look.update(e, hurry, now_ms);
                if self.shown != self.opacity {
                    game::set_opacity(e, self.opacity);
                    // Ce qu'elle tient est à part : rien ne flotte à sa place.
                    if self.opacity == 0 {
                        self.props.clear();
                    }
                    self.shown = self.opacity;
                }
                if self.moisture_shown != self.moisture {
                    game::set_moisture(e, self.moisture.0, self.moisture.1);
                    self.moisture_shown = self.moisture;
                }
                if self.style.1 > 0 && now_ms >= self.style_ms {
                    let ((motion, pace), left) = self.style;
                    self.style.1 = if game::styles::give(e, motion, pace) { 0 } else { left - 1 };
                    self.style_ms = now_ms + STYLE_AGAIN_MS;
                }
                drop(part);
                let part = super::cost::section("· · c objets");
                if self.opacity != 0 {
                    self.props.update(e, self.phone.out() && !copied, now_ms);
                }
                drop(part);
                let part = super::cost::section("· · d assise, chute");
                if self.riding_along(e, wanted) {
                    return;
                }
                let boarding = self.boarding(e, wanted, now_ms);
                if boarding || self.seated(e, wanted, copied, now_ms) {
                    self.fresh = false;
                    // Le dernier essai peut venir de retirer l'ancienne copie.
                    if self.entity() != Some(e) {
                        return;
                    }
                    // De son siège, son corps copié vise déjà : il ne manque que les coups.
                    if !boarding {
                        let aim = self.aim_target.unwrap_or_else(|| look::aim_point(wanted.position, wanted.heading));
                        self.look.shoot(e, aim, wanted.flags & SHOOT != 0, now_ms);
                    }
                    if let Some(rail) = &self.rail {
                        rail.set(None, false);
                    }
                    return;
                }
                if self.posted(e, wanted, copied, now_ms) {
                    self.clips.update(e, copied, now_ms);
                    return;
                }
                let Some(mut current) = game::coords(e) else { return };
                let gap = driver::flat_distance(current, wanted.position);
                self.gap = Some(gap);
                if std::mem::take(&mut self.fresh) && gap > BIRTH_GAP_M {
                    game::slide(e, wanted.position, wanted.heading);
                    current = wanted.position;
                }
                if self.stands_still(e, current, wanted, now_ms) {
                    self.clips.update(e, copied, now_ms);
                    return;
                }
                if self.falling(e, current, wanted, now_ms) {
                    return;
                }
                let lead = self.air_step(e, wanted, copied, latest_ms, now_ms);
                let carried = copied && self.phone.out() && self.props.phone();
                self.phone.update(e, copied, carried, now_ms);
                drop(part);
                let part = super::cost::section("· · e rail");
                self.ride(e, current, wanted, lead, now_ms);
                drop(part);
                let part = super::cost::section("· · f clips, mêlée");
                self.clips.update(e, copied, now_ms);
                if self.clips.holds_body() {
                    // Une marche redonnée couperait le clip ; son rail la tient à sa place. Trop loin, il l'a lâchée : elle y est remise sans perdre son geste. Elle restait à quatre ou
                    // cinq mètres tant qu'il durait (la course d'un ennemi, prise à sa naissance).
                    if self.driver.out_of_reach(current, wanted, now_ms) {
                        self.given.0 += 1;
                        (self.kick_ms, self.placed_ms) = (0, now_ms);
                        game::slide(e, wanted.position, wanted.heading);
                    }
                    self.driver.forget_task();
                    (self.goal, self.ordered) = (None, None);
                    return;
                }
                if self.air.aloft() {
                    self.fly(e, current, wanted, lead, now_ms);
                    return;
                }
                if self.striking(e, current, wanted, now_ms) {
                    return;
                }
                drop(part);
                let _part = super::cost::section("· · g marche");
                let foot;
                let wanted = if self.busy.is_none() && self.climb_at.is_none() {
                    foot = self.driver.foot_target(current, wanted, latest_ms);
                    &foot
                } else {
                    wanted
                };
                let on_ground;
                let wanted = if self.on_ground {
                    on_ground = Pose { position: [wanted.position[0], wanted.position[1], current[2]], ..*wanted };
                    &on_ground
                } else {
                    wanted
                };
                // Au-delà du corps copié, une visée, un accroupi ou une allure perdus le temps d'un paquet sont tenus : chaque
                // ordre de marche redonné la presque arrêtait. Les joueurs seulement : la population ne change pas.
                let steady;
                let wanted = if copied || self.ambient {
                    self.steady = Steady::default();
                    wanted
                } else {
                    steady = self.steady.apply(wanted, now_ms);
                    &steady
                };
                // En visée, arme en main : la marche (ou l'arrêt) se fait en visant devant elle ; la visée qui commence
                // ou finit redonne une tâche tout de suite.
                let aiming = wanted.flags & AIM != 0 && self.look.armed();
                if aiming != self.aiming {
                    // La visée à l'arrêt est sans fin : seule une autre tâche la termine.
                    self.driver.wake();
                    self.aiming = aiming;
                    tracing::info!(target: "macca_bridge", "marionnette : {}", if aiming { "elle vise" } else { "elle ne vise plus" });
                }
                self.hold_gait(e, aiming || (wanted.flags & CROUCH != 0 && !crouch_gait()), now_ms);
                let command = self.driver.decide(current, wanted, now_ms);
                self.move_goal(e, wanted, now_ms);
                let rate = if self.steer_gait(current, wanted, now_ms) || self.riding { 1.0 } else { driver::move_rate(current, wanted) };
                self.note(current, wanted, &command, rate, now_ms);
                self.gestures(e, current, wanted, now_ms);
                let command = if self.stuck(current, wanted, now_ms) { Command::Place(wanted.position, wanted.heading) } else { command };
                let aim = self.aim_target.unwrap_or_else(|| look::aim_point(wanted.position, wanted.heading));
                if aiming {
                    let given = matches!(command, Command::GoTo(..) | Command::Stop(_));
                    let moved = self.aimed.is_none_or(|(p, at)| now_ms >= at + REAIM_MS && angle_between(current, p, aim) > REAIM_ANGLE);
                    if given || (moved && matches!(command, Command::None | Command::Turn(_))) {
                        self.aimed = Some((aim, now_ms));
                    }
                    if moved && matches!(command, Command::None | Command::Turn(_)) {
                        // À l'arrêt : sans marche à redonner, la visée suivait encore l'ancien point.
                        game::hold_aim(e, aim, None);
                    }
                } else {
                    self.aimed = None;
                }
                match command {
                    Command::Place(p, h) => {
                        self.given.0 += 1;
                        (self.kick_ms, self.placed_ms) = (0, now_ms);
                        game::place(e, p, h);
                    }
                    // Un saut ou une escalade en cours : la marche reprendra après.
                    Command::GoTo(..) if self.busy.is_some() => self.driver.forget_task(),
                    Command::GoTo(p, i) if aiming => game::go_to_aiming(e, p, aim, i),
                    Command::GoTo(p, i) => {
                        self.given.1 += 1;
                        self.kick_ms = 0;
                        if self.driver.smooth {
                            game::keep_going(e, p, wanted.heading, i);
                            self.ordered = Some(p);
                        } else {
                            game::go_to(e, p, wanted.heading, i);
                        }
                    }
                    Command::Stop(_) if aiming => game::hold_aim(e, aim, None),
                    Command::Stop(h) => game::stop(e, h),
                    Command::Slide([x, y]) if self.busy.is_none() && !self.riding => game::slide(e, [x, y, current[2]], game::heading(e).unwrap_or(wanted.heading)),
                    Command::Slide(_) => {}
                    Command::Turn(h) if !aiming => game::turn_to(e, h),
                    Command::Turn(_) | Command::None => {}
                }
                self.kick(e, wanted, now_ms);
                if !aiming {
                    self.face(e, wanted, now_ms);
                }
                self.gaze.update(e, current, self.aim_target.filter(|_| !aiming), now_ms);
                self.look.shoot(e, aim, wanted.flags & SHOOT != 0, now_ms);
                // 1,0 est la cadence du jeu : redite seulement pour y revenir.
                if rate != 1.0 || self.rate != 1.0 {
                    game::set_move_rate(e, rate);
                    self.rate = rate;
                }
            }
            State::Failed => {}
        }
    }

    /// La prise sur son allure, dès qu'elle est permise et que le jeu la donne.
    /// `walks_alone` : visée ou accroupi, ses tâches gardent leur allure et leur cap.
    fn hold_gait(&mut self, e: Ref, walks_alone: bool, now_ms: u64) {
        // Comme son rail : une prise sur une locomotion que le jeu lui a retirée ne tient plus rien, ou tient quelqu'un d'autre.
        if self.grip.as_ref().zip(self.object).is_some_and(|(grip, e)| !grip.holds(e)) {
            (self.grip, self.goal, self.grip_ms) = (None, None, 0);
        }
        if self.smooth && self.grip.is_none() && now_ms >= self.grip_ms + GRIP_EVERY_MS {
            self.grip_ms = now_ms;
            self.grip = self.object.and_then(Grip::take);
            self.profile = gait::profile(self.model, e);
        }
        let smooth = self.smooth && self.grip.is_some() && self.profile.is_some() && !walks_alone;
        if smooth != self.driver.smooth {
            self.driver.smooth = smooth;
            self.driver.forget_task();
            self.goal = None;
        }
    }

    /// Le but de sa tâche de marche suit celui du pilote.
    fn move_goal(&mut self, e: Ref, wanted: &Pose, now_ms: u64) {
        // Un ordre vient de partir : sa tâche apparaît au passage suivant, ou peu après.
        if let Some(goal) = self.ordered.and_then(|target| Goal::find(self.object?, target)) {
            (self.goal, self.ordered) = (Some(goal), None);
        }
        let Some(target) = self.driver.goal() else { return };
        let mut moved = self.goal.as_mut().is_some_and(|g| g.set(target, wanted.heading));
        if !moved && let Some(g) = &self.goal {
            // Recopiée par le jeu avec le même but : elle est retrouvée, sans nouvel ordre.
            let [x, y] = g.last();
            self.goal = self.object.and_then(|e| Goal::find(e, [x, y, 0.0])).filter(|found| !found.same(g));
            moved = self.goal.as_mut().is_some_and(|g| g.set(target, wanted.heading));
        }
        // Arrêtée sur une vieille demande : un nouvel ordre, et son élan.
        let speed = driver::ground_speed(wanted.velocity);
        let stuck = moved && !self.driver.starting(now_ms) && speed >= 1.0 && self.goal.as_ref().is_some_and(Goal::strayed) && game::velocity(e).is_some_and(|own| driver::ground_speed(own) < speed * STRAYED_LATE);
        self.slow_passes = if stuck { self.slow_passes + 1 } else { 0 };
        if self.slow_passes >= STRAYED_PASSES {
            (moved, self.slow_passes) = (false, 0);
        }
        if !moved {
            self.goal = None;
        }
        self.driver.has_task(moved);
    }

    /// L'allure et le cap qui tiennent la vitesse de la pose et rattrapent le retard. Faux : ceux des tâches
    /// (geste en cours, visée, accroupi, arrêt).
    fn steer_gait(&mut self, current: [f32; 3], wanted: &Pose, now_ms: u64) -> bool {
        let Some(grip) = self.grip.as_mut() else { return false };
        let held = self.driver.smooth && self.busy.is_none();
        let Some((profile, goal)) = self.profile.zip(self.driver.goal()).filter(|_| held) else {
            grip.set(None);
            return false;
        };
        if self.driver.braking() {
            grip.set(Some((0.0, wanted.heading)));
            return true;
        }
        let speed = if self.riding || self.driver.starting(now_ms) { driver::ground_speed(wanted.velocity) } else { gait::wanted_speed(current, wanted) };
        grip.set(Some((profile.ratio(speed), (current[0] - goal[0]).atan2(goal[1] - current[1]))));
        true
    }

    /// Son corps suit le cap de son joueur, au plus à la vitesse où le jeu fait tourner un joueur : l'animation de départ ne la
    /// retournait pas, elle partait de dos puis tournait en courant.
    fn face(&mut self, e: Ref, wanted: &Pose, now_ms: u64) {
        let dt = now_ms.saturating_sub(std::mem::replace(&mut self.faced_ms, now_ms)).min(100) as f32 / 1000.0;
        if !self.driver.smooth || self.busy.is_some() || self.riding {
            return;
        }
        let Some(h) = game::heading(e) else { return };
        let left = driver::angle_to(h, wanted.heading);
        if left.abs() > FACE_FROM {
            game::set_heading(e, h + left.clamp(-FACE_RATE * dt, FACE_RATE * dt));
        }
    }

    /// Sur son rail : à pied ou à la nage (en hauteur aussi), près de sa pose, un saut ou un coup compris ; pas pendant une escalade
    /// ou une chute du corps, que le jeu mène. Hors de vue, le jeu ne l'anime plus en détail et le rail n'est pas suivi (2 à 9 m de retard) : elle
    /// est posée à sa place, personne ne la voit. Sur une échelle ou en parachute (`lead`), son rail mène aussi sa hauteur, ou lâche sa tâche.
    fn ride(&mut self, e: Ref, current: [f32; 3], wanted: &Pose, lead: Lead, now_ms: u64) {
        let fallen = wanted.flags & macca_sync::flags::RAGDOLL != 0 && !self.body.as_ref().is_some_and(Body::shown);
        let free = match lead {
            Lead::Aloft => true,
            Lead::Task(_) => false,
            Lead::Ground => self.busy.is_none_or(|b| b.kind != CLIMB) && self.climb_at.is_none() && wanted.flags & CLIMB == 0 && !fallen,
        };
        let on = free && driver::flat_distance(current, wanted.position) <= driver::teleport_distance(driver::ground_speed(wanted.velocity));
        let swims = wanted.flags & macca_sync::flags::SWIM != 0 && game::gesture_flags(e) & macca_sync::flags::SWIM != 0;
        let aloft = lead == Lead::Aloft || swims || (wanted.flags & (JUMP | macca_sync::flags::FALL) != 0 && self.busy.is_some_and(|b| b.kind == JUMP));
        self.lead(e, current, wanted, self.pace.filter(|_| on), aloft, now_ms);
    }

    /// Son rail suit `wanted` à l'allure `pace` ; `None` : il la lâche. Là où il ne mène rien, son écart se corrige autrement.
    fn lead(&mut self, e: Ref, current: [f32; 3], wanted: &Pose, pace: Option<Pace>, aloft: bool, now_ms: u64) {
        // Loin ou hors de vue, le jeu lui retire sa physique, et lui en donne une autre au retour : accroché à l'ancienne, le rail ne menait plus rien.
        if self.unled > 0 && self.rail.as_ref().zip(self.object).is_some_and(|(rail, e)| !rail.holds(e)) {
            (self.rail, self.rail_ms) = (None, 0);
        }
        // Ici, et non avec sa marche : née pendant un geste de tout son corps, elle n'en avait jamais, gardait son retard du
        // départ et courait de quatre à cinq mètres derrière son modèle.
        if self.rail.is_none() && self.smooth && now_ms >= self.rail_ms + RAIL_EVERY_MS {
            self.rail_ms = now_ms;
            self.rail = self.object.and_then(Rail::take);
        }
        let path = pace.map(|pace| (wanted, pace));
        self.riding = self.rail.is_some() && path.is_some();
        self.led = self.rail.as_ref().map_or(0, |rail| {
            rail.set(path, aloft);
            rail.steps()
        });
        // Sans physique, donc sans rail, ou sans un pas mené : rien ne la tient sur son chemin.
        let alone = self.smooth && path.is_some() && self.led == 0;
        self.unled = if alone { self.unled.saturating_add(1) } else { 0 };
        let gap = driver::flat_distance(current, wanted.position);
        if self.led == 0 || path.is_none() || gap < BLOCKED_M {
            self.blocked_since = None;
        }
        // Un obstacle d'ici seulement (une voiture, un passant de mon jeu) l'arrête : son joueur, lui, est passé.
        let blocked = self.led > 0 && path.is_some() && gap >= BLOCKED_M && now_ms >= *self.blocked_since.get_or_insert(now_ms) + BLOCKED_MS;
        if blocked {
            game::slide(e, wanted.position, wanted.heading);
            self.blocked_since = None;
        } else if self.unled >= UNLED_PASSES && self.busy.is_none() {
            self.astray(gap, wanted);
        }
    }

    /// L'échelle et le parachute de son joueur : la tâche du jeu à donner au-delà de la portée du corps copié, et comment la
    /// mener à ce passage.
    fn air_step(&mut self, e: Ref, wanted: &Pose, copied: bool, latest_ms: u64, now_ms: u64) -> Lead {
        let was = self.air.aloft();
        let lag = latest_ms.saturating_sub(wanted.time_ms);
        let (order, lead) = self.air.step(wanted.flags, copied, lag, now_ms, |order| {
            let took = if order == Order::Ladder { game::on_ladder(e) } else { game::parachute_state(e).is_some() };
            tracing::info!(target: "macca_bridge", "marionnette : {order:?} {}", if took { "prise par le jeu" } else { "PAS prise : son rail la mène" });
            took
        });
        match order {
            Order::Ladder => {
                // Le jeu cherche l'échelle la plus proche d'elle : posée d'abord où son joueur y est.
                game::clear_tasks(e);
                game::slide(e, wanted.position, wanted.heading);
                game::climb_ladder(e, wanted.position);
            }
            Order::SkyDive => game::sky_dive(e),
            Order::Parachute => game::open_parachute(e),
            Order::Clear => game::clear_tasks(e),
            Order::None => {}
        }
        if order != Order::None {
            tracing::info!(target: "macca_bridge", "marionnette : {order:?} donné au jeu");
        }
        let aloft = self.air.aloft();
        if aloft && !was {
            // Ni franchissement ordinaire, ni marche, ni allure tenue : son rail ou sa tâche la mène.
            (self.climb_at, self.busy) = (None, None);
            self.driver.forget_task();
            (self.goal, self.ordered) = (None, None);
            if let Some(grip) = self.grip.as_mut() {
                grip.set(None);
            }
            tracing::info!(target: "macca_bridge", "marionnette : {}", if self.air.on_ladder() { "sur une échelle" } else { "en parachute" });
        } else if was && !aloft {
            // Sur une échelle, elle n'a pas bougé au sol : ce n'est pas un blocage.
            self.moved = None;
            self.driver.wake();
            tracing::info!(target: "macca_bridge", "marionnette : de nouveau au sol");
        }
        lead
    }

    /// Sur une échelle ou en parachute : son rail ou la tâche du jeu la mène ; remise à sa pose si elle s'en écarte trop. Elle
    /// tire encore (une arme sous la voile).
    fn fly(&mut self, e: Ref, current: [f32; 3], wanted: &Pose, lead: Lead, now_ms: u64) {
        let off = (0..3).map(|i| (current[i] - wanted.position[i]).powi(2)).sum::<f32>().sqrt();
        let slack = if let Lead::Task(m) = lead { m } else { air::AIR_PLACE_M };
        if off > slack {
            self.given.0 += 1;
            game::slide(e, wanted.position, wanted.heading);
        }
        let aim = self.aim_target.unwrap_or_else(|| look::aim_point(wanted.position, wanted.heading));
        self.look.shoot(e, aim, wanted.flags & SHOOT != 0, now_ms);
        self.flags = wanted.flags;
    }

    /// L'élan de la marche tenue : l'animation de son allure, forcée quand elle traîne à démarrer ou vient d'être replacée.
    fn kick(&mut self, e: Ref, wanted: &Pose, now_ms: u64) {
        let speed = driver::ground_speed(wanted.velocity);
        let late = || self.riding || game::velocity(e).is_some_and(|own| driver::ground_speed(own) < speed * KICK_LATE);
        let slow_class = || game::current_move_ratio(e).is_some_and(|r| gait::class(r) < 3);
        let ready = now_ms < self.placed_ms + KICK_AFTER_PLACE_MS || (self.riding && speed >= RUN_SPEED && slow_class());
        if self.kicks && self.busy.is_none() && ready && speed >= 1.0 && self.driver.goal().is_some() && now_ms >= self.kick_ms + KICK_EVERY_MS && late() {
            self.kick_ms = now_ms;
            let taken = game::force_motion_state(e, motion_state(wanted.flags & CROUCH != 0, Gait::from_speed(speed)));
            tracing::debug!(
                target: "macca_bridge",
                "marionnette : élan {} : {:.1} m/s pour {speed:.1}, allure courante {:.2}, gestes {:#x}, posture {:?} ; {}",
                if taken { "pris" } else { "refusé" },
                game::velocity(e).map_or(0.0, driver::ground_speed),
                game::current_move_ratio(e).unwrap_or(-1.0),
                game::gesture_flags(e),
                self.object.and_then(body::posture_of),
                self.goal.as_ref().map_or_else(|| "sans but".into(), Goal::report)
            );
        }
    }

    /// Les gestes de la pose : le saut et l'escalade à leur début (la marche reprend à leur fin), la posture accroupie ou debout
    /// tenue par une boucle qui relit celle de la marionnette et la répare. La visée attend l'étape des armes : sans arme en
    /// main, le jeu ne fait pas le pas de côté.
    fn gestures(&mut self, e: Ref, current: [f32; 3], wanted: &Pose, now_ms: u64) {
        match started(self.flags, wanted.flags) {
            Some(JUMP) => {
                self.leap(e, wanted);
                self.busy = Some(Busy { kind: JUMP, since: now_ms, seen: false, fallback: false });
            }
            Some(_) => self.climb_at = Some((wanted.position, now_ms)),
            None => {}
        }
        if let Some((at, since)) = self.climb_at {
            if now_ms.saturating_sub(since) > CLIMB_FORGET_MS {
                self.climb_at = None;
            } else if driver::flat_distance(current, at) <= CLIMB_REACH_M && self.busy.is_none() && now_ms >= self.climb_try_ms {
                game::climb(e);
                self.climb_try_ms = now_ms + CLIMB_RETRY_MS;
                self.busy = Some(Busy { kind: CLIMB, since: now_ms, seen: false, fallback: false });
            }
        }
        if let Some(mut b) = self.busy {
            let age = now_ms.saturating_sub(b.since);
            let max = if b.kind == JUMP { JUMP_MAX_MS } else { CLIMB_MAX_MS };
            let going = if b.kind == JUMP {
                game::is_jumping(e)
            } else {
                game::is_climbing(e)
            };
            if b.kind == JUMP && !b.seen && !going && !b.fallback && age >= JUMP_FALLBACK_MS {
                game::jump(e);
                b.fallback = true;
            }
            b.seen |= going;
            if b.kind == CLIMB && b.seen && self.climb_at.take().is_some() {
                tracing::info!(target: "macca_bridge", "marionnette : elle franchit l'obstacle");
            }
            // Trop loin de l'obstacle, l'ordre de franchir ne fait rien : elle avance encore un peu et recommence.
            let refused = b.kind == CLIMB && !b.seen && age >= CLIMB_REFUSED_MS;
            self.busy = (age < max && !refused && !(age >= GESTURE_MIN_MS && b.seen && !going)).then_some(b);
            if self.busy.is_none() && b.kind == JUMP {
                tracing::info!(target: "macca_bridge", "marionnette : saut {} en {age} ms", if b.seen { "fait" } else { "JAMAIS parti" });
            }
        }
        if now_ms >= self.posture_check_ms && self.busy.is_none() {
            self.posture_check_ms = now_ms + POSTURE_CHECK_MS;
            let want = wanted.flags & CROUCH != 0;
            match body::ped_of(e).and_then(body::posture_of).map(|(_, selected)| selected == 1) {
                Some(crouched) if crouched == want => self.rising_since = None,
                Some(_) if want => {
                    game::force_motion_state(e, motion_state(true, wanted.gait));
                }
                Some(_) => {
                    let since = *self.rising_since.get_or_insert(now_ms);
                    if since == now_ms {
                        self.driver.forget_task();
                    } else if now_ms - since >= RISE_MS {
                        game::force_motion_state(e, motion_state(false, wanted.gait));
                        self.rising_since = None;
                    }
                }
                None => {}
            }
        }
        self.flags = wanted.flags;
    }

    /// Le saut de son joueur. Au repos, le jeu gardait l'ordre sans jamais sauter (0 sur 14) : il faut un état de marche, et un
    /// point devant elle ; le rail la garde sur place.
    fn leap(&mut self, e: Ref, wanted: &Pose) {
        if driver::ground_speed(wanted.velocity) >= 1.0 {
            return game::jump_to(e, landing(wanted));
        }
        game::force_motion_state(e, motion_state(false, Gait::Walk));
        let [x, y, z] = wanted.position;
        game::jump_to(e, [x - wanted.heading.sin() * LEAP_AHEAD_M, y + wanted.heading.cos() * LEAP_AHEAD_M, z]);
    }

    /// Vrai tant qu'elle est assise ou qu'elle descend : pas de marche. Assise, elle est remise dans son véhicule si elle
    /// n'y est plus ; à pied, elle descend avec l'animation du jeu, replacée à sa pose si elle tarde.
    /// Je monte à la place `taken`, ou j'y suis : si c'est la sienne, elle me la laisse, jusqu'à ce que son joueur dise ce qu'il en est.
    pub fn contest(&mut self, taken: Option<(Ref, i8)>) {
        self.contested = taken.is_some() && taken == self.seat;
    }

    fn seated(&mut self, e: Ref, wanted: &Pose, copied: bool, now_ms: u64) -> bool {
        // À pied et sortie de rien : la question ne se pose pas.
        if self.seat.is_none() && !self.maybe_inside {
            return false;
        }
        let me = game::player_ped();
        let occupant = |v: Ref, seat: i8| match game::ride::occupant(v, seat) {
            None => Occupant::Free,
            Some(o) if o == e => Occupant::Itself,
            Some(o) if Some(o) == me => Occupant::Me,
            Some(o) => Occupant::Other(o),
        };
        match self.seat_action(game::vehicle_of(e), || game::seat(e), occupant, || game::ride::being_jacked(e), copied, now_ms) {
            SeatAction::Walk => return false,
            SeatAction::Wait => {}
            SeatAction::Sit(vehicle, seat) => {
                if super::ride::tracing_on() {
                    let (now, there) = (game::seat(e), game::ride::occupant(vehicle, seat));
                    let me = game::player_ped();
                    let who = match there {
                        None => "personne".to_owned(),
                        Some(o) if Some(o) == me => "moi".to_owned(),
                        Some(o) if o == e => "elle-même".to_owned(),
                        Some(o) => format!("{:x}", o[0]),
                    };
                    tracing::info!(target: "macca_bridge", "places : marionnette {:x} remise à la place {seat} de {:x} (elle est à {now:?}, la place est à {who})", e[0], vehicle[0]);
                }
                game::into_vehicle(e, vehicle, seat);
            }
            SeatAction::Leave => game::leave_vehicle(e),
            SeatAction::Place => {
                game::place(e, wanted.position, wanted.heading);
                return false;
            }
            SeatAction::Recreate => {
                tracing::info!(target: "macca_bridge", "marionnette : pas assise après {SEAT_TRIES} essais, recréée");
                let seat = self.seat;
                self.recreate_copy();
                self.seat = seat;
            }
        }
        true
    }

    /// `occupant` : qui tient ici une place ; `jacked` : on la tire hors de son véhicule.
    fn seat_action(
        &mut self,
        inside: Option<Ref>,
        read_seat: impl FnOnce() -> Option<i32>,
        occupant: impl FnOnce(Ref, i8) -> Occupant,
        jacked: impl FnOnce() -> bool,
        copied: bool,
        now_ms: u64,
    ) -> SeatAction {
        self.maybe_inside = inside.is_some() || self.seat.is_some();
        if let Some((vehicle, seat)) = self.seat {
            if self.contested {
                // Je l'en ai sortie : remise aussitôt, elle me reprenait le volant sans fin.
                self.seat_due_ms = now_ms + SEAT_RETRY_MS;
                return SeatAction::Wait;
            }
            if now_ms < self.seat_due_ms {
                return SeatAction::Wait;
            }
            // Même véhicule, autre place après transfert. Une place illisible
            // ou la demande « n'importe laquelle » ne prouvent aucun désaccord.
            if inside == Some(vehicle) {
                if now_ms < self.seat_check_ms {
                    return SeatAction::Wait;
                }
                self.seat_check_ms = now_ms + SEAT_RETRY_MS;
                if seat < -1 || !read_seat().is_some_and(|s| (-1..=15).contains(&s) && s != i32::from(seat)) {
                    (self.seat_tries, self.blocked) = (0, None);
                    return SeatAction::Wait;
                }
            }
            // Remise seulement sur une place libre, et jamais au milieu d'une prise : remise pendant que le jeu du passager la
            // tirait du volant, elle l'éjectait.
            match occupant(vehicle, seat) {
                Occupant::Itself => {
                    (self.seat_tries, self.blocked) = (0, None);
                    return SeatAction::Wait;
                }
                Occupant::Me => {
                    if !self.yielded {
                        self.yielded = true;
                        tracing::info!(target: "macca_bridge", "marionnette : sa place {seat} est la mienne ici, je la garde");
                    }
                    self.seat_due_ms = now_ms + SEAT_RETRY_MS;
                    return SeatAction::Wait;
                }
                Occupant::Other(o) => {
                    let since = match self.blocked {
                        Some((by, since)) if by == o => since,
                        _ => now_ms,
                    };
                    self.blocked = Some((o, since));
                    if now_ms.saturating_sub(since) >= SEAT_BLOCKED_MS {
                        // Signalée une fois par SEAT_BLOCKED_MS : l'appelant sait si cet occupant peut être sorti.
                        (self.blocker, self.blocked) = (Some(o), None);
                    }
                    self.seat_due_ms = now_ms + SEAT_RETRY_MS;
                    return SeatAction::Wait;
                }
                Occupant::Free if jacked() => {
                    self.seat_due_ms = now_ms + SEAT_RETRY_MS;
                    return SeatAction::Wait;
                }
                Occupant::Free => self.blocked = None,
            }
            if self.seat_tries >= SEAT_TRIES {
                return SeatAction::Recreate;
            }
            self.seat_due_ms = now_ms + SEAT_RETRY_MS;
            self.seat_tries += 1;
            return SeatAction::Sit(vehicle, seat);
        }
        if inside.is_none() {
            self.leaving_since = None;
            self.driver.forget_task();
            return SeatAction::Walk;
        }
        // Son corps copié est déjà descendu : la tâche du jeu rejouait toute la sortie, en retard, et laissait la portière ouverte.
        if (self.leaving_since.is_none() && copied)
            || self.leaving_since.is_some_and(|since| now_ms.saturating_sub(since) >= LEAVE_MS)
        {
            self.maybe_inside = false;
            self.leaving_since = None;
            self.driver.forget_task();
            return SeatAction::Place;
        }
        if self.leaving_since.is_none() {
            self.leaving_since = Some(now_ms);
            SeatAction::Leave
        } else {
            SeatAction::Wait
        }
    }

    /// Bloquée : elle n'a pas bougé de STUCK_M depuis STUCK_MS, sa pose à plus de STUCK_GAP_M, aucun geste en cours.
    fn stuck(&mut self, current: [f32; 3], wanted: &Pose, now_ms: u64) -> bool {
        let flat = |a: [f32; 3], b: [f32; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
        match self.moved {
            Some((at, _)) if flat(at, current) <= STUCK_M => {}
            _ => {
                self.moved = Some((current, now_ms));
                return false;
            }
        }
        let since = self.moved.map_or(now_ms, |(_, t)| t);
        if now_ms.saturating_sub(since) < STUCK_MS || flat(current, wanted.position) <= STUCK_GAP_M || self.busy.is_some() {
            return false;
        }
        self.moved = Some((wanted.position, now_ms));
        self.driver.forget_task();
        tracing::debug!(target: "macca_bridge", "marionnette : bloquée, replacée");
        true
    }

    fn note(&mut self, current: [f32; 3], wanted: &Pose, command: &Command, rate: f32, now_ms: u64) {
        let s = &mut self.stats;
        if let Some((p, t)) = s.last {
            let dt = now_ms.saturating_sub(t) as f32 / 1000.0;
            if dt > 0.0 && !matches!(command, Command::Place(..)) {
                s.max_own_speed = s.max_own_speed.max(((current[0] - p[0]).powi(2) + (current[1] - p[1]).powi(2)).sqrt() / dt);
            }
        }
        s.last = Some((current, now_ms));
        s.max_rate = s.max_rate.max(rate);
        let d = [current[0] - wanted.position[0], current[1] - wanted.position[1], current[2] - wanted.position[2]];
        s.max_gap = s.max_gap.max((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt());
        s.max_height_gap = s.max_height_gap.max(d[2].abs());
        s.max_speed = s.max_speed.max((wanted.velocity[0].powi(2) + wanted.velocity[1].powi(2)).sqrt());
        s.fastest = Some(s.fastest.map_or(wanted.gait, |g| g.faster(wanted.gait)));
        match command {
            Command::Place(..) => s.places += 1,
            Command::GoTo(..) => s.task_count += 1,
            _ => {}
        }
        if now_ms.saturating_sub(s.since_ms) >= 5000 {
            tracing::debug!(
                target: "macca_bridge",
                "marionnette : 5 s : {} tâches, {} téléportations, écart max {:.1} m (en hauteur {:.1} m), vitesse voulue max {:.1} m/s, la sienne {:.1} m/s, animation max ×{:.2}, allure max {:?}",
                s.task_count, s.places, s.max_gap, s.max_height_gap, s.max_speed, s.max_own_speed, s.max_rate, s.fastest
            );
            if s.places > 0 {
                let (here, there) = (current, wanted.position);
                tracing::debug!(target: "macca_bridge", "marionnette : remise en place ; elle est en {here:.1?}, sa pose en {there:.1?}");
            }
            *s = Stats { since_ms: now_ms, last: s.last, ..Stats::default() };
        }
    }

    /// Une création ratée se refait : le script du jeu qui la portait a pu s'arrêter. Sinon son joueur restait invisible.
    fn try_again(&mut self, why: &str, now_ms: u64) {
        if self.births >= BIRTHS_MAX {
            return self.fail(why);
        }
        tracing::info!(target: "macca_bridge", "marionnette : création ratée ({why}), reprise");
        (self.births, self.birth_ms, self.state) = (self.births + 1, now_ms + BIRTH_AGAIN_MS, State::Loading);
    }

    fn fail(&mut self, why: &str) {
        (self.flags, self.busy, self.rising_since, self.climb_at, self.moved, self.seat) = (0, None, None, None, None, None);
        tracing::warn!(target: "macca_bridge", "marionnette : création impossible ({why})");
        self.state = State::Failed;
    }

    /// Le personnage retiré du jeu ; la marionnette repart de zéro au passage suivant.
    /// L'objet de ce modèle qu'elle tient ; l'a-t-elle en main ?
    pub fn give(&mut self, release: super::loose::Release) -> Option<Ref> {
        self.props.give(release)
    }

    pub(super) fn restore_held(&mut self, release: super::loose::Release, object: Ref, now_ms: u64) -> bool {
        self.props.restore(release, object, now_ms)
    }

    pub fn holds(&self, model: u64) -> bool {
        self.props.holds(model)
    }

    /// Son joueur est parti : elle est ôtée du jeu à son tour.
    pub fn leave(&mut self) {
        if self.adopted && self.hand_over().is_some() {
            return;
        }
        if let State::Ready(e) = self.state {
            super::take_away(e, false);
            self.state = State::Failed;
        }
        self.remove();
    }

    /// Elle n'est plus une copie : rendue au jeu telle quelle, à sa place et dans son geste (son joueur est parti, elle passe à ce joueur).
    pub(super) fn hand_over(&mut self) -> Option<Ref> {
        let State::Ready(e) = self.state else { return None };
        if self.moored.take().is_some() {
            game::detach(e);
        }
        // Figée chez l'autre joueur : elle l'est en changeant de mains, même si cette copie n'avait pas encore suivi.
        if self.frozen != self.still {
            game::freeze(e, self.frozen);
        }
        self.state = State::Failed;
        self.remove();
        Some(e)
    }

    fn recreate_copy(&mut self) {
        let mut clips = std::mem::take(&mut self.clips);
        self.remove();
        clips.recreate();
        self.clips = clips;
        self.body_ms = 0;
        self.phone.recreate();
    }

    pub fn remove(&mut self) {
        self.props.clear();
        match self.state {
            State::Ready(e) => {
                game::delete_ped(e);
                if game::exists(e) {
                    tracing::warn!(target: "macca_bridge", "marionnette : DeletePed ne l'a pas retirée");
                }
            }
            State::Creating(task) => tasks::abandon(task, game::delete_ped),
            State::Loading | State::Failed => {}
        }
        self.state = State::Loading;
        self.adopted = false;
        self.driver = Driver::default();
        self.look.reset();
        self.hurt.reset();
        self.aiming = false;
        (self.flags, self.busy, self.posture_check_ms, self.rising_since, self.climb_at, self.moved) = (0, None, 0, None, None, None);
        (self.seat, self.seat_due_ms, self.seat_tries, self.leaving_since, self.death_state) = (None, 0, 0, None, None);
        (self.post, self.still_since) = (None, None);
        self.seat_check_ms = 0;
        (self.seat_missing, self.contested, self.aboard, self.moored) = (None, false, None, None);
        (self.blocked, self.blocker, self.yielded) = (None, None, false);
        (self.boarding, self.pull, self.board_said) = (None, None, None);
        (self.object, self.orders, self.aimed, self.exists_ms) = (None, true, None, 0);
        (self.rate, self.maybe_inside) = (1.0, false);
        (self.grip, self.grip_ms, self.goal, self.ordered, self.body) = (None, 0, None, None, None);
        (self.fresh, self.rail, self.rail_ms) = (false, None, 0);
        self.gaze = Gaze::default();
        self.clips.clear();
        self.air.recreated();
        self.steady = Steady::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les essais d'avant : la place visée toujours libre ici, et personne ne la tire.
    fn act(p: &mut Puppet, inside: Option<Ref>, read: impl FnOnce() -> Option<i32>, copied: bool, t: u64) -> SeatAction {
        p.seat_action(inside, read, |_, _| Occupant::Free, || false, copied, t)
    }

    /// Un coureur a fait deux mètres pendant que le jeu créait sa copie ; un saut ou une chute ne se devinent pas.
    #[test]
    fn a_copy_is_born_where_its_player_will_be() {
        let pose = |velocity| Pose { time_ms: 0, position: [10.0, 20.0, 3.0], heading: 0.0, velocity, gait: Gait::Run, flags: 0, dead: false };
        assert_eq!(birthplace(&pose([5.0, 0.0, 0.0]), 400), [12.0, 20.0, 3.0]);
        assert_eq!(birthplace(&pose([0.0; 3]), 400), [10.0, 20.0, 3.0]);
        assert_eq!(birthplace(&pose([0.0, 5.0, -20.0]), 4_000), [10.0, 23.0, 2.5], "0,6 s et un demi-mètre au plus");
    }

    /// Loin, le jeu simplifie aussi le conducteur d'une voiture : son écart se voit, et le corriger le mettrait à pied.
    #[test]
    fn a_far_driver_stays_in_its_car() {
        let mut p = Puppet::new(1);
        let walking = Pose { time_ms: 0, position: [0.0; 3], heading: 0.0, velocity: [0.0; 3], gait: Gait::Walk, flags: 0, dead: false };
        assert!(!p.carried(&walking) && p.carried(&Pose { dead: true, ..walking }));
        p.sit(Some(([1, 2], -1)));
        assert!(p.carried(&walking));
        p.sit(None);
        assert!(!p.carried(&walking));
    }

    #[test]
    fn a_gap_is_mended_when_it_shows_and_the_worst_shows_first() {
        let mut p = Puppet::new(1);
        p.set_viewer([100.0, 0.0, 30.0]);
        let mut seen = |metres: f32, gap: f32| {
            p.astray(gap, &Pose { time_ms: 0, position: [100.0 + metres, 0.0, 0.0], heading: 0.0, velocity: [0.0; 3], gait: Gait::Walk, flags: 0, dead: false });
            p.stray()
        };
        assert!(seen(5.0, 0.02).is_none() && seen(5.0, 0.04).is_some(), "de près, quelques centimètres");
        assert!(seen(60.0, 0.08).is_none() && seen(60.0, 0.1).is_some() && seen(400.0, 0.5).is_none(), "de loin, le même angle");
        assert!(seen(20.0, 0.2) > seen(60.0, 0.4), "l'écart qui se voit le plus d'abord");
    }

    #[test]
    fn occupant_transfer_gets_a_fresh_retry_budget_even_at_the_same_seat_number() {
        let mut p = Puppet::new(1);
        p.sit(Some(([1, 1], -1)));
        p.seat_tries = SEAT_TRIES;
        p.seat_due_ms = 5500;
        p.sit(Some(([1, 1], -1)));
        assert_eq!(p.seat_tries, SEAT_TRIES, "un rappel ne doit pas effacer les essais");
        p.sit(Some(([1, 2], -1)));
        assert_eq!((p.seat_tries, p.seat_due_ms), (0, 0));
    }

    #[test]
    fn occupant_grouped_exit_then_same_seat_starts_a_new_attempt() {
        let v = [7, 3];
        for seat in [-1, 0, 2] {
            for exit in [true, false] {
                let mut p = Puppet::new(1);
                p.sit(Some((v, seat)));
                for t in [100, 1100, 2100] {
                    assert_eq!(act(&mut p, None, || unreachable!(), false, t), SeatAction::Sit(v, seat));
                }
                // Après une coupure les deux Seat sont lus avant la mise à jour du personnage.
                if exit {
                    p.cancel_boarding();
                }
                p.sit(Some((v, seat)));
                let action = act(&mut p, None, || unreachable!(), false, 3100);
                if exit {
                    assert_eq!(action, SeatAction::Sit(v, seat));
                    assert_eq!(p.seat_tries, 1);
                } else {
                    assert_eq!(action, SeatAction::Recreate, "un rappel ne donne pas d'essai supplémentaire");
                }
            }
        }
    }

    #[test]
    fn occupant_grouped_exit_clears_only_the_previous_contest_delay() {
        let (v, seat) = ([7, 3], 0);
        let mut p = Puppet::new(1);
        p.sit(Some((v, seat)));
        p.contest(Some((v, seat)));
        assert_eq!(act(&mut p, None, || unreachable!(), false, 100), SeatAction::Wait);
        p.cancel_boarding();
        p.sit(Some((v, seat)));
        p.contest(None);
        assert_eq!(act(&mut p, None, || unreachable!(), false, 200), SeatAction::Sit(v, seat));
        p.cancel_boarding();
        p.sit(Some((v, seat)));
        p.contest(Some((v, seat)));
        assert_eq!(act(&mut p, None, || unreachable!(), false, 300), SeatAction::Wait);
        assert_eq!(p.seat_tries, 0);
    }

    #[test]
    fn occupant_grouped_exit_reopens_the_door_and_keeps_the_physical_exit_check() {
        let v = [7, 3];
        let mut p = Puppet::new(1);
        assert!(p.can_board(|| true, || unreachable!()));
        p.sit(Some((v, 0)));
        assert_eq!(act(&mut p, Some(v), || Some(0), false, 100), SeatAction::Wait);
        assert!(!p.can_board(|| unreachable!(), || unreachable!()));
        p.cancel_boarding();
        assert!(!p.can_board(|| true, || true), "la copie est encore dans la voiture");
        assert!(p.can_board(|| true, || false), "la copie est sortie avant la nouvelle demande");
        assert!(!p.can_board(|| false, || unreachable!()));
        assert!(p.maybe_inside);
        assert_eq!(act(&mut p, Some(v), || unreachable!(), false, 200), SeatAction::Leave);
        p.cancel_boarding();
        assert_eq!(act(&mut p, Some(v), || unreachable!(), false, 300), SeatAction::Wait);
        assert_eq!(act(&mut p, None, || unreachable!(), false, 400), SeatAction::Walk);
        assert!(p.can_board(|| true, || unreachable!()));
    }

    #[test]
    fn occupant_unconfirmed_boarding_still_checks_that_the_character_gets_out() {
        let mut p = Puppet::new(1);
        let v = [7, 9];
        p.boarding = Some((v, 0, 100));
        p.finish_boarding(true);
        assert!(p.maybe_inside);
        assert!(!p.boards());
        let start = 100 + BOARD_MS + BOARD_GRACE_MS;
        let exit = |p: &mut Puppet, t| act(p, Some(v), || unreachable!(), false, start + t);
        assert_eq!(exit(&mut p, 0), SeatAction::Leave);
        assert_eq!(exit(&mut p, LEAVE_MS - 1), SeatAction::Wait);
        assert_eq!(exit(&mut p, LEAVE_MS), SeatAction::Place);
        assert!(!p.maybe_inside);
        assert!(p.leaving_since.is_none());
    }

    #[test]
    fn occupant_confirmed_exit_ends_boarding_without_waiting_for_the_timeout() {
        let mut p = Puppet::new(1);
        p.boarding = Some(([2, 2], 1, 100));
        p.cancel_boarding();
        assert!(!p.boards());
        assert!(p.maybe_inside);
        assert_eq!(act(&mut p, None, || unreachable!(), false, 110), SeatAction::Walk);
        assert!(!p.maybe_inside);
        p.cancel_boarding();
        assert!(!p.maybe_inside);
    }

    #[test]
    fn occupant_local_recreation_forgets_the_old_attachment() {
        let mut p = Puppet::new(1);
        p.stand_on(Some([1, 1]));
        p.moored = Some(([1, 1], [0.0; 3], 0.0));
        assert!(!p.needs_attachment([1, 1], [0.0; 3], std::f32::consts::TAU));
        assert!(p.needs_attachment([1, 2], [0.0; 3], 0.0));
        p.recreate_copy();
        assert!(p.moored.is_none());
        assert!(p.needs_attachment([1, 1], [0.0; 3], 0.0));
    }

    #[test]
    fn occupant_switches_from_passenger_to_driver_and_respects_a_contested_seat() {
        let v = [77, 3];
        let mut p = Puppet::new(1);
        p.sit(Some((v, 0)));
        assert_eq!(act(&mut p, Some(v), || Some(0), false, 100), SeatAction::Wait);
        assert_eq!(act(&mut p, Some(v), || unreachable!(), false, 120), SeatAction::Wait);
        p.sit(Some((v, -1)));
        p.contest(Some((v, -1)));
        assert_eq!(act(&mut p, Some(v), || unreachable!(), false, 140), SeatAction::Wait);
        p.contest(None);
        assert_eq!(act(&mut p, Some(v), || unreachable!(), false, 1139), SeatAction::Wait);
        assert_eq!(act(&mut p, Some(v), || Some(0), false, 1140), SeatAction::Sit(v, -1));
        assert_eq!(act(&mut p, Some(v), || unreachable!(), false, 1200), SeatAction::Wait);
        assert_eq!(act(&mut p, Some(v), || Some(-1), false, 2140), SeatAction::Wait);
        assert_eq!(p.seat_tries, 0);
        // Éjectée juste après la confirmation. Ne pas attendre la prochaine relecture du numéro.
        assert_eq!(act(&mut p, None, || unreachable!(), false, 2150), SeatAction::Sit(v, -1));
    }

    /// Vu en partie : le jeu du passager tire la copie du conducteur hors du volant. Elle n'y est jamais remise tant que
    /// le joueur local tient ce volant ou que la prise dure ; remise dès que la garde a rendu le joueur à sa place.
    #[test]
    fn occupant_the_local_player_is_never_dislodged_by_a_driver_copy() {
        let v = [77, 3];
        let mut p = Puppet::new(1);
        p.sit(Some((v, -1)));
        let free = |_: Ref, _: i8| Occupant::Free;
        assert_eq!(p.seat_action(Some(v), || Some(-1), free, || unreachable!(), false, 100), SeatAction::Wait);
        // Tirée : sa place lue a changé, elle tient encore le volant.
        let itself = |_: Ref, _: i8| Occupant::Itself;
        assert_eq!(p.seat_action(Some(v), || Some(0), itself, || unreachable!(), false, 1100), SeatAction::Wait);
        // Le joueur local au volant, elle dehors : jamais remise, quel que soit le temps.
        let me = |_: Ref, _: i8| Occupant::Me;
        for t in [2100, 3100, 4100, 5100, 9100] {
            assert_eq!(p.seat_action(None, || unreachable!(), me, || unreachable!(), false, t), SeatAction::Wait);
        }
        assert_eq!(p.seat_tries, 0);
        // Le volant libre mais la prise pas finie : rien.
        assert_eq!(p.seat_action(None, || unreachable!(), free, || true, false, 10_100), SeatAction::Wait);
        // Le joueur local rendu à sa place : elle revient au volant.
        assert_eq!(p.seat_action(None, || unreachable!(), free, || false, false, 11_100), SeatAction::Sit(v, -1));
    }

    #[test]
    fn occupant_another_ped_is_reported_once_after_a_while() {
        let (v, other) = ([7, 3], [9, 9]);
        let mut p = Puppet::new(1);
        p.sit(Some((v, 0)));
        let held = |_: Ref, _: i8| Occupant::Other(other);
        assert_eq!(p.seat_action(None, || unreachable!(), held, || unreachable!(), false, 0), SeatAction::Wait);
        assert_eq!(p.take_blocker(), None);
        for t in (1..=3).map(|k| k * SEAT_RETRY_MS) {
            assert_eq!(p.seat_action(None, || unreachable!(), held, || unreachable!(), false, t), SeatAction::Wait);
        }
        assert_eq!(p.take_blocker(), Some(other), "signalé après SEAT_BLOCKED_MS");
        assert_eq!(p.take_blocker(), None, "une fois");
        // Un autre occupant repart de zéro.
        let third = |_: Ref, _: i8| Occupant::Other([4, 4]);
        assert_eq!(p.seat_action(None, || unreachable!(), third, || unreachable!(), false, 4 * SEAT_RETRY_MS), SeatAction::Wait);
        assert_eq!(p.take_blocker(), None);
        // Libre : elle s'assoit.
        let free = |_: Ref, _: i8| Occupant::Free;
        assert_eq!(p.seat_action(None, || unreachable!(), free, || false, false, 5 * SEAT_RETRY_MS), SeatAction::Sit(v, 0));
    }

    #[test]
    fn occupant_unreadable_seat_is_not_a_disagreement_and_attempts_are_bounded() {
        let v = [7, 8];
        let mut p = Puppet::new(1);
        p.sit(Some((v, 1)));
        for (t, seat) in [(0, None), (1000, Some(-3)), (2000, Some(-2)), (3000, Some(20))] {
            assert_eq!(act(&mut p, Some(v), || seat, false, t), SeatAction::Wait);
        }
        for t in [4000, 5000, 6000] {
            assert_eq!(act(&mut p, Some(v), || Some(-1), false, t), SeatAction::Sit(v, 1));
            assert_eq!(act(&mut p, Some(v), || unreachable!(), false, t + 500), SeatAction::Wait);
        }
        assert_eq!(act(&mut p, Some(v), || Some(-1), false, 7000), SeatAction::Recreate);
    }

    #[test]
    fn occupant_exit_is_not_replayed_after_reentry_or_when_the_body_is_copied() {
        let mut p = Puppet::new(1);
        let v = [1, 4];
        p.sit(Some((v, 0)));
        assert_eq!(act(&mut p, Some(v), || Some(0), false, 100), SeatAction::Wait);
        p.sit(None);
        assert_eq!(act(&mut p, Some(v), || unreachable!(), false, 200), SeatAction::Leave);
        p.sit(Some((v, 1)));
        assert_eq!(act(&mut p, Some(v), || Some(1), false, 300), SeatAction::Wait);
        assert!(p.leaving_since.is_none());
        p.sit(None);
        assert_eq!(act(&mut p, Some(v), || unreachable!(), true, 400), SeatAction::Place);
        assert!(!p.maybe_inside);
    }

    /// La prise d'un passant : la tâche du jeu n'est jamais coupée ; pas commencée, le passant descend seul, puis elle monte sur
    /// la place libérée, jamais posée sur une place tenue.
    #[test]
    fn occupant_pull_waits_for_the_game_task_then_hands_the_passerby_over() {
        let mut p = Puppet::new(1);
        let (v, npc) = ([4, 4], [8, 8]);
        p.boarding = Some((v, -1, 1000));
        p.pull = Some(Pull::default());
        let held = Boarded { other: Some(npc), ..Boarded::default() };
        assert_eq!(p.board_step(held, 1000 + PULL_START_MS - 1), BoardStep::Wait);
        assert!(p.take_blocker().is_none(), "la prise peut encore commencer");
        assert_eq!(p.board_step(held, 1000 + PULL_START_MS), BoardStep::Wait);
        assert_eq!(p.take_blocker(), Some(npc), "pas commencée : le passant descend seul");
        assert_eq!(p.board_step(held, 1000 + PULL_START_MS + 500), BoardStep::Wait);
        assert!(p.take_blocker().is_none(), "une seule fois");
        let free = Boarded::default();
        assert_eq!(p.board_step(free, 1000 + 5000), BoardStep::Again, "la place libérée : la montée redonnée");
        assert_eq!(p.board_step(free, 1000 + 5100), BoardStep::Wait);
        let climbing = Boarded { busy: true, there: true, ..free };
        assert_eq!(p.board_step(climbing, 1000 + BOARD_BUSY_MS - 1), BoardStep::Wait);
        assert_eq!(p.board_step(climbing, 1000 + BOARD_BUSY_MS), BoardStep::Done, "jamais plus de BOARD_BUSY_MS");
    }

    #[test]
    fn occupant_started_pull_never_hands_the_passerby_over() {
        let mut p = Puppet::new(1);
        let (v, npc) = ([4, 4], [8, 8]);
        p.boarding = Some((v, -1, 0));
        p.pull = Some(Pull::default());
        let pulling = Boarded { busy: true, other: Some(npc), ..Boarded::default() };
        assert_eq!(p.board_step(pulling, 100), BoardStep::Wait);
        // Entre deux gestes de la prise, la tâche peut ne plus se dire un instant.
        assert_eq!(p.board_step(Boarded { busy: false, ..pulling }, PULL_START_MS + 100), BoardStep::Wait);
        assert!(p.take_blocker().is_none());
        // Assise, la place donnée par le serveur : fini.
        p.sit(Some((v, -1)));
        assert!(p.boards(), "la même place : la prise continue");
        assert_eq!(p.board_step(Boarded { there: true, ..Boarded::default() }, 3000), BoardStep::Done);
    }

    #[test]
    fn occupant_boarding_without_a_pull_keeps_its_limits() {
        let mut p = Puppet::new(1);
        p.boarding = Some(([4, 4], -1, 0));
        let outside = Boarded::default();
        assert_eq!(p.board_step(outside, BOARD_MS - 1), BoardStep::Wait);
        assert_eq!(p.board_step(outside, BOARD_MS), BoardStep::Done);
        assert_eq!(p.board_step(Boarded { busy: true, ..outside }, BOARD_MS), BoardStep::Wait, "la tâche du jeu continue");
        assert_eq!(p.board_step(Boarded { there: true, ..outside }, BOARD_MS + BOARD_GRACE_MS - 1), BoardStep::Wait, "assise avant que sa place soit dite");
        assert_eq!(p.board_step(Boarded { gone: true, busy: true, ..outside }, 10), BoardStep::Done, "le véhicule part");
        assert_eq!(p.board_step(Boarded { other: Some([8, 8]), ..outside }, BOARD_MS - 1), BoardStep::Wait);
        assert!(p.take_blocker().is_none(), "une montée ordinaire ne fait descendre personne");
    }

    /// Le banc prise-1 : la voiture en (−2040,98 ; −5680,00), cap 0 ; son joueur au volant, à la portière, puis à l'arrière.
    #[test]
    #[allow(clippy::approx_constant)]
    fn occupant_a_seated_pose_is_within_the_car_a_door_is_not() {
        let car = [-2040.98, -5680.0, 2.96];
        assert!(within(car, 0.0, [-2041.33, -5679.91, 2.76]), "au volant");
        assert!(within(car, 0.0, [-2041.56, -5679.91, 2.97]), "où elle était posée");
        assert!(!within(car, 0.0, [-2042.30, -5680.09, 3.15]), "à la portière du conducteur");
        assert!(!within(car, 0.0, [-2041.0, -5683.4, 3.0]), "derrière le coffre");
        // Tournée d'un quart vers l'ouest : l'avant vers −x, la portière du conducteur au sud.
        let h = std::f32::consts::FRAC_PI_2;
        assert!(within(car, h, [car[0] - 1.5, car[1] - 0.4, 2.8]));
        assert!(!within(car, h, [car[0] - 0.3, car[1] - 1.3, 3.1]));
    }

    #[test]
    fn occupant_pull_accepts_the_seat_already_given_never_another_vehicle() {
        let mut p = Puppet::new(1);
        let v = [4, 4];
        assert!(p.can_pull(v, -1, || true, || false));
        p.sit(Some((v, -1)));
        assert!(p.can_pull(v, -1, || true, || false), "la place que le serveur lui donne, dite dans le même lot");
        assert!(!p.can_pull(v, 0, || true, || unreachable!()));
        assert!(!p.can_pull([5, 5], -1, || true, || unreachable!()));
        p.sit(None);
        assert!(!p.can_pull(v, -1, || false, || unreachable!()), "trop loin");
        assert!(!p.can_pull(v, -1, || true, || true), "encore dans un véhicule");
    }

    #[test]
    fn occupant_hidden_car_waits_briefly_only_for_an_existing_rider() {
        let mut p = Puppet::new(1);
        assert!(!p.retire_unseated(0));
        p.state = State::Creating(44);
        assert!(p.retire_unseated(0));
        p.state = State::Ready([5, 9]);
        assert!(p.retire_unseated(0));
        p.boarding = Some(([1, 2], -1, 50));
        p.sit(Some(([1, 3], 0)));
        assert!(!p.boards());
        assert!(!p.retire_unseated(SEAT_GRACE_MS - 1));
        assert!(p.retire_unseated(SEAT_GRACE_MS));
        p.wait_for_vehicle(800);
        assert_eq!(p.seat_missing, Some(800));
        p.sit(Some(([1, 3], 0)));
        assert!(p.seat_missing.is_none());
        assert_eq!(p.entity(), Some([5, 9]));
    }

    #[test]
    fn body_range_local_recreation_keeps_queued_actions_of_the_same_life() {
        let mut p = Puppet::new(1);
        let main = macca_sync::Clip { dict: 1, clip: 2, rate: 1.0, ..macca_sync::Clip::NONE };
        p.act(macca_sync::acts::phone(Some(9)));
        p.schedule_clips(1100, macca_sync::ClipPair::single(main));
        p.body_ms = 2000;
        p.recreate_copy();
        assert_eq!(p.pending_actions(), (true, true));
        assert_eq!(p.body_ms, 0);
        p.respawn(1200);
        assert!(!p.pending_actions().1, "la photographie appartient à l'ancienne vie");
    }

    #[test]
    fn a_frozen_copy_or_one_that_acts_does_not_look_for_a_seat() {
        let e = [5, 9];
        let at = |z| Pose { time_ms: 0, position: [1.0, 2.0, z], heading: 0.0, velocity: [0.0; 3], gait: Gait::Still, flags: 0, dead: false };
        let looking = || {
            let mut p = Puppet::new(1);
            p.set_ambient(true);
            assert!(!p.posted(e, &at(3.0), false, 1000), "il vient de s'arrêter");
            assert!(p.posted(e, &at(3.0), false, 1000 + POST_AFTER_MS), "immobile : elle cherche sa place du décor");
            p
        };
        let mut p = looking();
        p.set_frozen(true, true);
        assert!(!p.posted(e, &at(3.0), false, 1800) && p.post.is_none(), "figé : elle le suit tout de suite, sans finir sa recherche");
        assert!(!p.posted(e, &at(3.0), false, 9000), "et n'en commence pas d'autre");
        (p.frozen, p.still, p.arrived) = (false, true, false);
        assert!(!p.posted(e, &at(3.0), false, 9100), "libéré, pas encore arrivée");
        // Assise pour de bon, la figer ne la lève pas.
        let mut p = looking();
        p.post.as_mut().unwrap().held = Some(true);
        p.set_frozen(true, true);
        assert!(p.posted(e, &at(3.0), false, 1800));
        let act = macca_sync::Clip { dict: 1, clip: 2, rate: 1.0, ..macca_sync::Clip::NONE };
        p.clips.want(act, 1900);
        assert!(!p.posted(e, &at(3.0), false, 1900), "le geste de tout le corps d'un script la lève");
        // Il monte à la verticale, déplacé par un script puis porté par un ascenseur : elle le suit, et ne cherche une place qu'une fois arrivé.
        let mut p = looking();
        for step in 1..20 {
            assert!(!p.posted(e, &at(3.0 + step as f32), false, 1800 + step * 100), "{step} m plus haut");
        }
        let mut p = looking();
        let lift = Pose { velocity: [0.0, 0.0, 1.5], ..at(3.1) };
        assert!((1..30).all(|k| !p.posted(e, &lift, false, 1800 + k * 100)));
        assert!(!p.posted(e, &at(3.1), false, 5000) && p.posted(e, &at(3.1), false, 5000 + POST_AFTER_MS));
    }

    #[test]
    fn only_local_death_can_delay_a_live_respawn() {
        let local = Death::Local(500);
        assert!(local.awaiting_confirmation(501));
        assert!(local.awaiting_confirmation(500 + DEATH_WAIT_MS - 1));
        assert!(!local.awaiting_confirmation(500 + DEATH_WAIT_MS));
        assert!(!Death::Confirmed.awaiting_confirmation(501));
    }

    #[test]
    fn the_angle_between_two_aimed_points() {
        let from = [0.0, 0.0, 1.0];
        assert!((angle_between(from, [10.0, 0.0, 1.0], [0.0, 10.0, 1.0]) - std::f32::consts::FRAC_PI_2).abs() < 1e-4);
        assert!(angle_between(from, [10.0, 0.0, 1.0], [20.0, 0.1, 1.0]) < REAIM_ANGLE);
        assert_eq!(angle_between(from, from, [1.0, 0.0, 0.0]), 0.0, "sans direction : rien ne bouge");
    }

    #[test]
    fn a_jump_or_a_climb_is_ordered_once_when_it_starts() {
        // Le saut part au premier relevé qui le dit, pas aux suivants.
        assert_eq!(started(0, JUMP), Some(JUMP));
        assert_eq!(started(JUMP, JUMP), None);
        // Saut et escalade ensemble : le saut d'abord, puis l'escalade.
        assert_eq!(started(0, JUMP | CLIMB), Some(JUMP));
        assert_eq!(started(JUMP, JUMP | CLIMB), Some(CLIMB));
        assert_eq!(started(CROUCH, CROUCH), None);
    }

    #[test]
    fn a_jump_lands_where_the_speed_carries() {
        let still = Pose { time_ms: 0, position: [1.0, 2.0, 3.0], heading: 0.0, velocity: [0.0; 3], gait: Gait::Still, flags: JUMP, dead: false };
        assert_eq!(landing(&still), [1.0, 2.0, 3.0]);
        let running = Pose { velocity: [5.0, 0.0, 1.0], gait: Gait::Run, ..still };
        let at = landing(&running);
        assert!((at[0] - 4.5).abs() < 1e-5 && at[1] == 2.0 && at[2] == 3.0);
    }

    #[test]
    fn the_motion_state_follows_posture_and_gait() {
        assert_eq!(motion_state(true, Gait::Still), motion::CROUCH_IDLE);
        assert_eq!(motion_state(true, Gait::Walk), motion::CROUCH_WALK);
        assert_eq!(motion_state(true, Gait::Sprint), motion::CROUCH_RUN);
        assert_eq!(motion_state(false, Gait::Still), motion::IDLE);
        assert_eq!(motion_state(false, Gait::Run), motion::RUN);
    }
}
