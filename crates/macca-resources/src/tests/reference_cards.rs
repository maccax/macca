//! Chaque convar des modèles, chaque commande et chaque événement de la couche a sa page dans `docs/reference`.

use std::path::Path;

fn page(folder: &str, name: &str) -> bool {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference").join(folder).join(format!("{name}.md")).is_file()
}

/// Les mots entre guillemets d'une constante `[&str; N]` de la source.
fn listed<'a>(source: &'a str, constant: &str) -> Vec<&'a str> {
    let start = source.find(constant).unwrap_or_else(|| panic!("{constant} introuvable"));
    let from = start + source[start..].find("= [").unwrap();
    let list = &source[from..from + source[from..].find(']').unwrap()];
    list.split('"').skip(1).step_by(2).collect()
}

/// Chaque fonction posée par `engine/`, en Rust ou en Lua : sept du serveur n'avaient pas de fiche avant la 0.4.9.
#[test]
fn every_function_of_the_layer_has_its_card() {
    let reference = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference");
    let families = std::fs::read_dir(reference.join("natives")).unwrap().flatten().map(|d| d.path());
    let folders: Vec<std::path::PathBuf> = families.chain([reference.join("functions")]).collect();
    let has_page = |n: &str| folders.iter().any(|d| d.join(format!("{n}.md")).is_file());
    let public = |n: &str| n.starts_with(|c: char| c.is_ascii_uppercase()) && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let mut functions = std::collections::BTreeSet::new();
    for f in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src/engine")).unwrap().flatten().filter(|f| f.path().is_file()) {
        let text = std::fs::read_to_string(f.path()).unwrap();
        let rust = text.split(".set(").skip(1).filter_map(|rest| rest.trim_start().strip_prefix('"')?.split('"').next());
        let lua = text.lines().filter_map(|l| l.trim_start().strip_prefix("function ")?.split('(').next());
        functions.extend(rust.chain(lua).filter(|n| public(n)).map(str::to_owned));
    }
    assert!(functions.len() > 150, "{} fonctions seulement : l'essai ne lit plus la couche", functions.len());
    let missing: Vec<&String> = functions.iter().filter(|n| !has_page(n)).collect();
    assert!(missing.is_empty(), "fonctions sans page : {missing:?}");
}

/// Chaque fonction ouverte est dans les types TypeScript (`types/`).
#[test]
fn every_open_function_has_its_type() {
    // Un autre mot les remplace en JavaScript : `Vector3`, `GetHashKey`, `setTimeout`, `setTick`.
    const OTHERWISE: [&str; 12] = ["CreateThread", "SetTimeout", "ClearTimeout", "vector2", "vector3", "vector4", "vec", "vec2", "vec3", "vec4", "norm", "joaat"];
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../types");
    let types: String = ["client", "server", "runtime"].map(|f| std::fs::read_to_string(folder.join(format!("{f}.d.ts"))).unwrap()).concat();
    let typed: std::collections::HashSet<&str> = types.lines().filter_map(|l| l.strip_prefix("declare ")?.split([' ', '(', ':', '<']).nth(1)).collect();
    let reference = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference");
    let families = std::fs::read_dir(reference.join("natives")).unwrap().flatten().map(|d| d.path()).filter(|d| d.is_dir());
    let pages = families.chain([reference.join("functions")]).flat_map(|d| std::fs::read_dir(d).unwrap().flatten()).map(|f| f.path());
    let stable = pages.filter(|f| std::fs::read_to_string(f).unwrap().lines().any(|l| l == "status: stable"));
    let open: Vec<String> = stable.map(|f| f.file_stem().unwrap().to_string_lossy().into_owned()).filter(|n| n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).collect();
    assert!(open.len() > 2000, "{} pages lues seulement", open.len());
    let missing: Vec<&String> = open.iter().filter(|n| !typed.contains(n.as_str()) && !OTHERWISE.contains(&n.as_str())).collect();
    assert!(missing.is_empty(), "sans type TypeScript : {missing:?}");
}

#[test]
fn every_convar_of_the_templates_has_its_card() {
    let templates = [
        include_str!("../../../../server/template/config_sv.cfg"),
        include_str!("../../../../server/template/config_cl.cfg"),
        include_str!("../../../../server/template/server.cfg"),
    ];
    let mut missing = Vec::new();
    for line in templates.iter().flat_map(|t| t.lines()) {
        let words: Vec<&str> = line.trim_start_matches(['#', ' ']).split_whitespace().collect();
        if let [order, name, _, ..] = words[..]
            && matches!(order, "set" | "setr" | "sets")
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !page("convars", name)
        {
            missing.push(name);
        }
    }
    assert!(missing.is_empty(), "convars sans page : {missing:?}");
}

#[test]
fn every_command_has_its_card() {
    let engine = include_str!("../engine/mod.rs");
    let layer = include_str!("../layer.rs");
    let world = include_str!("../../../../server/resources/[macca]/macca-world/modules/world/sv_world.lua");
    let mut all: Vec<&str> = ["ENGINE_COMMANDS", "RIGHTS_COMMANDS", "BAN_COMMANDS"].iter().flat_map(|c| listed(engine, c)).collect();
    all.extend(listed(layer, "const COMMANDS"));
    all.extend(world.split("RegisterCommand('").skip(1).filter_map(|s| s.split('\'').next()));
    // macca-seats fait les siennes en boucle : seat1 … seat9, une par touche des chiffres.
    let seats = include_str!("../../../../server/resources/[macca]/macca-seats/modules/seats/cl_seats.lua");
    assert!(seats.contains("local command = 'seat' .. number") && seats.contains("for number = 1, 9 do"));
    all.extend(["seat1", "seat2", "seat3", "seat4", "seat5", "seat6", "seat7", "seat8", "seat9"]);
    all.push("exec");
    let missing: Vec<&str> = all.into_iter().filter(|c| !page("commands", c)).collect();
    assert!(missing.is_empty(), "commandes sans page : {missing:?}");
}

#[test]
fn every_event_of_the_layer_has_its_card() {
    let engine = include_str!("../engine/mod.rs");
    let mut sent: Vec<&str> = engine.split("self.trigger(\"").skip(1).filter_map(|s| s.split('"').next()).collect();
    // Ceux dont le nom dépend du côté.
    sent.extend(["onServerResourceStart", "onClientResourceStart", "onServerResourceStop", "onClientResourceStop"]);
    sent.extend(crate::sync::PROPOSALS);
    let missing: Vec<&str> = sent.into_iter().filter(|e| !page("events", e)).collect();
    assert!(missing.is_empty(), "événements sans page : {missing:?}");
}
