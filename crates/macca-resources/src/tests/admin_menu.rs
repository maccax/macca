//! Le menu admin du dépôt (`server\resources\[examples]\macca-admin-menu`) dans la couche, sans le jeu : F6, les gestes de
//! la page, les lieux mémorisés par le serveur. Seul le serveur ouvre le menu, au joueur qui en a le droit.

use std::path::{Path, PathBuf};

use super::Bench;
use crate::client::Order;
use crate::clock::Clock;
use crate::host::PageCall;

/// Copie un dossier et ce qu'il contient.
pub(super) fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let (source, target) = (e.path(), to.join(e.file_name()));
        if source.is_dir() {
            copy_tree(&source, &target);
        } else {
            std::fs::copy(&source, &target).unwrap();
        }
    }
}

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../server/resources/[examples]/macca-admin-menu")
}

/// Un banc avec ce menu, chez un joueur qui parle cette langue.
fn bench_in(language: &str, data: &Path) -> Bench {
    let mut b = Bench::on(data, Clock::manual());
    b.settings.language = Some(language.to_owned());
    b
}

/// Le menu du dépôt posé dans un dossier d'essai (sans son interface/ : le Lua et la page construite), avec ce
/// `server.cfg`. Rend le dossier temporaire (à garder), `data` et le dossier du menu.
fn place_menu(server_cfg: &str) -> (tempfile::TempDir, PathBuf, PathBuf) {
    let repo = repository();
    let copy = tempfile::tempdir().unwrap();
    let data = copy.path().join("data");
    let menu = data.join("resources").join("[examples]").join("macca-admin-menu");
    std::fs::create_dir_all(&menu).unwrap();
    std::fs::copy(repo.join("manifest.lua"), menu.join("manifest.lua")).unwrap();
    for folder in ["bootstrap", "locales", "modules", "web"] {
        copy_tree(&repo.join(folder), &menu.join(folder));
    }
    std::fs::write(data.join("server.cfg"), server_cfg).unwrap();
    (copy, data, menu)
}

