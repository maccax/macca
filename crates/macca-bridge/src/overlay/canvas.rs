//! Une image en mémoire où Windows écrit du texte : la console F8 et le panneau resmon s'y peignent avant d'être posés
//! sur l'image du jeu. Un pixel : bleu, vert, rouge, opacité ; la première ligne est celle du haut.

use std::cell::RefCell;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::SIZE;
use windows_sys::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection, CreateFontW, DEFAULT_CHARSET,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, FW_NORMAL, GB2312_CHARSET, GdiFlush, GetTextExtentExPointW, HBITMAP, HDC, HFONT, HGDIOBJ,
    SelectObject, SetBkMode, SetTextColor, TRANSPARENT, TextOutW,
};

/// Une couleur : rouge, vert, bleu.
pub type Rgb = (u8, u8, u8);

/// Les couleurs de Macca (celles du lanceur, `macca-ui`).
pub mod theme {
    use super::Rgb;
    pub const BG: Rgb = (0x16, 0x15, 0x1b);
    pub const BORDER: Rgb = (0x2f, 0x2c, 0x37);
    pub const DIVIDER: Rgb = (0x27, 0x25, 0x2e);
    pub const SELECTION: Rgb = (0x34, 0x31, 0x3c);
    pub const TEXT: Rgb = (0xf3, 0xf1, 0xf6);
    pub const MUTED: Rgb = (0xa1, 0x9c, 0xab);
    pub const ACCENT: Rgb = (0xfd, 0x8a, 0xb4);
    pub const ERROR: Rgb = (0xff, 0x85, 0x85);
}

/// L'agrandissement des panneaux : 1 pour une image de 923 lignes, plus grand avec elle (borné pour rester lisible).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale(f32);

impl Scale {
    pub fn for_picture(height: u32) -> Scale {
        Scale((height as f32 / 923.0).clamp(0.95, 2.75))
    }

    /// Une longueur de `base` points, en pixels.
    pub fn px(self, base: u32) -> u32 {
        (base as f32 * self.0).round() as u32
    }

    /// La police des panneaux à `base` points ; jamais plus petite que 8 pixels, illisible en dessous.
    pub fn font(self, base: u32) -> Font {
        Font(self.px(base).max(8))
    }

    /// L'épaisseur d'un trait : un pixel de plus à chaque doublement.
    pub fn line(self) -> u32 {
        (self.0 as u32).max(1)
    }
}

/// La police à chasse fixe des panneaux, par sa hauteur en pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Font(u32);

/// Les polices de Windows déjà faites sur ce fil, les plus récentes à la fin. Une console n'en montre que deux ou trois.
struct Fonts(Vec<(Font, bool, HFONT)>);

const FONTS_KEPT: usize = 8;

thread_local! {
    static FONTS: RefCell<Fonts> = const { RefCell::new(Fonts(Vec::new())) };
}

impl Fonts {
    /// `han` : pour un texte chinois, que Consolas n'a pas. Nulle si Windows n'en fait plus (il garde alors la sienne).
    fn get(&mut self, font: Font, han: bool) -> HFONT {
        if let Some(i) = self.0.iter().position(|&(f, h, _)| (f, h) == (font, han)) {
            return self.0[i].2;
        }
        if self.0.len() == FONTS_KEPT {
            // SAFETY: faite ci-dessous ; aucune toile ne la garde choisie entre deux textes.
            unsafe { DeleteObject(self.0.remove(0).2) };
        }
        let (name, charset) = if han { ("Microsoft YaHei UI\0", GB2312_CHARSET) } else { ("Consolas\0", DEFAULT_CHARSET) };
        let name: Vec<u16> = name.encode_utf16().collect();
        // Une hauteur négative est celle des lettres, sans l'interligne.
        let height = -(font.0 as i32);
        // SAFETY: `name` finit par un zéro et vit pendant l'appel.
        let made = unsafe {
            let (weight, quality) = (FW_NORMAL as i32, u32::from(ANTIALIASED_QUALITY));
            CreateFontW(height, 0, 0, 0, weight, 0, 0, 0, u32::from(charset), 0, 0, quality, 0, name.as_ptr())
        };
        if !made.is_null() {
            self.0.push((font, han, made));
        }
        made
    }
}

impl Drop for Fonts {
    fn drop(&mut self) {
        for (_, _, font) in self.0.drain(..) {
            // SAFETY: faites par `get`, plus choisies nulle part.
            unsafe { DeleteObject(font) };
        }
    }
}

