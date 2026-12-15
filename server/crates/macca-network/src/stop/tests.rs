use super::*;
use crate::credit::Credit;
use crate::fast_lane::DATAGRAM_MAX;
use crate::simulator::{Profile, Relay};
use crate::{ClientEndpoint, ServerEndpoint, Settings, Identity};
use macca_resources::transport::{Target, Transport};
use macca_sync::{Clip, NetId};
use std::time::Instant;

fn entity(time_ms: u32, clips: ClipPair) -> Message {
    let ped = NetId { index: 3, generation: 9 };
    Message::Entity { payload: EntityMessage::Clips { ped, time_ms, clips }.to_bytes().into() }
}

fn framed(time_ms: u32) -> std::sync::Arc<[u8]> {
    stream::frame_message(&entity(time_ms, ClipPair::NONE), &Limits::DEFAULT).unwrap()
}

#[test]
fn preview_is_only_the_next_message_and_does_not_ack_it() {
    let sequence = crate::sequence::Sequence::new(4, 100);
    let stop = framed(180);
    let pkt = packet(2, &stop, &Limits::DEFAULT).unwrap();
    let mut pending = Pending::default();
    let accept = |p: &mut Pending| p.accept(&pkt, &Limits::DEFAULT, sequence.received_count(), |_, _| true);
    assert!(accept(&mut pending).is_none(), "le message 1 est encore en route");
    sequence.mark_received();
    assert!(accept(&mut pending).is_some());
    assert!(accept(&mut pending).is_none(), "datagramme doublé");
    assert_eq!(sequence.received_count(), 1, "ni accusé ni saut à la reprise");
    assert_eq!(pending.confirm(&stop[stream::HEADER..]), Ok(true));
    sequence.mark_received();
    assert!(accept(&mut pending).is_none(), "datagramme trop tard");
    assert_eq!(pending.confirm(&framed(210)[stream::HEADER..]), Ok(false));
}

#[test]
fn a_stop_is_exact_and_cannot_replace_another_message() {
    let limits = &Limits::DEFAULT;
    let clip = Clip { dict: 1, clip: 1, flags: 1, ..Clip::NONE };
    let start = stream::frame_message(&entity(50, ClipPair::single(clip)), limits).unwrap();
    assert!(packet(3, &start, limits).is_none());
    let mut pkt = packet(3, &framed(100), limits).unwrap();
    let mut pending = Pending::default();
    assert_eq!(pkt.len(), 27);
    for n in 0..SIZE {
        assert!(pending.accept(&pkt[..n], limits, 2, |_, _| true).is_none());
    }
    pkt[9] = 0;
    assert!(pending.accept(&pkt, limits, 2, |_, _| true).is_none());
    pkt[9] = frame::VERSION;
    assert!(pending.accept(&pkt, limits, 2, |_, _| true).is_some());
    assert_eq!(pending.confirm(&framed(101)[stream::HEADER..]), Err(()));
}

#[test]
fn the_copy_requires_support_and_spare_budget() {
    let mut d = vec![KIND_BATCH];
    d.extend_from_slice(&macca_sync::write_batch(11, &[]).unwrap());
    assert_eq!(advertised(&d), macca_sync::READS);
    for version in macca_sync::READS_STOP..=macca_sync::READS {
        d[3] = version;
        assert_eq!(advertised(&d), version);
    }
    for version in 0..macca_sync::READS_STOP {
        d[3] = version;
        assert_eq!(advertised(&d), 0);
    }
    assert!(!Credit::new(64_000, 16_100).take_spare(SIZE));
    let c = Credit::new(64_000, 20_000);
    assert!(c.take_spare(SIZE));
    assert!(c.take_fast(DATAGRAM_MAX));
}

fn response(n: u64) -> Message {
    use macca_resources::time::{Grid, Mark, Probe};
    Message::Response {
        probe: Probe { session: 3, number: n, t0: 7_000_000 },
        t1: 7_200_000,
        mark: Mark { session: 3, grid: Grid::new(60, 50, 0).unwrap(), sv: 432, us: 7_200_100 },
    }
}

