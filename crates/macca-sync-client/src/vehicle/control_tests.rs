//! Durée de vie de la prise de commandes, sans simuler les natives du jeu.
use super::*;

const LOCAL: Ref = [11, 8];
const DRIVER: Ref = [31, 2];
const ID: NetId = NetId { index: 4, generation: 3 };
const START: u64 = 59_026;

// Une trace relevée en jeu, 59 026 ms. La trace ne donne pas les pédales.
fn sample(epoch: u32, sequence: u32) -> VehiclePose {
    VehiclePose {
        header: macca_sync::Header { netid: ID, epoch, sequence, ..Default::default() },
        position: [-6214.49, 4263.162, 20.868],
        rotation: [0, 0, macca_sync::angle_from_radians(5.9493)],
        velocity: [1297, 3738, -150],
        flags: macca_sync::vehicle_flags::CONTROLS,
        throttle: 127,
        ..Default::default()
    }
}

fn driving() -> RemoteVehicle {
    let mut v = RemoteVehicle::adopt(ID, 17, LOCAL);
    v.family = Some(Family::Ground);
    v.mode = Mode::Rail;
    v.take(&sample(7, 1), START, START + 70);
    v.hold = Some(WheelHold::Witness);
    v
}

#[test]
fn placement_controls_resume_on_the_first_usable_frame_without_old_position_feedback() {
    for mode in [Mode::Rail, Mode::Wheels] {
        let mut v = driving();
        v.set_mode(mode);
        let frozen = v.shown(START + 1180).unwrap();
        assert!(v.placement_controls(&frozen, || unreachable!(), true).is_none());
        assert!(v.hold.is_none());
        let mut arriving = sample(7, 35);
        arriving.position[1] += 85.0;
        arriving.throttle = 0;
        arriving.brake = 215;
        v.take(&arriving, START + 1190, START + 1260);
        let wanted = v.shown(START + 1197).unwrap();
        assert!(matches!(order(frozen.position, &wanted), Order::Place(..)));
        let expected = wanted.controls.unwrap();
        assert!(expected.brake > 0.8 && expected.throttle == 0.0);
        assert_ne!(corrected(&expected, frozen.position, 0.0, [0.0; 3], &wanted), expected);
        assert_eq!(v.placement_controls(&wanted, || Some(DRIVER), true), Some(expected));
        // Une prise existante doit aussi recevoir le frein au lieu de garder les gaz.
        v.hold = Some(WheelHold::Witness);
        assert_eq!(v.placement_controls(&wanted, || Some(DRIVER), true), Some(expected));
        assert!(v.hold.is_some());
    }
}

#[test]
fn placement_controls_cannot_borrow_the_previous_drivers_pedals() {
    for seed in [false, true] {
        let mut v = driving();
        if seed {
            v.take(&sample(8, 0), START + 20, START + 70);
            assert!(v.displayed_driver(Some(DRIVER), START + 500).is_none());
        }
        let mut brake = sample(8, 1);
        brake.throttle = 0;
        brake.brake = 255;
        v.take(&brake, START + 100, START + 140);
        brake.header.sequence = 2;
        v.take(&brake, START + 150, START + 160);
        let mixed = v.shown(START + 60).unwrap();
        assert!(mixed.controls.unwrap().throttle > 0.0);
        let pilot = v.displayed_driver(Some(DRIVER), START + 60);
        assert!(v.placement_controls(&mixed, || pilot, true).is_none());
        let fresh = v.shown(START + 100).unwrap();
        let pilot = v.displayed_driver(Some(DRIVER), START + 100);
        assert_eq!(v.placement_controls(&fresh, || pilot, true).unwrap().brake, 1.0);
        assert_eq!(v.displayed_driver(None, START + 150), None);
    }
}

