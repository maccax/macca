//! Une copie dont le sol manque ici : son joueur est sur un bâtiment trop loin pour être chargé chez nous, ou sur un objet que
//! nous n'avons pas. Elle tombait au sol d'ici, remise en place toutes les 2 à 30 s. Elle est tenue à sa pose, et rendue à ses
//! pas ou à ses roues dès qu'un rayon y retrouve un sol. Sans le jeu.

use super::driver::{Pose, flat_distance};
use macca_sync::flags::{CLIMB, FALL, JUMP, RAGDOLL, SWIM};

/// Plus bas que sa pose de plus que ça, et que l'écart au sol (en retard dans une pente) : rien ne la porte peut-être.
pub const SAG_M: f32 = 0.8;
const SOUND_EVERY_MS: u64 = 250;
/// Le rayon part de tant au-dessus de sa pose, et finit tant sous ses pieds ou ses roues. Moins que SAG_M : à 1,8 m, le sol où
/// elle était tombée passait pour sa route, et une voiture montait une rampe absente 2,2 m trop bas.
pub const SOUND_UP_M: f32 = 0.3;
pub const SOUND_UNDER_M: f32 = 0.6;
const _: () = assert!(SOUND_UNDER_M < SAG_M);
/// Un véhicule que le serveur a créé et que personne n'a conduit n'est sur aucune rampe : ses roues peuvent être à tant du sol, il y tombe, au lieu de rester en l'air (01/01/2027). Moins qu'un
/// étage : dans un immeuble pas encore chargé, il est tenu. Pas avant [`SUPPORT_MS`] : son socle naît avec lui, chacun à son tour. D'ici là il est tenu dès sa naissance, à moins de [`SAG_M`] du sol.
pub const NEW_UNDER_M: f32 = 1.8;
pub const SUPPORT_MS: u64 = 1500;
/// Du pivot d'un personnage à ses pieds, et de celui d'une voiture à ses roues quand le jeu ne le dit pas.
pub const FEET_M: f32 = 1.0;
pub const WHEELS_M: f32 = 0.8;

#[derive(Debug, Default)]
pub struct Footing {
    held: bool,
    next_ms: u64,
}

/// Debout ou en marche : quelque chose le porte chez lui.
pub fn stands(p: &Pose) -> bool {
    !p.dead && p.flags & (JUMP | FALL | SWIM | CLIMB | RAGDOLL) == 0
}

impl Footing {
    pub fn held(&self) -> bool {
        self.held
    }

    /// Tenue à `at`, sa pose ? `stands` : chez son joueur, elle est portée ; `new` : elle vient de naître au serveur, et attend son support sans tomber d'abord ; `ground` : un sol sous sa pose, ici,
    /// demandé seulement quand elle est trop basse, neuve ou déjà tenue.
    pub fn holds(&mut self, current: [f32; 3], at: [f32; 3], stands: bool, new: bool, now_ms: u64, ground: impl FnOnce() -> bool) -> bool {
        let sags = at[2] - current[2] > SAG_M.max(flat_distance(current, at));
        if !stands || !(self.held || sags || new) {
            self.held = false;
        } else if now_ms >= self.next_ms {
            self.next_ms = now_ms + SOUND_EVERY_MS;
            self.held = !ground();
        }
        self.held
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::Gait;

    const AT: [f32; 3] = [0.0, 0.0, 20.0];

    fn never() -> bool {
        panic!("aucun rayon à faire")
    }

    #[test]
    fn a_copy_without_ground_is_held_until_the_ground_is_back() {
        let mut f = Footing::default();
        assert!(!f.holds(AT, AT, true, false, 0, never), "à sa place : aucun rayon");
        assert!(f.holds([0.0, 0.0, 19.0], AT, true, false, 100, || false), "un mètre trop bas, rien sous sa pose");
        assert!(f.holds(AT, AT, true, false, 200, never), "remise à sa pose, elle y reste, et le sol ne se cherche pas à chaque image");
        assert!(f.holds(AT, AT, true, false, 350, || false));
        assert!(!f.holds(AT, AT, true, false, 600, || true), "le bâtiment est là : elle marche dessus");
        assert!(!f.holds(AT, AT, true, false, 900, never));
    }

    #[test]
    fn ground_under_the_pose_leaves_the_copy_to_its_steps() {
        let mut f = Footing::default();
        assert!(!f.holds([0.0, 0.0, 18.0], AT, true, false, 0, || true), "un étage trop bas : à remettre en place, pas à tenir");
        assert!(!f.holds([-3.0, 0.0, 18.0], AT, true, false, 1000, never), "trois mètres derrière, dans une pente");
        assert!(!f.holds([0.0, 0.0, 22.0], AT, true, false, 2000, never), "plus haut que sa pose : un sol la porte");
    }

    /// Née au serveur à un mètre et demi du sol : tenue dès la première image, et non après être tombée de 80 cm.
    #[test]
    fn a_new_car_waits_for_its_support_where_it_was_born() {
        let mut f = Footing::default();
        assert!(f.holds(AT, AT, true, true, 0, || false));
        assert!(!f.holds(AT, AT, true, true, 300, || true), "son socle est là");
        assert!(!f.holds(AT, AT, true, false, 400, never), "lâchée, ou conduite");
    }

    /// Il saute du toit, nage ou grimpe : rien sous lui n'est normal.
    #[test]
    fn a_player_in_the_air_is_never_held() {
        let pose = |flags| Pose { time_ms: 0, position: AT, heading: 0.0, velocity: [0.0; 3], gait: Gait::Still, flags, dead: false };
        assert!(stands(&pose(0)) && !stands(&Pose { dead: true, ..pose(0) }));
        for flags in [JUMP, FALL, SWIM, CLIMB, RAGDOLL] {
            assert!(!stands(&pose(flags)), "{flags}");
        }
        let mut f = Footing::default();
        assert!(f.holds([0.0, 0.0, 10.0], AT, true, false, 0, || false) && f.held());
        assert!(!f.holds([0.0, 0.0, 10.0], AT, false, false, 1000, never) && !f.held());
    }
}
