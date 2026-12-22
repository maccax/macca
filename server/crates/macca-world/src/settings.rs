//! Les réglages de la synchronisation. Les zones et les plafonds se règlent par les convars `sync_*` de
//! `config_sv.cfg` ; le reste garde ses valeurs par défaut.

/// Les cases distantes de la liaison du jeu : les deux plafonds ensemble, au plus.
pub const MAX_VISIBLE: usize = 512;

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Battements par seconde, ceux de la grille commune du serveur ; le format des poses suppose 60.
    pub hz: u32,
    /// En mètres (`sync_zoneEnterMeters`).
    pub enter_m: f32,
    /// En mètres (`sync_zoneExitMeters`), plus que l'entrée : une entité au bord n'entre et ne sort pas à chaque pas.
    pub exit_m: f32,
    /// Par joueur, les plus proches d'abord (`sync_maxVisiblePeds`).
    pub max_peds: usize,
    /// Par joueur, les plus proches d'abord (`sync_maxVisibleVehicles`).
    pub max_vehicles: usize,
    /// Le relais : chaque battement jusqu'à `near_m`, un sur `mid_step` jusqu'à `mid_m`, un sur `far_step` au-delà.
    pub near_m: f32,
    pub mid_m: f32,
    pub mid_step: u64,
    pub far_step: u64,
    /// La zone d'un joueur est refaite tous les `zone_step` battements, les joueurs répartis ; au battement suivant
    /// s'il arrive, change d'instance ou revient d'une coupure.
    pub zone_step: u64,
    /// En µs ; une pose datée plus loin dans le futur est écartée et notée.
    pub future_max_us: u64,
    /// En µs ; une pose plus vieille est écartée et notée.
    pub age_max_us: u64,
    /// En m/s, depuis la pose précédente ou la vitesse déclarée ; au-delà : notée au journal, mais acceptée
    /// (`sync_maxPedSpeed`, `sync_maxVehicleSpeed`), sauf avec `speed_check` à « corriger ».
    pub max_ped_speed: f32,
    pub max_vehicle_speed: f32,
    /// `sync_speedCheck` : observer (par défaut : noter et accepter) ou corriger (écarter, la dernière pose gardée).
    pub speed_check: SpeedCheck,
    /// En mètres : au-delà du plafond de vitesse, un saut plus long est noté comme une téléportation.
    pub teleport_m: f32,
    /// En µs : une ligne du journal par joueur et par motif au plus.
    pub log_period_us: u64,
    /// Le côté des cases de la grille des positions, en mètres.
    pub cell_m: f32,
    /// En µs par battement, pour lire les lots arrivés ; la suite au battement suivant.
    pub receive_max_us: u64,
    /// Les coups entre joueurs transmis (`sync_playerDamage`, vrai par défaut).
    pub player_damage: bool,
    /// Un joueur peut prendre la place d'un autre dans un véhicule (`sync_carjack`, vrai par défaut).
    pub carjack: bool,
    /// Les objets que tient un joueur se voient chez les autres (`sync_heldObjects`, vrai par défaut).
    pub held_objects: bool,
    /// Les pièces et la lampe de l'arme d'un joueur se voient chez les autres (`sync_weaponParts`, vrai par défaut).
    pub weapon_parts: bool,
    /// La coiffure, la barbe, le maquillage, les tatouages et la corpulence d'un joueur se voient chez les autres (`sync_appearance`, vrai par défaut).
    pub appearance: bool,
    /// Un joueur rendu invisible ou transparent par un script l'est aussi chez les autres (`sync_opacity`, vrai par défaut).
    pub opacity: bool,
    /// Un joueur mouillé ou en sueur par un script l'est aussi chez les autres (`sync_moisture`, vrai par défaut).
    pub moisture: bool,
    /// Les portes que pousse un joueur s'ouvrent aussi chez les autres (`sync_doors`, vrai par défaut).
    pub doors: bool,
    /// Une vitre cassée à la main par un joueur casse aussi chez les autres (`sync_glass`, vrai par défaut).
    pub glass: bool,
    /// Un objet du décor qu'un joueur prend, pose ou lance (une bouteille sur une table) se déplace aussi chez les autres (`sync_looseObjects`, vrai
    /// par défaut).
    pub loose_objects: bool,
    /// Une arme tombée (d'un mort, d'un joueur désarmé) est la même chez tous, et un seul la ramasse (`sync_droppedWeapons`, vrai par défaut).
    pub dropped_weapons: bool,
    /// Les explosions d'un joueur et ce qu'il lance se voient chez les autres, avec leurs dégâts (`sync_explosions`, vrai par défaut ; jamais
    /// sans dégâts entre joueurs).
    pub blasts: bool,
    /// Ce que dit le personnage d'un joueur s'entend chez les autres (`sync_speech`, vrai par défaut).
    pub speech: bool,
    /// La pose du corps des joueurs à cette distance au plus, en mètres (`sync_bodyMeters` ; 0 : jamais), puis jusqu'à 1,15 fois cette
    /// distance tant qu'elle passe, dans ce budget par joueur qui les voit, en octets par seconde (`sync_bodyBytesPerSecond`) : un voisin
    /// en prend 4 000 à 30 poses par seconde.
    pub body_m: f32,
    pub body_bytes_per_second: usize,
    /// Essais seulement (`dev_robotMirror`) : ces joueurs refont ce que font les autres, décalés d'autant.
    pub mirror: &'static [(u32, [f32; 3])],
    /// Essais seulement (`dev_robotPopulation`) : la population de chacun lui revient en double, décalée de même.
    pub mirror_population: bool,
    /// Qui fait vivre la population (`population_mode`) : un fournisseur par zone (par défaut), ou chacun la sienne.
    pub population: PopulationMode,
    /// Les zones de la population (`population_areaJoinMeters`, `population_areaLeaveMeters`, `population_areaDwellMs`).
    pub areas: crate::areas::AreaSettings,
    /// Au plus tant d'entités créées pour tous par les scripts d'un joueur (`sync_maxScriptEntities`), et si elles sont permises (`sv_entityLockdown`).
    pub max_script_entities: usize,
    pub lockdown: Lockdown,
}

