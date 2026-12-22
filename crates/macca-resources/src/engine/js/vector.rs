//! Les vecteurs en JavaScript : un tableau de deux à quatre nombres, qui se lit aussi par x, y, z, w. Faits et comparés ici : un script en manie des centaines par image.

use std::ffi::c_int;

use rquickjs_sys as q;

use super::Js;

/// Ce que calcule une fonction de leur prototype.
const DISTANCE: c_int = 0;
const FLAT: c_int = 1;
const ADD: c_int = 2;
const SUB: c_int = 3;
const MUL: c_int = 4;

type Magic = unsafe extern "C" fn(*mut q::JSContext, q::JSValue, c_int, *mut q::JSValue, c_int) -> q::JSValue;
type Get = unsafe extern "C" fn(*mut q::JSContext, q::JSValue, c_int) -> q::JSValue;
type Set = unsafe extern "C" fn(*mut q::JSContext, q::JSValue, q::JSValue, c_int) -> q::JSValue;

/// L'état de ce contexte.
///
/// # Safety
/// Un contexte fait par [`Js::new`], en vie.
unsafe fn of<'a>(ctx: *mut q::JSContext) -> &'a Js {
    unsafe { &*q::JS_GetRuntimeOpaque(q::JS_GetRuntime(ctx)).cast::<Js>() }
}

/// `new Vector3(x, y, z)` ; `kind` : deux composantes, trois, quatre. Une composante absente vaut 0.
unsafe extern "C" fn make(ctx: *mut q::JSContext, _new: q::JSValue, argc: c_int, argv: *mut q::JSValue, kind: c_int) -> q::JSValue {
    // SAFETY : QuickJS donne ses arguments ; `argc` dit combien se lisent.
    unsafe {
        let mut c = [0.0; 4];
        let n = kind as usize + 2;
        for (i, c) in c.iter_mut().enumerate().take(n.min(argc.max(0) as usize)) {
            if q::JS_ToFloat64(ctx, c, *argv.add(i)) < 0 {
                return q::JS_EXCEPTION;
            }
        }
        of(ctx).vector(&c[..n])
    }
}

/// `v.x` : la case de ce rang.
unsafe extern "C" fn get(ctx: *mut q::JSContext, this: q::JSValue, rank: c_int) -> q::JSValue {
    unsafe { q::JS_GetPropertyUint32(ctx, this, rank as u32) }
}

unsafe extern "C" fn set(ctx: *mut q::JSContext, this: q::JSValue, v: q::JSValue, rank: c_int) -> q::JSValue {
    // SAFETY : l'écriture prend sa valeur : elle est comptée une fois de plus.
    unsafe {
        q::JS_SetPropertyUint32(ctx, this, rank as u32, q::JS_DupValue(ctx, v));
    }
    q::JS_UNDEFINED
}

/// `a.distance(b)`, `a.add(b)`…
unsafe extern "C" fn compute(ctx: *mut q::JSContext, this: q::JSValue, argc: c_int, argv: *mut q::JSValue, what: c_int) -> q::JSValue {
    // SAFETY : comme `make`.
    unsafe {
        let js = of(ctx);
        let other = if argc > 0 { *argv } else { q::JS_UNDEFINED };
        let (Some((mut a, n)), Some((b, m))) = (js.components(this), js.operand(other, what)) else {
            return js.throw(if what == MUL { "a number is expected" } else { "a place is expected: [x, y, z], { x, y, z } or a Vector3" });
        };
        if what == DISTANCE || what == FLAT {
            let n = if what == FLAT { 2 } else { n.min(m) };
            return q::JS_NewFloat64(a.iter().zip(&b).take(n).map(|(a, b)| (a - b) * (a - b)).sum::<f64>().sqrt());
        }
        for (a, b) in a.iter_mut().zip(&b).take(n) {
            *a = match what {
                ADD => *a + b,
                SUB => *a - b,
                _ => *a * b,
            };
        }
        js.vector(&a[..n])
    }
}

