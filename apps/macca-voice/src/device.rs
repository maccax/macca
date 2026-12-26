//! Le micro et le casque de Windows, partagés avec les autres programmes. Chacun a son fil ; Windows convertit lui-même vers nos 48 000 échantillons par seconde. Un appareil débranché, ou une
//! autorisation retirée, se dit : le fil réessaie, la partie n'en sait rien.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use macca_voice::{FRAME, RATE};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::{CloseHandle, E_ACCESSDENIED, HANDLE};
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, STGM_READ};
use windows::Win32::System::Threading::{AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW, CreateEventW, WaitForSingleObject};
use windows::core::{HSTRING, Interface, PWSTR, Result, w};

/// Le format demandé à Windows : des nombres à virgule de 32 bits.
const FLOAT: u16 = 3;
/// La réserve de chaque appareil, en centaines de nanosecondes : vingt millisecondes.
const BUFFER: i64 = 200_000;
/// Un appareil muet ne retient pas son fil : on regarde aussi souvent s'il faut s'arrêter.
const WAKE_MS: u32 = 200;
const RETRY: Duration = Duration::from_millis(700);
/// Un appareil ouvert qui ne prend ni ne donne plus rien se rouvre : au réveil du PC, un pilote s'y perd sans le dire.
const DEAD: Duration = Duration::from_secs(5);
/// Après un tel silence du micro, le début d'une trame est d'un autre moment que sa suite : il ne part pas.
const TORN: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Microphone,
    Headphones,
}

/// Un appareil de ce PC.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub usual: bool,
}

/// Où en est un appareil, pour le dire au joueur.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Opening,
    Running,
    /// Windows interdit le micro aux programmes : ses réglages de confidentialité.
    Forbidden,
    /// Débranché, ou pris par un autre programme ; la raison de Windows.
    Missing(String),
}

struct Com;

impl Com {
    fn enter() -> Com {
        // SAFETY : une fois par fil, rendue à la fin.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        Com
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY : le pendant de `enter`, sur le même fil.
        unsafe { CoUninitialize() };
    }
}

/// Un texte que Windows nous laisse, et qu'il faut lui rendre.
fn owned(text: PWSTR) -> String {
    // SAFETY : un texte valide, rendu une seule fois.
    unsafe {
        let s = text.to_string().unwrap_or_default();
        CoTaskMemFree(Some(text.0 as *const _));
        s
    }
}

fn flow(way: Way) -> EDataFlow {
    if way == Way::Microphone { eCapture } else { eRender }
}

/// Les micros ou les casques de ce PC, celui de tous les jours marqué.
pub fn list(way: Way) -> Result<Vec<Device>> {
    let _com = Com::enter();
    // SAFETY : des interfaces de Windows, sur un fil initialisé ; les textes sont copiés puis rendus.
    unsafe {
        let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let usual = all.GetDefaultAudioEndpoint(flow(way), eConsole).and_then(|d| d.GetId()).map(owned).unwrap_or_default();
        let some = all.EnumAudioEndpoints(flow(way), DEVICE_STATE_ACTIVE)?;
        (0..some.GetCount()?)
            .map(|i| {
                let d = some.Item(i)?;
                let id = owned(d.GetId()?);
                let name = d.OpenPropertyStore(STGM_READ)?.GetValue(&PKEY_Device_FriendlyName)?.to_string();
                Ok(Device { usual: id == usual, id, name })
            })
            .collect()
    }
}

/// L'appareil à prendre : celui de ce nom ; vide ou débranché, celui de tous les jours de Windows. Rien : aucun, ou Windows ne répond pas.
pub fn wanted(way: Way, name: &str) -> Option<String> {
    let all = list(way).ok()?;
    let named = all.iter().find(|d| !name.is_empty() && d.name == name);
    named.or_else(|| all.iter().find(|d| d.usual)).map(|d| d.id.clone())
}

/// Un flux ouvert, et l'événement que Windows lève quand il veut nous voir.
struct Stream {
    client: IAudioClient2,
    ready: HANDLE,
}

