//! L'état Lua d'une ressource et ses primitives, en bac à sable : ni `io`, ni `package`, ni `debug`, ni `dofile`, ni
//! code compilé, et de `os` seulement l'heure. Une primitive qui refuse rend `(false, message)`, dont le prélude fait
//! une erreur Lua en texte ; toutes tiennent le moteur et la ressource par des références faibles.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use mlua::{Function, IntoLua, Lua, MultiValue, StdLib, Table, Value, VmState};

use super::doors::Wish;
use super::fast::Own;
use super::{Side, State, Player, Engine, What, Response, Resource, Source, error_message};
use crate::sync::EntityKind;
use crate::manifest::{Manifest, path_on};
use crate::natives::{Call, EntityReference, Guard, MARKS, MarkFloat, Said, mark};
use crate::resmon::Measure;
use crate::transport::Target;
use crate::value::{Functions, Tools, ScriptValue, from_lua, to_lua};

const PRELUDE: &str = include_str!("prelude.lua");

/// Le prélude, compilé une seule fois par processus depuis `prelude.lua`, par le Luau de ce processus : jamais un code
/// venu d'ailleurs. Chaque état le charge sans le compilateur natif, trop coûteux à chaque démarrage de ressource.
pub(super) fn prelude_compile() -> Result<&'static [u8], String> {
    static COMPILE: std::sync::OnceLock<Result<Vec<u8>, String>> = std::sync::OnceLock::new();
    compiled(&COMPILE, "prelude", PRELUDE)
}

pub(super) fn compiled(once: &'static std::sync::OnceLock<Result<Vec<u8>, String>>, name: &str, text: &str) -> Result<&'static [u8], String> {
    once.get_or_init(|| mlua::chunk::Compiler::new().compile(text).map_err(|e| format!("{name}: {}", error_message(&e)))).as_deref().map_err(Clone::clone)
}

/// Un fichier lu ou écrit par une ressource, au plus.
const MAX_FILE: u64 = 64 << 20;

const A_WEAPON: &str = "argument 1 (weapon): the name or the hash of a weapon is expected";

/// La marque d'un fil qui attend un résultat (un pointeur à nous, que Lua rend tel quel).
pub(super) fn wait_mark() -> Value {
    mark(MARKS.len())
}

pub(super) type Returned = Result<Vec<Value>, String>;

/// Rien à rendre : autant de `nil` que la fiche promet de valeurs. Un script JavaScript reçoit ainsi toujours une liste (`const [at, when] = …`).
fn no_answer(values: usize) -> Vec<Value> {
    vec![Value::Nil; values]
}

pub(super) fn name_kind(v: Option<&Value>) -> &'static str {
    v.map_or("no value", Value::type_name)
}

/// L'argument de rang `i` (à partir de 0), un texte ; un nombre est accepté et écrit.
pub(super) fn text(a: &[Value], i: usize, what: &str) -> Result<String, String> {
    match a.get(i) {
        Some(Value::String(s)) => Ok(s.to_string_lossy()),
        Some(Value::Integer(n)) => Ok(n.to_string()),
        Some(Value::Number(n)) => Ok(n.to_string()),
        other => Err(format!("argument {} ({what}): a string is expected, got {}", i + 1, name_kind(other))),
    }
}

pub(super) fn integer_of(v: Option<&Value>) -> Option<i64> {
    match v? {
        Value::Integer(n) => Some(*n),
        Value::Number(n) if n.fract() == 0.0 && n.abs() < 9.0e15 => Some(*n as i64),
        Value::String(s) => s.to_str().ok()?.trim().parse().ok(),
        _ => None,
    }
}

/// L'argument de rang `i`, un entier ; un texte qui s'écrit comme un entier est accepté (un numéro de joueur est
/// souvent un texte).
pub(super) fn integer(a: &[Value], i: usize, what: &str) -> Result<i64, String> {
    integer_of(a.get(i))
        .ok_or_else(|| format!("argument {} ({what}): an integer is expected, got {}", i + 1, name_kind(a.get(i))))
}

fn string(lua: &Lua, t: &str) -> Result<Value, String> {
    lua.create_string(t).map(Value::String).map_err(|e| error_message(&e))
}

fn lua_error(e: mlua::Error) -> String {
    error_message(&e)
}

/// Le moteur et la ressource d'une primitive, s'ils sont encore là.
#[derive(Clone)]
pub(super) struct Links {
    engine: Weak<Engine>,
    resource: Weak<Resource>,
}

impl Links {
    fn alive(&self) -> Result<(Rc<Engine>, Rc<Resource>), String> {
        match (self.engine.upgrade(), self.resource.upgrade()) {
            (Some(m), Some(r)) => Ok((m, r)),
            _ => Err("the resource is stopping".to_owned()),
        }
    }

    /// Une primitive à compte rendu : `(true, values…)` ou `(false, message)`.
    pub(super) fn report(
        &self,
        lua: &Lua,
        f: impl Fn(&Lua, &Rc<Engine>, &Rc<Resource>, Vec<Value>) -> Returned + 'static,
    ) -> mlua::Result<Function> {
        let links = self.clone();
        lua.create_function(move |lua, arguments: MultiValue| {
            let returned = links.alive().and_then(|(m, r)| f(lua, &m, &r, arguments.into_vec()));
            Ok(MultiValue::from_vec(match returned {
                Ok(mut values) => {
                    values.insert(0, Value::Boolean(true));
                    values
                }
                Err(message) => vec![Value::Boolean(false), Value::String(lua.create_string(&message)?)],
            }))
        })
    }

    /// Une primitive qui ne refuse rien : ses arguments sont déjà vérifiés par le prélude. Sans la ressource (elle
    /// s'arrête), elle ne fait rien.
    fn direct<A, R>(
        &self,
        lua: &Lua,
        f: impl Fn(&Lua, &Rc<Engine>, &Rc<Resource>, A) -> mlua::Result<R> + 'static,
    ) -> mlua::Result<Function>
    where
        A: mlua::FromLuaMulti,
        R: mlua::IntoLuaMulti + Default,
    {
        let links = self.clone();
        lua.create_function(move |lua, arguments: A| match links.alive() {
            Ok((m, r)) => f(lua, &m, &r, arguments),
            Err(_) => Ok(R::default()),
        })
    }
}

/// La réponse d'un appel chez une autre ressource, dans la forme que le prélude attend : 0 et les valeurs, 1 et le
/// jeton d'attente, 2 et le message d'erreur.
fn return_response(lua: &Lua, engine: &Rc<Engine>, res: &Rc<Resource>, response: Response) -> mlua::Result<MultiValue> {
    let values = match response {
        Response::Finished(values) => match engine.place_all(res, &values) {
            Ok(mut v) => {
                v.insert(0, Value::Integer(0));
                v
            }
            Err(e) => vec![Value::Integer(2), Value::String(lua.create_string(error_message(&e))?)],
        },
        Response::Wait(token) => vec![Value::Integer(1), Value::Integer(token as i64)],
        Response::Error(message) => vec![Value::Integer(2), Value::String(lua.create_string(&message)?)],
    };
    engine.sweep_references();
    Ok(MultiValue::from_vec(values))
}

/// La taille du plus gros script de la ressource de ce côté, à sa dernière lecture, sinon dans la source (`None` :
/// inconnue). Un fichier qui a beaucoup grossi depuis peut rester interprété jusqu'au redémarrage suivant.
fn script_biggest(engine: &Engine, manifest: &Manifest) -> Option<u64> {
    let scripts = match engine.side {
        Side::Client => &manifest.scripts_client,
        Side::Server => &manifest.server_scripts,
    };
    let source = &engine.catalog().source;
    let read = engine.read_sizes.borrow();
    let scripts = manifest.shared_scripts.iter().chain(scripts);
    let mut sizes = scripts.map(|s| read.get(&s.path).copied().or_else(|| source.script_size(s)));
    sizes.try_fold(0, |m, t| Some(t?.max(m)))
}

/// Crée l'état Lua d'une ressource et y pose le prélude. Les scripts ne sont pas encore chargés.
pub(super) fn open(engine: &Rc<Engine>, manifest: &Arc<Manifest>) -> Result<Rc<Resource>, String> {
    // (Luau : `vector` pour les vecteurs natifs, `bit32` pour les opérations bit à bit, `buffer` pour les octets.)
    let libraries = StdLib::COROUTINE
        | StdLib::TABLE
        | StdLib::STRING
        | StdLib::UTF8
        | StdLib::MATH
        | StdLib::OS
        | StdLib::BIT
        | StdLib::BUFFER
        | StdLib::VECTOR;
    // Les blocs du code natif à la taille du plus gros de ses scripts (`luau.rs`).
    let lua = super::luau::state_new(libraries, script_biggest(engine, manifest)).map_err(lua_error)?;
    super::format::install(&lua).map_err(lua_error)?;
    if engine.settings.memory_max != 0 {
        lua.set_memory_limit(engine.settings.memory_max).map_err(lua_error)?;
    }
    let server = engine.side == Side::Server;
    let res = Rc::new(Resource {
        name: Rc::from(manifest.name.as_str()),
        number: engine.number() as u32,
        manifest: manifest.clone(),
        state: Cell::new(State::Startup),
        label: if server { format!("[{}/server]", manifest.name) } else { format!("[{}]", manifest.name) },
        lua,
        js: OnceCell::new(),
        tools: OnceCell::new(),
        threads: RefCell::new(Vec::new()),
        buffers: RefCell::new((Vec::new(), Vec::new())),
        wake_next: Cell::new(u64::MAX),
        parked: RefCell::new(HashMap::new()),
        handlers: RefCell::new(HashMap::new()),
        exports: RefCell::new(HashMap::new()),
        deadline: Rc::new(Cell::new(u64::MAX)),
        outage: Rc::new(RefCell::new(None)),
        late: Rc::default(),
        micros_tick: Cell::new(0),
        longest: RefCell::default(),
        measure: RefCell::new(Measure::default()),
        budget_alert: Cell::new((0, 0)),
        errors: RefCell::default(),
        old_names_told: RefCell::default(),
        missing: RefCell::default(),
        hints: RefCell::default(),
        names_seen: RefCell::default(),
        tracked: OnceCell::new(),
        broken: Cell::new(false),
    });
    let lua = &res.lua;
    if let Some(watch) = &engine.watch {
        let (clock, deadline, guard) = (engine.clock.clone(), res.deadline.clone(), engine.guard);
        let step = super::watch::step(guard);
        let (outage, late) = (res.outage.clone(), res.late.clone());
        let same_it: Rc<OnceCell<mlua::InterruptHandle>> = Rc::new(OnceCell::new());
        let rearm = same_it.clone();
        // La coupure de Luau, armée par le fil de surveillance quand l'échéance du script est passée
        // (`watch.rs`) : désarmée, elle ne coûte rien.
        let handle = lua.set_interrupt_oneshot(move |lua| {
            // (Une horloge de la garde, dans les essais : le temps du script avance d'un pas à chaque demande.)
            if clock.guard_follows() {
                clock.advance(step);
            }
            let Some(cut) = late.verdict(&clock, deadline.get(), guard) else { return Ok(VmState::Continue) };
            // Le script est coupé en lui retirant la main, ce qu'un `pcall` ne rattrape pas. Là où c'est impossible (le
            // corps d'un fichier, une fonction de la bibliothèque comme `table.sort`), une demande sur quatre est une
            // erreur ordinaire, qui passe partout.
            let mut outage = outage.borrow_mut();
            let (message, requests) = outage.get_or_insert_with(|| {
                // Coupé dans notre partie (`prelude.lua`, un export) : la ligne du script est au-dessus.
                let or = super::names::line(lua);
                (format!("{or}{}", cut.told(guard, "Wait")), 0)
            });
            *requests += 1;
            // Une seconde garde passée, chaque point d'arrêt est une erreur jusqu'au retour au moteur : une coroutine
            // reprise ou un `pcall` ne rattrapent plus la coupure. Jusque-là, un script coupé peut finir ce qu'il fait.
            if late.clings(&clock, guard) {
                if let Some(p) = rearm.get() {
                    p.arm();
                }
                return Err(mlua::Error::RuntimeError(message.clone()));
            }
            if requests.is_multiple_of(4) {
                return Err(mlua::Error::RuntimeError(message.clone()));
            }
            Ok(VmState::Yield)
        });
        let _ = same_it.set(handle.clone());
        watch.register(res.number, handle);
    }
    let links = Links { engine: Rc::downgrade(engine), resource: Rc::downgrade(&res) };
    let m = primitives(lua, &links, engine, &res).map_err(lua_error)?;
    // Le prélude préparé une fois (`prelude_compile`), sans le compilateur natif ; les scripts ensuite, avec.
    lua.enable_jit(false);
    let returned = lua
        .load(prelude_compile()?)
        .set_name("=prelude")
        .set_mode(mlua::chunk::ChunkMode::Binary)
        .call::<Table>(m);
    lua.enable_jit(true);
    let returned = returned.map_err(lua_error)?;
    let vectors: Table = returned.get("vectors").map_err(lua_error)?;
    let vector_3: Table = vectors.get(3).map_err(lua_error)?;
    // La table de genre du vecteur natif (#v, v.xy, l'écriture), pour tout l'état.
    lua.set_type_metatable::<mlua::Vector>(Some(vector_3.clone()));
    // Les gardiens des références de fonction (Luau n'a pas de `__gc` sur les tables) : une table à clés faibles,
    // référence → gardien ; quand le script lâche la référence, le gardien part avec elle et la libère.
    let keepers = lua.create_table().map_err(lua_error)?;
    let weak = lua.create_table().map_err(lua_error)?;
    weak.raw_set("__mode", "k").map_err(lua_error)?;
    keepers.set_metatable(Some(weak)).map_err(lua_error)?;
    let weak_engine = Rc::downgrade(engine);
    let tools = Tools {
        vectors: [vectors.get(2).map_err(lua_error)?, vector_3, vectors.get(4).map_err(lua_error)?],
        reference: returned.get("reference").map_err(lua_error)?,
        keepers,
        free: Rc::new(move |number| {
            if let Some(m) = weak_engine.upgrade() {
                m.free_reference_at_collection(number);
            }
        }),
        source_locale: lua.create_string("").map_err(lua_error)?,
    };
    let _ = res.tools.set(tools);
    // Sans le bac à sable de Luau (`sandbox`) : il fige au chargement les chemins `Global.field`, et une table globale qui change ensuite
    // (`GlobalState`, une `Config`) serait lue périmée. Les bibliothèques restent modifiables : bien des scripts y ajoutent
    // leurs fonctions (`function math.round`), et chaque ressource a les siennes.
    if let Some(strings) = lua.type_metatable::<mlua::LuaString>() {
        strings.set_readonly(true);
    }
    if let Some(vectors) = lua.type_metatable::<mlua::Vector>() {
        vectors.set_readonly(true);
    }
    if let Some(o) = res.tools.get() {
        for t in &o.vectors {
            t.set_readonly(true);
        }
        o.reference.set_readonly(true);
    }
    let tracked = super::cleanup::Tracked::open(lua, res.number, engine.settings.memory_max);
    engine.pilot.observer(&tracked, engine.tick_number.get(), lua.used_memory());
    let _ = res.tracked.set(tracked);
    Ok(res)
}