#[test]
fn placement_controls_hold_the_stop_then_let_the_car_pull_away() {
    let mut v = driving();
    let mut stop = v.shown(START).unwrap();
    stop.velocity = [0.0; 3];
    let brake = Controls { steer: 0.25, brake: 0.8, ..Controls::default() };
    stop.controls = Some(brake);
    assert_eq!(v.placement_controls(&stop, || Some(DRIVER), true), Some(at_rest(&brake)));
    assert!(v.parked);
    let reverse = Controls { throttle: -0.4, ..Controls::default() };
    stop.controls = Some(reverse);
    assert_eq!(v.placement_controls(&stop, || Some(DRIVER), true), Some(reverse));
    assert!(!v.parked);
}

#[test]
fn placement_controls_require_a_complete_ground_placement_and_a_seated_driver() {
    let mut v = driving();
    let wanted = v.shown(START + 50).unwrap();
    assert!(v.placement_controls(&wanted, || None, true).is_none());
    assert!(v.hold.is_none());
    assert!(v.placement_controls(&wanted, || Some(DRIVER), false).is_none());
    v.set_mode(Mode::Task);
    assert!(v.placement_controls(&wanted, || unreachable!(), true).is_none());
    v.set_mode(Mode::Rail);
    for family in [None, Some(Family::Air), Some(Family::Water)] {
        v.family = family;
        assert!(v.placement_controls(&wanted, || unreachable!(), true).is_none());
    }
}

#[test]
fn placement_after_a_missed_frame_releases_the_expired_throttle() {
    let mut v = driving();
    for age in [240, 250] {
        let wanted = v.shown(START + age).unwrap();
        v.release_stale_controls(&wanted, || Some(DRIVER));
        assert!(v.hold.is_some());
    }
    // Aucune mise à jour du pilote entre +250 et +490 ms. La position
    // observée à 59 516 ms sert de cas d'essai pour la copie en mouvement.
    let current = [-6208.1, 4281.657, 20.468];
    let frozen = v.shown(START + 490).unwrap();
    assert_eq!((frozen.velocity, frozen.controls), ([0.0; 3], None));
    assert!(matches!(order(current, &frozen), Order::Place(..)));
    let distance = (0..3).map(|i| (current[i] - frozen.position[i]).powi(2)).sum::<f32>().sqrt();
    assert!((distance - 9.676).abs() < 0.005);
    eprintln!("à 59 516 ms, écart au point de gel {distance:.3} m");
    v.release_stale_controls(&frozen, || unreachable!());
    assert!(v.hold.is_none());
}

#[test]
fn a_new_sequence_does_not_guarantee_fresh_controls() {
    let mut v = driving();
    for seq in 2..=5 {
        let mut q = sample(7, seq);
        let ms = START + 50 * u64::from(seq - 1);
        q.position[1] += 1.87 * (seq - 1) as f32;
        v.take(&q, ms, START + 600);
    }
    let (shown, _) = v.display_time(START + 600, 600, Some(100));
    let frozen = v.shown(shown).unwrap();
    assert_eq!(v.last, Some((7, 5)));
    assert!(frozen.controls.is_none());
    v.release_stale_controls(&frozen, || unreachable!());
    assert!(v.hold.is_none());
    v.take(&sample(7, 6), START + 550, START + 620);
    let fresh = v.shown(shown + 20).unwrap();
    assert!(fresh.controls.is_some());
    v.hold = Some(WheelHold::Witness);
    v.release_stale_controls(&fresh, || Some(DRIVER));
    assert!(v.hold.is_some());
}

#[test]
fn a_valid_pilot_keeps_the_wheel_and_water_does_not_require_a_pilot() {
    let mut v = driving();
    let wanted = v.shown(START + 70).unwrap();
    for mode in [Mode::Rail, Mode::Wheels] {
        v.set_mode(mode);
        v.hold = Some(WheelHold::Witness);
        v.release_stale_controls(&wanted, || Some(DRIVER));
        assert!(v.hold.is_some());
        v.release_stale_controls(&wanted, || None);
        assert!(v.hold.is_none());
    }
    v.set_mode(Mode::Task);
    v.hold = Some(WheelHold::Witness);
    v.release_stale_controls(&wanted, || unreachable!());
    assert!(v.hold.is_none());
    v.family = Some(Family::Water);
    v.hold = Some(WheelHold::Witness);
    v.release_stale_controls(&wanted, || unreachable!());
    assert!(v.hold.is_some());
    let expired = v.shown(START + 251).unwrap();
    v.release_stale_controls(&expired, || unreachable!());
    assert!(v.hold.is_none());
}

