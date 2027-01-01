//! Les entités que les scripts des joueurs créent pour tous : vues de tous ceux qui sont près, quelle que soit leur zone de population ; reprises par le
//! plus proche quand celui qui les simule part ou s'éloigne ; et ce qu'elles deviennent sans personne.

use macca_sync::{KIND_OBJECT, refusals};

use super::*;
use crate::{Lockdown, Orphan};

/// Le créateur, un voisin et un joueur loin de tout ; tous savent reprendre une entité d'un script.
fn crowd() -> Scene {
    let mut s = Scene::new(Settings::default());
    for (player, x) in [(1, 0.0), (2, 30.0), (3, 2000.0)] {
        s.reads.insert(player, READS);
        s.arrival(player, 0);
        s.place_at(player, [x, 0.0, 0.0]);
    }
    s.tick_n(7);
    s.take();
    s
}

fn create(s: &mut Scene, player: u32, kind: u8, orphan: Orphan, at: [f32; 3]) -> NetId {
    let netid = s.ids.allocate().unwrap();
    let pose = if kind == KIND_PED { ped_pose(netid, 1, 0, s.tick, at) } else { vehicle(at) };
    s.command(Command::SpawnScripted { player, token: 77, netid, kind, resource: 0xcafe, model: 5, pose, orphan });
    s.tick_n(20);
    netid
}

fn owner(s: &Scene, id: NetId) -> Option<(u32, u32)> {
    s.m.record(id).map(|f| (f.owner, f.epoch))
}

fn mandates(got: &[(u32, EntityMessage)], id: NetId) -> Vec<(u32, u32)> {
    got.iter().filter_map(|(p, m)| match *m {
        EntityMessage::Ownership { netid, owner, .. } if netid == id => Some((*p, owner)),
        _ => None,
    }).collect()
}

fn walk_to(s: &mut Scene, player: u32, x: f32) {
    s.place_at(player, [x, 0.0, 0.0]);
    s.tick_n(20);
}

#[test]
fn a_scripted_entity_is_seen_by_all_who_are_near_whatever_their_area() {
    let mut s = crowd();
    // Le joueur 2 n'est pas le fournisseur de la zone : ce qu'il crée se voit pourtant.
    for kind in [KIND_PED, KIND_VEHICLE] {
        let id = create(&mut s, 2, kind, Orphan::Near, [20.0, 0.0, 0.0]);
        let got = s.take();
        assert!(got.contains(&(2, EntityMessage::Spawned { token: 77, netid: id, epoch: 1 })));
        let created: Vec<u32> = got.iter().filter(|(_, m)| matches!(m, EntityMessage::Create { netid, .. } if *netid == id)).map(|g| g.0).collect();
        assert_eq!(created, [1], "au voisin seul : pas au créateur, pas à celui qui est loin");
        walk_to(&mut s, 3, 60.0);
        assert!(s.created_removed(3).0.contains(&id), "à qui approche");
        walk_to(&mut s, 3, 2000.0);
        s.take();
    }
}

#[test]
fn the_nearest_player_takes_over_when_the_creator_leaves_or_walks_away() {
    for leaves in [true, false] {
        for kind in [KIND_PED, KIND_VEHICLE] {
            let mut s = crowd();
            let id = create(&mut s, 1, kind, Orphan::Near, [5.0, 0.0, 0.0]);
            s.take();
            if leaves {
                s.departure(1);
                s.tick();
            } else {
                walk_to(&mut s, 1, 400.0);
            }
            let got = s.take();
            assert_eq!(mandates(&got, id), [(2, 2)], "kind {kind}, leaves {leaves}");
            assert_eq!(owner(&s, id), Some((2, 2)));
            assert_eq!(got.contains(&(1, EntityMessage::Release { netid: id })), !leaves, "l'ancien la rend");
            assert!(!got.iter().any(|(p, m)| *p == 2 && matches!(m, EntityMessage::Create { netid, .. } if *netid == id)), "elle ne renaît pas");
            // Il revient : elle reste à celui qui l'a reprise.
            if !leaves {
                walk_to(&mut s, 1, 0.0);
                assert_eq!(owner(&s, id), Some((2, 2)));
            }
        }
    }
}

#[test]
fn everyone_near_knows_it_comes_from_a_script_and_who_simulates_it() {
    let mut s = crowd();
    s.reads.insert(3, macca_sync::READS_SCRIPTS - 1);
    walk_to(&mut s, 3, 40.0);
    s.take();
    let id = create(&mut s, 1, KIND_VEHICLE, Orphan::Near, [5.0, 0.0, 0.0]);
    let got = s.take();
    let scripted = EntityMessage::Scripted { netid: id, resource: 0xcafe };
    let told = |got: &[(u32, EntityMessage)], player: u32| -> Vec<EntityMessage> {
        got.iter().filter(|(p, m)| *p == player && matches!(m, EntityMessage::Scripted { netid, .. } | EntityMessage::Owner { netid, .. } if *netid == id)).map(|g| g.1).collect()
    };
    assert_eq!(told(&got, 2), [scripted], "avec son Create, qui dit déjà le joueur");
    let place = |m: &dyn Fn(&EntityMessage) -> bool| got.iter().position(|(p, x)| *p == 2 && m(x)).unwrap();
    assert!(place(&|m| *m == scripted) > place(&|m| matches!(m, EntityMessage::Create { netid, owner: 1, .. } if *netid == id)));
    assert!(told(&got, 3).is_empty(), "un programme d'avant ne lit pas ces messages");
    // Un quatrième la demande : ceux qui la voient l'apprennent, le créateur la revoit comme une copie, avec son nouveau maître.
    s.reads.insert(4, READS);
    s.arrival(4, 0);
    s.place_at(4, [10.0, 0.0, 0.0]);
    s.tick_n(20);
    s.take();
    s.command(Command::Control { player: 4, netid: id });
    s.tick_n(20);
    let got = s.take();
    assert_eq!(mandates(&got, id), [(4, 4)]);
    assert_eq!(told(&got, 2), [EntityMessage::Owner { netid: id, owner: 4 }]);
    assert_eq!(told(&got, 1), [scripted]);
    assert!(got.iter().any(|(p, m)| *p == 1 && matches!(m, EntityMessage::Create { netid, owner: 4, .. } if *netid == id)));
    assert!(told(&got, 3).is_empty());
    s.tick_n(40);
    assert!(told(&s.take(), 2).is_empty(), "dit une fois");
}

