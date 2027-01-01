//! Les états attachés à un joueur et à une entité, et les numéros réseau des entités.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use super::Bench;
use crate::sync::{EntityKind, EntityState, EntitySync};

const CAR: i64 = (1 << 24) + 7;
const HIS_CAR: i64 = (1 << 24) + 8;
const NEW_CAR: i64 = 1 << 30;
const NEW_PED: i64 = 9_000_000;
const PED: i64 = 1 << 24;

/// Deux voitures : la première simulée par le joueur 1, l'autre par le joueur 2.
#[derive(Default)]
struct Cars {
    gone: RefCell<Vec<i64>>,
    /// Elle dit qui connaît chaque voiture.
    scoped: Cell<bool>,
    /// Une voiture supprimée se voit encore, jusqu'à la sortie de son conducteur.
    slow: Cell<bool>,
    witnesses: RefCell<Vec<(u32, i64, bool)>>,
    watched: RefCell<Vec<(i64, bool)>>,
    /// Les véhicules créés par les scripts : leur code, leur place, leur cap ; leur numéro suit NEW_CAR.
    made: RefCell<Vec<(u64, [f32; 3], f32)>>,
    /// Les personnages, avec l'empreinte de leur ressource ; leur numéro suit NEW_PED.
    peds: RefCell<Vec<(u64, [f32; 3], f32, u32)>>,
}

impl EntitySync for Cars {
    fn arrival(&self, _: u32, _: u32) -> Option<Arc<[u8]>> {
        None
    }

    fn departure(&self, _: u32) {}

    fn messages(&self) -> Vec<(u32, Arc<[u8]>)> {
        Vec::new()
    }

    fn ped(&self, _: u32) -> Option<i64> {
        None
    }

    fn entity(&self, id: i64) -> Option<EntityState> {
        let owner = match id {
            CAR => 1,
            HIS_CAR => 2,
            _ => return None,
        };
        let (kind, model) = (EntityKind::Vehicle, if id == CAR { crate::hash::code64(b"akane") } else { 0x1234_5678_9abc_def0 });
        (self.slow.get() || !self.gone.borrow().contains(&id)).then_some(EntityState { owner, kind, model, ..EntityState::default() })
    }

    fn entities(&self) -> Vec<(i64, EntityKind)> {
        let cars = [CAR, HIS_CAR].into_iter().filter(|id| !self.gone.borrow().contains(id)).map(|id| (id, EntityKind::Vehicle));
        std::iter::once((PED, EntityKind::Ped)).chain(cars).collect()
    }

    fn seats(&self) -> Vec<(i64, i64, i8)> {
        vec![(PED, CAR, -1)]
    }

    fn create_vehicle(&self, model: u64, position: [f32; 3], heading: f32) -> Option<i64> {
        self.made.borrow_mut().push((model, position, heading));
        Some(NEW_CAR + self.made.borrow().len() as i64)
    }

    fn create_ped(&self, model: u64, position: [f32; 3], heading: f32, resource: u32) -> Option<i64> {
        self.peds.borrow_mut().push((model, position, heading, resource));
        Some(NEW_PED + self.peds.borrow().len() as i64)
    }

    fn delete(&self, id: i64) -> bool {
        let known = [CAR, HIS_CAR].contains(&id) || (id > NEW_CAR && id <= NEW_CAR + self.made.borrow().len() as i64) || id > NEW_PED;
        let gone = !known || !self.slow.get() && self.gone.borrow().contains(&id);
        self.gone.borrow_mut().push(id);
        !gone
    }

    fn tells_witnesses(&self) -> bool {
        self.scoped.get()
    }

    fn watch(&self, id: i64, on: bool) {
        self.watched.borrow_mut().push((id, on));
    }

    fn witnesses(&self) -> Vec<(u32, i64, bool)> {
        std::mem::take(&mut *self.witnesses.borrow_mut())
    }
}

