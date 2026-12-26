//! Les pages ouvertes sur cette machine : ce qu'elles voient, ce qu'elles demandent. Qui entre par le lien a les droits de la fenêtre du serveur.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::sync::mpsc::SyncSender;
use std::time::Duration;

use macca_console::{Far, News, Reply};
use macca_resources::bans::{self, Ban};
use macca_resources::visits::Decided;
use macca_resources::{Decision, Visitor};
use serde_json::{Value, json};

use super::book::{self, Book};
use super::deeds::Deeds;
use super::room::{Room, State, Watcher};
use super::schedule::Schedule;
use crate::console::{Action, understand};

/// Ce qu'une page demande au surveillant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    Command(String),
    Restart,
    Stop,
    Start,
    Why(String),
    /// Laisser entrer les joueurs par le pare-feu de Windows.
    OpenPort,
    /// Avertir, expulser, bannir, laisser revenir.
    Decide(Decision),
    /// Les heures des redémarrages prévus, et sauter le prochain.
    Hours(Value),
    /// Avec celui que montrait la page.
    Skip(Option<i64>),
    /// L'heure est venue ; jamais une page.
    Planned,
}

/// La commande que ce geste vaut, et le droit qu'il demande.
pub fn verb(what: Decided) -> &'static str {
    match what {
        Decided::Warned => "warn",
        Decided::Kicked => "kick",
        Decided::Banned => "ban",
        Decided::Unbanned => "unban",
    }
}

/// Un nom, une raison : une ligne, comme dans une commande.
fn short(words: &str, most: usize) -> String {
    words.trim().chars().filter(|c| !c.is_control()).take(most).collect()
}

/// Une décision, dans le journal des gestes : de qui, et pourquoi.
pub fn detail(d: &Decision) -> String {
    let who = if d.name.is_empty() { &d.who } else { &d.name };
    if d.reason.is_empty() { who.clone() } else { format!("{who}: {}", d.reason) }
}

/// Une décision, sur le tube : ce que [`Ask::read`] relit.
pub fn decision(d: &Decision) -> Value {
    json!({ "do": verb(d.what), "who": d.who, "name": d.name, "reason": d.reason, "hours": d.seconds.map(|s| s / 3_600) })
}

impl Ask {
    /// `None` : cela ne veut rien dire.
    pub fn read(what: &Value) -> Option<Ask> {
        let word = |key: &str| what.get(key).and_then(Value::as_str).unwrap_or_default().trim();
        // Une commande est une ligne : un retour à la ligne en ferait deux.
        let line = |key: &str| Some(word(key).to_owned()).filter(|l| !l.is_empty() && !l.chars().any(char::is_control));
        Some(match word("do") {
            "command" => {
                let line = line("line")?;
                // `quit` tapé dans la page : le serveur s'arrête, la page reste pour le démarrer.
                if understand(&line) == Action::Quit { Ask::Stop } else { Ask::Command(line) }
            }
            // Écrite dans une case de plusieurs lignes : elle n'en fait qu'une.
            "announce" => Ask::Command(format!("announce {}", Some(short(&word("text").replace('\n', " "), 200)).filter(|t| !t.is_empty())?)),
            "restart" => Ask::Restart,
            "stop" => Ask::Stop,
            "start" => Ask::Start,
            // Il ira entre guillemets dans une ligne de commande : il n'en sort pas.
            "why" => Ask::Why(line("resource").filter(|name| !name.contains(['"', '\\']))?),
            "open_port" => Ask::OpenPort,
            "schedule" => Ask::Hours(what.get("hours").filter(|h| Schedule::reads(h))?.clone()),
            "skip" => Ask::Skip(what.get("next").and_then(Value::as_i64)),
            "warn" | "kick" | "ban" | "unban" => {
                let who = line("who")?;
                let macca = who.strip_prefix("macca:").is_some_and(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric()));
                let here = macca || who.strip_prefix('#').is_some_and(|n| n.parse::<u32>().is_ok());
                let decided = match word("do") {
                    // Sans identifiant Macca, par son numéro.
                    "warn" if here => Decided::Warned,
                    "kick" if here => Decided::Kicked,
                    "ban" if macca => Decided::Banned,
                    // La liste des bannis montre aussi des adresses, posées dans la console.
                    "unban" if who.contains(':') => Decided::Unbanned,
                    _ => return None,
                };
                let seconds = what.get("hours").and_then(Value::as_u64).filter(|h| *h > 0).map(|h| h.saturating_mul(3_600));
                Ask::Decide(Decision { what: decided, who, name: short(word("name"), 64), reason: short(word("reason"), 200), seconds })
            }
            _ => return None,
        })
    }

    /// Dans l'état où est le serveur.
    fn makes_sense(&self, state: State) -> bool {
        match self {
            Ask::Start => state == State::Stopped,
            Ask::Restart | Ask::Planned => state != State::Stopping,
            Ask::Hours(_) | Ask::Skip(_) => true,
            Ask::Stop => matches!(state, State::Starting | State::Running | State::Stuck),
            Ask::Command(_) | Ask::Why(_) | Ask::OpenPort | Ask::Decide(_) => state == State::Running,
        }
    }
}

