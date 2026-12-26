//! Ce que la console web montre, gardé par le surveillant : il survit à un arrêt du serveur et à un plantage. Chaque page ouverte suit les nouvelles à son rythme ; une page trop lente, ou qui revient, reçoit tout
//! d'un coup plutôt qu'une file sans fin.

use std::collections::{BTreeMap, HashSet, VecDeque};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::book::{Entry, Known};

/// Les lignes de la console, les gestes, les secondes de mesures qu'une page neuve reçoit.
pub const LINES: usize = 2_000;
/// Parmi elles, les erreurs qui restent quand les lignes ordinaires ont défilé : l'accueil les compte sur un jour, la console doit encore les montrer.
const ERRORS: usize = 200;
const NUMBERS: usize = 300;
/// Les nouvelles gardées pour les pages en retard.
const NEWS: usize = 512;
/// La courbe des joueurs : un point toutes les dix minutes, un jour, et la veille.
pub const DAY_STEP: Duration = Duration::from_secs(600);
const DAY: usize = 144;
/// Au-delà sans signe de vie du fil des scripts, le serveur est bloqué. Il lui en faut plus pour démarrer : des centaines de ressources, une base lente.
const STUCK: Duration = Duration::from_secs(60);
const BOOT: Duration = Duration::from_secs(300);
/// Un joueur joue d'un signe de vie du serveur au suivant, une seconde plus tard ; un trou plus long ne compte que pour cela : il était figé, ou la machine dormait.
const PLAYING: Duration = Duration::from_secs(5);
/// Une mesure qui n'a rien rendu, ce temps après sa fin, ne rendra rien.
const LATE_MS: u64 = 5_000;
/// Windows attend l'accord d'ouvrir le port.
const WAITING: &str = "waiting";
/// Les derniers résultats de mesure, qu'une page rouverte retrouve.
const WHYS: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Starting,
    Running,
    Stopping,
    Stopped,
    Stuck,
}

impl State {
    fn name(self) -> &'static str {
        match self {
            State::Starting => "starting",
            State::Running => "running",
            State::Stopping => "stopping",
            State::Stopped => "stopped",
            State::Stuck => "stuck",
        }
    }
}

/// Une ligne de la console, telle que la page la montre.
#[derive(Debug, PartialEq, Eq)]
pub struct Line {
    pub at: u64,
    /// `info`, `alert`, `error`, ou `typed` : tapée dans une page.
    pub level: &'static str,
    /// La ressource, ou rien pour le serveur.
    pub from: String,
    pub text: String,
}

/// Un joueur qui est là.
struct Online {
    name: String,
    /// `macca:…` ; sans lui, il n'a pas d'histoire.
    who: Option<String>,
    since: u64,
    /// Son temps de jeu pas encore écrit au carnet, et jusqu'où il est compté : une durée, jamais une différence d'heures, qu'on peut changer sous nos pieds.
    playing: Duration,
    mark: Instant,
    /// Ce que le carnet savait de lui avant cette visite : la première, et tout son temps de jeu.
    known: Option<(u64, u64)>,
    trip: Option<u64>,
}

impl Online {
    fn shown(&self, id: u32) -> Value {
        let mut all = json!({ "id": id, "name": self.name, "since": self.since });
        if let Some(who) = &self.who {
            all["who"] = who.as_str().into();
        }
        if let Some((first, played)) = self.known {
            (all["first"], all["played"]) = (first.into(), played.into());
        }
        if let Some(trip) = self.trip {
            all["trip"] = trip.into();
        }
        all
    }

    /// Le serveur vient de donner un signe : ce joueur jouait jusqu'ici.
    fn played(&mut self) {
        let now = Instant::now();
        self.playing += now.duration_since(self.mark).min(PLAYING);
        self.mark = now;
    }

    /// Ce qu'il a joué depuis la dernière fois, pour le carnet.
    fn stayed(&mut self, at: u64) -> Option<Entry> {
        let time = std::mem::take(&mut self.playing).as_millis() as u64;
        self.who.clone().filter(|_| time > 0).map(|who| Entry::Played { who, at, time })
    }
}

struct Inner {
    state: State,
    since: u64,
    alive: Instant,
    /// Où en est l'ouverture du port des joueurs : rien de demandé, [`WAITING`], ou pourquoi il est resté fermé.
    asked: &'static str,
    /// Le numéro du serveur qui a la parole : ce qu'un autre a laissé dans son tube ne dit plus rien de vrai.
    voice: u64,
    /// Ce que le serveur dit de lui : son nom, sa version, ses places, ses commandes. Gardé après son arrêt.
    hello: Value,
    players: Value,
    online: BTreeMap<u32, Online>,
    /// Les redémarrages prévus (`schedule.rs`), tels que la page les montre.
    schedule: Value,
    /// Ce que ce surveillant sait faire en plus : une page plus ancienne ne montre pas le reste, une plus récente sait ce qui manque.
    can: Vec<&'static str>,
    numbers: VecDeque<Value>,
    resources: Value,
    measuring: Value,
    whys: VecDeque<Value>,
    lines: VecDeque<Value>,
    line_id: u64,
    deeds: VecDeque<Value>,
    day: VecDeque<Option<u64>>,
    news: VecDeque<Arc<str>>,
    /// Le rang de la première nouvelle gardée.
    first: u64,
    watchers: usize,
}

