//! Le format figé, version 1, petit-boutiste. Changer un octet demande de monter [`VERSION`].

/// Premier octet d'un lot et d'un message d'entité.
pub const VERSION: u8 = 1;
/// Ce que lit ce programme, annoncé dans l'octet 2 des lots. Zéro pour les premiers clients, qui ne lisent que la version 1.
pub const READS: u8 = READS_PUSHED;
/// Reprend une entité de la population d'un autre joueur qui part ou s'éloigne (`Ownership` vers lui) : sa copie devient la sienne.
pub const READS_HEIR: u8 = 6;
/// La population par zones : `Source` (qui fournit la population de chacun) et `Release` (une entité de ma population passe à un autre
/// fournisseur). En dessous, un joueur est placé dans les zones sans le savoir : il fournit s'il est le premier de la sienne.
pub const READS_AREAS: u8 = 7;
/// Les places des véhicules (17/12/2026) : `Board` dit l'intention de prendre la place d'un joueur, `Evict` prévient le propriétaire
/// d'un passant délogé, `Rules` dit ce que le serveur permet. Le serveur n'envoie les deux derniers qu'à un lecteur de ce niveau.
pub const READS_RIDE: u8 = 8;
/// Les entités que les scripts des joueurs créent pour tous (22/12/2026) : il reprend celles d'un autre (`Ownership`), ou le dit s'il ne peut pas (`Release`).
pub const READS_SCRIPTS: u8 = 9;
/// La démarche qu'un script donne à un personnage (`Style`, 22/12/2026) : envoyée à qui la lit seulement.
pub const READS_STYLE: u8 = 10;
/// Un personnage ou une voiture figés par un script (`Frozen`, 24/12/2026), de même.
pub const READS_FROZEN: u8 = 11;
/// Les pièces d'une voiture changées par un script (`VehicleParts`, 25/12/2026), de même.
pub const READS_PARTS: u8 = 12;
/// Une voiture garée que le jeu d'un joueur bouscule (`Push`, 01/01/2027) : envoyée au serveur qui la lit seulement.
pub const READS_PUSHED: u8 = 13;
/// Au plus tant d'entités de scripts simulées par un joueur, les siennes et celles qu'il a reprises : leurs cases dans la liaison.
pub const SCRIPT_SLOTS: usize = 64;
/// D'un bloc, depuis le client 0.0.6 et le serveur 0.0.7 : les deux couches d'animation datées, le rappel des arrêts, la création numérotée au volant, la
/// voiture garée confirmée, les coups, objets tenus et téléphone datés, la prise dans la paume, les vitesses à l'échelle, les véhicules en 50 octets, et la
/// place déjà tenue dans la rue. En dessous (3 en ligne avant eux), les anciens formats.
pub const READS_SCENE: u8 = 5;
/// La pose d'un personnage, en octets.
pub const PED_SIZE: usize = 48;
/// La pose d'un véhicule, en octets.
pub const VEHICLE_SIZE: usize = 64;
/// Version (u8), nombre de poses (u8), la version lue par l'auteur (u8, [`READS`]), un octet réservé, battement d'envoi
/// (u32).
pub const BATCH_HEADER_SIZE: usize = 8;
/// Octets d'un lot au plus, pour tenir dans un datagramme.
pub const BATCH_MAX: usize = 1200;
/// Le genre d'une pose ou d'une entité.
pub const KIND_PED: u8 = 1;
pub const KIND_VEHICLE: u8 = 2;
/// Un objet posé par un script du serveur : son `Create` porte une pose de véhicule (place, rotation), sans case ; aucune autre pose ne suit. Redit, il est
/// déplacé. Depuis la 0.4.5 ; un client d'avant l'ignore.
pub const KIND_OBJECT: u8 = 3;
/// Décalage maximal dans un battement de 1/60 s, en µs.
pub const OFFSET_MAX_US: u16 = 16_666;
/// Le monde, sur chaque axe : la carte tient dans ±12 000 m, le reste ne vient que d'une erreur.
pub const WORLD_M: f32 = 50_000.0;

/// Faux aussi pour ce qui n'est pas un nombre.
pub fn in_world(at: [f32; 3]) -> bool {
    at.iter().all(|v| v.abs() <= WORLD_M)
}

/// Donné par le serveur seul ; la génération monte à chaque réemploi de l'index, contre les vieux paquets.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NetId {
    pub index: u32,
    pub generation: u32,
}

/// 28 bits : le numéro vu des scripts reste sous 2^52, exact en Lua.
pub const GENERATION_MAX: u32 = 1 << 28;

impl NetId {
    pub const NONE: NetId = NetId { index: 0, generation: 0 };

    pub fn is_none(self) -> bool {
        self == NetId::NONE
    }

    /// Le numéro vu des scripts, au serveur comme chez les joueurs : `génération × 2^24 + index`, jamais 0 (une génération part de 1).
    pub fn script_id(self) -> i64 {
        (i64::from(self.generation) << 24) | i64::from(self.index)
    }

    /// `None` si ce nombre ne peut pas être un NetId.
    pub fn from_script_id(n: i64) -> Option<NetId> {
        let generation = n >> 24;
        if !(1..i64::from(GENERATION_MAX)).contains(&generation) {
            return None;
        }
        Some(NetId { index: (n & 0xFF_FFFF) as u32, generation: generation as u32 })
    }
}

/// Ce qui identifie et date une pose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Header {
    pub netid: NetId,
    /// Seul le mandat courant est accepté.
    pub epoch: u32,
    /// Monte par (NetId, mandat) ; une séquence qui n'avance pas est écartée.
    pub sequence: u32,
    /// Le battement de capture (l'heure de scène).
    pub tick: u32,
    /// Le décalage dans ce battement, en µs (0 à [`OFFSET_MAX_US`]).
    pub offset_us: u16,
}

/// Lue en jeu (`IsPedStill`, `IsPedWalking`, `IsPedRunning`, `IsPedSprinting`) ; [`Gait::from_speed`] en repli.
/// `Dead` : mort (`IsEntityDead`), la pose suit le corps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Gait {
    #[default]
    Still = 0,
    Walk = 1,
    Run = 2,
    Sprint = 3,
    Dead = 4,
}

impl Gait {
    /// Une transition dont la perte peut laisser la copie continuer sa course.
    pub fn stopped_after(self, previous: Self) -> bool {
        match self {
            Self::Still => matches!(previous, Self::Walk | Self::Run | Self::Sprint),
            Self::Dead => previous != Self::Dead,
            _ => false,
        }
    }

    pub fn from_speed(meters_per_second: f32) -> Gait {
        match meters_per_second {
            v if v < 0.3 => Gait::Still,
            v if v < 3.0 => Gait::Walk,
            v if v < 6.0 => Gait::Run,
            _ => Gait::Sprint,
        }
    }

    pub(crate) fn from_byte(o: u8) -> Result<Gait, DecodeError> {
        Ok(match o {
            0 => Gait::Still,
            1 => Gait::Walk,
            2 => Gait::Run,
            3 => Gait::Sprint,
            4 => Gait::Dead,
            other => return Err(DecodeError::Gait(other)),
        })
    }
}

/// À pied seulement : un personnage assis suit son véhicule par sa place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PedPose {
    pub header: Header,
    /// Bits de [`flags`].
    pub flags: u8,
    pub gait: Gait,
    /// 0 à 65 535 pour 0 à 2π ([`heading_from_radians`]).
    pub heading: u16,
    /// En monde, en mètres.
    pub position: [f32; 3],
    /// En monde, en cm/s ([`cm_per_second`]).
    pub velocity: [i16; 3],
}

/// Publiée par le conducteur seul.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VehiclePose {
    pub header: Header,
    /// Feux, klaxon, frein à main, moteur allumé, sirène, clignotants, pleins phares ([`vehicle_flags`]).
    pub flags: u16,
    /// En monde, en mètres.
    pub position: [f32; 3],
    /// Angles d'Euler dans l'ordre 2 des natives de rotation, sur 16 bits ([`angle_from_radians`]).
    pub rotation: [i16; 3],
    /// En cm/s.
    pub velocity: [i16; 3],
    /// En mrad/s.
    pub angular_velocity: [i16; 3],
    /// −127 à 127.
    pub steering: i8,
    pub throttle: u8,
    pub brake: u8,
}

/// Une pose de la voie rapide.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pose {
    Ped(PedPose),
    Vehicle(VehiclePose),
}

impl Pose {
    pub fn header(&self) -> &Header {
        match self {
            Pose::Ped(p) => &p.header,
            Pose::Vehicle(v) => &v.header,
        }
    }

    pub fn kind(&self) -> u8 {
        match self {
            Pose::Ped(_) => KIND_PED,
            Pose::Vehicle(_) => KIND_VEHICLE,
        }
    }

    pub fn size(&self) -> usize {
        match self {
            Pose::Ped(_) => PED_SIZE,
            Pose::Vehicle(_) => VEHICLE_SIZE,
        }
    }

    pub fn position(&self) -> [f32; 3] {
        match self {
            Pose::Ped(p) => p.position,
            Pose::Vehicle(v) => v.position,
        }
    }

    /// Ajoute exactement [`Pose::size`] octets à `out`.
    pub fn write(&self, out: &mut Vec<u8>) {
        self.encode(out);
    }

    /// Une place entière dans la table de liaison. Même encodage que sur le fil,
    /// avec des zéros en fin de place pour un personnage. Aucune allocation.
    pub fn padded(&self) -> [u8; VEHICLE_SIZE] {
        let mut bytes = [0; VEHICLE_SIZE];
        self.encode(&mut bytes.as_mut_slice());
        bytes
    }

    fn encode(&self, out: &mut impl Bytes) {
        match self {
            Pose::Ped(p) => {
                out.extend_from_slice(&[KIND_PED, p.flags, p.gait as u8, 0]);
                write_header(out, &p.header);
                out.extend_from_slice(&p.heading.to_le_bytes());
                write_f32(out, &p.position);
                write_i16(out, &p.velocity);
                out.extend_from_slice(&[0, 0]);
            }
            Pose::Vehicle(v) => {
                let [flags, more] = v.flags.to_le_bytes();
                out.extend_from_slice(&[KIND_VEHICLE, flags, 0, 0]);
                write_header(out, &v.header);
                out.extend_from_slice(&[0, 0]);
                write_f32(out, &v.position);
                write_i16(out, &v.rotation);
                write_i16(out, &v.velocity);
                write_i16(out, &v.angular_velocity);
                out.extend_from_slice(&[v.steering as u8, v.throttle, v.brake, more, 0, 0]);
            }
        }
    }

