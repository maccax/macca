//! La coupe de la population de mon jeu : quand je reçois celle d'un fournisseur (receveur), ou quand une densité du serveur vaut
//! 0 (les densités ne font qu'arrêter les naissances). Mes passants près de moi sont cachés d'un coup, puis effacés par la file des
//! départs (un par image : `DeletePed` coûte 0,5 ms). Jamais une entité des scripts
//! (seulement cachée quand elle double une copie : l'ombre), un animal, un oiseau, un corps près de moi, ni ce qui est au réseau.

use std::collections::{HashMap, HashSet};

use super::game::{self, Ref};
use super::game::pools::{self, PED_POOL, VEHICLE_POOL, world_position};
use macca_sync::{KIND_PED, KIND_VEHICLE};

/// Ce qui se coupe : passants, circulation, garées.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Kinds {
    pub peds: bool,
    pub traffic: bool,
    pub parked: bool,
}

impl Kinds {
    pub const ALL: Kinds = Kinds { peds: true, traffic: true, parked: true };

    pub fn any(self) -> bool {
        self.peds || self.traffic || self.parked
    }
}

/// Un passage toutes les PASS_MS, jusqu'à RADIUS_M de moi (la zone d'entrée du serveur : au-delà, aucune copie) ; cachés d'un coup
/// jusqu'à HIDE_M.
const PASS_MS: u64 = 250;
const RADIUS_M: f32 = 150.0;
const HIDE_M: f32 = 60.0;
/// Les garées jusqu'à PARKED_M (le fournisseur partage les siennes jusque-là), après PARKED_DELAY_MS : la mienne peut devenir la copie.
const PARKED_M: f32 = 90.0;
const PARKED_DELAY_MS: u64 = 3000;
/// Un corps reste près de moi.
const CORPSE_M: f32 = 45.0;
/// Une entité des scripts à cette distance d'une copie du même modèle est son ombre (le personnel d'un magasin).
const SHADOW_M: f32 = 1.5;
/// Mis dans la file des départs par passage, pour qu'elle en efface un par image.
const PEDS_PER_PASS: usize = 6;
const VEHICLES_PER_PASS: usize = 3;

/// Ce que la coupe sait d'une entité de mon jeu.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Seen {
    pub kind: u8,
    pub away: f32,
    pub human: bool,
    pub mission: bool,
    pub dead: bool,
    /// Un personnage assis : il part avec son véhicule.
    pub in_vehicle: bool,
    /// Un véhicule sans conducteur, à l'arrêt.
    pub parked: bool,
    /// Une copie du même modèle tout près.
    pub doubles_copy: bool,
    /// Un joueur, une marionnette ou une copie à bord.
    pub carries_us: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fate {
    Keep,
    /// Cachée tant qu'elle double une copie.
    Shadow,
    Delete,
}

pub(super) fn fate(s: &Seen, kinds: Kinds, parked_due: bool) -> Fate {
    if s.away > RADIUS_M {
        return Fate::Keep;
    }
    if s.kind == KIND_PED {
        if !s.human {
            return Fate::Keep;
        }
        if s.mission {
            return if s.doubles_copy && s.away <= HIDE_M { Fate::Shadow } else { Fate::Keep };
        }
        if s.in_vehicle || !kinds.peds || (s.dead && s.away <= CORPSE_M) {
            return Fate::Keep;
        }
        return Fate::Delete;
    }
    if s.mission || s.carries_us {
        return Fate::Keep;
    }
    match s.parked {
        true if kinds.parked && parked_due && s.away <= PARKED_M => Fate::Delete,
        false if kinds.traffic => Fate::Delete,
        _ => Fate::Keep,
    }
}

#[derive(Default)]
pub struct Suppress {
    /// Mes passants cachés, pas encore dans la file des départs.
    hidden: HashSet<Ref>,
    /// Les entités des scripts cachées parce qu'elles doublent une copie.
    shadows: HashSet<Ref>,
    /// Humain ou non (un animal, un oiseau : jamais coupé), relevé une fois par entité.
    humans: HashMap<Ref, bool>,
    /// Les véhicules des scripts, relevés une fois.
    kept: HashSet<Ref>,
    /// À nous, à effacer : les reprises quand je deviens receveur.
    ours: Vec<(Ref, bool)>,
    pass_ms: u64,
    /// Depuis quand la circulation garée est coupée.
    since_ms: Option<u64>,
    /// Mis dans la file des départs depuis le dernier relevé : passants, véhicules.
    pub cut: (u32, u32),
}

impl Suppress {
    /// Une entité à nous qui ne sert plus (une reprise, quand je reçois la population d'un autre) : cachée et effacée.
    pub fn drop_ours(&mut self, e: Ref, vehicle: bool) {
        self.ours.push((e, vehicle));
    }

