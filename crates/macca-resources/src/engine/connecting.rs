//! L'arrivée d'un joueur soumise aux ressources (`playerConnecting`) : l'une d'elles peut le refuser avec une raison, ou le faire patienter
//! (`deferrals`). Tant qu'il attend, il n'est pas un joueur : ni `GetPlayers`, ni événements, ni personnage, ni place.
//!
//! La porte d'un serveur plein reste ouverte à ceux qu'une ressource fera patienter (`network_maxWaiting`). Aucune ne dit d'avance qu'elle
//! tient une file : on le voit à ce qu'elle fait ([`Door`]).

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};

use super::{Engine, Player, Resource, Source, State};
use crate::transport::{Message, Target};
use crate::value::ScriptValue;

pub(super) const EVENT: &str = "playerConnecting";
/// L'événement qui dit au joueur pourquoi il patiente ; aucune ressource ne le reçoit.
pub(super) const WAITING_EVENT: &str = "macca:waiting";
/// Sans nouvelle d'une ressource qui le retient (`deferrals.update`), le joueur est refusé.
const SILENCE_US: u64 = 5 * 60 * 1_000_000;
const TEXT_MAX: usize = 400;
const REFUSED: &str = "connection refused by the server";
/// Patienter plus longtemps devant un serveur plein, c'est faire la queue : une vérification n'en demande pas autant.
const QUEUE_US: u64 = 30 * 1_000_000;
/// Sans file, la porte d'un serveur plein se ferme pour ce temps, puis le double, une heure au plus.
const CLOSED_US: u64 = 5 * 60 * 1_000_000;
const CLOSED_MAX_US: u64 = 60 * 60 * 1_000_000;

struct Connecting {
    record: Player,
    /// Ceux qui le retiennent : leur numéro, leur ressource. Une ressource arrêtée ne retient plus personne.
    holders: Vec<(u64, Weak<Resource>)>,
    reason: Option<String>,
    /// L'événement est fini : il entre dès que plus personne ne le retient.
    ready: bool,
    since: u64,
    deadline: u64,
}

/// La porte d'un serveur plein. Fermée, le joueur l'apprend de la sonde, avant de lancer son jeu pour rien.
#[derive(Default)]
struct Door {
    /// Ce que le réseau en sait.
    open: Cell<bool>,
    /// Quelqu'un y a fait la queue : elle ne se ferme plus.
    queue: Cell<bool>,
    /// Une ressource a laissé passer quelqu'un sans place : fermée jusqu'à cette heure, et pour combien de temps.
    closed_until: Cell<u64>,
    pause: Cell<u64>,
}

#[derive(Default)]
pub(super) struct Arrivals {
    waiting: RefCell<BTreeMap<u32, Connecting>>,
    tickets: Cell<u64>,
    door: Door,
}

impl Arrivals {
    /// Ceux qui attendent et que `hit` retient.
    pub(super) fn those(&self, hit: impl Fn(&Player) -> bool) -> Vec<u32> {
        self.waiting.borrow().iter().filter(|(_, c)| hit(&c.record)).map(|(n, _)| *n).collect()
    }

    /// Une ressource vient de démarrer : elle tient peut-être une file.
    pub(super) fn forget_door(&self) {
        self.door.queue.set(false);
        self.door.closed_until.set(0);
        self.door.pause.set(0);
    }
}

impl Engine {
    /// Le joueur est là : les ressources d'abord, s'il y en a une qui filtre les arrivées.
    pub(super) fn knock(self: &Rc<Self>, player: u32, record: Player) {
        if !self.subscribers.borrow().contains_key(EVENT) {
            return self.let_in(player, record);
        }
        let name = record.name.clone();
        let since = self.clock.micros();
        let waiting = Connecting { record, holders: Vec::new(), reason: None, ready: false, since, deadline: since + SILENCE_US };
        self.arrivals.waiting.borrow_mut().insert(player, waiting);
        let refused = self.trigger(EVENT, &[name.into()], Source::Player(player));
        if refused {
            let reason = self.arrivals.waiting.borrow().get(&player).and_then(|c| c.reason.clone());
            self.turn_away(player, reason.as_deref().unwrap_or(REFUSED));
            return;
        }
        if let Some(c) = self.arrivals.waiting.borrow_mut().get_mut(&player) {
            c.ready = true;
        }
        self.settle(player);
    }

    /// Plus personne ne le retient : il entre.
    fn settle(self: &Rc<Self>, player: u32) {
        let free = self.arrivals.waiting.borrow().get(&player).is_some_and(|c| c.ready && c.holders.is_empty());
        let left = if free { self.arrivals.waiting.borrow_mut().remove(&player) } else { None };
        if let Some(c) = left {
            self.let_in(player, c.record);
        }
    }

    /// Autant de joueurs que de places.
    fn full(&self) -> bool {
        self.players.borrow().len() >= self.settings.max_players
    }

