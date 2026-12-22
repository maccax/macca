//! Les entités que les scripts montrent à tous. Côté joueur : la demande, la réponse du serveur, qui les simule, leur départ. Côté serveur : les événements,
//! le refus d'une ressource, ce que les scripts en lisent et en règlent.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use super::Bench;
use crate::Sharing;
use crate::sync::{EntityKind, EntityState, EntitySync, ScriptedEntity};
use crate::transport::{ClientEndpoint, Message, Origin, Target, Transport};

/// Un personnage pour ce joueur seulement, puis un pour tous.
const TWO: &str = r#"
    Net = 0
    CreateThread(function()
        Own = CreatePed(4, `player_story000_00`, 1.0, 2.0, 3.0, 90.0, false, true)
        All = CreatePed(4, `player_story000_00`, vector3(1.0, 2.0, 3.0), 90.0, true, true)
        print('fini', Own ~= 0, All ~= 0)
    end)
"#;

fn answer(b: &Bench, a: Sharing) {
    *b.host.answer.lock().unwrap() = Some(a);
}

#[test]
fn a_networked_entity_waits_for_the_server_and_a_local_one_asks_nothing() {
    let mut b = Bench::new();
    b.simple("sp-a", TWO, "");
    answer(&b, Sharing::Pending);
    b.launch_client_alone();
    b.rounds(8);
    let asked = b.host.asked_shares.lock().unwrap().clone();
    assert_eq!(asked.len(), 1, "celle qui est pour tous");
    assert_eq!(asked[0].1, crate::hash::joaat(b"sp-a"));
    assert!(!b.text().contains("fini"), "le numéro réseau n'est pas encore connu");
    answer(&b, Sharing::Shared);
    b.rounds(2);
    assert!(b.text().contains("[sp-a] fini\ttrue\ttrue"), "{}", b.text());
    // Un serveur qui ne sait pas partager : elle reste, pour ce joueur.
    answer(&b, Sharing::Local);
    b.client_side::<()>("sp-a", "CreateThread(function() print('seule', CreateVehicle(`216cstreamer`, 1.0, 2.0, 3.0, 0.0, true, false) ~= 0) end)");
    b.rounds(5);
    assert!(b.text().contains("[sp-a] seule\ttrue"));
    assert_eq!(b.host.asked_shares.lock().unwrap().len(), 2);
}

#[test]
fn a_refused_entity_is_deleted_and_the_console_says_why() {
    let mut b = Bench::new();
    b.simple("sp-a", TWO, "");
    answer(&b, Sharing::Refused("the server is full".to_owned()));
    b.launch_client_alone();
    b.rounds(8);
    let text = b.text();
    assert!(text.contains("[sp-a] fini\ttrue\tfalse"), "{text}");
    assert!(text.contains("CreatePed: the server is full"), "{text}");
}

#[test]
fn scripts_know_who_simulates_an_entity_and_can_ask_for_it() {
    let mut b = Bench::new();
    b.simple("sp-a", TWO, "");
    answer(&b, Sharing::Shared);
    b.launch_client_alone();
    b.rounds(8);
    let shared = b.host.asked_shares.lock().unwrap()[0].0;
    b.host.share_entities(&[(77, shared)]);
    let read = r#"
        local function all(e) return NetworkGetEntityIsNetworked(e), NetworkHasControlOfEntity(e), NetworkGetEntityOwner(e), GetEntityScript(e) end
        local a, b, c, d = all(All)
        local e, f, g, h = all(Own)
        return a, b, c, d, e, f, g, h
    "#;
    type Read = (bool, bool, i64, Option<String>, bool, bool, i64, Option<String>);
    let me: i64 = b.client_side("sp-a", "return PlayerId()");
    assert_eq!(b.client_side::<Read>("sp-a", read), (true, true, me, Some("sp-a".to_owned()), false, true, me, None));
    // Elle est maintenant au joueur 5, présent ici ; demandée, pas encore à moi.
    b.host.show_players(&[(5, [0xb0b, 1])]);
    *b.host.owners.lock().unwrap() = vec![(shared, 5)];
    assert_eq!(b.client_side::<(bool, i64)>("sp-a", "return NetworkHasControlOfEntity(All), NetworkGetEntityOwner(All)"), (false, 5));
    assert!(!b.client_side::<bool>("sp-a", "return NetworkRequestControlOfEntity(All)"));
    assert_eq!(*b.host.asked_controls.lock().unwrap(), [shared]);
    // À personne, puis à moi : plus rien à demander.
    *b.host.owners.lock().unwrap() = vec![(shared, 0)];
    assert_eq!(b.client_side::<i64>("sp-a", "return NetworkGetEntityOwner(All)"), -1);
    b.host.owners.lock().unwrap().clear();
    assert!(b.client_side::<bool>("sp-a", "return NetworkRequestControlOfEntity(All)"));
    assert_eq!(b.host.asked_controls.lock().unwrap().len(), 1);
    // Une entité qui n'existe pas n'est à personne.
    assert_eq!(b.client_side::<(bool, bool, i64)>("sp-a", "return NetworkGetEntityIsNetworked(987654), NetworkRequestControlOfEntity(987654), NetworkGetEntityOwner(987654)"), (false, false, -1));
    // Une entité déjà créée se partage aussi.
    b.client_side::<()>("sp-a", "NetworkRegisterEntityAsNetworked(Own)");
    assert_eq!(b.host.asked_shares.lock().unwrap().len(), 2);
}

