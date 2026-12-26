//! Chaque fonction de la couche rend ce que sa page annonce : le nombre de valeurs et leur type, dans un vrai état Lua, des deux côtés.

use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use super::Bench;
use crate::database::{Answer, Cell as Value, Database, Demand, Work};
use crate::http::{Http, Request, Response};
use crate::sync::{EntityKind, EntityState, EntitySync, ObjectState};

const ME: i64 = (1 << 24) + 1;
const CAR: i64 = 7;
const BOX: i64 = 9;

/// Un monde où chaque genre d'entité existe.
struct World;

impl EntitySync for World {
    fn arrival(&self, player: u32, _: u32) -> Option<Arc<[u8]>> {
        Some(Arc::from([1u8, player as u8]))
    }
    fn departure(&self, _: u32) {}
    fn messages(&self) -> Vec<(u32, Arc<[u8]>)> {
        Vec::new()
    }
    fn ped(&self, player: u32) -> Option<i64> {
        (player == 1).then_some(ME)
    }
    fn player_sample(&self, player: u32) -> Option<crate::sync::PlayerSample> {
        (player == 1).then_some(crate::sync::PlayerSample { position: [1.0, 2.0, 3.0], time_us: 8, epoch: 1, sequence: 2, instance: 0, alive: true })
    }
    fn driver_sample(&self, player: u32) -> Option<crate::sync::DriverSample> {
        (player == 1).then_some(crate::sync::DriverSample { vehicle: CAR, position: [1.0, 2.0, 3.0], time_us: 8, epoch: 1, sequence: 2, instance: 0 })
    }
    fn entity(&self, id: i64) -> Option<EntityState> {
        [ME, CAR, BOX].contains(&id).then(|| EntityState { position: [1.0, 2.0, 3.0], heading_degrees: 90.0, owner: 1, ..EntityState::default() })
    }
    fn entities(&self) -> Vec<(i64, EntityKind)> {
        vec![(ME, EntityKind::Ped), (CAR, EntityKind::Vehicle), (BOX, EntityKind::Object)]
    }
    fn create_vehicle(&self, _: u64, _: [f32; 3], _: f32) -> Option<i64> {
        Some(CAR)
    }
    fn create_ped(&self, _: u64, _: [f32; 3], _: f32, _: u32) -> Option<i64> {
        Some(ME)
    }
    fn create_object(&self, _: u64, _: [f32; 3]) -> Option<i64> {
        Some(BOX)
    }
    fn set_orphan(&self, id: i64, _: i64) -> bool {
        id == BOX
    }
    fn set_lockdown(&self, _: u32, mode: &str) -> bool {
        mode == "strict"
    }
    fn object(&self, id: i64) -> Option<ObjectState> {
        (id == BOX).then_some(ObjectState { position: [1.0, 2.0, 3.0], rotation: [0.0; 3], alpha: 255 })
    }
}

/// Une base qui répond toujours, et un site aussi.
#[derive(Default)]
struct Answers {
    rows: std::cell::RefCell<Vec<(u64, Result<Answer, String>)>>,
    pages: std::cell::RefCell<Vec<(u64, Response)>>,
}

impl Database for Answers {
    fn send(&self, id: u64, demand: Demand) -> Result<(), String> {
        let answer = match demand.work {
            Work::Query(_) => Answer::Rows { columns: vec!["money".into()], rows: vec![vec![Value::Integer(5)]] },
            Work::Execute(_) => Answer::Executed { changed: 1, inserted: Some(3) },
            Work::Transaction(_) => Answer::Done,
        };
        self.rows.borrow_mut().push((id, Ok(answer)));
        Ok(())
    }
    fn answers(&self) -> Vec<(u64, Result<Answer, String>)> {
        std::mem::take(&mut *self.rows.borrow_mut())
    }
}

impl Http for Answers {
    fn send(&self, id: u64, _: Request) -> Result<(), String> {
        self.pages.borrow_mut().push((id, Response { status: 200, body: b"ok".to_vec(), headers: vec![("a".into(), "b".into())], error: None }));
        Ok(())
    }
    fn answers(&self) -> Vec<(u64, Response)> {
        std::mem::take(&mut *self.pages.borrow_mut())
    }
}