    /// Lit une pose au début de `bytes` ; rend la pose et sa taille.
    pub fn read(bytes: &[u8]) -> Result<(Pose, usize), DecodeError> {
        let kind = *bytes.first().ok_or(DecodeError::Truncated)?;
        let size = match kind {
            KIND_PED => PED_SIZE,
            KIND_VEHICLE => VEHICLE_SIZE,
            other => return Err(DecodeError::Kind(other)),
        };
        let o = bytes.get(..size).ok_or(DecodeError::Truncated)?;
        let header = read_header(o)?;
        let pose = if kind == KIND_PED {
            Pose::Ped(PedPose {
                header,
                flags: o[1],
                gait: Gait::from_byte(o[2])?,
                heading: u16_at(o, 26),
                position: f32x3_at(o, 28),
                velocity: i16x3_at(o, 40),
            })
        } else {
            Pose::Vehicle(VehiclePose {
                header,
                flags: u16::from_le_bytes([o[1], o[61]]),
                position: f32x3_at(o, 28),
                rotation: i16x3_at(o, 40),
                velocity: i16x3_at(o, 46),
                angular_velocity: i16x3_at(o, 52),
                steering: o[58] as i8,
                throttle: o[59],
                brake: o[60],
            })
        };
        if pose.position().iter().any(|c| !c.is_finite()) {
            return Err(DecodeError::Position);
        }
        Ok((pose, size))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchHeader {
    pub version: u8,
    pub count: u8,
    /// La plus haute version que l'auteur du lot lit ; 0 : un programme d'avant, la version 1 seulement.
    pub reads: u8,
    /// Le battement d'envoi du serveur ; 0 dans un lot d'un joueur.
    pub tick: u32,
}

impl BatchHeader {
    /// Les [`BATCH_HEADER_SIZE`] premiers octets d'un lot (la longueur vérifiée par l'appelant).
    pub(crate) fn from_bytes(e: &[u8]) -> BatchHeader {
        BatchHeader { version: e[0], count: e[1], reads: e[2], tick: u32_at(e, 4) }
    }
}

/// Au plus [`BATCH_MAX`] octets et 255 poses, sinon `Err`.
pub fn write_batch(tick: u32, poses: &[Pose]) -> Result<Vec<u8>, DecodeError> {
    let size = BATCH_HEADER_SIZE + poses.iter().map(Pose::size).sum::<usize>();
    if size > BATCH_MAX || poses.len() > usize::from(u8::MAX) {
        return Err(DecodeError::BatchTooLarge(size));
    }
    let mut batch = Vec::with_capacity(size);
    batch.extend_from_slice(&[VERSION, poses.len() as u8, READS, 0]);
    batch.extend_from_slice(&tick.to_le_bytes());
    for p in poses {
        p.write(&mut batch);
    }
    Ok(batch)
}

/// Le nombre de poses de `pose_size` octets qui tiennent encore dans un lot de `already` octets.
pub fn batch_room(already: usize, pose_size: usize) -> usize {
    BATCH_MAX.saturating_sub(already.max(BATCH_HEADER_SIZE)) / pose_size.max(1)
}

/// Refuse une autre version, un lot tronqué ou des octets en trop.
pub fn read_batch(batch: &[u8]) -> Result<(BatchHeader, Vec<Pose>), DecodeError> {
    if batch.len() > BATCH_MAX {
        return Err(DecodeError::BatchTooLarge(batch.len()));
    }
    let e = batch.get(..BATCH_HEADER_SIZE).ok_or(DecodeError::Truncated)?;
    if e[0] != VERSION {
        return Err(DecodeError::Version(e[0]));
    }
    let header = BatchHeader::from_bytes(e);
    let mut poses = Vec::with_capacity(usize::from(header.count));
    let mut rest = &batch[BATCH_HEADER_SIZE..];
    for _ in 0..header.count {
        let (pose, size) = Pose::read(rest)?;
        poses.push(pose);
        rest = &rest[size..];
    }
    if !rest.is_empty() {
        return Err(DecodeError::Trailing(rest.len()));
    }
    Ok((header, poses))
}

// --------------------------------------------------------------------------- la voie fiable
/// Mandats et horloge commune en millisecondes, à la saisie et sur la copie observée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HitStamp {
    pub epoch: u32,
    pub time_ms: u32,
    pub target_epoch: u32,
    pub target_ms: u32,
}

impl HitStamp {
    /// À la réception puis à l'application. Même sans annonce du serveur, le
    /// propriétaire connaît le début de la nouvelle vie et son mandat actuel.
    pub fn targets(self, epoch: u32, returned_ms: Option<u32>) -> bool {
        self.target_epoch == epoch
            && self.time_ms.wrapping_sub(self.target_ms) as i32 >= 0
            && returned_ms.is_none_or(|at| self.target_ms.wrapping_sub(at) as i32 > 0)
    }
}

/// La charge de `Message::Entity` (la voie fiable), dans l'ordre des scripts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EntityMessage {
    /// Serveur → joueur : son propre personnage, créé à son arrivée.
    Welcome { netid: NetId, epoch: u32 },
    /// Serveur → joueur : une entité entre dans sa zone ou vient d'être créée.
    Create {
        netid: NetId,
        epoch: u32,
        /// [`KIND_PED`] ou [`KIND_VEHICLE`].
        kind: u8,
        /// L'identité de sa fiche (`+0x60` du registre du moteur).
        model: u64,
        /// Le joueur qui la simule ; 0 : le serveur.
        owner: u32,
        instance: u32,
        /// Case de la table de la liaison, posée par `macca-net` ; [`NO_SLOT`] sur le réseau.
        slot: u16,
        pose: Pose,
    },
    /// Serveur → joueur : l'entité sort de sa zone ou est détruite.
    Remove { netid: NetId },
    /// Serveur → joueurs : un nouveau propriétaire, à partir de `effective_tick`.
    Ownership { netid: NetId, epoch: u32, owner: u32, effective_tick: u32 },
    /// Serveur → joueurs : la place d'un personnage (−1 conducteur…) ; à pied : −3 et `vehicle` à [`NetId::NONE`].
    Seat { ped: NetId, vehicle: NetId, seat: i8 },
    /// Joueur → serveur : le modèle de son personnage (`+0x60` du registre), à l'arrivée puis à chaque changement.
    PedModel { model: u64 },
    /// Joueur → serveur : sa place. `vehicle` à [`NetId::NONE`] et `seat` −1 : il conduit un véhicule que le serveur ne
    /// connaît pas (modèle `model`, pose `pose`) ; le serveur le crée à son nom et répond [`EntityMessage::Driving`]. Un
    /// `vehicle` connu : il s'y assoit à `seat` (−1 : il le conduit et en reprend la simulation). À pied : `vehicle` à
    /// [`NetId::NONE`] et `seat` −3. `pose` ne sert qu'à la création.
    Drive { vehicle: NetId, model: u64, seat: i8, pose: Pose },
    /// Serveur → joueur : il simule ce véhicule ; ses poses partent sous ce mandat.
    Driving { vehicle: NetId, epoch: u32 },
    /// Le joueur prend le volant d'une voiture inconnue. Même demande à chaque relance.
    DriveNew { token: u32, model: u64, pose: VehiclePose },
    /// La première confirmation reprend le numéro de demande de ce joueur.
    DrivingNew { token: u32, vehicle: NetId, epoch: u32 },
    /// Serveur → liaison. Position finale sans vitesse, commande ni séquence de conducteur.
    Parked { vehicle: NetId, epoch: u32, tick: u32, flags: u16, position: [f32; 3], rotation: [i16; 3] },
    /// Ce qui se voit d'un personnage et ne bouge pas à chaque image : l'empreinte de sa tenue et celle de l'arme en
    /// main (0 : aucune). Joueur → serveur à chaque changement (`ped` sans importance : le serveur met le sien) ;
    /// serveur → joueurs à chaque changement et régulièrement.
    Look { ped: NetId, outfit: u32, weapon: u32 },
    /// Les pièces de vêtement d'un personnage (kit et variante, comme le jeu les porte) : ce que la tenue de la
    /// garde-robe d'un joueur ne dit pas. Joueur → serveur à chaque changement ; serveur → joueurs à chaque changement
    /// et régulièrement.
    Clothes { ped: NetId, pieces: Pieces },
    /// Le reste de son apparence (cheveux, barbe, couleurs, maquillage, tatouages, teint, corpulence), rangé comme `Clothes`, en [`APPEARANCE_PARTS`] parts au plus,
    /// chacune dite à part. Un serveur d'avant la 0.4.2 l'ignore.
    Appearance { ped: NetId, part: u8, pieces: Pieces },
    /// Un joueur, ou la voiture qu'il conduit, rendu invisible (0) ou transparent (1 à 254) par un script ; 255 : comme d'habitude. Joueur → serveur (son
    /// personnage : `NetId::NONE`), serveur → les autres. Un serveur d'avant la 0.4.5 l'ignore.
    Opacity { entity: NetId, alpha: u8 },
    /// Un joueur mouillé ou en sueur par un script : la mouillure (0 à 255 pour 0 à 1) et la sueur (0 à 255 pour 0 à 100). Joueur → serveur (`NetId::NONE`),
    /// serveur → les autres. L'eau et la pluie mouillent déjà sa copie d'elles-mêmes. Un serveur d'avant la 0.4.6 l'ignore.
    Moisture { ped: NetId, wet: u8, sweat: u8 },
    /// Les objets que tient ou porte un joueur ; du joueur (`ped` : rien), puis du serveur aux autres, à chaque changement.
    Held { ped: NetId, held: Held },
    /// Comme `Held`, avec le mandat du personnage et l'heure de capture sur la grille commune.
    HeldAt { ped: NetId, held: Held, epoch: u32, time_ms: u32 },
    /// Une arme d'un joueur telle qu'elle est montée : celle qu'il tient (`bone` 0), ou celle qu'il porte rangée sur cet os (l'objet du même os dans
    /// `Held`) ; `build` vide : cet objet-là n'est pas une arme. De lui (`ped` : rien), puis du serveur aux autres, à chaque changement.
    Weapon { ped: NetId, bone: u32, build: WeaponBuild },
    /// Un joueur est debout sur ce véhicule (une benne, un pont ; `NONE` : il n'y est plus) : la place de son corps est vue de là. De lui
    /// (`ped` : rien), puis du serveur aux autres, à chaque changement et de temps en temps.
    Aboard { ped: NetId, vehicle: NetId },
    /// Une réplique du personnage d'un joueur : sa voix, son nom (des empreintes) et sa prise ; de lui (`ped` : rien), puis du serveur à ceux
    /// qui le voient.
    Speech { ped: NetId, voice: u32, line: u32, take: u32 },
    /// Une explosion d'un joueur : son genre, sa puissance en centièmes, son centre ; de lui (`ped` : rien), puis du serveur à ceux qui le
    /// voient. Chacun la refait, et compte les dégâts de ce qui est à lui.
    Blast { ped: NetId, kind: u8, power: u16, at: [f32; 3] },
    /// Une vitre frappée par un joueur (poing, batte, pied) : où, le vecteur du choc et son profil, tels que le jeu les retient ; de lui (`ped` : rien), puis
    /// du serveur à ceux qui le voient.
    Glass { ped: NetId, at: [f32; 3], push: [f32; 3], profile: u8 },
    /// Ce personnage est celui d'un joueur (les autres sont des passants) ; dit avec son `Create`.
    Player { ped: NetId, player: u32 },
    /// Ce qu'un joueur a lancé, en vol : son modèle (64 bits ; 0 : fini), l'heure commune (ses 32 bits bas, en ms), sa place, sa rotation
    /// (trois angles, en millièmes de radian, ordre 2) ; de lui (`ped` : rien), puis du serveur à ceux qui le voient.
    Flight { ped: NetId, model: u64, time_ms: u32, at: [f32; 3], turn: [i16; 3] },
    /// Un objet du décor qu'un joueur déplace (une bouteille prise sur une table) : sa clé, la même chez tous, son modèle, sa place d'origine,
    /// ce qu'il devient ([`loose`]), l'heure commune (ses 32 bits bas, en ms), sa place et sa rotation (trois angles, en millièmes de radian,
    /// ordre 2) ; de lui (`ped` : rien), puis du serveur : en vol, à ceux qui voient le joueur ; sinon à tous, et à ceux qui arrivent.
    Loose { ped: NetId, key: u64, model: u64, from: [f32; 3], state: u8, time_ms: u32, at: [f32; 3], turn: [i16; 3] },
    /// Une arme vient de tomber (une mort, un désarmement, jetée) : une clé neuve, l'arme telle qu'elle est montée, l'heure commune (ses 32 bits
    /// bas, en ms), sa place ; ce qu'elle devient suit par `Loose`. Du joueur à qui elle est, ou qui simule le passant (`ped` : rien), puis du
    /// serveur à tous, et à ceux qui arrivent.
    Dropped { ped: NetId, key: u64, build: WeaponBuild, time_ms: u32, at: [f32; 3] },
    /// L'ouverture d'une porte que pousse un joueur : sa clé, tirée de son placement dans la carte (la même chez tous), l'heure commune
    /// (ses 32 bits bas, en ms), l'ouverture en centièmes, de −100 à 100, ou [`DOOR_BROKEN`] ; de lui (`ped` : rien), puis du serveur à ceux qui le voient. Une
    /// porte arrachée est redite à ceux qui arrivent.
    Door { ped: NetId, door: u64, time_ms: u32, ratio: i8 },
    /// Les doigts d'un joueur ; de lui (`ped` : rien), quand ils bougent et toutes les 2 s, puis du serveur à ceux qui sont tout près.
    Hands { ped: NetId, hands: crate::Hands },
    /// Un coup porté à un personnage de joueur : joueur → serveur, `ped` la cible (vue chez lui en marionnette),
    /// `from` sans importance ; serveur → le joueur de la cible, après contrôle, `from` le personnage du tireur. `damage`
    /// en points de santé du jeu, `weapon` l'arme (`weaponspec_…`, 0 inconnue).
    Hit { ped: NetId, from: NetId, damage: u16, weapon: u32 },
    /// Même événement pour les deux joueurs au niveau 10. La reprise garde les dates originales.
    HitAt { ped: NetId, from: NetId, damage: u16, weapon: u32, stamp: HitStamp },
    /// Un geste ponctuel d'un personnage ([`acts`] : la recharge…) : joueur → serveur (`ped` sans importance), serveur
    /// → les autres joueurs.
    Act { ped: NetId, act: u8 },
    /// Le mode ou l'arrêt du téléphone, daté dans le mandat du personnage.
    PhoneAt { ped: NetId, act: u8, epoch: u32, time_ms: u32 },
    /// Joueur → serveur : un personnage ou un véhicule de son jeu (la population) qu'il partage, de genre `kind`
    /// ([`KIND_PED`], [`KIND_VEHICLE`]), de modèle `model`, à sa pose ; le serveur le crée à son nom et répond
    /// [`EntityMessage::Spawned`] avec le même `token`.
    Spawn { token: u32, kind: u8, model: u64, pose: Pose },
    /// Serveur → joueur : l'entité de son `Spawn` a ce NetId, sous ce mandat ; ses poses partent dans une case locale.
    Spawned { token: u32, netid: NetId, epoch: u32 },
    /// Joueur → serveur : un script de son jeu a créé ce personnage ou ce véhicule pour tous (`resource` : l'empreinte du nom de sa ressource). Le serveur
    /// le numérote ([`EntityMessage::Spawned`]) ou le refuse ([`EntityMessage::SpawnRefused`]). Un serveur d'avant la 0.4.9 l'ignore : il reste local.
    SpawnScripted { token: u32, kind: u8, resource: u32, model: u64, pose: Pose },
    /// Serveur → joueur : sa demande est refusée, avec la raison ([`refusals`]) ; l'entité part de son jeu.
    SpawnRefused { token: u32, reason: u8 },
    /// Joueur → serveur : il ne partage plus cette entité (sortie de sa population, loin des autres joueurs, ou supprimée par un script) ; elle part pour
    /// tous. Serveur → joueur : cette entité d'un script, qu'il simule, est supprimée ; il l'ôte de son jeu.
    Despawn { netid: NetId },
    /// Joueur → serveur : un script demande à simuler cette entité d'un script (`NetworkRequestControlOfEntity`). Accordé : `Ownership`.
    Control { netid: NetId },
    /// Joueur → serveur : son jeu vient de bousculer cette voiture garée. Accordé : `Ownership` ; il la simule jusqu'à ce qu'elle s'arrête, puis la rend (`Release`), et elle est garée là pour tous.
    Push { vehicle: NetId },
    /// Serveur → joueur, avec son `Create` : un script d'un joueur l'a créée (`resource` : l'empreinte du nom de sa ressource). Reprise, elle attend les
    /// ordres d'un script, et ne s'efface pas avec la distance.
    Scripted { netid: NetId, resource: u32 },
    /// La démarche d'un personnage de script : l'empreinte de sa façon de bouger (0 : celle de son modèle) et son allure la plus vive, en cinquantièmes (0 : la
    /// sienne). De celui qui le simule au serveur, puis à ceux qui le voient.
    Style { ped: NetId, motion: u32, pace: u8 },
    /// Un personnage ou une voiture figés là où ils sont par un script, même en l'air ou sous le sol ; `false` : ils bougent de nouveau. Joueur → serveur
    /// (`NetId::NONE` : son personnage), serveur → les autres. Un serveur d'avant la 0.6.2 l'ignore.
    Frozen { entity: NetId, on: bool },
    /// Serveur → ceux qui la voient : un autre joueur la simule maintenant (0 : personne).
    Owner { netid: NetId, owner: u32 },
    /// Un objet de script, là où il est maintenant, tenu par rien : du joueur dont les scripts le tiennent au serveur, puis du serveur à ceux qui le voient
    /// (et à celui qui le tient, si un script du serveur l'a changé). Opacité 0 : caché.
    ObjectAt { netid: NetId, alpha: u8, position: [f32; 3], rotation: [i16; 3] },
    /// De même, attaché à une autre entité en réseau, qu'il suit. Serveur → joueur : aussi après son `Create`.
    ObjectOn { netid: NetId, alpha: u8, on: Attachment },
    /// Serveur → joueurs de l'instance : la population du joueur dont le personnage est `ped` vient de celui dont le personnage est
    /// `provider` ; le même : il la fournit ; [`NetId::NONE`] : personne (population `local`, ou pas encore de place). À chaque
    /// changement, et toutes à l'arrivée et à la reprise.
    Source { ped: NetId, provider: NetId },
    /// Serveur → joueur : cette entité passe à un autre joueur ; il ne la publie plus. Joueur → serveur : il ne peut pas simuler cette entité d'un script
    /// (sans copie, ou plus de place) ; à un autre.
    Release { netid: NetId },
    /// Le point que vise un personnage (le rayon de sa caméra), pendant sa visée et ses tirs : joueur → serveur (`ped`
    /// sans importance), serveur → les autres joueurs.
    Aim { ped: NetId, point: [f32; 3] },
    /// Un coup de mêlée d'un personnage (poing, pied, crosse) : `key`, sa clé dans le registre du jeu, et celui qu'il
    /// vise ([`NetId::NONE`] : personne de connu). Joueur → serveur (`ped` sans importance), serveur → les autres
    /// joueurs. La santé perdue suit à part ([`EntityMessage::Hit`]).
    Strike { ped: NetId, target: NetId, key: u32 },
    /// Un personnage commence à monter dans un véhicule connu, à la place `seat` (−1 conducteur) : joueur → serveur (`ped`
    /// sans importance), serveur → les autres joueurs, qui le voient monter. Sa place vient ensuite
    /// ([`EntityMessage::Drive`], [`EntityMessage::Seat`]). `take` : il veut la place qu'un autre joueur tient (le serveur ne
    /// relaie qu'avec elle, et `sync_carjack 1`) ; sur le fil, le type 48 au lieu du 19, que seul un serveur de niveau
    /// [`READS_RIDE`] lit. Le serveur relaie toujours sans elle.
    Board { ped: NetId, vehicle: NetId, seat: i8, take: bool },
    /// Serveur → le joueur qui simule le passant `ped` : un joueur (`by`) a pris sa place `seat` de `vehicle`. Il le fait descendre
    /// chez lui, par le même geste que chez ce joueur.
    Evict { ped: NetId, vehicle: NetId, seat: i8, by: NetId },
    /// Serveur → joueur : ce que le serveur permet ([`rules`]), dit dès qu'il annonce lire [`READS_RIDE`], et à la reprise.
    Rules { flags: u16 },
    /// L'apparence d'un véhicule : celui qui le simule → serveur, à sa naissance puis à chaque changement ; serveur → ceux
    /// qui le voient, avec son `Create` puis à chaque changement.
    VehicleLook { vehicle: NetId, look: VehicleLook },
    /// L'état d'un véhicule (portières, pneus, vitres, coque), par les mêmes chemins.
    VehicleWear { vehicle: NetId, wear: VehicleWear },
    /// Ce que les scripts ont changé à ses pièces depuis sa naissance (l'atelier), par les mêmes chemins ; rien de changé : une liste vide.
    VehicleParts { vehicle: NetId, parts: PartChanges },
    /// Ce que ses balles ont cassé sur la voiture d'un autre (pneus, vitres : un bit chacun) : au serveur, puis à celui qui la simule.
    VehicleHit { vehicle: NetId, tyres: u8, windows: u8 },
    /// L'animation qu'un script fait jouer à un personnage, ou [`Clip::NONE`] : joueur → serveur (`ped` sans importance) à chaque
    /// changement et régulièrement tant qu'elle dure ; serveur → les autres joueurs qui le voient.
    Clip { ped: NetId, clip: Clip },
    /// Les deux couches à la même heure de scène. Une case absente interrompt cette couche seulement.
    Clips { ped: NetId, time_ms: u32, clips: ClipPair },
    /// La pose du corps d'un joueur proche. Entre le jeu et `macca-net` seulement : sur le réseau, elle prend la voie rapide
    /// ([`crate::body`]).
    Body { ped: NetId, body: crate::body::Body },
}

/// Une animation de script : les empreintes de son dictionnaire et de son clip, sa phase (0 à 1) quand elle est dite, ce que la phase
/// gagne ou perd par seconde (0 : immobile ou pas encore mesuré), sa cadence signée, son filtre d'os (0 : aucun), ses [`clip_flags`].
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clip {
    pub dict: u32,
    pub clip: u32,
    pub phase: f32,
    pub speed: f32,
    pub rate: f32,
    pub filter: u32,
    pub flags: u8,
}

/// Ce message demande une entité pour tous ([`EntityMessage::SpawnScripted`]) : reconnu sans décoder les autres.
pub fn is_scripted_spawn(payload: &[u8]) -> bool {
    payload.get(1) == Some(&SPAWN_SCRIPTED)
}

/// Pourquoi le serveur refuse une entité d'un script ([`EntityMessage::SpawnRefused`]).
pub mod refusals {
    /// Ce joueur en a déjà créé autant que le serveur le permet (`sync_maxScriptEntities`).
    pub const FULL: u8 = 1;
    /// Les créations des scripts des joueurs sont fermées (`sv_entityLockdown`, ou celle de son instance).
    pub const LOCKED: u8 = 2;
    /// Une ressource l'a refusée (`entityCreating`).
    pub const CANCELLED: u8 = 3;
    /// Un genre, un modèle ou une pose impossibles.
    pub const INVALID: u8 = 4;
    /// Plus aucun numéro libre au serveur.
    pub const EXHAUSTED: u8 = 5;
}

pub mod clip_flags {
    pub const LOOP: u8 = 1;
    /// Tient sa dernière image.
    pub const HOLD: u8 = 2;
    /// Par-dessus la marche, au lieu de tenir tout le corps.
    pub const LAYER: u8 = 4;
}

