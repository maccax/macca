//! Les natives du jeu, appelées depuis Lua : chacune porte un numéro, décrit par une ligne de `natives/natives.tsv` ; une
//! ligne fausse est refusée, les autres restent. `macca-game` sait à quelle fonction du jeu correspond chaque numéro.
//! Pour le script, une entité est un entier opaque : la même référence rend toujours le même numéro.

use std::collections::{BTreeSet, HashMap};
use std::ffi::c_void;
use std::path::Path;
use std::sync::{Arc, LazyLock};

use mlua::{Lua, MultiValue, Value};

use crate::blocks::{self, Field};
use crate::host::{NativeBlock, ARGUMENTS_SLOTS, Host};
use crate::value::{Tools, ScriptValue, to_lua};

/// Une ligne par adaptateur, commune au pont et à la couche.
const TABLE: &str = include_str!("../../../natives/natives.tsv");
/// Les noms remplacés (ancien, nouveau, version du changement) : ils marchent jusqu'à leur retrait, annoncé dans les notes de version.
const OLD_NAMES: &str = include_str!("../../../natives/old-names.tsv");
/// Les angles des natives : les scripts parlent en degrés ; ceux que le jeu veut en radians sont convertis (Macca 0.4.8).
const ANGLES: &str = include_str!("../../../natives/angles.tsv");

/// Ce qu'une case tient d'un angle : le jeu compte en radians, le script en degrés.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Angle {
    /// Pas un angle, ou un que le jeu prend déjà en degrés.
    No,
    /// Un angle, ou les trois d'une rotation : rendus comme le jeu les donne, de -180 à 180 le plus souvent. Avec eux, la valeur du jeu qui n'est
    /// pas un angle (40000 : aucun cap imposé) et passe telle quelle.
    Plain(Option<f64>),
    /// Un cap : rendu de 0 à 360, même quand le jeu le donne négatif. La valeur à part, de même (-1000 : pas de personnage).
    Heading(Option<f64>),
}

/// Les angles de chaque native, par argument (ou `return`). Lus une fois : la table entière, à chaque argument, coûtait dix fois le reste de la lecture.
static ANGLES_OF: LazyLock<HashMap<&str, Vec<(&str, Angle)>>> = LazyLock::new(|| {
    let mut all: HashMap<_, Vec<_>> = HashMap::new();
    for c in ANGLES.lines().map(|l| l.split('\t').collect::<Vec<_>>()).filter(|c| c.len() >= 5 && c[3] == "radians") {
        let apart = c.get(5).and_then(|x| x.parse().ok());
        all.entry(c[0]).or_default().push((c[1], if c[2] == "cap" { Angle::Heading(apart) } else { Angle::Plain(apart) }));
    }
    all
});

impl Angle {
    /// Celui de cet argument (ou `return`) de cette native.
    fn of(native: &str, argument: &str) -> Self {
        ANGLES_OF.get(native).and_then(|all| all.iter().find(|a| a.0 == argument)).map_or(Self::No, |a| a.1)
    }

    pub(crate) fn to_game(self, x: f64) -> f64 {
        match self {
            Self::No => x,
            Self::Plain(apart) | Self::Heading(apart) if apart == Some(x) => x,
            _ => x.to_radians(),
        }
    }

    pub(crate) fn to_script(self, x: f64) -> f64 {
        // Les petits écarts du jeu (89,99998) ne se voient pas : arrondi au millionième.
        let rounded = |d: f64| (d * 1e6).round() / 1e6;
        match self {
            Self::No => x,
            Self::Plain(apart) | Self::Heading(apart) if apart == Some(x) => x,
            Self::Plain(_) => rounded(x.to_degrees()),
            Self::Heading(_) => {
                let d = rounded(x.to_degrees().rem_euclid(360.0));
                if d as f32 >= 360.0 { 0.0 } else { d }
            }
        }
    }

    /// Une valeur rendue par le jeu, pour le script : un nombre, ou les trois d'un vecteur.
    fn value(self, v: Value) -> Value {
        let one = |x: f32| self.to_script(f64::from(x)) as f32;
        match v {
            Value::Number(x) => Value::Number(self.to_script(x)),
            Value::Vector(v) if self != Self::No => Value::Vector(mlua::Vector::new(one(v.x()), one(v.y()), one(v.z()))),
            other => other,
        }
    }
}

/// Les lectures d'une commande même coupée (`DisableControlAction`), que cette version du jeu n'a plus : la lecture ordinaire, faite avec
/// le bit qui ignore la coupure.
const DISABLED_READS: [(&str, &str); 6] = [
    ("IsDisabledControlPressed", "IsControlPressed"),
    ("IsDisabledControlReleased", "IsControlReleased"),
    ("IsDisabledControlJustPressed", "IsControlJustPressed"),
    ("IsDisabledControlJustReleased", "IsControlJustReleased"),
    ("GetDisabledControlNormal", "GetControlNormal"),
    ("GetDisabledControlUnboundNormal", "GetControlUnboundNormal"),
];

#[derive(Clone, Debug, PartialEq)]
pub enum Guard {
    /// Chaque entité donnée doit exister.
    Entities,
    /// Le jeu doit avoir la place de ce que trouve une recherche (`FOUND`).
    Room,
    /// L'entier de cet argument (son rang) va de 0 à ce nombre.
    UpTo(usize, i64),
    /// De même, mais une erreur le dit au script : le zéro d'une native refusée se prendrait pour une vraie réponse.
    Strict(usize, i64),
    /// De même, et -1 passe aussi : « aucun ».
    OrNone(usize, i64),
    /// Le personnage de cet argument (son rang) doit avoir ces parties du corps, un bit par case : loin du joueur, le jeu lui en retire, et la native les lit sans vérifier.
    Parts(usize, u128),
    /// De même pour un véhicule : une voiture garée n'est qu'une ébauche, même à quelques mètres du joueur.
    VehicleParts(usize, u128),
    /// Une porte, par son empreinte ou par son numéro : demandée par un script, elle garde pour toujours une des 1 250 places du jeu, qui s'arrête à la dernière ([`DOORS_MOST`]).
    Doors,
    /// Une réserve du jeu, par son nom chez nous, et les places qu'elle doit garder pour lui : il s'arrête net quand il n'y en trouve plus.
    Reserve(String, u32),
}

/// Ce qu'une recherche peut trouver au plus (256), et une marge pour le jeu.
const FOUND: u32 = 456;
/// Les portes différentes que les scripts peuvent demander ; le reste des 1 250 est au jeu, pour celles qui entourent le joueur.
const DOORS_MOST: usize = 500;
/// Les places que le jeu garde pour lui, quoi que les scripts aient pris : il en veut pour chaque porte qui entoure le joueur.
const DOORS_SPARE: u32 = 200;

/// Les portes que tiennent les scripts depuis l'ouverture du jeu, toutes ressources ensemble.
struct Doors {
    /// Celles qui ont pris une place : par leur empreinte (faux), ou par un numéro que le jeu n'avait pas donné (vrai), et qu'il inscrit alors comme une porte neuve.
    asked: BTreeSet<(bool, u64)>,
    /// Les numéros que le jeu a rendus : leur porte a déjà sa place.
    numbers: BTreeSet<u64>,
}

impl Doors {
    const NONE: Doors = Doors { asked: BTreeSet::new(), numbers: BTreeSet::new() };

    /// Il reste une place pour cette porte, ou elle a déjà la sienne. `left` : ce que la réserve du jeu peut encore donner, demandé seulement pour une porte neuve.
    fn room_for(&mut self, by_number: bool, door: u64, left: impl FnOnce() -> Option<u32>) -> bool {
        let known = by_number && (door == 0 || self.numbers.contains(&door)) || self.asked.contains(&(by_number, door));
        known || (self.asked.len() < DOORS_MOST && left().is_none_or(|n| n > DOORS_SPARE) && self.asked.insert((by_number, door)))
    }
}

