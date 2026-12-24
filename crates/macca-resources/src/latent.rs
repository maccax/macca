//! Les envois étalés (`TriggerLatentClientEvent`, `TriggerLatentServerEvent`) : une grosse charge part par morceaux, à la vitesse demandée, et son événement se déclenche
//! quand tout est arrivé ; les autres événements passent entre les morceaux. Ici, les morceaux et leurs files ; ce qui les envoie et les remet est dans `engine/mod.rs`.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

/// Un morceau, dans les deux sens. Vide, du serveur au joueur : il sait les lire.
pub(crate) const EVENT: &str = "macca:latent";
/// Ce que le jeu dit en arrivant, parmi ses identifiants, comme sa langue : il sait les lire. Un programme d'avant la 0.6.2 ne le dit pas, et reçoit un événement ordinaire.
pub const READS: &str = "reads:latent";
/// En dessous, un événement ordinaire fait aussi bien.
pub(crate) const WHOLE: usize = 4 << 10;
/// Devant chaque morceau : le numéro de l'envoi, sa longueur entière, où le morceau commence.
const HEAD: usize = 12;
/// Un morceau dure ce temps à la vitesse de l'envoi, entre ces deux tailles.
const PIECE_US: u64 = 50_000;
const PIECE_MIN: usize = 512;
const PIECE_MAX: usize = 16 << 10;
/// Tant qu'il attend plus d'octets que ça vers un joueur, ses envois étalés laissent passer le reste.
const WAITING_MAX: usize = 16 << 10;
/// Reçus à la fois d'un même bout. Sans rien de neuf depuis ce temps, un envoi est oublié : l'autre côté est parti, ou un morceau s'est perdu.
const AT_ONCE: usize = 16;
const STALLED_US: u64 = 60_000_000;

/// Sa déclaration, à passer de la connexion à la couche.
pub fn declared(identifiers: &[String]) -> Option<String> {
    identifiers.iter().any(|i| i == READS).then(|| READS.to_owned())
}

/// A-t-il dit qu'il sait les lire ? Retiré de ses identifiants : ce n'en est pas un.
pub(crate) fn take(identifiers: &mut Vec<String>) -> bool {
    let before = identifiers.len();
    identifiers.retain(|i| i != READS);
    identifiers.len() != before
}

/// Le nom et les arguments d'un événement, d'un seul tenant.
pub(crate) fn body(name: &str, arguments: &[u8]) -> Arc<[u8]> {
    let mut all = Vec::with_capacity(2 + name.len() + arguments.len());
    all.extend_from_slice(&(name.len() as u16).to_le_bytes());
    all.extend_from_slice(name.as_bytes());
    all.extend_from_slice(arguments);
    all.into()
}

pub(crate) fn open(body: &[u8]) -> Option<(&str, &[u8])> {
    let (length, rest) = body.split_first_chunk::<2>()?;
    let (name, arguments) = rest.split_at_checked(usize::from(u16::from_le_bytes(*length)))?;
    Some((std::str::from_utf8(name).ok()?, arguments))
}

struct Sending {
    id: u32,
    body: Arc<[u8]>,
    at: usize,
    rate: f64,
    next_us: u64,
}

/// Les envois vers un même bout : chacun à sa vitesse, et tous ensemble sous celle de la liaison.
#[derive(Default)]
struct Lane {
    next_us: u64,
    sends: VecDeque<Sending>,
}

struct Receiving {
    total: usize,
    body: Vec<u8>,
    last_us: u64,
}

#[derive(Default)]
pub(crate) struct Latent {
    /// Côté joueur : le serveur sait les lire.
    pub(crate) server_reads: bool,
    number: u32,
    /// Par destinataire ; le serveur est le 0.
    lanes: HashMap<u32, Lane>,
    /// Par expéditeur et numéro d'envoi.
    arriving: HashMap<(u32, u32), Receiving>,
    swept_us: u64,
}

impl Latent {
    pub(crate) fn idle(&self) -> bool {
        self.lanes.is_empty() && self.arriving.is_empty()
    }

    /// `rate` : en octets par seconde ; zéro ou moins, celle de la liaison.
    pub(crate) fn push(&mut self, to: u32, body: Arc<[u8]>, rate: f64, now: u64) {
        self.number = self.number.wrapping_add(1);
        let lane = self.lanes.entry(to).or_default();
        lane.sends.push_back(Sending { id: self.number, body, at: 0, rate: if rate > 0.0 { rate } else { f64::INFINITY }, next_us: now });
    }

