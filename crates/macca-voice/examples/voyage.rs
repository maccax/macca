//! Le voyage d'une voix, sans jeu : le micro, un premier réseau, le tour du relais, un second réseau, la file, le casque. `cargo run --profile fast -p macca-voice --example voyage`
//! Rend, par réseau, la part des périodes d'un mot jouées, refaites ou trouées, et le retard de la bouche à l'oreille : à regarder après tout changement de `jitter.rs`.
use macca_voice::jitter::{Jitter, Play, clock_of};
use macca_voice::packet::{Heard, Reach, Routes};

struct Dice(u64);
impl Dice {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as f64 / (1u64 << 31) as f64
    }
}

/// Un sens : son retard, sa gigue, ses pertes, et le pas de l'horloge de qui le porte (0 : exact).
#[derive(Clone, Copy)]
struct Way { delay: f64, jitter: f64, losses: f64, step: f64 }

impl Way {
    fn through(&self, at: f64, d: &mut Dice) -> Option<f64> {
        let (lost, shake) = (d.next() < self.losses, d.next() * self.jitter);
        let out = at + self.delay + shake;
        (!lost).then(|| if self.step > 0.0 { (out / self.step).ceil() * self.step } else { out })
    }
}

fn run(name: &str, way: Way, turn_late: f64) {
    let mut d = Dice(11);
    let (minutes, word, rest) = (10u64, 35u64, 15u64);
    let frames = minutes * 60 * 50;
    // Les trames des mots seulement ; leur numéro avance, l'horloge compte aussi les silences.
    let (mut arrivals, mut seq) = (Vec::new(), 0u16);
    for n in 0..frames {
        let place = n % (word + rest);
        if place >= word { continue }
        let said = n as f64 * 20.0;
        if let Some(at) = way.through(said, &mut d) {
            // Le tour du relais, et ce que son fil prend de retard.
            let turn = ((at - 3.0) / 20.0).ceil() * 20.0 + 3.0 + d.next() * turn_late;
            if let Some(at) = way.through(turn, &mut d) {
                arrivals.push((at, seq, n, place == 0));
            }
        }
        seq = seq.wrapping_add(1);
    }
    arrivals.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut j, mut k) = (Jitter::new(), 0);
    let (mut played, mut repaired, mut holes, mut delay) = (0u64, 0u64, 0u64, 0.0);
    let mut cut = std::collections::BTreeSet::new();
    // Les trous qui viennent de passer : au milieu d'un mot si la trame suivante est du même.
    let (mut last, mut just) = (0u64, 0u64);
    for period in 0..frames + 30 {
        let now = period as f64 * 20.0 + 7.0;
        while k < arrivals.len() && arrivals[k].0 <= now {
            let (at, seq, n, start) = arrivals[k];
            j.push(at as u64, &Heard { player: 1, seq, clock: clock_of(n), routes: Routes::NEAR, reach: Reach::Talk, start, voice: &n.to_le_bytes() });
            k += 1;
        }
        match j.pull(now as u64) {
            Play::Voice { voice, .. } => {
                let n = u64::from_le_bytes(voice[..].try_into().unwrap());
                (played, delay) = (played + 1, delay + now - n as f64 * 20.0);
                if just > 0 && n / (word + rest) == last / (word + rest) {
                    holes += just;
                    cut.insert(n / (word + rest));
                }
                (last, just) = (n, 0);
            }
            Play::Repair(_) => repaired += 1,
            Play::Hole => just += 1,
            Play::Silence => {}
        }
    }
    let words = frames / (word + rest);
    let c = j.count();
    let share = |n: u64| n as f64 / (words * word) as f64 * 100.0;
    println!(
        "{name:44} jouées {:5.1} %, refaites {:4.1} %, trouées {:4.1} % ; mots troués {:4.1} % ; retard {:3.0} ms, dont {} d'avance ; {} arrivées trop tard, {} sautées",
        share(played), share(repaired), share(holes), cut.len() as f64 / words as f64 * 100.0, delay / played as f64, j.ahead_ms(), c.late, c.skipped
    );
}

fn main() {
    let way = |delay, jitter, losses, step| Way { delay, jitter, losses, step };
    run("ici même", way(0.0, 1.0, 0.0, 0.0), 1.0);
    run("Mumbai, sans perte", way(70.0, 10.0, 0.0, 0.0), 1.0);
    run("Mumbai, 1 % perdu", way(70.0, 10.0, 0.01, 0.0), 1.0);
    run("Mumbai, relais au pas de Windows (15,6 ms)", way(70.0, 10.0, 0.01, 15.625), 1.0);
    run("le même, sans perte", way(70.0, 10.0, 0.0, 15.625), 1.0);
    run("Wi-Fi : gigue 30 ms, 2 % perdu", way(30.0, 30.0, 0.02, 0.0), 1.0);
    run("Wi-Fi chargé : gigue 45 ms, 3 % perdu", way(40.0, 45.0, 0.03, 0.0), 1.0);
    run("mauvais : gigue 60 ms, 5 % perdu", way(60.0, 60.0, 0.05, 0.0), 1.0);
}
