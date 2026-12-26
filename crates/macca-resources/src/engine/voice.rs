//! Les fonctions du vocal. Au serveur : les canaux de radio d'un joueur, son appel, et qui se tait ; ce qu'une ressource a décidé part avec elle. Chez le joueur : qui parle, et combien on l'entend.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use mlua::{Lua, Table, Value};

use super::Engine;
use super::api::{Links, integer, name_kind, server_number};
use crate::hash::joaat;
use crate::transport::{Message, Target};
use crate::voice::Voice;

/// Les canaux d'un joueur, au plus : le relais n'en garde pas davantage.
const CHANNELS: usize = 8;
/// Le volume d'un joueur, au plus : le double de sa voix.
const LOUDEST: f64 = 2.0;

/// Le nom d'un canal ou d'un appel : un nombre (911, 101.5) ou un texte. « 911 » et 911 sont le même.
#[derive(Clone, Debug, PartialEq)]
enum Name {
    Integer(i64),
    Number(f64),
    Text(String),
}

impl Name {
    fn read(a: &[Value], i: usize, what: &str) -> Result<Name, String> {
        let wrong = |v: Option<&Value>| format!("argument {} ({what}): a number or a name is expected, got {}", i + 1, name_kind(v));
        match a.get(i) {
            Some(Value::Integer(n)) => Ok(Name::Integer(*n)),
            Some(Value::Number(x)) if x.fract() == 0.0 && x.abs() < 9.0e15 => Ok(Name::Integer(*x as i64)),
            Some(Value::Number(x)) if x.is_finite() => Ok(Name::Number(*x)),
            Some(Value::String(s)) if !s.as_bytes().trim_ascii().is_empty() => Ok(Name::Text(s.to_string_lossy().trim().to_owned())),
            other => Err(wrong(other)),
        }
    }

    /// Ce que le relais en connaît.
    fn key(&self) -> u32 {
        match self {
            Name::Integer(n) => joaat(n.to_string().as_bytes()),
            Name::Number(x) => joaat(x.to_string().as_bytes()),
            Name::Text(t) => joaat(t.as_bytes()),
        }
    }

    fn value(&self, lua: &Lua) -> mlua::Result<Value> {
        Ok(match self {
            Name::Integer(n) => Value::Integer(*n),
            Name::Number(x) => Value::Number(*x),
            Name::Text(t) => Value::String(lua.create_string(t)?),
        })
    }
}

struct Channel {
    name: Name,
    key: u32,
    may_talk: bool,
    /// La ressource qui l'y a mis.
    by: u32,
}

/// Ce que les scripts ont décidé pour un joueur.
#[derive(Default)]
struct Decided {
    channels: Vec<Channel>,
    talks_on: Option<u32>,
    call: Option<(u32, u32)>,
    /// Les ressources qui le font taire : il reparle quand la dernière s'arrête, ou quand une décide de lui rendre la parole.
    muted_by: BTreeSet<u32>,
}

impl Decided {
    /// Sa touche de radio garde son canal tant qu'il peut y parler ; sinon, le premier où il le peut.
    fn settle(&mut self, player: u32, link: &dyn Voice) {
        let mut may = self.channels.iter().filter(|c| c.may_talk).map(|c| c.key);
        let first = may.clone().next();
        let on = self.talks_on.filter(|k| may.any(|c| c == *k)).or(first);
        if on != self.talks_on {
            self.talks_on = on;
            link.talks_on(player, on);
        }
    }

    fn leave(&mut self, player: u32, link: &dyn Voice, gone: impl Fn(&Channel) -> bool) {
        for c in self.channels.iter().filter(|c| gone(c)) {
            link.channel(player, c.key, None);
        }
        self.channels.retain(|c| !gone(c));
        self.settle(player, link);
    }

    fn nothing(&self) -> bool {
        self.channels.is_empty() && self.call.is_none() && self.muted_by.is_empty()
    }
}

#[derive(Default)]
pub(super) struct Voices {
    link: RefCell<Option<Rc<dyn Voice>>>,
    players: RefCell<BTreeMap<u32, Decided>>,
}

impl Engine {
    pub(crate) fn attach_voice(&self, link: Rc<dyn Voice>) {
        *self.voices.link.borrow_mut() = Some(link);
    }

    /// Décide pour un joueur présent. Faux : il n'est pas là, ou ce serveur n'a pas le vocal (dit à la console).
    fn decide_voice(&self, player: u32, what: impl FnOnce(&mut Decided, &dyn Voice) -> Result<(), String>) -> Result<bool, String> {
        let Some(link) = self.voices.link.borrow().clone() else {
            self.rare_alert("voice", || "voice chat is off on this server: setr voice_enabled 1 in server.cfg".to_owned());
            return Ok(false);
        };
        if self.connection(player).is_none() {
            return Ok(false);
        }
        let mut players = self.voices.players.borrow_mut();
        let decided = players.entry(player).or_default();
        what(decided, &*link)?;
        if decided.nothing() {
            players.remove(&player);
        }
        Ok(true)
    }