/// Ce que les scripts des joueurs peuvent créer pour tous (`sv_entityLockdown`). La population, la voiture d'un joueur, ce qu'il tient et le
/// décor qu'il déplace sont à Macca : ils n'y passent jamais.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lockdown {
    #[default]
    Inactive,
    /// Rien. `strict` ferme ailleurs aussi la population, qui a ici ses propres réglages (`population_mode`, les densités).
    Closed,
}

impl Lockdown {
    pub fn read(text: &str) -> Option<Lockdown> {
        match text.trim().to_ascii_lowercase().as_str() {
            "inactive" => Some(Lockdown::Inactive),
            "relaxed" | "strict" => Some(Lockdown::Closed),
            _ => None,
        }
    }
}

/// `population_mode` : `shared`, un fournisseur par zone (par défaut) ; `local`, chacun la sienne,
/// aucun `Spawn` accepté.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PopulationMode {
    #[default]
    Shared,
    Local,
}

impl PopulationMode {
    pub fn read(text: &str) -> Option<PopulationMode> {
        match text.trim().to_ascii_lowercase().as_str() {
            "shared" => Some(PopulationMode::Shared),
            "local" => Some(PopulationMode::Local),
            _ => None,
        }
    }
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            hz: 60,
            enter_m: 150.0,
            exit_m: 180.0,
            max_peds: 64,
            max_vehicles: 96,
            near_m: 50.0,
            mid_m: 100.0,
            mid_step: 2,
            far_step: 6,
            zone_step: 6,
            future_max_us: 250_000,
            age_max_us: 1_000_000,
            max_ped_speed: 60.0,
            max_vehicle_speed: 150.0,
            speed_check: SpeedCheck::Observe,
            teleport_m: 100.0,
            log_period_us: 10_000_000,
            cell_m: 64.0,
            receive_max_us: 4_000,
            player_damage: true,
            carjack: true,
            held_objects: true,
            weapon_parts: true,
            appearance: true,
            opacity: true,
            moisture: true,
            doors: true,
            glass: true,
            loose_objects: true,
            dropped_weapons: true,
            blasts: true,
            speech: true,
            body_m: 30.0,
            body_bytes_per_second: 24_000,
            mirror: &[],
            mirror_population: false,
            population: PopulationMode::Shared,
            areas: crate::areas::AreaSettings::default(),
            max_script_entities: 50,
            lockdown: Lockdown::Inactive,
        }
    }
}

/// Ce que le serveur fait d'une pose trop rapide ou d'un saut (la zone grise ; l'impossible est toujours écarté).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpeedCheck {
    /// Noter au journal et accepter (par défaut : les téléportations des scripts passent).
    #[default]
    Observe,
    /// Écarter et garder la dernière pose admise ; écarte aussi les téléportations faites par un script du joueur.
    Correct,
}

impl SpeedCheck {
    pub fn read(text: &str) -> Option<SpeedCheck> {
        match text.trim().to_ascii_lowercase().as_str() {
            "observe" => Some(SpeedCheck::Observe),
            "correct" => Some(SpeedCheck::Correct),
            _ => None,
        }
    }
}

