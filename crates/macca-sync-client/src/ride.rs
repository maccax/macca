//! Le joueur local dans un véhicule partagé.
//!
//! - La place où monter dans une voiture qu'un autre joueur conduit (`choose_seat`) : libre dans le jeu, chez le serveur et dans
//!   le modèle ; pleine, la montée est arrêtée, sans sortir personne.
//! - Passager, la garde à chaque image (`Ride::guard`) : le jeu lance de lui-même la prise du volant ; elle est arrêtée net et je
//!   suis remis à ma place. Quand le conducteur descend, je reste passager.
//! - La place dite au serveur reste la mienne, jamais le volant d'un autre ; une sortie que rien n'a demandée attend
//!   AWAY_GRACE_MS avant d'être dite.
//! - Une voiture qui roule se rejoint par mise en place directe ; si la garde a agi, la descente est redemandée jusqu'à être
//!   dehors (`Leave`).
//! - La touche d'entrée tenue une seconde vers la voiture d'un autre joueur : je prends sa place, si le serveur le permet
//!   (`sync_carjack`, dit par `Rules`).
//!
//! `MACCA_PUPPET_FLAGS=51,32,140,215` : des drapeaux de personnage posés sur les marionnettes des joueurs (§ 4.9), éteint par
//! défaut : à mesurer au banc un par un, avant de les allumer.
//!
//! `MACCA_SEAT_TRACE=1` : les relevés qui départagent au banc les deux lectures (une prise du volant lancée par le jeu, ou une
//! descente imposée au bout de 3 s) : chaque remise d'une marionnette à sa place, et pendant les TRACE_MS qui suivent mon assise,
//! chaque changement de ma place, de ma prise, de mes tâches de véhicule et de l'état du conducteur.

use std::sync::OnceLock;

use super::game::{self, Ref};
use macca_sync::NetId;

/// Le relevé dure tant après mon assise.
const TRACE_MS: u64 = 20_000;
/// Mes tâches suivies : la sortie (2), l'entrée (157, 0x9d), la prise côté preneur (159), côté victime (160), et celle
/// qui précède la prise du volant depuis une place passager (161).
pub(super) const WATCHED_TASKS: [u32; 5] = [2, 157, 159, 160, 161];

pub(super) fn tracing_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("MACCA_SEAT_TRACE").is_some_and(|v| v != "0"))
}

/// Qui est là : personne, moi, la marionnette du joueur que le serveur met au volant, un autre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Who {
    Nobody,
    Me,
    Driver,
    Other,
}

impl Who {
    pub(super) fn of(e: Option<Ref>, me: Ref, driver: Option<Ref>) -> Who {
        match e {
            None => Who::Nobody,
            Some(e) if e == me => Who::Me,
            Some(e) if Some(e) == driver => Who::Driver,
            Some(_) => Who::Other,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Who::Nobody => "personne",
            Who::Me => "moi",
            Who::Driver => "la copie du conducteur",
            Who::Other => "un autre",
        }
    }
}

/// Ce que le relevé lit à chaque image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Seen {
    /// Ma place (−3 : à pied).
    pub seat: i32,
    pub jacking: bool,
    pub target: Who,
    /// Un bit par tâche de WATCHED_TASKS.
    pub tasks: u8,
    pub wheel: Who,
    /// La copie du conducteur : entité de mission (`None` : pas de copie ou pas de réponse), tirée dehors.
    pub driver_mission: Option<bool>,
    pub driver_jacked: bool,
    /// Une sortie que j'ai demandée moi-même.
    pub ordered_exit: bool,
}

impl Seen {
    fn line(&self) -> String {
        let tasks: Vec<String> = WATCHED_TASKS.iter().enumerate().filter(|(i, _)| self.tasks & (1 << i) != 0).map(|(_, t)| t.to_string()).collect();
        format!(
            "ma place {}, je prends : {} ({}), mes tâches : [{}], au volant : {}, copie du conducteur : mission {}, tirée {}, sortie demandée par nous : {}",
            self.seat,
            self.jacking,
            self.target.word(),
            tasks.join(" "),
            self.wheel.word(),
            self.driver_mission.map_or("?", |m| if m { "oui" } else { "non" }),
            self.driver_jacked,
            self.ordered_exit,
        )
    }
}

/// Le relevé : depuis quand je suis assis, et ce qui a été écrit en dernier.
#[derive(Default)]
pub(super) struct Trace {
    sat: Option<(Ref, u64)>,
    last: Option<Seen>,
}

impl Trace {
    /// Une image. `inside` : mon véhicule s'il est partagé ; `seen` n'est lu que pendant le relevé.
    pub(super) fn frame(&mut self, inside: Option<Ref>, now_ms: u64, seen: impl FnOnce(Ref) -> Seen) {
        match (inside, self.sat) {
            (Some(v), None) => {
                self.sat = Some((v, now_ms));
                tracing::info!(target: "macca_bridge", "places : je m'assois dans {:x}, relevé pendant {} s", v[0], TRACE_MS / 1000);
            }
            (Some(v), Some((was, _))) if v != was => self.sat = Some((v, now_ms)),
            _ => {}
        }
        let Some((v, since)) = self.sat else { return };
        if now_ms >= since + TRACE_MS {
            if inside.is_none() {
                (self.sat, self.last) = (None, None);
            }
            return;
        }
        let now = seen(v);
        if self.last.as_ref() != Some(&now) {
            tracing::info!(target: "macca_bridge", "places : +{} ms : {}", now_ms - since, now.line());
            self.last = Some(now);
        }
    }
}

