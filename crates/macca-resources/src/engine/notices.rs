//! Les annonces et les avertissements ([`crate::notice`]) : les commandes du serveur qui les envoient, et chez le joueur, les deux événements où ses ressources les prennent. Rien ne se montre ici.

use std::rc::Rc;

use super::{Engine, Source, readable};
use crate::notice::{self, Fate, Notice, NoticeKind};
use crate::transport::{Message, Target};
use crate::value::ScriptValue;
use crate::visits::Decided;

/// Côté joueur : une annonce à tous, ou un redémarrage prévu (son genre, son texte, les minutes) ; un avertissement pour lui (son numéro, son texte).
const ANNOUNCEMENT: &str = "serverAnnouncement";
const WARNING: &str = "playerWarned";
/// Les dernières annonces dont on apprend encore si personne ne les a vues.
const RECENT: usize = 8;

impl Engine {
    fn say_notice(&self, to: Target, notice: &Notice) {
        if let Some(payload) = notice.payload() {
            self.send(to, Message::Event { name: notice::EVENT.into(), payload: payload.into() });
        }
    }

    fn notice(&self, kind: NoticeKind, text: &str) -> Notice {
        let text = text.trim().chars().filter(|c| !c.is_control()).take(notice::TEXT_MAX).collect();
        Notice { id: self.notice_number.replace(self.notice_number.get() + 1), kind, text, minutes: 0 }
    }

    /// À tous ceux qui sont là.
    fn say_to_all(&self, notice: &Notice) {
        let mut announced = self.announced.borrow_mut();
        announced.insert(notice.id);
        if announced.len() > RECENT {
            announced.pop_first();
        }
        drop(announced);
        self.say_notice(Target::All, notice);
    }

    /// Dit cela à tous ceux qui sont là. Faux : rien à dire.
    pub(super) fn announce(&self, text: &str, source: u32) -> bool {
        let notice = self.notice(NoticeKind::Announce, text);
        if notice.text.is_empty() {
            self.answer(source, "announce: expected a text");
            return false;
        }
        self.say_to_all(&notice);
        tracing::info!("{}", macca_locales::say("admin_announce", &[&self.author(source), &notice.text]));
        true
    }

    /// Le serveur redémarre dans 15, 5 ou 1 minutes.
    pub(crate) fn announce_restart(&self, minutes: u32) {
        self.say_to_all(&Notice { minutes, ..self.notice(NoticeKind::Restart, "") });
    }

    /// Avertit un joueur. Faux : il n'est pas là, ou il n'y a rien à lui dire.
    pub(super) fn warn_for(&self, player: u32, reason: &str, source: u32) -> bool {
        let notice = self.notice(NoticeKind::Warn, reason);
        let Some(j) = self.players.borrow().get(&player).cloned() else {
            self.answer(source, &format!("warn: player {player} is not connected"));
            return false;
        };
        if notice.text.is_empty() {
            self.answer(source, "warn: expected a connected player number, then what to tell them");
            return false;
        }
        self.say_notice(Target::Player(player), &notice);
        let author = self.author(source);
        tracing::info!("{}", macca_locales::say("admin_warn", &[&author, &player, &notice.text]));
        self.answer(source, &format!("player {player} warned: {}", notice.text));
        self.decided(Decided::Warned, &j.identifiers, &j.name, &author, &notice.text, None);
        self.unread.borrow_mut().insert((player, notice.id));
        true
    }

    /// Un joueur dit ce qu'est devenu ce qu'on lui a dit. Il ne parle que des avertissements qu'il a reçus, une fois de chacun ; et une annonce que personne ne montre ne se signale qu'une fois.
    pub(super) fn notice_fate(&self, player: u32, payload: &[u8]) {
        let who = || readable(&self.player_name(player), 64);
        let unseen = |event: &str| tracing::info!("{}", macca_locales::say("notice_unseen", &[&who(), &player, &event]));
        match Fate::read(payload) {
            Some(Fate::Read(id)) if self.unread.borrow_mut().remove(&(player, id)) => tracing::info!("{}", macca_locales::say("warning_read", &[&who(), &player])),
            Some(Fate::Unseen(id)) if self.unread.borrow_mut().remove(&(player, id)) => unseen(WARNING),
            Some(Fate::Unseen(id)) if self.announced.borrow_mut().remove(&id) => unseen(ANNOUNCEMENT),
            _ => {}
        }
    }

    #[cfg(test)]
    pub(crate) fn nothing_unread(&self) -> bool {
        self.unread.borrow().is_empty()
    }

    /// Les annonces faites ont été signalées : personne ne les a vues.
    #[cfg(test)]
    pub(crate) fn announced_unseen(&self) -> bool {
        self.announced.borrow().is_empty()
    }

    // Chez le joueur.

    pub(super) fn hear_notice(self: &Rc<Self>, payload: &[u8]) {
        // Renvoyé, il n'écoute plus ce serveur.
        if payload.len() > self.settings.max_event || self.server_id.get() == 0 {
            return;
        }
        let Some(n) = Notice::read(payload) else { return };
        let (event, arguments) = match n.kind {
            NoticeKind::Warn => (WARNING, vec![ScriptValue::Integer(n.id.into()), ScriptValue::text(&n.text)]),
            NoticeKind::Announce => (ANNOUNCEMENT, vec![ScriptValue::text("announce"), ScriptValue::text(&n.text), ScriptValue::Integer(0)]),
            NoticeKind::Restart => (ANNOUNCEMENT, vec![ScriptValue::text("restart"), ScriptValue::text(""), ScriptValue::Integer(n.minutes.into())]),
        };
        // Personne pour le montrer : l'équipe l'apprend, plutôt que de croire le joueur prévenu.
        if !self.subscribers.borrow().contains_key(event) {
            return self.tell_fate(Fate::Unseen(n.id));
        }
        if n.kind == NoticeKind::Warn {
            self.to_confirm.borrow_mut().insert(n.id);
        }
        self.trigger(event, &arguments, Source::Locale);
    }

    /// La ressource qui a montré cet avertissement dit que le joueur l'a lu. Faux : il n'en a pas reçu sous ce numéro, ou c'est déjà dit.
    pub(crate) fn confirm_warning(&self, id: u32) -> bool {
        let known = self.to_confirm.borrow_mut().remove(&id);
        if known {
            self.tell_fate(Fate::Read(id));
        }
        known
    }

    fn tell_fate(&self, fate: Fate) {
        if let Some(payload) = fate.payload() {
            self.send(Target::Server, Message::Event { name: notice::EVENT.into(), payload: payload.into() });
        }
    }
}
