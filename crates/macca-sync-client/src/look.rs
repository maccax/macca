//! L'apparence et l'arme d'une marionnette, d'après le `Look` et les `Clothes` de son joueur : sa tenue (demandée au
//! jeu par une tâche, mise et relâchée sur le script qui la tient), ses pièces de vêtement (les siennes relues, celles
//! en trop retirées, celles qui manquent mises une à une), son arme (donnée par une tâche puis sortie ; les mains nues
//! quand il la range), la visée devant elle et le tir visible (la détente de son arme, sans dégâts, vers son point de
//! visée).

use macca_sync::WeaponBuild;

use super::game::{self, Ref};
use super::{body, clothes};
use crate::tasks;

/// Une demande refusée se retente au plus souvent que ça.
const RETRY_MS: u64 = 10_000;
/// L'arme en main relue au plus souvent que ça (le jeu la range parfois, en montant dans un véhicule).
const CHECK_MS: u64 = 1000;
/// Tant que ses pièces n'ont pas été relues pareilles à celles de son joueur.
const CHECK_SOON_MS: u64 = 100;
/// Le point visé : devant elle, à cette distance, un peu au-dessus de sa position.
const AIM_AHEAD_M: f32 = 25.0;
const AIM_HEIGHT_M: f32 = 0.5;
/// Un tir dure au moins `network::SHOT_HELD_MS` dans la pose : plus long que BURST_AFTER_MS, c'est une rafale, un coup tous
/// les SHOT_EVERY_MS.
const BURST_AFTER_MS: u64 = 220;
const SHOT_EVERY_MS: u64 = 120;
/// La portée du rayon de visée : le premier obstacle en deçà, sinon son bout ; il part à AIM_SKIP_M devant le joueur.
const AIM_RAY_M: f32 = 120.0;
const AIM_SKIP_M: f32 = 0.6;
/// Les montages d'armes gardés : ressortie, une arme est déjà la bonne.
const BUILDS_MAX: usize = 8;
/// Son arme est remontée tant de fois au plus : au-delà, le jeu refuse une pièce.
const BUILD_TRIES: u8 = 1;
/// Une arme montée qui n'est pas venue dans ce temps (une pièce que le jeu ne charge pas ici) : donnée nue, plutôt que de laisser l'ancienne en
/// main. Celle-ci est rangée dès EMPTY_MS d'attente.
const BUILD_WAIT_MS: u64 = 1500;
const EMPTY_MS: u64 = 250;

/// Une arme demandée au jeu.
struct Giving {
    task: u64,
    weapon: u32,
    built: bool,
    since_ms: u64,
    emptied: bool,
}
/// Les pièces de la marionnette relues au plus souvent que ça (une fois faites, pour réparer ce que le jeu change).
const PIECES_CHECK_MS: u64 = 3000;
/// Plus tôt quand une pièce est en route.
const COMING_CHECK_MS: u64 = 300;
/// Une pièce de son apparence se met, ou se retire, au plus tant de fois : le jeu change de lui-même l'état d'une coiffure sous un chapeau.
const TRIES_MAX: u8 = 2;
/// Une pièce que le jeu n'a pas mise se redemande : il refuse parfois un instant. Après tant de refus, on n'en parle plus.
const REFUSALS_MAX: u8 = 5;
/// Tant de pièces se posent à la fois : une à une, une copie mettait deux secondes à s'habiller sous les yeux des autres.
const TOGETHER: usize = 4;
/// L'état d'un kit à retirer, dans le compte des essais.
const REMOVED: u32 = u32::MAX;