pub struct Room {
    inner: Mutex<Inner>,
    changed: Condvar,
}

/// Une ressource qui ne tourne pas : `stopped`, ou `failed` si son manifeste ne se lit pas.
pub fn idle(name: &str, state: &str) -> Value {
    json!({ "name": name, "state": state, "mean": 0, "longest": 0, "memory": 0, "sent": 0, "errors": 0 })
}

/// Un nombre de millisecondes depuis 1970, l'heure des pages.
pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

fn push<T>(queue: &mut VecDeque<T>, value: T, most: usize) {
    if queue.len() >= most {
        queue.pop_front();
    }
    queue.push_back(value);
}

impl Inner {
    /// Le port des joueurs, si le pare-feu leur en ferme quelque chose et que Windows n'attend pas déjà l'accord de l'ouvrir.
    fn shut_port(&self) -> Option<u16> {
        self.hello.get("shut").and_then(Value::as_array).filter(|all| !all.is_empty() && self.asked != WAITING)?;
        self.hello.get("port")?.as_u64()?.try_into().ok()
    }

    fn status(&self) -> Value {
        let h = |key: &str| self.hello.get(key).cloned().unwrap_or(Value::Null);
        json!({ "name": h("name"), "version": h("version"), "slots": h("slots"), "port": h("port"), "shut": h("shut"), "mark": h("mark"), "newer": h("newer"), "newer_mark": h("newer_mark"), "asked": self.asked, "commands": self.hello.get("commands").cloned().unwrap_or(json!([])), "can": self.can, "state": self.state.name(), "since": self.since })
    }

    fn online(&self) -> Vec<Value> {
        self.online.iter().map(|(id, p)| p.shown(*id)).collect()
    }


    fn day(&self) -> Value {
        let all: Vec<_> = self.day.iter().copied().collect();
        let (before, today) = all.split_at(all.len().saturating_sub(DAY));
        json!({ "today": today, "before": before })
    }

    fn all(&self) -> Arc<str> {
        json!({ "all": {
            "status": self.status(), "numbers": self.numbers, "day": self.day(), "resources": self.resources, "measuring": self.measuring, "whys": self.whys, "lines": self.lines, "deeds": self.deeds.iter().rev().collect::<Vec<_>>(), "online": self.online(), "schedule": self.schedule,
        } })
        .to_string()
        .into()
    }

    fn measures(&self) -> bool {
        self.measuring.get("until").and_then(Value::as_u64).is_some_and(|until| until + LATE_MS > now())
    }

    fn tell(&mut self, news: Value) {
        if self.watchers == 0 {
            // Personne ne regarde : la prochaine page recevra tout.
            self.first += self.news.len() as u64 + 1;
            self.news.clear();
            return;
        }
        if self.news.len() >= NEWS {
            self.news.pop_front();
            self.first += 1;
        }
        self.news.push_back(news.to_string().into());
    }
}

