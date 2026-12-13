//! Un message au joueur, dans une fenêtre à nous. Jamais `MessageBoxW` : un moteur prend pour celle du jeu la première fenêtre
//! visible du processus dont la classe ne commence pas par « Macca » (`bridge-host`), et le jeu s'affichait dans la boîte.

use std::mem::zeroed;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    COLOR_WINDOW, CreateFontIndirectW, DT_CALCRECT, DT_NOPREFIX, DT_WORDBREAK, DeleteObject, DrawTextW, GetDC, GetSysColorBrush, ReleaseDC,
    SelectObject,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, BS_DEFPUSHBUTTON, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, GetSystemMetrics,
    IDC_ARROW, IDI_WARNING, IDOK, IsDialogMessageW, LoadCursorW, LoadIconW, NONCLIENTMETRICSW, PostQuitMessage, RegisterClassW, SM_CXSCREEN,
    SM_CYSCREEN, SPI_GETNONCLIENTMETRICS, SW_SHOW, SendMessageW, SetForegroundWindow, ShowWindow, SystemParametersInfoW, TranslateMessage, WM_CLOSE, WM_COMMAND,
    WM_CTLCOLORSTATIC, WM_DESTROY, WM_SETFONT, WNDCLASSW, WS_CAPTION, WS_CHILD, WS_EX_DLGMODALFRAME, WS_EX_TOPMOST, WS_POPUP, WS_SYSMENU,
    WS_TABSTOP, WS_VISIBLE,
};
use windows_sys::w;

const STYLE: u32 = WS_POPUP | WS_CAPTION | WS_SYSMENU;
const EX_STYLE: u32 = WS_EX_DLGMODALFRAME | WS_EX_TOPMOST;
/// Le `&` d'un texte n'est pas un raccourci.
const SS_NOPREFIX: u32 = 0x80;

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: la fenêtre et les valeurs que Windows nous donne, rendues telles quelles.
    unsafe {
        match message {
            // Le bouton, Entrée ou Échap.
            WM_COMMAND | WM_CLOSE => {
                DestroyWindow(window);
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            WM_CTLCOLORSTATIC => GetSysColorBrush(COLOR_WINDOW) as LRESULT,
            _ => DefWindowProcW(window, message, w, l),
        }
    }
}

/// Affiche `text` et attend que le joueur le ferme. Sur un fil à soi.
pub fn show(title: &str, text: &str) {
    let wide = |t: &str| t.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let (title, text) = (wide(title), wide(text));
    // SAFETY: des textes finis par zéro, vivants jusqu'à la fin ; la fenêtre et ce qu'elle contient sont à ce fil.
    unsafe {
        let module = GetModuleHandleW(null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: module,
            hIcon: LoadIconW(null_mut(), IDI_WARNING),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: GetSysColorBrush(COLOR_WINDOW),
            lpszClassName: w!("MaccaNotice"),
            ..zeroed()
        };
        RegisterClassW(&class);
        // La police des messages de Windows, qui donne aussi l'échelle.
        let mut metrics = NONCLIENTMETRICSW { cbSize: size_of::<NONCLIENTMETRICSW>() as u32, ..zeroed() };
        SystemParametersInfoW(SPI_GETNONCLIENTMETRICS, metrics.cbSize, (&raw mut metrics).cast(), 0);
        let font = CreateFontIndirectW(&metrics.lfMessageFont);
        let unit = metrics.lfMessageFont.lfHeight.abs().max(12);
        let mut area = RECT { right: unit * 36, ..zeroed() };
        let dc = GetDC(null_mut());
        let before = SelectObject(dc, font);
        DrawTextW(dc, text.as_ptr(), -1, &mut area, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX);
        SelectObject(dc, before);
        ReleaseDC(null_mut(), dc);

        let margin = unit * 2;
        let (button_width, button_height) = (unit * 8, unit * 2 + unit / 4);
        let (width, height) = (area.right.max(button_width) + margin * 2, area.bottom + margin * 3 + button_height);
        let mut frame = RECT { right: width, bottom: height, ..zeroed() };
        AdjustWindowRectEx(&mut frame, STYLE, 0, EX_STYLE);
        let (outer_width, outer_height) = (frame.right - frame.left, frame.bottom - frame.top);
        let (x, y) = ((GetSystemMetrics(SM_CXSCREEN) - outer_width) / 2, (GetSystemMetrics(SM_CYSCREEN) - outer_height) / 2);
        let window = CreateWindowExW(EX_STYLE, w!("MaccaNotice"), title.as_ptr(), STYLE, x, y, outer_width, outer_height, null_mut(), null_mut(), module, null());
        if window.is_null() {
            tracing::warn!(target: "macca_bridge", "message au joueur : pas de fenêtre ({})", std::io::Error::last_os_error());
            return;
        }
        let child = |class, text, style: u32, [x, y, width, height]: [i32; 4], id: i32| {
            let child = CreateWindowExW(0, class, text, WS_CHILD | WS_VISIBLE | style, x, y, width, height, window, id as usize as _, module, null());
            SendMessageW(child, WM_SETFONT, font as usize, 1);
        };
        child(w!("STATIC"), text.as_ptr(), SS_NOPREFIX, [margin, margin, area.right, area.bottom], 0);
        let button = [width - margin - button_width, height - margin - button_height, button_width, button_height];
        child(w!("BUTTON"), w!("OK"), WS_TABSTOP | BS_DEFPUSHBUTTON as u32, button, IDOK);
        ShowWindow(window, SW_SHOW);
        SetForegroundWindow(window);
        let mut message = zeroed();
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            if IsDialogMessageW(window, &message) == 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        DeleteObject(font);
    }
}

#[cfg(test)]
mod tests {
    /// À regarder : `cargo test -p macca-bridge notice -- --ignored`, puis fermer la fenêtre.
    #[test]
    #[ignore = "opens a window"]
    fn a_notice_is_read_and_closed() {
        macca_locales::initialize(None);
        super::show(
            macca_locales::text("macca.multiplayer.title"),
            &format!("{}\n\n{}", macca_locales::text("macca.multiplayer.refusal.bridge"), macca_locales::format("macca.multiplayer.reason", &[&"macca-game.dll"])),
        );
    }
}
