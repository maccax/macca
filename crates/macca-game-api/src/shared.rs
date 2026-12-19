//! Les types que les deux côtés tiennent, et les petits calculs qui vont avec, rangés comme les modules qui s'en servent.

/// La référence d'une entité, comme un script la tient (16 octets).
pub type Ref = [u64; 2];

pub mod game {
    /// Les options de la montée : reprise après une interruption ; l'occupant sorti quelle que soit sa relation à celui qui
    /// monte (comme `JackIfOccupied` du jeu précédent).
    pub const ENTER_RESUME: u32 = 1;
    pub const ENTER_JACK: u32 = 4;

    /// Les états de mouvement que le jeu connaît, par leur empreinte.
    pub mod motion {
        pub const IDLE: u32 = 0x9072_a713;
        pub const WALK: u32 = 0xd827_c3db;
        pub const RUN: u32 = 0xfff7_e7a4;
        pub const SPRINT: u32 = 0xbd88_17db;
        pub const CROUCH_IDLE: u32 = 0x43fb_099e;
        pub const CROUCH_WALK: u32 = 0x08c3_1a98;
        pub const CROUCH_RUN: u32 = 0x3593_cf09;
    }

    /// Pour un rayon, les membres des personnages seulement, comme une balle : sans leur capsule de déplacement.
    pub const RAY_LIMBS: u64 = 8;
    /// Les groupes de feux d'un véhicule.
    pub const HEADLIGHTS: u32 = 0xc6a2_c4f2;
    pub const FULL_BEAM: u32 = 0xe3a0_bac9;
    pub const BLINKERS: [u32; 2] = [0xf9c8_d7fc, 0xe91d_4563];
    /// Les os des pieds (`skel_l_foot`, `skel_r_foot`).
    pub const FEET: [u32; 2] = [0x3ec3_bb37, 0xafce_3373];
}

pub mod models {
    /// Un modèle du registre du jeu.
    #[repr(C)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct GameModel {
        pub joaat: u32,
        /// L'identité 64 bits du modèle.
        pub id: u64,
        /// Son indice dans le registre.
        pub reg_index: u32,
    }

    /// Pourquoi un modèle n'est pas utilisable.
    #[repr(u8)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum ModelError {
        /// Le jeu n'est pas celui qu'on connaît.
        NoGame,
        /// Le registre ne se lit pas (le jeu n'a pas encore fini de démarrer).
        Unreadable,
        /// Aucun modèle de cette empreinte.
        Unknown,
        /// Demandé, mais pas chargé à temps (5 s).
        Delay,
    }

    /// L'état d'un modèle demandé.
    #[repr(u8)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Status {
        /// Jamais demandé.
        Nothing,
        /// Demandé, pas encore chargé.
        Pending,
        Loaded,
        /// Pas chargé à temps, ou inutilisable (la raison).
        Failure(ModelError),
    }

    crate::plain!(GameModel, ModelError, Status);
}

pub mod tasks {
    /// Où en est une demande.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Status {
        Pending,
        /// Finie : la référence de l'entité (16 octets, comme un script la tient).
        Done([u64; 2]),
        Failure(&'static str),
    }
}

pub mod natives {
    /// Ce qu'on a le droit de faire d'une native.
    #[repr(C)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Rights {
        /// S'appelle sans réglage, par son nom.
        pub typed: bool,
        /// En exploration : appelable seulement si l'hôte le permet.
        pub exploration: bool,
        pub vm: bool,
        /// « De cette image », et on ne sait pas encore quand le jeu la lit.
        pub held_back: bool,
    }

    crate::plain!(Rights);
}

pub mod turn {
    //! Les rotations (quaternions x, y, z, w).

    pub type Quat = [f32; 4];

    pub fn conjugate(q: Quat) -> Quat {
        [-q[0], -q[1], -q[2], q[3]]
    }

    pub fn multiply(a: Quat, b: Quat) -> Quat {
        [
            a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
            a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
            a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
            a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
        ]
    }

    /// L'orientation d'une rotation du jeu (radians, ordre 2 : le lacet, puis le tangage, puis le roulis).
    pub fn attitude([pitch, roll, yaw]: [f32; 3]) -> Quat {
        let about = |axis: usize, angle: f32| {
            let mut q = [0.0; 4];
            (q[axis], q[3]) = (angle / 2.0).sin_cos();
            q
        };
        multiply(multiply(about(2, yaw), about(0, pitch)), about(1, roll))
    }