/// Sorti de mon véhicule sans l'avoir voulu (une remise à ma place me fait sortir une image) : ma place reste dite ce temps-là.
pub(super) const AWAY_GRACE_MS: u64 = 400;
/// Plus vite que ça (m/s), la tâche d'entrée ne rattrape pas la voiture : mise en place directe.
const WARP_SPEED: f32 = 1.0;
/// Un avis au plus toutes les NOTICE_MS.
const NOTICE_MS: u64 = 3000;
/// Une sortie ordonnée par nous le reste ce temps dans le relevé (l'animation de sortie dure 1 à 2 s).
const EXIT_ORDER_MS: u64 = 4000;
/// La touche d'entrée tenue autant depuis le début de la montée : je prends la place du joueur au volant.
const TAKE_HOLD_MS: u64 = 1000;
/// La tâche d'entrée vers son volant, au plus.
const TAKE_TASK_MS: i32 = 10_000;
/// L'entrée (empreinte joaat du nom du jeu précédent).
const INPUT_ENTER: u32 = 0xcefd_9220;
/// La sortie (empreinte joaat du nom du jeu précédent, lue par IS_CONTROL_PRESSED sur ce build).
const INPUT_VEH_EXIT: u32 = 0xfefa_b9b4;
/// La prise du volant depuis une place passager, côté preneur (159), et la tâche qui la précède (161).
const PULL_TASKS: [u32; 2] = [159, 161];
pub(crate) const EXIT_TASK: u32 = 2;
/// La réservation du crochet de la touche pour une voiture pleine : le volant, sans sortir personne.
pub(super) const FULL: i8 = -1;

/// L'ordre des places à essayer : devant d'abord (à l'arrière d'un coupé, il faut passer par l'avant), puis derrière de mon côté.
pub(super) fn seat_order(at: [f32; 3], heading: f32, me: [f32; 3]) -> [i8; 3] {
    let right = (me[0] - at[0]) * heading.cos() + (me[1] - at[1]) * heading.sin() > 0.0;
    if right { [0, 2, 1] } else { [0, 1, 2] }
}

/// La place où monter dans une voiture qu'un autre joueur conduit, dans l'ordre `order` puis les suivantes : libre dans le jeu
/// (`free`), tenue par personne chez le serveur (`held`, un joueur ou un passant, même sans sa marionnette ici), et dans le
/// modèle (`passengers`, `model` : ses places, volant compris ; pas plus de monde qu'il n'en a). `None` : pleine.
pub(super) fn choose_seat(order: &[i8], passengers: i8, model: Option<i32>, free: impl Fn(i8) -> bool, held: impl Fn(i8) -> bool) -> Option<i8> {
    let max = model.map_or(passengers, |m| passengers.min((m - 1).clamp(0, 31) as i8)).clamp(0, 31);
    if let Some(m) = model {
        let taken = (-1..passengers.max(max)).filter(|&s| !free(s) || held(s)).count();
        if taken as i32 >= m {
            return None;
        }
    }
    order.iter().copied().chain(3..max).find(|&s| (0..max).contains(&s) && free(s) && !held(s))
}

/// Ma place de passager d'un véhicule partagé : lequel (ici), son NetId, la place que je tiens, et si la garde a dû agir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Held {
    pub vehicle: Ref,
    pub netid: NetId,
    pub seat: i8,
    pub guarded: bool,
}

/// Ce que fait la garde à cette image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Guard {
    Nothing,
    /// Le jeu me fait prendre le volant : la prise arrêtée net, et je me rassois.
    Stop,
    /// Je suis au volant qu'un autre joueur tient : retour à ma place.
    Back,
}

/// `pulling` : la prise du volant en cours sur moi ; `exiting` : ma sortie ; `other_wheel` : un autre joueur tient le volant chez
/// le serveur ; `wheel_free` : personne ne le tient, ni ici ni chez lui. Avec un passant au volant, le jeu fait comme seul.
pub(super) fn guard(seat: i8, held: &Held, pulling: bool, exiting: bool, other_wheel: bool, wheel_free: bool) -> Guard {
    if exiting || held.seat < 0 {
        Guard::Nothing
    } else if pulling && (other_wheel || wheel_free) {
        Guard::Stop
    } else if seat == -1 && other_wheel {
        Guard::Back
    } else {
        Guard::Nothing
    }
}

