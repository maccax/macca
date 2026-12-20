//! Le chemin court d'une native : le script appelle une fonction C de Luau, qui lit ses arguments sur la pile et appelle l'hôte, sans passer
//! par mlua ni par une fonction Lua. Il ne sert que le cas ordinaire : des nombres, des booléens, des noms, des entités, des vecteurs, du genre
//! attendu. Au moindre écart (un genre inhabituel, une garde, un objet par adresse), il rend la main au chemin long, qui sait tout faire et
//! dit les erreurs ; rien n'a encore été appelé.

use std::ffi::{c_int, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::{Rc, Weak};
use std::sync::Arc;

use mlua::ffi::{self, lua_State};
use mlua::{Function, Lua};

use super::screen::Screen;
use super::things::{Known, Things};
use super::{Engine, Resource};
use crate::host::NativeBlock;
use crate::natives::{Kind, Native, Passing};

/// Les variables rendues au script, au plus (`out`) ; au-delà, le chemin long.
const OUTS: usize = 6;

/// Une fonction de la couche écrite en Rust : tant de valeurs rendues, ou `None` pour laisser répondre la native du même nom.
pub(super) type Returned = Result<Option<c_int>, String>;
pub(super) type Direct = fn(&Stack) -> Returned;

struct Short {
    /// La native, et si le chemin court sait la faire.
    native: Option<(Arc<Native>, bool)>,
    /// Ce qui répond avant elle, ou à sa place, et son nom.
    direct: Option<(&'static str, Direct)>,
    engine: Weak<Engine>,
    resource: Weak<Resource>,
}

/// Les cases d'une native, remplies dans l'ordre de ses arguments.
pub(super) struct Args {
    slots: [u64; crate::host::ARGUMENTS_SLOTS],
    n: usize,
}

impl Args {
    pub fn new() -> Args {
        Args { slots: [0; crate::host::ARGUMENTS_SLOTS], n: 0 }
    }

    #[inline]
    pub fn wide(mut self, slot: u64) -> Args {
        self.slots[self.n] = slot;
        self.n += 1;
        self
    }

    #[inline]
    pub fn integer(self, n: i64) -> Args {
        self.wide(n as i32 as i64 as u64)
    }

    #[inline]
    pub fn flag(self, on: bool) -> Args {
        self.wide(on.into())
    }

    #[inline]
    pub fn float(self, x: f32) -> Args {
        self.wide(x.to_bits().into())
    }

    #[inline]
    pub fn hash(self, hash: u32) -> Args {
        self.wide(hash.into())
    }

    #[inline]
    pub fn name(self, name: &str) -> Args {
        self.hash(crate::hash::joaat(name.as_bytes()))
    }

    #[inline]
    pub fn entity(self, [a, b]: [u64; 2]) -> Args {
        self.wide(a).wide(b)
    }

    /// Des octets tels quels, dans les cases mêmes (`bytes(n)` dans la table).
    pub fn bytes(self, block: &[u8]) -> Args {
        block.chunks_exact(8).fold(self, |args, b| args.wide(u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])))
    }

    #[inline]
    pub fn vector(self, v: [f32; 3]) -> Args {
        let [x, y, z] = v.map(|x| u64::from(x.to_bits()));
        self.wide(x | y << 32).wide(z)
    }
}

/// Un appel en cours : ses arguments, sur la pile de Luau, et de quoi y poser les réponses. Les places commencent à 1.
pub(super) struct Stack<'a> {
    state: *mut lua_State,
    pub engine: &'a Rc<Engine>,
    resource: &'a Rc<Resource>,
    /// Le numéro de la native du même nom.
    pub own: u32,
}

