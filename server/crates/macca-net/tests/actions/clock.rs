//! Suspendre uniquement les réponses d'horloge à la sortie de la liaison d'essai.
use super::*;
use macca_link::game::LinkTransport;
use macca_resources::scriptings::Catalog;
use macca_resources::transport::{Message, Origin, Target, Transport};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

#[derive(Default)]
struct Gate {
    closed: AtomicBool,
    dropped: AtomicUsize,
    passed: AtomicUsize,
}

struct Filter(LinkTransport, Arc<Gate>);

impl Transport for Filter {
    fn world_tick(&self) -> Option<u32> {
        self.0.world_tick()
    }

    fn send(&mut self, target: Target, message: Message) -> Result<(), String> {
        self.0.send(target, message)
    }

    fn receive(&mut self) -> Option<(Origin, Message)> {
        loop {
            let delivery = self.0.receive()?;
            if matches!(delivery.1, Message::Response { .. }) {
                if self.1.closed.load(Relaxed) {
                    self.1.dropped.fetch_add(1, Relaxed);
                    continue;
                }
                self.1.passed.fetch_add(1, Relaxed);
            }
            return Some(delivery);
        }
    }

    fn catalog(&mut self) -> Option<Arc<Catalog>> {
        self.0.catalog()
    }
}

#[test]
#[ignore = "serveur et deux macca-net, quatre secondes sans réponse aux sondes chez B"]
fn positions_keep_time_when_clock_replies_are_missing() {
    let d = tempfile::tempdir().unwrap();
    let (_server, address, key) = start(d.path());
    let a = Client::connect(address, &key, &d.path().join("a"));
    let gate = Arc::new(Gate::default());
    let filter = gate.clone();
    let b = Client::connect_with(address, &key, &d.path().join("b"), move |t| Box::new(Filter(t, filter)));
    let mut seq = 0;
    let (from_b, from_a) = meet(&a, &b, &mut seq);
    let clock = road::clock(&b);
    gate.closed.store(true, Relaxed);
    let first = clock.now().unwrap();
    let begin = Instant::now();
    let mut error = 0;
    let mut last = first;
    let scene = |(tick, offset): (u64, u16)| (tick * 1_000_000).div_ceil(60) + u64::from(offset);
    while begin.elapsed() < Duration::from_secs(4) {
        seq += 1;
        a.sample(seq, 10.0 + seq as f32 * 0.02);
        b.sample(seq, 12.0 + seq as f32 * 0.02);
        if let Some(now) = clock.now() {
            assert!(now >= last);
            last = now;
            let elapsed = begin.elapsed().as_micros() as u64;
            error = error.max((scene(now) - scene(first)).abs_diff(elapsed));
        }
        std::thread::sleep(Duration::from_millis(16));
    }
    let dropped = gate.dropped.load(Relaxed);
    println!("Horloge sans réponses, filtrées={dropped} écart_max_us={error} battements={}", last.0 - first.0);
    assert!(dropped >= 6 && error < 100_000);
    for (observer, slot, other, base) in [(&a, from_b, b.ped, 12.0), (&b, from_a, a.ped, 10.0)] {
        let state = observer.game.link.poses().read_remote(slot).unwrap();
        // Une pose compacte renumérote les réceptions. Vérifier la date et
        // la position réellement lues dans les cases, dans chaque sens.
        let Some(Pose::Ped(ped)) = state.latest() else { panic!("personnage absent") };
        assert_eq!(ped.header.netid, other);
        assert!(last.0.abs_diff(u64::from(ped.header.tick)) < 20, "{ped:?} à {last:?}");
        assert!((ped.position[0] - (base + seq as f32 * 0.02)).abs() < 0.4, "{ped:?}, séquence source {seq}");
    }
    let passed = gate.passed.load(Relaxed);
    gate.closed.store(false, Relaxed);
    let reopened = Instant::now();
    while gate.passed.load(Relaxed) == passed {
        assert!(reopened.elapsed() < Duration::from_secs(2));
        std::thread::sleep(Duration::from_millis(10));
    }
    std::thread::sleep(Duration::from_millis(50));
    let elapsed = begin.elapsed().as_micros() as u64;
    assert!((scene(clock.now().unwrap()) - scene(first)).abs_diff(elapsed) < 100_000);
}