/// La table des primitives donnée au prélude.
fn primitives(lua: &Lua, links: &Links, engine: &Rc<Engine>, res: &Rc<Resource>) -> mlua::Result<Table> {
    let server = engine.side == Side::Server;
    let m = lua.create_table()?;
    m.set("server", server)?;
    m.set("waiting", wait_mark())?;

    m.set(
        "write",
        links.direct(lua, |_, m, r, text: mlua::LuaString| {
            m.write(r, &text.to_string_lossy());
            Ok(())
        })?,
    )?;

    // Les fils.
    m.set("create_thread", links.direct(lua, |_, m, r, f: Function| m.create_thread(r, f, What::ScriptThread, 0).map(|n| n as i64))?)?;
    m.set(
        "timer",
        links.direct(lua, |_, m, r, (ms, f): (f64, Function)| {
            let micros = if ms > 0.0 { (ms * 1000.0) as u64 } else { 0 };
            m.create_thread(r, f, What::Timer, micros).map(|n| n as i64)
        })?,
    )?;
    m.set(
        "cancel_thread",
        links.direct(lua, |_, m, r, number: Value| {
            Ok(integer_of(Some(&number)).is_some_and(|n| m.cancel_thread(r, n as u64)))
        })?,
    )?;
    m.set(
        "create_thread_now",
        links.direct(lua, |_, m, r, f: Function| {
            let issue = m.launch(r, f, What::ScriptThread, MultiValue::new());
            let waits = matches!(issue, super::Issue::Suspended);
            m.conclude(r, &What::ScriptThread, issue);
            Ok(waits)
        })?,
    )?;
    m.set("token", links.direct(lua, |_, m, _, ()| Ok(m.number() as i64))?)?;
    m.set("resume", links.direct(lua, |_, m, r, token: i64| Ok(m.resume_parked(r, token as u64)))?)?;

    // Les événements.
    m.set(
        "add_handler",
        links.direct(lua, |_, m, r, (name, f): (mlua::LuaString, Function)| {
            Ok(m.add_handler(r, &name.to_string_lossy(), f) as i64)
        })?,
    )?;
    m.set(
        "remove_handler",
        links.direct(lua, |_, m, r, (name, key): (mlua::LuaString, Value)| {
            if let Some(key) = integer_of(Some(&key)) {
                m.remove_handler(r, &name.to_string_lossy(), key as u64);
            }
            Ok(())
        })?,
    )?;
    m.set(
        "register_net",
        links.direct(lua, |_, m, r, name: mlua::LuaString| {
            m.declare_network(r, &name.to_string_lossy());
            Ok(())
        })?,
    )?;
    m.set(
        "trigger",
        links.report(lua, |_, m, r, a| {
            let name = text(&a, 0, "event name")?;
            let arguments = m.copy_all(r, a.iter().skip(1))?;
            m.trigger(&name, &arguments, Source::Locale);
            m.sweep_references();
            Ok(Vec::new())
        })?,
    )?;
    m.set(
        "cancel_event",
        links.direct(lua, |_, m, _, ()| {
            m.cancel_event();
            Ok(())
        })?,
    )?;
    m.set("event_canceled", links.direct(lua, |_, m, _, ()| Ok(m.cancelled_event()))?)?;

    // Les événements réseau : les arguments partent en msgpack ; une fonction ne traverse pas.
    /// La vitesse d'un envoi étalé : un nombre, à virgule ou non.
    fn bytes_per_second(a: &[Value], i: usize) -> Result<f64, String> {
        match a.get(i) {
            Some(Value::Number(n)) if n.is_finite() => Ok(*n),
            _ => integer(a, i, "bytes per second").map(|n| n as f64),
        }
    }
    fn to_other_side(
        m: &Rc<Engine>,
        r: &Rc<Resource>,
        target: Target,
        name: &str,
        arguments: &[Value],
        rate: Option<f64>,
    ) -> Result<(), String> {
        let functions = Cell::new(0u32);
        let copy_tree = |v: &Value| from_lua(v, r.tools(), &Functions::Count(&functions));
        let copies: Result<Vec<ScriptValue>, String> = arguments.iter().map(copy_tree).collect();
        m.send_event(r, target, name, &copies?, rate);
        if functions.get() != 0 {
            m.rare_alert(&format!("fonction:{name}"), || {
                format!(
                    "{} event '{name}': a function argument cannot be sent over the network (the receiver gets nil)",
                    r.label
                )
            });
        }
        Ok(())
    }
    if server {
        for (api_name, channel) in [("to_channel",true),("to_nearby",false)] {
            m.set(api_name, links.report(lua, move |_, m, r, a| {
                let name = text(&a,0,"event name")?;
                let instance = u32::try_from(integer(&a,1,"instance")?).map_err(|_| "instance out of range")?;
                let (members, start) = if channel {
                    let channel_name = text(&a,2,"channel")?;
                    if channel_name.is_empty() || channel_name.len()>64 { return Err("channel name out of range".into()); }
                    (m.groups.borrow().channel(instance,&channel_name),3)
                } else {
                    let float = |i: usize| match a.get(i) {
                        Some(Value::Integer(n)) => Ok(*n as f64),
                        Some(Value::Number(x)) if x.is_finite() => Ok(*x),
                        _ => Err(format!("argument {}: a finite number is expected",i+1)),
                    };
                    let point = crate::world::Position { instance, xyz:[float(2)?,float(3)?,float(4)?] };
                    m.refresh_positions();
                    (m.groups.borrow().near(point,float(5)?)?,6)
                };
                let ids: Vec<_> = members.iter().map(|j|j.0).collect();
                to_other_side(m,r,Target::Group(ids.into()),&name,a.get(start..).unwrap_or(&[]),None)?;
                Ok(Vec::new())
            })?)?;
        }
        for (api_name, enter) in [("join_channel",true),("leave_channel",false)] {
            m.set(api_name, links.report(lua, move |_,m,_,a| {
                let id = u32::try_from(integer(&a,0,"player")?).map_err(|_| "player ID out of range")?;
                let j = m.connection(id).ok_or("player not connected")?;
                let channel = text(&a,1,"channel")?;
                if channel.is_empty() || channel.len()>64 { return Err("channel name out of range".into()); }
                let mut groups = m.groups.borrow_mut();
                let change = if enter { groups.subscribe(j,&channel) } else { groups.unsubscribe(j,&channel) };
                Ok(vec![Value::Boolean(change)])
            })?)?;
        }
        for (api_name, slowly) in [("to_client", false), ("to_client_slowly", true)] {
            m.set(api_name, links.report(lua, move |_, m, r, a| {
                let name = text(&a, 0, "event name")?;
                let target = match integer(&a, 1, "target player, or -1 for all players")? {
                    -1 => Target::All,
                    n => match u32::try_from(n) {
                        Ok(player) => Target::Player(player),
                        Err(_) => return Err(format!("argument 2: {n} is not a player ID")),
                    },
                };
                let (rate, start) = if slowly { (Some(bytes_per_second(&a, 2)?), 3) } else { (None, 2) };
                to_other_side(m, r, target, &name, a.get(start..).unwrap_or(&[]), rate)?;
                Ok(Vec::new())
            })?)?;
        }
    } else {
        for (api_name, slowly) in [("to_server", false), ("to_server_slowly", true)] {
            m.set(api_name, links.report(lua, move |_, m, r, a| {
                let name = text(&a, 0, "event name")?;
                let (rate, start) = if slowly { (Some(bytes_per_second(&a, 1)?), 2) } else { (None, 1) };
                to_other_side(m, r, Target::Server, &name, a.get(start..).unwrap_or(&[]), rate)?;
                Ok(Vec::new())
            })?)?;
        }
    }

    // Les commandes.
    m.set(
        "command",
        links.report(lua, |_, m, r, a| {
            let name = text(&a, 0, "command name")?;
            let Some(Value::Function(f)) = a.get(1) else {
                return Err("argument 2: a function is expected".to_owned());
            };
            m.register_command(r, &name, f.clone(), matches!(a.get(2), Some(Value::Boolean(true))))?;
            Ok(Vec::new())
        })?,
    )?;
    m.set(
        "execute",
        links.report(lua, |_, m, r, a| {
            m.command_from(r, &text(&a, 0, "command")?)?;
            Ok(Vec::new())
        })?,
    )?;

    // Les exports et les références de fonction.
    m.set(
        "export_register",
        links.direct(lua, |_, m, r, (name, f): (mlua::LuaString, Function)| {
            m.declare_export(r, &name.to_string_lossy(), f);
            Ok(())
        })?,
    )?;
    {
        let links = links.clone();
        m.set(
            "export_call",
            lua.create_function(move |lua, arguments: MultiValue| {
                let a = arguments.into_vec();
                let response = links.alive().and_then(|(m, r)| {
                    let resource = text(&a, 0, "resource")?;
                    let name = text(&a, 1, "export")?;
                    let copies = m.copy_all(&r, a.iter().skip(2))?;
                    Ok((m.call_export(&r, &resource, &name, &copies), m, r))
                });
                match response {
                    Ok((response, m, r)) => return_response(lua, &m, &r, response),
                    Err(e) => Ok(MultiValue::from_vec(vec![Value::Integer(2), Value::String(lua.create_string(&e)?)])),
                }
            })?,
        )?;
    }
    {
        let links = links.clone();
        m.set(
            "reference_call",
            lua.create_function(move |lua, arguments: MultiValue| {
                let a = arguments.into_vec();
                let response = links.alive().and_then(|(m, r)| {
                    let number = integer(&a, 0, "reference")? as u64;
                    let copies = m.copy_all(&r, a.iter().skip(1))?;
                    Ok((m.call_reference(&r, number, &copies), m, r))
                });
                match response {
                    Ok((response, m, r)) => return_response(lua, &m, &r, response),
                    Err(e) => Ok(MultiValue::from_vec(vec![Value::Integer(2), Value::String(lua.create_string(&e)?)])),
                }
            })?,
        )?;
    }
    // `load` (Luau n'en a pas) : du texte seulement, jamais de code compilé, compilé ici ; avec un environnement si
    // le script en donne un. Rend la fonction, ou `nil` et le message.
    m.set(
        "load",
        lua.create_function(|lua, (chunk, name, env): (Value, Option<mlua::LuaString>, Option<Table>)| {
            let nothing = |message: &str| -> mlua::Result<MultiValue> {
                Ok(MultiValue::from_vec(vec![Value::Nil, Value::String(lua.create_string(message)?)]))
            };
            let Value::String(text) = chunk else {
                return nothing(&format!("load: a string is expected, got {}", chunk.type_name()));
            };
            let bytes = text.as_bytes().to_vec();
            if bytes.first() == Some(&0x1b) {
                return nothing("attempt to load a binary chunk (mode is 't')");
            }
            let name = match &name {
                Some(n) => n.to_str()?.to_string(),
                None => "=(load)".to_owned(),
            };
            let mut chunk = lua.load(bytes).set_name(name).set_mode(mlua::chunk::ChunkMode::Text);
            if let Some(env) = env {
                chunk = chunk.set_environment(env);
            }
            match chunk.into_function() {
                Ok(f) => Ok(MultiValue::from_vec(vec![Value::Function(f)])),
                Err(e) => nothing(&error_message(&e)),
            }
        })?,
    )?;
    {
        // Appelée par le ramasse-miettes : elle ne fait que noter, le moteur décompte au ménage.
        let engine = links.engine.clone();
        m.set(
            "reference_liberer",
            lua.create_function(move |_, number: Value| {
                if let (Some(m), Some(n)) = (engine.upgrade(), integer_of(Some(&number))) {
                    m.free_reference(n as u64);
                }
                Ok(())
            })?,
        )?;
    }

    // L'état global : lu des deux côtés, écrit côté serveur.
    m.set(
        "state_read",
        links.direct(lua, |_, m, r, key: Value| {
            // (La même clé qu'à l'écriture : un nombre s'écrit en texte.)
            let Ok(key) = text(std::slice::from_ref(&key), 0, "key") else { return Ok(Value::Nil) };
            match m.read_state(&key) {
                Some(value) => m.place(r, &value),
                None => Ok(Value::Nil),
            }
        })?,
    )?;
    m.set(
        "state_write",
        links.report(lua, |_, m, r, a| {
            let key = text(&a, 0, "GlobalState key")?;
            let value = from_lua(a.get(1).unwrap_or(&Value::Nil), r.tools(), &Functions::Refuse)
                .map_err(|e| format!("GlobalState.{key}: {e}"))?;
            m.write_bag(super::flow::By::Resource(&r.name), super::bags::GLOBAL, &key, value, true)?;
            Ok(Vec::new())
        })?,
    )?;

    // Les états attachés (`Player(id).state`, `Entity(e).state`) : le nom de l'état, la clé, la valeur, pour tous ou pour moi.
    m.set(
        "bag_read",
        links.report(lua, |_, m, r, a| {
            let (bag, key) = (text(&a, 0, "state name")?, text(&a, 1, "state key")?);
            Ok(vec![match m.read_bag(&bag, &key) {
                Some(value) => m.place(r, &value).map_err(lua_error)?,
                None => Value::Nil,
            }])
        })?,
    )?;
    m.set(
        "bag_write",
        links.report(lua, |_, m, r, a| {
            let (bag, key) = (text(&a, 0, "state name")?, text(&a, 1, "state key")?);
            let value = from_lua(a.get(2).unwrap_or(&Value::Nil), r.tools(), &Functions::Refuse).map_err(|e| format!("state.{key}: {e}"))?;
            let replicated = matches!(a.get(3), Some(Value::Boolean(true)));
            m.write_bag(super::flow::By::Resource(&r.name), &bag, &key, value, replicated)?;
            Ok(Vec::new())
        })?,
    )?;
    m.set(
        "bag_keys",
        links.report(lua, |lua, m, _, a| {
            let keys = m.bag_keys(&text(&a, 0, "state name")?);
            Ok(vec![Value::Table(lua.create_sequence_from(keys).map_err(lua_error)?)])
        })?,
    )?;

    // L'arrivée d'un joueur (`playerConnecting`) : ce que le prélude met dans setKickReason et deferrals.
    m.set(
        "connecting",
        links.report(lua, |_, m, r, a| {
            let player = u32::try_from(integer(&a, 1, "player")?).map_err(|_| "player out of range")?;
            let ticket = integer_of(a.get(2)).and_then(|t| u64::try_from(t).ok());
            let words = match a.get(3) {
                Some(Value::Nil) | None => None,
                Some(_) => Some(text(&a, 3, "reason")?),
            };
            match text(&a, 0, "step")?.as_str() {
                "reason" => m.connecting_reason(player, words.unwrap_or_default()),
                "hold" => return Ok(vec![m.connecting_hold(r, player).map_or(Value::Nil, |t| Value::Integer(t as i64))]),
                "update" => m.connecting_update(player, &words.unwrap_or_default()),
                _ => m.connecting_done(player, ticket, words.as_deref()),
            }
            Ok(Vec::new())
        })?,
    )?;

    // Une requête HTTP du serveur : l'adresse, la méthode, le corps, les en-têtes, suivre les redirections, le délai en ms.
    m.set(
        "http_request",
        links.report(lua, |_, m, r, a| {
            let mut headers = Vec::new();
            if let Some(Value::Table(given)) = a.get(3) {
                for pair in given.pairs::<Value, Value>() {
                    let (name, value) = pair.map_err(lua_error)?;
                    headers.push((text(&[name], 0, "header name")?, text(&[value], 0, "header value")?));
                }
            }
            let body = match a.get(2) {
                Some(Value::String(s)) => s.as_bytes().to_vec(),
                _ => Vec::new(),
            };
            let timeout = integer_of(a.get(5)).unwrap_or(30_000).clamp(100, 300_000) as u64;
            let request = crate::http::Request {
                url: text(&a, 0, "URL")?,
                method: text(&a, 1, "method")?.to_ascii_uppercase(),
                headers,
                body,
                follow: !matches!(a.get(4), Some(Value::Boolean(false))),
                timeout: std::time::Duration::from_millis(timeout),
            };
            Ok(vec![Value::Integer(m.http_request(r, request)? as i64)])
        })?,
    )?;

    // Une demande à une base (`own` : le fichier de la ressource, sinon la base de l'exploitant), sa sorte, puis la requête et ses valeurs, ou les étapes.
    m.set("null", Value::NULL)?;
    m.set(
        "database",
        links.report(lua, |_, m, r, a| {
            let base = if matches!(a.first(), Some(Value::Boolean(true))) { crate::database::Base::Own } else { crate::database::Base::Shared };
            Ok(vec![m.database_demand(r, base, super::database::work(&a, &Value::NULL)?)?.map_or(Value::Nil, |id| Value::Integer(id as i64))])
        })?,
    )?;

    // Json et msgpack.
    let json = lua.create_table()?;
    json.set(
        "encode",
        links.report(lua, |lua, _, r, a| {
            let v = from_lua(a.first().unwrap_or(&Value::Nil), r.tools(), &Functions::Refuse)
                .map_err(|e| format!("json.encode: {e}"))?;
            let mut options = crate::json::Options::default();
            if let Some(Value::Table(o)) = a.get(1) {
                options.indented = o.get::<Option<bool>>("indent").ok().flatten().unwrap_or(false);
                options.sorted_keys = o.get::<Option<bool>>("sort_keys").ok().flatten().unwrap_or(false);
            }
            Ok(vec![string(lua, &crate::json::encode(&v, options).map_err(|e| format!("json.encode: {e}"))?)?])
        })?,
    )?;
    {
        let resource = links.resource.clone();
        json.set(
            "decode",
            lua.create_function(move |lua, text: Value| {
                let Value::String(text) = text else {
                    return Ok((Value::Nil, Some("json.decode: a string is expected".to_owned())));
                };
                let tools = resource.upgrade();
                let tools = tools.as_ref().and_then(|r| r.tools());
                match crate::json::decode(&text.as_bytes()) {
                    Ok(v) => Ok((to_lua(lua, &v, tools, &|_| {})?, None)),
                    Err(e) => Ok((Value::Nil, Some(e))),
                }
            })?,
        )?;
    }
    m.set("json", json)?;
    let msgpack = lua.create_table()?;
    msgpack.set(
        "pack",
        links.report(lua, |lua, _, r, a| {
            let mut bytes = Vec::new();
            for v in &a {
                let v = from_lua(v, r.tools(), &Functions::Refuse).map_err(|e| format!("msgpack.pack: {e}"))?;
                crate::msgpack::encode(&v, &mut bytes).map_err(|e| format!("msgpack.pack: {e}"))?;
            }
            Ok(vec![Value::String(lua.create_string(&bytes).map_err(lua_error)?)])
        })?,
    )?;
    msgpack.set(
        "unpack",
        links.report(lua, |lua, _, r, a| {
            let Some(Value::String(bytes)) = a.first() else {
                return Err("msgpack.unpack: a byte string is expected".to_owned());
            };
            let values =
                crate::msgpack::decode_sequence(&bytes.as_bytes()).map_err(|e| format!("msgpack.unpack: {e}"))?;
            values.iter().map(|v| to_lua(lua, v, r.tools(), &|_| {}).map_err(lua_error)).collect()
        })?,
    )?;
    m.set("msgpack", msgpack)?;

    // Le catalogue des modèles du jeu (`crate::models`), pour les listes des ressources et du menu admin, ses noms dans la langue demandée, à défaut celle du joueur.
    // L'empreinte est signée, comme celle de `GetHashKey`.
    m.set(
        "catalog",
        links.report(lua, |lua, m, _, a| {
            let kind = text(&a, 0, "type")?;
            let kind = crate::models::Kind::from(&kind).ok_or_else(|| format!("GetModelCatalog: '{kind}': expected 'vehicles', 'peds', or 'weapons'"))?;
            let language = if matches!(a.get(1), None | Some(Value::Nil)) { None } else { Some(text(&a, 1, "language")?) };
            let language = language.as_deref().or(m.settings.language.as_deref()).unwrap_or(crate::player_language::DEFAULT);
            let table = |md: &crate::models::Model| -> mlua::Result<Table> {
                let e = lua.create_table_with_capacity(0, 5)?;
                e.raw_set("hash", i64::from(md.hash as i32))?;
                e.raw_set("model", md.name)?;
                e.raw_set("label", md.label(language))?;
                e.raw_set("category", md.category)?;
                e.raw_set("family", md.family)?;
                Ok(e)
            };
            let all = crate::models::all(kind).into_iter().map(table).collect::<mlua::Result<Vec<_>>>().map_err(lua_error)?;
            sequence(lua, all).map(|t| vec![t])
        })?,
    )?;
    // La trace de la pile, sans la bibliothèque debug.
    m.set(
        "traceback",
        lua.create_function(|lua, (message, level): (Value, Option<i64>)| {
            let level = level.unwrap_or(1).max(0) as usize;
            match message {
                Value::Nil => lua.traceback(None, level).map(Value::String),
                Value::String(s) => lua.traceback(Some(&s.to_string_lossy()), level).map(Value::String),
                other => Ok(other),
            }
        })?,
    )?;
    m.set(
        "stack_info",
        lua.create_function(|lua, target: Value| {
            let t = lua.create_table()?;
            match target {
                Value::Function(f) => {
                    let i = f.info();
                    t.set("source", i.source)?;
                    t.set("short_src", i.short_src)?;
                    t.set("linedefined", i.line_defined)?;
                    t.set("lastlinedefined", i.last_line_defined)?;
                    t.set("what", i.what)?;
                    t.set("name", i.name)?;
                    t.set("func", f)?;
                }
                other => {
                    let Some(level) = integer_of(Some(&other)).and_then(|n| usize::try_from(n).ok()) else {
                        let message = "debug.getinfo: a stack level or a function is expected";
                        return Err(mlua::Error::RuntimeError(message.to_owned()));
                    };
                    let filled = lua.inspect_stack(level, |d| -> mlua::Result<()> {
                        let s = d.source();
                        t.set("source", s.source.map(|c| c.into_owned()))?;
                        t.set("short_src", s.short_src.map(|c| c.into_owned()))?;
                        t.set("linedefined", s.line_defined)?;
                        t.set("lastlinedefined", s.last_line_defined)?;
                        t.set("what", s.what)?;
                        t.set("currentline", d.current_line())?;
                        let n = d.names();
                        t.set("name", n.name.map(|c| c.into_owned()))?;
                        t.set("namewhat", n.name_what)?;
                        Ok(())
                    });
                    match filled {
                        Some(r) => r?,
                        None => return Ok(Value::Nil),
                    }
                }
            }
            Ok(Value::Table(t))
        })?,
    )?;

    // Les valeurs gardées de la ressource (`SetResourceKvp`…, `crate::kvp`), des deux côtés.
    // Le genre : « s » texte, « i » entier, « f » réel.
    m.set(
        "kvp_set",
        links.report(lua, |_, m, r, a| {
            let kind = text(&a, 0, "type")?;
            let key = text(&a, 1, "key")?;
            let value = match (kind.as_str(), a.get(2)) {
                ("s", Some(Value::String(s))) => crate::kvp::KvpValue::Text(s.to_string_lossy()),
                ("i", Some(v)) => crate::kvp::KvpValue::Integer(integer_of(Some(v)).ok_or("an integer is expected")?),
                ("f", Some(Value::Number(n))) => crate::kvp::KvpValue::Float(*n),
                ("f", Some(Value::Integer(i))) => crate::kvp::KvpValue::Float(*i as f64),
                _ => return Err(format!("'{key}': expected a value of the correct type")),
            };
            m.kvp.place(&r.name, &key, value)?;
            Ok(Vec::new())
        })?,
    )?;
    m.set(
        "kvp_get",
        links.report(lua, |lua, m, r, a| {
            let kind = text(&a, 0, "type")?;
            let key = text(&a, 1, "key")?;
            let v = match (kind.as_str(), m.kvp.read(&r.name, &key)) {
                ("s", Some(crate::kvp::KvpValue::Text(s))) => Value::String(lua.create_string(&s).map_err(lua_error)?),
                ("i", Some(crate::kvp::KvpValue::Integer(i))) => Value::Integer(i),
                ("f", Some(crate::kvp::KvpValue::Float(f))) => Value::Number(f),
                _ => Value::Nil,
            };
            Ok(vec![v])
        })?,
    )?;
    m.set(
        "kvp_delete",
        links.report(lua, |_, m, r, a| {
            m.kvp.erase(&r.name, &text(&a, 0, "key")?)?;
            Ok(Vec::new())
        })?,
    )?;
    // `FlushResourceKvp` réessaie l'écriture d'une ressource restée en retard après un échec.
    m.set(
        "kvp_flush",
        links.report(lua, |_, m, r, _| {
            m.kvp.clear(&r.name)?;
            Ok(Vec::new())
        })?,
    )?;
    m.set(
        "kvp_find",
        links.report(lua, |_, m, r, a| Ok(vec![Value::Integer(m.kvp.find(&r.name, &text(&a, 0, "prefix")?))]))?,
    )?;
    m.set(
        "kvp_next",
        links.report(lua, |lua, m, _, a| {
            let handle = integer_of(a.first()).ok_or("FindKvp: expected a handle returned by StartFindKvp")?;
            Ok(vec![match m.kvp.next(handle) {
                Some(key) => Value::String(lua.create_string(&key).map_err(lua_error)?),
                None => Value::Nil,
            }])
        })?,
    )?;
    m.set(
        "kvp_end",
        links.report(lua, |_, m, _, a| {
            if let Some(handle) = integer_of(a.first()) {
                m.kvp.finish(handle);
            }
            Ok(Vec::new())
        })?,
    )?;

    natives(lua, links, engine, &m)?;
    let given = public(lua, links, server)?;
    if !server {
        super::texts::add(lua, links, &given)?;
    }
    m.set("public", given)?;
    m.set("direct", direct(lua, links, engine, res)?)?;
    Ok(m)
}

