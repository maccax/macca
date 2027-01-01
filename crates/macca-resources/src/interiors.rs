//! Les intérieurs d'une ressource, dans ses fichiers du jeu : leurs plans (`.ztyp`) et les cartes qui les posent (`.zmap`). Le jeu suit les rangs d'un plan sans les comparer à ses listes, et s'arrête net si une
//! carte pose un intérieur dont il n'a pas le plan : ce qui est faux se dit ici, avant lui.

/// Un fichier de définitions : ses blocs, chacun d'une sorte. Une référence y dit le numéro du bloc, à partir de un, puis la place dans ce bloc.
struct File<'a> {
    blocks: Vec<(u32, &'a [u8])>,
}

/// La première partie d'un fichier commence là, pour le jeu.
const SYSTEM: u64 = 5;
const POSED: u32 = 0x09cc_28be;
const POSED_SIZE: usize = 592;
/// Le plan que cite un intérieur posé, et le nom d'un plan : 64 bits.
const POSED_PLAN: usize = 0x20;
const PLAN: u32 = 0x1050_6455;
const PLAN_SIZE: usize = 544;
const PLAN_NAME: usize = 0x08;
/// Ses objets, ses salles et ses passages ; puis les mêmes, à lire à leur place quand ils ne sont pas vides.
const PARTS: [usize; 3] = [0xc0, 0xd0, 0xe0];
const OTHER_PARTS: [usize; 3] = [0x178, 0x188, 0x198];
const OBJECT: usize = 8;
/// Un objet d'un plan, et le modèle qu'il cite : 64 bits.
const PLACED: u32 = 0xce50_1483;
const PLACED_SIZE: usize = 144;
const PLACED_MODEL: usize = 0x20;
const ROOM: usize = 112;
/// Les objets d'une salle, d'un passage : leurs rangs.
const ROOM_OBJECTS: usize = 0x50;
const PORTAL: usize = 88;
const PORTAL_SIDES: [usize; 2] = [0x08, 0x0c];
const PORTAL_CORNERS: usize = 0x38;
const PORTAL_OBJECTS: usize = 0x48;
const CORNER: usize = 16;
/// Le dehors compris.
const MOST_ROOMS: usize = 31;

fn word<const N: usize>(b: &[u8], at: usize) -> Option<[u8; N]> {
    b.get(at..)?.first_chunk().copied()
}
fn short(b: &[u8], at: usize) -> Option<usize> {
    word(b, at).map(|w| usize::from(u16::from_le_bytes(w)))
}
fn code(b: &[u8], at: usize) -> Option<u32> {
    word(b, at).map(u32::from_le_bytes)
}
fn long(b: &[u8], at: usize) -> Option<u64> {
    word(b, at).map(u64::from_le_bytes)
}

impl<'a> File<'a> {
    fn of(file: &'a [u8]) -> Option<File<'a>> {
        let body = file.get(crate::stream::HEAD..)?;
        let place = |at: usize| long(body, at).filter(|a| a >> 28 == SYSTEM).map(|a| (a & 0x0fff_ffff) as usize);
        let (table, count) = (place(0x38)?, short(body, 0x4c)?);
        let blocks = (0..count).map(|k| {
            let at = table + 16 * k;
            let (start, size) = (place(at + 8)?, code(body, at + 4)? as usize);
            Some((code(body, at)?, body.get(start..start.checked_add(size)?)?))
        });
        Some(File { blocks: blocks.collect::<Option<_>>()? })
    }

    /// Tous les objets d'une sorte.
    fn all(&self, kind: u32, size: usize) -> impl Iterator<Item = &'a [u8]> {
        self.blocks.iter().filter(move |b| b.0 == kind).flat_map(move |b| b.1.chunks_exact(size))
    }

    /// Une liste, à `at` dans `from` : combien, et leurs octets, `size` chacun. `None` : elle sort de son bloc.
    fn list(&self, from: &[u8], at: usize, size: usize) -> Option<(usize, &'a [u8])> {
        let (target, count) = (long(from, at)?, short(from, at + 8)?);
        if count == 0 {
            return Some((0, &[]));
        }
        let block = self.blocks.get(((target & 0xfffff) as usize).checked_sub(1)?)?.1;
        let start = (target >> 20) as usize;
        Some((count, block.get(start..start.checked_add(count * size)?)?))
    }
}

