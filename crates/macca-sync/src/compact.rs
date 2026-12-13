//! La version 2 des lots, du serveur vers les joueurs : la pose d'un personnage en 23 octets, complète à chaque envoi
//! (jamais une différence d'une pose précédente : une pose perdue ne laisse rien de faux). Le serveur la code une fois
//! par pose acceptée et la copie à chaque spectateur qui annonce la lire ([`BatchHeader::reads`]). Le joueur la remet en
//! pose complète avec ce qu'il sait déjà : l'identifiant et le mandat de son `Create`, le battement du lot. Les
//! véhicules gardent leur format de la version 1 dans ces lots.

use crate::format::{
    BATCH_HEADER_SIZE, BATCH_MAX, BatchHeader, DecodeError, Gait, Header, KIND_PED, KIND_VEHICLE, NetId, OFFSET_MAX_US,
    PedPose, Pose, VEHICLE_SIZE,
};

/// La version des lots compacts.
pub const VERSION_COMPACT: u8 = 2;
/// La pose compacte d'un personnage, en octets.
pub const COMPACT_PED_SIZE: usize = 23;

/// Les octets 7 à 9 portent l'heure de capture ; le reste dit l'état (voir [`same_state`]).
const TIME: std::ops::Range<usize> = 7..10;
/// La hauteur : 5 cm par pas, à partir de −500 m (jusqu'à 2 776 m).
const Z_STEP: f32 = 0.05;
const Z_FLOOR: f32 = -500.0;
/// x et y au centimètre sur 24 bits signés (± 83 km).
const XY_MAX: i32 = (1 << 23) - 1;
/// La vitesse : 10 cm/s par pas, sur 8 bits signés (± 12,7 m/s).
const SPEED_STEP: i16 = 10;
/// Le bit de la mort dans le premier octet.
const DEAD: u8 = 1 << 4;

/// Une pose compacte lue, avant d'être remise en pose complète.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompactPed {
    /// L'index du NetId (24 bits) et les 8 bits bas de sa génération.
    pub index: u32,
    pub generation_low: u8,
    /// Les 8 bits bas du mandat.
    pub epoch_low: u8,
    /// Les 16 bits bas du battement de capture.
    pub tick_low: u16,
    /// Le décalage dans ce battement, au 255e de battement.
    pub offset_q: u8,
    pub flags: u8,
    pub gait: Gait,
    pub heading: u16,
    pub position: [f32; 3],
    /// En cm/s, au pas de 10 cm/s.
    pub velocity: [i16; 3],
}

impl CompactPed {
    /// Arrondie au centimètre (5 cm en hauteur), la vitesse à 10 cm/s et saturée à 12,7 m/s.
    pub fn from_pose(p: &PedPose) -> CompactPed {
        let quantized = |c: f32| (c * 100.0).round().clamp(-(XY_MAX as f32), XY_MAX as f32) as i32 as f32 / 100.0;
        let z = ((p.position[2] - Z_FLOOR) / Z_STEP).round().clamp(0.0, f32::from(u16::MAX));
        let offset_q = (u32::from(p.header.offset_us.min(OFFSET_MAX_US)) * 255 + u32::from(OFFSET_MAX_US) / 2)
            / u32::from(OFFSET_MAX_US);
        CompactPed {
            index: p.header.netid.index & 0x00FF_FFFF,
            generation_low: p.header.netid.generation as u8,
            epoch_low: p.header.epoch as u8,
            tick_low: p.header.tick as u16,
            offset_q: offset_q as u8,
            flags: p.flags,
            gait: p.gait,
            heading: p.heading,
            position: [quantized(p.position[0]), quantized(p.position[1]), z * Z_STEP + Z_FLOOR],
            velocity: p.velocity.map(|v| speed_step(v) as i16 * SPEED_STEP),
        }
    }

    /// Ajoute exactement [`COMPACT_PED_SIZE`] octets à `out`. L'allure tient sur 2 bits ; la mort est le bit 4.
    pub fn write(&self, out: &mut Vec<u8>) {
        let gait = if self.gait == Gait::Dead { DEAD } else { (self.gait as u8) << 2 };
        out.push(KIND_PED | gait);
        out.push(self.flags);
        out.extend_from_slice(&self.index.to_le_bytes()[..3]);
        out.extend_from_slice(&[self.generation_low, self.epoch_low]);
        out.extend_from_slice(&self.tick_low.to_le_bytes());
        out.push(self.offset_q);
        out.extend_from_slice(&self.heading.to_le_bytes());
        for c in &self.position[..2] {
            out.extend_from_slice(&((c * 100.0).round() as i32).to_le_bytes()[..3]);
        }
        let z = ((self.position[2] - Z_FLOOR) / Z_STEP).round().clamp(0.0, f32::from(u16::MAX)) as u16;
        out.extend_from_slice(&z.to_le_bytes());
        out.extend(self.velocity.map(|v| speed_step(v) as u8));
    }

