//! [designed: T169] Stub for the watched match (Watch match on): step 2's shown match calls it when Watch is on. Owner: T207. Until that task lands this
//! returns `Unported("0AB9:E1F2")`; the port edits only this file.
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::GuestWorld;

/// The task that ports this file.
pub const OWNER: &str = "T207";
/// The routine the first call reaches.
pub const ROUTINE: &str = "0AB9:E1F2";

pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}

/// The rule differential's entry (`tools/diff_rules.py`, T168): the port that replaces this stub
/// answers one payload line with one result line.
pub fn diff(_input: &str) -> Option<String> {
    None
}
