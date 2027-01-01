//! Une voiture garée qu'un joueur bouscule : il la simule le temps qu'elle s'arrête, puis elle se gare là où elle finit, pour tous.

use super::*;
use crate::Orphan;
use macca_sync::{READS_PARTS, VehicleLook, VehicleWear, rules};

/// Un joueur à trois mètres d'une voiture du serveur, un voisin à dix, un autre à soixante.
fn street(settings: Settings) -> (Scene, NetId) {
    let mut s = Scene::new(settings);
    for (player, x) in [(1, 3.0), (2, 10.0), (3, 60.0)] {
        s.reads.insert(player, READS);
        s.arrival(player, 0);
        s.place_at(player, [x, 0.0, 0.0]);
    }
    let car = s.ids.allocate().unwrap();
    s.command(Command::Create { netid: car, kind: KIND_VEHICLE, model: 9, owner: 0, instance: 0, pose: Some(vehicle([0.0; 3])) });
    s.tick_n(20);
    s.take();
    (s, car)
}

fn push(s: &mut Scene, player: u32, vehicle: NetId) {
    s.command(Command::Push { player, vehicle });
}

fn wheel(s: &mut Scene, player: u32, vehicle: NetId) {
    s.command(Command::Drive { player, vehicle, seat: if vehicle.is_none() { -3 } else { -1 }, model: 0, pose: None });
    s.tick_n(20);
}

/// Une voiture du script de ce joueur, qu'il a conduite et laissée là.
fn scripted(s: &mut Scene, player: u32) -> NetId {
    let car = s.ids.allocate().unwrap();
    s.command(Command::SpawnScripted { player, token: 1, netid: car, kind: KIND_VEHICLE, resource: 0xcafe, model: 5, pose: vehicle([1.0, 2.0, 0.0]), orphan: Orphan::Kept });
    s.tick_n(20);
    wheel(s, player, car);
    wheel(s, player, NetId::NONE);
    car
}

fn mandate(s: &Scene, id: NetId) -> (u32, u32) {
    s.m.record(id).map(|f| (f.owner, f.epoch)).unwrap()
}

/// Celui qui la simule la dit là, à cette vitesse.
fn moves(s: &mut Scene, player: u32, car: NetId, sequence: u32, x: f32, cm_s: i16) {
    let header = Header { netid: car, epoch: mandate(s, car).1, sequence, tick: s.tick as u32, offset_us: 0 };
    let pose = VehiclePose { header, position: [x, 0.0, 0.0], velocity: [cm_s, 0, 0], ..VehiclePose::default() };
    s.m.accept(player, Pose::Vehicle(pose), s.h()).unwrap();
}

fn place(s: &Scene, car: NetId) -> f32 {
    s.m.record(car).unwrap().pose.unwrap().position()[0]
}

#[test]
fn it_moves_for_all_then_parks_where_it_ends() {
    let (mut s, car) = street(Settings::default());
    push(&mut s, 1, car);
    assert_eq!(mandate(&s, car), (1, 2));
    assert!(s.take().contains(&(1, EntityMessage::Ownership { netid: car, epoch: 2, owner: 1, effective_tick: s.tick as u32 })));
    s.tick_n(3);
    for (k, x) in [0.4, 0.9, 1.1].into_iter().enumerate() {
        moves(&mut s, 1, car, k as u32 + 1, x, if k == 2 { 0 } else { 300 });
        s.tick_n(6);
        let seen = s.lane.take_sent(2).iter().flat_map(|b| read_any_batch(b).unwrap().1).any(|e| matches!(e, Entry::Full(p) if p.header().netid == car && p.position()[0] == x));
        assert!(seen, "le voisin la voit passer par là");
    }
    assert_eq!(std::mem::take(&mut s.m.handed), [(car, 1)], "les ressources savent qui la tient");
    s.take();
    s.command(Command::Decline { player: 1, netid: car });
    assert_eq!((mandate(&s, car), std::mem::take(&mut s.m.handed)), ((0, 3), vec![(car, 0)]));
    s.tick_n(20);
    let got = s.take();
    assert!(got.iter().any(|(p, m)| *p == 2 && matches!(m, EntityMessage::Parked { vehicle, epoch: 3, position, .. } if *vehicle == car && position[0] == 1.1)));
    assert!(got.iter().any(|(p, m)| *p == 1 && matches!(m, EntityMessage::Create { netid, epoch: 3, pose, .. } if *netid == car && pose.position()[0] == 1.1)), "elle lui revient comme aux autres");
    assert!(!got.iter().any(|(_, m)| matches!(m, EntityMessage::Release { .. } | EntityMessage::Remove { .. })));
    // Et elle se pousse de nouveau.
    push(&mut s, 2, car);
    assert_eq!(mandate(&s, car), (2, 4));
}

