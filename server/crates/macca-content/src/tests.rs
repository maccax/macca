//! Les essais de bout en bout, en mémoire, sans réseau : le serveur prépare, les octets passent, la réserve du joueur
//! les garde chiffrés, la couche des ressources du joueur démarre ses ressources depuis la mémoire.

use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use macca_resources::client::{self, Client, Snapshot};
use macca_resources::clock::Clock;
use macca_resources::host::{PageCall, FakeHost};
use macca_resources::natives::TableNatives;
use macca_resources::scriptings::{Catalog, Configuration};
use macca_resources::server::{self, Server};
use macca_resources::output::Output;
use macca_resources::{Settings, transport};

use crate::*;

fn write(root: &Path, path: &str, text: &str) {
    let p = root.join(path);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, text).unwrap();
    dated(&p, SystemTime::now() - Duration::from_secs(60));
}

/// Tout juste écrit, un fichier se relirait à la préparation suivante.
fn dated(p: &Path, date: SystemTime) {
    std::fs::File::options().write(true).open(p).unwrap().set_modified(date).unwrap();
}

/// Ce qui ne doit jamais arriver chez le joueur en clair : le code des scripts serveur, et rien de lisible du reste.
const SERVER_SECRETS: [&str; 4] = ["SECRET-LIB-SERVEUR", "SECRET-SERVEUR-A", "SECRET-RACINE", "SECRET-DONNEES"];
const READABLE: [&str; 6] = ["Config", "pain", "<html", "Lib =", "print(", "fx_version"];

const CLIENT_A: &str = "print('client', Config.Nom, Lib.cote)\n\
    print(LoadResourceFile(GetCurrentResourceName(), 'data/prix.json'))\n\
    print(LoadResourceFile(GetCurrentResourceName(), 'server/sv_main.lua'), LoadResourceFile('sp-a', 'sv_racine.lua'))\n";

/// Le dossier d'un serveur : deux ressources, des scripts des deux côtés, des fichiers, une page.
fn test_server(data: &Path) {
    write(data, "server.cfg", "ensure sp-lib\nensure sp-a\n");
    write(data, "resources/[core]/sp-lib/fxmanifest.lua", "fx_version 'cerulean'\nfiles { 'partage.lua' }\nserver_script 'sv.lua'\n");
    write(data, "resources/[core]/sp-lib/partage.lua", "Lib = { cote = IsDuplicityVersion() and 'serveur' or 'client' }\n");
    write(data, "resources/[core]/sp-lib/sv.lua", "SecretLib = 'SECRET-LIB-SERVEUR'\nprint('lib serveur')\n");
    write(
        data,
        "resources/[jeu]/sp-a/fxmanifest.lua",
        "fx_version 'cerulean'\n\
         shared_scripts { '@sp-lib/partage.lua', 'shared/config.lua' }\n\
         client_scripts { 'client/*.lua' }\n\
         server_scripts { 'server/*.lua', 'sv_racine.lua' }\n\
         data_scripts { 'dt_racine.lua' }\n\
         files { 'data/*.json', 'html/*', '*.lua' }\n\
         ui_page 'html/index.html'\n",
    );
    write(data, "resources/[jeu]/sp-a/shared/config.lua", "-- La configuration (ce commentaire part à l'allègement).\nConfig = { Nom = 'sp-a' }\n");
    write(data, "resources/[jeu]/sp-a/client/cl_main.lua", CLIENT_A);
    write(data, "resources/[jeu]/sp-a/server/sv_main.lua", "local s = 'SECRET-SERVEUR-A'\nprint('serveur', Config.Nom, Lib.cote)\n");
    write(data, "resources/[jeu]/sp-a/sv_racine.lua", "local s = 'SECRET-RACINE'\nprint('racine')\n");
    write(data, "resources/[jeu]/sp-a/dt_racine.lua", "local s = 'SECRET-DONNEES'\n");
    write(data, "resources/[jeu]/sp-a/data/prix.json", "{\"pain\":2}");
    write(data, "resources/[jeu]/sp-a/html/index.html", "<html><script src=\"app.js\"></script></html>");
    write(data, "resources/[jeu]/sp-a/html/app.js", "console.log('page')\n");
}

fn names() -> Vec<String> {
    vec!["sp-lib".to_owned(), "sp-a".to_owned()]
}

/// Le joueur se connecte : il vérifie le manifeste, demande ce qui lui manque, le reçoit et le garde. Rend ce qu'il a
/// téléchargé (en octets) et sa source en mémoire.
fn connection(reserve: &Reserve, prep: &Preparation, key: &[u8; 32]) -> (u64, Arc<SourceMemory>) {
    let m = reserve.verify(&prep.manifest, key).unwrap();
    let missing = reserve.missing(&m);
    let mut downloaded = 0;
    for e in &missing.hashes {
        let bytes = prep.object(e).unwrap().unwrap();
        downloaded += bytes.len() as u64;
        reserve.receive(&m, e, &bytes).unwrap();
    }
    assert_eq!(downloaded, missing.bytes);
    assert!(reserve.missing(&m).hashes.is_empty(), "tout est là après réception");
    let keyring = Keyring::decode(&prep.keys()).unwrap();
    (downloaded, Arc::new(reserve.source(m, keyring)))
}

/// Les fichiers de la réserve, et leur contenu.
fn files_of(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut to_see = vec![folder.to_path_buf()];
    let mut v = Vec::new();
    while let Some(d) = to_see.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                to_see.push(p);
            } else {
                v.push((p.clone(), std::fs::read(&p).unwrap()));
            }
        }
    }
    v
}

/// La couche des ressources : le serveur sur son dossier, le joueur sur sa source en mémoire, reliés en mémoire ;
/// quelques tours, puis ce qui a été écrit et ce que la page a demandé.
fn make_run(data: &Path, source: Arc<SourceMemory>) -> (Vec<String>, Vec<PageCall>) {
    let catalog = Arc::new(Catalog::read(data));
    let from_client = Arc::new(Catalog::from_memory(source));
    assert!(from_client.errors.is_empty(), "{:?}", from_client.errors);
    let (output, lines) = Output::memory();
    let clock = Clock::manual();
    let settings = Settings { natives: None, ..Settings::for_data(data) };
    let natives = Arc::new(TableNatives::empty());
    let (endpoint, socket) = transport::in_memory();
    let server = Server::new(server::Setup {
        settings: settings.clone(),
        clock: clock.clone(),
        output: output.clone(),
        catalog: catalog.clone(),
        natives: natives.clone(),
        transport: Box::new(endpoint),
        snapshot: Arc::new(Mutex::new(Snapshot::default())),
    });
    server.apply(&Configuration::read(&catalog));
    let host = Arc::new(FakeHost::new());
    let (_orders, received) = channel();
    let client = Client::new(client::Setup {
        settings,
        clock,
        output,
        catalog: from_client,
        natives,
        host: host.clone(),
        transport: Some(Box::new(socket.attach())),
        orders: received,
        snapshot: Arc::new(Mutex::new(Snapshot::default())),
        alone: None,
    });
    for _ in 0..4 {
        server.receive();
        server.tick();
        client.tick();
    }
    client.stop();
    server.stop();
    let lines = std::mem::take(&mut *lines.lock().unwrap());
    (lines, host.pages())
}

/// Un index comme les écrivaient les serveurs d'avant la 0.5.1 : sans la ligne qui dit ce qui a fait les objets d'une ressource.
fn old_index(data: &Path) {
    let path = data.join("cache/send/index.txt");
    let text = std::fs::read_to_string(&path).unwrap();
    let kept: Vec<&str> = text.lines().filter(|l| !l.starts_with("S\t")).collect();
    assert!(kept.len() < text.lines().count());
    std::fs::write(&path, kept.join("\n") + "\n").unwrap();
}

/// Le serveur change de clé et garde son cache : les objets de l'ancienne ne servent plus, un joueur reçoit et lit tout. Au démarrage, les ressources
/// arrivent en plusieurs préparations. Ensuite, rien ne se refait.
#[test]
fn a_new_server_key_makes_new_objects() {
    for old in [false, true] {
        new_server_key(old);
    }
}

fn new_server_key(from_old_index: bool) {
    let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let data = d.path();
    test_server(data);
    let prepare = |s: &Shipping| s.prepare(&Catalog::read(data), &names()).unwrap();
    let old = Shipping::open(data, SendSettings::default()).unwrap();
    let before = prepare(&old);
    let one_by_one = |s: &Shipping| {
        let first = s.prepare(&Catalog::read(data), &names()[..1]).unwrap().report.facts_objects;
        (first, prepare(s))
    };
    if from_old_index {
        old_index(data);
        let same = Shipping::open(data, SendSettings::default()).unwrap();
        let (first, all) = one_by_one(&same);
        assert_eq!((first, all.report.facts_objects), (0, 0), "la même clé : rien ne se refait");
        old_index(data);
    }
    std::fs::rename(data.join("keys"), data.join("keys-avant")).unwrap();
    let new = Shipping::open(data, SendSettings::default()).unwrap();
    assert_ne!(new.key().public(), old.key().public());
    let (first, prep) = one_by_one(&new);
    assert_eq!((first + prep.report.facts_objects, prep.report.files), (before.report.files, before.report.files));
    let (downloaded, source) = connection(&Reserve::open(j.path(), Limits::default()), &prep, &new.key().public());
    assert_eq!(downloaded, prep.report.objects_bytes);
    let (lines, _) = make_run(data, source);
    assert!(lines.iter().any(|l| l == "[sp-a] client\tsp-a\tclient"), "{lines:#?}");
    assert_eq!(prepare(&Shipping::open(data, SendSettings::default()).unwrap()).report.facts_objects, 0, "relancé avec la même clé");
}

