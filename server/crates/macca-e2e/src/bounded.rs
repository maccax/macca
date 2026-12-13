//! Un processus d'essai borné : lancé dans un objet de travail de Windows qui plafonne la mémoire qu'il engage et le
//! tue quand l'objet se ferme (même si l'essai lui-même s'arrête mal). Sa sortie est relue au fil de l'eau ; son
//! entrée reçoit des lignes (la console du serveur). Ailleurs que sous Windows, seul le temps est borné.

use std::io::{Read, Write};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[cfg(windows)]
mod work {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;

    #[repr(C)]
    #[derive(Default)]
    struct Base {
        time_per_process: i64,
        work_time: i64,
        flags: u32,
        min_together: usize,
        max_together: usize,
        active_process: u32,
        affinity: usize,
        priority: u32,
        class: u32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct Extent {
        base: Base,
        outputs_inputs: [u64; 6],
        memory_per_process: usize,
        memory_work: usize,
        peak_per_process: usize,
        work_peak: usize,
    }

    const LIMIT_MEMORY_PROCESS: u32 = 0x0000_0100;
    const KILL_TO_CLOSING: u32 = 0x0000_2000;
    const EXTENT_INFORMATION: i32 = 9;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateJobObjectW(attributes: *const c_void, name: *const u16) -> *mut c_void;
        fn SetInformationJobObject(work: *mut c_void, class: i32, information: *const c_void, size: u32) -> i32;
        fn QueryInformationJobObject(
            work: *mut c_void,
            class: i32,
            information: *mut c_void,
            size: u32,
            returned: *mut u32,
        ) -> i32;
        fn AssignProcessToJobObject(work: *mut c_void, process: *mut c_void) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    pub struct Work(*mut c_void);

    impl Work {
        pub fn bound(child: &std::process::Child, memory: usize) -> Option<Work> {
            // SAFETY: des appels de Windows sur une poignée créée ici et sur celle de l'enfant, vivant.
            unsafe {
                let t = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if t.is_null() {
                    return None;
                }
                let mut info = Extent::default();
                info.base.flags = LIMIT_MEMORY_PROCESS | KILL_TO_CLOSING;
                info.memory_per_process = memory;
                let size = size_of::<Extent>() as u32;
                let ok = SetInformationJobObject(t, EXTENT_INFORMATION, (&raw const info).cast(), size) != 0
                    && AssignProcessToJobObject(t, child.as_raw_handle().cast()) != 0;
                if !ok {
                    CloseHandle(t);
                    return None;
                }
                Some(Work(t))
            }
        }

        pub fn peak(&self) -> usize {
            let mut info = Extent::default();
            let size = size_of::<Extent>() as u32;
            // SAFETY: la poignée vit tant que `self`, la structure a la forme attendue par Windows.
            let ok = unsafe {
                QueryInformationJobObject(self.0, EXTENT_INFORMATION, (&raw mut info).cast(), size, std::ptr::null_mut())
            };
            if ok != 0 { info.peak_per_process } else { 0 }
        }
    }

    impl Drop for Work {
        fn drop(&mut self) {
            // SAFETY: la poignée a été créée par `bound` et n'est fermée qu'ici.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

#[cfg(not(windows))]
mod work {
    pub struct Work;

    impl Work {
        pub fn bound(_child: &std::process::Child, _memory: usize) -> Option<Work> {
            None
        }

        pub fn peak(&self) -> usize {
            0
        }
    }
}

/// Un processus lancé par [`launch`].
pub struct Process {
    child: Child,
    work: Option<work::Work>,
    output: Arc<Mutex<Vec<u8>>>,
    end: Option<ExitStatus>,
}

/// Lance `command`, sa sortie et ses erreurs relues ensemble, son entrée ouverte, sa mémoire plafonnée à `memory`
/// octets engagés.
pub fn launch(command: &mut Command, memory: usize) -> std::io::Result<Process> {
    let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let work = work::Work::bound(&child, memory);
    let output: Arc<Mutex<Vec<u8>>> = Arc::default();
    let stream: [Option<Box<dyn Read + Send>>; 2] = [
        child.stdout.take().map(|f| Box::new(f) as Box<dyn Read + Send>),
        child.stderr.take().map(|f| Box::new(f) as Box<dyn Read + Send>),
    ];
    for f in stream.into_iter().flatten() {
        let output = output.clone();
        std::thread::spawn(move || {
            let mut f = f;
            let mut buffer = [0u8; 8192];
            while let Ok(n) = f.read(&mut buffer) {
                if n == 0 {
                    break;
                }
                if let Ok(mut s) = output.lock() {
                    // Plafonnée : un serveur qui inonde sa sortie ne remplit pas la mémoire de l'essai.
                    if s.len() < 64 << 20 {
                        s.extend_from_slice(&buffer[..n]);
                    }
                }
            }
        });
    }
    Ok(Process { child, work, output, end: None })
}

impl Process {
    /// Écrit une ligne sur son entrée (une commande de la console). Faux si elle est fermée.
    pub fn write(&mut self, line: &str) -> bool {
        match &mut self.child.stdin {
            Some(e) => e.write_all(format!("{line}\n").as_bytes()).and_then(|()| e.flush()).is_ok(),
            None => false,
        }
    }

    /// Ferme son entrée.
    pub fn close_input(&mut self) {
        self.child.stdin = None;
    }

    /// Ce qu'il a écrit jusqu'ici (sortie et erreurs mêlées).
    pub fn output(&self) -> String {
        self.output.lock().map(|s| String::from_utf8_lossy(&s).into_owned()).unwrap_or_default()
    }

    /// Attend que sa sortie contienne `motif`, au plus `delay`. Faux s'il ne l'a pas écrit (ou s'il s'est arrêté).
    pub fn wait_text(&mut self, motif: &str, delay: Duration) -> bool {
        let start = Instant::now();
        while start.elapsed() < delay {
            if self.output().contains(motif) {
                return true;
            }
            if self.finished().is_some() {
                return self.output().contains(motif);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        false
    }

    /// Son code de fin, s'il s'est arrêté.
    pub fn finished(&mut self) -> Option<ExitStatus> {
        if self.end.is_none() {
            self.end = self.child.try_wait().ok().flatten();
        }
        self.end
    }

    /// Attend sa fin, au plus `delay` ; au-delà il est tué et `None` est rendu.
    pub fn wait(&mut self, delay: Duration) -> Option<ExitStatus> {
        let start = Instant::now();
        while start.elapsed() < delay {
            if let Some(s) = self.finished() {
                return Some(s);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        self.kill();
        None
    }

    /// L'arrêt brutal (comme une coupure de courant pour lui : rien ne se finit).
    pub fn kill(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    /// Le plus de mémoire qu'il a engagée, en octets (0 ailleurs que sous Windows).
    pub fn peak(&self) -> usize {
        self.work.as_ref().map_or(0, work::Work::peak)
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        if self.finished().is_none() {
            self.kill();
        }
    }
}
