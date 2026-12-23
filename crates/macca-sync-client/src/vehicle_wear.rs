//! L'état d'une voiture : portières ouvertes ou arrachées, pneus crevés, vitres cassées, coque abîmée, moteur qui fume. Lu chez
//! celui qui la simule, refait sur sa copie ; redevenue neuve (réparée), la copie est recréée. La forme exacte des bosses ne
//! voyage pas. Sur un fil de script.

use macca_sync::{DOOR_GONE, VehicleWear};

use super::game::{self, Ref};

const TYRES: u32 = 8;
const WINDOWS: u32 = 8;
/// Une portière qui bouge de moins que ça, une coque abîmée de moins que ça : rien de neuf (sur 200, sur 255).
const DOOR_STEP: u8 = 10;
const HULL_STEP: u8 = 5;
const ENGINE_STEP: u8 = 8;
/// En dessous, le jeu laisse mourir un moteur, qui fume.
const DYING: f32 = 0.25;

pub fn read(v: Ref) -> VehicleWear {
    let bits = |n: u32, on: &dyn Fn(u32) -> bool| (0..n).fold(0u8, |m, i| m | u8::from(on(i)) << i);
    VehicleWear {
        doors: std::array::from_fn(|i| {
            let i = i as u32;
            if game::door_broken(v, i) { DOOR_GONE } else { game::door_angle(v, i).map_or(0, |a| (a.clamp(0.0, 1.0) * 200.0).round() as u8) }
        }),
        tyres: bits(TYRES, &|i| game::tyre_burst(v, i)),
        windows: bits(WINDOWS, &|i| !game::window_intact(v, i)),
        hull: game::hull_damage(v).map_or(0, |d| (d.clamp(0.0, 1.0) * 255.0).round() as u8),
        engine: game::engine_health(v).map_or(0, |h| ((1.0 - h.clamp(0.0, 1.0)) * 255.0).round() as u8),
    }
}

/// Assez différent de ce qui a été dit pour le redire.
pub fn changed(told: &VehicleWear, now: &VehicleWear) -> bool {
    doors_changed(told, now) || told.tyres != now.tyres || told.windows != now.windows || told.hull.abs_diff(now.hull) >= HULL_STEP || (told.hull != 0 && now.hull == 0) || told.engine.abs_diff(now.engine) >= ENGINE_STEP || (told.engine != now.engine && (now.engine == 0 || now.engine == u8::MAX))
}

/// Une portière ouverte, fermée ou arrachée depuis ce qui a été dit.
pub fn doors_changed(told: &VehicleWear, now: &VehicleWear) -> bool {
    told.doors.iter().zip(now.doors).any(|(&a, b)| a != b && (a == DOOR_GONE || b == DOOR_GONE || a.abs_diff(b) >= DOOR_STEP || a.min(b) == 0))
}

/// Une portière qu'un autre joueur dit ouverte au-delà (sur 200) s'ouvre ici ; dite fermée, elle se referme. Entre les deux,
/// rien : posée à chaque ouverture dite, elle battait (banc prise-7).
const DOOR_OPEN_AT: u8 = 60;

/// Ce que devient ici une portière : ouverte (vrai), refermée (faux), ou laissée.
pub fn door_move(had: u8, told: u8) -> Option<bool> {
    if told == DOOR_GONE || had == DOOR_GONE {
        None
    } else if told >= DOOR_OPEN_AT && had < DOOR_OPEN_AT {
        Some(true)
    } else if told == 0 && had >= DOOR_STEP {
        Some(false)
    } else {
        None
    }
}