/// Un réglage d'envoi changé vaut pour toutes les ressources, même préparées l'une après l'autre.
#[test]
fn new_settings_remake_every_resource() {
    let d = tempfile::tempdir().unwrap();
    let data = d.path();
    test_server(data);
    let prepare = |s: &Shipping, names: &[String]| s.prepare(&Catalog::read(data), names).unwrap().report;
    let files = prepare(&Shipping::open(data, SendSettings::default()).unwrap(), &names()).files;
    let s = Shipping::open(data, SendSettings { lighten: !SendSettings::default().lighten, ..SendSettings::default() }).unwrap();
    assert_eq!(prepare(&s, &names()[..1]).facts_objects + prepare(&s, &names()).facts_objects, files);
    assert_eq!(prepare(&s, &names()).facts_objects, 0);
}

#[test]
fn complete_round_trip() {
    let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let data = d.path();
    test_server(data);
    let settings = SendSettings { lighten: true, ..SendSettings::default() };
    let shipping = Shipping::open(data, settings.clone()).unwrap();
    assert!(shipping.key().created() && data.join("keys/server.key").is_file());
    let key = shipping.key().public();
    let catalog = Catalog::read(data);
    let prep = shipping.prepare(&catalog, &names()).unwrap();

    // Le manifeste : les seuls fichiers du joueur, jamais un script serveur, même pris par `files { '*.lua' }`.
    let paths: Vec<String> =
        prep.content.resources.iter().flat_map(|r| r.files.iter().map(move |f| format!("{}/{}", r.name, f.path))).collect();
    assert_eq!(
        paths,
        [
            "sp-lib/fxmanifest.lua",
            "sp-lib/partage.lua",
            "sp-a/fxmanifest.lua",
            "sp-a/shared/config.lua",
            "sp-a/client/cl_main.lua",
            "sp-a/data/prix.json",
            "sp-a/html/app.js",
            "sp-a/html/index.html",
        ]
    );
    for kept in ["sv_racine.lua", "dt_racine.lua"] {
        assert!(prep.report.notes.iter().any(|r| r.contains(kept) && r.contains("is a server script")), "{kept} : {:?}", prep.report.notes);
    }
    assert_eq!(prep.object(&Hash::of(b"n'importe quoi")), None, "rien hors du manifeste ne se sert");

    // Première connexion : tout se télécharge.
    let reserve = Reserve::open(j.path(), Limits::default());
    let (downloaded, source) = connection(&reserve, &prep, &key);
    assert_eq!(downloaded, prep.report.objects_bytes);
    let (lines, pages) = make_run(data, source);
    for expected in [
        "[sp-lib/server] lib serveur",
        "[sp-a/server] serveur\tsp-a\tserveur",
        "[sp-a/server] racine",
        "[sp-a] client\tsp-a\tclient",
        "[sp-a] {\"pain\":2}",
        "[sp-a] nil\tnil",
    ] {
        assert!(lines.iter().any(|l| l == expected), "{expected} manque : {lines:#?}");
    }
    assert!(!lines.iter().any(|l| SERVER_SECRETS.iter().any(|s| l.contains(s))), "{lines:#?}");
    // La ressource sans page prête ses fichiers ; celle qui en a une s'ouvre sur la mémoire, ses fichiers se lisent par elle.
    let [PageCall::Lend(_), PageCall::Open(page), ..] = &pages[..] else { panic!("{pages:?}") };
    assert!(page.source.in_memory());
    assert_eq!(page.read("html/app.js").as_deref(), Some(&b"console.log('page')\n"[..]));

    // Rien en clair sur le disque du joueur : ni le code serveur (jamais venu), ni rien de lisible du reste.
    let guard = files_of(j.path());
    assert_eq!(guard.len(), 8);
    for (p, content) in &guard {
        for mark in SERVER_SECRETS.iter().chain(&READABLE) {
            assert!(!content.windows(mark.len()).any(|w| w == mark.as_bytes()), "{mark} en clair dans {}", p.display());
        }
    }

    // Deuxième connexion, même après un redémarrage du serveur : 0 octet, rien de relu ni de refait.
    let shipping = Shipping::open(data, settings.clone()).unwrap();
    assert!(!shipping.key().created());
    assert_eq!(shipping.key().public(), key, "la même identité");
    let prep2 = shipping.prepare(&Catalog::read(data), &names()).unwrap();
    assert_eq!((prep2.report.read_files, prep2.report.facts_objects), (0, 0));
    let reserve = Reserve::open(j.path(), Limits::default());
    let (downloaded, _) = connection(&reserve, &prep2, &key);
    assert_eq!(downloaded, 0);

    // Un fichier modifié : le seul renvoyé, et sa ressource passe à la version suivante.
    write(data, "resources/[jeu]/sp-a/client/cl_main.lua", &format!("{CLIENT_A}print('modifié')\n"));
    let prep3 = shipping.prepare(&Catalog::read(data), &names()).unwrap();
    assert_eq!((prep3.report.read_files, prep3.report.facts_objects), (1, 1));
    let version = |p: &Preparation, name: &str| p.content.resources.iter().find(|r| r.name == name).unwrap().version;
    assert_eq!(version(&prep3, "sp-a"), version(&prep, "sp-a") + 1);
    assert_eq!(version(&prep3, "sp-lib"), version(&prep, "sp-lib"));
    let m3 = reserve.verify(&prep3.manifest, &key).unwrap();
    let missing = reserve.missing(&m3);
    assert_eq!(missing.hashes.len(), 1);
    assert_eq!(m3.input(&missing.hashes[0]).unwrap().1.path, "client/cl_main.lua");
    // (Les autres fichiers de sp-a gardent leur objet, donc la clé de leur version : le trousseau porte les deux.)
    assert_eq!(Keyring::decode(&prep3.keys()).unwrap().count(), 3);
    let (downloaded, source) = connection(&reserve, &prep3, &key);
    assert_eq!(downloaded, missing.bytes);
    let (lines, _) = make_run(data, source);
    assert!(lines.iter().any(|l| l == "[sp-a] modifié"), "{lines:#?}");
    // Le ménage de la réserve : l'ancien objet de cl_main.lua part, le reste suffit au manifeste.
    assert_eq!(reserve.cleanup(&m3), 1);
    assert!(reserve.missing(&m3).hashes.is_empty());
    // Un objet qui descend encore garde son début ; celui d'un objet déjà là, ou que rien ne cite, part.
    let (coming, here) = (missing.hashes[0], *m3.hashes().find(|h| **h != missing.hashes[0]).unwrap());
    let parts = [coming, here, Hash([7; 32])].map(|h| reserve.partial(&m3, &h).unwrap());
    std::fs::remove_file(parts[0].with_extension("")).unwrap();
    parts.iter().for_each(|p| std::fs::write(p, b"le debut").unwrap());
    assert_eq!((reserve.cleanup(&m3), parts.each_ref().map(|p| p.exists())), (2, [true, false, false]));

    // Le ménage du cache : les objets que plus rien ne cite partent (l'ancien cl_main.lua).
    assert_eq!(shipping.cleanup(&prep3), 1);
    let reserve2 = Reserve::open(tempfile::tempdir().unwrap().path(), Limits::default());
    let m = reserve2.verify(&prep3.manifest, &key).unwrap();
    assert!(reserve2.missing(&m).hashes.iter().all(|e| prep3.object(e).is_some_and(|o| o.is_ok())));
}

