//! L'enregistreur : la pose du joueur à chaque tour, dans le fichier de `MACCA_POSE_RECORD` (une ligne par pose :
//! `ms x y z heading vx vy vz allure gestes` ; les gestes : les bits de `macca_sync::flags`, absents des plus
//! vieilles traces). L'écriture se fait sur un fil à part.

use super::driver::{Gait, Pose};
use super::{body, game};
use std::io::Write;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

static SINK: OnceLock<Mutex<Sender<Pose>>> = OnceLock::new();
static START: OnceLock<Instant> = OnceLock::new();

pub fn install(path: &str) -> bool {
    let file = match std::fs::File::create(path) {
        Ok(f) => f,
        Err(e) => {
            tracing::warn!(target: "macca_bridge", "enregistreur : {path} : {e}");
            return false;
        }
    };
    let (tx, rx) = channel::<Pose>();
    let spawned = std::thread::Builder::new().name("macca-pose-record".into()).spawn(move || {
        let mut out = std::io::BufWriter::new(file);
        for p in rx {
            let _ = writeln!(out, "{}", format_line(&p));
            let _ = out.flush();
        }
    });
    if spawned.is_err() {
        return false;
    }
    let _ = SINK.set(Mutex::new(tx));
    tracing::info!(target: "macca_bridge", "enregistreur : la pose du joueur dans {path}");
    true
}

/// Sur la voie script, à chaque tour.
pub fn tick() {
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let Some(sink) = SINK.get() else { return };
    if !super::once_per_frame(&LAST) {
        return;
    }
    let time_ms = START
        .get_or_init(|| {
            // L'heure de cette ligne au journal date le début de la trace (pour la couper sur les repères F9).
            let me = game::player_ped().unwrap_or_default();
            let (e, h) = body::identity().unwrap_or_default();
            tracing::info!(target: "macca_bridge", "enregistreur : première pose ; référence du joueur {:#x} {:#x}, personnage {e:#x}, identifiant {h:#x}", me[0], me[1]);
            Instant::now()
        })
        .elapsed()
        .as_millis() as u64;
    if let Some(p) = player_pose(time_ms) {
        let _ = sink.lock().unwrap_or_else(|e| e.into_inner()).send(p);
    }
}

/// La pose du joueur maintenant, datée `time_ms`.
pub fn player_pose(time_ms: u64) -> Option<Pose> {
    let me = game::player_ped()?;
    let (position, heading, velocity) = (game::coords(me)?, game::heading(me)?, game::velocity(me)?);
    let speed = (velocity[0] * velocity[0] + velocity[1] * velocity[1]).sqrt();
    // Le jeu ne dit pas toujours « course » pour le joueur : la plus rapide des deux.
    let by_speed = Gait::from_speed(speed);
    let gait = game::gait(me).map_or(by_speed, |g| g.faster(by_speed));
    let crouch = if body::crouched() { macca_sync::flags::CROUCH } else { 0 };
    let mut pose = Pose { time_ms, position, heading, velocity, gait, flags: game::gesture_flags(me) | crouch, dead: game::is_dead(me) };
    intend(me, &mut pose);
    Some(pose)
}

/// À pied et sans geste, la vitesse de la pose est celle que le joueur demande (son stick), pas celle de son corps : la
/// marionnette lance alors son animation en même temps que lui. Sa vitesse mesurée n'arrive qu'une demi-seconde après sa demande,
/// dans les deux sens ; elle se lit dans la pente du chemin (`driver::pace`).
fn intend(me: game::Ref, p: &mut Pose) {
    use macca_sync::flags::{AIM, CLIMB, FALL, JUMP, RAGDOLL, SWIM};
    if p.dead || p.flags & (JUMP | FALL | SWIM | CLIMB | RAGDOLL | AIM) != 0 || game::vehicle_of(me).is_some() {
        return;
    }
    let Some((ratio, asked)) = body::ped_of(me).and_then(body::asked) else { return };
    let Some(profile) = game::model(me).and_then(|m| super::gait::profile(m as u32, me)) else { return };
    let speed = if ratio < RATIO_MIN { 0.0 } else { profile.speed(ratio) };
    (p.velocity[0], p.velocity[1]) = (-asked.sin() * speed, asked.cos() * speed);
    p.gait = if speed == 0.0 { Gait::Still } else { p.gait.faster(Gait::from_speed(speed)) };
}

const RATIO_MIN: f32 = 0.1;
pub fn format_line(p: &Pose) -> String {
    let g = match p.gait {
        Gait::Still => 0,
        Gait::Walk => 1,
        Gait::Run => 2,
        Gait::Sprint => 3,
    };
    format!(
        "{} {:.3} {:.3} {:.3} {:.4} {:.3} {:.3} {:.3} {g} {}",
        p.time_ms, p.position[0], p.position[1], p.position[2], p.heading, p.velocity[0], p.velocity[1], p.velocity[2], p.flags
    )
}

pub fn parse_line(line: &str) -> Option<Pose> {
    let v: Vec<&str> = line.split_whitespace().collect();
    if v.len() != 9 && v.len() != 10 {
        return None;
    }
    let f = |i: usize| v[i].parse::<f32>().ok();
    let gait = match v[8] {
        "0" => Gait::Still,
        "1" => Gait::Walk,
        "2" => Gait::Run,
        "3" => Gait::Sprint,
        _ => return None,
    };
    Some(Pose {
        time_ms: v[0].parse().ok()?,
        position: [f(1)?, f(2)?, f(3)?],
        heading: f(4)?,
        velocity: [f(5)?, f(6)?, f(7)?],
        gait,
        flags: match v.get(9) {
            Some(g) => g.parse().ok()?,
            None => 0,
        },
        dead: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_reads_back_as_written() {
        let p = Pose { time_ms: 1234, position: [1.5, -2.25, 7.0], heading: 0.785, velocity: [1.4, 0.0, -0.1], gait: Gait::Run, flags: 0x21, dead: false };
        let back = parse_line(&format_line(&p)).unwrap();
        assert_eq!(back.time_ms, 1234);
        assert_eq!(back.gait, Gait::Run);
        assert_eq!(back.flags, 0x21);
        // Une trace d'avant les gestes : neuf colonnes.
        assert_eq!(parse_line("5 1 2 3 0.5 0 0 0 1").map(|p| (p.time_ms, p.flags)), Some((5, 0)));
        assert!((back.position[1] + 2.25).abs() < 1e-3 && (back.heading - 0.785).abs() < 1e-4);
        assert_eq!(parse_line("1 2 3"), None);
    }
}