/// La descente redemandée jusqu'à être dehors, quand la garde a dû agir : la prise du volant
/// lancée par le jeu prenait la place de l'ordre de sortie, et le passager restait dedans.
#[derive(Default)]
pub(super) struct Leave {
    on: bool,
    since: u64,
    ordered: Option<u64>,
    put_out: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LeaveAct {
    Wait,
    /// Ordonner la sortie, avec ces options.
    Order(u32),
    /// Arrêter la prise d'abord.
    StopAndOrder(u32),
    Out,
    GiveUp,
}

/// L'ordre est redonné au bout de LEAVE_AGAIN_MS (la sortie prend une seconde), au plus toutes les LEAVE_PULL_GAP_MS quand la prise
/// reprend ; au-delà de LEAVE_BAIL_SPEED, l'ordre de sauter ; après LEAVE_PUT_OUT_MS, posé à côté ; abandon à LEAVE_GIVE_UP_MS.
const LEAVE_AGAIN_MS: u64 = 1500;
const LEAVE_PULL_GAP_MS: u64 = 250;
const LEAVE_PUT_OUT_MS: u64 = 4000;
const LEAVE_GIVE_UP_MS: u64 = 7000;
const LEAVE_BAIL_SPEED: f32 = 4.0;
/// Les options de sortie du jeu précédent (0 normale, 4160 sauter, 16 posé à côté) : celles du jeu sont à mesurer au banc.
const EXIT_NORMAL: u32 = 0;
const EXIT_BAIL: u32 = 4160;
const EXIT_PUT_OUT: u32 = 16;

impl Leave {
    /// `exiting` : la sortie du jeu est déjà en cours ; le premier ordre attend alors LEAVE_AGAIN_MS.
    pub(super) fn begin(&mut self, exiting: bool, now_ms: u64) {
        *self = Leave { on: true, since: now_ms, ordered: exiting.then_some(now_ms), put_out: false };
    }

    pub(super) fn on(&self) -> bool {
        self.on
    }

    /// Une image : `inside`, toujours dans le véhicule ; `pulling`, le jeu me fait prendre le volant ; `speed`, celle du véhicule.
    pub(super) fn step(&mut self, inside: bool, pulling: bool, speed: f32, now_ms: u64) -> LeaveAct {
        if !self.on {
            return LeaveAct::Wait;
        }
        if !inside {
            self.on = false;
            return LeaveAct::Out;
        }
        let t = now_ms.saturating_sub(self.since);
        if t >= LEAVE_GIVE_UP_MS {
            self.on = false;
            return LeaveAct::GiveUp;
        }
        let last = t >= LEAVE_PUT_OUT_MS;
        let after = self.ordered.map(|at| now_ms.saturating_sub(at));
        let due = after.is_none_or(|a| a >= LEAVE_AGAIN_MS || (pulling && a >= LEAVE_PULL_GAP_MS)) || (last && !self.put_out);
        if !due {
            return LeaveAct::Wait;
        }
        self.ordered = Some(now_ms);
        self.put_out |= last;
        let flags = if last { EXIT_PUT_OUT } else if speed > LEAVE_BAIL_SPEED { EXIT_BAIL } else { EXIT_NORMAL };
        if pulling { LeaveAct::StopAndOrder(flags) } else { LeaveAct::Order(flags) }
    }
}

/// Ce que le serveur dit d'une place : tenue par un joueur (vrai) ou par un passant (faux).
pub(super) type Holder<'a> = &'a dyn Fn(NetId, i8) -> Option<bool>;

/// Ce que devient une montée à cette image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EntryAct {
    Nothing,
    /// La place d'un autre joueur, la touche encore tenue : la prise peut venir.
    Wait,
    /// Arrêtée : la place est à un autre joueur.
    Refuse,
    /// Mise en place directe : la voiture roule.
    Warp,
    /// Je prends sa place.
    Take,
    /// Je voulais sa place, le serveur ne le permet pas : je monte passager.
    NoTake,
}

/// Une montée à la place `seat`, commencée depuis `elapsed_ms`. `target` : un autre joueur tient cette place ; `other_wheel` :
/// un autre joueur tient le volant ; `key` : la touche d'entrée tenue depuis le début ; `carjack` : le serveur permet de prendre
/// sa place ; `moving` : la voiture roule et la place visée est libre ici.
pub(super) fn entry_act(seat: i8, elapsed_ms: u64, target: bool, other_wheel: bool, key: bool, carjack: bool, moving: bool) -> EntryAct {
    let held = other_wheel && key;
    if moving && seat >= 0 && other_wheel && !target {
        EntryAct::Warp
    } else if held && elapsed_ms >= TAKE_HOLD_MS {
        if carjack { EntryAct::Take } else if target { EntryAct::Refuse } else { EntryAct::NoTake }
    } else if target {
        if held && carjack { EntryAct::Wait } else { EntryAct::Refuse }
    } else {
        EntryAct::Nothing
    }
}

/// Une montée en cours : où, depuis quand, la touche tenue depuis le début, déjà tranchée.
struct Entry {
    vehicle: Ref,
    seat: i8,
    since_ms: u64,
    key: bool,
    done: bool,
}