#[test]
fn only_someone_beside_a_free_parked_vehicle_may_push_it() {
    let (mut s, car) = street(Settings::default());
    let refused = |s: &mut Scene, player: u32, id: NetId, why: &str| {
        let before = mandate(s, id);
        push(s, player, id);
        assert_eq!(mandate(s, id), before, "{why}");
    };
    refused(&mut s, 3, car, "à soixante mètres");
    refused(&mut s, 9, car, "pas là");
    let ped = s.peds[&2];
    refused(&mut s, 1, ped, "un personnage");
    s.command(Command::Drive { player: 2, vehicle: car, model: 0, seat: -1, pose: None });
    s.tick_n(3);
    refused(&mut s, 1, car, "conduite");
    s.command(Command::Drive { player: 2, vehicle: NetId::NONE, model: 0, seat: -3, pose: None });
    s.tick_n(20);
    s.command(Command::Frozen { player: 2, entity: car, on: true });
    refused(&mut s, 1, car, "figée par un script");
    s.command(Command::Frozen { player: 2, entity: car, on: false });
    push(&mut s, 2, car);
    refused(&mut s, 1, car, "déjà à un autre");
    s.command(Command::Decline { player: 2, netid: car });

    // Un joueur d'une autre instance, un client d'avant, un serveur qui ne le veut pas.
    s.command(Command::Instance { player: 1, instance: 4 });
    s.tick_n(20);
    refused(&mut s, 1, car, "une autre instance");
    let (mut s, car) = street(Settings::default());
    s.reads.insert(1, READS_PARTS);
    s.place_at(1, [3.0, 0.0, 0.0]);
    s.tick_n(2);
    refused(&mut s, 1, car, "un client d'avant");
    let (mut s, car) = street(Settings { push_vehicles: false, ..Settings::default() });
    refused(&mut s, 1, car, "sync_pushVehicles 0");
}

#[test]
fn each_player_is_told_whether_pushing_is_allowed() {
    for (push_vehicles, flags) in [(true, rules::CARJACK | rules::PUSHES), (false, rules::CARJACK)] {
        let mut s = Scene::new(Settings { push_vehicles, ..Settings::default() });
        s.reads.insert(1, READS);
        s.arrival(1, 0);
        s.place_at(1, [0.0; 3]);
        s.tick_n(3);
        assert!(s.take().contains(&(1, EntityMessage::Rules { flags })));
    }
}

