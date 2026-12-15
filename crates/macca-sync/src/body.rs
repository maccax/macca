//! Les lots de la version 4 : la pose du corps des joueurs proches, d'un joueur au serveur et du serveur aux autres, par la voie
//! rapide. Perdue, la suivante la remplace. Seul un programme qui annonce la lire ([`BatchHeader::reads`]) en reçoit.

use crate::format::{BATCH_HEADER_SIZE, BATCH_MAX, BatchHeader, DecodeError, NetId};

/// La version des lots de corps.
pub const VERSION_BODY: u8 = 4;
/// Les os transmis : le tronc, la tête, les bras, les jambes (leurs clés : `puppets::skeleton` du pont).
pub const BODY_BONES: usize = 28;
/// Un corps dans un lot : son NetId (8), l'heure (4), d'où il est vu et dans quelle main est son arme (1), la racine (12), les rotations
/// (4 chacune), l'arme (10, à zéro sans elle).
pub const BODY_SIZE: usize = 35 + 4 * BODY_BONES;
/// Sur l'octet qui dit d'où il est vu : il a une arme en main ; elle est vue de la droite.
const ARMED: u8 = 0x40;
const ARMED_RIGHT: u8 = 0x80;

/// D'où la racine d'un corps est vue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Frame {
    /// Du personnage : assis dans un véhicule, qui a sa propre place chez chacun.
    Ped = 0,
    #[default]
    World = 1,
    /// Du véhicule sur lequel il est debout (`EntityMessage::Aboard`).
    Vehicle = 2,
}

/// La pose d'un corps : l'heure commune de sa capture (ses 32 bits bas, en ms), la place de la racine en mm, et la rotation de chaque os
/// vue de celui qui le porte ([`pack_turn`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Body {
    pub time_ms: u32,
    pub frame: Frame,
    pub root: [i32; 3],
    pub turns: [u32; BODY_BONES],
    /// L'arme qu'il tient : elle bouge entre ses deux mains à chaque image, et se montre avec elles.
    pub grip: Option<Grip>,
}

/// Une rotation (quaternion x, y, z, w) sur 32 bits : le rang de sa plus grande part, qui ne voyage pas, puis les trois autres sur 10
/// bits. Erreur : 0,28° au plus.
pub fn pack_turn(q: [f32; 4]) -> u32 {
    let mut biggest = 0;
    for i in 1..4 {
        if q[i].abs() > q[biggest].abs() {
            biggest = i;
        }
    }
    let sign = if q[biggest] < 0.0 { -1.0 } else { 1.0 };
    let mut out = biggest as u32;
    for (k, i) in (0..4).filter(|&i| i != biggest).enumerate() {
        let v = (q[i] * sign * std::f32::consts::SQRT_2 * 511.5 + 511.5).round().clamp(0.0, 1023.0) as u32;
        out |= v << (2 + 10 * k);
    }
    out
}

pub fn unpack_turn(v: u32) -> [f32; 4] {
    let biggest = (v & 3) as usize;
    let mut q = [0.0f32; 4];
    for (k, i) in (0..4).filter(|&i| i != biggest).enumerate() {
        q[i] = ((v >> (2 + 10 * k) & 1023) as f32 - 511.5) / (511.5 * std::f32::consts::SQRT_2);
    }
    q[biggest] = (1.0 - q.iter().map(|v| v * v).sum::<f32>()).max(0.0).sqrt();
    q
}

impl Body {
    /// Les octets qui suivent son NetId.
    pub fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.time_ms.to_le_bytes());
        out.push(self.frame as u8 | self.grip.map_or(0, |g| ARMED | if g.right { ARMED_RIGHT } else { 0 }));
        out.extend(self.root.iter().flat_map(|v| v.to_le_bytes()));
        out.extend(self.turns.iter().flat_map(|v| v.to_le_bytes()));
        let (at, turn) = self.grip.map_or(([0; 3], 0), |g| (g.at, g.turn));
        out.extend(at.iter().flat_map(|v| v.to_le_bytes()));
        out.extend(turn.to_le_bytes());
    }

    /// Relit ce que [`Body::write`] a écrit ; `None` : trop court.
    pub fn read(bytes: &[u8]) -> Option<Body> {
        let c = bytes.get(..BODY_SIZE - 8)?;
        let word = |i: usize| u32::from_le_bytes([c[i], c[i + 1], c[i + 2], c[i + 3]]);
        Some(Body {
            time_ms: word(0),
            frame: match c[4] & !(ARMED | ARMED_RIGHT) {
                0 => Frame::Ped,
                2 => Frame::Vehicle,
                _ => Frame::World,
            },
            root: std::array::from_fn(|k| word(5 + 4 * k) as i32),
            turns: std::array::from_fn(|k| word(17 + 4 * k)),
            grip: (c[4] & ARMED != 0).then(|| {
                let at = 17 + 4 * BODY_BONES;
                Grip { right: c[4] & ARMED_RIGHT != 0, at: std::array::from_fn(|k| i16::from_le_bytes([c[at + 2 * k], c[at + 2 * k + 1]])), turn: word(at + 6) }
            }),
        })
    }
}

/// Les angles des deux mains, la gauche puis la droite : le pouce 5, chaque autre doigt 8 (`puppets::hands` du pont).
pub const HAND_ANGLES: usize = 74;

