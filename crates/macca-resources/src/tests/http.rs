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

/// `fetch` en JavaScript : la même demande, une promesse ; sans réponse, une faute qui s'attrape.
#[test]
fn fetch_in_javascript() {
    let mut b = Bench::new();
    let http = Rc::new(Fake::default());
    b.http = Some(http.clone());
    let code = r#"
        (async () => {
          const r = await fetch('https://example.org/api', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ a: 1 }) });
          console.log(r.status, r.ok, r.headers.get('SERVER'), r.headers.get('absent'), (await r.json()).nom);
          try { await fetch('https://example.org/muet'); } catch (e) { console.log(e.name, e.message); }
        })();
    "#;
    b.resource("sp-js", "server_script 'sv.js'", &[("sv.js", code)]);
    b.launch();
    b.lines();
    let (id, request) = http.sent.borrow()[0].clone();
    assert_eq!((request.method.as_str(), request.body.as_slice()), ("POST", br#"{"a":1}"#.as_slice()));
    let answer = |status, body: &str, error: Option<&str>| Response { status, headers: vec![("Server".to_owned(), "x".to_owned())], body: body.as_bytes().to_vec(), error: error.map(str::to_owned) };
    http.ready.borrow_mut().push((id, answer(201, r#"{"nom":"garage"}"#, None)));
    b.rounds(2);
    assert_eq!(b.lines(), ["[sp-js/server] 201 true x null garage"]);
    let id = http.sent.borrow()[1].0;
    http.ready.borrow_mut().push((id, answer(0, "", Some("connection refused"))));
    b.rounds(2);
    assert_eq!(b.lines(), ["[sp-js/server] TypeError fetch: connection refused"]);
}

/// Une ressource limitée n'atteint que les sites accordés, écrits simplement, et ne suit pas une réponse qui l'envoie ailleurs.
#[test]
fn a_limited_resource_reaches_the_sites_it_was_given() {
    let (b, http) = bench();
    b.server_command("add_principal resource.sp-a builtin.limited");
    b.server_command("add_ace resource.sp-a access.http.api.example.org allow");
    b.lines();
    let asks = |name: &str, url: &str| b.server_side::<bool>(name, &format!("return (pcall(PerformHttpRequest, '{url}', function() end))"));
    for url in ["https://api.example.org/v1", "HTTPS://API.example.org:8443?x=1"] {
        assert!(asks("sp-a", url), "{url}");
        assert!(!http.sent.borrow_mut().pop().unwrap().1.follow);
    }
    for url in ["https://example.org/", "https://autre.api.example.org/", "https://api.example.org@mal.example/", "https://mal.example\\\\@api.example.org/", "https://api.example.org%2emal.example/", "http:api.example.org", "https://", "https://mal.example/https://api.example.org"] {
        assert!(!asks("sp-a", url), "{url}");
    }
    assert!(http.sent.borrow().is_empty() && asks("sp-b", "https://example.org/") && http.sent.borrow_mut().pop().unwrap().1.follow, "les autres, comme avant");
    b.server_command("add_ace resource.sp-a access.http allow");
    assert!(asks("sp-a", "https://example.org/") && http.sent.borrow_mut().pop().unwrap().1.follow);
}
