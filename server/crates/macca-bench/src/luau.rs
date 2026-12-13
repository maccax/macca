//! Le banc `luau` : ce que coûtent au serveur, une ressource à la fois, les briques du moteur des scripts, avec mlua
//! seul (la version de la couche) : un état neuf, le prélude chargé de trois façons, un gestionnaire d'événement
//! appelé dans un fil neuf, dans un fil réutilisé ou en direct.

use std::time::Instant;

use mlua::chunk::{ChunkMode, Compiler};
use mlua::{Function, Lua, LuaOptions, StdLib, Thread};

use crate::stats::summarize;
use crate::system::{self, ns};

/// Le prélude de la couche, tel qu'elle le charge dans chaque état (lu, jamais modifié).
const PRELUDE: &str = include_str!("../../../../crates/macca-resources/src/engine/prelude.lua");

/// Les bibliothèques d'un état de la couche (`api.rs`, `open`).
fn libraries() -> StdLib {
    StdLib::COROUTINE
        | StdLib::TABLE
        | StdLib::STRING
        | StdLib::UTF8
        | StdLib::MATH
        | StdLib::OS
        | StdLib::BIT
        | StdLib::BUFFER
        | StdLib::VECTOR
}

fn state() -> Result<Lua, String> {
    Lua::new_with(libraries(), LuaOptions::new()).map_err(|e| e.to_string())
}

fn private() -> u64 {
    system::memory(None).map_or(0, |m| m.private)
}

/// Comment le prélude est chargé.
#[derive(Clone, Copy)]
enum Loading {
    NativeText,
    TextWithoutNative,
    NativeBytecode,
    BytecodeWithoutNative,
}

impl Loading {
    fn name(self) -> &'static str {
        match self {
            Loading::NativeText => "texte_natif",
            Loading::TextWithoutNative => "texte_sans_natif",
            Loading::NativeBytecode => "bytecode_natif",
            Loading::BytecodeWithoutNative => "bytecode_sans_natif",
        }
    }
}

fn load(lua: &Lua, c: Loading, bytecode: &[u8]) -> Result<Function, String> {
    let native = matches!(c, Loading::NativeText | Loading::NativeBytecode);
    lua.enable_jit(native);
    let chunk = match c {
        Loading::NativeText | Loading::TextWithoutNative => lua.load(PRELUDE).set_mode(ChunkMode::Text),
        Loading::NativeBytecode | Loading::BytecodeWithoutNative => lua.load(bytecode).set_mode(ChunkMode::Binary),
    };
    chunk.set_name("=prelude").into_function().map_err(|e| e.to_string())
}

pub fn launch(states: usize, calls: usize) -> Result<(), String> {
    println!("banc=luau etats={states} appels={calls} prelude_octets={}", PRELUDE.len());

    // Des états neufs, gardés vivants : le temps de chacun, la mémoire privée de tous.
    let before = private();
    let mut time = Vec::with_capacity(states);
    let mut guards = Vec::with_capacity(states);
    for _ in 0..states {
        let t = Instant::now();
        let lua = state()?;
        time.push(ns(t.elapsed()));
        guards.push(lua);
    }
    let after = private();
    let heap: usize = guards.iter().map(Lua::used_memory).sum();
    println!(
        "etat_neuf_us {} prive_par_etat_ko={:.0} tas_lua_par_etat_ko={:.0}",
        summarize(&mut time).us(),
        (after.saturating_sub(before)) as f64 / 1024.0 / states as f64,
        heap as f64 / 1024.0 / states as f64
    );
    drop(guards);

    // Le prélude, de quatre façons, chaque fois dans des états neufs.
    let bytecode = Compiler::new().compile(PRELUDE).map_err(|e| e.to_string())?;
    let t = Instant::now();
    for _ in 0..20 {
        std::hint::black_box(Compiler::new().compile(PRELUDE).map_err(|e| e.to_string())?);
    }
    println!(
        "prelude_compilation_us par_compilation={:.0} bytecode_octets={}",
        t.elapsed().as_secs_f64() * 1e6 / 20.0,
        bytecode.len()
    );
    for c in [
        Loading::NativeText,
        Loading::TextWithoutNative,
        Loading::NativeBytecode,
        Loading::BytecodeWithoutNative,
    ] {
        let before = private();
        let mut time = Vec::with_capacity(states);
        let mut guards = Vec::with_capacity(states);
        for _ in 0..states {
            let lua = state()?;
            let t = Instant::now();
            let f = load(&lua, c, &bytecode)?;
            time.push(ns(t.elapsed()));
            guards.push((lua, f));
        }
        let after = private();
        println!(
            "prelude_{} chargement_us {} prive_par_etat_ko={:.0}",
            c.name(),
            summarize(&mut time).us(),
            (after.saturating_sub(before)) as f64 / 1024.0 / states as f64
        );
    }

    // Un gestionnaire d'événement : un fil neuf par appel (la couche), un fil réutilisé, un appel direct.
    let lua = state()?;
    lua.load("Compte = 0\nfunction Gestionnaire(a, b) Compte = Compte + a end").exec().map_err(|e| e.to_string())?;
    let f: Function = lua.globals().get("Gestionnaire").map_err(|e| e.to_string())?;
    let measure = |what: &str, work: &mut dyn FnMut() -> mlua::Result<()>| -> Result<(), String> {
        for _ in 0..calls / 10 {
            work().map_err(|e| e.to_string())?;
        }
        let t = Instant::now();
        for _ in 0..calls {
            work().map_err(|e| e.to_string())?;
        }
        println!("gestionnaire_{what}_ns par_appel={:.0}", t.elapsed().as_nanos() as f64 / calls as f64);
        Ok(())
    };
    measure("fil_neuf", &mut || {
        let co = lua.create_thread(f.clone())?;
        co.resume::<()>((1, "x"))
    })?;
    let reserve: Thread = lua.create_thread(f.clone()).map_err(|e| e.to_string())?;
    measure("fil_reutilise", &mut || {
        reserve.reset(f.clone())?;
        reserve.resume::<()>((1, "x"))
    })?;
    measure("appel_direct", &mut || f.call::<()>((1, "x")))?;
    let count: i64 = lua.globals().get("Compte").map_err(|e| e.to_string())?;
    println!("gestionnaire compte={count}");

    // Un calcul en Luau pur (celui de `guard_cout_measure`), pour situer la machine : le meilleur de cinq.
    lua.load("function Calculer() local x = 0 for i = 1, 20000000 do x = x + i % 7 end return x end")
        .exec()
        .map_err(|e| e.to_string())?;
    let compute: Function = lua.globals().get("Calculer").map_err(|e| e.to_string())?;
    let mut best = f64::MAX;
    for _ in 0..5 {
        let t = Instant::now();
        std::hint::black_box(compute.call::<i64>(()).map_err(|e| e.to_string())?);
        best = best.min(t.elapsed().as_secs_f64());
    }
    println!("calcul_20_millions_ms meilleur={:.1} par_tour_ns={:.2}", best * 1e3, best * 1e9 / 2e7);
    Ok(())
}