impl Clip {
    pub const NONE: Clip = Clip { dict: 0, clip: 0, phase: 0.0, speed: 0.0, rate: 0.0, filter: 0, flags: 0 };

    /// La même animation, à une autre phase.
    pub fn same(&self, other: &Clip) -> bool {
        (self.dict, self.clip, self.flags) == (other.dict, other.clip, other.flags)
    }

    /// Des réels finis et plausibles.
    pub fn is_valid(&self) -> bool {
        (0.0..=1.0).contains(&self.phase) && self.speed.abs() <= 100.0 && self.rate.abs() <= 20.0
    }

    /// Phase vue après le délai. Même règle pour une arrivée en zone et pour un dictionnaire en chargement.
    pub fn phase_at(&self, ms: u64) -> Option<f32> {
        let phase = self.phase + self.speed * ms as f32 / 1000.0;
        match self.flags & (clip_flags::LOOP | clip_flags::HOLD) {
            f if f & clip_flags::LOOP != 0 => Some(phase.rem_euclid(1.0)),
            clip_flags::HOLD => Some(phase.clamp(0.0, 1.0)),
            _ if self.speed == 0.0 && self.rate == 0.0 => (0.0..=1.0).contains(&phase).then_some(phase),
            // Les derniers 3 % ne valent plus une relance. Avant la première
            // mesure de vitesse, seule la cadence donne le sens de lecture.
            _ if self.speed < 0.0 || (self.speed == 0.0 && self.rate < 0.0) =>
                (phase > 0.03 && phase <= 1.0).then_some(phase),
            _ => (0.0..0.97).contains(&phase).then_some(phase),
        }
    }

    fn write(&self, out: &mut Vec<u8>) {
        for word in [self.dict, self.clip, self.phase.to_bits(), self.speed.to_bits(), self.rate.to_bits(), self.filter] {
            out.extend_from_slice(&word.to_le_bytes());
        }
        out.push(self.flags);
    }

    fn read(bytes: &[u8]) -> Self {
        let real = |i| f32::from_bits(u32_at(bytes, i));
        Self { dict: u32_at(bytes, 0), clip: u32_at(bytes, 4), phase: real(8), speed: real(12), rate: real(16), filter: u32_at(bytes, 20), flags: bytes[24] }
    }
}

/// Corps puis surcouche. Les appels du jeu identifient un arrêt par le couple dictionnaire et clip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipPair(pub [Clip; 2]);

impl ClipPair {
    pub const NONE: Self = Self([Clip::NONE; 2]);

    pub fn single(clip: Clip) -> Self {
        let mut pair = Self::NONE;
        pair.0[usize::from(clip.flags & clip_flags::LAYER != 0)] = clip;
        pair
    }

    pub fn first(self) -> Clip {
        if self.0[0] == Clip::NONE { self.0[1] } else { self.0[0] }
    }

    pub fn is_valid(&self) -> bool {
        let [a, b] = self.0;
        let distinct = a == Clip::NONE || (a.dict, a.clip) != (b.dict, b.clip);
        distinct && self.0.iter().enumerate().all(|(i, c)| {
            *c == Clip::NONE || (c.is_valid() && c.dict != 0 && c.clip != 0
                && (c.flags & clip_flags::LAYER != 0) == (i == 1)
                && c.flags & !(clip_flags::LOOP | clip_flags::HOLD | clip_flags::LAYER) == 0)
        })
    }

    pub fn advanced(self, ms: u64) -> Self {
        Self(self.0.map(|c| c.phase_at(ms).map_or(Clip::NONE, |phase| Clip { phase, ..c })))
    }
}

/// Ce que le serveur permet ([`EntityMessage::Rules`]).
pub mod rules {
    /// Prendre la place d'un autre joueur dans un véhicule (`sync_carjack`).
    pub const CARJACK: u16 = 1;
    /// Une voiture garée que je bouscule m'est confiée le temps qu'elle s'arrête (`sync_pushVehicles`, [`EntityMessage::Push`]).
    pub const PUSHES: u16 = 2;
}

/// Une portière arrachée.
pub const DOOR_GONE: u8 = u8::MAX;

/// Les portières (0 fermée à 200 grande ouverte, [`DOOR_GONE`]), les pneus crevés et les vitres absentes (un bit chacun), la coque
/// et le moteur (0 intacts à 255) : il fume, puis s'arrête.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VehicleWear {
    pub doors: [u8; 6],
    pub tyres: u8,
    pub windows: u8,
    pub hull: u8,
    pub engine: u8,
}

/// Les mots de la recette de naissance d'un véhicule : neuf paires (une clé, un compteur), puis la clé d'un préréglage.
pub const RECIPE_WORDS: usize = 19;

/// Ce qui se voit d'un véhicule. Le même tirage (`seed` : couleurs, variante, plaque) et la même recette font naître une voiture
/// pareille, jusqu'à ses quelque 145 pièces ; `parts` : l'empreinte de leur liste, pour le vérifier ; `dirt` : sa saleté (0 à 255).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VehicleLook {
    pub seed: u16,
    pub dirt: u8,
    pub parts: u32,
    pub recipe: [u32; RECIPE_WORDS],
}

impl VehicleLook {
    /// Une recette vide : la valeur de repos de chaque mot, qui ne voyage pas.
    pub const EMPTY_RECIPE: [u32; RECIPE_WORDS] = {
        let mut words = [0; RECIPE_WORDS];
        let mut i = 1;
        while i < RECIPE_WORDS {
            words[i] = u32::MAX;
            i += 2;
        }
        words
    };
}

/// Ce que devient un objet du décor déplacé ([`EntityMessage::Loose`]).
pub mod loose {
    /// En main (la copie tenue vient par `Held`), lâché ou lancé, posé, disparu, rendu à sa place d'origine.
    pub const HELD: u8 = 0;
    pub const MOVING: u8 = 1;
    pub const REST: u8 = 2;
    pub const GONE: u8 = 3;
    pub const BACK: u8 = 4;
    /// Une arme au sol : il la prend ; le serveur répond LOST à qui arrive second.
    pub const TAKEN: u8 = 5;
    pub const LOST: u8 = 6;
}

/// Les gestes ponctuels de [`EntityMessage::Act`]. Une valeur inconnue est ignorée : un ancien client ne lit pas les nouvelles.
pub mod acts {
    /// Il recharge son arme (`IsPedReloading` qui commence).
    pub const RELOAD: u8 = 1;
    /// Il monte ou descend une échelle (`_IS_PED_CLIMBING_LADDER`) : sa montée en cours, ou la prochaine, en est une. Redit
    /// chaque seconde tant qu'il y est ; LADDER_OFF : il l'a quittée (sa montée montrée finit d'elle-même).
    pub const LADDER: u8 = 2;
    pub const LADDER_OFF: u8 = 3;
    /// Il a pris une place du décor (un banc, un comptoir : le point de scénario qu'il occupe) ; redit chaque seconde tant qu'il
    /// y est ; POSTED_OFF : il l'a quittée.
    pub const POSTED: u8 = 4;
    pub const POSTED_OFF: u8 = 5;
    /// Son parachute : PARACHUTE + l'état du jeu (0 chute libre, 1 ouverture, 2 voile ouverte, 3 atterrissage), PARACHUTE_OFF
    /// fini. Redit chaque seconde tant qu'il dure.
    const PARACHUTE: u8 = 16;
    const PARACHUTE_OFF: u8 = 20;

    pub fn parachute(state: Option<u8>) -> u8 {
        state.map_or(PARACHUTE_OFF, |s| PARACHUTE + s.min(3))
    }

    /// L'état que dit ce geste (`Some(None)` : fini) ; `None` : un autre geste.
    pub fn parachute_state(act: u8) -> Option<Option<u8>> {
        match act {
            PARACHUTE..PARACHUTE_OFF => Some(Some(act - PARACHUTE)),
            PARACHUTE_OFF => Some(None),
            _ => None,
        }
    }
    /// Son téléphone : PHONE + le mode du jeu (0 à 31), PHONE_AWAY rangé.
    const PHONE: u8 = 64;
    const PHONE_AWAY: u8 = 96;

    pub fn phone(mode: Option<u8>) -> u8 {
        mode.map_or(PHONE_AWAY, |m| PHONE + m.min(31))
    }

    /// Le mode que dit ce geste (`Some(None)` : rangé) ; `None` : un autre geste.
    pub fn phone_mode(act: u8) -> Option<Option<u8>> {
        match act {
            PHONE..PHONE_AWAY => Some(Some(act - PHONE)),
            PHONE_AWAY => Some(None),
            _ => None,
        }
    }
}

/// Au plus tant de pièces de vêtement par personnage (au-delà, les dernières sont perdues).
pub const MAX_PIECES: usize = 24;
/// Au plus tant de parts de [`MAX_PIECES`] pièces pour le reste de l'apparence.
pub const APPEARANCE_PARTS: usize = 3;
/// L'état ordinaire d'une pièce dans le jeu (« base ») : il ne s'envoie pas.
const BASE_STATE: u32 = 0x44e2_1c90;

/// Les pièces portées, (kit, variante), dans l'ordre du jeu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pieces {
    count: u8,
    items: [(u32, u32); MAX_PIECES],
}

impl Default for Pieces {
    fn default() -> Pieces {
        Pieces { count: 0, items: [(0, 0); MAX_PIECES] }
    }
}

impl Pieces {
    /// Les MAX_PIECES premières.
    pub fn from_slice(pieces: &[(u32, u32)]) -> Pieces {
        let mut p = Pieces::default();
        for (i, &x) in pieces.iter().take(MAX_PIECES).enumerate() {
            p.items[i] = x;
            p.count = i as u8 + 1;
        }
        p
    }

    pub fn as_slice(&self) -> &[(u32, u32)] {
        &self.items[..usize::from(self.count).min(MAX_PIECES)]
    }
}

/// L'ouverture d'une porte arrachée.
pub const DOOR_BROKEN: i8 = 127;

/// Au plus tant de pièces changées par véhicule. Le jeu en a 187 sortes, un atelier complet en change une soixantaine.
pub const MAX_PART_CHANGES: usize = 90;

/// Ce que les scripts ont changé aux pièces d'un véhicule depuis sa naissance, par leurs clés : celles qu'ils ont posées, et celles de sa naissance qu'ils ont retirées sans les remplacer.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartChanges {
    fitted: u8,
    bare: u8,
    keys: [u32; MAX_PART_CHANGES],
}

impl PartChanges {
    pub const NONE: PartChanges = PartChanges { fitted: 0, bare: 0, keys: [0; MAX_PART_CHANGES] };

    /// Les premières qui tiennent, les pièces posées d'abord.
    pub fn new(fitted: &[u32], bare: &[u32]) -> PartChanges {
        let mut p = PartChanges::NONE;
        for (slot, &key) in p.keys.iter_mut().zip(fitted.iter().chain(bare)) {
            *slot = key;
        }
        p.fitted = fitted.len().min(MAX_PART_CHANGES) as u8;
        p.bare = bare.len().min(MAX_PART_CHANGES - usize::from(p.fitted)) as u8;
        p
    }

    pub fn fitted(&self) -> &[u32] {
        &self.keys[..usize::from(self.fitted).min(MAX_PART_CHANGES)]
    }

    pub fn bare(&self) -> &[u32] {
        let first = usize::from(self.fitted).min(MAX_PART_CHANGES);
        &self.keys[first..(first + usize::from(self.bare)).min(MAX_PART_CHANGES)]
    }

    pub fn is_none(&self) -> bool {
        self.fitted == 0 && self.bare == 0
    }
}

/// Au plus tant d'objets tenus ou portés par personnage.
pub const MAX_HELD: usize = 4;

/// Un objet attaché à un personnage : son modèle (64 bits), la clé de l'os qui le porte (0 : le personnage lui-même), sa place vue de
/// l'os (mm) et sa rotation ([`crate::pack_turn`]).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeldItem {
    pub model: u64,
    pub bone: u32,
    pub offset: [i16; 3],
    pub turn: u32,
}

const HELD_ITEM_SIZE: usize = 22;

/// Ce qui porte un objet attaché : une entité en réseau, la clé de l'os par lequel il tient (0 : l'entité elle-même), sa place vue de cet os (mm) et sa
/// rotation ([`crate::pack_turn`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Attachment {
    pub to: NetId,
    pub bone: u32,
    pub offset: [i16; 3],
    pub turn: u32,
}

/// Téléphone observé dans ce build. Pour chaque côté, point animé du jeu
/// puis main du corps transmis. Ne pas assimiler les autres objets au téléphone.
pub const PHONE_MODEL: u64 = 0x27ff_07a6_69b1_98f4;
pub const PHONE_HANDS: [(u32, u32); 2] = [(0x81d2_d8be, 0xb35a_ba83), (0x3331_f5d7, 0xa49b_bd43)];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    count: u8,
    items: [HeldItem; MAX_HELD],
}

impl Held {
    /// Les anciens lecteurs choisissent le téléphone natif d'après le point
    /// auxiliaire. Leur rendre l'attache neutre d'origine évite un doublon.
    pub fn for_reader(mut self, reads: u8) -> Self {
        if reads < READS_SCENE {
            for item in self.items.iter_mut().take(self.count as usize) {
                if item.model == PHONE_MODEL
                    && let Some(&(joint, _)) = PHONE_HANDS.iter().find(|&&(_, hand)| hand == item.bone)
                {
                    item.bone = joint;
                    item.offset = [0; 3];
                    item.turn = crate::pack_turn([0.0, 0.0, 0.0, 1.0]);
                }
            }
        }
        self
    }

    /// Les MAX_HELD premiers.
    pub fn from_slice(items: &[HeldItem]) -> Held {
        let mut h = Held::default();
        for (i, &x) in items.iter().take(MAX_HELD).enumerate() {
            h.items[i] = x;
            h.count = i as u8 + 1;
        }
        h
    }

    pub fn as_slice(&self) -> &[HeldItem] {
        &self.items[..usize::from(self.count).min(MAX_HELD)]
    }
}

/// Au plus tant de pièces par arme, comme dans le jeu (ses propres montages en ont jusqu'à 22).
pub const MAX_PARTS: usize = 40;

/// Une arme telle qu'elle est montée : sa définition (`weaponspec_…`, 0 : aucune), les empreintes de ses pièces dans l'ordre du jeu, et sa lampe allumée.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeaponBuild {
    pub weapon: u32,
    pub light: bool,
    count: u8,
    parts: [u32; MAX_PARTS],
}

impl Default for WeaponBuild {
    fn default() -> WeaponBuild {
        WeaponBuild { weapon: 0, light: false, count: 0, parts: [0; MAX_PARTS] }
    }
}

impl WeaponBuild {
    /// Les MAX_PARTS premières pièces ; la lampe éteinte.
    pub fn new(weapon: u32, parts: &[u32]) -> WeaponBuild {
        let mut b = WeaponBuild { weapon, count: parts.len().min(MAX_PARTS) as u8, ..WeaponBuild::default() };
        b.parts.iter_mut().zip(parts).for_each(|(had, &part)| *had = part);
        b
    }

    /// La même, lampe allumée ou éteinte.
    pub fn lit(self, light: bool) -> WeaponBuild {
        WeaponBuild { light, ..self }
    }

    pub fn parts(&self) -> &[u32] {
        &self.parts[..usize::from(self.count).min(MAX_PARTS)]
    }
}

/// Aucune case de la table de la liaison.
pub const NO_SLOT: u16 = u16::MAX;

const WELCOME: u8 = 1;
const CREATE: u8 = 2;
const REMOVE: u8 = 3;
const OWNERSHIP: u8 = 4;
const SEAT: u8 = 5;
const PED_MODEL: u8 = 6;
const DRIVE: u8 = 7;
const DRIVING: u8 = 8;
// 9 : l'heure et la météo communes, passées dans la ressource `[macca]/macca-world` (11/12/2026) ; à ne pas reprendre.
const LOOK: u8 = 10;
const CLOTHES: u8 = 11;
const HIT: u8 = 12;
const ACT: u8 = 13;
const SPAWN: u8 = 14;
const SPAWNED: u8 = 15;
const DESPAWN: u8 = 16;
const AIM: u8 = 17;
const STRIKE: u8 = 18;
const BOARD: u8 = 19;
const VEHICLE_LOOK: u8 = 20;
const VEHICLE_WEAR: u8 = 21;
const CLIP: u8 = 22;
const BODY: u8 = 23;
const HELD: u8 = 24;
const HANDS: u8 = 25;
const DOOR: u8 = 26;
const BLAST: u8 = 27;
const FLIGHT: u8 = 28;
const SPEECH: u8 = 29;
const ABOARD: u8 = 30;
const WEAPON: u8 = 31;
const GLASS: u8 = 32;
const PLAYER: u8 = 33;
const VEHICLE_HIT: u8 = 34;
const LOOSE: u8 = 35;
const DROPPED: u8 = 36;
const CLIPS: u8 = 37;
const DRIVE_NEW: u8 = 38;
const DRIVING_NEW: u8 = 39;
const PARKED: u8 = 40;
const HIT_AT: u8 = 41;
const HELD_AT: u8 = 42;
const PHONE_AT: u8 = 43;
// 44 : la place déjà tenue (`Taken`), retirée avec le tri par place (17/12/2026) ; à ne pas reprendre.
// 45 à 47 : la population par zones (47 libre) ; 48 à 50 : les places des véhicules ; 51 et 52 : réservés au corps.
const SOURCE: u8 = 45;
const RELEASE: u8 = 46;
const BOARD_TAKE: u8 = 48;
const EVICT: u8 = 49;
const RULES: u8 = 50;
const APPEARANCE: u8 = 53;
const OPACITY: u8 = 54;
const MOISTURE: u8 = 55;
const SPAWN_SCRIPTED: u8 = 56;
const SPAWN_REFUSED: u8 = 57;
const CONTROL: u8 = 58;
const SCRIPTED: u8 = 59;
const OWNER: u8 = 60;
const OBJECT_AT: u8 = 61;
const OBJECT_ON: u8 = 62;
const STYLE: u8 = 63;
const FROZEN: u8 = 64;
const VEHICLE_PARTS: u8 = 65;
const PUSH: u8 = 66;

