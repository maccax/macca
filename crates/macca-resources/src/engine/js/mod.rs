//! Les scripts JavaScript d'une ressource, par QuickJS-ng. Le JavaScript se pose sur le Lua de la ressource : une fonction de la couche appelée en JavaScript est celle du Lua, ses
//! arguments copiés sur la pile de Lua et ses retours copiés en JavaScript (`values.rs`). Mêmes natives, mêmes degrés, mêmes numéros, mêmes gardes : rien n'est écrit deux fois.
//! `prelude.js` donne les mots habituels, `glue.lua` ce qu'ils demandent au Lua. L'état naît au premier fichier `.js` de la ressource.

mod values;
mod vector;

use std::alloc::{Layout, alloc, dealloc, realloc};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::ffi::{CString, c_int, c_void};
use std::ptr::null_mut;
use std::rc::{Rc, Weak};

use mlua::ffi::{self, lua_State};
use rquickjs_sys as q;

use super::watch::{Cut, Late};
use super::{Engine, Resource};
use crate::clock::Clock;
use values::{FULL, Why};

const PRELUDE: &str = include_str!("prelude.js");
const GLUE: &str = include_str!("glue.lua");
/// Les deux, préparés une fois pour toutes les ressources.
static PRELUDE_READY: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
static GLUE_READY: std::sync::OnceLock<Result<Vec<u8>, String>> = std::sync::OnceLock::new();

/// Les arguments donnés à une fonction JavaScript, au plus.
const ARGUMENTS: usize = 64;
/// Le ramasse-miettes de QuickJS ne cherche que les cycles : pas avant cette taille, puis à chaque moitié de plus.
const COLLECT_FROM: usize = 8 << 20;

/// Une fonction de Lua tenue par JavaScript : sa place dans le registre de Lua, et comment lui donner une place `[x, y, z]`.
struct Held {
    lua: c_int,
    flat: bool,
}

/// Une fonction de JavaScript tenue par Lua. L'état JavaScript vit autant qu'elle.
struct JsRef {
    js: Option<Rc<Js>>,
    value: q::JSValue,
}

/// Le JavaScript d'une ressource.
pub(super) struct Js {
    rt: *mut q::JSRuntime,
    ctx: *mut q::JSContext,
    me: Weak<Js>,
    /// L'état du fil Lua en cours, ou le principal.
    lua: Cell<*mut lua_State>,
    /// Les entrées en cours : JavaScript appelle Lua, qui le rappelle.
    depth: Cell<u32>,
    /// Une boucle de promesses qui ne finit pas : plus rien ne tourne.
    dead: Cell<bool>,
    /// Dans le registre de Lua : [`run`] et [`describe`].
    run: c_int,
    describe: c_int,
    /// Les genres de table de la couche : `vector2`, `vector4`, une référence de fonction ; dans le registre, et leur adresse.
    kinds: [(c_int, *const c_void); 3],
    /// La classe d'une fonction de Lua.
    class: q::JSClassID,
    /// Tenus : le prototype d'une fonction, ceux des vecteurs, le constructeur d'une erreur.
    function: Cell<q::JSValue>,
    vectors: Cell<[q::JSValue; 3]>,
    error: Cell<q::JSValue>,
    /// Ce qu'un ramasse-miettes a lâché, à rendre à l'autre langage hors de son travail.
    to_unref: RefCell<Vec<c_int>>,
    to_free: RefCell<Vec<q::JSValue>>,
    /// Les promesses rejetées que personne n'a encore attrapées.
    rejected: RefCell<Vec<(q::JSValue, String)>>,
    /// Les noms déjà cherchés dans la couche.
    seen: RefCell<HashSet<String>>,
    used: Box<Cell<usize>>,
    clock: Clock,
    guard: u64,
    deadline: Rc<Cell<u64>>,
    outage: Rc<RefCell<Option<(String, u32)>>>,
    late: Rc<Late>,
    /// Pourquoi la garde vient de le couper.
    cut: Cell<Option<Cut>>,
    engine: Weak<Engine>,
    resource: Weak<Resource>,
}

/// Est-ce un script JavaScript ?
pub(super) fn is_javascript(name: &str) -> bool {
    name.len() > 3 && name[name.len() - 3..].eq_ignore_ascii_case(".js")
}

/// Un fichier à construire avant : TypeScript, un module.
pub(super) fn to_build(name: &str) -> bool {
    [".ts", ".tsx", ".jsx", ".mjs", ".mts"].iter().any(|end| name.to_ascii_lowercase().ends_with(end))
}

// ----------------------------------------------------------------------------------------------------------------
// La mémoire de QuickJS, comptée : un bloc porte sa taille, seize octets devant.
// ----------------------------------------------------------------------------------------------------------------

const HEAD: usize = 16;