#[test]
fn the_only_extra_frame_is_the_previous_unacknowledged_clock() {
    let limits = &Limits::DEFAULT;
    let seq = crate::sequence::Sequence::new(8, 1024);
    let previous = stream::frame_message(&response(1), limits).unwrap();
    let stop = framed(123);
    assert_eq!(seq.note(previous.clone()), 1);
    assert_eq!(seq.note(stop.clone()), 2);
    let pair = macca_sync::READS_CLOCK_STOP;
    for version in 0..pair {
        assert!(previous_clock(&seq, 2, version, limits).is_none());
    }
    assert_eq!(previous_clock(&seq, 2, pair, limits), Some(previous));
    assert!(previous_clock(&seq, 3, pair, limits).is_none());
    seq.ack(1).unwrap();
    assert!(previous_clock(&seq, 2, pair, limits).is_none());
    assert!(previous_clock(&seq, 0, pair, limits).is_none());
    assert!(previous_clock(&seq, 1, pair, limits).is_none());
    assert!(previous_clock(&seq, u64::MAX, pair, limits).is_none());
}

#[test]
fn a_clock_then_a_stop_advance_together_or_only_the_stop_when_next() {
    let limits = &Limits::DEFAULT;
    let c = frame::to_bytes(&response(2), limits).unwrap();
    let stop = framed(120);
    let bytes = &stop[stream::HEADER..];
    let mut d = packet(9, &stop, limits).unwrap().to_vec();
    d[0] = GROUP;
    d.insert(9, 1);
    d.extend_from_slice(&c);
    let mut pending = Pending::default();
    assert!(pending.accept(&d, limits, 6, |_, _| true).is_none(), "action antérieure absente");
    assert!(pending.accept(&d, limits, 7, |n, _| n == 1).is_none(), "file trop petite pour la paire");
    for n in SIZE..d.len() {
        assert!(pending.accept(&d[..n], limits, 7, |_, _| true).is_none());
    }
    let got = pending.accept(&d, limits, 7, |_, _| true).unwrap();
    assert_eq!(got.clock, Some(response(2)));
    assert_eq!(got.stops, [entity(120, ClipPair::NONE)]);
    assert!(pending.accept(&d, limits, 7, |_, _| true).is_none());
    assert_eq!(pending.confirm(&c), Ok(true));
    assert!(pending.accept(&d, limits, 8, |_, _| true).is_none());
    assert_eq!(pending.confirm(bytes), Ok(true));
    assert!(pending.accept(&d, limits, 9, |_, _| true).is_none());
    let next = pending.accept(&d, limits, 8, |n, _| n == 1).unwrap();
    assert_eq!(next.clock, None);
    assert_eq!(next.stops, [entity(120, ClipPair::NONE)]);
    assert_eq!(pending.confirm(bytes), Ok(true));
    assert_eq!(pending.confirm(bytes), Ok(false));
}

#[test]
fn no_other_prefix_or_unconfirmed_change_can_ride_a_stop() {
    let limits = &Limits::DEFAULT;
    let stop = framed(120);
    let mut d = packet(2, &stop, limits).unwrap().to_vec();
    d[0] = GROUP;
    d.insert(9, 1);
    d.extend_from_slice(&stop[stream::HEADER..]);
    let mut pending = Pending::default();
    assert!(pending.accept(&d, limits, 0, |_, _| true).is_none());
    assert!(pending.accept(&d, limits, 1, |_, _| true).is_none());
    d.truncate(SIZE + 1);
    d.extend_from_slice(&frame::to_bytes(&response(1), limits).unwrap());
    d.push(0);
    assert!(pending.accept(&d, limits, 0, |_, _| true).is_none());
    d.pop();
    assert!(pending.accept(&d, limits, 0, |_, _| true).is_some());
    assert_eq!(pending.confirm(&frame::to_bytes(&response(2), limits).unwrap()), Err(()));
}

