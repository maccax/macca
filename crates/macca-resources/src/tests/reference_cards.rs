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

/// Une fonction que le serveur a ne se dit pas « Client only » : sept fiches le disaient (24/12/2026), et les types du serveur, tirés d'elles, ignoraient `GetEntityCoords`.
#[test]
fn a_function_of_the_server_says_so_on_its_card() {
    // Git écrit les fins de ligne à la façon de chaque PC.
    let api = include_str!("../engine/api.rs").replace("\r\n", "\n");
    let from = &api[api.find("fn server_public(").unwrap()..];
    let server = &from[..from.find("\n}\n").unwrap()];
    let one = server.split("p.set(").skip(1).filter_map(|s| s.trim_start().strip_prefix('"')?.split('"').next());
    let several = server.split(" in [").skip(1).filter_map(|s| s.split(']').next()).flat_map(|l| l.split('"').skip(1).step_by(2));
    let names: std::collections::BTreeSet<&str> = one.chain(several).chain(listed(include_str!("../engine/remote.rs"), "const NATIVES")).collect();
    assert!(names.len() > 100, "{} fonctions seulement : l'essai ne lit plus la couche", names.len());
    let reference = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference");
    let families = std::fs::read_dir(reference.join("natives")).unwrap().flatten().map(|d| d.path());
    let folders: Vec<std::path::PathBuf> = families.chain([reference.join("functions")]).collect();
    let cards = |n: &str| folders.iter().filter_map(|d| std::fs::read_to_string(d.join(format!("{n}.md"))).ok()).collect::<String>();
    let wrong: Vec<&str> = names.into_iter().filter(|n| !["\nClient and server", "\nServer only"].iter().any(|side| cards(n).contains(side))).collect();
    assert!(wrong.is_empty(), "leur fiche ne dit pas que le serveur les a : {wrong:?}");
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

/// Les pages de ces dossiers de `docs`, par nom.
fn pages(folders: &[&str]) -> Vec<(String, String)> {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let (mut folders, mut pages): (Vec<_>, Vec<_>) = (folders.iter().map(|f| docs.join(f)).collect(), Vec::new());
    while let Some(folder) = folders.pop() {
        for path in std::fs::read_dir(folder).unwrap().flatten().map(|e| e.path()) {
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| e == "md") {
                let name = path.file_stem().unwrap().to_string_lossy().trim_end_matches("-2").to_owned();
                pages.push((name, std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n")));
            }
        }
    }
    pages
}

/// Une native change de nom, ses voisines la montrent encore sous l'ancien : onze fiches renvoyaient à rien (24/12/2026).
#[test]
fn every_see_also_leads_to_a_page() {
    let pages = pages(&["reference"]);
    let known: std::collections::HashSet<&str> = pages.iter().map(|(n, _)| n.as_str()).collect();
    let shown = |text: &str| -> Vec<String> {
        let line = text.lines().find_map(|l| l.strip_prefix("See also: ")).unwrap_or_default();
        line.split(", ").filter_map(|n| n.split(" (").next()).filter(|n| !n.is_empty()).map(|n| n.replace(':', ".")).collect()
    };
    let all: Vec<(&str, String)> = pages.iter().flat_map(|(n, t)| shown(t).into_iter().map(move |s| (n.as_str(), s))).collect();
    assert!(all.len() > 1000, "{} renvois seulement : l'essai ne lit plus les pages", all.len());
    let lost: Vec<_> = all.iter().filter(|(_, s)| !known.contains(s.as_str())).collect();
    assert!(lost.is_empty(), "{lost:#?}");
}

/// Une page neuve renvoyait à quatre fiches rangées ailleurs (25/12/2026). Les fichiers seulement : un titre change souvent, et mène au moins à la bonne page.
#[test]
fn every_link_of_the_guides_leads_to_a_file() {
    let docs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let (mut read, mut lost) = (0, Vec::new());
    for folder in ["scripting", "server"] {
        for path in std::fs::read_dir(docs.join(folder)).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "md")) {
            let text = std::fs::read_to_string(&path).unwrap();
            for link in text.split("](").skip(1).filter_map(|l| l.split(')').next()) {
                let file = link.trim_matches(['<', '>']).split('#').next().unwrap_or_default();
                // Une adresse du web, un lien de Macca, un titre de la même page ; un exemple de code peut contenir « ]( ».
                if file.is_empty() || file.contains(':') || !file.contains('.') && !file.ends_with('/') {
                    continue;
                }
                read += 1;
                if !path.parent().unwrap().join(file).exists() {
                    lost.push(format!("{} : {link}", path.file_name().unwrap().to_string_lossy()));
                }
            }
        }
    }
    assert!(read > 150, "{read} liens seulement : l'essai ne lit plus les guides");
    assert!(lost.is_empty(), "{lost:#?}");
}