    /// De l'orientation `a` à `b` : l'axe du monde autour duquel tourner, sa longueur l'angle (radians), par le plus court.
    pub fn turn_between(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        let q = multiply(attitude(b), conjugate(attitude(a)));
        let q = if q[3] < 0.0 { q.map(|v| -v) } else { q };
        let sin = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt();
        let k = if sin < 1e-6 { 2.0 } else { 2.0 * sin.atan2(q[3]) / sin };
        [q[0] * k, q[1] * k, q[2] * k]
    }
}

pub mod vehicle_rail {
    use super::turn::turn_between;
    use crate::VehiclePath;

    /// Ce qui porte un véhicule : c'est ce qui décide de ce qu'on mène et de ce qu'on laisse au jeu.
    #[repr(u8)]
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Family {
        /// Des roues : sa hauteur et son assiette restent à ses suspensions.
        Ground,
        /// L'air : rien ne le retient, tout est mené.
        Air,
        /// L'eau : sa hauteur et son balancement restent aux vagues d'ici, qui ne sont pas celles de son joueur.
        Water,
    }

    crate::plain!(Family);

    /// La vitesse de rotation entre deux poses (rad/s, monde).
    pub fn spin(a: &VehiclePath, b: &VehiclePath) -> [f32; 3] {
        let dt = b.time_ms.saturating_sub(a.time_ms) as f32 / 1000.0;
        if dt <= 0.0 || dt > 0.5 { [0.0; 3] } else { turn_between(a.rotation, b.rotation).map(|v| v / dt) }
    }
}

pub mod vehicle_look {
    use macca_sync::VehicleLook;

    /// Un écart de saleté plus petit ne se voit pas (sur 255).
    pub const DIRT_STEP: u8 = 13;

    /// Née d'une autre recette ou d'un autre tirage.
    pub fn differs(a: &VehicleLook, b: &VehicleLook) -> bool {
        (a.seed, a.recipe) != (b.seed, b.recipe)
    }

    /// Assez différent de ce qui a été dit pour le redire.
    pub fn changed(told: &VehicleLook, now: &VehicleLook) -> bool {
        differs(told, now) || told.parts != now.parts || told.dirt.abs_diff(now.dirt) >= DIRT_STEP
    }
}

pub mod clothes {
    /// Ce qu'il faut faire pour passer de `now` à `wanted` : les kits à retirer, puis les pièces à mettre (dans l'ordre
    /// voulu). Une pièce du même kit à une autre variante se remet sans retrait.
    pub fn plan(now: &[(u32, u32)], wanted: &[(u32, u32)]) -> (Vec<u32>, Vec<(u32, u32)>) {
        let remove = now.iter().filter(|(kit, _)| !wanted.iter().any(|(k, _)| k == kit)).map(|&(kit, _)| kit).collect();
        let put = wanted.iter().filter(|p| !now.contains(p)).copied().collect();
        (remove, put)
    }
}

pub mod doors {
    /// Au plus tant de portes suivies à la fois.
    pub const MOST: usize = 64;

    /// Une porte vue bouger ou simulée : son ouverture, de −1 à 1.
    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    pub struct Seen {
        pub key: u64,
        pub ratio: f32,
        pub raw: f32,
        pub wanted: f32,
        pub flags: u32,
        pub driver: u8,
        pub at_us: u64,
    }

    crate::plain!(Seen);

    /// Dans ses drapeaux : arrachée, sauf si l'autre bit l'interdit.
    const BROKEN: u32 = 0x8_0000;
    const KEPT: u32 = 0x20_0000;

    impl Seen {
        pub fn broken(&self) -> bool {
            self.flags & (BROKEN | KEPT) == BROKEN
        }
    }
}

pub mod events {
    /// Les données d'un événement du jeu, au plus.
    pub const BYTES: usize = 128;

    /// Un événement du jeu : l'empreinte de son nom, et ses `size` premiers octets de données (0 : illisibles, ou aucune).
    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    pub struct Event {
        pub kind: u32,
        pub size: u32,
        pub data: [u8; BYTES],
    }

    crate::plain!(Event);
}

pub mod programs {
    /// Ceux qu'une ressource peut couper, vérifiés en jeu un par un : les défis chronométrés. D'autres servent de bibliothèque
    /// aux scripts du jeu, qui attendent leur réponse : coupés, ils arrêtent le jeu.
    pub const CHECKED: [u32; 1] = [0x9eda_ab12];
    /// Jamais coupés : sans eux, le jeu s'arrête, le joueur ne bouge plus ou rien ne se crée.
    pub const NEEDED: [u32; 5] = [0xb407_af85, 0x08d1_7348, 0xe435_bf6c, 0x0e8e_47d1, 0x5b5e_effe];
    /// Coupés en même temps, au plus.
    pub const MAX: usize = 32;
}

