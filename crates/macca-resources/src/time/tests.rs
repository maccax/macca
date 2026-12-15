use super::*;

#[test]
fn concurrent_clock_readers_never_mix_two_publications() {
    let clock = ServerClock::new(crate::clock::Clock::manual());
    let publish = |n: u64| clock.write(-(n as i64), Grid::new(30 + (n % 60) as u32, n, n + 1), n + 2);
    publish(1);
    std::thread::scope(|scope| {
        for _ in 0..3 {
            scope.spawn(|| {
                let mut previous = 0;
                for _ in 0..20_000 {
                    if let Some((offset, grid, limit)) = clock.read() {
                        let n = grid.us_origin;
                        assert!(n >= previous);
                        assert_eq!((offset, grid.hz, grid.sv_origin, limit),
                            (-(n as i64), 30 + (n % 60) as u32, n + 1, n + 2));
                        previous = n;
                    }
                }
                assert!(previous > 0);
            });
        }
        for n in 2..=20_000 { publish(n); }
    });
}

#[test]
fn a_paused_publication_keeps_the_last_complete_clock_until_the_switch() {
    let clock = ServerClock::new(crate::clock::Clock::manual());
    let a = Grid::new(60, 0, 0);
    let b = Grid::new(30, 1000, 10);
    clock.write(500, a, 50_000);
    let first = clock.at(75_000).unwrap();
    clock.write_with(1000, b, 80_000, || {
        assert_eq!(clock.hz(), Some(60));
        assert_eq!(clock.at(75_000), Some(first));
    });
    assert_eq!(clock.hz(), Some(30));
    let second = clock.at(75_000).unwrap();
    assert_ne!(second, first);
    clock.write_with(0, None, 0, || assert_eq!(clock.at(75_000), Some(second)));
    assert_eq!(clock.at(75_000), None);
    clock.write_with(500, a, 50_000, || assert_eq!(clock.at(75_000), None));
    assert_eq!(clock.at(75_000), Some(first));
}

fn reply(client: &mut Client, p: Probe, offset: i64, up: u64, service: u64, down: u64) -> bool {
    let t1 = (p.t0 + up).saturating_add_signed(offset);
    let us = t1 + service;
    let grid = Grid::new(60, 0, 0).unwrap();
    let mark = Mark { grid, session: p.session, sv: grid.rank(us), us };
    client.receive(p, t1, mark, p.t0 + up + service + down)
}

#[test]
fn network_time_status_rounds_outwards_and_uses_the_latest_valid_trip() {
    let mut c = Client::new(13);
    let p = c.probe(SECOND);
    assert_eq!(c.status(SECOND), None);
    assert!(reply(&mut c, p, 0, 10_000, 6_000, 10_000));
    // Le traitement de 6 ms ne fait pas partie du trajet. Une seule µs au-delà
    // de la milliseconde affichée élargit la borne de 10 à 11 ms.
    let at_reply = ClockStatus { now_ms: 1_026, age_ms: 0, rtt_ms: 20, uncertainty_ms: 10, live: true, correction_ms: 0 };
    assert_eq!(c.status(1_026_000), Some(at_reply));
    assert_eq!(c.status(1_026_001), Some(ClockStatus { age_ms: 1, uncertainty_ms: 11, ..at_reply }));

    let p = c.probe(2 * SECOND);
    assert!(reply(&mut c, p, 0, 40_000, 0, 40_001));
    assert_eq!(c.rtt_best(), Some(20_000));
    let recent = ClockStatus { now_ms: 2_081, age_ms: 2, rtt_ms: 81, uncertainty_ms: 11, live: true, correction_ms: 0 };
    assert_eq!(c.status(2_081_002), Some(recent));
    assert!(!reply(&mut c, p, 0, 50_000, 0, 50_000), "réponse dupliquée");
    assert_eq!(c.status(2_100_000), Some(ClockStatus { now_ms: 2_100, age_ms: 20, uncertainty_ms: 10, ..recent }));
}