/// Celui qui la tient ne dit plus rien, la dit arrêtée sans la rendre, s'éloigne, part ou change d'instance : elle se gare là où elle est.
#[test]
fn a_silent_or_gone_player_never_keeps_it() {
    let hold = || {
        let (mut s, car) = street(Settings::default());
        push(&mut s, 1, car);
        s.tick_n(2);
        moves(&mut s, 1, car, 1, 0.5, 300);
        s.tick_n(2);
        s.take();
        (s, car)
    };
    let hz = HZ as usize;
    let (mut s, car) = hold();
    s.tick_n(2 * hz);
    assert_eq!(mandate(&s, car).0, 1, "deux secondes de silence : une coupure");
    s.tick_n(2 * hz);
    assert_eq!((mandate(&s, car).0, place(&s, car)), (0, 0.5));
    assert!(s.take().contains(&(1, EntityMessage::Release { netid: car })), "il l'apprend");

    let (mut s, car) = hold();
    for k in 0..5 {
        moves(&mut s, 1, car, 2 + k, 0.8, 0);
        s.tick_n(hz / 2);
    }
    assert_eq!(mandate(&s, car).0, 1);
    s.tick_n(hz);
    assert_eq!((mandate(&s, car).0, place(&s, car)), (0, 0.8), "arrêtée depuis plus de trois secondes");

    let (mut s, car) = hold();
    s.place_at(1, [3000.0, 0.0, 0.0]);
    s.tick_n(hz);
    assert_eq!((mandate(&s, car).0, place(&s, car)), (0, 0.5), "loin");

    let (mut s, car) = hold();
    s.departure(1);
    s.tick_n(hz);
    assert_eq!((mandate(&s, car).0, place(&s, car), s.visible(2).contains(&car)), (0, 0.5, true), "parti");

    let (mut s, car) = hold();
    s.command(Command::Instance { player: 1, instance: 4 });
    assert!(s.take().contains(&(1, EntityMessage::Release { netid: car })));
    s.tick_n(hz);
    assert_eq!((mandate(&s, car).0, s.m.record(car).unwrap().instance, s.visible(2).contains(&car)), (0, 0, true), "elle ne le suit pas");

    // Supprimée par le serveur pendant qu'il la tient : elle part de son jeu aussi.
    let (mut s, car) = hold();
    s.command(Command::Destroy { netid: car });
    s.tick_n(hz);
    assert_eq!(s.take().iter().filter(|m| **m == (1, EntityMessage::Despawn { netid: car })).count(), 1);
}

/// Quelqu'un y monte pendant qu'elle bouge : elle est à lui, et l'autre n'a plus rien à rendre. Même s'il la rend au moment où il y monte.
#[test]
fn whoever_takes_the_wheel_keeps_it() {
    for (driver, wait) in [(1, 0), (1, 2), (1, 5), (1, HZ as usize), (2, 0), (2, HZ as usize)] {
        let (mut s, car) = street(Settings::default());
        push(&mut s, 1, car);
        s.tick_n(2);
        s.command(Command::Drive { player: driver, vehicle: car, model: 0, seat: -1, pose: None });
        s.tick_n(wait);
        s.command(Command::Decline { player: 1, netid: car });
        s.tick_n(5 * HZ as usize);
        assert_eq!(mandate(&s, car).0, driver, "rendue {wait} battements après");
        // Au volant, il a tous les droits d'un conducteur.
        s.command(Command::Despawn { player: driver, netid: car });
        wheel(&mut s, driver, NetId::NONE);
        assert!(s.m.record(car).is_none());
    }
}

/// Heurter une voiture ne donne aucun droit dessus, ni pendant, ni après, ni sur celle du script d'un autre (01/01/2027) : un script qui vide sa place de garage effaçait pour tous celle que
/// son joueur avait heurtée un jour. Ses bosses se voient, le temps qu'il la tient.
#[test]
fn a_shove_gives_no_right_over_it() {
    for (own, settled) in [(false, false), (false, true), (true, false), (true, true)] {
        let (mut s, mut car) = street(Settings::default());
        if own {
            car = scripted(&mut s, 2);
        }
        push(&mut s, 1, car);
        if settled {
            s.command(Command::Decline { player: 1, netid: car });
            s.tick_n(200);
        }
        s.take();
        s.command(Command::Opacity { player: 1, entity: car, alpha: 0 });
        s.command(Command::VehicleLook { player: 1, vehicle: car, look: VehicleLook { seed: 7, dirt: 9, parts: 1, recipe: VehicleLook::EMPTY_RECIPE } });
        s.command(Command::Frozen { player: 1, entity: car, on: true });
        assert!(s.take().is_empty(), "d'un script {own}, garée {settled}");
        s.command(Command::VehicleWear { player: 1, vehicle: car, wear: VehicleWear { tyres: 1, ..VehicleWear::default() } });
        assert_eq!(s.take().is_empty(), settled, "ses bosses");
        s.command(Command::Despawn { player: 1, netid: car });
        s.tick_n(20);
        assert_eq!(mandate(&s, car).0, 0, "toujours là, et garée");
        push(&mut s, 2, car);
        assert_eq!(mandate(&s, car).0, 2, "pas figée");
    }
}

