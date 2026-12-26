//! Le transport entre le côté client et le côté serveur : une ressource ne sait pas ce qui les relie (le réseau, la
//! liaison du jeu, ou [`in_memory`] pour les essais), seulement des messages d'octets et de textes. Côté client, lu par
//! le tick du jeu : `receive` et `send` n'y attendent jamais.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

/// Le numéro qu'un client voit comme source d'un événement venu du serveur.
pub const SERVER_SOURCE: u32 = 65535;

/// La raison d'un jeu qui se ferme normalement, et celle du serveur qui s'arrête.
pub const EXITING: &str = "Exiting";
pub const SHUTTING_DOWN: &str = "the server is shutting down";
/// Les clés de tous les fichiers, du serveur au joueur qu'il vient d'accepter, juste avant son accueil. Le réseau s'en sert et ne passe jamais cet événement plus loin.
pub const KEYS_EVENT: &str = "macca:keys";
/// Ce que lit celui qui patiente à l'entrée : un texte du serveur ; puis, s'il attend dans son lanceur, que c'est son tour, et combien de secondes sa place l'attend. Aucune
/// ressource ne les reçoit.
pub const WAITING_EVENT: &str = "macca:waiting";
pub const TURN_EVENT: &str = "macca:turn";
/// Le refus d'un serveur plein, au même mot près par le réseau et par la couche : le lanceur propose alors d'attendre.
pub const FULL: &str = "the server is full";

/// Ce que lit un lanceur qui attend : ce PC joue déjà sur ce serveur ; ou il y attend depuis un autre lanceur, et le dernier arrivé garde la place.
pub const ALREADY_HERE: &str = "you are already playing on this server";
pub const REPLACED: &str = "you came back from somewhere else";

pub fn full(slots: usize) -> String {
    format!("{FULL} ({slots} players)")
}

/// Le début des raisons d'une session fermée par le serveur.
const CLOSED_BY_SERVER: [&str; 2] = ["protocol error", "disconnected: "];

/// Pourquoi un joueur est parti : le troisième argument de `playerDropped`, avec les nombres qu'attend un script converti.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaving {
    /// Une ressource l'a renvoyé (`DropPlayer`).
    Resource = 1,
    /// Il est parti de lui-même.
    Left = 2,
    /// Le serveur l'a renvoyé : la console, un ban, une trame illisible.
    Server = 3,
    /// Sa connexion ou son jeu est tombé.
    Lost = 5,
    /// Le serveur s'arrête.
    Stop = 7,
}

