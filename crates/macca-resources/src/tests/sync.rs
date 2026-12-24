//! La synchronisation vue du fil des scripts, avec une fausse synchronisation ; la vraie a ses essais dans
//! `macca-world`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use super::Bench;
use crate::sync::{EntityState, EntitySync};
use crate::transport::{ClientEndpoint, Target, Message, Origin, Transport};

/// Le numéro du personnage du joueur 1.
const PED_1: i64 = (1 << 24) + 1;

/// Note ce qu'on lui demande et rend les messages qu'on lui donne.
#[derive(Default)]
struct Fake {
    calls: RefCell<Vec<String>>,
    to_send: RefCell<Vec<(u32, Arc<[u8]>)>>,
    tick: Cell<u64>,
    reads: Cell<u32>,
}

impl EntitySync for Fake {
    fn arrival(&self, player: u32, instance: u32) -> Option<Arc<[u8]>> {
        self.calls.borrow_mut().push(format!("arrivee {player} {instance}"));
        Some(Arc::from([1u8, player as u8]))
    }

    fn departure(&self, player: u32) {
        self.calls.borrow_mut().push(format!("depart {player}"));
    }

    fn resume(&self, player: u32) {
        self.calls.borrow_mut().push(format!("reprise {player}"));
    }

    fn set_instance(&self, player: u32, instance: u32) {
        self.calls.borrow_mut().push(format!("instance {player} {instance}"));
    }

    fn player_sample(&self, player: u32) -> Option<crate::sync::PlayerSample> {
        (player == 1).then_some(crate::sync::PlayerSample {
            position: [1.25, 2.5, 3.0], time_us: 8_000_000_005, epoch: 19, sequence: 54,
            instance: self.tick.get() as u32, alive: self.tick.get() == 0,
        })
    }

    fn driver_sample(&self, player: u32) -> Option<crate::sync::DriverSample> {
        (player == 1).then_some(crate::sync::DriverSample {
            vehicle: PED_1 + 1, position: [112.5, 400.0, 30.25], time_us: 4_500_000_001, epoch: 7,
            sequence: 31, instance: self.tick.get() as u32,
        })
    }

    fn positions(&self, previous: Option<u64>, visit: &mut dyn FnMut(u32, Option<crate::world::Position>)) -> Option<u64> {
        let tick = self.tick.get();
        if Some(tick) != previous {
            self.reads.set(self.reads.get() + 1);
            for player in [1, 2] {
                let position = crate::world::Position {
                    instance: if player == 2 && tick >= 3 { 17 } else { 0 },
                    xyz: [4.0, 5.0, 6.0],
                };
                visit(player, (player == 1 || tick != 4).then_some(position));
            }
        }
        Some(tick)
    }

    fn messages(&self) -> Vec<(u32, Arc<[u8]>)> {
        std::mem::take(&mut *self.to_send.borrow_mut())
    }

    fn ped(&self, player: u32) -> Option<i64> {
        self.calls.borrow_mut().push(format!("personnage {player}"));
        (player == 1).then_some(PED_1)
    }

    fn entity(&self, script_id: i64) -> Option<EntityState> {
        (script_id == PED_1).then_some(EntityState { position: [1.0, 2.0, 3.5], heading_degrees: 90.0, owner: 1, ..EntityState::default() })
    }

    fn proposal(&self, payload: &[u8]) -> Option<(&'static str, crate::value::ScriptValue)> {
        self.calls.borrow_mut().push("proposition".into());
        (payload == [66]).then_some((crate::sync::DAMAGE, crate::value::ScriptValue::Integer(40)))
    }

    fn player_message(&self, player: u32, payload: &[u8]) {
        self.calls.borrow_mut().push(format!("message {player} {payload:?}"));
    }
}

/// Le transport du client, qui note ce qu'il reçoit, dans l'ordre.
struct Spy {
    inside: ClientEndpoint,
    seen_set: Arc<Mutex<Vec<String>>>,
    /// Envoyés au serveur au prochain relevé, comme le ferait le jeu.
    outbox: Arc<Mutex<Vec<Message>>>,
}