/// Les natives du jeu : la fabrique des fonctions par nom, et l'appel bas niveau.
fn natives(lua: &Lua, links: &Links, engine: &Rc<Engine>, m: &Table) -> mlua::Result<()> {
    let server = engine.side == Side::Server;
    let table = engine.natives.clone();
    {
        let links = links.clone();
        let table = table.clone();
        m.set(
            "native",
            lua.create_function(move |lua, name: Value| {
                let Value::String(name) = name else { return Ok(Value::Nil) };
                let Ok(name) = name.to_str() else { return Ok(Value::Nil) };
                let Some(native) = table.find(&name).cloned() else { return Ok(Value::Nil) };
                let named = super::names::taken(&native.name);
                let primitive = links.report(lua, move |lua, m, r, a| {
                    if server {
                        return Err(format!("{} is a game native and can only be called on the client", native.name));
                    }
                    let (Some(host), Some(tools)) = (m.host.as_deref(), r.tools()) else {
                        return Err(format!("{}: no game host available", native.name));
                    };
                    if native.vm && !m.settings.natives_vm {
                        return Err(format!("{} requires an active game script VM: call rejected", native.name));
                    }
                    if let Some(named) = named {
                        m.look_at_name(lua, r, &native.name, named, &a);
                    }
                    let (refused, said, removes) = (Cell::new(false), Cell::new(Said::default()), super::owned::removed(&native.name));
                    let shared = |said: &Said| removes.is_some_and(|what| m.leave_shared(r.number, what, said));
                    let call = Call { host, entities: &m.entities, tools, refused: &refused, said: &said, shared: &shared };
                    let screen = (native.name == super::owned::SCREEN).then(|| integer_of(a.first()).zip(integer_of(a.get(2)))).flatten();
                    let given = native.call(lua, MultiValue::from_vec(a), &call).map(MultiValue::into_vec)?;
                    if refused.get() {
                        let why = native.guards.iter().find_map(|g| match g {
                            Guard::Parts(..) => Some("this ped is far away and the game keeps only a sketch of it, without the parts this function needs"),
                            Guard::VehicleParts(..) => Some("nobody uses this vehicle and the game keeps only a sketch of it, without the parts this function needs"),
                            _ => None,
                        });
                        if let Some(why) = why {
                            m.rare_alert(&format!("parts:{}", native.name), || format!("{} {}: left out, {why}", r.label, native.name));
                        }
                    }
                    if let Some((object, movie)) = screen
                        && let Some(object) = m.entities.borrow_mut().reference(object)
                    {
                        m.note_screen(r.number, object, movie);
                    }
                    if !refused.get() {
                        if let Some(what) = removes {
                            m.note_gone(r.number, what, &said.get());
                        }
                        if let Some(what) = super::owned::what(&native.name) {
                            m.note_made(r.number, what, &said.get());
                        }
                    }
                    Ok(given)
                })?;
                Ok(Value::Function(primitive))
            })?,
        )?;
    }
    // La même native par le chemin court, qui se rabat sur `long` ; rien si elle n'en a pas.
    if !server {
        let (near, table) = (links.clone(), table.clone());
        m.set(
            "short",
            lua.create_function(move |lua, (name, long): (mlua::LuaString, Function)| {
                let Ok(name) = name.to_str() else { return Ok(None) };
                super::fast::function(lua, (&near.engine, &near.resource), super::fixes::FUNCTIONS.iter().find(|f| f.0 == &*name).map(|f| Own::Rust(f.0, f.1)), table.find(&name), Some(long))
            })?,
        )?;
    }
    // Une fonction de la couche sans native du même nom ; puis celle de macca-compat.dll, si elle est là et qu'elle a ce nom.
    if !server {
        let near = links.clone();
        m.set(
            "ours",
            lua.create_function(move |lua, name: mlua::LuaString| {
                let Ok(name) = name.to_str() else { return Ok(None) };
                let own = super::markers::FUNCTIONS.iter().chain(super::view::FUNCTIONS).find(|f| f.0 == &*name).map(|f| Own::Rust(f.0, f.1));
                let lent = || near.engine.upgrade()?.lent.number(&name).map(|(name, number)| Own::Lent(name, number));
                let Some(found) = own.or_else(lent) else { return Ok(None) };
                super::fast::function(lua, (&near.engine, &near.resource), Some(found), None, None)
            })?,
        )?;
    }
    m.set(
        "renamed",
        links.direct(lua, |_, m, r, name: mlua::LuaString| {
            let name = name.to_string_lossy();
            let current = m.renamed(r, &name);
            if current.is_none() {
                *r.missing.borrow_mut() = name;
            }
            Ok(current)
        })?,
    )?;
    if server {
        return Ok(());
    }
    m.set(
        "invoke",
        links.report(lua, move |lua, m, r, a| {
            if let Some(Value::String(name)) = a.first() {
                m.renamed(r, &name.to_string_lossy());
            }
            let (Some(host), Some(tools)) = (m.host.as_deref(), r.tools()) else {
                return Err("Macca.InvokeNative: no game host available".to_owned());
            };
            let (refused, said) = (Cell::new(false), Cell::new(Said::default()));
            let call = Call { host, entities: &m.entities, tools, refused: &refused, said: &said, shared: &|_| false };
            crate::natives::invoke(lua, MultiValue::from_vec(a), &call, &table).map(MultiValue::into_vec)
        })?,
    )?;
    // `RegisterKeyMapping(command, description, device, key)` : une touche ou un appareil inconnu est noté une fois, sans erreur. Une touche par
    // appareil pour une même commande ; le joueur peut en choisir une autre dans les paramètres du jeu.
    m.set(
        "key_mapping",
        links.report(lua, |_, m, r, a| {
            let command = text(&a, 0, "command")?;
            let label = text(&a, 1, "description").unwrap_or_default();
            let device = text(&a, 2, "device")?;
            let key = text(&a, 3, "key")?;
            if command.trim().is_empty() || command.contains(char::is_whitespace) {
                return Err(format!("RegisterKeyMapping: '{command}' is not a valid command name (expected a single word)"));
            }
            match crate::keyboard::code_on(&device, &key) {
                Ok(Some(code)) => m.add_shortcut(r, &command, &label, code),
                Ok(None) => m.rare_alert(&format!("raccourci-touche:{}:{key}", r.name), || {
                    format!("{} RegisterKeyMapping: unknown key '{key}'", r.label)
                }),
                Err(crate::keyboard::UnknownDevice) => m.rare_alert(&format!("raccourci-appareil:{}:{device}", r.name), || {
                    format!("{} RegisterKeyMapping: '{device}' is not supported ('keyboard', 'mouse_button', 'mouse_wheel' and 'pad_digitalbutton' are)", r.label)
                }),
            }
            Ok(Vec::new())
        })?,
    )?;
    // Le focus de la page (`SetNuiFocus`, `SetNuiFocusKeepInput`), ses valeurs déjà vérifiées par le prélude.
    m.set(
        "page_focus",
        links.direct(lua, |_, m, r, (keyboard, mouse): (bool, bool)| {
            if let Some(host) = m.host.as_deref() {
                host.page_focus(&r.name, keyboard, mouse);
            }
            Ok(())
        })?,
    )?;
    m.set(
        "page_keep",
        links.direct(lua, |_, m, r, keep: bool| {
            if let Some(host) = m.host.as_deref() {
                host.page_keep_inputs(&r.name, keep);
            }
            Ok(())
        })?,
    )?;
    // `CreateVehicle` et `CreatePed` du prélude, par une tâche du jeu : la demande puis son état, sans attendre ;
    // faite, la référence devient le numéro de l'entité. Le jeu ne reçoit qu'un modèle du bon genre (le catalogue).
    for (name, kind) in [("create_vehicle", crate::models::Kind::Vehicles), ("create_ped", crate::models::Kind::Peds)] {
        m.set(
            name,
            links.direct(lua, move |_, m, _, (template, x, y, z, cap, preparation): (Value, f32, f32, f32, f32, Value)| {
                let ped = matches!(kind, crate::models::Kind::Peds);
                let Some(h) = model_hash(&template) else { return Ok((None, Some("invalid model".to_owned()))) };
                // La préparation du jeu d'un véhicule : son empreinte, ou rien (un booléen : le dernier argument du jeu précédent, sans effet).
                let preparation = match &preparation {
                    Value::Nil | Value::Boolean(_) => None,
                    v => match model_hash(v) {
                        Some(p) => Some(p),
                        None => return Ok((None, Some("invalid preparation".to_owned()))),
                    },
                };
                if crate::models::find(kind, h).is_none() {
                    let what = if ped { "a ped" } else { "a vehicle" };
                    return Ok((None, Some(format!("this model is not {what}"))));
                }
                if let Some(fault) = out_of_the_world([x, y, z]) {
                    return Ok((None, Some(fault)));
                }
                let Some(host) = m.host.as_deref() else { return Ok((None, Some("no game host available".to_owned()))) };
                if let Some(full) = no_room(host) {
                    return Ok((None, Some(full)));
                }
                let request = if ped { host.ped_task(h, [x, y, z], cap) } else { host.vehicle_task(h, [x, y, z], cap, preparation) };
                Ok(match request {
                    Ok(id) => (Some(id as i64), None),
                    Err(e) => (None, Some(e)),
                })
            })?,
        )?;
    }
    // La plaque d'un véhicule, et son écriture (faux : véhicule incomplet, ou texte qui ne tient pas).
    m.set(
        "plate",
        links.direct(lua, |_, m, _, (number, text): (i64, Option<String>)| {
            let entity = m.entities.borrow_mut().reference(number);
            let (Some(host), Some(v)) = (m.host.as_deref(), entity) else { return Ok((None, false)) };
            Ok(match text {
                Some(t) => (None, host.set_plate(v, &t)),
                None => (host.plate(v), true),
            })
        })?,
    )?;
    m.set(
        "simulates",
        links.direct(lua, |_, m, _, number: i64| {
            let entity = m.entities.borrow_mut().reference(number);
            Ok(entity.is_some_and(|e| m.host.as_deref().is_some_and(|h| h.simulates(e))))
        })?,
    )?;
    // Un modèle emprunté le temps d'une création : rendu tout seul.
    m.set(
        "lend_model",
        links.direct(lua, |_, m, _, model: Value| {
            if let (Some(h), Some(host)) = (model_hash(&model), m.host.as_deref()) {
                host.model_lend(h);
            }
            Ok(())
        })?,
    )?;
    // Un véhicule qu'une ressource ajoute, et que le jeu n'a pas encore pris : une création l'attend.
    m.set("model_coming", links.direct(lua, |_, m, _, model: Value| Ok(model_hash(&model).zip(m.host.as_deref()).is_some_and(|(h, host)| host.model_coming(h))))?)?;
    // Pourquoi un modèle demandé ne viendra pas, à dire après son nom ; rien tant qu'il peut encore venir.
    m.set(
        "model_failure",
        links.direct(lua, |_, m, _, model: Value| {
            Ok(match model_hash(&model).zip(m.host.as_deref()).map(|(h, host)| host.model_state(h)) {
                Some(crate::host::ModelState::Failure(why)) => Some(why),
                _ => None,
            })
        })?,
    )?;
    m.set(
        "create_object",
        links.direct(lua, |_, m, _, (model, x, y, z): (Value, f32, f32, f32)| {
            let Some(h) = model_hash(&model) else { return Ok((None, Some("invalid model".to_owned()))) };
            if let Some(fault) = out_of_the_world([x, y, z]) {
                return Ok((None, Some(fault)));
            }
            let Some(host) = m.host.as_deref() else { return Ok((None, Some("no game host available".to_owned()))) };
            if let Some(full) = no_room(host) {
                return Ok((None, Some(full)));
            }
            Ok(match host.object_task(h, [x, y, z]) {
                Ok(id) => (Some(id as i64), None),
                Err(e) => (None, Some(e)),
            })
        })?,
    )?;
    // L'entité qu'un script vient de créer, pour tous : la demande, puis la réponse du serveur (`pending`, `shared`, `local`, ou `refused` et la raison).
    m.set(
        "share",
        links.direct(lua, |_, m, r, number: i64| {
            m.share_entity(r, number);
            Ok(())
        })?,
    )?;
    m.set(
        "sharing",
        links.direct(lua, |_, m, _, number: i64| {
            let entity = m.entities.borrow_mut().reference(number);
            let state = entity.zip(m.host.as_deref()).map_or(crate::host::Sharing::Local, |(e, h)| h.sharing(e));
            Ok(match state {
                crate::host::Sharing::Pending => ("pending", None),
                crate::host::Sharing::Shared => ("shared", None),
                crate::host::Sharing::Local => ("local", None),
                crate::host::Sharing::Refused(why) => ("refused", Some(why)),
            })
        })?,
    )?;
    m.set(
        "task_state",
        links.direct(lua, |_, m, _, request: i64| {
            let Some(host) = m.host.as_deref() else { return Ok((true, None, Some("no game host available".to_owned()))) };
            Ok(match host.task_state(request as u64) {
                None => (false, None, None),
                Some(Ok(reference)) => (true, Some(m.entities.borrow_mut().number(reference)), None),
                Some(Err(e)) => (true, None, Some(e)),
            })
        })?,
    )?;
    // Le don d'une arme par une tâche du jeu (`GiveWeaponToPed` du prélude) ; l'arme doit
    // être au catalogue (l'empreinte de sa définition `weaponspec_…`, ou ce nom).
    m.set(
        "give_weapon",
        links.direct(lua, |_, m, r, (number, weapon, components): (i64, Value, Value)| {
            let Some(ped) = m.entities.borrow_mut().reference(number) else { return Ok((None, Some("unknown entity".to_owned()))) };
            // Sans liste, le jeu met lui-même celles d'origine.
            let asked = weapon_with(&weapon, &components).and_then(|(h, components)| {
                let pieces = if components.is_empty() && crate::models::born_with(h).is_empty() { components } else { crate::models::mounted(h, components) };
                tell_alone(m, r, "GiveWeaponToPed", h, &pieces);
                m.host.as_deref().ok_or("no game host available")?.weapon_task(ped, h, &pieces)
            });
            Ok(asked.map_or_else(|e| (None, Some(e)), |id| (Some(id as i64), None)))
        })?,
    )?;
    // Une ressource ajoute cette arme, et le jeu ne l'a pas encore prise : le don l'attend.
    m.set("weapon_coming", links.direct(lua, |_, m, _, weapon: Value| Ok(model_hash(&weapon).zip(m.host.as_deref()).is_some_and(|(h, host)| host.weapon_coming(h))))?)?;
    // Une arme posée dans le monde (`CreateWeaponObject` du prélude), de même.
    m.set(
        "create_weapon_object",
        links.direct(lua, |_, m, r, (weapon, x, y, z, components): (Value, f32, f32, f32, Value)| {
            let asked = weapon_with(&weapon, &components).and_then(|(h, components)| match out_of_the_world([x, y, z]) {
                Some(fault) => Err(fault),
                None => {
                    let pieces = crate::models::unfolded(h, crate::models::mounted(h, components));
                    tell_alone(m, r, "CreateWeaponObject", h, &pieces);
                    let host = m.host.as_deref().ok_or("no game host available")?;
                    no_room(host).map_or_else(|| host.weapon_object_task(h, [x, y, z], &pieces), Err)
                }
            });
            Ok(asked.map_or_else(|e| (None, Some(e)), |id| (Some(id as i64), None)))
        })?,
    )?;
    // Les pièces qu'une arme finie a prises, et celles demandées.
    m.set("weapon_pieces", links.direct(lua, |_, m, _, request: i64| Ok(m.host.as_deref().and_then(|h| h.weapon_pieces(request as u64)).map(|[taken, asked]| (taken, asked)).unzip()))?)?;
    // La tenue d'un personnage par une tâche du jeu (`SetPedOutfit` du prélude) : son code, ou 0 pour celle qu'il porte.
    m.set(
        "ped_outfit",
        links.direct(lua, |_, m, _, (number, outfit): (i64, Option<i64>)| {
            let Some(ped) = m.entities.borrow_mut().reference(number) else { return Ok((None, Some("unknown entity".to_owned()))) };
            let Some(host) = m.host.as_deref() else { return Ok((None, Some("no game host available".to_owned()))) };
            Ok(match host.outfit_task(ped, outfit.unwrap_or(0) as u32) {
                Ok(id) => (Some(id as i64), None),
                Err(e) => (None, Some(e)),
            })
        })?,
    )?;
    // Des pièces de vêtement (kit, état, kit, état…) pour un personnage (`SetPedClothes` du prélude) : le numéro de la demande.
    m.set(
        "dress",
        links.direct(lua, |_, m, _, (number, flat): (i64, Vec<i64>)| {
            let Some(ped) = m.entities.borrow_mut().reference(number) else { return Ok((None, Some("unknown entity".to_owned()))) };
            let Some(host) = m.host.as_deref() else { return Ok((None, Some("no game host available".to_owned()))) };
            let pieces: Vec<_> = flat.chunks_exact(2).map(|p| (p[0] as u32, p[1] as u32)).collect();
            Ok(match host.dress(ped, &pieces) {
                Ok(id) => (Some(id as i64), None),
                Err(e) => (None, Some(e)),
            })
        })?,
    )?;
    // Cette demande est finie, et ce qui n'a pas pu se mettre depuis la dernière lecture.
    m.set("dressed", links.direct(lua, |_, m, _, request: i64| Ok(m.host.as_deref().map_or_else(|| (true, Vec::new()), |h| h.dressed(request as u64))))?)?;
    // Une pièce retirée ne vient plus, même si elle arrivait encore.
    m.set(
        "undress",
        links.direct(lua, |_, m, _, (number, kit): (i64, i64)| {
            if let (Some(ped), Some(host)) = (m.entities.borrow_mut().reference(number), m.host.as_deref()) {
                host.undress(ped, kit as u32);
            }
            Ok(())
        })?,
    )?;
    // Une tenue entière arrive dans ce temps au plus (ms) ; zéro : elle est là, ou ne viendra pas.
    m.set(
        "outfit_coming",
        links.direct(lua, |_, m, _, (number, within_ms): (i64, i64)| {
            if let (Some(ped), Some(host)) = (m.entities.borrow_mut().reference(number), m.host.as_deref()) {
                host.outfit_coming(ped, within_ms as u32);
            }
            Ok(())
        })?,
    )?;
    // La pièce de ce nom (kit, état), faite pour ce corps : `male` vrai, faux, ou nil sans savoir.
    m.set("piece_named", links.direct(lua, |_, _, _, (name, male): (String, Option<bool>)| Ok(crate::clothes::named(&name, male).map(|(kit, state)| (i64::from(kit), i64::from(state))).unzip()))?)?;
    // Les pièces de vêtement d'un personnage (`GetPedClothes`), ou celles de son corps (`GetPedBodyParts`) : une liste de { kit, état, nom de la place }, vide si illisible.
    m.set(
        "ped_clothes",
        links.direct(lua, |lua, m, _, (number, body): (i64, bool)| {
            let pieces = m.entities.borrow_mut().reference(number).and_then(|ped| m.host.as_deref()?.ped_clothes(ped, body)).unwrap_or_default();
            let word = |t: &str| lua.create_string(t).map(Value::String);
            let piece = |(kit, state, slot)| {
                let mut said = vec![Value::Integer(i64::from(kit)), Value::Integer(i64::from(state)), word(&crate::clothes::slot_name(slot))?];
                said.extend(crate::clothes::name_of(kit, state).map(word).transpose()?);
                lua.create_sequence_from(said)
            };
            pieces.into_iter().map(piece).collect::<mlua::Result<Vec<_>>>()
        })?,
    )?;
    // Les entités présentes (`GetGamePool`) : leurs numéros.
    m.set(
        "entity_pool",
        links.direct(lua, |_, m, _, vehicles: bool| {
            let present = m.host.as_deref().map(|h| h.entity_pool(vehicles)).unwrap_or_default();
            let mut entities = m.entities.borrow_mut();
            Ok(present.into_iter().map(|e| entities.number(e)).collect::<Vec<_>>())
        })?,
    )?;
    // L'état d'une tâche qui ne rend pas d'entité (un don) : finie, et la raison d'un échec.
    m.set(
        "task_done",
        links.direct(lua, |_, m, _, request: i64| {
            let Some(host) = m.host.as_deref() else { return Ok((true, Some("no game host available".to_owned()))) };
            Ok(match host.task_state(request as u64) {
                None => (false, None),
                Some(Ok(_)) => (true, None),
                Some(Err(e)) => (true, Some(e)),
            })
        })?,
    )?;
    // Le joueur prend le contrôle d'un personnage (`ChangePlayerPed` du prélude).
    m.set(
        "change_player",
        links.direct(lua, |_, m, _, number: i64| {
            let Some(target) = m.entities.borrow_mut().reference(number) else { return Ok((false, Some("unknown entity".to_owned()))) };
            let Some(host) = m.host.as_deref() else { return Ok((false, Some("no game host available".to_owned()))) };
            Ok(match host.change_ped(target) {
                Ok(()) => (true, None),
                Err(e) => (false, Some(e)),
            })
        })?,
    )?;
    // L'interface web. Le message est le JSON que le prélude a fait (`SendNUIMessage`).
    // L'affichage du jeu (`HideHudComponentThisFrame`, `DisplayRadar`) : un emplacement de visibilité, de 0 à 124.
    m.set(
        "hud_hide",
        links.report(lua, |_, m, r, a| {
            let slot = integer_of(a.first())
                .filter(|n| (0..125).contains(n))
                .ok_or("a HUD component number from 0 to 124 is expected")?;
            let flag = |i: usize| matches!(a.get(i), Some(Value::Boolean(true)));
            if let Some(host) = m.host.as_deref() {
                host.hud_hide(&r.name, slot as u32, flag(1), flag(2));
            }
            Ok(Vec::new())
        })?,
    )?;
    // Le trajet du GPS (`SetGpsMultiRouteRender`, `SetGpsCustomRouteRender`) : ses points à la suite, trois nombres chacun, sa couleur, et s'il prend
    // les routes ; aucun point : il est retiré.
    m.set(
        "gps_route",
        links.report(lua, |_, m, r, a| {
            let Some(Value::Table(flat)) = a.first() else { return Err("a list of points is expected".to_owned()) };
            let flat = flat.sequence_values::<f32>().collect::<Result<Vec<f32>, _>>().map_err(|_| "a point is made of three numbers".to_owned())?;
            let points: Vec<[f32; 3]> = flat.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
            if points.iter().flatten().any(|x| !x.is_finite()) {
                return Err("a point of the route is not a place".to_owned());
            }
            let color = a.get(1).and_then(model_hash).unwrap_or(GPS_COLOR);
            match m.host.as_deref() {
                Some(host) => host.gps_route(&r.name, &points, color, !matches!(a.get(2), Some(Value::Boolean(false)))).map(|()| Vec::new()),
                None => Err("no game host available".to_owned()),
            }
        })?,
    )?;
    // Les portraits de studio du jeu (`portraits.rs`) : prendre une place, où il en est, la rendre.
    m.set("portrait_ask", links.report(lua, |_, m, r, a| Ok(vec![Value::Integer(m.ask_portrait(r.number, integer_of(a.first()).unwrap_or(0), integer_of(a.get(1)).unwrap_or(0) as u8)?)]))?)?;
    m.set(
        "portrait_image",
        links.report(lua, |lua, m, _, a| {
            Ok(vec![match m.portrait(integer_of(a.first()).unwrap_or(0)) {
                None => Value::Nil,
                Some(None) => Value::Boolean(false),
                // Soixante-quatre bits : en texte, comme les natives les rendent.
                Some(Some(image)) => Value::String(lua.create_string(format!("0x{image:016x}")).map_err(|e| error_message(&e))?),
            }])
        })?,
    )?;
    m.set("portrait_leave", links.report(lua, |_, m, _, a| {
        m.leave_portrait(integer_of(a.first()).unwrap_or(0));
        Ok(vec![])
    })?)?;
    // Le volume de toute la musique du jeu (`SetMusicVolume`) : des décibels sous le sien, et un fondu en secondes.
    m.set(
        "music_volume",
        links.report(lua, |_, m, r, a| {
            let number = |v: Option<&Value>| match v {
                Some(Value::Number(n)) => Some(*n as f32),
                Some(Value::Integer(n)) => Some(*n as f32),
                _ => None,
            };
            let db = number(a.first()).filter(|d| d.is_finite()).ok_or("a volume in decibels is expected: 0 is the game's own, -99 is silent")?;
            let fade = match a.get(1) {
                None | Some(Value::Nil) => 0.0,
                v => number(v).filter(|f| f.is_finite() && *f >= 0.0).ok_or("the fade is a number of seconds, 0 or more")?,
            };
            match m.host.as_deref() {
                Some(host) => host.music_volume(&r.name, db.clamp(-100.0, 0.0), fade.min(60.0)).map(|()| vec![Value::Boolean(true)]),
                None => Err("no game host available".to_owned()),
            }
        })?,
    )?;
    // Le même, vers un repère de la carte (`SetBlipRoute`).
    m.set(
        "gps_blip",
        links.report(lua, |_, m, r, a| {
            let blip = integer_of(a.first()).and_then(|b| i32::try_from(b).ok()).filter(|b| *b != 0).ok_or("a blip is expected")?;
            let color = a.get(1).and_then(model_hash).unwrap_or(GPS_COLOR);
            match m.host.as_deref() {
                Some(host) => host.gps_blip(&r.name, blip, color).map(|()| Vec::new()),
                None => Err("no game host available".to_owned()),
            }
        })?,
    )?;
    // Le menu pause refusé, pour le tick (`DisableFrontendThisFrame`) ou jusqu'à la levée (`SetPauseMenuDisabled`).
    m.set(
        "pause_menu_off",
        links.report(lua, |_, m, r, a| {
            let flag = |i: usize| matches!(a.get(i), Some(Value::Boolean(true)));
            if let Some(host) = m.host.as_deref() {
                host.hud_hide(&r.name, crate::PAUSE_MENU_SLOT, flag(0), flag(1));
            }
            Ok(Vec::new())
        })?,
    )?;
    m.set("pause_menu", links.report(lua, |_, m, _, _| Ok(vec![Value::Boolean(m.host.as_deref().is_some_and(|h| h.pause_menu()))]))?)?;
    // Un programme du jeu coupé ou rendu (`SetGameScriptEnabled`) : son empreinte ou son nom.
    m.set(
        "game_script",
        links.report(lua, |_, m, r, a| {
            let program = a.first().and_then(model_hash).ok_or("a game program is expected: its name or its hash")?;
            let Some(Value::Boolean(enabled)) = a.get(1) else { return Err("true or false is expected".into()) };
            let Some(host) = m.host.as_deref() else { return Err("no game host available".into()) };
            host.game_script(&r.name, program, *enabled)?;
            Ok(Vec::new())
        })?,
    )?;
    // Un texte du jeu changé ou rendu (`SetGameText`) : son étiquette, par son nom ou son empreinte.
    m.set(
        "game_text",
        links.report(lua, |_, m, r, a| {
            let label = a.first().and_then(model_hash).ok_or("the label of a text of the game is expected: its name or its hash")?;
            let text = match a.get(1) {
                None | Some(Value::Nil) => None,
                Some(_) => Some(text(&a, 1, "a text, or nil to give back the one of the game")?),
            };
            let Some(host) = m.host.as_deref() else { return Err("no game host available".into()) };
            Ok(vec![Value::Boolean(host.game_text(&r.name, label, text.as_deref())?)])
        })?,
    )?;
    // Le numéro d'une couche du monde (`RequestIpl`), de son nom : MurmurHash3 de 128 bits, sa moitié basse.
    m.set(
        "layer_id",
        links.report(lua, |lua, _, _, a| {
            let name = text(&a, 0, "the name of a layer")?;
            let id = lua.create_string(format!("0x{:016X}", crate::hash::code64(name.as_bytes()))).map_err(|e| e.to_string())?;
            Ok(vec![Value::String(id)])
        })?,
    )?;
    m.set(
        "page_message",
        links.report(lua, |_, m, r, a| {
            let json = text(&a, 0, "JSON message")?;
            if let Some(host) = m.host.as_deref() {
                host.page_message(&r.name, &json);
            }
            Ok(Vec::new())
        })?,
    )?;
    // L'écran de chargement du serveur (`ShutdownLoadingScreenNui`, `SendLoadingScreenMessage`).
    m.set(
        "loadscreen_close",
        links.direct(lua, |_, m, _r, forced: bool| {
            if let Some(host) = m.host.as_deref() {
                host.loadscreen_close(forced);
            }
            Ok(())
        })?,
    )?;
    m.set(
        "loadscreen_message",
        links.report(lua, |_, m, _r, a| {
            let json = text(&a, 0, "JSON message")?;
            let shown = m.host.as_deref().is_some_and(|host| host.loadscreen_message(&json));
            Ok(vec![Value::Boolean(shown)])
        })?,
    )?;
    let marks = lua.create_table()?;
    for (rank, (name, _)) in MARKS.iter().enumerate() {
        marks.set(*name, mark(rank))?;
    }
    m.set("markers", marks)?;
    m.set("entity_ref", lua.create_function(|lua, number: i64| lua.create_userdata(EntityReference(number)))?)?;
    m.set("float_marker", lua.create_function(|lua, x: f64| lua.create_userdata(MarkFloat(x)))?)?;
    Ok(())
}

