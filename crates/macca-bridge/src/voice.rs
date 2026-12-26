//! Le vocal, côté jeu : les touches du joueur, ses oreilles, ceux qui l'entourent, et qui parle en ce moment. Le son est dans son propre programme (`macca-voice`), derrière `macca-net`.
//!
//! Seules les touches du joueur ouvrent son micro : ni une ressource ni le serveur n'ont de quoi le faire.

use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use macca_link::game::GamePoses;
use macca_resources::host::VoiceKey;
use macca_resources::voice::{Talking, VoiceState};
use macca_voice::choose::Reaches;
use macca_voice::mix::{Ear, Place};
use macca_voice::packet::{Reach, Routes};
use macca_voice::wire::{DeviceState, FromSound, PLACES_MAX, ToSound};

use crate::lips::Lips;

/// Les places partent trente fois par seconde : l'oreille n'entend pas la différence.
const SCENE_EVERY: Duration = Duration::from_millis(33);
/// Les réglages du serveur se relisent une fois par seconde.
const RULES_EVERY: Duration = Duration::from_secs(1);
/// Les lèvres de ceux qui parlent.
const LIPS_EVERY: Duration = Duration::from_millis(100);
/// Au-delà de la plus longue portée et de cette marge, une place ne sert à rien.
const MARGIN_M: f32 = 10.0;
/// La consigne de sa bouche se redit aussi souvent : une seule perdue ne laisse ni un micro ouvert, ni une voix coupée. Sans nouvelles, le programme du son ferme de lui-même.
const TALK_AGAIN: Duration = Duration::from_millis(250);
/// Des niveaux plus vieux ne disent plus rien : le programme du son est tombé, ou se relance.
const LEVELS_LAST: Duration = Duration::from_millis(400);

#[derive(Default)]
struct Voice {
    /// Le serveur a le vocal, et le programme du son le sait.
    on: bool,
    rules_at: Option<Instant>,
    scene_at: Option<Instant>,
    lips_at: Option<Instant>,
    lips: Lips,
    reaches: Reaches,
    talk: bool,
    radio: bool,
    reach: Reach,
    /// La dernière consigne de sa bouche partie vers le son.
    told: Option<ToSound>,
    told_at: Option<Instant>,
    /// Vers où il regardait : une caméra absente un instant ne retourne pas ses oreilles.
    yaw: f32,
    levels: Vec<(u32, u8, Routes)>,
    levels_at: Option<Instant>,
    microphone: DeviceState,
    headphones: DeviceState,
}

static LINK: Mutex<Option<GamePoses>> = Mutex::new(None);
static VOICE: Mutex<Option<Voice>> = Mutex::new(None);