// SAFETY (tout le bloc) : `state` est la pile de l'appel en cours, vivante tant que la `Stack` l'est. Chaque lecture suit celle du genre ; une
// place au-delà des arguments a le genre LUA_TNONE. Les réponses tiennent dans les vingt places que Luau garantit.
impl Stack<'_> {
    fn kind(&self, at: c_int) -> c_int {
        unsafe { ffi::lua_type(self.state, at) }
    }

    pub fn count(&self) -> c_int {
        unsafe { ffi::lua_gettop(self.state) }
    }

    pub fn is_bool(&self, at: c_int) -> bool {
        self.kind(at) == ffi::LUA_TBOOLEAN
    }

    /// Un nombre, ou un texte qui en est un.
    pub fn number(&self, at: c_int) -> Option<f64> {
        if !matches!(self.kind(at), ffi::LUA_TNUMBER | ffi::LUA_TSTRING) {
            return None;
        }
        let mut good = 0;
        let x = unsafe { ffi::lua_tonumberx(self.state, at, &raw mut good) };
        (good != 0).then_some(x)
    }

    pub fn float(&self, at: c_int, default: f32) -> f32 {
        self.number(at).map_or(default, |x| x as f32)
    }

    pub fn integer(&self, at: c_int) -> i64 {
        self.number(at).map_or(0, |x| x.floor() as i64)
    }

    /// Vrai comme pour le jeu précédent : ni `nil`, ni `false`, ni 0.
    pub fn flag(&self, at: c_int) -> bool {
        match self.kind(at) {
            ffi::LUA_TNIL | ffi::LUA_TNONE => false,
            ffi::LUA_TBOOLEAN => unsafe { ffi::lua_toboolean(self.state, at) != 0 },
            _ => self.number(at) != Some(0.0),
        }
    }

    /// Un texte ; un nombre s'écrit, rien donne un texte vide.
    pub fn text(&self, at: c_int) -> String {
        match self.kind(at) {
            ffi::LUA_TSTRING | ffi::LUA_TNUMBER => {
                let mut long = 0usize;
                let bytes = unsafe { std::slice::from_raw_parts(ffi::lua_tolstring(self.state, at, &raw mut long).cast::<u8>(), long) };
                String::from_utf8_lossy(bytes).into_owned()
            }
            ffi::LUA_TBOOLEAN => self.flag(at).to_string(),
            _ => String::new(),
        }
    }

    /// Un nom, ou son empreinte.
    pub fn hash(&self, at: c_int) -> u32 {
        if self.kind(at) == ffi::LUA_TSTRING { crate::hash::joaat(self.text(at).as_bytes()) } else { self.integer(at) as u32 }
    }

    pub fn vector3(&self, at: c_int) -> Option<[f32; 3]> {
        (self.kind(at) == ffi::LUA_TVECTOR).then(|| unsafe {
            let v = ffi::lua_tovector(self.state, at);
            [*v, *v.add(1), *v.add(2)]
        })
    }

    /// Un vecteur, ou trois nombres à la suite.
    pub fn vector(&self, at: c_int) -> [f32; 3] {
        self.vector3(at).unwrap_or_else(|| std::array::from_fn(|i| self.float(at + i as c_int, 0.0)))
    }

    /// Rouge, vert, bleu, opacité, de 0 à 255 ; 255 sans rien.
    pub fn color(&self, at: c_int) -> [u8; 4] {
        std::array::from_fn(|i| self.float(at + i as c_int, 255.0).clamp(0.0, 255.0) as u8)
    }

    pub fn give_number(&self, x: f64) -> Returned {
        unsafe { ffi::lua_pushnumber(self.state, x) };
        Ok(Some(1))
    }

    pub fn give_bool(&self, b: bool) -> Returned {
        unsafe { ffi::lua_pushboolean(self.state, b.into()) };
        Ok(Some(1))
    }

    pub fn give_nil(&self) -> Returned {
        unsafe { ffi::lua_pushnil(self.state) };
        Ok(Some(1))
    }

    pub fn give_text(&self, text: &str) -> Returned {
        unsafe { ffi::lua_pushlstring_(self.state, text.as_ptr().cast(), text.len()) };
        Ok(Some(1))
    }

    /// Un argument, rendu tel quel.
    pub fn give_back(&self, at: c_int) -> Returned {
        unsafe { ffi::lua_pushvalue(self.state, at) };
        Ok(Some(1))
    }

    pub fn host(&self) -> Option<&dyn crate::host::Host> {
        self.engine.host.as_deref()
    }

    /// L'écran de la ressource ; à ne pas garder d'un appel à l'autre.
    pub fn screen(&self) -> std::cell::RefMut<'_, Screen> {
        self.resource.screen.borrow_mut()
    }

    /// Une ligne à la console, au nom de la ressource.
    pub fn say(&self, text: &str) {
        self.engine.output.line(&format!("{} {text}", self.resource.label));
    }

    /// L'heure de GetGameTimer.
    pub fn game_ms(&self) -> u64 {
        self.host().map_or_else(|| self.engine.clock.micros() / 1000, |h| h.game_time_ms())
    }

    /// Une native du jeu, ses cases déjà remplies ; ses deux cases de retour.
    pub fn native(&self, id: u32, arguments: &[u64], returns: u32) -> Result<[u64; 2], String> {
        let Some(host) = self.host() else { return Err("no game host available".to_owned()) };
        let mut block = NativeBlock::default();
        block.arguments[..arguments.len()].copy_from_slice(arguments);
        block.argument_slots = arguments.len() as u32;
        block.return_slots = returns;
        host.call_native(id, &mut block)?;
        Ok([block.returns[0], block.returns[1]])
    }

    pub fn call(&self, id: u32, args: Args, returns: u32) -> Result<[u64; 2], String> {
        self.native(id, &args.slots[..args.n], returns)
    }

    /// Une native fermée aux scripts, dont nous faisons nous-mêmes les arguments.
    pub fn call_own(&self, id: u32, args: Args, returns: u32) -> Result<[u64; 2], String> {
        self.host().inspect(|h| h.own_call(true));
        let done = self.call(id, args, returns);
        self.host().inspect(|h| h.own_call(false));
        done
    }

    /// Après ces arguments, l'adresse d'un objet comme en font les scripts du jeu (`address(n)` dans la table), à 8 d'un multiple de 16.
    pub fn call_object(&self, id: u32, args: Args, block: &[u8]) -> Result<[u64; 2], String> {
        let mut held = held(block, 8)?;
        self.call(id, args.wide(held.as_mut_ptr() as u64 + 8), 0)
    }

    /// Après ces arguments, l'adresse d'un bloc aligné sur 16 (`in(n)` dans la table), pour une native fermée aux scripts.
    pub fn call_lent(&self, id: u32, args: Args, block: &[u8]) -> Result<[u64; 2], String> {
        let mut held = held(block, 0)?;
        self.call_own(id, args.wide(held.as_mut_ptr() as u64), 1)
    }

    /// Entre ces arguments, l'adresse d'une variable que la native remplit ; puis ce qu'elle a répondu, et la variable.
    pub fn call_out(&self, id: u32, args: Args, after: Args) -> Result<(bool, [u64; 2]), String> {
        let mut out = [0u128; 5];
        let args = after.slots[..after.n].iter().fold(args.wide(out.as_mut_ptr() as u64), |args, &slot| args.wide(slot));
        let good = self.call(id, args, 1)?[0] as u8 != 0;
        // La native a écrit par cette adresse.
        let word = unsafe { std::ptr::read_volatile(&raw const out[0]) };
        Ok((good, [word as u64, (word >> 64) as u64]))
    }

    /// Un objet d'un inventaire : après ces arguments, son identifiant s'il le faut, un rang s'il le faut, puis la fiche que la native remplit.
    pub fn call_for(&self, id: u32, args: Args, guid: Option<u128>, rank: Option<i64>, own: bool) -> Result<(bool, [u128; 8]), String> {
        let (given, mut out) = ([guid.unwrap_or(0); 2], [0u128; 8]);
        let args = if guid.is_some() { args.wide(given.as_ptr() as u64) } else { args };
        let args = if let Some(rank) = rank { args.integer(rank) } else { args };
        let args = args.wide(out.as_mut_ptr() as u64);
        let good = if own { self.call_own(id, args, 1) } else { self.call(id, args, 0) }?[0] as u8 != 0;
        // La native a écrit par cette adresse.
        Ok((good, unsafe { std::ptr::read_volatile(&raw const out) }))
    }

    /// Après ces arguments, l'identifiant d'un objet, puis un motif.
    pub fn call_guid(&self, id: u32, args: Args, guid: u128, why: u32) -> Result<[u64; 2], String> {
        let given = [guid; 2];
        self.call_own(id, args.wide(given.as_ptr() as u64).hash(why), 1)
    }

    /// Une native qui prend l'adresse d'une entité, et peut l'effacer.
    pub fn call_ref(&self, id: u32, entity: [u64; 2]) -> Result<[u64; 2], String> {
        let mut held = [u128::from(entity[0]) | u128::from(entity[1]) << 64, 0];
        self.call(id, Args::new().wide(held.as_mut_ptr() as u64), 0)
    }

    /// L'entité de ce numéro, telle que le jeu la connaît.
    pub fn entity(&self, at: c_int) -> Result<[u64; 2], String> {
        let number = self.integer(at);
        self.engine.entities.borrow().reference(number).ok_or_else(|| format!("argument {at}: {number} is not an entity returned by a native"))
    }

    pub fn give_entity(&self, reference: [u64; 2]) -> Returned {
        let number = self.engine.entities.borrow_mut().number(reference);
        self.give_number(number as f64)
    }

    pub fn give_vector(&self, [x, y, z]: [f32; 3]) -> Returned {
        unsafe { ffi::lua_pushvector(self.state, x, y, z) };
        Ok(Some(1))
    }

    pub fn things(&self) -> std::cell::RefMut<'_, Things> {
        self.resource.things.borrow_mut()
    }

    /// Ce que l'hôte sait du jeu, lu une fois.
    pub fn known(&self) -> &Known {
        self.engine.known.get_or_init(|| Known::read(&self.host().map_or_else(String::new, |h| h.compat_values())))
    }

    /// La ressource : son nom, et le numéro de cette mise en marche.
    pub fn name(&self) -> &str {
        &self.resource.name
    }

    pub fn number_of_resource(&self) -> u32 {
        self.resource.number
    }

    /// La largeur de l'écran pour une hauteur de 1.
    pub fn aspect(&self, native: u32) -> Result<f32, String> {
        let x = f32::from_bits(self.native(native, &[], 1)?[0] as u32);
        Ok(if x > 0.1 { x } else { 16.0 / 9.0 })
    }

    /// Où un point du monde se voit, en part de l'écran.
    pub fn on_screen(&self, native: u32, at: [f32; 3]) -> Result<Option<[f32; 2]>, String> {
        let mut out = [[0u128; 5]; 2];
        let [x, y, z] = at.map(|x| u64::from(x.to_bits()));
        let [to_x, to_y] = &mut out;
        let seen = self.native(native, &[x | y << 32, z, to_x.as_mut_ptr() as u64, to_y.as_mut_ptr() as u64], 1)?[0] != 0;
        // La native a écrit par ces adresses.
        Ok(seen.then(|| [0, 1].map(|i| f32::from_bits(unsafe { std::ptr::read_volatile(&raw const out[i][0]) } as u32))))
    }
}

