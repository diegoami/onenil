//! [designed: T169] Stub for the new-game builder. Owner: T206. Until that task lands this
//! returns `Unported("01EF:3CDA")` (F315: `1B55:0BA1` is the number-of-players box, not the builder); the port edits only this file.
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::GuestWorld;

/// The task that ports this file.
pub const OWNER: &str = "T206";
/// The routine the first call reaches.
pub const ROUTINE: &str = "01EF:3CDA";

pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}

/// The rule differential's entry (`tools/diff_rules.py`, T168): the port that replaces this stub
/// answers one payload line with one result line.
pub fn diff(_input: &str) -> Option<String> {
    None
}
