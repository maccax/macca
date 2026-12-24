//! Les essais de robustesse de la couche : entrées aléatoires et extrêmes sur ses décodeurs, scripts hostiles. Ni
//! panique, ni boucle sans fin, ni allocation démesurée, et seule la ressource fautive est coupée. Ce qui pourrait
//! s'emballer tourne dans un processus borné ([`in_child`]) ; les tirages ont une graine fixe.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::Bench;
use crate::clock::Clock;
use crate::kvp::{Kvp, KvpValue};
use crate::manifest::{Found, path_on, interpreter};
use crate::scriptings::{Catalog, Configuration};
use crate::source::{Plain, Files, ROOT_MEMORY};
use crate::value::ScriptValue;
use crate::{json, msgpack};

// ---------------------------------------------------------------------------------------------------------------
// Les outils des essais.

/// Ce que ce fil a calculé depuis un départ. Un PC plein étire l'horloge, pas ce compte : une durée qui dépasse ici est un calcul qui s'emballe.
struct Effort(u64);

impl Effort {
    fn start() -> Effort {
        Effort(crate::clock::computed())
    }

    fn spent(&self) -> Duration {
        Duration::from_micros(crate::clock::computed() - self.0)
    }
}

/// Un tirage pseudo-aléatoire à graine fixe (SplitMix64).
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Un entier de 0 à `n - 1`.
    fn under(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }

    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.next() as u8).collect()
    }
}

fn random_integer(a: &mut Random) -> i64 {
    const EDGES: [i64; 12] = [0, 1, -1, 127, 128, -32, -33, 255, 65_535, 65_536, i64::MAX, i64::MIN];
    if a.under(2) == 0 {
        EDGES[a.under(EDGES.len())]
    } else {
        let x = a.next() as i64;
        x >> a.under(63)
    }
}

/// Un réel fini (NaN n'est égal à rien : il fausserait les allers-retours).
fn random_float(a: &mut Random) -> f64 {
    const EDGES: [f64; 8] = [0.0, -0.0, 1.5, -2.25, 1.0e300, f64::MIN_POSITIVE, f64::MAX, 1.0e16];
    if a.under(2) == 0 {
        EDGES[a.under(EDGES.len())]
    } else {
        let r = f64::from_bits(a.next());
        if r.is_finite() { r } else { 0.5 }
    }
}

/// Un texte UTF-8 avec ce qui demande un échappement en JSON.
fn random_text(a: &mut Random) -> String {
    const CHARS: [char; 16] =
        ['a', 'Z', '0', ' ', '"', '\\', '/', '\n', '\t', '\u{1}', '\u{1f}', 'é', '€', '😀', '\u{7f}', '\u{ffff}'];
    let n = a.under(16);
    (0..n).map(|_| CHARS[a.under(CHARS.len())]).collect()
}

/// Une valeur au hasard, de profondeur 5 au plus. `for_json` : seulement ce que JSON garde tel quel (ni vecteurs, ni
/// octets hors de l'UTF-8, des clés de texte toutes différentes).
fn random_value(a: &mut Random, depth: u32, for_json: bool) -> ScriptValue {
    let leaves = if for_json { 5 } else { 8 };
    let choice = if depth >= 4 || a.under(3) != 0 { a.under(leaves) } else { leaves + a.under(2) };
    match (choice, for_json) {
        (0, _) => ScriptValue::Nil,
        (1, _) => ScriptValue::Boolean(a.under(2) == 1),
        (2, _) => ScriptValue::Integer(random_integer(a)),
        (3, _) => ScriptValue::Float(random_float(a)),
        (4, true) => ScriptValue::Text(random_text(a).into_bytes()),
        (4, false) => {
            let n = a.under(40);
            ScriptValue::Text(a.bytes(n))
        }
        (5, false) => ScriptValue::Vector2([random_float(a), random_float(a)]),
        (6, false) => ScriptValue::Vector3([random_float(a), random_float(a), random_float(a)]),
        (7, false) => ScriptValue::Vector4([random_float(a), random_float(a), random_float(a), random_float(a)]),
        (c, _) if c == leaves => {
            let n = a.under(20);
            ScriptValue::List((0..n).map(|_| random_value(a, depth + 1, for_json)).collect())
        }
        _ => {
            let n = a.under(20);
            let mut pairs = Vec::with_capacity(n);
            for i in 0..n {
                let key = if for_json {
                    ScriptValue::Text(format!("k{i}_{}", random_text(a)).into_bytes())
                } else if a.under(2) == 0 {
                    ScriptValue::Integer(random_integer(a))
                } else {
                    let m = a.under(12);
                    ScriptValue::Text(a.bytes(m))
                };
                pairs.push((key, random_value(a, depth + 1, for_json)));
            }
            ScriptValue::Table(pairs)
        }
    }
}

/// Abîme une entrée : bits retournés, coupures, octets ajoutés, longueurs gonflées, morceaux recopiés.
fn mutate(a: &mut Random, mut o: Vec<u8>) -> Vec<u8> {
    const BYTES: [u8; 12] = [0x00, 0x7f, 0x80, 0xff, 0xc1, 0xc7, 0xdc, 0xdd, 0xde, 0xdf, 0xdb, b'"'];
    for _ in 0..1 + a.under(4) {
        match a.under(6) {
            0 if !o.is_empty() => {
                let i = a.under(o.len());
                o[i] ^= 1 << a.under(8);
            }
            1 if !o.is_empty() => {
                let n = a.under(o.len());
                o.truncate(n);
            }
            2 => {
                let i = a.under(o.len() + 1);
                let x = a.next() as u8;
                o.insert(i, x);
            }
            3 if !o.is_empty() => {
                let i = a.under(o.len());
                o[i] = BYTES[a.under(BYTES.len())];
            }
            4 if o.len() >= 2 && o.len() < 4096 => {
                let i = a.under(o.len());
                let j = i + a.under(o.len() - i);
                let chunk = o[i..j].to_vec();
                let k = a.under(o.len() + 1);
                o.splice(k..k, chunk);
            }
            _ => {
                let i = a.under(o.len() + 1);
                o.splice(i..i, [0xff, 0xff, 0xff, 0xff]);
            }
        }
    }
    o
}

