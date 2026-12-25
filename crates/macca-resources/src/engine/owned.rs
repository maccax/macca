//! Ce qu'une ressource laisse dans le jeu : repères, invites, caméras, volumes, marques au sol, effets, films, sons, zones, modèles cachés, animations chargées. Partis avec elle.
//! Ses véhicules, personnages et objets restent, eux : ils sont au monde. Le jeu compte ses places (cent sons, quarante jeux de sons, seize zones sans secours) : sans ce ménage,
//! une ressource relancée souvent les prenait toutes.

use super::Engine;
use crate::host::NativeBlock;
use crate::natives::{Argument, Kind, Passing, Said};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

struct Rule {
    makers: &'static [&'static str],
    /// Ce qui dit qu'il est encore là, s'il y a de quoi.
    there: Option<&'static str>,
    /// Ce qui s'appelle avant de le retirer.
    first: Option<&'static str>,
    remove: &'static str,
    by: By,
    /// Le jeu n'en compte pas les demandes : pour lui, toutes les ressources sont un seul script. Il part quand plus aucune ne le tient.
    shared: bool,
}

/// Ce qu'il faut redire au jeu pour le retirer.
#[derive(Clone, Copy, PartialEq, Eq)]
enum By {
    /// Le numéro rendu ; 0 et -1 : rien.
    Number,
    /// Le numéro rendu, dont 0 ; -1 : rien.
    AnyNumber,
    /// Les premières cases de sa création : autant.
    Given(usize),
}

/// Dans l'ordre où ils se rendent : ce qui tient à autre chose d'abord.
const RULES: &[Rule] = &[
    rule(BLIPS, "RemoveBlip", By::Number).seen("DoesBlipExist"),
    rule(&["UiPromptRegisterBegin"], "UiPromptDelete", By::Number).seen("UiPromptIsValid"),
    rule(&["AddDecal"], "RemoveDecal", By::Number),
    rule(&["StartParticleFxLoopedAtCoord", "StartParticleFxLoopedOnEntityWithOptions", "StartParticleFxLoopedOnEntityBoneWithOptions"], "StopParticleFxLooped", By::Number).seen("DoesParticleFxLoopedExist"),
    // L'état : 0, plus de film.
    rule(&["SetBinkMovie"], "ReleaseBinkMovie", By::AnyNumber).seen("GetBinkMovieState").after("StopBinkMovie").shared(),
    rule(&["CreateSound"], "ReleaseSound", By::AnyNumber).after("StopSound"),
    rule(&["RequestSoundSet"], "ReleaseSoundSet", By::AnyNumber),
    // Lancée deux fois, une scène s'arrête deux fois.
    rule(&["StartAudioScene", "StartAudioSceneWithEntity"], "StopAudioScene", By::Given(1)),
    rule(&["CreateCamera", "CreateCameraWithParams"], "DestroyCam", By::Number).seen("DoesCamExist"),
    rule(&["CreateTrackedPoint"], "DestroyTrackedPoint", By::AnyNumber),
    rule(&["CreateModelHide", "CreateModelHideExcludingScriptObjects"], "RemoveModelHide", By::Given(4)),
    rule(&["CreateModelSwap"], "RemoveModelSwap", By::Given(5)),
    // Rien à demander d'abord : le jeu le pose plus tard, d'une image à deux secondes, et le dirait absent.
    rule(&["AddNavmeshBlockingObject"], "RemoveNavmeshBlockingObject", By::AnyNumber),
    rule(&["AddNavmeshBlockingVolume"], "RemoveNavmeshBlockingVolume", By::Given(1)),
    // Huit pour tout le jeu : ceux qu'une ressource arrêtée garderait manqueraient à toutes les autres.
    rule(PATHS, "NavmeshClearRequestedPath", By::Number).seen("NavmeshRequestedPathQueryStatus"),
    rule(&["AddScenarioBlockingVolume"], "RemoveScenarioBlockingArea", By::AnyNumber),
    rule(&["AddDispatchSpawnBlockingArea"], "RemoveDispatchSpawnBlockingArea", By::AnyNumber),
    rule(&["RequestAnimDict"], "RemoveAnimDict", By::Given(1)).shared(),
    rule(&["RequestClipSet"], "RemoveClipSet", By::Given(1)).shared(),
    rule(&["RequestNamedPtfxAsset"], "RemoveNamedPtfxAsset", By::Given(1)).shared(),
    rule(&["RequestStreamedTxd"], "SetStreamedTxdAsNoLongerNeeded", By::Given(1)).shared(),
    rule(&["RequestVehicleAsset"], "RemoveVehicleAsset", By::Given(1)).shared(),
    rule(&["CreateItemSet"], "DestroyItemSet", By::Number).seen("IsItemSetValid"),
    rule(&["CreateVolumeByHash", "CreateVolumeAggregate"], "DeleteVolume", By::Number).seen("DoesVolumeExist"),
];
const BLIPS: &[&str] = &["BlipAddForCoords", "BlipAddForEntity", "BlipAddForRadiusWithOptions", "BlipAddForStyle", "BlipAddForVolume", "BlipAddForVolumeAtCoords", "BlipAddForVolumeWithOptions"];
const PATHS: &[&str] = &["NavmeshRequestPath"];
/// Un chemin garde sa place un tiers de seconde. Aucune de libre depuis tout ce temps : quelqu'un garde les siens.
const PATHS_STUCK_US: u64 = 3_000_000;
/// Montre un film du jeu sur l'écran d'un objet : cet écran est à rendre, et l'objet reste.
pub(super) const SCREEN: &str = "SetEntityBinkMovie";
/// Par genre : au-delà, les plus anciens sont oubliés. Une ressource qui pose des marques qui s'effacent seules n'en garde pas la liste sans fin.
const MOST: usize = 4096;
const KEPT: usize = Said::SLOTS;