/// Un personnage du serveur : au plus proche qui le voit, puis au suivant ; sans personne il garde sa place, et reprend vie avec qui revient.
#[test]
fn a_character_of_the_server_lives_with_the_nearest_player_and_waits_alone() {
    let mut s = Scene::new(Settings::default());
    let id = s.ids.allocate().unwrap();
    s.command(Command::ServerPed { netid: id, resource: 0xcafe, model: 5, instance: 0, pose: ped_pose(id, 1, 0, s.tick, [5.0, 0.0, 0.0]) });
    s.tick_n(40);
    assert_eq!(owner(&s, id).map(|o| o.0), Some(0), "personne : il attend");
    for (player, x) in [(1, 0.0), (2, 30.0)] {
        s.reads.insert(player, READS);
        s.arrival(player, 0);
        s.place_at(player, [x, 0.0, 0.0]);
    }
    s.tick_n(40);
    let got = s.take();
    assert!([1, 2].iter().all(|&p| got.contains(&(p, EntityMessage::Scripted { netid: id, resource: 0xcafe }))));
    assert_eq!(mandates(&got, id), [(1, 1)]);
    // Le plus proche part : au suivant, puis à personne. Aucun mode d'abandon ne le retire, son créateur est le serveur.
    walk_to(&mut s, 1, 2000.0);
    s.tick_n(40);
    assert_eq!(mandates(&s.take(), id), [(2, 2)]);
    for orphan in [Orphan::Near, Orphan::WithCreator] {
        s.command(Command::Orphan { netid: id, orphan });
    }
    walk_to(&mut s, 2, 2000.0);
    s.departure(2);
    s.tick_n(60);
    assert_eq!(owner(&s, id).map(|o| o.0), Some(0));
    walk_to(&mut s, 1, 0.0);
    s.tick_n(40);
    assert_eq!(owner(&s, id).map(|o| o.0), Some(1));
    s.command(Command::EndScript { netid: id });
    assert!(s.take().contains(&(1, EntityMessage::Despawn { netid: id })) && owner(&s, id).is_none());
}

/// Qui l'a créée puis passée à un autre en garde la vraie : la suppression la lui fait ôter aussi, sans attendre qu'il ne la voie plus.
#[test]
fn a_deleted_entity_leaves_at_once_the_game_of_who_handed_it_over() {
    for kind in [KIND_PED, KIND_VEHICLE] {
        let mut s = crowd();
        let id = create(&mut s, 1, kind, Orphan::Near, [5.0, 0.0, 0.0]);
        s.command(Command::Control { player: 2, netid: id });
        s.tick_n(20);
        assert_eq!(owner(&s, id).map(|o| o.0), Some(2));
        s.take();
        s.command(Command::EndScript { netid: id });
        let mut told: Vec<u32> = s.take().into_iter().filter(|(_, m)| *m == EntityMessage::Despawn { netid: id }).map(|g| g.0).collect();
        told.sort_unstable();
        assert_eq!(told, [1, 2], "pas au joueur loin");
    }
}

/// Ivre, blessé : la démarche d'un joueur se dit à ceux qui le voient et la lisent, à qui arrive, et sa fin aussi.
#[test]
fn the_way_a_script_makes_a_player_walk_is_shown_to_those_who_read_it() {
    let mut s = crowd();
    s.reads.insert(4, macca_sync::READS_SCRIPTS);
    s.arrival(4, 0);
    s.place_at(4, [10.0, 0.0, 0.0]);
    s.tick_n(20);
    s.take();
    let ped = s.peds[&1];
    let told = |motion, pace| EntityMessage::Style { ped, motion, pace };
    for (motion, pace) in [(0xda2e, 50), (0, 0)] {
        s.command(Command::Style { player: 1, motion, pace });
        assert_eq!(s.take(), [(2, told(motion, pace))], "ni à lui, ni au programme d'avant, ni au joueur loin");
        s.command(Command::Style { player: 1, motion, pace });
        assert!(s.take().is_empty(), "la même : rien");
        walk_to(&mut s, 3, 40.0);
        assert_eq!(s.take().contains(&(3, told(motion, pace))), motion != 0, "à qui arrive, s'il en reste une");
        walk_to(&mut s, 3, 2000.0);
        s.take();
    }
}

#[test]
fn what_a_script_puts_on_its_character_is_shown_to_all_and_to_who_arrives() {
    use macca_sync::{Clip, ClipPair, Pieces, clip_flags};
    let mut s = crowd();
    let id = create(&mut s, 1, KIND_PED, Orphan::Near, [5.0, 0.0, 0.0]);
    s.take();
    let time_ms = (s.h().us / 1000) as u32;
    let clip = ClipPair::single(Clip { dict: 11, clip: 12, rate: 1.0, flags: clip_flags::LOOP, ..Clip::NONE });
    let states = [
        EntityMessage::Opacity { entity: id, alpha: 90 }, EntityMessage::Moisture { ped: id, wet: 200, sweat: 0 }, EntityMessage::Style { ped: id, motion: 0xda2e, pace: 150 },
        EntityMessage::Frozen { entity: id, on: true },
        EntityMessage::Clothes { ped: id, pieces: Pieces::from_slice(&[(7, 1)]) }, EntityMessage::Appearance { ped: id, part: 1, pieces: Pieces::from_slice(&[(9, 2)]) },
    ];
    for state in states {
        s.command(Command::NpcShown { ped: id, state });
    }
    s.command(Command::NpcClips { ped: id, time_ms, clips: clip });
    let got = s.take();
    for state in states {
        assert_eq!(got.iter().filter(|g| g.1 == state).map(|g| g.0).collect::<Vec<_>>(), [2], "au voisin seul : {state:?}");
    }
    let plays = |got: &[(u32, EntityMessage)], player: u32| got.iter().any(|(p, m)| *p == player && matches!(m, EntityMessage::Clips { ped, clips, .. } if *ped == id && *clips == clip));
    assert!(plays(&got, 2) && !plays(&got, 1));
    // Redit : rien. Qui arrive le voit tel qu'il est.
    s.command(Command::NpcShown { ped: id, state: states[0] });
    assert!(s.take().is_empty());
    walk_to(&mut s, 3, 40.0);
    let got = s.take();
    assert!(states.iter().all(|state| got.contains(&(3, *state))) && plays(&got, 3));
    // Un programme de la 0.4.9 ne lit ni la démarche ni ce qui est figé : le reste lui parvient.
    s.reads.insert(4, macca_sync::READS_SCRIPTS);
    s.arrival(4, 0);
    s.place_at(4, [10.0, 0.0, 0.0]);
    s.tick_n(20);
    let got = s.take();
    assert!(states.iter().all(|state| got.contains(&(4, *state)) != matches!(state, EntityMessage::Style { .. } | EntityMessage::Frozen { .. })));
    // Un passant garde la tenue de sa naissance : seul un script habille quelqu'un.
    let crowd = s.ids.allocate().unwrap();
    s.command(Command::Spawn { player: 1, token: 3, netid: crowd, kind: KIND_PED, model: 5, pose: ped_pose(crowd, 1, 0, s.tick, [6.0, 0.0, 0.0]) });
    s.tick_n(20);
    s.take();
    s.command(Command::NpcShown { ped: crowd, state: EntityMessage::Opacity { entity: crowd, alpha: 0 } });
    assert!(s.take().is_empty());
}