/// Le joueur local et les véhicules partagés : sa place de passager, la garde, la descente, la montée.
#[derive(Default)]
pub(super) struct Ride {
    pub(super) trace: Trace,
    held: Option<Held>,
    /// Depuis quand je ne suis plus dans mon véhicule (la marge AWAY_GRACE_MS).
    away_since: Option<u64>,
    leave: Leave,
    entry: Option<Entry>,
    /// Le volant que je prends (la touche tenue), et si le serveur le permet (`Rules` ; rien dit : un serveur d'avant, qui tranche).
    taking: Option<Ref>,
    carjack: Option<bool>,
    /// Ma dernière sortie ordonnée par nous.
    exit_ordered_ms: Option<u64>,
    /// Les prises arrêtées par la garde.
    stops: u32,
    notice_ms: u64,
}

impl Ride {
    /// Le volant que je prends à un autre joueur : sa voiture n'a plus de conducteur exclusif, et ma montée y est dite au serveur.
    pub(super) fn taking(&self) -> Option<Ref> {
        self.taking
    }

    /// Une sortie que nous avons ordonnée (la place refusée par le serveur) : le relevé la distingue d'une sortie imposée par le jeu.
    pub(super) fn exit_ordered(&mut self, now_ms: u64) {
        self.exit_ordered_ms = Some(now_ms);
    }

    /// Je sors sur notre ordre : la sortie redemandée (la garde a dû agir), ou ordonnée depuis moins de EXIT_ORDER_MS.
    pub(super) fn leaving(&self, now_ms: u64) -> bool {
        self.leave.on() || self.exit_ordered_ms.is_some_and(|at| now_ms < at + EXIT_ORDER_MS)
    }

    /// Ce que le serveur permet (`EntityMessage::Rules`).
    pub(super) fn set_carjack(&mut self, allowed: bool) {
        self.carjack = Some(allowed);
    }

    /// Le véhicule où je suis passager d'un autre joueur, et ma place.
    #[cfg(test)]
    fn held(&self) -> Option<Held> {
        self.held
    }

    /// Une image, avant que ma place parte au serveur. `netid` : le NetId d'un véhicule d'ici partagé ; `holder` : qui le serveur
    /// met à une place ; `full` : la réservation de ce véhicule le dit plein.
    pub(super) fn frame(&mut self, me: Ref, netid: &dyn Fn(Ref) -> Option<NetId>, holder: Holder<'_>, full: &dyn Fn(Ref) -> bool, now_ms: u64) {
        let inside = game::vehicle_of(me).and_then(|v| Some((v, netid(v)?)));
        let seat = inside.and_then(|_| game::seat(me)).map_or(-3, |s| s.clamp(-3, 15) as i8);
        self.hold(inside, seat, holder, now_ms);
        if let Some(h) = self.held.filter(|h| inside.is_some_and(|(v, _)| v == h.vehicle)) {
            self.sit_tight(me, h, seat, holder, now_ms);
        } else if self.leave.on() {
            self.leave = Leave::default();
        }
        self.board(me, netid, holder, full, now_ms);
    }

    /// Ma place de passager : prise en s'asseyant, suivie d'un changement net (une touche, un script), oubliée après AWAY_GRACE_MS
    /// hors du véhicule ; au volant d'un véhicule que personne d'autre ne tient, je ne suis plus passager.
    fn hold(&mut self, inside: Option<(Ref, NetId)>, seat: i8, holder: Holder<'_>, now_ms: u64) {
        let Some((v, id)) = inside else {
            if self.held.is_some() && now_ms >= *self.away_since.get_or_insert(now_ms) + AWAY_GRACE_MS {
                (self.held, self.away_since) = (None, None);
            }
            return;
        };
        self.away_since = None;
        let other_wheel = holder(id, -1) == Some(true);
        match self.held {
            Some(h) if h.vehicle == v => {
                if seat >= 0 && seat != h.seat {
                    tracing::info!(target: "macca_bridge", "véhicules : je passe de la place {} à la place {seat} dans {id:?}", h.seat);
                    self.held = Some(Held { seat, ..h });
                } else if seat == -1 && !other_wheel {
                    self.held = None;
                }
            }
            _ if seat >= 0 => {
                tracing::info!(target: "macca_bridge", "véhicules : passager de {id:?} à la place {seat}");
                self.held = Some(Held { vehicle: v, netid: id, seat, guarded: false });
            }
            _ => self.held = None,
        }
    }