#[test]
fn network_time_status_includes_the_slew_and_keeps_only_compatible_bounds() {
    let mut c = Client::new(9);
    let p = c.probe(SECOND);
    assert!(reply(&mut c, p, 0, 2_000, 0, 20_000));
    let p = c.probe(2 * SECOND);
    assert!(reply(&mut c, p, 0, 40_000, 0, 2_000));
    // Intersection de [−20, 2] et [−2, 40] ms. Le décalage affiché reste à
    // −9 ms au début du lissage avant de revenir à la cible en 1,8 seconde.
    let first = ClockStatus { now_ms: 2_033, age_ms: 0, rtt_ms: 42, uncertainty_ms: 11, live: true, correction_ms: 9 };
    assert_eq!(c.status(2_042_000), Some(first));
    assert_eq!(c.status(3_842_000), Some(ClockStatus { now_ms: 3_842, age_ms: 1_800, uncertainty_ms: 2, correction_ms: 0, ..first }));
    let p = c.probe(4 * SECOND);
    assert!(reply(&mut c, p, 20_000, 1_000, 0, 1_000));
    // La nouvelle plage [19, 21] est incompatible avec la précédente.
    let changed = ClockStatus { now_ms: 4_002, age_ms: 0, rtt_ms: 2, uncertainty_ms: 21, live: true, correction_ms: 20 };
    assert_eq!(c.status(4_002_000), Some(changed));
}

#[test]
fn network_time_status_distinguishes_world_traffic_from_a_fresh_probe_and_a_freeze() {
    let mut c = Client::new(8);
    let clock = ServerClock::new(crate::clock::Clock::manual());
    let p = c.probe(SECOND);
    assert!(reply(&mut c, p, -200_000, 50_000, 0, 50_000));
    assert!(c.status(3_099_999).unwrap().live);
    assert!(!c.status(3_100_000).unwrap().live);
    c.publish(3_200_000, Some(180), &clock);
    let extended = ClockStatus { now_ms: 3_000, age_ms: 2_100, rtt_ms: 100, uncertainty_ms: 50, live: true, correction_ms: 0 };
    assert_eq!(c.status(3_200_000), Some(extended));
    assert!(!c.status(5_200_000).unwrap().live);
    let frozen = ClockStatus { now_ms: 5_000, age_ms: 4_125, uncertainty_ms: 75, live: false, correction_ms: 25, ..extended };
    assert_eq!(c.status(5_225_000), Some(frozen));
    let p = c.probe(6 * SECOND);
    assert!(reply(&mut c, p, -200_000, 10_000, 0, 10_000));
    let fresh = ClockStatus { now_ms: 5_820, age_ms: 0, rtt_ms: 20, uncertainty_ms: 10, live: true, correction_ms: 0 };
    assert_eq!(c.status(6_020_000), Some(fresh));
}

#[test]
fn clock_converges_after_a_delayed_first_reply_without_skipping_a_frame() {
    // Un seul sens a attendu 200 ms de trop lors de la toute première sonde.
    // Les réponses suivantes retrouvent 80 ms par sens. Les deux signes comptent.
    for (up, down) in [(280_000, 80_000), (80_000, 280_000)] {
        let mut c = Client::new(42);
        let first = c.probe(SECOND);
        assert!(reply(&mut c, first, 0, up, 0, down));
        assert_eq!(c.read(1_360_000).unwrap().0.abs_diff(1_360_000), 100_000);
        let mut last = c.read(1_650_000).unwrap().0;
        for i in 0..=300 {
            let now = 1_660_000 + i * 10_000;
            if i % 50 == 0 {
                let p = c.probe(now - 160_000);
                assert!(reply(&mut c, p, 0, 80_000, 0, 80_000));
            }
            let value = c.read(now).unwrap().0;
            assert!((9_600..=10_400).contains(&(value - last)));
            assert_eq!(value, c.read(now).unwrap().0);
            last = value;
        }
        let residual = last.abs_diff(4_660_000);
        println!("Horloge, premier trajet {up}/{down} µs, erreur à 3 s {residual} µs");
        assert!(residual <= 20_000, "{residual} µs");
    }
}

