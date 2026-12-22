//! Les valeurs d'un langage à l'autre : copiées, sauf les fonctions, qui s'appellent des deux côtés. Tout se fait sous la protection de Lua ([`Js::protected`]) ou dans une fonction
//! que Lua appelle : une erreur de Lua (plus de mémoire) ne traverse jamais une image de QuickJS. Aucune valeur de Rust à rendre n'est donc en vie pendant un appel à Lua.

use std::ffi::{c_int, c_void};
use std::ptr::{null_mut, null};

use mlua::ffi::{self, lua_State};
use rquickjs_sys as q;

use super::{Held, Js, JsRef, call_js, drop_js};
use crate::value::{MAX_COPY, MAX_DEPTH};

/// Pourquoi une valeur ne passe pas.
pub(super) type Why = &'static str;
pub(super) const FULL: Why = "out of memory";
const TOO_LARGE: Why = "this value is too large to copy, or it contains itself";

/// Les vecteurs, par leur nombre de composantes moins deux.
const VECTOR_3: usize = 1;

/// Un nombre ordinaire de JavaScript.
unsafe fn number(v: q::JSValue) -> Option<f64> {
    // SAFETY : la lecture suit le genre.
    unsafe {
        match q::JS_VALUE_GET_TAG(v) {
            q::JS_TAG_INT => Some(q::JS_VALUE_GET_INT(v).into()),
            q::JS_TAG_FLOAT64 => Some(q::JS_VALUE_GET_FLOAT64(v)),
            _ => None,
        }
    }
}

// SAFETY (tout le bloc) : le fil de la ressource, son état JavaScript et l'état Lua en cours, tous deux en vie ; chaque lecture suit celle du genre, et la pile de Lua est
// agrandie avant de recevoir. Une valeur de JavaScript prise est rendue, sauf quand Lua manque de mémoire au milieu : elle est alors perdue, sans plus.
impl Js {
    /// Pose une valeur JavaScript sur la pile de Lua. `flat` : `[x, y, z]` et `{ x, y, z }` sont une place, comme les veulent les natives.
    pub(super) unsafe fn push(&self, l: *mut lua_State, v: q::JSValue, flat: bool, depth: u32, count: &mut usize) -> Result<(), Why> {
        *count += 1;
        if *count > MAX_COPY || depth > MAX_DEPTH {
            return Err(TOO_LARGE);
        }
        unsafe {
            match q::JS_VALUE_GET_TAG(v) {
                q::JS_TAG_INT | q::JS_TAG_FLOAT64 => ffi::lua_pushnumber(l, number(v).unwrap_or(0.0)),
                q::JS_TAG_BOOL => ffi::lua_pushboolean(l, q::JS_VALUE_GET_BOOL(v).into()),
                q::JS_TAG_NULL | q::JS_TAG_UNDEFINED => ffi::lua_pushnil(l),
                q::JS_TAG_STRING | q::JS_TAG_STRING_ROPE => {
                    let mut len = 0;
                    let text = q::JS_ToCStringLen2(self.ctx, &raw mut len, v, false);
                    if text.is_null() {
                        return Err(self.swallow());
                    }
                    ffi::lua_pushlstring_(l, text, len as usize);
                    q::JS_FreeCString(self.ctx, text);
                }
                q::JS_TAG_BIG_INT | q::JS_TAG_SHORT_BIG_INT => {
                    let mut n = 0i64;
                    if q::JS_ToInt64Ext(self.ctx, &raw mut n, v) < 0 {
                        return Err(self.swallow());
                    }
                    ffi::lua_pushnumber(l, n as f64);
                }
                q::JS_TAG_OBJECT => return self.push_object(l, v, flat, depth, count),
                _ => return Err("a symbol cannot leave JavaScript"),
            }
        }
        Ok(())
    }

