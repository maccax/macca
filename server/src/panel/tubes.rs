//! Les deux tubes entre le surveillant et le serveur qu'il lance : aucun port, aucun fichier, personne d'autre au bout. Une ligne JSON par message.

use std::io::{BufRead, BufReader, PipeReader, PipeWriter, Write, pipe};

use serde_json::Value;

/// Une ligne plus longue n'est pas de nous.
const LINE_MAX: u64 = 4 << 20;

/// Créés par le surveillant, juste avant de lancer le serveur.
pub struct Tubes {
    to_server: (PipeReader, PipeWriter),
    from_server: (PipeReader, PipeWriter),
}

impl Tubes {
    pub fn new() -> std::io::Result<Tubes> {
        let tubes = Tubes { to_server: pipe()?, from_server: pipe()? };
        system::inherited(&tubes.to_server.0, true)?;
        system::inherited(&tubes.from_server.1, true)?;
        Ok(tubes)
    }

    /// Ce qui se donne au serveur sur sa ligne de commande : les numéros de ses deux bouts.
    pub fn name(&self) -> String {
        format!("{}:{}", system::number(&self.to_server.0), system::number(&self.from_server.1))
    }

    /// Le serveur est parti avec ses bouts : restent les nôtres. Garder les siens empêcherait de voir sa fin.
    pub fn ours(self) -> (PipeReader, PipeWriter) {
        (self.from_server.0, self.to_server.1)
    }
}

/// Chez le serveur : ses deux bouts, d'après leurs numéros. Un programme qu'il lancerait n'en hérite pas.
pub fn received(name: &str) -> Option<(PipeReader, PipeWriter)> {
    let (read, write) = name.split_once(':')?;
    let (read, write) = system::opened(read.parse().ok()?, write.parse().ok()?)?;
    system::inherited(&read, false).ok()?;
    system::inherited(&write, false).ok()?;
    Some((read, write))
}

/// Un message, entier ou pas du tout.
pub fn send(to: &mut PipeWriter, message: &Value) -> std::io::Result<()> {
    to.write_all(format!("{message}\n").as_bytes())
}

/// Chaque message, jusqu'à la fin de l'autre. Une ligne qui ne se lit pas se saute.
pub fn each(from: PipeReader, mut hear: impl FnMut(Value)) {
    let mut from = BufReader::new(from);
    let mut line = Vec::new();
    loop {
        line.clear();
        match std::io::Read::take(&mut from, LINE_MAX).read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {
                if let Ok(message) = serde_json::from_slice(&line) {
                    hear(message);
                }
            }
        }
    }
}

#[cfg(windows)]
mod system {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};

    use windows_sys::Win32::Foundation::{HANDLE_FLAG_INHERIT, SetHandleInformation};

    pub fn number(end: &impl AsRawHandle) -> usize {
        end.as_raw_handle() as usize
    }

    pub fn inherited(end: &impl AsRawHandle, yes: bool) -> std::io::Result<()> {
        // SAFETY: un bout de tube ouvert, tenu par `end` pendant l'appel ; seul son droit d'être transmis change.
        let done = unsafe { SetHandleInformation(end.as_raw_handle(), HANDLE_FLAG_INHERIT, if yes { HANDLE_FLAG_INHERIT } else { 0 }) };
        if done == 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) }
    }

    pub fn opened(read: usize, write: usize) -> Option<(std::io::PipeReader, std::io::PipeWriter)> {
        // SAFETY: deux bouts ouverts par le surveillant pour ce programme et transmis à son lancement ; personne d'autre ne les ferme ici.
        let own = |n: usize| (n != 0 && read != write).then(|| unsafe { OwnedHandle::from_raw_handle(n as RawHandle) });
        Some((own(read)?.into(), own(write)?.into()))
    }
}

#[cfg(unix)]
mod system {
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

    pub fn number(end: &impl AsRawFd) -> usize {
        end.as_raw_fd() as usize
    }

    pub fn inherited(end: &impl AsRawFd, yes: bool) -> std::io::Result<()> {
        // SAFETY: un bout de tube ouvert, tenu par `end` pendant l'appel ; seul son droit d'être transmis change.
        let done = unsafe { libc::fcntl(end.as_raw_fd(), libc::F_SETFD, if yes { 0 } else { libc::FD_CLOEXEC }) };
        if done < 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) }
    }

    pub fn opened(read: usize, write: usize) -> Option<(std::io::PipeReader, std::io::PipeWriter)> {
        // Jamais l'entrée ni les sorties du programme.
        let own = |n: usize| {
            let fd = i32::try_from(n).ok().filter(|fd| *fd > 2 && read != write)?;
            // SAFETY: deux bouts ouverts par le surveillant pour ce programme et transmis à son lancement ; personne d'autre ne les ferme ici.
            Some(unsafe { OwnedFd::from_raw_fd(fd) })
        };
        Some((own(read)?.into(), own(write)?.into()))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use serde_json::json;

    use super::*;

    #[test]
    fn messages_cross_whole_and_the_end_is_seen() {
        let (read, mut write) = pipe().unwrap();
        let (heard, all) = channel();
        let reading = std::thread::spawn(move || each(read, |m| heard.send(m).unwrap()));
        send(&mut write, &json!({ "line": { "text": "deux\nlignes" } })).unwrap();
        write.write_all(b"pas du json\n").unwrap();
        send(&mut write, &json!({ "alive": { "players": 3 } })).unwrap();
        drop(write);
        reading.join().unwrap();
        let all: Vec<Value> = all.iter().collect();
        assert_eq!(all, [json!({ "line": { "text": "deux\nlignes" } }), json!({ "alive": { "players": 3 } })]);
    }

    #[test]
    fn a_wrong_name_gives_nothing() {
        for name in ["", "5", "a:b", "0:0", "7:7", "-1:4"] {
            assert!(received(name).is_none(), "{name}");
        }
    }
}
