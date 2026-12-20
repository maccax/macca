//! Les commandes par leur numéro du jeu précédent (0 à 360), comme les scripts les lisent : `IsControlJustPressed(0, 38)`. Le jeu les
//! désigne par une empreinte, et voit toujours une manette : la couche lit elle-même la touche ou le bouton que le jeu précédent y met.
//! Couper une commande coupe aussi celle du même nom dans le jeu.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;

use crate::keyboard;

/// Numéro, nom, touches d'un clavier américain et boutons de souris, bouton de manette.
const TABLE: &str = include_str!("../../../../natives/previous-controls.tsv");
#[cfg(test)]
const COUNT: usize = 361;

pub(crate) struct Control {
    /// Sans `INPUT_`.
    pub name: &'static str,
    keys: Vec<u16>,
    pad: Option<u16>,
    /// L'empreinte de la commande du jeu qui porte le même nom.
    pub hash: u32,
}

pub(crate) fn table() -> &'static [Control] {
    static READ: OnceLock<Vec<Control>> = OnceLock::new();
    READ.get_or_init(|| {
        TABLE
            .lines()
            .skip(1)
            .filter_map(|l| {
                let mut c = l.split('\t').skip(1);
                let (name, keys, pad) = (c.next()?, c.next()?, c.next()?);
                let on = |device: &str, k: &str| keyboard::code_on(device, k).ok().flatten();
                let key = |k: &str| keyboard::code(k).or_else(|| on("MOUSE_BUTTON", k)).or_else(|| on("MOUSE_WHEEL", k));
                Some(Control {
                    name,
                    keys: keys.split(',').filter_map(key).collect(),
                    pad: keyboard::code_on("PAD", pad).ok().flatten(),
                    hash: crate::hash::joaat(format!("INPUT_{name}").as_bytes()),
                })
            })
            .collect()
    })
}

/// Ce qu'on demande d'une commande.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ask {
    Down,
    Pressed,
    Released,
}

/// Une touche : enfoncée, et les ticks de son dernier appui et de son dernier relâchement.
#[derive(Clone, Copy, Default)]
struct Key {
    down: bool,
    pressed: u64,
    released: u64,
}

#[derive(Default)]
pub(crate) struct Controls {
    keys: RefCell<HashMap<u16, Key>>,
    /// Le dernier appareil touché est la manette.
    on_pad: Cell<bool>,
    /// Le tick où chaque commande a été coupée, rendue, et celui où toutes l'ont été.
    off: RefCell<HashMap<usize, u64>>,
    on: RefCell<HashMap<usize, u64>>,
    all_off: Cell<u64>,
    /// Les ressources qui tiennent le joueur sans commandes (`SetPlayerControl`).
    locks: RefCell<BTreeSet<u32>>,
}

impl Controls {
    /// Une touche, à son code d'un clavier américain ; `tick` : celui où les scripts la verront.
    pub fn key(&self, code: u16, down: bool, tick: u64) {
        let mut keys = self.keys.borrow_mut();
        let k = keys.entry(code).or_default();
        if k.down != down {
            k.down = down;
            if down {
                k.pressed = tick;
            } else {
                // Relâchée dans l'image de son appui (un cran de molette) : les scripts voient l'appui, puis le relâchement.
                k.released = tick.max(k.pressed + 1);
            }
        }
        if down {
            self.on_pad.set(code >= keyboard::PAD);
        }
    }

    pub fn on_pad(&self) -> bool {
        self.on_pad.get()
    }

    /// L'état d'une commande, même coupée.
    pub fn state(&self, control: usize, ask: Ask, tick: u64) -> bool {
        let Some(c) = table().get(control) else { return false };
        let keys = self.keys.borrow();
        let mut of = c.keys.iter().chain(&c.pad).filter_map(|k| keys.get(k));
        match ask {
            Ask::Down => of.any(|k| k.down || k.pressed == tick && tick != 0),
            Ask::Pressed => of.any(|k| k.pressed == tick && tick != 0),
            Ask::Released => of.clone().all(|k| !k.down) && of.any(|k| k.released == tick && tick != 0),
        }
    }

    /// Coupée pendant ce tick ou le précédent : un script coupe à chaque image, et un autre peut lire avant lui.
    pub fn is_off(&self, control: usize, tick: u64) -> bool {
        let recent = |t: u64| t != 0 && t + 1 >= tick;
        self.off.borrow().get(&control).is_some_and(|&t| recent(t))
            || recent(self.all_off.get()) && !self.on.borrow().get(&control).is_some_and(|&t| recent(t))
    }

    pub fn turn(&self, control: usize, on: bool, tick: u64) {
        let (now, before) = if on { (&self.on, &self.off) } else { (&self.off, &self.on) };
        before.borrow_mut().remove(&control);
        now.borrow_mut().insert(control, tick);
    }

    /// Toutes coupées, jusqu'à ce qu'un script en rende.
    pub fn turn_all_off(&self, tick: u64) {
        self.on.borrow_mut().clear();
        self.off.borrow_mut().clear();
        self.all_off.set(tick);
    }

    /// Toutes rendues, sauf à une ressource qui les tient.
    pub fn turn_all_on(&self) {
        self.on.borrow_mut().clear();
        self.off.borrow_mut().clear();
        self.all_off.set(0);
    }