impl EntityMessage {
    /// Chaque place que porte ce message est dans le monde. Se demande à la réception, au serveur et chez le joueur ; sans cas général, pour qu'un message
    /// neuf y passe aussi.
    pub fn in_world(&self) -> bool {
        match *self {
            Self::Create { pose, .. } | Self::Drive { pose, .. } | Self::Spawn { pose, .. } | Self::SpawnScripted { pose, .. } => in_world(pose.position()),
            Self::DriveNew { pose, .. } => in_world(pose.position),
            Self::Parked { position: at, .. } | Self::ObjectAt { position: at, .. } | Self::Aim { point: at, .. } => in_world(at),
            Self::Blast { at, .. } | Self::Flight { at, .. } | Self::Dropped { at, .. } => in_world(at),
            Self::Glass { at, push: other, .. } | Self::Loose { at, from: other, .. } => in_world(at) && in_world(other),
            Self::Welcome { .. } | Self::Remove { .. } | Self::Ownership { .. } | Self::Seat { .. } | Self::PedModel { .. } | Self::Driving { .. }
            | Self::DrivingNew { .. } | Self::Look { .. } | Self::Clothes { .. } | Self::Appearance { .. } | Self::Opacity { .. } | Self::Moisture { .. }
            | Self::Held { .. } | Self::HeldAt { .. } | Self::Weapon { .. } | Self::Aboard { .. } | Self::Speech { .. } | Self::Player { .. }
            | Self::Door { .. } | Self::Hands { .. } | Self::Hit { .. } | Self::HitAt { .. } | Self::Act { .. } | Self::PhoneAt { .. }
            | Self::Spawned { .. } | Self::SpawnRefused { .. } | Self::Despawn { .. } | Self::Control { .. } | Self::Push { .. } | Self::Scripted { .. } | Self::Style { .. }
            | Self::Frozen { .. } | Self::Owner { .. } | Self::ObjectOn { .. } | Self::Source { .. } | Self::Release { .. } | Self::Strike { .. }
            | Self::Board { .. } | Self::Evict { .. } | Self::Rules { .. } | Self::VehicleLook { .. } | Self::VehicleWear { .. } | Self::VehicleParts { .. } | Self::VehicleHit { .. }
            | Self::Clip { .. } | Self::Clips { .. } | Self::Body { .. } => true,
        }
    }

    /// Commence par [`VERSION`].
    pub fn to_bytes(&self) -> Vec<u8> {
        // Un départ d'instance peut produire des milliers de trames dans le même battement.
        // Réserver d'emblée leur longueur évite de faire grandir chaque tampon depuis un octet.
        let size = match self {
            Self::Create { pose, .. } => 33 + pose.size(),
            Self::Remove { .. } => 10,
            Self::Ownership { .. } => 22,
            Self::Seat { .. } => 19,
            Self::DriveNew { .. } => 14 + VEHICLE_SIZE,
            Self::Parked { .. } => 38,
            Self::HitAt { .. } => 40,
            Self::Held { held, .. } => 11 + held.as_slice().len() * HELD_ITEM_SIZE,
            Self::HeldAt { held, .. } => 19 + held.as_slice().len() * HELD_ITEM_SIZE,
            Self::PhoneAt { .. } => 19,
            Self::Body { .. } => 2 + crate::body::BODY_SIZE,
            Self::Clip { .. } => 35,
            Self::Clips { clips, .. } => 15 + 25 * clips.0.iter().filter(|c| **c != Clip::NONE).count(),
            Self::VehicleParts { parts, .. } => 12 + 4 * (parts.fitted().len() + parts.bare().len()),
            _ => 32,
        };
        let mut s = Vec::with_capacity(size);
        s.push(VERSION);
        match self {
            EntityMessage::Welcome { netid, epoch } => {
                s.push(WELCOME);
                write_netid(&mut s, *netid);
                s.extend_from_slice(&epoch.to_le_bytes());
            }
            EntityMessage::Create { netid, epoch, kind, model, owner, instance, slot, pose } => {
                s.push(CREATE);
                write_netid(&mut s, *netid);
                s.extend_from_slice(&epoch.to_le_bytes());
                s.push(*kind);
                s.extend_from_slice(&model.to_le_bytes());
                s.extend_from_slice(&owner.to_le_bytes());
                s.extend_from_slice(&instance.to_le_bytes());
                s.extend_from_slice(&slot.to_le_bytes());
                pose.write(&mut s);
            }
            EntityMessage::Remove { netid } => {
                s.push(REMOVE);
                write_netid(&mut s, *netid);
            }
            EntityMessage::Ownership { netid, epoch, owner, effective_tick } => {
                s.push(OWNERSHIP);
                write_netid(&mut s, *netid);
                s.extend_from_slice(&epoch.to_le_bytes());
                s.extend_from_slice(&owner.to_le_bytes());
                s.extend_from_slice(&effective_tick.to_le_bytes());
            }
            EntityMessage::Seat { ped, vehicle, seat } => {
                s.push(SEAT);
                write_netid(&mut s, *ped);
                write_netid(&mut s, *vehicle);
                s.push(*seat as u8);
            }
            EntityMessage::PedModel { model } => {
                s.push(PED_MODEL);
                s.extend_from_slice(&model.to_le_bytes());
            }
            EntityMessage::Drive { vehicle, model, seat, pose } => {
                s.push(DRIVE);
                write_netid(&mut s, *vehicle);
                s.extend_from_slice(&model.to_le_bytes());
                s.push(*seat as u8);
                pose.write(&mut s);
            }
            EntityMessage::Parked { vehicle, epoch, tick, flags, position, rotation } => {
                s.push(PARKED);
                write_netid(&mut s, *vehicle);
                s.extend_from_slice(&epoch.to_le_bytes());
                s.extend_from_slice(&tick.to_le_bytes());
                s.extend_from_slice(&flags.to_le_bytes());
                write_f32(&mut s, position);
                write_i16(&mut s, rotation);
            }
            EntityMessage::DriveNew { token, model, pose } => {
                s.push(DRIVE_NEW);
                s.extend_from_slice(&token.to_le_bytes());
                s.extend_from_slice(&model.to_le_bytes());
                Pose::Vehicle(*pose).write(&mut s);
            }
            EntityMessage::DrivingNew { token, vehicle, epoch } => {
                s.push(DRIVING_NEW);
                s.extend_from_slice(&token.to_le_bytes());
                write_netid(&mut s, *vehicle);
                s.extend_from_slice(&epoch.to_le_bytes());
            }
            EntityMessage::Driving { vehicle, epoch } => {
                s.push(DRIVING);
                write_netid(&mut s, *vehicle);
                s.extend_from_slice(&epoch.to_le_bytes());
            }
            EntityMessage::Look { ped, outfit, weapon } => {
                s.push(LOOK);
                write_netid(&mut s, *ped);
                s.extend_from_slice(&outfit.to_le_bytes());
                s.extend_from_slice(&weapon.to_le_bytes());
            }
            EntityMessage::Spawn { token, kind, model, pose } => {
                s.push(SPAWN);
                s.extend_from_slice(&token.to_le_bytes());
                s.push(*kind);
                s.extend_from_slice(&model.to_le_bytes());
                pose.write(&mut s);
            }
            EntityMessage::SpawnScripted { token, kind, resource, model, pose } => {
                s.push(SPAWN_SCRIPTED);
                s.extend_from_slice(&token.to_le_bytes());
                s.push(*kind);
                s.extend_from_slice(&resource.to_le_bytes());
                s.extend_from_slice(&model.to_le_bytes());
                pose.write(&mut s);
            }
            EntityMessage::SpawnRefused { token, reason } => {
                s.push(SPAWN_REFUSED);
                s.extend_from_slice(&token.to_le_bytes());
                s.push(*reason);
            }
            EntityMessage::Spawned { token, netid, epoch } => {
                s.push(SPAWNED);
                s.extend_from_slice(&token.to_le_bytes());
                write_netid(&mut s, *netid);
                s.extend_from_slice(&epoch.to_le_bytes());
            }
            EntityMessage::Despawn { netid } => {
                s.push(DESPAWN);
                write_netid(&mut s, *netid);
            }
            EntityMessage::Control { netid } => {
                s.push(CONTROL);
                write_netid(&mut s, *netid);
            }
            EntityMessage::Push { vehicle } => {
                s.push(PUSH);
                write_netid(&mut s, *vehicle);
            }
            EntityMessage::ObjectAt { netid, alpha, position, rotation } => {
                s.push(OBJECT_AT);
                write_netid(&mut s, *netid);
                s.push(*alpha);
                position.iter().for_each(|v| s.extend_from_slice(&v.to_le_bytes()));
                rotation.iter().for_each(|v| s.extend_from_slice(&v.to_le_bytes()));
            }
            EntityMessage::Style { ped, motion, pace } => {
                s.push(STYLE);
                write_netid(&mut s, *ped);
                s.extend_from_slice(&motion.to_le_bytes());
                s.push(*pace);
            }
            EntityMessage::Frozen { entity, on } => {
                s.push(FROZEN);
                write_netid(&mut s, *entity);
                s.push(u8::from(*on));
            }
            EntityMessage::ObjectOn { netid, alpha, on } => {
                s.push(OBJECT_ON);
                write_netid(&mut s, *netid);
                s.push(*alpha);
                write_netid(&mut s, on.to);
                s.extend_from_slice(&on.bone.to_le_bytes());
                on.offset.iter().for_each(|v| s.extend_from_slice(&v.to_le_bytes()));
                s.extend_from_slice(&on.turn.to_le_bytes());
            }
            EntityMessage::Scripted { netid, resource: value } | EntityMessage::Owner { netid, owner: value } => {
                s.push(if matches!(self, EntityMessage::Owner { .. }) { OWNER } else { SCRIPTED });
                write_netid(&mut s, *netid);
                s.extend_from_slice(&value.to_le_bytes());
            }
            EntityMessage::Source { ped, provider } => {
                s.push(SOURCE);
                write_netid(&mut s, *ped);
                write_netid(&mut s, *provider);
            }
            EntityMessage::Release { netid } => {
                s.push(RELEASE);
                write_netid(&mut s, *netid);
            }
            EntityMessage::Aim { ped, point } => {
                s.push(AIM);
                write_netid(&mut s, *ped);
                for v in point {
                    s.extend_from_slice(&v.to_le_bytes());
                }
            }
            EntityMessage::Strike { ped, target, key } => {
                s.push(STRIKE);
                write_netid(&mut s, *ped);
                write_netid(&mut s, *target);
                s.extend_from_slice(&key.to_le_bytes());
            }
            EntityMessage::Board { ped, vehicle, seat, take } => {
                s.push(if *take { BOARD_TAKE } else { BOARD });
                write_netid(&mut s, *ped);
                write_netid(&mut s, *vehicle);
                s.push(*seat as u8);
            }
            EntityMessage::Evict { ped, vehicle, seat, by } => {
                s.push(EVICT);
                write_netid(&mut s, *ped);
                write_netid(&mut s, *vehicle);
                s.push(*seat as u8);
                write_netid(&mut s, *by);
            }
            EntityMessage::Rules { flags } => {
                s.push(RULES);
                s.extend_from_slice(&flags.to_le_bytes());
            }
            EntityMessage::VehicleLook { vehicle, look } => {
                s.push(VEHICLE_LOOK);
                write_netid(&mut s, *vehicle);
                s.extend_from_slice(&look.seed.to_le_bytes());
                s.push(look.dirt);
                s.extend_from_slice(&look.parts.to_le_bytes());
                // Les mots qui disent quelque chose : un bit chacun, puis leur valeur.
                let told = (0..RECIPE_WORDS).filter(|&i| look.recipe[i] != VehicleLook::EMPTY_RECIPE[i]);
                s.extend_from_slice(&told.clone().fold(0u32, |mask, i| mask | 1 << i).to_le_bytes());
                for i in told {
                    s.extend_from_slice(&look.recipe[i].to_le_bytes());
                }
            }
            EntityMessage::VehicleWear { vehicle, wear } => {
                s.push(VEHICLE_WEAR);
                write_netid(&mut s, *vehicle);
                s.extend_from_slice(&wear.doors);
                s.extend_from_slice(&[wear.tyres, wear.windows, wear.hull, wear.engine]);
            }
            EntityMessage::Clip { ped, clip } => {
                s.push(CLIP);
                write_netid(&mut s, *ped);
                clip.write(&mut s);
            }
            EntityMessage::Clips { ped, time_ms, clips } => {
                s.push(CLIPS);
                write_netid(&mut s, *ped);
                s.extend_from_slice(&time_ms.to_le_bytes());
                let [a, b] = clips.0;
                s.push(u8::from(a != Clip::NONE) | (u8::from(b != Clip::NONE) << 1));
                for c in clips.0.iter().filter(|c| **c != Clip::NONE) {
                    c.write(&mut s);
                }
            }
            EntityMessage::Body { ped, body } => {
                s.push(BODY);
                write_netid(&mut s, *ped);
                body.write(&mut s);
            }
            EntityMessage::Act { ped, act } | EntityMessage::PhoneAt { ped, act, .. } => {
                s.push(if matches!(self, Self::PhoneAt { .. }) { PHONE_AT } else { ACT });
                write_netid(&mut s, *ped);
                s.push(*act);
                if let Self::PhoneAt { epoch, time_ms, .. } = self {
                    s.extend_from_slice(&epoch.to_le_bytes());
                    s.extend_from_slice(&time_ms.to_le_bytes());
                }
            }
            EntityMessage::Hit { ped, from, damage, weapon } | EntityMessage::HitAt { ped, from, damage, weapon, .. } => {
                s.push(if matches!(self, Self::HitAt { .. }) { HIT_AT } else { HIT });
                write_netid(&mut s, *ped);
                write_netid(&mut s, *from);
                s.extend_from_slice(&damage.to_le_bytes());
                s.extend_from_slice(&weapon.to_le_bytes());
                if let Self::HitAt { stamp, .. } = self {
                    for value in [stamp.epoch, stamp.time_ms, stamp.target_epoch, stamp.target_ms] {
                        s.extend_from_slice(&value.to_le_bytes());
                    }
                }
            }
            EntityMessage::Aboard { ped, vehicle } => {
                s.push(ABOARD);
                write_netid(&mut s, *ped);
                write_netid(&mut s, *vehicle);
            }
            EntityMessage::Speech { ped, voice, line, take } => {
                s.push(SPEECH);
                write_netid(&mut s, *ped);
                s.extend([voice, line, take].iter().flat_map(|v| v.to_le_bytes()));
            }
            EntityMessage::Blast { ped, kind, power, at } => {
                s.push(BLAST);
                write_netid(&mut s, *ped);
                s.push(*kind);
                s.extend_from_slice(&power.to_le_bytes());
                s.extend(at.iter().flat_map(|v| v.to_le_bytes()));
            }
            EntityMessage::VehicleHit { vehicle, tyres, windows } => {
                s.push(VEHICLE_HIT);
                write_netid(&mut s, *vehicle);
                s.extend_from_slice(&[*tyres, *windows]);
            }
            EntityMessage::Player { ped, player } => {
                s.push(PLAYER);
                write_netid(&mut s, *ped);
                s.extend_from_slice(&player.to_le_bytes());
            }
            EntityMessage::Glass { ped, at, push, profile } => {
                s.push(GLASS);
                write_netid(&mut s, *ped);
                s.push(*profile);
                s.extend(at.iter().chain(push).flat_map(|v| v.to_le_bytes()));
            }
            EntityMessage::Flight { ped, model, time_ms, at, turn } => {
                s.push(FLIGHT);
                write_netid(&mut s, *ped);
                s.extend_from_slice(&model.to_le_bytes());
                s.extend_from_slice(&time_ms.to_le_bytes());
                s.extend(at.iter().flat_map(|v| v.to_le_bytes()));
                s.extend(turn.iter().flat_map(|v| v.to_le_bytes()));
            }
            EntityMessage::Dropped { ped, key, build, time_ms, at } => {
                s.push(DROPPED);
                write_netid(&mut s, *ped);
                s.extend_from_slice(&key.to_le_bytes());
                s.extend_from_slice(&time_ms.to_le_bytes());
                s.extend(at.iter().flat_map(|v| v.to_le_bytes()));
                s.extend_from_slice(&build.weapon.to_le_bytes());
                s.push(build.parts().len() as u8);
                s.extend(build.parts().iter().flat_map(|p| p.to_le_bytes()));
            }
            EntityMessage::Loose { ped, key, model, from, state, time_ms, at, turn } => {
                s.push(LOOSE);
                write_netid(&mut s, *ped);
                s.extend_from_slice(&key.to_le_bytes());
                s.extend_from_slice(&model.to_le_bytes());
                s.push(*state);
                s.extend_from_slice(&time_ms.to_le_bytes());
                s.extend(from.iter().chain(at).flat_map(|v| v.to_le_bytes()));
                s.extend(turn.iter().flat_map(|v| v.to_le_bytes()));
            }
            EntityMessage::Door { ped, door, time_ms, ratio } => {
                s.push(DOOR);
                write_netid(&mut s, *ped);
                s.extend_from_slice(&door.to_le_bytes());
                s.extend_from_slice(&time_ms.to_le_bytes());
                s.push(*ratio as u8);
            }
            EntityMessage::Hands { ped, hands } => {
                s.push(HANDS);
                write_netid(&mut s, *ped);
                s.extend_from_slice(&hands.time_ms.to_le_bytes());
                s.extend(hands.angles.iter().map(|&a| a as u8));
                let side = |g: Option<crate::Grip>| g.map_or(0, |g| 1 + u8::from(g.right));
                s.push(side(hands.grips[0]) | side(hands.grips[1]) << 2);
                for g in hands.grips.iter().flatten() {
                    s.extend(g.at.iter().flat_map(|v| v.to_le_bytes()));
                    s.extend_from_slice(&g.turn.to_le_bytes());
                }
            }
            EntityMessage::Held { ped, held } | EntityMessage::HeldAt { ped, held, .. } => {
                s.push(if matches!(self, Self::HeldAt { .. }) { HELD_AT } else { HELD });
                write_netid(&mut s, *ped);
                s.push(held.as_slice().len() as u8);
                for i in held.as_slice() {
                    s.extend_from_slice(&i.model.to_le_bytes());
                    s.extend_from_slice(&i.bone.to_le_bytes());
                    s.extend(i.offset.iter().flat_map(|v| v.to_le_bytes()));
                    s.extend_from_slice(&i.turn.to_le_bytes());
                }
                if let Self::HeldAt { epoch, time_ms, .. } = self {
                    s.extend_from_slice(&epoch.to_le_bytes());
                    s.extend_from_slice(&time_ms.to_le_bytes());
                }
            }
            EntityMessage::Weapon { ped, bone, build } => {
                s.push(WEAPON);
                write_netid(&mut s, *ped);
                s.extend_from_slice(&bone.to_le_bytes());
                s.extend_from_slice(&build.weapon.to_le_bytes());
                s.extend_from_slice(&[u8::from(build.light), build.parts().len() as u8]);
                s.extend(build.parts().iter().flat_map(|p| p.to_le_bytes()));
            }
            EntityMessage::VehicleParts { vehicle, parts } => {
                s.push(VEHICLE_PARTS);
                write_netid(&mut s, *vehicle);
                s.extend_from_slice(&[parts.fitted().len() as u8, parts.bare().len() as u8]);
                s.extend(parts.fitted().iter().chain(parts.bare()).flat_map(|k| k.to_le_bytes()));
            }
            EntityMessage::Opacity { entity, alpha } => {
                s.push(OPACITY);
                write_netid(&mut s, *entity);
                s.push(*alpha);
            }
            EntityMessage::Moisture { ped, wet, sweat } => {
                s.push(MOISTURE);
                write_netid(&mut s, *ped);
                s.extend_from_slice(&[*wet, *sweat]);
            }
            EntityMessage::Appearance { ped, part, pieces } => {
                s.push(APPEARANCE);
                write_netid(&mut s, *ped);
                let pieces = pieces.as_slice();
                s.extend_from_slice(&[*part, pieces.len() as u8]);
                s.extend(pieces.iter().flat_map(|(kit, _)| kit.to_le_bytes()));
                // Un bit par pièce qui n'est pas à son état ordinaire, puis ces états.
                let special = pieces.iter().enumerate().filter(|(_, (_, state))| *state != BASE_STATE);
                let mask = special.clone().fold(0u32, |m, (i, _)| m | 1 << i);
                s.extend_from_slice(&mask.to_le_bytes()[..3]);
                s.extend(special.flat_map(|(_, (_, state))| state.to_le_bytes()));
            }
            EntityMessage::Clothes { ped, pieces } => {
                s.push(CLOTHES);
                write_netid(&mut s, *ped);
                s.push(pieces.as_slice().len() as u8);
                for (kit, variant) in pieces.as_slice() {
                    s.extend_from_slice(&kit.to_le_bytes());
                    s.extend_from_slice(&variant.to_le_bytes());
                }
            }
        }
        s
    }

