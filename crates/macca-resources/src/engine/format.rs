//! `string.format` prend n'importe quoi pour `%s`, comme en Lua 5.4 : un booléen, `nil`, une table ou un vecteur y passent par `tostring`. Celui de Luau
//! ne veut qu'un texte ou un nombre, et beaucoup de scripts comptent sur l'autre.

use std::ffi::c_int;
use std::sync::OnceLock;

use mlua::ffi::{self, lua_CFunction, lua_State};
use mlua::{Function, Lua, Table};

/// Celui de Luau, le même pour tous les états.
static STRICT: OnceLock<lua_CFunction> = OnceLock::new();

/// Met le nôtre à la place de celui de Luau dans cet état, avant tout script.
pub(super) fn install(lua: &Lua) -> mlua::Result<()> {
    let strings: Table = lua.globals().get("string")?;
    let strict: Function = strings.get("format")?;
    // SAFETY : lit l'adresse d'une fonction posée sur la pile, sans rien y changer.
    unsafe {
        lua.exec_raw::<()>(strict, |state| {
            if let Some(f) = ffi::lua_tocfunction(state, -1) {
                let _ = STRICT.set(f);
            }
        })?;
        strings.set("format", lua.create_c_function(loose)?)
    }
}

/// Les arguments que prend chaque `%s` de `shape`, à partir de 1.
fn texts(shape: &[u8]) -> impl Iterator<Item = c_int> + '_ {
    let (mut at, mut argument) = (0, 0);
    std::iter::from_fn(move || {
        while let Some(start) = shape.get(at..)?.iter().position(|b| *b == b'%') {
            at += start + 1;
            if shape.get(at) == Some(&b'%') {
                at += 1;
                continue;
            }
            at += shape[at..].iter().take_while(|b| b"-+ #0123456789.".contains(b)).count();
            argument += 1;
            let kind = shape.get(at).copied();
            at += 1;
            if kind == Some(b's') {
                return Some(argument);
            }
        }
        None
    })
}

/// # Safety
/// Appelée par Luau. Celle de Luau est appelée dans le même cadre : ses erreurs portent la ligne du script.
unsafe extern "C-unwind" fn loose(state: *mut lua_State) -> c_int {
    // SAFETY : la pile d'un appel en cours ; le texte de la forme y reste (rien ne remplace la première place). Aucune valeur de Rust à rendre n'est là quand
    // une erreur de Luau part.
    unsafe {
        let ordinary = |at: c_int| matches!(ffi::lua_type(state, at), ffi::LUA_TNONE | ffi::LUA_TSTRING | ffi::LUA_TNUMBER);
        let given = ffi::lua_gettop(state);
        if given > 1 && ffi::lua_type(state, 1) == ffi::LUA_TSTRING && !(2..=given).all(ordinary) {
            let mut len = 0;
            let shape = std::slice::from_raw_parts(ffi::lua_tolstring(state, 1, &raw mut len).cast::<u8>(), len);
            for argument in texts(shape) {
                let at = argument + 1;
                if at <= given && !ordinary(at) {
                    ffi::luaL_tolstring_(state, at, std::ptr::null_mut());
                    ffi::lua_replace(state, at);
                }
            }
        }
        match STRICT.get() {
            Some(strict) => strict(state),
            None => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_text_finds_its_argument() {
        let of = |shape: &str| texts(shape.as_bytes()).collect::<Vec<_>>();
        assert_eq!(of("%s et %d, puis %-10.3s"), [1, 3]);
        assert_eq!(of("100 %% de %s"), [1]);
        assert_eq!(of("%5.2f %x"), Vec::<c_int>::new());
        assert_eq!(of("fini par %"), Vec::<c_int>::new());
        assert_eq!(of(""), Vec::<c_int>::new());
    }

    #[test]
    fn anything_goes_for_a_text_as_in_lua_5_4() {
        let lua = Lua::new();
        install(&lua).unwrap();
        let said = |code: &str| lua.load(code).set_name("=script").eval::<String>();
        assert_eq!(said("return ('%s %s %s'):format(true, nil, 7)").unwrap(), "true nil 7");
        assert_eq!(said("return string.format('%5s|%d%%|%s', false, 3, 'x')").unwrap(), "false|3%|x");
        assert_eq!(said("return ('%s'):format(setmetatable({}, { __tostring = function() return 'moi' end }))").unwrap(), "moi");
        assert!(said("return ('%s'):format({})").unwrap().starts_with("table: "));
        // Les vraies erreurs restent, au nom du script.
        let wrong = said("return ('%d'):format(true)").unwrap_err().to_string();
        assert!(wrong.contains("script:1:") && wrong.contains("number expected, got boolean"), "{wrong}");
        assert!(said("return ('%s')").is_ok());
        assert!(said("return ('%s'):format()").unwrap_err().to_string().contains("missing argument"), "rien donné");
    }
}
