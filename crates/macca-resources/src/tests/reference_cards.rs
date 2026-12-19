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
