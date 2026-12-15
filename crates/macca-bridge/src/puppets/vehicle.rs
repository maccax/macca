//! Le véhicule d'un autre joueur : créé par la tâche du jeu, retiré. Avec un conducteur (la marionnette de son joueur, assise au
//! volant) : mené par le volant et les pédales reçus, tenus à chaque pas de simulation et corrigés vers sa pose ; freiné à
//! l'arrêt par la tâche de conduite du jeu, qui le mène aussi quand la pose n'a pas de commandes. Sans conducteur : poussé par la
//! vitesse reçue, corrigée à l'horizontale seulement. Replacé au-delà de PLACE_M ; posé à chaque image tant que le jeu le fige
//! (sa naissance). Au volant sans consigne, une marionnette freine : poussée, la copie glissait roues bloquées, et la correction
//! en hauteur la faisait sauter sur place.

use std::collections::VecDeque;
use std::sync::OnceLock;

use super::api::{self, Controls};
pub use super::api::VehiclePath as Pose;
use super::controls;
use super::driver::DISPLAY_DELAY_MS;
use super::game::{self, Ref};
use super::puppet::{BIRTH_AGAIN_MS, BIRTHS_MAX};
use super::signals::{self, Signals};
use super::vehicle_rail::Family;
use super::{vehicle_look, vehicle_rail, vehicle_wear};
use crate::{models, tasks};
use macca_sync::{NetId, VehicleLook, VehiclePose, VehicleWear};

/// Au-delà, le véhicule est replacé ; en deçà, sa vitesse corrige l'écart en 1/GAIN s, au plus CORRECTION_MAX m/s.
const PLACE_M: f32 = 8.0;
const GAIN: f32 = 3.0;
const CORRECTION_MAX: f32 = 15.0;
/// Prolongement après la dernière pose, puis gel.
const EXTRAPOLATION_MS: u64 = 250;
/// Sous FROZEN_SPEED alors que la pose dit plus de MOVING_SPEED : la copie est figée par le jeu. Arrêtée, elle l'est aussi un
/// instant en démarrant : il faut FROZEN_PASSES passages de suite ; et poser une copie la fige (un hélicoptère le restait tout
/// son vol) : tous les FROZEN_AGAIN, elle est réveillée et menée de nouveau.
const FROZEN_SPEED: f32 = 0.05;
const FROZEN_PASSES: u32 = 8;
const FROZEN_AGAIN: u32 = 60;
/// Sans corps physique et à l'arrêt, reposée seulement au-delà : sa hauteur est celle de ses roues ici.
const BODILESS_M: f32 = 0.3;
const BODILESS_HEIGHT_M: f32 = 1.0;
const MOVING_SPEED: f32 = 1.0;
/// Posé un peu au-dessus de sa pose, il retombe sur ses roues : à la hauteur exacte, ses roues partent dans la route.
const PLACE_LIFT_M: f32 = 0.3;

/// Entre deux poses ; la dernière prolongée EXTRAPOLATION_MS à sa vitesse, puis figée.
pub fn interpolate(poses: &[Pose], time_ms: u64) -> Option<Pose> {
    let first = *poses.first()?;
    if time_ms <= first.time_ms {
        return Some(first);
    }
    for w in poses.windows(2) {
        let (a, b) = (w[0], w[1]);
        if time_ms <= b.time_ms {
            let k = (time_ms - a.time_ms) as f32 / (b.time_ms - a.time_ms).max(1) as f32;
            let lerp = |x: [f32; 3], y: [f32; 3]| [x[0] + (y[0] - x[0]) * k, x[1] + (y[1] - x[1]) * k, x[2] + (y[2] - x[2]) * k];
            let angle = |x: f32, y: f32| {
                let d = (y - x + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                x + d * k
            };
            return Some(Pose {
                time_ms,
                position: lerp(a.position, b.position),
                rotation: [angle(a.rotation[0], b.rotation[0]), angle(a.rotation[1], b.rotation[1]), angle(a.rotation[2], b.rotation[2])],
                velocity: lerp(a.velocity, b.velocity),
                controls: match (a.controls, b.controls) {
                    (Some(x), Some(y)) => Some(api::lerp(&x, &y, k)),
                    (x, y) => if k < 0.5 { x } else { y },
                },
                flags: if k < 0.5 { a.flags } else { b.flags },
            });
        }
    }
    let mut p = *poses.last()?;
    let s = (time_ms - p.time_ms).min(EXTRAPOLATION_MS) as f32 / 1000.0;
    for i in 0..3 {
        p.position[i] += p.velocity[i] * s;
    }
    // Figé : à l'arrêt (sa dernière vitesse, imposée sans fin, le ferait partir seul), sans commandes.
    if time_ms - p.time_ms > EXTRAPOLATION_MS {
        (p.velocity, p.controls) = ([0.0; 3], None);
    }
    p.time_ms = time_ms;
    Some(p)
}

/// Ce que reçoit le véhicule cette image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Order {
    /// Trop loin : à cette pose.
    Place([f32; 3], [f32; 3]),
    /// La vitesse à imposer et la rotation à poser.
    Drive([f32; 3], [f32; 3]),
}

/// La hauteur n'est pas corrigée : chaque copie repose sur ses roues et ses suspensions (la corriger la faisait sauter).
pub fn order(current: [f32; 3], wanted: &Pose) -> Order {
    let gap = [wanted.position[0] - current[0], wanted.position[1] - current[1], wanted.position[2] - current[2]];
    let distance = (gap[0] * gap[0] + gap[1] * gap[1] + gap[2] * gap[2]).sqrt();
    if distance > PLACE_M {
        return Order::Place(wanted.position, wanted.rotation);
    }
    let flat = (gap[0] * gap[0] + gap[1] * gap[1]).sqrt();
    let scale = if flat * GAIN > CORRECTION_MAX { CORRECTION_MAX / (flat * GAIN) } else { 1.0 };
    let v = [wanted.velocity[0] + gap[0] * GAIN * scale, wanted.velocity[1] + gap[1] * GAIN * scale, wanted.velocity[2]];
    Order::Drive(v, wanted.rotation)
}