/// Deux valeurs égales, un entier valant le réel qui tombe juste (JSON écrit `1e16` sans virgule).
fn numbers_same(a: &ScriptValue, b: &ScriptValue) -> bool {
    match (a, b) {
        (ScriptValue::Integer(i), ScriptValue::Float(r)) | (ScriptValue::Float(r), ScriptValue::Integer(i)) => *i as f64 == *r,
        (ScriptValue::List(x), ScriptValue::List(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| numbers_same(p, q)),
        (ScriptValue::Table(x), ScriptValue::Table(y)) => {
            x.len() == y.len()
                && x.iter().zip(y).all(|((k1, v1), (k2, v2))| numbers_same(k1, k2) && numbers_same(v1, v2))
        }
        _ => a == b,
    }
}

/// Le processus d'essai borné : un objet de travail de Windows plafonne la mémoire qu'il engage, et le tue quand il se
/// ferme ; ses compteurs disent ce qu'il a engagé et écrit.
#[cfg(windows)]
mod bounded {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;

    #[repr(C)]
    #[derive(Default)]
    struct Base {
        time_per_process: i64,
        work_time: i64,
        flags: u32,
        min_together: usize,
        max_together: usize,
        active_process: u32,
        affinity: usize,
        priority: u32,
        class: u32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct Extent {
        base: Base,
        outputs_inputs: [u64; 6],
        memory_per_process: usize,
        memory_work: usize,
        peak_per_process: usize,
        work_peak: usize,
    }

    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        size: u32,
        faults: u32,
        peak_resident: usize,
        resident: usize,
        peak_page: usize,
        page: usize,
        peak_page_non: usize,
        non_page: usize,
        engagement: usize,
        peak_engagement: usize,
    }

    const LIMIT_MEMORY_PROCESS: u32 = 0x0000_0100;
    const KILL_TO_CLOSING: u32 = 0x0000_2000;
    const EXTENT_INFORMATION: i32 = 9;

    // (`limits.rs` déclare aussi `K32GetProcessMemoryInfo`, avec sa propre structure.)
    #[allow(clashing_extern_declarations)]
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateJobObjectW(attributes: *const c_void, name: *const u16) -> *mut c_void;
        fn SetInformationJobObject(work: *mut c_void, class: i32, information: *const c_void, size: u32) -> i32;
        fn QueryInformationJobObject(
            work: *mut c_void,
            class: i32,
            information: *mut c_void,
            size: u32,
            returned: *mut u32,
        ) -> i32;
        fn AssignProcessToJobObject(work: *mut c_void, process: *mut c_void) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
        fn GetCurrentProcess() -> *mut c_void;
        fn K32GetProcessMemoryInfo(process: *mut c_void, counters: *mut Counters, size: u32) -> i32;
        fn GetProcessIoCounters(process: *mut c_void, counters: *mut [u64; 6]) -> i32;
    }

    pub(super) struct Work(*mut c_void);

    impl Work {
        /// Met `child` dans un objet de travail : il ne peut pas engager plus de `memory` octets.
        pub(super) fn bound(child: &std::process::Child, memory: usize) -> Option<Work> {
            // SAFETY: des appels de Windows sur une poignée créée ici et sur celle de l'enfant, vivant.
            unsafe {
                let t = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if t.is_null() {
                    return None;
                }
                let mut info = Extent::default();
                info.base.flags = LIMIT_MEMORY_PROCESS | KILL_TO_CLOSING;
                info.memory_per_process = memory;
                let size = size_of::<Extent>() as u32;
                let ok = SetInformationJobObject(t, EXTENT_INFORMATION, (&raw const info).cast(), size) != 0
                    && AssignProcessToJobObject(t, child.as_raw_handle().cast()) != 0;
                if !ok {
                    CloseHandle(t);
                    return None;
                }
                Some(Work(t))
            }
        }

        /// Le plus haut engagement de mémoire du processus, en octets.
        pub(super) fn peak(&self) -> usize {
            let mut info = Extent::default();
            let size = size_of::<Extent>() as u32;
            // SAFETY: la poignée vit tant que `self`, la structure a la forme attendue par Windows.
            let ok = unsafe {
                QueryInformationJobObject(self.0, EXTENT_INFORMATION, (&raw mut info).cast(), size, std::ptr::null_mut())
            };
            if ok != 0 { info.peak_per_process } else { 0 }
        }
    }

    impl Drop for Work {
        fn drop(&mut self) {
            // SAFETY: la poignée a été créée par `bound` et n'est fermée qu'ici.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }

    /// Le plus haut engagement de mémoire du processus courant, en octets.
    pub(super) fn engage_peak() -> usize {
        let mut c = Counters { size: size_of::<Counters>() as u32, ..Counters::default() };
        // SAFETY: la pseudo-poignée du processus courant et une structure de la taille annoncée.
        let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &raw mut c, c.size) };
        if ok != 0 { c.peak_engagement } else { 0 }
    }

    /// Les octets écrits par le processus courant depuis son départ (fichiers, tubes).
    pub(super) fn written_bytes() -> u64 {
        let mut c = [0u64; 6];
        // SAFETY: la pseudo-poignée du processus courant et six compteurs, la forme de IO_COUNTERS.
        let ok = unsafe { GetProcessIoCounters(GetCurrentProcess(), &raw mut c) };
        if ok != 0 { c[4] } else { 0 }
    }
}

#[cfg(not(windows))]
mod bounded {
    pub(super) struct Work;

    impl Work {
        pub(super) fn bound(_child: &std::process::Child, _memory: usize) -> Option<Work> {
            None
        }

        pub(super) fn peak(&self) -> usize {
            0
        }
    }

    pub(super) fn engage_peak() -> usize {
        0
    }

    pub(super) fn written_bytes() -> u64 {
        0
    }
}

/// Lance l'essai `name` de ce module dans un processus à part, borné à `delay` et à `memory` octets engagés, et attend
/// sa fin. Rend vrai dans l'enfant : c'est là que le corps de l'essai tourne.
fn in_child(name: &str, delay: Duration, memory: usize) -> bool {
    const CHILD: &str = "MACCA_TEST_CHILD";
    if std::env::var(CHILD).is_ok_and(|v| v == name) {
        return true;
    }
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--include-ignored", "--exact", &format!("{}::{name}", module_path!().split_once("::").unwrap().1), "--nocapture", "--test-threads=1"])
        .env(CHILD, name)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let work = bounded::Work::bound(&child, memory);
    let read = |stream: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut s = Vec::new();
            if let Some(mut f) = stream {
                let _ = f.read_to_end(&mut s);
            }
            s
        })
    };
    let output = read(child.stdout.take().map(|f| Box::new(f) as Box<dyn Read + Send>));
    let errors = read(child.stderr.take().map(|f| Box::new(f) as Box<dyn Read + Send>));
    let start = Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait().unwrap() {
            break Some(s);
        }
        if start.elapsed() > delay * 4 {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let duration = start.elapsed();
    let peak = work.as_ref().map_or(0, bounded::Work::peak) >> 20;
    drop(work);
    let mut text = String::from_utf8_lossy(&output.join().unwrap_or_default()).into_owned();
    text.push_str(&String::from_utf8_lossy(&errors.join().unwrap_or_default()));
    let end_start = text.char_indices().rev().nth(4000).map_or(0, |(i, _)| i);
    let end = &text[end_start..];
    match status {
        None => panic!("{name} : pas fini en {delay:?} (boucle sans fin ?), pic de mémoire {peak} Mo\n{end}"),
        Some(s) if !s.success() => {
            panic!("{name} : échec dans son processus ({s}) après {duration:?}, pic {peak} Mo sur {} permis\n{end}", memory >> 20)
        }
        Some(_) => {
            // Un nom périmé ne lance rien et sort quand même en succès.
            assert!(text.contains("1 passed"), "{name} : aucun essai lancé dans son processus\n{end}");
            println!("{name} : fini en {duration:?}, pic de mémoire {peak} Mo");
            false
        }
    }
}