/// Un seul compte : le jeu fait passer les scripts tantôt sur un fil du système, tantôt sur un autre. Un compte par fil laissait chacun en prendre 500, la réserve se vidait et le jeu se fermait ;
/// une porte rendue sur un autre fil que le sien y restait comptée (essai du 25/12/2026).
#[cfg(not(test))]
fn doors<R>(f: impl FnOnce(&mut Doors) -> R) -> R {
    static DOORS: std::sync::Mutex<Doors> = std::sync::Mutex::new(Doors::NONE);
    f(&mut DOORS.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Chaque essai a son fil, et ses portes.
#[cfg(test)]
fn doors<R>(f: impl FnOnce(&mut Doors) -> R) -> R {
    thread_local!(static DOORS: std::cell::RefCell<Doors> = const { std::cell::RefCell::new(Doors::NONE) });
    DOORS.with_borrow_mut(f)
}

fn door_has_a_place(host: &dyn Host, by_number: bool, door: u64) -> bool {
    doors(|all| all.room_for(by_number, door, || host.door_room()))
}

/// Une place pour cette porte, prise par la couche elle-même (`engine/doors.rs`).
pub(crate) fn take_door(host: &dyn Host, door: u32) -> bool {
    door_has_a_place(host, false, door.into())
}

/// Le jeu l'a reprise.
pub(crate) fn return_door(door: u32, id: u64) {
    doors(|all| (all.asked.remove(&(false, door.into())), all.numbers.remove(&id)));
}

impl Guard {
    fn read(text: &str, native: &Native) -> Option<Guard> {
        if text == "entities" {
            return native.arguments.iter().any(|a| a.kind == Kind::Entity).then_some(Guard::Entities);
        }
        if text == "room" {
            return Some(Guard::Room);
        }
        if text == "doors" {
            return native.arguments.first().is_some_and(|a| matches!(a.kind, Kind::Hash | Kind::Integer64)).then_some(Guard::Doors);
        }
        if let Some(text) = text.strip_prefix("reserve:") {
            let (name, spare) = text.split_once('>')?;
            return Some(Guard::Reserve(name.to_owned(), spare.parse().ok()?));
        }
        let vehicle = text.strip_prefix("vehicle_parts:");
        if let Some(text) = vehicle.or_else(|| text.strip_prefix("parts:")) {
            let (name, slots) = text.split_once('=')?;
            let rank = native.arguments.iter().position(|a| a.name == name && a.kind == Kind::Entity && a.passing == Passing::Value)?;
            let mask = slots.split(',').try_fold(0u128, |m, s| Some(m | 1u128.checked_shl(u32::from_str_radix(s, 16).ok()?)?))?;
            return Some(if vehicle.is_some() { Guard::VehicleParts(rank, mask) } else { Guard::Parts(rank, mask) });
        }
        let (name, limit) = text.split_once('<')?;
        let (limit, strict) = limit.strip_suffix('!').map_or((limit, false), |l| (l, true));
        let (limit, or_none) = limit.strip_suffix('?').map_or((limit, false), |l| (l, true));
        let rank = native.arguments.iter().position(|a| a.name == name && a.passing == Passing::Value && a.kind.slots() == 1)?;
        let last = match limit.strip_prefix('=') {
            Some(n) => n.parse().ok()?,
            None => limit.parse::<i64>().ok()? - 1,
        };
        (last >= 0).then_some(if or_none { Guard::OrNone(rank, last) } else if strict { Guard::Strict(rank, last) } else { Guard::UpTo(rank, last) })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Nothing,
    Integer,
    Natural,
    Float,
    Bool,
    Integer64,
    Hash,
    /// Un nom que le jeu retient par son code de 64 bits (un dictionnaire d'images, une couche du monde) : le script donne ce nom, ou le code en texte.
    Hash64,
    /// Un modèle. Le jeu veut son identité de 64 bits, qu'un nombre de Luau ne garde pas en entier : le script donne son nom ou son
    /// empreinte (`GetHashKey`), et la reçoit ; l'identité passe aussi en texte (`'0x…'`).
    Model,
    Entity,
    /// Une entité par référence (`Entity*` du jeu précédent, `&entite` des scripts du jeu) : la couche pose sa référence de 16 octets
    /// dans une variable qu'elle tient le temps de l'appel, et passe son adresse ; le jeu peut l'effacer.
    EntityRef,
    /// Un entier par référence (le `&repere` de RemoveBlip) : comme l'entité, le jeu lit la variable et peut l'effacer.
    IntegerRef,
    Vector,
    Text,
    /// Des octets tels quels : leur nombre (un multiple de 8).
    Block(u16),
    /// L'adresse d'un objet de tant d'octets, tenu par la couche le temps de l'appel (le `&variable` des scripts du jeu) :
    /// le script donne ses octets (string.pack), le reste à zéro.
    Address(u16),
    /// Une liste de noms ou d'empreintes que le jeu lit : le script donne une table, la couche en fait une liste du jeu, tenue le temps de l'appel.
    List,
}

impl Kind {
    fn read(text: &str) -> Option<Kind> {
        Some(match text {
            "void" | "rien" => Kind::Nothing,
            "int" | "entier" => Kind::Integer,
            "uint" | "naturel" => Kind::Natural,
            "float" | "reel" => Kind::Float,
            "bool" => Kind::Bool,
            "int64" | "entier64" => Kind::Integer64,
            "hash" | "empreinte" => Kind::Hash,
            "hash64" | "empreinte64" => Kind::Hash64,
            "model" | "modele" => Kind::Model,
            "entity" | "entite" => Kind::Entity,
            "entity&" | "entite&" => Kind::EntityRef,
            "int&" | "entier&" => Kind::IntegerRef,
            "vector3" | "vecteur" => Kind::Vector,
            "string" | "texte" => Kind::Text,
            "list(hash)" | "liste(empreinte)" => Kind::List,
            other => {
                if let Some(n) = other.strip_prefix("address(").or_else(|| other.strip_prefix("adresse(")) {
                    let n: u16 = n.strip_suffix(')')?.parse().ok()?;
                    return (n != 0 && n <= 4096).then_some(Kind::Address(n));
                }
                let n: u16 = other.strip_prefix("bytes(").or_else(|| other.strip_prefix("bloc("))?.strip_suffix(')')?.parse().ok()?;
                (n != 0 && n.is_multiple_of(8)).then_some(Kind::Block(n))?
            }
        })
    }

    /// Les cases de 8 octets que ce genre prend.
    pub fn slots(self) -> usize {
        match self {
            Kind::Nothing => 0,
            Kind::Entity | Kind::Vector => 2,
            Kind::Block(n) => usize::from(n) / 8,
            _ => 1,
        }
    }
}

/// Comment la native reçoit un argument : sa valeur, ou l'adresse d'une variable tenue par la couche, dont la valeur est rendue
/// au script après le résultat (`local found, z = …`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Passing {
    Value,
    /// `in(hash)`, `in(16)` (des octets) : la native lit une valeur à une adresse alignée sur 16 ; rien ne revient.
    In,
    /// `out(float)` : la native écrit seulement ; le script ne donne rien.
    Out,
    /// `inout(int)` : elle lit d'abord ce que le script donne.
    InOut,
}

impl Passing {
    /// Le genre entre parenthèses, et comment il passe. Un texte, une référence ou une adresse ne se rendent pas ainsi.
    fn read(text: &str) -> Option<(Kind, Passing)> {
        let by_address = [("in(", Passing::In), ("lu(", Passing::In), ("out(", Passing::Out), ("sortie(", Passing::Out), ("inout(", Passing::InOut), ("modifie(", Passing::InOut)];
        for (start, passing) in by_address {
            if let Some(inner) = text.strip_prefix(start) {
                let inner = inner.strip_suffix(')')?;
                let kind = if inner.starts_with(|c: char| c.is_ascii_digit()) { Kind::read(&format!("bytes({inner})"))? } else { Kind::read(inner)? };
                let simple = !matches!(kind, Kind::Nothing | Kind::Text | Kind::EntityRef | Kind::IntegerRef | Kind::Address(_) | Kind::List);
                return simple.then_some((kind, passing));
            }
        }
        Kind::read(text).map(|kind| (kind, Passing::Value))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Argument {
    pub name: String,
    pub kind: Kind,
    pub passing: Passing,
    /// La case posée quand le script ne donne rien.
    pub default: Option<u64>,
    /// Une case que le script ne donne jamais.
    pub cache: bool,
    /// En degrés chez le script, en radians dans le jeu.
    pub angle: Angle,
    /// Un endroit du monde, d'après son nom ; les autres vecteurs sont des décalages, des vitesses, des rotations.
    pub place: bool,
    /// Les champs d'un bloc d'octets que le script peut donner par une table ; aucun : des octets seulement.
    pub fields: Arc<[Field]>,
}

/// La carte tient dans ±12 000 m : un point au-delà de 50 km ne vient que d'une erreur, et le jeu s'arrête net en le recevant (une hauteur de 3,4e38 lue dans une fiche vide).
const WORLD_M: f64 = 50_000.0;

/// Pourquoi le jeu ne doit pas recevoir ces trois nombres ; rien quand ils lui vont. Un `place` se trouve aussi dans le monde.
pub(crate) fn vector_fault([x, y, z]: [f64; 3], place: bool) -> Option<String> {
    let all = |fits: fn(f64) -> bool| [x, y, z].into_iter().all(fits);
    let said = || [x, y, z].map(|v| if v.abs() < 1e7 { v.to_string() } else { format!("{v:.1e}") }).join(", ");
    if !all(|v| v.is_finite() && v.abs() <= f64::from(f32::MAX)) {
        return Some(format!("three finite numbers are expected, got ({})", said()));
    }
    (place && !all(|v| v.abs() <= WORLD_M)).then(|| format!("({}) is outside the world", said()))
}

impl Argument {
    fn is_place(name: &str) -> bool {
        let name = name.to_ascii_lowercase();
        !name.contains("offset") && ["position", "point", "center", "corner", "destination", "origin", "start", "end", "coord"].iter().any(|w| name.contains(w))
    }

    /// Les cases que l'argument prend dans le bloc : une seule, son adresse, quand il passe par adresse.
    pub(crate) fn slots(&self) -> usize {
        if self.passing == Passing::Value { self.kind.slots() } else { 1 }
    }

    /// `inout(int64)` : la référence d'une liste que le jeu fait et remplace lui-même. Le script n'en donne pas, et la reçoit en table ;
    /// tout autre nombre que 0 serait lu comme une adresse.
    fn is_list(&self) -> bool {
        self.passing == Passing::InOut && self.kind == Kind::Integer64
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Native {
    pub name: String,
    /// Son numéro dans la table.
    pub id: u32,
    pub arguments: Vec<Argument>,
    pub return_kind: Kind,
    pub certainty: String,
    pub guards: Vec<Guard>,
    /// Lit les commandes même coupées ([`DISABLED_READS`]).
    pub reads_disabled: bool,
    /// Demande une VM de scripts active.
    pub vm: bool,
    /// En exploration (signature probable) : seulement par `Citizen.InvokeNative`, avec le réglage.
    pub exploration: bool,
    /// L'angle qu'elle rend : en radians du jeu, en degrés au script.
    pub return_angle: Angle,
}

/// Le numéro d'une native, écrit en décimal ou en hexadécimal (`0x…`) ; zéro n'en est pas un.
pub fn read_id(text: &str) -> Option<u32> {
    let t = text.trim();
    let id = match t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
        None => t.parse().ok()?,
    };
    (id != 0).then_some(id)
}

fn is_name(t: &str) -> bool {
    let mut c = t.chars();
    c.next().is_some_and(|x| x.is_ascii_alphabetic() || x == '_') && c.all(|x| x.is_ascii_alphanumeric() || x == '_')
}

/// La case d'une valeur par défaut écrite dans la table.
fn read_default(kind: Kind, text: &str) -> Option<u64> {
    let integer = |t: &str| -> Option<i64> {
        match t.strip_prefix("0x") {
            Some(h) => u64::from_str_radix(h, 16).ok().map(|v| v as i64),
            None => t.parse().ok(),
        }
    };
    Some(match kind {
        Kind::Bool => match text {
            "vrai" | "true" | "1" => 1,
            "faux" | "false" | "0" => 0,
            _ => return None,
        },
        Kind::Integer => u64::from(i32::try_from(integer(text)?).ok()? as u32),
        Kind::Natural => u64::from(u32::try_from(integer(text)?).ok()?),
        Kind::Integer64 => integer(text)? as u64,
        Kind::Float => u64::from(text.parse::<f32>().ok()?.to_bits()),
        Kind::Hash => match integer(text) {
            Some(v) => u64::from(v as u32),
            None => u64::from(crate::hash::joaat(text.as_bytes())),
        },
        _ => return None,
    })
}

impl Native {
    /// Lit une ligne de table (sans son numéro).
    pub fn read(line: &str) -> Result<Native, String> {
        let c: Vec<&str> = line.split('\t').map(str::trim).collect();
        if c.len() < 4 {
            return Err(format!(
                "{} columns: expected at least 4 tab-separated columns (name, id, arguments, return type)",
                c.len()
            ));
        }
        if !is_name(c[0]) {
            return Err(format!("'{}' is not a function name", c[0]));
        }
        let id = read_id(c[1]).ok_or_else(|| format!("invalid id '{}' (expected a number above zero)", c[1]))?;
        let mut arguments = Vec::new();
        if !matches!(c[2], "" | "-" | "aucun") {
            for a in c[2].split(',').map(str::trim) {
                let (name, rest) = a.split_once(':').ok_or_else(|| format!("argument '{a}': expected name:type"))?;
                let (kind, default) = match rest.split_once('=') {
                    Some((g, d)) => (g.trim(), Some(d.trim())),
                    None => (rest.trim(), None),
                };
                let name = name.trim();
                if !is_name(name) {
                    return Err(format!("argument '{a}': '{name}' is not a valid name"));
                }
                let (kind, passing) = Passing::read(kind)
                    .filter(|g| g.0 != Kind::Nothing)
                    .ok_or_else(|| format!("argument '{a}': unknown type"))?;
                let default = match default {
                    Some(d) => Some(
                        read_default(kind, d)
                            .ok_or_else(|| format!("argument '{a}': invalid default value for this type"))?,
                    ),
                    None => None,
                };
                arguments.push(Argument { name: name.to_owned(), kind, passing, default, cache: name.starts_with('_'), angle: Angle::of(c[0], name), place: kind == Kind::Vector && Argument::is_place(name),
                    fields: if matches!(kind, Kind::Block(_) | Kind::Address(_)) { Field::of(c[0], name) } else { Arc::default() } });
            }
        }
        // Une valeur donnée par adresse se range d'abord en entier dans le bloc : elle doit y tenir aussi. Une sortie, non.
        let (mut slots, mut most) = (0, 0);
        for a in &arguments {
            most = most.max(slots + if a.passing == Passing::Out { a.slots() } else { a.kind.slots() });
            slots += a.slots();
        }
        let most = slots.max(most);
        if most > ARGUMENTS_SLOTS {
            return Err(format!("{most} argument slots, maximum {ARGUMENTS_SLOTS}"));
        }
        let return_kind = Kind::read(c[3])
            .filter(|g| !matches!(g, Kind::Block(17..) | Kind::Address(_) | Kind::EntityRef | Kind::IntegerRef | Kind::List))
            .ok_or_else(|| format!("return type '{}': unknown type", c[3]))?;
        // Le niveau de sûreté : `open` s'appelle, `vm` demande une VM de scripts active, `experimental`
        // seulement par `Citizen.InvokeNative` avec le réglage ; tout autre mot refuse la ligne.
        let (vm, exploration) = match c.get(5).copied().unwrap_or("") {
            "" | "open" => (false, false),
            "vm" => (true, false),
            "experimental" => (false, true),
            other => return Err(format!("call mode '{other}': expected 'open', 'vm', or 'experimental'")),
        };
        Ok(Native {
            name: c[0].to_owned(),
            id,
            arguments,
            return_kind,
            certainty: c.get(4).copied().unwrap_or("").to_owned(),
            guards: Vec::new(),
            reads_disabled: false,
            vm,
            exploration,
            return_angle: Angle::of(c[0], "return"),
        })
    }
}

/// La table des natives connues, par nom.
#[derive(Clone, Debug, Default)]
pub struct TableNatives {
    per_name: HashMap<String, Arc<Native>>,
    /// Les lectures des commandes coupées, par leur nom.
    disabled_reads: HashMap<String, Arc<Native>>,
    /// Les natives en exploration, par numéro : seulement par `Citizen.InvokeNative`.
    pub(crate) exploration: HashMap<u32, Arc<Native>>,
    /// Leur numéro, par leur nom.
    exploration_ids: HashMap<String, u32>,
    /// Les anciens noms, de natives ou de fonctions de la couche : le nouveau, et la version du changement.
    old_names: HashMap<String, (String, String)>,
    /// Les natives en exploration sont permises : les essais seulement.
    pub allowed_exploration: bool,
    /// Les lignes refusées : fichier, numéro de ligne, raison.
    pub refusal: Vec<String>,
    /// Les natives redéfinies par un fichier lu après (le dernier gagne).
    pub replaced: Vec<String>,
}

impl TableNatives {
    pub fn empty() -> TableNatives {
        TableNatives::default()
    }

    /// La table du dépôt, compilée dans le programme.
    pub fn builtin() -> TableNatives {
        TableNatives::guarded_by("")
    }

    /// La même, avec ce que l'hôte vérifie avant d'appeler une native fragile ([`crate::host::Host::native_guards`]).
    pub fn guarded_by(guards: &str) -> TableNatives {
        let mut t = TableNatives::default();
        for (i, line) in TABLE.lines().enumerate().filter(|(_, l)| !l.starts_with('#') && !l.is_empty()) {
            // En exploration, une native ne devient pas une fonction ; son nom sert aux messages.
            match Native::read(line) {
                Ok(n) if n.exploration => {
                    t.exploration_ids.insert(n.name.clone(), n.id);
                    t.exploration.insert(n.id, Arc::new(n));
                }
                _ => t.add(&format!("natives.tsv:{}", i + 1), line),
            }
        }
        t.add_old_names(OLD_NAMES);
        t.add_guards(guards);
        for (name, read) in DISABLED_READS {
            match t.per_name.get(read) {
                Some(n) => {
                    let native = Native { name: name.to_owned(), reads_disabled: true, ..(**n).clone() };
                    t.disabled_reads.insert(name.to_owned(), Arc::new(native));
                }
                None => t.refusal.push(format!("{name}: {read} is not open")),
            }
        }
        t
    }

    /// Les gardes, une par ligne : numéro, nom, garde, raison. Une ligne qui ne correspond à aucune native est refusée.
    fn add_guards(&mut self, text: &str) {
        for line in text.lines().filter(|l| !l.starts_with('#') && !l.starts_with("id\t") && !l.is_empty()) {
            let c: Vec<&str> = line.split('\t').collect();
            let native = c.first().and_then(|id| read_id(id)).and_then(|id| {
                self.per_name.values_mut().find(|n| n.id == id).or_else(|| self.exploration.get_mut(&id))
            });
            match native.and_then(|n| Some((Guard::read(c.get(2)?, n)?, n))) {
                Some((guard, native)) if c.len() == 4 && c[1] == native.name => Arc::make_mut(native).guards.push(guard),
                _ => self.refusal.push(format!("guards: {line}")),
            }
        }
    }

    /// Ajoute des noms remplacés : une ligne `#` ou l'en-tête, puis `ancien<TAB>nouveau<TAB>version`.
    pub fn add_old_names(&mut self, text: &str) {
        for line in text.lines().filter(|l| !l.starts_with('#') && !l.starts_with("ancien\t")) {
            if let [old, new, since] = line.trim_end().split('\t').collect::<Vec<_>>()[..] {
                self.old_names.insert(old.to_owned(), (new.to_owned(), since.to_owned()));
            }
        }
    }

    /// Le nom d'aujourd'hui d'un ancien nom, et la version du changement.
    pub fn renamed(&self, old: &str) -> Option<(&str, &str)> {
        self.old_names.get(old).map(|(new, since)| (new.as_str(), since.as_str()))
    }

    /// Ajoute les lignes d'un fichier (`origin` : son nom, pour les refus). Lignes vides et lignes `#` ignorées.
    pub fn add(&mut self, origin: &str, text: &str) {
        for (n, line) in text.lines().enumerate() {
            if line.trim().is_empty() || line.trim_start().starts_with('#') {
                continue;
            }
            match Native::read(line) {
                Ok(native) => {
                    if self.per_name.contains_key(&native.name) {
                        self.replaced.push(format!("{} (par {origin} ligne {})", native.name, n + 1));
                    }
                    self.per_name.insert(native.name.clone(), Arc::new(native));
                }
                Err(e) => self.refusal.push(format!("{origin} line {} rejected: {e}", n + 1)),
            }
        }
    }

    /// Ajoute les fichiers `.tsv` d'un dossier, dans l'ordre de leurs noms. Un dossier absent n'est pas une erreur.
    pub fn add_folder(&mut self, folder: &Path) {
        let mut files: Vec<_> = std::fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("tsv")))
            .collect();
        files.sort();
        for f in files {
            match std::fs::read_to_string(&f) {
                Ok(text) => self.add(&f.display().to_string(), &text),
                Err(e) => self.refusal.push(format!("cannot read {}: {e}", f.display())),
            }
        }
    }

    pub fn find(&self, name: &str) -> Option<&Arc<Native>> {
        self.per_name.get(name).or_else(|| self.disabled_reads.get(name))
    }

    /// Le numéro d'une native en exploration, par son nom (`Unnamed_…` pour celles qui n'en ont pas encore).
    pub(crate) fn experimental(&self, name: &str) -> Option<u32> {
        self.exploration_ids.get(name).copied()
    }

    pub(crate) fn names(&self) -> impl Iterator<Item = &str> {
        self.per_name.keys().map(String::as_str)
    }

    pub fn count(&self) -> usize {
        self.per_name.len()
    }

    /// Les natives, par ordre de nom.
    pub fn all(&self) -> Vec<&Arc<Native>> {
        let mut v: Vec<_> = self.per_name.values().collect();
        v.sort_by(|a, b| a.name.cmp(&b.name));
        v
    }
}

/// Le nom public de chaque native de la table, par son numéro.
pub fn public_names() -> HashMap<u32, &'static str> {
    let rows = TABLE.lines().filter(|l| !l.starts_with('#') && !l.is_empty());
    rows.filter_map(|l| {
        let mut c = l.split('\t');
        let name = c.next()?;
        Some((read_id(c.next()?)?, name))
    })
    .collect()
}

/// Les références d'entité du jeu (16 octets), rangées sous un numéro que le script garde. Zéro : pas d'entité. Un objet du décor garde son numéro tant
/// qu'il existe : le jeu oublie sa référence à chaque image, la couche en redemande une par son identité. Passé `KEPT`, les entités disparues depuis une
/// minute s'oublient ; leur numéro ne sert plus jamais.
#[derive(Default)]
pub(crate) struct Entities {
    host: Option<Arc<dyn Host>>,
    numbers: HashMap<[u64; 2], i64>,
    /// Les objets : leur numéro par leur identité, et l'inverse.
    objects: HashMap<u32, i64>,
    ids: HashMap<i64, u32>,
    packs: Vec<Option<Box<Pack>>>,
    /// Le dernier numéro donné.
    last: usize,
    /// Le ménage : la prochaine place à regarder, et l'heure du début de ce passage (ms).
    next: usize,
    started: u64,
}

const PACK: usize = 256;
/// Tant qu'il y en a moins, rien ne s'oublie.
const KEPT: usize = 8192;
/// Une entité absente à deux passages, espacés d'au moins ce temps, est oubliée.
const PASS_MS: u64 = 60_000;

/// 256 références de suite ; tout oublié, le paquet est rendu.
#[derive(Debug)]
struct Pack {
    references: [[u64; 2]; PACK],
    /// Absente au passage d'avant.
    gone: [bool; PACK],
    left: usize,
}

impl Entities {
    pub fn new(host: Option<Arc<dyn Host>>) -> Entities {
        Entities { host, ..Entities::default() }
    }

    pub fn number(&mut self, reference: [u64; 2]) -> i64 {
        if reference == [0, 0] {
            return 0;
        }
        if let Some(n) = self.numbers.get(&reference) {
            return *n;
        }
        let object = self.host.as_deref().and_then(|h| h.object_id(reference));
        if let Some(n) = object.and_then(|id| self.objects.get(&id)).copied() {
            self.renew(n, reference);
            return n;
        }
        let place = self.last;
        self.last += 1;
        if place.is_multiple_of(PACK) {
            self.packs.push(Some(Box::new(Pack { references: [[0, 0]; PACK], gone: [false; PACK], left: PACK })));
        }
        if let Some(Some(pack)) = self.packs.last_mut() {
            pack.references[place % PACK] = reference;
        }
        let n = self.last as i64;
        self.numbers.insert(reference, n);
        if let Some(id) = object {
            self.objects.insert(id, n);
            self.ids.insert(n, id);
        }
        n
    }

    /// Le même objet, sous la référence que le jeu lui donne maintenant.
    fn renew(&mut self, number: i64, reference: [u64; 2]) {
        let place = number as usize - 1;
        let Some(pack) = &mut self.packs[place / PACK] else { return };
        let old = std::mem::replace(&mut pack.references[place % PACK], reference);
        self.numbers.remove(&old);
        self.numbers.insert(reference, number);
    }

    /// `None` : un numéro jamais donné. Une entité oubliée se lit comme « pas d'entité ».
    pub fn reference(&mut self, number: i64) -> Option<[u64; 2]> {
        if number == 0 {
            return Some([0, 0]);
        }
        let place = usize::try_from(number).ok()?.checked_sub(1).filter(|&p| p < self.last)?;
        let reference = self.packs[place / PACK].as_ref().map_or([0, 0], |p| p.references[place % PACK]);
        if let (Some(id), Some(host)) = (self.ids.get(&number), self.host.as_deref())
            && !host.entity_exists(reference)
            && let Some(now) = host.object_reference(*id)
        {
            self.renew(number, now);
            return Some(now);
        }
        Some(reference)
    }

    /// Le ménage, un peu à chaque tick.
    pub fn forget(&mut self, now: u64) {
        let Some(host) = self.host.clone() else { return };
        if self.next == 0 {
            if self.numbers.len() < KEPT || now.saturating_sub(self.started) < PASS_MS {
                return;
            }
            self.started = now;
        }
        // Un passage tient en 4 096 ticks au plus, si longue que soit la table.
        let mut left = (self.numbers.len() / 4096).max(64);
        let mut looked = left * 32;
        // Le paquet en cours se remplit encore : il attend.
        let end = self.last / PACK * PACK;
        while left > 0 && looked > 0 && self.next < end {
            looked -= 1;
            let (rank, slot) = (self.next / PACK, self.next % PACK);
            let Some(pack) = &mut self.packs[rank] else {
                self.next = (rank + 1) * PACK;
                continue;
            };
            self.next += 1;
            let reference = pack.references[slot];
            if reference == [0, 0] {
                continue;
            }
            left -= 1;
            let number = self.next as i64;
            let gone = !self.ids.get(&number).map_or_else(|| host.entity_exists(reference), |&id| host.object_alive(id));
            if gone && pack.gone[slot] {
                pack.references[slot] = [0, 0];
                pack.left -= 1;
                self.numbers.remove(&reference);
                if let Some(id) = self.ids.remove(&number) {
                    self.objects.remove(&id);
                }
                if pack.left == 0 {
                    self.packs[rank] = None;
                }
            } else {
                pack.gone[slot] = gone;
            }
        }
        if self.next >= end {
            self.next = 0;
        }
    }

    #[cfg(test)]
    pub fn count(&self) -> usize {
        self.numbers.len()
    }
}

/// Ce que demande un appel bas niveau pour son retour (`Citizen.ResultAs…`), par le rang de sa marque.
pub(crate) const MARKS: [(&str, Kind); 8] = [
    ("ReturnResultAnyway", Kind::Integer64),
    ("ResultAsInteger", Kind::Integer),
    ("ResultAsLong", Kind::Integer64),
    ("ResultAsFloat", Kind::Float),
    ("ResultAsVector", Kind::Vector),
    ("ResultAsString", Kind::Text),
    ("ResultAsBoolean", Kind::Bool),
    ("ResultAsEntity", Kind::Entity),
];

/// Des octets à nous, dont seule l'adresse sert : une marque est un pointeur que Lua nous rend tel quel.
static ADDRESSES: [u8; MARKS.len() + 1] = [0; MARKS.len() + 1];

/// La marque de rang `rank` (celle du rang `MARKS.len()` : un fil qui attend un résultat).
pub(crate) fn mark(rank: usize) -> Value {
    Value::LightUserData(mlua::LightUserData(std::ptr::from_ref(&ADDRESSES[rank]).cast_mut().cast::<c_void>()))
}

/// Le marqueur de retour d'un appel convient-il au retour de la native ? `ResultAsInteger` vaut aussi pour un entier non
/// signé et une empreinte (CreateNewScriptedPedAmbientSpeech était refusée, 18/12/2026).
fn mark_fits(mark: Kind, returned: Kind) -> bool {
    mark == returned
        || (mark == Kind::Integer && matches!(returned, Kind::Natural | Kind::Hash | Kind::Model))
        || (mark == Kind::Integer64 && matches!(returned, Kind::Model | Kind::Hash64))
}

fn kind_mark(v: &Value) -> Option<Kind> {
    let Value::LightUserData(p) = v else { return None };
    MARKS.iter().enumerate().find(|(i, _)| mark(*i) == Value::LightUserData(*p)).map(|(_, (_, g))| *g)
}

/// Un entier de 64 bits : un nombre, ou son texte `'0x…'` (16 chiffres au plus), un nombre de Luau n'en gardant que 53.
fn wide(v: &Value) -> Option<u64> {
    let Value::String(s) = v else { return integer(v).map(|n| n as u64) };
    let text = s.to_str().ok()?;
    let digits = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X"))?;
    if digits.is_empty() || digits.len() > 16 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u64::from_str_radix(digits, 16).ok()
}

/// Un code de 64 bits, donné par un nom ou par lui-même en texte.
fn code_64(v: &Value) -> Option<u64> {
    if v.is_boolean() {
        return None;
    }
    wide(v).or_else(|| match v {
        Value::String(name) => Some(crate::hash::code64(&name.as_bytes().to_ascii_lowercase())),
        _ => None,
    })
}

/// Une empreinte, donnée par un nom ou par elle-même.
fn hash_32(v: &Value) -> Option<u32> {
    match v {
        Value::String(s) => Some(crate::hash::joaat(&s.as_bytes())),
        other => integer(other).map(|n| n as u32),
    }
}

/// Une liste de noms ou d'empreintes donnée par un script ; `None` : ce n'en est pas une.
pub(crate) fn hashes(v: &Value) -> Option<Vec<u32>> {
    let Value::Table(t) = v else { return None };
    t.sequence_values::<Value>().take(LIST_MAX).map(|one| hash_32(&one.ok()?)).collect()
}

/// Un modèle rendu au script : son empreinte, 0 sans modèle, son code de 64 bits en texte quand rien ne le nomme.
pub(crate) fn model_value(lua: &Lua, code: u64, known: Option<u32>) -> Result<Value, String> {
    match (code, known.or_else(|| crate::models::hash_of(code))) {
        (0, _) => Ok(Value::Integer(0)),
        (_, Some(hash)) => Ok(Value::Integer(i64::from(hash as i32))),
        (_, None) => wide_text(lua, code),
    }
}

/// Une valeur de 64 bits en texte, '0x…', comme [`wide`] la relit.
fn wide_text(lua: &Lua, n: u64) -> Result<Value, String> {
    lua.create_string(format!("0x{n:016x}")).map(Value::String).map_err(|e| e.to_string())
}

/// L'identité de 64 bits d'un modèle donné par son nom, son empreinte, ou elle-même en texte. Un modèle inconnu garde son empreinte :
/// le jeu répond qu'il n'existe pas.
pub(crate) fn model_id(v: &Value, host: &dyn Host) -> Option<u64> {
    let hash = match v {
        Value::String(s) => match wide(v) {
            Some(id) => u32::try_from(id).map_err(|_| id),
            None => Ok(crate::hash::joaat(&s.as_bytes())),
        },
        _ => {
            let n = integer(v)?;
            u32::try_from(n).or_else(|_| i32::try_from(n).map(|n| n as u32)).map_err(|_| n as u64)
        }
    };
    Some(match hash {
        Ok(0) => 0,
        Ok(hash) => host.model_id(hash).unwrap_or(u64::from(hash)),
        Err(id) => id,
    })
}

/// Une entité donnée à un appel bas niveau (`Citizen.EntityRef(number)`), pour la distinguer d'un entier.
pub(crate) struct EntityReference(pub i64);

/// Un réel pour `Citizen.InvokeNative` (`Citizen.Float(x)`) : Luau n'a qu'un genre de nombre, et un nombre qui tombe
/// juste (`1.0`) passerait en entier ; la marque le fait passer en réel de 32 bits.
pub(crate) struct MarkFloat(pub f64);

impl mlua::UserData for MarkFloat {}

impl mlua::UserData for EntityReference {}

/// Ce qu'un appel de native demande au moteur.
pub(crate) struct Call<'a> {
    pub host: &'a dyn Host,
    pub entities: &'a std::cell::RefCell<Entities>,
    pub tools: &'a Tools,
    /// Une garde l'a retenue sans bruit : elle n'a rien fait et rend zéro.
    pub refused: &'a std::cell::Cell<bool>,
    /// Ce qui a été dit au jeu, une fois l'appel fait.
    pub said: &'a std::cell::Cell<Said>,
    /// Ce qu'elle retirerait sert encore à une autre ressource : elle ne part pas.
    pub shared: &'a dyn Fn(&Said) -> bool,
}

/// Une native appelée, telle que le script l'a demandée : ses premières cases (la valeur, pour un argument par adresse) et sa réponse.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Said {
    pub arguments: [u64; Said::SLOTS],
    pub answer: u64,
}

