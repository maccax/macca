//! Le banc `sync` : la synchronisation des entités (`macca-world`) sous une charge de robots qui marchent, sans réseau
//! ni jeu, sur une voie rapide en mémoire et à l'heure simulée. Le budget de chaque robot est commun aux deux voies :
//! les messages d'entité passent d'abord, la voie rapide prend le reste.

use std::collections::HashMap;
use std::time::Instant;

use macca_world::ids::Allocator;
use macca_world::{Command, TickTime, UNKNOWN_MODEL, World, Settings};
use macca_sync::{
    Gait, Header, EntityMessage, NetId, Pose, PedPose, MemoryLane, FastLane, heading_from_radians,
    cm_per_second, write_batch, read_any_batch, Entry,
};

use crate::stats::summarize;
use crate::system::{self, ns};

const HZ: u32 = 60;

/// `dense` : chacun voit au plafond ; `sparse` : presque personne autour ; `city` : des groupes de 50.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    Dense,
    Sparse,
    City,
}

impl Layout {
    pub fn read(text: &str) -> Option<Layout> {
        match text {
            "dense" => Some(Layout::Dense),
            "sparse" => Some(Layout::Sparse),
            "city" => Some(Layout::City),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Layout::Dense => "dense",
            Layout::Sparse => "sparse",
            Layout::City => "city",
        }
    }

    /// Le centre et le demi-côté de la place où marche le robot `i`.
    fn seat(self, i: usize) -> ([f32; 2], f32) {
        match self {
            Layout::Dense => ([0.0, 0.0], 100.0),
            Layout::Sparse => ([0.0, 0.0], 4_000.0),
            Layout::City => {
                let group = i / 50;
                ([(group % 4) as f32 * 1_000.0, (group / 4) as f32 * 1_000.0], 60.0)
            }
        }
    }
}

pub struct Options {
    pub robots: usize,
    pub seconds: u64,
    pub warmup: u64,
    pub layout: Layout,
    pub pose_hz: u32,
    pub budget: u32,
    /// Ce que les robots annoncent lire : 2, la pose compacte ; 0, un programme d'avant (48 octets).
    pub reads: u8,
    /// Le pourcentage de robots immobiles (une scène de roleplay).
    pub still: u32,
}

/// Un générateur pseudo-aléatoire (xorshift), pour un banc qui se rejoue à l'identique.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// Un réel de 0 à 1.
    fn real(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
}

struct Robot {
    player: u32,
    ped: NetId,
    sequence: u32,
    position: [f32; 3],
    /// Son cap de marche, en radians, et sa vitesse en m/s.
    heading: f32,
    velocity: f32,
    seat: ([f32; 2], f32),
    /// Ce qu'il lui reste du budget (en octets), et le crédit donné à la voie rapide ce battement.
    tokens: f64,
    credit: usize,
    /// La dernière heure de capture (battement, décalage) et la position reçues de chaque entité qu'il voit.
    latest: HashMap<NetId, ((u32, u16), [f32; 3])>,
    /// Le NetId de chaque index visible : une pose compacte ne porte que l'index.
    by_index: HashMap<u32, NetId>,
    visible: usize,
    // Pendant la fenêtre de mesure.
    fast_bytes: u64,
    reliable_bytes: u64,
    poses: u64,
    rollbacks: u64,
}

impl Robot {
    /// Tout droit, un nouveau cap toutes les 5 s environ, demi-tour au bord de sa place.
    fn walk(&mut self, rng: &mut Rng) {
        if rng.next().is_multiple_of(300) {
            self.heading = rng.real() * std::f32::consts::TAU;
        }
        let step = self.velocity / HZ as f32;
        let ([cx, cy], half) = self.seat;
        let mut x = self.position[0] + step * self.heading.cos();
        let mut y = self.position[1] + step * self.heading.sin();
        if (x - cx).abs() > half || (y - cy).abs() > half {
            self.heading += std::f32::consts::PI;
            x = x.clamp(cx - half, cx + half);
            y = y.clamp(cy - half, cy + half);
        }
        self.position = [x, y, self.position[2]];
    }