fn layout(size: usize) -> Option<Layout> {
    Layout::from_size_align(size.checked_add(HEAD)?, HEAD).ok()
}

// SAFETY (les cinq) : appelées par QuickJS, avec des blocs venus d'elles ; `count` est le compteur de l'état, en vie autant que lui.
unsafe extern "C" fn js_malloc(count: *mut c_void, size: q::size_t) -> *mut c_void {
    let Some(shape) = layout(size as usize) else { return null_mut() };
    unsafe {
        let block = alloc(shape);
        if block.is_null() {
            return null_mut();
        }
        block.cast::<usize>().write(size as usize);
        let count = &*count.cast::<Cell<usize>>();
        count.set(count.get() + shape.size());
        block.add(HEAD).cast()
    }
}

unsafe extern "C" fn js_calloc(count: *mut c_void, many: q::size_t, size: q::size_t) -> *mut c_void {
    let Some(bytes) = many.checked_mul(size) else { return null_mut() };
    unsafe {
        let block = js_malloc(count, bytes);
        if !block.is_null() {
            block.cast::<u8>().write_bytes(0, bytes as usize);
        }
        block
    }
}

unsafe extern "C" fn js_free(count: *mut c_void, block: *mut c_void) {
    if block.is_null() {
        return;
    }
    unsafe {
        let block = block.cast::<u8>().sub(HEAD);
        let Some(shape) = layout(block.cast::<usize>().read()) else { return };
        let count = &*count.cast::<Cell<usize>>();
        count.set(count.get().saturating_sub(shape.size()));
        dealloc(block, shape);
    }
}

unsafe extern "C" fn js_realloc(count: *mut c_void, block: *mut c_void, size: q::size_t) -> *mut c_void {
    unsafe {
        if block.is_null() {
            return js_malloc(count, size);
        }
        if size == 0 {
            js_free(count, block);
            return null_mut();
        }
        let old = block.cast::<u8>().sub(HEAD);
        let (Some(before), Some(after)) = (layout(old.cast::<usize>().read()), layout(size as usize)) else { return null_mut() };
        let new = realloc(old, before, after.size());
        if new.is_null() {
            return null_mut();
        }
        new.cast::<usize>().write(size as usize);
        let count = &*count.cast::<Cell<usize>>();
        count.set((count.get() + after.size()).saturating_sub(before.size()));
        new.add(HEAD).cast()
    }
}

unsafe extern "C" fn js_usable(block: *const c_void) -> q::size_t {
    if block.is_null() { 0 } else { unsafe { block.cast::<u8>().sub(HEAD).cast::<usize>().read() as q::size_t } }
}

/// La pile qu'un script peut prendre : ce qui reste à ce fil, moins une réserve pour ce que ses appels demandent au jeu.
fn stack_room() -> usize {
    #[cfg(windows)]
    {
        const RESERVE: usize = 128 << 10;
        let (mut low, mut high) = (0usize, 0usize);
        // SAFETY : deux nombres écrits par le système.
        unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadStackLimits(&raw mut low, &raw mut high) };
        let here = &raw const low as usize;
        here.saturating_sub(low + RESERVE).clamp(64 << 10, 1 << 20)
    }
    #[cfg(not(windows))]
    {
        512 << 10
    }
}

// ----------------------------------------------------------------------------------------------------------------
// Ce que Lua et QuickJS appellent.
// ----------------------------------------------------------------------------------------------------------------

type Work<'a> = &'a mut dyn FnMut(*mut lua_State) -> Result<(), Why>;

/// Lève un texte comme erreur de Lua.
unsafe fn raise(l: *mut lua_State, why: &str) -> ! {
    unsafe {
        ffi::lua_pushlstring_(l, why.as_ptr().cast(), why.len());
        ffi::lua_error(l)
    }
}

/// Le travail de [`Js::protected`], dans l'appel protégé.
unsafe extern "C-unwind" fn run(l: *mut lua_State) -> c_int {
    unsafe {
        let work = &mut *ffi::lua_touserdata(l, 1).cast::<Work>();
        ffi::lua_settop(l, 0);
        if let Err(why) = work(l) {
            raise(l, why);
        }
    }
    0
}

/// Le texte d'une erreur de Lua qui n'en est pas un.
unsafe extern "C-unwind" fn describe(l: *mut lua_State) -> c_int {
    unsafe { ffi::luaL_tolstring(l, 1, null_mut()) };
    1
}

