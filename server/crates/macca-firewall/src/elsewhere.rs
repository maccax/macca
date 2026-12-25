//! Ailleurs que sous Windows : rien à lire, rien à poser.

use std::path::Path;

use crate::{Firewall, Refusal};

pub fn read() -> Result<Firewall, Refusal> {
    Ok(Firewall { entries: Vec::new(), filtered: 0, sealed: 0 })
}

pub fn open(_: &Path, _: u16) -> Result<(), Refusal> {
    Err(Refusal::Administrator)
}

pub fn run_as_administrator(_: &str) -> Result<i32, Refusal> {
    Err(Refusal::Administrator)
}

pub fn words(code: i32) -> String {
    code.to_string()
}
