//! `PerformHttpRequest` : la demande part telle qu'elle est écrite, la réponse revient à sa ressource, sur le fil des scripts.

use std::cell::RefCell;
use std::rc::Rc;

use super::Bench;
use crate::http::{Http, Request, Response};

#[derive(Default)]
struct Fake {
    sent: RefCell<Vec<(u64, Request)>>,
    ready: RefCell<Vec<(u64, Response)>>,
}

impl Http for Fake {
    fn send(&self, id: u64, request: Request) -> Result<(), String> {
        if request.url.starts_with("ftp:") {
            return Err("only http:// and https://".to_owned());
        }
        self.sent.borrow_mut().push((id, request));
        Ok(())
    }

    fn answers(&self) -> Vec<(u64, Response)> {
        std::mem::take(&mut *self.ready.borrow_mut())
    }
}

fn bench() -> (Bench, Rc<Fake>) {
    let mut b = Bench::new();
    let http = Rc::new(Fake::default());
    b.http = Some(http.clone());
    b.simple("sp-a", "", "function Dire(...) print(...) end");
    b.simple("sp-b", "", "");
    b.launch();
    b.lines();
    (b, http)
}

#[test]
fn a_request_goes_out_and_its_answer_comes_back() {
    let (b, http) = bench();
    b.server_side::<()>(
        "sp-a",
        "PerformHttpRequest('https://example.org/hook', function(status, body, headers, problem) Dire(status, body, headers['set-cookie'][2], headers.server, problem) end, \
         'post', json.encode({ ok = true }), { ['Content-Type'] = 'application/json' }, { followLocation = false, timeout = 5000 })",
    );
    let (id, request) = http.sent.borrow()[0].clone();
    assert_eq!((request.method.as_str(), request.body.as_slice(), request.follow), ("POST", br#"{"ok":true}"#.as_slice(), false));
    assert_eq!(request.headers, [("Content-Type".to_owned(), "application/json".to_owned())]);
    assert_eq!(request.timeout.as_secs(), 5);
    let pair = |n: &str, v: &str| (n.to_owned(), v.to_owned());
    http.ready.borrow_mut().push((
        id,
        Response { status: 200, headers: vec![pair("set-cookie", "a"), pair("server", "x"), pair("set-cookie", "b")], body: b"oui\0\xff".to_vec(), error: None },
    ));
    b.rounds(1);
    let l = b.lines();
    assert!(l.len() == 1 && l[0].starts_with("[sp-a/server] 200\toui") && l[0].ends_with("\tb\tx\tnil"), "{l:#?}");
}

#[test]
fn await_gives_the_answer_in_a_thread_and_errors_are_said() {
    let (b, http) = bench();
    b.server_side::<()>("sp-a", "CreateThread(function() Dire(PerformHttpRequestAwait('http://example.org')) end)");
    b.rounds(1);
    let id = http.sent.borrow()[0].0;
    http.ready.borrow_mut().push((id, Response { error: Some("no answer".to_owned()), ..Response::default() }));
    b.rounds(2);
    let l = b.lines();
    assert!(l.len() == 1 && l[0].starts_with("[sp-a/server] 0\tnil\ttable") && l[0].ends_with("\tno answer"), "{l:#?}");
}

#[test]
fn a_stopped_resource_never_hears_its_answer() {
    let (b, http) = bench();
    b.server_side::<()>("sp-a", "PerformHttpRequest('http://example.org', Dire)");
    let id = http.sent.borrow()[0].0;
    b.server_command("restart sp-a");
    b.rounds(2);
    b.lines();
    http.ready.borrow_mut().push((id, Response { status: 200, ..Response::default() }));
    b.rounds(2);
    assert!(b.lines().is_empty());
}

#[test]
fn the_client_has_no_requests_and_a_bad_address_is_an_error() {
    let (b, _http) = bench();
    assert!(b.client_side::<bool>("sp-a", "return PerformHttpRequest == nil"));
    let (ok, message): (bool, String) = b.server_side("sp-a", "return pcall(PerformHttpRequest, 'ftp://x', print)");
    assert!(!ok && message.contains("only http:// and https://"), "{message}");
}