/// Un texte prêt pour Windows : ses unités UTF-16, et s'il est chinois.
struct Written {
    units: Vec<u16>,
    han: bool,
}

impl Written {
    fn new(text: &str) -> Written {
        Written { units: text.encode_utf16().collect(), han: text.contains(|c: char| matches!(c, '㐀'..='鿿')) }
    }

    fn count(&self) -> i32 {
        self.units.len() as i32
    }
}

pub struct Canvas {
    dc: HDC,
    bitmap: HBITMAP,
    /// Ce que le contexte portait avant notre image, à lui rendre avant de le détruire.
    first: HGDIOBJ,
    memory: *mut u8,
    pub width: u32,
    pub height: u32,
}

impl Canvas {
    pub fn new(width: u32, height: u32) -> Option<Canvas> {
        let (w, h) = (i32::try_from(width).ok()?, i32::try_from(height).ok()?);
        if w == 0 || h == 0 {
            return None;
        }
        let shape = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h, // négative : de haut en bas
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut memory = null_mut();
        // SAFETY: des objets neufs, rendus par `drop` ; `memory` reçoit l'adresse des pixels, qui vivent avec l'image.
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            let bitmap = CreateDIBSection(dc, &shape, DIB_RGB_COLORS, &mut memory, null_mut(), 0);
            if dc.is_null() || bitmap.is_null() {
                DeleteObject(bitmap);
                DeleteDC(dc);
                return None;
            }
            let first = SelectObject(dc, bitmap);
            SetBkMode(dc, TRANSPARENT as i32);
            Some(Canvas { dc, bitmap, first, memory: memory.cast(), width, height })
        }
    }

    fn len(&self) -> usize {
        4 * self.width as usize * self.height as usize
    }

    /// Les pixels, une fois que Windows a fini d'écrire.
    pub fn pixels(&self) -> &[u8] {
        // SAFETY: la mémoire de l'image, de cette taille (`new`).
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts(self.memory, self.len())
        }
    }

    pub fn clear(&mut self, colour: Rgb) {
        self.fill_rect(0, 0, self.width, self.height, colour);
    }

    /// Remplit les colonnes `x0..x1` des lignes `y0..y1` ; ce qui dépasse de l'image est laissé.
    pub fn fill_rect(&mut self, x0: u32, y0: u32, x1: u32, y1: u32, (r, g, b): Rgb) {
        let columns = x0.min(self.width) as usize..x1.min(self.width) as usize;
        if columns.is_empty() {
            return;
        }
        // SAFETY: comme `pixels`, et à nous seuls (`&mut self`).
        let pixels = unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.memory, self.len())
        };
        let lines = pixels.chunks_exact_mut(4 * self.width as usize);
        for line in lines.take(y1 as usize).skip(y0 as usize) {
            line[4 * columns.start..4 * columns.end].as_chunks_mut().0.fill([b, g, r, 0xFF]);
        }
    }

    /// Fait `work` avec la police choisie dans le contexte.
    fn with_font<R>(&self, font: Font, han: bool, work: impl FnOnce(HDC) -> R) -> R {
        FONTS.with_borrow_mut(|fonts| {
            let font = fonts.get(font, han);
            // SAFETY: notre contexte ; la police n'y reste pas, elle peut être détruite entre deux textes.
            unsafe {
                let usual = if font.is_null() { null_mut() } else { SelectObject(self.dc, font) };
                let out = work(self.dc);
                if !usual.is_null() {
                    SelectObject(self.dc, usual);
                }
                out
            }
        })
    }

    /// Mesure un texte : sa taille, et combien de ses unités tiennent dans `room` pixels.
    fn measure(&self, text: &Written, font: Font, room: i32) -> (SIZE, usize) {
        let (mut size, mut fit) = (SIZE::default(), 0);
        self.with_font(font, text.han, |dc| {
            // SAFETY: `count` unités lues, les réponses dans nos variables.
            unsafe { GetTextExtentExPointW(dc, text.units.as_ptr(), text.count(), room, &mut fit, null_mut(), &mut size) }
        });
        (size, fit as usize)
    }

    /// La hauteur d'une ligne de texte.
    pub fn line_height(&self, font: Font) -> i32 {
        self.measure(&Written::new("Hg"), font, 0).0.cy.max(1)
    }

    pub fn text_width(&self, text: &str, font: Font) -> i32 {
        if text.is_empty() { 0 } else { self.measure(&Written::new(text), font, 0).0.cx }
    }

    /// Le plus long début de `text` qui tient dans `room` pixels.
    pub fn fitted<'a>(&self, text: &'a str, font: Font, room: i32) -> &'a str {
        if text.is_empty() || room <= 0 {
            return "";
        }
        let (_, fit) = self.measure(&Written::new(text), font, room);
        // Des unités UTF-16 aux octets : un caractère coupé en deux ne compte pas.
        let mut units = 0;
        let bytes = text.chars().take_while(|c| {
            units += c.len_utf16();
            units <= fit
        });
        &text[..bytes.map(char::len_utf8).sum()]
    }

    /// Écrit `text`, son coin haut gauche en `(x, y)`.
    pub fn text(&mut self, x: i32, y: i32, text: &str, font: Font, (r, g, b): Rgb) {
        let text = Written::new(text);
        self.with_font(font, text.han, |dc| {
            // SAFETY: `count` unités lues ; Windows coupe ce qui sort de l'image.
            unsafe {
                SetTextColor(dc, u32::from_le_bytes([r, g, b, 0]));
                TextOutW(dc, x, y, if text.units.is_empty() { null() } else { text.units.as_ptr() }, text.count());
            }
        });
    }

    /// Comme [`Canvas::text`], mais `right` est son bord droit.
    pub fn text_right(&mut self, right: i32, y: i32, text: &str, font: Font, colour: Rgb) {
        self.text(right - self.text_width(text, font), y, text, font, colour);
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: les objets de `new` ; l'image ne se détruit qu'une fois sortie du contexte.
        unsafe {
            SelectObject(self.dc, self.first);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lit(c: &Canvas) -> usize {
        c.pixels().as_chunks::<4>().0.iter().filter(|p| p[2] > 0x80).count()
    }

    #[test]
    fn a_canvas_takes_text() {
        let mut c = Canvas::new(200, 40).expect("une toile");
        c.clear(theme::BG);
        let font = Font(16);
        let w = c.text_width("abcdef", font);
        assert!(w > 0);
        assert_eq!(c.fitted("abcdef", font, w / 2).len(), 3);
        assert_eq!((c.fitted("abc", font, 0), c.fitted("abc", font, 10_000), c.text_width("", font)), ("", "abc", 0));
        assert_eq!(lit(&c), 0);
        c.text(2, 2, "abc", font, theme::TEXT);
        assert!(lit(&c) > 0, "le texte a peint des pixels clairs");
        assert!(c.pixels().as_chunks::<4>().0.iter().all(|p| p[3] == 0xFF || p[3] == 0));
    }

    #[test]
    fn a_cut_never_splits_a_character() {
        let c = Canvas::new(10, 10).expect("une toile");
        let (text, font) = ("aé漢😀b", Font(16));
        let whole = c.text_width(text, font);
        for room in 0..=whole + 1 {
            assert!(text.starts_with(c.fitted(text, font, room)));
        }
        assert_eq!(c.fitted(text, font, whole + 1), text);
    }

    #[test]
    fn a_rectangle_stays_in_the_picture() {
        let mut c = Canvas::new(4, 3).expect("une toile");
        c.clear((0, 0, 0));
        c.fill_rect(2, 1, 99, 99, (0xFF, 0x10, 0x20));
        c.fill_rect(9, 0, 12, 3, (0xFF, 0xFF, 0xFF));
        c.fill_rect(3, 2, 1, 1, (0xFF, 0xFF, 0xFF));
        let red: Vec<usize> = (0..12).filter(|i| c.pixels()[4 * i..4 * i + 4] == [0x20, 0x10, 0xFF, 0xFF]).collect();
        assert_eq!(red, [6, 7, 10, 11]);
    }

    #[test]
    fn fonts_are_kept_then_forgotten() {
        let c = Canvas::new(10, 10).expect("une toile");
        for px in 8..8 + 3 * FONTS_KEPT as u32 {
            assert!(c.text_width("a", Font(px)) > 0);
            assert!(FONTS.with_borrow(|f| f.0.len()) <= FONTS_KEPT);
        }
    }

    #[test]
    fn the_scale_follows_the_picture() {
        let at = |height| {
            let s = Scale::for_picture(height);
            (s.px(12), s.font(15), s.line())
        };
        assert_eq!([at(720), at(1080), at(1440), at(2160), at(4320)], [
            (11, Font(14), 1),
            (14, Font(18), 1),
            (19, Font(23), 1),
            (28, Font(35), 2),
            (33, Font(41), 2),
        ]);
    }
}
