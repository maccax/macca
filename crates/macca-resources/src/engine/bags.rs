//! Les états attachés à un joueur ou à une entité (`Player(id).state`, `Entity(e).state`), rangés avec l'état global sous une clé composée.
//! Le serveur les envoie à tous, celui d'une entité à ceux qui la connaissent (ils la voient ou la simulent). Un client n'écrit pour tous que le sien et ceux des entités qu'il simule ; le serveur vérifie.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;

use super::flow::By;
use super::{Engine, Global, Side};
use crate::transport::{Message, Target};
use crate::value::ScriptValue;

/// Le nom de l'état global (`GlobalState`) parmi les autres.
pub(super) const GLOBAL: &str = "global";
/// L'événement réseau d'un client qui écrit pour tous : le nom de l'état, la clé, la valeur.
pub(super) const WRITE_EVENT: &str = "macca:state";
/// L'événement local d'un changement, que la couche filtre pour `AddStateBagChangeHandler`.
const CHANGE_EVENT: &str = "macca:stateChange";
/// `0` : seuls les scripts du serveur écrivent les états.
const CLIENT_WRITES: &str = "scripting_clientStateWrites";
/// Devant le nom d'un état attaché, et devant sa clé. Le nom seul, sans clé : tout l'état disparaît.
const MARK: char = '\u{2}';
/// Ce qu'un joueur peut poser sur un même état, et la longueur d'une clé.
const CLIENT_KEYS_MAX: usize = 256;
const KEY_MAX: usize = 128;
/// Les états d'entités disparues : cherchés toutes les 5 s, retirés à la deuxième absence.
const SWEEP_US: u64 = 5_000_000;

#[derive(Default)]
pub(super) struct Bags {
    /// Mes écritures pas encore revenues du serveur, par clé : leur retour ne défait pas une écriture plus récente.
    pending: RefCell<HashMap<String, VecDeque<Arc<[u8]>>>>,
    missing: RefCell<HashSet<String>>,
    /// Les états d'entités suivis, et les joueurs qui les ont. Vide quand la synchronisation ne dit pas qui connaît quoi.
    witnesses: RefCell<HashMap<String, BTreeSet<u32>>>,
    sweep_next: Cell<u64>,
    /// Ce que pèse tout l'état global, clés comprises.
    bytes: Cell<usize>,
    /// Les joueurs dont une écriture n'a pas tenu : dit une fois.
    told: RefCell<HashSet<u32>>,
}

fn full_key(bag: &str, key: &str) -> String {
    if bag == GLOBAL { key.to_owned() } else { format!("{MARK}{bag}{MARK}{key}") }
}

/// Le nom de l'état et la clé ; sans clé, l'état entier.
fn split(full: &str) -> (&str, Option<&str>) {
    match full.strip_prefix(MARK) {
        Some(rest) => rest.split_once(MARK).map_or((rest, None), |(bag, key)| (bag, Some(key))),
        None => (GLOBAL, Some(full)),
    }
}

fn entity_id(bag: &str) -> Option<i64> {
    bag.strip_prefix("entity:")?.parse().ok()
}

fn clean(text: &str) -> bool {
    !text.is_empty() && text.len() <= KEY_MAX && !text.chars().any(char::is_control)
}

impl Engine {
    pub(crate) fn read_bag(&self, bag: &str, key: &str) -> Option<ScriptValue> {
        self.read_state(&full_key(bag, key))
    }

    pub(crate) fn bag_keys(&self, bag: &str) -> Vec<String> {
        let state = self.global_state.borrow();
        if bag == GLOBAL {
            return state.keys().filter(|k| !k.starts_with(MARK)).cloned().collect();
        }
        let prefix = full_key(bag, "");
        state.range(prefix.clone()..).take_while(|(k, _)| k.starts_with(&prefix)).map(|(k, _)| k[prefix.len()..].to_owned()).collect()
    }