/// Une arme dans une main : sa place (mm) et sa rotation ([`pack_turn`]), vues de la main qui en est la plus proche.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grip {
    pub right: bool,
    pub at: [i16; 3],
    pub turn: u32,
}

/// Les doigts d'un joueur : l'heure commune (ses 32 bits bas, en ms), et leurs angles par pas de 1,5° ; où est le second fusil que porte sa
/// main gauche. La première prise reste vide : son arme voyage avec son corps ([`Body::grip`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hands {
    pub time_ms: u32,
    pub angles: [i8; HAND_ANGLES],
    pub grips: [Option<Grip>; 2],
}

/// Un lot de corps ; au plus ce que tient un datagramme de `max` octets, le reste écarté.
pub fn write_bodies<'a>(tick: u32, bodies: impl Iterator<Item = (NetId, &'a Body)>, max: usize, out: &mut Vec<u8>) -> usize {
    out.clear();
    out.extend_from_slice(&crate::compact::batch_header(VERSION_BODY, 0, tick));
    let mut count = 0;
    for (netid, body) in bodies {
        if out.len() + BODY_SIZE > max.min(BATCH_MAX) {
            break;
        }
        out.extend_from_slice(&netid.index.to_le_bytes());
        out.extend_from_slice(&netid.generation.to_le_bytes());
        body.write(out);
        count += 1;
    }
    out[1] = count as u8;
    count
}

/// Un lot de corps (sa version déjà vue) ; refuse un lot tronqué ou des octets en trop.
pub fn read_bodies(batch: &[u8]) -> Result<(BatchHeader, Vec<(NetId, Body)>), DecodeError> {
    if batch.len() > BATCH_MAX {
        return Err(DecodeError::BatchTooLarge(batch.len()));
    }
    let head = batch.get(..BATCH_HEADER_SIZE).ok_or(DecodeError::Truncated)?;
    if head[0] != VERSION_BODY {
        return Err(DecodeError::Version(head[0]));
    }
    let header = BatchHeader::from_bytes(head);
    let rest = &batch[BATCH_HEADER_SIZE..];
    let size = usize::from(header.count) * BODY_SIZE;
    if rest.len() < size {
        return Err(DecodeError::Truncated);
    }
    if rest.len() > size {
        return Err(DecodeError::Trailing(rest.len() - size));
    }
    let word = |c: &[u8], i: usize| u32::from_le_bytes([c[i], c[i + 1], c[i + 2], c[i + 3]]);
    let bodies = rest
        .chunks_exact(BODY_SIZE)
        .filter_map(|c| Some((NetId { index: word(c, 0), generation: word(c, 4) }, Body::read(&c[8..])?)))
        .collect();
    Ok((header, bodies))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOME: Body = Body { time_ms: 0x0102_0304, frame: Frame::World, root: [-5, 0, 8_123_930], turns: [0x89ab_cdef; BODY_BONES], grip: None };

    #[test]
    fn a_turn_comes_back_within_a_third_of_a_degree() {
        let mut worst = 0.0f32;
        for n in 0..4000u32 {
            let f = |k: u32| ((n * 7919 + k * 104_729) % 2001) as f32 / 1000.0 - 1.0;
            let q = [f(1), f(2), f(3), f(4)];
            let size = q.iter().map(|v| v * v).sum::<f32>().sqrt();
            if size < 0.05 {
                continue;
            }
            let q = q.map(|v| v / size);
            let back = unpack_turn(pack_turn(q));
            let dot = (0..4).map(|i| q[i] * back[i]).sum::<f32>().abs().min(1.0);
            worst = worst.max(2.0 * dot.acos().to_degrees());
        }
        assert!(worst < 0.33, "{worst}°");
    }

    #[test]
    fn bodies_round_trip() {
        let a = NetId { index: 7, generation: 3 };
        let b = NetId { index: 9, generation: 1 };
        let other = Body { time_ms: 5, frame: Frame::Vehicle, grip: Some(Grip { right: true, at: [12, -340, 5], turn: 0x1234_5678 }), ..SOME };
        let mut batch = Vec::new();
        assert_eq!(write_bodies(77, [(a, &SOME), (b, &other)].into_iter(), BATCH_MAX, &mut batch), 2);
        assert_eq!(batch.len(), BATCH_HEADER_SIZE + 2 * BODY_SIZE);
        let (header, bodies) = read_bodies(&batch).unwrap();
        assert_eq!((header.version, header.count, header.reads, header.tick), (VERSION_BODY, 2, crate::format::READS, 77));
        assert_eq!(bodies, [(a, SOME), (b, other)]);
        assert_eq!(read_bodies(&batch[..batch.len() - 1]), Err(DecodeError::Truncated));
        batch.push(0);
        assert_eq!(read_bodies(&batch), Err(DecodeError::Trailing(1)));
        // Un programme d'avant refuse le lot entier, sans rien lire de faux.
        assert_eq!(crate::compact::read_any_batch(&batch), Err(DecodeError::Version(VERSION_BODY)));
    }

    #[test]
    fn a_batch_stops_at_the_datagram() {
        let many = [(NetId { index: 1, generation: 1 }, &SOME); 20];
        let mut batch = Vec::new();
        assert_eq!(write_bodies(0, many.into_iter(), BATCH_MAX, &mut batch), 8);
        assert!(batch.len() <= BATCH_MAX);
        assert_eq!(write_bodies(0, many.into_iter(), 310, &mut batch), 2);
    }
}
