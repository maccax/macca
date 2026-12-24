//! Ce qu'une ressource crée dans le jeu et n'a pas supprimé : repères, invites, caméras, volumes, marques au sol, effets, films. Partis avec elle.
//! Ses véhicules, personnages et objets restent, eux : ils sont au monde.

use super::Engine;
use crate::host::NativeBlock;
use crate::natives::{Argument, Kind, Passing};

/// Celles qui créent, et ce qu'elles rendent.
const MAKERS: &[(&str, What)] = &[
    ("BlipAddForCoords", What::Blip),
    ("BlipAddForEntity", What::Blip),
    ("BlipAddForStyle", What::Blip),
    ("BlipAddForVolume", What::Blip),
    ("BlipAddForVolumeWithOptions", What::Blip),
    ("UiPromptRegisterBegin", What::Prompt),
    ("CreateCamera", What::Camera),
    ("CreateCameraWithParams", What::Camera),
    ("CreateVolumeByHash", What::Volume),
    ("CreateVolumeAggregate", What::Volume),
    ("CreateItemSet", What::ItemSet),
    ("AddDecal", What::Decal),
    ("StartParticleFxLoopedAtCoord", What::Effect),
    ("StartParticleFxLoopedOnEntityWithOptions", What::Effect),
    ("StartParticleFxLoopedOnEntityBoneWithOptions", What::Effect),
    ("SetBinkMovie", What::Movie),
];
/// Montre un film du jeu sur l'écran d'un objet : cet écran est à rendre, et l'objet reste.
pub(super) const SCREEN: &str = "SetEntityBinkMovie";
/// Au-delà, les plus anciens sont oubliés : une ressource qui pose des marques qui s'effacent seules n'en garde pas la liste sans fin.
const MOST: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum What {
    Blip,
    Prompt,
    Camera,
    Volume,
    ItemSet,
    Decal,
    Effect,
    Movie,
}

impl What {
    /// Ce qui dit qu'il est encore là, s'il y a de quoi, et ce qui le supprime.
    fn natives(self) -> (Option<&'static str>, &'static str) {
        match self {
            What::Blip => (Some("DoesBlipExist"), "RemoveBlip"),
            What::Prompt => (Some("UiPromptIsValid"), "UiPromptDelete"),
            What::Camera => (Some("DoesCamExist"), "DestroyCam"),
            What::Volume => (Some("DoesVolumeExist"), "DeleteVolume"),
            What::ItemSet => (Some("IsItemSetValid"), "DestroyItemSet"),
            What::Decal => (None, "RemoveDecal"),
            What::Effect => (Some("DoesParticleFxLoopedExist"), "StopParticleFxLooped"),
            // L'état : 0, plus de film.
            What::Movie => (Some("GetBinkMovieState"), "ReleaseBinkMovie"),
        }
    }

    /// Ce qui s'appelle avant de supprimer.
    fn first(self) -> Option<&'static str> {
        (self == What::Movie).then_some("StopBinkMovie")
    }

    /// Les films se numérotent à partir de 0 ; pour le reste, 0 veut dire « rien ».
    fn nothing(self, handle: u32) -> bool {
        handle == u32::MAX || (handle == 0 && self != What::Movie)
    }
}

pub(super) fn what(native: &str) -> Option<What> {
    MAKERS.iter().find(|m| m.0 == native).map(|m| m.1)
}

/// Ce que retire cette native, donné en premier argument.
pub(super) fn removed(native: &str) -> Option<What> {
    MAKERS.iter().map(|m| m.1).find(|w| w.natives().1 == native)
}

impl Engine {
    pub(super) fn note_made(&self, resource: u32, what: What, handle: u32) {
        if what.nothing(handle) {
            return;
        }
        let mut made = self.made.borrow_mut();
        let mine = made.entry(resource).or_default();
        if mine.len() >= MOST {
            mine.drain(..MOST / 2);
        }
        mine.push((what, handle));
    }

    /// Le script l'a retiré lui-même. Le jeu redonne ses numéros : gardé ici, il ferait retirer celui d'une autre ressource à l'arrêt de celle-ci.
    pub(super) fn note_gone(&self, resource: u32, what: What, handle: u32) {
        if let Some(mine) = self.made.borrow_mut().get_mut(&resource)
            && let Some(at) = mine.iter().rposition(|m| *m == (what, handle))
        {
            mine.remove(at);
        }
    }

    /// Elle montre un film sur l'écran de cet objet, ou l'en enlève (-1).
    pub(super) fn note_screen(&self, resource: u32, object: [u64; 2], movie: i64) {
        let mut all = self.screens.borrow_mut();
        let mine = all.entry(resource).or_default();
        mine.retain(|o| *o != object);
        if movie >= 0 {
            mine.push(object);
        }
    }

    /// Les films quittent ses écrans avant d'être rendus : le jeu donnerait leur place au film suivant, que l'écran montrerait.
    fn clear_screens(&self, resource: u32) {
        let Some(mine) = self.screens.borrow_mut().remove(&resource) else { return };
        let (Some(host), Some(native)) = (&self.host, self.natives.find(SCREEN)) else { return };
        for object in mine.into_iter().filter(|&o| host.entity_exists(o)) {
            let mut block = NativeBlock::default();
            block.arguments[..4].copy_from_slice(&[object[0], object[1], 0, u64::MAX]);
            (block.argument_slots, block.return_slots) = (4, 1);
            let _ = host.call_native(native.id, &mut block);
        }
    }

    /// La ressource s'arrête : ce qu'elle a laissé s'en va, le plus récent d'abord.
    pub(super) fn remove_made(&self, resource: u32) {
        self.clear_screens(resource);
        let Some(mine) = self.made.borrow_mut().remove(&resource) else { return };
        let Some(host) = &self.host else { return };
        let ask = |name: &str, handle: u32| {
            let native = self.natives.find(name)?;
            let mut block = NativeBlock::default();
            // Un repère se rend par son adresse : le jeu y remet zéro.
            let mut memory = [handle as i32 as i64 as u64, 0];
            let first = native.arguments.first()?;
            let by_address = first.kind == Kind::IntegerRef || first.passing != Passing::Value;
            block.arguments[0] = if by_address { memory.as_mut_ptr() as u64 } else { memory[0] };
            block.argument_slots = native.arguments.iter().map(Argument::slots).sum::<usize>() as u32;
            block.return_slots = native.return_kind.slots() as u32;
            host.call_native(native.id, &mut block).ok()?;
            Some(block.returns[0] as u8 != 0)
        };
        for (what, handle) in mine.into_iter().rev() {
            // Deux ressources qui demandent le même film ont le même numéro : la dernière le rend.
            if what == What::Movie && self.made.borrow().values().flatten().any(|m| *m == (what, handle)) {
                continue;
            }
            let (there, remove) = what.natives();
            if there.is_none_or(|n| ask(n, handle) == Some(true)) {
                if let Some(first) = what.first() {
                    ask(first, handle);
                }
                ask(remove, handle);
            }
        }
    }
}
