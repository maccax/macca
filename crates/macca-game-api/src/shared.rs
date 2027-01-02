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
        /// Une porte de garage telle qu'on la voit de loin : le jeu tombe en lui donnant vie.
        FarDoor,
    }

    /// Dite au script, après le nom du modèle.
    impl std::fmt::Display for ModelError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str(match self {
                ModelError::NoGame => "cannot be read: this version of the game is unknown",
                ModelError::Unreadable => "cannot be read yet: the game has not finished starting",
                ModelError::Unknown => "is not in the game",
                ModelError::Delay => "did not load in time",
                ModelError::FarDoor => "is a garage door as seen from afar, and the game would stop: use the same name without _batchlod",
            })
        }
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
    use macca_sync::{PartChanges, VehicleLook};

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

    /// Ce que des scripts ont changé, des pièces de naissance à celles de maintenant. Une pièce remplacée ne se dit pas : la nouvelle prend sa place d'elle-même, sa clé dit sa sorte.
    pub fn compare_parts(birth: &[u32], now: &[u32], category: impl Fn(u32) -> u32) -> PartChanges {
        let fitted: Vec<u32> = now.iter().copied().filter(|k| !birth.contains(k)).collect();
        let filled: Vec<u32> = fitted.iter().map(|k| category(*k)).collect();
        let bare: Vec<u32> = birth.iter().copied().filter(|k| !now.contains(k) && !filled.contains(&category(*k))).collect();
        PartChanges::new(&fitted, &bare)
    }

    /// Ce qui manque à une copie pour avoir les pièces de l'original, elle qui est née avec `birth` et porte `now` : les pièces à poser, puis à retirer (faux). Vide : elle les a.
    pub fn part_steps(birth: &[u32], now: &[u32], wanted: &PartChanges, category: impl Fn(u32) -> u32) -> Vec<(u32, bool)> {
        let filled: Vec<u32> = wanted.fitted().iter().map(|k| category(*k)).collect();
        let kept = birth.iter().copied().filter(|k| !wanted.bare().contains(k) && !filled.contains(&category(*k)));
        let all: Vec<u32> = wanted.fitted().iter().copied().chain(kept).collect();
        let missing: Vec<u32> = all.iter().copied().filter(|k| !now.contains(k)).collect();
        let coming: Vec<u32> = missing.iter().map(|k| category(*k)).collect();
        let extra = now.iter().copied().filter(|k| !all.contains(k) && !coming.contains(&category(*k)));
        missing.iter().map(|&k| (k, true)).chain(extra.map(|k| (k, false))).collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// Ici, la sorte d'une pièce est sa centaine.
        fn sort(key: u32) -> u32 {
            key / 100
        }

        #[test]
        fn a_replaced_part_is_told_once_and_a_removed_one_too() {
            let birth = [101, 201, 301];
            assert!(compare_parts(&birth, &birth, sort).is_none());
            let p = compare_parts(&birth, &[105, 201, 401], sort);
            assert_eq!((p.fitted(), p.bare()), (&[105, 401][..], &[301][..]), "101 remplacée par 105 ; 301 retirée ; 401 ajoutée");
        }

        /// La copie, née pareille, refait le même chemin, et revient d'elle-même à l'origine.
        #[test]
        fn a_copy_ends_with_the_same_parts() {
            let birth = [101, 201, 301];
            // Le jeu : poser une pièce ôte celle de sa sorte.
            let play = |now: &mut Vec<u32>, wanted: &PartChanges| {
                for _ in 0..10 {
                    let Some(&(key, fit)) = part_steps(&birth, now, wanted, sort).first() else { break };
                    now.retain(|k| if fit { sort(*k) != sort(key) } else { *k != key });
                    if fit {
                        now.push(key);
                    }
                }
                now.sort_unstable();
            };
            let mut copy = birth.to_vec();
            for original in [&[105, 201, 401][..], &[105, 202, 301], &[201], &birth, &[]] {
                let wanted = compare_parts(&birth, original, sort);
                play(&mut copy, &wanted);
                assert_eq!(copy, original);
                assert!(part_steps(&birth, &copy, &wanted, sort).is_empty());
                assert_eq!(compare_parts(&birth, &copy, sort), wanted, "devenue la mienne, elle se dit pareille");
            }
        }
    }
}