/// Ce que son joueur porte, ce qui est fait, et les tâches en cours.
#[derive(Default)]
pub struct Look {
    /// La tenue et l'arme dites par son joueur (0 : rien de dit, mains nues).
    outfit: u32,
    weapon: u32,
    outfit_done: u32,
    outfit_task: Option<(u64, u32)>,
    outfit_retry_ms: u64,
    weapon_done: Option<u32>,
    weapon_task: Option<Giving>,
    weapon_retry_ms: u64,
    check_ms: u64,
    /// Ses armes telles que son joueur les a montées, et combien de fois la sienne l'a été ; celle qui est en main a été relue pareille ; l'arme
    /// dont la lampe a été allumée ici.
    builds: Vec<(WeaponBuild, u8)>,
    checked: u32,
    light: bool,
    lit: Option<Ref>,
    /// Les armes qu'elle a eues en main : son jeu les rangerait sur elle, en double de celles de son joueur (`held`).
    given: Vec<(u32, [u32; 4])>,
    /// Le geste de sortir ou de ranger en cours, depuis quand.
    draw_ms: Option<u64>,
    shot_ms: u64,
    burst_ms: Option<u64>,
    clip: bool,
    /// Les pièces de vêtement voulues, celles qui restent à mettre, celles à retirer ensuite, la tâche en cours, la prochaine relecture, et les
    /// pièces que le jeu a refusées, combien de fois.
    pieces: Vec<(u32, u32)>,
    queue: Vec<(u32, u32)>,
    leaving: Vec<u32>,
    piece_tasks: Vec<(u64, (u32, u32))>,
    pieces_check_ms: u64,
    refused: Vec<((u32, u32), u8)>,
    /// Le reste de son apparence (cheveux, barbe, tatouages, corpulence) ; combien de fois chaque pièce a été mise ; des pièces en trop vues au dernier passage.
    appearance: Vec<(u32, u32)>,
    tries: Vec<((u32, u32), u8)>,
    extra: bool,
    /// Combien de pièces n'ont pas trouvé de calque (`clothes::LAYERS`), dit une fois.
    left_out: usize,
    /// Les coups demandés, ceux que son arme a datés, et l'heure du dernier (`body::last_shot`).
    shots: u32,
    fired: u32,
    last_shot: Option<u32>,
}

impl Look {
    pub fn set(&mut self, outfit: u32, weapon: u32) {
        (self.outfit, self.weapon) = (outfit, weapon);
    }

    /// L'arme de son joueur, telle qu'elle est montée, et sa lampe (`EntityMessage::Weapon`).
    pub fn set_build(&mut self, build: WeaponBuild) {
        self.light = build.light;
        self.learn(build.lit(false));
    }

    /// Une de ses armes, en main ou rangée : sortie de son étui, elle est déjà montée comme il faut.
    pub fn learn(&mut self, build: WeaponBuild) {
        if build.weapon == 0 || self.builds.iter().any(|(had, _)| *had == build) {
            return;
        }
        self.builds.retain(|(had, _)| had.weapon != build.weapon);
        if self.builds.len() == BUILDS_MAX {
            self.builds.remove(0);
        }
        self.builds.push((build, 0));
        (self.check_ms, self.checked) = (0, 0);
    }

    /// Les pièces de vêtement de son joueur (`EntityMessage::Clothes`). Redites à chaque image : rien ne se recopie tant que rien n'a changé.
    pub fn set_pieces(&mut self, pieces: &[(u32, u32)]) {
        if !self.pieces.iter().copied().eq(pieces.iter().map(told)) {
            self.pieces = pieces.iter().map(told).collect();
            (self.queue, self.leaving, self.pieces_check_ms, self.refused, self.tries) = Default::default();
        }
    }

