//! La DLL par sa porte, avec une fausse couche.

use std::ffi::c_void;
use std::sync::Mutex;

use super::*;

/// La dernière saisie demandée ; rien : fermée. Les essais qui s'en servent passent l'un après l'autre.
static ASKED: Mutex<Option<(u32, String, String, u32)>> = Mutex::new(None);
static ALONE: Mutex<()> = Mutex::new(());

thread_local! {
    /// Un état par essai : chacun a son fil.
    static MINE: *mut c_void = open();
}
fn mine() -> *mut c_void {
    MINE.with(|s| *s)
}

extern "C" fn on_screen(_: *const c_void, at: *const [f32; 3], out: *mut [f32; 2]) -> bool {
    // SAFETY : les places de l'appel.
    unsafe {
        *out = [0.25, 0.5];
        (*at)[2] >= 0.0
    }
}
extern "C" fn aspect(_: *const c_void) -> f32 {
    2.0
}
extern "C" fn label(_: *const c_void, key: u32, out: *mut u8, _: usize) -> usize {
    let text = if key == joaat("street_ocean") { "Ocean Drive" } else { "" };
    // SAFETY : la place de la DLL.
    unsafe { out.copy_from_nonoverlapping(text.as_ptr(), text.len()) };
    text.len()
}
extern "C" fn region(_: *const c_void, _: *const [f32; 3], level: i32) -> u32 {
    if level == 4 { joaat("street_ocean") } else { 0 }
}
extern "C" fn unknown(_: *const c_void, _: u32, _: u32) -> f32 {
    -1.0
}
extern "C" fn dirt(_: *const c_void, _: i64) -> f32 {
    0.5
}
extern "C" fn camera(_: *const c_void) -> i32 {
    0
}
extern "C" fn ask(_: *const c_void, id: u32, title: Text, text: Text, max: u32) -> bool {
    // SAFETY : les textes de l'appel.
    let [title, text] = [title, text].map(|t| String::from_utf8(unsafe { t.bytes() }.to_vec()).unwrap());
    *ASKED.lock().unwrap() = Some((id, title, text, max));
    true
}
extern "C" fn close(_: *const c_void) {
    *ASKED.lock().unwrap() = None;
}

const GAME: Game = Game { host: std::ptr::null(), now_ms: 0, on_screen, aspect, label, region, clip_seconds: unknown, dirt, camera, ask, close };

/// Un appel par son nom ; la première réponse en texte (un nombre s'écrit).
fn run(name: &str, words: &[Word]) -> String {
    let index = COMPAT.names().position(|n| n == name).expect(name) as u32;
    let mut arguments = [Word::NIL; abi::ARGUMENTS];
    arguments[..words.len()].copy_from_slice(words);
    let mut call = Call { resource: 7, count: words.len() as u32, arguments, answers: [Word::NIL; abi::ANSWERS], game: &GAME };
    match (COMPAT.call)(mine(), index, &raw mut call) {
        0 => String::new(),
        n if n > 0 => match call.answers[0].kind {
            abi::TEXT => String::from_utf8(unsafe { call.answers[0].text.bytes() }.to_vec()).unwrap(),
            abi::NIL => "nil".into(),
            _ => format!("{:.3}", call.answers[0].number),
        },
        _ => panic!("{name} refusée"),
    }
}

/// Les textes du tick s'ils ont changé, et le nombre de sommets s'ils sont à redire.
fn turn() -> (Option<String>, Option<usize>) {
    let mut d = Drawn { texts: Text::EMPTY, texts_changed: false, vertices: std::ptr::null(), vertex_count: 0, shapes_changed: false };
    (COMPAT.tick)(mine(), &raw mut d);
    let texts = d.texts_changed.then(|| String::from_utf8(unsafe { d.texts.bytes() }.to_vec()).unwrap());
    (texts, d.shapes_changed.then_some(d.vertex_count))
}

fn n(x: f64) -> Word {
    Word::number(x)
}

/// Une couleur vaut pour tout le triangle ; données, celles du deuxième et du troisième coin font un dégradé.
#[test]
fn a_triangle_fades_from_corner_to_corner() {
    let colors = |more: &[f64]| {
        let numbers = [&[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 255.0, 60.0, 0.0, 200.0][..], more].concat();
        run("DrawPoly", &numbers.into_iter().map(n).collect::<Vec<_>>());
        let mut d = Drawn { texts: Text::EMPTY, texts_changed: false, vertices: std::ptr::null(), vertex_count: 0, shapes_changed: false };
        (COMPAT.tick)(mine(), &raw mut d);
        // SAFETY : les sommets que la DLL vient de donner, lus avant l'appel suivant.
        unsafe { std::slice::from_raw_parts(d.vertices, d.vertex_count) }.iter().map(|v| v.color).collect::<Vec<_>>()
    };
    let first = [255, 60, 0, 200];
    assert_eq!(colors(&[]), [first; 3]);
    assert_eq!(colors(&[255.0, 60.0, 0.0, 0.0, 0.0, 0.0, 255.0, 10.0]), [first, [255, 60, 0, 0], [0, 0, 255, 10]]);
}

