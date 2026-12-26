//! L'arrivée d'un joueur soumise aux ressources (`playerConnecting`) : l'une d'elles peut le refuser avec une raison, ou le faire patienter
//! (`deferrals`). Tant qu'il attend, il n'est pas un joueur : ni `GetPlayers`, ni événements, ni personnage, ni place.
//!
//! Il attend dans son jeu, ou dans son lanceur, le jeu fermé. Son tour venu, celui-là est appelé : sa place lui est gardée, et il entre quand son jeu se présente
//! ([`Called`]). Une ressource ne voit pas la différence.
//!
//! La porte d'un serveur plein reste ouverte à ceux qu'une ressource fera patienter (`network_maxWaiting`). Aucune ne dit d'avance qu'elle
//! tient une file : on le voit à ce qu'elle fait ([`Door`]).

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::{Rc, Weak};

use super::{Engine, Player, Resource, Source, State};
use crate::transport::{Message, TURN_EVENT, Target, WAITING_EVENT};
use crate::value::ScriptValue;

pub(super) const EVENT: &str = "playerConnecting";
/// Sans nouvelle d'une ressource qui le retient (`deferrals.update`), le joueur est refusé.
const SILENCE_US: u64 = 5 * 60 * 1_000_000;
const TEXT_MAX: usize = 400;
const REFUSED: &str = "connection refused by the server";
const TOO_LATE: &str = "your slot was given to someone else: your game did not come in time";
/// Patienter plus longtemps devant un serveur plein, c'est faire la queue : une vérification n'en demande pas autant.
const QUEUE_US: u64 = 30 * 1_000_000;
/// Retenu au moins ce temps devant un serveur plein, il fait déjà la queue : son tour, donné trop tôt, ne se perd pas.
const PATIENT_US: u64 = 5 * 1_000_000;
/// Sans file, la porte d'un serveur plein se ferme pour ce temps, puis le double, une heure au plus.
const CLOSED_US: u64 = 5 * 60 * 1_000_000;
const CLOSED_MAX_US: u64 = 60 * 60 * 1_000_000;

struct Connecting {
    record: Player,
    /// Ceux qui le retiennent : leur numéro, leur ressource. Une ressource arrêtée ne retient plus personne.
    holders: Vec<(u64, Rc<str>, Weak<Resource>)>,
    reason: Option<String>,
    /// L'événement est fini : il entre dès que plus personne ne le retient.
    ready: bool,
    /// Sa file l'a laissé passer d'après le nombre de joueurs, mais les places qui restent sont gardées à d'autres, dont le jeu démarre. Il garde son tour : la prochaine est à lui.
    promised: bool,
    /// Son jeu s'est présenté ; faux : il attend dans son lanceur.
    here: bool,
    since: u64,
    deadline: u64,
}

/// Son tour est venu dans son lanceur : sa place l'attend jusqu'à `until`, le temps que son jeu arrive.
struct Called {
    record: Player,
    until: u64,
}

/// La porte d'un serveur plein. Fermée, le joueur l'apprend de la sonde, avant de lancer son jeu pour rien.
#[derive(Default)]
struct Door {
    /// Ce que le réseau en sait : la porte est ouverte, une ressource regarde qui arrive, combien elle en retient. `None` : encore rien.
    told: Cell<Option<(bool, bool, usize)>>,
    /// Quelqu'un y a fait la queue : elle ne se ferme plus.
    queue: Cell<bool>,
    /// Une ressource a laissé passer quelqu'un sans place : fermée jusqu'à cette heure, et pour combien de temps.
    closed_until: Cell<u64>,
    pause: Cell<u64>,
}

#[derive(Default)]
pub(super) struct Arrivals {
    waiting: RefCell<BTreeMap<u32, Connecting>>,
    called: RefCell<BTreeMap<u32, Called>>,
    /// Renvoyés, leur connexion pas encore fermée : ce qu'ils disent encore ne les fait pas frapper de nouveau.
    refused: RefCell<BTreeSet<u32>>,
    tickets: Cell<u64>,
    door: Door,
}