/// L'empreinte d'un nom du jeu (joaat, sans casse).
pub fn joaat(name: &str) -> u32 {
    let mut h: u32 = 0;
    for b in name.bytes().map(|b| b.to_ascii_lowercase()) {
        h = h.wrapping_add(u32::from(b));
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

impl Settings {
    /// L'erreur est en français, pour le journal du serveur.
    pub fn check(&self) -> Result<(), String> {
        let positive = |x: f32| x.is_finite() && x > 0.0;
        if !(30..=120).contains(&self.hz) {
            return Err(format!("le battement de la synchronisation doit aller de 30 à 120 par seconde (reçu {})", self.hz));
        }
        if !positive(self.max_ped_speed) || !positive(self.max_vehicle_speed) {
            return Err(format!(
                "les plafonds de vitesse ({} m/s à pied, {} m/s en véhicule) doivent être positifs",
                self.max_ped_speed, self.max_vehicle_speed
            ));
        }
        if !positive(self.enter_m) || !positive(self.exit_m) || self.exit_m < self.enter_m {
            return Err(format!(
                "la zone d'entrée ({} m) et celle de sortie ({} m) doivent être positives, la sortie au moins aussi grande",
                self.enter_m, self.exit_m
            ));
        }
        if self.enter_m > 2_000.0 || self.exit_m > 2_000.0 {
            return Err(format!("les zones vont jusqu'à 2 000 m (reçu {} et {})", self.enter_m, self.exit_m));
        }
        if self.max_peds + self.max_vehicles > MAX_VISIBLE {
            return Err(format!(
                "{} personnages et {} véhicules visibles : {MAX_VISIBLE} au plus ensemble (les cases de la liaison du jeu)",
                self.max_peds, self.max_vehicles
            ));
        }
        if !positive(self.near_m) || self.mid_m < self.near_m || !positive(self.cell_m) {
            return Err("les seuils du relais et le côté des cases doivent être positifs".to_owned());
        }
        if !(0.0..=200.0).contains(&self.body_m) {
            return Err(format!("la pose du corps va jusqu'à 200 m (reçu {})", self.body_m));
        }
        if self.mid_step == 0 || self.far_step == 0 || self.zone_step == 0 {
            return Err("les pas du relais et des zones vont de 1 battement à plus".to_owned());
        }
        let a = &self.areas;
        if !positive(a.join_m) || !positive(a.leave_m) || a.leave_m < a.join_m || a.leave_m > 2_000.0 {
            return Err(format!(
                "les zones de la population ({} m pour y entrer, {} m pour en sortir) doivent être positives, la sortie au moins aussi \
                 grande et au plus 2 000 m",
                a.join_m, a.leave_m
            ));
        }
        if self.max_script_entities > macca_sync::SCRIPT_SLOTS {
            return Err(format!("un joueur crée {} entités de scripts au plus (reçu {})", macca_sync::SCRIPT_SLOTS, self.max_script_entities));
        }
        if a.dwell_us > 600_000_000 {
            return Err(format!("l'attente entre deux changements de zone va jusqu'à 600 000 ms (reçu {} ms)", a.dwell_us / 1000));
        }
        Ok(())
    }

    pub fn period_us(&self) -> u64 {
        1_000_000 / u64::from(self.hz.max(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_and_errors() {
        assert_eq!(Settings::default().check(), Ok(()));
        // Le civil du recensement : `56a4772d`.
        assert_eq!(joaat("ag_beuz_m_00"), 0x56a4_772d);
        assert_eq!(joaat("AG_BEUZ_M_00"), joaat("ag_beuz_m_00"));
        let r = |f: fn(&mut Settings)| {
            let mut r = Settings::default();
            f(&mut r);
            r.check()
        };
        assert!(r(|r| r.exit_m = 100.0).is_err(), "la sortie avant l'entrée");
        assert!(r(|r| r.enter_m = f32::NAN).is_err());
        assert!(r(|r| r.enter_m = 0.0).is_err());
        assert!(r(|r| r.exit_m = 5_000.0).is_err());
        assert!(r(|r| r.max_peds = 500).is_err(), "plus que les cases de la liaison");
        assert!(r(|r| r.far_step = 0).is_err());
        assert!(r(|r| r.hz = 10).is_err());
        assert!(r(|r| r.body_m = -1.0).is_err());
        assert_eq!(r(|r| r.body_m = 0.0), Ok(()), "sans la pose du corps : permis");
        assert_eq!(r(|r| r.exit_m = 150.0), Ok(()), "sans marge : permis");
        assert!(r(|r| r.areas.leave_m = 50.0).is_err(), "la sortie de zone avant l'entrée");
        assert!(r(|r| r.areas.join_m = f32::INFINITY).is_err());
        assert_eq!(r(|r| r.areas.dwell_us = 0), Ok(()), "sans attente : permis");
        assert_eq!(PopulationMode::read(" Local "), Some(PopulationMode::Local));
        assert_eq!(PopulationMode::read("partagée"), None);
        assert_eq!(Settings::default().period_us(), 16_666);
    }
}
