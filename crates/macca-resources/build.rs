//! The lists of the game's models: the full ones come with the SDK (`sdk/data`, downloaded by `tools/setup.ps1`);
//! without it, a few examples are enough to build and test.
use std::{env, path::Path};

fn main() {
    let here = env::var("CARGO_MANIFEST_DIR").expect("cargo sets it");
    println!("cargo::rustc-check-cfg=cfg(full_models)");
    let full = Path::new(&here).join("../../sdk/data");
    println!("cargo:rerun-if-changed={}", full.display());
    let complete = ["vehicles", "peds", "weapons"].iter().all(|n| full.join(format!("{n}.tsv")).is_file());
    let folder = if complete { full } else { Path::new(&here).join("data/sample") };
    if complete {
        println!("cargo:rustc-cfg=full_models");
    }
    for name in ["vehicles", "peds", "weapons"] {
        println!("cargo:rustc-env=MACCA_{}={}", name.to_uppercase(), folder.join(format!("{name}.tsv")).display());
    }
}
