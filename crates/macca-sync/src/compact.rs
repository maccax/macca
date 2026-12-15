//! La version 2 des lots, du serveur vers les joueurs : la pose d'un personnage en 23 octets, complète à chaque envoi
//! (jamais une différence d'une pose précédente : une pose perdue ne laisse rien de faux). Le serveur la code une fois
//! par pose acceptée et la copie à chaque spectateur qui annonce la lire ([`BatchHeader::reads`]). Le joueur la remet en
//! pose complète avec ce qu'il sait déjà : l'identifiant et le mandat de son `Create`, le battement du lot. Les
//! véhicules gardent leur format de la version 1 ou, dès le niveau 13, un format court sans perte.

use crate::format::{
    BATCH_HEADER_SIZE, BATCH_MAX, BatchHeader, DecodeError, Gait, Header, KIND_PED, KIND_VEHICLE, NetId, OFFSET_MAX_US,
    PedPose, Pose, READS_COMPACT_VEHICLE, READS_SCALED_PED, VEHICLE_SIZE,
};

/// La version des lots compacts.
pub const VERSION_COMPACT: u8 = 2;
/// La pose compacte d'un personnage, en octets.
pub const COMPACT_PED_SIZE: usize = 23;
/// La pose courte d'un véhicule au niveau 13, en octets.
pub const COMPACT_VEHICLE_SIZE: usize = 50;
const COMPACT_VEHICLE: u8 = KIND_VEHICLE | 4;

/// Préfixe court si l'index tient sur 16 bits, la génération et le mandat sur 8 bits
/// chacun. Tous les octets retirés doivent être nuls, y compris les octets réservés.
#[inline]
pub fn compact_vehicle_prefix(pose: &[u8; VEHICLE_SIZE]) -> Option<[u8; 6]> {
    if pose[0] != KIND_VEHICLE
        || pose[6..8] != [0; 2]
        || pose[9..12] != [0; 3]
        || pose[13..16] != [0; 3]
        || pose[2..4] != [0; 2]
        || pose[26..28] != [0; 2]
        || pose[62..64] != [0; 2]
    {
        return None;
    }
    Some([COMPACT_VEHICLE, pose[1], pose[4], pose[5], pose[8], pose[12]])
}

/// Ajoute la pose avec le préfixe obtenu de [`compact_vehicle_prefix`] pour cette même pose.
#[inline]
pub fn write_compact_vehicle(out: &mut Vec<u8>, prefix: [u8; 6], pose: &[u8; VEHICLE_SIZE]) {
    out.extend_from_slice(&prefix);
    out.extend_from_slice(&pose[16..26]);
    out.extend_from_slice(&pose[28..62]);
}

/// Restaurer les octets nuls pour conserver exactement les contrôles de la version 1.
fn read_compact_vehicle(bytes: &[u8]) -> Result<Pose, DecodeError> {
    let short = bytes.get(..COMPACT_VEHICLE_SIZE).ok_or(DecodeError::Truncated)?;
    let mut full = [0; VEHICLE_SIZE];
    full[0] = KIND_VEHICLE;
    full[1] = short[1];
    full[4..6].copy_from_slice(&short[2..4]);
    full[8] = short[4];
    full[12] = short[5];
    full[16..26].copy_from_slice(&short[6..16]);
    full[28..62].copy_from_slice(&short[16..50]);
    Pose::read(&full).map(|(pose, _)| pose)
}

/// Les octets 7 à 9 portent l'heure de capture ; le reste dit l'état (voir [`same_state`]).
const TIME: std::ops::Range<usize> = 7..10;
/// La hauteur : 5 cm par pas, à partir de −500 m (jusqu'à 2 776 m).
const Z_STEP: f32 = 0.05;
const Z_FLOOR: f32 = -500.0;
/// x et y au centimètre sur 24 bits signés (± 83 km).
const XY_MAX: i32 = (1 << 23) - 1;
/// La vitesse : 10 cm/s par pas, sur 8 bits signés (± 12,7 m/s).
const SPEED_STEP: i16 = 10;
const MAX_EXPONENT: u8 = 5;
/// Le bit de la mort dans le premier octet.
const DEAD: u8 = 1 << 4;

