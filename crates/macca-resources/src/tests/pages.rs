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
    let ResourcePage { resource, input, files, folder, source } = page;
    assert_eq!(resource, "sp-page");
    assert_eq!(input, "web/index.html", "propre et en minuscules, comme les fichiers déclarés");
    assert!(files.contains(&"web/app.js".to_owned()) && files.contains(&"web/index.html".to_owned()));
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
            PageCall::Response(12, 200, "ancien nom".into()),
        ]
    );
    // Un gestionnaire peut attendre avant de répondre.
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