#[derive(Clone)]
pub struct Here {
    pub room: Arc<Room>,
    pub deeds: Arc<Deeds>,
    /// Le surveillant, qui fait ce qu'elles demandent ; sans personne : cette machine.
    pub asks: SyncSender<(Option<Visitor>, Ask)>,
    /// Le dossier des relevés de plantage.
    pub reports: PathBuf,
    /// La liste des bannis, telle que l'écrit le serveur : elle seule fait foi.
    pub bans: PathBuf,
    /// `None` : l'exploitant n'en veut pas.
    pub book: Option<Book>,
    pub schedule: Arc<Mutex<Schedule>>,
}

/// Ce qu'une page montre d'un bannissement. Les heures du fichier sont en secondes.
fn banned(b: &Ban) -> Value {
    let mut all = json!({ "at": b.created * 1_000, "by": b.author, "reason": b.reason });
    if b.expires > 0 {
        all["until"] = (b.expires * 1_000).into();
    }
    all
}

/// Le joueur que vise un bannissement, sinon son adresse.
fn target(b: &Ban) -> &str {
    b.identifiers.iter().find(|i| i.starts_with("macca:")).or(b.identifiers.first()).map_or("", String::as_str)
}

/// Jusqu'à quand il tient dehors ; sans fin, il l'emporte sur tous.
fn lasts(b: &Ban) -> u64 {
    if b.expires == 0 { u64::MAX } else { b.expires }
}

/// Banni deux fois, c'est le bannissement le plus long qui le tient dehors ; à égalité, le plus récent. `bans` : les plus récents d'abord.
pub fn holding<'a>(bans: &'a [Ban], who: &str) -> Option<&'a Ban> {
    bans.iter().rev().filter(|b| b.identifiers.iter().any(|i| i == who)).max_by_key(|b| lasts(b))
}

impl Here {
    pub fn act(&self, by: Option<Visitor>, ask: Ask) -> Reply {
        // Rien à faire au serveur : même arrêté, ses heures se règlent.
        if let Ask::Hours(_) | Ask::Skip(_) = ask {
            return self.plan(by.as_ref(), &ask);
        }
        // Une mesure à la fois : la seconde le sait, au lieu d'attendre un résultat qui ne viendra pas.
        let free = match ask {
            Ask::Why(_) => !self.room.measures(),
            // De loin, personne n'est devant l'écran où Windows demande son accord.
            Ask::OpenPort => by.is_none() && self.room.shut_port().is_some(),
            _ => true,
        };
        if free && ask.makes_sense(self.room.state()) && self.asks.try_send((by, ask)).is_ok() { Reply::Done } else { Reply::NotNow }
    }

    /// Les bannissements en cours, les plus récents d'abord ; `None` : la liste est là, et ne se lit pas.
    pub fn known_bans(&self) -> Option<Vec<Ban>> {
        let now = bans::now();
        let mut all = bans::on_disk(&self.bans).ok()?;
        all.retain(|b| b.active(now));
        all.reverse();
        Some(all)
    }

    fn bans(&self) -> Vec<Ban> {
        self.known_bans().unwrap_or_default()
    }

    /// Ceux qui sont déjà venus et ne sont plus là ; `words`, en minuscules : un nom, le début d'un identifiant.
    fn gone(&self, words: String) -> Option<Value> {
        let (count, list) = self.book.as_ref()?.gone(words, self.room.here())?;
        let bans = self.bans();
        let list: Vec<Value> = list
            .iter()
            .map(|k| {
                let mut one = k.shown();
                if let Some(b) = holding(&bans, &k.who) {
                    one["banned"] = banned(b);
                }
                one
            })
            .collect();
        Some(json!({ "count": count, "list": list }))
    }