    unsafe fn push_object(&self, l: *mut lua_State, v: q::JSValue, flat: bool, depth: u32, count: &mut usize) -> Result<(), Why> {
        unsafe {
            if ffi::lua_checkstack(l, 8) == 0 {
                return Err(FULL);
            }
            let held = q::JS_GetOpaque(v, self.class).cast::<Held>();
            if !held.is_null() {
                ffi::lua_rawgeti(l, ffi::LUA_REGISTRYINDEX, (*held).lua.into());
            } else if q::JS_IsFunction(self.ctx, v) {
                let place = ffi::lua_newuserdatadtor(l, size_of::<JsRef>(), drop_js).cast::<JsRef>();
                place.write(JsRef { js: self.me.upgrade(), value: q::JS_DupValue(self.ctx, v) });
                ffi::lua_pushcclosurek(l, call_js, c"javascript".as_ptr(), 1, None);
            } else if q::JS_IsArray(v) {
                return self.push_list(l, v, flat, depth, count);
            } else if q::JS_IsPromise(v) {
                return Err("a promise was given: put `await` in front of it");
            } else if q::JS_IsMap(v) || q::JS_IsSet(v) {
                return Err("a Map or a Set cannot leave JavaScript: give Object.fromEntries(map) or [...set]");
            } else if q::JS_IsDate(v) {
                let mut ms = 0.0;
                if q::JS_ToFloat64(self.ctx, &raw mut ms, v) < 0 {
                    return Err(self.swallow());
                }
                ffi::lua_pushnumber(l, ms);
            } else if q::JS_IsArrayBuffer(v) || q::JS_GetTypedArrayType(v) == q::JSTypedArrayEnum_JS_TYPED_ARRAY_UINT8 as c_int {
                // Des octets : un texte de Lua.
                let mut len = 0;
                let bytes = if q::JS_IsArrayBuffer(v) { q::JS_GetArrayBuffer(self.ctx, &raw mut len, v) } else { q::JS_GetUint8Array(self.ctx, &raw mut len, v) };
                let bytes = if len == 0 || bytes.is_null() { c"".as_ptr() } else { bytes.cast_const().cast() };
                ffi::lua_pushlstring_(l, bytes, len as usize);
            } else if q::JS_GetTypedArrayType(v) >= 0 {
                return self.push_list(l, v, false, depth, count);
            } else {
                return self.push_table(l, v, flat, depth, count);
            }
        }
        Ok(())
    }

    /// Les composantes d'un tableau de nombres, s'il n'a que ça ; quatre au plus.
    pub(super) unsafe fn numbers(&self, v: q::JSValue, n: usize) -> Option<[f64; 4]> {
        let mut c = [0.0; 4];
        for (i, c) in c.iter_mut().enumerate().take(n) {
            unsafe {
                let one = q::JS_GetPropertyUint32(self.ctx, v, i as u32);
                let x = number(one);
                q::JS_FreeValue(self.ctx, one);
                *c = x?;
            }
        }
        Some(c)
    }

    unsafe fn push_list(&self, l: *mut lua_State, v: q::JSValue, flat: bool, depth: u32, count: &mut usize) -> Result<(), Why> {
        unsafe {
            let mut n = 0i64;
            if q::JS_GetLength(self.ctx, v, &raw mut n) < 0 {
                return Err(self.swallow());
            }
            if n as usize > MAX_COPY {
                return Err(TOO_LARGE);
            }
            // Un vecteur reste un vecteur, d'un langage à l'autre.
            if (2..=4).contains(&n) {
                let kind = n as usize - 2;
                let proto = q::JS_GetPrototype(self.ctx, v);
                let vector = self.vectors.get().get(kind).is_some_and(|p| q::JS_VALUE_GET_PTR(*p) == q::JS_VALUE_GET_PTR(proto));
                q::JS_FreeValue(self.ctx, proto);
                if (vector || flat && kind == VECTOR_3)
                    && let Some(c) = self.numbers(v, n as usize)
                {
                    self.push_vector(l, &c[..n as usize]);
                    return Ok(());
                }
            }
            ffi::lua_createtable(l, n as c_int, 0);
            for i in 0..n as u32 {
                let one = q::JS_GetPropertyUint32(self.ctx, v, i);
                if q::JS_IsException(one) {
                    return Err(self.swallow());
                }
                let done = self.push(l, one, flat, depth + 1, count);
                q::JS_FreeValue(self.ctx, one);
                done?;
                ffi::lua_rawseti(l, -2, i64::from(i) + 1);
            }
        }
        Ok(())
    }

