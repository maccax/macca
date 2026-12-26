//! Les pages ouvertes de loin, par le bouton du lanceur (`console_remote 1`, `docs/contracts/console.md`) : ce que montre [`Here`], avec les droits de chacun. Un seul les juge à la fois : le serveur tant qu'il répond ;
//! ses fichiers quand il est arrêté ou figé, et alors seulement pour regarder, l'arrêter et le faire repartir.

use std::collections::{HashSet, VecDeque};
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
use super::here::{Ask, Here, holding, verb};
use super::questions::Questions;
use super::room::Watcher;
use crate::secrets::Secrets;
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
    const TOLD: usize = 5;

    fn too_many(&mut self, from: IpAddr, now: Instant) -> bool {
        while self.0.front().is_some_and(|(at, _)| now.saturating_duration_since(*at) > Wrong::WINDOW) {
            self.0.pop_front();
        }
        self.0.len() >= Wrong::ALL || self.of(from) >= Wrong::EACH
    }

    fn of(&self, from: IpAddr) -> usize {
        self.0.iter().filter(|(_, a)| *a == from).count()
    }

    /// Un de plus. Rend combien en a fait cette adresse, s'il vaut une ligne au journal : son premier, et celui qui la fait attendre, pour cinq adresses au plus.
    fn add(&mut self, from: IpAddr, now: Instant) -> Option<usize> {
        self.0.push_back((now, from));
        let addresses: HashSet<IpAddr> = self.0.iter().map(|(_, a)| *a).collect();
        Some(self.of(from)).filter(|n| (*n == 1 || *n == Wrong::EACH) && addresses.len() <= Wrong::TOLD)
    }
}

pub struct Afar {
    pub here: Here,
    pub questions: Arc<Questions>,
    pub data: PathBuf,
    pub arguments: Arguments,
    wrong: Mutex<Wrong>,
}

impl Afar {
    pub fn new(here: Here, questions: Arc<Questions>, data: PathBuf, arguments: Arguments) -> Afar {
        Afar { here, questions, data, arguments, wrong: Mutex::default() }
    }

    /// Le mot de passe se relit à chaque fois : changé, l'ancien n'ouvre plus rien, et ferme les pages qu'il avait ouvertes. Le nom qu'un visiteur se donne ne sert à rien : au journal, il passerait pour un autre.
    fn who(&self, v: &macca_network::Visitor) -> Visitor {
        let mut principals = vec![format!("identifier.{}", v.id)];
        if let Some(given) = v.password.as_deref()
            && Secrets::on_disk(&self.data).value(super::PASSWORD).is_some_and(|ours| same(ours, given))
        {
            principals.push(PASSWORD.to_owned());
        }
        Visitor { name: String::new(), principals, address: Some(v.from.ip()) }
    }

    /// Le même, sous le nom que le serveur l'a vu porter en jeu : pour ce qui se lit, sa page et le journal. Jamais venu jouer, il n'a que son identifiant.
    fn named(&self, v: &macca_network::Visitor) -> Visitor {
        let known = self.here.book.as_ref().and_then(|book| book.these(vec![v.id.clone()])?.pop()?);
        Visitor { name: known.map(|k| k.name).unwrap_or_default(), ..self.who(v) }
    }

    /// Le serveur d'abord ; ses fichiers s'il est arrêté ou figé.
    fn may(&self, by: &Visitor, rights: &[&str]) -> Vec<bool> {
        self.questions.may(by, rights).unwrap_or_else(|| self.on_disk(by, rights))
    }