/// Une fonction de Lua, appelée par JavaScript.
unsafe extern "C" fn call_lua(ctx: *mut q::JSContext, f: q::JSValue, _this: q::JSValue, argc: c_int, argv: *mut q::JSValue, flags: c_int) -> q::JSValue {
    // SAFETY : QuickJS donne son contexte, la fonction appelée et ses arguments ; l'état de la ressource vit tant que son JavaScript tourne.
    unsafe {
        let js = &*q::JS_GetRuntimeOpaque(q::JS_GetRuntime(ctx)).cast::<Js>();
        if flags & q::JS_CALL_FLAG_CONSTRUCTOR as c_int != 0 {
            return js.throw("this function is not a class: call it without `new`");
        }
        let held = q::JS_GetOpaque(f, js.class).cast::<Held>();
        if held.is_null() {
            return js.throw("this function is gone");
        }
        let (lua, flat) = ((*held).lua, (*held).flat);
        let mut back = q::JS_UNDEFINED;
        let done = js.protected(&mut |l| {
            if ffi::lua_checkstack(l, argc + 4) == 0 {
                return Err(FULL);
            }
            let mut count = 0;
            ffi::lua_rawgeti(l, ffi::LUA_REGISTRYINDEX, lua.into());
            for i in 0..argc {
                js.push(l, *argv.add(i as usize), flat, 0, &mut count)?;
            }
            ffi::lua_call(l, argc, ffi::LUA_MULTRET);
            back = js.take_all(l)?;
            Ok(())
        });
        match done {
            Ok(()) => back,
            Err(why) => js.throw(&why),
        }
    }
}

/// Une fonction de JavaScript, appelée par Lua.
unsafe extern "C-unwind" fn call_js(l: *mut lua_State) -> c_int {
    // SAFETY : la première valeur gardée est le `JsRef` posé par `push_object`, en vie tant que la fonction l'est. Aucune valeur de Rust à rendre n'est là quand une erreur de Lua part.
    unsafe {
        let own = &*ffi::lua_touserdata(l, ffi::lua_upvalueindex(1)).cast::<JsRef>();
        let Some(js) = own.js.as_deref() else { raise(l, "the resource is stopping") };
        if js.dead.get() {
            raise(l, "the JavaScript of this resource was stopped");
        }
        let argc = ffi::lua_gettop(l) as usize;
        if argc > ARGUMENTS {
            raise(l, "too many arguments for a JavaScript function (64 at most)");
        }
        ffi::luaL_checkstack(l, 8, c"JavaScript".as_ptr());
        let (mut args, mut count) = ([q::JS_UNDEFINED; ARGUMENTS], 0);
        for i in 0..argc {
            match js.take(l, i as c_int + 1, 0, &mut count) {
                Ok(v) => args[i] = v,
                Err(why) => {
                    js.free(&args[..i]);
                    raise(l, why);
                }
            }
        }
        let before = js.enter(l);
        let back = q::JS_Call(js.ctx, own.value, q::JS_UNDEFINED, argc as c_int, args.as_mut_ptr());
        let wrong = if q::JS_IsException(back) { Some(js.exception()) } else { None };
        js.free(&args[..argc]);
        js.leave(before);
        if let Some(text) = wrong {
            ffi::lua_pushlstring_(l, text.as_ptr().cast(), text.len());
            drop(text);
            ffi::lua_error(l);
        }
        // Une fonction `async` rend une promesse : son appelant de Lua ne l'attend pas (`exports`, lui, l'attend : `prelude.js`).
        if q::JS_IsPromise(back) {
            q::JS_FreeValue(js.ctx, back);
            return 0;
        }
        let done = js.push(l, back, false, 0, &mut 0);
        q::JS_FreeValue(js.ctx, back);
        match done {
            Ok(()) => 1,
            Err(why) => raise(l, why),
        }
    }
}

/// Lua lâche une fonction de JavaScript : elle se rend plus tard, hors de son ramasse-miettes.
unsafe extern "C" fn drop_js(_: *mut lua_State, place: *mut c_void) {
    // SAFETY : la valeur posée par `push_object`, rendue une seule fois.
    let own = unsafe { place.cast::<JsRef>().read() };
    if let Some(js) = &own.js {
        js.to_free.borrow_mut().push(own.value);
    }
}

/// JavaScript lâche une fonction de Lua : pareil.
unsafe extern "C" fn drop_held(rt: *mut q::JSRuntime, f: q::JSValue) {
    // SAFETY : la valeur posée par `hold`, rendue une seule fois ; l'état vit autant que son JavaScript.
    unsafe {
        let js = &*q::JS_GetRuntimeOpaque(rt).cast::<Js>();
        let held = q::JS_GetOpaque(f, js.class).cast::<Held>();
        if !held.is_null() {
            js.to_unref.borrow_mut().push(Box::from_raw(held).lua);
        }
    }
}