    /// Le reste de son apparence (`EntityMessage::Appearance`).
    pub fn set_appearance<'a>(&mut self, pieces: impl Iterator<Item = &'a (u32, u32)> + Clone) {
        if !self.appearance.iter().copied().eq(pieces.clone().map(told)) {
            self.appearance = pieces.map(told).collect();
            (self.queue, self.leaving, self.pieces_check_ms, self.refused, self.tries, self.extra) = Default::default();
        }
    }

    /// Une marionnette recréée : tout est à refaire, sauf ce que son joueur porte.
    pub fn reset(&mut self) {
        let (outfit, weapon, light) = (self.outfit, self.weapon, self.light);
        let (pieces, mut builds) = (std::mem::take(&mut self.pieces), std::mem::take(&mut self.builds));
        builds.iter_mut().for_each(|(_, tries)| *tries = 0);
        let appearance = std::mem::take(&mut self.appearance);
        *self = Look { outfit, weapon, pieces, appearance, builds, light, ..Look::default() };
    }

    /// À chaque passage d'une marionnette prête. `hurry` : son joueur vise ou tire, son arme doit être en main.
    pub fn update(&mut self, e: Ref, hurry: bool, now_ms: u64) {
        self.dress(e, now_ms);
        if self.outfit_task.is_none() {
            self.dress_pieces(e, now_ms);
        }
        self.arm(e, hurry, now_ms);
        self.shine(e);
    }

    /// Les pièces, TOGETHER à la fois : les tâches en cours suivies, les suivantes lancées ; la file vide, celles en trop retirées, pour qu'elle ne soit jamais nue entre deux tenues ; puis les pièces relues et
    /// comparées à celles voulues.
    fn dress_pieces(&mut self, e: Ref, now_ms: u64) {
        for (id, piece) in std::mem::take(&mut self.piece_tasks) {
            match tasks::status(id) {
                Some(tasks::Status::Pending) => self.piece_tasks.push((id, piece)),
                Some(tasks::Status::Done(_)) => {}
                Some(tasks::Status::Failure(why)) => {
                    tracing::warn!(target: "macca_bridge", "marionnette : pièce {:#x}/{:#x} pas mise ({why})", piece.0, piece.1);
                    self.failed(piece);
                }
                None => self.failed(piece),
            }
        }
        while self.piece_tasks.len() < TOGETHER && let Some(piece) = self.queue.pop() {
            self.piece_tasks.push((tasks::outfit_piece(e, piece.0, piece.1), piece));
            self.pieces_check_ms = now_ms + 500;
        }
        if !self.piece_tasks.is_empty() {
            return;
        }
        for kit in std::mem::take(&mut self.leaving) {
            game::remove_outfit_kit(e, kit);
        }
        if (self.pieces.is_empty() && self.appearance.is_empty()) || now_ms < self.pieces_check_ms {
            return;
        }
        self.pieces_check_ms = now_ms + PIECES_CHECK_MS;
        let Some(object) = body::ped_of(e) else { return };
        let (Some(now), Some(has)) = (clothes::worn(object), clothes::pieces(object, true)) else { return };
        // Les places de ce qui arrive, vêtements et apparence ensemble : une veste sans style passe avec l'apparence.
        let slot = |kit: u32| Some(clothes::place(kit)?.0);
        let worn = |kit: u32| now.iter().any(|n| n.0 == kit) || has.iter().any(|h| h.0 == kit);
        let awaited: Vec<Option<u32>> = self.pieces.iter().chain(&self.appearance).filter(|p| !worn(p.0)).map(|p| slot(p.0)).collect();
        // Son joueur n'a rien dit de ses vêtements : les siens restent.
        let (mut remove, mut put) = if self.pieces.is_empty() { Default::default() } else { clothes::plan(&now, &self.pieces, &awaited, slot) };
        // Une pièce que le jeu ne garde pas se fait venir ; d'ici là, les autres se mettent.
        let coming: Vec<(u32, u32)> = self.pieces.iter().chain(&self.appearance).copied().filter(|p| clothes::coming(p.0)).collect();
        if !coming.is_empty() {
            self.pieces_check_ms = now_ms + COMING_CHECK_MS;
        }
        put.retain(|p| !self.is_refused(p));
        self.plan_appearance(object, &has, &awaited, now_ms, &mut remove, &mut put);
        // Un vêtement chez son joueur, une partie du corps ici, ou l'inverse : voulu et porté, il reste ; sinon il se retirait et se remettait toutes les trois secondes.
        put.retain(|p| !now.contains(p) && !has.iter().any(|h| (h.0, h.1) == *p));
        remove.retain(|kit| !self.pieces.iter().chain(&self.appearance).any(|p| p.0 == *kit));
        let missing = put.clone();
        put.retain(|p| !coming.contains(p));
        let here = put.len();
        let (put, least) = clothes::fit(clothes::layers(object).unwrap_or(0), &clothes::added(object), put, clothes::place);
        // Celles qui attendent n'ont pas été essayées.
        for (_, n) in self.tries.iter_mut().filter(|(p, _)| missing.contains(p) && !put.contains(p)) {
            *n = n.saturating_sub(1);
        }
        if self.left_out != here - put.len() {
            self.left_out = here - put.len();
            tracing::info!(target: "macca_bridge", "marionnette : {} pièces attendent un calque", self.left_out);
        }
        if remove.is_empty() && put.is_empty() && least.is_none() {
            return;
        }
        tracing::info!(
            target: "macca_bridge",
            "marionnette : pièces de vêtement : {} portées, {} voulues ; {} retirées, {} à mettre",
            now.len(),
            self.pieces.len() + self.appearance.len(),
            remove.len() + least.iter().len(),
            put.len()
        );
        // Celle-là d'abord : son calque sert à la suivante, qui l'attend.
        if let Some(kit) = least {
            game::remove_outfit_kit(e, kit);
        }
        // Mises dans l'ordre voulu : la file se vide par la fin.
        (self.queue, self.leaving) = (put.into_iter().rev().collect(), remove);
    }

    /// Ce qui manque à son apparence, ajouté à ce qu'il y a à mettre ; ce qu'elle a en trop, à retirer s'il y est encore au passage suivant
    /// (une seconde part peut être en route).
    fn plan_appearance(&mut self, object: u64, has: &[(u32, u32, u32)], awaited: &[Option<u32>], now_ms: u64, remove: &mut Vec<u32>, put: &mut Vec<(u32, u32)>) {
        if self.appearance.is_empty() {
            return;
        }
        let tried = |p: &(u32, u32)| self.tries.iter().any(|(had, n)| had == p && *n >= TRIES_MAX);
        let (extra, more) = appearance_plan(has, &self.appearance, awaited, |p| self.is_refused(p) || tried(p), || clothes::body_parts(object));
        let extra: Vec<u32> = extra.into_iter().filter(|&kit| !tried(&(kit, REMOVED))).collect();
        let again = std::mem::replace(&mut self.extra, !extra.is_empty());
        let extra = if again { extra } else { Vec::new() };
        if self.extra && !again {
            self.pieces_check_ms = now_ms + 1000;
        }
        for p in more.iter().copied().chain(extra.iter().map(|&kit| (kit, REMOVED))) {
            match self.tries.iter_mut().find(|(had, _)| *had == p) {
                Some((_, n)) => *n += 1,
                None => self.tries.push((p, 1)),
            }
        }
        remove.extend(extra);
        put.extend(more);
    }

    /// Le jeu n'a pas mis cette pièce : ce passage ne compte pas parmi les essais, elle sera redemandée à la prochaine relecture.
    fn failed(&mut self, piece: (u32, u32)) {
        match self.refused.iter_mut().find(|(had, _)| *had == piece) {
            Some((_, n)) => *n += 1,
            None => self.refused.push((piece, 1)),
        }
        if let Some((_, n)) = self.tries.iter_mut().find(|(had, _)| *had == piece) {
            *n = n.saturating_sub(1);
        }
    }

    fn is_refused(&self, piece: &(u32, u32)) -> bool {
        self.refused.iter().any(|(had, n)| had == piece && *n >= REFUSALS_MAX)
    }

    fn dress(&mut self, e: Ref, now_ms: u64) {
        if let Some((id, outfit)) = self.outfit_task {
            match tasks::status(id) {
                Some(tasks::Status::Pending) => return,
                Some(tasks::Status::Done(_)) => {
                    let worn = game::equipped_outfit(e).unwrap_or(0);
                    tracing::info!(target: "macca_bridge", "marionnette : tenue {outfit:#x} mise (relue : {worn:#x})");
                    self.outfit_done = outfit;
                }
                Some(tasks::Status::Failure(why)) => {
                    tracing::warn!(target: "macca_bridge", "marionnette : tenue {outfit:#x} pas mise ({why})");
                    self.outfit_retry_ms = now_ms + RETRY_MS;
                }
                None => self.outfit_retry_ms = now_ms + RETRY_MS,
            }
            self.outfit_task = None;
        }
        if self.outfit == 0 || self.outfit == self.outfit_done || now_ms < self.outfit_retry_ms {
            return;
        }
        if game::equipped_outfit(e) == Some(self.outfit) {
            self.outfit_done = self.outfit;
            return;
        }
        self.outfit_task = Some((tasks::outfit(e, self.outfit), self.outfit));
    }

    fn arm(&mut self, e: Ref, hurry: bool, now_ms: u64) {
        if let Some(g) = &mut self.weapon_task {
            let Giving { weapon, built, .. } = *g;
            let why = match tasks::status(g.task) {
                Some(tasks::Status::Pending) if weapon != self.weapon => {
                    // Son joueur a déjà changé d'arme : celle-là ne sert plus.
                    tasks::abandon(g.task, |_| {});
                    None
                }
                Some(tasks::Status::Pending) if built && now_ms >= g.since_ms + BUILD_WAIT_MS => {
                    tasks::abandon(g.task, |_| {});
                    Some("trop longue à monter")
                }
                Some(tasks::Status::Pending) => {
                    if !g.emptied && now_ms >= g.since_ms + EMPTY_MS && game::held_weapon(e).is_some_and(|w| w != 0 && w != weapon) {
                        g.emptied = true;
                        if let Some(bare) = game::unarmed_weapon(e) {
                            game::equip_weapon(e, bare, true);
                        }
                    }
                    return;
                }
                Some(tasks::Status::Done(_)) => {
                    tracing::info!(target: "macca_bridge", "marionnette : arme {weapon:#x} donnée");
                    None
                }
                Some(tasks::Status::Failure(why)) => Some(why),
                None => Some("tâche perdue"),
            };
            if let Some(why) = why {
                tracing::warn!(target: "macca_bridge", "marionnette : arme {weapon:#x} pas donnée ({why}){}", if built { ", redemandée sans ses pièces" } else { "" });
                match self.builds.iter_mut().find(|(b, _)| built && b.weapon == weapon) {
                    Some((_, tries)) => *tries = BUILD_TRIES + 1,
                    None => self.weapon_retry_ms = now_ms + RETRY_MS,
                }
            }
            self.weapon_task = None;
        }
        if !self.clip {
            game::infinite_clip(e);
            self.clip = true;
        }
        if self.weapon_done == Some(self.weapon) && now_ms < self.check_ms {
            return;
        }
        let unsure = self.weapon != self.checked && self.builds.iter().any(|(b, tries)| b.weapon == self.weapon && *tries <= BUILD_TRIES);
        self.check_ms = now_ms + if unsure { CHECK_SOON_MS } else { CHECK_MS };
        let held = game::held_weapon(e).unwrap_or(0);
        // Le geste du jeu (1,2 s) quand son joueur change d'arme ; d'un coup à sa naissance, assise, pressée, ou si le geste n'a
        // rien donné. Le mode « pressé » du jeu (1) donne le même geste.
        let changed = self.weapon_done.is_some_and(|done| done != self.weapon);
        if held == self.weapon {
            if let Some(since) = self.draw_ms.take() {
                tracing::info!(target: "macca_bridge", "marionnette : arme {:#x} en main, {} ms après l'ordre", self.weapon, now_ms - since);
            }
            self.weapon_done = Some(self.weapon);
            self.rebuild(e);
            self.keep_one(e);
        } else if self.weapon == 0 || game::has_weapon(e, self.weapon) {
            self.checked = 0;
            let Some(next) = (if self.weapon == 0 { game::unarmed_weapon(e) } else { Some(self.weapon) }) else { return };
            let at_once = !changed || hurry || game::vehicle_of(e).is_some();
            game::equip_weapon(e, next, at_once);
            if changed {
                tracing::info!(target: "macca_bridge", "marionnette : arme {:#x} {}", self.weapon, if at_once { "mise d'un coup" } else { "sortie" });
                self.draw_ms = Some(now_ms);
            }
            self.weapon_done = Some(self.weapon);
        } else if now_ms >= self.weapon_retry_ms {
            let build = self.builds.iter().find(|(b, tries)| b.weapon == self.weapon && *tries <= BUILD_TRIES).map(|(b, _)| *b);
            let task = build.map_or_else(|| tasks::weapon(e, self.weapon), |b| tasks::weapon_like(e, b));
            self.weapon_task = Some(Giving { task, weapon: self.weapon, built: build.is_some(), since_ms: now_ms, emptied: false });
        }
    }

    /// L'arme en main n'a pas les pièces de celle de son joueur : retirée, elle est redonnée montée pareil.
    fn rebuild(&mut self, e: Ref) {
        if self.checked == self.weapon {
            return;
        }
        let Some((build, tries)) = self.builds.iter_mut().find(|(b, _)| b.weapon == self.weapon) else { return };
        if *tries > BUILD_TRIES {
            return;
        }
        let Some(now) = game::weapon::read(e).filter(|now| now.weapon == build.weapon) else { return };
        if now.parts() == build.parts() {
            self.checked = self.weapon;
            return;
        }
        *tries += 1;
        if *tries > BUILD_TRIES {
            tracing::info!(target: "macca_bridge", "marionnette : arme {:#x} restée différente : {:x?} au lieu de {:x?}", build.weapon, now.parts(), build.parts());
            return;
        }
        let Some(guid) = game::weapon_guid(e) else { return };
        tracing::info!(target: "macca_bridge", "marionnette : arme {:#x} à remonter : {} pièces, {} voulues", build.weapon, now.parts().len(), build.parts().len());
        game::remove_weapon(e, &guid);
        self.given.clear();
        self.check_ms = 0;
    }

    /// Seule l'arme en main lui reste.
    fn keep_one(&mut self, e: Ref) {
        if self.weapon == 0 {
            return;
        }
        self.given.retain(|(weapon, guid)| {
            if *weapon != self.weapon {
                game::remove_weapon(e, guid);
            }
            *weapon == self.weapon
        });
        if self.given.is_empty() && let Some(guid) = game::weapon_guid(e) {
            self.given.push((self.weapon, guid));
        }
    }

    /// Morte : l'arme que son joueur a lâchée n'est plus dans sa main, elle est au sol.
    pub fn disarm(&mut self, e: Ref, now_ms: u64) {
        if self.weapon != 0 || now_ms < self.check_ms {
            return;
        }
        self.check_ms = now_ms + CHECK_SOON_MS;
        if game::held_weapon(e).is_some_and(|w| w != 0)
            && let Some(guid) = game::weapon_guid(e)
        {
            game::remove_weapon(e, &guid);
            tracing::info!(target: "macca_bridge", "marionnette : morte, son arme n'est plus dans sa main");
        }
    }

    /// La lampe de son arme, comme celle de son joueur ; à refaire quand l'arme en main change.
    fn shine(&mut self, e: Ref) {
        if !self.light && self.lit.is_none() {
            return;
        }
        let held = game::weapon_in_hand(e, 0).filter(|_| self.armed());
        let wanted = held.filter(|_| self.light);
        if wanted == self.lit {
            return;
        }
        if let Some(old) = self.lit.filter(|&old| held == Some(old)) {
            game::set_weapon_light(old, false);
        }
        if let Some(w) = wanted {
            game::set_weapon_light(w, true);
            tracing::info!(target: "macca_bridge", "marionnette : la lampe de son arme est allumée");
        }
        self.lit = wanted;
    }

    /// Son joueur recharge : le chargeur de la marionnette à 1 (il est sans fin), puis l'ordre de recharger, pour que le
    /// geste se voie.
    pub fn reload(&mut self, e: Ref) {
        if !self.armed() {
            return;
        }
        let emptied = game::weapon_guid(e).is_some_and(|guid| game::set_ammo_in_clip(e, &guid, 1));
        game::reload(e);
        tracing::info!(target: "macca_bridge", "marionnette : elle recharge (chargeur vidé : {emptied})");
    }

    /// L'arme de son joueur est en main.
    pub fn armed(&self) -> bool {
        self.weapon != 0 && self.weapon_done == Some(self.weapon)
    }

    /// Le tir visible, tant que la pose le dit : la détente de son arme, sans dégâts (les vrais passent par le réseau). Un coup
    /// au début ; au-delà de BURST_AFTER_MS, une rafale. Avec une balle seule, le jeu ne la voyait pas tirer : ni recul, ni
    /// flamme.
    pub fn shoot(&mut self, e: Ref, target: [f32; 3], shooting: bool, now_ms: u64) {
        if !shooting || !self.armed() {
            self.burst_ms = None;
            return;
        }
        let since = *self.burst_ms.get_or_insert(now_ms);
        let first = since == now_ms;
        if !first && (now_ms < since + BURST_AFTER_MS || now_ms < self.shot_ms + SHOT_EVERY_MS) {
            return;
        }
        self.shot_ms = now_ms;
        let before = body::ped_of(e).and_then(body::last_shot);
        self.fired += u32::from(self.shots > 0 && before != self.last_shot);
        self.last_shot = before;
        game::pull_trigger(e, target, 0.0);
        self.shots += 1;
        if self.shots == 1 || self.shots.is_multiple_of(20) {
            tracing::info!(target: "macca_bridge", "marionnette : {} coups demandés, {} partis (arme {:#x})", self.shots, self.fired, self.weapon);
        }
    }
}

