//! Un créateur, son passager sous délai et pertes, et un observateur indépendant.
use super::*;
use macca_link::table::LOCAL_VEHICLE;
use macca_sync::{KIND_VEHICLE, VehiclePose};

fn seat(client: &Client, vehicle: NetId, seat: i8) {
    client.game.link.poses().send_entity(&EntityMessage::Drive {
        vehicle, model: 0, seat, pose: Pose::Vehicle(VehiclePose::default()),
    }).unwrap();
}

fn drive(client: &Client, pose: &mut VehiclePose, x: f32) {
    let start = Instant::now();
    let (tick, offset) = loop {
        if let Some(clock) = client.game.layer.get().unwrap().server_clock()
            && let Some(time) = clock.now() { break time; }
        assert!(start.elapsed() < DELAY, "horloge indisponible {:?} {:?}", client.ped, client.game.lines.all());
        std::thread::sleep(Duration::from_millis(2));
    };
    pose.header.tick = tick as u32;
    pose.header.offset_us = offset;
    pose.header.sequence += 1;
    pose.position[0] = x;
    client.game.link.poses().write_local(LOCAL_VEHICLE, &Pose::Vehicle(*pose)).unwrap();
}

struct Witness<'a> {
    client: &'a Client,
    car: NetId,
    slot: Option<u16>,
    driver: Option<NetId>,
    passenger: Option<NetId>,
    creator_gone: bool,
    retired: bool,
}