/// `fault(mots, erreur)` : une faute d'un script, à la console avec sa pile.
unsafe extern "C" fn fault(ctx: *mut q::JSContext, _this: q::JSValue, argc: c_int, argv: *mut q::JSValue, _magic: c_int, _data: *mut q::JSValue) -> q::JSValue {
    // SAFETY : comme `call_lua` ; `argc` dit combien d'arguments se lisent.
    unsafe {
        let js = &*q::JS_GetRuntimeOpaque(q::JS_GetRuntime(ctx)).cast::<Js>();
        if argc >= 2 {
            js.report(&format!("{}{}", js.text(*argv), js.describe_error(*argv.add(1))));
        }
    }
    q::JS_UNDEFINED
}

/// QuickJS demande s'il doit couper le script en cours.
unsafe extern "C" fn interrupt(_: *mut q::JSContext, js: *mut c_void) -> c_int {
    // SAFETY : l'état donné à `JS_SetInterruptHandler`, en vie autant que son JavaScript.
    let js = unsafe { &*js.cast::<Js>() };
    // (L'horloge de la garde, dans les essais : le temps du script avance d'un pas à chaque demande.)
    if js.clock.guard_follows() {
        js.clock.advance(super::watch::step(js.guard));
    }
    let cut = js.late.verdict(&js.clock, js.deadline.get(), js.guard);
    if cut.is_some() {
        js.cut.set(cut);
    }
    c_int::from(cut.is_some())
}

/// Une promesse est rejetée sans que personne l'attrape, ou quelqu'un vient de l'attraper.
unsafe extern "C" fn rejection(ctx: *mut q::JSContext, promise: q::JSValue, reason: q::JSValue, handled: bool, js: *mut c_void) {
    // SAFETY : comme `interrupt` ; la promesse gardée est comptée.
    unsafe {
        let js = &*js.cast::<Js>();
        if handled {
            let mut all = js.rejected.borrow_mut();
            if let Some(i) = all.iter().position(|r| q::JS_VALUE_GET_PTR(r.0) == q::JS_VALUE_GET_PTR(promise)) {
                let (promise, _) = all.swap_remove(i);
                js.to_free.borrow_mut().push(promise);
            }
        } else {
            let why = js.describe_error(reason);
            js.rejected.borrow_mut().push((q::JS_DupValue(ctx, promise), why));
        }
    }
}

// ----------------------------------------------------------------------------------------------------------------
// L'état.
// ----------------------------------------------------------------------------------------------------------------

// SAFETY (tout le bloc) : l'état ne quitte pas le fil de la ressource ; `lua` est un état de Lua en vie, celui du fil en cours ; les valeurs de QuickJS sont comptées à la main,
// chacune rendue une fois.
impl Js {
    /// Le JavaScript de `res`, avec ses mots, prêt à lire un fichier.
    pub(super) fn new(engine: &Rc<Engine>, res: &Rc<Resource>) -> Result<Rc<Js>, String> {
        let tools = res.tools().ok_or("the resource has no prelude")?;
        let text = |e: mlua::Error| super::error_message(&e);
        // Ce qui est gardé dans le registre de Lua.
        let keep = |table: &mlua::Table| -> Result<(c_int, *const c_void), String> {
            let mut at = 0;
            unsafe { res.lua.exec_raw::<()>(table, |l| at = ffi::lua_ref(l, -1)) }.map_err(text)?;
            Ok((at, table.to_pointer()))
        };
        let kinds = [keep(&tools.vectors[0])?, keep(&tools.vectors[2])?, keep(&tools.reference)?];
        let (mut main, mut kept) = (null_mut(), [0; 2]);
        unsafe {
            res.lua.exec_raw::<()>((), |l| {
                main = ffi::lua_mainthread(l);
                for (f, kept) in [run as ffi::lua_CFunction, describe].into_iter().zip(&mut kept) {
                    ffi::lua_pushcclosurek(l, f, c"javascript".as_ptr(), 0, None);
                    *kept = ffi::lua_ref(l, -1);
                    ffi::lua_settop(l, -2);
                }
            })
        }
        .map_err(text)?;

        let used = Box::new(Cell::new(0usize));
        let memory = q::JSMallocFunctions { js_calloc: Some(js_calloc), js_malloc: Some(js_malloc), js_free: Some(js_free), js_realloc: Some(js_realloc), js_malloc_usable_size: Some(js_usable) };
        let (rt, ctx) = unsafe {
            let rt = q::JS_NewRuntime2(&raw const memory, (&raw const *used).cast_mut().cast());
            if rt.is_null() {
                return Err(FULL.to_owned());
            }
            if engine.settings.memory_max != 0 {
                q::JS_SetMemoryLimit(rt, engine.settings.memory_max as _);
            }
            q::JS_SetGCThreshold(rt, COLLECT_FROM as _);
            let ctx = q::JS_NewContext(rt);
            if ctx.is_null() {
                q::JS_FreeRuntime(rt);
                return Err(FULL.to_owned());
            }
            (rt, ctx)
        };
        let class = unsafe {
            let mut class = 0;
            q::JS_NewClassID(rt, &raw mut class);
            let def = q::JSClassDef { class_name: c"Function".as_ptr(), finalizer: Some(drop_held), gc_mark: None, call: Some(call_lua), exotic: null_mut() };
            q::JS_NewClass(rt, class, &raw const def);
            class
        };
        let js = Rc::new_cyclic(|me| Js {
            rt,
            ctx,
            me: me.clone(),
            lua: Cell::new(main),
            depth: Cell::new(0),
            dead: Cell::new(false),
            run: kept[0],
            describe: kept[1],
            kinds,
            class,
            function: Cell::new(q::JS_UNDEFINED),
            vectors: Cell::new([q::JS_UNDEFINED; 3]),
            error: Cell::new(q::JS_UNDEFINED),
            to_unref: RefCell::default(),
            to_free: RefCell::default(),
            rejected: RefCell::default(),
            seen: RefCell::default(),
            used,
            clock: engine.clock.clone(),
            guard: engine.guard,
            deadline: res.deadline.clone(),
            outage: res.outage.clone(),
            late: res.late.clone(),
            cut: Cell::new(None),
            engine: Rc::downgrade(engine),
            resource: Rc::downgrade(res),
        });
        unsafe {
            let opaque = Rc::as_ptr(&js).cast_mut().cast::<c_void>();
            q::JS_SetRuntimeOpaque(rt, opaque);
            q::JS_SetInterruptHandler(rt, Some(interrupt), opaque);
            q::JS_SetHostPromiseRejectionTracker(rt, Some(rejection), opaque);
        }
        js.prepare(res)?;
        Ok(js)
    }

