//! `macca-game.dll`, l'accès au jeu : cherchée à côté de ce pont, chargée une fois, jamais déchargée.

use std::os::windows::ffi::OsStrExt;

use macca_game_api::client;
use macca_game_api::contract::Offer;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

const NAME: &str = "macca-game.dll";

/// La charge et y branche le pont ; l'erreur se lit telle quelle dans le journal.
pub fn load() -> Result<(), String> {
    let path = crate::multiplayer::dll_folder().ok_or("cannot find the folder of this bridge")?.join(NAME);
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    // SAFETY: un chemin fini par zéro ; la DLL est la nôtre et reste chargée.
    unsafe {
        let module = LoadLibraryW(wide.as_ptr());
        if module.is_null() {
            return Err(format!("{NAME} not loaded: {}", std::io::Error::last_os_error()));
        }
        let door = GetProcAddress(module, c"macca_game".as_ptr().cast()).ok_or("macca-game.dll is not the one this bridge expects")?;
        let door: extern "C" fn() -> *const Offer = std::mem::transmute(door);
        client::connect(&*door()).map_err(|why| why.to_string())
    }
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;
    use std::time::Instant;

    use macca_game_api::client::{engine, game, memory, script};

    /// Avec une `macca-game.dll` posée à côté de l'essai (`cargo test --no-default-features -- --ignored game_dll`).
    #[test]
    #[ignore = "needs macca-game.dll next to the test"]
    fn the_dll_loads_and_answers() {
        // Son journal arrive dans le nôtre.
        let _ = tracing_subscriber::fmt().with_writer(std::io::stderr).try_init();
        super::load().unwrap();
        assert_eq!(game::coords([1, 2]), None, "pas de jeu : du vide");
        assert_eq!(game::presence([1, 2]), None, "aucune réponse du moteur hors jeu");
        assert_eq!(memory::read_memory((&7u32 as *const u32) as u64, 4), Some(vec![7, 0, 0, 0]));
        // SAFETY : ce processus n'est pas le jeu : rien n'est posé.
        assert!(!unsafe { macca_game_api::client::attach(0x1000, 0x1000, None) });
        script::every_turn(|| {});
        time("le numéro de l'image", engine::frame_number);
        time("une place", || game::coords(black_box([1, 2])));
        time("huit octets lus (une liste)", || memory::read_memory(black_box(&7u64) as *const u64 as u64, 8));
    }

    fn time<R>(what: &str, f: impl Fn() -> R) {
        let start = Instant::now();
        for _ in 0..1_000_000 {
            black_box(f());
        }
        eprintln!("{what} : {:.1} ns", start.elapsed().as_nanos() as f64 / 1e6);
    }
}
