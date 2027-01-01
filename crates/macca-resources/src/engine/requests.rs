//! `PerformHttpRequest` : la demande part au programme serveur, la réponse revient à la ressource qui l'a faite.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use super::{Engine, Resource, Source};
use crate::http::{Http, Request, Response};
use crate::value::ScriptValue;

/// L'événement local d'une réponse, suivi du nom de la ressource.
pub(super) const ANSWER_EVENT: &str = "macca:http:";

#[derive(Default)]
pub(super) struct Requests {
    link: RefCell<Option<Rc<dyn Http>>>,
    last: Cell<u64>,
    /// La ressource qui attend chaque réponse.
    asked: RefCell<HashMap<u64, Rc<str>>>,
}

impl Engine {
    pub(crate) fn attach_http(&self, link: Rc<dyn Http>) {
        *self.requests.link.borrow_mut() = Some(link);
    }

    pub(crate) fn http_request(&self, res: &Resource, mut request: Request) -> Result<u64, String> {
        if self.may(res, "access.http").is_err() {
            let host = plain_host(&request.url).ok_or("this resource may only ask for a plain address, such as https://api.example.com/v1")?;
            self.may(res, &format!("access.http.{host}"))?;
            // Une réponse qui renvoie ailleurs sortirait des sites accordés : au script de la suivre, s'il en a le droit.
            request.follow = false;
        }
        let link = self.requests.link.borrow().clone().ok_or("HTTP requests are not available here")?;
        let id = self.requests.last.get() + 1;
        self.requests.last.set(id);
        link.send(id, request)?;
        self.requests.asked.borrow_mut().insert(id, res.name.clone());
        Ok(id)
    }

    pub(super) fn deliver_answers(self: &Rc<Self>) {
        if self.requests.asked.borrow().is_empty() {
            return;
        }
        let Some(link) = self.requests.link.borrow().clone() else { return };
        for (id, answer) in link.answers() {
            let Some(name) = self.requests.asked.borrow_mut().remove(&id) else { continue };
            if self.active(&name).is_some() {
                self.trigger(&format!("{ANSWER_EVENT}{name}"), &words(id, answer), Source::Locale);
            }
        }
    }
}

/// Le site d'une adresse écrite simplement ; `None` dès qu'un autre lecteur pourrait en voir un autre (un compte, une barre inversée, un signe codé).
fn plain_host(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    let site = rest.split(['/', '?', '#']).next()?;
    let host = site.rsplit_once(':').map_or(site, |(host, _)| host);
    let good = ["http", "https"].iter().any(|s| scheme.eq_ignore_ascii_case(s)) && !host.is_empty() && host.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'));
    good.then(|| host.to_ascii_lowercase())
}

/// Le numéro, le statut, le corps, les en-têtes (une liste quand il y en a plusieurs du même nom), l'erreur.
fn words(id: u64, answer: Response) -> [ScriptValue; 5] {
    let mut headers: Vec<(String, Vec<ScriptValue>)> = Vec::new();
    for (name, value) in answer.headers {
        match headers.iter_mut().find(|h| h.0 == name) {
            Some(h) => h.1.push(value.into()),
            None => headers.push((name, vec![value.into()])),
        }
    }
    let one_or_all = |mut all: Vec<ScriptValue>| if all.len() == 1 { all.remove(0) } else { ScriptValue::List(all) };
    let headers = headers.into_iter().map(|(name, all)| (name.into(), one_or_all(all))).collect();
    let body = if answer.status == 0 { ScriptValue::Nil } else { ScriptValue::Text(answer.body) };
    [(id as i64).into(), i64::from(answer.status).into(), body, ScriptValue::Table(headers), answer.error.map_or(ScriptValue::Nil, Into::into)]
}
