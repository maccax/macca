//! La synchronisation vue du fil des scripts, avec une fausse synchronisation ; la vraie a ses essais dans
//! `macca-world`.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use super::Bench;
use crate::sync::{EntityState, EntitySync};
use crate::transport::{ClientEndpoint, Target, Message, Origin, Transport};

/// Le numéro du personnage du joueur 1.
const PED_1: i64 = (1 << 24) + 1;

/// Note ce qu'on lui demande et rend les messages qu'on lui donne.
#[derive(Default)]
struct Fake {
    calls: RefCell<Vec<String>>,
    to_send: RefCell<Vec<(u32, Arc<[u8]>)>>,
}

impl EntitySync for Fake {
    fn arrival(&self, player: u32, instance: u32) -> Option<Arc<[u8]>> {
        self.calls.borrow_mut().push(format!("arrivee {player} {instance}"));
        Some(Arc::from([1u8, player as u8]))
    }

    fn departure(&self, player: u32) {
        self.calls.borrow_mut().push(format!("depart {player}"));
    }

    fn resume(&self, player: u32) {
        self.calls.borrow_mut().push(format!("reprise {player}"));
    }

    fn messages(&self) -> Vec<(u32, Arc<[u8]>)> {
        std::mem::take(&mut *self.to_send.borrow_mut())
    }

    fn ped(&self, player: u32) -> Option<i64> {
        self.calls.borrow_mut().push(format!("personnage {player}"));
        (player == 1).then_some(PED_1)
    }

    fn entity(&self, script_id: i64) -> Option<EntityState> {
        (script_id == PED_1).then_some(EntityState { position: [1.0, 2.0, 3.5], heading_degrees: 90.0, owner: 1 })
    }

    fn player_message(&self, player: u32, payload: &[u8]) {
        self.calls.borrow_mut().push(format!("message {player} {payload:?}"));
    }
}

/// Le transport du client, qui note ce qu'il reçoit, dans l'ordre.
struct Spy {
    inside: ClientEndpoint,
    seen_set: Arc<Mutex<Vec<String>>>,
    /// Envoyés au serveur au prochain relevé, comme le ferait le jeu.
    outbox: Arc<Mutex<Vec<Message>>>,
}

impl Transport for Spy {
    fn send(&mut self, target: Target, message: Message) -> Result<(), String> {
        self.inside.send(target, message)
    }

    fn receive(&mut self) -> Option<(Origin, Message)> {
        for m in std::mem::take(&mut *self.outbox.lock().unwrap()) {
            let _ = self.inside.send(Target::Server, m);
        }
        let arrived = self.inside.receive();
        if let Some((_, m)) = &arrived {
            let name = match m {
                Message::Welcome { .. } => "accueil".to_owned(),
                Message::Session { .. } => "session".to_owned(),
                Message::Entity { payload } => format!("entite {payload:?}"),
                Message::Resource { name, .. } => format!("ressource {name}"),
                Message::Event { name, .. } => format!("evenement {name}"),
                _ => "autre".to_owned(),
            };
            self.seen_set.lock().unwrap().push(name);
        }
        arrived
    }
}

#[test]
fn welcome_functions_and_messages() {
    let mut b = Bench::new();
    b.simple(
        "sp-s",
        "RegisterNetEvent('sp-s:bonjour', function() end)",
        r#"
        AddEventHandler('playerJoining', function()
            local ped = GetPlayerPed(source)
            local c = GetEntityCoords(ped)
            print('joining', ped, DoesEntityExist(ped), ('%.1f %.1f %.1f'):format(c.x, c.y, c.z),
                ('%.1f'):format(GetEntityHeading(ped)), NetworkGetEntityOwner(ped))
            print('inconnu', DoesEntityExist(42), ('%.1f'):format(GetEntityCoords(42).x), NetworkGetEntityOwner(42),
                GetPlayerPed(99), GetPlayerPed('1') == ped, DoesEntityExist('x'))
            TriggerClientEvent('sp-s:bonjour', source)
        end)
        AddEventHandler('playerDropped', function() print('dropped', GetPlayerPed(source)) end)
        "#,
    );
    let fake = Rc::new(Fake::default());
    b.sync = Some(fake.clone());
    let seen_set = Arc::new(Mutex::new(Vec::new()));
    let v = seen_set.clone();
    let outbox = Arc::new(Mutex::new(Vec::new()));
    let o = outbox.clone();
    let catalog = b.catalog();
    b.launch_envelope(catalog.clone(), catalog, move |inside| Box::new(Spy { inside, seen_set: v, outbox: o }));
    let text = b.text();
    assert!(text.contains("[sp-s/server] joining\t16777217\ttrue\t1.0 2.0 3.5\t90.0\t1"), "{text}");
    assert!(text.contains("[sp-s/server] inconnu\tfalse\t0.0\t-1\t0\ttrue\tfalse"), "{text}");
    // L'accueil de son personnage arrive au client juste après son admission, avant ses ressources et tout événement.
    {
        let seen_set = seen_set.lock().unwrap();
        assert_eq!(seen_set[..3], ["accueil", "session", "entite [1, 1]"], "{seen_set:?}");
        let bonjour = seen_set.iter().position(|n| n == "evenement sp-s:bonjour").expect("l'événement");
        assert!(bonjour > 2);
    }
    assert_eq!(fake.calls.borrow()[0], "arrivee 1 0");

    // Les messages de la synchronisation partent au battement, dans leur ordre ; ceux d'un joueur absent sont laissés.
    fake.to_send.borrow_mut().extend([(1, Arc::from([3u8, 3])), (7, Arc::from([4u8])), (1, Arc::from([5u8]))]);
    b.round();
    b.rounds(2);
    {
        let seen_set = seen_set.lock().unwrap();
        assert_eq!(seen_set[seen_set.len() - 2..], ["entite [3, 3]", "entite [5]"]);
    }
    assert!(!b.text().contains("not sent"));

    // Un message d'entité du joueur (son `PedModel`) va à la synchronisation, jamais aux scripts.
    outbox.lock().unwrap().push(Message::Entity { payload: Arc::from([1u8, 6, 9]) });
    b.rounds(3);
    assert!(fake.calls.borrow().contains(&"message 1 [1, 6, 9]".to_owned()), "{:?}", fake.calls.borrow());

    // La reprise après une coupure, puis le départ : playerDropped lit encore le personnage, retiré ensuite.
    b.resume(1, 500);
    b.round();
    assert!(fake.calls.borrow().contains(&"reprise 1".to_owned()));
    b.client = None;
    b.rounds(2);
    assert!(b.text().contains("[sp-s/server] dropped\t16777217"));
    let calls = fake.calls.borrow();
    assert_eq!(calls[calls.len() - 2..], ["personnage 1", "depart 1"]);
}

/// Sans synchronisation branchée : les fonctions répondent sans erreur.
#[test]
fn without_sync() {
    let mut b = Bench::new();
    b.simple(
        "sp-s",
        "",
        r#"
        AddEventHandler('playerJoining', function()
            local ped = GetPlayerPed(source)
            print('seul', ped, DoesEntityExist(ped), GetEntityCoords(ped) == vector3(0, 0, 0), GetEntityHeading(ped),
                NetworkGetEntityOwner(ped))
        end)
        "#,
    );
    b.launch();
    let text = b.text();
    assert!(text.contains("[sp-s/server] seul\t0\tfalse\ttrue\t0"), "{text}");
    assert!(text.contains("\t-1"), "{text}");
}