/// La mémoire prêtée à une native : `block` à cette place, puis des zéros, toujours plus long que ce qu'elle lit. Un bloc juste assez long pour nos
/// champs laissait lire la suite au hasard : un geste envoyait le joueur à l'autre bout de la ville (20/12/2026).
pub(super) const LENT: usize = 512;
pub(super) fn held(block: &[u8], at: usize) -> Result<[u128; LENT / 16], String> {
    let mut bytes = [0u8; LENT];
    bytes.get_mut(at..at + block.len()).ok_or("a block too long for a native")?.copy_from_slice(block);
    Ok(std::array::from_fn(|i| {
        let mut word = [0u8; 16];
        word.copy_from_slice(&bytes[i * 16..i * 16 + 16]);
        u128::from_le_bytes(word)
    }))
}

/// Ce qu'un appel devient.
enum Outcome {
    /// Tant de valeurs sont sur la pile.
    Done(c_int),
    /// Au chemin long, avec les mêmes arguments.
    Long,
    /// L'hôte a refusé : le message du script.
    Refused(String),
}

/// Le chemin court sait-il faire cette native ?
fn knows(native: &Native) -> bool {
    let simple = |k: Kind| matches!(k, Kind::Integer | Kind::Natural | Kind::Float | Kind::Bool | Kind::Hash | Kind::Entity | Kind::Vector);
    let outs = native.arguments.iter().filter(|a| a.passing == Passing::Out).count();
    !native.vm
        && !native.reads_disabled
        && native.guards.is_empty()
        && outs <= OUTS
        && (native.return_kind == Kind::Nothing || simple(native.return_kind))
        && native.arguments.iter().all(|a| a.cache || simple(a.kind) && matches!(a.passing, Passing::Value | Passing::Out))
}