    /// Assis dans mon véhicule de passager : la garde, puis la descente redemandée si elle a dû agir.
    fn sit_tight(&mut self, me: Ref, h: Held, seat: i8, holder: Holder<'_>, now_ms: u64) {
        let v = h.vehicle;
        let pulling = game::ride::jacking(me) || PULL_TASKS.iter().any(|&t| game::task_active(me, t));
        let exiting = game::task_active(me, EXIT_TASK);
        let other_wheel = holder(h.netid, -1) == Some(true);
        let wheel_free = || holder(h.netid, -1).is_none() && game::ride::occupant(v, -1).is_none_or(|o| o == me);
        if h.guarded && !self.leave.on() && game::ride::control_held(INPUT_VEH_EXIT) {
            self.leave.begin(exiting, now_ms);
            tracing::info!(target: "macca_bridge", "véhicules : je descends de {:?}, la sortie redemandée jusqu'à être dehors", h.netid);
        }
        if self.leave.on() {
            let speed = game::velocity(v).map_or(0.0, |s| (s[0] * s[0] + s[1] * s[1]).sqrt());
            match self.leave.step(true, pulling, speed, now_ms) {
                LeaveAct::Order(flags) => game::ride::leave_with(me, flags),
                LeaveAct::StopAndOrder(flags) => {
                    game::ride::stop_now(me);
                    game::ride::leave_with(me, flags);
                }
                LeaveAct::GiveUp => tracing::info!(target: "macca_bridge", "véhicules : toujours dans {:?} après 7 s d'ordres de sortie", h.netid),
                LeaveAct::Wait | LeaveAct::Out => {}
            }
            return;
        }
        let wheel_free = pulling && !other_wheel && wheel_free();
        match guard(seat, &h, pulling, exiting, other_wheel, wheel_free) {
            Guard::Nothing => {}
            Guard::Stop => {
                game::ride::stop_now(me);
                if game::ride::occupant(v, h.seat).is_none_or(|o| o == me) {
                    game::into_vehicle(me, v, h.seat);
                }
                self.stops += 1;
                self.held = Some(Held { guarded: true, ..h });
                if self.stops <= 3 || self.stops.is_multiple_of(20) {
                    let why = if other_wheel { "le jeu me faisait prendre le volant d'un joueur" } else { "le jeu me faisait passer au volant libre" };
                    tracing::info!(target: "macca_bridge", "véhicules : {why} dans {:?} : arrêté, rassis à la place {} ({} fois)", h.netid, h.seat, self.stops);
                }
            }
            Guard::Back => {
                if game::ride::occupant(v, h.seat).is_none() {
                    game::into_vehicle(me, v, h.seat);
                    tracing::info!(target: "macca_bridge", "véhicules : au volant de {:?} que tient un autre joueur : je reviens à la place {}", h.netid, h.seat);
                }
            }
        }
    }

    /// La montée en cours : une place qu'un autre joueur tient est refusée (la voiture pleine, ou demandée par un script), la
    /// voiture d'un autre joueur qui roule se rejoint par mise en place directe.
    fn board(&mut self, me: Ref, netid: &dyn Fn(Ref) -> Option<NetId>, holder: Holder<'_>, full: &dyn Fn(Ref) -> bool, now_ms: u64) {
        let Some((v, seat)) = game::entering(me) else {
            (self.entry, self.taking) = (None, None);
            return;
        };
        if self.entry.as_ref().is_none_or(|e| (e.vehicle, e.seat) != (v, seat)) {
            // Une autre place dans la même voiture (le jeu la change, ou la prise) : la même montée, la même touche.
            let same = self.entry.as_ref().filter(|e| e.vehicle == v).map(|e| (e.since_ms, e.key));
            let (since_ms, key) = same.unwrap_or_else(|| (now_ms, game::ride::control_held(INPUT_ENTER)));
            self.entry = Some(Entry { vehicle: v, seat, since_ms, key, done: false });
        }
        let Some(id) = netid(v) else { return };
        if self.taking == Some(v) {
            return;
        }
        let other_wheel = holder(id, -1) == Some(true);
        let carjack = self.carjack.unwrap_or(true);
        let Some(e) = self.entry.as_mut().filter(|e| !e.done) else { return };
        if other_wheel && e.key {
            e.key = game::ride::control_held(INPUT_ENTER);
        }
        let target = holder(id, seat) == Some(true);
        let speed = || game::velocity(v).map_or(0.0, |s| (s[0] * s[0] + s[1] * s[1]).sqrt());
        let moving = seat >= 0 && other_wheel && !target && speed() > WARP_SPEED && game::ride::occupant(v, seat).is_none();
        let act = entry_act(seat, now_ms.saturating_sub(e.since_ms), target, other_wheel, e.key, carjack, moving);
        e.done = !matches!(act, EntryAct::Nothing | EntryAct::Wait);
        match act {
            EntryAct::Nothing | EntryAct::Wait => {}
            EntryAct::Refuse => {
                game::clear_tasks(me);
                let key = if !carjack && e.key { "macca.seats.take_refused" } else if full(v) { "macca.seats.full" } else { "macca.seats.taken" };
                tracing::info!(target: "macca_bridge", "véhicules : la place {seat} de {id:?} est à un autre joueur : je ne monte pas ({key})");
                self.notice(key, now_ms);
            }
            EntryAct::Warp => {
                game::into_vehicle(me, v, seat);
                tracing::info!(target: "macca_bridge", "véhicules : {id:?} roule : mis en place {seat} directement");
            }
            EntryAct::Take => {
                // Son volant à nouveau visable par moi : le conducteur exclusif l'interdisait.
                game::ride::clear_exclusive_drivers(v);
                game::enter_vehicle(me, v, -1, TAKE_TASK_MS);
                self.taking = Some(v);
                tracing::info!(target: "macca_bridge", "véhicules : la touche tenue 1 s : je prends le volant de {id:?}");
            }
            EntryAct::NoTake => self.notice("macca.seats.take_refused", now_ms),
        }
    }