    /// Refuse une autre version, un genre inconnu, une charge tronquée ou trop longue.
    pub fn from_bytes(o: &[u8]) -> Result<EntityMessage, DecodeError> {
        let (&version, rest) = o.split_first().ok_or(DecodeError::Truncated)?;
        if version != VERSION {
            return Err(DecodeError::Version(version));
        }
        let (&kind, c) = rest.split_first().ok_or(DecodeError::Truncated)?;
        let exact = |n: usize| if c.len() < n { Err(DecodeError::Truncated) } else if c.len() > n { Err(DecodeError::Trailing(c.len() - n)) } else { Ok(()) };
        Ok(match kind {
            WELCOME => {
                exact(12)?;
                EntityMessage::Welcome { netid: netid_at(c, 0), epoch: u32_at(c, 8) }
            }
            CREATE => {
                let (pose, size) = Pose::read(c.get(31..).ok_or(DecodeError::Truncated)?)?;
                exact(31 + size)?;
                EntityMessage::Create {
                    netid: netid_at(c, 0),
                    epoch: u32_at(c, 8),
                    kind: c[12],
                    model: u64::from_le_bytes(c[13..21].try_into().unwrap_or_default()),
                    owner: u32_at(c, 21),
                    instance: u32_at(c, 25),
                    slot: u16_at(c, 29),
                    pose,
                }
            }
            REMOVE => {
                exact(8)?;
                EntityMessage::Remove { netid: netid_at(c, 0) }
            }
            OWNERSHIP => {
                exact(20)?;
                EntityMessage::Ownership {
                    netid: netid_at(c, 0),
                    epoch: u32_at(c, 8),
                    owner: u32_at(c, 12),
                    effective_tick: u32_at(c, 16),
                }
            }
            SEAT => {
                exact(17)?;
                EntityMessage::Seat { ped: netid_at(c, 0), vehicle: netid_at(c, 8), seat: c[16] as i8 }
            }
            PED_MODEL => {
                exact(8)?;
                EntityMessage::PedModel { model: u64::from_le_bytes(c[..8].try_into().unwrap_or_default()) }
            }
            DRIVE => {
                let (pose, size) = Pose::read(c.get(17..).ok_or(DecodeError::Truncated)?)?;
                exact(17 + size)?;
                EntityMessage::Drive {
                    vehicle: netid_at(c, 0),
                    model: u64::from_le_bytes(c[8..16].try_into().unwrap_or_default()),
                    seat: c[16] as i8,
                    pose,
                }
            }
            PARKED => {
                exact(36)?;
                let position = f32x3_at(c, 18);
                if !position.iter().all(|x| x.is_finite()) {
                    return Err(DecodeError::Position);
                }
                let (vehicle, epoch, flags) = (netid_at(c, 0), u32_at(c, 8), u16_at(c, 16));
                if vehicle.is_none() || epoch == 0 || flags & vehicle_flags::CONTROLS != 0 {
                    return Err(DecodeError::Parked);
                }
                EntityMessage::Parked { vehicle, epoch, tick: u32_at(c, 12), flags, position, rotation: i16x3_at(c, 30) }
            }
            DRIVE_NEW => {
                exact(12 + VEHICLE_SIZE)?;
                let (Pose::Vehicle(pose), _) = Pose::read(&c[12..])? else { return Err(DecodeError::Kind(c[12])) };
                EntityMessage::DriveNew { token: u32_at(c, 0), model: u64::from_le_bytes(c[4..12].try_into().unwrap_or_default()), pose }
            }
            DRIVING_NEW => {
                exact(16)?;
                EntityMessage::DrivingNew { token: u32_at(c, 0), vehicle: netid_at(c, 4), epoch: u32_at(c, 12) }
            }
            DRIVING => {
                exact(12)?;
                EntityMessage::Driving { vehicle: netid_at(c, 0), epoch: u32_at(c, 8) }
            }
            LOOK => {
                exact(16)?;
                EntityMessage::Look { ped: netid_at(c, 0), outfit: u32_at(c, 8), weapon: u32_at(c, 12) }
            }
            SPAWN => {
                let (pose, size) = Pose::read(c.get(13..).ok_or(DecodeError::Truncated)?)?;
                exact(13 + size)?;
                EntityMessage::Spawn {
                    token: u32_at(c, 0),
                    kind: c[4],
                    model: u64::from_le_bytes(c[5..13].try_into().unwrap_or_default()),
                    pose,
                }
            }
            SPAWN_SCRIPTED => {
                let (pose, size) = Pose::read(c.get(17..).ok_or(DecodeError::Truncated)?)?;
                exact(17 + size)?;
                EntityMessage::SpawnScripted {
                    token: u32_at(c, 0),
                    kind: c[4],
                    resource: u32_at(c, 5),
                    model: u64::from_le_bytes(c[9..17].try_into().unwrap_or_default()),
                    pose,
                }
            }
            SPAWN_REFUSED => {
                exact(5)?;
                EntityMessage::SpawnRefused { token: u32_at(c, 0), reason: c[4] }
            }
            SPAWNED => {
                exact(16)?;
                EntityMessage::Spawned { token: u32_at(c, 0), netid: netid_at(c, 4), epoch: u32_at(c, 12) }
            }
            DESPAWN => {
                exact(8)?;
                EntityMessage::Despawn { netid: netid_at(c, 0) }
            }
            CONTROL => {
                exact(8)?;
                EntityMessage::Control { netid: netid_at(c, 0) }
            }
            PUSH => {
                exact(8)?;
                EntityMessage::Push { vehicle: netid_at(c, 0) }
            }
            SCRIPTED => {
                exact(12)?;
                EntityMessage::Scripted { netid: netid_at(c, 0), resource: u32_at(c, 8) }
            }
            OBJECT_AT => {
                exact(27)?;
                let real = |i: usize| f32::from_le_bytes(c[i..i + 4].try_into().unwrap_or_default());
                let angle = |i: usize| i16::from_le_bytes([c[i], c[i + 1]]);
                EntityMessage::ObjectAt { netid: netid_at(c, 0), alpha: c[8], position: [real(9), real(13), real(17)], rotation: [angle(21), angle(23), angle(25)] }
            }
            STYLE => {
                exact(13)?;
                EntityMessage::Style { ped: netid_at(c, 0), motion: u32_at(c, 8), pace: c[12] }
            }
            FROZEN => {
                exact(9)?;
                EntityMessage::Frozen { entity: netid_at(c, 0), on: c[8] != 0 }
            }
            OBJECT_ON => {
                exact(31)?;
                let half = |i: usize| i16::from_le_bytes([c[i], c[i + 1]]);
                let on = Attachment { to: netid_at(c, 9), bone: u32_at(c, 17), offset: [half(21), half(23), half(25)], turn: u32_at(c, 27) };
                EntityMessage::ObjectOn { netid: netid_at(c, 0), alpha: c[8], on }
            }
            OWNER => {
                exact(12)?;
                EntityMessage::Owner { netid: netid_at(c, 0), owner: u32_at(c, 8) }
            }
            SOURCE => {
                exact(16)?;
                EntityMessage::Source { ped: netid_at(c, 0), provider: netid_at(c, 8) }
            }
            RELEASE => {
                exact(8)?;
                EntityMessage::Release { netid: netid_at(c, 0) }
            }
            AIM => {
                exact(20)?;
                let f = |i: usize| f32::from_le_bytes([c[i], c[i + 1], c[i + 2], c[i + 3]]);
                EntityMessage::Aim { ped: netid_at(c, 0), point: [f(8), f(12), f(16)] }
            }
            STRIKE => {
                exact(20)?;
                EntityMessage::Strike { ped: netid_at(c, 0), target: netid_at(c, 8), key: u32_at(c, 16) }
            }
            BOARD | BOARD_TAKE => {
                exact(17)?;
                EntityMessage::Board { ped: netid_at(c, 0), vehicle: netid_at(c, 8), seat: c[16] as i8, take: kind == BOARD_TAKE }
            }
            EVICT => {
                exact(25)?;
                EntityMessage::Evict { ped: netid_at(c, 0), vehicle: netid_at(c, 8), seat: c[16] as i8, by: netid_at(c, 17) }
            }
            RULES => {
                exact(2)?;
                EntityMessage::Rules { flags: u16_at(c, 0) }
            }
            VEHICLE_LOOK => {
                if c.len() < 19 {
                    return Err(DecodeError::Truncated);
                }
                let mask = u32_at(c, 15);
                if mask >> RECIPE_WORDS != 0 {
                    return Err(DecodeError::Trailing(mask.count_ones() as usize));
                }
                exact(19 + mask.count_ones() as usize * 4)?;
                let mut recipe = VehicleLook::EMPTY_RECIPE;
                for (n, i) in (0..RECIPE_WORDS).filter(|i| mask & 1 << i != 0).enumerate() {
                    recipe[i] = u32_at(c, 19 + n * 4);
                }
                let look = VehicleLook { seed: u16::from_le_bytes([c[8], c[9]]), dirt: c[10], parts: u32_at(c, 11), recipe };
                EntityMessage::VehicleLook { vehicle: netid_at(c, 0), look }
            }
            VEHICLE_WEAR => {
                exact(18)?;
                let wear = VehicleWear { doors: [c[8], c[9], c[10], c[11], c[12], c[13]], tyres: c[14], windows: c[15], hull: c[16], engine: c[17] };
                EntityMessage::VehicleWear { vehicle: netid_at(c, 0), wear }
            }
            CLIP => {
                exact(33)?;
                EntityMessage::Clip { ped: netid_at(c, 0), clip: Clip::read(&c[8..]) }
            }
            CLIPS => {
                let mask = *c.get(12).ok_or(DecodeError::Truncated)?;
                if mask > 3 {
                    return Err(DecodeError::Clips);
                }
                exact(13 + 25 * mask.count_ones() as usize)?;
                let mut clips = ClipPair::NONE;
                let mut at = 13;
                for (i, clip) in clips.0.iter_mut().enumerate() {
                    if mask & (1 << i) != 0 {
                        *clip = Clip::read(&c[at..]);
                        if *clip == Clip::NONE {
                            return Err(DecodeError::Clips);
                        }
                        at += 25;
                    }
                }
                if !clips.is_valid() {
                    return Err(DecodeError::Clips);
                }
                EntityMessage::Clips { ped: netid_at(c, 0), time_ms: u32_at(c, 8), clips }
            }
            BODY => {
                exact(crate::body::BODY_SIZE)?;
                EntityMessage::Body { ped: netid_at(c, 0), body: crate::body::Body::read(&c[8..]).ok_or(DecodeError::Truncated)? }
            }
            ACT => {
                exact(9)?;
                EntityMessage::Act { ped: netid_at(c, 0), act: c[8] }
            }
            PHONE_AT => {
                exact(17)?;
                let (act, epoch) = (c[8], u32_at(c, 9));
                if acts::phone_mode(act).is_none() {
                    return Err(DecodeError::PhoneMode(act));
                }
                if epoch == 0 {
                    return Err(DecodeError::CarryEpoch);
                }
                EntityMessage::PhoneAt { ped: netid_at(c, 0), act, epoch, time_ms: u32_at(c, 13) }
            }
            HIT | HIT_AT => {
                exact(if kind == HIT { 22 } else { 38 })?;
                let (ped, from) = (netid_at(c, 0), netid_at(c, 8));
                let (damage, weapon) = (u16::from_le_bytes([c[16], c[17]]), u32_at(c, 18));
                if kind == HIT {
                    EntityMessage::Hit { ped, from, damage, weapon }
                } else {
                    let stamp = HitStamp {
                        epoch: u32_at(c, 22), time_ms: u32_at(c, 26),
                        target_epoch: u32_at(c, 30), target_ms: u32_at(c, 34),
                    };
                    EntityMessage::HitAt { ped, from, damage, weapon, stamp }
                }
            }
            ABOARD => {
                exact(16)?;
                EntityMessage::Aboard { ped: netid_at(c, 0), vehicle: netid_at(c, 8) }
            }
            SPEECH => {
                exact(20)?;
                EntityMessage::Speech { ped: netid_at(c, 0), voice: u32_at(c, 8), line: u32_at(c, 12), take: u32_at(c, 16) }
            }
            BLAST => {
                exact(23)?;
                EntityMessage::Blast { ped: netid_at(c, 0), kind: c[8], power: u16::from_le_bytes([c[9], c[10]]), at: std::array::from_fn(|i| f32::from_bits(u32_at(c, 11 + 4 * i))) }
            }
            VEHICLE_HIT => {
                exact(10)?;
                EntityMessage::VehicleHit { vehicle: netid_at(c, 0), tyres: c[8], windows: c[9] }
            }
            PLAYER => {
                exact(12)?;
                EntityMessage::Player { ped: netid_at(c, 0), player: u32_at(c, 8) }
            }
            GLASS => {
                exact(33)?;
                let three = |from: usize| std::array::from_fn(|i| f32::from_bits(u32_at(c, from + 4 * i)));
                EntityMessage::Glass { ped: netid_at(c, 0), profile: c[8], at: three(9), push: three(21) }
            }
            FLIGHT => {
                exact(38)?;
                EntityMessage::Flight {
                    ped: netid_at(c, 0),
                    model: u64::from(u32_at(c, 8)) | u64::from(u32_at(c, 12)) << 32,
                    time_ms: u32_at(c, 16),
                    at: std::array::from_fn(|i| f32::from_bits(u32_at(c, 20 + 4 * i))),
                    turn: std::array::from_fn(|i| i16::from_le_bytes([c[32 + 2 * i], c[33 + 2 * i]])),
                }
            }
            DROPPED => {
                let count = usize::from(*c.get(36).ok_or(DecodeError::Truncated)?);
                if count > MAX_PARTS {
                    return Err(DecodeError::Trailing(count - MAX_PARTS));
                }
                exact(37 + count * 4)?;
                let parts: Vec<u32> = (0..count).map(|i| u32_at(c, 37 + i * 4)).collect();
                EntityMessage::Dropped {
                    ped: netid_at(c, 0),
                    key: u64::from(u32_at(c, 8)) | u64::from(u32_at(c, 12)) << 32,
                    time_ms: u32_at(c, 16),
                    at: std::array::from_fn(|i| f32::from_bits(u32_at(c, 20 + 4 * i))),
                    build: WeaponBuild::new(u32_at(c, 32), &parts),
                }
            }
            LOOSE => {
                exact(59)?;
                let long = |i: usize| u64::from(u32_at(c, i)) | u64::from(u32_at(c, i + 4)) << 32;
                let three = |from: usize| std::array::from_fn(|i| f32::from_bits(u32_at(c, from + 4 * i)));
                EntityMessage::Loose {
                    ped: netid_at(c, 0),
                    key: long(8),
                    model: long(16),
                    state: c[24],
                    time_ms: u32_at(c, 25),
                    from: three(29),
                    at: three(41),
                    turn: std::array::from_fn(|i| i16::from_le_bytes([c[53 + 2 * i], c[54 + 2 * i]])),
                }
            }
            DOOR => {
                exact(21)?;
                EntityMessage::Door { ped: netid_at(c, 0), door: u64::from(u32_at(c, 8)) | u64::from(u32_at(c, 12)) << 32, time_ms: u32_at(c, 16), ratio: c[20] as i8 }
            }
            HANDS => {
                const AT: usize = 12 + crate::HAND_ANGLES;
                let sides = *c.get(AT).ok_or(DecodeError::Truncated)?;
                let sides = [sides & 3, sides >> 2 & 3];
                exact(AT + 1 + 10 * sides.iter().filter(|&&s| s != 0).count())?;
                let mut at = AT + 1;
                let grips = sides.map(|side| {
                    (side != 0).then(|| {
                        at += 10;
                        crate::Grip { right: side == 2, at: std::array::from_fn(|i| u16_at(c, at - 10 + 2 * i) as i16), turn: u32_at(c, at - 4) }
                    })
                });
                EntityMessage::Hands { ped: netid_at(c, 0), hands: crate::Hands { time_ms: u32_at(c, 8), angles: std::array::from_fn(|i| c[12 + i] as i8), grips } }
            }
            HELD | HELD_AT => {
                let count = usize::from(*c.get(8).ok_or(DecodeError::Truncated)?);
                if count > MAX_HELD {
                    return Err(DecodeError::Trailing(count - MAX_HELD));
                }
                let end = 9 + count * HELD_ITEM_SIZE;
                exact(if kind == HELD { end } else { end + 8 })?;
                let ped = netid_at(c, 0);
                let mut held = Held { count: count as u8, ..Held::default() };
                for (i, item) in held.items[..count].iter_mut().enumerate() {
                    let at = 9 + i * HELD_ITEM_SIZE;
                    let half = |k: usize| i16::from_le_bytes([c[at + 12 + 2 * k], c[at + 13 + 2 * k]]);
                    let model = u64::from(u32_at(c, at)) | u64::from(u32_at(c, at + 4)) << 32;
                    *item = HeldItem { model, bone: u32_at(c, at + 8), offset: [half(0), half(1), half(2)], turn: u32_at(c, at + 18) };
                }
                if kind == HELD {
                    EntityMessage::Held { ped, held }
                } else {
                    let epoch = u32_at(c, end);
                    if epoch == 0 {
                        return Err(DecodeError::CarryEpoch);
                    }
                    EntityMessage::HeldAt { ped, held, epoch, time_ms: u32_at(c, end + 4) }
                }
            }
            WEAPON => {
                let count = usize::from(*c.get(17).ok_or(DecodeError::Truncated)?);
                if count > MAX_PARTS {
                    return Err(DecodeError::Trailing(count - MAX_PARTS));
                }
                exact(18 + count * 4)?;
                let parts: Vec<u32> = (0..count).map(|i| u32_at(c, 18 + i * 4)).collect();
                EntityMessage::Weapon { ped: netid_at(c, 0), bone: u32_at(c, 8), build: WeaponBuild::new(u32_at(c, 12), &parts).lit(c[16] != 0) }
            }
            OPACITY => {
                exact(9)?;
                EntityMessage::Opacity { entity: netid_at(c, 0), alpha: c[8] }
            }
            MOISTURE => {
                exact(10)?;
                EntityMessage::Moisture { ped: netid_at(c, 0), wet: c[8], sweat: c[9] }
            }
            APPEARANCE => {
                let (&part, count) = (c.get(8).ok_or(DecodeError::Truncated)?, usize::from(*c.get(9).ok_or(DecodeError::Truncated)?));
                if usize::from(part) >= APPEARANCE_PARTS || count > MAX_PIECES {
                    return Err(DecodeError::Trailing(usize::from(part).max(count)));
                }
                let states = 13 + count * 4;
                let mask = c.get(states - 3..states).ok_or(DecodeError::Truncated)?;
                let mask = u32::from_le_bytes([mask[0], mask[1], mask[2], 0]);
                exact(states + mask.count_ones() as usize * 4)?;
                if mask >> count != 0 {
                    return Err(DecodeError::Trailing(count));
                }
                let mut at = states;
                let items: Vec<(u32, u32)> = (0..count)
                    .map(|i| {
                        let special = mask & 1 << i != 0;
                        let state = if special { u32_at(c, at) } else { BASE_STATE };
                        at += usize::from(special) * 4;
                        (u32_at(c, 10 + i * 4), state)
                    })
                    .collect();
                EntityMessage::Appearance { ped: netid_at(c, 0), part, pieces: Pieces::from_slice(&items) }
            }
            CLOTHES => {
                let count = usize::from(*c.get(8).ok_or(DecodeError::Truncated)?);
                if count > MAX_PIECES {
                    return Err(DecodeError::Trailing(count - MAX_PIECES));
                }
                exact(9 + count * 8)?;
                let items: Vec<(u32, u32)> = (0..count).map(|i| (u32_at(c, 9 + i * 8), u32_at(c, 13 + i * 8))).collect();
                EntityMessage::Clothes { ped: netid_at(c, 0), pieces: Pieces::from_slice(&items) }
            }
            VEHICLE_PARTS => {
                let count = |i: usize| c.get(i).map(|n| usize::from(*n)).ok_or(DecodeError::Truncated);
                let (fitted, bare) = (count(8)?, count(9)?);
                if fitted + bare > MAX_PART_CHANGES {
                    return Err(DecodeError::Trailing(fitted + bare - MAX_PART_CHANGES));
                }
                exact(10 + (fitted + bare) * 4)?;
                let keys: Vec<u32> = (0..fitted + bare).map(|i| u32_at(c, 10 + i * 4)).collect();
                EntityMessage::VehicleParts { vehicle: netid_at(c, 0), parts: PartChanges::new(&keys[..fitted], &keys[fitted..]) }
            }
            other => return Err(DecodeError::Kind(other)),
        })
    }
}