    /// Écrit une clé ; `nil` la retire. `replicated` : chez tous, sinon de ce côté seulement.
    pub(crate) fn write_bag(self: &Rc<Self>, by: By, bag: &str, key: &str, value: ScriptValue, replicated: bool) -> Result<(), String> {
        if bag == GLOBAL && !self.server() {
            return Err("GlobalState can only be written on the server".to_owned());
        }
        if bag != GLOBAL && !(clean(bag) && clean(key)) {
            return Err(format!("state: a key is a text of 1 to {KEY_MAX} characters"));
        }
        let mut payload = Vec::new();
        crate::msgpack::encode(&value, &mut payload)?;
        let full = full_key(bag, key);
        if full.len() + payload.len() > self.settings.max_event {
            return Err(format!("{}.{key}: {} bytes, maximum {}", label(bag), full.len() + payload.len(), self.settings.max_event));
        }
        let payload: Arc<[u8]> = payload.into();
        if !self.server() && replicated && !bag.starts_with("localEntity:") {
            let mut arguments = Vec::new();
            crate::msgpack::encode(&ScriptValue::List(vec![bag.into(), key.into(), value.clone()]), &mut arguments)?;
            self.bags.pending.borrow_mut().entry(full.clone()).or_default().push_back(payload.clone());
            self.send(Target::Server, Message::Event { name: WRITE_EVENT.into(), payload: arguments.into() });
        }
        self.state_has_room(&full, &value, payload.len()).map_err(|why| format!("{}.{key}: {why}", label(bag)))?;
        let replicated = replicated && self.server();
        if self.set_state(&full, value, &payload, replicated, 0) && replicated {
            self.send_state(by, bag, &full, payload);
        }
        Ok(())
    }

    /// Côté serveur : l'état entier a-t-il la place pour cette valeur, à la place de la sienne ?
    fn state_has_room(&self, full: &str, value: &ScriptValue, payload: usize) -> Result<(), String> {
        if !self.server() || matches!(value, ScriptValue::Nil) {
            return Ok(());
        }
        let (most, known) = (self.settings.state_max, self.global_state.borrow().get(full).map_or(0, Global::weight));
        if self.bags.bytes.get() - known + full.len() + payload > most {
            return Err(format!("all the states of the server hold {most} bytes at most (scripting_stateBytes), each player who joins receives them"));
        }
        Ok(())
    }

    /// Chez tous ; pour une entité, chez ceux qui la connaissent. Suivie depuis cet instant, ils la reçoivent avec le prochain relevé.
    fn send_state(&self, by: By, bag: &str, full: &str, payload: Arc<[u8]>) {
        let scoped = entity_id(bag).zip(self.sync().filter(|s| s.tells_witnesses()));
        let target = match scoped {
            None => Target::All,
            Some((id, sync)) => {
                let mut all = self.bags.witnesses.borrow_mut();
                match all.get(bag) {
                    Some(known) if known.is_empty() => return,
                    Some(known) => Target::Group(known.iter().copied().collect()),
                    None => {
                        all.insert(bag.to_owned(), BTreeSet::new());
                        sync.watch(id, true);
                        return;
                    }
                }
            }
        };
        if self.flowing.get() {
            // Sans le numéro du joueur ou de l'entité : la même clé chez cent joueurs est une seule dépense.
            let of = match bag.split_once(':') {
                None => "GlobalState",
                Some(("player", _)) => "Player.state",
                Some(_) => "Entity.state",
            };
            self.flows(by, &format!("{of}.{}", split(full).1.unwrap_or_default()), full.len() + payload.len(), &target);
        }
        self.send(target, Message::State { key: full.into(), payload });
    }

