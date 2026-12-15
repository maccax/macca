//! Squelette à 20 Hz en plus de la position du personnage. Relever chaque
//! arrivée sur le fil des corps avant le dessin.
use super::*;
use macca_sync::Body;

type Arrival = (Instant, Option<u64>, Body);

/// Nombre de consultations où la file ET le trajet justifient l'espacement.
/// Une consultation ne correspond pas forcément à un envoi évité.
pub(super) fn pressure(server: &Program, start: Instant) {
    if std::env::var_os("MACCA_CONVOY_BUFFER").is_none() { return; }
    let mut counts = std::collections::BTreeMap::<u32, usize>::new();
    for (when, line) in server.lines.0.lock().unwrap().iter() {
        let Some(row) = line.strip_prefix("macca-body-pressure ") else { continue };
        let Some(elapsed) = when.checked_duration_since(start) else { continue };
        if elapsed.as_micros() < u128::from(DURATION_US) {
            let id = row.split_whitespace().next().unwrap().parse().unwrap();
            *counts.entry(id).or_default() += 1;
        }
    }
    println!("Pression corps par joueur {counts:?}");
}

pub(super) struct Run {
    next: u64,
    sent: Vec<Body>,
    listeners: Vec<Receiver<Arrival>>,
}

impl Run {
    pub(super) fn open<'a>(people: impl Iterator<Item = (&'a Client, &'a ServerClock)>, source: NetId) -> Self {
        let listeners = people.map(|(client, reference)| {
            let (tx, rx) = channel();
            let clock = reference.clone();
            client.game.link.receive_bodies(Box::new(move |bytes| {
                if let Ok(EntityMessage::Body { ped, body }) = EntityMessage::from_bytes(bytes)
                    && ped == source
                {
                    let _ = tx.send((Instant::now(), clock.now().map(scene_us), body));
                }
            }));
            rx
        }).collect();
        Self { next: 0, sent: Vec::with_capacity(368), listeners }
    }

    pub(super) fn publish(&mut self, driver: &Client, clock: &ServerClock, us: u64, make: impl FnOnce(u32) -> Body) {
        if us < self.next || us >= DURATION_US { return; }
        let Some(at) = clock.now() else { return };
        let ms = u32::try_from(scene_us(at) / 1000).unwrap();
        if self.sent.last().is_some_and(|b| b.time_ms >= ms) { return; }
        let body = make(ms);
        assert_eq!(body.time_ms, ms);
        driver.game.link.poses().send_entity(&EntityMessage::Body { ped: driver.ped, body }).unwrap();
        self.sent.push(body);
        self.next = (us / 50_000 + 1) * 50_000;
    }

    pub(super) fn report(self, start: Instant, dir: Option<&Path>) {
        assert!(self.sent.len() > 300);
        let mut complete = true;
        let mut recent = true;
        for (seat, rx) in self.listeners.into_iter().enumerate() {
            let mut out = String::from("arrival_us\tcapture_ms\thost_us\n");
            let mut peak = 0;
            let mut count = 0;
            let mut last = 0;
            let mut old = 0;
            for (when, at, body) in rx.try_iter() {
                let n = self.sent.binary_search_by_key(&body.time_ms, |b| b.time_ms).expect("corps inconnu");
                assert_eq!(body, self.sent[n], "corps altéré");
                let us = at.expect("horloge absente à la réception du corps");
                peak = peak.max((us / 1000).saturating_sub(u64::from(body.time_ms)));
                old += usize::from(body.time_ms <= last);
                last = last.max(body.time_ms);
                count += 1;
                out.push_str(&format!("{us}\t{}\t{}\n", body.time_ms, when.duration_since(start).as_micros()));
            }
            println!("Squelette siège={seat} reçus={count}/{} dépassés={old} âge_max_ms={peak}", self.sent.len());
            if let Some(dir) = dir {
                std::fs::write(dir.join(format!("body-{seat}.tsv")), out).unwrap();
            }
            complete &= count > self.sent.len() / 2;
            recent &= self.sent.last().unwrap().time_ms.saturating_sub(last) < 500;
        }
        assert!(complete, "moins de la majorité des corps reçue");
        assert!(recent, "corps absent à l'arrivée");
    }
}