#[test]
fn a_scripted_character_hits_another_player_in_its_own_name() {
    let mut s = crowd();
    let id = create(&mut s, 1, KIND_PED, Orphan::Near, [28.0, 0.0, 0.0]);
    let (one, two) = (s.peds[&1], s.peds[&2]);
    s.take();
    let hits = |s: &mut Scene, player: u32, from: NetId| -> Vec<(u32, NetId, u16)> {
        s.command(Command::Hit { player, from, target: two, damage: 8, weapon: 7, stamp: None });
        s.tick();
        s.take().into_iter().filter_map(|(p, m)| match m {
            EntityMessage::Hit { ped, from, damage, .. } if ped == two => Some((p, from, damage)),
            _ => None,
        }).collect()
    };
    assert_eq!(hits(&mut s, 1, id), [(2, id, 8)], "la cible sait qui l'a frappée");
    assert_eq!(hits(&mut s, 1, NetId::NONE), [(2, one, 8)]);
    // Le numéro d'une entité qu'il ne simule pas ne compte pas : le coup est à son nom.
    s.command(Command::Control { player: 2, netid: id });
    s.tick_n(3);
    s.take();
    assert_eq!(hits(&mut s, 1, id), [(2, one, 8)]);
    // Trop loin de sa cible : écarté, même si le joueur qui le simule en est tout près.
    let far = create(&mut s, 1, KIND_PED, Orphan::Near, [900.0, 0.0, 0.0]);
    s.take();
    assert!(hits(&mut s, 1, far).is_empty());
}

#[test]
fn a_player_with_an_older_program_never_receives_a_scripted_entity_to_simulate() {
    let mut s = crowd();
    s.reads.insert(2, macca_sync::READS_SCRIPTS - 1);
    walk_to(&mut s, 2, 31.0);
    let id = create(&mut s, 1, KIND_PED, Orphan::Near, [5.0, 0.0, 0.0]);
    s.take();
    s.departure(1);
    s.tick();
    assert!(mandates(&s.take(), id).is_empty());
    // Vue de lui : elle reste, à l'arrêt, sans personne.
    assert_eq!(owner(&s, id), Some((0, 2)));
    walk_to(&mut s, 2, 2000.0);
    assert_eq!(owner(&s, id), None, "plus personne ne la voit, son créateur est parti");
    assert!(s.m.retired.contains(&id));
}

#[test]
fn what_an_entity_becomes_with_no_one_is_its_orphan_mode() {
    for (orphan, alone, seen) in [(Orphan::Near, false, true), (Orphan::WithCreator, false, false), (Orphan::Kept, true, true)] {
        // Personne autour : son créateur part.
        let mut s = crowd();
        walk_to(&mut s, 2, 3000.0);
        let id = create(&mut s, 1, KIND_VEHICLE, orphan, [5.0, 0.0, 0.0]);
        s.departure(1);
        s.tick_n(20);
        assert_eq!(owner(&s, id).is_some(), alone, "{orphan:?}, seule");
        // Un voisin la voit : son créateur part.
        let mut s = crowd();
        let id = create(&mut s, 1, KIND_VEHICLE, orphan, [5.0, 0.0, 0.0]);
        s.take();
        s.departure(1);
        s.tick_n(20);
        assert_eq!(owner(&s, id).is_some(), seen, "{orphan:?}, vue");
        if !seen {
            assert!(s.created_removed(2).1.contains(&id));
        }
    }
}

#[test]
fn a_kept_ped_waits_still_and_is_taken_over_by_the_next_player_who_comes() {
    let mut s = crowd();
    walk_to(&mut s, 2, 3000.0);
    let id = create(&mut s, 1, KIND_PED, Orphan::Kept, [5.0, 0.0, 0.0]);
    let run = Pose::Ped(PedPose { velocity: [300, 0, 0], ..match ped_pose(id, 1, 1, s.tick, [6.0, 0.0, 0.0]) { Pose::Ped(p) => p, _ => unreachable!() } });
    s.m.accept(1, run, s.h()).unwrap();
    s.tick();
    s.departure(1);
    s.tick_n(20);
    let still = s.m.record(id).and_then(|f| match f.pose { Some(Pose::Ped(p)) => Some((f.owner, p.velocity, p.gait, p.position)), _ => None });
    assert_eq!(still, Some((0, [0; 3], Gait::Still, [6.0, 0.0, 0.0])));
    s.take();
    walk_to(&mut s, 3, 40.0);
    let got = s.take();
    let created = got.iter().position(|(p, m)| *p == 3 && matches!(m, EntityMessage::Create { netid, .. } if *netid == id)).unwrap();
    let given = got.iter().position(|(p, m)| *p == 3 && matches!(m, EntityMessage::Ownership { netid, owner: 3, .. } if *netid == id)).unwrap();
    assert!(created < given, "vue d'abord, reprise ensuite");
}