/// Conduit par le jeu : le point de son arc LEAD_S devant sa pose, la vitesse reçue plus le retard le long de la route
/// (CATCH_UP par seconde, plafonnée) ; une nouvelle tâche toutes les TASK_MS au plus. À l'arrêt (sous STOP_SPEED),
/// freiné. Le style de conduite : aucun comportement de circulation (feux, autres véhicules).
const LEAD_S: f32 = 1.0;
const CATCH_UP: f32 = 0.8;
const TASK_MS: u64 = 250;
const STOP_SPEED: f32 = 0.5;
/// Moteur coupé et sous cette vitesse, un aéronef est posé : laissé à la physique.
const AIR_STILL: f32 = 0.3;
const DRIVING_STYLE: u32 = 0;
/// À l'arrêt avant sa pose, il la rejoint à une vitesse de son écart (m/s par m), au plus APPROACH_MAX.
const APPROACH_MAX: f32 = 5.0;
/// À l'arrêt, jamais poussé : contre un obstacle (sa place prise), il sautillait sans fin. À plus de SETTLE_M de sa pose : avec
/// son conducteur, il la rejoint les PARK_RETRY_MS premières ; ensuite, replacé PARK_TRIES fois au plus, PARK_RETRY_MS d'écart.
/// La tâche de conduite s'arrête d'elle-même à 1 m environ du but.
const SETTLE_M: f32 = 2.0;
const PARK_TRIES: u8 = 2;
const PARK_RETRY_MS: u64 = 3000;
/// Le jeu a-t-il encore la copie ? Demandé toutes les EXISTS_EVERY_MS.
const EXISTS_EVERY_MS: u64 = 1000;
/// Son lacet n'est réécrit qu'au-delà de 2° d'écart : à chaque image, la rotation cogne ses ressorts.
const YAW_SLACK: f32 = 0.035;
/// Une voiture sans corps physique, au loin, inclinée de moins que ça (1,5°) : posée à plat.
const FLAT: f32 = 0.026;

/// Comment une copie est menée. Sur une vraie route (70 s, trois tours), les commandes tenues la replacent 1 à 3 fois, à
/// 1,4 à 1,9 m d'écart moyen ; la tâche de conduite seule, 6 à 11 fois, à 2,0 à 2,8 m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    /// La tâche de conduite du jeu vers un point devant sa pose (`MACCA_VEHICLE_CONTROLS=off`).
    Task,
    /// Les commandes reçues, tenues à chaque pas de simulation et corrigées vers sa pose (`MACCA_VEHICLE_CONTROLS=wheels`).
    Wheels,
    /// De même, et sur son rail (`vehicle_rail.rs`).
    Rail,
}

/// Ce que mes balles y cassent, relu au plus toutes les HIT_EVERY_MS.
const HIT_EVERY_MS: u64 = 200;
/// Ses places libres, revues toutes les KEEP_MS.
const KEEP_MS: u64 = 500;

/// Le relevé (hauteur, roues) : toutes les CHECK_MS.
const CHECK_MS: u64 = 250;

/// Ces relevés ne servent qu'aux essais (0,1 ms par image en ville).
fn checking() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| ["MACCA_PUPPET_TRACE", "MACCA_VEHICLE_CHECK", "MACCA_VEHICLE_MIRROR"].iter().any(|v| std::env::var_os(v).is_some()) && !super::cost::detailed())
}

fn setting() -> Mode {
    static SETTING: OnceLock<Mode> = OnceLock::new();
    *SETTING.get_or_init(|| match std::env::var("MACCA_VEHICLE_CONTROLS").as_deref().map(str::trim) {
        Ok("off") => Mode::Task,
        Ok("wheels") => Mode::Wheels,
        _ => Mode::Rail,
    })
}

/// Aux commandes reçues, la correction qui ramène la copie sur sa pose : l'angle de braquage qu'il faudrait (l'écart de
/// cap, plus celui de côté vu à CROSS_GAIN par mètre à sa vitesse), rapporté au braquage des roues STEER_ANGLE ; puis
/// l'écart de vitesse et le retard, en accélérateur ou en frein.
const STEER_ANGLE: f32 = 0.6;
const CROSS_GAIN: f32 = 0.8;
const STEER_FIX_MAX: f32 = 0.5;
const LAG_GAIN: f32 = 0.8;
const PEDAL_GAIN: f32 = 0.15;
const PEDAL_FIX_MAX: f32 = 0.7;

/// `yaw`, `velocity` : ceux de la copie. Le volant est positif vers la gauche.
fn corrected(c: &Controls, current: [f32; 3], yaw: f32, velocity: [f32; 3], wanted: &Pose) -> Controls {
    let (sin, cos) = wanted.rotation[2].sin_cos();
    let (ahead, left) = ([-sin, cos], [-cos, -sin]);
    let gap = [wanted.position[0] - current[0], wanted.position[1] - current[1]];
    let dot = |a: [f32; 2], b: [f32; 2]| a[0] * b[0] + a[1] * b[1];
    let (lag, side) = (dot(gap, ahead), dot(gap, left));
    let pace = dot([wanted.velocity[0], wanted.velocity[1]], ahead);
    let own = dot([velocity[0], velocity[1]], [-yaw.sin(), yaw.cos()]);
    let turn = signed_gap(yaw, wanted.rotation[2]);
    // En marche arrière, le même braquage tourne dans l'autre sens.
    let way = if pace < -STOP_SPEED { -1.0 } else { 1.0 };
    let angle = turn * way + (side * CROSS_GAIN / pace.abs().max(4.0)).atan();
    let steer = (c.steer + (angle / STEER_ANGLE).clamp(-STEER_FIX_MAX, STEER_FIX_MAX)).clamp(-1.0, 1.0);
    let push = ((pace + lag * LAG_GAIN - own) * PEDAL_GAIN).clamp(-PEDAL_FIX_MAX, PEDAL_FIX_MAX);
    // Le long de la marche : la poussée qui manque ; ce qui dépasse l'accélérateur reçu devient du frein.
    let drive = c.throttle.abs() - c.brake + push * way;
    let (gas, brake) = (drive.clamp(0.0, 1.0), (-drive).clamp(0.0, 1.0));
    Controls { steer, throttle: gas * way, brake, handbrake: c.handbrake }
}

/// À l'arrêt sur sa pose, rien ne la mène plus que ses commandes ; elle repart dès qu'il accélère, ou si elle s'est écartée. `was` : elle
/// l'était déjà.
fn rests(c: &Controls, speed: f32, gap: f32, yaw: f32, was: bool) -> bool {
    let (near, straight) = if was { (0.4, 0.1) } else { (0.12, YAW_SLACK) };
    let pulls = c.throttle.abs() > 0.05 && c.brake < 0.1 && c.handbrake < 0.1;
    speed < 0.1 && gap < near && yaw < straight && !pulls
}

/// Son volant, ses pédales (les pneus qui patinent sur place), et le frein à main pour qu'elle ne glisse pas.
fn at_rest(c: &Controls) -> Controls {
    Controls { handbrake: 1.0, ..*c }
}

/// Le relevé depuis le dernier journal : sa hauteur au-dessus du sol (somme, plus basse, plus haute) et ses quatre roues
/// au sol.
#[derive(Default)]
struct Checks {
    samples: u32,
    on_wheels: u32,
    /// Son plus grand coup de volant : le voulu, le sien.
    steer: (f32, f32),
    height: (f32, f32, f32),
}

