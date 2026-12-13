//! L'allègement du code client avant l'envoi (`scripting_minifyClientScripts`) : commentaires retirés, blancs
//! resserrés, numéros de ligne gardés ; rien ne change dans un texte, une empreinte entre accents graves ou une
//! directive `--!`. Les locales gardent leur nom : il faudrait un analyseur des portées de Luau, que mlua n'ouvre pas.

/// Les blancs d'une ligne (pas le retour à la ligne).
fn blank(o: u8) -> bool {
    matches!(o, b' ' | b'\t' | 0x0b | 0x0c)
}

/// Le nombre de `=` d'un crochet long ouvrant (`[[`, `[=[`…) au début de `t`.
fn long_bracket(t: &[u8]) -> Option<usize> {
    if t.first() != Some(&b'[') {
        return None;
    }
    let equal = t[1..].iter().take_while(|&&o| o == b'=').count();
    (t.get(1 + equal) == Some(&b'[')).then_some(equal)
}

/// La place juste après le crochet long fermant de `equal` signes `=`, cherché depuis `i` (la fin s'il n'y en a pas).
fn long_bracket_end(code: &[u8], mut i: usize, equal: usize) -> usize {
    while i < code.len() {
        if code[i] == b']' {
            let n = code[i + 1..].iter().take_while(|&&o| o == b'=').count();
            if n == equal && code.get(i + 1 + n) == Some(&b']') {
                return i + n + 2;
            }
        }
        i += 1;
    }
    code.len()
}

/// La fin d'un texte entre `'` ou `"` (ou entre accents graves) commencé en `i` : après le délimiteur fermant, ou au
/// retour à la ligne s'il n'est pas fermé. Un `\` garde ce qui le suit, et `\z` tous les blancs qui suivent.
fn text_end(code: &[u8], i: usize) -> usize {
    let closing = code[i];
    let mut j = i + 1;
    while j < code.len() {
        match code[j] {
            o if o == closing => return j + 1,
            b'\n' => return j,
            b'\r' if closing != b'`' => return j,
            b'\\' if closing != b'`' => {
                j += 1;
                match code.get(j) {
                    Some(&a @ (b'\n' | b'\r')) => {
                        j += 1;
                        if code.get(j).is_some_and(|&b| (b == b'\n' || b == b'\r') && b != a) {
                            j += 1;
                        }
                    }
                    Some(b'z') => {
                        j += 1;
                        while code.get(j).is_some_and(|&b| blank(b) || b == b'\n' || b == b'\r') {
                            j += 1;
                        }
                    }
                    Some(_) => j += 1,
                    None => {}
                }
            }
            _ => j += 1,
        }
    }
    code.len()
}