    /// Une ressource tient ou rend les commandes du joueur ; arrêtée, elle les rend.
    pub fn lock(&self, resource: u32, held: bool) {
        let mut locks = self.locks.borrow_mut();
        if held {
            locks.insert(resource);
        } else {
            locks.remove(&resource);
        }
    }

    /// Au début d'un tick : tenues par une ressource, toutes les commandes sont coupées.
    pub fn start_tick(&self, tick: u64) {
        if !self.locks.borrow().is_empty() {
            self.turn_all_off(tick);
        }
    }

    /// Les commandes à couper dans le jeu à la fin de ce tick, quand un script les a toutes coupées.
    pub fn to_cut(&self, tick: u64) -> Vec<u32> {
        if self.all_off.get() != tick || tick == 0 {
            return Vec::new();
        }
        let on = self.on.borrow();
        table().iter().enumerate().filter(|(n, _)| !on.contains_key(n)).map(|(_, c)| c.hash).collect()
    }

    /// La touche ou le bouton à montrer pour une commande, selon l'appareil utilisé ; sans lui, l'autre.
    pub fn shown(&self, control: usize) -> Option<u16> {
        let c = table().get(control)?;
        let key = c.keys.first().copied();
        if self.on_pad.get() { c.pad.or(key) } else { key.or(c.pad) }
    }
}

/// Le numéro d'une commande, par son nom (`INPUT_CONTEXT`) ou déjà écrit.
pub(crate) fn number(name: &str) -> Option<usize> {
    if let Ok(n) = name.parse() {
        return Some(n);
    }
    let name = name.to_ascii_uppercase();
    let name = name.strip_prefix("INPUT_")?;
    table().iter().position(|c| c.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_whole_and_every_key_is_known() {
        assert_eq!(table().len(), COUNT);
        for (i, l) in TABLE.lines().skip(1).enumerate() {
            let c: Vec<&str> = l.split('\t').collect();
            assert_eq!((c[0].parse::<usize>().unwrap(), c.len()), (i, 4), "{l}");
            for k in c[2].split(',').filter(|k| !k.is_empty() && *k != "AXIS") {
                assert!(keyboard::code(k).is_some() || ["MOUSE_BUTTON", "MOUSE_WHEEL"].iter().any(|d| matches!(keyboard::code_on(d, k), Ok(Some(_)))), "{l}");
            }
            assert!(c[3].is_empty() || matches!(keyboard::code_on("PAD", c[3]), Ok(Some(_))), "{l}");
        }
        assert_eq!((table()[38].name, number("input_pickup"), number("INPUT_AUTRE")), ("PICKUP", Some(38), None));
    }

    #[test]
    fn a_key_is_pressed_for_one_tick_then_down_then_released_for_one() {
        let c = Controls::default();
        let e = u16::from(b'E');
        c.key(e, true, 5);
        assert!(c.state(38, Ask::Down, 5) && c.state(38, Ask::Pressed, 5) && c.state(51, Ask::Pressed, 5) && !c.state(22, Ask::Down, 5));
        // Répétée par le clavier : toujours le même appui.
        c.key(e, true, 6);
        assert!(c.state(38, Ask::Down, 6) && !c.state(38, Ask::Pressed, 6));
        c.key(e, false, 9);
        assert!(!c.state(38, Ask::Down, 9) && c.state(38, Ask::Released, 9) && !c.state(38, Ask::Released, 10));
        // Un cran de molette tient une image.
        c.key(keyboard::WHEEL_UP, true, 11);
        c.key(keyboard::WHEEL_UP, false, 11);
        assert!(c.state(241, Ask::Pressed, 11) && c.state(241, Ask::Down, 11) && !c.state(241, Ask::Released, 11) && !c.state(242, Ask::Down, 11));
        assert!(!c.state(241, Ask::Down, 12) && c.state(241, Ask::Released, 12));
        // Un bouton de la manette compte autant ; c'est lui qu'on montre ensuite.
        assert_eq!(c.shown(38), Some(e));
        c.key(keyboard::PAD + 10, true, 12);
        assert!(c.state(38, Ask::Pressed, 12) && c.on_pad());
        assert_eq!(c.shown(38), Some(keyboard::PAD + 10));
        assert!(!c.state(400, Ask::Down, 12));
    }

    #[test]
    fn a_control_is_off_while_a_script_keeps_cutting_it() {
        let c = Controls::default();
        assert!(!c.is_off(24, 1) && c.to_cut(1).is_empty());
        c.turn(24, false, 10);
        assert!(c.is_off(24, 10) && c.is_off(24, 11) && !c.is_off(24, 12) && !c.is_off(25, 10));
        c.turn_all_off(20);
        c.turn(1, true, 20);
        assert!(c.is_off(24, 20) && !c.is_off(1, 20) && !c.is_off(1, 21));
        assert_eq!(c.to_cut(20).len(), COUNT - 1);
        assert!(c.to_cut(21).is_empty() && !c.is_off(24, 22));
        // Tenues par une ressource jusqu'à ce qu'elle les rende.
        c.lock(7, true);
        c.start_tick(30);
        assert!(c.is_off(24, 30) && c.to_cut(30).len() == COUNT);
        c.lock(7, false);
        c.start_tick(40);
        assert!(!c.is_off(24, 40));
        // Coupée après avoir été rendue, dans la même image.
        c.turn(1, false, 20);
        assert!(c.is_off(1, 20));
    }
}
