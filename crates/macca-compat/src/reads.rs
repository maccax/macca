//! Sept lectures que le jeu fait pour lui-même sans les ouvrir à une native : un texte par son étiquette, le nom d'une rue, d'un quartier, la durée d'un
//! clip, la saleté d'un véhicule, la caméra qui rend l'image.

use crate::abi::{Game, Word};
use crate::{Answer, Asked, Function, State};

fn label(game: &Game, key: u32) -> Option<String> {
    let mut text = vec![0u8; 2048];
    let long = (game.label)(game.host, key, text.as_mut_ptr(), text.len()).min(text.len());
    text.truncate(long);
    (long > 0).then(|| String::from_utf8_lossy(&text).into_owned())
}

fn say(s: &mut State, a: &mut Asked, text: String) -> Answer {
    s.said = text;
    a.give(0, Word::text(&s.said))
}

/// Celui que la ressource a donné par AddTextEntry, sinon celui du jeu.
fn wording(s: &State, a: &Asked) -> Option<String> {
    s.entry(a.0.resource, &a.text(1)).or_else(|| label(a.game(), a.hash(1)))
}
/// « NULL » sans texte, comme dans le jeu précédent : les scripts convertis le comparent.
fn text(s: &mut State, a: &mut Asked) -> Answer {
    let text = wording(s, a).unwrap_or_else(|| "NULL".to_owned());
    say(s, a, text)
}
fn known(s: &mut State, a: &mut Asked) -> Answer {
    let known = wording(s, a).is_some();
    a.give(0, Word::bool(known))
}
fn street(s: &mut State, a: &mut Asked) -> Answer {
    let text = label(a.game(), a.hash(1)).unwrap_or_default();
    say(s, a, text)
}
/// Le nom du quartier, sinon de la ville, sinon du secteur : 26 quartiers sur 182 ont un nom dans le jeu. En mer, rien. Le nom lui-même, pas une
/// étiquette : il se montre tel quel.
fn zone(s: &mut State, a: &mut Asked) -> Answer {
    let at = crate::place(&a.flat::<3>());
    let game = a.game();
    let text = [5, 4, 3].into_iter().find_map(|level| match (game.region)(game.host, &raw const at, level) {
        0 => None,
        key => label(game, key),
    });
    say(s, a, text.unwrap_or_default())
}
fn clip(_: &mut State, a: &mut Asked) -> Answer {
    let game = a.game();
    let seconds = (game.clip_seconds)(game.host, a.hash(1), a.hash(2));
    a.give(0, Word::number(seconds.max(0.0).into()))
}
/// De 0 à 15, comme dans le jeu précédent.
fn dirt(_: &mut State, a: &mut Asked) -> Answer {
    let game = a.game();
    let dirt = (game.dirt)(game.host, a.integer(1));
    a.give(0, Word::number((dirt.max(0.0) * 15.0).into()))
}
fn camera(_: &mut State, a: &mut Asked) -> Answer {
    let game = a.game();
    let cam = match (game.camera)(game.host) {
        0 => -1,
        cam => cam,
    };
    a.give(0, Word::number(cam.into()))
}

pub const FUNCTIONS: &[(&str, Function)] =
    &[("GetLabelText", text), ("DoesTextLabelExist", known), ("GetStreetNameFromHashKey", street), ("GetNameOfZone", zone), ("GetAnimDuration", clip), ("GetVehicleDirtLevel", dirt), ("GetRenderingCam", camera)];