fn told(piece: &(u32, u32)) -> (u32, u32) {
    *piece
}

/// Pour passer de ce qu'elle a (`has`, avec les places) à l'apparence voulue : les kits en trop, jamais ses parties du corps ; puis les pièces à mettre, sauf celles déjà réglées (`done`). Celle dont la place
/// attend une autre pièce (`awaited`) reste jusque-là : la nouvelle la remplacera d'elle-même, et peut être refusée, ou attendre un calque.
fn appearance_plan(
    has: &[(u32, u32, u32)],
    wanted: &[(u32, u32)],
    awaited: &[Option<u32>],
    done: impl Fn(&(u32, u32)) -> bool,
    parts: impl FnOnce() -> Option<Vec<(u32, u32)>>,
) -> (Vec<u32>, Vec<(u32, u32)>) {
    let put: Vec<(u32, u32)> = wanted.iter().filter(|w| !has.iter().any(|h| (h.0, h.1) == **w) && !done(w)).copied().collect();
    let mut extra: Vec<u32> = has.iter().filter(|h| !wanted.iter().any(|w| w.0 == h.0) && !awaited.contains(&Some(h.2))).map(|h| h.0).collect();
    if extra.is_empty() || awaited.contains(&None) {
        return (Vec::new(), put);
    }
    let Some(parts) = parts() else { return (Vec::new(), put) };
    extra.retain(|kit| !parts.iter().any(|p| p.0 == *kit));
    (extra, put)
}