/// Les portières qu'un autre joueur ouvre ou ferme pour monter dans une voiture que je simule : ouvertes ou refermées ici, jamais
/// arrachées ; combien ont bougé. Mon état les redit ensuite à tous.
pub fn take_doors(v: Ref, told: &VehicleWear) -> usize {
    let mut moved = 0;
    for (i, &want) in told.doors.iter().enumerate() {
        let door = i as u32;
        let had = if game::door_broken(v, door) { DOOR_GONE } else { game::door_angle(v, door).map_or(0, |a| (a.clamp(0.0, 1.0) * 200.0).round() as u8) };
        match door_move(had, want) {
            Some(true) => game::open_door(v, door),
            Some(false) => game::shut_door(v, door),
            None => continue,
        }
        moved += 1;
    }
    moved
}

/// Ce qui ne se répare pas sur la copie : une portière ou une vitre revenues, une coque redressée.
fn renewed(had: &VehicleWear, wanted: &VehicleWear) -> bool {
    let doors = had.doors.iter().zip(wanted.doors).any(|(&a, b)| a == DOOR_GONE && b != DOOR_GONE);
    doors || had.windows & !wanted.windows != 0 || (had.hull > HULL_STEP && wanted.hull == 0)
}

/// L'état voulu, remis à la copie `v` qui a déjà reçu `given` (rien à sa naissance). Faux : elle doit être recréée, neuve.
pub fn apply(v: Ref, given: &VehicleWear, wanted: &VehicleWear) -> bool {
    let kept = !renewed(given, wanted);
    if kept {
        put(v, given, wanted);
    }
    kept
}

/// Les différences, remises à `v` ; ce qui ne se répare pas y reste.
pub fn put(v: Ref, given: &VehicleWear, wanted: &VehicleWear) {
    for (i, (&had, &want)) in given.doors.iter().zip(&wanted.doors).enumerate().filter(|(_, (a, b))| a != b) {
        match want {
            DOOR_GONE => game::break_door(v, i as u32),
            _ => game::set_door(v, i as u32, f32::from(want.min(200)) / 200.0),
        }
        tracing::debug!(target: "macca_bridge", "véhicules : portière {i} : {had} -> {want}");
    }
    for i in (0..TYRES).filter(|i| (given.tyres ^ wanted.tyres) >> i & 1 != 0) {
        if wanted.tyres >> i & 1 != 0 { game::burst_tyre(v, i) } else { game::fix_tyre(v, i) }
    }
    // Une vitre que le modèle n'a pas se lit cassée des deux côtés.
    for i in (0..WINDOWS).filter(|i| wanted.windows >> i & 1 != 0 && given.windows >> i & 1 == 0 && game::window_intact(v, *i)) {
        game::break_window(v, i);
    }
    if wanted.hull > given.hull {
        game::damage_hull(v, f32::from(wanted.hull) / 255.0);
    }
    if wanted.engine != given.engine {
        // Mis à 0 d'un coup, un moteur ne fume pas : il meurt de lui-même depuis DYING, comme celui de son joueur.
        let health = 1.0 - f32::from(wanted.engine) / 255.0;
        if health >= DYING || 1.0 - f32::from(given.engine) / 255.0 > DYING {
            game::set_engine_health(v, health.max(DYING));
        }
        tracing::debug!(target: "macca_bridge", "véhicules : moteur {} -> {}", given.engine, wanted.engine);
    }
}

/// Une portière restée loin de ce qu'on lui a demandé (sur 200) ; un battement ne compte pas.
fn door_missed(had: u8, want: u8) -> bool {
    want != DOOR_GONE && had.abs_diff(want) > DOOR_OPEN_AT
}

/// Redemande à la copie les portières que le jeu n'a pas bougées ; combien.
pub fn doors_again(v: Ref, wanted: &VehicleWear) -> usize {
    let missed = |i: u32, want: u8| !game::door_broken(v, i) && game::door_angle(v, i).is_some_and(|a| door_missed((a.clamp(0.0, 1.0) * 200.0) as u8, want));
    let mut again = 0;
    for (i, &want) in wanted.doors.iter().enumerate().filter(|(i, want)| missed(*i as u32, **want)) {
        game::set_door(v, i as u32, f32::from(want.min(200)) / 200.0);
        again += 1;
    }
    again
}