/// Le dossier d'une ressource et le chemin demandé dedans, vérifiés : le fichier ne sort pas du dossier.
fn resource_file(m: &Engine, r: &Resource, a: &[Value]) -> Result<Option<(Arc<Manifest>, String)>, String> {
    let resource = text(a, 0, "resource")?;
    let path = text(a, 1, "file path")?;
    if *resource != *r.name {
        m.may(r, &format!("access.files.{resource}"))?;
    }
    let Some(manifest) = m.catalog().manifest(&resource).cloned() else { return Ok(None) };
    match path_on(&path) {
        Some(own) => Ok(Some((manifest, own))),
        None => {
            m.rare_alert(&format!("chemin:{resource}:{path}"), || {
                format!("file '{path}' in {resource} rejected: paths must stay within the resource directory")
            });
            Ok(None)
        }
    }
}

/// Une liste pour le script.
fn sequence<T: IntoLua>(lua: &Lua, all: Vec<T>) -> Result<Value, String> {
    lua.create_sequence_from(all).map(Value::Table).map_err(|e| error_message(&e))
}

/// Les fonctions qui vérifient leurs arguments : à compte rendu, sous leur nom public.
fn public(lua: &Lua, links: &Links, server: bool) -> mlua::Result<Table> {
    let p = lua.create_table()?;
    super::voice::add(lua, links, &p, server)?;

    // Les ressources.
    p.set(
        "LoadResourceFile",
        links.report(lua, |lua, m, r, a| {
            let Some((manifest, path)) = resource_file(m, r, &a)? else { return Ok(vec![Value::Nil]) };
            if m.side == Side::Client && !manifest.client_files.contains(&path.to_lowercase()) {
                m.rare_alert(&format!("files:{}:{path}", manifest.name), || {
                    format!(
                        "{} LoadResourceFile: '{path}' is not listed in files {{ }} for {} and cannot be read on the client",
                        r.label, manifest.name
                    )
                });
                return Ok(vec![Value::Nil]);
            }
            // Dans la source du catalogue (le dossier, ou la mémoire du client).
            match m.catalog().source.read(&manifest.name, &manifest.folder, &path, MAX_FILE) {
                Ok(Some(bytes)) => Ok(vec![Value::String(lua.create_string(&*bytes).map_err(lua_error)?)]),
                Ok(None) => Ok(vec![Value::Nil]),
                Err(e) => Err(format!("LoadResourceFile: {e}")),
            }
        })?,
    )?;
    p.set(
        "GetResourceMetadata",
        links.report(lua, |lua, m, _, a| {
            let (resource, key) = (text(&a, 0, "resource")?, text(&a, 1, "key")?);
            let rank = integer_of(a.get(2)).unwrap_or(0);
            let catalog = m.catalog();
            let rank = usize::try_from(rank).ok();
            let value = catalog.manifest(&resource).and_then(|ma| ma.metadata(&key, rank?));
            Ok(vec![match value {
                Some(v) => string(lua, v)?,
                None => Value::Nil,
            }])
        })?,
    )?;
    p.set(
        "GetNumResourceMetadata",
        links.report(lua, |_, m, _, a| {
            let (resource, key) = (text(&a, 0, "resource")?, text(&a, 1, "key")?);
            let n = m.catalog().manifest(&resource).map_or(0, |ma| ma.metadata_count(&key));
            Ok(vec![Value::Integer(n as i64)])
        })?,
    )?;
    p.set(
        "GetResourceState",
        links.report(lua, |lua, m, _, a| {
            let resource = text(&a, 0, "resource")?;
            let state = match m.active(&resource).map(|r| r.state.get()) {
                Some(State::Startup) => "starting",
                Some(State::Running) => "started",
                Some(State::Stopping | State::Stopped) => "stopping",
                None if m.catalog().manifest(&resource).is_some() => "stopped",
                None => "missing",
            };
            Ok(vec![string(lua, state)?])
        })?,
    )?;
    // Le vestiaire du jeu ([`crate::clothes`]) : ses places, puis les pièces d'une place, à donner à `SetPedClothes`.
    p.set("GetClothesSlots", links.report(lua, |lua, _, _, _| sequence(lua, crate::clothes::slots()).map(|t| vec![t]))?)?;
    p.set(
        "GetClothesCatalog",
        links.report(lua, |lua, _, _, a| {
            let slot = text(&a, 0, "slot")?;
            let pieces: Vec<_> = crate::clothes::list().iter().filter(|p| p.slot.eq_ignore_ascii_case(&slot)).collect();
            if pieces.is_empty() {
                return Err(format!("unknown slot '{slot}': see GetClothesSlots()"));
            }
            let table = |piece: &crate::clothes::Piece| -> mlua::Result<Table> {
                let e = lua.create_table_with_capacity(0, 6)?;
                e.raw_set("model", piece.model)?;
                e.raw_set("color", piece.color)?;
                e.raw_set("gender", piece.gender())?;
                e.raw_set("state", i64::from(piece.state))?;
                e.raw_set("kits", lua.create_sequence_from(piece.kits.iter().map(|&k| i64::from(k)))?)?;
                e.raw_set("names", lua.create_sequence_from(piece.kits.iter().map(|&k| crate::clothes::name_of(k, piece.state).unwrap_or_default()))?)?;
                Ok(e)
            };
            let all = pieces.into_iter().map(table).collect::<mlua::Result<Vec<_>>>().map_err(|e| error_message(&e))?;
            sequence(lua, all).map(|t| vec![t])
        })?,
    )?;
    // Les lieux nommés de la carte, tous ou ceux d'une catégorie ; leur nom dans la langue demandée, à défaut celle du joueur.
    p.set(
        "GetPlaceCatalog",
        links.report(lua, |lua, m, _, a| {
            let optional = |at: usize, what: &str| if matches!(a.get(at), None | Some(Value::Nil)) { Ok(None) } else { text(&a, at, what).map(Some) };
            let (category, language) = (optional(0, "category")?, optional(1, "language")?);
            let language = language.as_deref().or(m.settings.language.as_deref()).unwrap_or(crate::player_language::DEFAULT);
            let chosen: Vec<_> = crate::models::places().iter().filter(|p| category.as_deref().is_none_or(|c| p.category == c)).collect();
            if chosen.is_empty() {
                let known: std::collections::BTreeSet<&str> = crate::models::places().iter().map(|p| p.category).collect();
                return Err(format!("unknown category '{}': expected {}", category.unwrap_or_default(), known.into_iter().collect::<Vec<_>>().join(", ")));
            }
            let table = |place: &crate::models::Place| -> mlua::Result<Table> {
                let vector = |[x, y, z]: [f32; 3]| Value::Vector(mlua::Vector::new(x, y, z));
                let e = lua.create_table_with_capacity(0, 5)?;
                e.raw_set("name", place.name)?;
                e.raw_set("label", place.label(language))?;
                e.raw_set("category", place.category)?;
                e.raw_set("coords", vector(place.spots[0]))?;
                e.raw_set("spots", lua.create_sequence_from(place.spots.iter().map(|&s| vector(s)))?)?;
                Ok(e)
            };
            let all = chosen.into_iter().map(table).collect::<mlua::Result<Vec<_>>>().map_err(|e| error_message(&e))?;
            sequence(lua, all).map(|t| vec![t])
        })?,
    )?;
    // Les places où le jeu gare un véhicule, autour d'un point, la plus proche d'abord.
    p.set(
        "GetParkingSpots",
        links.report(lua, |lua, _, _, a| {
            let (at, radius) = around(&a)?;
            let table = |spot: crate::models::Parking| -> mlua::Result<Table> {
                let e = lua.create_table_with_capacity(0, 3)?;
                e.raw_set("coords", Value::Vector(mlua::Vector::new(spot.at[0], spot.at[1], spot.at[2])))?;
                e.raw_set("heading", spot.heading)?;
                e.raw_set("kind", spot.kind)?;
                Ok(e)
            };
            let all = crate::models::parking(at, radius).into_iter().map(table).collect::<mlua::Result<Vec<_>>>().map_err(|e| error_message(&e))?;
            sequence(lua, all).map(|t| vec![t])
        })?,
    )?;
    // Les portes de la carte, par leur empreinte (`doors.rs`) : au serveur, pour tous les joueurs ; chez un joueur, pour lui. `nil` la rend au jeu, et l'autre
    // battant de la même entrée suit, sauf `true` en troisième argument.
    let door = |a: &[Value]| a.first().and_then(model_hash).ok_or("argument 1 (door): the hash of a door is expected, as GetDoors gives it");
    p.set(
        "SetDoorLocked",
        links.report(lua, move |_, m, r, a| {
            let wish = match a.get(1) {
                None | Some(Value::Nil) => None,
                Some(Value::Boolean(locked)) => Some(*locked),
                Some(Value::Integer(locked)) => Some(*locked != 0),
                other => return Err(format!("argument 2 (locked): true, false or nil is expected, got {}", name_kind(other))),
            };
            m.set_door(super::flow::By::Resource(&r.name), r.number, door(&a)?, wish.map(|locked| if locked { Wish::Locked } else { Wish::Unlocked }), a.get(2) == Some(&Value::Boolean(true)))?;
            Ok(vec![])
        })?,
    )?;
    p.set(
        "SetDoorOpen",
        links.report(lua, move |_, m, r, a| {
            let ratio = match a.get(1) {
                None | Some(Value::Nil) => None,
                Some(Value::Integer(ratio)) => Some(*ratio as f32),
                Some(Value::Number(ratio)) => Some(*ratio as f32),
                other => return Err(format!("argument 2 (ratio): a number or nil is expected, got {}", name_kind(other))),
            };
            if ratio.is_some_and(|ratio| !(-1.0..=1.0).contains(&ratio)) {
                return Err("argument 2 (ratio): from -1.0 to 1.0, 0.0 is closed".to_owned());
            }
            m.set_door(super::flow::By::Resource(&r.name), r.number, door(&a)?, ratio.map(Wish::Open), a.get(2) == Some(&Value::Boolean(true)))?;
            Ok(vec![])
        })?,
    )?;
    p.set("IsDoorLocked", links.report(lua, move |_, m, _, a| Ok(vec![Value::Boolean(m.door_locked(door(&a)?)?)]))?)?;
    // Les portes autour d'un point, la plus proche d'abord.
    p.set(
        "GetDoors",
        links.report(lua, |lua, _, _, a| {
            let (at, radius) = around(&a)?;
            let table = |door: &crate::models::Door| -> mlua::Result<Table> {
                let e = lua.create_table_with_capacity(0, 5)?;
                let hash = |h: u32| Value::Integer((h as i32).into());
                e.raw_set("hash", hash(door.hash))?;
                if let Some([x, y, z]) = door.at {
                    e.raw_set("coords", Value::Vector(mlua::Vector::new(x, y, z)))?;
                }
                e.raw_set("kind", door.kind)?;
                e.raw_set("pair", door.pair.map(hash))?;
                e.raw_set("layer", door.layer)?;
                Ok(e)
            };
            let all = crate::models::doors_near(at, radius).into_iter().map(table).collect::<mlua::Result<Vec<_>>>().map_err(|e| error_message(&e))?;
            sequence(lua, all).map(|t| vec![t])
        })?,
    )?;
    // Les pièces qui vont sur une arme, par emplacement : de quoi écrire une armurerie.
    p.set(
        "GetWeaponComponents",
        links.report(lua, |lua, m, _, a| {
            let weapon = a.first().and_then(model_hash).ok_or(A_WEAPON)?;
            let language = if matches!(a.get(1), None | Some(Value::Nil)) { None } else { Some(text(&a, 1, "language")?) };
            let language = language.as_deref().or(m.settings.language.as_deref()).unwrap_or(crate::player_language::DEFAULT);
            let table = |part: &crate::models::WeaponPart| -> mlua::Result<Table> {
                let e = lua.create_table_with_capacity(0, 6)?;
                e.raw_set("hash", Value::Integer((part.hash as i32).into()))?;
                e.raw_set("name", Some(part.name).filter(|n| !n.is_empty()))?;
                e.raw_set("label", part.label(language))?;
                e.raw_set("slot", part.slot)?;
                e.raw_set("original", part.original)?;
                if !part.needs.is_empty() {
                    e.raw_set("needs", lua.create_sequence_from(part.needs.split(' '))?)?;
                }
                Ok(e)
            };
            let all = crate::models::weapon_parts(weapon).iter().map(table).collect::<mlua::Result<Vec<_>>>().map_err(|e| error_message(&e))?;
            sequence(lua, all).map(|t| vec![t])
        })?,
    )?;
    // Ce qui se peint sur une arme, zone par zone.
    p.set(
        "GetWeaponFinishZones",
        links.report(lua, |lua, m, _, a| {
            let weapon = a.first().and_then(model_hash).ok_or(A_WEAPON)?;
            let language = if matches!(a.get(1), None | Some(Value::Nil)) { None } else { Some(text(&a, 1, "language")?) };
            let language = language.as_deref().or(m.settings.language.as_deref()).unwrap_or(crate::player_language::DEFAULT);
            let table = |(name, label)| -> mlua::Result<Table> {
                let e = lua.create_table_with_capacity(0, 2)?;
                e.raw_set("name", name)?;
                e.raw_set("label", label)?;
                Ok(e)
            };
            let all = crate::models::finish_zones(weapon, language).into_iter().map(table).collect::<mlua::Result<Vec<_>>>().map_err(|e| error_message(&e))?;
            sequence(lua, all).map(|t| vec![t])
        })?,
    )?;
    // Les couleurs, métaux, bois et camouflages d'une zone, chacun avec la pièce à donner.
    p.set(
        "GetWeaponFinishes",
        links.report(lua, |lua, m, _, a| {
            let weapon = a.first().and_then(model_hash).ok_or(A_WEAPON)?;
            let zone = text(&a, 1, "zone")?;
            let language = if matches!(a.get(2), None | Some(Value::Nil)) { None } else { Some(text(&a, 2, "language")?) };
            let language = language.as_deref().or(m.settings.language.as_deref()).unwrap_or(crate::player_language::DEFAULT);
            let table = |(finish, hash, name): (&crate::models::WeaponFinish, u32, &'static str)| -> mlua::Result<Table> {
                let e = lua.create_table_with_capacity(0, 5)?;
                e.raw_set("hash", Value::Integer((hash as i32).into()))?;
                e.raw_set("name", Some(name).filter(|n| !n.is_empty()))?;
                e.raw_set("label", finish.label(language))?;
                e.raw_set("kind", finish.kind)?;
                e.raw_set("color", Some(finish.color).filter(|c| !c.is_empty()))?;
                Ok(e)
            };
            let all = crate::models::weapon_finishes(weapon, &zone).into_iter().map(table).collect::<mlua::Result<Vec<_>>>().map_err(|e| error_message(&e))?;
            sequence(lua, all).map(|t| vec![t])
        })?,
    )?;
    // Les tenues d'un modèle de personnage, à donner à `SetPedOutfit` : un nom, ou une empreinte signée comme celle de `GetHashKey`.
    p.set(
        "GetModelOutfits",
        links.report(lua, |lua, _, _, a| {
            let model = a.first().and_then(model_hash).ok_or("argument 1 (model): the name or the hash of a character model is expected")?;
            let outfit = |o| match o {
                crate::models::Outfit::Name(name) => string(lua, &name),
                crate::models::Outfit::Hash(hash) => Ok(Value::Integer((hash as i32).into())),
            };
            sequence(lua, crate::models::outfits(model).into_iter().map(outfit).collect::<Result<Vec<_>, _>>()?).map(|t| vec![t])
        })?,
    )?;
    // Démarrer ou arrêter une ressource, chez le serveur et chez chaque joueur : vrai si elle est dans l'état demandé.
    if server {
        p.set(
            "StartResource",
            links.report(lua, |_, m, r, a| {
                let resource = text(&a, 0, "resource")?;
                m.may(r, &format!("access.resources.{resource}"))?;
                let good = m.active(&resource).is_some() || m.start(&resource).map_err(|e| m.output.alert(&e)).is_ok();
                Ok(vec![Value::Boolean(good)])
            })?,
        )?;
        p.set(
            "StopResource",
            links.report(lua, |_, m, r, a| {
                let resource = text(&a, 0, "resource")?;
                m.may(r, &format!("access.resources.{resource}"))?;
                let there = m.active(&resource).is_some();
                if there {
                    m.stop(&resource);
                }
                Ok(vec![Value::Boolean(there)])
            })?,
        )?;
    }
    p.set(
        "GetResourceByFindIndex",
        links.report(lua, |lua, m, _, a| {
            let rank = integer(&a, 0, "index")?;
            let catalog = m.catalog();
            let name = usize::try_from(rank).ok().and_then(|r| catalog.manifests.keys().nth(r));
            Ok(vec![match name {
                Some(n) => string(lua, n)?,
                None => Value::Nil,
            }])
        })?,
    )?;
    p.set(
        "GetResourcePath",
        links.report(lua, |lua, m, _, a| {
            let resource = text(&a, 0, "resource")?;
            Ok(vec![match m.catalog().manifest(&resource) {
                Some(ma) => string(lua, &ma.folder.to_string_lossy())?,
                None => Value::Nil,
            }])
        })?,
    )?;

    // Les convars.
    p.set(
        "GetConvar",
        links.report(lua, |lua, m, _, a| {
            let name = text(&a, 0, "convar name")?;
            Ok(vec![match m.convar(&name) {
                Some(v) => string(lua, &v)?,
                None => a.get(1).cloned().unwrap_or(Value::Nil),
            }])
        })?,
    )?;
    p.set(
        "GetConvarInt",
        links.report(lua, |_, m, _, a| {
            let name = text(&a, 0, "convar name")?;
            let read_back = m.convar(&name).and_then(|v| match v.trim() {
                "true" => Some(1),
                "false" => Some(0),
                t => t.parse::<i64>().ok().or_else(|| t.parse::<f64>().ok().map(|r| r as i64)),
            });
            Ok(vec![match read_back {
                Some(n) => Value::Integer(n),
                None => a.get(1).cloned().unwrap_or(Value::Integer(0)),
            }])
        })?,
    )?;
    p.set(
        "GetConvarFloat",
        links.report(lua, |_, m, _, a| {
            let name = text(&a, 0, "convar name")?;
            Ok(vec![match m.convar(&name).and_then(|v| v.trim().parse::<f64>().ok()) {
                Some(n) => Value::Number(n),
                None => a.get(1).cloned().unwrap_or(Value::Number(0.0)),
            }])
        })?,
    )?;
    p.set(
        "GetConvarBool",
        links.report(lua, |_, m, _, a| {
            let name = text(&a, 0, "convar name")?;
            let read_back = m.convar(&name).and_then(|v| match v.trim().to_lowercase().as_str() {
                "true" | "1" | "yes" | "on" => Some(true),
                "false" | "0" | "no" | "off" => Some(false),
                _ => None,
            });
            Ok(vec![match read_back {
                Some(b) => Value::Boolean(b),
                None => a.get(1).cloned().unwrap_or(Value::Boolean(false)),
            }])
        })?,
    )?;

    if server {
        server_public(lua, links, &p)?;
    } else {
        // Côté client : le joueur de ce PC a l'indice 0 ; un autre a pour indice son numéro sur le serveur, tant qu'il est présent ici.
        let present = |m: &Engine, player: i64| m.host.as_deref().and_then(|h| h.other_players().into_iter().find(|p| i64::from(p.0) == player));
        p.set(
            "GetActivePlayers",
            links.report(lua, |lua, m, _, _| {
                let me = m.local_player.as_ref().map_or(0, |j| i64::from(j.index));
                let others = m.host.as_deref().map(|h| h.other_players()).unwrap_or_default();
                let list = lua.create_sequence_from(std::iter::once(me).chain(others.into_iter().map(|p| i64::from(p.0))));
                Ok(vec![Value::Table(list.map_err(|e| e.to_string())?)])
            })?,
        )?;
        // La langue de ce joueur-ci. Celle d'un autre n'est connue que du serveur.
        p.set(
            "GetPlayerLanguage",
            links.report(lua, |lua, m, _, a| {
                if !a.first().is_none_or(Value::is_nil) && player_number(&a) != Some(m.server_id.get()) {
                    return Err("GetPlayerLanguage: on the client, only the language of this player is known: call it without an argument".to_owned());
                }
                Ok(vec![string(lua, m.settings.language.as_deref().unwrap_or(crate::player_language::DEFAULT))?])
            })?,
        )?;
        // La touche d'une commande en ce moment : ce que le joueur lit, puis son nom pour `RegisterKeyMapping`, s'il en a un.
        p.set(
            "GetKeyMappingKey",
            links.report(lua, |lua, m, _, a| {
                let (command, device) = (text(&a, 0, "command")?, text(&a, 1, "device")?);
                let on = crate::keyboard::device_named(&device)
                    .map_err(|_| format!("GetKeyMappingKey: '{device}' is not supported ('keyboard', 'mouse_button', 'mouse_wheel' and 'pad_digitalbutton' are)"))?;
                let Some(key) = m.key_of(&command, on) else { return Ok(no_answer(2)) };
                let name = crate::keyboard::name(key).map_or(Ok(Value::Nil), |n| string(lua, &n))?;
                Ok(vec![string(lua, &m.host.as_deref().map(|h| h.key_label(key)).unwrap_or_default())?, name])
            })?,
        )?;
        // Un avertissement de l'équipe, lu : la ressource qui l'a montré le dit.
        p.set(
            "ConfirmWarning",
            links.report(lua, |_, m, _, a| {
                let id = u32::try_from(integer(&a, 0, "warning ID")?);
                Ok(vec![Value::Boolean(id.is_ok_and(|id| m.confirm_warning(id)))])
            })?,
        )?;
        // Le numéro d'une entité partagée : le même au serveur et chez chaque joueur ; 0 quand elle n'existe que dans mon jeu.
        p.set(
            "NetworkGetNetworkIdFromEntity",
            links.report(lua, |_, m, _, a| {
                let reference = m.entities.borrow_mut().reference(integer(&a, 0, "entity")?);
                let id = reference.and_then(|r| m.host.as_deref()?.network_id(r));
                Ok(vec![Value::Integer(id.unwrap_or(0))])
            })?,
        )?;
        p.set(
            "NetworkGetEntityFromNetworkId",
            links.report(lua, |_, m, _, a| {
                let id = integer(&a, 0, "network ID")?;
                let reference = m.host.as_deref().and_then(|h| h.network_entity(id));
                Ok(vec![Value::Integer(reference.map_or(0, |r| m.entities.borrow_mut().number(r)))])
            })?,
        )?;
        // Pour les autres joueurs : partagée, simulée ici ou par qui, reprise.
        p.set(
            "NetworkGetEntityIsNetworked",
            links.report(lua, |_, m, _, a| {
                let reference = m.entities.borrow_mut().reference(integer(&a, 0, "entity")?);
                Ok(vec![Value::Boolean(reference.and_then(|r| m.host.as_deref()?.network_id(r)).is_some())])
            })?,
        )?;
        p.set(
            "NetworkRegisterEntityAsNetworked",
            links.report(lua, |_, m, r, a| {
                m.share_entity(r, integer(&a, 0, "entity")?);
                Ok(vec![])
            })?,
        )?;
        for (name, asks) in [("NetworkHasControlOfEntity", false), ("NetworkRequestControlOfEntity", true)] {
            p.set(
                name,
                links.report(lua, move |_, m, _, a| {
                    let reference = m.entities.borrow_mut().reference(integer(&a, 0, "entity")?);
                    let (Some(host), Some(e)) = (m.host.as_deref(), reference) else { return Ok(vec![Value::Boolean(false)]) };
                    let mine = host.entity_exists(e) && host.simulates(e);
                    if asks && !mine {
                        host.request_control(e);
                    }
                    Ok(vec![Value::Boolean(mine)])
                })?,
            )?;
        }
        p.set(
            "NetworkGetEntityOwner",
            links.report(lua, move |_, m, _, a| {
                let reference = m.entities.borrow_mut().reference(integer(&a, 0, "entity")?);
                let (Some(host), Some(e)) = (m.host.as_deref(), reference) else { return Ok(vec![Value::Integer(-1)]) };
                let local = m.local_player.as_ref().map_or(0, |j| i64::from(j.index));
                Ok(vec![Value::Integer(match host.entity_owner(e) {
                    Some(number) => present(m, i64::from(number)).map_or(-1, |p| i64::from(p.0)),
                    None if host.entity_exists(e) => local,
                    None => -1,
                })])
            })?,
        )?;
        p.set(
            "GetEntityScript",
            links.report(lua, |lua, m, _, a| {
                let reference = m.entities.borrow_mut().reference(integer(&a, 0, "entity")?);
                let hash = reference.and_then(|r| m.host.as_deref()?.entity_script(r));
                let name = hash.and_then(|h| m.active_resources.borrow().iter().map(|r| r.name.clone()).find(|n| crate::hash::joaat(n.as_bytes()) == h));
                Ok(vec![name.map_or(Ok(Value::Nil), |n| string(lua, &n))?])
            })?,
        )?;
        p.set(
            "NetworkDoesNetworkIdExist",
            links.report(lua, |_, m, _, a| {
                let id = integer(&a, 0, "network ID")?;
                Ok(vec![Value::Boolean(m.host.as_deref().and_then(|h| h.network_entity(id)).is_some())])
            })?,
        )?;
        p.set(
            "NetworkIsPlayerActive",
            links.report(lua, move |_, m, _, a| {
                let player = integer(&a, 0, "player")?;
                let local = m.local_player.as_ref().map_or(0, |j| i64::from(j.index));
                Ok(vec![Value::Boolean(player == local || present(m, player).is_some())])
            })?,
        )?;
        p.set(
            "GetPlayerPed",
            links.report(lua, move |_, m, _, a| {
                let other = present(m, integer(&a, 0, "player")?);
                Ok(vec![Value::Integer(other.map_or(0, |p| m.entities.borrow_mut().number(p.1)))])
            })?,
        )?;
        p.set(
            "NetworkGetPlayerIndexFromPed",
            links.report(lua, |_, m, _, a| {
                let ped = integer(&a, 0, "ped")?;
                let reference = m.entities.borrow_mut().reference(ped);
                let others = m.host.as_deref().map(|h| h.other_players()).unwrap_or_default();
                let found = others.into_iter().find(|p| Some(p.1) == reference && p.1 != [0, 0]);
                Ok(vec![Value::Integer(found.map_or(-1, |p| i64::from(p.0)))])
            })?,
        )?;
        p.set(
            "GetPlayerServerId",
            links.report(lua, move |_, m, _, a| {
                let player = integer(&a, 0, "player")?;
                let local = m.local_player.as_ref().map_or(0, |j| i64::from(j.index));
                let number = if player == local || player == -1 { i64::from(m.server_id.get()) } else { present(m, player).map_or(0, |p| i64::from(p.0)) };
                Ok(vec![Value::Integer(number)])
            })?,
        )?;
        p.set(
            "GetPlayerFromServerId",
            links.report(lua, move |_, m, _, a| {
                let number = integer(&a, 0, "server ID")?;
                let local = m.local_player.as_ref().map_or(0, |j| i64::from(j.index));
                let me = i64::from(m.server_id.get());
                Ok(vec![Value::Integer(if number != 0 && number == me { local } else { present(m, number).map_or(-1, |p| i64::from(p.0)) })])
            })?,
        )?;
        p.set(
            "GetPlayerName",
            links.report(lua, |lua, m, _, a| {
                let player = integer(&a, 0, "player")?;
                Ok(vec![match &m.local_player {
                    Some(j) if player == i64::from(j.index) || player == -1 => string(lua, &j.name)?,
                    _ => match u32::try_from(player).ok().and_then(|n| m.shared_name(n)) {
                        Some(name) => to_lua(lua, &name, None, &|_| {}).map_err(|e| e.to_string())?,
                        None => Value::Nil,
                    },
                }])
            })?,
        )?;
    }
    Ok(p)
}

