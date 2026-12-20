//! Ce que la couche et `macca-compat.dll` s'échangent (`docs/contracts/compat.md`). Cette DLL, facultative, donne aux scripts les fonctions de
//! le jeu précédent que le jeu n'a pas du tout. Ce fichier est lu par les deux côtés ; il n'a besoin de rien d'autre.

use std::ffi::c_void;

/// À changer avec toute forme d'ici : une DLL d'une autre version n'est pas prise.
pub const VERSION: u32 = 1;
/// Les arguments d'un appel et ses réponses, au plus.
pub const ARGUMENTS: usize = 24;
pub const ANSWERS: usize = 4;

pub const NIL: u32 = 0;
pub const BOOL: u32 = 1;
pub const NUMBER: u32 = 2;
pub const VECTOR: u32 = 3;
pub const TEXT: u32 = 4;

/// Un texte en UTF-8, prêté le temps de l'appel ; celui d'une réponse, jusqu'à l'appel suivant.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Text {
    pub at: *const u8,
    pub len: usize,
}

impl Text {
    pub const EMPTY: Text = Text { at: std::ptr::NonNull::dangling().as_ptr(), len: 0 };

    pub const fn new(text: &str) -> Text {
        Text { at: text.as_ptr(), len: text.len() }
    }

    /// # Safety
    /// Le texte est celui d'un appel en cours.
    pub unsafe fn bytes<'a>(self) -> &'a [u8] {
        // SAFETY : la promesse de l'appelant.
        unsafe { std::slice::from_raw_parts(self.at, self.len) }
    }
}

/// Une valeur : `kind` dit laquelle des trois places compte (un booléen est 0 ou 1 dans `number`).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Word {
    pub kind: u32,
    pub vector: [f32; 3],
    pub number: f64,
    pub text: Text,
}

impl Word {
    pub const NIL: Word = Word { kind: NIL, vector: [0.0; 3], number: 0.0, text: Text::EMPTY };

    pub const fn number(number: f64) -> Word {
        Word { kind: NUMBER, number, ..Word::NIL }
    }

    pub const fn bool(on: bool) -> Word {
        Word { kind: BOOL, number: if on { 1.0 } else { 0.0 }, ..Word::NIL }
    }

    pub const fn text(text: &str) -> Word {
        Word { kind: TEXT, text: Text::new(text), ..Word::NIL }
    }
}

/// Ce que la couche prête pendant un appel. `host` se redonne tel quel à chaque fonction.
#[repr(C)]
pub struct Game {
    pub host: *const c_void,
    pub now_ms: u64,
    /// Un point du monde à l'écran, de 0 à 1 ; faux s'il n'y est pas.
    pub on_screen: extern "C" fn(*const c_void, *const [f32; 3], *mut [f32; 2]) -> bool,
    /// La largeur de l'écran pour une hauteur de 1.
    pub aspect: extern "C" fn(*const c_void) -> f32,
    /// Le texte du jeu pour cette clé : sa longueur, écrite dans la place donnée ; 0 : aucun.
    pub label: extern "C" fn(*const c_void, u32, *mut u8, usize) -> usize,
    /// La clé du nom de la région de ce niveau (3 secteur, 4 ville, 5 quartier) autour d'une position ; 0 : aucune.
    pub region: extern "C" fn(*const c_void, *const [f32; 3], i32) -> u32,
    /// La durée en secondes d'un clip chargé ; négative : inconnue.
    pub clip_seconds: extern "C" fn(*const c_void, u32, u32) -> f32,
    /// La saleté d'un véhicule, de 0 à 1, par son numéro de script ; négative : inconnue.
    pub dirt: extern "C" fn(*const c_void, i64) -> f32,
    /// La caméra de script qui rend l'image ; 0 : aucune.
    pub camera: extern "C" fn(*const c_void) -> i32,
    /// Montre une ligne à remplir : son numéro, son titre, son texte, sa longueur ; faux si rien ne peut la montrer.
    pub ask: extern "C" fn(*const c_void, u32, Text, Text, u32) -> bool,
    /// Ferme celle qui est ouverte.
    pub close: extern "C" fn(*const c_void),
}

/// Un appel d'un script.
#[repr(C)]
pub struct Call<'a> {
    pub resource: u32,
    pub count: u32,
    pub arguments: [Word; ARGUMENTS],
    pub answers: [Word; ANSWERS],
    pub game: &'a Game,
}

/// Ce qui se dessine pendant ce tick, prêté jusqu'au suivant.
#[repr(C)]
pub struct Drawn {
    /// La liste des textes en JSON ([`crate::host::Host::screen_texts`]), quand elle a changé.
    pub texts: Text,
    pub texts_changed: bool,
    /// Les sommets des formes du monde, et vrai tant qu'il y en a, ou qu'il vient de ne plus y en avoir.
    pub vertices: *const Vertex,
    pub vertex_count: usize,
    pub shapes_changed: bool,
}

/// Un sommet d'une forme ([`crate::host::ShapeVertex`], même forme).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    pub at: [f32; 3],
    pub color: [u8; 4],
}

/// Ce que la DLL donne. Son état est à qui l'ouvre, qui n'appelle jamais deux fonctions à la fois ; le fil peut changer d'un appel à l'autre.
#[repr(C)]
pub struct Compat {
    pub version: u32,
    /// Les noms de ses fonctions ; leur rang est leur numéro.
    pub count: u32,
    pub names: *const Text,
    /// Un état neuf, et sa fin.
    pub open: extern "C" fn() -> *mut c_void,
    pub close: extern "C" fn(*mut c_void),
    /// Le nombre de réponses ; négatif : refusé, la raison est la première réponse.
    pub call: extern "C" fn(*mut c_void, u32, *mut Call) -> i32,
    /// La fin d'un tick.
    pub tick: extern "C" fn(*mut c_void, *mut Drawn),
    /// Cette ressource s'arrête.
    pub stopped: extern "C" fn(*mut c_void, u32, *const Game),
    /// La réponse du joueur à `ask` : le numéro (0 : celle qui est ouverte), le texte, et faux s'il abandonne.
    pub typed: extern "C" fn(*mut c_void, u32, Text, bool),
}

// SAFETY : des adresses de fonctions et de textes fixes.
unsafe impl Sync for Compat {}

impl Compat {
    /// Les noms, dans l'ordre de leurs numéros.
    pub fn names(&self) -> impl Iterator<Item = &'static str> {
        // SAFETY : `names` tient `count` textes fixes ; un nom qui n'est pas de l'UTF-8 est vide, donc jamais trouvé.
        (0..self.count as usize).map(|i| unsafe { std::str::from_utf8((*self.names.add(i)).bytes()).unwrap_or_default() })
    }
}

/// Ce que la DLL exporte : `macca_compat`.
pub type Door = extern "C" fn() -> *const Compat;
