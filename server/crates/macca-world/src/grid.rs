//! Les entités rangées par case horizontale de [`crate::Settings::cell_m`] mètres et par instance : la zone d'un
//! joueur ne regarde que les cases autour de lui, jamais tout le monde.

use std::collections::HashMap;

/// (instance, x, y) de la case.
pub type Cell = (u32, i32, i32);

pub struct Grid {
    side: f32,
    cells: HashMap<Cell, Vec<u32>>,
}

impl Grid {
    pub fn new(side: f32) -> Grid {
        Grid { side, cells: HashMap::new() }
    }

    /// Une coordonnée immense mais finie tombe dans une case du bord : la conversion en entier sature.
    pub fn cell(&self, instance: u32, p: [f32; 3]) -> Cell {
        (instance, (p[0] / self.side).floor() as i32, (p[1] / self.side).floor() as i32)
    }

    pub fn add(&mut self, c: Cell, index: u32) {
        self.cells.entry(c).or_default().push(index);
    }

    pub fn remove(&mut self, c: Cell, index: u32) {
        if let Some(v) = self.cells.get_mut(&c) {
            if let Some(i) = v.iter().position(|&x| x == index) {
                v.swap_remove(i);
            }
            if v.is_empty() {
                self.cells.remove(&c);
            }
        }
    }

    /// Les entités des cases qui touchent le carré de côté `2 × radius` autour de `p` ; la distance reste à mesurer.
    pub fn around(&self, instance: u32, p: [f32; 3], radius: f32, mut f: impl FnMut(u32)) {
        let bounds = |x: f32| ((x - radius) / self.side).floor() as i32..=((x + radius) / self.side).floor() as i32;
        for cx in bounds(p[0]) {
            for cy in bounds(p[1]) {
                if let Some(v) = self.cells.get(&(instance, cx, cy)) {
                    for &i in v {
                        f(i);
                    }
                }
            }
        }
    }

    /// Le nombre de cases occupées.
    pub fn cells(&self) -> usize {
        self.cells.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_around_a_point() {
        let mut g = Grid::new(64.0);
        let a = g.cell(0, [10.0, 10.0, 0.0]);
        let b = g.cell(0, [-10.0, 300.0, 0.0]);
        let other = g.cell(1, [10.0, 10.0, 0.0]);
        assert_eq!((a, b), ((0, 0, 0), (0, -1, 4)));
        g.add(a, 1);
        g.add(b, 2);
        g.add(other, 3);
        let seen_set = |g: &Grid, radius: f32| {
            let mut v = Vec::new();
            g.around(0, [0.0, 0.0, 0.0], radius, |i| v.push(i));
            v.sort();
            v
        };
        assert_eq!(seen_set(&g, 50.0), [1], "l'autre instance n'est jamais vue");
        assert_eq!(seen_set(&g, 300.0), [1, 2]);
        g.remove(a, 1);
        assert_eq!(seen_set(&g, 50.0), Vec::<u32>::new());
        assert_eq!(g.cells(), 2, "une case vidée disparaît");
        // Une coordonnée immense : une case du bord, sans panique.
        let far = g.cell(0, [3.0e38, -3.0e38, 0.0]);
        assert_eq!(far, (0, i32::MAX, i32::MIN));
        g.around(0, [3.0e38, -3.0e38, 0.0], 150.0, |_| {});
    }
}