/// `Dits` : les changements vus par un gardien, dans l'ordre.
const COMMON: &str = r#"
    Dits = {}
    AddStateBagChangeHandler(nil, nil, function(bag, key, value, from, replicated)
        Dits[#Dits + 1] = ('%s %s %s %s %s'):format(bag, key, tostring(value), tostring(from), tostring(replicated))
    end)
    function Changements() local t = table.concat(Dits, ' | ') Dits = {} return t end
"#;

fn bench() -> Bench {
    let mut b = Bench::new();
    b.simple("sp-a", COMMON, COMMON);
    b
}

#[test]
fn the_state_of_a_player_reaches_everyone() {
    let mut b = bench();
    b.launch();
    b.player_second();
    b.server_side::<()>("sp-a", "Player(1).state.job = 'police' Player(1).state:set('rank', { level = 3 }, true) Player(1).state:set('secret', 1, false)");
    b.rounds(2);
    let (job, level, secret): (String, i64, Option<i64>) =
        b.client_side("sp-a", "return LocalPlayer.state.job, Player(1).state.rank.level, Player(1).state.secret");
    assert_eq!((job.as_str(), level, secret), ("police", 3, None));
    let second = b.second.as_ref().unwrap().engine().clone();
    assert_eq!(second.read_bag("player:1", "job"), Some("police".into()));
    assert_eq!(b.server_side::<i64>("sp-a", "return Player('1').state.secret"), 1);
    assert_eq!(b.server_side::<String>("sp-a", "return table.concat(GetStateBagKeys('player:1'), ' ')"), "job rank secret");
    // Les autres états n'y sont pas, ni celui du joueur 10 dans celui du joueur 1.
    assert!(!b.client_side::<bool>("sp-a", "return StateBagHasKey('player:10', 'job') or GlobalState.job ~= nil"));
}

#[test]
fn a_player_writes_for_everyone_only_its_own_state() {
    let mut b = bench();
    b.launch();
    b.player_second();
    // Sans le troisième argument, mon jeu seulement.
    b.client_side::<()>("sp-a", "LocalPlayer.state.hat = 'red' LocalPlayer.state:set('mood', 'happy', true) Player(2).state:set('mood', 'sad', true)");
    b.rounds(2);
    let (hat, mood, other): (Option<String>, Option<String>, Option<String>) =
        b.server_side("sp-a", "return Player(1).state.hat, Player(1).state.mood, Player(2).state.mood");
    assert_eq!((hat, mood.as_deref(), other), (None, Some("happy"), None));
    assert_eq!(b.client_side::<String>("sp-a", "return LocalPlayer.state.hat"), "red");
    assert!(b.text().contains("state written by player 1 rejected: 'player:2' belongs to someone else"));
    // Le serveur peut tout garder pour lui.
    b.server_side::<()>("sp-a", "SetConvar('scripting_clientStateWrites', '0')");
    b.client_side::<()>("sp-a", "LocalPlayer.state:set('mood', 'angry', true)");
    b.rounds(2);
    assert_eq!(b.server_side::<String>("sp-a", "return Player(1).state.mood"), "happy");
}

/// Ce qu'un joueur pose pour tous sur un état est borné en tout : chaque nouveau venu le reçoit. Les valeurs du serveur n'y comptent pas, et une valeur retirée rend sa place.
#[test]
fn what_a_player_writes_on_a_state_has_a_total() {
    let mut b = bench();
    b.launch();
    b.server_side::<()>("sp-a", "Player(1).state.table = ('s'):rep(100000)");
    b.client_side::<()>("sp-a", "for _, k in ipairs({ 'a', 'b', 'c' }) do LocalPlayer.state:set(k, k:rep(60000), true) end");
    b.rounds(2);
    let held = "local t = {} for _, k in ipairs({ 'a', 'b', 'c' }) do t[#t + 1] = #(Player(1).state[k] or '') end return table.concat(t, ' ')";
    assert_eq!(b.server_side::<String>("sp-a", held), "60000 60000 0");
    // Dit une fois, avec le nom de la clé, même s'il recommence.
    b.client_side::<()>("sp-a", "LocalPlayer.state:set('c', ('d'):rep(60000), true)");
    b.rounds(2);
    let told = b.text();
    assert_eq!(told.matches("'c' is not written on 'player:1', what players write on one state holds 131072 bytes at most (scripting_playerStateBytes)").count(), 1, "{told}");
    b.client_side::<()>("sp-a", "LocalPlayer.state:set('a', nil, true) LocalPlayer.state:set('c', ('c'):rep(60000), true)");
    b.rounds(2);
    assert_eq!(b.server_side::<String>("sp-a", held), "0 60000 60000");
}

#[test]
fn quick_writes_never_come_back_to_an_older_value() {
    let mut b = bench();
    b.launch();
    b.client_side::<()>("sp-a", "for i = 1, 5 do LocalPlayer.state:set('count', i, true) end Changements()");
    b.rounds(3);
    assert_eq!(b.client_side::<(i64, String)>("sp-a", "return LocalPlayer.state.count, Changements()"), (5, String::new()));
    assert_eq!(b.server_side::<i64>("sp-a", "return Player(1).state.count"), 5);
    // Une écriture du serveur l'emporte ensuite.
    b.server_side::<()>("sp-a", "Player(1).state.count = 9");
    b.rounds(2);
    assert_eq!(b.client_side::<(i64, String)>("sp-a", "return LocalPlayer.state.count, Changements()"), (9, "player:1 count 9 0 true".to_owned()));
}

#[test]
fn watchers_hear_changes_they_asked_for() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        "",
        r#"
        local function say(tag) return function(bag, key, value, from) print(tag, bag, key, value, from, Player(1).state[key]) end end
        AddStateBagChangeHandler('job', nil, say('job'))
        AddStateBagChangeHandler('', 'player:', say('players'))
        local once once = AddStateBagChangeHandler(nil, 'player:1', function() print('once') RemoveStateBagChangeHandler(once) end)
        AddStateBagChangeHandler(nil, 'global', say('global'))
        "#,
    );
    b.launch();
    b.lines();
    b.server_side::<()>("sp-a", "Player(1).state.job = 'cook'");
    // L'ancienne valeur se lit encore pendant l'appel.
    assert_eq!(b.lines(), ["[sp-a/server] job\tplayer:1\tjob\tcook\t0\tnil", "[sp-a/server] players\tplayer:1\tjob\tcook\t0\tnil", "[sp-a/server] once"]);
    // La même valeur n'est pas un changement.
    b.server_side::<()>("sp-a", "Player(1).state.job = 'cook' GlobalState.weather = 'rain'");
    assert_eq!(b.lines(), ["[sp-a/server] global\tglobal\tweather\train\t0\tnil"]);
    b.server_side::<()>("sp-a", "Player(1).state.job = nil");
    assert_eq!(b.lines(), ["[sp-a/server] job\tplayer:1\tjob\tnil\t0\tcook", "[sp-a/server] players\tplayer:1\tjob\tnil\t0\tcook"]);
}