// --------------------------------------------------------------------------- les conversions
/// Un cap en radians (n'importe lequel) vers 0 à 65 535.
pub fn heading_from_radians(r: f32) -> u16 {
    let turn = std::f32::consts::TAU;
    let n = (r.rem_euclid(turn) / turn * 65_536.0).round();
    (n as u32 % 65_536) as u16
}

/// Le cap en radians (0 à 2π).
pub fn heading_to_radians(c: u16) -> f32 {
    f32::from(c) / 65_536.0 * std::f32::consts::TAU
}

/// Une vitesse en m/s vers des cm/s, saturée à ± 327,67 m/s.
pub fn cm_per_second(m_per_s: f32) -> i16 {
    if m_per_s.is_nan() { 0 } else { (m_per_s * 100.0).round().clamp(-32_767.0, 32_767.0) as i16 }
}

/// Un angle en radians (n'importe lequel) vers −32 768 à 32 767 pour −π à π, à π/32 768 près.
pub fn angle_from_radians(r: f32) -> i16 {
    if !r.is_finite() {
        return 0;
    }
    let pi = std::f32::consts::PI;
    let wrapped = (r + pi).rem_euclid(std::f32::consts::TAU) - pi;
    let n = (wrapped / pi * 32_768.0).round() as i32;
    // π lui-même revient à −π : le même angle.
    (if n >= 32_768 { n - 65_536 } else { n }) as i16
}

/// L'angle en radians (−π à π).
pub fn angle_to_radians(a: i16) -> f32 {
    f32::from(a) / 32_768.0 * std::f32::consts::PI
}

/// Bits de [`PedPose::flags`], lus en jeu (`IsPedJumping`, `IsPedFalling`, `IsPedSwimming`, `IsPedClimbing`,
/// `IsPedRagdoll`).
pub mod flags {
    pub const JUMP: u8 = 1 << 0;
    pub const FALL: u8 = 1 << 1;
    pub const SWIM: u8 = 1 << 2;
    pub const CLIMB: u8 = 1 << 3;
    pub const RAGDOLL: u8 = 1 << 4;
    /// Accroupi : la posture du composant de locomotion (`puppets/body.rs`).
    pub const CROUCH: u8 = 1 << 5;
    /// En visée (arme en main) : la marionnette vise devant elle.
    pub const AIM: u8 = 1 << 6;
    /// Un tir (`IsPedShooting`), tenu 150 ms pour passer le relais : la marionnette tire tant qu'il dure.
    pub const SHOOT: u8 = 1 << 7;
}

/// Bits de [`VehiclePose::flags`].
pub mod vehicle_flags {
    pub const LIGHTS: u16 = 1 << 0;
    pub const HORN: u16 = 1 << 1;
    pub const HANDBRAKE: u16 = 1 << 2;
    pub const ENGINE: u16 = 1 << 3;
    pub const SIREN: u16 = 1 << 4;
    /// Les clignotants : le côté 0 et le côté 1 du jeu.
    pub const BLINKER_0: u16 = 1 << 5;
    pub const BLINKER_1: u16 = 1 << 6;
    /// Les commandes de son conducteur sont dans la pose : `steering` (−127 à 127, positif à gauche), `throttle` (un i8 :
    /// −127 à 127, négatif en marche arrière), `brake` (0 à 255) et le frein à main.
    pub const CONTROLS: u16 = 1 << 7;
    /// Les pleins phares : octet 61 de la pose, zéro chez un programme d'avant.
    pub const FULL_BEAM: u16 = 1 << 8;
}

/// Une vitesse angulaire en rad/s vers des mrad/s, saturée.
pub fn mrad_per_second(rad_per_s: f32) -> i16 {
    if rad_per_s.is_nan() { 0 } else { (rad_per_s * 1000.0).round().clamp(-32_767.0, 32_767.0) as i16 }
}

// --------------------------------------------------------------------------- les refus et les octets
/// Pourquoi des octets ne se lisent pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeError {
    ScaledSpeed,
    CarryEpoch,
    PhoneMode(u8),
    Parked,
    Clips,
    Truncated,
    Version(u8),
    Kind(u8),
    Gait(u8),
    /// Une position qui n'est pas un nombre fini.
    Position,
    Trailing(usize),
    BatchTooLarge(usize),
    /// Un décalage au-delà d'un battement (µs).
    Offset(u16),
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DecodeError::ScaledSpeed => write!(f, "compact velocity exceeds the full pose range"),
            DecodeError::CarryEpoch => write!(f, "missing epoch for a dated carried object or phone"),
            DecodeError::PhoneMode(act) => write!(f, "invalid phone mode {act}"),
            DecodeError::Parked => write!(f, "invalid parked vehicle"),
            DecodeError::Clips => write!(f, "invalid animation layers"),
            DecodeError::Truncated => write!(f, "truncated"),
            DecodeError::Version(v) => write!(f, "unknown sync format version {v} (this side reads version {VERSION})"),
            DecodeError::Kind(g) => write!(f, "unknown sync kind {g}"),
            DecodeError::Gait(a) => write!(f, "unknown gait {a}"),
            DecodeError::Position => write!(f, "position is not finite"),
            DecodeError::Trailing(n) => write!(f, "{n} extra bytes"),
            DecodeError::BatchTooLarge(n) => write!(f, "batch of {n} bytes, maximum {BATCH_MAX}"),
            DecodeError::Offset(n) => write!(f, "offset of {n} µs, maximum {OFFSET_MAX_US}"),
        }
    }
}

impl std::error::Error for DecodeError {}

/// Le lot réseau s'allonge au fil des poses. Une place a déjà sa taille définitive.
trait Bytes {
    fn extend_from_slice(&mut self, bytes: &[u8]);
}

impl Bytes for Vec<u8> {
    fn extend_from_slice(&mut self, bytes: &[u8]) {
        Vec::extend_from_slice(self, bytes);
    }
}

impl Bytes for &mut [u8] {
    fn extend_from_slice(&mut self, bytes: &[u8]) {
        let (here, rest) = std::mem::take(self).split_at_mut(bytes.len());
        here.copy_from_slice(bytes);
        *self = rest;
    }
}

fn write_netid(s: &mut impl Bytes, n: NetId) {
    s.extend_from_slice(&n.index.to_le_bytes());
    s.extend_from_slice(&n.generation.to_le_bytes());
}

fn write_header(s: &mut impl Bytes, e: &Header) {
    write_netid(s, e.netid);
    s.extend_from_slice(&e.epoch.to_le_bytes());
    s.extend_from_slice(&e.sequence.to_le_bytes());
    s.extend_from_slice(&e.tick.to_le_bytes());
    s.extend_from_slice(&e.offset_us.min(OFFSET_MAX_US).to_le_bytes());
}

fn write_f32(s: &mut impl Bytes, v: &[f32; 3]) {
    for c in v {
        s.extend_from_slice(&c.to_le_bytes());
    }
}

fn write_i16(s: &mut impl Bytes, v: &[i16; 3]) {
    for c in v {
        s.extend_from_slice(&c.to_le_bytes());
    }
}

fn read_header(o: &[u8]) -> Result<Header, DecodeError> {
    let offset_us = u16_at(o, 24);
    if offset_us > OFFSET_MAX_US {
        return Err(DecodeError::Offset(offset_us));
    }
    Ok(Header { netid: netid_at(o, 4), epoch: u32_at(o, 12), sequence: u32_at(o, 16), tick: u32_at(o, 20), offset_us })
}

// Les appelants ont vérifié la longueur.
fn u16_at(o: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([o[i], o[i + 1]])
}

fn u32_at(o: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([o[i], o[i + 1], o[i + 2], o[i + 3]])
}

fn netid_at(o: &[u8], i: usize) -> NetId {
    NetId { index: u32_at(o, i), generation: u32_at(o, i + 4) }
}

fn f32x3_at(o: &[u8], i: usize) -> [f32; 3] {
    [0, 4, 8].map(|d| f32::from_le_bytes([o[i + d], o[i + d + 1], o[i + d + 2], o[i + d + 3]]))
}