const fn rule(makers: &'static [&'static str], remove: &'static str, by: By) -> Rule {
    Rule { makers, there: None, first: None, remove, by, shared: false }
}

impl Rule {
    const fn seen(mut self, there: &'static str) -> Rule {
        self.there = Some(there);
        self
    }

    const fn after(mut self, first: &'static str) -> Rule {
        self.first = Some(first);
        self
    }

    const fn shared(mut self) -> Rule {
        self.shared = true;
        self
    }
}

/// La règle de ce genre de chose, par son rang.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct What(usize);

impl What {
    /// Ce qui a été créé, à redire pour le retirer.
    fn made(self, said: &Said) -> Option<[u64; KEPT]> {
        let mut kept = [0; KEPT];
        match RULES[self.0].by {
            By::Given(n) => kept[..n].copy_from_slice(&said.arguments[..n]),
            by => {
                let number = said.answer as u32;
                if number == u32::MAX || (number == 0 && by == By::Number) {
                    return None;
                }
                kept[0] = number as i32 as i64 as u64;
            }
        }
        Some(kept)
    }

    /// Ce que le script retire lui-même.
    fn gone(self, said: &Said) -> [u64; KEPT] {
        let mut kept = [0; KEPT];
        match RULES[self.0].by {
            By::Given(n) => kept[..n].copy_from_slice(&said.arguments[..n]),
            _ => kept[0] = said.arguments[0] as i32 as i64 as u64,
        }
        kept
    }
}

pub(super) fn what(native: &str) -> Option<What> {
    RULES.iter().position(|r| r.makers.contains(&native)).map(What)
}

/// Ce que retire cette native.
pub(super) fn removed(native: &str) -> Option<What> {
    RULES.iter().position(|r| r.remove == native).map(What)
}

/// Ce que chaque ressource a créé dans le jeu, par genre.
pub(super) type Made = RefCell<HashMap<(u32, What), Vec<[u64; KEPT]>>>;

impl Engine {
    pub(super) fn note_made(&self, resource: u32, what: What, said: &Said) {
        let path = RULES[what.0].makers == PATHS;
        let Some(kept) = what.made(said) else {
            if path {
                self.paths_taken(what);
            }
            return;
        };
        if path {
            self.path_given.set(self.clock.micros());
        }
        let mut made = self.made.borrow_mut();
        let mine = made.entry((resource, what)).or_default();
        // Demandé à chaque image jusqu'à ce qu'il soit là : une seule prise.
        if RULES[what.0].shared && mine.contains(&kept) {
            return;
        }
        if mine.len() >= MOST {
            mine.drain(..MOST / 2);
        }
        mine.push(kept);
    }

    /// Un chemin refusé. Une horde en est refusée à chaque image, et c'est normal ; que plus personne n'en ait depuis trois secondes, non : la console dit qui les garde.
    fn paths_taken(&self, what: What) {
        let since = self.clock.micros().saturating_sub(self.path_given.get());
        if since < PATHS_STUCK_US {
            return;
        }
        let mut held: Vec<(usize, Rc<str>)> =
            self.made.borrow().iter().filter(|((_, w), all)| *w == what && !all.is_empty()).filter_map(|((r, _), all)| Some((all.len(), self.per_number(*r)?.name.clone()))).collect();
        if held.is_empty() {
            return;
        }
        held.sort_unstable_by(|a, b| b.cmp(a));
        self.rare_alert("paths", || {
            let who = held.iter().map(|(n, name)| format!("{name} {n}")).collect::<Vec<_>>().join(", ");
            format!("NavmeshRequestPath: no path for {} s. The game holds eight at once, and these were not given back with NavmeshClearRequestedPath: {who}", since / 1_000_000)
        });
    }

