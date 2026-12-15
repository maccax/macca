//! Un pilote en liaison directe, trois passagers derrière la même file de retour.
//! Un flux fiable de mission accompagne les poses. La console et les scripts
//! d'essai vivent dans le seul dossier du serveur temporaire.
use super::*;

const SEATS: [[f32; 2]; 3] = [[1.0, 0.0], [0.0, -1.2], [1.0, -1.2]];
const MESSAGES: usize = 160;
const PERIOD_US: u64 = 100_000;
const RETURN_BPS: u64 = 56_000;
const QUEUE_BYTES: usize = 6_400;

fn mission(root: &Path, size: usize, standings: bool) {
    let data = root.join("data");
    let payload = if standings {
        // Seize lignes de 60 octets, valeurs différentes par pilote et par tour.
        r#"local function payload(n)
            local rows = {}
            for i = 1, 16 do
                local row = string.format('driver=%02d lap=%03d score=%06d time=%07d point=%03d',
                    i, n, (n*3157+i*7937)%1000000, (n*73111+i*134267)%10000000, (n*i)%1000)
                rows[i] = row .. string.rep(' ', 59-#row) .. '\n'
            end
            return table.concat(rows)
        end"#.to_owned()
    } else {
        format!("local function payload(n) return string.rep(string.char(65 + n % 26), {size}) end")
    };
    write(&data, "resources/convoy/fxmanifest.lua", b"fx_version 'cerulean'\nclient_script 'cl.lua'\nserver_script 'sv.lua'\n");
    write(&data, "resources/convoy/sv.lua", format!(r#"
        {payload}
        RegisterCommand('convoysync', function(_, args)
            local n = tonumber(args[1])
            TriggerClientEvent('convoy:step', -1, n, payload(n))
        end)
    "#).as_bytes());
    write(&data, "resources/convoy/cl.lua", format!(r#"
        {payload}
        RegisterNetEvent('convoy:step', function(n, data)
            if #data ~= {size} or data ~= payload(n) then print('convoy-error') return end
            print('convoy-step-' .. n)
        end)
    "#).as_bytes());
}

struct Passenger {
    client: Client,
    clock: ServerClock,
    car: Feed,
    driver: Feed,
    rows: Vec<Row>,
    events: Vec<u64>,
    printed: Vec<Instant>,
    clock_deltas: Vec<i64>,
    lines: usize,
    // Heure locale de la première pose lue puis de la première pose
    // effectivement capturée après la fin de chaque coupure.
    recovery: [[Option<u64>; 2]; 2],
}

impl Passenger {
    fn new(client: Client, id: NetId, epoch: u32, slot: u16, a: &Client, ped_slot: u16) -> Self {
        Self {
            clock: clock(&client),
            car: Feed::open(&client, 'B', slot, id, epoch),
            driver: Feed::open(&client, 'P', ped_slot, a.ped, a.epoch),
            client, rows: Vec::with_capacity(1800), events: Vec::with_capacity(MESSAGES),
            printed: Vec::with_capacity(MESSAGES),
            clock_deltas: Vec::with_capacity(600), lines: 0, recovery: [[None; 2]; 2],
        }
    }

    fn read(&mut self, origin: u64, us: u64, cut: usize, resumed: &[Option<(u64, u64)>; 2]) {
        let before = self.rows.len();
        self.car.read(&self.client, &self.clock, cut, origin, us, &mut self.rows);
        for row in &self.rows[before..] {
            for (i, start) in resumed.iter().enumerate() {
                let Some((local, scene)) = *start else { continue };
                self.recovery[i][0].get_or_insert(us - local);
                if capture(&row.pose) >= scene {
                    self.recovery[i][1].get_or_insert(us - local);
                }
            }
        }
        self.driver.read(&self.client, &self.clock, cut, origin, us, &mut self.rows);
        let lines = self.client.game.lines.0.lock().unwrap();
        for (at, line) in &lines[self.lines..] {
            assert!(!line.contains("convoy-error"), "contenu de mission altéré");
            if let Some((_, value)) = line.split_once("convoy-step-") {
                let number = value.trim().parse::<usize>().unwrap();
                assert_eq!(number, self.events.len() + 1, "mission hors ordre ou dupliquée");
                self.events.push(us);
                self.printed.push(*at);
            }
        }
        self.lines = lines.len();
    }

    fn report(&self, index: usize, sent: &[VehiclePose], commands: &[u64]) {
        let mut deltas = self.clock_deltas.clone();
        deltas.sort_unstable();
        assert!(deltas.len() > sent.len() / 2);
        println!("Convoi horloge siège={index} paires={} écart_us_min={} médiane={} max={}",
            deltas.len(), deltas[0], deltas[deltas.len() / 2], deltas.last().unwrap());
        let mut delays: Vec<_> = self.events.iter().zip(commands).map(|(got, at)| got.saturating_sub(*at)).collect();
        assert_eq!(self.events.len(), MESSAGES);
        delays.sort_unstable();
        let cars: Vec<_> = self.rows.iter().filter(|r| r.kind == 'B').collect();
        let writes: Vec<_> = self.rows.iter().filter(|r| r.kind == 'A').map(|r| r.host_us).collect();
        assert_eq!(writes.len(), sent.len());
        let people = self.rows.iter().filter(|r| r.kind == 'P').count();
        let mut last = 0;
        for row in &cars {
            let n = row.pose.header().sequence;
            assert!(n > last);
            assert_eq!(row.pose, Pose::Vehicle(sent[n as usize - 1]));
            last = n;
        }
        let mut ages: Vec<_> = cars.iter().map(|r| r.arrival_us.saturating_sub(capture(&r.pose))).collect();
        ages.sort_unstable();
        let gap = cars.windows(2).map(|w| w[1].arrival_us.saturating_sub(w[0].arrival_us)).max().unwrap();
        let stats = |v: &[u64]| [v[(v.len() - 1) * 95 / 100], *v.last().unwrap()].map(|t| t.div_ceil(1000));
        // Garder le pire intervalle sur l'horloge commune même sans export TSV.
        let mut host_ages: Vec<_> = cars.iter().map(|r| r.host_us - writes[r.pose.header().sequence as usize - 1]).collect();
        host_ages.sort_unstable();
        let worst = cars.windows(2).max_by_key(|w| w[1].host_us - w[0].host_us).unwrap();
        println!("Convoi hôte siège={index} âge_ms={:?} intervalle_us={} de={} à={} séquences={}/{}",
            stats(&host_ages), worst[1].host_us - worst[0].host_us, worst[0].host_us, worst[1].host_us,
            worst[0].pose.header().sequence, worst[1].pose.header().sequence);
        let times = self.recovery.map(|pair| pair.map(|t| t.expect("reprise absente").div_ceil(1000)));
        println!("Convoi siège={index} voitures={} corps={people} écrasées={}/{} âge_ms={:?} intervalle_max_ms={} reprise_ms={times:?} fiables={} délai_ms={:?}",
            cars.len(), self.car.overwritten, self.driver.overwritten, stats(&ages), gap.div_ceil(1000), self.events.len(), stats(&delays));
        assert!(cars.len() > sent.len() / 2 && people > sent.len() / 2);
        let Pose::Vehicle(end) = cars.last().unwrap().pose else { unreachable!() };
        assert_eq!(end.velocity, [0; 3]);
        assert_eq!(end.position, sent.last().unwrap().position);
    }
}

fn join_seat(a: &Client, client: &Client, car: NetId, epoch: u32, seat: i8) -> u16 {
    let message = client.wait_for("voiture du groupe", |m| matches!(m,
        EntityMessage::Create { netid, epoch: e, kind: KIND_VEHICLE, .. } if *netid == car && *e == epoch));
    let EntityMessage::Create { slot, pose, .. } = message else { unreachable!() };
    client.game.link.poses().send_entity(&EntityMessage::Drive { vehicle: car, seat, model: 0, pose }).unwrap();
    a.wait_for("place confirmée", |m| *m == EntityMessage::Seat { ped: client.ped, vehicle: car, seat });
    slot
}

#[test]
#[ignore = "quatre processus macca-net avec trafic fiable et débit partagé"]
fn three_passengers_share_a_limited_return_path() {
    let path = std::env::var_os("MACCA_CONVOY_TRACES").map(std::path::PathBuf::from);
    if let Some(dir) = &path { std::fs::create_dir(dir).expect("choisir un nouveau dossier de captures"); }
    let d = tempfile::tempdir().unwrap();
    let (size, standings) = match std::env::var("MACCA_CONVOY_DATA").as_deref() {
        Ok("64") => (64, false),
        Ok("standings") => (960, true),
        Ok("960" | "") | Err(_) => (960, false),
        Ok(other) => panic!("MACCA_CONVOY_DATA inconnu {other}"),
    };
    mission(d.path(), size, standings);
    println!("Convoi mission octets={size} événements={MESSAGES} classement={standings}");
    let control = if std::env::var("MACCA_ROAD_BBR").as_deref() == Ok("1") { "bbr" } else { "cubic" };
    let extra = format!("{}set sync_speedCheck correct\nset network_congestionControl {control}\nensure convoy\n", queue_setting());
    let (mut server, address, key) = start_with_config(d.path(), &extra);
    let (low, high) = match std::env::var("MACCA_CONVOY_RTT").as_deref() {
        Ok("300-500") => (300, 500),
        Ok("60-100" | "") | Err(_) => (60, 100),
        Ok(other) => panic!("MACCA_CONVOY_RTT inconnu {other}"),
    };
    println!("Convoi RTT={low}-{high}");
    let profile = Profile::half(Duration::from_millis(low), Duration::from_millis(high), 0.03, 0.10);
    let seed = std::env::var("MACCA_CONVOY_SEED").map_or(0x620, |s| s.parse().expect("graine décimale"));
    let relay = Relay::launch_limited(address, profile, profile, seed, RETURN_BPS, QUEUE_BYTES).unwrap();
    let a = Client::connect(address, &key, &d.path().join("a"));
    let mut seq = 0;
    let mut clients = Vec::new();
    let mut seats = Vec::new();
    let silence = match std::env::var("MACCA_CONVOY_STALL").as_deref() {
        Ok("1") => Some(1_500_000u64..4_800_000),
        // La voiture s'arrête à 16,5 s. La dernière pose reçue date
        // d'avant le virage, à plus de 900 m de la destination.
        Ok("brake") => Some(900_000..16_550_000),
        Ok("0" | "") | Err(_) => None,
        Ok(mode) => panic!("MACCA_CONVOY_STALL inconnu {mode}"),
    };
    for index in 0..SEATS.len() {
        let client = Client::connect(relay.address(), &key, &d.path().join(format!("passager-{index}")));
        let (passenger_slot, ped_slot) = meet(&a, &client, &mut seq);
        seats.push(passenger_slot);
        clients.push((client, ped_slot));
    }
    let (id, epoch, first) = vehicle(&a, &clients[0].0);
    let mut people = Vec::new();
    for (i, (client, ped_slot)) in clients.into_iter().enumerate() {
        let slot = if i == 0 { first } else { join_seat(&a, &client, id, epoch, i as i8) };
        people.push(Passenger::new(client, id, epoch, slot, &a, ped_slot));
    }
    let ca = clock(&a);
    let mut skeletons = match std::env::var("MACCA_CONVOY_BODY").as_deref() {
        Ok("1") => Some(bodies::Run::open(people.iter().map(|p| (&p.client, &p.clock)), a.ped)),
        Ok("0" | "") | Err(_) => None,
        Ok(value) => panic!("MACCA_CONVOY_BODY inconnu {value}"),
    };
    let mut sent = Vec::with_capacity(560);
    let mut road = Road { seconds: 0.0, x: 10.0, y: 100.0 };
    let mut commands = Vec::with_capacity(MESSAGES);
    let mut resumed = [None; 2];
    let (mut before, mut after) = (None, None);
    let (mut cut, mut next, mut blocked) = (0usize, 0, 0);
    let mut gaps = [0u64; 2];
    let prior = relay.limits();
    let [up, down] = relay.directions();
    let [out, back] = relay.offered_bytes();
    let origin = scene_us(ca.now().unwrap());
    let start = Instant::now();
    let wall = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros();
    loop {
        let us = start.elapsed().as_micros() as u64;
        if us >= DURATION_US && people.iter().all(|p| p.events.len() >= MESSAGES) { break; }
        assert!(us < DURATION_US + 10_000_000, "messages reçus {:?}, serveur {:?}",
            people.iter().map(|p| p.events.len()).collect::<Vec<_>>(), server.lines.all());
        let active = CUTS.iter().position(|&(lo, hi)| (lo..hi).contains(&us)).map_or(0, |i| i + 1);
        if active != cut {
            relay.cut(active != 0);
            if active == 0 {
                assert!(relay.counters().cuts > blocked);
                gaps[cut - 1] = us - gaps[cut - 1];
                resumed[cut - 1] = Some((us, scene_us(ca.now().unwrap())));
            } else {
                gaps[active - 1] = us;
                blocked = relay.counters().cuts;
            }
            cut = active;
        }
        if commands.len() < MESSAGES && us >= (commands.len() as u64 + 1) * PERIOD_US {
            commands.push(us);
            writeln!(server.console, "convoysync {}", commands.len()).unwrap();
        }
        if us >= next && us < DURATION_US && let Some(at) = ca.now() {
            let now = scene_us(at);
            let t = now.saturating_sub(origin) as f64 / 1e6;
            if sent.is_empty() || t > road.seconds {
                let header = Header { netid: id, epoch, sequence: sent.len() as u32 + 1, tick: at.0 as u32, offset_us: at.1 };
                let v = road.sample(t, header);
                seq += 1;
                seated(&a, &v, at, seq, false);
                a.game.link.poses().write_local(LOCAL_VEHICLE, &Pose::Vehicle(v)).unwrap();
                for (i, (passenger, offset)) in people.iter_mut().zip(SEATS).enumerate() {
                    if let Some(bt) = passenger.clock.now() {
                        passenger.clock_deltas.push(scene_us(bt) as i64 - now as i64);
                        if !(i == 2 && silence.as_ref().is_some_and(|gap| gap.contains(&us))) {
                            seated_at(&passenger.client, &v, bt, seq, offset);
                        }
                    }
                    passenger.rows.push(Row { kind: 'A', arrival_us: now, host_us: us, pose: Pose::Vehicle(v), cut });
                }
                sent.push(v);
                next = ((us * 30 / 1_000_000 + 1) * 1_000_000).div_ceil(30);
            }
        }
        if let Some(bodies) = &mut skeletons {
            bodies.publish(&a, &ca, us, gestures::sitting);
        }
        for p in &mut people { p.read(origin, us, cut, &resumed); }
        if let Some(gap) = &silence && us > gap.start + 500_000 && after.is_none()
            && let Ok(slot) = a.game.link.poses().read_remote(seats[2])
            && let Some(pose) = slot.latest()
        {
            assert!(slot.occupied && slot.netid == people[2].client.ped);
            let t = capture(pose).saturating_sub(origin);
            if us < gap.end {
                before = Some((t, pose.position()));
            } else if t > gap.end - 100_000 {
                after = Some((t, us - gap.end, pose.position()));
            }
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    bodies::pressure(&server, start);
    if let Ok(limit) = std::env::var("MACCA_CONVOY_BUFFER") {
        let mut queues = std::collections::BTreeMap::<usize, Vec<(usize, usize)>>::new();
        let mut reliable = std::collections::BTreeMap::<usize, [usize; 4]>::new();
        let mut spacing = std::collections::BTreeMap::<usize, [usize; 4]>::new();
        let mut room = std::collections::BTreeMap::<usize, [usize; 2]>::new();
        for (_, line) in server.lines.0.lock().unwrap().iter() {
            if let Some(row) = line.strip_prefix("macca-stream-room ") {
                let mut it = row.split_whitespace().map(|n| n.parse::<usize>().unwrap());
                let entry = room.entry(it.next().unwrap()).or_default();
                entry[0] += 1;
                entry[1] += usize::from(it.nth(1) == Some(0));
                continue;
            }
            if let Some(row) = line.strip_prefix("macca-convoy-spacing ") {
                let mut it = row.split_whitespace();
                let player = it.next().unwrap().parse::<usize>().unwrap();
                let kind = match it.nth(2) {
                    Some("hold") => 0,
                    Some("allow") => 1,
                    Some("sent") => 2,
                    Some("clear") => 3,
                    _ => panic!("relevé de cadence illisible {row}"),
                };
                spacing.entry(player).or_default()[kind] += 1;
                continue;
            }
            if let Some(row) = line.strip_prefix("macca-convoy-reliable ") {
                let mut it = row.split_whitespace().map(|n| n.parse::<usize>().unwrap());
                let peak = reliable.entry(it.next().unwrap()).or_default();
                peak[0] = peak[0].max(it.next().unwrap());
                peak[1] = peak[1].max(it.next().unwrap());
                let saving = it.next().unwrap();
                peak[2] += usize::from(saving > 0);
                peak[3] += saving;
                continue;
            }
            let Some(row) = line.strip_prefix("macca-convoy-space ") else { continue };
            let mut it = row.split_whitespace().map(|n| n.parse::<usize>().unwrap());
            queues.entry(it.next().unwrap()).or_default().push((it.next().unwrap(), it.next().unwrap()));
        }
        assert_eq!(queues.len(), 4, "la mesure du tampon demande un serveur de développement");
        for (player, [checks, blocked]) in room {
            println!("Convoi réserve joueur={player} plafonds={checks} sans_place={blocked}");
        }
        for (player, [held, allowed, sent, cleared]) in spacing {
            assert!(sent <= allowed);
            println!("Convoi cadence joueur={player} attentes={held} ouvertures={allowed} envois={sent} sorties={cleared}");
        }
        for (player, mut samples) in queues {
            let [pending, queued, packed, saved] = reliable[&player];
            println!("Convoi fiable joueur={player} sans_accusé_max={pending} file_max={queued} comprimés={packed} gain={saved}");
            samples.sort_unstable();
            let empty = samples.last().unwrap().0;
            let busy = samples.iter().filter(|(free, _)| *free < empty).count();
            let full = samples.iter().filter(|(free, len)| free < len).count();
            let bytes = samples.iter().map(|(_, len)| *len).sum::<usize>();
            let ped = macca_sync::COMPACT_PED_SIZE;
            let alone = samples.iter().filter(|(_, len)| {
                let data = len.saturating_sub(1 + macca_sync::BATCH_HEADER_SIZE);
                data == ped || data == 2 * ped
            }).count();
            println!("Convoi tampon={limit} joueur={player} lots={} attente={busy} évictions_possibles={full} charge_p95={} charge_max={} octets={bytes} petits={alone}",
                samples.len(), empty - samples[samples.len() / 20].0, empty - samples[0].0);
        }
    }
    if let Some(dir) = &path && std::env::var("MACCA_CONVOY_FLOW").as_deref() == Ok("1") {
        std::fs::write(dir.join("start-us.txt"), wall.to_string()).unwrap();
    }
    let (bytes, losses, wait) = relay.limits();
    let [up_end, down_end] = relay.directions();
    let [out_end, back_end] = relay.offered_bytes();
    println!("Convoi UDP graine={seed} émission_aller={} émission_retour={}", out_end - out, back_end - back);
    println!("Convoi paquets aller={} retour={}", up_end - up, down_end - down);
    println!("Convoi {control} A={} débit={RETURN_BPS} file={QUEUE_BYTES} octets={} pertes_file={} attente_max_us={wait} coupures_us={gaps:?} relais={:?}",
        sent.len(), bytes - prior.0, losses - prior.1, relay.counters());
    assert_eq!(commands.len(), MESSAGES);
    assert!(sent.len() > 420);
    if let Some(gap) = silence {
        let (old, from) = before.expect("passager absent pendant son silence");
        let (new, delay, to) = after.expect("le conducteur ne retrouve pas le passager");
        println!("Convoi passager silencieux, capture avant={old} après={new} reprise chez le pilote={delay} µs");
        assert!(old < gap.start + 100_000 && new - old > gap.end - gap.start - 300_000);
        if gap.end > 16_500_000 {
            let meters = (to[0] - from[0]).hypot(to[1] - from[1]);
            let speed = meters * 1e6 / (new - old) as f32;
            println!("Convoi retour à l'arrêt, distance={meters:.2} m moyenne={speed:.2} m/s");
            assert!(speed > 60.0, "la reprise doit exercer le contrôle de vitesse");
        }
    }
    for (gap, (lo, hi)) in gaps.into_iter().zip(CUTS) {
        assert!(gap.abs_diff(hi - lo) < 80_000);
    }
    for (i, p) in people.iter().enumerate() {
        if let Some(dir) = &path {
            save(&dir.join(format!("seat-{i}.tsv")), &p.rows, origin).unwrap();
            let mut events = String::from("step\tcommand_us\tevent_us\n");
            for (index, (send, got)) in commands.iter().zip(&p.events).enumerate() {
                events.push_str(&format!("{}\t{send}\t{got}\n", index + 1));
            }
            std::fs::write(dir.join(format!("mission-{i}.tsv")), events).unwrap();
            // Garder le relevé historique par tour de lecture et dater à part
            // la sortie Lua, avant que le banc récupère les lignes en groupe.
            if std::env::var("MACCA_CONVOY_FLOW").as_deref() == Ok("1") {
                let pid = p.client.game.link.pid_net().expect("processus du passager");
                let mut log = String::from("step\tpid\tprinted_us\n");
                for (index, at) in p.printed.iter().enumerate() {
                    log.push_str(&format!("{}\t{pid}\t{}\n", index + 1, at.duration_since(start).as_micros()));
                }
                std::fs::write(dir.join(format!("printed-{i}.tsv")), log).unwrap();
            }
        }
    }
    if let Some(bodies) = skeletons {
        bodies.report(start, path.as_deref());
    }
    for (i, p) in people.iter().enumerate() {
        p.report(i, &sent, &commands);
        let slot = a.game.link.poses().read_remote(seats[i]).unwrap();
        assert_eq!(slot.netid, p.client.ped);
        let Some(Pose::Ped(last)) = slot.latest() else { panic!("passager {i} absent à l'arrivée") };
        assert_eq!(last.velocity, [0; 3]);
        let destination = sent.last().unwrap().position;
        let d = (last.position[0] - destination[0]).hypot(last.position[1] - destination[1]);
        assert!((d - SEATS[i][0].hypot(SEATS[i][1])).abs() < 0.02, "place {i} à {d} m");
    }
    for client in std::iter::once(&a).chain(people.iter().map(|p| &p.client)) {
        for (_, m) in client.received.try_iter() {
            match m {
                EntityMessage::Remove { netid } | EntityMessage::Ownership { netid, .. } =>
                    assert!(netid != id && netid != a.ped && people.iter().all(|p| p.client.ped != netid), "{m:?}"),
                EntityMessage::Seat { ped, vehicle, seat } => {
                    let expected = if ped == a.ped { -1 } else { people.iter().position(|p| p.client.ped == ped).unwrap() as i8 };
                    assert_eq!((vehicle, seat), (id, expected));
                }
                _ => {}
            }
        }
    }
}
