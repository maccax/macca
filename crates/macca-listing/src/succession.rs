//! Les clés successives d'un serveur. Sa clé de secours, que son exploitant garde ailleurs, signe un acte pour chacune : la première à sa création, la
//! suivante après un vol ou une perte. L'ancienne clé ne suffirait pas : le voleur l'a aussi.
use serde::{Deserialize, Serialize};

use crate::envelope::{claimed, from_hex, key_text};
use crate::{FORMAT, Purpose, open_any, seal};

/// Les actes qu'un serveur garde et présente, du plus ancien au plus récent.
pub const SUCCESSION_MAX: usize = 8;
/// La taille d'un acte, en octets.
pub const DEED_MAX: usize = 1 << 10;

/// Un acte : « la clé de mon serveur est celle-ci », signé par la clé de secours.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Deed {
    format: u32,
    /// Ne fait que monter : un ancien acte ne sert plus.
    number: u64,
    key: String,
    /// La clé de secours passe la main à celle-ci, qui signe l'acte suivant.
    #[serde(skip_serializing_if = "Option::is_none")]
    next: Option<String>,
}

/// Un acte lu, sa signature vérifiée.
struct Read {
    signer: [u8; 32],
    number: u64,
    key: [u8; 32],
    next: Option<[u8; 32]>,
}

/// La taille d'abord : vérifier une signature relit tout le texte, et il vient d'un inconnu.
fn read(envelope: &str) -> Option<Read> {
    if envelope.len() > DEED_MAX {
        return None;
    }
    let (signer, d) = open_any::<Deed>(Purpose::Deed, envelope.as_bytes()).ok().filter(|(_, d)| d.format == FORMAT)?;
    let next = match &d.next {
        Some(next) => Some(from_hex(next)?),
        None => None,
    };
    Some(Read { signer, number: d.number, key: from_hex(&d.key)?, next })
}

/// Les clés de secours dont ces actes se réclament, sans rien vérifier : de quoi savoir s'ils parlent d'un serveur connu avant de les lire pour de bon.
pub fn signers(succession: &[String]) -> impl Iterator<Item = [u8; 32]> {
    succession.iter().take(SUCCESSION_MAX).filter(|d| d.len() <= DEED_MAX).filter_map(|d| claimed(d))
}

/// Ce qu'on sait d'un serveur : sa clé, la clé de secours qui l'a nommée, et le numéro de cet acte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trust {
    pub key: [u8; 32],
    pub recovery: [u8; 32],
    pub number: u64,
}

impl Trust {
    /// D'un serveur jamais vu, ce que dit son dernier acte.
    pub fn told_by(succession: &[String]) -> Option<Trust> {
        read(succession.last()?).filter(|d| d.next.is_none()).map(|d| Trust { key: d.key, recovery: d.signer, number: d.number })
    }

    /// D'un serveur connu, ce que ses actes ont changé ; `None` : rien, ou ce ne sont pas les siens. Une clé de secours suivante ne compte qu'une fois
    /// qu'elle a signé à son tour : personne ne se donne celle d'un autre.
    pub fn follow(&self, succession: &[String]) -> Option<Trust> {
        let (mut now, mut proven) = (*self, *self);
        for d in succession.iter().take(SUCCESSION_MAX).filter_map(|d| read(d)) {
            if d.signer == now.recovery && d.number > now.number {
                now = Trust { key: d.key, recovery: d.next.unwrap_or(d.signer), number: d.number };
                if d.next.is_none() {
                    proven = now;
                }
            }
        }
        (proven != *self).then_some(proven)
    }
}

/// Une clé de secours et de quoi signer avec elle.
pub type Signer<'a> = (&'a [u8; 32], &'a dyn Fn(&[u8]) -> [u8; 64]);

/// Les actes d'un serveur une fois que `recovery` a nommé `key`, à la suite de `before`. `next` : une nouvelle clé de secours prend la main. Seuls restent
/// les actes utiles à un joueur longtemps absent : ceux où une clé de secours a passé la main, et le dernier.
pub fn name_key(before: &[String], number: u64, key: &[u8; 32], recovery: Signer, next: Option<Signer>) -> Vec<String> {
    let number = before.iter().filter_map(|d| read(d)).fold(number, |n, d| n.max(d.number + 1));
    let deed = |by: Signer, number, next: Option<&[u8; 32]>| seal(Purpose::Deed, by.0, &Deed { format: FORMAT, number, key: key_text(key), next: next.map(key_text) }, by.1);
    let mut out: Vec<String> = before.iter().filter(|d| read(d).is_some_and(|d| d.next.is_some())).cloned().collect();
    out.push(deed(recovery, number, next.map(|n| n.0)));
    if let Some(next) = next {
        out.push(deed(next, number + 1, None));
    }
    out.drain(..out.len().saturating_sub(SUCCESSION_MAX));
    out
}

#[cfg(test)]
mod tests {
    use ed25519_dalek::{Signer as _, SigningKey};

    use super::*;

    fn public(seed: u8) -> [u8; 32] {
        SigningKey::from_bytes(&[seed; 32]).verifying_key().to_bytes()
    }