struct Page {
    name: String,
    arguments: String,
    returns: String,
    client: bool,
    server: bool,
}

/// Le premier morceau de `text` jusqu'à la parenthèse qui ferme, et le reste.
fn closed(text: &str) -> (&str, &str) {
    let mut depth = 1;
    let end = text.char_indices().find(|&(_, c)| {
        depth += match c {
            '(' | '{' | '[' => 1,
            ')' | '}' | ']' => -1,
            _ => 0,
        };
        depth == 0
    });
    let at = end.unwrap_or_else(|| panic!("{text}")).0;
    (&text[..at], &text[at + 1..])
}

/// Coupé aux virgules qui ne sont dans aucune parenthèse.
fn split(text: &str) -> Vec<&str> {
    let (mut depth, mut from, mut parts) = (0, 0, Vec::new());
    for (i, c) in text.char_indices() {
        match c {
            '(' | '{' | '[' => depth += 1,
            ')' | '}' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(text[from..i].trim());
                from = i + 1;
            }
            _ => {}
        }
    }
    parts.push(text[from..].trim());
    parts.retain(|p| !p.is_empty());
    parts
}

fn pages() -> Vec<Page> {
    let all = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference");
    let files = |folder: std::path::PathBuf| std::fs::read_dir(folder).unwrap().map(|f| f.unwrap().path()).collect::<Vec<_>>();
    // Les natives du jeu qui répondent aussi à un script du serveur : leur page dit ce qui lui revient, un oui ou un non.
    let natives = files(all.join("natives")).into_iter().filter(|f| f.is_dir()).flat_map(files);
    let mut files: Vec<_> = files(all.join("functions")).into_iter().map(|f| (f, false)).chain(natives.map(|f| (f, true))).collect();
    files.sort();
    let page = |(f, native): (std::path::PathBuf, bool)| {
        let text = std::fs::read_to_string(&f).unwrap().replace("\r\n", "\n");
        if native && !text.contains("On the server: true when ") {
            return None;
        }
        let signature = text.split("```lua\n").nth(1)?.lines().next()?;
        let (name, rest) = signature.split_once('(')?;
        let (arguments, returns) = closed(rest);
        let notes = text.split("## Notes").nth(1).unwrap_or_default();
        Some(Page {
            name: name.trim().to_owned(),
            arguments: arguments.to_owned(),
            returns: if native { "boolean".to_owned() } else { returns.trim_start_matches(':').trim().to_owned() },
            client: !native && !notes.contains("Server only"),
            server: !notes.contains("Client only"),
        })
    };
    files.into_iter().filter_map(page).collect()
}

