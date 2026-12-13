//! Turns `locales/*.json` into one lookup function per language. English is the reference: another language may miss a
//! text (English is shown instead), but may not have one that English does not.
use std::{collections::BTreeSet, env, fs, path::PathBuf};

use serde_json::Value;

const REFERENCE: &str = "en";

fn main() {
    let folder = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets it")).join("../../locales");
    println!("cargo:rerun-if-changed={}", folder.display());

    let mut files: Vec<PathBuf> = fs::read_dir(&folder)
        .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
        .flatten()
        .map(|entry| entry.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    // The reference first: language 0 is the one every missing text falls back to.
    files.sort_by_key(|p| p.file_stem().is_none_or(|s| s != REFERENCE));

    let mut reference: BTreeSet<String> = BTreeSet::new();
    let (mut languages, mut functions) = (String::new(), String::new());
    for (rank, file) in files.iter().enumerate() {
        let place = file.display();
        let content = fs::read_to_string(file).unwrap_or_else(|e| panic!("{place}: {e}"));
        let json: Value = serde_json::from_str(&content).unwrap_or_else(|e| panic!("{place}: {e}"));
        let word = |key: &str| json[key].as_str().unwrap_or_else(|| panic!("{place}: \"{key}\" is missing")).to_owned();
        let tag = word("tag");
        if rank == 0 {
            assert_eq!(tag, REFERENCE, "{place}: the reference language must exist");
        }
        let mut tags = vec![tag.to_lowercase()];
        tags.extend(json["aliases"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_lowercase));
        languages += &format!("    Language {{ tag: {tag:?}, name: {:?}, tags: &{tags:?}, text: text_{rank} }},\n", word("name"));

        functions += &format!("fn text_{rank}(key: &str) -> Option<&'static str> {{\n    Some(match key {{\n");
        for (key, text) in json["messages"].as_object().unwrap_or_else(|| panic!("{place}: \"messages\" is missing")) {
            let text = text.as_str().unwrap_or_else(|| panic!("{place}: {key} is not a text"));
            if rank == 0 {
                reference.insert(key.clone());
            } else {
                assert!(reference.contains(key), "{place}: {key} does not exist in English");
            }
            functions += &format!("        {key:?} => {text:?},\n");
        }
        functions += "        _ => return None,\n    })\n}\n";
    }
    let code = format!("static LANGUAGES: [Language; {}] = [\n{languages}];\n{functions}", files.len());
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets it")).join("languages.rs");
    fs::write(&out, code).unwrap_or_else(|e| panic!("{}: {e}", out.display()));
}