    /// Lit une pose compacte au début de `bytes` ; rend la pose et sa taille.
    pub fn read(bytes: &[u8]) -> Result<(CompactPed, usize), DecodeError> {
        let o = bytes.get(..COMPACT_PED_SIZE).ok_or(DecodeError::Truncated)?;
        if o[0] & 0x03 != KIND_PED || o[0] >> 5 != 0 {
            return Err(DecodeError::Kind(o[0]));
        }
        let i24 =
            |i: usize| i32::from_le_bytes([o[i], o[i + 1], o[i + 2], if o[i + 2] & 0x80 != 0 { 0xFF } else { 0 }]);
        let z = u16::from_le_bytes([o[18], o[19]]);
        Ok((
            CompactPed {
                index: u32::from_le_bytes([o[2], o[3], o[4], 0]),
                generation_low: o[5],
                epoch_low: o[6],
                tick_low: u16::from_le_bytes([o[7], o[8]]),
                offset_q: o[9],
                flags: o[1],
                gait: if o[0] & DEAD != 0 { Gait::Dead } else { Gait::from_byte((o[0] >> 2) & 0x03)? },
                heading: u16::from_le_bytes([o[10], o[11]]),
                position: [i24(12) as f32 / 100.0, i24(15) as f32 / 100.0, f32::from(z) * Z_STEP + Z_FLOOR],
                velocity: [o[20], o[21], o[22]].map(|b| i16::from(b as i8) * SPEED_STEP),
            },
            COMPACT_PED_SIZE,
        ))
    }

    /// Celle de ce NetId (son index et les 8 bits bas de sa génération).
    pub fn is_of(&self, netid: NetId) -> bool {
        self.index == netid.index & 0x00FF_FFFF && self.generation_low == netid.generation as u8
    }

    /// La pose complète, avec le NetId et le mandat que le joueur connaît (`epoch_known`, celui de son `Create` ou
    /// de sa dernière pose) et le battement du lot. La séquence reste à 0 : le lecteur la donne, dans l'ordre des
    /// heures de capture (une séquence tirée du battement ferait le tour après 77 h de serveur).
    pub fn expand(&self, netid: NetId, epoch_known: u32, batch_tick: u32) -> PedPose {
        let mut epoch = (epoch_known & !0xFF) | u32::from(self.epoch_low);
        if epoch < epoch_known {
            epoch = epoch.wrapping_add(0x100);
        }
        // Le battement le plus proche de celui du lot qui a ces 16 bits bas.
        let tick = batch_tick.wrapping_add(i32::from(self.tick_low.wrapping_sub(batch_tick as u16) as i16) as u32);
        let offset_us = (u32::from(self.offset_q) * u32::from(OFFSET_MAX_US) + 127) / 255;
        PedPose {
            header: Header { netid, epoch, sequence: 0, tick, offset_us: offset_us as u16 },
            flags: self.flags,
            gait: self.gait,
            heading: self.heading,
            position: self.position,
            velocity: self.velocity,
        }
    }
}

/// La vitesse en pas de 10 cm/s, saturée.
fn speed_step(cm_s: i16) -> i8 {
    ((f32::from(cm_s) / f32::from(SPEED_STEP)).round()).clamp(-127.0, 127.0) as i8
}

/// Deux poses compactes codées disent-elles le même état (tout sauf l'heure de capture) ? Un joueur immobile envoie
/// la même à chaque image : le serveur ne la relaie alors qu'une fois par seconde.
pub fn same_state(a: &[u8; COMPACT_PED_SIZE], b: &[u8; COMPACT_PED_SIZE]) -> bool {
    a[..TIME.start] == b[..TIME.start] && a[TIME.end..] == b[TIME.end..]
}

/// Une entrée d'un lot lu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Entry {
    /// Une pose au format de la version 1 (tout, dans un lot de version 1 ; les véhicules, dans un lot compact).
    Full(Pose),
    CompactPed(CompactPed),
}

/// L'en-tête d'un lot de `count` entrées d'une version donnée.
pub fn batch_header(version: u8, count: u8, tick: u32) -> [u8; BATCH_HEADER_SIZE] {
    let t = tick.to_le_bytes();
    [version, count, crate::format::READS, 0, t[0], t[1], t[2], t[3]]
}