impl Room {
    pub fn new(name: &str, version: &str, deeds: Vec<Value>, day: Vec<Option<u64>>, can: Vec<&'static str>) -> Room {
        let mut points = VecDeque::from(vec![None; 2 * DAY]);
        day.into_iter().for_each(|p| push(&mut points, p, 2 * DAY));
        let inner = Inner {
            state: State::Starting,
            since: now(),
            alive: Instant::now(),
            asked: "",
            voice: 0,
            hello: json!({ "name": name, "version": version }),
            players: json!({ "players": 0, "waiting": 0 }),
            online: BTreeMap::new(),
            schedule: json!({ "hours": [] }),
            can,
            numbers: VecDeque::new(),
            resources: json!([]),
            measuring: Value::Null,
            whys: VecDeque::new(),
            lines: VecDeque::new(),
            line_id: 0,
            deeds: deeds.into(),
            day: points,
            news: VecDeque::new(),
            first: 0,
            watchers: 0,
        };
        Room { inner: Mutex::new(inner), changed: Condvar::new() }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn say(&self, mut inner: MutexGuard<'_, Inner>, news: Value) {
        inner.tell(news);
        drop(inner);
        self.changed.notify_all();
    }

    pub fn state(&self) -> State {
        self.lock().state
    }

    /// Les commandes que le serveur connaît.
    pub fn commands(&self) -> Vec<String> {
        self.lock().hello.get("commands").and_then(Value::as_array).into_iter().flatten().filter_map(|c| c.as_str().map(str::to_owned)).collect()
    }

    /// Voir [`Inner::shut_port`].
    pub fn shut_port(&self) -> Option<u16> {
        self.lock().shut_port()
    }

    /// Le port à ouvrir : jusqu'à [`Room::port_answered`], Windows attend l'accord de l'administrateur.
    pub fn ask_port(&self) -> Option<u16> {
        let inner = self.lock();
        let port = inner.shut_port()?;
        self.port_turns(inner, WAITING);
        Some(port)
    }

    /// `refused` : pourquoi il est resté fermé, ou rien. Ouvert, la page le sait avant que le serveur le voie lui-même, s'il écoute encore là.
    pub fn port_answered(&self, port: u16, refused: &'static str) {
        let mut inner = self.lock();
        if refused.is_empty() && inner.hello.get("port") == Some(&port.into()) {
            inner.hello["shut"] = json!([]);
        }
        self.port_turns(inner, refused);
    }

    fn port_turns(&self, mut inner: MutexGuard<'_, Inner>, asked: &'static str) {
        inner.asked = asked;
        let status = inner.status();
        self.say(inner, json!({ "status": status }));
    }

    /// Un serveur part : lui seul a la parole, sous ce numéro, jusqu'à [`Room::ends`].
    pub fn starts(&self) -> u64 {
        let mut inner = self.lock();
        inner.voice += 1;
        (inner.since, inner.alive) = (now(), Instant::now());
        let (voice, status) = (inner.voice, inner.status());
        self.say(inner, json!({ "status": status }));
        voice
    }

    /// Il n'est plus là, et ses joueurs non plus : ce qu'ils ont joué, pour le carnet.
    pub fn ends(&self) -> Vec<Entry> {
        let mut inner = self.lock();
        inner.voice += 1;
        let at = now();
        let stayed = std::mem::take(&mut inner.online).into_values().filter_map(|mut p| p.stayed(at)).collect();
        self.say(inner, json!({ "online": [] }));
        stayed
    }

    /// Ce que ses joueurs ont joué depuis la dernière fois : écrit de temps en temps, une panne de courant n'en perd que dix minutes.
    pub fn stayed(&self) -> Vec<Entry> {
        let mut inner = self.lock();
        let at = now();
        inner.online.values_mut().filter_map(|p| p.stayed(at)).collect()
    }

    /// Ce qui est arrivé aux joueurs du serveur `voice` : les pages le voient, le carnet l'écrira.
    pub fn happened(&self, voice: u64, message: &Value) -> Vec<Entry> {
        let mut inner = self.lock();
        if inner.voice != voice {
            return Vec::new();
        }
        let (mut entries, mut came, mut went, mut decided) = (Vec::new(), BTreeMap::new(), Vec::new(), Vec::new());
        for one in message.get("happened").and_then(Value::as_array).into_iter().flatten() {
            let word = |key: &str| one.get(key).and_then(Value::as_str).map(str::to_owned);
            let number = |key: &str| one.get(key).and_then(Value::as_u64);
            let id = |key: &str| number(key).and_then(|n| u32::try_from(n).ok());
            let at = number("at").unwrap_or_else(now);
            if let Some(id) = id("joined") {
                let p = Online { name: word("name").unwrap_or_default(), who: word("who"), since: at, playing: Duration::ZERO, mark: Instant::now(), known: None, trip: None };
                entries.extend(p.who.clone().map(|who| Entry::Joined { who, name: p.name.clone(), at }));
                came.insert(id, p.shown(id));
                inner.online.insert(id, p);
            } else if let Some(id) = id("left") {
                entries.extend(inner.online.remove(&id).and_then(|mut p| {
                    p.played();
                    p.stayed(at)
                }));
                // Arrivé et reparti entre deux nouvelles : la page ne l'a pas vu.
                if came.remove(&id).is_none() {
                    went.push(id);
                }
            } else if let Some((what, who)) = word("decided").zip(word("who")) {
                let mut said = one.clone();
                if let Some(said) = said.as_object_mut() {
                    said.remove("decided");
                    said.insert("what".into(), what.as_str().into());
                }
                decided.push(said);
                entries.push(Entry::Decided { who, at, what, by: word("by").unwrap_or_default(), reason: word("reason").unwrap_or_default(), until: number("until") });
            }
        }
        // Il en a perdu : ceux qui ne sont plus là s'en vont quand même.
        if let Some(here) = message.get("here").and_then(Value::as_array) {
            let here: HashSet<u64> = here.iter().filter_map(Value::as_u64).collect();
            let gone: Vec<u32> = inner.online.keys().copied().filter(|id| !here.contains(&u64::from(*id))).collect();
            entries.extend(gone.iter().filter_map(|id| inner.online.remove(id)).filter_map(|mut p| p.stayed(now())));
            went.extend(gone);
        }
        self.say(inner, json!({ "came": came.into_values().collect::<Vec<_>>(), "went": went, "decided": decided }));
        entries
    }

    /// Ce que le carnet savait de ceux qui viennent d'arriver : de cette visite-là, pas de celle qui l'a précédée d'une seconde.
    pub fn known(&self, all: &[Known]) {
        let mut inner = self.lock();
        let mut came = Vec::new();
        for k in all {
            for (id, p) in inner.online.iter_mut().filter(|(_, p)| p.known.is_none() && p.since == k.last && p.who.as_ref() == Some(&k.who)) {
                p.known = Some((k.first, k.played));
                came.push(p.shown(*id));
            }
        }
        if !came.is_empty() {
            self.say(inner, json!({ "came": came }));
        }
    }

    /// Les identifiants de ceux qui sont là.
    pub fn here(&self) -> HashSet<String> {
        self.lock().online.values().filter_map(|p| p.who.clone()).collect()
    }

    pub fn become_state(&self, state: State) {
        self.turn(self.lock(), state);
    }

    /// Sous le verrou de ce qui l'a décidé : un arrêt demandé entre les deux ne s'efface pas.
    fn turn(&self, mut inner: MutexGuard<'_, Inner>, state: State) {
        if inner.state == state {
            return;
        }
        // Bloqué depuis son dernier signe de vie, pas depuis qu'on s'en est aperçu.
        let silence = if state == State::Stuck { inner.alive.elapsed() } else { Duration::ZERO };
        (inner.state, inner.since, inner.alive) = (state, now() - silence.as_millis() as u64, Instant::now());
        if state != State::Running && state != State::Stuck {
            inner.numbers.clear();
            inner.measuring = Value::Null;
            inner.players = json!({ "players": 0, "waiting": 0 });
            for r in inner.resources.as_array_mut().into_iter().flatten().filter(|r| r["state"] == "started") {
                *r = idle(r["name"].as_str().unwrap_or_default(), "stopped");
            }
        }
        let news = json!({ "status": inner.status(), "resources": inner.resources, "measuring": inner.measuring });
        self.say(inner, news);
    }

    /// Un message du serveur `voice`. Un message inconnu s'ignore : une version peut en dire plus que l'autre.
    pub fn hear(&self, voice: u64, message: &Value) {
        let mut inner = self.lock();
        // Pendant qu'il s'arrête, ses chiffres ne montrent plus rien d'utile.
        let figures = message.get("numbers").or(message.get("resources")).or(message.get("trips")).is_some();
        if inner.voice != voice || figures && !matches!(inner.state, State::Running | State::Stuck) {
            return;
        }
        if let Some(hello) = message.get("hello") {
            inner.hello = hello.clone();
            let status = inner.status();
            self.say(inner, json!({ "status": status }));
        } else if let Some(alive) = message.get("alive") {
            inner.online.values_mut().for_each(Online::played);
            inner.alive = Instant::now();
            inner.players = alive.clone();
            if matches!(inner.state, State::Starting | State::Stuck) {
                self.turn(inner, State::Running);
            }
        } else if let Some(Value::Object(numbers)) = message.get("numbers") {
            let mut n = numbers.clone();
            n.insert("at".into(), now().into());
            n.insert("max".into(), inner.hello.get("slots").cloned().unwrap_or(json!(0)));
            for key in ["players", "waiting"] {
                n.insert(key.into(), inner.players.get(key).cloned().unwrap_or(json!(0)));
            }
            push(&mut inner.numbers, Value::Object(n.clone()), NUMBERS);
            self.say(inner, json!({ "numbers": n }));
        } else if let Some(trips) = message.get("trips") {
            for (id, trip) in trips.as_array().into_iter().flatten().filter_map(|t| Some((t.get(0)?.as_u64()?, t.get(1)?.as_u64()?))) {
                if let Some(p) = u32::try_from(id).ok().and_then(|id| inner.online.get_mut(&id)) {
                    p.trip = Some(trip);
                }
            }
            self.say(inner, json!({ "trips": trips }));
        } else if let Some(resources) = message.get("resources") {
            inner.resources = resources.clone();
            self.say(inner, json!({ "resources": resources }));
        } else if let Some(why) = message.get("why") {
            inner.measuring = Value::Null;
            let mut why = why.clone();
            why["at"] = now().into();
            inner.whys.retain(|w| w["resource"] != why["resource"]);
            push(&mut inner.whys, why.clone(), WHYS);
            self.say(inner, json!({ "why": why }));
        }
    }

    pub fn lines(&self, lines: Vec<Line>) {
        if lines.is_empty() {
            return;
        }
        let mut inner = self.lock();
        let mut said = Vec::with_capacity(lines.len());
        for l in lines {
            inner.line_id += 1;
            let line = json!({ "id": inner.line_id, "at": l.at, "level": l.level, "from": l.from, "text": l.text });
            if inner.lines.len() >= LINES {
                let ordinary = inner.lines.iter().take(ERRORS + 1).position(|l| l["level"] != "error");
                inner.lines.remove(ordinary.unwrap_or(0));
            }
            inner.lines.push_back(line.clone());
            said.push(line);
        }
        self.say(inner, json!({ "lines": said }));
    }

    #[cfg(test)]
    pub fn deeds(&self) -> Vec<Value> {
        self.lock().deeds.iter().cloned().collect()
    }

    /// Un geste, déjà écrit au journal.
    pub fn deed(&self, deed: Value) {
        let mut inner = self.lock();
        super::deeds::keep(&mut inner.deeds, deed.clone());
        self.say(inner, json!({ "deeds": [deed] }));
    }

    /// Plus personne ne regarde, le serveur ne compte plus : la page suivante attend ses chiffres au lieu de lire de vieux.
    pub fn forget_numbers(&self) {
        self.lock().numbers.clear();
    }

    pub fn measures(&self) -> bool {
        self.lock().measures()
    }

    /// Une mesure commence ; faux s'il y en a déjà une.
    pub fn measure(&self, resource: &str, seconds: u64) -> bool {
        let mut inner = self.lock();
        let busy = inner.measures();
        if !busy {
            inner.measuring = json!({ "resource": resource, "until": now() + seconds * 1_000 });
            let measuring = inner.measuring.clone();
            self.say(inner, json!({ "measuring": measuring }));
        }
        !busy
    }

    pub fn schedule(&self, schedule: Value) {
        let mut inner = self.lock();
        inner.schedule = schedule.clone();
        self.say(inner, json!({ "schedule": schedule }));
    }

    pub fn players(&self) -> u64 {
        self.lock().players.get("players").and_then(Value::as_u64).unwrap_or(0)
    }

    /// La machine a dormi : le serveur aussi, il n'est pas bloqué pour autant.
    pub fn slept(&self) {
        let mut inner = self.lock();
        if inner.state != State::Stuck {
            inner.alive = Instant::now();
        }
    }

    /// Toutes les secondes. Quand le serveur vient de se bloquer, muet depuis trop longtemps, rend ce qu'il faisait avant : il démarrait, ou il tournait.
    pub fn listen_for_life(&self) -> Option<State> {
        let mut inner = self.lock();
        if !inner.measuring.is_null() && !inner.measures() {
            inner.measuring = Value::Null;
            inner.tell(json!({ "measuring": null }));
            self.changed.notify_all();
        }
        let most = match inner.state {
            State::Running => STUCK,
            State::Starting => BOOT,
            _ => return None,
        };
        let was = inner.state;
        (inner.alive.elapsed() > most).then(|| {
            self.turn(inner, State::Stuck);
            was
        })
    }

    /// Un point de la courbe des joueurs ; rien quand le serveur ne tourne pas, ou ne répond plus. Rend toute la courbe, à garder sur le disque.
    pub fn point(&self) -> Vec<Option<u64>> {
        let mut inner = self.lock();
        let players = (inner.state == State::Running).then(|| inner.players.get("players").and_then(Value::as_u64)).flatten();
        push(&mut inner.day, players, 2 * DAY);
        let (day, all) = (inner.day(), inner.day.iter().copied().collect());
        self.say(inner, json!({ "day": day }));
        all
    }

    /// Une page de plus regarde. Elle part de rien : `next` lui donne tout.
    pub fn watch(self: &Arc<Self>) -> Watcher {
        self.lock().watchers += 1;
        Watcher { room: self.clone(), next: None }
    }

    pub fn watched(&self) -> bool {
        self.lock().watchers > 0
    }
}

pub struct Watcher {
    room: Arc<Room>,
    next: Option<u64>,
}

impl Watcher {
    /// Ce qui est arrivé depuis la dernière fois, en attendant au plus `patience` ; vide s'il ne s'est rien passé.
    pub fn news(&mut self, patience: Duration) -> Vec<Arc<str>> {
        let mut inner = self.room.lock();
        let Some(next) = self.next.filter(|n| *n >= inner.first) else {
            self.next = Some(inner.first + inner.news.len() as u64);
            return vec![inner.all()];
        };
        if next == inner.first + inner.news.len() as u64 {
            inner = self.room.changed.wait_timeout(inner, patience).unwrap_or_else(|e| e.into_inner()).0;
            if next < inner.first {
                drop(inner);
                return self.news(patience);
            }
        }
        self.next = Some(inner.first + inner.news.len() as u64);
        inner.news.iter().skip((next - inner.first) as usize).cloned().collect()
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        self.room.lock().watchers -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT_ONCE: Duration = Duration::ZERO;

    fn room() -> Arc<Room> {
        Arc::new(Room::new("Sunset City", "0.6.5", Vec::new(), vec![Some(12), None, Some(30)], vec!["online"]))
    }
    fn say(room: &Room, level: &'static str, from: &str, text: &str) {
        room.lines(vec![Line { at: 0, level, from: from.into(), text: text.into() }]);
    }
    fn read(news: &[Arc<str>]) -> Vec<Value> {
        news.iter().map(|n| serde_json::from_str(n).unwrap()).collect()
    }

    /// Une erreur du matin se retrouve le soir ; deux cents au plus, pour que la suite se lise encore.
    #[test]
    fn errors_outlive_ordinary_lines() {
        let room = room();
        (0..ERRORS + 50).for_each(|n| say(&room, "error", "garage", &format!("erreur {n}")));
        (0..LINES + 500).for_each(|n| say(&room, "info", "garage", &format!("ligne {n}")));
        let all = room.watch().news(AT_ONCE);
        let lines = read(&all)[0]["all"]["lines"].as_array().unwrap().clone();
        let errors: Vec<&str> = lines.iter().filter(|l| l["level"] == "error").filter_map(|l| l["text"].as_str()).collect();
        assert_eq!((lines.len(), errors.len(), errors[0], lines[LINES - 1]["text"].as_str()), (LINES, ERRORS, "erreur 50", Some(format!("ligne {}", LINES + 499).as_str())));
    }

    #[test]
    fn a_page_gets_everything_then_what_changes() {
        let room = room();
        room.hear(0, &json!({ "hello": { "name": "Sunset City", "version": "0.6.5", "slots": 200, "commands": ["kick"] } }));
        room.hear(0, &json!({ "alive": { "players": 143, "waiting": 4 } }));
        say(&room, "error", "garage", "<b>");
        let mut page = room.watch();
        let first = read(&page.news(AT_ONCE));
        let all = &first[0]["all"];
        assert_eq!((all["status"]["state"].as_str(), all["status"]["commands"][0].as_str(), all["lines"][0]["text"].as_str()), (Some("running"), Some("kick"), Some("<b>")));
        assert_eq!(all["day"]["today"].as_array().unwrap().len(), DAY);
        assert_eq!(all["day"]["today"][DAY - 1], json!(30));
        assert!(page.news(AT_ONCE).is_empty(), "rien de neuf");
        room.hear(0, &json!({ "numbers": { "busy": 0.4 } }));
        room.hear(0, &json!({ "tomorrow": 1 }));
        let news = read(&page.news(AT_ONCE));
        assert_eq!(news.len(), 1);
        assert_eq!((news[0]["numbers"]["players"].as_u64(), news[0]["numbers"]["max"].as_u64(), news[0]["numbers"]["busy"].as_f64()), (Some(143), Some(200), Some(0.4)));
    }

    #[test]
    fn a_page_too_late_starts_again_and_nothing_piles_up_for_nobody() {
        let room = room();
        (0..NEWS + 10).for_each(|_| say(&room, "info", "", "seul"));
        assert!(room.lock().news.is_empty());
        let mut page = room.watch();
        page.news(AT_ONCE);
        (0..NEWS + 10).for_each(|_| say(&room, "info", "", "vite"));
        assert_eq!(room.lock().news.len(), NEWS);
        let news = read(&page.news(AT_ONCE));
        assert!(news.len() == 1 && news[0]["all"]["lines"].as_array().unwrap().len() == 2 * NEWS + 20, "tout, plutôt qu'un trou");
        drop(page);
        assert!(!room.watched());
    }

    /// Le dernier signe compté remonte à tant de secondes.
    fn ago(room: &Room, seconds: u64) {
        room.lock().online.values_mut().for_each(|p| p.mark = Instant::now().checked_sub(Duration::from_secs(seconds)).unwrap());
    }
    fn time(all: &[Entry]) -> u64 {
        all.iter().map(|e| if let Entry::Played { time, .. } = e { *time } else { 0 }).sum()
    }

    #[test]
    fn those_who_are_here_are_shown_and_their_time_goes_to_the_book() {
        let room = room();
        let voice = room.starts();
        room.hear(voice, &json!({ "alive": { "players": 0, "waiting": 0 } }));
        let mut page = room.watch();
        assert_eq!(read(&page.news(AT_ONCE))[0]["all"]["online"], json!([]));
        let t = now() - 60_000;
        let joined = |id: u32, name: &str, who: &str, at: u64| json!({ "at": at, "joined": id, "name": name, "who": who });
        let entries = room.happened(voice, &json!({ "happened": [joined(1, "Karim", "macca:aa", t), { "at": t, "joined": 2, "name": "Sans identité" }, joined(3, "Vite reparti", "macca:cc", t), { "at": t + 500, "left": 3 }] }));
        let arrival = |who: &str, name: &str| Entry::Joined { who: who.into(), name: name.into(), at: t };
        assert_eq!(entries, [arrival("macca:aa", "Karim"), arrival("macca:cc", "Vite reparti"), ], "sans identité, pas d'histoire ; reparti aussitôt, pas de temps joué");
        let (karim, other) = (json!({ "id": 1, "name": "Karim", "who": "macca:aa", "since": t }), json!({ "id": 2, "name": "Sans identité", "since": t }));
        assert_eq!(read(&page.news(AT_ONCE)), [json!({ "came": [karim, other], "went": [], "decided": [] })]);
        // Le carnet répond, puis les allers-retours : une page neuve a tout.
        room.known(&[Known { who: "macca:aa".into(), name: "Karim".into(), first: t - 5, last: t, played: 7_000 }, Known { who: "macca:parti".into(), name: String::new(), first: 0, last: 0, played: 0 }]);
        room.hear(voice, &json!({ "trips": [[1, 45], [9, 3], ["x"]] }));
        assert_eq!(read(&room.watch().news(AT_ONCE))[0]["all"]["online"], json!([{ "id": 1, "name": "Karim", "who": "macca:aa", "since": t, "first": t - 5, "played": 7_000, "trip": 45 }, other]));
        assert_eq!(room.here(), HashSet::from(["macca:aa".to_owned()]));
        // Trois secondes depuis le signe d'avant, quelle que soit l'heure de la machine.
        ago(&room, 3);
        room.hear(voice, &json!({ "alive": { "players": 2, "waiting": 0 } }));
        assert!((3_000..5_001).contains(&time(&room.stayed())) && room.stayed().is_empty(), "rien ne s'écrit deux fois");
        let kick = json!({ "at": t + 1, "decided": "kicked", "who": "macca:aa", "name": "Karim", "by": "Zoé", "reason": "micro" });
        page.news(AT_ONCE);
        assert_eq!(room.happened(voice, &json!({ "happened": [{ "at": t + 1, "left": 1 }, kick] })), [Entry::Decided { who: "macca:aa".into(), at: t + 1, what: "kicked".into(), by: "Zoé".into(), reason: "micro".into(), until: None }]);
        let told = json!({ "at": t + 1, "what": "kicked", "who": "macca:aa", "name": "Karim", "by": "Zoé", "reason": "micro" });
        assert_eq!(read(&page.news(AT_ONCE)), [json!({ "came": [], "went": [1], "decided": [told] })]);
        assert!(room.happened(voice + 1, &json!({ "happened": [joined(8, "D'un autre", "macca:dd", t)] })).is_empty());
    }

    #[test]
    fn nobody_plays_on_a_frozen_server_nor_on_a_stopped_one() {
        let room = room();
        let voice = room.starts();
        let alive = json!({ "alive": { "players": 1, "waiting": 0 } });
        room.hear(voice, &alive);
        let t = now();
        room.happened(voice, &json!({ "happened": [{ "at": t, "joined": 1, "name": "Karim", "who": "macca:aa" }] }));
        room.stayed();
        // Dix minutes sans un signe : figé, puis il revient.
        room.lock().alive = Instant::now().checked_sub(10 * STUCK).unwrap();
        assert_eq!(room.listen_for_life(), Some(State::Running));
        ago(&room, 600);
        assert!(room.stayed().is_empty(), "sans signe, rien ne se compte");
        room.hear(voice, &alive);
        assert_eq!((time(&room.stayed()), room.state()), (5_000, State::Running), "les dix minutes figées ne comptent pas");
        // Figé quarante-cinq secondes, personne ne le dit bloqué ; ce n'est pas du jeu non plus.
        ago(&room, 45);
        room.hear(voice, &alive);
        assert_eq!(time(&room.stayed()), 5_000);
        // La machine dort huit heures : au réveil, ni bloqué, ni huit heures de jeu.
        room.lock().alive = Instant::now().checked_sub(5 * STUCK).unwrap();
        room.slept();
        assert!(room.listen_for_life().is_none());
        // Ce qu'il a perdu : le joueur 1 n'est plus dans la liste de ceux qui sont là.
        room.happened(voice, &json!({ "happened": [{ "at": t, "joined": 2, "name": "Lina", "who": "macca:bb" }], "lost": 3, "here": [2] }));
        assert_eq!(room.here(), HashSet::from(["macca:bb".to_owned()]));
        assert!(room.ends().len() <= 1 && room.here().is_empty(), "arrêté, plus personne");
        assert_eq!(read(&room.watch().news(AT_ONCE))[0]["all"]["online"], json!([]));
    }

    #[test]
    fn only_the_server_in_place_is_heard() {
        let room = room();
        let alive = json!({ "alive": { "players": 5, "waiting": 0 } });
        let first = room.starts();
        room.hear(first, &alive);
        assert_eq!(room.state(), State::Running);
        room.ends();
        room.become_state(State::Starting);
        room.hear(first, &alive);
        assert_eq!(room.state(), State::Starting, "les derniers mots d'un serveur tombé ne réveillent pas le suivant");
        let second = room.starts();
        room.hear(second, &alive);
        assert_eq!(room.state(), State::Running);
    }

    #[test]
    fn a_silent_server_is_stuck_even_while_it_starts() {
        let room = room();
        let silent = |state, since: Duration| {
            room.become_state(state);
            room.lock().alive = Instant::now().checked_sub(since).unwrap();
            room.listen_for_life() == Some(state)
        };
        assert!(!silent(State::Starting, 2 * STUCK) && silent(State::Starting, BOOT + STUCK) && silent(State::Running, 2 * STUCK));
        assert!(now() - room.lock().since >= 2 * STUCK.as_millis() as u64, "la page dit depuis quand il se tait");
        assert_eq!((room.point().last(), silent(State::Stopping, BOOT + STUCK)), (Some(&None), false), "bloqué, on ne sait plus combien ils sont");
    }

    #[test]
    fn a_measure_is_found_again_or_gives_up() {
        let room = room();
        assert!(room.measure("garage", 10) && room.measures());
        room.hear(0, &json!({ "why": { "resource": "garage", "seconds": 10 } }));
        room.hear(0, &json!({ "why": { "resource": "garage", "seconds": 11 } }));
        let all = read(&room.watch().news(AT_ONCE));
        assert_eq!((all[0]["all"]["whys"].as_array().unwrap().len(), &all[0]["all"]["whys"][0]["seconds"]), (1, &json!(11)), "une page rouverte retrouve le dernier");
        assert!(room.measure("banque", 10));
        room.listen_for_life();
        assert!(room.measures());
        room.lock().measuring["until"] = (now() - 2 * LATE_MS).into();
        room.listen_for_life();
        assert!(!room.measures() && room.lock().measuring.is_null(), "elle n'a rien rendu : le bouton se libère");
    }

    #[test]
    fn a_closed_port_is_shown_until_it_opens() {
        let room = room();
        room.hear(0, &json!({ "hello": { "name": "Sunset City", "port": 30121, "shut": [] } }));
        assert_eq!(room.shut_port(), None);
        room.hear(0, &json!({ "hello": { "name": "Sunset City", "port": 30121, "shut": ["UDP", "TCP"] } }));
        assert_eq!(room.shut_port(), Some(30121));
        assert_eq!((room.ask_port(), room.ask_port(), room.shut_port()), (Some(30121), None, None), "une demande à la fois");
        room.port_answered(30122, "");
        assert_eq!(room.shut_port(), Some(30121), "le serveur a changé de port entre-temps");
        room.port_answered(30121, "consent");
        let status = |room: &Arc<Room>| read(&room.watch().news(AT_ONCE))[0]["all"]["status"].clone();
        assert_eq!((room.shut_port(), &status(&room)["asked"]), (Some(30121), &json!("consent")), "refusé, il se redemande");
        room.port_answered(30121, "");
        let status = status(&room);
        assert_eq!((room.shut_port(), &status["shut"], &status["port"], &status["asked"]), (None, &json!([]), &json!(30121), &json!("")));
    }

    #[test]
    fn a_stopped_server_keeps_no_number() {
        let room = room();
        room.hear(0, &json!({ "alive": { "players": 5, "waiting": 0 } }));
        room.hear(0, &json!({ "numbers": { "busy": 0.4 } }));
        room.hear(0, &json!({ "resources": [{ "name": "garage", "state": "started", "mean": 5120 }, idle("cassee", "failed")] }));
        assert_eq!(room.point().last(), Some(&Some(5)));
        assert!(room.measure("garage", 10) && !room.measure("garage", 10), "une mesure à la fois");
        room.become_state(State::Stopping);
        room.hear(0, &json!({ "numbers": { "busy": 0.4 } }));
        room.hear(0, &json!({ "resources": [{ "name": "garage", "state": "started" }] }));
        room.become_state(State::Stopped);
        let all = read(&room.watch().news(AT_ONCE));
        assert!(all[0]["all"]["numbers"].as_array().unwrap().is_empty() && all[0]["all"]["measuring"].is_null());
        assert_eq!(all[0]["all"]["resources"], json!([idle("garage", "stopped"), idle("cassee", "failed")]), "plus rien ne tourne");
        assert_eq!(room.point().last(), Some(&None), "un trou dans la courbe");
        assert!(room.measure("garage", 10));
    }
}
