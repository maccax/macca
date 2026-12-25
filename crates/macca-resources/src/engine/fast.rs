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

use super::{Engine, Resource};
use crate::compat::{ANSWERS, ARGUMENTS, Call, Text, Word};
use crate::host::NativeBlock;
use crate::natives::{Angle, Argument, Guard, Kind, Native, Passing, Said};

/// Les variables rendues au script, au plus (`out`) ; au-delà, le chemin long.
const OUTS: usize = 6;

/// Une fonction de la couche écrite en Rust : tant de valeurs rendues, ou `None` pour laisser répondre la native du même nom.
pub(super) type Returned = Result<Option<c_int>, String>;
pub(super) type Direct = fn(&Stack) -> Returned;

/// Ce qui répond avant une native, ou à sa place, et son nom.
#[derive(Clone, Copy)]
pub(super) enum Own {
    Rust(&'static str, Direct),
    /// La fonction de ce numéro dans `macca-compat.dll`.
    Lent(&'static str, u32),
}

struct Short {
    /// La native, et si le chemin court sait la faire.
    native: Option<(Arc<Native>, bool)>,
    direct: Option<Own>,
    engine: Weak<Engine>,
    resource: Weak<Resource>,
    /// Son numéro.
    owner: u32,
    /// Ce qu'elle crée, à retirer avec la ressource ; ce qu'elle retire.
    made: Option<super::owned::What>,
    gone: Option<super::owned::What>,
    /// Où sont les personnages qui doivent avoir certaines parties, et lesquelles (la garde `parts`).
    parts: Box<[(usize, bool, u128)]>,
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
    pub fn entity(self, [a, b]: [u64; 2]) -> Args {
        self.wide(a).wide(b)
    }

    #[inline]
    pub fn vector(self, [x, y, z]: [f32; 3]) -> Args {
        self.wide(u64::from(x.to_bits()) | u64::from(y.to_bits()) << 32).wide(z.to_bits().into())
    }
}

/// Un appel en cours : ses arguments, sur la pile de Luau, et de quoi y poser les réponses. Les places commencent à 1.
pub(super) struct Stack<'a> {
    state: *mut lua_State,
    pub engine: &'a Rc<Engine>,
}

// SAFETY (tout le bloc) : `state` est la pile de l'appel en cours, vivante tant que la `Stack` l'est. Chaque lecture suit celle du genre ; une
// place au-delà des arguments a le genre LUA_TNONE. Les réponses tiennent dans les vingt places que Luau garantit.
impl Stack<'_> {
    fn kind(&self, at: c_int) -> c_int {
        unsafe { ffi::lua_type(self.state, at) }
    }