#[test]
fn the_mode_changes_while_it_lives() {
    let mut s = crowd();
    let id = create(&mut s, 1, KIND_PED, Orphan::Near, [5.0, 0.0, 0.0]);
    s.command(Command::Orphan { netid: id, orphan: Orphan::WithCreator });
    // Loin de lui, un autre la simule ; son départ la retire quand même.
    walk_to(&mut s, 1, 400.0);
    assert_eq!(owner(&s, id), Some((2, 2)));
    s.take();
    s.departure(1);
    s.tick();
    assert_eq!(owner(&s, id), None);
    assert!(s.take().contains(&(2, EntityMessage::Despawn { netid: id })), "celui qui la simulait l'ôte de son jeu");
}

#[test]
fn an_heir_who_cannot_simulate_it_is_not_asked_again_at_once() {
    let mut s = crowd();
    walk_to(&mut s, 3, 60.0);
    let id = create(&mut s, 1, KIND_PED, Orphan::Near, [5.0, 0.0, 0.0]);
    s.departure(1);
    s.tick();
    assert_eq!(owner(&s, id), Some((2, 2)));
    s.take();
    // Un autre que lui ne la refuse pas à sa place.
    s.command(Command::Decline { player: 3, netid: id });
    assert_eq!(owner(&s, id), Some((2, 2)));
    s.command(Command::Decline { player: 2, netid: id });
    assert_eq!((mandates(&s.take(), id), owner(&s, id)), (vec![(3, 3)], Some((3, 3))));
    // Personne ne peut : elle attend, sans va-et-vient, puis redemande au plus proche.
    s.tick_n(20);
    s.command(Command::Decline { player: 3, netid: id });
    s.tick_n(HZ as usize);
    assert_eq!((mandates(&s.take(), id), owner(&s, id)), (vec![], Some((0, 4))));
    s.tick_n(3 * HZ as usize);
    assert_eq!(owner(&s, id), Some((2, 5)));
}

#[test]
fn a_script_takes_control_of_what_its_player_sees() {
    let mut s = crowd();
    let id = create(&mut s, 1, KIND_VEHICLE, Orphan::Near, [5.0, 0.0, 0.0]);
    s.take();
    s.command(Command::Control { player: 3, netid: id });
    assert_eq!(owner(&s, id), Some((1, 1)), "trop loin");
    s.command(Command::Control { player: 2, netid: id });
    assert_eq!((mandates(&s.take(), id), owner(&s, id)), (vec![(2, 2)], Some((2, 2))));
    s.command(Command::Control { player: 2, netid: id });
    assert_eq!(owner(&s, id), Some((2, 2)), "déjà à lui");
    // Quelqu'un la conduit : son volant ne se prend pas ainsi.
    s.command(Command::Drive { player: 1, vehicle: id, seat: -1, model: 0, pose: None });
    s.tick();
    let driven = owner(&s, id);
    assert_eq!(driven.map(|d| d.0), Some(1));
    s.command(Command::Control { player: 2, netid: id });
    assert_eq!(owner(&s, id), driven);
    // Une entité qui n'est pas d'un script (la population, un joueur) ne se prend jamais.
    let ped = s.peds[&1];
    s.command(Command::Control { player: 2, netid: ped });
    assert_eq!(s.m.record(ped).map(|f| f.owner), Some(1));
}

#[test]
fn taking_control_is_counted_per_second() {
    let mut s = crowd();
    let ids: Vec<NetId> = (0..30).map(|_| create(&mut s, 1, KIND_PED, Orphan::Near, [5.0, 0.0, 0.0])).collect();
    let mine = |s: &Scene| ids.iter().filter(|&&id| owner(s, id).is_some_and(|o| o.0 == 2)).count();
    s.tick_n(HZ as usize * 2);
    for &id in &ids {
        s.command(Command::Control { player: 2, netid: id });
    }
    assert_eq!(mine(&s), 20);
    s.tick_n(HZ as usize * 2);
    for &id in &ids {
        s.command(Command::Control { player: 2, netid: id });
    }
    assert_eq!(mine(&s), 30);
}

#[test]
fn its_creator_or_the_server_removes_it_and_an_occupied_vehicle_waits() {
    let mut s = crowd();
    let ped = create(&mut s, 1, KIND_PED, Orphan::Kept, [5.0, 0.0, 0.0]);
    let car = create(&mut s, 1, KIND_VEHICLE, Orphan::Kept, [8.0, 0.0, 0.0]);
    s.command(Command::Drive { player: 2, vehicle: car, seat: 0, model: 0, pose: None });
    s.tick();
    s.take();
    // Supprimée par celui qui la simule : il l'a déjà ôtée, les autres l'apprennent.
    s.command(Command::Despawn { player: 1, netid: ped });
    s.tick();
    let got = s.take();
    assert!(got.contains(&(2, EntityMessage::Remove { netid: ped })) && !got.contains(&(1, EntityMessage::Remove { netid: ped })));
    // Par un script du serveur, personne à bord : celui qui la simule l'apprend.
    let other = create(&mut s, 1, KIND_VEHICLE, Orphan::Kept, [9.0, 0.0, 0.0]);
    s.take();
    s.command(Command::EndScript { netid: other });
    s.tick();
    let got = s.take();
    assert!(got.contains(&(1, EntityMessage::Despawn { netid: other })) && got.contains(&(2, EntityMessage::Remove { netid: other })));
    assert_eq!(owner(&s, other), None);
    // Un passager à bord : celui qui la simule la rend et la voit comme les autres ; elle part à la dernière sortie, une fois pour chacun.
    s.command(Command::EndScript { netid: car });
    s.command(Command::EndScript { netid: car });
    s.tick_n(20);
    let got = s.take();
    assert_eq!(got.iter().filter(|g| **g == (1, EntityMessage::Release { netid: car })).count(), 1);
    assert!(got.iter().any(|(p, m)| *p == 1 && matches!(m, EntityMessage::Create { netid, owner: 0, .. } if *netid == car)));
    assert!(owner(&s, car).is_some_and(|o| o.0 == 0));
    s.command(Command::Drive { player: 2, vehicle: NetId::NONE, seat: -3, model: 0, pose: None });
    s.tick();
    assert_eq!(owner(&s, car), None);
    let mut told: Vec<u32> = s.take().iter().filter(|(_, m)| *m == EntityMessage::Remove { netid: car }).map(|g| g.0).collect();
    told.sort();
    assert_eq!(told, [1, 2]);
}