    /// Les prototypes gardés, puis les mots habituels : `prelude.js` reçoit ce que rend `glue.lua`.
    fn prepare(&self, res: &Rc<Resource>) -> Result<(), String> {
        let text = |e: mlua::Error| super::error_message(&e);
        let glue = super::api::compiled(&GLUE_READY, "le lien du JavaScript", GLUE)?;
        let glue: mlua::Table = res.lua.load(glue).set_name("=javascript").set_mode(mlua::chunk::ChunkMode::Binary).call(()).map_err(text)?;
        let weak = (self.engine.clone(), self.resource.clone());
        let report = res.lua.create_function(move |_, words: mlua::LuaString| {
            if let (Some(engine), Some(res)) = (weak.0.upgrade(), weak.1.upgrade()) {
                engine.error(&res, &"JavaScript", &words.to_string_lossy());
            }
            Ok(())
        });
        glue.raw_set("report", report.map_err(text)?).map_err(text)?;
        unsafe {
            let before = self.enter(self.lua.get());
            let own = |code: &std::ffi::CStr| q::JS_Eval(self.ctx, code.as_ptr(), code.count_bytes() as _, c"prelude.js".as_ptr(), q::JS_EVAL_TYPE_GLOBAL as c_int);
            self.function.set(own(c"Function.prototype"));
            self.error.set(own(c"Error"));
            let mut lua = Err(FULL);
            let taken = res.lua.exec_raw::<()>(&glue, |l| {
                lua = self.take(l, -1, 0, &mut 0);
                if let Ok(lua) = lua {
                    // `spawn`, qui prend `[x, y, z]` pour une place.
                    ffi::lua_getfield(l, -1, c"spawn".as_ptr());
                    q::JS_SetPropertyStr(self.ctx, lua, c"place".as_ptr(), self.hold(l, -1, true));
                    ffi::lua_settop(l, -2);
                    q::JS_SetPropertyStr(self.ctx, lua, c"fault".as_ptr(), q::JS_NewCFunctionData(self.ctx, Some(fault), 2, 0, 0, null_mut()));
                }
            });
            let taken = taken.map_err(text);
            let done = (|| {
                taken?;
                let (made, mut lua) = (self.prelude()?, lua.map_err(str::to_owned)?);
                let back = q::JS_Call(self.ctx, made, q::JS_UNDEFINED, 1, &raw mut lua);
                self.free(&[made, lua]);
                if q::JS_IsException(back) {
                    return Err(self.exception());
                }
                self.vectors.set(self.install_vectors(back));
                q::JS_FreeValue(self.ctx, back);
                Ok(())
            })();
            self.leave(before);
            done
        }
    }

