//! Les pages ouvertes de loin, par le bouton du lanceur (`console_remote 1`, `docs/contracts/console.md`) : ce que montre [`Here`], avec les droits de chacun. Un seul les juge à la fois : le serveur tant qu'il répond ;
//! ses fichiers quand il est arrêté ou figé, et alors seulement pour regarder, l'arrêter et le faire repartir.

use std::collections::VecDeque;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use macca_console::{Far, Reply, same};
use macca_network::{Keeper, subscriber};
use macca_resources::Visitor;
// Le droit de regarder. Le reste demande celui de chaque commande, donné explicitement.
use macca_resources::reserved::CONSOLE as LOOK;
use serde_json::{Value, json};

use super::deeds::called;
use super::here::{Ask, Here, verb};
use super::questions::Questions;
use super::room::Watcher;
use crate::{Arguments, launch};

const QUIT: &str = "command.quit";
/// Le principal de qui a donné le mot de passe du serveur.
pub const PASSWORD: &str = "console.password";
/// Un droit retiré ferme la page au plus tard après ce temps.
const AGAIN: Duration = Duration::from_secs(2);

/// Les mots de passe faux des cinq dernières minutes : cinq par adresse, soixante en tout. Au-delà, plus aucun ne se lit.
#[derive(Default)]
struct Wrong(VecDeque<(Instant, IpAddr)>);

impl Wrong {
    const WINDOW: Duration = Duration::from_secs(5 * 60);
    const EACH: usize = 5;
    const ALL: usize = 60;

    fn too_many(&mut self, from: IpAddr, now: Instant) -> bool {
        while self.0.front().is_some_and(|(at, _)| now.saturating_duration_since(*at) > Wrong::WINDOW) {
            self.0.pop_front();
        }
        self.0.len() >= Wrong::ALL || self.0.iter().filter(|(_, a)| *a == from).count() >= Wrong::EACH
    }
}

pub struct Afar {
    pub here: Here,
    pub questions: Arc<Questions>,
    pub data: PathBuf,
    pub arguments: Arguments,
    /// `console_password`, dans `secrets.cfg` ; facultatif.
    pub password: Option<String>,
    wrong: Mutex<Wrong>,
}

impl Afar {
    pub fn new(here: Here, questions: Arc<Questions>, data: PathBuf, arguments: Arguments, password: Option<String>) -> Afar {
        Afar { here, questions, data, arguments, password, wrong: Mutex::default() }
    }

    fn who(&self, v: &macca_network::Visitor) -> Visitor {
        let mut principals = vec![format!("identifier.{}", v.id)];
        if self.password.as_deref().zip(v.password.as_deref()).is_some_and(|(ours, given)| same(ours, given)) {
            principals.push(PASSWORD.to_owned());
        }
        Visitor { name: v.name.clone(), principals }
    }

    /// Le serveur d'abord ; ses fichiers s'il est arrêté ou figé.
    fn may(&self, by: &Visitor, rights: &[&str]) -> Vec<bool> {
        self.questions.may(by, rights).unwrap_or_else(|| self.on_disk(by, rights))
    }

    fn on_disk(&self, by: &Visitor, rights: &[&str]) -> Vec<bool> {
        let on_disk = launch::read_rights(&self.data, &self.arguments);
        rights.iter().map(|r| on_disk.allowed(&by.principals, r)).collect()
    }

    /// Ce que cette page-là a le droit de faire : elle ne montre pas le reste. `None` : plus rien, pas même de regarder.
    fn me(&self, by: &Visitor) -> Option<String> {
        let commands = self.here.room.commands();
        let rights: Vec<String> = [LOOK.to_owned(), QUIT.to_owned()].into_iter().chain(commands.iter().map(|c| format!("command.{c}"))).collect();
        let yes = self.may(by, &rights.iter().map(String::as_str).collect::<Vec<_>>());
        let open: Vec<&String> = commands.iter().zip(&yes[2..]).filter(|(_, yes)| **yes).map(|(c, _)| c).collect();
        yes[0].then(|| json!({ "me": { "name": called(by), "quit": yes[1], "commands": open } }).to_string())
    }