/// Le code allégé : mêmes lignes, sans commentaires, blancs resserrés.
pub fn lighten(code: &[u8]) -> Vec<u8> {
    let mut output = Vec::with_capacity(code.len());
    // Un blanc vu depuis le dernier octet écrit : une espace sera mise avant le prochain mot de la ligne.
    let mut space = false;
    let mut i = 0;
    // Écrit un morceau de code (un mot, un texte) : précédé d'une espace si un blanc le séparait du précédent.
    let write = |output: &mut Vec<u8>, space: &mut bool, chunk: &[u8]| {
        if *space && !matches!(output.last(), None | Some(b'\n' | b'\r')) {
            output.push(b' ');
        }
        *space = false;
        output.extend_from_slice(chunk);
    };
    while i < code.len() {
        let o = code[i];
        match o {
            b'\n' | b'\r' => {
                space = false;
                output.push(o);
                i += 1;
            }
            o if blank(o) => {
                space = true;
                i += 1;
            }
            b'"' | b'\'' | b'`' => {
                let end = text_end(code, i);
                write(&mut output, &mut space, &code[i..end]);
                i = end;
            }
            b'[' => {
                let end = long_bracket(&code[i..]).map_or(i + 1, |equal| long_bracket_end(code, i + 2 + equal, equal));
                write(&mut output, &mut space, &code[i..end]);
                i = end;
            }
            b'-' if code.get(i + 1) == Some(&b'-') => {
                if let Some(equal) = long_bracket(&code[i + 2..]) {
                    // Un commentaire long : ses retours à la ligne restent ; sans retour, il sépare comme un blanc.
                    let end = long_bracket_end(code, i + 4 + equal, equal);
                    let returns: Vec<u8> = code[i..end].iter().copied().filter(|&o| o == b'\n' || o == b'\r').collect();
                    if returns.is_empty() {
                        space = true;
                    } else {
                        space = false;
                        output.extend_from_slice(&returns);
                    }
                    i = end;
                } else {
                    let end = code[i..].iter().position(|&o| o == b'\n' || o == b'\r').map_or(code.len(), |n| i + n);
                    if code.get(i + 2) == Some(&b'!') {
                        // Une directive de Luau : gardée telle quelle.
                        write(&mut output, &mut space, &code[i..end]);
                    } else {
                        space = true;
                    }
                    i = end;
                }
            }
            _ => {
                // Un mot ou un signe : jusqu'au prochain blanc, texte, crochet ou commentaire.
                let mut end = i + 1;
                while end < code.len() {
                    let c = code[end];
                    if blank(c) || matches!(c, b'\n' | b'\r' | b'"' | b'\'' | b'`' | b'[') {
                        break;
                    }
                    if c == b'-' && code.get(end + 1) == Some(&b'-') {
                        break;
                    }
                    end += 1;
                }
                write(&mut output, &mut space, &code[i..end]);
                i = end;
            }
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(code: &str) -> String {
        String::from_utf8(lighten(code.as_bytes())).unwrap()
    }

    /// Le code compilé par Luau, comme la couche le compile (les empreintes entre accents graves d'abord).
    pub(crate) fn compile(code: &[u8]) -> Vec<u8> {
        let code = macca_resources::hash::grave_accents(code);
        mlua::chunk::Compiler::new().compile(&*code).unwrap()
    }

    #[test]
    fn comments_leave_lines_remain() {
        assert_eq!(a("local a = 1 -- un commentaire\n    local b = 2\n"), "local a = 1\nlocal b = 2\n");
        assert_eq!(a("--[[ en tête\nsur deux lignes ]]\nprint(1)"), "\n\nprint(1)");
        assert_eq!(a("a--[[x]]b"), "a b");
        assert_eq!(a("a = 1 --[==[ ]] encore ]==] b = 2"), "a = 1 b = 2");
        assert_eq!(a("x = 1\t\t+   2  \r\n  y = 3"), "x = 1 + 2\r\ny = 3");
        // Rien ne change dans les textes, ni dans les empreintes entre accents graves.
        assert_eq!(a("s = 'a -- b'  .. \"c --[[ d ]]\"  -- fin"), "s = 'a -- b' .. \"c --[[ d ]]\"");
        assert_eq!(a("l = [[ ligne -- 1\n  ligne 2 ]] -- x"), "l = [[ ligne -- 1\n  ligne 2 ]]");
        assert_eq!(a("h = `adder`  -- `x`"), "h = `adder`");
        assert_eq!(a("s = 'a\\'  -- b' --c"), "s = 'a\\'  -- b'");
        assert_eq!(a("s = \"a\\\n  b\" -- c"), "s = \"a\\\n  b\"");
        assert_eq!(a("s = \"a\\\r\n-- b\" -- c"), "s = \"a\\\r\n-- b\"");
        assert_eq!(a("s = 'a\\z\n   -- b' --c"), "s = 'a\\z\n   -- b'");
        // Deux signes moins ne se collent jamais en commentaire.
        assert_eq!(a("x = a - --[[c]]-b"), "x = a - -b");
        assert_eq!(a("x = a - -- c\n-b"), "x = a -\n-b");
        // Les directives de Luau restent.
        assert_eq!(a("--!native\n--!optimize 2\n-- rien\nprint(1)"), "--!native\n--!optimize 2\n\nprint(1)");
        // Un texte jamais fermé, un commentaire long jamais fermé : rien ne déborde.
        assert_eq!(a("s = 'abc\nb = 1"), "s = 'abc\nb = 1");
        assert_eq!(a("a = 1 --[[ jamais\nfermé"), "a = 1\n");
        assert_eq!(a("t[ [[x]] ] = 1"), "t[ [[x]] ] = 1");
    }

    #[test]
    fn code_compile_is_same() {
        let samples = [
            "local function f(a, b) -- somme\n  return a + b --[[ et rien d'autre ]]\nend\nprint(f(1, 2))",
            "local t = {\n  -- un\n  a = 1, --[==[ deux ]==]\n  b = `adder`,\n}\nfor k, v in pairs(t) do print(k, v) end",
            "local s = [[\n-- pas un commentaire\n]]\nlocal x = 10 - -5 --[[c]] -1\nprint(s, x)",
            "local n = 0x1F--commentaire collé\nlocal e = 1e-3 -- 1e-3\nprint(n, e, `ADDER` == `adder`)",
            "--!optimize 2\nlocal v: number = 3 -- typé\ntype T = { a: number }\nlocal i = if v > 2 then 'grand' else 'petit'\nprint(i)",
            "print('fin sans retour') -- dernier",
            "local s = 'a\\z\n     -- dans le texte'\r\nlocal t = \"b\\\r\n-- aussi\" -- pas ici\r\nprint(s, t)",
        ];
        for code in samples {
            let light = lighten(code.as_bytes());
            assert_eq!(compile(code.as_bytes()), compile(&light), "{code}\n---\n{}", String::from_utf8_lossy(&light));
            assert_eq!(code.matches('\n').count(), light.iter().filter(|&&o| o == b'\n').count());
        }
    }

    #[test]
    fn scripts_repo_compile_same() {
        // Tous les fichiers Lua des ressources du dépôt (`server\resources`) : même code compilé, mêmes lignes, et
        // moins d'octets.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../resources");
        let mut to_see = vec![root];
        let (mut files, mut before, mut after) = (0, 0, 0);
        while let Some(d) = to_see.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    to_see.push(p);
                } else if p.extension().is_some_and(|x| x == "lua") {
                    let code = std::fs::read(&p).unwrap();
                    let light = lighten(&code);
                    assert_eq!(compile(&code), compile(&light), "{}", p.display());
                    let lines = |c: &[u8]| c.iter().filter(|&&o| o == b'\n').count();
                    assert_eq!(lines(&code), lines(&light), "{}", p.display());
                    files += 1;
                    before += code.len();
                    after += light.len();
                }
            }
        }
        assert!(files > 10, "{files} fichiers Lua seulement");
        assert!(after < before, "{before} → {after}");
        println!("allègement : {files} fichiers Lua, {before} → {after} octets");
    }
}