#[test]
fn clock_catch_up_is_independent_of_polling_and_requires_agreement() {
    // Une erreur de 60 ms fait passer de 4 % à 0,5 % exactement à une seconde.
    // La même lecture à 1,5 s doit donner la même date quelle que soit la cadence.
    for interval in [1_000, 4_167, 16_667, 33_333, 1_500_000] {
        let mut c = Client::new(11);
        let p = c.probe(SECOND);
        assert!(reply(&mut c, p, 0, 200_000, 0, 80_000));
        let p = c.probe(2 * SECOND);
        assert!(reply(&mut c, p, 0, 80_000, 0, 80_000));
        let start = 2_160_000;
        for dt in (0..1_500_000).step_by(interval) {
            c.read(start + dt).unwrap();
        }
        assert_eq!(c.read(start + 1_500_000).unwrap().0, start + 1_517_500);
    }
    // Un saut isolé et incompatible ne doit pas accélérer la correction.
    let mut c = Client::new(11);
    let a = c.probe(SECOND);
    assert!(reply(&mut c, a, 0, 1000, 0, 1000));
    let b = c.probe(2 * SECOND);
    assert!(reply(&mut c, b, 100_000, 1000, 0, 1000));
    assert_eq!(c.read(3_002_000).unwrap().0, 3_007_000);
}

#[test]
fn probes_survive_the_next_send_and_advance_the_clock_at_high_latency() {
    for rtt in [400_000, 500_000, 560_000, 1_200_000, 2_000_000] {
        let mut client = Client::new(13);
        let mut in_flight = VecDeque::new();
        for k in 0..24 {
            let now = 5 * SECOND + k * 500_000;
            in_flight.push_back(client.probe(now));
            while in_flight.front().is_some_and(|p| p.t0 + rtt < now + PROBE_INTERVAL_US) {
                let p = in_flight.pop_front().unwrap();
                assert!(reply(&mut client, p, -123_000, rtt / 2, 0, rtt / 2), "{rtt} µs, sonde {}", p.number);
                assert_eq!(client.read(p.t0 + rtt).unwrap().0, p.t0 + rtt - 123_000);
            }
        }
        assert_eq!(client.rtt_best(), Some(rtt));
    }
}

#[test]
fn an_old_or_modified_reply_does_not_replace_a_later_one() {
    let mut client = Client::new(7);
    let p = client.probe(SECOND);
    let q = client.probe(SECOND + 500_000);
    let r = client.probe(2 * SECOND);
    for modified in [Probe { t0: q.t0 + 1, ..q }, Probe { session: 9, ..q }, Probe { number: p.number, ..q }] {
        assert!(!reply(&mut client, modified, 0, 5, 0, 5));
    }
    assert!(reply(&mut client, q, 0, 260_000, 0, 260_000));
    assert!(!reply(&mut client, q, 0, 260_000, 0, 260_000));
    assert!(!reply(&mut client, p, 0, 900_000, 0, 900_000));
    assert!(reply(&mut client, r, 0, 12_000, 6000, 12_000));
    assert_eq!(client.rtt_best(), Some(24_000));
    let s = client.probe(3 * SECOND);
    assert!(!reply(&mut client, s, 0, SECOND, 0, SECOND + 1));
}

#[test]
fn alternating_queues_do_not_steer_time_to_the_last_congested_direction() {
    let mut client = Client::new(3);
    let mut errors = Vec::new();
    for k in 0..16 {
        let p = client.probe(2 * SECOND + k * 500_000);
        // 200 ms par sens, une file s'allonge de 20 ou 30 ms et 6 ms de service côté serveur.
        let (up, down) = if k % 2 == 0 { (220_000, 200_000) } else { (200_000, 230_000) };
        assert!(reply(&mut client, p, 700_000, up, 6000, down));
        let now = p.t0 + up + 6000 + down;
        let us = client.read(now).unwrap().0;
        errors.push(us as i64 - now as i64 - 700_000);
    }
    assert!(errors[6..].iter().all(|e| *e == 0), "{errors:?}");
    assert_eq!(client.rtt_best(), Some(420_000));
}