impl Arrivals {
    /// Ceux qui ne sont pas encore entrés et que `hit` retient.
    pub(super) fn those(&self, hit: impl Fn(&Player) -> bool) -> Vec<u32> {
        let (waiting, called) = (self.waiting.borrow(), self.called.borrow());
        let all = waiting.iter().map(|(n, c)| (n, &c.record)).chain(called.iter().map(|(n, c)| (n, &c.record)));
        all.filter(|(_, record)| hit(record)).map(|(n, _)| *n).collect()
    }

    /// Celui qui n'est pas encore entré, retiré.
    fn take(&self, player: u32) -> Option<Player> {
        let waiting = self.waiting.borrow_mut().remove(&player).map(|c| c.record);
        waiting.or_else(|| self.called.borrow_mut().remove(&player).map(|c| c.record))
    }

    /// Une ressource vient de démarrer : elle tient peut-être une file.
    pub(super) fn forget_door(&self) {
        self.door.queue.set(false);
        self.door.closed_until.set(0);
        self.door.pause.set(0);
    }
}

impl Engine {
    /// Il attend dans son lanceur, sans son jeu.
    pub(super) fn away(&self, player: u32) -> bool {
        self.transport.borrow().as_ref().is_some_and(|t| t.away(player))
    }

    /// Le joueur est là (`here`), ou son lanceur frappe pour lui : les ressources d'abord, s'il y en a une qui filtre les arrivées.
    pub(super) fn knock(self: &Rc<Self>, player: u32, record: Player, here: bool) {
        if !self.subscribers.borrow().contains_key(EVENT) {
            return self.let_in(player, record, here);
        }
        let since = self.clock.micros();
        let waiting = Connecting { record, holders: Vec::new(), reason: None, ready: false, promised: false, here, since, deadline: since };
        self.arrivals.waiting.borrow_mut().insert(player, waiting);
        self.ask(player, None);
    }

