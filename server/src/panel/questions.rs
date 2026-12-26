//! Les questions du surveillant au serveur en marche : un administrateur de loin a-t-il ce droit ? Lui seul le sait, ses droits changent pendant qu'il tourne (`add_ace` d'une console, d'un script).

use std::collections::HashMap;
use std::sync::mpsc::{Sender, SyncSender, TrySendError, channel};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use macca_resources::Visitor;
use serde_json::{Value, json};

/// Au-delà, le serveur est figé.
pub const PATIENCE: Duration = Duration::from_secs(3);

#[derive(Default)]
struct Asked {
    /// Le tube vers le serveur en marche.
    to: Option<SyncSender<Value>>,
    last: u64,
    waiting: HashMap<u64, Sender<Vec<bool>>>,
}

#[derive(Default)]
pub struct Questions(Mutex<Asked>);

/// Quelqu'un, sur le tube.
pub fn written(by: &Visitor) -> Value {
    json!({ "name": by.name, "principals": by.principals, "address": by.address })
}

/// L'inverse de [`written`] ; `None` : la machine.
pub fn read(message: &Value) -> Option<Visitor> {
    let by = message.get("by")?;
    let principals = by.get("principals")?.as_array()?.iter().filter_map(|p| p.as_str().map(str::to_owned)).collect();
    let address = by.get("address").and_then(Value::as_str).and_then(|a| a.parse().ok());
    Some(Visitor { name: by.get("name").and_then(Value::as_str).unwrap_or_default().to_owned(), principals, address })
}

impl Questions {
    fn lock(&self) -> MutexGuard<'_, Asked> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Un serveur part, au bout de ce tube ; `None` : il n'y en a plus, et personne n'attend plus sa réponse.
    pub fn server(&self, to: Option<SyncSender<Value>>) {
        let mut asked = self.lock();
        asked.to = to;
        asked.waiting.clear();
    }

    /// Un oui ou un non par droit ; `None` : pas de serveur, ou il se tait.
    pub fn may(&self, by: &Visitor, rights: &[&str]) -> Option<Vec<bool>> {
        let end = Instant::now() + PATIENCE;
        let (answer, said) = channel();
        let (to, id) = {
            let mut asked = self.lock();
            let to = asked.to.clone()?;
            asked.last += 1;
            let id = asked.last;
            asked.waiting.insert(id, answer);
            (to, id)
        };
        let mut message = json!({ "do": "may", "id": id, "by": written(by), "rights": rights });
        // Une file pleine n'est pas un serveur muet : il la vide peut-être, et ses fichiers n'ont pas à répondre pour lui.
        let sent = loop {
            match to.try_send(message) {
                Err(TrySendError::Full(back)) if Instant::now() < end => {
                    message = back;
                    std::thread::sleep(Duration::from_millis(20));
                }
                sent => break sent.is_ok(),
            }
        };
        let yes = said.recv_timeout(if sent { end.saturating_duration_since(Instant::now()) } else { Duration::ZERO }).ok().filter(|all| all.len() == rights.len());
        self.lock().waiting.remove(&id);
        yes
    }

    /// Un message du serveur ; faux si ce n'est pas une réponse.
    pub fn hear(&self, message: &Value) -> bool {
        let Some(id) = message.get("answer").and_then(Value::as_u64) else { return false };
        if let Some(waiting) = self.lock().waiting.remove(&id) {
            let _ = waiting.send(message.get("yes").and_then(Value::as_array).into_iter().flatten().map(|y| *y == Value::Bool(true)).collect());
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::mpsc::sync_channel;

    use super::*;

    fn zoe() -> Visitor {
        Visitor { name: "Zoé".into(), principals: vec!["identifier.macca:0a".into(), "console.password".into()], address: "192.0.2.1".parse().ok() }
    }

    #[test]
    fn a_right_is_asked_to_the_server_and_nobody_waits_for_a_dead_one() {
        let questions = Arc::new(Questions::default());
        assert_eq!(questions.may(&zoe(), &["console"]), None, "aucun serveur");
        let (to, asked) = sync_channel(4);
        questions.server(Some(to));
        let server = questions.clone();
        let answering = std::thread::spawn(move || {
            let m: Value = asked.recv().unwrap();
            assert_eq!((read(&m), m["do"].as_str(), &m["rights"]), (Some(zoe()), Some("may"), &json!(["console", "command.quit"])));
            assert!(server.hear(&json!({ "answer": m["id"], "yes": [true, false] })) && !server.hear(&json!({ "alive": {} })));
            // La question suivante reste sans réponse : le serveur s'arrête.
            asked.recv().unwrap();
            server.server(None);
        });
        assert_eq!(questions.may(&zoe(), &["console", "command.quit"]), Some(vec![true, false]));
        let start = std::time::Instant::now();
        assert_eq!(questions.may(&zoe(), &["console"]), None);
        assert!(start.elapsed() < PATIENCE);
        answering.join().unwrap();
        assert_eq!(read(&json!({ "do": "command", "line": "help" })), None, "la machine");
    }

    #[test]
    fn a_full_line_is_waited_for_not_taken_for_a_dead_server() {
        let questions = Arc::new(Questions::default());
        let (to, asked) = sync_channel(1);
        to.send(json!({ "do": "watch", "on": true })).unwrap();
        questions.server(Some(to));
        let server = questions.clone();
        let answering = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            asked.recv().unwrap();
            let m: Value = asked.recv().unwrap();
            assert!(server.hear(&json!({ "answer": m["id"], "yes": [true] })));
        });
        assert_eq!(questions.may(&zoe(), &["console"]), Some(vec![true]));
        answering.join().unwrap();
    }
}