    /// Un vecteur de Lua : natif pour trois composantes, une table de la couche pour deux ou quatre.
    unsafe fn push_vector(&self, l: *mut lua_State, c: &[f64]) {
        unsafe {
            if let [x, y, z] = *c {
                ffi::lua_pushvector(l, x as f32, y as f32, z as f32);
                return;
            }
            ffi::lua_createtable(l, c.len() as c_int, 0);
            for (i, x) in c.iter().enumerate() {
                ffi::lua_pushnumber(l, *x);
                ffi::lua_rawseti(l, -2, i as i64 + 1);
            }
            ffi::lua_rawgeti(l, ffi::LUA_REGISTRYINDEX, self.kinds[usize::from(c.len() == 4)].0.into());
            ffi::lua_setmetatable(l, -2);
        }
    }

    unsafe fn push_table(&self, l: *mut lua_State, v: q::JSValue, flat: bool, depth: u32, count: &mut usize) -> Result<(), Why> {
        unsafe {
            let (mut names, mut n) = (null_mut::<q::JSPropertyEnum>(), 0u32);
            if q::JS_GetOwnPropertyNames(self.ctx, &raw mut names, &raw mut n, v, (q::JS_GPN_STRING_MASK | q::JS_GPN_ENUM_ONLY) as c_int) < 0 {
                return Err(self.swallow());
            }
            if flat
                && n == 3
                && let Some(c) = self.place(v)
            {
                q::JS_FreePropertyEnum(self.ctx, names, n);
                self.push_vector(l, &c);
                return Ok(());
            }
            ffi::lua_createtable(l, 0, n as c_int);
            let mut done = Ok(());
            for i in 0..n as usize {
                let atom = (*names.add(i)).atom;
                let one = q::JS_GetProperty(self.ctx, v, atom);
                if q::JS_IsException(one) {
                    done = Err(self.swallow());
                    break;
                }
                let mut len = 0;
                let name = q::JS_AtomToCStringLen(self.ctx, &raw mut len, atom);
                if name.is_null() {
                    q::JS_FreeValue(self.ctx, one);
                    done = Err(self.swallow());
                    break;
                }
                ffi::lua_pushlstring_(l, name, len as usize);
                q::JS_FreeCString(self.ctx, name);
                done = self.push(l, one, flat, depth + 1, count);
                q::JS_FreeValue(self.ctx, one);
                if done.is_err() {
                    break;
                }
                ffi::lua_rawset(l, -3);
            }
            q::JS_FreePropertyEnum(self.ctx, names, n);
            done
        }
    }

    /// `{ x, y, z }`, trois nombres.
    pub(super) unsafe fn place(&self, v: q::JSValue) -> Option<[f64; 3]> {
        let mut c = [0.0; 3];
        for (c, name) in c.iter_mut().zip([c"x", c"y", c"z"]) {
            unsafe {
                let one = q::JS_GetPropertyStr(self.ctx, v, name.as_ptr());
                let x = number(one);
                q::JS_FreeValue(self.ctx, one);
                *c = x?;
            }
        }
        Some(c)
    }