/// Celui qui l'a conduite en dernier la garde à travers un choc : son garage la supprime, pendant comme après, et elle part aussi du jeu de qui la pousse. De même le script qui l'a créée.
#[test]
fn its_last_driver_keeps_it_through_a_shove() {
    for (own, during) in [(false, true), (false, false), (true, true), (true, false)] {
        let (mut s, mut car) = street(Settings::default());
        if own {
            car = scripted(&mut s, 2);
            // Un autre l'a conduite depuis : il reste à son créateur de pouvoir la ranger.
            wheel(&mut s, 3, car);
            assert_eq!(mandate(&s, car).0, 3);
            wheel(&mut s, 3, NetId::NONE);
        } else {
            wheel(&mut s, 2, car);
            wheel(&mut s, 2, NetId::NONE);
        }
        push(&mut s, 1, car);
        if !during {
            s.command(Command::Decline { player: 1, netid: car });
        }
        s.tick_n(20);
        s.take();
        s.command(Command::Despawn { player: 2, netid: car });
        s.tick_n(HZ as usize);
        assert!(s.m.record(car).is_none(), "d'un script {own}, pendant {during}");
        assert!(!during || s.take().contains(&(1, EntityMessage::Despawn { netid: car })), "d'un script {own}");
    }
    // Son créateur la touche lui-même en se garant ; ou son conducteur vient d'en sauter, et elle roule encore.
    for jumped in [false, true] {
        let (mut s, _) = street(Settings::default());
        let car = scripted(&mut s, 2);
        wheel(&mut s, 3, car);
        let pusher = if jumped { 3 } else { 2 };
        if jumped {
            push(&mut s, 3, car);
        }
        wheel(&mut s, 3, NetId::NONE);
        if !jumped {
            push(&mut s, 2, car);
        }
        assert_eq!(mandate(&s, car).0, pusher);
        s.command(Command::Despawn { player: 2, netid: car });
        s.tick_n(20);
        assert!(s.m.record(car).is_none(), "sauté {jumped}");
    }
}

/// Une voiture qui tremble contre une autre, un bateau sur ses vagues : toujours en mouvement, jamais ailleurs. Elle se gare.
#[test]
fn one_that_only_trembles_is_parked() {
    let (mut s, car) = street(Settings::default());
    push(&mut s, 1, car);
    s.tick_n(2);
    let kept = (0..40u32).take_while(|k| {
        let held = mandate(&s, car).0 == 1;
        if held {
            moves(&mut s, 1, car, k + 1, if k % 2 == 0 { 0.55 } else { 0.45 }, if k % 2 == 0 { 200 } else { -200 });
            s.tick_n(HZ as usize / 4);
        }
        held
    });
    assert!((8..20).contains(&kept.count()), "trois secondes environ");
}