/// Complément de la pose historique, calculé une fois à partir de la vitesse complète.
/// Les lecteurs de niveau 12 et plus partagent le même pas entre les trois axes.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, Eq, PartialEq)]
pub struct CompactSpeed {
    steps: [i8; 3],
    exponent: u8,
}

impl CompactSpeed {
    /// Le plus petit pas qui permet d'arrondir chaque composante dans l'intervalle ±127.
    #[inline]
    pub fn from_velocity(v: [i16; 3]) -> Self {
        // À 1 275 cm/s on arrondirait à 128. À l'exposant 5 le seuil atteint 40 800,
        // au-delà même de la valeur absolue de i16::MIN.
        const FIRST: u16 = 127 * SPEED_STEP as u16 + SPEED_STEP as u16 / 2;
        let [x, y, z] = v.map(i16::unsigned_abs);
        let peak = x.max(y).max(z);
        if peak < FIRST {
            // Le codage historique porte déjà ces trois valeurs.
            return Self::default();
        }
        let mut exponent = 1;
        while peak >= FIRST << exponent {
            exponent += 1;
        }
        let step = i32::from(SPEED_STEP) << exponent;
        let steps = v.map(|cm| {
            let value = i32::from(cm);
            (value.signum() * ((value.abs() + step / 2) / step)) as i8
        });
        Self { steps, exponent }
    }