    /// Une valeur de la pile de Lua, copiée en JavaScript.
    pub(super) unsafe fn take(&self, l: *mut lua_State, at: c_int, depth: u32, count: &mut usize) -> Result<q::JSValue, Why> {
        *count += 1;
        if *count > MAX_COPY || depth > MAX_DEPTH {
            return Err(TOO_LARGE);
        }
        let v = unsafe {
            match ffi::lua_type(l, at) {
                ffi::LUA_TNIL | ffi::LUA_TNONE => q::JS_NULL,
                ffi::LUA_TBOOLEAN => if ffi::lua_toboolean(l, at) != 0 { q::JS_TRUE } else { q::JS_FALSE },
                // Un nombre entier devient un entier de QuickJS : il compte et range plus vite avec.
                ffi::LUA_TNUMBER => q::JS_NewNumber(self.ctx, ffi::lua_tonumberx(l, at, null_mut())),
                ffi::LUA_TSTRING => {
                    let mut len = 0usize;
                    let text = ffi::lua_tolstring(l, at, &raw mut len);
                    q::JS_NewStringLen(self.ctx, text, len as _)
                }
                ffi::LUA_TVECTOR => {
                    let v = ffi::lua_tovector(l, at);
                    self.vector(&[(*v).into(), (*v.add(1)).into(), (*v.add(2)).into()])
                }
                ffi::LUA_TTABLE => return self.take_table(l, at, depth, count),
                ffi::LUA_TFUNCTION => self.hold(l, at, false),
                ffi::LUA_TBUFFER => {
                    let mut len = 0usize;
                    let bytes = ffi::lua_tobuffer(l, at, &raw mut len);
                    q::JS_NewUint8ArrayCopy(self.ctx, bytes.cast(), len as _)
                }
                // Le reste (un repère de `Macca.InvokeNative`, un fil) se tient sans se lire, et revient tel quel.
                _ => self.hold(l, at, false),
            }
        };
        if unsafe { q::JS_IsException(v) } { Err(unsafe { self.swallow() }) } else { Ok(v) }
    }

    /// Un tableau de deux à quatre nombres qui se lit aussi par `.x`, `.y`, `.z`, `.w`.
    pub(super) unsafe fn vector(&self, c: &[f64]) -> q::JSValue {
        let mut all = [q::JS_UNDEFINED; 4];
        for (to, x) in all.iter_mut().zip(c) {
            *to = q::JS_NewFloat64(*x);
        }
        unsafe { q::JS_NewArrayFromProto(self.ctx, self.vectors.get()[c.len() - 2], c.len() as c_int, all.as_ptr()) }
    }

    /// Une fonction de Lua (ou ce qui s'appelle comme elle), que JavaScript peut appeler. `flat` : voir [`Js::push`].
    pub(super) unsafe fn hold(&self, l: *mut lua_State, at: c_int, flat: bool) -> q::JSValue {
        unsafe {
            let lua = ffi::lua_ref(l, at);
            let f = q::JS_NewObjectProtoClass(self.ctx, self.function.get(), self.class);
            if q::JS_IsException(f) {
                self.to_unref.borrow_mut().push(lua);
            } else {
                q::JS_SetOpaque(f, Box::into_raw(Box::new(Held { lua, flat })).cast::<c_void>());
            }
            f
        }
    }

