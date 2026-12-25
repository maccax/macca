//! Ce que l'équipe d'un serveur dit à ses joueurs : une annonce à tous (`announce`), un avertissement à un seul (`warn`), un redémarrage prévu. Macca le porte jusqu'au joueur ; le montrer est à une
//! ressource du serveur (aucune interface en jeu dans le moteur). `macca-example-notices` en est un exemple.

use crate::value::ScriptValue;

/// Du serveur : ce qui est dit ([`Notice::payload`]). Du joueur : ce qu'il en est advenu ([`Fate`]).
pub(crate) const EVENT: &str = "__macca:notice";
/// Ce qui se lit d'un coup d'œil, en jeu.
pub(crate) const TEXT_MAX: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoticeKind {
    Announce,
    /// Le serveur redémarre dans [`Notice::minutes`].
    Restart,
    Warn,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Notice {
    /// À redire au serveur ([`Fate`]).
    pub id: u32,
    pub kind: NoticeKind,
    /// Écrit par l'équipe ; vide pour un redémarrage, que la ressource dit dans la langue du joueur.
    pub text: String,
    pub minutes: u32,
}

/// Une ligne, bornée : elle vient d'un autre programme.
fn line(text: &str, most: usize) -> String {
    text.chars().filter(|c| !c.is_control()).take(most).collect()
}

fn number(value: Option<&ScriptValue>) -> Option<u32> {
    if let Some(ScriptValue::Integer(n)) = value { u32::try_from(*n).ok() } else { None }
}

impl Notice {
    pub fn payload(&self) -> Option<Vec<u8>> {
        let kind = match self.kind {
            NoticeKind::Announce => "announce",
            NoticeKind::Restart => "restart",
            NoticeKind::Warn => "warn",
        };
        crate::msgpack::encoder_arguments(&[ScriptValue::text(kind), ScriptValue::Integer(self.id.into()), ScriptValue::text(&self.text), ScriptValue::Integer(self.minutes.into())]).ok()
    }

    /// `None` : un genre que ce joueur ne connaît pas encore, ou rien à lire.
    pub fn read(payload: &[u8]) -> Option<Notice> {
        let arguments = crate::msgpack::decode_arguments(payload).ok()?;
        let text = |i: usize, most| arguments.get(i).and_then(ScriptValue::as_text).map(|t| line(t, most)).unwrap_or_default();
        let kind = match text(0, 16).as_str() {
            "announce" => NoticeKind::Announce,
            "restart" => NoticeKind::Restart,
            "warn" => NoticeKind::Warn,
            _ => return None,
        };
        let notice = Notice { id: number(arguments.get(1))?, kind, text: text(2, TEXT_MAX), minutes: number(arguments.get(3)).unwrap_or(0) };
        Some(notice).filter(|n| if kind == NoticeKind::Restart { matches!(n.minutes, 1 | 5 | 15) } else { !n.text.trim().is_empty() })
    }
}

/// Ce qu'il en est advenu chez un joueur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fate {
    /// La ressource qui a montré cet avertissement dit qu'il est lu (`ConfirmWarning`).
    Read(u32),
    /// Aucune ressource n'écoute : il n'a rien vu.
    Unseen(u32),
}

impl Fate {
    pub fn payload(self) -> Option<Vec<u8>> {
        let (id, read) = match self {
            Fate::Read(id) => (id, true),
            Fate::Unseen(id) => (id, false),
        };
        crate::msgpack::encoder_arguments(&[ScriptValue::Integer(id.into()), ScriptValue::Boolean(read)]).ok()
    }

    pub fn read(payload: &[u8]) -> Option<Fate> {
        let arguments = crate::msgpack::decode_arguments(payload).ok()?;
        let id = number(arguments.first())?;
        match arguments.get(1) {
            Some(ScriptValue::Boolean(true)) => Some(Fate::Read(id)),
            Some(ScriptValue::Boolean(false)) => Some(Fate::Unseen(id)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notice(id: u32, kind: NoticeKind, text: &str) -> Notice {
        Notice { id, kind, text: text.into(), minutes: if kind == NoticeKind::Restart { 5 } else { 0 } }
    }

    #[test]
    fn what_is_said_arrives_whole_and_what_is_unknown_is_left() {
        for n in [notice(1, NoticeKind::Announce, "Course à 21 h « au port »"), notice(7, NoticeKind::Warn, "zone verte"), notice(2, NoticeKind::Restart, "")] {
            assert_eq!(Notice::read(&n.payload().unwrap()), Some(n));
        }
        let read = |n: Notice| Notice::read(&n.payload().unwrap());
        assert_eq!(read(notice(1, NoticeKind::Announce, "deux\nlignes")).unwrap().text, "deuxlignes");
        assert_eq!(read(notice(1, NoticeKind::Announce, &"é".repeat(5_000))).unwrap().text.chars().count(), TEXT_MAX);
        assert_eq!((read(notice(1, NoticeKind::Warn, "  ")), read(Notice { minutes: 7, ..notice(1, NoticeKind::Restart, "") }), Notice::read(b"n'importe quoi")), (None, None, None));
        let tomorrow = crate::msgpack::encoder_arguments(&[ScriptValue::text("fireworks"), ScriptValue::Integer(1), ScriptValue::text("x")]).unwrap();
        assert_eq!(Notice::read(&tomorrow), None, "un serveur plus récent");
    }

    #[test]
    fn a_player_says_what_became_of_it() {
        for f in [Fate::Read(7), Fate::Unseen(0)] {
            assert_eq!(Fate::read(&f.payload().unwrap()), Some(f));
        }
        let wrong = [ScriptValue::Integer(-1), ScriptValue::Boolean(true)];
        assert_eq!((Fate::read(&crate::msgpack::encoder_arguments(&wrong).unwrap()), Fate::read(b""), Fate::read(b"\xc1")), (None, None, None));
    }
}