/// Poussée à travers la carte, elle revient à sa place, pour tous : arrêtée très bas, ou garée alors qu'elle tombe encore. Du haut d'un parking, elle reste en bas.
#[test]
fn one_that_fell_under_the_map_goes_back_to_its_place() {
    for (drop, fall, ends) in [(95.0, 0, 0.0), (40.0, -2500, 0.0), (20.0, 0, -20.0)] {
        let (mut s, car) = street(Settings::default());
        push(&mut s, 1, car);
        s.tick_n(2);
        let header = Header { netid: car, epoch: mandate(&s, car).1, sequence: 1, tick: s.tick as u32, offset_us: 0 };
        let h = s.h();
        s.m.accept(1, Pose::Vehicle(VehiclePose { header, position: [0.5, 0.0, -drop], velocity: [0, 0, fall], ..VehiclePose::default() }), h).unwrap();
        s.tick_n(HZ as usize);
        s.take();
        s.command(Command::Decline { player: 1, netid: car });
        s.tick_n(20);
        let got = s.take();
        assert_eq!(s.m.record(car).unwrap().pose.unwrap().position()[2], ends);
        assert!(got.iter().any(|(p, m)| *p == 1 && matches!(m, EntityMessage::Create { netid, pose, .. } if *netid == car && pose.position()[2] == ends)), "{got:?}");
        assert!(s.visible(2).contains(&car), "rangée dans la bonne case");
    }
}

/// Ce qu'un script a créé se déplace d'un coup sans passer pour de la triche, mais pas par celui qui l'a bousculée.
#[test]
fn a_shoved_vehicle_of_a_script_does_not_leap() {
    for own in [false, true] {
        let (mut s, mut car) = street(Settings { speed_check: crate::SpeedCheck::Correct, ..Settings::default() });
        if own {
            car = scripted(&mut s, 2);
        }
        let [x, y, z] = s.m.record(car).unwrap().pose.unwrap().position();
        push(&mut s, 1, car);
        s.tick_n(2);
        let mut told = |sequence: u32, by: f32| {
            let header = Header { netid: car, epoch: mandate(&s, car).1, sequence, tick: s.tick as u32, offset_us: 0 };
            let pose = VehiclePose { header, position: [x + by, y, z], velocity: [300, 0, 0], ..VehiclePose::default() };
            let h = s.h();
            let kept = s.m.accept(1, Pose::Vehicle(pose), h).is_ok();
            s.tick_n(HZ as usize / 4);
            kept
        };
        assert_eq!([told(1, 0.3), told(2, 300.0)], [true, false], "300 m d'un coup ; d'un script {own}");
    }
}

/// Son conducteur en saute en marche : elle roule encore chez tous, sans s'arrêter net ni changer de main, et se gare où elle s'arrête. Sans l'avoir dit, elle se gare aussitôt.
#[test]
fn a_driver_who_jumps_out_lets_it_roll() {
    let out = |s: &mut Scene| s.command(Command::Drive { player: 1, vehicle: NetId::NONE, model: 0, seat: -3, pose: None });
    let driven = || {
        let (mut s, car) = street(Settings::default());
        s.command(Command::Drive { player: 1, vehicle: car, model: 0, seat: -1, pose: None });
        s.tick_n(3);
        moves(&mut s, 1, car, 1, 1.0, 1500);
        s.tick_n(3);
        s.take();
        (s, car)
    };
    let (mut s, car) = driven();
    let before = mandate(&s, car);
    push(&mut s, 1, car);
    out(&mut s);
    assert_eq!((before, mandate(&s, car)), ((1, 2), (1, 2)), "le même mandat, les mêmes poses à la suite");
    moves(&mut s, 1, car, 2, 9.0, 900);
    s.tick_n(20);
    assert_eq!(mandate(&s, car).0, 1);
    assert!(!s.take().iter().any(|(_, m)| matches!(m, EntityMessage::Parked { .. } | EntityMessage::Ownership { .. })));
    s.command(Command::Decline { player: 1, netid: car });
    assert_eq!((mandate(&s, car).0, place(&s, car)), (0, 9.0));
    s.tick_n(20);
    assert!(s.take().iter().any(|(p, m)| *p == 1 && matches!(m, EntityMessage::Create { netid, .. } if *netid == car)), "garée, elle lui revient comme aux autres");

    let (mut s, car) = driven();
    out(&mut s);
    assert_eq!(mandate(&s, car).0, 0, "un client d'avant, ou à l'arrêt");
    // Il l'a dit, mais il y reste : il la conduit encore, et sa prochaine sortie est une sortie comme une autre.
    let (mut s, car) = driven();
    push(&mut s, 1, car);
    s.tick_n(2 * HZ as usize);
    assert_eq!(mandate(&s, car).0, 1);
    out(&mut s);
    assert_eq!(mandate(&s, car).0, 0);
}