fn server_public(lua: &Lua, links: &Links, p: &Table) -> mlua::Result<()> {
    p.set(
        "SaveResourceFile",
        links.report(lua, |_, m, r, a| {
            let Some((manifest, path)) = resource_file(m, r, &a)? else {
                return Ok(vec![Value::Boolean(false)]);
            };
            let Some(Value::String(data)) = a.get(2) else {
                return Err("argument 3 (data): a string is expected".to_owned());
            };
            let data = data.as_bytes();
            // Le quatrième argument : la longueur à écrire (-1 ou rien : tout).
            let length = integer_of(a.get(3)).and_then(|n| usize::try_from(n).ok());
            let length = length.map_or(data.len(), |n| n.min(data.len()));
            if length as u64 > MAX_FILE {
                return Err(format!("SaveResourceFile: data exceeds {} MiB", MAX_FILE >> 20));
            }
            // (Le serveur seul écrit, et toujours dans un dossier : des ressources reçues en mémoire n'en ont pas.)
            if m.catalog().source.in_memory() {
                return Ok(vec![Value::Boolean(false)]);
            }
            let complete = manifest.folder.join(&path);
            if !crate::source::under_folder(&manifest.folder, &complete) {
                return Ok(vec![Value::Boolean(false)]);
            }
            let written = crate::whole::write_at_once(&complete, &data[..length]);
            if let Err(e) = &written {
                m.rare_alert(&format!("ecrire:{}:{path}", manifest.name), || {
                    format!("{} SaveResourceFile: could not write '{path}' in {}: {e}", r.label, manifest.name)
                });
            }
            Ok(vec![Value::Boolean(written.is_ok())])
        })?,
    )?;
    for (name, replicated) in [("SetConvar", false), ("SetConvarReplicated", true), ("SetConvarServerInfo", false)] {
        p.set(
            name,
            links.report(lua, move |_, m, r, a| {
                let (convar, value) = (text(&a, 0, "convar name")?, text(&a, 1, "value")?);
                m.may(r, &format!("access.convars.{convar}"))?;
                if let Some(why) = m.convar_excess(&convar, &value, replicated) {
                    return Err(why);
                }
                m.place_convar(&convar, &value, replicated);
                Ok(Vec::new())
            })?,
        )?;
    }

    // Les joueurs. Un numéro inconnu rend nil, zéro ou faux.
    p.set(
        "GetPlayerName",
        links.report(lua, |lua, m, _, a| {
            Ok(vec![match player_number(&a).and_then(|n| m.player(n)) {
                Some(j) => string(lua, &j.name)?,
                None => Value::Nil,
            }])
        })?,
    )?;
    p.set(
        "GetNumPlayerIdentifiers",
        links.report(lua, |_, m, _, a| {
            Ok(vec![Value::Integer(player_of(m, &a).map_or(0, |j| j.identifiers.len() as i64))])
        })?,
    )?;
    p.set(
        "GetPlayerIdentifier",
        links.report(lua, |lua, m, _, a| {
            let rank = integer_of(a.get(1)).and_then(|r| usize::try_from(r).ok()).unwrap_or(0);
            let identifier = player_of(m, &a).and_then(|j| j.identifiers.get(rank).cloned());
            Ok(vec![match identifier {
                Some(i) => string(lua, &i)?,
                None => Value::Nil,
            }])
        })?,
    )?;
    p.set(
        "GetPlayerIdentifiers",
        links.report(lua, |lua, m, _, a| {
            let identifiers = player_of(m, &a).map(|j| j.identifiers).unwrap_or_default();
            Ok(vec![Value::Table(lua.create_sequence_from(identifiers).map_err(lua_error)?)])
        })?,
    )?;
    p.set(
        "GetPlayerIdentifierByType",
        links.report(lua, |lua, m, _, a| {
            let prefix = format!("{}:", text(&a, 1, "identifier type")?);
            let identifier =
                player_of(m, &a).and_then(|j| j.identifiers.into_iter().find(|i| i.starts_with(&prefix)));
            Ok(vec![match identifier {
                Some(i) => string(lua, &i)?,
                None => Value::Nil,
            }])
        })?,
    )?;
    p.set(
        "GetPlayerEndpoint",
        links.report(lua, |lua, m, _, a| {
            Ok(vec![match player_number(&a).and_then(|n| m.player(n)) {
                // Son adresse, sans le port ; celle de ce PC en solo, où personne n'en donne.
                Some(j) => string(lua, j.identifiers.iter().find_map(|i| i.strip_prefix("ip:")).unwrap_or("127.0.0.1"))?,
                None => Value::Nil,
            }])
        })?,
    )?;
    p.set(
        "GetPlayerLanguage",
        links.report(lua, |lua, m, _, a| {
            let language = player_number(&a).and_then(|n| m.player(n)).map(|j| j.language);
            Ok(vec![string(lua, language.as_deref().unwrap_or(crate::player_language::DEFAULT))?])
        })?,
    )?;
    p.set(
        "GetPlayerPing",
        links.report(lua, |_, m, _, a| {
            let trip = player_number(&a).and_then(|id| {
                m.connection(id)?;
                m.transport.borrow().as_ref()?.player_rtt(id)
            });
            // Conserver zéro pour le solo, les inconnus et les sessions en reprise.
            let ms = trip.map_or(0, |d| d.as_nanos().div_ceil(1_000_000).clamp(1, i64::MAX as u128) as i64);
            Ok(vec![Value::Integer(ms)])
        })?,
    )?;
    p.set(
        "DoesPlayerExist",
        links.report(lua, |_, m, _, a| Ok(vec![Value::Boolean(player_of(m, &a).is_some())]))?,
    )?;
    // La liste de droits du serveur (`rights.rs`). En solo, le joueur a tous les droits ; un
    // objet qui n'est pas un texte n'est permis à personne d'autre.
    p.set(
        "IsPlayerAceAllowed",
        links.report(lua, |_, m, _, a| {
            let object = text(&a, 1, "object").ok();
            Ok(vec![Value::Boolean(player_number(&a).is_some_and(|n| m.allowed_player(n, object.as_deref())))])
        })?,
    )?;
    p.set(
        "IsPrincipalAceAllowed",
        links.report(lua, |_, m, _, a| {
            let (principal, object) = (text(&a, 0, "principal")?, text(&a, 1, "object")?);
            Ok(vec![Value::Boolean(m.rights.borrow().allowed(&[principal], &object))])
        })?,
    )?;
    p.set(
        "GetPlayerFromIndex",
        links.report(lua, |lua, m, _, a| {
            let rank = integer(&a, 0, "index")?;
            let numbers = m.players_numbers();
            Ok(vec![match usize::try_from(rank).ok().and_then(|r| numbers.get(r)) {
                Some(n) => string(lua, &n.to_string())?,
                None => Value::Nil,
            }])
        })?,
    )?;
    p.set(
        "DropPlayer",
        links.report(lua, |_, m, r, a| {
            let reason = match a.get(1) {
                None | Some(Value::Nil) => "kicked by the server".to_owned(),
                Some(_) => text(&a, 1, "reason")?,
            };
            m.may(r, "access.players")?;
            if let Some(n) = player_number(&a) {
                m.kick(n, &reason, Some(&r.name));
            }
            Ok(Vec::new())
        })?,
    )?;

    // Une mission peut attendre la sauvegarde sans bloquer les autres scripts sur un accès disque.
    p.set(
        "GetResourceKvpStatus",
        links.report(lua, |lua, m, r, _| Ok(vec![string(lua, m.kvp.status(&r.name))?]))?,
    )?;

    // L'instance appartient à la connexion. La lecture reflète la demande du script dès son retour.
    p.set(
        "GetPlayerRoutingBucket",
        links.report(lua, |_, m, _, a| {
            let instance = player_number(&a).and_then(|id| m.connection(id)).and_then(|j| m.groups.borrow().instance(j));
            Ok(vec![Value::Integer(i64::from(instance.unwrap_or(0)))])
        })?,
    )?;
    p.set(
        "SetPlayerRoutingBucket",
        links.report(lua, |_, m, _, a| {
            let id = u32::try_from(integer(&a, 0, "player")?).map_err(|_| "player ID out of range")?;
            let instance = u32::try_from(integer(&a, 1, "instance")?).map_err(|_| "instance out of range")?;
            let j = m.connection(id).ok_or("player not connected")?;
            m.set_instance(j, instance);
            Ok(Vec::new())
        })?,
    )?;

    // Une étape de mission vérifie la position, l'âge et l'état du même relevé.
    p.set(
        "GetPlayerPoseSample",
        links.report(lua, |_, m, _, a| {
            let sample = player_number(&a).and_then(|id| {
                let instance = m.groups.borrow().instance(m.connection(id)?)?;
                m.sync()?.player_sample(id).filter(|s| s.instance == instance)
            });
            let Some(s) = sample else { return Ok(no_answer(5)) };
            let [x, y, z] = s.position;
            Ok(vec![
                Value::Vector(mlua::Vector::new(x, y, z)),
                Value::Integer(s.time_us as i64),
                Value::Integer(i64::from(s.epoch)),
                Value::Integer(i64::from(s.sequence)),
                Value::Boolean(s.alive),
            ])
        })?,
    )?;

    // Pour les lignes de course, conserver l'heure de capture de la position et son mandat.
    p.set(
        "GetPlayerDriverSample",
        links.report(lua, |_, m, _, a| {
            let sample = player_number(&a).and_then(|id| {
                let instance = m.groups.borrow().instance(m.connection(id)?)?;
                m.sync()?.driver_sample(id).filter(|s| s.instance == instance)
            });
            let Some(s) = sample else { return Ok(no_answer(5)) };
            let [x, y, z] = s.position;
            Ok(vec![
                Value::Integer(s.vehicle),
                Value::Vector(mlua::Vector::new(x, y, z)),
                Value::Integer(s.time_us as i64),
                Value::Integer(i64::from(s.epoch)),
                Value::Integer(i64::from(s.sequence)),
            ])
        })?,
    )?;

    // Les entités synchronisées, lues dans l'état publié par la synchronisation.
    // Sans synchronisation ou pour un numéro inconnu : 0, faux, un vecteur nul, 0.0 ou -1, sans erreur.
    p.set(
        "GetPlayerPed",
        links.report(lua, |_, m, _, a| {
            let ped = player_number(&a).and_then(|n| m.sync()?.ped(n));
            Ok(vec![Value::Integer(ped.unwrap_or(0))])
        })?,
    )?;
    p.set(
        "DoesEntityExist",
        links.report(lua, |_, m, _, a| Ok(vec![Value::Boolean(entity_of(m, &a).is_some())]))?,
    )?;
    p.set(
        "GetEntityCoords",
        links.report(lua, |_, m, _, a| {
            let [x, y, z] = entity_of(m, &a).map_or([0.0; 3], |e| e.position);
            Ok(vec![Value::Vector(mlua::Vector::new(x, y, z))])
        })?,
    )?;
    p.set(
        "GetEntityHeading",
        links.report(lua, |_, m, _, a| {
            Ok(vec![Value::Number(entity_of(m, &a).map_or(0.0, |e| f64::from(e.heading_degrees)))])
        })?,
    )?;
    // Un véhicule ou un personnage du serveur : le modèle, la place (trois nombres ou un vecteur), le cap en degrés. Les derniers arguments (réseau,
    // mission) sont sans effet. `CreateVehicleServerSetter` : le genre du véhicule en deuxième, lu dans le modèle ; `CreatePed` : le genre du personnage en premier, de même.
    for (name, first, skip) in [("CreateVehicle", 0, 0), ("CreateVehicleServerSetter", 0, 1), ("CreatePed", 1, 0)] {
        p.set(
            name,
            links.report(lua, move |_, m, r, a| {
                if first == 1 && matches!(a.first(), Some(Value::String(_))) {
                    return Err("argument 1 (pedType): a number is expected, then the model".to_owned());
                }
                let a = a.get(first..).unwrap_or_default();
                let model = a.first().and_then(model_hash).ok_or_else(|| format!("argument {} (model): a model name or its hash is expected", 1 + first))?;
                let rest = a.get(1 + skip..).unwrap_or_default();
                let number = |i: usize| match rest.get(i) {
                    Some(Value::Integer(n)) => Ok(*n as f32),
                    Some(Value::Number(x)) => Ok(*x as f32),
                    other => Err(format!("argument {}: a number is expected, got {}", i + 2 + first + skip, name_kind(other))),
                };
                let (position, next) = match rest.first() {
                    Some(Value::Vector(v)) => ([v.x(), v.y(), v.z()], 1),
                    _ => ([number(0)?, number(1)?, number(2)?], 3),
                };
                let heading = if rest.get(next).is_none_or(Value::is_nil) { 0.0 } else { number(next)? };
                Ok(vec![Value::Integer(if first == 1 { m.create_ped(r, model, position, heading)? } else { m.create_vehicle(r, model, position, heading)? })])
            })?,
        )?;
    }
    // Un objet du serveur : le modèle et la place, trois nombres ou un vecteur. Les derniers arguments (réseau, mission, porte) sont sans effet.
    for name in ["CreateObject", "CreateObjectNoOffset"] {
        p.set(
            name,
            links.report(lua, |_, m, r, a| {
                let model = a.first().and_then(model_hash).ok_or("argument 1 (model): a model name or its hash is expected")?;
                let number = |i: usize| match a.get(i) {
                    Some(Value::Integer(n)) => Ok(*n as f32),
                    Some(Value::Number(x)) => Ok(*x as f32),
                    other => Err(format!("argument {}: a number is expected, got {}", i + 1, name_kind(other))),
                };
                let position = match a.get(1) {
                    Some(Value::Vector(v)) => [v.x(), v.y(), v.z()],
                    _ => [number(1)?, number(2)?, number(3)?],
                };
                Ok(vec![Value::Integer(m.create_object(r, model, position)?)])
            })?,
        )?;
    }
    p.set(
        "GetEntityRotation",
        links.report(lua, |_, m, _, a| {
            let id = integer(&a, 0, "entity")?;
            // En degrés, comme partout chez le script ; un objet garde sa rotation en radians.
            let [x, y, z] = m.sync().and_then(|s| s.object(id)).map(|o| o.rotation.map(f32::to_degrees)).unwrap_or_else(|| [0.0, 0.0, entity_of(m, &a).map_or(0.0, |e| e.heading_degrees)]);
            Ok(vec![Value::Vector(mlua::Vector::new(x, y, z))])
        })?,
    )?;
    for name in super::remote::NATIVES {
        p.set(name, links.report(lua, move |_, m, _, a| Ok(vec![Value::Boolean(m.ask_native(name, a)?)]))?)?;
    }
    for name in ["DeleteEntity", "DeleteVehicle", "DeleteObject"] {
        p.set(name, links.report(lua, |_, m, _, a| Ok(vec![Value::Boolean(m.delete_entity(integer(&a, 0, "entity")?))]))?)?;
    }
    // Les mêmes noms et les mêmes réponses que côté client : une ressource s'écrit pareil des deux côtés.
    for (name, kind) in [("GetAllPeds", EntityKind::Ped), ("GetAllVehicles", EntityKind::Vehicle), ("GetAllObjects", EntityKind::Object)] {
        p.set(name, links.report(lua, move |lua, m, _, _| all_of(lua, m, kind))?)?;
    }
    p.set(
        "GetGamePool",
        links.report(lua, |lua, m, _, a| match text(&a, 0, "pool name")?.as_str() {
            "CPed" => all_of(lua, m, EntityKind::Ped),
            "CVehicle" => all_of(lua, m, EntityKind::Vehicle),
            "CObject" => all_of(lua, m, EntityKind::Object),
            other => Err(format!("GetGamePool: '{other}' is not available on the server (CPed, CVehicle and CObject are)")),
        })?,
    )?;
    p.set(
        "GetEntityType",
        links.report(lua, |_, m, _, a| {
            let kind = entity_of(m, &a).map(|e| match e.kind {
                EntityKind::Ped => 1,
                EntityKind::Vehicle => 2,
                EntityKind::Object => 3,
            });
            Ok(vec![Value::Integer(kind.unwrap_or(0))])
        })?,
    )?;
    p.set(
        "GetEntityModel",
        links.report(lua, |lua, m, _, a| Ok(vec![crate::natives::model_value(lua, entity_of(m, &a).map_or(0, |e| e.model), None)?]))?,
    )?;
    p.set(
        "GetVehiclePedIsUsing",
        links.report(lua, |_, m, _, a| {
            let ped = integer(&a, 0, "ped")?;
            let place = m.sync().map(|s| s.seats()).unwrap_or_default().into_iter().find(|s| s.0 == ped);
            Ok(vec![Value::Integer(place.map_or(0, |s| s.1))])
        })?,
    )?;
    p.set(
        "GetPedInVehicleSeat",
        links.report(lua, |_, m, _, a| {
            let (vehicle, seat) = (integer(&a, 0, "vehicle")?, integer(&a, 1, "seat")?);
            let place = m.sync().map(|s| s.seats()).unwrap_or_default().into_iter().find(|s| s.1 == vehicle && i64::from(s.2) == seat);
            Ok(vec![Value::Integer(place.map_or(0, |s| s.0))])
        })?,
    )?;
    // Ici, le numéro d'une entité est déjà son numéro réseau : les deux fonctions gardent le même code des deux côtés.
    for name in ["NetworkGetNetworkIdFromEntity", "NetworkGetEntityFromNetworkId"] {
        p.set(
            name,
            links.report(lua, |_, m, _, a| {
                let number = integer_of(a.first()).unwrap_or(0);
                Ok(vec![Value::Integer(if entity_of(m, &a).is_some() { number } else { 0 })])
            })?,
        )?;
    }
    p.set(
        "NetworkDoesNetworkIdExist",
        links.report(lua, |_, m, _, a| Ok(vec![Value::Boolean(entity_of(m, &a).is_some())]))?,
    )?;
    // Le joueur qui simule l'entité ; -1 : le serveur, ou aucune entité.
    p.set(
        "NetworkGetEntityOwner",
        links.report(lua, |_, m, _, a| {
            let owner = entity_of(m, &a).map(|e| e.owner).filter(|&p| p != 0);
            Ok(vec![Value::Integer(owner.map_or(-1, i64::from))])
        })?,
    )?;
    // Celui dont un script l'a créée ; pour les autres, celui qui la simule.
    p.set(
        "NetworkGetFirstEntityOwner",
        links.report(lua, |_, m, _, a| {
            let scripted = integer_of(a.first()).and_then(|id| m.sync()?.scripted(id));
            let first = scripted.map(|s| s.creator).or_else(|| entity_of(m, &a).map(|e| e.owner)).filter(|&p| p != 0);
            Ok(vec![Value::Integer(first.map_or(-1, i64::from))])
        })?,
    )?;
    p.set(
        "SetEntityOrphanMode",
        links.report(lua, |_, m, _, a| {
            let (id, mode) = (integer(&a, 0, "entity")?, integer(&a, 1, "mode")?);
            if !(0..=2).contains(&mode) {
                return Err("SetEntityOrphanMode: argument 2: 0 (stays while someone is near), 1 (leaves with its creator) or 2 (always stays) is expected".to_owned());
            }
            Ok(vec![Value::Boolean(m.sync().is_some_and(|s| s.set_orphan(id, mode)))])
        })?,
    )?;
    p.set(
        "GetEntityOrphanMode",
        links.report(lua, |_, m, _, a| {
            let id = integer(&a, 0, "entity")?;
            Ok(vec![Value::Integer(m.sync().and_then(|s| s.scripted(id)).map_or(0, |s| s.orphan))])
        })?,
    )?;
    p.set(
        "GetEntityAttachedTo",
        links.report(lua, |_, m, _, a| {
            let id = integer(&a, 0, "entity")?;
            Ok(vec![Value::Integer(m.sync().and_then(|s| s.attached_to(id)).unwrap_or(0))])
        })?,
    )?;
    p.set(
        "GetEntityScript",
        links.report(lua, |lua, m, _, a| {
            let name = m.script_of(integer(&a, 0, "entity")?);
            Ok(vec![name.map_or(Ok(Value::Nil), |n| lua.create_string(&*n).map(Value::String)).map_err(lua_error)?])
        })?,
    )?;
    p.set(
        "GetEntityPopulationType",
        links.report(lua, |_, m, _, a| Ok(vec![Value::Integer(m.population_type(integer(&a, 0, "entity")?))]))?,
    )?;
    p.set(
        "SetRoutingBucketEntityLockdownMode",
        links.report(lua, |_, m, _, a| {
            let bucket = u32::try_from(integer(&a, 0, "bucket")?).map_err(|_| "argument 1 (bucket): 0 or more is expected".to_owned())?;
            let mode = text(&a, 1, "mode")?;
            if m.sync().is_some_and(|s| !s.set_lockdown(bucket, &mode)) {
                return Err(format!("SetRoutingBucketEntityLockdownMode: argument 2: 'inactive', 'relaxed' or 'strict' is expected, got '{mode}'"));
            }
            Ok(vec![])
        })?,
    )?;
    Ok(())
}