/// Même si `other` ne le donne pas ; jamais un script serveur, et `other` doit tourner.
#[test]
fn script_other_resource_is_joint_office() {
    let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let data = d.path();
    write(data, "server.cfg", "ensure sp-lib\nensure sp-a\nensure sp-d\n");
    write(data, "resources/sp-lib/fxmanifest.lua", "fx_version 'cerulean'\nserver_script 'sv.lua'\n");
    write(data, "resources/sp-lib/outil.lua", "Outil = 'outil de la lib'\n");
    write(data, "resources/sp-lib/sv.lua", "local s = 'SECRET-LIB-SERVEUR'\n");
    write(data, "resources/sp-lib/secret.lua", "local s = 'SECRET-RACINE'\n");
    // Sp-d prend secret.lua chez sp-lib comme script serveur : il ne doit jamais sortir, même demandé par sp-a.
    write(data, "resources/sp-d/fxmanifest.lua", "fx_version 'cerulean'\nserver_script '@sp-lib/secret.lua'\n");
    write(
        data,
        "resources/sp-a/fxmanifest.lua",
        "fx_version 'cerulean'\n\
         client_scripts { '@sp-lib/outil.lua', '@sp-lib/sv.lua', '@sp-lib/secret.lua', '@sp-c/x.lua', 'cl.lua' }\n",
    );
    write(data, "resources/sp-a/cl.lua", "print('client', Outil)\n");
    write(data, "resources/sp-c/fxmanifest.lua", "fx_version 'cerulean'\nclient_script 'x.lua'\n");
    write(data, "resources/sp-c/x.lua", "print('sp-c')\n");
    let shipping = Shipping::open(data, SendSettings::default()).unwrap();
    let names = ["sp-lib".to_owned(), "sp-a".to_owned(), "sp-d".to_owned()];
    let prep = shipping.prepare(&Catalog::read(data), &names).unwrap();
    let paths: Vec<String> =
        prep.content.resources.iter().flat_map(|r| r.files.iter().map(move |f| format!("{}/{}", r.name, f.path))).collect();
    assert_eq!(paths, ["sp-lib/fxmanifest.lua", "sp-lib/outil.lua", "sp-a/fxmanifest.lua", "sp-a/cl.lua", "sp-d/fxmanifest.lua"]);
    let notes = prep.report.notes.join("\n");
    for expected in [
        "'@sp-lib/outil.lua' added to the files of sp-lib",
        "'@sp-lib/sv.lua' is a server script: never sent",
        "'@sp-lib/secret.lua' is a server script: never sent",
        "'@sp-c/x.lua' does not reach the players: sp-c must be running",
    ] {
        assert!(notes.contains(expected), "« {expected} » attendue :\n{notes}");
    }
    // Le joueur fait tourner le script joint, lu parmi les fichiers reçus de sp-lib.
    let reserve = Reserve::open(j.path(), Limits::default());
    let (_, source) = connection(&reserve, &prep, &shipping.key().public());
    let (lines, _) = make_run(data, source);
    assert!(lines.iter().any(|l| l == "[sp-a] client\toutil de la lib"), "{lines:#?}");
    // Aucun objet préparé ne porte le code d'un script serveur.
    let keyring = Keyring::decode(&prep.keys()).unwrap();
    for (p, o) in files_of(&data.join("cache/send/objects")) {
        let plain = object::open(&o, &keyring, 1 << 20).unwrap();
        for s in SERVER_SECRETS {
            assert!(!plain.windows(s.len()).any(|w| w == s.as_bytes()), "{s} dans {}", p.display());
        }
    }
}

#[test]
fn cache_erased_done_nothing_redownload() {
    let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let data = d.path();
    test_server(data);
    let shipping = Shipping::open(data, SendSettings::default()).unwrap();
    let key = shipping.key().public();
    let prep = shipping.prepare(&Catalog::read(data), &names()).unwrap();
    let reserve = Reserve::open(j.path(), Limits::default());
    connection(&reserve, &prep, &key);
    // Les objets du cache effacés (l'index reste) : refaits sous les mêmes clés, ils sont les mêmes.
    std::fs::remove_dir_all(data.join("cache/send/objects")).unwrap();
    let prep2 = shipping.prepare(&Catalog::read(data), &names()).unwrap();
    assert_eq!(prep2.report.facts_objects, 8);
    let m = reserve.verify(&prep2.manifest, &key).unwrap();
    assert_eq!(reserve.missing(&m), Missing::default());
}

/// Un objet inchangé n'est pas relu ; un objet abîmé entre-temps est relu, trouvé abîmé, redemandé et reçu.
#[test]
fn reserve_rereads_this_at_change() {
    let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let data = d.path();
    test_server(data);
    let shipping = Shipping::open(data, SendSettings::default()).unwrap();
    let key = shipping.key().public();
    let prep = shipping.prepare(&Catalog::read(data), &names()).unwrap();
    let reserve = Reserve::open(j.path(), Limits::default());
    connection(&reserve, &prep, &key);
    let m = reserve.verify(&prep.manifest, &key).unwrap();
    assert_eq!(reserve.missing(&m), Missing::default());
    // (La date d'un fichier suit l'horloge du système, au pas de quelques millisecondes.)
    std::thread::sleep(std::time::Duration::from_millis(50));
    let target = files_of(j.path()).into_iter().next().unwrap().0;
    let mut damaged = std::fs::read(&target).unwrap();
    let last = damaged.len() - 1;
    damaged[last] ^= 1;
    std::fs::write(&target, damaged).unwrap();
    let missing = reserve.missing(&m);
    assert_eq!(missing.hashes.len(), 1);
    for e in &missing.hashes {
        reserve.receive(&m, e, &prep.object(e).unwrap().unwrap()).unwrap();
    }
    assert_eq!(reserve.missing(&m), Missing::default());
}

#[test]
fn from_identical_files_make_single_object() {
    // Deux fils qui écrivent le même objet n'ont pas le même nom provisoire.
    let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let data = d.path();
    let mut manifest = String::from("fx_version 'cerulean'\nfiles { 'images/*.png' }\n");
    manifest.push_str("client_script 'cl.lua'\n");
    write(data, "resources/sp-images/fxmanifest.lua", &manifest);
    write(data, "resources/sp-images/cl.lua", "print('images')\n");
    for i in 0..12 {
        write(data, &format!("resources/sp-images/images/{i:02}.png"), "la même image");
    }
    let settings = SendSettings { threads: 4, ..SendSettings::default() };
    let shipping = Shipping::open(data, settings).unwrap();
    let prep = shipping.prepare(&Catalog::read(data), &["sp-images".to_owned()]).unwrap();
    assert_eq!(prep.content.resources[0].files.len(), 14);
    assert_eq!(files_of(&data.join("cache/send/objects")).len(), 3, "le manifeste, le script, une image");
    let reserve = Reserve::open(j.path(), Limits::default());
    let (_, source) = connection(&reserve, &prep, &shipping.key().public());
    assert_eq!(files_of(j.path()).len(), 3);
    use macca_resources::source::Files;
    for i in 0..12 {
        assert_eq!(source.read("sp-images", &format!("images/{i:02}.png")).unwrap().as_deref(), Some(&b"la m\xc3\xaame image"[..]));
    }
}

#[test]
fn lightening_key_at_scripts_lua() {
    let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let data = d.path();
    write(data, "resources/sp-b/fxmanifest.lua", "fx_version 'cerulean'\nclient_scripts { 'cl.lua', 'cl.js' }\n");
    write(data, "resources/sp-b/cl.lua", "-- un commentaire\n    print(1) -- un autre\n");
    write(data, "resources/sp-b/cl.js", "let i = 2; i--; i--\nconsole.log(i)\n");
    let settings = SendSettings { lighten: true, ..SendSettings::default() };
    let shipping = Shipping::open(data, settings).unwrap();
    let prep = shipping.prepare(&Catalog::read(data), &["sp-b".to_owned()]).unwrap();
    let reserve = Reserve::open(j.path(), Limits::default());
    let (_, source) = connection(&reserve, &prep, &shipping.key().public());
    use macca_resources::source::Files;
    assert_eq!(source.read("sp-b", "cl.lua").unwrap().as_deref(), Some(&b"\nprint(1)\n"[..]));
    assert_eq!(source.read("sp-b", "cl.js").unwrap().as_deref(), Some(&b"let i = 2; i--; i--\nconsole.log(i)\n"[..]));
    // Le manifeste lui-même n'est jamais allégé.
    let manifest = source.read("sp-b", "fxmanifest.lua").unwrap().unwrap();
    assert!(manifest.starts_with(b"fx_version 'cerulean'\n"));
}