    /// La fonction de `prelude.js`. Son code préparé sert à toutes les ressources : l'analyser à chaque naissance coûterait plus que le reste.
    unsafe fn prelude(&self) -> Result<q::JSValue, String> {
        unsafe {
            let code = match PRELUDE_READY.get() {
                Some(ready) => q::JS_ReadObject(self.ctx, ready.as_ptr(), ready.len() as _, q::JS_READ_OBJ_BYTECODE as c_int),
                None => {
                    let text = CString::new(PRELUDE).map_err(|e| e.to_string())?;
                    let flags = (q::JS_EVAL_TYPE_GLOBAL | q::JS_EVAL_FLAG_COMPILE_ONLY) as c_int;
                    let code = q::JS_Eval(self.ctx, text.as_ptr(), PRELUDE.len() as _, c"prelude.js".as_ptr(), flags);
                    let mut len = 0;
                    let bytes = q::JS_WriteObject(self.ctx, &raw mut len, code, q::JS_WRITE_OBJ_BYTECODE as c_int);
                    if !bytes.is_null() {
                        let _ = PRELUDE_READY.set(std::slice::from_raw_parts(bytes, len as usize).to_vec());
                        q::js_free(self.ctx, bytes.cast());
                    }
                    code
                }
            };
            let f = if q::JS_IsException(code) { code } else { q::JS_EvalFunction(self.ctx, code) };
            if q::JS_IsException(f) { Err(self.exception()) } else { Ok(f) }
        }
    }

    /// Exécute un fichier ; l'erreur, avec son fichier et sa ligne.
    pub(super) fn load(&self, name: &str, code: &[u8]) -> Result<(), String> {
        if self.dead.get() {
            return Err("the JavaScript of this resource was stopped".to_owned());
        }
        let words = std::str::from_utf8(code).map_err(|_| "this file is not UTF-8 text".to_owned())?;
        let file = CString::new(name).map_err(|e| e.to_string())?;
        // QuickJS veut un zéro à la fin.
        let mut text = Vec::with_capacity(code.len() + 1);
        text.extend_from_slice(code);
        text.push(0);
        let done = unsafe {
            let before = self.enter(self.lua.get());
            let done = self.define(words).and_then(|()| {
                let back = q::JS_Eval(self.ctx, text.as_ptr().cast(), code.len() as _, file.as_ptr(), q::JS_EVAL_TYPE_GLOBAL as c_int);
                let done = if q::JS_IsException(back) { Err(self.exception()) } else { Ok(()) };
                q::JS_FreeValue(self.ctx, back);
                done
            });
            self.leave(before);
            done
        };
        crate::source::erase(&mut text);
        done
    }

    /// La mémoire prise, en octets.
    pub(super) fn memory(&self) -> usize {
        self.used.get()
    }

