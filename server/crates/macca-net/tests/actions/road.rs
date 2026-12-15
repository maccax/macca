//! Deux hôtes sans rendu, le second en passager. La trace distingue les écritures
//! locales du pilote des poses effectivement publiées dans les cases distantes de B.

use super::*;
use macca_link::table::LOCAL_VEHICLE;
use macca_resources::time::ServerClock;
use macca_sync::{
    KIND_VEHICLE, VehiclePose, angle_from_radians, angle_to_radians, cm_per_second,
    heading_from_radians, heading_to_radians, mrad_per_second, vehicle_flags,
};
use std::io::{BufWriter, Write};

#[path = "road/bodies.rs"]
mod bodies;
#[path = "road/sprint.rs"]
mod sprint;
#[path = "road/convoy.rs"]
mod convoy;
#[path = "road/gestures.rs"]
mod gestures;

const SPEED: f64 = 300.0 / 3.6;
const BRAKING: f64 = 9.0;
const STOP: f64 = 16.5;
const DURATION_US: u64 = 18_250_000;
const CUTS: [(u64, u64); 2] = [(2_800_000, 3_140_000), (6_850_000, 7_350_000)];

/// Utiliser le réglage du serveur sans la surcharge du banc de développement.
fn queue_setting() -> String {
    let Ok(value) = std::env::var("MACCA_ROAD_QUEUE") else { return String::new() };
    assert!(std::env::var_os("MACCA_CONVOY_BUFFER").is_none(), "choisir une seule source de réglage");
    let bytes = value.parse::<usize>().expect("file en octets");
    assert!(macca_network::SERVER_DATAGRAM_RANGE.contains(&bytes));
    println!("File du serveur en octets {bytes}");
    format!("set network_datagramBufferBytes {bytes}\n")
}