    /// Ceux qui commencent à connaître une entité reçoivent son état, ceux qui cessent l'oublient.
    pub(super) fn turn_witnesses(&self) {
        if self.bags.witnesses.borrow().is_empty() {
            return;
        }
        let Some(sync) = self.sync() else { return };
        for (player, id, knows) in sync.witnesses() {
            let bag = format!("entity:{id}");
            let knows = knows && self.players.borrow().contains_key(&player);
            let changed = match self.bags.witnesses.borrow_mut().get_mut(&bag) {
                Some(all) if knows => all.insert(player),
                Some(all) => all.remove(&player),
                None => false,
            };
            if !changed {
                continue;
            }
            if knows {
                let prefix = full_key(&bag, "");
                let keys: Vec<(Arc<str>, Arc<[u8]>)> = {
                    let state = self.global_state.borrow();
                    let mine = state.range(prefix.clone()..).take_while(|(k, _)| k.starts_with(&prefix));
                    mine.filter(|(_, g)| g.replicated).map(|(_, g)| (g.key.clone(), g.payload.clone())).collect()
                };
                for (key, payload) in keys {
                    self.send(Target::Player(player), Message::State { key, payload });
                }
            } else {
                self.send_forget(Target::Player(player), &bag);
            }
        }
    }

    pub(super) fn forget_witness(&self, player: u32) {
        for all in self.bags.witnesses.borrow_mut().values_mut() {
            all.remove(&player);
        }
        self.bags.told.borrow_mut().remove(&player);
    }

    /// Un joueur qui arrive ne reçoit pas cette clé d'avance : c'est l'état d'une entité, qu'il aura en la voyant.
    pub(super) fn comes_with_its_entity(&self, full: &str) -> bool {
        entity_id(split(full).0).is_some() && self.sync().is_some_and(|s| s.tells_witnesses())
    }

    fn send_forget(&self, target: Target, bag: &str) {
        let mut nothing = Vec::new();
        if crate::msgpack::encode(&ScriptValue::Nil, &mut nothing).is_ok() {
            self.send(target, Message::State { key: format!("{MARK}{bag}").into(), payload: nothing.into() });
        }
    }

    /// Range une valeur après l'avoir dite aux ressources (`AddStateBagChangeHandler` : l'ancienne se lit encore). Faux : la même.
    fn set_state(self: &Rc<Self>, full: &str, value: ScriptValue, payload: &Arc<[u8]>, replicated: bool, from: u32) -> bool {
        if let Some(known) = self.global_state.borrow_mut().get_mut(full) {
            // La même valeur : jamais un changement, mais elle peut passer de mon côté à tous.
            if known.payload == *payload {
                let wider = replicated && !known.replicated;
                known.replicated |= replicated;
                return wider;
            }
        } else if matches!(value, ScriptValue::Nil) {
            return false;
        }
        let watched = self.subscribers.borrow().contains_key(CHANGE_EVENT);
        if watched
            && let (bag, Some(key)) = split(full)
            && !(bag == GLOBAL && key.starts_with(super::NAME_KEYS))
        {
            let shared = replicated || self.side == Side::Client;
            let said = [bag.into(), key.into(), value.clone(), i64::from(from).into(), shared.into()];
            self.trigger(CHANGE_EVENT, &said, super::Source::Locale);
        }
        if let (bag, Some(key)) = split(full) {
            self.note_door(bag, key, &value);
        }
        let mut state = self.global_state.borrow_mut();
        let new = (!matches!(value, ScriptValue::Nil)).then(|| Global { value, key: full.into(), payload: payload.clone(), replicated, by_player: from != 0 });
        let added = new.as_ref().map_or(0, Global::weight);
        let before = match new {
            Some(new) => state.insert(full.to_owned(), new),
            None => state.remove(full),
        };
        self.bags.bytes.set(self.bags.bytes.get() + added - before.map_or(0, |g| g.weight()));
        true
    }

    /// Côté client : une valeur dite par le serveur.
    pub(super) fn received_state(self: &Rc<Self>, full: &str, payload: &Arc<[u8]>) {
        if let (bag, None) = split(full) {
            return self.forget_bag(bag);
        }
        {
            let mut pending = self.bags.pending.borrow_mut();
            if let Some(mine) = pending.get_mut(full) {
                // Le retour d'une de mes écritures : la plus récente est déjà là. Autre chose : un autre a écrit, il l'emporte.
                let echo = mine.front() == Some(payload);
                if echo {
                    mine.pop_front();
                }
                let newer = echo && !mine.is_empty();
                if !newer {
                    pending.remove(full);
                }
                if newer {
                    return;
                }
            }
        }
        match crate::msgpack::decode(payload) {
            Ok(value) => {
                self.set_state(full, value, payload, true, 0);
            }
            Err(e) => self.rare_alert("etat", || format!("cannot decode state '{}': {e}", full.replace(MARK, " "))),
        }
    }