    /// Les fonctions de la couche que ce texte nomme deviennent des fonctions globales : un nom faux reste une vraie faute, avec sa ligne, et un nom jamais cité ne coûte rien.
    unsafe fn define(&self, code: &str) -> Result<(), String> {
        let mut names: Vec<&str> = Vec::new();
        {
            let mut seen = self.seen.borrow_mut();
            for word in code.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$')) {
                if word.starts_with(|c: char| c.is_ascii_uppercase()) && !seen.contains(word) {
                    seen.insert(word.to_owned());
                    names.push(word);
                }
            }
        }
        unsafe {
            let global = q::JS_GetGlobalObject(self.ctx);
            let mut done = Ok(());
            for name in names {
                let atom = q::JS_NewAtomLen(self.ctx, name.as_ptr().cast(), name.len() as _);
                if q::JS_HasProperty(self.ctx, global, atom) == 0 {
                    let mut f = q::JS_UNDEFINED;
                    done = self.protected(&mut |l| {
                        ffi::lua_pushlstring_(l, name.as_ptr().cast(), name.len());
                        if ffi::lua_gettable(l, ffi::LUA_GLOBALSINDEX) == ffi::LUA_TFUNCTION {
                            f = self.hold(l, -1, true);
                        }
                        Ok(())
                    });
                    if q::JS_IsObject(f) {
                        q::JS_DefinePropertyValueStr(self.ctx, f, c"name".as_ptr(), self.string(name), q::JS_PROP_CONFIGURABLE as c_int);
                        q::JS_DefinePropertyValue(self.ctx, global, atom, f, (q::JS_PROP_CONFIGURABLE | q::JS_PROP_WRITABLE) as c_int);
                    }
                }
                q::JS_FreeAtom(self.ctx, atom);
                if done.is_err() {
                    break;
                }
            }
            q::JS_FreeValue(self.ctx, global);
            done
        }
    }

    /// Fait `work` sous la protection de Lua, sur l'état du fil en cours : une erreur revient en texte.
    unsafe fn protected(&self, mut work: Work) -> Result<(), String> {
        unsafe {
            let l = self.lua.get();
            let top = ffi::lua_gettop(l);
            ffi::lua_rawgeti(l, ffi::LUA_REGISTRYINDEX, self.run.into());
            ffi::lua_pushlightuserdata(l, (&raw mut work).cast());
            if ffi::lua_pcall(l, 1, 0, 0) == ffi::LUA_OK {
                return Ok(());
            }
            if ffi::lua_type(l, -1) != ffi::LUA_TSTRING {
                ffi::lua_rawgeti(l, ffi::LUA_REGISTRYINDEX, self.describe.into());
                ffi::lua_insert(l, -2);
                ffi::lua_pcall(l, 1, 1, 0);
            }
            let mut len = 0usize;
            let text = ffi::lua_tolstring(l, -1, &raw mut len);
            let why = if text.is_null() { "an error without words".to_owned() } else { String::from_utf8_lossy(std::slice::from_raw_parts(text.cast(), len)).into_owned() };
            ffi::lua_settop(l, top);
            Err(why)
        }
    }

    /// Tout ce que la pile de Lua porte : rien, une valeur, ou un tableau de plusieurs.
    unsafe fn take_all(&self, l: *mut lua_State) -> Result<q::JSValue, Why> {
        unsafe {
            let (n, mut count) = (ffi::lua_gettop(l), 0);
            match n {
                0 => return Ok(q::JS_UNDEFINED),
                1 => return self.take(l, 1, 0, &mut count),
                _ => {}
            }
            let all = q::JS_NewArray(self.ctx);
            for i in 0..n {
                match self.take(l, i + 1, 0, &mut count) {
                    Ok(v) => q::JS_SetPropertyUint32(self.ctx, all, i as u32, v),
                    Err(why) => {
                        q::JS_FreeValue(self.ctx, all);
                        return Err(why);
                    }
                };
            }
            Ok(all)
        }
    }

    unsafe fn free(&self, values: &[q::JSValue]) {
        values.iter().for_each(|v| unsafe { q::JS_FreeValue(self.ctx, *v) });
    }

    /// Avant de faire tourner du JavaScript, depuis cet état de Lua ; rend ce que [`Js::leave`] remet.
    unsafe fn enter(&self, l: *mut lua_State) -> *mut lua_State {
        if self.depth.replace(self.depth.get() + 1) == 0 {
            unsafe {
                // Le jeu change de fil et de pile d'une image à l'autre.
                q::JS_UpdateStackTop(self.rt);
                q::JS_SetMaxStackSize(self.rt, stack_room() as _);
                self.sweep(l);
            }
        }
        self.lua.replace(l)
    }

    unsafe fn leave(&self, before: *mut lua_State) {
        if self.depth.get() == 1 {
            unsafe { self.settle() };
        }
        self.depth.set(self.depth.get() - 1);
        self.lua.set(before);
    }

    /// Rend ce que les deux ramasse-miettes ont lâché.
    unsafe fn sweep(&self, l: *mut lua_State) {
        unsafe {
            loop {
                let next = self.to_free.borrow_mut().pop();
                let Some(v) = next else { break };
                q::JS_FreeValue(self.ctx, v);
            }
            for r in self.to_unref.borrow_mut().drain(..) {
                ffi::lua_unref(l, r);
            }
        }
    }

    /// La suite des promesses, dans le temps qui reste au script ; puis celles que personne n'a attrapées.
    unsafe fn settle(&self) {
        unsafe {
            let mut ctx = null_mut();
            while q::JS_IsJobPending(self.rt) {
                if self.clock.guard_follows() {
                    self.clock.advance(super::watch::step(self.guard));
                }
                if let Some(cut) = self.late.verdict(&self.clock, self.deadline.get(), self.guard) {
                    self.dead.set(true);
                    let why = match cut {
                        Cut::Loop(done) => format!("its promises never stop ({} ms spent computing): a loop of `await` that waits for nothing?", done / 1000),
                        Cut::Slow(..) => cut.told(self.guard, "await"),
                    };
                    self.report(&format!("{why} The JavaScript of this resource is stopped"));
                    break;
                }
                if q::JS_ExecutePendingJob(self.rt, &raw mut ctx) < 0 {
                    let why = self.exception();
                    self.report(&why);
                }
            }
            let all = std::mem::take(&mut *self.rejected.borrow_mut());
            for (promise, why) in all {
                q::JS_FreeValue(self.ctx, promise);
                self.report(&format!("in a promise: {why}"));
            }
        }
    }

    fn report(&self, why: &str) {
        if let (Some(engine), Some(res)) = (self.engine.upgrade(), self.resource.upgrade()) {
            engine.error(&res, &"JavaScript", why);
        }
    }

    /// Lève `why` en JavaScript, avec la pile du script.
    unsafe fn throw(&self, why: &str) -> q::JSValue {
        unsafe {
            let mut words = self.string(why);
            let e = q::JS_CallConstructor(self.ctx, self.error.get(), 1, &raw mut words);
            q::JS_FreeValue(self.ctx, words);
            if q::JS_IsException(e) { e } else { q::JS_Throw(self.ctx, e) }
        }
    }

    /// L'exception en cours, prise et oubliée : un getter qui échoue pendant une copie.
    unsafe fn swallow(&self) -> Why {
        unsafe { q::JS_FreeValue(self.ctx, q::JS_GetException(self.ctx)) };
        "JavaScript raised an error while this value was read"
    }

    /// L'exception en cours : son fichier, sa ligne, ses mots, puis la pile.
    unsafe fn exception(&self) -> String {
        unsafe {
            let e = q::JS_GetException(self.ctx);
            let last = q::JS_IsUncatchableError(e);
            // Sans la place d'écrire une erreur, le moteur lève `null`.
            let mut why = if q::JS_IsNull(e) { "null was thrown, by the script or because its memory is full".to_owned() } else { self.describe_error(e) };
            q::JS_FreeValue(self.ctx, e);
            // Aucune erreur du moteur lui-même ne se rattrape, la mémoire pleine comprise (QuickJS-ng 0.18) : la garde a ses mots à elle.
            if last && why.contains("InternalError: interrupted") {
                let place = why.split_once(": ").map_or("", |p| p.0);
                why = format!("{place}: {}", self.cut.take().unwrap_or(Cut::Loop(self.guard)).told(self.guard, "await"));
                *self.outage.borrow_mut() = Some((why.clone(), 0));
            }
            why
        }
    }

    unsafe fn text(&self, v: q::JSValue) -> String {
        unsafe {
            let mut len = 0;
            let text = q::JS_ToCStringLen2(self.ctx, &raw mut len, v, false);
            if text.is_null() {
                self.swallow();
                return String::new();
            }
            let words = String::from_utf8_lossy(std::slice::from_raw_parts(text.cast::<u8>(), len as usize)).into_owned();
            q::JS_FreeCString(self.ctx, text);
            words
        }
    }

    unsafe fn describe_error(&self, e: q::JSValue) -> String {
        unsafe {
            let words = self.text(e);
            let stack = if q::JS_IsError(e) {
                let stack = q::JS_GetPropertyStr(self.ctx, e, c"stack".as_ptr());
                let text = self.text(stack);
                q::JS_FreeValue(self.ctx, stack);
                text
            } else {
                String::new()
            };
            told(&words, &stack)
        }
    }
}

