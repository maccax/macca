//! Habiller un personnage (`SetPedClothes`). Ses pièces passent par une file à lui, tous scripts confondus : quatre à la fois, une par place. La dernière demandée pour une place l'emporte, même quand une plus
//! ancienne attend encore que le jeu la charge : qui passe vite d'une veste à l'autre porte celle qu'il a choisie. Une tenue entière (`SetPedOutfit`) efface ce qui attendait, et passe avant ce qui se demande ensuite.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use crate::game::{self, clothes};
use crate::tasks;

type Ped = [u64; 2];

/// Pour un personnage, comme la copie d'un joueur : une à une, une tenue entière mettait deux secondes. Et pour tous : trente personnages habillés d'un coup passent à leur tour.
const TOGETHER: usize = 4;
const EVERYWHERE: usize = 16;
/// Une pièce que le jeu dit mise doit se voir sur le personnage dans ce temps (ms). Sinon la console le dit : il laisse de côté, sans un mot, un gabarit qui ne se porte que par ses variantes.
const SEEN_WITHIN: u64 = 5000;

/// Le jeu, tel que la file s'en sert.
trait Closet {
    /// Cette pièce est en route : elle attend sans gêner les autres.
    fn coming(&self, kit: u32) -> bool;
    /// Elle s'enlève, et passe encore pour portée : redemandée, elle attend d'être partie, sinon elle manquait à la fin (vu en jeu le 02/01/2027).
    fn leaving(&self, ped: Ped, kit: u32) -> bool;
    /// Sa place, et si c'est un vêtement ; rien si le jeu ne l'a pas.
    fn place(&self, kit: u32) -> Option<(u32, bool)>;
    /// Ce que porte ce personnage (pièce, état) ; rien s'il n'est plus là.
    fn worn(&self, ped: Ped) -> Option<Vec<(u32, u32)>>;
    /// Combien de pièces de plus il peut recevoir : à zéro, une neuve ne vient qu'à la place d'une autre.
    fn room(&self, ped: Ped) -> usize;
    fn put(&self, ped: Ped, piece: (u32, u32)) -> Result<u64, String>;
    /// Comment a fini cette pièce ; rien tant qu'elle se met.
    fn ended(&self, task: u64) -> Option<Result<(), String>>;
    fn take_off(&self, ped: Ped, kit: u32);
}

struct Piece {
    /// Son rang parmi toutes celles demandées : pour une même place, le plus haut l'emporte.
    order: u64,
    request: u64,
    ped: Ped,
    kit: u32,
    state: u32,
    task: Option<u64>,
    /// Retirée pendant qu'elle se mettait.
    unwanted: bool,
}

/// Mise, à ce que dit le jeu, et pas encore vue.
struct Unseen {
    request: u64,
    ped: Ped,
    kit: u32,
    slot: u32,
    until: u64,
}

#[derive(Default)]
struct Dressing {
    last: u64,
    waiting: Vec<Piece>,
    /// Le rang de la pièce qui tient chaque place, tant qu'une autre attend pour ce personnage.
    settled: HashMap<(Ped, u32), u64>,
    /// Ce qui n'a pas pu se mettre, par demande, jusqu'à ce que son script le lise.
    said: HashMap<u64, Vec<String>>,
    /// Les personnages dont une tenue entière arrive : leurs pièces l'attendent, jusqu'à cette heure (ms) au plus tard.
    outfits: HashMap<Ped, u64>,
    unseen: Vec<Unseen>,
}

impl Dressing {
    fn ask(&mut self, ped: Ped, pieces: &[(u32, u32)]) -> u64 {
        self.last += 1;
        let request = self.last;
        for &(kit, state) in pieces {
            self.last += 1;
            self.waiting.push(Piece { order: self.last, request, ped, kit, state, task: None, unwanted: false });
        }
        request
    }

    /// Plus rien de cette demande n'attend ; et ce qui n'a pas pu se mettre depuis la dernière lecture.
    fn answer(&mut self, request: u64) -> (bool, Vec<String>) {
        let finished = !self.waiting.iter().any(|p| p.request == request) && !self.unseen.iter().any(|u| u.request == request);
        (finished, self.said.remove(&request).unwrap_or_default())
    }