pub mod heard {
    /// Une explosion.
    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    pub struct Blast {
        pub kind: u32,
        /// L'objet de son auteur, jamais suivi : comparé seulement.
        pub author: u64,
        pub at: [f32; 3],
        pub power: f32,
    }

    /// Une réplique : sa voix, son nom, sa prise.
    #[repr(C)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Line {
        pub voice: u32,
        pub line: u32,
        pub take: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    pub struct Said {
        /// L'objet de celui qui parle, jamais suivi : comparé seulement.
        pub speaker: u64,
        pub line: Line,
        pub family: u32,
    }

    /// Un impact sur une vitre.
    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    pub struct Impact {
        pub profile: u8,
        pub at: [f32; 3],
        pub push: [f32; 3],
    }

    crate::plain!(Blast, Line, Said, Impact);
}

pub mod gait {
    use std::sync::OnceLock;

    use crate::{Pose, STANDING, flat_distance, ground_speed};

    pub const RATIO_MAX: f32 = 3.0;
    /// Les bornes des classes d'allure du jeu.
    const CLASSES: [u32; 4] = [0x3dec_d917, 0x3f80_20c5, 0x3fc0_20c5, 0x4000_1062];

    /// La classe que le jeu donne à une allure.
    pub fn class(ratio: f32) -> u32 {
        CLASSES.iter().filter(|&&b| ratio >= f32::from_bits(b)).count() as u32
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Mode {
        Off,
        On,
        Pair,
        Help,
    }

    /// Les réglages essayés tour à tour : la marche tenue ou non, et son élan (l'animation de l'allure forcée au départ).
    pub const TRIALS: [(bool, bool); 3] = [(true, true), (true, false), (false, false)];

    /// `MACCA_PUPPET_GAIT` : `off` (trois allures, sans la marche tenue) ; essais : `pair` (une marionnette sur deux, en
    /// alternance), `help` (un réglage de TRIALS par tour).
    pub fn mode() -> Mode {
        static MODE: OnceLock<Mode> = OnceLock::new();
        *MODE.get_or_init(|| match std::env::var("MACCA_PUPPET_GAIT").as_deref().map(str::trim) {
            Ok("off") => Mode::Off,
            Ok("pair") => Mode::Pair,
            Ok("help") => Mode::Help,
            _ => Mode::On,
        })
    }

    /// La vitesse d'un modèle pour chaque allure, par pas de STEP.
    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    pub struct Profile(pub [f32; Profile::POINTS]);

    crate::plain!(Profile);

    impl Profile {
        pub const STEP: f32 = 0.25;
        pub const POINTS: usize = 13;

        /// La vitesse que cette allure donne.
        pub fn speed(&self, ratio: f32) -> f32 {
            let at = (ratio / Self::STEP).clamp(0.0, (Self::POINTS - 1) as f32);
            let i = (at as usize).min(Self::POINTS - 2);
            self.0[i] + (self.0[i + 1] - self.0[i]) * (at - i as f32)
        }

        /// L'allure qui donne cette vitesse ; la plus petite quand plusieurs la donnent.
        pub fn ratio(&self, speed: f32) -> f32 {
            for i in 1..Self::POINTS {
                let (a, b) = (self.0[i - 1], self.0[i]);
                if b >= speed {
                    let k = if b > a { (speed - a) / (b - a) } else { 1.0 };
                    return (i as f32 - 1.0 + k.clamp(0.0, 1.0)) * Self::STEP;
                }
            }
            RATIO_MAX
        }
    }

    /// Le retard se rattrape en 1/GAIN seconde.
    const GAIN: f32 = 1.0;
    /// Pour rejoindre une pose arrêtée, au moins cette vitesse.
    const APPROACH_MIN: f32 = 0.8;
    /// En deçà de ce retard (m), le rattrapage reste dans l'allure de son joueur.
    const NEAR_LAG: f32 = 2.0;
    /// Le surplus de vitesse que le rattrapage peut demander.
    const EXTRA_MAX: f32 = 2.5;

    /// La vitesse à tenir : celle de la pose, corrigée du retard le long de sa course.
    pub fn wanted_speed(current: [f32; 3], wanted: &Pose) -> f32 {
        let speed = ground_speed(wanted.velocity);
        if speed < STANDING {
            return (flat_distance(current, wanted.position) * 1.5).max(APPROACH_MIN);
        }
        let d = [wanted.position[0] - current[0], wanted.position[1] - current[1]];
        let lag = (d[0] * wanted.velocity[0] + d[1] * wanted.velocity[1]) / speed;
        // Un petit retard ne la fait pas courir quand son joueur marche : au plus la moitié en plus, sauf loin derrière.
        let extra = if lag < NEAR_LAG { (0.5 * speed).min(EXTRA_MAX) } else { EXTRA_MAX };
        (speed + (lag * GAIN).clamp(-0.5 * speed, extra)).max(0.3)
    }
}

pub mod held {
    /// Un objet attaché plus loin n'est pas tenu.
    pub const REACH_M: f32 = 5.0;
}

pub mod hud {
    /// Les emplacements de visibilité de l'interface : de 0 (la racine) à 124.
    pub const SLOTS: u32 = 125;
}

pub mod melee {
    /// L'état de celui qui encaisse un coup.
    pub const VICTIM: u32 = 9;
}

pub mod pools {
    pub const VEHICLE_POOL: u64 = 2;
    pub const PED_POOL: u64 = 3;
}

pub mod skeleton {
    use macca_sync::EntityMessage;

