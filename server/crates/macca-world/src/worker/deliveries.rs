//! Ordre des messages du monde et coût de leur passage aux scripts.

use super::*;

fn sample(n: usize) -> Deliveries {
    let mut entries = Vec::with_capacity(n);
    for i in 0..n {
        let player = (i % 256) as u32 + 1;
        let index = (i / 256) as u32;
        let id = NetId { index, generation: 3 };
        let m = if i < n / 2 {
            EntityMessage::Seat { ped: id, vehicle: NetId::NONE, seat: -3 }
        } else {
            EntityMessage::Parked {
                vehicle: id, epoch: 2, tick: index, flags: 0,
                position: [index as f32, 3.0, 1.0], rotation: [-901, 0, 0],
            }
        };
        entries.push((player, m));
    }
    entries
}

#[test]
fn a_single_tick_reaches_scripts_in_its_original_buffer() {
    let (send, receive) = channel();
    let mut local = Local::default();
    assert!(take_deliveries(&receive, &mut local).is_empty());
    let entries = sample(2048);
    let buffer = entries.as_ptr();
    send.send(entries).unwrap();
    let got = take_deliveries(&receive, &mut local);
    assert_eq!(got.as_ptr(), buffer);
    assert_eq!(got, sample(2048));
    assert!(take_deliveries(&receive, &mut local).is_empty());
}

#[test]
fn a_late_script_reads_ticks_in_order_and_tags_only_the_first_matching_reply() {
    let (send, receive) = channel();
    let mut local = Local::default();
    let active = NetId { index: 3, generation: 4 };
    let previous = NetId { generation: 3, ..active };
    local.requested.insert(7, DriveRequest { token: 19, active, awaiting: true });
    let reply = |vehicle| EntityMessage::Driving { vehicle, epoch: 11 };
    let mut expected = vec![(7, reply(previous)), (8, reply(active))];
    send.send(expected.clone()).unwrap();
    send.send(vec![(7, reply(active))]).unwrap();
    expected.push((7, EntityMessage::DrivingNew { token: 19, vehicle: active, epoch: 11 }));
    let mut last = sample(203);
    last.push((7, reply(active)));
    expected.extend_from_slice(&last);
    send.send(last).unwrap();
    drop(send);
    assert_eq!(take_deliveries(&receive, &mut local), expected);
    assert!(!local.requested[&7].awaiting);
    assert!(take_deliveries(&receive, &mut local).is_empty());
}

#[test]
#[ignore = "passage du monde aux scripts, en release sans autre mesure"]
fn delivery_cost_for_a_script_that_reads_after_the_world() {
    for (size, runs) in [(1, 3000), (128, 2000), (32768, 24), (130560, 24)] {
        let entries = sample(size);
        let mut local = Local::default();
        local.requested.insert(1, DriveRequest { token: 1, active: NetId::NONE, awaiting: false });
        let (send, receive) = channel();
        let (batch, batches) = channel();
        let mut held = Vec::new();
        let mut times = [Vec::new(), Vec::new()];
        for step in 0..=runs {
            // Même production des messages dans les deux cas. Avant, la capacité de held
            // survivait au battement. Après, le monde repart d'un vecteur vide à chaque envoi.
            for mode in [step % 2, 1 - step % 2] {
                let start = Instant::now();
                let got: Deliveries = if mode == 0 {
                    held.extend_from_slice(&entries);
                    for item in held.drain(..) { send.send(item).unwrap(); }
                    receive.try_iter().map(|(player, message)| {
                        if let EntityMessage::Driving { vehicle, epoch } = message
                            && let Some(r) = local.requested.get_mut(&player)
                            && r.active == vehicle && r.awaiting
                        {
                            r.awaiting = false;
                            return (player, EntityMessage::DrivingNew { token: r.token, vehicle, epoch });
                        }
                        (player, message)
                    }).collect()
                } else {
                    batch.send(entries.clone()).unwrap();
                    take_deliveries(&batches, &mut local)
                };
                let elapsed = start.elapsed().as_nanos();
                assert_eq!(got, entries);
                if step > 0 { times[mode].push(elapsed); }
            }
        }
        for (mode, t) in times.iter_mut().enumerate() {
            t.sort_unstable();
            println!("Livraison lot={mode} messages={size} n={runs} ns p50={} p95={} max={}",
                t[(runs - 1) / 2], t[(runs * 95).div_ceil(100) - 1], t[runs - 1]);
        }
    }
}