    /// Cette pièce, ou toutes, ne viennent plus ; celle qui se met déjà s'enlèvera aussitôt.
    fn leave(&mut self, ped: Ped, kit: Option<u32>) {
        let left = |p: &Piece| p.ped == ped && kit.is_none_or(|k| k == p.kit);
        self.waiting.retain(|p| !left(p) || p.task.is_some());
        self.waiting.iter_mut().filter(|p| left(p)).for_each(|p| p.unwanted = true);
        self.unseen.retain(|u| u.ped != ped || kit.is_some_and(|k| k != u.kit));
    }

    /// Une tenue entière arrive, au plus tard à cette heure ; `None` : elle est là, ou ne viendra pas.
    fn outfit(&mut self, ped: Ped, until: Option<u64>) {
        match until {
            Some(until) => {
                self.leave(ped, None);
                self.outfits.insert(ped, until);
            }
            None => {
                self.outfits.remove(&ped);
            }
        }
    }

    fn turn(&mut self, c: &impl Closet, now_ms: u64) {
        let Dressing { waiting, settled, said, unseen, .. } = self;
        waiting.retain(|p| {
            match p.task.and_then(|t| c.ended(t)) {
                None => return true,
                Some(Err(why)) => say(said, p.request, why),
                Some(Ok(())) if p.unwanted => c.take_off(p.ped, p.kit),
                Some(Ok(())) => {
                    if let Some((slot, _)) = c.place(p.kit) {
                        settled.insert((p.ped, slot), p.order);
                        unseen.retain(|u| (u.ped, u.slot) != (p.ped, slot));
                        unseen.push(Unseen { request: p.request, ped: p.ped, kit: p.kit, slot, until: now_ms + SEEN_WITHIN });
                    }
                }
            }
            false
        });
        unseen.retain(|u| match c.worn(u.ped) {
            Some(all) if all.iter().all(|(kit, _)| *kit != u.kit) => {
                if now_ms >= u.until {
                    say(said, u.request, format!("the game did not put on the piece {:#010x}: GetClothesCatalog gives the ones that can be worn", u.kit));
                }
                now_ms < u.until
            }
            _ => false,
        });
        self.outfits.retain(|_, until| now_ms < *until);
        let mut peds: Vec<Ped> = waiting.iter().filter(|p| p.task.is_none() && !self.outfits.contains_key(&p.ped)).map(|p| p.ped).collect();
        peds.sort_unstable();
        peds.dedup();
        for ped in peds {
            self.dress(ped, c);
        }
        let Dressing { waiting, settled, .. } = self;
        settled.retain(|(ped, _), _| waiting.iter().any(|p| p.ped == *ped));
    }