    /// La clé de la main gauche, pour ce qu'on y porte.
    pub const CARRY_KEY: u32 = 0x3c86_716d;
    /// Autant de corps de passants que le mien peut accompagner.
    pub const GUESTS: usize = 4;

    /// Envoie un message d'entité depuis n'importe quel fil, sans attendre.
    pub type Post = Box<dyn Fn(&EntityMessage) + Send>;
}

pub mod watch {
    pub const VK_F9: u16 = 0x78;
}

#[cfg(test)]
mod tests {
    use super::clothes::plan;
    use super::gait::*;
    use crate::{Gait, Pose};

    #[test]
    fn the_plan_removes_then_puts() {
        let now = [(1, 10), (2, 20), (3, 30)];
        let wanted = [(2, 20), (3, 31), (4, 40)];
        let (remove, put) = plan(&now, &wanted);
        assert_eq!(remove, [1]);
        assert_eq!(put, [(3, 31), (4, 40)]);
        assert_eq!(plan(&wanted, &wanted), (vec![], vec![]));
    }

    fn pose(x: f32, v: f32) -> Pose {
        Pose { time_ms: 0, position: [x, 0.0, 0.0], heading: 0.0, velocity: [v, 0.0, 0.0], gait: Gait::Walk, flags: 0, dead: false }
    }

    #[test]
    fn the_classes_are_those_of_the_game() {
        assert_eq!([0.05, 0.5, 1.2, 1.75, 2.5].map(class), [0, 1, 2, 3, 4]);
    }

    #[test]
    fn the_ratio_gives_the_speed_back() {
        let p = Profile([0.0, 0.5, 1.0, 1.4, 1.8, 2.5, 3.5, 4.6, 5.7, 6.1, 6.5, 6.9, 7.2]);
        assert!((p.ratio(1.8) - 1.0).abs() < 1e-5);
        assert!((p.ratio(3.0) - 1.375).abs() < 1e-5);
        assert_eq!(p.ratio(9.0), RATIO_MAX);
        assert!((p.speed(1.0) - 1.8).abs() < 1e-5 && (p.ratio(p.speed(1.6)) - 1.6).abs() < 1e-5);
        assert_eq!(p.speed(9.0), 7.2);
        // Un palier : la plus petite allure qui donne la vitesse.
        let flat = Profile([0.0, 1.8, 1.8, 1.8, 1.8, 3.0, 4.0, 5.0, 5.7, 5.7, 5.7, 7.2, 7.2]);
        assert!(flat.ratio(1.8) <= 0.25 + 1e-5);
        assert!((flat.ratio(5.7) - 2.0).abs() < 1e-5);
    }

    #[test]
    fn the_lag_speeds_up_and_the_lead_slows_down() {
        assert!((wanted_speed([0.0; 3], &pose(0.0, 5.0)) - 5.0).abs() < 1e-5);
        assert!((wanted_speed([0.0; 3], &pose(1.0, 5.0)) - 6.0).abs() < 1e-5);
        assert!((wanted_speed([1.0, 0.0, 0.0], &pose(0.0, 5.0)) - 4.0).abs() < 1e-5);
        // Jamais plus de EXTRA_MAX, ni moins de la moitié de sa vitesse.
        assert!((wanted_speed([0.0; 3], &pose(9.0, 5.0)) - 7.5).abs() < 1e-5);
        assert!((wanted_speed([9.0, 0.0, 0.0], &pose(0.0, 5.0)) - 2.5).abs() < 1e-5);
        // Une pose arrêtée : rejointe, sans traîner.
        assert!((wanted_speed([0.0; 3], &pose(2.0, 0.0)) - 3.0).abs() < 1e-5);
        assert_eq!(wanted_speed([0.0; 3], &pose(0.1, 0.0)), 0.8);
    }
}
