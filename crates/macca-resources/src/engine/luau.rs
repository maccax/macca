//! La taille des blocs du code natif de Luau (`FInt::LuauCodeGenBlockSize`), que mlua ne règle pas : Luau engage d'un
//! coup 4 Mio par état, et le code natif d'un fichier doit tenir dans un bloc. Chaque état naît avec des blocs à la
//! taille de son plus gros script ([`block_for`]) ; si la forme du réglage n'est pas celle attendue, il reste tel quel.

use std::ffi::{CStr, c_char};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use mlua::{Lua, LuaOptions, StdLib};

/// Le plus petit bloc du code natif, et celui de Luau, le plus grand.
pub(crate) const MIN_BLOCK: usize = 1 << 20;
pub(crate) const LUAU_BLOCK: usize = 4 << 20;

/// `Luau::FValue<int>` (`Common/include/Luau/Common.h`) : la valeur, puis le nom, qui sert à vérifier la forme.
#[repr(C)]
struct IntegerSetting {
    value: i32,
    dynamic: bool,
    name: *const c_char,
    next: *mut IntegerSetting,
    version: u32,
}

#[cfg(target_env = "msvc")]
unsafe extern "C" {
    #[link_name = "?LuauCodeGenBlockSize@FInt@@3U?$FValue@H@Luau@@A"]
    static mut NATIVE_CODE_BLOCK: IntegerSetting;
}

#[cfg(not(target_env = "msvc"))]
unsafe extern "C" {
    #[link_name = "_ZN4FInt20LuauCodeGenBlockSizeE"]
    static mut NATIVE_CODE_BLOCK: IntegerSetting;
}

/// La taille des blocs du code natif d'un état dont le plus gros script fait `bytes` (`None` : inconnu) : environ
/// 16 octets de code natif par octet de Lua dense ; au-delà de [`LUAU_BLOCK`], le fichier reste interprété.
pub(crate) fn block_for(bytes: Option<u64>) -> usize {
    match bytes {
        None => LUAU_BLOCK,
        Some(n) => {
            (n as usize).saturating_mul(16).saturating_add(64 << 10).min(LUAU_BLOCK).next_power_of_two().max(MIN_BLOCK)
        }
    }
}

/// Une naissance d'état de la couche à la fois : le réglage posé juste avant est le sien.
static BIRTHS: Mutex<()> = Mutex::new(());

/// Fait naître un état Luau, ses blocs du code natif à la taille de son plus gros script (`bytes`).
pub(crate) fn state_new(libraries: StdLib, bytes: Option<u64>) -> mlua::Result<Lua> {
    let _at_once = BIRTHS.lock().unwrap_or_else(|e| e.into_inner());
    // SAFETY: le verrou : aucun autre état de la couche ne naît pendant ce temps (la valeur est lue par Luau à la
    // naissance de l'état, juste après).
    if unsafe { place(block_for(bytes) as i32) }.is_none() {
        static TOLD: AtomicBool = AtomicBool::new(false);
        if !TOLD.swap(true, Ordering::Relaxed) {
            tracing::warn!("lua : le réglage des blocs du code natif n'a pas la forme attendue, laissé à sa valeur");
        }
    }
    Lua::new_with(libraries, LuaOptions::new())
}

/// Écrit `value` dans le réglage si sa forme est celle attendue ; rend la valeur en vigueur.
///
/// # Safety
/// Aucun état Luau ne doit naître pendant l'appel.
unsafe fn place(value: i32) -> Option<i32> {
    // SAFETY: l'adresse vient du lien vers la variable de Luau ; on ne lit que des champs de sa forme connue.
    unsafe {
        let setting = &raw mut NATIVE_CODE_BLOCK;
        let name = (*setting).name;
        if name.is_null() || CStr::from_ptr(name).to_bytes() != b"LuauCodeGenBlockSize" {
            return None;
        }
        (*setting).value = value;
        Some((*setting).value)
    }
}