impl Said {
    pub const SLOTS: usize = 5;

    pub fn of(block: &NativeBlock) -> Said {
        let mut said = Said { answer: block.returns[0], ..Said::default() };
        said.arguments.copy_from_slice(&block.arguments[..Said::SLOTS]);
        said
    }

    /// Note ces cases, posées à partir de la case `at`.
    fn note(&mut self, at: usize, slots: &[u64]) {
        for (kept, slot) in self.arguments.iter_mut().skip(at).zip(slots) {
            *kept = *slot;
        }
    }
}

fn float_32(v: f64) -> u64 {
    u64::from((v as f32).to_bits())
}

/// Les trois composantes d'un vecteur (x, y, z) : les deux cases de 16 octets du jeu.
fn vector_slots(c: [f64; 3]) -> [u64; 2] {
    [float_32(c[0]) | float_32(c[1]) << 32, float_32(c[2])]
}

pub(crate) fn table_vector(t: &mlua::Table, tools: &Tools) -> Option<[f64; 3]> {
    let mt = t.metatable()?;
    tools.vectors.contains(&mt).then(|| {
        let x = |i: usize| t.raw_get::<Option<f64>>(i).ok().flatten().unwrap_or(0.0);
        [x(1), x(2), x(3)]
    })
}

pub(crate) fn count(v: &Value) -> Option<f64> {
    match v {
        Value::Integer(i) => Some(*i as f64),
        Value::Number(n) => Some(*n),
        _ => None,
    }
}