#[test]
fn an_entity_has_the_same_number_everywhere() {
    let mut b = bench();
    let cars = Rc::new(Cars::default());
    b.sync = Some(cars.clone());
    b.host.share_entities(&[(CAR, [0xca, 1]), (HIS_CAR, [0xcb, 1])]);
    b.launch();
    let (car, back, none): (i64, i64, i64) = b.client_side(
        "sp-a",
        &format!("Car = NetworkGetEntityFromNetworkId({CAR}) return Car, VehToNet(Car), NetworkGetEntityFromNetworkId(12)"),
    );
    assert!(car != 0 && back == CAR && none == 0, "{car} {back} {none}");
    // La mienne pour tous, celle d'un autre non.
    b.client_side::<()>("sp-a", &format!("Entity(Car).state:set('fuel', 40, true) Entity(NetToVeh({HIS_CAR})).state:set('fuel', 1, true)"));
    b.rounds(2);
    let (mine, his): (Option<i64>, Option<i64>) = b.server_side("sp-a", &format!("return Entity({CAR}).state.fuel, Entity({HIS_CAR}).state.fuel"));
    assert_eq!((mine, his), (Some(40), None));
    b.server_side::<()>("sp-a", &format!("Entity(NetworkGetEntityFromNetworkId({CAR})).state.plate = 'MACCA'"));
    b.rounds(2);
    assert_eq!(b.client_side::<String>("sp-a", "return Entity(Car).state.plate"), "MACCA");
    assert_eq!(b.client_side::<i64>("sp-a", &format!("return GetEntityFromStateBagName('entity:{CAR}')")), car);
    // Une entité à moi seul garde son état ici.
    b.host.share_entities(&[]);
    b.client_side::<()>("sp-a", "Entity(Car).state:set('note', 'x', true)");
    b.rounds(1);
    assert_eq!(b.server_side::<Option<String>>("sp-a", &format!("return Entity({CAR}).state.note")), None);
}