pub mod clothes {
    /// Ce qu'il faut faire pour passer de `now` à `wanted` : les kits à retirer, puis les pièces à mettre (dans l'ordre voulu). `awaited` : les places des pièces qui arrivent ; celle qui s'y trouve ne se retire pas,
    /// la neuve la remplacera, et le personnage reste habillé d'ici là. Rien à la place d'une place : une pièce que ce jeu n'a pas, on ne sait pas laquelle elle remplace, et toutes restent.
    pub fn plan(now: &[(u32, u32)], wanted: &[(u32, u32)], awaited: &[Option<u32>], slot: impl Fn(u32) -> Option<u32>) -> (Vec<u32>, Vec<(u32, u32)>) {
        let put = wanted.iter().filter(|p| !now.contains(p)).copied().collect();
        let stays = |kit: u32| wanted.iter().any(|(k, _)| *k == kit) || awaited.contains(&None) || awaited.contains(&slot(kit));
        (now.iter().map(|p| p.0).filter(|kit| !stays(*kit)).collect(), put)
    }

    /// Le jeu garde 24 calques à un personnage : sa tenue de naissance, puis un par pièce posée à part. À 24 il refuse toute
    /// pièce, et pour de bon, car un calque ne se libère qu'à la pose suivante (celui d'une pièce remplacée ou retirée). On
    /// s'arrête donc à 23.
    pub const LAYERS: u32 = 23;

    /// L'importance d'une pièce pour qui regarde : 0 les vêtements, la coiffure et la silhouette, 1 le reste, 2 ce qu'un vêtement cache souvent, 3 un détail.
    pub fn rank(slot: u32, clothing: bool) -> u8 {
        static RANKS: std::sync::OnceLock<std::collections::HashMap<u32, u8>> = std::sync::OnceLock::new();
        let ranks = RANKS.get_or_init(|| RANKED.iter().flat_map(|(rank, slots)| slots.split_whitespace().map(|s| (crate::joaat(s), *rank))).collect());
        ranks.get(&slot).copied().unwrap_or(u8::from(!clothing))
    }