/// Un appel qui réussit : ce que la signature demande, sauf où il faut une valeur précise.
fn arguments(p: &Page, server: bool) -> String {
    let given = match p.name.as_str() {
        "SetRoutingBucketEntityLockdownMode" => "1, 'strict'",
        "SetGameScriptEnabled" => "'acthub', false",
        "SetGameText" => "'blip_store_gun', 'Lucky Guns'",
        "GetGamePool" => "'CPed'",
        "CreatePedPortrait" => "PlayerPedId(), 'friendly'",
        "GetClothesCatalog" => "'hats'",
        "GetModelCatalog" => "'vehicles'",
        "GetPlaceCatalog" => "'food'",
        "GetParkingSpots" => "vector3(0.0, 0.0, 5.0), 1000",
        "GetDoors" => "vector3(1700.0, 60.0, 2.0), 100",
        "IsDoorLocked" => "0x0001776E",
        "SetDoorLocked" => "0x0001776E, true",
        "SetDoorOpen" => "0x0001776E, 0.5",
        "RegisterKeyMapping" => "'nothing', 'x', 'keyboard', 'F6'",
        "GetKeyMappingKey" => "'nothing', 'keyboard'",
        "SetVoiceReach" => "'talk'",
        "json.decode" => "'[1]'",
        "msgpack.unpack" => "msgpack.pack(1)",
        "vec" | "vec3" | "vector3" => "1, 2, 3",
        "vec2" | "vector2" => "1, 2",
        "vec4" | "vector4" => "1, 2, 3, 4",
        "Macca.Await" => "promise.new():resolve(1)",
        "Macca.InvokeNative" => "'PlayerPedId', Macca.ResultAsEntity()",
        "promise.all" | "promise.first" => "{ promise.new():resolve(1) }",
        "Database.transaction" | "Sqlite.transaction" => "{ { 'UPDATE a SET b = 1' } }",
        "SetPedClothes" => "PlayerPedId(), {}",
        "SetEntityOrphanMode" => "9, 1",
        "CreateVehicle" => "'216cstreamer', 1, 1, 1",
        "CreateVehicleServerSetter" => "'216cstreamer', 'automobile', 1, 1, 1",
        "SetGpsCustomRouteRender" => "(function() StartGpsCustomRoute() AddPointToGpsCustomRoute(1, 1, 1) return true end)()",
        "SetGpsMultiRouteRender" => "(function() StartGpsMultiRoute() AddPointToGpsMultiRoute(1, 1, 1) return true end)()",
        // GlobalState ne s'écrit que sur le serveur.
        "SetStateBagValue" if !server => "'localEntity:5', 'x', 1, false",
        // Le joueur 1 sert à tous les autres appels.
        "DropPlayer" => "2, 'x'",
        "RemoveEventHandler" => "AddEventHandler('x', function() end)",
        _ => "",
    };
    if !given.is_empty() {
        return given.to_owned();
    }
    let value = |argument: &str| {
        let (name, kind) = argument.split_once(':').map_or((argument, "any"), |(n, k)| (n.trim(), k.trim()));
        let kind = kind.split('=').next().unwrap().trim().trim_end_matches('?');
        let entity = |id: i64| if server { id.to_string() } else { "PlayerPedId()".to_owned() };
        Some(match (name.trim_end_matches('?'), kind) {
            ("...", _) => return None,
            ("model", _) => "'ag_beuz_m_00'".to_owned(),
            ("resourceName", _) => "'other'".to_owned(),
            ("stateName", _) => "'global'".to_owned(),
            ("fileName", _) => "'note.txt'".to_owned(),
            ("vector", _) => "vector3(3, 4, 0)".to_owned(),
            ("vehicle", _) | (_, "Vehicle") => entity(CAR),
            ("channel" | "call", _) => "911".to_owned(),
            ("object", "Object") => entity(BOX),
            (_, "Entity" | "Ped") => entity(ME),
            (_, "vector3") => "vector3(1.0, 2.0, 3.0)".to_owned(),
            (_, "Player") => "PlayerId()".to_owned(),
            (_, "string" | "string | integer") => "'x'".to_owned(),
            // Un nom, partout où une page en promet un.
            (_, "Hash") => "'x'".to_owned(),
            // Sur le serveur, un joueur se donne par son numéro, ou par le même en texte (`GetPlayers` les rend ainsi).
            (_, "PlayerId" | "integer|string") if server => "'1'".to_owned(),
            (_, "integer" | "number" | "PlayerId" | "integer|string" | "uint32" | "Blip" | "EventHandler" | "any") => "1".to_owned(),
            (_, "boolean") => "true".to_owned(),
            (_, "function") => "function() end".to_owned(),
            _ => "{}".to_owned(),
        })
    };
    split(&p.arguments).into_iter().filter_map(value).collect::<Vec<_>>().join(", ")
}

/// Les types Lua qu'une valeur annoncée peut avoir ; rien : la page ne promet pas de type.
fn allowed(kind: &str) -> Vec<&'static str> {
    let mut l = match kind.trim_end_matches('?') {
        "any" | "..." => return Vec::new(),
        "integer" | "PlayerId" | "Entity" | "Ped" | "Vehicle" | "Object" | "Blip" | "Hash" => vec!["integer"],
        "number" => vec!["integer", "number"],
        "string" => vec!["string"],
        "boolean" => vec!["boolean"],
        // `type` dit « vector » pour un vector3, « table » pour les deux autres (le guide, § 9).
        "vector" | "vector2" | "vector3" | "vector4" => vec!["vector", "table"],
        "ResultMarker" | "EntityArgument" | "FloatArgument" => vec!["userdata", "table"],
        _ => vec!["table"],
    };
    if kind.ends_with('?') {
        l.push("nil");
    }
    l
}

