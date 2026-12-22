//! Les ressources du dépôt (`server\resources` : le menu admin et les exemples), posées comme sur un serveur neuf
//! avec les réglages du modèle (`server\template`), tournent des deux côtés, et les exemples font ce qu'ils disent.

use std::path::Path;

use super::Bench;
use crate::client::Order;
use crate::clock::Clock;
use crate::host::PageCall;

/// Copie un dossier et ce qu'il contient, comme le poseur du serveur (`server\packet\windows\place.ps1`) : sans les
/// sources des interfaces ni leurs outils.
fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let (source, target) = (e.path(), to.join(e.file_name()));
        if source.is_dir() {
            if !["interface", "node_modules"].contains(&e.file_name().to_string_lossy().as_ref()) {
                copy_tree(&source, &target);
            }
        } else {
            std::fs::copy(&source, &target).unwrap();
        }
    }
}

/// Le dossier `data` d'un serveur neuf, comme le pose `place.ps1` : les cfg du modèle à la racine, les ressources du
/// dépôt dans `resources\`.
fn repo_data() -> tempfile::TempDir {
    let server = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../server");
    let data = tempfile::tempdir().unwrap();
    for e in std::fs::read_dir(server.join("template")).unwrap().flatten() {
        std::fs::copy(e.path(), data.path().join(e.file_name())).unwrap();
    }
    copy_tree(&server.join("resources"), &data.path().join("resources"));
    data
}

#[test]
fn repo_examples() {
    // Le modèle démarre le menu admin et les exemples.
    let data = repo_data();
    let mut b = Bench::on(data.path(), Clock::manual());
    b.launch();
    let l = b.lines();
    assert!(!l.iter().any(|x| x.contains("error") || x.contains("rejected")), "{l:#?}");
    for expected in [
        "[macca-example-exchange/server] Essai arrive (joueur 1)",
        "[macca-example-loop] prête : « frames » compte les images, « density 0.1 » règle la population, \
         « density off » la rend",
        "[macca-example-exchange] prête : « say <texte> » envoie le texte au serveur, qui le rend à tous les joueurs",
        "[macca-example-exports] prête : « count [n] » fait avancer le compteur de macca-example-counter",
        "[macca-admin-menu] prêt : F6 ouvre le menu admin",
    ] {
        assert!(l.iter().any(|x| x == expected), "il manque « {expected} » dans {l:#?}");
    }
    // Les manifestes suivent les règles de Macca, et le modèle ne nomme que des ressources qui existent : aucune
    // remarque.
    let catalog = crate::scriptings::Catalog::read(data.path());
    assert!(catalog.errors.is_empty(), "{:?}", catalog.errors);
    assert!(catalog.notes.is_empty(), "{:?}", catalog.notes);
    for m in catalog.manifests.values() {
        assert!(m.notes.is_empty(), "{} : {:?}", m.name, m.notes);
    }
    assert!(crate::scriptings::Configuration::read(&catalog).notes.is_empty());
    // Le monde commun applique l'heure et la météo. Depuis l'ajout de applyWanted,
    // il lit aussi les trois valeurs du jeu avant toute commande de l'utilisateur ; sans plafond (par défaut), il coupe
    // aussi la radio de la police et ses renforts.
    b.rounds(5);
    let table = b.table();
    let world = [
        "PauseClock", "SetClockTime", "SetWeatherType", "SetWeatherTypeFrozen",
        "GetMaxWantedLevel", "PlayerPedId", "GetPlayerWantedLevel", "CancelAllPoliceReports", "EnableDispatchLaw2",
    ].map(|name| table.find(name).unwrap_or_else(|| panic!("{name} absent")).id);
    let calls = b.host.calls();
    assert!(calls.iter().all(|c| world.contains(&c.id)), "{:x?}", calls.iter().map(|c| c.id).collect::<Vec<_>>());
    assert!(world.iter().all(|id| calls.iter().any(|c| c.id == *id)));
    let lines = b.lines();
    assert!(lines.iter().all(|l| l.starts_with("[macca-world")), "{lines:#?}");

    // Un export entre deux ressources, et une fonction rappelée chez celle qui l'a donnée.
    b.command("count");
    b.command("count 9");
    b.round();
    assert_eq!(
        b.lines(),
        [
            "[macca-example-exports] compteur : 1",
            "[macca-example-exports] le compteur a atteint 10 (il vaut 10)",
            "[macca-example-exports] compteur : 10",
        ]
    );

    // Un échange client, serveur, client par événements réseau.
    b.command("say bonjour tout le monde");
    b.rounds(3);
    let l = b.lines();
    assert_eq!(l.len(), 1, "{l:?}");
    assert!(l[0].starts_with("[macca-example-exchange] ["), "{}", l[0]);
    assert!(l[0].ends_with("] Essai : bonjour tout le monde"), "{}", l[0]);
    b.command(&format!("say {}", "x".repeat(200)));
    b.rounds(3);
    assert_eq!(b.lines(), ["[macca-example-exchange/server] message refusé du joueur 1"]);

    // Une native « this frame » redite à chaque image, puis rendue.
    b.command("density 0.2");
    b.rounds(3);
    assert_eq!(b.lines(), ["[macca-example-loop] densité des véhicules et des personnages tenue à 0.20"]);
    // Trois tours, deux natives par image : le fil créé par la commande part au tick du même tour. Les autres ressources appellent aussi les leurs
    // (macca-world redit le plafond d'étoiles à chaque image).
    let table = crate::natives::TableNatives::builtin();
    let density = ["SetVehicleDensityMultiplierThisFrame", "SetPedDensityMultiplierThisFrame"].map(|n| table.find(n).unwrap().id);
    let densities = |b: &mut Bench| b.host.calls().into_iter().filter(|c| density.contains(&c.id)).collect::<Vec<_>>();
    let calls = densities(&mut b);
    assert_eq!(calls.len(), 6, "{calls:?}");
    assert!(calls.iter().all(|a| a.arguments == [u64::from(0.2f32.to_bits())]));
    b.command("density off");
    b.rounds(3);
    assert!(densities(&mut b).is_empty());
    b.lines();

    // L'exemple en JavaScript : une commande qui mesure, la même qui s'arrête.
    b.command("follow");
    b.round();
    b.advance(300);
    b.command("follow");
    b.round();
    assert_eq!(b.lines(), ["[macca-example-javascript] 0 m parcourus"]);

    // Une boucle par image : cinq secondes de l'heure du jeu, une image par tour.
    b.command("frames");
    for second in 1..=7 {
        b.host.set_time(second * 1000);
        b.round();
    }
    let l = b.lines();
    assert_eq!(l[0], "[macca-example-loop] je compte les images pendant 5 s…");
    assert_eq!(l[1], "[macca-example-loop] 5 images en 5.0 s : 1.0 images par seconde");

    // Redémarrer une ressource dont une autre se sert : le compteur repart de zéro, l'autre s'en remet.
    b.command("restart macca-example-counter");
    b.rounds(3);
    b.command("count 3");
    b.round();
    assert_eq!(b.lines(), ["[macca-example-exports] compteur : 3"]);
}