fn all_of(lua: &Lua, m: &Engine, kind: EntityKind) -> Result<Vec<Value>, String> {
    let all = m.sync().map(|s| s.entities()).unwrap_or_default();
    let ids = all.into_iter().filter(|e| e.1 == kind).map(|e| e.0);
    Ok(vec![Value::Table(lua.create_sequence_from(ids).map_err(lua_error)?)])
}

/// L'entité synchronisée dont le numéro est le premier argument.
fn entity_of(m: &Engine, a: &[Value]) -> Option<crate::sync::EntityState> {
    let number = integer_of(a.first())?;
    m.sync()?.entity(number)
}

/// Le numéro de joueur donné en premier argument : un nombre ou un texte.
fn player_number(a: &[Value]) -> Option<u32> {
    integer_of(a.first()).and_then(|n| u32::try_from(n).ok())
}

/// Le numéro au serveur du joueur de cet indice, présent ici ou non ; 0 : moi.
pub(super) fn server_number(m: &Engine, player: i64) -> Option<u32> {
    let local = m.local_player.as_ref().map_or(0, |j| i64::from(j.index));
    if player == local || player == -1 || player == i64::from(m.server_id.get()) { Some(0) } else { u32::try_from(player).ok() }
}

/// Le joueur dont le numéro est donné en premier argument, s'il est là.
fn player_of(m: &Engine, a: &[Value]) -> Option<Player> {
    player_number(a).and_then(|n| m.player(n))
}