/// La fonction de ce nom pour les scripts de `resource` : `direct` d'abord s'il y en a une, puis la native, par le chemin court s'il sait la faire,
/// sinon par `long`.
pub(super) fn function(
    lua: &Lua,
    (engine, resource): (&Weak<Engine>, &Weak<Resource>),
    direct: Option<(&'static str, Direct)>,
    native: Option<&Arc<Native>>,
    long: Option<Function>,
) -> mlua::Result<Option<Function>> {
    let native = native.map(|n| (n.clone(), knows(n)));
    if direct.is_none() && !native.as_ref().is_some_and(|n| n.1) {
        return Ok(None);
    }
    let short = Short { native, direct, engine: engine.clone(), resource: resource.clone() };
    // SAFETY : la fonction C et ses deux valeurs gardées, posées selon l'ordre de Luau ; la mémoire de `Short` est à Luau, qui la rend par `forget`.
    unsafe {
        lua.exec_raw(long, |state| {
            let place = ffi::lua_newuserdatadtor(state, size_of::<Short>(), forget).cast::<Short>();
            place.write(short);
            ffi::lua_insert(state, -2);
            ffi::lua_pushcclosurek(state, call, c"native".as_ptr(), 2, None);
        })
    }
    .map(Some)
}

/// # Safety
/// Appelée par Luau pour la mémoire posée par [`function`].
unsafe extern "C" fn forget(_: *mut lua_State, place: *mut c_void) {
    // SAFETY : la valeur posée par `function`, rendue une seule fois.
    unsafe { place.cast::<Short>().drop_in_place() };
}

/// # Safety
/// Appelée par Luau, avec les deux valeurs gardées de [`function`].
unsafe extern "C-unwind" fn call(state: *mut lua_State) -> c_int {
    // SAFETY : la première valeur gardée est le `Short` posé par `function`, vivant tant que la fonction l'est. Aucune valeur de Rust à rendre
    // n'est encore là quand une erreur de Luau part.
    unsafe {
        let short = &*ffi::lua_touserdata(state, ffi::lua_upvalueindex(1)).cast::<Short>();
        let outcome = catch_unwind(AssertUnwindSafe(|| run(state, short))).unwrap_or_else(|_| Outcome::Refused("internal error".to_owned()));
        match outcome {
            Outcome::Done(n) => n,
            Outcome::Long => {
                let given = ffi::lua_gettop(state);
                ffi::lua_pushvalue(state, ffi::lua_upvalueindex(2));
                ffi::lua_insert(state, 1);
                ffi::lua_call(state, given, ffi::LUA_MULTRET);
                ffi::lua_gettop(state)
            }
            Outcome::Refused(message) => {
                ffi::luaL_where(state, 1);
                ffi::lua_pushlstring_(state, message.as_ptr().cast(), message.len());
                drop(message);
                ffi::lua_concat(state, 2);
                ffi::lua_error(state)
            }
        }
    }
}

/// Un entier, donné par un nombre entier ou un booléen ; autre chose : le chemin long.
///
/// # Safety
/// `state` est la pile d'un appel en cours.
unsafe fn integer(state: *mut lua_State, at: c_int, kind: c_int) -> Option<i64> {
    // SAFETY : le genre est déjà vérifié.
    unsafe {
        match kind {
            ffi::LUA_TNUMBER => {
                let x = ffi::lua_tonumberx(state, at, std::ptr::null_mut());
                (x.fract() == 0.0 && x.abs() < 9.0e15).then_some(x as i64)
            }
            ffi::LUA_TBOOLEAN => Some(i64::from(ffi::lua_toboolean(state, at) != 0)),
            _ => None,
        }
    }
}

/// # Safety
/// `state` est la pile de l'appel de cette native.
unsafe fn run(state: *mut lua_State, short: &Short) -> Outcome {
    let (Some(engine), Some(resource)) = (short.engine.upgrade(), short.resource.upgrade()) else {
        return if short.native.is_some() { Outcome::Long } else { Outcome::Refused("the resource is stopping".to_owned()) };
    };
    let engine: &Rc<Engine> = &engine;
    if let Some((name, direct)) = short.direct {
        let own = short.native.as_ref().map_or(0, |n| n.0.id);
        match direct(&Stack { state, engine, resource: &resource, own }) {
            Ok(Some(given)) => return Outcome::Done(given),
            Ok(None) => {}
            Err(why) => return Outcome::Refused(format!("{name}: {why}")),
        }
    }
    let Some((native, true)) = &short.native else { return Outcome::Long };
    let Some(host) = engine.host.as_deref() else { return Outcome::Long };
    let mut block = NativeBlock::default();
    // Les variables de la native, alignées sur 16, avec de la place en plus : une native qui écrit un peu trop ne touche rien d'autre.
    let mut outs = [[0u128; 5]; OUTS];
    let mut kinds = [Kind::Nothing; OUTS];
    let (mut slot, mut at, mut out) = (0usize, 1 as c_int, 0usize);
    // SAFETY : on ne lit que des places de la pile, après leur genre ; une place au-delà des arguments a le genre LUA_TNONE.
    unsafe {
        for arg in &native.arguments {
            if arg.cache {
                block.arguments[slot] = arg.default.unwrap_or(0);
                slot += 1;
                continue;
            }
            if arg.passing == Passing::Out {
                block.arguments[slot] = outs[out].as_mut_ptr() as u64;
                kinds[out] = arg.kind;
                out += 1;
                slot += 1;
                continue;
            }
            let kind = ffi::lua_type(state, at);
            if arg.kind == Kind::Vector {
                let c = if kind == ffi::LUA_TVECTOR {
                    let v = ffi::lua_tovector(state, at);
                    at += 1;
                    [*v, *v.add(1), *v.add(2)]
                } else {
                    let mut c = [0.0f32; 3];
                    for x in &mut c {
                        if ffi::lua_type(state, at) != ffi::LUA_TNUMBER {
                            return Outcome::Long;
                        }
                        *x = ffi::lua_tonumberx(state, at, std::ptr::null_mut()) as f32;
                        at += 1;
                    }
                    c
                };
                block.arguments[slot] = u64::from(c[0].to_bits()) | u64::from(c[1].to_bits()) << 32;
                block.arguments[slot + 1] = u64::from(c[2].to_bits());
                slot += 2;
                continue;
            }
            if kind == ffi::LUA_TNIL || kind == ffi::LUA_TNONE {
                block.arguments[slot] = arg.default.unwrap_or(0);
                slot += arg.kind.slots();
                at += 1;
                continue;
            }
            match arg.kind {
                Kind::Float => {
                    if kind != ffi::LUA_TNUMBER {
                        return Outcome::Long;
                    }
                    let x = ffi::lua_tonumberx(state, at, std::ptr::null_mut());
                    if !x.is_finite() || x.abs() > f64::from(f32::MAX) {
                        return Outcome::Long;
                    }
                    block.arguments[slot] = u64::from((x as f32).to_bits());
                }
                Kind::Hash if kind == ffi::LUA_TSTRING => {
                    let mut long = 0usize;
                    let text = ffi::lua_tolstring(state, at, &raw mut long);
                    block.arguments[slot] = u64::from(crate::hash::joaat(std::slice::from_raw_parts(text.cast(), long)));
                }
                wanted => {
                    let Some(n) = integer(state, at, kind) else { return Outcome::Long };
                    match wanted {
                        Kind::Integer => block.arguments[slot] = n as i32 as i64 as u64,
                        Kind::Natural | Kind::Hash => block.arguments[slot] = u64::from(n as u32),
                        Kind::Bool => block.arguments[slot] = u64::from(n != 0),
                        Kind::Entity => {
                            let Some(reference) = engine.entities.borrow().reference(n) else { return Outcome::Long };
                            block.arguments[slot..slot + 2].copy_from_slice(&reference);
                            slot += 1;
                        }
                        _ => return Outcome::Long,
                    }
                }
            }
            slot += 1;
            at += 1;
        }
    }
    block.argument_slots = slot as u32;
    block.return_slots = native.return_kind.slots() as u32;
    if let Err(why) = host.call_native(native.id, &mut block) {
        return Outcome::Refused(format!("{}: {why}", native.name));
    }
    // SAFETY : la pile a toujours vingt places libres à l'entrée d'une fonction C, et sept valeurs au plus partent.
    unsafe {
        let mut given = 0;
        if native.return_kind != Kind::Nothing {
            give(state, engine, native.return_kind, [block.returns[0], block.returns[1]]);
            given += 1;
        }
        for (kind, memory) in kinds.iter().zip(&outs).take(out) {
            // Un booléen s'écrit sur un octet.
            let first = if *kind == Kind::Bool { u64::from(memory[0] as u8) } else { memory[0] as u64 };
            give(state, engine, *kind, [first, (memory[0] >> 64) as u64]);
            given += 1;
        }
        Outcome::Done(given)
    }
}

/// Une valeur du jeu, posée sur la pile.
///
/// # Safety
/// Il reste une place sur la pile.
unsafe fn give(state: *mut lua_State, engine: &Engine, kind: Kind, r: [u64; 2]) {
    // SAFETY : une place, posée une fois.
    unsafe {
        match kind {
            Kind::Integer | Kind::Hash => ffi::lua_pushnumber(state, f64::from(r[0] as u32 as i32)),
            Kind::Natural => ffi::lua_pushnumber(state, f64::from(r[0] as u32)),
            Kind::Float => ffi::lua_pushnumber(state, f64::from(f32::from_bits(r[0] as u32))),
            Kind::Bool => ffi::lua_pushboolean(state, c_int::from(r[0] != 0)),
            Kind::Entity => {
                let number = engine.entities.borrow_mut().number(r);
                ffi::lua_pushnumber(state, number as f64);
            }
            Kind::Vector => ffi::lua_pushvector(state, f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)),
            _ => ffi::lua_pushnil(state),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::natives::TableNatives;

    #[test]
    fn a_native_never_reads_past_what_we_lend() {
        let t = TableNatives::builtin();
        let natives = t.all();
        for n in natives.iter().map(|n| &***n).chain(t.exploration.values().map(|n| &**n)) {
            for a in &n.arguments {
                let reads = match (a.kind, a.passing) {
                    (Kind::Address(n), _) => usize::from(n) + 8,
                    (Kind::Block(n), Passing::In) => usize::from(n),
                    _ => 0,
                };
                assert!(reads <= LENT, "{} lit {reads} octets", n.name);
            }
        }
        // Nos champs, à leur place ; tout le reste à zéro.
        let words = held(&[7; 84], 8).unwrap();
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        assert!(bytes[8..92].iter().all(|&b| b == 7) && bytes[..8].iter().chain(&bytes[92..]).all(|&b| b == 0) && bytes.len() == LENT);
        assert!(held(&[0; LENT], 8).is_err());
    }
}