    /// Un banni n'a plus aucun droit, ici comme dans le jeu. Une liste des bannis qui ne se lit pas ne dit pas qui l'est : personne n'entre de loin, et la page de cette machine reste ouverte.
    fn on_disk(&self, by: &Visitor, rights: &[&str]) -> Vec<bool> {
        let (on_disk, bans) = (launch::read_rights(&self.data, &self.arguments), self.here.known_bans());
        let out = bans.is_none_or(|bans| by.identifiers().iter().any(|id| holding(&bans, id).is_some()));
        rights.iter().map(|r| !out && on_disk.allowed(&by.principals, r)).collect()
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
    fn stream(&self, v: &macca_network::Visitor, say: &mut dyn FnMut(&str) -> bool) {
        let (mut me, mut news) = (None, None::<Watcher>);
        loop {
            match self.me(&self.named(v)) {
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
                let told = wrong.add(from, Instant::now());
                drop(wrong);
                if let Some(tries) = told {
                    let (address, more) = (v.from.ip(), if tries > 1 { format!(" ×{tries}") } else { String::new() });
                    self.here.note(Some(&self.named(v)), "wrong_password", &format!("{address}{more}"));
                }
                return false;
            }
        }
        if silent { self.on_disk(&by, &[LOOK])[0] } else { self.may(&by, &[LOOK])[0] }
    }

    fn entered(&self, v: &macca_network::Visitor) {
        self.here.note(Some(&self.named(v)), "entry", "");
    }

    fn stays(&self, v: &macca_network::Visitor) -> bool {
        self.may(&self.who(v), &[LOOK])[0]
    }

    fn answer(&self, v: &macca_network::Visitor, asked: &str, say: &mut dyn FnMut(&str) -> bool) {
        let what = serde_json::from_str::<Value>(asked).unwrap_or_default();
        match what.get("do").and_then(Value::as_str) {
            Some("stream") => self.stream(v, say),
            Some("report") => {
                let text = self.stays(v).then(|| self.here.report(what.get("name")?.as_str()?)).flatten();
                say(&json!({ "report": text.map(|t| String::from_utf8_lossy(&t).into_owned()) }).to_string());
            }
            Some("gone" | "banned" | "player") => {
                let found = self.stays(v).then(|| self.here.find(&what)).flatten();
                say(&json!({ "found": found }).to_string());
            }
            _ => {
                say(&answer(self.ask(&self.named(v), &what)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::sync_channel;

    use super::super::book::{Book, Entry};
    use super::super::deeds::Deeds;
    use super::super::room::Room;
    use super::*;
    use crate::journal::Journal;

    const ADMIN: &str = "macca:0a";

    /// Un serveur arrêté, qui juge par ses fichiers : un inscrit, et ce que le mot de passe ouvre.
    fn door() -> (Afar, tempfile::TempDir) {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("server.cfg"), format!("add_ace identifier.{ADMIN} console allow\nadd_ace console.password console allow\n")).unwrap();
        std::fs::write(folder.path().join("secrets.cfg"), "set console_password \"neuf-cailloux\"\n").unwrap();
        let (asks, _) = sync_channel(4);
        let room = Arc::new(Room::new("Essai", "0.7.1", Vec::new(), Vec::new(), Vec::new()));
        let here = Here { room, deeds: Arc::new(Deeds::new(&Journal::new(folder.path(), Vec::new()).unwrap())), asks, reports: folder.path().join("crashes"), bans: folder.path().join("bans.json"), book: None, schedule: Arc::new(Mutex::new(super::super::schedule::Schedule::open(folder.path().join("console.json")))) };
        (Afar::new(here, Arc::default(), folder.path().to_owned(), Arguments::default()), folder)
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
        let noted: Vec<String> = door.here.room.deeds().iter().map(|d| d["detail"].as_str().unwrap().to_owned()).collect();
        assert_eq!((noted.len(), &noted[..2]), (10, &["198.51.100.1".to_owned(), "198.51.100.1 ×5".to_owned()][..]), "deux lignes par adresse, pour cinq adresses");
        assert!(!at_the_door(&door, "macca:0b", Some("neuf-cailloux"), "192.0.2.1").0, "soixante faux : même le bon attend");
        assert_eq!(at_the_door(&door, ADMIN, Some("neuf-cailloux"), "192.0.2.1"), (true, None), "un inscrit entre, et son mot de passe ne se lit pas");
        assert_eq!(at_the_door(&door, ADMIN, Some("huit-cailloux"), "198.51.100.1"), (true, None), "même faux, même d'une adresse qui attend");
        assert_eq!(at_the_door(&door, ADMIN, None, "192.0.2.1"), (true, None));
        assert!(!at_the_door(&door, "macca:0b", None, "192.0.2.1").0);
    }

    /// Le nom qu'il se donne ne paraît nulle part : seulement celui sous lequel le serveur l'a vu jouer.
    #[test]
    fn a_far_admin_goes_by_the_name_they_play_under() {
        let ((mut door, _folder), own) = (door(), tempfile::tempdir().unwrap());
        let v = macca_network::Visitor { id: ADMIN.into(), name: "Alice".into(), password: None, from: "192.0.2.1:5000".parse().unwrap() };
        assert_eq!(called(&door.named(&v)), ADMIN);
        let book = Book::open(own.path().join("players.db"), Journal::new(own.path(), Vec::new()).unwrap());
        book.write(vec![Entry::Joined { who: ADMIN.into(), name: "Zoé".into(), at: macca_resources::bans::now() * 1_000 }], |_| {});
        door.here.book = Some(book);
        assert_eq!(called(&door.named(&v)), "Zoé");
    }

    /// Le mot de passe changé pendant que le serveur tourne : l'ancien n'ouvre plus rien, et celui qui était entré avec sort. Le nom qu'il se donne ne paraît nulle part.
    #[test]
    fn a_changed_password_closes_what_it_opened() {
        let (door, folder) = door();
        let inside = macca_network::Visitor { id: "macca:0b".into(), name: "Alice".into(), password: Some("neuf-cailloux".into()), from: "192.0.2.1:5000".parse().unwrap() };
        assert!(door.stays(&inside) && door.who(&inside).name.is_empty());
        std::fs::write(folder.path().join("secrets.cfg"), "set console_password \"dix-cailloux\"\n").unwrap();
        assert!(!door.stays(&inside));
        // Banni, même celui qui a le droit : sa console se ferme, serveur arrêté.
        let admin = macca_network::Visitor { id: ADMIN.into(), password: None, ..inside.clone() };
        assert!(door.stays(&admin));
        macca_resources::bans::Bans::open(Some(folder.path().join("bans.json"))).0.add(vec![ADMIN.into()], "Zoé", "essai", "console", macca_resources::bans::now(), None).1.unwrap();
        assert!(!door.stays(&admin));
        // Par son adresse seule aussi, d'où qu'il ait ses droits ; et une liste qui ne se lit pas n'ouvre à personne.
        let list = folder.path().join("bans.json");
        std::fs::remove_file(&list).unwrap();
        assert!(door.stays(&admin));
        macca_resources::bans::Bans::open(Some(list.clone())).0.add(vec!["ip:192.0.2.1".into()], "", "essai", "console", macca_resources::bans::now(), None).1.unwrap();
        let elsewhere = macca_network::Visitor { from: "[::ffff:192.0.2.2]:5000".parse().unwrap(), ..admin.clone() };
        assert_eq!([&admin, &elsewhere].map(|v| door.stays(v)), [false, true]);
        std::fs::write(&list, "[{").unwrap();
        assert!(!door.stays(&elsewhere) && list.exists());
        std::fs::remove_file(&list).unwrap();
        assert_eq!([Some("neuf-cailloux"), Some("dix-cailloux")].map(|p| at_the_door(&door, "macca:0b", p, "192.0.2.1").0), [false, true]);
    }
}