/// Chaque exemple des fiches et des guides se compile, et n'appelle que des fonctions qui existent : deux fiches appelaient `GetVehiclePedIsIn` (24/12/2026).
#[test]
fn every_example_compiles_and_calls_what_exists() {
    let pages = pages(&["reference", "scripting", "server"]);
    // Une fiche commence par « --- » et dit son statut ; `Player` se lit sur la page des états.
    let open = |t: &str| t.starts_with("---") && !t.contains("\nstatus: experimental");
    let known: std::collections::HashSet<&str> = pages.iter().filter(|(_, t)| open(t)).map(|(n, _)| n.as_str()).chain(["Player"]).collect();
    // Une fonction pas encore ouverte s'explique avec sa voisine, fermée elle aussi : l'ajout et le retrait.
    let closed: std::collections::HashSet<&str> = pages.iter().filter(|(_, t)| t.starts_with("---") && !open(t)).map(|(n, _)| n.as_str()).collect();
    let (lua, mut read, mut wrong) = (mlua::Lua::new(), 0, Vec::new());
    for (name, text) in &pages {
        // Sa signature n'est pas du code : les exemples d'une fiche viennent après le premier titre.
        let from = if text.starts_with("---") { text.find("\n## ").unwrap_or(0) } else { 0 };
        for code in text[from..].split("```lua\n").skip(1).filter_map(|b| b.split("```").next()) {
            read += 1;
            if let Err(e) = lua.load(code).into_function() {
                wrong.push(format!("{name} : {e}"));
            }
            // Écrit à la chaîne, et trompeur à copier : quelqu'un attaché à lui-même, une position donnée comme force ou comme décalage (139 fiches, le 24/12/2026).
            if code.contains("PlayerPedId(), PlayerPedId()") || code.lines().any(|l| l.matches("GetEntityCoords(PlayerPedId())").count() > 1) {
                wrong.push(format!("{name} : un exemple qui ne montre rien"));
            }
            // `local result, result = …` : la seconde valeur efface la première (treize fiches, le 24/12/2026).
            let twice = |l: &str| {
                let names: Vec<&str> = l.trim_start().strip_prefix("local ").and_then(|l| l.split(" = ").next()).unwrap_or_default().split(", ").filter(|n| *n != "_").collect();
                names.iter().enumerate().any(|(i, n)| names[..i].contains(n))
            };
            if code.lines().any(twice) {
                wrong.push(format!("{name} : deux valeurs du même nom"));
            }
            for (at, _) in code.match_indices('(') {
                let before = &code[..at];
                let start = before.rfind(|c: char| !c.is_ascii_alphanumeric() && c != '_').map_or(0, |i| i + 1);
                let called = &before[start..];
                let member = before[..start].ends_with(['.', ':', '\'']);
                // Tout en majuscules, c'est un mot de SQL dans un texte : VARCHAR(64).
                let name_like = called.starts_with(|c: char| c.is_ascii_uppercase()) && called.contains(|c: char| c.is_ascii_lowercase());
                if name_like && !member && called != name && !known.contains(called) && !(closed.contains(name.as_str()) && closed.contains(called)) && !code.contains(&format!("function {called}(")) {
                    wrong.push(format!("{name} appelle {called}, qui n'existe pas ou n'est pas ouverte"));
                }
            }
        }
    }
    assert!(read > 3000, "{read} exemples seulement : l'essai ne lit plus les pages");
    assert!(wrong.is_empty(), "{wrong:#?}");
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
    let mut all: Vec<&str> = ["ENGINE_COMMANDS", "RIGHTS_COMMANDS", "BAN_COMMANDS", "FILE_COMMANDS"].iter().flat_map(|c| listed(engine, c)).collect();
    all.extend(listed(layer, "const COMMANDS"));
    all.extend(world.split("RegisterCommand('").skip(1).filter_map(|s| s.split('\'').next()));
    // macca-seats fait les siennes en boucle : seat1 … seat9, une par touche des chiffres.
    let seats = include_str!("../../../../server/resources/[macca]/macca-seats/modules/seats/cl_seats.lua");
    assert!(seats.contains("local command = 'seat' .. number") && seats.contains("for number = 1, 9 do"));
    all.extend(["seat1", "seat2", "seat3", "seat4", "seat5", "seat6", "seat7", "seat8", "seat9"]);
    // Celles que la console du serveur comprend d'elle-même : `status` n'avait pas de fiche avant la 0.6.0.
    let console = include_str!("../../../../server/src/console.rs");
    all.extend(console.lines().filter(|l| l.contains("\" => Action::")).filter_map(|l| l.split('"').nth(1)));
    assert!(all.contains(&"status"), "l'essai ne lit plus la console du serveur");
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
