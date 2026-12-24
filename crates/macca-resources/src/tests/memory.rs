//! Le client qui lit ses ressources en mémoire, le chemin du multijoueur : il n'a que ce que le serveur lui envoie (le
//! manifeste, les scripts client et partagés, `files`, la page), rien sur le disque ; seules des sources se compilent.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use super::{BASE, Bench};
use crate::client::Alone;
use crate::host::PageCall;
use crate::scriptings::Catalog;
use crate::source::{Plain, Files};
use crate::transport::{Target, Message, Origin, Transport};

/// Des fichiers reçus, en mémoire : par ressource, chaque chemin et son contenu. Note chaque lecture.
#[derive(Default)]
struct ReceivedItems {
    resources: BTreeMap<String, Vec<(String, Vec<u8>)>>,
    reads: Mutex<Vec<String>>,
}

impl ReceivedItems {
    fn add(&mut self, resource: &str, path: &str, content: &[u8]) {
        self.resources.entry(resource.to_owned()).or_default().push((path.to_owned(), content.to_vec()));
    }

    /// Ce que le serveur enverrait d'une ressource du banc : ces fichiers-là, lus dans son dossier.
    fn from(&mut self, b: &Bench, resource: &str, paths: &[&str]) {
        for c in paths {
            let content = std::fs::read(b.root().join(resource).join(c)).unwrap();
            self.add(resource, c, &content);
        }
    }

    fn reads(&self) -> Vec<String> {
        std::mem::take(&mut *self.reads.lock().unwrap())
    }
}

impl Files for ReceivedItems {
    fn resources(&self) -> Vec<String> {
        self.resources.keys().cloned().collect()
    }

    fn paths(&self, resource: &str) -> Vec<String> {
        self.resources.get(resource).map(|v| v.iter().map(|(c, _)| c.clone()).collect()).unwrap_or_default()
    }

    fn read(&self, resource: &str, path: &str) -> Result<Option<Plain>, String> {
        self.reads.lock().unwrap().push(format!("{resource}/{path}"));
        let finds = self.resources.get(resource).and_then(|v| v.iter().find(|(c, _)| c.eq_ignore_ascii_case(path)));
        Ok(finds.map(|(_, content)| Plain::new(content.clone())))
    }
}

const MANIFEST_A: &str = "shared_scripts { '@sp-lib/partage.lua', 'bootstrap/sh_main.lua' }\n\
     client_scripts { 'bootstrap/cl_main.lua', 'modules/**/cl_*.lua' }\n\
     server_scripts { 'bootstrap/sv_main.lua', 'modules/**/sv_*.lua' }\n\
     files { 'donnees/*.json', 'web/*' }\nui_page 'web/index.html'";

const CLIENT_A: &str = "print(Config.Salut, Lib.nom, Lib.cote)\n\
     print(LoadResourceFile(GetCurrentResourceName(), 'Donnees/Reglages.JSON'))\n\
     print(LoadResourceFile('sp-a', 'bootstrap/sv_main.lua'), LoadResourceFile('sp-lib', 'Partage.lua') ~= nil)";

#[test]
fn client_reads_its_resources_in_memory() {
    let mut b = Bench::new();
    let shared = "Lib = { nom = 'lib', cote = IsDuplicityVersion() and 'serveur' or 'client' }";
    b.resource("sp-lib", "files { 'partage.lua' }\nserver_script 'sv.lua'", &[("partage.lua", shared), ("sv.lua", "print('lib serveur')")]);
    b.resource(
        "sp-a",
        MANIFEST_A,
        &[
            ("bootstrap/sh_main.lua", "Config = { Salut = 'bonjour' }"),
            ("bootstrap/cl_main.lua", CLIENT_A),
            ("bootstrap/sv_main.lua", "print(Config.Salut, Lib.nom, Lib.cote)"),
            ("modules/un/cl_un.lua", "print('module client')"),
            ("modules/un/sv_un.lua", "print('module serveur')"),
            ("donnees/reglages.json", "{\"a\":1}"),
            ("web/index.html", "<html>page</html>"),
        ],
    );
    b.write("resources.cfg", "ensure sp-lib\nensure sp-a\n");
    // Ce que le serveur envoie : jamais `sv.lua`, `sv_main.lua` ni `sv_un.lua`.
    let mut received_watch = ReceivedItems::default();
    received_watch.from(&b, "sp-lib", &["fxmanifest.lua", "partage.lua"]);
    let sent = [
        "fxmanifest.lua",
        "bootstrap/sh_main.lua",
        "bootstrap/cl_main.lua",
        "modules/un/cl_un.lua",
        "donnees/reglages.json",
        "web/index.html",
    ];
    received_watch.from(&b, "sp-a", &sent);
    let received_watch = Arc::new(received_watch);
    let from_client = Arc::new(Catalog::from_memory(received_watch.clone()));
    assert!(from_client.errors.is_empty(), "{:?}", from_client.errors);
    let a = from_client.manifest("sp-a").unwrap();
    // Les listes du client, trouvées parmi les fichiers reçus ; celles du serveur ne sont pas cherchées (pas de
    // « fichier introuvable » pour des fichiers qu'il n'a jamais).
    assert!(a.notes.is_empty(), "{:?}", a.notes);
    assert!(a.server_scripts.is_empty());
    assert_eq!(a.scripts_client.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["sp-a/bootstrap/cl_main.lua", "sp-a/modules/un/cl_un.lua"]);
    assert!(!a.folder.exists(), "le dossier d'une ressource reçue n'existe pas sur le disque");

    let from_server = b.catalog();
    b.launch_with(from_server, from_client);
    assert_eq!(
        b.lines(),
        [
            "[sp-lib/server] lib serveur",
            "[sp-a/server] bonjour\tlib\tserveur",
            "[sp-a/server] module serveur",
            "[sp-a] bonjour\tlib\tclient",
            "[sp-a] {\"a\":1}",
            "[sp-a] LoadResourceFile: 'bootstrap/sv_main.lua' is not listed in files { } for sp-a and cannot be read on the client",
            "[sp-a] nil\ttrue",
            "[sp-a] module client",
        ]
    );
    // Le client n'a lu que ce qu'il a reçu.
    let read = received_watch.reads();
    assert!(read.iter().all(|l| !l.contains("sv")), "{read:?}");
    assert!(read.contains(&"sp-a/bootstrap/cl_main.lua".to_owned()), "{read:?}");
    // La page s'ouvre sur la mémoire : ses fichiers se lisent par elle, jamais par un dossier.
    let pages = b.host.pages();
    let [PageCall::Lend(lib), PageCall::Open(page)] = &pages[..] else { panic!("{pages:?}") };
    // Sans page, sp-lib ne prête que ce qu'elle déclare, lu par elle aussi dans la mémoire.
    assert!(lib.resource == "sp-lib" && lib.source.in_memory());
    assert_eq!(lib.files, ["partage.lua"]);
    assert!(page.source.in_memory() && !page.folder.exists());
    assert_eq!(page.read("web/index.html").as_deref(), Some(&b"<html>page</html>"[..]));
    assert!(page.read("bootstrap/sv_main.lua").is_none());
}