/// Pose une autre taille, le temps d'une mesure (essais, un seul fil).
///
/// # Safety
/// Aucun état Luau ne doit naître sur un autre fil pendant l'appel.
#[cfg(test)]
pub(crate) unsafe fn place_for_test(value: i32) -> Option<i32> {
    // SAFETY: rapporté à l'appelant.
    unsafe { place(value) }
}

#[cfg(test)]
mod tests {
    use std::ffi::c_int;

    use mlua::{Lua, LuaOptions, StdLib};

    use crate::tests::Bench;

    /// La sonde : vrai si la fonction Lua qui l'appelle a son code natif.
    unsafe extern "C-unwind" fn probe(state: *mut mlua::ffi::lua_State) -> c_int {
        // SAFETY: appelée par Luau, avec son état ; le niveau 1 est la fonction Lua qui appelle la sonde.
        unsafe { mlua::ffi::lua_pushboolean(state, mlua::ffi::lua_hascustomexecution(state, 1)) };
        1
    }

    fn place_probe(lua: &Lua) {
        // SAFETY: une fonction C qui ne lit que son état et y pose un booléen.
        let f = unsafe { lua.create_c_function(probe) }.unwrap();
        lua.globals().raw_set("EstNatif", f).unwrap();
    }

    #[test]
    fn block_follows_biggest_script() {
        use super::{LUAU_BLOCK, MIN_BLOCK, block_for};
        assert_eq!(block_for(None), LUAU_BLOCK);
        assert_eq!(block_for(Some(2_000)), MIN_BLOCK);
        assert_eq!(block_for(Some(60 << 10)), MIN_BLOCK);
        assert_eq!(block_for(Some(100 << 10)), 2 << 20);
        assert_eq!(block_for(Some(200 << 10)), LUAU_BLOCK);
        assert_eq!(block_for(Some(300 << 10)), LUAU_BLOCK);
        assert_eq!(block_for(Some(u64::MAX)), LUAU_BLOCK);
        // La forme du réglage de Luau est celle attendue : il se pose (sous le verrou des naissances, comme pour un
        // état de la couche).
        let _at_once = super::BIRTHS.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY: le verrou des naissances est pris.
        assert_eq!(unsafe { super::place(LUAU_BLOCK as i32) }, Some(LUAU_BLOCK as i32));
    }

    #[test]
    fn script_resource_passes_at_code_native() {
        let mut b = Bench::new();
        b.simple(
            "sp-a",
            "function Chaude(n) local x = 0 for i = 1, n do x = x + i % 7 end return EstNatif(), x end",
            "",
        );
        b.launch_client_alone();
        let res = b.client.as_ref().unwrap().engine().active("sp-a").unwrap();
        place_probe(&res.lua);
        let (native, x): (bool, i64) = res.lua.load("return Chaude(10)").eval().unwrap();
        assert_eq!(x, 27);
        assert!(native, "le script de la ressource n'a pas de code natif");
    }

    /// Un fichier de plus de 8 Ko reste interprété : sa traduction en code machine (environ
    /// 35 ms pour 100 Ko) figeait une image. Un petit fichier reçoit son code natif aux ticks qui suivent son chargement.
    #[test]
    fn big_script_stays_interpreted_small_one_gets_native() {
        let mut b = Bench::new();
        let big = module(100 << 10);
        let small = module(4 << 10);
        b.resource("sp-gros", "client_script 'cl.lua'", &[("cl.lua", big.as_str())]);
        b.resource("sp-petit", "client_script 'cl.lua'", &[("cl.lua", small.as_str())]);
        b.launch_client_alone();
        b.rounds(3);
        let engine = b.client.as_ref().unwrap().engine();
        assert_eq!(engine.natives_pending(), 0);
        let big = engine.active("sp-gros").unwrap();
        place_probe(&big.lua);
        assert!(!big.lua.load("return Sonder()").eval::<bool>().unwrap(), "le gros script a reçu du code natif");
        let small = engine.active("sp-petit").unwrap();
        place_probe(&small.lua);
        assert!(small.lua.load("return Sonder()").eval::<bool>().unwrap(), "le petit script n'a pas de code natif");
    }

