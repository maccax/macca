//! `Database` et `Sqlite` : la demande part telle qu'elle est écrite, la réponse revient à sa ressource ; une valeur oubliée se dit.

use std::cell::RefCell;
use std::rc::Rc;

use super::Bench;
use crate::database::{Answer, Base, Cell, Database, Demand, Step, Work};

#[derive(Default)]
struct Fake {
    sent: RefCell<Vec<(u64, Demand)>>,
    ready: RefCell<Vec<(u64, Result<Answer, String>)>>,
}

impl Database for Fake {
    fn send(&self, id: u64, demand: Demand) -> Result<(), String> {
        self.sent.borrow_mut().push((id, demand));
        Ok(())
    }

    fn answers(&self) -> Vec<(u64, Result<Answer, String>)> {
        std::mem::take(&mut *self.ready.borrow_mut())
    }
}

impl Fake {
    fn answer(&self, answer: Result<Answer, String>) -> Demand {
        let (id, demand) = self.sent.borrow_mut().remove(0);
        self.ready.borrow_mut().push((id, answer));
        demand
    }
}

fn bench() -> (Bench, Rc<Fake>) {
    let mut b = Bench::new();
    let base = Rc::new(Fake::default());
    b.database = Some(base.clone());
    let server = "function Dire(...) print(...) end function Fil(f) CreateThread(function() local ok, e = pcall(f) if not ok then Dire('erreur', e) end end) end
        AddEventHandler('onResourceStop', function(name) if name == GetCurrentResourceName() then
            for i = 1, 3 do Sqlite.execute('UPDATE fin SET vue = ?', { i }) end
            Dire(Database.transaction({ { 'DELETE FROM x' } }), select(2, pcall(Database.query, 'SELECT 1')))
        end end)";
    b.simple("sp-a", "", server);
    b.simple("sp-b", "", server);
    b.launch();
    b.lines();
    (b, base)
}

fn text(t: &str) -> Cell {
    Cell::Text(t.as_bytes().to_vec())
}

#[test]
fn a_query_goes_out_and_its_rows_come_back() {
    let (b, base) = bench();
    b.server_side::<()>(
        "sp-a",
        "Fil(function() local r = Database.query('SELECT * FROM t WHERE a = ? AND b = ?', { 5000, 'x' }) Dire(#r, r[1].argent, r[1].vide, r[2].vip, type(r[2].grand)) end)",
    );
    b.rounds(1);
    let rows = vec![vec![Cell::Integer(12), Cell::Null, Cell::Null, Cell::Null], vec![Cell::Null, Cell::Null, Cell::Boolean(false), Cell::Integer(1 << 60)]];
    let columns = ["argent", "vide", "vip", "grand"].map(str::to_owned).to_vec();
    let demand = base.answer(Ok(Answer::Rows { columns, rows }));
    let step = Step { sql: "SELECT * FROM t WHERE a = ? AND b = ?".to_owned(), values: vec![Cell::Integer(5000), text("x")], changes: None };
    assert_eq!(demand, Demand { base: Base::Shared, resource: "sp-a".to_owned(), work: Work::Query(step), parting: false });
    b.rounds(2);
    assert_eq!(b.lines(), ["[sp-a/server] 2\t12\tnil\tfalse\tstring"]);
}

#[test]
fn a_write_says_what_it_changed_and_an_error_goes_to_the_script() {
    let (b, base) = bench();
    b.server_side::<()>("sp-b", "Fil(function() Dire(Sqlite.execute('INSERT INTO t VALUES (?, ?, ?)', { Sqlite.null, true, 1.5 })) end)");
    b.rounds(1);
    let demand = base.answer(Ok(Answer::Executed { changed: 1, inserted: Some(7) }));
    assert_eq!(demand.base, Base::Own);
    assert!(matches!(&demand.work, Work::Execute(s) if s.values == [Cell::Null, Cell::Boolean(true), Cell::Float(1.5)]));
    b.rounds(2);
    assert_eq!(b.lines(), ["[sp-b/server] 1\t7"]);
    b.server_side::<()>("sp-b", "Fil(function() Dire(Database.single('SELECT 1')) end)");
    b.rounds(1);
    base.answer(Err("the database is down".to_owned()));
    b.rounds(2);
    let l = b.lines();
    assert!(l.len() == 1 && l[0].starts_with("[sp-b/server] erreur") && l[0].ends_with("the database is down"), "{l:#?}");
}

#[test]
fn a_transaction_is_all_or_nothing() {
    let (b, base) = bench();
    let buy = "Fil(function() Dire(Database.transaction({ { 'UPDATE j SET argent = argent - ? WHERE id = ? AND argent >= ?', { 5000, 1, 5000 }, changes = 1 }, { 'INSERT INTO v VALUES (1)' } })) end)";
    for (answer, said) in [(Answer::Done, "true\tnil"), (Answer::Undone(1), "false\t1")] {
        b.server_side::<()>("sp-a", buy);
        b.rounds(1);
        let Work::Transaction(steps) = base.answer(Ok(answer)).work else { panic!("une transaction est attendue") };
        assert_eq!((steps.len(), steps[0].changes, steps[1].changes, steps[1].values.len()), (2, Some(1), None, 0));
        b.rounds(2);
        assert_eq!(b.lines(), [format!("[sp-a/server] {said}")]);
    }
}

