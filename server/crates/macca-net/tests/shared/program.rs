//! Le serveur local des tests de reprise, d'animations et de missions.
use std::io::{BufRead, BufReader, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::Lines;

/// Le vrai `macca-server.exe`, lancé comme dans `first_test` (sans surveillant), sa console tenue par l'essai.
pub struct Program {
    child: Child,
    pub console: ChildStdin,
    pub lines: Lines,
    pub address: SocketAddr,
    pub key: String,
}

impl Program {
    pub fn launch(data: &Path, settings: &[&str]) -> Program {
        let program = PathBuf::from(env!("CARGO_BIN_EXE_macca-net")).with_file_name(format!("macca-server{}", std::env::consts::EXE_SUFFIX));
        let missing = format!("le programme serveur manque : cargo build --offline -p macca-server ({})", program.display());
        assert!(program.is_file(), "{missing}");
        let mut c = Command::new(&program);
        c.args(["--no-watchdog", "--data"]).arg(data).args(["+exec", "server.cfg", "+set", "network_port", "0"]);
        for r in settings {
            c.args(r.split(' '));
        }
        c.env("LOCALAPPDATA", data.join("local"))
            .args(["+set", "network_bindAddress", "127.0.0.1", "+set", "web_enabled", "0"]);
        let mut child = c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
        let console = child.stdin.take().unwrap();
        let lines = Lines(Arc::new(Mutex::new(Vec::new())));
        let (copy, output) = (lines.clone(), child.stdout.take().unwrap());
        std::thread::spawn(move || {
            for l in BufReader::new(output).lines().map_while(Result::ok) {
                copy.record(l);
            }
        });
        // « Réseau : à l'écoute sur 127.0.0.1:<port> (QUIC). Les joueurs le rejoignent par son adresse. Sa clé publique : <clé> »
        // Dès cette ligne, même une assertion pendant le démarrage ferme le processus.
        let mut server = Program { child, console, lines, address: ([127, 0, 0, 1], 0).into(), key: String::new() };
        let listen = server.lines.wait("(QUIC)");
        server.address = listen.split_whitespace().find(|m| m.starts_with("127.0.0.1:")).unwrap().parse().unwrap();
        server.key = listen.split(|c: char| !c.is_ascii_hexdigit()).find(|m| m.len() == 64).unwrap().to_owned();
        assert!(server.address.ip().is_loopback() && server.address.port() != 0);
        server
    }

    /// `quit` à sa console, puis la fin du programme.
    pub fn quit(&mut self) {
        writeln!(self.console, "quit").unwrap();
        let end = Instant::now();
        while self.child.try_wait().unwrap().is_none() {
            assert!(end.elapsed() < Duration::from_secs(20), "macca-server ne s'arrête pas");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_some() {
            return;
        }
        let _ = writeln!(self.console, "quit");
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(5) {
            if let Ok(Some(_)) = self.child.try_wait() {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