/// Les fonctions qui ne refusent rien : posées telles quelles.
fn direct(lua: &Lua, links: &Links, engine: &Rc<Engine>, res: &Rc<Resource>) -> mlua::Result<Table> {
    let server = engine.side == Side::Server;
    let d = lua.create_table()?;
    let name = lua.create_string(&*res.name)?;
    d.set("GetCurrentResourceName", lua.create_function(move |_, ()| Ok(name.clone()))?)?;
    d.set("GetInvokingResource", links.direct(lua, |_, m, _, ()| Ok(m.calling().map(|n| n.to_string())))?)?;
    d.set("IsDuplicityVersion", lua.create_function(move |_, ()| Ok(server))?)?;
    let version = lua.create_string(engine.settings.version)?;
    d.set("GetMaccaVersion", lua.create_function(move |_, ()| Ok(version.clone()))?)?;
    d.set(
        "GetGameTimer",
        links.direct(lua, |_, m, _, ()| {
            Ok(match &m.host {
                Some(h) => h.game_time_ms() as i64,
                None => (m.clock.micros() / 1000) as i64,
            })
        })?,
    )?;
    d.set("GetNetworkTime", links.direct(lua, |_, m, _, ()| {
        Ok(m.network_time().map(|(us,_)| (us / 1000) as i64))
    })?)?;
    d.set("GetNetworkTimeStatus", links.direct(lua, |_, m, _, ()| {
        let Some(s) = m.network_time_status() else {
            return Ok(MultiValue::from_vec(no_answer(6)));
        };
        Ok(MultiValue::from_vec(vec![
            Value::Integer(s.now_ms as i64),
            Value::Integer(s.age_ms as i64),
            Value::Integer(s.rtt_ms as i64),
            Value::Integer(s.uncertainty_ms as i64),
            Value::Boolean(s.live),
            Value::Integer(s.correction_ms as i64),
        ]))
    })?)?;
    d.set("GetServerTick", links.direct(lua, |_, m, _, ()| {
        Ok(m.network_time().map(|(_,sv)| sv as i64))
    })?)?;
    d.set("GetNumResources", links.direct(lua, |_, m, _, ()| Ok(m.catalog().manifests.len() as i64))?)?;
    let hash = lua.create_function(|_, name: Value| {
        Ok(match &name {
            Value::String(s) => crate::hash::signed_joaat(&s.as_bytes()),
            Value::Integer(n) => i64::from(*n as i32),
            _ => 0,
        })
    })?;
    d.set("GetHashKey", hash.clone())?;
    d.set("joaat", hash)?;
    if server {
        d.set(
            "GetPlayers",
            links.direct(lua, |lua, m, _, ()| {
                // Des textes.
                lua.create_sequence_from(m.players_numbers().iter().map(|n| n.to_string())).map(Some)
            })?,
        )?;
        d.set("GetNumPlayerIndices", links.direct(lua, |_, m, _, ()| Ok(m.players_numbers().len() as i64))?)?;
    } else {
        d.set(
            "PlayerId",
            links.direct(lua, |_, m, _, ()| Ok(m.local_player.as_ref().map_or(0, |j| i64::from(j.index))))?,
        )?;
        // Les modèles (empreinte signée ou non, ou nom). `RequestModel` rend la main aussitôt et la
        // demande avance à chaque image ; `IsModelAVehicle` et `IsModelAPed` répondent par le catalogue.
        d.set(
            "IsModelValid",
            links.direct(lua, |_, m, _, v: Value| {
                Ok(model_hash(&v).is_some_and(|h| m.host.as_deref().is_some_and(|host| host.valid_model(h))))
            })?,
        )?;
        d.set(
            "IsModelInCdimage",
            links.direct(lua, |_, m, _, v: Value| {
                Ok(model_hash(&v).is_some_and(|h| m.host.as_deref().is_some_and(|host| host.valid_model(h))))
            })?,
        )?;
        d.set(
            "RequestModel",
            links.direct(lua, |_, m, res, v: Value| {
                if let Some(h) = model_hash(&v) {
                    m.ask_model(res.number, h);
                }
                Ok(())
            })?,
        )?;
        d.set(
            "HasModelLoaded",
            links.direct(lua, |_, m, _, v: Value| {
                Ok(model_hash(&v).is_some_and(|h| {
                    m.host.as_deref().is_some_and(|host| host.model_state(h) == crate::host::ModelState::Loaded)
                }))
            })?,
        )?;
        // Rendu quand plus aucune ressource ne le tient ; le jeu le décharge seul quand il ne sert plus.
        d.set(
            "SetModelAsNoLongerNeeded",
            links.direct(lua, |_, m, res, v: Value| {
                if let Some(h) = model_hash(&v) {
                    m.release_model(res.number, h);
                }
                Ok(())
            })?,
        )?;
        let from_kind = |kind: crate::models::Kind| {
            move |_: &Lua, v: Value| {
                Ok(model_hash(&v).is_some_and(|h| crate::models::find(kind, h).is_some()))
            }
        };
        d.set("IsModelAVehicle", lua.create_function(from_kind(crate::models::Kind::Vehicles))?)?;
        d.set("IsModelAPed", lua.create_function(from_kind(crate::models::Kind::Peds))?)?;
    }
    Ok(d)
}

