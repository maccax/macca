//! Le pont vers le jeu : ce sur quoi reposent la couche de code et les marionnettes. Aucune autre crate ne pose
//! d'accroche dans le jeu.
//!
//! - [`memory`] : lire la mémoire du jeu sans faute ;
//! - [`natives`] : la table des natives, vérifiée au lancement ;
//! - [`models`] : le registre des modèles et leur chargement ;
//! - [`engine`] : la voie moteur, au début de chaque image, sur le fil principal du jeu ;
//! - [`tasks`] : les tâches de script du jeu (créer un véhicule, un personnage…), sans attente ;
//! - [`script`] : la voie script, dans le contexte d'un script du jeu : c'est là que les natives s'appellent.
//!
//! Chaque voie fait d'abord les demandes en attente (`run_on_game`), puis ses inscrits (`every_frame`, `every_turn`,
//! `every_pass`). Les accroches sont posées au lancement, avant que le jeu ne tourne, et leurs octets vérifiés : sur un
//! autre jeu, rien n'est posé.

// L'accès au jeu et ses données, par macca-game.dll et les DLL de données.
use macca_game_api::client as access;

pub use access::{engine, event_shapes, game, memory, models, natives, player, script, scripts, tasks};
pub use macca_game_api::guarded;

mod game_dll;
mod game_events;
pub mod by_name;
mod dressing;
mod journal;
mod ground;
pub mod host_api;
pub mod hud;
pub mod layer;
pub mod multiplayer;
mod notice;
pub mod overlay;
mod programs;
mod stream;
mod sync;
mod texts;
mod lips;
mod voice;

/// Reconnaît le jeu, vérifie la table des natives et pose les deux voies, celle du moteur sur l'accroche par image qu'il
/// prête (`on_frame`) s'il y en a une. Une erreur : rien n'est posé, et pourquoi.
///
/// # Safety
/// `base` est l'image du jeu, chargée et liée, de `size` octets, et aucun fil du jeu ne tourne encore.
pub unsafe fn setup(base: usize, size: usize, on_frame: Option<extern "C" fn(extern "C" fn())>) -> Result<(), String> {
    game_dll::load()?;
    // SAFETY: la promesse de l'appelant.
    if !unsafe { access::attach(base, size, on_frame) } {
        return Err("this version of the game is not supported".into());
    }
    // L'affichage du jeu, que les ressources règlent ; puis la synchronisation et ses accroches.
    game::hud::install();
    sync::install();
    Ok(())
}