#[test]
fn a_state_leaves_with_its_player_or_its_entity() {
    let mut b = bench();
    let cars = Rc::new(Cars::default());
    b.sync = Some(cars.clone());
    b.launch();
    b.player_second();
    b.server_side::<()>("sp-a", &format!("Entity({CAR}).state.fuel = 10 Player(2).state.job = 'cook' Player(1).state.job = 'police'"));
    b.rounds(2);
    let client = b.client.as_ref().unwrap().engine().clone();
    assert!(client.read_bag("player:2", "job").is_some());
    b.server_side::<()>("sp-a", "DropPlayer(2, 'essai')");
    b.rounds(2);
    assert_eq!((client.read_bag("player:2", "job"), client.read_bag("player:1", "job")), (None, Some("police".into())));
    cars.gone.borrow_mut().push(CAR);
    for _ in 0..3 {
        b.advance(5_001);
        b.rounds(2);
    }
    assert_eq!(client.read_bag(&format!("entity:{CAR}"), "fuel"), None);
    assert_eq!(b.server_side::<i64>("sp-a", &format!("return #GetStateBagKeys('entity:{CAR}')")), 0);
}

#[test]
fn a_late_player_receives_only_what_is_for_everyone() {
    let mut b = bench();
    b.launch();
    b.server_side::<()>("sp-a", "Player(1).state.job = 'police' Player(1).state:set('secret', 1, false)");
    b.player_second();
    b.rounds(2);
    let second = b.second.as_ref().unwrap().engine().clone();
    assert_eq!((second.read_bag("player:1", "job"), second.read_bag("player:1", "secret")), (Some("police".into()), None));
}

#[test]
fn the_server_reads_its_entities_like_the_client() {
    let mut b = bench();
    let cars = Rc::new(Cars::default());
    b.sync = Some(cars.clone());
    b.launch();
    let read = |code: &str| b.server_side::<String>("sp-a", code);
    assert_eq!(read("return table.concat(GetAllVehicles(), ' ') .. ' / ' .. table.concat(GetAllPeds(), ' ') .. ' / ' .. #GetGamePool('CVehicle')"), format!("{CAR} {HIS_CAR} / {PED} / 2"));
    let code = format!("local c, h = {CAR}, {HIS_CAR} return ('%s %s %d %d'):format(tostring(GetEntityModel(c) == GetHashKey('akane')), GetEntityModel(h), GetEntityType(c), GetEntityType(5))");
    assert_eq!(read(&code), "true 0x123456789abcdef0 2 0");
    let code = format!("return ('%.0f %.0f %.0f %.0f'):format(GetVehiclePedIsUsing({PED}), GetPedInVehicleSeat({CAR}, -1), GetPedInVehicleSeat({CAR}, 0), GetVehiclePedIsUsing({CAR}))");
    assert_eq!(read(&code), format!("{CAR} {PED} 0 0"));
    cars.gone.borrow_mut().push(HIS_CAR);
    assert_eq!(read("return #GetAllVehicles() .. ' ' .. GetEntityModel(1)"), "1 0");
}

/// Le serveur dit l'état d'une voiture à ceux qui la connaissent, quand ils la découvrent, et le leur retire quand ils la quittent.
#[test]
fn the_state_of_an_entity_goes_only_to_those_who_know_it() {
    let mut b = bench();
    let cars = Rc::new(Cars::default());
    cars.scoped.set(true);
    b.sync = Some(cars.clone());
    b.launch();
    b.player_second();
    let (first, second) = (b.client.as_ref().unwrap().engine().clone(), b.second.as_ref().unwrap().engine().clone());
    let bag = format!("entity:{CAR}");
    let fuel = |e: &crate::engine::Engine| e.read_bag(&bag, "fuel");
    b.server_side::<()>("sp-a", &format!("Entity({CAR}).state.fuel = 40 Entity({CAR}).state:set('secret', 1, false)"));
    b.rounds(2);
    assert_eq!((fuel(&first), fuel(&second), cars.watched.borrow().clone()), (None, None, vec![(CAR, true)]), "personne ne la connaît encore");
    // Deux fois la même nouvelle : un seul envoi.
    cars.witnesses.borrow_mut().extend([(1, CAR, true), (1, CAR, true), (2, CAR, false)]);
    b.rounds(2);
    assert_eq!((fuel(&first), fuel(&second)), (Some(40i64.into()), None));
    assert_eq!(first.read_bag(&bag, "secret"), None);
    b.server_side::<()>("sp-a", &format!("Entity({CAR}).state.fuel = 39"));
    b.rounds(2);
    assert_eq!((fuel(&first), fuel(&second)), (Some(39i64.into()), None));
    cars.witnesses.borrow_mut().extend([(1, CAR, false), (2, CAR, true)]);
    b.rounds(2);
    assert_eq!((fuel(&first), fuel(&second)), (None, Some(39i64.into())));
    // Disparue : retirée chez ceux qui l'avaient, et plus suivie.
    cars.gone.borrow_mut().push(CAR);
    for _ in 0..3 {
        b.advance(5_001);
        b.rounds(2);
    }
    assert_eq!((fuel(&second), cars.watched.borrow().last().copied()), (None, Some((CAR, false))));
}