    /// Le vocal sur une autre machine : à chaque joueur, de quoi s'y connecter.
    pub(super) fn deliver_voice_invites(&self) {
        let Some(link) = self.voices.link.borrow().clone() else { return };
        for (player, invite) in link.invites() {
            self.send(Target::Player(player), Message::Event { name: crate::voice::HOST_EVENT.into(), payload: invite.into() });
        }
    }

    /// Il est parti : ce qui était décidé de lui s'oublie, ici et là où passent les voix.
    pub(super) fn forget_voice(&self, player: u32) {
        self.voices.players.borrow_mut().remove(&player);
        if let Some(link) = &*self.voices.link.borrow() {
            link.left(player);
        }
    }

    /// La ressource s'arrête : ce qu'elle a décidé ne vaut plus.
    pub(super) fn release_voices(&self, resource: u32) {
        let Some(link) = self.voices.link.borrow().clone() else { return };
        self.voices.players.borrow_mut().retain(|&player, d| {
            d.leave(player, &*link, |c| c.by == resource);
            if d.call.is_some_and(|c| c.1 == resource) {
                d.call = None;
                link.call(player, None);
            }
            if d.muted_by.remove(&resource) && d.muted_by.is_empty() {
                link.mute(player, false);
            }
            !d.nothing()
        });
    }
}

fn given(a: &[Value], i: usize) -> bool {
    !matches!(a.get(i), None | Some(Value::Nil))
}

fn flag(a: &[Value], i: usize, what: &str) -> Result<bool, String> {
    match a.get(i) {
        None | Some(Value::Nil) => Ok(true),
        Some(Value::Boolean(b)) => Ok(*b),
        other => Err(format!("argument {} ({what}): a boolean is expected, got {}", i + 1, name_kind(other))),
    }
}

fn player_id(a: &[Value]) -> Result<u32, String> {
    u32::try_from(integer(a, 0, "player")?).map_err(|_| "player ID out of range".to_owned())
}