pub(crate) fn integer(v: &Value) -> Option<i64> {
    match v {
        Value::Integer(i) => Some(*i),
        Value::Number(n) if n.fract() == 0.0 && n.abs() < 9.3e18 => Some(*n as i64),
        Value::Boolean(b) => Some(i64::from(*b)),
        _ => None,
    }
}

/// Un texte de Lua, terminé par un zéro, gardé jusqu'après l'appel ; rend son adresse.
/// Un objet de `n` octets à zéro, commençant par `bytes` ; son adresse, à 8 d'un multiple de 16. Comme ceux des scripts du jeu :
/// un en-tête de 8 octets, puis des champs alignés sur 16 que le jeu lit par VMOVAPS (aligné sur 16, la lecture d'un son
/// plantait, 18/12/2026). Il vit tant que `objects`.
pub(crate) fn object_address(bytes: &[u8], n: u16, objects: &mut Vec<Vec<u128>>) -> u64 {
    let mut raw = vec![0u8; usize::from(n) + 8];
    raw[8..8 + bytes.len()].copy_from_slice(bytes);
    let words = raw.chunks(16).map(|c| {
        let mut w = [0u8; 16];
        w[..c.len()].copy_from_slice(c);
        u128::from_le_bytes(w)
    });
    objects.push(words.collect());
    objects.last().map_or(0, |w| w.as_ptr() as u64 + 8)
}

/// Ce qu'une liste donnée par un script garde au plus.
const LIST_MAX: usize = 1024;

/// Une liste du jeu, faite par la couche : le compte à +8, la place à +0xC, la taille d'un élément à +0x10, les éléments à +0x28.
fn list_address(values: &[u32], objects: &mut Vec<Vec<u128>>) -> u64 {
    let count = values.len() as u32;
    let mut bytes = vec![0u8; 0x28];
    for (at, n) in [(8, count), (12, count), (16, 4)] {
        bytes[at..at + 4].copy_from_slice(&n.to_le_bytes());
    }
    bytes.extend(values.iter().flat_map(|v| v.to_le_bytes()));
    object_address(&bytes, bytes.len() as u16, objects)
}

fn text_address(s: &mlua::LuaString, guards: &mut Vec<Vec<u8>>) -> u64 {
    let mut t = s.as_bytes().to_vec();
    t.push(0);
    guards.push(t);
    guards.last().map_or(0, |t| t.as_ptr() as u64)
}

/// Lit le retour d'un bloc selon son genre. `asked` : l'entité questionnée, sur qui se lit le nom de son modèle.
fn read_return(lua: &Lua, kind: Kind, block: &NativeBlock, a: &Call, asked: Option<[u64; 2]>) -> Result<MultiValue, String> {
    let returned = [block.returns[0], block.returns[1]];
    let value = match kind {
        Kind::Nothing | Kind::Address(_) | Kind::EntityRef | Kind::IntegerRef | Kind::List => return Ok(MultiValue::new()),
        Kind::Block(n) => {
            let bytes: Vec<u8> = returned.iter().flat_map(|w| w.to_le_bytes()).take(usize::from(n)).collect();
            Value::String(lua.create_string(&bytes).map_err(|e| e.to_string())?)
        }
        Kind::Model => match asked.and_then(|e| a.host.entity_model_hash(e, returned[0])) {
            Some(hash) => model_value(lua, returned[0], Some(hash))?,
            None => read_value(lua, kind, returned, a)?,
        },
        kind => read_value(lua, kind, returned, a)?,
    };
    Ok(MultiValue::from_vec(vec![value]))
}

/// Une valeur du jeu, dans deux cases, rendue au script.
fn read_value(lua: &Lua, kind: Kind, r: [u64; 2], a: &Call) -> Result<Value, String> {
    Ok(match kind {
        Kind::Nothing | Kind::Block(_) | Kind::Address(_) | Kind::EntityRef | Kind::IntegerRef | Kind::List => Value::Nil,
        Kind::Integer | Kind::Hash => Value::Integer(i64::from(r[0] as u32 as i32)),
        Kind::Natural => Value::Integer(i64::from(r[0] as u32)),
        // Au-delà de 2^53 un nombre de Luau s'arrondit : en texte, comme il se donne.
        Kind::Integer64 | Kind::Hash64 if (r[0] as i64).unsigned_abs() > 1 << 53 => wide_text(lua, r[0])?,
        Kind::Integer64 | Kind::Hash64 => Value::Integer(r[0] as i64),
        // L'empreinte, comme `GetHashKey` ; un modèle que rien ne nomme garde son identité, en texte.
        Kind::Model => model_value(lua, r[0], a.host.model_hash(r[0]))?,
        Kind::Float => Value::Number(f64::from(f32::from_bits(r[0] as u32))),
        Kind::Bool => Value::Boolean(r[0] != 0),
        Kind::Entity => Value::Integer(a.entities.borrow_mut().number([r[0], r[1]])),
        Kind::Vector => {
            let f = |bits: u64| f64::from(f32::from_bits(bits as u32));
            let v = ScriptValue::Vector3([f(r[0]), f(r[0] >> 32), f(r[1])]);
            to_lua(lua, &v, Some(a.tools), &|_| {}).map_err(|e| e.to_string())?
        }
        Kind::Text => match r[0] {
            0 => Value::Nil,
            address => match a.host.read_text(address) {
                Some(t) => Value::String(lua.create_string(&t).map_err(|e| e.to_string())?),
                None => Value::Nil,
            },
        },
    })
}

/// La variable d'un argument par adresse, alignée sur 16, commençant par les cases données. De la place en plus : une native qui
/// écrit un peu plus que prévu ne touche pas la mémoire d'à côté.
fn variable(slots: &[u64]) -> Vec<u128> {
    let mut memory: Vec<u128> = slots.chunks(2).map(|c| u128::from(c[0]) | u128::from(c.get(1).copied().unwrap_or(0)) << 64).collect();
    memory.resize(memory.len() + 4, 0);
    memory
}

/// Ce qu'une native a laissé dans la variable d'un argument.
fn read_variable(lua: &Lua, kind: Kind, memory: &[u128], a: &Call) -> Result<Value, String> {
    match kind {
        Kind::Block(n) => {
            let bytes: Vec<u8> = memory.iter().flat_map(|w| w.to_le_bytes()).take(usize::from(n)).collect();
            lua.create_string(&bytes).map(Value::String).map_err(|e| e.to_string())
        }
        // Un booléen s'écrit sur un octet.
        Kind::Bool => Ok(Value::Boolean(memory[0] as u8 != 0)),
        kind => read_value(lua, kind, [memory[0] as u64, (memory[0] >> 64) as u64], a),
    }
}