    /// Ceux qui sont bannis, avec ce que le carnet sait d'eux.
    fn banned(&self, words: &str) -> Value {
        let mut all: Vec<Ban> = Vec::new();
        for ban in self.bans() {
            // Deux bannissements du même joueur font une ligne ([`holding`]).
            match all.iter_mut().find(|b| target(b) == target(&ban)) {
                Some(b) if lasts(&ban) > lasts(b) => *b = ban,
                Some(_) => {}
                None => all.push(ban),
            }
        }
        // Posé par son identifiant, un bannissement n'a pas de nom : le carnet le connaît peut-être.
        let nameless: Vec<String> = all.iter().filter(|b| b.name.is_empty()).map(|b| target(b).to_owned()).collect();
        if !nameless.is_empty() && let Some(known) = self.book.as_ref().and_then(|book| book.these(nameless)) {
            for (b, k) in all.iter_mut().filter(|b| b.name.is_empty()).zip(known) {
                b.name = k.map(|k| k.name).unwrap_or_default();
            }
        }
        all.retain(|b| book::matches(&b.name, target(b), words));
        let shown = &all[..all.len().min(book::SHOWN)];
        let known = self.book.as_ref().and_then(|book| book.these(shown.iter().map(|b| target(b).to_owned()).collect())).unwrap_or_default();
        let list: Vec<Value> = shown
            .iter()
            .enumerate()
            .map(|(i, b)| {
                let mut one = known.get(i).and_then(Option::as_ref).map_or_else(|| json!({ "who": target(b), "name": b.name }), |k| k.shown());
                one["banned"] = banned(b);
                one
            })
            .collect();
        json!({ "count": all.len(), "list": list })
    }

    /// Un seul joueur : ce que le carnet sait de lui, et ce qui lui est arrivé.
    fn one(&self, who: &str) -> Option<Value> {
        let book = self.book.as_ref()?;
        let known = book.these(vec![who.to_owned()])?.pop()?;
        let mut all = json!({ "past": book.past(who.to_owned())? });
        if let Some(k) = known {
            all["player"] = k.shown();
        }
        if let Some(b) = holding(&self.bans(), who) {
            all["banned"] = banned(b);
        }
        Some(all)
    }

    fn plan(&self, by: Option<&Visitor>, ask: &Ask) -> Reply {
        let mut schedule = self.schedule.lock().unwrap_or_else(|e| e.into_inner());
        let (what, done) = match ask {
            Ask::Hours(hours) => ("schedule", schedule.change(hours)),
            Ask::Skip(seen) => ("skip", schedule.skip(*seen)),
            _ => return Reply::Wrong,
        };
        let shown = schedule.shown();
        drop(schedule);
        if !done {
            return Reply::NotNow;
        }
        let hours = shown["hours"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(", ");
        self.room.schedule(shown);
        self.note(by, what, if what == "skip" { "" } else { &hours });
        Reply::Done
    }

    /// Un geste qui ne passe pas par le surveillant.
    pub fn note(&self, by: Option<&Visitor>, what: &str, detail: &str) {
        self.room.deed(self.deeds.write(by, what, detail, None));
    }
}

impl Far for Here {
    fn watch(&self) -> Result<Box<dyn News>, Reply> {
        Ok(Box::new(self.room.watch()))
    }

    fn ask(&self, what: &Value) -> Reply {
        Ask::read(what).map_or(Reply::Wrong, |ask| self.act(None, ask))
    }

    fn find(&self, what: &Value) -> Option<Value> {
        let word = |key: &str| what.get(key).and_then(Value::as_str).unwrap_or_default();
        let words = || short(word("words"), 100).to_lowercase();
        match word("do") {
            "gone" => self.gone(words()),
            "banned" => Some(self.banned(&words())),
            "player" => self.one(word("who")),
            _ => None,
        }
    }

    /// Par son nom exact dans le dossier : ce que demande la page ne devient jamais un chemin.
    fn report(&self, name: &str) -> Option<Vec<u8>> {
        let found = std::fs::read_dir(&self.reports).ok()?.flatten().find(|e| e.file_name().to_str() == Some(name) && e.file_type().is_ok_and(|t| t.is_file()))?;
        std::fs::read(found.path()).ok()
    }