/// Un garage fait descendre le joueur et supprime la voiture : sa sortie arrive d'abord au serveur, et la voiture revenait, vide. Celle d'un script comme celle du serveur, aussitôt ou plus tard ; jamais celle
/// qu'un autre a reprise.
#[test]
fn a_garage_takes_its_player_out_then_removes_the_car() {
    let wheel = |s: &mut Scene, player: u32, vehicle: NetId| {
        s.command(Command::Drive { player, vehicle, seat: if vehicle.is_none() { -3 } else { -1 }, model: 0, pose: None });
    };
    let parked = |scripted: bool| {
        let mut s = crowd();
        let car = if scripted { create(&mut s, 1, KIND_VEHICLE, Orphan::Kept, [5.0, 0.0, 0.0]) } else {
            let netid = s.ids.allocate().unwrap();
            s.command(Command::Create { netid, kind: KIND_VEHICLE, model: 5, owner: 0, instance: 0, pose: Some(vehicle([5.0, 0.0, 0.0])) });
            s.tick_n(20);
            netid
        };
        wheel(&mut s, 2, car);
        s.tick_n(20);
        wheel(&mut s, 2, NetId::NONE);
        (s, car)
    };
    for (scripted, later) in [(true, 0), (true, 90), (false, 0), (false, 90)] {
        let (mut s, car) = parked(scripted);
        s.tick_n(later);
        s.command(Command::Despawn { player: 3, netid: car });
        s.tick_n(20);
        assert!(owner(&s, car).is_some(), "jamais conduite par lui");
        s.command(Command::Despawn { player: 2, netid: car });
        s.tick_n(20);
        assert_eq!(owner(&s, car), None, "d'un script {scripted}, {later} battements après");
    }
    // Son créateur aussi, quand plus personne ne la simule.
    let (mut s, car) = parked(true);
    s.command(Command::Despawn { player: 1, netid: car });
    assert_eq!(owner(&s, car), None);
    let (mut s, car) = parked(false);
    for vehicle in [car, NetId::NONE] {
        wheel(&mut s, 1, vehicle);
        s.command(Command::Despawn { player: 2, netid: car });
        s.tick_n(20);
        assert!(owner(&s, car).is_some(), "un autre l'a prise depuis");
    }
}

/// Supprimée pendant qu'un autre la conduit : elle reste à lui, puis part de chez lui aussi quand il en sort.
#[test]
fn a_driven_vehicle_of_a_script_leaves_with_its_driver() {
    let mut s = crowd();
    let car = create(&mut s, 1, KIND_VEHICLE, Orphan::Near, [5.0, 0.0, 0.0]);
    s.command(Command::Drive { player: 2, vehicle: car, seat: -1, model: 0, pose: None });
    s.tick_n(20);
    assert_eq!(owner(&s, car).map(|o| o.0), Some(2));
    s.take();
    s.command(Command::EndScript { netid: car });
    s.tick_n(20);
    assert_eq!(owner(&s, car).map(|o| o.0), Some(2));
    assert!(s.take().iter().all(|(_, m)| !matches!(m, EntityMessage::Release { .. } | EntityMessage::Despawn { .. })));
    s.command(Command::Drive { player: 2, vehicle: NetId::NONE, seat: -3, model: 0, pose: None });
    s.tick_n(20);
    assert_eq!(owner(&s, car), None);
    let got = s.take();
    let mut told: Vec<u32> = got.iter().filter(|(_, m)| *m == EntityMessage::Remove { netid: car }).map(|g| g.0).collect();
    told.sort();
    assert_eq!(told, [1, 2], "le conducteur aussi, une fois");
    assert_eq!(got.iter().filter(|(_, m)| matches!(m, EntityMessage::Despawn { .. })).copied().collect::<Vec<_>>(), [(2, EntityMessage::Despawn { netid: car })]);
}

/// Son créateur la conduit quand le serveur la supprime : à sa sortie il l'ôte de son jeu, où elle est la vraie.
#[test]
fn a_creator_takes_the_deleted_vehicle_out_of_its_game_when_it_gets_out() {
    let mut s = crowd();
    let car = create(&mut s, 1, KIND_VEHICLE, Orphan::Near, [5.0, 0.0, 0.0]);
    s.command(Command::Drive { player: 1, vehicle: car, seat: -1, model: 0, pose: None });
    s.tick_n(20);
    s.take();
    s.command(Command::EndScript { netid: car });
    s.tick_n(20);
    assert!(s.take().iter().all(|(p, m)| *p != 1 || !matches!(m, EntityMessage::Despawn { .. } | EntityMessage::Remove { .. })), "il conduit encore");
    s.command(Command::Drive { player: 1, vehicle: NetId::NONE, seat: -3, model: 0, pose: None });
    s.tick_n(20);
    assert!(s.take().contains(&(1, EntityMessage::Despawn { netid: car })));
    assert_eq!(owner(&s, car), None);
}

fn object(s: &mut Scene, player: u32, orphan: Orphan, at: [f32; 3]) -> NetId {
    let netid = s.ids.allocate().unwrap();
    s.command(Command::SpawnScripted { player, token: 77, netid, kind: KIND_OBJECT, resource: 0xcafe, model: 5, pose: vehicle(at), orphan });
    s.tick_n(20);
    netid
}

fn put(s: &mut Scene, player: u32, netid: NetId, x: f32, alpha: u8) {
    s.command(Command::MoveObject { player, netid, position: [x, 0.0, 0.0], rotation: [0.0; 3], alpha });
}

/// Ce qui est dit de cet objet, à qui ; un `Create` par son joueur.
fn news(got: &[(u32, EntityMessage)], id: NetId) -> Vec<(u32, &'static str)> {
    got.iter().filter_map(|(p, m)| {
        let (netid, what) = match *m {
            EntityMessage::Create { netid, .. } => (netid, "create"),
            EntityMessage::Remove { netid } => (netid, "remove"),
            EntityMessage::Scripted { netid, .. } => (netid, "scripted"),
            EntityMessage::ObjectAt { netid, .. } => (netid, "at"),
            EntityMessage::ObjectOn { netid, .. } => (netid, "on"),
            EntityMessage::Opacity { entity, .. } => (entity, "opacity"),
            EntityMessage::Ownership { netid, .. } => (netid, "ownership"),
            EntityMessage::Release { netid } => (netid, "release"),
            EntityMessage::Despawn { netid } => (netid, "despawn"),
            _ => return None,
        };
        (netid == id).then_some((*p, what))
    }).collect()
}