impl Transport for Spy {
    fn send(&mut self, target: Target, message: Message) -> Result<(), String> {
        self.inside.send(target, message)
    }

    fn receive(&mut self) -> Option<(Origin, Message)> {
        for m in std::mem::take(&mut *self.outbox.lock().unwrap()) {
            let _ = self.inside.send(Target::Server, m);
        }
        let arrived = self.inside.receive();
        if let Some((_, m)) = &arrived {
            let name = match m {
                Message::Welcome { .. } => "accueil".to_owned(),
                Message::Session { .. } => "session".to_owned(),
                Message::Entity { payload } => format!("entite {payload:?}"),
                Message::Resource { name, .. } => format!("ressource {name}"),
                Message::Event { name, .. } => format!("evenement {name}"),
                _ => "autre".to_owned(),
            };
            self.seen_set.lock().unwrap().push(name);
        }
        arrived
    }
}

#[test]
fn welcome_functions_and_messages() {
    let mut b = Bench::new();
    b.simple(
        "sp-s",
        "RegisterNetEvent('sp-s:bonjour', function() end)",
        r#"
        AddEventHandler('playerJoining', function()
            local ped = GetPlayerPed(source)
            local c = GetEntityCoords(ped)
            print('joining', ped, DoesEntityExist(ped), ('%.1f %.1f %.1f'):format(c.x, c.y, c.z),
                ('%.1f'):format(GetEntityHeading(ped)), NetworkGetEntityOwner(ped))
            print('inconnu', DoesEntityExist(42), ('%.1f'):format(GetEntityCoords(42).x), NetworkGetEntityOwner(42),
                GetPlayerPed(99), GetPlayerPed('1') == ped, DoesEntityExist('x'))
            TriggerClientEvent('sp-s:bonjour', source)
        end)
        AddEventHandler('playerDropped', function() print('dropped', GetPlayerPed(source)) end)
        "#,
    );
    let fake = Rc::new(Fake::default());
    b.sync = Some(fake.clone());
    let seen_set = Arc::new(Mutex::new(Vec::new()));
    let v = seen_set.clone();
    let outbox = Arc::new(Mutex::new(Vec::new()));
    let o = outbox.clone();
    let catalog = b.catalog();
    b.launch_envelope(catalog.clone(), catalog, move |inside| Box::new(Spy { inside, seen_set: v, outbox: o }));
    let text = b.text();
    assert!(text.contains("[sp-s/server] joining\t16777217\ttrue\t1.0 2.0 3.5\t90.0\t1"), "{text}");
    assert!(text.contains("[sp-s/server] inconnu\tfalse\t0.0\t-1\t0\ttrue\tfalse"), "{text}");
    // L'accueil de son personnage arrive au client juste après son admission, avant ses ressources et tout événement.
    {
        let mut seen_set = seen_set.lock().unwrap();
        // Un événement ordinaire ferme son arrivée, qui part au débit des fichiers (`macca-network`) : aucun avant sa première ressource, sauf l'envoi étalé, que le réseau connaît.
        let first = seen_set.iter().position(|n| n.starts_with("ressource")).expect("une ressource");
        let early: Vec<_> = seen_set[..first].iter().filter(|n| n.starts_with("evenement") && **n != format!("evenement {}", crate::latent::EVENT)).collect();
        assert!(early.is_empty(), "{early:?}");
        // Sauf ce que la couche se dit à elle-même.
        seen_set.retain(|n| ![crate::latent::EVENT, crate::reserved::EVENT].iter().any(|e| n == &format!("evenement {e}")));
        assert_eq!(seen_set[..3], ["accueil", "session", "entite [1, 1]"], "{seen_set:?}");
        let bonjour = seen_set.iter().position(|n| n == "evenement sp-s:bonjour").expect("l'événement");
        assert!(bonjour > 2);
    }
    assert_eq!(fake.calls.borrow()[0], "arrivee 1 0");

    // Les messages de la synchronisation partent au battement, dans leur ordre ; ceux d'un joueur absent sont laissés.
    fake.to_send.borrow_mut().extend([(1, Arc::from([3u8, 3])), (7, Arc::from([4u8])), (1, Arc::from([5u8]))]);
    b.round();
    b.rounds(2);
    {
        let seen_set = seen_set.lock().unwrap();
        assert_eq!(seen_set[seen_set.len() - 2..], ["entite [3, 3]", "entite [5]"]);
    }
    assert!(!b.text().contains("not sent"));

    // Un message d'entité du joueur (son `PedModel`) va à la synchronisation, jamais aux scripts.
    outbox.lock().unwrap().push(Message::Entity { payload: Arc::from([1u8, 6, 9]) });
    b.rounds(3);
    assert!(fake.calls.borrow().contains(&"message 1 [1, 6, 9]".to_owned()), "{:?}", fake.calls.borrow());

    // La reprise après une coupure, puis le départ : playerDropped lit encore le personnage, retiré ensuite.
    b.resume(1, 500);
    b.round();
    assert!(fake.calls.borrow().contains(&"reprise 1".to_owned()));
    b.client = None;
    b.rounds(2);
    assert!(b.text().contains("[sp-s/server] dropped\t16777217"));
    let calls = fake.calls.borrow();
    assert_eq!(calls[calls.len() - 2..], ["personnage 1", "depart 1"]);
}