/// `COLOR_OBJECTIVE` : celle des trajets du jeu vers un objectif.
const GPS_COLOR: u32 = 0x0490_deb3;

/// L'empreinte d'un modèle donné par son empreinte (signée ou non, comme `GetHashKey`) ou par son nom.
pub(super) fn model_hash(v: &Value) -> Option<u32> {
    match v {
        Value::String(s) => Some(crate::hash::joaat(&s.as_bytes())),
        Value::Integer(n) => Some(*n as u32),
        Value::Number(x) if x.fract() == 0.0 => Some(*x as i64 as u32),
        _ => None,
    }
}

/// Un point et un rayon, cinquante mètres sans rien dire : ce que demandent les listes de la carte.
fn around(a: &[Value]) -> Result<([f32; 3], f32), String> {
    let Some(Value::Vector(at)) = a.first() else { return Err(format!("argument 1 (coords): a vector3 is expected, got {}", name_kind(a.first()))) };
    let radius = match a.get(1) {
        None | Some(Value::Nil) => 50.0,
        Some(Value::Integer(n)) => *n as f32,
        Some(Value::Number(x)) => *x as f32,
        other => return Err(format!("argument 2 (radius): a number is expected, got {}", name_kind(other))),
    };
    if !(radius > 0.0 && radius <= 1000.0) {
        return Err(format!("argument 2 (radius): 1000 metres at most, got {radius}"));
    }
    Ok(([at.x(), at.y(), at.z()], radius))
}

/// Un point où le jeu ne peut rien poser, et pourquoi.
fn out_of_the_world(at: [f32; 3]) -> Option<String> {
    crate::natives::vector_fault(at.map(f64::from), true)
}

/// Ce que créent les scripts, objets, personnages et véhicules ensemble, tient dans une réserve du jeu : pleine, il se ferme dès qu'il en veut une place. Une ressource qui en crée sans fin reçoit
/// une erreur avant, et sait quoi faire.
fn no_room(host: &dyn crate::host::Host) -> Option<String> {
    const KEPT: u32 = 100;
    host.free_places("script_things").filter(|&left| left <= KEPT)
        .map(|_| "the game has no room left for one more: scripts have created thousands of entities, delete the ones that are no longer needed (DeleteEntity)".to_owned())
}

/// Une arme du catalogue (son nom ou son empreinte) et ses pièces ; sans liste, aucune.
fn weapon_with(weapon: &Value, components: &Value) -> Result<(u32, Vec<u32>), String> {
    let hash = model_hash(weapon).ok_or("invalid weapon")?;
    let components = if components.is_nil() { Vec::new() } else { crate::natives::hashes(components).ok_or("the components are a list of names or hashes")? };
    if crate::models::find(crate::models::Kind::Weapons, hash).is_none() {
        return Err("this weapon is not in the catalog".to_owned());
    }
    Ok((hash, components))
}

/// Une lampe sans garde-main à rail : le jeu la prend, et elle ne se voit pas.
fn tell_alone(m: &Engine, r: &Rc<Resource>, function: &str, weapon: u32, pieces: &[u32]) {
    for p in crate::models::alone(weapon, pieces) {
        m.rare_alert(&format!("needs:{}", p.name), || format!("{} {function}: {} does not show without one of these: {}", r.label, p.name, p.needs.replace(' ', ", ")));
    }
}

/// Un texte pour l'écran, tel que `macca-nui` le lit : le texte, puis ses nombres (au dix-millième).
#[cfg(test)]
mod tests {
    /// Le prélude compilé une fois est le code que mlua tire de son texte (le compilateur de Luau, sans options).
    #[test]
    fn prelude_compile_once_is_one_text() {
        unsafe extern "C" {
            fn free(p: *mut std::ffi::c_void);
        }
        let compile = super::prelude_compile().unwrap();
        let text = super::PRELUDE.as_bytes();
        let mut size = 0usize;
        // SAFETY: l'appel que fait mlua pour charger un texte (`luaL_loadbufferenv`) : le texte et sa longueur, sans
        // options ; le tampon rendu par Luau est copié, puis libéré par `free`, comme mlua le fait.
        let expected = unsafe {
            let p = mlua::ffi::luau_compile_(text.as_ptr().cast(), text.len(), std::ptr::null_mut(), &mut size);
            assert!(!p.is_null());
            let v = std::slice::from_raw_parts(p.cast::<u8>(), size).to_vec();
            free(p.cast());
            v
        };
        assert_eq!(compile, expected.as_slice());
        // Compilé une seule fois : le même code à chaque état.
        assert!(std::ptr::eq(compile, super::prelude_compile().unwrap()));
    }
}