#[test]
fn this_is_refuse() {
    let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let data = d.path();
    test_server(data);
    let shipping = Shipping::open(data, SendSettings::default()).unwrap();
    let key = shipping.key().public();
    let prep = shipping.prepare(&Catalog::read(data), &names()).unwrap();
    let reserve = Reserve::open(j.path(), Limits::default());
    let m = reserve.verify(&prep.manifest, &key).unwrap();
    let (r, e) = m.input(&m.resources[1].files[1].hash).map(|(r, e)| (r.clone(), e.clone())).unwrap();
    assert_eq!((r.name.as_str(), e.path.as_str()), ("sp-a", "shared/config.lua"));
    let right = prep.object(&e.hash).unwrap().unwrap();

    // Un objet altéré en route : refusé, et rien n'est gardé.
    let mut altered = right.clone();
    let last = altered.len() - 1;
    altered[last] ^= 1;
    assert_eq!(reserve.receive(&m, &e.hash, &altered), Err(Refusal::FakeHash));
    assert!(files_of(j.path()).is_empty());
    // Un objet qui n'est pas au manifeste, un objet d'une autre taille.
    assert_eq!(reserve.receive(&m, &Hash::of(&altered), &altered), Err(Refusal::OutsideManifest));
    assert!(matches!(reserve.receive(&m, &e.hash, &right[..right.len() - 1]), Err(Refusal::InconsistentObject(_))));

    // Une signature fausse : un octet changé, ou un autre serveur que celui attendu.
    let mut wrong = prep.manifest.to_vec();
    wrong[60] ^= 1;
    assert_eq!(reserve.verify(&wrong, &key).unwrap_err(), Refusal::SignatureFake);
    let other = ServerKey::from_seed(&[1; 32]);
    assert_eq!(reserve.verify(&prep.manifest, &other.public()).unwrap_err(), Refusal::SignatureFake);

    // Une entrée sans empreinte : refusée, même bien signée par le serveur.
    let mut without = prep.content.clone();
    without.resources[1].files[2].hash = Hash([0; 32]);
    let bytes = without.signer(shipping.key()).unwrap();
    assert_eq!(
        reserve.verify(&bytes, &key).unwrap_err(),
        Refusal::WithoutHash { resource: "sp-a".into(), path: "client/cl_main.lua".into() }
    );

    // Un manifeste trop gros pour la réserve : refusé avant de rien télécharger.
    let petite = Reserve::open(j.path(), Limits { resource: 100, ..Limits::default() });
    assert!(matches!(petite.verify(&prep.manifest, &key), Err(Refusal::BigTooMany(_))));

    // Et le serveur l'aurait dit à sa console, pour chacune de ces limites : sinon personne n'entre, et personne ne sait pourquoi.
    for (limits, expected) in [
        (Limits { resource: 100, ..Limits::default() }, "bytes, more than a player accepts for a resource (100)"),
        (Limits { files: 3, ..Limits::default() }, "sp-a: 6 files, more than a player accepts for a resource (3)"),
        (Limits { resources: 1, ..Limits::default() }, "2 resources, more than a player accepts for a server (1)"),
        (Limits { server: 100, ..Limits::default() }, "more than a player accepts for a server (100 bytes)"),
    ] {
        let said = Shipping::open(data, SendSettings::default()).unwrap().limited(limits.clone()).prepare(&Catalog::read(data), &names()).unwrap();
        assert!(matches!(Reserve::open(j.path(), limits).verify(&said.manifest, &key), Err(Refusal::BigTooMany(_))), "{expected}");
        assert!(said.report.notes.iter().any(|n| n.contains(expected) && n.contains("Nobody can join")), "« {expected} » attendue : {:?}", said.report.notes);
    }

    // Sans clé, rien ne se lit, et aucune ressource ne se montre ; des clés qui se disent complètes et ne le sont pas sont refusées.
    let locked = reserve.source(m.clone(), Keyring::default());
    assert!(!locked.is_open() && locked.resources().is_empty() && locked.paths("sp-a").is_empty());
    let mut nothing = vec![1];
    nothing.extend_from_slice(&Keyring::default().encode());
    assert_eq!(locked.unlock(&nothing), Err(Refusal::MissingKey.to_string()));
    assert!(locked.unlock(&[]).is_err() && locked.unlock(&[2, 0, 0]).is_err());

    // Un objet abîmé sur le disque du joueur après réception : la lecture le refuse, le script ne tourne pas.
    for e in reserve.missing(&m).hashes {
        reserve.receive(&m, &e, &prep.object(&e).unwrap().unwrap()).unwrap();
    }
    let source = reserve.source(m.clone(), Keyring::decode(&prep.keys()).unwrap());
    let target = files_of(j.path()).into_iter().find(|(p, _)| p.ends_with(e.hash.hex())).unwrap().0;
    let mut damaged = std::fs::read(&target).unwrap();
    damaged[70] ^= 1;
    std::fs::write(&target, damaged).unwrap();
    use macca_resources::source::Files;
    let error = source.read("sp-a", "Shared/Config.lua").unwrap_err();
    assert!(error.contains("altered object"), "{error}");
    assert!(source.read("sp-a", "data/prix.json").unwrap().is_some());
    assert!(source.read("sp-a", "server/sv_main.lua").unwrap().is_none());
}

/// Les faux véhicules et les fausses images de Macca, les mêmes que dans ses propres essais.
#[path = "../../../../crates/macca-resources/src/tests/fake_files.rs"]
mod fake_files;

/// Un faux fichier du jeu, complet : sa version, puis ses deux tailles.
fn game_file(version: u8, system: u32, graphics: u32, with: u8) -> Vec<u8> {
    let mut f = b"RSC8".to_vec();
    f.extend([version, 0x1f, 0, 0]);
    f.extend((system | u32::from(version) >> 4).to_le_bytes());
    f.extend((graphics | u32::from(version) & 15).to_le_bytes());
    f.resize(16 + (system + graphics) as usize, with);
    f
}

/// Un fichier plus lourd que presque tous ceux du jeu part quand même, et le serveur le dit à chaque lancement.
#[test]
fn a_heavy_file_is_sent_and_said() {
    let d = tempfile::tempdir().unwrap();
    test_server(d.path());
    let folder = d.path().join("resources/[jeu]/sp-a/stream");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("tour.zdr"), game_file(0xb1, 17 << 20, 160, 3)).unwrap();
    std::fs::write(folder.join("coffre.zdr"), game_file(0xb1, 4096, 160, 7)).unwrap();
    let (catalog, shipping) = (Catalog::read(d.path()), Shipping::open(d.path(), SendSettings::default()).unwrap());
    for _ in 0..2 {
        let prep = shipping.prepare(&catalog, &["sp-a".to_owned()]).unwrap();
        let said = prep.report.notes.iter().filter(|n| n.contains("16 MB")).collect::<Vec<_>>();
        assert!(said.len() == 1 && said[0].starts_with("sp-a/stream/tour.zdr: 17 MB"), "{said:?}");
        assert_eq!(prep.content.resources[0].files.iter().filter(|f| f.kind == Kind::Stream).count(), 2);
    }
}

/// Un véhicule plus détaillé que tous ceux du jeu, une image plus grande que toutes les leurs : une ligne par fichier, à chaque lancement, et ils partent. Le réglage déplace le repère, ou se tait.
#[test]
fn a_vehicle_heavier_than_the_games_is_sent_and_said() {
    use fake_files::{pictures, vehicle};
    let d = tempfile::tempdir().unwrap();
    test_server(d.path());
    let folder = d.path().join("resources/[jeu]/sp-a/stream");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("bolide_hi.zft"), vehicle("bolide_hi", &[&[200_000, 100_000]])).unwrap();
    std::fs::write(folder.join("sage_hi.zft"), vehicle("sage_hi", &[&[200_000, 50_000]])).unwrap();
    std::fs::write(folder.join("peinture.ztd"), pictures(&[(4_096, 512), (256, 256)])).unwrap();
    let catalog = Catalog::read(d.path());
    let said = |percent: u32| {
        let prep = Shipping::open(d.path(), SendSettings { warn_percent: percent, ..SendSettings::default() }).unwrap().prepare(&catalog, &["sp-a".to_owned()]).unwrap();
        assert_eq!(prep.content.resources[0].files.iter().filter(|f| f.kind == Kind::Stream).count(), 3, "tout part");
        prep.report.notes.into_iter().filter(|n| n.starts_with("sp-a/stream/")).collect::<Vec<_>>()
    };
    // Celui qui dépasse le plus d'abord : une image deux fois trop grande, puis huit pour cent de triangles de trop.
    let both = ["sp-a/stream/peinture.ztd: an image 4096 pixels wide, when the largest on a vehicle of the game is 2048. Sent as it is", "sp-a/stream/bolide_hi.zft: 300000 triangles at detail level 1, when the heaviest vehicle of the game has 277474. Sent as it is"];
    assert_eq!(said(100), both);
    assert_eq!(said(100), both, "au second lancement, sans relire les fichiers");
    // Un index d'avant ne dit pas ce que pèse un fichier : le serveur le relit.
    let index = d.path().join("cache/send/index.txt");
    let text = std::fs::read_to_string(&index).unwrap();
    assert!(text.lines().any(|l| l.starts_with("L\t")));
    std::fs::write(&index, text.lines().filter(|l| !l.starts_with("L\t")).map(|l| format!("{l}\n")).collect::<String>()).unwrap();
    assert_eq!(said(100), both);
    assert_eq!(said(200), Vec::<String>::new());
    assert_eq!(said(90).len(), 3);
    assert_eq!(said(0), Vec::<String>::new());
}

/// Un modèle dont un morceau risque de ne pas se dessiner part, et la console le nomme, à chaque lancement.
#[test]
fn a_model_that_may_not_show_is_sent_and_said() {
    use fake_files::{vehicle, vehicle_that_hides};
    let d = tempfile::tempdir().unwrap();
    test_server(d.path());
    let folder = d.path().join("resources/[jeu]/sp-a/stream");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("Terrasse_hi.zft"), vehicle_that_hides("terrasse_hi")).unwrap();
    std::fs::write(folder.join("banc_hi.zft"), vehicle("banc_hi", &[&[7]])).unwrap();
    for _ in 0..2 {
        let prep = Shipping::open(d.path(), SendSettings::default()).unwrap().prepare(&Catalog::read(d.path()), &["sp-a".to_owned()]).unwrap();
        let said: Vec<&String> = prep.report.notes.iter().filter(|n| n.contains("may not show")).collect();
        assert!(said.len() == 1 && said[0].starts_with("sp-a: 1 model(s) may not show in full: terrasse_hi.zft."), "{said:?}");
        assert_eq!(prep.content.resources[0].files.iter().filter(|f| f.kind == Kind::Stream).count(), 2);
    }
}

/// Une ressource pleine de fichiers trop lourds : les dix plus lourds par leur nom, les autres comptés.
#[test]
fn many_heavy_files_are_ten_lines_and_a_count() {
    use fake_files::vehicle;
    let d = tempfile::tempdir().unwrap();
    test_server(d.path());
    let folder = d.path().join("resources/[jeu]/sp-a/stream");
    std::fs::create_dir_all(&folder).unwrap();
    for k in 0..25 {
        std::fs::write(folder.join(format!("v{k:02}_hi.zft")), vehicle(&format!("v{k:02}_hi"), &[&[300_000 + 10_000 * k]])).unwrap();
    }
    let prep = Shipping::open(d.path(), SendSettings::default()).unwrap().prepare(&Catalog::read(d.path()), &["sp-a".to_owned()]).unwrap();
    let said: Vec<&String> = prep.report.notes.iter().filter(|n| n.starts_with("sp-a/stream/") || n.contains("more files heavier")).collect();
    assert_eq!(said.len(), 11, "{said:?}");
    assert!(said[0].starts_with("sp-a/stream/v24_hi.zft: 540000 triangles") && said[9].starts_with("sp-a/stream/v15_hi.zft"), "{said:?}");
    assert_eq!(said[10], "sp-a: and 15 more files heavier than those of the game. Sent as they are");
    assert_eq!(prep.content.resources[0].files.iter().filter(|f| f.kind == Kind::Stream).count(), 25);
}