    /// `by` (secours) nomme la clé `key`, et passe la main à `next`.
    fn after(before: &[String], number: u64, key: u8, by: u8, next: Option<u8>) -> Vec<String> {
        let sign = |seed: u8| move |m: &[u8]| SigningKey::from_bytes(&[seed; 32]).sign(m).to_bytes();
        let (by_key, by_sign) = (public(by), sign(by));
        let next = next.map(|n| (public(n), sign(n)));
        name_key(before, number, &public(key), (&by_key, &by_sign), next.as_ref().map(|(k, s)| (k, s as &dyn Fn(&[u8]) -> [u8; 64])))
    }

    /// Un acte seul, tel qu'un tricheur l'écrirait : il passe la main à une clé qui n'a pas signé.
    fn forged(by: u8, key: u8, next: u8, number: u64) -> String {
        let deed = Deed { format: FORMAT, number, key: key_text(&public(key)), next: Some(key_text(&public(next))) };
        seal(Purpose::Deed, &public(by), &deed, |m| SigningKey::from_bytes(&[by; 32]).sign(m).to_bytes())
    }

    fn trust(key: u8, recovery: u8, number: u64) -> Trust {
        Trust { key: public(key), recovery: public(recovery), number }
    }

    /// Le serveur 1, sa clé de secours 10.
    fn first() -> Vec<String> {
        after(&[], 1, 1, 10, None)
    }

    #[test]
    fn a_stolen_key_is_replaced() {
        let known = Trust::told_by(&first()).unwrap();
        assert_eq!((known, known.follow(&first())), (trust(1, 10, 1), None));
        let now = after(&first(), 500, 2, 10, None);
        assert_eq!((now.len(), known.follow(&now), Trust::told_by(&now)), (1, Some(trust(2, 10, 500)), Some(trust(2, 10, 500))));
        assert_eq!(trust(2, 10, 500).follow(&first()), None, "un ancien acte rejoué");
        assert_eq!(after(&now, 3, 4, 10, None).iter().filter_map(|d| read(d)).map(|d| d.number).collect::<Vec<_>>(), [501], "une horloge en retard");
    }

    /// Le voleur tient la clé du serveur, pas celle de secours : ni elle ni la sienne ne remplacent rien.
    #[test]
    fn a_thief_replaces_nothing() {
        let known = trust(1, 10, 1);
        for theirs in [after(&[], 9, 9, 1, None), after(&[], 9, 9, 66, None), vec!["".into(), "{}".into()]] {
            assert_eq!(known.follow(&theirs), None);
        }
        let changed = after(&[], 9, 2, 10, None)[0].replace(&key_text(&public(2)), &key_text(&public(9)));
        assert_eq!((known.follow(std::slice::from_ref(&changed)), Trust::told_by(&[changed])), (None, None), "un acte changé");
    }

    /// Un joueur absent pendant trois remplacements suit les actes dans l'ordre ; ceux qui ne servent plus à personne ne se gardent pas.
    #[test]
    fn a_long_absence() {
        let two = after(&first(), 5, 2, 10, Some(11));
        let three = after(&two, 7, 3, 11, None);
        let four = after(&three, 9, 4, 11, Some(12));
        assert_eq!((two.len(), three.len(), four.len()), (2, 2, 3));
        for known in [trust(1, 10, 1), trust(2, 11, 6), trust(3, 11, 7)] {
            assert_eq!(known.follow(&four), Some(trust(4, 12, 10)));
        }
        assert_eq!(trust(1, 10, 1).follow(&four[1..]), None, "sans le premier passage de main");
        let long = (0..20).fold(first(), |list, n| after(&list, 0, 2, 10 + n, Some(11 + n)));
        assert!(long.len() == SUCCESSION_MAX && long.iter().all(|d| d.len() < DEED_MAX / 2));
        assert_eq!(Trust::told_by(&long).unwrap().recovery, public(30));
    }

    /// La clé de secours d'un autre est publique : la nommer comme sa suivante ne donne rien, il faudrait qu'elle signe.
    #[test]
    fn nobody_claims_the_recovery_key_of_another() {
        let claim = [forged(66, 9, 10, 5)];
        assert_eq!((Trust::told_by(&claim), trust(9, 66, 1).follow(&claim)), (None, None));
        assert_eq!(signers(&claim).collect::<Vec<_>>(), [public(66)]);
    }

    /// Ce que montre un inconnu reste petit : huit actes, 1 Kio chacun. Le reste n'est même pas lu.
    #[test]
    fn a_stranger_cannot_show_too_much() {
        let padded = |n: usize| {
            let deed = serde_json::json!({"format": FORMAT, "number": 5, "key": key_text(&public(2)), "more": "x".repeat(n)});
            seal(Purpose::Deed, &public(10), &deed, |m| SigningKey::from_bytes(&[10; 32]).sign(m).to_bytes())
        };
        let (short, long) = (padded(100), padded(DEED_MAX));
        assert!(read(&short).is_some() && read(&long).is_none() && signers(&[long]).next().is_none());
        let good = after(&[], 5, 2, 10, None).remove(0);
        let mut many = vec!["{}".to_owned(); SUCCESSION_MAX];
        assert_eq!(trust(1, 10, 1).follow(&[&many[1..], std::slice::from_ref(&good)].concat()), Some(trust(2, 10, 5)));
        many.push(good);
        assert_eq!((trust(1, 10, 1).follow(&many), signers(&many).count()), (None, 0), "le neuvième");
    }
}
