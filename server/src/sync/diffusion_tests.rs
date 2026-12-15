//! Contrôles de l'ordre des messages et banc de sérialisation des sorties simultanées.

#[allow(dead_code, unused_imports)]
#[path = "../../crates/macca-bench/src/system.rs"]
mod system;

use super::diffusion::{encode, separate, may_repeat, Messages, Encoded, MIN_BATCH, SLOTS};
use macca_sync::{EntityMessage, NetId};
use std::sync::Arc;
use std::collections::HashSet;
use std::hint::black_box;
use std::time::Instant;

fn id(index: u32) -> NetId {
    NetId { index, generation: 1 }
}

fn exit(driver: u32) -> EntityMessage {
    EntityMessage::Seat { ped: id(2 * driver), vehicle: NetId::NONE, seat: -3 }
}

fn parked(driver: u32) -> EntityMessage {
    EntityMessage::Parked {
        vehicle: id(2 * driver + 1), epoch: 2, tick: 1008, flags: 0,
        position: [(driver % 16) as f32 * 4.0, (driver / 16) as f32 * 6.0, 1.0],
        rotation: [1, -2, 3],
    }
}

// Chaque conducteur est vu par les voisins qui le suivent. Les sorties sont émises
// par personnage, les stationnements par témoin. Chaque paire garde cet ordre.
fn simultaneous(players: u32, neighbors: u32) -> Messages {
    let mut messages = Vec::with_capacity((2 * players * neighbors) as usize);
    for driver in 0..players {
        for k in 1..=neighbors {
            messages.push((1 + (driver + k) % players, exit(driver)));
        }
    }
    for witness in 0..players {
        for k in 1..=neighbors {
            messages.push((1 + witness, parked((players + witness - k) % players)));
        }
    }
    messages
}

fn ordinary(n: u32) -> Messages {
    (0..n).map(|i| {
        let netid = id(i);
        let player = i % 8 + 1;
        let message = match i % 3 {
            0 => EntityMessage::Remove { netid },
            1 => EntityMessage::Player { ped: netid, player },
            _ => EntityMessage::Ownership { netid, epoch: 2, owner: player, effective_tick: 200 },
        };
        (player, message)
    }).collect()
}

// Les Arc sont tous vivants pendant le comptage. Chaque adresse distincte représente
// une allocation d'octets partagés précédée d'un appel à EntityMessage::to_bytes.
fn buffers(batch: &Encoded) -> usize {
    batch.iter().map(|(_, b)| b.as_ptr()).collect::<HashSet<_>>().len()
}

#[test]
fn shared_bytes_keep_every_delivery_and_order_across_players() {
    for n in [0, 1, MIN_BATCH - 1, MIN_BATCH, 128] {
        let batch = ordinary(n as u32);
        assert!(!may_repeat(&batch));
        let coded = encode(batch.clone());
        assert_eq!(coded, separate(batch));
        assert_eq!(buffers(&coded), n);
    }
    let distinct = (0..128).map(|i| (1, exit(i))).collect::<Messages>();
    assert!(!may_repeat(&distinct));
    let small = vec![(1, exit(7)); MIN_BATCH - 1];
    assert_eq!(buffers(&encode(small)), MIN_BATCH - 1);
    let repeated = vec![(1, exit(7)); MIN_BATCH];
    assert_eq!(buffers(&encode(repeated)), 1);
    let batch = simultaneous(32, 17);
    assert!(may_repeat(&batch));
    let coded = encode(batch.clone());
    assert_eq!(coded, separate(batch.clone()));
    assert_eq!(buffers(&coded), 64);
    assert!(Arc::ptr_eq(&coded[0].1, &coded[1].1));
    assert!(!Arc::ptr_eq(&coded[0].1, &encode(batch)[0].1));
}

