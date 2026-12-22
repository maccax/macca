//! `macca-compat.dll` : des fonctions du jeu précédent que le jeu n'a pas du tout, pour un script converti. Rien de ce que le jeu sait faire à sa façon
//! n'a sa place ici : le script l'écrit à la façon du jeu. Sans cette DLL, Macca marche pareil ; ces fonctions n'existent alors pas.
//!
//! Trois familles : un texte libre n'importe où à l'écran (`text.rs`), un texte demandé au joueur (`typing.rs`), des traits et des surfaces dans le
//! monde (`shapes.rs`) ; et cinq lectures sans native ouverte (`reads.rs`). Le contrat : `docs/contracts/compat.md`.

use std::collections::HashMap;
use std::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[path = "../../macca-resources/src/compat.rs"]
#[allow(dead_code)]
pub mod abi;
mod metrics;
mod reads;
mod shapes;
mod text;
mod typing;
mod widths;

use abi::{Call, Compat, Drawn, Game, Text, Word};

/// Le nombre de réponses posées dans l'appel, ou pourquoi il est refusé.
type Answer = Result<i32, String>;
type Function = fn(&mut State, &mut Asked) -> Answer;

/// Tout ce que la DLL retient pour la couche qui l'a ouverte.
#[derive(Default)]
struct State {
    pages: HashMap<u32, text::Page>,
    drawn: text::Drawn,
    shapes: shapes::Shapes,
    shaped: bool,
    typing: typing::Typing,
    /// Le texte de la dernière réponse, prêté jusqu'à l'appel suivant.
    said: String,
}

/// Les arguments d'un appel, à partir de 1 comme un script les compte ; un argument absent ou d'un autre genre vaut sa valeur par défaut.
struct Asked<'a, 'g>(&'a mut Call<'g>);

impl Asked<'_, '_> {
    fn word(&self, at: usize) -> Word {
        if at <= self.0.count as usize { self.0.arguments[at - 1] } else { Word::NIL }
    }

    fn number(&self, at: usize) -> Option<f64> {
        let w = self.word(at);
        matches!(w.kind, abi::NUMBER | abi::BOOL).then_some(w.number)
    }

    fn float(&self, at: usize, or: f32) -> f32 {
        self.number(at).map_or(or, |x| x as f32)
    }

    fn integer(&self, at: usize) -> i64 {
        self.number(at).map_or(0, |x| x.floor() as i64)
    }

    fn flag(&self, at: usize) -> bool {
        let w = self.word(at);
        w.kind != abi::NIL && (w.kind != abi::BOOL || w.number != 0.0)
    }

    fn text(&self, at: usize) -> String {
        let w = self.word(at);
        match w.kind {
            // SAFETY : un argument de cet appel.
            abi::TEXT => String::from_utf8_lossy(unsafe { w.text.bytes() }).into_owned(),
            abi::NUMBER => w.number.to_string(),
            _ => String::new(),
        }
    }

    /// Un nom ou son empreinte.
    fn hash(&self, at: usize) -> u32 {
        match self.number(at) {
            Some(n) => n as i64 as u32,
            None => joaat(&self.text(at)),
        }
    }

    /// Les nombres des arguments à la suite, un vecteur en valant trois ; les absents restent `None`.
    fn flat<const N: usize>(&self) -> [Option<f32>; N] {
        let (mut out, mut n) = ([None; N], 0);
        for at in 1..=self.0.count as usize {
            let w = self.word(at);
            let parts: &[f32] = if w.kind == abi::VECTOR { &w.vector } else { &[w.number as f32] };
            for &part in parts {
                if n < N {
                    out[n] = matches!(w.kind, abi::VECTOR | abi::NUMBER).then_some(part);
                    n += 1;
                }
            }
        }
        out
    }

    fn give(&mut self, at: usize, word: Word) -> Answer {
        self.0.answers[at] = word;
        Ok(at as i32 + 1)
    }

    fn game(&self) -> &Game {
        self.0.game
    }
}