impl Leaving {
    /// D'après la raison du réseau. Toute autre que les nôtres est une perte : personne ne l'a voulue.
    pub fn of(reason: &str) -> Self {
        match reason {
            EXITING => Self::Left,
            SHUTTING_DOWN => Self::Stop,
            r if CLOSED_BY_SERVER.iter().any(|c| r.starts_with(c)) => Self::Server,
            _ => Self::Lost,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    /// Client → serveur : le joueur se présente.
    Arrival { name: String, identifiers: Vec<String> },
    /// Vers le serveur : le joueur est parti (dit par le client, ou par le transport quand la liaison tombe).
    Departure { reason: String },
    /// Contrôle v1 de l'horloge, sur la connexion admise.
    Session { number: u64 },
    Probe(crate::time::Probe),
    Response { probe: crate::time::Probe, t1: u64, mark: crate::time::Mark },
    /// Serveur → client : le joueur est admis, voici son numéro.
    Welcome { id: u32 },
    /// Serveur → client : le joueur est renvoyé (`DropPlayer`).
    Kick { reason: String },
    /// Dans les deux sens : un événement réseau, ses arguments en msgpack.
    Event { name: Arc<str>, payload: Arc<[u8]> },
    /// Client → serveur : une commande que le client ne connaît pas, à exécuter côté serveur au nom du joueur.
    Command { text: String },
    /// Serveur → client : une convar répliquée (`setr`, `SetConvarReplicated`).
    Convar { name: String, value: String },
    /// Serveur → client : une valeur de l'état global (`GlobalState`), en msgpack ; `nil` : la clé est retirée.
    State { key: Arc<str>, payload: Arc<[u8]> },
    /// Serveur → client : une ressource démarre ou s'arrête ; le client fait de même de son côté.
    Resource { name: String, start: bool },
    /// Un `EntityMessage`, jamais remis aux scripts ; du joueur, seul `PedModel`.
    Entity { payload: Arc<[u8]> },
}

impl Message {
    /// Les octets que le message pèse sur le fil (pour les limites) : ses textes et sa charge.
    pub fn weight(&self) -> usize {
        match self {
            Message::Arrival { name, identifiers } => name.len() + identifiers.iter().map(String::len).sum::<usize>(),
            Message::Departure { reason } | Message::Kick { reason } => reason.len(),
            Message::Session { .. } => 8,
            Message::Probe(_) => 24,
            Message::Response { .. } => 76,
            Message::Welcome { .. } => 4,
            Message::Event { name, payload } => name.len() + payload.len(),
            Message::Command { text } => text.len(),
            Message::Convar { name, value } => name.len() + value.len(),
            Message::State { key, payload } => key.len() + payload.len(),
            Message::Resource { name, .. } => name.len() + 1,
            Message::Entity { payload } => payload.len(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Server,
    Player(u32),
    Group(Arc<[u32]>),
    All,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Server,
    Player(u32),
}

/// Ce qu'un bout du transport appelle quand un message vient d'arriver pour le serveur, pour réveiller son fil.
pub type Wake = Arc<dyn Fn() + Send + Sync>;

/// Un bout du transport, vu par le moteur d'un côté.
pub trait Transport: Send {
    /// Côté serveur, aller-retour estimé de la connexion courante, sans sonde supplémentaire.
    fn player_rtt(&self, _player: u32) -> Option<Duration> {
        None
    }

    /// Côté serveur, les octets qui attendent encore de partir vers ce joueur : un envoi étalé leur laisse la place.
    fn waiting(&self, _player: u32) -> usize {
        0
    }

    /// Côté serveur, tout ce qui est parti aux joueurs depuis le démarrage, en octets : les scripts, la synchronisation, les fichiers.
    fn sent_bytes(&self) -> Option<u64> {
        None
    }

    /// Dernier battement de lot daté par le serveur, si la voie rapide le publie.
    fn world_tick(&self) -> Option<u32> {
        None
    }

    /// Envoie un message. Ne doit jamais attendre.
    fn send(&mut self, target: Target, message: Message) -> Result<(), String>;

    /// Les messages du monde d'un battement, dans leur ordre de remise aux scripts.
    /// Les transports peuvent regrouper les mises en file. Chaque trame reste indépendante.
    fn send_entities(&mut self, messages: Vec<(u32, Arc<[u8]>)>) -> Vec<(u32, String)> {
        let mut errors = Vec::new();
        for (player, payload) in messages {
            if let Err(e) = self.send(Target::Player(player), Message::Entity { payload }) {
                errors.push((player, e));
            }
        }
        errors
    }

    /// Le message suivant, s'il y en a un. Ne doit jamais attendre.
    fn receive(&mut self) -> Option<(Origin, Message)>;

    /// Côté serveur : `wake` sera appelé chaque fois qu'un message arrive, depuis n'importe quel fil.
    fn at_wake(&mut self, _wake: Wake) {}

    /// Côté client, le catalogue des ressources reçues quand il vient de changer, à prendre avant le prochain message :
    /// une ressource redémarrée l'est sur ses nouveaux fichiers. Par défaut : jamais.
    fn catalog(&mut self) -> Option<Arc<crate::scriptings::Catalog>> {
        None
    }

    /// Côté serveur : les adresses IP bannies (l'adresse, la fin en secondes UTC, 0 pour toujours, et le message lu
    /// par le joueur), à renvoyer dès la poignée de main. Donnée au départ et à chaque ban ou levée. Par défaut : rien.
    fn banned_addresses(&mut self, _list: Vec<(std::net::IpAddr, u64, String)>) {}

    /// Côté serveur : un serveur plein laisse-t-il encore frapper à la porte ? Oui, tant qu'une ressource y fait patienter. `filtered` : une ressource regarde qui arrive ; un
    /// lanceur frappe alors lui-même, avant de démarrer le jeu. `held` : combien elle en retient, qui ne jouent pas encore. Par défaut : rien.
    fn door(&mut self, _open: bool, _filtered: bool, _held: usize) {}

    /// Côté serveur : ce joueur attend-il dans son lanceur, sans son jeu ? Son tour venu, sa place lui est gardée ([`TURN_EVENT`]).
    fn away(&self, _player: u32) -> bool {
        false
    }

    /// Côté serveur, un joueur dont la session a repris, et le temps resté sans nouvelles. Tant que ce retour attend,
    /// aucun message n'est remis : ce qu'il a envoyé pendant la coupure passe après. Par défaut : jamais.
    fn resume(&mut self) -> Option<(u32, Duration)> {
        None
    }
}

/// Ce que les bouts d'un transport en mémoire partagent.
struct Central {
    to_clients: Mutex<BTreeMap<u32, Sender<Message>>>,
    wake: OnceLock<Wake>,
    next: AtomicU32,
    /// Essais : les retours de coupure annoncés (le transport en mémoire n'a pas de coupure, le réseau si).
    #[cfg(test)]
    resumes: Mutex<std::collections::VecDeque<(u32, Duration)>>,
}

/// Le bout du serveur d'un transport en mémoire.
pub struct ServerEndpoint {
    central: Arc<Central>,
    from_clients: Receiver<(u32, Message)>,
}

/// De quoi brancher des clients sur un transport en mémoire.
#[derive(Clone)]
pub struct Socket {
    central: Arc<Central>,
    to_server: Sender<(u32, Message)>,
}

/// Le bout d'un client d'un transport en mémoire.
pub struct ClientEndpoint {
    id: u32,
    central: Arc<Central>,
    to_server: Sender<(u32, Message)>,
    from_server: Receiver<Message>,
}

/// Un transport en mémoire : le bout du serveur, et la prise où brancher les clients (un seul en solo : le joueur 1).
pub fn in_memory() -> (ServerEndpoint, Socket) {
    let central = Arc::new(Central {
        to_clients: Mutex::new(BTreeMap::new()),
        wake: OnceLock::new(),
        next: AtomicU32::new(1),
        #[cfg(test)]
        resumes: Mutex::new(std::collections::VecDeque::new()),
    });
    let (to_server, from_clients) = channel();
    (ServerEndpoint { central: central.clone(), from_clients }, Socket { central, to_server })
}

impl Socket {
    /// Branche un client : il reçoit le numéro suivant (1, 2…), celui que `source` vaudra côté serveur.
    pub fn attach(&self) -> ClientEndpoint {
        let id = self.central.next.fetch_add(1, Relaxed);
        let (to_client, from_server) = channel();
        self.central.to_clients.lock().unwrap_or_else(|e| e.into_inner()).insert(id, to_client);
        ClientEndpoint { id, central: self.central.clone(), to_server: self.to_server.clone(), from_server }
    }

    /// Essais : le joueur `player` revient d'une coupure de `outage`, comme le dirait le réseau.
    #[cfg(test)]
    pub(crate) fn resume(&self, player: u32, outage: Duration) {
        self.central.resumes.lock().unwrap_or_else(|e| e.into_inner()).push_back((player, outage));
    }
}

impl ClientEndpoint {
    /// Le numéro de ce client pour le serveur.
    pub fn id(&self) -> u32 {
        self.id
    }

    fn push(&self, message: Message) -> Result<(), String> {
        self.to_server.send((self.id, message)).map_err(|_| "the server has disconnected".to_owned())?;
        if let Some(wake) = self.central.wake.get() {
            wake();
        }
        Ok(())
    }
}

impl Transport for ClientEndpoint {
    fn send(&mut self, target: Target, message: Message) -> Result<(), String> {
        match target {
            Target::Server => self.push(message),
            other => Err(format!("a client can only send to the server, got {other:?}")),
        }
    }

    fn receive(&mut self) -> Option<(Origin, Message)> {
        self.from_server.try_recv().ok().map(|m| (Origin::Server, m))
    }
}

impl Drop for ClientEndpoint {
    fn drop(&mut self) {
        // La liaison tombe : le serveur l'apprend comme un départ.
        self.central.to_clients.lock().unwrap_or_else(|e| e.into_inner()).remove(&self.id);
        let _ = self.push(Message::Departure { reason: "connection closed".to_owned() });
    }
}

impl Transport for ServerEndpoint {
    fn send(&mut self, target: Target, message: Message) -> Result<(), String> {
        let clients = self.central.to_clients.lock().unwrap_or_else(|e| e.into_inner());
        match target {
            Target::Player(id) => match clients.get(&id) {
                Some(c) => c.send(message).map_err(|_| format!("player {id} has disconnected")),
                None => Err(format!("player {id} is not connected")),
            },
            Target::All | Target::Group(_) => {
                let targets: Vec<_> = match &target {
                    Target::Group(ids) => ids.iter().filter_map(|id| clients.get(id).cloned()).collect(),
                    _ => clients.values().cloned().collect(),
                };
                drop(clients);
                for c in targets { let _ = c.send(message.clone()); }
                Ok(())
            }
            Target::Server => Err("the server cannot send messages to itself".to_owned()),
        }
    }

    fn receive(&mut self) -> Option<(Origin, Message)> {
        self.from_clients.try_recv().ok().map(|(id, m)| (Origin::Player(id), m))
    }

    fn at_wake(&mut self, wake: Wake) {
        let _ = self.central.wake.set(wake);
    }

    #[cfg(test)]
    fn resume(&mut self) -> Option<(u32, Duration)> {
        self.central.resumes.lock().unwrap_or_else(|e| e.into_inner()).pop_front()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn a_reason_says_why_they_left() {
        for (reason, why) in [
            (EXITING, 2), (SHUTTING_DOWN, 7), ("protocol error: frame refused (x)", 3), ("disconnected: the server could not read a file", 3),
            ("connection timed out", 5), ("the game closed", 5), ("the link with the game broke", 5), ("connection closed", 5), ("", 5),
        ] {
            assert_eq!(Leaving::of(reason) as i64, why, "{reason}");
        }
    }

    #[test]
    fn two_clients_and_server() {
        let (mut server, socket) = in_memory();
        let wakes = Arc::new(AtomicUsize::new(0));
        let r = wakes.clone();
        server.at_wake(Arc::new(move || {
            r.fetch_add(1, Relaxed);
        }));
        let (mut a, mut b) = (socket.attach(), socket.attach());
        assert_eq!((a.id(), b.id()), (1, 2));
        assert_eq!(server.receive(), None);
        let event = |n: &str| Message::Event { name: n.into(), payload: Arc::from([0x90]) };
        a.send(Target::Server, event("de-a")).unwrap();
        b.send(Target::Server, event("de-b")).unwrap();
        assert_eq!(wakes.load(Relaxed), 2);
        assert_eq!(server.receive(), Some((Origin::Player(1), event("de-a"))));
        assert_eq!(server.receive(), Some((Origin::Player(2), event("de-b"))));
        assert_eq!(server.receive(), None);
        // À un joueur, à tous, à personne.
        server.send(Target::Player(2), event("pour-b")).unwrap();
        server.send(Target::All, event("pour-tous")).unwrap();
        assert!(server.send(Target::Player(9), event("x")).is_err());
        assert!(server.send(Target::Server, event("x")).is_err());
        assert!(a.send(Target::All, event("x")).is_err());
        assert_eq!(a.receive(), Some((Origin::Server, event("pour-tous"))));
        assert_eq!(a.receive(), None);
        assert_eq!(b.receive(), Some((Origin::Server, event("pour-b"))));
        assert_eq!(b.receive(), Some((Origin::Server, event("pour-tous"))));
        // Un client qui disparaît : le serveur reçoit son départ, et ne peut plus lui écrire.
        drop(b);
        let departure = Message::Departure { reason: "connection closed".to_owned() };
        assert_eq!(server.receive(), Some((Origin::Player(2), departure)));
        assert!(server.send(Target::Player(2), event("x")).is_err());
        assert_eq!(event("abc").weight(), 4);
    }

    #[test]
    fn endpoint_server_change_thread() {
        let (mut server, socket) = in_memory();
        let mut client = socket.attach();
        let thread = std::thread::spawn(move || {
            // Le serveur répond à ce qu'il reçoit, puis s'arrête.
            loop {
                if let Some((Origin::Player(id), Message::Command { text })) = server.receive() {
                    server.send(Target::Player(id), Message::Command { text: text.to_uppercase() }).unwrap();
                    return;
                }
                std::thread::yield_now();
            }
        });
        client.send(Target::Server, Message::Command { text: "bonjour".to_owned() }).unwrap();
        thread.join().unwrap();
        assert_eq!(client.receive(), Some((Origin::Server, Message::Command { text: "BONJOUR".to_owned() })));
    }
}
