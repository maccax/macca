//! Liaisons réelles, serveur de production et hôtes sans rendu. Le serveur et les
//! réserves vivent dans le dossier temporaire du test. Aucun accès à une partie du joueur.
//! Construire macca-server dans le même profil avant de lancer ce test explicite.

mod shared;
#[path = "actions/carry.rs"]
mod carry;
#[path = "actions/clock.rs"]
mod clock;
#[path = "actions/cooperation.rs"]
mod cooperation;
#[path = "actions/grouped.rs"]
mod grouped;
#[path = "actions/handoff.rs"]
mod handoff;
#[path = "actions/life.rs"]
mod life;
#[path = "actions/population.rs"]
mod population;
#[path = "actions/race.rs"]
mod race;
#[path = "actions/road.rs"]
mod road;
#[path = "actions/scripted.rs"]
mod scripted;

use shared::program::Program;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use macca_link::frames::Step;
use macca_link::table::LOCAL_PED;
use macca_network::simulator::{Profile, Relay};
use macca_resources::host::{FakeHost, Host, LocalPlayer, NativeBlock};
use macca_sync::{Clip, ClipPair, EntityMessage, Gait, Header, NetId, PedPose, Pose, acts, clip_flags};
use shared::{DELAY, FakeGame, write};

fn start(root: &Path) -> (Program, SocketAddr, String) {
    start_with_config(root, "")
}