    /// Applique l'échelle à la première pose compacte déjà écrite, sans toucher aux
    /// autres octets du lot. Le serveur ne le fait qu'après annonce de la capacité.
    #[inline]
    pub fn apply(self, encoded: &mut [u8]) {
        if self.exponent == 0 {
            return;
        }
        let Some(o) = encoded.get_mut(..COMPACT_PED_SIZE) else { return };
        if o[0] & 0x03 != KIND_PED {
            return;
        }
        o[0] = (o[0] & 0x1f) | self.exponent << 5;
        o[20..23].copy_from_slice(&self.steps.map(|v| v as u8));
    }
}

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
    /// En cm/s, au pas de 10 cm/s multiplié par l'échelle de la pose.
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

    /// Sans en-tête de lot, conserver la lecture historique sans échelle.
    pub fn read(bytes: &[u8]) -> Result<(CompactPed, usize), DecodeError> {
        Self::read_for(bytes, 0)
    }

    fn read_for(bytes: &[u8], reads: u8) -> Result<(CompactPed, usize), DecodeError> {
        let o = bytes.get(..COMPACT_PED_SIZE).ok_or(DecodeError::Truncated)?;
        let exponent = o[0] >> 5;
        if o[0] & 0x03 != KIND_PED
            || exponent > MAX_EXPONENT
            || (exponent != 0 && reads < READS_SCALED_PED)
        {
            return Err(DecodeError::Kind(o[0]));
        }
        let step = SPEED_STEP << exponent;
        let mut velocity = [0; 3];
        for (v, &b) in velocity.iter_mut().zip(&o[20..23]) {
            *v = i16::from(b as i8).checked_mul(step).ok_or(DecodeError::ScaledSpeed)?;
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
                velocity,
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
        // Le mandat le plus proche, comme le battement ci-dessous. Un lot retardé de 1 après 2
        // reste au mandat 1. À 128 d'écart, choisir l'ancien. Zéro est réservé aux mandats invalides.
        let delta = self.epoch_low.wrapping_sub(epoch_known as u8) as i8;
        let epoch = epoch_known.checked_add_signed(i32::from(delta)).unwrap_or(0);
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
    /// Une pose complète, y compris après lecture d'un véhicule court.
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
        let size = match first {
            COMPACT_VEHICLE if header.reads >= READS_COMPACT_VEHICLE => {
                entries.push(Entry::Full(read_compact_vehicle(rest)?));
                COMPACT_VEHICLE_SIZE
            }
            _ if first & 0x03 == KIND_PED => {
                let (p, size) = CompactPed::read_for(rest, header.reads)?;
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
    use crate::format::{PED_SIZE, VehiclePose, read_batch, write_batch};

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

    fn vehicle() -> VehiclePose {
        VehiclePose {
            header: Header {
                netid: NetId { index: 0xfe34, generation: 0xab },
                epoch: 0xcd,
                sequence: u32::MAX,
                tick: 0x8765_4321,
                offset_us: OFFSET_MAX_US,
            },
            flags: 0xf183,
            position: [-0.0, f32::from_bits(1), -f32::MAX],
            rotation: [i16::MIN, i16::MAX, -1],
            velocity: [-8_333, 8_333, 9],
            angular_velocity: [1, -2, i16::MIN],
            steering: i8::MIN,
            throttle: 254,
            brake: 255,
        }
    }

    fn vehicle_batch(full: &[u8; VEHICLE_SIZE]) -> Vec<u8> {
        let mut batch = batch_header(VERSION_COMPACT, 1, 400).to_vec();
        write_compact_vehicle(&mut batch, compact_vehicle_prefix(full).unwrap(), full);
        batch
    }

    #[test]
    fn compact_vehicle_preserves_the_complete_pose_bit_for_bit() {
        assert_eq!((READS_COMPACT_VEHICLE, COMPACT_VEHICLE_SIZE), (13, 50));
        let full = Pose::Vehicle(vehicle()).padded();
        let batch = vehicle_batch(&full);
        let short = &batch[BATCH_HEADER_SIZE..];
        assert_eq!(short.len(), COMPACT_VEHICLE_SIZE);
        assert_eq!(&short[..6], &[0x06, 0x83, 0x34, 0xfe, 0xab, 0xcd]);
        assert_eq!(&short[6..16], &full[16..26]);
        assert_eq!(&short[16..], &full[28..62]);
        let (_, entries) = read_any_batch(&batch).unwrap();
        let Entry::Full(pose) = entries[0] else { panic!("véhicule attendu") };
        assert_eq!(pose.padded(), full); // y compris le signe de zéro et le flottant sous-normal
        for i in 1..VEHICLE_SIZE {
            for bit in 0..8 {
                let mut changed = full;
                changed[i] ^= 1 << bit;
                if matches!(i, 2..=3 | 6..=7 | 9..=11 | 13..=15 | 26..=27 | 62..=63) {
                    assert_eq!(compact_vehicle_prefix(&changed), None);
                } else {
                    let result = read_any_batch(&vehicle_batch(&changed));
                    match Pose::read(&changed) {
                        Err(error) => assert_eq!(result.unwrap_err(), error),
                        Ok(_) => {
                            let Entry::Full(p) = result.unwrap().1[0] else { panic!("véhicule attendu") };
                            assert_eq!(p.padded(), changed, "octet {i}, bit {bit}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn compact_vehicle_falls_back_on_any_overflow_and_mixes_with_other_entries() {
        let mut v = vehicle();
        let mut batch = batch_header(VERSION_COMPACT, 5, 400).to_vec();
        let mut expected = Vec::new();
        v.header.netid = NetId { index: 65_535, generation: 255 };
        v.header.epoch = 255;
        for (index, generation, epoch) in [(65_536, 255, 255), (65_535, 256, 255), (65_535, 255, 256)] {
            let mut large = v;
            large.header.netid = NetId { index, generation };
            large.header.epoch = epoch;
            let pose = Pose::Vehicle(large);
            assert_eq!(compact_vehicle_prefix(&pose.padded()), None);
            pose.write(&mut batch);
            expected.push(Entry::Full(pose));
        }
        let pose = Pose::Vehicle(v);
        let full = pose.padded();
        write_compact_vehicle(&mut batch, compact_vehicle_prefix(&full).unwrap(), &full);
        expected.push(Entry::Full(pose));
        let p = ped(1, 1, 1, 399);
        assert_eq!(compact_vehicle_prefix(&Pose::Ped(p).padded()), None);
        let compact = CompactPed::from_pose(&p);
        compact.write(&mut batch);
        expected.push(Entry::CompactPed(compact));
        assert_eq!(read_any_batch(&batch).unwrap().1, expected);
        let zero = Pose::Vehicle(VehiclePose::default());
        assert_eq!(read_any_batch(&vehicle_batch(&zero.padded())).unwrap().1, [Entry::Full(zero)]);
    }

    #[test]
    fn compact_vehicle_requires_version_two_level_13_and_the_exact_marker() {
        let mut batch = vehicle_batch(&Pose::Vehicle(vehicle()).padded());
        for end in BATCH_HEADER_SIZE..batch.len() {
            assert_eq!(read_any_batch(&batch[..end]).unwrap_err(), DecodeError::Truncated);
        }
        batch.push(0);
        assert_eq!(read_any_batch(&batch).unwrap_err(), DecodeError::Trailing(1));
        batch.truncate(BATCH_HEADER_SIZE + COMPACT_VEHICLE_SIZE);
        batch[0] = crate::format::VERSION;
        assert_eq!(read_any_batch(&batch).unwrap_err(), DecodeError::Kind(0x06));
        batch[0] = VERSION_COMPACT;
        for reads in 0..13 {
            batch[2] = reads;
            assert_eq!(read_any_batch(&batch).unwrap_err(), DecodeError::Kind(0x06));
        }
        for reads in [13, u8::MAX] {
            batch[2] = reads;
            assert!(read_any_batch(&batch).is_ok());
        }
        for marker in [0x0a, 0x46, 0x86, 0xfe] {
            batch[BATCH_HEADER_SIZE] = marker;
            assert_eq!(read_any_batch(&batch).unwrap_err(), DecodeError::Kind(marker));
        }
    }

    #[test]
    fn compact_vehicle_rejects_invalid_dates_and_positions_just_like_the_full_form() {
        let full = Pose::Vehicle(vehicle()).padded();
        for offset in [OFFSET_MAX_US + 1, u16::MAX] {
            let mut invalid = full;
            invalid[24..26].copy_from_slice(&offset.to_le_bytes());
            assert_eq!(read_any_batch(&vehicle_batch(&invalid)).unwrap_err(), DecodeError::Offset(offset));
        }
        for start in [28, 32, 36] {
            for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
                let mut invalid = full;
                invalid[start..start + 4].copy_from_slice(&value.to_le_bytes());
                assert_eq!(read_any_batch(&vehicle_batch(&invalid)).unwrap_err(), DecodeError::Position);
            }
        }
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
    fn scaled_speed_selects_the_smallest_step_and_bounds_each_axis_across_the_i16_range() {
        assert_eq!(std::mem::size_of::<CompactSpeed>(), 4);
        let mut p = ped(5, 2, 1, 10);
        let mut out = Vec::with_capacity(COMPACT_PED_SIZE);
        for cm in i16::MIN..=i16::MAX {
            let peak = cm.unsigned_abs();
            p.velocity = [cm, -(cm / 3), cm / 7];
            p.velocity.rotate_left(usize::from(peak) % 3);
            let historical = CompactPed::from_pose(&p);
            out.clear();
            historical.write(&mut out);
            let before: [u8; COMPACT_PED_SIZE] = out.as_slice().try_into().unwrap();
            let speed = CompactSpeed::from_velocity(p.velocity);
            speed.apply(&mut out);
            let expected = [1_275, 2_550, 5_100, 10_200, 20_400].into_iter().filter(|&t| peak >= t).count() as u8;
            assert_eq!(out[0] >> 5, expected);
            assert_eq!(out[0] & 0x1f, before[0]);
            assert_eq!(&out[1..20], &before[1..20]);
            if expected == 0 {
                assert_eq!(speed, CompactSpeed::default());
                assert_eq!(out.as_slice(), &before[..]);
            }
            let (read, size) = CompactPed::read_for(&out, READS_SCALED_PED).unwrap();
            assert_eq!(size, COMPACT_PED_SIZE);
            assert_eq!(read, CompactPed { velocity: read.velocity, ..historical });
            let step = 10u16 << expected;
            for (raw, actual) in p.velocity.into_iter().zip(read.velocity) {
                assert!(raw.abs_diff(actual) <= step / 2);
                let nearest = (f32::from(raw) / f32::from(step)).round() as i16 * step as i16;
                assert_eq!(actual, nearest);
            }
        }
    }

    #[test]
    fn scaled_speed_requires_level_12_and_preserves_other_entries() {
        assert_eq!(READS_SCALED_PED, 12);
        let mut p = ped(5, 2, 1, 10);
        p.velocity = [8_333, -8_333, 259];
        p.gait = Gait::Dead;
        let first = CompactPed::from_pose(&p);
        let vehicle = Pose::Vehicle(crate::format::VehiclePose::default());
        let last = CompactPed::from_pose(&ped(2, 1, 2, 10));
        let mut legacy = batch_header(VERSION_COMPACT, 3, 10).to_vec();
        first.write(&mut legacy);
        vehicle.write(&mut legacy);
        last.write(&mut legacy);
        let mut batch = legacy.clone();
        let speed = CompactSpeed::from_velocity(p.velocity);
        let end = BATCH_HEADER_SIZE + COMPACT_PED_SIZE;
        speed.apply(&mut batch[BATCH_HEADER_SIZE..end - 1]);
        speed.apply(&mut batch[end..]);
        assert_eq!(batch, legacy);
        speed.apply(&mut batch[BATCH_HEADER_SIZE..]);
        assert_eq!(batch[BATCH_HEADER_SIZE], KIND_PED | DEAD | (3 << 5));
        assert_eq!(&batch[end..], &legacy[end..]);
        assert_eq!(first.velocity, [1_270, -1_270, 260]);
        assert!(CompactPed::read(&batch[BATCH_HEADER_SIZE..]).is_err());
        for level in [0, 2, 11] {
            legacy[2] = level;
            batch[2] = level;
            assert_eq!(read_any_batch(&legacy).unwrap().1[0], Entry::CompactPed(first));
            assert_eq!(read_any_batch(&batch).unwrap_err(), DecodeError::Kind(batch[BATCH_HEADER_SIZE]));
        }
        let fast = CompactPed { velocity: [8_320, -8_320, 240], ..first };
        for level in [12, u8::MAX] {
            batch[2] = level;
            let (_, entries) = read_any_batch(&batch).unwrap();
            assert_eq!(entries, vec![Entry::CompactPed(fast), Entry::Full(vehicle), Entry::CompactPed(last)]);
        }
    }

    #[test]
    fn scaled_speed_refuses_reserved_exponents_and_overflow_in_any_axis() {
        let mut batch = batch_header(VERSION_COMPACT, 1, 10).to_vec();
        CompactPed::from_pose(&ped(5, 2, 1, 10)).write(&mut batch);
        let start = BATCH_HEADER_SIZE;
        let kind = batch[start];
        batch[start] = kind | (5 << 5);
        batch[start + 20..].copy_from_slice(&[102, (-102i8) as u8, 0]);
        let (_, entries) = read_any_batch(&batch).unwrap();
        let Entry::CompactPed(read) = entries[0] else { panic!("personnage attendu") };
        assert_eq!(read.velocity, [32_640, -32_640, 0]);
        for axis in 0..3 {
            for bad in [i8::MIN, -103, 103, i8::MAX] {
                batch[start + 20..].fill(0);
                batch[start + 20 + axis] = bad as u8;
                assert_eq!(read_any_batch(&batch).unwrap_err(), DecodeError::ScaledSpeed);
            }
        }
        batch[start + 20..].fill(0);
        for level in [12, u8::MAX] {
            batch[2] = level;
            for reserved in [6, 7] {
                batch[start] = kind | (reserved << 5);
                assert_eq!(read_any_batch(&batch).unwrap_err(), DecodeError::Kind(batch[start]));
            }
        }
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
    fn a_late_epoch_is_not_the_next_turn_of_the_counter() {
        let expand = |known, sent| {
            let p = ped(5, 5, sent, 12);
            CompactPed::from_pose(&p).expand(p.header.netid, known, 13).header.epoch
        };
        assert_eq!(expand(2, 1), 1);
        assert_eq!(expand(256, 255), 255);
        assert_eq!(expand(255, 256), 256);
        assert_eq!(expand(256, 256), 256, "seul l'octet bas vaut zéro");
        assert_eq!(expand(256, 383), 383);
        assert_eq!(expand(256, 384), 128, "à égale distance, garder le plus ancien");
        assert_eq!(expand(1, 255), 0, "pas de mandat négatif");
        assert_eq!(expand(u32::MAX, 1), 0, "pas de retour silencieux au début");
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
