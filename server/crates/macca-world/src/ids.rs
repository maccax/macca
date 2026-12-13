//! Les NetId, donnés par le serveur seul, leur allocateur (sur le fil des scripts, qui crée et détruit les entités) et
//! le numéro d'une entité vu des scripts.

use std::collections::VecDeque;

use macca_sync::NetId;

/// Les index tiennent sur 24 bits.
pub const INDEX_MAX: u32 = 1 << 24;

/// 28 bits : le numéro vu des scripts reste sous 2^52, exact en Lua. Un index arrivé là n'est plus réemployé.
pub const GENERATION_MAX: u32 = 1 << 28;

/// `génération × 2^24 + index`, jamais 0 (une génération part de 1) : 0 reste « aucune entité ».
pub fn script_id(id: NetId) -> i64 {
    (i64::from(id.generation) << 24) | i64::from(id.index)
}

/// `None` si ce nombre ne peut pas être un NetId.
pub fn from_script_id(n: i64) -> Option<NetId> {
    let generation = n >> 24;
    if !(1..i64::from(GENERATION_MAX)).contains(&generation) {
        return None;
    }
    Some(NetId { index: (n & 0xFF_FFFF) as u32, generation: generation as u32 })
}

/// La génération d'un index monte à chaque destruction : un vieux paquet ou un vieux numéro gardé par un script ne
/// vise jamais l'entité suivante. L'index libéré le plus tôt resert d'abord.
#[derive(Default)]
pub struct Allocator {
    /// Par index : (génération courante, occupé).
    entries: Vec<(u32, bool)>,
    free_list: VecDeque<u32>,
    alive_count: usize,
}

impl Allocator {
    /// `None` quand [`INDEX_MAX`] entités vivent déjà.
    pub fn allocate(&mut self) -> Option<NetId> {
        let index = match self.free_list.pop_front() {
            Some(i) => i,
            None => {
                let i = u32::try_from(self.entries.len()).ok().filter(|&i| i < INDEX_MAX)?;
                self.entries.push((1, false));
                i
            }
        };
        let entry = &mut self.entries[index as usize];
        entry.1 = true;
        self.alive_count += 1;
        Some(NetId { index, generation: entry.0 })
    }

    /// Faux si ce NetId ne vit pas ; sinon sa génération monte.
    pub fn free(&mut self, id: NetId) -> bool {
        match self.entries.get_mut(id.index as usize) {
            Some(entry) if *entry == (id.generation, true) => {
                entry.1 = false;
                entry.0 += 1;
                self.alive_count -= 1;
                if entry.0 < GENERATION_MAX {
                    self.free_list.push_back(id.index);
                }
                true
            }
            _ => false,
        }
    }

    pub fn alive(&self, id: NetId) -> bool {
        self.entries.get(id.index as usize) == Some(&(id.generation, true))
    }

    /// Le nombre d'entités vivantes.
    pub fn count(&self) -> usize {
        self.alive_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_returns_with_new_generation() {
        let mut a = Allocator::default();
        let x = a.allocate().unwrap();
        let y = a.allocate().unwrap();
        assert_eq!((x, y), (NetId { index: 0, generation: 1 }, NetId { index: 1, generation: 1 }));
        assert!(a.free(x) && !a.free(x), "une seule fois");
        assert!(!a.alive(x) && a.alive(y) && a.count() == 1);
        let z = a.allocate().unwrap();
        assert_eq!(z, NetId { index: 0, generation: 2 }, "le même index, la génération suivante");
        assert!(!a.alive(x) && a.alive(z));
        assert!(!a.free(NetId { index: 7, generation: 1 }), "un index jamais donné");
        // Un index dont la génération arrive au bout n'est plus réemployé.
        let mut b = Allocator { entries: vec![(GENERATION_MAX - 1, true)], free_list: VecDeque::new(), alive_count: 1 };
        assert!(b.free(NetId { index: 0, generation: GENERATION_MAX - 1 }));
        assert_eq!(b.allocate().unwrap(), NetId { index: 1, generation: 1 });
    }

    #[test]
    fn script_id_round_trip() {
        for id in [
            NetId { index: 0, generation: 1 },
            NetId { index: 5, generation: 3 },
            NetId { index: INDEX_MAX - 1, generation: GENERATION_MAX - 1 },
        ] {
            let n = script_id(id);
            assert!(n > 0 && n < 1 << 52, "{n}");
            assert_eq!(from_script_id(n), Some(id));
        }
        for wrong in [0, -1, 5, (1 << 24) - 1, i64::from(GENERATION_MAX) << 24, i64::MAX, i64::MIN] {
            assert_eq!(from_script_id(wrong), None, "{wrong}");
        }
    }
}
