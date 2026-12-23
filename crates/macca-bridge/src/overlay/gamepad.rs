//! La manette des pages : celle qui a le focus la lit comme dans un navigateur, par `navigator.getGamepads()` (`page_script`, dans `apps/macca-nui`). Ses boutons viennent du moteur, quelle que
//! soit la manette ; ses sticks et ses gâchettes aussi, ou de Windows avec un moteur d'avant la version 9 du contrat. Le jeu la reçoit aussi : un script qui ne le veut pas désactive ses contrôles.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use windows_sys::Win32::UI::Input::XboxController::{XINPUT_STATE, XInputGetState};

/// Sans manette, une seule des quatre places de Windows se demande à chaque fois : une place vide répond lentement.
const SEARCH: Duration = Duration::from_millis(700);
/// Un stick au repos bouge un peu : en dessous, il est au centre.
const REST: f32 = 0.06;

/// Les boutons, un bit par rang du moteur (`docs/contracts/bridge-host.md`, version 6) ; les sticks gauche puis droit, de -127 à 127, le bas positif ; les gâchettes, de 0 à 255.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub buttons: u32,
    pub axes: [i8; 4],
    pub triggers: [u8; 2],
}

/// Ce que tient la manette, et ce que la page en sait.
struct Pad {
    pressed: u32,
    /// Appuyés depuis la dernière image, même déjà relâchés : une pression brève pendant une image longue compte.
    tapped: u32,
    /// Appuyés quand la page a pris le focus : ils l'ont peut-être ouverte, et ne comptent qu'une fois relâchés.
    before: u32,
    page: Option<String>,
    told: State,
    /// Sa place chez Windows, et si elle y est.
    place: u32,
    there: bool,
    searched: Option<Instant>,
}

static PAD: Mutex<Pad> = Mutex::new(Pad { pressed: 0, tapped: 0, before: 0, page: None, told: State { buttons: 0, axes: [0; 4], triggers: [0; 2] }, place: 0, there: false, searched: None });

/// Un bouton de ce rang, appuyé ou relâché.
pub fn button(rank: u32, down: bool) {
    if rank < 32 {
        let mut pad = super::pages::lock(&PAD);
        pad.pressed = if down { pad.pressed | 1 << rank } else { pad.pressed & !(1 << rank) };
        pad.tapped |= u32::from(down) << rank;
    }
}

/// À chaque image, avec la page qui a le focus : ce que les pages doivent apprendre.
pub fn follow(page: Option<&str>) -> Vec<(String, State)> {
    let mut pad = super::pages::lock(&PAD);
    if page.is_none() && pad.page.is_none() {
        return Vec::new();
    }
    let (axes, triggers) = if page.is_some() { pad.sticks() } else { Default::default() };
    pad.step(page, axes, triggers)
}

impl Pad {
    fn step(&mut self, page: Option<&str>, axes: [i8; 4], triggers: [u8; 2]) -> Vec<(String, State)> {
        let mut news = Vec::new();
        if self.page.as_deref() != page {
            // La page d'avant ne garde rien d'appuyé.
            if let Some(old) = self.page.take().filter(|_| self.told != State::default()) {
                news.push((old, State::default()));
            }
            (self.page, self.before, self.tapped, self.told) = (page.map(str::to_owned), self.pressed, 0, State::default());
        }
        self.before &= self.pressed;
        let now = State { buttons: (self.pressed | std::mem::take(&mut self.tapped)) & !self.before, axes, triggers };
        if let Some(page) = self.page.as_ref().filter(|_| now != self.told) {
            news.push((page.clone(), now));
            self.told = now;
        }
        news
    }

    /// Les sticks et les gâchettes : du moteur, sinon de la manette de Windows ; au repos s'il n'y en a pas.
    fn sticks(&mut self) -> ([i8; 4], [u8; 2]) {
        if let Some(axes) = crate::host_api::pad_axes() {
            return rounded(axes);
        }
        if !self.there && self.searched.is_some_and(|t| t.elapsed() < SEARCH) {
            return Default::default();
        }
        // SAFETY: une question à Windows, dans une structure à nous.
        let answer = unsafe {
            let mut s: XINPUT_STATE = std::mem::zeroed();
            (XInputGetState(self.place, &mut s) == 0).then_some(s.Gamepad)
        };
        self.there = answer.is_some();
        let Some(g) = answer else {
            (self.place, self.searched) = ((self.place + 1) % 4, Some(Instant::now()));
            return Default::default();
        };
        let axis = |v: i16| f32::from(v) / 32767.0;
        let trigger = |v: u8| f32::from(v) / 255.0;
        rounded([axis(g.sThumbLX), axis(g.sThumbLY), axis(g.sThumbRX), axis(g.sThumbRY), trigger(g.bLeftTrigger), trigger(g.bRightTrigger)])
    }
}

/// Les sticks (le haut positif) et les gâchettes, dans la forme des pages : le bas positif, arrondis pour ne rien dire d'un frémissement.
fn rounded([left_x, left_y, right_x, right_y, left, right]: [f32; 6]) -> ([i8; 4], [u8; 2]) {
    let axis = |v: f32| if v.abs() < REST { 0 } else { (v.clamp(-1.0, 1.0) * 127.0).round() as i8 };
    let trigger = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    ([axis(left_x), axis(-left_y), axis(right_x), axis(-right_y)], [trigger(left), trigger(right)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sticks_point_down_as_in_a_browser() {
        assert_eq!(rounded([1.0, 1.0, -0.5, -1.0, 0.0, 1.0]), ([127, -127, -64, 127], [0, 255]));
        assert_eq!(rounded([0.05, -0.05, 2.0, f32::NAN, -1.0, 0.5]), ([0, 0, 127, 0], [0, 128]));
    }

    #[test]
    fn a_page_learns_what_changes_while_it_has_the_focus() {
        let mut pad = Pad { pressed: 0b100, tapped: 0b101, before: 0, page: None, told: State::default(), place: 0, there: false, searched: None };
        let still = ([0; 4], [0; 2]);
        let only = |buttons| State { buttons, ..State::default() };
        assert_eq!(pad.step(Some("garage"), still.0, still.1), [], "le bouton qui l'a ouverte ne compte pas, même déjà relâché");
        pad.pressed = 0b110;
        assert_eq!(pad.step(Some("garage"), still.0, still.1), [("garage".to_owned(), only(0b010))]);
        assert_eq!(pad.step(Some("garage"), still.0, still.1), [], "rien de neuf");
        pad.tapped = 0b1000;
        assert_eq!(pad.step(Some("garage"), still.0, still.1), [("garage".to_owned(), only(0b1010))], "appuyé et relâché entre deux images : vu une image");
        assert_eq!(pad.step(Some("garage"), still.0, still.1), [("garage".to_owned(), only(0b010))]);
        pad.pressed = 0b010;
        assert_eq!(pad.step(Some("garage"), still.0, still.1), []);
        pad.pressed = 0b110;
        assert_eq!(pad.step(Some("garage"), still.0, still.1), [("garage".to_owned(), only(0b110))], "relâché puis repris, il compte");
        let moved = State { buttons: 0b110, axes: [127, 0, 0, -5], triggers: [0, 200] };
        assert_eq!(pad.step(Some("garage"), moved.axes, moved.triggers), [("garage".to_owned(), moved)]);
        assert_eq!(pad.step(Some("carte"), still.0, still.1), [("garage".to_owned(), State::default())], "une autre page : celle d'avant lâche tout");
        assert_eq!(pad.step(None, still.0, still.1), []);
    }
}
