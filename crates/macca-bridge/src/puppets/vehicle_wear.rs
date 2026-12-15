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
    let doors = told.doors.iter().zip(now.doors).any(|(&a, b)| a != b && (a == DOOR_GONE || b == DOOR_GONE || a.abs_diff(b) >= DOOR_STEP || a.min(b) == 0));
    doors || told.tyres != now.tyres || told.windows != now.windows || told.hull.abs_diff(now.hull) >= HULL_STEP || (told.hull != 0 && now.hull == 0) || told.engine.abs_diff(now.engine) >= ENGINE_STEP || (told.engine != now.engine && (now.engine == 0 || now.engine == u8::MAX))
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