/// Un coup n'arrive au monde que si aucune ressource ne le refuse ; sans écoute, il passe sans être décodé.
#[test]
fn a_server_script_can_refuse_a_hit() {
    let mut b = Bench::new();
    b.simple("sp-s", "N = 0", "N = 0");
    let fake = Rc::new(Fake::default());
    b.sync = Some(fake.clone());
    let outbox = Arc::new(Mutex::new(Vec::new()));
    let o = outbox.clone();
    let catalog = b.catalog();
    b.launch_envelope(catalog.clone(), catalog, move |inside| Box::new(Spy { inside, seen_set: Arc::default(), outbox: o }));
    let arrived = |b: &mut Bench| {
        fake.calls.borrow_mut().clear();
        outbox.lock().unwrap().push(Message::Entity { payload: Arc::from([66u8]) });
        b.rounds(3);
        let calls = fake.calls.borrow();
        (calls.contains(&"proposition".to_owned()), calls.contains(&"message 1 [66]".to_owned()))
    };
    assert_eq!(arrived(&mut b), (false, true), "personne n'écoute");
    b.server_side::<()>("sp-s", "AddEventHandler('weaponDamageEvent', function(sender, data) print('coup', sender, source, data) if REFUSE then CancelEvent() end end)");
    assert_eq!(arrived(&mut b), (true, true), "vu, laissé");
    assert!(b.text().contains("[sp-s/server] coup\t1\t1\t40"), "{}", b.text());
    b.server_side::<()>("sp-s", "REFUSE = true");
    assert_eq!(arrived(&mut b), (true, false), "refusé : le monde n'en sait rien");
}

