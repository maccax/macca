//! Le vocal sur une machine à part : le secret partagé avec les serveurs de jeu (`voice_key`), le billet qu'un serveur signe pour chaque joueur, et ce qu'ils se disent. La machine des voix ne demande
//! jamais rien au serveur de jeu : un billet se vérifie seul.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use macca_voice::choose::Reaches;

use crate::voice_relay::{Fact, Place};

/// Ce que se disent les trois bouts, dans TLS : ni un joueur du jeu, ni un navigateur ne s'y trompe.
pub(crate) const ALPN: &[u8] = b"macca-voice/1";
/// Qui se présente à la machine des voix, le premier octet de son flux.
pub(crate) const GAME: u8 = 1;
pub(crate) const PLAYER: u8 = 2;
pub(crate) const WELCOME: u8 = 1;
/// Une présentation, au plus.
pub(crate) const HELLO_MAX: usize = 256;
/// Un serveur de jeu, le temps d'un lancement.
pub(crate) type GameId = [u8; 16];
pub(crate) const TICKET: usize = 60;
/// Un billet vaut un jour, et se renouvelle deux fois avant sa fin ; le départ du joueur l'annule aussitôt.
const TICKET_LIFE: Duration = Duration::from_secs(24 * 3600);
pub(crate) const TICKET_RENEWED: Duration = Duration::from_secs(8 * 3600);
const EXPORT_LABEL: &[u8] = b"EXPORTER-Macca-voice-link";

/// Le secret des deux machines, tiré de `voice_key`. Jamais envoyé : chacun prouve qu'il l'a.
#[derive(Clone)]
pub struct VoiceKey {
    link: [u8; 32],
    ticket: [u8; 32],
}

impl VoiceKey {
    /// Plus court, il se devinerait.
    pub const SHORTEST: usize = 16;

    pub fn from_text(text: &str) -> Option<VoiceKey> {
        let text = text.trim();
        (text.len() >= VoiceKey::SHORTEST).then(|| VoiceKey {
            link: blake3::derive_key("Macca voice link, 2026-12", text.as_bytes()),
            ticket: blake3::derive_key("Macca voice ticket, 2026-12", text.as_bytes()),
        })
    }

    /// La preuve de ce bout, liée à cette connexion : ailleurs, elle ne vaut rien.
    pub(crate) fn proof(&self, side: u8, binding: &[u8; 32]) -> blake3::Hash {
        blake3::Hasher::new_keyed(&self.link).update(&[side]).update(binding).finalize()
    }

    fn seal(&self, body: &[u8]) -> blake3::Hash {
        blake3::keyed_hash(&self.ticket, body)
    }

    pub(crate) fn ticket(&self, game: &GameId, player: u32) -> Vec<u8> {
        let mut t = Vec::with_capacity(TICKET);
        t.extend(game);
        t.extend(player.to_le_bytes());
        t.extend((now() + TICKET_LIFE.as_secs()).to_le_bytes());
        t.extend(self.seal(&t).as_bytes());
        t
    }

    /// De quel serveur et de quel joueur ; `None` : faux, abîmé ou trop vieux.
    pub(crate) fn admit(&self, ticket: &[u8]) -> Option<(GameId, u32)> {
        let ticket: &[u8; TICKET] = ticket.try_into().ok()?;
        let (body, seal) = ticket.split_at(TICKET - 32);
        // La comparaison de blake3 prend toujours le même temps.
        if self.seal(body) != blake3::Hash::from_bytes(seal.try_into().ok()?) || u64::from_le_bytes(body[20..28].try_into().ok()?) < now() {
            return None;
        }
        Some((body[..16].try_into().ok()?, u32::from_le_bytes(body[16..20].try_into().ok()?)))
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Ce qui lie une preuve à cette connexion.
pub(crate) fn binding(connection: &quinn::Connection) -> Option<[u8; 32]> {
    let mut out = [0; 32];
    connection.export_keying_material(&mut out, EXPORT_LABEL, &[]).ok()?;
    Some(out)
}

/// Où aller parler : la machine des voix, sa clé, et le billet de ce joueur (`macca_resources::voice::HOST_EVENT`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invite {
    pub address: String,
    pub host_key: [u8; 32],
    pub ticket: Vec<u8>,
}

/// Le plus long nom de machine, et son port.
const ADDRESS_MAX: usize = 253 + 6;

impl Invite {
    const VERSION: u8 = 1;

    pub fn to_bytes(&self) -> Vec<u8> {
        [&[Invite::VERSION][..], &self.host_key, &self.ticket, self.address.as_bytes()].concat()
    }

