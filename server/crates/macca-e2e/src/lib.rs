//! Les épreuves de robustesse du serveur multijoueur : aucun message, même absurde, ne fait planter le serveur ni le
//! jeu. Les harnais : [`decoder`], [`memory`], [`connections`], [`bounded`] et [`random`] ; leurs essais sont dans
//! `tests\`, et ceux du programme construit (`tests\program.rs`) demandent `cargo build -p macca-server` d'abord.

pub mod random;
pub mod bounded;
pub mod connections;
pub mod decoder;
pub mod memory;