    /// Côté serveur : un joueur écrit un état pour tous.
    pub(super) fn player_state(self: &Rc<Self>, player: u32, payload: &[u8]) {
        match self.accept_state(player, payload) {
            Ok(None) => {}
            // Il n'y a pas la place : ce joueur n'y peut souvent rien, un script l'écrit pour lui. Dit une fois, sans autre suite.
            Ok(Some(why)) => {
                if self.bags.told.borrow_mut().insert(player) {
                    self.output.alert(&format!("player {player} ({}): {why}. Said once for this player", self.player_name(player)));
                }
            }
            Err(reason) => self.rare_alert(&format!("etat:{player}"), || format!("state written by player {player} rejected: {reason}")),
        }
    }

    /// Range la valeur ; rend pourquoi elle n'a pas tenu, avec le nom de sa clé.
    fn accept_state(self: &Rc<Self>, player: u32, payload: &[u8]) -> Result<Option<String>, String> {
        if payload.len() > self.settings.max_event {
            return Err("too large".to_owned());
        }
        if self.convars.borrow().get(CLIENT_WRITES).is_some_and(|c| matches!(c.value.trim(), "0" | "false")) {
            return Err(format!("{CLIENT_WRITES} is 0"));
        }
        let mut arguments = crate::msgpack::decode_arguments(payload).map_err(|e| e.to_string())?.into_iter();
        let (Some(bag), Some(key), value) = (arguments.next(), arguments.next(), arguments.next().unwrap_or(ScriptValue::Nil)) else {
            return Err("incomplete".to_owned());
        };
        let (Some(bag), Some(key)) = (bag.as_text(), key.as_text()) else { return Err("no name".to_owned()) };
        if !(clean(bag) && clean(key)) {
            return Err("invalid name".to_owned());
        }
        let owns = match bag.split_once(':') {
            Some(("player", id)) => id == player.to_string(),
            Some(("entity", id)) => id.parse().ok().and_then(|id| self.sync()?.entity(id)).is_some_and(|e| e.owner == player),
            _ => false,
        };
        if !owns {
            return Err(format!("'{bag}' belongs to someone else"));
        }
        let full = full_key(bag, key);
        let new = !self.global_state.borrow().contains_key(&full);
        if new && self.bag_keys(bag).len() >= CLIENT_KEYS_MAX {
            return Err(format!("'{bag}' already has {CLIENT_KEYS_MAX} keys"));
        }
        let mut encoded = Vec::new();
        crate::msgpack::encode(&value, &mut encoded)?;
        // Retirer une valeur se fait toujours ; celles des scripts du serveur ne comptent pas.
        if !matches!(value, ScriptValue::Nil) {
            let prefix = full_key(bag, "");
            let state = self.global_state.borrow();
            let others = state.range(prefix.clone()..).take_while(|(k, _)| k.starts_with(&prefix)).filter(|(k, g)| g.by_player && **k != full);
            let most = self.settings.player_state_max;
            if others.map(|(_, g)| g.weight()).sum::<usize>().saturating_add(full.len() + encoded.len()) > most {
                return Ok(Some(format!("'{key}' is not written on '{bag}', what players write on one state holds {most} bytes at most (scripting_playerStateBytes)")));
            }
        }
        if let Err(why) = self.state_has_room(&full, &value, encoded.len()) {
            return Ok(Some(format!("'{key}' is not written on '{bag}', {why}")));
        }
        let encoded: Arc<[u8]> = encoded.into();
        if self.set_state(&full, value, &encoded, true, player) {
            self.send_state(By::Players, bag, &full, encoded);
        }
        Ok(None)
    }