    pub fn read(bytes: &[u8]) -> Option<Invite> {
        let (&Invite::VERSION, rest) = bytes.split_first()? else { return None };
        let (host_key, rest) = rest.split_first_chunk::<32>()?;
        let (ticket, address) = rest.split_at_checked(TICKET)?;
        let address = std::str::from_utf8(address).ok().filter(|a| !a.is_empty() && a.len() <= ADDRESS_MAX)?;
        Some(Invite { address: address.to_owned(), host_key: *host_key, ticket: ticket.to_vec() })
    }
}

/// Du serveur de jeu à la machine des voix.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Said {
    Here(u32),
    Gone(u32),
    Fact(Fact),
    /// Tout a été redit : ceux qui n'y étaient pas sont partis, et cette liaison prend la suite de la précédente.
    Ready,
}

/// La plus longue ligne de [`Said`].
pub(crate) const SAID_MAX: usize = 13;

impl Said {
    pub(crate) fn to_bytes(&self) -> Vec<u8> {
        let line = |kind: u8, player: u32, rest: &[u8]| [&[kind][..], &player.to_le_bytes(), rest].concat();
        let maybe = |n: Option<u32>| n.map(|n| n.to_le_bytes().to_vec()).unwrap_or_default();
        match self {
            Said::Here(p) => line(1, *p, &[]),
            Said::Gone(p) | Said::Fact(Fact::Left { player: p }) => line(2, *p, &[]),
            Said::Ready => vec![9],
            Said::Fact(Fact::Radio { player, channel, may_talk }) => line(3, *player, &[&channel.to_le_bytes()[..], &[u8::from(*may_talk)]].concat()),
            Said::Fact(Fact::LeaveRadio { player, channel }) => line(4, *player, &channel.to_le_bytes()),
            Said::Fact(Fact::TalksOn { player, channel }) => line(5, *player, &maybe(*channel)),
            Said::Fact(Fact::Call { player, call }) => line(6, *player, &maybe(*call)),
            Said::Fact(Fact::Mute { player, muted }) => line(7, *player, &[u8::from(*muted)]),
            Said::Fact(Fact::Reaches(r)) => [&[8][..], &r.whisper_m.to_le_bytes(), &r.talk_m.to_le_bytes(), &r.shout_m.to_le_bytes()].concat(),
        }
    }

    pub(crate) fn read(bytes: &[u8]) -> Option<Said> {
        let (&kind, rest) = bytes.split_first()?;
        let number = |b: &[u8]| Some(u32::from_le_bytes(b.try_into().ok()?));
        if kind == 9 {
            return rest.is_empty().then_some(Said::Ready);
        }
        if kind == 8 {
            let metres = |i: usize| Some(f32::from_bits(number(rest.get(i * 4..i * 4 + 4)?)?)).filter(|m| (0.0..=1000.0).contains(m));
            return (rest.len() == 12).then_some(Said::Fact(Fact::Reaches(Reaches { whisper_m: metres(0)?, talk_m: metres(1)?, shout_m: metres(2)? })));
        }
        let (player, rest) = rest.split_at_checked(4)?;
        let player = number(player)?;
        let maybe = || if rest.is_empty() { Some(None) } else { number(rest).map(Some) };
        Some(match (kind, rest.len()) {
            (1, 0) => Said::Here(player),
            (2, 0) => Said::Gone(player),
            (3, 5) => Said::Fact(Fact::Radio { player, channel: number(&rest[..4])?, may_talk: rest[4] != 0 }),
            (4, 4) => Said::Fact(Fact::LeaveRadio { player, channel: number(rest)? }),
            (5, _) => Said::Fact(Fact::TalksOn { player, channel: maybe()? }),
            (6, _) => Said::Fact(Fact::Call { player, call: maybe()? }),
            (7, 1) => Said::Fact(Fact::Mute { player, muted: rest[0] != 0 }),
            _ => return None,
        })
    }
}

/// Un joueur dans un datagramme de places : son numéro, son instance, sa place ; une place qui n'est pas un nombre : il n'en a plus.
pub(crate) const PLACE: usize = 20;
/// Devant elles : le genre, et le numéro du relevé. Un relevé plus vieux que le dernier reçu ne compte pas.
pub(crate) const PLACES_HEAD: usize = 5;
pub(crate) const KIND_PLACES: u8 = 5;