/// Le dossier `stream/` d'une ressource arrive chez le joueur, chiffré, avec son début et sa clé ; les fichiers faux et les noms déjà pris restent au serveur et se
/// disent ; aucun script ne les voit.
#[test]
fn the_files_of_the_game_reach_the_player() {
    use macca_resources::source::Files;
    let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let data = d.path();
    test_server(data);
    let put = |path: &str, bytes: &[u8]| {
        let p = data.join("resources").join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, bytes).unwrap();
        dated(&p, SystemTime::now() - Duration::from_secs(60));
    };
    let chest = game_file(0xb1, 4096, 160, 7);
    put("[jeu]/sp-a/stream/objets/Coffre.zdr", &chest);
    put("[jeu]/sp-a/stream/coffre.ztyp", &game_file(0x11, 160, 0, 8));
    put("[jeu]/sp-a/stream/lisez-moi.txt", b"Un mot de l'auteur, pas un fichier du jeu.");
    put("[jeu]/sp-a/stream/ancien.ydr", b"RSC7\x02\0\0\0 un fichier de l'ancien jeu");
    put("[jeu]/sp-a/stream/.brouillon.zdr", &chest);
    put("[core]/sp-lib/stream/coffre.zdr", &game_file(0xb1, 4096, 160, 9));
    write(data, "resources/[jeu]/sp-a/fxmanifest.lua", "fx_version 'cerulean'\nclient_scripts { 'client/*.lua' }\nfiles { '**/*' }\nserver_scripts { 'server/*.lua', '*.lua' }\n");
    write(data, "resources/[jeu]/sp-a/client/cl_main.lua", "print(LoadResourceFile(GetCurrentResourceName(), 'stream/objets/Coffre.zdr'))\n");
    let catalog = Catalog::read(data);
    let shipping = Shipping::open(data, SendSettings::default()).unwrap();
    let prep = shipping.prepare(&catalog, &names()).unwrap();
    let said = prep.report.notes.join("\n");
    for (file, why) in [("sp-a/stream/lisez-moi.txt", "not a file of the game"), ("sp-a/stream/ancien.ydr", "the previous game"), ("sp-a/stream/objets/Coffre.zdr", "already takes this name from sp-lib/stream/coffre.zdr")] {
        assert!(said.lines().any(|l| l.starts_with(file) && l.contains(why)), "{file} : {said}");
    }
    assert!(!said.contains("brouillon"), "{said}");

    // sp-lib a pris le nom le premier ; sans elle, celui de sp-a part.
    let alone = shipping.prepare(&catalog, &["sp-a".to_owned()]).unwrap();
    let reserve = Reserve::open(j.path(), Limits::default());
    connection(&reserve, &alone, &shipping.key().public());
    // Refusé à l'entrée, il a la liste et du chiffré : ni une clé, ni de quoi savoir où un modèle est rangé. Tout s'ouvre avec l'accueil.
    let source = Arc::new(reserve.source(reserve.verify(&alone.manifest, &shipping.key().public()).unwrap(), Keyring::decode(&alone.door_keys()).unwrap()));
    assert_eq!((source.stream("sp-a"), source.resources()), (vec![], vec![]));
    assert!(alone.keys_in_pieces().iter().map(|piece| source.unlock(piece)).eq([Ok(true)]));
    let mut files = source.stream("sp-a");
    files.sort_by(|a, b| a.path.cmp(&b.path));
    assert_eq!(files.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), ["stream/coffre.ztyp", "stream/objets/Coffre.zdr"]);
    let f = &files[1];
    assert_eq!((&f.head[..], f.size), (&chest[..16], chest.len() as u64));
    let kept = std::fs::read(&f.object).unwrap();
    assert!(!kept.windows(4).any(|w| w == b"RSC8"), "rien en clair sur le disque du joueur");
    assert_eq!(macca_sealed::open(&kept, &f.key, 1 << 20).unwrap(), chest);
    assert!(source.paths("sp-a").iter().all(|p| !p.starts_with("stream/")), "{:?}", source.paths("sp-a"));
    assert!(source.read("sp-a", "stream/objets/Coffre.zdr").unwrap().is_none(), "les scripts ne les lisent pas");
    let (lines, _) = make_run(data, source);
    assert!(lines.iter().any(|l| l.contains("[sp-a] nil")), "{lines:?}");

    // Relancé, un fichier inchangé garde son objet et son début sans être relu ; un fichier changé en a un autre.
    let again = Shipping::open(data, SendSettings::default()).unwrap().prepare(&catalog, &["sp-a".to_owned()]).unwrap();
    assert_eq!(again.content.resources, alone.content.resources);
    assert!(again.report.facts_objects == 0 && again.report.read_files <= 2, "seuls les deux fichiers refusés se relisent : {:?}", again.report);
    put("[jeu]/sp-a/stream/objets/Coffre.zdr", &game_file(0xb1, 4096, 176, 7));
    let changed = shipping.prepare(&catalog, &["sp-a".to_owned()]).unwrap();
    assert_eq!(changed.content.resources[0].version, alone.content.resources[0].version + 1);

    // L'index d'un serveur d'avant la 0.6.2, où `files { }` donnait ces fichiers aux scripts, ne dit pas leur début : leur clé change, ils sont refaits.
    let index = data.join("cache/send/index.txt");
    let text = std::fs::read_to_string(&index).unwrap();
    std::fs::write(&index, text.lines().filter(|l| !l.starts_with("H\t")).map(|l| format!("{l}\n")).collect::<String>()).unwrap();
    let after = Shipping::open(data, SendSettings::default()).unwrap().prepare(&catalog, &["sp-a".to_owned()]).unwrap();
    assert_eq!((after.report.facts_objects, after.content.resources[0].version), (2, changed.content.resources[0].version + 1));
}