    fn pose(&mut self, tick: u64) -> Pose {
        self.sequence += 1;
        let (vx, vy) = (self.velocity * self.heading.cos(), self.velocity * self.heading.sin());
        Pose::Ped(PedPose {
            header: Header { netid: self.ped, epoch: 1, sequence: self.sequence, tick: tick as u32, offset_us: 0 },
            flags: 0,
            gait: Gait::from_speed(self.velocity),
            heading: heading_from_radians(self.heading),
            position: self.position,
            velocity: [cm_per_second(vx), cm_per_second(vy), 0],
        })
    }
}

/// L'indice de la case où tombe le centile `p`.
fn histogram_percentile(h: &[u64], p: f64) -> usize {
    let total: u64 = h.iter().sum();
    let target = (total as f64 * p).ceil() as u64;
    let mut cumulative = 0;
    for (i, n) in h.iter().enumerate() {
        cumulative += n;
        if cumulative >= target.max(1) {
            return i;
        }
    }
    h.len().saturating_sub(1)
}

pub fn launch(o: &Options) -> Result<(), String> {
    if o.robots == 0 || o.robots > 100_000 {
        return Err(format!("--robots : de 1 à 100 000, reçu {}", o.robots));
    }
    if !(1..=HZ).contains(&o.pose_hz) {
        return Err(format!("--pose-hz : de 1 à {HZ}, reçu {}", o.pose_hz));
    }
    let r = Settings::default();
    println!(
        "banc=sync robots={} disposition={} secondes={} amorcage={} pose_hz={} budget={} lu={} immobiles={}% zones={}/{} plafonds={}/{}",
        o.robots,
        o.layout.name(),
        o.seconds,
        o.warmup,
        o.pose_hz,
        o.budget,
        o.reads,
        o.still,
        r.enter_m,
        r.exit_m,
        r.max_peds,
        r.max_vehicles
    );
    let mut world = World::new(r);
    let lane = MemoryLane::default();
    let mut ids = Allocator::default();
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut out = Vec::new();

    // Les robots arrivent, chacun au hasard dans sa place.
    let h0 = TickTime::at_tick(0, HZ);
    let mut robots: Vec<Robot> = (0..o.robots)
        .map(|i| {
            let player = i as u32 + 1;
            let ped = ids.allocate().expect("un numéro");
            world.apply(Command::Arrival { player, instance: 0, ped, model: UNKNOWN_MODEL }, h0, &mut out);
            lane.connect(player, 0);
            let seat = o.layout.seat(i);
            let ([cx, cy], half) = seat;
            let position = [cx + (rng.real() * 2.0 - 1.0) * half, cy + (rng.real() * 2.0 - 1.0) * half, 30.0];
            Robot {
                player,
                ped,
                sequence: 0,
                position,
                heading: rng.real() * std::f32::consts::TAU,
                velocity: if (i as u32 % 100) < o.still { 0.0 } else { 1.0 + rng.real() * 0.8 },
                seat,
                tokens: 0.0,
                credit: 0,
                latest: HashMap::new(),
                by_index: HashMap::new(),
                visible: 0,
                fast_bytes: 0,
                reliable_bytes: 0,
                poses: 0,
                rollbacks: 0,
            }
        })
        .collect();
    out.clear();

    let pose_step = u64::from(HZ / o.pose_hz).max(1);
    let share = f64::from(o.budget) / f64::from(HZ);
    let measure_start = o.warmup * u64::from(HZ);
    let end = (o.warmup + o.seconds) * u64::from(HZ);
    let mut durations = Vec::with_capacity((o.seconds * u64::from(HZ)) as usize);
    let (mut t_read, mut t_zones, mut t_relay, mut t_publish) = (0u64, 0u64, 0u64, 0u64);
    // L'âge des poses reçues, en battements (la dernière case : 120 et plus).
    let mut ages = vec![0u64; 121];
    let before = world.counters.clone();
    let mut max_visible = 0usize;
    // Par tranche de distance (50 m, 100 m, au-delà) : les poses reçues et le temps de visibilité, en battements.
    let (near2, mid2) = {
        let r = world.settings();
        (r.near_m * r.near_m, r.mid_m * r.mid_m)
    };
    let distance_band = |a: [f32; 3], b: [f32; 3]| {
        let d2: f32 = (0..3).map(|k| (a[k] - b[k]) * (a[k] - b[k])).sum();
        if d2 <= near2 {
            0
        } else if d2 <= mid2 {
            1
        } else {
            2
        }
    };
    let (mut received_by_band, mut exposure_by_band) = ([0u64; 3], [0u64; 3]);
    let wall = Instant::now();

    for tick in 1..=end {
        let h = TickTime::at_tick(tick, HZ);
        let measure = tick > measure_start;
        // Les robots marchent et publient leur pose (chacun à son tour, au rythme d'un jeu).
        for (i, robot) in robots.iter_mut().enumerate() {
            robot.walk(&mut rng);
            if (tick + i as u64).is_multiple_of(pose_step) {
                let pose = robot.pose(tick);
                let mut batch = write_batch(0, &[pose]).expect("un lot");
                batch[2] = o.reads;
                lane.deliver(robot.player, batch);
            }
            // La part du budget de ce battement (deux battements de réserve au plus).
            robot.tokens = (robot.tokens + share).min(2.0 * share);
            robot.credit = robot.tokens.max(0.0) as usize;
            lane.set_credit(robot.player, robot.credit);
        }

        // Le battement de la synchronisation, chronométré.
        let t0 = Instant::now();
        while let Some((player, batch)) = lane.receive() {
            world.receive(player, &batch, h);
        }
        let t1 = Instant::now();
        world.tick_zones(h, &mut out);
        let t2 = Instant::now();
        world.tick_relay(h, &lane, &mut out);
        let t3 = Instant::now();
        let snapshot = world.publish(h);
        let t4 = Instant::now();
        std::hint::black_box(&snapshot);
        drop(snapshot);
        if measure {
            durations.push(ns(t4 - t0));
            t_read += ns(t1 - t0);
            t_zones += ns(t2 - t1);
            t_relay += ns(t3 - t2);
            t_publish += ns(t4 - t3);
        }

        // La voie fiable : les messages d'entité, pris sur le budget du battement suivant.
        for (player, m) in out.drain(..) {
            let robot = &mut robots[player as usize - 1];
            let bytes = m.to_bytes().len();
            robot.tokens -= bytes as f64;
            if measure {
                robot.reliable_bytes += bytes as u64;
            }
            match m {
                EntityMessage::Create { netid, pose, .. } => {
                    robot.visible += 1;
                    let e = pose.header();
                    robot.latest.insert(netid, ((e.tick, e.offset_us), pose.position()));
                    robot.by_index.insert(netid.index, netid);
                }
                EntityMessage::Remove { netid } => {
                    robot.visible = robot.visible.saturating_sub(1);
                    robot.latest.remove(&netid);
                    if robot.by_index.get(&netid.index) == Some(&netid) {
                        robot.by_index.remove(&netid.index);
                    }
                }
                _ => {}
            }
        }
        // La voie rapide : ce que chaque robot a reçu.
        for robot in robots.iter_mut() {
            robot.tokens -= robot.credit.saturating_sub(lane.credit(robot.player)) as f64;
            max_visible = max_visible.max(robot.visible);
            for batch in lane.take_sent(robot.player) {
                let (header, entries) = read_any_batch(&batch).map_err(|e| format!("un lot illisible : {e}"))?;
                if measure {
                    robot.fast_bytes += batch.len() as u64;
                    robot.poses += entries.len() as u64;
                }
                for entry in entries {
                    // (NetId, heure de capture, position), la pose compacte remise en pose complète.
                    let (netid, capture, position) = match entry {
                        Entry::Full(p) => (p.header().netid, (p.header().tick, p.header().offset_us), p.position()),
                        Entry::CompactPed(c) => {
                            let Some(&netid) = robot.by_index.get(&c.index).filter(|n| c.is_of(**n)) else { continue };
                            let p = c.expand(netid, 1, header.tick);
                            (netid, (p.header.tick, p.header.offset_us), p.position)
                        }
                    };
                    let latest = robot.latest.entry(netid).or_insert(((0, 0), position));
                    if capture <= latest.0 {
                        robot.rollbacks += 1;
                    }
                    *latest = (capture, position);
                    if measure {
                        ages[(tick.saturating_sub(u64::from(capture.0)) as usize).min(120)] += 1;
                        received_by_band[distance_band(robot.position, position)] += 1;
                    }
                }
            }
            // Le temps passé par chaque entité visible dans chaque tranche de distance, en battements.
            if measure {
                for (_, position) in robot.latest.values() {
                    exposure_by_band[distance_band(robot.position, *position)] += 1;
                }
            }
        }
    }
    let wall = wall.elapsed();

    // Les relevés.
    let seconds = o.seconds.max(1) as f64;
    let n = durations.len().max(1) as f64;
    let summary = summarize(&mut durations);
    let budget_ms = 1000.0 / f64::from(HZ);
    println!("battement_us {}", summary.us());
    println!(
        "battement_part p99={:.2}% max={:.2}% (des {budget_ms:.2} ms d'un battement)",
        summary.p99 as f64 / 1e4 / budget_ms,
        summary.max as f64 / 1e4 / budget_ms
    );
    println!(
        "battement_phases_us lire={:.1} zones={:.1} relais={:.1} publier={:.1} (moyennes)",
        t_read as f64 / n / 1000.0,
        t_zones as f64 / n / 1000.0,
        t_relay as f64 / n / 1000.0,
        t_publish as f64 / n / 1000.0
    );
    let per_s = |f: fn(&Robot) -> u64| {
        let mut v: Vec<u64> = robots.iter().map(f).collect();
        v.sort_unstable();
        let mean = v.iter().sum::<u64>() as f64 / v.len() as f64 / seconds;
        (mean, v[0] as f64 / seconds, v[v.len() - 1] as f64 / seconds)
    };
    let (rm, rmin, rmax) = per_s(|r| r.fast_bytes);
    let (fm, _, fmax) = per_s(|r| r.reliable_bytes);
    let (tm, _, tmax) = per_s(|r| r.fast_bytes + r.reliable_bytes);
    let (pm, pmin, pmax) = per_s(|r| r.poses);
    println!("octets_par_robot_par_s rapide moyenne={rm:.0} min={rmin:.0} max={rmax:.0}");
    println!("octets_par_robot_par_s fiable moyenne={fm:.0} max={fmax:.0}");
    println!("octets_par_robot_par_s total moyenne={tm:.0} max={tmax:.0} budget={}", o.budget);
    println!("poses_recues_par_robot_par_s moyenne={pm:.1} min={pmin:.1} max={pmax:.1}");
    let age = |p: f64| histogram_percentile(&ages, p) as f64 * budget_ms;
    println!("age_des_poses_ms p50={:.1} p99={:.1} (en battements, depuis la capture)", age(0.5), age(0.99));
    let rate_hz = |t: usize| {
        if exposure_by_band[t] == 0 { 0.0 } else { received_by_band[t] as f64 / (exposure_by_band[t] as f64 / f64::from(HZ)) }
    };
    let share = |t: usize| exposure_by_band[t] as f64 * 100.0 / exposure_by_band.iter().sum::<u64>().max(1) as f64;
    println!(
        "frequence_par_entite_hz jusqu_a_50m={:.1} ({:.0} % des visibles) jusqu_a_100m={:.1} ({:.0} %) au_dela={:.1} ({:.0} %)",
        rate_hz(0),
        share(0),
        rate_hz(1),
        share(1),
        rate_hz(2),
        share(2)
    );
    let visible: usize = robots.iter().map(|r| r.visible).sum();
    println!("visibles_par_robot moyenne={:.1} max={max_visible}", visible as f64 / robots.len() as f64);
    let k = &world.counters;
    println!(
        "monde poses_acceptees={} refus={} lots_illisibles={} alertes_vitesse={} alertes_teleportation={} creer={} \
         retirer={} lots_envoyes={} sends_refused={} cases={}",
        k.poses_accepted - before.poses_accepted,
        k.total_refused(),
        k.unreadable_batches,
        k.speed_alerts,
        k.teleport_alerts,
        k.create,
        k.remove,
        k.batches_sent,
        k.sends_refused,
        world.occupied_cells()
    );
    let returns: u64 = robots.iter().map(|r| r.rollbacks).sum();
    println!("retours_arriere={returns}");
    println!("memoire {}", system::Memory::text(system::memory(None)));
    println!("duree_mur_s={:.1}", wall.as_secs_f64());
    if returns > 0 {
        return Err(format!("{returns} poses plus vieilles que la précédente ont été relayées"));
    }
    Ok(())
}
