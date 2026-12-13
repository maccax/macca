//! Le tirage pseudo-aléatoire des épreuves (SplitMix64) : une graine fixe, les mêmes tirages à chaque passage. Assez
//! bon pour mélanger des entrées, sans aucune dépendance.

#[derive(Clone, Debug)]
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Random {
        Random(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Un entier de 0 à `n - 1` (0 si `n` vaut 0).
    pub fn under(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.next_u64() % n as u64) as usize }
    }

    /// Vrai une fois sur `n`.
    pub fn on(&mut self, n: usize) -> bool {
        self.under(n) == 0
    }

    pub fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.next_u64() as u8).collect()
    }

    /// Un élément d'une liste non vide.
    pub fn among<'a, T>(&mut self, list: &'a [T]) -> &'a T {
        &list[self.under(list.len())]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_draws_same_sequence() {
        let (mut a, mut b) = (Random::new(7), Random::new(7));
        let sequence: Vec<u64> = (0..16).map(|_| a.next_u64()).collect();
        assert_eq!(sequence, (0..16).map(|_| b.next_u64()).collect::<Vec<_>>());
        assert_ne!(sequence[0], Random::new(8).next_u64());
        let mut c = Random::new(1);
        assert!((0..1000).all(|_| c.under(10) < 10));
        assert_eq!(c.under(0), 0);
    }
}