/// En JavaScript, un refus rendu en tableau serait vrai : `if (bought)` livrait la voiture sans l'argent.
#[test]
fn in_javascript_a_refused_purchase_is_false_and_null_is_an_empty_value() {
    let mut b = Bench::new();
    let base = Rc::new(Fake::default());
    b.database = Some(base.clone());
    let server = r#"
        const steps = [{ sql: 'UPDATE j SET argent = argent - ? WHERE id = ?', values: [5000, 1], changes: 1 }, ['INSERT INTO v (a, b, c) VALUES (?, ?, ?)', [1, 2, null]]];
        onNet('buy', async (detail) => { const bought = await Database.transaction(steps, { detail }); console.log(bought ? 'bought' : 'refused', bought); });
        onNet('forgotten', () => Database.execute('UPDATE j SET nom = ?', [undefined]).catch((e) => console.log(e.message)));
    "#;
    b.resource("sp-js", "server_script 'sv.js'\n", &[("sv.js", server)]);
    b.simple("sp-a", "", "");
    b.launch();
    b.lines();
    for (detail, answer, said) in [(false, Answer::Done, "bought true"), (false, Answer::Undone(1), "refused false"), (true, Answer::Undone(1), "bought [false, 1]")] {
        b.server_side::<()>("sp-a", &format!("TriggerEvent('buy', {detail})"));
        b.rounds(2);
        let Work::Transaction(steps) = base.answer(Ok(answer)).work else { panic!("une transaction est attendue") };
        assert_eq!((steps[0].changes, &steps[0].values[..], &steps[1].values[..]), (Some(1), &[Cell::Integer(5000), Cell::Integer(1)][..], &[Cell::Integer(1), Cell::Integer(2), Cell::Null][..]));
        b.rounds(2);
        assert_eq!(b.lines(), [format!("[sp-js/server] {said}")]);
    }
    b.server_side::<()>("sp-a", "TriggerEvent('forgotten')");
    b.rounds(2);
    assert_eq!(b.lines(), ["[sp-js/server] value 1 is undefined: write null for an empty value"]);
}

#[test]
fn a_forgotten_value_never_leaves() {
    let (b, base) = bench();
    for (call, why) in [
        ("Database.query('SELECT ?, ?', { nil, 2 })", "value 1 is nil: write Database.null"),
        ("Database.query('SELECT ?', { {} })", "value 1 is a table: write json.encode(it)"),
        ("Database.query('SELECT ?', { 0/0 })", "value 1 is not a finite number"),
        ("Database.query('SELECT ?', { id = 1 })", "without names"),
        ("Database.query('SELECT ?', 5)", "the values are a list"),
        ("Database.transaction({})", "a transaction has 1 to 1000 steps"),
        ("Database.transaction({ { 'A' }, 'B' })", "step 2: a step is a table"),
        ("Database.transaction({ { 'A', changes = -1 } })", "step 1: `changes` is a number of rows"),
    ] {
        b.server_side::<()>("sp-a", &format!("Fil(function() {call} end)"));
        b.rounds(1);
        let l = b.lines();
        assert!(l.len() == 1 && l[0].contains(why), "{call} : {l:#?}");
    }
    assert!(base.sent.borrow().is_empty());
}

/// Ce qu'une ressource enregistre en s'arrêtant part quand même ; la réponse n'a plus personne à qui parler.
#[test]
fn a_write_asked_while_stopping_still_leaves() {
    let (b, base) = bench();
    b.server.as_ref().unwrap().engine().stop("sp-a");
    let sent: Vec<Demand> = (0..4).map(|_| base.answer(Ok(Answer::Executed { changed: 1, inserted: None }))).collect();
    assert!(base.sent.borrow().is_empty(), "une lecture ne part plus");
    for (n, d) in sent.iter().take(3).enumerate() {
        assert!(d.parting && d.base == Base::Own && matches!(&d.work, Work::Execute(s) if s.values == [Cell::Integer(n as i64 + 1)]), "{d:?}");
    }
    assert!(matches!(sent[3].work, Work::Transaction(_)));
    b.rounds(2);
    let l = b.lines();
    assert!(l[0].starts_with("[sp-a/server] nil\t") && l[0].ends_with("it can still write, but no longer read"), "{l:#?}");
    assert!(!l.iter().any(|l| l.contains("error")), "{l:#?}");
}

#[test]
fn without_a_link_the_script_is_told() {
    let mut b = Bench::new();
    b.simple("sp-a", "print(Database, Sqlite)", "CreateThread(function() print(pcall(Database.query, 'SELECT 1')) end)");
    b.launch();
    b.rounds(1);
    let l = b.lines();
    assert!(l.iter().any(|l| l.contains("databases are not available here")), "{l:#?}");
    assert!(l.iter().any(|l| l.contains("nil\tnil")), "rien côté client : {l:#?}");
}

/// Une ressource limitée garde son propre fichier ; la base de l'exploitant lui est donnée, ou non.
#[test]
fn a_limited_resource_keeps_its_own_file_only() {
    let (b, base) = bench();
    b.server_command("add_principal resource.sp-a builtin.limited");
    b.lines();
    b.server_side::<()>("sp-a", "Fil(function() Sqlite.query('SELECT 1') end) Fil(function() Database.query('SELECT 1') end)");
    b.rounds(1);
    let lines = b.lines();
    assert!(base.sent.borrow().len() == 1 && matches!(base.sent.borrow()[0].1.base, Base::Own) && lines.iter().any(|l| l.contains("access.database")), "{lines:?}");
    b.server_command("add_ace resource.sp-a access.database allow");
    b.server_side::<()>("sp-a", "Fil(function() Database.query('SELECT 1') end)");
    b.rounds(1);
    assert_eq!(base.sent.borrow().len(), 2);
}
