//! Les DLL fermées, cherchées à côté de ce pont, chargées une fois, jamais déchargées : `macca-game.dll`, l'accès au jeu, et des DLL de
//! données. Seuls les noms écrits ici se chargent.

use std::ffi::CStr;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::sync::OnceLock;

use macca_game_api::client::{self, Refusal};
use macca_game_api::contract::Offer;
use macca_resources::compat::{self, Compat};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

type Connect = unsafe fn(&Offer) -> Result<(), Refusal>;

const GAME: (&str, &CStr, Connect) = ("macca-game.dll", c"macca_game", client::connect);
/// Facultatives : sans l'une d'elles, ou d'une autre version, ses fonctions rendent du vide et le jeu continue.
const DATA: [(&str, &CStr, Connect); 2] =
    [("macca-scripts.dll", c"macca_scripts", client::connect_scripts), ("macca-events.dll", c"macca_events", client::connect_events)];

/// Les charge et y branche le pont ; l'erreur de l'accès au jeu se lit telle quelle dans le journal.
pub fn load() -> Result<(), String> {
    let folder = crate::multiplayer::dll_folder().ok_or("cannot find the folder of this bridge")?;
    open(&folder, GAME)?;
    for data in DATA {
        if let Err(why) = open(&folder, data) {
            tracing::warn!(target: "macca_bridge", "{why} : le jeu continue sans ses données");
        }
    }
    if let Err(why) = open_compat(&folder) {
        tracing::info!(target: "macca_bridge", "{why} : les fonctions du jeu précédent qu'elle apporte n'existent pas");
    }
    Ok(())
}

/// `macca-compat.dll`, facultative.
static COMPAT: OnceLock<&'static Compat> = OnceLock::new();

pub fn compat() -> Option<&'static Compat> {
    COMPAT.get().copied()
}

fn open_compat(folder: &Path) -> Result<(), String> {
    const NAME: &str = "macca-compat.dll";
    // SAFETY : la DLL est la nôtre et reste chargée ; ce qu'elle rend est fixe.
    let offered = unsafe {
        let door: compat::Door = std::mem::transmute(door(folder, NAME, c"macca_compat")?);
        &*door()
    };
    if offered.version != compat::VERSION {
        return Err(format!("{NAME}: version {} instead of {}", offered.version, compat::VERSION));
    }
    let _ = COMPAT.set(offered);
    Ok(())
}

/// Charge cette DLL et y cherche la fonction qu'elle exporte.
fn door(folder: &Path, name: &str, door: &CStr) -> Result<unsafe extern "system" fn() -> isize, String> {
    let wide: Vec<u16> = folder.join(name).as_os_str().encode_wide().chain([0]).collect();
    // SAFETY: un chemin entier, fini par zéro.
    unsafe {
        let module = LoadLibraryW(wide.as_ptr());
        if module.is_null() {
            return Err(format!("{name} not loaded: {}", std::io::Error::last_os_error()));
        }
        GetProcAddress(module, door.as_ptr().cast()).ok_or_else(|| format!("{name} is not the one this bridge expects"))
    }
}

fn open(folder: &Path, (name, exported, connect): (&str, &CStr, Connect)) -> Result<(), String> {
    let door = door(folder, name, exported)?;
    // SAFETY: la DLL est la nôtre et reste chargée.
    unsafe {
        let door: extern "C" fn() -> *const Offer = std::mem::transmute(door);
        connect(&*door()).map_err(|why| format!("{name}: {why}"))
    }
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;
    use std::time::Instant;

    use macca_game_api::client::{engine, event_shapes, game, memory, script, scripts};

    /// Avec les trois DLL posées à côté de l'essai (`cargo test --no-default-features -- --ignored game_dll`).
    #[test]
    #[ignore = "needs the built parts next to the test"]
    fn the_dll_loads_and_answers() {
        // Son journal arrive dans le nôtre.
        let _ = tracing_subscriber::fmt().with_writer(std::io::stderr).try_init();
        assert!(scripts::family("races").is_empty() && event_shapes::kinds("", true).is_empty(), "pas encore chargées : du vide");
        super::load().unwrap();
        assert!(scripts::family("races").len() > 50 && scripts::family("nothing").is_empty());
        assert!(scripts::libraries().iter().all(|&p| !scripts::needed(p) && !scripts::checked(p)) && !scripts::checked_names().is_empty());
        let entered = macca_game_api::joaat("EVENT_PED_ENTERED_TRANSPORT");
        assert_eq!(event_shapes::kinds("EVENT_PED_ENTERED_TRANSPORT", false), [[entered, 36]]);
        assert_eq!(event_shapes::name(entered), "EVENT_PED_ENTERED_TRANSPORT");
        assert_eq!(event_shapes::read(entered, &[7; 36]).len(), 3);
        assert_eq!(game::coords([1, 2]), None, "pas de jeu : du vide");
        assert_eq!(game::presence([1, 2]), None, "aucune réponse du moteur hors jeu");
        assert_eq!(memory::read_memory((&7u32 as *const u32) as u64, 4), Some(vec![7, 0, 0, 0]));
        // SAFETY : ce processus n'est pas le jeu : rien n'est posé.
        assert!(!unsafe { macca_game_api::client::attach(0x1000, 0x1000, None) });
        script::every_turn(|| {});
        time("le numéro de l'image", engine::frame_number);
        time("une place", || game::coords(black_box([1, 2])));
        time("huit octets lus (une liste)", || memory::read_memory(black_box(&7u64) as *const u64 as u64, 8));
        time("les champs d'un événement", || event_shapes::read(black_box(entered), &[7; 36]));
        assert!(super::open(std::path::Path::new("C:\\absent"), super::DATA[0]).is_err(), "absente : une erreur, pas un arrêt");
    }

    fn time<R>(what: &str, f: impl Fn() -> R) {
        let start = Instant::now();
        for _ in 0..1_000_000 {
            black_box(f());
        }
        eprintln!("{what} : {:.1} ns", start.elapsed().as_nanos() as f64 / 1e6);
    }
}
