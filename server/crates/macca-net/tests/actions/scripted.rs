//! Une entité créée par le script d'un joueur, entre deux programmes réseau et un vrai serveur : la ressource du serveur la voit et peut la refuser, le voisin
//! la reçoit et la suit, puis la reprend quand son créateur part.
use super::*;
use macca_link::table::SCRIPT_FIRST;
use macca_sync::refusals;

const RESOURCE: u32 = 0x5c21_9e07;

fn ask(client: &Client, token: u32, model: u64) {
    let pose = Pose::Ped(PedPose { position: [12.0, 100.0, 30.0], ..PedPose::default() });
    client.game.link.poses().send_entity(&EntityMessage::SpawnScripted { token, kind: pose.kind(), resource: RESOURCE, model, pose }).unwrap();
}

/// Sa pose, dans la première case des scripts, à cette place sur la route.
fn publish(client: &Client, (netid, epoch): (NetId, u32), sequence: u32, x: f32) {
    let clock = road::clock(client);
    let start = Instant::now();
    let (tick, offset_us) = loop {
        if let Some(time) = clock.now() { break time; }
        assert!(start.elapsed() < DELAY, "horloge perdue en route");
        std::thread::sleep(Duration::from_millis(1));
    };
    let header = Header { netid, epoch, sequence, tick: tick as u32, offset_us };
    let pose = Pose::Ped(PedPose { header, position: [x, 100.0, 30.0], gait: Gait::Walk, ..PedPose::default() });
    client.game.link.poses().write_local(SCRIPT_FIRST, &pose).unwrap();
}