    /// Les morceaux dus maintenant. `most` : ce que tous les envois vers un même bout prennent ensemble, en octets par seconde ; `waiting` : ce qui attend déjà de partir vers lui.
    pub(crate) fn due(&mut self, now: u64, most: f64, waiting: impl Fn(u32) -> usize) -> Vec<(u32, Arc<[u8]>)> {
        let mut due = Vec::new();
        self.lanes.retain(|&to, lane| {
            if waiting(to) > WAITING_MAX {
                return true;
            }
            // Un tour chacun, dans l'ordre : un petit envoi ne patiente pas derrière un gros.
            for _ in 0..lane.sends.len() {
                if now < lane.next_us {
                    break;
                }
                let Some(mut s) = lane.sends.pop_front() else { break };
                if now >= s.next_us {
                    let rate = s.rate.min(most).max(1.0);
                    let size = ((rate * PIECE_US as f64 / 1e6) as usize).clamp(PIECE_MIN, PIECE_MAX).min(s.body.len() - s.at);
                    let mut piece = Vec::with_capacity(HEAD + size);
                    for n in [s.id, s.body.len() as u32, s.at as u32] {
                        piece.extend_from_slice(&n.to_le_bytes());
                    }
                    piece.extend_from_slice(&s.body[s.at..s.at + size]);
                    due.push((to, piece.into()));
                    s.at += size;
                    // La vitesse se tient malgré des tours espacés, sans jamais rattraper plus d'un morceau.
                    let after = |last: u64, rate: f64| last.max(now.saturating_sub(PIECE_US)) + (size as f64 / rate * 1e6) as u64;
                    s.next_us = after(s.next_us, rate);
                    lane.next_us = after(lane.next_us, most.max(1.0));
                }
                if s.at < s.body.len() {
                    lane.sends.push_back(s);
                }
            }
            !lane.sends.is_empty()
        });
        if now >= self.swept_us {
            self.swept_us = now + STALLED_US / 10;
            self.arriving.retain(|_, r| r.last_us + STALLED_US > now);
        }
        due
    }

    /// Un morceau reçu de `from` ; l'événement entier avec le dernier. `max` : ce qu'un même bout peut avoir en route.
    pub(crate) fn receive(&mut self, from: u32, piece: &[u8], max: usize, now: u64) -> Result<Option<Vec<u8>>, String> {
        let Some((head, bytes)) = piece.split_first_chunk::<HEAD>().filter(|(_, b)| !b.is_empty()) else {
            return Err("a piece without its head".into());
        };
        let word = |i: usize| u32::from_le_bytes([head[i], head[i + 1], head[i + 2], head[i + 3]]);
        let (key, total, at) = ((from, word(0)), word(4) as usize, word(8) as usize);
        if at == 0 {
            let (count, held) = self.arriving.iter().filter(|((f, _), _)| *f == from).fold((0, 0), |(n, bytes), (_, r)| (n + 1, bytes + r.total));
            if held + total > max {
                return Err(format!("{total} bytes, maximum {max} on their way at once"));
            }
            if count >= AT_ONCE {
                return Err(format!("more than {AT_ONCE} on their way at once"));
            }
            // Réservé à mesure : une longueur annoncée ne coûte rien.
            self.arriving.insert(key, Receiving { total, body: Vec::new(), last_us: now });
        }
        let Some(r) = self.arriving.get_mut(&key) else {
            return Err("a piece of an event refused or forgotten".into());
        };
        if r.total != total || at != r.body.len() || bytes.len() > total - at {
            self.arriving.remove(&key);
            return Err("its pieces do not follow each other".into());
        }
        r.body.extend_from_slice(bytes);
        r.last_us = now;
        let done = r.body.len() == total;
        Ok(if done { self.arriving.remove(&key).map(|r| r.body) } else { None })
    }

