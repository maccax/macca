//! Le programme serveur construit, sur des dossiers de données piégés : il ne plante pas, refuse clairement ce qui est
//! faux, coupe la ressource fautive. Programme : `MACCA_SERVER_EXE`, sinon `server\target\debug\macca-server.exe` ;
//! `cargo build -p macca-server`, puis `cargo test -p macca-e2e --test program -- --ignored --test-threads=1`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use macca_e2e::bounded::{Process, launch};

fn program() -> PathBuf {
    std::env::var_os("MACCA_SERVER_EXE").map(PathBuf::from).unwrap_or_else(|| {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("target").join("debug").join(format!("macca-server{}", std::env::consts::EXE_SUFFIX))
    })
}

/// Un dossier de données neuf, retiré à la fin.
struct Data(PathBuf);

impl Data {
    fn new(name: &str) -> Data {
        let d = std::env::temp_dir().join(format!("macca-e2e-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("resources")).unwrap();
        Data(d)
    }

    fn write(&self, path: &str, text: impl AsRef<[u8]>) {
        let p = self.0.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    /// Une ressource serveur d'un fichier, dans la catégorie `[epreuves]`.
    fn resource(&self, name: &str, code: &str) {
        self.write(
            &format!("resources/[epreuves]/{name}/fxmanifest.lua"),
            "fx_version 'cerulean'\nserver_script 'sv.lua'\n",
        );
        self.write(&format!("resources/[epreuves]/{name}/sv.lua"), code);
    }
}

impl Drop for Data {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Lance le serveur sur `data`, sans surveillant sauf demande, en français, plafonné à `memory` octets.
fn server(data: &Path, arguments: &[&str], watchdog: bool, memory: usize) -> Process {
    let mut c = Command::new(program());
    c.arg("--data").arg(data).env("MACCA_MENU_LANGUAGE", "fr");
    // Avant les arguments de l'essai : placée après, un `+set x` la prendrait pour sa valeur.
    if !watchdog {
        c.arg("--no-watchdog");
    }
    c.args(arguments);
    launch(&mut c, memory).unwrap_or_else(|e| panic!("{} : {e} (cargo build -p macca-server d'abord)", program().display()))
}

const READY: &str = "Serveur prêt";
const GO: usize = 1 << 30;

fn quit(p: &mut Process) {
    p.write("quit");
    let end = p.wait(Duration::from_secs(20));
    assert!(end.is_some_and(|s| s.success()), "arrêt : {end:?}\n{}", p.output());
}

#[test]
#[ignore = "lance le programme serveur construit"]
fn absurd_arguments() {
    let d = Data::new("arguments");
    d.write("server.cfg", "");
    let cases: [&[&str]; 8] = [
        &["--inconnu"],
        &["+set"],
        &["+set", "x"],
        &["+set", "x y", "1"],
        &["+set", "x", "1\nexec autre.cfg"],
        &["+exec"],
        &["+exec", "absent.cfg"],
        &["--data"],
    ];
    for arguments in cases {
        for watchdog in [false, true] {
            let mut p = server(&d.0, arguments, watchdog, GO);
            let end = p.wait(Duration::from_secs(15));
            assert_eq!(end.and_then(|s| s.code()), Some(2), "{arguments:?} (surveillant : {watchdog})\n{}", p.output());
        }
    }
    // Un dossier de données qui n'existe pas.
    let mut c = Command::new(program());
    c.args(["--data", "Z:\\nulle\\part", "--no-watchdog"]);
    let mut p = launch(&mut c, GO).unwrap();
    assert_eq!(p.wait(Duration::from_secs(15)).and_then(|s| s.code()), Some(2), "{}", p.output());
}

#[test]
#[ignore = "lance le programme serveur construit"]
fn traps_cfg() {
    let d = Data::new("cfg");
    d.resource("sp-a", "print('sp-a vivante')");
    // Des exec en éventail, un cfg démesuré, un cfg qui n'est pas de l'UTF-8 : le serveur démarre quand même, vite.
    let names = ["server", "a", "b", "c", "d", "e", "f"];
    for pair in names.windows(2) {
        let mut text = format!("exec {}.cfg\n", pair[1]).repeat(30);
        if pair[0] == "server" {
            text.push_str("exec gros.cfg\nexec abime.cfg\nensure sp-a\n");
        }
        d.write(&format!("{}.cfg", pair[0]), text);
    }
    d.write("f.cfg", "set x 1\n");
    d.write("gros.cfg", "set remplissage 1\n".repeat((5 << 20) / 18));
    d.write("abime.cfg", b"set y 1\n\xff\xfe\n".as_slice());
    let start = Instant::now();
    let mut p = server(&d.0, &[], false, GO);
    assert!(p.wait_text(READY, Duration::from_secs(30)), "{}", p.output());
    let s = p.output();
    assert!(s.contains("sp-a vivante"), "{s}");
    assert!(start.elapsed() < Duration::from_secs(30));
    quit(&mut p);
}

#[test]
#[ignore = "lance le programme serveur construit"]
fn secrets_and_journal_impossible() {
    // secrets.cfg qui n'est pas de l'UTF-8, secrets.cfg qui est un dossier, logs qui est un fichier : un refus clair
    // (code 2, jamais relancé), pas un plantage.
    type Prepare = Box<dyn Fn(&Data)>;
    let cases: Vec<(&str, Prepare)> = vec![
        ("secrets-binaire", Box::new(|d: &Data| d.write("secrets.cfg", b"set db \"\xff\xfe\"\n".as_slice()))),
        ("secrets-dossier", Box::new(|d: &Data| std::fs::create_dir_all(d.0.join("secrets.cfg")).unwrap())),
        ("logs-fichier", Box::new(|d: &Data| d.write("logs", "pas un dossier"))),
    ];
    for (name, prepare) in cases {
        let d = Data::new(name);
        d.write("server.cfg", "");
        prepare(&d);
        for watchdog in [false, true] {
            let mut p = server(&d.0, &[], watchdog, GO);
            let end = p.wait(Duration::from_secs(15));
            assert_eq!(end.and_then(|s| s.code()), Some(2), "{name} (surveillant : {watchdog})\n{}", p.output());
        }
    }
    // Des lignes absurdes dans secrets.cfg : ignorées, le serveur démarre.
    let d = Data::new("secrets-lignes");
    d.write("server.cfg", "");
    d.write("secrets.cfg", "set\nset seul\n\"set\" x y\nset  db_password   \"avec des blancs\"  \nexec autre.cfg\n😀\n");
    let mut p = server(&d.0, &[], false, GO);
    assert!(p.wait_text(READY, Duration::from_secs(30)), "{}", p.output());
    quit(&mut p);
    assert!(!p.output().contains("avec des blancs"));
}

#[test]
#[ignore = "lance le programme serveur construit"]
fn hostile_resources() {
    let d = Data::new("hostiles");
    d.resource("sp-voisine", "RegisterCommand('voisine', function() print('voisine vivante') end)");
    d.resource("sp-boucle", "CreateThread(function() while true do end end)");
    d.resource("sp-corps", "while true do pcall(function() while true do end end) end");
    d.resource(
        "sp-coroutine",
        "CreateThread(function() while true do coroutine.resume(coroutine.create(function() while true do end end)) end end)",
    );
    d.resource("sp-recursion", "local function f(n) return f(n + 1) + 1 end\nf(1)");
    d.resource("sp-restart", "ExecuteCommand('restart sp-restart')");
    d.resource("sp-graphe", "local t = {} for i = 1, 40 do t = { t, t } end\nprint('graphe', pcall(json.encode, t))");
    d.write("server.cfg", "ensure [epreuves]\n");
    let mut p = server(&d.0, &[], false, 2 * GO);
    // La garde coupe après 5 s par défaut : chaque fautive coûte au plus quelques secondes au démarrage.
    assert!(p.wait_text(READY, Duration::from_secs(120)), "{}", p.output());
    p.write("voisine");
    assert!(p.wait_text("voisine vivante", Duration::from_secs(30)), "{}", p.output());
    let s = p.output();
    assert!(s.matches("script interrupted").count() >= 3, "{s}");
    assert!(s.contains("graphe\tfalse"), "{s}");
    println!("pic de mémoire du serveur : {} Mo", p.peak() >> 20);
    quit(&mut p);
}

#[test]
#[ignore = "lance le programme serveur construit"]
fn stop_brutal_during_writes() {
    // Une ressource qui écrit ses valeurs gardées sans arrêt ; le serveur est tué cinq fois au hasard. Le fichier des
    // valeurs reste lisible à chaque fois (écrit à côté puis renommé), et le journal aussi.
    let d = Data::new("brutal");
    d.resource(
        "sp-kvp",
        "CreateThread(function() local i = 0 while true do i += 1 SetResourceKvp('cle' .. (i % 100), string.rep('v', i % 300)) Wait(0) end end)",
    );
    d.write("server.cfg", "ensure sp-kvp\n");
    for (round, wait) in [700u64, 1300, 450, 2100, 900].into_iter().enumerate() {
        let mut p = server(&d.0, &[], false, GO);
        assert!(p.wait_text(READY, Duration::from_secs(30)), "{}", p.output());
        std::thread::sleep(Duration::from_millis(wait));
        p.kill();
        let file = d.0.join("kvp").join("server").join("sp-kvp.json");
        let bytes = std::fs::read(&file).unwrap_or_else(|e| panic!("tour {round} : {} : {e}", file.display()));
        assert!(macca_resources::json::decode(&bytes).is_ok(), "tour {round} : fichier des valeurs abîmé");
        let logs = std::fs::read_dir(d.0.join("logs")).unwrap().flatten().count();
        assert!(logs >= 1);
    }
    let rest: Vec<_> = std::fs::read_dir(d.0.join("kvp").join("server")).unwrap().flatten().map(|e| e.file_name()).collect();
    println!("dans kvp\\server après les arrêts brutaux : {rest:?}");
}

/// La machine des voix, sous son surveillant : son port, et rien d'autre. Ce qu'elle ne peut pas lire se dit, et « quit » l'arrête comme un serveur de jeu.
#[test]
#[ignore = "lance le programme serveur construit"]
fn the_voice_machine_opens_its_port_and_nothing_else() {
    let free = || std::net::TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).unwrap().port();
    let (voices, console, game) = (free(), free(), free());
    let d = Data::new("voix");
    d.resource("sp-a", "print('sp-a vivante')");
    d.write("server.cfg", format!("set console_port {console}\nset network_port {game}\nensure sp-a\n"));
    // Ce PC seulement : ouverte à tous, elle ferait poser à Windows la question du pare-feu, à l'écran, pour chaque nouveau dossier de compilation (26/12/2026).
    let port = format!("set voice_port {voices}\nset network_bindAddress 127.0.0.1\n");
    // Sans secret, puis avec un réglage qui ne se lit pas : une erreur de réglage, jamais relancée.
    for (secrets, settings, said) in [("", port.clone(), "voice_key"), ("set voice_key \"une phrase assez longue\"\n", format!("{port}set network_attemptsBurst beaucoup\n"), "network_attemptsBurst"), ("set voice_key \"une phrase assez longue\"\n", format!("{port}set network_bindAddress ici\n"), "network_bindAddress")] {
        d.write("secrets.cfg", secrets);
        d.write("voice.cfg", settings);
        let mut p = server(&d.0, &["--voice"], true, GO);
        assert_eq!(p.wait(Duration::from_secs(15)).and_then(|s| s.code()), Some(2), "{}", p.output());
        assert!(p.output().contains(said), "{}", p.output());
    }
    d.write("voice.cfg", port);
    let mut p = server(&d.0, &["--voice"], true, GO);
    assert!(p.wait_text(&format!("127.0.0.1:{voices}"), Duration::from_secs(30)), "{}", p.output());
    for closed in [console, game] {
        assert!(std::net::TcpStream::connect(("127.0.0.1", closed)).is_err(), "le port {closed} répond\n{}", p.output());
    }
    assert!(!p.output().contains("sp-a vivante"), "{}", p.output());
    quit(&mut p);
}

#[test]
#[ignore = "lance le programme serveur construit ; mesure"]
fn resources_thousand() {
    // `MACCA_STRESS_RESOURCES` : combien (300 par défaut ; mille demandent quelques Go).
    let n: usize = std::env::var("MACCA_STRESS_RESOURCES").ok().and_then(|n| n.parse().ok()).unwrap_or(300);
    let d = Data::new("mille");
    for i in 0..n {
        d.resource(&format!("sp-{i:04}"), "Pret = true");
    }
    d.resource("sp-voisine", "RegisterCommand('voisine', function() print('voisine vivante') end)");
    d.write("server.cfg", "ensure [epreuves]\n");
    let start = Instant::now();
    let mut p = server(&d.0, &[], false, 8 * GO);
    assert!(p.wait_text(READY, Duration::from_secs(300)), "{}", p.output());
    let duration = start.elapsed();
    p.write("voisine");
    assert!(p.wait_text("voisine vivante", Duration::from_secs(30)));
    println!("{n} ressources : prêt en {duration:?}, pic de mémoire {} Mo", p.peak() >> 20);
    quit(&mut p);
}

#[test]
#[ignore = "lance le programme serveur construit"]
fn restarts_in_loop() {
    let d = Data::new("redemarrages");
    d.resource("sp-voisine", "RegisterCommand('voisine', function() print('voisine vivante') end)");
    d.resource("sp-boucle", "CreateThread(function() Wait(0) ExecuteCommand('restart sp-boucle') end)");
    d.write("server.cfg", "ensure [epreuves]\n");
    let mut p = server(&d.0, &[], false, 2 * GO);
    assert!(p.wait_text(READY, Duration::from_secs(30)), "{}", p.output());
    std::thread::sleep(Duration::from_secs(10));
    let peak_10 = p.peak();
    std::thread::sleep(Duration::from_secs(10));
    let peak_20 = p.peak();
    p.write("voisine");
    assert!(p.wait_text("voisine vivante", Duration::from_secs(30)), "{}", p.output());
    println!("redémarrages en boucle : pic {} Mo à 10 s, {} Mo à 20 s", peak_10 >> 20, peak_20 >> 20);
    // Pas de fuite : la mémoire ne grandit plus entre 10 et 20 s (à 16 Mo près).
    assert!(peak_20 <= peak_10 + (16 << 20), "{} puis {} Mo", peak_10 >> 20, peak_20 >> 20);
    quit(&mut p);
}
