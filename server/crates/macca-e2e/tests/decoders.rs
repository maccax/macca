//! Les décodeurs à l'épreuve des entrées aléatoires, avec la mémoire de chaque entrée : msgpack, JSON, cfg, manifestes
//! et trames du réseau dans les deux sens. L'épreuve longue :
//! `MACCA_STRESS_MINUTES=60 cargo test -p macca-e2e --test decoders -- --ignored`.

use std::time::Duration;

use macca_e2e::decoder::{Summary, Setting, test};
use macca_e2e::memory::{self, Counter};
use macca_resources::manifest::{Found, interpreter};
use macca_resources::scriptings::{Catalog, Configuration};
use macca_resources::time::{Grid, Mark, Probe};
use macca_resources::frame::{self, Limits, Direction};
use macca_resources::transport::Message;
use macca_resources::{ScriptValue, json, msgpack};

#[global_allocator]
static COUNTER: Counter = Counter;

fn corpus_msgpack() -> Vec<Vec<u8>> {
    let values = [
        vec![],
        vec![ScriptValue::Integer(7), ScriptValue::text("bonjour"), ScriptValue::Boolean(true), ScriptValue::Nil],
        vec![ScriptValue::Float(1.5), ScriptValue::Integer(i64::MIN), ScriptValue::Integer(65_536), ScriptValue::Vector3([1.0, -2.0, 3.5])],
        vec![ScriptValue::Table(vec![
            ("pos".into(), ScriptValue::Vector4([1.0, 2.0, 3.0, 4.0])),
            ("liste".into(), ScriptValue::List((0..20).map(ScriptValue::Integer).collect())),
            (ScriptValue::Integer(3), ScriptValue::Table(vec![("a".into(), ScriptValue::text(vec![0u8, 0xff, 0xc1]))])),
        ])],
        vec![ScriptValue::List(vec![ScriptValue::List(vec![ScriptValue::List(vec![ScriptValue::text("x".repeat(300))])])])],
    ];
    values.iter().map(|v| msgpack::encoder_arguments(v).expect("encodable")).collect()
}

fn corpus_json() -> Vec<Vec<u8>> {
    [
        r#"{"a":[1,2.5,-3e2,true,null],"b":{"c":"dé\n😀"},"a":7}"#,
        r#"[[[[[[]]]]],{},"",0,-0,1e308,"\\\"/"]"#,
        r#"{"inventaire":[{"nom":"pain","n":3},{"nom":"eau","n":12}],"argent":1500.75}"#,
    ]
    .iter()
    .map(|t| t.as_bytes().to_vec())
    .collect()
}

/// Une trame valide de chaque genre, telles que le réseau les échange.
fn frames_corpus() -> Vec<Vec<u8>> {
    let payload = |v: &[ScriptValue]| -> std::sync::Arc<[u8]> { msgpack::encoder_arguments(v).expect("encodable").into() };
    let probe = Probe { session: 1, number: 7, t0: 1_234_567 };
    let mark = Mark { session: 1, grid: Grid::new(60, 0, 0).expect("cadence"), sv: 600, us: 10_000_000 };
    let messages = [
        Message::Arrival { name: "Joueur".into(), identifiers: vec!["ip:127.0.0.1".into(), "macca:0123abcd".into()] },
        Message::Departure { reason: "Exiting".into() },
        Message::Session { number: 42 },
        Message::Probe(probe),
        Message::Response { probe, t1: 1_300_000, mark },
        Message::Welcome { id: 3 },
        Message::Kick { reason: "au revoir".into() },
        Message::Event {
            name: "essai-reseau:numero".into(),
            payload: payload(&[ScriptValue::Integer(1), ScriptValue::Integer(1000), ScriptValue::text("x".repeat(40))]),
        },
        Message::Command { text: "dehors 2 \"au revoir\"".into() },
        Message::Convar { name: "networkTest_color".into(), value: "bleu".into() },
        Message::State { key: "feu".into(), payload: payload(&[ScriptValue::text("rouge")]) },
        Message::Resource { name: "essai-reseau".into(), start: true },
    ];
    messages.iter().map(|m| frame::to_bytes(m, &Limits::DEFAULT).expect("codable")).collect()
}

/// Les réglages d'une épreuve : `MACCA_STRESS_MINUTES` l'allonge (sans limite de tours).
fn setting(seed: u64, rounds: usize) -> Setting {
    let minutes = std::env::var("MACCA_STRESS_MINUTES").ok().and_then(|m| m.parse::<u64>().ok());
    Setting {
        seed,
        rounds: if minutes.is_some() { usize::MAX } else { rounds },
        max_size: 512,
        // Une valeur pèse 40 octets, une liste double sa place en grandissant : 96 octets tenus par octet lu, au plus.
        per_byte: 96,
        total_duration: minutes.map(|m| Duration::from_secs(m * 60)),
        ..Setting::default()
    }
}

