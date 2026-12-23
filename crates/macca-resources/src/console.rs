//! La console F8 : le journal des ressources et une ligne de saisie, dans une fenêtre Windows à nous, sur son propre
//! fil (`macca-console-f8`), qui ne touche ni l'image ni le fil du jeu. [`add`] n'attend jamais : si le fil de la
//! console tient la liste, la ligne passe par une file de secours.

use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, OnceLock, TryLockError};

/// Les lignes gardées en attente d'affichage.
pub const KEPT_LINES: usize = 2000;

static LINES: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());

struct Fallback {
    send: Sender<String>,
    reception: Mutex<Receiver<String>>,
}

static FALLBACK: OnceLock<Fallback> = OnceLock::new();

fn fallback() -> &'static Fallback {
    FALLBACK.get_or_init(|| {
        let (send, reception) = channel();
        Fallback { send, reception: Mutex::new(reception) }
    })
}

/// Ce que la console appelle quand une ligne est saisie (posé une fois par la couche).
static INPUT: OnceLock<Box<dyn Fn(&str) + Send + Sync>> = OnceLock::new();

/// Dit quoi faire d'une ligne saisie dans la console. Le premier appel gagne.
pub fn at_input(f: impl Fn(&str) + Send + Sync + 'static) {
    let _ = INPUT.set(Box::new(f));
}

fn push(lines: &mut VecDeque<String>, line: String) {
    lines.push_back(line);
    while lines.len() > KEPT_LINES {
        lines.pop_front();
    }
}

/// Ajoute une ligne au journal de la console. N'attend jamais.
pub fn add(line: &str) {
    match LINES.try_lock() {
        Ok(mut l) => push(&mut l, line.to_owned()),
        Err(TryLockError::Poisoned(e)) => push(&mut e.into_inner(), line.to_owned()),
        Err(TryLockError::WouldBlock) => {
            let _ = fallback().send.send(line.to_owned());
        }
    }
    #[cfg(windows)]
    window::wake();
}

/// Une ligne saisie dans la console (la fenêtre, ou celle dessinée dans l'image du jeu) : écrite au journal
/// (« > texte »), puis donnée à la couche. Une ligne vide ne fait rien.
pub fn capture(text: &str) {
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    add(&format!("> {text}"));
    if let Some(f) = INPUT.get() {
        f(text);
    }
}

/// Prend les lignes en attente, dans l'ordre (le fil de la console, ou un essai).
pub fn take() -> Vec<String> {
    let mut lines: Vec<String> = LINES.lock().map(|mut l| l.drain(..).collect()).unwrap_or_default();
    if let Some(s) = FALLBACK.get()
        && let Ok(r) = s.reception.lock()
    {
        lines.extend(r.try_iter());
    }
    lines
}

#[cfg(windows)]
pub use window::toggle;

/// Montre ou cache la console ; `game` : la fenêtre du jeu, à qui rendre la main (0 : inconnue).
#[cfg(not(windows))]
pub fn toggle(_visible: bool, _game: isize) {}