#[test]
fn missions_switch_the_world_and_nearby_events_together() {
    let mut b = Bench::new();
    b.simple("mission", "RegisterNetEvent('info', function(m) print(GetPlayerServerId(PlayerId()),m) end)", "N = 0");
    let fake = Rc::new(Fake::default());
    b.sync = Some(fake.clone());
    b.launch();
    b.player_second();
    assert!(b.client_side::<bool>("mission", "return SetPlayerRoutingBucket == nil and GetPlayerRoutingBucket == nil"));
    fake.tick.set(1);
    b.server_side::<()>("mission", r#"
        assert(GetPlayerRoutingBucket('2') == 0 and GetPlayerRoutingBucket(99) == 0)
        assert(JoinPlayerChannel(2, 'equipe'))
        TriggerClientEventNear('info', 0, 4,5,6, 1, 'avant')
        SetPlayerRoutingBucket('2', 17)
        assert(GetPlayerRoutingBucket(2) == 17)
        assert(JoinPlayerChannel(2, 'equipe'))
        SetPlayerRoutingBucket(2, '17')
        TriggerClientEventInChannel('info', 0, 'equipe', 'ancien')
        TriggerClientEventInChannel('info', 17, 'equipe', 'nouveau')
        TriggerClientEventNear('info', 0, 4,5,6, 1, 'apres')
        TriggerClientEventNear('info', 17, 4,5,6, 1, 'premature')
    "#);
    b.round();
    assert_eq!(b.lines(), ["[mission] 1\tavant", "[mission] 1\tapres", "[mission] 2\tavant", "[mission] 2\tnouveau"]);
    assert_eq!(fake.reads.get(), 1);
    assert_eq!(fake.calls.borrow().iter().filter(|s| s.starts_with("instance ")).collect::<Vec<_>>(), ["instance 2 17"]);
    assert!(!b.server.as_ref().unwrap().checked_position(2, crate::world::Position { instance: 0, xyz: [4.0; 3] }));
    b.resume(2, 500);
    b.round();
    for tick in 2..=4 {
        fake.tick.set(tick);
        b.server_side::<()>("mission", r#"
            assert(GetPlayerRoutingBucket(2) == 17)
            TriggerClientEventNear('info', 0, 4,5,6, 1, 'un')
            TriggerClientEventNear('info', 17, 4,5,6, 1, 'deux')
        "#);
        b.round();
        let mut expected = vec!["[mission] 1\tun"];
        if tick == 3 { expected.push("[mission] 2\tdeux"); }
        assert_eq!(b.lines(), expected);
        assert_eq!(fake.reads.get(), tick as u32);
    }
    b.server_side::<()>("mission", r#"
        for _, bad in ipairs({-1, 3.25, 4294967296, false, 'bad'}) do
            assert(not pcall(SetPlayerRoutingBucket, 2, bad))
        end
        assert(not pcall(SetPlayerRoutingBucket, 3, 50))
        assert(GetPlayerRoutingBucket(2) == 17)
        SetPlayerRoutingBucket(2, 0)
        assert(GetPlayerRoutingBucket(2) == 0)
    "#);
    assert!(fake.calls.borrow().contains(&"instance 2 0".to_owned()));
}

#[test]
fn race_review_compares_unrounded_times_without_declaring_a_false_tie() {
    let mut b = Bench::new();
    b.simple("course", "", include_str!("../../../../server/dev-resources/[tests]/macca-test-course/ligne.lua"));
    b.launch();
    b.server_side::<()>("course", r#"
        local t = 9876543210
        for _, delta in ipairs({-20000, -499, 0, 1, 499, 19999, 20000}) do
            assert(VerdictCourse(t + delta, t, 20000) == 'course-a-revoir-delta-us-' .. delta)
        end
        assert(VerdictCourse(t, t + 20001, 20000) == 'course-resultat-1-ecart-ms-20')
        assert(VerdictCourse(t + 20001, t, 20000) == 'course-resultat-2-ecart-ms-20')
        assert(VerdictCourse(t + 499, t, 0) == 'course-resultat-0-ecart-ms-0')
        assert(VerdictCourse(t + 500, t, 0) == 'course-resultat-2-ecart-ms-1')
    "#);
}

#[test]
fn race_signal_checks_the_clock_again_and_fires_only_once() {
    let mut b = Bench::new();
    b.simple("course", "N = 0", "");
    b.launch();
    // Faire avancer à la main les images du vrai script pour tester les bornes exactes.
    b.client_side::<()>("course", concat!(r#"
        local handlers, threads, signals = {}, {}, {}
        local now, age, trip, uncertainty, live, remaining = 1000, 0, 30, 15, true, 0
        local function GetNetworkTimeStatus() return now, age, trip, uncertainty, live, remaining end
        local function RegisterCommand() end
        local function RegisterNetEvent(name, fn) handlers[name] = fn end
        local function CreateThread(fn) threads[#threads+1] = coroutine.wrap(fn) end
        local function Wait() coroutine.yield() end
        local function TriggerServerEvent(name, id, at, signal)
            assert(name == 'course:signal' and at == 3500)
            signals[#signals+1] = id .. '-' .. signal
        end
        local function print() end
    "#, include_str!("../../../../server/dev-resources/[tests]/macca-test-course/client.lua"), r#"
        local prepare, arm, validate = handlers['course:preparer'], handlers['course:armer'], handlers['course:validate']
        local function start(id)
            now, age, trip, uncertainty, live, remaining = 1000, 0, 30, 15, true, 0
            prepare(id, 3500)
            assert(signals[#signals] == id .. '-pret')
            arm(id, 3500)
            validate(id, 3500)
            now = 3500
            return threads[#threads]
        end
        local frame = start(1)
        now, age, trip, uncertainty, remaining = 3600, 1500, 1000, 550, 20
        frame()
        assert(signals[2] == '1-parti')
        prepare(1, 3500)
        arm(1, 3500)
        frame()
        assert(#signals == 2)
        for id, change in ipairs({
            function() live = false end, function() now = nil end, function() age = 1501 end,
            function() trip = 1001 end, function() uncertainty = 551 end,
            function() remaining = 21 end, function() now = 3601 end,
        }) do
            frame = start(id+1)
            change()
            frame()
            assert(signals[#signals] == (id+1) .. '-refus')
        end
        now = 1000
        prepare(9, 3500)
        arm(9, 3501)
        arm(8, 3500)
        now = 3500
        threads[#threads]()
        assert(signals[#signals] == '9-refus')
        frame = start(10)
        handlers['course:etat']('course-annulee', 10)
        frame()
        assert(signals[#signals] == '10-pret')
        assert(#signals == 19)
        for id = 11, 12 do
            now = 1000
            prepare(id, 3500)
            validate(id, 3500) -- avant l'accord
            arm(id, 3500)
            validate(id - 1, 3500)
            validate(id, 3501)
            now = 3500
            if id == 12 then validate(id, 3500) end -- déjà trop tard
            threads[#threads]()
            assert(signals[#signals] == id .. '-refus')
        end
    "#));
}

#[test]
fn race_verdict_requires_the_right_two_confirmations_before_timeout() {
    let mut b = Bench::new();
    b.simple("course", "", include_str!("../../../../server/dev-resources/[tests]/macca-test-course/ligne.lua"));
    b.launch();
    b.server_side::<()>("course", concat!(r#"
        local events, source, now, seq, position = {}, 1, 1000, 1, 110
        local function RegisterNetEvent(name, fn) events[name] = fn end
        local function AddEventHandler() end
        local function CreateThread() end
        local function TriggerClientEvent() end
        local function GetPlayerRoutingBucket() return 7 end
        local function GetPlayerPing(id) return id == 1 and 1 or 400 end
        local function GetGameTimer() return now end
        local function GetNetworkTime() return now end
        local function GetConvarInt(_, fallback) return fallback end
        local function GetPlayerDriverSample(id)
            return id + 10, vector3(position, 100, 30), now * 1000, 3, seq
        end
    "#, include_str!("../../../../server/dev-resources/[tests]/macca-test-course/server.lua"), r#"
        local join, signal = events['course:inscription'], events['course:signal']
        for _, confirmed in ipairs({false, true}) do
            courses[7], now, position, seq = nil, 1000, 110, 1
            source = 1
            join()
            source = 2
            join()
            local c = courses[7]
            assert(not avancer(c) and c.at == 3500)
            local function report(who, kind)
                source = who
                signal(c.id, c.at, kind)
            end
            report(1, 'pret')
            report(1, 'pret')
            report(3, 'pret')
            assert(not avancer(c) and not c.armed)
            report(2, 'pret')
            assert(not avancer(c) and c.armed)
            assert(not c.validated and c.checkAt == 2580)
            report(2, 'parti') -- trop tôt
            now, seq = 3450, 2
            assert(not avancer(c))
            assert(c.validated)
            now, seq = 3500, 3
            assert(not avancer(c))
            report(1, 'parti')
            report(1, 'refus') -- une confirmation reste acquise
            report(3, 'parti')
            source = 2
            signal(c.id - 1, c.at, 'parti')
            signal(c.id, c.at + 1, 'parti')
            now, position, seq = 3540, 112, 4
            assert(not avancer(c))
            assert(c.pilotes[1].arrivee == 3520000 and c.pilotes[2].arrivee == 3520000)
            assert(not c.pilotes[2].confirmed)
            now = confirmed and 4999 or 5000
            report(2, 'parti')
            if confirmed then
                assert(avancer(c) == 'course-a-revoir-delta-us-0-recu-1')
            else
                assert(avancer(c) == 'course-annulee-signal')
            end
        end
    "#));
}

#[test]
fn race_grid_binds_the_driver_until_the_recorded_finish() {
    let mut b = Bench::new();
    b.simple("course", "", include_str!("../../../../server/dev-resources/[tests]/macca-test-course/ligne.lua"));
    b.launch();
    b.server_side::<()>("course", r#"
        local t = 5200000000
        local line = { x=11, y=0, z=10, nx=1, ny=0, demiLargeur=4, demiHauteur=2,
            intervalleUs=250000, vitesseMax=125 }
        local function sample(dt, x, seq, epoch, car)
            return { voiture=car or 14, mandat=epoch or 5, seq=seq, us=t+dt, pos=vector3(x,0,10) }
        end
        local function grid()
            local initial = sample(-150000, 10, 8)
            return { grille=initial, avant=initial }
        end
        local function run(p, s, now)
            return ReleveCourse(p, s, t, t + (now or 300000), line)
        end
        -- L'heure est celle de capture, même si la pose est lue après le signal.
        assert(run(grid(), sample(-20001,11,9)) == 'course-faux-depart')
        assert(run(grid(), sample(-20000,11,9)) == 'course-grille-a-revoir')
        assert(run(grid(), sample(-20001,10.75,9)) == nil)
        assert(run(grid(), sample(0,11,9)) == 'course-grille-a-revoir')
        assert(run(grid(), sample(100001,10,9)) == 'course-grille-a-revoir')
        assert(run(grid(), sample(100000,10,9)) == nil)
        -- Ni le trou ni les deux points du nouveau conducteur ne transfèrent la course.
        local p = grid()
        assert(not run(p, nil))
        assert(run(p, sample(0,10,9,6)) == 'course-annulee-volant')
        assert(run(p, sample(50000,12,10,6)) == 'course-annulee-volant')
        assert(run(p, sample(50000,12,10,5,15)) == 'course-annulee-volant')
        assert(not p.arrivee and not p.parti)
        assert(not run(p, sample(0,10,9)) and p.parti)
        assert(not run(p, sample(-10000,12,100)) and p.avant.seq == 9)
        local endPose = sample(40000,12,10)
        assert(not run(p, endPose, 39999) and not p.arrivee)
        assert(not run(p, endPose, 40000) and p.arrivee == t+20000)
        assert(not run(p, sample(50000,14,11,6)) and p.arrivee == t+20000)
        -- Une trajectoire de 15 m/s commence 50 ms après le signal. Toutes ses
        -- poses parviennent 50 ms en avance, la dernière ne doit pas effacer les autres.
        p = grid()
        for i = 0, 10 do
            local stamp = 50000 + math.floor((i * 1000000 + 59) / 60)
            local point = sample(stamp, 10 + i * 0.25, 9 + i)
            assert(not run(p, point, stamp - 50000))
            assert(not run(p, point, stamp - 50000))
            assert(#p.pending <= 3)
            if i < 7 then assert(not p.arrivee) end
        end
        assert(p.arrivee == t+116667)
        -- Une attente reste bornée. Un autre mandat annule même une arrivée en attente.
        p = grid()
        for i = 1, 32 do assert(not run(p, sample(i * 5000, 10, 8+i), 0)) end
        assert(run(p, sample(165000, 10, 41), 0) == 'course-grille-a-revoir')
        assert(#p.pending == 32)
        assert(run(p, sample(175000, 11, 42, 6), 180000) == 'course-annulee-volant')
        assert(not p.arrivee)
        -- Une interpolation plaçant le passage avant l'heure ne donne aucun résultat.
        p = grid()
        assert(run(p, sample(20000,12,9)) == 'course-grille-a-revoir' and not p.arrivee)
    "#);
}

#[test]
fn race_an_uncertain_finish_cannot_be_overwritten_by_a_second_crossing() {
    let mut b = Bench::new();
    b.simple("course", "", include_str!("../../../../server/dev-resources/[tests]/macca-test-course/ligne.lua"));
    b.launch();
    b.server_side::<()>("course", r#"
        local t = 5200000000
        local line = { x=11, y=0, z=10, nx=1, ny=0, demiLargeur=4, demiHauteur=2,
            intervalleUs=250000, vitesseMax=125 }
        local function sample(dt, x, y, z)
            return { voiture=14, mandat=5, seq=dt+200000, us=t+dt, pos=vector3(x,y or 0,z or 10) }
        end
        local function read(p, s, now)
            return ReleveCourse(p, s, t, now or s.us, line)
        end
        local function start()
            local initial = sample(-100000, 10)
            local p = { grille=initial, avant=initial }
            assert(not read(p, sample(0, 10)) and p.parti)
            return p
        end
        -- A passe entre 200 et 600 ms puis rebondit. B passe à 700 ms.
        -- Dater A à son second passage (900 ms) donnerait la victoire à B.
        local b = start()
        assert(not read(b, sample(600000, 10.75)))
        assert(not read(b, sample(800000, 11.25)) and b.arrivee == t+700000)
        local review = 'course-a-revoir-intervalle-us-400000'
        for _, early in ipairs({false, true}) do
            local a = start()
            assert(not read(a, sample(200000, 10.5)))
            local across = sample(600000, 11.5)
            if early then
                assert(not read(a, across, t+500000) and #a.pending == 1)
            else
                assert(read(a, across) == review)
            end
            assert(read(a, sample(800000, 10.75)) == review)
            assert(read(a, sample(1000000, 11.25)) == review and not a.arrivee)
        end
        -- La borne est incluse, y compris quand la capture tombe sur la ligne.
        local p = start()
        assert(not read(p, sample(250000, 11)) and p.arrivee == t+250000)
        assert(read(start(), sample(250001, 11)) == 'course-a-revoir-intervalle-us-250001')
        -- Une longue absence sans franchissement valide ne suspend pas une autre arrivée.
        for _, finish in ipairs({sample(400000, 12, 10), sample(400000, 12, 0, 16),
                                   sample(400000, 61), sample(400000, 9)}) do
            local stamp, reason = Passage(line, sample(0, 10), finish)
            assert(not stamp and not reason)
        end
        local stamp, reason = Passage(line, sample(0, 12), sample(400000, 10))
        assert(not stamp and not reason)
        -- À 300 km/h, une absence de 400 ms couvre environ 33 mètres.
        stamp, reason = Passage(line, sample(0, -5), sample(400000, 28.333))
        assert(not stamp and reason == review)
    "#);
}

#[test]
fn race_gate_rejects_wrong_way_jumps_and_another_vehicle() {
    let mut b = Bench::new();
    b.simple("course", "", include_str!("../../../../server/dev-resources/[tests]/macca-test-course/ligne.lua"));
    b.launch();
    b.server_side::<()>("course", r#"
        local ligne = { x=0, y=0, z=10, nx=0, ny=1, demiLargeur=4, demiHauteur=2,
            intervalleUs=250000, vitesseMax=125 }
        local function releve(x,y,z,seq,us)
            return {voiture=8, mandat=1, pos=vector3(x,y,z), us=us, seq=seq}
        end
        local a = releve(4, -5, 10, 1, 1000000)
        local b = releve(4, 10, 10, 4, 1150000)
        assert(Passage(ligne, a, b) == 1050000)
        local sur = releve(4, 0, 10, 2, 1050000)
        assert(Passage(ligne, a, sur) == 1050000 and not Passage(ligne, sur, b))
        assert(not Passage(ligne, b, releve(4, -5, 10, 5, 1300000)))
        assert(not Passage(ligne, a, releve(5, 10, 10, 4, 1150000)))
        assert(not Passage(ligne, a, releve(4, 10, 19, 4, 1150000)))
        assert(not Passage(ligne, a, releve(4, 10, 10, 4, 1005000)))
        assert(not Passage(ligne, a, releve(4, 10, 10, 4, 1300000)))
        assert(not Passage(ligne, a, releve(4, 10, 10, 4, 1000000)))
        assert(not Passage(ligne, a, releve(4, 10, 10, 1, 1150000)))
        b.mandat = 2
        assert(not Passage(ligne, a, b))
        b.mandat, b.voiture = 1, 10
        assert(not Passage(ligne, a, b))
    "#);
}

#[test]
fn mission_sees_the_position_and_life_from_one_sample_in_its_own_instance() {
    let mut b = Bench::new();
    b.simple("vie", "", "N = 0");
    let fake = Rc::new(Fake::default());
    b.sync = Some(fake.clone());
    b.launch();
    b.player_second();
    assert!(b.client_side::<bool>("vie", "return GetPlayerPoseSample == nil"));
    b.server_side::<()>("vie", r#"
        assert(GetPlayerPoseSample(2) == nil and GetPlayerPoseSample(99) == nil)
        local xyz, us, epoch, seq, alive = GetPlayerPoseSample("1")
        assert(xyz == vector3(1.25, 2.5, 3) and us == 8000000005 and epoch == 19 and seq == 54 and alive)
        SetPlayerRoutingBucket(1, 7)
        assert(GetPlayerPoseSample(1) == nil)
    "#);
    fake.tick.set(7);
    b.server_side::<()>("vie", "local p,_,_,_,alive = GetPlayerPoseSample(1) assert(p and alive == false)");
}

#[test]
fn driver_sample_is_atomic_and_cannot_cross_a_mission_transition() {
    let mut b = Bench::new();
    b.simple("course", "", "N = 0");
    let fake = Rc::new(Fake::default());
    b.sync = Some(fake.clone());
    b.launch();
    b.player_second();
    assert!(b.client_side::<bool>("course", "return GetPlayerDriverSample == nil"));
    b.server_side::<()>("course", r#"
        assert(GetPlayerDriverSample(2) == nil and GetPlayerDriverSample(99) == nil)
        local id, xyz, us, epoch, seq = GetPlayerDriverSample("1")
        assert(id == 16777218 and xyz == vector3(112.5, 400, 30.25))
        assert(us == 4500000001 and epoch == 7 and seq == 31)
        SetPlayerRoutingBucket(1, 17)
        assert(GetPlayerDriverSample(1) == nil)
    "#);
    fake.tick.set(17);
    assert!(b.server_side::<bool>("course", "return GetPlayerDriverSample(1) == 16777218"));
}

/// Sans synchronisation branchée : les fonctions répondent sans erreur.
#[test]
fn without_sync() {
    let mut b = Bench::new();
    b.simple(
        "sp-s",
        "",
        r#"
        AddEventHandler('playerJoining', function()
            local ped = GetPlayerPed(source)
            assert(GetPlayerDriverSample(source) == nil)
            assert(GetPlayerPoseSample(source) == nil)
            print('seul', ped, DoesEntityExist(ped), GetEntityCoords(ped) == vector3(0, 0, 0), GetEntityHeading(ped),
                NetworkGetEntityOwner(ped))
        end)
        "#,
    );
    b.launch();
    let text = b.text();
    assert!(text.contains("[sp-s/server] seul\t0\tfalse\ttrue\t0"), "{text}");
    assert!(text.contains("\t-1"), "{text}");
}