fn joaat(name: &str) -> u32 {
    let mut h = 0u32;
    for b in name.bytes() {
        h = h.wrapping_add(b.to_ascii_lowercase().into());
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

/// Une couleur dans quatre arguments ; l'opacité absente vaut tout.
fn color(parts: &[Option<f32>]) -> [u8; 4] {
    std::array::from_fn(|i| parts.get(i).copied().flatten().unwrap_or(255.0).clamp(0.0, 255.0) as u8)
}

fn place(parts: &[Option<f32>]) -> [f32; 3] {
    std::array::from_fn(|i| parts.get(i).copied().flatten().unwrap_or(0.0))
}

fn line(s: &mut State, a: &mut Asked) -> Answer {
    let p = a.flat::<10>();
    s.shapes.line(place(&p), place(&p[3..]), color(&p[6..]));
    Ok(0)
}
/// Une couleur pour tout, ou une par coin (le deuxième et le troisième, à la suite) : le jeu fait le dégradé.
fn triangle(s: &mut State, a: &mut Asked) -> Answer {
    let p = a.flat::<21>();
    let corner = |i: usize| if p[i..i + 4].iter().all(Option::is_none) { color(&p[9..13]) } else { color(&p[i..i + 4]) };
    s.shapes.triangle([place(&p), place(&p[3..]), place(&p[6..])], [color(&p[9..13]), corner(13), corner(17)]);
    Ok(0)
}
fn cuboid(s: &mut State, a: &mut Asked) -> Answer {
    let p = a.flat::<10>();
    s.shapes.cuboid(place(&p), place(&p[3..]), color(&p[6..]));
    Ok(0)
}
/// L'opacité va de 0 à 1.
fn sphere(s: &mut State, a: &mut Asked) -> Answer {
    let mut p = a.flat::<8>();
    p[7] = Some(p[7].map_or(255.0, |o| if o <= 1.0 { o * 255.0 } else { o }));
    s.shapes.sphere(place(&p), p[3].unwrap_or(0.0), color(&p[4..]));
    Ok(0)
}

const SHAPES: [(&str, Function); 4] = [("DrawLine", line), ("DrawPoly", triangle), ("DrawBox", cuboid), ("DrawSphere", sphere)];
const COUNT: usize = SHAPES.len() + text::FUNCTIONS.len() + typing::FUNCTIONS.len() + reads::FUNCTIONS.len();
static FUNCTIONS: [(&str, Function); COUNT] = {
    let mut all = [SHAPES[0]; COUNT];
    let lists: [&[(&str, Function)]; 4] = [&SHAPES, text::FUNCTIONS, typing::FUNCTIONS, reads::FUNCTIONS];
    let (mut n, mut k) = (0, 0);
    while k < lists.len() {
        let mut i = 0;
        while i < lists[k].len() {
            all[n] = lists[k][i];
            n += 1;
            i += 1;
        }
        k += 1;
    }
    all
};

struct Names([Text; COUNT]);
// SAFETY : des textes fixes.
unsafe impl Sync for Names {}
static NAMES: Names = Names({
    let mut names = [Text::EMPTY; COUNT];
    let mut i = 0;
    while i < COUNT {
        names[i] = Text::new(FUNCTIONS[i].0);
        i += 1;
    }
    names
});

/// Une panne d'ici ne sort jamais : elle vaut `or`.
fn safely<R>(state: *mut c_void, or: R, f: impl FnOnce(&mut State) -> R) -> R {
    // SAFETY : l'état rendu par `open`, à un seul appel à la fois.
    catch_unwind(AssertUnwindSafe(|| f(unsafe { &mut *state.cast::<State>() }))).unwrap_or(or)
}

extern "C" fn open() -> *mut c_void {
    Box::into_raw(Box::<State>::default()).cast()
}

extern "C" fn close(state: *mut c_void) {
    // SAFETY : l'état rendu par `open`, une seule fois.
    drop(unsafe { Box::from_raw(state.cast::<State>()) });
}

extern "C" fn call(state: *mut c_void, index: u32, call: *mut Call) -> i32 {
    // SAFETY : l'appel de la couche, entier et à personne d'autre le temps de répondre.
    let call = unsafe { &mut *call };
    call.count = call.count.min(abi::ARGUMENTS as u32);
    safely(state, -1, |s| {
        let Some((_, f)) = FUNCTIONS.get(index as usize) else { return -1 };
        f(s, &mut Asked(call)).unwrap_or_else(|why| {
            s.said = why;
            call.answers[0] = Word::text(&s.said);
            -1
        })
    })
}

extern "C" fn tick(state: *mut c_void, out: *mut Drawn) {
    safely(state, (), |s| {
        let (texts, texts_changed) = s.drawn.close();
        let texts = Text::new(texts);
        let any = !s.shapes.vertices.is_empty();
        let shapes_changed = any || s.shaped;
        s.shaped = any;
        // Les sommets restent prêtés jusqu'au prochain tick : `turn` change de page au lieu de vider.
        let vertices = s.shapes.turn();
        // SAFETY : la place de la couche.
        unsafe { out.write(Drawn { texts, texts_changed, vertices: vertices.as_ptr(), vertex_count: vertices.len(), shapes_changed }) };
    });
}

extern "C" fn stopped(state: *mut c_void, resource: u32, game: *const Game) {
    safely(state, (), |s| {
        s.pages.remove(&resource);
        // SAFETY : ce que prête la couche, le temps de l'appel.
        s.typing.close(unsafe { &*game }, Some(resource));
    });
}

extern "C" fn typed(state: *mut c_void, id: u32, text: Text, given: bool) {
    // SAFETY : le texte de cet appel.
    let text = given.then(|| String::from_utf8_lossy(unsafe { text.bytes() }).into_owned());
    safely(state, (), |s| s.typing.answered(id, text.as_deref()));
}

static COMPAT: Compat = Compat { version: abi::VERSION, count: COUNT as u32, names: NAMES.0.as_ptr(), open, close, call, tick, stopped, typed };

#[unsafe(no_mangle)]
pub extern "C" fn macca_compat() -> *const Compat {
    &COMPAT
}

#[cfg(test)]
mod tests;