/// Les listes d'objets du jeu à déplacer ou à cacher arrivent chez le joueur avec le reste du dossier `stream/`. Une seule fausse, et aucune de sa ressource ne part ; un autre `.json` y est refusé,
/// comme tout ce qui n'est pas pour le jeu.
#[test]
fn the_lists_of_a_map_reach_the_player() {
    use macca_resources::source::Files;
    let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let data = d.path();
    test_server(data);
    let put = |path: &str, text: &str| write(data, &format!("resources/{path}"), text);
    let list = |map: u64, rank: u32| format!(r#"{{"format": 1, "name": "Rue", "maps": {{"{map:016x}": {{"objects": 9, "changes": [{{"object": "00000000000000aa", "rank": {rank}, "was": [1, 2, 3], "hide": true}}]}}}}}}"#);
    put("[jeu]/sp-a/fxmanifest.lua", "fx_version 'cerulean'\nclient_scripts { 'client/*.lua' }\nfiles { 'stream/*', 'data/*' }\n");
    put("[jeu]/sp-a/stream/rue.json", &list(0x11, 2));
    put("[jeu]/sp-a/stream/centre/place.json", &list(0x11, 3));
    put("[jeu]/sp-a/stream/prix.json", r#"{"format": "euros", "pain": 1}"#);
    let (catalog, shipping) = (Catalog::read(data), Shipping::open(data, SendSettings::default()).unwrap());
    let sent = |prep: &Preparation| -> Vec<String> { prep.content.resources.iter().flat_map(|r| r.files.iter().map(|f| f.path.clone())).filter(|p| p.starts_with("stream/")).collect() };
    let prep = shipping.prepare(&catalog, &["sp-a".to_owned()]).unwrap();
    assert_eq!(sent(&prep), ["stream/centre/place.json", "stream/rue.json"], "{:?}", prep.report.notes);
    assert!(prep.report.notes.iter().any(|n| n.starts_with("sp-a/stream/prix.json") && n.contains("not a file of the game")), "{:?}", prep.report.notes);
    let reserve = Reserve::open(j.path(), Limits::default());
    connection(&reserve, &prep, &shipping.key().public());
    let source = reserve.source(reserve.verify(&prep.manifest, &shipping.key().public()).unwrap(), Keyring::decode(&prep.door_keys()).unwrap());
    for piece in prep.keys_in_pieces() {
        source.unlock(&piece).unwrap();
    }
    let files = source.stream("sp-a");
    let street = files.iter().find(|f| f.path == "stream/rue.json").unwrap();
    assert_eq!(macca_sealed::open(&std::fs::read(&street.object).unwrap(), &street.key, 1 << 20).unwrap(), list(0x11, 2).as_bytes());

    // Deux ressources pour le même objet : comme chez le joueur, la première par son nom le garde, quel que soit l'ordre des démarrages, et la console le dit.
    put("[core]/sp-lib/stream/rue.json", &list(0x11, 2));
    let both = shipping.prepare(&catalog, &["sp-lib".to_owned(), "sp-a".to_owned()]).unwrap();
    assert!(both.report.notes.iter().any(|n| n.starts_with("sp-lib: 1 objects") && n.contains("sp-a")), "{:?}", both.report.notes);
    assert_eq!(sent(&both).len(), 3, "deux listes du même nom ne se gênent pas");

    // Le même objet dans deux fichiers d'une ressource, puis une ligne fausse : rien d'elle ne part.
    for (text, why) in [(list(0x11, 2), "already in another file"), (list(0x22, 30), "changes[0].rank")] {
        put("[jeu]/sp-a/stream/centre/place.json", &text);
        let prep = shipping.prepare(&catalog, &["sp-a".to_owned()]).unwrap();
        assert_eq!(sent(&prep), Vec::<String>::new());
        assert!(prep.report.notes.iter().any(|n| n.contains("none of its lists is sent") && n.contains(why)), "{:?}", prep.report.notes);
    }

    // Plus que ce qu'un joueur accepte : celles de la seconde ne partent pas, son reste si, et la console dit pourquoi.
    let crowd = |first: usize| {
        let maps: Vec<String> = (first..first + 80).map(|map| format!(r#""{map:016x}": {{"objects": 2000, "changes": [{}]}}"#, (0..2000).map(|rank| format!(r#"{{"object":"00000000000000aa","rank":{rank},"was":[1,2,3],"hide":true}}"#)).collect::<Vec<_>>().join(","))).collect();
        maps
    };
    for (name, first) in [("[core]/sp-lib", 0x1000), ("[jeu]/sp-a", 0x9000)] {
        // Quatre mégaoctets au plus par fichier.
        for (k, maps) in crowd(first).chunks(20).enumerate() {
            put(&format!("{name}/stream/foule-{k}.json"), &format!(r#"{{"format":1,"maps":{{{}}}}}"#, maps.join(",")));
        }
    }
    put("[jeu]/sp-a/stream/centre/place.json", &list(0x11, 3));
    let many = shipping.prepare(&catalog, &["sp-lib".to_owned(), "sp-a".to_owned()]).unwrap();
    assert!(many.report.notes.iter().any(|n| n.starts_with("sp-lib:") && n.contains("262144")), "{:?}", many.report.notes);
    // `data/prix.json` part aussi, mais ce n'est pas une liste.
    let from = |name: &str| many.content.resources.iter().find(|r| r.name == name).map(|r| r.files.iter().filter(|f| f.path.starts_with("stream/")).count());
    assert_eq!((from("sp-a"), from("sp-lib")), (Some(6), Some(0)), "{:?}", sent(&many));
}

/// Les véhicules ajoutés : la liste part avec le reste du dossier `stream/`. Une faute, ou un nom déjà pris par une autre ressource, et rien de sa ressource ne part ; ses cartes, si.
#[test]
fn the_lists_of_vehicles_reach_the_player() {
    let d = tempfile::tempdir().unwrap();
    let data = d.path();
    test_server(data);
    let put = |path: &str, text: &str| write(data, &format!("resources/{path}"), text);
    let garage = |name: &str| format!(r##"{{"format": 1, "vehicles": {{"{name}": {{"like": "cometretro", "paint": "#ff2878"}}}}}}"##);
    put("[jeu]/sp-a/fxmanifest.lua", "fx_version 'cerulean'\nclient_scripts { 'client/*.lua' }\n");
    put("[jeu]/sp-a/stream/vehicles.json", &garage("comet_rose"));
    put("[jeu]/sp-a/stream/rue.json", r#"{"format": 1, "maps": {}}"#);
    let (catalog, shipping) = (Catalog::read(data), Shipping::open(data, SendSettings::default()).unwrap());
    let sent = |prep: &Preparation| -> Vec<String> { prep.content.resources.iter().flat_map(|r| r.files.iter().map(|f| format!("{}/{}", r.name, f.path))).filter(|p| p.contains("/stream/")).collect() };
    let one = ["sp-a".to_owned()];
    assert_eq!(sent(&shipping.prepare(&catalog, &one).unwrap()), ["sp-a/stream/rue.json", "sp-a/stream/vehicles.json"]);
    put("[jeu]/sp-a/stream/vehicles.json", &garage("cometretro"));
    let wrong = shipping.prepare(&catalog, &one).unwrap();
    assert_eq!(sent(&wrong), ["sp-a/stream/rue.json"]);
    assert!(wrong.report.notes.iter().any(|n| n.starts_with("sp-a/stream/vehicles.json") && n.contains("never replaced")), "{:?}", wrong.report.notes);
    put("[jeu]/sp-a/stream/vehicles.json", &garage("comet_rose"));
    put("[core]/sp-lib/stream/vehicles.json", &garage("comet_rose"));
    let both = shipping.prepare(&catalog, &["sp-lib".to_owned(), "sp-a".to_owned()]).unwrap();
    assert_eq!(sent(&both), ["sp-a/stream/rue.json", "sp-a/stream/vehicles.json"]);
    assert!(both.report.notes.iter().any(|n| n.starts_with("sp-lib") && n.contains("comet_rose") && n.contains("sp-a")), "{:?}", both.report.notes);
    // Une faute de frappe se dit au serveur, par le nom fautif ; la liste part, ses autres véhicules valent.
    put("[jeu]/sp-a/stream/vehicles.json", &garage("comet_rose").replace("cometretro", "cometretr"));
    let typo = shipping.prepare(&catalog, &one).unwrap();
    assert_eq!(sent(&typo), ["sp-a/stream/rue.json", "sp-a/stream/vehicles.json"]);
    assert_eq!(typo.report.notes.iter().filter(|n| n.contains("comet_rose names cometretr, which is not")).count(), 1, "{:?}", typo.report.notes);
}

/// Les vêtements ajoutés, de la même façon.
#[test]
fn the_lists_of_clothes_reach_the_player() {
    let d = tempfile::tempdir().unwrap();
    let data = d.path();
    test_server(data);
    let put = |path: &str, text: &str| write(data, &format!("resources/{path}"), text);
    let closet = |name: &str, like: &str| format!(r#"{{"format": 1, "clothes": {{"{name}": {{"like": "{like}", "tints": [30, 0, 255]}}}}}}"#);
    put("[jeu]/sp-a/fxmanifest.lua", "fx_version 'cerulean'\nclient_scripts { 'client/*.lua' }\n");
    put("[jeu]/sp-a/stream/clothes.json", &closet("mon_tee", "b0aaf489"));
    let (catalog, shipping) = (Catalog::read(data), Shipping::open(data, SendSettings::default()).unwrap());
    let sent = |prep: &Preparation| -> Vec<String> { prep.content.resources.iter().flat_map(|r| r.files.iter().map(|f| format!("{}/{}", r.name, f.path))).filter(|p| p.contains("/stream/")).collect() };
    let one = ["sp-a".to_owned()];
    assert_eq!(sent(&shipping.prepare(&catalog, &one).unwrap()), ["sp-a/stream/clothes.json"]);
    put("[jeu]/sp-a/stream/clothes.json", &closet("mon_tee", "tshirt"));
    let wrong = shipping.prepare(&catalog, &one).unwrap();
    assert!(sent(&wrong).is_empty() && wrong.report.notes.iter().any(|n| n.starts_with("sp-a/stream/clothes.json") && n.contains("clothes.mon_tee.like")), "{:?}", wrong.report.notes);
    put("[jeu]/sp-a/stream/clothes.json", &closet("mon_tee", "b0aaf489"));
    put("[core]/sp-lib/stream/clothes.json", &closet("mon_tee", "0000000a"));
    let both = shipping.prepare(&catalog, &["sp-lib".to_owned(), "sp-a".to_owned()]).unwrap();
    assert_eq!(sent(&both), ["sp-a/stream/clothes.json"]);
    assert!(both.report.notes.iter().any(|n| n.starts_with("sp-lib") && n.contains("mon_tee") && n.contains("sp-a")), "{:?}", both.report.notes);
}

/// Les armes ajoutées, de la même façon ; celle qui vient d'une arme inconnue se dit, et la liste part.
#[test]
fn the_lists_of_weapons_reach_the_player() {
    let d = tempfile::tempdir().unwrap();
    let data = d.path();
    test_server(data);
    let put = |resource: &str, name: &str, like: &str, damage: &str| write(data, &format!("resources/{resource}/stream/weapons.json"), &format!(r#"{{"format": 1, "weapons": {{"{name}": {{"like": "{like}", "tuning": {{"damage": {damage}}}}}}}}}"#));
    write(data, "resources/[jeu]/sp-a/fxmanifest.lua", "fx_version 'cerulean'\nclient_scripts { 'client/*.lua' }\n");
    put("[jeu]/sp-a", "rose_pistol", "5875b5dc", "2");
    let (catalog, shipping) = (Catalog::read(data), Shipping::open(data, SendSettings::default()).unwrap());
    let sent = |names: &[&str]| {
        let prep = shipping.prepare(&catalog, &names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>()).unwrap();
        let files: Vec<String> = prep.content.resources.iter().filter(|r| r.files.iter().any(|f| f.path == "stream/weapons.json")).map(|r| r.name.clone()).collect();
        (files, prep.report.notes)
    };
    let (files, notes) = sent(&["sp-a"]);
    assert!(files == ["sp-a"] && !notes.iter().any(|n| n.contains("rose_pistol")), "{notes:?}");
    put("[jeu]/sp-a", "rose_pistol", "5875b5dc", "900");
    let (files, notes) = sent(&["sp-a"]);
    assert!(files.is_empty() && notes.iter().any(|n| n.starts_with("sp-a/stream/weapons.json") && n.contains("weapons.rose_pistol.tuning.damage")), "{notes:?}");
    put("[jeu]/sp-a", "rose_pistol", "weaponspec_pistol_nowhere", "2");
    let (files, notes) = sent(&["sp-a"]);
    assert!(files == ["sp-a"] && notes.iter().any(|n| n.starts_with("sp-a") && n.contains("rose_pistol")), "{notes:?}");
    // Une pièce d'une autre arme se dit, et la liste part.
    write(data, "resources/[jeu]/sp-a/stream/weapons.json", r#"{"format": 1, "weapons": {"rose_pistol": {"like": "5875b5dc", "parts": ["weaponmod_nowhere"]}}}"#);
    let (files, notes) = sent(&["sp-a"]);
    assert!(files == ["sp-a"] && notes.iter().any(|n| n.starts_with("sp-a") && n.contains("weaponmod_nowhere") && n.contains("rose_pistol")), "{notes:?}");
    put("[jeu]/sp-a", "rose_pistol", "5875b5dc", "2");
    put("[core]/sp-lib", "rose_pistol", "5875b5dc", "3");
    let (files, notes) = sent(&["sp-lib", "sp-a"]);
    assert!(files == ["sp-a"] && notes.iter().any(|n| n.starts_with("sp-lib") && n.contains("rose_pistol") && n.contains("sp-a")), "{notes:?}");
}

/// Les images qui passent devant celles du jeu : la liste part si ses dictionnaires sont là et se lisent, sinon elle seule reste, et la console dit pourquoi. Deux ressources ne changent pas la même image,
/// et toutes ensemble n'en changent pas plus que le jeu n'a de place.
#[test]
fn the_lists_of_pictures_reach_the_player() {
    use fake_files::named_pictures;
    let d = tempfile::tempdir().unwrap();
    let data = d.path();
    test_server(data);
    let list = |resource: &str, name: &str| write(data, &format!("resources/{resource}/stream/pictures.json"), &format!(r#"{{"format": 1, "pictures": ["{name}"]}}"#));
    let walls = |resource: &str, name: &str, codes: std::ops::Range<u64>| {
        let path = data.join(format!("resources/{resource}/stream/{name}"));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, named_pictures(&codes.map(|c| (c, (64, 64))).collect::<Vec<_>>())).unwrap();
    };
    write(data, "resources/[jeu]/sp-a/fxmanifest.lua", "fx_version 'cerulean'\nclient_scripts { 'client/*.lua' }\n");
    list("[jeu]/sp-a", "my_street.ztd");
    walls("[jeu]/sp-a", "walls/My_Street.ztd", 1..3);
    let (catalog, shipping) = (Catalog::read(data), Shipping::open(data, SendSettings::default()).unwrap());
    let sent = |names: &[&str]| {
        let prep = shipping.prepare(&catalog, &names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>()).unwrap();
        let mut files: Vec<String> = prep.content.resources.iter().flat_map(|r| r.files.iter().map(|f| format!("{}/{}", r.name, f.path))).filter(|p| p.contains("/stream/")).collect();
        files.sort();
        (files, prep.report.notes)
    };
    let all = ["sp-a/stream/pictures.json", "sp-a/stream/walls/My_Street.ztd"];
    let (files, notes) = sent(&["sp-a"]);
    assert!(files == all && !notes.iter().any(|n| n.contains("image du jeu") || n.contains("picture of the game")), "{files:?} {notes:?}");
    let said = |names: &[&str], left: &[&str], word: &str| {
        let (files, notes) = sent(names);
        assert!(files == left && notes.iter().any(|n| n.contains(word)), "{word} : {files:?} {notes:?}");
    };
    list("[jeu]/sp-a", "my_road.ztd");
    said(&["sp-a"], &all[1..], "my_road.ztd is not in the stream folder");
    // Une image que le jeu ne trouverait pas par son nom.
    list("[jeu]/sp-a", "my_street.ztd");
    walls("[jeu]/sp-a", "walls/My_Street.ztd", 0..2);
    said(&["sp-a"], &all[1..], "my_street.ztd has no picture the game could find by its name");
    walls("[jeu]/sp-a", "walls/My_Street.ztd", 1..3);
    list("[core]/sp-lib", "its_street.ztd");
    walls("[core]/sp-lib", "its_street.ztd", 2..4);
    let both = [all[0], all[1], "sp-lib/stream/its_street.ztd"];
    said(&["sp-lib", "sp-a"], &both, "its_street.ztd");
    // Une de trop pour la table du jeu.
    walls("[core]/sp-lib", "its_street.ztd", 3..3 + macca_resources::pictures::MAX_PICTURES as u64 - 1);
    said(&["sp-lib", "sp-a"], &both, "121");
    walls("[core]/sp-lib", "its_street.ztd", 3..3 + macca_resources::pictures::MAX_PICTURES as u64 - 2);
    assert_eq!(sent(&["sp-lib", "sp-a"]).0.len(), 4);
}

/// Les objets à poser : la liste part telle quelle ; fausse, elle reste et la console dit où ; et toutes ensemble n'en posent pas plus qu'un joueur n'en accepte.
#[test]
fn the_lists_of_places_reach_the_player() {
    let d = tempfile::tempdir().unwrap();
    let data = d.path();
    test_server(data);
    let list = |resource: &str, n: usize, x: &str| {
        let one = format!(r#"{{"model":"a","at":[{x},0,0]}}"#);
        write(data, &format!("resources/{resource}/stream/places.json"), &format!(r#"{{"format":1,"places":[{}]}}"#, vec![one; n].join(",")));
    };
    write(data, "resources/[jeu]/sp-a/fxmanifest.lua", "fx_version 'cerulean'\nclient_scripts { 'client/*.lua' }\n");
    list("[jeu]/sp-a", 2, "1");
    let (catalog, shipping) = (Catalog::read(data), Shipping::open(data, SendSettings::default()).unwrap());
    let sent = |names: &[&str]| {
        let prep = shipping.prepare(&catalog, &names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>()).unwrap();
        let files: Vec<String> = prep.content.resources.iter().filter(|r| r.files.iter().any(|f| f.path == "stream/places.json")).map(|r| r.name.clone()).collect();
        (files, prep.report.notes)
    };
    assert_eq!(sent(&["sp-a"]).0, ["sp-a"]);
    list("[jeu]/sp-a", 1, "99999");
    let (files, notes) = sent(&["sp-a"]);
    assert!(files.is_empty() && notes.iter().any(|n| n.starts_with("sp-a/stream/places.json") && n.contains("places[0].at")), "{notes:?}");
    list("[jeu]/sp-a", 40_000, "1");
    list("[core]/sp-lib", 40_000, "1");
    let (files, notes) = sent(&["sp-lib", "sp-a"]);
    assert!(files == ["sp-a"] && notes.iter().any(|n| n.starts_with("sp-lib") && n.contains("80000")), "{files:?} {notes:?}");
}

/// L'écran de chargement se montre avant l'acceptation : sa ressource s'ouvre à la porte, elle seule, et le serveur dit ce que cela découvre.
#[test]
fn only_the_loading_screen_opens_at_the_door() {
    use macca_resources::source::Files;
    let (d, j) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let data = d.path();
    test_server(data);
    write(data, "resources/[jeu]/sp-load/fxmanifest.lua", "fx_version 'cerulean'\nloadscreen 'index.html'\nfiles { 'index.html' }\n");
    write(data, "resources/[jeu]/sp-load/index.html", "<h1>Bienvenue</h1>");
    let names = ["sp-lib", "sp-a", "sp-load"].map(str::to_owned);
    let shipping = Shipping::open(data, SendSettings::default()).unwrap();
    let prep = shipping.prepare(&Catalog::read(data), &names).unwrap();
    assert!(!prep.report.notes.iter().any(|n| n.starts_with("sp-load")), "{:?}", prep.report.notes);
    let reserve = Reserve::open(j.path(), Limits::default());
    let (_, all) = connection(&reserve, &prep, &shipping.key().public());
    let locked = reserve.source(all.manifest().clone(), Keyring::decode(&prep.door_keys()).unwrap());
    assert_eq!((locked.resources(), locked.paths("sp-a")), (vec!["sp-load".to_owned()], vec![]));
    assert_eq!(&*locked.read("sp-load", "index.html").unwrap().unwrap(), b"<h1>Bienvenue</h1>");
    assert!(locked.read("sp-a", "client/cl_main.lua").is_err() && locked.stream("sp-a").is_empty());
    for piece in prep.keys_in_pieces() {
        locked.unlock(&piece).unwrap();
    }
    assert!(locked.is_open() && locked.resources().len() == 3);

    // Une ressource qui devient l'écran de chargement : ce qu'elle garde change de clé. La porte n'ouvre pas ses scripts d'avant, qu'un joueur refusé a peut-être gardés chiffrés.
    write(data, "resources/[jeu]/sp-new/fxmanifest.lua", "fx_version 'cerulean'\nfiles { 'index.html' }\nclient_script 'cl.lua'\n");
    write(data, "resources/[jeu]/sp-new/index.html", "<h1>Bientôt</h1>");
    write(data, "resources/[jeu]/sp-new/cl.lua", "print('d avant')\n");
    let one = ["sp-new".to_owned()];
    let before = shipping.prepare(&Catalog::read(data), &one).unwrap();
    let script = before.content.resources[0].files.iter().find(|f| f.path == "cl.lua").unwrap().hash;
    let script = before.object(&script).unwrap().unwrap();
    assert!(object::open(&script, &Keyring::decode(&before.keys()).unwrap(), 1 << 20).is_ok());
    write(data, "resources/[jeu]/sp-new/fxmanifest.lua", "fx_version 'cerulean'\nloadscreen 'index.html'\nfiles { 'index.html' }\n");
    let after = shipping.prepare(&Catalog::read(data), &one).unwrap();
    let door = Keyring::decode(&after.door_keys()).unwrap();
    assert!(object::open(&script, &door, 1 << 20).is_err());
    let page = after.content.resources[0].files.iter().find(|f| f.path == "index.html").unwrap().hash;
    assert_eq!(&*object::open(&after.object(&page).unwrap().unwrap(), &door, 1 << 20).unwrap(), "<h1>Bientôt</h1>".as_bytes());
    assert_eq!(shipping.prepare(&Catalog::read(data), &one).unwrap().report.facts_objects, 0, "une seule fois");

    // Un script client dans la même ressource s'ouvrirait avec elle : dit à l'exploitant.
    write(data, "resources/[jeu]/sp-load/fxmanifest.lua", "fx_version 'cerulean'\nloadscreen 'index.html'\nfiles { 'index.html' }\nclient_script 'cl.lua'\n");
    write(data, "resources/[jeu]/sp-load/cl.lua", "print('secret')\n");
    let prep = shipping.prepare(&Catalog::read(data), &names).unwrap();
    assert!(prep.report.notes.iter().any(|n| n.starts_with("sp-load")), "{:?}", prep.report.notes);
}

#[test]
fn objects_cache_carry_never_code_server() {
    let d = tempfile::tempdir().unwrap();
    let data = d.path();
    test_server(data);
    let shipping = Shipping::open(data, SendSettings::default()).unwrap();
    let prep = shipping.prepare(&Catalog::read(data), &names()).unwrap();
    let keyring = Keyring::decode(&prep.keys()).unwrap();
    // Chaque objet préparé, ouvert avec le trousseau des joueurs : aucun ne porte le code d'un script serveur.
    let objects = files_of(&data.join("cache/send/objects"));
    assert_eq!(objects.len(), 8);
    for (p, o) in objects {
        let plain = object::open(&o, &keyring, 1 << 20).unwrap();
        for s in SERVER_SECRETS {
            assert!(!plain.windows(s.len()).any(|w| w == s.as_bytes()), "{s} dans {}", p.display());
        }
    }
}

/// Deux enregistrements si proches que le système leur donne la même date, et de la même taille : le second part aussi.
#[test]
fn two_saves_with_the_same_date_are_both_sent() {
    let d = tempfile::tempdir().unwrap();
    let (data, path, now) = (d.path(), "resources/sp-a/cl.lua", SystemTime::now());
    write(data, "resources/sp-a/manifest.lua", "client_script 'cl.lua'\n");
    let shipping = Shipping::open(data, SendSettings::default()).unwrap();
    let prepare = || shipping.prepare(&Catalog::read(data), &["sp-a".to_owned()]).unwrap();
    let versions = ["print(1)\n", "print(2)\n"].map(|text| {
        write(data, path, text);
        dated(&data.join(path), now);
        prepare().content.resources[0].version
    });
    assert_eq!(versions, [1, 2]);
    // Enregistré depuis un moment, il ne se relit plus.
    write(data, path, "print(2)\n");
    prepare();
    assert_eq!(prepare().report.read_files, 0);
}

/// Les chiffres de l'envoi : `cargo test -p macca-content --lib measure -- --ignored --nocapture`, sur les ressources
/// du dépôt ou le dossier de `MACCA_SEND_BENCH` (lu seulement).
#[test]
#[ignore]
fn measure() {
    let folder = std::env::var_os("MACCA_SEND_BENCH")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../resources"));
    let catalog = Catalog::read(&folder);
    let names: Vec<String> = catalog.manifests.keys().cloned().collect();
    println!("{} : {} ressources", folder.display(), names.len());
    let levels: Vec<(bool, i32)> = match std::env::var("MACCA_SEND_BENCH_LEVELS").ok().as_deref() {
        // Un seul réglage : `12` (zstd 12), `a12` (allégé, zstd 12)…
        Some(r) => vec![(r.starts_with('a'), r.trim_start_matches('a').parse().unwrap())],
        None => vec![(false, 3), (false, 12), (false, 19), (true, 12)],
    };
    for (rank, (lighten, level)) in levels.into_iter().enumerate() {
        let cache = tempfile::tempdir().unwrap();
        let settings = SendSettings { lighten, level, ..SendSettings::default() };
        let e = Shipping::new(ServerKey::from_seed(&[7; 32]), cache.path(), settings.clone());
        let p = e.prepare(&catalog, &names).unwrap();
        let r = &p.report;
        let p2 = e.prepare(&catalog, &names).unwrap();
        println!(
            "alléger {lighten}, zstd {level}, {} fils : {} fichiers, {} octets sur le disque, {} envoyés en clair, {} en objets \
             ({:.1} %) ; préparation {:.1} ms, puis {:.1} ms sans changement ({} relus) ; manifeste {} octets, {} remarques",
            settings.threads,
            r.files,
            r.files_bytes,
            r.sent_bytes,
            r.objects_bytes,
            100.0 * r.objects_bytes as f64 / r.files_bytes.max(1) as f64,
            r.duration.as_secs_f64() * 1000.0,
            p2.report.duration.as_secs_f64() * 1000.0,
            p2.report.read_files,
            p.manifest.len(),
            r.notes.len(),
        );
        if rank == 0 {
            for note in r.notes.iter().take(12) {
                println!("  remarque : {note}");
            }
        }
        // Le joueur : vérifier le manifeste, recevoir tout, puis tout lire en mémoire.
        let j = tempfile::tempdir().unwrap();
        let reserve = Reserve::open(j.path(), Limits::default());
        let start = std::time::Instant::now();
        let (downloaded, source) = connection(&reserve, &p, &e.key().public());
        let reception = start.elapsed();
        // La connexion suivante (une réserve ouverte à nouveau) : rien à télécharger, mais la réserve est revérifiée
        // (chaque objet contre son empreinte).
        let start = std::time::Instant::now();
        let next = Reserve::open(j.path(), Limits::default());
        let m = next.verify(&p.manifest, &e.key().public()).unwrap();
        let missing = next.missing(&m);
        println!(
            "  connexion suivante : {} octets à télécharger ; manifeste vérifié et réserve revérifiée en {:.1} ms",
            missing.bytes,
            start.elapsed().as_secs_f64() * 1000.0
        );
        // Une autre connexion (une réserve ouverte encore) : celle d'un joueur qui relance le jeu, sa réserve déjà
        // relue une fois depuis la réception (la première relecture après la réception coûte plus).
        let start = std::time::Instant::now();
        let other = Reserve::open(j.path(), Limits::default());
        let m = other.verify(&p.manifest, &e.key().public()).unwrap();
        let missing = other.missing(&m);
        println!(
            "  connexion d'après : {} octets à télécharger ; manifeste vérifié et réserve revérifiée en {:.1} ms",
            missing.bytes,
            start.elapsed().as_secs_f64() * 1000.0
        );
        // Un manifeste suivant de la même réserve (un `restart` pendant la partie) : seul ce qui a changé est relu.
        let start = std::time::Instant::now();
        let m = reserve.verify(&p.manifest, &e.key().public()).unwrap();
        let missing = reserve.missing(&m);
        println!(
            "  manifeste suivant de la même réserve : {} octets à télécharger ; vérifié en {:.1} ms",
            missing.bytes,
            start.elapsed().as_secs_f64() * 1000.0
        );
        // Le catalogue du joueur, fait de la mémoire (chaque manifeste déchiffré et lu).
        let start = std::time::Instant::now();
        let from_player = Catalog::from_memory(source.clone());
        println!(
            "  catalogue du joueur : {} ressources, {} en erreur, en {:.1} ms",
            from_player.manifests.len(),
            from_player.errors.len(),
            start.elapsed().as_secs_f64() * 1000.0
        );
        let start = std::time::Instant::now();
        use macca_resources::source::Files;
        let mut read = 0;
        for r in source.resources() {
            for c in source.paths(&r) {
                read += source.read(&r, &c).unwrap().map_or(0, |c| c.len());
            }
        }
        println!(
            "  joueur : {downloaded} octets reçus et vérifiés en {:.1} ms ; {read} octets déchiffrés en mémoire en {:.1} ms",
            reception.as_secs_f64() * 1000.0,
            start.elapsed().as_secs_f64() * 1000.0
        );
    }
}

/// Un dossier sous son ancien nom passe une fois sous le nouveau ; un nouveau déjà là n'est jamais remplacé.
#[test]
fn old_folder_is_renamed_once() {
    let d = tempfile::tempdir().unwrap();
    let (old, new) = (d.path().join("objets"), d.path().join("objects"));
    std::fs::create_dir_all(old.join("ab")).unwrap();
    crate::rename_old_folder(&old, &new);
    assert!(new.join("ab").is_dir() && !old.exists());
    std::fs::create_dir_all(&old).unwrap();
    crate::rename_old_folder(&old, &new);
    assert!(old.is_dir() && new.join("ab").is_dir(), "le nouveau dossier existe : l'ancien reste");
}