    fn dress(&mut self, ped: Ped, c: &impl Closet) {
        let Dressing { waiting, settled, said, .. } = self;
        let busy: Vec<Option<u32>> = waiting.iter().filter(|p| p.ped == ped && p.task.is_some()).map(|p| c.place(p.kit).map(|(slot, _)| slot)).collect();
        let (mut worn, mut ready, mut over) = (None, Vec::new(), Vec::new());
        // De la dernière demandée à la première. Une plus ancienne pour la même place attend de savoir si la dernière se met : le jeu la refuse parfois.
        for p in waiting.iter().rev().filter(|p| p.ped == ped && p.task.is_none()) {
            if c.coming(p.kit) || c.leaving(ped, p.kit) {
                continue;
            }
            let Some((slot, clothing)) = c.place(p.kit) else {
                say(said, p.request, format!("the game does not have the piece {:#010x}, or did not give it in time", p.kit));
                over.push(p.order);
                continue;
            };
            if settled.get(&(ped, slot)).is_some_and(|last| *last > p.order) {
                over.push(p.order);
                continue;
            }
            if busy.contains(&Some(slot)) || ready.iter().any(|&(_, _, other)| other == slot) {
                continue;
            }
            match worn.get_or_insert_with(|| c.worn(ped)) {
                None => {
                    say(said, p.request, "this ped is gone, or it is not a ped".into());
                    over.push(p.order);
                }
                Some(all) if all.contains(&(p.kit, p.state)) => {
                    settled.insert((ped, slot), p.order);
                    over.push(p.order);
                }
                Some(_) => ready.push((clothes::rank(slot, clothing), p.order, slot)),
            }
        }
        // La plus visible d'abord. Le jeu en tient un nombre limité : quand la place manque, une à une.
        ready.sort_unstable();
        let (mut running, room) = (busy.len(), if ready.is_empty() { 0 } else { c.room(ped) });
        let mut everywhere = waiting.iter().filter(|p| p.task.is_some()).count();
        for (_, order, _) in ready {
            if running > 0 && running >= room.min(TOGETHER) || everywhere >= EVERYWHERE {
                break;
            }
            let Some(p) = waiting.iter_mut().find(|p| p.order == order) else { continue };
            match c.put(ped, (p.kit, p.state)) {
                Ok(task) => {
                    p.task = Some(task);
                    (running, everywhere) = (running + 1, everywhere + 1);
                }
                Err(why) => {
                    say(said, p.request, why);
                    over.push(order);
                }
            }
        }
        waiting.retain(|p| !over.contains(&p.order));
    }
}

/// Une raison se dit une fois par lecture. Un script parti sans lire la sienne ne la laisse pas pour toujours.
fn say(said: &mut HashMap<u64, Vec<String>>, request: u64, why: String) {
    if said.len() >= 64 && !said.contains_key(&request) {
        said.clear();
    }
    let all = said.entry(request).or_default();
    if !all.contains(&why) {
        all.push(why);
    }
}

struct Game;

impl Closet for Game {
    fn coming(&self, kit: u32) -> bool {
        game::added_clothes::is_coming(kit) || clothes::coming(kit)
    }

    fn leaving(&self, ped: Ped, kit: u32) -> bool {
        clothes::leaving(ped, kit)
    }

    fn place(&self, kit: u32) -> Option<(u32, bool)> {
        clothes::place(kit)
    }

    fn worn(&self, ped: Ped) -> Option<Vec<(u32, u32)>> {
        clothes::everything(game::body::ped_of(ped)?)
    }

    fn room(&self, ped: Ped) -> usize {
        game::body::ped_of(ped).and_then(clothes::layers).map_or(0, |n| clothes::LAYERS.saturating_sub(n) as usize)
    }

    fn put(&self, ped: Ped, (kit, state): (u32, u32)) -> Result<u64, String> {
        if game::body::ped_of(ped).is_some_and(|e| !clothes::takes(e, kit)) {
            return Err(format!("{kit:#x} left out: the game keeps {} added pieces on a ped; take one off with RemoveOutfitKitFromPed", clothes::LAYERS - 1));
        }
        Ok(tasks::outfit_piece(ped, kit, state))
    }

    fn ended(&self, task: u64) -> Option<Result<(), String>> {
        match tasks::status(task) {
            Some(tasks::Status::Pending) => None,
            Some(tasks::Status::Done(_)) => Some(Ok(())),
            Some(tasks::Status::Failure(why)) => Some(Err(why.to_owned())),
            None => Some(Err("unknown request".to_owned())),
        }
    }

    fn take_off(&self, ped: Ped, kit: u32) {
        game::remove_outfit_kit(ped, kit);
    }
}

static DRESSING: Mutex<Option<Dressing>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Dressing) -> R) -> R {
    f(DRESSING.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default())
}

/// `SetPedClothes` : ces pièces (kit, état), dans l'ordre ; le numéro de la demande.
pub fn ask(ped: Ped, pieces: &[(u32, u32)]) -> u64 {
    with(|d| d.ask(ped, pieces))
}

/// Cette demande est finie ; et ce qui n'a pas pu se mettre depuis la dernière lecture.
pub fn answer(request: u64) -> (bool, Vec<String>) {
    with(|d| d.answer(request))
}