fn link() -> Option<GamePoses> {
    LINK.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

fn voice() -> MutexGuard<'static, Option<Voice>> {
    VOICE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn attach(link: GamePoses) {
    *LINK.lock().unwrap_or_else(|e| e.into_inner()) = Some(link);
    *voice() = Some(Voice::default());
}

/// Ce que dit le programme du son, depuis le fil de la liaison.
pub fn said(message: &[u8]) {
    let Some(m) = FromSound::read(message) else { return };
    let mut v = voice();
    let Some(v) = v.as_mut() else { return };
    match m {
        FromSound::Levels(all) => (v.levels, v.levels_at) = (all, Some(Instant::now())),
        FromSound::Devices { microphone, headphones } => {
            if (microphone, headphones) != (v.microphone, v.headphones) {
                tracing::info!(target: "macca_bridge", "vocal : micro {microphone:?}, casque {headphones:?}");
            }
            (v.microphone, v.headphones) = (microphone, headphones);
        }
        // Une trame du micro va au serveur, jamais au jeu.
        FromSound::Frame(_) => {}
    }
}

/// Une touche du vocal, pressée ou relâchée par le joueur.
pub fn key(key: VoiceKey, pressed: bool) {
    let mut v = voice();
    let Some(v) = v.as_mut().filter(|v| v.on) else { return };
    match (key, pressed) {
        (VoiceKey::Talk, _) => v.talk = pressed,
        (VoiceKey::Radio, _) => v.radio = pressed,
        (VoiceKey::Reach, true) => v.reach = next(v.reach),
        (VoiceKey::Reach, false) => {}
    }
}

fn next(reach: Reach) -> Reach {
    match reach {
        Reach::Whisper => Reach::Talk,
        Reach::Talk => Reach::Shout,
        Reach::Shout => Reach::Whisper,
    }
}

/// Ce que demandent ses touches : de près et dans son appel, et à la radio en plus s'il tient celle-là. Le serveur n'en garde que ce à quoi il a droit : sans appel, rien n'y va.
fn mouth(talk: bool, radio: bool, reach: Reach) -> ToSound {
    let usual = Routes::NEAR.with(Routes::CALL);
    ToSound::Talk { open: talk || radio, routes: if radio { usual.with(Routes::RADIO) } else { usual }, reach }
}

/// Les oreilles sont sur son personnage, tournées comme sa caméra (lacet en radians, 0 vers le nord, sens inverse des aiguilles).
fn ear(at: [f32; 3], yaw: f32) -> Ear {
    Ear { at, right: [yaw.cos(), yaw.sin(), 0.0] }
}

/// Les plus proches à portée d'oreille ; ceux qui parlent d'abord : une foule muette autour de lui ne les cache pas.
fn around(at: [f32; 3], far_m: f32, talking: &[u32], players: impl Iterator<Item = (u32, [f32; 3])>) -> Vec<(u32, Place)> {
    let distance = |p: &[f32; 3]| (0..3).map(|i| (p[i] - at[i]).powi(2)).sum::<f32>();
    let mut near: Vec<_> = players.map(|(n, p)| (distance(&p), n, p)).filter(|(d, ..)| *d < far_m * far_m).collect();
    near.sort_by(|a, b| talking.contains(&b.1).cmp(&talking.contains(&a.1)).then(a.0.total_cmp(&b.0)));
    near.into_iter().take(PLACES_MAX).map(|(_, n, at)| (n, Place { at, wall: 0.0 })).collect()
}

fn setting(name: &str) -> Option<String> {
    macca_resources::convar_client(name)
}

/// Ce serveur a-t-il le vocal, et jusqu'où portent les voix ? Le joueur l'a gardé, ou coupé dans son lanceur.
fn rules() -> (bool, Reaches) {
    let yes = |v: String| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "on");
    let on = setting("voice_enabled").is_some_and(yes) && std::env::var("BRIDGE_VOICE").as_deref() != Ok("0");
    let d = Reaches::default();
    let metres = |name: &str, usual: f32| setting(name).and_then(|v| v.trim().parse::<f32>().ok()).filter(|m| (0.0..=200.0).contains(m)).unwrap_or(usual);
    let reaches = Reaches {
        whisper_m: metres("voice_whisperMeters", d.whisper_m),
        talk_m: metres("voice_talkMeters", d.talk_m),
        shout_m: metres("voice_shoutMeters", d.shout_m),
    };
    (on, reaches)
}

/// À chaque image, après les scripts.
pub fn turn() {
    let Some(link) = link() else { return };
    let mut guard = voice();
    let Some(v) = guard.as_mut() else { return };
    let now = Instant::now();
    let due = |at: Option<Instant>, every: Duration| at.is_none_or(|at| now.duration_since(at) >= every);
    if due(v.rules_at, RULES_EVERY) {
        v.rules_at = Some(now);
        let (on, reaches) = rules();
        if on && !v.on {
            let chosen = |name: &str| std::env::var(name).unwrap_or_default();
            let devices = ToSound::Devices { microphone: chosen("BRIDGE_VOICE_MICROPHONE"), headphones: chosen("BRIDGE_VOICE_HEADPHONES") };
            // Le numéro 0 : toutes les voix, au volume choisi dans le lanceur.
            let volume = chosen("BRIDGE_VOICE_VOLUME").parse().map_or(1.0, |v: f32| v.clamp(0.0, 4.0));
            let orders = [devices, ToSound::Volume { player: 0, volume }, ToSound::Reaches(reaches)];
            v.on = orders.iter().all(|o| link.send_voice(&o.to_bytes()));
            v.reaches = reaches;
        } else if on && reaches != v.reaches && link.send_voice(&ToSound::Reaches(reaches).to_bytes()) {
            v.reaches = reaches;
        } else if !on && v.on {
            // Le serveur l'a coupé : sa bouche se ferme, même s'il tient sa touche.
            (v.on, v.talk, v.radio, v.told) = (false, false, false, None);
            v.levels.clear();
            link.send_voice(&mouth(false, false, v.reach).to_bytes());
            v.lips.close();
        }
    }
    if !v.on {
        return;
    }
    if due(v.levels_at, LEVELS_LAST) {
        v.levels.clear();
    }
    let said = mouth(v.talk, v.radio, v.reach);
    if (v.told.as_ref() != Some(&said) || due(v.told_at, TALK_AGAIN)) && link.send_voice(&said.to_bytes()) {
        (v.told, v.told_at) = (Some(said), Some(now));
    }
    if due(v.scene_at, SCENE_EVERY)
        && let Some(at) = crate::game::player_ped().and_then(crate::game::coords)
    {
        v.scene_at = Some(now);
        if let Some((_, turned)) = crate::game::gameplay_camera() {
            v.yaw = turned[2];
        }
        let players = crate::sync::chosen().players().into_iter().filter_map(|(n, e)| Some((n, crate::game::coords(e)?)));
        let talking: Vec<u32> = v.levels.iter().map(|l| l.0).collect();
        let scene = ToSound::Scene { ear: ear(at, v.yaw), places: around(at, v.reaches.farthest() + MARGIN_M, &talking, players) };
        link.send_voice(&scene.to_bytes());
    }
    if due(v.lips_at, LIPS_EVERY) && (!v.levels.is_empty() || v.lips.moving()) {
        v.lips_at = Some(now);
        let talking: Vec<(u32, u8)> = v.levels.iter().map(|l| (l.0, l.1)).collect();
        // Le numéro 0, c'est moi : je vois aussi mes lèvres.
        let (me, others) = (crate::game::player_ped(), crate::sync::chosen().players());
        v.lips.turn(now, &talking, |player| if player == 0 { me } else { others.iter().find(|o| o.0 == player).map(|o| o.1) });
    }
}

