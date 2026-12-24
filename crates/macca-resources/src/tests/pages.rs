//! L'interface web (NUI) côté couche. La page s'ouvre avant les scripts (leurs premiers
//! messages l'attendent), les messages partent à l'hôte, un rappel de la page n'arrive qu'aux gestionnaires de sa
//! ressource et ne répond qu'une fois, la page se ferme à l'arrêt.

use super::Bench;
use crate::client::Order;
use crate::host::{PageCall, ResourcePage};

const MANIFEST: &str = "ui_page 'Web/Index.html'\nfiles { 'web/index.html', 'web/app.js' }\nclient_script 'cl.lua'";

#[test]
fn page_opens_before_scripts_and_receives_their_messages() {
    let mut b = Bench::new();
    b.resource(
        "sp-page",
        MANIFEST,
        &[
            ("web/index.html", "<html></html>"),
            ("web/app.js", ""),
            ("cl.lua", "SendNUIMessage({ action = 'ouvrir' })\nSendNuiMessage('{\"brut\":true}')"),
        ],
    );
    b.launch_client_alone();
    let pages = b.host.pages();
    assert_eq!(pages.len(), 3, "{pages:?}");
    let PageCall::Open(page) = &pages[0] else { panic!("{pages:?}") };
    let ResourcePage { resource, input, files, folder, source, hosts, media_hosts } = page;
    assert!(hosts.is_empty() && media_hosts.is_none(), "rien de déclaré");
    assert_eq!(resource, "sp-page");
    assert_eq!(input, "web/index.html", "propre et en minuscules, comme les fichiers déclarés");
    assert_eq!(files, &["web/index.html", "web/app.js"], "ce que le manifeste déclare, sans ses scripts");
    assert!(folder.join("web/app.js").is_file());
    // Ses fichiers se lisent aussi par la page elle-même (ici dans le dossier) : seulement ceux qu'elle peut charger.
    assert!(!source.in_memory());
    assert_eq!(page.read("Web/Index.html").as_deref(), Some(&b"<html></html>"[..]));
    assert!(page.read("absent.txt").is_none() && page.read("../sp-page/web/app.js").is_none());
    assert_eq!(pages[1], PageCall::Message("sp-page".into(), r#"{"action":"ouvrir"}"#.into()));
    assert_eq!(pages[2], PageCall::Message("sp-page".into(), r#"{"brut":true}"#.into()));

    b.command("stop sp-page");
    b.round();
    assert_eq!(b.host.pages(), [PageCall::Close("sp-page".into())]);
}

#[test]
fn a_resource_without_a_page_lends_its_declared_files() {
    let mut b = Bench::new();
    b.resource("images", "files { 'img/*.png' }\nclient_script 'cl.lua'", &[("img/chaise.png", "png"), ("img/note.txt", "non"), ("cl.lua", "")]);
    b.resource("sans", "client_script 'cl.lua'", &[("cl.lua", "")]);
    b.launch_client_alone();
    let pages = b.host.pages();
    let [PageCall::Lend(files)] = &pages[..] else { panic!("{pages:?}") };
    assert_eq!((files.resource.as_str(), &files.files[..]), ("images", &["img/chaise.png".to_owned()][..]));
    assert_eq!(files.read("img/chaise.png").as_deref(), Some(&b"png"[..]));
    assert!(files.read("cl.lua").is_none() && files.read("img/note.txt").is_none(), "ni ses scripts, ni ce qu'elle ne déclare pas");

    b.command("stop images");
    b.round();
    assert_eq!(b.host.pages(), [PageCall::Close("images".into())]);
}

#[test]
fn callback_reaches_only_its_resource_handlers_and_answers_once() {
    let mut b = Bench::new();
    let a = r#"
        RegisterNUICallback('fermer', function(donnees, cb)
            print('a', donnees.raison, donnees.n)
            cb({ ok = true })
            cb('une deuxième réponse ne part pas')
        end)
        RegisterNUICallback('texte', function(donnees, cb) print('vide', next(donnees)) cb('ok') end)
        RegisterNUICallback('attend', function(_, cb) Wait(100) cb({}) end)
        AddEventHandler('__macca_nui:ancien', function(_, cb) cb('ancien nom') end)
    "#;
    b.resource("sp-a", MANIFEST, &[("web/index.html", ""), ("web/app.js", ""), ("cl.lua", a)]);
    let other = "RegisterNUICallback('fermer', function() print('sp-b ne doit pas le recevoir') end)";
    b.resource("sp-b", MANIFEST, &[("web/index.html", ""), ("web/app.js", ""), ("cl.lua", other)]);
    b.launch_client_alone();
    b.host.pages();
    b.lines();

    let orders = b.orders.clone().unwrap();
    let callback = |id, resource: &str, name: &str, body: &[u8]| {
        orders.send(Order::PageCallback(id, resource.into(), name.into(), body.to_vec())).unwrap();
    };
    callback(7, "sp-a", "fermer", br#"{"raison":"echap","n":2}"#);
    callback(8, "sp-a", "texte", b"");
    callback(9, "sp-a", "inconnu", b"{}");
    callback(10, "sp-z", "fermer", b"{}");
    callback(11, "sp-a", "attend", b"{}");
    callback(12, "sp-a", "ancien", b"{}");
    b.round();
    assert_eq!(b.lines(), ["[sp-a] a\techap\t2", "[sp-a] vide\tnil"]);
    assert_eq!(
        b.host.pages(),
        [
            PageCall::Response(7, 200, r#"{"ok":true}"#.into()),
            PageCall::Response(8, 200, "ok".into()),
            PageCall::Response(9, 404, "{}".into()),
            PageCall::Response(10, 404, "{}".into()),
            PageCall::Heard(11),
            PageCall::Response(12, 200, "ancien nom".into()),
        ]
    );
    // Un gestionnaire peut attendre avant de répondre : le délai de la page part du moment où il l'a reçu.
    b.advance(150);
    assert_eq!(b.host.pages(), [PageCall::Response(11, 200, "[]".into())]);
}

#[test]
fn focus_goes_to_game() {
    let mut b = Bench::new();
    let code = r#"
        SetNuiFocusKeepInput(true)
        SetNuiFocus(true, true)
        print(IsNuiFocused(), IsNuiFocusKeepingInput())
        SetNuiFocus(false, 0)
        print(IsNuiFocused())
    "#;
    b.resource("sp-page", MANIFEST, &[("web/index.html", ""), ("web/app.js", ""), ("cl.lua", code)]);
    b.launch_client_alone();
    assert_eq!(b.lines(), ["[sp-page] true\ttrue", "[sp-page] false"]);
    let pages = b.host.pages();
    assert_eq!(
        pages[1..],
        [
            PageCall::Keep("sp-page".into(), true),
            PageCall::Focus("sp-page".into(), true, true),
            PageCall::Focus("sp-page".into(), false, false),
        ]
    );
}

#[test]
fn a_resource_keeps_the_pause_menu_closed() {
    let mut b = Bench::new();
    let code = "DisableFrontendThisFrame() SetPauseMenuDisabled(true) SetPauseMenuDisabled(false)";
    b.resource("sp-course", "client_script 'cl.lua'\n", &[("cl.lua", code)]);
    b.launch_client_alone();
    assert!(b.lines().is_empty());
    let menu = crate::PAUSE_MENU_SLOT;
    let asked = [(true, true), (true, false), (false, false)].map(|(off, frame)| ("sp-course".to_owned(), menu, off, frame));
    assert_eq!(b.host.hud(), asked);
}

#[test]
fn hud_components_go_to_game() {
    let mut b = Bench::new();
    let code = r#"
        HideHudComponentThisFrame(34)
        DisplayRadar(false)
        DisplayRadar(true)
        SetHudComponentHidden(37, true)
        print(pcall(HideHudComponentThisFrame, 125))
    "#;
    b.resource("sp-course", "client_script 'cl.lua'\n", &[("cl.lua", code)]);
    b.launch_client_alone();
    let lines = b.lines();
    assert!(lines[0].starts_with("[sp-course] false") && lines[0].contains("from 0 to 124"), "{lines:?}");
    assert_eq!(
        b.host.hud(),
        [
            ("sp-course".into(), 34, true, true),
            ("sp-course".into(), 34, true, false),
            ("sp-course".into(), 34, false, false),
            ("sp-course".into(), 37, true, false),
        ]
    );
}

#[test]
fn loadscreen_is_the_first_declared_by_name() {
    use crate::loadscreen::Loadscreen;
    let mut b = Bench::new();
    b.resource("sp-none", "client_script 'cl.lua'", &[("cl.lua", "")]);
    let (chosen, notes) = Loadscreen::of(&b.catalog());
    assert!(chosen.is_none() && notes.is_empty(), "aucun écran imposé : {notes:?}");
    let base = "loadscreen 'html/index.html'\nfiles { 'html/index.html' }";
    b.resource("cc-loadscreen", base, &[("html/index.html", "")]);
    let (chosen, notes) = Loadscreen::of(&b.catalog());
    let chosen = chosen.unwrap();
    assert_eq!((chosen.page.resource.as_str(), chosen.page.input.as_str(), chosen.manual), ("cc-loadscreen", "html/index.html", false));
    assert!(notes.is_empty(), "{notes:?}");

    let own = "loadscreen 'Web/Load.html'\nloadscreen_manual_shutdown 'yes'\nfiles { 'web/style.css' }";
    b.resource("zz-mine", own, &[("web/load.html", ""), ("web/style.css", "")]);
    b.resource("aa-remote", "loadscreen 'https://example.com/'", &[]);
    b.resource("bb-other", "loadscreen 'index.html'", &[("index.html", "")]);
    let (chosen, notes) = Loadscreen::of(&b.catalog());
    let chosen = chosen.unwrap();
    assert_eq!(chosen.page.resource, "bb-other", "la première par son nom");
    assert!(!chosen.manual);
    assert_eq!(notes.len(), 3, "{notes:?}");
    assert!(notes[0].starts_with("aa-remote: remote loadscreen"), "{notes:?}");
    assert_eq!(notes[1..], ["cc-loadscreen: loadscreen ignored, bb-other already shows one", "zz-mine: loadscreen ignored, bb-other already shows one"]);

    let (mine, _) = Loadscreen::of(&{
        let mut c = (*b.catalog()).clone();
        c.manifests.retain(|n, _| n == "zz-mine");
        c
    });
    let mine = mine.unwrap();
    assert!(mine.manual);
    assert_eq!(mine.page.input, "web/load.html");
    assert!(mine.page.files.contains(&"web/style.css".to_owned()) && mine.page.files.contains(&"web/load.html".to_owned()));
}

#[test]
fn loadscreen_closes_only_when_a_resource_asks() {
    let mut b = Bench::new();
    let script = r#"
        RegisterCommand('seul', function() TriggerEvent('playerSpawned', { x = 1.0 }) end)
        RegisterCommand('apparu', function() ShutdownLoadingScreen() end)
        RegisterCommand('fermer', function() ShutdownLoadingScreenNui() end)
        RegisterCommand('dire', function() print(SendLoadingScreenMessage('{"step":"spawn"}')) end)
    "#;
    b.resource("sp-spawn", "client_script 'cl.lua'", &[("cl.lua", script)]);
    b.launch_client_alone();
    b.host.pages();
    b.command("seul");
    b.round();
    assert_eq!(b.host.pages(), [], "playerSpawned seul ne ferme rien");
    for c in ["apparu", "fermer", "dire"] {
        b.command(c);
        b.round();
    }
    // playerSpawned seul ne ferme rien : ShutdownLoadingScreen, appelée par la ressource, le fait.
    assert_eq!(
        b.host.pages(),
        [PageCall::LoadscreenClose(false), PageCall::LoadscreenClose(true), PageCall::LoadscreenMessage(r#"{"step":"spawn"}"#.into())]
    );
    assert_eq!(b.lines(), ["[sp-spawn] true"]);
}