fn tell(name: &str, b: &Summary) {
    println!(
        "{name} : {} entrées, {} acceptées, la plus lente {:?}, la plus gourmande {} octets pour {} lus (mémoire mesurée : {})",
        b.inputs, b.accepted, b.slow_more, b.greedy_more.0, b.greedy_more.1, b.memory_measured
    );
}

#[test]
fn msgpack_at_test() {
    let _serial = memory::one_at_a_time();
    assert!(memory::pose());
    let b = test(&setting(0x6d73_6770, 20_000), &corpus_msgpack(), |o| msgpack::decode_arguments(o).is_ok());
    tell("msgpack", &b);
    b.verify("msgpack::decoder_arguments");
}

#[test]
fn json_at_test() {
    let _serial = memory::one_at_a_time();
    let b = test(&setting(0x6a73_6f6e, 20_000), &corpus_json(), |o| json::decode(o).is_ok());
    tell("json", &b);
    b.verify("json::decoder");
}

#[test]
fn cfg_at_test() {
    let _serial = memory::one_at_a_time();
    let catalog = Catalog::default();
    let corpus = vec![b"exec config_sv.cfg\nset a \"b c\"\nsetr x 1 # commentaire\nensure [cat]\nstop sp-a\n".to_vec()];
    // Each `exec` looks for its file on the disk: hundreds of lines, so more time than for a decoder in memory.
    let base = setting(0x6366_6700, 10_000);
    let r = Setting { max_duration: base.max_duration * 10, ..base };
    let b = test(&r, &corpus, |o| {
        let c = Configuration::interpreter(&String::from_utf8_lossy(o), &catalog);
        c.notes.is_empty()
    });
    tell("cfg", &b);
    b.verify("Configuration::interpreter");
}

#[test]
fn manifest_at_test() {
    let _serial = memory::one_at_a_time();
    let found = Found { name: "sp-a".to_owned(), folder: std::env::temp_dir().join("macca-e2e-sans-dossier"), categories: vec![] };
    let corpus = vec![
        b"fx_version 'cerulean'\nclient_scripts { 'cl/*.lua', '@autre/x.lua' }\nfiles { 'html/**' }\nmon 'x' { a = 1 }\n"
            .to_vec(),
    ];
    // Un état Lua par entrée : moins de tours, et une marge pour l'état lui-même. Un manifeste cherche ses fichiers sur le disque : plus de temps aussi.
    let base = setting(0x6d61_6e69, 1500);
    let r = Setting { margin: 8 << 20, max_duration: base.max_duration * 10, ..base };
    let b = test(&r, &corpus, |o| interpreter(&found, &[], &String::from_utf8_lossy(o)).is_ok());
    tell("manifeste", &b);
    b.verify("manifeste::interpreter");
}

#[test]
fn frames_at_test() {
    let _serial = memory::one_at_a_time();
    let l = Limits::DEFAULT;
    // Les deux sens, chacun avec ses genres permis (`|` : les deux décodeurs voient chaque entrée).
    let b = test(&setting(0x7472_616d, 20_000), &frames_corpus(), |o| {
        frame::decode(o, &l, Direction::ToServer).is_ok() | frame::decode(o, &l, Direction::ToClient).is_ok()
    });
    tell("trames", &b);
    b.verify("trame::decoder");
    assert!(b.accepted > 0, "le corpus passe");
}

/// L'épreuve longue des décodeurs (msgpack, JSON, puis les trames du réseau), `MACCA_STRESS_MINUTES` chacun.
#[test]
#[ignore = "longue : MACCA_STRESS_MINUTES=60 pour l'heure du plan"]
fn long_test() {
    let _serial = memory::one_at_a_time();
    let b = test(&setting(0x10_6e67, 1_000_000), &corpus_msgpack(), |o| msgpack::decode_arguments(o).is_ok());
    tell("msgpack (longue)", &b);
    b.verify("msgpack (longue)");
    let b = test(&setting(0x10_6a73, 1_000_000), &corpus_json(), |o| json::decode(o).is_ok());
    tell("json (longue)", &b);
    b.verify("json (longue)");
    let l = Limits::DEFAULT;
    let b = test(&setting(0x10_7472, 1_000_000), &frames_corpus(), |o| {
        frame::decode(o, &l, Direction::ToServer).is_ok() | frame::decode(o, &l, Direction::ToClient).is_ok()
    });
    tell("trames (longue)", &b);
    b.verify("trames (longue)");
}