    /// Le fil des nouvelles, tant qu'il a le droit de regarder.
    fn stream(&self, by: &Visitor, say: &mut dyn FnMut(&str) -> bool) {
        let (mut me, mut news) = (None, None::<Watcher>);
        loop {
            match self.me(by) {
                None => {
                    if news.is_none() {
                        say(&answer(Reply::Refused));
                    }
                    return;
                }
                seen if seen == me => {}
                seen => {
                    if !say(seen.as_deref().unwrap_or_default()) {
                        return;
                    }
                    me = seen;
                }
            }
            let news = news.get_or_insert_with(|| self.here.room.watch());
            // Compté d'ici : un serveur figé met trois secondes à ne pas répondre, et la page attend ses nouvelles.
            let again = Instant::now() + AGAIN;
            while let Some(left) = again.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()) {
                if !news.news(left).iter().all(|line| say(line)) {
                    return;
                }
            }
            // Rien ne s'est peut-être dit : savoir s'il est encore là.
            if !say("") {
                return;
            }
        }
    }

    fn ask(&self, by: &Visitor, what: &Value) -> Reply {
        let Some(ask) = Ask::read(what) else { return Reply::Wrong };
        let right = match &ask {
            Ask::Command(line) => format!("command.{}", line.split_whitespace().next().unwrap_or_default().to_lowercase()),
            Ask::Why(_) => "command.why".to_owned(),
            Ask::Decide(d) => format!("command.{}", verb(d.what)),
            Ask::Start | Ask::Restart | Ask::Stop | Ask::OpenPort | Ask::Hours(_) | Ask::Skip(_) | Ask::Planned => QUIT.to_owned(),
        };
        let rights = [LOOK, right.as_str()];
        // L'arrêter ou le faire repartir, ses fichiers le permettent aussi ; le reste, seulement un serveur qui répond.
        let yes = if right == QUIT { Some(self.may(by, &rights)) } else { self.questions.may(by, &rights) };
        match yes {
            Some(all) if all.iter().all(|yes| *yes) => self.here.act(Some(by.clone()), ask),
            Some(_) => Reply::Refused,
            None => Reply::NotNow,
        }
    }
}

fn answer(reply: Reply) -> String {
    let word = match reply {
        Reply::Done => "done",
        Reply::NotNow => "not_now",
        Reply::Wrong => "wrong",
        Reply::Refused => "refused",
    };
    json!({ "reply": word }).to_string()
}

impl Keeper for Afar {
    /// Son identité d'abord. Elle suffit : son mot de passe ne se lit pas, ni ici ni plus tard. Les essais ratés d'un autre ne le laissent donc pas dehors, et lui-même n'en essaie pas à volonté.
    fn enters(&self, v: &mut macca_network::Visitor) -> bool {
        let given = v.password.take();
        let alone = self.who(v);
        let live = self.questions.may(&alone, &[LOOK]);
        // Un serveur figé met trois secondes à ne pas répondre : on ne l'attend pas deux fois.
        let silent = live.is_none();
        if live.unwrap_or_else(|| self.on_disk(&alone, &[LOOK]))[0] {
            return true;
        }
        if given.is_none() {
            return false;
        }
        v.password = given;
        let (by, from) = (self.who(v), subscriber(v.from.ip()));
        {
            let mut wrong = self.wrong.lock().unwrap_or_else(|e| e.into_inner());
            if wrong.too_many(from, Instant::now()) {
                return false;
            }
            if by.principals.len() < 2 {
                wrong.0.push_back((Instant::now(), from));
                drop(wrong);
                self.here.note(Some(&by), "wrong_password", &v.from.ip().to_string());
                return false;
            }
        }
        if silent { self.on_disk(&by, &[LOOK])[0] } else { self.may(&by, &[LOOK])[0] }
    }