pub(super) fn clock(client: &Client) -> ServerClock {
    let start = Instant::now();
    loop {
        if let Some(c) = client.game.layer.get().and_then(|l| l.server_clock())
            && let Some(hz) = c.hz() && c.now().is_some()
        {
            assert_eq!(hz, 60);
            return c;
        }
        assert!(start.elapsed() < DELAY, "horloge absente chez {:?}", client.ped);
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn scene_us((tick, offset): (u64, u16)) -> u64 {
    (tick * 1_000_000).div_ceil(60) + u64::from(offset)
}

fn capture(pose: &Pose) -> u64 {
    let h = pose.header();
    scene_us((u64::from(h.tick), h.offset_us))
}

// Angle, vitesse de lacet, vitesse au sol. Entrée et sortie de l'arc en 250 ms,
// puis chicane à courbure sinusoïdale. Accélération latérale au plus 15 m/s².
fn motion(t: f64) -> (&'static str, f64, f64, f64) {
    const RATE: f64 = 0.16;
    const RAMP: f64 = 0.25;
    const END: f64 = RATE * (4.0 - RAMP);
    if t < 1.0 {
        ("straight", 0.0, 0.0, SPEED)
    } else if t < 5.0 {
        let u = t - 1.0;
        let (yaw, turn) = if u < RAMP {
            (RATE * u * u / (2.0 * RAMP), RATE * u / RAMP)
        } else if u > 4.0 - RAMP {
            let left = 4.0 - u;
            (END - RATE * left * left / (2.0 * RAMP), RATE * left / RAMP)
        } else {
            (RATE * (u - RAMP / 2.0), RATE)
        };
        ("curve", yaw, turn, SPEED)
    } else if t < BRAKING {
        let omega = std::f64::consts::FRAC_PI_2;
        let (sin, cos) = (omega * (t - 5.0)).sin_cos();
        ("chicane", END + 0.18 * (1.0 - cos) / omega, 0.18 * sin, SPEED)
    } else if t < STOP {
        ("brake", END, 0.0, SPEED * (STOP - t) / (STOP - BRAKING))
    } else {
        ("stop", END, 0.0, 0.0)
    }
}

struct Road {
    seconds: f64,
    x: f64,
    y: f64,
}

impl Road {
    fn sample(&mut self, t: f64, header: Header) -> VehiclePose {
        // Intégration au point milieu, pas de 2 ms au plus, même après une image sautée.
        while self.seconds < t {
            let end = (self.seconds + 0.002).min(t);
            let (_, yaw, _, speed) = motion((self.seconds + end) / 2.0);
            let (sin, cos) = yaw.sin_cos();
            let distance = (end - self.seconds) * speed;
            self.x -= sin * distance;
            self.y += cos * distance;
            self.seconds = end;
        }
        let (_, yaw, turn, speed) = motion(t);
        let (sin, cos) = yaw.sin_cos();
        let (throttle, brake) = if t < BRAKING { (96, 0) } else { (0, 225) };
        VehiclePose {
            header,
            flags: vehicle_flags::CONTROLS | vehicle_flags::ENGINE,
            position: [self.x as f32, self.y as f32, 30.0],
            rotation: [0, 0, angle_from_radians(yaw as f32)],
            velocity: [cm_per_second((-sin * speed) as f32), cm_per_second((cos * speed) as f32), 0],
            angular_velocity: [0, 0, mrad_per_second(turn as f32)],
            steering: (turn * 100.0).round() as i8,
            throttle,
            brake,
        }
    }
}

fn seated(client: &Client, car: &VehiclePose, time: (u64, u16), seq: u32, passenger: bool) {
    let offset = if passenger { [1.0, 0.0] } else { [0.0, 0.0] };
    seated_at(client, car, time, seq, offset);
}

fn seated_at(client: &Client, car: &VehiclePose, time: (u64, u16), seq: u32, offset: [f32; 2]) {
    let header = Header { netid: client.ped, epoch: client.epoch, sequence: seq, tick: time.0 as u32, offset_us: time.1 };
    let yaw = angle_to_radians(car.rotation[2]);
    let (mut position, mut velocity) = (car.position, car.velocity);
    if offset != [0.0; 2] {
        let (sin, cos) = yaw.sin_cos();
        let turn = f32::from(car.angular_velocity[2]) / 1000.0;
        let dx = cos * offset[0] - sin * offset[1];
        let dy = sin * offset[0] + cos * offset[1];
        position[0] += dx;
        position[1] += dy;
        velocity[0] -= cm_per_second(turn * dy);
        velocity[1] += cm_per_second(turn * dx);
    }
    let pose = PedPose { header, position, velocity, heading: heading_from_radians(yaw), gait: Gait::Still, flags: 0 };
    client.game.link.poses().write_local(LOCAL_PED, &Pose::Ped(pose)).unwrap();
}

struct Row {
    kind: char,
    arrival_us: u64,
    // Même tour de boucle et même Instant de départ pour tous les participants.
    host_us: u64,
    pose: Pose,
    cut: usize,
}

fn save(path: &Path, rows: &[Row], origin: u64) -> std::io::Result<()> {
    let file = std::fs::OpenOptions::new().write(true).create_new(true).open(path)?;
    let mut out = BufWriter::new(file);
    writeln!(out, "kind\tarrival_us\tcapture_us\tseq\tx\ty\tz\tvx\tvy\tvz\trx\try\trz\twx\twy\twz\tphase\tcut\tflags\tsteering\tthrottle\tbrake\thost_us")?;
    for row in rows {
        let us = capture(&row.pose);
        let phase = motion(us.saturating_sub(origin) as f64 / 1e6).0;
        let (xyz, velocity, angles, angular, flags, steering, throttle, brake) = match row.pose {
            Pose::Vehicle(v) => (
                v.position, v.velocity, v.rotation.map(angle_to_radians), v.angular_velocity,
                v.flags, v.steering, v.throttle, v.brake,
            ),
            Pose::Ped(p) => (
                p.position, p.velocity, [0.0, 0.0, heading_to_radians(p.heading)], [0; 3],
                u16::from(p.flags), 0, 0, 0,
            ),
        };
        write!(out, "{}\t{}\t{us}\t{}", row.kind, row.arrival_us, row.pose.header().sequence)?;
        let v = velocity.map(|x| f32::from(x) / 100.0);
        let w = angular.map(|x| f32::from(x) / 1000.0);
        for value in xyz.into_iter().chain(v).chain(angles).chain(w) {
            write!(out, "\t{value}")?;
        }
        writeln!(out, "\t{phase}\t{}\t{flags}\t{steering}\t{throttle}\t{brake}\t{}", row.cut, row.host_us)?;
    }
    out.flush()
}

struct Feed {
    kind: char,
    slot: u16,
    id: NetId,
    epoch: u32,
    count: u32,
    overwritten: usize,
}

// Même horloge locale pour les deux directions et la lecture des deux cases.
// Les premières trames du relais peuvent être des acquittements sans pose.
#[derive(Default)]
struct Recovery {
    open_us: u64,
    counts: [u64; 4],
    first: [Option<u64>; 4],
}

fn progress(relay: &Relay, car: &Feed, driver: &Feed) -> [u64; 4] {
    let [up, down] = relay.directions();
    [up, down, car.count.into(), driver.count.into()]
}

impl Feed {
    fn open(b: &Client, kind: char, slot: u16, id: NetId, epoch: u32) -> Self {
        let state = b.game.link.poses().read_remote(slot).unwrap();
        assert_eq!(state.netid, id);
        Feed { kind, slot, id, epoch, count: state.count, overwritten: 0 }
    }

    fn read(&mut self, b: &Client, clock: &ServerClock, cut: usize, origin: u64, host_us: u64, rows: &mut Vec<Row>) {
        let Ok(state) = b.game.link.poses().read_remote(self.slot) else { return };
        assert_eq!(state.netid, self.id);
        if state.count == self.count { return; }
        let Some(now) = clock.now() else { return };
        let n = state.count.checked_sub(self.count).expect("case réinitialisée") as usize;
        // Une rafale peut dépasser les quatre emplacements entre deux lectures.
        // Le pont ne verra que les poses restantes. Compter celles qui manquent
        // séparément des pertes du relais, sans inventer leur heure d'arrivée.
        let available = n.min(state.poses.len());
        self.overwritten += n - available;
        for pose in state.poses[..available].iter().rev() {
            let pose = pose.expect("pose illisible dans la case");
            assert_eq!((pose.header().netid, pose.header().epoch), (self.id, self.epoch));
            assert!(matches!((self.kind, pose), ('B', Pose::Vehicle(_)) | ('P', Pose::Ped(_))));
            if capture(&pose) >= origin {
                rows.push(Row { kind: self.kind, arrival_us: scene_us(now), host_us, pose, cut });
            }
        }
        self.count = state.count;
    }
}

fn vehicle(a: &Client, b: &Client) -> (NetId, u32, u16) {
    let pose = VehiclePose { position: [10.0, 100.0, 30.0], ..Default::default() };
    a.game.link.poses().send_entity(&EntityMessage::DriveNew { token: 620, model: 0x1122_3344, pose }).unwrap();
    let driving = a.wait_for("volant", |m| matches!(m, EntityMessage::DrivingNew { token: 620, .. }));
    let EntityMessage::DrivingNew { vehicle, epoch, .. } = driving else { unreachable!() };
    assert!(!vehicle.is_none() && epoch != 0);
    let (mut slot, mut driver) = (None, false);
    b.wait_for("voiture et conducteur", |m| {
        match *m {
            EntityMessage::Create { netid, kind: KIND_VEHICLE, slot: s, epoch: e, .. } => {
                assert_eq!((netid, e), (vehicle, epoch));
                assert!(slot.replace(s).is_none());
            }
            EntityMessage::Seat { ped, vehicle: v, seat: -1 } if ped == a.ped && v == vehicle => driver = true,
            _ => {}
        }
        driver && slot.is_some()
    });
    b.game.link.poses().send_entity(&EntityMessage::Drive { vehicle, seat: 0, model: 0, pose: Pose::Vehicle(pose) }).unwrap();
    a.wait_for("place du passager", |m| *m == EntityMessage::Seat { ped: b.ped, vehicle, seat: 0 });
    (vehicle, epoch, slot.unwrap())
}

#[test]
#[ignore = "vrai serveur, deux clients sans rendu, 18 s de trajet et deux coupures"]
fn fast_curve_and_chicane_survive_two_cuts() {
    let path = std::env::var_os("MACCA_ROAD_TRACE").map(std::path::PathBuf::from);
    if let Some(p) = &path {
        assert!(!p.exists(), "choisir un nouveau fichier de trace {}", p.display());
    }
    let d = tempfile::tempdir().unwrap();
    // Ne changer que le serveur temporaire du trajet. Le client reste identique.
    let control = if std::env::var("MACCA_ROAD_BBR").as_deref() == Ok("1") { "bbr" } else { "cubic" };
    let extra = format!("set sync_speedCheck correct\nset network_congestionControl {control}\n");
    let (_server, address, key) = start_with_config(d.path(), &extra);
    let profile = Profile::half(Duration::from_millis(60), Duration::from_millis(100), 0.03, 0.10);
    let relay = Relay::launch(address, profile, profile, 0x620).unwrap();
    let a = Client::connect(address, &key, &d.path().join("a"));
    let b = Client::connect(relay.address(), &key, &d.path().join("b"));
    let mut seq = 0;
    let (_, driver_slot) = meet(&a, &b, &mut seq);
    let (id, epoch, slot) = vehicle(&a, &b);
    let (ca, cb) = (clock(&a), clock(&b));
    let mut car = Feed::open(&b, 'B', slot, id, epoch);
    let mut driver = Feed::open(&b, 'P', driver_slot, a.ped, a.epoch);
    let mut rows = Vec::with_capacity(1800);
    let mut sent = Vec::with_capacity(560);
    let mut road = Road { seconds: 0.0, x: 10.0, y: 100.0 };
    let (mut cut, mut blocked, mut next) = (0usize, 0, 0);
    let mut gaps = [0u64; 2];
    let mut recoveries = [Recovery::default(), Recovery::default()];
    let origin = scene_us(ca.now().unwrap());
    let start = Instant::now();
    loop {
        let us = start.elapsed().as_micros() as u64;
        if us >= DURATION_US { break; }
        let active = CUTS.iter().position(|&(lo, hi)| (lo..hi).contains(&us)).map_or(0, |i| i + 1);
        if active != cut {
            if active == 0 {
                let r = &mut recoveries[cut - 1];
                r.open_us = us;
                r.counts = progress(&relay, &car, &driver);
            }
            relay.cut(active != 0);
            if active != 0 {
                blocked = relay.counters().cuts;
                gaps[active - 1] = us;
            } else {
                assert!(relay.counters().cuts > blocked, "coupure {cut} sans paquet bloqué");
                gaps[cut - 1] = us - gaps[cut - 1];
            }
            cut = active;
        }
        // Échéances absolues à 30 Hz. Un retard du fil ne provoque pas de rafale.
        if us >= next && let (Some(at), Some(bt)) = (ca.now(), cb.now()) {
            let now = scene_us(at);
            let t = now.saturating_sub(origin) as f64 / 1e6;
            if sent.is_empty() || t > road.seconds {
                let header = Header { netid: id, epoch, sequence: sent.len() as u32 + 1, tick: at.0 as u32, offset_us: at.1 };
                let v = road.sample(t, header);
                seq += 1;
                seated(&a, &v, at, seq, false);
                seated(&b, &v, bt, seq, true);
                a.game.link.poses().write_local(LOCAL_VEHICLE, &Pose::Vehicle(v)).unwrap();
                sent.push(v);
                rows.push(Row { kind: 'A', arrival_us: now, host_us: us, pose: Pose::Vehicle(v), cut });
                next = ((us * 30 / 1_000_000 + 1) * 1_000_000).div_ceil(30);
            }
        }
        car.read(&b, &cb, cut, origin, us, &mut rows);
        driver.read(&b, &cb, cut, origin, us, &mut rows);
        for r in &mut recoveries {
            if r.open_us == 0 || r.first.iter().all(Option::is_some) { continue; }
            let current = progress(&relay, &car, &driver);
            for (i, count) in current.into_iter().enumerate() {
                if count > r.counts[i] {
                    r.first[i].get_or_insert(us - r.open_us);
                }
            }
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(cut, 0);
    for (_, m) in a.received.try_iter().chain(b.received.try_iter()) {
        match m {
            EntityMessage::Remove { netid } | EntityMessage::Create { netid, .. } | EntityMessage::Ownership { netid, .. } =>
                assert!(![id, a.ped, b.ped].contains(&netid), "identité changée {m:?}"),
            EntityMessage::Seat { ped, vehicle, seat } if ped == a.ped || ped == b.ped =>
                assert_eq!((vehicle, seat), (id, if ped == a.ped { -1 } else { 0 })),
            _ => {}
        }
    }
    let received: Vec<_> = rows.iter().filter(|r| r.kind == 'B').collect();
    let people = rows.iter().filter(|r| r.kind == 'P').count();
    println!("Route, poses écrasées entre deux lectures de la case B={} P={}", car.overwritten, driver.overwritten);
    assert!(sent.len() > 420 && received.len() > sent.len() / 2 && people > sent.len() / 2);
    // Les dates compactes sont arrondies. Comparer chaque conducteur à la voiture
    // qu'il accompagnait au même instant chez A, même si B a perdu la voiture.
    let mut peak = 0;
    for row in rows.iter().filter(|r| r.kind == 'P') {
        let Pose::Ped(p) = row.pose else { unreachable!() };
        let at = capture(&row.pose);
        let nearest = sent.iter().min_by_key(|v| capture(&Pose::Vehicle(**v)).abs_diff(at)).unwrap();
        assert!(capture(&Pose::Vehicle(*nearest)).abs_diff(at) <= 140, "aucune capture correspondante à {at}");
        for i in 0..3 {
            peak = peak.max(p.velocity[i].abs_diff(nearest.velocity[i]));
        }
    }
    println!("Conducteur, écart maximal de vitesse par composante {peak} cm/s sur {people} poses");
    assert!(peak <= 40);
    let mut last = 0;
    for row in &received {
        let n = row.pose.header().sequence;
        assert!(n > last);
        assert_eq!(row.pose, Pose::Vehicle(sent[n as usize - 1]));
        last = n;
    }
    for (i, &(lo, hi)) in CUTS.iter().enumerate() {
        let r = &recoveries[i];
        let first = r.first.map(|v| v.expect("reprise manquante"));
        println!("Route, après coupure {} en µs [B vers serveur, serveur vers B, voiture, conducteur] {first:?}", i + 1);
        assert!(gaps[i].abs_diff(hi - lo) < 80_000, "durée de coupure {:?} µs", gaps);
        let since = |r: &&Row| capture(&r.pose) - origin;
        assert!(received.iter().any(|r| (lo - 500_000..lo).contains(&since(r))));
        assert!(received.iter().any(|r| (hi..hi + 750_000).contains(&since(r))), "pas de reprise après la coupure {}", i + 1);
    }
    let Pose::Vehicle(stopped) = received.last().unwrap().pose else { unreachable!() };
    assert_eq!(stopped.velocity, [0; 3]);
    assert_eq!(stopped.position, sent.last().unwrap().position);
    if let Some(path) = path {
        save(&path, &rows, origin).unwrap();
        println!("Trace {}", path.display());
    }
    println!("Route {control} {id:?} mandat={epoch}, origine={origin} µs, A={} B={} P={people}, coupures µs={gaps:?}, relais {:?}",
        sent.len(), received.len(), relay.counters());
}
