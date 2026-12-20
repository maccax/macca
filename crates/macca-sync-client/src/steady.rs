//! Hors de la portée du corps copié, les gestes d'une marionnette tenus un instant : une pose qui perd la visée, l'accroupi ou
//! une allure le temps d'un paquet ne redonne plus une tâche de marche à chaque fois (au-delà de 30 m, chaque ordre la presque
//! arrêtait) : une allure qui monte passe tout de
//! suite, une qui descend est tenue ; la visée qui cesse aussi. Sans le jeu.

use super::driver::{Gait, Pose};
use macca_sync::flags::{AIM, CROUCH, RAGDOLL};

/// Une allure qui descend est tenue tant ; la visée qui cesse, tant ; l'accroupi qui cesse, tant.
const GAIT_HOLD_MS: u64 = 150;
const AIM_HOLD_MS: u64 = 180;
const CROUCH_HOLD_MS: u64 = 150;

fn rank(g: Gait) -> u8 {
    g as u8
}

/// Ce qui est tenu, et jusqu'à quand.
#[derive(Debug, Default)]
pub struct Steady {
    gait: Option<(Gait, u64)>,
    aim_until: u64,
    crouch_until: u64,
}

impl Steady {
    /// La pose montrée, ses gestes tenus. Tombé ou mort : rien n'est tenu.
    pub fn apply(&mut self, p: &Pose, now_ms: u64) -> Pose {
        let mut out = *p;
        if p.dead || p.flags & RAGDOLL != 0 {
            *self = Steady::default();
            return out;
        }
        match self.gait {
            Some((held, until)) if rank(p.gait) < rank(held) && now_ms < until => out.gait = held,
            _ => self.gait = Some((p.gait, now_ms + GAIT_HOLD_MS)),
        }
        for (bit, hold, until) in [(AIM, AIM_HOLD_MS, &mut self.aim_until), (CROUCH, CROUCH_HOLD_MS, &mut self.crouch_until)] {
            if p.flags & bit != 0 {
                *until = now_ms + hold;
            } else if now_ms < *until {
                out.flags |= bit;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(gait: Gait, flags: u8) -> Pose {
        Pose { time_ms: 0, position: [0.0; 3], heading: 0.0, velocity: [0.0; 3], gait, flags, dead: false }
    }

    #[test]
    fn a_gait_rises_at_once_and_falls_after_its_hold() {
        let mut s = Steady::default();
        assert_eq!(s.apply(&pose(Gait::Run, 0), 0).gait, Gait::Run);
        // Une course qui fléchit le temps d'un paquet reste une course.
        assert_eq!(s.apply(&pose(Gait::Walk, 0), 50).gait, Gait::Run);
        assert_eq!(s.apply(&pose(Gait::Run, 0), 80).gait, Gait::Run);
        assert_eq!(s.apply(&pose(Gait::Walk, 0), 200).gait, Gait::Run, "tenue 150 ms après la dernière course");
        assert_eq!(s.apply(&pose(Gait::Walk, 0), 231).gait, Gait::Walk);
        assert_eq!(s.apply(&pose(Gait::Sprint, 0), 240).gait, Gait::Sprint, "une allure qui monte passe tout de suite");
    }

    #[test]
    fn aiming_and_crouching_outlast_a_dropped_pose_but_not_a_fall() {
        let mut s = Steady::default();
        s.apply(&pose(Gait::Walk, AIM | CROUCH), 0);
        let held = s.apply(&pose(Gait::Walk, 0), 100);
        assert_eq!(held.flags, AIM | CROUCH);
        assert_eq!(s.apply(&pose(Gait::Walk, 0), 160).flags, AIM, "l'accroupi tenu 150 ms, la visée 180 ms");
        assert_eq!(s.apply(&pose(Gait::Walk, 0), 181).flags, 0);
        // Le corps qui tombe efface tout : ni visée ni accroupi gardés.
        s.apply(&pose(Gait::Walk, AIM), 300);
        assert_eq!(s.apply(&pose(Gait::Still, RAGDOLL), 310).flags, RAGDOLL);
        assert_eq!(s.apply(&pose(Gait::Walk, 0), 320).flags, 0);
    }
}