/// L'état voulu, avec les vitres que ce modèle n'a pas (`born`, lu à sa naissance) : dites ou non par l'autre, elles ne sont pas réparées.
pub fn for_model(wanted: &VehicleWear, born: Option<&VehicleWear>) -> VehicleWear {
    VehicleWear { windows: wanted.windows | born.map_or(0, |b| b.windows), ..*wanted }
}

/// Ce qu'un autre a cassé en tirant sur ma voiture : refait sur elle, et redit par elle.
pub fn suffer(v: Ref, tyres: u8, windows: u8) {
    for i in (0..TYRES).filter(|&i| tyres >> i & 1 != 0 && !game::tyre_burst(v, i)) {
        game::burst_tyre(v, i);
    }
    for i in (0..WINDOWS).filter(|&i| windows >> i & 1 != 0 && game::window_intact(v, i)) {
        game::break_window(v, i);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEW: VehicleWear = VehicleWear { doors: [0; 6], tyres: 0, windows: 0b1100_0000, hull: 0, engine: 0 };

    #[test]
    fn a_door_another_player_opens_is_opened_or_shut_here_never_set_halfway() {
        assert_eq!(door_move(0, 110), Some(true));
        assert_eq!(door_move(0, 30), None, "à peine entrouverte : rien");
        assert_eq!(door_move(180, 110), None, "déjà ouverte");
        assert_eq!(door_move(180, 0), Some(false), "fermée chez lui");
        assert_eq!(door_move(3, 0), None);
        assert_eq!(door_move(DOOR_GONE, 200), None, "arrachée ici");
        assert_eq!(door_move(0, DOOR_GONE), None, "jamais arrachée par un autre");
    }

    #[test]
    fn a_door_that_did_not_move_is_asked_again() {
        assert!(door_missed(0, 199) && door_missed(200, 0));
        assert!(!door_missed(180, 200) && !door_missed(20, 0), "elle bat, ou finit de bouger");
        assert!(!door_missed(0, DOOR_GONE), "une portière arrachée se retire, elle ne s'ouvre pas");
    }

    #[test]
    fn what_shows_is_told() {
        assert!(!changed(&NEW, &NEW));
        assert!(changed(&NEW, &VehicleWear { doors: [4, 0, 0, 0, 0, 0], ..NEW }), "une portière qui s'ouvre");
        let open = VehicleWear { doors: [100, 0, 0, 0, 0, 0], ..NEW };
        assert!(!changed(&open, &VehicleWear { doors: [105, 0, 0, 0, 0, 0], ..NEW }));
        assert!(changed(&NEW, &VehicleWear { tyres: 1, ..NEW }) && !changed(&NEW, &VehicleWear { hull: 3, ..NEW }));
    }

    /// Un état sans les vitres que le modèle n'a pas faisait refaire la voiture sans fin.
    #[test]
    fn windows_the_model_lacks_are_not_repaired() {
        let told = VehicleWear { windows: 1, ..Default::default() };
        assert!(renewed(&NEW, &told), "telle quelle");
        assert!(!renewed(&NEW, &for_model(&told, Some(&NEW))));
        assert!(renewed(&for_model(&told, Some(&NEW)), &for_model(&VehicleWear::default(), Some(&NEW))), "une vraie vitre remise");
    }

    #[test]
    fn a_repaired_car_is_made_anew() {
        let hurt = VehicleWear { doors: [DOOR_GONE, 0, 0, 0, 0, 0], tyres: 1, windows: 0b1100_0001, hull: 90, engine: 0 };
        assert!(renewed(&hurt, &NEW) && !renewed(&NEW, &hurt));
        assert!(!renewed(&VehicleWear { tyres: 1, ..NEW }, &NEW), "un pneu se répare");
        assert!(changed(&NEW, &VehicleWear { engine: 120, ..NEW }) && !renewed(&VehicleWear { engine: 120, ..NEW }, &NEW), "un moteur aussi");
    }
}