// SAFETY (tout le bloc) : comme dans `mod.rs`.
impl Js {
    /// Les composantes d'une place, et leur nombre ; `None` : ce n'en est pas une.
    unsafe fn components(&self, v: q::JSValue) -> Option<([f64; 4], usize)> {
        unsafe {
            if !q::JS_IsArray(v) {
                let [x, y, z] = q::JS_IsObject(v).then(|| self.place(v))??;
                return Some(([x, y, z, 0.0], 3));
            }
            let mut n = 0i64;
            if q::JS_GetLength(self.ctx, v, &raw mut n) < 0 || !(2..=4).contains(&n) {
                return None;
            }
            Some((self.numbers(v, n as usize)?, n as usize))
        }
    }

    /// Le second terme : une place, ou un nombre pour toutes les composantes.
    unsafe fn operand(&self, v: q::JSValue, what: c_int) -> Option<([f64; 4], usize)> {
        unsafe {
            if what >= ADD && q::JS_IsNumber(v) {
                let mut x = 0.0;
                q::JS_ToFloat64(self.ctx, &raw mut x, v);
                return Some(([x; 4], 4));
            }
            if what == MUL { None } else { self.components(v) }
        }
    }

    /// Les trois genres, sur ce prototype commun ; leurs constructeurs deviennent `Vector2`, `Vector3`, `Vector4`. Rend leurs prototypes.
    pub(super) unsafe fn install_vectors(&self, base: q::JSValue) -> [q::JSValue; 3] {
        let hidden = (q::JS_PROP_CONFIGURABLE | q::JS_PROP_WRITABLE) as c_int;
        unsafe {
            let function = |f: Magic, name: &std::ffi::CStr, length, kind, magic| {
                // QuickJS appelle la fonction dans la forme que dit `kind`.
                let f = std::mem::transmute::<Magic, unsafe extern "C" fn(*mut q::JSContext, q::JSValue, c_int, *mut q::JSValue) -> q::JSValue>(f);
                q::JS_NewCFunction2(self.ctx, Some(f), name.as_ptr(), length, kind, magic)
            };
            for (name, what) in [(c"distance", DISTANCE), (c"distance2d", FLAT), (c"add", ADD), (c"sub", SUB), (c"mul", MUL)] {
                q::JS_DefinePropertyValueStr(self.ctx, base, name.as_ptr(), function(compute, name, 1, q::JSCFunctionEnum_JS_CFUNC_generic_magic, what), hidden);
            }
            for (rank, name) in [c"x", c"y"].into_iter().enumerate() {
                self.component(base, name, rank);
            }
            let global = q::JS_GetGlobalObject(self.ctx);
            let kinds = [0usize, 1, 2].map(|kind| {
                let proto = q::JS_NewObjectProto(self.ctx, base);
                for (rank, name) in [c"z", c"w"].into_iter().enumerate().take(kind) {
                    self.component(proto, name, rank + 2);
                }
                let name = [c"Vector2", c"Vector3", c"Vector4"][kind];
                let class = function(make, name, kind as c_int + 2, q::JSCFunctionEnum_JS_CFUNC_constructor_or_func_magic, kind as c_int);
                q::JS_SetConstructor(self.ctx, class, proto);
                q::JS_DefinePropertyValueStr(self.ctx, global, name.as_ptr(), class, hidden);
                proto
            });
            q::JS_FreeValue(self.ctx, global);
            kinds
        }
    }

    /// `x` sur ce prototype : la case de ce rang, lue et écrite.
    unsafe fn component(&self, proto: q::JSValue, name: &std::ffi::CStr, rank: usize) {
        type Plain = unsafe extern "C" fn(*mut q::JSContext, q::JSValue, c_int, *mut q::JSValue) -> q::JSValue;
        unsafe {
            let read = q::JS_NewCFunction2(self.ctx, Some(std::mem::transmute::<Get, Plain>(get)), name.as_ptr(), 0, q::JSCFunctionEnum_JS_CFUNC_getter_magic, rank as c_int);
            let write = q::JS_NewCFunction2(self.ctx, Some(std::mem::transmute::<Set, Plain>(set)), name.as_ptr(), 1, q::JSCFunctionEnum_JS_CFUNC_setter_magic, rank as c_int);
            let atom = q::JS_NewAtomLen(self.ctx, name.as_ptr(), 1);
            q::JS_DefinePropertyGetSet(self.ctx, proto, atom, read, write, q::JS_PROP_CONFIGURABLE as c_int);
            q::JS_FreeAtom(self.ctx, atom);
        }
    }
}
