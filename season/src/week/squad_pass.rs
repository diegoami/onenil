//! [designed: T169] Stub for the squad pass after the matchday. Owner: T175. Until that task lands this
//! returns `Unported("1998:16B1")`; the port edits only this file.
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::GuestWorld;

/// The task that ports this file.
pub const OWNER: &str = "T175";
/// The routine the first call reaches.
pub const ROUTINE: &str = "1998:16B1";

pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}

/// The rule differential's entry (`tools/diff_rules.py`, T168): the port that replaces this stub
/// answers one payload line with one result line.
pub fn diff(_input: &str) -> Option<String> {
    None
}
