//! La synchronisation des entités côté serveur : le registre, l'acceptation des poses, les zones d'intérêt et le
//! relais ([`World`]), sur son propre fil ([`Handle`]). Sans la couche des scripts ni le réseau : le programme serveur
//! la branche sur les deux.

pub mod worker;
mod areas;
mod grid;
mod alert_log;
mod world;
pub mod ids;
mod settings;

#[cfg(test)]
mod tests;

pub use worker::{ScriptEntity, State, UNKNOWN_MODEL, Handle, ClockSource, Whereabouts};
pub use world::{Command, Counters, DriverSample, PlayerSample, Loose, Object, Orphan, Record, TickTime, World, Snapshot, PoseError, Summary};
pub use areas::AreaSettings;
pub use settings::{Lockdown, Settings, SpeedCheck, PopulationMode, MAX_VISIBLE, joaat};