#[test]
fn four_are_enough_and_the_reserve_and_previous_versions_are_respected() {
    let seq = crate::sequence::Sequence::new(10, 2000);
    let limits = &Limits::DEFAULT;
    for n in 1..=6 { seq.note(framed(n)); }
    let first = packet(1, &framed(1), limits).unwrap();
    let make = |version, spare: usize| {
        let c = Credit::new(64_000, (16_000 + DATAGRAM_MAX + spare) as u32);
        let result = reminder(&first, &seq, version, limits, &c);
        assert!(c.take_fast(DATAGRAM_MAX));
        result.map(|r| r.bytes)
    };
    let reads = macca_sync::READS_CLOCK_STOP;
    assert_eq!(make(reads, SIZE - 1), None);
    assert_eq!(make(reads, SIZE).unwrap(), first);
    for old in macca_sync::READS_STOP..reads {
        assert_eq!(make(old, MAX_SIZE).unwrap(), first);
    }
    for n in 2..=COUNT {
        let size = 10 + n * FRAME;
        let d = make(reads, size).unwrap();
        assert_eq!((d[0], d[9], d.len()), (GROUP, n as u8, size));
    }
    assert_eq!(make(reads, MAX_SIZE).unwrap()[9], COUNT as u8);
}

#[test]
fn an_intervening_message_stops_collection_and_a_received_prefix_is_not_repeated() {
    let limits = &Limits::DEFAULT;
    let seq = crate::sequence::Sequence::new(10, 2000);
    seq.note(framed(1));
    seq.note(framed(2));
    seq.note(framed(3));
    seq.note(stream::frame_message(&response(4), limits).unwrap());
    seq.note(framed(5));
    let first = packet(1, &framed(1), limits).unwrap();
    let d = reminder(&first, &seq, macca_sync::READS_CLOCK_STOP, limits, &Credit::new(0, 0)).unwrap().bytes;
    assert_eq!(d[9], 3);
    let mut p = Pending::default();
    for size in 0..d.len() {
        assert!(p.accept(&d[..size], limits, 0, |_, _| true).is_none());
    }
    for (index, wrong) in [(9, 0), (9, 5), (10 + 2 * FRAME, 0)] {
        let mut invalid = d.clone();
        invalid[index] = wrong;
        assert!(p.accept(&invalid, limits, 0, |_, _| true).is_none());
    }
    let mut invalid = d.clone();
    invalid[1..9].copy_from_slice(&u64::MAX.to_le_bytes());
    assert!(p.accept(&invalid, limits, u64::MAX - 1, |_, _| true).is_none());
    assert!(p.accept(&d, limits, 0, |n, _| n <= 2).is_none());
    assert!(p.accept(&d, limits, 0, |_, size| size < 3 * (FRAME + stream::HEADER)).is_none());
    let got = p.accept(&d, limits, 1, |n, size| n == 2 && size == 2 * (FRAME + stream::HEADER)).unwrap();
    assert_eq!(got.stops, [entity(2, ClipPair::NONE), entity(3, ClipPair::NONE)]);
    assert_eq!(p.confirm(&framed(2)[stream::HEADER..]), Ok(true));
    assert!(p.accept(&d, limits, 2, |_, _| true).is_none());
    assert_eq!(p.confirm(&framed(3)[stream::HEADER..]), Ok(true));
    assert!(p.accept(&d, limits, 3, |_, _| true).is_none());
}

fn until(condition: impl Fn() -> bool) {
    let start = Instant::now();
    while !condition() {
        assert!(start.elapsed() < Duration::from_secs(15), "délai de la liaison dépassé");
        std::thread::sleep(Duration::from_millis(3));
    }
}

#[test]
#[ignore = "deux coupures sur QUIC local et reprise entre le rappel et la confirmation"]
fn resume_after_a_preview_does_not_repeat_the_stop() {
    resume(false);
}

#[test]
#[ignore = "deux coupures QUIC et reprise avec réponse d'horloge et arrêt anticipés"]
fn resume_after_a_pair_confirms_both_in_order_without_repeating_them() {
    resume(true);
}