fn holder(s: &Scene, id: NetId) -> Option<u32> {
    s.m.object(id).map(|o| o.owner)
}

#[test]
fn a_shared_object_is_told_to_all_who_are_near_but_not_to_its_holder() {
    let mut s = crowd();
    let id = object(&mut s, 1, Orphan::Near, [5.0, 0.0, 0.0]);
    let got = s.take();
    assert!(got.contains(&(1, EntityMessage::Spawned { token: 77, netid: id, epoch: 1 })));
    assert_eq!(news(&got, id), [(2, "create"), (2, "scripted")]);
    // Déplacé, caché : seulement par celui qui le tient, seulement ce qui change.
    put(&mut s, 1, id, 6.0, 255);
    put(&mut s, 1, id, 6.0, 255);
    put(&mut s, 2, id, 9.0, 255);
    let got = s.take();
    assert_eq!(news(&got, id), [(2, "at")]);
    assert!(got.contains(&(2, EntityMessage::ObjectAt { netid: id, alpha: 255, position: [6.0, 0.0, 0.0], rotation: [0; 3] })));
    put(&mut s, 1, id, 6.0, 0);
    assert_eq!(news(&s.take(), id), [(2, "opacity")]);
    // Qui arrive le voit tel qu'il est ; un programme d'avant ne lit que ce qu'il connaît.
    s.reads.insert(3, macca_sync::READS_SCRIPTS - 1);
    walk_to(&mut s, 3, 20.0);
    assert_eq!(news(&s.take(), id), [(3, "create"), (3, "opacity")]);
    put(&mut s, 1, id, 7.0, 0);
    let mut told = news(&s.take(), id);
    told.sort_unstable();
    assert_eq!(told, [(2, "at"), (3, "create"), (3, "opacity")]);
}

#[test]
fn a_carried_object_is_where_its_carrier_is() {
    let mut s = crowd();
    let id = object(&mut s, 1, Orphan::Near, [5.0, 0.0, 0.0]);
    let (one, crate_) = (s.peds[&1], object(&mut s, 1, Orphan::Near, [6.0, 0.0, 0.0]));
    s.take();
    let on = |to: NetId| macca_sync::Attachment { to, bone: 5, offset: [1, 2, 3], turn: 6 };
    s.command(Command::AttachObject { player: 2, netid: id, on: on(one), alpha: 255 });
    assert!(news(&s.take(), id).is_empty(), "il n'est pas à lui");
    s.command(Command::AttachObject { player: 1, netid: id, on: on(one), alpha: 255 });
    s.command(Command::AttachObject { player: 1, netid: crate_, on: on(id), alpha: 255 });
    s.command(Command::AttachObject { player: 1, netid: id, on: on(crate_), alpha: 255 });
    let got = s.take();
    assert!(got.contains(&(2, EntityMessage::ObjectOn { netid: id, alpha: 255, on: on(one) })));
    assert_eq!((news(&got, id), news(&got, crate_)), (vec![(2, "on")], vec![(2, "on")]), "ils ne se portent pas l'un l'autre");
    // Il marche loin : ceux qu'il approche le voient porté, ceux qu'il quitte ne l'ont plus, et rien ne se redit entre-temps.
    walk_to(&mut s, 1, 1990.0);
    s.tick_n(40);
    let mut told = news(&s.take(), id);
    told.sort_by_key(|n| n.0);
    assert_eq!(s.m.object(id).map(|o| o.position[0]), Some(1990.0));
    assert_eq!(told, [(2, "remove"), (3, "create"), (3, "on"), (3, "scripted")]);
    assert_eq!(holder(&s, id), Some(1), "il ne s'en est pas éloigné");
    // Reposé là : libre de nouveau.
    put(&mut s, 1, id, 1992.0, 255);
    assert_eq!(news(&s.take(), id), [(3, "at")]);
    walk_to(&mut s, 1, 1985.0);
    assert_eq!(s.m.object(id).map(|o| o.position[0]), Some(1992.0));
}

#[test]
fn what_a_player_carries_leaves_with_them_unless_a_script_keeps_it() {
    for (orphan, stays) in [(Orphan::Near, false), (Orphan::WithCreator, false), (Orphan::Kept, true)] {
        let mut s = crowd();
        let (id, one) = (object(&mut s, 1, orphan, [5.0, 0.0, 0.0]), s.peds[&1]);
        s.command(Command::AttachObject { player: 1, netid: id, on: macca_sync::Attachment { to: one, ..Default::default() }, alpha: 255 });
        s.tick_n(20);
        s.take();
        s.departure(1);
        s.tick_n(40);
        let told = news(&s.take(), id);
        // Gardé : le voisin le reçoit, et dit où il est tombé.
        assert_eq!((s.m.object(id).map(|o| o.owner), told.contains(&(2, "ownership"))), (stays.then_some(2), stays), "{orphan:?}");
        assert!(told.contains(&(2, "remove")), "supprimé, ou plus une copie");
    }
}

#[test]
fn an_object_on_a_car_that_disappears_is_put_down_by_who_sees_it() {
    let on = |to: NetId| macca_sync::Attachment { to, ..Default::default() };
    let mut s = crowd();
    let (car, id) = (create(&mut s, 1, KIND_VEHICLE, Orphan::Near, [5.0, 0.0, 0.0]), object(&mut s, 1, Orphan::Near, [5.0, 0.0, 0.0]));
    s.command(Command::AttachObject { player: 1, netid: id, on: on(car), alpha: 255 });
    // Son créateur s'éloigne : l'objet reste sur la voiture, à personne.
    walk_to(&mut s, 1, 900.0);
    s.tick_n(40);
    assert_eq!(s.m.object(id).map(|o| (o.owner, o.on)), Some((0, Some(on(car)))));
    s.take();
    s.command(Command::EndScript { netid: car });
    s.tick_n(20);
    assert_eq!(holder(&s, id), Some(2), "le voisin");
    put(&mut s, 2, id, 6.0, 255);
    assert_eq!(s.m.object(id).map(|o| (o.position[0], o.on)), Some((6.0, None)));
    // Il ne l'a pas encore dans son jeu : il le rend, et l'objet reste où il était.
    let (car, id) = (create(&mut s, 2, KIND_VEHICLE, Orphan::Near, [8.0, 0.0, 0.0]), object(&mut s, 2, Orphan::Near, [8.0, 0.0, 0.0]));
    s.command(Command::AttachObject { player: 2, netid: id, on: on(car), alpha: 255 });
    s.command(Command::EndScript { netid: car });
    s.command(Command::Decline { player: 2, netid: id });
    assert_eq!(s.m.object(id).map(|o| (o.owner, o.position[0], o.on)), Some((0, 8.0, None)));
}