    /// Un avis au joueur, à la console (le jeu n'en a pas d'autre pour nous), au plus toutes les NOTICE_MS.
    pub(super) fn notice(&mut self, key: &str, now_ms: u64) {
        if now_ms >= self.notice_ms {
            self.notice_ms = now_ms + NOTICE_MS;
            macca_resources::console::add(macca_locales::text(key));
        }
    }

    /// La place à dire au serveur à la place de celle que lit le jeu : la mienne quand le jeu me met au volant qu'un autre joueur
    /// tient, et la même que juste avant pendant AWAY_GRACE_MS après une sortie. `None` : celle du jeu.
    pub(super) fn reported(&self, inside: Option<NetId>, seat: i8, holder: Holder<'_>, now_ms: u64) -> Option<(NetId, i8)> {
        let h = self.held?;
        match inside {
            Some(id) if id == h.netid && seat == -1 && holder(id, -1) == Some(true) => Some((id, h.seat)),
            None if self.away_since.is_some_and(|since| now_ms < since + AWAY_GRACE_MS) && !self.leave.on() => Some((h.netid, h.seat)),
            _ => None,
        }
    }
}

/// Les drapeaux de personnage au-delà de celui-ci ne sont pas pris (le jeu précédent en a moins de 500).
const FLAG_MAX: u32 = 512;

/// `MACCA_PUPPET_FLAGS` : la liste des drapeaux à poser sur les marionnettes des joueurs, vide par défaut. Numérotation du jeu
/// jamais mesurée par nous : 3 ne peut être sorti de son véhicule, 32 ne réagit pas à une prise, 51 ne passe pas
/// de lui-même au volant, 140, 215 reste dans le véhicule qu'on lui prend. Le 3 seulement si le banc montre qu'il ne fait pas
/// refuser toute la voiture.
pub(super) fn puppet_flags() -> &'static [u32] {
    static FLAGS: OnceLock<Vec<u32>> = OnceLock::new();
    FLAGS.get_or_init(|| std::env::var("MACCA_PUPPET_FLAGS").map(|v| parse_flags(&v)).unwrap_or_default())
}

fn parse_flags(text: &str) -> Vec<u32> {
    let mut flags: Vec<u32> = Vec::new();
    for f in text.split([',', ';', ' ']).filter_map(|w| w.trim().parse::<u32>().ok()).filter(|&f| f < FLAG_MAX) {
        if !flags.contains(&f) {
            flags.push(f);
        }
    }
    flags
}

/// Pose les drapeaux de `MACCA_PUPPET_FLAGS` sur une marionnette de joueur qui vient de naître, et dit au journal ce que le jeu en
/// relit (GET_PED_CONFIG_FLAG).
pub(super) fn flag_puppet(e: Ref) {
    let flags = puppet_flags();
    if flags.is_empty() {
        return;
    }
    let read: Vec<String> = flags
        .iter()
        .map(|&f| {
            game::ride::set_flag(e, f, true);
            let now = game::ride::flag(e, f).map_or("?", |on| if on { "oui" } else { "non" });
            format!("{f} {now}")
        })
        .collect();
    tracing::info!(target: "macca_bridge", "marionnette : drapeaux posés, relus : {}", read.join(", "));
}