pub(crate) fn put_place(out: &mut Vec<u8>, player: u32, at: Place) {
    let (at, instance) = at.unwrap_or(([f32::NAN; 3], 0));
    out.extend(player.to_le_bytes());
    out.extend(instance.to_le_bytes());
    at.iter().for_each(|c| out.extend(c.to_le_bytes()));
}

/// Le numéro du relevé, et ses places.
pub(crate) fn places(bytes: &[u8]) -> Option<(u32, impl Iterator<Item = (u32, Place)>)> {
    let word = |p: &[u8; PLACE], i: usize| u32::from_le_bytes([p[i], p[i + 1], p[i + 2], p[i + 3]]);
    let real = move |p: &[u8; PLACE], i: usize| f32::from_bits(word(p, i));
    let (&number, rest) = bytes.split_first_chunk::<4>()?;
    let one = move |p: &[u8; PLACE]| (word(p, 0), Some(([real(p, 8), real(p, 12), real(p, 16)], word(p, 4))).filter(|(at, _)| at.iter().all(|c| c.is_finite())));
    Some((u32::from_le_bytes(number), rest.as_chunks::<PLACE>().0.iter().map(one)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ticket_opens_only_its_own_door() {
        let key = VoiceKey::from_text("un secret assez long pour deux").unwrap();
        let ticket = key.ticket(&[7; 16], 42);
        assert_eq!(key.admit(&ticket), Some(([7; 16], 42)));
        for i in 0..TICKET {
            let mut other = ticket.clone();
            other[i] ^= 1;
            assert_eq!(key.admit(&other), None, "octet {i}");
        }
        assert_eq!(key.admit(&ticket[1..]), None);
        assert_eq!(VoiceKey::from_text("un autre secret, aussi long").unwrap().admit(&ticket), None);
        assert!(VoiceKey::from_text("  trop court   ").is_none());
        // Trop vieux, même signé.
        let mut old = ticket[..TICKET - 32].to_vec();
        old[20..28].copy_from_slice(&1u64.to_le_bytes());
        old.extend(key.seal(&old).as_bytes());
        assert_eq!(key.admit(&old), None);
    }

    #[test]
    fn everything_said_comes_back_the_same() {
        let r = Reaches { whisper_m: 2.0, talk_m: 9.0, shout_m: 40.0 };
        let facts = [
            Fact::Radio { player: 3, channel: 911, may_talk: true },
            Fact::LeaveRadio { player: 3, channel: 911 },
            Fact::TalksOn { player: 3, channel: Some(5) },
            Fact::TalksOn { player: 3, channel: None },
            Fact::Call { player: 4, call: Some(9) },
            Fact::Call { player: 4, call: None },
            Fact::Mute { player: 1, muted: true },
            Fact::Reaches(r),
        ];
        for said in [Said::Here(1), Said::Gone(2), Said::Ready].into_iter().chain(facts.map(Said::Fact)) {
            let bytes = said.to_bytes();
            assert!(bytes.len() <= SAID_MAX);
            assert_eq!(Said::read(&bytes), Some(said));
            assert_eq!(Said::read(&[&bytes[..], &[0, 0]].concat()), None, "deux octets de trop");
        }
        assert_eq!(Said::read(&Said::Fact(Fact::Reaches(Reaches { talk_m: f32::NAN, ..r })).to_bytes()), None);
        assert_eq!((Said::read(&[]), Said::read(&[1, 2]), Said::read(&[99, 0, 0, 0, 0])), (None, None, None));
        let mut all = 7u32.to_le_bytes().to_vec();
        put_place(&mut all, 8, Some(([1.0, -2.0, 3.0], 5)));
        put_place(&mut all, 9, None);
        put_place(&mut all, 10, Some(([f32::INFINITY, 0.0, 0.0], 0)));
        let (number, some) = places(&all).unwrap();
        assert_eq!((number, some.collect::<Vec<_>>()), (7, vec![(8, Some(([1.0, -2.0, 3.0], 5))), (9, None), (10, None)]));
        assert!(places(&all[..3]).is_none());
        let invite = Invite { address: "voix.exemple.fr:30122".to_owned(), host_key: [3; 32], ticket: vec![9; TICKET] };
        assert_eq!(Invite::read(&invite.to_bytes()), Some(invite));
        assert_eq!((Invite::read(&[1; 40]), Invite::read(&[])), (None, None));
        let long = |n: usize| Invite { address: "a".repeat(n), host_key: [3; 32], ticket: vec![9; TICKET] };
        assert!(Invite::read(&long(ADDRESS_MAX).to_bytes()).is_some() && Invite::read(&long(ADDRESS_MAX + 1).to_bytes()).is_none());
    }
}