fn found(root: &Path, name: &str) -> Found {
    Found { name: name.to_owned(), folder: root.join(name), categories: vec![] }
}

fn write(root: &Path, path: &str, text: &str) {
    crate::manifest::tests::write(root, path, text);
}

// ---------------------------------------------------------------------------------------------------------------
// msgpack (les arguments des événements réseau, l'état global).

/// Des valeurs au hasard font l'aller-retour ; des octets au hasard ou abîmés ne font ni paniquer ni traîner.
#[test]
fn random_inputs_msgpack() {
    let mut a = Random(0x6d73_6770_6b00_0001);
    let mut corpus = Vec::new();
    for _ in 0..2000 {
        let v = random_value(&mut a, 0, false);
        let mut o = Vec::new();
        msgpack::encode(&v, &mut o).unwrap();
        assert_eq!(msgpack::decode(&o), Ok(v));
        corpus.push(o);
    }
    for i in 0..20_000 {
        let bytes = match i % 4 {
            0 => {
                let n = a.under(48);
                a.bytes(n)
            }
            1 | 2 => {
                let base = corpus[a.under(corpus.len())].clone();
                mutate(&mut a, base)
            }
            _ => {
                let mut o = corpus[a.under(corpus.len())].clone();
                o.extend_from_slice(&corpus[a.under(corpus.len())]);
                mutate(&mut a, o)
            }
        };
        let start = Effort::start();
        let _ = msgpack::decode(&bytes);
        let _ = msgpack::decode_sequence(&bytes);
        let _ = msgpack::decode_arguments(&bytes);
        assert!(start.spent() < Duration::from_millis(200), "{} octets : {:?}", bytes.len(), start.spent());
    }
}

/// Un en-tête qui annonce n éléments, à chacun des cent niveaux permis, ne fait pas réserver n places d'avance.
#[test]
fn bounded_reserve_msgpack() {
    if !in_child("bounded_reserve_msgpack", Duration::from_secs(30), 1 << 30) {
        return;
    }
    let size = 32 << 10;
    let mut o = Vec::with_capacity(size);
    for level in 0..100 {
        let rest = size - (o.len() + 5);
        if level % 2 == 0 {
            o.push(0xdd);
            o.extend((rest as u32).to_be_bytes());
        } else {
            o.push(0xdf);
            o.extend(((rest / 2) as u32).to_be_bytes());
        }
    }
    o.resize(size, 0);
    let before = bounded::engage_peak();
    let read = msgpack::decode(&o);
    let engage = bounded::engage_peak().saturating_sub(before);
    assert!(read.is_err());
    assert!(engage < 16 << 20, "{} Mo engagés pour {} Kio lus", engage >> 20, size >> 10);
}

// ---------------------------------------------------------------------------------------------------------------
// JSON (`json.decode` des scripts, les valeurs gardées).

/// Des valeurs au hasard font l'aller-retour ; des textes au hasard ou abîmés ne font ni paniquer ni traîner.
#[test]
fn random_inputs_json() {
    let mut a = Random(0x6a73_6f6e_0000_0001);
    let mut corpus = Vec::new();
    for _ in 0..2000 {
        let v = random_value(&mut a, 0, true);
        let text = json::encode(&v, json::Options::default()).unwrap();
        let reread = json::decode(text.as_bytes()).unwrap_or_else(|e| panic!("{e} : {text}"));
        assert!(numbers_same(&v, &reread), "{text}");
        let indented = json::encode(&v, json::Options { indented: true, sorted_keys: true }).unwrap();
        assert!(json::decode(indented.as_bytes()).is_ok(), "{indented}");
        corpus.push(text.into_bytes());
    }
    const CHUNKS: [&str; 16] = [
        "{", "}", "[", "]", ",", ":", "\"a\"", "\"\\u00e9\"", "\"\\ud83d\"", "-", "1e999", "0.5", "true", "null", " ",
        "\"\\",
    ];
    for i in 0..20_000 {
        let bytes: Vec<u8> = match i % 3 {
            0 => {
                let n = a.under(24);
                (0..n).flat_map(|_| CHUNKS[a.under(CHUNKS.len())].bytes()).collect()
            }
            1 => {
                let base = corpus[a.under(corpus.len())].clone();
                mutate(&mut a, base)
            }
            _ => {
                let n = a.under(64);
                a.bytes(n)
            }
        };
        let start = Effort::start();
        let _ = json::decode(&bytes);
        assert!(start.spent() < Duration::from_millis(200), "{} octets : {:?}", bytes.len(), start.spent());
    }
}