    /// Ce que les ressources font de lui : toutes, ou celles de `to`.
    fn ask(self: &Rc<Self>, player: u32, to: Option<&[Rc<str>]>) {
        let name = self.arrivals.waiting.borrow_mut().get_mut(&player).map(|c| {
            (c.ready, c.reason, c.deadline) = (false, None, self.clock.micros() + SILENCE_US);
            c.record.name.clone()
        });
        let Some(name) = name else { return };
        if self.trigger_to(to, EVENT, &[name.into()], Source::Player(player)) {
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
        let now = self.clock.micros();
        let (free, others, patient) = {
            let waiting = self.arrivals.waiting.borrow();
            let mine = waiting.get(&player);
            let others = waiting.iter().any(|(n, c)| c.promised && *n != player);
            (mine.is_some_and(|c| c.ready && c.holders.is_empty()), others, mine.is_some_and(|c| now.saturating_sub(c.since) >= PATIENT_US))
        };
        if !free {
            return;
        }
        let slot = self.players.borrow().len() < self.settings.max_players;
        if slot && (patient || self.arrivals.door.queue.get()) && (others || self.full()) {
            if let Some(c) = self.arrivals.waiting.borrow_mut().get_mut(&player) {
                c.promised = true;
            }
            return;
        }
        let left = self.arrivals.waiting.borrow_mut().remove(&player);
        if let Some(c) = left {
            self.let_in(player, c.record, c.here);
        }
    }

    /// Une place se libère : d'abord ceux à qui elle est promise, dans leur ordre d'arrivée.
    fn keep_promises(self: &Rc<Self>) {
        while !self.full() {
            let first = self.arrivals.waiting.borrow().iter().find(|(_, c)| c.promised).map(|(player, _)| *player);
            let next = first.and_then(|player| Some((player, self.arrivals.waiting.borrow_mut().remove(&player)?)));
            let Some((player, c)) = next else { return };
            self.let_in(player, c.record, c.here);
        }
    }

    /// Autant de joueurs que de places, celles qu'on garde comprises.
    fn full(&self) -> bool {
        self.players.borrow().len() + self.arrivals.called.borrow().len() >= self.settings.max_players
    }

    /// Il entre, s'il reste une place ; ou elle l'attend, le temps que son jeu arrive.
    fn let_in(self: &Rc<Self>, player: u32, record: Player, here: bool) {
        if !self.full() {
            return if here { self.welcome(player, record) } else { self.keep_slot(player, record) };
        }
        // Personne ne l'a fait patienter : il n'y a pas de file. Ceux qui étaient déjà en chemin n'allongent rien.
        let (door, now) = (&self.arrivals.door, self.clock.micros());
        if !door.queue.get() && now >= door.closed_until.get() {
            let pause = (door.pause.get() * 2).clamp(CLOSED_US, CLOSED_MAX_US);
            door.pause.set(pause);
            door.closed_until.set(now + pause);
        }
        tracing::info!("{}", macca_locales::say("scripts_full", &[&player, &record.name]));
        self.send_off(player, crate::transport::full(self.settings.max_players));
    }

    /// Renvoyé avant d'être entré : il lit la raison, son jeu se ferme.
    pub(super) fn send_off(&self, player: u32, reason: String) {
        drop(self.arrivals.take(player));
        self.arrivals.refused.borrow_mut().insert(player);
        self.send(Target::Player(player), Message::Kick { reason });
    }

    pub(super) fn sent_off(&self, player: u32) -> bool {
        self.arrivals.refused.borrow().contains(&player)
    }

    /// Son tour est venu, et son jeu n'est pas encore lancé.
    fn keep_slot(&self, player: u32, record: Player) {
        let time = self.settings.arrival;
        tracing::info!("{}", macca_locales::say("scripts_called", &[&player, &record.name, &time.as_secs()]));
        let until = self.clock.micros() + time.as_micros() as u64;
        self.arrivals.called.borrow_mut().insert(player, Called { record, until });
        self.tell_arriving(player, TURN_EVENT, (time.as_secs() as i64).into());
    }

    /// Celui qui attendait dans son lanceur : son jeu se présente, peut-être d'une autre adresse. Appelé, il entre ; sinon il attend la suite dans son jeu.
    pub(super) fn came(self: &Rc<Self>, player: u32, identifiers: Vec<String>, language: String, latent: bool) {
        let called = self.arrivals.called.borrow_mut().remove(&player);
        if let Some(Called { record, .. }) = called {
            return self.welcome(player, Player { identifiers, language, latent, ..record });
        }
        if let Some(c) = self.arrivals.waiting.borrow_mut().get_mut(&player) {
            c.here = true;
            (c.record.identifiers, c.record.language, c.record.latent) = (identifiers, language, latent);
        }
    }

    fn tell_arriving(&self, player: u32, name: &str, value: ScriptValue) {
        let mut payload = Vec::new();
        if crate::msgpack::encode(&ScriptValue::List(vec![value]), &mut payload).is_ok() {
            self.send(Target::Player(player), Message::Event { name: name.into(), payload: payload.into() });
        }
    }

    /// Dit au réseau si un serveur plein laisse encore frapper, si une ressource regarde qui arrive, et combien elle en retient.
    fn tell_door(&self, now: u64) {
        let door = &self.arrivals.door;
        let filtered = self.subscribers.borrow().contains_key(EVENT);
        let open = filtered && (door.queue.get() || now >= door.closed_until.get());
        let state = (open, filtered, self.arrivals.waiting.borrow().len());
        if door.told.get() != Some(state)
            && let Some(t) = &mut *self.transport.borrow_mut()
        {
            t.door(state.0, state.1, state.2);
            door.told.set(Some(state));
        }
    }

    /// Refusé : il lit la raison, son jeu se ferme.
    pub(super) fn turn_away(&self, player: u32, reason: &str) -> bool {
        let Some(record) = self.arrivals.take(player) else { return false };
        let reason = short(reason);
        tracing::info!("{}", macca_locales::say("scripts_refused", &[&player, &record.name, &reason]));
        self.send_off(player, reason);
        true
    }

    /// Parti pendant l'attente.
    pub(super) fn gave_up(&self, player: u32, reason: &str) -> bool {
        self.arrivals.refused.borrow_mut().remove(&player);
        let left = self.arrivals.take(player);
        if let Some(record) = &left {
            tracing::info!("{}", macca_locales::say("scripts_left_waiting", &[&player, &record.name, &reason]));
        }
        left.is_some()
    }

    /// Celui qui n'est pas encore entré : il attend, ou sa place l'attend.
    pub(super) fn connecting(&self, player: u32) -> Option<Player> {
        let waiting = self.arrivals.waiting.borrow().get(&player).map(|c| c.record.clone());
        waiting.or_else(|| self.arrivals.called.borrow().get(&player).map(|c| c.record.clone()))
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
        c.holders.push((ticket, res.name.clone(), Rc::downgrade(res)));
        Some(ticket)
    }

    pub(crate) fn connecting_update(&self, player: u32, text: &str) {
        match self.arrivals.waiting.borrow_mut().get_mut(&player) {
            Some(c) => c.deadline = self.clock.micros() + SILENCE_US,
            None => return,
        }
        self.tell_arriving(player, WAITING_EVENT, short(text).into());
    }

    pub(crate) fn connecting_done(self: &Rc<Self>, player: u32, ticket: Option<u64>, refusal: Option<&str>) {
        if let Some(reason) = refusal {
            // Laissé passer avant, il ne se refuse plus ici, que son jeu soit arrivé ou pas : `DropPlayer` le renvoie.
            if self.arrivals.waiting.borrow().get(&player).is_some_and(|c| !c.promised) {
                self.turn_away(player, reason);
            }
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
        // Son jeu arrivé, plus rien ne presse : il charge, comme celui qui est venu avec son jeu.
        let absent: Vec<u32> = self.arrivals.called.borrow().iter().filter(|(player, c)| now >= c.until && self.away(**player)).map(|(player, _)| *player).collect();
        for player in absent {
            if let Some(record) = self.arrivals.take(player) {
                tracing::info!("{}", macca_locales::say("scripts_never_came", &[&player, &record.name]));
                self.send_off(player, TOO_LATE.to_owned());
            }
        }
        if self.arrivals.waiting.borrow().is_empty() {
            return;
        }
        self.keep_promises();
        let full = self.full();
        let (mut late, mut freed) = (Vec::new(), Vec::new());
        for (&player, c) in self.arrivals.waiting.borrow_mut().iter_mut() {
            if full && now.saturating_sub(c.since) >= QUEUE_US {
                self.arrivals.door.queue.set(true);
            }
            let mut gone = Vec::new();
            c.holders.retain(|(_, name, res)| {
                let runs = res.upgrade().is_some_and(|r| !matches!(r.state.get(), State::Stopped));
                if !runs {
                    gone.push(name.clone());
                }
                runs
            });
            if now >= c.deadline && !c.promised {
                late.push(player);
            } else if !gone.is_empty() {
                freed.push((player, gone));
            }
        }
        for player in late {
            self.turn_away(player, "the server did not answer in time");
        }
        for (player, mut gone) in freed {
            // Redémarrée, celle qui le retenait n'a encore rien dit de lui : elle seule repose sa question, une file à chacun dans l'ordre des numéros. Arrêtée pour de bon, elle ne retient plus personne.
            gone.retain(|name| self.subscribers.borrow().get(EVENT).is_some_and(|all| all.iter().any(|r| r.name == *name)));
            if gone.is_empty() { self.settle(player) } else { self.ask(player, Some(&gone)) }
        }
    }
}

/// Un texte montré au joueur : une ligne, bornée.
fn short(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).take(TEXT_MAX).collect()
}