#[test]
fn clock_follows_world_batches_while_probes_are_delayed() {
    let mut c = Client::new(8);
    let clock = ServerClock::new(crate::clock::Clock::manual());
    let p = c.probe(SECOND);
    assert!(reply(&mut c, p, -200_000, 50_000, 0, 50_000));
    let grid = c.grid().unwrap();
    // Pendant cinq secondes les lots arrivent à 30 Hz avec 150 ms de retard.
    for frame in 0..=300 {
        let local = 1_100_000 + frame * SECOND / 60;
        let tick = grid.rank(750_000 + (frame / 2) * SECOND / 30) as u32;
        c.publish(local, Some(tick), &clock);
        let expected = local - 200_000;
        assert_eq!(c.read(local).unwrap(), (expected, grid.rank(expected), local - 1_100_000));
        let (sv, us) = clock.at(local + 7000).unwrap();
        assert_eq!(grid.date(sv) + u64::from(us), expected + 7000);
    }
    assert_eq!(c.rtt_best(), Some(100_000));
    let p = c.probe(6_100_000);
    assert!(reply(&mut c, p, -200_000, 50_000, 0, 50_000));
    assert_eq!(c.read(6_200_000).unwrap().0, 6_000_000);
}

#[test]
fn clock_stays_frozen_between_publications_when_both_paths_stop() {
    let mut c = Client::new(8);
    let clock = ServerClock::new(crate::clock::Clock::manual());
    let p = c.probe(SECOND);
    assert!(reply(&mut c, p, -200_000, 50_000, 0, 50_000));
    c.publish(3_090_000, None, &clock);
    let freeze = clock.at(3_100_000).unwrap();
    assert_eq!(freeze, (174, 0));
    assert_eq!(clock.at(3_110_000), Some(freeze));
    c.publish(4_000_000, None, &clock);
    assert_eq!(clock.at(4_010_000), Some(freeze));
    assert_eq!(clock.at(3_000_000), Some((168, 0)));
    clock.clear();
    assert_eq!(clock.at(4_010_000), None);
}

#[test]
fn clock_batches_need_a_probe_and_cannot_refresh_a_replayed_tick() {
    let mut c = Client::new(8);
    let clock = ServerClock::new(crate::clock::Clock::manual());
    c.publish(SECOND, Some(75), &clock);
    assert_eq!(clock.now(), None);
    let p = c.probe(SECOND);
    assert!(reply(&mut c, p, 0, 0, 0, 0));
    c.publish(1_400_000, Some(75), &clock);
    // 150 ms déjà consommées en file. Ni le même lot, ni un lot en
    // retard, ni un battement futur ne renouvellent l'estimation.
    for (local, tick) in [(3_100_000, 75), (3_110_000, 74), (3_120_000, 300), (5_100_000, 300), (6_000_000, 200)] {
        c.publish(local, Some(tick), &clock);
        assert_eq!(clock.at(7 * SECOND), Some((195, 0)));
    }
}

#[test]
fn clock_accepts_tick_zero_after_world_counter_wrap() {
    let mut c = Client::new(8);
    let clock = ServerClock::new(crate::clock::Clock::manual());
    let grid = Grid::new(30, SECOND, u64::from(u32::MAX) - 29).unwrap();
    let p = c.probe(SECOND);
    let mark = Mark { grid, session: p.session, sv: grid.sv_origin, us: SECOND };
    assert!(c.receive(p, SECOND, mark, SECOND));
    c.publish(2 * SECOND, Some(0), &clock);
    assert_eq!(clock.at(5 * SECOND), Some((grid.sv_origin + 90, 0)));
}