#[test]
fn a_text_is_composed_then_shown_once() {
    let draw = |text: &str| {
        run("SetTextScale", &[n(0.0), n(0.35)]);
        run("SetTextColour", &[n(255.0), n(0.0), n(10.0), n(200.0)]);
        run("SetTextCentre", &[Word::bool(true)]);
        run("SetTextOutline", &[]);
        run("BeginTextCommandDisplayText", &[Word::text("STRING")]);
        run("AddTextComponentSubstringPlayerName", &[Word::text(text)]);
        run("EndTextCommandDisplayText", &[n(0.5), n(0.9)]);
    };
    draw("Appuyez \"ici\"");
    assert_eq!(turn().0.unwrap(), r#"[["Appuyez \"ici\"",0.5,0.9,0.35,0,255,0,10,200,1,0,1,2]]"#);
    draw("Appuyez \"ici\"");
    assert_eq!(turn().0, None, "le même texte ne repart pas");
    assert_eq!(turn().0.as_deref(), Some("[]"), "puis s'efface");
    assert_eq!(turn().0, None);
    // Les réglages sont revenus au défaut.
    run("SetTextEntry", &[Word::text("STRING")]);
    run("AddTextComponentString", &[n(12.0)]);
    run("DrawText", &[n(0.1), n(0.2)]);
    assert_eq!(turn().0.unwrap(), r#"[["12",0.1,0.2,0.5,0,255,255,255,255,0,0,1,0]]"#);
}

#[test]
fn a_model_takes_its_parts_and_a_text_follows_a_place_of_the_world() {
    run("AddTextEntry", &[Word::text("MINE"), Word::text("Reste ~1~ sur ~a~")]);
    assert_eq!(run("GetLabelText", &[Word::text("MINE")]), "Reste ~1~ sur ~a~");
    let draw = |z: f32| {
        run("SetDrawOrigin", &[Word { kind: abi::VECTOR, vector: [1.0, 2.0, z], ..Word::NIL }]);
        run("BeginTextCommandDisplayText", &[Word::text("MINE")]);
        run("AddTextComponentInteger", &[n(3.0)]);
        run("AddTextComponentSubstringPlayerName", &[Word::text("dix")]);
        run("EndTextCommandDisplayText", &[n(0.0), n(0.1)]);
        run("ClearDrawOrigin", &[]);
    };
    draw(4.0);
    assert!(turn().0.unwrap().starts_with(r#"[["Reste 3 sur dix",0.25,0.6,"#));
    draw(-1.0);
    assert_eq!(turn().0.as_deref(), Some("[]"), "hors de l'écran : rien");
}

#[test]
fn a_text_is_measured() {
    run("BeginTextCommandGetScreenWidthOfDisplayText", &[Word::text("STRING")]);
    run("AddTextComponentSubstringPlayerName", &[Word::text("Garage")]);
    let width: f64 = run("EndTextCommandGetScreenWidthOfDisplayText", &[Word::bool(true)]).parse().unwrap();
    assert!((0.03..0.06).contains(&width), "{width}");
    run("SetTextWrap", &[n(0.0), n(0.05)]);
    run("BeginTextCommandGetNumberOfLinesForString", &[Word::text("STRING")]);
    run("AddTextComponentSubstringPlayerName", &[Word::text("un garage avec trois places")]);
    assert_eq!(run("EndTextCommandGetNumberOfLinesForString", &[n(0.0), n(0.0)]), "5.000");
}

#[test]
fn lines_and_boxes_live_one_frame() {
    run("DrawLine", &[0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 255.0, 0.0, 0.0, 255.0].map(n));
    run("DrawBox", &[[0.0; 3], [1.0; 3]].map(|vector| Word { kind: abi::VECTOR, vector, ..Word::NIL }));
    assert_eq!(turn().1, Some(12 + 36));
    assert_eq!((turn().1, turn().1), (Some(0), None), "une fois vide, puis plus rien");
    // Un nombre qui n'en est pas un ne se dessine pas, et n'arrête rien.
    run("DrawPoly", &[f64::NAN; 9].map(n));
    run("DrawSphere", &[0.0, 0.0, 0.0, 1.0, 255.0, 255.0, 255.0, 0.5].map(n));
    assert_eq!(turn().1, Some(24 * 12 * 6));
}

#[test]
fn a_player_is_asked_for_a_line() {
    let _alone = ALONE.lock().unwrap();
    let ask = |max: f64| run("DisplayOnscreenKeyboard", &[n(1.0), Word::text("~b~Votre nom"), Word::text(""), Word::text("Ma\nrie"), Word::NIL, Word::NIL, Word::NIL, n(max)]);
    assert_eq!(run("UpdateOnscreenKeyboard", &[]), "-1.000");
    ask(5.0);
    let (id, title, text, max) = ASKED.lock().unwrap().clone().unwrap();
    assert_eq!((title.as_str(), text.as_str(), max, run("UpdateOnscreenKeyboard", &[]).as_str()), ("Votre nom", "Marie", 5, "0.000"));
    (COMPAT.typed)(mine(), id + 1, Text::new("autre"), true);
    assert_eq!(run("GetOnscreenKeyboardResult", &[]), "nil", "la réponse d'une autre");
    (COMPAT.typed)(mine(), id, Text::new("Louis Dupont"), true);
    assert_eq!((run("UpdateOnscreenKeyboard", &[]).as_str(), run("GetOnscreenKeyboardResult", &[]).as_str()), ("1.000", "Louis"));
    ask(5.0);
    (COMPAT.typed)(mine(), 0, Text::EMPTY, false);
    assert_eq!(run("UpdateOnscreenKeyboard", &[]), "2.000");
    // La réponse arrive d'un autre fil que la demande : le jeu change de fil d'un tick à l'autre (essai `compat-a`).
    ask(5.0);
    let (id, state) = (ASKED.lock().unwrap().clone().unwrap().0, mine() as usize);
    std::thread::spawn(move || (COMPAT.typed)(state as *mut c_void, id, Text::new("Raul"), true)).join().unwrap();
    assert_eq!(run("GetOnscreenKeyboardResult", &[]), "Raul");
    // La ressource s'arrête : la ligne se ferme.
    ask(5.0);
    (COMPAT.stopped)(mine(), 8, &GAME);
    assert!(ASKED.lock().unwrap().is_some(), "celle d'une autre ressource reste");
    (COMPAT.stopped)(mine(), 7, &GAME);
    assert!(ASKED.lock().unwrap().is_none());
}

#[test]
fn what_the_game_does_not_open_is_read() {
    assert_eq!(run("GetStreetNameFromHashKey", &[n(f64::from(joaat("street_ocean")))]), "Ocean Drive");
    assert_eq!(run("GetNameOfZone", &[1.0, 2.0, 3.0].map(n)), "Ocean Drive");
    assert_eq!((run("GetLabelText", &[Word::text("street_ocean")]).as_str(), run("GetLabelText", &[Word::text("nothing_here")]).as_str()), ("Ocean Drive", "NULL"));
    assert_eq!((run("DoesTextLabelExist", &[Word::text("street_ocean")]).as_str(), run("DoesTextLabelExist", &[n(12.0)]).as_str()), ("1.000", "0.000"));
    assert_eq!((run("GetVehicleDirtLevel", &[n(3.0)]).as_str(), run("GetRenderingCam", &[]).as_str()), ("7.500", "-1.000"));
    assert_eq!(run("GetAnimDuration", &[Word::text("dict"), Word::text("clip")]), "0.000", "inconnue");
}

/// Chaque nom une fois, et une fonction sans argument ni sens ne fait rien tomber.
#[test]
fn every_function_stands_anything() {
    let _alone = ALONE.lock().unwrap();
    let names: Vec<_> = COMPAT.names().collect();
    assert_eq!(names.iter().collect::<std::collections::HashSet<_>>().len(), names.len());
    for name in names {
        run(name, &[]);
        run(name, &[n(f64::NAN), Word::text("~"), Word::bool(false), n(f64::INFINITY), n(-1.0), Word::NIL]);
        run(name, &[n(1e300); abi::ARGUMENTS]);
    }
    let mut call = Call { resource: 1, count: 900, arguments: [Word::NIL; abi::ARGUMENTS], answers: [Word::NIL; abi::ANSWERS], game: &GAME };
    assert_eq!((COMPAT.call)(mine(), 9999, &raw mut call), -1);
}
