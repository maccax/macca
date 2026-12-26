//! La place qu'un joueur tient à l'entrée d'un serveur, du programme qui attend dans son lanceur à celui de son jeu : une petite mémoire réservée à l'utilisateur, sous un nom tiré
//! au sort. Rien sur le disque ni sur une ligne de commande, et elle disparaît avec celui qui attend.

use std::sync::atomic::Ordering::{Acquire, Relaxed, Release};
use std::sync::atomic::{AtomicU8, AtomicU32, fence};

use crate::memory::{self, Region, SEAT_PREFIX};

/// Le numéro du joueur et son jeton.
pub const BYTES: usize = 36;
/// Un compteur, puis la place : impair, elle est en train de s'écrire ; zéro, il n'y en a pas.
const SIZE: usize = 4 + BYTES;

/// Le côté de celui qui attend.
pub struct KeptSeat {
    region: Region,
    name: String,
}

fn parts(region: &Region) -> (&AtomicU32, &[AtomicU8; BYTES]) {
    // SAFETY: la région fait au moins `SIZE` octets, alignée sur une page, et vit autant que ces références ; les deux côtés n'y touchent que par ces atomiques.
    unsafe { (AtomicU32::from_ptr(region.base().cast()), &*region.base().add(4).cast()) }
}

impl KeptSeat {
    pub fn new(seat: &[u8; BYTES]) -> Result<KeptSeat, String> {
        let name = memory::random_name(SEAT_PREFIX)?;
        let kept = KeptSeat { region: Region::create(&name, SIZE)?, name };
        kept.write(seat);
        Ok(kept)
    }

    /// Le nom à donner au jeu.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Le jeton change à chaque reprise de la connexion : le jeu lit toujours le dernier.
    pub fn write(&self, seat: &[u8; BYTES]) {
        let (count, bytes) = parts(&self.region);
        let n = count.load(Relaxed) & !1;
        count.store(n | 1, Relaxed);
        fence(Release);
        bytes.iter().zip(seat).for_each(|(to, b)| to.store(*b, Relaxed));
        count.store(n + 2, Release);
    }
}

impl Drop for KeptSeat {
    fn drop(&mut self) {
        let (count, bytes) = parts(&self.region);
        count.store(0, Relaxed);
        fence(Release);
        bytes.iter().for_each(|b| b.store(0, Relaxed));
    }
}

/// Le côté du jeu : la place gardée sous ce nom, à effacer une fois prise. Une erreur : celui qui attendait est parti.
pub fn read(name: &str) -> Result<Vec<u8>, String> {
    if !memory::valid_name(SEAT_PREFIX, name) {
        return Err(format!("'{}' is not a slot name", name.escape_debug()));
    }
    let region = Region::open(name, SIZE)?;
    let (count, bytes) = parts(&region);
    for _ in 0..1000 {
        let before = count.load(Acquire);
        if before == 0 {
            return Err("the slot is not kept anymore".to_owned());
        }
        if before & 1 == 0 {
            let mut seat: Vec<u8> = bytes.iter().map(|b| b.load(Relaxed)).collect();
            fence(Acquire);
            if count.load(Relaxed) == before {
                return Ok(seat);
            }
            macca_resources::source::erase(&mut seat);
        }
        std::thread::yield_now();
    }
    Err("the slot never stops changing".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_reads_the_last_seat() {
        let kept = KeptSeat::new(&[1; BYTES]).unwrap();
        let name = kept.name().to_owned();
        assert_eq!(read(&name).unwrap(), [1; BYTES]);
        kept.write(&[2; BYTES]);
        assert_eq!(read(&name).unwrap(), [2; BYTES]);
        // Une autre place, un nom qui n'en est pas un.
        assert!(read(&memory::random_name(SEAT_PREFIX).unwrap()).is_err());
        assert!(read(&name.replace(SEAT_PREFIX, memory::PREFIX)).is_err() && read("").is_err());
        drop(kept);
        assert!(read(&name).is_err(), "celui qui attendait est parti");
    }

    /// La connexion se reprend pendant que le jeu lit : jamais une place faite de deux.
    #[test]
    fn a_seat_is_never_read_halfway() {
        let kept = KeptSeat::new(&[0; BYTES]).unwrap();
        let name = kept.name().to_owned();
        std::thread::scope(|s| {
            let writer = s.spawn(|| (0..200_000u32).for_each(|n| kept.write(&[n as u8; BYTES])));
            while !writer.is_finished() {
                if let Ok(seat) = read(&name) {
                    assert!(seat.iter().all(|b| *b == seat[0]), "{seat:?}");
                }
            }
        });
    }
}