    /// Le script a donné quelque chose à cette place.
    pub fn given(&self, at: c_int) -> bool {
        !matches!(self.kind(at), ffi::LUA_TNONE | ffi::LUA_TNIL)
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

    pub fn integer(&self, at: c_int) -> i64 {
        self.number(at).map_or(0, |x| x.floor() as i64)
    }

    /// Un nom ou son empreinte.
    pub fn hash(&self, at: c_int) -> u32 {
        if self.kind(at) == ffi::LUA_TSTRING {
            let mut len = 0;
            let text = unsafe { ffi::lua_tolstring(self.state, at, &raw mut len) };
            return crate::hash::joaat(unsafe { std::slice::from_raw_parts(text.cast(), len) });
        }
        self.integer(at) as u32
    }

    /// Les nombres des arguments à la suite, depuis celui-ci : un vecteur en vaut trois, un booléen 0 ou 1, un absent rien.
    pub fn flat<const N: usize>(&self, first: c_int) -> Result<[Option<f32>; N], String> {
        let (mut out, mut n) = ([None; N], 0);
        for at in first..=unsafe { ffi::lua_gettop(self.state) } {
            let (values, many) = match self.kind(at) {
                ffi::LUA_TVECTOR => {
                    let v = unsafe { ffi::lua_tovector(self.state, at) };
                    ([0, 1, 2].map(|i| Some(unsafe { *v.add(i) })), 3)
                }
                ffi::LUA_TBOOLEAN => ([Some(f32::from(u8::from(unsafe { ffi::lua_toboolean(self.state, at) } != 0))), None, None], 1),
                _ => ([self.number(at).map(|x| x as f32), None, None], 1),
            };
            for value in values.into_iter().take(many) {
                if n < N {
                    out[n] = value;
                    n += 1;
                }
            }
        }
        if out.iter().flatten().all(|x| x.is_finite()) { Ok(out) } else { Err("a finite number is expected".to_owned()) }
    }

    pub fn give_bool(&self, b: bool) -> Returned {
        unsafe { ffi::lua_pushboolean(self.state, b.into()) };
        Ok(Some(1))
    }

    pub fn give_vectors(&self, vectors: &[[f32; 3]]) -> Returned {
        for v in vectors {
            unsafe { ffi::lua_pushvector(self.state, v[0], v[1], v[2]) };
        }
        Ok(Some(vectors.len() as c_int))
    }

    /// Un appel à `macca-compat.dll` : les arguments tels quels, puis ses réponses.
    fn lent(&self, number: u32, resource: u32) -> Returned {
        let Some(dll) = self.engine.lent.dll else { return Err("macca-compat.dll is not there".to_owned()) };
        let count = unsafe { ffi::lua_gettop(self.state) }.clamp(0, ARGUMENTS as c_int);
        let game = self.engine.game();
        let mut call = Call { resource, count: count as u32, arguments: [Word::NIL; ARGUMENTS], answers: [Word::NIL; ANSWERS], game: &game };
        for (word, at) in call.arguments.iter_mut().zip(1..=count) {
            *word = unsafe {
                match self.kind(at) {
                    ffi::LUA_TNUMBER => Word::number(ffi::lua_tonumberx(self.state, at, std::ptr::null_mut())),
                    ffi::LUA_TBOOLEAN => Word::bool(ffi::lua_toboolean(self.state, at) != 0),
                    ffi::LUA_TVECTOR => {
                        let v = ffi::lua_tovector(self.state, at);
                        Word { kind: crate::compat::VECTOR, vector: [*v, *v.add(1), *v.add(2)], ..Word::NIL }
                    }
                    ffi::LUA_TSTRING => {
                        let mut len = 0;
                        let text = ffi::lua_tolstring(self.state, at, &raw mut len);
                        Word { kind: crate::compat::TEXT, text: Text { at: text.cast(), len }, ..Word::NIL }
                    }
                    _ => Word::NIL,
                }
            };
        }
        let given = (dll.call)(self.engine.lent.state, number, &raw mut call);
        if given < 0 {
            return Err(String::from_utf8_lossy(unsafe { call.answers[0].text.bytes() }).into_owned());
        }
        let given = (given as usize).min(ANSWERS);
        for word in &call.answers[..given] {
            unsafe {
                match word.kind {
                    crate::compat::NUMBER => ffi::lua_pushnumber(self.state, word.number),
                    crate::compat::BOOL => ffi::lua_pushboolean(self.state, (word.number != 0.0).into()),
                    crate::compat::TEXT => ffi::lua_pushlstring_(self.state, word.text.at.cast(), word.text.len),
                    crate::compat::VECTOR => ffi::lua_pushvector(self.state, word.vector[0], word.vector[1], word.vector[2]),
                    _ => ffi::lua_pushnil(self.state),
                }
            }
        }
        Ok(Some(given as c_int))
    }

    pub fn host(&self) -> Option<&dyn crate::host::Host> {
        self.engine.host.as_deref()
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

    /// L'entité de ce numéro, telle que le jeu la connaît.
    pub fn entity(&self, at: c_int) -> Result<[u64; 2], String> {
        let number = self.integer(at);
        self.engine.entities.borrow_mut().reference(number).ok_or_else(|| format!("argument {at}: {number} is not an entity returned by a native"))
    }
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
        && native.guards.iter().all(|g| matches!(g, Guard::Parts(..) | Guard::VehicleParts(..)))
        && super::names::taken(&native.name).is_none()
        && outs <= OUTS
        && (native.return_kind == Kind::Nothing || simple(native.return_kind))
        && native.arguments.iter().all(|a| a.cache || simple(a.kind) && matches!(a.passing, Passing::Value | Passing::Out))
}

/// Où sont, parmi les cases de cette native, les personnages que garde `parts` et les véhicules (vrai) que garde `vehicle_parts`.
fn parts(native: &Native) -> Box<[(usize, bool, u128)]> {
    let place = |rank: usize| native.arguments[..rank].iter().map(Argument::slots).sum();
    let one = |g: &Guard| match g {
        Guard::Parts(rank, needed) => Some((place(*rank), false, *needed)),
        Guard::VehicleParts(rank, needed) => Some((place(*rank), true, *needed)),
        _ => None,
    };
    native.guards.iter().filter_map(one).collect()
}

/// La fonction de ce nom pour les scripts de `resource` : `direct` d'abord s'il y en a une, puis la native, par le chemin court s'il sait la faire,
/// sinon par `long`.
pub(super) fn function(
    lua: &Lua,
    (engine, resource): (&Weak<Engine>, &Weak<Resource>),
    direct: Option<Own>,
    native: Option<&Arc<Native>>,
    long: Option<Function>,
) -> mlua::Result<Option<Function>> {
    let native = native.map(|n| (n.clone(), knows(n)));
    if direct.is_none() && !native.as_ref().is_some_and(|n| n.1) {
        return Ok(None);
    }
    let made = native.as_ref().and_then(|n| super::owned::what(&n.0.name));
    let gone = native.as_ref().and_then(|n| super::owned::removed(&n.0.name));
    let parts = native.as_ref().map(|n| parts(&n.0)).unwrap_or_default();
    let short = Short { native, direct, engine: engine.clone(), resource: resource.clone(), owner: resource.upgrade().map_or(0, |r| r.number), made, gone, parts };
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
    let (Some(engine), true) = (short.engine.upgrade(), short.resource.strong_count() > 0) else {
        return if short.native.is_some() { Outcome::Long } else { Outcome::Refused("the resource is stopping".to_owned()) };
    };
    let engine: &Rc<Engine> = &engine;
    if let Some(own) = short.direct {
        let stack = Stack { state, engine };
        let (name, answer) = match own {
            Own::Rust(name, direct) => (name, direct(&stack)),
            Own::Lent(name, number) => (name, stack.lent(number, short.owner)),
        };
        match answer {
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
    let mut angles = [Angle::No; OUTS];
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
                angles[out] = arg.angle;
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
                let c = c.map(|x| arg.angle.to_game(f64::from(x)) as f32);
                // Le chemin long le refuse, avec sa raison.
                if crate::natives::vector_fault(c.map(f64::from), arg.place).is_some() {
                    return Outcome::Long;
                }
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
                    block.arguments[slot] = u64::from((arg.angle.to_game(x) as f32).to_bits());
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
                            let Some(reference) = engine.entities.borrow_mut().reference(n) else { return Outcome::Long };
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
    // Un personnage simplifié par la distance, une voiture garée : le chemin long refuse, et le dit.
    if short.parts.iter().any(|&(at, vehicle, needed)| !host.has_parts([block.arguments[at], block.arguments[at + 1]], vehicle, needed)) {
        return Outcome::Long;
    }
    if short.gone.is_some_and(|what| engine.leave_shared(short.owner, what, &Said::of(&block))) {
        return Outcome::Done(0);
    }
    if let Err(why) = host.call_native(native.id, &mut block) {
        return Outcome::Refused(format!("{}: {why}", native.name));
    }
    if let Some(what) = short.made {
        engine.note_made(short.owner, what, &Said::of(&block));
    }
    if let Some(what) = short.gone {
        engine.note_gone(short.owner, what, &Said::of(&block));
    }
    // SAFETY : la pile a toujours vingt places libres à l'entrée d'une fonction C, et sept valeurs au plus partent.
    unsafe {
        let mut given = 0;
        if native.return_kind != Kind::Nothing {
            give(state, engine, native.return_kind, in_degrees(native.return_angle, native.return_kind, [block.returns[0], block.returns[1]]));
            given += 1;
        }
        for ((kind, memory), angle) in kinds.iter().zip(&outs).zip(angles).take(out) {
            // Un booléen s'écrit sur un octet.
            let first = if *kind == Kind::Bool { u64::from(memory[0] as u8) } else { memory[0] as u64 };
            give(state, engine, *kind, in_degrees(angle, *kind, [first, (memory[0] >> 64) as u64]));
            given += 1;
        }
        Outcome::Done(given)
    }
}

/// Un angle rendu par le jeu en radians (un réel, ou les trois d'un vecteur), en degrés pour le script, dans les mêmes cases.
fn in_degrees(angle: Angle, kind: Kind, r: [u64; 2]) -> [u64; 2] {
    let degrees = |bits: u64| u64::from((angle.to_script(f64::from(f32::from_bits(bits as u32))) as f32).to_bits());
    match kind {
        _ if angle == Angle::No => r,
        Kind::Float => [degrees(r[0]), r[1]],
        Kind::Vector => [degrees(r[0]) | degrees(r[0] >> 32) << 32, degrees(r[1]) | (r[1] & !0xffff_ffff)],
        _ => r,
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
