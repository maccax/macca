//! Ce que la console web montre, gardé par le surveillant : il survit à un arrêt du serveur et à un plantage. Chaque page ouverte suit les nouvelles à son rythme ; une page trop lente, ou qui revient, reçoit tout
//! d'un coup plutôt qu'une file sans fin.

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// Les lignes de la console, les gestes, les secondes de mesures qu'une page neuve reçoit.
pub const LINES: usize = 2_000;
const DEEDS: usize = 200;
const NUMBERS: usize = 300;
/// Les nouvelles gardées pour les pages en retard.
const NEWS: usize = 512;
/// La courbe des joueurs : un point toutes les dix minutes, un jour, et la veille.
pub const DAY_STEP: Duration = Duration::from_secs(600);
const DAY: usize = 144;
/// Au-delà sans signe de vie du fil des scripts, le serveur est bloqué. Il lui en faut plus pour démarrer : des centaines de ressources, une base lente.
const STUCK: Duration = Duration::from_secs(60);
const BOOT: Duration = Duration::from_secs(300);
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
        json!({ "name": h("name"), "version": h("version"), "slots": h("slots"), "port": h("port"), "shut": h("shut"), "asked": self.asked, "commands": self.hello.get("commands").cloned().unwrap_or(json!([])), "state": self.state.name(), "since": self.since })
    }

    fn day(&self) -> Value {
        let all: Vec<_> = self.day.iter().copied().collect();
        let (before, today) = all.split_at(all.len().saturating_sub(DAY));
        json!({ "today": today, "before": before })
    }

    fn all(&self) -> Arc<str> {
        json!({ "all": {
            "status": self.status(), "numbers": self.numbers, "day": self.day(), "resources": self.resources, "measuring": self.measuring, "whys": self.whys, "lines": self.lines, "deeds": self.deeds.iter().rev().collect::<Vec<_>>(),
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
    pub fn new(name: &str, version: &str, deeds: Vec<Value>, day: Vec<Option<u64>>) -> Room {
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

    pub fn ends(&self) {
        self.lock().voice += 1;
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
        let figures = message.get("numbers").or(message.get("resources")).is_some();
        if inner.voice != voice || figures && !matches!(inner.state, State::Running | State::Stuck) {
            return;
        }
        if let Some(hello) = message.get("hello") {
            inner.hello = hello.clone();
            let status = inner.status();
            self.say(inner, json!({ "status": status }));
        } else if let Some(alive) = message.get("alive") {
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
            push(&mut inner.lines, line.clone(), LINES);
            said.push(line);
        }
        self.say(inner, json!({ "lines": said }));
    }

    /// Un geste, déjà écrit au journal.
    pub fn deed(&self, deed: Value) {
        let mut inner = self.lock();
        push(&mut inner.deeds, deed.clone(), DEEDS);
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

    /// Toutes les secondes. Rend vrai quand le serveur vient de se bloquer : muet depuis trop longtemps.
    pub fn listen_for_life(&self) -> bool {
        let mut inner = self.lock();
        if !inner.measuring.is_null() && !inner.measures() {
            inner.measuring = Value::Null;
            inner.tell(json!({ "measuring": null }));
            self.changed.notify_all();
        }
        let most = match inner.state {
            State::Running => STUCK,
            State::Starting => BOOT,
            _ => return false,
        };
        let stuck = inner.alive.elapsed() > most;
        if stuck {
            self.turn(inner, State::Stuck);
        }
        stuck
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
        Arc::new(Room::new("Sunset City", "0.6.5", Vec::new(), vec![Some(12), None, Some(30)]))
    }
    fn say(room: &Room, level: &'static str, from: &str, text: &str) {
        room.lines(vec![Line { at: 0, level, from: from.into(), text: text.into() }]);
    }
    fn read(news: &[Arc<str>]) -> Vec<Value> {
        news.iter().map(|n| serde_json::from_str(n).unwrap()).collect()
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
            room.listen_for_life()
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