#[test]
fn an_object_passes_to_who_asks_and_to_nobody_far_from_its_holder() {
    let mut s = crowd();
    let id = object(&mut s, 1, Orphan::Near, [5.0, 0.0, 0.0]);
    s.take();
    s.command(Command::Control { player: 3, netid: id });
    assert!(news(&s.take(), id).is_empty(), "il ne le voit pas");
    s.command(Command::Control { player: 2, netid: id });
    s.tick_n(20);
    let got = s.take();
    assert_eq!(mandates(&got, id), [(2, 2)]);
    assert!(got.contains(&(1, EntityMessage::Release { netid: id })));
    assert_eq!(news(&got, id).iter().filter(|n| n.0 == 1).map(|n| n.1).collect::<Vec<_>>(), ["release", "create", "scripted"], "une copie, comme pour les autres");
    assert_eq!(news(&got, id).iter().filter(|n| n.0 == 2).map(|n| n.1).collect::<Vec<_>>(), ["ownership", "remove"]);
    put(&mut s, 1, id, 9.0, 255);
    assert!(news(&s.take(), id).is_empty(), "il n'est plus à lui");
    // Il s'en éloigne : à personne, et l'objet reste pour les autres.
    walk_to(&mut s, 2, 900.0);
    s.tick_n(20);
    assert_eq!(holder(&s, id), Some(0));
    assert!(s.take().contains(&(2, EntityMessage::Release { netid: id })));
    // Pas encore dans son jeu : il le rend, et l'objet n'est à personne.
    s.command(Command::Control { player: 1, netid: id });
    assert_eq!(holder(&s, id), Some(1));
    s.command(Command::Decline { player: 1, netid: id });
    assert_eq!(holder(&s, id), Some(0));
}

#[test]
fn an_object_without_anyone_follows_its_orphan_mode() {
    // Créateur parti, un voisin le voit ; puis plus personne.
    for (orphan, seen, alone) in [(Orphan::Near, true, false), (Orphan::WithCreator, false, false), (Orphan::Kept, true, true)] {
        let mut s = crowd();
        let id = object(&mut s, 1, orphan, [5.0, 0.0, 0.0]);
        s.departure(1);
        s.tick_n(20);
        assert_eq!(holder(&s, id), seen.then_some(0), "{orphan:?}");
        walk_to(&mut s, 2, 900.0);
        s.tick_n(40);
        assert_eq!(holder(&s, id), alone.then_some(0), "{orphan:?}");
    }
    // Il change d'instance : ses objets restent à leur place, aux autres.
    let mut s = crowd();
    let id = object(&mut s, 1, Orphan::Near, [5.0, 0.0, 0.0]);
    s.command(Command::Instance { player: 1, instance: 5 });
    s.tick_n(20);
    assert_eq!(holder(&s, id), Some(0));
    assert!(s.m.sees_object(2, id) && !s.m.sees_object(1, id));
}

#[test]
fn what_scripts_made_for_all_stays_in_the_instance_a_player_leaves() {
    let mut s = crowd();
    let (enemy, car, parked) = (create(&mut s, 1, KIND_PED, Orphan::Near, [5.0, 0.0, 0.0]), create(&mut s, 1, KIND_VEHICLE, Orphan::Near, [2.0, 0.0, 0.0]), create(&mut s, 1, KIND_VEHICLE, Orphan::Near, [8.0, 0.0, 0.0]));
    s.command(Command::Drive { player: 1, vehicle: car, seat: -1, model: 0, pose: None });
    s.tick_n(20);
    s.take();
    let instance = |s: &Scene, id: NetId| s.m.record(id).map(|f| (f.instance, f.owner));
    s.command(Command::Instance { player: 1, instance: 5 });
    s.tick_n(20);
    let got = s.take();
    assert_eq!((instance(&s, enemy), instance(&s, parked)), (Some((0, 2)), Some((0, 2))), "au voisin resté là");
    assert_eq!(instance(&s, car), Some((5, 1)), "il est au volant");
    assert!(got.contains(&(1, EntityMessage::Release { netid: enemy })));
    // Plus personne dans l'ancienne : elle y reste, à personne, et son dernier maître la rend.
    s.command(Command::Instance { player: 2, instance: 5 });
    s.tick_n(20);
    assert_eq!(instance(&s, enemy), Some((0, 0)));
    assert!(s.take().contains(&(2, EntityMessage::Release { netid: enemy })));
    // Il revient : elle l'attendait.
    s.command(Command::Instance { player: 2, instance: 0 });
    s.tick_n(40);
    assert_eq!(instance(&s, enemy), Some((0, 2)));
}

#[test]
fn a_server_script_changes_a_held_object_for_its_holder_too() {
    let mut s = crowd();
    let id = object(&mut s, 1, Orphan::Near, [5.0, 0.0, 0.0]);
    s.take();
    let had = *s.m.object(id).unwrap();
    s.command(Command::PlaceObject { netid: id, object: Object { position: [8.0, 0.0, 0.0], owner: 0, ..had } });
    let mut told = news(&s.take(), id);
    told.sort_unstable();
    assert_eq!((told, holder(&s, id)), (vec![(1, "at"), (2, "at")], Some(1)), "il le garde");
    s.command(Command::EndScript { netid: id });
    s.tick_n(20);
    let mut told = news(&s.take(), id);
    told.sort_unstable();
    assert_eq!((told, holder(&s, id)), (vec![(1, "despawn"), (2, "remove")], None));
}