const CALL: &str = r#"
local function kind(v)
    if type(v) == 'number' then return v % 1 == 0 and 'integer' or 'number' end
    return type(v)
end
function Try(name, f)
    Macca.CreateThreadNow(function()
        local r = table.pack(pcall(f))
        local said = {}
        for i = 2, r.n do said[#said + 1] = r[1] and kind(r[i]) or tostring(r[i]) end
        print('@' .. name .. '@' .. (r[1] and 'ok' or 'error') .. '@' .. table.concat(said, ' '))
    end)
end
"#;

/// Un serveur et un joueur, et une ressource à côté pour celles qui en arrêtent une.
fn bench() -> Bench {
    let mut b = Bench::new();
    let answers = Rc::new(Answers::default());
    b.http = Some(answers.clone());
    b.database = Some(answers);
    b.sync = Some(Rc::new(World));
    b.simple("essai", CALL, CALL);
    b.simple("other", "print()", "print()");
    b.write("other/note.txt", "x");
    let native = |n: &str| crate::natives::TableNatives::builtin().find(n).unwrap().id;
    b.host.returns(native("PlayerPedId"), [5, 0, 0, 0]);
    b.host.studio_at_once.store(true, std::sync::atomic::Ordering::Relaxed);
    b.host.share_entities(&[(ME, [5, 0]), (CAR, [6, 0]), (BOX, [8, 0])]);
    b.launch();
    b.rounds(2);
    b.lines();
    b
}

#[test]
fn every_function_returns_what_its_page_says() {
    let all = pages();
    assert!(all.len() > 200, "{} pages seulement : l'essai ne les lit plus", all.len());
    let mut wrong = Vec::new();
    for server in [false, true] {
        let (b, side) = (bench(), if server { "server" } else { "client" });
        let engine = if server { b.server.as_ref().unwrap().engine() } else { b.client.as_ref().unwrap().engine() };
        let mut calls = Vec::new();
        for p in all.iter().filter(|p| if server { p.server } else { p.client }) {
            let call = match p.name.split_once(':') {
                Some(("Promise", m)) => format!("promise.new():{m}({})", arguments(p, server)),
                _ => format!("{}({})", p.name, arguments(p, server)),
            };
            let code = format!("Try('{}', function() return {call} end)", p.name);
            if let Err(e) = engine.active("essai").unwrap().lua.load(&code).exec() {
                wrong.push(format!("{side} {call} : {e}"));
                continue;
            }
            calls.push((p, call));
            b.round();
        }
        for _ in 0..12 {
            b.advance(20);
        }
        let lines = b.lines();
        for (p, call) in calls {
            let mark = format!("@{}@", p.name);
            let Some((state, kinds)) = lines.iter().find_map(|l| l.split_once(&mark)?.1.split_once('@')) else {
                wrong.push(format!("{side} {call} : pas de réponse"));
                continue;
            };
            if state != "ok" {
                wrong.push(format!("{side} {call} : {kinds}"));
                continue;
            }
            let got: Vec<&str> = kinds.split_whitespace().collect();
            let promised = match p.returns.strip_prefix('(') {
                Some(r) => split(closed(r).0),
                None if p.returns == "void" => Vec::new(),
                None => split(&p.returns),
            };
            let fits = promised == ["..."]
                || got.len() <= promised.len()
                    && promised.iter().enumerate().all(|(i, k)| {
                        let l = allowed(k);
                        l.is_empty() || got.get(i).map_or(l.contains(&"nil"), |g| l.contains(g))
                    });
            if !fits {
                wrong.push(format!("{side} {call} : annoncé {}, rendu {got:?}", p.returns));
            }
        }
    }
    assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
}
