//! Les résumés des relevés : moyenne, médiane, centiles, maximum.

/// Le résumé d'une série de durées (ou de nombres), dans leur unité.
#[derive(Clone, Copy, Debug, Default)]
pub struct Resume {
    pub n: usize,
    pub mean: f64,
    pub p50: u64,
    pub p95: u64,
    pub p99: u64,
    pub max: u64,
}

/// Le centile `p` d'une série triée, au rang le plus proche : le premier rang qui couvre `p` %.
pub fn percentile(sorted: &[u64], p: usize) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    sorted[((sorted.len() * p).div_ceil(100)).clamp(1, sorted.len()) - 1]
}

/// Résume une série (la trie sur place).
pub fn summarize(series: &mut [u64]) -> Resume {
    if series.is_empty() {
        return Resume::default();
    }
    series.sort_unstable();
    let sum: u128 = series.iter().map(|&v| u128::from(v)).sum();
    Resume {
        n: series.len(),
        mean: sum as f64 / series.len() as f64,
        p50: percentile(series, 50),
        p95: percentile(series, 95),
        p99: percentile(series, 99),
        max: *series.last().unwrap_or(&0),
    }
}

impl Resume {
    /// Le résumé d'une série en nanosecondes, écrit en microsecondes.
    pub fn us(&self) -> String {
        format!(
            "n={} moyenne={:.1} p50={:.1} p95={:.1} p99={:.1} max={:.1}",
            self.n,
            self.mean / 1000.0,
            self.p50 as f64 / 1000.0,
            self.p95 as f64 / 1000.0,
            self.p99 as f64 / 1000.0,
            self.max as f64 / 1000.0
        )
    }

    /// Le même, en millisecondes.
    pub fn ms(&self) -> String {
        format!(
            "n={} moyenne={:.3} p50={:.3} p95={:.3} p99={:.3} max={:.3}",
            self.n,
            self.mean / 1e6,
            self.p50 as f64 / 1e6,
            self.p95 as f64 / 1e6,
            self.p99 as f64 / 1e6,
            self.max as f64 / 1e6
        )
    }

    /// Le même, tel quel (des nombres sans unité).
    pub fn raw(&self) -> String {
        format!(
            "n={} moyenne={:.2} p50={} p95={} p99={} max={}",
            self.n, self.mean, self.p50, self.p95, self.p99, self.max
        )
    }
}

/// Une série en histogramme : `slots[v]` compte les valeurs `v` (la dernière case prend tout ce qui dépasse).
#[derive(Clone, Debug)]
pub struct Histogram {
    pub slots: Vec<u64>,
}

impl Histogram {
    pub fn new(size: usize) -> Histogram {
        Histogram { slots: vec![0; size.max(2)] }
    }

    pub fn note(&mut self, v: usize) {
        let i = v.min(self.slots.len() - 1);
        self.slots[i] += 1;
    }

    pub fn add(&mut self, other: &Histogram) {
        for (a, b) in self.slots.iter_mut().zip(&other.slots) {
            *a += b;
        }
    }

    /// Le centile `p` des valeurs notées (la dernière case : « au moins »).
    pub fn percentile(&self, p: usize) -> usize {
        let total: u64 = self.slots.iter().sum();
        if total == 0 {
            return 0;
        }
        let rank = (total * p as u64).div_ceil(100).max(1);
        let mut cumul = 0;
        for (v, n) in self.slots.iter().enumerate() {
            cumul += n;
            if cumul >= rank {
                return v;
            }
        }
        self.slots.len() - 1
    }

    pub fn max(&self) -> usize {
        self.slots.iter().rposition(|&n| n != 0).unwrap_or(0)
    }

    pub fn total(&self) -> u64 {
        self.slots.iter().sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentiles_at_rank_nearest() {
        let mut s: Vec<u64> = (1..=100).rev().collect();
        let r = summarize(&mut s);
        assert_eq!((r.n, r.p50, r.p95, r.p99, r.max), (100, 50, 95, 99, 100));
        assert!((r.mean - 50.5).abs() < 1e-9);
        assert_eq!(summarize(&mut []).n, 0);
        assert_eq!(percentile(&[7], 99), 7);
        let mut h = Histogram::new(8);
        for v in [1, 1, 1, 2, 3, 40] {
            h.note(v);
        }
        assert_eq!((h.percentile(50), h.percentile(99), h.max(), h.total()), (1, 7, 7, 6));
    }
}