/// La poignée : un objet se lit tout de suite, là où il est, même porté.
#[test]
fn the_handle_knows_where_an_object_is_and_what_carries_it() {
    let (_, time) = clock();
    let p = Handle::launch(Settings::default(), Arc::new(MemoryLane::default()) as Arc<dyn FastLane>, time).unwrap();
    p.arrival(1, 0);
    p.arrival(2, 0);
    let ask = |token: u32, x: f32| p.request_scripted(1, token, KIND_OBJECT, 9, 7, vehicle([x, 0.0, 0.0])).unwrap();
    let (cup, tray) = (ask(1, 1.0), ask(2, 2.0));
    assert!(p.settle(cup, true) && p.settle(tray, true));
    let at = |id: NetId| p.object(id).map(|o| o.position[0]);
    p.object_at(1, cup, [3.0, 0.0, 0.0], [0.0; 3], 255);
    p.object_at(2, cup, [9.0, 0.0, 0.0], [0.0; 3], 255);
    p.object_at(1, cup, [f32::NAN, 0.0, 0.0], [0.0; 3], 255);
    assert_eq!((at(cup), p.attached_to(cup), p.state(cup).map(|s| s.owner)), (Some(3.0), None, Some(1)));
    let on = |to: NetId| macca_sync::Attachment { to, ..Default::default() };
    p.object_on(2, cup, on(tray), 255);
    p.object_on(1, cup, on(NetId { index: 500, generation: 1 }), 255);
    assert_eq!(p.attached_to(cup), None, "pas à lui ; porteur inconnu");
    p.object_on(1, cup, on(tray), 255);
    p.object_at(1, tray, [40.0, 0.0, 0.0], [0.0; 3], 255);
    assert_eq!((at(cup), p.attached_to(cup)), (Some(40.0), Some(tray)));
    // Un script du serveur le cache : il reste porté ; le déplace : il est posé.
    assert!(p.change_object(cup, |o| o.alpha = 0));
    assert_eq!((at(cup), p.attached_to(cup)), (Some(40.0), Some(tray)));
    assert!(p.change_object(cup, |o| o.position[0] += 1.0));
    assert_eq!((at(cup), p.attached_to(cup)), (Some(41.0), None));
}

/// La poignée : réservée, acceptée ou refusée par les ressources, comptée par créateur, rendue à la fin.
#[test]
fn the_handle_reserves_settles_counts_and_refuses() {
    let lane = Arc::new(MemoryLane::default());
    let (us, time) = clock();
    let settings = Settings { max_script_entities: 2, ..Settings::default() };
    let p = Handle::launch(settings, lane.clone() as Arc<dyn FastLane>, time.clone()).unwrap();
    assert_eq!(p.request_scripted(1, 5, KIND_PED, 9, 7, ped_pose(NetId::NONE, 0, 0, 0, [0.0; 3])), None, "pas encore arrivé");
    p.arrival(1, 0);
    lane.connect(1, 10_000);
    let ask = |token: u32| p.request_scripted(1, token, KIND_PED, 9, 7, ped_pose(NetId::NONE, 0, 0, 0, [4.0, 5.0, 6.0]));
    let refused = |p: &Handle, token: u32, reason: u8| p.messages().contains(&(1, EntityMessage::SpawnRefused { token, reason }));
    // Réservée : les ressources la lisent avant qu'elle existe, où elle va naître et de qui.
    let first = ask(1).unwrap();
    assert_eq!(p.state(first).and_then(|e| e.pose).map(|e| e.0), Some([4.0, 5.0, 6.0]));
    assert_eq!(p.script_entity(first).map(|e| (e.creator, e.resource, e.orphan)), Some((1, 9, Orphan::Near)));
    assert!(p.set_orphan(first, Orphan::Kept));
    assert!(p.settle(first, true));
    assert!(!p.settle(first, true), "une seule fois");
    // Son créateur change d'instance : elle reste dans la sienne, et les scripts du serveur le savent.
    p.set_instance(1, 9);
    assert_eq!(p.state(first).unwrap().instance, 0);
    p.set_instance(1, 0);
    let mut got = Vec::new();
    assert!(wait_for(&us, || {
        got.extend(p.messages());
        got.contains(&(1, EntityMessage::Spawned { token: 1, netid: first, epoch: 1 }))
    }));
    // Refusée par une ressource, ou supprimée pendant qu'elle est annoncée.
    let second = ask(2).unwrap();
    assert!(!p.settle(second, false));
    assert!(refused(&p, 2, refusals::CANCELLED) && !p.exists(second));
    let third = ask(3).unwrap();
    assert!(p.delete(third) && !p.settle(third, true));
    assert!(refused(&p, 3, refusals::CANCELLED) && p.script_entity(third).is_none());
    // Deux au plus, et rien d'illisible.
    let fourth = ask(4).unwrap();
    assert!(p.settle(fourth, true));
    assert_eq!(ask(5), None);
    assert!(refused(&p, 5, refusals::FULL));
    assert_eq!(p.request_scripted(1, 6, KIND_VEHICLE, 9, 7, ped_pose(NetId::NONE, 0, 0, 0, [0.0; 3])), None);
    assert!(refused(&p, 6, refusals::INVALID));
    // Supprimée par un script du serveur : sa place se libère, et elle est dite partie, une fois.
    assert!(p.delete(first));
    let mut gone = Vec::new();
    assert!(wait_for(&us, || {
        gone.extend(p.gone());
        !gone.is_empty()
    }));
    assert_eq!(gone, [first]);
    let last = ask(7).unwrap();
    assert!(p.settle(last, true));
    drop(p);
}

#[test]
fn the_lockdown_closes_an_instance_or_all_of_them() {
    let (_, time) = clock();
    let p = Handle::launch(Settings::default(), Arc::new(MemoryLane::default()) as Arc<dyn FastLane>, time).unwrap();
    p.arrival(1, 0);
    p.arrival(2, 7);
    let ask = |player: u32, token: u32| p.request_scripted(player, token, KIND_PED, 9, 7, ped_pose(NetId::NONE, 0, 0, 0, [0.0; 3])).is_some();
    p.set_lockdown(Some(7), Lockdown::Closed);
    assert!(ask(1, 1) && !ask(2, 1));
    assert!(p.messages().contains(&(2, EntityMessage::SpawnRefused { token: 1, reason: refusals::LOCKED })));
    p.set_lockdown(Some(7), Lockdown::Inactive);
    p.set_lockdown(None, Lockdown::Closed);
    assert!(!ask(1, 2) && ask(2, 2), "ce qui est dit d'une instance l'emporte");
    assert_eq!((Lockdown::read("Strict"), Lockdown::read("relaxed"), Lockdown::read("inactive"), Lockdown::read("on")),
        (Some(Lockdown::Closed), Some(Lockdown::Closed), Some(Lockdown::Inactive), None));
}