    /// Un module d'essai d'environ `bytes` de Lua ordinaire : des fonctions avec des boucles, des tables, des textes,
    /// des appels ; la dernière appelle la sonde.
    fn module(bytes: usize) -> String {
        let mut s = String::from("local M = {}\n");
        let mut i = 0;
        while s.len() < bytes {
            s.push_str(&format!(
                "function M.f{i}(a, b, t)\n\
                 \x20   local s = 0\n\
                 \x20   for k = 1, #t do\n\
                 \x20       local v = t[k]\n\
                 \x20       if v.x and v.x > a then s = s + v.x * b else s = s - (v.y or 0) end\n\
                 \x20   end\n\
                 \x20   local nom = 'r{i}:' .. tostring(s)\n\
                 \x20   if s > 100 then return nom, s / 2 end\n\
                 \x20   return M.g{i}(nom, s, t)\n\
                 end\n\
                 function M.g{i}(nom, s, t)\n\
                 \x20   local r = {{ nom = nom, n = #t, s = s }}\n\
                 \x20   for k, v in pairs(t) do if type(v) == 'table' then r[k] = (v.x or 0) + (v.y or 0) end end\n\
                 \x20   return string.format('%s %d', r.nom, r.n), r\n\
                 end\n"
            ));
            i += 1;
        }
        s.push_str("function Sonder() local x = 0 for i = 1, 3 do x = x + i end return EstNatif() end\nreturn M\n");
        s
    }

    /// Le plus petit bloc où un module de `bytes` de Lua passe au compilateur natif.
    fn block_smallest(bytes: usize) -> Option<i32> {
        let text = module(bytes);
        (16..=22).map(|p| 1i32 << p).find(|&block| {
            // SAFETY: la mesure tourne seule (`--test-threads=1`), aucun état ne naît sur un autre fil.
            unsafe { super::place_for_test(block) };
            let lua = Lua::new_with(StdLib::ALL_SAFE, LuaOptions::new()).unwrap();
            place_probe(&lua);
            lua.load(text.as_str()).exec().unwrap();
            lua.load("return Sonder()").eval::<bool>().unwrap()
        })
    }

    /// La taille du code natif d'un fichier selon sa taille, pour régler [`super::block_for`] :
    /// `cargo test --release -p macca-resources measure_code_native -- --ignored --nocapture --test-threads=1`.
    #[test]
    #[ignore = "mesure"]
    fn measure_code_native_per_file() {
        for ko in [4usize, 16, 32, 64, 128, 256, 512] {
            match block_smallest(ko << 10) {
                Some(block) => println!("un fichier de {ko} Kio de Lua : natif dès un bloc de {} Kio", block >> 10),
                None => println!("un fichier de {ko} Kio de Lua : pas natif, même dans un bloc de 4 Mio"),
            }
        }
        // SAFETY: comme plus haut.
        unsafe { super::place_for_test(super::LUAU_BLOCK as i32) };
    }
}

#[cfg(test)]
mod load_cost {
    /// Le coût du chargement d'un fichier, avec et sans code natif : `MACCA_LOAD_FILE=<fichier.lua>`, en `--ignored`.
    #[test]
    #[ignore]
    fn the_native_code_costs_at_load() {
        let Some(path) = std::env::var_os("MACCA_LOAD_FILE") else { return };
        let text = std::fs::read(path).unwrap();
        for jit in [true, false, true, false] {
            let lua = super::state_new(mlua::StdLib::ALL_SAFE, Some(text.len() as u64)).unwrap();
            lua.enable_jit(jit);
            let start = std::time::Instant::now();
            let f = lua.load(&text).set_mode(mlua::chunk::ChunkMode::Text).into_function().unwrap();
            let loaded = start.elapsed();
            lua.enable_jit(true);
            let start = std::time::Instant::now();
            // SAFETY : comme `Engine::native_turn`.
            unsafe {
                lua.exec_raw::<()>(&f, |state| {
                    mlua::ffi::luau_codegen_compile(state, -1);
                    mlua::ffi::lua_pop(state, 1);
                })
                .unwrap()
            };
            println!("code natif au chargement {jit} : chargé en {loaded:?}, code natif ensuite en {:?}", start.elapsed());
        }
    }
}