#[test]
fn shared_entities_leave_with_their_resource_and_the_others_stay() {
    for mine in [true, false] {
        let mut b = Bench::new();
        b.simple("sp-a", TWO, "");
        answer(&b, Sharing::Shared);
        b.launch_client_alone();
        b.rounds(8);
        let shared = b.host.asked_shares.lock().unwrap()[0].0;
        b.host.share_entities(&[(77, shared)]);
        if !mine {
            *b.host.owners.lock().unwrap() = vec![(shared, 5)];
        }
        b.command("stop sp-a");
        b.rounds(2);
        assert_eq!(*b.host.deleted.lock().unwrap(), if mine { vec![77] } else { vec![] }, "à un autre joueur maintenant : elle reste");
    }
}

/// Les entités des scripts au serveur : le message `[77, n]` d'un joueur demande l'entité `n`.
#[derive(Default)]
struct World {
    calls: RefCell<Vec<String>>,
    gone: RefCell<Vec<i64>>,
    /// Refusées d'emblée par le monde (son plafond, son verrou).
    closed: RefCell<bool>,
    alive: RefCell<Vec<i64>>,
}

const RESOURCE: &str = "sp-a";

impl EntitySync for World {
    fn arrival(&self, player: u32, _: u32) -> Option<Arc<[u8]>> {
        Some(Arc::from([1u8, player as u8]))
    }
    fn departure(&self, _: u32) {}
    fn messages(&self) -> Vec<(u32, Arc<[u8]>)> {
        Vec::new()
    }
    fn ped(&self, _: u32) -> Option<i64> {
        None
    }
    fn entity(&self, id: i64) -> Option<EntityState> {
        self.alive.borrow().contains(&id).then_some(EntityState { owner: 4, ..EntityState::default() })
    }
    fn entities(&self) -> Vec<(i64, EntityKind)> {
        self.alive.borrow().iter().map(|&id| (id, EntityKind::Ped)).collect()
    }
    fn create_vehicle(&self, _: u64, _: [f32; 3], _: f32) -> Option<i64> {
        self.alive.borrow_mut().push(500);
        Some(500)
    }
    fn creating(&self, player: u32, payload: &[u8]) -> Option<i64> {
        let &[77, n] = payload else { return None };
        self.calls.borrow_mut().push(format!("demande {player} {n}"));
        if *self.closed.borrow() {
            return Some(0);
        }
        self.alive.borrow_mut().push(i64::from(n));
        Some(i64::from(n))
    }
    fn settle(&self, id: i64, accepted: bool) -> bool {
        self.calls.borrow_mut().push(format!("réponse {id} {accepted}"));
        if !accepted {
            self.alive.borrow_mut().retain(|&e| e != id);
        }
        accepted
    }
    fn removed(&self) -> Vec<i64> {
        std::mem::take(&mut *self.gone.borrow_mut())
    }
    fn scripted(&self, id: i64) -> Option<ScriptedEntity> {
        (id == 9 && self.alive.borrow().contains(&9)).then(|| ScriptedEntity { creator: 1, resource: crate::hash::joaat(RESOURCE.as_bytes()), orphan: 2 })
    }
    fn attached_to(&self, id: i64) -> Option<i64> {
        (id == 9).then_some(12)
    }
    fn set_orphan(&self, id: i64, mode: i64) -> bool {
        self.calls.borrow_mut().push(format!("abandon {id} {mode}"));
        id == 9
    }
    fn set_lockdown(&self, instance: u32, mode: &str) -> bool {
        self.calls.borrow_mut().push(format!("verrou {instance} {mode}"));
        ["inactive", "relaxed", "strict"].contains(&mode)
    }
}

struct Voice {
    inside: ClientEndpoint,
    outbox: Arc<Mutex<Vec<Message>>>,
}

impl Transport for Voice {
    fn send(&mut self, target: Target, message: Message) -> Result<(), String> {
        self.inside.send(target, message)
    }
    fn receive(&mut self) -> Option<(Origin, Message)> {
        for m in std::mem::take(&mut *self.outbox.lock().unwrap()) {
            let _ = self.inside.send(Target::Server, m);
        }
        self.inside.receive()
    }
}