/// `RemoveOutfitKitFromPed` : elle s'enlève ; encore en route, elle ne se mettra plus. **Sur un fil de script.**
pub fn leave(ped: Ped, kit: u32) {
    with(|d| d.leave(ped, Some(kit)));
    game::remove_outfit_kit(ped, kit);
}

fn now_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

/// `SetPedOutfit` : une tenue entière arrive, dans ce temps au plus (ms) ; zéro : elle est là, ou ne viendra pas.
pub fn outfit(ped: Ped, within_ms: u32) {
    with(|d| d.outfit(ped, (within_ms != 0).then(|| now_ms() + u64::from(within_ms))));
}

/// À chaque image. **Sur un fil de script.**
pub fn turn() {
    with(|d| {
        if !d.waiting.is_empty() || !d.unseen.is_empty() {
            d.turn(&Game, now_ms());
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    const PED: Ped = [1, 1];

    /// Un jeu où le numéro d'une pièce dit sa place (les centaines), et où une tâche finit quand l'essai le veut.
    #[derive(Default)]
    struct Fake {
        coming: RefCell<Vec<u32>>,
        leaving: RefCell<Vec<u32>>,
        worn: RefCell<Vec<(u32, u32)>>,
        /// Les pièces en train de se mettre ; `None` : finie.
        tasks: RefCell<Vec<Option<(u32, u32)>>>,
        refused: Vec<u32>,
        /// Celles que le jeu dit mises, et laisse de côté.
        patterns: Vec<u32>,
        gone: bool,
        room: usize,
    }

    impl Closet for Fake {
        fn coming(&self, kit: u32) -> bool {
            self.coming.borrow().contains(&kit)
        }
        fn leaving(&self, _: Ped, kit: u32) -> bool {
            self.leaving.borrow().contains(&kit)
        }
        fn place(&self, kit: u32) -> Option<(u32, bool)> {
            (kit >= 100).then_some((kit / 100, true))
        }
        fn worn(&self, _: Ped) -> Option<Vec<(u32, u32)>> {
            (!self.gone).then(|| self.worn.borrow().clone())
        }
        fn room(&self, _: Ped) -> usize {
            self.room
        }
        fn put(&self, _: Ped, piece: (u32, u32)) -> Result<u64, String> {
            self.tasks.borrow_mut().push(Some(piece));
            Ok(self.tasks.borrow().len() as u64 - 1)
        }
        fn ended(&self, task: u64) -> Option<Result<(), String>> {
            let piece = self.tasks.borrow_mut()[task as usize].take()?;
            if self.refused.contains(&piece.0) {
                return Some(Err("no".into()));
            }
            if !self.patterns.contains(&piece.0) {
                self.worn.borrow_mut().retain(|p| p.0 / 100 != piece.0 / 100);
                self.worn.borrow_mut().push(piece);
            }
            Some(Ok(()))
        }
        fn take_off(&self, _: Ped, kit: u32) {
            self.worn.borrow_mut().retain(|p| p.0 != kit);
        }
    }

    impl Fake {
        fn new() -> Fake {
            Fake { room: 20, ..Fake::default() }
        }
        fn kits(&self) -> Vec<u32> {
            let mut all: Vec<u32> = self.worn.borrow().iter().map(|p| p.0).collect();
            all.sort_unstable();
            all
        }
        fn running(&self) -> usize {
            self.tasks.borrow().iter().flatten().count()
        }
    }

    #[test]
    fn the_last_piece_asked_for_a_place_stays() {
        let (f, mut d) = (Fake::new(), Dressing::default());
        // La première veste arrive en retard ; entre-temps, le joueur en choisit une autre, et un chapeau.
        f.coming.borrow_mut().push(101);
        let first = d.ask(PED, &[(101, 0), (201, 0)]);
        let second = d.ask(PED, &[(102, 0)]);
        (0..3).for_each(|_| d.turn(&f, 0));
        assert_eq!(f.kits(), [102, 201]);
        assert_eq!((d.answer(first), d.answer(second)), ((false, vec![]), (true, vec![])));
        f.coming.borrow_mut().clear();
        (0..3).for_each(|_| d.turn(&f, 0));
        assert_eq!(f.kits(), [102, 201]);
        assert_eq!(d.answer(first), (true, vec![]));
        assert!(d.waiting.is_empty() && d.settled.is_empty());
        // Il revient à celle qu'il portait pendant qu'une autre attend : portée, elle ne se remet pas, et l'autre ne vient plus.
        f.coming.borrow_mut().push(101);
        d.ask(PED, &[(101, 0)]);
        d.ask(PED, &[(102, 0)]);
        let puts = f.tasks.borrow().len();
        d.turn(&f, 0);
        f.coming.borrow_mut().clear();
        (0..3).for_each(|_| d.turn(&f, 0));
        assert_eq!((f.kits(), f.tasks.borrow().len()), (vec![102, 201], puts));
    }

    #[test]
    fn one_piece_at_a_time_for_a_place_and_the_refused_one_gives_way() {
        let (mut f, mut d) = (Fake::new(), Dressing::default());
        f.refused = vec![103];
        let all = d.ask(PED, &[(101, 0), (102, 0), (103, 0)]);
        d.turn(&f, 0);
        assert_eq!(f.running(), 1);
        d.turn(&f, 0);
        assert_eq!(d.answer(all), (false, vec!["no".to_owned()]));
        (0..3).for_each(|_| d.turn(&f, 0));
        // La dernière n'existe pas : celle d'avant se met, la plus ancienne jamais.
        assert_eq!((f.kits(), f.tasks.borrow().len()), (vec![102], 2));
    }

    #[test]
    fn four_together_and_one_by_one_when_room_runs_out() {
        let mut f = Fake::new();
        for (room, together) in [(20, 4), (2, 2), (1, 1), (0, 1)] {
            f.room = room;
            let mut d = Dressing::default();
            d.ask(PED, &[(101, room as u32), (201, room as u32), (301, room as u32), (401, room as u32), (501, room as u32)]);
            d.turn(&f, 0);
            assert_eq!(f.running(), together, "{room}");
            (0..8).for_each(|_| d.turn(&f, 0));
            assert!(d.waiting.is_empty());
        }
        // Dix personnages : seize pièces à la fois pour tous, et chacun finit habillé.
        f.room = 20;
        let mut d = Dressing::default();
        (0..10).for_each(|k| {
            d.ask([k, 9], &[(101, 90 + k as u32), (201, 90 + k as u32), (301, 90 + k as u32)]);
        });
        let before = f.tasks.borrow().len();
        d.turn(&f, 0);
        assert_eq!(f.running(), EVERYWHERE);
        (0..4).for_each(|_| d.turn(&f, 0));
        assert!(d.waiting.is_empty());
        assert_eq!(f.tasks.borrow().len(), before + 30);
    }

    #[test]
    fn what_cannot_be_put_is_said_once() {
        let (mut f, mut d) = (Fake::new(), Dressing::default());
        let unknown = d.ask(PED, &[(7, 0), (101, 0)]);
        (0..3).for_each(|_| d.turn(&f, 0));
        let (finished, why) = d.answer(unknown);
        assert!(finished && why.len() == 1 && why[0].contains("0x00000007"), "{why:?}");
        assert_eq!((f.kits(), d.answer(unknown)), (vec![101], (true, vec![])));
        f.gone = true;
        let gone = d.ask(PED, &[(201, 0), (301, 0)]);
        d.turn(&f, 0);
        assert_eq!(d.answer(gone), (true, vec!["this ped is gone, or it is not a ped".to_owned()]));
        assert_eq!(d.ask(PED, &[]), d.last, "une demande vide a son numéro à elle");
    }

    #[test]
    fn a_piece_the_game_leaves_out_is_said_after_a_while() {
        let (mut f, mut d) = (Fake::new(), Dressing::default());
        f.patterns = vec![101, 301];
        let all = d.ask(PED, &[(101, 0), (201, 0)]);
        (0..3).for_each(|_| d.turn(&f, 10));
        // L'une se voit ; l'autre peut encore venir.
        assert_eq!((f.kits(), d.answer(all)), (vec![201], (false, vec![])));
        d.turn(&f, 10 + SEEN_WITHIN);
        let (finished, why) = d.answer(all);
        assert!(finished && why.len() == 1 && why[0].contains("0x00000065"), "{why:?}");
        // Retirée, remplacée, ou son personnage parti : rien à dire.
        let taken = d.ask(PED, &[(301, 0)]);
        (0..2).for_each(|_| d.turn(&f, 20));
        d.leave(PED, Some(301));
        let replaced = d.ask(PED, &[(101, 0)]);
        (0..2).for_each(|_| d.turn(&f, 20));
        let other = d.ask(PED, &[(102, 0)]);
        (0..2).for_each(|_| d.turn(&f, 20));
        let gone = d.ask(PED, &[(301, 0)]);
        (0..4).for_each(|_| d.turn(&f, 20));
        f.gone = true;
        d.turn(&f, 20 + SEEN_WITHIN);
        assert_eq!([taken, replaced, other, gone].map(|r| d.answer(r)), std::array::from_fn(|_| (true, vec![])));
        assert!(d.unseen.is_empty());
    }

    #[test]
    fn a_piece_taken_off_on_its_way_does_not_come() {
        let (f, mut d) = (Fake::new(), Dressing::default());
        f.coming.borrow_mut().push(101);
        d.ask(PED, &[(101, 0), (201, 0)]);
        d.turn(&f, 0);
        // L'une attend encore, l'autre se met.
        d.leave(PED, Some(101));
        d.leave(PED, Some(201));
        f.coming.borrow_mut().clear();
        (0..3).for_each(|_| d.turn(&f, 0));
        assert!(f.kits().is_empty() && d.waiting.is_empty());
    }

    #[test]
    fn a_piece_taken_off_then_asked_again_at_once_is_put_back() {
        let (f, mut d) = (Fake::new(), Dressing::default());
        d.ask(PED, &[(101, 0)]);
        (0..2).for_each(|_| d.turn(&f, 0));
        assert_eq!(f.kits(), [101]);
        // Retirée et redemandée dans la même image ; le jeu ne l'ôte que plus tard.
        d.leave(PED, Some(101));
        f.leaving.borrow_mut().push(101);
        d.ask(PED, &[(101, 0)]);
        (0..30).for_each(|_| d.turn(&f, 0));
        assert_eq!(f.running(), 0);
        f.take_off(PED, 101);
        f.leaving.borrow_mut().clear();
        (0..2).for_each(|_| d.turn(&f, 0));
        assert!(f.kits() == [101] && d.waiting.is_empty());
    }

    #[test]
    fn an_outfit_replaces_what_was_waiting_and_goes_before_what_follows() {
        let (f, mut d) = (Fake::new(), Dressing::default());
        f.coming.borrow_mut().push(101);
        d.ask(PED, &[(101, 0), (201, 0)]);
        d.ask([2, 2], &[(101, 0)]);
        d.turn(&f, 0);
        d.outfit(PED, Some(500));
        d.ask(PED, &[(301, 0)]);
        d.turn(&f, 0);
        d.turn(&f, 0);
        // Ce qui attendait ne vient plus, pour lui seulement ; le chapeau demandé ensuite attend la tenue.
        assert!(f.kits().is_empty() && d.waiting.len() == 2, "{:?}", f.kits());
        d.outfit(PED, None);
        (0..3).for_each(|_| d.turn(&f, 0));
        assert_eq!(f.kits(), [301]);
        // Une tenue dont personne ne dit la fin : l'attente finit seule.
        d.outfit(PED, Some(500));
        d.ask(PED, &[(302, 0)]);
        d.turn(&f, 0);
        assert_eq!(f.running(), 0);
        Dressing::turn(&mut d, &f, 500);
        assert_eq!(f.running(), 1);
    }
}