/// Mes tâches de WATCHED_TASKS, un bit chacune.
pub(super) fn watched_tasks(me: Ref) -> u8 {
    WATCHED_TASKS.iter().enumerate().fold(0, |m, (i, &t)| if game::task_active(me, t) { m | 1 << i } else { m })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(seat: i32) -> Seen {
        Seen { seat, jacking: false, target: Who::Nobody, tasks: 0, wheel: Who::Driver, driver_mission: Some(true), driver_jacked: false, ordered_exit: false }
    }

    #[test]
    fn the_trace_starts_when_i_sit_and_stops_after_its_window() {
        let mut t = Trace::default();
        let v = [5, 1];
        let mut reads = 0;
        t.frame(None, 0, |_| unreachable!("à pied, rien n'est lu"));
        t.frame(Some(v), 100, |_| {
            reads += 1;
            seen(0)
        });
        assert_eq!(t.last, Some(seen(0)));
        // Descendu pendant le relevé : il continue, la sortie est ce qu'on cherche.
        t.frame(None, 3_900, |_| {
            reads += 1;
            seen(-3)
        });
        assert_eq!(t.last, Some(seen(-3)));
        t.frame(None, 100 + TRACE_MS, |_| unreachable!("le relevé est fini"));
        assert!(t.sat.is_none(), "à pied après le relevé : le suivant repartira de zéro");
        t.frame(Some(v), 30_000, |_| {
            reads += 1;
            seen(0)
        });
        assert_eq!(reads, 3);
    }

    #[test]
    fn a_free_seat_comes_from_the_game_the_server_and_the_model() {
        let all_free = |_: i8| true;
        let nobody = |_: i8| false;
        assert_eq!(choose_seat(&[0, 2, 1], 3, Some(4), all_free, nobody), Some(0), "devant d'abord");
        // Tenue chez le serveur par un joueur dont la marionnette n'est pas encore assise ici.
        assert_eq!(choose_seat(&[0, 2, 1], 3, Some(4), all_free, |s| s == 0), Some(2), "puis derrière de mon côté");
        assert_eq!(choose_seat(&[0, 1, 2], 3, Some(4), |s| s != 0, nobody), Some(1));
        // Le modèle a deux places (volant compris) quand le jeu en dit trois de passagers : une seule pour un passager.
        let driver_here = |s: i8| s != -1;
        assert_eq!(choose_seat(&[0, 1, 2], 3, Some(2), driver_here, nobody), Some(0));
        assert_eq!(choose_seat(&[0, 1, 2], 3, Some(2), driver_here, |s| s == 0), None, "pleine : aucune place, jamais une place prise");
        // Toutes prises : aucune.
        assert_eq!(choose_seat(&[0, 2, 1], 3, Some(4), |_| false, nobody), None);
        assert_eq!(choose_seat(&[0, 2, 1], 3, Some(4), |s| s == 2, |s| s == 2), None, "libre ici, tenue chez le serveur");
        assert_eq!(choose_seat(&[0, 2, 1], 3, None, |s| s == 5, nobody), None);
        // Un modèle qui ne dit rien : les places du jeu, au-delà de l'ordre.
        assert_eq!(choose_seat(&[0, 2, 1], 5, None, |s| s == 4, nobody), Some(4));
        assert_eq!(choose_seat(&[0, 2, 1], 0, None, all_free, nobody), None, "pas de place passager");
    }

    #[test]
    fn the_order_starts_in_front_then_my_side() {
        // Cap 0 : l'avant vers +y, la droite vers +x.
        assert_eq!(seat_order([0.0; 3], 0.0, [2.0, 0.0, 0.0]), [0, 2, 1]);
        assert_eq!(seat_order([0.0; 3], 0.0, [-2.0, 0.0, 0.0]), [0, 1, 2]);
    }

    fn held(seat: i8) -> Held {
        Held { vehicle: [5, 1], netid: NetId { index: 9, generation: 1 }, seat, guarded: false }
    }

    #[test]
    fn the_guard_stops_the_pull_and_keeps_me_a_passenger() {
        let h = held(0);
        assert_eq!(guard(0, &h, true, false, true, false), Guard::Stop, "la prise du volant d'un joueur");
        assert_eq!(guard(0, &h, true, false, false, true), Guard::Stop, "passer au volant libre : je reste passager");
        assert_eq!(guard(0, &h, true, false, false, false), Guard::Nothing, "un passant au volant : le jeu fait comme seul");
        assert_eq!(guard(0, &h, true, true, true, false), Guard::Nothing, "ma sortie n'est jamais arrêtée");
        assert_eq!(guard(-1, &h, false, false, true, false), Guard::Back, "au volant d'un autre joueur");
        assert_eq!(guard(-1, &h, false, false, false, false), Guard::Nothing);
        assert_eq!(guard(0, &h, false, false, true, false), Guard::Nothing);
        assert_eq!(guard(-1, &held(-1), true, false, true, false), Guard::Nothing, "conducteur, pas passager");
    }

    #[test]
    fn the_exit_is_asked_again_until_i_am_out() {
        let mut l = Leave::default();
        assert_eq!(l.step(true, false, 0.0, 0), LeaveAct::Wait, "rien demandé");
        l.begin(false, 1000);
        assert_eq!(l.step(true, false, 0.0, 1000), LeaveAct::Order(EXIT_NORMAL));
        assert_eq!(l.step(true, false, 0.0, 2000), LeaveAct::Wait, "la sortie prend une seconde");
        assert_eq!(l.step(true, false, 6.0, 2500), LeaveAct::Order(EXIT_BAIL), "redonnée, en sautant : la voiture roule");
        assert_eq!(l.step(true, true, 0.0, 2600), LeaveAct::Wait);
        assert_eq!(l.step(true, true, 0.0, 2750), LeaveAct::StopAndOrder(EXIT_NORMAL), "la prise reprend : arrêtée, l'ordre redonné");
        assert_eq!(l.step(true, false, 0.0, 5000), LeaveAct::Order(EXIT_PUT_OUT), "posé à côté");
        assert_eq!(l.step(true, false, 0.0, 5100), LeaveAct::Wait);
        assert_eq!(l.step(true, false, 0.0, 8000), LeaveAct::GiveUp);
        assert!(!l.on());
        // La sortie du jeu déjà en cours : le premier ordre attend ; dehors, c'est fini.
        l.begin(true, 0);
        assert_eq!(l.step(true, false, 0.0, 100), LeaveAct::Wait);
        assert_eq!(l.step(false, false, 0.0, 900), LeaveAct::Out);
        assert!(!l.on());
    }

    #[test]
    fn my_seat_is_held_reported_and_let_go() {
        let (v, id) = ([5, 1], NetId { index: 9, generation: 1 });
        let player_drives = |vehicle: NetId, seat: i8| (vehicle == id && seat == -1).then_some(true);
        let nobody = |_: NetId, _: i8| None;
        let mut r = Ride::default();
        r.hold(Some((v, id)), 0, &player_drives, 0);
        assert_eq!(r.held().map(|h| h.seat), Some(0));
        assert_eq!(r.reported(Some(id), 0, &player_drives, 10), None, "la place du jeu");
        // Le jeu me met au volant qu'un autre joueur tient : ma place reste dite, et je la garde.
        r.hold(Some((v, id)), -1, &player_drives, 20);
        assert_eq!(r.held().map(|h| h.seat), Some(0));
        assert_eq!(r.reported(Some(id), -1, &player_drives, 20), Some((id, 0)));
        // Une sortie d'une image (une remise à ma place) n'est pas dite tout de suite.
        r.hold(None, -3, &player_drives, 100);
        assert_eq!(r.reported(None, -3, &player_drives, 100), Some((id, 0)));
        assert_eq!(r.reported(None, -3, &player_drives, 100 + AWAY_GRACE_MS - 1), Some((id, 0)));
        r.hold(Some((v, id)), 0, &player_drives, 200);
        // Un changement net, par une touche : ma nouvelle place.
        r.hold(Some((v, id)), 2, &player_drives, 300);
        assert_eq!(r.held().map(|h| h.seat), Some(2));
        // Dehors pour de bon.
        r.hold(None, -3, &player_drives, 400);
        assert_eq!(r.reported(None, -3, &player_drives, 400 + AWAY_GRACE_MS), None);
        r.hold(None, -3, &player_drives, 400 + AWAY_GRACE_MS);
        assert_eq!(r.held(), None);
        // Au volant que personne d'autre ne tient : conducteur, plus passager.
        r.hold(Some((v, id)), 1, &nobody, 1000);
        r.hold(Some((v, id)), -1, &nobody, 1100);
        assert_eq!(r.held(), None);
        assert_eq!(r.reported(Some(id), -1, &nobody, 1100), None);
    }

    /// La touche normale fait monter passager ; tenue une seconde vers la voiture d'un autre joueur, je prends sa place si le
    /// serveur le permet. La place d'un joueur sans cela : la montée est arrêtée, sans sortir personne.
    #[test]
    fn an_entry_boards_takes_or_stops() {
        use EntryAct::*;
        // (place, ms depuis le début, place à un joueur, volant à un joueur, touche tenue, prise permise, la voiture roule)
        assert_eq!(entry_act(0, 0, false, true, true, true, false), Nothing, "passager, la touche vient d'être appuyée");
        assert_eq!(entry_act(0, 400, false, true, false, true, false), Nothing, "relâchée : passager");
        assert_eq!(entry_act(0, TAKE_HOLD_MS, false, true, true, true, false), Take, "tenue une seconde");
        assert_eq!(entry_act(0, TAKE_HOLD_MS, false, true, true, false, false), NoTake, "le serveur ne le permet pas : passager");
        assert_eq!(entry_act(0, TAKE_HOLD_MS, false, false, true, true, false), Nothing, "un passant au volant : le jeu fait comme seul");
        // Pleine : le volant visé sans sortir personne.
        assert_eq!(entry_act(-1, 0, true, true, true, true, false), Wait, "la touche encore tenue : la prise peut venir");
        assert_eq!(entry_act(-1, TAKE_HOLD_MS, true, true, true, true, false), Take);
        assert_eq!(entry_act(-1, 300, true, true, false, true, false), Refuse, "relâchée : arrêtée");
        assert_eq!(entry_act(-1, 0, true, true, true, false, false), Refuse, "là où la place ne se prend pas");
        assert_eq!(entry_act(1, 0, true, true, false, true, false), Refuse, "la place d'un autre passager");
        // La voiture d'un joueur qui roule : mise en place directe.
        assert_eq!(entry_act(0, 0, false, true, true, true, true), Warp);
        assert_eq!(entry_act(0, 0, false, false, false, true, true), Nothing, "pas la voiture d'un joueur");
    }

    #[test]
    fn the_puppet_flags_are_read_from_a_list() {
        assert_eq!(parse_flags(""), Vec::<u32>::new(), "éteint par défaut");
        assert_eq!(parse_flags("51, 32,x;140 215,51,999"), [51, 32, 140, 215]);
    }

    #[test]
    fn who_is_in_a_seat() {
        let (me, driver) = ([1, 1], [2, 2]);
        assert_eq!(Who::of(None, me, Some(driver)), Who::Nobody);
        assert_eq!(Who::of(Some(me), me, Some(driver)), Who::Me);
        assert_eq!(Who::of(Some(driver), me, Some(driver)), Who::Driver);
        assert_eq!(Who::of(Some([3, 3]), me, None), Who::Other);
    }
}