/// Lit un lot de version 1 ou 2 ; refuse une autre version, un lot tronqué ou des octets en trop.
pub fn read_any_batch(batch: &[u8]) -> Result<(BatchHeader, Vec<Entry>), DecodeError> {
    if batch.len() > BATCH_MAX {
        return Err(DecodeError::BatchTooLarge(batch.len()));
    }
    let e = batch.get(..BATCH_HEADER_SIZE).ok_or(DecodeError::Truncated)?;
    if e[0] == crate::format::VERSION {
        let (header, poses) = crate::format::read_batch(batch)?;
        return Ok((header, poses.into_iter().map(Entry::Full).collect()));
    }
    if e[0] != VERSION_COMPACT {
        return Err(DecodeError::Version(e[0]));
    }
    let header = BatchHeader::from_bytes(e);
    let mut entries = Vec::with_capacity(usize::from(header.count));
    let mut rest = &batch[BATCH_HEADER_SIZE..];
    for _ in 0..header.count {
        let first = *rest.first().ok_or(DecodeError::Truncated)?;
        let size = match first & 0x03 {
            KIND_PED => {
                let (p, size) = CompactPed::read(rest)?;
                entries.push(Entry::CompactPed(p));
                size
            }
            KIND_VEHICLE => {
                let (p, size) = Pose::read(rest.get(..VEHICLE_SIZE).ok_or(DecodeError::Truncated)?)?;
                entries.push(Entry::Full(p));
                size
            }
            _ => return Err(DecodeError::Kind(first)),
        };
        rest = &rest[size..];
    }
    if !rest.is_empty() {
        return Err(DecodeError::Trailing(rest.len()));
    }
    Ok((header, entries))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{PED_SIZE, read_batch, write_batch};

    fn ped(index: u32, generation: u32, epoch: u32, tick: u32) -> PedPose {
        PedPose {
            header: Header { netid: NetId { index, generation }, epoch, sequence: 9, tick, offset_us: 8_000 },
            flags: 0b101,
            gait: Gait::Run,
            heading: 40_000,
            position: [-6172.443, 4753.942, 4.89],
            velocity: [512, -250, -1],
        }
    }

    fn bytes(c: &CompactPed) -> [u8; COMPACT_PED_SIZE] {
        let mut out = Vec::new();
        c.write(&mut out);
        out.try_into().unwrap()
    }

    #[test]
    fn a_compact_pose_is_23_bytes_and_comes_back_within_its_steps() {
        let p = ped(70_000, 300, 7, 123_456);
        let c = CompactPed::from_pose(&p);
        assert_eq!(bytes(&c).len(), COMPACT_PED_SIZE);
        const { assert!(COMPACT_PED_SIZE * 2 < PED_SIZE) };
        let (read, size) = CompactPed::read(&bytes(&c)).unwrap();
        assert_eq!((read, size), (c, COMPACT_PED_SIZE));
        assert!(read.is_of(p.header.netid));
        assert!(!read.is_of(NetId { index: 70_000, generation: 301 }));
        let back = read.expand(p.header.netid, 7, 123_460);
        assert_eq!((back.header.netid, back.header.epoch, back.header.tick), (p.header.netid, 7, 123_456));
        assert!((i32::from(back.header.offset_us) - 8_000).abs() <= 40, "{}", back.header.offset_us);
        assert_eq!((back.flags, back.gait, back.heading), (p.flags, p.gait, p.heading));
        for i in 0..2 {
            assert!((back.position[i] - p.position[i]).abs() <= 0.005 + 1e-3, "{i}: {}", back.position[i]);
        }
        assert!((back.position[2] - p.position[2]).abs() <= 0.025 + 1e-3);
        assert_eq!(back.velocity, [510, -250, 0]);
    }

    #[test]
    fn death_goes_through_both_formats() {
        let mut p = ped(5, 2, 1, 10);
        p.gait = Gait::Dead;
        let c = CompactPed::from_pose(&p);
        assert_eq!(bytes(&c)[0], KIND_PED | DEAD);
        assert_eq!(CompactPed::read(&bytes(&c)).unwrap().0.gait, Gait::Dead);
        // Au format complet aussi (la valeur 4).
        assert_eq!(Gait::from_byte(Gait::Dead as u8).unwrap(), Gait::Dead);
        // Un bit au-delà reste refusé.
        let mut b = bytes(&c);
        b[0] |= 1 << 5;
        assert!(CompactPed::read(&b).is_err());
    }

    #[test]
    fn far_places_and_fast_speeds_are_held_within_range() {
        let mut p = ped(1, 1, 1, 1);
        p.position = [-80_000.0, 80_000.0, 3_000.0];
        p.velocity = [5_000, -5_000, -3_000];
        let back = CompactPed::read(&bytes(&CompactPed::from_pose(&p))).unwrap().0;
        assert_eq!(back.position[0], -80_000.0);
        assert_eq!(back.position[1], 80_000.0);
        assert!((back.position[2] - (65_535.0 * 0.05 - 500.0)).abs() < 0.01);
        assert_eq!(back.velocity, [1_270, -1_270, -1_270]);
        p.position[2] = -900.0;
        assert_eq!(CompactPed::read(&bytes(&CompactPed::from_pose(&p))).unwrap().0.position[2], -500.0);
    }

    #[test]
    fn the_tick_and_the_epoch_come_back_across_their_wraps() {
        // Battement 65 530 : ses 16 bits bas, relus dans un lot du battement 65 541 (passé le tour).
        let c = CompactPed::from_pose(&ped(5, 5, 255, 65_530));
        let back = c.expand(NetId { index: 5, generation: 5 }, 255, 65_541);
        assert_eq!(back.header.tick, 65_530);
        // Mandat 256 (8 bits bas : 0) connu à 255 : 256.
        let c = CompactPed::from_pose(&ped(5, 5, 256, 10));
        assert_eq!(c.expand(NetId { index: 5, generation: 5 }, 255, 12).header.epoch, 256);
        // Au-delà de 2³² battements (plus de 2 ans à 60 par seconde), toujours le plus proche du lot.
        let c = CompactPed::from_pose(&ped(5, 5, 1, 3));
        assert_eq!(c.expand(NetId { index: 5, generation: 5 }, 1, u32::MAX - 2).header.tick, 3);
    }

    #[test]
    fn the_same_state_ignores_the_capture_time_only() {
        let a = bytes(&CompactPed::from_pose(&ped(5, 5, 1, 100)));
        let b = bytes(&CompactPed::from_pose(&ped(5, 5, 1, 160)));
        assert_ne!(a, b);
        assert!(same_state(&a, &b));
        let mut moved = ped(5, 5, 1, 160);
        moved.position[0] += 0.02;
        assert!(!same_state(&a, &bytes(&CompactPed::from_pose(&moved))));
        let mut turned = ped(5, 5, 1, 160);
        turned.gait = Gait::Walk;
        assert!(!same_state(&a, &bytes(&CompactPed::from_pose(&turned))));
    }

    #[test]
    fn a_compact_batch_holds_peds_and_vehicles_and_old_readers_refuse_it() {
        let c = CompactPed::from_pose(&ped(5, 5, 1, 100));
        let vehicle = Pose::Vehicle(crate::format::VehiclePose::default());
        let mut batch = batch_header(VERSION_COMPACT, 2, 100).to_vec();
        c.write(&mut batch);
        vehicle.write(&mut batch);
        let (header, entries) = read_any_batch(&batch).unwrap();
        assert_eq!((header.version, header.count, header.tick, header.reads), (2, 2, 100, crate::format::READS));
        assert_eq!(entries, vec![Entry::CompactPed(c), Entry::Full(vehicle)]);
        // Un joueur d'avant (0.0.2) refuse ce lot : seul celui qui l'annonce le reçoit.
        assert_eq!(read_batch(&batch).unwrap_err(), DecodeError::Version(2));
        // Un lot de version 1 se lit toujours, et il annonce ce que son auteur lit.
        let v1 = write_batch(7, &[Pose::Ped(ped(5, 5, 1, 7))]).unwrap();
        let (header, entries) = read_any_batch(&v1).unwrap();
        assert_eq!((header.version, header.reads), (1, crate::format::READS));
        assert!(matches!(entries[..], [Entry::Full(Pose::Ped(_))]));
        // Tronqué, en trop, d'un genre inconnu : refusé sans panique.
        assert_eq!(read_any_batch(&batch[..batch.len() - 1]).unwrap_err(), DecodeError::Truncated);
        let mut extra = batch.clone();
        extra.push(0);
        assert_eq!(read_any_batch(&extra).unwrap_err(), DecodeError::Trailing(1));
        let mut odd = batch.clone();
        odd[BATCH_HEADER_SIZE] = 3;
        assert!(read_any_batch(&odd).is_err());
        assert_eq!(read_any_batch(&[9, 0, 0, 0, 0, 0, 0, 0]).unwrap_err(), DecodeError::Version(9));
    }
}