    /// Le script l'a retiré lui-même. Le jeu redonne ses numéros : gardé ici, il ferait retirer celui d'une autre ressource à l'arrêt de celle-ci.
    pub(super) fn note_gone(&self, resource: u32, what: What, said: &Said) {
        let gone = what.gone(said);
        if let Some(mine) = self.made.borrow_mut().get_mut(&(resource, what))
            && let Some(at) = mine.iter().rposition(|m| *m == gone)
        {
            mine.remove(at);
        }
    }

    /// Cette ressource rend ce qu'une autre tient encore : vrai, et le jeu n'en sait rien.
    pub(super) fn leave_shared(&self, resource: u32, what: What, said: &Said) -> bool {
        let gone = what.gone(said);
        if !RULES[what.0].shared || !self.made.borrow().iter().any(|(k, all)| k.1 == what && k.0 != resource && all.contains(&gone)) {
            return false;
        }
        self.note_gone(resource, what, said);
        true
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

    /// La ressource s'arrête : ce qu'elle a laissé s'en va, le plus récent d'abord dans chaque genre.
    pub(super) fn remove_made(&self, resource: u32) {
        self.clear_screens(resource);
        let ask = |name: &str, kept: &[u64; KEPT]| {
            let (host, native) = (self.host.as_ref()?, self.natives.find(name)?);
            let mut block = NativeBlock::default();
            // Un repère se rend par son adresse : le jeu y remet zéro.
            let mut memory = [kept[0], 0];
            block.arguments[..KEPT].copy_from_slice(kept);
            let first = native.arguments.first()?;
            if first.kind == Kind::IntegerRef || first.passing != Passing::Value {
                block.arguments[0] = memory.as_mut_ptr() as u64;
            }
            block.argument_slots = native.arguments.iter().map(Argument::slots).sum::<usize>() as u32;
            block.return_slots = native.return_kind.slots() as u32;
            host.call_native(native.id, &mut block).ok()?;
            Some(block.returns[0] as u8 != 0)
        };
        for (rank, rule) in RULES.iter().enumerate() {
            let what = What(rank);
            let Some(mine) = self.made.borrow_mut().remove(&(resource, what)) else { continue };
            for kept in mine.into_iter().rev() {
                if rule.shared && self.made.borrow().iter().any(|(k, all)| k.1 == what && all.contains(&kept)) {
                    continue;
                }
                if rule.there.is_none_or(|n| ask(n, &kept) == Some(true)) {
                    if let Some(first) = rule.first {
                        ask(first, &kept);
                    }
                    ask(rule.remove, &kept);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::natives::TableNatives;

    /// Une native ouverte plus tard, qui crée la même sorte de chose, resterait sans règle : les cercles de la carte sont restés ainsi jusqu'à la 0.7.0.
    #[test]
    fn every_maker_of_a_family_has_its_rule() {
        let table = TableNatives::builtin();
        let families = ["BlipAddFor", "CreateCamera", "CreateItemSet", "CreateModel", "CreateTrackedPoint", "CreateVolume", "StartAudioScene", "StartParticleFxLooped"];
        let mut left: Vec<&str> = table.names().filter(|n| families.iter().any(|f| n.starts_with(f)) && what(n).is_none()).collect();
        left.sort_unstable();
        assert!(left.is_empty(), "sans règle : {left:?}");
    }

    /// Chaque native d'une règle est ouverte, et ce qu'elle retient suffit à la retirer : un nom changé, ou des cases qui ne se correspondent plus, laisseraient tout dans le jeu sans rien dire.
    #[test]
    fn every_rule_names_natives_that_answer_each_other() {
        let table = TableNatives::builtin();
        let find = |name: &str| table.find(name).unwrap_or_else(|| panic!("{name} n'est pas ouverte"));
        for rule in RULES {
            let remove = find(rule.remove);
            rule.there.iter().chain(&rule.first).for_each(|n| assert_eq!(find(n).arguments[0].slots(), 1, "{n}"));
            for maker in rule.makers.iter().map(|n| find(n)) {
                match rule.by {
                    By::Given(n) => {
                        let slots = |native: &crate::natives::Native| {
                            native.arguments.iter().scan(0, |at, a| { *at += a.slots(); Some((*at, a.kind)) }).take_while(|s| s.0 <= n).collect::<Vec<_>>()
                        };
                        assert!(n <= KEPT && slots(maker) == slots(remove) && slots(remove).last().is_some_and(|s| s.0 == n), "{} et {}", maker.name, rule.remove);
                    }
                    _ => assert_eq!((maker.return_kind.slots(), remove.arguments[0].slots()), (1, 1), "{} et {}", maker.name, rule.remove),
                }
            }
        }
    }
}