fn start_with_config(root: &Path, extra: &str) -> (Program, SocketAddr, String) {
    let data = root.join("data");
    write(
        &data,
        "server.cfg",
        format!("set network_bindAddress 127.0.0.1\nset network_port 0\nset web_enabled 0\n{extra}ensure gestes\n").as_bytes(),
    );
    write(
        &data,
        "resources/gestes/fxmanifest.lua",
        b"fx_version 'cerulean'\nclient_script 'cl.lua'\nserver_script 'sv.lua'\n",
    );
    write(&data, "resources/gestes/cl.lua", br#"
        RegisterNetEvent('gestes:log', function(value) print(value) end)
        RegisterCommand('changer', function() TriggerServerEvent('gestes:changer') end)
        RegisterCommand('verifier', function() TriggerServerEvent('gestes:verifier') end)
        RegisterCommand('valider', function() TriggerServerEvent('gestes:valider') end)
    "#);
    write(&data, "resources/gestes/sv.lua", br#"
        local checked, total, completed = {}, 0, 0
        RegisterNetEvent('gestes:valider', function()
            local id = source
            if GetPlayerRoutingBucket(id) ~= 17 then return end
            if not checked[id] then
                checked[id] = true
                total = total + 1
                if total == 2 then
                    completed = completed + 1
                    TriggerClientEventInChannel('gestes:log', 17, 'equipe', 'objectif-termine')
                end
            end
            TriggerClientEvent('gestes:log', id, 'valide-' .. total .. '-' .. completed)
        end)
        RegisterNetEvent('gestes:changer', function()
            local id = source
            local bucket = GetPlayerRoutingBucket(id) == 0 and 17 or 0
            SetPlayerRoutingBucket(id, bucket)
            assert(GetPlayerRoutingBucket(id) == bucket)
            JoinPlayerChannel(id, 'equipe')
        end)
        RegisterNetEvent('gestes:verifier', function()
            local bucket = GetPlayerRoutingBucket(source)
            TriggerClientEvent('gestes:log', source, 'bilan-' .. bucket .. '-' .. total .. '-' .. completed)
            TriggerClientEventNear('gestes:log', bucket, 11, 100, 30, 5, 'proche-' .. bucket)
            TriggerClientEventInChannel('gestes:log', 17, 'equipe', 'canal-' .. bucket)
            TriggerClientEvent('gestes:log', -1, 'fin-' .. bucket)
        end)
    "#);
    let server = Program::launch(&data, &[]);
    let (address, key) = (server.address, server.key.clone());
    (server, address, key)
}

/// Ce que la couche du client remettrait au pont après le passage des deux anneaux.
struct Observer(FakeHost, Sender<(Instant, EntityMessage)>);

impl Host for Observer {
    fn call_native(&self, id: u32, block: &mut NativeBlock) -> Result<(), String> {
        self.0.call_native(id, block)
    }

    fn game_time_ms(&self) -> u64 {
        self.0.game_time_ms()
    }

    fn local_player(&self) -> LocalPlayer {
        self.0.local_player()
    }

    fn entity(&self, payload: &[u8]) {
        let _ = self.1.send((Instant::now(), EntityMessage::from_bytes(payload).unwrap()));
    }
}

struct Client {
    game: FakeGame,
    received: Receiver<(Instant, EntityMessage)>,
    ped: NetId,
    epoch: u32,
}

impl Client {
    fn connect(address: SocketAddr, key: &str, path: &Path) -> Self {
        Self::connect_with(address, key, path, |transport| Box::new(transport))
    }

    fn connect_with(
        address: SocketAddr, key: &str, path: &Path,
        adapt: impl FnOnce(macca_link::game::LinkTransport) -> Box<dyn macca_resources::transport::Transport> + Send + 'static,
    ) -> Self {
        let (tx, received) = channel();
        let host = Arc::new(Observer(FakeHost::new(), tx));
        host.0.silence();
        let game = FakeGame::launch_with_transport(&address.to_string(), key, path, None, host, adapt);
        game.wait_step("prêt", |s| matches!(s, Step::Ready { .. }));
        let start = Instant::now();
        loop {
            if let (_, EntityMessage::Welcome { netid, epoch }) =
                received.recv_timeout(DELAY.saturating_sub(start.elapsed())).expect("accueil")
            {
                game.link.poses().send_ped_model(0x0b4a_2c1d).unwrap();
                return Self {
                    game,
                    received,
                    ped: netid,
                    epoch,
                };
            }
        }
    }

    fn sample(&self, sequence: u32, x: f32) -> Option<u32> {
        self.sample_with_gait(sequence, x, Gait::Run)
    }

    fn sample_with_gait(&self, sequence: u32, x: f32, gait: Gait) -> Option<u32> {
        let clock = self.game.layer.get()?.server_clock()?;
        let (tick, offset_us) = clock.now()?;
        let hz = clock.hz()?;
        let pose = Pose::Ped(PedPose {
            header: Header {
                netid: self.ped,
                epoch: self.epoch,
                sequence,
                tick: tick as u32,
                offset_us,
            },
            flags: 0,
            gait,
            heading: 0,
            position: [x, 100.0, 30.0],
            velocity: [0, 0, 0],
        });
        self.game.link.poses().write_local(LOCAL_PED, &pose).unwrap();
        let start = (tick * 1_000_000).div_ceil(u64::from(hz));
        Some(((start + u64::from(offset_us)) / 1000) as u32)
    }

    fn sees(&self, other: NetId, slot: &mut Option<(u16, u32)>) -> bool {
        for (_, message) in self.received.try_iter() {
            if let EntityMessage::Create { netid, slot: id, pose, .. } = message
                && netid == other
            {
                *slot = Some((id, pose.header().sequence));
            }
        }
        slot.is_some_and(|(id, first)| {
            self.game
                .link
                .poses()
                .read_remote(id)
                .is_ok_and(|s| s.netid == other && s.latest().is_some_and(|p| p.header().sequence > first))
        })
    }

    fn wait_for(&self, label: &str, mut matches: impl FnMut(&EntityMessage) -> bool) -> EntityMessage {
        let start = Instant::now();
        loop {
            let (_, message) = self.received.recv_timeout(DELAY.saturating_sub(start.elapsed()))
                .unwrap_or_else(|_| panic!("{label} absent, journal {:?}", self.game.lines.all()));
            if matches(&message) {
                return message;
            }
        }
    }

    fn switch(&mut self) {
        self.game.command("changer");
        let next = self.wait_for("mandat de mission", |m| matches!(m, EntityMessage::Ownership { netid, .. } if *netid == self.ped));
        let EntityMessage::Ownership { epoch, .. } = next else { unreachable!() };
        assert!(epoch > self.epoch);
        self.epoch = epoch;
    }
}

#[test]
#[ignore = "construire d'abord macca-server dans le même profil"]
fn two_layers_and_stop_cross_the_real_server() {
    for (min, max, losses) in [(60, 100, 0.03), (300, 500, 0.05)] {
        check_actions(min, max, losses);
    }
}

fn check_actions(min: u64, max: u64, losses: f64) {
    let d = tempfile::tempdir().unwrap();
    let (_server, address, key) = start(d.path());
    let profile = Profile::half(Duration::from_millis(min), Duration::from_millis(max), losses, 0.10);
    let relay = Relay::launch(address, profile, profile, 73).unwrap();
    let a = Client::connect(address, &key, &d.path().join("a"));
    let b = Client::connect(relay.address(), &key, &d.path().join("b"));
    let mut seq = 0;
    meet(&a, &b, &mut seq);
    send_actions(&a, &b, seq, &relay, min, max);
}

fn meet(a: &Client, b: &Client, seq: &mut u32) -> (u16, u16) {
    assert_ne!(a.ped, b.ped);
    // Une création fiable ne suffit pas. Au moins un datagramme ultérieur est nécessaire
    // dans chaque sens pour négocier la lecture des deux couches.
    let (mut from_b, mut from_a) = (None, None);
    let start = Instant::now();
    loop {
        *seq += 1;
        let _ = a.sample(*seq, 10.0);
        let _ = b.sample(*seq, 12.0);
        if a.sees(b.ped, &mut from_b) && b.sees(a.ped, &mut from_a) {
            return (from_b.unwrap().0, from_a.unwrap().0);
        }
        assert!(start.elapsed() < DELAY, "poses absentes A {from_b:?}, B {from_a:?}");
        std::thread::sleep(Duration::from_millis(16));
    }
}

fn layers() -> ClipPair {
    let main = Clip {
        dict: 11,
        clip: 12,
        phase: 0.25,
        speed: 0.5,
        rate: 1.0,
        flags: clip_flags::LOOP,
        filter: 0,
    };
    let layer = Clip {
        dict: 21,
        clip: 22,
        flags: clip_flags::LOOP | clip_flags::LAYER,
        ..main
    };
    ClipPair([main, layer])
}

fn send_actions(a: &Client, b: &Client, mut seq: u32, relay: &Relay, min: u64, max: u64) {
    let pair = layers();
    let poses = a.game.link.poses();
    let mut expected = Vec::new();
    for (clips, phone) in [
        (pair, Some(1)),
        (ClipPair::single(pair.0[1]), None),
        (ClipPair::NONE, None),
    ] {
        seq += 1;
        // La couche peut tenir le verrou de son horloge pendant un tick.
        let wait = Instant::now();
        let time_ms = loop {
            if let Some(at) = a.sample(seq, 10.0) {
                break at;
            }
            assert!(wait.elapsed() < DELAY, "horloge de A absente");
            std::thread::sleep(Duration::from_millis(4));
        };
        let sent = Instant::now();
        poses
            .send_entity(&EntityMessage::Clips {
                ped: NetId::NONE,
                time_ms,
                clips,
            })
            .unwrap();
        expected.push((
            sent,
            EntityMessage::Clips {
                ped: a.ped,
                time_ms,
                clips,
            },
        ));
        if clips != ClipPair::NONE {
            let act = acts::phone(phone);
            poses.send_entity(&EntityMessage::Act { ped: NetId::NONE, act }).unwrap();
            expected.push((sent, EntityMessage::Act { ped: a.ped, act }));
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    let start = Instant::now();
    let mut ages = Vec::new();
    for (sent, want) in expected {
        loop {
            let (at, got) = b
                .received
                .recv_timeout(DELAY.saturating_sub(start.elapsed()))
                .expect("geste absent");
            if matches!(
                got,
                EntityMessage::Clips { .. } | EntityMessage::Clip { .. } | EntityMessage::Act { .. }
            ) {
                assert_eq!(got, want);
                ages.push(at.duration_since(sent).as_millis());
                break;
            }
        }
    }
    println!(
        "Aller-retour {min} à {max} ms, gestes lus après {ages:?} ms, relais de B {:?}",
        relay.counters()
    );
}

#[test]
#[ignore = "serveur local, coupures ciblées de 85 ms sur le dernier geste"]
fn stop_at_the_start_of_a_short_blackout() {
    let d = tempfile::tempdir().unwrap();
    let (_server, address, key) = start(d.path());
    let profile = Profile { min_delay: Duration::from_millis(200), max_delay: Duration::from_millis(200), ..Profile::PERFECT };
    let relay = Relay::launch(address, profile, profile, 211).unwrap();
    let a = Client::connect(address, &key, &d.path().join("a"));
    let b = Client::connect(relay.address(), &key, &d.path().join("b"));
    let mut seq = 0;
    meet(&a, &b, &mut seq);
    let mut delays = Vec::new();
    let mut send = |clips| {
        seq += 1;
        let start = Instant::now();
        let time_ms = loop {
            if let Some(at) = a.sample(seq, 10.0) {
                break at;
            }
            assert!(start.elapsed() < DELAY, "horloge de A");
            std::thread::sleep(Duration::from_millis(3));
        };
        let sent = Instant::now();
        a.game.link.poses().send_entity(&EntityMessage::Clips { ped: NetId::NONE, time_ms, clips }).unwrap();
        (sent, EntityMessage::Clips { ped: a.ped, time_ms, clips })
    };
    let receive = |want| {
        let got = b.wait_for("geste", |m| matches!(m, EntityMessage::Clips { .. } | EntityMessage::Clip { .. }));
        assert_eq!(got, want, "message doublé ou reçu dans le désordre");
    };
    for clip in 1..=6 {
        let gesture = Clip { dict: 11, clip, phase: 0.2, rate: 1.0, speed: 0.5, flags: clip_flags::LOOP, filter: 0 };
        receive(send(ClipPair::single(gesture)).1);
        let before = relay.counters().cuts;
        relay.cut(true);
        let (sent, stop) = send(ClipPair::NONE);
        std::thread::sleep(Duration::from_millis(85));
        relay.cut(false);
        receive(stop);
        delays.push(sent.elapsed().as_millis());
        assert!(relay.counters().cuts > before, "aucun paquet coupé");
    }
    // Ce dernier départ suit forcément le dernier arrêt sur le flux fiable.
    receive(send(ClipPair::single(Clip { dict: 11, clip: 7, flags: clip_flags::LOOP, rate: 1.0, ..Clip::NONE })).1);
    println!("Arrêts sous coupure de 85 ms, RTT 400 ms, délais {delays:?} ms, relais {:?}", relay.counters());
}

#[test]
#[ignore = "construire d'abord macca-server dans le même profil"]
fn a_mission_can_separate_and_reunite_two_players_at_the_same_place() {
    let d = tempfile::tempdir().unwrap();
    let (_server, address, key) = start(d.path());
    let profile = Profile::half(Duration::from_millis(60), Duration::from_millis(100), 0.03, 0.10);
    let relay = Relay::launch(address, profile, profile, 93).unwrap();
    let a = Client::connect(address, &key, &d.path().join("a"));
    let mut b = Client::connect(relay.address(), &key, &d.path().join("b"));
    let mut seq = 0;
    let (from_b, from_a) = meet(&a, &b, &mut seq);
    separate(&a, &mut b, from_b, from_a);
    b.game.command("verifier");
    a.game.lines.wait("fin-17");
    b.game.lines.wait("fin-17");
    for line in ["proche-17", "canal-17"] {
        assert_eq!((a.game.lines.count(line), b.game.lines.count(line)), (0, 1));
    }
    b.switch();
    meet(&a, &b, &mut seq);
    b.game.command("verifier");
    for client in [&a, &b] {
        client.game.lines.wait("fin-0");
        assert_eq!(client.game.lines.count("proche-0"), 1);
        assert_eq!(client.game.lines.count("canal-0"), 0);
    }
    println!("Mission 0 → 17 → 0, mandats jusqu'à {}, relais de B {:?}", b.epoch, relay.counters());
}

fn separate(a: &Client, b: &mut Client, from_b: u16, from_a: u16) {
    b.switch();
    for (client, id, slot) in [(a, b.ped, from_b), (&*b, a.ped, from_a)] {
        client.wait_for("sortie de zone", |m| matches!(m, EntityMessage::Remove { netid } if *netid == id));
        client.game.link.poses().release_slot(slot, id).unwrap();
    }
}

#[test]
#[ignore = "serveur local, coupure de dix secondes"]
fn a_cooperative_checkpoint_survives_an_outage_without_double_completion() {
    let d = tempfile::tempdir().unwrap();
    let (_server, address, key) = start(d.path());
    let relay = Relay::launch(address, Profile::PERFECT, Profile::PERFECT, 21).unwrap();
    let mut a = Client::connect(address, &key, &d.path().join("a"));
    let mut b = Client::connect(relay.address(), &key, &d.path().join("b"));
    let mut seq = 0;
    let (from_b, from_a) = meet(&a, &b, &mut seq);
    separate(&a, &mut b, from_b, from_a);
    // A est encore dans l'instance 0. Seul B contribue, même si chacun répète sa demande.
    a.game.command("valider");
    b.game.command("valider");
    b.game.lines.wait("valide-1-0");
    a.switch();
    meet(&a, &b, &mut seq);
    relay.cut(true);
    b.game.command("valider");
    a.game.command("valider");
    a.game.lines.wait("objectif-termine");
    assert_eq!(b.game.lines.count("objectif-termine"), 0);
    std::thread::sleep(Duration::from_secs(10));
    let back = Instant::now();
    relay.cut(false);
    b.game.wait_step("reprise", |s| matches!(s, Step::Resume));
    b.game.lines.wait("objectif-termine");
    let elapsed = back.elapsed();
    b.game.command("valider");
    b.game.command("verifier");
    b.game.lines.wait("bilan-17-2-1");
    for client in [&a, &b] {
        client.game.lines.wait("fin-17");
        assert_eq!(client.game.lines.count("objectif-termine"), 1);
        assert_eq!(client.game.lines.count("canal-17"), 1);
    }
    assert_eq!(b.game.lines.count("valide-2-1"), 2);
    println!("Objectif commun reçu après {:.3} s de reprise, relais de B {:?}", elapsed.as_secs_f64(), relay.counters());
}
