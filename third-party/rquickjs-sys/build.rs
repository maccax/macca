//! QuickJS-ng, sans ses vérifications internes (NDEBUG) : une valeur perdue ne doit pas fermer le jeu.
fn main() {
    let target = std::env::var("TARGET").unwrap();
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    std::fs::write(out.join("bindings.rs"), format!("macro_rules! bindings_env {{ (\"TARGET\") => {{ \"{target}\" }}; }}")).unwrap();
    println!("cargo:rerun-if-changed=quickjs");
    let mut c = cc::Build::new();
    c.define("_GNU_SOURCE", None).define("NDEBUG", None).extra_warnings(false).warnings(false);
    if target.contains("msvc") {
        c.define("WIN32_LEAN_AND_MEAN", None).flag("/std:c11").flag("/experimental:c11atomics");
    } else {
        c.flag("-std=c11");
    }
    for file in ["libregexp.c", "libunicode.c", "quickjs.c", "dtoa.c"] {
        c.file(format!("quickjs/{file}"));
    }
    c.compile("quickjs");
}