fn resume(pair: bool) {
    let settings = Settings { inactivity_delay: Duration::from_secs(3), ..Default::default() };
    let identity = Identity::from_bytes(&[42u8; 32]).unwrap();
    let mut s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity, settings.clone()).unwrap();
    let profile = Profile { min_delay: Duration::from_millis(200), max_delay: Duration::from_millis(200), ..Profile::PERFECT };
    let relay = Relay::launch(s.address(), profile, profile, 32).unwrap();
    let mut c = ClientEndpoint::connect(relay.address(), s.public_key().pinned(), settings).unwrap();
    let id = c.player();
    let client = c.fast_lane();
    let server = s.fast_lane();
    client.send(&macca_sync::write_batch(40, &[]).unwrap()).unwrap();
    until(|| server.receive().is_some());
    let receive = |c: &mut ClientEndpoint, expected: u32| {
        let start = Instant::now();
        loop {
            if let Some((_, m)) = c.receive() {
                let Message::Entity { payload } = m else { panic!("{m:?}") };
                let Message::Entity { payload: wanted } = entity(expected, ClipPair::NONE) else { unreachable!() };
                assert_eq!(payload, wanted);
                break;
            }
            assert!(start.elapsed() < Duration::from_secs(10));
            std::thread::sleep(Duration::from_millis(3));
        }
    };
    relay.cut(true);
    if pair { s.send(Target::Player(id), response(19)).unwrap(); }
    s.send(Target::Player(id), entity(100, ClipPair::NONE)).unwrap();
    std::thread::sleep(Duration::from_millis(75));
    relay.cut(false);
    if pair {
        let start = Instant::now();
        loop {
            if let Some((_, first)) = c.receive() {
                assert_eq!(first, response(19));
                break;
            }
            assert!(start.elapsed() < Duration::from_secs(10), "réponse d'horloge absente");
            std::thread::sleep(Duration::from_millis(3));
        }
    }
    receive(&mut c, 100);
    relay.cut(true);
    assert_eq!(client.stats().stops_advanced, 1, "l'arrêt devait devancer le flux");
    assert_eq!(client.stats().clocks_advanced, u64::from(pair));
    let monitor = c.monitor();
    until(|| monitor.in_resume().is_some());
    relay.cut(false);
    until(|| monitor.resumes() == 1);
    s.send(Target::Player(id), entity(300, ClipPair::NONE)).unwrap();
    receive(&mut c, 300);
    assert_eq!(client.stats().stops_advanced, 1);
    assert_eq!(client.stats().clocks_advanced, u64::from(pair));
    assert_eq!(c.player(), id);
}

#[test]
#[ignore = "quatre personnages s'arrêtent pendant une coupure de 85 ms"]
fn simultaneous_stops_are_not_held_behind_the_first_one() {
    let settings = Settings::default();
    let identity = Identity::from_bytes(&[51u8; 32]).unwrap();
    let mut server = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &identity, settings.clone()).unwrap();
    let profile = Profile { min_delay: Duration::from_millis(200), max_delay: Duration::from_millis(200), ..Profile::PERFECT };
    let relay = Relay::launch(server.address(), profile, profile, 47).unwrap();
    let mut client = ClientEndpoint::connect(relay.address(), server.public_key().pinned(), settings).unwrap();
    let id = client.player();
    let lane = client.fast_lane();
    lane.send(&macca_sync::write_batch(40, &[]).unwrap()).unwrap();
    until(|| server.fast_lane().receive().is_some());
    let mut received = Vec::new();
    let mut expected = vec![response(100)];
    for index in 1..=4 {
        let ped = NetId { index, generation: 4 };
        let stop = EntityMessage::Clips { ped, time_ms: 3200, clips: ClipPair::NONE };
        expected.push(Message::Entity { payload: stop.to_bytes().into() });
    }
    let start = Instant::now();
    relay.cut(true);
    for m in &expected {
        server.send(Target::Player(id), m.clone()).unwrap();
    }
    // Après les quatre arrêts, le reste doit attendre le flux habituel.
    expected.push(response(101));
    server.send(Target::Player(id), response(101)).unwrap();
    std::thread::sleep(Duration::from_millis(85));
    relay.cut(false);
    while received.len() < expected.len() {
        if let Some((_, m)) = client.receive() {
            assert_eq!(m, expected[received.len()]);
            received.push(start.elapsed().as_millis());
        }
        assert!(start.elapsed() < Duration::from_secs(15));
        std::thread::sleep(Duration::from_millis(2));
    }
    let stats = lane.stats();
    println!("Arrêts groupés à 400 ms, horloge, quatre arrêts et suite en ms {received:?}, {} arrêts anticipés, {} octets", stats.stops_advanced, stats.bytes_received);
    assert_eq!(stats.clocks_advanced, 1);
    assert_eq!(stats.stops_advanced, 4);
    assert_eq!(server.monitor().measures()[0].fast_lane.stops_sent, 1);
}