/// Le serveur crée un véhicule, le supprime, et une ressource arrêtée emporte les siens ; celui qu'un joueur simule se supprime aussi chez lui.
#[test]
fn the_server_creates_and_deletes_vehicles() {
    let mut b = bench();
    let cars = Rc::new(Cars::default());
    b.sync = Some(cars.clone());
    b.launch();
    let made = "return CreateVehicle('akane', 1.0, 2.0, 3.0, 90.0, true, true), CreateVehicleServerSetter(GetHashKey('akane'), 'automobile', vector3(4, 5, 6), 10.0)";
    assert_eq!(b.server_side::<(i64, i64)>("sp-a", made), (NEW_CAR + 1, NEW_CAR + 2));
    let akane = crate::hash::code64(b"akane");
    assert_eq!(*cars.made.borrow(), [(akane, [1.0, 2.0, 3.0], 90.0), (akane, [4.0, 5.0, 6.0], 10.0)]);
    for wrong in ["CreateVehicle('pas_un_modele', 0, 0, 0, 0)", "CreateVehicle('akane', 0, 0)", "CreateVehicle('akane', 0/0, 0, 0, 0)"] {
        assert!(!b.server_side::<bool>("sp-a", &format!("return (pcall(function() return {wrong} end))")), "{wrong}");
    }
    assert_eq!(b.server_side::<(bool, bool)>("sp-a", &format!("return DeleteEntity({}), DeleteEntity(77)", NEW_CAR + 1)), (true, false));
    assert!(b.host.deleted.lock().unwrap().is_empty(), "à personne : rien à supprimer chez un joueur");
    cars.slow.set(true);
    assert_eq!(b.server_side::<(bool, bool)>("sp-a", &format!("return DeleteVehicle({CAR}), DeleteVehicle({CAR})")), (true, false), "une seule fois");
    cars.slow.set(false);
    b.rounds(2);
    assert_eq!(*b.host.deleted.lock().unwrap(), [CAR]);
    b.server.as_ref().unwrap().engine().stop("sp-a");
    assert_eq!(*cars.gone.borrow(), [NEW_CAR + 1, 77, CAR, NEW_CAR + 2], "le premier n'est pas retiré deux fois");
}