#[test]
fn parking_attempts_belong_to_the_current_driver_even_on_the_same_spot() {
    for seed in [false, true] {
        let mut v = driving();
        let mut brake = sample(7, 2);
        brake.velocity = [0; 3];
        brake.throttle = 0;
        brake.brake = 255;
        v.take(&brake, START + 50, START + 120);
        let previous = (Some(START + 50), PARK_TRIES, START + 6050);
        (v.stopped_since, v.park_tries, v.park_ms) = previous;
        v.take(&brake, START + 6100, START + 6170);
        assert_eq!((v.stopped_since, v.park_tries, v.park_ms), previous);
        brake.header.epoch = 8;
        brake.header.sequence = u32::from(!seed);
        v.take(&brake, START + 6200, START + 6270);
        assert_eq!((v.stopped_since, v.park_tries, v.park_ms), (None, 0, 0));
        assert!(v.poses.len() >= 2, "la trajectoire commune reste disponible");
        assert_eq!(v.stopped_ms(0.0, START + 6000), 0);
        assert_eq!(v.stopped_since, None);
        assert_eq!(v.stopped_ms(0.0, START + 6200), 0);
        assert_eq!(v.stopped_ms(0.0, START + 9199), PARK_RETRY_MS - 1);
        assert_eq!(v.stopped_ms(0.0, START + 9200), PARK_RETRY_MS);
        if seed {
            v.park_tries = 1;
            brake.header.sequence = 1;
            v.take(&brake, START + 9250, START + 9300);
            assert_eq!(v.stopped_ms(0.0, START + 9250), 0);
            assert_eq!(v.park_tries, 0);
        }
        v.park_tries = 1;
        assert_eq!(v.stopped_ms(STOP_SPEED, START + 9400), 0);
        assert_eq!((v.stopped_since, v.park_tries), (None, 0));
        assert_eq!(v.stopped_ms(0.0, START + 9500), 0);
        assert_eq!(v.stopped_ms(0.0, START + 9499), 0);
    }
}

#[test]
fn a_driver_change_cannot_inherit_a_hold_or_the_previous_brake_task() {
    let mut v = driving();
    (v.task_ms, v.braking, v.parked) = (START, true, true);
    let next = sample(8, 1);
    v.take(&next, START + 50, START + 130);
    assert!(v.hold.is_none());
    assert_eq!((v.task_ms, v.braking, v.parked), (0, false, false));
    assert!(v.shown(START + 50).unwrap().controls.is_some());
    v.hold = Some(WheelHold::Witness);
    v.take(&sample(7, 99), START + 100, START + 150);
    v.take(&next, START + 50, START + 151);
    assert!(v.hold.is_some(), "un ancien paquet ou un doublon ne retire pas le nouveau volant");
    assert!(!v.driven_here(Some((NetId { generation: 4, ..ID }, 9))));
    assert!(v.hold.is_some());
    for _ in 0..2 {
        v.hold = Some(WheelHold::Witness);
        assert!(v.driven_here(Some((ID, 9))));
        assert!(v.hold.is_none());
        assert!(v.poses.is_empty());
    }
    v.take(&sample(8, 2), START + 100, START + 160);
    assert!(v.shown(START + 100).is_none());
}

#[test]
fn no_display_target_or_missing_vehicle_leaves_no_held_pedals() {
    let mut v = driving();
    v.hold();
    v.update_at_rate(START + 50, Some(DRIVER), 1.0);
    assert!(v.hold.is_none());
    let mut v = driving();
    assert_eq!(v.check_original(1000, |_| Some(false), || None), Some(LOCAL));
    assert!(v.hold.is_none());
}