#[test]
fn collisions_and_state_changes_preserve_wire_bits() {
    let mut batch = vec![(1, exit(2)); SLOTS];
    let ped = id(4);
    let car = id(5);
    let occupied = EntityMessage::Seat { ped, vehicle: car, seat: 1 };
    let mut changes = vec![
        occupied,
        EntityMessage::Seat { ped, vehicle: car, seat: 0 },
        EntityMessage::Seat { ped, vehicle: NetId { generation: 2, ..car }, seat: 0 },
        EntityMessage::Seat { ped: NetId { generation: 2, ..ped }, vehicle: car, seat: 1 },
        exit(2 + SLOTS as u32 / 2),
        exit(2),
        EntityMessage::Remove { netid: ped },
        EntityMessage::Remove { netid: ped },
    ];
    for field in 0..9 {
        changes.push(parked(2));
        let mut m = parked(2);
        let EntityMessage::Parked { vehicle, epoch, tick, flags, position, rotation } = &mut m else { unreachable!() };
        match field {
            0 => vehicle.generation += 1,
            1 => *epoch += 1,
            2 => *tick += 1,
            3 => *flags += 1,
            4 => rotation[2] += 1,
            5 => position[1] = -0.0,
            6 => position[2] += 0.5,
            7 => vehicle.index += SLOTS as u32,
            _ => *tick = 0,
        }
        changes.push(m);
    }
    batch.extend(changes.into_iter().enumerate().map(|(i, m)| (1 + (i % 2) as u32, m)));
    let coded = encode(batch.clone());
    assert_eq!(coded, separate(batch));
    assert!(!Arc::ptr_eq(&coded[SLOTS + 6].1, &coded[SLOTS + 7].1));
}

fn measure(cycles: &system::Cycles, label: &str, messages: Messages, expected: usize) {
    let before = separate(messages.clone());
    let after = encode(messages.clone());
    assert_eq!(before, after);
    let allocations = [buffers(&before), buffers(&after)];
    assert_eq!(allocations, [messages.len(), expected]);
    let bytes: usize = before.iter().map(|(_, b)| b.len()).sum();
    drop((before, after));

    let mut times = [Vec::new(), Vec::new()];
    let mut cpu = [Vec::new(), Vec::new()];
    let repeat = (1024 / messages.len()).max(1);
    for n in 0..26 {
        for variant in [n % 2, 1 - n % 2] {
            let operation = [separate, encode][variant];
            let inputs = vec![messages.clone(); repeat];
            let mut outputs = Vec::with_capacity(repeat);
            let first = cycles.read(None);
            let start = Instant::now();
            for input in inputs {
                outputs.push(black_box(operation(black_box(input))));
            }
            let elapsed = start.elapsed().as_nanos();
            let last = cycles.read(None);
            if n >= 2 {
                times[variant].push(elapsed / repeat as u128);
                if let Some((a, b)) = first.zip(last) {
                    cpu[variant].push(((b - a) as f64 * 1e9 / cycles.frequency() / repeat as f64) as u64);
                }
            }
        }
    }
    let summary = times.map(|mut t| {
        t.sort_unstable();
        (t[(t.len() - 1) / 2], t[(t.len() * 95).div_ceil(100) - 1])
    });
    let thread = cpu.map(|mut t| {
        t.sort_unstable();
        t.get(t.len().saturating_sub(1) / 2).copied()
    });
    println!("{label} messages={} octets={bytes} Arc distincts={allocations:?} ns (p50, p95) ancien puis nouveau={summary:?} CPU p50={thread:?}", messages.len());
}

#[test]
#[ignore = "mesure en release, sans autre charge sur la machine"]
fn cost_of_shared_payloads() {
    let cycles = system::Cycles::calibrate();
    measure(&cycles, "ordinaire 8", ordinary(8), 8);
    measure(&cycles, "ordinaire 128", ordinary(128), 128);
    measure(&cycles, "sièges distincts", (0..128).map(|i| (1, exit(i))).collect(), 128);
    measure(&cycles, "sorties 256 x 64", simultaneous(256, 64), 512);
    measure(&cycles, "sorties 256 x 255", simultaneous(256, 255), 512);
}