    pub const RANKED: [(u8, &str); 3] = [
        (0, "hair hairColor beard beardColor heads eyes skinTone bodyShapeWeight bodyShapeMuscle"),
        (2, "tattooRibsLt tattooRibsRt tattooStomach tattooStomachLt tattooStomachRt tattooHipLt tattooHipRt tattooWristLt tattooWristLtBck tattooWristLtOut
             tattooWristRt tattooWristRtBck tattooAnkleLtBck tattooAnkleLtOut tattooAnkleRtOut tattooHandLt tattooHandRt undies bras baseBottoms baseTops socks anklets
             piercingInvEarlobes piercingInvLip piercingInvNose"),
        (3, "toenails fingernails teeth teethAccs lashes lashesColor makeupLashes makeupLashesColor armpitHair armpitHairColor legHair legHairColor bodyHair
             bodyHairColor chestHair chestHairColor tattooFeetLt tattooFeetRt tattooHandFingersLt tattooHandFingersRt rings piercings piercingInvBrowLt
             piercingInvBrowRt piercingInvUpEarLt piercingInvUpEarRt tags"),
    ];

    /// Ce qui tient de `put`, le plus visible d'abord, et une pièce moins visible à retirer pour faire place à la suite. `added` : les pièces posées à part
    /// (kit, place) que le personnage porte encore. Sans place, une seule pièce passe : celle qui en remplace une, ou qui prend le calque de la retirée.
    pub fn fit(layers: u32, added: &[(u32, u32)], mut put: Vec<(u32, u32)>, place: impl Fn(u32) -> Option<(u32, bool)>) -> (Vec<(u32, u32)>, Option<u32>) {
        let seen = |kit: u32| place(kit).map_or(1, |(slot, clothing)| rank(slot, clothing));
        put.sort_by_key(|p| seen(p.0));
        let room = LAYERS.saturating_sub(layers) as usize;
        if put.len() <= room {
            return (put, None);
        }
        let mut kept = put.split_off(room);
        std::mem::swap(&mut kept, &mut put);
        // `kept` : ce qui tient ; `put` : ce qui attend, le plus visible d'abord.
        let next = put[0];
        let slot = place(next.0).map(|(slot, _)| slot);
        if room == 0 {
            let replaces = added.iter().any(|(_, s)| Some(*s) == slot);
            let least = added.iter().map(|(kit, _)| *kit).max_by_key(|kit| seen(*kit)).filter(|kit| seen(*kit) > seen(next.0));
            if replaces {
                kept.push(next);
            } else if least.is_some() {
                kept.push(next);
                return (kept, least);
            }
        }
        (kept, None)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// Les kits de l'essai : leur numéro dit leur place.
        fn place(kit: u32) -> Option<(u32, bool)> {
            let slot = match kit / 100 {
                1 => "shirts",
                2 => "hair",
                3 => "tattooBackUpr",
                4 => "toenails",
                _ => return None,
            };
            Some((crate::joaat(slot), kit / 100 == 1))
        }
        fn slot(kit: u32) -> (u32, u32) {
            (kit, place(kit).map_or(0, |p| p.0))
        }

        #[test]
        fn what_is_seen_most_goes_first() {
            let (nails, tattoo, hair, shirt) = ((400, 1), (300, 1), (200, 1), (100, 1));
            assert_eq!(fit(1, &[], vec![nails, tattoo, hair, shirt], place), (vec![hair, shirt, tattoo, nails], None));
            // Deux places : le tatouage et les ongles attendent, rien n'est retiré tant qu'il reste de la place.
            assert_eq!(fit(21, &[], vec![nails, tattoo, hair, shirt], place), (vec![hair, shirt], None));
        }

        #[test]
        fn a_replaced_piece_waits_for_the_new_one() {
            let (shirt, other_shirt, hat, coat) = ((100, 1), (101, 1), (200, 1), (300, 1));
            let by = |kit: u32| place(kit).map(|(slot, _)| slot);
            // Une chemise pour une autre : rien ne se retire d'avance. Le chapeau enlevé, lui, s'en va.
            assert_eq!(plan(&[shirt, hat], &[other_shirt], &[by(other_shirt.0)], by), (vec![hat.0], vec![other_shirt]));
            assert_eq!(plan(&[shirt, hat], &[coat], &[by(coat.0)], by), (vec![shirt.0, hat.0], vec![coat]));
            assert_eq!(plan(&[shirt], &[(shirt.0, 2)], &[], by), (vec![], vec![(shirt.0, 2)]), "le même vêtement, ouvert");
            // La chemise qui arrive ne passe pas par ici (elle n'a pas de style, le jeu la range avec le corps) : l'ancienne l'attend quand même.
            assert_eq!(plan(&[shirt, hat], &[hat], &[by(101)], by), (vec![], vec![]));
            // Une pièce que ce jeu n'a pas : il garde tout.
            assert_eq!(plan(&[shirt, hat], &[(900, 1)], &[by(900)], by), (vec![], vec![(900, 1)]));
        }

        #[test]
        fn a_full_ped_makes_room_for_what_matters() {
            let (nails, tattoo, hair) = ((400, 1), (300, 1), (200, 1));
            // Pleine : les ongles laissent leur calque à la coiffure ; un tatouage ne prend pas celui d'un autre.
            assert_eq!(fit(23, &[slot(400), slot(301)], vec![hair], place), (vec![hair], Some(400)));
            assert_eq!(fit(23, &[slot(301)], vec![nails], place), (vec![], None));
            // La même place : elle remplace, sans rien retirer.
            assert_eq!(fit(23, &[slot(301), slot(400)], vec![tattoo], place), (vec![tattoo], None));
            // Une à la fois.
            assert_eq!(fit(23, &[slot(400)], vec![hair, tattoo], place), (vec![hair], Some(400)));
        }

        #[test]
        fn a_ranked_place_exists_in_the_game() {
            // La liste complète vient avec le SDK (`tools/setup.ps1`) ; sans elle, rien à comparer.
            let Ok(list) = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../sdk/data/clothes.tsv")) else { return };
            let slots: std::collections::HashSet<&str> = list.lines().skip(1).filter_map(|l| l.split('\t').next()).collect();
            for name in RANKED.iter().flat_map(|(_, names)| names.split_whitespace()) {
                assert!(slots.contains(name), "{name}");
            }
        }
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
    /// Un programme croisé pendant la partie : ses exécutions (coupées comprises), dont celles qu'un autre script demande (`inner`), la
    /// première et la dernière, en millisecondes depuis le lancement.
    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    pub struct Seen {
        pub runs: u64,
        pub inner: u64,
        pub first_ms: u64,
        pub last_ms: u64,
        pub id: u32,
        pub cut: u32,
    }

    crate::plain!(Seen);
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
    pub const OBJECT_POOL: u64 = 4;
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
        let (remove, put) = plan(&now, &wanted, &[Some(4)], Some);
        assert_eq!(remove, [1]);
        assert_eq!(put, [(3, 31), (4, 40)]);
        assert_eq!(plan(&wanted, &wanted, &[], Some), (vec![], vec![]));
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