    /// Il entre, s'il reste une place.
    fn let_in(self: &Rc<Self>, player: u32, record: Player) {
        if !self.full() {
            return self.welcome(player, record);
        }
        // Personne ne l'a fait patienter : il n'y a pas de file. Ceux qui étaient déjà en chemin n'allongent rien.
        let (door, now) = (&self.arrivals.door, self.clock.micros());
        if !door.queue.get() && now >= door.closed_until.get() {
            let pause = (door.pause.get() * 2).clamp(CLOSED_US, CLOSED_MAX_US);
            door.pause.set(pause);
            door.closed_until.set(now + pause);
        }
        tracing::info!("{}", macca_locales::say("scripts_full", &[&player, &record.name]));
        self.send(Target::Player(player), Message::Kick { reason: crate::transport::full(self.settings.max_players) });
    }

    /// Dit au réseau si un serveur plein laisse encore frapper.
    fn tell_door(&self, now: u64) {
        let door = &self.arrivals.door;
        let open = self.subscribers.borrow().contains_key(EVENT) && (door.queue.get() || now >= door.closed_until.get());
        if door.open.replace(open) != open
            && let Some(t) = &mut *self.transport.borrow_mut()
        {
            t.door(open);
        }
    }

    /// Refusé : il lit la raison, son jeu se ferme.
    pub(super) fn turn_away(&self, player: u32, reason: &str) -> bool {
        let Some(c) = self.arrivals.waiting.borrow_mut().remove(&player) else { return false };
        let reason = short(reason);
        tracing::info!("{}", macca_locales::say("scripts_refused", &[&player, &c.record.name, &reason]));
        self.send(Target::Player(player), Message::Kick { reason });
        true
    }

    /// Parti pendant l'attente.
    pub(super) fn gave_up(&self, player: u32, reason: &str) -> bool {
        let left = self.arrivals.waiting.borrow_mut().remove(&player);
        if let Some(c) = &left {
            tracing::info!("{}", macca_locales::say("scripts_left_waiting", &[&player, &c.record.name, &reason]));
        }
        left.is_some()
    }

    pub(super) fn connecting(&self, player: u32) -> Option<Player> {
        self.arrivals.waiting.borrow().get(&player).map(|c| c.record.clone())
    }

    pub(crate) fn connecting_reason(&self, player: u32, reason: String) {
        if let Some(c) = self.arrivals.waiting.borrow_mut().get_mut(&player) {
            c.reason = Some(reason);
        }
    }

    /// `deferrals.defer()` : un numéro à rendre à `connecting_done` ; `None` : il n'attend plus.
    pub(crate) fn connecting_hold(&self, res: &Rc<Resource>, player: u32) -> Option<u64> {
        let mut waiting = self.arrivals.waiting.borrow_mut();
        let c = waiting.get_mut(&player)?;
        let ticket = self.arrivals.tickets.get() + 1;
        self.arrivals.tickets.set(ticket);
        c.holders.push((ticket, Rc::downgrade(res)));
        Some(ticket)
    }

    pub(crate) fn connecting_update(&self, player: u32, text: &str) {
        match self.arrivals.waiting.borrow_mut().get_mut(&player) {
            Some(c) => c.deadline = self.clock.micros() + SILENCE_US,
            None => return,
        }
        let mut payload = Vec::new();
        if crate::msgpack::encode(&ScriptValue::List(vec![short(text).into()]), &mut payload).is_ok() {
            self.send(Target::Player(player), Message::Event { name: WAITING_EVENT.into(), payload: payload.into() });
        }
    }

    pub(crate) fn connecting_done(self: &Rc<Self>, player: u32, ticket: Option<u64>, refusal: Option<&str>) {
        if let Some(reason) = refusal {
            self.turn_away(player, reason);
            return;
        }
        if let Some(c) = self.arrivals.waiting.borrow_mut().get_mut(&player) {
            c.holders.retain(|h| Some(h.0) != ticket);
        }
        self.settle(player);
    }

    /// À chaque tick du serveur : la porte, puis, si quelqu'un attend, les ressources arrêtées et celles qui ne disent plus rien.
    pub(super) fn check_arrivals(self: &Rc<Self>, now: u64) {
        if !self.server() {
            return;
        }
        self.tell_door(now);
        if self.arrivals.waiting.borrow().is_empty() {
            return;
        }
        let full = self.full();
        let (mut late, mut freed) = (Vec::new(), Vec::new());
        for (&player, c) in self.arrivals.waiting.borrow_mut().iter_mut() {
            if full && now.saturating_sub(c.since) >= QUEUE_US {
                self.arrivals.door.queue.set(true);
            }
            let before = c.holders.len();
            c.holders.retain(|(_, res)| res.upgrade().is_some_and(|r| !matches!(r.state.get(), State::Stopped)));
            if now >= c.deadline {
                late.push(player);
            } else if c.holders.len() < before {
                freed.push(player);
            }
        }
        for player in late {
            self.turn_away(player, "the server did not answer in time");
        }
        for player in freed {
            // La file a redémarré : elle reprend ceux qui attendaient, dans l'ordre de leurs numéros.
            let alone = full && self.arrivals.waiting.borrow().get(&player).is_some_and(|c| c.ready && c.holders.is_empty());
            let again = if alone { self.arrivals.waiting.borrow_mut().remove(&player) } else { None };
            match again {
                Some(c) => self.knock(player, c.record),
                None => self.settle(player),
            }
        }
    }
}

/// Un texte montré au joueur : une ligne, bornée.
fn short(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).take(TEXT_MAX).collect()
}