    /// `kinds` : ce qui se coupe ; `exclude` : le réseau (mes véhicules, les marionnettes, les copies, ceux qui partent) ; `shared` :
    /// ce que je partage ou ai repris ; `copies` : les marionnettes des personnages, pour l'ombre.
    pub fn update(&mut self, kinds: Kinds, me: Ref, exclude: &[Ref], shared: &dyn Fn(Ref) -> bool, copies: &[Ref], now_ms: u64) {
        for (e, vehicle) in std::mem::take(&mut self.ours) {
            game::crowd::hide(e, true);
            super::take_away(e, vehicle);
        }
        if !kinds.any() {
            // Plus rien à couper : ceux qui sont encore cachés reviennent.
            for e in self.hidden.drain().chain(self.shadows.drain()) {
                if game::exists(e) {
                    game::crowd::hide(e, false);
                }
            }
            self.since_ms = None;
            return;
        }
        if !kinds.parked {
            self.since_ms = None;
        }
        let since = *self.since_ms.get_or_insert(now_ms);
        if now_ms < self.pass_ms + PASS_MS {
            return;
        }
        self.pass_ms = now_ms;
        let _c = super::cost::section("pop. coupe");
        self.pass(kinds, me, &|e| exclude.contains(&e) || shared(e), copies, now_ms >= since + PARKED_DELAY_MS);
    }