impl Stream {
    /// Le flux, et l'appareil qu'il a pris.
    fn open(way: Way, name: &str, channels: u16) -> Result<(Stream, String)> {
        let bytes = channels * 4;
        let format = WAVEFORMATEX {
            wFormatTag: FLOAT,
            nChannels: channels,
            nSamplesPerSec: RATE,
            nAvgBytesPerSec: RATE * u32::from(bytes),
            nBlockAlign: bytes,
            wBitsPerSample: 32,
            cbSize: 0,
        };
        // SAFETY : des interfaces de Windows ; le format et les propriétés vivent le temps des appels.
        unsafe {
            let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let device = match wanted(way, name) {
                Some(id) => all.GetDevice(&HSTRING::from(id))?,
                None => all.GetDefaultAudioEndpoint(flow(way), eConsole)?,
            };
            let id = owned(device.GetId()?);
            let client: IAudioClient2 = device.Activate(CLSCTX_ALL, None)?;
            // « Le vocal d'un jeu » : sans cela, Windows baisse le son du jeu de 80 % dès que quelqu'un parle.
            let kind = AudioClientProperties { cbSize: size_of::<AudioClientProperties>() as u32, eCategory: AudioCategory_GameChat, ..Default::default() };
            client.SetClientProperties(&kind)?;
            client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_EVENTCALLBACK | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
                BUFFER,
                0,
                &format,
                None,
            )?;
            let stream = Stream { client, ready: CreateEventW(None, false, false, None)? };
            stream.client.SetEventHandle(stream.ready)?;
            Ok((stream, id))
        }
    }

    fn wait(&self) {
        // SAFETY : notre événement, vivant tant que le flux l'est.
        unsafe { WaitForSingleObject(self.ready, WAKE_MS) };
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        // SAFETY : le flux s'arrête avant que son événement ne se ferme.
        unsafe {
            let _ = self.client.Stop();
            let _ = CloseHandle(self.ready);
        }
    }
}

/// Ce que se partagent un appareil et son fil.
#[derive(Default)]
struct Shared {
    stop: AtomicBool,
    /// Il y en a un autre à prendre : le flux se rouvre.
    again: AtomicBool,
    state: Mutex<State>,
    /// Celui qui est ouvert.
    opened: Mutex<Option<String>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Shared {
    fn goes(&self) -> bool {
        !self.stop.load(Relaxed) && !self.again.swap(false, Relaxed)
    }

    fn open(&self, way: Way, name: &str, channels: u16) -> Result<Stream> {
        *lock(&self.opened) = None;
        let (stream, id) = Stream::open(way, name, channels)?;
        *lock(&self.opened) = Some(id);
        Ok(stream)
    }
}

/// Un appareil et son fil. Il s'arrête avec cette valeur.
pub struct Running {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl Running {
    pub fn state(&self) -> State {
        lock(&self.shared.state).clone()
    }

    /// Celui qui est ouvert ; rien : il s'ouvre, ou il manque.
    pub fn opened(&self) -> Option<String> {
        lock(&self.shared.opened).clone()
    }

    /// Il reprend l'appareil voulu en ce moment ([`wanted`]).
    pub fn reopen(&self) {
        self.shared.again.store(true, Relaxed);
    }

