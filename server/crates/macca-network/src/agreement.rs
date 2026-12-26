//! L'entente (Macca 0.8.2) : à la connexion, chacun annonce les protocoles qu'il parle et ce qu'il sait faire de plus, et ils prennent ce qu'ils ont en commun.
//! Client et serveur se mettent donc à jour chacun de son côté.
//!
//! Elle se propose dans TLS (ALPN) : un programme d'avant ne la propose pas, et garde l'entrée d'avant, inchangée. La règle ensuite : **rien de neuf ne part vers qui
//! ne l'a pas annoncé**. Un ajout prend un bit de [`Announcement::features`] ; `newest` ne monte que si l'ancien langage ne suffit plus, et `oldest` le suit bien plus tard.
use crate::stream::{self, StreamReadError};
use macca_resources::frame;

/// Qui la choisit annonce, et lit les diffusions comprimées ([`crate::broadcast`]).
pub(crate) const ALPN: &[u8] = b"macca/1+announce";
/// Le bonjour ne change plus : ce que l'on parle vraiment est dans l'annonce.
pub(crate) const HELLO: u16 = 5;
/// Le genre de la trame d'annonce. Elle suit le bonjour, et vient avant toute réponse du serveur.
const KIND: u8 = 9;
/// La taille d'une annonce : une plus récente que nous peut en dire plus, que nous passons.
const MAX: usize = 1024;

/// Ce qu'un programme dit de lui.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Announcement {
    /// Le plus ancien protocole qu'il parle encore, et le plus récent.
    pub oldest: u16,
    pub newest: u16,
    /// Ce qu'il sait faire de plus, un bit chacun. Un bit inconnu de l'autre ne lui dit rien.
    pub features: u64,
}

/// Ce programme.
pub const OURS: Announcement = Announcement { oldest: crate::PROTOCOL, newest: crate::PROTOCOL, features: 0 };

impl Announcement {
    /// Un programme d'avant l'entente : un seul protocole, et rien de plus.
    pub(crate) const fn before(protocol: u16) -> Self {
        Announcement { oldest: protocol, newest: protocol, features: 0 }
    }

    pub(crate) fn frame(&self) -> Vec<u8> {
        let mut body = vec![KIND];
        body.extend_from_slice(&self.oldest.to_le_bytes());
        body.extend_from_slice(&self.newest.to_le_bytes());
        body.extend_from_slice(&self.features.to_le_bytes());
        stream::frame_bytes(&body)
    }

    fn read(body: &[u8]) -> Result<Self, String> {
        let [KIND, o0, o1, n0, n1, rest @ ..] = body else { return Err("unreadable announcement".to_owned()) };
        let (oldest, newest) = (u16::from_le_bytes([*o0, *o1]), u16::from_le_bytes([*n0, *n1]));
        let features = rest.first_chunk::<8>().map(|f| u64::from_le_bytes(*f)).ok_or("unreadable announcement")?;
        if oldest > newest {
            return Err("unreadable announcement".to_owned());
        }
        Ok(Announcement { oldest, newest, features })
    }

    /// Lit l'annonce de l'autre.
    pub(crate) async fn receive(from: &mut quinn::RecvStream) -> Result<Self, StreamReadError> {
        let mut body = Vec::new();
        stream::read(from, &mut body, MAX).await?;
        Self::read(&body).map_err(StreamReadError::Protocol)
    }
}

/// Ce que le joueur dit en premier : son bonjour, et son annonce derrière si le serveur la lit.
pub(crate) fn opening(announced: bool, mut hello: Vec<u8>, ours: &Announcement) -> Vec<u8> {
    if announced {
        hello.extend(ours.frame());
    }
    hello
}

/// Le protocole que les deux parlent, le plus récent ; sinon, le refus. Ses mots sont lus par le jeu et le lanceur, qui disent au joueur lequel est en avance :
/// les serveurs en service les gardent, ne plus les changer.
pub(crate) fn agree(server: &Announcement, player: &Announcement) -> Result<u16, String> {
    let common = server.newest.min(player.newest);
    if common >= server.oldest.max(player.oldest) {
        return Ok(common);
    }
    // Les deux bords qui ne se touchent pas : le plus haut du retardataire, le plus bas de celui qui est en avance.
    let (ours, theirs) = if server.newest < player.oldest { (server.newest, player.oldest) } else { (server.oldest, player.newest) };
    Err(refusal(ours, frame::VERSION, theirs, frame::VERSION))
}

pub(crate) fn refusal(server: u16, frames: u8, player: u16, player_frames: u8) -> String {
    format!("version mismatch: the server speaks protocol {server} with frames v{frames}, the player protocol {player} with frames v{player_frames}")
}

/// Ce que l'on propose dans TLS, du plus récent au plus ancien. `_side` : `client` ou `server`.
pub(crate) fn protocols(side: &str) -> Vec<Vec<u8>> {
    let before = crate::broadcast::protocols(side);
    #[cfg(debug_assertions)]
    if before.len() == 1 {
        return before;
    }
    [vec![ALPN.to_vec()], before].concat()
}

/// Ce que TLS a choisi pour cette connexion.
pub(crate) fn chosen(connection: &quinn::Connection) -> Option<Vec<u8>> {
    connection.handshake_data()?.downcast::<quinn::crypto::rustls::HandshakeData>().ok()?.protocol
}

/// Les deux bouts annoncent.
pub(crate) fn negotiated(connection: &quinn::Connection) -> bool {
    chosen(connection).as_deref() == Some(ALPN)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn speaks(oldest: u16, newest: u16) -> Announcement {
        Announcement { oldest, newest, features: 0 }
    }

    #[test]
    fn they_take_the_newest_they_share() {
        for (server, player, common) in [((5, 5), (5, 5), 5), ((5, 5), (5, 9), 5), ((5, 9), (5, 5), 5), ((5, 8), (6, 9), 8), ((7, 9), (5, 7), 7)] {
            assert_eq!(agree(&speaks(server.0, server.1), &speaks(player.0, player.1)), Ok(common), "{server:?} {player:?}");
        }
    }

    #[test]
    fn nothing_in_common_says_who_is_ahead() {
        assert_eq!(agree(&speaks(5, 6), &speaks(8, 9)), Err(refusal(6, 1, 8, 1)));
        assert_eq!(agree(&speaks(8, 9), &speaks(5, 6)), Err(refusal(8, 1, 6, 1)));
    }

    #[test]
    fn a_later_announcement_may_say_more() {
        let ours = Announcement { oldest: 5, newest: 7, features: 1 << 40 | 3 };
        let mut body = ours.frame()[stream::HEADER..].to_vec();
        assert_eq!(Announcement::read(&body), Ok(ours));
        body.extend_from_slice(b"ce que nous ne savons pas lire");
        assert_eq!(Announcement::read(&body), Ok(ours));
        for wrong in [&[][..], &[KIND], &[KIND, 5, 0, 5, 0], &[8, 5, 0, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0], &[KIND, 6, 0, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0]] {
            assert!(Announcement::read(wrong).is_err(), "{wrong:?}");
        }
    }
}