impl Witness<'_> {
    fn read(&mut self, creator: NetId) {
        for (_, m) in self.client.received.try_iter() {
            match m {
                EntityMessage::Create { netid, slot, kind: KIND_VEHICLE, .. } => {
                    assert_eq!(netid, self.car, "création en double");
                    assert!(self.slot.replace(slot).is_none(), "seconde annonce du véhicule");
                }
                EntityMessage::Remove { netid } if netid == creator => self.creator_gone = true,
                EntityMessage::Remove { netid } if netid == self.car => {
                    assert!(!self.retired, "double retrait");
                    self.retired = true;
                }
                EntityMessage::Seat { ped, vehicle, seat } => {
                    if self.driver == Some(ped) { self.driver = None; }
                    if self.passenger == Some(ped) { self.passenger = None; }
                    if vehicle == self.car && seat == -1 {
                        assert!(self.driver.replace(ped).is_none(), "deux conducteurs annoncés");
                    }
                    if vehicle == self.car && seat == 0 {
                        assert!(self.passenger.replace(ped).is_none(), "deux passagers à la place zéro");
                    }
                }
                _ => {}
            }
        }
    }

    fn wait(&mut self, creator: NetId, label: &str, done: impl Fn(&Self) -> bool) {
        let start = Instant::now();
        loop {
            self.read(creator);
            if done(self) { return; }
            assert!(!self.retired && start.elapsed() < DELAY, "{label}, case {:?}, conducteur {:?}, passager {:?}, retrait {}",
                self.slot, self.driver, self.passenger, self.retired);
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn position(&self) -> Option<VehiclePose> {
        let sample = self.client.game.link.poses().read_remote(self.slot?).ok()?;
        let Pose::Vehicle(p) = sample.latest()? else { return None };
        assert_eq!(p.header.netid, self.car);
        Some(*p)
    }
}

#[test]
#[ignore = "négociation QUIC sans voisin et relance de la première demande"]
fn a_solo_driver_can_retry_and_change_car_before_the_reply() {
    let d = tempfile::tempdir().unwrap();
    let (_server, address, key) = start(d.path());
    let a = Client::connect(address, &key, &d.path().join("a"));
    // Sans voisin, seul le lot vide permet de passer à la demande numérotée.
    let mut samples = 0;
    let start = Instant::now();
    while samples < 12 {
        if a.sample(samples + 1, 10.0).is_some() { samples += 1; }
        assert!(start.elapsed() < DELAY);
        std::thread::sleep(Duration::from_millis(20));
    }
    let ask = |token| {
        let pose = VehiclePose { position: [10.0, 100.0, 30.0], ..VehiclePose::default() };
        a.game.link.poses().send_entity(&EntityMessage::DriveNew { token, model: 0x1122_3344, pose }).unwrap();
    };
    let receipt = |n| {
        let message = a.wait_for("volant en solo", |m| matches!(m, EntityMessage::DrivingNew { token, .. } if *token == n));
        let EntityMessage::DrivingNew { vehicle, epoch, .. } = message else { unreachable!() };
        (vehicle, epoch)
    };
    ask(1);
    let first = receipt(1);
    ask(1);
    assert_eq!(receipt(1), first);
    ask(2);
    ask(3);
    let third = receipt(3);
    assert_ne!(first.0, third.0);
    ask(2);
    ask(3);
    assert_eq!(receipt(3), third);
    seat(&a, first.0, -1);
    let resumed = a.wait_for("retour à la première voiture", |m| matches!(m, EntityMessage::Driving { vehicle, .. } if *vehicle == first.0));
    assert!(matches!(resumed, EntityMessage::Driving { epoch, .. } if epoch > first.1));
}

#[test]
#[ignore = "le témoin perd le datagramme de stationnement sans perdre la session"]
fn a_lost_last_pose_does_not_leave_the_parked_vehicle_moving() {
    let d = tempfile::tempdir().unwrap();
    let (_server, address, key) = start(d.path());
    let profile = Profile::half(Duration::from_millis(60), Duration::from_millis(100), 0.0, 0.0);
    let relay = Relay::launch(address, profile, profile, 34).unwrap();
    let a = Client::connect(address, &key, &d.path().join("a"));
    let b = Client::connect(relay.address(), &key, &d.path().join("b"));
    let c = Client::connect(address, &key, &d.path().join("c"));
    let mut seq = 0;
    meet(&a, &b, &mut seq);
    meet(&a, &c, &mut seq);
    let mut pose = VehiclePose { position: [10.0, 100.0, 30.0], ..VehiclePose::default() };
    a.game.link.poses().send_entity(&EntityMessage::DriveNew { token: 52, model: 0x1122_3344, pose }).unwrap();
    let m = a.wait_for("mandat", |m| matches!(m, EntityMessage::DrivingNew { token: 52, .. }));
    let EntityMessage::DrivingNew { vehicle: car, epoch, .. } = m else { unreachable!() };
    pose.header.netid = car;
    pose.header.epoch = epoch;
    let witness = |client| Witness { client, car, slot: None, driver: None, passenger: None, creator_gone: false, retired: false };
    let (mut delayed, mut direct) = (witness(&b), witness(&c));
    for viewer in [&mut delayed, &mut direct] {
        viewer.wait(a.ped, "conducteur", |v| v.slot.is_some() && v.driver == Some(a.ped));
    }
    pose.velocity[0] = 8333;
    pose.flags = macca_sync::vehicle_flags::CONTROLS;
    pose.throttle = 200;
    for k in 1..=10 {
        std::thread::sleep(Duration::from_millis(16));
        drive(&a, &mut pose, 10.0 + 1.333 * k as f32);
    }
    for viewer in [&mut delayed, &mut direct] {
        viewer.wait(a.ped, "dernière position en mouvement", |v| v.position().is_some_and(|p| p.header == pose.header));
    }
    relay.cut(true);
    seat(&a, NetId::NONE, -3);
    direct.wait(a.ped, "stationnement chez C", |v| v.driver.is_none() && v.position().is_some_and(|p| p.header.epoch > epoch));
    let stationary = direct.position().unwrap();
    assert_eq!((stationary.velocity, stationary.throttle, stationary.header.sequence), ([0; 3], 0, 0));
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(delayed.position(), Some(pose));
    let start = Instant::now();
    relay.cut(false);
    delayed.wait(a.ped, "sortie du conducteur chez B", |v| v.driver.is_none());
    while delayed.position() != Some(stationary) && start.elapsed() < Duration::from_secs(2) {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(relay.counters().cuts > 0);
    assert_eq!(delayed.position(), Some(stationary), "ancienne vitesse conservée malgré la sortie");
    let elapsed = start.elapsed().as_millis();
    seat(&a, car, -1);
    let m = a.wait_for("nouveau mandat", |m| matches!(m, EntityMessage::Driving { vehicle, .. } if *vehicle == car));
    let EntityMessage::Driving { epoch: next, .. } = m else { unreachable!() };
    assert!(next > stationary.header.epoch);
    pose.header.epoch = next;
    for _ in 0..8 {
        drive(&a, &mut pose, 25.0);
        std::thread::sleep(Duration::from_millis(16));
    }
    delayed.wait(a.ped, "retour du conducteur", |v| v.driver == Some(a.ped) && v.position().is_some_and(|p| p.header.epoch == next));
    assert_eq!(delayed.position().unwrap().velocity, pose.velocity);
    println!("Stationnement après coupure, B et C identiques en {elapsed} ms, reprise au mandat {next}, {:?}", relay.counters());
}

#[test]
#[ignore = "trois clients, position du véhicule retardée au retour du passager"]
fn the_witness_sees_one_exit_when_the_car_pose_catches_up_after_respawn() {
    let d = tempfile::tempdir().unwrap();
    let (_server, address, key) = start(d.path());
    let profile = Profile::half(Duration::from_millis(300), Duration::from_millis(500), 0.03, 0.10);
    let relay = Relay::launch(address, profile, profile, 198).unwrap();
    let a = Client::connect(address, &key, &d.path().join("a"));
    let b = Client::connect(address, &key, &d.path().join("b"));
    let mut seq = 0;
    let (slot, _) = meet(&a, &b, &mut seq);
    let c = Client::connect(relay.address(), &key, &d.path().join("c"));
    meet(&b, &c, &mut seq);
    let mut pose = VehiclePose { position: [10.0, 100.0, 30.0], ..VehiclePose::default() };
    a.game.link.poses().send_entity(&EntityMessage::DriveNew { token: 1, model: 0x1122_3344, pose }).unwrap();
    let m = a.wait_for("mandat", |m| matches!(m, EntityMessage::DrivingNew { token: 1, .. }));
    let EntityMessage::DrivingNew { vehicle: car, epoch, .. } = m else { unreachable!() };
    pose.header.netid = car;
    pose.header.epoch = epoch;
    b.wait_for("voiture", |m| matches!(m, EntityMessage::Create { netid, .. } if *netid == car));
    let on = EntityMessage::Seat { ped: b.ped, vehicle: car, seat: 0 };
    let off = EntityMessage::Seat { ped: b.ped, vehicle: NetId::NONE, seat: -3 };
    seat(&b, car, 0);
    a.wait_for("place de B", |m| m == &on);
    c.wait_for("place de B à travers le relais", |m| m == &on);
    drive(&a, &mut pose, 10.0);
    life::change(&b, &a, slot, &mut seq, 10.0, Gait::Dead);
    std::thread::sleep(Duration::from_millis(500));
    life::change(&b, &a, slot, &mut seq, 70.0, Gait::Walk);
    assert!(!a.received.try_iter().any(|(_, m)| m == off), "sortie prématurée");
    let fresh = Instant::now();
    for _ in 0..5 {
        drive(&a, &mut pose, 10.0);
        std::thread::sleep(Duration::from_millis(16));
    }
    a.wait_for("sortie après actualisation de la voiture", |m| m == &off);
    // Une vraie entrée après rapprochement clôt la lecture sur la même voie fiable.
    life::change(&b, &a, slot, &mut seq, 11.0, Gait::Walk);
    seat(&b, car, 0);
    a.wait_for("nouvelle place de B", |m| m == &on);
    let mut exit = None;
    loop {
        let (at, message) = c.received.recv_timeout(DELAY.saturating_sub(fresh.elapsed())).expect("retour de B");
        if message == on { break; }
        if message == off {
            assert!(at >= fresh && exit.replace(at - fresh).is_none(), "sortie prématurée ou en double");
        }
    }
    let elapsed = exit.expect("sortie absente chez le témoin").as_millis();
    println!("Retour de B à 60 m, une sortie chez C en {elapsed} ms après la nouvelle pose, retour à bord, {:?}", relay.counters());
}

#[test]
#[ignore = "trois liaisons QUIC, reprise du volant et départ du créateur"]
fn one_car_survives_its_creator_until_the_passenger_finishes_driving() {
    transfer(60, 100, 241);
    transfer(300, 500, 73);
}

fn transfer(min: u64, max: u64, seed: u64) {
    let d = tempfile::tempdir().unwrap();
    let (_server, address, key) = start(d.path());
    let profile = Profile::half(Duration::from_millis(min), Duration::from_millis(max), 0.03, 0.10);
    let relay = Relay::launch(address, profile, profile, seed).unwrap();
    let mut a = Client::connect(address, &key, &d.path().join("a"));
    let b = Client::connect(relay.address(), &key, &d.path().join("b"));
    let mut seq = 0;
    meet(&a, &b, &mut seq);
    let c = Client::connect(address, &key, &d.path().join("c"));
    meet(&a, &c, &mut seq);
    b.sample(seq + 1, 12.0);
    let mut pose = VehiclePose { position: [10.0, 100.0, 30.0], ..VehiclePose::default() };
    let ask = EntityMessage::DriveNew { token: 42, model: 0x1122_3344, pose };
    let create = || {
        a.game.link.poses().send_entity(&ask).unwrap();
        let m = a.wait_for("mandat numéroté", |m| matches!(m, EntityMessage::DrivingNew { .. }));
        let EntityMessage::DrivingNew { token: 42, vehicle, epoch } = m else { panic!("{m:?}") };
        (vehicle, epoch)
    };
    let (car, epoch) = create();
    assert_eq!(create(), (car, epoch));
    pose.header.netid = car;
    pose.header.epoch = epoch;
    let mut observer = Witness { client: &c, car, slot: None, driver: None, passenger: None, creator_gone: false, retired: false };
    observer.wait(a.ped, "création et conducteur", |o| o.slot.is_some() && o.driver == Some(a.ped));
    b.wait_for("voiture", |m| matches!(m, EntityMessage::Create { netid, .. } if *netid == car));
    seat(&b, car, 0);
    observer.wait(a.ped, "passager", |o| o.passenger == Some(b.ped) && o.driver == Some(a.ped));
    seat(&b, car, -1);
    std::thread::sleep(Duration::from_millis(2 * max + 50));
    observer.read(a.ped);
    assert_eq!((observer.driver, observer.passenger), (Some(a.ped), Some(b.ped)));
    let release = Instant::now();
    seat(&a, NetId::NONE, -3);
    let m = b.wait_for("nouveau mandat", |m| matches!(m, EntityMessage::Driving { vehicle, .. } if *vehicle == car));
    let EntityMessage::Driving { epoch: next, .. } = m else { unreachable!() };
    let confirmed = release.elapsed().as_millis();
    assert!(next > epoch);
    observer.wait(a.ped, "reprise", |o| o.driver == Some(b.ped) && o.passenger.is_none());
    let mut second = pose;
    second.header.epoch = next;
    for i in 0..24 {
        drive(&b, &mut second, 11.0);
        // Un retardataire du premier conducteur ne doit jamais se substituer à la nouvelle pose.
        drive(&a, &mut pose, 51.0);
        if let Some(p) = observer.position() {
            assert!(p.position[0] <= 11.1);
        }
        std::thread::sleep(Duration::from_millis(16));
        if i > 8 && observer.position().is_some_and(|p| p.position[0] == 11.0) { break; }
    }
    observer.wait(a.ped, "mouvement de B", |o| o.position().is_some_and(|p| p.header.epoch == next && p.position[0] == 11.0));
    let moved = release.elapsed().as_millis();
    a.game.stop();
    a.game.link.stop(Duration::from_secs(2));
    observer.wait(a.ped, "départ de A", |o| o.creator_gone);
    assert!(!observer.retired);
    for _ in 0..15 {
        drive(&b, &mut second, 12.0);
        std::thread::sleep(Duration::from_millis(16));
    }
    observer.wait(a.ped, "le véhicule survit", |o| o.position().is_some_and(|p| p.header.epoch == next && p.position[0] == 12.0));
    seat(&b, NetId::NONE, -3);
    observer.wait(a.ped, "dernière sortie", |o| o.retired);
    std::thread::sleep(Duration::from_millis(150));
    observer.read(a.ped);
    println!("Transfert {car:?}, mandat {epoch} vers {next}, 1 création, départ du créateur, 1 retrait, RTT {min}-{max} ms, confirmation en {confirmed} ms, mouvement contrôlé à {moved} ms, {:?}", relay.counters());
}

#[test]
#[ignore = "voiture de circulation, conducteur remplacé, passager conservé et retrait différé"]
fn a_late_population_seat_cannot_put_a_second_driver_in_the_car() {
    let d = tempfile::tempdir().unwrap();
    let (_server, address, key) = start(d.path());
    let profile = Profile::half(Duration::from_millis(300), Duration::from_millis(500), 0.03, 0.10);
    let relay = Relay::launch(address, profile, profile, 41).unwrap();
    let a = Client::connect(address, &key, &d.path().join("a"));
    let b = Client::connect(relay.address(), &key, &d.path().join("b"));
    let mut seq = 0;
    meet(&a, &b, &mut seq);
    let c = Client::connect(address, &key, &d.path().join("c"));
    meet(&a, &c, &mut seq);
    let send = |m| a.game.link.poses().send_entity(&m).unwrap();
    let spawn = |token, pose: Pose| {
        send(EntityMessage::Spawn { token, model: 0x3355 + u64::from(token), kind: pose.kind(), pose });
        let m = a.wait_for("création de circulation", |m| matches!(m, EntityMessage::Spawned { token: t, .. } if *t == token));
        let EntityMessage::Spawned { netid, .. } = m else { unreachable!() };
        netid
    };
    let position = [11.0, 100.0, 30.0];
    let car = spawn(1, Pose::Vehicle(VehiclePose { position, ..VehiclePose::default() }));
    let npc = Pose::Ped(PedPose { position, ..PedPose::default() });
    let (driver, passenger) = (spawn(2, npc), spawn(3, npc));
    let seat_npc = |ped, seat| send(EntityMessage::Seat { ped, vehicle: car, seat });
    seat_npc(driver, -1);
    seat_npc(passenger, 0);
    let mut observer = Witness { client: &c, car, slot: None, driver: None, passenger: None, creator_gone: false, retired: false };
    observer.wait(a.ped, "deux passants", |o| o.slot.is_some() && o.driver == Some(driver) && o.passenger == Some(passenger));
    b.wait_for("voiture de circulation", |m| matches!(m, EntityMessage::Create { netid, .. } if *netid == car));
    seat(&b, car, -1);
    let m = b.wait_for("volant de la voiture de circulation", |m| matches!(m, EntityMessage::Driving { vehicle, .. } if *vehicle == car));
    let EntityMessage::Driving { epoch, .. } = m else { unreachable!() };
    assert!(epoch > 1);
    observer.wait(a.ped, "passager conservé", |o| o.driver == Some(b.ped) && o.passenger == Some(passenger));
    // Le propriétaire initial annonce son ancien conducteur puis demande le retrait de la voiture.
    // Une annonce différente du passager sert de témoin de progression sur la même voie fiable.
    seat_npc(driver, -1);
    send(EntityMessage::Despawn { netid: car });
    seat_npc(passenger, -3);
    observer.wait(a.ped, "sortie du passager", |o| o.passenger.is_none());
    assert_eq!(observer.driver, Some(b.ped));
    assert!(!observer.retired);
    let mut pose = VehiclePose { position, header: Header { netid: car, epoch, ..Header::default() }, ..VehiclePose::default() };
    for _ in 0..12 {
        drive(&b, &mut pose, 13.0);
        std::thread::sleep(Duration::from_millis(20));
    }
    observer.wait(a.ped, "circulation sous mandat de B", |o| o.position().is_some_and(|p| p.header.epoch == epoch && p.position[0] == 13.0));
    seat(&b, NetId::NONE, -3);
    observer.wait(a.ped, "retrait différé", |o| o.retired);
    println!("Circulation {car:?}, mandat {epoch}, 1 conducteur, passager conservé, retrait différé, {:?}", relay.counters());
}
