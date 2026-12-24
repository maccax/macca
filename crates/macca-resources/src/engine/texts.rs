//! Un texte d'une ressource dans l'affichage du jeu : le nom d'un repère, une invite, la consigne de mission, le signe d'attente et le fil de messages.
//! Les natives du jeu n'y prennent qu'une étiquette de ses fichiers, ou un texte de sa machine de scripts ; l'hôte lui donne la chaîne.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use mlua::{Lua, Table, Value};

use super::api::{Links, Returned, integer, model_hash, text};
use super::{Engine, Resource};
use crate::host::{Host, NativeBlock};

const BUSYSPINNER_OFF: u32 = 10082;
pub(crate) static NATIVES: [(u32, &str); 1] = [(BUSYSPINNER_OFF, "BusyspinnerOff")];
/// Sans durée donnée ; −1 : jusqu'à `UiFeedRemoveMessage`.
const SECONDS: f32 = 5.0;
const KEPT: f32 = -1.0;
/// Le style que le jeu donne lui-même à une mise à jour.
const UPDATE_STYLE: u32 = 0x6ed2_0db5;

/// Ce qu'une ressource a laissé à l'écran du jeu, à retirer quand elle s'arrête : elle, le canal, le numéro du message.
#[derive(Default)]
pub(super) struct Left {
    messages: RefCell<Vec<(u32, u32, u32)>>,
    busy: Cell<u32>,
}

impl Engine {
    pub(super) fn clear_texts(&self, resource: u32) {
        let Some(host) = self.host.as_deref() else { return };
        self.texts.messages.borrow_mut().retain(|&(owner, channel, id)| {
            if owner == resource {
                host.feed_remove(channel, id);
            }
            owner != resource
        });
        if self.texts.busy.get() == resource {
            self.texts.busy.set(0);
            let _ = host.call_native(BUSYSPINNER_OFF, &mut NativeBlock::default());
        }
    }
}

/// Un message du fil : son canal dans le jeu, ce qui vient après ses textes, et combien il a de textes.
struct Post {
    name: &'static str,
    channel: u32,
    texts: &'static [&'static str],
    /// Le dernier texte peut manquer.
    last_optional: bool,
    style: Option<u32>,
}

const fn one(name: &'static str, channel: u32, style: Option<u32>) -> Post {
    Post { name, channel, texts: &["text"], last_optional: false, style }
}

const POSTS: [Post; 7] = [
    Post { name: "UiFeedPostCentral", channel: 1, texts: &["header", "text", "subtext"], last_optional: true, style: None },
    one("UiFeedPostCinematicTicker", 2, None),
    one("UiFeedPostGameUpdate", 3, Some(UPDATE_STYLE)),
    one("UiFeedPostHelp", 4, None),
    one("UiFeedPostMission", 6, Some(0)),
    one("UiFeedPostTicker", 11, None),
    Post { name: "UiFeedPostToast", channel: 12, texts: &["title", "description"], last_optional: true, style: None },
];

/// La durée : en secondes, ou −1 pour garder le message.
fn seconds(a: &[Value], at: usize) -> Result<f32, String> {
    let s = match a.get(at) {
        None | Some(Value::Nil) => return Ok(SECONDS),
        Some(Value::Integer(n)) => *n as f32,
        Some(Value::Number(n)) => *n as f32,
        Some(other) => return Err(format!("argument {} (seconds): a number is expected, got {}", at + 1, other.type_name())),
    };
    if s == KEPT || s.is_finite() && s > 0.0 {
        Ok(s)
    } else {
        Err(format!("argument {} (seconds): more than 0, or -1 to keep it until it is removed", at + 1))
    }
}

impl Post {
    fn send(&self, engine: &Engine, host: &dyn Host, resource: &Resource, a: &[Value]) -> Returned {
        let mut texts = [const { String::new() }; 3];
        for (at, what) in self.texts.iter().enumerate() {
            let absent = self.last_optional && at + 1 == self.texts.len() && matches!(a.get(at), None | Some(Value::Nil));
            if !absent {
                texts[at] = text(a, at, what)?;
            }
        }
        let after = self.texts.len();
        let seconds = seconds(a, after)?;
        let style = match (self.style, a.get(after + 1)) {
            (Some(_), Some(v)) if !v.is_nil() => model_hash(v).ok_or_else(|| format!("argument {} (style): a name or its hash is expected, got {}", after + 2, v.type_name()))?,
            (own, _) => own.unwrap_or(0),
        };
        let id = host.feed_post(self.channel, seconds, style, [&texts[0], &texts[1], &texts[2]]).unwrap_or(0);
        if id != 0 && seconds == KEPT {
            engine.texts.messages.borrow_mut().push((resource.number, self.channel, id));
        }
        Ok(vec![Value::Number(f64::from(id))])
    }
}

/// Les fonctions, côté client, dans `to` (`M.public`).
pub(super) fn add(lua: &Lua, links: &Links, to: &Table) -> mlua::Result<()> {
    let put = |name: &'static str, f: fn(&dyn Host, &Rc<Engine>, &Resource, &[Value]) -> Returned| {
        to.set(
            name,
            links.report(lua, move |_, m, r, a| {
                let host = m.host.as_deref().ok_or_else(|| format!("{name}: no game host available"))?;
                f(host, m, r, &a).map_err(|e| format!("{name}: {e}"))
            })?,
        )
    };
    put("SetBlipName", |h, _, _, a| Ok(vec![Value::Boolean(h.name_blip(integer(a, 0, "blip")? as i32, &text(a, 1, "name")?))]))?;
    put("UiPromptSetLiteralText", |h, _, _, a| Ok(vec![Value::Boolean(h.prompt_text(integer(a, 0, "prompt")? as i32, &text(a, 1, "text")?))]))?;
    put("UilogSetCachedObjective", |h, _, _, a| Ok(vec![Value::Boolean(h.objective_text(&text(a, 0, "text")?))]))?;
    put("BusyspinnerSetText", |h, m, r, a| {
        let on = h.busy_text(&text(a, 0, "text")?);
        if on {
            m.texts.busy.set(r.number);
        }
        Ok(vec![Value::Boolean(on)])
    })?;
    put("UiFeedRemoveMessage", |h, m, _, a| {
        let (channel, id) = (integer(a, 0, "channel")? as u32, integer(a, 1, "messageId")? as u32);
        m.texts.messages.borrow_mut().retain(|&(_, c, i)| (c, i) != (channel, id));
        h.feed_remove(channel, id);
        Ok(Vec::new())
    })?;
    for post in &POSTS {
        to.set(
            post.name,
            links.report(lua, move |_, m, r, a| {
                let host = m.host.as_deref().ok_or_else(|| format!("{}: no game host available", post.name))?;
                post.send(m, host, r, &a).map_err(|e| format!("{}: {e}", post.name))
            })?,
        )?;
    }
    Ok(())
}