    fn entered(&self) {
        self.note(None, "entry", "");
    }
}

impl News for Watcher {
    fn next(&mut self, patience: Duration) -> Option<Vec<Arc<str>>> {
        Some(self.news(patience))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{Receiver, sync_channel};

    use serde_json::json;

    use crate::journal::Journal;

    use super::*;

    fn here() -> (Here, Receiver<(Option<Visitor>, Ask)>, tempfile::TempDir) {
        let folder = tempfile::tempdir().unwrap();
        let (asks, asked) = sync_channel(4);
        let room = Arc::new(Room::new("Essai", "0.7.0", Vec::new(), Vec::new(), Vec::new()));
        let journal = Journal::new(folder.path(), Vec::new()).unwrap();
        let book = Some(Book::open(folder.path().join("players.db"), journal.clone()));
        (Here { room, deeds: Arc::new(Deeds::new(&journal)), asks, reports: folder.path().join("crashes"), bans: folder.path().join("bans.json"), book, schedule: Arc::new(Mutex::new(Schedule::open(folder.path().join("console.json")))) }, asked, folder)
    }

    #[test]
    fn a_button_only_does_what_makes_sense() {
        use State::{Running, Starting, Stopped, Stopping, Stuck};
        let when = |ask: Ask| [Starting, Running, Stopping, Stopped, Stuck].map(|s| ask.makes_sense(s));
        assert_eq!(when(Ask::Start), [false, false, false, true, false]);
        assert_eq!(when(Ask::Restart), [true, true, false, true, true]);
        assert_eq!(when(Ask::Stop), [true, true, false, false, true]);
        assert_eq!(when(Ask::Command("x".into())), [false, true, false, false, false]);
        let kick = Decision { what: Decided::Kicked, who: "macca:aa".into(), name: String::new(), reason: String::new(), seconds: None };
        assert_eq!(when(Ask::Decide(kick)), [false, true, false, false, false], "lui seul écrit la liste des bannis");
    }

    #[test]
    fn a_request_is_one_line_or_nothing() {
        let (here, asked, _folder) = here();
        here.room.become_state(State::Running);
        let command = |line: &str| here.ask(&json!({ "do": "command", "line": line }));
        for wrong in ["", "  ", "a\nquit", "a\rb", "a\u{0}b"] {
            assert_eq!(command(wrong), Reply::Wrong, "{wrong:?}");
        }
        assert!([json!(null), json!({ "do": "tout" }), json!({ "do": "why" }), json!({ "do": "why", "resource": "garage\" 60" }), json!({ "do": 3 }), json!([])].iter().all(|w| here.ask(w) == Reply::Wrong));
        assert_eq!((command(" restart garage "), here.ask(&json!({ "do": "why", "resource": "garage" })), here.ask(&json!({ "do": "start" }))), (Reply::Done, Reply::Done, Reply::NotNow));
        assert_eq!(command("QUIT"), Reply::Done);
        assert_eq!(asked.try_iter().collect::<Vec<_>>(), [Ask::Command("restart garage".into()), Ask::Why("garage".into()), Ask::Stop].map(|a| (None, a)), "« quit » garde la page");
    }

    #[test]
    fn a_request_that_nobody_will_do_is_refused_at_once() {
        let (here, asked, _folder) = here();
        here.room.become_state(State::Running);
        let why = || here.ask(&json!({ "do": "why", "resource": "garage" }));
        assert_eq!(why(), Reply::Done);
        assert!(here.room.measure("garage", 10));
        assert_eq!(why(), Reply::NotNow, "une mesure à la fois");
        let commands: Vec<Reply> = (0..5).map(|_| here.ask(&json!({ "do": "command", "line": "help" }))).collect();
        assert_eq!((commands.iter().filter(|r| **r == Reply::Done).count(), commands[4], asked.try_iter().count()), (3, Reply::NotNow, 4), "la file est pleine : elle ne grandit pas");
    }

    #[test]
    fn a_port_opens_only_when_it_is_shut() {
        let (here, asked, _folder) = here();
        here.room.become_state(State::Running);
        let open = || here.ask(&json!({ "do": "open_port" }));
        assert_eq!(open(), Reply::NotNow);
        here.room.hear(0, &json!({ "hello": { "port": 30121, "shut": ["TCP"] } }));
        assert_eq!((open(), asked.try_recv()), (Reply::Done, Ok((None, Ask::OpenPort))));
        let zoe = Visitor { name: "Zoé".into(), principals: vec!["identifier.macca:0a".into()], address: None };
        assert_eq!(here.act(Some(zoe), Ask::OpenPort), Reply::NotNow, "de loin");
    }

    #[test]
    fn a_decision_names_one_player_and_reads_the_same_at_the_other_end() {
        let (here, asked, _folder) = here();
        here.room.become_state(State::Running);
        for (what, who) in [("kick", ""), ("kick", "Karim"), ("kick", "#-1"), ("kick", "macca:"), ("kick", "ip:1.2.3.4"), ("ban", "#12"), ("ban", "ip:1.2.3.4"), ("ban", "macca:a b"), ("ban", "macca:aa\nquit"), ("unban", "#3")] {
            assert_eq!(here.ask(&json!({ "do": what, "who": who, "reason": "x" })), Reply::Wrong, "{what} {who:?}");
        }
        let ask = |what: Value| assert_eq!(here.ask(&what), Reply::Done);
        ask(json!({ "do": "warn", "who": "macca:aa", "name": "Karim", "reason": "zone verte" }));
        assert_eq!(asked.try_recv().map(|(_, ask)| ask), Ok(Ask::Decide(Decision { what: Decided::Warned, who: "macca:aa".into(), name: "Karim".into(), reason: "zone verte".into(), seconds: None })));
        ask(json!({ "do": "announce", "text": " Course à 21 h,\n \"au port\" " }));
        assert_eq!(asked.try_recv().map(|(_, ask)| ask), Ok(Ask::Command("announce Course à 21 h,  \"au port\"".into())));
        assert_eq!(here.ask(&json!({ "do": "announce", "text": " \n " })), Reply::Wrong);
        ask(json!({ "do": "kick", "who": "#12", "name": "Sans identité" }));
        ask(json!({ "do": "ban", "who": "macca:aa", "name": "Karim\u{7}", "reason": " il dit \"stop\"\nquit ", "hours": 24 }));
        ask(json!({ "do": "ban", "who": "macca:aa", "reason": "é".repeat(500), "hours": 0 }));
        ask(json!({ "do": "unban", "who": "ip:1.2.3.4" }));
        let all: Vec<Decision> = asked.try_iter().filter_map(|(_, ask)| if let Ask::Decide(d) = ask { Some(d) } else { None }).collect();
        let one = |what, who: &str, name: &str, reason: &str, seconds| Decision { what, who: who.into(), name: name.into(), reason: reason.into(), seconds };
        assert_eq!(all, [
            one(Decided::Kicked, "#12", "Sans identité", "", None),
            one(Decided::Banned, "macca:aa", "Karim", "il dit \"stop\"quit", Some(86_400)),
            one(Decided::Banned, "macca:aa", "", &"é".repeat(200), None),
            one(Decided::Unbanned, "ip:1.2.3.4", "", "", None),
        ]);
        assert_eq!((detail(&all[0]), detail(&all[1])), ("Sans identité".into(), "Karim: il dit \"stop\"quit".into()));
        for d in all {
            assert_eq!(Ask::read(&decision(&d)), Some(Ask::Decide(d)));
        }
    }

    #[test]
    fn a_page_finds_those_who_came_and_those_who_are_banned() {
        use super::super::book::Entry;
        let (mut here, _asked, _folder) = here();
        let (t, now) = (super::super::room::now(), bans::now());
        let joined = |who: &str, name: &str| Entry::Joined { who: who.into(), name: name.into(), at: t };
        let ban = Entry::Decided { who: "macca:aa".into(), at: t, what: "banned".into(), by: "Zoé".into(), reason: "triche".into(), until: None };
        here.book.as_ref().unwrap().write(vec![joined("macca:aa", "Karim"), joined("macca:bb", "Lina"), ban], |_| {});
        let mut list = bans::Bans::open(Some(here.bans.clone())).0;
        list.add(vec!["macca:cc".into()], "Fini", "", "console", now - 100, Some(1)).1.unwrap();
        list.add(vec!["macca:aa".into(), "ip:5.6.7.8".into()], "Karim", "triche", "Zoé", now, Some(3_600)).1.unwrap();
        list.add(vec!["ip:1.2.3.4".into()], "", "", "console", now, None).1.unwrap();
        // Le même joueur, une deuxième fois et pour moins longtemps ; un autre, sans son nom.
        list.add(vec!["macca:aa".into()], "Karim", "encore", "console", now, Some(60)).1.unwrap();
        list.add(vec!["macca:bb".into()], "", "", "console", now, Some(60)).1.unwrap();

        let find = |here: &Here, what: Value| here.find(&what);
        let gone = find(&here, json!({ "do": "gone", "words": "KAR" })).unwrap();
        assert_eq!((&gone["count"], &gone["list"][0]["name"], &gone["list"][0]["banned"]), (&json!(1), &json!("Karim"), &json!({ "at": now * 1_000, "by": "Zoé", "reason": "triche", "until": (now + 3_600) * 1_000 })));
        assert_eq!(find(&here, json!({ "do": "gone" })).unwrap()["count"], 2);
        let banned = find(&here, json!({ "do": "banned" })).unwrap();
        let line = |who: &str| banned["list"].as_array().unwrap().iter().find(|b| b["who"] == who).cloned().unwrap();
        assert_eq!((&banned["count"], line("ip:1.2.3.4")), (&json!(3), json!({ "who": "ip:1.2.3.4", "name": "", "banned": { "at": now * 1_000, "by": "console", "reason": "" } })), "fini, il n'y est plus ; deux fois banni, une ligne");
        assert_eq!((&line("macca:aa")["first"], &line("macca:aa")["banned"]["reason"], &line("macca:bb")["name"]), (&json!(t), &json!("triche"), &json!("Lina")));
        assert_eq!(find(&here, json!({ "do": "banned", "words": "lin" })).unwrap()["count"], 1, "trouvée par le nom du carnet");
        assert_eq!(find(&here, json!({ "do": "banned", "words": "1.2" })).unwrap()["count"], 1);
        let one = find(&here, json!({ "do": "player", "who": "macca:aa" })).unwrap();
        assert_eq!((&one["player"]["name"], &one["past"][0]["what"], &one["banned"]["by"]), (&json!("Karim"), &json!("banned"), &json!("Zoé")));
        // Sans fin, il l'emporte ; et de deux sans fin, le plus récent.
        list.add(vec!["macca:aa".into()], "Karim", "pour de bon", "Lina", now, None).1.unwrap();
        list.add(vec!["macca:aa".into()], "Karim", "redit", "Tom", now, None).1.unwrap();
        for what in [json!({ "do": "gone", "words": "kar" }), json!({ "do": "banned", "words": "kar" })] {
            assert_eq!(find(&here, what).unwrap()["list"][0]["banned"]["by"], "Tom");
        }
        assert_eq!(find(&here, json!({ "do": "player", "who": "macca:aa" })).unwrap()["banned"]["by"], "Tom");
        assert_eq!(find(&here, json!({ "do": "player", "who": "macca:dd" })), Some(json!({ "past": [] })));
        assert_eq!(find(&here, json!({ "do": "stop" })), None);
        // Sans carnet, la liste des bannis reste.
        here.book = None;
        assert_eq!((find(&here, json!({ "do": "gone" })), find(&here, json!({ "do": "banned" })).unwrap()["count"].as_u64()), (None, Some(3)));
    }

    #[test]
    fn restarts_are_planned_even_while_the_server_is_stopped() {
        let (here, asked, _folder) = here();
        here.room.become_state(State::Stopped);
        let ask = |what: Value| here.ask(&what);
        assert_eq!((ask(json!({ "do": "skip" })), ask(json!({ "do": "schedule" })), ask(json!({ "do": "schedule", "hours": ["6h"] }))), (Reply::NotNow, Reply::Wrong, Reply::Wrong));
        assert_eq!(ask(json!({ "do": "schedule", "hours": ["18:00", "06:00"] })), Reply::Done);
        let page = here.room.watch().news(Duration::ZERO);
        let all: Value = serde_json::from_str(&page[0]).unwrap();
        assert_eq!((&all["all"]["schedule"]["hours"], all["all"]["schedule"]["next"].is_i64() || all["all"]["schedule"]["next"].is_u64()), (&json!(["06:00", "18:00"]), true));
        assert_eq!((&all["all"]["deeds"][0]["what"], &all["all"]["deeds"][0]["detail"]), (&json!("schedule"), &json!("06:00, 18:00")));
        assert_eq!((ask(json!({ "do": "skip" })), asked.try_iter().count()), (Reply::Done, 0), "le surveillant n'a rien à en faire");
    }

    #[test]
    fn a_report_by_its_name_never_by_a_path() {
        let (here, _asked, folder) = here();
        std::fs::create_dir_all(here.reports.join("dossier")).unwrap();
        std::fs::write(here.reports.join("crash-1.txt"), "pourquoi").unwrap();
        std::fs::write(folder.path().join("console.key"), "secret").unwrap();
        assert_eq!(here.report("crash-1.txt").as_deref(), Some(b"pourquoi".as_slice()));
        for name in ["../console.key", "..\\console.key", "..%2Fconsole.key", "", ".", "dossier", "crash-2.txt", "C:/Windows/win.ini"] {
            assert!(here.report(name).is_none(), "{name}");
        }
    }
}