    fn entered(&self, v: &macca_network::Visitor) {
        self.here.note(Some(&self.who(v)), "entry", "");
    }

    fn answer(&self, v: &macca_network::Visitor, asked: &str, say: &mut dyn FnMut(&str) -> bool) {
        let (by, what) = (self.who(v), serde_json::from_str::<Value>(asked).unwrap_or_default());
        match what.get("do").and_then(Value::as_str) {
            Some("stream") => self.stream(&by, say),
            Some("report") => {
                let text = self.may(&by, &[LOOK])[0].then(|| self.here.report(what.get("name")?.as_str()?)).flatten();
                say(&json!({ "report": text.map(|t| String::from_utf8_lossy(&t).into_owned()) }).to_string());
            }
            Some("gone" | "banned" | "player") => {
                let found = self.may(&by, &[LOOK])[0].then(|| self.here.find(&what)).flatten();
                say(&json!({ "found": found }).to_string());
            }
            _ => {
                say(&answer(self.ask(&by, &what)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::sync_channel;

    use super::super::deeds::Deeds;
    use super::super::room::Room;
    use super::*;
    use crate::journal::Journal;

    const ADMIN: &str = "macca:0a";

    /// Un serveur arrêté, qui juge par ses fichiers : un inscrit, et ce que le mot de passe ouvre.
    fn door() -> (Afar, tempfile::TempDir) {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("server.cfg"), format!("add_ace identifier.{ADMIN} console allow\nadd_ace console.password console allow\n")).unwrap();
        let (asks, _) = sync_channel(4);
        let room = Arc::new(Room::new("Essai", "0.7.1", Vec::new(), Vec::new(), Vec::new()));
        let here = Here { room, deeds: Arc::new(Deeds::new(&Journal::new(folder.path(), Vec::new()).unwrap())), asks, reports: folder.path().join("crashes"), bans: folder.path().join("bans.json"), book: None, schedule: Arc::new(Mutex::new(super::super::schedule::Schedule::open(folder.path().join("console.json")))) };
        (Afar::new(here, Arc::default(), folder.path().to_owned(), Arguments::default(), Some("neuf-cailloux".into())), folder)
    }

    fn at_the_door(door: &Afar, id: &str, password: Option<&str>, from: &str) -> (bool, Option<String>) {
        let mut v = macca_network::Visitor { id: id.into(), name: "Zoé".into(), password: password.map(str::to_owned), from: format!("{from}:5000").parse().unwrap() };
        (door.enters(&mut v), v.password)
    }

    #[test]
    fn the_wrong_tries_of_others_never_keep_an_admin_out() {
        let (door, _folder) = door();
        assert_eq!(at_the_door(&door, "macca:0b", Some("neuf-cailloux"), "192.0.2.1"), (true, Some("neuf-cailloux".into())), "le mot de passe seul");
        for address in 1..=12 {
            for _ in 0..5 {
                assert!(!at_the_door(&door, "macca:0b", Some("sept-cailloux"), &format!("198.51.100.{address}")).0);
            }
        }
        assert!(!at_the_door(&door, "macca:0b", Some("neuf-cailloux"), "192.0.2.1").0, "soixante faux : même le bon attend");
        assert_eq!(at_the_door(&door, ADMIN, Some("neuf-cailloux"), "192.0.2.1"), (true, None), "un inscrit entre, et son mot de passe ne se lit pas");
        assert_eq!(at_the_door(&door, ADMIN, Some("huit-cailloux"), "198.51.100.1"), (true, None), "même faux, même d'une adresse qui attend");
        assert_eq!(at_the_door(&door, ADMIN, None, "192.0.2.1"), (true, None));
        assert!(!at_the_door(&door, "macca:0b", None, "192.0.2.1").0);
    }
}