/// Un véhicule qu'une ressource ajoute se crée au serveur dès ses premiers scripts ; d'une liste fausse, aucun.
#[test]
fn the_server_creates_a_vehicle_of_a_resource() {
    let mut b = bench();
    let list = |like: &str| format!(r#"{{"format":1,"vehicles":{{"macca_akane_{like}":{{"like":"{like}"}}}}}}"#);
    b.write("sp-a/stream/garage/vehicles.json", &list("akane"));
    b.simple("sp-b", "", "print('sp-b')");
    b.write("sp-b/stream/vehicles.json", &list("dump").replace("like\":\"", "likes\":\""));
    let cars = Rc::new(Cars::default());
    b.sync = Some(cars.clone());
    b.launch();
    assert_eq!(b.server_side::<i64>("sp-a", "return CreateVehicle('macca_akane_akane', 1.0, 2.0, 3.0, 90.0, true, true)"), NEW_CAR + 1);
    assert_eq!(cars.made.borrow()[0].0, crate::hash::code64(b"macca_akane_akane"));
    assert!(!b.server_side::<bool>("sp-a", "return (pcall(function() return CreateVehicle('macca_akane_dump', 1.0, 2.0, 3.0, 90.0) end))"));
    // Son modèle se dit comme celui du jeu : par l'empreinte de son nom.
    assert_eq!(crate::models::hash_of(crate::hash::code64(b"macca_akane_akane")), Some(crate::hash::joaat(b"macca_akane_akane")));
}

/// Un personnage du serveur : son genre en premier, comme dans les autres scripts, puis le modèle, la place et le cap ; il part avec sa ressource.
#[test]
fn the_server_creates_a_character() {
    let mut b = bench();
    let world = Rc::new(Cars::default());
    b.sync = Some(world.clone());
    b.launch();
    let made = "return CreatePed(4, 'ag_beuz_m_00', 1.0, 2.0, 3.0, 90.0, true, true), CreatePed(0, GetHashKey('ag_beuz_m_00'), vector3(4, 5, 6))";
    assert_eq!(b.server_side::<(i64, i64)>("sp-a", made), (NEW_PED + 1, NEW_PED + 2));
    let (guard, mine) = (crate::hash::code64(b"ag_beuz_m_00"), crate::hash::joaat(b"sp-a"));
    assert_eq!(*world.peds.borrow(), [(guard, [1.0, 2.0, 3.0], 90.0, mine), (guard, [4.0, 5.0, 6.0], 0.0, mine)]);
    for (wrong, said) in [("CreatePed('ag_beuz_m_00', 1, 2, 3)", "argument 1 (pedType)"), ("CreatePed(4, {}, 1, 2, 3)", "argument 2 (model)"), ("CreatePed(4, 'akane', 0, 0, 0)", "this model is not a character"), ("CreatePed(4, 'ag_beuz_m_00', 0, 0)", "argument 5: a number is expected")] {
        let (ok, e): (bool, String) = b.server_side("sp-a", &format!("return pcall(function() return {wrong} end)"));
        assert!(!ok && e.contains(said), "{wrong} : {e}");
    }
    b.server.as_ref().unwrap().engine().stop("sp-a");
    assert_eq!(*world.gone.borrow(), [NEW_PED + 1, NEW_PED + 2]);
}

/// Une native du serveur sur l'entité d'un joueur se fait dans son jeu, avec les mêmes valeurs ; sans personne pour la simuler, rien.
#[test]
fn the_server_calls_a_native_where_the_entity_is_simulated() {
    const HERE: [u64; 2] = [0xc0de, 7];
    let mut b = bench();
    b.sync = Some(Rc::new(Cars::default()));
    b.host.share_entities(&[(CAR, HERE)]);
    b.launch();
    b.rounds(2);
    b.host.calls();
    let code = format!("return FreezeEntityPosition({CAR}, true), SetEntityCoords({CAR}, 1.5, 2.0, 3.0), SetEntityHeading({HIS_CAR}, 0.5), SetEntityHeading(77, 0.5)");
    let sent: (bool, bool, bool, bool) = b.server_side("sp-a", &code);
    assert_eq!(sent, (true, true, true, false), "le joueur 2 n'est pas là, la demande part quand même");
    b.rounds(2);
    let calls = b.host.calls();
    let of = |name: &str| calls.iter().find(|c| c.id == crate::natives::TableNatives::builtin().find(name).unwrap().id).unwrap_or_else(|| panic!("{name} : {calls:?}"));
    assert_eq!(of("FreezeEntityPosition").arguments[..3], [HERE[0], HERE[1], 1]);
    let place = u64::from(1.5f32.to_bits()) | u64::from(2.0f32.to_bits()) << 32;
    assert_eq!(of("SetEntityCoords").arguments[..4], [HERE[0], HERE[1], place, 3.0f32.to_bits().into()]);
    for wrong in [format!("SetEntityHeading({CAR}, 'nord')"), format!("SetEntityCoords({CAR}, 1.0)"), "FreezeEntityPosition()".to_owned()] {
        assert!(!b.server_side::<bool>("sp-a", &format!("return (pcall(function() return {wrong} end))")), "{wrong}");
    }
}

/// La plaque choisie par le serveur arrive sur la copie de chaque joueur, une fois ; et à nouveau quand la copie renaît.
#[test]
fn a_plate_set_by_the_server_reaches_the_copy_of_the_vehicle() {
    let mut b = bench();
    b.sync = Some(Rc::new(Cars::default()));
    b.launch();
    let plates = |b: &Bench| std::mem::take(&mut *b.host.screen.lock().unwrap());
    assert!(b.server_side::<bool>("sp-a", &format!("return SetVehicleNumberPlateText({CAR}, ' macca 1')")));
    assert!(!b.server_side::<bool>("sp-a", &format!("return SetVehicleNumberPlateText({CAR}, 'BEAUCOUP TROP')")));
    b.rounds(2);
    b.advance(600);
    assert!(plates(&b).is_empty(), "la voiture n'est pas encore là");
    b.host.share_entities(&[(CAR, [0xca, 1])]);
    for _ in 0..3 {
        b.advance(600);
    }
    assert_eq!(plates(&b), ["plaque ca : MACCA 1"]);
    b.host.share_entities(&[(CAR, [0xcc, 2])]);
    b.advance(600);
    assert_eq!(plates(&b), ["plaque cc : MACCA 1"]);
    assert_eq!(b.server_side::<String>("sp-a", &format!("return GetVehicleNumberPlateText({CAR})")), "MACCA 1");
}