/// Les plans que pose cette carte, par leur nom de 64 bits.
pub fn posed(map: &[u8]) -> Vec<u64> {
    let Some(file) = File::of(map) else { return Vec::new() };
    let mut all: Vec<u64> = file.all(POSED, POSED_SIZE).filter_map(|p| long(p, POSED_PLAN)).filter(|n| *n != 0).collect();
    all.sort_unstable();
    all.dedup();
    all
}

/// Les modèles que citent les plans de ce fichier de types, par leur nom de 64 bits : ceux de leur auteur, et ceux du jeu.
pub fn furniture(types: &[u8]) -> Vec<u64> {
    let Some(file) = File::of(types) else { return Vec::new() };
    let mut all: Vec<u64> = file.all(PLACED, PLACED_SIZE).filter_map(|o| long(o, PLACED_MODEL)).filter(|n| *n != 0).collect();
    all.sort_unstable();
    all.dedup();
    all
}

/// Les plans que déclare ce fichier de types, par leur nom de 64 bits ; ou ce qui arrêterait le jeu.
pub fn plans(types: &[u8]) -> Result<Vec<u64>, &'static str> {
    let Some(file) = File::of(types) else { return Ok(Vec::new()) };
    file.all(PLAN, PLAN_SIZE).map(|plan| check(&file, plan).map(|()| long(plan, PLAN_NAME).unwrap_or(0))).collect()
}

/// D'où à où vont ces murs solides (`.zbn`), dans leur pièce : le bas, puis le haut. Le jeu ne charge des murs que s'il sait où ils sont ; pour les siens, il l'a dans son cache. Calculé comme lui quand il ne l'a pas :
/// d'un groupe, la réunion de ses morceaux. `None` : il n'en ferait rien, ou s'arrêterait net sur une adresse qui sort du fichier (vrai des 14 004 collisions du jeu relues).
pub fn limits(walls: &[u8]) -> Option<[f32; 6]> {
    const GROUP: u8 = 6;
    const HIGH: usize = 0x20;
    const LOW: usize = 0x30;
    const PARTS: usize = 0x70;
    const COUNT: usize = 0x9a;
    /// Tout ce que la racine d'un groupe montre d'autre : la carte de ses pages, ses matrices, ses masques, ses noms, et un dernier.
    const OTHERS: [usize; 6] = [0x08, 0x78, 0x80, 0x88, 0x90, 0xa0];
    let body = walls.get(crate::stream::HEAD..)?;
    let place = |at: usize| long(body, at).filter(|a| a >> 28 == SYSTEM).map(|a| (a & 0x0fff_ffff) as usize);
    let corner = |at: usize| -> Option<[f32; 3]> { Some([f32::from_bits(code(body, at)?), f32::from_bits(code(body, at + 4)?), f32::from_bits(code(body, at + 8)?)]) };
    let shapes: Vec<usize> = if *body.get(0x10)? == GROUP {
        if !OTHERS.iter().all(|at| long(body, *at) == Some(0) || place(*at).is_some_and(|to| to < body.len())) {
            return None;
        }
        let list = place(PARTS)?;
        (0..short(body, COUNT)?).map(|k| place(list + 8 * k)).collect::<Option<_>>()?
    } else {
        vec![0]
    };
    let mut all: Option<[f32; 6]> = None;
    for shape in shapes {
        let (low, high) = (corner(shape + LOW)?, corner(shape + HIGH)?);
        let was = all.unwrap_or([low[0], low[1], low[2], high[0], high[1], high[2]]);
        all = Some(std::array::from_fn(|k| if k < 3 { was[k].min(low[k]) } else { was[k].max(high[k - 3]) }));
    }
    all.filter(|b| b.iter().all(|v| v.is_finite()) && (0..3).all(|k| b[k] < b[k + 3]))
}