/// L'exemple en TypeScript, tel qu'il est construit : la page demande son état, la commande l'ouvre avec la liste venue du serveur, puis la ferme.
#[test]
fn typescript_example_talks_to_its_page() {
    let data = repo_data();
    let mut b = Bench::on(data.path(), Clock::manual());
    b.launch();
    b.rounds(3);
    b.host.pages();
    let name = "macca-example-typescript";
    let orders = b.orders.clone().unwrap();
    let ask = |b: &mut Bench, what: &str| {
        orders.send(Order::PageCallback(1, name.into(), what.into(), b"null".to_vec())).unwrap();
        b.round();
        b.host.pages()
    };
    assert_eq!(ask(&mut b, "ready"), [PageCall::Response(1, 200, "null".into())]);

    b.command("garage");
    b.round();
    let pages = b.host.pages();
    assert_eq!(pages[0], PageCall::Focus(name.into(), true, true));
    let PageCall::Message(_, open) = &pages[1] else { panic!("{pages:?}") };
    let whole = |list: &str| list.matches(r#""model":"#).count() == 4 && list.contains(r#""model":"akane""#) && list.contains(r#""taken":0"#);
    assert!(open.contains(r#""action":"open""#) && whole(open), "{open}");
    // Rechargée pendant qu'on l'écrit, la page retrouve ce qu'elle montrait.
    let PageCall::Response(1, 200, again) = &ask(&mut b, "ready")[0] else { panic!() };
    assert!(again.starts_with('[') && whole(again), "{again}");

    assert_eq!(
        ask(&mut b, "close"),
        [
            PageCall::Focus(name.into(), false, false),
            PageCall::Message(name.into(), r#"{"action":"close"}"#.into()),
            PageCall::Response(1, 200, "null".into()),
        ]
    );
}