    fn pass(&mut self, kinds: Kinds, me: Ref, ours: &dyn Fn(Ref) -> bool, copies: &[Ref], parked_due: bool) {
        let Some(here) = game::coords(me) else { return };
        let away = |p: [f32; 3]| ((p[0] - here[0]).powi(2) + (p[1] - here[1]).powi(2) + (p[2] - here[2]).powi(2)).sqrt();
        // Les véhicules où est assis l'un des nôtres (moi, une marionnette), ou un personnage d'un script.
        let mut aboard: HashSet<Ref> = std::iter::once(me).chain(copies.iter().copied()).filter_map(game::vehicle_of).collect();
        let copy_spots: Vec<([f32; 3], Ref)> = copies.iter().filter_map(|&c| Some((game::coords(c)?, c))).collect();
        let (mut humans, mut seen_hidden, mut seen_shadows) = (HashMap::new(), HashSet::new(), HashSet::new());
        // Mes passants à effacer, du plus proche au plus lointain ; les occupants de chaque véhicule de mon jeu.
        let mut walkers: Vec<(f32, Ref)> = Vec::new();
        let mut occupants: HashMap<Ref, Vec<Ref>> = HashMap::new();
        for address in pools::alive(PED_POOL) {
            let Some(at) = world_position(address) else { continue };
            let d = away(at);
            if d > RADIUS_M {
                continue;
            }
            let e = crate::script::reference(address);
            if e == [0; 2] || e == me || ours(e) {
                continue;
            }
            let human = self.humans.get(&e).copied().unwrap_or_else(|| game::crowd::human(e));
            humans.insert(e, human);
            if !human {
                continue;
            }
            let vehicle = game::vehicle_of(e);
            let mission = game::crowd::mission(e);
            if let Some(v) = vehicle {
                if mission {
                    aboard.insert(v);
                } else {
                    occupants.entry(v).or_default().push(e);
                }
            }
            let doubles_copy = mission && d <= HIDE_M && copy_spots.iter().any(|&(p, c)| {
                ((p[0] - at[0]).powi(2) + (p[1] - at[1]).powi(2)).sqrt() <= SHADOW_M && game::model(c) == game::model(e)
            });
            let seen = Seen {
                kind: KIND_PED,
                away: d,
                human,
                mission,
                dead: !mission && d <= CORPSE_M && game::is_dead(e),
                in_vehicle: vehicle.is_some(),
                doubles_copy,
                ..Seen::default()
            };
            match fate(&seen, kinds, parked_due) {
                Fate::Keep => {}
                Fate::Shadow => {
                    seen_shadows.insert(e);
                    if self.shadows.insert(e) {
                        game::crowd::hide(e, true);
                    }
                }
                Fate::Delete => {
                    seen_hidden.insert(e);
                    if d <= HIDE_M && self.hidden.insert(e) {
                        game::crowd::hide(e, true);
                    }
                    walkers.push((d, e));
                }
            }
        }
        self.humans = humans;
        // Une ombre qui ne double plus de copie, un caché qui n'est plus à effacer (assis, parti plus loin) : rendus.
        let back: Vec<Ref> = self.hidden.iter().filter(|e| !seen_hidden.contains(*e))
            .chain(self.shadows.iter().filter(|e| !seen_shadows.contains(*e))).copied().collect();
        for e in back {
            self.hidden.remove(&e);
            self.shadows.remove(&e);
            if game::exists(e) {
                game::crowd::hide(e, false);
            }
        }
        walkers.sort_by(|a, b| a.0.total_cmp(&b.0));
        for &(_, e) in walkers.iter().take(PEDS_PER_PASS) {
            self.hidden.remove(&e);
            game::crowd::hide(e, true);
            super::take_away(e, false);
            self.cut.0 += 1;
        }
        let mut kept = HashSet::new();
        let mut cars: Vec<(f32, Ref)> = Vec::new();
        for address in pools::alive(VEHICLE_POOL) {
            let Some(at) = world_position(address) else { continue };
            let d = away(at);
            if d > RADIUS_M {
                continue;
            }
            let v = crate::script::reference(address);
            if v == [0; 2] || ours(v) {
                continue;
            }
            // Un véhicule des scripts le reste.
            if self.kept.contains(&v) || game::crowd::mission(v) {
                kept.insert(v);
                continue;
            }
            let driven = occupants.contains_key(&v) || aboard.contains(&v) || !game::seat_free(v, -1);
            let parked = !driven && game::velocity(v).is_none_or(|s| s[0] * s[0] + s[1] * s[1] + s[2] * s[2] < 0.25);
            let seen = Seen { kind: KIND_VEHICLE, away: d, parked, carries_us: aboard.contains(&v), ..Seen::default() };
            if fate(&seen, kinds, parked_due) == Fate::Delete {
                cars.push((d, v));
            }
        }
        self.kept = kept;
        cars.sort_by(|a, b| a.0.total_cmp(&b.0));
        for &(_, v) in cars.iter().take(VEHICLES_PER_PASS) {
            // Ses occupants d'abord (de mon jeu seulement : un des nôtres ou d'un script l'aurait gardé).
            for &p in occupants.get(&v).into_iter().flatten() {
                game::crowd::hide(p, true);
                super::take_away(p, false);
            }
            game::crowd::hide(v, true);
            super::take_away(v, true);
            self.cut.1 += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cut_never_touches_scripts_animals_corpses_or_us() {
        let walker = Seen { kind: KIND_PED, away: 30.0, human: true, ..Seen::default() };
        assert_eq!(fate(&walker, Kinds::ALL, false), Fate::Delete);
        assert_eq!(fate(&Seen { away: 150.0, ..walker }, Kinds::ALL, false), Fate::Delete, "effacé jusqu'à 150 m");
        assert_eq!(fate(&Seen { away: 151.0, ..walker }, Kinds::ALL, false), Fate::Keep);
        assert_eq!(fate(&walker, Kinds { peds: false, ..Kinds::ALL }, false), Fate::Keep, "les passants gardés");
        assert_eq!(fate(&Seen { human: false, ..walker }, Kinds::ALL, false), Fate::Keep, "un animal, un oiseau : chacun les siens");
        assert_eq!(fate(&Seen { mission: true, ..walker }, Kinds::ALL, false), Fate::Keep, "jamais une entité des scripts");
        assert_eq!(fate(&Seen { mission: true, doubles_copy: true, ..walker }, Kinds::ALL, false), Fate::Shadow);
        assert_eq!(fate(&Seen { mission: true, doubles_copy: true, away: 80.0, ..walker }, Kinds::ALL, false), Fate::Keep);
        assert_eq!(fate(&Seen { dead: true, ..walker }, Kinds::ALL, false), Fate::Keep, "un corps près de moi");
        assert_eq!(fate(&Seen { dead: true, away: 60.0, ..walker }, Kinds::ALL, false), Fate::Delete);
        assert_eq!(fate(&Seen { in_vehicle: true, ..walker }, Kinds::ALL, false), Fate::Keep, "il part avec son véhicule");
        let car = Seen { kind: KIND_VEHICLE, away: 30.0, ..Seen::default() };
        assert_eq!(fate(&car, Kinds::ALL, false), Fate::Delete, "la circulation");
        assert_eq!(fate(&car, Kinds { traffic: false, ..Kinds::ALL }, false), Fate::Keep);
        assert_eq!(fate(&Seen { carries_us: true, ..car }, Kinds::ALL, false), Fate::Keep, "un des nôtres à bord");
        assert_eq!(fate(&Seen { mission: true, ..car }, Kinds::ALL, false), Fate::Keep);
        let parked = Seen { parked: true, ..car };
        assert_eq!(fate(&parked, Kinds::ALL, false), Fate::Keep, "les garées attendent la population du fournisseur");
        assert_eq!(fate(&parked, Kinds::ALL, true), Fate::Delete);
        assert_eq!(fate(&Seen { away: 100.0, ..parked }, Kinds::ALL, true), Fate::Keep, "au-delà de 90 m");
        assert_eq!(fate(&parked, Kinds { parked: false, ..Kinds::ALL }, true), Fate::Keep);
    }
}