#[cfg(windows)]
mod window {
    use std::sync::Once;
    use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicPtr, Ordering::Relaxed};

    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::CreateFontW;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::SetFocus;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CW_USEDEFAULT, CallWindowProcW, CreateWindowExW, DefWindowProcW, DispatchMessageW, GWLP_WNDPROC, GetClientRect,
        GetMessageW, GetWindowTextLengthW, GetWindowTextW, IDC_ARROW, LoadCursorW, MSG, MoveWindow, PostMessageW,
        RegisterClassExW, SW_HIDE, SW_SHOW, SendMessageW, SetForegroundWindow, SetWindowLongPtrW, SetWindowTextW,
        ShowWindow, TranslateMessage, WM_ACTIVATE, WM_APP, WM_CHAR, WM_CLOSE, WM_KEYDOWN, WM_SETFONT, WM_SIZE,
        WNDCLASSEXW, WNDPROC, WS_BORDER, WS_CHILD, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
        WS_VSCROLL,
    };

    static WINDOW: AtomicPtr<core::ffi::c_void> = AtomicPtr::new(std::ptr::null_mut());
    static JOURNAL: AtomicPtr<core::ffi::c_void> = AtomicPtr::new(std::ptr::null_mut());
    static INPUT: AtomicPtr<core::ffi::c_void> = AtomicPtr::new(std::ptr::null_mut());
    /// La fenêtre du jeu, à qui rendre la main.
    static GAME: AtomicIsize = AtomicIsize::new(0);
    /// La procédure d'origine de la ligne de saisie (sous-classée pour Entrée et F8).
    static ORIGIN_INPUT: AtomicIsize = AtomicIsize::new(0);
    static VISIBLE: AtomicBool = AtomicBool::new(false);
    /// Un message « affiche » est déjà en route : inutile d'en poster un par ligne.
    static REQUEST_DISPLAY: AtomicBool = AtomicBool::new(false);

    const DISPLAY_TEXT: u32 = WM_APP + 1;
    const SHOW_WINDOW: u32 = WM_APP + 2;
    const ES_MULTILINE: u32 = 0x0004;
    const ES_AUTOVSCROLL: u32 = 0x0040;
    const ES_AUTOHSCROLL: u32 = 0x0080;
    const ES_READONLY: u32 = 0x0800;
    const EM_SETSEL: u32 = 0x00B1;
    const EM_REPLACESEL: u32 = 0x00C2;
    const EM_SETLIMITTEXT: u32 = 0x00C5;
    const VK_RETURN: usize = 0x0D;
    const VK_F8: usize = 0x77;

    fn large(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Prévient la fenêtre, si elle existe, qu'il y a des lignes à afficher.
    pub(super) fn wake() {
        let h = WINDOW.load(Relaxed);
        if !h.is_null() && !REQUEST_DISPLAY.swap(true, Relaxed) {
            // SAFETY: un message posté à notre fenêtre (une poignée périmée est refusée par Windows, sans effet).
            unsafe { PostMessageW(h, DISPLAY_TEXT, 0, 0) };
        }
    }

    /// Montre ou cache la console ; `game` : la fenêtre du jeu, à qui rendre la main (0 : inconnue).
    pub fn toggle(visible: bool, game: isize) {
        if game != 0 {
            GAME.store(game, Relaxed);
        }
        static ONCE: Once = Once::new();
        ONCE.call_once(|| {
            if let Err(e) = std::thread::Builder::new().name("macca-console-f8".into()).spawn(thread) {
                tracing::warn!("{}", macca_locales::say("scripts_console_thread", &[&e]));
            }
        });
        VISIBLE.store(visible, Relaxed);
        let h = WINDOW.load(Relaxed);
        if !h.is_null() {
            // SAFETY: un message posté à notre fenêtre.
            unsafe { PostMessageW(h, SHOW_WINDOW, usize::from(visible), 0) };
        }
    }

    /// Cache la console et rend la main au jeu.
    fn return_at_game(h: HWND) {
        VISIBLE.store(false, Relaxed);
        // SAFETY: notre fenêtre, et celle du jeu (une poignée gardée ; périmée, Windows la refuse).
        unsafe {
            ShowWindow(h, SW_HIDE);
            let game = GAME.load(Relaxed);
            if game != 0 {
                SetForegroundWindow(game as HWND);
            }
        }
    }

    fn thread() {
        // SAFETY: création d'une fenêtre et de ses deux champs, puis la boucle de ses messages, sur ce fil.
        unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            let class = large("MaccaConsoleF8");
            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(procedure),
                hInstance: instance,
                hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
                hbrBackground: (5 + 1) as _,
                lpszClassName: class.as_ptr(),
                ..std::mem::zeroed()
            };
            RegisterClassExW(&wc);
            let title = large("F8 Console - Macca Games");
            // Rattachée à la fenêtre du jeu : sans propriétaire, elle passerait pour sa fenêtre principale, et nos
            // scripts de partie croiraient le jeu fermé.
            let h = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                class.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                960,
                360,
                GAME.load(Relaxed) as HWND,
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
            if h.is_null() {
                return;
            }
            let edit = large("EDIT");
            let empty = large("");
            let journal = CreateWindowExW(
                0,
                edit.as_ptr(),
                empty.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_VSCROLL | WS_BORDER | ES_MULTILINE | ES_AUTOVSCROLL | ES_READONLY,
                0,
                0,
                100,
                100,
                h,
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
            let input = CreateWindowExW(
                0,
                edit.as_ptr(),
                empty.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_BORDER | ES_AUTOHSCROLL,
                0,
                0,
                100,
                24,
                h,
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
            let police = large("Consolas");
            let f = CreateFontW(-15, 0, 0, 0, 400, 0, 0, 0, 1 as _, 0 as _, 0 as _, 5 as _, 0x31, police.as_ptr());
            SendMessageW(journal, WM_SETFONT, f as usize, 1);
            SendMessageW(input, WM_SETFONT, f as usize, 1);
            SendMessageW(journal, EM_SETLIMITTEXT, 0, 0);
            let origin = SetWindowLongPtrW(input, GWLP_WNDPROC, procedure_input as *const () as isize);
            ORIGIN_INPUT.store(origin, Relaxed);
            JOURNAL.store(journal, Relaxed);
            INPUT.store(input, Relaxed);
            WINDOW.store(h, Relaxed);
            disposer(h);
            PostMessageW(h, DISPLAY_TEXT, 0, 0);
            if VISIBLE.load(Relaxed) {
                PostMessageW(h, SHOW_WINDOW, 1, 0);
            }
            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    /// Le journal remplit la fenêtre, la ligne de saisie en bas.
    fn disposer(h: HWND) {
        let mut r: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        // SAFETY: nos fenêtres.
        unsafe {
            GetClientRect(h, &mut r);
            let (l, b) = (r.right - r.left, r.bottom - r.top);
            MoveWindow(JOURNAL.load(Relaxed), 0, 0, l, (b - 26).max(0), 1);
            MoveWindow(INPUT.load(Relaxed), 0, (b - 26).max(0), l, 26, 1);
        }
    }

    /// Ajoute les lignes en attente à la fin du journal.
    fn show() {
        REQUEST_DISPLAY.store(false, Relaxed);
        let lines = super::take();
        if lines.is_empty() {
            return;
        }
        let journal = JOURNAL.load(Relaxed);
        let mut text = String::new();
        for l in lines {
            text.push_str(&l);
            text.push_str("\r\n");
        }
        // SAFETY: notre champ de journal.
        unsafe {
            let mut n = GetWindowTextLengthW(journal);
            if n > 400_000 {
                let empty = large("");
                SetWindowTextW(journal, empty.as_ptr());
                n = 0;
            }
            SendMessageW(journal, EM_SETSEL, n as usize, n as isize);
            let t = large(&text);
            SendMessageW(journal, EM_REPLACESEL, 0, t.as_ptr() as isize);
        }
    }

    unsafe extern "system" fn procedure(h: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        match message {
            WM_SIZE => {
                disposer(h);
                0
            }
            DISPLAY_TEXT => {
                show();
                0
            }
            SHOW_WINDOW => {
                // SAFETY: nos fenêtres.
                unsafe {
                    if w != 0 {
                        ShowWindow(h, SW_SHOW);
                        SetForegroundWindow(h);
                        SetFocus(INPUT.load(Relaxed));
                    } else {
                        ShowWindow(h, SW_HIDE);
                    }
                }
                0
            }
            WM_ACTIVATE if w & 0xffff != 0 => {
                // SAFETY: notre champ de saisie.
                unsafe { SetFocus(INPUT.load(Relaxed)) };
                0
            }
            WM_CLOSE => {
                return_at_game(h);
                0
            }
            // SAFETY: la procédure par défaut.
            _ => unsafe { DefWindowProcW(h, message, w, l) },
        }
    }

    unsafe extern "system" fn procedure_input(h: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        match (message, w) {
            (WM_KEYDOWN, VK_RETURN) => {
                let mut buffer = [0u16; 1024];
                // SAFETY: notre champ de saisie et un tampon de sa taille.
                let n = unsafe { GetWindowTextW(h, buffer.as_mut_ptr(), buffer.len() as i32) }.max(0) as usize;
                let text = String::from_utf16_lossy(&buffer[..n]);
                let empty = large("");
                // SAFETY: idem.
                unsafe { SetWindowTextW(h, empty.as_ptr()) };
                super::capture(&text);
                0
            }
            // Pas de bip pour Entrée.
            (WM_CHAR, 0x0D) => 0,
            (WM_KEYDOWN, VK_F8) => {
                return_at_game(WINDOW.load(Relaxed));
                0
            }
            _ => {
                let origin = ORIGIN_INPUT.load(Relaxed);
                // SAFETY: la procédure d'origine du champ (rendue par SetWindowLongPtrW).
                unsafe {
                    let p: WNDPROC = std::mem::transmute::<isize, WNDPROC>(origin);
                    CallWindowProcW(p, h, message, w, l)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un seul essai touche la liste : elle est commune au processus.
    #[test]
    fn guard_last_lines_and_waits_never() {
        let _ = take();
        for i in 0..KEPT_LINES + 10 {
            add(&format!("ligne {i}"));
        }
        let lines = take();
        assert_eq!(lines.len(), KEPT_LINES);
        assert_eq!(lines[0], "ligne 10");
        assert!(take().is_empty());
        // Le verrou tenu par un autre (le fil de la console qui prend ses lignes) : la ligne passe par le secours.
        let held = LINES.lock().unwrap();
        add("pendant");
        drop(held);
        add("après");
        assert_eq!(take(), ["après", "pendant"]);
    }
}