const REACHES: [(Reach, &str); 3] = [(Reach::Whisper, "whisper"), (Reach::Talk, "talk"), (Reach::Shout, "shout")];

/// Ce que l'écran doit montrer ; rien : ce serveur n'a pas le vocal.
pub fn state() -> Option<VoiceState> {
    let v = voice();
    let v = v.as_ref().filter(|v| v.on)?;
    let microphone = match v.microphone {
        DeviceState::Opening => "opening",
        DeviceState::Running => "running",
        DeviceState::Forbidden => "forbidden",
        DeviceState::Missing => "missing",
        DeviceState::Resting => "resting",
    };
    let reach = REACHES.iter().find(|r| r.0 == v.reach).map_or("talk", |r| r.1);
    Some(VoiceState { open: v.talk || v.radio, radio: v.radio, reach, metres: v.reaches.of(v.reach), microphone })
}

/// Ceux qu'on entend en ce moment, moi compris. De moi, le jeu sait quelles touches je tiens, pas si le serveur m'a mis dans un appel.
pub fn talking() -> Vec<Talking> {
    let v = voice();
    let levels = v.as_ref().filter(|v| v.on).map_or(&[][..], |v| &v.levels);
    levels.iter().filter(|l| l.1 > 0).map(|&(player, level, by)| Talking { player, level: f32::from(level) / 255.0, near: by.has(Routes::NEAR), radio: by.has(Routes::RADIO), call: player != 0 && by.has(Routes::CALL) }).collect()
}

/// Le volume d'un joueur chez moi, choisi par un script de ce serveur.
pub fn volume(player: u32, volume: f32) -> bool {
    voice().as_ref().is_some_and(|v| v.on) && link().is_some_and(|l| l.send_voice(&ToSound::Volume { player, volume }.to_bytes()))
}

/// La portée de sa voix, choisie par un script : elle n'ouvre rien, et le joueur la change encore à sa touche.
pub fn reach(name: &str) -> bool {
    let mut v = voice();
    let (Some(v), Some(r)) = (v.as_mut().filter(|v| v.on), REACHES.iter().find(|r| r.1 == name)) else { return false };
    v.reach = r.0;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_radio_key_opens_the_mouth_for_both_and_a_call_hears_both_keys() {
        let usual = Routes::NEAR.with(Routes::CALL);
        assert_eq!(mouth(false, false, Reach::Talk), ToSound::Talk { open: false, routes: usual, reach: Reach::Talk });
        assert_eq!(mouth(true, false, Reach::Shout), ToSound::Talk { open: true, routes: usual, reach: Reach::Shout });
        assert_eq!(mouth(false, true, Reach::Talk), ToSound::Talk { open: true, routes: usual.with(Routes::RADIO), reach: Reach::Talk });
        assert_eq!(next(next(next(Reach::Talk))), Reach::Talk);
    }

    #[test]
    fn the_right_ear_follows_the_camera() {
        let near = |a: [f32; 3], b: [f32; 3]| (0..3).all(|i| (a[i] - b[i]).abs() < 1e-5);
        assert!(near(ear([0.0; 3], 0.0).right, [1.0, 0.0, 0.0]), "vers le nord, l'est est à droite");
        assert!(near(ear([0.0; 3], std::f32::consts::FRAC_PI_2).right, [0.0, 1.0, 0.0]), "vers l'ouest, le nord est à droite");
    }

    #[test]
    fn only_the_nearest_are_placed() {
        let crowd = (1..=100).map(|n| (n, [n as f32, 0.0, 0.0]));
        let all = around([0.0; 3], 40.0, &[], crowd.clone().rev());
        assert_eq!((all.len(), all[0].0, all.last().unwrap().0), (39, 1, 39), "à portée, du plus proche au plus loin");
        let all = around([0.0; 3], 1000.0, &[99, 70], crowd);
        assert_eq!((all.len(), all[0].0, all[1].0, all[2].0), (PLACES_MAX, 70, 99, 1), "ceux qui parlent ont toujours leur place");
    }
}