    /// `turn` : un flux ouvert, jusqu'à l'arrêt ou l'erreur. Une erreur se dit, puis on réessaie.
    fn start(name: &str, mut turn: impl FnMut(&Shared) -> Result<()> + Send + 'static) -> std::io::Result<Running> {
        let shared = Arc::new(Shared::default());
        let ours = shared.clone();
        let thread = std::thread::Builder::new().name(name.to_owned()).spawn(move || {
            let _com = Com::enter();
            let mut task = 0;
            // SAFETY : ce fil passe parmi ceux du son, et en ressort plus bas.
            let sooner = unsafe { AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut task) };
            while !ours.stop.load(Relaxed) {
                if let Err(e) = turn(&ours) {
                    *lock(&ours.state) = if e.code() == E_ACCESSDENIED { State::Forbidden } else { State::Missing(e.message()) };
                    // L'arrêt le réveille.
                    std::thread::park_timeout(RETRY);
                }
            }
            if let Ok(h) = sooner {
                // SAFETY : rendu par l'appel d'en haut, sur ce fil.
                let _ = unsafe { AvRevertMmThreadCharacteristics(h) };
            }
        })?;
        Ok(Running { shared, thread: Some(thread) })
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.shared.stop.store(true, Relaxed);
        if let Some(t) = self.thread.take() {
            t.thread().unpark();
            let _ = t.join();
        }
    }
}

/// Le micro de ce nom : `heard` reçoit chaque trame pleine, sur le fil du micro. Il ne doit ni attendre ni bloquer.
pub fn microphone(name: String, mut heard: impl FnMut(&[f32; FRAME]) + Send + 'static) -> std::io::Result<Running> {
    Running::start("voix-micro", move |shared| {
        let stream = shared.open(Way::Microphone, &name, 1)?;
        // Rien ne reste d'une ouverture précédente : ce serait un autre moment.
        let (mut frame, mut filled, mut given) = ([0.0f32; FRAME], 0, Instant::now());
        // SAFETY : les paquets de Windows, lus entre `GetBuffer` et `ReleaseBuffer`, jamais au-delà de leur nombre.
        unsafe {
            let reader: IAudioCaptureClient = stream.client.cast::<IAudioClient>()?.GetService()?;
            stream.client.Start()?;
            *lock(&shared.state) = State::Running;
            while shared.goes() && given.elapsed() < DEAD {
                stream.wait();
                while !shared.stop.load(Relaxed) && reader.GetNextPacketSize()? > 0 {
                    if given.elapsed() > TORN {
                        filled = 0;
                    }
                    let (mut data, mut count, mut flags) = (std::ptr::null_mut(), 0, 0);
                    reader.GetBuffer(&mut data, &mut count, &mut flags, None, None)?;
                    let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null();
                    for i in 0..count as usize {
                        frame[filled] = if silent { 0.0 } else { *data.cast::<f32>().add(i) };
                        filled += 1;
                        if filled == FRAME {
                            heard(&frame);
                            filled = 0;
                        }
                    }
                    reader.ReleaseBuffer(count)?;
                    given = Instant::now();
                }
            }
        }
        Ok(())
    })
}

/// Le casque de ce nom : `next` remplit la trame suivante, pour les deux oreilles, sur le fil du casque. Il ne doit ni attendre ni bloquer.
pub fn headphones(name: String, mut next: impl FnMut(&mut [[f32; 2]; FRAME]) + Send + 'static) -> std::io::Result<Running> {
    Running::start("voix-casque", move |shared| {
        let stream = shared.open(Way::Headphones, &name, 2)?;
        let (mut frame, mut used, mut taken) = ([[0.0f32; 2]; FRAME], FRAME, Instant::now());
        // SAFETY : la place donnée par Windows, remplie en entier entre `GetBuffer` et `ReleaseBuffer`.
        unsafe {
            let room = stream.client.GetBufferSize()?;
            let writer: IAudioRenderClient = stream.client.cast::<IAudioClient>()?.GetService()?;
            stream.client.Start()?;
            *lock(&shared.state) = State::Running;
            while shared.goes() && taken.elapsed() < DEAD {
                stream.wait();
                let free = room - stream.client.GetCurrentPadding()?;
                if free == 0 {
                    continue;
                }
                let out = writer.GetBuffer(free)?.cast::<[f32; 2]>();
                for i in 0..free as usize {
                    if used == FRAME {
                        next(&mut frame);
                        used = 0;
                    }
                    out.add(i).write(frame[used]);
                    used += 1;
                }
                writer.ReleaseBuffer(free, 0)?;
                taken = Instant::now();
            }
        }
        Ok(())
    })
}