    /// L'état d'un joueur parti ou d'une entité disparue, retiré partout.
    pub(super) fn drop_bag(&self, bag: &str) {
        if self.bag_keys(bag).is_empty() {
            return;
        }
        self.forget_bag(bag);
        if !self.server() {
            return;
        }
        match self.bags.witnesses.borrow_mut().remove(bag) {
            Some(known) => {
                if let Some((id, sync)) = entity_id(bag).zip(self.sync()) {
                    sync.watch(id, false);
                }
                if !known.is_empty() {
                    self.send_forget(Target::Group(known.into_iter().collect()), bag);
                }
            }
            None => self.send_forget(Target::All, bag),
        }
    }

    fn forget_bag(&self, bag: &str) {
        let prefix = full_key(bag, "");
        self.bags.pending.borrow_mut().retain(|k, _| !k.starts_with(&prefix));
        let keys = self.bag_keys(bag);
        let mut state = self.global_state.borrow_mut();
        for key in keys {
            let gone = state.remove(&full_key(bag, &key)).map_or(0, |g| g.weight());
            self.bags.bytes.set(self.bags.bytes.get() - gone);
        }
    }

    /// Les entités partagées dont l'état a cette clé, et sa valeur.
    pub(super) fn entities_with(&self, key: &str) -> Vec<(i64, ScriptValue)> {
        let found: Vec<(i64, String)> = {
            let (state, start) = (self.global_state.borrow(), format!("{MARK}entity:"));
            let all = state.range(start.clone()..).take_while(|(k, _)| k.starts_with(&start));
            all.filter_map(|(full, _)| match split(full) {
                (bag, Some(k)) if k == key => Some((entity_id(bag)?, full.clone())),
                _ => None,
            })
            .collect()
        };
        found.into_iter().filter_map(|(id, full)| Some((id, self.read_state(&full)?))).collect()
    }

    /// De temps en temps : les états dont l'entité n'existe plus.
    pub(super) fn sweep_bags(&self, now: u64) {
        if now < self.bags.sweep_next.get() {
            return;
        }
        self.bags.sweep_next.set(now + SWEEP_US);
        let kind = if self.server() { "entity:" } else { "localEntity:" };
        let mut bags: Vec<String> = Vec::new();
        {
            let state = self.global_state.borrow();
            let start = format!("{MARK}{kind}");
            for (full, _) in state.range(start.clone()..).take_while(|(k, _)| k.starts_with(&start)) {
                if let (bag, Some(_)) = split(full)
                    && bags.last().is_none_or(|last| last != bag)
                {
                    bags.push(bag.to_owned());
                }
            }
        }
        let gone = |bag: &String| {
            let Some(id) = bag[kind.len()..].parse::<i64>().ok() else { return true };
            if self.server() {
                return self.sync().is_some_and(|s| s.entity(id).is_none());
            }
            let reference = self.entities.borrow_mut().reference(id);
            !self.host.as_deref().zip(reference).is_some_and(|(h, r)| h.entity_exists(r))
        };
        let absent: HashSet<String> = bags.into_iter().filter(gone).collect();
        let before = self.bags.missing.replace(HashSet::new());
        let (dead, waiting): (Vec<String>, Vec<String>) = absent.into_iter().partition(|b| before.contains(b));
        for bag in dead {
            self.drop_bag(&bag);
        }
        self.bags.missing.replace(waiting.into_iter().collect());
    }
}

/// Le nom d'un état dans un message d'erreur.
fn label(bag: &str) -> &str {
    if bag == GLOBAL { "GlobalState" } else { bag }
}

#[cfg(test)]
mod tests {
    use super::{full_key, split};

    #[test]
    fn a_key_comes_back_with_its_bag() {
        assert_eq!(split(&full_key("player:3", "job")), ("player:3", Some("job")));
        assert_eq!(split(&full_key("global", "weather")), ("global", Some("weather")));
        assert_eq!(split("\u{2}player:3"), ("player:3", None));
        assert!(full_key("player:3", "a") < full_key("player:30", "a"), "les clés d'un joueur se suivent");
        assert!(!full_key("player:30", "a").starts_with(&full_key("player:3", "")));
    }
}