fn check(file: &File, plan: &[u8]) -> Result<(), &'static str> {
    let part = |k: usize, size: usize| {
        let other = file.list(plan, OTHER_PARTS[k], size).filter(|l| l.0 > 0);
        other.or_else(|| file.list(plan, PARTS[k], size)).ok_or("one of its lists ends outside of the file")
    };
    let ((objects, _), (rooms, each_room), (_, portals)) = (part(0, OBJECT)?, part(1, ROOM)?, part(2, PORTAL)?);
    if rooms == 0 || rooms > MOST_ROOMS {
        return Err("it needs from 1 to 31 rooms, the outside included");
    }
    let known = |owner: &[u8], at: usize| {
        let (_, ranks) = file.list(owner, at, 4).ok_or("one of its lists ends outside of the file")?;
        let all = ranks.as_chunks::<4>().0.iter().all(|r| (u32::from_le_bytes(*r) as usize) < objects);
        if all { Ok(()) } else { Err("a room or an opening names an object that is not in its list") }
    };
    for room in each_room.chunks_exact(ROOM) {
        known(room, ROOM_OBJECTS)?;
    }
    for portal in portals.chunks_exact(PORTAL) {
        if !PORTAL_SIDES.iter().all(|at| code(portal, *at).is_some_and(|room| (room as usize) < rooms)) {
            return Err("an opening leads to a room that is not in its list");
        }
        if file.list(portal, PORTAL_CORNERS, CORNER).is_none_or(|(corners, _)| corners != 4) {
            return Err("an opening needs four corners");
        }
        known(portal, PORTAL_OBJECTS)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un fichier fait de ces blocs.
    fn file(blocks: &[(u32, Vec<u8>)]) -> Vec<u8> {
        let mut body = vec![0u8; 0x60];
        let mut table = Vec::new();
        for (kind, bytes) in blocks {
            body.resize(body.len().next_multiple_of(16), 0);
            table.extend(kind.to_le_bytes());
            table.extend((bytes.len() as u32).to_le_bytes());
            table.extend((0x5000_0000 + body.len() as u64).to_le_bytes());
            body.extend(bytes);
        }
        body.resize(body.len().next_multiple_of(16), 0);
        let at = 0x5000_0000 + body.len() as u64;
        body.extend(table);
        body[0x38..0x40].copy_from_slice(&at.to_le_bytes());
        body[0x4c..0x4e].copy_from_slice(&(blocks.len() as u16).to_le_bytes());
        [vec![0; crate::stream::HEAD], body].concat()
    }

    fn put(b: &mut [u8], at: usize, bytes: &[u8]) {
        b[at..at + bytes.len()].copy_from_slice(bytes);
    }
    fn list(b: &mut [u8], at: usize, block: u64, count: u16) {
        put(b, at, &block.to_le_bytes());
        put(b, at + 8, &[count.to_le_bytes(), count.to_le_bytes()].concat());
    }

    /// Le dehors, une pièce et son passage, avec un objet posé dans la pièce : comme les plus simples du jeu.
    fn piece(change: impl Fn(&mut [u8], &mut [u8], &mut [u8])) -> Vec<u8> {
        let (mut rooms, mut portal, mut plan) = (vec![0; 2 * ROOM], vec![0; PORTAL], vec![0; PLAN_SIZE]);
        put(&mut plan, PLAN_NAME, &77u64.to_le_bytes());
        list(&mut plan, 0xc0, 6, 1);
        list(&mut plan, 0xd0, 1, 2);
        list(&mut plan, 0xe0, 2, 1);
        list(&mut rooms, ROOM + ROOM_OBJECTS, 5, 1);
        put(&mut portal, 0x08, &1u32.to_le_bytes());
        list(&mut portal, PORTAL_CORNERS, 3, 4);
        change(&mut rooms, &mut portal, &mut plan);
        file(&[(1, rooms), (2, portal), (0x33, vec![0; 64]), (PLAN, plan), (3, vec![0; 4]), (7, vec![0; 8])])
    }

    #[test]
    fn a_plan_is_read_and_its_mistakes_are_told() {
        assert_eq!(plans(&piece(|_, _, _| {})), Ok(vec![77]));
        assert!(plans(&piece(|_, p, _| put(p, 0x0c, &2u32.to_le_bytes()))).unwrap_err().contains("leads to a room"));
        assert!(plans(&piece(|_, p, _| put(p, 0x08, &u32::MAX.to_le_bytes()))).unwrap_err().contains("leads to a room"));
        assert!(plans(&piece(|_, p, _| list(p, PORTAL_CORNERS, 3, 3))).unwrap_err().contains("four corners"));
        assert!(plans(&piece(|_, p, _| list(p, PORTAL_CORNERS, 3, 5))).unwrap_err().contains("four corners"));
        assert!(plans(&piece(|_, _, t| list(t, 0xc0, 6, 0))).unwrap_err().contains("not in its list"));
        assert!(plans(&piece(|_, _, t| list(t, 0xd0, 1, 3))).unwrap_err().contains("outside of the file"));
        assert!(plans(&piece(|_, _, t| list(t, 0xd0, 1, 0))).unwrap_err().contains("from 1 to 31"));
        // Un bloc qui n'existe pas, ou aucun.
        assert!(plans(&piece(|_, _, t| list(t, 0xe0, 9, 1))).unwrap_err().contains("outside of the file"));
        assert!(plans(&piece(|_, _, t| list(t, 0xe0, 0, 1))).unwrap_err().contains("outside of the file"));
    }

    #[test]
    fn a_plan_says_which_objects_it_wants() {
        let mut three = vec![0; 3 * PLACED_SIZE];
        for (k, model) in [7u64, 3, 7].into_iter().enumerate() {
            put(&mut three, k * PLACED_SIZE + PLACED_MODEL, &model.to_le_bytes());
        }
        assert_eq!(furniture(&file(&[(PLACED, three)])), [3, 7]);
        assert!(furniture(&[1, 2, 3]).is_empty() && furniture(&piece(|_, _, _| {})).is_empty());
    }

    #[test]
    fn walls_say_from_where_to_where_they_go() {
        let shape = |low: [f32; 3], high: [f32; 3]| {
            let mut b = vec![0u8; 0x40];
            put(&mut b, 0x20, &high.map(f32::to_le_bytes).concat());
            put(&mut b, 0x30, &low.map(f32::to_le_bytes).concat());
            b
        };
        let alone = [vec![0; crate::stream::HEAD], shape([-1.0, -2.0, 0.0], [1.0, 2.0, 3.0])].concat();
        assert_eq!(limits(&alone), Some([-1.0, -2.0, 0.0, 1.0, 2.0, 3.0]));
        // Un groupe de deux : ce qu'il dit de lui-même ne compte pas.
        let mut group = vec![0u8; 0xc0];
        group[0x10] = 6;
        put(&mut group, 0x70, &0x5000_00b0u64.to_le_bytes());
        put(&mut group, 0x9a, &2u16.to_le_bytes());
        put(&mut group, 0xb0, &0x5000_00c0u64.to_le_bytes());
        put(&mut group, 0xb8, &0x5000_0100u64.to_le_bytes());
        let file = [vec![0; crate::stream::HEAD], group, shape([-1.0, 0.0, 0.0], [0.0, 1.0, 1.0]), shape([0.0, -4.0, 0.5], [6.0, 0.0, 2.0])].concat();
        assert_eq!(limits(&file), Some([-1.0, -4.0, 0.0, 6.0, 1.0, 2.0]));
        // Un mot de la racine qui n'est pas une adresse : le jeu la suivrait (vu le 31/12/2026, une racine trop courte de seize octets).
        let mut short = file.clone();
        put(&mut short, crate::stream::HEAD + 0xa0, &0x1b_0009_0000_0000u64.to_le_bytes());
        assert_eq!(limits(&short), None);
        // Vide, coupé, ou à l'envers : rien à en dire.
        assert_eq!(limits(&file[..file.len() - 0x40]), None);
        assert_eq!(limits(&[vec![0; crate::stream::HEAD], shape([1.0; 3], [0.0; 3])].concat()), None);
        assert_eq!(limits(&[]), None);
    }

    #[test]
    fn a_map_says_which_plans_it_poses() {
        let mut two = vec![0; 2 * POSED_SIZE];
        put(&mut two, POSED_PLAN, &9u64.to_le_bytes());
        put(&mut two, POSED_SIZE + POSED_PLAN, &4u64.to_le_bytes());
        assert_eq!(posed(&file(&[(7, vec![0; 16]), (POSED, two)])), [4, 9]);
        assert!(posed(&file(&[(PLACED, vec![0; PLACED_SIZE])])).is_empty());
        // Un fichier coupé n'a rien à dire.
        assert!(posed(&[1, 2, 3]).is_empty() && posed(&piece(|_, _, _| {})[..200]).is_empty());
    }
}