pub(super) fn angle_gap(a: f32, b: f32) -> f32 {
    signed_gap(a, b).abs()
}

/// De `a` à `b` par le plus court, en radians.
fn signed_gap(a: f32, b: f32) -> f32 {
    (b - a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

/// La vitesse de virage (rad/s) tirée de deux poses, lissée sur TURN_SMOOTH_S ; nulle après un trou de TURN_GAP_S.
const TURN_SMOOTH_S: f32 = 0.2;
const TURN_GAP_S: f32 = 0.5;

fn turn_rate(before: f32, a: &Pose, b: &Pose) -> f32 {
    let dt = b.time_ms.saturating_sub(a.time_ms) as f32 / 1000.0;
    if dt <= 0.0 || dt > TURN_GAP_S {
        return 0.0;
    }
    before + (signed_gap(a.rotation[2], b.rotation[2]) / dt - before) * (dt / TURN_SMOOTH_S).min(1.0)
}

enum State {
    /// Son modèle pas encore connu ici (le registre du jeu lu trop tôt) : son identité, et les essais restants.
    Unknown(u64, u8),
    Loading,
    Creating(u64),
    Ready(Ref),
    Failed,
}

pub struct RemoteVehicle {
    pub netid: NetId,
    /// L'empreinte joaat du modèle.
    model: u32,
    state: State,
    /// Heure de scène en ms.
    poses: VecDeque<Pose>,
    /// Son retard : celui du corps de son conducteur.
    pub delay: super::delay::Delay,
    /// (mandat, séquence) de la dernière pose prise.
    last: Option<(u32, u32)>,
    /// Le relevé au journal toutes les 5 s, quand il roule : l'écart moyen et le plus grand, les remises en place, sa
    /// propre vitesse la plus haute.
    stats: (u64, f32, f32, u32, u32),
    own_speed: f32,
    /// Le vrai véhicule du jeu, pas une copie : jamais supprimé par le pont (la voiture de la partie, par exemple).
    adopted: bool,
    /// `MACCA_VEHICLE_PROBE=1` : les images depuis la création, pendant le sondage des façons de le faire bouger.
    probe: Option<u32>,
    /// Sa vitesse de virage (rad/s), par ses poses.
    turn: f32,
    /// Les passages de suite où le jeu la tient figée alors qu'elle doit bouger.
    frozen: u32,
    /// Un avion, un hélicoptère ou un dirigeable ; lu une fois.
    family: Option<Family>,
    /// La dernière tâche de conduite donnée ; le frein déjà donné à l'arrêt.
    task_ms: u64,
    braking: bool,
    unknown_retry_ms: u64,
    mode: Mode,
    check_ms: u64,
    checks: Checks,
    /// À l'arrêt : depuis quand, les remises à sa pose faites, la dernière.
    stopped_since: Option<u64>,
    /// À l'arrêt sur sa pose ([`rests`]).
    parked: bool,
    /// Les pneus et les vitres que mes balles ont cassés, déjà dits ; quand c'était relu.
    hit: ((u8, u8), u64),
    /// L'état pour lequel elle a été refaite, neuve.
    remade: Option<VehicleWear>,
    /// Son état à sa naissance : des vitres que son modèle n'a pas s'y lisent cassées.
    born: Option<VehicleWear>,
    /// La place où l'on y monte, son volant gardé ([`RemoteVehicle::keep_driver`]), et quand c'était vérifié.
    kept: (Option<i8>, u64),
    park_tries: u8,
    park_ms: u64,
    /// La dernière fois que le jeu l'a dite là.
    exists_ms: u64,
    /// Les commandes tenues ; les remises en place depuis sa création.
    hold: Option<controls::Hold>,
    placed: u32,
    signals: Signals,
    /// Les créations refaites, et pas avant quand.
    births: u8,
    birth_ms: u64,
    /// Les demandes de son modèle restées sans réponse.
    model_tries: u8,
    /// Son apparence chez celui qui la simule ; celle déjà remise à la copie, et quand ; depuis quand elle est attendue ; déjà
    /// recréée pour sa couleur.
    look: Option<VehicleLook>,
    dressed: Option<VehicleLook>,
    dressed_ms: u64,
    waiting_since: Option<u64>,
    reborn: bool,
    /// Figée à sa naissance, depuis quand : elle attend le sol.
    asleep_since: Option<u64>,
    /// Son état chez celui qui la simule ; celui de la copie, né avec elle puis remis.
    wear: Option<VehicleWear>,
    worn: Option<VehicleWear>,
    wear_ms: u64,
}

/// Une copie attend son apparence au plus LOOK_WAIT_MS avant de naître : sa couleur ne change plus ensuite. Un changement est
/// remis au plus toutes les DRESS_MS.
const LOOK_WAIT_MS: u64 = 1500;
const DRESS_MS: u64 = 500;
const WEAR_MS: u64 = 200;
const ASLEEP_MAX_MS: u64 = 10_000;

/// Un modèle que le jeu inscrit en cours de partie est trouvé à la relecture du registre : redemandé pendant 20 s.
const UNKNOWN_TRIES: u8 = 40;
const UNKNOWN_RETRY_MS: u64 = 500;

const STATS_MS: u64 = 5000;

impl RemoteVehicle {
    pub fn new(netid: NetId, model: u32, first: Option<Pose>) -> RemoteVehicle {
        RemoteVehicle {
            netid,
            model,
            state: State::Loading,
            poses: first.into_iter().collect(),
            delay: Default::default(),
            last: None,
            stats: (0, 0.0, 0.0, 0, 0),
            own_speed: 0.0,
            adopted: false,
            probe: None,
            unknown_retry_ms: 0,
            turn: 0.0,
            frozen: 0,
            family: None,
            task_ms: 0,
            braking: false,
            mode: setting(),
            check_ms: 0,
            checks: Checks::default(),
            stopped_since: None,
            parked: false,
            hit: ((0, 0), 0),
            remade: None,
            born: None,
            kept: (None, 0),
            park_tries: 0,
            park_ms: 0,
            exists_ms: 0,
            hold: None,
            placed: 0,
            signals: Signals::default(),
            births: 0,
            birth_ms: 0,
            model_tries: 0,
            look: None,
            dressed: None,
            dressed_ms: 0,
            waiting_since: None,
            reborn: false,
            asleep_since: None,
            wear: None,
            worn: None,
            wear_ms: 0,
        }
    }

    /// Son apparence (`EntityMessage::VehicleLook`).
    pub fn set_look(&mut self, look: &VehicleLook) {
        self.look = Some(*look);
    }

    /// Son état (`EntityMessage::VehicleWear`).
    pub fn set_wear(&mut self, wear: &VehicleWear) {
        if self.wear != Some(*wear) {
            (self.wear, self.hit.0) = (Some(*wear), (0, 0));
        }
    }

    /// Ce que mes balles viennent d'y casser (pneus, vitres), que celui qui la simule ne sait pas. Pendant que je tire.
    pub fn hit_by(&mut self, me: Ref, now_ms: u64) -> Option<(u8, u8)> {
        let v = self.entity().filter(|_| now_ms >= self.hit.1 + HIT_EVERY_MS)?;
        self.hit.1 = now_ms;
        let given = self.worn.or(self.born).filter(|_| game::damaged_by(v, me))?;
        game::clear_last_damage(v);
        let now = vehicle_wear::read(v);
        let (said, new) = (self.hit.0, (now.tyres & !given.tyres, now.windows & !given.windows));
        let new = (new.0 & !said.0, new.1 & !said.1);
        self.hit.0 = (said.0 | new.0, said.1 | new.1);
        (new != (0, 0)).then_some(new)
    }

    /// L'état reçu, remis à la copie ; réparée, elle est recréée, neuve, une fois pour un même état. La mienne, reprise par un autre
    /// (`adopted`), reste là : ce qui ne se répare pas sur place y reste.
    fn wear_out(&mut self, v: Ref, now_ms: u64) {
        let Some(wear) = self.wear.map(|w| vehicle_wear::for_model(&w, self.born.as_ref())).filter(|w| self.worn != Some(*w) && now_ms >= self.wear_ms + WEAR_MS) else { return };
        self.wear_ms = now_ms;
        let given = *self.worn.get_or_insert_with(|| vehicle_wear::read(v));
        if !self.adopted && self.remade != self.wear && !vehicle_wear::apply(v, &given, &wear) {
            tracing::info!(target: "macca_bridge", "véhicules : {:?} réparée, recréée", self.netid);
            self.remade = self.wear;
            self.remove();
            self.state = State::Loading;
            return;
        }
        if self.adopted || self.remade == self.wear {
            vehicle_wear::put(v, &given, &wear);
        }
        self.worn = Some(wear);
    }

    /// L'apparence reçue, remise à la copie ; née sans elle (d'une autre couleur), elle est recréée une fois.
    fn dress(&mut self, v: Ref, now_ms: u64) {
        let Some(look) = self.look.filter(|l| !self.adopted && self.dressed != Some(*l) && now_ms >= self.dressed_ms + DRESS_MS) else { return };
        self.dressed_ms = now_ms;
        let Some(had) = vehicle_look::apply(v, &look) else { return };
        self.dressed = Some(look);
        if vehicle_look::differs(&had, &look) && !self.reborn {
            tracing::info!(target: "macca_bridge", "véhicules : {:?} née avant de connaître son apparence, recréée", self.netid);
            self.reborn = true;
            self.remove();
            self.state = State::Loading;
        } else if look.parts != 0 && had.parts != look.parts {
            tracing::info!(target: "macca_bridge", "véhicules : {:?} : pas les mêmes pièces que l'original", self.netid);
        }
    }

    /// Comment la mener (les essais comparent).
    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    pub fn placed(&self) -> u32 {
        self.placed
    }

    /// Les passes de simulation vues et les commandes remplacées depuis le dernier appel (mode `Wheels`).
    pub fn hold_counts(&self) -> Option<(u32, [u32; 4])> {
        self.hold.as_ref().map(controls::Hold::counts)
    }

    /// La pose affichée à cette heure (les essais la comparent).
    pub fn shown(&mut self, shown_ms: u64) -> Option<Pose> {
        interpolate(self.poses.make_contiguous(), shown_ms)
    }

    /// Une pose locale (les essais), sans paquet.
    pub fn feed(&mut self, new: Pose) {
        if let Some(b) = self.poses.back() {
            if new.time_ms <= b.time_ms {
                return;
            }
            self.turn = turn_rate(self.turn, b, &new);
        }
        self.poses.push_back(new);
    }

    /// Son modèle pas encore trouvé dans le registre du jeu : il sera recherché de nouveau (UNKNOWN_TRIES fois, toutes
    /// les UNKNOWN_RETRY_MS).
    pub fn unknown(netid: NetId, model: u64) -> RemoteVehicle {
        RemoteVehicle { state: State::Unknown(model, UNKNOWN_TRIES), ..RemoteVehicle::new(netid, 0, None) }
    }

    /// Un véhicule qui est déjà là, le vrai (je l'ai créé en le conduisant, puis quitté) : il suit les poses de celui qui
    /// le conduit maintenant, sans copie.
    pub fn adopt(netid: NetId, model: u32, local: Ref) -> RemoteVehicle {
        RemoteVehicle { state: State::Ready(local), adopted: true, ..RemoteVehicle::new(netid, model, None) }
    }

    pub fn entity(&self) -> Option<Ref> {
        match self.state {
            State::Ready(e) => Some(e),
            _ => None,
        }
    }

    /// Je l'ai conduit : c'est maintenant un véhicule de mon jeu, gardé comme un adopté (en le quittant, le serveur me
    /// le renvoie : il ne doit pas disparaître puis revenir).
    pub fn keep(&mut self) {
        self.adopted = true;
    }

    /// Je le conduis : je le simule, aucune pose reçue ne le tire ; celles d'avant sont oubliées (en le quittant, il ne
    /// doit pas revenir où il était).
    pub fn hold(&mut self) {
        self.poses.clear();
    }

    /// Une pose de sa case, si elle est neuve.
    pub fn take(&mut self, p: &VehiclePose, time_ms: u64) {
        let key = (p.header.epoch, p.header.sequence);
        if self.last.is_some_and(|(e, s)| e == key.0 && key.1 <= s) {
            return;
        }
        self.last = Some(key);
        let new = Pose::from_sync(p, time_ms);
        if let Some(b) = self.poses.back() {
            if time_ms <= b.time_ms {
                return;
            }
            self.turn = turn_rate(self.turn, b, &new);
        }
        self.poses.push_back(new);
    }

    /// Une image : la création avance (espacée avec celles des personnages), puis le véhicule suit sa pose affichée ;
    /// `driver` : la marionnette assise à son volant.
    pub fn update(&mut self, shown_ms: u64, driver: Option<Ref>) {
        while self.poses.len() > 2 && self.poses[1].time_ms < shown_ms {
            self.poses.pop_front();
        }
        let Some(wanted) = interpolate(self.poses.make_contiguous(), shown_ms) else { return };
        match self.state {
            State::Unknown(id, tries) => {
                if shown_ms < self.unknown_retry_ms {
                    return;
                }
                self.unknown_retry_ms = shown_ms + UNKNOWN_RETRY_MS;
                match crate::models::joaat_of(id) {
                    Some(joaat) => {
                        tracing::info!(target: "macca_bridge", "véhicules : {:?}, modèle {id:#x} trouvé ({joaat:#x})", self.netid);
                        (self.model, self.state) = (joaat, State::Loading);
                    }
                    None if tries <= 1 => self.fail(&format!("modèle {id:#x} inconnu ici")),
                    None => self.state = State::Unknown(id, tries - 1),
                }
            }
            State::Loading => match models::status(self.model) {
                models::Status::Nothing => models::ask(self.model),
                models::Status::Loaded if self.look.is_none() && shown_ms < *self.waiting_since.get_or_insert(shown_ms) + LOOK_WAIT_MS => {}
                models::Status::Loaded if shown_ms < self.birth_ms || !super::may_create() => {}
                models::Status::Loaded => match models::resolve(self.model) {
                    Ok(m) => {
                        let heading = wanted.rotation[2];
                        self.state = State::Creating(tasks::vehicle_like(m.id, wanted.position, heading, self.look));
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
                Some(tasks::Status::Done(v)) => {
                    game::engine_on(v);
                    self.asleep_since = Some(shown_ms);
                    if std::env::var_os("MACCA_VEHICLE_PROBE").is_some() {
                        self.probe = Some(0);
                    }
                    tracing::info!(target: "macca_bridge", "véhicules : {:?} créé", self.netid);
                    self.births = 0;
                    (self.dressed, self.dressed_ms) = (None, shown_ms);
                    (self.worn, self.wear_ms) = (None, shown_ms);
                    self.born = Some(vehicle_wear::read(v));
                    self.state = State::Ready(v);
                }
                Some(tasks::Status::Failure(e)) => self.try_again(e, shown_ms),
                Some(tasks::Status::Pending) => {}
                None => self.try_again("tâche de création perdue", shown_ms),
            },
            State::Ready(v) => {
                if shown_ms >= self.exists_ms + EXISTS_EVERY_MS {
                    self.exists_ms = shown_ms;
                    if !game::exists(v) {
                        tracing::info!(target: "macca_bridge", "véhicules : {:?} plus là dans le jeu{}", self.netid, if self.adopted { "" } else { ", recréé" });
                        self.state = if self.adopted { State::Failed } else { State::Loading };
                        return;
                    }
                }
                self.dress(v, shown_ms);
                if self.entity() == Some(v) {
                    self.wear_out(v, shown_ms);
                }
                if self.entity() != Some(v) {
                    return;
                }
                let Some(current) = game::coords(v) else { return };
                // Réveillée seulement quand le sol est là : près d'un bâtiment, elle tombait à travers.
                if let Some(since) = self.asleep_since
                    && (game::ground_ready(v) || shown_ms >= since + ASLEEP_MAX_MS)
                {
                    game::wake_physics(v);
                    self.asleep_since = None;
                }
                // Une pose sans commandes ne dit rien de ses signaux.
                if let Some(c) = wanted.controls {
                    let speed = wanted.velocity[0].hypot(wanted.velocity[1]);
                    self.signals.apply(v, signals::with_engine(wanted.flags, speed, c.throttle), shown_ms);
                }
                if let Some(frame) = self.probe {
                    self.probe = probe(v, frame, current);
                    return;
                }
                let gap = ((current[0] - wanted.position[0]).powi(2) + (current[1] - wanted.position[1]).powi(2)).sqrt();
                let speed = (wanted.velocity[0].powi(2) + wanted.velocity[1].powi(2)).sqrt();
                let own = game::velocity(v).map_or(0.0, |v| (v[0] * v[0] + v[1] * v[1]).sqrt());
                self.own_speed = self.own_speed.max(own);
                let own_speed = self.own_speed;
                let (since, sum, max, frames, places) = &mut self.stats;
                (*sum, *max, *frames) = (*sum + gap, max.max(gap), *frames + 1);
                if matches!(order(current, &wanted), Order::Place(..)) {
                    *places += 1;
                }
                if shown_ms >= *since + STATS_MS {
                    let (sum, max, frames, places) = (*sum, *max, *frames, *places);
                    self.stats = (shown_ms, 0.0, 0.0, 0, 0);
                    self.own_speed = 0.0;
                    self.log(speed, own_speed, sum, max, frames, places);
                }
                if checking() && shown_ms >= self.check_ms + CHECK_MS {
                    self.check_ms = shown_ms;
                    self.sample(v, wanted.controls.map(|c| c.steer));
                }
                // Loin, le jeu lui retire son corps physique : elle est posée à chaque passage à sa pose voulue, un mouvement suivi
                // plutôt que des sauts. De même si son corps ne bouge pas alors qu'elle doit rouler (ses premières secondes ; la
                // poser la fige aussi : réveillée tous les FROZEN_AGAIN). La vitesse en dernier : la physique réveillée la reprend.
                let wanted_speed = wanted.velocity.iter().map(|v| v * v).sum::<f32>().sqrt();
                let still = game::velocity(v).is_none_or(|v| v.iter().all(|x| x.abs() < FROZEN_SPEED));
                self.frozen = if still && wanted_speed > MOVING_SPEED { self.frozen + 1 } else { 0 };
                let bodiless = still && vehicle_rail::bodiless(v);
                if self.frozen > 0 && self.frozen.is_multiple_of(FROZEN_AGAIN) && !bodiless {
                    game::wake_physics(v);
                }
                let adrift = gap > BODILESS_M || (current[2] - wanted.position[2]).abs() > BODILESS_HEIGHT_M || wanted_speed > AIR_STILL;
                if (bodiless && adrift) || self.frozen % FROZEN_AGAIN >= FROZEN_PASSES {
                    game::place(v, wanted.position, wanted.rotation[2]);
                    // À plat, son cap suffit : l'incliner coûte la moitié de la pose.
                    if wanted.rotation[0].abs().max(wanted.rotation[1].abs()) > FLAT {
                        game::set_rotation(v, wanted.rotation);
                    }
                    game::set_velocity(v, wanted.velocity);
                    return;
                }
                let order = order(current, &wanted);
                if let Order::Place(p, r) = order {
                    self.placed += 1;
                    game::place(v, [p[0], p[1], p[2] + PLACE_LIFT_M], r[2]);
                    game::set_rotation(v, r);
                    game::set_velocity(v, wanted.velocity);
                    (self.task_ms, self.braking) = (0, false);
                    return;
                }
                // Un aéronef en marche : rien que l'air ne le tient, il est mené en trois dimensions.
                let moving = wanted.velocity.iter().map(|v| v * v).sum::<f32>().sqrt() > AIR_STILL;
                let family = self.family(v);
                if family == Family::Water || (family == Family::Air && (moving || wanted.flags & macca_sync::vehicle_flags::ENGINE != 0)) {
                    if let Some(rotation) = game::rotation(v) {
                        let spin = match self.poses.iter().position(|p| p.time_ms > shown_ms) {
                            Some(n) if n > 0 => vehicle_rail::spin(&self.poses[n - 1], &self.poses[n]),
                            _ => [0.0; 3],
                        };
                        if family == Family::Air {
                            vehicle_rail::fly(v, current, rotation, &wanted, spin);
                        } else {
                            vehicle_rail::sail(v, current, rotation, &wanted, spin);
                        }
                    }
                    // Ses gaz et sa barre : son moteur, son sillage.
                    match wanted.controls.filter(|_| family == Family::Water) {
                        Some(c) => self.hold_controls(v, &c, shown_ms),
                        None => self.hold = None,
                    }
                    return;
                }
                let stopped_ms = if speed < STOP_SPEED {
                    shown_ms - *self.stopped_since.get_or_insert(shown_ms)
                } else {
                    (self.stopped_since, self.park_tries) = (None, 0);
                    0
                };
                if stopped_ms >= PARK_RETRY_MS && gap >= SETTLE_M && self.park_tries < PARK_TRIES && shown_ms >= self.park_ms + PARK_RETRY_MS {
                    let p = wanted.position;
                    game::place(v, [p[0], p[1], p[2] + PLACE_LIFT_M], wanted.rotation[2]);
                    game::set_rotation(v, wanted.rotation);
                    game::set_velocity(v, [0.0; 3]);
                    (self.park_tries, self.park_ms, self.task_ms, self.braking) = (self.park_tries + 1, shown_ms, 0, false);
                    tracing::info!(target: "macca_bridge", "véhicules : {:?} à l'arrêt à {gap:.1} m de sa pose : replacé ({}/{PARK_TRIES})", self.netid, self.park_tries);
                    return;
                }
                // Un conducteur simplifié par le jeu ne reçoit aucun ordre (il fermerait le jeu) : la copie roule sans lui.
                let driver = driver.filter(|&d| super::body::ped_of(d).is_some_and(super::body::takes_orders));
                if let Some(d) = driver.filter(|&d| game::vehicle_of(d) == Some(v)) {
                    match wanted.controls {
                        Some(c) if self.mode != Mode::Task => {
                            let yaw = game::rotation(v).map_or(0.0, |r| angle_gap(r[2], wanted.rotation[2]));
                            self.parked = rests(&c, speed, gap, yaw, self.parked);
                            if self.parked {
                                (self.task_ms, self.braking) = (0, false);
                                self.hold_controls(v, &at_rest(&c), shown_ms);
                            } else {
                                self.hold_wheels(v, current, &wanted, &c, shown_ms);
                            }
                        }
                        _ => {
                            self.hold = None;
                            self.drive_with(d, v, current, &wanted, speed, gap, stopped_ms, shown_ms);
                        }
                    }
                    return;
                }
                self.hold = None;
                if speed < STOP_SPEED {
                    return;
                }
                if let Order::Drive(velocity, r) = order {
                    // Le lacet reçu quand il s'écarte, le tangage et le roulis de la copie : ses roues restent sur le sol.
                    if let Some(now) = game::rotation(v)
                        && angle_gap(now[2], r[2]) > YAW_SLACK
                    {
                        game::set_rotation(v, [now[0], now[1], r[2]]);
                    }
                    game::set_handbrake(v, false);
                    game::set_velocity(v, velocity);
                    let ahead = [-r[2].sin(), r[2].cos()];
                    game::set_forward_speed(v, velocity[0] * ahead[0] + velocity[1] * ahead[1]);
                }
            }
            State::Failed => {}
        }
    }

    /// Un joueur la conduit et il reste une place : on y monte passager, sans le toucher. Pleine, sa place se prend. `me` : où je suis.
    pub fn keep_driver(&mut self, driven: bool, me: [f32; 3], now_ms: u64) {
        let Some(v) = self.entity().filter(|_| now_ms >= self.kept.1 + KEEP_MS || !driven && self.kept.0.is_some()) else { return };
        let seat = if driven { free_seat(v, me) } else { None };
        // Redite : son objet change quand elle est recréée.
        if seat.is_some() || self.kept.0.is_some() {
            super::boarding::keep_wheel(v, seat);
        }
        self.kept = (seat, now_ms);
    }

    fn family(&mut self, v: Ref) -> Family {
        if self.family.is_none() {
            self.family = vehicle_rail::family(v);
        }
        self.family.unwrap_or(Family::Ground)
    }

    /// Une création ratée se refait : le script du jeu qui la portait a pu s'arrêter. Sinon son joueur restait invisible.
    fn try_again(&mut self, why: &str, now_ms: u64) {
        if self.births >= BIRTHS_MAX {
            return self.fail(why);
        }
        tracing::info!(target: "macca_bridge", "véhicules : {:?} pas créé ({why}), repris", self.netid);
        (self.births, self.birth_ms, self.state) = (self.births + 1, now_ms + BIRTH_AGAIN_MS, State::Loading);
    }

    fn fail(&mut self, why: &str) {
        tracing::warn!(target: "macca_bridge", "véhicules : {:?} pas créé ({why})", self.netid);
        self.state = State::Failed;
    }

    /// Avant d'écrire : les commandes de la réserve (encore celles écrites à l'image d'avant ? sinon, ce que le jeu y
    /// a mis), sa hauteur au-dessus du sol et ses roues.
    fn sample(&mut self, v: Ref, steer: Option<f32>) {
        let c = &mut self.checks;
        if let (Some(wanted), Some(own)) = (steer, controls::read(v)) {
            c.steer = if wanted.abs() >= c.steer.0.abs() { (wanted, own.steer) } else { c.steer };
        }
        if let (Some(h), Some(on)) = (game::height_above_ground(v), game::on_all_wheels(v)) {
            let (sum, low, high) = c.height;
            c.height = if c.samples == 0 { (h, h, h) } else { (sum + h, low.min(h), high.max(h)) };
            c.samples += 1;
            c.on_wheels += u32::from(on);
        }
    }

    /// Le relevé toutes les STATS_MS : quand il roule, a été replacé ou ne tient pas sur ses roues ; ses commandes quand
    /// la pose les porte.
    fn log(&mut self, speed: f32, own_speed: f32, sum: f32, max: f32, frames: u32, places: u32) {
        let c = std::mem::take(&mut self.checks);
        let (h_sum, low, high) = c.height;
        let shaky = c.samples > 0 && (high - low > 0.1 || c.on_wheels < c.samples);
        if (speed > 0.5 || places > 0 || shaky || c.steer.0.abs() > 0.2) && frames > 0 {
            tracing::info!(
                target: "macca_bridge",
                "véhicules : {:?} : écart moyen {:.1} m, au plus {:.1} m, {} remises en place, vitesse voulue {:.1} m/s, la sienne au plus {:.1} m/s ; sur ses roues {}/{}, au-dessus du sol {:.2} m (de {:.2} à {:.2}), volant {:.2} pour {:.2}",
                self.netid,
                sum / frames as f32,
                max,
                places,
                speed,
                own_speed,
                c.on_wheels,
                c.samples,
                h_sum / c.samples.max(1) as f32,
                low,
                high,
                c.steer.1,
                c.steer.0
            );
        }
    }

    /// Ses commandes tenues à chaque passe, corrigées vers sa pose ; la tâche de conduite sera redonnée à l'arrêt.
    fn hold_wheels(&mut self, v: Ref, current: [f32; 3], wanted: &Pose, c: &Controls, now_ms: u64) {
        (self.task_ms, self.braking) = (0, false);
        let (Some(rotation), Some(velocity)) = (game::rotation(v), game::velocity(v)) else { return };
        if self.mode == Mode::Rail {
            vehicle_rail::lead(v, current, rotation, velocity, wanted, self.turn);
        }
        self.hold_controls(v, &corrected(c, current, rotation[2], velocity, wanted), now_ms);
    }

    fn hold_controls(&mut self, v: Ref, c: &Controls, now_ms: u64) {
        if self.hold.is_none() {
            self.hold = controls::Hold::take(v);
        }
        if self.hold.as_mut().is_some_and(|h| !h.set(v, c, now_ms)) {
            self.hold = None;
        }
    }

    /// Conduit par sa marionnette : la tâche de conduite du jeu vers un point devant sa pose ; à l'arrêt, freiné sur sa
    /// pose, ou au pas jusqu'à elle s'il s'est arrêté avant.
    #[allow(clippy::too_many_arguments)]
    fn drive_with(&mut self, d: Ref, v: Ref, current: [f32; 3], wanted: &Pose, speed: f32, gap: f32, stopped_ms: u64, now_ms: u64) {
        if speed < STOP_SPEED && (gap < SETTLE_M || stopped_ms >= PARK_RETRY_MS) {
            if !self.braking {
                game::vehicle_action(d, v, 27, 3000);
                self.braking = true;
            }
            return;
        }
        self.braking = false;
        if now_ms < self.task_ms + TASK_MS {
            return;
        }
        self.task_ms = now_ms;
        if speed < STOP_SPEED {
            game::drive_to(d, v, wanted.position, gap.clamp(1.0, APPROACH_MAX), DRIVING_STYLE);
            return;
        }
        let ahead = [wanted.velocity[0] / speed, wanted.velocity[1] / speed];
        let behind = (wanted.position[0] - current[0]) * ahead[0] + (wanted.position[1] - current[1]) * ahead[1];
        let cruise = (speed + behind * CATCH_UP).clamp(0.0, speed * 1.6 + 3.0);
        // Le point de son arc dans LEAD_S : droit devant, la copie coupait les virages.
        let target = super::driver::lead_point(wanted.position, wanted.velocity, self.turn, LEAD_S);
        game::drive_to(d, v, target, cruise, DRIVING_STYLE);
    }

    /// Partie de chez son joueur : ôtée du jeu à son tour.
    pub fn leave(&mut self) {
        let ready = match self.state {
            State::Ready(v) if !self.adopted => Some(v),
            _ => None,
        };
        if let Some(v) = ready {
            super::boarding::keep_wheel(v, None);
            self.kept = (None, 0);
            super::take_away(v, true);
            self.state = State::Failed;
        }
        self.remove();
    }

    /// Une copie est supprimée ; un véhicule adopté reste dans le jeu, libre.
    pub fn remove(&mut self) {
        if let (Some(v), (Some(_), _)) = (self.entity(), self.kept) {
            super::boarding::keep_wheel(v, None);
            self.kept = (None, 0);
        }
        match self.state {
            State::Ready(v) if !self.adopted => game::delete_vehicle(v),
            State::Creating(task) => tasks::abandon(task, game::delete_vehicle),
            _ => {}
        }
        self.hold = None;
        self.state = State::Failed;
    }
}

/// La place libre où monter : devant d'abord (à l'arrière d'un coupé, il faut passer par l'avant), puis derrière de mon côté.
fn free_seat(v: Ref, me: [f32; 3]) -> Option<i8> {
    let (at, heading) = (game::coords(v)?, game::heading(v)?);
    let right = (me[0] - at[0]) * heading.cos() + (me[1] - at[1]) * heading.sin() > 0.0;
    let order: [i8; 3] = if right { [0, 2, 1] } else { [0, 1, 2] };
    let max = game::passengers_max(v);
    order.into_iter().chain(3..max).find(|&s| s < max && game::seat_free(v, s))
}

/// Le sondage, image par image : 40 images par façon (vitesse vers le haut, poussée vers le haut, vitesse vers
/// l'avant, dynamique puis vitesse), la position et la vitesse au journal au début et à la fin de chacune. `None` : fini.
fn probe(v: Ref, frame: u32, at: [f32; 3]) -> Option<u32> {
    const STEP: u32 = 40;
    let (step, k) = (frame / STEP, frame % STEP);
    if step >= 4 {
        return None;
    }
    let names = ["vitesse +z 6", "poussée +z", "vitesse avant 10", "dynamique + vitesse x 6"];
    if k == 0 || k == STEP - 1 {
        tracing::info!(target: "macca_bridge", "véhicules : sondage « {} » image {k} : en {at:.2?}, vitesse lue {:.2?}", names[step as usize], game::velocity(v));
    }
    match step {
        0 => game::set_velocity(v, [0.0, 0.0, 6.0]),
        1 => game::push(v, [0.0, 0.0, 60.0]),
        2 => game::set_forward_speed(v, 10.0),
        _ => {
            if k == 0 {
                game::set_dynamic(v, true);
            }
            game::set_velocity(v, [6.0, 0.0, 0.0]);
        }
    }
    Some(frame + 1)
}

/// L'heure de scène d'une pose reçue, en ms ; la pose affichée a DISPLAY_DELAY_MS de retard.
pub fn shown(now_ms: u64) -> u64 {
    now_ms.saturating_sub(DISPLAY_DELAY_MS)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(time_ms: u64, x: f32, vx: f32, yaw: f32) -> Pose {
        Pose { time_ms, position: [x, 0.0, 0.0], rotation: [0.0, 0.0, yaw], velocity: [vx, 0.0, 0.0], controls: None, flags: 0 }
    }

    #[test]
    fn a_stopped_car_keeps_its_wheel_turned_and_leaves_at_once() {
        let c = Controls { steer: 0.8, ..Controls::default() };
        assert!(rests(&c, 0.0, 0.05, 0.0, false) && !rests(&c, 0.0, 0.3, 0.0, false) && rests(&c, 0.0, 0.3, 0.0, true));
        assert_eq!((at_rest(&c).steer, at_rest(&c).handbrake), (0.8, 1.0));
        let gas = Controls { throttle: 0.6, ..c };
        assert!(!rests(&gas, 0.0, 0.05, 0.0, true));
        assert!(rests(&Controls { brake: 1.0, ..gas }, 0.0, 0.05, 0.0, true), "il patine sur place");
    }

    #[test]
    fn interpolation_and_the_short_way_round() {
        let poses = [pose(0, 0.0, 10.0, 3.0), pose(100, 1.0, 10.0, -3.0)];
        let p = interpolate(&poses, 50).unwrap();
        assert!((p.position[0] - 0.5).abs() < 1e-5);
        // De 3 à −3 rad par le plus court : en passant par π.
        assert!(p.rotation[2].abs() > 3.0, "{}", p.rotation[2]);
        // Prolongée 250 ms au plus, à 10 m/s ; figée ensuite, à l'arrêt.
        assert!((interpolate(&poses, 1000).unwrap().position[0] - 3.5).abs() < 1e-4);
        assert_eq!(interpolate(&poses, 1000).unwrap().velocity, [0.0; 3]);
        assert_eq!(interpolate(&poses, 200).unwrap().velocity[0], 10.0);
    }

    #[test]
    fn the_correction_brings_the_copy_back() {
        let yaw0 = |x: f32, y: f32, v: f32| Pose { position: [x, y, 0.0], velocity: [0.0, v, 0.0], ..pose(0, 0.0, 0.0, 0.0) };
        let c = Controls { throttle: 0.5, ..Controls::default() };
        // Sur sa pose, à sa vitesse : les commandes reçues telles quelles.
        assert_eq!(corrected(&c, [0.0; 3], 0.0, [0.0, 10.0, 0.0], &yaw0(0.0, 0.0, 10.0)), c);
        // Sa pose à gauche (cap au nord : vers −x), ou plus tournée vers la gauche : le volant à gauche.
        assert!(corrected(&c, [0.0; 3], 0.0, [0.0, 10.0, 0.0], &yaw0(-1.0, 0.0, 10.0)).steer > 0.05);
        let turned = Pose { rotation: [0.0, 0.0, 0.2], ..yaw0(0.0, 0.0, 10.0) };
        assert!(corrected(&c, [0.0; 3], 0.0, [0.0, 10.0, 0.0], &turned).steer > 0.2);
        // En retard : plus d'accélérateur ; trop rapide : moins, puis le frein.
        assert!(corrected(&c, [0.0; 3], 0.0, [0.0, 10.0, 0.0], &yaw0(0.0, 2.0, 10.0)).throttle > 0.6);
        let fast = corrected(&c, [0.0; 3], 0.0, [0.0, 16.0, 0.0], &yaw0(0.0, 0.0, 10.0));
        assert!(fast.throttle == 0.0 && fast.brake > 0.1, "{fast:?}");
        // En marche arrière : l'accélérateur reste négatif, et le cap se corrige dans l'autre sens.
        let back = Controls { throttle: -0.5, ..Controls::default() };
        let r = corrected(&back, [0.0; 3], 0.0, [0.0, -5.0, 0.0], &yaw0(0.0, -1.0, -5.0));
        assert!(r.throttle < -0.5 && r.brake == 0.0, "{r:?}");
        let turned = Pose { rotation: [0.0, 0.0, 0.2], ..yaw0(0.0, 0.0, -5.0) };
        assert!(corrected(&back, [0.0; 3], 0.0, [0.0, -5.0, 0.0], &turned).steer < -0.2);
    }

    #[test]
    fn controls_are_mixed_then_dropped_when_frozen() {
        let (mut a, mut b) = (pose(0, 0.0, 10.0, 0.0), pose(100, 1.0, 10.0, 0.0));
        a.controls = Some(Controls { throttle: 1.0, ..Controls::default() });
        b.controls = Some(Controls { steer: 1.0, throttle: 1.0, ..Controls::default() });
        assert!((interpolate(&[a, b], 50).unwrap().controls.unwrap().steer - 0.5).abs() < 1e-5);
        assert_eq!(interpolate(&[a, b], 200).unwrap().controls, b.controls, "prolongée");
        assert_eq!(interpolate(&[a, b], 1000).unwrap().controls, None, "figée");
        assert!(angle_gap(3.1, -3.1) < 0.1, "par le plus court");
    }

    #[test]
    fn the_turn_rate_comes_from_two_poses() {
        let (a, b) = (pose(0, 0.0, 10.0, 3.1), pose(200, 2.0, 10.0, -3.0));
        // 0,18 rad en 0,2 s, par le plus court : 0,9 rad/s, sans lissage sur 200 ms.
        let turn = turn_rate(0.0, &a, &b);
        assert!((turn - (std::f32::consts::TAU - 6.1) / 0.2).abs() < 1e-4, "{turn}");
        assert_eq!(turn_rate(1.0, &a, &pose(900, 2.0, 10.0, -3.0)), 0.0, "après un trou");
        // Le point visé suit l'arc : en tournant à gauche à 10 m/s, il passe à gauche du point droit devant.
        let p = super::super::driver::lead_point([0.0; 3], [0.0, 10.0, 0.0], 0.5, LEAD_S);
        assert!(p[0] < -1.0 && p[1] < 10.0, "{p:?}");
    }

    #[test]
    fn a_vehicle_drives_toward_its_pose_and_is_placed_when_far() {
        let wanted = pose(0, 0.0, 10.0, 0.0);
        // Sur place : la vitesse reçue.
        assert_eq!(order([0.0; 3], &wanted), Order::Drive([10.0, 0.0, 0.0], [0.0, 0.0, 0.0]));
        // 1 m de retard : 3 m/s de plus.
        assert_eq!(order([-1.0, 0.0, 0.0], &wanted), Order::Drive([13.0, 0.0, 0.0], [0.0, 0.0, 0.0]));
        // 7 m de retard : la correction plafonnée à 15 m/s.
        let Order::Drive(v, _) = order([-7.0, 0.0, 0.0], &wanted) else { panic!() };
        assert!((v[0] - 25.0).abs() < 1e-4);
        // Au-delà de 8 m : replacé.
        assert!(matches!(order([-9.0, 0.0, 0.0], &wanted), Order::Place(..)));
    }
}
