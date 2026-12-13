//! Une image du pont au format MNUI (celui de macca-nui), dans notre mémoire, prêtée au moteur : un en-tête de 64
//! octets (0 « MNUI », 4 version, 8 largeur, 12 hauteur, 16 numéro d'image impair pendant l'écriture, 24 pas des
//! lignes, 28 vide, 32 et 36 les lignes changées), puis les pixels BGRA prémultipliés.

use std::sync::atomic::{AtomicU64, Ordering};

const HEADER: usize = 64;
const MAGIC: u32 = u32::from_le_bytes(*b"MNUI");

pub struct Picture {
    /// En mots de 8 octets : l'en-tête aligné pour le numéro.
    words: Vec<u64>,
    pub width: u32,
    pub height: u32,
    pitch: u32,
    number: u64,
}

impl Picture {
    pub fn new(width: u32, height: u32) -> Picture {
        let pitch = width * 4;
        let bytes = HEADER + pitch as usize * height as usize;
        let mut p = Picture { words: vec![0; bytes.div_ceil(8)], width, height, pitch, number: 0 };
        p.word(0, MAGIC);
        p.word(4, 1);
        p.word(8, width);
        p.word(12, height);
        p.word(24, pitch);
        p.word(28, 1);
        p
    }

    /// L'adresse et la longueur de l'image, en-tête compris, pour le moteur.
    pub fn memory(&self) -> (*const u8, usize) {
        (self.words.as_ptr().cast(), HEADER + self.pitch as usize * self.height as usize)
    }

    fn word(&mut self, at: usize, value: u32) {
        let bytes: &mut [u8] = bytemuck_bytes(&mut self.words);
        bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }

    fn store_number(&self) {
        // SAFETY: 8 octets alignés de l'en-tête, lus par le moteur de la même façon.
        unsafe { &*(self.words.as_ptr().cast::<u8>().add(16) as *const AtomicU64) }.store(self.number, Ordering::Release);
    }

    /// Écrit une nouvelle image : `paint` reçoit les pixels (lignes de `width * 4` octets) ; `rows` : les lignes
    /// changées, `empty` : rien de visible.
    pub fn write(&mut self, rows: (u32, u32), empty: bool, paint: impl FnOnce(&mut [u8])) {
        self.number += 1;
        self.store_number();
        let pixels = &mut bytemuck_bytes(&mut self.words)[HEADER..HEADER + self.pitch as usize * self.height as usize];
        paint(pixels);
        self.word(28, u32::from(empty));
        self.word(32, rows.0.min(self.height));
        self.word(36, rows.1.min(self.height));
        self.number += 1;
        self.store_number();
    }
}

fn bytemuck_bytes(words: &mut [u64]) -> &mut [u8] {
    // SAFETY: des octets vus dans des mots à nous, sans autre emprunt.
    unsafe { std::slice::from_raw_parts_mut(words.as_mut_ptr().cast(), words.len() * 8) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_and_numbers() {
        let mut p = Picture::new(4, 2);
        let (address, len) = p.memory();
        assert_eq!(len, 64 + 32);
        assert_eq!(address as usize % 8, 0);
        p.write((0, 2), false, |px| px.fill(0xFF));
        // SAFETY: notre propre image, relue comme le moteur la lit.
        let read = |at: usize| unsafe { (p.memory().0.add(at) as *const u32).read() };
        assert_eq!(read(0), MAGIC);
        assert_eq!((read(8), read(12), read(24), read(28)), (4, 2, 16, 0));
        assert_eq!(read(16), 2, "un numéro pair après l'écriture");
        assert_eq!((read(32), read(36)), (0, 2));
    }
}