fn messages(pages: &[PageCall]) -> Vec<&str> {
    pages
        .iter()
        .filter_map(|p| match p {
            PageCall::Message(_, json) => Some(json.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
fn listed_admin_menu() {
    // Le banc a tous les droits, comme le solo : le serveur dit oui à F6.
    let (_copy, data, menu) = place_menu("ensure macca-admin-menu\n");

    let mut b = bench_in("fr", &data);
    b.launch();
    let l = b.lines();
    assert!(!l.iter().any(|x| x.contains("error")), "{l:#?}");
    assert!(l.iter().any(|x| x == "[macca-admin-menu] prêt : F6 ouvre le menu admin"), "{l:#?}");
    let pages = b.host.pages();
    let Some(PageCall::Open(page)) = pages.first() else { panic!("{pages:?}") };
    assert!(page.files.iter().any(|f| f.starts_with("web/assets/") && f.ends_with(".js")), "{:?}", page.files);

    let orders = b.orders.clone().unwrap();
    let callback = |id: u64, name: &str, body: &str| {
        orders.send(Order::PageCallback(id, "macca-admin-menu".into(), name.into(), body.as_bytes().to_vec())).unwrap();
    };
    let gesture = |id: u64, level: &str, action: &str, index: u32| {
        callback(id, "gesture", &format!(r#"{{"action":"{action}","level":"{level}","index":{index}}}"#));
    };

    // F6 : la demande au serveur, son oui, puis le premier niveau, et le clavier à la page (sans la souris).
    orders.send(Order::Key(0x75, true)).unwrap();
    b.rounds(3);
    let pages = b.host.pages();
    let m = messages(&pages);
    assert!(m.iter().any(|x| x.contains(r#""stack":["root"]"#) && x.contains("Menu admin") && x.contains("Téléportation")), "{m:#?}");
    assert!(!m.iter().any(|x| x.contains("bientôt")), "une section sans rien à offrir ne se montre pas : {m:#?}");
    assert!(pages.contains(&PageCall::Focus("macca-admin-menu".into(), true, false)), "{pages:?}");
    // 0.1.6 : menu ouvert au clavier, le jeu garde ses entrées (on se déplace) ; la recherche (Tab) les lui reprend.
    assert!(pages.contains(&PageCall::Keep("macca-admin-menu".into(), true)), "le jeu garde ses entrées : {pages:?}");
    callback(10, "search", r#"{"active":true}"#);
    b.round();
    let pages = b.host.pages();
    assert!(pages.contains(&PageCall::Keep("macca-admin-menu".into(), false)), "la recherche reprend le clavier : {pages:?}");
    callback(11, "search", r#"{"active":false}"#);
    b.round();
    let pages = b.host.pages();
    assert!(pages.contains(&PageCall::Keep("macca-admin-menu".into(), true)), "recherche fermée : {pages:?}");

    // Véhicules (4e section) : faire apparaître, les familles, la liste entière avec ses noms ; F met le premier en
    // favori, qui se retrouve dans Favoris.
    gesture(20, "root", "select", 4);
    b.round();
    gesture(21, "vehicles", "select", 1);
    b.round();
    let m = b.host.pages();
    let m = messages(&m);
    assert!(m.iter().any(|x| x.contains("vehicle_families") && x.contains("Tous les véhicules") && x.contains("Voitures")), "{m:#?}");
    gesture(22, "vehicle_families", "select", 3);
    b.round();
    let m = b.host.pages();
    let m = messages(&m);
    assert!(m.iter().any(|x| x.contains("vehicle_list:all") && x.contains("Streamer 216-C") && x.contains(r#""favorite":false"#)), "{m:#?}");
    callback(23, "gesture", r#"{"action":"favorite","level":"vehicle_list:all","index":1,"value":true}"#);
    b.round();
    let m = b.host.pages();
    assert!(messages(&m).iter().any(|x| x.contains(r#""favorite":true"#)), "le favori est posé");
    callback(24, "gesture", r#"{"action":"back","level":"vehicle_list:all"}"#);
    b.round();
    gesture(25, "vehicle_families", "select", 1);
    b.round();
    let m = b.host.pages();
    let m = messages(&m);
    assert!(
        m.iter().any(|x| x.contains("vehicle_list:favorites") && x.contains(r#""favorite":true"#) && !x.contains("Aucun favori")),
        "{m:#?}"
    );
    for (id, level) in [(26, "vehicle_list:favorites"), (27, "vehicle_families")] {
        callback(id, "gesture", &format!(r#"{{"action":"back","level":"{level}"}}"#));
        b.round();
    }
    // Ma voiture (2e ligne) : sans voiture, elle dit quoi faire.
    gesture(29, "vehicles", "select", 2);
    b.round();
    let m = b.host.pages();
    let m = messages(&m);
    assert!(
        m.iter().any(|x| x.contains(r#""stack":["root","vehicles","my_car"]"#)
            && x.contains("Aucune voiture")
            && x.contains("Montez dans un véhicule")),
        "{m:#?}"
    );
    for (id, level) in [(60, "my_car"), (28, "vehicles")] {
        callback(id, "gesture", &format!(r#"{{"action":"back","level":"{level}"}}"#));
        b.round();
    }

    // Monde (6e section), Population (3e ligne) : les trois réglages du serveur et les interrupteurs ; la circulation
    // à 50 % passe par le serveur.
    gesture(50, "root", "select", 6);
    b.round();
    gesture(51, "world", "select", 3);
    b.round();
    let m = b.host.pages();
    let m = messages(&m);
    assert!(
        m.iter().any(|x| x.contains(r#""stack":["root","world","population"]"#)
            && x.contains("Circulation")
            && x.contains("Passants")
            && x.contains("Policiers")),
        "{m:#?}"
    );
    callback(52, "gesture", r#"{"action":"change","level":"population","index":1,"value":50}"#);
    b.rounds(4);
    let m = b.host.pages();
    assert!(messages(&m).iter().any(|x| x.contains("Circulation : 50 %.")), "{m:?}");
    for (id, level) in [(53, "population"), (54, "world")] {
        callback(id, "gesture", &format!(r#"{{"action":"back","level":"{level}"}}"#));
        b.round();
    }

    // Personnage (2e section) : changer de personnage, la liste entière ; un modèle sans nom connu prend son groupe et
    // un numéro.
    gesture(30, "root", "select", 2);
    b.round();
    gesture(31, "ped", "select", 1);
    b.round();
    gesture(32, "ped_groups", "select", 3);
    b.round();
    let m = b.host.pages();
    let m = messages(&m);
    assert!(m.iter().any(|x| x.contains("ped_list:all") && x.contains("Civil 0001")), "{m:#?}");
    for (id, level) in [(33, "ped_list:all"), (34, "ped_groups"), (35, "ped")] {
        callback(id, "gesture", &format!(r#"{{"action":"back","level":"{level}"}}"#));
        b.round();
    }

    // Armes (3e section) : choisir une arme, toutes, avec leur nom français ; « Choisir une arme » est la 1re ligne.
    gesture(40, "root", "select", 3);
    b.round();
    let m = b.host.pages();
    let m = messages(&m);
    assert!(m.iter().any(|x| x.contains(r#""stack":["root","weapons"]"#) && !x.contains("Toutes les armes")), "{m:#?}");
    gesture(41, "weapons", "select", 1);
    b.round();
    let m = b.host.pages();
    let m = messages(&m);
    assert!(m.iter().any(|x| x.contains("weapon_categories") && x.contains("Armes blanches")), "{m:#?}");
    gesture(42, "weapon_categories", "select", 3);
    b.round();
    let m = b.host.pages();
    let m = messages(&m);
    assert!(m.iter().any(|x| x.contains("weapon_list:all") && x.contains("Batte de baseball")), "{m:#?}");
    for (id, level) in [(43, "weapon_list:all"), (44, "weapon_categories"), (45, "weapons")] {
        callback(id, "gesture", &format!(r#"{{"action":"back","level":"{level}"}}"#));
        b.round();
    }

    // Téléportation (8e section) : les lieux de la carte (3e ligne), une famille, puis les endroits de la banque, qui en a huit.
    gesture(1, "root", "select", 8);
    b.round();
    gesture(80, "teleport", "select", 3);
    b.round();
    gesture(81, "places", "select", 2);
    b.round();
    let m = b.host.pages();
    let m = messages(&m);
    assert!(m.iter().any(|x| x.contains(r#""stack":["root","teleport","places"]"#) && x.contains("Tous les lieux")), "{m:#?}");
    assert!(m.iter().any(|x| x.contains("places:all") && x.contains("Fleeca Bank") && x.contains("8 adresses")), "{m:#?}");
    for (id, level) in [(82, "places:all"), (83, "places")] {
        callback(id, "gesture", &format!(r#"{{"action":"back","level":"{level}"}}"#));
        b.round();
    }
    // Le lieu 3 (7e ligne : avancer, monter, les lieux de la carte, le séparateur, les lieux 1 à 3).
    gesture(2, "teleport", "select", 7);
    b.round();
    let m = b.host.pages();
    let m = messages(&m);
    assert!(m.iter().any(|x| x.contains(r#""stack":["root","teleport","place:3"]"#) && x.contains("Y aller")), "{m:#?}");

    // Mémoriser (2e ligne) : par le serveur, gardé dans places.json ; puis y aller (1re ligne).
    gesture(3, "place:3", "select", 2);
    b.rounds(4);
    gesture(4, "place:3", "select", 1);
    b.rounds(2);
    let m = b.host.pages();
    let m = messages(&m);
    assert!(m.iter().any(|x| x.contains("Lieu 3 mémorisé.")), "{m:#?}");
    assert!(m.iter().any(|x| x.contains("Vous êtes au Lieu 3.")), "{m:#?}");
    let file = std::fs::read_to_string(menu.join("places.json")).expect("les lieux gardés par le serveur");
    assert!(file.contains("Lieu 3"), "{file}");

    // Retour : le niveau d'avant ; un geste du niveau quitté est ignoré.
    callback(5, "gesture", r#"{"action":"back","level":"place:3"}"#);
    b.round();
    gesture(6, "place:3", "select", 1);
    b.round();
    let m = b.host.pages();
    let m = messages(&m);
    assert!(m.iter().any(|x| x.contains(r#""stack":["root","teleport"]"#) && x.contains("mémorisé")), "{m:#?}");
    assert!(!m.iter().any(|x| x.contains("Vous êtes au")), "le geste d'un niveau quitté ne fait rien : {m:#?}");

    // Alt : la souris aussi ; puis fermer : le jeu reprend la main.
    callback(7, "mouse", "{}");
    b.round();
    callback(8, "close", "{}");
    b.round();
    let pages = b.host.pages();
    assert!(pages.contains(&PageCall::Focus("macca-admin-menu".into(), true, true)), "{pages:?}");
    assert!(messages(&pages).iter().any(|x| x.contains(r#""action":"close""#)), "{pages:?}");
    assert!(pages.contains(&PageCall::Focus("macca-admin-menu".into(), false, false)), "{pages:?}");
    let l = b.lines();
    assert!(!l.iter().any(|x| x.contains("error")), "{l:#?}");
}

/// Sans `command.adminmenu`, F6 n'ouvre rien et les actions envoyées sont refusées ; le droit donné, tout passe.
#[test]
fn menu_admin_request_right() {
    let (_copy, data, menu) = place_menu("ensure macca-admin-menu\n");
    std::fs::write(menu.join("lieux.json"), r#"{"1":{"nom":"Garage","x":1.0,"y":2.0,"z":3.0,"cap":0.0}}"#).unwrap();
    let mut b = bench_in("fr", &data);
    b.settings.all_rights = false;
    b.launch();
    b.rounds(3);
    b.lines();
    b.host.pages();
    let orders = b.orders.clone().unwrap();
    let f6 = || {
        orders.send(Order::Key(0x75, true)).unwrap();
        orders.send(Order::Key(0x75, false)).unwrap();
    };
    let open = |pages: &[PageCall]| {
        messages(pages).iter().any(|x| x.contains(r#""stack":["root"]"#))
            || pages.contains(&PageCall::Focus("macca-admin-menu".into(), true, false))
    };

    // Sans le droit : F6 n'ouvre rien ; le joueur et le serveur le disent ; les lieux ne sont pas partis.
    f6();
    b.rounds(3);
    let pages = b.host.pages();
    assert!(!open(&pages), "{pages:?}");
    let l = b.lines();
    assert!(l.iter().any(|x| x.contains("menu admin : refusé par le serveur (droit command.adminmenu)")), "{l:#?}");
    assert!(l.iter().any(|x| x.contains("asks for the admin menu: refused, without the right command.adminmenu")), "{l:#?}");
    assert_eq!(b.client_side::<i64>("macca-admin-menu", "return #Places"), 0, "les lieux ne partent qu'avec le droit");

    // Les actions du menu, envoyées sans lui : le serveur les refuse.
    b.client_side::<()>(
        "macca-admin-menu",
        "TriggerServerEvent('macca-admin-menu:population', 'population_pedDensity', 0.5)
         TriggerServerEvent('macca-admin-menu:places:save', 2, { name = 'Ailleurs', x = 4, y = 5, z = 6 })",
    );
    b.rounds(3);
    let density = "return GetConvar('population_pedDensity', 'absente')";
    assert_eq!(b.server_side::<String>("macca-admin-menu", density), "absente");
    let file = std::fs::read_to_string(menu.join("places.json")).unwrap();
    assert!(!file.contains("Ailleurs"), "{file}");

    // Le droit donné à la console du serveur : F6 ouvre le menu, et les lieux arrivent.
    b.server_command("add_ace player.1 command.adminmenu allow");
    b.rounds(2);
    f6();
    b.rounds(4);
    let pages = b.host.pages();
    assert!(open(&pages), "{pages:?}");
    assert_eq!(b.client_side::<String>("macca-admin-menu", "return Places[1].name"), "Garage");
    let l = b.lines();
    assert!(!l.iter().any(|x| x.contains("error") || x.contains("refus")), "{l:#?}");
}

/// Les joueurs et les ressources : les listes viennent du serveur, ce qu'on fait à un joueur se fait dans son jeu, et le serveur seul juge les droits.
#[test]
fn players_and_resources_go_through_the_server() {
    const MENU: &str = "macca-admin-menu";
    let (_copy, data, _menu) = place_menu("ensure macca-admin-menu\n");
    let mut b = bench_in("fr", &data);
    b.settings.all_rights = false;
    b.launch();
    b.player_second();
    b.server_command("add_ace player.1 command.adminmenu allow");
    b.rounds(2);
    b.lines();
    b.server_side::<()>(MENU, "GetPlayerPed = function(id) return 100 + id end GetEntityCoords = function(ped) return vector3(ped, 0.0, 5.0) end");
    let second = |code: &str| -> String {
        let engine = b.second.as_ref().unwrap().engine();
        engine.active(MENU).expect("le menu tourne chez le second").lua.load(code).eval().unwrap()
    };
    let watch = "moved, still = 'non', 'non'
        SetEntityCoordsNoOffset = function(_, at) moved = tostring(at.x) end
        FreezeEntityPosition = function(_, on) still = tostring(on) end
        return ''";
    b.client_side::<String>(MENU, watch);
    second(watch);
    // Une ligne d'un niveau, par son texte ; son action ou son changement, puis le temps que le serveur réponde.
    let change = |level: &str, label: &str, value: bool| {
        b.client_side::<()>(MENU, &format!(
            "local name, argument = ('{level}'):match('^([^:]+):?(.*)$')
             for _, item in ipairs(Levels[name](argument).items) do
                 if item.label == '{label}' then return (item.action or item.change)({value}) and nil end
             end
             error('pas de ligne {label}')"
        ));
        b.rounds(4);
        b.advance(800);
        b.rounds(4);
    };
    let act = |level: &str, label: &str| change(level, label, true);
    let labels = |level: &str| b.client_side::<String>(MENU, &format!(
        "local name, argument, t = ('{level}'):match('^([^:]+):?(.*)$'), nil, {{}}
         for _, item in ipairs(Levels[name](('{level}'):match(':(.*)$')).items) do t[#t + 1] = item.label end
         return table.concat(t, ' | ')"
    ));

    // La liste, à la première ouverture : elle arrive un instant plus tard.
    assert_eq!(labels("players"), "La liste arrive");
    b.rounds(4);
    assert_eq!(labels("players").split(" | ").count(), 2);
    assert_eq!(labels("one_player:2"), "Aller à lui | L’amener à moi | Le soigner | L’immobiliser", "sans kick ni ban, aucune sanction");
    assert_eq!(labels("one_player:1"), "Me soigner");

    act("one_player:2", "L’amener à moi");
    assert_eq!((second("return moved"), b.client_side::<String>(MENU, "return moved")), ("103".into(), "non".into()));
    act("one_player:2", "Aller à lui");
    assert_eq!((second("return moved"), b.client_side::<String>(MENU, "return moved")), ("103".into(), "104".into()));
    change("one_player:2", "L’immobiliser", true);
    assert_eq!((second("return still"), b.client_side::<String>(MENU, "return still")), ("true".into(), "non".into()));
    change("one_player:2", "L’immobiliser", false);
    assert_eq!(second("return still"), "false");

    // Un joueur sans le droit n'agit sur personne, et ne reçoit aucune liste.
    second("TriggerServerEvent('macca-admin-menu:players:act', 'freeze', 1, true) TriggerServerEvent('macca-admin-menu:players:request') return ''");
    b.rounds(4);
    assert_eq!(b.client_side::<String>(MENU, "return still"), "non");
    assert_eq!(second("return Levels.players().subtitle"), "0 sur le serveur");

    // Les ressources ne se montrent qu'avec un de leurs droits, et seulement ce qu'il permet.
    let open = || {
        b.client_side::<()>(MENU, "TriggerServerEvent('macca-admin-menu:open')");
        b.rounds(4);
    };
    open();
    assert!(!labels("root").contains("Ressources"));
    b.server_command("add_ace player.1 command.restart allow");
    b.server_command("add_ace player.1 command.kick allow");
    open();
    assert!(labels("root").contains("Joueurs | Ressources | Développeur"), "{}", labels("root"));
    labels("resources");
    b.rounds(4);
    assert_eq!(labels("resources"), MENU);
    assert_eq!(labels("resource:macca-admin-menu"), "C’est ce menu");

    // Expulser : la commande du serveur, au nom de celui qui l'a fait.
    b.host.set_time(10_000);
    b.client_side::<()>(MENU, "Levels.players()");
    b.rounds(4);
    assert!(labels("one_player:2").ends_with("Sanctions | Raison | L’expulser"), "{}", labels("one_player:2"));
    b.lines();
    act("one_player:2", "L’expulser");
    assert_eq!(b.server_side::<i64>(MENU, "return #GetPlayers()"), 1);
    assert_eq!(labels("players").split(" | ").count(), 1);
}

/// Tous les niveaux, du premier jusqu'au bout de chaque sous-menu : chacun se construit, et chaque ligne a ce que sa forme demande. La voiture et ses
/// peintures sont d'essai.
#[test]
fn every_level_of_the_menu_opens() {
    for (language, title) in [("en", "Admin menu"), ("fr", "Menu admin"), ("de", "Admin menu")] {
        every_level_opens_in(language, title);
    }
}

fn every_level_opens_in(language: &str, title: &str) {
    let (_copy, data, _menu) = place_menu("ensure macca-admin-menu\n");
    let mut b = bench_in(language, &data);
    b.launch();
    assert_eq!(b.client_side::<String>("macca-admin-menu", "return Levels.root().title"), title);
    b.client_side::<()>("macca-admin-menu", "TriggerServerEvent('macca-admin-menu:players:request') TriggerServerEvent('macca-admin-menu:resources:request')");
    b.rounds(4);
    let said = b.client_side::<String>(
        "macca-admin-menu",
        r##"
        local car = PlayerPedId() -- une entité que la couche connaît
        GetVehiclePedIsUsing = function() return car end
        GetEntityType = function() return 2 end
        GetIsDoorValid, IsVehicleModdable = function(_, door) return door < 5 end, function() return true end
        GetVehicleModsByCategory = function(_, category) return category == 'paint1_type' and { 0x11682522, 0x630AF3E6 } or { 1, 2, 3, 4 } end
        GetVehicleModColorComponents = function(mod) return mod < 5, mod * 60, 20, 255 - mod * 60 end
        GetVehicleMod = function(_, category) return category == 'paint1_type' and 0x630AF3E6 or 2 end
        GetMaxWantedLevel = function() return 5 end
        local seen, count, wrong, todo = {}, 0, {}, { 'root', 'resources' }
        while #todo > 0 do
            local id = table.remove(todo)
            if not seen[id] then
                seen[id], count = true, count + 1
                local name, argument = id:match('^([^:]+):?(.*)$')
                local level = Levels[name] and Levels[name](argument ~= '' and argument or nil)
                local function bad(what) wrong[#wrong + 1] = id .. ' : ' .. what end
                if not level or not level.title or not level.items or #level.items == 0 then
                    bad('rien à montrer')
                else
                    for i, item in ipairs(level.items) do
                        local kind, where = item.type or 'button', ('ligne %d (%s)'):format(i, tostring(item.label))
                        if type(item.label) ~= 'string' then bad(where .. ' sans texte') end
                        if kind == 'button' and not item.disabled and not item.submenu and not item.action then bad(where .. ' sans effet') end
                        if (kind == 'checkbox' or kind == 'slider' or kind == 'list') and not item.change then bad(where .. ' sans changement') end
                        if kind == 'list' and (#(item.options or {}) == 0 or item.value < 0 or item.value > #item.options) then bad(where .. ' hors de sa liste') end
                        if kind == 'slider' and not (item.min < item.max and item.value >= item.min and item.value <= item.max) then bad(where .. ' hors de ses bornes') end
                        if item.submenu then todo[#todo + 1] = item.submenu end
                    end
                end
            end
        end
        return #wrong > 0 and table.concat(wrong, '\n') or ('%d niveaux'):format(count)
        "##,
    );
    // Avec les listes entières du jeu (le SDK), des centaines de niveaux ; avec les petites listes d'exemple, quelques dizaines.
    let least = if cfg!(full_models) { 250 } else { 30 };
    assert!(said.ends_with(" niveaux") && said.trim_end_matches(" niveaux").parse::<u32>().is_ok_and(|n| n > least), "{language} : {said}");
}

/// Les textes donnés à `name` (`T('…')`, `t(x ? '…' : '…')`) dans ce code.
fn given_to<'a>(code: &'a str, name: &str) -> Vec<&'a str> {
    let mut found = Vec::new();
    for (at, _) in code.match_indices(&format!("{name}(")) {
        if code[..at].ends_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '.')) {
            continue;
        }
        let (mut depth, mut text, mut escaped) = (0, None, false);
        for (i, c) in code[at + name.len()..].char_indices() {
            let i = at + name.len() + i;
            match (text, c) {
                (Some(_), _) if escaped => escaped = false,
                (Some(_), '\\') => escaped = true,
                (Some(from), '\'') => {
                    found.push(&code[from..i]);
                    text = None;
                }
                (Some(_), _) => {}
                (None, '\'') => text = Some(i + 1),
                (None, '(') => depth += 1,
                (None, ')') => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                (None, _) => {}
            }
        }
    }
    found.retain(|t| !t.is_empty());
    found
}

fn sources(folder: &Path, kinds: &[&str], found: &mut Vec<(PathBuf, String)>) {
    for path in std::fs::read_dir(folder).unwrap().map(|e| e.unwrap().path()) {
        if path.is_dir() {
            sources(&path, kinds, found);
        } else if path.extension().is_some_and(|e| kinds.iter().any(|k| e == *k)) {
            let text = std::fs::read_to_string(&path).unwrap();
            found.push((path, text));
        }
    }
}

/// Nos ressources sont écrites en anglais, et leur `locales/fr.lua` a chacun de leurs textes, même ceux qui se disent pareil : qui les traduit vers une autre langue y trouve tout.
#[test]
fn every_text_of_our_resources_is_translated() {
    let resources = repository().join("../..");
    for (name, least) in [("[examples]/macca-admin-menu", 550), ("[macca]/macca-world", 15), ("[optional]/macca-spawn", 8)] {
        let folder = resources.join(name);
        let (mut lua, mut page) = (Vec::new(), Vec::new());
        for part in ["bootstrap", "modules"] {
            sources(&folder.join(part), &["lua"], &mut lua);
        }
        if folder.join("interface/src").is_dir() {
            sources(&folder.join("interface/src"), &["svelte", "ts"], &mut page);
        }
        let said: std::collections::BTreeSet<&str> =
            lua.iter().flat_map(|(_, code)| given_to(code, "T")).chain(page.iter().flat_map(|(_, code)| given_to(code, "t"))).collect();
        let french = std::fs::read_to_string(folder.join("locales/fr.lua")).unwrap();
        let translated: std::collections::BTreeSet<&str> = french.lines().filter_map(|l| l.strip_prefix("    ['")?.split_once("'] = '").map(|l| l.0)).collect();
        assert!(said.len() >= least, "{name} : {}", said.len());
        let (missing, unused) = (said.difference(&translated).collect::<Vec<_>>(), translated.difference(&said).collect::<Vec<_>>());
        assert!(missing.is_empty() && unused.is_empty(), "{name}, sans français : {missing:?} ; que rien ne dit : {unused:?}");
        // Un texte resté en français dans le code ne se verrait dans aucune langue.
        for (path, code) in &lua {
            for line in code.lines() {
                let spoken = line.split_once("--").map_or(line, |l| l.0);
                assert!(!spoken.contains(['à', 'â', 'é', 'è', 'ê', 'î', 'ô', 'û', 'ç', 'É', 'À']), "{} : {line}", path.display());
            }
        }
    }
}