    /// Ce joueur est parti.
    pub(crate) fn forget(&mut self, player: u32) {
        self.lanes.remove(&player);
        self.arriving.retain(|(from, _), _| *from != player);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOBODY_WAITS: fn(u32) -> usize = |_| 0;

    /// Joue `ms` millisecondes par tours de vingt ; rend les octets partis vers chacun, et ce qui est arrivé entier chez un même receveur.
    fn play(from: &mut Latent, to: &mut Latent, start_ms: u64, ms: u64, most: f64) -> (HashMap<u32, usize>, Vec<(u32, Vec<u8>)>) {
        let (mut sent, mut done) = (HashMap::new(), Vec::new());
        for t in (start_ms..start_ms + ms).step_by(20) {
            for (who, piece) in from.due(t * 1000, most, NOBODY_WAITS) {
                *sent.entry(who).or_default() += piece.len() - HEAD;
                done.extend(to.receive(who, &piece, 8 << 20, t * 1000).unwrap().map(|b| (who, b)));
            }
        }
        (sent, done)
    }

    #[test]
    fn a_big_event_arrives_whole_at_the_speed_asked() {
        let (mut from, mut to) = (Latent::default(), Latent::default());
        let load: Vec<u8> = (0..200_000u32).map(|i| (i * 7) as u8).collect();
        from.push(3, body("casier:fiches", &load), 50_000.0, 0);
        let (sent, done) = play(&mut from, &mut to, 0, 2000, 1e9);
        assert!(done.is_empty() && (95_000..=105_000).contains(&sent[&3]), "{sent:?} en deux secondes, à 50 000 octets par seconde");
        let (_, done) = play(&mut from, &mut to, 2000, 2200, 1e9);
        assert_eq!(open(&done[0].1), Some(("casier:fiches", &load[..])));
        assert!(from.idle() && to.idle(), "rien ne reste");
    }

    #[test]
    fn together_they_stay_under_the_link_and_a_small_one_passes() {
        let (mut from, mut to) = (Latent::default(), Latent::default());
        from.push(1, body("gros", &vec![1; 400_000]), 0.0, 0);
        from.push(1, body("petit", &[2; 8_000]), 1e6, 0);
        let (sent, done) = play(&mut from, &mut to, 0, 1000, 32_000.0);
        assert!((30_000..=36_000).contains(&sent[&1]), "{sent:?}");
        assert_eq!(done.iter().filter_map(|(_, b)| open(b)).map(|(name, _)| name).collect::<Vec<_>>(), ["petit"]);
    }

    #[test]
    fn it_waits_while_the_player_is_behind_and_forgets_who_left() {
        let mut from = Latent::default();
        from.push(1, body("a", &[0; 9_000]), 0.0, 0);
        from.push(2, body("b", &[0; 9_000]), 0.0, 0);
        let due = from.due(0, 1e6, |player| if player == 1 { WAITING_MAX + 1 } else { 0 });
        assert!(due.iter().all(|(player, _)| *player == 2) && !due.is_empty());
        from.forget(1);
        from.forget(2);
        assert!(from.idle());
    }

    #[test]
    fn what_does_not_follow_is_refused() {
        let mut from = Latent::default();
        from.push(1, body("a", &vec![5; 20_000]), 0.0, 0);
        let pieces: Vec<_> = (0..4).flat_map(|t| from.due(t * 100_000, 1e5, NOBODY_WAITS)).map(|(_, p)| p).collect();
        assert!(pieces.len() >= 3);
        let mut to = Latent::default();
        for wrong in [&[][..], &pieces[0][..HEAD], &pieces[0][..5]] {
            assert!(to.receive(1, wrong, 1 << 20, 0).is_err());
        }
        assert!(to.receive(1, &pieces[1], 1 << 20, 0).is_err(), "sans son début");
        assert!(to.receive(1, &pieces[0], 10_000, 0).is_err(), "trop gros pour ce bout");
        assert_eq!(to.receive(1, &pieces[0], 1 << 20, 0), Ok(None));
        assert!(to.receive(2, &pieces[1], 1 << 20, 0).is_err(), "d'un autre joueur");
        assert!(to.receive(1, &pieces[2], 1 << 20, 0).is_err(), "un morceau manque");
        assert!(to.receive(1, &pieces[1], 1 << 20, 0).is_err() && to.idle(), "oublié");
        // Trop à la fois d'un même bout ; un autre garde ses places. Puis plus rien de neuf : tout s'oublie.
        let first = |id: u32| [&id.to_le_bytes()[..], &9_000u32.to_le_bytes(), &0u32.to_le_bytes(), &[1; 20]].concat();
        for id in 0..AT_ONCE as u32 {
            assert_eq!(to.receive(1, &first(id), 1 << 20, 0), Ok(None));
        }
        assert!(to.receive(1, &first(99), 1 << 20, 0).is_err() && to.receive(2, &first(99), 1 << 20, 0).is_ok());
        to.due(STALLED_US + 1, 1e6, NOBODY_WAITS);
        assert!(to.idle());
    }

    #[test]
    fn a_player_says_it_reads_them() {
        let mut said = vec!["ip:1".to_owned(), READS.to_owned()];
        assert_eq!(declared(&said).as_deref(), Some(READS));
        assert!(take(&mut said) && said == ["ip:1"]);
        assert!(!take(&mut said) && declared(&said).is_none());
    }
}