/// Une liste que le jeu vient de faire, en table : des nombres de 32 bits (comme `GetHashKey` les rend), ou, quand un élément en a
/// plusieurs, une table par élément. Vide si le jeu n'a rien fait.
fn read_list(lua: &Lua, address: u64, host: &dyn Host) -> Result<Value, String> {
    let (stride, bytes) = if address == 0 { None } else { host.game_list(address) }.unwrap_or((4, Vec::new()));
    let word = |b: &[u8]| i64::from(i32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let table = if stride == 4 {
        lua.create_sequence_from(bytes.chunks_exact(4).map(word))
    } else {
        let rows: mlua::Result<Vec<_>> = bytes.chunks_exact((stride as usize).max(4)).map(|row| lua.create_sequence_from(row.chunks_exact(4).map(word))).collect();
        rows.and_then(|r| lua.create_sequence_from(r))
    };
    table.map(Value::Table).map_err(|e| e.to_string())
}

/// Les natives dont un bloc rendu porte l'adresse d'une liste du jeu (à cet octet du bloc) : la liste est lue aussitôt, depuis la mémoire que la
/// native vient d'écrire, et rendue en plus, comme une liste rendue par adresse. Jamais une adresse donnée par un script.
const BLOCK_LISTS: &[(&str, usize)] = &[("ItemDatabaseGetAcquireCost", 16)];

fn read_block_list(lua: &Lua, memory: &[u128], at: usize, size: u16, host: &dyn Host) -> Result<Value, String> {
    let bytes: Vec<u8> = memory.iter().flat_map(|w| w.to_le_bytes()).take(usize::from(size)).collect();
    let address = bytes.get(at..at + 8).map(|b| u64::from_le_bytes(b.try_into().unwrap_or_default())).unwrap_or(0);
    read_list(lua, address, host)
}

fn return_slots(kind: Kind) -> u32 {
    match kind {
        Kind::Nothing | Kind::Address(_) | Kind::EntityRef | Kind::IntegerRef | Kind::List => 0,
        // Un identifiant de seize octets, dans les deux cases.
        Kind::Block(n) => u32::from(n).div_ceil(8),
        g => g.slots() as u32,
    }
}

impl Native {
    /// Appelle la native avec les arguments du script, convertis d'après la table.
    pub(crate) fn call(&self, lua: &Lua, arguments: MultiValue, a: &Call) -> Result<MultiValue, String> {
        let mut block = NativeBlock::default();
        let mut guards: Vec<Vec<u8>> = Vec::new();
        // Les objets par adresse, alignés sur 16 octets, tenus jusqu'au retour de la native.
        let mut objects: Vec<Vec<u128>> = Vec::new();
        let mut given = arguments.into_iter().peekable();
        let mut slot = 0usize;
        // Les variables à rendre au script : leur genre, leur rang dans `objects`, si c'est une liste du jeu, et son angle.
        let mut variables: Vec<(Kind, usize, bool, Angle)> = Vec::new();
        let mut said = Said::default();
        for (rank, arg) in self.arguments.iter().enumerate() {
            if arg.cache {
                block.arguments[slot] = arg.default.unwrap_or(0);
            } else if arg.passing != Passing::Out {
                self.place(rank, &mut given, &mut block, slot, &mut guards, &mut objects, a)?;
                match (arg.kind, objects.last()) {
                    (Kind::IntegerRef, Some(number)) => said.note(slot, &[number[0] as u64]),
                    _ => said.note(slot, &block.arguments[slot..slot + arg.kind.slots()]),
                }
            }
            if arg.passing != Passing::Value {
                let mut memory = if arg.passing == Passing::Out {
                    variable(&vec![0; arg.kind.slots()])
                } else {
                    let value = slot..slot + arg.kind.slots();
                    let memory = variable(&block.arguments[value.clone()]);
                    block.arguments[value].fill(0);
                    memory
                };
                block.arguments[slot] = memory.as_mut_ptr() as u64;
                if arg.passing != Passing::In {
                    variables.push((arg.kind, objects.len(), arg.is_list(), arg.angle));
                }
                objects.push(memory);
            }
            slot += arg.slots();
        }
        block.argument_slots = slot as u32;
        block.return_slots = return_slots(self.return_kind);
        let asked = self.arguments.first().is_some_and(|a| a.kind == Kind::Entity).then(|| [block.arguments[0], block.arguments[1]]);
        // Refusée par sa garde, la native n'est pas appelée : elle rend zéro, comme pour une entité qu'elle ne trouve pas.
        if self.guards.contains(&Guard::Room) && a.host.entity_room() < FOUND {
            return Err(format!("{}: the game has no room left for found entities in this frame: wait for the next one, Wait(0), between two searches", self.name));
        }
        let door = self.guards.contains(&Guard::Doors).then(|| (self.arguments[0].kind == Kind::Integer64, block.arguments[0]));
        if door.is_some_and(|(by_number, door)| !door_has_a_place(a.host, by_number, door)) {
            let n = doors(|all| all.asked.len());
            return Err(format!("{}: scripts hold {n} different doors already, and the game stops when it has no place left for one: ask only for the doors near the player", self.name));
        }
        for guard in &self.guards {
            if let Guard::Reserve(name, spare) = guard
                && let Some(left) = a.host.free_places(name).filter(|left| left <= spare)
            {
                return Err(format!("{}: the game has {left} places left for these, kept for itself, and it stops when it has none: give back the ones you no longer need", self.name));
            }
        }
        let allowed = self.allowed(&block, a.host)?;
        a.refused.set(!allowed);
        if allowed && (a.shared)(&said) {
            return read_return(lua, self.return_kind, &NativeBlock::default(), a, None);
        }
        if allowed {
            if self.reads_disabled {
                a.host.read_disabled_controls(true);
            }
            let called = a.host.call_native(self.id, &mut block);
            if self.reads_disabled {
                a.host.read_disabled_controls(false);
            }
            called.map_err(|e| format!("{}: {e}", self.name))?;
            said.answer = block.returns[0];
            a.said.set(said);
            if door.is_some() && self.return_kind == Kind::Integer64 {
                doors(|all| all.numbers.insert(block.returns[0]));
            }
        }
        let mut result = read_return(lua, self.return_kind, &block, a, asked)?;
        if self.return_angle != Angle::No {
            result = result.into_iter().map(|v| self.return_angle.value(v)).collect();
        }
        let block_list = BLOCK_LISTS.iter().find(|(name, _)| *name == self.name).map(|&(_, at)| at);
        for (kind, rank, list, angle) in variables {
            let value = if list { read_list(lua, objects[rank][0] as u64, a.host) } else { read_variable(lua, kind, &objects[rank], a) };
            result.push_back(angle.value(value?));
            if let (Kind::Block(size), Some(at)) = (kind, block_list) {
                result.push_back(read_block_list(lua, &objects[rank], at, size, a.host)?);
            }
        }
        drop(guards);
        drop(objects);
        Ok(result)
    }

    /// Les arguments d'un appel demandé par le serveur, un par argument du jeu, sans Lua : le client n'a plus qu'à les ranger. Une entité reste
    /// son numéro réseau.
    pub(crate) fn plain(&self, given: Vec<Value>) -> Result<Vec<ScriptValue>, String> {
        let mut given = given.into_iter().peekable();
        let mut plain = Vec::new();
        for (rank, arg) in self.arguments.iter().enumerate().filter(|(_, a)| !a.cache) {
            let expected = |what: &str, v: &Value| format!("{}: argument {} ({}): expected {what}, got {}", self.name, rank + 1, arg.name, v.type_name());
            if arg.kind == Kind::Vector && !matches!(given.peek(), Some(Value::Vector(_))) {
                let mut c = [0.0; 3];
                for x in &mut c {
                    let v = given.next().unwrap_or(Value::Nil);
                    *x = count(&v).ok_or_else(|| expected("a vector or three numbers", &v))?;
                }
                plain.push(ScriptValue::Vector3(c));
                continue;
            }
            let v = given.next().unwrap_or(Value::Nil);
            plain.push(match (arg.kind, &v) {
                (_, Value::Nil) if rank > 0 => ScriptValue::Nil,
                (Kind::Vector, Value::Vector(v)) => ScriptValue::Vector3([v.x().into(), v.y().into(), v.z().into()]),
                (Kind::Entity | Kind::Integer | Kind::Natural, v) => ScriptValue::Integer(integer(v).ok_or_else(|| expected("an integer", v))?),
                (Kind::Hash, Value::String(s)) => ScriptValue::Integer(crate::hash::joaat(&s.as_bytes()).into()),
                (Kind::Hash, v) => ScriptValue::Integer(integer(v).ok_or_else(|| expected("a name or a hash", v))?),
                (Kind::Float, v) => ScriptValue::Float(count(v).filter(|x| x.is_finite()).ok_or_else(|| expected("a number", v))?),
                (Kind::Bool, Value::Boolean(b)) => ScriptValue::Boolean(*b),
                (Kind::Bool, v) => ScriptValue::Boolean(integer(v).ok_or_else(|| expected("a boolean", v))? != 0),
                (_, v) => return Err(expected("a simple value", v)),
            });
        }
        Ok(plain)
    }

    /// L'appel, avec les arguments de [`Native::plain`] ; les mêmes gardes que pour un script d'ici.
    pub(crate) fn call_plain(&self, values: &[ScriptValue], host: &dyn Host) -> Result<(), String> {
        let mut block = NativeBlock::default();
        let (mut slot, mut given) = (0, values.iter());
        for arg in self.arguments.iter() {
            let value = if arg.cache { &ScriptValue::Nil } else { given.next().unwrap_or(&ScriptValue::Nil) };
            let at = &mut block.arguments[slot..];
            match (arg.kind, value) {
                (Kind::Entity, &ScriptValue::Integer(0) | ScriptValue::Nil) => {}
                (Kind::Entity, &ScriptValue::Integer(id)) => {
                    let reference = host.network_entity(id).ok_or_else(|| format!("{}: entity {id} is not here", self.name))?;
                    at[..2].copy_from_slice(&reference);
                }
                (_, ScriptValue::Nil) => at[0] = arg.default.unwrap_or(0),
                (Kind::Vector, &ScriptValue::Vector3(c)) => at[..2].copy_from_slice(&vector_slots(c.map(|x| arg.angle.to_game(x)))),
                (Kind::Integer, &ScriptValue::Integer(n)) => at[0] = n as i32 as i64 as u64,
                (Kind::Natural | Kind::Hash, &ScriptValue::Integer(n)) => at[0] = u64::from(n as u32),
                (Kind::Float, &ScriptValue::Float(x)) if x.is_finite() && x.abs() <= f64::from(f32::MAX) => at[0] = float_32(arg.angle.to_game(x)),
                (Kind::Bool, &ScriptValue::Boolean(b)) => at[0] = u64::from(b),
                _ => return Err(format!("{}: argument {} cannot be read", self.name, arg.name)),
            }
            slot += arg.slots();
        }
        (block.argument_slots, block.return_slots) = (slot as u32, return_slots(self.return_kind));
        if self.allowed(&block, host)? {
            host.call_native(self.id, &mut block).map_err(|e| format!("{}: {e}", self.name))?;
        }
        Ok(())
    }

    /// Faux : refusée sans bruit, elle rend zéro.
    fn allowed(&self, block: &NativeBlock, host: &dyn Host) -> Result<bool, String> {
        let Some(guard) = self.guards.iter().find(|g| !self.passes(g, block, host)) else { return Ok(true) };
        let (at, range) = match guard {
            Guard::Strict(at, 0) => (at, "can only be 0".to_owned()),
            Guard::Strict(at, last) => (at, format!("goes from 0 to {last}")),
            Guard::OrNone(at, last) => (at, format!("goes from 0 to {last}, or -1 for none")),
            _ => return Ok(false),
        };
        Err(format!("{}: {} {range}", self.name, self.arguments[*at].name))
    }

    fn passes(&self, guard: &Guard, block: &NativeBlock, host: &dyn Host) -> bool {
        let mut slot = 0;
        for (rank, arg) in self.arguments.iter().enumerate() {
            let given = block.arguments[slot];
            let good = match guard {
                Guard::Entities => {
                    arg.kind != Kind::Entity || arg.passing != Passing::Value || host.entity_exists([given, block.arguments[slot + 1]])
                }
                Guard::UpTo(at, last) | Guard::Strict(at, last) => rank != *at || (0..=*last).contains(&(given as i64)),
                // Le jeu lit un entier de 32 bits.
                Guard::OrNone(at, last) => rank != *at || (-1..=*last).contains(&i64::from(given as i32)),
                Guard::Parts(at, needed) => rank != *at || host.has_parts([given, block.arguments[slot + 1]], false, *needed),
                Guard::VehicleParts(at, needed) => rank != *at || host.has_parts([given, block.arguments[slot + 1]], true, *needed),
                Guard::Room | Guard::Doors | Guard::Reserve(..) => true,
            };
            if !good {
                return false;
            }
            slot += arg.slots();
        }
        true
    }

    /// Convertit l'argument de ce rang et le pose dans ses cases.
    #[allow(clippy::too_many_arguments)]
    fn place(
        &self,
        rank: usize,
        given: &mut std::iter::Peekable<impl Iterator<Item = Value>>,
        block: &mut NativeBlock,
        slot: usize,
        guards: &mut Vec<Vec<u8>>,
        objects: &mut Vec<Vec<u128>>,
        a: &Call,
    ) -> Result<(), String> {
        let arg = &self.arguments[rank];
        let expected = |what: &str, v: &Value| -> String {
            format!("{}: argument {} ({}): expected {what}, got {}", self.name, rank + 1, arg.name, v.type_name())
        };
        match arg.kind {
            Kind::Vector => {
                let c = match given.peek() {
                    Some(Value::Vector(v)) => {
                        let c = [f64::from(v.x()), f64::from(v.y()), f64::from(v.z())];
                        given.next();
                        c
                    }
                    Some(Value::Table(t)) => {
                        let c = table_vector(t, a.tools)
                            .ok_or_else(|| expected("a vector or three numbers", &Value::Table(t.clone())))?;
                        given.next();
                        c
                    }
                    _ => {
                        let mut c = [0.0; 3];
                        for x in &mut c {
                            match given.next() {
                                None | Some(Value::Nil) => {}
                                Some(v) => {
                                    *x = count(&v).ok_or_else(|| expected("a vector or three numbers", &v))?;
                                }
                            }
                        }
                        c
                    }
                };
                let c = c.map(|x| arg.angle.to_game(x));
                if let Some(fault) = vector_fault(c, arg.place) {
                    return Err(format!("{}: argument {} ({}): {fault}", self.name, rank + 1, arg.name));
                }
                block.arguments[slot..slot + 2].copy_from_slice(&vector_slots(c));
            }
            kind => {
                let v = given.next().unwrap_or(Value::Nil);
                // Un entier par référence n'a pas de défaut : le jeu lirait l'adresse 0.
                if matches!(v, Value::Nil) && kind != Kind::IntegerRef && arg.fields.is_empty() {
                    block.arguments[slot] = arg.default.unwrap_or(0);
                    return Ok(());
                }
                match kind {
                    Kind::Integer => {
                        let n = integer(&v).ok_or_else(|| expected("an integer", &v))?;
                        block.arguments[slot] = n as i32 as i64 as u64;
                    }
                    Kind::IntegerRef => {
                        let n = integer(&v).ok_or_else(|| expected("an integer", &v))?;
                        objects.push(vec![u128::from(n as u32)]);
                        block.arguments[slot] = objects.last().map_or(0, |w| w.as_ptr() as u64);
                    }
                    Kind::Natural => {
                        let n = integer(&v).ok_or_else(|| expected("an integer", &v))?;
                        block.arguments[slot] = u64::from(n as u32);
                    }
                    Kind::Integer64 => {
                        let n = wide(&v).ok_or_else(|| expected("an integer or '0x…' text", &v))?;
                        if arg.is_list() && n != 0 {
                            return Err(format!("{}: argument {} ({}) is made by the game: leave it out", self.name, rank + 1, arg.name));
                        }
                        block.arguments[slot] = n;
                    }
                    Kind::Model => {
                        block.arguments[slot] = model_id(&v, a.host).ok_or_else(|| expected("a model name or its hash", &v))?;
                    }
                    Kind::Float => {
                        //
                        let x = match &v {
                            Value::UserData(u) if u.is::<MarkFloat>() => u.borrow::<MarkFloat>().map(|r| r.0).ok(),
                            other => count(other),
                        }
                        .ok_or_else(|| expected("a number", &v))?;
                        if !x.is_finite() || x.abs() > f64::from(f32::MAX) {
                            return Err(expected("a finite number", &v));
                        }
                        block.arguments[slot] = float_32(arg.angle.to_game(x));
                    }
                    Kind::Bool => {
                        block.arguments[slot] = match &v {
                            Value::Boolean(b) => u64::from(*b),
                            other => u64::from(integer(other).ok_or_else(|| expected("a boolean", other))? != 0),
                        }
                    }
                    Kind::Hash => block.arguments[slot] = u64::from(hash_32(&v).ok_or_else(|| expected("a name or a hash", &v))?),
                    Kind::Hash64 => block.arguments[slot] = code_64(&v).ok_or_else(|| expected("a name or its '0x…' text", &v))?,
                    Kind::List => {
                        let values = hashes(&v).ok_or_else(|| format!("{}: argument {} ({}): expected a list of names or hashes", self.name, rank + 1, arg.name))?;
                        block.arguments[slot] = list_address(&values, objects);
                    }
                    Kind::Entity | Kind::EntityRef => {
                        let number = integer(&v).ok_or_else(|| expected("an entity", &v))?;
                        let reference = a.entities.borrow_mut().reference(number).ok_or_else(|| {
                            format!(
                                "{}: argument {} ({}): {number} is not an entity returned by a native",
                                self.name,
                                rank + 1,
                                arg.name
                            )
                        })?;
                        if arg.kind == Kind::EntityRef {
                            // La variable, alignée sur 16 comme celles des scripts, vit jusqu'au retour.
                            objects.push(vec![u128::from(reference[0]) | (u128::from(reference[1]) << 64)]);
                            block.arguments[slot] = objects.last().map_or(0, |w| w.as_ptr() as u64);
                        } else {
                            block.arguments[slot..slot + 2].copy_from_slice(&reference);
                        }
                    }
                    Kind::Text => match &v {
                        Value::String(s) => block.arguments[slot] = text_address(s, guards),
                        other => return Err(expected("a string", other)),
                    },
                    Kind::Block(n) | Kind::Address(n) => {
                        let here = |e: String| format!("{}: argument {} ({}): {e}", self.name, rank + 1, arg.name);
                        let bytes = match &v {
                            Value::String(s) => s.as_bytes().to_vec(),
                            Value::Table(t) if !arg.fields.is_empty() => blocks::pack(&arg.fields, Some(t), usize::from(n), a).map_err(here)?,
                            // Rien de donné, et rien d'obligatoire : les réglages d'origine.
                            Value::Nil if blocks::all_optional(&arg.fields) => blocks::pack(&arg.fields, None, usize::from(n), a).map_err(here)?,
                            other if arg.fields.is_empty() => return Err(expected("a byte string (string.pack)", other)),
                            other => return Err(expected(&format!("a table ({})", blocks::names(&arg.fields)), other)),
                        };
                        if bytes.len() > usize::from(n) {
                            return Err(here(format!("{} bytes given, maximum {n}", bytes.len())));
                        }
                        if let Kind::Address(_) = kind {
                            block.arguments[slot] = object_address(&bytes, n, objects);
                        } else {
                            for (i, chunk) in bytes.chunks(8).enumerate() {
                                let mut m = [0u8; 8];
                                m[..chunk.len()].copy_from_slice(chunk);
                                block.arguments[slot + i] = u64::from_le_bytes(m);
                            }
                        }
                    }
                    Kind::Nothing | Kind::Vector => {}
                }
            }
        }
        Ok(())
    }
}

/// `Citizen.InvokeNative(native, …)` : chaque argument prend la place de son genre Lua (entier, réel de 32 bits,
/// booléen, texte par adresse, vecteur, `Citizen.EntityRef`), et une marque `Citizen.ResultAs…()` dit comment lire le
/// retour (sans marque : rien). La native : son nom, ou son numéro dans la table.
pub(crate) fn invoke(
    lua: &Lua,
    arguments: MultiValue,
    a: &Call,
    table: &TableNatives,
) -> Result<MultiValue, String> {
    let mut given = arguments.into_iter();
    let id = match given.next() {
        Some(Value::Integer(v)) => u32::try_from(v).ok().filter(|&v| v != 0),
        Some(Value::Number(v)) if v.is_finite() && v >= 0.0 && v < (1u64 << 53) as f64 && v.fract() == 0.0 => {
            u32::try_from(v as u64).ok().filter(|&v| v != 0)
        }
        Some(Value::String(s)) => {
            let t = s.to_string_lossy();
            let current = table.renamed(&t).and_then(|(new, _)| table.find(new));
            table.find(&t).or(current).map(|n| n.id).or_else(|| table.experimental(&t)).or_else(|| read_id(&t))
        }
        _ => None,
    }
    .ok_or(
        "Macca.InvokeNative: a native is expected (its name, or its id in the table)",
    )?;
    if a.host.requires_signature() {
        // Chemin de compatibilité en jeu. La table fournie au moteur est celle du programme.
        let native = match table.per_name.values().find(|n| n.id == id) {
            Some(n) => n,
            None => match table.exploration.get(&id) {
                Some(n) if table.allowed_exploration => n,
                Some(n) => {
                    return Err(format!(
                        "{} ({id}) is marked for exploration: closed until it is verified in the native table",
                        n.name
                    ));
                }
                None => return Err(format!("native {id} is closed or has no known signature")),
            },
        };
        let mut args = Vec::new();
        let mut return_mark = None;
        for value in given {
            if let Some(g) = kind_mark(&value) {
                if return_mark.replace(g).is_some() { return Err("multiple return type markers".into()); }
                continue;
            }
            if let Value::UserData(u) = &value
                && !u.is::<MarkFloat>()
            {
                let n = u.borrow::<EntityReference>().map_err(|_| "expected an entity reference")?.0;
                args.push(Value::Integer(n));
            } else {
                args.push(value);
            }
        }
        if return_mark.is_some_and(|g| !mark_fits(g, native.return_kind)) {
            return Err(format!("{}: incompatible return type marker", native.name));
        }
        let mut result = native.call(lua, MultiValue::from_vec(args), a)?;
        if return_mark.is_none() && native.return_kind != Kind::Nothing {
            result.pop_front();
        }
        return Ok(result);
    }
    let mut block = NativeBlock::default();
    let mut guards: Vec<Vec<u8>> = Vec::new();
    let mut return_kind = Kind::Nothing;
    let mut slot = 0usize;
    for (rank, v) in given.enumerate() {
        if let Some(kind) = kind_mark(&v) {
            return_kind = kind;
            continue;
        }
        let slots: [u64; 2];
        let n = match &v {
            Value::Nil => {
                slots = [0, 0];
                1
            }
            Value::Boolean(b) => {
                slots = [u64::from(*b), 0];
                1
            }
            Value::Integer(i) => {
                slots = [*i as u64, 0];
                1
            }
            Value::Number(x) => {
                slots = [float_32(*x), 0];
                1
            }
            Value::String(s) => {
                slots = [text_address(s, &mut guards), 0];
                1
            }
            Value::Table(t) => {
                let vector = table_vector(t, a.tools).ok_or_else(|| {
                    format!("Macca.InvokeNative: argument {}: tables are not supported (vectors are allowed)", rank + 1)
                })?;
                slots = vector_slots(vector);
                2
            }
            Value::Vector(v) => {
                slots = vector_slots([f64::from(v.x()), f64::from(v.y()), f64::from(v.z())]);
                2
            }
            Value::UserData(u) if u.is::<MarkFloat>() => {
                let x = u.borrow::<MarkFloat>().map(|r| r.0).unwrap_or(0.0);
                slots = [float_32(x), 0];
                1
            }
            Value::UserData(u) => {
                let number = u
                    .borrow::<EntityReference>()
                    .map_err(|_| format!("Macca.InvokeNative: argument {}: unsupported type", rank + 1))?
                    .0;
                slots = a.entities.borrow_mut().reference(number).ok_or_else(|| {
                    format!(
                        "Macca.InvokeNative: argument {}: {number} is not an entity returned by a native",
                        rank + 1
                    )
                })?;
                2
            }
            other => {
                let kind = other.type_name();
                return Err(format!("Macca.InvokeNative: argument {}: unsupported type {kind}", rank + 1));
            }
        };
        if slot + n > ARGUMENTS_SLOTS {
            return Err(format!("Macca.InvokeNative: more than {ARGUMENTS_SLOTS} argument slots"));
        }
        block.arguments[slot..slot + n].copy_from_slice(&slots[..n]);
        slot += n;
    }
    block.argument_slots = slot as u32;
    block.return_slots = return_slots(return_kind);
    a.host.call_native(id, &mut block).map_err(|e| format!("native {id}: {e}"))?;
    let result = read_return(lua, return_kind, &block, a, None);
    drop(guards);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tout angle d'une native ouverte est dans natives/angles.tsv (converti, ou déclaré « aucun ») ; chaque ligne nomme une native ouverte
    /// et un de ses arguments.
    #[test]
    fn every_angle_is_declared() {
        let t = TableNatives::builtin();
        let looks = |name: &str| {
            let n = name.to_lowercase();
            ["heading", "angle", "yaw", "pitch", "roll", "rot", "direction", "orientation", "bearing", "turn", "spin", "degrees", "radians", "euler"]
                .iter()
                .any(|w| n.contains(w))
        };
        let declared: Vec<Vec<&str>> =
            ANGLES.lines().filter(|l| !l.starts_with('#') && !l.starts_with("native\t") && !l.is_empty()).map(|l| l.split('\t').collect()).collect();
        let has = |native: &str, argument: &str| declared.iter().any(|c| c[0] == native && c[1] == argument);
        let mut missing = Vec::new();
        for n in t.all() {
            for a in n.arguments.iter().filter(|a| matches!(a.kind, Kind::Float | Kind::Vector) && looks(&a.name)) {
                if !has(&n.name, &a.name) {
                    missing.push(format!("{} {}", n.name, a.name));
                }
            }
            if matches!(n.return_kind, Kind::Float | Kind::Vector) && looks(&n.name) && !has(&n.name, "return") {
                missing.push(format!("{} return", n.name));
            }
        }
        assert!(missing.is_empty(), "à déclarer dans natives/angles.tsv : {missing:?}");
        for c in &declared {
            assert!((c.len() == 5 || c.len() == 6 && c[5].parse::<f64>().is_ok()) && matches!(c[2], "angle" | "cap" | "rotation" | "aucun") && matches!(c[3], "radians" | "degrés" | "-"), "ligne : {c:?}");
            let n = t.all().into_iter().find(|n| n.name == c[0]).unwrap_or_else(|| panic!("{} n'est pas ouverte", c[0]));
            assert!(c[1] == "return" || n.arguments.iter().any(|a| a.name == c[1]), "{} n'a pas d'argument {}", c[0], c[1]);
        }
        let named = |name: &str| t.all().into_iter().find(|n| n.name == name).unwrap();
        assert!(named("SetEntityHeading").arguments.iter().any(|a| a.angle == Angle::Plain(None)));
        assert_eq!((named("GetEntityHeading").return_angle, named("GetEntityRotation").return_angle), (Angle::Heading(None), Angle::Plain(None)));
        assert!(named("LaunchEntityTowardsPoint").arguments.iter().all(|a| a.angle == Angle::No), "déjà en degrés");
    }

    /// Mesure (`cargo test --release -- --ignored the_table_is_read_fast --nocapture`) : le temps de lire la table, une fois par lancement du jeu.
    #[test]
    #[ignore = "mesure"]
    fn the_table_is_read_fast() {
        let _ = TableNatives::builtin();
        let start = std::time::Instant::now();
        for _ in 0..10 {
            assert!(TableNatives::builtin().count() > 2000);
        }
        println!("table des natives : {:.1} ms", start.elapsed().as_secs_f64() * 100.0);
    }

    /// Un angle fait l'aller et retour ; un cap sort de 0 à 360, 360 exclu, même après l'arrondi d'un réel de 32 bits.
    #[test]
    fn a_heading_goes_from_0_to_360() {
        let plain = Angle::Plain(None);
        assert_eq!(plain.to_script(plain.to_game(-90.0)), -90.0);
        assert_eq!((Angle::No.to_game(90.0), Angle::No.to_script(1.5)), (90.0, 1.5));
        let read = |radians: f32| Angle::Heading(None).to_script(f64::from(radians)) as f32;
        assert_eq!((read(-std::f32::consts::FRAC_PI_2), read(0.0), read(std::f32::consts::PI)), (270.0, 0.0, 180.0));
        for tiny in [-1e-7_f32, -1e-9, std::f32::consts::TAU, 1e-9] {
            assert!((0.0..360.0).contains(&read(tiny)), "{tiny} : {}", read(tiny));
        }
        // Ce qui n'est pas un angle passe tel quel, pour la native qui le comprend seulement.
        let named = |name: &str| TableNatives::builtin().all().into_iter().find(|n| n.name == name).unwrap().clone();
        assert_eq!(named("GetPedFacingHeading").return_angle.to_script(-1000.0), -1000.0);
        let arrival = named("SetPedMoveArrivalHeading").arguments.iter().find(|a| a.name == "arrivalHeading").unwrap().angle;
        assert_eq!((arrival.to_game(40000.0), arrival.to_game(180.0)), (40000.0, std::f64::consts::PI));
        assert_ne!(named("SetEntityHeading").arguments[1].angle.to_game(40000.0), 40000.0);
    }

    #[test]
    fn the_integer_mark_fits_unsigned_and_hash_returns() {
        assert!(mark_fits(Kind::Integer, Kind::Integer) && mark_fits(Kind::Integer, Kind::Natural) && mark_fits(Kind::Integer, Kind::Hash));
        assert!(!mark_fits(Kind::Integer, Kind::Bool) && !mark_fits(Kind::Bool, Kind::Natural) && !mark_fits(Kind::Integer, Kind::Integer64));
    }

    #[test]
    fn an_entity_by_reference_is_one_slot_and_never_a_return() {
        assert_eq!(Kind::read("entity&"), Some(Kind::EntityRef));
        assert_eq!(Kind::read("entite&"), Some(Kind::EntityRef));
        assert_eq!(Kind::EntityRef.slots(), 1);
        assert_eq!(return_slots(Kind::EntityRef), 0);
    }

    #[test]
    fn a_value_by_address_is_one_slot_and_never_a_return() {
        assert_eq!(Passing::read("out(vector3)"), Some((Kind::Vector, Passing::Out)));
        assert_eq!(Passing::read("sortie(reel)"), Some((Kind::Float, Passing::Out)));
        assert_eq!(Passing::read("modifie(entier)"), Some((Kind::Integer, Passing::InOut)));
        assert_eq!(Passing::read("out(bytes(32))"), Some((Kind::Block(32), Passing::Out)));
        assert_eq!(Passing::read("in(16)"), Some((Kind::Block(16), Passing::In)));
        assert_eq!(Passing::read("lu(empreinte)"), Some((Kind::Hash, Passing::In)));
        for refused in ["in(15)", "in()", "out(string)", "out(void)", "out(entity&)", "out(address(16))", "out(float", "out()"] {
            assert_eq!(Passing::read(refused), None, "{refused}");
        }
        let n = Native::read("X\t1\tat:vector3, z:out(float), normal:out(vector3)\tbool").unwrap();
        assert_eq!(n.arguments.iter().map(Argument::slots).collect::<Vec<_>>(), [2, 1, 1]);
        assert!(Native::read("X\t1\t-\tout(float)").is_err());
        // Un identifiant de seize octets se rend en deux cases ; un bloc plus long, non.
        assert_eq!(Native::read("X\t1\t-\tbytes(16)").map(|n| return_slots(n.return_kind)), Ok(2));
        assert!(Native::read("X\t1\t-\tbytes(17)").is_err());
        // Le bloc de 256 octets tient juste ; après une case, il ne tient plus.
        assert!(Native::read("X\t1\tb:inout(bytes(256))\tvoid").is_ok());
        assert!(Native::read("X\t1\ta:int, b:inout(bytes(256))\tvoid").is_err());
    }

    #[test]
    fn every_guard_fits_its_native() {
        let mut t = TableNatives::default();
        t.add("essai", "Parole\t9\tped:entity, voix:int\tbool");
        t.add_guards("9\tParole\tparts:ped=14,2\tr");
        assert_eq!(t.find("Parole").unwrap().guards, [Guard::Parts(0, 1 << 0x14 | 1 << 2)]);
        t.add_guards("9\tParole\tparts:voix=14\tr\n9\tParole\tparts:ped=\tr\n9\tParole\tparts:ped=80\tr\n9\tParole\tparts:ped\tr");
        assert_eq!(std::mem::take(&mut t.refusal).len(), 4, "voix n'est pas une entité ; aucune case ; une case de trop");
        t.add("essai", "Frein\t8\tvehicle:entity, on:bool\tvoid");
        t.add_guards("8\tFrein\tvehicle_parts:vehicle=0c\tr");
        assert_eq!(t.find("Frein").unwrap().guards, [Guard::VehicleParts(0, 1 << 0x0c)]);
        t.add("essai", "Essai\t7\tqui:entity, place:int, force:float\tvoid");
        t.add_guards("7\tEssai\tentities\tr\n7\tEssai\tplace<13\tr\n7\tEssai\tplace<=12\tr\n7\tEssai\tplace<=0!\tr\n7\tEssai\tplace<8?\tr");
        assert_eq!(t.find("Essai").unwrap().guards, [Guard::Entities, Guard::UpTo(1, 12), Guard::UpTo(1, 12), Guard::Strict(1, 0), Guard::OrNone(1, 7)]);
        assert!(t.refusal.is_empty(), "{:?}", t.refusal);
        t.add("essai", "Liste\t5\t-\tint");
        t.add_guards("5\tListe\treserve:item_sets>100\tr");
        assert_eq!(t.find("Liste").unwrap().guards, [Guard::Reserve("item_sets".to_owned(), 100)]);
        t.add_guards("5\tListe\treserve:item_sets\tr\n5\tListe\treserve:item_sets>x\tr");
        assert_eq!(std::mem::take(&mut t.refusal).len(), 2, "sans nombre, ou un nombre illisible");
        t.add_guards("7\tEssai\tdoors\tr\n7\tAutre\tentities\tr\n6\tEssai\tentities\tr\n7\tEssai\tqui<3\tr\n7\tEssai\tplace<0\tr\n7\tEssai\tplace\tr");
        assert_eq!((t.refusal.len(), t.find("Essai").unwrap().guards.len()), (6, 5), "doors : le premier argument est une entité, pas une porte");
    }

    #[test]
    fn an_integer_by_reference_is_one_slot_and_never_a_return() {
        assert_eq!(Kind::read("int&"), Some(Kind::IntegerRef));
        assert_eq!(Kind::read("entier&"), Some(Kind::IntegerRef));
        assert_eq!((Kind::IntegerRef.slots(), return_slots(Kind::IntegerRef)), (1, 0));
        assert!(Native::read("X\t0x1\t-\tint&\tsûr").is_err());
    }

    #[test]
    fn an_address_argument_is_one_slot_and_an_aligned_object_set_to_zero() {
        assert_eq!(Kind::read("address(80)"), Some(Kind::Address(80)));
        assert_eq!(Kind::read("adresse(32)"), Some(Kind::Address(32)));
        assert_eq!(Kind::read("address(0)"), None);
        assert_eq!(Kind::Address(80).slots(), 1);
        let mut objects = Vec::new();
        let at = object_address(&[1, 2, 3], 32, &mut objects);
        assert_eq!(at % 16, 8, "l'en-tête de 8 octets, puis des champs alignés sur 16");
        let bytes: Vec<u8> = objects[0].iter().flat_map(|w| w.to_le_bytes()).collect();
        assert!(bytes.len() >= 40);
        assert_eq!(&bytes[8..11], &[1, 2, 3]);
        assert!(bytes[..8].iter().chain(&bytes[11..40]).all(|&b| b == 0), "le reste à zéro");
        assert_eq!(objects[0].as_ptr() as u64 + 8, at);
    }

    #[test]
    fn a_list_given_by_a_script_has_the_shape_the_game_reads() {
        assert_eq!((Kind::read("list(hash)"), Kind::read("liste(empreinte)"), Kind::read("list(int)")), (Some(Kind::List), Some(Kind::List), None));
        assert_eq!((Kind::List.slots(), return_slots(Kind::List), Passing::read("in(list(hash))")), (1, 0, None));
        assert!(Native::read("X\t1\t-\tlist(hash)").is_err());
        let mut objects = Vec::new();
        let at = list_address(&[7, 9, u32::MAX], &mut objects);
        assert_eq!(objects[0].as_ptr() as u64 + 8, at);
        let bytes: Vec<u8> = objects[0].iter().flat_map(|w| w.to_le_bytes()).skip(8).collect();
        let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        assert_eq!([word(0), word(4), word(8), word(0xC), word(0x10)], [0, 0, 3, 3, 4]);
        assert_eq!([word(0x28), word(0x2C), word(0x30)], [7, 9, u32::MAX]);
        // La plus longue tient dans l'objet que tient la couche.
        list_address(&[1; LIST_MAX], &mut objects);
        assert!(objects[1].len() * 16 >= 0x28 + 4 * LIST_MAX);
    }

    #[test]
    fn reads_line() {
        let n = Native::read(
            "SetEntityCoords\t0x12d\tentite:entite, position:vecteur, a:bool, _:entier64, d:reel=1.5\t\
             rien\tsûr",
        )
        .unwrap();
        assert_eq!((n.name.as_str(), n.id, n.return_kind, n.vm), ("SetEntityCoords", 301, Kind::Nothing, false));
        assert_eq!(n.arguments.len(), 5);
        assert!(n.arguments[3].cache && !n.arguments[0].cache);
        assert_eq!(n.arguments[4].default, Some(u64::from(1.5f32.to_bits())));
        assert_eq!(n.certainty, "sûr");
        // Le numéro en décimal ; le drapeau « vm » ; les genres en anglais ; aucun argument.
        let line = "CreateVehicle\t301\tblock:bytes(96), context:int64, kind:uint\tint64\tverified\tvm";
        let n = Native::read(line).unwrap();
        assert_eq!((n.id, n.vm, n.arguments[0].kind), (301, true, Kind::Block(96)));
        assert!(Native::read("GetClockHours\t0x12e\t-\tentier").unwrap().arguments.is_empty());
        let n = Native::read("X\t0x10\tm:empreinte=engines, b:bool=vrai\trien").unwrap();
        assert_eq!(n.arguments[0].default, Some(0xc647_b0e0));
        for fake in [
            "PasAssez\t0x10",
            "Mauvais nom\t0x10\t-\trien",
            "Numero\tzz\t-\trien",
            "Numero\t0\t-\trien",
            "Numero\t0x1ffffffff\t-\trien",
            "Genre\t0x10\ta:inconnu\trien",
            "Genre\t0x10\ta:rien\trien",
            "Forme\t0x10\ta\trien",
            "Defaut\t0x10\ta:entite=3\trien",
            "Defaut\t0x10\ta:bool=peut-etre\trien",
            "Retour\t0x10\t-\tbloc(24)",
            "Retour\t0x10\t-\t",
            "Bloc\t0x10\ta:bloc(12)\trien",
            "Trop\t0x10\ta:bloc(256), b:entier\trien",
            "Appel\t0x10\t-\trien\t\tparfois",
        ] {
            assert!(Native::read(fake).is_err(), "{fake:?} acceptée");
        }
    }

    #[test]
    fn table_and_lines_refused() {
        let mut t = TableNatives::empty();
        t.add(
            "essai.tsv",
            "# nom\tnumero\targuments\tretour\n\nA\t0x10\t-\trien\nfausse ligne\n\
             B\t0x20\tx:reel\treel\nA\t0x30\t-\tentier\n",
        );
        assert_eq!(t.count(), 2);
        assert_eq!(t.find("A").unwrap().id, 0x30);
        assert_eq!(t.refusal.len(), 1);
        assert!(t.refusal[0].starts_with("essai.tsv line 4 rejected"), "{}", t.refusal[0]);
        assert_eq!(t.replaced.len(), 1);
        assert!(t.find("C").is_none());
    }

    /// Ce que le serveur demande à un jeu : une native ouverte, sur une entité, sans rien que des valeurs simples.
    #[test]
    fn server_natives_take_an_entity_and_simple_values() {
        let t = TableNatives::builtin();
        for name in crate::engine::SERVER_NATIVES {
            let n = t.find(name).unwrap_or_else(|| panic!("{name} n'est pas ouverte"));
            assert_eq!(n.arguments.first().map(|a| a.kind), Some(Kind::Entity), "{name}");
            let simple = |k: Kind| matches!(k, Kind::Entity | Kind::Vector | Kind::Integer | Kind::Natural | Kind::Float | Kind::Bool | Kind::Hash);
            assert!(n.arguments.iter().all(|a| simple(a.kind) && a.passing == Passing::Value) && !n.vm, "{name}");
        }
    }

    /// Un ancien nom mène à une native ouverte ou à une fonction de la couche, et n'est jamais redonné à autre chose tant qu'il
    /// attend d'être retiré.
    #[test]
    fn old_names_lead_to_a_current_one() {
        let t = TableNatives::builtin();
        let pages = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference/functions");
        let exists = |n: &str| t.find(n).is_some() || pages.join(format!("{n}.md")).exists();
        let rows = OLD_NAMES.lines().filter(|l| !l.starts_with('#') && !l.starts_with("ancien\t") && !l.is_empty());
        assert_eq!(rows.clone().count(), t.old_names.len(), "une ligne mal écrite ou en double");
        for (old, (new, since)) in &t.old_names {
            assert!(!exists(old) && t.experimental(old).is_none(), "{old} : un ancien nom redonné à autre chose");
            assert!(exists(new), "{old} : son nouveau nom, {new}, n'existe pas");
            assert!(since.split('.').count() == 3 && since.split('.').all(|n| n.parse::<u32>().is_ok()), "{old} : version {since}");
        }
    }

    /// Toute native ouverte aux scripts a sa page dans `docs/reference`, qui ne la dit pas expérimentale ; les fonctions de
    /// la couche qui prennent des valeurs à connaître (les éléments du HUD) aussi.
    #[test]
    fn every_open_native_has_its_card() {
        let pages = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference");
        // Nom → statut, lu dans l'en-tête de natives/<famille>/<nom>.md.
        let mut found: HashMap<String, String> = HashMap::new();
        for family in std::fs::read_dir(pages.join("natives")).unwrap().flatten() {
            for page in std::fs::read_dir(family.path()).unwrap().flatten() {
                let text = std::fs::read_to_string(page.path()).unwrap();
                let status = text.lines().find_map(|l| l.strip_prefix("status: ")).unwrap_or_default().to_owned();
                found.insert(page.path().file_stem().unwrap().to_string_lossy().into_owned(), status);
            }
        }
        let (mut no_page, mut experimental) = (Vec::new(), Vec::new());
        for n in TableNatives::builtin().all() {
            match found.get(n.name.as_str()).map(String::as_str) {
                None => no_page.push(n.name.clone()),
                Some("experimental") => experimental.push(n.name.clone()),
                Some(_) => {}
            }
        }
        for f in ["HideHudComponentThisFrame", "SetHudComponentHidden", "DisplayRadar"] {
            if !pages.join(format!("functions/{f}.md")).exists() {
                no_page.push(f.to_owned());
            }
        }
        assert!(no_page.is_empty(), "ouvertes sans page dans docs/reference : {no_page:?}");
        assert!(experimental.is_empty(), "ouvertes, mais leur page les dit expérimentales : {experimental:?}");
    }

    #[test]
    fn repo_table() {
        let t = TableNatives::builtin();
        assert!(t.refusal.is_empty(), "{:?}", t.refusal);
        assert!(t.replaced.is_empty(), "{:?}", t.replaced);
        // Les natives en exploration gardent leur nom pour les messages, sans devenir des fonctions.
        // Le nombre de natives ouvertes aux scripts.
        assert_eq!(t.count(), 2494);
        // Le plancher de l'exploration suit les ouvertures.
        assert!(t.exploration.len() >= 1550, "{}", t.exploration.len());
        // Les natives qui arrêtent le jeu ne sont pas dans la table.
        assert!(!t.exploration.values().any(|n| n.name == "CrashNow" || n.name == "CreateSpeedVolume"));
        assert!(t.exploration.values().all(|n| n.exploration && !n.vm));
        assert!(t.find("SetVehicleDoorsLockedForAllPlayers").is_none());
        assert!(t.exploration.values().any(|n| n.name == "SetVehicleDoorsLockedForAllPlayers"));
        // Une native sans nom garde un nom provisoire, celui de son numéro.
        assert!(t.exploration.values().filter(|n| n.name.starts_with("Unnamed_")).all(|n| n.name == format!("Unnamed_{}", n.id)));
        assert_eq!(t.experimental("SetVehicleDoorsLockedForAllPlayers"), t.exploration.values().find(|n| n.name == "SetVehicleDoorsLockedForAllPlayers").map(|n| n.id));
        assert_eq!(t.experimental("PlayerPedId"), None);
        assert!(t.find("GetVehiclePedIsUsing").is_some());
        let n = t.find("PlayerPedId").unwrap();
        assert_eq!((n.id, n.return_kind), (12570, Kind::Entity));
        assert_eq!(t.find("SetVehicleDensityMultiplierThisFrame").unwrap().id, 13048);
        assert!(t.find("CreateVehicle").unwrap().vm);
        // Deux noms ne portent jamais le même numéro.
        let mut ids: Vec<u32> = t.all().iter().map(|n| n.id).chain(t.exploration.keys().copied()).collect();
        let total = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), total);
        assert!(t.all().iter().all(|n| !n.certainty.is_empty()));
    }

    #[test]
    fn stored_entities() {
        let mut e = Entities::default();
        assert_eq!(e.number([0, 0]), 0);
        assert_eq!(e.number([0xaaaa, 1]), 1);
        assert_eq!(e.number([0xbbbb, 1]), 2);
        assert_eq!(e.number([0xaaaa, 1]), 1);
        assert_eq!(e.reference(2), Some([0xbbbb, 1]));
        assert_eq!(e.reference(0), Some([0, 0]));
        assert_eq!((e.reference(3), e.reference(-1), e.count()), (None, None, 2));
    }

    /// Une ressource qui cherche des objets sans arrêt : les références mortes s'oublient, les vivantes gardent leur numéro, aucun numéro ne ressert.
    #[test]
    fn dead_entities_are_forgotten_and_their_numbers_never_come_back() {
        let mut e = Entities::new(Some(Arc::new(Street)));
        let pass = |e: &mut Entities, now: u64| {
            for _ in 0..4200 {
                e.forget(now);
            }
        };
        for k in 1..=5000u64 {
            e.number([7, k]);
        }
        pass(&mut e, 1_000_000);
        pass(&mut e, 2_000_000);
        assert_eq!(e.count(), 5000, "sous le seuil, rien ne s'oublie");
        for k in 5001..=100_000u64 {
            assert_eq!(e.number([7, k]), k as i64);
        }
        pass(&mut e, 3_000_000);
        assert_eq!(e.count(), 100_000, "une absence d'un instant ne suffit pas");
        pass(&mut e, 3_000_000 + PASS_MS - 1);
        assert_eq!(e.count(), 100_000);
        pass(&mut e, 3_000_000 + PASS_MS);
        // Restent les cent vivantes, et le paquet qui se remplit encore.
        let filling = 100_000 % PACK;
        assert_eq!(e.count(), 100_000 / 1000 + filling - 1);
        assert_eq!((e.reference(999), e.reference(1000), e.reference(2000)), (Some([0, 0]), Some([7, 1000]), Some([7, 2000])));
        assert_eq!((e.number([7, 2000]), e.number([7, 999]), e.reference(100_002)), (2000, 100_001, None));
        assert!(e.packs.iter().filter(|p| p.is_none()).count() > 200, "la mémoire est rendue");
    }

    /// Une rue d'essai : une référence `[7, n]` vit si `n` est un millier ; `[9, …]` est un objet du décor, d'identité `OBJECT + n % 100`, dont une référence ne
    /// vaut que si elle finit par 1 ; l'objet 5 n'est plus là.
    struct Street;
    const OBJECT: u32 = 0x0048_0000;
    impl Host for Street {
        fn call_native(&self, _id: u32, _block: &mut NativeBlock) -> Result<(), String> {
            Ok(())
        }
        fn game_time_ms(&self) -> u64 {
            0
        }
        fn local_player(&self) -> crate::host::LocalPlayer {
            crate::host::LocalPlayer { name: String::new(), index: 0 }
        }
        fn entity_exists(&self, e: [u64; 2]) -> bool {
            if e[0] == 9 { e[1] / 1000 == 1 } else { e[1].is_multiple_of(1000) }
        }
        fn object_id(&self, e: [u64; 2]) -> Option<u32> {
            (e[0] == 9).then_some(OBJECT + (e[1] % 100) as u32)
        }
        fn object_reference(&self, id: u32) -> Option<[u64; 2]> {
            self.object_alive(id).then_some([9, 1000 + u64::from(id - OBJECT)])
        }
        fn object_alive(&self, id: u32) -> bool {
            id != OBJECT + 5
        }
    }

    /// Un objet du décor garde son numéro, quelle que soit la référence que le jeu lui donne ; le script s'en sert encore quand elle est morte.
    #[test]
    fn an_object_keeps_its_number_as_long_as_it_is_there() {
        let mut e = Entities::new(Some(Arc::new(Street)));
        let (car, cone, gone) = (e.number([7, 1000]), e.number([9, 2003]), e.number([9, 2005]));
        assert_eq!((car, cone, gone), (1, 2, 3));
        // Une autre recherche, une autre référence : le même numéro. L'ancienne ne compte plus.
        assert_eq!((e.number([9, 3003]), e.number([9, 3003]), e.count()), (2, 2, 3));
        // La référence est morte : une neuve ; l'objet parti garde la sienne, que le jeu refuse.
        assert_eq!((e.reference(2), e.reference(2), e.reference(3), e.reference(1)), (Some([9, 1003]), Some([9, 1003]), Some([9, 2005]), Some([7, 1000])));
        assert_eq!((e.number([9, 1003]), e.count()), (2, 3));
    }
}