/// `fichier:ligne: les mots`, puis la pile, dans la forme des erreurs de la couche.
fn told(words: &str, stack: &str) -> String {
    // Une ligne de la pile : « at nom (fichier:ligne:colonne) », ou « at fichier:ligne:colonne ».
    let place = stack.lines().find_map(|line| {
        let line = line.trim().trim_start_matches("at ");
        let line = line.rsplit_once('(').map_or(line, |(_, place)| place.trim_end_matches(')'));
        let (place, column) = line.rsplit_once(':')?;
        (column.parse::<u32>().is_ok() && place.rsplit_once(':').is_some_and(|(file, line)| file != "prelude.js" && line.parse::<u32>().is_ok())).then_some(place)
    });
    let stack: Vec<&str> = stack.lines().map(str::trim).filter(|l| !l.is_empty() && !l.contains("(prelude.js:")).collect();
    let place = place.map(|p| format!("{p}: ")).unwrap_or_default();
    if stack.is_empty() { format!("{place}{words}") } else { format!("{place}{words}\nstack traceback:\n\t{}", stack.join("\n\t")) }
}

impl Drop for Js {
    fn drop(&mut self) {
        // SAFETY : plus personne ne tient cet état : ni Lua (`JsRef`), ni la ressource. Lua peut être déjà fermé : ce que JavaScript lâche reste dans `to_unref`, sans suite.
        unsafe {
            let kept = std::mem::take(&mut *self.to_free.borrow_mut());
            self.free(&kept);
            for (promise, _) in std::mem::take(&mut *self.rejected.borrow_mut()) {
                q::JS_FreeValue(self.ctx, promise);
            }
            self.free(&self.vectors.get());
            self.free(&[self.function.get(), self.error.get()]);
            q::JS_FreeContext(self.ctx);
            q::JS_FreeRuntime(self.rt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::told;

    #[test]
    fn an_error_tells_its_place_first() {
        assert_eq!(told("TypeError: x", "    at f (client.js:3:11)\n    at <eval> (client.js:9:1)\n"), "client.js:3: TypeError: x\nstack traceback:\n\tat f (client.js:3:11)\n\tat <eval> (client.js:9:1)");
        assert_eq!(told("SyntaxError: y", "    at client.js:7:2\n"), "client.js:7: SyntaxError: y\nstack traceback:\n\tat client.js:7:2");
        assert_eq!(told("Error: z", "    at on (prelude.js:4:2)\n    at client.js:1:1\n"), "client.js:1: Error: z\nstack traceback:\n\tat client.js:1:1");
        assert_eq!(told("un texte", ""), "un texte");
    }
}