fn sees_it_at(client: &Client, slot: u16, x: f32) -> bool {
    let start = Instant::now();
    while start.elapsed() < DELAY {
        let seen = client.game.link.poses().read_remote(slot).ok().and_then(|s| s.latest().map(Pose::position));
        if seen.is_some_and(|p| (p[0] - x).abs() < 0.02) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

/// Un objet n'a pas de pose : sa place, ce qui le porte et son opacité ne voyagent que quand ils changent.
#[test]
#[ignore = "deux programmes réseau et un serveur temporaire"]
fn a_shared_object_is_moved_carried_and_handed_over() {
    use macca_sync::{Attachment, KIND_OBJECT, VehiclePose};
    let d = tempfile::tempdir().unwrap();
    let (server, address, key) = start_with_config(d.path(), "");
    let a = Client::connect(address, &key, &d.path().join("a"));
    let b = Client::connect(address, &key, &d.path().join("b"));
    let mut seq = 0;
    meet(&a, &b, &mut seq);
    let send = |client: &Client, m: EntityMessage| client.game.link.poses().send_entity(&m).unwrap();

    let pose = Pose::Vehicle(VehiclePose { position: [12.0, 100.0, 30.0], ..VehiclePose::default() });
    send(&a, EntityMessage::SpawnScripted { token: 1, kind: KIND_OBJECT, resource: RESOURCE, model: 0x67, pose });
    let EntityMessage::Spawned { token: 1, netid, .. } = a.wait_for("numéro", |m| matches!(m, EntityMessage::Spawned { .. })) else { panic!("mauvais jeton") };
    let about = |m: &EntityMessage| matches!(m, EntityMessage::Create { netid: n, .. } | EntityMessage::ObjectAt { netid: n, .. } | EntityMessage::ObjectOn { netid: n, .. } if *n == netid);
    assert!(matches!(b.wait_for("création chez le voisin", about), EntityMessage::Create { model: 0x67, kind: KIND_OBJECT, .. }));

    let moved = EntityMessage::ObjectAt { netid, alpha: 255, position: [13.0, 100.0, 30.0], rotation: [0, 0, 9000] };
    send(&a, moved);
    assert_eq!(b.wait_for("place", about), moved);
    let carried = EntityMessage::ObjectOn { netid, alpha: 90, on: Attachment { to: a.ped, bone: 0xb35a_ba83, offset: [100, 0, -20], turn: 77 } };
    send(&a, carried);
    assert_eq!(b.wait_for("porteur", about), carried);

    // Le voisin le demande : il l'a, l'autre le rend, et c'est lui qu'on écoute.
    send(&b, EntityMessage::Control { netid });
    assert!(matches!(b.wait_for("confié", |m| matches!(m, EntityMessage::Ownership { .. })), EntityMessage::Ownership { netid: n, .. } if n == netid));
    a.wait_for("rendu", |m| *m == EntityMessage::Release { netid });
    send(&a, moved);
    let put = EntityMessage::ObjectAt { netid, alpha: 255, position: [14.0, 100.0, 30.0], rotation: [0; 3] };
    send(&b, put);
    // Selon ce qui arrive d'abord, sa copie naît à la nouvelle place, ou y va ; jamais à celle que dit encore celui qui ne le tient plus.
    let mut at = 0.0;
    while at != 14.0 {
        at = match a.wait_for("sa copie", about) {
            EntityMessage::Create { pose, .. } => pose.position()[0],
            EntityMessage::ObjectAt { position, .. } => position[0],
            _ => at,
        };
        assert_ne!(at, 13.0);
    }
    send(&b, EntityMessage::Despawn { netid });
    a.wait_for("retrait", |m| *m == EntityMessage::Remove { netid });
    drop(server);
}

#[test]
#[ignore = "deux programmes réseau et un serveur temporaire"]
fn a_scripted_entity_crosses_the_network_and_outlives_its_creator() {
    let d = tempfile::tempdir().unwrap();
    // La ressource refuse la première demande, et elle seule.
    write(&d.path().join("data"), "resources/portier/fxmanifest.lua", b"fx_version 'cerulean'\nserver_script 'sv.lua'\n");
    write(&d.path().join("data"), "resources/portier/sv.lua", br#"
        Seen = 0
        AddEventHandler('entityCreating', function(entity)
            Seen = Seen + 1
            if Seen == 1 then CancelEvent() end
        end)
        AddEventHandler('entityRemoved', function(entity) print('partie') end)
    "#);
    let (server, address, key) = start_with_config(d.path(), "ensure portier\n");
    let a = Client::connect(address, &key, &d.path().join("a"));
    let b = Client::connect(address, &key, &d.path().join("b"));
    let mut seq = 0;
    meet(&a, &b, &mut seq);

    // La première est refusée par la ressource du serveur : son créateur l'apprend, le voisin n'en sait rien.
    ask(&a, 1, 0x65);
    let refused = a.wait_for("refus", |m| matches!(m, EntityMessage::SpawnRefused { .. }));
    assert_eq!(refused, EntityMessage::SpawnRefused { token: 1, reason: refusals::CANCELLED });

    ask(&a, 2, 0x66);
    let EntityMessage::Spawned { token: 2, netid, epoch } = a.wait_for("numéro", |m| matches!(m, EntityMessage::Spawned { .. })) else { panic!("mauvais jeton") };
    let EntityMessage::Create { model: 0x66, owner, slot, .. } = b.wait_for("création chez le voisin", |m| matches!(m, EntityMessage::Create { netid: n, .. } if *n == netid)) else {
        panic!("un autre modèle")
    };
    assert_eq!(b.wait_for("origine", |m| matches!(m, EntityMessage::Scripted { .. })), EntityMessage::Scripted { netid, resource: RESOURCE });
    publish(&a, (netid, epoch), 1, 14.5);
    assert!(sees_it_at(&b, slot, 14.5), "la pose de la case des scripts n'arrive pas");

    // Le créateur s'en va : le voisin la reprend, sous un mandat neuf, et c'est lui qui la publie.
    drop(a);
    let EntityMessage::Ownership { epoch: taken, owner: heir, .. } = b.wait_for("reprise", |m| matches!(m, EntityMessage::Ownership { netid: n, .. } if *n == netid)) else { unreachable!() };
    assert!(taken > epoch && heir != owner && heir != 0);
    publish(&b, (netid, taken), 1, 15.5);

    // Un troisième arrive : il la voit là où le nouveau maître l'a menée.
    let c = Client::connect(address, &key, &d.path().join("c"));
    let start = Instant::now();
    let (owner, slot) = loop {
        seq += 1;
        let _ = (b.sample(seq, 10.0), c.sample(seq, 12.0));
        let created = c.received.recv_timeout(Duration::from_millis(16)).ok().and_then(|(_, m)| match m {
            EntityMessage::Create { netid: n, owner, slot, .. } if n == netid => Some((owner, slot)),
            _ => None,
        });
        if let Some(found) = created { break found; }
        assert!(start.elapsed() < DELAY, "création absente chez le nouveau venu");
    };
    assert_eq!(owner, heir);
    publish(&b, (netid, taken), 2, 16.5);
    assert!(sees_it_at(&c, slot, 16.5));

    // Le script du nouveau maître la supprime : elle part pour tous.
    b.game.link.poses().send_entity(&EntityMessage::Despawn { netid }).unwrap();
    c.wait_for("retrait", |m| matches!(m, EntityMessage::Remove { netid: n } if *n == netid));
    drop(server);
}
