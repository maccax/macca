// De faux véhicules, de faux modèles et de fausses images, complets, pour les essais : ceux de `stream.rs`, et ceux du serveur qui les envoie (`include!`, d'où l'absence de `//!`).

/// La première partie d'un faux fichier : des mots posés à leur place, et de quoi en ajouter à la fin.
struct Block(Vec<u8>);
impl Block {
    fn put(&mut self, at: usize, bytes: &[u8]) {
        self.0[at..at + bytes.len()].copy_from_slice(bytes);
    }
    fn point(&mut self, at: usize, to: usize) {
        self.put(at, &(0x5000_0000 + to as u64).to_le_bytes());
    }
    fn room(&mut self, size: usize) -> usize {
        let at = self.0.len();
        self.0.resize((at + size).next_multiple_of(16), 0);
        at
    }
    fn list(&mut self, all: &[usize]) -> usize {
        let at = self.room(8 * all.len().max(1));
        all.iter().enumerate().for_each(|(k, to)| self.point(at + 8 * k, *to));
        at
    }
    fn close(self, version: u8, graphics: &[u8]) -> Vec<u8> {
        let mut f = b"RSC8".to_vec();
        f.extend([version, 0x1f, 0, 0]);
        f.extend((self.0.len() as u32 | u32::from(version) >> 4).to_le_bytes());
        f.extend((graphics.len() as u32 | u32::from(version) & 15).to_le_bytes());
        f.extend(self.0);
        f.extend(graphics);
        f
    }
}

/// Un faux véhicule : son nom, et les triangles de chaque morceau de chacun de ses niveaux de détail.
pub fn vehicle(name: &str, levels: &[&[u32]]) -> Vec<u8> {
    let (mut s, mut graphics) = (Block(vec![0; 0x100]), Vec::new());
    let drawing = s.room(0x100);
    s.point(0x18, drawing);
    let named = s.room(name.len() + 5);
    s.put(named, format!("{name}.#ft").as_bytes());
    s.point(drawing + 0xa8, named);
    for (level, all) in levels.iter().enumerate() {
        let shapes: Vec<usize> = all.iter().map(|triangles| {
            let (shape, link, index) = (s.room(0x60), s.room(0x10), s.room(0x20));
            s.point(shape + 0x40, link);
            s.point(link, index);
            s.put(index + 0x18, &(0x6000_0000 + graphics.len() as u64).to_le_bytes());
            graphics.extend([1u32, *triangles, 0, 0].map(u32::to_le_bytes).concat());
            shape
        }).collect();
        let (list, model) = (s.room(0x10), s.room(0x60));
        let (shapes, models) = (s.list(&shapes), s.list(&[model]));
        s.point(model + 8, shapes);
        s.put(model + 0x10, &(all.len() as u16).to_le_bytes());
        s.point(list, models);
        s.put(list + 8, &1u16.to_le_bytes());
        s.point(drawing + 0x50 + 8 * level, list);
    }
    s.close(0xb1, &graphics)
}

/// Le même véhicule, le premier morceau de son premier niveau marqué dans les huit bits que le jeu se garde.
#[allow(dead_code)]
pub fn vehicle_that_hides(name: &str) -> Vec<u8> {
    let mut file = vehicle(name, &[&[7, 5]]);
    let place = |file: &[u8], at: usize| (u32::from_le_bytes(*file[16 + at..].first_chunk().unwrap()) & 0x0fff_ffff) as usize;
    let list = place(&file, place(&file, 0x18) + 0x50);
    let shape = place(&file, place(&file, place(&file, place(&file, list)) + 8));
    file[16 + shape + 0x30] = 0x6d;
    file
}

/// Un faux dictionnaire de deux modèles (`.zdd`), en 0x40 et 0x120 ; le deuxième a un squelette de dix-sept os, en 0x300, leur nombre écrit en 0x600. Une partie de 4 096 octets, une de 160.
#[allow(dead_code)]
pub fn models() -> Vec<u8> {
    let mut s = Block(vec![0; 0x1000]);
    s.put(0x18, &1u64.to_le_bytes());
    for (at, to) in [(0x08, 0xf00), (0x20, 0xe00), (0x30, 0xe10), (0xe10, 0x40), (0xe18, 0x120), (0x120 + 0x18, 0x300), (0x328, 0x610)] {
        s.point(at, to);
    }
    for (at, value) in [(0x28, 0x1_0002u64), (0x38, 0x1_0002), (0x368, 0x0003_0011_ffff_ffff), (0x600, 17)] {
        s.put(at, &value.to_le_bytes());
    }
    for model in [0x40, 0x120] {
        for at in [0x10, 0x50, 0xa8, 0xb0] {
            s.point(model + at, 0x800);
        }
        // Un nombre quelconque, là où le jeu n'attend pas d'adresse.
        s.put(model + 0xb8, &0xdead_beef_u64.to_le_bytes());
    }
    s.close(0x0e, &[0; 160])
}

/// Un faux dictionnaire d'images : la largeur et la hauteur de chacune, à un octet par point.
pub fn pictures(all: &[(u16, u16)]) -> Vec<u8> {
    named_pictures(&all.iter().map(|size| (0, *size)).collect::<Vec<_>>())
}

/// Le même, avec le code du nom de chaque image, comme le jeu l'écrit : un maillon marqué 5, puis le code. Zéro : une image sans nom.
pub fn named_pictures(all: &[(u64, (u16, u16))]) -> Vec<u8> {
    let mut s = Block(vec![0; 0x40]);
    let own: Vec<usize> = all.iter().map(|(code, (wide, high))| {
        let at = s.room(0x60);
        if *code != 0 {
            let name = s.room(0x10);
            s.put(name, &[(0x5000_0000 + name as u64) | 5, *code].map(u64::to_le_bytes).concat());
            s.point(at + 0x30, name);
        }
        s.put(at + 8, &(u32::from(*wide) * u32::from(*high) / 16).to_le_bytes());
        s.put(at + 0xc, &16u16.to_le_bytes());
        s.put(at + 0x38, &[wide.to_le_bytes(), high.to_le_bytes()].concat());
        at
    }).collect();
    let list = s.list(&own);
    s.point(0x30, list);
    s.put(0x28, &(all.len() as u16).to_le_bytes());
    s.put(0x38, &(all.len() as u16).to_le_bytes());
    s.close(0x0e, &[0; 16])
}
