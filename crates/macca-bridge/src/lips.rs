//! Les lèvres de ceux qu'on entend au vocal, moi compris : chacun les fait bouger chez lui, par un geste du visage que le jeu pose par-dessus ce que fait le corps.
//! Gestes trouvés et mesurés en jeu le 24/12/2026 (fiche de PlayFacialAnim). Sur un fil de script.

use std::time::{Duration, Instant};

use macca_resources::hash::joaat;

use crate::game::{self, Ref};

const SPEAKING: &str = "scripted@complex_character_strands@csc_eco_moint@ig1_protest";
/// Le premier ouvre la bouche dès sa première image ; le second, en 0,4 s, ne vient qu'après lui.
const SPEAKS: [&str; 2] = ["conversation_short_01_protester_01_face", "protest_loop_noah_face"];
const RESTING: &str = "face@face_human@gen_male@moods@base";
/// La bouche se ferme en 0,2 s ; il va aussi aux femmes.
const RESTS: &str = "gm_normal_base_01";
/// Le geste dure 8,6 s et ne boucle pas ; redemandé plus tôt, il repart et la bouche reste presque fermée.
const AGAIN: Duration = Duration::from_millis(8000);
/// Un silence plus court est une respiration.
const BREATH: Duration = Duration::from_millis(350);
/// Sous ce niveau, un souffle ou un clavier.
const QUIET: u8 = 8;
/// Les bouches à la fois, au plus.
const MOUTHS: usize = 16;

/// Ce que fait un visage : parler, d'un des gestes, ou se taire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Face {
    Speaks(usize),
    Rests,
}

struct Mouth {
    player: u32,
    ped: Ref,
    heard: Instant,
    since: Instant,
    speaks: usize,
}

#[derive(Default)]
pub struct Lips {
    mouths: Vec<Mouth>,
    asked: bool,
}

impl Lips {
    /// Ceux qui parlent en ce moment et leur niveau ; `ped` : leur personnage, s'il est là.
    pub fn turn(&mut self, now: Instant, talking: &[(u32, u8)], ped: impl Fn(u32) -> Option<Ref>) {
        if self.mouths.is_empty() && !talking.iter().any(|t| t.1 >= QUIET) {
            return;
        }
        let faces = [SPEAKING, RESTING].map(|d| joaat(d.as_bytes()));
        if !std::mem::replace(&mut self.asked, true) {
            faces.into_iter().for_each(game::request_anim_dict);
        }
        // Une demi-seconde la première fois : la bouche suit dès qu'ils sont là.
        if faces.into_iter().all(game::anim_dict_loaded) {
            for (ped, face) in self.step(now, talking, ped) {
                show(ped, face);
            }
        }
    }

    pub fn moving(&self) -> bool {
        !self.mouths.is_empty()
    }

    /// Le vocal se coupe : toutes les bouches se ferment.
    pub fn close(&mut self) {
        self.mouths.drain(..).for_each(|m| show(m.ped, Face::Rests));
        if std::mem::take(&mut self.asked) {
            [SPEAKING, RESTING].into_iter().for_each(|d| game::remove_anim_dict(joaat(d.as_bytes())));
        }
    }

    fn step(&mut self, now: Instant, talking: &[(u32, u8)], ped: impl Fn(u32) -> Option<Ref>) -> Vec<(Ref, Face)> {
        let mut orders = Vec::new();
        for &(player, _) in talking.iter().filter(|t| t.1 >= QUIET) {
            let Some(ped) = ped(player) else { continue };
            let room = self.mouths.len() < MOUTHS;
            match self.mouths.iter_mut().find(|m| m.player == player) {
                Some(m) => {
                    m.heard = now;
                    // Un corps neuf, ou le geste fini.
                    if m.ped != ped || now.duration_since(m.since) >= AGAIN {
                        (m.speaks, m.since) = (if m.ped == ped { (m.speaks + 1) % SPEAKS.len() } else { 0 }, now);
                        m.ped = ped;
                        orders.push((ped, Face::Speaks(m.speaks)));
                    }
                }
                None if room => {
                    self.mouths.push(Mouth { player, ped, heard: now, since: now, speaks: 0 });
                    orders.push((ped, Face::Speaks(0)));
                }
                None => {}
            }
        }
        self.mouths.retain(|m| {
            let speaks = now.duration_since(m.heard) < BREATH;
            if !speaks {
                orders.push((m.ped, Face::Rests));
            }
            speaks
        });
        orders
    }
}

fn show(ped: Ref, face: Face) {
    let (dict, clip) = match face {
        Face::Speaks(k) => (SPEAKING, SPEAKS[k]),
        Face::Rests => (RESTING, RESTS),
    };
    // Parti entre-temps : rien à faire bouger.
    if game::exists(ped) {
        game::play_facial_anim(ped, joaat(dict.as_bytes()), joaat(clip.as_bytes()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mouth_moves_while_its_player_speaks_and_closes_after() {
        let (start, bodies) = (Instant::now(), |player: u32| Some([u64::from(player), 1]));
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut lips = Lips::default();
        assert_eq!(lips.step(at(0), &[(3, 200), (4, 2)], bodies), [([3, 1], Face::Speaks(0))], "un souffle n'ouvre rien");
        assert!(lips.step(at(100), &[(3, 90)], bodies).is_empty(), "le geste continue seul");
        assert!(lips.step(at(300), &[], bodies).is_empty(), "une respiration");
        assert!(lips.step(at(400), &[(3, 90)], bodies).is_empty());
        assert_eq!(lips.step(at(750), &[], bodies), [([3, 1], Face::Rests)]);
        assert!(lips.step(at(800), &[], bodies).is_empty(), "une fois");
    }

    #[test]
    fn a_long_speech_goes_on_and_follows_a_new_body() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut lips = Lips::default();
        let mut orders = Vec::new();
        for ms in (0..20_000).step_by(100) {
            orders.extend(lips.step(at(ms), &[(7, 100)], |_| Some([7, 1])).into_iter().map(|o| (ms, o.1)));
        }
        assert_eq!(orders, [(0, Face::Speaks(0)), (8000, Face::Speaks(1)), (16_000, Face::Speaks(0))]);
        assert_eq!(lips.step(at(20_000), &[(7, 100)], |_| Some([7, 2])), [([7, 2], Face::Speaks(0))], "réapparu");
        assert!(lips.step(at(20_100), &[(9, 100)], |_| None).is_empty(), "pas encore là : rien");
    }

    #[test]
    fn a_crowd_has_so_many_mouths_and_no_more() {
        let all: Vec<_> = (1..=40).map(|n| (n, 255)).collect();
        assert_eq!(Lips::default().step(Instant::now(), &all, |n| Some([u64::from(n), 0])).len(), MOUTHS);
    }
}
