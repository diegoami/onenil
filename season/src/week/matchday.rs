//! [designed: T169] Stub for the matchday: the fixture list and its three passes. Owner: T170. Until that task lands this
//! returns `Unported("0AB9:EAB6")`; the port edits only this file.
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::GuestWorld;

/// The task that ports this file.
pub const OWNER: &str = "T170";
/// The routine the first call reaches.
pub const ROUTINE: &str = "0AB9:EAB6";

pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}