fn served(code: &str) -> (Bench, Rc<World>, impl Fn(&Bench, u8)) {
    let mut b = Bench::new();
    b.simple(RESOURCE, "N = 0", code);
    let world = Rc::new(World::default());
    b.sync = Some(world.clone());
    let outbox = Arc::new(Mutex::new(Vec::new()));
    let (o, catalog) = (outbox.clone(), b.catalog());
    b.launch_envelope(catalog.clone(), catalog, move |inside| Box::new(Voice { inside, outbox: o }));
    b.lines();
    let ask = move |b: &Bench, n: u8| {
        outbox.lock().unwrap().push(Message::Entity { payload: Arc::from([77u8, n]) });
        b.rounds(3);
    };
    (b, world, ask)
}

#[test]
fn a_server_resource_sees_an_entity_before_it_exists_and_can_refuse_it() {
    let (b, world, ask) = served(r#"
        AddEventHandler('entityCreating', function(entity) print('va naître', entity, DoesEntityExist(entity)) if entity == 8 then CancelEvent() end end)
        AddEventHandler('entityCreated', function(entity) print('née', entity, DoesEntityExist(entity)) end)
        AddEventHandler('entityRemoved', function(entity) print('partie', entity) end)
    "#);
    ask(&b, 7);
    ask(&b, 8);
    assert_eq!(b.lines(), ["[sp-a/server] va naître\t7\ttrue", "[sp-a/server] née\t7\ttrue", "[sp-a/server] va naître\t8\ttrue"]);
    assert_eq!(*world.calls.borrow(), ["demande 1 7", "réponse 7 true", "demande 1 8", "réponse 8 false"]);
    // Refusée par le monde lui-même : aucune ressource n'en entend parler.
    *world.closed.borrow_mut() = true;
    ask(&b, 6);
    assert!(b.lines().is_empty());
    assert_eq!(world.calls.borrow().last().unwrap(), "demande 1 6");
    world.gone.borrow_mut().push(7);
    b.rounds(2);
    assert_eq!(b.lines(), ["[sp-a/server] partie\t7"], "une fois");
}

#[test]
fn an_entity_of_the_server_is_told_once_it_can_be_used() {
    let (b, _world, _) = served(r#"
        AddEventHandler('serverEntityCreated', function(entity) print('née', entity, entity == Car, DoesEntityExist(entity), GetEntityScript(entity)) end)
        AddEventHandler('entityCreated', function(entity) print('jamais', entity) end)
    "#);
    b.server_side::<()>("sp-a", "Car = CreateVehicle(`216cstreamer`, 1.0, 2.0, 3.0, 0.0)");
    b.rounds(2);
    assert_eq!(b.lines(), ["[sp-a/server] née\t500\ttrue\ttrue\tsp-a"]);
}

#[test]
fn server_scripts_read_and_set_what_an_entity_becomes() {
    let (b, world, ask) = served("");
    ask(&b, 9);
    ask(&b, 7);
    let read: (Option<String>, i64, i64, i64, i64) = b.server_side("sp-a", "return GetEntityScript(9), NetworkGetFirstEntityOwner(9), NetworkGetEntityOwner(9), GetEntityOrphanMode(9), GetEntityPopulationType(9)");
    assert_eq!(read, (Some("sp-a".to_owned()), 1, 4, 2, 7), "créée par le 1, simulée par le 4");
    let read: (Option<String>, i64, i64, i64) = b.server_side("sp-a", "return GetEntityScript(7), NetworkGetFirstEntityOwner(7), GetEntityOrphanMode(7), GetEntityPopulationType(7)");
    assert_eq!(read, (None, 4, 0, 5), "une de la population");
    assert_eq!(b.server_side::<(i64, i64)>("sp-a", "return NetworkGetFirstEntityOwner(12), GetEntityPopulationType(12)"), (-1, 0));
    assert_eq!(b.server_side::<(i64, i64)>("sp-a", "return GetEntityAttachedTo(9), GetEntityAttachedTo(7)"), (12, 0));
    world.calls.borrow_mut().clear();
    b.server_side::<()>("sp-a", r#"
        assert(SetEntityOrphanMode(9, 1) == true and SetEntityOrphanMode(7, 1) == false)
        assert(not pcall(SetEntityOrphanMode, 9, 3) and not pcall(SetEntityOrphanMode, 9))
        SetRoutingBucketEntityLockdownMode(3, 'strict')
        assert(not pcall(SetRoutingBucketEntityLockdownMode, 3, 'fermé') and not pcall(SetRoutingBucketEntityLockdownMode, -1, 'strict'))
    "#);
    assert_eq!(*world.calls.borrow(), ["abandon 9 1", "abandon 7 1", "verrou 3 strict", "verrou 3 fermé"]);
}
