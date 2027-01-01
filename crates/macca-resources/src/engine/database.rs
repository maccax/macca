//! `Database` et `Sqlite` : la demande part au programme serveur, la réponse revient à la ressource qui l'a faite.

use std::cell::{Cell as Slot, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use mlua::{Table, Value};

use super::api::text;
use super::{Engine, Resource, Source, State};
use crate::database::{Answer, Base, Cell, Database, Demand, Step, Work};
use crate::value::ScriptValue;

/// L'événement local d'une réponse, suivi du nom de la ressource.
const ANSWER_EVENT: &str = "macca:database:";
/// Un nombre de Lua porte les entiers jusque-là ; au-delà, un entier est rendu en texte plutôt que faux.
const EXACT: i64 = 1 << 53;
/// Les étapes d'une transaction, au plus.
const STEPS: usize = 1000;

#[derive(Default)]
pub(super) struct Demands {
    link: RefCell<Option<Rc<dyn Database>>>,
    last: Slot<u64>,
    /// La ressource qui attend chaque réponse.
    asked: RefCell<HashMap<u64, Rc<str>>>,
}

impl Engine {
    pub(crate) fn attach_database(&self, link: Rc<dyn Database>) {
        *self.demands.link.borrow_mut() = Some(link);
    }

    /// Le numéro de la demande ; `None` pendant l'arrêt de la ressource : l'écriture est partie, et rien n'est à attendre (un fil arrêté là ne
    /// reprendrait jamais, et ses écritures suivantes seraient perdues).
    pub(super) fn database_demand(&self, res: &Resource, base: Base, work: Work) -> Result<Option<u64>, String> {
        // Son propre fichier est à elle ; la base de l'exploitant, non.
        if matches!(base, Base::Shared) {
            self.may(res, "access.database")?;
        }
        let parting = res.state.get() == State::Stopping;
        if parting && matches!(work, Work::Query(_)) {
            return Err("this resource is stopping: it can still write, but no longer read".to_owned());
        }
        let link = self.demands.link.borrow().clone().ok_or("databases are not available here")?;
        let id = self.demands.last.get() + 1;
        self.demands.last.set(id);
        link.send(id, Demand { base, resource: res.name.to_string(), work, parting })?;
        if parting {
            return Ok(None);
        }
        self.demands.asked.borrow_mut().insert(id, res.name.clone());
        Ok(Some(id))
    }

    pub(super) fn deliver_database(self: &Rc<Self>) {
        if self.demands.asked.borrow().is_empty() {
            return;
        }
        let Some(link) = self.demands.link.borrow().clone() else { return };
        for (id, answer) in link.answers() {
            let Some(name) = self.demands.asked.borrow_mut().remove(&id) else { continue };
            if self.active(&name).is_some() {
                self.trigger(&format!("{ANSWER_EVENT}{name}"), &words(id, answer), Source::Locale);
            }
        }
    }
}

/// Ce qu'un script a demandé : `kind`, la requête, ses valeurs ; ou la liste des étapes d'une transaction.
pub(super) fn work(a: &[Value], null: &Value) -> Result<Work, String> {
    let kind = text(a, 1, "kind")?;
    if kind != "transaction" {
        let step = Step { sql: text(a, 2, "query")?, values: cells(a.get(3), null)?, changes: None };
        return Ok(if kind == "execute" { Work::Execute(step) } else { Work::Query(step) });
    }
    let Some(Value::Table(list)) = a.get(2) else {
        return Err("a list of steps is expected: { { 'UPDATE …', { value } }, … }".to_owned());
    };
    let count = list.raw_len();
    if count == 0 || count > STEPS {
        return Err(format!("a transaction has 1 to {STEPS} steps, {count} given"));
    }
    let steps = (1..=count).map(|n| {
        let one = list.raw_get::<Value>(n).ok().and_then(|v| match v { Value::Table(t) => Some(t), _ => None });
        let one = one.ok_or("a step is a table: { 'UPDATE …', { value }, changes = 1 }".to_owned());
        one.and_then(|t| step(&t, null)).map_err(|e| format!("step {n}: {e}"))
    });
    Ok(Work::Transaction(steps.collect::<Result<_, _>>()?))
}

/// Une étape, par la place de ses parts (`{ 'UPDATE …', { … }, changes = 1 }`) ou par leur nom (`{ sql = 'UPDATE …', values = { … }, changes = 1 }`), la seule forme qui s'écrive en JavaScript.
fn step(t: &Table, null: &Value) -> Result<Step, String> {
    let get = |place: i64, name: &str| match t.raw_get::<Value>(place) {
        Ok(Value::Nil) => t.raw_get::<Value>(name),
        found => found,
    }
    .map_err(|e| e.to_string());
    let changes = match t.raw_get::<Value>("changes").map_err(|e| e.to_string())? {
        Value::Nil => None,
        v => Some(super::api::integer_of(Some(&v)).and_then(|n| u64::try_from(n).ok()).ok_or("`changes` is a number of rows, 0 or more")?),
    };
    Ok(Step { sql: text(&[get(1, "sql")?], 0, "query")?, values: cells(Some(&get(2, "values")?), null)?, changes })
}

/// Les valeurs, dans l'ordre des `?`. Un trou se dit : une variable vide ne doit jamais devenir un NULL en silence.
fn cells(v: Option<&Value>, null: &Value) -> Result<Vec<Cell>, String> {
    let list = match v {
        None | Some(Value::Nil) => return Ok(Vec::new()),
        Some(Value::Table(t)) => t,
        Some(v) => return Err(format!("the values are a list, one per '?': {{ a, b }}, not a {}", v.type_name())),
    };
    let mut last = 0;
    for pair in list.pairs::<Value, Value>() {
        let key = pair.map_err(|e| e.to_string())?.0;
        match super::api::integer_of(Some(&key)) {
            Some(n) if n >= 1 && !matches!(key, Value::String(_)) => last = last.max(n),
            _ => return Err("the values are a list, one per '?', without names".to_owned()),
        }
    }
    (1..=last).map(|n| cell(&list.raw_get::<Value>(n).map_err(|e| e.to_string())?, null).map_err(|e| format!("value {n} {e}"))).collect()
}

fn cell(v: &Value, null: &Value) -> Result<Cell, String> {
    match v {
        v if v == null => Ok(Cell::Null),
        Value::Nil => Err("is nil: write Database.null for an empty value".to_owned()),
        Value::Boolean(b) => Ok(Cell::Boolean(*b)),
        Value::Integer(n) => Ok(Cell::Integer(*n)),
        Value::Number(n) if !n.is_finite() => Err("is not a finite number".to_owned()),
        Value::Number(n) if n.fract() == 0.0 && n.abs() <= EXACT as f64 => Ok(Cell::Integer(*n as i64)),
        Value::Number(n) => Ok(Cell::Float(*n)),
        Value::String(s) => Ok(Cell::Text(s.as_bytes().to_vec())),
        Value::Table(_) => Err("is a table: write json.encode(it)".to_owned()),
        v => Err(format!("is a {}: a text, a number or a boolean is expected", v.type_name())),
    }
}

/// Le numéro, l'erreur, puis ce que la fonction du script rend.
fn words(id: u64, answer: Result<Answer, String>) -> Vec<ScriptValue> {
    let id = ScriptValue::Integer(id as i64);
    match answer {
        Err(e) => vec![id, e.into()],
        Ok(Answer::Rows { columns, rows }) => {
            // Une case vide n'a pas de clé : elle se lit `nil`.
            let row = |cells: Vec<Cell>| {
                let named = columns.iter().zip(cells).filter(|(_, c)| *c != Cell::Null);
                ScriptValue::Table(named.map(|(name, c)| (name.as_str().into(), given(c))).collect())
            };
            vec![id, ScriptValue::Nil, ScriptValue::List(rows.into_iter().map(row).collect())]
        }
        Ok(Answer::Executed { changed, inserted }) => {
            vec![id, ScriptValue::Nil, given(Cell::Integer(changed as i64)), inserted.map_or(ScriptValue::Nil, |n| given(Cell::Integer(n)))]
        }
        Ok(Answer::Done) => vec![id, ScriptValue::Nil, ScriptValue::Boolean(true)],
        Ok(Answer::Undone(step)) => vec![id, ScriptValue::Nil, ScriptValue::Boolean(false), ScriptValue::Integer(step as i64)],
    }
}

fn given(c: Cell) -> ScriptValue {
    match c {
        Cell::Null => ScriptValue::Nil,
        Cell::Boolean(b) => ScriptValue::Boolean(b),
        Cell::Integer(n) if !(-EXACT..=EXACT).contains(&n) => n.to_string().into(),
        Cell::Integer(n) => ScriptValue::Integer(n),
        Cell::Float(n) => ScriptValue::Float(n),
        Cell::Text(t) => ScriptValue::Text(t),
    }
}