/// Nombres extrêmes, UTF-8 invalide, demi-codets seuls, octets nuls, profondeur, clés répétées.
#[test]
fn json_limit_cases() {
    assert!(matches!(json::decode(b"1e999"), Ok(ScriptValue::Float(r)) if r.is_infinite()));
    assert!(matches!(json::decode(b"-1e999"), Ok(ScriptValue::Float(r)) if r.is_infinite()));
    assert_eq!(json::decode(b"-9223372036854775808"), Ok(ScriptValue::Integer(i64::MIN)));
    assert_eq!(json::decode(b"1e-400"), Ok(ScriptValue::Float(0.0)));
    for wrong in ["-", "--1", "1..2", "+1", ".5", "0x10", "1e", "NaN", "Infinity", "\"\\u12\"", "\"\\uzzzz\""] {
        assert!(json::decode(wrong.as_bytes()).is_err(), "{wrong} accepté");
    }
    // Un nombre de cent mille chiffres : lu vite, comme l'infini.
    let long = "9".repeat(100_000);
    let start = Effort::start();
    assert!(matches!(json::decode(long.as_bytes()), Ok(ScriptValue::Float(r)) if r.is_infinite()));
    assert!(start.spent() < Duration::from_millis(500), "{:?}", start.spent());
    // Des octets hors de l'UTF-8 dans un texte : gardés tels quels (un texte de Lua est fait d'octets).
    assert_eq!(json::decode(b"\"\xff\xfe\""), Ok(ScriptValue::Text(vec![0xff, 0xfe])));
    // Un demi-codet seul devient le caractère de remplacement ; un octet nul passe.
    assert_eq!(json::decode(br#""\ud800x""#), Ok(ScriptValue::Text("\u{fffd}x".as_bytes().to_vec())));
    assert_eq!(json::decode(br#""a\u0000b""#), Ok(ScriptValue::Text(vec![b'a', 0, b'b'])));
    // Cent niveaux passent, au-delà c'est refusé.
    let cent = format!("{}{}", "[".repeat(100), "]".repeat(100));
    assert!(json::decode(cent.as_bytes()).is_ok());
    let too_many = format!("{}{}", "[".repeat(102), "]".repeat(102));
    assert!(json::decode(too_many.as_bytes()).is_err());
    // Une clé répétée : la dernière gagne, à sa place.
    let v = json::decode(br#"{"a":1,"b":2,"a":3}"#).unwrap();
    assert_eq!(v, ScriptValue::Table(vec![("b".into(), 2.into()), ("a".into(), 3.into())]));
}

/// Cet appel de Rust, que la garde ne peut pas couper, lit des textes venus des joueurs.
#[test]
fn json_keys_many_in_time_linear() {
    let mut text = String::from("{");
    for i in 0..32_000 {
        if i != 0 {
            text.push(',');
        }
        text.push_str(&format!("\"k{i}\":{i}"));
    }
    // Chaque clé une seconde fois : la dernière gagne, toujours en temps linéaire.
    for i in 0..32_000 {
        text.push_str(&format!(",\"k{i}\":{}", -i));
    }
    text.push('}');
    let start = Effort::start();
    let v = json::decode(text.as_bytes()).unwrap();
    let duration = start.spent();
    let ScriptValue::Table(pairs) = v else { panic!("pas une table") };
    assert_eq!(pairs.len(), 32_000);
    assert_eq!(pairs[5], ("k5".into(), (-5).into()));
    assert!(duration < Duration::from_millis(1500), "{duration:?}");
}

// ---------------------------------------------------------------------------------------------------------------
// La copie des valeurs d'un état Lua (événements, exports, json, msgpack, état global, manifestes).

/// `t = {t, t}` quarante fois : la copie, en Rust hors de la limite de l'état et de la garde, s'arrête sur une erreur.
#[test]
fn copy_shared_bounded_graph() {
    if !in_child("copy_shared_bounded_graph", Duration::from_secs(60), 1 << 30) {
        return;
    }
    let mut b = Bench::new();
    b.simple(
        "sp-graphe",
        "",
        r#"
        local t = {}
        for i = 1, 40 do t = { t, t } end
        print('json', pcall(json.encode, t))
        print('etat', pcall(function() GlobalState.graphe = t end))
        print('evenement', pcall(TriggerClientEvent, 'sp-graphe:x', -1, t))
        "#,
    );
    b.launch();
    let l = b.text();
    for what in ["json", "etat", "evenement"] {
        assert!(l.contains(&format!("{what}\tfalse")), "{what} : {l}");
    }
}

/// Le même partage dans la table qui suit une déclaration d'un manifeste (`key 'value' { … }`).
#[test]
fn manifest_shared_bounded_table() {
    if !in_child("manifest_shared_bounded_table", Duration::from_secs(60), 1 << 30) {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let t = found(d.path(), "sp-a");
    let code = "local t = {} for i = 1, 40 do t = { t, t } end\nextra 'x' (t)\n";
    assert!(interpreter(&t, &[], code).is_err());
}

// ---------------------------------------------------------------------------------------------------------------
// La garde : un script qui ne rend pas la main est coupé, lui seul.

/// Monte un serveur avec une voisine qui compte ses tours et une ressource `sp-hostile` ; la garde à 100 ms. Rend
/// le banc lancé, et le compte de calcul pris avant.
fn guard_bench(hostile: &str) -> (Bench, Effort) {
    let effort = Effort::start();
    let mut b = Bench::with_clock(Clock::real());
    b.settings.guard = Duration::from_millis(100);
    b.settings.server_budget = Duration::ZERO;
    b.settings.client_budget = Duration::ZERO;
    b.simple("sp-voisine", "", "N = 0\nCreateThread(function() while true do N += 1 Wait(0) end end)");
    b.simple("sp-hostile", "", hostile);
    b.launch();
    (b, effort)
}

/// La voisine avance encore, la coupure est écrite, et elle n'a pas traîné : en calcul, jamais à l'heure du PC.
fn continue_neighbor((b, effort): &(Bench, Effort)) {
    let before: i64 = b.server_side("sp-voisine", "return N");
    for _ in 0..5 {
        std::thread::sleep(Duration::from_millis(2));
        b.round();
    }
    let after: i64 = b.server_side("sp-voisine", "return N");
    assert!(after > before, "la voisine ne tourne plus ({before} puis {after})");
    let l = b.text();
    assert!(l.contains("script interrupted"), "{l}");
    assert!(effort.spent() < Duration::from_secs(10), "{:?} de calcul pour l'arrêter", effort.spent());
}

#[test]
fn guard_loop_in_thread() {
    if !in_child("guard_loop_in_thread", Duration::from_secs(30), 512 << 20) {
        return;
    }
    let b = guard_bench("CreateThread(function() while true do end end)");
    continue_neighbor(&b);
}

/// La ressource ne démarre pas, le serveur continue.
#[test]
fn guard_loop_in_body() {
    if !in_child("guard_loop_in_body", Duration::from_secs(30), 512 << 20) {
        return;
    }
    let b = guard_bench("while true do end");
    continue_neighbor(&b);
}

/// Une boucle dans une coroutine que le script reprend lui-même : la coupure rend la main au moteur, pas au script.
#[test]
fn script_coroutine_guard() {
    if !in_child("script_coroutine_guard", Duration::from_secs(30), 512 << 20) {
        return;
    }
    let b = guard_bench(
        r#"
        CreateThread(function()
            while true do
                local co = coroutine.create(function() while true do end end)
                coroutine.resume(co)
            end
        end)
        "#,
    );
    continue_neighbor(&b);
}

/// Là où la main ne peut pas être retirée, l'erreur de la garde n'est pas rattrapée pour toujours.
#[test]
fn guard_call_protected_in_body() {
    if !in_child("guard_call_protected_in_body", Duration::from_secs(30), 512 << 20) {
        return;
    }
    let b = guard_bench("while true do pcall(function() while true do end end) end");
    continue_neighbor(&b);
}

/// La même, sous le comparateur d'un tri, dans un fil.
#[test]
fn guard_protected_call_under_sort() {
    if !in_child("guard_protected_call_under_sort", Duration::from_secs(30), 512 << 20) {
        return;
    }
    let b = guard_bench(
        r#"
        CreateThread(function()
            while true do pcall(table.sort, { 3, 2, 1 }, function() while true do end end) end
        end)
        "#,
    );
    continue_neighbor(&b);
}

/// Dans les deux cas, la voisine continue.
#[test]
fn recursion_and_memory_stop_at_their_limits() {
    if !in_child("recursion_and_memory_stop_at_their_limits", Duration::from_secs(60), 1 << 30) {
        return;
    }
    let mut b = Bench::with_clock(Clock::real());
    b.settings.memory_max = 32 << 20;
    b.settings.server_budget = Duration::ZERO;
    b.simple("sp-voisine", "", "N = 0\nCreateThread(function() while true do N += 1 Wait(0) end end)");
    b.simple(
        "sp-hostile",
        "",
        r#"
        CreateThread(function() local function f(n) return f(n + 1) + 1 end f(1) end)
        CreateThread(function() local t = {} while true do t[#t + 1] = string.rep('x', 100000) .. #t end end)
        CreateThread(function() local function f() pcall(f) end f() end)
        "#,
    );
    b.launch();
    let before: i64 = b.server_side("sp-voisine", "return N");
    b.rounds(3);
    assert!(b.server_side::<i64>("sp-voisine", "return N") > before);
    let l = b.text();
    assert!(l.contains("stack overflow"), "{l}");
    assert!(l.contains("not enough memory"), "{l}");
}

/// Le serveur ne s'emballe pas et ne déborde pas sa pile.
#[test]
fn restart_self_during_startup() {
    if !in_child("restart_self_during_startup", Duration::from_secs(60), 1 << 30) {
        return;
    }
    let mut b = Bench::new();
    b.simple("sp-voisine", "", "N = 1");
    b.simple("sp-boucle", "", "ExecuteCommand('restart sp-boucle')");
    b.launch();
    assert_eq!(b.server_side::<i64>("sp-voisine", "return N"), 1);
    let l = b.text();
    assert!(l.contains("sp-boucle is already starting"), "{l}");
}

/// Le serveur tient, la mémoire revient.
#[test]
fn restarts_in_loop_from_thread() {
    if !in_child("restarts_in_loop_from_thread", Duration::from_secs(60), 1 << 30) {
        return;
    }
    let mut b = Bench::new();
    b.simple("sp-voisine", "", "N = 0\nCreateThread(function() while true do N += 1 Wait(0) end end)");
    b.simple("sp-boucle", "", "CreateThread(function() Wait(0) ExecuteCommand('restart sp-boucle') end)");
    b.launch();
    for _ in 0..300 {
        b.advance(1);
    }
    assert!(b.server_side::<i64>("sp-voisine", "return N") > 250);
    let n = b.server.as_ref().unwrap().engine().active_resources().len();
    assert_eq!(n, 2);
}

// ---------------------------------------------------------------------------------------------------------------
// Ce qui vit hors de l'état Lua d'une ressource, donc hors de sa limite de mémoire.

/// L'état global vit en Rust, hors de la limite de mémoire de l'état qui l'écrit, et chaque joueur qui arrive reçoit tout : il a un plafond, dit au script qui le dépasse.
#[test]
fn bounded_global_state() {
    if !in_child("bounded_global_state", Duration::from_secs(60), 1 << 30) {
        return;
    }
    let mut b = Bench::new();
    b.settings.state_max = 8 << 20;
    b.simple(
        "sp-etat",
        "",
        r#"
        RegisterCommand('remplir', function()
            local morceau = string.rep('x', 100000)
            local ecrites = 0
            for i = 1, 200 do
                if not pcall(function() GlobalState['cle' .. i] = morceau end) then break end
                ecrites = i
            end
            print('ecrites', ecrites)
        end)
        "#,
    );
    b.launch();
    b.server_command("remplir");
    // 200 fois 100 Ko : 20 Mo, plus que la limite de 8 Mo.
    let l = b.text();
    assert!(l.contains("ecrites\t83"), "{l}");
}

/// Une convar répliquée part chez chaque joueur, et chez chaque nouveau venu. Trop longue, elle n'arrive chez personne : une erreur pour le script qui la pose, et le nom de
/// celle d'un fichier de réglages à la console du serveur, qui la garde pour lui.
#[test]
fn bounded_replicated_convar() {
    let mut b = Bench::new();
    b.write("resources.cfg", &format!("setr longue {}\nsetr juste {}\nensure sp-c\n", "y".repeat(20_000), "z".repeat(16_384)));
    b.resource(
        "sp-c",
        "client_script 'cl.lua'\nserver_script 'sv.lua'",
        &[("cl.lua", "X = 1"), ("sv.lua", "RegisterCommand('poser', function() print('pose', pcall(SetConvarReplicated, 'grosse', string.rep('x', 1000000))) end)")],
    );
    b.launch();
    b.server_command("poser");
    b.rounds(2);
    let l = b.text();
    assert!(l.contains("pose\tfalse") && l.contains("convar 'grosse': 1000000 bytes, the players do not receive it (maximum 16384)"), "{l}");
    assert_eq!(l.matches("convar 'longue': 20000 bytes, the players do not receive it (maximum 16384)").count(), 1, "{l}");
    let sizes = "return #GetConvar('grosse', '') .. ' ' .. #GetConvar('longue', '') .. ' ' .. #GetConvar('juste', '')";
    assert_eq!((b.client_side::<String>("sp-c", sizes).as_str(), b.server_side::<String>("sp-c", sizes).as_str()), ("0 0 16384", "0 20000 16384"));
}

/// What the scripts of the server send in one turn.
#[test]
#[ignore = "planned: a limit for the scripts of the server itself"]
fn bounded_burst_to_players() {
    if !in_child("bounded_burst_to_players", Duration::from_secs(120), 768 << 20) {
        return;
    }
    let mut b = Bench::new();
    b.simple(
        "sp-rafale",
        "RegisterNetEvent('sp-rafale:x', function() end)",
        r#"
        RegisterCommand('rafale', function()
            local gros = string.rep('y', 100000)
            for i = 1, 10000 do TriggerClientEvent('sp-rafale:x', -1, gros) end
        end)
        "#,
    );
    b.launch();
    b.server_command("rafale");
    b.rounds(2);
}

// ---------------------------------------------------------------------------------------------------------------
// Les valeurs gardées (KVP).

/// L'écriture se fait en fond et groupée (`kvp.rs`) : N clés posées ne réécrivent pas le fichier N fois.
#[test]
fn linear_writes_kvp() {
    if !in_child("linear_writes_kvp", Duration::from_secs(120), 512 << 20) {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let kvp = Kvp::new(Some(d.path().to_path_buf()));
    let value = "v".repeat(100);
    let before = bounded::written_bytes();
    for i in 0..600 {
        kvp.place("sp-a", &format!("cle:{i:05}"), KvpValue::Text(value.clone())).unwrap();
    }
    kvp.clear("sp-a").unwrap();
    let written = bounded::written_bytes() - before;
    let total: u64 = std::fs::read_dir(d.path()).unwrap().flatten().map(|e| e.metadata().map_or(0, |m| m.len())).sum();
    assert!(written <= 16 * total + (1 << 20), "{} Ko écrits pour {} Ko gardés", written >> 10, total >> 10);
}

#[test]
fn kvp_unreadable_file_set_aside() {
    let d = tempfile::tempdir().unwrap();
    let damaged: &[u8] = b"{\"cle\": [\"s\", \"valeur\"";
    std::fs::write(d.path().join("sp-a.json"), damaged).unwrap();
    let kvp = Kvp::new(Some(d.path().to_path_buf()));
    assert_eq!(kvp.read("sp-a", "cle"), None);
    kvp.place("sp-a", "neuve", KvpValue::Integer(1)).unwrap();
    let guards: Vec<_> = std::fs::read_dir(d.path())
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().contains("illisible"))
        .collect();
    assert_eq!(guards.len(), 1, "{guards:?}");
    assert_eq!(std::fs::read(guards[0].path()).unwrap(), damaged);
    kvp.clear("sp-a").unwrap();
    assert_eq!(Kvp::new(Some(d.path().to_path_buf())).read("sp-a", "neuve"), Some(KvpValue::Integer(1)));
}

// ---------------------------------------------------------------------------------------------------------------
// Les manifestes et le dossier des ressources.

/// Du code au hasard dans un manifeste : une erreur ou des déclarations, jamais une panique ni une attente.
#[test]
fn random_inputs_manifest() {
    const CHUNKS: [&str; 20] = [
        "client_script ", "'a.lua'", "{ 'x', 'y' }", "files ", "'**/*'", "(", ")", "{", "}", "\n", "local t = {}",
        "t = { t, t }", "for i = 1, 3 do ", " end", "string.rep('x', 10)", "..", "@autre/x.lua", "'../x'", "nil", ";",
    ];
    let d = tempfile::tempdir().unwrap();
    write(d.path(), "sp-a/a.lua", "");
    let t = found(d.path(), "sp-a");
    let mut a = Random(0x6d61_6e69_6665_7374);
    for _ in 0..1500 {
        let n = a.under(16);
        let code: String = (0..n).map(|_| CHUNKS[a.under(CHUNKS.len())]).collect();
        let start = Effort::start();
        let _ = interpreter(&t, &[], &code);
        assert!(start.spent() < Duration::from_secs(3), "{code:?} : {:?}", start.spent());
    }
}

#[test]
fn manifest_motif_in_time_linear() {
    if !in_child("manifest_motif_in_time_linear", Duration::from_secs(20), 256 << 20) {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let name = format!("{}.lua", "a".repeat(60));
    write(d.path(), &format!("sp-a/{name}"), "");
    let motif = format!("{}*b.lua", "*a".repeat(16));
    let t = found(d.path(), "sp-a");
    let start = Effort::start();
    let m = interpreter(&t, &[], &format!("client_script '{motif}'\nclient_script '*a*.lua'\n")).unwrap();
    assert!(start.spent() < Duration::from_secs(2), "{:?}", start.spent());
    assert_eq!(m.scripts_client.len(), 1);
}

/// Dix `**` de suite contre 24 dossiers imbriqués, ou des `**/d` répétés.
#[test]
fn manifest_double_bounded_star() {
    if !in_child("manifest_double_bounded_star", Duration::from_secs(30), 256 << 20) {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let deep = vec!["d"; 24].join("/");
    write(d.path(), &format!("sp-a/{deep}/x.lua"), "");
    let t = found(d.path(), "sp-a");
    for motif in ["**/".repeat(10) + "*.lua", "**/d/".repeat(8) + "**/*.lua"] {
        let start = Effort::start();
        let m = interpreter(&t, &[], &format!("client_script '{motif}'")).unwrap();
        assert!(start.spent() < Duration::from_secs(3), "{motif} : {:?}", start.spent());
        assert_eq!(m.scripts_client.len(), 1, "{motif}");
    }
}

/// Une jonction de dossier qui boucle (un lien vers un dossier parent) ne doit faire ni boucle sans fin ni
/// débordement de pile : ni dans `**`, ni dans les catégories `[…]`.
#[cfg(windows)]
#[test]
fn junctions_in_loop() {
    if !in_child("junctions_in_loop", Duration::from_secs(30), 512 << 20) {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    write(d.path(), "[cat]/sp-a/fxmanifest.lua", "client_script 'client/**/*.lua'\n");
    write(d.path(), "[cat]/sp-a/client/x.lua", "");
    let junction = |link: &Path, target: &Path| {
        let ok = Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .stdout(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        assert!(ok, "mklink /J {}", link.display());
    };
    // Deux jonctions vers le même parent à chaque niveau : Windows borne une boucle à 63 jonctions par chemin, mais
    // deux boucles croisées font 2^63 chemins.
    let client = d.path().join("[cat]").join("sp-a").join("client");
    for name in ["boucle1", "boucle2"] {
        junction(&client.join(name), &client);
    }
    for name in ["[encore1]", "[encore2]"] {
        junction(&d.path().join("[cat]").join(name), &d.path().join("[cat]"));
    }
    let start = Effort::start();
    let c = Catalog::read(d.path());
    assert!(start.spent() < Duration::from_secs(5), "{:?}", start.spent());
    let m = c.manifest("sp-a").expect("sp-a lue");
    assert_eq!(m.scripts_client.len(), 1, "{:?}", &m.scripts_client[..m.scripts_client.len().min(3)]);
    assert!(c.notes.is_empty(), "{:?}", &c.notes[..c.notes.len().min(3)]);
}

#[test]
fn bounded_declarations_manifest() {
    if !in_child("bounded_declarations_manifest", Duration::from_secs(60), 768 << 20) {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let t = found(d.path(), "sp-a");
    let code = "local s = string.rep('x', 1048576)\nfor i = 1, 4096 do cle(s) end\n";
    assert!(interpreter(&t, &[], code).is_err());
}

/// Un manifeste qui commence par un octet de 0 à 8 est lu comme du texte, donc refusé : Luau ne vérifie pas le code
/// compilé.
#[test]
fn manifest_never_read_as_compiled_code() {
    if !in_child("manifest_never_read_as_compiled_code", Duration::from_secs(60), 512 << 20) {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let t = found(d.path(), "sp-a");
    let mut a = Random(0x6279_7465_636f_6465);
    for first in 0u8..9 {
        for _ in 0..64 {
            let n = 16 + a.under(400);
            let mut code = vec![first];
            code.extend(a.bytes(n));
            let text = String::from_utf8_lossy(&code).into_owned();
            assert!(interpreter(&t, &[], &text).is_err(), "premier octet {first}");
        }
    }
    // L'entrée trouvée par l'épreuve (404 octets au hasard, le premier à 3), telle quelle.
    const FOUND: &str = concat!(
        "033e55be436e5758cd0865d13a46ecb694692ed1334c2e160695f6a99aa39b6345f2f3991e0eb03c54536ab4559e85c1c9ecca56",
        "1d84f91832fdcdf84376cec533ba28cca24f38c16be4dc50a8f9c2c5b1616aa46f901a97c060ed5c31d105516a406028483995ca",
        "a3a4bbf817a7a7fabb6a3a2e78b8756f88d308f468d071cdb8381a4b55d26da09e5dd1678cfcb5691b260d0da55cc7a4e0d6e79e",
        "9adc317172e7421cebc866a987fbdd62cfb1cd2e4ced87c252081b1dabf7e927bcf84df739a3f13aff2337c46db8a15207081bbf",
        "861bd764dcbda2bb41db4b694978831096680f46c36fa46ca92aac3059090e1cf51007d54e4b7f617bf3cc2ce59e039dff1aa068",
        "127a23e0c5db76b7cd4e92169ba88ea99e6361290f292f0ffaa45cdee38ff2df170db377eab62a24b6685066a3533b3240e76859",
        "2da5754ea9453b233bcddf1948db111a832f95b0a45ec46597c6a30a9296e25908919162580915239ad41f94cb47346240f7346f",
        "0eb003061cd5221faddc63f6db41af2ae4d34be275e5378bff6dff1572a8fe1cc18cb5ff86e0a9c5",
    );
    let bytes: Vec<u8> = (0..FOUND.len()).step_by(2).map(|i| u8::from_str_radix(&FOUND[i..i + 2], 16).unwrap()).collect();
    assert_eq!(bytes.len(), 404);
    assert!(interpreter(&t, &[], &String::from_utf8_lossy(&bytes)).is_err());
}

/// Des fichiers reçus d'un serveur, tirés au hasard (le client du multijoueur ne lit que cela).
struct RandomReceived(BTreeMap<String, Vec<(String, Vec<u8>)>>);

impl Files for RandomReceived {
    fn resources(&self) -> Vec<String> {
        self.0.keys().cloned().collect()
    }

    fn paths(&self, resource: &str) -> Vec<String> {
        self.0.get(resource).map(|v| v.iter().map(|(c, _)| c.clone()).collect()).unwrap_or_default()
    }

    fn read(&self, resource: &str, path: &str) -> Result<Option<Plain>, String> {
        let finds = self.0.get(resource).and_then(|v| v.iter().find(|(c, _)| c.eq_ignore_ascii_case(path)));
        Ok(finds.map(|(_, o)| Plain::new(o.clone())))
    }
}

/// Noms, chemins absurdes et manifestes au hasard, abîmés ou d'allure compilée : ni panique ni attente, et aucun
/// fichier retenu hors de la racine en mémoire.
#[test]
fn catalog_memory_random() {
    const NAMES: [&str; 11] = ["sp-a", "sp-b", "", ".cache", "[cat]", "a/b", "..", "c:", "x\u{1}", "SP-A", "é"];
    const PATHS: [&str; 14] = [
        "fxmanifest.lua", "FXMANIFEST.LUA", "cl.lua", "a/b/c.lua", "../x.lua", "a/../../y.lua", "/abs.lua", "c:/w.lua",
        "a\\b.lua", "", "a//b.lua", "web/index.html", "**", "a/b/c/d/e/f/g/h/i/j/k.lua",
    ];
    const CHUNKS: [&str; 12] = [
        "client_script ", "'cl.lua'", "'**/*.lua'", "'../x.lua'", "'@sp-b/cl.lua'", "files ", "{ 'web/*' }", "\n",
        "ui_page 'web/index.html'", "shared_script '*.lua'", "local t = {} ", "(",
    ];
    let mut a = Random(0x6d65_6d6f_6972_6500);
    for _ in 0..300 {
        let mut resources: BTreeMap<String, Vec<(String, Vec<u8>)>> = BTreeMap::new();
        for _ in 0..1 + a.under(4) {
            let name = NAMES[a.under(NAMES.len())].to_owned();
            let count = a.under(8);
            let mut files = Vec::new();
            for _ in 0..count {
                let path = PATHS[a.under(PATHS.len())].to_owned();
                let content: Vec<u8> = match a.under(4) {
                    0 => {
                        let n = a.under(64);
                        a.bytes(n)
                    }
                    1 => {
                        // L'allure du code compilé : un premier octet de 0 à 8.
                        let mut o = vec![a.under(9) as u8];
                        let n = a.under(64);
                        o.extend(a.bytes(n));
                        o
                    }
                    _ => {
                        let n = a.under(10);
                        (0..n).flat_map(|_| CHUNKS[a.under(CHUNKS.len())].bytes()).collect()
                    }
                };
                files.push((path, content));
            }
            resources.entry(name).or_default().extend(files);
        }
        let start = Effort::start();
        let c = Catalog::from_memory(Arc::new(RandomReceived(resources)));
        assert!(start.spent() < Duration::from_secs(2), "{:?}", start.spent());
        for m in c.manifests.values() {
            for s in m.shared_scripts.iter().chain(&m.scripts_client).chain(&m.files) {
                assert!(s.path.starts_with(ROOT_MEMORY), "{}", s.path.display());
            }
        }
    }
}

/// Les chemins donnés par un script ne sortent jamais du dossier de la ressource, quoi qu'on mélange.
#[test]
fn random_safe_paths() {
    const CHUNKS: [&str; 12] = [".", "..", "", "a", "b:", "C:", "\\", "/", "x/y", "...", " ", "é"];
    let mut a = Random(0x6368_656d_696e_7300);
    for _ in 0..20_000 {
        let n = a.under(8);
        let path: String = (0..n).map(|_| CHUNKS[a.under(CHUNKS.len())]).collect();
        if let Some(own) = path_on(&path) {
            assert!(!own.starts_with('/') && !own.contains(':'), "{path:?} → {own:?}");
            assert!(!own.split('/').any(|s| s == ".." || s.is_empty()), "{path:?} → {own:?}");
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Les cfg (server.cfg et ce qu'il fait lire).

/// Du texte au hasard dans `server.cfg` : des remarques, jamais une panique.
#[test]
fn random_inputs_cfg() {
    const CHUNKS: [&str; 16] = [
        "exec ", "ensure ", "set ", "setr ", "stop ", "\"", "\\\"", "#", "//", " ", "\t", "\n", "sp-a", "[cat]",
        "é😀", "autre.cfg",
    ];
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("autre.cfg"), "exec server.cfg\nexec autre.cfg\nset a b\n").unwrap();
    let catalog = Catalog::read(d.path());
    let mut a = Random(0x6366_6700_0000_0001);
    for _ in 0..5000 {
        let n = a.under(24);
        let text: String = (0..n).map(|_| CHUNKS[a.under(CHUNKS.len())]).collect();
        let c = Configuration::interpreter(&text, &catalog);
        let _ = (c.to_start(), c.convars());
    }
    // Un fichier qui n'est pas de l'UTF-8 : une remarque, pas d'arrêt.
    std::fs::write(d.path().join("server.cfg"), b"ensure sp-a\n\xff\xfe exec x\n").unwrap();
    let c = Configuration::read(&Catalog::read(d.path()));
    assert!(c.notes.iter().any(|r| r.contains("cannot read")), "{:?}", c.notes);
}

/// Trente lignes `exec` par fichier sur six niveaux : la pile des fichiers ouverts arrête les boucles, pas ce nombre.
#[test]
fn cfg_exec_in_fan_bounded() {
    if !in_child("cfg_exec_in_fan_bounded", Duration::from_secs(30), 512 << 20) {
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let names = ["server", "a", "b", "c", "d", "e", "f"];
    for pair in names.windows(2) {
        std::fs::write(d.path().join(format!("{}.cfg", pair[0])), format!("exec {}.cfg\n", pair[1]).repeat(30))
            .unwrap();
    }
    std::fs::write(d.path().join("f.cfg"), "set x 1\n").unwrap();
    let start = Effort::start();
    let c = Configuration::read(&Catalog::read(d.path()));
    assert!(start.spent() < Duration::from_secs(5), "{:?}", start.spent());
    assert!(c.notes.iter().any(|r| r.contains("exec")), "{:?}", &c.notes[..c.notes.len().min(3)]);
}

/// Un cfg démesuré est refusé avant d'être lu en mémoire.
#[test]
fn oversized_cfg_refuse() {
    let d = tempfile::tempdir().unwrap();
    let line = "set une_convar_de_remplissage \"valeur\"\n";
    std::fs::write(d.path().join("server.cfg"), line.repeat((9 << 20) / line.len())).unwrap();
    let c = Configuration::read(&Catalog::read(d.path()));
    assert!(c.convars().is_empty(), "{} convars lues", c.convars().len());
    assert!(c.notes.iter().any(|r| r.contains("too large")), "{:?}", c.notes);
}

// ---------------------------------------------------------------------------------------------------------------
// Ce qu'un joueur peut faire écrire au serveur, ou lui faire faire.

/// Des noms tous différents et longs : une ligne par joueur, le nom coupé et sans caractère de contrôle.
#[test]
fn refused_events_written_by_player() {
    let mut b = Bench::new();
    b.simple(
        "sp-a",
        r#"
        RegisterCommand('inonder', function()
            for i = 1, 300 do TriggerServerEvent(string.rep('n', 2000) .. i .. '\n2026-12-09 00:00:00 INFO faux', i) end
        end)
        "#,
        "",
    );
    b.launch();
    b.lines();
    b.command("inonder");
    b.rounds(2);
    let l = b.lines();
    assert!(l.len() <= 3, "{} lignes", l.len());
    assert!(l.iter().all(|x| x.len() < 600 && !x.contains('\n')), "{:?}", l.first().map(|x| x.len()));
}

/// La liste de droits refuse `stop`, `start`, `restart`, `ensure`, `refresh` et `set` à un joueur sans
/// `command.<name>` ; en solo, il garde tous les droits.
#[test]
fn commands_closed_administration_at_players() {
    let mut b = Bench::new();
    b.settings.all_rights = false;
    b.simple("sp-cible", "X = 1", "X = 1");
    b.launch();
    b.command("stop sp-cible");
    b.command("set une_convar 1");
    b.rounds(2);
    assert!(b.runs_side_server("sp-cible"));
    assert_eq!(b.server_side::<Option<String>>("sp-cible", "return GetConvar('une_convar', nil)"), None);
}

/// Un personnage simplifié par la distance : la native qui fermerait le jeu n'est pas appelée, rend faux, et la console le dit.
#[test]
fn a_sketch_of_a_ped_does_not_speak() {
    let mut b = Bench::new();
    b.simple("sp-a", "CreateThread(function() Passer = CreatePed(4, 'player_story000_00', 1.0, 2.0, 3.0, 0.0) end)", "");
    b.launch_client_alone();
    b.rounds(4);
    let speak = "return PlayPedAmbientSpeechNative(Passer, string.rep('\\0', 80))";
    let number = |name: &str| crate::natives::TableNatives::builtin().find(name).unwrap().id;
    let ids = [number("PlayPedAmbientSpeechNative"), number("IsPedMale")];
    let asked = |b: &Bench| b.host.calls().iter().filter(|c| ids.contains(&c.id)).count();
    b.client_side::<bool>("sp-a", speak);
    b.client_side::<bool>("sp-a", "return IsPedMale(Passer)");
    assert_eq!(asked(&b), 2, "entier, le jeu répond");
    // Une partie que ces natives ne lisent pas : rien ne change.
    b.host.sketches.lock().unwrap().insert([0x7E40_0001, 1], 1 << 0x46);
    b.client_side::<bool>("sp-a", "return IsPedMale(Passer)");
    assert_eq!(asked(&b), 1);
    b.host.sketches.lock().unwrap().insert([0x7E40_0001, 1], 1 << 0x12 | 1 << 0x14);
    assert!(!b.client_side::<bool>("sp-a", speak) && !b.client_side::<bool>("sp-a", "return IsPedMale(Passer)"));
    let text = b.text();
    assert_eq!(asked(&b), 0, "{text}");
    assert!(["PlayPedAmbientSpeechNative", "IsPedMale"].iter().all(|n| text.contains(&format!("{n}: left out, this ped is far away"))), "{text}");
}

/// Une voiture garée n'est qu'une ébauche : de même.
#[test]
fn a_parked_car_is_only_a_sketch() {
    let mut b = Bench::new();
    b.simple("sp-a", "CreateThread(function() Garee = CreateVehicle('vehicle_dominator_t1', 1.0, 2.0, 3.0, 0.0) end)", "");
    b.launch_client_alone();
    b.rounds(4);
    let number = crate::natives::TableNatives::builtin().find("SetVehicleHandbrake").unwrap().id;
    let braked = |b: &mut Bench| {
        let _ = b.host.calls();
        b.client_side::<bool>("sp-a", "SetVehicleHandbrake(Garee, true) return true");
        b.host.calls().iter().filter(|c| c.id == number).map(|c| [c.arguments[0], c.arguments[1]]).next()
    };
    let car = braked(&mut b).expect("entière, le jeu répond");
    b.host.sketches.lock().unwrap().insert(car, 1 << 0x0c);
    assert_eq!(braked(&mut b), None);
    let text = b.text();
    assert!(text.contains("SetVehicleHandbrake: left out, nobody uses this vehicle"), "{text}");
}

/// Une native qui échoue dans le jeu : son erreur arrive au script, avec sa ligne, et le reste continue.
#[test]
fn a_native_that_fails_in_the_game_is_an_error_of_the_script() {
    let mut b = Bench::new();
    b.simple("sp-a", "function Demander()\n    return IsPedMale(PlayerPedId())\nend", "");
    b.launch_client_alone();
    b.rounds(2);
    let number = crate::natives::TableNatives::builtin().find("IsPedMale").unwrap().id;
    b.host.refuses(number, "it failed inside the game");
    let said = b.client_side::<String>("sp-a", "local fine, why = pcall(Demander) return tostring(fine) .. ' ' .. tostring(why)");
    assert!(said.starts_with("false") && said.contains("cl.lua:2") && said.contains("IsPedMale: it failed inside the game"), "{said}");
    assert_eq!(b.client_side::<i64>("sp-a", "return 1 + 1"), 2, "la suite marche");
}