#[test]
fn stale_probes_expire_and_the_first_fresh_reply_restores_a_frozen_clock() {
    let mut c = Client::new(8);
    let p = c.probe(SECOND);
    assert!(reply(&mut c, p, -200_000, 50_000, 0, 50_000));
    let lost = c.probe(2 * SECOND);
    for k in 1..=18 {
        c.probe(2 * SECOND + k * PROBE_INTERVAL_US);
    }
    assert_eq!(c.in_flight.len(), PENDING);
    assert_eq!(c.read(11 * SECOND).unwrap().0, 2_900_000);
    assert!(!reply(&mut c, lost, -200_000, 100, 9 * SECOND, 100));
    let p = c.probe(12 * SECOND);
    assert!(reply(&mut c, p, -200_000, 280_000, 0, 280_000));
    assert_eq!(c.read(12_560_000), Some((12_360_000, 741, 0)));
    assert_eq!(c.rtt_best(), Some(560_000));
    assert!(c.in_flight.is_empty());
}

#[test]
fn disjoint_time_ranges_keep_the_recent_measurement_and_slew_without_a_jump() {
    let mut c = Client::new(9);
    let p = c.probe(SECOND);
    assert!(reply(&mut c, p, 0, 1000, 0, 1000));
    let p = c.probe(2 * SECOND);
    assert!(reply(&mut c, p, -12_000, 2000, 0, 2000));
    assert_eq!(c.target, -12_000);
    let first = c.read(2_004_000).unwrap().0;
    assert_eq!(first, 2_004_000);
    assert_eq!(c.read(3_004_000).unwrap().0, first + 995_000);
    assert_eq!(c.read(3_004_000).unwrap().0, first + 995_000);
}

// Même suite de réponses pour le meilleur aller-retour et les bornes de chaque sens.
// La comparaison porte sur le calcul du décalage, indépendamment du nombre de sondes en vol.
#[test]
fn compare_clock_error_on_identical_paths() {
    let mut baseline = Vec::new();
    let mut bounds = Vec::new();
    for seed in 1..=128_u64 {
        let mut rng = seed;
        let mut random = |n: u64| {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (rng >> 32) % n
        };
        let mut a = Client::new(seed);
        let mut b = Client::new(seed);
        let mut next = [random(40_001), random(40_001)];
        let mut prev = next;
        for k in 0..120 {
            if k % 4 == 0 {
                prev = next;
                next = [random(40_001), random(40_001)];
            }
            let [up, down] = [0, 1].map(|i| {
                let phase = k % 4;
                let delay = (prev[i] * (4 - phase) + next[i] * phase) / 4;
                180_000 + delay + random(4001) + if random(10) == 0 { 40_000 } else { 0 }
            });
            let local = 2 * SECOND + k * PROBE_INTERVAL_US;
            let receive = local + up + down + 6000;
            for client in [&mut a, &mut b] {
                let probe = client.probe(local);
                assert!(reply(client, probe, 700_000, up, 6000, down));
            }
            let best = a.window.iter().rev().min_by_key(|e| e.trip).unwrap();
            a.target = (best.upper + best.lower) / 2;
            if k >= 8 {
                let expected = receive + 700_000;
                baseline.push(a.read(receive).unwrap().0.abs_diff(expected));
                bounds.push(b.read(receive).unwrap().0.abs_diff(expected));
            }
        }
    }
    let stats = |data: &mut [u64]| {
        data.sort_unstable();
        let n = data.len();
        [data[n / 2], data[n * 95 / 100], data[n * 99 / 100], data[n - 1]]
    };
    let (before, after) = (stats(&mut baseline), stats(&mut bounds));
    println!("Horloge, {} erreurs absolues en µs, médiane/p95/p99/max {before:?} puis {after:?}", bounds.len());
    assert!(after[0] < before[0] && after[1] < before[1]);
}