    unsafe fn take_table(&self, l: *mut lua_State, at: c_int, depth: u32, count: &mut usize) -> Result<q::JSValue, Why> {
        unsafe {
            if ffi::lua_checkstack(l, 6) == 0 {
                return Err(FULL);
            }
            let at = ffi::lua_absindex(l, at);
            if ffi::lua_getmetatable(l, at) != 0 {
                let kind = ffi::lua_topointer(l, -1);
                ffi::lua_settop(l, -2);
                if kind == self.kinds[2].1 {
                    return Ok(self.hold(l, at, false));
                }
                if let Some(four) = self.kinds[..2].iter().position(|k| k.1 == kind) {
                    let n = 2 + 2 * four;
                    let mut c = [0.0; 4];
                    for (i, c) in c.iter_mut().enumerate().take(n) {
                        ffi::lua_rawgeti(l, at, i as i64 + 1);
                        *c = ffi::lua_tonumberx(l, -1, null_mut());
                        ffi::lua_settop(l, -2);
                    }
                    return Ok(self.vector(&c[..n]));
                }
            }
            // Une liste a exactement les clés de 1 à n ; vide, elle en est une aussi.
            let n = ffi::lua_objlen(l, at) as i64;
            let (mut list, mut many) = (true, 0i64);
            ffi::lua_pushnil(l);
            while ffi::lua_next(l, at) != 0 {
                ffi::lua_settop(l, -2);
                many += 1;
                let k = if ffi::lua_type(l, -1) == ffi::LUA_TNUMBER { ffi::lua_tonumberx(l, -1, null_mut()) } else { 0.5 };
                if k.fract() != 0.0 || k < 1.0 || k > n as f64 {
                    ffi::lua_settop(l, -2);
                    list = false;
                    break;
                }
            }
            if list && many == n { self.take_list(l, at, n, depth, count) } else { self.take_object(l, at, depth, count) }
        }
    }

    unsafe fn take_list(&self, l: *mut lua_State, at: c_int, n: i64, depth: u32, count: &mut usize) -> Result<q::JSValue, Why> {
        unsafe {
            let a = q::JS_NewArray(self.ctx);
            if q::JS_IsException(a) {
                return Err(self.swallow());
            }
            for i in 0..n {
                ffi::lua_rawgeti(l, at, i + 1);
                let one = self.take(l, -1, depth + 1, count);
                ffi::lua_settop(l, -2);
                let set = one.and_then(|one| if q::JS_SetPropertyUint32(self.ctx, a, i as u32, one) < 0 { Err(self.swallow()) } else { Ok(()) });
                if let Err(why) = set {
                    q::JS_FreeValue(self.ctx, a);
                    return Err(why);
                }
            }
            Ok(a)
        }
    }

    unsafe fn take_object(&self, l: *mut lua_State, at: c_int, depth: u32, count: &mut usize) -> Result<q::JSValue, Why> {
        unsafe {
            let o = q::JS_NewObject(self.ctx);
            if q::JS_IsException(o) {
                return Err(self.swallow());
            }
            ffi::lua_pushnil(l);
            while ffi::lua_next(l, at) != 0 {
                let atom = match ffi::lua_type(l, -2) {
                    ffi::LUA_TSTRING => {
                        let mut len = 0usize;
                        let name = ffi::lua_tolstring(l, -2, &raw mut len);
                        q::JS_NewAtomLen(self.ctx, name, len as _)
                    }
                    ffi::LUA_TNUMBER => {
                        let name = q::JS_NewFloat64(ffi::lua_tonumberx(l, -2, null_mut()));
                        q::JS_ValueToAtom(self.ctx, name)
                    }
                    // Une clé qui n'est ni un texte ni un nombre n'a pas de nom en JavaScript.
                    _ => q::JS_ATOM_NULL,
                };
                if atom != q::JS_ATOM_NULL {
                    let set = self.take(l, -1, depth + 1, count).and_then(|one| if q::JS_DefinePropertyValue(self.ctx, o, atom, one, q::JS_PROP_C_W_E as c_int) < 0 { Err(self.swallow()) } else { Ok(()) });
                    q::JS_FreeAtom(self.ctx, atom);
                    if let Err(why) = set {
                        q::JS_FreeValue(self.ctx, o);
                        return Err(why);
                    }
                }
                ffi::lua_settop(l, -2);
            }
            Ok(o)
        }
    }

    /// Un texte JavaScript de ce texte ; `undefined` s'il ne tient plus en mémoire.
    pub(super) unsafe fn string(&self, text: &str) -> q::JSValue {
        unsafe { q::JS_NewStringLen(self.ctx, if text.is_empty() { null::<u8>().wrapping_add(1) } else { text.as_ptr() }.cast(), text.len() as _) }
    }
}