fn i16x3_at(o: &[u8], i: usize) -> [i16; 3] {
    [0, 2, 4].map(|d| i16::from_le_bytes([o[i + d], o[i + d + 1]]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(i: u32) -> Header {
        Header { netid: NetId { index: i, generation: 7 }, epoch: 3, sequence: 1000 + i, tick: 123_456, offset_us: 8_333 }
    }

    fn ped(i: u32) -> Pose {
        Pose::Ped(PedPose {
            header: header(i),
            flags: 0,
            gait: Gait::Run,
            heading: heading_from_radians(1.5),
            position: [-1234.5, 8000.25, 31.0],
            velocity: [cm_per_second(4.2), cm_per_second(-0.5), 0],
        })
    }

    fn vehicle(i: u32) -> Pose {
        Pose::Vehicle(VehiclePose {
            header: header(i),
            flags: 0b101,
            position: [10.0, -20.0, 5.5],
            rotation: [angle_from_radians(-0.05), angle_from_radians(0.785), angle_from_radians(4.712_389)],
            velocity: [cm_per_second(25.0), 0, 0],
            angular_velocity: [0, 0, mrad_per_second(0.8)],
            steering: -40,
            throttle: 200,
            brake: 0,
        })
    }

    #[test]
    fn frozen_format_sizes_and_offsets() {
        let mut o = Vec::new();
        ped(1).write(&mut o);
        assert_eq!(o.len(), PED_SIZE);
        assert_eq!((o[0], o[2]), (KIND_PED, Gait::Run as u8));
        assert_eq!(u32_at(&o, 4), 1);
        assert_eq!(u32_at(&o, 20), 123_456);
        assert_eq!(f32x3_at(&o, 28), [-1234.5, 8000.25, 31.0]);
        let mut o = Vec::new();
        vehicle(2).write(&mut o);
        assert_eq!(o.len(), VEHICLE_SIZE);
        assert_eq!(o[0], KIND_VEHICLE);
        assert_eq!(i16x3_at(&o, 40), [-522, 8_188, -16_384], "3π/2 devient −π/2");
        assert_eq!((o[58] as i8, o[59], o[60]), (-40, 200, 0));
    }

    #[test]
    fn palm_attachment_downgrades_only_the_matching_phone() {
        assert!(write_batch(0, &[]).unwrap()[2] >= READS_SCENE);
        for (joint, bone) in PHONE_HANDS {
            let phone = HeldItem { model: PHONE_MODEL, bone, offset: [102, 22, 53], turn: 123 };
            let other = HeldItem { model: 7, ..phone };
            let native = HeldItem { bone: joint, ..phone };
            let held = Held::from_slice(&[other, phone, native]);
            assert_eq!(held.for_reader(READS_SCENE), held);
            let old = held.for_reader(READS_SCENE - 1);
            assert_eq!(old.as_slice(), &[other, HeldItem { offset: [0; 3], turn: crate::pack_turn([0., 0., 0., 1.]), ..native }, native]);
            assert_eq!(old.for_reader(0), old);
        }
    }

    #[test]
    fn dated_objects_keep_the_legacy_item_layout_and_a_strict_length() {
        assert!(write_batch(0, &[]).unwrap()[2] >= READS_SCENE);
        let ped = NetId { index: 0x1122, generation: 3 };
        let items: [HeldItem; MAX_HELD] = std::array::from_fn(|i| HeldItem {
            model: 0x1122_3344_5566_7788 + i as u64,
            bone: 0x1234_5678,
            offset: [i16::MIN, i as i16, i16::MAX],
            turn: 0x89ab_cdef,
        });
        for n in 0..=MAX_HELD {
            let held = Held::from_slice(&items[..n]);
            let epoch = 0x1234_5678;
            let time_ms = if n == 0 { 0 } else { u32::MAX };
            let old = EntityMessage::Held { ped, held };
            let legacy = old.to_bytes();
            assert_eq!((legacy[1], legacy[10], legacy.len()), (24, n as u8, 11 + 22 * n));
            assert_eq!(EntityMessage::from_bytes(&legacy), Ok(old));
            let message = EntityMessage::HeldAt { ped, held, epoch, time_ms };
            let bytes = message.to_bytes();
            let end = legacy.len();
            assert_eq!((bytes[1], bytes.len()), (42, end + 8));
            assert_eq!(&bytes[2..end], &legacy[2..]);
            assert_eq!(&bytes[end..end + 4], &epoch.to_le_bytes());
            assert_eq!(&bytes[end + 4..], &time_ms.to_le_bytes());
            assert_eq!(EntityMessage::from_bytes(&bytes), Ok(message));
            for cut in 0..bytes.len() {
                assert!(EntityMessage::from_bytes(&bytes[..cut]).is_err(), "taille {cut}, objets {n}");
            }
            let mut bad = bytes.clone();
            bad.push(0);
            assert_eq!(EntityMessage::from_bytes(&bad), Err(DecodeError::Trailing(1)));
            let mut bad = bytes.clone();
            bad[1] = HELD;
            assert_eq!(EntityMessage::from_bytes(&bad), Err(DecodeError::Trailing(8)));
            let mut bad = bytes;
            bad[end..end + 4].fill(0);
            assert_eq!(EntityMessage::from_bytes(&bad), Err(DecodeError::CarryEpoch));
        }
        // La longueur correspond à cinq objets. Le plafond reste de quatre.
        let mut too_many = vec![0; 19 + 5 * 22];
        too_many[..2].copy_from_slice(&[VERSION, HELD_AT]);
        too_many[10] = 5;
        too_many[11 + 5 * 22] = 1;
        assert_eq!(EntityMessage::from_bytes(&too_many), Err(DecodeError::Trailing(1)));
    }

    #[test]
    fn dated_phone_accepts_only_phone_modes_and_putting_it_away() {
        let (ped, epoch, time_ms) = (NetId::NONE, 0x1020_3040u32, 0x90ab_cdefu32);
        for act in 0..=u8::MAX {
            let old = EntityMessage::Act { ped, act };
            let legacy = old.to_bytes();
            assert_eq!((legacy[1], legacy.len()), (13, 11));
            assert_eq!(EntityMessage::from_bytes(&legacy), Ok(old));
            let message = EntityMessage::PhoneAt { ped, act, epoch, time_ms };
            let bytes = message.to_bytes();
            assert_eq!((bytes[1], bytes.len()), (43, 19));
            assert_eq!(&bytes[2..11], &legacy[2..]);
            assert_eq!(&bytes[11..15], &epoch.to_le_bytes());
            assert_eq!(&bytes[15..], &time_ms.to_le_bytes());
            if (64..=96).contains(&act) {
                assert_eq!(EntityMessage::from_bytes(&bytes), Ok(message));
            } else {
                assert_eq!(EntityMessage::from_bytes(&bytes), Err(DecodeError::PhoneMode(act)));
            }
        }
        let stop = EntityMessage::PhoneAt { ped, act: acts::phone(None), epoch, time_ms: 0 };
        let mut bytes = stop.to_bytes();
        assert_eq!(EntityMessage::from_bytes(&bytes), Ok(stop));
        for cut in 0..bytes.len() {
            assert_eq!(EntityMessage::from_bytes(&bytes[..cut]), Err(DecodeError::Truncated));
        }
        bytes.push(0);
        assert_eq!(EntityMessage::from_bytes(&bytes), Err(DecodeError::Trailing(1)));
        bytes.truncate(19);
        bytes[1] = ACT;
        assert_eq!(EntityMessage::from_bytes(&bytes), Err(DecodeError::Trailing(8)));
        bytes[1] = PHONE_AT;
        bytes[11..15].fill(0);
        assert_eq!(EntityMessage::from_bytes(&bytes), Err(DecodeError::CarryEpoch));
    }

    #[test]
    fn dated_points_use_a_distinct_kind_without_extending_the_legacy_message() {
        let ped = NetId { index: 5, generation: 9 };
        let from = NetId::NONE;
        let stamp = HitStamp { epoch: 2, time_ms: 11, target_epoch: 4, target_ms: u32::MAX - 2 };
        let legacy = EntityMessage::Hit { ped, from, damage: 3, weapon: 0 }.to_bytes();
        let event = EntityMessage::HitAt { ped, from, damage: 3, weapon: 0, stamp };
        let mut bytes = event.to_bytes();
        assert_eq!((legacy.len(), legacy[1]), (24, 12));
        assert_eq!((bytes.len(), bytes[1]), (40, 41));
        assert_eq!(&bytes[2..24], &legacy[2..]);
        assert_eq!(EntityMessage::from_bytes(&bytes), Ok(event));
        for n in 0..bytes.len() {
            assert!(EntityMessage::from_bytes(&bytes[..n]).is_err());
        }
        bytes.push(0);
        assert!(EntityMessage::from_bytes(&bytes).is_err());
        bytes[1] = HIT;
        assert!(EntityMessage::from_bytes(&bytes).is_err());
    }

    #[test]
    fn parking_preserves_orientation_and_lights_without_a_driving_order() {
        let parked = EntityMessage::Parked {
            vehicle: NetId { index: 12, generation: 3 }, epoch: 17, tick: u32::MAX,
            flags: vehicle_flags::LIGHTS | vehicle_flags::FULL_BEAM,
            position: [19.5, -320.85, 10.0], rotation: [-1687, 321, -7950],
        };
        let bytes = parked.to_bytes();
        assert_eq!(bytes.len(), 38);
        assert_eq!(EntityMessage::from_bytes(&bytes), Ok(parked));
        for i in 0..bytes.len() {
            assert!(EntityMessage::from_bytes(&bytes[..i]).is_err());
        }
        let mut bad = bytes.clone();
        bad[10..14].fill(0);
        assert_eq!(EntityMessage::from_bytes(&bad), Err(DecodeError::Parked));
        bad = bytes.clone();
        bad[18] |= vehicle_flags::CONTROLS as u8;
        assert_eq!(EntityMessage::from_bytes(&bad), Err(DecodeError::Parked));
        bad = bytes.clone();
        bad[20..24].copy_from_slice(&f32::INFINITY.to_le_bytes());
        assert_eq!(EntityMessage::from_bytes(&bad), Err(DecodeError::Position));
        bad = bytes;
        bad.push(0);
        assert_eq!(EntityMessage::from_bytes(&bad), Err(DecodeError::Trailing(1)));
    }

    #[test]
    fn batch_round_trip() {
        let poses = [ped(1), vehicle(2), ped(3)];
        let batch = write_batch(77, &poses).unwrap();
        assert_eq!(batch.len(), BATCH_HEADER_SIZE + 2 * PED_SIZE + VEHICLE_SIZE);
        let (header, reads) = read_batch(&batch).unwrap();
        assert_eq!(header, BatchHeader { version: VERSION, count: 3, reads: READS, tick: 77 });
        assert_eq!(reads, poses);
        assert_eq!(batch_room(0, PED_SIZE), 24);
        assert!(write_batch(0, &[ped(0); 24]).is_ok());
        assert!(matches!(write_batch(0, &[ped(0); 25]), Err(DecodeError::BatchTooLarge(_))));
    }

    #[test]
    fn bad_batch_refused_without_panic() {
        let batch = write_batch(1, &[ped(1), vehicle(2)]).unwrap();
        for n in 0..batch.len() {
            assert!(read_batch(&batch[..n]).is_err(), "tronqué à {n}");
        }
        let mut other = batch.clone();
        other[0] = 2;
        assert_eq!(read_batch(&other), Err(DecodeError::Version(2)));
        let mut too_many = batch.clone();
        too_many.push(0);
        assert_eq!(read_batch(&too_many), Err(DecodeError::Trailing(1)));
        let mut kind = batch.clone();
        kind[BATCH_HEADER_SIZE] = 9;
        assert_eq!(read_batch(&kind), Err(DecodeError::Kind(9)));
        let mut nan = batch.clone();
        nan[BATCH_HEADER_SIZE + 28..BATCH_HEADER_SIZE + 32].copy_from_slice(&f32::NAN.to_le_bytes());
        assert_eq!(read_batch(&nan), Err(DecodeError::Position));
        // Des octets au hasard : jamais de panique.
        let mut seed = 0x9e37_79b9u32;
        for _ in 0..2000 {
            let n = (seed % 300) as usize;
            let o: Vec<u8> = (0..n)
                .map(|_| {
                    seed ^= seed << 13;
                    seed ^= seed >> 17;
                    seed ^= seed << 5;
                    seed as u8
                })
                .collect();
            let _ = read_batch(&o);
            let _ = EntityMessage::from_bytes(&o);
        }
    }

    #[test]
    fn reverse_clips_finish_at_the_low_end_even_before_the_speed_is_measured() {
        let start = Clip { dict: 1, clip: 2, phase: 1.0, rate: -0.5, ..Clip::NONE };
        assert_eq!(start.phase_at(250), Some(1.0));
        assert_eq!(Clip { rate: 0.0, ..start }.phase_at(1000), Some(1.0), "en pause sur la première image");
        assert_eq!(Clip { phase: 0.03, ..start }.phase_at(0), None);
        assert_eq!(Clip { phase: 0.031, ..start }.phase_at(0), Some(0.031));
        let moving = Clip { speed: -0.25, ..start };
        assert_eq!(moving.phase_at(1000), Some(0.75));
        assert_eq!(moving.phase_at(3900), None);
        assert_eq!(Clip { flags: clip_flags::HOLD, ..moving }.phase_at(5000), Some(0.0));
        assert_eq!(Clip { flags: clip_flags::LOOP, ..moving }.phase_at(5000), Some(0.75));
        let forward = Clip { clip: 3, phase: 0.97, rate: 1.0, flags: clip_flags::LAYER, ..start };
        assert_eq!(ClipPair([moving, forward]).advanced(0), ClipPair::single(moving));
        for message in [
            EntityMessage::Clip { ped: NetId::NONE, clip: moving },
            EntityMessage::Clips { ped: NetId::NONE, time_ms: 1000, clips: ClipPair([moving, forward]) },
        ] {
            assert_eq!(EntityMessage::from_bytes(&message.to_bytes()), Ok(message));
        }
    }

    #[test]
    fn layered_clips_preserve_interruptions_and_reject_ambiguous_pairs() {
        let a = Clip { dict: 1, clip: 2, phase: 0.8, speed: 0.5, rate: 1.0, filter: 0, flags: clip_flags::LOOP };
        let b = Clip { clip: 3, phase: 0.6, flags: clip_flags::LAYER, ..a };
        let bytes = |clips| EntityMessage::Clips { ped: NetId::NONE, time_ms: u32::MAX, clips }.to_bytes();
        for (pair, len) in [(ClipPair::NONE, 15), (ClipPair::single(a), 40), (ClipPair::single(b), 40), (ClipPair([a, b]), 65)] {
            let mut wire = bytes(pair);
            assert_eq!(wire.len(), len);
            for n in 0..len {
                assert!(EntityMessage::from_bytes(&wire[..n]).is_err());
            }
            assert_eq!(EntityMessage::from_bytes(&wire), Ok(EntityMessage::Clips { ped: NetId::NONE, time_ms: u32::MAX, clips: pair }));
            wire.push(7);
            assert!(EntityMessage::from_bytes(&wire).is_err());
        }
        let mut wire = bytes(ClipPair::NONE);
        wire[14] = 4;
        assert_eq!(EntityMessage::from_bytes(&wire), Err(DecodeError::Clips));
        for wrong in [a, Clip { clip: 2, ..b }, Clip { phase: f32::NAN, ..b }, Clip { flags: 255, ..b }] {
            assert_eq!(EntityMessage::from_bytes(&bytes(ClipPair([a, wrong]))), Err(DecodeError::Clips));
        }
        let later = ClipPair([a, b]).advanced(1000);
        assert!((later.0[0].phase - 0.3).abs() < 0.001);
        assert_eq!(later.0[1], Clip::NONE);
        assert_eq!(ClipPair::single(b).first(), b);
    }

    #[test]
    fn entity_messages_round_trip() {
        let id = NetId { index: 42, generation: 3 };
        for m in [
            EntityMessage::Welcome { netid: id, epoch: 1 },
            EntityMessage::Create {
                netid: id,
                epoch: 2,
                kind: KIND_VEHICLE,
                model: 0xc39f_87f8_ecbd_a3fb,
                owner: 5,
                instance: 0,
                slot: NO_SLOT,
                pose: vehicle(42),
            },
            EntityMessage::Create {
                netid: id,
                epoch: 2,
                kind: KIND_PED,
                model: 1,
                owner: 0,
                instance: 9,
                slot: 17,
                pose: ped(42),
            },
            EntityMessage::Remove { netid: id },
            EntityMessage::Ownership { netid: id, epoch: 4, owner: 2, effective_tick: 999 },
            EntityMessage::Seat { ped: id, vehicle: NetId::NONE, seat: -3 },
            EntityMessage::PedModel { model: 0xc39f_87f8_ecbd_a3fb },
            EntityMessage::Drive { vehicle: NetId::NONE, model: 0xc39f_87f8_ecbd_a3fb, seat: -1, pose: vehicle(0) },
            EntityMessage::Drive { vehicle: id, model: 0, seat: 2, pose: vehicle(42) },
            EntityMessage::Driving { vehicle: id, epoch: 7 },
            EntityMessage::DriveNew { token: 123, model: 0xabcdef88, pose: VehiclePose::default() },
            EntityMessage::DrivingNew { token: 123, vehicle: id, epoch: 7 },
            EntityMessage::Look { ped: id, outfit: 0x1234_5678, weapon: 0 },
            EntityMessage::Clothes { ped: id, pieces: Pieces::from_slice(&[(0x11, 0x22), (0x33, 0x44)]) },
            EntityMessage::Clothes { ped: id, pieces: Pieces::default() },
            EntityMessage::Appearance { ped: id, part: 0, pieces: Pieces::from_slice(&[(0x11, BASE_STATE), (0x33, 0x44), (0x55, BASE_STATE), (0x66, 0)]) },
            EntityMessage::Appearance { ped: id, part: 2, pieces: Pieces::default() },
            EntityMessage::Opacity { entity: id, alpha: 0 },
            EntityMessage::Opacity { entity: id, alpha: 128 },
            EntityMessage::Moisture { ped: id, wet: 255, sweat: 0 },
            EntityMessage::Moisture { ped: id, wet: 30, sweat: 200 },
            EntityMessage::Held { ped: id, held: Held::default() },
            EntityMessage::Aboard { ped: id, vehicle: NetId { index: 8, generation: 3 } },
            EntityMessage::Weapon { ped: id, bone: 0xcd32_e889, build: WeaponBuild::default() },
            EntityMessage::Weapon { ped: id, bone: 0, build: WeaponBuild::new(0xb371_b958, &[0x9b08_3a9c, 0xd1b1_84c9]).lit(true) },
            EntityMessage::Speech { ped: id, voice: 0x2fe5_af54, line: 0x4f24_5dc9, take: 1 },
            EntityMessage::Blast { ped: id, kind: 3, power: 150, at: [-1.5, 2.25, 1e4] },
            EntityMessage::Glass { ped: id, at: [1.0, -2.5, 3.0], push: [0.0, 4.0, -0.5], profile: 2 },
            EntityMessage::Player { ped: id, player: 7 },
            EntityMessage::VehicleHit { vehicle: id, tyres: 0b100, windows: 1 },
            EntityMessage::Dropped { ped: id, key: 9, build: WeaponBuild::new(0xb371_b958, &[0x9b08_3a9c, 0xd1b1_84c9]), time_ms: 7, at: [1.5, -2.0, 3.0] },
            EntityMessage::Loose { ped: id, key: 0x1122_3344_5566_7788, model: 0x9e37_9010_eea1_e48c, from: [1.0, 2.0, -3.0], state: 2, time_ms: 0x0102_0304, at: [4.0, 5.0, 6.5], turn: [1, -2, 3] },
            EntityMessage::Flight { ped: id, model: 0x9e37_9010_eea1_e48c, time_ms: 0x0102_0304, at: [1.0, -2.0, 3.5], turn: [-3141, 0, 1570] },
            EntityMessage::Door { ped: id, door: 0x1122_3344_5566_7788, time_ms: 0x99aa_bbcc, ratio: -37 },
            EntityMessage::Hands { ped: id, hands: crate::Hands { time_ms: 0x0102_0304, angles: std::array::from_fn(|i| i as i8 - 60), grips: [None; 2] } },
            EntityMessage::Hands { ped: id, hands: crate::Hands { time_ms: 1, angles: [3; crate::HAND_ANGLES], grips: [None, Some(crate::Grip { right: true, at: [-120, 4, 900], turn: 0x8020_0803 })] } },
            EntityMessage::Hands { ped: id, hands: crate::Hands { time_ms: 2, angles: [0; crate::HAND_ANGLES], grips: [true, false].map(|right| Some(crate::Grip { right, at: [1, 2, 3], turn: 4 })) } },
            EntityMessage::Held { ped: id, held: Held::from_slice(&[HeldItem { model: 0x1122_3344_5566_7788, bone: 0xb35a_ba83, offset: [-12, 0, 350], turn: 0x89ab_cdef }, HeldItem::default()]) },
            EntityMessage::Hit { ped: id, from: NetId { index: 9, generation: 2 }, damage: 35, weapon: 0x6370_1876 },
            EntityMessage::Act { ped: id, act: acts::RELOAD },
            EntityMessage::Spawn { token: 7, kind: KIND_VEHICLE, model: 0xab82_b7e1_69e2_278e, pose: Pose::Vehicle(VehiclePose::default()) },
            EntityMessage::Spawn { token: 8, kind: KIND_PED, model: 3, pose: Pose::Ped(PedPose::default()) },
            EntityMessage::SpawnScripted { token: 9, kind: KIND_VEHICLE, resource: 0x89ab_cdef, model: 0xab82_b7e1_69e2_278e, pose: Pose::Vehicle(VehiclePose::default()) },
            EntityMessage::SpawnScripted { token: u32::MAX, kind: KIND_PED, resource: 1, model: 3, pose: Pose::Ped(PedPose::default()) },
            EntityMessage::SpawnRefused { token: 9, reason: refusals::FULL },
            EntityMessage::Spawned { token: 7, netid: id, epoch: 1 },
            EntityMessage::Despawn { netid: id },
            EntityMessage::Control { netid: id },
            EntityMessage::Push { vehicle: id },
            EntityMessage::Scripted { netid: id, resource: 0x89ab_cdef },
            EntityMessage::Owner { netid: id, owner: 12 },
            EntityMessage::Style { ped: id, motion: 0x89ab_cdef, pace: 150 },
            EntityMessage::Frozen { entity: id, on: true },
            EntityMessage::Frozen { entity: id, on: false },
            EntityMessage::ObjectAt { netid: id, alpha: 7, position: [-6170.5, 4754.25, 5.5], rotation: [-1, 300, i16::MIN] },
            EntityMessage::ObjectOn { netid: id, alpha: 255, on: Attachment { to: NetId { index: 9, generation: 2 }, bone: 0xb35a_ba83, offset: [-12, 0, 350], turn: 0x89ab_cdef } },
            EntityMessage::Source { ped: id, provider: NetId { index: 9, generation: 2 } },
            EntityMessage::Source { ped: id, provider: NetId::NONE },
            EntityMessage::Release { netid: id },
            EntityMessage::Aim { ped: id, point: [-6170.5, 4754.25, 5.5] },
            EntityMessage::Strike { ped: id, target: NetId { index: 9, generation: 2 }, key: 0xf674_f890 },
            EntityMessage::Strike { ped: id, target: NetId::NONE, key: 1 },
            EntityMessage::Board { ped: id, vehicle: NetId { index: 9, generation: 2 }, seat: -1, take: false },
            EntityMessage::Board { ped: NetId::NONE, vehicle: id, seat: 2, take: true },
            EntityMessage::Evict { ped: id, vehicle: NetId { index: 9, generation: 2 }, seat: -1, by: NetId { index: 4, generation: 7 } },
            EntityMessage::Rules { flags: rules::CARJACK },
            EntityMessage::Rules { flags: 0 },
            EntityMessage::VehicleLook { vehicle: id, look: VehicleLook { seed: 0x7ffe, dirt: 51, parts: 0xd3be_5f0c, recipe: VehicleLook::EMPTY_RECIPE } },
            EntityMessage::VehicleParts { vehicle: id, parts: PartChanges::NONE },
            EntityMessage::VehicleParts { vehicle: id, parts: PartChanges::new(&[0x630a_f3e6, 2, 3], &[4]) },
            EntityMessage::VehicleWear { vehicle: id, wear: VehicleWear { doors: [0, 200, DOOR_GONE, 4, 5, 6], tyres: 7, windows: 8, hull: 9, engine: 10 } },
            EntityMessage::Clip { ped: id, clip: Clip { dict: 0x0295_7f12, clip: 0x44e2_1c90, phase: 0.25, speed: 0.2, rate: 1.0, filter: 0x35b1_d869, flags: clip_flags::LOOP } },
            EntityMessage::Clip { ped: NetId::NONE, clip: Clip::NONE },
            EntityMessage::Body { ped: id, body: crate::body::Body { time_ms: 9, frame: crate::Frame::Vehicle, root: [1, -2, 3], turns: std::array::from_fn(|i| i as u32 * 77), grip: Some(crate::body::Grip { right: false, at: [-7, 8, 9], turn: 10 }) } },
            EntityMessage::VehicleLook { vehicle: id, look: VehicleLook { seed: 1, dirt: 255, parts: 2, recipe: std::array::from_fn(|i| 0x100 + i as u32) } },
        ] {
            let o = m.to_bytes();
            assert_eq!(EntityMessage::from_bytes(&o), Ok(m), "{m:?}");
            assert!(m.in_world(), "{m:?}");
            assert!(EntityMessage::from_bytes(&o[..o.len() - 1]).is_err());
            let mut long = o.clone();
            long.push(0);
            assert!(EntityMessage::from_bytes(&long).is_err());
        }
    }

    #[test]
    fn a_place_out_of_the_world_is_seen_in_every_message_that_has_one() {
        let (id, me) = (NetId { index: 3, generation: 1 }, NetId::NONE);
        let ped = |position| Pose::Ped(PedPose { position, ..PedPose::default() });
        let car = |position| VehiclePose { position, ..VehiclePose::default() };
        let all = |at: [f32; 3]| [
            EntityMessage::Create { netid: id, epoch: 1, kind: KIND_PED, model: 1, owner: 0, instance: 0, slot: NO_SLOT, pose: ped(at) },
            EntityMessage::Drive { vehicle: me, model: 1, seat: -1, pose: Pose::Vehicle(car(at)) },
            EntityMessage::DriveNew { token: 1, model: 1, pose: car(at) },
            EntityMessage::Parked { vehicle: id, epoch: 1, tick: 1, flags: 0, position: at, rotation: [0; 3] },
            EntityMessage::Blast { ped: me, kind: 0, power: 1, at },
            EntityMessage::Glass { ped: me, at, push: [0.0; 3], profile: 0 },
            EntityMessage::Glass { ped: me, at: [0.0; 3], push: at, profile: 0 },
            EntityMessage::Flight { ped: me, model: 9, time_ms: 1, at, turn: [0; 3] },
            EntityMessage::Loose { ped: me, key: 1, model: 9, from: at, state: 0, time_ms: 1, at: [0.0; 3], turn: [0; 3] },
            EntityMessage::Loose { ped: me, key: 1, model: 9, from: [0.0; 3], state: 0, time_ms: 1, at, turn: [0; 3] },
            EntityMessage::Dropped { ped: me, key: 1, build: WeaponBuild::new(7, &[]), time_ms: 1, at },
            EntityMessage::Spawn { token: 1, kind: KIND_PED, model: 1, pose: ped(at) },
            EntityMessage::SpawnScripted { token: 1, kind: KIND_PED, resource: 1, model: 1, pose: ped(at) },
            EntityMessage::ObjectAt { netid: id, alpha: 255, position: at, rotation: [0; 3] },
            EntityMessage::Aim { ped: me, point: at },
        ];
        for at in [[0.0; 3], [-WORLD_M, WORLD_M, WORLD_M], [0.0, 0.0, -WORLD_M]] {
            assert!(all(at).iter().all(EntityMessage::in_world), "{at:?}");
        }
        for at in [[0.0, 0.0, f32::MAX], [f32::MIN, 0.0, 0.0], [0.0, WORLD_M + 1.0, 0.0], [0.0, 0.0, f32::NAN], [f32::INFINITY, 0.0, 0.0]] {
            for m in all(at) {
                assert!(!m.in_world(), "{m:?}");
            }
        }
    }

    /// Sans l'intention de prendre, `Board` garde son type d'avant : un lecteur d'avant le lit toujours.
    #[test]
    fn a_board_keeps_its_old_type_unless_it_takes_a_seat() {
        let id = NetId { index: 3, generation: 1 };
        let plain = EntityMessage::Board { ped: id, vehicle: id, seat: 0, take: false }.to_bytes();
        let take = EntityMessage::Board { ped: id, vehicle: id, seat: 0, take: true }.to_bytes();
        assert_eq!((plain[1], take[1]), (BOARD, BOARD_TAKE));
        assert_eq!(plain[2..], take[2..], "le même contenu");
        const { assert!(READS_RIDE > READS_HEIR) };
    }

    #[test]
    fn a_phone_mode_is_an_act() {
        assert_eq!(acts::phone_mode(acts::phone(Some(0))), Some(Some(0)));
        assert_eq!(acts::phone_mode(acts::phone(Some(31))), Some(Some(31)));
        assert_eq!(acts::phone_mode(acts::phone(None)), Some(None));
        assert_eq!(acts::phone_mode(acts::RELOAD), None);
    }

    /// L'échelle et le parachute prennent des valeurs libres : ni le téléphone ni la recharge ne les lisent, et l'inverse.
    #[test]
    fn ladder_and_parachute_are_acts_of_their_own() {
        for state in 0..=3 {
            let act = acts::parachute(Some(state));
            assert_eq!(acts::parachute_state(act), Some(Some(state)));
            assert_eq!(acts::phone_mode(act), None);
            assert_ne!(act, acts::RELOAD);
            assert_ne!(act, acts::LADDER);
        }
        assert_eq!(acts::parachute(Some(9)), acts::parachute(Some(3)), "un état inconnu reste dans sa plage");
        assert_eq!(acts::parachute_state(acts::parachute(None)), Some(None));
        for other in [acts::RELOAD, acts::LADDER, acts::LADDER_OFF, acts::POSTED, acts::POSTED_OFF, acts::phone(Some(0)), acts::phone(None)] {
            assert_eq!(acts::parachute_state(other), None);
        }
        assert_eq!(acts::phone_mode(acts::LADDER), None);
        assert_eq!(acts::phone_mode(acts::LADDER_OFF), None);
        assert_eq!((acts::phone_mode(acts::POSTED), acts::phone_mode(acts::POSTED_OFF)), (None, None));
        let m = EntityMessage::Act { ped: NetId { index: 4, generation: 1 }, act: acts::LADDER };
        assert_eq!(EntityMessage::from_bytes(&m.to_bytes()), Ok(m));
    }

    #[test]
    fn clothes_keep_at_most_max_pieces() {
        let many: Vec<(u32, u32)> = (0..30).map(|i| (i, i + 100)).collect();
        let p = Pieces::from_slice(&many);
        assert_eq!(p.as_slice().len(), MAX_PIECES);
        assert_eq!(p.as_slice()[MAX_PIECES - 1], (23, 123));
        let ped = NetId { index: 3, generation: 1 };
        let m = EntityMessage::Clothes { ped, pieces: p };
        assert_eq!(EntityMessage::from_bytes(&m.to_bytes()), Ok(m));
        let m = EntityMessage::Appearance { ped, part: 1, pieces: p };
        assert_eq!(EntityMessage::from_bytes(&m.to_bytes()), Ok(m));
        // Huit pièces à leur état ordinaire tiennent en 47 octets ; une part de trop, ou un état annoncé pour une pièce absente, sont refusés.
        let m = EntityMessage::Appearance { ped, part: 0, pieces: Pieces::from_slice(&[(7, BASE_STATE); 8]) };
        let mut o = m.to_bytes();
        assert_eq!((o.len(), EntityMessage::from_bytes(&o)), (47, Ok(m)));
        o[46] = 0x80;
        assert!(EntityMessage::from_bytes(&o).is_err());
        (o[46], o[10]) = (0, APPEARANCE_PARTS as u8);
        assert!(EntityMessage::from_bytes(&o).is_err());
    }

    #[test]
    fn conversions() {
        assert_eq!(heading_from_radians(0.0), 0);
        assert_eq!(heading_from_radians(std::f32::consts::TAU), 0);
        assert_eq!(heading_from_radians(-std::f32::consts::FRAC_PI_2), 49_152);
        assert!((heading_to_radians(heading_from_radians(2.0)) - 2.0).abs() < 0.0002);
        assert_eq!(cm_per_second(1000.0), 32_767);
        assert_eq!(cm_per_second(f32::NAN), 0);
        assert_eq!(angle_from_radians(std::f32::consts::PI), -32_768, "π et −π sont le même angle");
        assert_eq!(angle_from_radians(0.0), 0);
        assert!((angle_to_radians(angle_from_radians(0.785)) - 0.785).abs() < 0.0001);
        assert!((angle_to_radians(angle_from_radians(45.0)) - (45.0f32 - 7.0 * std::f32::consts::TAU)).abs() < 0.001);
        assert_eq!(angle_from_radians(f32::NAN), 0);
        assert_eq!(Gait::from_speed(0.1), Gait::Still);
        assert_eq!(Gait::from_speed(1.4), Gait::Walk);
        assert_eq!(Gait::from_speed(5.0), Gait::Run);
        assert_eq!(Gait::from_speed(7.5), Gait::Sprint);
    }

    #[test]
    fn part_changes_keep_their_two_lists_and_stop_at_the_most() {
        let p = PartChanges::new(&[1, 2], &[3]);
        assert_eq!((p.fitted(), p.bare(), p.is_none()), (&[1, 2][..], &[3][..], false));
        assert!(PartChanges::new(&[], &[]).is_none() && PartChanges::NONE.fitted().is_empty() && PartChanges::NONE.bare().is_empty());
        let many: Vec<u32> = (0..200).collect();
        let full = PartChanges::new(&many, &many);
        assert_eq!((full.fitted().len(), full.bare().len()), (MAX_PART_CHANGES, 0), "les pièces posées d'abord");
        let full = PartChanges::new(&many[..MAX_PART_CHANGES - 1], &many);
        assert_eq!(full.bare(), &[0]);
        let vehicle = NetId { index: 7, generation: 2 };
        let bytes = EntityMessage::VehicleParts { vehicle, parts: full }.to_bytes();
        assert_eq!(bytes.len(), 12 + 4 * MAX_PART_CHANGES);
        assert_eq!(EntityMessage::from_bytes(&bytes), Ok(EntityMessage::VehicleParts { vehicle, parts: full }));
        // Une liste plus longue que la place, ou coupée en route : refusée, jamais lue à moitié.
        let mut wrong = bytes.clone();
        wrong[11] = 2;
        assert!(EntityMessage::from_bytes(&wrong).is_err() && EntityMessage::from_bytes(&bytes[..bytes.len() - 1]).is_err() && EntityMessage::from_bytes(&bytes[..11]).is_err());
    }
}