/// Le transport du client, enveloppé comme par le réseau : il donne le catalogue posé dans `next` juste avant le
/// démarrage de la ressource `for_data`, dont les fichiers ont changé chez le serveur.
struct Envelope {
    inside: crate::transport::ClientEndpoint,
    /// Le message suivant, déjà pris au transport pour savoir ce qu'il est.
    held: Option<(Origin, Message)>,
    for_data: &'static str,
    next: Arc<Mutex<Option<Arc<Catalog>>>>,
}

impl Transport for Envelope {
    fn send(&mut self, target: Target, message: Message) -> Result<(), String> {
        self.inside.send(target, message)
    }

    fn receive(&mut self) -> Option<(Origin, Message)> {
        self.held.take().or_else(|| self.inside.receive())
    }

    fn catalog(&mut self) -> Option<Arc<Catalog>> {
        if self.held.is_none() {
            self.held = self.inside.receive();
        }
        match &self.held {
            Some((_, Message::Resource { name, start: true })) if name == self.for_data => {
                self.next.lock().unwrap().take()
            }
            _ => None,
        }
    }
}

/// La ressource redémarrée par le serveur démarre chez le joueur sur ses nouveaux fichiers, jamais sur les anciens.
#[test]
fn catalog_transport_takes_before_next_message() {
    let mut b = Bench::new();
    b.simple("sp-a", "print('version', 1)", "print('serveur')");
    let manifest = std::fs::read(b.root().join("sp-a/fxmanifest.lua")).unwrap();
    let received = |version: u32| {
        let mut r = ReceivedItems::default();
        r.add("sp-a", "fxmanifest.lua", &manifest);
        r.add("sp-a", "cl.lua", format!("print('version', {version})").as_bytes());
        Arc::new(Catalog::from_memory(Arc::new(r)))
    };
    let next = Arc::new(Mutex::new(None));
    let for_envelope = next.clone();
    let from_server = b.catalog();
    b.launch_envelope(from_server, received(1), move |inside| {
        Box::new(Envelope { inside, held: None, for_data: "sp-a", next: for_envelope })
    });
    assert_eq!(b.lines(), ["[sp-a/server] serveur", "[sp-a] version\t1"]);
    // Les fichiers de sp-a changent chez le serveur : le transport apporte le nouveau catalogue avec le redémarrage.
    *next.lock().unwrap() = Some(received(2));
    b.server_command("restart sp-a");
    b.rounds(2);
    assert_eq!(b.lines(), ["[sp-a/server] serveur", "[sp-a] version\t2"]);
    assert!(next.lock().unwrap().is_none(), "le catalogue a été pris");
}

#[test]
fn alone_source_compile() {
    let mut b = Bench::new();
    let compile = mlua::chunk::Compiler::new().compile("print('compilé')").unwrap();
    let mut received_watch = ReceivedItems::default();
    // Le nom Macca du manifeste ; sp-c garde l'ancien.
    received_watch.add("sp-b", "manifest.lua", format!("{BASE}client_scripts {{ 'a.lua', 'b.lua' }}\n").as_bytes());
    received_watch.add("sp-b", "a.lua", &compile);
    received_watch.add("sp-b", "b.lua", b"print('source')");
    // Un manifeste en code compilé : refusé, la ressource n'existe pas pour le client.
    received_watch.add("sp-c", "fxmanifest.lua", "\u{4}\u{2}fx_version 'cerulean'".as_bytes());
    let catalog = Arc::new(Catalog::from_memory(Arc::new(received_watch)));
    assert!(catalog.errors.get("sp-c").is_some_and(|e| e.contains("binary chunk")), "{:?}", catalog.errors);
    let alone = Alone { resources: vec!["sp-b".to_owned()], convars: Vec::new() };
    let client = b.client_birth(catalog, None, Some(alone));
    b.client = Some(client);
    b.rounds(1);
    let l = b.lines();
    assert_eq!(l.len(), 2, "{l:?}");
    assert!(l[0].starts_with("[sp-b] error in sp-b/a.lua: compiled code is refused"), "{}", l[0]);
    assert_eq!(l[1], "[sp-b] source");
    // Rien à relire : les ressources viennent du serveur.
    b.command("refresh");
    b.round();
    assert_eq!(b.lines(), ["refresh: the resources come from the server, there is no directory to rescan"]);
}
