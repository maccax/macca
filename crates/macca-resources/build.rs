//! The lists of the game's models, one set per version of the game, under its public name: the full ones come with the SDK
//! (`sdk/data`, downloaded by `tools/setup.ps1`); without it, a few examples are enough to build and test.
use std::{env, fs, path::Path};

/// The version of the game these lists are for (`FIRST`, in `src/game_version.rs`).
const VERSION: &str = "dev";

fn main() {
    let here = env::var("CARGO_MANIFEST_DIR").expect("cargo sets it");
    println!("cargo::rustc-check-cfg=cfg(full_models)");
    let full = Path::new(&here).join("../../sdk/data");
    // Only once it is there: cargo runs a build script again at every command when a path it watches is missing. `tools/setup.ps1` marks this file as changed when it brings
    // the lists.
    if full.is_dir() {
        println!("cargo:rerun-if-changed={}", full.display());
    }
    let names = ["vehicles", "peds", "weapons", "clothes", "clothes-names", "outfits", "places", "parking", "doors", "effects", "scenarios", "weapon-parts", "weapon-finishes", "body-slots"];
    let complete = names.iter().all(|n| full.join(format!("{n}.tsv")).is_file());
    let folder = if complete { full } else { Path::new(&here).join("data/sample") };
    if complete {
        println!("cargo:rustc-cfg=full_models");
    }
    let lists = names.map(|n| {
        let list = folder.join(format!("{n}.tsv"));
        println!("cargo:rerun-if-changed={}", list.display());
        format!("include_str!({:?})", list.display().to_string())
    });
    let text = format!("static LISTS: &[(&str, [&str; 14])] = &[\n    ({VERSION:?}, [{}]),\n];\n", lists.join(", "));
    let to = Path::new(&env::var("OUT_DIR").expect("cargo sets it")).join("lists.rs");
    fs::write(&to, text).unwrap_or_else(|e| panic!("{}: {e}", to.display()));
}