pub(super) fn add(lua: &Lua, links: &Links, p: &Table, server: bool) -> mlua::Result<()> {
    let done = |yes: bool| Ok(vec![Value::Boolean(yes)]);
    if server {
        p.set(
            "AddPlayerToVoiceChannel",
            links.report(lua, move |_, m, r, a| {
                let (player, name, may_talk) = (player_id(&a)?, Name::read(&a, 1, "channel")?, flag(&a, 2, "canTalk")?);
                done(m.decide_voice(player, |d, link| {
                    let (key, by) = (name.key(), r.number);
                    match d.channels.iter().position(|c| c.key == key) {
                        Some(i) => (d.channels[i].may_talk, d.channels[i].by) = (may_talk, by),
                        None if d.channels.len() == CHANNELS => return Err(format!("a player is on {CHANNELS} channels at most: take one away first (RemovePlayerFromVoiceChannel)")),
                        None => d.channels.push(Channel { name, key, may_talk, by }),
                    }
                    link.channel(player, key, Some(may_talk));
                    d.settle(player, link);
                    Ok(())
                })?)
            })?,
        )?;
        p.set(
            "RemovePlayerFromVoiceChannel",
            links.report(lua, move |_, m, _, a| {
                let (player, key) = (player_id(&a)?, if given(&a, 1) { Some(Name::read(&a, 1, "channel")?.key()) } else { None });
                done(m.decide_voice(player, |d, link| {
                    d.leave(player, link, |c| key.is_none_or(|k| c.key == k));
                    Ok(())
                })?)
            })?,
        )?;
        p.set(
            "SetPlayerVoiceChannel",
            links.report(lua, move |_, m, _, a| {
                let (player, key) = (player_id(&a)?, Name::read(&a, 1, "channel")?.key());
                let mut may = false;
                let there = m.decide_voice(player, |d, link| {
                    may = d.channels.iter().any(|c| c.key == key && c.may_talk);
                    if may && d.talks_on != Some(key) {
                        d.talks_on = Some(key);
                        link.talks_on(player, d.talks_on);
                    }
                    Ok(())
                })?;
                done(there && may)
            })?,
        )?;
        p.set(
            "GetPlayerVoiceChannels",
            links.report(lua, |lua, m, _, a| {
                let player = player_id(&a)?;
                let list = || {
                    let players = m.voices.players.borrow();
                    let all = lua.create_table()?;
                    let Some(d) = players.get(&player) else { return Ok(all) };
                    for c in &d.channels {
                        let t = lua.create_table()?;
                        t.set("channel", c.name.value(lua)?)?;
                        t.set("canTalk", c.may_talk)?;
                        t.set("active", d.talks_on == Some(c.key))?;
                        all.push(t)?;
                    }
                    Ok(all)
                };
                list().map(|t| vec![Value::Table(t)]).map_err(|e: mlua::Error| e.to_string())
            })?,
        )?;
        p.set(
            "GetVoiceChannelPlayers",
            links.report(lua, |lua, m, _, a| {
                let key = Name::read(&a, 0, "channel")?.key();
                let players = m.voices.players.borrow();
                let on = players.iter().filter(|(_, d)| d.channels.iter().any(|c| c.key == key)).map(|(p, _)| *p);
                lua.create_sequence_from(on).map(|t| vec![Value::Table(t)]).map_err(|e| e.to_string())
            })?,
        )?;
        p.set(
            "SetPlayerVoiceCall",
            links.report(lua, move |_, m, r, a| {
                let (player, call) = (player_id(&a)?, if given(&a, 1) { Some(Name::read(&a, 1, "call")?.key()) } else { None });
                done(m.decide_voice(player, |d, link| {
                    d.call = call.map(|c| (c, r.number));
                    link.call(player, call);
                    Ok(())
                })?)
            })?,
        )?;
        p.set(
            "SetPlayerVoiceMuted",
            links.report(lua, move |_, m, r, a| {
                let (player, muted) = (player_id(&a)?, flag(&a, 1, "muted")?);
                done(m.decide_voice(player, |d, link| {
                    if muted {
                        d.muted_by.insert(r.number);
                    } else {
                        d.muted_by.clear();
                    }
                    link.mute(player, muted);
                    Ok(())
                })?)
            })?,
        )?;
        p.set(
            "IsPlayerVoiceMuted",
            links.report(lua, move |_, m, _, a| {
                let player = player_id(&a)?;
                done(m.voices.players.borrow().get(&player).is_some_and(|d| !d.muted_by.is_empty()))
            })?,
        )?;
        return Ok(());
    }
    p.set(
        "IsPlayerTalking",
        links.report(lua, move |_, m, _, a| {
            let number = server_number(m, integer(&a, 0, "player")?);
            done(m.host.as_deref().is_some_and(|h| h.voice_talking().iter().any(|t| Some(t.player) == number)))
        })?,
    )?;
    p.set(
        "GetTalkingPlayers",
        links.report(lua, |lua, m, _, _| {
            let all = m.host.as_deref().map(|h| h.voice_talking()).unwrap_or_default();
            let list = || {
                let list = lua.create_table()?;
                for t in all {
                    let one = lua.create_table()?;
                    one.set("serverId", if t.player == 0 { m.server_id.get() } else { t.player })?;
                    one.set("level", t.level)?;
                    one.set("near", t.near)?;
                    one.set("radio", t.radio)?;
                    one.set("call", t.call)?;
                    list.push(one)?;
                }
                Ok(list)
            };
            list().map(|t| vec![Value::Table(t)]).map_err(|e: mlua::Error| e.to_string())
        })?,
    )?;
    p.set(
        "SetPlayerVoiceVolume",
        links.report(lua, move |_, m, _, a| {
            let volume = match a.get(1) {
                Some(Value::Integer(n)) => *n as f64,
                Some(Value::Number(x)) => *x,
                other => return Err(format!("argument 2 (volume): a number is expected, got {}", name_kind(other))),
            };
            if !(0.0..=LOUDEST).contains(&volume) {
                return Err(format!("argument 2 (volume): from 0 (never heard) to {LOUDEST}, 1 as it is; got {volume}"));
            }
            let other = server_number(m, integer(&a, 0, "player")?).filter(|n| *n != 0);
            done(m.host.as_deref().zip(other).is_some_and(|(h, n)| h.voice_volume(n, volume as f32)))
        })?,
    )?;
    p.set(
        "SetVoiceReach",
        links.report(lua, move |_, m, _, a| {
            let reach = super::api::text(&a, 0, "reach")?;
            if !matches!(reach.as_str(), "whisper" | "talk" | "shout") {
                return Err(format!("argument 1 (reach): 'whisper', 'talk' or 'shout' is expected, got '{reach}'"));
            }
            done(m.host.as_deref().is_some_and(|h| h.voice_reach(&reach)))
        })?,
    )?;
    p.set(
        "GetVoiceState",
        links.report(lua, |lua, m, _, _| {
            let Some(s) = m.host.as_deref().and_then(|h| h.voice_state()) else { return Ok(vec![Value::Nil]) };
            let table = || {
                let t = lua.create_table()?;
                t.set("open", s.open)?;
                t.set("radio", s.radio)?;
                t.set("reach", s.reach)?;
                t.set("metres", s.metres)?;
                t.set("microphone", s.microphone)?;
                Ok(t)
            };
            table().map(|t| vec![Value::Table(t)]).map_err(|e: mlua::Error| e.to_string())
        })?,
    )
}