/// Le véhicule qu'un script garde pour tous se pousse comme un autre, et reste à son script.
#[test]
fn a_scripted_parked_vehicle_keeps_its_script() {
    let (mut s, _) = street(Settings::default());
    let car = s.ids.allocate().unwrap();
    s.command(Command::SpawnScripted { player: 2, token: 1, netid: car, kind: KIND_VEHICLE, resource: 0xcafe, model: 5, pose: vehicle([1.0, 2.0, 0.0]), orphan: Orphan::Kept });
    s.tick_n(20);
    for (vehicle, seat) in [(car, -1), (NetId::NONE, -3)] {
        s.command(Command::Drive { player: 2, vehicle, model: 0, seat, pose: None });
        s.tick_n(20);
    }
    assert_eq!(mandate(&s, car).0, 0, "conduite, puis garée");
    push(&mut s, 1, car);
    assert_eq!(mandate(&s, car).0, 1);
    s.command(Command::Decline { player: 1, netid: car });
    s.tick_n(20);
    assert_eq!(mandate(&s, car).0, 0, "garée, pas confiée au voisin");
    s.command(Command::EndScript { netid: car });
    assert!(s.m.record(car).is_none(), "elle est toujours à son script");
}

/// Essais : la copie du joueur du miroir glisse comme la mienne, et se gare avec elle.
#[test]
fn the_mirror_pushes_its_copy_too() {
    let mut s = Scene::new(Settings { mirror: &[(9, [20.0, 0.0, 0.0])], ..Settings::default() });
    s.reads.insert(1, READS);
    s.arrival(1, 0);
    s.arrival(9, 0);
    s.place_at(1, [0.0; 3]);
    let car = s.ids.allocate().unwrap();
    s.command(Command::Drive { player: 1, vehicle: car, model: 9, seat: -1, pose: Some(vehicle([1.0, 0.0, 0.0])) });
    s.tick_n(7);
    s.command(Command::Drive { player: 1, vehicle: NetId::NONE, model: 0, seat: -3, pose: None });
    s.tick_n(20);
    let copy = s.visible(1).into_iter().find(|&id| id != car && s.m.record(id).is_some_and(|f| f.kind == KIND_VEHICLE)).unwrap();
    assert_eq!((mandate(&s, car).0, mandate(&s, copy).0), (0, 0));
    push(&mut s, 1, car);
    assert_eq!((mandate(&s, car).0, mandate(&s, copy).0), (1, 9));
    // Par la liaison : c'est là que ses poses se recopient.
    let header = Header { netid: car, epoch: mandate(&s, car).1, sequence: 1, tick: s.tick as u32, offset_us: 0 };
    let slid = VehiclePose { header, position: [2.5, 0.0, 0.0], velocity: [300, 0, 0], ..VehiclePose::default() };
    let h = s.h();
    s.m.receive(1, &write_batch(0, &[Pose::Vehicle(slid)]).unwrap(), h);
    assert_eq!((place(&s, car), place(&s, copy)), (2.5, 22.5));
    s.command(Command::Decline { player: 1, netid: car });
    assert_eq!((mandate(&s, car).0, mandate(&s, copy).0, place(&s, copy)), (0, 0, 22.5));
}