/// L'avant d'un personnage de cap `heading` (radians, 0 au nord, vers l'ouest en tournant).
fn forward(heading: f32) -> [f32; 2] {
    [-heading.sin(), heading.cos()]
}

/// Le rayon de la caméra d'un joueur (radians, ordre 2), où chercher ce qu'il vise : depuis AIM_SKIP_M devant lui (ce
/// qui est entre la caméra et lui ne compte pas) jusqu'à AIM_RAY_M devant elle.
pub fn camera_ray(camera: [f32; 3], rotation: [f32; 3], player: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let (pitch, yaw) = (rotation[0], rotation[2]);
    let d = [-yaw.sin() * pitch.cos(), yaw.cos() * pitch.cos(), pitch.sin()];
    let along = |t: f32| [camera[0] + d[0] * t, camera[1] + d[1] * t, camera[2] + d[2] * t];
    let skip = ((0..3).map(|i| (player[i] - camera[i]) * d[i]).sum::<f32>() + AIM_SKIP_M).clamp(0.0, AIM_RAY_M / 2.0);
    (along(skip), along(AIM_RAY_M))
}

/// Sans point reçu : devant lui, à hauteur de poitrine.
pub fn aim_point(position: [f32; 3], heading: f32) -> [f32; 3] {
    let [x, y] = forward(heading);
    [position[0] + x * AIM_AHEAD_M, position[1] + y * AIM_AHEAD_M, position[2] + AIM_HEIGHT_M]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_aim_is_ahead() {
        // Cap 0 : vers le nord (+y) ; un quart de tour : vers l'ouest (−x).
        let p = aim_point([1.0, 2.0, 3.0], 0.0);
        assert!((p[0] - 1.0).abs() < 1e-4 && (p[1] - 27.0).abs() < 1e-4 && (p[2] - 3.5).abs() < 1e-4);
        let p = aim_point([0.0; 3], std::f32::consts::FRAC_PI_2);
        assert!((p[0] + 25.0).abs() < 1e-3 && p[1].abs() < 1e-3);
    }

    #[test]
    fn the_camera_ray_gives_the_aimed_point() {
        // Lacet 0 : vers le nord (+y) ; un quart de tour : vers l'ouest (−x) ; levée de 90° : droit au-dessus.
        let (from, p) = camera_ray([0.0, 0.0, 10.0], [0.0, 0.0, 0.0], [0.5, 3.0, 9.0]);
        assert!(p[0].abs() < 1e-3 && (p[1] - AIM_RAY_M).abs() < 1e-3 && (p[2] - 10.0).abs() < 1e-3);
        // Le rayon part juste devant le joueur, qui est 3 m devant la caméra.
        assert!((from[1] - 3.0 - AIM_SKIP_M).abs() < 1e-3 && from[0].abs() < 1e-3);
        let (_, p) = camera_ray([0.0; 3], [0.0, 0.0, std::f32::consts::FRAC_PI_2], [0.0; 3]);
        assert!((p[0] + AIM_RAY_M).abs() < 1e-3 && p[1].abs() < 1e-3);
        let (from, p) = camera_ray([0.0; 3], [std::f32::consts::FRAC_PI_2, 0.0, 0.0], [0.0, 0.0, -5.0]);
        assert!(p[1].abs() < 1e-3 && (p[2] - AIM_RAY_M).abs() < 1e-3);
        // Le joueur derrière la caméra : depuis la caméra.
        assert_eq!(from, [0.0; 3]);
    }

    #[test]
    fn a_build_is_kept_per_weapon() {
        let mut l = Look::default();
        l.set_build(WeaponBuild::new(7, &[1, 2]).lit(true));
        l.builds[0].1 = 2;
        l.set_build(WeaponBuild::new(7, &[1, 2]));
        assert!(!l.light && l.builds == [(WeaponBuild::new(7, &[1, 2]), 2)], "la lampe seule ne fait pas remonter l'arme");
        l.set_build(WeaponBuild::new(7, &[1, 3]));
        l.set_build(WeaponBuild::new(0, &[]));
        assert_eq!(l.builds, [(WeaponBuild::new(7, &[1, 3]), 0)]);
        (1..20).for_each(|w| l.set_build(WeaponBuild::new(w, &[])));
        assert_eq!(l.builds.len(), BUILDS_MAX);
    }

    /// Une coiffure remplace la sienne ; un tatouage enlevé ou une barbe rasée se retirent, son visage jamais ; une pièce refusée ne la laisse pas chauve.
    #[test]
    fn its_look_follows_its_player() {
        let (face, hair, other_hair, beard, tattoo) = ((30, 0), (20, 2), (21, 2), (40, 2), (50, 2));
        // La place d'un kit de l'essai : ses dizaines.
        let has = |all: &[(u32, u32)]| all.iter().map(|p| (p.0, p.1, p.0 / 10)).collect::<Vec<_>>();
        let awaited = |now: &[(u32, u32)], wanted: &[(u32, u32)]| wanted.iter().filter(|w| !now.iter().any(|n| n.0 == w.0)).map(|w| Some(w.0 / 10)).collect::<Vec<_>>();
        let parts = || Some(vec![face]);
        let plan = |now: &[(u32, u32)], wanted: &[(u32, u32)]| appearance_plan(&has(now), wanted, &awaited(now, wanted), |_| false, parts);
        // Elle naît avec la coiffure et la barbe du modèle : la coiffure sera remplacée, la barbe s'en va, le visage non.
        assert_eq!(plan(&[face, other_hair, beard], &[hair, tattoo]), (vec![beard.0], vec![hair, tattoo]));
        assert_eq!(plan(&[face, hair, beard, tattoo], &[hair, tattoo]), (vec![beard.0], vec![]));
        // Refusée par le jeu : ni redemandée, ni celle d'avant retirée.
        assert_eq!(appearance_plan(&has(&[face, other_hair]), &[hair], &[Some(2)], |p| *p == hair, parts), (vec![], vec![]));
        // Un vêtement arrive à la place de sa barbe : elle l'attend. D'une pièce que ce jeu n'a pas, on ne sait pas la place : tout reste.
        assert_eq!(appearance_plan(&has(&[face, beard]), &[face], &[Some(4)], |_| false, parts), (vec![], vec![]));
        assert_eq!(appearance_plan(&has(&[face, beard]), &[face], &[None], |_| false, parts), (vec![], vec![]));
        // Le jeu a changé l'état de sa coiffure sous un chapeau : c'est bien elle, rien en trop.
        assert_eq!(appearance_plan(&has(&[face, (hair.0, 9)]), &[hair], &[], |_| true, parts), (vec![], vec![]));
        assert_eq!(appearance_plan(&has(&[face, beard]), &[face], &[], |_| false, || None), (vec![], vec![]), "corps illisible : rien ne se retire");
        let mut l = Look::default();
        l.set_appearance([hair, tattoo].iter());
        l.tries.push((hair, 2));
        l.set_appearance([hair, tattoo].iter());
        assert_eq!(l.tries.len(), 1, "la même : rien n'est refait");
        // Un refus passager ne condamne pas la pièce ; cinq, oui.
        l.failed(hair);
        assert!(l.tries[0].1 == 1 && !l.is_refused(&hair));
        (0..4).for_each(|_| l.failed(hair));
        assert!(l.is_refused(&hair) && !l.is_refused(&tattoo));
        l.reset();
        assert_eq!((l.appearance.as_slice(), l.tries.len()), ([hair, tattoo].as_slice(), 0));
        l.set_appearance([hair].iter());
        assert_eq!(l.appearance, [hair]);
    }

    #[test]
    fn unarmed_is_never_armed() {
        let mut l = Look::default();
        l.set(0, 0);
        l.weapon_done = Some(0);
        assert!(!l.armed());
        l.set(0, 7);
        assert!(!l.armed(), "pas encore sortie");
        l.weapon_done = Some(7);
        assert!(l.armed());
    }
}
